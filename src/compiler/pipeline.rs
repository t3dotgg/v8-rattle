// Copyright 2014 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/pipeline.cc, src/compiler/pipeline.h

use std::marker::PhantomData;
use std::ptr;
use crate::builtin_definitions::builtin;
use crate::imports::cout;
use crate::include::v8_internal::{KB, int_to_smi, is64};
use crate::include::v8_maybe::{Maybe, nothing};
use crate::lib::array::array;
use crate::lib::fstream::ofstream;
use crate::lib::functional::{__policy_storage, function, function_2, function_5, function_9};
use crate::lib::ios::{dec_plain, hex_plain, ios_base};
use crate::lib::memory::{
    DefaultDeleteArray, UniquePtrArray, allocator, default_delete, eq_value_ptrrtcvoid,
    make_unique_with_args_assembler_options, shared_ptr, unique_ptr,
};
use crate::lib::optional::{
    OptionalNodeOriginTable, OptionalPipelineData, OptionalPipelineState, OptionalTFDataAndPipeline, OptionalZone,
    __optional_destruct_base, optional_3,
};
use crate::lib::ostream::{ostream, print_str, shl, shl_2, shl_4};
use crate::lib::span::span;
use crate::lib::sstream::{ostringstream, stringstream};
use crate::lib::string::string;
use crate::lib::string_view::string_view;
use crate::lib::utility::{IN_PLACE, pair};
use crate::lib::vector::vector;
use crate::src::base::atomicops::{acquire_load_isize, relaxed_load_i8, release_store_isize};
use crate::src::base::contextual::ContextualVariableScope;
use crate::src::base::enum_set::EnumSet;
use crate::src::base::flags::{BytecodeGraphBuilderFlags, Flags};
use crate::src::base::hashing::{hash_combine_with_2_args, hash_combine_with_4_args};
use crate::src::base::logging::{check, cmp_eq_impl_i32_usize, fatal, unreachable, v8_fatal};
use crate::src::base::macros::{Use, use_};
use crate::src::base::platform::mutex::MutexGuard;
use crate::src::base::platform::time::TimeTicks;
use crate::src::base::strings::snprintf;
use crate::src::base::synchronization_point_support::synchronization_point;
use crate::src::base::unique_array::UniqueArray;
use crate::src::base::vector::{Vector, vector_of};
use crate::src::builtins::builtins::{Builtin, Builtins};
use crate::src::builtins::profile_data_reader::ProfileDataFromFile;
use crate::src::codegen::assembler::{AssemblerOptions, JumpOptimizationInfo};
use crate::src::codegen::bailout_reason::BailoutReason;
use crate::src::codegen::compiler::{
    CompilationHandleScope, CompilationJobState, CompilationJobStatus, TurbofanCompilationJob,
};
use crate::src::codegen::cpu_features::{CpuFeature, CpuFeatures};
use crate::src::codegen::interface_descriptors::{
    CallDescriptors_Key, CallInterfaceDescriptor, FirstInvalidRegisterHelper, FirstInvalidRegisterHelper_2,
    InterpreterDispatchDescriptor, MAX_REGISTER_PARAMS, StaticCallInterfaceDescriptor,
};
use crate::src::codegen::machine_type::MachineType;
use crate::src::codegen::optimized_compilation_info::{InlinedFunctionHolder, OptimizedCompilationInfo};
use crate::src::codegen::source_position::{SourcePosition, WasmInliningPosition};
use crate::src::common::assert_scope::DisallowGarbageCollection;
use crate::src::common::globals::{MAX_INT, NO_SOURCE_POSITION, StubCallMode, is_sloppy};
use crate::src::common::high_allocation_throughput_scope::HighAllocationThroughputScope;
use crate::src::compiler::add_type_assertions_reducer::add_type_assertions;
use crate::src::compiler::backend::code_generator::{CodeGenResult, CodeGenerator};
use crate::src::compiler::backend::instruction::{InstructionSequence, print_rpo_number};
use crate::src::compiler::backend::instruction_selector::InstructionSelector;
use crate::src::compiler::branch_elimination::{BranchElimination, BranchEliminationPhase};
use crate::src::compiler::bytecode_graph_builder::{build_graph_from_bytecode, bytecode_graph_builder_flag};
use crate::src::compiler::checkpoint_elimination::CheckpointElimination;
use crate::src::compiler::code_assembler::CodeAssemblerState;
use crate::src::compiler::code_assembler_compilation_job::{
    CODE_ASSEMBLER_COMPILATION_JOB_VTABLE, CodeAssemblerCompilationJob,
};
use crate::src::compiler::common_operator::{BranchSemantics, StartNode};
use crate::src::compiler::common_operator_reducer::CommonOperatorReducer;
use crate::src::compiler::compiler_source_position_table::{SourcePositionTable, SourcePositionTableScope};
use crate::src::compiler::constant_folding_reducer::ConstantFoldingReducer;
use crate::src::compiler::csa_load_elimination::CsaLoadElimination;
use crate::src::compiler::dead_code_elimination::DeadCodeElimination;
use crate::src::compiler::escape_analysis::EscapeAnalysis;
use crate::src::compiler::escape_analysis_reducer::EscapeAnalysisReducer;
use crate::src::compiler::graph_reducer::{GraphReducer, Reducer, Reduction};
use crate::src::compiler::graph_trimmer::GraphTrimmer;
use crate::src::compiler::heap_refs::{BytecodeArrayRef, FeedbackCellRef, SharedFunctionInfoRef};
use crate::src::compiler::js_call_reducer::{JSCallReducer, JSCallReducerFlag};
use crate::src::compiler::js_context_specialization::{JSContextSpecialization, OuterContext};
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
use crate::src::compiler::machine_operator_reducer::{MachineOperatorReducer, SignallingNanPropagation};
use crate::src::compiler::node::Node;
use crate::src::compiler::node_observer::{ObserveNodeInfo, ObserveNodeManager};
use crate::src::compiler::node_origin_table::{NodeOriginTable, NodeOriginTablePhaseScope, NodeOriginTableScope};
use crate::src::compiler::opcodes::IrOpcodeValue;
use crate::src::compiler::operator::OperatorProperty;
use crate::src::compiler::osr::OsrHelper;
use crate::src::compiler::phase::{BlockStartsAsJSON, print_block_starts_as_json};
use crate::src::compiler::pipeline_data::{TFPipelineData, choose_specialization_context};
use crate::src::compiler::pipeline_statistics::{PhaseScope, TurbofanPipelineStatistics};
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
use crate::src::compiler::turboshaft::pipelines;
use crate::src::compiler::turboshaft::fast_hash::fast_hash_combine_with_acc;
use crate::src::compiler::turboshaft::graph::{Graph, GraphOrigin};
use crate::src::compiler::turboshaft::operations::{
    BranchOp, CallOp, CheckExceptionOp, ConstantOp, DeoptimizeIfOp, FrameStateOp, GotoOp, HashingStrategy, OperationT,
    SwitchOp, visit_operation,
};
use crate::src::compiler::turboshaft::phase::{
    PipelineData, TurboshaftPipelineKind, print_turboshaft_graph, print_turboshaft_graph_for_turbolizer,
};
use crate::src::compiler::turboshaft::pipelines::{
    BuiltinPipeline, ClearComponentsOnFailureScope, NO_LINKAGE, TEMP_ZONE_NAME,
};
use crate::src::compiler::turboshaft::tracing::Tracing;
use crate::src::compiler::turboshaft::wasm_turboshaft_compiler::TurboshaftCompilationJob;
use crate::src::compiler::turboshaft::wasm_wrappers::build_wasm_wrapper;
use crate::src::compiler::turboshaft::zone_with_name::ZoneWithName;
use crate::src::compiler::type_narrowing_reducer::TypeNarrowingReducer;
use crate::src::compiler::typed_optimization::TypedOptimization;
use crate::src::compiler::value_numbering_reducer::ValueNumberingReducer;
use crate::src::compiler::verifier::{CheckInputs, ScheduleVerifier, Verifier, VerifierCodeType, VerifierTyping};
use crate::src::compiler::wasm_compiler::{WasmCompilationData, c_wasm_entry_signature, wasm_assembler_options};
use crate::src::compiler::wasm_compiler_definitions::{WasmCallKind, get_debug_name, get_wasm_call_descriptor};
use crate::src::compiler::wasm_escape_analysis::WasmEscapeAnalysis;
use crate::src::compiler::wasm_gc_lowering::WasmGCLowering;
use crate::src::compiler::wasm_gc_operator_reducer::WasmGCOperatorReducer;
use crate::src::compiler::wasm_load_elimination::WasmLoadElimination;
use crate::src::compiler::wasm_typer::WasmTyper;
use crate::src::compiler::zone_stats::{ZoneStats, ZoneStatsScope};
use crate::src::copies::lib::memory::{
    make_unique_pipeline_compilation_job, make_unique_with_args_code_assembler_turboshaft_compilation_job,
    make_unique_with_args_turbofan_pipeline_statistics,
    make_unique_with_args_turboshaft_assembler_builtin_compilation_job,
    make_unique_with_args_wasm_turboshaft_wrapper_compilation_job,
};
use crate::src::copies::lib::ostream::endl_plain;
use crate::src::diagnostics::basic_block_profiler::BuiltinsCallGraph;
use crate::src::diagnostics::code_tracer::{CodeTracer, StreamScope};
use crate::src::execution::isolate::Isolate;
use crate::src::execution::local_isolate::LocalIsolate;
use crate::src::flags::flags::{FlagValues, V8_FLAGS};
use crate::src::handles::handles::{DirectHandle, Handle, HandleScope, Handle_2, direct_handle_tagged};
use crate::src::handles::maybe_handles::MaybeHandle;
use crate::src::init::v8::{NO_OOM_DETAILS, V8};
use crate::src::interpreter::interpreter::BytecodeHandlerData;
use crate::src::logging::code_events::CodeTag;
use crate::src::logging::counters::{Counters, DelayedCounterUpdates, Histogram};
use crate::src::logging::runtime_call_stats::RuntimeCallStats;
use crate::src::objects::abstract_code::AbstractCode;
use crate::src::objects::casting::cast;
use crate::src::objects::code::Code;
use crate::src::objects::code_kind::CodeKind;
use crate::src::objects::contexts::NativeContext;
use crate::src::objects::feedback_cell::FeedbackCell;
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
use crate::src::objects::tagged::{Tagged, TaggedObject, TaggedSmi};
use crate::src::objects::union::Union;
use crate::src::roots::roots::ReadOnlyRoots;
use crate::src::tracing::trace_event::{
    ENABLED_FOR_EVENT_CALLBACK_CATEGORY_GROUP_ENABLED_FLAGS, ENABLED_FOR_RECORDING_CATEGORY_GROUP_ENABLED_FLAGS,
    TraceEventHelper,
};
use crate::src::utils::address_map::RootIndexMap;
use crate::src::utils::allocation::Malloced;
use crate::src::utils::ostreams::{
    AsEscapedUC16ForJSON, AsReversiblyEscapedUC16, StdoutStream, print_as_escaped_uc16_for_json,
    print_as_reversibly_escaped_uc16,
};
use crate::src::utils::utils::{BytecodeOffset, printf};
use crate::src::wasm::wasm_module;
use crate::src::wasm::basic_block_calculator::BasicBlockCalculator;
use crate::src::wasm::compilation_environment::CompilationEnv;
use crate::src::wasm::function_compiler::{WasmCompilationResult, WasmCompilationResultKind};
use crate::src::wasm::module_instantiate::WrapperCompilationInfo;
use crate::src::wasm::turboshaft_graph_interface::build_ts_graph;
use crate::src::wasm::value_type::{CanonicalSig, CanonicalValueType};
use crate::src::wasm::wasm_code_coverage::WasmFunctionCoverageData;
use crate::src::wasm::wasm_disassembler::disassemble_function_u8;
use crate::src::wasm::wasm_engine::get_wasm_engine;
use crate::src::wasm::wasm_features::{WasmDetectedFeature, WasmDetectedFeatures};
use crate::src::wasm::wasm_module::WasmModule;
use crate::src::wasm::wasm_tier::ExecutionTier;
use crate::src::zone::zone::Zone;
use crate::src::zone::zone_containers::{NodeVector, ZoneStack, ZoneVector};
use rt::offset_of;
use rt::{Place as _, Ptr, Text as _};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InstructionRangesAsJSON {
    pub sequence: Ptr<InstructionSequence>,
    pub instr_origins: Ptr<ZoneVector<pair<i32, i32>>>,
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
    pub data: Ptr<TFPipelineData>,
}

impl PipelineImpl {
    #[inline]
    pub unsafe fn new(data: Ptr<TFPipelineData>) -> Self { Self { data } }

    #[inline]
    pub unsafe fn data(self) -> Ptr<TFPipelineData> { self.data }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SourcePositionWrapper {
    pub base: Reducer,
    pub reducer: Ptr<Reducer>,
    pub table: Ptr<SourcePositionTable>,
}

rt::derives!(SourcePositionWrapper, base: Reducer);

impl SourcePositionWrapper {
    #[inline]
    pub unsafe fn new(reducer: Ptr<Reducer>, table: Ptr<SourcePositionTable>) -> Self {
        let mut this = Self { base: Reducer::new(), reducer, table };
        this.vptr = Ptr::new(rt::table!(SOURCE_POSITION_WRAPPER_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn destroy(&self) { Reducer::destroy(self); }

    #[inline]
    pub unsafe fn reducer_name(&self) -> Ptr<i8> { self.reducer.reducer_name() }

    #[inline]
    pub unsafe fn reduce(&self, node: Ptr<Node>) -> Reduction {
        let pos = self.table.get_source_position(node);
        let _position = rt::scoped(SourcePositionTableScope::new(self.table, pos));
        self.reducer.reduce_with_observe_node_manager(node, Ptr::null())
    }

    #[inline]
    pub unsafe fn finalize(&self) { self.reducer.dyn_finalize(); }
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
        type_info: ptr::null(),
        slots: SourcePositionWrapperVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            reducer_name: |p0| unsafe { (*p0).reducer_name().raw() as *const i8 },
            finalize: |p0| unsafe { (*p0).finalize() },
            reduce: |p0, p1| unsafe { (*p0).reduce(Ptr::new(p1)) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NodeOriginsWrapper {
    pub base: Reducer,
    pub reducer: Ptr<Reducer>,
    pub table: Ptr<NodeOriginTable>,
}

rt::derives!(NodeOriginsWrapper, base: Reducer);

impl NodeOriginsWrapper {
    #[inline]
    pub unsafe fn new(reducer: Ptr<Reducer>, table: Ptr<NodeOriginTable>) -> Self {
        let mut this = Self { base: Reducer::new(), reducer, table };
        this.vptr = Ptr::new(rt::table!(NODE_ORIGINS_WRAPPER_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn destroy(&self) { Reducer::destroy(self); }

    #[inline]
    pub unsafe fn reducer_name(&self) -> Ptr<i8> { self.reducer.reducer_name() }

    #[inline]
    pub unsafe fn reduce(&self, node: Ptr<Node>) -> Reduction {
        let _position = rt::scoped(NodeOriginTableScope::new(self.table, self.reducer_name(), node));
        self.reducer.reduce_with_observe_node_manager(node, Ptr::null())
    }

    #[inline]
    pub unsafe fn finalize(&self) { self.reducer.dyn_finalize(); }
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
        type_info: ptr::null(),
        slots: NodeOriginsWrapperVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            reducer_name: |p0| unsafe { (*p0).reducer_name().raw() as *const i8 },
            finalize: |p0| unsafe { (*p0).finalize() },
            reduce: |p0, p1| unsafe { (*p0).reduce(Ptr::new(p1)) },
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
    pub unsafe fn destroy(&self) {
        self.origin_scope.destroy();
        self.zone_scope.destroy();
        self.phase_scope.destroy();
    }

    #[inline]
    pub unsafe fn construct(&self, data: Ptr<TFPipelineData>, phase_name: Ptr<i8>) {
        self.m().phase_scope = PhaseScope::new(data.pipeline_statistics(), phase_name);
        self.m().zone_scope = ZoneStatsScope::new(data.zone_stats(), phase_name, false);
        self.origin_scope.construct(data.node_origins(), phase_name);
        rt::dcheck!(!phase_name.is_null());
    }

    #[inline]
    pub unsafe fn zone(&self) -> Ptr<Zone> { self.zone_scope.zone() }
}

impl rt::Destroy for PipelineRunScope {
    #[inline(always)]
    unsafe fn destroy(this: *mut PipelineRunScope) { PipelineRunScope::destroy(&*this) }
}

/// LocalIsolateScope encapsulates the phase where persistent handles are
/// attached to the LocalHeap inside {local_isolate}.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct LocalIsolateScope {
    pub broker: Ptr<JSHeapBroker>,
    pub info: Ptr<OptimizedCompilationInfo>,
}

impl LocalIsolateScope {
    #[inline]
    pub unsafe fn new(
        broker: Ptr<JSHeapBroker>,
        info: Ptr<OptimizedCompilationInfo>,
        local_isolate: Ptr<LocalIsolate>,
    ) -> Self {
        let this = Self { broker, info };
        this.broker.attach_local_isolate(this.info, local_isolate);
        this.info.tick_counter().attach_local_heap(local_isolate.heap_mut());
        this
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.info.tick_counter().detach_local_heap();
        self.broker.detach_local_isolate(self.info);
    }
}

impl rt::Destroy for LocalIsolateScope {
    #[inline(always)]
    unsafe fn destroy(this: *mut LocalIsolateScope) { LocalIsolateScope::destroy(&*this) }
}

pub unsafe fn print_function_source(
    info: Ptr<OptimizedCompilationInfo>,
    isolate: Ptr<Isolate>,
    source_id: i32,
    shared: DirectHandle<SharedFunctionInfo>,
) {
    if !is_undefined(shared.script()) {
        let script = <DirectHandle<Script>>::with_object(
            cast::<Script, HeapObject, _, Tagged<Script>>(shared.script()),
            isolate,
        );
        if !is_undefined(script.source().base) {
            rt::object!(tracing_scope = StreamScope::construct(isolate.get_code_tracer()));
            let source_name = script.name();
            let os = tracing_scope.stream();
            print_str(os, c"--- FUNCTION SOURCE (".p());
            if is_string(source_name) {
                print_str(
                    print_str(
                        os,
                        rt::scoped(cast::<String, Object, _, Tagged<String>>(source_name).to_c_string(Ptr::null()))
                            .0
                            .get(),
                    ),
                    c":".p(),
                );
            }
            print_str(print_str(os, rt::scoped(shared.debug_name_c_str()).0.get()), c") id{".p());
            print_str(print_str(os.shl_i32(info.optimization_id()), c",".p()).shl_i32(source_id), c"} start{".p());
            print_str(os.shl_i32(shared.start_position()), c"} ---\n".p());
            {
                let no_gc = DisallowGarbageCollection::new();
                let start = shared.start_position();
                let len = shared.end_position().wrapping_sub(start);
                let source = SubStringRange::new(
                    cast::<String, Union<String, Undefined>, _, _>(script.source()),
                    no_gc.p(),
                    start,
                    len,
                );
                rt::local!(SubStringRangeIterator, mut begin = source.begin());
                rt::local!(SubStringRangeIterator, mut end = source.end());
                while begin.ne(end.p()) {
                    let c = begin.deref();
                    print_as_reversibly_escaped_uc16(os, Ptr::to(&mut AsReversiblyEscapedUC16::new(c)));
                    begin.inc();
                }
            }
            print_str(os, c"\n--- END ---\n".p());
        }
    }
}

/// Print information for the given inlining: which function was inlined and
/// where the inlining occurred.
pub unsafe fn print_inlined_function_info(
    info: Ptr<OptimizedCompilationInfo>,
    isolate: Ptr<Isolate>,
    source_id: i32,
    inlining_id: i32,
    h: Ptr<InlinedFunctionHolder>,
) {
    rt::object!(tracing_scope = StreamScope::construct(isolate.get_code_tracer()));
    let os = tracing_scope.stream();
    print_str(
        print_str(
            print_str(
                print_str(
                    print_str(print_str(os, c"INLINE (".p()), rt::scoped(h.shared_info.debug_name_c_str()).0.get()),
                    c") id{".p(),
                )
                .shl_i32(info.optimization_id()),
                c",".p(),
            )
            .shl_i32(source_id),
            c"} AS ".p(),
        )
        .shl_i32(inlining_id),
        c" AT ".p(),
    );
    let position = h.position.position;
    if position.is_known() {
        print_str(
            print_str(print_str(os, c"<".p()).shl_i32(position.inlining_id()), c":".p())
                .shl_i32(position.script_offset()),
            c">".p(),
        );
    } else {
        print_str(os, c"<?>".p());
    }
    os.shl(Some(endl_plain));
}

/// Print the source of all functions that participated in this optimizing
/// compilation. For inlined functions print source position of their inlining.
pub unsafe fn print_participating_source(info: Ptr<OptimizedCompilationInfo>, isolate: Ptr<Isolate>) {
    rt::scoped!(SourceIdAssigner, id_assigner = SourceIdAssigner::new(info.inlined_functions().size()));
    print_function_source(info, isolate, -1, DirectHandle::from_handle(info.shared_info()));
    let inlined = info.inlined_functions();
    let mut id: u32 = 0;
    while (id as usize) < inlined.size() {
        let source_id = id_assigner.get_id_for(inlined.index(id as usize).shared_info);
        print_function_source(
            info,
            isolate,
            source_id,
            DirectHandle::from_handle(inlined.index(id as usize).shared_info),
        );
        print_inlined_function_info(info, isolate, source_id, id as i32, inlined.index(id as usize));
        id = id.wrapping_add(1);
    }
}

pub unsafe fn trace_schedule_and_verify(
    info: Ptr<OptimizedCompilationInfo>,
    data: Ptr<TFPipelineData>,
    schedule: Ptr<Schedule>,
    phase_name: Ptr<i8>,
) {
    trace_schedule(info, data, schedule, phase_name);
    if V8_FLAGS.turbo_verify.to_value() {
        ScheduleVerifier::run(schedule);
    }
}

pub unsafe fn add_reducer(data: Ptr<TFPipelineData>, graph_reducer: Ptr<GraphReducer>, mut reducer: Ptr<Reducer>) {
    if data.info().source_positions() {
        let wrapper = data.graph_zone().make(SourcePositionWrapper::new(reducer, data.source_positions()));
        reducer = wrapper.cast();
    }
    if data.info().trace_turbo_json() {
        let wrapper = data.graph_zone().make(NodeOriginsWrapper::new(reducer, data.node_origins()));
        reducer = wrapper.cast();
    }
    graph_reducer.add_reducer(reducer);
}

#[cfg(not(feature = "libv8.so"))]
pub unsafe fn create_pipeline_statistics(
    script: DirectHandle<Script>,
    info: Ptr<OptimizedCompilationInfo>,
    isolate: Ptr<Isolate>,
    zone_stats: Ptr<ZoneStats>,
) -> Ptr<TurbofanPipelineStatistics> {
    let mut pipeline_statistics: Ptr<TurbofanPipelineStatistics> = Ptr::null();
    let mut trace_event_unique_category_group_enabled =
        Ptr::new(acquire_load_isize(TRACE_EVENT_UNIQUE_ATOMIC415.p().raw()) as usize as *mut u8);
    if trace_event_unique_category_group_enabled.is_null() {
        trace_event_unique_category_group_enabled = TraceEventHelper::get_tracing_controller()
            .dyn_get_category_group_enabled(c"disabled-by-default-v8.turbofan".p());
        release_store_isize(
            TRACE_EVENT_UNIQUE_ATOMIC415.p().raw(),
            trace_event_unique_category_group_enabled.raw() as usize as isize,
        );
    }
    let tracing_enabled = (relaxed_load_i8(trace_event_unique_category_group_enabled.raw() as *const i8) as i32
        & (ENABLED_FOR_RECORDING_CATEGORY_GROUP_ENABLED_FLAGS as i32
            | ENABLED_FOR_EVENT_CALLBACK_CATEGORY_GROUP_ENABLED_FLAGS as i32))
        != 0;
    if tracing_enabled || V8_FLAGS.turbo_stats.to_value() || V8_FLAGS.turbo_stats_nvp.to_value() {
        let p = Malloced::operator_new(size_of::<TurbofanPipelineStatistics>()).cast::<TurbofanPipelineStatistics>();
        p.construct(info, isolate.get_turbo_statistics(), zone_stats);
        pipeline_statistics = p;
        pipeline_statistics.begin_phase_kind(c"V8.TFInitializing".p());
    }
    if info.trace_turbo_json() {
        rt::object!(json_of = TurboJsonFile::construct(info, ios_base::TRUNC));
        print_str(json_of.cast(), c"{\"function\" : ".p());
        json_print_function_source(
            json_of.cast(),
            -1,
            info.get_debug_name(),
            script,
            isolate,
            DirectHandle::from_handle(info.shared_info()),
            false,
        );
        print_str(json_of.cast(), c",\n\"phases\":[".p());
    }
    pipeline_statistics
}

pub static TRACE_EVENT_UNIQUE_ATOMIC415: rt::Global<isize> = rt::Global::new(0);

#[cfg(not(feature = "libv8.so"))]
pub unsafe fn create_pipeline_statistics_wasm_compilation_data(
    compilation_data: Ptr<WasmCompilationData>,
    wasm_module: Ptr<WasmModule>,
    info: Ptr<OptimizedCompilationInfo>,
    zone_stats: Ptr<ZoneStats>,
) -> Ptr<TurbofanPipelineStatistics> {
    let mut pipeline_statistics: Ptr<TurbofanPipelineStatistics> = Ptr::null();
    let mut trace_event_unique_category_group_enabled =
        Ptr::new(acquire_load_isize(TRACE_EVENT_UNIQUE_ATOMIC440.p().raw()) as usize as *mut u8);
    if trace_event_unique_category_group_enabled.is_null() {
        trace_event_unique_category_group_enabled = TraceEventHelper::get_tracing_controller()
            .dyn_get_category_group_enabled(c"disabled-by-default-v8.wasm.turbofan".p());
        release_store_isize(
            TRACE_EVENT_UNIQUE_ATOMIC440.p().raw(),
            trace_event_unique_category_group_enabled.raw() as usize as isize,
        );
    }
    let tracing_enabled = (relaxed_load_i8(trace_event_unique_category_group_enabled.raw() as *const i8) as i32
        & (ENABLED_FOR_RECORDING_CATEGORY_GROUP_ENABLED_FLAGS as i32
            | ENABLED_FOR_EVENT_CALLBACK_CATEGORY_GROUP_ENABLED_FLAGS as i32))
        != 0;
    if tracing_enabled || V8_FLAGS.turbo_stats_wasm.to_value() {
        let p = Malloced::operator_new(size_of::<TurbofanPipelineStatistics>()).cast::<TurbofanPipelineStatistics>();
        p.construct(info, get_wasm_engine().get_or_create_turbo_statistics(), zone_stats);
        pipeline_statistics = p;
        pipeline_statistics.begin_phase_kind(c"V8.WasmInitializing".p());
    }
    if info.trace_turbo_json() {
        rt::object!(json_of = TurboJsonFile::construct(info, ios_base::TRUNC));
        rt::scoped!(UniquePtrArray<DefaultDeleteArray<[i8; 0]>, i8>, function_name = info.get_debug_name());
        print_str(
            print_str(print_str(json_of.cast(), c"{\"function\":\"".p()), function_name.get()),
            c"\", \"source\":\"".p(),
        );
        rt::object!(disassembly = ostringstream::construct());
        rt::scoped!(vector<u32, allocator<u32>>, source_positions = vector::<u32, allocator<u32>>::new());
        let function_bytes = Vector::with_data(compilation_data.func_body.start, compilation_data.body_size());
        let mut module_bytes = Vector::<u8>::with_data(Ptr::null(), 0);
        let maybe_wire_bytes = compilation_data.wire_bytes_storage.get_module_bytes();
        if maybe_wire_bytes.to_bool_2() {
            module_bytes = maybe_wire_bytes.arrow_mut_2().module_bytes();
        }
        disassemble_function_u8(
            wasm_module,
            compilation_data.func_index,
            function_bytes,
            module_bytes,
            compilation_data.func_body.offset,
            disassembly.cast(),
            source_positions.p(),
        );
        {
            rt::object!(string, mut range = disassembly.str());
            for c in rt::each(range.begin_mut().__i, range.end_mut().__i) {
                print_as_escaped_uc16_for_json(json_of.cast(), Ptr::to(&mut AsEscapedUC16ForJSON::new(*c as u16)));
            }
        }
        print_str(json_of.cast(), c"\",\n\"sourceLineToBytecodePosition\" : [".p());
        let mut insert_comma = false;
        for val in rt::values(source_positions.begin_mut().__i, source_positions.end_mut().__i) {
            if insert_comma {
                print_str(json_of.cast(), c", ".p());
            }
            json_of.cast::<ostream>().shl_u32(val);
            insert_comma = true;
        }
        print_str(json_of.cast(), c"],\n\"phases\":[".p());
    }
    pipeline_statistics
}

pub static TRACE_EVENT_UNIQUE_ATOMIC440: rt::Global<isize> = rt::Global::new(0);

pub unsafe fn generate_code_from_turboshaft_graph(
    linkage: Ptr<Linkage>,
    turboshaft_pipeline: Ptr<pipelines::Pipeline>,
    turbofan_pipeline: Ptr<PipelineImpl>,
    mut osr_helper: shared_ptr<OsrHelper>,
) -> bool {
    let _osr_helper = rt::guard(osr_helper.p());
    let turboshaft_data = turboshaft_pipeline.data();
    turboshaft_data.initialize_codegen_component(shared_ptr::new_copy(osr_helper), Ptr::null());
    rt::scoped!(ClearComponentsOnFailureScope, clear_on_failure = ClearComponentsOnFailureScope::new(turboshaft_data));
    // Run Turboshaft instruction selection.
    if !turboshaft_pipeline.prepare_for_instruction_selection(Ptr::null()) {
        return false;
    }
    if !turboshaft_pipeline.select_instructions(linkage) {
        return false;
    }
    // We can release the graph now.
    turboshaft_data.clear_graph_component();
    if !turboshaft_pipeline.allocate_registers(linkage.get_incoming_descriptor()) {
        return false;
    }
    if !turboshaft_pipeline.assemble_code(linkage) {
        return false;
    }
    let dependencies = turboshaft_data.depedencies();
    if !dependencies.is_null() {
        dependencies.prepare_for_commit();
    }
    clear_on_failure.mark_succeeded();
    true
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PipelineCompilationJob {
    pub base: TurbofanCompilationJob,
    pub zone: OptionalZone,
    pub zone_stats: ZoneStats,
    pub compilation_info: OptimizedCompilationInfo,
    pub pipeline_statistics: unique_ptr<TurbofanPipelineStatistics, default_delete<TurbofanPipelineStatistics>>,
    /// From prepare_job, for execute_job.
    pub specialization_context: Maybe<OuterContext>,
    pub native_context: Handle_2<NativeContext>,
    /// Only exists from execute_job on. Creating the zones, the operators' builders
    /// and the heap broker takes longer than all else that has to happen before
    /// the job can be queued, and it doesn't need the main thread.
    pub state: OptionalPipelineState,
}

rt::derives!(PipelineCompilationJob, base: TurbofanCompilationJob);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PipelineState {
    pub data: TFPipelineData,
    pub turboshaft_data: PipelineData,
    pub pipeline: PipelineImpl,
    pub linkage: Ptr<Linkage>,
}

impl PipelineState {
    #[inline]
    pub unsafe fn construct(
        &self,
        isolate: Ptr<Isolate>,
        compilation_info: Ptr<OptimizedCompilationInfo>,
        zone_stats: Ptr<ZoneStats>,
        pipeline_statistics: Ptr<TurbofanPipelineStatistics>,
    ) {
        self.data.construct(zone_stats, isolate, compilation_info, pipeline_statistics);
        self.turboshaft_data.construct(
            zone_stats,
            TurboshaftPipelineKind::JS,
            isolate,
            compilation_info,
            Ptr::to(&mut AssemblerOptions::default(isolate)),
            NO_SOURCE_POSITION,
        );
        self.m().pipeline = PipelineImpl::new(self.data.p());
        self.m().linkage = Ptr::null();
        self.turboshaft_data.set_pipeline_statistics(pipeline_statistics);
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.turboshaft_data.destroy();
        self.data.destroy();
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
    pub dispose_on_main_thread: unsafe fn(*mut PipelineCompilationJob),
}

pub static PIPELINE_COMPILATION_JOB_VTABLE: rt::Const<(rt::VTable<PipelineCompilationJobVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: PipelineCompilationJobVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            prepare_job_impl: |p0, p1| unsafe { (*p0).prepare_job_impl(Ptr::new(p1)) as u32 },
            execute_job_impl: |p0, p1, p2| unsafe { (*p0).execute_job_impl(Ptr::new(p1), Ptr::new(p2)) as u32 },
            finalize_job_impl: |p0, p1| unsafe { (*p0).finalize_job_impl(Ptr::new(p1)) as u32 },
            finalize_order: |p0| unsafe { Ptr::new(p0 as *mut TurbofanCompilationJob).finalize_order() },
            dispose_on_main_thread: |p0| unsafe { (*p0).dispose_on_main_thread() },
        },
    },));

impl PipelineCompilationJob {
    pub unsafe fn construct(
        &self,
        isolate: Ptr<Isolate>,
        shared_info: Handle_2<SharedFunctionInfo>,
        function: Handle_2<JSFunction>,
        osr_offset: BytecodeOffset,
        code_kind: CodeKind,
    ) {
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(PIPELINE_COMPILATION_JOB_VTABLE));
        TurbofanCompilationJob::construct(
            self,
            isolate,
            self.compilation_info.p(),
            CompilationJobState::ReadyToPrepare,
        );
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(PIPELINE_COMPILATION_JOB_VTABLE));
        self.zone.construct_with_in_place_t::<30>(
            IN_PLACE,
            isolate.allocator(),
            PIPELINE_COMPILATION_JOB_ZONE_NAME.p(),
        );
        self.zone_stats.construct(isolate.allocator());
        self.compilation_info.construct_with_zone_and_osr_offset(
            self.zone.deref_mut_2(),
            isolate,
            shared_info,
            function,
            code_kind,
            osr_offset,
        );
        self.m().pipeline_statistics = unique_ptr::<
            TurbofanPipelineStatistics,
            default_delete<TurbofanPipelineStatistics>,
        >::with_ptr(create_pipeline_statistics(
            direct_handle_tagged(cast::<Script, HeapObject, _, Tagged<Script>>(shared_info.script()), isolate),
            self.compilation_info(),
            isolate,
            self.zone_stats.p(),
        ));
        self.m().specialization_context = nothing::<OuterContext>();
        self.m().native_context = Handle_2::<NativeContext>::new();
        self.state.construct();
    }

    #[inline(always)]
    pub unsafe fn delete(&self) { ((*self.p().cast::<Ptr<PipelineCompilationJobVtable>>()).delete)(self.p().raw()) }

    pub unsafe fn destroy(&self) {
        self.state.destroy();
        self.pipeline_statistics.destroy::<(), (), (), ()>();
        self.compilation_info.destroy();
        self.zone_stats.destroy();
        self.zone.destroy();
        TurbofanCompilationJob::destroy(self);
    }

    pub unsafe fn dispose_on_main_thread(&self) {
        // The last phase has to end on the thread that began it.
        self.pipeline_statistics.reset::<(), (), (), ()>(Ptr::null());
        TurbofanCompilationJob::dispose_on_main_thread(self);
    }
}

pub unsafe fn trace_schedule(
    info: Ptr<OptimizedCompilationInfo>,
    data: Ptr<TFPipelineData>,
    schedule: Ptr<Schedule>,
    phase_name: Ptr<i8>,
) {
    if info.trace_turbo_json() {
        rt::object!(scope = UnparkedScopeIfNeeded::construct(data.broker(), true));
        rt::object!(json_of = TurboJsonFile::construct(info, ios_base::APP));
        print_str(
            print_str(
                print_str(print_str(json_of.cast(), c"{\"name\":\"".p()), phase_name),
                c"\",\"type\":\"schedule\"".p(),
            ),
            c",\"data\":\"".p(),
        );
        rt::object!(schedule_stream = stringstream::construct());
        print_schedule(schedule_stream.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(), schedule);
        rt::object!(string, mut schedule_string = schedule_stream.str());
        for c in rt::each(schedule_string.begin_mut().__i, schedule_string.end_mut().__i) {
            print_as_escaped_uc16_for_json(json_of.cast(), Ptr::to(&mut AsEscapedUC16ForJSON::new(*c as u16)));
        }
        print_str(json_of.cast(), c"\"},\n".p());
    }
    if info.trace_turbo_graph() || V8_FLAGS.trace_turbo_scheduler.to_value() {
        rt::object!(scope = UnparkedScopeIfNeeded::construct(data.broker(), true));
        rt::object!(tracing_scope = StreamScope::construct(data.get_code_tracer()));
        print_schedule(
            print_str(print_str(print_str(tracing_scope.stream(), c"----- ".p()), phase_name), c" -----\n".p()),
            schedule,
        );
    }
}

/// Print the code after compiling it.
pub unsafe fn print_code(isolate: Ptr<Isolate>, code: DirectHandle<Code>, info: Ptr<OptimizedCompilationInfo>) {
    if V8_FLAGS.print_opt_source.to_value() && info.is_optimizing() {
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
pub unsafe fn check_no_deprecated_maps(maps: Vector<Handle_2<Map>>) -> bool {
    for at_1 in rt::each(maps.begin(), maps.end()) {
        let map = <DirectHandle<Map>>::from_handle(*at_1);
        if map.is_deprecated() {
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
    pub data: Ptr<TFPipelineData>,
    pub turboshaft_data: Ptr<PipelineData>,
    pub current_broker: CurrentHeapBrokerScope,
}

impl PipelineJobScope {
    #[inline]
    pub unsafe fn new(data: Ptr<TFPipelineData>, stats: Ptr<RuntimeCallStats>) -> Self {
        let this = Self {
            high_throughput_scope: HighAllocationThroughputScope::new(V8::get_current_platform()),
            data,
            turboshaft_data: Ptr::null(),
            current_broker: rt::room!(CurrentHeapBrokerScope),
        };
        _ = CurrentHeapBrokerScope::new(this.data.broker());
        this.data.set_runtime_call_stats(stats);
        this
    }

    #[inline]
    pub unsafe fn with_turboshaft_data(turboshaft_data: Ptr<PipelineData>, stats: Ptr<RuntimeCallStats>) -> Self {
        let this = Self {
            high_throughput_scope: HighAllocationThroughputScope::new(V8::get_current_platform()),
            data: Ptr::null(),
            turboshaft_data,
            current_broker: rt::room!(CurrentHeapBrokerScope),
        };
        _ = CurrentHeapBrokerScope::new(this.turboshaft_data.broker());
        this.turboshaft_data.set_runtime_call_stats(stats);
        this
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        if !self.data.is_null() {
            self.data.set_runtime_call_stats(Ptr::null());
        }
        if !self.turboshaft_data.is_null() {
            self.turboshaft_data.set_runtime_call_stats(Ptr::null());
        }
        self.high_throughput_scope.destroy();
    }
}

impl rt::Destroy for PipelineJobScope {
    #[inline(always)]
    unsafe fn destroy(this: *mut PipelineJobScope) { PipelineJobScope::destroy(&*this) }
}

/// Has to be called on the main thread, which also creates the CodeTracer here
/// if it's needed. Background threads would race to do that.
pub unsafe fn trace_begin_compilation(info: Ptr<OptimizedCompilationInfo>, isolate: Ptr<Isolate>) {
    if info.trace_turbo_json() || info.trace_turbo_graph() {
        rt::object!(tracing_scope = StreamScope::construct(isolate.get_code_tracer()));
        print_str(
            print_str(
                print_str(
                    print_str(tracing_scope.stream(), c"---------------------------------------------------\n".p()),
                    c"Begin compiling method ".p(),
                ),
                rt::scoped(info.get_debug_name()).0.get(),
            ),
            c" using TurboFan".p(),
        )
        .shl(Some(endl_plain));
    }
    if info.trace_turbo_json() {
        rt::object!(tcf = TurboCfgFile::construct(isolate));
        print_as_c1_v_compilation(tcf.cast(), Ptr::to(&mut AsC1VCompilation::new(info)));
    }
}

impl PipelineCompilationJob {
    pub unsafe fn prepare_job_impl(&self, isolate: Ptr<Isolate>) -> CompilationJobStatus {
        self.compilation_info().set_debug_name(Ptr::to(
            &mut rt::scoped(string::with_value(
                rt::scoped(self.compilation_info().get_debug_name()).0.get(),
                rt::zeroed!(allocator<i8>),
            ))
            .0,
        ));
        if self.compilation_info().bytecode_array().length() > V8_FLAGS.max_optimized_bytecode_size.to_value() {
            return self.abort_optimization(BailoutReason::FunctionTooBig);
        }
        // TODO(victorgomes): We can remove this compilation option. This should
        // always be true.
        self.compilation_info().set_bailout_on_uninitialized();
        if V8_FLAGS.turbo_loop_peeling.to_value() {
            self.compilation_info().set_loop_peeling();
        }
        if V8_FLAGS.turbo_inlining.to_value() {
            self.compilation_info().set_inlining();
        }
        if V8_FLAGS.turbo_allocation_folding.to_value() {
            self.compilation_info().set_allocation_folding();
        }
        // Determine whether to specialize the code for the function's context.
        // We can't do this in the case of OSR, because we want to cache the
        // generated code on the native context keyed on SharedFunctionInfo.
        // TODO(mythria): Check if it is better to key the OSR cache on JSFunction and
        // allow context specialization for OSR code.
        if !self.compilation_info().shared_info().function_context_independent_compiled()
            && self.compilation_info().closure().raw_feedback_cell().map().base.base.eq(ReadOnlyRoots::from_isolate(
                isolate,
            )
            .one_closure_cell_map()
            .base
            .base
            .base)
            && !self.compilation_info().is_osr()
        {
            self.compilation_info().set_function_context_specializing();
        }
        if self.compilation_info().source_positions() {
            SharedFunctionInfo::ensure_source_positions_available(
                isolate,
                DirectHandle::from_handle(self.compilation_info().shared_info()),
            );
        }
        self.m().specialization_context = choose_specialization_context(self.compilation_info(), isolate);
        self.m().native_context =
            self.compilation_info().canonical_handle(self.compilation_info().native_context(), isolate);
        trace_begin_compilation(self.compilation_info(), isolate);
        // The broker looks the roots up in a map that belongs to the isolate.
        // Background threads would race to create it.
        rt::local!(ensure_root_index_map_exists = RootIndexMap::construct(isolate));
        // The broker must not take objects from before this job for uninitialized
        // ones.
        isolate.heap_mut().publish_main_thread_pending_allocations();
        // The next phases might run on another thread.
        if self.pipeline_statistics.to_bool() {
            self.pipeline_statistics.end_phase_kind();
        }
        CompilationJobStatus::SUCCEEDED
    }

    pub unsafe fn execute_job_impl(
        &self,
        stats: Ptr<RuntimeCallStats>,
        local_isolate: Ptr<LocalIsolate>,
    ) -> CompilationJobStatus {
        if self.pipeline_statistics.to_bool() {
            self.pipeline_statistics.begin_phase_kind(c"V8.TFInitializing".p());
        }
        self.state.emplace_2::<_, _, _, _, Isolate, ZoneStats, TurbofanPipelineStatistics>(
            Ptr::to(&mut self.isolate()),
            Ptr::to(&mut self.compilation_info()),
            Ptr::to(&mut self.zone_stats.p()),
            Ptr::to(&mut self.pipeline_statistics.get()),
        );
        let status: CompilationJobStatus = 'at_once: {
            // Ensure that the RuntimeCallStats table is only available during execution
            // and not during finalization as that might be on a different thread.
            let _scope = rt::scoped(PipelineJobScope::new(self.state.arrow_mut().data.p(), stats));
            let _local_isolate_scope = rt::scoped(LocalIsolateScope::new(
                self.state.arrow_mut().data.broker(),
                self.state.arrow_mut().data.info(),
                local_isolate,
            ));
            if !self.state.arrow_mut().pipeline.initialize_heap_broker(self.native_context) {
                break 'at_once self.abort_optimization(BailoutReason::Cancelled);
            }
            {
                rt::object!(unparked_scope = UnparkedScopeIfNeeded::construct_with_local_isolate(local_isolate, true));
                self.state.arrow_mut().data.set_specialization_context(self.specialization_context);
                self.state
                    .arrow_mut()
                    .data
                    .set_start_source_position(self.compilation_info().shared_info().start_position());
                self.state.arrow_mut().m().linkage = self.compilation_info().zone().make(Linkage::new(
                    Linkage::compute_incoming(self.compilation_info().zone(), self.compilation_info()),
                ));
                if self.compilation_info().is_osr() {
                    self.state.arrow_mut().data.initialize_osr_helper();
                }
            }
            self.state.arrow_mut().turboshaft_data.initialize_broker_and_dependencies(
                self.state.arrow_mut().data.broker_ptr(),
                self.state.arrow_mut().data.dependencies(),
            );
            rt::scoped!(
                pipelines::Pipeline,
                turboshaft_pipeline = pipelines::Pipeline::new(
                    self.state.arrow_mut().turboshaft_data.p(),
                    self.state.arrow_mut().linkage
                )
            );
            if V8_FLAGS.turbolev.to_value() {
                if !turboshaft_pipeline.create_graph_with_maglev(self.state.arrow_mut().linkage) {
                    break 'at_once self.abort_optimization(BailoutReason::TurbofanGraphBuildingFailed);
                }
            } else {
                if !self.state.arrow_mut().pipeline.create_graph(self.state.arrow_mut().linkage) {
                    break 'at_once self.abort_optimization(BailoutReason::TurbofanGraphBuildingFailed);
                }
                // We selectively Unpark inside optimize_turbofan_graph.
                if !self.state.arrow_mut().pipeline.optimize_turbofan_graph(self.state.arrow_mut().linkage) {
                    break 'at_once CompilationJobStatus::FAILED;
                }
                // We convert the turbofan graph to turboshaft.
                if !turboshaft_pipeline
                    .create_graph_from_turbofan(self.state.arrow_mut().data.p(), self.state.arrow_mut().linkage)
                {
                    self.state.arrow_mut().data.end_phase_kind();
                    break 'at_once CompilationJobStatus::FAILED;
                }
            }
            if !turboshaft_pipeline.optimize_turboshaft_graph(self.state.arrow_mut().linkage) {
                break 'at_once CompilationJobStatus::FAILED;
            }
            let success = generate_code_from_turboshaft_graph(
                self.state.arrow_mut().linkage,
                turboshaft_pipeline.p(),
                self.state.arrow_mut().pipeline.p(),
                self.state.arrow_mut().data.osr_helper_ptr(),
            );
            if success { CompilationJobStatus::SUCCEEDED } else { CompilationJobStatus::FAILED }
        };
        if !matches!(status, CompilationJobStatus::SUCCEEDED) {
            {
                rt::object!(unparked_scope = UnparkedScopeIfNeeded::construct_with_local_isolate(local_isolate, true));
                self.state
                    .arrow_mut()
                    .data
                    .broker()
                    .detach_canonical_handles_optimized_compilation_info(self.compilation_info());
            }
            self.cleanup_after_failed_execute();
        }
        status
    }

    pub unsafe fn cleanup_after_failed_execute(&self) {
        // Failed jobs sit in OptimizingCompileDispatcher's output queue until the
        // main thread drains them, and finalize_job_impl is never called on them.
        // Destroy all execution pipeline state (including JSHeapBroker and
        // TurbofanPipelineStatistics, which reference zone) before resetting zone.
        __optional_destruct_base::<PipelineState>::reset_pipeline_state(&self.state.base);
        self.pipeline_statistics.reset::<(), (), (), ()>(Ptr::null());
        self.compilation_info.reset_zone();
        __optional_destruct_base::<Zone>::reset_zone(&self.zone.base);
    }

    pub unsafe fn finalize_job_impl(&self, isolate: Ptr<Isolate>) -> CompilationJobStatus {
        // Ensure that the RuntimeCallStats table of main thread is available for
        // phases happening during prepare_job.
        let _scope =
            rt::scoped(PipelineJobScope::new(self.state.arrow_mut().data.p(), isolate.counters().runtime_call_stats()));
        let mut code = Handle_2::<Code>::new();
        rt::scoped!(
            pipelines::Pipeline,
            turboshaft_pipeline =
                pipelines::Pipeline::new_no_linkage(self.state.arrow_mut().turboshaft_data.p(), NO_LINKAGE)
        );
        let maybe_code = turboshaft_pipeline.finalize_code(true);
        if !maybe_code.to_handle(code.p()) {
            if matches!(self.compilation_info().bailout_reason(), BailoutReason::NoReason) {
                return self.abort_optimization(BailoutReason::TurbofanCodeGenerationFailed);
            }
            return CompilationJobStatus::FAILED;
        }
        let context = <DirectHandle<NativeContext>>::with_object(self.compilation_info().native_context(), isolate);
        if context.is_detached() {
            return self.abort_optimization(BailoutReason::DetachedNativeContext);
        }
        let code_generator = self.state.arrow_mut().turboshaft_data.code_generator();
        rt::dcheck!(!code_generator.is_null());
        rt::dcheck!(code_generator.has_background_code());
        let maps = code_generator.retained_maps();
        if !check_no_deprecated_maps(maps) {
            return self.retry_optimization(BailoutReason::ConcurrentMapDeprecation);
        }
        if !turboshaft_pipeline.commit_dependencies(code) {
            return self.retry_optimization(BailoutReason::BailedOutDueToDependencyChange);
        }
        self.compilation_info().set_code(code);
        self.register_weak_objects_in_optimized_code(isolate, context, DirectHandle::from_handle(code), maps);
        CompilationJobStatus::SUCCEEDED
    }
}

impl PipelineImpl {
    /// Helpers for executing pipeline phases.
    pub unsafe fn run_compute_schedule_phase(&self) -> bool {
        rt::object!(scope = PipelineRunScope::construct(self.data, ComputeSchedulePhase::phase_name()));
        let phase = rt::room!(ComputeSchedulePhase);
        synchronization_point!(ComputeSchedulePhase::synchronization_point_name());
        phase.run(self.data, scope.zone());
        !self.info().was_cancelled()
    }

    pub unsafe fn run_early_graph_trimming_phase(&self) -> bool {
        rt::object!(scope = PipelineRunScope::construct(self.data, EarlyGraphTrimmingPhase::phase_name()));
        let phase = rt::room!(EarlyGraphTrimmingPhase);
        synchronization_point!(EarlyGraphTrimmingPhase::synchronization_point_name());
        phase.run(self.data, scope.zone());
        !self.info().was_cancelled()
    }

    pub unsafe fn run_early_optimization_phase(&self) -> bool {
        rt::object!(scope = PipelineRunScope::construct(self.data, EarlyOptimizationPhase::phase_name()));
        let phase = rt::room!(EarlyOptimizationPhase);
        synchronization_point!(EarlyOptimizationPhase::synchronization_point_name());
        phase.run(self.data, scope.zone());
        !self.info().was_cancelled()
    }

    pub unsafe fn run_escape_analysis_phase(&self) -> bool {
        rt::object!(scope = PipelineRunScope::construct(self.data, EscapeAnalysisPhase::phase_name()));
        let phase = rt::room!(EscapeAnalysisPhase);
        synchronization_point!(EscapeAnalysisPhase::synchronization_point_name());
        phase.run(self.data, scope.zone());
        !self.info().was_cancelled()
    }

    pub unsafe fn run_generic_lowering_phase(&self) -> bool {
        rt::object!(scope = PipelineRunScope::construct(self.data, GenericLoweringPhase::phase_name()));
        let phase = rt::room!(GenericLoweringPhase);
        synchronization_point!(GenericLoweringPhase::synchronization_point_name());
        phase.run(self.data, scope.zone());
        !self.info().was_cancelled()
    }

    pub unsafe fn run_graph_builder_phase(&self, args: Ptr<Ptr<Linkage>>) -> bool {
        rt::object!(scope = PipelineRunScope::construct(self.data, GraphBuilderPhase::phase_name()));
        let phase = rt::room!(GraphBuilderPhase);
        synchronization_point!(GraphBuilderPhase::synchronization_point_name());
        phase.run(self.data, scope.zone(), *args);
        !self.info().was_cancelled()
    }

    pub unsafe fn run_heap_broker_initialization_phase(&self, args: Ptr<Handle_2<NativeContext>>) -> bool {
        rt::object!(scope = PipelineRunScope::construct(self.data, HeapBrokerInitializationPhase::phase_name()));
        let phase = rt::room!(HeapBrokerInitializationPhase);
        synchronization_point!(HeapBrokerInitializationPhase::synchronization_point_name());
        phase.run(self.data, scope.zone(), *args);
        !self.info().was_cancelled()
    }

    pub unsafe fn run_inlining_phase(&self) -> bool {
        rt::object!(scope = PipelineRunScope::construct(self.data, InliningPhase::phase_name()));
        let phase = rt::room!(InliningPhase);
        synchronization_point!(InliningPhase::synchronization_point_name());
        phase.run(self.data, scope.zone());
        !self.info().was_cancelled()
    }

    pub unsafe fn run_js_wasm_inlining_phase(&self) -> bool {
        rt::object!(scope = PipelineRunScope::construct(self.data, JSWasmInliningPhase::phase_name()));
        let phase = rt::room!(JSWasmInliningPhase);
        synchronization_point!(JSWasmInliningPhase::synchronization_point_name());
        phase.run(self.data, scope.zone());
        !self.info().was_cancelled()
    }

    pub unsafe fn run_js_wasm_lowering_phase(&self) -> bool {
        rt::object!(scope = PipelineRunScope::construct(self.data, JSWasmLoweringPhase::phase_name()));
        let phase = rt::room!(JSWasmLoweringPhase);
        synchronization_point!(JSWasmLoweringPhase::synchronization_point_name());
        phase.run(self.data, scope.zone());
        !self.info().was_cancelled()
    }

    pub unsafe fn run_load_elimination_phase(&self) -> bool {
        rt::object!(scope = PipelineRunScope::construct(self.data, LoadEliminationPhase::phase_name()));
        let phase = rt::room!(LoadEliminationPhase);
        synchronization_point!(LoadEliminationPhase::synchronization_point_name());
        phase.run(self.data, scope.zone());
        !self.info().was_cancelled()
    }

    pub unsafe fn run_loop_exit_elimination_phase(&self) -> bool {
        rt::object!(scope = PipelineRunScope::construct(self.data, LoopExitEliminationPhase::phase_name()));
        let phase = rt::room!(LoopExitEliminationPhase);
        synchronization_point!(LoopExitEliminationPhase::synchronization_point_name());
        phase.run(self.data, scope.zone());
        !self.info().was_cancelled()
    }

    pub unsafe fn run_loop_peeling_phase(&self) -> bool {
        rt::object!(scope = PipelineRunScope::construct(self.data, LoopPeelingPhase::phase_name()));
        let phase = rt::room!(LoopPeelingPhase);
        synchronization_point!(LoopPeelingPhase::synchronization_point_name());
        phase.run(self.data, scope.zone());
        !self.info().was_cancelled()
    }

    pub unsafe fn run_print_graph_phase_i8(&self, args: Ptr<[i8; 17]>) -> bool {
        rt::object!(scope = PipelineRunScope::construct(self.data, PrintGraphPhase::phase_name()));
        let phase = rt::room!(PrintGraphPhase);
        synchronization_point!(PrintGraphPhase::synchronization_point_name());
        phase.run(self.data, scope.zone(), args.cast());
        !self.info().was_cancelled()
    }

    pub unsafe fn run_print_graph_phase_str(&self, args: Ptr<Ptr<i8>>) -> bool {
        rt::object!(scope = PipelineRunScope::construct(self.data, PrintGraphPhase::phase_name()));
        let phase = rt::room!(PrintGraphPhase);
        synchronization_point!(PrintGraphPhase::synchronization_point_name());
        phase.run(self.data, scope.zone(), *args);
        !self.info().was_cancelled()
    }

    pub unsafe fn run_simplified_lowering_phase(&self, args: Ptr<Ptr<Linkage>>) -> bool {
        rt::object!(scope = PipelineRunScope::construct(self.data, SimplifiedLoweringPhase::phase_name()));
        let phase = rt::room!(SimplifiedLoweringPhase);
        synchronization_point!(SimplifiedLoweringPhase::synchronization_point_name());
        phase.run(self.data, scope.zone(), *args);
        !self.info().was_cancelled()
    }

    pub unsafe fn run_type_assertions_phase(&self) -> bool {
        rt::object!(scope = PipelineRunScope::construct(self.data, TypeAssertionsPhase::phase_name()));
        let phase = rt::room!(TypeAssertionsPhase);
        synchronization_point!(TypeAssertionsPhase::synchronization_point_name());
        phase.run(self.data, scope.zone());
        !self.info().was_cancelled()
    }

    pub unsafe fn run_typed_lowering_phase(&self) -> bool {
        rt::object!(scope = PipelineRunScope::construct(self.data, TypedLoweringPhase::phase_name()));
        let phase = rt::room!(TypedLoweringPhase);
        synchronization_point!(TypedLoweringPhase::synchronization_point_name());
        phase.run(self.data, scope.zone());
        !self.info().was_cancelled()
    }

    pub unsafe fn run_typer_phase(&self, args: Ptr<Ptr<Typer>>) -> bool {
        rt::object!(scope = PipelineRunScope::construct(self.data, TyperPhase::phase_name()));
        let phase = rt::room!(TyperPhase);
        synchronization_point!(TyperPhase::synchronization_point_name());
        phase.run(self.data, scope.zone(), *args);
        !self.info().was_cancelled()
    }

    pub unsafe fn run_verify_graph_phase(&self, args: Ptr<bool>) -> bool {
        rt::object!(scope = PipelineRunScope::construct(self.data, VerifyGraphPhase::phase_name()));
        let phase = rt::room!(VerifyGraphPhase);
        synchronization_point!(VerifyGraphPhase::synchronization_point_name());
        phase.run(self.data, scope.zone(), *args, false);
        !self.info().was_cancelled()
    }

    pub unsafe fn run_wasm_gc_optimization_phase(&self, args: Ptr<Ptr<WasmModule>>, args_2: Ptr<Ptr<JSGraph>>) -> bool {
        rt::object!(scope = PipelineRunScope::construct(self.data, WasmGCOptimizationPhase::phase_name()));
        let phase = rt::room!(WasmGCOptimizationPhase);
        synchronization_point!(WasmGCOptimizationPhase::synchronization_point_name());
        phase.run(self.data, scope.zone(), *args, (*args_2).cast());
        !self.info().was_cancelled()
    }

    pub unsafe fn run_wasm_optimization_phase(
        &self,
        args: Ptr<SignallingNanPropagation>,
        args_2: Ptr<WasmDetectedFeatures>,
    ) -> bool {
        rt::object!(scope = PipelineRunScope::construct(self.data, WasmOptimizationPhase::phase_name()));
        let phase = rt::room!(WasmOptimizationPhase);
        synchronization_point!(WasmOptimizationPhase::synchronization_point_name());
        phase.run(self.data, scope.zone(), *args, *args_2);
        !self.info().was_cancelled()
    }

    pub unsafe fn run_wasm_typing_phase(&self, args: Ptr<i32>) -> bool {
        rt::object!(scope = PipelineRunScope::construct(self.data, WasmTypingPhase::phase_name()));
        let phase = rt::room!(WasmTypingPhase);
        synchronization_point!(WasmTypingPhase::synchronization_point_name());
        phase.run(self.data, scope.zone(), *args as u32);
        !self.info().was_cancelled()
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GraphBuilderPhase {
    pub _empty: u8,
}

impl GraphBuilderPhase {
    #[inline]
    pub unsafe fn phase_name() -> Ptr<i8> { c"V8.TFBytecodeGraphBuilder".p() }

    #[inline]
    pub unsafe fn synchronization_point_name() -> string_view { string_view::of(c"TurbofanBytecodeGraphBuilder") }

    #[inline]
    pub unsafe fn run(&self, data: Ptr<TFPipelineData>, temp_zone: Ptr<Zone>, linkage: Ptr<Linkage>) {
        let flags = BytecodeGraphBuilderFlags::new();
        if data.info().analyze_environment_liveness() {
            flags.bitor_assign(bytecode_graph_builder_flag::ANALYZE_ENVIRONMENT_LIVENESS);
        }
        if data.info().bailout_on_uninitialized() {
            flags.bitor_assign(bytecode_graph_builder_flag::BAILOUT_ON_UNINITIALIZED);
        }
        let broker = data.broker();
        rt::object!(scope = UnparkedScopeIfNeeded::construct(broker, true));
        let sfi_ref = make_ref_handle::<_, SharedFunctionInfoRef>(broker, data.info().shared_info());
        let feedback_cell_ref =
            make_ref::<FeedbackCell, _, FeedbackCellRef>(broker, data.info().closure().raw_feedback_cell());
        let bytecode = make_ref_handle::<_, BytecodeArrayRef>(broker, data.info().bytecode_array());
        let frequency = CallFrequency::with_value(1.0);
        build_graph_from_bytecode(
            broker,
            temp_zone,
            sfi_ref,
            bytecode,
            feedback_cell_ref,
            data.info().osr_offset(),
            data.jsgraph(),
            frequency.p(),
            data.source_positions(),
            data.node_origins(),
            SourcePosition::NOT_INLINED,
            data.info().code_kind(),
            flags,
            data.info().tick_counter(),
            Ptr::to(&mut ObserveNodeInfo::with_manager(data.observe_node_manager(), data.info().node_observer())),
        );
        // We need to be certain that the parameter count reported by our output
        // Code object matches what the code we compile expects. Otherwise, this
        // may lead to effectively signature mismatches during function calls. This
        // CHECK is a defense-in-depth measure to ensure this doesn't happen.
        let _cmp = cmp_eq_impl_i32_usize(
            StartNode::new(data.jsgraph().graph().start()).formal_parameter_count(),
            linkage.get_incoming_descriptor().parameter_slot_count(),
        );
        rt::check!(_cmp, v8_fatal, c"StartNode(data->jsgraph()->graph()->start()).FormalParameterCount() == linkage->GetIncomingDescriptor()->ParameterSlotCount()");
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InliningPhase {
    pub _empty: u8,
}

impl InliningPhase {
    #[inline]
    pub unsafe fn phase_name() -> Ptr<i8> { c"V8.TFInlining".p() }

    #[inline]
    pub unsafe fn synchronization_point_name() -> string_view { string_view::of(c"TurbofanInlining") }

    #[inline]
    pub unsafe fn run(&self, data: Ptr<TFPipelineData>, temp_zone: Ptr<Zone>) {
        let info = data.info();
        rt::object!(
            graph_reducer = GraphReducer::construct(
                temp_zone,
                data.graph(),
                info.tick_counter(),
                data.broker(),
                data.jsgraph().dead(),
                data.observe_node_manager()
            )
        );
        rt::local!(
            dead_code_elimination =
                DeadCodeElimination::construct(graph_reducer.cast(), data.graph(), data.common(), temp_zone)
        );
        rt::local!(checkpoint_elimination = CheckpointElimination::construct(graph_reducer.cast()));
        rt::local!(
            common_reducer = CommonOperatorReducer::construct(
                graph_reducer.cast(),
                data.graph(),
                data.broker(),
                data.common(),
                data.machine(),
                temp_zone,
                BranchSemantics::JS
            )
        );
        let call_reducer_flags =
            <Flags<JSCallReducerFlag, u32>>::from_flag_js_call_reducer_flag(JSCallReducerFlag::NoFlags);
        if data.info().bailout_on_uninitialized() {
            call_reducer_flags.bitor_assign(JSCallReducerFlag::BailoutOnUninitialized);
        }
        if data.info().inline_js_wasm_calls() && data.info().inlining() {
            call_reducer_flags.bitor_assign(JSCallReducerFlag::InlineJSToWasmCalls);
        }
        rt::object!(
            call_reducer = JSCallReducer::construct(
                graph_reducer.cast(),
                data.jsgraph(),
                data.broker(),
                temp_zone,
                call_reducer_flags
            )
        );
        let mut context_specialization = JSContextSpecialization::new(
            graph_reducer.cast(),
            data.jsgraph(),
            data.broker(),
            data.specialization_context(),
            if data.info().function_context_specializing() {
                MaybeHandle::<JSFunction>::from_handle(data.info().closure())
            } else {
                MaybeHandle::<JSFunction>::new()
            },
        );
        let flags = <Flags<JSNativeContextSpecializationFlag, u32>>::from_flag_js_native_context_specialization_flag(
            JSNativeContextSpecializationFlag::NoFlags,
        );
        if data.info().bailout_on_uninitialized() {
            flags.bitor_assign(JSNativeContextSpecializationFlag::BailoutOnUninitialized);
        }
        // Passing the OptimizedCompilationInfo's shared zone here as
        // JSNativeContextSpecialization allocates out-of-heap objects
        // that need to live until code generation.
        rt::object!(
            native_context_specialization = JSNativeContextSpecialization::construct(
                graph_reducer.cast(),
                data.jsgraph(),
                data.broker(),
                flags,
                temp_zone,
                info.zone()
            )
        );
        rt::object!(
            inlining = JSInliningHeuristic::construct(
                graph_reducer.cast(),
                temp_zone,
                data.info(),
                data.jsgraph(),
                data.broker(),
                data.source_positions(),
                data.node_origins(),
                JSInliningHeuristicMode::JSOnly,
                Ptr::null()
            )
        );
        rt::local!(
            intrinsic_lowering = JSIntrinsicLowering::construct(graph_reducer.cast(), data.jsgraph(), data.broker())
        );
        add_reducer(data, graph_reducer, dead_code_elimination.base.base.p());
        add_reducer(data, graph_reducer, checkpoint_elimination.base.base.p());
        add_reducer(data, graph_reducer, common_reducer.cast());
        add_reducer(data, graph_reducer, native_context_specialization.cast());
        add_reducer(data, graph_reducer, context_specialization.base.base.p());
        add_reducer(data, graph_reducer, intrinsic_lowering.base.base.p());
        add_reducer(data, graph_reducer, call_reducer.cast());
        if data.info().inlining() {
            add_reducer(data, graph_reducer, inlining.cast());
        }
        graph_reducer.reduce_graph();
        info.set_inlined_bytecode_size(inlining.total_inlined_bytecode_size() as u32);
        // Not forwarding this information to the TurboFan pipeline data here later
        // skips `JSWasmInliningPhase` if there are no JS-to-Wasm functions calls.
        if call_reducer.has_js_wasm_calls() {
            let native_module = call_reducer.wasm_native_module_for_inlining();
            rt::dcheck!(!native_module.is_null());
            data.set_wasm_native_module_for_inlining(native_module);
            // Enable source positions if not enabled yet. While JS only uses the
            // source position table for tracing, profiling, ..., wasm needs it at
            // compile time for keeping track of source locations for wasm traps.
            // Note: By not setting data->info()->set_source_positions(), even with
            // wasm inlining, source positions shouldn't be kept alive after
            // compilation is finished (if not for tracing, ...)
            if !data.source_positions().is_enabled() {
                data.source_positions().enable();
                data.source_positions().add_decorator();
            }
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSWasmInliningPhase {
    pub _empty: u8,
}

impl JSWasmInliningPhase {
    #[inline]
    pub unsafe fn phase_name() -> Ptr<i8> { c"V8.TFJSWasmInlining".p() }

    #[inline]
    pub unsafe fn synchronization_point_name() -> string_view { string_view::of(c"TurbofanJSWasmInlining") }

    #[inline]
    pub unsafe fn run(&self, data: Ptr<TFPipelineData>, temp_zone: Ptr<Zone>) {
        rt::dcheck!(data.has_js_wasm_calls());
        rt::dcheck!(!data.wasm_native_module_for_inlining().is_null());
        // Unpark the LocalHeap because JSInliner::reduce_js_wasm_call dereferences
        // `internal_function` and creates a canonical persistent handle for its
        // `implicit_arg`.
        rt::object!(scope = UnparkedScopeIfNeeded::construct(data.broker(), true));
        let info = data.info();
        rt::object!(
            graph_reducer = GraphReducer::construct(
                temp_zone,
                data.graph(),
                info.tick_counter(),
                data.broker(),
                data.jsgraph().dead(),
                Ptr::null()
            )
        );
        rt::local!(
            dead_code_elimination =
                DeadCodeElimination::construct(graph_reducer.cast(), data.graph(), data.common(), temp_zone)
        );
        rt::local!(
            common_reducer = CommonOperatorReducer::construct(
                graph_reducer.cast(),
                data.graph(),
                data.broker(),
                data.common(),
                data.machine(),
                temp_zone,
                BranchSemantics::Machine
            )
        );
        rt::object!(
            inlining = JSInliningHeuristic::construct(
                graph_reducer.cast(),
                temp_zone,
                data.info(),
                data.jsgraph(),
                data.broker(),
                data.source_positions(),
                data.node_origins(),
                JSInliningHeuristicMode::WasmFullInlining,
                data.wasm_native_module_for_inlining()
            )
        );
        add_reducer(data, graph_reducer, dead_code_elimination.base.base.p());
        add_reducer(data, graph_reducer, common_reducer.cast());
        add_reducer(data, graph_reducer, inlining.cast());
        graph_reducer.reduce_graph();
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSWasmLoweringPhase {
    pub _empty: u8,
}

impl JSWasmLoweringPhase {
    #[inline]
    pub unsafe fn phase_name() -> Ptr<i8> { c"V8.TFJSWasmLowering".p() }

    #[inline]
    pub unsafe fn synchronization_point_name() -> string_view { string_view::of(c"TurbofanJSWasmLowering") }

    #[inline]
    pub unsafe fn run(&self, data: Ptr<TFPipelineData>, temp_zone: Ptr<Zone>) {
        rt::dcheck!(data.has_js_wasm_calls());
        rt::dcheck!(!data.wasm_native_module_for_inlining().is_null());
        let info = data.info();
        rt::object!(
            graph_reducer = GraphReducer::construct(
                temp_zone,
                data.graph(),
                info.tick_counter(),
                data.broker(),
                data.jsgraph().dead(),
                Ptr::null()
            )
        );
        // The Wasm trap handler is not supported in JavaScript.
        let disable_trap_handler = true;
        rt::object!(
            lowering = WasmGCLowering::construct(
                graph_reducer.cast(),
                data.jsgraph().cast(),
                data.wasm_native_module_for_inlining().module(),
                disable_trap_handler,
                data.source_positions()
            )
        );
        add_reducer(data, graph_reducer, lowering.cast());
        graph_reducer.reduce_graph();
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EarlyGraphTrimmingPhase {
    pub _empty: u8,
}

impl EarlyGraphTrimmingPhase {
    #[inline]
    pub unsafe fn phase_name() -> Ptr<i8> { c"V8.TFEarlyGraphTrimming".p() }

    #[inline]
    pub unsafe fn synchronization_point_name() -> string_view { string_view::of(c"TurbofanEarlyGraphTrimming") }

    #[inline]
    pub unsafe fn run(&self, data: Ptr<TFPipelineData>, temp_zone: Ptr<Zone>) {
        rt::object!(trimmer = GraphTrimmer::construct(temp_zone, data.graph()));
        let mut roots = NodeVector::new(temp_zone);
        data.jsgraph().get_cached_nodes(roots.p());
        rt::object!(
            scope = UnparkedScopeIfNeeded::construct(data.broker(), FlagValues::TRACE_TURBO_TRIMMING.to_value())
        );
        trimmer.trim_graph_with_begin(roots.begin_mut(), roots.end_mut());
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperPhase {
    pub _empty: u8,
}

impl TyperPhase {
    #[inline]
    pub unsafe fn phase_name() -> Ptr<i8> { c"V8.TFTyper".p() }

    #[inline]
    pub unsafe fn synchronization_point_name() -> string_view { string_view::of(c"TurbofanTyper") }

    #[inline]
    pub unsafe fn run(&self, data: Ptr<TFPipelineData>, temp_zone: Ptr<Zone>, typer: Ptr<Typer>) {
        let mut roots = NodeVector::new(temp_zone);
        data.jsgraph().get_cached_nodes(roots.p());
        // Make sure we always type True and False. Needed for escape analysis.
        roots.push_back(Ptr::to(&mut data.jsgraph().true_constant().to_node_ptr()));
        roots.push_back(Ptr::to(&mut data.jsgraph().false_constant().to_node_ptr()));
        rt::object!(
            induction_vars = LoopVariableOptimizer::construct(data.jsgraph().graph(), data.common(), temp_zone)
        );
        if V8_FLAGS.turbo_loop_variable.to_value() {
            induction_vars.run();
        }
        // The typer inspects heap objects, so we need to unpark the local heap.
        rt::object!(scope = UnparkedScopeIfNeeded::construct(data.broker(), true));
        typer.run_with_roots(roots.p(), induction_vars);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapBrokerInitializationPhase {
    pub _empty: u8,
}

impl HeapBrokerInitializationPhase {
    #[inline]
    pub unsafe fn phase_name() -> Ptr<i8> { c"V8.TFHeapBrokerInitialization".p() }

    #[inline]
    pub unsafe fn synchronization_point_name() -> string_view { string_view::of(c"TurbofanHeapBrokerInitialization") }

    #[inline]
    pub unsafe fn run(&self, data: Ptr<TFPipelineData>, temp_zone: Ptr<Zone>, native_context: Handle_2<NativeContext>) {
        data.broker().attach_compilation_info_optimized_compilation_info(data.info());
        data.broker().initialize_and_start_serializing(DirectHandle::from_handle(native_context));
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TypedLoweringPhase {
    pub _empty: u8,
}

impl TypedLoweringPhase {
    #[inline]
    pub unsafe fn phase_name() -> Ptr<i8> { c"V8.TFTypedLowering".p() }

    #[inline]
    pub unsafe fn synchronization_point_name() -> string_view { string_view::of(c"TurbofanTypedLowering") }

    #[inline]
    pub unsafe fn run(&self, data: Ptr<TFPipelineData>, temp_zone: Ptr<Zone>) {
        rt::object!(
            graph_reducer = GraphReducer::construct(
                temp_zone,
                data.graph(),
                data.info().tick_counter(),
                data.broker(),
                data.jsgraph().dead(),
                data.observe_node_manager()
            )
        );
        rt::local!(
            dead_code_elimination =
                DeadCodeElimination::construct(graph_reducer.cast(), data.graph(), data.common(), temp_zone)
        );
        let mut create_lowering = JSCreateLowering::new(graph_reducer.cast(), data.jsgraph(), data.broker(), temp_zone);
        rt::local!(
            typed_lowering = JSTypedLowering::construct(graph_reducer.cast(), data.jsgraph(), data.broker(), temp_zone)
        );
        rt::object!(
            constant_folding_reducer =
                ConstantFoldingReducer::construct(graph_reducer.cast(), data.jsgraph(), data.broker())
        );
        rt::object!(
            typed_optimization =
                TypedOptimization::construct(graph_reducer.cast(), data.dependencies(), data.jsgraph(), data.broker())
        );
        rt::object!(
            simple_reducer = SimplifiedOperatorReducer::construct(
                graph_reducer.cast(),
                data.jsgraph(),
                data.broker(),
                BranchSemantics::JS
            )
        );
        rt::local!(checkpoint_elimination = CheckpointElimination::construct(graph_reducer.cast()));
        rt::local!(
            common_reducer = CommonOperatorReducer::construct(
                graph_reducer.cast(),
                data.graph(),
                data.broker(),
                data.common(),
                data.machine(),
                temp_zone,
                BranchSemantics::JS
            )
        );
        add_reducer(data, graph_reducer, dead_code_elimination.base.base.p());
        add_reducer(data, graph_reducer, create_lowering.base.base.p());
        add_reducer(data, graph_reducer, constant_folding_reducer.base.base.p());
        add_reducer(data, graph_reducer, typed_lowering.base.base.p());
        add_reducer(data, graph_reducer, typed_optimization.base.base.p());
        add_reducer(data, graph_reducer, simple_reducer.base.base.p());
        add_reducer(data, graph_reducer, checkpoint_elimination.base.base.p());
        add_reducer(data, graph_reducer, common_reducer.cast());
        // ConstantFoldingReducer, JSCreateLowering, JSTypedLowering, and
        // TypedOptimization access the heap.
        rt::object!(scope = UnparkedScopeIfNeeded::construct(data.broker(), true));
        graph_reducer.reduce_graph();
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EscapeAnalysisPhase {
    pub _empty: u8,
}

impl EscapeAnalysisPhase {
    #[inline]
    pub unsafe fn phase_name() -> Ptr<i8> { c"V8.TFEscapeAnalysis".p() }

    #[inline]
    pub unsafe fn synchronization_point_name() -> string_view { string_view::of(c"TurbofanEscapeAnalysis") }

    #[inline]
    pub unsafe fn run(&self, data: Ptr<TFPipelineData>, temp_zone: Ptr<Zone>) {
        rt::object!(escape_analysis = EscapeAnalysis::construct(data.jsgraph(), data.info().tick_counter(), temp_zone));
        escape_analysis.reduce_graph();
        rt::object!(
            reducer = GraphReducer::construct(
                temp_zone,
                data.graph(),
                data.info().tick_counter(),
                data.broker(),
                data.jsgraph().dead(),
                data.observe_node_manager()
            )
        );
        rt::object!(
            escape_reducer = EscapeAnalysisReducer::construct(
                reducer.cast(),
                data.jsgraph(),
                data.broker(),
                escape_analysis.analysis_result(),
                temp_zone
            )
        );
        add_reducer(data, reducer, escape_reducer.cast());
        // EscapeAnalysisReducer accesses the heap.
        rt::object!(scope = UnparkedScopeIfNeeded::construct(data.broker(), true));
        reducer.reduce_graph();
        // TODO(turbofan): Turn this into a debug mode check once we have
        // confidence.
        escape_reducer.verify_replacement();
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TypeAssertionsPhase {
    pub _empty: u8,
}

impl TypeAssertionsPhase {
    #[inline]
    pub unsafe fn phase_name() -> Ptr<i8> { c"V8.TFTypeAssertions".p() }

    #[inline]
    pub unsafe fn synchronization_point_name() -> string_view { string_view::of(c"TurbofanTypeAssertions") }

    #[inline]
    pub unsafe fn run(&self, data: Ptr<TFPipelineData>, temp_zone: Ptr<Zone>) {
        let schedule = Scheduler::compute_schedule(
            temp_zone,
            data.graph(),
            <Flags<SchedulerFlag, u32>>::from_flag_scheduler_flag(SchedulerFlag::TempSchedule),
            data.info().tick_counter(),
            data.profile_data(),
        );
        add_type_assertions(data.jsgraph(), schedule, temp_zone);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SimplifiedLoweringPhase {
    pub _empty: u8,
}

impl SimplifiedLoweringPhase {
    #[inline]
    pub unsafe fn phase_name() -> Ptr<i8> { c"V8.TFSimplifiedLowering".p() }

    #[inline]
    pub unsafe fn synchronization_point_name() -> string_view { string_view::of(c"TurbofanSimplifiedLowering") }

    #[inline]
    pub unsafe fn run(&self, data: Ptr<TFPipelineData>, temp_zone: Ptr<Zone>, linkage: Ptr<Linkage>) {
        rt::local!(
            lowering = SimplifiedLowering::construct(
                data.jsgraph(),
                data.broker(),
                temp_zone,
                data.source_positions(),
                data.node_origins(),
                data.info().tick_counter(),
                linkage,
                data.info(),
                data.observe_node_manager()
            )
        );
        // RepresentationChanger accesses the heap.
        rt::object!(scope = UnparkedScopeIfNeeded::construct(data.broker(), true));
        lowering.lower_all_nodes();
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoopPeelingPhase {
    pub _empty: u8,
}

impl LoopPeelingPhase {
    #[inline]
    pub unsafe fn phase_name() -> Ptr<i8> { c"V8.TFLoopPeeling".p() }

    #[inline]
    pub unsafe fn synchronization_point_name() -> string_view { string_view::of(c"TurbofanLoopPeeling") }

    #[inline]
    pub unsafe fn run(&self, data: Ptr<TFPipelineData>, temp_zone: Ptr<Zone>) {
        rt::object!(trimmer = GraphTrimmer::construct(temp_zone, data.graph()));
        let mut roots = NodeVector::new(temp_zone);
        data.jsgraph().get_cached_nodes(roots.p());
        {
            rt::object!(
                scope = UnparkedScopeIfNeeded::construct(data.broker(), FlagValues::TRACE_TURBO_TRIMMING.to_value())
            );
            trimmer.trim_graph_with_begin(roots.begin_mut(), roots.end_mut());
        }
        let loop_tree = LoopFinder::build_loop_tree(data.jsgraph().graph(), data.info().tick_counter(), temp_zone);
        // We call the typer inside of peel_inner_loops_of_tree which inspects heap
        // objects, so we need to unpark the local heap.
        rt::object!(scope = UnparkedScopeIfNeeded::construct(data.broker(), true));
        Ptr::to(&mut LoopPeeler::new(
            data.graph(),
            data.common(),
            loop_tree,
            temp_zone,
            data.source_positions(),
            data.node_origins(),
        ))
        .peel_inner_loops_of_tree();
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoopExitEliminationPhase {
    pub _empty: u8,
}

impl LoopExitEliminationPhase {
    #[inline]
    pub unsafe fn phase_name() -> Ptr<i8> { c"V8.TFLoopExitElimination".p() }

    #[inline]
    pub unsafe fn synchronization_point_name() -> string_view { string_view::of(c"TurbofanLoopExitElimination") }

    #[inline]
    pub unsafe fn run(&self, data: Ptr<TFPipelineData>, temp_zone: Ptr<Zone>) {
        LoopPeeler::eliminate_loop_exits(data.graph(), temp_zone);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GenericLoweringPhase {
    pub _empty: u8,
}

impl GenericLoweringPhase {
    #[inline]
    pub unsafe fn phase_name() -> Ptr<i8> { c"V8.TFGenericLowering".p() }

    #[inline]
    pub unsafe fn synchronization_point_name() -> string_view { string_view::of(c"TurbofanGenericLowering") }

    #[inline]
    pub unsafe fn run(&self, data: Ptr<TFPipelineData>, temp_zone: Ptr<Zone>) {
        rt::object!(
            graph_reducer = GraphReducer::construct(
                temp_zone,
                data.graph(),
                data.info().tick_counter(),
                data.broker(),
                data.jsgraph().dead(),
                data.observe_node_manager()
            )
        );
        rt::object!(
            generic_lowering = JSGenericLowering::construct(data.jsgraph(), graph_reducer.cast(), data.broker())
        );
        add_reducer(data, graph_reducer, generic_lowering.base.base.p());
        // JSGEnericLowering accesses the heap due to ObjectRef's type checks.
        rt::object!(scope = UnparkedScopeIfNeeded::construct(data.broker(), true));
        graph_reducer.reduce_graph();
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EarlyOptimizationPhase {
    pub _empty: u8,
}

impl EarlyOptimizationPhase {
    #[inline]
    pub unsafe fn phase_name() -> Ptr<i8> { c"V8.TFEarlyOptimization".p() }

    #[inline]
    pub unsafe fn synchronization_point_name() -> string_view { string_view::of(c"TurbofanEarlyOptimization") }

    #[inline]
    pub unsafe fn run(&self, data: Ptr<TFPipelineData>, temp_zone: Ptr<Zone>) {
        rt::object!(
            graph_reducer = GraphReducer::construct(
                temp_zone,
                data.graph(),
                data.info().tick_counter(),
                data.broker(),
                data.jsgraph().dead(),
                data.observe_node_manager()
            )
        );
        rt::local!(
            dead_code_elimination =
                DeadCodeElimination::construct(graph_reducer.cast(), data.graph(), data.common(), temp_zone)
        );
        rt::object!(
            simple_reducer = SimplifiedOperatorReducer::construct(
                graph_reducer.cast(),
                data.jsgraph(),
                data.broker(),
                BranchSemantics::Machine
            )
        );
        rt::object!(
            redundancy_elimination = RedundancyElimination::construct(graph_reducer.cast(), data.jsgraph(), temp_zone)
        );
        rt::object!(value_numbering = ValueNumberingReducer::construct(temp_zone, data.graph().zone()));
        rt::object!(
            machine_reducer = MachineOperatorReducer::construct(
                graph_reducer.cast(),
                data.jsgraph().cast(),
                SignallingNanPropagation::PropagateSignallingNan
            )
        );
        rt::local!(
            common_reducer = CommonOperatorReducer::construct(
                graph_reducer.cast(),
                data.graph(),
                data.broker(),
                data.common(),
                data.machine(),
                temp_zone,
                BranchSemantics::Machine
            )
        );
        add_reducer(data, graph_reducer, dead_code_elimination.base.base.p());
        add_reducer(data, graph_reducer, simple_reducer.base.base.p());
        add_reducer(data, graph_reducer, redundancy_elimination.base.base.p());
        add_reducer(data, graph_reducer, machine_reducer.base.base.p());
        add_reducer(data, graph_reducer, common_reducer.cast());
        add_reducer(data, graph_reducer, value_numbering.cast());
        graph_reducer.reduce_graph();
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoadEliminationPhase {
    pub _empty: u8,
}

impl LoadEliminationPhase {
    #[inline]
    pub unsafe fn phase_name() -> Ptr<i8> { c"V8.TFLoadElimination".p() }

    #[inline]
    pub unsafe fn synchronization_point_name() -> string_view { string_view::of(c"TurbofanLoadElimination") }

    #[inline]
    pub unsafe fn run(&self, data: Ptr<TFPipelineData>, temp_zone: Ptr<Zone>) {
        rt::object!(
            graph_reducer = GraphReducer::construct(
                temp_zone,
                data.graph(),
                data.info().tick_counter(),
                data.broker(),
                data.jsgraph().dead(),
                data.observe_node_manager()
            )
        );
        rt::object!(
            branch_condition_elimination = BranchElimination::construct(
                graph_reducer.cast(),
                data.jsgraph(),
                temp_zone,
                BranchEliminationPhase::EARLY
            )
        );
        rt::local!(
            dead_code_elimination =
                DeadCodeElimination::construct(graph_reducer.cast(), data.graph(), data.common(), temp_zone)
        );
        rt::object!(
            redundancy_elimination = RedundancyElimination::construct(graph_reducer.cast(), data.jsgraph(), temp_zone)
        );
        rt::scoped!(
            LoadElimination,
            load_elimination = LoadElimination::new(graph_reducer.cast(), data.broker(), data.jsgraph(), temp_zone)
        );
        rt::local!(checkpoint_elimination = CheckpointElimination::construct(graph_reducer.cast()));
        rt::object!(value_numbering = ValueNumberingReducer::construct(temp_zone, data.graph().zone()));
        rt::local!(
            common_reducer = CommonOperatorReducer::construct(
                graph_reducer.cast(),
                data.graph(),
                data.broker(),
                data.common(),
                data.machine(),
                temp_zone,
                BranchSemantics::JS
            )
        );
        rt::object!(
            typed_optimization =
                TypedOptimization::construct(graph_reducer.cast(), data.dependencies(), data.jsgraph(), data.broker())
        );
        rt::object!(
            constant_folding_reducer =
                ConstantFoldingReducer::construct(graph_reducer.cast(), data.jsgraph(), data.broker())
        );
        rt::object!(
            type_narrowing_reducer =
                TypeNarrowingReducer::construct(graph_reducer.cast(), data.jsgraph(), data.broker())
        );
        add_reducer(data, graph_reducer, branch_condition_elimination.cast());
        add_reducer(data, graph_reducer, dead_code_elimination.base.base.p());
        add_reducer(data, graph_reducer, redundancy_elimination.base.base.p());
        add_reducer(data, graph_reducer, load_elimination.base.base.p());
        add_reducer(data, graph_reducer, type_narrowing_reducer.cast());
        add_reducer(data, graph_reducer, constant_folding_reducer.base.base.p());
        add_reducer(data, graph_reducer, typed_optimization.base.base.p());
        add_reducer(data, graph_reducer, checkpoint_elimination.base.base.p());
        add_reducer(data, graph_reducer, common_reducer.cast());
        add_reducer(data, graph_reducer, value_numbering.cast());
        // ConstantFoldingReducer and TypedOptimization access the heap.
        rt::object!(scope = UnparkedScopeIfNeeded::construct(data.broker(), true));
        graph_reducer.reduce_graph();
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmTypingPhase {
    pub _empty: u8,
}

impl WasmTypingPhase {
    #[inline]
    pub unsafe fn phase_name() -> Ptr<i8> { c"V8.TFWasmTyping".p() }

    #[inline]
    pub unsafe fn synchronization_point_name() -> string_view { string_view::of(c"TurbofanWasmTyping") }

    #[inline]
    pub unsafe fn run(&self, data: Ptr<TFPipelineData>, temp_zone: Ptr<Zone>, function_index: u32) {
        let mcgraph: Ptr<MachineGraph> = if !data.mcgraph().is_null() { data.mcgraph() } else { data.jsgraph().cast() };
        rt::object!(
            graph_reducer = GraphReducer::construct(
                temp_zone,
                data.graph(),
                data.info().tick_counter(),
                data.broker(),
                data.jsgraph().dead(),
                data.observe_node_manager()
            )
        );
        rt::local!(typer = WasmTyper::construct(graph_reducer.cast(), mcgraph, function_index));
        add_reducer(data, graph_reducer, typer.base.base.p());
        graph_reducer.reduce_graph();
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmGCOptimizationPhase {
    pub _empty: u8,
}

impl WasmGCOptimizationPhase {
    #[inline]
    pub unsafe fn phase_name() -> Ptr<i8> { c"V8.TFWasmGCOptimization".p() }

    #[inline]
    pub unsafe fn synchronization_point_name() -> string_view { string_view::of(c"TurbofanWasmGCOptimization") }

    #[inline]
    pub unsafe fn run(
        &self,
        data: Ptr<TFPipelineData>,
        temp_zone: Ptr<Zone>,
        module: Ptr<WasmModule>,
        mcgraph: Ptr<MachineGraph>,
    ) {
        rt::object!(
            graph_reducer = GraphReducer::construct(
                temp_zone,
                data.graph(),
                data.info().tick_counter(),
                data.broker(),
                data.jsgraph().dead(),
                data.observe_node_manager()
            )
        );
        rt::object!(load_elimination = WasmLoadElimination::construct(graph_reducer.cast(), data.jsgraph(), temp_zone));
        rt::object!(
            wasm_gc = WasmGCOperatorReducer::construct(
                graph_reducer.cast(),
                temp_zone,
                mcgraph,
                module,
                data.source_positions()
            )
        );
        rt::local!(
            dead_code_elimination =
                DeadCodeElimination::construct(graph_reducer.cast(), data.graph(), data.common(), temp_zone)
        );
        add_reducer(data, graph_reducer, load_elimination.cast());
        add_reducer(data, graph_reducer, wasm_gc.cast());
        add_reducer(data, graph_reducer, dead_code_elimination.base.base.p());
        graph_reducer.reduce_graph();
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmOptimizationPhase {
    pub _empty: u8,
}

impl WasmOptimizationPhase {
    #[inline]
    pub unsafe fn phase_name() -> Ptr<i8> { c"V8.TFWasmOptimization".p() }

    #[inline]
    pub unsafe fn synchronization_point_name() -> string_view { string_view::of(c"TurbofanWasmOptimization") }

    #[inline]
    pub unsafe fn run(
        &self,
        data: Ptr<TFPipelineData>,
        temp_zone: Ptr<Zone>,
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
                    data.graph(),
                    data.info().tick_counter(),
                    data.broker(),
                    data.jsgraph().dead(),
                    data.observe_node_manager()
                )
            );
            rt::object!(
                machine_reducer = MachineOperatorReducer::construct(
                    graph_reducer.cast(),
                    data.jsgraph().cast(),
                    signalling_nan_propagation
                )
            );
            rt::local!(
                dead_code_elimination =
                    DeadCodeElimination::construct(graph_reducer.cast(), data.graph(), data.common(), temp_zone)
            );
            rt::local!(
                common_reducer = CommonOperatorReducer::construct(
                    graph_reducer.cast(),
                    data.graph(),
                    data.broker(),
                    data.common(),
                    data.machine(),
                    temp_zone,
                    BranchSemantics::Machine
                )
            );
            rt::object!(value_numbering = ValueNumberingReducer::construct(temp_zone, data.graph().zone()));
            rt::object!(
                load_elimination = CsaLoadElimination::construct(graph_reducer.cast(), data.jsgraph(), temp_zone)
            );
            let mut escape = WasmEscapeAnalysis::new(graph_reducer.cast(), data.mcgraph());
            add_reducer(data, graph_reducer, machine_reducer.base.base.p());
            add_reducer(data, graph_reducer, dead_code_elimination.base.base.p());
            add_reducer(data, graph_reducer, common_reducer.cast());
            add_reducer(data, graph_reducer, value_numbering.cast());
            add_reducer(data, graph_reducer, load_elimination.cast());
            add_reducer(data, graph_reducer, escape.base.base.p());
            graph_reducer.reduce_graph();
        }
        rt::object!(
            graph_reducer = GraphReducer::construct(
                temp_zone,
                data.graph(),
                data.info().tick_counter(),
                data.broker(),
                data.jsgraph().dead(),
                data.observe_node_manager()
            )
        );
        rt::object!(
            machine_reducer = MachineOperatorReducer::construct(
                graph_reducer.cast(),
                data.jsgraph().cast(),
                signalling_nan_propagation
            )
        );
        rt::local!(
            dead_code_elimination =
                DeadCodeElimination::construct(graph_reducer.cast(), data.graph(), data.common(), temp_zone)
        );
        rt::local!(
            common_reducer = CommonOperatorReducer::construct(
                graph_reducer.cast(),
                data.graph(),
                data.broker(),
                data.common(),
                data.machine(),
                temp_zone,
                BranchSemantics::Machine
            )
        );
        rt::object!(value_numbering = ValueNumberingReducer::construct(temp_zone, data.graph().zone()));
        rt::object!(
            branch_condition_elimination = BranchElimination::construct(
                graph_reducer.cast(),
                data.jsgraph(),
                temp_zone,
                BranchEliminationPhase::LATE
            )
        );
        add_reducer(data, graph_reducer, machine_reducer.base.base.p());
        add_reducer(data, graph_reducer, dead_code_elimination.base.base.p());
        add_reducer(data, graph_reducer, common_reducer.cast());
        add_reducer(data, graph_reducer, value_numbering.cast());
        add_reducer(data, graph_reducer, branch_condition_elimination.cast());
        graph_reducer.reduce_graph();
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ComputeSchedulePhase {
    pub _empty: u8,
}

impl ComputeSchedulePhase {
    #[inline]
    pub unsafe fn phase_name() -> Ptr<i8> { c"V8.TFScheduling".p() }

    #[inline]
    pub unsafe fn synchronization_point_name() -> string_view { string_view::of(c"TurbofanScheduling") }

    #[inline]
    pub unsafe fn run(&self, data: Ptr<TFPipelineData>, temp_zone: Ptr<Zone>) {
        let schedule = Scheduler::compute_schedule(
            temp_zone,
            data.graph(),
            <Flags<SchedulerFlag, u32>>::from_flag_scheduler_flag(if data.info().splitting() {
                SchedulerFlag::SplitNodes
            } else {
                SchedulerFlag::NoFlags
            }),
            data.info().tick_counter(),
            data.profile_data(),
        );
        data.set_schedule(schedule);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PrintGraphPhase {
    pub _empty: u8,
}

impl PrintGraphPhase {
    #[inline]
    pub unsafe fn phase_name() -> Ptr<i8> { c"V8.TFPrintGraph".p() }

    #[inline]
    pub unsafe fn synchronization_point_name() -> string_view { string_view::of(c"TurbofanPrintGraph") }

    #[inline]
    pub unsafe fn run(&self, data: Ptr<TFPipelineData>, temp_zone: Ptr<Zone>, phase: Ptr<i8>) {
        let info = data.info();
        let graph = data.graph();
        if info.trace_turbo_json() {
            // Print JSON.
            rt::object!(scope = UnparkedScopeIfNeeded::construct(data.broker(), true));
            rt::object!(json_of = TurboJsonFile::construct(info, ios_base::APP));
            print_str(
                print_graph_as_json(
                    print_str(
                        print_str(print_str(json_of.cast(), c"{\"name\":\"".p()), phase),
                        c"\",\"type\":\"graph\",\"data\":".p(),
                    ),
                    Ptr::to(&mut as_json_tf_graph(graph, data.source_positions(), data.node_origins())),
                ),
                c"},\n".p(),
            );
        }
        if info.trace_turbo_scheduled() {
            let mut schedule = data.schedule();
            if schedule.is_null() {
                schedule = Scheduler::compute_schedule(
                    temp_zone,
                    data.graph(),
                    <Flags<SchedulerFlag, u32>>::from_flag_scheduler_flag(SchedulerFlag::NoFlags),
                    info.tick_counter(),
                    data.profile_data(),
                );
            }
            rt::object!(scope = UnparkedScopeIfNeeded::construct(data.broker(), true));
            rt::object!(tracing_scope = StreamScope::construct(data.get_code_tracer()));
            print_as_scheduled_graph(
                print_str(
                    print_str(print_str(tracing_scope.stream(), c"----- Graph after ".p()), phase),
                    c" ----- ".p(),
                )
                .shl(Some(endl_plain)),
                Ptr::to(&mut AsScheduledGraph::new(schedule)),
            );
        } else if info.trace_turbo_graph() {
            // Simple textual RPO.
            rt::object!(scope = UnparkedScopeIfNeeded::construct(data.broker(), true));
            rt::object!(tracing_scope = StreamScope::construct(data.get_code_tracer()));
            print_as_rpo(
                print_str(
                    print_str(print_str(tracing_scope.stream(), c"----- Graph after ".p()), phase),
                    c" ----- ".p(),
                )
                .shl(Some(endl_plain)),
                Ptr::to(&mut AsRPO::new(graph)),
            );
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VerifyGraphPhase {
    pub _empty: u8,
}

impl VerifyGraphPhase {
    #[inline]
    pub unsafe fn phase_name() -> Ptr<i8> { c"V8.TFVerifyGraph".p() }

    #[inline]
    pub unsafe fn synchronization_point_name() -> string_view { string_view::of(c"TurbofanVerifyGraph") }

    #[inline]
    pub unsafe fn run(&self, data: Ptr<TFPipelineData>, temp_zone: Ptr<Zone>, untyped: bool, values_only: bool) {
        let mut code_type = VerifierCodeType::Default;
        match data.info().code_kind() {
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
            data.graph(),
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
    pub debug_name: UniquePtrArray<DefaultDeleteArray<[i8; 0]>, i8>,
    pub info: OptimizedCompilationInfo,
    pub sig: Ptr<CanonicalSig>,
    pub wrapper_info: WrapperCompilationInfo,
    /// Incoming call descriptor.
    pub call_descriptor: Ptr<CallDescriptor>,
    pub zone_stats: ZoneStats,
    pub turboshaft_data: PipelineData,
    pub data: TFPipelineData,
    pub pipeline: PipelineImpl,
    pub pipeline_statistics: unique_ptr<TurbofanPipelineStatistics, default_delete<TurbofanPipelineStatistics>>,
}

rt::derives!(WasmTurboshaftWrapperCompilationJob, base: TurboshaftCompilationJob);

impl WasmTurboshaftWrapperCompilationJob {
    #[inline(always)]
    pub unsafe fn delete(&self) {
        ((*self.p().cast::<Ptr<WasmTurboshaftWrapperCompilationJobVtable>>()).delete)(self.p().raw())
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.pipeline_statistics.destroy::<(), (), (), ()>();
        self.data.destroy();
        self.turboshaft_data.destroy();
        self.zone_stats.destroy();
        self.info.destroy();
        self.debug_name.destroy();
        self.zone.destroy();
        TurboshaftCompilationJob::destroy(self);
    }

    #[inline]
    pub unsafe fn construct(
        &self,
        isolate: Ptr<Isolate>,
        sig: Ptr<CanonicalSig>,
        wrapper_info: WrapperCompilationInfo,
        mut debug_name: UniquePtrArray<DefaultDeleteArray<[i8; 0]>, i8>,
        options: Ptr<AssemblerOptions>,
    ) {
        let _debug_name = rt::guard(debug_name.p());
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(WASM_TURBOSHAFT_WRAPPER_COMPILATION_JOB_VTABLE));
        *self.p().cast::<TurboshaftCompilationJob>().m() =
            TurboshaftCompilationJob::new(self.info.p(), CompilationJobState::ReadyToExecute);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(WASM_TURBOSHAFT_WRAPPER_COMPILATION_JOB_VTABLE));
        self.zone.construct(get_wasm_engine().allocator(), c"WasmTurboshaftWrapperCompilationJob".p());
        self.m().debug_name = UniquePtrArray::new_move(debug_name.p());
        self.info.construct(
            string_view::from_value(self.debug_name.get()),
            self.zone.p(),
            wrapper_info.code_kind,
            builtin::NoBuiltinId,
        );
        self.m().sig = sig;
        self.m().wrapper_info = wrapper_info;
        self.m().call_descriptor = Self::get_call_descriptor(self.zone.p(), sig, self.wrapper_info.code_kind);
        self.zone_stats.construct(self.zone.allocator());
        self.turboshaft_data.construct(
            self.zone_stats.p(),
            if matches!(self.wrapper_info.code_kind, CodeKind::JS_TO_WASM_FUNCTION) {
                TurboshaftPipelineKind::JSToWasm
            } else {
                TurboshaftPipelineKind::Wasm
            },
            isolate,
            self.info.p(),
            options,
            NO_SOURCE_POSITION,
        );
        self.data.construct_with_info(
            self.zone_stats.p(),
            self.info.p(),
            isolate,
            get_wasm_engine().allocator(),
            Ptr::null(),
            Ptr::null(),
            Ptr::null(),
            Ptr::null(),
            Ptr::null(),
            Ptr::null(),
            options,
            Ptr::null(),
        );
        self.m().pipeline = PipelineImpl::new(self.data.p());
        self.m().pipeline_statistics =
            unique_ptr::<TurbofanPipelineStatistics, default_delete<TurbofanPipelineStatistics>>::new();
    }

    #[inline]
    pub unsafe fn get_call_descriptor(
        zone: Ptr<Zone>,
        sig: Ptr<CanonicalSig>,
        code_kind: CodeKind,
    ) -> Ptr<CallDescriptor> {
        if matches!(code_kind, CodeKind::WASM_TO_JS_FUNCTION) {
            let call_descriptor = get_wasm_call_descriptor::<CanonicalValueType>(
                zone,
                sig.cast(),
                WasmCallKind::WasmImportWrapper,
                false,
            );
            return if is64() { call_descriptor } else { get_i32_wasm_call_descriptor(zone, call_descriptor) };
        }
        if matches!(code_kind, CodeKind::JS_TO_WASM_FUNCTION) {
            return Linkage::get_js_call_descriptor(
                zone,
                false,
                (sig.parameter_count() as i32).wrapping_add(1),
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
    type_info: ptr::null(),
    slots: WasmTurboshaftWrapperCompilationJobVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        prepare_job_impl: |p0, p1| unsafe { (*p0).prepare_job_impl(Ptr::new(p1)) as u32 },
        execute_job_impl: |p0, p1, p2| unsafe { (*p0).execute_job_impl(Ptr::new(p1), Ptr::new(p2)) as u32 },
        finalize_job_impl: |p0, p1| unsafe { (*p0).finalize_job_impl(Ptr::new(p1)) as u32 },
    },
},));

impl Pipeline {
    pub unsafe fn new_wasm_turboshaft_wrapper_compilation_job(
        isolate: Ptr<Isolate>,
        sig: Ptr<CanonicalSig>,
        wrapper_info: WrapperCompilationInfo,
        mut debug_name: UniquePtrArray<DefaultDeleteArray<[i8; 0]>, i8>,
        options: Ptr<AssemblerOptions>,
    ) -> unique_ptr<TurboshaftCompilationJob, default_delete<TurboshaftCompilationJob>> {
        let _debug_name = rt::guard(debug_name.p());
        unique_ptr::<TurboshaftCompilationJob, default_delete<TurboshaftCompilationJob>>::from_unique_ptr(Ptr::to(
            &mut rt::scoped(make_unique_with_args_wasm_turboshaft_wrapper_compilation_job(
                isolate,
                sig,
                wrapper_info,
                debug_name.p(),
                options,
            ))
            .0,
        ))
    }
}

/// Temporary helpers for logic shared by the TurboFan and Turboshaft wrapper
/// compilation jobs. Remove them once wrappers are fully ported to Turboshaft.
pub unsafe fn trace_wrapper_compilation_str(
    compiler: Ptr<i8>,
    info: Ptr<OptimizedCompilationInfo>,
    data: Ptr<TFPipelineData>,
) {
    if info.trace_turbo_json() || info.trace_turbo_graph() {
        rt::object!(tracing_scope = StreamScope::construct(data.get_code_tracer()));
        print_str(
            print_str(
                print_str(
                    print_str(
                        print_str(tracing_scope.stream(), c"---------------------------------------------------\n".p()),
                        c"Begin compiling method ".p(),
                    ),
                    rt::scoped(info.get_debug_name()).0.get(),
                ),
                c" using ".p(),
            ),
            compiler,
        )
        .shl(Some(endl_plain));
    }
    if info.trace_turbo_json() {
        rt::object!(json_of = TurboJsonFile::construct(info, ios_base::TRUNC));
        print_str(
            print_str(print_str(json_of.cast(), c"{\"function\":\"".p()), rt::scoped(info.get_debug_name()).0.get()),
            c"\", \"source\":\"\",\n\"phases\":[".p(),
        );
    }
}

pub unsafe fn trace_wrapper_compilation(info: Ptr<OptimizedCompilationInfo>, data: Ptr<PipelineData>) {
    if info.trace_turbo_json() || info.trace_turbo_graph() {
        rt::object!(tracing_scope = StreamScope::construct(data.get_code_tracer()));
        print_str(
            print_str(
                print_str(
                    print_str(tracing_scope.stream(), c"---------------------------------------------------\n".p()),
                    c"Begin compiling method ".p(),
                ),
                rt::scoped(info.get_debug_name()).0.get(),
            ),
            c" using Turboshaft".p(),
        )
        .shl(Some(endl_plain));
    }
    if info.trace_turbo_json() {
        rt::object!(json_of = TurboJsonFile::construct(info, ios_base::TRUNC));
        print_str(
            print_str(print_str(json_of.cast(), c"{\"function\":\"".p()), rt::scoped(info.get_debug_name()).0.get()),
            c"\", \"source\":\"\",\n\"phases\":[".p(),
        );
    }
}

pub unsafe fn finalize_wrapper_compilation(
    turboshaft_data: Ptr<PipelineData>,
    info: Ptr<OptimizedCompilationInfo>,
    call_descriptor: Ptr<CallDescriptor>,
    isolate: Ptr<Isolate>,
    method_name: Ptr<i8>,
) -> CompilationJobStatus {
    let mut code = Handle_2::<Code>::new();
    rt::scoped!(pipelines::Pipeline, pipeline = pipelines::Pipeline::new_no_linkage(turboshaft_data, NO_LINKAGE));
    if !pipeline.finalize_code(!call_descriptor.is_null()).to_handle(code.p()) {
        V8::fatal_process_out_of_memory(isolate, method_name, NO_OOM_DETAILS.p());
    }
    rt::dcheck!(turboshaft_data.depedencies().is_null());
    info.set_code(code);
    if isolate.is_logging_code_creation() {
        isolate.logger().code_create_event(
            CodeTag::Stub,
            <DirectHandle<AbstractCode>>::from_handle(cast::<AbstractCode, Code, _, Handle_2<AbstractCode>>(code)),
            rt::scoped(info.get_debug_name()).0.get(),
        );
    }
    if matches!(code.kind(), CodeKind::WASM_TO_JS_FUNCTION) {
        code.set_wasm_js_tagged_parameter_count((call_descriptor.get_tagged_parameter_slots() & 0xffff) as u16);
        code.set_wasm_js_first_tagged_parameter((call_descriptor.get_tagged_parameter_slots() >> 16) as u16);
    }
    CompilationJobStatus::SUCCEEDED
}

impl WasmTurboshaftWrapperCompilationJob {
    pub unsafe fn prepare_job_impl(&self, isolate: Ptr<Isolate>) -> CompilationJobStatus { unreachable!() }

    pub unsafe fn execute_job_impl(
        &self,
        stats: Ptr<RuntimeCallStats>,
        local_isolate: Ptr<LocalIsolate>,
    ) -> CompilationJobStatus {
        if V8_FLAGS.turbo_stats.to_value() || V8_FLAGS.turbo_stats_nvp.to_value() {
            // DCHECK_NULL(pipeline_statistics);
            self.pipeline_statistics.assign_move::<(), (), ()>(Ptr::to(
                &mut rt::scoped(make_unique_with_args_turbofan_pipeline_statistics(
                    self.info.p(),
                    Ptr::to(&mut rt::scoped(get_wasm_engine().get_or_create_turbo_statistics()).0),
                    Ptr::to(&mut self.zone_stats.p()),
                ))
                .0,
            ));
            self.pipeline_statistics.begin_phase_kind(c"V8.WasmStubCodegen".p());
        }
        trace_wrapper_compilation(self.info.p(), self.turboshaft_data.p());
        let mut linkage = Linkage::new(self.call_descriptor);
        self.turboshaft_data.set_pipeline_statistics(self.pipeline_statistics.get());
        self.turboshaft_data.set_is_wasm_wrapper(self.sig);
        self.turboshaft_data.initialize_graph_component(Ptr::null(), GraphOrigin::PureTurboshaft);
        build_wasm_wrapper(
            self.turboshaft_data.p(),
            self.turboshaft_data.graph(),
            self.sig,
            self.wrapper_info,
            DirectHandle::new(),
        );
        let mut code_tracer: Ptr<CodeTracer> = Ptr::null();
        if self.info.trace_turbo_graph() {
            // NOTE: We must not call `get_code_tracer` if tracing is not enabled,
            // because it may not yet be initialized then and doing so from the
            // background thread is not threadsafe.
            code_tracer = self.turboshaft_data.get_code_tracer();
        }
        print_turboshaft_graph(self.turboshaft_data.p(), code_tracer, c"Graph generation".p());
        rt::scoped!(
            pipelines::Pipeline,
            turboshaft_pipeline = pipelines::Pipeline::new(self.turboshaft_data.p(), linkage.p())
        );
        // Skip the LoopUnrolling, WasmGCOptimize and WasmLowering phases for
        // wrappers.
        // TODO(14108): Do we need value numbering if wasm_opt is turned off?
        if FlagValues::WASM_OPT.to_value() {
            if !turboshaft_pipeline.run_wasm_optimize_phase() {
                return CompilationJobStatus::FAILED;
            }
        }
        if !is64() {
            if !turboshaft_pipeline.run_int64_lowering_phase() {
                return CompilationJobStatus::FAILED;
            }
        }
        if !turboshaft_pipeline.run_wasm_dead_code_elimination_phase() {
            return CompilationJobStatus::FAILED;
        }
        if V8_FLAGS.turboshaft_enable_debug_features.to_value() {
            // This phase has to run very late to allow all previous phases to use
            // debug features.
            if !turboshaft_pipeline.run_debug_feature_lowering_phase() {
                return CompilationJobStatus::FAILED;
            }
        }
        turboshaft_pipeline.begin_phase_kind(c"V8.InstructionSelection".p());
        let success = generate_code_from_turboshaft_graph(
            linkage.p(),
            turboshaft_pipeline.p(),
            self.pipeline.p(),
            shared_ptr::new(),
        );
        if success { CompilationJobStatus::SUCCEEDED } else { CompilationJobStatus::FAILED }
    }

    pub unsafe fn finalize_job_impl(&self, isolate: Ptr<Isolate>) -> CompilationJobStatus {
        finalize_wrapper_compilation(
            self.turboshaft_data.p(),
            self.info.p(),
            self.call_descriptor,
            isolate,
            c"WasmTurboshaftWrapperCompilationJob::FinalizeJobImpl".p(),
        )
    }
}

impl PipelineImpl {
    pub unsafe fn run_print_and_verify(&self, mut phase: Ptr<i8>, mut untyped: bool) {
        if self.info().trace_turbo_json() || self.info().trace_turbo_graph() {
            use_!(Use::new(Ptr::to(&mut self.run_print_graph_phase_str(phase.p()))));
        }
        if V8_FLAGS.turbo_verify.to_value() {
            use_!(Use::new(Ptr::to(&mut self.run_verify_graph_phase(untyped.p()))));
        }
    }

    /// Step A.1. Initialize the heap broker.
    pub unsafe fn initialize_heap_broker(&self, mut native_context: Handle_2<NativeContext>) -> bool {
        let data = self.data;
        rt::object!(unparked_scope = UnparkedScopeIfNeeded::construct(data.broker(), true));
        data.begin_phase_kind(c"V8.TFBrokerInitAndSerialization".p());
        if data.info().has_bytecode_array() {
            if data.info().bytecode_array().source_position_table().data_size() == 0 {
                data.source_positions().disable();
            }
            data.source_positions().add_decorator();
        }
        if data.info().trace_turbo_json() {
            data.node_origins().add_decorator();
        }
        if !self.run_heap_broker_initialization_phase(native_context.p()) {
            return false;
        }
        data.broker().stop_serializing();
        data.end_phase_kind();
        !self.info().was_cancelled()
    }

    /// Step A.2. Run the graph creation and initial optimization passes.
    pub unsafe fn create_graph(&self, mut linkage: Ptr<Linkage>) -> bool {
        // DCHECK(!v8_flags.turbolev);
        let data = self.data;
        rt::object!(unparked_scope = UnparkedScopeIfNeeded::construct(data.broker(), true));
        data.begin_phase_kind(c"V8.TFGraphCreation".p());
        if !self.run_graph_builder_phase(linkage.p()) {
            return false;
        }
        self.run_print_and_verify(GraphBuilderPhase::phase_name(), true);
        // Perform function context specialization and inlining (if enabled).
        if !self.run_inlining_phase() {
            return false;
        }
        self.run_print_and_verify(InliningPhase::phase_name(), true);
        // Determine the Typer operation flags.
        let shared_info = make_ref_handle::<_, SharedFunctionInfoRef>(data.broker(), self.info().shared_info());
        if is_sloppy(shared_info.language_mode()) && shared_info.is_user_java_script() {
            // Sloppy mode functions always have an Object for this.
            data.add_typer_flag(TyperFlag::ThisIsReceiver);
        }
        if is_class_constructor(shared_info.kind()) {
            // Class constructors cannot be [[Call]]ed.
            data.add_typer_flag(TyperFlag::NewTargetIsReceiver);
        }
        data.end_phase_kind();
        !self.info().was_cancelled()
    }

    /// Step B. Run the concurrent optimization passes.
    pub unsafe fn optimize_turbofan_graph(&self, mut linkage: Ptr<Linkage>) -> bool {
        // DCHECK(!v8_flags.turbolev);
        let data = self.data;
        data.begin_phase_kind(c"V8.TFLowering".p());
        // Trim the graph before typing to ensure all nodes are typed.
        if !self.run_early_graph_trimming_phase() {
            return false;
        }
        self.run_print_and_verify(EarlyGraphTrimmingPhase::phase_name(), true);
        // Type the graph and keep the Typer running such that new nodes get
        // automatically typed when they are created.
        if !self.run_typer_phase(Ptr::to(&mut data.create_typer())) {
            return false;
        }
        self.run_print_and_verify(TyperPhase::phase_name(), false);
        if !self.run_typed_lowering_phase() {
            return false;
        }
        self.run_print_and_verify(TypedLoweringPhase::phase_name(), false);
        if data.info().loop_peeling() {
            if !self.run_loop_peeling_phase() {
                return false;
            }
            self.run_print_and_verify(LoopPeelingPhase::phase_name(), true);
        } else {
            if !self.run_loop_exit_elimination_phase() {
                return false;
            }
            self.run_print_and_verify(LoopExitEliminationPhase::phase_name(), true);
        }
        if V8_FLAGS.turbo_load_elimination.to_value() {
            if !self.run_load_elimination_phase() {
                return false;
            }
            self.run_print_and_verify(LoadEliminationPhase::phase_name(), false);
        }
        data.delete_typer();
        if V8_FLAGS.turbo_escape.to_value() {
            if !self.run_escape_analysis_phase() {
                return false;
            }
            self.run_print_and_verify(EscapeAnalysisPhase::phase_name(), false);
        }
        if V8_FLAGS.assert_types.to_value() {
            if !self.run_type_assertions_phase() {
                return false;
            }
            self.run_print_and_verify(TypeAssertionsPhase::phase_name(), false);
        }
        // Perform simplified lowering. This has to run w/o the Typer decorator,
        // because we cannot compute meaningful types anyways, and the computed
        // types might even conflict with the representation/truncation logic.
        if !self.run_simplified_lowering_phase(linkage.p()) {
            return false;
        }
        self.run_print_and_verify(SimplifiedLoweringPhase::phase_name(), true);
        if data.has_js_wasm_calls() {
            rt::dcheck!(data.info().inline_js_wasm_calls());
            if !self.run_js_wasm_inlining_phase() {
                return false;
            }
            self.run_print_and_verify(JSWasmInliningPhase::phase_name(), true);
            if !self.run_wasm_typing_phase(Ptr::to(&mut -1)) {
                return false;
            }
            self.run_print_and_verify(WasmTypingPhase::phase_name(), true);
            if FlagValues::WASM_OPT.to_value() {
                if !self.run_wasm_gc_optimization_phase(
                    Ptr::to(&mut data.wasm_native_module_for_inlining().module()),
                    Ptr::to(&mut data.jsgraph()),
                ) {
                    return false;
                }
                self.run_print_and_verify(WasmGCOptimizationPhase::phase_name(), true);
            }
            if !self.run_js_wasm_lowering_phase() {
                return false;
            }
            self.run_print_and_verify(JSWasmLoweringPhase::phase_name(), true);
            if V8_FLAGS.turbo_optimize_inlined_js_wasm_wrappers.to_value() && FlagValues::WASM_OPT.to_value() {
                let mut detected =
                    WasmDetectedFeatures::from_wasm_detected_feature(EnumSet::<WasmDetectedFeature, usize> {
                        bits: 2097152,
                        _of: PhantomData,
                    });
                if !self.run_wasm_optimization_phase(
                    Ptr::to(&mut SignallingNanPropagation::SilenceSignallingNan),
                    detected.p(),
                ) {
                    return false;
                }
                self.run_print_and_verify(WasmOptimizationPhase::phase_name(), true);
            }
        }
        // Run generic lowering pass.
        if !self.run_generic_lowering_phase() {
            return false;
        }
        self.run_print_and_verify(GenericLoweringPhase::phase_name(), true);
        data.begin_phase_kind(c"V8.TFBlockBuilding".p());
        data.initialize_frame_data(linkage.get_incoming_descriptor());
        // Run early optimization pass.
        if !self.run_early_optimization_phase() {
            return false;
        }
        self.run_print_and_verify(EarlyOptimizationPhase::phase_name(), true);
        data.source_positions().remove_decorator();
        if data.info().trace_turbo_json() {
            data.node_origins().remove_decorator();
        }
        if !self.compute_scheduled_graph() {
            return false;
        }
        !self.info().was_cancelled()
    }
}

pub unsafe fn hash_graph_for_pgo(mut graph: Ptr<Graph>) -> i32 {
    let mut hash: usize = 0;
    let range = graph.all_operations();
    let begin = range.begin();
    let end = range.end();
    while begin.ne(end) {
        let op = begin.deref_const();
        visit_operation(op, Ptr::to(&mut HashGraphForPGOClosure { hash: hash.p(), graph: graph.p() }));
        begin.inc();
    }
    TaggedSmi::with_ptr(int_to_smi(hash as i32)).value()
}

rt::forward!(Ptr<Graph> as HashGraphForPgo: hash_graph_for_pgo(graph: Self) -> i32 = hash_graph_for_pgo);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashGraphForPGOClosure {
    pub hash: Ptr<usize>,
    pub graph: Ptr<Ptr<Graph>>,
}

impl HashGraphForPGOClosure {
    #[inline]
    pub unsafe fn call<derived_auto: Copy>(&self, derived: Ptr<derived_auto>)
    where
        OperationT<derived_auto>: HashValue,
    {
        let op_hash = <OperationT<derived_auto> as HashValue>::hash_value(&derived.cast::<OperationT<derived_auto>>());
        *self.hash.m() = fast_hash_combine_with_acc(*self.hash, op_hash);
        // Use for tracing while developing:
    }

    #[inline]
    pub unsafe fn call_branch_op(&self, derived: Ptr<BranchOp>) {
        let op_hash = derived.hash_value(HashingStrategy::MakeSnapshotStable);
        *self.hash.m() = fast_hash_combine_with_acc(*self.hash, op_hash);
        // Use for tracing while developing:
    }

    #[inline]
    pub unsafe fn call_call_op(&self, derived: Ptr<CallOp>) {
        let op_hash = derived.hash_value(HashingStrategy::MakeSnapshotStable);
        *self.hash.m() = fast_hash_combine_with_acc(*self.hash, op_hash);
        // Use for tracing while developing:
    }

    #[inline]
    pub unsafe fn call_check_exception_op(&self, derived: Ptr<CheckExceptionOp>) {
        let op_hash = derived.hash_value(HashingStrategy::MakeSnapshotStable);
        *self.hash.m() = fast_hash_combine_with_acc(*self.hash, op_hash);
        // Use for tracing while developing:
    }

    #[inline]
    pub unsafe fn call_constant_op(&self, derived: Ptr<ConstantOp>) {
        let op_hash = derived.hash_value(HashingStrategy::MakeSnapshotStable);
        *self.hash.m() = fast_hash_combine_with_acc(*self.hash, op_hash);
        // Use for tracing while developing:
    }

    #[inline]
    pub unsafe fn call_deoptimize_if_op(&self, derived: Ptr<DeoptimizeIfOp>) {
        let op_hash = derived.hash_value();
        *self.hash.m() = fast_hash_combine_with_acc(*self.hash, op_hash);
        // Use for tracing while developing:
    }

    #[inline]
    pub unsafe fn call_frame_state_op(&self, derived: Ptr<FrameStateOp>) {
        let op_hash = derived.hash_value();
        *self.hash.m() = fast_hash_combine_with_acc(*self.hash, op_hash);
        // Use for tracing while developing:
    }

    #[inline]
    pub unsafe fn call_goto_op(&self, derived: Ptr<GotoOp>) {
        let op_hash = derived.hash_value(HashingStrategy::MakeSnapshotStable);
        *self.hash.m() = fast_hash_combine_with_acc(*self.hash, op_hash);
        // Use for tracing while developing:
    }

    #[inline]
    pub unsafe fn call_switch_op(&self, derived: Ptr<SwitchOp>) {
        let op_hash = derived.hash_value(HashingStrategy::MakeSnapshotStable);
        *self.hash.m() = fast_hash_combine_with_acc(*self.hash, op_hash);
        // Use for tracing while developing:
    }
}

pub trait HashValue: Sized {
    unsafe fn hash_value(&self) -> usize;
}

/// Compute a hash of the given graph, in a way that should provide the same
/// result in multiple runs of mksnapshot, meaning the hash cannot depend on any
/// external pointer values or uncompressed heap constants. This hash can be used
/// to reject profiling data if the builtin's current code doesn't match the
/// version that was profiled. Hash collisions are not catastrophic; in the worst
/// case, we just defer some blocks that ideally shouldn't be deferred. The
/// result value is in the valid Smi range.
pub unsafe fn hash_graph_for_pgo_tf_graph(graph: Ptr<TFGraph>) -> i32 {
    rt::object!(local_zone = Zone::construct(graph.zone().allocator(), c"HashGraphForPGO".p()));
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

    let state = ZoneVector::with_size_and_def(graph.node_count(), unvisited, local_zone);
    let traversal_numbers = ZoneVector::with_size_and_def(graph.node_count(), unassigned, local_zone);
    rt::scoped!(ZoneStack<Ptr<Node>>, stack = ZoneStack::<Ptr<Node>>::new(local_zone));
    let mut visited_count: u32 = 0;
    let mut hash: usize = 0;
    stack.push(Ptr::to(&mut graph.end()));
    *state.index_mut(graph.end().id() as usize).m() = on_stack;
    *traversal_numbers.index_mut(graph.end().id() as usize).m() = visited_count;
    visited_count = visited_count.wrapping_add(1);
    while !stack.empty() {
        let n = *stack.top_mut();
        let mut pop = true;
        let range = n.inputs();
        let begin = range.begin();
        let end = range.end();
        while begin.ne(end) {
            let i = begin.deref();
            if *state.index_mut(i.id() as usize) == unvisited {
                *state.index_mut(i.id() as usize).m() = on_stack;
                *traversal_numbers.index_mut(i.id() as usize).m() = visited_count;
                visited_count = visited_count.wrapping_add(1);
                stack.push_copy(i.p());
                pop = false;
                break;
            }
            begin.inc();
        }
        if pop {
            *state.index_mut(n.id() as usize).m() = visited;
            stack.pop::<64>();
            hash = hash_combine_with_4_args::<_, _, _, _, _, Ptr<IrOpcodeValue>>(
                hash,
                traversal_numbers.index_mut(n.id() as usize),
                Ptr::to(&mut n.opcode()),
                Ptr::to(&mut n.input_count()),
            );
            let range_2 = n.inputs();
            let begin_2 = range_2.begin();
            let end_2 = range_2.end();
            while begin_2.ne(end_2) {
                let i = begin_2.deref();
                // DCHECK(traversal_numbers[i->id()] != kUnassigned);
                hash = hash_combine_with_2_args(hash, traversal_numbers.index_mut(i.id() as usize));
                begin_2.inc();
            }
        }
    }
    TaggedSmi::with_ptr(int_to_smi(hash as i32)).value()
}

rt::forward!(Ptr<TFGraph> as HashGraphForPgo: hash_graph_for_pgo(graph: Self) -> i32 = hash_graph_for_pgo_tf_graph);

pub trait HashGraphForPgo: Sized {
    unsafe fn hash_graph_for_pgo(graph: Self) -> i32;
}

pub unsafe fn compute_initial_graph_hash<Graph: Copy>(
    builtin: Builtin,
    profile_data: Ptr<ProfileDataFromFile>,
    graph: Ptr<Graph>,
) -> i32
where
    Ptr<Graph>: HashGraphForPgo,
{
    let mut initial_graph_hash: i32 = 0;
    if V8_FLAGS.turbo_profiling.to_value()
        || !V8_FLAGS.dump_builtins_hashes_to_file.to_value().is_null()
        || !profile_data.is_null()
    {
        initial_graph_hash = <Ptr<Graph> as HashGraphForPgo>::hash_graph_for_pgo(graph);
        if !V8_FLAGS.dump_builtins_hashes_to_file.to_value().is_null() {
            rt::object!(
                out = ofstream::construct_with_c_str(V8_FLAGS.dump_builtins_hashes_to_file.to_value(), ios_base::APP)
            );
            print_str(print_str(print_str(out.cast(), c"Builtin: ".p()), Builtins::name(builtin)), c", hash: 0x".p())
                .shl_2(Some(hex_plain))
                .shl_i32(initial_graph_hash)
                .shl_2(Some(dec_plain))
                .shl(Some(endl_plain));
        }
    }
    initial_graph_hash
}

pub unsafe fn validate_profile_data(
    profile_data: Ptr<ProfileDataFromFile>,
    initial_graph_hash: i32,
    debug_name: Ptr<i8>,
) -> Ptr<ProfileDataFromFile> {
    if !profile_data.is_null() && profile_data.hash() != initial_graph_hash {
        if V8_FLAGS.reorder_builtins.to_value() {
            BuiltinsCallGraph::get().set_all_hash_matched(false);
        }
        if V8_FLAGS.abort_on_bad_builtin_profile_data.to_value() || V8_FLAGS.warn_about_builtin_profile_data.to_value()
        {
            rt::local!(msg, array<i8, 256>);
            snprintf(span::from_array_mut(msg), c"Rejected profile data for %s due to function change. Please use tools/builtins-pgo/generate.py to refresh it, you can also try adding `'checkout_pgo_profiles': True` to your .gclient file and run `gclient sync` to download the latest PGO profiles.".p(), rt::va!(debug_name));
            if V8_FLAGS.abort_on_bad_builtin_profile_data.to_value() {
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
                fatal!(c"%s".p(), msg.data_mut());
            } else {
                printf(c"%s\n".p(), rt::va!(msg.data_mut()));
            }
        }
        return Ptr::null();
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
    pub unsafe fn destroy(&self) { self.data.destroy(); }

    #[inline]
    pub unsafe fn construct(&self, job: Ptr<CodeAssemblerCompilationJob>) {
        self.data.construct_with_info(
            job.zone_stats.p(),
            job.compilation_info.p(),
            job.raw_assembler().isolate(),
            job.raw_assembler().isolate().allocator(),
            job.raw_assembler().graph(),
            job.jsgraph(),
            Ptr::null(),
            job.raw_assembler().source_positions(),
            job.node_origins.value_mut_2(),
            job.jump_opt.get(),
            job.assembler_options.p(),
            job.profile_data,
        );
        self.m().pipeline = PipelineImpl::new(self.data.p());
        self.data.set_verify_graph(FlagValues::VERIFY_CSA.to_value());
    }
}

impl CodeAssemblerCompilationJob {
    pub unsafe fn construct(
        &self,
        isolate: Ptr<Isolate>,
        builtin: Builtin,
        generator: Ptr<function<*const __policy_storage, *mut CodeAssemblerState>>,
        installer: Ptr<function_5<*const __policy_storage, Builtin, *mut Handle_2<Code>>>,
        assembler_options: Ptr<AssemblerOptions>,
        get_call_descriptor: Ptr<function_2<*mut Zone, *mut CallDescriptor>>,
        code_kind: CodeKind,
        name: Ptr<i8>,
        profile_data: Ptr<ProfileDataFromFile>,
        finalize_order: i32,
    ) {
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(CODE_ASSEMBLER_COMPILATION_JOB_VTABLE));
        TurbofanCompilationJob::construct(
            self,
            isolate,
            self.compilation_info.p(),
            CompilationJobState::ReadyToPrepare,
        );
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(CODE_ASSEMBLER_COMPILATION_JOB_VTABLE));
        self.m().generator = function::new_copy(generator);
        self.m().installer = function_5::new_copy(installer);
        self.m().profile_data = profile_data;
        self.m().initial_graph_hash = 0;
        self.zone.construct(isolate.allocator(), c"CodeAssemblerCompilationJob".p());
        self.zone_stats.construct(isolate.allocator());
        self.code_assembler_state.construct_with_call_descriptor(
            isolate,
            self.zone.p(),
            get_call_descriptor.call_fn(self.zone.p()),
            code_kind,
            name,
            builtin,
        );
        self.m().assembler_options = *assembler_options;
        self.compilation_info.construct(string_view::from_value(name), self.zone.p(), code_kind, builtin::NoBuiltinId);
        self.m().node_origins = OptionalNodeOriginTable::new();
        self.m().jump_opt = unique_ptr::<JumpOptimizationInfo, default_delete<JumpOptimizationInfo>>::with_ptr(
            if Self::should_optimize_jumps(isolate) {
                let p = rt::operator_new(size_of::<JumpOptimizationInfo>()).cast::<JumpOptimizationInfo>();
                *p.m() = rt::zeroed!(JumpOptimizationInfo);
                p.construct();
                p
            } else {
                Ptr::null()
            },
        );
        self.m().pipeline_statistics =
            unique_ptr::<TurbofanPipelineStatistics, default_delete<TurbofanPipelineStatistics>>::new();
        self.m().finalize_order = finalize_order;
        if FlagValues::TORQUE_DWARF.to_value() {
            self.compilation_info.set_source_positions();
        }
        rt::dcheck!(matches!(
            code_kind,
            CodeKind::BUILTIN | CodeKind::BYTECODE_HANDLER | CodeKind::FOR_TESTING | CodeKind::FOR_TESTING_JS
        ));
        self.compilation_info.set_builtin(builtin);
    }

    pub unsafe fn should_optimize_jumps(isolate: Ptr<Isolate>) -> bool {
        isolate.serializer_enabled()
            && V8_FLAGS.turbo_rewrite_far_jumps.to_value()
            && !V8_FLAGS.turbo_profiling.to_value()
            && V8_FLAGS.dump_builtins_hashes_to_file.to_value().is_null()
    }

    pub unsafe fn prepare_job_impl(&self, isolate: Ptr<Isolate>) -> CompilationJobStatus {
        {
            // Work around that the PersistentHandlesScope inside CompilationHandleScope
            // requires there to be at least one handle.
            let _handle_scope = rt::scoped(HandleScope::new(isolate));
            DirectHandle::<Object, Handle<Object>>::with_object_object(
                TaggedObject::from_tagged_impl(
                    ReadOnlyRoots::from_heap(isolate.heap_mut()).empty_string().base.base.base,
                ),
                isolate,
            );
            rt::object!(compilation_scope = CompilationHandleScope::construct(isolate, self.compilation_info.p()));
            self.generator.call(self.code_assembler_state.p());
        }
        self.node_origins
            .emplace_with_arg_3::<TFGraph, TFGraph>(Ptr::to(&mut self.raw_assembler().export_for_optimization()));
        let pipeline = self.p().cast::<CodeAssemblerTurboshaftCompilationJob>().emplace_pipeline(isolate);
        let data = pipeline.data();
        let _pipeline_scope = rt::scoped(PipelineJobScope::new(data, isolate.counters().runtime_call_stats()));
        if V8_FLAGS.turbo_stats.to_value() || V8_FLAGS.turbo_stats_nvp.to_value() {
            self.pipeline_statistics.reset::<(), (), (), ()>({
                let p = Malloced::operator_new(size_of::<TurbofanPipelineStatistics>())
                    .cast::<TurbofanPipelineStatistics>();
                p.construct(self.compilation_info.p(), isolate.get_turbo_statistics(), self.zone_stats.p());
                p
            });
        }
        let debug_name = self.code_assembler_state.name;
        if self.compilation_info.trace_turbo_json() || self.compilation_info.trace_turbo_graph() {
            rt::object!(tracing_scope = StreamScope::construct(data.get_code_tracer()));
            print_str(
                print_str(
                    print_str(
                        print_str(tracing_scope.stream(), c"---------------------------------------------------\n".p()),
                        c"Begin compiling ".p(),
                    ),
                    debug_name,
                ),
                c" using TurboFan".p(),
            )
            .shl(Some(endl_plain));
            if self.compilation_info.trace_turbo_json() {
                rt::object!(json_of = TurboJsonFile::construct(self.compilation_info.p(), ios_base::TRUNC));
                print_str(json_of.cast(), c"{\"function\" : ".p());
                json_print_function_source(
                    json_of.cast(),
                    -1,
                    self.compilation_info.get_debug_name(),
                    DirectHandle::new(),
                    isolate,
                    DirectHandle::new(),
                    false,
                );
                print_str(json_of.cast(), c",\n\"phases\":[".p());
            }
            if !pipeline.run_print_graph_phase_i8(Ptr::new(rt::literal(b"V8.TFMachineCode\0"))) {
                return CompilationJobStatus::FAILED;
            }
        }
        // Validate pgo profile.
        self.m().initial_graph_hash =
            compute_initial_graph_hash(self.compilation_info.builtin(), self.profile_data, data.graph());
        self.m().profile_data =
            validate_profile_data(self.profile_data, self.initial_graph_hash, self.code_assembler_state.name);
        data.set_profile_data(self.profile_data);
        CompilationJobStatus::SUCCEEDED
    }

    /// execute_job_impl is implemented in subclasses, as pipelines differ between
    /// using Turbofan and Turboshaft.
    pub unsafe fn finalize_job_impl(&self, isolate: Ptr<Isolate>) -> CompilationJobStatus {
        rt::scoped!(HandleScope, scope = HandleScope::new(isolate));
        let code = self.p().cast::<CodeAssemblerTurboshaftCompilationJob>().finalize_code(isolate);
        self.m().code_assembler_state.code_generated = true;
        self.installer.call_3(self.compilation_info.builtin(), scope.close_and_escape(code));
        CompilationJobStatus::SUCCEEDED
    }
}

pub static BUILTIN_COMPILATION_ZONE_NAME: rt::Const<[i8; 25]> = rt::Const::new(rt::chars(b"builtin-compilation-zone"));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TurboshaftAssemblerBuiltinCompilationJob {
    pub base: TurbofanCompilationJob,
    pub generator: function_9<*mut PipelineData, *mut Isolate, *mut Graph, *mut Zone>,
    pub installer: function_5<*const __policy_storage, Builtin, *mut Handle_2<Code>>,
    pub call_descriptor_builder: function_2<*mut Zone, *mut CallDescriptor>,
    pub bytecode_handler_data: BytecodeHandlerData,
    pub name: Ptr<i8>,
    pub zone_stats: ZoneStats,
    pub zone: ZoneWithName,
    pub compilation_info: OptimizedCompilationInfo,
    pub data: PipelineData,
    pub assembler_options: AssemblerOptions,
    pub profile_data: Ptr<ProfileDataFromFile>,
    pub initial_graph_hash: i32,
    /// Conditionally allocated, depending on flags.
    pub jump_opt: unique_ptr<JumpOptimizationInfo, default_delete<JumpOptimizationInfo>>,
    pub pipeline_statistics: unique_ptr<TurbofanPipelineStatistics, default_delete<TurbofanPipelineStatistics>>,
    /// Used to deterministically order finalization.
    pub finalize_order: i32,
}

rt::derives!(TurboshaftAssemblerBuiltinCompilationJob, base: TurbofanCompilationJob);

impl TurboshaftAssemblerBuiltinCompilationJob {
    #[inline(always)]
    pub unsafe fn delete(&self) {
        ((*self.p().cast::<Ptr<TurboshaftAssemblerBuiltinCompilationJobVtable>>()).delete)(self.p().raw())
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.pipeline_statistics.destroy::<(), (), (), ()>();
        self.jump_opt.destroy::<(), (), (), ()>();
        self.data.destroy();
        self.compilation_info.destroy();
        self.zone.destroy();
        self.zone_stats.destroy();
        self.call_descriptor_builder.destroy();
        self.installer.destroy();
        self.generator.destroy();
        TurbofanCompilationJob::destroy(self);
    }

    #[inline]
    // DCHECK_NE(kNoFinalizeOrder, finalize_order);
    pub unsafe fn finalize_order(&self) -> i32 { self.finalize_order }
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
    pub dispose_on_main_thread: unsafe fn(*mut TurboshaftAssemblerBuiltinCompilationJob),
}

pub static TURBOSHAFT_ASSEMBLER_BUILTIN_COMPILATION_JOB_VTABLE: rt::Const<(
    rt::VTable<TurboshaftAssemblerBuiltinCompilationJobVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: TurboshaftAssemblerBuiltinCompilationJobVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        prepare_job_impl: |p0, p1| unsafe { (*p0).prepare_job_impl(Ptr::new(p1)) as u32 },
        execute_job_impl: |p0, p1, p2| unsafe { (*p0).execute_job_impl(Ptr::new(p1), Ptr::new(p2)) as u32 },
        finalize_job_impl: |p0, p1| unsafe { (*p0).finalize_job_impl(Ptr::new(p1)) as u32 },
        finalize_order: |p0| unsafe { (*p0).finalize_order() },
        dispose_on_main_thread: |p0| unsafe { Ptr::new(p0 as *mut TurbofanCompilationJob).dispose_on_main_thread() },
    },
},));

impl TurboshaftAssemblerBuiltinCompilationJob {
    pub unsafe fn construct(
        &self,
        isolate: Ptr<Isolate>,
        builtin: Builtin,
        generator: Ptr<function_9<*mut PipelineData, *mut Isolate, *mut Graph, *mut Zone>>,
        installer: Ptr<function_5<*const __policy_storage, Builtin, *mut Handle_2<Code>>>,
        assembler_options: Ptr<AssemblerOptions>,
        call_descriptor_builder: Ptr<function_2<*mut Zone, *mut CallDescriptor>>,
        code_kind: CodeKind,
        name: Ptr<i8>,
        bytecode_handler_data: BytecodeHandlerData,
        profile_data: Ptr<ProfileDataFromFile>,
        finalize_order: i32,
    ) {
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(TURBOSHAFT_ASSEMBLER_BUILTIN_COMPILATION_JOB_VTABLE));
        TurbofanCompilationJob::construct(
            self,
            isolate,
            self.compilation_info.p(),
            CompilationJobState::ReadyToPrepare,
        );
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(TURBOSHAFT_ASSEMBLER_BUILTIN_COMPILATION_JOB_VTABLE));
        self.m().generator = function_9::new_copy(generator);
        self.m().installer = function_5::new_copy(installer);
        self.m().call_descriptor_builder = function_2::new_copy(call_descriptor_builder);
        self.m().bytecode_handler_data = bytecode_handler_data;
        self.m().name = name;
        self.zone_stats.construct(isolate.allocator());
        self.m().zone = ZoneWithName::new(self.zone_stats.p(), BUILTIN_COMPILATION_ZONE_NAME.p().cast(), false);
        self.compilation_info.construct(
            string_view::from_value(name),
            self.zone.to_zone_ptr(),
            code_kind,
            builtin::NoBuiltinId,
        );
        self.data.construct(
            self.zone_stats.p(),
            TurboshaftPipelineKind::TSABuiltin,
            isolate,
            self.compilation_info.p(),
            assembler_options,
            NO_SOURCE_POSITION,
        );
        self.m().assembler_options = AssemblerOptions::new();
        self.m().profile_data = Ptr::null();
        self.m().initial_graph_hash = 0;
        self.m().jump_opt = unique_ptr::<JumpOptimizationInfo, default_delete<JumpOptimizationInfo>>::with_ptr(
            if self.should_optimize_jumps(isolate) {
                let p = rt::operator_new(size_of::<JumpOptimizationInfo>()).cast::<JumpOptimizationInfo>();
                *p.m() = rt::zeroed!(JumpOptimizationInfo);
                p.construct();
                p
            } else {
                Ptr::null()
            },
        );
        self.m().pipeline_statistics =
            unique_ptr::<TurbofanPipelineStatistics, default_delete<TurbofanPipelineStatistics>>::new();
        self.m().finalize_order = finalize_order;
        rt::dcheck!(matches!(code_kind, CodeKind::BYTECODE_HANDLER));
        self.compilation_info.set_builtin(builtin);
    }

    pub unsafe fn prepare_job_impl(&self, isolate: Ptr<Isolate>) -> CompilationJobStatus {
        let call_descriptor = self.call_descriptor_builder.call_fn(self.zone.to_zone_ptr());
        let mut linkage = Linkage::new(call_descriptor);
        {
            // Work around that the PersistentHandlesScope inside CompilationHandleScope
            // requires there to be at least one handle.
            let _handle_scope = rt::scoped(HandleScope::new(isolate));
            DirectHandle::<Object, Handle<Object>>::with_object_object(
                TaggedObject::from_tagged_impl(
                    ReadOnlyRoots::from_heap(isolate.heap_mut()).empty_string().base.base.base,
                ),
                isolate,
            );
            rt::object!(compilation_scope = CompilationHandleScope::construct(isolate, self.compilation_info.p()));
            self.data.initialize_builtin_component(call_descriptor, optional_3::from_value(self.bytecode_handler_data));
            self.data.initialize_graph_component(Ptr::null(), GraphOrigin::PureTurboshaft);
            rt::scoped!(
                ZoneWithName,
                temp_zone = ZoneWithName::new(self.zone_stats.p(), TEMP_ZONE_NAME.p().cast(), false)
            );
            self.generator.call(self.data.p(), isolate, self.data.graph(), temp_zone.to_zone_ptr());
        }
        let _pipeline_scope =
            rt::scoped(PipelineJobScope::with_turboshaft_data(self.data.p(), isolate.counters().runtime_call_stats()));
        if V8_FLAGS.turbo_stats.to_value() || V8_FLAGS.turbo_stats_nvp.to_value() {
            self.pipeline_statistics.reset::<(), (), (), ()>({
                let p = Malloced::operator_new(size_of::<TurbofanPipelineStatistics>())
                    .cast::<TurbofanPipelineStatistics>();
                p.construct(self.compilation_info.p(), isolate.get_turbo_statistics(), self.zone_stats.p());
                p
            });
        }
        rt::scoped!(BuiltinPipeline, turboshaft_pipeline = BuiltinPipeline::new(self.data.p(), linkage.p()));
        if self.compilation_info.trace_turbo_graph() || self.compilation_info.trace_turbo_json() {
            rt::object!(tracing_scope = StreamScope::construct(self.data.get_code_tracer()));
            print_str(
                print_str(
                    print_str(
                        print_str(tracing_scope.stream(), c"---------------------------------------------------\n".p()),
                        c"Begin compiling method ".p(),
                    ),
                    self.name,
                ),
                c" using TurboFan".p(),
            )
            .shl(Some(endl_plain));
            if self.compilation_info.trace_turbo_json() {
                rt::object!(json_of = TurboJsonFile::construct(self.compilation_info.p(), ios_base::TRUNC));
                print_str(json_of.cast(), c"{\"function\" : ".p());
                json_print_function_source(
                    json_of.cast(),
                    -1,
                    self.compilation_info.get_debug_name(),
                    DirectHandle::new(),
                    isolate,
                    DirectHandle::new(),
                    false,
                );
                print_str(json_of.cast(), c",\n\"phases\":[".p());
            }
            rt::scoped!(string, name_buffer = string::with_value(c"TSA: ".p(), rt::zeroed!(allocator<i8>)));
            name_buffer.add_assign_2(self.name);
            turboshaft_pipeline.print_graph(name_buffer.c_str());
        }
        // Validate pgo profile.
        self.m().initial_graph_hash =
            compute_initial_graph_hash(self.compilation_info.builtin(), self.profile_data, self.data.graph());
        self.m().profile_data = validate_profile_data(self.profile_data, self.initial_graph_hash, self.name);
        CompilationJobStatus::SUCCEEDED
    }

    pub unsafe fn execute_job_impl(
        &self,
        stats: Ptr<RuntimeCallStats>,
        local_isolate: Ptr<LocalIsolate>,
    ) -> CompilationJobStatus {
        // TODO(nicohartmann): Get rid of const_cast<> once CallDescriptors apply
        // proper const-correctness.
        let call_descriptor = self.data.builtin_call_descriptor();
        let mut linkage = Linkage::new(call_descriptor);
        rt::scoped!(BuiltinPipeline, pipeline = BuiltinPipeline::new(self.data.p(), linkage.p()));
        pipeline.optimize_builtin();
        check!(
            pipeline.generate_code_linkage(
                linkage.p(),
                shared_ptr::from_ptrrtcvoid(Ptr::null()),
                self.jump_opt.get(),
                self.profile_data,
                self.initial_graph_hash
            ),
            c"pipeline.GenerateCode(&linkage, nullptr, jump_opt_.get(), profile_data_, initial_graph_hash_)"
        );
        CompilationJobStatus::SUCCEEDED
    }

    pub unsafe fn finalize_job_impl(&self, isolate: Ptr<Isolate>) -> CompilationJobStatus {
        rt::scoped!(HandleScope, scope = HandleScope::new(isolate));
        let code = self.finalize_code(isolate);
        self.installer.call_3(self.compilation_info.builtin(), scope.close_and_escape(code));
        CompilationJobStatus::SUCCEEDED
    }

    pub unsafe fn should_optimize_jumps(&self, isolate: Ptr<Isolate>) -> bool {
        isolate.serializer_enabled()
            && V8_FLAGS.turbo_rewrite_far_jumps.to_value()
            && !V8_FLAGS.turbo_profiling.to_value()
            && V8_FLAGS.dump_builtins_hashes_to_file.to_value().is_null()
    }

    pub unsafe fn finalize_code(&self, isolate: Ptr<Isolate>) -> Handle_2<Code> {
        let _scope =
            rt::scoped(PipelineJobScope::with_turboshaft_data(self.data.p(), isolate.counters().runtime_call_stats()));
        rt::scoped!(
            pipelines::Pipeline,
            turboshaft_pipeline = pipelines::Pipeline::new_no_linkage(self.data.p(), NO_LINKAGE)
        );
        rt::object!(tracing_scope = ContextualVariableScope::<Tracing, Tracing>::construct(self.compilation_info.p()));
        turboshaft_pipeline.finalize_code(true).to_handle_checked()
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeAssemblerTurboshaftCompilationJob {
    pub base: CodeAssemblerCompilationJob,
    /// Initialized after CSA generates the graph in prepare_job_impl.
    pub pipeline: OptionalTFDataAndPipeline,
    pub turboshaft_data: OptionalPipelineData,
}

rt::derives!(CodeAssemblerTurboshaftCompilationJob, base: CodeAssemblerCompilationJob);

impl CodeAssemblerTurboshaftCompilationJob {
    #[inline]
    pub unsafe fn construct(
        &self,
        p1: Ptr<Isolate>,
        p2: Builtin,
        p3: Ptr<function<*const __policy_storage, *mut CodeAssemblerState>>,
        p4: Ptr<function_5<*const __policy_storage, Builtin, *mut Handle_2<Code>>>,
        p5: Ptr<AssemblerOptions>,
        p6: Ptr<function_2<*mut Zone, *mut CallDescriptor>>,
        p7: CodeKind,
        p8: Ptr<i8>,
        p9: Ptr<ProfileDataFromFile>,
        p10: i32,
    ) {
        CodeAssemblerCompilationJob::construct(self, p1, p2, p3, p4, p5, p6, p7, p8, p9, p10);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(CODE_ASSEMBLER_TURBOSHAFT_COMPILATION_JOB_VTABLE));
        self.pipeline.construct();
        self.turboshaft_data.construct();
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
    pub dispose_on_main_thread: unsafe fn(*mut CodeAssemblerTurboshaftCompilationJob),
    pub emplace_pipeline: unsafe fn(*mut CodeAssemblerTurboshaftCompilationJob, *mut Isolate) -> *mut PipelineImpl,
    pub finalize_code: unsafe fn(*mut CodeAssemblerTurboshaftCompilationJob, *mut Isolate) -> Handle_2<Code>,
}

pub static CODE_ASSEMBLER_TURBOSHAFT_COMPILATION_JOB_VTABLE: rt::Const<(
    rt::VTable<CodeAssemblerTurboshaftCompilationJobVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: CodeAssemblerTurboshaftCompilationJobVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        prepare_job_impl: |p0, p1| unsafe {
            Ptr::new(p0 as *mut CodeAssemblerCompilationJob).prepare_job_impl(Ptr::new(p1)) as u32
        },
        execute_job_impl: |p0, p1, p2| unsafe { (*p0).execute_job_impl(Ptr::new(p1), Ptr::new(p2)) as u32 },
        finalize_job_impl: |p0, p1| unsafe {
            Ptr::new(p0 as *mut CodeAssemblerCompilationJob).finalize_job_impl(Ptr::new(p1)) as u32
        },
        finalize_order: |p0| unsafe { Ptr::new(p0 as *mut CodeAssemblerCompilationJob).finalize_order() },
        dispose_on_main_thread: |p0| unsafe { Ptr::new(p0 as *mut TurbofanCompilationJob).dispose_on_main_thread() },
        emplace_pipeline: |p0, p1| unsafe {
            let p_ = (*p0).emplace_pipeline(Ptr::new(p1));
            p_.raw()
        },
        finalize_code: |p0, p1| unsafe { (*p0).finalize_code(Ptr::new(p1)) },
    },
},));

impl CodeAssemblerTurboshaftCompilationJob {
    #[inline(always)]
    pub unsafe fn delete(&self) {
        ((*self.p().cast::<Ptr<CodeAssemblerTurboshaftCompilationJobVtable>>()).delete)(self.p().raw())
    }

    pub unsafe fn destroy(&self) {
        self.turboshaft_data.destroy();
        self.pipeline.destroy();
        CodeAssemblerCompilationJob::destroy(self);
    }

    pub unsafe fn emplace_pipeline(&self, mut isolate: Ptr<Isolate>) -> Ptr<PipelineImpl> {
        self.pipeline.emplace_with_arg_3::<Self, Self>(Ptr::to(&mut { self.p() }));
        self.turboshaft_data.emplace(
            Ptr::to(&mut self.pipeline.arrow_mut().data.zone_stats()),
            Ptr::to(&mut TurboshaftPipelineKind::CSA),
            isolate.p(),
            Ptr::to(&mut self.pipeline.arrow_mut().data.info()),
            self.assembler_options.p(),
            Ptr::to(&mut self.pipeline.arrow_mut().data.start_source_position()),
        );
        self.pipeline.arrow_mut().pipeline.p()
    }

    pub unsafe fn execute_job_impl(
        &self,
        stats: Ptr<RuntimeCallStats>,
        local_isolate: Ptr<LocalIsolate>,
    ) -> CompilationJobStatus {
        if !self.pipeline.arrow_mut().pipeline.compute_scheduled_graph() {
            return CompilationJobStatus::FAILED;
        }
        // DCHECK_NULL(pipeline->data.frame());
        // DCHECK_NOT_NULL(pipeline->data.schedule());
        let call_descriptor = self.raw_assembler().call_descriptor();
        let mut linkage = Linkage::new(call_descriptor);
        rt::scoped!(
            BuiltinPipeline,
            turboshaft_pipeline = BuiltinPipeline::new(self.turboshaft_data.value_mut_2(), linkage.p())
        );
        check!(
            turboshaft_pipeline.create_graph_from_turbofan(self.pipeline.arrow_mut().data.p(), linkage.p()),
            c"turboshaft_pipeline.CreateGraphFromTurbofan(&pipeline_->data, &linkage)"
        );
        turboshaft_pipeline.optimize_builtin();
        rt::check!(
            eq_value_ptrrtcvoid(rt::scoped(self.pipeline.arrow_mut().data.osr_helper_ptr()).0, Ptr::null()),
            v8_fatal,
            c"(pipeline_->data.osr_helper_ptr()) == nullptr"
        );
        check!(turboshaft_pipeline.generate_code_linkage(linkage.p(), self.pipeline.arrow_mut().data.osr_helper_ptr(), self.jump_opt.get(), self.profile_data, self.initial_graph_hash), c"turboshaft_pipeline.GenerateCode( &linkage, pipeline_->data.osr_helper_ptr(), jump_opt_.get(), profile_data_, initial_graph_hash_)");
        CompilationJobStatus::SUCCEEDED
    }

    pub unsafe fn finalize_code(&self, isolate: Ptr<Isolate>) -> Handle_2<Code> {
        let _scope = rt::scoped(PipelineJobScope::new(
            self.pipeline.arrow_mut().data.p(),
            isolate.counters().runtime_call_stats(),
        ));
        rt::scoped!(
            pipelines::Pipeline,
            turboshaft_pipeline = pipelines::Pipeline::new_no_linkage(self.turboshaft_data.value_mut_2(), NO_LINKAGE)
        );
        rt::object!(
            tracing_scope =
                ContextualVariableScope::<Tracing, Tracing>::construct(self.pipeline.arrow_mut().data.info())
        );
        turboshaft_pipeline.finalize_code(true).to_handle_checked()
    }
}

impl Pipeline {
    pub unsafe fn new_cs_linkage_code_stub_builtin_compilation_job(
        isolate: Ptr<Isolate>,
        builtin: Builtin,
        generator: Ptr<function<*const __policy_storage, *mut CodeAssemblerState>>,
        installer: Ptr<function_5<*const __policy_storage, Builtin, *mut Handle_2<Code>>>,
        assembler_options: Ptr<AssemblerOptions>,
        interface_descriptor: CallDescriptors_Key,
        mut name: Ptr<i8>,
        mut profile_data: Ptr<ProfileDataFromFile>,
        mut finalize_order: i32,
    ) -> unique_ptr<TurbofanCompilationJob, default_delete<TurbofanCompilationJob>> {
        let mut get_call_descriptor = NewCSLinkageCodeStubBuiltinCompilationJobClosure { interface_descriptor };
        unique_ptr::<TurbofanCompilationJob, default_delete<TurbofanCompilationJob>>::from_unique_ptr(Ptr::to(
            &mut rt::scoped(make_unique_with_args_assembler_options(
                isolate,
                builtin,
                generator,
                installer,
                assembler_options,
                get_call_descriptor.p(),
                Ptr::to(&mut CodeKind::BUILTIN),
                name.p(),
                profile_data.p(),
                finalize_order.p(),
            ))
            .0,
        ))
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NewCSLinkageCodeStubBuiltinCompilationJobClosure {
    pub interface_descriptor: CallDescriptors_Key,
}

impl NewCSLinkageCodeStubBuiltinCompilationJobClosure {
    #[inline]
    pub unsafe fn call(&self, zone: Ptr<Zone>) -> Ptr<CallDescriptor> {
        let descriptor = CallInterfaceDescriptor::new(self.interface_descriptor);
        // Ensure descriptor is already initialized.
        rt::dcheck!(0 <= descriptor.get_register_parameter_count());
        Linkage::get_stub_call_descriptor(
            zone,
            descriptor.p(),
            descriptor.get_stack_parameter_count(),
            <Flags<CallDescriptorFlag, u32>>::from_flag_call_descriptor_flag(CallDescriptorFlag::NoFlags),
            <Flags<OperatorProperty, u8>>::from_flag_operator_property(OperatorProperty::NoProperties),
            StubCallMode::CallCodeObject,
        )
    }
}

impl Pipeline {
    pub unsafe fn new_js_linkage_code_stub_builtin_compilation_job(
        isolate: Ptr<Isolate>,
        builtin: Builtin,
        generator: Ptr<function<*const __policy_storage, *mut CodeAssemblerState>>,
        installer: Ptr<function_5<*const __policy_storage, Builtin, *mut Handle_2<Code>>>,
        assembler_options: Ptr<AssemblerOptions>,
        argc: i32,
        mut name: Ptr<i8>,
        mut profile_data: Ptr<ProfileDataFromFile>,
        mut finalize_order: i32,
    ) -> unique_ptr<TurbofanCompilationJob, default_delete<TurbofanCompilationJob>> {
        let mut get_call_descriptor = NewJSLinkageCodeStubBuiltinCompilationJobClosure { argc };
        unique_ptr::<TurbofanCompilationJob, default_delete<TurbofanCompilationJob>>::from_unique_ptr(Ptr::to(
            &mut rt::scoped(make_unique_with_args_assembler_options(
                isolate,
                builtin,
                generator,
                installer,
                assembler_options,
                get_call_descriptor.p(),
                Ptr::to(&mut CodeKind::BUILTIN),
                name.p(),
                profile_data.p(),
                finalize_order.p(),
            ))
            .0,
        ))
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NewJSLinkageCodeStubBuiltinCompilationJobClosure {
    pub argc: i32,
}

impl NewJSLinkageCodeStubBuiltinCompilationJobClosure {
    #[inline]
    pub unsafe fn call(&self, zone: Ptr<Zone>) -> Ptr<CallDescriptor> {
        Linkage::get_js_call_descriptor(
            zone,
            false,
            self.argc,
            <Flags<CallDescriptorFlag, u32>>::from_flag_call_descriptor_flag(CallDescriptorFlag::NoFlags),
            <Flags<OperatorProperty, u8>>::from_flag_operator_property(OperatorProperty::NoProperties),
        )
    }
}

impl Pipeline {
    pub unsafe fn new_bytecode_handler_compilation_job(
        isolate: Ptr<Isolate>,
        builtin: Builtin,
        generator: Ptr<function<*const __policy_storage, *mut CodeAssemblerState>>,
        installer: Ptr<function_5<*const __policy_storage, Builtin, *mut Handle_2<Code>>>,
        assembler_options: Ptr<AssemblerOptions>,
        mut name: Ptr<i8>,
        mut profile_data: Ptr<ProfileDataFromFile>,
        mut finalize_order: i32,
    ) -> unique_ptr<TurbofanCompilationJob, default_delete<TurbofanCompilationJob>> {
        let mut get_call_descriptor = NewBytecodeHandlerCompilationJobClosure { _empty: 0 };
        unique_ptr::<TurbofanCompilationJob, default_delete<TurbofanCompilationJob>>::from_unique_ptr(Ptr::to(
            &mut rt::scoped(make_unique_with_args_assembler_options(
                isolate,
                builtin,
                generator,
                installer,
                assembler_options,
                get_call_descriptor.p(),
                Ptr::to(&mut CodeKind::BYTECODE_HANDLER),
                name.p(),
                profile_data.p(),
                finalize_order.p(),
            ))
            .0,
        ))
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NewBytecodeHandlerCompilationJobClosure {
    pub _empty: u8,
}

impl NewBytecodeHandlerCompilationJobClosure {
    #[inline]
    pub unsafe fn call(&self, zone: Ptr<Zone>) -> Ptr<CallDescriptor> {
        let descriptor = InterpreterDispatchDescriptor::new();
        Linkage::get_stub_call_descriptor(
            zone,
            descriptor.base.base.p(),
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

impl Pipeline {
    pub unsafe fn new_bytecode_handler_compilation_job_tsa(
        isolate: Ptr<Isolate>,
        builtin: Builtin,
        generator: Ptr<function_9<*mut PipelineData, *mut Isolate, *mut Graph, *mut Zone>>,
        installer: Ptr<function_5<*const __policy_storage, Builtin, *mut Handle_2<Code>>>,
        assembler_options: Ptr<AssemblerOptions>,
        mut name: Ptr<i8>,
        mut bytecode_handler_data: BytecodeHandlerData,
        mut profile_data: Ptr<ProfileDataFromFile>,
        mut finalize_order: i32,
    ) -> unique_ptr<TurbofanCompilationJob, default_delete<TurbofanCompilationJob>> {
        let mut get_call_descriptor = NewBytecodeHandlerCompilationJobTSAClosure { _empty: 0 };
        unique_ptr::<TurbofanCompilationJob, default_delete<TurbofanCompilationJob>>::from_unique_ptr(Ptr::to(
            &mut rt::scoped(make_unique_with_args_turboshaft_assembler_builtin_compilation_job(
                isolate,
                builtin,
                generator,
                installer,
                assembler_options,
                get_call_descriptor.p(),
                Ptr::to(&mut CodeKind::BYTECODE_HANDLER),
                name.p(),
                bytecode_handler_data.p(),
                profile_data.p(),
                finalize_order.p(),
            ))
            .0,
        ))
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NewBytecodeHandlerCompilationJobTSAClosure {
    pub _empty: u8,
}

impl NewBytecodeHandlerCompilationJobTSAClosure {
    #[inline]
    pub unsafe fn call(&self, zone: Ptr<Zone>) -> Ptr<CallDescriptor> {
        let descriptor = InterpreterDispatchDescriptor::new();
        Linkage::get_stub_call_descriptor(
            zone,
            descriptor.base.base.p(),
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

impl CodeAssemblerCompilationJob {
    pub unsafe fn new_job_for_testing(
        isolate: Ptr<Isolate>,
        builtin: Builtin,
        generator: Ptr<function<*const __policy_storage, *mut CodeAssemblerState>>,
        installer: Ptr<function_5<*const __policy_storage, Builtin, *mut Handle_2<Code>>>,
        get_call_descriptor: Ptr<function_2<*mut Zone, *mut CallDescriptor>>,
        mut code_kind: CodeKind,
        mut name: Ptr<i8>,
    ) -> unique_ptr<Self, default_delete<Self>> {
        let mut assembler_options = AssemblerOptions::default(isolate);
        unique_ptr::<Self, default_delete<Self>>::from_unique_ptr(Ptr::to(
            &mut rt::scoped(make_unique_with_args_code_assembler_turboshaft_compilation_job(
                isolate,
                builtin,
                generator,
                installer,
                assembler_options.p(),
                get_call_descriptor,
                code_kind.p(),
                name.p(),
                Ptr::to(&mut Ptr::null()),
                Ptr::to(&mut -1),
            ))
            .0,
        ))
    }
}

impl Pipeline {
    pub unsafe fn generate_code_for_turboshaft_builtin(
        turboshaft_data: Ptr<PipelineData>,
        call_descriptor: Ptr<CallDescriptor>,
        builtin: Builtin,
        debug_name: Ptr<i8>,
        mut profile_data: Ptr<ProfileDataFromFile>,
    ) -> MaybeHandle<Code> {
        rt::dcheck!(builtin == turboshaft_data.info().builtin());
        let isolate = turboshaft_data.isolate();
        let mut linkage = Linkage::new(call_descriptor);
        // Initialize JumpOptimizationInfo if required.
        rt::object!(jump_opt = JumpOptimizationInfo::construct());
        let should_optimize_jumps = isolate.serializer_enabled()
            && V8_FLAGS.turbo_rewrite_far_jumps.to_value()
            && !V8_FLAGS.turbo_profiling.to_value()
            && V8_FLAGS.dump_builtins_hashes_to_file.to_value().is_null();
        let jump_optimization_info: Ptr<JumpOptimizationInfo> =
            if should_optimize_jumps { jump_opt } else { Ptr::null() };
        let _scope = rt::scoped(PipelineJobScope::with_turboshaft_data(
            turboshaft_data,
            isolate.counters().runtime_call_stats(),
        ));
        let _pipeline_statistics = rt::scoped(unique_ptr::<
            TurbofanPipelineStatistics,
            default_delete<TurbofanPipelineStatistics>,
        >::with_ptr(create_pipeline_statistics(
            DirectHandle::from_handle(Handle_2::<Script>::null()),
            turboshaft_data.info(),
            isolate,
            turboshaft_data.zone_stats(),
        )));
        rt::scoped!(BuiltinPipeline, turboshaft_pipeline = BuiltinPipeline::new(turboshaft_data, linkage.p()));
        let info = turboshaft_data.info();
        if info.trace_turbo_graph() || info.trace_turbo_json() {
            rt::scoped!(string, name_buffer = string::with_value(c"TSA: ".p(), rt::zeroed!(allocator<i8>)));
            name_buffer.add_assign_2(debug_name);
            turboshaft_pipeline.print_graph(name_buffer.c_str());
        }
        // Validate pgo profile.
        let initial_graph_hash = compute_initial_graph_hash(builtin, profile_data, turboshaft_data.graph());
        profile_data = validate_profile_data(profile_data, initial_graph_hash, debug_name);
        turboshaft_pipeline.optimize_builtin();
        check!(
            turboshaft_pipeline.generate_code_linkage(
                linkage.p(),
                shared_ptr::new(),
                jump_optimization_info,
                profile_data,
                initial_graph_hash
            ),
            c"turboshaft_pipeline.GenerateCode(&linkage, {}, jump_optimization_info, profile_data, initial_graph_hash)"
        );
        turboshaft_pipeline.finalize_code(true)
    }

    pub unsafe fn generate_code_for_testing_pipeline_data(
        turboshaft_data: Ptr<PipelineData>,
        call_descriptor: Ptr<CallDescriptor>,
        debug_name: Ptr<i8>,
    ) -> MaybeHandle<Code> {
        let isolate = turboshaft_data.isolate();
        let mut linkage = Linkage::new(call_descriptor);
        let _scope = rt::scoped(PipelineJobScope::with_turboshaft_data(
            turboshaft_data,
            isolate.counters().runtime_call_stats(),
        ));
        let _pipeline_statistics = rt::scoped(unique_ptr::<
            TurbofanPipelineStatistics,
            default_delete<TurbofanPipelineStatistics>,
        >::with_ptr(create_pipeline_statistics(
            DirectHandle::from_handle(Handle_2::<Script>::null()),
            turboshaft_data.info(),
            isolate,
            turboshaft_data.zone_stats(),
        )));
        rt::scoped!(BuiltinPipeline, turboshaft_pipeline = BuiltinPipeline::new(turboshaft_data, linkage.p()));
        let info = turboshaft_data.info();
        if info.trace_turbo_graph() || info.trace_turbo_json() {
            rt::scoped!(string, name_buffer = string::with_value(c"Testing: ".p(), rt::zeroed!(allocator<i8>)));
            name_buffer.add_assign_2(debug_name);
            turboshaft_pipeline.print_graph(name_buffer.c_str());
        }
        turboshaft_pipeline.optimize_builtin();
        check!(
            turboshaft_pipeline.generate_code_linkage(linkage.p(), shared_ptr::new(), Ptr::null(), Ptr::null(), 0),
            c"turboshaft_pipeline.GenerateCode(&linkage, {}, nullptr, nullptr, 0)"
        );
        turboshaft_pipeline.finalize_code(true)
    }
}

pub unsafe fn wrapper_compilation_result(
    ret: Ptr<WasmCompilationResult>,
    code_generator: Ptr<CodeGenerator>,
    call_descriptor: Ptr<CallDescriptor>,
    kind: CodeKind,
) {
    ret.construct();
    let _result = rt::guard(ret);
    code_generator.masm().get_code_with_safepoint_table_builder(
        Ptr::null(),
        ret.code_desc.p(),
        code_generator.safepoint_table_builder().cast(),
        code_generator.handler_table_offset() as i32,
    );
    ret.instr_buffer.assign_move::<(), (), ()>(Ptr::to(&mut rt::scoped(code_generator.masm().release_buffer()).0));
    {
        rt::object!(UniqueArray<u8>, t = code_generator.get_source_position_table());
        ret.source_positions.assign(t);
    }
    {
        rt::object!(UniqueArray<u8>, t = code_generator.get_trapping_instructions_data());
        ret.trapping_instructions_data.assign(t);
    }
    ret.m().frame_slot_count = code_generator.frame().get_total_frame_slot_count() as u32;
    ret.m().tagged_parameter_slots = call_descriptor.get_tagged_parameter_slots();
    ret.m().result_tier = ExecutionTier::Turbofan;
    if matches!(kind, CodeKind::WASM_TO_JS_FUNCTION) {
        ret.m().kind = WasmCompilationResultKind::WasmToJsWrapper;
    } else if matches!(kind, CodeKind::WASM_STACK_ENTRY) {
        ret.m().kind = WasmCompilationResultKind::StackEntryWrapper;
    }
    core::mem::forget(_result);
}

pub unsafe fn trace_finish_wrapper_compilation(
    info: Ptr<OptimizedCompilationInfo>,
    code_tracer: Ptr<CodeTracer>,
    result: Ptr<WasmCompilationResult>,
    code_generator: Ptr<CodeGenerator>,
) {
    if info.trace_turbo_json() {
        rt::object!(json_of = TurboJsonFile::construct(info, ios_base::APP));
        print_str(
            print_block_starts_as_json(
                print_str(json_of.cast(), c"{\"name\":\"disassembly\",\"type\":\"disassembly\"".p()),
                BlockStartsAsJSON { block_starts: code_generator.block_starts() },
            ),
            c"\"data\":\"".p(),
        );
        print_str(json_of.cast(), c"\"}\n]".p());
        print_str(json_of.cast(), c"\n}".p());
    }
    if info.trace_turbo_json() || info.trace_turbo_graph() {
        rt::object!(tracing_scope = StreamScope::construct(code_tracer));
        print_str(
            print_str(
                print_str(
                    print_str(tracing_scope.stream(), c"---------------------------------------------------\n".p()),
                    c"Finished compiling method ".p(),
                ),
                rt::scoped(info.get_debug_name()).0.get(),
            ),
            c" using TurboFan".p(),
        )
        .shl(Some(endl_plain));
    }
}

impl Pipeline {
    pub unsafe fn generate_code_for_wasm_native_stub_from_turboshaft(
        ret: Ptr<WasmCompilationResult>,
        sig: Ptr<CanonicalSig>,
        wrapper_info: WrapperCompilationInfo,
        debug_name: Ptr<i8>,
        options: Ptr<AssemblerOptions>,
        callable: DirectHandle<JSReceiver>,
    ) {
        let wasm_engine = get_wasm_engine();
        rt::object!(
            zone = Zone::construct(wasm_engine.allocator(), c"GenerateCodeForWasmNativeStubFromTurboshaft".p())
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
        let mut call_descriptor = get_wasm_call_descriptor::<CanonicalValueType>(zone, sig.cast(), call_kind, false);
        if !is64() {
            call_descriptor = get_i32_wasm_call_descriptor(zone, call_descriptor);
        }
        let mut linkage = Linkage::new(call_descriptor);
        rt::object!(
            info = OptimizedCompilationInfo::construct(
                string_view::from_value(debug_name),
                zone,
                wrapper_info.code_kind,
                builtin::NoBuiltinId
            )
        );
        rt::object!(zone_stats = ZoneStats::construct(wasm_engine.allocator()));
        rt::object!(
            data = TFPipelineData::construct_with_info(
                zone_stats,
                info,
                Ptr::null(),
                get_wasm_engine().allocator(),
                Ptr::null(),
                Ptr::null(),
                Ptr::null(),
                Ptr::null(),
                Ptr::null(),
                Ptr::null(),
                options,
                Ptr::null()
            )
        );
        rt::scoped!(unique_ptr<TurbofanPipelineStatistics, default_delete<TurbofanPipelineStatistics>>, pipeline_statistics = unique_ptr::<TurbofanPipelineStatistics, default_delete<TurbofanPipelineStatistics>>::new());
        if V8_FLAGS.turbo_stats.to_value() || V8_FLAGS.turbo_stats_nvp.to_value() {
            pipeline_statistics.reset::<(), (), (), ()>({
                let p = Malloced::operator_new(size_of::<TurbofanPipelineStatistics>())
                    .cast::<TurbofanPipelineStatistics>();
                p.construct(info, wasm_engine.get_or_create_turbo_statistics(), zone_stats);
                p
            });
            pipeline_statistics.begin_phase_kind(c"V8.WasmStubCodegen".p());
        }
        trace_wrapper_compilation_str(c"Turboshaft".p(), info, data);
        let mut pipeline = PipelineImpl::new(data);
        rt::object!(
            turboshaft_data = PipelineData::construct(
                zone_stats,
                TurboshaftPipelineKind::Wasm,
                Ptr::null(),
                info,
                options,
                NO_SOURCE_POSITION
            )
        );
        turboshaft_data.set_is_wasm_wrapper(sig);
        turboshaft_data.initialize_graph_component(Ptr::null(), GraphOrigin::PureTurboshaft);
        build_wasm_wrapper(turboshaft_data, turboshaft_data.graph(), sig, wrapper_info, callable);
        let mut code_tracer: Ptr<CodeTracer> = Ptr::null();
        if info.trace_turbo_json() || info.trace_turbo_graph() {
            // NOTE: We must not call `get_code_tracer` if tracing is not enabled,
            // because it may not yet be initialized then and doing so from the
            // background thread is not threadsafe.
            code_tracer = data.get_code_tracer();
        }
        print_turboshaft_graph(turboshaft_data, code_tracer, c"Graph generation".p());
        // Skip the LoopUnrolling, WasmGCOptimize and WasmLowering phases for
        // wrappers.
        // TODO(14108): Do we need value numbering if wasm_opt is turned off?
        rt::scoped!(pipelines::Pipeline, turboshaft_pipeline = pipelines::Pipeline::new(turboshaft_data, linkage.p()));
        if FlagValues::WASM_OPT.to_value() {
            check!(
                turboshaft_pipeline.run_wasm_optimize_phase(),
                c"turboshaft_pipeline.Run<turboshaft::WasmOptimizePhase>()"
            );
        }
        if !is64() {
            check!(
                turboshaft_pipeline.run_int64_lowering_phase(),
                c"turboshaft_pipeline.Run<turboshaft::Int64LoweringPhase>()"
            );
        }
        check!(
            turboshaft_pipeline.run_wasm_dead_code_elimination_phase(),
            c"turboshaft_pipeline.Run<turboshaft::WasmDeadCodeEliminationPhase>()"
        );
        if V8_FLAGS.turboshaft_enable_debug_features.to_value() {
            // This phase has to run very late to allow all previous phases to use
            // debug features.
            check!(
                turboshaft_pipeline.run_debug_feature_lowering_phase(),
                c"turboshaft_pipeline.Run<turboshaft::DebugFeatureLoweringPhase>()"
            );
        }
        data.begin_phase_kind(c"V8.InstructionSelection".p());
        let success = generate_code_from_turboshaft_graph(
            linkage.p(),
            turboshaft_pipeline.p(),
            pipeline.p(),
            data.osr_helper_ptr(),
        );
        check!(success, c"success");
        wrapper_compilation_result(ret, turboshaft_data.code_generator(), call_descriptor, wrapper_info.code_kind);
        let _result = rt::guard(ret);
        // DCHECK(result.succeeded());
        trace_finish_wrapper_compilation(info, code_tracer, ret, turboshaft_data.code_generator());
        core::mem::forget(_result);
    }
}

pub unsafe fn serialize_inlining_positions(
    ret: Ptr<UniqueArray<u8>>,
    positions: Ptr<ZoneVector<WasmInliningPosition>>,
) {
    let entry_size: usize = size_of::<i32>() + size_of::<bool>() + size_of::<SourcePosition>();
    UniqueArray::make(ret, positions.size().wrapping_mul(entry_size));
    let _result = rt::guard(ret);
    let mut iter = ret.begin();
    for at_1 in rt::each(positions.begin(), positions.end()) {
        let parts = at_1;
        let index_size: usize = size_of::<i32>();
        rt::memcpy(iter.cast::<rt::c_void>(), parts.inlinee_func_index.p().cast::<rt::c_void>(), index_size);
        iter = iter.add(index_size);
        let was_tail_call_size: usize = size_of::<bool>();
        rt::memcpy(iter.cast::<rt::c_void>(), parts.was_tail_call.p().cast::<rt::c_void>(), was_tail_call_size);
        iter = iter.add(was_tail_call_size);
        let pos_size: usize = size_of::<SourcePosition>();
        rt::memcpy(iter.cast::<rt::c_void>(), parts.caller_pos.p().cast::<rt::c_void>(), pos_size);
        iter = iter.add(pos_size);
    }
    // DCHECK_EQ(iter, result.end());
    core::mem::forget(_result);
}

impl Pipeline {
    pub unsafe fn generate_wasm_code(
        ret: Ptr<WasmCompilationResult>,
        env: Ptr<CompilationEnv>,
        compilation_data: Ptr<WasmCompilationData>,
        detected: Ptr<WasmDetectedFeatures>,
        counter_updates: Ptr<DelayedCounterUpdates>,
    ) {
        let wasm_engine = get_wasm_engine();
        let module = env.module;
        let mut start_time = TimeTicks::new();
        if V8_FLAGS.trace_wasm_compilation_times.to_value() {
            start_time = TimeTicks::now();
        }
        rt::object!(zone_stats = ZoneStats::construct(wasm_engine.allocator()));
        rt::object!(graph_zone = Zone::construct(wasm_engine.allocator(), c"GenerateWasmCode".p()));
        rt::object!(
            info = OptimizedCompilationInfo::construct(
                get_debug_name(
                    graph_zone,
                    env.module,
                    compilation_data.wire_bytes_storage,
                    compilation_data.func_index
                ),
                graph_zone,
                CodeKind::WASM_FUNCTION,
                builtin::NoBuiltinId
            )
        );
        if info.trace_turbo_json() {
            rt::object!(tcf = TurboCfgFile::construct(Ptr::null()));
            print_as_c1_v_compilation(tcf.cast(), Ptr::to(&mut AsC1VCompilation::new(info)));
        }
        // TODO(nicohartmann): We should not allocate TurboFan graph(s) here but
        // instead use only Turboshaft.
        let mcgraph = graph_zone.make_machine_graph(
            graph_zone.make_tf_graph(graph_zone),
            graph_zone.make_common_operator_builder(graph_zone),
            graph_zone.make_machine_operator_builder(
                graph_zone,
                MachineType::PointerRepresentation(),
                InstructionSelector::supported_machine_operator_flags(),
                InstructionSelector::alignment_requirements(),
            ),
        );
        if info.trace_turbo_json() {
            compilation_data.m().node_origins = graph_zone.make_node_origin_table_tf_graph(mcgraph.graph());
        }
        compilation_data.m().source_positions = mcgraph.zone().make_source_position_table(mcgraph.graph());
        let mut call_descriptor =
            get_wasm_call_descriptor(graph_zone, compilation_data.func_body.sig, WasmCallKind::WasmFunction, false);
        rt::scoped!(unique_ptr<TurbofanPipelineStatistics, default_delete<TurbofanPipelineStatistics>>, pipeline_statistics = unique_ptr::<TurbofanPipelineStatistics, default_delete<TurbofanPipelineStatistics>>::with_ptr(create_pipeline_statistics_wasm_compilation_data(compilation_data, module, info, zone_stats)));
        let options = wasm_assembler_options();
        rt::object!(
            data = TFPipelineData::construct_with_wasm_engine(
                zone_stats,
                wasm_engine,
                info,
                mcgraph,
                pipeline_statistics.get(),
                compilation_data.source_positions,
                compilation_data.node_origins,
                options.p()
            )
        );
        let mut pipeline = PipelineImpl::new(data);
        if data.info().trace_turbo_json() || data.info().trace_turbo_graph() {
            rt::object!(tracing_scope = StreamScope::construct(data.get_code_tracer()));
            print_str(
                print_str(
                    print_str(
                        print_str(tracing_scope.stream(), c"---------------------------------------------------\n".p()),
                        c"Begin compiling method ".p(),
                    ),
                    rt::scoped(data.info().get_debug_name()).0.get(),
                ),
                c" using Turboshaft".p(),
            )
            .shl(Some(endl_plain));
        }
        if mcgraph.machine().is32() {
            call_descriptor = get_i32_wasm_call_descriptor(mcgraph.zone(), call_descriptor);
        }
        let mut linkage = Linkage::new(call_descriptor);
        rt::object!(inlining_positions_zone = Zone::construct(wasm_engine.allocator(), c"GenerateWasmCode".p()));
        let mut inlining_positions = ZoneVector::<WasmInliningPosition>::new(inlining_positions_zone);
        let mut function_coverage_data: Ptr<WasmFunctionCoverageData> = Ptr::null();
        if V8_FLAGS.wasm_code_coverage.to_value() {
            // DCHECK_NOT_NULL(env->module_coverage_data);
            let declared_function_index = wasm_module::declared_function_index(env.module, compilation_data.func_index);
            function_coverage_data =
                env.module_coverage_data.get_function_coverage_data(declared_function_index as usize);
            if function_coverage_data.is_null() {
                // There can be a race here, if another thread finds that
                // get_function_coverage_data() returns nullptr, but in that case we would
                // just waste some time calling compute_basic_blocks().
                let func_body_size =
                    rt::ptr_diff(compilation_data.func_body.end, compilation_data.func_body.start) as usize;
                let basic_block_calculator = BasicBlockCalculator::new(
                    graph_zone,
                    Vector::with_data(compilation_data.func_body.start, func_body_size),
                );
                basic_block_calculator.compute_basic_blocks();
                function_coverage_data = env
                    .module_coverage_data
                    .install_coverage_data(declared_function_index, basic_block_calculator.get_code_ranges());
            }
        }
        rt::object!(
            turboshaft_data = PipelineData::construct(
                zone_stats,
                TurboshaftPipelineKind::Wasm,
                Ptr::null(),
                info,
                options.p(),
                NO_SOURCE_POSITION
            )
        );
        turboshaft_data.set_pipeline_statistics(pipeline_statistics.get());
        let sig = compilation_data.func_body.sig;
        turboshaft_data.set_is_wasm_function(env.module, sig);
        rt::dcheck!(!turboshaft_data.wasm_module().is_null());
        // TODO(nicohartmann): This only works here because source positions are not
        // actually allocated inside the graph zone of TFPipelineData. We should
        // properly allocate source positions inside Turboshaft's graph zone right
        // from the beginning.
        turboshaft_data.initialize_graph_component(data.source_positions(), GraphOrigin::PureTurboshaft);
        build_ts_graph(
            turboshaft_data,
            env,
            detected,
            turboshaft_data.graph(),
            compilation_data.func_body,
            compilation_data.wire_bytes_storage,
            compilation_data.validate_callees,
            compilation_data.assumptions.p(),
            inlining_positions.p(),
            compilation_data.func_index,
            function_coverage_data,
            counter_updates,
        );
        let mut code_tracer: Ptr<CodeTracer> = Ptr::null();
        if turboshaft_data.info().trace_turbo_graph() {
            // NOTE: We must not call `get_code_tracer` if tracing is not enabled,
            // because it may not yet be initialized then and doing so from the
            // background thread is not threadsafe.
            code_tracer = data.get_code_tracer();
        }
        print_turboshaft_graph(turboshaft_data, code_tracer, c"Graph generation".p());
        data.begin_phase_kind(c"V8.WasmOptimization".p());
        rt::scoped!(pipelines::Pipeline, turboshaft_pipeline = pipelines::Pipeline::new(turboshaft_data, linkage.p()));
        if V8_FLAGS.wasm_revectorize.to_value() {
            let cpu_feature_support =
                CpuFeatures::is_supported(CpuFeature::AVX) && CpuFeatures::is_supported(CpuFeature::AVX2);
            if cpu_feature_support && detected.has_simd() {
                if V8_FLAGS.trace_wasm_revectorize.to_value() {
                    print_str(
                        print_str(cout.p(), c"Begin revec function ".p()),
                        rt::scoped(data.info().get_debug_name()).0.get(),
                    )
                    .shl(Some(endl_plain));
                }
                check!(
                    turboshaft_pipeline.run_wasm_revec_phase(),
                    c"turboshaft_pipeline.Run<turboshaft::WasmRevecPhase>()"
                );
                if V8_FLAGS.trace_wasm_revectorize.to_value() {
                    print_str(
                        print_str(cout.p(), c"Finished revec function ".p()),
                        rt::scoped(data.info().get_debug_name()).0.get(),
                    )
                    .shl(Some(endl_plain));
                }
                // Report the percentage of this function's SIMD128 operations that were
                // combined into SIMD256. Recorded via {counter_updates} because
                // compilation may run on a background thread with no current isolate.
                counter_updates.add_sample(
                    rt::MemberFn::new(
                        Counters::wasm_revec_conversion_percent_plain as unsafe fn(*mut Counters) -> *mut Histogram,
                    ),
                    turboshaft_data.wasm_revec_percent(),
                );
            }
        }
        if V8_FLAGS.wasm_random_rescheduling.to_value() {
            check!(
                turboshaft_pipeline.run_random_rescheduling_phase(),
                c"turboshaft_pipeline.Run<turboshaft::RandomReschedulingPhase>()"
            );
        }
        let uses_wasm_gc_features = detected.has_gc()
            || detected.has_typed_funcref()
            || detected.has_stringref()
            || detected.has_imported_strings()
            || detected.has_imported_strings_utf8();
        if V8_FLAGS.wasm_loop_peeling.to_value() && uses_wasm_gc_features {
            check!(
                turboshaft_pipeline.run_loop_peeling_phase(),
                c"turboshaft_pipeline.Run<turboshaft::LoopPeelingPhase>()"
            );
        }
        if V8_FLAGS.wasm_loop_unrolling.to_value() {
            // TODO(384870251): Note that if we don't run this, subsequent analyses and
            // optimizations (DCE, decompression optimization) can run much slower.
            check!(
                turboshaft_pipeline.run_loop_unrolling_phase(),
                c"turboshaft_pipeline.Run<turboshaft::LoopUnrollingPhase>()"
            );
        }
        if FlagValues::WASM_OPT.to_value() && uses_wasm_gc_features {
            check!(
                turboshaft_pipeline.run_wasm_gc_optimize_phase(),
                c"turboshaft_pipeline.Run<turboshaft::WasmGCOptimizePhase>()"
            );
        }
        // TODO(mliedtke): This phase could be merged with the WasmGCOptimizePhase
        // if wasm_opt is enabled to improve compile time. Consider potential code
        // size increase.
        // TODO(384870251,dmercardier): Run a CopyingPhase with LoopFinder to
        // improve block ordering, independent of loop unrolling.
        check!(
            turboshaft_pipeline.run_wasm_lowering_phase(),
            c"turboshaft_pipeline.Run<turboshaft::WasmLoweringPhase>()"
        );
        // TODO(14108): Do we need value numbering if wasm_opt is turned off?
        if FlagValues::WASM_OPT.to_value() {
            check!(
                turboshaft_pipeline.run_wasm_optimize_phase(),
                c"turboshaft_pipeline.Run<turboshaft::WasmOptimizePhase>()"
            );
        }
        if mcgraph.machine().is32() {
            check!(
                turboshaft_pipeline.run_int64_lowering_phase(),
                c"turboshaft_pipeline.Run<turboshaft::Int64LoweringPhase>()"
            );
        }
        check!(
            turboshaft_pipeline.run_wasm_dead_code_elimination_phase(),
            c"turboshaft_pipeline.Run<turboshaft::WasmDeadCodeEliminationPhase>()"
        );
        if V8_FLAGS.turboshaft_enable_debug_features.to_value() {
            // This phase has to run very late to allow all previous phases to use
            // debug features.
            check!(
                turboshaft_pipeline.run_debug_feature_lowering_phase(),
                c"turboshaft_pipeline.Run<turboshaft::DebugFeatureLoweringPhase>()"
            );
        }
        data.begin_phase_kind(c"V8.InstructionSelection".p());
        // Instruction selection for JavaScript may fail, but for Wasm we should
        // always succeed (e.g., by enforcing limits in earlier phases).
        check!(
            generate_code_from_turboshaft_graph(
                linkage.p(),
                turboshaft_pipeline.p(),
                pipeline.p(),
                data.osr_helper_ptr()
            ),
            c"GenerateCodeFromTurboshaftGraph(&linkage, turboshaft_pipeline, &pipeline, data.osr_helper_ptr())"
        );
        let code_generator = turboshaft_data.code_generator();
        let _cmp = matches!(code_generator.result(), CodeGenResult::Success);
        rt::check!(_cmp, v8_fatal, c"code_generator->result() == CodeGenerator::kSuccess");
        ret.construct();
        let _result = rt::guard(ret);
        code_generator.masm().get_code_with_safepoint_table_builder(
            Ptr::null(),
            ret.code_desc.p(),
            code_generator.safepoint_table_builder().cast(),
            code_generator.handler_table_offset() as i32,
        );
        ret.instr_buffer.assign_move::<(), (), ()>(Ptr::to(&mut rt::scoped(code_generator.masm().release_buffer()).0));
        ret.m().frame_slot_count = code_generator.frame().get_total_frame_slot_count() as u32;
        ret.m().tagged_parameter_slots = call_descriptor.get_tagged_parameter_slots();
        {
            rt::object!(UniqueArray<u8>, t = code_generator.get_source_position_table());
            ret.source_positions.assign(t);
        }
        {
            rt::object!(UniqueArray<u8>, t = serialize_inlining_positions(inlining_positions.p()));
            ret.inlining_positions.assign(t);
        }
        {
            rt::object!(UniqueArray<u8>, t = code_generator.get_trapping_instructions_data());
            ret.trapping_instructions_data.assign(t);
        }
        {
            rt::object!(UniqueArray<u8>, t = code_generator.generate_wasm_deoptimization_data());
            ret.deopt_data.assign(t);
        }
        ret.m().result_tier = ExecutionTier::Turbofan;
        {
            rt::object!(UniqueArray<u8>, t = code_generator.generate_wasm_effect_handlers());
            ret.effect_handlers.assign(t);
        }
        if data.info().trace_turbo_json() {
            rt::object!(json_of = TurboJsonFile::construct(data.info(), ios_base::APP));
            print_str(
                print_block_starts_as_json(
                    print_str(json_of.cast(), c"{\"name\":\"disassembly\",\"type\":\"disassembly\"".p()),
                    BlockStartsAsJSON { block_starts: code_generator.block_starts() },
                ),
                c"\"data\":\"".p(),
            );
            print_str(json_of.cast(), c"\"}\n],\n".p());
            json_print_all_source_with_positions_wasm(
                json_of.cast(),
                module,
                compilation_data.wire_bytes_storage,
                vector_of(inlining_positions.p()),
            );
            print_str(json_of.cast(), c"}".p());
            print_str(json_of.cast(), c"\n}".p());
        }
        if data.info().trace_turbo_json() || data.info().trace_turbo_graph() {
            rt::object!(tracing_scope = StreamScope::construct(data.get_code_tracer()));
            print_str(
                print_str(
                    print_str(
                        print_str(tracing_scope.stream(), c"---------------------------------------------------\n".p()),
                        c"Finished compiling method ".p(),
                    ),
                    rt::scoped(data.info().get_debug_name()).0.get(),
                ),
                c" using Turboshaft".p(),
            )
            .shl(Some(endl_plain));
        }
        if V8_FLAGS.trace_wasm_compilation_times.to_value() {
            let time = TimeTicks::now().sub(start_time);
            let codesize = ret.code_desc.body_size();
            rt::object!(t = StdoutStream::construct());
            let a = shl::<_, 7>(
                shl_2(
                    shl::<_, 11>(
                        shl_2(
                            shl::<_, 28>(
                                shl_2(
                                    shl::<_, 4>(
                                        shl_2(
                                            shl::<_, 10>(
                                                shl_2(
                                                    shl::<_, 23>(
                                                        shl_2(
                                                            shl::<_, 2>(
                                                                shl_2::<_, Ptr<rt::c_void>>(
                                                                    shl::<_, 19>(
                                                                        t,
                                                                        Ptr::new(rt::literal(b"Compiled function \0")),
                                                                    ),
                                                                    module.cast(),
                                                                ),
                                                                Ptr::new(rt::literal(b"#\0")),
                                                            ),
                                                            compilation_data.func_index,
                                                        ),
                                                        Ptr::new(rt::literal(b" using TurboFan, took \0")),
                                                    ),
                                                    time.in_microseconds(),
                                                ),
                                                c" μs and ".p().cast(),
                                            ),
                                            zone_stats.get_max_allocated_bytes(),
                                        ),
                                        Ptr::new(rt::literal(b" / \0")),
                                    ),
                                    zone_stats.get_total_allocated_bytes(),
                                ),
                                Ptr::new(rt::literal(b" max/total bytes; bodysize \0")),
                            ),
                            compilation_data.body_size(),
                        ),
                        Ptr::new(rt::literal(b" codesize \0")),
                    ),
                    codesize,
                ),
                Ptr::new(rt::literal(b" name \0")),
            );
            rt::scoped!(UniquePtrArray<DefaultDeleteArray<[i8; 0]>, i8>, t_2 = data.info().get_debug_name());
            shl_4(a, t_2.get()).cast::<ostream>().shl(Some(endl_plain));
        }
        if compilation_data.body_size() >= (100 * KB) as usize {
            let zone_bytes = zone_stats.get_max_allocated_bytes();
            counter_updates.add_sample(
                rt::MemberFn::new(
                    Counters::wasm_compile_huge_function_peak_memory_bytes_plain
                        as unsafe fn(*mut Counters) -> *mut Histogram,
                ),
                (MAX_INT as usize).min(zone_bytes) as i32,
            );
        }
        // Add a "0 deopts" sample for the first tier-up of a function that contains
        // any deopt data. This indicates a baseline of how many functions can
        // potentially deopt, so that the statistics of having x functions that
        // deopted at least once becomes more meaningful.
        if !ret.deopt_data.empty() {
            // DCHECK(v8_flags.wasm_deopt);
            let is_first_tierup: bool = {
                let feedback = module.type_feedback.p();
                let _mutex_guard = rt::scoped(MutexGuard::new(feedback.mutex.p()));
                !feedback.deopt_count_for_function.contains(Ptr::to(&mut (compilation_data.func_index as u32)))
            };
            if is_first_tierup {
                counter_updates.add_sample(
                    rt::MemberFn::new(
                        Counters::wasm_deopts_per_function_plain as unsafe fn(*mut Counters) -> *mut Histogram,
                    ),
                    0,
                );
            }
        }
        // DCHECK(result.succeeded());
        core::mem::forget(_result);
    }

    pub unsafe fn generate_code_for_testing(
        info: Ptr<OptimizedCompilationInfo>,
        isolate: Ptr<Isolate>,
    ) -> MaybeHandle<Code> {
        rt::object!(zone_stats = ZoneStats::construct(isolate.allocator()));
        rt::scoped!(unique_ptr<TurbofanPipelineStatistics, default_delete<TurbofanPipelineStatistics>>, pipeline_statistics = unique_ptr::<TurbofanPipelineStatistics, default_delete<TurbofanPipelineStatistics>>::with_ptr(create_pipeline_statistics(DirectHandle::from_handle(Handle_2::<Script>::null()), info, isolate, zone_stats)));
        rt::object!(data = TFPipelineData::construct(zone_stats, isolate, info, pipeline_statistics.get()));
        let mut linkage = Linkage::new(Linkage::compute_incoming(data.instruction_zone(), info));
        rt::object!(
            turboshaft_data = PipelineData::construct(
                zone_stats,
                TurboshaftPipelineKind::JS,
                isolate,
                info,
                Ptr::to(&mut AssemblerOptions::default(isolate)),
                NO_SOURCE_POSITION
            )
        );
        turboshaft_data.set_pipeline_statistics(pipeline_statistics.get());
        let _scope = rt::scoped(PipelineJobScope::new(data, isolate.counters().runtime_call_stats()));
        let mut pipeline = PipelineImpl::new(data);
        rt::scoped!(pipelines::Pipeline, turboshaft_pipeline = pipelines::Pipeline::new(turboshaft_data, linkage.p()));
        {
            rt::object!(compilation_scope = CompilationHandleScope::construct(isolate, info));
            info.reopen_and_canonicalize_handles_in_new_scope(isolate);
            trace_begin_compilation(info, isolate);
            if !pipeline.initialize_heap_broker(info.canonical_handle(info.native_context(), isolate)) {
                return MaybeHandle::new();
            }
        }
        let _local_isolate_scope =
            rt::scoped(LocalIsolateScope::new(data.broker(), info, isolate.main_thread_local_isolate()));
        turboshaft_data.initialize_broker_and_dependencies(data.broker_ptr(), data.dependencies());
        if V8_FLAGS.turbolev.to_value() {
            if !turboshaft_pipeline.create_graph_with_maglev(linkage.p()) {
                return MaybeHandle::new();
            }
        } else {
            if !pipeline.create_graph(linkage.p()) {
                return MaybeHandle::new();
            }
            // We selectively Unpark inside optimize_turbofan_graph.
            if !pipeline.optimize_turbofan_graph(linkage.p()) {
                return MaybeHandle::new();
            }
            // We convert the turbofan graph to turboshaft.
            if !turboshaft_pipeline.create_graph_from_turbofan(data, linkage.p()) {
                data.end_phase_kind();
                return MaybeHandle::new();
            }
        }
        if !turboshaft_pipeline.optimize_turboshaft_graph(linkage.p()) {
            return MaybeHandle::new();
        }
        let success = generate_code_from_turboshaft_graph(
            linkage.p(),
            turboshaft_pipeline.p(),
            pipeline.p(),
            data.osr_helper_ptr(),
        );
        if !success {
            return MaybeHandle::new();
        }
        let mut code = Handle_2::<Code>::new();
        if turboshaft_pipeline.finalize_code(true).to_handle(code.p()) && turboshaft_pipeline.commit_dependencies(code)
        {
            return MaybeHandle::from_handle(code);
        }
        MaybeHandle::new()
    }
}

pub unsafe fn generate_code_for_testing_helper(
    info: Ptr<OptimizedCompilationInfo>,
    isolate: Ptr<Isolate>,
    call_descriptor: Ptr<CallDescriptor>,
    graph: Ptr<TFGraph>,
    options: Ptr<AssemblerOptions>,
    schedule: Ptr<Schedule>,
    finalize: impl Fn(Ptr<pipelines::Pipeline>, Ptr<PipelineData>) -> MaybeHandle<Code> + Copy,
) -> MaybeHandle<Code> {
    // Construct a pipeline for scheduling and code generation.
    let mut linkage = Linkage::new(call_descriptor);
    rt::object!(zone_stats = ZoneStats::construct(isolate.allocator()));
    let node_positions = info.zone().make_node_origin_table_tf_graph(graph);
    rt::object!(
        data = TFPipelineData::construct_with_info(
            zone_stats,
            info,
            isolate,
            isolate.allocator(),
            graph,
            Ptr::null(),
            schedule,
            Ptr::null(),
            node_positions,
            Ptr::null(),
            options,
            Ptr::null()
        )
    );
    let pipeline_kind: TurboshaftPipelineKind =
        if options.is_wasm { TurboshaftPipelineKind::Wasm } else { TurboshaftPipelineKind::CSA };
    rt::object!(
        turboshaft_data =
            PipelineData::construct(zone_stats, pipeline_kind, isolate, info, options, NO_SOURCE_POSITION)
    );
    let _scope = rt::scoped(PipelineJobScope::new(data, isolate.counters().runtime_call_stats()));
    rt::scoped!(unique_ptr<TurbofanPipelineStatistics, default_delete<TurbofanPipelineStatistics>>, pipeline_statistics = unique_ptr::<TurbofanPipelineStatistics, default_delete<TurbofanPipelineStatistics>>::new());
    if V8_FLAGS.turbo_stats.to_value() || V8_FLAGS.turbo_stats_nvp.to_value() {
        pipeline_statistics.reset::<(), (), (), ()>({
            let p =
                Malloced::operator_new(size_of::<TurbofanPipelineStatistics>()).cast::<TurbofanPipelineStatistics>();
            p.construct(info, isolate.get_turbo_statistics(), zone_stats);
            p
        });
        pipeline_statistics.begin_phase_kind(c"V8.TFTestCodegen".p());
    }
    let pipeline = PipelineImpl::new(data);
    rt::scoped!(pipelines::Pipeline, turboshaft_pipeline = pipelines::Pipeline::new(turboshaft_data, linkage.p()));
    if info.trace_turbo_json() {
        rt::object!(json_of = TurboJsonFile::construct(info, ios_base::TRUNC));
        print_str(
            print_str(print_str(json_of.cast(), c"{\"function\":\"".p()), rt::scoped(info.get_debug_name()).0.get()),
            c"\", \"source\":\"\",\n\"phases\":[".p(),
        );
    }
    // TODO(rossberg): Should this really be untyped?
    pipeline.run_print_and_verify(c"V8.TFMachineCode".p(), true);
    // Ensure we have a schedule.
    if data.schedule().is_null() {
        check!(pipeline.compute_scheduled_graph(), c"pipeline.ComputeScheduledGraph()");
    }
    // We convert the turbofan graph to turboshaft.
    if !turboshaft_pipeline.create_graph_from_turbofan(data, linkage.p()) {
        return MaybeHandle::new();
    }
    // We need to run simplification to normalize some patterns for instruction
    // selection (e.g. loads and stores).
    if !turboshaft_pipeline.run_simplification_and_normalization_phase() {
        return MaybeHandle::new();
    }
    if !generate_code_from_turboshaft_graph(linkage.p(), turboshaft_pipeline.p(), Ptr::null(), data.osr_helper_ptr()) {
        return MaybeHandle::new();
    }
    finalize(turboshaft_pipeline.p(), turboshaft_data)
}

pub unsafe fn generate_code_for_testing_helper_2(
    ret: Ptr<WasmCompilationResult>,
    info: Ptr<OptimizedCompilationInfo>,
    isolate: Ptr<Isolate>,
    call_descriptor: Ptr<CallDescriptor>,
    graph: Ptr<TFGraph>,
    options: Ptr<AssemblerOptions>,
    schedule: Ptr<Schedule>,
    finalize: impl Fn(Ptr<WasmCompilationResult>, Ptr<pipelines::Pipeline>, Ptr<PipelineData>) + Copy,
) {
    // Construct a pipeline for scheduling and code generation.
    let mut linkage = Linkage::new(call_descriptor);
    rt::object!(zone_stats = ZoneStats::construct(isolate.allocator()));
    let node_positions = info.zone().make_node_origin_table_tf_graph(graph);
    rt::object!(
        data = TFPipelineData::construct_with_info(
            zone_stats,
            info,
            isolate,
            isolate.allocator(),
            graph,
            Ptr::null(),
            schedule,
            Ptr::null(),
            node_positions,
            Ptr::null(),
            options,
            Ptr::null()
        )
    );
    let pipeline_kind: TurboshaftPipelineKind =
        if options.is_wasm { TurboshaftPipelineKind::Wasm } else { TurboshaftPipelineKind::CSA };
    rt::object!(
        turboshaft_data =
            PipelineData::construct(zone_stats, pipeline_kind, isolate, info, options, NO_SOURCE_POSITION)
    );
    let _scope = rt::scoped(PipelineJobScope::new(data, isolate.counters().runtime_call_stats()));
    rt::scoped!(unique_ptr<TurbofanPipelineStatistics, default_delete<TurbofanPipelineStatistics>>, pipeline_statistics = unique_ptr::<TurbofanPipelineStatistics, default_delete<TurbofanPipelineStatistics>>::new());
    if V8_FLAGS.turbo_stats.to_value() || V8_FLAGS.turbo_stats_nvp.to_value() {
        pipeline_statistics.reset::<(), (), (), ()>({
            let p =
                Malloced::operator_new(size_of::<TurbofanPipelineStatistics>()).cast::<TurbofanPipelineStatistics>();
            p.construct(info, isolate.get_turbo_statistics(), zone_stats);
            p
        });
        pipeline_statistics.begin_phase_kind(c"V8.TFTestCodegen".p());
    }
    let pipeline = PipelineImpl::new(data);
    rt::scoped!(pipelines::Pipeline, turboshaft_pipeline = pipelines::Pipeline::new(turboshaft_data, linkage.p()));
    if info.trace_turbo_json() {
        rt::object!(json_of = TurboJsonFile::construct(info, ios_base::TRUNC));
        print_str(
            print_str(print_str(json_of.cast(), c"{\"function\":\"".p()), rt::scoped(info.get_debug_name()).0.get()),
            c"\", \"source\":\"\",\n\"phases\":[".p(),
        );
    }
    // TODO(rossberg): Should this really be untyped?
    pipeline.run_print_and_verify(c"V8.TFMachineCode".p(), true);
    // Ensure we have a schedule.
    if data.schedule().is_null() {
        check!(pipeline.compute_scheduled_graph(), c"pipeline.ComputeScheduledGraph()");
    }
    // We convert the turbofan graph to turboshaft.
    if !turboshaft_pipeline.create_graph_from_turbofan(data, linkage.p()) {
        ret.construct();
        return;
    }
    // We need to run simplification to normalize some patterns for instruction
    // selection (e.g. loads and stores).
    if !turboshaft_pipeline.run_simplification_and_normalization_phase() {
        ret.construct();
        return;
    }
    if !generate_code_from_turboshaft_graph(linkage.p(), turboshaft_pipeline.p(), Ptr::null(), data.osr_helper_ptr()) {
        ret.construct();
        return;
    }
    finalize(ret, turboshaft_pipeline.p(), turboshaft_data);
}

impl Pipeline {
    pub unsafe fn generate_code_for_testing_with_call_descriptor(
        info: Ptr<OptimizedCompilationInfo>,
        isolate: Ptr<Isolate>,
        call_descriptor: Ptr<CallDescriptor>,
        graph: Ptr<TFGraph>,
        options: Ptr<AssemblerOptions>,
        schedule: Ptr<Schedule>,
    ) -> MaybeHandle<Code> {
        rt::dcheck!(!info.is_wasm() && !info.is_wasm_builtin());
        generate_code_for_testing_helper(
            info,
            isolate,
            call_descriptor,
            graph,
            options,
            schedule,
            |turboshaft_pipeline: Ptr<pipelines::Pipeline>, _: Ptr<PipelineData>| {
                turboshaft_pipeline.finalize_code(true)
            },
        )
    }

    pub unsafe fn generate_wasm_code_for_testing(
        ret: Ptr<WasmCompilationResult>,
        info: Ptr<OptimizedCompilationInfo>,
        isolate: Ptr<Isolate>,
        call_descriptor: Ptr<CallDescriptor>,
        graph: Ptr<TFGraph>,
        mut options: AssemblerOptions,
        schedule: Ptr<Schedule>,
    ) {
        rt::dcheck!(info.is_wasm());
        options.is_wasm = true;
        generate_code_for_testing_helper_2(
            ret,
            info,
            isolate,
            call_descriptor,
            graph,
            options.p(),
            schedule,
            move |ret: Ptr<WasmCompilationResult>, _: Ptr<pipelines::Pipeline>, turboshaft_data: Ptr<PipelineData>| {
                let code_generator = turboshaft_data.code_generator();
                ret.construct();
                let _result = rt::guard(ret);
                code_generator.masm().get_code_with_safepoint_table_builder(
                    Ptr::null(),
                    ret.code_desc.p(),
                    code_generator.safepoint_table_builder().cast(),
                    code_generator.handler_table_offset() as i32,
                );
                ret.instr_buffer
                    .assign_move::<(), (), ()>(Ptr::to(&mut rt::scoped(code_generator.masm().release_buffer()).0));
                ret.m().frame_slot_count = code_generator.frame().get_total_frame_slot_count() as u32;
                ret.m().tagged_parameter_slots = call_descriptor.get_tagged_parameter_slots();
                {
                    rt::object!(UniqueArray<u8>, t = code_generator.get_source_position_table());
                    ret.source_positions.assign(t);
                }
                {
                    rt::object!(UniqueArray<u8>, t = code_generator.get_trapping_instructions_data());
                    ret.trapping_instructions_data.assign(t);
                }
                {
                    rt::object!(UniqueArray<u8>, t = code_generator.generate_wasm_deoptimization_data());
                    ret.deopt_data.assign(t);
                }
                ret.m().result_tier = ExecutionTier::Turbofan;
                {
                    rt::object!(UniqueArray<u8>, t = code_generator.generate_wasm_effect_handlers());
                    ret.effect_handlers.assign(t);
                }
                core::mem::forget(_result);
            },
        );
    }

    pub unsafe fn generate_turboshaft_code_for_testing(
        call_descriptor: Ptr<CallDescriptor>,
        data: Ptr<PipelineData>,
    ) -> MaybeHandle<Code> {
        let isolate = data.isolate();
        let info = data.info();
        let _scope = rt::scoped(PipelineJobScope::with_turboshaft_data(data, isolate.counters().runtime_call_stats()));
        rt::scoped!(unique_ptr<TurbofanPipelineStatistics, default_delete<TurbofanPipelineStatistics>>, pipeline_statistics = unique_ptr::<TurbofanPipelineStatistics, default_delete<TurbofanPipelineStatistics>>::new());
        if V8_FLAGS.turbo_stats.to_value() || V8_FLAGS.turbo_stats_nvp.to_value() {
            pipeline_statistics.reset::<(), (), (), ()>({
                let p = Malloced::operator_new(size_of::<TurbofanPipelineStatistics>())
                    .cast::<TurbofanPipelineStatistics>();
                p.construct(info, isolate.get_turbo_statistics(), data.zone_stats());
                p
            });
            pipeline_statistics.begin_phase_kind(c"V8.TFTestCodegen".p());
        }
        let mut linkage = Linkage::new(call_descriptor);
        rt::scoped!(pipelines::Pipeline, pipeline = pipelines::Pipeline::new(data, linkage.p()));
        if info.trace_turbo_json() {
            {
                rt::object!(json_of = TurboJsonFile::construct(info, ios_base::TRUNC));
                print_str(
                    print_str(
                        print_str(json_of.cast(), c"{\"function\":\"".p()),
                        rt::scoped(info.get_debug_name()).0.get(),
                    ),
                    c"\", \"source\":\"\",\n\"phases\":[".p(),
                );
            }
            rt::object!(unparked_scope = UnparkedScopeIfNeeded::construct(data.broker(), true));
            rt::object!(json_of = TurboJsonFile::construct(data.info(), ios_base::APP));
            print_turboshaft_graph_for_turbolizer(
                json_of.cast(),
                data.graph(),
                c"V8.TSMachineCode".p(),
                data.node_origins(),
                data.graph_zone().to_zone_ptr(),
            );
        }
        info.tick_counter().tick_and_maybe_enter_safepoint();
        data.initialize_codegen_component(shared_ptr::from_ptrrtcvoid(Ptr::null()), Ptr::null());
        let mut code = Handle_2::<Code>::new();
        if pipeline.generate_code(call_descriptor).to_handle(code.p()) && pipeline.commit_dependencies(code) {
            return MaybeHandle::from_handle(code);
        }
        MaybeHandle::new()
    }

    /// Returns a new compilation job for the given JavaScript function.
    pub unsafe fn new_compilation_job(
        isolate: Ptr<Isolate>,
        function: Handle_2<JSFunction>,
        code_kind: CodeKind,
        has_script: bool,
        osr_offset: BytecodeOffset,
    ) -> unique_ptr<TurbofanCompilationJob, default_delete<TurbofanCompilationJob>> {
        let shared = Handle_2::with_object(function.shared(), isolate);
        unique_ptr::<TurbofanCompilationJob, default_delete<TurbofanCompilationJob>>::from_unique_ptr(Ptr::to(
            &mut rt::scoped(make_unique_pipeline_compilation_job(isolate, shared, function, osr_offset, code_kind)).0,
        ))
    }
}

impl PipelineImpl {
    /// Substep B.1. Produce a scheduled graph.
    pub unsafe fn compute_scheduled_graph(&self) -> bool {
        let data = self.data;
        // We should only schedule the graph if it is not scheduled yet.
        rt::dcheck!(data.schedule().is_null());
        if !self.run_compute_schedule_phase() {
            return false;
        }
        trace_schedule_and_verify(data.info(), data, data.schedule(), c"schedule".p());
        true
    }

    pub unsafe fn info(&self) -> Ptr<OptimizedCompilationInfo> { self.data.info() }

    pub unsafe fn isolate(&self) -> Ptr<Isolate> { self.data.isolate() }

    pub unsafe fn code_generator(&self) -> Ptr<CodeGenerator> { self.data.code_generator() }

    pub unsafe fn observe_node_manager(&self) -> Ptr<ObserveNodeManager> { self.data.observe_node_manager() }
}

pub unsafe fn print_instruction_ranges_as_json(out: Ptr<ostream>, s: Ptr<InstructionRangesAsJSON>) -> Ptr<ostream> {
    let max = s.sequence.last_instruction_index();
    print_str(out, c", \"nodeIdToInstructionRange\": {".p());
    let mut need_comma = false;
    let mut i: usize = 0;
    while i < s.instr_origins.size() {
        'next: {
            let offset = *s.instr_origins.index(i);
            if offset.first == -1 {
                break 'next;
            }
            let first = max.wrapping_sub(offset.first).wrapping_add(1);
            let second = max.wrapping_sub(offset.second).wrapping_add(1);
            if need_comma {
                print_str(out, c", ".p());
            }
            print_str(
                print_str(print_str(print_str(out, c"\"".p()).shl_usize(i), c"\": [".p()).shl_i32(first), c", ".p())
                    .shl_i32(second),
                c"]".p(),
            );
            need_comma = true;
        }
        i += 1;
    }
    print_str(out, c"}".p());
    print_str(out, c", \"blockIdToInstructionRange\": {".p());
    need_comma = false;
    let range = s.sequence.instruction_blocks();
    for block in rt::values(range.begin(), range.end()) {
        if need_comma {
            print_str(out, c", ".p());
        }
        print_str(
            print_str(
                print_str(print_rpo_number(print_str(out, c"\"".p()), Ptr::to(&mut block.rpo_number())), c"\": [".p())
                    .shl_i32(block.code_start()),
                c", ".p(),
            )
            .shl_i32(block.code_end()),
            c"]".p(),
        );
        need_comma = true;
    }
    print_str(out, c"}".p());
    out
}

#[cfg(feature = "libv8.so")]
#[path = "../../embed/src/compiler/pipeline.rs"]
mod of_library;
#[cfg(feature = "libv8.so")]
pub use of_library::*;
