// Copyright 2023 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/turboshaft/phase.cc, src/compiler/turboshaft/phase.h

use crate::experimental::fuzztests::modules_fuzztest;
use crate::experimental::fuzztests::modules_fuzztest::Destroy;
use crate::lib::fstream::basic_ofstream;
use crate::lib::functional::function_13;
use crate::lib::ios::ios_base;
use crate::lib::memory::{UniquePtrCodeGenerator, UniquePtrI8Array, shared_ptr};
use crate::lib::optional::{
    OptionalDestructBaseTrue, OptionalMoveBaseCodegenComponent, OptionalMoveBaseGraphComponent,
    OptionalMoveBaseInstructionComponent, OptionalMoveBaseRegisterComponent, OptionalStorageBaseCodegenComponent,
    OptionalStorageBaseGraphComponent, __optional_destruct_base, optional, optional_2,
};
use crate::lib::ostream::{basic_ostream, print_str};
use crate::lib::string::basic_string;
use crate::src::base::address_region::New;
use crate::src::base::template_meta_programming::string_literal::{
    STRING_LITERAL_11_VALUE, STRING_LITERAL_13_VALUE, STRING_LITERAL_17_VALUE, STRING_LITERAL_25_VALUE, StringLiteral,
};
use crate::src::base::vector::ConstVector;
use crate::src::codegen::assembler::{AssemblerOptions, JumpOptimizationInfo};
use crate::src::codegen::optimized_compilation_info::OptimizedCompilationInfo;
use crate::src::codegen::register_configuration::RegisterConfiguration;
use crate::src::codegen::signature::Signature;
use crate::src::compiler::backend::code_generator::CodeGenerator;
use crate::src::compiler::backend::instruction::{InstructionBlock, InstructionSequence};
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
use crate::src::compiler::turboshaft::operations::{COMPILATION_ZONE_NAME, Operation};
use crate::src::compiler::turboshaft::representations::RegisterRepresentation;
use crate::src::compiler::turboshaft::sidetable::GrowingOpIndexSidetable;
use crate::src::compiler::turboshaft::types::Type;
use crate::src::compiler::turboshaft::wasm_revec_reducer::WasmRevecAnalyzer;
use crate::src::compiler::turboshaft::wasm_shuffle_reducer::WasmShuffleAnalyzer;
use crate::src::compiler::turboshaft::zone_with_name::ZoneWithName;
use crate::src::compiler::zone_stats::ZoneStats;
use crate::src::copies::lib::memory::make_unique_code_generator;
use crate::src::diagnostics::code_tracer::{CodeTracer, StreamScope};
use crate::src::execution::isolate::Isolate;
use crate::src::flags::flags::V8_FLAGS;
use crate::src::handles::handles::Handle;
use crate::src::handles::maybe_handles::MaybeHandle;
use crate::src::interpreter::interpreter::BytecodeHandlerData;
use crate::src::logging::runtime_call_stats::RuntimeCallStats;
use crate::src::objects::code::Code;
use crate::src::utils::ostreams::{print_collection, print_register_representation};
use crate::src::wasm::value_type::{CanonicalSig, ValueType};
use crate::src::wasm::wasm_engine::{WasmEngine, get_wasm_engine};
use crate::src::wasm::wasm_module::WasmModule;
use crate::src::wasm::wasm_objects::WasmTrustedInstanceData;
use crate::src::zone::accounting_allocator::AccountingAllocator;
use crate::src::zone::zone::Zone;
use crate::src::zone::zone_containers::ZoneVector;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ComponentWithZone {
    pub zone: ZoneWithName,
}

impl ComponentWithZone {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { ZoneWithName::destroy(&raw mut (*this).zone); }

    #[inline]
    pub unsafe fn from_graph_zone(zone_stats: *mut ZoneStats) -> Self {
        Self { zone: ZoneWithName::new(zone_stats, StringLiteral::<11>::c_str(STRING_LITERAL_11_VALUE.p()), false) }
    }

    #[inline]
    pub unsafe fn from_codegen_zone(zone_stats: *mut ZoneStats) -> Self {
        Self { zone: ZoneWithName::new(zone_stats, StringLiteral::<13>::c_str(STRING_LITERAL_13_VALUE.p()), false) }
    }

    #[inline]
    pub unsafe fn from_instruction_zone(zone_stats: *mut ZoneStats) -> Self {
        Self { zone: ZoneWithName::new(zone_stats, StringLiteral::<17>::c_str(STRING_LITERAL_17_VALUE.p()), false) }
    }

    #[inline]
    pub unsafe fn from_register_allocation_zone(zone_stats: *mut ZoneStats) -> Self {
        Self { zone: ZoneWithName::new(zone_stats, StringLiteral::<25>::c_str(STRING_LITERAL_25_VALUE.p()), false) }
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self, existing_zone: *mut ZoneWithName) {
        ZoneWithName::construct_move(&raw mut (*this).zone, existing_zone);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BuiltinComponent {
    pub call_descriptor: *const CallDescriptor,
    pub bytecode_handler_data: optional<BytecodeHandlerData>,
}

impl BuiltinComponent {
    #[inline]
    pub unsafe fn new(
        call_descriptor: *const CallDescriptor,
        bytecode_handler_data: optional<BytecodeHandlerData>,
    ) -> Self {
        Self { call_descriptor, bytecode_handler_data }
    }
}

impl New<*const CallDescriptor, optional<BytecodeHandlerData>> for BuiltinComponent {
    #[inline(always)]
    unsafe fn new(
        call_descriptor: *const CallDescriptor,
        bytecode_handler_data: optional<BytecodeHandlerData>,
    ) -> Self {
        BuiltinComponent::new(call_descriptor, bytecode_handler_data)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GraphComponent {
    pub base: ComponentWithZone,
    pub graph: *mut Graph,
    pub source_positions: *mut SourcePositionTable,
    pub node_origins: *mut NodeOriginTable,
    pub graph_has_special_rpo: bool,
    pub graph_has_lowered_fast_api_calls: bool,
}

impl GraphComponent {
    #[inline]
    pub unsafe fn new(p1: *mut ZoneStats) -> Self {
        Self {
            base: ComponentWithZone::from_graph_zone(p1),
            graph: std::ptr::null_mut::<Graph>(),
            source_positions: std::ptr::null_mut::<SourcePositionTable>(),
            node_origins: std::ptr::null_mut::<NodeOriginTable>(),
            graph_has_special_rpo: false,
            graph_has_lowered_fast_api_calls: false,
        }
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self, p1: *mut ZoneWithName) {
        ComponentWithZone::construct(this as *mut ComponentWithZone, p1);
        (*this).graph = std::ptr::null_mut::<Graph>();
        (*this).source_positions = std::ptr::null_mut::<SourcePositionTable>();
        (*this).node_origins = std::ptr::null_mut::<NodeOriginTable>();
        (*this).graph_has_special_rpo = false;
        (*this).graph_has_lowered_fast_api_calls = false;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { ComponentWithZone::destroy(this as *mut ComponentWithZone); }
}

impl modules_fuzztest::New<*mut ZoneStats, false, (), (), (), false> for GraphComponent {
    #[inline(always)]
    unsafe fn new(p1: *mut ZoneStats) -> Self { GraphComponent::new(p1) }
}

impl Destroy<(), (), (), 0, 0, 0> for GraphComponent {
    #[inline(always)]
    unsafe fn destroy(this: *mut Self) { GraphComponent::destroy(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodegenComponent {
    pub base: ComponentWithZone,
    pub frame: *mut Frame,
    pub code_generator: UniquePtrCodeGenerator,
    pub dependencies: *mut CompilationDependency,
    /// TODO(nicohartmann): Make {osr_helper} an optional once TurboFan's
    /// PipelineData is gone.
    pub osr_helper: shared_ptr<OsrHelper>,
    pub jump_optimization_info: *mut JumpOptimizationInfo,
    pub max_unoptimized_frame_height: usize,
    pub max_pushed_argument_count: usize,
}

impl CodegenComponent {
    #[inline]
    pub unsafe fn new(p1: *mut ZoneStats) -> Self {
        Self {
            base: ComponentWithZone::from_codegen_zone(p1),
            frame: std::ptr::null_mut::<Frame>(),
            code_generator: UniquePtrCodeGenerator::new(),
            dependencies: std::ptr::null_mut::<CompilationDependency>(),
            osr_helper: <shared_ptr<OsrHelper>>::new(),
            jump_optimization_info: std::ptr::null_mut::<JumpOptimizationInfo>(),
            max_unoptimized_frame_height: 0,
            max_pushed_argument_count: 0,
        }
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        <shared_ptr<OsrHelper>>::destroy(&raw mut (*this).osr_helper);
        UniquePtrCodeGenerator::destroy::<(), (), ()>(&raw mut (*this).code_generator);
        ComponentWithZone::destroy(this as *mut ComponentWithZone);
    }
}

impl modules_fuzztest::New<*mut ZoneStats, false, (), (), (), false> for CodegenComponent {
    #[inline(always)]
    unsafe fn new(p1: *mut ZoneStats) -> Self { CodegenComponent::new(p1) }
}

impl Destroy<(), (), (), 0, 0, 0> for CodegenComponent {
    #[inline(always)]
    unsafe fn destroy(this: *mut Self) { CodegenComponent::destroy(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InstructionComponent {
    pub base: ComponentWithZone,
    pub sequence: *mut InstructionSequence,
}

impl InstructionComponent {
    #[inline]
    pub unsafe fn new(p1: *mut ZoneStats) -> Self {
        Self {
            base: ComponentWithZone::from_instruction_zone(p1),
            sequence: std::ptr::null_mut::<InstructionSequence>(),
        }
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { ComponentWithZone::destroy(this as *mut ComponentWithZone); }
}

impl modules_fuzztest::New<*mut ZoneStats, false, (), (), (), false> for InstructionComponent {
    #[inline(always)]
    unsafe fn new(p1: *mut ZoneStats) -> Self { InstructionComponent::new(p1) }
}

impl Destroy<(), (), (), 0, 0, 0> for InstructionComponent {
    #[inline(always)]
    unsafe fn destroy(this: *mut Self) { InstructionComponent::destroy(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegisterComponent {
    pub base: ComponentWithZone,
    pub allocation_data: *mut RegisterAllocationData,
}

impl RegisterComponent {
    #[inline]
    pub unsafe fn new(p1: *mut ZoneStats) -> Self {
        Self {
            base: ComponentWithZone::from_register_allocation_zone(p1),
            allocation_data: std::ptr::null_mut::<RegisterAllocationData>(),
        }
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { ComponentWithZone::destroy(this as *mut ComponentWithZone); }
}

impl modules_fuzztest::New<*mut ZoneStats, false, (), (), (), false> for RegisterComponent {
    #[inline(always)]
    unsafe fn new(p1: *mut ZoneStats) -> Self { RegisterComponent::new(p1) }
}

impl Destroy<(), (), (), 0, 0, 0> for RegisterComponent {
    #[inline(always)]
    unsafe fn destroy(this: *mut Self) { RegisterComponent::destroy(this) }
}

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
    pub zone_stats: *mut ZoneStats,
    /// The {compilation_zone} outlives the entire compilation pipeline. It is
    /// shared between all phases (including code gen where the graph zone is gone
    /// already).
    pub compilation_zone: ZoneWithName,
    pub pipeline_kind: TurboshaftPipelineKind,
    pub isolate: *mut Isolate,
    pub info: *mut OptimizedCompilationInfo,
    pub debug_name: UniquePtrI8Array,
    /// TODO(nicohartmann): Use unique_ptr once TurboFan's pipeline data is gone.
    pub broker: shared_ptr<JSHeapBroker>,
    pub pipeline_statistics: *mut TurbofanPipelineStatistics,
    pub dependencies: *mut CompilationDependencies,
    pub start_source_position: i32,
    pub assembler_options: AssemblerOptions,
    pub code: MaybeHandle<Code>,
    pub source_position_output: basic_string<i8>,
    pub runtime_call_stats: *mut RuntimeCallStats,
    pub linkage: *const Linkage,
    /// Components
    pub builtin_component: optional<BuiltinComponent>,
    pub graph_component: optional_2<GraphComponent, OptionalMoveBaseGraphComponent>,
    pub codegen_component: optional_2<CodegenComponent, OptionalMoveBaseCodegenComponent>,
    pub instruction_component: optional_2<InstructionComponent, OptionalMoveBaseInstructionComponent>,
    pub register_component: optional_2<RegisterComponent, OptionalMoveBaseRegisterComponent>,
    /// TODO(14108): Consider splitting wasm members into its own WasmPipelineData
    /// if we need many of them.
    pub wasm_module_sig: *const Signature<ValueType>,
    pub wasm_canonical_sig: *const CanonicalSig,
    pub wasm_module: *const WasmModule,
    /// The Wasm instance data of the inlined Wasm module. Set only during
    /// Wasm-in-JS inlining in the JS pipeline.
    pub wasm_instance: Handle<WasmTrustedInstanceData>,
    pub wasm_shuffle_analyzer: *mut WasmShuffleAnalyzer,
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
    pub wasm_revec_analyzer: *mut WasmRevecAnalyzer,
    pub wasm_revec_percent: i32,
}

impl PipelineData {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        optional_2::<RegisterComponent, OptionalMoveBaseRegisterComponent>::destroy(
            &raw mut (*this).register_component,
        );
        optional_2::<InstructionComponent, OptionalMoveBaseInstructionComponent>::destroy(
            &raw mut (*this).instruction_component,
        );
        optional_2::<CodegenComponent, OptionalMoveBaseCodegenComponent>::destroy(&raw mut (*this).codegen_component);
        optional_2::<GraphComponent, OptionalMoveBaseGraphComponent>::destroy(&raw mut (*this).graph_component);
        <basic_string<i8>>::destroy(&raw mut (*this).source_position_output);
        <shared_ptr<JSHeapBroker>>::destroy(&raw mut (*this).broker);
        UniquePtrI8Array::destroy(&raw mut (*this).debug_name);
        ZoneWithName::destroy(&raw mut (*this).compilation_zone);
    }
}

impl Destroy<(), (), (), 0, 0, 0> for PipelineData {
    #[inline(always)]
    unsafe fn destroy(this: *mut Self) { PipelineData::destroy(this) }
}

impl PipelineData {
    #[inline]
    pub unsafe fn construct(
        this: *mut Self,
        zone_stats: *mut ZoneStats,
        pipeline_kind: TurboshaftPipelineKind,
        isolate: *mut Isolate,
        info: *mut OptimizedCompilationInfo,
        assembler_options: *const AssemblerOptions,
        start_source_position: i32,
    ) {
        (*this).zone_stats = zone_stats;
        (*this).compilation_zone = ZoneWithName::new(zone_stats, COMPILATION_ZONE_NAME.p() as *const i8, false);
        (*this).pipeline_kind = pipeline_kind;
        (*this).isolate = isolate;
        (*this).info = info;
        (*this).debug_name = if !(*this).info.is_null() {
            OptimizedCompilationInfo::get_debug_name((*this).info)
        } else {
            UniquePtrI8Array::new()
        };
        (*this).broker = <shared_ptr<JSHeapBroker>>::new();
        (*this).pipeline_statistics = std::ptr::null_mut::<TurbofanPipelineStatistics>();
        (*this).dependencies = std::ptr::null_mut::<CompilationDependencies>();
        (*this).start_source_position = start_source_position;
        (*this).assembler_options = *assembler_options;
        (*this).code = MaybeHandle::<Code>::new();
        <basic_string<i8>>::construct(&raw mut (*this).source_position_output);
        (*this).runtime_call_stats = std::ptr::null_mut::<RuntimeCallStats>();
        (*this).linkage = std::ptr::null::<Linkage>();
        (*this).builtin_component = optional::<BuiltinComponent>::new();
        (*this).graph_component = optional_2::<GraphComponent, OptionalMoveBaseGraphComponent>::new();
        (*this).codegen_component = optional_2::<CodegenComponent, OptionalMoveBaseCodegenComponent>::new();
        (*this).instruction_component = optional_2::<InstructionComponent, OptionalMoveBaseInstructionComponent>::new();
        (*this).register_component = optional_2::<RegisterComponent, OptionalMoveBaseRegisterComponent>::new();
        (*this).wasm_module_sig = std::ptr::null::<Signature<ValueType>>();
        (*this).wasm_canonical_sig = std::ptr::null::<CanonicalSig>();
        (*this).wasm_module = std::ptr::null::<WasmModule>();
        (*this).wasm_instance = Handle::<WasmTrustedInstanceData>::new();
        (*this).wasm_shuffle_analyzer = std::ptr::null_mut::<WasmShuffleAnalyzer>();
        (*this).turbolev_graph_has_inlineable_wasm_calls = false;
        (*this).wasm_in_js_inlined_any_body = false;
        (*this).wasm_revec_analyzer = std::ptr::null_mut::<WasmRevecAnalyzer>();
        (*this).wasm_revec_percent = 0;
        if !info.is_null() {}
    }

    #[inline]
    pub unsafe fn initialize_broker_and_dependencies(
        this: *mut Self,
        mut broker: shared_ptr<JSHeapBroker>,
        dependencies: *mut CompilationDependencies,
    ) {
        let _broker = rt::guard(&raw mut broker);
        <shared_ptr<JSHeapBroker>>::assign_move(&raw mut (*this).broker, &raw mut broker);
        (*this).dependencies = dependencies;
    }

    #[inline]
    pub unsafe fn initialize_builtin_component(
        this: *mut Self,
        mut call_descriptor: *const CallDescriptor,
        mut bytecode_handler_data: optional<BytecodeHandlerData>,
    ) {
        optional::<BuiltinComponent>::emplace_2::<
            *const CallDescriptor,
            optional<BytecodeHandlerData>,
            *mut *const CallDescriptor,
        >(&raw mut (*this).builtin_component, &raw mut call_descriptor, &raw mut bytecode_handler_data);
    }

    #[inline]
    pub unsafe fn initialize_graph_component(
        this: *mut Self,
        source_positions: *mut SourcePositionTable,
        mut origin: GraphOrigin,
    ) {
        optional_2::<GraphComponent, OptionalMoveBaseGraphComponent>::emplace_zone_stats_ptr_ref(
            &raw mut (*this).graph_component,
            &raw mut (*this).zone_stats,
        );
        let zone = &raw mut (*(optional_2::<GraphComponent, OptionalMoveBaseGraphComponent>::arrow_mut(
            &raw mut (*this).graph_component,
        ) as *mut ComponentWithZone))
            .zone;
        (*optional_2::<GraphComponent, OptionalMoveBaseGraphComponent>::arrow_mut(&raw mut (*this).graph_component))
            .graph = ZoneWithName::make_graph(zone, zone, &raw mut origin);
        (*optional_2::<GraphComponent, OptionalMoveBaseGraphComponent>::arrow_mut(&raw mut (*this).graph_component))
            .source_positions = source_positions;
        if !(*this).info.is_null() && OptimizedCompilationInfo::trace_turbo_json((*this).info) {
            (*optional_2::<GraphComponent, OptionalMoveBaseGraphComponent>::arrow_mut(
                &raw mut (*this).graph_component,
            ))
            .node_origins = ZoneWithName::make_node_origin_table(zone, zone);
        }
    }

    #[inline]
    pub unsafe fn initialize_graph_component_with_graph_zone(
        this: *mut Self,
        graph_zone: *mut ZoneWithName,
        source_positions: *mut SourcePositionTable,
        node_origins: *mut NodeOriginTable,
        mut origin: GraphOrigin,
    ) {
        optional_2::<GraphComponent, OptionalMoveBaseGraphComponent>::emplace_zone_with_name(
            &raw mut (*this).graph_component,
            graph_zone,
        );
        let zone = &raw mut (*(optional_2::<GraphComponent, OptionalMoveBaseGraphComponent>::arrow_mut(
            &raw mut (*this).graph_component,
        ) as *mut ComponentWithZone))
            .zone;
        (*optional_2::<GraphComponent, OptionalMoveBaseGraphComponent>::arrow_mut(&raw mut (*this).graph_component))
            .graph = ZoneWithName::make_graph(zone, zone, &raw mut origin);
        (*optional_2::<GraphComponent, OptionalMoveBaseGraphComponent>::arrow_mut(&raw mut (*this).graph_component))
            .source_positions = source_positions;
        (*optional_2::<GraphComponent, OptionalMoveBaseGraphComponent>::arrow_mut(&raw mut (*this).graph_component))
            .node_origins = node_origins;
        if (*optional_2::<GraphComponent, OptionalMoveBaseGraphComponent>::arrow_mut(&raw mut (*this).graph_component))
            .node_origins
            .is_null()
            && !(*this).info.is_null()
            && OptimizedCompilationInfo::trace_turbo_json((*this).info)
        {
            (*optional_2::<GraphComponent, OptionalMoveBaseGraphComponent>::arrow_mut(
                &raw mut (*this).graph_component,
            ))
            .node_origins = ZoneWithName::make_node_origin_table(zone, zone);
        }
    }

    #[inline]
    pub unsafe fn clear_graph_component(this: *mut Self) {
        __optional_destruct_base::<GraphComponent>::reset(
            &raw mut (*this).graph_component.base.base.base.base.base.base,
        );
    }

    #[inline]
    pub unsafe fn initialize_codegen_component(
        this: *mut Self,
        mut osr_helper: shared_ptr<OsrHelper>,
        jump_optimization_info: *mut JumpOptimizationInfo,
    ) {
        let _osr_helper = rt::guard(&raw mut osr_helper);
        optional_2::<CodegenComponent, OptionalMoveBaseCodegenComponent>::emplace_zone_stats_ptr_ref(
            &raw mut (*this).codegen_component,
            &raw mut (*this).zone_stats,
        );
        <shared_ptr<OsrHelper>>::assign_move(
            &raw mut (*optional_2::<CodegenComponent, OptionalMoveBaseCodegenComponent>::arrow_mut(
                &raw mut (*this).codegen_component,
            ))
            .osr_helper,
            &raw mut osr_helper,
        );
        (*optional_2::<CodegenComponent, OptionalMoveBaseCodegenComponent>::arrow_mut(
            &raw mut (*this).codegen_component,
        ))
        .jump_optimization_info = jump_optimization_info;
    }

    #[inline]
    pub unsafe fn clear_codegen_component(this: *mut Self) {
        __optional_destruct_base::<CodegenComponent>::reset(
            &raw mut (*this).codegen_component.base.base.base.base.base.base,
        );
    }

    #[inline]
    pub unsafe fn initialize_code_generator(this: *mut Self, linkage: *mut Linkage) {
        let cg = optional_2::<CodegenComponent, OptionalMoveBaseCodegenComponent>::deref_mut_2(
            &raw mut (*this).codegen_component,
        );
        let mut osr_helper = optional::<OsrHelper>::new();
        if (*cg).osr_helper.to_bool() {
            optional::<OsrHelper>::assign_v_3(&raw mut osr_helper, *(*cg).osr_helper.deref());
        }
        let a = Self::sequence(this);
        let a_2 = OptimizedCompilationInfo::builtin((*this).info);
        let a_3 = if (*V8_FLAGS.p()).trace_turbo_stack_accesses.to_bool() {
            (*this).debug_name.get()
        } else {
            std::ptr::null_mut::<i8>()
        };
        UniquePtrCodeGenerator::assign_move::<(), ()>(
            &raw mut (*cg).code_generator,
            &mut rt::scoped(make_unique_code_generator(
                ZoneWithName::to_zone_ptr(&raw mut (*cg).base.zone),
                (*cg).frame,
                linkage,
                a,
                (*this).info,
                (*this).isolate,
                osr_helper,
                (*this).start_source_position,
                (*cg).jump_optimization_info,
                &raw const (*this).assembler_options,
                a_2,
                (*cg).max_unoptimized_frame_height,
                (*cg).max_pushed_argument_count,
                a_3,
            ))
            .0,
        );
    }

    #[inline]
    pub unsafe fn initialize_instruction_component(this: *mut Self, call_descriptor: *const CallDescriptor) {
        optional_2::<InstructionComponent, OptionalMoveBaseInstructionComponent>::emplace::<ZoneStats>(
            &raw mut (*this).instruction_component,
            &mut Self::zone_stats(this),
        );
        let zone = &raw mut (*(optional_2::<InstructionComponent, OptionalMoveBaseInstructionComponent>::arrow_mut_2(
            &raw mut (*this).instruction_component,
        ) as *mut ComponentWithZone))
            .zone;
        let mut instruction_blocks =
            InstructionSequence::instruction_blocks_for_graph(ZoneWithName::to_zone_ptr(zone), Self::graph(this));
        (*optional_2::<InstructionComponent, OptionalMoveBaseInstructionComponent>::arrow_mut_2(
            &raw mut (*this).instruction_component,
        ))
        .sequence =
            ZoneWithName::make_instruction_sequence(zone, &mut Self::isolate(this), zone, &raw mut instruction_blocks);
        if !call_descriptor.is_null() && CallDescriptor::requires_frame_as_incoming(call_descriptor) {
            InstructionBlock::mark_needs_frame(*ZoneVector::<*mut InstructionBlock>::index_const(
                InstructionSequence::instruction_blocks(
                    (*optional_2::<InstructionComponent, OptionalMoveBaseInstructionComponent>::arrow_mut_2(
                        &raw mut (*this).instruction_component,
                    ))
                    .sequence,
                ),
                0,
            ));
        }
    }

    #[inline]
    pub unsafe fn initialize_instruction_component_with_sequence(this: *mut Self, sequence: *mut InstructionSequence) {
        optional_2::<InstructionComponent, OptionalMoveBaseInstructionComponent>::emplace::<ZoneStats>(
            &raw mut (*this).instruction_component,
            &mut Self::zone_stats(this),
        );
        (*optional_2::<InstructionComponent, OptionalMoveBaseInstructionComponent>::arrow_mut_2(
            &raw mut (*this).instruction_component,
        ))
        .sequence = sequence;
    }

    #[inline]
    pub unsafe fn clear_instruction_component(this: *mut Self) {
        __optional_destruct_base::<InstructionComponent>::reset(
            &raw mut (*this).instruction_component.base.base.base.base.base.base,
        );
    }

    #[inline]
    pub unsafe fn clear_register_component(this: *mut Self) {
        __optional_destruct_base::<RegisterComponent>::reset(
            &raw mut (*this).register_component.base.base.base.base.base.base,
        );
    }

    #[inline]
    pub unsafe fn clear_all_components(this: *mut Self) {
        __optional_destruct_base::<RegisterComponent>::reset(
            &raw mut (*this).register_component.base.base.base.base.base.base,
        );
        __optional_destruct_base::<InstructionComponent>::reset(
            &raw mut (*this).instruction_component.base.base.base.base.base.base,
        );
        __optional_destruct_base::<CodegenComponent>::reset(
            &raw mut (*this).codegen_component.base.base.base.base.base.base,
        );
        __optional_destruct_base::<GraphComponent>::reset(
            &raw mut (*this).graph_component.base.base.base.base.base.base,
        );
        OptionalDestructBaseTrue::<BuiltinComponent>::reset(
            &raw mut (*this).builtin_component.base.base.base.base.base.base,
        );
    }

    #[inline]
    pub unsafe fn zone_stats(this: *const Self) -> *mut ZoneStats { (*this).zone_stats }

    #[inline]
    pub unsafe fn pipeline_kind(this: *const Self) -> TurboshaftPipelineKind { (*this).pipeline_kind }

    #[inline]
    pub unsafe fn isolate(this: *const Self) -> *mut Isolate { (*this).isolate }

    #[inline]
    pub unsafe fn info(this: *const Self) -> *mut OptimizedCompilationInfo { (*this).info }

    #[inline]
    pub unsafe fn broker(this: *const Self) -> *mut JSHeapBroker { (*this).broker.get() }

    #[inline]
    pub unsafe fn depedencies(this: *const Self) -> *mut CompilationDependencies { (*this).dependencies }

    #[inline]
    pub unsafe fn assembler_options(this: *const Self) -> *const AssemblerOptions {
        &raw const (*this).assembler_options
    }

    #[inline]
    pub unsafe fn jump_optimization_info(this: *mut Self) -> *mut JumpOptimizationInfo {
        if !OptionalStorageBaseCodegenComponent::has_value_2(
            &raw const (*this).codegen_component.base.base.base.base.base,
        ) {
            return std::ptr::null_mut::<JumpOptimizationInfo>();
        }
        (*optional_2::<CodegenComponent, OptionalMoveBaseCodegenComponent>::arrow_mut(
            &raw mut (*this).codegen_component,
        ))
        .jump_optimization_info
    }

    #[inline]
    pub unsafe fn builtin_call_descriptor(this: *const Self) -> *const CallDescriptor {
        (*optional::<BuiltinComponent>::arrow(&raw const (*this).builtin_component)).call_descriptor
    }

    #[cfg(feature = "builtins")]
    #[inline]
    pub unsafe fn bytecode_handler_data(this: *mut Self) -> *mut optional<BytecodeHandlerData> {
        &raw mut (*optional::<BuiltinComponent>::arrow_mut(&raw mut (*this).builtin_component)).bytecode_handler_data
    }

    #[inline]
    pub unsafe fn has_graph(this: *const Self) -> bool {
        OptionalStorageBaseGraphComponent::has_value_2(&raw const (*this).graph_component.base.base.base.base.base)
    }

    #[inline]
    pub unsafe fn graph_zone(this: *mut Self) -> *mut ZoneWithName {
        &raw mut (*(optional_2::<GraphComponent, OptionalMoveBaseGraphComponent>::arrow_mut(
            &raw mut (*this).graph_component,
        ) as *mut ComponentWithZone))
            .zone
    }

    #[inline]
    pub unsafe fn graph(this: *const Self) -> *mut Graph {
        (*optional_2::<GraphComponent, OptionalMoveBaseGraphComponent>::arrow_2(&raw const (*this).graph_component))
            .graph
    }

    #[inline]
    pub unsafe fn source_positions(this: *const Self) -> *mut SourcePositionTable {
        (*optional_2::<GraphComponent, OptionalMoveBaseGraphComponent>::arrow_2(&raw const (*this).graph_component))
            .source_positions
    }

    #[inline]
    pub unsafe fn node_origins(this: *const Self) -> *mut NodeOriginTable {
        if !OptionalStorageBaseGraphComponent::has_value_2(&raw const (*this).graph_component.base.base.base.base.base)
        {
            return std::ptr::null_mut::<NodeOriginTable>();
        }
        (*optional_2::<GraphComponent, OptionalMoveBaseGraphComponent>::arrow_2(&raw const (*this).graph_component))
            .node_origins
    }

    #[inline]
    pub unsafe fn register_allocation_data(this: *const Self) -> *mut RegisterAllocationData {
        (*optional_2::<RegisterComponent, OptionalMoveBaseRegisterComponent>::arrow(
            &raw const (*this).register_component,
        ))
        .allocation_data
    }

    #[inline]
    pub unsafe fn code_generator(this: *const Self) -> *mut CodeGenerator {
        (*optional_2::<CodegenComponent, OptionalMoveBaseCodegenComponent>::arrow_2(
            &raw const (*this).codegen_component,
        ))
        .code_generator
        .get()
    }

    #[inline]
    pub unsafe fn set_code(this: *mut Self, code: MaybeHandle<Code>) { (*this).code = code; }

    #[inline]
    pub unsafe fn code(this: *const Self) -> MaybeHandle<Code> { (*this).code }

    #[inline]
    pub unsafe fn sequence(this: *const Self) -> *mut InstructionSequence {
        (*optional_2::<InstructionComponent, OptionalMoveBaseInstructionComponent>::arrow(
            &raw const (*this).instruction_component,
        ))
        .sequence
    }

    #[inline]
    pub unsafe fn frame(this: *const Self) -> *mut Frame {
        (*optional_2::<CodegenComponent, OptionalMoveBaseCodegenComponent>::arrow_2(
            &raw const (*this).codegen_component,
        ))
        .frame
    }

    #[inline]
    pub unsafe fn max_unoptimized_frame_height(this: *mut Self) -> *mut usize {
        &raw mut (*optional_2::<CodegenComponent, OptionalMoveBaseCodegenComponent>::arrow_mut(
            &raw mut (*this).codegen_component,
        ))
        .max_unoptimized_frame_height
    }

    #[inline]
    pub unsafe fn max_pushed_argument_count(this: *mut Self) -> *mut usize {
        &raw mut (*optional_2::<CodegenComponent, OptionalMoveBaseCodegenComponent>::arrow_mut(
            &raw mut (*this).codegen_component,
        ))
        .max_pushed_argument_count
    }

    #[inline]
    pub unsafe fn set_runtime_call_stats(this: *mut Self, stats: *mut RuntimeCallStats) {
        (*this).runtime_call_stats = stats;
    }

    /// The {compilation_zone} outlives the entire compilation pipeline. It is
    /// shared between all phases (including code gen where the graph zone is gone
    /// already).
    #[inline]
    pub unsafe fn compilation_zone(this: *mut Self) -> *mut ZoneWithName { &raw mut (*this).compilation_zone }

    #[inline]
    pub unsafe fn pipeline_statistics(this: *const Self) -> *mut TurbofanPipelineStatistics {
        (*this).pipeline_statistics
    }

    #[inline]
    pub unsafe fn set_pipeline_statistics(this: *mut Self, pipeline_statistics: *mut TurbofanPipelineStatistics) {
        (*this).pipeline_statistics = pipeline_statistics;
    }

    #[inline]
    pub unsafe fn linkage(this: *const Self) -> *const Linkage { (*this).linkage }

    #[inline]
    pub unsafe fn set_linkage(this: *mut Self, linkage: *const Linkage) { (*this).linkage = linkage; }

    /// Module-specific signature: type indices are only valid in the WasmModule*
    /// they belong to.
    #[inline]
    pub unsafe fn wasm_module_sig(this: *const Self) -> *const Signature<ValueType> { (*this).wasm_module_sig }

    #[inline]
    pub unsafe fn wasm_module(this: *const Self) -> *const WasmModule { (*this).wasm_module }

    /// The Wasm instance data is only set during Wasm-in-JS inlining in the JS
    /// pipeline. In the Wasm pipeline, it is always null.
    #[inline]
    pub unsafe fn wasm_instance(this: *const Self) -> Handle<WasmTrustedInstanceData> { (*this).wasm_instance }

    #[inline]
    pub unsafe fn try_set_wasm_instance_for_inlining(
        this: *mut Self,
        module: *const WasmModule,
        instance: Handle<WasmTrustedInstanceData>,
    ) -> bool {
        // This is used during Wasm-in-JS body inlining in the JavaScript (!)
        // pipeline.
        // We should only ever inline functions from one Wasm instance (and thus
        // one Wasm module) in a single JS compilation job.
        if (*this).wasm_instance.base.is_null() {
            // First Wasm call being inlined.
            (*this).wasm_module = module;
            (*this).wasm_instance = instance;
            return true;
        } else if (*this).wasm_instance.base.address() == instance.base.address() {
            // Another Wasm call to inline, but from the same instance.
            return true;
        }
        false
    }

    #[inline]
    pub unsafe fn set_is_wasm_function(this: *mut Self, module: *const WasmModule, sig: *const Signature<ValueType>) {
        (*this).wasm_module = module;
        (*this).wasm_module_sig = sig;
    }

    #[inline]
    pub unsafe fn set_is_wasm_wrapper(this: *mut Self, sig: *const CanonicalSig) { (*this).wasm_canonical_sig = sig; }

    #[inline]
    pub unsafe fn wasm_revec_analyzer(this: *const Self) -> *mut WasmRevecAnalyzer { (*this).wasm_revec_analyzer }

    #[inline]
    pub unsafe fn set_wasm_revec_analyzer(this: *mut Self, wasm_revec_analyzer: *mut WasmRevecAnalyzer) {
        (*this).wasm_revec_analyzer = wasm_revec_analyzer;
    }

    #[inline]
    pub unsafe fn clear_wasm_revec_analyzer(this: *mut Self) {
        (*this).wasm_revec_analyzer = std::ptr::null_mut::<WasmRevecAnalyzer>();
    }

    /// Percentage (0-100) of this function's SIMD128 operations combined into
    /// SIMD256. 0 means revec was not performed. Recorded to the
    /// V8.WasmRevecConversionPercent histogram after code generation.
    #[inline]
    pub unsafe fn wasm_revec_percent(this: *const Self) -> i32 { (*this).wasm_revec_percent }

    #[inline]
    pub unsafe fn set_wasm_revec_percent(this: *mut Self, percent: i32) { (*this).wasm_revec_percent = percent; }

    #[inline]
    pub unsafe fn wasm_shuffle_analyzer(this: *const Self) -> *mut WasmShuffleAnalyzer { (*this).wasm_shuffle_analyzer }

    #[inline]
    pub unsafe fn has_wasm_shuffle_analyzer(this: *const Self) -> bool { !(*this).wasm_shuffle_analyzer.is_null() }

    #[inline]
    pub unsafe fn set_wasm_shuffle_analyzer(this: *mut Self, wasm_shuffle_analyzer: *mut WasmShuffleAnalyzer) {
        (*this).wasm_shuffle_analyzer = wasm_shuffle_analyzer;
    }

    #[inline]
    pub unsafe fn clear_wasm_shuffle_analyzer(this: *mut Self) {
        (*this).wasm_shuffle_analyzer = std::ptr::null_mut::<WasmShuffleAnalyzer>();
    }

    #[inline]
    pub unsafe fn turbolev_graph_has_inlineable_wasm_calls(this: *const Self) -> bool {
        (*this).turbolev_graph_has_inlineable_wasm_calls
    }

    #[inline]
    pub unsafe fn set_turbolev_graph_has_inlineable_wasm_calls(this: *mut Self) {
        (*this).turbolev_graph_has_inlineable_wasm_calls = true;
    }

    #[inline]
    pub unsafe fn wasm_in_js_inlined_any_body(this: *const Self) -> bool { (*this).wasm_in_js_inlined_any_body }

    #[inline]
    pub unsafe fn set_wasm_in_js_inlined_any_body(this: *mut Self) { (*this).wasm_in_js_inlined_any_body = true; }

    #[inline]
    pub unsafe fn is_wasm(this: *const Self) -> bool {
        matches!(Self::pipeline_kind(this), TurboshaftPipelineKind::Wasm)
            || matches!(Self::pipeline_kind(this), TurboshaftPipelineKind::JSToWasm)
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
        (*optional_2::<CodegenComponent, OptionalMoveBaseCodegenComponent>::arrow_mut(
            &raw mut (*this).codegen_component,
        ))
        .frame = ZoneWithName::make_frame(
            &raw mut (*(optional_2::<CodegenComponent, OptionalMoveBaseCodegenComponent>::arrow_mut(
                &raw mut (*this).codegen_component,
            ) as *mut ComponentWithZone))
                .zone,
            &raw mut fixed_frame_size,
            &raw mut (*(optional_2::<CodegenComponent, OptionalMoveBaseCodegenComponent>::arrow_mut(
                &raw mut (*this).codegen_component,
            ) as *mut ComponentWithZone))
                .zone,
        );
        if (*optional_2::<CodegenComponent, OptionalMoveBaseCodegenComponent>::arrow_mut(
            &raw mut (*this).codegen_component,
        ))
        .osr_helper
        .to_bool()
        {
            OsrHelper::setup_frame(
                (*optional_2::<CodegenComponent, OptionalMoveBaseCodegenComponent>::arrow_mut(
                    &raw mut (*this).codegen_component,
                ))
                .osr_helper
                .arrow(),
                (*optional_2::<CodegenComponent, OptionalMoveBaseCodegenComponent>::arrow_mut(
                    &raw mut (*this).codegen_component,
                ))
                .frame,
            );
        }
    }

    #[inline]
    pub unsafe fn source_position_output(ret: *mut basic_string<i8>, this: *const Self) {
        <basic_string<i8>>::construct_copy(ret, &raw const (*this).source_position_output);
    }

    #[inline]
    pub unsafe fn graph_has_special_rpo(this: *const Self) -> bool {
        (*optional_2::<GraphComponent, OptionalMoveBaseGraphComponent>::arrow_2(&raw const (*this).graph_component))
            .graph_has_special_rpo
    }

    #[inline]
    pub unsafe fn set_graph_has_special_rpo(this: *mut Self) {
        (*optional_2::<GraphComponent, OptionalMoveBaseGraphComponent>::arrow_mut(&raw mut (*this).graph_component))
            .graph_has_special_rpo = true;
    }

    #[inline]
    pub unsafe fn graph_has_lowered_fast_api_calls(this: *const Self) -> bool {
        (*optional_2::<GraphComponent, OptionalMoveBaseGraphComponent>::arrow_2(&raw const (*this).graph_component))
            .graph_has_lowered_fast_api_calls
    }

    #[inline]
    pub unsafe fn set_graph_has_lowered_fast_api_calls(this: *mut Self) {
        (*optional_2::<GraphComponent, OptionalMoveBaseGraphComponent>::arrow_mut(&raw mut (*this).graph_component))
            .graph_has_lowered_fast_api_calls = true;
    }
}

impl rt::Destroy for PipelineData {
    #[inline(always)]
    unsafe fn destroy(this: *mut PipelineData) { PipelineData::destroy(this) }
}

impl PipelineData {
    pub unsafe fn initialize_register_component(this: *mut Self, mut config: *const RegisterConfiguration) {
        optional_2::<RegisterComponent, OptionalMoveBaseRegisterComponent>::emplace::<ZoneStats>(
            &raw mut (*this).register_component,
            &mut Self::zone_stats(this),
        );
        let zone = &raw mut (*(optional_2::<RegisterComponent, OptionalMoveBaseRegisterComponent>::arrow_mut_2(
            &raw mut (*this).register_component,
        ) as *mut ComponentWithZone))
            .zone;
        (*optional_2::<RegisterComponent, OptionalMoveBaseRegisterComponent>::arrow_mut_2(
            &raw mut (*this).register_component,
        ))
        .allocation_data = ZoneWithName::make_register_allocation_data(
            zone,
            &raw mut config,
            zone,
            &mut Self::frame(this),
            &mut Self::sequence(this),
            &mut OptimizedCompilationInfo::tick_counter(Self::info(this)),
            &mut (*this).debug_name.get(),
        );
    }

    pub unsafe fn allocator(this: *const Self) -> *mut AccountingAllocator {
        if !(*this).isolate.is_null() {
            return Isolate::allocator((*this).isolate);
        }
        let e = get_wasm_engine();
        if !e.is_null() {
            return WasmEngine::allocator(e);
        }
        std::ptr::null_mut::<AccountingAllocator>()
    }
}

pub unsafe fn print_turboshaft_graph(data: *mut PipelineData, code_tracer: *mut CodeTracer, phase_name: *const i8) {
    if OptimizedCompilationInfo::trace_turbo_json(PipelineData::info(data)) {
        rt::object!(scope = UnparkedScopeIfNeeded::construct(PipelineData::broker(data), true));
        let graph = PipelineData::graph(data);
        rt::object!(json_of = TurboJsonFile::construct(PipelineData::info(data), ios_base::APP));
        rt::object!(temp_zone = Zone::construct(PipelineData::allocator(data), c"PrintTurboshaftGraph".as_ptr()));
        print_turboshaft_graph_for_turbolizer(
            json_of as *mut basic_ofstream,
            graph,
            phase_name,
            PipelineData::node_origins(data),
            temp_zone,
        );
    }
    if OptimizedCompilationInfo::trace_turbo_graph(PipelineData::info(data)) {
        rt::object!(scope = UnparkedScopeIfNeeded::construct(PipelineData::broker(data), true));
        rt::object!(tracing_scope = StreamScope::construct(code_tracer));
        print_graph(
            print_str(
                print_str(print_str(StreamScope::stream(tracing_scope), c"\n----- ".as_ptr()), phase_name),
                c" -----\n".as_ptr(),
            ),
            PipelineData::graph(data),
        );
    }
}

pub unsafe fn print_turboshaft_graph_for_turbolizer(
    stream: *mut basic_ofstream,
    graph: *const Graph,
    phase_name: *const i8,
    node_origins: *mut NodeOriginTable,
    temp_zone: *mut Zone,
) {
    print_str(
        print_turboshaft_graph_as_json(
            print_str(
                print_str(print_str(stream as *mut basic_ostream, c"{\"name\":\"".as_ptr()), phase_name),
                c"\",\"type\":\"turboshaft_graph\",\"data\":".as_ptr(),
            ),
            &as_json(graph, node_origins, temp_zone),
        ),
        c"},\n".as_ptr(),
    );
    {
        rt::temp!(t, function_13);
        print_turboshaft_custom_data_per_operation(stream, c"Properties".as_ptr(), graph, {
            function_13::construct::<PrintTurboshaftGraphForTurbolizerClosure>(
                t.p(),
                PrintTurboshaftGraphForTurbolizerClosure { _empty: 0 },
            );
            t.live()
        });
    }
    {
        rt::temp!(t, function_13);
        print_turboshaft_custom_data_per_operation(stream, c"Types".as_ptr(), graph, {
            function_13::construct::<PrintTurboshaftGraphForTurbolizerClosure_2>(
                t.p(),
                PrintTurboshaftGraphForTurbolizerClosure_2 { _empty: 0 },
            );
            t.live()
        });
    }
    {
        rt::temp!(t, function_13);
        print_turboshaft_custom_data_per_operation(stream, c"Representations".as_ptr(), graph, {
            function_13::construct::<PrintTurboshaftGraphForTurbolizerClosure_3>(
                t.p(),
                PrintTurboshaftGraphForTurbolizerClosure_3 { _empty: 0 },
            );
            t.live()
        });
    }
    {
        rt::temp!(t, function_13);
        print_turboshaft_custom_data_per_operation(stream, c"Use Count (saturated)".as_ptr(), graph, {
            function_13::construct::<PrintTurboshaftGraphForTurbolizerClosure_4>(
                t.p(),
                PrintTurboshaftGraphForTurbolizerClosure_4 { _empty: 0 },
            );
            t.live()
        });
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PrintTurboshaftGraphForTurbolizerClosure {
    pub _empty: u8,
}

impl PrintTurboshaftGraphForTurbolizerClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, stream: *mut basic_ostream, graph: *const Graph, index: OpIndex) -> bool {
        let op = Graph::get(graph, index);
        Operation::print_options(op, stream);
        true
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PrintTurboshaftGraphForTurbolizerClosure_2 {
    pub _empty: u8,
}

impl PrintTurboshaftGraphForTurbolizerClosure_2 {
    #[inline]
    pub unsafe fn call(this: *const Self, stream: *mut basic_ostream, graph: *const Graph, index: OpIndex) -> bool {
        let type_ = *GrowingOpIndexSidetable::<Type>::index_const(Graph::operation_types(graph), index);
        if !Type::is_invalid(&raw const type_) && !Type::is_none(&raw const type_) {
            Type::print_to(&raw const type_, stream);
            return true;
        }
        false
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PrintTurboshaftGraphForTurbolizerClosure_3 {
    pub _empty: u8,
}

impl PrintTurboshaftGraphForTurbolizerClosure_3 {
    #[inline]
    pub unsafe fn call(this: *const Self, stream: *mut basic_ostream, graph: *const Graph, index: OpIndex) -> bool {
        let op = Graph::get(graph, index);
        print_register_representation(
            stream,
            &print_collection::<
                ConstVector<RegisterRepresentation>,
                *const RegisterRepresentation,
                ConstVector<RegisterRepresentation>,
            >(Operation::outputs_rep(op)),
        );
        true
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PrintTurboshaftGraphForTurbolizerClosure_4 {
    pub _empty: u8,
}

impl PrintTurboshaftGraphForTurbolizerClosure_4 {
    #[inline]
    pub unsafe fn call(this: *const Self, stream: *mut basic_ostream, graph: *const Graph, index: OpIndex) -> bool {
        basic_ostream::shl_i32(stream, (*Graph::get(graph, index)).saturated_use_count.get_maybe_saturated() as i32);
        true
    }
}

pub trait Call<T, U, V, W>: Sized {
    unsafe fn call(this: *const Self, stream: T, graph: U, index: V) -> W;
}

impl Call<*mut basic_ostream, *const Graph, OpIndex, bool> for PrintTurboshaftGraphForTurbolizerClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self, stream: *mut basic_ostream, graph: *const Graph, index: OpIndex) -> bool {
        PrintTurboshaftGraphForTurbolizerClosure::call(this, stream, graph, index)
    }
}

impl Call<*mut basic_ostream, *const Graph, OpIndex, bool> for PrintTurboshaftGraphForTurbolizerClosure_2 {
    #[inline(always)]
    unsafe fn call(this: *const Self, stream: *mut basic_ostream, graph: *const Graph, index: OpIndex) -> bool {
        PrintTurboshaftGraphForTurbolizerClosure_2::call(this, stream, graph, index)
    }
}

impl Call<*mut basic_ostream, *const Graph, OpIndex, bool> for PrintTurboshaftGraphForTurbolizerClosure_3 {
    #[inline(always)]
    unsafe fn call(this: *const Self, stream: *mut basic_ostream, graph: *const Graph, index: OpIndex) -> bool {
        PrintTurboshaftGraphForTurbolizerClosure_3::call(this, stream, graph, index)
    }
}

impl Call<*mut basic_ostream, *const Graph, OpIndex, bool> for PrintTurboshaftGraphForTurbolizerClosure_4 {
    #[inline(always)]
    unsafe fn call(this: *const Self, stream: *mut basic_ostream, graph: *const Graph, index: OpIndex) -> bool {
        PrintTurboshaftGraphForTurbolizerClosure_4::call(this, stream, graph, index)
    }
}

impl PipelineData {
    pub unsafe fn get_code_tracer(this: *const Self) -> *mut CodeTracer {
        if OptimizedCompilationInfo::is_wasm((*this).info) || OptimizedCompilationInfo::is_wasm_builtin((*this).info) {
            return WasmEngine::get_code_tracer(get_wasm_engine());
        }
        Isolate::get_code_tracer((*this).isolate)
    }
}
