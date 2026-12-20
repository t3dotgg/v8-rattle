// Copyright 2023 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/turboshaft/phase.cc, src/compiler/turboshaft/phase.h

use crate::lib::__memory::shared_ptr::{shared_ptr_JSHeapBroker, shared_ptr_OsrHelper};
use crate::lib::__memory::unique_ptr::unique_ptr_i8_array;
use crate::lib::__ostream::basic_ostream::{op_shl_char_traits_i8_i8_ptr, ostream};
use crate::lib::fstream::ofstream;
use crate::lib::ios::ios_base;
use crate::lib::string::string;
use crate::src::base::template_meta_programming::string_literal::{
    StringLiteral_11, StringLiteral_11_value, StringLiteral_13, StringLiteral_13_value, StringLiteral_17,
    StringLiteral_17_value, StringLiteral_25, StringLiteral_25_value,
};
use crate::src::codegen::assembler::{AssemblerOptions, JumpOptimizationInfo};
use crate::src::codegen::optimized_compilation_info::OptimizedCompilationInfo;
use crate::src::codegen::register_configuration::RegisterConfiguration;
use crate::src::codegen::signature::FunctionSig;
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
use crate::src::compiler::turboshaft::graph::{Graph, Graph_Origin, op_shl_Graph_ref};
use crate::src::compiler::turboshaft::graph_visualizer::{AsJSON, PrintTurboshaftCustomDataPerOperation, op_shl};
use crate::src::compiler::turboshaft::index::OpIndex;
use crate::src::compiler::turboshaft::operations::{Operation, kCompilationZoneName};
use crate::src::compiler::turboshaft::sidetable::GrowingOpIndexSidetable_Type;
use crate::src::compiler::turboshaft::types::Type;
use crate::src::compiler::turboshaft::wasm_revec_reducer::WasmRevecAnalyzer;
use crate::src::compiler::turboshaft::wasm_shuffle_reducer::WasmShuffleAnalyzer;
use crate::src::compiler::turboshaft::zone_with_name::{
    ZoneWithName_codegen_zone, ZoneWithName_compilation_zone, ZoneWithName_graph_zone, ZoneWithName_instruction_zone,
    ZoneWithName_register_allocation_zone,
};
use crate::src::compiler::zone_stats::ZoneStats;
use crate::src::copies::lib::__functional::function::__Cr_function_fn_6139c;
use crate::src::copies::lib::__memory::unique_ptr::{make_unique_CodeGenerator_c725, unique_ptr_CodeGenerator};
use crate::src::copies::lib::__optional::optional::{
    __optional_destruct_base_BuiltinComponent_1, __optional_destruct_base_CodegenComponent_0,
    __optional_destruct_base_GraphComponent_0, __optional_destruct_base_InstructionComponent_0,
    __optional_destruct_base_RegisterComponent_0, __optional_storage_base_CodegenComponent,
    __optional_storage_base_GraphComponent, optional_BuiltinComponent, optional_BytecodeHandlerData,
    optional_CodegenComponent, optional_GraphComponent, optional_InstructionComponent, optional_OsrHelper,
    optional_RegisterComponent,
};
use crate::src::diagnostics::code_tracer::{CodeTracer, CodeTracer_StreamScope};
use crate::src::execution::isolate::Isolate;
use crate::src::flags::flags::v8_flags;
use crate::src::handles::handles::Handle_WasmTrustedInstanceData;
use crate::src::handles::maybe_handles::MaybeHandle_Code;
use crate::src::logging::runtime_call_stats::RuntimeCallStats;
use crate::src::utils::ostreams::{PrintCollection_f277, op_shl_const_RegisterRepresentation_ptr};
use crate::src::wasm::value_type::CanonicalSig;
use crate::src::wasm::wasm_engine::{GetWasmEngine, WasmEngine};
use crate::src::wasm::wasm_module::WasmModule;
use crate::src::zone::accounting_allocator::AccountingAllocator;
use crate::src::zone::zone::Zone;
use crate::src::zone::zone_containers::ZoneVector_InstructionBlock_ptr;

impl PipelineData {
    pub unsafe fn InitializeRegisterComponent(this: *mut Self, mut config: *const RegisterConfiguration) {
        optional_RegisterComponent::emplace_ZoneStats_ptr_0(
            &raw mut (*this).register_component_,
            &mut Self::zone_stats(this),
        );
        let zone: *mut ZoneWithName_register_allocation_zone =
            &raw mut (*optional_RegisterComponent::op_arrow(&raw mut (*this).register_component_)).base.zone;
        (*optional_RegisterComponent::op_arrow(&raw mut (*this).register_component_)).allocation_data =
            ZoneWithName_register_allocation_zone::New_ec68(
                zone,
                &raw mut config,
                zone,
                &mut Self::frame(this),
                &mut Self::sequence(this),
                &mut OptimizedCompilationInfo::tick_counter(Self::info(this)),
                &mut (*this).debug_name_.get(),
            );
    }

    pub unsafe fn allocator(this: *const Self) -> *mut AccountingAllocator {
        if !(*this).isolate_.is_null() {
            return Isolate::allocator((*this).isolate_);
        }
        let e = GetWasmEngine();
        if !e.is_null() {
            return WasmEngine::allocator(e);
        }
        std::ptr::null_mut::<AccountingAllocator>()
    }
}

pub unsafe fn PrintTurboshaftGraph(data: *mut PipelineData, code_tracer: *mut CodeTracer, phase_name: *const i8) {
    if OptimizedCompilationInfo::trace_turbo_json(PipelineData::info(data)) {
        let mut scope = rt::room!(UnparkedScopeIfNeeded);
        UnparkedScopeIfNeeded::ctor(&raw mut scope, PipelineData::broker(data), true);
        let _scope = rt::guard(&raw mut scope);
        let graph: *mut Graph = PipelineData::graph(data);
        rt::large!(json_of, TurboJsonFile);
        TurboJsonFile::ctor(json_of, PipelineData::info(data), ios_base::app);
        let _json_of = rt::guard(json_of);
        let mut temp_zone = rt::room!(Zone);
        Zone::ctor(&raw mut temp_zone, PipelineData::allocator(data), c"PrintTurboshaftGraph".as_ptr());
        let _temp_zone = rt::guard(&raw mut temp_zone);
        PrintTurboshaftGraphForTurbolizer(
            json_of as *mut ofstream,
            graph,
            phase_name,
            PipelineData::node_origins(data),
            &raw mut temp_zone,
        );
    }
    if OptimizedCompilationInfo::trace_turbo_graph(PipelineData::info(data)) {
        let mut scope = rt::room!(UnparkedScopeIfNeeded);
        UnparkedScopeIfNeeded::ctor(&raw mut scope, PipelineData::broker(data), true);
        let _scope_2 = rt::guard(&raw mut scope);
        rt::large!(tracing_scope, CodeTracer_StreamScope);
        CodeTracer_StreamScope::ctor(tracing_scope, code_tracer);
        let _tracing_scope = rt::guard(tracing_scope);
        op_shl_Graph_ref(
            op_shl_char_traits_i8_i8_ptr(
                op_shl_char_traits_i8_i8_ptr(
                    op_shl_char_traits_i8_i8_ptr(CodeTracer_StreamScope::stream(tracing_scope), c"\n----- ".as_ptr()),
                    phase_name,
                ),
                c" -----\n".as_ptr(),
            ),
            PipelineData::graph(data),
        );
    }
}

pub unsafe fn PrintTurboshaftGraphForTurbolizer(
    stream: *mut ofstream,
    graph: *const Graph,
    phase_name: *const i8,
    node_origins: *mut NodeOriginTable,
    temp_zone: *mut Zone,
) {
    op_shl_char_traits_i8_i8_ptr(
        op_shl(
            op_shl_char_traits_i8_i8_ptr(
                op_shl_char_traits_i8_i8_ptr(
                    op_shl_char_traits_i8_i8_ptr(stream as *mut ostream, c"{\"name\":\"".as_ptr()),
                    phase_name,
                ),
                c"\",\"type\":\"turboshaft_graph\",\"data\":".as_ptr(),
            ),
            &AsJSON(graph, node_origins, temp_zone),
        ),
        c"},\n".as_ptr(),
    );
    {
        rt::large_temp!(t_1, __Cr_function_fn_6139c);
        PrintTurboshaftCustomDataPerOperation(stream, c"Properties".as_ptr(), graph, {
            __Cr_function_fn_6139c::__Cr_ctor_Lambda_void_Lambda_647_ada76(
                t_1.p(),
                PrintTurboshaftGraphForTurbolizer_Lambda_74 { _empty: 0 },
            );
            t_1.live()
        });
    }
    {
        rt::large_temp!(t_2, __Cr_function_fn_6139c);
        PrintTurboshaftCustomDataPerOperation(stream, c"Types".as_ptr(), graph, {
            __Cr_function_fn_6139c::__Cr_ctor_Lambda_void_Lambda_647_66c99(
                t_2.p(),
                PrintTurboshaftGraphForTurbolizer_Lambda_82 { _empty: 0 },
            );
            t_2.live()
        });
    }
    {
        rt::large_temp!(t_3, __Cr_function_fn_6139c);
        PrintTurboshaftCustomDataPerOperation(stream, c"Representations".as_ptr(), graph, {
            __Cr_function_fn_6139c::__Cr_ctor_Lambda_void_Lambda_647_0b828(
                t_3.p(),
                PrintTurboshaftGraphForTurbolizer_Lambda_93 { _empty: 0 },
            );
            t_3.live()
        });
    }
    {
        rt::large_temp!(t_4, __Cr_function_fn_6139c);
        PrintTurboshaftCustomDataPerOperation(stream, c"Use Count (saturated)".as_ptr(), graph, {
            __Cr_function_fn_6139c::__Cr_ctor_Lambda_void_Lambda_647_9b1f2(
                t_4.p(),
                PrintTurboshaftGraphForTurbolizer_Lambda_101 { _empty: 0 },
            );
            t_4.live()
        });
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PrintTurboshaftGraphForTurbolizer_Lambda_74 {
    pub _empty: u8,
}

impl PrintTurboshaftGraphForTurbolizer_Lambda_74 {
    #[inline]
    pub unsafe fn call(this: *const Self, stream: *mut ostream, graph: *const Graph, index: OpIndex) -> bool {
        let op: *const Operation = Graph::Get_const(graph, index);
        Operation::PrintOptions(op, stream);
        true
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PrintTurboshaftGraphForTurbolizer_Lambda_82 {
    pub _empty: u8,
}

impl PrintTurboshaftGraphForTurbolizer_Lambda_82 {
    #[inline]
    pub unsafe fn call(this: *const Self, stream: *mut ostream, graph: *const Graph, index: OpIndex) -> bool {
        let type_ = *GrowingOpIndexSidetable_Type::op_index_const(Graph::operation_types_const(graph), index);
        if !Type::IsInvalid(&raw const type_) && !Type::IsNone(&raw const type_) {
            Type::PrintTo(&raw const type_, stream);
            return true;
        }
        false
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PrintTurboshaftGraphForTurbolizer_Lambda_93 {
    pub _empty: u8,
}

impl PrintTurboshaftGraphForTurbolizer_Lambda_93 {
    #[inline]
    pub unsafe fn call(this: *const Self, stream: *mut ostream, graph: *const Graph, index: OpIndex) -> bool {
        let op: *const Operation = Graph::Get_const(graph, index);
        op_shl_const_RegisterRepresentation_ptr(stream, &PrintCollection_f277(Operation::outputs_rep(op)));
        true
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PrintTurboshaftGraphForTurbolizer_Lambda_101 {
    pub _empty: u8,
}

impl PrintTurboshaftGraphForTurbolizer_Lambda_101 {
    #[inline]
    pub unsafe fn call(this: *const Self, stream: *mut ostream, graph: *const Graph, index: OpIndex) -> bool {
        ostream::op_shl_i32(stream, (*Graph::Get_const(graph, index)).saturated_use_count.GetMaybeSaturated() as i32);
        true
    }
}

impl PipelineData {
    pub unsafe fn GetCodeTracer(this: *const Self) -> *mut CodeTracer {
        if OptimizedCompilationInfo::IsWasm((*this).info_) || OptimizedCompilationInfo::IsWasmBuiltin((*this).info_) {
            return WasmEngine::GetCodeTracer(GetWasmEngine());
        }
        Isolate::GetCodeTracer((*this).isolate_)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ComponentWithZone_graph_zone {
    pub zone: ZoneWithName_graph_zone,
}

impl ComponentWithZone_graph_zone {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { ZoneWithName_graph_zone::dtor(&raw mut (*this).zone); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ComponentWithZone_codegen_zone {
    pub zone: ZoneWithName_codegen_zone,
}

impl ComponentWithZone_codegen_zone {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { ZoneWithName_codegen_zone::dtor(&raw mut (*this).zone); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ComponentWithZone_instruction_zone {
    pub zone: ZoneWithName_instruction_zone,
}

impl ComponentWithZone_instruction_zone {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { ZoneWithName_instruction_zone::dtor(&raw mut (*this).zone); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ComponentWithZone_register_allocation_zone {
    pub zone: ZoneWithName_register_allocation_zone,
}

impl ComponentWithZone_register_allocation_zone {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { ZoneWithName_register_allocation_zone::dtor(&raw mut (*this).zone); }
}

impl ComponentWithZone_graph_zone {
    #[inline]
    pub unsafe fn new(zone_stats: *mut ZoneStats) -> Self {
        Self {
            zone: ZoneWithName_graph_zone::new(zone_stats, StringLiteral_11::c_str(StringLiteral_11_value.p()), false),
        }
    }
}

impl ComponentWithZone_codegen_zone {
    #[inline]
    pub unsafe fn new(zone_stats: *mut ZoneStats) -> Self {
        Self {
            zone: ZoneWithName_codegen_zone::new(
                zone_stats,
                StringLiteral_13::c_str(StringLiteral_13_value.p()),
                false,
            ),
        }
    }
}

impl ComponentWithZone_instruction_zone {
    #[inline]
    pub unsafe fn new(zone_stats: *mut ZoneStats) -> Self {
        Self {
            zone: ZoneWithName_instruction_zone::new(
                zone_stats,
                StringLiteral_17::c_str(StringLiteral_17_value.p()),
                false,
            ),
        }
    }
}

impl ComponentWithZone_register_allocation_zone {
    #[inline]
    pub unsafe fn new(zone_stats: *mut ZoneStats) -> Self {
        Self {
            zone: ZoneWithName_register_allocation_zone::new(
                zone_stats,
                StringLiteral_25::c_str(StringLiteral_25_value.p()),
                false,
            ),
        }
    }
}

impl ComponentWithZone_graph_zone {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, existing_zone: *mut ZoneWithName_graph_zone) {
        ZoneWithName_graph_zone::ctor(&raw mut (*this).zone, existing_zone);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BuiltinComponent {
    pub call_descriptor: *const CallDescriptor,
    pub bytecode_handler_data: optional_BytecodeHandlerData,
}

impl BuiltinComponent {
    #[inline]
    pub unsafe fn new(
        call_descriptor: *const CallDescriptor,
        bytecode_handler_data: optional_BytecodeHandlerData,
    ) -> Self {
        Self { call_descriptor, bytecode_handler_data }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GraphComponent {
    pub base: ComponentWithZone_graph_zone,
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
            base: ComponentWithZone_graph_zone::new(p1),
            graph: std::ptr::null_mut::<Graph>(),
            source_positions: std::ptr::null_mut::<SourcePositionTable>(),
            node_origins: std::ptr::null_mut::<NodeOriginTable>(),
            graph_has_special_rpo: false,
            graph_has_lowered_fast_api_calls: false,
        }
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, p1: *mut ZoneWithName_graph_zone) {
        ComponentWithZone_graph_zone::ctor(this as *mut ComponentWithZone_graph_zone, p1);
        (*this).graph = std::ptr::null_mut::<Graph>();
        (*this).source_positions = std::ptr::null_mut::<SourcePositionTable>();
        (*this).node_origins = std::ptr::null_mut::<NodeOriginTable>();
        (*this).graph_has_special_rpo = false;
        (*this).graph_has_lowered_fast_api_calls = false;
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        ComponentWithZone_graph_zone::dtor(this as *mut ComponentWithZone_graph_zone);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodegenComponent {
    pub base: ComponentWithZone_codegen_zone,
    pub frame: *mut Frame,
    pub code_generator: unique_ptr_CodeGenerator,
    pub dependencies: *mut CompilationDependency,
    // TODO(nicohartmann): Make {osr_helper} an optional once TurboFan's
    // PipelineData is gone.
    pub osr_helper: shared_ptr_OsrHelper,
    pub jump_optimization_info: *mut JumpOptimizationInfo,
    pub max_unoptimized_frame_height: usize,
    pub max_pushed_argument_count: usize,
}

impl CodegenComponent {
    #[inline]
    pub unsafe fn new(p1: *mut ZoneStats) -> Self {
        Self {
            base: ComponentWithZone_codegen_zone::new(p1),
            frame: std::ptr::null_mut::<Frame>(),
            code_generator: unique_ptr_CodeGenerator::new_default_delete_CodeGenerator_0(),
            dependencies: std::ptr::null_mut::<CompilationDependency>(),
            osr_helper: shared_ptr_OsrHelper::new(),
            jump_optimization_info: std::ptr::null_mut::<JumpOptimizationInfo>(),
            max_unoptimized_frame_height: 0,
            max_pushed_argument_count: 0,
        }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        shared_ptr_OsrHelper::dtor(&raw mut (*this).osr_helper);
        unique_ptr_CodeGenerator::dtor(&raw mut (*this).code_generator);
        ComponentWithZone_codegen_zone::dtor(this as *mut ComponentWithZone_codegen_zone);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InstructionComponent {
    pub base: ComponentWithZone_instruction_zone,
    pub sequence: *mut InstructionSequence,
}

impl InstructionComponent {
    #[inline]
    pub unsafe fn new(p1: *mut ZoneStats) -> Self {
        Self {
            base: ComponentWithZone_instruction_zone::new(p1),
            sequence: std::ptr::null_mut::<InstructionSequence>(),
        }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        ComponentWithZone_instruction_zone::dtor(this as *mut ComponentWithZone_instruction_zone);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegisterComponent {
    pub base: ComponentWithZone_register_allocation_zone,
    pub allocation_data: *mut RegisterAllocationData,
}

impl RegisterComponent {
    #[inline]
    pub unsafe fn new(p1: *mut ZoneStats) -> Self {
        Self {
            base: ComponentWithZone_register_allocation_zone::new(p1),
            allocation_data: std::ptr::null_mut::<RegisterAllocationData>(),
        }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        ComponentWithZone_register_allocation_zone::dtor(this as *mut ComponentWithZone_register_allocation_zone);
    }
}

pub type TurboshaftPipelineKind = i32;
pub mod turboshaft_pipeline_kind {
    pub const kJS: i32 = 0;
    pub const kWasm: i32 = 1;
    pub const kCSA: i32 = 2;
    pub const kTSABuiltin: i32 = 3;
    pub const kJSToWasm: i32 = 4;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PipelineData {
    pub zone_stats_: *mut ZoneStats,
    // The {compilation_zone_} outlives the entire compilation pipeline. It is
    // shared between all phases (including code gen where the graph zone is gone
    // already).
    pub compilation_zone_: ZoneWithName_compilation_zone,
    pub pipeline_kind_: TurboshaftPipelineKind,
    pub isolate_: *mut Isolate,
    pub info_: *mut OptimizedCompilationInfo,
    pub debug_name_: unique_ptr_i8_array,
    // TODO(nicohartmann): Use unique_ptr once TurboFan's pipeline data is gone.
    pub broker_: shared_ptr_JSHeapBroker,
    pub pipeline_statistics_: *mut TurbofanPipelineStatistics,
    pub dependencies_: *mut CompilationDependencies,
    pub start_source_position_: i32,
    pub assembler_options_: AssemblerOptions,
    pub code_: MaybeHandle_Code,
    pub source_position_output_: string,
    pub runtime_call_stats_: *mut RuntimeCallStats,
    pub linkage_: *const Linkage,
    // Components
    pub builtin_component_: optional_BuiltinComponent,
    pub graph_component_: optional_GraphComponent,
    pub codegen_component_: optional_CodegenComponent,
    pub instruction_component_: optional_InstructionComponent,
    pub register_component_: optional_RegisterComponent,
    // TODO(14108): Consider splitting wasm members into its own WasmPipelineData
    // if we need many of them.
    pub wasm_module_sig_: *const FunctionSig,
    pub wasm_canonical_sig_: *const CanonicalSig,
    pub wasm_module_: *const WasmModule,
    // The Wasm instance data of the inlined Wasm module. Set only during
    // Wasm-in-JS inlining in the JS pipeline.
    pub wasm_instance_: Handle_WasmTrustedInstanceData,
    pub wasm_shuffle_analyzer_: *mut WasmShuffleAnalyzer,
    // When creating the Turboshaft graph from Maglev for Turbolev, we record in
    // {turbolev_graph_has_inlineable_wasm_calls_} whether there are inlineable
    // Wasm calls. This way, the WasmInJSInliningPhase can be ran conditionally
    // and avoid a useless CopyingPhase for pure-JS functions, in order to reduce
    // compile time.
    // TODO(dmercadier,353475584): once WasmInJSInliningPhase has been merged with
    // MachineLoweringPhase, we can get rid of this trick, since the
    // MachineLoweringPhase runs unconditionally anyways.
    pub turbolev_graph_has_inlineable_wasm_calls_: bool,
    // {wasm_in_js_inlined_any_body_} is set to true if we successfully inlined
    // at least one Wasm body during the WasmInJSInliningPhase. This is used to
    // predicate the subsequent WasmGCOptimizePhase, avoiding running it if no
    // Wasm body was inlined (e.g., if we only inlined JS-to-Wasm wrappers but
    // bailed out of body inlining).
    pub wasm_in_js_inlined_any_body_: bool,
    pub wasm_revec_analyzer_: *mut WasmRevecAnalyzer,
    pub wasm_revec_percent_: i32,
}

impl rt::Destroy for PipelineData {
    #[inline(always)]
    unsafe fn destroy(this: *mut PipelineData) { PipelineData::dtor(this) }
}

impl PipelineData {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        optional_RegisterComponent::dtor(&raw mut (*this).register_component_);
        optional_InstructionComponent::dtor(&raw mut (*this).instruction_component_);
        optional_CodegenComponent::dtor(&raw mut (*this).codegen_component_);
        optional_GraphComponent::dtor(&raw mut (*this).graph_component_);
        string::dtor(&raw mut (*this).source_position_output_);
        shared_ptr_JSHeapBroker::dtor(&raw mut (*this).broker_);
        unique_ptr_i8_array::dtor(&raw mut (*this).debug_name_);
        ZoneWithName_compilation_zone::dtor(&raw mut (*this).compilation_zone_);
    }

    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        zone_stats: *mut ZoneStats,
        pipeline_kind: TurboshaftPipelineKind,
        isolate: *mut Isolate,
        info: *mut OptimizedCompilationInfo,
        assembler_options: *const AssemblerOptions,
        start_source_position: i32,
    ) {
        (*this).zone_stats_ = zone_stats;
        (*this).compilation_zone_ =
            ZoneWithName_compilation_zone::new(zone_stats, kCompilationZoneName.p() as *const i8, false);
        (*this).pipeline_kind_ = pipeline_kind;
        (*this).isolate_ = isolate;
        (*this).info_ = info;
        (*this).debug_name_ = if !(*this).info_.is_null() {
            OptimizedCompilationInfo::GetDebugName((*this).info_)
        } else {
            unique_ptr_i8_array::new_default_delete_i8_array_0()
        };
        (*this).broker_ = shared_ptr_JSHeapBroker::new();
        (*this).pipeline_statistics_ = std::ptr::null_mut::<TurbofanPipelineStatistics>();
        (*this).dependencies_ = std::ptr::null_mut::<CompilationDependencies>();
        (*this).start_source_position_ = start_source_position;
        (*this).assembler_options_ = *assembler_options;
        (*this).code_ = MaybeHandle_Code::new();
        string::ctor(&raw mut (*this).source_position_output_);
        (*this).runtime_call_stats_ = std::ptr::null_mut::<RuntimeCallStats>();
        (*this).linkage_ = std::ptr::null::<Linkage>();
        (*this).builtin_component_ = optional_BuiltinComponent::new();
        (*this).graph_component_ = optional_GraphComponent::new();
        (*this).codegen_component_ = optional_CodegenComponent::new();
        (*this).instruction_component_ = optional_InstructionComponent::new();
        (*this).register_component_ = optional_RegisterComponent::new();
        (*this).wasm_module_sig_ = std::ptr::null::<FunctionSig>();
        (*this).wasm_canonical_sig_ = std::ptr::null::<CanonicalSig>();
        (*this).wasm_module_ = std::ptr::null::<WasmModule>();
        (*this).wasm_instance_ = Handle_WasmTrustedInstanceData::new();
        (*this).wasm_shuffle_analyzer_ = std::ptr::null_mut::<WasmShuffleAnalyzer>();
        (*this).turbolev_graph_has_inlineable_wasm_calls_ = false;
        (*this).wasm_in_js_inlined_any_body_ = false;
        (*this).wasm_revec_analyzer_ = std::ptr::null_mut::<WasmRevecAnalyzer>();
        (*this).wasm_revec_percent_ = 0;
        if !info.is_null() {}
    }

    #[inline]
    pub unsafe fn InitializeBrokerAndDependencies(
        this: *mut Self,
        mut broker: shared_ptr_JSHeapBroker,
        dependencies: *mut CompilationDependencies,
    ) {
        let _broker = rt::guard(&raw mut broker);
        shared_ptr_JSHeapBroker::op_assign(&raw mut (*this).broker_, &raw mut broker);
        (*this).dependencies_ = dependencies;
    }

    #[inline]
    pub unsafe fn InitializeBuiltinComponent(
        this: *mut Self,
        mut call_descriptor: *const CallDescriptor,
        mut bytecode_handler_data: optional_BytecodeHandlerData,
    ) {
        optional_BuiltinComponent::emplace_a9ee(
            &raw mut (*this).builtin_component_,
            &raw mut call_descriptor,
            &raw mut bytecode_handler_data,
        );
    }

    #[inline]
    pub unsafe fn InitializeGraphComponent(
        this: *mut Self,
        source_positions: *mut SourcePositionTable,
        mut origin: Graph_Origin,
    ) {
        optional_GraphComponent::emplace_ZoneStats_ptr_ref_0(
            &raw mut (*this).graph_component_,
            &raw mut (*this).zone_stats_,
        );
        let zone: *mut ZoneWithName_graph_zone =
            &raw mut (*optional_GraphComponent::op_arrow(&raw mut (*this).graph_component_)).base.zone;
        (*optional_GraphComponent::op_arrow(&raw mut (*this).graph_component_)).graph =
            ZoneWithName_graph_zone::New_Graph_eed3(zone, zone, &raw mut origin);
        (*optional_GraphComponent::op_arrow(&raw mut (*this).graph_component_)).source_positions = source_positions;
        if !(*this).info_.is_null() && OptimizedCompilationInfo::trace_turbo_json((*this).info_) {
            (*optional_GraphComponent::op_arrow(&raw mut (*this).graph_component_)).node_origins =
                ZoneWithName_graph_zone::New_NodeOriginTable_10bd(zone, zone);
        }
    }

    #[inline]
    pub unsafe fn InitializeGraphComponentWithGraphZone(
        this: *mut Self,
        graph_zone: *mut ZoneWithName_graph_zone,
        source_positions: *mut SourcePositionTable,
        node_origins: *mut NodeOriginTable,
        mut origin: Graph_Origin,
    ) {
        optional_GraphComponent::emplace_ZoneWithName_graph_zone_0(&raw mut (*this).graph_component_, graph_zone);
        let zone: *mut ZoneWithName_graph_zone =
            &raw mut (*optional_GraphComponent::op_arrow(&raw mut (*this).graph_component_)).base.zone;
        (*optional_GraphComponent::op_arrow(&raw mut (*this).graph_component_)).graph =
            ZoneWithName_graph_zone::New_Graph_eed3(zone, zone, &raw mut origin);
        (*optional_GraphComponent::op_arrow(&raw mut (*this).graph_component_)).source_positions = source_positions;
        (*optional_GraphComponent::op_arrow(&raw mut (*this).graph_component_)).node_origins = node_origins;
        if (*optional_GraphComponent::op_arrow(&raw mut (*this).graph_component_)).node_origins.is_null()
            && !(*this).info_.is_null()
            && OptimizedCompilationInfo::trace_turbo_json((*this).info_)
        {
            (*optional_GraphComponent::op_arrow(&raw mut (*this).graph_component_)).node_origins =
                ZoneWithName_graph_zone::New_NodeOriginTable_10bd(zone, zone);
        }
    }

    #[inline]
    pub unsafe fn ClearGraphComponent(this: *mut Self) {
        __optional_destruct_base_GraphComponent_0::reset(
            &raw mut (*this).graph_component_.base.base.base.base.base.base,
        );
    }

    #[inline]
    pub unsafe fn InitializeCodegenComponent(
        this: *mut Self,
        mut osr_helper: shared_ptr_OsrHelper,
        jump_optimization_info: *mut JumpOptimizationInfo,
    ) {
        let _osr_helper = rt::guard(&raw mut osr_helper);
        optional_CodegenComponent::emplace_ZoneStats_ptr_ref_0(
            &raw mut (*this).codegen_component_,
            &raw mut (*this).zone_stats_,
        );
        shared_ptr_OsrHelper::op_assign(
            &raw mut (*optional_CodegenComponent::op_arrow(&raw mut (*this).codegen_component_)).osr_helper,
            &raw mut osr_helper,
        );
        (*optional_CodegenComponent::op_arrow(&raw mut (*this).codegen_component_)).jump_optimization_info =
            jump_optimization_info;
    }

    #[inline]
    pub unsafe fn ClearCodegenComponent(this: *mut Self) {
        __optional_destruct_base_CodegenComponent_0::reset(
            &raw mut (*this).codegen_component_.base.base.base.base.base.base,
        );
    }

    #[inline]
    pub unsafe fn InitializeCodeGenerator(this: *mut Self, mut linkage: *mut Linkage) {
        let cg: *mut CodegenComponent = optional_CodegenComponent::op_deref(&raw mut (*this).codegen_component_);
        let mut osr_helper = optional_OsrHelper::new();
        if (*cg).osr_helper.to_bool() {
            optional_OsrHelper::op_assign_OsrHelper_ref_0(&raw mut osr_helper, *(*cg).osr_helper.op_deref());
        }
        unique_ptr_CodeGenerator::op_assign(
            &raw mut (*cg).code_generator,
            &mut rt::scoped(make_unique_CodeGenerator_c725(
                &raw mut (*cg).base.zone,
                &raw mut (*cg).frame,
                &raw mut linkage,
                &mut Self::sequence(this),
                &raw mut (*this).info_,
                &raw const (*this).isolate_,
                &raw mut osr_helper,
                &raw mut (*this).start_source_position_,
                &raw mut (*cg).jump_optimization_info,
                &raw const (*this).assembler_options_,
                &mut OptimizedCompilationInfo::builtin((*this).info_),
                &raw mut (*cg).max_unoptimized_frame_height,
                &raw mut (*cg).max_pushed_argument_count,
                &mut if (*v8_flags.p()).trace_turbo_stack_accesses.to_bool() {
                    (*this).debug_name_.get()
                } else {
                    std::ptr::null_mut::<i8>()
                },
            ))
            .0,
        );
    }

    #[inline]
    pub unsafe fn InitializeInstructionComponent(this: *mut Self, call_descriptor: *const CallDescriptor) {
        optional_InstructionComponent::emplace_ZoneStats_ptr_0(
            &raw mut (*this).instruction_component_,
            &mut Self::zone_stats(this),
        );
        let zone: *mut ZoneWithName_instruction_zone =
            &raw mut (*optional_InstructionComponent::op_arrow(&raw mut (*this).instruction_component_)).base.zone;
        let mut instruction_blocks = InstructionSequence::InstructionBlocksFor(
            ZoneWithName_instruction_zone::to_Zone_ptr(zone),
            Self::graph(this),
        );
        (*optional_InstructionComponent::op_arrow(&raw mut (*this).instruction_component_)).sequence =
            ZoneWithName_instruction_zone::New_a9bc(zone, &mut Self::isolate(this), zone, &raw mut instruction_blocks);
        if !call_descriptor.is_null() && CallDescriptor::RequiresFrameAsIncoming(call_descriptor) {
            InstructionBlock::mark_needs_frame(*ZoneVector_InstructionBlock_ptr::op_index_const(
                InstructionSequence::instruction_blocks(
                    (*optional_InstructionComponent::op_arrow(&raw mut (*this).instruction_component_)).sequence,
                ),
                0,
            ));
        }
    }

    #[inline]
    pub unsafe fn InitializeInstructionComponentWithSequence(this: *mut Self, sequence: *mut InstructionSequence) {
        optional_InstructionComponent::emplace_ZoneStats_ptr_0(
            &raw mut (*this).instruction_component_,
            &mut Self::zone_stats(this),
        );
        (*optional_InstructionComponent::op_arrow(&raw mut (*this).instruction_component_)).sequence = sequence;
    }

    #[inline]
    pub unsafe fn ClearInstructionComponent(this: *mut Self) {
        __optional_destruct_base_InstructionComponent_0::reset(
            &raw mut (*this).instruction_component_.base.base.base.base.base.base,
        );
    }

    #[inline]
    pub unsafe fn ClearRegisterComponent(this: *mut Self) {
        __optional_destruct_base_RegisterComponent_0::reset(
            &raw mut (*this).register_component_.base.base.base.base.base.base,
        );
    }

    #[inline]
    pub unsafe fn ClearAllComponents(this: *mut Self) {
        __optional_destruct_base_RegisterComponent_0::reset(
            &raw mut (*this).register_component_.base.base.base.base.base.base,
        );
        __optional_destruct_base_InstructionComponent_0::reset(
            &raw mut (*this).instruction_component_.base.base.base.base.base.base,
        );
        __optional_destruct_base_CodegenComponent_0::reset(
            &raw mut (*this).codegen_component_.base.base.base.base.base.base,
        );
        __optional_destruct_base_GraphComponent_0::reset(
            &raw mut (*this).graph_component_.base.base.base.base.base.base,
        );
        __optional_destruct_base_BuiltinComponent_1::reset(
            &raw mut (*this).builtin_component_.base.base.base.base.base.base,
        );
    }

    #[inline]
    pub unsafe fn zone_stats(this: *const Self) -> *mut ZoneStats { (*this).zone_stats_ }

    #[inline]
    pub unsafe fn pipeline_kind(this: *const Self) -> TurboshaftPipelineKind { (*this).pipeline_kind_ }

    #[inline]
    pub unsafe fn isolate(this: *const Self) -> *mut Isolate { (*this).isolate_ }

    #[inline]
    pub unsafe fn info(this: *const Self) -> *mut OptimizedCompilationInfo { (*this).info_ }

    #[inline]
    pub unsafe fn broker(this: *const Self) -> *mut JSHeapBroker { (*this).broker_.get() }

    #[inline]
    pub unsafe fn depedencies(this: *const Self) -> *mut CompilationDependencies { (*this).dependencies_ }

    #[inline]
    pub unsafe fn assembler_options(this: *const Self) -> *const AssemblerOptions {
        &raw const (*this).assembler_options_
    }

    #[inline]
    pub unsafe fn jump_optimization_info(this: *mut Self) -> *mut JumpOptimizationInfo {
        if !__optional_storage_base_CodegenComponent::has_value(
            &raw const (*this).codegen_component_.base.base.base.base.base,
        ) {
            return std::ptr::null_mut::<JumpOptimizationInfo>();
        }
        (*optional_CodegenComponent::op_arrow(&raw mut (*this).codegen_component_)).jump_optimization_info
    }

    #[inline]
    pub unsafe fn builtin_call_descriptor(this: *const Self) -> *const CallDescriptor {
        (*optional_BuiltinComponent::op_arrow_const(&raw const (*this).builtin_component_)).call_descriptor
    }

    #[cfg(feature = "builtins")]
    #[inline]
    pub unsafe fn bytecode_handler_data(this: *mut Self) -> *mut optional_BytecodeHandlerData {
        &raw mut (*optional_BuiltinComponent::op_arrow(&raw mut (*this).builtin_component_)).bytecode_handler_data
    }

    #[inline]
    pub unsafe fn has_graph(this: *const Self) -> bool {
        __optional_storage_base_GraphComponent::has_value(&raw const (*this).graph_component_.base.base.base.base.base)
    }

    #[inline]
    pub unsafe fn graph_zone(this: *mut Self) -> *mut ZoneWithName_graph_zone {
        &raw mut (*optional_GraphComponent::op_arrow(&raw mut (*this).graph_component_)).base.zone
    }

    #[inline]
    pub unsafe fn graph(this: *const Self) -> *mut Graph {
        (*optional_GraphComponent::op_arrow_const(&raw const (*this).graph_component_)).graph
    }

    #[inline]
    pub unsafe fn source_positions(this: *const Self) -> *mut SourcePositionTable {
        (*optional_GraphComponent::op_arrow_const(&raw const (*this).graph_component_)).source_positions
    }

    #[inline]
    pub unsafe fn node_origins(this: *const Self) -> *mut NodeOriginTable {
        if !__optional_storage_base_GraphComponent::has_value(
            &raw const (*this).graph_component_.base.base.base.base.base,
        ) {
            return std::ptr::null_mut::<NodeOriginTable>();
        }
        (*optional_GraphComponent::op_arrow_const(&raw const (*this).graph_component_)).node_origins
    }

    #[inline]
    pub unsafe fn register_allocation_data(this: *const Self) -> *mut RegisterAllocationData {
        (*optional_RegisterComponent::op_arrow_const(&raw const (*this).register_component_)).allocation_data
    }

    #[inline]
    pub unsafe fn code_generator(this: *const Self) -> *mut CodeGenerator {
        (*optional_CodegenComponent::op_arrow_const(&raw const (*this).codegen_component_)).code_generator.get()
    }

    #[inline]
    pub unsafe fn set_code(this: *mut Self, code: MaybeHandle_Code) { (*this).code_ = code; }

    #[inline]
    pub unsafe fn code(this: *const Self) -> MaybeHandle_Code { (*this).code_ }

    #[inline]
    pub unsafe fn sequence(this: *const Self) -> *mut InstructionSequence {
        (*optional_InstructionComponent::op_arrow_const(&raw const (*this).instruction_component_)).sequence
    }

    #[inline]
    pub unsafe fn frame(this: *const Self) -> *mut Frame {
        (*optional_CodegenComponent::op_arrow_const(&raw const (*this).codegen_component_)).frame
    }

    #[inline]
    pub unsafe fn max_unoptimized_frame_height(this: *mut Self) -> *mut usize {
        &raw mut (*optional_CodegenComponent::op_arrow(&raw mut (*this).codegen_component_))
            .max_unoptimized_frame_height
    }

    #[inline]
    pub unsafe fn max_pushed_argument_count(this: *mut Self) -> *mut usize {
        &raw mut (*optional_CodegenComponent::op_arrow(&raw mut (*this).codegen_component_)).max_pushed_argument_count
    }

    #[inline]
    pub unsafe fn set_runtime_call_stats(this: *mut Self, stats: *mut RuntimeCallStats) {
        (*this).runtime_call_stats_ = stats;
    }

    // The {compilation_zone} outlives the entire compilation pipeline. It is
    // shared between all phases (including code gen where the graph zone is gone
    // already).
    #[inline]
    pub unsafe fn compilation_zone(this: *mut Self) -> *mut ZoneWithName_compilation_zone {
        &raw mut (*this).compilation_zone_
    }

    #[inline]
    pub unsafe fn pipeline_statistics(this: *const Self) -> *mut TurbofanPipelineStatistics {
        (*this).pipeline_statistics_
    }

    #[inline]
    pub unsafe fn set_pipeline_statistics(this: *mut Self, pipeline_statistics: *mut TurbofanPipelineStatistics) {
        (*this).pipeline_statistics_ = pipeline_statistics;
    }

    #[inline]
    pub unsafe fn linkage(this: *const Self) -> *const Linkage { (*this).linkage_ }

    #[inline]
    pub unsafe fn set_linkage(this: *mut Self, linkage: *const Linkage) { (*this).linkage_ = linkage; }

    // Module-specific signature: type indices are only valid in the WasmModule*
    // they belong to.
    #[inline]
    pub unsafe fn wasm_module_sig(this: *const Self) -> *const FunctionSig { (*this).wasm_module_sig_ }

    #[inline]
    pub unsafe fn wasm_module(this: *const Self) -> *const WasmModule { (*this).wasm_module_ }

    // The Wasm instance data is only set during Wasm-in-JS inlining in the JS
    // pipeline. In the Wasm pipeline, it is always null.
    #[inline]
    pub unsafe fn wasm_instance(this: *const Self) -> Handle_WasmTrustedInstanceData { (*this).wasm_instance_ }

    #[inline]
    pub unsafe fn TrySetWasmInstanceForInlining(
        this: *mut Self,
        module: *const WasmModule,
        instance: Handle_WasmTrustedInstanceData,
    ) -> bool {
        // We should only ever inline functions from one Wasm instance (and thus
        // one Wasm module) in a single JS compilation job.
        if (*this).wasm_instance_.base.is_null() {
            (*this).wasm_module_ = module;
            (*this).wasm_instance_ = instance;
            return true;
        } else if (*this).wasm_instance_.base.address() == instance.base.address() {
            return true;
        }
        false
    }

    #[inline]
    pub unsafe fn SetIsWasmFunction(this: *mut Self, module: *const WasmModule, sig: *const FunctionSig) {
        (*this).wasm_module_ = module;
        (*this).wasm_module_sig_ = sig;
    }

    #[inline]
    pub unsafe fn SetIsWasmWrapper(this: *mut Self, sig: *const CanonicalSig) { (*this).wasm_canonical_sig_ = sig; }

    #[inline]
    pub unsafe fn wasm_revec_analyzer(this: *const Self) -> *mut WasmRevecAnalyzer { (*this).wasm_revec_analyzer_ }

    #[inline]
    pub unsafe fn set_wasm_revec_analyzer(this: *mut Self, wasm_revec_analyzer: *mut WasmRevecAnalyzer) {
        (*this).wasm_revec_analyzer_ = wasm_revec_analyzer;
    }

    #[inline]
    pub unsafe fn clear_wasm_revec_analyzer(this: *mut Self) {
        (*this).wasm_revec_analyzer_ = std::ptr::null_mut::<WasmRevecAnalyzer>();
    }

    // Percentage (0-100) of this function's SIMD128 operations combined into
    // SIMD256. 0 means revec was not performed. Recorded to the
    // V8.WasmRevecConversionPercent histogram after code generation.
    #[inline]
    pub unsafe fn wasm_revec_percent(this: *const Self) -> i32 { (*this).wasm_revec_percent_ }

    #[inline]
    pub unsafe fn set_wasm_revec_percent(this: *mut Self, percent: i32) { (*this).wasm_revec_percent_ = percent; }

    #[inline]
    pub unsafe fn wasm_shuffle_analyzer(this: *const Self) -> *mut WasmShuffleAnalyzer {
        (*this).wasm_shuffle_analyzer_
    }

    #[inline]
    pub unsafe fn has_wasm_shuffle_analyzer(this: *const Self) -> bool { !(*this).wasm_shuffle_analyzer_.is_null() }

    #[inline]
    pub unsafe fn set_wasm_shuffle_analyzer(this: *mut Self, wasm_shuffle_analyzer: *mut WasmShuffleAnalyzer) {
        (*this).wasm_shuffle_analyzer_ = wasm_shuffle_analyzer;
    }

    #[inline]
    pub unsafe fn clear_wasm_shuffle_analyzer(this: *mut Self) {
        (*this).wasm_shuffle_analyzer_ = std::ptr::null_mut::<WasmShuffleAnalyzer>();
    }

    #[inline]
    pub unsafe fn turbolev_graph_has_inlineable_wasm_calls(this: *const Self) -> bool {
        (*this).turbolev_graph_has_inlineable_wasm_calls_
    }

    #[inline]
    pub unsafe fn set_turbolev_graph_has_inlineable_wasm_calls(this: *mut Self) {
        (*this).turbolev_graph_has_inlineable_wasm_calls_ = true;
    }

    #[inline]
    pub unsafe fn wasm_in_js_inlined_any_body(this: *const Self) -> bool { (*this).wasm_in_js_inlined_any_body_ }

    #[inline]
    pub unsafe fn set_wasm_in_js_inlined_any_body(this: *mut Self) { (*this).wasm_in_js_inlined_any_body_ = true; }

    #[inline]
    pub unsafe fn is_wasm(this: *const Self) -> bool {
        Self::pipeline_kind(this) == turboshaft_pipeline_kind::kWasm
            || Self::pipeline_kind(this) == turboshaft_pipeline_kind::kJSToWasm
    }

    #[inline]
    pub unsafe fn InitializeFrameData(this: *mut Self, call_descriptor: *mut CallDescriptor) {
        let mut fixed_frame_size: i32 = 0;
        if !call_descriptor.is_null() {
            fixed_frame_size = CallDescriptor::CalculateFixedFrameSize(
                call_descriptor,
                OptimizedCompilationInfo::code_kind(Self::info(this)),
            );
        }
        (*optional_CodegenComponent::op_arrow(&raw mut (*this).codegen_component_)).frame =
            ZoneWithName_codegen_zone::New_Frame_i32_ref_cdf9(
                &raw mut (*optional_CodegenComponent::op_arrow(&raw mut (*this).codegen_component_)).base.zone,
                &raw mut fixed_frame_size,
                &raw mut (*optional_CodegenComponent::op_arrow(&raw mut (*this).codegen_component_)).base.zone,
            );
        if (*optional_CodegenComponent::op_arrow(&raw mut (*this).codegen_component_)).osr_helper.to_bool() {
            OsrHelper::SetupFrame(
                (*optional_CodegenComponent::op_arrow(&raw mut (*this).codegen_component_)).osr_helper.op_arrow(),
                (*optional_CodegenComponent::op_arrow(&raw mut (*this).codegen_component_)).frame,
            );
        }
    }

    #[inline]
    pub unsafe fn source_position_output(ret: *mut string, this: *const Self) {
        string::__Cr_ctor_string_ref_366d5(ret, &raw const (*this).source_position_output_);
    }

    #[inline]
    pub unsafe fn graph_has_special_rpo(this: *const Self) -> bool {
        (*optional_GraphComponent::op_arrow_const(&raw const (*this).graph_component_)).graph_has_special_rpo
    }

    #[inline]
    pub unsafe fn set_graph_has_special_rpo(this: *mut Self) {
        (*optional_GraphComponent::op_arrow(&raw mut (*this).graph_component_)).graph_has_special_rpo = true;
    }

    #[inline]
    pub unsafe fn graph_has_lowered_fast_api_calls(this: *const Self) -> bool {
        (*optional_GraphComponent::op_arrow_const(&raw const (*this).graph_component_)).graph_has_lowered_fast_api_calls
    }

    #[inline]
    pub unsafe fn set_graph_has_lowered_fast_api_calls(this: *mut Self) {
        (*optional_GraphComponent::op_arrow(&raw mut (*this).graph_component_)).graph_has_lowered_fast_api_calls = true;
    }
}
