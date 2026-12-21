// Copyright 2024 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/turboshaft/pipelines.cc, src/compiler/turboshaft/pipelines.h

use crate::include::v8_internal::KB;
use crate::lib::ios::ios_base;
use crate::lib::memory::{allocator, default_delete, shared_ptr, unique_ptr};
use crate::lib::optional::optional_2;
use crate::lib::ostream::{print_str, print_string};
use crate::lib::sstream::ostringstream;
use crate::lib::string::string;
use crate::lib::string_view::string_view;
use crate::src::base::contextual::ContextualVariableScope;
use crate::src::base::hashing::{hash_combine_with_2_args, hash_combine_with_4_args};
use crate::src::base::logging::{check, check_eq};
use crate::src::base::synchronization_point_support::synchronization_point;
use crate::src::builtins::builtins::Builtins;
use crate::src::builtins::profile_data_reader::ProfileDataFromFile;
use crate::src::codegen::assembler::JumpOptimizationInfo;
use crate::src::codegen::bailout_reason::BailoutReason;
use crate::src::codegen::optimized_compilation_info::OptimizedCompilationInfo;
use crate::src::codegen::register_configuration::RegisterConfiguration;
use crate::src::codegen::x64::register_x64::FP_ALIASING;
use crate::src::common::globals::{AliasingKind, CachedTieringDecision, SYSTEM_POINTER_SIZE};
use crate::src::compiler::backend::instruction::print_instruction_sequence;
use crate::src::compiler::backend::register_allocator_verifier::RegisterAllocatorVerifier;
use crate::src::compiler::basic_block_call_graph_profiler::BasicBlockCallGraphProfiler;
use crate::src::compiler::js_heap_broker::UnparkedScopeIfNeeded;
use crate::src::compiler::linkage::{CallDescriptor, Linkage};
use crate::src::compiler::node_origin_table::NodeOriginTablePhaseScope;
use crate::src::compiler::osr::OsrHelper;
use crate::src::compiler::phase::{
    BlockStartsAsJSON, InstructionStartsAsJSON, REGISTER_ALLOCATOR_VERIFIER_ZONE_NAME, TurbolizerCodeOffsetsInfoAsJSON,
    print_block_starts_as_json, print_instruction_starts_as_json, print_turbolizer_code_offsets_info_as_json,
};
use crate::src::compiler::pipeline::print_code;
use crate::src::compiler::pipeline_data::TFPipelineData;
use crate::src::compiler::pipeline_statistics::{PhaseScope, PhaseScopeKind};
use crate::src::compiler::schedule::Schedule;
use crate::src::compiler::turbofan_graph_visualizer::{
    AsC1VRegisterAllocationData, InstructionSequenceAsJSON, RegisterAllocationDataAsJSON, TurboCfgFile, TurboJsonFile,
    json_print_all_bytecode_sources, json_print_all_source_with_positions, print_as_c1_v_register_allocation_data,
    print_instruction_sequence_as_json, print_register_allocation_data_as_json,
};
use crate::src::compiler::turboshaft::assembler::{
    AssemblerLoadStoreSimplificationReducerInstructionSelectionNormalizationReducer,
    AssemblerOpInterfaceLoadStoreSimplificationReducerInstructionSelectionNormalizationReducer, EmitProjectionReducer,
};
use crate::src::compiler::turboshaft::block_instrumentation_phase::BlockInstrumentationPhase;
use crate::src::compiler::turboshaft::build_graph_phase::BuildGraphPhase;
use crate::src::compiler::turboshaft::code_elimination_and_simplification_phase::CodeEliminationAndSimplificationPhase;
use crate::src::compiler::turboshaft::copying_phase::{CopyingPhase0, CopyingPhase2};
use crate::src::compiler::turboshaft::csa_branch_elimination_phase::CsaBranchEliminationPhase;
use crate::src::compiler::turboshaft::csa_early_machine_optimization_phase::CsaEarlyMachineOptimizationPhase;
use crate::src::compiler::turboshaft::csa_effects_computation::CsaEffectsComputationPhase;
use crate::src::compiler::turboshaft::csa_late_escape_analysis_phase::CsaLateEscapeAnalysisPhase;
use crate::src::compiler::turboshaft::csa_load_elimination_phase::CsaLoadEliminationPhase;
use crate::src::compiler::turboshaft::csa_memory_optimization_phase::CsaMemoryOptimizationPhase;
use crate::src::compiler::turboshaft::debug_feature_lowering_phase::DebugFeatureLoweringPhase;
use crate::src::compiler::turboshaft::decompression_optimization_phase::DecompressionOptimizationPhase;
use crate::src::compiler::turboshaft::graph::{GraphOrigin, print_graph};
use crate::src::compiler::turboshaft::instruction_selection_normalization_reducer::InstructionSelectionNormalizationReducer;
use crate::src::compiler::turboshaft::instruction_selection_phase::{
    InstructionSelectionPhase, ProfileApplicationPhase, SpecialRPOSchedulingPhase,
};
use crate::src::compiler::turboshaft::int64_lowering_phase::Int64LoweringPhase;
use crate::src::compiler::turboshaft::load_elimination_phase::LoadEliminationPhase;
use crate::src::compiler::turboshaft::load_store_simplification_reducer::LoadStoreSimplificationReducer;
use crate::src::compiler::turboshaft::loop_optimization_phase::LoopOptimizationPhase;
use crate::src::compiler::turboshaft::loop_peeling_phase::LoopPeelingPhase;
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
    ResolvePhisPhase,
};
use crate::src::compiler::turboshaft::tracing::Tracing;
use crate::src::compiler::turboshaft::turbolev_frontend_pipeline::TurbolevFrontendPipeline;
use crate::src::compiler::turboshaft::turbolev_graph_builder::TurbolevGraphBuildingPhase;
use crate::src::compiler::turboshaft::type_assertions_phase::TypeAssertionsPhase;
use crate::src::compiler::turboshaft::typed_optimizations_phase::TypedOptimizationsPhase;
use crate::src::compiler::turboshaft::wasm_dead_code_elimination_phase::WasmDeadCodeEliminationPhase;
use crate::src::compiler::turboshaft::wasm_gc_optimize_phase::WasmGCOptimizePhase;
use crate::src::compiler::turboshaft::wasm_in_js_inlining_phase::WasmInJSInliningPhase;
use crate::src::compiler::turboshaft::wasm_lowering_phase::WasmLoweringPhase;
use crate::src::compiler::turboshaft::wasm_optimize_phase::WasmOptimizePhase;
use crate::src::compiler::turboshaft::wasm_revec_phase::WasmRevecPhase;
use crate::src::compiler::turboshaft::zone_with_name::ZoneWithName;
use crate::src::copies::base::hashing::hash_combine;
use crate::src::copies::lib::ostream::endl_plain;
use crate::src::diagnostics::basic_block_profiler::BasicBlockProfiler;
use crate::src::diagnostics::code_tracer::{CodeTracer, StreamScope};
use crate::src::flags::flags::{FlagValues, V8_FLAGS};
use crate::src::handles::handles::{DirectHandle, Handle_2};
use crate::src::handles::maybe_handles::MaybeHandle;
use crate::src::maglev::maglev_graph::Graph;
use crate::src::maglev::maglev_graph_labeller::MaglevGraphLabellerScope;
use crate::src::objects::code::Code;
use crate::src::zone::zone::Zone;
use rt::{Place as _, Ptr, Text as _};

pub static TEMP_ZONE_NAME: rt::Const<[i8; 10]> = rt::Const::new(rt::chars(b"temp-zone"));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SimplificationAndNormalizationPhase {
    pub _empty: u8,
}

impl SimplificationAndNormalizationPhase {
    #[inline]
    pub unsafe fn phase_name() -> Ptr<i8> { c"V8.TFTurboshaftSimplificationAndNormalization".p() }

    #[inline]
    pub unsafe fn synchronization_point_name() -> string_view {
        string_view::of(c"TurboshaftSimplificationAndNormalization")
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
    pub data: Ptr<PipelineData>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ClearComponentsOnFailureScope {
    pub data: Ptr<PipelineData>,
    pub succeeded: bool,
}

impl ClearComponentsOnFailureScope {
    #[inline]
    pub unsafe fn new(data: Ptr<PipelineData>) -> Self { Self { data, succeeded: false } }

    #[inline]
    pub unsafe fn destroy(&self) {
        if self.succeeded {
            return;
        }
        self.data.clear_all_components();
        if !self.data.broker().is_null() {
            rt::object!(scope = UnparkedScopeIfNeeded::construct(self.data.broker(), true));
            self.data.broker().detach_canonical_handles_optimized_compilation_info(self.data.info());
        }
    }

    #[inline]
    pub unsafe fn mark_succeeded(&self) { self.m().succeeded = true; }
}

impl rt::Destroy for ClearComponentsOnFailureScope {
    #[inline(always)]
    unsafe fn destroy(this: *mut ClearComponentsOnFailureScope) { ClearComponentsOnFailureScope::destroy(&*this) }
}

impl Pipeline {
    /// TODO(dmercadier): remove Linkage for the arguments here and make it an
    /// input to the PipelineData constructor instead.
    #[inline]
    pub unsafe fn new(data: Ptr<PipelineData>, linkage: Ptr<Linkage>) -> Self {
        let this = Self { data };
        rt::dcheck!(data.linkage().is_null());
        this.data.set_linkage(linkage);
        this
    }

    #[inline]
    // DCHECK_NULL(data->linkage());
    pub unsafe fn new_no_linkage(data: Ptr<PipelineData>, p2: NoLinkage) -> Self { Self { data } }

    #[inline]
    pub unsafe fn destroy(&self) { self.data.set_linkage(Ptr::null()); }

    #[inline]
    pub unsafe fn data(&self) -> Ptr<PipelineData> { self.data }

    #[inline]
    pub unsafe fn begin_phase_kind(&self, phase_kind_name: Ptr<i8>) {
        let statistics = self.data().pipeline_statistics();
        if !statistics.is_null() {
            statistics.begin_phase_kind(phase_kind_name);
        }
    }

    #[inline]
    pub unsafe fn end_phase_kind(&self) {
        let statistics = self.data().pipeline_statistics();
        if !statistics.is_null() {
            statistics.end_phase_kind();
        }
    }

    #[inline]
    pub unsafe fn run_linear_scan_allocator_allocate_fp_registers_phase(&self) -> bool {
        // Setup run scope.
        let _phase_scope =
            rt::scoped(PhaseScope::new(self.data.pipeline_statistics(), AllocateFPRegistersPhase::phase_name()));
        rt::scoped!(
            ZoneWithName,
            temp_zone = ZoneWithName::new(self.data.zone_stats(), AllocateFPRegistersPhase::phase_name(), false)
        );
        rt::object!(
            origin_scope =
                NodeOriginTablePhaseScope::construct(self.data.node_origins(), AllocateFPRegistersPhase::phase_name())
        );
        let phase = rt::room!(AllocateFPRegistersPhase);
        synchronization_point!(AllocateFPRegistersPhase::synchronization_point_name());
        phase.run(self.data, temp_zone.to_zone_ptr());
        !self.data.info().was_cancelled()
    }

    #[inline]
    pub unsafe fn run_linear_scan_allocator_allocate_general_registers_phase(&self) -> bool {
        // Setup run scope.
        let _phase_scope =
            rt::scoped(PhaseScope::new(self.data.pipeline_statistics(), AllocateGeneralRegistersPhase::phase_name()));
        rt::scoped!(
            ZoneWithName,
            temp_zone = ZoneWithName::new(self.data.zone_stats(), AllocateGeneralRegistersPhase::phase_name(), false)
        );
        rt::object!(
            origin_scope = NodeOriginTablePhaseScope::construct(
                self.data.node_origins(),
                AllocateGeneralRegistersPhase::phase_name()
            )
        );
        let phase = rt::room!(AllocateGeneralRegistersPhase);
        synchronization_point!(AllocateGeneralRegistersPhase::synchronization_point_name());
        phase.run(self.data, temp_zone.to_zone_ptr());
        !self.data.info().was_cancelled()
    }

    #[inline]
    pub unsafe fn run_linear_scan_allocator_allocate_simd128_registers_phase(&self) -> bool {
        // Setup run scope.
        let _phase_scope =
            rt::scoped(PhaseScope::new(self.data.pipeline_statistics(), AllocateSimd128RegistersPhase::phase_name()));
        rt::scoped!(
            ZoneWithName,
            temp_zone = ZoneWithName::new(self.data.zone_stats(), AllocateSimd128RegistersPhase::phase_name(), false)
        );
        rt::object!(
            origin_scope = NodeOriginTablePhaseScope::construct(
                self.data.node_origins(),
                AllocateSimd128RegistersPhase::phase_name()
            )
        );
        let phase = rt::room!(AllocateSimd128RegistersPhase);
        synchronization_point!(AllocateSimd128RegistersPhase::synchronization_point_name());
        phase.run(self.data, temp_zone.to_zone_ptr());
        !self.data.info().was_cancelled()
    }

    #[inline]
    pub unsafe fn run_assemble_code_phase(&self) -> bool {
        // Setup run scope.
        let _phase_scope =
            rt::scoped(PhaseScope::new(self.data.pipeline_statistics(), AssembleCodePhase::phase_name()));
        rt::scoped!(
            ZoneWithName,
            temp_zone = ZoneWithName::new(self.data.zone_stats(), AssembleCodePhase::phase_name(), false)
        );
        rt::object!(
            origin_scope =
                NodeOriginTablePhaseScope::construct(self.data.node_origins(), AssembleCodePhase::phase_name())
        );
        let phase = rt::room!(AssembleCodePhase);
        synchronization_point!(AssembleCodePhase::synchronization_point_name());
        phase.run(self.data, temp_zone.to_zone_ptr());
        !self.data.info().was_cancelled()
    }

    #[inline]
    pub unsafe fn run_assign_spill_slots_phase(&self) -> bool {
        // Setup run scope.
        let _phase_scope =
            rt::scoped(PhaseScope::new(self.data.pipeline_statistics(), AssignSpillSlotsPhase::phase_name()));
        rt::scoped!(
            ZoneWithName,
            temp_zone = ZoneWithName::new(self.data.zone_stats(), AssignSpillSlotsPhase::phase_name(), false)
        );
        rt::object!(
            origin_scope =
                NodeOriginTablePhaseScope::construct(self.data.node_origins(), AssignSpillSlotsPhase::phase_name())
        );
        let phase = rt::room!(AssignSpillSlotsPhase);
        synchronization_point!(AssignSpillSlotsPhase::synchronization_point_name());
        phase.run(self.data, temp_zone.to_zone_ptr());
        !self.data.info().was_cancelled()
    }

    #[inline]
    pub unsafe fn run_block_instrumentation_phase(&self) -> bool {
        // Setup run scope.
        let _phase_scope =
            rt::scoped(PhaseScope::new(self.data.pipeline_statistics(), BlockInstrumentationPhase::phase_name()));
        rt::scoped!(
            ZoneWithName,
            temp_zone = ZoneWithName::new(self.data.zone_stats(), BlockInstrumentationPhase::phase_name(), false)
        );
        rt::object!(
            origin_scope =
                NodeOriginTablePhaseScope::construct(self.data.node_origins(), BlockInstrumentationPhase::phase_name())
        );
        let phase = rt::room!(BlockInstrumentationPhase);
        synchronization_point!(BlockInstrumentationPhase::synchronization_point_name());
        phase.run(self.data, temp_zone.to_zone_ptr());
        self.print_graph(BlockInstrumentationPhase::phase_name());
        !self.data.info().was_cancelled()
    }

    #[inline]
    pub unsafe fn run_block_positioning_phase(&self) -> bool {
        // Setup run scope.
        let _phase_scope =
            rt::scoped(PhaseScope::new(self.data.pipeline_statistics(), BlockPositioningPhase::phase_name()));
        rt::scoped!(
            ZoneWithName,
            temp_zone = ZoneWithName::new(self.data.zone_stats(), BlockPositioningPhase::phase_name(), false)
        );
        rt::object!(
            origin_scope =
                NodeOriginTablePhaseScope::construct(self.data.node_origins(), BlockPositioningPhase::phase_name())
        );
        let phase = rt::room!(BlockPositioningPhase);
        synchronization_point!(BlockPositioningPhase::synchronization_point_name());
        phase.run(self.data, temp_zone.to_zone_ptr());
        !self.data.info().was_cancelled()
    }

    #[inline]
    pub unsafe fn run_build_graph_phase(
        &self,
        args: Ptr<Ptr<Schedule>>,
        args_2: Ptr<Ptr<Linkage>>,
    ) -> optional_2<BailoutReason> {
        // Setup run scope.
        let _phase_scope = rt::scoped(PhaseScope::new(self.data.pipeline_statistics(), BuildGraphPhase::phase_name()));
        rt::scoped!(
            ZoneWithName,
            temp_zone = ZoneWithName::new(self.data.zone_stats(), BuildGraphPhase::phase_name(), false)
        );
        rt::object!(
            origin_scope =
                NodeOriginTablePhaseScope::construct(self.data.node_origins(), BuildGraphPhase::phase_name())
        );
        let phase = rt::room!(BuildGraphPhase);
        synchronization_point!(BuildGraphPhase::synchronization_point_name());
        let result = phase.run(self.data, temp_zone.to_zone_ptr(), *args, *args_2);
        self.print_graph(BuildGraphPhase::phase_name());
        if self.data.info().was_cancelled() { optional_2::from_value(BailoutReason::Cancelled) } else { result }
    }

    #[inline]
    pub unsafe fn run_build_live_range_bundles_phase(&self) -> bool {
        // Setup run scope.
        let _phase_scope =
            rt::scoped(PhaseScope::new(self.data.pipeline_statistics(), BuildLiveRangeBundlesPhase::phase_name()));
        rt::scoped!(
            ZoneWithName,
            temp_zone = ZoneWithName::new(self.data.zone_stats(), BuildLiveRangeBundlesPhase::phase_name(), false)
        );
        rt::object!(
            origin_scope = NodeOriginTablePhaseScope::construct(
                self.data.node_origins(),
                BuildLiveRangeBundlesPhase::phase_name()
            )
        );
        let phase = rt::room!(BuildLiveRangeBundlesPhase);
        synchronization_point!(BuildLiveRangeBundlesPhase::synchronization_point_name());
        phase.run(self.data, temp_zone.to_zone_ptr());
        !self.data.info().was_cancelled()
    }

    #[inline]
    pub unsafe fn run_build_live_ranges_phase(&self) -> bool {
        // Setup run scope.
        let _phase_scope =
            rt::scoped(PhaseScope::new(self.data.pipeline_statistics(), BuildLiveRangesPhase::phase_name()));
        rt::scoped!(
            ZoneWithName,
            temp_zone = ZoneWithName::new(self.data.zone_stats(), BuildLiveRangesPhase::phase_name(), false)
        );
        rt::object!(
            origin_scope =
                NodeOriginTablePhaseScope::construct(self.data.node_origins(), BuildLiveRangesPhase::phase_name())
        );
        let phase = rt::room!(BuildLiveRangesPhase);
        synchronization_point!(BuildLiveRangesPhase::synchronization_point_name());
        phase.run(self.data, temp_zone.to_zone_ptr());
        !self.data.info().was_cancelled()
    }

    #[inline]
    pub unsafe fn run_code_elimination_and_simplification_phase(&self) -> bool {
        // Setup run scope.
        let _phase_scope = rt::scoped(PhaseScope::new(
            self.data.pipeline_statistics(),
            CodeEliminationAndSimplificationPhase::phase_name(),
        ));
        rt::scoped!(
            ZoneWithName,
            temp_zone =
                ZoneWithName::new(self.data.zone_stats(), CodeEliminationAndSimplificationPhase::phase_name(), false)
        );
        rt::object!(
            origin_scope = NodeOriginTablePhaseScope::construct(
                self.data.node_origins(),
                CodeEliminationAndSimplificationPhase::phase_name()
            )
        );
        let phase = rt::room!(CodeEliminationAndSimplificationPhase);
        synchronization_point!(CodeEliminationAndSimplificationPhase::synchronization_point_name());
        phase.run(self.data, temp_zone.to_zone_ptr());
        self.print_graph(CodeEliminationAndSimplificationPhase::phase_name());
        !self.data.info().was_cancelled()
    }

    #[inline]
    pub unsafe fn run_commit_assignment_phase(&self) -> bool {
        // Setup run scope.
        let _phase_scope =
            rt::scoped(PhaseScope::new(self.data.pipeline_statistics(), CommitAssignmentPhase::phase_name()));
        rt::scoped!(
            ZoneWithName,
            temp_zone = ZoneWithName::new(self.data.zone_stats(), CommitAssignmentPhase::phase_name(), false)
        );
        rt::object!(
            origin_scope =
                NodeOriginTablePhaseScope::construct(self.data.node_origins(), CommitAssignmentPhase::phase_name())
        );
        let phase = rt::room!(CommitAssignmentPhase);
        synchronization_point!(CommitAssignmentPhase::synchronization_point_name());
        phase.run(self.data, temp_zone.to_zone_ptr());
        !self.data.info().was_cancelled()
    }

    #[inline]
    pub unsafe fn run_connect_ranges_phase(&self) -> bool {
        // Setup run scope.
        let _phase_scope =
            rt::scoped(PhaseScope::new(self.data.pipeline_statistics(), ConnectRangesPhase::phase_name()));
        rt::scoped!(
            ZoneWithName,
            temp_zone = ZoneWithName::new(self.data.zone_stats(), ConnectRangesPhase::phase_name(), false)
        );
        rt::object!(
            origin_scope =
                NodeOriginTablePhaseScope::construct(self.data.node_origins(), ConnectRangesPhase::phase_name())
        );
        let phase = rt::room!(ConnectRangesPhase);
        synchronization_point!(ConnectRangesPhase::synchronization_point_name());
        phase.run(self.data, temp_zone.to_zone_ptr());
        !self.data.info().was_cancelled()
    }

    #[inline]
    pub unsafe fn run_csa_branch_elimination_phase(&self) -> bool {
        // Setup run scope.
        let _phase_scope =
            rt::scoped(PhaseScope::new(self.data.pipeline_statistics(), CsaBranchEliminationPhase::phase_name()));
        rt::scoped!(
            ZoneWithName,
            temp_zone = ZoneWithName::new(self.data.zone_stats(), CsaBranchEliminationPhase::phase_name(), false)
        );
        rt::object!(
            origin_scope =
                NodeOriginTablePhaseScope::construct(self.data.node_origins(), CsaBranchEliminationPhase::phase_name())
        );
        let phase = rt::room!(CsaBranchEliminationPhase);
        synchronization_point!(CsaBranchEliminationPhase::synchronization_point_name());
        phase.run(self.data, temp_zone.to_zone_ptr());
        self.print_graph(CsaBranchEliminationPhase::phase_name());
        !self.data.info().was_cancelled()
    }

    #[inline]
    pub unsafe fn run_csa_early_machine_optimization_phase(&self) -> bool {
        // Setup run scope.
        let _phase_scope = rt::scoped(PhaseScope::new(
            self.data.pipeline_statistics(),
            CsaEarlyMachineOptimizationPhase::phase_name(),
        ));
        rt::scoped!(
            ZoneWithName,
            temp_zone =
                ZoneWithName::new(self.data.zone_stats(), CsaEarlyMachineOptimizationPhase::phase_name(), false)
        );
        rt::object!(
            origin_scope = NodeOriginTablePhaseScope::construct(
                self.data.node_origins(),
                CsaEarlyMachineOptimizationPhase::phase_name()
            )
        );
        let phase = rt::room!(CsaEarlyMachineOptimizationPhase);
        synchronization_point!(CsaEarlyMachineOptimizationPhase::synchronization_point_name());
        phase.run(self.data, temp_zone.to_zone_ptr());
        self.print_graph(CsaEarlyMachineOptimizationPhase::phase_name());
        !self.data.info().was_cancelled()
    }

    #[inline]
    pub unsafe fn run_csa_effects_computation_phase(&self) -> bool {
        // Setup run scope.
        let _phase_scope =
            rt::scoped(PhaseScope::new(self.data.pipeline_statistics(), CsaEffectsComputationPhase::phase_name()));
        rt::scoped!(
            ZoneWithName,
            temp_zone = ZoneWithName::new(self.data.zone_stats(), CsaEffectsComputationPhase::phase_name(), false)
        );
        rt::object!(
            origin_scope = NodeOriginTablePhaseScope::construct(
                self.data.node_origins(),
                CsaEffectsComputationPhase::phase_name()
            )
        );
        let phase = rt::room!(CsaEffectsComputationPhase);
        synchronization_point!(CsaEffectsComputationPhase::synchronization_point_name());
        phase.run(self.data, temp_zone.to_zone_ptr());
        self.print_graph(CsaEffectsComputationPhase::phase_name());
        !self.data.info().was_cancelled()
    }

    #[inline]
    pub unsafe fn run_csa_late_escape_analysis_phase(&self) -> bool {
        // Setup run scope.
        let _phase_scope =
            rt::scoped(PhaseScope::new(self.data.pipeline_statistics(), CsaLateEscapeAnalysisPhase::phase_name()));
        rt::scoped!(
            ZoneWithName,
            temp_zone = ZoneWithName::new(self.data.zone_stats(), CsaLateEscapeAnalysisPhase::phase_name(), false)
        );
        rt::object!(
            origin_scope = NodeOriginTablePhaseScope::construct(
                self.data.node_origins(),
                CsaLateEscapeAnalysisPhase::phase_name()
            )
        );
        let phase = rt::room!(CsaLateEscapeAnalysisPhase);
        synchronization_point!(CsaLateEscapeAnalysisPhase::synchronization_point_name());
        phase.run(self.data, temp_zone.to_zone_ptr());
        self.print_graph(CsaLateEscapeAnalysisPhase::phase_name());
        !self.data.info().was_cancelled()
    }

    #[inline]
    pub unsafe fn run_csa_load_elimination_phase(&self) -> bool {
        // Setup run scope.
        let _phase_scope =
            rt::scoped(PhaseScope::new(self.data.pipeline_statistics(), CsaLoadEliminationPhase::phase_name()));
        rt::scoped!(
            ZoneWithName,
            temp_zone = ZoneWithName::new(self.data.zone_stats(), CsaLoadEliminationPhase::phase_name(), false)
        );
        rt::object!(
            origin_scope =
                NodeOriginTablePhaseScope::construct(self.data.node_origins(), CsaLoadEliminationPhase::phase_name())
        );
        let phase = rt::room!(CsaLoadEliminationPhase);
        synchronization_point!(CsaLoadEliminationPhase::synchronization_point_name());
        phase.run(self.data, temp_zone.to_zone_ptr());
        self.print_graph(CsaLoadEliminationPhase::phase_name());
        !self.data.info().was_cancelled()
    }

    #[inline]
    pub unsafe fn run_csa_memory_optimization_phase(&self) -> bool {
        // Setup run scope.
        let _phase_scope =
            rt::scoped(PhaseScope::new(self.data.pipeline_statistics(), CsaMemoryOptimizationPhase::phase_name()));
        rt::scoped!(
            ZoneWithName,
            temp_zone = ZoneWithName::new(self.data.zone_stats(), CsaMemoryOptimizationPhase::phase_name(), false)
        );
        rt::object!(
            origin_scope = NodeOriginTablePhaseScope::construct(
                self.data.node_origins(),
                CsaMemoryOptimizationPhase::phase_name()
            )
        );
        let phase = rt::room!(CsaMemoryOptimizationPhase);
        synchronization_point!(CsaMemoryOptimizationPhase::synchronization_point_name());
        phase.run(self.data, temp_zone.to_zone_ptr());
        self.print_graph(CsaMemoryOptimizationPhase::phase_name());
        !self.data.info().was_cancelled()
    }

    #[inline]
    pub unsafe fn run_debug_feature_lowering_phase(&self) -> bool {
        // Setup run scope.
        let _phase_scope =
            rt::scoped(PhaseScope::new(self.data.pipeline_statistics(), DebugFeatureLoweringPhase::phase_name()));
        rt::scoped!(
            ZoneWithName,
            temp_zone = ZoneWithName::new(self.data.zone_stats(), DebugFeatureLoweringPhase::phase_name(), false)
        );
        rt::object!(
            origin_scope =
                NodeOriginTablePhaseScope::construct(self.data.node_origins(), DebugFeatureLoweringPhase::phase_name())
        );
        let phase = rt::room!(DebugFeatureLoweringPhase);
        synchronization_point!(DebugFeatureLoweringPhase::synchronization_point_name());
        phase.run(self.data, temp_zone.to_zone_ptr());
        self.print_graph(DebugFeatureLoweringPhase::phase_name());
        !self.data.info().was_cancelled()
    }

    #[inline]
    pub unsafe fn run_decompression_optimization_phase(&self) -> bool {
        // Setup run scope.
        let _phase_scope =
            rt::scoped(PhaseScope::new(self.data.pipeline_statistics(), DecompressionOptimizationPhase::phase_name()));
        rt::scoped!(
            ZoneWithName,
            temp_zone = ZoneWithName::new(self.data.zone_stats(), DecompressionOptimizationPhase::phase_name(), false)
        );
        rt::object!(
            origin_scope = NodeOriginTablePhaseScope::construct(
                self.data.node_origins(),
                DecompressionOptimizationPhase::phase_name()
            )
        );
        let phase = rt::room!(DecompressionOptimizationPhase);
        synchronization_point!(DecompressionOptimizationPhase::synchronization_point_name());
        phase.run(self.data, temp_zone.to_zone_ptr());
        self.print_graph(DecompressionOptimizationPhase::phase_name());
        !self.data.info().was_cancelled()
    }

    #[inline]
    pub unsafe fn run_finalize_code_phase(&self) -> bool {
        // Setup run scope.
        let _phase_scope =
            rt::scoped(PhaseScope::new(self.data.pipeline_statistics(), FinalizeCodePhase::phase_name()));
        rt::scoped!(
            ZoneWithName,
            temp_zone = ZoneWithName::new(self.data.zone_stats(), FinalizeCodePhase::phase_name(), false)
        );
        rt::object!(
            origin_scope =
                NodeOriginTablePhaseScope::construct(self.data.node_origins(), FinalizeCodePhase::phase_name())
        );
        let phase = rt::room!(FinalizeCodePhase);
        synchronization_point!(FinalizeCodePhase::synchronization_point_name());
        phase.run(self.data, temp_zone.to_zone_ptr());
        !self.data.info().was_cancelled()
    }

    #[inline]
    pub unsafe fn run_frame_elision_phase(&self) -> bool {
        // Setup run scope.
        let _phase_scope =
            rt::scoped(PhaseScope::new(self.data.pipeline_statistics(), FrameElisionPhase::phase_name()));
        rt::scoped!(
            ZoneWithName,
            temp_zone = ZoneWithName::new(self.data.zone_stats(), FrameElisionPhase::phase_name(), false)
        );
        rt::object!(
            origin_scope =
                NodeOriginTablePhaseScope::construct(self.data.node_origins(), FrameElisionPhase::phase_name())
        );
        let phase = rt::room!(FrameElisionPhase);
        synchronization_point!(FrameElisionPhase::synchronization_point_name());
        phase.run(self.data, temp_zone.to_zone_ptr());
        !self.data.info().was_cancelled()
    }

    #[inline]
    pub unsafe fn run_instruction_selection_phase(
        &self,
        args: Ptr<Ptr<CallDescriptor>>,
        args_2: Ptr<Ptr<Linkage>>,
        args_3: Ptr<Ptr<CodeTracer>>,
    ) -> optional_2<BailoutReason> {
        // Setup run scope.
        let _phase_scope =
            rt::scoped(PhaseScope::new(self.data.pipeline_statistics(), InstructionSelectionPhase::phase_name()));
        rt::scoped!(
            ZoneWithName,
            temp_zone = ZoneWithName::new(self.data.zone_stats(), InstructionSelectionPhase::phase_name(), false)
        );
        rt::object!(
            origin_scope =
                NodeOriginTablePhaseScope::construct(self.data.node_origins(), InstructionSelectionPhase::phase_name())
        );
        let phase = rt::room!(InstructionSelectionPhase);
        synchronization_point!(InstructionSelectionPhase::synchronization_point_name());
        let result = phase.run(self.data, temp_zone.to_zone_ptr(), *args, *args_2, *args_3);
        if self.data.info().was_cancelled() { optional_2::from_value(BailoutReason::Cancelled) } else { result }
    }

    #[inline]
    pub unsafe fn run_int64_lowering_phase(&self) -> bool {
        // Setup run scope.
        let _phase_scope =
            rt::scoped(PhaseScope::new(self.data.pipeline_statistics(), Int64LoweringPhase::phase_name()));
        rt::scoped!(
            ZoneWithName,
            temp_zone = ZoneWithName::new(self.data.zone_stats(), Int64LoweringPhase::phase_name(), false)
        );
        rt::object!(
            origin_scope =
                NodeOriginTablePhaseScope::construct(self.data.node_origins(), Int64LoweringPhase::phase_name())
        );
        let phase = rt::room!(Int64LoweringPhase);
        synchronization_point!(Int64LoweringPhase::synchronization_point_name());
        phase.run(self.data, temp_zone.to_zone_ptr());
        self.print_graph(Int64LoweringPhase::phase_name());
        !self.data.info().was_cancelled()
    }

    #[inline]
    pub unsafe fn run_jump_threading_phase(&self) -> bool {
        // Setup run scope.
        let _phase_scope =
            rt::scoped(PhaseScope::new(self.data.pipeline_statistics(), JumpThreadingPhase::phase_name()));
        rt::scoped!(
            ZoneWithName,
            temp_zone = ZoneWithName::new(self.data.zone_stats(), JumpThreadingPhase::phase_name(), false)
        );
        rt::object!(
            origin_scope =
                NodeOriginTablePhaseScope::construct(self.data.node_origins(), JumpThreadingPhase::phase_name())
        );
        let phase = rt::room!(JumpThreadingPhase);
        synchronization_point!(JumpThreadingPhase::synchronization_point_name());
        phase.run(self.data, temp_zone.to_zone_ptr());
        !self.data.info().was_cancelled()
    }

    #[inline]
    pub unsafe fn run_load_elimination_phase(&self) -> bool {
        // Setup run scope.
        let _phase_scope =
            rt::scoped(PhaseScope::new(self.data.pipeline_statistics(), LoadEliminationPhase::phase_name()));
        rt::scoped!(
            ZoneWithName,
            temp_zone = ZoneWithName::new(self.data.zone_stats(), LoadEliminationPhase::phase_name(), false)
        );
        rt::object!(
            origin_scope =
                NodeOriginTablePhaseScope::construct(self.data.node_origins(), LoadEliminationPhase::phase_name())
        );
        let phase = rt::room!(LoadEliminationPhase);
        synchronization_point!(LoadEliminationPhase::synchronization_point_name());
        phase.run(self.data, temp_zone.to_zone_ptr());
        self.print_graph(LoadEliminationPhase::phase_name());
        !self.data.info().was_cancelled()
    }

    #[inline]
    pub unsafe fn run_loop_optimization_phase(&self) -> bool {
        // Setup run scope.
        let _phase_scope =
            rt::scoped(PhaseScope::new(self.data.pipeline_statistics(), LoopOptimizationPhase::phase_name()));
        rt::scoped!(
            ZoneWithName,
            temp_zone = ZoneWithName::new(self.data.zone_stats(), LoopOptimizationPhase::phase_name(), false)
        );
        rt::object!(
            origin_scope =
                NodeOriginTablePhaseScope::construct(self.data.node_origins(), LoopOptimizationPhase::phase_name())
        );
        let phase = rt::room!(LoopOptimizationPhase);
        synchronization_point!(LoopOptimizationPhase::synchronization_point_name());
        phase.run(self.data, temp_zone.to_zone_ptr());
        self.print_graph(LoopOptimizationPhase::phase_name());
        !self.data.info().was_cancelled()
    }

    #[inline]
    pub unsafe fn run_loop_peeling_phase(&self) -> bool {
        // Setup run scope.
        let _phase_scope = rt::scoped(PhaseScope::new(self.data.pipeline_statistics(), LoopPeelingPhase::phase_name()));
        rt::scoped!(
            ZoneWithName,
            temp_zone = ZoneWithName::new(self.data.zone_stats(), LoopPeelingPhase::phase_name(), false)
        );
        rt::object!(
            origin_scope =
                NodeOriginTablePhaseScope::construct(self.data.node_origins(), LoopPeelingPhase::phase_name())
        );
        let phase = rt::room!(LoopPeelingPhase);
        synchronization_point!(LoopPeelingPhase::synchronization_point_name());
        phase.run(self.data, temp_zone.to_zone_ptr());
        self.print_graph(LoopPeelingPhase::phase_name());
        !self.data.info().was_cancelled()
    }

    #[inline]
    pub unsafe fn run_loop_unrolling_phase(&self) -> bool {
        // Setup run scope.
        let _phase_scope =
            rt::scoped(PhaseScope::new(self.data.pipeline_statistics(), LoopUnrollingPhase::phase_name()));
        rt::scoped!(
            ZoneWithName,
            temp_zone = ZoneWithName::new(self.data.zone_stats(), LoopUnrollingPhase::phase_name(), false)
        );
        rt::object!(
            origin_scope =
                NodeOriginTablePhaseScope::construct(self.data.node_origins(), LoopUnrollingPhase::phase_name())
        );
        let phase = rt::room!(LoopUnrollingPhase);
        synchronization_point!(LoopUnrollingPhase::synchronization_point_name());
        phase.run(self.data, temp_zone.to_zone_ptr());
        self.print_graph(LoopUnrollingPhase::phase_name());
        !self.data.info().was_cancelled()
    }

    #[inline]
    pub unsafe fn run_machine_lowering_phase(&self) -> bool {
        // Setup run scope.
        let _phase_scope =
            rt::scoped(PhaseScope::new(self.data.pipeline_statistics(), MachineLoweringPhase::phase_name()));
        rt::scoped!(
            ZoneWithName,
            temp_zone = ZoneWithName::new(self.data.zone_stats(), MachineLoweringPhase::phase_name(), false)
        );
        rt::object!(
            origin_scope =
                NodeOriginTablePhaseScope::construct(self.data.node_origins(), MachineLoweringPhase::phase_name())
        );
        let phase = rt::room!(MachineLoweringPhase);
        synchronization_point!(MachineLoweringPhase::synchronization_point_name());
        phase.run(self.data, temp_zone.to_zone_ptr());
        self.print_graph(MachineLoweringPhase::phase_name());
        !self.data.info().was_cancelled()
    }

    #[inline]
    pub unsafe fn run_meet_register_constraints_phase(&self) -> bool {
        // Setup run scope.
        let _phase_scope =
            rt::scoped(PhaseScope::new(self.data.pipeline_statistics(), MeetRegisterConstraintsPhase::phase_name()));
        rt::scoped!(
            ZoneWithName,
            temp_zone = ZoneWithName::new(self.data.zone_stats(), MeetRegisterConstraintsPhase::phase_name(), false)
        );
        rt::object!(
            origin_scope = NodeOriginTablePhaseScope::construct(
                self.data.node_origins(),
                MeetRegisterConstraintsPhase::phase_name()
            )
        );
        let phase = rt::room!(MeetRegisterConstraintsPhase);
        synchronization_point!(MeetRegisterConstraintsPhase::synchronization_point_name());
        phase.run(self.data, temp_zone.to_zone_ptr());
        !self.data.info().was_cancelled()
    }

    #[inline]
    pub unsafe fn run_memory_optimization_phase(&self) -> bool {
        // Setup run scope.
        let _phase_scope =
            rt::scoped(PhaseScope::new(self.data.pipeline_statistics(), MemoryOptimizationPhase::phase_name()));
        rt::scoped!(
            ZoneWithName,
            temp_zone = ZoneWithName::new(self.data.zone_stats(), MemoryOptimizationPhase::phase_name(), false)
        );
        rt::object!(
            origin_scope =
                NodeOriginTablePhaseScope::construct(self.data.node_origins(), MemoryOptimizationPhase::phase_name())
        );
        let phase = rt::room!(MemoryOptimizationPhase);
        synchronization_point!(MemoryOptimizationPhase::synchronization_point_name());
        phase.run(self.data, temp_zone.to_zone_ptr());
        self.print_graph(MemoryOptimizationPhase::phase_name());
        !self.data.info().was_cancelled()
    }

    #[inline]
    pub unsafe fn run_optimize_moves_phase(&self) -> bool {
        // Setup run scope.
        let _phase_scope =
            rt::scoped(PhaseScope::new(self.data.pipeline_statistics(), OptimizeMovesPhase::phase_name()));
        rt::scoped!(
            ZoneWithName,
            temp_zone = ZoneWithName::new(self.data.zone_stats(), OptimizeMovesPhase::phase_name(), false)
        );
        rt::object!(
            origin_scope =
                NodeOriginTablePhaseScope::construct(self.data.node_origins(), OptimizeMovesPhase::phase_name())
        );
        let phase = rt::room!(OptimizeMovesPhase);
        synchronization_point!(OptimizeMovesPhase::synchronization_point_name());
        phase.run(self.data, temp_zone.to_zone_ptr());
        !self.data.info().was_cancelled()
    }

    #[inline]
    pub unsafe fn run_populate_reference_maps_phase(&self) -> bool {
        // Setup run scope.
        let _phase_scope =
            rt::scoped(PhaseScope::new(self.data.pipeline_statistics(), PopulateReferenceMapsPhase::phase_name()));
        rt::scoped!(
            ZoneWithName,
            temp_zone = ZoneWithName::new(self.data.zone_stats(), PopulateReferenceMapsPhase::phase_name(), false)
        );
        rt::object!(
            origin_scope = NodeOriginTablePhaseScope::construct(
                self.data.node_origins(),
                PopulateReferenceMapsPhase::phase_name()
            )
        );
        let phase = rt::room!(PopulateReferenceMapsPhase);
        synchronization_point!(PopulateReferenceMapsPhase::synchronization_point_name());
        phase.run(self.data, temp_zone.to_zone_ptr());
        !self.data.info().was_cancelled()
    }

    #[inline]
    pub unsafe fn run_profile_application_phase(&self, args: Ptr<Ptr<ProfileDataFromFile>>) -> bool {
        // Setup run scope.
        let _phase_scope =
            rt::scoped(PhaseScope::new(self.data.pipeline_statistics(), ProfileApplicationPhase::phase_name()));
        rt::scoped!(
            ZoneWithName,
            temp_zone = ZoneWithName::new(self.data.zone_stats(), ProfileApplicationPhase::phase_name(), false)
        );
        rt::object!(
            origin_scope =
                NodeOriginTablePhaseScope::construct(self.data.node_origins(), ProfileApplicationPhase::phase_name())
        );
        let phase = rt::room!(ProfileApplicationPhase);
        synchronization_point!(ProfileApplicationPhase::synchronization_point_name());
        phase.run(self.data, temp_zone.to_zone_ptr(), *args);
        self.print_graph(ProfileApplicationPhase::phase_name());
        !self.data.info().was_cancelled()
    }

    #[inline]
    pub unsafe fn run_random_rescheduling_phase(&self) -> bool {
        // Setup run scope.
        let _phase_scope =
            rt::scoped(PhaseScope::new(self.data.pipeline_statistics(), RandomReschedulingPhase::phase_name()));
        rt::scoped!(
            ZoneWithName,
            temp_zone = ZoneWithName::new(self.data.zone_stats(), RandomReschedulingPhase::phase_name(), false)
        );
        rt::object!(
            origin_scope =
                NodeOriginTablePhaseScope::construct(self.data.node_origins(), RandomReschedulingPhase::phase_name())
        );
        let phase = rt::room!(RandomReschedulingPhase);
        synchronization_point!(RandomReschedulingPhase::synchronization_point_name());
        phase.run(self.data, temp_zone.to_zone_ptr());
        self.print_graph(RandomReschedulingPhase::phase_name());
        !self.data.info().was_cancelled()
    }

    #[inline]
    pub unsafe fn run_resolve_control_flow_phase(&self) -> bool {
        // Setup run scope.
        let _phase_scope =
            rt::scoped(PhaseScope::new(self.data.pipeline_statistics(), ResolveControlFlowPhase::phase_name()));
        rt::scoped!(
            ZoneWithName,
            temp_zone = ZoneWithName::new(self.data.zone_stats(), ResolveControlFlowPhase::phase_name(), false)
        );
        rt::object!(
            origin_scope =
                NodeOriginTablePhaseScope::construct(self.data.node_origins(), ResolveControlFlowPhase::phase_name())
        );
        let phase = rt::room!(ResolveControlFlowPhase);
        synchronization_point!(ResolveControlFlowPhase::synchronization_point_name());
        phase.run(self.data, temp_zone.to_zone_ptr());
        !self.data.info().was_cancelled()
    }

    #[inline]
    pub unsafe fn run_resolve_phis_phase(&self) -> bool {
        // Setup run scope.
        let _phase_scope = rt::scoped(PhaseScope::new(self.data.pipeline_statistics(), ResolvePhisPhase::phase_name()));
        rt::scoped!(
            ZoneWithName,
            temp_zone = ZoneWithName::new(self.data.zone_stats(), ResolvePhisPhase::phase_name(), false)
        );
        rt::object!(
            origin_scope =
                NodeOriginTablePhaseScope::construct(self.data.node_origins(), ResolvePhisPhase::phase_name())
        );
        let phase = rt::room!(ResolvePhisPhase);
        synchronization_point!(ResolvePhisPhase::synchronization_point_name());
        phase.run(self.data, temp_zone.to_zone_ptr());
        !self.data.info().was_cancelled()
    }

    #[inline]
    pub unsafe fn run_simplification_and_normalization_phase_(&self) -> bool {
        // Setup run scope.
        let _phase_scope = rt::scoped(PhaseScope::new(
            self.data.pipeline_statistics(),
            SimplificationAndNormalizationPhase::phase_name(),
        ));
        rt::scoped!(
            ZoneWithName,
            temp_zone =
                ZoneWithName::new(self.data.zone_stats(), SimplificationAndNormalizationPhase::phase_name(), false)
        );
        rt::object!(
            origin_scope = NodeOriginTablePhaseScope::construct(
                self.data.node_origins(),
                SimplificationAndNormalizationPhase::phase_name()
            )
        );
        let phase = rt::room!(SimplificationAndNormalizationPhase);
        synchronization_point!(SimplificationAndNormalizationPhase::synchronization_point_name());
        phase.run(self.data, temp_zone.to_zone_ptr());
        self.print_graph(SimplificationAndNormalizationPhase::phase_name());
        !self.data.info().was_cancelled()
    }

    #[inline]
    pub unsafe fn run_special_rpo_scheduling_phase(&self) -> bool {
        // Setup run scope.
        let _phase_scope =
            rt::scoped(PhaseScope::new(self.data.pipeline_statistics(), SpecialRPOSchedulingPhase::phase_name()));
        rt::scoped!(
            ZoneWithName,
            temp_zone = ZoneWithName::new(self.data.zone_stats(), SpecialRPOSchedulingPhase::phase_name(), false)
        );
        rt::object!(
            origin_scope =
                NodeOriginTablePhaseScope::construct(self.data.node_origins(), SpecialRPOSchedulingPhase::phase_name())
        );
        let phase = rt::room!(SpecialRPOSchedulingPhase);
        synchronization_point!(SpecialRPOSchedulingPhase::synchronization_point_name());
        phase.run(self.data, temp_zone.to_zone_ptr());
        self.print_graph(SpecialRPOSchedulingPhase::phase_name());
        !self.data.info().was_cancelled()
    }

    #[inline]
    pub unsafe fn run_turbolev_graph_building_phase(&self, args: Ptr<Ptr<Graph>>) -> optional_2<BailoutReason> {
        // Setup run scope.
        let _phase_scope =
            rt::scoped(PhaseScope::new(self.data.pipeline_statistics(), TurbolevGraphBuildingPhase::phase_name()));
        rt::scoped!(
            ZoneWithName,
            temp_zone = ZoneWithName::new(self.data.zone_stats(), TurbolevGraphBuildingPhase::phase_name(), false)
        );
        rt::object!(
            origin_scope = NodeOriginTablePhaseScope::construct(
                self.data.node_origins(),
                TurbolevGraphBuildingPhase::phase_name()
            )
        );
        let phase = rt::room!(TurbolevGraphBuildingPhase);
        synchronization_point!(TurbolevGraphBuildingPhase::synchronization_point_name());
        let result = phase.run(self.data, temp_zone.to_zone_ptr(), *args);
        self.print_graph(TurbolevGraphBuildingPhase::phase_name());
        if self.data.info().was_cancelled() { optional_2::from_value(BailoutReason::Cancelled) } else { result }
    }

    #[inline]
    pub unsafe fn run_type_assertions_phase(&self) -> bool {
        // Setup run scope.
        let _phase_scope =
            rt::scoped(PhaseScope::new(self.data.pipeline_statistics(), TypeAssertionsPhase::phase_name()));
        rt::scoped!(
            ZoneWithName,
            temp_zone = ZoneWithName::new(self.data.zone_stats(), TypeAssertionsPhase::phase_name(), false)
        );
        rt::object!(
            origin_scope =
                NodeOriginTablePhaseScope::construct(self.data.node_origins(), TypeAssertionsPhase::phase_name())
        );
        let phase = rt::room!(TypeAssertionsPhase);
        synchronization_point!(TypeAssertionsPhase::synchronization_point_name());
        phase.run(self.data, temp_zone.to_zone_ptr());
        self.print_graph(TypeAssertionsPhase::phase_name());
        !self.data.info().was_cancelled()
    }

    #[inline]
    pub unsafe fn run_typed_optimizations_phase(&self) -> bool {
        // Setup run scope.
        let _phase_scope =
            rt::scoped(PhaseScope::new(self.data.pipeline_statistics(), TypedOptimizationsPhase::phase_name()));
        rt::scoped!(
            ZoneWithName,
            temp_zone = ZoneWithName::new(self.data.zone_stats(), TypedOptimizationsPhase::phase_name(), false)
        );
        rt::object!(
            origin_scope =
                NodeOriginTablePhaseScope::construct(self.data.node_origins(), TypedOptimizationsPhase::phase_name())
        );
        let phase = rt::room!(TypedOptimizationsPhase);
        synchronization_point!(TypedOptimizationsPhase::synchronization_point_name());
        phase.run(self.data, temp_zone.to_zone_ptr());
        self.print_graph(TypedOptimizationsPhase::phase_name());
        !self.data.info().was_cancelled()
    }

    #[inline]
    pub unsafe fn run_wasm_dead_code_elimination_phase(&self) -> bool {
        // Setup run scope.
        let _phase_scope =
            rt::scoped(PhaseScope::new(self.data.pipeline_statistics(), WasmDeadCodeEliminationPhase::phase_name()));
        rt::scoped!(
            ZoneWithName,
            temp_zone = ZoneWithName::new(self.data.zone_stats(), WasmDeadCodeEliminationPhase::phase_name(), false)
        );
        rt::object!(
            origin_scope = NodeOriginTablePhaseScope::construct(
                self.data.node_origins(),
                WasmDeadCodeEliminationPhase::phase_name()
            )
        );
        let phase = rt::room!(WasmDeadCodeEliminationPhase);
        synchronization_point!(WasmDeadCodeEliminationPhase::synchronization_point_name());
        phase.run(self.data, temp_zone.to_zone_ptr());
        self.print_graph(WasmDeadCodeEliminationPhase::phase_name());
        !self.data.info().was_cancelled()
    }

    #[inline]
    pub unsafe fn run_wasm_gc_optimize_phase(&self) -> bool {
        // Setup run scope.
        let _phase_scope =
            rt::scoped(PhaseScope::new(self.data.pipeline_statistics(), WasmGCOptimizePhase::phase_name()));
        rt::scoped!(
            ZoneWithName,
            temp_zone = ZoneWithName::new(self.data.zone_stats(), WasmGCOptimizePhase::phase_name(), false)
        );
        rt::object!(
            origin_scope =
                NodeOriginTablePhaseScope::construct(self.data.node_origins(), WasmGCOptimizePhase::phase_name())
        );
        let phase = rt::room!(WasmGCOptimizePhase);
        synchronization_point!(WasmGCOptimizePhase::synchronization_point_name());
        phase.run(self.data, temp_zone.to_zone_ptr());
        self.print_graph(WasmGCOptimizePhase::phase_name());
        !self.data.info().was_cancelled()
    }

    #[inline]
    pub unsafe fn run_wasm_in_js_inlining_phase(&self) -> bool {
        // Setup run scope.
        let _phase_scope =
            rt::scoped(PhaseScope::new(self.data.pipeline_statistics(), WasmInJSInliningPhase::phase_name()));
        rt::scoped!(
            ZoneWithName,
            temp_zone = ZoneWithName::new(self.data.zone_stats(), WasmInJSInliningPhase::phase_name(), false)
        );
        rt::object!(
            origin_scope =
                NodeOriginTablePhaseScope::construct(self.data.node_origins(), WasmInJSInliningPhase::phase_name())
        );
        let phase = rt::room!(WasmInJSInliningPhase);
        synchronization_point!(WasmInJSInliningPhase::synchronization_point_name());
        phase.run(self.data, temp_zone.to_zone_ptr());
        self.print_graph(WasmInJSInliningPhase::phase_name());
        !self.data.info().was_cancelled()
    }

    #[inline]
    pub unsafe fn run_wasm_lowering_phase(&self) -> bool {
        // Setup run scope.
        let _phase_scope =
            rt::scoped(PhaseScope::new(self.data.pipeline_statistics(), WasmLoweringPhase::phase_name()));
        rt::scoped!(
            ZoneWithName,
            temp_zone = ZoneWithName::new(self.data.zone_stats(), WasmLoweringPhase::phase_name(), false)
        );
        rt::object!(
            origin_scope =
                NodeOriginTablePhaseScope::construct(self.data.node_origins(), WasmLoweringPhase::phase_name())
        );
        let phase = rt::room!(WasmLoweringPhase);
        synchronization_point!(WasmLoweringPhase::synchronization_point_name());
        phase.run(self.data, temp_zone.to_zone_ptr());
        self.print_graph(WasmLoweringPhase::phase_name());
        !self.data.info().was_cancelled()
    }

    #[inline]
    pub unsafe fn run_wasm_optimize_phase(&self) -> bool {
        // Setup run scope.
        let _phase_scope =
            rt::scoped(PhaseScope::new(self.data.pipeline_statistics(), WasmOptimizePhase::phase_name()));
        rt::scoped!(
            ZoneWithName,
            temp_zone = ZoneWithName::new(self.data.zone_stats(), WasmOptimizePhase::phase_name(), false)
        );
        rt::object!(
            origin_scope =
                NodeOriginTablePhaseScope::construct(self.data.node_origins(), WasmOptimizePhase::phase_name())
        );
        let phase = rt::room!(WasmOptimizePhase);
        synchronization_point!(WasmOptimizePhase::synchronization_point_name());
        phase.run(self.data, temp_zone.to_zone_ptr());
        self.print_graph(WasmOptimizePhase::phase_name());
        !self.data.info().was_cancelled()
    }

    #[inline]
    pub unsafe fn run_wasm_revec_phase(&self) -> bool {
        // Setup run scope.
        let _phase_scope = rt::scoped(PhaseScope::new(self.data.pipeline_statistics(), WasmRevecPhase::phase_name()));
        rt::scoped!(
            ZoneWithName,
            temp_zone = ZoneWithName::new(self.data.zone_stats(), WasmRevecPhase::phase_name(), false)
        );
        rt::object!(
            origin_scope = NodeOriginTablePhaseScope::construct(self.data.node_origins(), WasmRevecPhase::phase_name())
        );
        let phase = rt::room!(WasmRevecPhase);
        synchronization_point!(WasmRevecPhase::synchronization_point_name());
        phase.run(self.data, temp_zone.to_zone_ptr());
        self.print_graph(WasmRevecPhase::phase_name());
        !self.data.info().was_cancelled()
    }

    #[inline]
    pub unsafe fn print_graph(&self, phase_name: Ptr<i8>) {
        let mut code_tracer: Ptr<CodeTracer> = Ptr::null();
        if self.data.info().trace_turbo_graph() {
            // NOTE: We must not call `get_code_tracer` if tracing is not enabled,
            // because it may not yet be initialized then and doing so from the
            // background thread is not threadsafe.
            code_tracer = self.data.get_code_tracer();
            rt::dcheck!(!code_tracer.is_null());
        }
        print_turboshaft_graph(self.data, code_tracer, phase_name);
    }

    #[inline]
    pub unsafe fn trace_sequence(&self, phase_name: Ptr<i8>) {
        if self.info().trace_turbo_json() {
            rt::object!(scope = UnparkedScopeIfNeeded::construct(self.data().broker(), true));
            rt::object!(json_of = TurboJsonFile::construct(self.info(), ios_base::APP));
            print_str(
                print_register_allocation_data_as_json(
                    print_str(
                        print_instruction_sequence_as_json(
                            print_str(
                                print_str(
                                    print_str(print_str(json_of.cast(), c"{\"name\":\"".p()), phase_name),
                                    c"\",\"type\":\"sequence\"".p(),
                                ),
                                c",\"blocks\":".p(),
                            ),
                            Ptr::to(&mut InstructionSequenceAsJSON { sequence: self.data().sequence() }),
                        ),
                        c",\"register_allocation\":{".p(),
                    ),
                    Ptr::to(&mut RegisterAllocationDataAsJSON {
                        data: self.data().register_allocation_data(),
                        code: self.data().sequence(),
                    }),
                ),
                c"}},\n".p(),
            );
        }
        if self.info().trace_turbo_graph() {
            rt::object!(scope = UnparkedScopeIfNeeded::construct(self.data().broker(), true));
            rt::object!(tracing_scope = StreamScope::construct(self.data().get_code_tracer()));
            print_instruction_sequence(
                print_str(
                    print_str(print_str(tracing_scope.stream(), c"----- Instruction sequence ".p()), phase_name),
                    c" -----\n".p(),
                ),
                self.data().sequence(),
            );
        }
    }

    #[inline]
    pub unsafe fn create_graph_with_maglev(&self, linkage: Ptr<Linkage>) -> bool {
        rt::object!(unparked_scope = UnparkedScopeIfNeeded::construct(self.data.broker(), true));
        // TODO(victorgomes): Should we rename this to V8.TurbolevFrontend instead?
        let _scope_kind = rt::scoped(PhaseScopeKind::new(self.data.pipeline_statistics(), c"V8.TFGraphCreation".p()));
        rt::object!(tracing_scope = ContextualVariableScope::<Tracing, Tracing>::construct(self.data.info()));
        self.data.initialize_graph_component(Ptr::null(), GraphOrigin::CreatedFromMaglev);
        rt::object!(frontend = TurbolevFrontendPipeline::construct(self.data, linkage));
        rt::object!(current_thread_graph_labeller = MaglevGraphLabellerScope::construct(frontend.graph_labeller()));
        let maglev_graph = frontend.run();
        if !maglev_graph.has_value() {
            self.data.info().abort_optimization(BailoutReason::MaglevGraphBuildingFailed);
            return false;
        }
        self.data.info().set_inlined_bytecode_size(
            (*maglev_graph.deref_mut())
                .total_inlined_bytecode_size()
                .wrapping_add((*maglev_graph.deref_mut()).total_inlined_bytecode_size_small()) as u32,
        );
        let bailout = self.run_turbolev_graph_building_phase(maglev_graph.deref_mut());
        if bailout.has_value() {
            self.data.info().abort_optimization(*bailout.value_mut());
            return false;
        }
        true
    }

    #[inline]
    pub unsafe fn optimize_turboshaft_graph(&self, linkage: Ptr<Linkage>) -> bool {
        rt::object!(
            scope = UnparkedScopeIfNeeded::construct(
                self.data.broker(),
                FlagValues::TURBOSHAFT_TRACE_REDUCTION.to_value() || FlagValues::TURBOSHAFT_TRACE_EMITTED.to_value()
            )
        );
        rt::object!(tracing_scope = ContextualVariableScope::<Tracing, Tracing>::construct(self.data.info()));
        self.begin_phase_kind(c"V8.TurboshaftOptimize".p());
        if (V8_FLAGS.wasm_in_js_inlining_body.to_value() || V8_FLAGS.wasm_in_js_inlining_wrapper.to_value())
            && self.data.turbolev_graph_has_inlineable_wasm_calls()
        {
            // DCHECK(v8_flags.turbolev);
            if !self.run_wasm_in_js_inlining_phase() {
                return false;
            }
            // These optimizations need a separate phase due to the analysis of the
            // input graph.
            if V8_FLAGS.wasm_in_js_inlining_opt.to_value() && self.data.wasm_in_js_inlined_any_body() {
                if !self.run_wasm_gc_optimize_phase() {
                    return false;
                }
            }
        }
        if V8_FLAGS.turboshaft_loop_optimization.to_value() {
            if !self.run_loop_optimization_phase() {
                return false;
            }
        }
        if !self.run_machine_lowering_phase() {
            return false;
        }
        if V8_FLAGS.turboshaft_loop_unrolling.to_value() {
            if !self.run_loop_unrolling_phase() {
                return false;
            }
        }
        if !self.run_load_elimination_phase() {
            return false;
        }
        if !self.run_memory_optimization_phase() {
            return false;
        }
        if V8_FLAGS.turboshaft_random_rescheduling.to_value() {
            if !self.run_random_rescheduling_phase() {
                return false;
            }
        }
        if V8_FLAGS.turboshaft_typed_optimizations.to_value() {
            if !self.run_typed_optimizations_phase() {
                return false;
            }
        }
        if V8_FLAGS.turboshaft_assert_types.to_value() {
            if !self.run_type_assertions_phase() {
                return false;
            }
        }
        // Perform dead code elimination, reduce stack checks, simplify loads on
        // platforms where required, ...
        if !self.run_code_elimination_and_simplification_phase() {
            return false;
        }
        true
    }

    #[inline]
    pub unsafe fn run_simplification_and_normalization_phase(&self) -> bool {
        if !self.run_simplification_and_normalization_phase_() {
            return false;
        }
        true
    }

    #[inline]
    pub unsafe fn prepare_for_instruction_selection(&self, mut profile: Ptr<ProfileDataFromFile>) -> bool {
        if matches!(self.data().pipeline_kind(), TurboshaftPipelineKind::CSA)
            || matches!(self.data().pipeline_kind(), TurboshaftPipelineKind::TSABuiltin)
        {
            if V8_FLAGS.reorder_builtins.to_value() && Builtins::IsBuiltinId(self.info().builtin()) {
                rt::object!(unparked_scope = UnparkedScopeIfNeeded::construct(self.data().broker(), true));
                BasicBlockCallGraphProfiler::store_call_graph(self.info(), self.data().graph());
            }
            if V8_FLAGS.turbo_profiling.to_value() {
                rt::object!(unparked_scope = UnparkedScopeIfNeeded::construct(self.data().broker(), true));
                // Basic block profiling disables concurrent compilation, so handle
                // deref is fine.
                let block_count = self.data().graph().block_count() as usize;
                let profiler_data = BasicBlockProfiler::get().new_data(block_count);
                // Set the function name.
                profiler_data.set_function_name(self.info().get_debug_name());
                // Capture the schedule string before instrumentation.
                if V8_FLAGS.turbo_profiling_verbose.to_value() {
                    rt::object!(os = ostringstream::construct());
                    print_graph(os.cast(), self.data().graph());
                    profiler_data.set_schedule(os);
                }
                self.info().set_profiler_data(profiler_data);
                if !self.run_block_instrumentation_phase() {
                    return false;
                }
            } else {
                // We run an empty copying phase to make sure that we have the same
                // control flow as when taking the profile.
                rt::scoped!(
                    ZoneWithName,
                    temp_zone = ZoneWithName::new(self.data().zone_stats(), TEMP_ZONE_NAME.p().cast(), false)
                );
                CopyingPhase0::run(self.data(), temp_zone.to_zone_ptr());
                if !profile.is_null() {
                    if !self.run_profile_application_phase(profile.p()) {
                        return false;
                    }
                }
            }
        }
        // DecompressionOptimization has to run as the last phase because it
        // constructs an (slightly) invalid graph that mixes Tagged and Compressed
        // representations.
        if !self.run_decompression_optimization_phase() {
            return false;
        }
        self.run_special_rpo_scheduling_phase()
    }

    #[inline]
    pub unsafe fn select_instructions(&self, mut linkage: Ptr<Linkage>) -> bool {
        let mut call_descriptor = linkage.get_incoming_descriptor();
        // Depending on which code path led us to this function, the frame may or
        // may not have been initialized. If it hasn't yet, initialize it now.
        if self.data.frame().is_null() {
            self.data.initialize_frame_data(call_descriptor);
        }
        // Select and schedule instructions covering the scheduled graph.
        let mut code_tracer: Ptr<CodeTracer> = Ptr::null();
        if self.info().trace_turbo_graph() {
            // NOTE: We must not call `get_code_tracer` if tracing is not enabled,
            // because it may not yet be initialized then and doing so from the
            // background thread is not threadsafe.
            code_tracer = self.data.get_code_tracer();
        }
        let bailout = self.run_instruction_selection_phase(call_descriptor.p(), linkage.p(), code_tracer.p());
        if bailout.to_bool() {
            self.data.info().abort_optimization(*bailout.deref_mut());
            self.data.clear_instruction_component();
            self.end_phase_kind();
            return false;
        }
        true
    }

    #[inline]
    pub unsafe fn allocate_registers(&self, call_descriptor: Ptr<CallDescriptor>) -> bool {
        let _scope_kind =
            rt::scoped(PhaseScopeKind::new(self.data.pipeline_statistics(), c"V8.TFRegisterAllocation".p()));
        let run_verifier = V8_FLAGS.turbo_verify_allocation.to_value();
        // Allocate registers.
        let mut config = RegisterConfiguration::default();
        rt::scoped!(unique_ptr<RegisterConfiguration, default_delete<RegisterConfiguration>>, restricted_config = unique_ptr::<RegisterConfiguration, default_delete<RegisterConfiguration>>::new());
        if call_descriptor.has_restricted_allocatable_registers() {
            let registers = call_descriptor.allocatable_registers();
            // DCHECK_LT(0, registers.Count());
            restricted_config.reset::<(), (), (), ()>(RegisterConfiguration::restrict_general_registers(registers));
            config = restricted_config.get();
        }
        if !self.allocate_registers_register_configuration(config, run_verifier) {
            return false;
        }
        // Verify the instruction sequence has the same hash in two stages.
        self.verify_generated_code_is_idempotent();
        if matches!(self.data.pipeline_kind(), TurboshaftPipelineKind::CSA)
            || matches!(self.data.pipeline_kind(), TurboshaftPipelineKind::TSABuiltin)
        {
            if self.data.has_graph() && self.data.graph().has_profile() {
                if !self.run_block_positioning_phase() {
                    return false;
                }
                self.trace_sequence(c"after block positioning".p());
            }
        }
        if !self.run_frame_elision_phase() {
            return false;
        }
        // Optimimize jumps.
        if V8_FLAGS.turbo_jt.to_value() {
            if !self.run_jump_threading_phase() {
                return false;
            }
        }
        !self.info().was_cancelled()
    }

    #[inline]
    pub unsafe fn may_have_unverifiable_graph(&self) -> bool {
        // TODO(nicohartmann): Are there any graph which are still verifiable?
        true
    }

    #[inline]
    pub unsafe fn verify_generated_code_is_idempotent(&self) {
        let jump_opt = self.data().jump_optimization_info();
        if jump_opt.is_null() {
            return;
        }
        let code = self.data().sequence();
        let instruction_blocks = code.instruction_block_count();
        let virtual_registers = code.virtual_register_count();
        let mut hash_code = hash_combine(instruction_blocks, virtual_registers.p());
        for instr in rt::values(code.begin(), code.end()) {
            hash_code = hash_combine_with_4_args::<_, _, _, _, Ptr<u32>, Ptr<usize>>(
                hash_code,
                Ptr::to(&mut instr.opcode()),
                Ptr::to(&mut instr.input_count()),
                Ptr::to(&mut instr.output_count()),
            );
        }
        for i in 0..virtual_registers {
            hash_code = hash_combine_with_2_args(hash_code, Ptr::to(&mut code.get_representation(i)));
        }
        if jump_opt.is_collecting() {
            jump_opt.m().hash_code = hash_code;
        } else {
            check_eq!(hash_code, jump_opt.hash_code, c"hash_code == jump_opt->hash_code");
        }
    }

    #[inline]
    pub unsafe fn assemble_code(&self, linkage: Ptr<Linkage>) -> bool {
        rt::object!(unparked_scope = UnparkedScopeIfNeeded::construct(self.data().broker(), true));
        let success: bool;
        {
            let _scope_kind =
                rt::scoped(PhaseScopeKind::new(self.data.pipeline_statistics(), c"V8.TFCodeGeneration".p()));
            self.data().initialize_code_generator(linkage);
            success = self.run_assemble_code_phase();
            if success && self.info().trace_turbo_json() {
                rt::object!(json_of = TurboJsonFile::construct(self.info(), ios_base::APP));
                print_turbolizer_code_offsets_info_as_json(
                    print_instruction_starts_as_json(
                        print_str(
                            print_str(json_of.cast(), c"{\"name\":\"code generation\"".p()),
                            c", \"type\":\"instructions\"".p(),
                        ),
                        InstructionStartsAsJSON { instr_starts: self.data().code_generator().instr_starts() },
                    ),
                    TurbolizerCodeOffsetsInfoAsJSON { offsets_info: self.data().code_generator().offsets_info() },
                );
                print_str(json_of.cast(), c"},\n".p());
            }
            self.data().clear_instruction_component();
        }
        if !self.data().broker().is_null() {
            self.data().broker().detach_canonical_handles_optimized_compilation_info(self.info());
            if success && !self.data().code_generator().has_background_code() {
                if matches!(self.info().bailout_reason(), BailoutReason::NoReason) {
                    self.info().abort_optimization(BailoutReason::TurbofanCodeGenerationFailed);
                }
                return false;
            }
        }
        success && !self.info().was_cancelled()
    }

    #[inline]
    pub unsafe fn generate_code(&self, call_descriptor: Ptr<CallDescriptor>) -> MaybeHandle<Code> {
        let mut linkage = Linkage::new(call_descriptor);
        {
            rt::scoped!(
                ClearComponentsOnFailureScope,
                clear_on_failure = ClearComponentsOnFailureScope::new(self.data())
            );
            if !self.prepare_for_instruction_selection(Ptr::null()) {
                return MaybeHandle::new();
            }
            if !self.select_instructions(linkage.p()) {
                return MaybeHandle::new();
            }
            if !self.allocate_registers(linkage.get_incoming_descriptor()) {
                return MaybeHandle::new();
            }
            if !self.assemble_code(linkage.p()) {
                return MaybeHandle::new();
            }
            clear_on_failure.mark_succeeded();
        }
        self.finalize_code(true)
    }

    #[inline]
    pub unsafe fn info(&self) -> Ptr<OptimizedCompilationInfo> { self.data.info() }

    #[inline]
    pub unsafe fn finalize_code(&self, retire_broker: bool) -> MaybeHandle<Code> {
        self.begin_phase_kind(c"V8.TFFinalizeCode".p());
        if !self.data.broker().is_null() && retire_broker {
            self.data.broker().retire();
        }
        if !self.run_finalize_code_phase() {
            return MaybeHandle::new();
        }
        let maybe_code = self.data.code();
        let mut code = Handle_2::<Code>::new();
        if !maybe_code.to_handle(code.p()) {
            return maybe_code;
        }
        self.data.info().set_code(code);
        print_code(self.data.isolate(), DirectHandle::from_handle(code), self.data.info());
        // Functions with many inline candidates are sensitive to correct call
        // frequency feedback and should therefore not be tiered up early.
        if V8_FLAGS.profile_guided_optimization.to_value()
            && self.info().could_not_inline_all_candidates()
            && !matches!(self.info().shared_info().cached_tiering_decision(), CachedTieringDecision::DelayMaglev)
        {
            self.info().shared_info().set_cached_tiering_decision(CachedTieringDecision::Normal);
        }
        if self.info().trace_turbo_json() {
            rt::object!(json_of = TurboJsonFile::construct(self.info(), ios_base::APP));
            print_str(
                print_block_starts_as_json(
                    print_str(json_of.cast(), c"{\"name\":\"disassembly\",\"type\":\"disassembly\"".p()),
                    BlockStartsAsJSON { block_starts: self.data.code_generator().block_starts() },
                ),
                c"\"data\":\"".p(),
            );
            print_str(json_of.cast(), c"\"}\n],\n".p());
            print_str(json_of.cast(), c"\"nodePositions\":".p());
            // TODO(nicohartmann): We should try to always provide source positions.
            {
                rt::object!(string, t = self.data.source_position_output());
                rt::temp!(t_2, string);
                if t.empty() {
                    *t_2.p().m() = string::with_value(c"{}".p(), rt::zeroed!(allocator<i8>));
                } else {
                    self.data.source_position_output(t_2.p());
                }
                print_str(print_string(json_of.cast(), t_2.live()), c",\n".p());
            }
            json_print_all_source_with_positions(json_of.cast(), self.data.info(), self.data.isolate());
            if self.info().has_bytecode_array() {
                print_str(json_of.cast(), c",\n".p());
                json_print_all_bytecode_sources(json_of.cast(), self.info(), self.data.isolate());
            }
            print_str(json_of.cast(), c"\n}".p());
        }
        if self.info().trace_turbo_json() || self.info().trace_turbo_graph() {
            rt::object!(tracing_scope = StreamScope::construct(self.data.get_code_tracer()));
            print_str(
                print_str(
                    print_str(
                        print_str(tracing_scope.stream(), c"---------------------------------------------------\n".p()),
                        c"Finished compiling method ".p(),
                    ),
                    rt::scoped(self.info().get_debug_name()).0.get(),
                ),
                c" using TurboFan".p(),
            )
            .shl(Some(endl_plain));
        }
        self.end_phase_kind();
        MaybeHandle::from_handle(code)
    }

    #[inline]
    pub unsafe fn commit_dependencies(&self, code: Handle_2<Code>) -> bool {
        self.data.depedencies().is_null() || self.data.depedencies().commit(code)
    }
}

impl rt::Destroy for Pipeline {
    #[inline(always)]
    unsafe fn destroy(this: *mut Pipeline) { Pipeline::destroy(&*this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BuiltinPipeline {
    pub base: Pipeline,
}

rt::derives!(BuiltinPipeline, base: Pipeline);

impl BuiltinPipeline {
    #[inline]
    pub unsafe fn destroy(&self) { Pipeline::destroy(self); }

    #[inline]
    pub unsafe fn new(data: Ptr<PipelineData>, linkage: Ptr<Linkage>) -> Self {
        Self { base: Pipeline::new(data, linkage) }
    }
}

impl rt::Destroy for BuiltinPipeline {
    #[inline(always)]
    unsafe fn destroy(this: *mut BuiltinPipeline) { BuiltinPipeline::destroy(&*this) }
}

impl SimplificationAndNormalizationPhase {
    pub unsafe fn run(&self, data: Ptr<PipelineData>, temp_zone: Ptr<Zone>) {
        CopyingPhase2::run::<
            AssemblerLoadStoreSimplificationReducerInstructionSelectionNormalizationReducer,
            LoadStoreSimplificationReducer<
                InstructionSelectionNormalizationReducer<
                    EmitProjectionReducer<
                        AssemblerOpInterfaceLoadStoreSimplificationReducerInstructionSelectionNormalizationReducer,
                    >,
                >,
            >,
        >(data, temp_zone);
    }
}

impl Pipeline {
    pub unsafe fn allocate_registers_register_configuration(
        &self,
        config: Ptr<RegisterConfiguration>,
        run_verifier: bool,
    ) -> bool {
        // Don't track usage for this zone in compiler stats.
        rt::scoped!(unique_ptr<Zone, default_delete<Zone>>, verifier_zone = unique_ptr::<Zone, default_delete<Zone>>::new());
        let mut verifier: Ptr<RegisterAllocatorVerifier> = Ptr::null();
        if run_verifier {
            let allocator = self.data().allocator();
            rt::dcheck!(!allocator.is_null());
            verifier_zone.reset::<(), (), (), ()>({
                let p = rt::operator_new(size_of::<Zone>()).cast::<Zone>();
                p.construct(allocator, REGISTER_ALLOCATOR_VERIFIER_ZONE_NAME.p().cast());
                p
            });
            verifier = verifier_zone.make_register_allocator_verifier(
                verifier_zone.get(),
                self.data().sequence(),
                self.data().frame(),
            );
        }
        self.data.initialize_register_component(config);
        let _clear_register_component = rt::scoped(ClearRegisterComponentScope { data: self.data });
        if !self.run_meet_register_constraints_phase() {
            return false;
        }
        if !self.run_resolve_phis_phase() {
            return false;
        }
        if !self.run_build_live_ranges_phase() {
            return false;
        }
        if !self.run_build_live_range_bundles_phase() {
            return false;
        }
        self.trace_sequence(c"before register allocation".p());
        if !verifier.is_null() {
            check!(
                !self.data.register_allocation_data().exists_use_without_definition(),
                c"!data_->register_allocation_data()->ExistsUseWithoutDefinition()"
            );
            check!(
                self.data.register_allocation_data().ranges_defined_in_deferred_stay_in_deferred(),
                c"data_->register_allocation_data() ->RangesDefinedInDeferredStayInDeferred()"
            );
        }
        if self.data.info().trace_turbo_json() && !self.may_have_unverifiable_graph() {
            rt::object!(tcf = TurboCfgFile::construct(self.data.isolate()));
            print_as_c1_v_register_allocation_data(
                tcf.cast(),
                Ptr::to(&mut AsC1VRegisterAllocationData::new(
                    c"PreAllocation".p(),
                    self.data.register_allocation_data(),
                )),
            );
        }
        if !self.run_linear_scan_allocator_allocate_general_registers_phase() {
            return false;
        }
        if self.data.sequence().has_fp_virtual_registers() {
            if !self.run_linear_scan_allocator_allocate_fp_registers_phase() {
                return false;
            }
        }
        if self.data.sequence().has_simd128_virtual_registers() && matches!(FP_ALIASING, AliasingKind::Independent) {
            if !self.run_linear_scan_allocator_allocate_simd128_registers_phase() {
                return false;
            }
        }
        if !self.run_assign_spill_slots_phase() {
            return false;
        }
        // The prologue grows the frame with a single stack pointer decrement, before
        // the function entry stack check runs. A frame no larger than the smallest OS
        // page cannot step over a guard page, so bail out rather than emit an
        // unchecked stack pointer jump of arbitrary size.
        // When replacing this bailout with a different strategy, consider doing the
        // same in Maglev as well.
        let max_stack_slots: i32 = 4 * KB / SYSTEM_POINTER_SIZE;
        if self.data.info().is_optimizing() && self.data.frame().get_total_frame_slot_count() > max_stack_slots {
            self.data.info().abort_optimization(BailoutReason::FunctionTooBig);
            return false;
        }
        if !self.run_commit_assignment_phase() {
            return false;
        }
        // TODO(chromium:725559): remove this check once
        // we understand the cause of the bug. We keep just the
        // check at the end of the allocation.
        if !verifier.is_null() {
            verifier.verify_assignment(c"Immediately after CommitAssignmentPhase.".p());
        }
        if !self.run_connect_ranges_phase() {
            return false;
        }
        if !self.run_resolve_control_flow_phase() {
            return false;
        }
        if !self.run_populate_reference_maps_phase() {
            return false;
        }
        if V8_FLAGS.turbo_move_optimization.to_value() {
            if !self.run_optimize_moves_phase() {
                return false;
            }
        }
        self.trace_sequence(c"after register allocation".p());
        if !verifier.is_null() {
            verifier.verify_assignment(c"End of regalloc pipeline.".p());
            verifier.verify_gap_moves();
        }
        if self.data.info().trace_turbo_json() && !self.may_have_unverifiable_graph() {
            rt::object!(tcf = TurboCfgFile::construct(self.data.isolate()));
            print_as_c1_v_register_allocation_data(
                tcf.cast(),
                Ptr::to(&mut AsC1VRegisterAllocationData::new(c"CodeGen".p(), self.data.register_allocation_data())),
            );
        }
        true
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ClearRegisterComponentScope {
    pub data: Ptr<PipelineData>,
}

impl ClearRegisterComponentScope {
    #[inline]
    pub unsafe fn destroy(&self) { self.data.clear_register_component(); }
}

impl rt::Destroy for ClearRegisterComponentScope {
    #[inline(always)]
    unsafe fn destroy(this: *mut ClearRegisterComponentScope) { ClearRegisterComponentScope::destroy(&*this) }
}

impl Pipeline {
    pub unsafe fn generate_code_linkage(
        &self,
        linkage: Ptr<Linkage>,
        mut osr_helper: shared_ptr<OsrHelper>,
        jump_optimization_info: Ptr<JumpOptimizationInfo>,
        profile: Ptr<ProfileDataFromFile>,
        initial_graph_hash: i32,
    ) -> bool {
        let _osr_helper = rt::guard(osr_helper.p());
        // Run code generation. If we optimize jumps, we repeat this a second time.
        self.data().initialize_codegen_component(shared_ptr::new_copy(osr_helper), jump_optimization_info);
        rt::scoped!(ClearComponentsOnFailureScope, clear_on_failure = ClearComponentsOnFailureScope::new(self.data()));
        // Perform instruction selection and register allocation.
        if !self.prepare_for_instruction_selection(profile) {
            return false;
        }
        if !self.select_instructions(linkage) {
            return false;
        }
        if !self.allocate_registers(linkage.get_incoming_descriptor()) {
            return false;
        }
        if !self.assemble_code(linkage) {
            return false;
        }
        if V8_FLAGS.turbo_profiling.to_value() {
            self.info().profiler_data().set_hash(initial_graph_hash);
        }
        if !jump_optimization_info.is_null() && jump_optimization_info.is_optimizable() {
            // Reset data for a second run of instruction selection.
            self.data().clear_codegen_component();
            jump_optimization_info.set_optimizing();
            // Perform instruction selection and register allocation.
            self.data().initialize_codegen_component(shared_ptr::new_copy(osr_helper), jump_optimization_info);
            if !self.select_instructions(linkage) {
                return false;
            }
            if !self.allocate_registers(linkage.get_incoming_descriptor()) {
                return false;
            }
            // Generate the final machine code.
            if !self.assemble_code(linkage) {
                return false;
            }
        }
        clear_on_failure.mark_succeeded();
        true
    }
}

impl BuiltinPipeline {
    pub unsafe fn optimize_builtin(&self) {
        rt::object!(tracing_scope = ContextualVariableScope::<Tracing, Tracing>::construct(self.data().info()));
        check!(self.run_csa_early_machine_optimization_phase(), c"Run<CsaEarlyMachineOptimizationPhase>()");
        check!(self.run_csa_load_elimination_phase(), c"Run<CsaLoadEliminationPhase>()");
        check!(self.run_csa_late_escape_analysis_phase(), c"Run<CsaLateEscapeAnalysisPhase>()");
        check!(self.run_csa_branch_elimination_phase(), c"Run<CsaBranchEliminationPhase>()");
        if !self.data().isolate().builtins_effects_analyzer().is_null() {
            // Effect computations has to run before CsaMemoryOptimizationPhase, so that
            // Allocate aren't lowered to builtin calls.
            check!(self.run_csa_effects_computation_phase(), c"Run<CsaEffectsComputationPhase>()");
        }
        check!(self.run_csa_memory_optimization_phase(), c"Run<CsaMemoryOptimizationPhase>()");
        check!(self.run_code_elimination_and_simplification_phase(), c"Run<CodeEliminationAndSimplificationPhase>()");
        if V8_FLAGS.turboshaft_enable_debug_features.to_value() {
            check!(self.run_debug_feature_lowering_phase(), c"Run<DebugFeatureLoweringPhase>()");
        }
    }
}

impl Pipeline {
    pub unsafe fn create_graph_from_turbofan(
        &self,
        turbofan_data: Ptr<TFPipelineData>,
        mut linkage: Ptr<Linkage>,
    ) -> bool {
        rt::object!(
            scope = UnparkedScopeIfNeeded::construct(
                self.data.broker(),
                FlagValues::TURBOSHAFT_TRACE_REDUCTION.to_value() || FlagValues::TURBOSHAFT_TRACE_EMITTED.to_value()
            )
        );
        rt::object!(tracing_scope = ContextualVariableScope::<Tracing, Tracing>::construct(self.data.info()));
        let source_positions = turbofan_data.source_positions();
        let node_origins = turbofan_data.node_origins();
        // Save the schedule before releasing the graph zone.
        let mut schedule = turbofan_data.schedule();
        turbofan_data.reset_schedule();
        {
            rt::temp!(t, ZoneWithName);
            self.data.initialize_graph_component_with_graph_zone(
                {
                    turbofan_data.release_graph_zone(t.p());
                    t.live()
                },
                source_positions,
                node_origins,
                GraphOrigin::CreatedFromTurbofan,
            );
        }
        let bailout = self.run_build_graph_phase(schedule.p(), linkage.p());
        if bailout.to_bool() {
            self.info().abort_optimization(*bailout.deref_mut());
            return false;
        }
        true
    }
}
