// Copyright 2024 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/pipeline-data-inl.h

use crate::include::v8_maybe::{Maybe, just, nothing};
use crate::lib::memory::{
    UniquePtrArray_2, default_delete, make_shared, shared_ptr, shared_ptr_shared_ptr_default_delete, unique_ptr,
};
use crate::lib::string::string;
use crate::src::base::flags::Flags;
use crate::src::builtins::profile_data_reader::ProfileDataFromFile;
use crate::src::codegen::assembler::{AssemblerOptions, JumpOptimizationInfo};
use crate::src::codegen::machine_type::MachineType;
use crate::src::codegen::optimized_compilation_info::OptimizedCompilationInfo;
use crate::src::common::globals::NO_SOURCE_POSITION;
use crate::src::compiler::backend::code_generator::CodeGenerator;
use crate::src::compiler::backend::instruction::InstructionSequence;
use crate::src::compiler::backend::instruction_selector::InstructionSelector;
use crate::src::compiler::backend::register_allocator::RegisterAllocationData;
use crate::src::compiler::common_operator::CommonOperatorBuilder;
use crate::src::compiler::compilation_dependencies::CompilationDependencies;
use crate::src::compiler::compiler_source_position_table::SourcePositionTable;
use crate::src::compiler::frame::Frame;
use crate::src::compiler::js_context_specialization::OuterContext;
use crate::src::compiler::js_graph::JSGraph;
use crate::src::compiler::js_heap_broker::JSHeapBroker;
use crate::src::compiler::js_operator::JSOperatorBuilder;
use crate::src::compiler::linkage::CallDescriptor;
use crate::src::compiler::machine_graph::MachineGraph;
use crate::src::compiler::machine_operator::MachineOperatorBuilder;
use crate::src::compiler::node_observer::ObserveNodeManager;
use crate::src::compiler::node_origin_table::NodeOriginTable;
use crate::src::compiler::osr::OsrHelper;
use crate::src::compiler::phase::{
    CODEGEN_ZONE_NAME, GRAPH_ZONE_NAME, INSTRUCTION_ZONE_NAME, REGISTER_ALLOCATION_ZONE_NAME,
};
use crate::src::compiler::pipeline_statistics::{PhaseScope, TurbofanPipelineStatistics};
use crate::src::compiler::schedule::Schedule;
use crate::src::compiler::simplified_operator::SimplifiedOperatorBuilder;
use crate::src::compiler::turbofan_graph::TFGraph;
use crate::src::compiler::turbofan_typer::{Typer, TyperFlag};
use crate::src::compiler::turboshaft::phase::PipelineData;
use crate::src::compiler::turboshaft::zone_with_name::ZoneWithName;
use crate::src::compiler::zone_stats::{ZoneStats, ZoneStatsScope};
use crate::src::diagnostics::code_tracer::CodeTracer;
use crate::src::execution::isolate::Isolate;
use crate::src::flags::flags::V8_FLAGS;
use crate::src::handles::handles::{DirectHandle, direct_handle_tagged};
use crate::src::handles::maybe_handles::MaybeHandle;
use crate::src::logging::runtime_call_stats::RuntimeCallStats;
use crate::src::objects::code::Code;
use crate::src::objects::contexts::{Context, NativeContext};
use crate::src::objects::heap_object::is_native_context_heap_object;
use crate::src::objects::js_function::JSFunction;
use crate::src::objects::tagged::Tagged;
use crate::src::wasm::wasm_code_manager::NativeModule;
use crate::src::wasm::wasm_engine::{WasmEngine, get_wasm_engine};
use crate::src::zone::accounting_allocator::AccountingAllocator;
use crate::src::zone::zone::Zone;

#[inline]
pub unsafe fn get_module_or_script_context(
    info: *mut OptimizedCompilationInfo,
    isolate: *mut Isolate,
) -> Maybe<OuterContext> {
    if OptimizedCompilationInfo::closure(info).base.is_null() {
        return nothing::<OuterContext>();
    }
    let mut current = JSFunction::context(OptimizedCompilationInfo::closure(info).arrow().arrow());
    let mut distance: usize = 0;
    while !is_native_context_heap_object(current.base) {
        if Context::is_module_context(current.arrow()) || Context::is_script_context(current.arrow()) {
            return just::<OuterContext>(OuterContext::with_context(
                OptimizedCompilationInfo::canonical_handle::<Context>(info, current, isolate),
                distance,
            ));
        }
        current = Context::previous(current.arrow());
        distance = distance.wrapping_add(1);
    }
    nothing::<OuterContext>()
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TFPipelineData {
    pub isolate: *mut Isolate,
    /// The wasm module to be used for inlining wasm functions into JS.
    /// The first module wins and inlining of different modules into the same
    /// JS function is not supported. This is necessary because the wasm
    /// instructions use module-specific (non-canonicalized) type indices.
    /// TODO(353475584): Long-term we might want to lift this restriction, i.e.,
    /// support inlining Wasm functions from different Wasm modules in the
    /// Turboshaft implementation to avoid a surprising performance cliff.
    pub wasm_native_module_for_inlining: *const NativeModule,
    pub allocator: *mut AccountingAllocator,
    pub info: *mut OptimizedCompilationInfo,
    pub debug_name: UniquePtrArray_2<[i8; 0], *mut i8>,
    pub may_have_unverifiable_graph: bool,
    pub zone_stats: *mut ZoneStats,
    pub pipeline_statistics: *mut TurbofanPipelineStatistics,
    pub verify_graph: bool,
    pub start_source_position: i32,
    pub osr_helper: shared_ptr<OsrHelper>,
    pub code: MaybeHandle<Code>,
    pub code_generator: *mut CodeGenerator,
    pub typer: *mut Typer,
    pub typer_flags: Flags<TyperFlag, u8>,
    /// All objects in the following group of fields are allocated in graph_zone.
    /// They are all set to nullptr when the graph_zone is destroyed.
    pub graph_zone: ZoneWithName,
    pub graph: *mut TFGraph,
    pub source_positions: *mut SourcePositionTable,
    pub node_origins: *mut NodeOriginTable,
    pub simplified: *mut SimplifiedOperatorBuilder,
    pub machine: *mut MachineOperatorBuilder,
    pub common: *mut CommonOperatorBuilder,
    pub javascript: *mut JSOperatorBuilder,
    pub jsgraph: *mut JSGraph,
    pub mcgraph: *mut MachineGraph,
    pub schedule: *mut Schedule,
    pub observe_node_manager: *mut ObserveNodeManager,
    pub ts_data: unique_ptr<PipelineData, default_delete<PipelineData>>,
    /// All objects in the following group of fields are allocated in
    /// instruction_zone. They are all set to nullptr when the instruction_zone
    /// is destroyed.
    pub instruction_zone_scope: ZoneStatsScope,
    pub instruction_zone: *mut Zone,
    pub sequence: *mut InstructionSequence,
    /// All objects in the following group of fields are allocated in
    /// codegen_zone. They are all set to nullptr when the codegen_zone
    /// is destroyed.
    pub codegen_zone_scope: ZoneStatsScope,
    pub codegen_zone: *mut Zone,
    pub dependencies: *mut CompilationDependencies,
    pub broker: shared_ptr<JSHeapBroker>,
    pub frame: *mut Frame,
    /// All objects in the following group of fields are allocated in
    /// register_allocation_zone. They are all set to nullptr when the zone is
    /// destroyed.
    pub register_allocation_zone_scope: ZoneStatsScope,
    pub register_allocation_zone: *mut Zone,
    pub register_allocation_data: *mut RegisterAllocationData,
    /// Source position output for --trace-turbo.
    pub source_position_output: string,
    pub jump_optimization_info: *mut JumpOptimizationInfo,
    pub assembler_options: AssemblerOptions,
    pub specialization_context: Maybe<OuterContext>,
    /// The maximal combined height of all inlined frames in their unoptimized
    /// state, and the maximal number of arguments pushed during function calls.
    /// Calculated during instruction selection, applied during code generation.
    pub max_unoptimized_frame_height: usize,
    pub max_pushed_argument_count: usize,
    pub runtime_call_stats: *mut RuntimeCallStats,
    pub profile_data: *const ProfileDataFromFile,
}

impl TFPipelineData {
    /// For main entry point.
    #[inline]
    pub unsafe fn construct(
        this: *mut Self,
        zone_stats: *mut ZoneStats,
        isolate: *mut Isolate,
        info: *mut OptimizedCompilationInfo,
        pipeline_statistics: *mut TurbofanPipelineStatistics,
    ) {
        (*this).isolate = isolate;
        (*this).wasm_native_module_for_inlining = std::ptr::null::<NativeModule>();
        (*this).allocator = Isolate::allocator(isolate);
        (*this).info = info;
        (*this).debug_name = OptimizedCompilationInfo::get_debug_name((*this).info);
        (*this).may_have_unverifiable_graph = V8_FLAGS.turboshaft.to_bool();
        (*this).zone_stats = zone_stats;
        (*this).pipeline_statistics = pipeline_statistics;
        (*this).verify_graph = false;
        (*this).start_source_position = NO_SOURCE_POSITION;
        (*this).osr_helper = <shared_ptr<OsrHelper>>::new();
        (*this).code = MaybeHandle::<Code>::new();
        (*this).code_generator = std::ptr::null_mut::<CodeGenerator>();
        (*this).typer = std::ptr::null_mut::<Typer>();
        (*this).typer_flags = <Flags<TyperFlag, u8>>::from_flag_typer_flag(TyperFlag::NoFlags);
        (*this).graph_zone = ZoneWithName::new((*this).zone_stats, GRAPH_ZONE_NAME.p() as *const i8, false);
        (*this).graph = std::ptr::null_mut::<TFGraph>();
        (*this).source_positions = std::ptr::null_mut::<SourcePositionTable>();
        (*this).node_origins = std::ptr::null_mut::<NodeOriginTable>();
        (*this).simplified = std::ptr::null_mut::<SimplifiedOperatorBuilder>();
        (*this).machine = std::ptr::null_mut::<MachineOperatorBuilder>();
        (*this).common = std::ptr::null_mut::<CommonOperatorBuilder>();
        (*this).javascript = std::ptr::null_mut::<JSOperatorBuilder>();
        (*this).jsgraph = std::ptr::null_mut::<JSGraph>();
        (*this).mcgraph = std::ptr::null_mut::<MachineGraph>();
        (*this).schedule = std::ptr::null_mut::<Schedule>();
        (*this).observe_node_manager = std::ptr::null_mut::<ObserveNodeManager>();
        (*this).ts_data = unique_ptr::<PipelineData, default_delete<PipelineData>>::new();
        (*this).instruction_zone_scope =
            ZoneStatsScope::new((*this).zone_stats, INSTRUCTION_ZONE_NAME.p() as *const i8, false);
        (*this).instruction_zone = ZoneStatsScope::zone(&raw mut (*this).instruction_zone_scope);
        (*this).sequence = std::ptr::null_mut::<InstructionSequence>();
        (*this).codegen_zone_scope = ZoneStatsScope::new((*this).zone_stats, CODEGEN_ZONE_NAME.p() as *const i8, false);
        (*this).codegen_zone = ZoneStatsScope::zone(&raw mut (*this).codegen_zone_scope);
        (*this).dependencies = std::ptr::null_mut::<CompilationDependencies>();
        let p = rt::operator_new(size_of::<JSHeapBroker>()) as *mut JSHeapBroker;
        JSHeapBroker::construct_with_tracing_enabled(
            p,
            (*this).isolate,
            OptimizedCompilationInfo::zone((*this).info),
            OptimizedCompilationInfo::trace_heap_broker((*this).info),
            OptimizedCompilationInfo::code_kind(info),
        );
        (*this).broker = <shared_ptr<JSHeapBroker>>::with_p::<
            unique_ptr<JSHeapBroker, default_delete<JSHeapBroker>>,
            JSHeapBroker,
            shared_ptr_shared_ptr_default_delete<JSHeapBroker, JSHeapBroker>,
        >(p);
        (*this).frame = std::ptr::null_mut::<Frame>();
        (*this).register_allocation_zone_scope =
            ZoneStatsScope::new((*this).zone_stats, REGISTER_ALLOCATION_ZONE_NAME.p() as *const i8, false);
        (*this).register_allocation_zone = ZoneStatsScope::zone(&raw mut (*this).register_allocation_zone_scope);
        (*this).register_allocation_data = std::ptr::null_mut::<RegisterAllocationData>();
        (*this).source_position_output = string::new();
        (*this).jump_optimization_info = std::ptr::null_mut::<JumpOptimizationInfo>();
        (*this).assembler_options = AssemblerOptions::default(isolate);
        (*this).specialization_context = nothing::<OuterContext>();
        (*this).max_unoptimized_frame_height = 0;
        (*this).max_pushed_argument_count = 0;
        (*this).runtime_call_stats = std::ptr::null_mut::<RuntimeCallStats>();
        (*this).profile_data = std::ptr::null::<ProfileDataFromFile>();
        let _scope = rt::scoped(PhaseScope::new(pipeline_statistics, c"V8.TFInitPipelineData".as_ptr()));
        (*this).graph = Zone::make_zone::<TFGraph>(
            ZoneWithName::arrow(&raw mut (*this).graph_zone),
            ZoneWithName::to_zone_ptr(&raw mut (*this).graph_zone),
        );
        (*this).source_positions =
            Zone::make_tf_graph::<SourcePositionTable>(ZoneWithName::arrow(&raw mut (*this).graph_zone), (*this).graph);
        (*this).node_origins = if OptimizedCompilationInfo::trace_turbo_json(info) {
            Zone::make_tf_graph::<NodeOriginTable>(ZoneWithName::arrow(&raw mut (*this).graph_zone), (*this).graph)
        } else {
            std::ptr::null_mut::<NodeOriginTable>()
        };
        (*this).simplified = Zone::make_zone::<SimplifiedOperatorBuilder>(
            ZoneWithName::arrow(&raw mut (*this).graph_zone),
            ZoneWithName::to_zone_ptr(&raw mut (*this).graph_zone),
        );
        let object = ZoneWithName::arrow(&raw mut (*this).graph_zone);
        let a = InstructionSelector::supported_machine_operator_flags();
        let a_2 = InstructionSelector::alignment_requirements();
        (*this).machine = Zone::make_machine_operator_builder(
            object,
            ZoneWithName::to_zone_ptr(&raw mut (*this).graph_zone),
            MachineType::PointerRepresentation(),
            a,
            a_2,
        );
        (*this).common = Zone::make_zone::<CommonOperatorBuilder>(
            ZoneWithName::arrow(&raw mut (*this).graph_zone),
            ZoneWithName::to_zone_ptr(&raw mut (*this).graph_zone),
        );
        (*this).javascript = Zone::make_zone::<JSOperatorBuilder>(
            ZoneWithName::arrow(&raw mut (*this).graph_zone),
            ZoneWithName::to_zone_ptr(&raw mut (*this).graph_zone),
        );
        (*this).jsgraph = Zone::make_js_graph(
            ZoneWithName::arrow(&raw mut (*this).graph_zone),
            (*this).isolate,
            (*this).graph,
            (*this).common,
            (*this).javascript,
            (*this).simplified,
            (*this).machine,
        );
        (*this).observe_node_manager = if !OptimizedCompilationInfo::node_observer(info).is_null() {
            Zone::make_zone::<ObserveNodeManager>(
                ZoneWithName::arrow(&raw mut (*this).graph_zone),
                ZoneWithName::to_zone_ptr(&raw mut (*this).graph_zone),
            )
        } else {
            std::ptr::null_mut::<ObserveNodeManager>()
        };
        (*this).dependencies = Zone::make_compilation_dependencies(
            OptimizedCompilationInfo::zone((*this).info),
            (*this).broker.get(),
            OptimizedCompilationInfo::zone((*this).info),
        );
    }

    /// For WebAssembly compile entry point.
    #[inline]
    pub unsafe fn construct_with_wasm_engine(
        this: *mut Self,
        zone_stats: *mut ZoneStats,
        wasm_engine: *mut WasmEngine,
        info: *mut OptimizedCompilationInfo,
        mcgraph: *mut MachineGraph,
        pipeline_statistics: *mut TurbofanPipelineStatistics,
        source_positions: *mut SourcePositionTable,
        node_origins: *mut NodeOriginTable,
        assembler_options: *const AssemblerOptions,
    ) {
        (*this).isolate = std::ptr::null_mut::<Isolate>();
        (*this).wasm_native_module_for_inlining = std::ptr::null::<NativeModule>();
        (*this).allocator = WasmEngine::allocator(wasm_engine);
        (*this).info = info;
        (*this).debug_name = OptimizedCompilationInfo::get_debug_name((*this).info);
        (*this).may_have_unverifiable_graph = true;
        (*this).zone_stats = zone_stats;
        (*this).pipeline_statistics = pipeline_statistics;
        (*this).verify_graph = false;
        (*this).start_source_position = NO_SOURCE_POSITION;
        (*this).osr_helper = <shared_ptr<OsrHelper>>::new();
        (*this).code = MaybeHandle::<Code>::new();
        (*this).code_generator = std::ptr::null_mut::<CodeGenerator>();
        (*this).typer = std::ptr::null_mut::<Typer>();
        (*this).typer_flags = <Flags<TyperFlag, u8>>::from_flag_typer_flag(TyperFlag::NoFlags);
        (*this).graph_zone = ZoneWithName::new((*this).zone_stats, GRAPH_ZONE_NAME.p() as *const i8, false);
        (*this).graph = MachineGraph::graph(mcgraph);
        (*this).source_positions = source_positions;
        (*this).node_origins = node_origins;
        (*this).simplified = std::ptr::null_mut::<SimplifiedOperatorBuilder>();
        (*this).machine = MachineGraph::machine(mcgraph);
        (*this).common = MachineGraph::common(mcgraph);
        (*this).javascript = std::ptr::null_mut::<JSOperatorBuilder>();
        (*this).jsgraph = std::ptr::null_mut::<JSGraph>();
        (*this).mcgraph = mcgraph;
        (*this).schedule = std::ptr::null_mut::<Schedule>();
        (*this).observe_node_manager = std::ptr::null_mut::<ObserveNodeManager>();
        (*this).ts_data = unique_ptr::<PipelineData, default_delete<PipelineData>>::new();
        (*this).instruction_zone_scope =
            ZoneStatsScope::new((*this).zone_stats, INSTRUCTION_ZONE_NAME.p() as *const i8, false);
        (*this).instruction_zone = ZoneStatsScope::zone(&raw mut (*this).instruction_zone_scope);
        (*this).sequence = std::ptr::null_mut::<InstructionSequence>();
        (*this).codegen_zone_scope = ZoneStatsScope::new((*this).zone_stats, CODEGEN_ZONE_NAME.p() as *const i8, false);
        (*this).codegen_zone = ZoneStatsScope::zone(&raw mut (*this).codegen_zone_scope);
        (*this).dependencies = std::ptr::null_mut::<CompilationDependencies>();
        (*this).broker = <shared_ptr<JSHeapBroker>>::new();
        (*this).frame = std::ptr::null_mut::<Frame>();
        (*this).register_allocation_zone_scope =
            ZoneStatsScope::new((*this).zone_stats, REGISTER_ALLOCATION_ZONE_NAME.p() as *const i8, false);
        (*this).register_allocation_zone = ZoneStatsScope::zone(&raw mut (*this).register_allocation_zone_scope);
        (*this).register_allocation_data = std::ptr::null_mut::<RegisterAllocationData>();
        (*this).source_position_output = string::new();
        (*this).jump_optimization_info = std::ptr::null_mut::<JumpOptimizationInfo>();
        (*this).assembler_options = *assembler_options;
        (*this).specialization_context = nothing::<OuterContext>();
        (*this).max_unoptimized_frame_height = 0;
        (*this).max_pushed_argument_count = 0;
        (*this).runtime_call_stats = std::ptr::null_mut::<RuntimeCallStats>();
        (*this).profile_data = std::ptr::null::<ProfileDataFromFile>();
        (*this).simplified = Zone::make_zone::<SimplifiedOperatorBuilder>(
            ZoneWithName::arrow(&raw mut (*this).graph_zone),
            ZoneWithName::to_zone_ptr(&raw mut (*this).graph_zone),
        );
        (*this).javascript = Zone::make_zone::<JSOperatorBuilder>(
            ZoneWithName::arrow(&raw mut (*this).graph_zone),
            ZoneWithName::to_zone_ptr(&raw mut (*this).graph_zone),
        );
        (*this).jsgraph = Zone::make_js_graph(
            ZoneWithName::arrow(&raw mut (*this).graph_zone),
            (*this).isolate,
            (*this).graph,
            (*this).common,
            (*this).javascript,
            (*this).simplified,
            (*this).machine,
        );
    }

    /// For CodeStubAssembler and machine graph testing entry point.
    #[inline]
    pub unsafe fn construct_with_info(
        this: *mut Self,
        zone_stats: *mut ZoneStats,
        info: *mut OptimizedCompilationInfo,
        isolate: *mut Isolate,
        allocator: *mut AccountingAllocator,
        graph: *mut TFGraph,
        jsgraph: *mut JSGraph,
        schedule: *mut Schedule,
        source_positions: *mut SourcePositionTable,
        node_origins: *mut NodeOriginTable,
        jump_opt: *mut JumpOptimizationInfo,
        assembler_options: *const AssemblerOptions,
        profile_data: *const ProfileDataFromFile,
    ) {
        (*this).isolate = isolate;
        (*this).wasm_native_module_for_inlining = std::ptr::null::<NativeModule>();
        (*this).allocator = allocator;
        (*this).info = info;
        (*this).debug_name = OptimizedCompilationInfo::get_debug_name((*this).info);
        (*this).may_have_unverifiable_graph = true;
        (*this).zone_stats = zone_stats;
        (*this).pipeline_statistics = std::ptr::null_mut::<TurbofanPipelineStatistics>();
        (*this).verify_graph = false;
        (*this).start_source_position = NO_SOURCE_POSITION;
        (*this).osr_helper = <shared_ptr<OsrHelper>>::new();
        (*this).code = MaybeHandle::<Code>::new();
        (*this).code_generator = std::ptr::null_mut::<CodeGenerator>();
        (*this).typer = std::ptr::null_mut::<Typer>();
        (*this).typer_flags = <Flags<TyperFlag, u8>>::from_flag_typer_flag(TyperFlag::NoFlags);
        (*this).graph_zone = ZoneWithName::new((*this).zone_stats, GRAPH_ZONE_NAME.p() as *const i8, false);
        (*this).graph = graph;
        (*this).source_positions = source_positions;
        (*this).node_origins = node_origins;
        (*this).simplified = std::ptr::null_mut::<SimplifiedOperatorBuilder>();
        (*this).machine = std::ptr::null_mut::<MachineOperatorBuilder>();
        (*this).common = std::ptr::null_mut::<CommonOperatorBuilder>();
        (*this).javascript = std::ptr::null_mut::<JSOperatorBuilder>();
        (*this).jsgraph = std::ptr::null_mut::<JSGraph>();
        (*this).mcgraph = std::ptr::null_mut::<MachineGraph>();
        (*this).schedule = schedule;
        (*this).observe_node_manager = std::ptr::null_mut::<ObserveNodeManager>();
        (*this).ts_data = unique_ptr::<PipelineData, default_delete<PipelineData>>::new();
        (*this).instruction_zone_scope =
            ZoneStatsScope::new((*this).zone_stats, INSTRUCTION_ZONE_NAME.p() as *const i8, false);
        (*this).instruction_zone = ZoneStatsScope::zone(&raw mut (*this).instruction_zone_scope);
        (*this).sequence = std::ptr::null_mut::<InstructionSequence>();
        (*this).codegen_zone_scope = ZoneStatsScope::new((*this).zone_stats, CODEGEN_ZONE_NAME.p() as *const i8, false);
        (*this).codegen_zone = ZoneStatsScope::zone(&raw mut (*this).codegen_zone_scope);
        (*this).dependencies = std::ptr::null_mut::<CompilationDependencies>();
        (*this).broker = <shared_ptr<JSHeapBroker>>::new();
        (*this).frame = std::ptr::null_mut::<Frame>();
        (*this).register_allocation_zone_scope =
            ZoneStatsScope::new((*this).zone_stats, REGISTER_ALLOCATION_ZONE_NAME.p() as *const i8, false);
        (*this).register_allocation_zone = ZoneStatsScope::zone(&raw mut (*this).register_allocation_zone_scope);
        (*this).register_allocation_data = std::ptr::null_mut::<RegisterAllocationData>();
        (*this).source_position_output = string::new();
        (*this).jump_optimization_info = jump_opt;
        (*this).assembler_options = *assembler_options;
        (*this).specialization_context = nothing::<OuterContext>();
        (*this).max_unoptimized_frame_height = 0;
        (*this).max_pushed_argument_count = 0;
        (*this).runtime_call_stats = std::ptr::null_mut::<RuntimeCallStats>();
        (*this).profile_data = profile_data;
        if !jsgraph.is_null() {
            (*this).jsgraph = jsgraph;
            (*this).simplified = JSGraph::simplified(jsgraph);
            (*this).machine = MachineGraph::machine(jsgraph as *const MachineGraph);
            (*this).common = MachineGraph::common(jsgraph as *const MachineGraph);
            (*this).javascript = JSGraph::javascript(jsgraph);
        } else if !(*this).graph.is_null() {
            (*this).simplified = Zone::make_zone::<SimplifiedOperatorBuilder>(
                ZoneWithName::arrow(&raw mut (*this).graph_zone),
                ZoneWithName::to_zone_ptr(&raw mut (*this).graph_zone),
            );
            let object = ZoneWithName::arrow(&raw mut (*this).graph_zone);
            let a = InstructionSelector::supported_machine_operator_flags();
            let a_2 = InstructionSelector::alignment_requirements();
            (*this).machine = Zone::make_machine_operator_builder(
                object,
                ZoneWithName::to_zone_ptr(&raw mut (*this).graph_zone),
                MachineType::PointerRepresentation(),
                a,
                a_2,
            );
            (*this).common = Zone::make_zone::<CommonOperatorBuilder>(
                ZoneWithName::arrow(&raw mut (*this).graph_zone),
                ZoneWithName::to_zone_ptr(&raw mut (*this).graph_zone),
            );
            (*this).javascript = Zone::make_zone::<JSOperatorBuilder>(
                ZoneWithName::arrow(&raw mut (*this).graph_zone),
                ZoneWithName::to_zone_ptr(&raw mut (*this).graph_zone),
            );
            (*this).jsgraph = Zone::make_js_graph(
                ZoneWithName::arrow(&raw mut (*this).graph_zone),
                (*this).isolate,
                (*this).graph,
                (*this).common,
                (*this).javascript,
                (*this).simplified,
                (*this).machine,
            );
        }
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        // Must happen before zones are destroyed.
        if !(*this).code_generator.is_null() {
            CodeGenerator::delete((*this).code_generator);
        }
        (*this).code_generator = std::ptr::null_mut::<CodeGenerator>();
        Self::delete_typer(this);
        Self::delete_register_allocation_zone(this);
        Self::delete_instruction_zone(this);
        Self::delete_codegen_zone(this);
        Self::delete_graph_zone(this);
        string::destroy(&raw mut (*this).source_position_output);
        ZoneStatsScope::destroy(&raw mut (*this).register_allocation_zone_scope);
        <shared_ptr<JSHeapBroker>>::destroy(&raw mut (*this).broker);
        ZoneStatsScope::destroy(&raw mut (*this).codegen_zone_scope);
        ZoneStatsScope::destroy(&raw mut (*this).instruction_zone_scope);
        unique_ptr::<PipelineData, default_delete<PipelineData>>::destroy_2::<()>(&raw mut (*this).ts_data);
        ZoneWithName::destroy(&raw mut (*this).graph_zone);
        <shared_ptr<OsrHelper>>::destroy(&raw mut (*this).osr_helper);
        UniquePtrArray_2::<[i8; 0], *mut i8>::destroy(&raw mut (*this).debug_name);
    }

    #[inline]
    pub unsafe fn isolate(this: *const Self) -> *mut Isolate { (*this).isolate }

    #[inline]
    pub unsafe fn info(this: *const Self) -> *mut OptimizedCompilationInfo { (*this).info }

    #[inline]
    pub unsafe fn zone_stats(this: *const Self) -> *mut ZoneStats { (*this).zone_stats }

    #[inline]
    pub unsafe fn dependencies(this: *const Self) -> *mut CompilationDependencies { (*this).dependencies }

    #[inline]
    pub unsafe fn pipeline_statistics(this: *mut Self) -> *mut TurbofanPipelineStatistics {
        (*this).pipeline_statistics
    }

    #[inline]
    pub unsafe fn osr_helper(this: *mut Self) -> *mut OsrHelper { (*this).osr_helper.get() }

    #[inline]
    pub unsafe fn osr_helper_ptr(this: *const Self) -> shared_ptr<OsrHelper> {
        <shared_ptr<OsrHelper>>::new_copy((*this).osr_helper)
    }

    #[inline]
    pub unsafe fn set_verify_graph(this: *mut Self, value: bool) { (*this).verify_graph = value; }

    #[inline]
    pub unsafe fn code_generator(this: *const Self) -> *mut CodeGenerator { (*this).code_generator }

    #[inline]
    pub unsafe fn graph_zone(this: *mut Self) -> *mut Zone { ZoneWithName::to_zone_ptr(&raw mut (*this).graph_zone) }

    #[inline]
    pub unsafe fn graph(this: *const Self) -> *mut TFGraph { (*this).graph }

    #[inline]
    pub unsafe fn release_graph_zone(ret: *mut ZoneWithName, this: *mut Self) {
        ZoneWithName::construct_move(ret, &raw mut (*this).graph_zone);
        let _temp = rt::guard(ret);
        // Call `delete_graph_zone` to reset all pointers. The actual zone is not
        // released because we moved it away.
        Self::delete_graph_zone(this);
        core::mem::forget(_temp);
    }

    #[inline]
    pub unsafe fn source_positions(this: *const Self) -> *mut SourcePositionTable { (*this).source_positions }

    #[inline]
    pub unsafe fn node_origins(this: *const Self) -> *mut NodeOriginTable { (*this).node_origins }

    #[inline]
    pub unsafe fn machine(this: *const Self) -> *mut MachineOperatorBuilder { (*this).machine }

    #[inline]
    pub unsafe fn common(this: *const Self) -> *mut CommonOperatorBuilder { (*this).common }

    #[inline]
    pub unsafe fn jsgraph(this: *const Self) -> *mut JSGraph { (*this).jsgraph }

    #[inline]
    pub unsafe fn mcgraph(this: *const Self) -> *mut MachineGraph { (*this).mcgraph }

    #[inline]
    pub unsafe fn native_context(this: *const Self) -> DirectHandle<NativeContext> {
        direct_handle_tagged::<Tagged<NativeContext>, NativeContext>(
            OptimizedCompilationInfo::native_context(Self::info(this)),
            Self::isolate(this),
        )
    }

    #[inline]
    pub unsafe fn broker(this: *const Self) -> *mut JSHeapBroker { (*this).broker.get() }

    #[inline]
    pub unsafe fn broker_ptr(this: *mut Self) -> shared_ptr<JSHeapBroker> {
        <shared_ptr<JSHeapBroker>>::new_copy((*this).broker)
    }

    #[inline]
    pub unsafe fn schedule(this: *const Self) -> *mut Schedule { (*this).schedule }

    #[inline]
    pub unsafe fn set_schedule(this: *mut Self, schedule: *mut Schedule) { (*this).schedule = schedule; }

    #[inline]
    pub unsafe fn reset_schedule(this: *mut Self) { (*this).schedule = std::ptr::null_mut::<Schedule>(); }

    #[inline]
    pub unsafe fn observe_node_manager(this: *const Self) -> *mut ObserveNodeManager { (*this).observe_node_manager }

    #[inline]
    pub unsafe fn instruction_zone(this: *const Self) -> *mut Zone { (*this).instruction_zone }

    #[inline]
    pub unsafe fn codegen_zone(this: *const Self) -> *mut Zone { (*this).codegen_zone }

    #[inline]
    pub unsafe fn frame(this: *const Self) -> *mut Frame { (*this).frame }

    #[inline]
    pub unsafe fn choose_specialization_context(this: *mut Self) {
        if OptimizedCompilationInfo::function_context_specializing(Self::info(this)) {
            (*this).specialization_context = just::<OuterContext>(OuterContext::with_context(
                OptimizedCompilationInfo::canonical_handle::<Context>(
                    Self::info(this),
                    OptimizedCompilationInfo::context(Self::info(this)),
                    Self::isolate(this),
                ),
                0,
            ));
        } else if V8_FLAGS.always_specialize_for_script_context.to_bool() {
            (*this).specialization_context = get_module_or_script_context(Self::info(this), Self::isolate(this));
        }
    }

    #[inline]
    pub unsafe fn specialization_context(this: *const Self) -> Maybe<OuterContext> { (*this).specialization_context }

    #[inline]
    pub unsafe fn get_code_tracer(this: *const Self) -> *mut CodeTracer {
        if OptimizedCompilationInfo::is_wasm((*this).info) || OptimizedCompilationInfo::is_wasm_builtin((*this).info) {
            return WasmEngine::get_code_tracer(get_wasm_engine());
        }
        Isolate::get_code_tracer((*this).isolate)
    }

    #[inline]
    pub unsafe fn create_typer(this: *mut Self) -> *mut Typer {
        let p = rt::operator_new(size_of::<Typer>()) as *mut Typer;
        Typer::construct(
            p,
            Self::broker(this),
            (*this).typer_flags,
            Self::graph(this),
            OptimizedCompilationInfo::tick_counter(Self::info(this)),
        );
        (*this).typer = p;
        (*this).typer
    }

    #[inline]
    pub unsafe fn add_typer_flag(this: *mut Self, flag: TyperFlag) {
        <Flags<TyperFlag, u8>>::bitor_assign(&raw mut (*this).typer_flags, flag);
    }

    #[inline]
    pub unsafe fn delete_typer(this: *mut Self) {
        if !(*this).typer.is_null() {
            Typer::destroy((*this).typer);
            rt::operator_delete((*this).typer as *mut rt::c_void);
        }
        (*this).typer = std::ptr::null_mut::<Typer>();
    }

    #[inline]
    pub unsafe fn delete_graph_zone(this: *mut Self) {
        (*this).graph = std::ptr::null_mut::<TFGraph>();
        (*this).source_positions = std::ptr::null_mut::<SourcePositionTable>();
        (*this).node_origins = std::ptr::null_mut::<NodeOriginTable>();
        (*this).simplified = std::ptr::null_mut::<SimplifiedOperatorBuilder>();
        (*this).machine = std::ptr::null_mut::<MachineOperatorBuilder>();
        (*this).common = std::ptr::null_mut::<CommonOperatorBuilder>();
        (*this).javascript = std::ptr::null_mut::<JSOperatorBuilder>();
        (*this).jsgraph = std::ptr::null_mut::<JSGraph>();
        (*this).mcgraph = std::ptr::null_mut::<MachineGraph>();
        (*this).schedule = std::ptr::null_mut::<Schedule>();
        ZoneWithName::dispose(&raw mut (*this).graph_zone);
    }

    #[inline]
    pub unsafe fn delete_instruction_zone(this: *mut Self) {
        if (*this).instruction_zone.is_null() {
            return;
        }
        ZoneStatsScope::dispose(&raw mut (*this).instruction_zone_scope);
        (*this).instruction_zone = std::ptr::null_mut::<Zone>();
        (*this).sequence = std::ptr::null_mut::<InstructionSequence>();
    }

    #[inline]
    pub unsafe fn delete_codegen_zone(this: *mut Self) {
        if (*this).codegen_zone.is_null() {
            return;
        }
        ZoneStatsScope::dispose(&raw mut (*this).codegen_zone_scope);
        (*this).codegen_zone = std::ptr::null_mut::<Zone>();
        (*this).dependencies = std::ptr::null_mut::<CompilationDependencies>();
        <shared_ptr<JSHeapBroker>>::reset(&raw mut (*this).broker);
        <shared_ptr<JSHeapBroker>>::assign_move(
            &raw mut (*this).broker,
            &mut rt::scoped(<shared_ptr<JSHeapBroker>>::from_mutrtcvoid(std::ptr::null_mut::<rt::c_void>())).0,
        );
        (*this).frame = std::ptr::null_mut::<Frame>();
    }

    #[inline]
    pub unsafe fn delete_register_allocation_zone(this: *mut Self) {
        if (*this).register_allocation_zone.is_null() {
            return;
        }
        ZoneStatsScope::dispose(&raw mut (*this).register_allocation_zone_scope);
        (*this).register_allocation_zone = std::ptr::null_mut::<Zone>();
        (*this).register_allocation_data = std::ptr::null_mut::<RegisterAllocationData>();
    }

    #[inline]
    pub unsafe fn initialize_frame_data(this: *mut Self, call_descriptor: *mut CallDescriptor) {
        let mut fixed_frame_size: i32 = 0;
        if !call_descriptor.is_null() {
            fixed_frame_size = CallDescriptor::calculate_fixed_frame_size(
                call_descriptor,
                OptimizedCompilationInfo::code_kind(Self::info(this)),
            );
        }
        (*this).frame = Zone::make_frame(Self::codegen_zone(this), fixed_frame_size, Self::codegen_zone(this));
        if (*this).osr_helper.to_bool() {
            OsrHelper::setup_frame(Self::osr_helper(this), Self::frame(this));
        }
    }

    #[inline]
    pub unsafe fn initialize_osr_helper(this: *mut Self) {
        <shared_ptr<OsrHelper>>::assign_move(
            &raw mut (*this).osr_helper,
            &mut rt::scoped(make_shared::<*mut OptimizedCompilationInfo, OsrHelper, *mut OptimizedCompilationInfo>(
                Self::info(this),
            ))
            .0,
        );
    }

    #[inline]
    pub unsafe fn set_start_source_position(this: *mut Self, position: i32) {
        (*this).start_source_position = position;
    }

    #[inline]
    pub unsafe fn start_source_position(this: *const Self) -> i32 { (*this).start_source_position }

    #[inline]
    pub unsafe fn begin_phase_kind(this: *mut Self, phase_kind_name: *const i8) {
        if !Self::pipeline_statistics(this).is_null() {
            TurbofanPipelineStatistics::begin_phase_kind(Self::pipeline_statistics(this), phase_kind_name);
        }
    }

    #[inline]
    pub unsafe fn end_phase_kind(this: *mut Self) {
        if !Self::pipeline_statistics(this).is_null() {
            TurbofanPipelineStatistics::end_phase_kind(Self::pipeline_statistics(this));
        }
    }

    #[inline]
    pub unsafe fn profile_data(this: *const Self) -> *const ProfileDataFromFile { (*this).profile_data }

    #[inline]
    pub unsafe fn set_profile_data(this: *mut Self, profile_data: *const ProfileDataFromFile) {
        (*this).profile_data = profile_data;
    }

    #[inline]
    pub unsafe fn set_runtime_call_stats(this: *mut Self, stats: *mut RuntimeCallStats) {
        (*this).runtime_call_stats = stats;
    }

    #[inline]
    pub unsafe fn has_js_wasm_calls(this: *const Self) -> bool { !(*this).wasm_native_module_for_inlining.is_null() }

    #[inline]
    pub unsafe fn wasm_native_module_for_inlining(this: *const Self) -> *const NativeModule {
        (*this).wasm_native_module_for_inlining
    }

    #[inline]
    pub unsafe fn set_wasm_native_module_for_inlining(this: *mut Self, native_module: *const NativeModule) {
        // We may only inline Wasm functions from at most one module, see below.
        (*this).wasm_native_module_for_inlining = native_module;
    }
}

impl rt::Destroy for TFPipelineData {
    #[inline(always)]
    unsafe fn destroy(this: *mut TFPipelineData) { TFPipelineData::destroy(this) }
}
