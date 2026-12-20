// Copyright 2024 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/pipeline-data-inl.h

use crate::include::v8_maybe::{Maybe, Nothing_OuterContext, v8_Just_T_148_b0ff5};
use crate::lib::__memory::shared_ptr::shared_ptr;
use crate::lib::__memory::unique_ptr::{unique_ptr_PipelineData, unique_ptr_i8_array};
use crate::lib::string::string;
use crate::src::base::flags::Flags;
use crate::src::builtins::profile_data_reader::ProfileDataFromFile;
use crate::src::codegen::assembler::{AssemblerOptions, JumpOptimizationInfo};
use crate::src::codegen::machine_type::MachineType;
use crate::src::codegen::optimized_compilation_info::OptimizedCompilationInfo;
use crate::src::common::globals::kNoSourcePosition;
use crate::src::compiler::backend::code_generator::{CodeGenerator, CodeGenerator_vtable};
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
use crate::src::compiler::phase::{kCodegenZoneName, kGraphZoneName, kInstructionZoneName, kRegisterAllocationZoneName};
use crate::src::compiler::pipeline_statistics::{PhaseScope, TurbofanPipelineStatistics};
use crate::src::compiler::schedule::Schedule;
use crate::src::compiler::simplified_operator::SimplifiedOperatorBuilder;
use crate::src::compiler::turbofan_graph::TFGraph;
use crate::src::compiler::turbofan_typer::{Typer, Typer_Flag};
use crate::src::compiler::turboshaft::zone_with_name::ZoneWithName;
use crate::src::compiler::zone_stats::{ZoneStats, ZoneStats_Scope};
use crate::src::copies::lib::__memory::shared_ptr::make_shared_OsrHelper_d9a6;
use crate::src::diagnostics::code_tracer::CodeTracer;
use crate::src::execution::isolate::Isolate;
use crate::src::flags::flags::v8_flags;
use crate::src::handles::handles::{DirectHandle, internal_direct_handle_T_Isolate_ptr_140_6c2a3};
use crate::src::handles::maybe_handles::MaybeHandle;
use crate::src::logging::runtime_call_stats::RuntimeCallStats;
use crate::src::objects::code::Code;
use crate::src::objects::contexts::{Context, NativeContext};
use crate::src::objects::heap_object::IsNativeContext_Tagged_HeapObject;
use crate::src::objects::js_function::JSFunction;
use crate::src::wasm::wasm_code_manager::NativeModule;
use crate::src::wasm::wasm_engine::{GetWasmEngine, WasmEngine};
use crate::src::zone::accounting_allocator::AccountingAllocator;
use crate::src::zone::zone::Zone;

#[inline]
pub unsafe fn GetModuleOrScriptContext(
    info: *mut OptimizedCompilationInfo,
    isolate: *mut Isolate,
) -> Maybe<OuterContext> {
    if OptimizedCompilationInfo::closure(info).base.is_null() {
        return Nothing_OuterContext();
    }
    let mut current =
        JSFunction::context(OptimizedCompilationInfo::closure(info).internal_op_arrow_const_e867b().op_arrow());
    let mut distance: usize = 0;
    while !IsNativeContext_Tagged_HeapObject(current.base) {
        if Context::IsModuleContext(current.op_arrow()) || Context::IsScriptContext(current.op_arrow()) {
            return v8_Just_T_148_b0ff5::<OuterContext>(OuterContext::new_Handle_Context(
                OptimizedCompilationInfo::CanonicalHandle::<Context>(info, current, isolate),
                distance,
            ));
        }
        current = Context::previous(current.op_arrow());
        distance = distance.wrapping_add(1);
    }
    Nothing_OuterContext()
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TFPipelineData {
    pub isolate_: *mut Isolate,
    /// The wasm module to be used for inlining wasm functions into JS.
    /// The first module wins and inlining of different modules into the same
    /// JS function is not supported. This is necessary because the wasm
    /// instructions use module-specific (non-canonicalized) type indices.
    /// TODO(353475584): Long-term we might want to lift this restriction, i.e.,
    /// support inlining Wasm functions from different Wasm modules in the
    /// Turboshaft implementation to avoid a surprising performance cliff.
    pub wasm_native_module_for_inlining_: *const NativeModule,
    pub allocator_: *mut AccountingAllocator,
    pub info_: *mut OptimizedCompilationInfo,
    pub debug_name_: unique_ptr_i8_array,
    pub may_have_unverifiable_graph_: bool,
    pub zone_stats_: *mut ZoneStats,
    pub pipeline_statistics_: *mut TurbofanPipelineStatistics,
    pub verify_graph_: bool,
    pub start_source_position_: i32,
    pub osr_helper_: shared_ptr<OsrHelper, *mut OsrHelper>,
    pub code_: MaybeHandle<Code>,
    pub code_generator_: *mut CodeGenerator,
    pub typer_: *mut Typer,
    pub typer_flags_: Flags<u8, u8>,
    /// All objects in the following group of fields are allocated in graph_zone_.
    /// They are all set to nullptr when the graph_zone_ is destroyed.
    pub graph_zone_: ZoneWithName,
    pub graph_: *mut TFGraph,
    pub source_positions_: *mut SourcePositionTable,
    pub node_origins_: *mut NodeOriginTable,
    pub simplified_: *mut SimplifiedOperatorBuilder,
    pub machine_: *mut MachineOperatorBuilder,
    pub common_: *mut CommonOperatorBuilder,
    pub javascript_: *mut JSOperatorBuilder,
    pub jsgraph_: *mut JSGraph,
    pub mcgraph_: *mut MachineGraph,
    pub schedule_: *mut Schedule,
    pub observe_node_manager_: *mut ObserveNodeManager,
    pub ts_data_: unique_ptr_PipelineData,
    /// All objects in the following group of fields are allocated in
    /// instruction_zone_. They are all set to nullptr when the instruction_zone_
    /// is destroyed.
    pub instruction_zone_scope_: ZoneStats_Scope,
    pub instruction_zone_: *mut Zone,
    pub sequence_: *mut InstructionSequence,
    /// All objects in the following group of fields are allocated in
    /// codegen_zone_. They are all set to nullptr when the codegen_zone_
    /// is destroyed.
    pub codegen_zone_scope_: ZoneStats_Scope,
    pub codegen_zone_: *mut Zone,
    pub dependencies_: *mut CompilationDependencies,
    pub broker_: shared_ptr<JSHeapBroker, *mut JSHeapBroker>,
    pub frame_: *mut Frame,
    /// All objects in the following group of fields are allocated in
    /// register_allocation_zone_. They are all set to nullptr when the zone is
    /// destroyed.
    pub register_allocation_zone_scope_: ZoneStats_Scope,
    pub register_allocation_zone_: *mut Zone,
    pub register_allocation_data_: *mut RegisterAllocationData,
    /// Source position output for --trace-turbo.
    pub source_position_output_: string,
    pub jump_optimization_info_: *mut JumpOptimizationInfo,
    pub assembler_options_: AssemblerOptions,
    pub specialization_context_: Maybe<OuterContext>,
    /// The maximal combined height of all inlined frames in their unoptimized
    /// state, and the maximal number of arguments pushed during function calls.
    /// Calculated during instruction selection, applied during code generation.
    pub max_unoptimized_frame_height_: usize,
    pub max_pushed_argument_count_: usize,
    pub runtime_call_stats_: *mut RuntimeCallStats,
    pub profile_data_: *const ProfileDataFromFile,
}

impl rt::Destroy for TFPipelineData {
    #[inline(always)]
    unsafe fn destroy(this: *mut TFPipelineData) { TFPipelineData::dtor(this) }
}

impl TFPipelineData {
    /// For main entry point.
    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        zone_stats: *mut ZoneStats,
        isolate: *mut Isolate,
        info: *mut OptimizedCompilationInfo,
        pipeline_statistics: *mut TurbofanPipelineStatistics,
    ) {
        (*this).isolate_ = isolate;
        (*this).wasm_native_module_for_inlining_ = std::ptr::null::<NativeModule>();
        (*this).allocator_ = Isolate::allocator(isolate);
        (*this).info_ = info;
        (*this).debug_name_ = OptimizedCompilationInfo::GetDebugName((*this).info_);
        (*this).may_have_unverifiable_graph_ = (*v8_flags.p()).turboshaft.to_bool();
        (*this).zone_stats_ = zone_stats;
        (*this).pipeline_statistics_ = pipeline_statistics;
        (*this).verify_graph_ = false;
        (*this).start_source_position_ = kNoSourcePosition;
        (*this).osr_helper_ = shared_ptr::<OsrHelper, *mut OsrHelper>::__Cr_new_2f63b();
        (*this).code_ = MaybeHandle::<Code>::new();
        (*this).code_generator_ = std::ptr::null_mut::<CodeGenerator>();
        (*this).typer_ = std::ptr::null_mut::<Typer>();
        (*this).typer_flags_ = Flags::<u8, u8>::base_new_T_a7beb(Typer::kNoFlags);
        (*this).graph_zone_ = ZoneWithName::new((*this).zone_stats_, kGraphZoneName.p() as *const i8, false);
        (*this).graph_ = std::ptr::null_mut::<TFGraph>();
        (*this).source_positions_ = std::ptr::null_mut::<SourcePositionTable>();
        (*this).node_origins_ = std::ptr::null_mut::<NodeOriginTable>();
        (*this).simplified_ = std::ptr::null_mut::<SimplifiedOperatorBuilder>();
        (*this).machine_ = std::ptr::null_mut::<MachineOperatorBuilder>();
        (*this).common_ = std::ptr::null_mut::<CommonOperatorBuilder>();
        (*this).javascript_ = std::ptr::null_mut::<JSOperatorBuilder>();
        (*this).jsgraph_ = std::ptr::null_mut::<JSGraph>();
        (*this).mcgraph_ = std::ptr::null_mut::<MachineGraph>();
        (*this).schedule_ = std::ptr::null_mut::<Schedule>();
        (*this).observe_node_manager_ = std::ptr::null_mut::<ObserveNodeManager>();
        (*this).ts_data_ = unique_ptr_PipelineData::new_157();
        (*this).instruction_zone_scope_ =
            ZoneStats_Scope::new((*this).zone_stats_, kInstructionZoneName.p() as *const i8, false);
        (*this).instruction_zone_ = ZoneStats_Scope::zone(&raw mut (*this).instruction_zone_scope_);
        (*this).sequence_ = std::ptr::null_mut::<InstructionSequence>();
        (*this).codegen_zone_scope_ =
            ZoneStats_Scope::new((*this).zone_stats_, kCodegenZoneName.p() as *const i8, false);
        (*this).codegen_zone_ = ZoneStats_Scope::zone(&raw mut (*this).codegen_zone_scope_);
        (*this).dependencies_ = std::ptr::null_mut::<CompilationDependencies>();
        let p_1 = rt::operator_new(size_of::<JSHeapBroker>()) as *mut JSHeapBroker;
        JSHeapBroker::ctor_bool(
            p_1,
            (*this).isolate_,
            OptimizedCompilationInfo::zone((*this).info_),
            OptimizedCompilationInfo::trace_heap_broker((*this).info_),
            OptimizedCompilationInfo::code_kind(info),
        );
        (*this).broker_ = shared_ptr::<JSHeapBroker, *mut JSHeapBroker>::new_JSHeapBroker_0(p_1);
        (*this).frame_ = std::ptr::null_mut::<Frame>();
        (*this).register_allocation_zone_scope_ =
            ZoneStats_Scope::new((*this).zone_stats_, kRegisterAllocationZoneName.p() as *const i8, false);
        (*this).register_allocation_zone_ = ZoneStats_Scope::zone(&raw mut (*this).register_allocation_zone_scope_);
        (*this).register_allocation_data_ = std::ptr::null_mut::<RegisterAllocationData>();
        string::ctor(&raw mut (*this).source_position_output_);
        (*this).jump_optimization_info_ = std::ptr::null_mut::<JumpOptimizationInfo>();
        (*this).assembler_options_ = AssemblerOptions::Default_(isolate);
        (*this).specialization_context_ = Nothing_OuterContext();
        (*this).max_unoptimized_frame_height_ = 0;
        (*this).max_pushed_argument_count_ = 0;
        (*this).runtime_call_stats_ = std::ptr::null_mut::<RuntimeCallStats>();
        (*this).profile_data_ = std::ptr::null::<ProfileDataFromFile>();
        let _scope = rt::scoped(PhaseScope::new(pipeline_statistics, c"V8.TFInitPipelineData".as_ptr()));
        (*this).graph_ = Zone::New_TFGraph(
            ZoneWithName::op_arrow(&raw mut (*this).graph_zone_),
            ZoneWithName::to_Zone_ptr(&raw mut (*this).graph_zone_),
        );
        (*this).source_positions_ =
            Zone::New_SourcePositionTable(ZoneWithName::op_arrow(&raw mut (*this).graph_zone_), (*this).graph_);
        (*this).node_origins_ = if OptimizedCompilationInfo::trace_turbo_json(info) {
            Zone::New_NodeOriginTable_TFGraph_ptr(ZoneWithName::op_arrow(&raw mut (*this).graph_zone_), (*this).graph_)
        } else {
            std::ptr::null_mut::<NodeOriginTable>()
        };
        (*this).simplified_ = Zone::New_SimplifiedOperatorBuilder(
            ZoneWithName::op_arrow(&raw mut (*this).graph_zone_),
            ZoneWithName::to_Zone_ptr(&raw mut (*this).graph_zone_),
        );
        let this_2 = ZoneWithName::op_arrow(&raw mut (*this).graph_zone_);
        let a_3 = InstructionSelector::SupportedMachineOperatorFlags();
        let a_4 = InstructionSelector::AlignmentRequirements();
        (*this).machine_ = Zone::New_MachineOperatorBuilder(
            this_2,
            ZoneWithName::to_Zone_ptr(&raw mut (*this).graph_zone_),
            MachineType::PointerRepresentation(),
            a_3,
            a_4,
        );
        (*this).common_ = Zone::New_CommonOperatorBuilder(
            ZoneWithName::op_arrow(&raw mut (*this).graph_zone_),
            ZoneWithName::to_Zone_ptr(&raw mut (*this).graph_zone_),
        );
        (*this).javascript_ = Zone::New_JSOperatorBuilder(
            ZoneWithName::op_arrow(&raw mut (*this).graph_zone_),
            ZoneWithName::to_Zone_ptr(&raw mut (*this).graph_zone_),
        );
        (*this).jsgraph_ = Zone::New_JSGraph(
            ZoneWithName::op_arrow(&raw mut (*this).graph_zone_),
            (*this).isolate_,
            (*this).graph_,
            (*this).common_,
            (*this).javascript_,
            (*this).simplified_,
            (*this).machine_,
        );
        (*this).observe_node_manager_ = if !OptimizedCompilationInfo::node_observer(info).is_null() {
            Zone::New_ObserveNodeManager(
                ZoneWithName::op_arrow(&raw mut (*this).graph_zone_),
                ZoneWithName::to_Zone_ptr(&raw mut (*this).graph_zone_),
            )
        } else {
            std::ptr::null_mut::<ObserveNodeManager>()
        };
        (*this).dependencies_ = Zone::New_CompilationDependencies(
            OptimizedCompilationInfo::zone((*this).info_),
            (*this).broker_.get(),
            OptimizedCompilationInfo::zone((*this).info_),
        );
    }

    /// For WebAssembly compile entry point.
    #[inline]
    pub unsafe fn ctor_WasmEngine_ptr(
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
        (*this).isolate_ = std::ptr::null_mut::<Isolate>();
        (*this).wasm_native_module_for_inlining_ = std::ptr::null::<NativeModule>();
        (*this).allocator_ = WasmEngine::allocator(wasm_engine);
        (*this).info_ = info;
        (*this).debug_name_ = OptimizedCompilationInfo::GetDebugName((*this).info_);
        (*this).may_have_unverifiable_graph_ = true;
        (*this).zone_stats_ = zone_stats;
        (*this).pipeline_statistics_ = pipeline_statistics;
        (*this).verify_graph_ = false;
        (*this).start_source_position_ = kNoSourcePosition;
        (*this).osr_helper_ = shared_ptr::<OsrHelper, *mut OsrHelper>::__Cr_new_2f63b();
        (*this).code_ = MaybeHandle::<Code>::new();
        (*this).code_generator_ = std::ptr::null_mut::<CodeGenerator>();
        (*this).typer_ = std::ptr::null_mut::<Typer>();
        (*this).typer_flags_ = Flags::<u8, u8>::base_new_T_a7beb(Typer::kNoFlags);
        (*this).graph_zone_ = ZoneWithName::new((*this).zone_stats_, kGraphZoneName.p() as *const i8, false);
        (*this).graph_ = MachineGraph::graph(mcgraph);
        (*this).source_positions_ = source_positions;
        (*this).node_origins_ = node_origins;
        (*this).simplified_ = std::ptr::null_mut::<SimplifiedOperatorBuilder>();
        (*this).machine_ = MachineGraph::machine(mcgraph);
        (*this).common_ = MachineGraph::common(mcgraph);
        (*this).javascript_ = std::ptr::null_mut::<JSOperatorBuilder>();
        (*this).jsgraph_ = std::ptr::null_mut::<JSGraph>();
        (*this).mcgraph_ = mcgraph;
        (*this).schedule_ = std::ptr::null_mut::<Schedule>();
        (*this).observe_node_manager_ = std::ptr::null_mut::<ObserveNodeManager>();
        (*this).ts_data_ = unique_ptr_PipelineData::new_157();
        (*this).instruction_zone_scope_ =
            ZoneStats_Scope::new((*this).zone_stats_, kInstructionZoneName.p() as *const i8, false);
        (*this).instruction_zone_ = ZoneStats_Scope::zone(&raw mut (*this).instruction_zone_scope_);
        (*this).sequence_ = std::ptr::null_mut::<InstructionSequence>();
        (*this).codegen_zone_scope_ =
            ZoneStats_Scope::new((*this).zone_stats_, kCodegenZoneName.p() as *const i8, false);
        (*this).codegen_zone_ = ZoneStats_Scope::zone(&raw mut (*this).codegen_zone_scope_);
        (*this).dependencies_ = std::ptr::null_mut::<CompilationDependencies>();
        (*this).broker_ = shared_ptr::<JSHeapBroker, *mut JSHeapBroker>::__Cr_new_2f63b();
        (*this).frame_ = std::ptr::null_mut::<Frame>();
        (*this).register_allocation_zone_scope_ =
            ZoneStats_Scope::new((*this).zone_stats_, kRegisterAllocationZoneName.p() as *const i8, false);
        (*this).register_allocation_zone_ = ZoneStats_Scope::zone(&raw mut (*this).register_allocation_zone_scope_);
        (*this).register_allocation_data_ = std::ptr::null_mut::<RegisterAllocationData>();
        string::ctor(&raw mut (*this).source_position_output_);
        (*this).jump_optimization_info_ = std::ptr::null_mut::<JumpOptimizationInfo>();
        (*this).assembler_options_ = *assembler_options;
        (*this).specialization_context_ = Nothing_OuterContext();
        (*this).max_unoptimized_frame_height_ = 0;
        (*this).max_pushed_argument_count_ = 0;
        (*this).runtime_call_stats_ = std::ptr::null_mut::<RuntimeCallStats>();
        (*this).profile_data_ = std::ptr::null::<ProfileDataFromFile>();
        (*this).simplified_ = Zone::New_SimplifiedOperatorBuilder(
            ZoneWithName::op_arrow(&raw mut (*this).graph_zone_),
            ZoneWithName::to_Zone_ptr(&raw mut (*this).graph_zone_),
        );
        (*this).javascript_ = Zone::New_JSOperatorBuilder(
            ZoneWithName::op_arrow(&raw mut (*this).graph_zone_),
            ZoneWithName::to_Zone_ptr(&raw mut (*this).graph_zone_),
        );
        (*this).jsgraph_ = Zone::New_JSGraph(
            ZoneWithName::op_arrow(&raw mut (*this).graph_zone_),
            (*this).isolate_,
            (*this).graph_,
            (*this).common_,
            (*this).javascript_,
            (*this).simplified_,
            (*this).machine_,
        );
    }

    /// For CodeStubAssembler and machine graph testing entry point.
    #[inline]
    pub unsafe fn ctor_OptimizedCompilationInfo_ptr(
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
        (*this).isolate_ = isolate;
        (*this).wasm_native_module_for_inlining_ = std::ptr::null::<NativeModule>();
        (*this).allocator_ = allocator;
        (*this).info_ = info;
        (*this).debug_name_ = OptimizedCompilationInfo::GetDebugName((*this).info_);
        (*this).may_have_unverifiable_graph_ = true;
        (*this).zone_stats_ = zone_stats;
        (*this).pipeline_statistics_ = std::ptr::null_mut::<TurbofanPipelineStatistics>();
        (*this).verify_graph_ = false;
        (*this).start_source_position_ = kNoSourcePosition;
        (*this).osr_helper_ = shared_ptr::<OsrHelper, *mut OsrHelper>::__Cr_new_2f63b();
        (*this).code_ = MaybeHandle::<Code>::new();
        (*this).code_generator_ = std::ptr::null_mut::<CodeGenerator>();
        (*this).typer_ = std::ptr::null_mut::<Typer>();
        (*this).typer_flags_ = Flags::<u8, u8>::base_new_T_a7beb(Typer::kNoFlags);
        (*this).graph_zone_ = ZoneWithName::new((*this).zone_stats_, kGraphZoneName.p() as *const i8, false);
        (*this).graph_ = graph;
        (*this).source_positions_ = source_positions;
        (*this).node_origins_ = node_origins;
        (*this).simplified_ = std::ptr::null_mut::<SimplifiedOperatorBuilder>();
        (*this).machine_ = std::ptr::null_mut::<MachineOperatorBuilder>();
        (*this).common_ = std::ptr::null_mut::<CommonOperatorBuilder>();
        (*this).javascript_ = std::ptr::null_mut::<JSOperatorBuilder>();
        (*this).jsgraph_ = std::ptr::null_mut::<JSGraph>();
        (*this).mcgraph_ = std::ptr::null_mut::<MachineGraph>();
        (*this).schedule_ = schedule;
        (*this).observe_node_manager_ = std::ptr::null_mut::<ObserveNodeManager>();
        (*this).ts_data_ = unique_ptr_PipelineData::new_157();
        (*this).instruction_zone_scope_ =
            ZoneStats_Scope::new((*this).zone_stats_, kInstructionZoneName.p() as *const i8, false);
        (*this).instruction_zone_ = ZoneStats_Scope::zone(&raw mut (*this).instruction_zone_scope_);
        (*this).sequence_ = std::ptr::null_mut::<InstructionSequence>();
        (*this).codegen_zone_scope_ =
            ZoneStats_Scope::new((*this).zone_stats_, kCodegenZoneName.p() as *const i8, false);
        (*this).codegen_zone_ = ZoneStats_Scope::zone(&raw mut (*this).codegen_zone_scope_);
        (*this).dependencies_ = std::ptr::null_mut::<CompilationDependencies>();
        (*this).broker_ = shared_ptr::<JSHeapBroker, *mut JSHeapBroker>::__Cr_new_2f63b();
        (*this).frame_ = std::ptr::null_mut::<Frame>();
        (*this).register_allocation_zone_scope_ =
            ZoneStats_Scope::new((*this).zone_stats_, kRegisterAllocationZoneName.p() as *const i8, false);
        (*this).register_allocation_zone_ = ZoneStats_Scope::zone(&raw mut (*this).register_allocation_zone_scope_);
        (*this).register_allocation_data_ = std::ptr::null_mut::<RegisterAllocationData>();
        string::ctor(&raw mut (*this).source_position_output_);
        (*this).jump_optimization_info_ = jump_opt;
        (*this).assembler_options_ = *assembler_options;
        (*this).specialization_context_ = Nothing_OuterContext();
        (*this).max_unoptimized_frame_height_ = 0;
        (*this).max_pushed_argument_count_ = 0;
        (*this).runtime_call_stats_ = std::ptr::null_mut::<RuntimeCallStats>();
        (*this).profile_data_ = profile_data;
        if !jsgraph.is_null() {
            (*this).jsgraph_ = jsgraph;
            (*this).simplified_ = JSGraph::simplified(jsgraph);
            (*this).machine_ = MachineGraph::machine(jsgraph as *const MachineGraph);
            (*this).common_ = MachineGraph::common(jsgraph as *const MachineGraph);
            (*this).javascript_ = JSGraph::javascript(jsgraph);
        } else if !(*this).graph_.is_null() {
            (*this).simplified_ = Zone::New_SimplifiedOperatorBuilder(
                ZoneWithName::op_arrow(&raw mut (*this).graph_zone_),
                ZoneWithName::to_Zone_ptr(&raw mut (*this).graph_zone_),
            );
            let this_1 = ZoneWithName::op_arrow(&raw mut (*this).graph_zone_);
            let a_2 = InstructionSelector::SupportedMachineOperatorFlags();
            let a_3 = InstructionSelector::AlignmentRequirements();
            (*this).machine_ = Zone::New_MachineOperatorBuilder(
                this_1,
                ZoneWithName::to_Zone_ptr(&raw mut (*this).graph_zone_),
                MachineType::PointerRepresentation(),
                a_2,
                a_3,
            );
            (*this).common_ = Zone::New_CommonOperatorBuilder(
                ZoneWithName::op_arrow(&raw mut (*this).graph_zone_),
                ZoneWithName::to_Zone_ptr(&raw mut (*this).graph_zone_),
            );
            (*this).javascript_ = Zone::New_JSOperatorBuilder(
                ZoneWithName::op_arrow(&raw mut (*this).graph_zone_),
                ZoneWithName::to_Zone_ptr(&raw mut (*this).graph_zone_),
            );
            (*this).jsgraph_ = Zone::New_JSGraph(
                ZoneWithName::op_arrow(&raw mut (*this).graph_zone_),
                (*this).isolate_,
                (*this).graph_,
                (*this).common_,
                (*this).javascript_,
                (*this).simplified_,
                (*this).machine_,
            );
        }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        // Must happen before zones are destroyed.
        if !(*this).code_generator_.is_null() {
            ((**((*this).code_generator_ as *const *const CodeGenerator_vtable)).delete)((*this).code_generator_);
        }
        (*this).code_generator_ = std::ptr::null_mut::<CodeGenerator>();
        Self::DeleteTyper(this);
        Self::DeleteRegisterAllocationZone(this);
        Self::DeleteInstructionZone(this);
        Self::DeleteCodegenZone(this);
        Self::DeleteGraphZone(this);
        string::__Cr_dtor_8796b(&raw mut (*this).source_position_output_);
        ZoneStats_Scope::dtor(&raw mut (*this).register_allocation_zone_scope_);
        shared_ptr::<JSHeapBroker, *mut JSHeapBroker>::dtor(&raw mut (*this).broker_);
        ZoneStats_Scope::dtor(&raw mut (*this).codegen_zone_scope_);
        ZoneStats_Scope::dtor(&raw mut (*this).instruction_zone_scope_);
        unique_ptr_PipelineData::__Cr_dtor_3d289(&raw mut (*this).ts_data_);
        ZoneWithName::dtor(&raw mut (*this).graph_zone_);
        shared_ptr::<OsrHelper, *mut OsrHelper>::dtor(&raw mut (*this).osr_helper_);
        unique_ptr_i8_array::__Cr_dtor_1d923(&raw mut (*this).debug_name_);
    }

    #[inline]
    pub unsafe fn isolate(this: *const Self) -> *mut Isolate { (*this).isolate_ }

    #[inline]
    pub unsafe fn info(this: *const Self) -> *mut OptimizedCompilationInfo { (*this).info_ }

    #[inline]
    pub unsafe fn zone_stats(this: *const Self) -> *mut ZoneStats { (*this).zone_stats_ }

    #[inline]
    pub unsafe fn dependencies(this: *const Self) -> *mut CompilationDependencies { (*this).dependencies_ }

    #[inline]
    pub unsafe fn pipeline_statistics(this: *mut Self) -> *mut TurbofanPipelineStatistics {
        (*this).pipeline_statistics_
    }

    #[inline]
    pub unsafe fn osr_helper(this: *mut Self) -> *mut OsrHelper { (*this).osr_helper_.get() }

    #[inline]
    pub unsafe fn osr_helper_ptr(this: *const Self) -> shared_ptr<OsrHelper, *mut OsrHelper> {
        shared_ptr::<OsrHelper, *mut OsrHelper>::__Cr_new_T_d58d3((*this).osr_helper_)
    }

    #[inline]
    pub unsafe fn set_verify_graph(this: *mut Self, value: bool) { (*this).verify_graph_ = value; }

    #[inline]
    pub unsafe fn code_generator(this: *const Self) -> *mut CodeGenerator { (*this).code_generator_ }

    #[inline]
    pub unsafe fn graph_zone(this: *mut Self) -> *mut Zone { ZoneWithName::to_Zone_ptr(&raw mut (*this).graph_zone_) }

    #[inline]
    pub unsafe fn graph(this: *const Self) -> *mut TFGraph { (*this).graph_ }

    #[inline]
    pub unsafe fn ReleaseGraphZone(ret: *mut ZoneWithName, this: *mut Self) {
        ZoneWithName::ctor(ret, &raw mut (*this).graph_zone_);
        let _temp = rt::guard(ret);
        // Call `DeleteGraphZone` to reset all pointers. The actual zone is not
        // released because we moved it away.
        Self::DeleteGraphZone(this);
        core::mem::forget(_temp);
    }

    #[inline]
    pub unsafe fn source_positions(this: *const Self) -> *mut SourcePositionTable { (*this).source_positions_ }

    #[inline]
    pub unsafe fn node_origins(this: *const Self) -> *mut NodeOriginTable { (*this).node_origins_ }

    #[inline]
    pub unsafe fn machine(this: *const Self) -> *mut MachineOperatorBuilder { (*this).machine_ }

    #[inline]
    pub unsafe fn common(this: *const Self) -> *mut CommonOperatorBuilder { (*this).common_ }

    #[inline]
    pub unsafe fn jsgraph(this: *const Self) -> *mut JSGraph { (*this).jsgraph_ }

    #[inline]
    pub unsafe fn mcgraph(this: *const Self) -> *mut MachineGraph { (*this).mcgraph_ }

    #[inline]
    pub unsafe fn native_context(this: *const Self) -> DirectHandle<NativeContext> {
        internal_direct_handle_T_Isolate_ptr_140_6c2a3::<NativeContext>(
            OptimizedCompilationInfo::native_context(Self::info(this)),
            Self::isolate(this),
        )
    }

    #[inline]
    pub unsafe fn broker(this: *const Self) -> *mut JSHeapBroker { (*this).broker_.get() }

    #[inline]
    pub unsafe fn broker_ptr(this: *mut Self) -> shared_ptr<JSHeapBroker, *mut JSHeapBroker> {
        shared_ptr::<JSHeapBroker, *mut JSHeapBroker>::__Cr_new_T_d58d3((*this).broker_)
    }

    #[inline]
    pub unsafe fn schedule(this: *const Self) -> *mut Schedule { (*this).schedule_ }

    #[inline]
    pub unsafe fn set_schedule(this: *mut Self, schedule: *mut Schedule) { (*this).schedule_ = schedule; }

    #[inline]
    pub unsafe fn reset_schedule(this: *mut Self) { (*this).schedule_ = std::ptr::null_mut::<Schedule>(); }

    #[inline]
    pub unsafe fn observe_node_manager(this: *const Self) -> *mut ObserveNodeManager { (*this).observe_node_manager_ }

    #[inline]
    pub unsafe fn instruction_zone(this: *const Self) -> *mut Zone { (*this).instruction_zone_ }

    #[inline]
    pub unsafe fn codegen_zone(this: *const Self) -> *mut Zone { (*this).codegen_zone_ }

    #[inline]
    pub unsafe fn frame(this: *const Self) -> *mut Frame { (*this).frame_ }

    #[inline]
    pub unsafe fn ChooseSpecializationContext(this: *mut Self) {
        if OptimizedCompilationInfo::function_context_specializing(Self::info(this)) {
            (*this).specialization_context_ = v8_Just_T_148_b0ff5::<OuterContext>(OuterContext::new_Handle_Context(
                OptimizedCompilationInfo::CanonicalHandle::<Context>(
                    Self::info(this),
                    OptimizedCompilationInfo::context(Self::info(this)),
                    Self::isolate(this),
                ),
                0,
            ));
        } else if (*v8_flags.p()).always_specialize_for_script_context.to_bool() {
            (*this).specialization_context_ = GetModuleOrScriptContext(Self::info(this), Self::isolate(this));
        }
    }

    #[inline]
    pub unsafe fn specialization_context(this: *const Self) -> Maybe<OuterContext> { (*this).specialization_context_ }

    #[inline]
    pub unsafe fn GetCodeTracer(this: *const Self) -> *mut CodeTracer {
        if OptimizedCompilationInfo::IsWasm((*this).info_) || OptimizedCompilationInfo::IsWasmBuiltin((*this).info_) {
            return WasmEngine::GetCodeTracer(GetWasmEngine());
        }
        Isolate::GetCodeTracer((*this).isolate_)
    }

    #[inline]
    pub unsafe fn CreateTyper(this: *mut Self) -> *mut Typer {
        let p_1 = rt::operator_new(size_of::<Typer>()) as *mut Typer;
        Typer::ctor(
            p_1,
            Self::broker(this),
            (*this).typer_flags_,
            Self::graph(this),
            OptimizedCompilationInfo::tick_counter(Self::info(this)),
        );
        (*this).typer_ = p_1;
        (*this).typer_
    }

    #[inline]
    pub unsafe fn AddTyperFlag(this: *mut Self, flag: Typer_Flag) {
        Flags::<u8, u8>::base_op_or_assign_T_c7051(&raw mut (*this).typer_flags_, flag);
    }

    #[inline]
    pub unsafe fn DeleteTyper(this: *mut Self) {
        if !(*this).typer_.is_null() {
            Typer::dtor((*this).typer_);
            rt::operator_delete((*this).typer_ as *mut rt::c_void);
        }
        (*this).typer_ = std::ptr::null_mut::<Typer>();
    }

    #[inline]
    pub unsafe fn DeleteGraphZone(this: *mut Self) {
        (*this).graph_ = std::ptr::null_mut::<TFGraph>();
        (*this).source_positions_ = std::ptr::null_mut::<SourcePositionTable>();
        (*this).node_origins_ = std::ptr::null_mut::<NodeOriginTable>();
        (*this).simplified_ = std::ptr::null_mut::<SimplifiedOperatorBuilder>();
        (*this).machine_ = std::ptr::null_mut::<MachineOperatorBuilder>();
        (*this).common_ = std::ptr::null_mut::<CommonOperatorBuilder>();
        (*this).javascript_ = std::ptr::null_mut::<JSOperatorBuilder>();
        (*this).jsgraph_ = std::ptr::null_mut::<JSGraph>();
        (*this).mcgraph_ = std::ptr::null_mut::<MachineGraph>();
        (*this).schedule_ = std::ptr::null_mut::<Schedule>();
        ZoneWithName::Destroy(&raw mut (*this).graph_zone_);
    }

    #[inline]
    pub unsafe fn DeleteInstructionZone(this: *mut Self) {
        if (*this).instruction_zone_.is_null() {
            return;
        }
        ZoneStats_Scope::Destroy(&raw mut (*this).instruction_zone_scope_);
        (*this).instruction_zone_ = std::ptr::null_mut::<Zone>();
        (*this).sequence_ = std::ptr::null_mut::<InstructionSequence>();
    }

    #[inline]
    pub unsafe fn DeleteCodegenZone(this: *mut Self) {
        if (*this).codegen_zone_.is_null() {
            return;
        }
        ZoneStats_Scope::Destroy(&raw mut (*this).codegen_zone_scope_);
        (*this).codegen_zone_ = std::ptr::null_mut::<Zone>();
        (*this).dependencies_ = std::ptr::null_mut::<CompilationDependencies>();
        shared_ptr::<JSHeapBroker, *mut JSHeapBroker>::reset(&raw mut (*this).broker_);
        shared_ptr::<JSHeapBroker, *mut JSHeapBroker>::__Cr_op_assign_T_9eac1(
            &raw mut (*this).broker_,
            &mut rt::scoped(shared_ptr::<JSHeapBroker, *mut JSHeapBroker>::__Cr_new_mutrtcvoid_870db(
                std::ptr::null_mut::<rt::c_void>(),
            ))
            .0,
        );
        (*this).frame_ = std::ptr::null_mut::<Frame>();
    }

    #[inline]
    pub unsafe fn DeleteRegisterAllocationZone(this: *mut Self) {
        if (*this).register_allocation_zone_.is_null() {
            return;
        }
        ZoneStats_Scope::Destroy(&raw mut (*this).register_allocation_zone_scope_);
        (*this).register_allocation_zone_ = std::ptr::null_mut::<Zone>();
        (*this).register_allocation_data_ = std::ptr::null_mut::<RegisterAllocationData>();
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
        (*this).frame_ = Zone::New_Frame(Self::codegen_zone(this), fixed_frame_size, Self::codegen_zone(this));
        if (*this).osr_helper_.__Cr_to_bool_const_8afed() {
            OsrHelper::SetupFrame(Self::osr_helper(this), Self::frame(this));
        }
    }

    #[inline]
    pub unsafe fn InitializeOsrHelper(this: *mut Self) {
        shared_ptr::<OsrHelper, *mut OsrHelper>::__Cr_op_assign_T_9eac1(
            &raw mut (*this).osr_helper_,
            &mut rt::scoped(make_shared_OsrHelper_d9a6(Self::info(this))).0,
        );
    }

    #[inline]
    pub unsafe fn set_start_source_position(this: *mut Self, position: i32) {
        (*this).start_source_position_ = position;
    }

    #[inline]
    pub unsafe fn start_source_position(this: *const Self) -> i32 { (*this).start_source_position_ }

    #[inline]
    pub unsafe fn BeginPhaseKind(this: *mut Self, phase_kind_name: *const i8) {
        if !Self::pipeline_statistics(this).is_null() {
            TurbofanPipelineStatistics::BeginPhaseKind(Self::pipeline_statistics(this), phase_kind_name);
        }
    }

    #[inline]
    pub unsafe fn EndPhaseKind(this: *mut Self) {
        if !Self::pipeline_statistics(this).is_null() {
            TurbofanPipelineStatistics::EndPhaseKind(Self::pipeline_statistics(this));
        }
    }

    #[inline]
    pub unsafe fn profile_data(this: *const Self) -> *const ProfileDataFromFile { (*this).profile_data_ }

    #[inline]
    pub unsafe fn set_profile_data(this: *mut Self, profile_data: *const ProfileDataFromFile) {
        (*this).profile_data_ = profile_data;
    }

    #[inline]
    pub unsafe fn set_runtime_call_stats(this: *mut Self, stats: *mut RuntimeCallStats) {
        (*this).runtime_call_stats_ = stats;
    }

    #[inline]
    pub unsafe fn has_js_wasm_calls(this: *const Self) -> bool { !(*this).wasm_native_module_for_inlining_.is_null() }

    #[inline]
    pub unsafe fn wasm_native_module_for_inlining(this: *const Self) -> *const NativeModule {
        (*this).wasm_native_module_for_inlining_
    }

    #[inline]
    pub unsafe fn set_wasm_native_module_for_inlining(this: *mut Self, native_module: *const NativeModule) {
        // We may only inline Wasm functions from at most one module, see below.
        (*this).wasm_native_module_for_inlining_ = native_module;
    }
}
