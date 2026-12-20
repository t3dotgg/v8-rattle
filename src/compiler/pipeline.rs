// Copyright 2014 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/pipeline.cc, src/compiler/pipeline.h

use crate::builtin_definitions::builtin;
use crate::experimental::fuzztests::modules_fuzztest::Destroy;
use crate::experimental::redline::commands::minimize_command::Call;
use crate::imports::cout;
use crate::include::v8_internal::{KB, int_to_smi, is64};
use crate::include::v8_platform::TracingControllerVtable;
use crate::lib::array::array;
use crate::lib::fstream::basic_ofstream;
use crate::lib::functional::{__policy_storage, function, function_115, function_3, function_82};
use crate::lib::ios::{dec, hex, ios_base};
use crate::lib::memory::{
    UniquePtrAssemblerBuffer, UniquePtrCodeAssemblerCompilationJob, UniquePtrCodeAssemblerTurboshaftCompilationJob,
    UniquePtrI8Array, UniquePtrJumpOptimizationInfo, UniquePtrPipelineCompilationJob, UniquePtrTurbofanCompilationJob,
    UniquePtrTurbofanPipelineStatistics, UniquePtrTurboshaftAssemblerBuiltinCompilationJob,
    UniquePtrTurboshaftCompilationJob, UniquePtrWasmTurboshaftWrapperCompilationJob, allocator, eq_x,
    make_unique_with_args_assembler_options, shared_ptr,
};
use crate::lib::optional::{
    OptionalMoveBaseNodeOriginTable, OptionalMoveBasePipelineData, OptionalMoveBasePipelineState,
    OptionalMoveBaseTFDataAndPipeline, OptionalMoveBaseZone, __optional_destruct_base, optional, optional_2,
};
use crate::lib::ostream::{basic_ostream, print_str, shl, shl_3};
use crate::lib::span::span;
use crate::lib::sstream::{basic_ostringstream, basic_stringstream};
use crate::lib::stack::StackNode;
use crate::lib::string::{CharTraitsI8, basic_string};
use crate::lib::string_view::basic_string_view;
use crate::lib::tuple::{tuple, tuple_2};
use crate::lib::unordered_map::UnorderedMapU32U32;
use crate::lib::utility::IN_PLACE;
use crate::lib::vector::{VectorInlinedFunctionHolder, VectorU32Allocator};
use crate::src::base::atomicops::{acquire_load_isize, relaxed_load_i8, release_store_isize};
use crate::src::base::contextual::ContextualVariableScope;
use crate::src::base::enum_set::EnumSet;
use crate::src::base::flags::{Flags, FlagsBytecodeGraphBuilderFlag};
use crate::src::base::hashing::{hash_combine_4, hash_combine_9};
use crate::src::base::iterator::iterator_range;
use crate::src::base::logging::{check, cmp_eq_impl_i32_usize, fatal, unreachable, v8_fatal};
use crate::src::base::macros::{Use, use_2};
use crate::src::base::platform::mutex::{LockGuard, Mutex};
use crate::src::base::platform::time::{TimeDelta, TimeTicks};
use crate::src::base::strings::sn_print_f;
use crate::src::base::synchronization_point_support::synchronization_point;
use crate::src::base::unique_array::UniqueArray;
use crate::src::base::vector::{ConstVector, vector_of};
use crate::src::builtins::builtins::{Builtin, Builtins};
use crate::src::builtins::profile_data_reader::ProfileDataFromFile;
use crate::src::codegen::assembler::{AssemblerBase, AssemblerOptions, JumpOptimizationInfo};
use crate::src::codegen::bailout_reason::BailoutReason;
use crate::src::codegen::code_desc::CodeDesc;
use crate::src::codegen::compiler::{
    CompilationHandleScope, CompilationJobState, CompilationJobStatus, OptimizedCompilationJob, TurbofanCompilationJob,
};
use crate::src::codegen::cpu_features::{CpuFeature, CpuFeatures};
use crate::src::codegen::interface_descriptors::{
    CallDescriptors_Key, CallInterfaceDescriptor, FirstInvalidRegisterHelper, FirstInvalidRegisterHelper_2,
    InterpreterDispatchDescriptor, MAX_REGISTER_PARAMS, StaticCallInterfaceDescriptor,
};
use crate::src::codegen::machine_type::MachineType;
use crate::src::codegen::optimized_compilation_info::{InlinedFunctionHolder, OptimizedCompilationInfo};
use crate::src::codegen::safepoint_table_base::SafepointTableBuilderBase;
use crate::src::codegen::signature::Signature;
use crate::src::codegen::source_position::{SourcePosition, WasmInliningPosition};
use crate::src::codegen::tick_counter::TickCounter;
use crate::src::codegen::x64::assembler_x64::Assembler;
use crate::src::common::assert_scope::PerThreadAssertScopeEmpty;
use crate::src::common::globals::{MAX_INT, NO_SOURCE_POSITION, StubCallMode, is_sloppy};
use crate::src::common::high_allocation_throughput_scope::HighAllocationThroughputScope;
use crate::src::compiler::add_type_assertions_reducer::add_type_assertions;
use crate::src::compiler::backend::code_generator::{CodeGenResult, CodeGenerator};
use crate::src::compiler::backend::instruction::{InstructionBlock, InstructionSequence, print_rpo_number};
use crate::src::compiler::backend::instruction_selector::InstructionSelector;
use crate::src::compiler::branch_elimination::{BranchElimination, BranchEliminationPhase};
use crate::src::compiler::bytecode_graph_builder::{build_graph_from_bytecode, bytecode_graph_builder_flag};
use crate::src::compiler::checkpoint_elimination::CheckpointElimination;
use crate::src::compiler::code_assembler::CodeAssemblerState;
use crate::src::compiler::code_assembler_compilation_job::{
    CODE_ASSEMBLER_COMPILATION_JOB_VTABLE, CodeAssemblerCompilationJob,
};
use crate::src::compiler::common_operator::{BranchSemantics, CommonOperatorBuilder, StartNode};
use crate::src::compiler::common_operator_reducer::CommonOperatorReducer;
use crate::src::compiler::compiler_source_position_table::{SourcePositionTable, SourcePositionTableScope};
use crate::src::compiler::constant_folding_reducer::ConstantFoldingReducer;
use crate::src::compiler::csa_load_elimination::CsaLoadElimination;
use crate::src::compiler::dead_code_elimination::DeadCodeElimination;
use crate::src::compiler::escape_analysis::{EffectGraphReducer, EscapeAnalysis};
use crate::src::compiler::escape_analysis_reducer::EscapeAnalysisReducer;
use crate::src::compiler::frame::Frame;
use crate::src::compiler::graph_reducer::{AdvancedReducerEditor, GraphReducer, Reducer, ReducerVtable, Reduction};
use crate::src::compiler::graph_trimmer::GraphTrimmer;
use crate::src::compiler::heap_refs::{BytecodeArrayRef, FeedbackCellRef, SharedFunctionInfoRef};
use crate::src::compiler::js_call_reducer::{JSCallReducer, JSCallReducerFlag};
use crate::src::compiler::js_context_specialization::JSContextSpecialization;
use crate::src::compiler::js_create_lowering::JSCreateLowering;
use crate::src::compiler::js_generic_lowering::JSGenericLowering;
use crate::src::compiler::js_graph::JSGraph;
use crate::src::compiler::js_heap_broker::{
    CurrentHeapBrokerScope, JSHeapBroker, UnparkedScopeIfNeeded, make_ref, make_ref_handle,
};
use crate::src::compiler::js_inlining_heuristic::{JSInliningHeuristic, JSInliningHeuristicMode};
use crate::src::compiler::js_intrinsic_lowering::JSIntrinsicLowering;
use crate::src::compiler::js_native_context_specialization::{
    JSNativeContextSpecialization, JSNativeContextSpecializationFlag,
};
use crate::src::compiler::js_operator::CallFrequency;
use crate::src::compiler::js_typed_lowering::JSTypedLowering;
use crate::src::compiler::linkage::{CallDescriptor, CallDescriptorFlag, Linkage, get_i32_wasm_call_descriptor};
use crate::src::compiler::load_elimination::LoadElimination;
use crate::src::compiler::loop_analysis::LoopFinder;
use crate::src::compiler::loop_peeling::LoopPeeler;
use crate::src::compiler::loop_variable_optimizer::LoopVariableOptimizer;
use crate::src::compiler::machine_graph::MachineGraph;
use crate::src::compiler::machine_operator::MachineOperatorBuilder;
use crate::src::compiler::machine_operator_reducer::{MachineOperatorReducer, SignallingNanPropagation};
use crate::src::compiler::node::{InputsConstIterator, Node};
use crate::src::compiler::node_observer::{ObserveNodeInfo, ObserveNodeManager};
use crate::src::compiler::node_origin_table::{NodeOriginTable, NodeOriginTablePhaseScope, NodeOriginTableScope};
use crate::src::compiler::opcodes::IrOpcodeValue;
use crate::src::compiler::operator::OperatorProperty;
use crate::src::compiler::osr::OsrHelper;
use crate::src::compiler::phase::{BlockStartsAsJSON, print_block_starts_as_json};
use crate::src::compiler::pipeline_data::TFPipelineData;
use crate::src::compiler::pipeline_statistics::{PhaseScope, TurbofanPipelineStatistics};
use crate::src::compiler::raw_machine_assembler::RawMachineAssembler;
use crate::src::compiler::redundancy_elimination::RedundancyElimination;
use crate::src::compiler::schedule::{Schedule, print_schedule};
use crate::src::compiler::scheduler::{Scheduler, SchedulerFlag};
use crate::src::compiler::simplified_lowering::SimplifiedLowering;
use crate::src::compiler::simplified_operator_reducer::SimplifiedOperatorReducer;
use crate::src::compiler::turbofan_graph::TFGraph;
use crate::src::compiler::turbofan_graph_visualizer::{
    AsC1VCompilation, AsRPO, AsScheduledGraph, SourceIdAssigner, TurboCfgFile, TurboJsonFile, as_json_tf_graph,
    json_print_all_source_with_positions_wasm, json_print_function_source, print_as_c1_v_compilation, print_as_rpo,
    print_as_scheduled_graph, print_graph_as_json,
};
use crate::src::compiler::turbofan_typer::{Typer, TyperFlag};
use crate::src::compiler::turboshaft::{loop_peeling_phase, pipelines};
use crate::src::compiler::turboshaft::debug_feature_lowering_phase::DebugFeatureLoweringPhase;
use crate::src::compiler::turboshaft::fast_hash::{FastHashCombine_2, FastHashCombine_3, fast_hash_combine_with_acc};
use crate::src::compiler::turboshaft::graph::{Graph, GraphOrigin, OperationIterator};
use crate::src::compiler::turboshaft::int64_lowering_phase::Int64LoweringPhase;
use crate::src::compiler::turboshaft::loop_unrolling_phase::LoopUnrollingPhase;
use crate::src::compiler::turboshaft::operations::{
    ArgumentsLengthOp, ArrayAtomicRMWOp, ArrayGetOp, ArrayLengthOp, AssertNotNullOp, AtomicWord32PairOp,
    ChangeOrDeoptOp, CheckMapsOp, CommentOp, CompareMapsOp, ConvertJSPrimitiveToUntaggedOrDeoptOp,
    ConvertWordToSmiOrDeoptOp, FastApiCallOp, FixedArityOperationT, HashValue, HashValue_2, HashValue_3,
    HashingStrategy, InputCount, InputCount_2, InputCount_3, InputCount_4, LoadDictionaryFieldOp, LoadTrustedPointerOp,
    MaybeGrowFastElementsOp, MemoryBarrierOp, NewArgumentsElementsOp, Opcode_10, Opcode_11, Opcode_12, Opcode_13,
    Opcode_14, Opcode_2, Opcode_3, Opcode_4, Opcode_5, Opcode_6, Opcode_7, Opcode_9, OperationT, Options, Options_2,
    OsrValueOp, ParameterOp, PrepareForLoopOp, Simd128LaneMemoryOp, Simd128LoadTransformOp, Simd256LoadTransformOp,
    StackSlotOp, TailCallOp, TransitionAndStoreArrayElementOp, TransitionElementsKindOp,
    TransitionElementsKindOrCheckMapOp, TrapIfOp, WasmAllocateStructOp, WasmRefFuncOp, WasmTrapOp,
    WordBinopDeoptOnOverflowOp, visit_operation,
};
use crate::src::compiler::turboshaft::phase::{
    PipelineData, TurboshaftPipelineKind, print_turboshaft_graph, print_turboshaft_graph_for_turbolizer,
};
use crate::src::compiler::turboshaft::pipelines::{
    BuiltinPipeline, ClearComponentsOnFailureScope, NO_LINKAGE, TEMP_ZONE_NAME,
};
use crate::src::compiler::turboshaft::random_rescheduling_phase::RandomReschedulingPhase;
use crate::src::compiler::turboshaft::tracing::Tracing;
use crate::src::compiler::turboshaft::wasm_dead_code_elimination_phase::WasmDeadCodeEliminationPhase;
use crate::src::compiler::turboshaft::wasm_gc_optimize_phase::WasmGCOptimizePhase;
use crate::src::compiler::turboshaft::wasm_lowering_phase::WasmLoweringPhase;
use crate::src::compiler::turboshaft::wasm_optimize_phase::WasmOptimizePhase;
use crate::src::compiler::turboshaft::wasm_revec_phase::WasmRevecPhase;
use crate::src::compiler::turboshaft::wasm_turboshaft_compiler::TurboshaftCompilationJob;
use crate::src::compiler::turboshaft::wasm_wrappers::build_wasm_wrapper;
use crate::src::compiler::turboshaft::zone_with_name::ZoneWithName;
use crate::src::compiler::type_narrowing_reducer::TypeNarrowingReducer;
use crate::src::compiler::typed_optimization::TypedOptimization;
use crate::src::compiler::value_numbering_reducer::ValueNumberingReducer;
use crate::src::compiler::verifier::{CheckInputs, ScheduleVerifier, Verifier, VerifierCodeType, VerifierTyping};
use crate::src::compiler::wasm_compiler::{WasmCompilationData, c_wasm_entry_signature, wasm_assembler_options};
use crate::src::compiler::wasm_compiler_definitions::{
    WasmCallKind, WasmTypeCheckConfig, get_debug_name, get_wasm_call_descriptor,
};
use crate::src::compiler::wasm_escape_analysis::WasmEscapeAnalysis;
use crate::src::compiler::wasm_gc_lowering::WasmGCLowering;
use crate::src::compiler::wasm_gc_operator_reducer::WasmGCOperatorReducer;
use crate::src::compiler::wasm_load_elimination::WasmLoadElimination;
use crate::src::compiler::wasm_typer::WasmTyper;
use crate::src::compiler::zone_stats::{ZoneStats, ZoneStatsScope};
use crate::src::copies::base::logging::cmp_eq_impl_code_gen_result;
use crate::src::copies::lib::memory::{
    make_unique_code_assembler_turboshaft_compilation_job, make_unique_pipeline_compilation_job,
    make_unique_turbofan_pipeline_statistics, make_unique_turboshaft_assembler_builtin_compilation_job,
    make_unique_wasm_turboshaft_wrapper_compilation_job,
};
use crate::src::copies::lib::ostream::{endl, shl_i8};
use crate::src::diagnostics::basic_block_profiler::BuiltinsCallGraph;
use crate::src::diagnostics::code_tracer::{CodeTracer, StreamScope};
use crate::src::execution::isolate::Isolate;
use crate::src::execution::local_isolate::LocalIsolate;
use crate::src::flags::flags::{FlagValues, V8_FLAGS};
use crate::src::handles::handles::{DirectHandle, Handle, HandleScope, direct_handle_tagged};
use crate::src::handles::maybe_handles::MaybeHandle;
use crate::src::heap::heap::Heap;
use crate::src::init::v8::{NO_OOM_DETAILS, V8};
use crate::src::interpreter::interpreter::BytecodeHandlerData;
use crate::src::logging::code_events::{CodeTag, Logger};
use crate::src::logging::counters::{Counters, DelayedCounterUpdates, Histogram};
use crate::src::logging::runtime_call_stats::RuntimeCallStats;
use crate::src::objects::abstract_code::AbstractCode;
use crate::src::objects::bytecode_array::BytecodeArray;
use crate::src::objects::casting::cast;
use crate::src::objects::code::Code;
use crate::src::objects::code_kind::CodeKind;
use crate::src::objects::contexts::NativeContext;
use crate::src::objects::feedback_cell::FeedbackCell;
use crate::src::objects::fixed_primitive_array::PrimitiveArrayBaseTrustedByteArray;
use crate::src::objects::function_kind::is_class_constructor;
use crate::src::objects::heap_object::{HeapObject, is_string};
use crate::src::objects::js_function::JSFunction;
use crate::src::objects::js_objects::JSReceiver;
use crate::src::objects::map::Map;
use crate::src::objects::objects::Object;
use crate::src::objects::oddball::Undefined;
use crate::src::objects::oddball_predicates::is_undefined;
use crate::src::objects::script::Script;
use crate::src::objects::shared_function_info::SharedFunctionInfo;
use crate::src::objects::string::{String, SubStringRange, SubStringRangeIterator};
use crate::src::objects::tagged::{Tagged, TaggedHeapObject, TaggedObject, TaggedSmi, TaggedStringUnion};
use crate::src::objects::union::Union;
use crate::src::roots::roots::ReadOnlyRoots;
use crate::src::tracing::trace_event::{
    ENABLED_FOR_EVENT_CALLBACK_CATEGORY_GROUP_ENABLED_FLAGS, ENABLED_FOR_RECORDING_CATEGORY_GROUP_ENABLED_FLAGS,
    TraceEventHelper,
};
use crate::src::utils::allocation::Malloced;
use crate::src::utils::ostreams::{
    AsEscapedUC16ForJSON, AsReversiblyEscapedUC16, StdoutStream, print_as_escaped_uc16_for_json,
    print_as_reversibly_escaped_uc16,
};
use crate::src::utils::utils::{BytecodeOffset, print_f};
use crate::src::wasm::wasm_module;
use crate::src::wasm::basic_block_calculator::BasicBlockCalculator;
use crate::src::wasm::compilation_environment::{CompilationEnv, WireBytesStorageVtable};
use crate::src::wasm::function_compiler::{WasmCompilationResult, WasmCompilationResultKind};
use crate::src::wasm::module_instantiate::WrapperCompilationInfo;
use crate::src::wasm::turboshaft_graph_interface::build_ts_graph;
use crate::src::wasm::value_type::{CanonicalSig, CanonicalValueType, ValueType};
use crate::src::wasm::wasm_code_coverage::{WasmFunctionCoverageData, WasmModuleCoverageData};
use crate::src::wasm::wasm_code_manager::NativeModule;
use crate::src::wasm::wasm_disassembler::disassemble_function_u8;
use crate::src::wasm::wasm_engine::{WasmEngine, get_wasm_engine};
use crate::src::wasm::wasm_features::{WasmDetectedFeature, WasmDetectedFeatures};
use crate::src::wasm::wasm_module::{ModuleWireBytes, TypeFeedbackStorage, WasmModule};
use crate::src::wasm::wasm_tier::ExecutionTier;
use crate::src::zone::zone::Zone;
use crate::src::zone::zone_containers::{ZoneStack, ZoneVector, ZoneVectorI32PairI32};
use rt::offset_of;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InstructionRangesAsJSON {
    pub sequence: *const InstructionSequence,
    pub instr_origins: *const ZoneVectorI32PairI32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Pipeline {
    pub _empty: u8,
}

pub static PIPELINE_COMPILATION_JOB_ZONE_NAME: rt::Const<[i8; 30]> =
    rt::Const::new(rt::chars(b"pipeline-compilation-job-zone"));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PipelineImpl {
    pub data: *mut TFPipelineData,
}

impl PipelineImpl {
    #[inline]
    pub unsafe fn new(data: *mut TFPipelineData) -> Self { Self { data } }

    #[inline]
    pub unsafe fn data(self) -> *mut TFPipelineData { self.data }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SourcePositionWrapper {
    pub base: Reducer,
    pub reducer: *mut Reducer,
    pub table: *mut SourcePositionTable,
}

impl SourcePositionWrapper {
    #[inline]
    pub unsafe fn new(reducer: *mut Reducer, table: *mut SourcePositionTable) -> Self {
        let mut this = Self { base: Reducer::new(), reducer, table };
        this.base.vptr = &raw const SOURCE_POSITION_WRAPPER_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Reducer::destroy(this as *mut Reducer); }

    #[inline]
    pub unsafe fn reducer_name(this: *const Self) -> *const i8 {
        ((**((*this).reducer as *const *const ReducerVtable)).reducer_name)((*this).reducer)
    }

    #[inline]
    pub unsafe fn reduce(this: *mut Self, node: *mut Node) -> Reduction {
        let pos = SourcePositionTable::get_source_position((*this).table, node);
        let _position = rt::scoped(SourcePositionTableScope::new((*this).table, pos));
        Reducer::reduce((*this).reducer, node, std::ptr::null_mut::<ObserveNodeManager>())
    }

    #[inline]
    pub unsafe fn finalize(this: *mut Self) {
        ((**((*this).reducer as *const *const ReducerVtable)).finalize)((*this).reducer);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SourcePositionWrapperVtable {
    pub destroy: unsafe fn(*mut SourcePositionWrapper),
    pub delete: unsafe fn(*mut SourcePositionWrapper),
    pub reducer_name: unsafe fn(*const SourcePositionWrapper) -> *const i8,
    pub finalize: unsafe fn(*mut SourcePositionWrapper),
    pub reduce: unsafe fn(*mut SourcePositionWrapper, *mut Node) -> Reduction,
}

pub static SOURCE_POSITION_WRAPPER_VTABLE: rt::Const<(rt::VTable<SourcePositionWrapperVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: SourcePositionWrapperVtable {
            destroy: SourcePositionWrapper::destroy,
            delete: |p0| unsafe {
                SourcePositionWrapper::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            reducer_name: SourcePositionWrapper::reducer_name,
            finalize: SourcePositionWrapper::finalize,
            reduce: SourcePositionWrapper::reduce,
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NodeOriginsWrapper {
    pub base: Reducer,
    pub reducer: *mut Reducer,
    pub table: *mut NodeOriginTable,
}

impl NodeOriginsWrapper {
    #[inline]
    pub unsafe fn new(reducer: *mut Reducer, table: *mut NodeOriginTable) -> Self {
        let mut this = Self { base: Reducer::new(), reducer, table };
        this.base.vptr = &raw const NODE_ORIGINS_WRAPPER_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Reducer::destroy(this as *mut Reducer); }

    #[inline]
    pub unsafe fn reducer_name(this: *const Self) -> *const i8 {
        ((**((*this).reducer as *const *const ReducerVtable)).reducer_name)((*this).reducer)
    }

    #[inline]
    pub unsafe fn reduce(this: *mut Self, node: *mut Node) -> Reduction {
        let _position = rt::scoped(NodeOriginTableScope::new((*this).table, Self::reducer_name(this), node));
        Reducer::reduce((*this).reducer, node, std::ptr::null_mut::<ObserveNodeManager>())
    }

    #[inline]
    pub unsafe fn finalize(this: *mut Self) {
        ((**((*this).reducer as *const *const ReducerVtable)).finalize)((*this).reducer);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NodeOriginsWrapperVtable {
    pub destroy: unsafe fn(*mut NodeOriginsWrapper),
    pub delete: unsafe fn(*mut NodeOriginsWrapper),
    pub reducer_name: unsafe fn(*const NodeOriginsWrapper) -> *const i8,
    pub finalize: unsafe fn(*mut NodeOriginsWrapper),
    pub reduce: unsafe fn(*mut NodeOriginsWrapper, *mut Node) -> Reduction,
}

pub static NODE_ORIGINS_WRAPPER_VTABLE: rt::Const<(rt::VTable<NodeOriginsWrapperVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: NodeOriginsWrapperVtable {
            destroy: NodeOriginsWrapper::destroy,
            delete: |p0| unsafe {
                NodeOriginsWrapper::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            reducer_name: NodeOriginsWrapper::reducer_name,
            finalize: NodeOriginsWrapper::finalize,
            reduce: NodeOriginsWrapper::reduce,
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PipelineRunScope {
    pub phase_scope: PhaseScope,
    pub zone_scope: ZoneStatsScope,
    pub origin_scope: NodeOriginTablePhaseScope,
}

impl PipelineRunScope {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        NodeOriginTablePhaseScope::destroy(&raw mut (*this).origin_scope);
        ZoneStatsScope::destroy(&raw mut (*this).zone_scope);
        PhaseScope::destroy(&raw mut (*this).phase_scope);
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self, data: *mut TFPipelineData, phase_name: *const i8) {
        (*this).phase_scope = PhaseScope::new(TFPipelineData::pipeline_statistics(data), phase_name);
        (*this).zone_scope = ZoneStatsScope::new(TFPipelineData::zone_stats(data), phase_name, false);
        NodeOriginTablePhaseScope::construct(
            &raw mut (*this).origin_scope,
            TFPipelineData::node_origins(data),
            phase_name,
        );
    }

    #[inline]
    pub unsafe fn zone(this: *mut Self) -> *mut Zone { ZoneStatsScope::zone(&raw mut (*this).zone_scope) }
}

impl rt::Destroy for PipelineRunScope {
    #[inline(always)]
    unsafe fn destroy(this: *mut PipelineRunScope) { PipelineRunScope::destroy(this) }
}

/// LocalIsolateScope encapsulates the phase where persistent handles are
/// attached to the LocalHeap inside {local_isolate}.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct LocalIsolateScope {
    pub broker: *mut JSHeapBroker,
    pub info: *mut OptimizedCompilationInfo,
}

impl LocalIsolateScope {
    #[inline]
    pub unsafe fn new(
        broker: *mut JSHeapBroker,
        info: *mut OptimizedCompilationInfo,
        local_isolate: *mut LocalIsolate,
    ) -> Self {
        let this = Self { broker, info };
        JSHeapBroker::attach_local_isolate(this.broker, this.info, local_isolate);
        TickCounter::attach_local_heap(
            OptimizedCompilationInfo::tick_counter(this.info),
            LocalIsolate::heap(local_isolate),
        );
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        TickCounter::detach_local_heap(OptimizedCompilationInfo::tick_counter((*this).info));
        JSHeapBroker::detach_local_isolate((*this).broker, (*this).info);
    }
}

impl rt::Destroy for LocalIsolateScope {
    #[inline(always)]
    unsafe fn destroy(this: *mut LocalIsolateScope) { LocalIsolateScope::destroy(this) }
}

pub unsafe fn print_function_source(
    info: *mut OptimizedCompilationInfo,
    isolate: *mut Isolate,
    source_id: i32,
    shared: DirectHandle<SharedFunctionInfo>,
) {
    if !is_undefined(SharedFunctionInfo::script(shared.arrow().arrow().arrow())) {
        let script = DirectHandle::<Script>::with_object(
            cast::<TaggedHeapObject, Tagged<Script>, Script, HeapObject>(SharedFunctionInfo::script(
                shared.arrow().arrow().arrow(),
            )),
            isolate,
        );
        if !is_undefined(Script::source(script.arrow().arrow().arrow()).base) {
            rt::object!(tracing_scope = StreamScope::construct(Isolate::get_code_tracer(isolate)));
            let source_name = Script::name(script.arrow().arrow().arrow());
            let os = StreamScope::stream(tracing_scope);
            print_str(os, c"--- FUNCTION SOURCE (".as_ptr());
            if is_string(source_name) {
                print_str(
                    print_str(
                        os,
                        rt::scoped(String::to_c_string(
                            cast::<TaggedObject, Tagged<String>, String, Object>(source_name).arrow(),
                            std::ptr::null_mut::<usize>(),
                        ))
                        .0
                        .get(),
                    ),
                    c":".as_ptr(),
                );
            }
            print_str(
                print_str(os, rt::scoped(SharedFunctionInfo::debug_name_c_str(shared.arrow().arrow().arrow())).0.get()),
                c") id{".as_ptr(),
            );
            print_str(
                basic_ostream::shl_i32(
                    print_str(
                        basic_ostream::shl_i32(os, OptimizedCompilationInfo::optimization_id(info)),
                        c",".as_ptr(),
                    ),
                    source_id,
                ),
                c"} start{".as_ptr(),
            );
            print_str(
                basic_ostream::shl_i32(os, SharedFunctionInfo::start_position(shared.arrow().arrow().arrow())),
                c"} ---\n".as_ptr(),
            );
            let no_gc = PerThreadAssertScopeEmpty::<false>::new();
            let start = SharedFunctionInfo::start_position(shared.arrow().arrow().arrow());
            let len = SharedFunctionInfo::end_position(shared.arrow().arrow().arrow()).wrapping_sub(start);
            let mut source = SubStringRange::new(
                cast::<TaggedStringUnion, Tagged<String>, String, Union<String, Undefined>>(Script::source(
                    script.arrow().arrow().arrow(),
                )),
                &raw const no_gc,
                start,
                len,
            );
            {
                let mut begin = rt::room!(SubStringRangeIterator);
                SubStringRange::begin(&raw mut begin, &raw mut source);
                let mut end = rt::room!(SubStringRangeIterator);
                SubStringRange::end(&raw mut end, &raw mut source);
                while SubStringRangeIterator::ne(&raw const begin, &raw const end) {
                    let c = SubStringRangeIterator::deref(&raw mut begin);
                    print_as_reversibly_escaped_uc16(os, &AsReversiblyEscapedUC16::new(c));
                    SubStringRangeIterator::inc(&raw mut begin);
                }
            }
            print_str(os, c"\n--- END ---\n".as_ptr());
        }
    }
}

/// Print information for the given inlining: which function was inlined and
/// where the inlining occurred.
pub unsafe fn print_inlined_function_info(
    info: *mut OptimizedCompilationInfo,
    isolate: *mut Isolate,
    source_id: i32,
    inlining_id: i32,
    h: *const InlinedFunctionHolder,
) {
    rt::object!(tracing_scope = StreamScope::construct(Isolate::get_code_tracer(isolate)));
    let os = StreamScope::stream(tracing_scope);
    print_str(
        basic_ostream::shl_i32(
            print_str(
                basic_ostream::shl_i32(
                    print_str(
                        basic_ostream::shl_i32(
                            print_str(
                                print_str(
                                    print_str(os, c"INLINE (".as_ptr()),
                                    rt::scoped(SharedFunctionInfo::debug_name_c_str((*h).shared_info.arrow().arrow()))
                                        .0
                                        .get(),
                                ),
                                c") id{".as_ptr(),
                            ),
                            OptimizedCompilationInfo::optimization_id(info),
                        ),
                        c",".as_ptr(),
                    ),
                    source_id,
                ),
                c"} AS ".as_ptr(),
            ),
            inlining_id,
        ),
        c" AT ".as_ptr(),
    );
    let position = (*h).position.position;
    if position.is_known() {
        print_str(
            basic_ostream::shl_i32(
                print_str(basic_ostream::shl_i32(print_str(os, c"<".as_ptr()), position.inlining_id()), c":".as_ptr()),
                position.script_offset(),
            ),
            c">".as_ptr(),
        );
    } else {
        print_str(os, c"<?>".as_ptr());
    }
    basic_ostream::shl(os, Some(endl));
}

/// Print the source of all functions that participated in this optimizing
/// compilation. For inlined functions print source position of their inlining.
pub unsafe fn print_participating_source(info: *mut OptimizedCompilationInfo, isolate: *mut Isolate) {
    rt::object!(
        id_assigner = SourceIdAssigner::construct(VectorInlinedFunctionHolder::size(
            OptimizedCompilationInfo::inlined_functions(info)
        ))
    );
    print_function_source(
        info,
        isolate,
        -1,
        DirectHandle::<SharedFunctionInfo>::from_handle(OptimizedCompilationInfo::shared_info(info)),
    );
    let inlined = OptimizedCompilationInfo::inlined_functions(info) as *const VectorInlinedFunctionHolder;
    let mut id: u32 = 0;
    while (id as usize) < VectorInlinedFunctionHolder::size(inlined) {
        let source_id = SourceIdAssigner::get_id_for(
            id_assigner,
            (*VectorInlinedFunctionHolder::index_const(inlined, id as usize)).shared_info,
        );
        print_function_source(
            info,
            isolate,
            source_id,
            DirectHandle::<SharedFunctionInfo>::from_handle(
                (*VectorInlinedFunctionHolder::index_const(inlined, id as usize)).shared_info,
            ),
        );
        print_inlined_function_info(
            info,
            isolate,
            source_id,
            id as i32,
            VectorInlinedFunctionHolder::index_const(inlined, id as usize),
        );
        id = id.wrapping_add(1);
    }
}

pub unsafe fn trace_schedule_and_verify(
    info: *mut OptimizedCompilationInfo,
    data: *mut TFPipelineData,
    schedule: *mut Schedule,
    phase_name: *const i8,
) {
    trace_schedule(info, data, schedule, phase_name);
    if (*V8_FLAGS.p()).turbo_verify.to_bool() {
        ScheduleVerifier::run(schedule);
    }
}

pub unsafe fn add_reducer(data: *mut TFPipelineData, graph_reducer: *mut GraphReducer, mut reducer: *mut Reducer) {
    if OptimizedCompilationInfo::source_positions(TFPipelineData::info(data)) {
        let wrapper = Zone::make::<SourcePositionWrapper>(
            TFPipelineData::graph_zone(data),
            SourcePositionWrapper::new(reducer, TFPipelineData::source_positions(data)),
        );
        reducer = wrapper as *mut Reducer;
    }
    if OptimizedCompilationInfo::trace_turbo_json(TFPipelineData::info(data)) {
        let wrapper = Zone::make::<NodeOriginsWrapper>(
            TFPipelineData::graph_zone(data),
            NodeOriginsWrapper::new(reducer, TFPipelineData::node_origins(data)),
        );
        reducer = wrapper as *mut Reducer;
    }
    GraphReducer::add_reducer(graph_reducer, reducer);
}

pub unsafe fn create_pipeline_statistics(
    script: DirectHandle<Script>,
    info: *mut OptimizedCompilationInfo,
    isolate: *mut Isolate,
    zone_stats: *mut ZoneStats,
) -> *mut TurbofanPipelineStatistics {
    let mut pipeline_statistics: *mut TurbofanPipelineStatistics = std::ptr::null_mut::<TurbofanPipelineStatistics>();
    let mut trace_event_unique_category_group_enabled =
        acquire_load_isize(TRACE_EVENT_UNIQUE_ATOMIC413.p()) as usize as *const u8;
    if trace_event_unique_category_group_enabled.is_null() {
        let object = TraceEventHelper::get_tracing_controller();
        trace_event_unique_category_group_enabled = ((**(object as *const *const TracingControllerVtable))
            .get_category_group_enabled)(
            object, c"disabled-by-default-v8.turbofan".as_ptr()
        );
        release_store_isize(
            TRACE_EVENT_UNIQUE_ATOMIC413.p(),
            trace_event_unique_category_group_enabled as usize as isize,
        );
    }
    let tracing_enabled = (relaxed_load_i8(trace_event_unique_category_group_enabled as *const i8) as i32
        & (ENABLED_FOR_RECORDING_CATEGORY_GROUP_ENABLED_FLAGS as i32
            | ENABLED_FOR_EVENT_CALLBACK_CATEGORY_GROUP_ENABLED_FLAGS as i32))
        != 0;
    if tracing_enabled || (*V8_FLAGS.p()).turbo_stats.to_bool() || (*V8_FLAGS.p()).turbo_stats_nvp.to_bool() {
        let p = Malloced::operator_new(size_of::<TurbofanPipelineStatistics>()) as *mut TurbofanPipelineStatistics;
        TurbofanPipelineStatistics::construct(p, info, Isolate::get_turbo_statistics(isolate), zone_stats);
        pipeline_statistics = p;
        TurbofanPipelineStatistics::begin_phase_kind(pipeline_statistics, c"V8.TFInitializing".as_ptr());
    }
    if OptimizedCompilationInfo::trace_turbo_json(info) {
        rt::object!(json_of = TurboJsonFile::construct(info, ios_base::TRUNC));
        print_str(json_of as *mut basic_ostream, c"{\"function\" : ".as_ptr());
        json_print_function_source(
            json_of as *mut basic_ostream,
            -1,
            OptimizedCompilationInfo::get_debug_name(info),
            script,
            isolate,
            DirectHandle::<SharedFunctionInfo>::from_handle(OptimizedCompilationInfo::shared_info(info)),
            false,
        );
        print_str(json_of as *mut basic_ostream, c",\n\"phases\":[".as_ptr());
    }
    pipeline_statistics
}

pub static TRACE_EVENT_UNIQUE_ATOMIC413: rt::Global<isize> = rt::Global::new(0);

pub unsafe fn create_pipeline_statistics_wasm_compilation_data(
    compilation_data: *mut WasmCompilationData,
    wasm_module: *const WasmModule,
    info: *mut OptimizedCompilationInfo,
    zone_stats: *mut ZoneStats,
) -> *mut TurbofanPipelineStatistics {
    let mut pipeline_statistics: *mut TurbofanPipelineStatistics = std::ptr::null_mut::<TurbofanPipelineStatistics>();
    let mut trace_event_unique_category_group_enabled =
        acquire_load_isize(TRACE_EVENT_UNIQUE_ATOMIC438.p()) as usize as *const u8;
    if trace_event_unique_category_group_enabled.is_null() {
        let object = TraceEventHelper::get_tracing_controller();
        trace_event_unique_category_group_enabled = ((**(object as *const *const TracingControllerVtable))
            .get_category_group_enabled)(
            object, c"disabled-by-default-v8.wasm.turbofan".as_ptr()
        );
        release_store_isize(
            TRACE_EVENT_UNIQUE_ATOMIC438.p(),
            trace_event_unique_category_group_enabled as usize as isize,
        );
    }
    let tracing_enabled = (relaxed_load_i8(trace_event_unique_category_group_enabled as *const i8) as i32
        & (ENABLED_FOR_RECORDING_CATEGORY_GROUP_ENABLED_FLAGS as i32
            | ENABLED_FOR_EVENT_CALLBACK_CATEGORY_GROUP_ENABLED_FLAGS as i32))
        != 0;
    if tracing_enabled || (*V8_FLAGS.p()).turbo_stats_wasm.to_bool() {
        let p = Malloced::operator_new(size_of::<TurbofanPipelineStatistics>()) as *mut TurbofanPipelineStatistics;
        TurbofanPipelineStatistics::construct(
            p,
            info,
            WasmEngine::get_or_create_turbo_statistics(get_wasm_engine()),
            zone_stats,
        );
        pipeline_statistics = p;
        TurbofanPipelineStatistics::begin_phase_kind(pipeline_statistics, c"V8.WasmInitializing".as_ptr());
    }
    if OptimizedCompilationInfo::trace_turbo_json(info) {
        rt::object!(json_of = TurboJsonFile::construct(info, ios_base::TRUNC));
        rt::scoped!(UniquePtrI8Array, function_name = OptimizedCompilationInfo::get_debug_name(info));
        print_str(
            print_str(print_str(json_of as *mut basic_ostream, c"{\"function\":\"".as_ptr()), function_name.get()),
            c"\", \"source\":\"".as_ptr(),
        );
        rt::object!(disassembly = basic_ostringstream::construct());
        rt::scoped!(VectorU32Allocator, source_positions = VectorU32Allocator::new());
        let function_bytes = ConstVector::<u8>::with_data(
            (*(*compilation_data).func_body).start,
            WasmCompilationData::body_size(compilation_data),
        );
        let mut module_bytes = ConstVector::<u8>::with_data(std::ptr::null::<u8>(), 0);
        let mut maybe_wire_bytes: optional<ModuleWireBytes> =
            ((**((*compilation_data).wire_bytes_storage as *const *const WireBytesStorageVtable)).get_module_bytes)(
                (*compilation_data).wire_bytes_storage,
            );
        if optional::<ModuleWireBytes>::to_bool_2(&raw const maybe_wire_bytes) {
            module_bytes = (*optional::<ModuleWireBytes>::arrow_mut(&raw mut maybe_wire_bytes)).module_bytes();
        }
        disassemble_function_u8(
            wasm_module,
            (*compilation_data).func_index,
            function_bytes,
            module_bytes,
            (*(*compilation_data).func_body).offset,
            disassembly as *mut basic_ostream,
            &raw mut source_positions,
        );
        {
            let mut range = rt::room!(basic_string<i8>);
            basic_ostringstream::str(&raw mut range, disassembly);
            let _range = rt::guard(&raw mut range);
            for c in
                rt::each(<basic_string<i8>>::begin(&raw mut range).__i, <basic_string<i8>>::end(&raw mut range).__i)
            {
                print_as_escaped_uc16_for_json(json_of as *mut basic_ostream, &AsEscapedUC16ForJSON::new(*c as u16));
            }
        }
        print_str(json_of as *mut basic_ostream, c"\",\n\"sourceLineToBytecodePosition\" : [".as_ptr());
        let mut insert_comma = false;
        for val in rt::values(
            VectorU32Allocator::begin(&raw mut source_positions).__i,
            VectorU32Allocator::end(&raw mut source_positions).__i,
        ) {
            if insert_comma {
                print_str(json_of as *mut basic_ostream, c", ".as_ptr());
            }
            basic_ostream::shl_u32(json_of as *mut basic_ostream, val);
            insert_comma = true;
        }
        print_str(json_of as *mut basic_ostream, c"],\n\"phases\":[".as_ptr());
    }
    pipeline_statistics
}

pub static TRACE_EVENT_UNIQUE_ATOMIC438: rt::Global<isize> = rt::Global::new(0);

pub unsafe fn generate_code_from_turboshaft_graph(
    linkage: *mut Linkage,
    turboshaft_pipeline: *mut pipelines::Pipeline,
    turbofan_pipeline: *mut PipelineImpl,
    mut osr_helper: shared_ptr<OsrHelper>,
) -> bool {
    let _osr_helper = rt::guard(&raw mut osr_helper);
    let turboshaft_data = pipelines::Pipeline::data(turboshaft_pipeline);
    PipelineData::initialize_codegen_component(
        turboshaft_data,
        <shared_ptr<OsrHelper>>::new_copy(osr_helper),
        std::ptr::null_mut::<JumpOptimizationInfo>(),
    );
    rt::scoped!(ClearComponentsOnFailureScope, clear_on_failure = ClearComponentsOnFailureScope::new(turboshaft_data));
    // Run Turboshaft instruction selection.
    if !pipelines::Pipeline::prepare_for_instruction_selection(
        turboshaft_pipeline,
        std::ptr::null::<ProfileDataFromFile>(),
    ) {
        return false;
    }
    if !pipelines::Pipeline::select_instructions(turboshaft_pipeline, linkage) {
        return false;
    }
    // We can release the graph now.
    PipelineData::clear_graph_component(turboshaft_data);
    if !pipelines::Pipeline::allocate_registers(turboshaft_pipeline, Linkage::get_incoming_descriptor(linkage)) {
        return false;
    }
    if !pipelines::Pipeline::assemble_code(turboshaft_pipeline, linkage) {
        return false;
    }
    ClearComponentsOnFailureScope::mark_succeeded(&raw mut clear_on_failure);
    true
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PipelineCompilationJob {
    pub base: TurbofanCompilationJob,
    pub zone: optional_2<Zone, OptionalMoveBaseZone>,
    pub zone_stats: ZoneStats,
    pub compilation_info: OptimizedCompilationInfo,
    pub state: optional_2<PipelineState, OptionalMoveBasePipelineState>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PipelineState {
    pub pipeline_statistics: UniquePtrTurbofanPipelineStatistics,
    pub data: TFPipelineData,
    pub turboshaft_data: PipelineData,
    pub pipeline: PipelineImpl,
    pub linkage: *mut Linkage,
}

impl PipelineState {
    #[inline]
    pub unsafe fn construct(
        this: *mut Self,
        isolate: *mut Isolate,
        shared_info: Handle<SharedFunctionInfo>,
        compilation_info: *mut OptimizedCompilationInfo,
        zone_stats: *mut ZoneStats,
    ) {
        (*this).pipeline_statistics = UniquePtrTurbofanPipelineStatistics::with_p(create_pipeline_statistics(
            direct_handle_tagged::<Tagged<Script>, Script>(
                cast::<TaggedHeapObject, Tagged<Script>, Script, HeapObject>(SharedFunctionInfo::script(
                    shared_info.arrow().arrow(),
                )),
                isolate,
            ),
            compilation_info,
            isolate,
            zone_stats,
        ));
        TFPipelineData::construct(
            &raw mut (*this).data,
            zone_stats,
            isolate,
            compilation_info,
            (*this).pipeline_statistics.get(),
        );
        PipelineData::construct(
            &raw mut (*this).turboshaft_data,
            zone_stats,
            TurboshaftPipelineKind::JS,
            isolate,
            compilation_info,
            &AssemblerOptions::default(isolate),
            NO_SOURCE_POSITION,
        );
        (*this).pipeline = PipelineImpl::new(&raw mut (*this).data);
        (*this).linkage = std::ptr::null_mut::<Linkage>();
        PipelineData::set_pipeline_statistics(&raw mut (*this).turboshaft_data, (*this).pipeline_statistics.get());
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        PipelineData::destroy(&raw mut (*this).turboshaft_data);
        TFPipelineData::destroy(&raw mut (*this).data);
        UniquePtrTurbofanPipelineStatistics::destroy_8::<Malloced>(&raw mut (*this).pipeline_statistics);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PipelineCompilationJobVtable {
    pub destroy: unsafe fn(*mut PipelineCompilationJob),
    pub delete: unsafe fn(*mut PipelineCompilationJob),
    pub prepare_job_impl: unsafe fn(*mut PipelineCompilationJob, *mut Isolate) -> u32,
    pub execute_job_impl: unsafe fn(*mut PipelineCompilationJob, *mut RuntimeCallStats, *mut LocalIsolate) -> u32,
    pub finalize_job_impl: unsafe fn(*mut PipelineCompilationJob, *mut Isolate) -> u32,
    pub finalize_order: unsafe fn(*const PipelineCompilationJob) -> i32,
}

pub static PIPELINE_COMPILATION_JOB_VTABLE: rt::Const<(rt::VTable<PipelineCompilationJobVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: PipelineCompilationJobVtable {
            destroy: PipelineCompilationJob::destroy,
            delete: |p0| unsafe {
                PipelineCompilationJob::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            prepare_job_impl: |p0, p1| unsafe { PipelineCompilationJob::prepare_job_impl(p0, p1) as u32 },
            execute_job_impl: |p0, p1, p2| unsafe { PipelineCompilationJob::execute_job_impl(p0, p1, p2) as u32 },
            finalize_job_impl: |p0, p1| unsafe { PipelineCompilationJob::finalize_job_impl(p0, p1) as u32 },
            finalize_order: |p0| unsafe { TurbofanCompilationJob::finalize_order(p0 as *const TurbofanCompilationJob) },
        },
    },));

impl Destroy<(), (), (), 0, 0, 0> for PipelineState {
    #[inline(always)]
    unsafe fn destroy(this: *mut Self) { PipelineState::destroy(this) }
}

impl PipelineCompilationJob {
    pub unsafe fn construct(
        this: *mut Self,
        isolate: *mut Isolate,
        shared_info: Handle<SharedFunctionInfo>,
        function: Handle<JSFunction>,
        osr_offset: BytecodeOffset,
        code_kind: CodeKind,
    ) {
        *(this as *mut *const rt::Table) = &raw const PIPELINE_COMPILATION_JOB_VTABLE.0.0.slots as *const rt::Table;
        TurbofanCompilationJob::construct(
            this as *mut TurbofanCompilationJob,
            isolate,
            &raw mut (*this).compilation_info,
            CompilationJobState::ReadyToPrepare,
        );
        *(this as *mut *const rt::Table) = &raw const PIPELINE_COMPILATION_JOB_VTABLE.0.0.slots as *const rt::Table;
        optional_2::<Zone, OptionalMoveBaseZone>::construct_with_in_place_t::<30>(
            &raw mut (*this).zone,
            IN_PLACE,
            Isolate::allocator(isolate),
            PIPELINE_COMPILATION_JOB_ZONE_NAME.p(),
        );
        ZoneStats::construct(&raw mut (*this).zone_stats, Isolate::allocator(isolate));
        OptimizedCompilationInfo::construct_with_zone_and_osr_offset(
            &raw mut (*this).compilation_info,
            optional_2::<Zone, OptionalMoveBaseZone>::deref_mut_2(&raw mut (*this).zone),
            isolate,
            shared_info,
            function,
            code_kind,
            osr_offset,
        );
        optional_2::<PipelineState, OptionalMoveBasePipelineState>::construct_with_in_place_t(
            &raw mut (*this).state,
            IN_PLACE,
            isolate,
            shared_info,
            TurbofanCompilationJob::compilation_info(this as *const TurbofanCompilationJob),
            &raw mut (*this).zone_stats,
        );
    }

    pub unsafe fn destroy(this: *mut Self) {
        optional_2::<PipelineState, OptionalMoveBasePipelineState>::destroy(&raw mut (*this).state);
        OptimizedCompilationInfo::destroy(&raw mut (*this).compilation_info);
        ZoneStats::destroy(&raw mut (*this).zone_stats);
        optional_2::<Zone, OptionalMoveBaseZone>::destroy(&raw mut (*this).zone);
        TurbofanCompilationJob::destroy(this as *mut TurbofanCompilationJob);
    }
}

pub unsafe fn trace_schedule(
    info: *mut OptimizedCompilationInfo,
    data: *mut TFPipelineData,
    schedule: *mut Schedule,
    phase_name: *const i8,
) {
    if OptimizedCompilationInfo::trace_turbo_json(info) {
        rt::object!(scope = UnparkedScopeIfNeeded::construct(TFPipelineData::broker(data), true));
        rt::object!(json_of = TurboJsonFile::construct(info, ios_base::APP));
        print_str(
            print_str(
                print_str(print_str(json_of as *mut basic_ostream, c"{\"name\":\"".as_ptr()), phase_name),
                c"\",\"type\":\"schedule\"".as_ptr(),
            ),
            c",\"data\":\"".as_ptr(),
        );
        rt::object!(schedule_stream = basic_stringstream::construct());
        print_schedule(
            (schedule_stream as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
            schedule,
        );
        let mut schedule_string = rt::room!(basic_string<i8>);
        basic_stringstream::str(&raw mut schedule_string, schedule_stream);
        let _schedule_string = rt::guard(&raw mut schedule_string);
        for c in rt::each(
            <basic_string<i8>>::begin(&raw mut schedule_string).__i,
            <basic_string<i8>>::end(&raw mut schedule_string).__i,
        ) {
            print_as_escaped_uc16_for_json(json_of as *mut basic_ostream, &AsEscapedUC16ForJSON::new(*c as u16));
        }
        print_str(json_of as *mut basic_ostream, c"\"},\n".as_ptr());
    }
    if OptimizedCompilationInfo::trace_turbo_graph(info) || (*V8_FLAGS.p()).trace_turbo_scheduler.to_bool() {
        rt::object!(scope = UnparkedScopeIfNeeded::construct(TFPipelineData::broker(data), true));
        rt::object!(tracing_scope = StreamScope::construct(TFPipelineData::get_code_tracer(data)));
        print_schedule(
            print_str(
                print_str(print_str(StreamScope::stream(tracing_scope), c"----- ".as_ptr()), phase_name),
                c" -----\n".as_ptr(),
            ),
            schedule,
        );
    }
}

/// Print the code after compiling it.
pub unsafe fn print_code(isolate: *mut Isolate, code: DirectHandle<Code>, info: *mut OptimizedCompilationInfo) {
    if (*V8_FLAGS.p()).print_opt_source.to_bool() && OptimizedCompilationInfo::is_optimizing(info) {
        print_participating_source(info, isolate);
    }
}

/// The CheckMaps node can migrate objects with deprecated maps. Afterwards, we
/// check the resulting object against a fixed list of maps known at compile
/// time. This is problematic if we made any assumptions about an object with the
/// deprecated map, as it now changed shape. Therefore, we want to avoid
/// embedding deprecated maps, as objects with these maps can be changed by
/// CheckMaps.
/// The following code only checks for deprecated maps at the end of compilation,
/// but doesn't protect us against the embedded maps becoming deprecated later.
/// However, this is enough, since if the map becomes deprecated later, it will
/// migrate to a new map not yet known at compile time, so if we migrate to it as
/// part of a CheckMaps, this check will always fail afterwards and deoptimize.
/// This in turn relies on a runtime invariant that map migrations always target
/// newly allocated maps.
pub unsafe fn check_no_deprecated_maps(maps: ConstVector<Handle<Map>>) -> bool {
    for at_1 in rt::each(maps.begin(), maps.end()) {
        let map = DirectHandle::<Map>::from_handle(*at_1);
        if Map::is_deprecated(map.arrow().arrow().arrow()) {
            return false;
        }
    }
    true
}

/// Ensure that the RuntimeStats table is set on the PipelineData for
/// duration of the job phase and unset immediately afterwards. Each job
/// needs to set the correct RuntimeCallStats table depending on whether it
/// is running on a background or foreground thread.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct PipelineJobScope {
    pub high_throughput_scope: HighAllocationThroughputScope,
    pub data: *mut TFPipelineData,
    pub turboshaft_data: *mut PipelineData,
    pub current_broker: CurrentHeapBrokerScope,
}

impl PipelineJobScope {
    #[inline]
    pub unsafe fn new(data: *mut TFPipelineData, stats: *mut RuntimeCallStats) -> Self {
        let this = Self {
            high_throughput_scope: HighAllocationThroughputScope::new(V8::get_current_platform()),
            data,
            turboshaft_data: std::ptr::null_mut::<PipelineData>(),
            current_broker: rt::room!(CurrentHeapBrokerScope),
        };
        _ = CurrentHeapBrokerScope::new(TFPipelineData::broker(this.data));
        TFPipelineData::set_runtime_call_stats(this.data, stats);
        this
    }

    #[inline]
    pub unsafe fn with_turboshaft_data(turboshaft_data: *mut PipelineData, stats: *mut RuntimeCallStats) -> Self {
        let this = Self {
            high_throughput_scope: HighAllocationThroughputScope::new(V8::get_current_platform()),
            data: std::ptr::null_mut::<TFPipelineData>(),
            turboshaft_data,
            current_broker: rt::room!(CurrentHeapBrokerScope),
        };
        _ = CurrentHeapBrokerScope::new(PipelineData::broker(this.turboshaft_data));
        PipelineData::set_runtime_call_stats(this.turboshaft_data, stats);
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        if !(*this).data.is_null() {
            TFPipelineData::set_runtime_call_stats((*this).data, std::ptr::null_mut::<RuntimeCallStats>());
        }
        if !(*this).turboshaft_data.is_null() {
            PipelineData::set_runtime_call_stats((*this).turboshaft_data, std::ptr::null_mut::<RuntimeCallStats>());
        }
        HighAllocationThroughputScope::destroy(&raw mut (*this).high_throughput_scope);
    }
}

impl rt::Destroy for PipelineJobScope {
    #[inline(always)]
    unsafe fn destroy(this: *mut PipelineJobScope) { PipelineJobScope::destroy(this) }
}

impl PipelineCompilationJob {
    pub unsafe fn prepare_job_impl(this: *mut Self, isolate: *mut Isolate) -> CompilationJobStatus {
        // Ensure that the RuntimeCallStats table of main thread is available for
        // phases happening during prepare_job.
        let _scope = rt::scoped(PipelineJobScope::new(
            &raw mut (*optional_2::<PipelineState, OptionalMoveBasePipelineState>::arrow_mut(&raw mut (*this).state))
                .data,
            Counters::runtime_call_stats(Isolate::counters(isolate)),
        ));
        {
            rt::temp!(t, UniquePtrI8Array);
            rt::temp!(t_2, basic_string<i8>);
            OptimizedCompilationInfo::set_debug_name(
                TurbofanCompilationJob::compilation_info(this as *const TurbofanCompilationJob),
                {
                    <basic_string<i8>>::construct_with_s(
                        t_2.p(),
                        (*{
                            *t.p() = OptimizedCompilationInfo::get_debug_name(
                                TurbofanCompilationJob::compilation_info(this as *const TurbofanCompilationJob),
                            );
                            t.live()
                        })
                        .get(),
                        rt::zeroed!(allocator<i8>),
                    );
                    t_2.live()
                },
            );
        }
        if BytecodeArray::length(
            OptimizedCompilationInfo::bytecode_array(TurbofanCompilationJob::compilation_info(
                this as *const TurbofanCompilationJob,
            ))
            .arrow()
            .arrow(),
        ) > (*V8_FLAGS.p()).max_optimized_bytecode_size.to_i32()
        {
            return TurbofanCompilationJob::abort_optimization(
                this as *mut TurbofanCompilationJob,
                BailoutReason::FunctionTooBig,
            );
        }
        // TODO(victorgomes): We can remove this compilation option. This should
        // always be true.
        OptimizedCompilationInfo::set_bailout_on_uninitialized(TurbofanCompilationJob::compilation_info(
            this as *const TurbofanCompilationJob,
        ));
        if (*V8_FLAGS.p()).turbo_loop_peeling.to_bool() {
            OptimizedCompilationInfo::set_loop_peeling(TurbofanCompilationJob::compilation_info(
                this as *const TurbofanCompilationJob,
            ));
        }
        if (*V8_FLAGS.p()).turbo_inlining.to_bool() {
            OptimizedCompilationInfo::set_inlining(TurbofanCompilationJob::compilation_info(
                this as *const TurbofanCompilationJob,
            ));
        }
        if (*V8_FLAGS.p()).turbo_allocation_folding.to_bool() {
            OptimizedCompilationInfo::set_allocation_folding(TurbofanCompilationJob::compilation_info(
                this as *const TurbofanCompilationJob,
            ));
        }
        // Determine whether to specialize the code for the function's context.
        // We can't do this in the case of OSR, because we want to cache the
        // generated code on the native context keyed on SharedFunctionInfo.
        // TODO(mythria): Check if it is better to key the OSR cache on JSFunction and
        // allow context specialization for OSR code.
        if !SharedFunctionInfo::function_context_independent_compiled(
            OptimizedCompilationInfo::shared_info(TurbofanCompilationJob::compilation_info(
                this as *const TurbofanCompilationJob,
            ))
            .arrow()
            .arrow(),
        ) && HeapObject::map(
            JSFunction::raw_feedback_cell(
                OptimizedCompilationInfo::closure(TurbofanCompilationJob::compilation_info(
                    this as *const TurbofanCompilationJob,
                ))
                .arrow()
                .arrow(),
            )
            .arrow() as *const HeapObject,
        )
        .base
        .base
        .eq(ReadOnlyRoots::from_isolate(isolate).one_closure_cell_map().base.base.base)
            && !OptimizedCompilationInfo::is_osr(TurbofanCompilationJob::compilation_info(
                this as *const TurbofanCompilationJob,
            ))
        {
            OptimizedCompilationInfo::set_function_context_specializing(TurbofanCompilationJob::compilation_info(
                this as *const TurbofanCompilationJob,
            ));
            TFPipelineData::choose_specialization_context(
                &raw mut (*optional_2::<PipelineState, OptionalMoveBasePipelineState>::arrow_mut(
                    &raw mut (*this).state,
                ))
                .data,
            );
        } else if (*V8_FLAGS.p()).always_specialize_for_script_context.to_bool()
            && !OptimizedCompilationInfo::is_osr(TurbofanCompilationJob::compilation_info(
                this as *const TurbofanCompilationJob,
            ))
        {
            TFPipelineData::choose_specialization_context(
                &raw mut (*optional_2::<PipelineState, OptionalMoveBasePipelineState>::arrow_mut(
                    &raw mut (*this).state,
                ))
                .data,
            );
        }
        if OptimizedCompilationInfo::source_positions(TurbofanCompilationJob::compilation_info(
            this as *const TurbofanCompilationJob,
        )) {
            SharedFunctionInfo::ensure_source_positions_available(
                isolate,
                DirectHandle::<SharedFunctionInfo>::from_handle(OptimizedCompilationInfo::shared_info(
                    TurbofanCompilationJob::compilation_info(this as *const TurbofanCompilationJob),
                )),
            );
        }
        TFPipelineData::set_start_source_position(
            &raw mut (*optional_2::<PipelineState, OptionalMoveBasePipelineState>::arrow_mut(&raw mut (*this).state))
                .data,
            SharedFunctionInfo::start_position(
                OptimizedCompilationInfo::shared_info(TurbofanCompilationJob::compilation_info(
                    this as *const TurbofanCompilationJob,
                ))
                .arrow()
                .arrow(),
            ),
        );
        (*optional_2::<PipelineState, OptionalMoveBasePipelineState>::arrow_mut(&raw mut (*this).state)).linkage =
            Zone::make::<Linkage>(
                OptimizedCompilationInfo::zone(TurbofanCompilationJob::compilation_info(
                    this as *const TurbofanCompilationJob,
                )),
                Linkage::new(Linkage::compute_incoming(
                    OptimizedCompilationInfo::zone(TurbofanCompilationJob::compilation_info(
                        this as *const TurbofanCompilationJob,
                    )),
                    TurbofanCompilationJob::compilation_info(this as *const TurbofanCompilationJob),
                )),
            );
        if OptimizedCompilationInfo::is_osr(TurbofanCompilationJob::compilation_info(
            this as *const TurbofanCompilationJob,
        )) {
            TFPipelineData::initialize_osr_helper(
                &raw mut (*optional_2::<PipelineState, OptionalMoveBasePipelineState>::arrow_mut(
                    &raw mut (*this).state,
                ))
                .data,
            );
        }
        // initialize_heap_broker() and create_graph() may already use
        // is_pending_allocation.
        Heap::publish_main_thread_pending_allocations(Isolate::heap(isolate));
        if !PipelineImpl::initialize_heap_broker(
            &raw mut (*optional_2::<PipelineState, OptionalMoveBasePipelineState>::arrow_mut(&raw mut (*this).state))
                .pipeline,
        ) {
            return CompilationJobStatus::FAILED;
        }
        // Serialization may have allocated.
        Heap::publish_main_thread_pending_allocations(Isolate::heap(isolate));
        CompilationJobStatus::SUCCEEDED
    }

    pub unsafe fn execute_job_impl(
        this: *mut Self,
        stats: *mut RuntimeCallStats,
        local_isolate: *mut LocalIsolate,
    ) -> CompilationJobStatus {
        let status = PipelineCompilationJobExecuteJobImplClosure::call(&PipelineCompilationJobExecuteJobImplClosure {
            this_: this,
            stats,
            local_isolate,
        });
        if !matches!(status, CompilationJobStatus::SUCCEEDED) {
            {
                rt::object!(unparked_scope = UnparkedScopeIfNeeded::construct_with_local_isolate(local_isolate, true));
                JSHeapBroker::detach_canonical_handles::<OptimizedCompilationInfo>(
                    TFPipelineData::broker(
                        &raw const (*optional_2::<PipelineState, OptionalMoveBasePipelineState>::arrow_mut(
                            &raw mut (*this).state,
                        ))
                        .data,
                    ),
                    TurbofanCompilationJob::compilation_info(this as *const TurbofanCompilationJob),
                );
            }
            Self::cleanup_after_failed_execute(this);
        }
        status
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PipelineCompilationJobExecuteJobImplClosure {
    pub this_: *mut PipelineCompilationJob,
    pub stats: *mut RuntimeCallStats,
    pub local_isolate: *mut LocalIsolate,
}

impl PipelineCompilationJobExecuteJobImplClosure {
    #[inline]
    pub unsafe fn call(this: *const Self) -> CompilationJobStatus {
        // Ensure that the RuntimeCallStats table is only available during execution
        // and not during finalization as that might be on a different thread.
        let _scope = rt::scoped(PipelineJobScope::new(
            &raw mut (*optional_2::<PipelineState, OptionalMoveBasePipelineState>::arrow_mut(
                &raw mut (*(*this).this_).state,
            ))
            .data,
            (*this).stats,
        ));
        let _local_isolate_scope = rt::scoped(LocalIsolateScope::new(
            TFPipelineData::broker(
                &raw const (*optional_2::<PipelineState, OptionalMoveBasePipelineState>::arrow_mut(
                    &raw mut (*(*this).this_).state,
                ))
                .data,
            ),
            TFPipelineData::info(
                &raw const (*optional_2::<PipelineState, OptionalMoveBasePipelineState>::arrow_mut(
                    &raw mut (*(*this).this_).state,
                ))
                .data,
            ),
            (*this).local_isolate,
        ));
        PipelineData::initialize_broker_and_dependencies(
            &raw mut (*optional_2::<PipelineState, OptionalMoveBasePipelineState>::arrow_mut(
                &raw mut (*(*this).this_).state,
            ))
            .turboshaft_data,
            TFPipelineData::broker_ptr(
                &raw mut (*optional_2::<PipelineState, OptionalMoveBasePipelineState>::arrow_mut(
                    &raw mut (*(*this).this_).state,
                ))
                .data,
            ),
            TFPipelineData::dependencies(
                &raw const (*optional_2::<PipelineState, OptionalMoveBasePipelineState>::arrow_mut(
                    &raw mut (*(*this).this_).state,
                ))
                .data,
            ),
        );
        rt::scoped!(
            pipelines::Pipeline,
            turboshaft_pipeline = pipelines::Pipeline::new(
                &raw mut (*optional_2::<PipelineState, OptionalMoveBasePipelineState>::arrow_mut(
                    &raw mut (*(*this).this_).state
                ))
                .turboshaft_data,
                (*optional_2::<PipelineState, OptionalMoveBasePipelineState>::arrow_mut(
                    &raw mut (*(*this).this_).state
                ))
                .linkage
            )
        );
        if OptimizedCompilationInfo::was_cancelled(&raw const (*(*this).this_).compilation_info) {
            return TurbofanCompilationJob::abort_optimization(
                (*this).this_ as *mut TurbofanCompilationJob,
                BailoutReason::Cancelled,
            );
        }
        if (*V8_FLAGS.p()).turbolev.to_bool() {
            if !pipelines::Pipeline::create_graph_with_maglev(
                &raw mut turboshaft_pipeline,
                (*optional_2::<PipelineState, OptionalMoveBasePipelineState>::arrow_mut(
                    &raw mut (*(*this).this_).state,
                ))
                .linkage,
            ) {
                return TurbofanCompilationJob::abort_optimization(
                    (*this).this_ as *mut TurbofanCompilationJob,
                    BailoutReason::TurbofanGraphBuildingFailed,
                );
            }
        } else {
            if !PipelineImpl::create_graph(
                &raw mut (*optional_2::<PipelineState, OptionalMoveBasePipelineState>::arrow_mut(
                    &raw mut (*(*this).this_).state,
                ))
                .pipeline,
                (*optional_2::<PipelineState, OptionalMoveBasePipelineState>::arrow_mut(
                    &raw mut (*(*this).this_).state,
                ))
                .linkage,
            ) {
                return TurbofanCompilationJob::abort_optimization(
                    (*this).this_ as *mut TurbofanCompilationJob,
                    BailoutReason::TurbofanGraphBuildingFailed,
                );
            }
            // We selectively Unpark inside optimize_turbofan_graph.
            if !PipelineImpl::optimize_turbofan_graph(
                &raw mut (*optional_2::<PipelineState, OptionalMoveBasePipelineState>::arrow_mut(
                    &raw mut (*(*this).this_).state,
                ))
                .pipeline,
                (*optional_2::<PipelineState, OptionalMoveBasePipelineState>::arrow_mut(
                    &raw mut (*(*this).this_).state,
                ))
                .linkage,
            ) {
                return CompilationJobStatus::FAILED;
            }
            // We convert the turbofan graph to turboshaft.
            if !pipelines::Pipeline::create_graph_from_turbofan(
                &raw mut turboshaft_pipeline,
                &raw mut (*optional_2::<PipelineState, OptionalMoveBasePipelineState>::arrow_mut(
                    &raw mut (*(*this).this_).state,
                ))
                .data,
                (*optional_2::<PipelineState, OptionalMoveBasePipelineState>::arrow_mut(
                    &raw mut (*(*this).this_).state,
                ))
                .linkage,
            ) {
                TFPipelineData::end_phase_kind(
                    &raw mut (*optional_2::<PipelineState, OptionalMoveBasePipelineState>::arrow_mut(
                        &raw mut (*(*this).this_).state,
                    ))
                    .data,
                );
                return CompilationJobStatus::FAILED;
            }
        }
        if !pipelines::Pipeline::optimize_turboshaft_graph(
            &raw mut turboshaft_pipeline,
            (*optional_2::<PipelineState, OptionalMoveBasePipelineState>::arrow_mut(&raw mut (*(*this).this_).state))
                .linkage,
        ) {
            return CompilationJobStatus::FAILED;
        }
        let success = generate_code_from_turboshaft_graph(
            (*optional_2::<PipelineState, OptionalMoveBasePipelineState>::arrow_mut(&raw mut (*(*this).this_).state))
                .linkage,
            &raw mut turboshaft_pipeline,
            &raw mut (*optional_2::<PipelineState, OptionalMoveBasePipelineState>::arrow_mut(
                &raw mut (*(*this).this_).state,
            ))
            .pipeline,
            TFPipelineData::osr_helper_ptr(
                &raw const (*optional_2::<PipelineState, OptionalMoveBasePipelineState>::arrow_mut(
                    &raw mut (*(*this).this_).state,
                ))
                .data,
            ),
        );
        if success { CompilationJobStatus::SUCCEEDED } else { CompilationJobStatus::FAILED }
    }
}

impl PipelineCompilationJob {
    pub unsafe fn cleanup_after_failed_execute(this: *mut Self) {
        // Failed jobs sit in OptimizingCompileDispatcher's output queue until the
        // main thread drains them, and finalize_job_impl is never called on them.
        // Destroy all execution pipeline state (including JSHeapBroker and
        // TurbofanPipelineStatistics, which reference zone) before resetting zone.
        __optional_destruct_base::<PipelineState>::reset(&raw mut (*this).state.base.base.base.base.base.base);
        OptimizedCompilationInfo::reset_zone(&raw mut (*this).compilation_info);
        __optional_destruct_base::<Zone>::reset(&raw mut (*this).zone.base.base.base.base.base.base);
    }

    pub unsafe fn finalize_job_impl(this: *mut Self, isolate: *mut Isolate) -> CompilationJobStatus {
        // Ensure that the RuntimeCallStats table of main thread is available for
        // phases happening during prepare_job.
        let _scope = rt::scoped(PipelineJobScope::new(
            &raw mut (*optional_2::<PipelineState, OptionalMoveBasePipelineState>::arrow_mut(&raw mut (*this).state))
                .data,
            Counters::runtime_call_stats(Isolate::counters(isolate)),
        ));
        let mut code = Handle::<Code>::new();
        rt::scoped!(
            pipelines::Pipeline,
            turboshaft_pipeline = pipelines::Pipeline::new_no_linkage(
                &raw mut (*optional_2::<PipelineState, OptionalMoveBasePipelineState>::arrow_mut(
                    &raw mut (*this).state
                ))
                .turboshaft_data,
                NO_LINKAGE
            )
        );
        let maybe_code = pipelines::Pipeline::finalize_code(&raw mut turboshaft_pipeline, true);
        if !maybe_code.to_handle(&raw mut code) {
            if matches!(
                OptimizedCompilationInfo::bailout_reason(TurbofanCompilationJob::compilation_info(
                    this as *const TurbofanCompilationJob
                )),
                BailoutReason::NoReason
            ) {
                return TurbofanCompilationJob::abort_optimization(
                    this as *mut TurbofanCompilationJob,
                    BailoutReason::TurbofanCodeGenerationFailed,
                );
            }
            return CompilationJobStatus::FAILED;
        }
        let context = DirectHandle::<NativeContext>::with_object(
            OptimizedCompilationInfo::native_context(TurbofanCompilationJob::compilation_info(
                this as *const TurbofanCompilationJob,
            )),
            isolate,
        );
        if NativeContext::is_detached(context.arrow().arrow().arrow()) {
            return TurbofanCompilationJob::abort_optimization(
                this as *mut TurbofanCompilationJob,
                BailoutReason::DetachedNativeContext,
            );
        }
        let code_generator = PipelineData::code_generator(
            &raw const (*optional_2::<PipelineState, OptionalMoveBasePipelineState>::arrow_mut(&raw mut (*this).state))
                .turboshaft_data,
        );
        let maps = CodeGenerator::retained_maps(code_generator);
        if !check_no_deprecated_maps(maps) {
            return TurbofanCompilationJob::retry_optimization(
                this as *mut TurbofanCompilationJob,
                BailoutReason::ConcurrentMapDeprecation,
            );
        }
        if !pipelines::Pipeline::commit_dependencies(&raw mut turboshaft_pipeline, code) {
            return TurbofanCompilationJob::retry_optimization(
                this as *mut TurbofanCompilationJob,
                BailoutReason::BailedOutDueToDependencyChange,
            );
        }
        OptimizedCompilationInfo::set_code(
            TurbofanCompilationJob::compilation_info(this as *const TurbofanCompilationJob),
            code,
        );
        OptimizedCompilationJob::register_weak_objects_in_optimized_code(
            this as *mut OptimizedCompilationJob,
            isolate,
            context,
            DirectHandle::<Code>::from_handle(code),
            maps,
        );
        CompilationJobStatus::SUCCEEDED
    }
}

impl PipelineImpl {
    /// Helpers for executing pipeline phases.
    pub unsafe fn run<Phase: Copy>(this: *mut Self) -> bool
    where
        Phase: PhaseName + SynchronizationPointName + Run,
    {
        rt::object!(scope = PipelineRunScope::construct((*this).data, <Phase as PhaseName>::phase_name()));
        let mut phase = rt::room::<Phase>();
        synchronization_point!(<Phase as SynchronizationPointName>::synchronization_point_name());
        <Phase as Run>::run(&raw mut phase, (*this).data, PipelineRunScope::zone(scope));
        !OptimizedCompilationInfo::was_cancelled(Self::info(this))
    }

    pub unsafe fn run_2<T: Copy, Phase: Copy>(this: *mut Self, args: *mut T) -> bool
    where
        Phase: PhaseName_2 + SynchronizationPointName_2 + Run_2<T>,
    {
        rt::object!(scope = PipelineRunScope::construct((*this).data, <Phase as PhaseName_2>::phase_name()));
        let mut phase = rt::room::<Phase>();
        synchronization_point!(<Phase as SynchronizationPointName_2>::synchronization_point_name());
        <Phase as Run_2<T>>::run(&raw mut phase, (*this).data, PipelineRunScope::zone(scope), *args);
        !OptimizedCompilationInfo::was_cancelled(Self::info(this))
    }

    pub unsafe fn run_i8(this: *mut Self, args: *const [i8; 17]) -> bool {
        rt::object!(scope = PipelineRunScope::construct((*this).data, PrintGraphPhase::phase_name()));
        let mut phase = rt::room!(PrintGraphPhase);
        synchronization_point!(PrintGraphPhase::synchronization_point_name());
        PrintGraphPhase::run(&raw mut phase, (*this).data, PipelineRunScope::zone(scope), args as *const i8);
        !OptimizedCompilationInfo::was_cancelled(Self::info(this))
    }

    pub unsafe fn run_bool(this: *mut Self, args: *mut bool) -> bool {
        rt::object!(scope = PipelineRunScope::construct((*this).data, VerifyGraphPhase::phase_name()));
        let mut phase = rt::room!(VerifyGraphPhase);
        synchronization_point!(VerifyGraphPhase::synchronization_point_name());
        VerifyGraphPhase::run(&raw mut phase, (*this).data, PipelineRunScope::zone(scope), *args, false);
        !OptimizedCompilationInfo::was_cancelled(Self::info(this))
    }

    pub unsafe fn run_wasm_module(this: *mut Self, args: *mut *const WasmModule, args_2: *mut *mut JSGraph) -> bool {
        rt::object!(scope = PipelineRunScope::construct((*this).data, WasmGCOptimizationPhase::phase_name()));
        let mut phase = rt::room!(WasmGCOptimizationPhase);
        synchronization_point!(WasmGCOptimizationPhase::synchronization_point_name());
        WasmGCOptimizationPhase::run(
            &raw mut phase,
            (*this).data,
            PipelineRunScope::zone(scope),
            *args,
            *args_2 as *mut MachineGraph,
        );
        !OptimizedCompilationInfo::was_cancelled(Self::info(this))
    }

    pub unsafe fn run_signalling_nan_propagation(
        this: *mut Self,
        args: *mut SignallingNanPropagation,
        args_2: *mut WasmDetectedFeatures,
    ) -> bool {
        rt::object!(scope = PipelineRunScope::construct((*this).data, WasmOptimizationPhase::phase_name()));
        let mut phase = rt::room!(WasmOptimizationPhase);
        synchronization_point!(WasmOptimizationPhase::synchronization_point_name());
        WasmOptimizationPhase::run(&raw mut phase, (*this).data, PipelineRunScope::zone(scope), *args, *args_2);
        !OptimizedCompilationInfo::was_cancelled(Self::info(this))
    }

    pub unsafe fn run_i32(this: *mut Self, args: *mut i32) -> bool {
        rt::object!(scope = PipelineRunScope::construct((*this).data, WasmTypingPhase::phase_name()));
        let mut phase = rt::room!(WasmTypingPhase);
        synchronization_point!(WasmTypingPhase::synchronization_point_name());
        WasmTypingPhase::run(&raw mut phase, (*this).data, PipelineRunScope::zone(scope), *args as u32);
        !OptimizedCompilationInfo::was_cancelled(Self::info(this))
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GraphBuilderPhase {
    pub _empty: u8,
}

impl GraphBuilderPhase {
    #[inline]
    pub unsafe fn phase_name() -> *const i8 { c"V8.TFBytecodeGraphBuilder".as_ptr() }

    #[inline]
    pub unsafe fn synchronization_point_name() -> basic_string_view<i8, CharTraitsI8> {
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"TurbofanBytecodeGraphBuilder".as_ptr(),
            __size: 28,
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn run(this: *mut Self, data: *mut TFPipelineData, temp_zone: *mut Zone, linkage: *mut Linkage) {
        let mut flags = FlagsBytecodeGraphBuilderFlag::new_3();
        if OptimizedCompilationInfo::analyze_environment_liveness(TFPipelineData::info(data)) {
            FlagsBytecodeGraphBuilderFlag::bitor_assign(
                &raw mut flags,
                bytecode_graph_builder_flag::ANALYZE_ENVIRONMENT_LIVENESS,
            );
        }
        if OptimizedCompilationInfo::bailout_on_uninitialized(TFPipelineData::info(data)) {
            FlagsBytecodeGraphBuilderFlag::bitor_assign(
                &raw mut flags,
                bytecode_graph_builder_flag::BAILOUT_ON_UNINITIALIZED,
            );
        }
        let broker = TFPipelineData::broker(data);
        rt::object!(scope = UnparkedScopeIfNeeded::construct(broker, true));
        let sfi_ref = make_ref_handle::<SharedFunctionInfo, SharedFunctionInfoRef>(
            broker,
            OptimizedCompilationInfo::shared_info(TFPipelineData::info(data)),
        );
        let feedback_cell_ref = make_ref::<Tagged<FeedbackCell>, FeedbackCellRef, FeedbackCell>(
            broker,
            JSFunction::raw_feedback_cell(
                OptimizedCompilationInfo::closure(TFPipelineData::info(data)).arrow().arrow(),
            ),
        );
        let bytecode = make_ref_handle::<BytecodeArray, BytecodeArrayRef>(
            broker,
            OptimizedCompilationInfo::bytecode_array(TFPipelineData::info(data)),
        );
        let frequency = CallFrequency::with_value(1.0);
        build_graph_from_bytecode(
            broker,
            temp_zone,
            sfi_ref,
            bytecode,
            feedback_cell_ref,
            OptimizedCompilationInfo::osr_offset(TFPipelineData::info(data)),
            TFPipelineData::jsgraph(data),
            &raw const frequency,
            TFPipelineData::source_positions(data),
            TFPipelineData::node_origins(data),
            SourcePosition::NOT_INLINED,
            OptimizedCompilationInfo::code_kind(TFPipelineData::info(data)),
            flags,
            OptimizedCompilationInfo::tick_counter(TFPipelineData::info(data)),
            &ObserveNodeInfo::with_manager(
                TFPipelineData::observe_node_manager(data),
                OptimizedCompilationInfo::node_observer(TFPipelineData::info(data)),
            ),
        );
        // We need to be certain that the parameter count reported by our output
        // Code object matches what the code we compile expects. Otherwise, this
        // may lead to effectively signature mismatches during function calls. This
        // CHECK is a defense-in-depth measure to ensure this doesn't happen.
        let _cmp = cmp_eq_impl_i32_usize(
            StartNode::new(TFGraph::start(MachineGraph::graph(TFPipelineData::jsgraph(data) as *const MachineGraph)))
                .formal_parameter_count(),
            CallDescriptor::parameter_slot_count(Linkage::get_incoming_descriptor(linkage)),
        );
        rt::check!(_cmp, v8_fatal, c"StartNode(data->jsgraph()->graph()->start()).FormalParameterCount() == linkage->GetIncomingDescriptor()->ParameterSlotCount()");
    }
}

pub trait PhaseName_2: Sized {
    unsafe fn phase_name() -> *const i8;
}

pub trait SynchronizationPointName_2: Sized {
    unsafe fn synchronization_point_name() -> basic_string_view<i8, CharTraitsI8>;
}

impl PhaseName_2 for GraphBuilderPhase {
    #[inline(always)]
    unsafe fn phase_name() -> *const i8 { GraphBuilderPhase::phase_name() }
}

impl SynchronizationPointName_2 for GraphBuilderPhase {
    #[inline(always)]
    unsafe fn synchronization_point_name() -> basic_string_view<i8, CharTraitsI8> {
        GraphBuilderPhase::synchronization_point_name()
    }
}

pub trait Run_2<T>: Sized {
    unsafe fn run(this: *mut Self, data: *mut TFPipelineData, temp_zone: *mut Zone, typer: T);
}

impl Run_2<*mut Linkage> for GraphBuilderPhase {
    #[inline(always)]
    unsafe fn run(this: *mut Self, data: *mut TFPipelineData, temp_zone: *mut Zone, linkage: *mut Linkage) {
        GraphBuilderPhase::run(this, data, temp_zone, linkage)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InliningPhase {
    pub _empty: u8,
}

impl InliningPhase {
    #[inline]
    pub unsafe fn phase_name() -> *const i8 { c"V8.TFInlining".as_ptr() }

    #[inline]
    pub unsafe fn synchronization_point_name() -> basic_string_view<i8, CharTraitsI8> {
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"TurbofanInlining".as_ptr(),
            __size: 16,
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn run(this: *mut Self, data: *mut TFPipelineData, temp_zone: *mut Zone) {
        let info = TFPipelineData::info(data);
        rt::object!(
            graph_reducer = GraphReducer::construct(
                temp_zone,
                TFPipelineData::graph(data),
                OptimizedCompilationInfo::tick_counter(info),
                TFPipelineData::broker(data),
                MachineGraph::dead(TFPipelineData::jsgraph(data) as *mut MachineGraph),
                TFPipelineData::observe_node_manager(data)
            )
        );
        rt::local!(
            dead_code_elimination = DeadCodeElimination::construct(
                graph_reducer as *mut AdvancedReducerEditor,
                TFPipelineData::graph(data),
                TFPipelineData::common(data),
                temp_zone
            )
        );
        rt::local!(
            checkpoint_elimination = CheckpointElimination::construct(graph_reducer as *mut AdvancedReducerEditor)
        );
        rt::local!(
            common_reducer = CommonOperatorReducer::construct(
                graph_reducer as *mut AdvancedReducerEditor,
                TFPipelineData::graph(data),
                TFPipelineData::broker(data),
                TFPipelineData::common(data),
                TFPipelineData::machine(data),
                temp_zone,
                BranchSemantics::JS
            )
        );
        let mut call_reducer_flags =
            <Flags<JSCallReducerFlag, u32>>::from_flag_js_call_reducer_flag(JSCallReducerFlag::NoFlags);
        if OptimizedCompilationInfo::bailout_on_uninitialized(TFPipelineData::info(data)) {
            <Flags<JSCallReducerFlag, u32>>::bitor_assign(
                &raw mut call_reducer_flags,
                JSCallReducerFlag::BailoutOnUninitialized,
            );
        }
        if OptimizedCompilationInfo::inline_js_wasm_calls(TFPipelineData::info(data))
            && OptimizedCompilationInfo::inlining(TFPipelineData::info(data))
        {
            <Flags<JSCallReducerFlag, u32>>::bitor_assign(
                &raw mut call_reducer_flags,
                JSCallReducerFlag::InlineJSToWasmCalls,
            );
        }
        rt::object!(
            call_reducer = JSCallReducer::construct(
                graph_reducer as *mut AdvancedReducerEditor,
                TFPipelineData::jsgraph(data),
                TFPipelineData::broker(data),
                temp_zone,
                call_reducer_flags
            )
        );
        let mut context_specialization = JSContextSpecialization::new(
            graph_reducer as *mut AdvancedReducerEditor,
            TFPipelineData::jsgraph(data),
            TFPipelineData::broker(data),
            TFPipelineData::specialization_context(data),
            if OptimizedCompilationInfo::function_context_specializing(TFPipelineData::info(data)) {
                MaybeHandle::<JSFunction>::from_handle::<JSFunction>(OptimizedCompilationInfo::closure(
                    TFPipelineData::info(data),
                ))
            } else {
                MaybeHandle::<JSFunction>::new()
            },
        );
        let mut flags =
            <Flags<JSNativeContextSpecializationFlag, u32>>::from_flag_js_native_context_specialization_flag(
                JSNativeContextSpecializationFlag::NoFlags,
            );
        if OptimizedCompilationInfo::bailout_on_uninitialized(TFPipelineData::info(data)) {
            <Flags<JSNativeContextSpecializationFlag, u32>>::bitor_assign(
                &raw mut flags,
                JSNativeContextSpecializationFlag::BailoutOnUninitialized,
            );
        }
        // Passing the OptimizedCompilationInfo's shared zone here as
        // JSNativeContextSpecialization allocates out-of-heap objects
        // that need to live until code generation.
        rt::object!(
            native_context_specialization = JSNativeContextSpecialization::construct(
                graph_reducer as *mut AdvancedReducerEditor,
                TFPipelineData::jsgraph(data),
                TFPipelineData::broker(data),
                flags,
                temp_zone,
                OptimizedCompilationInfo::zone(info)
            )
        );
        rt::object!(
            inlining = JSInliningHeuristic::construct(
                graph_reducer as *mut AdvancedReducerEditor,
                temp_zone,
                TFPipelineData::info(data),
                TFPipelineData::jsgraph(data),
                TFPipelineData::broker(data),
                TFPipelineData::source_positions(data),
                TFPipelineData::node_origins(data),
                JSInliningHeuristicMode::JSOnly,
                std::ptr::null::<NativeModule>()
            )
        );
        rt::local!(
            intrinsic_lowering = JSIntrinsicLowering::construct(
                graph_reducer as *mut AdvancedReducerEditor,
                TFPipelineData::jsgraph(data),
                TFPipelineData::broker(data)
            )
        );
        add_reducer(data, graph_reducer, &raw mut (*dead_code_elimination).base.base);
        add_reducer(data, graph_reducer, &raw mut (*checkpoint_elimination).base.base);
        add_reducer(data, graph_reducer, common_reducer as *mut Reducer);
        add_reducer(data, graph_reducer, native_context_specialization as *mut Reducer);
        add_reducer(data, graph_reducer, &raw mut context_specialization.base.base);
        add_reducer(data, graph_reducer, &raw mut (*intrinsic_lowering).base.base);
        add_reducer(data, graph_reducer, call_reducer as *mut Reducer);
        if OptimizedCompilationInfo::inlining(TFPipelineData::info(data)) {
            add_reducer(data, graph_reducer, inlining as *mut Reducer);
        }
        GraphReducer::reduce_graph(graph_reducer);
        OptimizedCompilationInfo::set_inlined_bytecode_size(
            info,
            JSInliningHeuristic::total_inlined_bytecode_size(inlining) as u32,
        );
        // Not forwarding this information to the TurboFan pipeline data here later
        // skips `JSWasmInliningPhase` if there are no JS-to-Wasm functions calls.
        if JSCallReducer::has_js_wasm_calls(call_reducer) {
            let native_module = JSCallReducer::wasm_native_module_for_inlining(call_reducer);
            TFPipelineData::set_wasm_native_module_for_inlining(data, native_module);
            // Enable source positions if not enabled yet. While JS only uses the
            // source position table for tracing, profiling, ..., wasm needs it at
            // compile time for keeping track of source locations for wasm traps.
            // Note: By not setting data->info()->set_source_positions(), even with
            // wasm inlining, source positions shouldn't be kept alive after
            // compilation is finished (if not for tracing, ...)
            if !SourcePositionTable::is_enabled(TFPipelineData::source_positions(data)) {
                SourcePositionTable::enable(TFPipelineData::source_positions(data));
                SourcePositionTable::add_decorator(TFPipelineData::source_positions(data));
            }
        }
    }
}

pub trait PhaseName: Sized {
    unsafe fn phase_name() -> *const i8;
}

pub trait SynchronizationPointName: Sized {
    unsafe fn synchronization_point_name() -> basic_string_view<i8, CharTraitsI8>;
}

impl PhaseName for InliningPhase {
    #[inline(always)]
    unsafe fn phase_name() -> *const i8 { InliningPhase::phase_name() }
}

impl SynchronizationPointName for InliningPhase {
    #[inline(always)]
    unsafe fn synchronization_point_name() -> basic_string_view<i8, CharTraitsI8> {
        InliningPhase::synchronization_point_name()
    }
}

pub trait Run: Sized {
    unsafe fn run(this: *mut Self, data: *mut TFPipelineData, temp_zone: *mut Zone);
}

impl Run for InliningPhase {
    #[inline(always)]
    unsafe fn run(this: *mut Self, data: *mut TFPipelineData, temp_zone: *mut Zone) {
        InliningPhase::run(this, data, temp_zone)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSWasmInliningPhase {
    pub _empty: u8,
}

impl JSWasmInliningPhase {
    #[inline]
    pub unsafe fn phase_name() -> *const i8 { c"V8.TFJSWasmInlining".as_ptr() }

    #[inline]
    pub unsafe fn synchronization_point_name() -> basic_string_view<i8, CharTraitsI8> {
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"TurbofanJSWasmInlining".as_ptr(),
            __size: 22,
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn run(this: *mut Self, data: *mut TFPipelineData, temp_zone: *mut Zone) {
        // Unpark the LocalHeap because JSInliner::reduce_js_wasm_call dereferences
        // `internal_function` and creates a canonical persistent handle for its
        // `implicit_arg`.
        rt::object!(scope = UnparkedScopeIfNeeded::construct(TFPipelineData::broker(data), true));
        let info = TFPipelineData::info(data);
        rt::object!(
            graph_reducer = GraphReducer::construct(
                temp_zone,
                TFPipelineData::graph(data),
                OptimizedCompilationInfo::tick_counter(info),
                TFPipelineData::broker(data),
                MachineGraph::dead(TFPipelineData::jsgraph(data) as *mut MachineGraph),
                std::ptr::null_mut::<ObserveNodeManager>()
            )
        );
        rt::local!(
            dead_code_elimination = DeadCodeElimination::construct(
                graph_reducer as *mut AdvancedReducerEditor,
                TFPipelineData::graph(data),
                TFPipelineData::common(data),
                temp_zone
            )
        );
        rt::local!(
            common_reducer = CommonOperatorReducer::construct(
                graph_reducer as *mut AdvancedReducerEditor,
                TFPipelineData::graph(data),
                TFPipelineData::broker(data),
                TFPipelineData::common(data),
                TFPipelineData::machine(data),
                temp_zone,
                BranchSemantics::Machine
            )
        );
        rt::object!(
            inlining = JSInliningHeuristic::construct(
                graph_reducer as *mut AdvancedReducerEditor,
                temp_zone,
                TFPipelineData::info(data),
                TFPipelineData::jsgraph(data),
                TFPipelineData::broker(data),
                TFPipelineData::source_positions(data),
                TFPipelineData::node_origins(data),
                JSInliningHeuristicMode::WasmFullInlining,
                TFPipelineData::wasm_native_module_for_inlining(data)
            )
        );
        add_reducer(data, graph_reducer, &raw mut (*dead_code_elimination).base.base);
        add_reducer(data, graph_reducer, common_reducer as *mut Reducer);
        add_reducer(data, graph_reducer, inlining as *mut Reducer);
        GraphReducer::reduce_graph(graph_reducer);
    }
}

impl PhaseName for JSWasmInliningPhase {
    #[inline(always)]
    unsafe fn phase_name() -> *const i8 { JSWasmInliningPhase::phase_name() }
}

impl SynchronizationPointName for JSWasmInliningPhase {
    #[inline(always)]
    unsafe fn synchronization_point_name() -> basic_string_view<i8, CharTraitsI8> {
        JSWasmInliningPhase::synchronization_point_name()
    }
}

impl Run for JSWasmInliningPhase {
    #[inline(always)]
    unsafe fn run(this: *mut Self, data: *mut TFPipelineData, temp_zone: *mut Zone) {
        JSWasmInliningPhase::run(this, data, temp_zone)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSWasmLoweringPhase {
    pub _empty: u8,
}

impl JSWasmLoweringPhase {
    #[inline]
    pub unsafe fn phase_name() -> *const i8 { c"V8.TFJSWasmLowering".as_ptr() }

    #[inline]
    pub unsafe fn synchronization_point_name() -> basic_string_view<i8, CharTraitsI8> {
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"TurbofanJSWasmLowering".as_ptr(),
            __size: 22,
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn run(this: *mut Self, data: *mut TFPipelineData, temp_zone: *mut Zone) {
        let info = TFPipelineData::info(data);
        rt::object!(
            graph_reducer = GraphReducer::construct(
                temp_zone,
                TFPipelineData::graph(data),
                OptimizedCompilationInfo::tick_counter(info),
                TFPipelineData::broker(data),
                MachineGraph::dead(TFPipelineData::jsgraph(data) as *mut MachineGraph),
                std::ptr::null_mut::<ObserveNodeManager>()
            )
        );
        // The Wasm trap handler is not supported in JavaScript.
        let disable_trap_handler = true;
        rt::object!(
            lowering = WasmGCLowering::construct(
                graph_reducer as *mut AdvancedReducerEditor,
                TFPipelineData::jsgraph(data) as *mut MachineGraph,
                NativeModule::module(TFPipelineData::wasm_native_module_for_inlining(data)),
                disable_trap_handler,
                TFPipelineData::source_positions(data)
            )
        );
        add_reducer(data, graph_reducer, lowering as *mut Reducer);
        GraphReducer::reduce_graph(graph_reducer);
    }
}

impl PhaseName for JSWasmLoweringPhase {
    #[inline(always)]
    unsafe fn phase_name() -> *const i8 { JSWasmLoweringPhase::phase_name() }
}

impl SynchronizationPointName for JSWasmLoweringPhase {
    #[inline(always)]
    unsafe fn synchronization_point_name() -> basic_string_view<i8, CharTraitsI8> {
        JSWasmLoweringPhase::synchronization_point_name()
    }
}

impl Run for JSWasmLoweringPhase {
    #[inline(always)]
    unsafe fn run(this: *mut Self, data: *mut TFPipelineData, temp_zone: *mut Zone) {
        JSWasmLoweringPhase::run(this, data, temp_zone)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EarlyGraphTrimmingPhase {
    pub _empty: u8,
}

impl EarlyGraphTrimmingPhase {
    #[inline]
    pub unsafe fn phase_name() -> *const i8 { c"V8.TFEarlyGraphTrimming".as_ptr() }

    #[inline]
    pub unsafe fn synchronization_point_name() -> basic_string_view<i8, CharTraitsI8> {
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"TurbofanEarlyGraphTrimming".as_ptr(),
            __size: 26,
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn run(this: *mut Self, data: *mut TFPipelineData, temp_zone: *mut Zone) {
        rt::object!(trimmer = GraphTrimmer::construct(temp_zone, TFPipelineData::graph(data)));
        let mut roots = ZoneVector::<*mut Node>::new(temp_zone);
        JSGraph::get_cached_nodes(TFPipelineData::jsgraph(data), &raw mut roots);
        rt::object!(
            scope = UnparkedScopeIfNeeded::construct(
                TFPipelineData::broker(data),
                FlagValues::TRACE_TURBO_TRIMMING.to_bool()
            )
        );
        GraphTrimmer::trim_graph_with_begin(
            trimmer,
            ZoneVector::<*mut Node>::begin(&raw mut roots),
            ZoneVector::<*mut Node>::end(&raw mut roots),
        );
    }
}

impl PhaseName for EarlyGraphTrimmingPhase {
    #[inline(always)]
    unsafe fn phase_name() -> *const i8 { EarlyGraphTrimmingPhase::phase_name() }
}

impl SynchronizationPointName for EarlyGraphTrimmingPhase {
    #[inline(always)]
    unsafe fn synchronization_point_name() -> basic_string_view<i8, CharTraitsI8> {
        EarlyGraphTrimmingPhase::synchronization_point_name()
    }
}

impl Run for EarlyGraphTrimmingPhase {
    #[inline(always)]
    unsafe fn run(this: *mut Self, data: *mut TFPipelineData, temp_zone: *mut Zone) {
        EarlyGraphTrimmingPhase::run(this, data, temp_zone)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperPhase {
    pub _empty: u8,
}

impl TyperPhase {
    #[inline]
    pub unsafe fn phase_name() -> *const i8 { c"V8.TFTyper".as_ptr() }

    #[inline]
    pub unsafe fn synchronization_point_name() -> basic_string_view<i8, CharTraitsI8> {
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"TurbofanTyper".as_ptr(),
            __size: 13,
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn run(this: *mut Self, data: *mut TFPipelineData, temp_zone: *mut Zone, typer: *mut Typer) {
        let mut roots = ZoneVector::<*mut Node>::new(temp_zone);
        JSGraph::get_cached_nodes(TFPipelineData::jsgraph(data), &raw mut roots);
        // Make sure we always type True and False. Needed for escape analysis.
        ZoneVector::<*mut Node>::push_back_move(
            &raw mut roots,
            &mut JSGraph::true_constant(TFPipelineData::jsgraph(data)).to_node_ptr(),
        );
        ZoneVector::<*mut Node>::push_back_move(
            &raw mut roots,
            &mut JSGraph::false_constant(TFPipelineData::jsgraph(data)).to_node_ptr(),
        );
        rt::object!(
            induction_vars = LoopVariableOptimizer::construct(
                MachineGraph::graph(TFPipelineData::jsgraph(data) as *const MachineGraph),
                TFPipelineData::common(data),
                temp_zone
            )
        );
        if (*V8_FLAGS.p()).turbo_loop_variable.to_bool() {
            LoopVariableOptimizer::run(induction_vars);
        }
        // The typer inspects heap objects, so we need to unpark the local heap.
        rt::object!(scope = UnparkedScopeIfNeeded::construct(TFPipelineData::broker(data), true));
        Typer::run_with_roots(typer, &raw const roots, induction_vars);
    }
}

impl PhaseName_2 for TyperPhase {
    #[inline(always)]
    unsafe fn phase_name() -> *const i8 { TyperPhase::phase_name() }
}

impl SynchronizationPointName_2 for TyperPhase {
    #[inline(always)]
    unsafe fn synchronization_point_name() -> basic_string_view<i8, CharTraitsI8> {
        TyperPhase::synchronization_point_name()
    }
}

impl Run_2<*mut Typer> for TyperPhase {
    #[inline(always)]
    unsafe fn run(this: *mut Self, data: *mut TFPipelineData, temp_zone: *mut Zone, typer: *mut Typer) {
        TyperPhase::run(this, data, temp_zone, typer)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapBrokerInitializationPhase {
    pub _empty: u8,
}

impl HeapBrokerInitializationPhase {
    #[inline]
    pub unsafe fn phase_name() -> *const i8 { c"V8.TFHeapBrokerInitialization".as_ptr() }

    #[inline]
    pub unsafe fn synchronization_point_name() -> basic_string_view<i8, CharTraitsI8> {
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"TurbofanHeapBrokerInitialization".as_ptr(),
            __size: 32,
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn run(this: *mut Self, data: *mut TFPipelineData, temp_zone: *mut Zone) {
        JSHeapBroker::attach_compilation_info::<OptimizedCompilationInfo>(
            TFPipelineData::broker(data),
            TFPipelineData::info(data),
        );
        JSHeapBroker::initialize_and_start_serializing(
            TFPipelineData::broker(data),
            TFPipelineData::native_context(data),
        );
    }
}

impl PhaseName for HeapBrokerInitializationPhase {
    #[inline(always)]
    unsafe fn phase_name() -> *const i8 { HeapBrokerInitializationPhase::phase_name() }
}

impl SynchronizationPointName for HeapBrokerInitializationPhase {
    #[inline(always)]
    unsafe fn synchronization_point_name() -> basic_string_view<i8, CharTraitsI8> {
        HeapBrokerInitializationPhase::synchronization_point_name()
    }
}

impl Run for HeapBrokerInitializationPhase {
    #[inline(always)]
    unsafe fn run(this: *mut Self, data: *mut TFPipelineData, temp_zone: *mut Zone) {
        HeapBrokerInitializationPhase::run(this, data, temp_zone)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TypedLoweringPhase {
    pub _empty: u8,
}

impl TypedLoweringPhase {
    #[inline]
    pub unsafe fn phase_name() -> *const i8 { c"V8.TFTypedLowering".as_ptr() }

    #[inline]
    pub unsafe fn synchronization_point_name() -> basic_string_view<i8, CharTraitsI8> {
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"TurbofanTypedLowering".as_ptr(),
            __size: 21,
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn run(this: *mut Self, data: *mut TFPipelineData, temp_zone: *mut Zone) {
        rt::object!(
            graph_reducer = GraphReducer::construct(
                temp_zone,
                TFPipelineData::graph(data),
                OptimizedCompilationInfo::tick_counter(TFPipelineData::info(data)),
                TFPipelineData::broker(data),
                MachineGraph::dead(TFPipelineData::jsgraph(data) as *mut MachineGraph),
                TFPipelineData::observe_node_manager(data)
            )
        );
        rt::local!(
            dead_code_elimination = DeadCodeElimination::construct(
                graph_reducer as *mut AdvancedReducerEditor,
                TFPipelineData::graph(data),
                TFPipelineData::common(data),
                temp_zone
            )
        );
        let mut create_lowering = JSCreateLowering::new(
            graph_reducer as *mut AdvancedReducerEditor,
            TFPipelineData::jsgraph(data),
            TFPipelineData::broker(data),
            temp_zone,
        );
        rt::local!(
            typed_lowering = JSTypedLowering::construct(
                graph_reducer as *mut AdvancedReducerEditor,
                TFPipelineData::jsgraph(data),
                TFPipelineData::broker(data),
                temp_zone
            )
        );
        rt::object!(
            constant_folding_reducer = ConstantFoldingReducer::construct(
                graph_reducer as *mut AdvancedReducerEditor,
                TFPipelineData::jsgraph(data),
                TFPipelineData::broker(data)
            )
        );
        rt::object!(
            typed_optimization = TypedOptimization::construct(
                graph_reducer as *mut AdvancedReducerEditor,
                TFPipelineData::dependencies(data),
                TFPipelineData::jsgraph(data),
                TFPipelineData::broker(data)
            )
        );
        rt::object!(
            simple_reducer = SimplifiedOperatorReducer::construct(
                graph_reducer as *mut AdvancedReducerEditor,
                TFPipelineData::jsgraph(data),
                TFPipelineData::broker(data),
                BranchSemantics::JS
            )
        );
        rt::local!(
            checkpoint_elimination = CheckpointElimination::construct(graph_reducer as *mut AdvancedReducerEditor)
        );
        rt::local!(
            common_reducer = CommonOperatorReducer::construct(
                graph_reducer as *mut AdvancedReducerEditor,
                TFPipelineData::graph(data),
                TFPipelineData::broker(data),
                TFPipelineData::common(data),
                TFPipelineData::machine(data),
                temp_zone,
                BranchSemantics::JS
            )
        );
        add_reducer(data, graph_reducer, &raw mut (*dead_code_elimination).base.base);
        add_reducer(data, graph_reducer, &raw mut create_lowering.base.base);
        add_reducer(data, graph_reducer, &raw mut (*constant_folding_reducer).base.base);
        add_reducer(data, graph_reducer, &raw mut (*typed_lowering).base.base);
        add_reducer(data, graph_reducer, &raw mut (*typed_optimization).base.base);
        add_reducer(data, graph_reducer, &raw mut (*simple_reducer).base.base);
        add_reducer(data, graph_reducer, &raw mut (*checkpoint_elimination).base.base);
        add_reducer(data, graph_reducer, common_reducer as *mut Reducer);
        // ConstantFoldingReducer, JSCreateLowering, JSTypedLowering, and
        // TypedOptimization access the heap.
        rt::object!(scope = UnparkedScopeIfNeeded::construct(TFPipelineData::broker(data), true));
        GraphReducer::reduce_graph(graph_reducer);
    }
}

impl PhaseName for TypedLoweringPhase {
    #[inline(always)]
    unsafe fn phase_name() -> *const i8 { TypedLoweringPhase::phase_name() }
}

impl SynchronizationPointName for TypedLoweringPhase {
    #[inline(always)]
    unsafe fn synchronization_point_name() -> basic_string_view<i8, CharTraitsI8> {
        TypedLoweringPhase::synchronization_point_name()
    }
}

impl Run for TypedLoweringPhase {
    #[inline(always)]
    unsafe fn run(this: *mut Self, data: *mut TFPipelineData, temp_zone: *mut Zone) {
        TypedLoweringPhase::run(this, data, temp_zone)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EscapeAnalysisPhase {
    pub _empty: u8,
}

impl EscapeAnalysisPhase {
    #[inline]
    pub unsafe fn phase_name() -> *const i8 { c"V8.TFEscapeAnalysis".as_ptr() }

    #[inline]
    pub unsafe fn synchronization_point_name() -> basic_string_view<i8, CharTraitsI8> {
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"TurbofanEscapeAnalysis".as_ptr(),
            __size: 22,
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn run(this: *mut Self, data: *mut TFPipelineData, temp_zone: *mut Zone) {
        rt::object!(
            escape_analysis = EscapeAnalysis::construct(
                TFPipelineData::jsgraph(data),
                OptimizedCompilationInfo::tick_counter(TFPipelineData::info(data)),
                temp_zone
            )
        );
        EffectGraphReducer::reduce_graph(escape_analysis as *mut EffectGraphReducer);
        rt::object!(
            reducer = GraphReducer::construct(
                temp_zone,
                TFPipelineData::graph(data),
                OptimizedCompilationInfo::tick_counter(TFPipelineData::info(data)),
                TFPipelineData::broker(data),
                MachineGraph::dead(TFPipelineData::jsgraph(data) as *mut MachineGraph),
                TFPipelineData::observe_node_manager(data)
            )
        );
        rt::object!(
            escape_reducer = EscapeAnalysisReducer::construct(
                reducer as *mut AdvancedReducerEditor,
                TFPipelineData::jsgraph(data),
                TFPipelineData::broker(data),
                EscapeAnalysis::analysis_result(escape_analysis),
                temp_zone
            )
        );
        add_reducer(data, reducer, escape_reducer as *mut Reducer);
        // EscapeAnalysisReducer accesses the heap.
        rt::object!(scope = UnparkedScopeIfNeeded::construct(TFPipelineData::broker(data), true));
        GraphReducer::reduce_graph(reducer);
        // TODO(turbofan): Turn this into a debug mode check once we have
        // confidence.
        EscapeAnalysisReducer::verify_replacement(escape_reducer);
    }
}

impl PhaseName for EscapeAnalysisPhase {
    #[inline(always)]
    unsafe fn phase_name() -> *const i8 { EscapeAnalysisPhase::phase_name() }
}

impl SynchronizationPointName for EscapeAnalysisPhase {
    #[inline(always)]
    unsafe fn synchronization_point_name() -> basic_string_view<i8, CharTraitsI8> {
        EscapeAnalysisPhase::synchronization_point_name()
    }
}

impl Run for EscapeAnalysisPhase {
    #[inline(always)]
    unsafe fn run(this: *mut Self, data: *mut TFPipelineData, temp_zone: *mut Zone) {
        EscapeAnalysisPhase::run(this, data, temp_zone)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TypeAssertionsPhase {
    pub _empty: u8,
}

impl TypeAssertionsPhase {
    #[inline]
    pub unsafe fn phase_name() -> *const i8 { c"V8.TFTypeAssertions".as_ptr() }

    #[inline]
    pub unsafe fn synchronization_point_name() -> basic_string_view<i8, CharTraitsI8> {
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"TurbofanTypeAssertions".as_ptr(),
            __size: 22,
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn run(this: *mut Self, data: *mut TFPipelineData, temp_zone: *mut Zone) {
        let schedule = Scheduler::compute_schedule(
            temp_zone,
            TFPipelineData::graph(data),
            <Flags<SchedulerFlag, u32>>::from_flag_scheduler_flag(SchedulerFlag::TempSchedule),
            OptimizedCompilationInfo::tick_counter(TFPipelineData::info(data)),
            TFPipelineData::profile_data(data),
        );
        add_type_assertions(TFPipelineData::jsgraph(data), schedule, temp_zone);
    }
}

impl PhaseName for TypeAssertionsPhase {
    #[inline(always)]
    unsafe fn phase_name() -> *const i8 { TypeAssertionsPhase::phase_name() }
}

impl SynchronizationPointName for TypeAssertionsPhase {
    #[inline(always)]
    unsafe fn synchronization_point_name() -> basic_string_view<i8, CharTraitsI8> {
        TypeAssertionsPhase::synchronization_point_name()
    }
}

impl Run for TypeAssertionsPhase {
    #[inline(always)]
    unsafe fn run(this: *mut Self, data: *mut TFPipelineData, temp_zone: *mut Zone) {
        TypeAssertionsPhase::run(this, data, temp_zone)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SimplifiedLoweringPhase {
    pub _empty: u8,
}

impl SimplifiedLoweringPhase {
    #[inline]
    pub unsafe fn phase_name() -> *const i8 { c"V8.TFSimplifiedLowering".as_ptr() }

    #[inline]
    pub unsafe fn synchronization_point_name() -> basic_string_view<i8, CharTraitsI8> {
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"TurbofanSimplifiedLowering".as_ptr(),
            __size: 26,
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn run(this: *mut Self, data: *mut TFPipelineData, temp_zone: *mut Zone, linkage: *mut Linkage) {
        rt::local!(
            lowering = SimplifiedLowering::construct(
                TFPipelineData::jsgraph(data),
                TFPipelineData::broker(data),
                temp_zone,
                TFPipelineData::source_positions(data),
                TFPipelineData::node_origins(data),
                OptimizedCompilationInfo::tick_counter(TFPipelineData::info(data)),
                linkage,
                TFPipelineData::info(data),
                TFPipelineData::observe_node_manager(data)
            )
        );
        // RepresentationChanger accesses the heap.
        rt::object!(scope = UnparkedScopeIfNeeded::construct(TFPipelineData::broker(data), true));
        SimplifiedLowering::lower_all_nodes(lowering);
    }
}

impl PhaseName_2 for SimplifiedLoweringPhase {
    #[inline(always)]
    unsafe fn phase_name() -> *const i8 { SimplifiedLoweringPhase::phase_name() }
}

impl SynchronizationPointName_2 for SimplifiedLoweringPhase {
    #[inline(always)]
    unsafe fn synchronization_point_name() -> basic_string_view<i8, CharTraitsI8> {
        SimplifiedLoweringPhase::synchronization_point_name()
    }
}

impl Run_2<*mut Linkage> for SimplifiedLoweringPhase {
    #[inline(always)]
    unsafe fn run(this: *mut Self, data: *mut TFPipelineData, temp_zone: *mut Zone, linkage: *mut Linkage) {
        SimplifiedLoweringPhase::run(this, data, temp_zone, linkage)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoopPeelingPhase {
    pub _empty: u8,
}

impl LoopPeelingPhase {
    #[inline]
    pub unsafe fn phase_name() -> *const i8 { c"V8.TFLoopPeeling".as_ptr() }

    #[inline]
    pub unsafe fn synchronization_point_name() -> basic_string_view<i8, CharTraitsI8> {
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"TurbofanLoopPeeling".as_ptr(),
            __size: 19,
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn run(this: *mut Self, data: *mut TFPipelineData, temp_zone: *mut Zone) {
        rt::object!(trimmer = GraphTrimmer::construct(temp_zone, TFPipelineData::graph(data)));
        let mut roots = ZoneVector::<*mut Node>::new(temp_zone);
        JSGraph::get_cached_nodes(TFPipelineData::jsgraph(data), &raw mut roots);
        {
            rt::object!(
                scope = UnparkedScopeIfNeeded::construct(
                    TFPipelineData::broker(data),
                    FlagValues::TRACE_TURBO_TRIMMING.to_bool()
                )
            );
            GraphTrimmer::trim_graph_with_begin(
                trimmer,
                ZoneVector::<*mut Node>::begin(&raw mut roots),
                ZoneVector::<*mut Node>::end(&raw mut roots),
            );
        }
        let loop_tree = LoopFinder::build_loop_tree(
            MachineGraph::graph(TFPipelineData::jsgraph(data) as *const MachineGraph),
            OptimizedCompilationInfo::tick_counter(TFPipelineData::info(data)),
            temp_zone,
        );
        // We call the typer inside of peel_inner_loops_of_tree which inspects heap
        // objects, so we need to unpark the local heap.
        rt::object!(scope = UnparkedScopeIfNeeded::construct(TFPipelineData::broker(data), true));
        LoopPeeler::peel_inner_loops_of_tree(&mut LoopPeeler::new(
            TFPipelineData::graph(data),
            TFPipelineData::common(data),
            loop_tree,
            temp_zone,
            TFPipelineData::source_positions(data),
            TFPipelineData::node_origins(data),
        ));
    }
}

impl PhaseName for LoopPeelingPhase {
    #[inline(always)]
    unsafe fn phase_name() -> *const i8 { LoopPeelingPhase::phase_name() }
}

impl SynchronizationPointName for LoopPeelingPhase {
    #[inline(always)]
    unsafe fn synchronization_point_name() -> basic_string_view<i8, CharTraitsI8> {
        LoopPeelingPhase::synchronization_point_name()
    }
}

impl Run for LoopPeelingPhase {
    #[inline(always)]
    unsafe fn run(this: *mut Self, data: *mut TFPipelineData, temp_zone: *mut Zone) {
        LoopPeelingPhase::run(this, data, temp_zone)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoopExitEliminationPhase {
    pub _empty: u8,
}

impl LoopExitEliminationPhase {
    #[inline]
    pub unsafe fn phase_name() -> *const i8 { c"V8.TFLoopExitElimination".as_ptr() }

    #[inline]
    pub unsafe fn synchronization_point_name() -> basic_string_view<i8, CharTraitsI8> {
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"TurbofanLoopExitElimination".as_ptr(),
            __size: 27,
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn run(this: *mut Self, data: *mut TFPipelineData, temp_zone: *mut Zone) {
        LoopPeeler::eliminate_loop_exits(TFPipelineData::graph(data), temp_zone);
    }
}

impl PhaseName for LoopExitEliminationPhase {
    #[inline(always)]
    unsafe fn phase_name() -> *const i8 { LoopExitEliminationPhase::phase_name() }
}

impl SynchronizationPointName for LoopExitEliminationPhase {
    #[inline(always)]
    unsafe fn synchronization_point_name() -> basic_string_view<i8, CharTraitsI8> {
        LoopExitEliminationPhase::synchronization_point_name()
    }
}

impl Run for LoopExitEliminationPhase {
    #[inline(always)]
    unsafe fn run(this: *mut Self, data: *mut TFPipelineData, temp_zone: *mut Zone) {
        LoopExitEliminationPhase::run(this, data, temp_zone)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GenericLoweringPhase {
    pub _empty: u8,
}

impl GenericLoweringPhase {
    #[inline]
    pub unsafe fn phase_name() -> *const i8 { c"V8.TFGenericLowering".as_ptr() }

    #[inline]
    pub unsafe fn synchronization_point_name() -> basic_string_view<i8, CharTraitsI8> {
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"TurbofanGenericLowering".as_ptr(),
            __size: 23,
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn run(this: *mut Self, data: *mut TFPipelineData, temp_zone: *mut Zone) {
        rt::object!(
            graph_reducer = GraphReducer::construct(
                temp_zone,
                TFPipelineData::graph(data),
                OptimizedCompilationInfo::tick_counter(TFPipelineData::info(data)),
                TFPipelineData::broker(data),
                MachineGraph::dead(TFPipelineData::jsgraph(data) as *mut MachineGraph),
                TFPipelineData::observe_node_manager(data)
            )
        );
        rt::object!(
            generic_lowering = JSGenericLowering::construct(
                TFPipelineData::jsgraph(data),
                graph_reducer as *mut AdvancedReducerEditor,
                TFPipelineData::broker(data)
            )
        );
        add_reducer(data, graph_reducer, &raw mut (*generic_lowering).base.base);
        // JSGEnericLowering accesses the heap due to ObjectRef's type checks.
        rt::object!(scope = UnparkedScopeIfNeeded::construct(TFPipelineData::broker(data), true));
        GraphReducer::reduce_graph(graph_reducer);
    }
}

impl PhaseName for GenericLoweringPhase {
    #[inline(always)]
    unsafe fn phase_name() -> *const i8 { GenericLoweringPhase::phase_name() }
}

impl SynchronizationPointName for GenericLoweringPhase {
    #[inline(always)]
    unsafe fn synchronization_point_name() -> basic_string_view<i8, CharTraitsI8> {
        GenericLoweringPhase::synchronization_point_name()
    }
}

impl Run for GenericLoweringPhase {
    #[inline(always)]
    unsafe fn run(this: *mut Self, data: *mut TFPipelineData, temp_zone: *mut Zone) {
        GenericLoweringPhase::run(this, data, temp_zone)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EarlyOptimizationPhase {
    pub _empty: u8,
}

impl EarlyOptimizationPhase {
    #[inline]
    pub unsafe fn phase_name() -> *const i8 { c"V8.TFEarlyOptimization".as_ptr() }

    #[inline]
    pub unsafe fn synchronization_point_name() -> basic_string_view<i8, CharTraitsI8> {
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"TurbofanEarlyOptimization".as_ptr(),
            __size: 25,
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn run(this: *mut Self, data: *mut TFPipelineData, temp_zone: *mut Zone) {
        rt::object!(
            graph_reducer = GraphReducer::construct(
                temp_zone,
                TFPipelineData::graph(data),
                OptimizedCompilationInfo::tick_counter(TFPipelineData::info(data)),
                TFPipelineData::broker(data),
                MachineGraph::dead(TFPipelineData::jsgraph(data) as *mut MachineGraph),
                TFPipelineData::observe_node_manager(data)
            )
        );
        rt::local!(
            dead_code_elimination = DeadCodeElimination::construct(
                graph_reducer as *mut AdvancedReducerEditor,
                TFPipelineData::graph(data),
                TFPipelineData::common(data),
                temp_zone
            )
        );
        rt::object!(
            simple_reducer = SimplifiedOperatorReducer::construct(
                graph_reducer as *mut AdvancedReducerEditor,
                TFPipelineData::jsgraph(data),
                TFPipelineData::broker(data),
                BranchSemantics::Machine
            )
        );
        rt::object!(
            redundancy_elimination = RedundancyElimination::construct(
                graph_reducer as *mut AdvancedReducerEditor,
                TFPipelineData::jsgraph(data),
                temp_zone
            )
        );
        rt::object!(
            value_numbering = ValueNumberingReducer::construct(temp_zone, TFGraph::zone(TFPipelineData::graph(data)))
        );
        rt::object!(
            machine_reducer = MachineOperatorReducer::construct(
                graph_reducer as *mut AdvancedReducerEditor,
                TFPipelineData::jsgraph(data) as *mut MachineGraph,
                SignallingNanPropagation::PropagateSignallingNan
            )
        );
        rt::local!(
            common_reducer = CommonOperatorReducer::construct(
                graph_reducer as *mut AdvancedReducerEditor,
                TFPipelineData::graph(data),
                TFPipelineData::broker(data),
                TFPipelineData::common(data),
                TFPipelineData::machine(data),
                temp_zone,
                BranchSemantics::Machine
            )
        );
        add_reducer(data, graph_reducer, &raw mut (*dead_code_elimination).base.base);
        add_reducer(data, graph_reducer, &raw mut (*simple_reducer).base.base);
        add_reducer(data, graph_reducer, &raw mut (*redundancy_elimination).base.base);
        add_reducer(data, graph_reducer, &raw mut (*machine_reducer).base.base);
        add_reducer(data, graph_reducer, common_reducer as *mut Reducer);
        add_reducer(data, graph_reducer, value_numbering as *mut Reducer);
        GraphReducer::reduce_graph(graph_reducer);
    }
}

impl PhaseName for EarlyOptimizationPhase {
    #[inline(always)]
    unsafe fn phase_name() -> *const i8 { EarlyOptimizationPhase::phase_name() }
}

impl SynchronizationPointName for EarlyOptimizationPhase {
    #[inline(always)]
    unsafe fn synchronization_point_name() -> basic_string_view<i8, CharTraitsI8> {
        EarlyOptimizationPhase::synchronization_point_name()
    }
}

impl Run for EarlyOptimizationPhase {
    #[inline(always)]
    unsafe fn run(this: *mut Self, data: *mut TFPipelineData, temp_zone: *mut Zone) {
        EarlyOptimizationPhase::run(this, data, temp_zone)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoadEliminationPhase {
    pub _empty: u8,
}

impl LoadEliminationPhase {
    #[inline]
    pub unsafe fn phase_name() -> *const i8 { c"V8.TFLoadElimination".as_ptr() }

    #[inline]
    pub unsafe fn synchronization_point_name() -> basic_string_view<i8, CharTraitsI8> {
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"TurbofanLoadElimination".as_ptr(),
            __size: 23,
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn run(this: *mut Self, data: *mut TFPipelineData, temp_zone: *mut Zone) {
        rt::object!(
            graph_reducer = GraphReducer::construct(
                temp_zone,
                TFPipelineData::graph(data),
                OptimizedCompilationInfo::tick_counter(TFPipelineData::info(data)),
                TFPipelineData::broker(data),
                MachineGraph::dead(TFPipelineData::jsgraph(data) as *mut MachineGraph),
                TFPipelineData::observe_node_manager(data)
            )
        );
        rt::object!(
            branch_condition_elimination = BranchElimination::construct(
                graph_reducer as *mut AdvancedReducerEditor,
                TFPipelineData::jsgraph(data),
                temp_zone,
                BranchEliminationPhase::EARLY
            )
        );
        rt::local!(
            dead_code_elimination = DeadCodeElimination::construct(
                graph_reducer as *mut AdvancedReducerEditor,
                TFPipelineData::graph(data),
                TFPipelineData::common(data),
                temp_zone
            )
        );
        rt::object!(
            redundancy_elimination = RedundancyElimination::construct(
                graph_reducer as *mut AdvancedReducerEditor,
                TFPipelineData::jsgraph(data),
                temp_zone
            )
        );
        rt::scoped!(
            LoadElimination,
            load_elimination = LoadElimination::new(
                graph_reducer as *mut AdvancedReducerEditor,
                TFPipelineData::broker(data),
                TFPipelineData::jsgraph(data),
                temp_zone
            )
        );
        rt::local!(
            checkpoint_elimination = CheckpointElimination::construct(graph_reducer as *mut AdvancedReducerEditor)
        );
        rt::object!(
            value_numbering = ValueNumberingReducer::construct(temp_zone, TFGraph::zone(TFPipelineData::graph(data)))
        );
        rt::local!(
            common_reducer = CommonOperatorReducer::construct(
                graph_reducer as *mut AdvancedReducerEditor,
                TFPipelineData::graph(data),
                TFPipelineData::broker(data),
                TFPipelineData::common(data),
                TFPipelineData::machine(data),
                temp_zone,
                BranchSemantics::JS
            )
        );
        rt::object!(
            typed_optimization = TypedOptimization::construct(
                graph_reducer as *mut AdvancedReducerEditor,
                TFPipelineData::dependencies(data),
                TFPipelineData::jsgraph(data),
                TFPipelineData::broker(data)
            )
        );
        rt::object!(
            constant_folding_reducer = ConstantFoldingReducer::construct(
                graph_reducer as *mut AdvancedReducerEditor,
                TFPipelineData::jsgraph(data),
                TFPipelineData::broker(data)
            )
        );
        rt::object!(
            type_narrowing_reducer = TypeNarrowingReducer::construct(
                graph_reducer as *mut AdvancedReducerEditor,
                TFPipelineData::jsgraph(data),
                TFPipelineData::broker(data)
            )
        );
        add_reducer(data, graph_reducer, branch_condition_elimination as *mut Reducer);
        add_reducer(data, graph_reducer, &raw mut (*dead_code_elimination).base.base);
        add_reducer(data, graph_reducer, &raw mut (*redundancy_elimination).base.base);
        add_reducer(data, graph_reducer, &raw mut load_elimination.base.base);
        add_reducer(data, graph_reducer, type_narrowing_reducer as *mut Reducer);
        add_reducer(data, graph_reducer, &raw mut (*constant_folding_reducer).base.base);
        add_reducer(data, graph_reducer, &raw mut (*typed_optimization).base.base);
        add_reducer(data, graph_reducer, &raw mut (*checkpoint_elimination).base.base);
        add_reducer(data, graph_reducer, common_reducer as *mut Reducer);
        add_reducer(data, graph_reducer, value_numbering as *mut Reducer);
        // ConstantFoldingReducer and TypedOptimization access the heap.
        rt::object!(scope = UnparkedScopeIfNeeded::construct(TFPipelineData::broker(data), true));
        GraphReducer::reduce_graph(graph_reducer);
    }
}

impl PhaseName for LoadEliminationPhase {
    #[inline(always)]
    unsafe fn phase_name() -> *const i8 { LoadEliminationPhase::phase_name() }
}

impl SynchronizationPointName for LoadEliminationPhase {
    #[inline(always)]
    unsafe fn synchronization_point_name() -> basic_string_view<i8, CharTraitsI8> {
        LoadEliminationPhase::synchronization_point_name()
    }
}

impl Run for LoadEliminationPhase {
    #[inline(always)]
    unsafe fn run(this: *mut Self, data: *mut TFPipelineData, temp_zone: *mut Zone) {
        LoadEliminationPhase::run(this, data, temp_zone)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmTypingPhase {
    pub _empty: u8,
}

impl WasmTypingPhase {
    #[inline]
    pub unsafe fn phase_name() -> *const i8 { c"V8.TFWasmTyping".as_ptr() }

    #[inline]
    pub unsafe fn synchronization_point_name() -> basic_string_view<i8, CharTraitsI8> {
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"TurbofanWasmTyping".as_ptr(),
            __size: 18,
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn run(this: *mut Self, data: *mut TFPipelineData, temp_zone: *mut Zone, function_index: u32) {
        let mcgraph: *mut MachineGraph = if !TFPipelineData::mcgraph(data).is_null() {
            TFPipelineData::mcgraph(data)
        } else {
            TFPipelineData::jsgraph(data) as *mut MachineGraph
        };
        rt::object!(
            graph_reducer = GraphReducer::construct(
                temp_zone,
                TFPipelineData::graph(data),
                OptimizedCompilationInfo::tick_counter(TFPipelineData::info(data)),
                TFPipelineData::broker(data),
                MachineGraph::dead(TFPipelineData::jsgraph(data) as *mut MachineGraph),
                TFPipelineData::observe_node_manager(data)
            )
        );
        rt::local!(typer = WasmTyper::construct(graph_reducer as *mut AdvancedReducerEditor, mcgraph, function_index));
        add_reducer(data, graph_reducer, &raw mut (*typer).base.base);
        GraphReducer::reduce_graph(graph_reducer);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmGCOptimizationPhase {
    pub _empty: u8,
}

impl WasmGCOptimizationPhase {
    #[inline]
    pub unsafe fn phase_name() -> *const i8 { c"V8.TFWasmGCOptimization".as_ptr() }

    #[inline]
    pub unsafe fn synchronization_point_name() -> basic_string_view<i8, CharTraitsI8> {
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"TurbofanWasmGCOptimization".as_ptr(),
            __size: 26,
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn run(
        this: *mut Self,
        data: *mut TFPipelineData,
        temp_zone: *mut Zone,
        module: *const WasmModule,
        mcgraph: *mut MachineGraph,
    ) {
        rt::object!(
            graph_reducer = GraphReducer::construct(
                temp_zone,
                TFPipelineData::graph(data),
                OptimizedCompilationInfo::tick_counter(TFPipelineData::info(data)),
                TFPipelineData::broker(data),
                MachineGraph::dead(TFPipelineData::jsgraph(data) as *mut MachineGraph),
                TFPipelineData::observe_node_manager(data)
            )
        );
        rt::object!(
            load_elimination = WasmLoadElimination::construct(
                graph_reducer as *mut AdvancedReducerEditor,
                TFPipelineData::jsgraph(data),
                temp_zone
            )
        );
        rt::object!(
            wasm_gc = WasmGCOperatorReducer::construct(
                graph_reducer as *mut AdvancedReducerEditor,
                temp_zone,
                mcgraph,
                module,
                TFPipelineData::source_positions(data)
            )
        );
        rt::local!(
            dead_code_elimination = DeadCodeElimination::construct(
                graph_reducer as *mut AdvancedReducerEditor,
                TFPipelineData::graph(data),
                TFPipelineData::common(data),
                temp_zone
            )
        );
        add_reducer(data, graph_reducer, load_elimination as *mut Reducer);
        add_reducer(data, graph_reducer, wasm_gc as *mut Reducer);
        add_reducer(data, graph_reducer, &raw mut (*dead_code_elimination).base.base);
        GraphReducer::reduce_graph(graph_reducer);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmOptimizationPhase {
    pub _empty: u8,
}

impl WasmOptimizationPhase {
    #[inline]
    pub unsafe fn phase_name() -> *const i8 { c"V8.TFWasmOptimization".as_ptr() }

    #[inline]
    pub unsafe fn synchronization_point_name() -> basic_string_view<i8, CharTraitsI8> {
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"TurbofanWasmOptimization".as_ptr(),
            __size: 24,
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn run(
        this: *mut Self,
        data: *mut TFPipelineData,
        temp_zone: *mut Zone,
        signalling_nan_propagation: SignallingNanPropagation,
        detected_features: WasmDetectedFeatures,
    ) {
        // Run optimizations in two rounds: First one around load elimination and
        // then one around branch elimination. This is because those two
        // optimizations sometimes display quadratic complexity when run together.
        // We only need load elimination for managed objects.
        if detected_features.has_gc() {
            rt::object!(
                graph_reducer = GraphReducer::construct(
                    temp_zone,
                    TFPipelineData::graph(data),
                    OptimizedCompilationInfo::tick_counter(TFPipelineData::info(data)),
                    TFPipelineData::broker(data),
                    MachineGraph::dead(TFPipelineData::jsgraph(data) as *mut MachineGraph),
                    TFPipelineData::observe_node_manager(data)
                )
            );
            rt::object!(
                machine_reducer = MachineOperatorReducer::construct(
                    graph_reducer as *mut AdvancedReducerEditor,
                    TFPipelineData::jsgraph(data) as *mut MachineGraph,
                    signalling_nan_propagation
                )
            );
            rt::local!(
                dead_code_elimination = DeadCodeElimination::construct(
                    graph_reducer as *mut AdvancedReducerEditor,
                    TFPipelineData::graph(data),
                    TFPipelineData::common(data),
                    temp_zone
                )
            );
            rt::local!(
                common_reducer = CommonOperatorReducer::construct(
                    graph_reducer as *mut AdvancedReducerEditor,
                    TFPipelineData::graph(data),
                    TFPipelineData::broker(data),
                    TFPipelineData::common(data),
                    TFPipelineData::machine(data),
                    temp_zone,
                    BranchSemantics::Machine
                )
            );
            rt::object!(
                value_numbering =
                    ValueNumberingReducer::construct(temp_zone, TFGraph::zone(TFPipelineData::graph(data)))
            );
            rt::object!(
                load_elimination = CsaLoadElimination::construct(
                    graph_reducer as *mut AdvancedReducerEditor,
                    TFPipelineData::jsgraph(data),
                    temp_zone
                )
            );
            let mut escape =
                WasmEscapeAnalysis::new(graph_reducer as *mut AdvancedReducerEditor, TFPipelineData::mcgraph(data));
            add_reducer(data, graph_reducer, &raw mut (*machine_reducer).base.base);
            add_reducer(data, graph_reducer, &raw mut (*dead_code_elimination).base.base);
            add_reducer(data, graph_reducer, common_reducer as *mut Reducer);
            add_reducer(data, graph_reducer, value_numbering as *mut Reducer);
            add_reducer(data, graph_reducer, load_elimination as *mut Reducer);
            add_reducer(data, graph_reducer, &raw mut escape.base.base);
            GraphReducer::reduce_graph(graph_reducer);
        }
        {
            rt::object!(
                graph_reducer = GraphReducer::construct(
                    temp_zone,
                    TFPipelineData::graph(data),
                    OptimizedCompilationInfo::tick_counter(TFPipelineData::info(data)),
                    TFPipelineData::broker(data),
                    MachineGraph::dead(TFPipelineData::jsgraph(data) as *mut MachineGraph),
                    TFPipelineData::observe_node_manager(data)
                )
            );
            rt::object!(
                machine_reducer = MachineOperatorReducer::construct(
                    graph_reducer as *mut AdvancedReducerEditor,
                    TFPipelineData::jsgraph(data) as *mut MachineGraph,
                    signalling_nan_propagation
                )
            );
            rt::local!(
                dead_code_elimination = DeadCodeElimination::construct(
                    graph_reducer as *mut AdvancedReducerEditor,
                    TFPipelineData::graph(data),
                    TFPipelineData::common(data),
                    temp_zone
                )
            );
            rt::local!(
                common_reducer = CommonOperatorReducer::construct(
                    graph_reducer as *mut AdvancedReducerEditor,
                    TFPipelineData::graph(data),
                    TFPipelineData::broker(data),
                    TFPipelineData::common(data),
                    TFPipelineData::machine(data),
                    temp_zone,
                    BranchSemantics::Machine
                )
            );
            rt::object!(
                value_numbering =
                    ValueNumberingReducer::construct(temp_zone, TFGraph::zone(TFPipelineData::graph(data)))
            );
            rt::object!(
                branch_condition_elimination = BranchElimination::construct(
                    graph_reducer as *mut AdvancedReducerEditor,
                    TFPipelineData::jsgraph(data),
                    temp_zone,
                    BranchEliminationPhase::LATE
                )
            );
            add_reducer(data, graph_reducer, &raw mut (*machine_reducer).base.base);
            add_reducer(data, graph_reducer, &raw mut (*dead_code_elimination).base.base);
            add_reducer(data, graph_reducer, common_reducer as *mut Reducer);
            add_reducer(data, graph_reducer, value_numbering as *mut Reducer);
            add_reducer(data, graph_reducer, branch_condition_elimination as *mut Reducer);
            GraphReducer::reduce_graph(graph_reducer);
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ComputeSchedulePhase {
    pub _empty: u8,
}

impl ComputeSchedulePhase {
    #[inline]
    pub unsafe fn phase_name() -> *const i8 { c"V8.TFScheduling".as_ptr() }

    #[inline]
    pub unsafe fn synchronization_point_name() -> basic_string_view<i8, CharTraitsI8> {
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"TurbofanScheduling".as_ptr(),
            __size: 18,
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn run(this: *mut Self, data: *mut TFPipelineData, temp_zone: *mut Zone) {
        let schedule = Scheduler::compute_schedule(
            temp_zone,
            TFPipelineData::graph(data),
            <Flags<SchedulerFlag, u32>>::from_flag_scheduler_flag(
                if OptimizedCompilationInfo::splitting(TFPipelineData::info(data)) {
                    SchedulerFlag::SplitNodes
                } else {
                    SchedulerFlag::NoFlags
                },
            ),
            OptimizedCompilationInfo::tick_counter(TFPipelineData::info(data)),
            TFPipelineData::profile_data(data),
        );
        TFPipelineData::set_schedule(data, schedule);
    }
}

impl PhaseName for ComputeSchedulePhase {
    #[inline(always)]
    unsafe fn phase_name() -> *const i8 { ComputeSchedulePhase::phase_name() }
}

impl SynchronizationPointName for ComputeSchedulePhase {
    #[inline(always)]
    unsafe fn synchronization_point_name() -> basic_string_view<i8, CharTraitsI8> {
        ComputeSchedulePhase::synchronization_point_name()
    }
}

impl Run for ComputeSchedulePhase {
    #[inline(always)]
    unsafe fn run(this: *mut Self, data: *mut TFPipelineData, temp_zone: *mut Zone) {
        ComputeSchedulePhase::run(this, data, temp_zone)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PrintGraphPhase {
    pub _empty: u8,
}

impl PrintGraphPhase {
    #[inline]
    pub unsafe fn phase_name() -> *const i8 { c"V8.TFPrintGraph".as_ptr() }

    #[inline]
    pub unsafe fn synchronization_point_name() -> basic_string_view<i8, CharTraitsI8> {
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"TurbofanPrintGraph".as_ptr(),
            __size: 18,
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn run(this: *mut Self, data: *mut TFPipelineData, temp_zone: *mut Zone, phase: *const i8) {
        let info = TFPipelineData::info(data);
        let graph = TFPipelineData::graph(data);
        if OptimizedCompilationInfo::trace_turbo_json(info) {
            // Print JSON.
            rt::object!(scope = UnparkedScopeIfNeeded::construct(TFPipelineData::broker(data), true));
            rt::object!(json_of = TurboJsonFile::construct(info, ios_base::APP));
            print_str(
                print_graph_as_json(
                    print_str(
                        print_str(print_str(json_of as *mut basic_ostream, c"{\"name\":\"".as_ptr()), phase),
                        c"\",\"type\":\"graph\",\"data\":".as_ptr(),
                    ),
                    &as_json_tf_graph(
                        graph,
                        TFPipelineData::source_positions(data),
                        TFPipelineData::node_origins(data),
                    ),
                ),
                c"},\n".as_ptr(),
            );
        }
        if OptimizedCompilationInfo::trace_turbo_scheduled(info) {
            let mut schedule = TFPipelineData::schedule(data);
            if schedule.is_null() {
                schedule = Scheduler::compute_schedule(
                    temp_zone,
                    TFPipelineData::graph(data),
                    <Flags<SchedulerFlag, u32>>::from_flag_scheduler_flag(SchedulerFlag::NoFlags),
                    OptimizedCompilationInfo::tick_counter(info),
                    TFPipelineData::profile_data(data),
                );
            }
            rt::object!(scope = UnparkedScopeIfNeeded::construct(TFPipelineData::broker(data), true));
            rt::object!(tracing_scope = StreamScope::construct(TFPipelineData::get_code_tracer(data)));
            print_as_scheduled_graph(
                basic_ostream::shl(
                    print_str(
                        print_str(print_str(StreamScope::stream(tracing_scope), c"----- Graph after ".as_ptr()), phase),
                        c" ----- ".as_ptr(),
                    ),
                    Some(endl),
                ),
                &AsScheduledGraph::new(schedule),
            );
        } else if OptimizedCompilationInfo::trace_turbo_graph(info) {
            // Simple textual RPO.
            rt::object!(scope = UnparkedScopeIfNeeded::construct(TFPipelineData::broker(data), true));
            rt::object!(tracing_scope = StreamScope::construct(TFPipelineData::get_code_tracer(data)));
            print_as_rpo(
                basic_ostream::shl(
                    print_str(
                        print_str(print_str(StreamScope::stream(tracing_scope), c"----- Graph after ".as_ptr()), phase),
                        c" ----- ".as_ptr(),
                    ),
                    Some(endl),
                ),
                &AsRPO::new(graph),
            );
        }
    }
}

impl PhaseName_2 for PrintGraphPhase {
    #[inline(always)]
    unsafe fn phase_name() -> *const i8 { PrintGraphPhase::phase_name() }
}

impl SynchronizationPointName_2 for PrintGraphPhase {
    #[inline(always)]
    unsafe fn synchronization_point_name() -> basic_string_view<i8, CharTraitsI8> {
        PrintGraphPhase::synchronization_point_name()
    }
}

impl Run_2<*const i8> for PrintGraphPhase {
    #[inline(always)]
    unsafe fn run(this: *mut Self, data: *mut TFPipelineData, temp_zone: *mut Zone, phase: *const i8) {
        PrintGraphPhase::run(this, data, temp_zone, phase)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VerifyGraphPhase {
    pub _empty: u8,
}

impl VerifyGraphPhase {
    #[inline]
    pub unsafe fn phase_name() -> *const i8 { c"V8.TFVerifyGraph".as_ptr() }

    #[inline]
    pub unsafe fn synchronization_point_name() -> basic_string_view<i8, CharTraitsI8> {
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"TurbofanVerifyGraph".as_ptr(),
            __size: 19,
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn run(
        this: *mut Self,
        data: *mut TFPipelineData,
        temp_zone: *mut Zone,
        untyped: bool,
        values_only: bool,
    ) {
        let mut code_type = VerifierCodeType::Default;
        match OptimizedCompilationInfo::code_kind(TFPipelineData::info(data)) {
            CodeKind::WASM_FUNCTION
            | CodeKind::WASM_TO_CAPI_FUNCTION
            | CodeKind::WASM_TO_JS_FUNCTION
            | CodeKind::JS_TO_WASM_FUNCTION
            | CodeKind::C_WASM_ENTRY => {
                code_type = VerifierCodeType::Wasm;
            }
            _ => {
                code_type = VerifierCodeType::Default;
            }
        }
        Verifier::run(
            TFPipelineData::graph(data),
            if !untyped { VerifierTyping::TYPED } else { VerifierTyping::UNTYPED },
            if values_only { CheckInputs::ValuesOnly } else { CheckInputs::All },
            code_type,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmTurboshaftWrapperCompilationJob {
    pub base: TurboshaftCompilationJob,
    pub zone: Zone,
    pub debug_name: UniquePtrI8Array,
    pub info: OptimizedCompilationInfo,
    pub sig: *const CanonicalSig,
    pub wrapper_info: WrapperCompilationInfo,
    /// Incoming call descriptor.
    pub call_descriptor: *mut CallDescriptor,
    pub zone_stats: ZoneStats,
    pub turboshaft_data: PipelineData,
    pub data: TFPipelineData,
    pub pipeline: PipelineImpl,
    pub pipeline_statistics: UniquePtrTurbofanPipelineStatistics,
}

impl WasmTurboshaftWrapperCompilationJob {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        UniquePtrTurbofanPipelineStatistics::destroy_8::<Malloced>(&raw mut (*this).pipeline_statistics);
        TFPipelineData::destroy(&raw mut (*this).data);
        PipelineData::destroy(&raw mut (*this).turboshaft_data);
        ZoneStats::destroy(&raw mut (*this).zone_stats);
        OptimizedCompilationInfo::destroy(&raw mut (*this).info);
        UniquePtrI8Array::destroy(&raw mut (*this).debug_name);
        Zone::destroy(&raw mut (*this).zone);
        TurboshaftCompilationJob::destroy(this as *mut TurboshaftCompilationJob);
    }

    #[inline]
    pub unsafe fn construct(
        this: *mut Self,
        isolate: *mut Isolate,
        sig: *const CanonicalSig,
        wrapper_info: WrapperCompilationInfo,
        mut debug_name: UniquePtrI8Array,
        options: *const AssemblerOptions,
    ) {
        let _debug_name = rt::guard(&raw mut debug_name);
        *(this as *mut *const rt::Table) =
            &raw const WASM_TURBOSHAFT_WRAPPER_COMPILATION_JOB_VTABLE.0.0.slots as *const rt::Table;
        *(this as *mut TurboshaftCompilationJob) =
            TurboshaftCompilationJob::new(&raw mut (*this).info, CompilationJobState::ReadyToExecute);
        *(this as *mut *const rt::Table) =
            &raw const WASM_TURBOSHAFT_WRAPPER_COMPILATION_JOB_VTABLE.0.0.slots as *const rt::Table;
        Zone::construct(
            &raw mut (*this).zone,
            WasmEngine::allocator(get_wasm_engine()),
            c"WasmTurboshaftWrapperCompilationJob".as_ptr(),
        );
        (*this).debug_name = UniquePtrI8Array::new_move(&raw mut debug_name);
        OptimizedCompilationInfo::construct(
            &raw mut (*this).info,
            basic_string_view::<i8, CharTraitsI8>::from_s((*this).debug_name.get()),
            &raw mut (*this).zone,
            wrapper_info.code_kind,
            builtin::NoBuiltinId,
        );
        (*this).sig = sig;
        (*this).wrapper_info = wrapper_info;
        (*this).call_descriptor = Self::get_call_descriptor(&raw mut (*this).zone, sig, (*this).wrapper_info.code_kind);
        ZoneStats::construct(&raw mut (*this).zone_stats, Zone::allocator(&raw const (*this).zone));
        PipelineData::construct(
            &raw mut (*this).turboshaft_data,
            &raw mut (*this).zone_stats,
            if matches!((*this).wrapper_info.code_kind, CodeKind::JS_TO_WASM_FUNCTION) {
                TurboshaftPipelineKind::JSToWasm
            } else {
                TurboshaftPipelineKind::Wasm
            },
            isolate,
            &raw mut (*this).info,
            options,
            NO_SOURCE_POSITION,
        );
        TFPipelineData::construct_with_info(
            &raw mut (*this).data,
            &raw mut (*this).zone_stats,
            &raw mut (*this).info,
            isolate,
            WasmEngine::allocator(get_wasm_engine()),
            std::ptr::null_mut::<TFGraph>(),
            std::ptr::null_mut::<JSGraph>(),
            std::ptr::null_mut::<Schedule>(),
            std::ptr::null_mut::<SourcePositionTable>(),
            std::ptr::null_mut::<NodeOriginTable>(),
            std::ptr::null_mut::<JumpOptimizationInfo>(),
            options,
            std::ptr::null::<ProfileDataFromFile>(),
        );
        (*this).pipeline = PipelineImpl::new(&raw mut (*this).data);
        (*this).pipeline_statistics = UniquePtrTurbofanPipelineStatistics::new();
    }

    #[inline]
    pub unsafe fn get_call_descriptor(
        zone: *mut Zone,
        sig: *const CanonicalSig,
        code_kind: CodeKind,
    ) -> *mut CallDescriptor {
        if matches!(code_kind, CodeKind::WASM_TO_JS_FUNCTION) {
            let call_descriptor = get_wasm_call_descriptor::<CanonicalValueType>(
                zone,
                sig as *const Signature<CanonicalValueType>,
                WasmCallKind::WasmImportWrapper,
                false,
            );
            return if is64() { call_descriptor } else { get_i32_wasm_call_descriptor(zone, call_descriptor) };
        }
        if matches!(code_kind, CodeKind::JS_TO_WASM_FUNCTION) {
            return Linkage::get_js_call_descriptor(
                zone,
                false,
                (Signature::<CanonicalValueType>::parameter_count(sig as *const Signature<CanonicalValueType>) as i32)
                    .wrapping_add(1),
                <Flags<CallDescriptorFlag, u32>>::from_flag_call_descriptor_flag(CallDescriptorFlag::NoFlags),
                <Flags<OperatorProperty, u8>>::from_flag_operator_property(OperatorProperty::NoProperties),
            );
        }
        if matches!(code_kind, CodeKind::C_WASM_ENTRY) {
            let flags = <Flags<CallDescriptorFlag, u32>>::from_flag_call_descriptor_flag(
                CallDescriptorFlag::InitializeRootRegister,
            );
            return Linkage::get_simplified_c_descriptor(
                zone,
                c_wasm_entry_signature(),
                flags,
                <Flags<OperatorProperty, u8>>::from_flag_operator_property(OperatorProperty::NoThrow),
            );
        }
        unreachable!()
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmTurboshaftWrapperCompilationJobVtable {
    pub destroy: unsafe fn(*mut WasmTurboshaftWrapperCompilationJob),
    pub delete: unsafe fn(*mut WasmTurboshaftWrapperCompilationJob),
    pub prepare_job_impl: unsafe fn(*mut WasmTurboshaftWrapperCompilationJob, *mut Isolate) -> u32,
    pub execute_job_impl:
        unsafe fn(*mut WasmTurboshaftWrapperCompilationJob, *mut RuntimeCallStats, *mut LocalIsolate) -> u32,
    pub finalize_job_impl: unsafe fn(*mut WasmTurboshaftWrapperCompilationJob, *mut Isolate) -> u32,
}

pub static WASM_TURBOSHAFT_WRAPPER_COMPILATION_JOB_VTABLE: rt::Const<(
    rt::VTable<WasmTurboshaftWrapperCompilationJobVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WasmTurboshaftWrapperCompilationJobVtable {
        destroy: WasmTurboshaftWrapperCompilationJob::destroy,
        delete: |p0| unsafe {
            WasmTurboshaftWrapperCompilationJob::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        prepare_job_impl: |p0, p1| unsafe { WasmTurboshaftWrapperCompilationJob::prepare_job_impl(p0, p1) as u32 },
        execute_job_impl: |p0, p1, p2| unsafe {
            WasmTurboshaftWrapperCompilationJob::execute_job_impl(p0, p1, p2) as u32
        },
        finalize_job_impl: |p0, p1| unsafe { WasmTurboshaftWrapperCompilationJob::finalize_job_impl(p0, p1) as u32 },
    },
},));

impl Pipeline {
    pub unsafe fn new_wasm_turboshaft_wrapper_compilation_job(
        isolate: *mut Isolate,
        sig: *const CanonicalSig,
        wrapper_info: WrapperCompilationInfo,
        mut debug_name: UniquePtrI8Array,
        options: *const AssemblerOptions,
    ) -> UniquePtrTurboshaftCompilationJob {
        let _debug_name = rt::guard(&raw mut debug_name);
        UniquePtrTurboshaftCompilationJob::from_unique_ptr::<
            UniquePtrWasmTurboshaftWrapperCompilationJob,
            WasmTurboshaftWrapperCompilationJob,
        >(
            &mut rt::scoped(make_unique_wasm_turboshaft_wrapper_compilation_job(
                isolate,
                sig,
                wrapper_info,
                &raw mut debug_name,
                options,
            ))
            .0,
        )
    }
}

/// Temporary helpers for logic shared by the TurboFan and Turboshaft wrapper
/// compilation jobs. Remove them once wrappers are fully ported to Turboshaft.
pub unsafe fn trace_wrapper_compilation_str(
    compiler: *const i8,
    info: *mut OptimizedCompilationInfo,
    data: *mut TFPipelineData,
) {
    if OptimizedCompilationInfo::trace_turbo_json(info) || OptimizedCompilationInfo::trace_turbo_graph(info) {
        rt::object!(tracing_scope = StreamScope::construct(TFPipelineData::get_code_tracer(data)));
        basic_ostream::shl(
            print_str(
                print_str(
                    print_str(
                        print_str(
                            print_str(
                                StreamScope::stream(tracing_scope),
                                c"---------------------------------------------------\n".as_ptr(),
                            ),
                            c"Begin compiling method ".as_ptr(),
                        ),
                        rt::scoped(OptimizedCompilationInfo::get_debug_name(info)).0.get(),
                    ),
                    c" using ".as_ptr(),
                ),
                compiler,
            ),
            Some(endl),
        );
    }
    if OptimizedCompilationInfo::trace_turbo_json(info) {
        rt::object!(json_of = TurboJsonFile::construct(info, ios_base::TRUNC));
        print_str(
            print_str(
                print_str(json_of as *mut basic_ostream, c"{\"function\":\"".as_ptr()),
                rt::scoped(OptimizedCompilationInfo::get_debug_name(info)).0.get(),
            ),
            c"\", \"source\":\"\",\n\"phases\":[".as_ptr(),
        );
    }
}

pub unsafe fn trace_wrapper_compilation(info: *mut OptimizedCompilationInfo, data: *mut PipelineData) {
    if OptimizedCompilationInfo::trace_turbo_json(info) || OptimizedCompilationInfo::trace_turbo_graph(info) {
        rt::object!(tracing_scope = StreamScope::construct(PipelineData::get_code_tracer(data)));
        basic_ostream::shl(
            print_str(
                print_str(
                    print_str(
                        print_str(
                            StreamScope::stream(tracing_scope),
                            c"---------------------------------------------------\n".as_ptr(),
                        ),
                        c"Begin compiling method ".as_ptr(),
                    ),
                    rt::scoped(OptimizedCompilationInfo::get_debug_name(info)).0.get(),
                ),
                c" using Turboshaft".as_ptr(),
            ),
            Some(endl),
        );
    }
    if OptimizedCompilationInfo::trace_turbo_json(info) {
        rt::object!(json_of = TurboJsonFile::construct(info, ios_base::TRUNC));
        print_str(
            print_str(
                print_str(json_of as *mut basic_ostream, c"{\"function\":\"".as_ptr()),
                rt::scoped(OptimizedCompilationInfo::get_debug_name(info)).0.get(),
            ),
            c"\", \"source\":\"\",\n\"phases\":[".as_ptr(),
        );
    }
}

pub unsafe fn finalize_wrapper_compilation(
    turboshaft_data: *mut PipelineData,
    info: *mut OptimizedCompilationInfo,
    call_descriptor: *mut CallDescriptor,
    isolate: *mut Isolate,
    method_name: *const i8,
) -> CompilationJobStatus {
    let mut code = Handle::<Code>::new();
    rt::scoped!(pipelines::Pipeline, pipeline = pipelines::Pipeline::new_no_linkage(turboshaft_data, NO_LINKAGE));
    if !pipelines::Pipeline::finalize_code(&raw mut pipeline, !call_descriptor.is_null()).to_handle(&raw mut code) {
        V8::fatal_process_out_of_memory(isolate, method_name, NO_OOM_DETAILS.p());
    }
    OptimizedCompilationInfo::set_code(info, code);
    if Isolate::is_logging_code_creation(isolate) {
        Logger::code_create_event(
            Isolate::logger(isolate),
            CodeTag::Stub,
            DirectHandle::<AbstractCode>::from_handle(cast::<Handle<Code>, Handle<AbstractCode>, AbstractCode, Code>(
                code,
            )),
            rt::scoped(OptimizedCompilationInfo::get_debug_name(info)).0.get(),
        );
    }
    if matches!(Code::kind(code.arrow().arrow()), CodeKind::WASM_TO_JS_FUNCTION) {
        Code::set_wasm_js_tagged_parameter_count(
            code.arrow().arrow(),
            (CallDescriptor::get_tagged_parameter_slots(call_descriptor) & 0xffff) as u16,
        );
        Code::set_wasm_js_first_tagged_parameter(
            code.arrow().arrow(),
            (CallDescriptor::get_tagged_parameter_slots(call_descriptor) >> 16) as u16,
        );
    }
    CompilationJobStatus::SUCCEEDED
}

impl WasmTurboshaftWrapperCompilationJob {
    pub unsafe fn prepare_job_impl(this: *mut Self, isolate: *mut Isolate) -> CompilationJobStatus { unreachable!() }

    pub unsafe fn execute_job_impl(
        this: *mut Self,
        stats: *mut RuntimeCallStats,
        local_isolate: *mut LocalIsolate,
    ) -> CompilationJobStatus {
        if (*V8_FLAGS.p()).turbo_stats.to_bool() || (*V8_FLAGS.p()).turbo_stats_nvp.to_bool() {
            UniquePtrTurbofanPipelineStatistics::assign_move_unique_ptr_move_4::<Malloced>(
                &raw mut (*this).pipeline_statistics,
                &mut rt::scoped(make_unique_turbofan_pipeline_statistics(
                    &raw mut (*this).info,
                    &mut rt::scoped(WasmEngine::get_or_create_turbo_statistics(get_wasm_engine())).0,
                    &mut &raw mut (*this).zone_stats,
                ))
                .0,
            );
            TurbofanPipelineStatistics::begin_phase_kind(
                (*this).pipeline_statistics.arrow(),
                c"V8.WasmStubCodegen".as_ptr(),
            );
        }
        trace_wrapper_compilation(&raw mut (*this).info, &raw mut (*this).turboshaft_data);
        let mut linkage = Linkage::new((*this).call_descriptor);
        PipelineData::set_pipeline_statistics(&raw mut (*this).turboshaft_data, (*this).pipeline_statistics.get());
        PipelineData::set_is_wasm_wrapper(&raw mut (*this).turboshaft_data, (*this).sig);
        PipelineData::initialize_graph_component(
            &raw mut (*this).turboshaft_data,
            std::ptr::null_mut::<SourcePositionTable>(),
            GraphOrigin::PureTurboshaft,
        );
        build_wasm_wrapper(
            &raw mut (*this).turboshaft_data,
            PipelineData::graph(&raw const (*this).turboshaft_data),
            (*this).sig,
            (*this).wrapper_info,
            DirectHandle::<JSReceiver>::new(),
        );
        let mut code_tracer: *mut CodeTracer = std::ptr::null_mut::<CodeTracer>();
        if OptimizedCompilationInfo::trace_turbo_graph(&raw const (*this).info) {
            // NOTE: We must not call `get_code_tracer` if tracing is not enabled,
            // because it may not yet be initialized then and doing so from the
            // background thread is not threadsafe.
            code_tracer = PipelineData::get_code_tracer(&raw const (*this).turboshaft_data);
        }
        print_turboshaft_graph(&raw mut (*this).turboshaft_data, code_tracer, c"Graph generation".as_ptr());
        rt::scoped!(
            pipelines::Pipeline,
            turboshaft_pipeline = pipelines::Pipeline::new(&raw mut (*this).turboshaft_data, &raw const linkage)
        );
        // Skip the LoopUnrolling, WasmGCOptimize and WasmLowering phases for
        // wrappers.
        // TODO(14108): Do we need value numbering if wasm_opt is turned off?
        if FlagValues::WASM_OPT.to_bool() {
            if !pipelines::Pipeline::run::<WasmOptimizePhase>(&raw mut turboshaft_pipeline) {
                return CompilationJobStatus::FAILED;
            }
        }
        if !is64() {
            if !pipelines::Pipeline::run::<Int64LoweringPhase>(&raw mut turboshaft_pipeline) {
                return CompilationJobStatus::FAILED;
            }
        }
        if !pipelines::Pipeline::run::<WasmDeadCodeEliminationPhase>(&raw mut turboshaft_pipeline) {
            return CompilationJobStatus::FAILED;
        }
        if (*V8_FLAGS.p()).turboshaft_enable_debug_features.to_bool() {
            // This phase has to run very late to allow all previous phases to use
            // debug features.
            if !pipelines::Pipeline::run::<DebugFeatureLoweringPhase>(&raw mut turboshaft_pipeline) {
                return CompilationJobStatus::FAILED;
            }
        }
        pipelines::Pipeline::begin_phase_kind(&raw mut turboshaft_pipeline, c"V8.InstructionSelection".as_ptr());
        let success = generate_code_from_turboshaft_graph(
            &raw mut linkage,
            &raw mut turboshaft_pipeline,
            &raw mut (*this).pipeline,
            <shared_ptr<OsrHelper>>::new(),
        );
        if success { CompilationJobStatus::SUCCEEDED } else { CompilationJobStatus::FAILED }
    }

    pub unsafe fn finalize_job_impl(this: *mut Self, isolate: *mut Isolate) -> CompilationJobStatus {
        finalize_wrapper_compilation(
            &raw mut (*this).turboshaft_data,
            &raw mut (*this).info,
            (*this).call_descriptor,
            isolate,
            c"WasmTurboshaftWrapperCompilationJob::FinalizeJobImpl".as_ptr(),
        )
    }
}

impl PipelineImpl {
    pub unsafe fn run_print_and_verify(this: *mut Self, mut phase: *const i8, mut untyped: bool) {
        if OptimizedCompilationInfo::trace_turbo_json(Self::info(this))
            || OptimizedCompilationInfo::trace_turbo_graph(Self::info(this))
        {
            use_2!(Use::new::<bool>(&mut Self::run_2::<*const i8, PrintGraphPhase>(this, &raw mut phase)));
        }
        if (*V8_FLAGS.p()).turbo_verify.to_bool() {
            use_2!(Use::new::<bool>(&mut Self::run_bool(this, &raw mut untyped)));
        }
    }

    /// Step A.1. Initialize the heap broker.
    pub unsafe fn initialize_heap_broker(this: *mut Self) -> bool {
        let data = (*this).data;
        TFPipelineData::begin_phase_kind(data, c"V8.TFBrokerInitAndSerialization".as_ptr());
        if OptimizedCompilationInfo::trace_turbo_json(Self::info(this))
            || OptimizedCompilationInfo::trace_turbo_graph(Self::info(this))
        {
            rt::object!(tracing_scope = StreamScope::construct(TFPipelineData::get_code_tracer(data)));
            basic_ostream::shl(
                print_str(
                    print_str(
                        print_str(
                            print_str(
                                StreamScope::stream(tracing_scope),
                                c"---------------------------------------------------\n".as_ptr(),
                            ),
                            c"Begin compiling method ".as_ptr(),
                        ),
                        rt::scoped(OptimizedCompilationInfo::get_debug_name(Self::info(this))).0.get(),
                    ),
                    c" using TurboFan".as_ptr(),
                ),
                Some(endl),
            );
        }
        if OptimizedCompilationInfo::trace_turbo_json(Self::info(this)) {
            rt::object!(tcf = TurboCfgFile::construct(Self::isolate(this)));
            print_as_c1_v_compilation(tcf as *mut basic_ostream, &AsC1VCompilation::new(Self::info(this)));
        }
        if OptimizedCompilationInfo::has_bytecode_array(TFPipelineData::info(data)) {
            if PrimitiveArrayBaseTrustedByteArray::data_size(
                BytecodeArray::source_position_table(
                    OptimizedCompilationInfo::bytecode_array(TFPipelineData::info(data)).arrow().arrow(),
                )
                .arrow() as *const PrimitiveArrayBaseTrustedByteArray,
            ) == 0
            {
                SourcePositionTable::disable(TFPipelineData::source_positions(data));
            }
            SourcePositionTable::add_decorator(TFPipelineData::source_positions(data));
        }
        if OptimizedCompilationInfo::trace_turbo_json(TFPipelineData::info(data)) {
            NodeOriginTable::add_decorator(TFPipelineData::node_origins(data));
        }
        if !Self::run::<HeapBrokerInitializationPhase>(this) {
            return false;
        }
        JSHeapBroker::stop_serializing(TFPipelineData::broker(data));
        TFPipelineData::end_phase_kind(data);
        !OptimizedCompilationInfo::was_cancelled(Self::info(this))
    }

    /// Step A.2. Run the graph creation and initial optimization passes.
    pub unsafe fn create_graph(this: *mut Self, mut linkage: *mut Linkage) -> bool {
        let data = (*this).data;
        rt::object!(unparked_scope = UnparkedScopeIfNeeded::construct(TFPipelineData::broker(data), true));
        TFPipelineData::begin_phase_kind(data, c"V8.TFGraphCreation".as_ptr());
        if !Self::run_2::<*mut Linkage, GraphBuilderPhase>(this, &raw mut linkage) {
            return false;
        }
        Self::run_print_and_verify(this, GraphBuilderPhase::phase_name(), true);
        // Perform function context specialization and inlining (if enabled).
        if !Self::run::<InliningPhase>(this) {
            return false;
        }
        Self::run_print_and_verify(this, InliningPhase::phase_name(), true);
        // Determine the Typer operation flags.
        let shared_info = make_ref_handle::<SharedFunctionInfo, SharedFunctionInfoRef>(
            TFPipelineData::broker(data),
            OptimizedCompilationInfo::shared_info(Self::info(this)),
        );
        if is_sloppy(SharedFunctionInfoRef::language_mode(&raw const shared_info))
            && SharedFunctionInfoRef::is_user_java_script(&raw const shared_info)
        {
            // Sloppy mode functions always have an Object for this.
            TFPipelineData::add_typer_flag(data, TyperFlag::ThisIsReceiver);
        }
        if is_class_constructor(SharedFunctionInfoRef::kind(&raw const shared_info)) {
            // Class constructors cannot be [[Call]]ed.
            TFPipelineData::add_typer_flag(data, TyperFlag::NewTargetIsReceiver);
        }
        TFPipelineData::end_phase_kind(data);
        !OptimizedCompilationInfo::was_cancelled(Self::info(this))
    }

    /// Step B. Run the concurrent optimization passes.
    pub unsafe fn optimize_turbofan_graph(this: *mut Self, mut linkage: *mut Linkage) -> bool {
        let data = (*this).data;
        TFPipelineData::begin_phase_kind(data, c"V8.TFLowering".as_ptr());
        // Trim the graph before typing to ensure all nodes are typed.
        if !Self::run::<EarlyGraphTrimmingPhase>(this) {
            return false;
        }
        Self::run_print_and_verify(this, EarlyGraphTrimmingPhase::phase_name(), true);
        // Type the graph and keep the Typer running such that new nodes get
        // automatically typed when they are created.
        if !Self::run_2::<*mut Typer, TyperPhase>(this, &mut TFPipelineData::create_typer(data)) {
            return false;
        }
        Self::run_print_and_verify(this, TyperPhase::phase_name(), false);
        if !Self::run::<TypedLoweringPhase>(this) {
            return false;
        }
        Self::run_print_and_verify(this, TypedLoweringPhase::phase_name(), false);
        if OptimizedCompilationInfo::loop_peeling(TFPipelineData::info(data)) {
            if !Self::run::<LoopPeelingPhase>(this) {
                return false;
            }
            Self::run_print_and_verify(this, LoopPeelingPhase::phase_name(), true);
        } else {
            if !Self::run::<LoopExitEliminationPhase>(this) {
                return false;
            }
            Self::run_print_and_verify(this, LoopExitEliminationPhase::phase_name(), true);
        }
        if (*V8_FLAGS.p()).turbo_load_elimination.to_bool() {
            if !Self::run::<LoadEliminationPhase>(this) {
                return false;
            }
            Self::run_print_and_verify(this, LoadEliminationPhase::phase_name(), false);
        }
        TFPipelineData::delete_typer(data);
        if (*V8_FLAGS.p()).turbo_escape.to_bool() {
            if !Self::run::<EscapeAnalysisPhase>(this) {
                return false;
            }
            Self::run_print_and_verify(this, EscapeAnalysisPhase::phase_name(), false);
        }
        if (*V8_FLAGS.p()).assert_types.to_bool() {
            if !Self::run::<TypeAssertionsPhase>(this) {
                return false;
            }
            Self::run_print_and_verify(this, TypeAssertionsPhase::phase_name(), false);
        }
        // Perform simplified lowering. This has to run w/o the Typer decorator,
        // because we cannot compute meaningful types anyways, and the computed
        // types might even conflict with the representation/truncation logic.
        if !Self::run_2::<*mut Linkage, SimplifiedLoweringPhase>(this, &raw mut linkage) {
            return false;
        }
        Self::run_print_and_verify(this, SimplifiedLoweringPhase::phase_name(), true);
        if TFPipelineData::has_js_wasm_calls(data) {
            if !Self::run::<JSWasmInliningPhase>(this) {
                return false;
            }
            Self::run_print_and_verify(this, JSWasmInliningPhase::phase_name(), true);
            if !Self::run_i32(this, &mut -1) {
                return false;
            }
            Self::run_print_and_verify(this, WasmTypingPhase::phase_name(), true);
            if FlagValues::WASM_OPT.to_bool() {
                if !Self::run_wasm_module(
                    this,
                    &mut NativeModule::module(TFPipelineData::wasm_native_module_for_inlining(data)),
                    &mut TFPipelineData::jsgraph(data),
                ) {
                    return false;
                }
                Self::run_print_and_verify(this, WasmGCOptimizationPhase::phase_name(), true);
            }
            if !Self::run::<JSWasmLoweringPhase>(this) {
                return false;
            }
            Self::run_print_and_verify(this, JSWasmLoweringPhase::phase_name(), true);
            if (*V8_FLAGS.p()).turbo_optimize_inlined_js_wasm_wrappers.to_bool() && FlagValues::WASM_OPT.to_bool() {
                let mut detected =
                    WasmDetectedFeatures::from_wasm_detected_feature(EnumSet::<WasmDetectedFeature, usize> {
                        bits: 2097152,
                        _of: std::marker::PhantomData,
                    });
                if !Self::run_signalling_nan_propagation(
                    this,
                    &mut SignallingNanPropagation::SilenceSignallingNan,
                    &raw mut detected,
                ) {
                    return false;
                }
                Self::run_print_and_verify(this, WasmOptimizationPhase::phase_name(), true);
            }
        }
        // Run generic lowering pass.
        if !Self::run::<GenericLoweringPhase>(this) {
            return false;
        }
        Self::run_print_and_verify(this, GenericLoweringPhase::phase_name(), true);
        TFPipelineData::begin_phase_kind(data, c"V8.TFBlockBuilding".as_ptr());
        TFPipelineData::initialize_frame_data(data, Linkage::get_incoming_descriptor(linkage));
        // Run early optimization pass.
        if !Self::run::<EarlyOptimizationPhase>(this) {
            return false;
        }
        Self::run_print_and_verify(this, EarlyOptimizationPhase::phase_name(), true);
        SourcePositionTable::remove_decorator(TFPipelineData::source_positions(data));
        if OptimizedCompilationInfo::trace_turbo_json(TFPipelineData::info(data)) {
            NodeOriginTable::remove_decorator(TFPipelineData::node_origins(data));
        }
        if !Self::compute_scheduled_graph(this) {
            return false;
        }
        !OptimizedCompilationInfo::was_cancelled(Self::info(this))
    }
}

pub trait HashGraphForPgo: Sized {
    unsafe fn hash_graph_for_pgo(graph: Self) -> i32;
}

pub unsafe fn hash_graph_for_pgo(mut graph: *const Graph) -> i32 {
    let mut hash: usize = 0;
    let range = Graph::all_operations_const(graph);
    let mut begin = iterator_range::<OperationIterator<*const Graph>>::begin_2(&raw const range);
    let end = iterator_range::<OperationIterator<*const Graph>>::end_2(&raw const range);
    while begin.ne(end) {
        let op = OperationIterator::<*const Graph>::deref(&raw mut begin);
        visit_operation(op, &mut HashGraphForPGOClosure { hash: &raw mut hash, graph: &raw mut graph });
        OperationIterator::<*const Graph>::inc(&raw mut begin);
    }
    TaggedSmi::with_ptr(int_to_smi(hash as i32)).value()
}

impl HashGraphForPgo for *const Graph {
    #[inline(always)]
    unsafe fn hash_graph_for_pgo(graph: Self) -> i32 { hash_graph_for_pgo(graph) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashGraphForPGOClosure {
    pub hash: *mut usize,
    pub graph: *mut *const Graph,
}

impl HashGraphForPGOClosure {
    #[inline]
    pub unsafe fn call_2<derived_auto: Copy>(this: *const Self, derived: *const derived_auto)
    where
        OperationT<derived_auto>: Opcode_2,
        FixedArityOperationT<1, derived_auto>: InputCount_2,
        derived_auto: Options_2,
    {
        let op_hash = OperationT::<derived_auto>::hash_value_2(derived as *const OperationT<derived_auto>);
        *(*this).hash = fast_hash_combine_with_acc(*(*this).hash, op_hash);
        // Use for tracing while developing:
    }

    #[inline]
    pub unsafe fn call<derived_auto: Copy>(this: *const Self, derived: *const derived_auto)
    where
        OperationT<derived_auto>: HashValue,
    {
        let op_hash = <OperationT<derived_auto> as HashValue>::hash_value(derived as *const OperationT<derived_auto>);
        *(*this).hash = fast_hash_combine_with_acc(*(*this).hash, op_hash);
        // Use for tracing while developing:
    }

    #[inline]
    pub unsafe fn call_3<derived_auto: Copy, T: Copy>(this: *const Self, derived: *const derived_auto)
    where
        *const T: FastHashCombine_2<T>,
        OperationT<derived_auto>: Opcode_6,
        derived_auto: Options<T>,
    {
        let op_hash = OperationT::<derived_auto>::hash_value_5::<T>(derived as *const OperationT<derived_auto>);
        *(*this).hash = fast_hash_combine_with_acc(*(*this).hash, op_hash);
        // Use for tracing while developing:
    }

    #[inline]
    pub unsafe fn call_4<derived_auto: Copy>(this: *const Self, derived: *const derived_auto)
    where
        OperationT<derived_auto>: Opcode_3,
        FixedArityOperationT<2, derived_auto>: InputCount_3,
        derived_auto: Options_2,
    {
        let op_hash = OperationT::<derived_auto>::hash_value_7(derived as *const OperationT<derived_auto>);
        *(*this).hash = fast_hash_combine_with_acc(*(*this).hash, op_hash);
        // Use for tracing while developing:
    }

    #[inline]
    pub unsafe fn call_5<derived_auto: Copy>(this: *const Self, derived: *const derived_auto)
    where
        derived_auto: HashValue_2,
    {
        let op_hash = <derived_auto as HashValue_2>::hash_value(derived, HashingStrategy::MakeSnapshotStable);
        *(*this).hash = fast_hash_combine_with_acc(*(*this).hash, op_hash);
        // Use for tracing while developing:
    }

    #[inline]
    pub unsafe fn call_6<derived_auto: Copy>(this: *const Self, derived: *const derived_auto)
    where
        OperationT<derived_auto>: Opcode_5,
        FixedArityOperationT<0, derived_auto>: InputCount,
        derived_auto: Options_2,
    {
        let op_hash = OperationT::<derived_auto>::hash_value_8(derived as *const OperationT<derived_auto>);
        *(*this).hash = fast_hash_combine_with_acc(*(*this).hash, op_hash);
        // Use for tracing while developing:
    }

    #[inline]
    pub unsafe fn call_7<derived_auto: Copy>(this: *const Self, derived: *const derived_auto)
    where
        OperationT<derived_auto>: Opcode_4,
        FixedArityOperationT<3, derived_auto>: InputCount_4,
        derived_auto: Options_2,
    {
        let op_hash = OperationT::<derived_auto>::hash_value_9(derived as *const OperationT<derived_auto>);
        *(*this).hash = fast_hash_combine_with_acc(*(*this).hash, op_hash);
        // Use for tracing while developing:
    }

    #[inline]
    pub unsafe fn call_8<derived_auto: Copy, T: Copy>(this: *const Self, derived: *const derived_auto)
    where
        *const T: FastHashCombine_2<T>,
        OperationT<derived_auto>: Opcode_9,
        FixedArityOperationT<2, derived_auto>: InputCount_3,
        derived_auto: Options<T>,
    {
        let op_hash = OperationT::<derived_auto>::hash_value_10::<T>(derived as *const OperationT<derived_auto>);
        *(*this).hash = fast_hash_combine_with_acc(*(*this).hash, op_hash);
        // Use for tracing while developing:
    }

    #[inline]
    pub unsafe fn call_9<derived_auto: Copy>(this: *const Self, derived: *const derived_auto)
    where
        derived_auto: HashValue_3,
    {
        let op_hash = <derived_auto as HashValue_3>::hash_value(derived);
        *(*this).hash = fast_hash_combine_with_acc(*(*this).hash, op_hash);
        // Use for tracing while developing:
    }

    #[inline]
    pub unsafe fn call_10<derived_auto: Copy, T: Copy>(this: *const Self, derived: *const derived_auto)
    where
        OperationT<derived_auto>: Opcode_10,
        FixedArityOperationT<1, derived_auto>: InputCount_2,
        derived_auto: Options<tuple<*const T>>,
    {
        let op_hash = OperationT::<derived_auto>::hash_value_11::<T>(derived as *const OperationT<derived_auto>);
        *(*this).hash = fast_hash_combine_with_acc(*(*this).hash, op_hash);
        // Use for tracing while developing:
    }

    #[inline]
    pub unsafe fn call_11<derived_auto: Copy, T: Copy>(this: *const Self, derived: *const derived_auto)
    where
        OperationT<derived_auto>: Opcode_12,
        FixedArityOperationT<2, derived_auto>: InputCount_3,
        derived_auto: Options<tuple<*const T>>,
    {
        let op_hash = OperationT::<derived_auto>::hash_value_14::<T>(derived as *const OperationT<derived_auto>);
        *(*this).hash = fast_hash_combine_with_acc(*(*this).hash, op_hash);
        // Use for tracing while developing:
    }

    #[inline]
    pub unsafe fn call_12<derived_auto: Copy, T: Copy>(this: *const Self, derived: *const derived_auto)
    where
        *const T: FastHashCombine_2<T>,
        OperationT<derived_auto>: Opcode_7,
        derived_auto: Options<T>,
    {
        let op_hash = OperationT::<derived_auto>::hash_value_16::<T>(derived as *const OperationT<derived_auto>);
        *(*this).hash = fast_hash_combine_with_acc(*(*this).hash, op_hash);
        // Use for tracing while developing:
    }

    #[inline]
    pub unsafe fn call_13<derived_auto: Copy>(this: *const Self, derived: *const derived_auto)
    where
        OperationT<derived_auto>: Opcode_6,
        derived_auto: Options_2,
    {
        let op_hash = OperationT::<derived_auto>::hash_value_17(derived as *const OperationT<derived_auto>);
        *(*this).hash = fast_hash_combine_with_acc(*(*this).hash, op_hash);
        // Use for tracing while developing:
    }

    #[inline]
    pub unsafe fn call_14<derived_auto: Copy, const N: usize>(this: *const Self, derived: *const derived_auto)
    where
        OperationT<derived_auto>: Opcode_13,
        FixedArityOperationT<0, derived_auto>: InputCount,
        derived_auto: Options<tuple<array<u8, N>>>,
    {
        let op_hash = OperationT::<derived_auto>::hash_value_18::<N>(derived as *const OperationT<derived_auto>);
        *(*this).hash = fast_hash_combine_with_acc(*(*this).hash, op_hash);
        // Use for tracing while developing:
    }

    #[inline]
    pub unsafe fn call_15<derived_auto: Copy, T: Copy, U: Copy>(this: *const Self, derived: *const derived_auto)
    where
        *const T: FastHashCombine_3<U>,
        OperationT<derived_auto>: Opcode_14,
        FixedArityOperationT<2, derived_auto>: InputCount_3,
        derived_auto: Options<tuple_2<T, U>>,
    {
        let op_hash = OperationT::<derived_auto>::hash_value_19::<T, U>(derived as *const OperationT<derived_auto>);
        *(*this).hash = fast_hash_combine_with_acc(*(*this).hash, op_hash);
        // Use for tracing while developing:
    }

    #[inline]
    pub unsafe fn call_16<derived_auto: Copy>(this: *const Self, derived: *const derived_auto)
    where
        OperationT<derived_auto>: Opcode_11,
        derived_auto: Options<tuple<WasmTypeCheckConfig>>,
    {
        let op_hash = OperationT::<derived_auto>::hash_value_21(derived as *const OperationT<derived_auto>);
        *(*this).hash = fast_hash_combine_with_acc(*(*this).hash, op_hash);
        // Use for tracing while developing:
    }

    #[inline]
    pub unsafe fn call_arguments_length_op(this: *const Self, derived: *const ArgumentsLengthOp) {
        let op_hash = OperationT::<ArgumentsLengthOp>::hash_value_arguments_length_op(
            derived as *const OperationT<ArgumentsLengthOp>,
        );
        *(*this).hash = fast_hash_combine_with_acc(*(*this).hash, op_hash);
        // Use for tracing while developing:
    }

    #[inline]
    pub unsafe fn call_array_atomic_rmw_op(this: *const Self, derived: *const ArrayAtomicRMWOp) {
        let op_hash = OperationT::<ArrayAtomicRMWOp>::hash_value_array_atomic_rmw_op(
            derived as *const OperationT<ArrayAtomicRMWOp>,
        );
        *(*this).hash = fast_hash_combine_with_acc(*(*this).hash, op_hash);
        // Use for tracing while developing:
    }

    #[inline]
    pub unsafe fn call_array_get_op(this: *const Self, derived: *const ArrayGetOp) {
        let op_hash = OperationT::<ArrayGetOp>::hash_value_array_get_op(derived as *const OperationT<ArrayGetOp>);
        *(*this).hash = fast_hash_combine_with_acc(*(*this).hash, op_hash);
        // Use for tracing while developing:
    }

    #[inline]
    pub unsafe fn call_array_length_op(this: *const Self, derived: *const ArrayLengthOp) {
        let op_hash =
            OperationT::<ArrayLengthOp>::hash_value_array_length_op(derived as *const OperationT<ArrayLengthOp>);
        *(*this).hash = fast_hash_combine_with_acc(*(*this).hash, op_hash);
        // Use for tracing while developing:
    }

    #[inline]
    pub unsafe fn call_assert_not_null_op(this: *const Self, derived: *const AssertNotNullOp) {
        let op_hash =
            OperationT::<AssertNotNullOp>::hash_value_assert_not_null_op(derived as *const OperationT<AssertNotNullOp>);
        *(*this).hash = fast_hash_combine_with_acc(*(*this).hash, op_hash);
        // Use for tracing while developing:
    }

    #[inline]
    pub unsafe fn call_atomic_word32_pair_op(this: *const Self, derived: *const AtomicWord32PairOp) {
        let op_hash = OperationT::<AtomicWord32PairOp>::hash_value_atomic_word32_pair_op(
            derived as *const OperationT<AtomicWord32PairOp>,
        );
        *(*this).hash = fast_hash_combine_with_acc(*(*this).hash, op_hash);
        // Use for tracing while developing:
    }

    #[inline]
    pub unsafe fn call_change_or_deopt_op(this: *const Self, derived: *const ChangeOrDeoptOp) {
        let op_hash =
            OperationT::<ChangeOrDeoptOp>::hash_value_change_or_deopt_op(derived as *const OperationT<ChangeOrDeoptOp>);
        *(*this).hash = fast_hash_combine_with_acc(*(*this).hash, op_hash);
        // Use for tracing while developing:
    }

    #[inline]
    pub unsafe fn call_check_maps_op(this: *const Self, derived: *const CheckMapsOp) {
        let op_hash = OperationT::<CheckMapsOp>::hash_value_check_maps_op(derived as *const OperationT<CheckMapsOp>);
        *(*this).hash = fast_hash_combine_with_acc(*(*this).hash, op_hash);
        // Use for tracing while developing:
    }

    #[inline]
    pub unsafe fn call_comment_op(this: *const Self, derived: *const CommentOp) {
        let op_hash = OperationT::<CommentOp>::hash_value_comment_op(derived as *const OperationT<CommentOp>);
        *(*this).hash = fast_hash_combine_with_acc(*(*this).hash, op_hash);
        // Use for tracing while developing:
    }

    #[inline]
    pub unsafe fn call_compare_maps_op(this: *const Self, derived: *const CompareMapsOp) {
        let op_hash =
            OperationT::<CompareMapsOp>::hash_value_compare_maps_op(derived as *const OperationT<CompareMapsOp>);
        *(*this).hash = fast_hash_combine_with_acc(*(*this).hash, op_hash);
        // Use for tracing while developing:
    }

    #[inline]
    pub unsafe fn call_convert_js_primitive_to_untagged_or_deopt_op(
        this: *const Self,
        derived: *const ConvertJSPrimitiveToUntaggedOrDeoptOp,
    ) {
        let op_hash = OperationT::<ConvertJSPrimitiveToUntaggedOrDeoptOp>::hash_value_convert_js_primitive_to_untagged_or_deopt_op(derived as *const OperationT<ConvertJSPrimitiveToUntaggedOrDeoptOp>);
        *(*this).hash = fast_hash_combine_with_acc(*(*this).hash, op_hash);
        // Use for tracing while developing:
    }

    #[inline]
    pub unsafe fn call_convert_word_to_smi_or_deopt_op(this: *const Self, derived: *const ConvertWordToSmiOrDeoptOp) {
        let op_hash = OperationT::<ConvertWordToSmiOrDeoptOp>::hash_value_convert_word_to_smi_or_deopt_op(
            derived as *const OperationT<ConvertWordToSmiOrDeoptOp>,
        );
        *(*this).hash = fast_hash_combine_with_acc(*(*this).hash, op_hash);
        // Use for tracing while developing:
    }

    #[inline]
    pub unsafe fn call_fast_api_call_op(this: *const Self, derived: *const FastApiCallOp) {
        let op_hash =
            OperationT::<FastApiCallOp>::hash_value_fast_api_call_op(derived as *const OperationT<FastApiCallOp>);
        *(*this).hash = fast_hash_combine_with_acc(*(*this).hash, op_hash);
        // Use for tracing while developing:
    }

    #[inline]
    pub unsafe fn call_load_dictionary_field_op(this: *const Self, derived: *const LoadDictionaryFieldOp) {
        let op_hash = OperationT::<LoadDictionaryFieldOp>::hash_value_load_dictionary_field_op(
            derived as *const OperationT<LoadDictionaryFieldOp>,
        );
        *(*this).hash = fast_hash_combine_with_acc(*(*this).hash, op_hash);
        // Use for tracing while developing:
    }

    #[inline]
    pub unsafe fn call_load_trusted_pointer_op(this: *const Self, derived: *const LoadTrustedPointerOp) {
        let op_hash = OperationT::<LoadTrustedPointerOp>::hash_value_load_trusted_pointer_op(
            derived as *const OperationT<LoadTrustedPointerOp>,
        );
        *(*this).hash = fast_hash_combine_with_acc(*(*this).hash, op_hash);
        // Use for tracing while developing:
    }

    #[inline]
    pub unsafe fn call_maybe_grow_fast_elements_op(this: *const Self, derived: *const MaybeGrowFastElementsOp) {
        let op_hash = OperationT::<MaybeGrowFastElementsOp>::hash_value_maybe_grow_fast_elements_op(
            derived as *const OperationT<MaybeGrowFastElementsOp>,
        );
        *(*this).hash = fast_hash_combine_with_acc(*(*this).hash, op_hash);
        // Use for tracing while developing:
    }

    #[inline]
    pub unsafe fn call_memory_barrier_op(this: *const Self, derived: *const MemoryBarrierOp) {
        let op_hash =
            OperationT::<MemoryBarrierOp>::hash_value_memory_barrier_op(derived as *const OperationT<MemoryBarrierOp>);
        *(*this).hash = fast_hash_combine_with_acc(*(*this).hash, op_hash);
        // Use for tracing while developing:
    }

    #[inline]
    pub unsafe fn call_new_arguments_elements_op(this: *const Self, derived: *const NewArgumentsElementsOp) {
        let op_hash = OperationT::<NewArgumentsElementsOp>::hash_value_new_arguments_elements_op(
            derived as *const OperationT<NewArgumentsElementsOp>,
        );
        *(*this).hash = fast_hash_combine_with_acc(*(*this).hash, op_hash);
        // Use for tracing while developing:
    }

    #[inline]
    pub unsafe fn call_osr_value_op(this: *const Self, derived: *const OsrValueOp) {
        let op_hash = OperationT::<OsrValueOp>::hash_value_osr_value_op(derived as *const OperationT<OsrValueOp>);
        *(*this).hash = fast_hash_combine_with_acc(*(*this).hash, op_hash);
        // Use for tracing while developing:
    }

    #[inline]
    pub unsafe fn call_parameter_op(this: *const Self, derived: *const ParameterOp) {
        let op_hash = OperationT::<ParameterOp>::hash_value_parameter_op(derived as *const OperationT<ParameterOp>);
        *(*this).hash = fast_hash_combine_with_acc(*(*this).hash, op_hash);
        // Use for tracing while developing:
    }

    #[inline]
    pub unsafe fn call_prepare_for_loop_op(this: *const Self, derived: *const PrepareForLoopOp) {
        let op_hash = OperationT::<PrepareForLoopOp>::hash_value_prepare_for_loop_op(
            derived as *const OperationT<PrepareForLoopOp>,
        );
        *(*this).hash = fast_hash_combine_with_acc(*(*this).hash, op_hash);
        // Use for tracing while developing:
    }

    #[inline]
    pub unsafe fn call_simd128_lane_memory_op(this: *const Self, derived: *const Simd128LaneMemoryOp) {
        let op_hash = OperationT::<Simd128LaneMemoryOp>::hash_value_simd128_lane_memory_op(
            derived as *const OperationT<Simd128LaneMemoryOp>,
        );
        *(*this).hash = fast_hash_combine_with_acc(*(*this).hash, op_hash);
        // Use for tracing while developing:
    }

    #[inline]
    pub unsafe fn call_simd128_load_transform_op(this: *const Self, derived: *const Simd128LoadTransformOp) {
        let op_hash = OperationT::<Simd128LoadTransformOp>::hash_value_simd128_load_transform_op(
            derived as *const OperationT<Simd128LoadTransformOp>,
        );
        *(*this).hash = fast_hash_combine_with_acc(*(*this).hash, op_hash);
        // Use for tracing while developing:
    }

    #[inline]
    pub unsafe fn call_simd256_load_transform_op(this: *const Self, derived: *const Simd256LoadTransformOp) {
        let op_hash = OperationT::<Simd256LoadTransformOp>::hash_value_simd256_load_transform_op(
            derived as *const OperationT<Simd256LoadTransformOp>,
        );
        *(*this).hash = fast_hash_combine_with_acc(*(*this).hash, op_hash);
        // Use for tracing while developing:
    }

    #[inline]
    pub unsafe fn call_stack_slot_op(this: *const Self, derived: *const StackSlotOp) {
        let op_hash = OperationT::<StackSlotOp>::hash_value_stack_slot_op(derived as *const OperationT<StackSlotOp>);
        *(*this).hash = fast_hash_combine_with_acc(*(*this).hash, op_hash);
        // Use for tracing while developing:
    }

    #[inline]
    pub unsafe fn call_tail_call_op(this: *const Self, derived: *const TailCallOp) {
        let op_hash = OperationT::<TailCallOp>::hash_value_tail_call_op(derived as *const OperationT<TailCallOp>);
        *(*this).hash = fast_hash_combine_with_acc(*(*this).hash, op_hash);
        // Use for tracing while developing:
    }

    #[inline]
    pub unsafe fn call_transition_and_store_array_element_op(
        this: *const Self,
        derived: *const TransitionAndStoreArrayElementOp,
    ) {
        let op_hash = OperationT::<TransitionAndStoreArrayElementOp>::hash_value_transition_and_store_array_element_op(
            derived as *const OperationT<TransitionAndStoreArrayElementOp>,
        );
        *(*this).hash = fast_hash_combine_with_acc(*(*this).hash, op_hash);
        // Use for tracing while developing:
    }

    #[inline]
    pub unsafe fn call_transition_elements_kind_op(this: *const Self, derived: *const TransitionElementsKindOp) {
        let op_hash = OperationT::<TransitionElementsKindOp>::hash_value_transition_elements_kind_op(
            derived as *const OperationT<TransitionElementsKindOp>,
        );
        *(*this).hash = fast_hash_combine_with_acc(*(*this).hash, op_hash);
        // Use for tracing while developing:
    }

    #[inline]
    pub unsafe fn call_transition_elements_kind_or_check_map_op(
        this: *const Self,
        derived: *const TransitionElementsKindOrCheckMapOp,
    ) {
        let op_hash =
            OperationT::<TransitionElementsKindOrCheckMapOp>::hash_value_transition_elements_kind_or_check_map_op(
                derived as *const OperationT<TransitionElementsKindOrCheckMapOp>,
            );
        *(*this).hash = fast_hash_combine_with_acc(*(*this).hash, op_hash);
        // Use for tracing while developing:
    }

    #[inline]
    pub unsafe fn call_trap_if_op(this: *const Self, derived: *const TrapIfOp) {
        let op_hash = OperationT::<TrapIfOp>::hash_value_trap_if_op(derived as *const OperationT<TrapIfOp>);
        *(*this).hash = fast_hash_combine_with_acc(*(*this).hash, op_hash);
        // Use for tracing while developing:
    }

    #[inline]
    pub unsafe fn call_wasm_allocate_struct_op(this: *const Self, derived: *const WasmAllocateStructOp) {
        let op_hash = OperationT::<WasmAllocateStructOp>::hash_value_wasm_allocate_struct_op(
            derived as *const OperationT<WasmAllocateStructOp>,
        );
        *(*this).hash = fast_hash_combine_with_acc(*(*this).hash, op_hash);
        // Use for tracing while developing:
    }

    #[inline]
    pub unsafe fn call_wasm_ref_func_op(this: *const Self, derived: *const WasmRefFuncOp) {
        let op_hash =
            OperationT::<WasmRefFuncOp>::hash_value_wasm_ref_func_op(derived as *const OperationT<WasmRefFuncOp>);
        *(*this).hash = fast_hash_combine_with_acc(*(*this).hash, op_hash);
        // Use for tracing while developing:
    }

    #[inline]
    pub unsafe fn call_wasm_trap_op(this: *const Self, derived: *const WasmTrapOp) {
        let op_hash = OperationT::<WasmTrapOp>::hash_value_wasm_trap_op(derived as *const OperationT<WasmTrapOp>);
        *(*this).hash = fast_hash_combine_with_acc(*(*this).hash, op_hash);
        // Use for tracing while developing:
    }

    #[inline]
    pub unsafe fn call_word_binop_deopt_on_overflow_op(this: *const Self, derived: *const WordBinopDeoptOnOverflowOp) {
        let op_hash = OperationT::<WordBinopDeoptOnOverflowOp>::hash_value_word_binop_deopt_on_overflow_op(
            derived as *const OperationT<WordBinopDeoptOnOverflowOp>,
        );
        *(*this).hash = fast_hash_combine_with_acc(*(*this).hash, op_hash);
        // Use for tracing while developing:
    }
}

/// Compute a hash of the given graph, in a way that should provide the same
/// result in multiple runs of mksnapshot, meaning the hash cannot depend on any
/// external pointer values or uncompressed heap constants. This hash can be used
/// to reject profiling data if the builtin's current code doesn't match the
/// version that was profiled. Hash collisions are not catastrophic; in the worst
/// case, we just defer some blocks that ideally shouldn't be deferred. The
/// result value is in the valid Smi range.
pub unsafe fn hash_graph_for_pgo_tf_graph(graph: *const TFGraph) -> i32 {
    rt::object!(local_zone = Zone::construct(Zone::allocator(TFGraph::zone(graph)), c"HashGraphForPGO".as_ptr()));
    let unassigned: u32 = u32::MAX;
    let unvisited: u8 = 0;
    let on_stack: u8 = 1;
    let visited: u8 = 2;
    // Do a depth-first post-order traversal of the graph. For every node, hash:
    //
    //   - the node's traversal number
    //   - the opcode
    //   - the number of inputs
    //   - each input node's traversal number
    //
    // What's a traversal number? We can't use node IDs because they're not stable
    // build-to-build, so we assign a new number for each node as it is visited.

    let mut state = ZoneVector::<u8>::with_size_and_def_2(TFGraph::node_count(graph), unvisited, local_zone);
    let mut traversal_numbers =
        ZoneVector::<u32>::with_size_and_def(TFGraph::node_count(graph), unassigned, local_zone);
    rt::scoped!(ZoneStack<*mut Node>, stack = ZoneStack::<*mut Node>::new(local_zone));
    let mut visited_count: u32 = 0;
    let mut hash: usize = 0;
    StackNode::push_move::<64>(&raw mut stack.base, &mut TFGraph::end(graph));
    *ZoneVector::<u8>::index(&raw mut state, Node::id(TFGraph::end(graph)) as usize) = on_stack;
    *ZoneVector::<u32>::index(&raw mut traversal_numbers, Node::id(TFGraph::end(graph)) as usize) = visited_count;
    visited_count = visited_count.wrapping_add(1);
    while !StackNode::empty_2(&raw const stack.base) {
        let n = *StackNode::top_2::<64>(&raw mut stack.base);
        let mut pop = true;
        let range = Node::inputs(n);
        let mut begin = range.begin();
        let end = range.end();
        while begin.ne(end) {
            let i = begin.deref();
            if *ZoneVector::<u8>::index(&raw mut state, Node::id(i) as usize) == unvisited {
                *ZoneVector::<u8>::index(&raw mut state, Node::id(i) as usize) = on_stack;
                *ZoneVector::<u32>::index(&raw mut traversal_numbers, Node::id(i) as usize) = visited_count;
                visited_count = visited_count.wrapping_add(1);
                StackNode::push::<64>(&raw mut stack.base, &raw const i);
                pop = false;
                break;
            }
            InputsConstIterator::inc(&raw mut begin);
        }
        if pop {
            *ZoneVector::<u8>::index(&raw mut state, Node::id(n) as usize) = visited;
            StackNode::pop::<64>(&raw mut stack.base);
            hash = hash_combine_4::<usize, *const u32, *const IrOpcodeValue, i32, u32, IrOpcodeValue>(
                hash,
                ZoneVector::<u32>::index(&raw mut traversal_numbers, Node::id(n) as usize),
                &Node::opcode(n),
                &Node::input_count(n),
            );
            let range_2 = Node::inputs(n);
            let mut begin_2 = range_2.begin();
            let end_2 = range_2.end();
            while begin_2.ne(end_2) {
                let i = begin_2.deref();
                hash = hash_combine_9::<usize, u32>(
                    hash,
                    ZoneVector::<u32>::index(&raw mut traversal_numbers, Node::id(i) as usize),
                );
                InputsConstIterator::inc(&raw mut begin_2);
            }
        }
    }
    TaggedSmi::with_ptr(int_to_smi(hash as i32)).value()
}

impl HashGraphForPgo for *const TFGraph {
    #[inline(always)]
    unsafe fn hash_graph_for_pgo(graph: Self) -> i32 { hash_graph_for_pgo_tf_graph(graph) }
}

pub unsafe fn compute_initial_graph_hash<Graph: Copy>(
    builtin: Builtin,
    profile_data: *const ProfileDataFromFile,
    graph: *const Graph,
) -> i32
where
    *const Graph: HashGraphForPgo,
{
    let mut initial_graph_hash: i32 = 0;
    if (*V8_FLAGS.p()).turbo_profiling.to_bool()
        || !(*V8_FLAGS.p()).dump_builtins_hashes_to_file.to_str().is_null()
        || !profile_data.is_null()
    {
        initial_graph_hash = <*const Graph as HashGraphForPgo>::hash_graph_for_pgo(graph);
        if !(*V8_FLAGS.p()).dump_builtins_hashes_to_file.to_str().is_null() {
            rt::object!(
                out = basic_ofstream::construct_with_s(
                    (*V8_FLAGS.p()).dump_builtins_hashes_to_file.to_str(),
                    ios_base::APP
                )
            );
            basic_ostream::shl(
                basic_ostream::shl_2(
                    basic_ostream::shl_i32(
                        basic_ostream::shl_2(
                            print_str(
                                print_str(
                                    print_str(out as *mut basic_ostream, c"Builtin: ".as_ptr()),
                                    Builtins::name(builtin),
                                ),
                                c", hash: 0x".as_ptr(),
                            ),
                            Some(hex),
                        ),
                        initial_graph_hash,
                    ),
                    Some(dec),
                ),
                Some(endl),
            );
        }
    }
    initial_graph_hash
}

pub unsafe fn validate_profile_data(
    profile_data: *const ProfileDataFromFile,
    initial_graph_hash: i32,
    debug_name: *const i8,
) -> *const ProfileDataFromFile {
    if !profile_data.is_null() && ProfileDataFromFile::hash(profile_data) != initial_graph_hash {
        if (*V8_FLAGS.p()).reorder_builtins.to_bool() {
            BuiltinsCallGraph::set_all_hash_matched(BuiltinsCallGraph::get(), false);
        }
        if (*V8_FLAGS.p()).abort_on_bad_builtin_profile_data.to_bool()
            || (*V8_FLAGS.p()).warn_about_builtin_profile_data.to_bool()
        {
            rt::local!(msg, array<i8, 256>);
            sn_print_f(<span<i8>>::from_array::<array<i8, 256>, 256>(msg), c"Rejected profile data for %s due to function change. Please use tools/builtins-pgo/generate.py to refresh it, you can also try adding `'checkout_pgo_profiles': True` to your .gclient file and run `gclient sync` to download the latest PGO profiles.".as_ptr(), rt::va!(debug_name));
            if (*V8_FLAGS.p()).abort_on_bad_builtin_profile_data.to_bool() {
                // mksnapshot might fail here because of the following reasons:
                // * builtins were changed since the builtins profile generation,
                // * current build options affect builtins code and they don't match
                //   the options used for building the profile (for example, it might
                //   be because of gn argument 'dcheck_always_on=true').
                // To fix the issue one must either update the builtins PGO profiles
                // (see tools/builtins-pgo/generate.py) or disable builtins PGO by
                // setting gn argument v8_builtins_profiling_log_file="".
                // One might also need to update the tools/builtins-pgo/generate.py if
                // the set of default release arguments has changed.
                fatal!(c"%s".as_ptr(), array::<i8, 256>::data(msg));
            } else {
                print_f(c"%s\n".as_ptr(), rt::va!(array::<i8, 256>::data(msg)));
            }
        }
        return std::ptr::null::<ProfileDataFromFile>();
    }
    profile_data
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TFDataAndPipeline {
    pub data: TFPipelineData,
    pub pipeline: PipelineImpl,
}

impl TFDataAndPipeline {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { TFPipelineData::destroy(&raw mut (*this).data); }
}

impl Destroy<(), (), (), 0, 0, 0> for TFDataAndPipeline {
    #[inline(always)]
    unsafe fn destroy(this: *mut Self) { TFDataAndPipeline::destroy(this) }
}

impl TFDataAndPipeline {
    #[inline]
    pub unsafe fn construct(this: *mut Self, job: *mut CodeAssemblerCompilationJob) {
        TFPipelineData::construct_with_info(
            &raw mut (*this).data,
            &raw mut (*job).zone_stats,
            &raw mut (*job).compilation_info,
            RawMachineAssembler::isolate(CodeAssemblerCompilationJob::raw_assembler(job)),
            Isolate::allocator(RawMachineAssembler::isolate(CodeAssemblerCompilationJob::raw_assembler(job))),
            RawMachineAssembler::graph(CodeAssemblerCompilationJob::raw_assembler(job)),
            CodeAssemblerCompilationJob::jsgraph(job),
            std::ptr::null_mut::<Schedule>(),
            RawMachineAssembler::source_positions(CodeAssemblerCompilationJob::raw_assembler(job)),
            optional_2::<NodeOriginTable, OptionalMoveBaseNodeOriginTable>::value_mut_2(&raw mut (*job).node_origins),
            (*job).jump_opt.get(),
            &raw const (*job).assembler_options,
            (*job).profile_data,
        );
        (*this).pipeline = PipelineImpl::new(&raw mut (*this).data);
        TFPipelineData::set_verify_graph(&raw mut (*this).data, FlagValues::VERIFY_CSA.to_bool());
    }
}

impl CodeAssemblerCompilationJob {
    pub unsafe fn construct(
        this: *mut Self,
        isolate: *mut Isolate,
        builtin: Builtin,
        generator: *mut function<*const __policy_storage, *mut CodeAssemblerState>,
        installer: *mut function_82,
        assembler_options: *const AssemblerOptions,
        get_call_descriptor: *mut function_3<*mut Zone, *mut CallDescriptor>,
        code_kind: CodeKind,
        name: *const i8,
        profile_data: *const ProfileDataFromFile,
        finalize_order: i32,
    ) {
        *(this as *mut *const rt::Table) =
            &raw const CODE_ASSEMBLER_COMPILATION_JOB_VTABLE.0.0.slots as *const rt::Table;
        TurbofanCompilationJob::construct(
            this as *mut TurbofanCompilationJob,
            isolate,
            &raw mut (*this).compilation_info,
            CompilationJobState::ReadyToPrepare,
        );
        *(this as *mut *const rt::Table) =
            &raw const CODE_ASSEMBLER_COMPILATION_JOB_VTABLE.0.0.slots as *const rt::Table;
        (*this).generator = function::<*const __policy_storage, *mut CodeAssemblerState>::new_copy(generator);
        (*this).installer = function_82::new_copy(installer);
        (*this).profile_data = profile_data;
        (*this).initial_graph_hash = 0;
        Zone::construct(&raw mut (*this).zone, Isolate::allocator(isolate), c"CodeAssemblerCompilationJob".as_ptr());
        ZoneStats::construct(&raw mut (*this).zone_stats, Isolate::allocator(isolate));
        CodeAssemblerState::construct_with_call_descriptor(
            &raw mut (*this).code_assembler_state,
            isolate,
            &raw mut (*this).zone,
            function_3::<*mut Zone, *mut CallDescriptor>::call(get_call_descriptor, &raw mut (*this).zone),
            code_kind,
            name,
            builtin,
        );
        (*this).assembler_options = *assembler_options;
        OptimizedCompilationInfo::construct(
            &raw mut (*this).compilation_info,
            basic_string_view::<i8, CharTraitsI8>::from_s(name),
            &raw mut (*this).zone,
            code_kind,
            builtin::NoBuiltinId,
        );
        (*this).node_origins = optional_2::<NodeOriginTable, OptionalMoveBaseNodeOriginTable>::new();
        (*this).jump_opt = UniquePtrJumpOptimizationInfo::with_p(if Self::should_optimize_jumps(isolate) {
            let p = rt::operator_new(size_of::<JumpOptimizationInfo>()) as *mut JumpOptimizationInfo;
            *p = rt::zeroed!(JumpOptimizationInfo);
            JumpOptimizationInfo::construct(p);
            p
        } else {
            std::ptr::null_mut::<JumpOptimizationInfo>()
        });
        (*this).pipeline_statistics = UniquePtrTurbofanPipelineStatistics::new();
        (*this).finalize_order = finalize_order;
        if FlagValues::TORQUE_DWARF.to_bool() {
            OptimizedCompilationInfo::set_source_positions(&raw mut (*this).compilation_info);
        }
        OptimizedCompilationInfo::set_builtin(&raw mut (*this).compilation_info, builtin);
    }

    pub unsafe fn should_optimize_jumps(isolate: *mut Isolate) -> bool {
        Isolate::serializer_enabled(isolate)
            && (*V8_FLAGS.p()).turbo_rewrite_far_jumps.to_bool()
            && !(*V8_FLAGS.p()).turbo_profiling.to_bool()
            && (*V8_FLAGS.p()).dump_builtins_hashes_to_file.to_str().is_null()
    }

    pub unsafe fn prepare_job_impl(this: *mut Self, isolate: *mut Isolate) -> CompilationJobStatus {
        {
            // Work around that the PersistentHandlesScope inside CompilationHandleScope
            // requires there to be at least one handle.
            let _handle_scope = rt::scoped(HandleScope::new(isolate));
            DirectHandle::<Object>::with_object_object(
                TaggedObject::from_tagged_impl(
                    ReadOnlyRoots::from_heap(Isolate::heap(isolate)).empty_string().base.base.base,
                ),
                isolate,
            );
            rt::object!(
                compilation_scope = CompilationHandleScope::construct(isolate, &raw mut (*this).compilation_info)
            );
            function::<*const __policy_storage, *mut CodeAssemblerState>::call_3(
                &raw const (*this).generator,
                &raw mut (*this).code_assembler_state,
            );
        }
        optional_2::<NodeOriginTable, OptionalMoveBaseNodeOriginTable>::emplace_tf_graph(
            &raw mut (*this).node_origins,
            &mut RawMachineAssembler::export_for_optimization(Self::raw_assembler(this)),
        );
        let pipeline: *mut PipelineImpl = CodeAssemblerTurboshaftCompilationJob::emplace_pipeline(
            this as *mut CodeAssemblerTurboshaftCompilationJob,
            isolate,
        );
        let data = (*pipeline).data();
        let _pipeline_scope =
            rt::scoped(PipelineJobScope::new(data, Counters::runtime_call_stats(Isolate::counters(isolate))));
        if (*V8_FLAGS.p()).turbo_stats.to_bool() || (*V8_FLAGS.p()).turbo_stats_nvp.to_bool() {
            let p = Malloced::operator_new(size_of::<TurbofanPipelineStatistics>()) as *mut TurbofanPipelineStatistics;
            TurbofanPipelineStatistics::construct(
                p,
                &raw mut (*this).compilation_info,
                Isolate::get_turbo_statistics(isolate),
                &raw mut (*this).zone_stats,
            );
            UniquePtrTurbofanPipelineStatistics::reset_ptr_6::<Malloced>(&raw mut (*this).pipeline_statistics, p);
        }
        let debug_name = (*this).code_assembler_state.name;
        if OptimizedCompilationInfo::trace_turbo_json(&raw const (*this).compilation_info)
            || OptimizedCompilationInfo::trace_turbo_graph(&raw const (*this).compilation_info)
        {
            rt::object!(tracing_scope = StreamScope::construct(TFPipelineData::get_code_tracer(data)));
            basic_ostream::shl(
                print_str(
                    print_str(
                        print_str(
                            print_str(
                                StreamScope::stream(tracing_scope),
                                c"---------------------------------------------------\n".as_ptr(),
                            ),
                            c"Begin compiling ".as_ptr(),
                        ),
                        debug_name,
                    ),
                    c" using TurboFan".as_ptr(),
                ),
                Some(endl),
            );
            if OptimizedCompilationInfo::trace_turbo_json(&raw const (*this).compilation_info) {
                rt::object!(json_of = TurboJsonFile::construct(&raw mut (*this).compilation_info, ios_base::TRUNC));
                print_str(json_of as *mut basic_ostream, c"{\"function\" : ".as_ptr());
                json_print_function_source(
                    json_of as *mut basic_ostream,
                    -1,
                    OptimizedCompilationInfo::get_debug_name(&raw const (*this).compilation_info),
                    DirectHandle::<Script>::new(),
                    isolate,
                    DirectHandle::<SharedFunctionInfo>::new(),
                    false,
                );
                print_str(json_of as *mut basic_ostream, c",\n\"phases\":[".as_ptr());
            }
            if !PipelineImpl::run_i8(pipeline, rt::literal(b"V8.TFMachineCode\0")) {
                return CompilationJobStatus::FAILED;
            }
        }
        // Validate pgo profile.
        (*this).initial_graph_hash = compute_initial_graph_hash::<TFGraph>(
            OptimizedCompilationInfo::builtin(&raw const (*this).compilation_info),
            (*this).profile_data,
            TFPipelineData::graph(data),
        );
        (*this).profile_data =
            validate_profile_data((*this).profile_data, (*this).initial_graph_hash, (*this).code_assembler_state.name);
        TFPipelineData::set_profile_data(data, (*this).profile_data);
        CompilationJobStatus::SUCCEEDED
    }

    /// execute_job_impl is implemented in subclasses, as pipelines differ between
    /// using Turbofan and Turboshaft.
    pub unsafe fn finalize_job_impl(this: *mut Self, isolate: *mut Isolate) -> CompilationJobStatus {
        rt::scoped!(HandleScope, scope = HandleScope::new(isolate));
        let code: Handle<Code> = CodeAssemblerTurboshaftCompilationJob::finalize_code(
            this as *mut CodeAssemblerTurboshaftCompilationJob,
            isolate,
        );
        (*this).code_assembler_state.code_generated = true;
        function_82::call_4(
            &raw const (*this).installer,
            OptimizedCompilationInfo::builtin(&raw const (*this).compilation_info),
            HandleScope::close_and_escape::<Code>(&raw mut scope, code),
        );
        CompilationJobStatus::SUCCEEDED
    }
}

pub static BUILTIN_COMPILATION_ZONE_NAME: rt::Const<[i8; 25]> = rt::Const::new(rt::chars(b"builtin-compilation-zone"));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TurboshaftAssemblerBuiltinCompilationJob {
    pub base: TurbofanCompilationJob,
    pub generator: function_115,
    pub installer: function_82,
    pub call_descriptor_builder: function_3<*mut Zone, *mut CallDescriptor>,
    pub bytecode_handler_data: BytecodeHandlerData,
    pub name: *const i8,
    pub zone_stats: ZoneStats,
    pub zone: ZoneWithName,
    pub compilation_info: OptimizedCompilationInfo,
    pub data: PipelineData,
    pub assembler_options: AssemblerOptions,
    pub profile_data: *const ProfileDataFromFile,
    pub initial_graph_hash: i32,
    /// Conditionally allocated, depending on flags.
    pub jump_opt: UniquePtrJumpOptimizationInfo,
    pub pipeline_statistics: UniquePtrTurbofanPipelineStatistics,
    /// Used to deterministically order finalization.
    pub finalize_order: i32,
}

impl TurboshaftAssemblerBuiltinCompilationJob {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        UniquePtrTurbofanPipelineStatistics::destroy_8::<Malloced>(&raw mut (*this).pipeline_statistics);
        UniquePtrJumpOptimizationInfo::destroy_2::<()>(&raw mut (*this).jump_opt);
        PipelineData::destroy(&raw mut (*this).data);
        OptimizedCompilationInfo::destroy(&raw mut (*this).compilation_info);
        ZoneWithName::destroy(&raw mut (*this).zone);
        ZoneStats::destroy(&raw mut (*this).zone_stats);
        function_3::<*mut Zone, *mut CallDescriptor>::destroy(&raw mut (*this).call_descriptor_builder);
        function_82::destroy(&raw mut (*this).installer);
        function_115::destroy(&raw mut (*this).generator);
        TurbofanCompilationJob::destroy(this as *mut TurbofanCompilationJob);
    }

    #[inline]
    pub unsafe fn finalize_order(this: *const Self) -> i32 { (*this).finalize_order }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TurboshaftAssemblerBuiltinCompilationJobVtable {
    pub destroy: unsafe fn(*mut TurboshaftAssemblerBuiltinCompilationJob),
    pub delete: unsafe fn(*mut TurboshaftAssemblerBuiltinCompilationJob),
    pub prepare_job_impl: unsafe fn(*mut TurboshaftAssemblerBuiltinCompilationJob, *mut Isolate) -> u32,
    pub execute_job_impl:
        unsafe fn(*mut TurboshaftAssemblerBuiltinCompilationJob, *mut RuntimeCallStats, *mut LocalIsolate) -> u32,
    pub finalize_job_impl: unsafe fn(*mut TurboshaftAssemblerBuiltinCompilationJob, *mut Isolate) -> u32,
    pub finalize_order: unsafe fn(*const TurboshaftAssemblerBuiltinCompilationJob) -> i32,
}

pub static TURBOSHAFT_ASSEMBLER_BUILTIN_COMPILATION_JOB_VTABLE: rt::Const<(
    rt::VTable<TurboshaftAssemblerBuiltinCompilationJobVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TurboshaftAssemblerBuiltinCompilationJobVtable {
        destroy: TurboshaftAssemblerBuiltinCompilationJob::destroy,
        delete: |p0| unsafe {
            TurboshaftAssemblerBuiltinCompilationJob::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        prepare_job_impl: |p0, p1| unsafe { TurboshaftAssemblerBuiltinCompilationJob::prepare_job_impl(p0, p1) as u32 },
        execute_job_impl: |p0, p1, p2| unsafe {
            TurboshaftAssemblerBuiltinCompilationJob::execute_job_impl(p0, p1, p2) as u32
        },
        finalize_job_impl: |p0, p1| unsafe {
            TurboshaftAssemblerBuiltinCompilationJob::finalize_job_impl(p0, p1) as u32
        },
        finalize_order: TurboshaftAssemblerBuiltinCompilationJob::finalize_order,
    },
},));

impl TurboshaftAssemblerBuiltinCompilationJob {
    pub unsafe fn construct(
        this: *mut Self,
        isolate: *mut Isolate,
        builtin: Builtin,
        generator: *mut function_115,
        installer: *mut function_82,
        assembler_options: *const AssemblerOptions,
        call_descriptor_builder: *mut function_3<*mut Zone, *mut CallDescriptor>,
        code_kind: CodeKind,
        name: *const i8,
        bytecode_handler_data: BytecodeHandlerData,
        profile_data: *const ProfileDataFromFile,
        finalize_order: i32,
    ) {
        *(this as *mut *const rt::Table) =
            &raw const TURBOSHAFT_ASSEMBLER_BUILTIN_COMPILATION_JOB_VTABLE.0.0.slots as *const rt::Table;
        TurbofanCompilationJob::construct(
            this as *mut TurbofanCompilationJob,
            isolate,
            &raw mut (*this).compilation_info,
            CompilationJobState::ReadyToPrepare,
        );
        *(this as *mut *const rt::Table) =
            &raw const TURBOSHAFT_ASSEMBLER_BUILTIN_COMPILATION_JOB_VTABLE.0.0.slots as *const rt::Table;
        (*this).generator = function_115::new_copy(generator);
        (*this).installer = function_82::new_copy(installer);
        (*this).call_descriptor_builder =
            function_3::<*mut Zone, *mut CallDescriptor>::new_copy(call_descriptor_builder);
        (*this).bytecode_handler_data = bytecode_handler_data;
        (*this).name = name;
        ZoneStats::construct(&raw mut (*this).zone_stats, Isolate::allocator(isolate));
        (*this).zone =
            ZoneWithName::new(&raw mut (*this).zone_stats, BUILTIN_COMPILATION_ZONE_NAME.p() as *const i8, false);
        OptimizedCompilationInfo::construct(
            &raw mut (*this).compilation_info,
            basic_string_view::<i8, CharTraitsI8>::from_s(name),
            ZoneWithName::to_zone_ptr(&raw mut (*this).zone),
            code_kind,
            builtin::NoBuiltinId,
        );
        PipelineData::construct(
            &raw mut (*this).data,
            &raw mut (*this).zone_stats,
            TurboshaftPipelineKind::TSABuiltin,
            isolate,
            &raw mut (*this).compilation_info,
            assembler_options,
            NO_SOURCE_POSITION,
        );
        (*this).assembler_options = AssemblerOptions::new();
        (*this).profile_data = std::ptr::null::<ProfileDataFromFile>();
        (*this).initial_graph_hash = 0;
        (*this).jump_opt = UniquePtrJumpOptimizationInfo::with_p(if Self::should_optimize_jumps(this, isolate) {
            let p = rt::operator_new(size_of::<JumpOptimizationInfo>()) as *mut JumpOptimizationInfo;
            *p = rt::zeroed!(JumpOptimizationInfo);
            JumpOptimizationInfo::construct(p);
            p
        } else {
            std::ptr::null_mut::<JumpOptimizationInfo>()
        });
        (*this).pipeline_statistics = UniquePtrTurbofanPipelineStatistics::new();
        (*this).finalize_order = finalize_order;
        OptimizedCompilationInfo::set_builtin(&raw mut (*this).compilation_info, builtin);
    }

    pub unsafe fn prepare_job_impl(this: *mut Self, isolate: *mut Isolate) -> CompilationJobStatus {
        let call_descriptor = function_3::<*mut Zone, *mut CallDescriptor>::call(
            &raw const (*this).call_descriptor_builder,
            ZoneWithName::to_zone_ptr(&raw mut (*this).zone),
        );
        let linkage = Linkage::new(call_descriptor);
        {
            // Work around that the PersistentHandlesScope inside CompilationHandleScope
            // requires there to be at least one handle.
            let _handle_scope = rt::scoped(HandleScope::new(isolate));
            DirectHandle::<Object>::with_object_object(
                TaggedObject::from_tagged_impl(
                    ReadOnlyRoots::from_heap(Isolate::heap(isolate)).empty_string().base.base.base,
                ),
                isolate,
            );
            rt::object!(
                compilation_scope = CompilationHandleScope::construct(isolate, &raw mut (*this).compilation_info)
            );
            PipelineData::initialize_builtin_component(
                &raw mut (*this).data,
                call_descriptor,
                optional::<BytecodeHandlerData>::from_v((*this).bytecode_handler_data),
            );
            PipelineData::initialize_graph_component(
                &raw mut (*this).data,
                std::ptr::null_mut::<SourcePositionTable>(),
                GraphOrigin::PureTurboshaft,
            );
            rt::scoped!(
                ZoneWithName,
                temp_zone = ZoneWithName::new(&raw mut (*this).zone_stats, TEMP_ZONE_NAME.p() as *const i8, false)
            );
            function_115::call(
                &raw const (*this).generator,
                &raw mut (*this).data,
                isolate,
                PipelineData::graph(&raw const (*this).data),
                ZoneWithName::to_zone_ptr(&raw mut temp_zone),
            );
        }
        let _pipeline_scope = rt::scoped(PipelineJobScope::with_turboshaft_data(
            &raw mut (*this).data,
            Counters::runtime_call_stats(Isolate::counters(isolate)),
        ));
        if (*V8_FLAGS.p()).turbo_stats.to_bool() || (*V8_FLAGS.p()).turbo_stats_nvp.to_bool() {
            let p = Malloced::operator_new(size_of::<TurbofanPipelineStatistics>()) as *mut TurbofanPipelineStatistics;
            TurbofanPipelineStatistics::construct(
                p,
                &raw mut (*this).compilation_info,
                Isolate::get_turbo_statistics(isolate),
                &raw mut (*this).zone_stats,
            );
            UniquePtrTurbofanPipelineStatistics::reset_ptr_6::<Malloced>(&raw mut (*this).pipeline_statistics, p);
        }
        rt::scoped!(
            BuiltinPipeline,
            turboshaft_pipeline = BuiltinPipeline::new(&raw mut (*this).data, &raw const linkage)
        );
        if OptimizedCompilationInfo::trace_turbo_graph(&raw const (*this).compilation_info)
            || OptimizedCompilationInfo::trace_turbo_json(&raw const (*this).compilation_info)
        {
            rt::object!(tracing_scope = StreamScope::construct(PipelineData::get_code_tracer(&raw const (*this).data)));
            basic_ostream::shl(
                print_str(
                    print_str(
                        print_str(
                            print_str(
                                StreamScope::stream(tracing_scope),
                                c"---------------------------------------------------\n".as_ptr(),
                            ),
                            c"Begin compiling method ".as_ptr(),
                        ),
                        (*this).name,
                    ),
                    c" using TurboFan".as_ptr(),
                ),
                Some(endl),
            );
            if OptimizedCompilationInfo::trace_turbo_json(&raw const (*this).compilation_info) {
                rt::object!(json_of = TurboJsonFile::construct(&raw mut (*this).compilation_info, ios_base::TRUNC));
                print_str(json_of as *mut basic_ostream, c"{\"function\" : ".as_ptr());
                json_print_function_source(
                    json_of as *mut basic_ostream,
                    -1,
                    OptimizedCompilationInfo::get_debug_name(&raw const (*this).compilation_info),
                    DirectHandle::<Script>::new(),
                    isolate,
                    DirectHandle::<SharedFunctionInfo>::new(),
                    false,
                );
                print_str(json_of as *mut basic_ostream, c",\n\"phases\":[".as_ptr());
            }
            rt::object!(
                basic_string<i8>,
                name_buffer = <basic_string<i8>>::construct_with_s(c"TSA: ".as_ptr(), rt::zeroed!(allocator<i8>))
            );
            <basic_string<i8>>::add_assign_2(name_buffer, (*this).name);
            pipelines::Pipeline::print_graph(&raw mut turboshaft_pipeline.base, <basic_string<i8>>::c_str(name_buffer));
        }
        // Validate pgo profile.
        (*this).initial_graph_hash = compute_initial_graph_hash::<Graph>(
            OptimizedCompilationInfo::builtin(&raw const (*this).compilation_info),
            (*this).profile_data,
            PipelineData::graph(&raw const (*this).data),
        );
        (*this).profile_data = validate_profile_data((*this).profile_data, (*this).initial_graph_hash, (*this).name);
        CompilationJobStatus::SUCCEEDED
    }

    pub unsafe fn execute_job_impl(
        this: *mut Self,
        stats: *mut RuntimeCallStats,
        local_isolate: *mut LocalIsolate,
    ) -> CompilationJobStatus {
        // TODO(nicohartmann): Get rid of const_cast<> once CallDescriptors apply
        // proper const-correctness.
        let call_descriptor = PipelineData::builtin_call_descriptor(&raw const (*this).data);
        let mut linkage = Linkage::new(call_descriptor as *mut CallDescriptor);
        rt::scoped!(BuiltinPipeline, pipeline = BuiltinPipeline::new(&raw mut (*this).data, &raw const linkage));
        BuiltinPipeline::optimize_builtin(&raw mut pipeline);
        check!(
            pipelines::Pipeline::generate_code_linkage(
                &raw mut pipeline.base,
                &raw mut linkage,
                <shared_ptr<OsrHelper>>::from_mutrtcvoid(std::ptr::null_mut::<rt::c_void>()),
                (*this).jump_opt.get(),
                (*this).profile_data,
                (*this).initial_graph_hash
            ),
            c"pipeline.GenerateCode(&linkage, nullptr, jump_opt_.get(), profile_data_, initial_graph_hash_)"
        );
        CompilationJobStatus::SUCCEEDED
    }

    pub unsafe fn finalize_job_impl(this: *mut Self, isolate: *mut Isolate) -> CompilationJobStatus {
        rt::scoped!(HandleScope, scope = HandleScope::new(isolate));
        let code = Self::finalize_code(this, isolate);
        function_82::call_4(
            &raw const (*this).installer,
            OptimizedCompilationInfo::builtin(&raw const (*this).compilation_info),
            HandleScope::close_and_escape::<Code>(&raw mut scope, code),
        );
        CompilationJobStatus::SUCCEEDED
    }

    pub unsafe fn should_optimize_jumps(this: *mut Self, isolate: *mut Isolate) -> bool {
        Isolate::serializer_enabled(isolate)
            && (*V8_FLAGS.p()).turbo_rewrite_far_jumps.to_bool()
            && !(*V8_FLAGS.p()).turbo_profiling.to_bool()
            && (*V8_FLAGS.p()).dump_builtins_hashes_to_file.to_str().is_null()
    }

    pub unsafe fn finalize_code(this: *mut Self, isolate: *mut Isolate) -> Handle<Code> {
        let _scope = rt::scoped(PipelineJobScope::with_turboshaft_data(
            &raw mut (*this).data,
            Counters::runtime_call_stats(Isolate::counters(isolate)),
        ));
        rt::scoped!(
            pipelines::Pipeline,
            turboshaft_pipeline = pipelines::Pipeline::new_no_linkage(&raw mut (*this).data, NO_LINKAGE)
        );
        rt::object!(
            tracing_scope = ContextualVariableScope::<Tracing, Tracing>::construct_from_optimized_compilation_info(
                &raw mut (*this).compilation_info
            )
        );
        pipelines::Pipeline::finalize_code(&raw mut turboshaft_pipeline, true).to_handle_checked()
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeAssemblerTurboshaftCompilationJob {
    pub base: CodeAssemblerCompilationJob,
    /// Initialized after CSA generates the graph in prepare_job_impl.
    pub pipeline: optional_2<TFDataAndPipeline, OptionalMoveBaseTFDataAndPipeline>,
    pub turboshaft_data: optional_2<PipelineData, OptionalMoveBasePipelineData>,
}

impl CodeAssemblerTurboshaftCompilationJob {
    #[inline]
    pub unsafe fn construct(
        this: *mut Self,
        p1: *mut Isolate,
        p2: Builtin,
        p3: *mut function<*const __policy_storage, *mut CodeAssemblerState>,
        p4: *mut function_82,
        p5: *const AssemblerOptions,
        p6: *mut function_3<*mut Zone, *mut CallDescriptor>,
        p7: CodeKind,
        p8: *const i8,
        p9: *const ProfileDataFromFile,
        p10: i32,
    ) {
        CodeAssemblerCompilationJob::construct(
            this as *mut CodeAssemblerCompilationJob,
            p1,
            p2,
            p3,
            p4,
            p5,
            p6,
            p7,
            p8,
            p9,
            p10,
        );
        *(this as *mut *const rt::Table) =
            &raw const CODE_ASSEMBLER_TURBOSHAFT_COMPILATION_JOB_VTABLE.0.0.slots as *const rt::Table;
        optional_2::<TFDataAndPipeline, OptionalMoveBaseTFDataAndPipeline>::construct(&raw mut (*this).pipeline);
        optional_2::<PipelineData, OptionalMoveBasePipelineData>::construct(&raw mut (*this).turboshaft_data);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeAssemblerTurboshaftCompilationJobVtable {
    pub destroy: unsafe fn(*mut CodeAssemblerTurboshaftCompilationJob),
    pub delete: unsafe fn(*mut CodeAssemblerTurboshaftCompilationJob),
    pub prepare_job_impl: unsafe fn(*mut CodeAssemblerTurboshaftCompilationJob, *mut Isolate) -> u32,
    pub execute_job_impl:
        unsafe fn(*mut CodeAssemblerTurboshaftCompilationJob, *mut RuntimeCallStats, *mut LocalIsolate) -> u32,
    pub finalize_job_impl: unsafe fn(*mut CodeAssemblerTurboshaftCompilationJob, *mut Isolate) -> u32,
    pub finalize_order: unsafe fn(*const CodeAssemblerTurboshaftCompilationJob) -> i32,
    pub emplace_pipeline: unsafe fn(*mut CodeAssemblerTurboshaftCompilationJob, *mut Isolate) -> *mut PipelineImpl,
    pub finalize_code: unsafe fn(*mut CodeAssemblerTurboshaftCompilationJob, *mut Isolate) -> Handle<Code>,
}

pub static CODE_ASSEMBLER_TURBOSHAFT_COMPILATION_JOB_VTABLE: rt::Const<(
    rt::VTable<CodeAssemblerTurboshaftCompilationJobVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CodeAssemblerTurboshaftCompilationJobVtable {
        destroy: CodeAssemblerTurboshaftCompilationJob::destroy,
        delete: |p0| unsafe {
            CodeAssemblerTurboshaftCompilationJob::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        prepare_job_impl: |p0, p1| unsafe {
            CodeAssemblerCompilationJob::prepare_job_impl(p0 as *mut CodeAssemblerCompilationJob, p1) as u32
        },
        execute_job_impl: |p0, p1, p2| unsafe {
            CodeAssemblerTurboshaftCompilationJob::execute_job_impl(p0, p1, p2) as u32
        },
        finalize_job_impl: |p0, p1| unsafe {
            CodeAssemblerCompilationJob::finalize_job_impl(p0 as *mut CodeAssemblerCompilationJob, p1) as u32
        },
        finalize_order: |p0| unsafe {
            CodeAssemblerCompilationJob::finalize_order(p0 as *const CodeAssemblerCompilationJob)
        },
        emplace_pipeline: CodeAssemblerTurboshaftCompilationJob::emplace_pipeline,
        finalize_code: CodeAssemblerTurboshaftCompilationJob::finalize_code,
    },
},));

impl CodeAssemblerTurboshaftCompilationJob {
    pub unsafe fn destroy(this: *mut Self) {
        optional_2::<PipelineData, OptionalMoveBasePipelineData>::destroy(&raw mut (*this).turboshaft_data);
        optional_2::<TFDataAndPipeline, OptionalMoveBaseTFDataAndPipeline>::destroy(&raw mut (*this).pipeline);
        CodeAssemblerCompilationJob::destroy(this as *mut CodeAssemblerCompilationJob);
    }

    pub unsafe fn emplace_pipeline(this: *mut Self, mut isolate: *mut Isolate) -> *mut PipelineImpl {
        optional_2::<TFDataAndPipeline, OptionalMoveBaseTFDataAndPipeline>::emplace_code_assembler_turboshaft_compilation_job(&raw mut (*this).pipeline, &mut { this });
        optional_2::<PipelineData, OptionalMoveBasePipelineData>::emplace_zone_stats_ptr(
            &raw mut (*this).turboshaft_data,
            &mut TFPipelineData::zone_stats(
                &raw const (*optional_2::<TFDataAndPipeline, OptionalMoveBaseTFDataAndPipeline>::arrow_mut(
                    &raw mut (*this).pipeline,
                ))
                .data,
            ),
            &mut TurboshaftPipelineKind::CSA,
            &raw mut isolate,
            &mut TFPipelineData::info(
                &raw const (*optional_2::<TFDataAndPipeline, OptionalMoveBaseTFDataAndPipeline>::arrow_mut(
                    &raw mut (*this).pipeline,
                ))
                .data,
            ),
            &raw mut (*this).base.assembler_options,
            &mut TFPipelineData::start_source_position(
                &raw const (*optional_2::<TFDataAndPipeline, OptionalMoveBaseTFDataAndPipeline>::arrow_mut(
                    &raw mut (*this).pipeline,
                ))
                .data,
            ),
        );
        &raw mut (*optional_2::<TFDataAndPipeline, OptionalMoveBaseTFDataAndPipeline>::arrow_mut(
            &raw mut (*this).pipeline,
        ))
        .pipeline
    }

    pub unsafe fn execute_job_impl(
        this: *mut Self,
        stats: *mut RuntimeCallStats,
        local_isolate: *mut LocalIsolate,
    ) -> CompilationJobStatus {
        if !PipelineImpl::compute_scheduled_graph(
            &raw mut (*optional_2::<TFDataAndPipeline, OptionalMoveBaseTFDataAndPipeline>::arrow_mut(
                &raw mut (*this).pipeline,
            ))
            .pipeline,
        ) {
            return CompilationJobStatus::FAILED;
        }
        let call_descriptor = RawMachineAssembler::call_descriptor(CodeAssemblerCompilationJob::raw_assembler(
            this as *mut CodeAssemblerCompilationJob,
        ));
        let mut linkage = Linkage::new(call_descriptor);
        rt::scoped!(
            BuiltinPipeline,
            turboshaft_pipeline = BuiltinPipeline::new(
                optional_2::<PipelineData, OptionalMoveBasePipelineData>::value_mut_2(&raw mut (*this).turboshaft_data),
                &raw const linkage
            )
        );
        check!(
            pipelines::Pipeline::create_graph_from_turbofan(
                &raw mut turboshaft_pipeline.base,
                &raw mut (*optional_2::<TFDataAndPipeline, OptionalMoveBaseTFDataAndPipeline>::arrow_mut(
                    &raw mut (*this).pipeline
                ))
                .data,
                &raw mut linkage
            ),
            c"turboshaft_pipeline.CreateGraphFromTurbofan(&pipeline_->data, &linkage)"
        );
        BuiltinPipeline::optimize_builtin(&raw mut turboshaft_pipeline);
        rt::check!(
            eq_x::<OsrHelper>(
                rt::scoped(TFPipelineData::osr_helper_ptr(
                    &raw const (*optional_2::<TFDataAndPipeline, OptionalMoveBaseTFDataAndPipeline>::arrow_mut(
                        &raw mut (*this).pipeline
                    ))
                    .data
                ))
                .0,
                std::ptr::null_mut::<rt::c_void>()
            ),
            v8_fatal,
            c"(pipeline_->data.osr_helper_ptr()) == nullptr"
        );
        check!(pipelines::Pipeline::generate_code_linkage(&raw mut turboshaft_pipeline.base, &raw mut linkage, TFPipelineData::osr_helper_ptr(&raw const (*optional_2::<TFDataAndPipeline, OptionalMoveBaseTFDataAndPipeline>::arrow_mut(&raw mut (*this).pipeline)).data), (*this).base.jump_opt.get(), (*this).base.profile_data, (*this).base.initial_graph_hash), c"turboshaft_pipeline.GenerateCode( &linkage, pipeline_->data.osr_helper_ptr(), jump_opt_.get(), profile_data_, initial_graph_hash_)");
        CompilationJobStatus::SUCCEEDED
    }

    pub unsafe fn finalize_code(this: *mut Self, isolate: *mut Isolate) -> Handle<Code> {
        let _scope = rt::scoped(PipelineJobScope::new(
            &raw mut (*optional_2::<TFDataAndPipeline, OptionalMoveBaseTFDataAndPipeline>::arrow_mut(
                &raw mut (*this).pipeline,
            ))
            .data,
            Counters::runtime_call_stats(Isolate::counters(isolate)),
        ));
        rt::scoped!(
            pipelines::Pipeline,
            turboshaft_pipeline = pipelines::Pipeline::new_no_linkage(
                optional_2::<PipelineData, OptionalMoveBasePipelineData>::value_mut_2(&raw mut (*this).turboshaft_data),
                NO_LINKAGE
            )
        );
        rt::object!(
            tracing_scope = ContextualVariableScope::<Tracing, Tracing>::construct_from_optimized_compilation_info(
                TFPipelineData::info(
                    &raw const (*optional_2::<TFDataAndPipeline, OptionalMoveBaseTFDataAndPipeline>::arrow_mut(
                        &raw mut (*this).pipeline
                    ))
                    .data
                )
            )
        );
        pipelines::Pipeline::finalize_code(&raw mut turboshaft_pipeline, true).to_handle_checked()
    }
}

impl Pipeline {
    pub unsafe fn new_cs_linkage_code_stub_builtin_compilation_job(
        isolate: *mut Isolate,
        builtin: Builtin,
        generator: *mut function<*const __policy_storage, *mut CodeAssemblerState>,
        installer: *mut function_82,
        assembler_options: *const AssemblerOptions,
        interface_descriptor: CallDescriptors_Key,
        mut name: *const i8,
        mut profile_data: *const ProfileDataFromFile,
        mut finalize_order: i32,
    ) -> UniquePtrTurbofanCompilationJob {
        let mut get_call_descriptor = NewCSLinkageCodeStubBuiltinCompilationJobClosure { interface_descriptor };
        UniquePtrTurbofanCompilationJob::from_unique_ptr::<
            UniquePtrCodeAssemblerTurboshaftCompilationJob,
            CodeAssemblerTurboshaftCompilationJob,
        >(
            &mut rt::scoped(
                make_unique_with_args_assembler_options::<NewCSLinkageCodeStubBuiltinCompilationJobClosure>(
                    isolate,
                    builtin,
                    generator,
                    installer,
                    assembler_options,
                    &raw mut get_call_descriptor,
                    &mut CodeKind::BUILTIN,
                    &raw mut name,
                    &raw mut profile_data,
                    &raw mut finalize_order,
                ),
            )
            .0,
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NewCSLinkageCodeStubBuiltinCompilationJobClosure {
    pub interface_descriptor: CallDescriptors_Key,
}

impl NewCSLinkageCodeStubBuiltinCompilationJobClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, zone: *mut Zone) -> *mut CallDescriptor {
        let descriptor = CallInterfaceDescriptor::new((*this).interface_descriptor);
        // Ensure descriptor is already initialized.
        Linkage::get_stub_call_descriptor(
            zone,
            &raw const descriptor,
            descriptor.get_stack_parameter_count(),
            <Flags<CallDescriptorFlag, u32>>::from_flag_call_descriptor_flag(CallDescriptorFlag::NoFlags),
            <Flags<OperatorProperty, u8>>::from_flag_operator_property(OperatorProperty::NoProperties),
            StubCallMode::CallCodeObject,
        )
    }
}

impl Call<*mut Zone, *mut CallDescriptor, 0, (), 0> for NewCSLinkageCodeStubBuiltinCompilationJobClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self, zone: *mut Zone) -> *mut CallDescriptor {
        NewCSLinkageCodeStubBuiltinCompilationJobClosure::call(this, zone)
    }
}

impl Pipeline {
    pub unsafe fn new_js_linkage_code_stub_builtin_compilation_job(
        isolate: *mut Isolate,
        builtin: Builtin,
        generator: *mut function<*const __policy_storage, *mut CodeAssemblerState>,
        installer: *mut function_82,
        assembler_options: *const AssemblerOptions,
        argc: i32,
        mut name: *const i8,
        mut profile_data: *const ProfileDataFromFile,
        mut finalize_order: i32,
    ) -> UniquePtrTurbofanCompilationJob {
        let mut get_call_descriptor = NewJSLinkageCodeStubBuiltinCompilationJobClosure { argc };
        UniquePtrTurbofanCompilationJob::from_unique_ptr::<
            UniquePtrCodeAssemblerTurboshaftCompilationJob,
            CodeAssemblerTurboshaftCompilationJob,
        >(
            &mut rt::scoped(
                make_unique_with_args_assembler_options::<NewJSLinkageCodeStubBuiltinCompilationJobClosure>(
                    isolate,
                    builtin,
                    generator,
                    installer,
                    assembler_options,
                    &raw mut get_call_descriptor,
                    &mut CodeKind::BUILTIN,
                    &raw mut name,
                    &raw mut profile_data,
                    &raw mut finalize_order,
                ),
            )
            .0,
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NewJSLinkageCodeStubBuiltinCompilationJobClosure {
    pub argc: i32,
}

impl NewJSLinkageCodeStubBuiltinCompilationJobClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, zone: *mut Zone) -> *mut CallDescriptor {
        Linkage::get_js_call_descriptor(
            zone,
            false,
            (*this).argc,
            <Flags<CallDescriptorFlag, u32>>::from_flag_call_descriptor_flag(CallDescriptorFlag::NoFlags),
            <Flags<OperatorProperty, u8>>::from_flag_operator_property(OperatorProperty::NoProperties),
        )
    }
}

impl Call<*mut Zone, *mut CallDescriptor, 0, (), 0> for NewJSLinkageCodeStubBuiltinCompilationJobClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self, zone: *mut Zone) -> *mut CallDescriptor {
        NewJSLinkageCodeStubBuiltinCompilationJobClosure::call(this, zone)
    }
}

impl Pipeline {
    pub unsafe fn new_bytecode_handler_compilation_job(
        isolate: *mut Isolate,
        builtin: Builtin,
        generator: *mut function<*const __policy_storage, *mut CodeAssemblerState>,
        installer: *mut function_82,
        assembler_options: *const AssemblerOptions,
        mut name: *const i8,
        mut profile_data: *const ProfileDataFromFile,
        mut finalize_order: i32,
    ) -> UniquePtrTurbofanCompilationJob {
        let mut get_call_descriptor = NewBytecodeHandlerCompilationJobClosure { _empty: 0 };
        UniquePtrTurbofanCompilationJob::from_unique_ptr::<
            UniquePtrCodeAssemblerTurboshaftCompilationJob,
            CodeAssemblerTurboshaftCompilationJob,
        >(
            &mut rt::scoped(make_unique_with_args_assembler_options::<NewBytecodeHandlerCompilationJobClosure>(
                isolate,
                builtin,
                generator,
                installer,
                assembler_options,
                &raw mut get_call_descriptor,
                &mut CodeKind::BYTECODE_HANDLER,
                &raw mut name,
                &raw mut profile_data,
                &raw mut finalize_order,
            ))
            .0,
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NewBytecodeHandlerCompilationJobClosure {
    pub _empty: u8,
}

impl NewBytecodeHandlerCompilationJobClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, zone: *mut Zone) -> *mut CallDescriptor {
        let descriptor = InterpreterDispatchDescriptor::new();
        Linkage::get_stub_call_descriptor(
            zone,
            &raw const descriptor.base.base,
            StaticCallInterfaceDescriptor::<InterpreterDispatchDescriptor>::get_stack_parameter_count::<
                4,
                FirstInvalidRegisterHelper<4, 1>,
                FirstInvalidRegisterHelper<4, 2>,
                2,
                FirstInvalidRegisterHelper<4, 3>,
                3,
                FirstInvalidRegisterHelper_2<4>,
                4,
                (),
                0,
                (),
                0,
                InterpreterDispatchDescriptor,
                { MAX_REGISTER_PARAMS },
            >(),
            <Flags<CallDescriptorFlag, u32>>::from_flag_call_descriptor_flag(CallDescriptorFlag::NoFlags),
            <Flags<OperatorProperty, u8>>::from_flag_operator_property(OperatorProperty::NoProperties),
            StubCallMode::CallCodeObject,
        )
    }
}

impl Call<*mut Zone, *mut CallDescriptor, 0, (), 0> for NewBytecodeHandlerCompilationJobClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self, zone: *mut Zone) -> *mut CallDescriptor {
        NewBytecodeHandlerCompilationJobClosure::call(this, zone)
    }
}

impl Pipeline {
    pub unsafe fn new_bytecode_handler_compilation_job_tsa(
        isolate: *mut Isolate,
        builtin: Builtin,
        generator: *mut function_115,
        installer: *mut function_82,
        assembler_options: *const AssemblerOptions,
        mut name: *const i8,
        mut bytecode_handler_data: BytecodeHandlerData,
        mut profile_data: *const ProfileDataFromFile,
        mut finalize_order: i32,
    ) -> UniquePtrTurbofanCompilationJob {
        let mut get_call_descriptor = NewBytecodeHandlerCompilationJobTSAClosure { _empty: 0 };
        UniquePtrTurbofanCompilationJob::from_unique_ptr::<
            UniquePtrTurboshaftAssemblerBuiltinCompilationJob,
            TurboshaftAssemblerBuiltinCompilationJob,
        >(
            &mut rt::scoped(make_unique_turboshaft_assembler_builtin_compilation_job(
                isolate,
                builtin,
                generator,
                installer,
                assembler_options,
                &raw mut get_call_descriptor,
                &mut CodeKind::BYTECODE_HANDLER,
                &raw mut name,
                &raw mut bytecode_handler_data,
                &raw mut profile_data,
                &raw mut finalize_order,
            ))
            .0,
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NewBytecodeHandlerCompilationJobTSAClosure {
    pub _empty: u8,
}

impl NewBytecodeHandlerCompilationJobTSAClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, zone: *mut Zone) -> *mut CallDescriptor {
        let descriptor = InterpreterDispatchDescriptor::new();
        Linkage::get_stub_call_descriptor(
            zone,
            &raw const descriptor.base.base,
            StaticCallInterfaceDescriptor::<InterpreterDispatchDescriptor>::get_stack_parameter_count::<
                4,
                FirstInvalidRegisterHelper<4, 1>,
                FirstInvalidRegisterHelper<4, 2>,
                2,
                FirstInvalidRegisterHelper<4, 3>,
                3,
                FirstInvalidRegisterHelper_2<4>,
                4,
                (),
                0,
                (),
                0,
                InterpreterDispatchDescriptor,
                { MAX_REGISTER_PARAMS },
            >(),
            <Flags<CallDescriptorFlag, u32>>::from_flag_call_descriptor_flag(CallDescriptorFlag::NoFlags),
            <Flags<OperatorProperty, u8>>::from_flag_operator_property(OperatorProperty::NoProperties),
            StubCallMode::CallCodeObject,
        )
    }
}

impl Call<*mut Zone, *mut CallDescriptor, 0, (), 0> for NewBytecodeHandlerCompilationJobTSAClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self, zone: *mut Zone) -> *mut CallDescriptor {
        NewBytecodeHandlerCompilationJobTSAClosure::call(this, zone)
    }
}

impl CodeAssemblerCompilationJob {
    pub unsafe fn new_job_for_testing(
        isolate: *mut Isolate,
        builtin: Builtin,
        generator: *mut function<*const __policy_storage, *mut CodeAssemblerState>,
        installer: *mut function_82,
        get_call_descriptor: *mut function_3<*mut Zone, *mut CallDescriptor>,
        mut code_kind: CodeKind,
        mut name: *const i8,
    ) -> UniquePtrCodeAssemblerCompilationJob {
        let mut assembler_options = AssemblerOptions::default(isolate);
        UniquePtrCodeAssemblerCompilationJob::from_unique_ptr::<
            UniquePtrCodeAssemblerTurboshaftCompilationJob,
            CodeAssemblerTurboshaftCompilationJob,
        >(
            &mut rt::scoped(make_unique_code_assembler_turboshaft_compilation_job(
                isolate,
                builtin,
                generator,
                installer,
                &raw mut assembler_options,
                get_call_descriptor,
                &raw mut code_kind,
                &raw mut name,
                &mut std::ptr::null_mut::<rt::c_void>(),
                &mut -1,
            ))
            .0,
        )
    }
}

impl Pipeline {
    pub unsafe fn generate_code_for_turboshaft_builtin(
        turboshaft_data: *mut PipelineData,
        call_descriptor: *mut CallDescriptor,
        builtin: Builtin,
        debug_name: *const i8,
        mut profile_data: *const ProfileDataFromFile,
    ) -> MaybeHandle<Code> {
        let isolate = PipelineData::isolate(turboshaft_data);
        let mut linkage = Linkage::new(call_descriptor);
        // Initialize JumpOptimizationInfo if required.
        rt::object!(jump_opt = JumpOptimizationInfo::construct());
        let should_optimize_jumps = Isolate::serializer_enabled(isolate)
            && (*V8_FLAGS.p()).turbo_rewrite_far_jumps.to_bool()
            && !(*V8_FLAGS.p()).turbo_profiling.to_bool()
            && (*V8_FLAGS.p()).dump_builtins_hashes_to_file.to_str().is_null();
        let jump_optimization_info: *mut JumpOptimizationInfo =
            if should_optimize_jumps { jump_opt } else { std::ptr::null_mut::<JumpOptimizationInfo>() };
        let _scope = rt::scoped(PipelineJobScope::with_turboshaft_data(
            turboshaft_data,
            Counters::runtime_call_stats(Isolate::counters(isolate)),
        ));
        let _pipeline_statistics = rt::scoped(UniquePtrTurbofanPipelineStatistics::with_p(create_pipeline_statistics(
            DirectHandle::<Script>::from_handle(Handle::<Script>::null()),
            PipelineData::info(turboshaft_data),
            isolate,
            PipelineData::zone_stats(turboshaft_data),
        )));
        rt::scoped!(BuiltinPipeline, turboshaft_pipeline = BuiltinPipeline::new(turboshaft_data, &raw const linkage));
        let info = PipelineData::info(turboshaft_data);
        if OptimizedCompilationInfo::trace_turbo_graph(info) || OptimizedCompilationInfo::trace_turbo_json(info) {
            rt::object!(
                basic_string<i8>,
                name_buffer = <basic_string<i8>>::construct_with_s(c"TSA: ".as_ptr(), rt::zeroed!(allocator<i8>))
            );
            <basic_string<i8>>::add_assign_2(name_buffer, debug_name);
            pipelines::Pipeline::print_graph(&raw mut turboshaft_pipeline.base, <basic_string<i8>>::c_str(name_buffer));
        }
        // Validate pgo profile.
        let initial_graph_hash =
            compute_initial_graph_hash::<Graph>(builtin, profile_data, PipelineData::graph(turboshaft_data));
        profile_data = validate_profile_data(profile_data, initial_graph_hash, debug_name);
        BuiltinPipeline::optimize_builtin(&raw mut turboshaft_pipeline);
        check!(
            pipelines::Pipeline::generate_code_linkage(
                &raw mut turboshaft_pipeline.base,
                &raw mut linkage,
                <shared_ptr<OsrHelper>>::new(),
                jump_optimization_info,
                profile_data,
                initial_graph_hash
            ),
            c"turboshaft_pipeline.GenerateCode(&linkage, {}, jump_optimization_info, profile_data, initial_graph_hash)"
        );
        pipelines::Pipeline::finalize_code(&raw mut turboshaft_pipeline.base, true)
    }

    pub unsafe fn generate_code_for_testing_pipeline_data(
        turboshaft_data: *mut PipelineData,
        call_descriptor: *mut CallDescriptor,
        debug_name: *const i8,
    ) -> MaybeHandle<Code> {
        let isolate = PipelineData::isolate(turboshaft_data);
        let mut linkage = Linkage::new(call_descriptor);
        let _scope = rt::scoped(PipelineJobScope::with_turboshaft_data(
            turboshaft_data,
            Counters::runtime_call_stats(Isolate::counters(isolate)),
        ));
        let _pipeline_statistics = rt::scoped(UniquePtrTurbofanPipelineStatistics::with_p(create_pipeline_statistics(
            DirectHandle::<Script>::from_handle(Handle::<Script>::null()),
            PipelineData::info(turboshaft_data),
            isolate,
            PipelineData::zone_stats(turboshaft_data),
        )));
        rt::scoped!(BuiltinPipeline, turboshaft_pipeline = BuiltinPipeline::new(turboshaft_data, &raw const linkage));
        let info = PipelineData::info(turboshaft_data);
        if OptimizedCompilationInfo::trace_turbo_graph(info) || OptimizedCompilationInfo::trace_turbo_json(info) {
            rt::object!(
                basic_string<i8>,
                name_buffer = <basic_string<i8>>::construct_with_s(c"Testing: ".as_ptr(), rt::zeroed!(allocator<i8>))
            );
            <basic_string<i8>>::add_assign_2(name_buffer, debug_name);
            pipelines::Pipeline::print_graph(&raw mut turboshaft_pipeline.base, <basic_string<i8>>::c_str(name_buffer));
        }
        BuiltinPipeline::optimize_builtin(&raw mut turboshaft_pipeline);
        check!(
            pipelines::Pipeline::generate_code_linkage(
                &raw mut turboshaft_pipeline.base,
                &raw mut linkage,
                <shared_ptr<OsrHelper>>::new(),
                std::ptr::null_mut::<JumpOptimizationInfo>(),
                std::ptr::null::<ProfileDataFromFile>(),
                0
            ),
            c"turboshaft_pipeline.GenerateCode(&linkage, {}, nullptr, nullptr, 0)"
        );
        pipelines::Pipeline::finalize_code(&raw mut turboshaft_pipeline.base, true)
    }
}

pub unsafe fn wrapper_compilation_result(
    ret: *mut WasmCompilationResult,
    code_generator: *mut CodeGenerator,
    call_descriptor: *mut CallDescriptor,
    kind: CodeKind,
) {
    WasmCompilationResult::construct(ret);
    let _result = rt::guard(ret);
    Assembler::get_code_with_safepoint_table_builder(
        CodeGenerator::masm(code_generator) as *mut Assembler,
        std::ptr::null_mut::<LocalIsolate>(),
        &raw mut (*ret).code_desc,
        CodeGenerator::safepoint_table_builder(code_generator) as *mut SafepointTableBuilderBase,
        CodeGenerator::handler_table_offset(code_generator) as i32,
    );
    UniquePtrAssemblerBuffer::assign_move::<(), ()>(
        &raw mut (*ret).instr_buffer,
        &mut rt::scoped(AssemblerBase::release_buffer(CodeGenerator::masm(code_generator) as *mut AssemblerBase)).0,
    );
    {
        rt::temp!(t, UniqueArray<u8>);
        CodeGenerator::get_source_position_table(t.p(), code_generator);
        <UniqueArray<u8>>::assign(&raw mut (*ret).source_positions, t.live());
    }
    {
        rt::temp!(t, UniqueArray<u8>);
        CodeGenerator::get_trapping_instructions_data(t.p(), code_generator);
        <UniqueArray<u8>>::assign(&raw mut (*ret).trapping_instructions_data, t.live());
    }
    (*ret).frame_slot_count = Frame::get_total_frame_slot_count(CodeGenerator::frame(code_generator)) as u32;
    (*ret).tagged_parameter_slots = CallDescriptor::get_tagged_parameter_slots(call_descriptor);
    (*ret).result_tier = ExecutionTier::Turbofan;
    if matches!(kind, CodeKind::WASM_TO_JS_FUNCTION) {
        (*ret).kind = WasmCompilationResultKind::WasmToJsWrapper;
    } else if matches!(kind, CodeKind::WASM_STACK_ENTRY) {
        (*ret).kind = WasmCompilationResultKind::StackEntryWrapper;
    }
    core::mem::forget(_result);
}

pub unsafe fn trace_finish_wrapper_compilation(
    info: *mut OptimizedCompilationInfo,
    code_tracer: *mut CodeTracer,
    result: *const WasmCompilationResult,
    code_generator: *mut CodeGenerator,
) {
    if OptimizedCompilationInfo::trace_turbo_json(info) {
        rt::object!(json_of = TurboJsonFile::construct(info, ios_base::APP));
        print_str(
            print_block_starts_as_json(
                print_str(
                    json_of as *mut basic_ostream,
                    c"{\"name\":\"disassembly\",\"type\":\"disassembly\"".as_ptr(),
                ),
                BlockStartsAsJSON { block_starts: CodeGenerator::block_starts(code_generator) },
            ),
            c"\"data\":\"".as_ptr(),
        );
        print_str(json_of as *mut basic_ostream, c"\"}\n]".as_ptr());
        print_str(json_of as *mut basic_ostream, c"\n}".as_ptr());
    }
    if OptimizedCompilationInfo::trace_turbo_json(info) || OptimizedCompilationInfo::trace_turbo_graph(info) {
        rt::object!(tracing_scope = StreamScope::construct(code_tracer));
        basic_ostream::shl(
            print_str(
                print_str(
                    print_str(
                        print_str(
                            StreamScope::stream(tracing_scope),
                            c"---------------------------------------------------\n".as_ptr(),
                        ),
                        c"Finished compiling method ".as_ptr(),
                    ),
                    rt::scoped(OptimizedCompilationInfo::get_debug_name(info)).0.get(),
                ),
                c" using TurboFan".as_ptr(),
            ),
            Some(endl),
        );
    }
}

impl Pipeline {
    pub unsafe fn generate_code_for_wasm_native_stub_from_turboshaft(
        ret: *mut WasmCompilationResult,
        sig: *const CanonicalSig,
        wrapper_info: WrapperCompilationInfo,
        debug_name: *const i8,
        options: *const AssemblerOptions,
        callable: DirectHandle<JSReceiver>,
    ) {
        let wasm_engine = get_wasm_engine();
        rt::object!(
            zone = Zone::construct(
                WasmEngine::allocator(wasm_engine),
                c"GenerateCodeForWasmNativeStubFromTurboshaft".as_ptr()
            )
        );
        let mut call_kind = WasmCallKind::WasmFunction;
        match wrapper_info.code_kind {
            CodeKind::WASM_TO_JS_FUNCTION => {
                call_kind = WasmCallKind::WasmImportWrapper;
            }
            CodeKind::WASM_TO_CAPI_FUNCTION => {
                call_kind = WasmCallKind::WasmCapiFunction;
            }
            CodeKind::WASM_STACK_ENTRY => {
                call_kind = WasmCallKind::WasmContinuation;
            }
            _ => {
                unreachable!();
            }
        }
        let mut call_descriptor = get_wasm_call_descriptor::<CanonicalValueType>(
            zone,
            sig as *const Signature<CanonicalValueType>,
            call_kind,
            false,
        );
        if !is64() {
            call_descriptor = get_i32_wasm_call_descriptor(zone, call_descriptor);
        }
        let mut linkage = Linkage::new(call_descriptor);
        rt::object!(
            info = OptimizedCompilationInfo::construct(
                basic_string_view::<i8, CharTraitsI8>::from_s(debug_name),
                zone,
                wrapper_info.code_kind,
                builtin::NoBuiltinId
            )
        );
        rt::object!(zone_stats = ZoneStats::construct(WasmEngine::allocator(wasm_engine)));
        rt::object!(
            data = TFPipelineData::construct_with_info(
                zone_stats,
                info,
                std::ptr::null_mut::<Isolate>(),
                WasmEngine::allocator(get_wasm_engine()),
                std::ptr::null_mut::<TFGraph>(),
                std::ptr::null_mut::<JSGraph>(),
                std::ptr::null_mut::<Schedule>(),
                std::ptr::null_mut::<SourcePositionTable>(),
                std::ptr::null_mut::<NodeOriginTable>(),
                std::ptr::null_mut::<JumpOptimizationInfo>(),
                options,
                std::ptr::null::<ProfileDataFromFile>()
            )
        );
        rt::scoped!(
            UniquePtrTurbofanPipelineStatistics,
            pipeline_statistics = UniquePtrTurbofanPipelineStatistics::new()
        );
        if (*V8_FLAGS.p()).turbo_stats.to_bool() || (*V8_FLAGS.p()).turbo_stats_nvp.to_bool() {
            let p = Malloced::operator_new(size_of::<TurbofanPipelineStatistics>()) as *mut TurbofanPipelineStatistics;
            TurbofanPipelineStatistics::construct(
                p,
                info,
                WasmEngine::get_or_create_turbo_statistics(wasm_engine),
                zone_stats,
            );
            UniquePtrTurbofanPipelineStatistics::reset_ptr_6::<Malloced>(&raw mut pipeline_statistics, p);
            TurbofanPipelineStatistics::begin_phase_kind(pipeline_statistics.arrow(), c"V8.WasmStubCodegen".as_ptr());
        }
        trace_wrapper_compilation_str(c"Turboshaft".as_ptr(), info, data);
        let mut pipeline = PipelineImpl::new(data);
        {
            rt::object!(
                turboshaft_data = PipelineData::construct(
                    zone_stats,
                    TurboshaftPipelineKind::Wasm,
                    std::ptr::null_mut::<Isolate>(),
                    info,
                    options,
                    NO_SOURCE_POSITION
                )
            );
            PipelineData::set_is_wasm_wrapper(turboshaft_data, sig);
            PipelineData::initialize_graph_component(
                turboshaft_data,
                std::ptr::null_mut::<SourcePositionTable>(),
                GraphOrigin::PureTurboshaft,
            );
            build_wasm_wrapper(turboshaft_data, PipelineData::graph(turboshaft_data), sig, wrapper_info, callable);
            let mut code_tracer: *mut CodeTracer = std::ptr::null_mut::<CodeTracer>();
            if OptimizedCompilationInfo::trace_turbo_json(info) || OptimizedCompilationInfo::trace_turbo_graph(info) {
                // NOTE: We must not call `get_code_tracer` if tracing is not enabled,
                // because it may not yet be initialized then and doing so from the
                // background thread is not threadsafe.
                code_tracer = TFPipelineData::get_code_tracer(data);
            }
            print_turboshaft_graph(turboshaft_data, code_tracer, c"Graph generation".as_ptr());
            // Skip the LoopUnrolling, WasmGCOptimize and WasmLowering phases for
            // wrappers.
            // TODO(14108): Do we need value numbering if wasm_opt is turned off?
            rt::scoped!(
                pipelines::Pipeline,
                turboshaft_pipeline = pipelines::Pipeline::new(turboshaft_data, &raw const linkage)
            );
            if FlagValues::WASM_OPT.to_bool() {
                check!(
                    pipelines::Pipeline::run::<WasmOptimizePhase>(&raw mut turboshaft_pipeline),
                    c"turboshaft_pipeline.Run<turboshaft::WasmOptimizePhase>()"
                );
            }
            if !is64() {
                check!(
                    pipelines::Pipeline::run::<Int64LoweringPhase>(&raw mut turboshaft_pipeline),
                    c"turboshaft_pipeline.Run<turboshaft::Int64LoweringPhase>()"
                );
            }
            check!(
                pipelines::Pipeline::run::<WasmDeadCodeEliminationPhase>(&raw mut turboshaft_pipeline),
                c"turboshaft_pipeline.Run<turboshaft::WasmDeadCodeEliminationPhase>()"
            );
            if (*V8_FLAGS.p()).turboshaft_enable_debug_features.to_bool() {
                // This phase has to run very late to allow all previous phases to use
                // debug features.
                check!(
                    pipelines::Pipeline::run::<DebugFeatureLoweringPhase>(&raw mut turboshaft_pipeline),
                    c"turboshaft_pipeline.Run<turboshaft::DebugFeatureLoweringPhase>()"
                );
            }
            TFPipelineData::begin_phase_kind(data, c"V8.InstructionSelection".as_ptr());
            let success = generate_code_from_turboshaft_graph(
                &raw mut linkage,
                &raw mut turboshaft_pipeline,
                &raw mut pipeline,
                TFPipelineData::osr_helper_ptr(data),
            );
            check!(success, c"success");
            wrapper_compilation_result(
                ret,
                PipelineData::code_generator(turboshaft_data),
                call_descriptor,
                wrapper_info.code_kind,
            );
            let _result = rt::guard(ret);
            trace_finish_wrapper_compilation(info, code_tracer, ret, PipelineData::code_generator(turboshaft_data));
            core::mem::forget(_result);
        }
    }
}

pub unsafe fn serialize_inlining_positions(
    ret: *mut UniqueArray<u8>,
    positions: *const ZoneVector<WasmInliningPosition>,
) {
    let entry_size: usize = size_of::<i32>() + size_of::<bool>() + size_of::<SourcePosition>();
    <UniqueArray<u8>>::make(ret, ZoneVector::<WasmInliningPosition>::size(positions).wrapping_mul(entry_size));
    let _result = rt::guard(ret);
    let mut iter = <UniqueArray<u8>>::begin(ret);
    for at_1 in rt::each(
        ZoneVector::<WasmInliningPosition>::begin_const(positions),
        ZoneVector::<WasmInliningPosition>::end_const(positions),
    ) {
        let parts = at_1;
        let index_size: usize = size_of::<i32>();
        rt::memcpy(iter as *mut rt::c_void, &raw const (*parts).inlinee_func_index as *const rt::c_void, index_size);
        iter = iter.add(index_size);
        let was_tail_call_size: usize = size_of::<bool>();
        rt::memcpy(iter as *mut rt::c_void, &raw const (*parts).was_tail_call as *const rt::c_void, was_tail_call_size);
        iter = iter.add(was_tail_call_size);
        let pos_size: usize = size_of::<SourcePosition>();
        rt::memcpy(iter as *mut rt::c_void, &raw const (*parts).caller_pos as *const rt::c_void, pos_size);
        iter = iter.add(pos_size);
    }
    core::mem::forget(_result);
}

impl Pipeline {
    pub unsafe fn generate_wasm_code(
        ret: *mut WasmCompilationResult,
        env: *mut CompilationEnv,
        compilation_data: *mut WasmCompilationData,
        detected: *mut WasmDetectedFeatures,
        counter_updates: *mut DelayedCounterUpdates,
    ) {
        let wasm_engine = get_wasm_engine();
        let module = (*env).module;
        let mut start_time = TimeTicks::new();
        if (*V8_FLAGS.p()).trace_wasm_compilation_times.to_bool() {
            start_time = TimeTicks::now();
        }
        rt::object!(zone_stats = ZoneStats::construct(WasmEngine::allocator(wasm_engine)));
        rt::object!(graph_zone = Zone::construct(WasmEngine::allocator(wasm_engine), c"GenerateWasmCode".as_ptr()));
        rt::object!(
            info = OptimizedCompilationInfo::construct(
                get_debug_name(
                    graph_zone,
                    (*env).module,
                    (*compilation_data).wire_bytes_storage,
                    (*compilation_data).func_index
                ),
                graph_zone,
                CodeKind::WASM_FUNCTION,
                builtin::NoBuiltinId
            )
        );
        if OptimizedCompilationInfo::trace_turbo_json(info) {
            rt::object!(tcf = TurboCfgFile::construct(std::ptr::null_mut::<Isolate>()));
            print_as_c1_v_compilation(tcf as *mut basic_ostream, &AsC1VCompilation::new(info));
        }
        // TODO(nicohartmann): We should not allocate TurboFan graph(s) here but
        // instead use only Turboshaft.
        let mcgraph = Zone::make_machine_graph(
            graph_zone,
            Zone::make_zone::<TFGraph>(graph_zone, graph_zone),
            Zone::make_zone::<CommonOperatorBuilder>(graph_zone, graph_zone),
            Zone::make_machine_operator_builder(
                graph_zone,
                graph_zone,
                MachineType::PointerRepresentation(),
                InstructionSelector::supported_machine_operator_flags(),
                InstructionSelector::alignment_requirements(),
            ),
        );
        if OptimizedCompilationInfo::trace_turbo_json(info) {
            (*compilation_data).node_origins =
                Zone::make_tf_graph::<NodeOriginTable>(graph_zone, MachineGraph::graph(mcgraph));
        }
        (*compilation_data).source_positions =
            Zone::make_tf_graph::<SourcePositionTable>(MachineGraph::zone(mcgraph), MachineGraph::graph(mcgraph));
        let mut call_descriptor = get_wasm_call_descriptor::<ValueType>(
            graph_zone,
            (*(*compilation_data).func_body).sig,
            WasmCallKind::WasmFunction,
            false,
        );
        rt::scoped!(
            UniquePtrTurbofanPipelineStatistics,
            pipeline_statistics = UniquePtrTurbofanPipelineStatistics::with_p(
                create_pipeline_statistics_wasm_compilation_data(compilation_data, module, info, zone_stats)
            )
        );
        let options = wasm_assembler_options();
        rt::object!(
            data = TFPipelineData::construct_with_wasm_engine(
                zone_stats,
                wasm_engine,
                info,
                mcgraph,
                pipeline_statistics.get(),
                (*compilation_data).source_positions,
                (*compilation_data).node_origins,
                &raw const options
            )
        );
        let mut pipeline = PipelineImpl::new(data);
        if OptimizedCompilationInfo::trace_turbo_json(TFPipelineData::info(data))
            || OptimizedCompilationInfo::trace_turbo_graph(TFPipelineData::info(data))
        {
            rt::object!(tracing_scope = StreamScope::construct(TFPipelineData::get_code_tracer(data)));
            basic_ostream::shl(
                print_str(
                    print_str(
                        print_str(
                            print_str(
                                StreamScope::stream(tracing_scope),
                                c"---------------------------------------------------\n".as_ptr(),
                            ),
                            c"Begin compiling method ".as_ptr(),
                        ),
                        rt::scoped(OptimizedCompilationInfo::get_debug_name(TFPipelineData::info(data))).0.get(),
                    ),
                    c" using Turboshaft".as_ptr(),
                ),
                Some(endl),
            );
        }
        if MachineOperatorBuilder::is32(MachineGraph::machine(mcgraph)) {
            call_descriptor = get_i32_wasm_call_descriptor(MachineGraph::zone(mcgraph), call_descriptor);
        }
        let mut linkage = Linkage::new(call_descriptor);
        rt::object!(
            inlining_positions_zone = Zone::construct(WasmEngine::allocator(wasm_engine), c"GenerateWasmCode".as_ptr())
        );
        let mut inlining_positions = ZoneVector::<WasmInliningPosition>::new(inlining_positions_zone);
        let mut function_coverage_data: *mut WasmFunctionCoverageData =
            std::ptr::null_mut::<WasmFunctionCoverageData>();
        if (*V8_FLAGS.p()).wasm_code_coverage.to_bool() {
            let declared_function_index =
                wasm_module::declared_function_index((*env).module, (*compilation_data).func_index);
            function_coverage_data = WasmModuleCoverageData::get_function_coverage_data(
                (*env).module_coverage_data.arrow(),
                declared_function_index as usize,
            );
            if function_coverage_data.is_null() {
                // There can be a race here, if another thread finds that
                // get_function_coverage_data() returns nullptr, but in that case we would
                // just waste some time calling compute_basic_blocks().
                let func_body_size =
                    rt::ptr_diff((*(*compilation_data).func_body).end, (*(*compilation_data).func_body).start) as usize;
                let mut basic_block_calculator = BasicBlockCalculator::new(
                    graph_zone,
                    ConstVector::<u8>::with_data((*(*compilation_data).func_body).start, func_body_size),
                );
                BasicBlockCalculator::compute_basic_blocks(&raw mut basic_block_calculator);
                function_coverage_data = WasmModuleCoverageData::install_coverage_data(
                    (*env).module_coverage_data.arrow(),
                    declared_function_index,
                    BasicBlockCalculator::get_code_ranges(&raw const basic_block_calculator),
                );
            }
        }
        rt::object!(
            turboshaft_data = PipelineData::construct(
                zone_stats,
                TurboshaftPipelineKind::Wasm,
                std::ptr::null_mut::<Isolate>(),
                info,
                &raw const options,
                NO_SOURCE_POSITION
            )
        );
        PipelineData::set_pipeline_statistics(turboshaft_data, pipeline_statistics.get());
        let sig = (*(*compilation_data).func_body).sig;
        PipelineData::set_is_wasm_function(turboshaft_data, (*env).module, sig);
        // TODO(nicohartmann): This only works here because source positions are not
        // actually allocated inside the graph zone of TFPipelineData. We should
        // properly allocate source positions inside Turboshaft's graph zone right
        // from the beginning.
        PipelineData::initialize_graph_component(
            turboshaft_data,
            TFPipelineData::source_positions(data),
            GraphOrigin::PureTurboshaft,
        );
        build_ts_graph(
            turboshaft_data,
            env,
            detected,
            PipelineData::graph(turboshaft_data),
            (*compilation_data).func_body,
            (*compilation_data).wire_bytes_storage,
            (*compilation_data).validate_callees,
            &raw mut (*compilation_data).assumptions,
            &raw mut inlining_positions,
            (*compilation_data).func_index,
            function_coverage_data,
            counter_updates,
        );
        let mut code_tracer: *mut CodeTracer = std::ptr::null_mut::<CodeTracer>();
        if OptimizedCompilationInfo::trace_turbo_graph(PipelineData::info(turboshaft_data)) {
            // NOTE: We must not call `get_code_tracer` if tracing is not enabled,
            // because it may not yet be initialized then and doing so from the
            // background thread is not threadsafe.
            code_tracer = TFPipelineData::get_code_tracer(data);
        }
        print_turboshaft_graph(turboshaft_data, code_tracer, c"Graph generation".as_ptr());
        TFPipelineData::begin_phase_kind(data, c"V8.WasmOptimization".as_ptr());
        rt::scoped!(
            pipelines::Pipeline,
            turboshaft_pipeline = pipelines::Pipeline::new(turboshaft_data, &raw const linkage)
        );
        if (*V8_FLAGS.p()).wasm_revectorize.to_bool() {
            let cpu_feature_support =
                CpuFeatures::is_supported(CpuFeature::AVX) && CpuFeatures::is_supported(CpuFeature::AVX2);
            if cpu_feature_support && (*detected).has_simd() {
                if (*V8_FLAGS.p()).trace_wasm_revectorize.to_bool() {
                    basic_ostream::shl(
                        print_str(
                            print_str(cout.p(), c"Begin revec function ".as_ptr()),
                            rt::scoped(OptimizedCompilationInfo::get_debug_name(TFPipelineData::info(data))).0.get(),
                        ),
                        Some(endl),
                    );
                }
                check!(
                    pipelines::Pipeline::run::<WasmRevecPhase>(&raw mut turboshaft_pipeline),
                    c"turboshaft_pipeline.Run<turboshaft::WasmRevecPhase>()"
                );
                if (*V8_FLAGS.p()).trace_wasm_revectorize.to_bool() {
                    basic_ostream::shl(
                        print_str(
                            print_str(cout.p(), c"Finished revec function ".as_ptr()),
                            rt::scoped(OptimizedCompilationInfo::get_debug_name(TFPipelineData::info(data))).0.get(),
                        ),
                        Some(endl),
                    );
                }
                // Report the percentage of this function's SIMD128 operations that were
                // combined into SIMD256. Recorded via {counter_updates} because
                // compilation may run on a background thread with no current isolate.
                DelayedCounterUpdates::add_sample(
                    counter_updates,
                    rt::MemberFn::new(
                        Counters::wasm_revec_conversion_percent as unsafe fn(*mut Counters) -> *mut Histogram,
                    ),
                    PipelineData::wasm_revec_percent(turboshaft_data),
                );
            }
        }
        if (*V8_FLAGS.p()).wasm_random_rescheduling.to_bool() {
            check!(
                pipelines::Pipeline::run::<RandomReschedulingPhase>(&raw mut turboshaft_pipeline),
                c"turboshaft_pipeline.Run<turboshaft::RandomReschedulingPhase>()"
            );
        }
        let uses_wasm_gc_features = (*detected).has_gc()
            || (*detected).has_typed_funcref()
            || (*detected).has_stringref()
            || (*detected).has_imported_strings()
            || (*detected).has_imported_strings_utf8();
        if (*V8_FLAGS.p()).wasm_loop_peeling.to_bool() && uses_wasm_gc_features {
            check!(
                pipelines::Pipeline::run::<loop_peeling_phase::LoopPeelingPhase>(&raw mut turboshaft_pipeline),
                c"turboshaft_pipeline.Run<turboshaft::LoopPeelingPhase>()"
            );
        }
        if (*V8_FLAGS.p()).wasm_loop_unrolling.to_bool() {
            // TODO(384870251): Note that if we don't run this, subsequent analyses and
            // optimizations (DCE, decompression optimization) can run much slower.
            check!(
                pipelines::Pipeline::run::<LoopUnrollingPhase>(&raw mut turboshaft_pipeline),
                c"turboshaft_pipeline.Run<turboshaft::LoopUnrollingPhase>()"
            );
        }
        if FlagValues::WASM_OPT.to_bool() && uses_wasm_gc_features {
            check!(
                pipelines::Pipeline::run::<WasmGCOptimizePhase>(&raw mut turboshaft_pipeline),
                c"turboshaft_pipeline.Run<turboshaft::WasmGCOptimizePhase>()"
            );
        }
        // TODO(mliedtke): This phase could be merged with the WasmGCOptimizePhase
        // if wasm_opt is enabled to improve compile time. Consider potential code
        // size increase.
        // TODO(384870251,dmercardier): Run a CopyingPhase with LoopFinder to
        // improve block ordering, independent of loop unrolling.
        check!(
            pipelines::Pipeline::run::<WasmLoweringPhase>(&raw mut turboshaft_pipeline),
            c"turboshaft_pipeline.Run<turboshaft::WasmLoweringPhase>()"
        );
        // TODO(14108): Do we need value numbering if wasm_opt is turned off?
        if FlagValues::WASM_OPT.to_bool() {
            check!(
                pipelines::Pipeline::run::<WasmOptimizePhase>(&raw mut turboshaft_pipeline),
                c"turboshaft_pipeline.Run<turboshaft::WasmOptimizePhase>()"
            );
        }
        if MachineOperatorBuilder::is32(MachineGraph::machine(mcgraph)) {
            check!(
                pipelines::Pipeline::run::<Int64LoweringPhase>(&raw mut turboshaft_pipeline),
                c"turboshaft_pipeline.Run<turboshaft::Int64LoweringPhase>()"
            );
        }
        check!(
            pipelines::Pipeline::run::<WasmDeadCodeEliminationPhase>(&raw mut turboshaft_pipeline),
            c"turboshaft_pipeline.Run<turboshaft::WasmDeadCodeEliminationPhase>()"
        );
        if (*V8_FLAGS.p()).turboshaft_enable_debug_features.to_bool() {
            // This phase has to run very late to allow all previous phases to use
            // debug features.
            check!(
                pipelines::Pipeline::run::<DebugFeatureLoweringPhase>(&raw mut turboshaft_pipeline),
                c"turboshaft_pipeline.Run<turboshaft::DebugFeatureLoweringPhase>()"
            );
        }
        TFPipelineData::begin_phase_kind(data, c"V8.InstructionSelection".as_ptr());
        // Instruction selection for JavaScript may fail, but for Wasm we should
        // always succeed (e.g., by enforcing limits in earlier phases).
        check!(
            generate_code_from_turboshaft_graph(
                &raw mut linkage,
                &raw mut turboshaft_pipeline,
                &raw mut pipeline,
                TFPipelineData::osr_helper_ptr(data)
            ),
            c"GenerateCodeFromTurboshaftGraph(&linkage, turboshaft_pipeline, &pipeline, data.osr_helper_ptr())"
        );
        let code_generator = PipelineData::code_generator(turboshaft_data);
        let _cmp = cmp_eq_impl_code_gen_result(CodeGenerator::result(code_generator), CodeGenResult::Success);
        rt::check!(_cmp, v8_fatal, c"code_generator->result() == CodeGenerator::kSuccess");
        WasmCompilationResult::construct(ret);
        let _result = rt::guard(ret);
        Assembler::get_code_with_safepoint_table_builder(
            CodeGenerator::masm(code_generator) as *mut Assembler,
            std::ptr::null_mut::<LocalIsolate>(),
            &raw mut (*ret).code_desc,
            CodeGenerator::safepoint_table_builder(code_generator) as *mut SafepointTableBuilderBase,
            CodeGenerator::handler_table_offset(code_generator) as i32,
        );
        UniquePtrAssemblerBuffer::assign_move::<(), ()>(
            &raw mut (*ret).instr_buffer,
            &mut rt::scoped(AssemblerBase::release_buffer(CodeGenerator::masm(code_generator) as *mut AssemblerBase)).0,
        );
        (*ret).frame_slot_count = Frame::get_total_frame_slot_count(CodeGenerator::frame(code_generator)) as u32;
        (*ret).tagged_parameter_slots = CallDescriptor::get_tagged_parameter_slots(call_descriptor);
        {
            rt::temp!(t, UniqueArray<u8>);
            CodeGenerator::get_source_position_table(t.p(), code_generator);
            <UniqueArray<u8>>::assign(&raw mut (*ret).source_positions, t.live());
        }
        {
            rt::temp!(t, UniqueArray<u8>);
            serialize_inlining_positions(t.p(), &raw const inlining_positions);
            <UniqueArray<u8>>::assign(&raw mut (*ret).inlining_positions, t.live());
        }
        {
            rt::temp!(t, UniqueArray<u8>);
            CodeGenerator::get_trapping_instructions_data(t.p(), code_generator);
            <UniqueArray<u8>>::assign(&raw mut (*ret).trapping_instructions_data, t.live());
        }
        {
            rt::temp!(t, UniqueArray<u8>);
            CodeGenerator::generate_wasm_deoptimization_data(t.p(), code_generator);
            <UniqueArray<u8>>::assign(&raw mut (*ret).deopt_data, t.live());
        }
        (*ret).result_tier = ExecutionTier::Turbofan;
        {
            rt::temp!(t, UniqueArray<u8>);
            CodeGenerator::generate_wasm_effect_handlers(t.p(), code_generator);
            <UniqueArray<u8>>::assign(&raw mut (*ret).effect_handlers, t.live());
        }
        if OptimizedCompilationInfo::trace_turbo_json(TFPipelineData::info(data)) {
            rt::object!(json_of = TurboJsonFile::construct(TFPipelineData::info(data), ios_base::APP));
            print_str(
                print_block_starts_as_json(
                    print_str(
                        json_of as *mut basic_ostream,
                        c"{\"name\":\"disassembly\",\"type\":\"disassembly\"".as_ptr(),
                    ),
                    BlockStartsAsJSON { block_starts: CodeGenerator::block_starts(code_generator) },
                ),
                c"\"data\":\"".as_ptr(),
            );
            print_str(json_of as *mut basic_ostream, c"\"}\n],\n".as_ptr());
            json_print_all_source_with_positions_wasm(
                json_of as *mut basic_ostream,
                module,
                (*compilation_data).wire_bytes_storage,
                vector_of::<ZoneVector<WasmInliningPosition>, WasmInliningPosition>(&raw mut inlining_positions),
            );
            print_str(json_of as *mut basic_ostream, c"}".as_ptr());
            print_str(json_of as *mut basic_ostream, c"\n}".as_ptr());
        }
        if OptimizedCompilationInfo::trace_turbo_json(TFPipelineData::info(data))
            || OptimizedCompilationInfo::trace_turbo_graph(TFPipelineData::info(data))
        {
            rt::object!(tracing_scope = StreamScope::construct(TFPipelineData::get_code_tracer(data)));
            basic_ostream::shl(
                print_str(
                    print_str(
                        print_str(
                            print_str(
                                StreamScope::stream(tracing_scope),
                                c"---------------------------------------------------\n".as_ptr(),
                            ),
                            c"Finished compiling method ".as_ptr(),
                        ),
                        rt::scoped(OptimizedCompilationInfo::get_debug_name(TFPipelineData::info(data))).0.get(),
                    ),
                    c" using Turboshaft".as_ptr(),
                ),
                Some(endl),
            );
        }
        if (*V8_FLAGS.p()).trace_wasm_compilation_times.to_bool() {
            let time = TimeTicks::now().base.sub(start_time);
            let codesize = CodeDesc::body_size(&raw const (*ret).code_desc);
            {
                rt::temp!(t, StdoutStream);
                rt::temp!(t_2, UniquePtrI8Array);
                StdoutStream::construct(t.p());
                basic_ostream::shl(
                    shl_i8(
                        shl::<StdoutStream, 7>(
                            shl_3::<StdoutStream, i32>(
                                shl::<StdoutStream, 11>(
                                    shl_3::<StdoutStream, usize>(
                                        shl::<StdoutStream, 28>(
                                            shl_3::<StdoutStream, usize>(
                                                shl::<StdoutStream, 4>(
                                                    shl_3::<StdoutStream, usize>(
                                                        shl::<StdoutStream, 10>(
                                                            shl_3::<StdoutStream, isize>(
                                                                shl::<StdoutStream, 23>(
                                                                    shl_3::<StdoutStream, i32>(
                                                                        shl::<StdoutStream, 2>(
                                                                            shl_3::<StdoutStream, *const rt::c_void>(
                                                                                shl::<StdoutStream, 19>(
                                                                                    t.live(),
                                                                                    rt::literal(
                                                                                        b"Compiled function \0",
                                                                                    ),
                                                                                ),
                                                                                module as *const rt::c_void,
                                                                            ),
                                                                            rt::literal(b"#\0"),
                                                                        ),
                                                                        (*compilation_data).func_index,
                                                                    ),
                                                                    rt::literal(b" using TurboFan, took \0"),
                                                                ),
                                                                TimeDelta::in_microseconds(&raw const time),
                                                            ),
                                                            c" μs and ".as_ptr() as *const [i8; 10],
                                                        ),
                                                        ZoneStats::get_max_allocated_bytes(zone_stats),
                                                    ),
                                                    rt::literal(b" / \0"),
                                                ),
                                                ZoneStats::get_total_allocated_bytes(zone_stats),
                                            ),
                                            rt::literal(b" max/total bytes; bodysize \0"),
                                        ),
                                        WasmCompilationData::body_size(compilation_data),
                                    ),
                                    rt::literal(b" codesize \0"),
                                ),
                                codesize,
                            ),
                            rt::literal(b" name \0"),
                        ),
                        (*{
                            *t_2.p() = OptimizedCompilationInfo::get_debug_name(TFPipelineData::info(data));
                            t_2.live()
                        })
                        .get(),
                    ) as *mut basic_ostream,
                    Some(endl),
                );
            }
        }
        if WasmCompilationData::body_size(compilation_data) >= (100 * KB) as usize {
            let zone_bytes = ZoneStats::get_max_allocated_bytes(zone_stats);
            DelayedCounterUpdates::add_sample(
                counter_updates,
                rt::MemberFn::new(
                    Counters::wasm_compile_huge_function_peak_memory_bytes
                        as unsafe fn(*mut Counters) -> *mut Histogram,
                ),
                (MAX_INT as usize).min(zone_bytes) as i32,
            );
        }
        // Add a "0 deopts" sample for the first tier-up of a function that contains
        // any deopt data. This indicates a baseline of how many functions can
        // potentially deopt, so that the statistics of having x functions that
        // deopted at least once becomes more meaningful.
        if !<UniqueArray<u8>>::empty(&raw const (*ret).deopt_data) {
            let is_first_tierup: bool = {
                let feedback = &raw const (*(module as *mut WasmModule)).type_feedback;
                let _mutex_guard =
                    rt::scoped(LockGuard::<Mutex>::new(&raw mut (*(feedback as *mut TypeFeedbackStorage)).mutex));
                !UnorderedMapU32U32::contains(
                    &raw const (*feedback).deopt_count_for_function,
                    &((*compilation_data).func_index as u32),
                )
            };
            if is_first_tierup {
                DelayedCounterUpdates::add_sample(
                    counter_updates,
                    rt::MemberFn::new(Counters::wasm_deopts_per_function as unsafe fn(*mut Counters) -> *mut Histogram),
                    0,
                );
            }
        }
        core::mem::forget(_result);
    }

    pub unsafe fn generate_code_for_testing(
        info: *mut OptimizedCompilationInfo,
        isolate: *mut Isolate,
    ) -> MaybeHandle<Code> {
        rt::object!(zone_stats = ZoneStats::construct(Isolate::allocator(isolate)));
        rt::scoped!(
            UniquePtrTurbofanPipelineStatistics,
            pipeline_statistics = UniquePtrTurbofanPipelineStatistics::with_p(create_pipeline_statistics(
                DirectHandle::<Script>::from_handle(Handle::<Script>::null()),
                info,
                isolate,
                zone_stats
            ))
        );
        rt::object!(data = TFPipelineData::construct(zone_stats, isolate, info, pipeline_statistics.get()));
        let mut linkage = Linkage::new(Linkage::compute_incoming(TFPipelineData::instruction_zone(data), info));
        rt::object!(
            turboshaft_data = PipelineData::construct(
                zone_stats,
                TurboshaftPipelineKind::JS,
                isolate,
                info,
                &AssemblerOptions::default(isolate),
                NO_SOURCE_POSITION
            )
        );
        PipelineData::set_pipeline_statistics(turboshaft_data, pipeline_statistics.get());
        let _scope = rt::scoped(PipelineJobScope::new(data, Counters::runtime_call_stats(Isolate::counters(isolate))));
        let mut pipeline = PipelineImpl::new(data);
        rt::scoped!(
            pipelines::Pipeline,
            turboshaft_pipeline = pipelines::Pipeline::new(turboshaft_data, &raw const linkage)
        );
        {
            rt::object!(compilation_scope = CompilationHandleScope::construct(isolate, info));
            OptimizedCompilationInfo::reopen_and_canonicalize_handles_in_new_scope(info, isolate);
            if !PipelineImpl::initialize_heap_broker(&raw mut pipeline) {
                return MaybeHandle::new();
            }
        }
        {
            let _local_isolate_scope = rt::scoped(LocalIsolateScope::new(
                TFPipelineData::broker(data),
                info,
                Isolate::main_thread_local_isolate(isolate),
            ));
            PipelineData::initialize_broker_and_dependencies(
                turboshaft_data,
                TFPipelineData::broker_ptr(data),
                TFPipelineData::dependencies(data),
            );
            if (*V8_FLAGS.p()).turbolev.to_bool() {
                if !pipelines::Pipeline::create_graph_with_maglev(&raw mut turboshaft_pipeline, &raw mut linkage) {
                    return MaybeHandle::new();
                }
            } else {
                if !PipelineImpl::create_graph(&raw mut pipeline, &raw mut linkage) {
                    return MaybeHandle::new();
                }
                // We selectively Unpark inside optimize_turbofan_graph.
                if !PipelineImpl::optimize_turbofan_graph(&raw mut pipeline, &raw mut linkage) {
                    return MaybeHandle::new();
                }
                // We convert the turbofan graph to turboshaft.
                if !pipelines::Pipeline::create_graph_from_turbofan(
                    &raw mut turboshaft_pipeline,
                    data,
                    &raw mut linkage,
                ) {
                    TFPipelineData::end_phase_kind(data);
                    return MaybeHandle::new();
                }
            }
            if !pipelines::Pipeline::optimize_turboshaft_graph(&raw mut turboshaft_pipeline, &raw mut linkage) {
                return MaybeHandle::new();
            }
            let success = generate_code_from_turboshaft_graph(
                &raw mut linkage,
                &raw mut turboshaft_pipeline,
                &raw mut pipeline,
                TFPipelineData::osr_helper_ptr(data),
            );
            if !success {
                return MaybeHandle::new();
            }
            let mut code = Handle::<Code>::new();
            if pipelines::Pipeline::finalize_code(&raw mut turboshaft_pipeline, true).to_handle(&raw mut code)
                && pipelines::Pipeline::commit_dependencies(&raw mut turboshaft_pipeline, code)
            {
                return MaybeHandle::from_handle::<Code>(code);
            }
            MaybeHandle::<Code>::new()
        }
    }
}

pub unsafe fn generate_code_for_testing_helper_generate_code_for_testing_closure(
    info: *mut OptimizedCompilationInfo,
    isolate: *mut Isolate,
    call_descriptor: *mut CallDescriptor,
    graph: *mut TFGraph,
    options: *const AssemblerOptions,
    schedule: *mut Schedule,
    finalize: *mut GenerateCodeForTestingClosure,
) -> MaybeHandle<Code> {
    // Construct a pipeline for scheduling and code generation.
    let mut linkage = Linkage::new(call_descriptor);
    rt::object!(zone_stats = ZoneStats::construct(Isolate::allocator(isolate)));
    let node_positions = Zone::make_tf_graph::<NodeOriginTable>(OptimizedCompilationInfo::zone(info), graph);
    rt::object!(
        data = TFPipelineData::construct_with_info(
            zone_stats,
            info,
            isolate,
            Isolate::allocator(isolate),
            graph,
            std::ptr::null_mut::<JSGraph>(),
            schedule,
            std::ptr::null_mut::<SourcePositionTable>(),
            node_positions,
            std::ptr::null_mut::<JumpOptimizationInfo>(),
            options,
            std::ptr::null::<ProfileDataFromFile>()
        )
    );
    let pipeline_kind: TurboshaftPipelineKind =
        if (*options).is_wasm { TurboshaftPipelineKind::Wasm } else { TurboshaftPipelineKind::CSA };
    rt::object!(
        turboshaft_data =
            PipelineData::construct(zone_stats, pipeline_kind, isolate, info, options, NO_SOURCE_POSITION)
    );
    let _scope = rt::scoped(PipelineJobScope::new(data, Counters::runtime_call_stats(Isolate::counters(isolate))));
    rt::scoped!(UniquePtrTurbofanPipelineStatistics, pipeline_statistics = UniquePtrTurbofanPipelineStatistics::new());
    if (*V8_FLAGS.p()).turbo_stats.to_bool() || (*V8_FLAGS.p()).turbo_stats_nvp.to_bool() {
        let p = Malloced::operator_new(size_of::<TurbofanPipelineStatistics>()) as *mut TurbofanPipelineStatistics;
        TurbofanPipelineStatistics::construct(p, info, Isolate::get_turbo_statistics(isolate), zone_stats);
        UniquePtrTurbofanPipelineStatistics::reset_ptr_6::<Malloced>(&raw mut pipeline_statistics, p);
        TurbofanPipelineStatistics::begin_phase_kind(pipeline_statistics.arrow(), c"V8.TFTestCodegen".as_ptr());
    }
    let mut pipeline = PipelineImpl::new(data);
    rt::scoped!(
        pipelines::Pipeline,
        turboshaft_pipeline = pipelines::Pipeline::new(turboshaft_data, &raw const linkage)
    );
    if OptimizedCompilationInfo::trace_turbo_json(info) {
        rt::object!(json_of = TurboJsonFile::construct(info, ios_base::TRUNC));
        print_str(
            print_str(
                print_str(json_of as *mut basic_ostream, c"{\"function\":\"".as_ptr()),
                rt::scoped(OptimizedCompilationInfo::get_debug_name(info)).0.get(),
            ),
            c"\", \"source\":\"\",\n\"phases\":[".as_ptr(),
        );
    }
    // TODO(rossberg): Should this really be untyped?
    PipelineImpl::run_print_and_verify(&raw mut pipeline, c"V8.TFMachineCode".as_ptr(), true);
    // Ensure we have a schedule.
    if TFPipelineData::schedule(data).is_null() {
        check!(PipelineImpl::compute_scheduled_graph(&raw mut pipeline), c"pipeline.ComputeScheduledGraph()");
    }
    // We convert the turbofan graph to turboshaft.
    if !pipelines::Pipeline::create_graph_from_turbofan(&raw mut turboshaft_pipeline, data, &raw mut linkage) {
        return MaybeHandle::new();
    }
    // We need to run simplification to normalize some patterns for instruction
    // selection (e.g. loads and stores).
    if !pipelines::Pipeline::run_simplification_and_normalization_phase(&raw mut turboshaft_pipeline) {
        return MaybeHandle::new();
    }
    if !generate_code_from_turboshaft_graph(
        &raw mut linkage,
        &raw mut turboshaft_pipeline,
        std::ptr::null_mut::<PipelineImpl>(),
        TFPipelineData::osr_helper_ptr(data),
    ) {
        return MaybeHandle::new();
    }
    GenerateCodeForTestingClosure::call(finalize, &raw mut turboshaft_pipeline, turboshaft_data)
}

pub unsafe fn generate_code_for_testing_helper_generate_wasm_code_for_testing_closure(
    ret: *mut WasmCompilationResult,
    info: *mut OptimizedCompilationInfo,
    isolate: *mut Isolate,
    call_descriptor: *mut CallDescriptor,
    graph: *mut TFGraph,
    options: *const AssemblerOptions,
    schedule: *mut Schedule,
    finalize: *mut GenerateWasmCodeForTestingClosure,
) {
    // Construct a pipeline for scheduling and code generation.
    let mut linkage = Linkage::new(call_descriptor);
    rt::object!(zone_stats = ZoneStats::construct(Isolate::allocator(isolate)));
    let node_positions = Zone::make_tf_graph::<NodeOriginTable>(OptimizedCompilationInfo::zone(info), graph);
    rt::object!(
        data = TFPipelineData::construct_with_info(
            zone_stats,
            info,
            isolate,
            Isolate::allocator(isolate),
            graph,
            std::ptr::null_mut::<JSGraph>(),
            schedule,
            std::ptr::null_mut::<SourcePositionTable>(),
            node_positions,
            std::ptr::null_mut::<JumpOptimizationInfo>(),
            options,
            std::ptr::null::<ProfileDataFromFile>()
        )
    );
    let pipeline_kind: TurboshaftPipelineKind =
        if (*options).is_wasm { TurboshaftPipelineKind::Wasm } else { TurboshaftPipelineKind::CSA };
    rt::object!(
        turboshaft_data =
            PipelineData::construct(zone_stats, pipeline_kind, isolate, info, options, NO_SOURCE_POSITION)
    );
    let _scope = rt::scoped(PipelineJobScope::new(data, Counters::runtime_call_stats(Isolate::counters(isolate))));
    rt::scoped!(UniquePtrTurbofanPipelineStatistics, pipeline_statistics = UniquePtrTurbofanPipelineStatistics::new());
    if (*V8_FLAGS.p()).turbo_stats.to_bool() || (*V8_FLAGS.p()).turbo_stats_nvp.to_bool() {
        let p = Malloced::operator_new(size_of::<TurbofanPipelineStatistics>()) as *mut TurbofanPipelineStatistics;
        TurbofanPipelineStatistics::construct(p, info, Isolate::get_turbo_statistics(isolate), zone_stats);
        UniquePtrTurbofanPipelineStatistics::reset_ptr_6::<Malloced>(&raw mut pipeline_statistics, p);
        TurbofanPipelineStatistics::begin_phase_kind(pipeline_statistics.arrow(), c"V8.TFTestCodegen".as_ptr());
    }
    let mut pipeline = PipelineImpl::new(data);
    rt::scoped!(
        pipelines::Pipeline,
        turboshaft_pipeline = pipelines::Pipeline::new(turboshaft_data, &raw const linkage)
    );
    if OptimizedCompilationInfo::trace_turbo_json(info) {
        rt::object!(json_of = TurboJsonFile::construct(info, ios_base::TRUNC));
        print_str(
            print_str(
                print_str(json_of as *mut basic_ostream, c"{\"function\":\"".as_ptr()),
                rt::scoped(OptimizedCompilationInfo::get_debug_name(info)).0.get(),
            ),
            c"\", \"source\":\"\",\n\"phases\":[".as_ptr(),
        );
    }
    // TODO(rossberg): Should this really be untyped?
    PipelineImpl::run_print_and_verify(&raw mut pipeline, c"V8.TFMachineCode".as_ptr(), true);
    // Ensure we have a schedule.
    if TFPipelineData::schedule(data).is_null() {
        check!(PipelineImpl::compute_scheduled_graph(&raw mut pipeline), c"pipeline.ComputeScheduledGraph()");
    }
    // We convert the turbofan graph to turboshaft.
    if !pipelines::Pipeline::create_graph_from_turbofan(&raw mut turboshaft_pipeline, data, &raw mut linkage) {
        WasmCompilationResult::construct(ret);
        return;
    }
    // We need to run simplification to normalize some patterns for instruction
    // selection (e.g. loads and stores).
    if !pipelines::Pipeline::run_simplification_and_normalization_phase(&raw mut turboshaft_pipeline) {
        WasmCompilationResult::construct(ret);
        return;
    }
    if !generate_code_from_turboshaft_graph(
        &raw mut linkage,
        &raw mut turboshaft_pipeline,
        std::ptr::null_mut::<PipelineImpl>(),
        TFPipelineData::osr_helper_ptr(data),
    ) {
        WasmCompilationResult::construct(ret);
        return;
    }
    GenerateWasmCodeForTestingClosure::call(ret, finalize, &raw mut turboshaft_pipeline, turboshaft_data);
}

impl Pipeline {
    pub unsafe fn generate_code_for_testing_with_call_descriptor(
        info: *mut OptimizedCompilationInfo,
        isolate: *mut Isolate,
        call_descriptor: *mut CallDescriptor,
        graph: *mut TFGraph,
        options: *const AssemblerOptions,
        schedule: *mut Schedule,
    ) -> MaybeHandle<Code> {
        generate_code_for_testing_helper_generate_code_for_testing_closure(
            info,
            isolate,
            call_descriptor,
            graph,
            options,
            schedule,
            &mut GenerateCodeForTestingClosure { _empty: 0 },
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GenerateCodeForTestingClosure {
    pub _empty: u8,
}

impl GenerateCodeForTestingClosure {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        turboshaft_pipeline: *mut pipelines::Pipeline,
        p2: *mut PipelineData,
    ) -> MaybeHandle<Code> {
        pipelines::Pipeline::finalize_code(turboshaft_pipeline, true)
    }
}

impl Pipeline {
    pub unsafe fn generate_wasm_code_for_testing(
        ret: *mut WasmCompilationResult,
        info: *mut OptimizedCompilationInfo,
        isolate: *mut Isolate,
        call_descriptor: *mut CallDescriptor,
        graph: *mut TFGraph,
        mut options: AssemblerOptions,
        schedule: *mut Schedule,
    ) {
        options.is_wasm = true;
        generate_code_for_testing_helper_generate_wasm_code_for_testing_closure(
            ret,
            info,
            isolate,
            call_descriptor,
            graph,
            &raw const options,
            schedule,
            &mut GenerateWasmCodeForTestingClosure { call_descriptor },
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GenerateWasmCodeForTestingClosure {
    pub call_descriptor: *mut CallDescriptor,
}

impl GenerateWasmCodeForTestingClosure {
    #[inline]
    pub unsafe fn call(
        ret: *mut WasmCompilationResult,
        this: *const Self,
        p1: *mut pipelines::Pipeline,
        turboshaft_data: *mut PipelineData,
    ) {
        let code_generator = PipelineData::code_generator(turboshaft_data);
        WasmCompilationResult::construct(ret);
        let _result = rt::guard(ret);
        Assembler::get_code_with_safepoint_table_builder(
            CodeGenerator::masm(code_generator) as *mut Assembler,
            std::ptr::null_mut::<LocalIsolate>(),
            &raw mut (*ret).code_desc,
            CodeGenerator::safepoint_table_builder(code_generator) as *mut SafepointTableBuilderBase,
            CodeGenerator::handler_table_offset(code_generator) as i32,
        );
        UniquePtrAssemblerBuffer::assign_move::<(), ()>(
            &raw mut (*ret).instr_buffer,
            &mut rt::scoped(AssemblerBase::release_buffer(CodeGenerator::masm(code_generator) as *mut AssemblerBase)).0,
        );
        (*ret).frame_slot_count = Frame::get_total_frame_slot_count(CodeGenerator::frame(code_generator)) as u32;
        (*ret).tagged_parameter_slots = CallDescriptor::get_tagged_parameter_slots((*this).call_descriptor);
        {
            rt::temp!(t, UniqueArray<u8>);
            CodeGenerator::get_source_position_table(t.p(), code_generator);
            <UniqueArray<u8>>::assign(&raw mut (*ret).source_positions, t.live());
        }
        {
            rt::temp!(t, UniqueArray<u8>);
            CodeGenerator::get_trapping_instructions_data(t.p(), code_generator);
            <UniqueArray<u8>>::assign(&raw mut (*ret).trapping_instructions_data, t.live());
        }
        {
            rt::temp!(t, UniqueArray<u8>);
            CodeGenerator::generate_wasm_deoptimization_data(t.p(), code_generator);
            <UniqueArray<u8>>::assign(&raw mut (*ret).deopt_data, t.live());
        }
        (*ret).result_tier = ExecutionTier::Turbofan;
        {
            rt::temp!(t, UniqueArray<u8>);
            CodeGenerator::generate_wasm_effect_handlers(t.p(), code_generator);
            <UniqueArray<u8>>::assign(&raw mut (*ret).effect_handlers, t.live());
        }
        core::mem::forget(_result);
    }
}

impl Pipeline {
    pub unsafe fn generate_turboshaft_code_for_testing(
        call_descriptor: *mut CallDescriptor,
        data: *mut PipelineData,
    ) -> MaybeHandle<Code> {
        let isolate = PipelineData::isolate(data);
        let info = PipelineData::info(data);
        let _scope = rt::scoped(PipelineJobScope::with_turboshaft_data(
            data,
            Counters::runtime_call_stats(Isolate::counters(isolate)),
        ));
        rt::scoped!(
            UniquePtrTurbofanPipelineStatistics,
            pipeline_statistics = UniquePtrTurbofanPipelineStatistics::new()
        );
        if (*V8_FLAGS.p()).turbo_stats.to_bool() || (*V8_FLAGS.p()).turbo_stats_nvp.to_bool() {
            let p = Malloced::operator_new(size_of::<TurbofanPipelineStatistics>()) as *mut TurbofanPipelineStatistics;
            TurbofanPipelineStatistics::construct(
                p,
                info,
                Isolate::get_turbo_statistics(isolate),
                PipelineData::zone_stats(data),
            );
            UniquePtrTurbofanPipelineStatistics::reset_ptr_6::<Malloced>(&raw mut pipeline_statistics, p);
            TurbofanPipelineStatistics::begin_phase_kind(pipeline_statistics.arrow(), c"V8.TFTestCodegen".as_ptr());
        }
        let linkage = Linkage::new(call_descriptor);
        rt::scoped!(pipelines::Pipeline, pipeline = pipelines::Pipeline::new(data, &raw const linkage));
        if OptimizedCompilationInfo::trace_turbo_json(info) {
            {
                rt::object!(json_of = TurboJsonFile::construct(info, ios_base::TRUNC));
                print_str(
                    print_str(
                        print_str(json_of as *mut basic_ostream, c"{\"function\":\"".as_ptr()),
                        rt::scoped(OptimizedCompilationInfo::get_debug_name(info)).0.get(),
                    ),
                    c"\", \"source\":\"\",\n\"phases\":[".as_ptr(),
                );
            }
            {
                rt::object!(unparked_scope = UnparkedScopeIfNeeded::construct(PipelineData::broker(data), true));
                rt::object!(json_of = TurboJsonFile::construct(PipelineData::info(data), ios_base::APP));
                print_turboshaft_graph_for_turbolizer(
                    json_of as *mut basic_ofstream,
                    PipelineData::graph(data),
                    c"V8.TSMachineCode".as_ptr(),
                    PipelineData::node_origins(data),
                    ZoneWithName::to_zone_ptr(PipelineData::graph_zone(data)),
                );
            }
        }
        TickCounter::tick_and_maybe_enter_safepoint(OptimizedCompilationInfo::tick_counter(info));
        PipelineData::initialize_codegen_component(
            data,
            <shared_ptr<OsrHelper>>::from_mutrtcvoid(std::ptr::null_mut::<rt::c_void>()),
            std::ptr::null_mut::<JumpOptimizationInfo>(),
        );
        let mut code = Handle::<Code>::new();
        if pipelines::Pipeline::generate_code(&raw mut pipeline, call_descriptor).to_handle(&raw mut code)
            && pipelines::Pipeline::commit_dependencies(&raw mut pipeline, code)
        {
            return MaybeHandle::from_handle::<Code>(code);
        }
        MaybeHandle::new()
    }

    /// Returns a new compilation job for the given JavaScript function.
    pub unsafe fn new_compilation_job(
        isolate: *mut Isolate,
        function: Handle<JSFunction>,
        code_kind: CodeKind,
        has_script: bool,
        osr_offset: BytecodeOffset,
    ) -> UniquePtrTurbofanCompilationJob {
        let shared = Handle::<SharedFunctionInfo>::with_object(JSFunction::shared(function.arrow().arrow()), isolate);
        UniquePtrTurbofanCompilationJob::from_unique_ptr::<UniquePtrPipelineCompilationJob, PipelineCompilationJob>(
            &mut rt::scoped(make_unique_pipeline_compilation_job(isolate, shared, function, osr_offset, code_kind)).0,
        )
    }
}

impl PipelineImpl {
    /// Substep B.1. Produce a scheduled graph.
    pub unsafe fn compute_scheduled_graph(this: *mut Self) -> bool {
        let data = (*this).data;
        // We should only schedule the graph if it is not scheduled yet.
        if !Self::run::<ComputeSchedulePhase>(this) {
            return false;
        }
        trace_schedule_and_verify(
            TFPipelineData::info(data),
            data,
            TFPipelineData::schedule(data),
            c"schedule".as_ptr(),
        );
        true
    }

    pub unsafe fn info(this: *const Self) -> *mut OptimizedCompilationInfo { TFPipelineData::info((*this).data) }

    pub unsafe fn isolate(this: *const Self) -> *mut Isolate { TFPipelineData::isolate((*this).data) }

    pub unsafe fn code_generator(this: *const Self) -> *mut CodeGenerator {
        TFPipelineData::code_generator((*this).data)
    }

    pub unsafe fn observe_node_manager(this: *const Self) -> *mut ObserveNodeManager {
        TFPipelineData::observe_node_manager((*this).data)
    }
}

pub unsafe fn print_instruction_ranges_as_json(
    out: *mut basic_ostream,
    s: *const InstructionRangesAsJSON,
) -> *mut basic_ostream {
    let max = InstructionSequence::last_instruction_index((*s).sequence);
    print_str(out, c", \"nodeIdToInstructionRange\": {".as_ptr());
    let mut need_comma = false;
    let mut i: usize = 0;
    while i < ZoneVectorI32PairI32::size((*s).instr_origins) {
        'next: {
            let offset = *ZoneVectorI32PairI32::index_const((*s).instr_origins, i);
            if offset.first == -1 {
                break 'next;
            }
            let first = max.wrapping_sub(offset.first).wrapping_add(1);
            let second = max.wrapping_sub(offset.second).wrapping_add(1);
            if need_comma {
                print_str(out, c", ".as_ptr());
            }
            print_str(
                basic_ostream::shl_i32(
                    print_str(
                        basic_ostream::shl_i32(
                            print_str(basic_ostream::shl_usize(print_str(out, c"\"".as_ptr()), i), c"\": [".as_ptr()),
                            first,
                        ),
                        c", ".as_ptr(),
                    ),
                    second,
                ),
                c"]".as_ptr(),
            );
            need_comma = true;
        }
        i += 1;
    }
    print_str(out, c"}".as_ptr());
    print_str(out, c", \"blockIdToInstructionRange\": {".as_ptr());
    need_comma = false;
    let range = InstructionSequence::instruction_blocks((*s).sequence);
    for block in rt::values(
        ZoneVector::<*mut InstructionBlock>::begin_const(range),
        ZoneVector::<*mut InstructionBlock>::end_const(range),
    ) {
        if need_comma {
            print_str(out, c", ".as_ptr());
        }
        print_str(
            basic_ostream::shl_i32(
                print_str(
                    basic_ostream::shl_i32(
                        print_str(
                            print_rpo_number(print_str(out, c"\"".as_ptr()), &InstructionBlock::rpo_number(block)),
                            c"\": [".as_ptr(),
                        ),
                        InstructionBlock::code_start(block),
                    ),
                    c", ".as_ptr(),
                ),
                InstructionBlock::code_end(block),
            ),
            c"]".as_ptr(),
        );
        need_comma = true;
    }
    print_str(out, c"}".as_ptr());
    out
}
