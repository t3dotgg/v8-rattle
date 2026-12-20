// Copyright 2024 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/turboshaft/pipelines.cc, src/compiler/turboshaft/pipelines.h

use crate::include::v8_internal::KB;
use crate::lib::ios::ios_base;
use crate::lib::memory::{ConstUniquePtr, UniquePtrZone, allocator, shared_ptr};
use crate::lib::optional::optional;
use crate::lib::ostream::{basic_ostream, print_str, print_string};
use crate::lib::sstream::basic_ostringstream;
use crate::lib::string::{CharTraitsI8, basic_string};
use crate::lib::string_view::basic_string_view;
use crate::src::base::contextual::ContextualVariableScope;
use crate::src::base::hashing::{hash_combine_4, hash_combine_9};
use crate::src::base::logging::{check, check_eq_3};
use crate::src::base::synchronization_point_support::synchronization_point;
use crate::src::builtins::builtins::Builtins;
use crate::src::builtins::profile_data_reader::ProfileDataFromFile;
use crate::src::codegen::assembler::JumpOptimizationInfo;
use crate::src::codegen::bailout_reason::BailoutReason;
use crate::src::codegen::machine_type::MachineRepresentation;
use crate::src::codegen::optimized_compilation_info::OptimizedCompilationInfo;
use crate::src::codegen::register_configuration::RegisterConfiguration;
use crate::src::codegen::x64::register_x64::FP_ALIASING;
use crate::src::common::globals::{AliasingKind, CachedTieringDecision, SYSTEM_POINTER_SIZE};
use crate::src::compiler::backend::code_generator::CodeGenerator;
use crate::src::compiler::backend::instruction::{Instruction, InstructionSequence, print_instruction_sequence};
use crate::src::compiler::backend::register_allocator::RegisterAllocationData;
use crate::src::compiler::backend::register_allocator_verifier::RegisterAllocatorVerifier;
use crate::src::compiler::basic_block_call_graph_profiler::BasicBlockCallGraphProfiler;
use crate::src::compiler::compilation_dependencies::CompilationDependencies;
use crate::src::compiler::compiler_source_position_table::SourcePositionTable;
use crate::src::compiler::frame::Frame;
use crate::src::compiler::js_heap_broker::{JSHeapBroker, UnparkedScopeIfNeeded};
use crate::src::compiler::linkage::{CallDescriptor, Linkage};
use crate::src::compiler::node_origin_table::NodeOriginTablePhaseScope;
use crate::src::compiler::osr::OsrHelper;
use crate::src::compiler::phase::{
    BlockStartsAsJSON, InstructionStartsAsJSON, REGISTER_ALLOCATOR_VERIFIER_ZONE_NAME, TurbolizerCodeOffsetsInfoAsJSON,
    print_block_starts_as_json, print_instruction_starts_as_json, print_turbolizer_code_offsets_info_as_json,
};
use crate::src::compiler::pipeline::print_code;
use crate::src::compiler::pipeline_data::TFPipelineData;
use crate::src::compiler::pipeline_statistics::{PhaseScope, PhaseScopeKind, TurbofanPipelineStatistics};
use crate::src::compiler::schedule::Schedule;
use crate::src::compiler::turbofan_graph_visualizer::{
    AsC1VRegisterAllocationData, InstructionSequenceAsJSON, RegisterAllocationDataAsJSON, TurboCfgFile, TurboJsonFile,
    json_print_all_bytecode_sources, json_print_all_source_with_positions, print_as_c1_v_register_allocation_data,
    print_instruction_sequence_as_json, print_register_allocation_data_as_json,
};
use crate::src::compiler::turboshaft::{block_instrumentation_phase, graph, register_allocation_phase};
use crate::src::compiler::turboshaft::block_instrumentation_phase::{
    BlockInstrumentationPhase, PhaseName, SynchronizationPointName,
};
use crate::src::compiler::turboshaft::build_graph_phase::BuildGraphPhase;
use crate::src::compiler::turboshaft::code_elimination_and_simplification_phase::CodeEliminationAndSimplificationPhase;
use crate::src::compiler::turboshaft::copying_phase::{CopyingPhase_2, CopyingPhase_4};
use crate::src::compiler::turboshaft::csa_branch_elimination_phase::CsaBranchEliminationPhase;
use crate::src::compiler::turboshaft::csa_early_machine_optimization_phase::CsaEarlyMachineOptimizationPhase;
use crate::src::compiler::turboshaft::csa_effects_computation::CsaEffectsComputationPhase;
use crate::src::compiler::turboshaft::csa_late_escape_analysis_phase::CsaLateEscapeAnalysisPhase;
use crate::src::compiler::turboshaft::csa_load_elimination_phase::CsaLoadEliminationPhase;
use crate::src::compiler::turboshaft::csa_memory_optimization_phase::CsaMemoryOptimizationPhase;
use crate::src::compiler::turboshaft::debug_feature_lowering_phase::DebugFeatureLoweringPhase;
use crate::src::compiler::turboshaft::decompression_optimization_phase::DecompressionOptimizationPhase;
use crate::src::compiler::turboshaft::graph::{GraphOrigin, print_graph};
use crate::src::compiler::turboshaft::instruction_selection_phase::{
    InstructionSelectionPhase, ProfileApplicationPhase, SpecialRPOSchedulingPhase,
};
use crate::src::compiler::turboshaft::load_elimination_phase::LoadEliminationPhase;
use crate::src::compiler::turboshaft::loop_optimization_phase::LoopOptimizationPhase;
use crate::src::compiler::turboshaft::loop_unrolling_phase::LoopUnrollingPhase;
use crate::src::compiler::turboshaft::machine_lowering_phase::MachineLoweringPhase;
use crate::src::compiler::turboshaft::memory_optimization_phase::MemoryOptimizationPhase;
use crate::src::compiler::turboshaft::phase::{PipelineData, TurboshaftPipelineKind, print_turboshaft_graph};
use crate::src::compiler::turboshaft::random_rescheduling_phase::RandomReschedulingPhase;
use crate::src::compiler::turboshaft::register_allocation_phase::{
    AllocateFPRegistersPhase, AllocateGeneralRegistersPhase, AllocateSimd128RegistersPhase, AssembleCodePhase,
    AssignSpillSlotsPhase, BlockPositioningPhase, BuildLiveRangeBundlesPhase, BuildLiveRangesPhase,
    CommitAssignmentPhase, ConnectRangesPhase, FinalizeCodePhase, FrameElisionPhase, JumpThreadingPhase,
    MeetRegisterConstraintsPhase, OptimizeMovesPhase, PopulateReferenceMapsPhase, ResolveControlFlowPhase,
    ResolvePhisPhase, Run,
};
use crate::src::compiler::turboshaft::tracing::Tracing;
use crate::src::compiler::turboshaft::turbolev_frontend_pipeline::TurbolevFrontendPipeline;
use crate::src::compiler::turboshaft::turbolev_graph_builder::TurbolevGraphBuildingPhase;
use crate::src::compiler::turboshaft::type_assertions_phase::TypeAssertionsPhase;
use crate::src::compiler::turboshaft::typed_optimizations_phase::TypedOptimizationsPhase;
use crate::src::compiler::turboshaft::wasm_gc_optimize_phase::WasmGCOptimizePhase;
use crate::src::compiler::turboshaft::wasm_in_js_inlining_phase::WasmInJSInliningPhase;
use crate::src::compiler::turboshaft::zone_with_name::ZoneWithName;
use crate::src::copies::base::hashing::hash_combine_i32_i32_i32;
use crate::src::copies::lib::ostream::endl;
use crate::src::diagnostics::basic_block_profiler::{BasicBlockProfiler, BasicBlockProfilerData};
use crate::src::diagnostics::code_tracer::{CodeTracer, StreamScope};
use crate::src::execution::isolate::Isolate;
use crate::src::flags::flags::{FlagValues, V8_FLAGS};
use crate::src::handles::handles::{DirectHandle, Handle};
use crate::src::handles::maybe_handles::MaybeHandle;
use crate::src::maglev::maglev_graph::Graph;
use crate::src::maglev::maglev_graph_labeller::MaglevGraphLabellerScope;
use crate::src::objects::code::Code;
use crate::src::objects::shared_function_info::SharedFunctionInfo;
use crate::src::zone::zone::Zone;

pub static TEMP_ZONE_NAME: rt::Const<[i8; 10]> = rt::Const::new(rt::chars(b"temp-zone"));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SimplificationAndNormalizationPhase {
    pub _empty: u8,
}

impl SimplificationAndNormalizationPhase {
    #[inline]
    pub unsafe fn phase_name() -> *const i8 { c"V8.TFTurboshaftSimplificationAndNormalization".as_ptr() }

    #[inline]
    pub unsafe fn synchronization_point_name() -> basic_string_view<i8, CharTraitsI8> {
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"TurboshaftSimplificationAndNormalization".as_ptr(),
            __size: 40,
            _of: std::marker::PhantomData,
        }
    }
}

impl PhaseName for SimplificationAndNormalizationPhase {
    #[inline(always)]
    unsafe fn phase_name() -> *const i8 { SimplificationAndNormalizationPhase::phase_name() }
}

impl SynchronizationPointName for SimplificationAndNormalizationPhase {
    #[inline(always)]
    unsafe fn synchronization_point_name() -> basic_string_view<i8, CharTraitsI8> {
        SimplificationAndNormalizationPhase::synchronization_point_name()
    }
}

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum NoLinkage {
    NoLinkage,
}

pub const NO_LINKAGE: NoLinkage = NoLinkage::NoLinkage;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Pipeline {
    pub data: *mut PipelineData,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ClearComponentsOnFailureScope {
    pub data: *mut PipelineData,
    pub succeeded: bool,
}

impl ClearComponentsOnFailureScope {
    #[inline]
    pub unsafe fn new(data: *mut PipelineData) -> Self { Self { data, succeeded: false } }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        if (*this).succeeded {
            return;
        }
        PipelineData::clear_all_components((*this).data);
        if !PipelineData::broker((*this).data).is_null() {
            rt::object!(scope = UnparkedScopeIfNeeded::construct(PipelineData::broker((*this).data), true));
            JSHeapBroker::detach_canonical_handles::<OptimizedCompilationInfo>(
                PipelineData::broker((*this).data),
                PipelineData::info((*this).data),
            );
        }
    }

    #[inline]
    pub unsafe fn mark_succeeded(this: *mut Self) { (*this).succeeded = true; }
}

impl rt::Destroy for ClearComponentsOnFailureScope {
    #[inline(always)]
    unsafe fn destroy(this: *mut ClearComponentsOnFailureScope) { ClearComponentsOnFailureScope::destroy(this) }
}

impl Pipeline {
    /// TODO(dmercadier): remove Linkage for the arguments here and make it an
    /// input to the PipelineData constructor instead.
    #[inline]
    pub unsafe fn new(data: *mut PipelineData, linkage: *const Linkage) -> Self {
        let this = Self { data };
        PipelineData::set_linkage(this.data, linkage);
        this
    }

    #[inline]
    pub unsafe fn new_no_linkage(data: *mut PipelineData, p2: NoLinkage) -> Self { Self { data } }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { PipelineData::set_linkage((*this).data, std::ptr::null::<Linkage>()); }

    #[inline]
    pub unsafe fn data(this: *const Self) -> *mut PipelineData { (*this).data }

    #[inline]
    pub unsafe fn begin_phase_kind(this: *mut Self, phase_kind_name: *const i8) {
        let statistics = PipelineData::pipeline_statistics(Self::data(this));
        if !statistics.is_null() {
            TurbofanPipelineStatistics::begin_phase_kind(statistics, phase_kind_name);
        }
    }

    #[inline]
    pub unsafe fn end_phase_kind(this: *mut Self) {
        let statistics = PipelineData::pipeline_statistics(Self::data(this));
        if !statistics.is_null() {
            TurbofanPipelineStatistics::end_phase_kind(statistics);
        }
    }

    #[inline]
    pub unsafe fn run_2<Phase: Copy>(this: *mut Self) -> bool
    where
        Phase: register_allocation_phase::PhaseName + register_allocation_phase::SynchronizationPointName + Run,
    {
        // Setup run scope.
        let _phase_scope = rt::scoped(PhaseScope::new(
            PipelineData::pipeline_statistics((*this).data),
            <Phase as register_allocation_phase::PhaseName>::phase_name(),
        ));
        rt::scoped!(
            ZoneWithName,
            temp_zone = ZoneWithName::new(
                PipelineData::zone_stats((*this).data),
                <Phase as register_allocation_phase::PhaseName>::phase_name(),
                false
            )
        );
        rt::object!(
            origin_scope = NodeOriginTablePhaseScope::construct(
                PipelineData::node_origins((*this).data),
                <Phase as register_allocation_phase::PhaseName>::phase_name()
            )
        );
        let mut phase = rt::room::<Phase>();
        synchronization_point!(
            <Phase as register_allocation_phase::SynchronizationPointName>::synchronization_point_name()
        );
        <Phase as Run>::run(&raw mut phase, (*this).data, ZoneWithName::to_zone_ptr(&raw mut temp_zone));
        !OptimizedCompilationInfo::was_cancelled(PipelineData::info((*this).data))
    }

    #[inline]
    pub unsafe fn run<Phase: Copy>(this: *mut Self) -> bool
    where
        Phase: PhaseName + SynchronizationPointName + block_instrumentation_phase::Run,
    {
        // Setup run scope.
        let _phase_scope = rt::scoped(PhaseScope::new(
            PipelineData::pipeline_statistics((*this).data),
            <Phase as PhaseName>::phase_name(),
        ));
        rt::scoped!(
            ZoneWithName,
            temp_zone =
                ZoneWithName::new(PipelineData::zone_stats((*this).data), <Phase as PhaseName>::phase_name(), false)
        );
        rt::object!(
            origin_scope = NodeOriginTablePhaseScope::construct(
                PipelineData::node_origins((*this).data),
                <Phase as PhaseName>::phase_name()
            )
        );
        let mut phase = rt::room::<Phase>();
        synchronization_point!(<Phase as SynchronizationPointName>::synchronization_point_name());
        <Phase as block_instrumentation_phase::Run>::run(
            &raw mut phase,
            (*this).data,
            ZoneWithName::to_zone_ptr(&raw mut temp_zone),
        );
        Self::print_graph(this, <Phase as PhaseName>::phase_name());
        !OptimizedCompilationInfo::was_cancelled(PipelineData::info((*this).data))
    }

    #[inline]
    pub unsafe fn run_build_graph_phase(
        this: *mut Self,
        args: *mut *mut Schedule,
        args_2: *mut *mut Linkage,
    ) -> optional<BailoutReason> {
        // Setup run scope.
        let _phase_scope =
            rt::scoped(PhaseScope::new(PipelineData::pipeline_statistics((*this).data), BuildGraphPhase::phase_name()));
        rt::scoped!(
            ZoneWithName,
            temp_zone = ZoneWithName::new(PipelineData::zone_stats((*this).data), BuildGraphPhase::phase_name(), false)
        );
        rt::object!(
            origin_scope = NodeOriginTablePhaseScope::construct(
                PipelineData::node_origins((*this).data),
                BuildGraphPhase::phase_name()
            )
        );
        let mut phase = rt::room!(BuildGraphPhase);
        synchronization_point!(BuildGraphPhase::synchronization_point_name());
        let result = BuildGraphPhase::run(
            &raw mut phase,
            (*this).data,
            ZoneWithName::to_zone_ptr(&raw mut temp_zone),
            *args,
            *args_2,
        );
        Self::print_graph(this, BuildGraphPhase::phase_name());
        if OptimizedCompilationInfo::was_cancelled(PipelineData::info((*this).data)) {
            optional::<BailoutReason>::from_v(BailoutReason::Cancelled)
        } else {
            result
        }
    }

    #[inline]
    pub unsafe fn run_instruction_selection_phase(
        this: *mut Self,
        args: *mut *mut CallDescriptor,
        args_2: *mut *mut Linkage,
        args_3: *mut *mut CodeTracer,
    ) -> optional<BailoutReason> {
        // Setup run scope.
        let _phase_scope = rt::scoped(PhaseScope::new(
            PipelineData::pipeline_statistics((*this).data),
            InstructionSelectionPhase::phase_name(),
        ));
        rt::scoped!(
            ZoneWithName,
            temp_zone = ZoneWithName::new(
                PipelineData::zone_stats((*this).data),
                InstructionSelectionPhase::phase_name(),
                false
            )
        );
        rt::object!(
            origin_scope = NodeOriginTablePhaseScope::construct(
                PipelineData::node_origins((*this).data),
                InstructionSelectionPhase::phase_name()
            )
        );
        let mut phase = rt::room!(InstructionSelectionPhase);
        synchronization_point!(InstructionSelectionPhase::synchronization_point_name());
        let result = InstructionSelectionPhase::run(
            &raw mut phase,
            (*this).data,
            ZoneWithName::to_zone_ptr(&raw mut temp_zone),
            *args,
            *args_2,
            *args_3,
        );
        if OptimizedCompilationInfo::was_cancelled(PipelineData::info((*this).data)) {
            optional::<BailoutReason>::from_v(BailoutReason::Cancelled)
        } else {
            result
        }
    }

    #[inline]
    pub unsafe fn run_profile_application_phase(this: *mut Self, args: *mut *const ProfileDataFromFile) -> bool {
        // Setup run scope.
        let _phase_scope = rt::scoped(PhaseScope::new(
            PipelineData::pipeline_statistics((*this).data),
            ProfileApplicationPhase::phase_name(),
        ));
        rt::scoped!(
            ZoneWithName,
            temp_zone =
                ZoneWithName::new(PipelineData::zone_stats((*this).data), ProfileApplicationPhase::phase_name(), false)
        );
        rt::object!(
            origin_scope = NodeOriginTablePhaseScope::construct(
                PipelineData::node_origins((*this).data),
                ProfileApplicationPhase::phase_name()
            )
        );
        let mut phase = rt::room!(ProfileApplicationPhase);
        synchronization_point!(ProfileApplicationPhase::synchronization_point_name());
        ProfileApplicationPhase::run(
            &raw mut phase,
            (*this).data,
            ZoneWithName::to_zone_ptr(&raw mut temp_zone),
            *args,
        );
        Self::print_graph(this, ProfileApplicationPhase::phase_name());
        !OptimizedCompilationInfo::was_cancelled(PipelineData::info((*this).data))
    }

    #[inline]
    pub unsafe fn run_turbolev_graph_building_phase(this: *mut Self, args: *mut *mut Graph) -> optional<BailoutReason> {
        // Setup run scope.
        let _phase_scope = rt::scoped(PhaseScope::new(
            PipelineData::pipeline_statistics((*this).data),
            TurbolevGraphBuildingPhase::phase_name(),
        ));
        rt::scoped!(
            ZoneWithName,
            temp_zone = ZoneWithName::new(
                PipelineData::zone_stats((*this).data),
                TurbolevGraphBuildingPhase::phase_name(),
                false
            )
        );
        rt::object!(
            origin_scope = NodeOriginTablePhaseScope::construct(
                PipelineData::node_origins((*this).data),
                TurbolevGraphBuildingPhase::phase_name()
            )
        );
        let mut phase = rt::room!(TurbolevGraphBuildingPhase);
        synchronization_point!(TurbolevGraphBuildingPhase::synchronization_point_name());
        let result = TurbolevGraphBuildingPhase::run(
            &raw mut phase,
            (*this).data,
            ZoneWithName::to_zone_ptr(&raw mut temp_zone),
            *args,
        );
        Self::print_graph(this, TurbolevGraphBuildingPhase::phase_name());
        if OptimizedCompilationInfo::was_cancelled(PipelineData::info((*this).data)) {
            optional::<BailoutReason>::from_v(BailoutReason::Cancelled)
        } else {
            result
        }
    }

    #[inline]
    pub unsafe fn print_graph(this: *mut Self, phase_name: *const i8) {
        let mut code_tracer: *mut CodeTracer = std::ptr::null_mut::<CodeTracer>();
        if OptimizedCompilationInfo::trace_turbo_graph(PipelineData::info((*this).data)) {
            // NOTE: We must not call `get_code_tracer` if tracing is not enabled,
            // because it may not yet be initialized then and doing so from the
            // background thread is not threadsafe.
            code_tracer = PipelineData::get_code_tracer((*this).data);
        }
        print_turboshaft_graph((*this).data, code_tracer, phase_name);
    }

    #[inline]
    pub unsafe fn trace_sequence(this: *mut Self, phase_name: *const i8) {
        if OptimizedCompilationInfo::trace_turbo_json(Self::info(this)) {
            rt::object!(scope = UnparkedScopeIfNeeded::construct(PipelineData::broker(Self::data(this)), true));
            rt::object!(json_of = TurboJsonFile::construct(Self::info(this), ios_base::APP));
            print_str(
                print_register_allocation_data_as_json(
                    print_str(
                        print_instruction_sequence_as_json(
                            print_str(
                                print_str(
                                    print_str(
                                        print_str(json_of as *mut basic_ostream, c"{\"name\":\"".as_ptr()),
                                        phase_name,
                                    ),
                                    c"\",\"type\":\"sequence\"".as_ptr(),
                                ),
                                c",\"blocks\":".as_ptr(),
                            ),
                            &InstructionSequenceAsJSON { sequence: PipelineData::sequence(Self::data(this)) },
                        ),
                        c",\"register_allocation\":{".as_ptr(),
                    ),
                    &RegisterAllocationDataAsJSON {
                        data: PipelineData::register_allocation_data(Self::data(this)),
                        code: PipelineData::sequence(Self::data(this)),
                    },
                ),
                c"}},\n".as_ptr(),
            );
        }
        if OptimizedCompilationInfo::trace_turbo_graph(Self::info(this)) {
            rt::object!(scope = UnparkedScopeIfNeeded::construct(PipelineData::broker(Self::data(this)), true));
            rt::object!(tracing_scope = StreamScope::construct(PipelineData::get_code_tracer(Self::data(this))));
            print_instruction_sequence(
                print_str(
                    print_str(
                        print_str(StreamScope::stream(tracing_scope), c"----- Instruction sequence ".as_ptr()),
                        phase_name,
                    ),
                    c" -----\n".as_ptr(),
                ),
                PipelineData::sequence(Self::data(this)),
            );
        }
    }

    #[inline]
    pub unsafe fn create_graph_with_maglev(this: *mut Self, linkage: *mut Linkage) -> bool {
        rt::object!(unparked_scope = UnparkedScopeIfNeeded::construct(PipelineData::broker((*this).data), true));
        // TODO(victorgomes): Should we rename this to V8.TurbolevFrontend instead?
        let _scope_kind = rt::scoped(PhaseScopeKind::new(
            PipelineData::pipeline_statistics((*this).data),
            c"V8.TFGraphCreation".as_ptr(),
        ));
        rt::object!(
            tracing_scope = ContextualVariableScope::<Tracing, Tracing>::construct_from_optimized_compilation_info(
                PipelineData::info((*this).data)
            )
        );
        PipelineData::initialize_graph_component(
            (*this).data,
            std::ptr::null_mut::<SourcePositionTable>(),
            GraphOrigin::CreatedFromMaglev,
        );
        rt::object!(frontend = TurbolevFrontendPipeline::construct((*this).data, linkage));
        rt::object!(
            current_thread_graph_labeller =
                MaglevGraphLabellerScope::construct(TurbolevFrontendPipeline::graph_labeller(frontend))
        );
        let mut maglev_graph = TurbolevFrontendPipeline::run_2(frontend);
        if !maglev_graph.base.base.base.base.base.has_value() {
            OptimizedCompilationInfo::abort_optimization(
                PipelineData::info((*this).data),
                BailoutReason::MaglevGraphBuildingFailed,
            );
            return false;
        }
        OptimizedCompilationInfo::set_inlined_bytecode_size(
            PipelineData::info((*this).data),
            Graph::total_inlined_bytecode_size(*optional::<*mut Graph>::deref_mut(&raw mut maglev_graph)).wrapping_add(
                Graph::total_inlined_bytecode_size_small(*optional::<*mut Graph>::deref_mut(&raw mut maglev_graph)),
            ) as u32,
        );
        let mut bailout =
            Self::run_turbolev_graph_building_phase(this, optional::<*mut Graph>::deref_mut(&raw mut maglev_graph));
        if bailout.base.base.base.base.base.has_value() {
            OptimizedCompilationInfo::abort_optimization(
                PipelineData::info((*this).data),
                *optional::<BailoutReason>::value_mut(&raw mut bailout),
            );
            return false;
        }
        true
    }

    #[inline]
    pub unsafe fn optimize_turboshaft_graph(this: *mut Self, linkage: *mut Linkage) -> bool {
        rt::object!(
            scope = UnparkedScopeIfNeeded::construct(
                PipelineData::broker((*this).data),
                FlagValues::TURBOSHAFT_TRACE_REDUCTION.to_bool() || FlagValues::TURBOSHAFT_TRACE_EMITTED.to_bool()
            )
        );
        rt::object!(
            tracing_scope = ContextualVariableScope::<Tracing, Tracing>::construct_from_optimized_compilation_info(
                PipelineData::info((*this).data)
            )
        );
        Self::begin_phase_kind(this, c"V8.TurboshaftOptimize".as_ptr());
        if ((*V8_FLAGS.p()).wasm_in_js_inlining_body.to_bool() || (*V8_FLAGS.p()).wasm_in_js_inlining_wrapper.to_bool())
            && PipelineData::turbolev_graph_has_inlineable_wasm_calls((*this).data)
        {
            if !Self::run::<WasmInJSInliningPhase>(this) {
                return false;
            }
            // These optimizations need a separate phase due to the analysis of the
            // input graph.
            if (*V8_FLAGS.p()).wasm_in_js_inlining_opt.to_bool()
                && PipelineData::wasm_in_js_inlined_any_body((*this).data)
            {
                if !Self::run::<WasmGCOptimizePhase>(this) {
                    return false;
                }
            }
        }
        if (*V8_FLAGS.p()).turboshaft_loop_optimization.to_bool() {
            if !Self::run::<LoopOptimizationPhase>(this) {
                return false;
            }
        }
        if !Self::run::<MachineLoweringPhase>(this) {
            return false;
        }
        if (*V8_FLAGS.p()).turboshaft_loop_unrolling.to_bool() {
            if !Self::run::<LoopUnrollingPhase>(this) {
                return false;
            }
        }
        if !Self::run::<LoadEliminationPhase>(this) {
            return false;
        }
        if !Self::run::<MemoryOptimizationPhase>(this) {
            return false;
        }
        if (*V8_FLAGS.p()).turboshaft_random_rescheduling.to_bool() {
            if !Self::run::<RandomReschedulingPhase>(this) {
                return false;
            }
        }
        if (*V8_FLAGS.p()).turboshaft_typed_optimizations.to_bool() {
            if !Self::run::<TypedOptimizationsPhase>(this) {
                return false;
            }
        }
        if (*V8_FLAGS.p()).turboshaft_assert_types.to_bool() {
            if !Self::run::<TypeAssertionsPhase>(this) {
                return false;
            }
        }
        // Perform dead code elimination, reduce stack checks, simplify loads on
        // platforms where required, ...
        if !Self::run::<CodeEliminationAndSimplificationPhase>(this) {
            return false;
        }
        true
    }

    #[inline]
    pub unsafe fn run_simplification_and_normalization_phase(this: *mut Self) -> bool {
        if !Self::run::<SimplificationAndNormalizationPhase>(this) {
            return false;
        }
        true
    }

    #[inline]
    pub unsafe fn prepare_for_instruction_selection(this: *mut Self, mut profile: *const ProfileDataFromFile) -> bool {
        if matches!(PipelineData::pipeline_kind(Self::data(this)), TurboshaftPipelineKind::CSA)
            || matches!(PipelineData::pipeline_kind(Self::data(this)), TurboshaftPipelineKind::TSABuiltin)
        {
            if (*V8_FLAGS.p()).reorder_builtins.to_bool()
                && Builtins::IsBuiltinId(OptimizedCompilationInfo::builtin(Self::info(this)))
            {
                rt::object!(
                    unparked_scope = UnparkedScopeIfNeeded::construct(PipelineData::broker(Self::data(this)), true)
                );
                BasicBlockCallGraphProfiler::store_call_graph(Self::info(this), PipelineData::graph(Self::data(this)));
            }
            if (*V8_FLAGS.p()).turbo_profiling.to_bool() {
                rt::object!(
                    unparked_scope = UnparkedScopeIfNeeded::construct(PipelineData::broker(Self::data(this)), true)
                );
                // Basic block profiling disables concurrent compilation, so handle
                // deref is fine.
                let block_count = graph::Graph::block_count(PipelineData::graph(Self::data(this))) as usize;
                let profiler_data = BasicBlockProfiler::new_data(BasicBlockProfiler::get(), block_count);
                // Set the function name.
                BasicBlockProfilerData::set_function_name(
                    profiler_data,
                    OptimizedCompilationInfo::get_debug_name(Self::info(this)),
                );
                // Capture the schedule string before instrumentation.
                if (*V8_FLAGS.p()).turbo_profiling_verbose.to_bool() {
                    rt::object!(os = basic_ostringstream::construct());
                    print_graph(os as *mut basic_ostream, PipelineData::graph(Self::data(this)));
                    BasicBlockProfilerData::set_schedule(profiler_data, os);
                }
                OptimizedCompilationInfo::set_profiler_data(Self::info(this), profiler_data);
                if !Self::run::<BlockInstrumentationPhase>(this) {
                    return false;
                }
            } else {
                // We run an empty copying phase to make sure that we have the same
                // control flow as when taking the profile.
                rt::scoped!(
                    ZoneWithName,
                    temp_zone = ZoneWithName::new(
                        PipelineData::zone_stats(Self::data(this)),
                        TEMP_ZONE_NAME.p() as *const i8,
                        false
                    )
                );
                CopyingPhase_2::run(Self::data(this), ZoneWithName::to_zone_ptr(&raw mut temp_zone));
                if !profile.is_null() {
                    if !Self::run_profile_application_phase(this, &raw mut profile) {
                        return false;
                    }
                }
            }
        }
        // DecompressionOptimization has to run as the last phase because it
        // constructs an (slightly) invalid graph that mixes Tagged and Compressed
        // representations.
        if !Self::run::<DecompressionOptimizationPhase>(this) {
            return false;
        }
        Self::run::<SpecialRPOSchedulingPhase>(this)
    }

    #[inline]
    pub unsafe fn select_instructions(this: *mut Self, mut linkage: *mut Linkage) -> bool {
        let mut call_descriptor = Linkage::get_incoming_descriptor(linkage);
        // Depending on which code path led us to this function, the frame may or
        // may not have been initialized. If it hasn't yet, initialize it now.
        if PipelineData::frame((*this).data).is_null() {
            PipelineData::initialize_frame_data((*this).data, call_descriptor);
        }
        // Select and schedule instructions covering the scheduled graph.
        let mut code_tracer: *mut CodeTracer = std::ptr::null_mut::<CodeTracer>();
        if OptimizedCompilationInfo::trace_turbo_graph(Self::info(this)) {
            // NOTE: We must not call `get_code_tracer` if tracing is not enabled,
            // because it may not yet be initialized then and doing so from the
            // background thread is not threadsafe.
            code_tracer = PipelineData::get_code_tracer((*this).data);
        }
        let mut bailout = Self::run_instruction_selection_phase(
            this,
            &raw mut call_descriptor,
            &raw mut linkage,
            &raw mut code_tracer,
        );
        if bailout.to_bool() {
            OptimizedCompilationInfo::abort_optimization(
                PipelineData::info((*this).data),
                *optional::<BailoutReason>::deref_mut(&raw mut bailout),
            );
            PipelineData::clear_instruction_component((*this).data);
            Self::end_phase_kind(this);
            return false;
        }
        true
    }

    #[inline]
    pub unsafe fn allocate_registers(this: *mut Self, call_descriptor: *mut CallDescriptor) -> bool {
        let _scope_kind = rt::scoped(PhaseScopeKind::new(
            PipelineData::pipeline_statistics((*this).data),
            c"V8.TFRegisterAllocation".as_ptr(),
        ));
        let run_verifier = (*V8_FLAGS.p()).turbo_verify_allocation.to_bool();
        // Allocate registers.
        let mut config = RegisterConfiguration::default();
        rt::scoped!(
            ConstUniquePtr<RegisterConfiguration>,
            restricted_config = ConstUniquePtr::<RegisterConfiguration>::new()
        );
        if CallDescriptor::has_restricted_allocatable_registers(call_descriptor) {
            let registers = CallDescriptor::allocatable_registers(call_descriptor);
            ConstUniquePtr::<RegisterConfiguration>::reset_register_configuration(
                &raw mut restricted_config,
                RegisterConfiguration::restrict_general_registers(registers),
            );
            config = restricted_config.get();
        }
        if !Self::allocate_registers_register_configuration(this, config, run_verifier) {
            return false;
        }
        // Verify the instruction sequence has the same hash in two stages.
        Self::verify_generated_code_is_idempotent(this);
        if matches!(PipelineData::pipeline_kind((*this).data), TurboshaftPipelineKind::CSA)
            || matches!(PipelineData::pipeline_kind((*this).data), TurboshaftPipelineKind::TSABuiltin)
        {
            if PipelineData::has_graph((*this).data) && graph::Graph::has_profile(PipelineData::graph((*this).data)) {
                if !Self::run_2::<BlockPositioningPhase>(this) {
                    return false;
                }
                Self::trace_sequence(this, c"after block positioning".as_ptr());
            }
        }
        if !Self::run_2::<FrameElisionPhase>(this) {
            return false;
        }
        // Optimimize jumps.
        if (*V8_FLAGS.p()).turbo_jt.to_bool() {
            if !Self::run_2::<JumpThreadingPhase>(this) {
                return false;
            }
        }
        !OptimizedCompilationInfo::was_cancelled(Self::info(this))
    }

    #[inline]
    pub unsafe fn may_have_unverifiable_graph(this: *const Self) -> bool {
        // TODO(nicohartmann): Are there any graph which are still verifiable?
        true
    }

    #[inline]
    pub unsafe fn verify_generated_code_is_idempotent(this: *mut Self) {
        let jump_opt = PipelineData::jump_optimization_info(Self::data(this));
        if jump_opt.is_null() {
            return;
        }
        let code = PipelineData::sequence(Self::data(this));
        let instruction_blocks = InstructionSequence::instruction_block_count(code);
        let virtual_registers = InstructionSequence::virtual_register_count(code);
        let mut hash_code = hash_combine_i32_i32_i32(instruction_blocks, &raw const virtual_registers);
        for instr in rt::values(InstructionSequence::begin(code), InstructionSequence::end(code)) {
            hash_code = hash_combine_4::<usize, *const u32, *const usize, usize, u32, usize>(
                hash_code,
                &Instruction::opcode(instr),
                &Instruction::input_count(instr),
                &Instruction::output_count(instr),
            );
        }
        for i in 0..virtual_registers {
            hash_code = hash_combine_9::<usize, MachineRepresentation>(
                hash_code,
                &InstructionSequence::get_representation(code, i),
            );
        }
        if JumpOptimizationInfo::is_collecting(jump_opt) {
            (*jump_opt).hash_code = hash_code;
        } else {
            check_eq_3!(hash_code, (*jump_opt).hash_code, c"hash_code == jump_opt->hash_code");
        }
    }

    #[inline]
    pub unsafe fn assemble_code(this: *mut Self, linkage: *mut Linkage) -> bool {
        rt::object!(unparked_scope = UnparkedScopeIfNeeded::construct(PipelineData::broker(Self::data(this)), true));
        let success: bool;
        {
            let _scope_kind = rt::scoped(PhaseScopeKind::new(
                PipelineData::pipeline_statistics((*this).data),
                c"V8.TFCodeGeneration".as_ptr(),
            ));
            PipelineData::initialize_code_generator(Self::data(this), linkage);
            success = Self::run_2::<AssembleCodePhase>(this);
            if success && OptimizedCompilationInfo::trace_turbo_json(Self::info(this)) {
                rt::object!(json_of = TurboJsonFile::construct(Self::info(this), ios_base::APP));
                print_turbolizer_code_offsets_info_as_json(
                    print_instruction_starts_as_json(
                        print_str(
                            print_str(json_of as *mut basic_ostream, c"{\"name\":\"code generation\"".as_ptr()),
                            c", \"type\":\"instructions\"".as_ptr(),
                        ),
                        InstructionStartsAsJSON {
                            instr_starts: CodeGenerator::instr_starts(PipelineData::code_generator(Self::data(this))),
                        },
                    ),
                    TurbolizerCodeOffsetsInfoAsJSON {
                        offsets_info: CodeGenerator::offsets_info(PipelineData::code_generator(Self::data(this))),
                    },
                );
                print_str(json_of as *mut basic_ostream, c"},\n".as_ptr());
            }
            PipelineData::clear_instruction_component(Self::data(this));
        }
        if !PipelineData::broker(Self::data(this)).is_null() {
            JSHeapBroker::detach_canonical_handles::<OptimizedCompilationInfo>(
                PipelineData::broker(Self::data(this)),
                Self::info(this),
            );
            if success && !CodeGenerator::has_background_code(PipelineData::code_generator(Self::data(this))) {
                if matches!(OptimizedCompilationInfo::bailout_reason(Self::info(this)), BailoutReason::NoReason) {
                    OptimizedCompilationInfo::abort_optimization(
                        Self::info(this),
                        BailoutReason::TurbofanCodeGenerationFailed,
                    );
                }
                return false;
            }
        }
        success && !OptimizedCompilationInfo::was_cancelled(Self::info(this))
    }

    #[inline]
    pub unsafe fn generate_code(this: *mut Self, call_descriptor: *mut CallDescriptor) -> MaybeHandle<Code> {
        let mut linkage = Linkage::new(call_descriptor);
        {
            rt::scoped!(
                ClearComponentsOnFailureScope,
                clear_on_failure = ClearComponentsOnFailureScope::new(Self::data(this))
            );
            if !Self::prepare_for_instruction_selection(this, std::ptr::null::<ProfileDataFromFile>()) {
                return MaybeHandle::new();
            }
            if !Self::select_instructions(this, &raw mut linkage) {
                return MaybeHandle::new();
            }
            if !Self::allocate_registers(this, Linkage::get_incoming_descriptor(&raw const linkage)) {
                return MaybeHandle::new();
            }
            if !Self::assemble_code(this, &raw mut linkage) {
                return MaybeHandle::new();
            }
            ClearComponentsOnFailureScope::mark_succeeded(&raw mut clear_on_failure);
        }
        Self::finalize_code(this, true)
    }

    #[inline]
    pub unsafe fn info(this: *mut Self) -> *mut OptimizedCompilationInfo { PipelineData::info((*this).data) }

    #[inline]
    pub unsafe fn finalize_code(this: *mut Self, retire_broker: bool) -> MaybeHandle<Code> {
        Self::begin_phase_kind(this, c"V8.TFFinalizeCode".as_ptr());
        if !PipelineData::broker((*this).data).is_null() && retire_broker {
            JSHeapBroker::retire(PipelineData::broker((*this).data));
        }
        if !Self::run_2::<FinalizeCodePhase>(this) {
            return MaybeHandle::new();
        }
        let maybe_code = PipelineData::code((*this).data);
        let mut code = Handle::<Code>::new();
        if !maybe_code.to_handle(&raw mut code) {
            return maybe_code;
        }
        OptimizedCompilationInfo::set_code(PipelineData::info((*this).data), code);
        print_code(
            PipelineData::isolate((*this).data),
            DirectHandle::<Code>::from_handle(code),
            PipelineData::info((*this).data),
        );
        // Functions with many inline candidates are sensitive to correct call
        // frequency feedback and should therefore not be tiered up early.
        if (*V8_FLAGS.p()).profile_guided_optimization.to_bool()
            && OptimizedCompilationInfo::could_not_inline_all_candidates(Self::info(this))
            && !matches!(
                SharedFunctionInfo::cached_tiering_decision(
                    OptimizedCompilationInfo::shared_info(Self::info(this)).arrow().arrow()
                ),
                CachedTieringDecision::DelayMaglev
            )
        {
            SharedFunctionInfo::set_cached_tiering_decision(
                OptimizedCompilationInfo::shared_info(Self::info(this)).arrow().arrow(),
                CachedTieringDecision::Normal,
            );
        }
        if OptimizedCompilationInfo::trace_turbo_json(Self::info(this)) {
            rt::object!(json_of = TurboJsonFile::construct(Self::info(this), ios_base::APP));
            print_str(
                print_block_starts_as_json(
                    print_str(
                        json_of as *mut basic_ostream,
                        c"{\"name\":\"disassembly\",\"type\":\"disassembly\"".as_ptr(),
                    ),
                    BlockStartsAsJSON {
                        block_starts: CodeGenerator::block_starts(PipelineData::code_generator((*this).data)),
                    },
                ),
                c"\"data\":\"".as_ptr(),
            );
            print_str(json_of as *mut basic_ostream, c"\"}\n],\n".as_ptr());
            print_str(json_of as *mut basic_ostream, c"\"nodePositions\":".as_ptr());
            // TODO(nicohartmann): We should try to always provide source positions.
            {
                rt::temp!(t, basic_string<i8>);
                rt::temp!(t_2, basic_string<i8>);
                PipelineData::source_position_output(t.p(), (*this).data);
                if <basic_string<i8>>::empty(t.live()) {
                    <basic_string<i8>>::construct_with_s(t_2.p(), c"{}".as_ptr(), rt::zeroed!(allocator<i8>));
                } else {
                    PipelineData::source_position_output(t_2.p(), (*this).data);
                }
                print_str(print_string(json_of as *mut basic_ostream, t_2.live()), c",\n".as_ptr());
            }
            json_print_all_source_with_positions(
                json_of as *mut basic_ostream,
                PipelineData::info((*this).data),
                PipelineData::isolate((*this).data),
            );
            if OptimizedCompilationInfo::has_bytecode_array(Self::info(this)) {
                print_str(json_of as *mut basic_ostream, c",\n".as_ptr());
                json_print_all_bytecode_sources(
                    json_of as *mut basic_ostream,
                    Self::info(this),
                    PipelineData::isolate((*this).data),
                );
            }
            print_str(json_of as *mut basic_ostream, c"\n}".as_ptr());
        }
        if OptimizedCompilationInfo::trace_turbo_json(Self::info(this))
            || OptimizedCompilationInfo::trace_turbo_graph(Self::info(this))
        {
            rt::object!(tracing_scope = StreamScope::construct(PipelineData::get_code_tracer((*this).data)));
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
                        rt::scoped(OptimizedCompilationInfo::get_debug_name(Self::info(this))).0.get(),
                    ),
                    c" using TurboFan".as_ptr(),
                ),
                Some(endl),
            );
        }
        Self::end_phase_kind(this);
        MaybeHandle::from_handle::<Code>(code)
    }

    #[inline]
    pub unsafe fn commit_dependencies(this: *mut Self, code: Handle<Code>) -> bool {
        PipelineData::depedencies((*this).data).is_null()
            || CompilationDependencies::commit(PipelineData::depedencies((*this).data), code)
    }
}

impl rt::Destroy for Pipeline {
    #[inline(always)]
    unsafe fn destroy(this: *mut Pipeline) { Pipeline::destroy(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BuiltinPipeline {
    pub base: Pipeline,
}

impl BuiltinPipeline {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Pipeline::destroy(this as *mut Pipeline); }

    #[inline]
    pub unsafe fn new(data: *mut PipelineData, linkage: *const Linkage) -> Self {
        Self { base: Pipeline::new(data, linkage) }
    }
}

impl rt::Destroy for BuiltinPipeline {
    #[inline(always)]
    unsafe fn destroy(this: *mut BuiltinPipeline) { BuiltinPipeline::destroy(this) }
}

impl SimplificationAndNormalizationPhase {
    pub unsafe fn run(this: *mut Self, data: *mut PipelineData, temp_zone: *mut Zone) {
        CopyingPhase_4::run_load_store_simplification_reducer(data, temp_zone);
    }
}

impl block_instrumentation_phase::Run for SimplificationAndNormalizationPhase {
    #[inline(always)]
    unsafe fn run(this: *mut Self, data: *mut PipelineData, temp_zone: *mut Zone) {
        SimplificationAndNormalizationPhase::run(this, data, temp_zone)
    }
}

impl Pipeline {
    pub unsafe fn allocate_registers_register_configuration(
        this: *mut Self,
        config: *const RegisterConfiguration,
        run_verifier: bool,
    ) -> bool {
        // Don't track usage for this zone in compiler stats.
        rt::scoped!(UniquePtrZone, verifier_zone = UniquePtrZone::new());
        let mut verifier: *mut RegisterAllocatorVerifier = std::ptr::null_mut::<RegisterAllocatorVerifier>();
        if run_verifier {
            let allocator = PipelineData::allocator(Self::data(this));
            let p = rt::operator_new(size_of::<Zone>()) as *mut Zone;
            Zone::construct(p, allocator, REGISTER_ALLOCATOR_VERIFIER_ZONE_NAME.p() as *const i8);
            UniquePtrZone::reset::<()>(&raw mut verifier_zone, p);
            verifier = Zone::make_register_allocator_verifier(
                verifier_zone.arrow(),
                verifier_zone.get(),
                PipelineData::sequence(Self::data(this)),
                PipelineData::frame(Self::data(this)),
            );
        }
        PipelineData::initialize_register_component((*this).data, config);
        let _clear_register_component = rt::scoped(ClearRegisterComponentScope { data: (*this).data });
        if !Self::run_2::<MeetRegisterConstraintsPhase>(this) {
            return false;
        }
        if !Self::run_2::<ResolvePhisPhase>(this) {
            return false;
        }
        if !Self::run_2::<BuildLiveRangesPhase>(this) {
            return false;
        }
        if !Self::run_2::<BuildLiveRangeBundlesPhase>(this) {
            return false;
        }
        Self::trace_sequence(this, c"before register allocation".as_ptr());
        if !verifier.is_null() {
            check!(
                !RegisterAllocationData::exists_use_without_definition(PipelineData::register_allocation_data(
                    (*this).data
                )),
                c"!data_->register_allocation_data()->ExistsUseWithoutDefinition()"
            );
            check!(
                RegisterAllocationData::ranges_defined_in_deferred_stay_in_deferred(
                    PipelineData::register_allocation_data((*this).data)
                ),
                c"data_->register_allocation_data() ->RangesDefinedInDeferredStayInDeferred()"
            );
        }
        if OptimizedCompilationInfo::trace_turbo_json(PipelineData::info((*this).data))
            && !Self::may_have_unverifiable_graph(this)
        {
            rt::object!(tcf = TurboCfgFile::construct(PipelineData::isolate((*this).data)));
            print_as_c1_v_register_allocation_data(
                tcf as *mut basic_ostream,
                &AsC1VRegisterAllocationData::new(
                    c"PreAllocation".as_ptr(),
                    PipelineData::register_allocation_data((*this).data),
                ),
            );
        }
        if !Self::run_2::<AllocateGeneralRegistersPhase>(this) {
            return false;
        }
        if InstructionSequence::has_fp_virtual_registers(PipelineData::sequence((*this).data)) {
            if !Self::run_2::<AllocateFPRegistersPhase>(this) {
                return false;
            }
        }
        if InstructionSequence::has_simd128_virtual_registers(PipelineData::sequence((*this).data))
            && matches!(FP_ALIASING, AliasingKind::Independent)
        {
            if !Self::run_2::<AllocateSimd128RegistersPhase>(this) {
                return false;
            }
        }
        if !Self::run_2::<AssignSpillSlotsPhase>(this) {
            return false;
        }
        // The prologue grows the frame with a single stack pointer decrement, before
        // the function entry stack check runs. A frame no larger than the smallest OS
        // page cannot step over a guard page, so bail out rather than emit an
        // unchecked stack pointer jump of arbitrary size.
        // When replacing this bailout with a different strategy, consider doing the
        // same in Maglev as well.
        let max_stack_slots: i32 = 4 * KB / SYSTEM_POINTER_SIZE;
        if OptimizedCompilationInfo::is_optimizing(PipelineData::info((*this).data))
            && Frame::get_total_frame_slot_count(PipelineData::frame((*this).data)) > max_stack_slots
        {
            OptimizedCompilationInfo::abort_optimization(
                PipelineData::info((*this).data),
                BailoutReason::FunctionTooBig,
            );
            return false;
        }
        if !Self::run_2::<CommitAssignmentPhase>(this) {
            return false;
        }
        // TODO(chromium:725559): remove this check once
        // we understand the cause of the bug. We keep just the
        // check at the end of the allocation.
        if !verifier.is_null() {
            RegisterAllocatorVerifier::verify_assignment(
                verifier,
                c"Immediately after CommitAssignmentPhase.".as_ptr(),
            );
        }
        if !Self::run_2::<ConnectRangesPhase>(this) {
            return false;
        }
        if !Self::run_2::<ResolveControlFlowPhase>(this) {
            return false;
        }
        if !Self::run_2::<PopulateReferenceMapsPhase>(this) {
            return false;
        }
        if (*V8_FLAGS.p()).turbo_move_optimization.to_bool() {
            if !Self::run_2::<OptimizeMovesPhase>(this) {
                return false;
            }
        }
        Self::trace_sequence(this, c"after register allocation".as_ptr());
        if !verifier.is_null() {
            RegisterAllocatorVerifier::verify_assignment(verifier, c"End of regalloc pipeline.".as_ptr());
            RegisterAllocatorVerifier::verify_gap_moves(verifier);
        }
        if OptimizedCompilationInfo::trace_turbo_json(PipelineData::info((*this).data))
            && !Self::may_have_unverifiable_graph(this)
        {
            rt::object!(tcf = TurboCfgFile::construct(PipelineData::isolate((*this).data)));
            print_as_c1_v_register_allocation_data(
                tcf as *mut basic_ostream,
                &AsC1VRegisterAllocationData::new(
                    c"CodeGen".as_ptr(),
                    PipelineData::register_allocation_data((*this).data),
                ),
            );
        }
        true
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ClearRegisterComponentScope {
    pub data: *mut PipelineData,
}

impl ClearRegisterComponentScope {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { PipelineData::clear_register_component((*this).data); }
}

impl rt::Destroy for ClearRegisterComponentScope {
    #[inline(always)]
    unsafe fn destroy(this: *mut ClearRegisterComponentScope) { ClearRegisterComponentScope::destroy(this) }
}

impl Pipeline {
    pub unsafe fn generate_code_linkage(
        this: *mut Self,
        linkage: *mut Linkage,
        mut osr_helper: shared_ptr<OsrHelper>,
        jump_optimization_info: *mut JumpOptimizationInfo,
        profile: *const ProfileDataFromFile,
        initial_graph_hash: i32,
    ) -> bool {
        let _osr_helper = rt::guard(&raw mut osr_helper);
        // Run code generation. If we optimize jumps, we repeat this a second time.
        PipelineData::initialize_codegen_component(
            Self::data(this),
            <shared_ptr<OsrHelper>>::new_copy(osr_helper),
            jump_optimization_info,
        );
        rt::scoped!(
            ClearComponentsOnFailureScope,
            clear_on_failure = ClearComponentsOnFailureScope::new(Self::data(this))
        );
        // Perform instruction selection and register allocation.
        if !Self::prepare_for_instruction_selection(this, profile) {
            return false;
        }
        if !Self::select_instructions(this, linkage) {
            return false;
        }
        if !Self::allocate_registers(this, Linkage::get_incoming_descriptor(linkage)) {
            return false;
        }
        if !Self::assemble_code(this, linkage) {
            return false;
        }
        if (*V8_FLAGS.p()).turbo_profiling.to_bool() {
            BasicBlockProfilerData::set_hash(
                OptimizedCompilationInfo::profiler_data(Self::info(this)),
                initial_graph_hash,
            );
        }
        if !jump_optimization_info.is_null() && JumpOptimizationInfo::is_optimizable(jump_optimization_info) {
            // Reset data for a second run of instruction selection.
            PipelineData::clear_codegen_component(Self::data(this));
            JumpOptimizationInfo::set_optimizing(jump_optimization_info);
            // Perform instruction selection and register allocation.
            PipelineData::initialize_codegen_component(
                Self::data(this),
                <shared_ptr<OsrHelper>>::new_copy(osr_helper),
                jump_optimization_info,
            );
            if !Self::select_instructions(this, linkage) {
                return false;
            }
            if !Self::allocate_registers(this, Linkage::get_incoming_descriptor(linkage)) {
                return false;
            }
            // Generate the final machine code.
            if !Self::assemble_code(this, linkage) {
                return false;
            }
        }
        ClearComponentsOnFailureScope::mark_succeeded(&raw mut clear_on_failure);
        true
    }
}

impl BuiltinPipeline {
    pub unsafe fn optimize_builtin(this: *mut Self) {
        rt::object!(
            tracing_scope = ContextualVariableScope::<Tracing, Tracing>::construct_from_optimized_compilation_info(
                PipelineData::info(Pipeline::data(this as *const Pipeline))
            )
        );
        check!(
            Pipeline::run::<CsaEarlyMachineOptimizationPhase>(this as *mut Pipeline),
            c"Run<CsaEarlyMachineOptimizationPhase>()"
        );
        check!(Pipeline::run::<CsaLoadEliminationPhase>(this as *mut Pipeline), c"Run<CsaLoadEliminationPhase>()");
        check!(
            Pipeline::run::<CsaLateEscapeAnalysisPhase>(this as *mut Pipeline),
            c"Run<CsaLateEscapeAnalysisPhase>()"
        );
        check!(Pipeline::run::<CsaBranchEliminationPhase>(this as *mut Pipeline), c"Run<CsaBranchEliminationPhase>()");
        if !Isolate::builtins_effects_analyzer(PipelineData::isolate(Pipeline::data(this as *const Pipeline))).is_null()
        {
            // Effect computations has to run before CsaMemoryOptimizationPhase, so that
            // Allocate aren't lowered to builtin calls.
            check!(
                Pipeline::run::<CsaEffectsComputationPhase>(this as *mut Pipeline),
                c"Run<CsaEffectsComputationPhase>()"
            );
        }
        check!(
            Pipeline::run::<CsaMemoryOptimizationPhase>(this as *mut Pipeline),
            c"Run<CsaMemoryOptimizationPhase>()"
        );
        check!(
            Pipeline::run::<CodeEliminationAndSimplificationPhase>(this as *mut Pipeline),
            c"Run<CodeEliminationAndSimplificationPhase>()"
        );
        if (*V8_FLAGS.p()).turboshaft_enable_debug_features.to_bool() {
            check!(
                Pipeline::run::<DebugFeatureLoweringPhase>(this as *mut Pipeline),
                c"Run<DebugFeatureLoweringPhase>()"
            );
        }
    }
}

impl Pipeline {
    pub unsafe fn create_graph_from_turbofan(
        this: *mut Self,
        turbofan_data: *mut TFPipelineData,
        mut linkage: *mut Linkage,
    ) -> bool {
        rt::object!(
            scope = UnparkedScopeIfNeeded::construct(
                PipelineData::broker((*this).data),
                FlagValues::TURBOSHAFT_TRACE_REDUCTION.to_bool() || FlagValues::TURBOSHAFT_TRACE_EMITTED.to_bool()
            )
        );
        rt::object!(
            tracing_scope = ContextualVariableScope::<Tracing, Tracing>::construct_from_optimized_compilation_info(
                PipelineData::info((*this).data)
            )
        );
        let source_positions = TFPipelineData::source_positions(turbofan_data);
        let node_origins = TFPipelineData::node_origins(turbofan_data);
        // Save the schedule before releasing the graph zone.
        let mut schedule = TFPipelineData::schedule(turbofan_data);
        TFPipelineData::reset_schedule(turbofan_data);
        {
            rt::temp!(t, ZoneWithName);
            PipelineData::initialize_graph_component_with_graph_zone(
                (*this).data,
                {
                    TFPipelineData::release_graph_zone(t.p(), turbofan_data);
                    t.live()
                },
                source_positions,
                node_origins,
                GraphOrigin::CreatedFromTurbofan,
            );
        }
        let mut bailout = Self::run_build_graph_phase(this, &raw mut schedule, &raw mut linkage);
        if bailout.to_bool() {
            OptimizedCompilationInfo::abort_optimization(
                Self::info(this),
                *optional::<BailoutReason>::deref_mut(&raw mut bailout),
            );
            return false;
        }
        true
    }
}
