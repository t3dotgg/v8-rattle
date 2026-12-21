// Copyright 2023 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/turboshaft/phase.cc, src/compiler/turboshaft/phase.h

use crate::include::v8_maybe::NewWithZone;
use crate::lib::fstream::ofstream;
use crate::lib::functional::function_8;
use crate::lib::ios::ios_base;
use crate::lib::memory::{DefaultDeleteArray, UniquePtrArray, default_delete, shared_ptr, unique_ptr};
use crate::lib::optional::{
    OptionalCodegenComponent, OptionalGraphComponent, OptionalInstructionComponent, OptionalRegisterComponent,
    __optional_destruct_base, __optional_storage_base, optional_3,
};
use crate::lib::ostream::{ostream, print_str};
use crate::lib::string::string;
use crate::src::base::small_vector::NewWithObject;
use crate::src::base::template_meta_programming::string_literal::{
    STRING_LITERAL_11_VALUE, STRING_LITERAL_13_VALUE, STRING_LITERAL_17_VALUE, STRING_LITERAL_25_VALUE,
};
use crate::src::codegen::assembler::{AssemblerOptions, JumpOptimizationInfo};
use crate::src::codegen::optimized_compilation_info::OptimizedCompilationInfo;
use crate::src::codegen::register_configuration::RegisterConfiguration;
use crate::src::codegen::signature::FunctionSig;
use crate::src::compiler::backend::code_generator::CodeGenerator;
use crate::src::compiler::backend::instruction::InstructionSequence;
use crate::src::compiler::backend::register_allocator::RegisterAllocationData;
use crate::src::compiler::compilation_dependencies::{CompilationDependencies, CompilationDependency};
use crate::src::compiler::compiler_source_position_table::SourcePositionTable;
use crate::src::compiler::frame::Frame;
use crate::src::compiler::js_heap_broker::{JSHeapBroker, UnparkedScopeIfNeeded};
use crate::src::compiler::linkage::{CallDescriptor, Linkage};
use crate::src::compiler::node_origin_table::NodeOriginTable;
use crate::src::compiler::osr::OsrHelper;
use crate::src::compiler::pipeline_statistics::TurbofanPipelineStatistics;
use crate::src::compiler::turbofan_graph_visualizer::TurboJsonFile;
use crate::src::compiler::turboshaft::graph::{Graph, GraphOrigin, print_graph};
use crate::src::compiler::turboshaft::graph_visualizer::{
    as_json, print_turboshaft_custom_data_per_operation, print_turboshaft_graph_as_json,
};
use crate::src::compiler::turboshaft::index::OpIndex;
use crate::src::compiler::turboshaft::operations::COMPILATION_ZONE_NAME;
use crate::src::compiler::turboshaft::wasm_revec_reducer::WasmRevecAnalyzer;
use crate::src::compiler::turboshaft::wasm_shuffle_reducer::WasmShuffleAnalyzer;
use crate::src::compiler::turboshaft::zone_with_name::ZoneWithName;
use crate::src::compiler::zone_stats::ZoneStats;
use crate::src::copies::lib::memory::make_unique_code_generator;
use crate::src::diagnostics::code_tracer::{CodeTracer, StreamScope};
use crate::src::execution::isolate::Isolate;
use crate::src::flags::flags::V8_FLAGS;
use crate::src::handles::handles::Handle_2;
use crate::src::handles::maybe_handles::MaybeHandle;
use crate::src::interpreter::interpreter::BytecodeHandlerData;
use crate::src::logging::runtime_call_stats::RuntimeCallStats;
use crate::src::objects::code::Code;
use crate::src::utils::ostreams::{print_collection, print_register_representation};
use crate::src::wasm::value_type::CanonicalSig;
use crate::src::wasm::wasm_engine::get_wasm_engine;
use crate::src::wasm::wasm_module::WasmModule;
use crate::src::wasm::wasm_objects::WasmTrustedInstanceData;
use crate::src::zone::accounting_allocator::AccountingAllocator;
use crate::src::zone::zone::Zone;
use rt::{Place as _, Ptr, Text as _};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ComponentWithZone {
    pub zone: ZoneWithName,
}

impl ComponentWithZone {
    #[inline]
    pub unsafe fn destroy(&self) { self.zone.destroy(); }

    #[inline]
    pub unsafe fn from_graph_zone(zone_stats: Ptr<ZoneStats>) -> Self {
        Self { zone: ZoneWithName::new(zone_stats, STRING_LITERAL_11_VALUE.p().c_str(), false) }
    }

    #[inline]
    pub unsafe fn from_codegen_zone(zone_stats: Ptr<ZoneStats>) -> Self {
        Self { zone: ZoneWithName::new(zone_stats, STRING_LITERAL_13_VALUE.p().c_str(), false) }
    }

    #[inline]
    pub unsafe fn from_instruction_zone(zone_stats: Ptr<ZoneStats>) -> Self {
        Self { zone: ZoneWithName::new(zone_stats, STRING_LITERAL_17_VALUE.p().c_str(), false) }
    }

    #[inline]
    pub unsafe fn from_register_allocation_zone(zone_stats: Ptr<ZoneStats>) -> Self {
        Self { zone: ZoneWithName::new(zone_stats, STRING_LITERAL_25_VALUE.p().c_str(), false) }
    }

    #[inline]
    pub unsafe fn construct(&self, existing_zone: Ptr<ZoneWithName>) { self.zone.construct_move(existing_zone); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BuiltinComponent {
    pub call_descriptor: Ptr<CallDescriptor>,
    pub bytecode_handler_data: optional_3<BytecodeHandlerData>,
}

impl BuiltinComponent {
    #[inline]
    pub unsafe fn new(
        call_descriptor: Ptr<CallDescriptor>,
        bytecode_handler_data: optional_3<BytecodeHandlerData>,
    ) -> Self {
        Self { call_descriptor, bytecode_handler_data }
    }
}

rt::forward!(BuiltinComponent as NewWithObject<Ptr<CallDescriptor>, optional_3<BytecodeHandlerData>>: new(call_descriptor: Ptr<CallDescriptor>, bytecode_handler_data: optional_3<BytecodeHandlerData>) -> Self = Self::new);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GraphComponent {
    pub base: ComponentWithZone,
    pub graph: Ptr<Graph>,
    pub source_positions: Ptr<SourcePositionTable>,
    pub node_origins: Ptr<NodeOriginTable>,
    pub graph_has_special_rpo: bool,
    pub graph_has_lowered_fast_api_calls: bool,
}

rt::derives!(GraphComponent, base: ComponentWithZone);

impl GraphComponent {
    #[inline]
    pub unsafe fn construct(&self, p1: Ptr<ZoneWithName>) {
        ComponentWithZone::construct(self, p1);
        self.m().graph = Ptr::null();
        self.m().source_positions = Ptr::null();
        self.m().node_origins = Ptr::null();
        self.m().graph_has_special_rpo = false;
        self.m().graph_has_lowered_fast_api_calls = false;
    }

    #[inline]
    pub unsafe fn new(p1: Ptr<ZoneStats>) -> Self {
        Self {
            base: ComponentWithZone::from_graph_zone(p1),
            graph: Ptr::null(),
            source_positions: Ptr::null(),
            node_origins: Ptr::null(),
            graph_has_special_rpo: false,
            graph_has_lowered_fast_api_calls: false,
        }
    }

    #[inline]
    pub unsafe fn destroy(&self) { ComponentWithZone::destroy(self); }
}

rt::forward!(GraphComponent as NewWithZone<Ptr<ZoneStats>, false, (), (), (), false>: new(p1: Ptr<ZoneStats>) -> Self = Self::new);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodegenComponent {
    pub base: ComponentWithZone,
    pub frame: Ptr<Frame>,
    pub code_generator: unique_ptr<CodeGenerator, default_delete<CodeGenerator>>,
    pub dependencies: Ptr<CompilationDependency>,
    /// TODO(nicohartmann): Make {osr_helper} an optional once TurboFan's
    /// PipelineData is gone.
    pub osr_helper: shared_ptr<OsrHelper>,
    pub jump_optimization_info: Ptr<JumpOptimizationInfo>,
    pub max_unoptimized_frame_height: usize,
    pub max_pushed_argument_count: usize,
}

rt::derives!(CodegenComponent, base: ComponentWithZone);

impl CodegenComponent {
    #[inline]
    pub unsafe fn new(p1: Ptr<ZoneStats>) -> Self {
        Self {
            base: ComponentWithZone::from_codegen_zone(p1),
            frame: Ptr::null(),
            code_generator: unique_ptr::new(),
            dependencies: Ptr::null(),
            osr_helper: shared_ptr::new(),
            jump_optimization_info: Ptr::null(),
            max_unoptimized_frame_height: 0,
            max_pushed_argument_count: 0,
        }
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.osr_helper.destroy();
        self.code_generator.destroy::<(), (), (), ()>();
        ComponentWithZone::destroy(self);
    }
}

rt::forward!(CodegenComponent as NewWithZone<Ptr<ZoneStats>, false, (), (), (), false>: new(p1: Ptr<ZoneStats>) -> Self = Self::new);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InstructionComponent {
    pub base: ComponentWithZone,
    pub sequence: Ptr<InstructionSequence>,
}

rt::derives!(InstructionComponent, base: ComponentWithZone);

impl InstructionComponent {
    #[inline]
    pub unsafe fn new(p1: Ptr<ZoneStats>) -> Self {
        Self { base: ComponentWithZone::from_instruction_zone(p1), sequence: Ptr::null() }
    }

    #[inline]
    pub unsafe fn destroy(&self) { ComponentWithZone::destroy(self); }
}

rt::forward!(InstructionComponent as NewWithZone<Ptr<ZoneStats>, false, (), (), (), false>: new(p1: Ptr<ZoneStats>) -> Self = Self::new);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegisterComponent {
    pub base: ComponentWithZone,
    pub allocation_data: Ptr<RegisterAllocationData>,
}

rt::derives!(RegisterComponent, base: ComponentWithZone);

impl RegisterComponent {
    #[inline]
    pub unsafe fn new(p1: Ptr<ZoneStats>) -> Self {
        Self { base: ComponentWithZone::from_register_allocation_zone(p1), allocation_data: Ptr::null() }
    }

    #[inline]
    pub unsafe fn destroy(&self) { ComponentWithZone::destroy(self); }
}

rt::forward!(RegisterComponent as NewWithZone<Ptr<ZoneStats>, false, (), (), (), false>: new(p1: Ptr<ZoneStats>) -> Self = Self::new);

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum TurboshaftPipelineKind {
    JS,
    Wasm,
    CSA,
    TSABuiltin,
    JSToWasm,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PipelineData {
    pub zone_stats: Ptr<ZoneStats>,
    /// The {compilation_zone} outlives the entire compilation pipeline. It is
    /// shared between all phases (including code gen where the graph zone is gone
    /// already).
    pub compilation_zone: ZoneWithName,
    pub pipeline_kind: TurboshaftPipelineKind,
    pub isolate: Ptr<Isolate>,
    pub info: Ptr<OptimizedCompilationInfo>,
    pub debug_name: UniquePtrArray<DefaultDeleteArray<[i8; 0]>, i8>,
    /// TODO(nicohartmann): Use unique_ptr once TurboFan's pipeline data is gone.
    pub broker: shared_ptr<JSHeapBroker>,
    pub pipeline_statistics: Ptr<TurbofanPipelineStatistics>,
    pub dependencies: Ptr<CompilationDependencies>,
    pub start_source_position: i32,
    pub assembler_options: AssemblerOptions,
    pub code: MaybeHandle<Code>,
    pub source_position_output: string,
    pub runtime_call_stats: Ptr<RuntimeCallStats>,
    pub linkage: Ptr<Linkage>,
    /// Components
    pub builtin_component: optional_3<BuiltinComponent>,
    pub graph_component: OptionalGraphComponent,
    pub codegen_component: OptionalCodegenComponent,
    pub instruction_component: OptionalInstructionComponent,
    pub register_component: OptionalRegisterComponent,
    /// TODO(14108): Consider splitting wasm members into its own WasmPipelineData
    /// if we need many of them.
    pub wasm_module_sig: Ptr<FunctionSig>,
    pub wasm_canonical_sig: Ptr<CanonicalSig>,
    pub wasm_module: Ptr<WasmModule>,
    /// The Wasm instance data of the inlined Wasm module. Set only during
    /// Wasm-in-JS inlining in the JS pipeline.
    pub wasm_instance: Handle_2<WasmTrustedInstanceData>,
    pub wasm_shuffle_analyzer: Ptr<WasmShuffleAnalyzer>,
    /// When creating the Turboshaft graph from Maglev for Turbolev, we record in
    /// {turbolev_graph_has_inlineable_wasm_calls} whether there are inlineable
    /// Wasm calls. This way, the WasmInJSInliningPhase can be ran conditionally
    /// and avoid a useless CopyingPhase for pure-JS functions, in order to reduce
    /// compile time.
    /// TODO(dmercadier,353475584): once WasmInJSInliningPhase has been merged with
    /// MachineLoweringPhase, we can get rid of this trick, since the
    /// MachineLoweringPhase runs unconditionally anyways.
    pub turbolev_graph_has_inlineable_wasm_calls: bool,
    /// {wasm_in_js_inlined_any_body} is set to true if we successfully inlined
    /// at least one Wasm body during the WasmInJSInliningPhase. This is used to
    /// predicate the subsequent WasmGCOptimizePhase, avoiding running it if no
    /// Wasm body was inlined (e.g., if we only inlined JS-to-Wasm wrappers but
    /// bailed out of body inlining).
    pub wasm_in_js_inlined_any_body: bool,
    pub wasm_revec_analyzer: Ptr<WasmRevecAnalyzer>,
    pub wasm_revec_percent: i32,
}

impl PipelineData {
    #[inline]
    pub unsafe fn destroy(&self) {
        self.register_component.destroy();
        self.instruction_component.destroy();
        self.codegen_component.destroy();
        self.graph_component.destroy();
        self.source_position_output.destroy();
        self.broker.destroy();
        self.debug_name.destroy();
        self.compilation_zone.destroy();
    }

    #[inline]
    pub unsafe fn construct(
        &self,
        zone_stats: Ptr<ZoneStats>,
        pipeline_kind: TurboshaftPipelineKind,
        isolate: Ptr<Isolate>,
        info: Ptr<OptimizedCompilationInfo>,
        assembler_options: Ptr<AssemblerOptions>,
        start_source_position: i32,
    ) {
        self.m().zone_stats = zone_stats;
        self.m().compilation_zone = ZoneWithName::new(zone_stats, COMPILATION_ZONE_NAME.p().cast(), false);
        self.m().pipeline_kind = pipeline_kind;
        self.m().isolate = isolate;
        self.m().info = info;
        self.m().debug_name = if !self.info.is_null() {
            self.info.get_debug_name()
        } else {
            UniquePtrArray::<DefaultDeleteArray<[i8; 0]>, i8>::new()
        };
        self.m().broker = <shared_ptr<JSHeapBroker>>::new();
        self.m().pipeline_statistics = Ptr::null();
        self.m().dependencies = Ptr::null();
        self.m().start_source_position = start_source_position;
        self.m().assembler_options = *assembler_options;
        self.m().code = MaybeHandle::<Code>::new();
        self.m().source_position_output = string::new();
        self.m().runtime_call_stats = Ptr::null();
        self.m().linkage = Ptr::null();
        self.m().builtin_component = optional_3::<BuiltinComponent>::new();
        self.m().graph_component = OptionalGraphComponent::new();
        self.m().codegen_component = OptionalCodegenComponent::new();
        self.m().instruction_component = OptionalInstructionComponent::new();
        self.m().register_component = OptionalRegisterComponent::new();
        self.m().wasm_module_sig = Ptr::null();
        self.m().wasm_canonical_sig = Ptr::null();
        self.m().wasm_module = Ptr::null();
        self.m().wasm_instance = Handle_2::<WasmTrustedInstanceData>::new();
        self.m().wasm_shuffle_analyzer = Ptr::null();
        self.m().turbolev_graph_has_inlineable_wasm_calls = false;
        self.m().wasm_in_js_inlined_any_body = false;
        self.m().wasm_revec_analyzer = Ptr::null();
        self.m().wasm_revec_percent = 0;
        // DCHECK_EQ(assembler_options.is_wasm, info->is_wasm() || info->is_wasm_builtin());
        if !info.is_null() {}
    }

    #[inline]
    pub unsafe fn initialize_broker_and_dependencies(
        &self,
        mut broker: shared_ptr<JSHeapBroker>,
        dependencies: Ptr<CompilationDependencies>,
    ) {
        let _broker = rt::guard(broker.p());
        // DCHECK_NULL(broker.get());
        rt::dcheck!(self.dependencies.is_null());
        // DCHECK_NOT_NULL(broker);
        rt::dcheck!(!dependencies.is_null());
        self.broker.assign_move(broker.p());
        self.m().dependencies = dependencies;
    }

    #[inline]
    pub unsafe fn initialize_builtin_component(
        &self,
        mut call_descriptor: Ptr<CallDescriptor>,
        mut bytecode_handler_data: optional_3<BytecodeHandlerData>,
    ) {
        // DCHECK(!builtin_component.has_value());
        self.builtin_component.emplace_4(call_descriptor.p(), bytecode_handler_data.p());
    }

    #[inline]
    pub unsafe fn initialize_graph_component(
        &self,
        source_positions: Ptr<SourcePositionTable>,
        mut origin: GraphOrigin,
    ) {
        // DCHECK(!graph_component.has_value());
        self.graph_component.emplace_with_arg_3::<ZoneStats, Ptr<ZoneStats>>(self.zone_stats.p());
        let zone = self.graph_component.arrow_mut().zone.p();
        self.graph_component.arrow_mut().m().graph = zone.make_graph(zone, origin.p());
        self.graph_component.arrow_mut().m().source_positions = source_positions;
        if !self.info.is_null() && self.info.trace_turbo_json() {
            self.graph_component.arrow_mut().m().node_origins = zone.make_node_origin_table(zone);
        }
    }

    #[inline]
    pub unsafe fn initialize_graph_component_with_graph_zone(
        &self,
        graph_zone: Ptr<ZoneWithName>,
        source_positions: Ptr<SourcePositionTable>,
        node_origins: Ptr<NodeOriginTable>,
        mut origin: GraphOrigin,
    ) {
        // DCHECK(!graph_component.has_value());
        self.graph_component.emplace(graph_zone);
        let zone = self.graph_component.arrow_mut().zone.p();
        self.graph_component.arrow_mut().m().graph = zone.make_graph(zone, origin.p());
        self.graph_component.arrow_mut().m().source_positions = source_positions;
        self.graph_component.arrow_mut().m().node_origins = node_origins;
        if self.graph_component.arrow_mut().node_origins.is_null()
            && !self.info.is_null()
            && self.info.trace_turbo_json()
        {
            self.graph_component.arrow_mut().m().node_origins = zone.make_node_origin_table(zone);
        }
    }

    #[inline]
    pub unsafe fn clear_graph_component(&self) {
        // DCHECK(graph_component.has_value());
        __optional_destruct_base::<GraphComponent>::reset_graph_component(&self.graph_component.base);
    }

    #[inline]
    pub unsafe fn initialize_codegen_component(
        &self,
        mut osr_helper: shared_ptr<OsrHelper>,
        jump_optimization_info: Ptr<JumpOptimizationInfo>,
    ) {
        let _osr_helper = rt::guard(osr_helper.p());
        // DCHECK(!codegen_component.has_value());
        self.codegen_component.emplace_with_arg_3::<ZoneStats, Ptr<ZoneStats>>(self.zone_stats.p());
        self.codegen_component.arrow_mut().osr_helper.assign_move(osr_helper.p());
        self.codegen_component.arrow_mut().m().jump_optimization_info = jump_optimization_info;
    }

    #[inline]
    pub unsafe fn clear_codegen_component(&self) {
        // DCHECK(codegen_component.has_value());
        __optional_destruct_base::<CodegenComponent>::reset_codegen_component(&self.codegen_component.base);
    }

    #[inline]
    pub unsafe fn initialize_code_generator(&self, linkage: Ptr<Linkage>) {
        // DCHECK(codegen_component.has_value());
        let cg = self.codegen_component.deref_mut_2();
        // DCHECK_NULL(codegen_component->code_generator);
        rt::dcheck!(self.assembler_options.is_wasm == (self.info().is_wasm() || self.info().is_wasm_builtin()));
        let osr_helper = optional_3::<OsrHelper>::new();
        if cg.osr_helper.to_bool() {
            osr_helper.assign_value_2::<Ptr<OsrHelper>>(*cg.osr_helper.deref());
        }
        cg.code_generator.assign_move::<(), (), ()>(Ptr::to(
            &mut rt::scoped({
                let a = self.sequence();
                let a_2 = self.info.builtin();
                let a_3 = if V8_FLAGS.trace_turbo_stack_accesses.to_value() {
                    self.debug_name.get()
                } else {
                    Ptr::<i8>::null()
                };
                make_unique_code_generator(
                    cg.zone.to_zone_ptr(),
                    cg.frame,
                    linkage,
                    a,
                    self.info,
                    self.isolate,
                    osr_helper,
                    self.start_source_position,
                    cg.jump_optimization_info,
                    self.assembler_options.p(),
                    a_2,
                    cg.max_unoptimized_frame_height,
                    cg.max_pushed_argument_count,
                    a_3,
                )
            })
            .0,
        ));
    }

    #[inline]
    pub unsafe fn initialize_instruction_component(&self, call_descriptor: Ptr<CallDescriptor>) {
        // DCHECK(!instruction_component.has_value());
        self.instruction_component
            .emplace_with_arg_2::<Ptr<ZoneStats>, Ptr<ZoneStats>>(Ptr::to(&mut self.zone_stats()));
        let zone = self.instruction_component.arrow_mut_2().zone.p();
        let mut instruction_blocks =
            InstructionSequence::instruction_blocks_for_graph(zone.to_zone_ptr(), self.graph());
        self.instruction_component.arrow_mut_2().m().sequence =
            zone.make_instruction_sequence(Ptr::to(&mut self.isolate()), zone, instruction_blocks.p());
        if !call_descriptor.is_null() && call_descriptor.requires_frame_as_incoming() {
            (*self.instruction_component.arrow_mut_2().sequence.instruction_blocks().index(0)).mark_needs_frame();
            // DCHECK(call_descriptor->callee_saved_fp_registers().is_empty());
        }
    }

    #[inline]
    pub unsafe fn initialize_instruction_component_with_sequence(&self, sequence: Ptr<InstructionSequence>) {
        // DCHECK(!instruction_component.has_value());
        self.instruction_component
            .emplace_with_arg_2::<Ptr<ZoneStats>, Ptr<ZoneStats>>(Ptr::to(&mut self.zone_stats()));
        self.instruction_component.arrow_mut_2().m().sequence = sequence;
    }

    #[inline]
    pub unsafe fn clear_instruction_component(&self) {
        // DCHECK(instruction_component.has_value());
        __optional_destruct_base::<InstructionComponent>::reset_instruction_component(&self.instruction_component.base);
    }

    #[inline]
    pub unsafe fn clear_register_component(&self) {
        // DCHECK(register_component.has_value());
        __optional_destruct_base::<RegisterComponent>::reset_register_component(&self.register_component.base);
    }

    #[inline]
    pub unsafe fn clear_all_components(&self) {
        __optional_destruct_base::<RegisterComponent>::reset_register_component(&self.register_component.base);
        __optional_destruct_base::<InstructionComponent>::reset_instruction_component(&self.instruction_component.base);
        __optional_destruct_base::<CodegenComponent>::reset_codegen_component(&self.codegen_component.base);
        __optional_destruct_base::<GraphComponent>::reset_graph_component(&self.graph_component.base);
        self.builtin_component.base.reset();
    }

    #[inline]
    pub unsafe fn zone_stats(&self) -> Ptr<ZoneStats> { self.zone_stats }

    #[inline]
    pub unsafe fn pipeline_kind(&self) -> TurboshaftPipelineKind { self.pipeline_kind }

    #[inline]
    pub unsafe fn isolate(&self) -> Ptr<Isolate> { self.isolate }

    #[inline]
    pub unsafe fn info(&self) -> Ptr<OptimizedCompilationInfo> { self.info }

    #[inline]
    pub unsafe fn broker(&self) -> Ptr<JSHeapBroker> { self.broker.get() }

    #[inline]
    pub unsafe fn depedencies(&self) -> Ptr<CompilationDependencies> { self.dependencies }

    #[inline]
    pub unsafe fn assembler_options(&self) -> Ptr<AssemblerOptions> { self.assembler_options.p() }

    #[inline]
    pub unsafe fn jump_optimization_info(&self) -> Ptr<JumpOptimizationInfo> {
        if !__optional_storage_base::<CodegenComponent, __optional_destruct_base<CodegenComponent>>::has_value(
            &self.codegen_component.base,
        ) {
            return Ptr::null();
        }
        self.codegen_component.arrow_mut().jump_optimization_info
    }

    #[inline]
    // DCHECK(builtin_component.has_value());
    pub unsafe fn builtin_call_descriptor(&self) -> Ptr<CallDescriptor> { self.builtin_component.call_descriptor }

    #[cfg(feature = "builtins")]
    #[inline]
    // DCHECK(builtin_component.has_value());
    pub unsafe fn bytecode_handler_data(&self) -> Ptr<optional_3<BytecodeHandlerData>> {
        self.builtin_component.arrow_mut_2().bytecode_handler_data.p()
    }

    #[inline]
    // DCHECK_IMPLIES(graph_component.has_value(), graph_component->graph != nullptr);
    pub unsafe fn has_graph(&self) -> bool {
        __optional_storage_base::<GraphComponent, __optional_destruct_base<GraphComponent>>::has_value(
            &self.graph_component.base,
        )
    }

    #[inline]
    pub unsafe fn graph_zone(&self) -> Ptr<ZoneWithName> { self.graph_component.arrow_mut().zone.p() }

    #[inline]
    pub unsafe fn graph(&self) -> Ptr<Graph> { self.graph_component.arrow_2().graph }

    #[inline]
    pub unsafe fn source_positions(&self) -> Ptr<SourcePositionTable> {
        self.graph_component.arrow_2().source_positions
    }

    #[inline]
    pub unsafe fn node_origins(&self) -> Ptr<NodeOriginTable> {
        if !__optional_storage_base::<GraphComponent, __optional_destruct_base<GraphComponent>>::has_value(
            &self.graph_component.base,
        ) {
            return Ptr::null();
        }
        self.graph_component.arrow_2().node_origins
    }

    #[inline]
    pub unsafe fn register_allocation_data(&self) -> Ptr<RegisterAllocationData> {
        self.register_component.arrow().allocation_data
    }

    #[inline]
    pub unsafe fn code_generator(&self) -> Ptr<CodeGenerator> { self.codegen_component.arrow_2().code_generator.get() }

    #[inline]
    pub unsafe fn set_code(&self, code: MaybeHandle<Code>) {
        rt::dcheck!(self.code.base.is_null());
        self.m().code = code;
    }

    #[inline]
    pub unsafe fn code(&self) -> MaybeHandle<Code> { self.code }

    #[inline]
    pub unsafe fn sequence(&self) -> Ptr<InstructionSequence> { self.instruction_component.arrow().sequence }

    #[inline]
    pub unsafe fn frame(&self) -> Ptr<Frame> { self.codegen_component.arrow_2().frame }

    #[inline]
    pub unsafe fn max_unoptimized_frame_height(&self) -> Ptr<usize> {
        self.codegen_component.arrow_mut().max_unoptimized_frame_height.p()
    }

    #[inline]
    pub unsafe fn max_pushed_argument_count(&self) -> Ptr<usize> {
        self.codegen_component.arrow_mut().max_pushed_argument_count.p()
    }

    #[inline]
    pub unsafe fn set_runtime_call_stats(&self, stats: Ptr<RuntimeCallStats>) { self.m().runtime_call_stats = stats; }

    /// The {compilation_zone} outlives the entire compilation pipeline. It is
    /// shared between all phases (including code gen where the graph zone is gone
    /// already).
    #[inline]
    pub unsafe fn compilation_zone(&self) -> Ptr<ZoneWithName> { self.compilation_zone.p() }

    #[inline]
    pub unsafe fn pipeline_statistics(&self) -> Ptr<TurbofanPipelineStatistics> { self.pipeline_statistics }

    #[inline]
    pub unsafe fn set_pipeline_statistics(&self, pipeline_statistics: Ptr<TurbofanPipelineStatistics>) {
        self.m().pipeline_statistics = pipeline_statistics;
    }

    #[inline]
    pub unsafe fn linkage(&self) -> Ptr<Linkage> { self.linkage }

    #[inline]
    pub unsafe fn set_linkage(&self, linkage: Ptr<Linkage>) { self.m().linkage = linkage; }

    /// Module-specific signature: type indices are only valid in the WasmModule*
    /// they belong to.
    #[inline]
    pub unsafe fn wasm_module_sig(&self) -> Ptr<FunctionSig> { self.wasm_module_sig }

    #[inline]
    pub unsafe fn wasm_module(&self) -> Ptr<WasmModule> { self.wasm_module }

    /// The Wasm instance data is only set during Wasm-in-JS inlining in the JS
    /// pipeline. In the Wasm pipeline, it is always null.
    #[inline]
    // DCHECK_EQ(pipeline_kind(), TurboshaftPipelineKind::JS);
    pub unsafe fn wasm_instance(&self) -> Handle_2<WasmTrustedInstanceData> { self.wasm_instance }

    #[inline]
    pub unsafe fn try_set_wasm_instance_for_inlining(
        &self,
        module: Ptr<WasmModule>,
        instance: Handle_2<WasmTrustedInstanceData>,
    ) -> bool {
        // This is used during Wasm-in-JS body inlining in the JavaScript (!)
        // pipeline.
        rt::dcheck!(matches!(self.pipeline_kind(), TurboshaftPipelineKind::JS));
        rt::dcheck!(!instance.base.is_null());
        // We should only ever inline functions from one Wasm instance (and thus
        // one Wasm module) in a single JS compilation job.
        if self.wasm_instance.base.is_null() {
            // First Wasm call being inlined.
            rt::dcheck!(self.wasm_module.is_null());
            self.m().wasm_module = module;
            self.m().wasm_instance = instance;
            return true;
        } else if self.wasm_instance.base.address() == instance.base.address() {
            // Another Wasm call to inline, but from the same instance.
            rt::dcheck!(self.wasm_module == module);
            return true;
        }
        false
    }

    #[inline]
    pub unsafe fn set_is_wasm_function(&self, module: Ptr<WasmModule>, sig: Ptr<FunctionSig>) {
        self.m().wasm_module = module;
        self.m().wasm_module_sig = sig;
        rt::dcheck!(
            matches!(self.pipeline_kind(), TurboshaftPipelineKind::Wasm)
                || matches!(self.pipeline_kind(), TurboshaftPipelineKind::JSToWasm)
        );
    }

    #[inline]
    pub unsafe fn set_is_wasm_wrapper(&self, sig: Ptr<CanonicalSig>) {
        self.m().wasm_canonical_sig = sig;
        rt::dcheck!(
            matches!(self.pipeline_kind(), TurboshaftPipelineKind::Wasm)
                || matches!(self.pipeline_kind(), TurboshaftPipelineKind::JSToWasm)
        );
    }

    #[inline]
    // DCHECK_NOT_NULL(wasm_revec_analyzer);
    pub unsafe fn wasm_revec_analyzer(&self) -> Ptr<WasmRevecAnalyzer> { self.wasm_revec_analyzer }

    #[inline]
    pub unsafe fn set_wasm_revec_analyzer(&self, wasm_revec_analyzer: Ptr<WasmRevecAnalyzer>) {
        rt::dcheck!(self.wasm_revec_analyzer.is_null());
        self.m().wasm_revec_analyzer = wasm_revec_analyzer;
    }

    #[inline]
    pub unsafe fn clear_wasm_revec_analyzer(&self) { self.m().wasm_revec_analyzer = Ptr::null(); }

    /// Percentage (0-100) of this function's SIMD128 operations combined into
    /// SIMD256. 0 means revec was not performed. Recorded to the
    /// V8.WasmRevecConversionPercent histogram after code generation.
    #[inline]
    pub unsafe fn wasm_revec_percent(&self) -> i32 { self.wasm_revec_percent }

    #[inline]
    pub unsafe fn set_wasm_revec_percent(&self, percent: i32) { self.m().wasm_revec_percent = percent; }

    #[inline]
    // DCHECK_NOT_NULL(wasm_shuffle_analyzer);
    pub unsafe fn wasm_shuffle_analyzer(&self) -> Ptr<WasmShuffleAnalyzer> { self.wasm_shuffle_analyzer }

    #[inline]
    pub unsafe fn has_wasm_shuffle_analyzer(&self) -> bool { !self.wasm_shuffle_analyzer.is_null() }

    #[inline]
    pub unsafe fn set_wasm_shuffle_analyzer(&self, wasm_shuffle_analyzer: Ptr<WasmShuffleAnalyzer>) {
        rt::dcheck!(self.wasm_shuffle_analyzer.is_null());
        self.m().wasm_shuffle_analyzer = wasm_shuffle_analyzer;
    }

    #[inline]
    pub unsafe fn clear_wasm_shuffle_analyzer(&self) { self.m().wasm_shuffle_analyzer = Ptr::null(); }

    #[inline]
    pub unsafe fn turbolev_graph_has_inlineable_wasm_calls(&self) -> bool {
        self.turbolev_graph_has_inlineable_wasm_calls
    }

    #[inline]
    pub unsafe fn set_turbolev_graph_has_inlineable_wasm_calls(&self) {
        self.m().turbolev_graph_has_inlineable_wasm_calls = true;
    }

    #[inline]
    pub unsafe fn wasm_in_js_inlined_any_body(&self) -> bool { self.wasm_in_js_inlined_any_body }

    #[inline]
    pub unsafe fn set_wasm_in_js_inlined_any_body(&self) { self.m().wasm_in_js_inlined_any_body = true; }

    #[inline]
    pub unsafe fn is_wasm(&self) -> bool {
        matches!(self.pipeline_kind(), TurboshaftPipelineKind::Wasm)
            || matches!(self.pipeline_kind(), TurboshaftPipelineKind::JSToWasm)
    }

    #[inline]
    pub unsafe fn initialize_frame_data(&self, call_descriptor: Ptr<CallDescriptor>) {
        // DCHECK(codegen_component.has_value());
        // DCHECK_NULL(codegen_component->frame);
        let mut fixed_frame_size: i32 = 0;
        if !call_descriptor.is_null() {
            fixed_frame_size = call_descriptor.calculate_fixed_frame_size(self.info().code_kind());
        }
        self.codegen_component.arrow_mut().m().frame = self
            .codegen_component
            .arrow_mut()
            .zone
            .make_frame(fixed_frame_size.p(), self.codegen_component.arrow_mut().zone.p());
        if self.codegen_component.arrow_mut().osr_helper.to_bool() {
            self.codegen_component.arrow_mut().osr_helper.setup_frame(self.codegen_component.arrow_mut().frame);
        }
    }

    #[inline]
    pub unsafe fn source_position_output(&self, ret: Ptr<string>) {
        *ret.m() = string::new_copy(self.source_position_output.p());
    }

    #[inline]
    pub unsafe fn graph_has_special_rpo(&self) -> bool { self.graph_component.arrow_2().graph_has_special_rpo }

    #[inline]
    pub unsafe fn set_graph_has_special_rpo(&self) {
        self.graph_component.arrow_mut().m().graph_has_special_rpo = true;
    }

    #[inline]
    pub unsafe fn graph_has_lowered_fast_api_calls(&self) -> bool {
        self.graph_component.arrow_2().graph_has_lowered_fast_api_calls
    }

    #[inline]
    pub unsafe fn set_graph_has_lowered_fast_api_calls(&self) {
        self.graph_component.arrow_mut().m().graph_has_lowered_fast_api_calls = true;
    }
}

impl rt::Destroy for PipelineData {
    #[inline(always)]
    unsafe fn destroy(this: *mut PipelineData) { PipelineData::destroy(&*this) }
}

impl PipelineData {
    pub unsafe fn initialize_register_component(&self, mut config: Ptr<RegisterConfiguration>) {
        // DCHECK(!register_component.has_value());
        self.register_component.emplace_with_arg_2::<Ptr<ZoneStats>, Ptr<ZoneStats>>(Ptr::to(&mut self.zone_stats()));
        let zone = self.register_component.arrow_mut_2().zone.p();
        self.register_component.arrow_mut_2().m().allocation_data = zone.make_register_allocation_data(
            config.p(),
            zone,
            Ptr::to(&mut self.frame()),
            Ptr::to(&mut self.sequence()),
            Ptr::to(&mut self.info().tick_counter()),
            Ptr::to(&mut self.debug_name.get()),
        );
    }

    pub unsafe fn allocator(&self) -> Ptr<AccountingAllocator> {
        if !self.isolate.is_null() {
            return self.isolate.allocator();
        }
        let e = get_wasm_engine();
        if !e.is_null() {
            return e.allocator();
        }
        Ptr::null()
    }
}

pub unsafe fn print_turboshaft_graph(data: Ptr<PipelineData>, code_tracer: Ptr<CodeTracer>, phase_name: Ptr<i8>) {
    if data.info().trace_turbo_json() {
        rt::object!(scope = UnparkedScopeIfNeeded::construct(data.broker(), true));
        let graph = data.graph();
        rt::object!(json_of = TurboJsonFile::construct(data.info(), ios_base::APP));
        rt::object!(temp_zone = Zone::construct(data.allocator(), c"PrintTurboshaftGraph".p()));
        print_turboshaft_graph_for_turbolizer(json_of.cast(), graph, phase_name, data.node_origins(), temp_zone);
    }
    if data.info().trace_turbo_graph() {
        rt::dcheck!(!code_tracer.is_null());
        rt::object!(scope = UnparkedScopeIfNeeded::construct(data.broker(), true));
        rt::object!(tracing_scope = StreamScope::construct(code_tracer));
        print_graph(
            print_str(print_str(print_str(tracing_scope.stream(), c"\n----- ".p()), phase_name), c" -----\n".p()),
            data.graph(),
        );
    }
}

pub unsafe fn print_turboshaft_graph_for_turbolizer(
    stream: Ptr<ofstream>,
    graph: Ptr<Graph>,
    phase_name: Ptr<i8>,
    node_origins: Ptr<NodeOriginTable>,
    temp_zone: Ptr<Zone>,
) {
    print_str(
        print_turboshaft_graph_as_json(
            print_str(
                print_str(print_str(stream.cast(), c"{\"name\":\"".p()), phase_name),
                c"\",\"type\":\"turboshaft_graph\",\"data\":".p(),
            ),
            Ptr::to(&mut as_json(graph, node_origins, temp_zone)),
        ),
        c"},\n".p(),
    );
    print_turboshaft_custom_data_per_operation(
        stream,
        c"Properties".p(),
        graph,
        Ptr::to(
            &mut rt::scoped::<function_8<*mut ostream, *const Graph, *mut OpIndex>>(rt::function!(
                |stream: Ptr<ostream>, graph: Ptr<Graph>, index: *mut OpIndex| -> bool {
                    let index = *index;
                    let op = graph.get(index);
                    op.print_options(stream);
                    true
                }
            ))
            .0,
        ),
    );
    print_turboshaft_custom_data_per_operation(
        stream,
        c"Types".p(),
        graph,
        Ptr::to(
            &mut rt::scoped::<function_8<*mut ostream, *const Graph, *mut OpIndex>>(rt::function!(
                |stream: Ptr<ostream>, graph: Ptr<Graph>, index: *mut OpIndex| -> bool {
                    let index = *index;
                    let type_ = *graph.operation_types().index(index);
                    if !type_.is_invalid() && !type_.is_none() {
                        type_.print_to(stream);
                        return true;
                    }
                    false
                }
            ))
            .0,
        ),
    );
    print_turboshaft_custom_data_per_operation(
        stream,
        c"Representations".p(),
        graph,
        Ptr::to(
            &mut rt::scoped::<function_8<*mut ostream, *const Graph, *mut OpIndex>>(rt::function!(
                |stream: Ptr<ostream>, graph: Ptr<Graph>, index: *mut OpIndex| -> bool {
                    let index = *index;
                    let op = graph.get(index);
                    print_register_representation(stream, Ptr::to(&mut print_collection(op.outputs_rep())));
                    true
                }
            ))
            .0,
        ),
    );
    print_turboshaft_custom_data_per_operation(
        stream,
        c"Use Count (saturated)".p(),
        graph,
        Ptr::to(
            &mut rt::scoped::<function_8<*mut ostream, *const Graph, *mut OpIndex>>(rt::function!(
                |stream: Ptr<ostream>, graph: Ptr<Graph>, index: *mut OpIndex| -> bool {
                    let index = *index;
                    stream.shl_i32(graph.get(index).saturated_use_count.get_maybe_saturated() as i32);
                    true
                }
            ))
            .0,
        ),
    );
}

impl PipelineData {
    pub unsafe fn get_code_tracer(&self) -> Ptr<CodeTracer> {
        if self.info.is_wasm() || self.info.is_wasm_builtin() {
            return get_wasm_engine().get_code_tracer();
        }
        rt::dcheck!(!self.isolate.is_null());
        self.isolate.get_code_tracer()
    }
}
