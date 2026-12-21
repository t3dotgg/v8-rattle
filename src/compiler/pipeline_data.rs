// Copyright 2024 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/pipeline-data-inl.h

use crate::include::v8_maybe::{Maybe, just, nothing};
use crate::lib::memory::{
    DefaultDeleteArray, UniquePtrArray, default_delete, make_shared_with_arg, shared_ptr,
    shared_ptr_shared_ptr_default_delete, unique_ptr,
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
use crate::src::handles::maybe_handles::MaybeHandle;
use crate::src::logging::runtime_call_stats::RuntimeCallStats;
use crate::src::objects::code::Code;
use crate::src::objects::heap_object::is_native_context_heap_object;
use crate::src::wasm::wasm_code_manager::NativeModule;
use crate::src::wasm::wasm_engine::{WasmEngine, get_wasm_engine};
use crate::src::zone::accounting_allocator::AccountingAllocator;
use crate::src::zone::zone::Zone;
use rt::{Place as _, Ptr, Text as _};

#[inline]
pub unsafe fn get_module_or_script_context(
    info: Ptr<OptimizedCompilationInfo>,
    isolate: Ptr<Isolate>,
) -> Maybe<OuterContext> {
    // DCHECK(v8_flags.always_specialize_for_script_context);
    if info.closure().base.is_null() {
        return nothing::<OuterContext>();
    }
    let mut current = info.closure().context();
    let mut distance: usize = 0;
    while !is_native_context_heap_object(current.base) {
        if current.is_module_context() || current.is_script_context() {
            return just(OuterContext::with_context(info.canonical_handle(current, isolate), distance));
        }
        current = current.previous();
        distance = distance.wrapping_add(1);
    }
    nothing::<OuterContext>()
}

/// Has to run on the main thread, which can give the function another context
/// at any time (see Compiler::get_function_from_eval).
#[inline]
pub unsafe fn choose_specialization_context(
    info: Ptr<OptimizedCompilationInfo>,
    isolate: Ptr<Isolate>,
) -> Maybe<OuterContext> {
    if info.function_context_specializing() {
        rt::dcheck!(info.has_context());
        return just(OuterContext::with_context(info.canonical_handle(info.context(), isolate), 0));
    }
    if V8_FLAGS.always_specialize_for_script_context.to_value() && !info.is_osr() {
        return get_module_or_script_context(info, isolate);
    }
    nothing::<OuterContext>()
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TFPipelineData {
    pub isolate: Ptr<Isolate>,
    /// The wasm module to be used for inlining wasm functions into JS.
    /// The first module wins and inlining of different modules into the same
    /// JS function is not supported. This is necessary because the wasm
    /// instructions use module-specific (non-canonicalized) type indices.
    /// TODO(353475584): Long-term we might want to lift this restriction, i.e.,
    /// support inlining Wasm functions from different Wasm modules in the
    /// Turboshaft implementation to avoid a surprising performance cliff.
    pub wasm_native_module_for_inlining: Ptr<NativeModule>,
    pub allocator: Ptr<AccountingAllocator>,
    pub info: Ptr<OptimizedCompilationInfo>,
    pub debug_name: UniquePtrArray<DefaultDeleteArray<[i8; 0]>, i8>,
    pub may_have_unverifiable_graph: bool,
    pub zone_stats: Ptr<ZoneStats>,
    pub pipeline_statistics: Ptr<TurbofanPipelineStatistics>,
    pub verify_graph: bool,
    pub start_source_position: i32,
    pub osr_helper: shared_ptr<OsrHelper>,
    pub code: MaybeHandle<Code>,
    pub code_generator: Ptr<CodeGenerator>,
    pub typer: Ptr<Typer>,
    pub typer_flags: Flags<TyperFlag, u8>,
    /// All objects in the following group of fields are allocated in graph_zone.
    /// They are all set to nullptr when the graph_zone is destroyed.
    pub graph_zone: ZoneWithName,
    pub graph: Ptr<TFGraph>,
    pub source_positions: Ptr<SourcePositionTable>,
    pub node_origins: Ptr<NodeOriginTable>,
    pub simplified: Ptr<SimplifiedOperatorBuilder>,
    pub machine: Ptr<MachineOperatorBuilder>,
    pub common: Ptr<CommonOperatorBuilder>,
    pub javascript: Ptr<JSOperatorBuilder>,
    pub jsgraph: Ptr<JSGraph>,
    pub mcgraph: Ptr<MachineGraph>,
    pub schedule: Ptr<Schedule>,
    pub observe_node_manager: Ptr<ObserveNodeManager>,
    pub ts_data: unique_ptr<PipelineData, default_delete<PipelineData>>,
    /// All objects in the following group of fields are allocated in
    /// instruction_zone. They are all set to nullptr when the instruction_zone
    /// is destroyed.
    pub instruction_zone_scope: ZoneStatsScope,
    pub instruction_zone: Ptr<Zone>,
    pub sequence: Ptr<InstructionSequence>,
    /// All objects in the following group of fields are allocated in
    /// codegen_zone. They are all set to nullptr when the codegen_zone
    /// is destroyed.
    pub codegen_zone_scope: ZoneStatsScope,
    pub codegen_zone: Ptr<Zone>,
    pub dependencies: Ptr<CompilationDependencies>,
    pub broker: shared_ptr<JSHeapBroker>,
    pub frame: Ptr<Frame>,
    /// All objects in the following group of fields are allocated in
    /// register_allocation_zone. They are all set to nullptr when the zone is
    /// destroyed.
    pub register_allocation_zone_scope: ZoneStatsScope,
    pub register_allocation_zone: Ptr<Zone>,
    pub register_allocation_data: Ptr<RegisterAllocationData>,
    /// Source position output for --trace-turbo.
    pub source_position_output: string,
    pub jump_optimization_info: Ptr<JumpOptimizationInfo>,
    pub assembler_options: AssemblerOptions,
    pub specialization_context: Maybe<OuterContext>,
    /// The maximal combined height of all inlined frames in their unoptimized
    /// state, and the maximal number of arguments pushed during function calls.
    /// Calculated during instruction selection, applied during code generation.
    pub max_unoptimized_frame_height: usize,
    pub max_pushed_argument_count: usize,
    pub runtime_call_stats: Ptr<RuntimeCallStats>,
    pub profile_data: Ptr<ProfileDataFromFile>,
}

impl TFPipelineData {
    /// For main entry point.
    #[inline]
    pub unsafe fn construct(
        &self,
        zone_stats: Ptr<ZoneStats>,
        isolate: Ptr<Isolate>,
        info: Ptr<OptimizedCompilationInfo>,
        pipeline_statistics: Ptr<TurbofanPipelineStatistics>,
    ) {
        self.m().isolate = isolate;
        self.m().wasm_native_module_for_inlining = Ptr::null();
        self.m().allocator = isolate.allocator();
        self.m().info = info;
        self.m().debug_name = self.info.get_debug_name();
        self.m().may_have_unverifiable_graph = V8_FLAGS.turboshaft.to_value();
        self.m().zone_stats = zone_stats;
        self.m().pipeline_statistics = pipeline_statistics;
        self.m().verify_graph = false;
        self.m().start_source_position = NO_SOURCE_POSITION;
        self.m().osr_helper = <shared_ptr<OsrHelper>>::new();
        self.m().code = MaybeHandle::<Code>::new();
        self.m().code_generator = Ptr::null();
        self.m().typer = Ptr::null();
        self.m().typer_flags = <Flags<TyperFlag, u8>>::from_flag_typer_flag(TyperFlag::NoFlags);
        self.m().graph_zone = ZoneWithName::new(self.zone_stats, GRAPH_ZONE_NAME.p().cast(), false);
        self.m().graph = Ptr::null();
        self.m().source_positions = Ptr::null();
        self.m().node_origins = Ptr::null();
        self.m().simplified = Ptr::null();
        self.m().machine = Ptr::null();
        self.m().common = Ptr::null();
        self.m().javascript = Ptr::null();
        self.m().jsgraph = Ptr::null();
        self.m().mcgraph = Ptr::null();
        self.m().schedule = Ptr::null();
        self.m().observe_node_manager = Ptr::null();
        self.m().ts_data = unique_ptr::<PipelineData, default_delete<PipelineData>>::new();
        self.m().instruction_zone_scope = ZoneStatsScope::new(self.zone_stats, INSTRUCTION_ZONE_NAME.p().cast(), false);
        self.m().instruction_zone = self.instruction_zone_scope.zone();
        self.m().sequence = Ptr::null();
        self.m().codegen_zone_scope = ZoneStatsScope::new(self.zone_stats, CODEGEN_ZONE_NAME.p().cast(), false);
        self.m().codegen_zone = self.codegen_zone_scope.zone();
        self.m().dependencies = Ptr::null();
        let p = rt::operator_new(size_of::<JSHeapBroker>()).cast::<JSHeapBroker>();
        p.construct_with_tracing_enabled(
            self.isolate,
            self.info.zone(),
            self.info.trace_heap_broker(),
            info.code_kind(),
        );
        self.m().broker =
            <shared_ptr<JSHeapBroker>>::with_ptr::<shared_ptr_shared_ptr_default_delete<JSHeapBroker, JSHeapBroker>>(p);
        self.m().frame = Ptr::null();
        self.m().register_allocation_zone_scope =
            ZoneStatsScope::new(self.zone_stats, REGISTER_ALLOCATION_ZONE_NAME.p().cast(), false);
        self.m().register_allocation_zone = self.register_allocation_zone_scope.zone();
        self.m().register_allocation_data = Ptr::null();
        self.m().source_position_output = string::new();
        self.m().jump_optimization_info = Ptr::null();
        self.m().assembler_options = AssemblerOptions::default(isolate);
        self.m().specialization_context = nothing::<OuterContext>();
        self.m().max_unoptimized_frame_height = 0;
        self.m().max_pushed_argument_count = 0;
        self.m().runtime_call_stats = Ptr::null();
        self.m().profile_data = Ptr::null();
        let _scope = rt::scoped(PhaseScope::new(pipeline_statistics, c"V8.TFInitPipelineData".p()));
        self.m().graph = self.graph_zone.arrow().make_tf_graph(self.graph_zone.to_zone_ptr());
        self.m().source_positions = self.graph_zone.arrow().make_source_position_table(self.graph);
        self.m().node_origins = if info.trace_turbo_json() {
            self.graph_zone.arrow().make_node_origin_table_tf_graph(self.graph)
        } else {
            Ptr::null()
        };
        self.m().simplified = self.graph_zone.arrow().make_simplified_operator_builder(self.graph_zone.to_zone_ptr());
        let object = self.graph_zone.arrow();
        let a = InstructionSelector::supported_machine_operator_flags();
        let a_2 = InstructionSelector::alignment_requirements();
        self.m().machine = object.make_machine_operator_builder(
            self.graph_zone.to_zone_ptr(),
            MachineType::PointerRepresentation(),
            a,
            a_2,
        );
        self.m().common = self.graph_zone.arrow().make_common_operator_builder(self.graph_zone.to_zone_ptr());
        self.m().javascript = self.graph_zone.arrow().make_js_operator_builder(self.graph_zone.to_zone_ptr());
        self.m().jsgraph = self.graph_zone.arrow().make_js_graph(
            self.isolate,
            self.graph,
            self.common,
            self.javascript,
            self.simplified,
            self.machine,
        );
        self.m().observe_node_manager = if !info.node_observer().is_null() {
            self.graph_zone.arrow().make_observe_node_manager(self.graph_zone.to_zone_ptr())
        } else {
            Ptr::null()
        };
        self.m().dependencies = self.info.zone().make_compilation_dependencies(self.broker.get(), self.info.zone());
    }

    /// For WebAssembly compile entry point.
    #[inline]
    pub unsafe fn construct_with_wasm_engine(
        &self,
        zone_stats: Ptr<ZoneStats>,
        wasm_engine: Ptr<WasmEngine>,
        info: Ptr<OptimizedCompilationInfo>,
        mcgraph: Ptr<MachineGraph>,
        pipeline_statistics: Ptr<TurbofanPipelineStatistics>,
        source_positions: Ptr<SourcePositionTable>,
        node_origins: Ptr<NodeOriginTable>,
        assembler_options: Ptr<AssemblerOptions>,
    ) {
        self.m().isolate = Ptr::null();
        self.m().wasm_native_module_for_inlining = Ptr::null();
        self.m().allocator = wasm_engine.allocator();
        self.m().info = info;
        self.m().debug_name = self.info.get_debug_name();
        self.m().may_have_unverifiable_graph = true;
        self.m().zone_stats = zone_stats;
        self.m().pipeline_statistics = pipeline_statistics;
        self.m().verify_graph = false;
        self.m().start_source_position = NO_SOURCE_POSITION;
        self.m().osr_helper = <shared_ptr<OsrHelper>>::new();
        self.m().code = MaybeHandle::<Code>::new();
        self.m().code_generator = Ptr::null();
        self.m().typer = Ptr::null();
        self.m().typer_flags = <Flags<TyperFlag, u8>>::from_flag_typer_flag(TyperFlag::NoFlags);
        self.m().graph_zone = ZoneWithName::new(self.zone_stats, GRAPH_ZONE_NAME.p().cast(), false);
        self.m().graph = mcgraph.graph();
        self.m().source_positions = source_positions;
        self.m().node_origins = node_origins;
        self.m().simplified = Ptr::null();
        self.m().machine = mcgraph.machine();
        self.m().common = mcgraph.common();
        self.m().javascript = Ptr::null();
        self.m().jsgraph = Ptr::null();
        self.m().mcgraph = mcgraph;
        self.m().schedule = Ptr::null();
        self.m().observe_node_manager = Ptr::null();
        self.m().ts_data = unique_ptr::<PipelineData, default_delete<PipelineData>>::new();
        self.m().instruction_zone_scope = ZoneStatsScope::new(self.zone_stats, INSTRUCTION_ZONE_NAME.p().cast(), false);
        self.m().instruction_zone = self.instruction_zone_scope.zone();
        self.m().sequence = Ptr::null();
        self.m().codegen_zone_scope = ZoneStatsScope::new(self.zone_stats, CODEGEN_ZONE_NAME.p().cast(), false);
        self.m().codegen_zone = self.codegen_zone_scope.zone();
        self.m().dependencies = Ptr::null();
        self.m().broker = <shared_ptr<JSHeapBroker>>::new();
        self.m().frame = Ptr::null();
        self.m().register_allocation_zone_scope =
            ZoneStatsScope::new(self.zone_stats, REGISTER_ALLOCATION_ZONE_NAME.p().cast(), false);
        self.m().register_allocation_zone = self.register_allocation_zone_scope.zone();
        self.m().register_allocation_data = Ptr::null();
        self.m().source_position_output = string::new();
        self.m().jump_optimization_info = Ptr::null();
        self.m().assembler_options = *assembler_options;
        self.m().specialization_context = nothing::<OuterContext>();
        self.m().max_unoptimized_frame_height = 0;
        self.m().max_pushed_argument_count = 0;
        self.m().runtime_call_stats = Ptr::null();
        self.m().profile_data = Ptr::null();
        self.m().simplified = self.graph_zone.arrow().make_simplified_operator_builder(self.graph_zone.to_zone_ptr());
        self.m().javascript = self.graph_zone.arrow().make_js_operator_builder(self.graph_zone.to_zone_ptr());
        self.m().jsgraph = self.graph_zone.arrow().make_js_graph(
            self.isolate,
            self.graph,
            self.common,
            self.javascript,
            self.simplified,
            self.machine,
        );
    }

    /// For CodeStubAssembler and machine graph testing entry point.
    #[inline]
    pub unsafe fn construct_with_info(
        &self,
        zone_stats: Ptr<ZoneStats>,
        info: Ptr<OptimizedCompilationInfo>,
        isolate: Ptr<Isolate>,
        allocator: Ptr<AccountingAllocator>,
        graph: Ptr<TFGraph>,
        jsgraph: Ptr<JSGraph>,
        schedule: Ptr<Schedule>,
        source_positions: Ptr<SourcePositionTable>,
        node_origins: Ptr<NodeOriginTable>,
        jump_opt: Ptr<JumpOptimizationInfo>,
        assembler_options: Ptr<AssemblerOptions>,
        profile_data: Ptr<ProfileDataFromFile>,
    ) {
        self.m().isolate = isolate;
        self.m().wasm_native_module_for_inlining = Ptr::null();
        self.m().allocator = allocator;
        self.m().info = info;
        self.m().debug_name = self.info.get_debug_name();
        self.m().may_have_unverifiable_graph = true;
        self.m().zone_stats = zone_stats;
        self.m().pipeline_statistics = Ptr::null();
        self.m().verify_graph = false;
        self.m().start_source_position = NO_SOURCE_POSITION;
        self.m().osr_helper = <shared_ptr<OsrHelper>>::new();
        self.m().code = MaybeHandle::<Code>::new();
        self.m().code_generator = Ptr::null();
        self.m().typer = Ptr::null();
        self.m().typer_flags = <Flags<TyperFlag, u8>>::from_flag_typer_flag(TyperFlag::NoFlags);
        self.m().graph_zone = ZoneWithName::new(self.zone_stats, GRAPH_ZONE_NAME.p().cast(), false);
        self.m().graph = graph;
        self.m().source_positions = source_positions;
        self.m().node_origins = node_origins;
        self.m().simplified = Ptr::null();
        self.m().machine = Ptr::null();
        self.m().common = Ptr::null();
        self.m().javascript = Ptr::null();
        self.m().jsgraph = Ptr::null();
        self.m().mcgraph = Ptr::null();
        self.m().schedule = schedule;
        self.m().observe_node_manager = Ptr::null();
        self.m().ts_data = unique_ptr::<PipelineData, default_delete<PipelineData>>::new();
        self.m().instruction_zone_scope = ZoneStatsScope::new(self.zone_stats, INSTRUCTION_ZONE_NAME.p().cast(), false);
        self.m().instruction_zone = self.instruction_zone_scope.zone();
        self.m().sequence = Ptr::null();
        self.m().codegen_zone_scope = ZoneStatsScope::new(self.zone_stats, CODEGEN_ZONE_NAME.p().cast(), false);
        self.m().codegen_zone = self.codegen_zone_scope.zone();
        self.m().dependencies = Ptr::null();
        self.m().broker = <shared_ptr<JSHeapBroker>>::new();
        self.m().frame = Ptr::null();
        self.m().register_allocation_zone_scope =
            ZoneStatsScope::new(self.zone_stats, REGISTER_ALLOCATION_ZONE_NAME.p().cast(), false);
        self.m().register_allocation_zone = self.register_allocation_zone_scope.zone();
        self.m().register_allocation_data = Ptr::null();
        self.m().source_position_output = string::new();
        self.m().jump_optimization_info = jump_opt;
        self.m().assembler_options = *assembler_options;
        self.m().specialization_context = nothing::<OuterContext>();
        self.m().max_unoptimized_frame_height = 0;
        self.m().max_pushed_argument_count = 0;
        self.m().runtime_call_stats = Ptr::null();
        self.m().profile_data = profile_data;
        if !jsgraph.is_null() {
            self.m().jsgraph = jsgraph;
            self.m().simplified = jsgraph.simplified();
            self.m().machine = jsgraph.machine();
            self.m().common = jsgraph.common();
            self.m().javascript = jsgraph.javascript();
        } else if !self.graph.is_null() {
            self.m().simplified =
                self.graph_zone.arrow().make_simplified_operator_builder(self.graph_zone.to_zone_ptr());
            let object = self.graph_zone.arrow();
            let a = InstructionSelector::supported_machine_operator_flags();
            let a_2 = InstructionSelector::alignment_requirements();
            self.m().machine = object.make_machine_operator_builder(
                self.graph_zone.to_zone_ptr(),
                MachineType::PointerRepresentation(),
                a,
                a_2,
            );
            self.m().common = self.graph_zone.arrow().make_common_operator_builder(self.graph_zone.to_zone_ptr());
            self.m().javascript = self.graph_zone.arrow().make_js_operator_builder(self.graph_zone.to_zone_ptr());
            self.m().jsgraph = self.graph_zone.arrow().make_js_graph(
                self.isolate,
                self.graph,
                self.common,
                self.javascript,
                self.simplified,
                self.machine,
            );
        }
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        // Must happen before zones are destroyed.
        if !self.code_generator.is_null() {
            self.code_generator.delete();
        }
        self.m().code_generator = Ptr::null();
        self.delete_typer();
        self.delete_register_allocation_zone();
        self.delete_instruction_zone();
        self.delete_codegen_zone();
        self.delete_graph_zone();
        self.source_position_output.destroy();
        self.register_allocation_zone_scope.destroy();
        self.broker.destroy();
        self.codegen_zone_scope.destroy();
        self.instruction_zone_scope.destroy();
        self.ts_data.destroy::<(), (), (), ()>();
        self.graph_zone.destroy();
        self.osr_helper.destroy();
        self.debug_name.destroy();
    }

    #[inline]
    pub unsafe fn isolate(&self) -> Ptr<Isolate> { self.isolate }

    #[inline]
    pub unsafe fn info(&self) -> Ptr<OptimizedCompilationInfo> { self.info }

    #[inline]
    pub unsafe fn zone_stats(&self) -> Ptr<ZoneStats> { self.zone_stats }

    #[inline]
    pub unsafe fn dependencies(&self) -> Ptr<CompilationDependencies> { self.dependencies }

    #[inline]
    pub unsafe fn pipeline_statistics(&self) -> Ptr<TurbofanPipelineStatistics> { self.pipeline_statistics }

    #[inline]
    pub unsafe fn osr_helper(&self) -> Ptr<OsrHelper> { self.osr_helper.get() }

    #[inline]
    pub unsafe fn osr_helper_ptr(&self) -> shared_ptr<OsrHelper> { shared_ptr::new_copy(self.osr_helper) }

    #[inline]
    pub unsafe fn set_verify_graph(&self, value: bool) { self.m().verify_graph = value; }

    #[inline]
    pub unsafe fn code_generator(&self) -> Ptr<CodeGenerator> { self.code_generator }

    #[inline]
    pub unsafe fn graph_zone(&self) -> Ptr<Zone> { self.graph_zone.to_zone_ptr() }

    #[inline]
    pub unsafe fn graph(&self) -> Ptr<TFGraph> { self.graph }

    #[inline]
    pub unsafe fn release_graph_zone(&self, ret: Ptr<ZoneWithName>) {
        ret.construct_move(self.graph_zone.p());
        let _temp = rt::guard(ret);
        // Call `delete_graph_zone` to reset all pointers. The actual zone is not
        // released because we moved it away.
        self.delete_graph_zone();
        core::mem::forget(_temp);
    }

    #[inline]
    pub unsafe fn source_positions(&self) -> Ptr<SourcePositionTable> { self.source_positions }

    #[inline]
    pub unsafe fn node_origins(&self) -> Ptr<NodeOriginTable> { self.node_origins }

    #[inline]
    pub unsafe fn machine(&self) -> Ptr<MachineOperatorBuilder> { self.machine }

    #[inline]
    pub unsafe fn common(&self) -> Ptr<CommonOperatorBuilder> { self.common }

    #[inline]
    pub unsafe fn jsgraph(&self) -> Ptr<JSGraph> { self.jsgraph }

    #[inline]
    pub unsafe fn mcgraph(&self) -> Ptr<MachineGraph> { self.mcgraph }

    #[inline]
    pub unsafe fn broker(&self) -> Ptr<JSHeapBroker> { self.broker.get() }

    #[inline]
    pub unsafe fn broker_ptr(&self) -> shared_ptr<JSHeapBroker> { shared_ptr::new_copy(self.broker) }

    #[inline]
    pub unsafe fn schedule(&self) -> Ptr<Schedule> { self.schedule }

    #[inline]
    pub unsafe fn set_schedule(&self, schedule: Ptr<Schedule>) {
        rt::dcheck!(self.schedule.is_null());
        self.m().schedule = schedule;
    }

    #[inline]
    pub unsafe fn reset_schedule(&self) { self.m().schedule = Ptr::null(); }

    #[inline]
    pub unsafe fn observe_node_manager(&self) -> Ptr<ObserveNodeManager> { self.observe_node_manager }

    #[inline]
    pub unsafe fn instruction_zone(&self) -> Ptr<Zone> { self.instruction_zone }

    #[inline]
    pub unsafe fn codegen_zone(&self) -> Ptr<Zone> { self.codegen_zone }

    #[inline]
    pub unsafe fn frame(&self) -> Ptr<Frame> { self.frame }

    #[inline]
    pub unsafe fn set_specialization_context(&self, context: Maybe<OuterContext>) {
        self.m().specialization_context = context;
    }

    #[inline]
    pub unsafe fn specialization_context(&self) -> Maybe<OuterContext> { self.specialization_context }

    #[inline]
    pub unsafe fn get_code_tracer(&self) -> Ptr<CodeTracer> {
        if self.info.is_wasm() || self.info.is_wasm_builtin() {
            return get_wasm_engine().get_code_tracer();
        }
        self.isolate.get_code_tracer()
    }

    #[inline]
    pub unsafe fn create_typer(&self) -> Ptr<Typer> {
        rt::dcheck!(self.typer.is_null());
        let p = rt::operator_new(size_of::<Typer>()).cast::<Typer>();
        p.construct(self.broker(), self.typer_flags, self.graph(), self.info().tick_counter());
        self.m().typer = p;
        self.typer
    }

    #[inline]
    pub unsafe fn add_typer_flag(&self, flag: TyperFlag) {
        rt::dcheck!(self.typer.is_null());
        self.typer_flags.bitor_assign(flag);
    }

    #[inline]
    pub unsafe fn delete_typer(&self) {
        if !self.typer.is_null() {
            self.typer.destroy();
            rt::operator_delete(self.typer.cast::<rt::c_void>());
        }
        self.m().typer = Ptr::null();
    }

    #[inline]
    pub unsafe fn delete_graph_zone(&self) {
        self.m().graph = Ptr::null();
        self.m().source_positions = Ptr::null();
        self.m().node_origins = Ptr::null();
        self.m().simplified = Ptr::null();
        self.m().machine = Ptr::null();
        self.m().common = Ptr::null();
        self.m().javascript = Ptr::null();
        self.m().jsgraph = Ptr::null();
        self.m().mcgraph = Ptr::null();
        self.m().schedule = Ptr::null();
        self.graph_zone.dispose();
    }

    #[inline]
    pub unsafe fn delete_instruction_zone(&self) {
        if self.instruction_zone.is_null() {
            return;
        }
        self.instruction_zone_scope.dispose();
        self.m().instruction_zone = Ptr::null();
        self.m().sequence = Ptr::null();
    }

    #[inline]
    pub unsafe fn delete_codegen_zone(&self) {
        if self.codegen_zone.is_null() {
            return;
        }
        self.codegen_zone_scope.dispose();
        self.m().codegen_zone = Ptr::null();
        self.m().dependencies = Ptr::null();
        self.broker.reset();
        self.broker.assign_move(Ptr::to(&mut rt::scoped(<shared_ptr<JSHeapBroker>>::from_ptrrtcvoid(Ptr::null())).0));
        self.m().frame = Ptr::null();
    }

    #[inline]
    pub unsafe fn delete_register_allocation_zone(&self) {
        if self.register_allocation_zone.is_null() {
            return;
        }
        self.register_allocation_zone_scope.dispose();
        self.m().register_allocation_zone = Ptr::null();
        self.m().register_allocation_data = Ptr::null();
    }

    #[inline]
    pub unsafe fn initialize_frame_data(&self, call_descriptor: Ptr<CallDescriptor>) {
        rt::dcheck!(self.frame.is_null());
        let mut fixed_frame_size: i32 = 0;
        if !call_descriptor.is_null() {
            fixed_frame_size = call_descriptor.calculate_fixed_frame_size(self.info().code_kind());
        }
        self.m().frame = self.codegen_zone().make_frame(fixed_frame_size, self.codegen_zone());
        if self.osr_helper.to_bool() {
            self.osr_helper().setup_frame(self.frame());
        }
    }

    #[inline]
    pub unsafe fn initialize_osr_helper(&self) {
        // DCHECK_NULL(osr_helper);
        self.osr_helper.assign_move(Ptr::to(&mut rt::scoped(make_shared_with_arg::<OsrHelper, _, _>(self.info())).0));
    }

    #[inline]
    pub unsafe fn set_start_source_position(&self, position: i32) {
        rt::dcheck!(self.start_source_position == NO_SOURCE_POSITION);
        self.m().start_source_position = position;
    }

    #[inline]
    pub unsafe fn start_source_position(&self) -> i32 { self.start_source_position }

    #[inline]
    pub unsafe fn begin_phase_kind(&self, phase_kind_name: Ptr<i8>) {
        if !self.pipeline_statistics().is_null() {
            self.pipeline_statistics().begin_phase_kind(phase_kind_name);
        }
    }

    #[inline]
    pub unsafe fn end_phase_kind(&self) {
        if !self.pipeline_statistics().is_null() {
            self.pipeline_statistics().end_phase_kind();
        }
    }

    #[inline]
    pub unsafe fn profile_data(&self) -> Ptr<ProfileDataFromFile> { self.profile_data }

    #[inline]
    pub unsafe fn set_profile_data(&self, profile_data: Ptr<ProfileDataFromFile>) {
        self.m().profile_data = profile_data;
    }

    #[inline]
    pub unsafe fn set_runtime_call_stats(&self, stats: Ptr<RuntimeCallStats>) { self.m().runtime_call_stats = stats; }

    #[inline]
    pub unsafe fn has_js_wasm_calls(&self) -> bool { !self.wasm_native_module_for_inlining.is_null() }

    #[inline]
    pub unsafe fn wasm_native_module_for_inlining(&self) -> Ptr<NativeModule> { self.wasm_native_module_for_inlining }

    #[inline]
    pub unsafe fn set_wasm_native_module_for_inlining(&self, native_module: Ptr<NativeModule>) {
        // We may only inline Wasm functions from at most one module, see below.
        rt::dcheck!(self.wasm_native_module_for_inlining.is_null());
        self.m().wasm_native_module_for_inlining = native_module;
    }
}

impl rt::Destroy for TFPipelineData {
    #[inline(always)]
    unsafe fn destroy(this: *mut TFPipelineData) { TFPipelineData::destroy(&*this) }
}
