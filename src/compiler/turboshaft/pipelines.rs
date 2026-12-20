// Copyright 2024 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/turboshaft/pipelines.cc, src/compiler/turboshaft/pipelines.h

use crate::include::v8_internal::KB;
use crate::lib::__memory::allocator::allocator_i8;
use crate::lib::__memory::shared_ptr::shared_ptr_OsrHelper;
use crate::lib::__ostream::basic_ostream::{op_shl_char_traits_i8_i8_ptr, op_shl_i8_char_traits_i8_allocator_i8, ostream};
use crate::lib::ios::ios_base;
use crate::lib::sstream::ostringstream;
use crate::lib::string::string;
use crate::lib::string_view::string_view;
use crate::src::base::logging::{CmpEQImpl_usize_usize, V8_Fatal};
use crate::src::base::synchronization_point_support::SynchronizationPointSupport;
use crate::src::builtins::builtins::Builtins;
use crate::src::builtins::profile_data_reader::ProfileDataFromFile;
use crate::src::codegen::assembler::JumpOptimizationInfo;
use crate::src::codegen::bailout_reason::bailout_reason;
use crate::src::codegen::optimized_compilation_info::OptimizedCompilationInfo;
use crate::src::codegen::register_configuration::RegisterConfiguration;
use crate::src::codegen::x64::register_x64::kFPAliasing;
use crate::src::common::globals::{aliasing_kind, cached_tiering_decision, kSystemPointerSize};
use crate::src::compiler::backend::code_generator::CodeGenerator;
use crate::src::compiler::backend::instruction::{Instruction, InstructionSequence, op_shl_InstructionSequence_ref};
use crate::src::compiler::backend::register_allocator::RegisterAllocationData;
use crate::src::compiler::backend::register_allocator_verifier::RegisterAllocatorVerifier;
use crate::src::compiler::basic_block_call_graph_profiler::BasicBlockCallGraphProfiler;
use crate::src::compiler::compilation_dependencies::CompilationDependencies;
use crate::src::compiler::compiler_source_position_table::SourcePositionTable;
use crate::src::compiler::frame::Frame;
use crate::src::compiler::js_heap_broker::{JSHeapBroker, UnparkedScopeIfNeeded};
use crate::src::compiler::linkage::{CallDescriptor, Linkage};
use crate::src::compiler::node_origin_table::NodeOriginTable_PhaseScope;
use crate::src::compiler::phase::{
    BlockStartsAsJSON, InstructionStartsAsJSON, TurbolizerCodeOffsetsInfoAsJSON, kRegisterAllocatorVerifierZoneName,
    op_shl, op_shl_InstructionStartsAsJSON, op_shl_TurbolizerCodeOffsetsInfoAsJSON,
};
use crate::src::compiler::pipeline::PrintCode;
use crate::src::compiler::pipeline_data::TFPipelineData;
use crate::src::compiler::pipeline_statistics::{PhaseScope, PhaseScopeKind, TurbofanPipelineStatistics};
use crate::src::compiler::schedule::Schedule;
use crate::src::compiler::turbofan_graph_visualizer::{
    AsC1VRegisterAllocationData, InstructionSequenceAsJSON, JsonPrintAllBytecodeSources,
    JsonPrintAllSourceWithPositions, RegisterAllocationDataAsJSON, TurboCfgFile, TurboJsonFile,
    op_shl_AsC1VRegisterAllocationData_ref, op_shl_InstructionSequenceAsJSON_ref,
    op_shl_RegisterAllocationDataAsJSON_ref,
};
use crate::src::compiler::turboshaft::block_instrumentation_phase::BlockInstrumentationPhase;
use crate::src::compiler::turboshaft::build_graph_phase::BuildGraphPhase;
use crate::src::compiler::turboshaft::code_elimination_and_simplification_phase::CodeEliminationAndSimplificationPhase;
use crate::src::compiler::turboshaft::copying_phase::{CopyingPhase, CopyingPhase_f507};
use crate::src::compiler::turboshaft::csa_branch_elimination_phase::CsaBranchEliminationPhase;
use crate::src::compiler::turboshaft::csa_early_machine_optimization_phase::CsaEarlyMachineOptimizationPhase;
use crate::src::compiler::turboshaft::csa_effects_computation::CsaEffectsComputationPhase;
use crate::src::compiler::turboshaft::csa_late_escape_analysis_phase::CsaLateEscapeAnalysisPhase;
use crate::src::compiler::turboshaft::csa_load_elimination_phase::CsaLoadEliminationPhase;
use crate::src::compiler::turboshaft::csa_memory_optimization_phase::CsaMemoryOptimizationPhase;
use crate::src::compiler::turboshaft::debug_feature_lowering_phase::DebugFeatureLoweringPhase;
use crate::src::compiler::turboshaft::decompression_optimization_phase::DecompressionOptimizationPhase;
use crate::src::compiler::turboshaft::graph::{graph_origin, op_shl_Graph_ref};
use crate::src::compiler::turboshaft::instruction_selection_phase::{
    InstructionSelectionPhase, ProfileApplicationPhase, SpecialRPOSchedulingPhase,
};
use crate::src::compiler::turboshaft::int64_lowering_phase::Int64LoweringPhase;
use crate::src::compiler::turboshaft::load_elimination_phase::LoadEliminationPhase;
use crate::src::compiler::turboshaft::loop_optimization_phase::LoopOptimizationPhase;
use crate::src::compiler::turboshaft::loop_peeling_phase::LoopPeelingPhase;
use crate::src::compiler::turboshaft::loop_unrolling_phase::LoopUnrollingPhase;
use crate::src::compiler::turboshaft::machine_lowering_phase::MachineLoweringPhase;
use crate::src::compiler::turboshaft::memory_optimization_phase::MemoryOptimizationPhase;
use crate::src::compiler::turboshaft::phase::{PipelineData, PrintTurboshaftGraph, turboshaft_pipeline_kind};
use crate::src::compiler::turboshaft::random_rescheduling_phase::RandomReschedulingPhase;
use crate::src::compiler::turboshaft::register_allocation_phase::{
    AllocateFPRegistersPhase_LinearScanAllocator, AllocateGeneralRegistersPhase_LinearScanAllocator,
    AllocateSimd128RegistersPhase_LinearScanAllocator, AssembleCodePhase, AssignSpillSlotsPhase, BlockPositioningPhase,
    BuildLiveRangeBundlesPhase, BuildLiveRangesPhase, CommitAssignmentPhase, ConnectRangesPhase, FinalizeCodePhase,
    FrameElisionPhase, JumpThreadingPhase, MeetRegisterConstraintsPhase, OptimizeMovesPhase,
    PopulateReferenceMapsPhase, ResolveControlFlowPhase, ResolvePhisPhase,
};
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
use crate::src::compiler::turboshaft::zone_with_name::{
    ZoneWithName_17f4, ZoneWithName_28be, ZoneWithName_339c, ZoneWithName_3cea, ZoneWithName_4408, ZoneWithName_48d7,
    ZoneWithName_5a54, ZoneWithName_6529, ZoneWithName_82f8, ZoneWithName_86d5, ZoneWithName_88c9, ZoneWithName_8bcc,
    ZoneWithName_90de, ZoneWithName_9258, ZoneWithName_9e7f, ZoneWithName_V8_TFAllocateFPRegisters,
    ZoneWithName_V8_TFAllocateGeneralRegisters, ZoneWithName_V8_TFAllocateSimd128Registers,
    ZoneWithName_V8_TFAssembleCode, ZoneWithName_V8_TFAssignSpillSlots, ZoneWithName_V8_TFBlockPositioning,
    ZoneWithName_V8_TFBuildLiveRangeBundles, ZoneWithName_V8_TFBuildLiveRanges, ZoneWithName_V8_TFCommitAssignment,
    ZoneWithName_V8_TFConnectRanges, ZoneWithName_V8_TFFinalizeCode, ZoneWithName_V8_TFFrameElision,
    ZoneWithName_V8_TFJumpThreading, ZoneWithName_V8_TFMeetRegisterConstraints, ZoneWithName_V8_TFOptimizeMoves,
    ZoneWithName_V8_TFPopulateReferenceMaps, ZoneWithName_V8_TFResolveControlFlow, ZoneWithName_V8_TFResolvePhis,
    ZoneWithName_V8_TFTurboshaftBuildGraph, ZoneWithName_V8_TFTurboshaftInt64Lowering,
    ZoneWithName_V8_TFTurboshaftLoadElimination, ZoneWithName_V8_TFTurboshaftLoopOptimization,
    ZoneWithName_V8_TFTurboshaftLoopPeeling, ZoneWithName_V8_TFTurboshaftLoopUnrolling,
    ZoneWithName_V8_TFTurboshaftMachineLowering, ZoneWithName_V8_TFTurboshaftTypeAssertions,
    ZoneWithName_V8_TFTurboshaftWasmGCOptimize, ZoneWithName_V8_TFTurboshaftWasmInJSInlining,
    ZoneWithName_V8_TFTurboshaftWasmLowering, ZoneWithName_V8_TFTurboshaftWasmOptimize,
    ZoneWithName_V8_TFTurboshaftWasmRevec, ZoneWithName_a7f4, ZoneWithName_bc65, ZoneWithName_c085, ZoneWithName_f586,
    ZoneWithName_graph_zone, ZoneWithName_temp_zone,
};
use crate::src::copies::base::contextual::ContextualVariable_Tracing_Tracing_Scope;
use crate::src::copies::base::hashing::{
    hash_combine_i32_i32, hash_combine_usize_MachineRepresentation, hash_combine_usize_u32_usize_usize,
};
use crate::src::copies::lib::__memory::unique_ptr::{unique_ptr_Zone, unique_ptr_const_RegisterConfiguration};
use crate::src::copies::lib::__optional::optional::{optional_BailoutReason, optional_Graph_ptr};
use crate::src::copies::lib::__ostream::basic_ostream::endl_i8_char_traits_i8;
use crate::src::diagnostics::basic_block_profiler::{BasicBlockProfiler, BasicBlockProfilerData};
use crate::src::diagnostics::code_tracer::{CodeTracer, CodeTracer_StreamScope};
use crate::src::execution::isolate::Isolate;
use crate::src::flags::flags::{FlagValues, v8_flags};
use crate::src::handles::handles::{DirectHandle_Code, Handle_Code};
use crate::src::handles::maybe_handles::MaybeHandle_Code;
use crate::src::maglev::maglev_graph::Graph;
use crate::src::maglev::maglev_graph_labeller::MaglevGraphLabellerScope;
use crate::src::objects::shared_function_info::SharedFunctionInfo;
use crate::src::zone::zone::Zone;

impl SimplificationAndNormalizationPhase {
    pub unsafe fn Run(this: *mut Self, data: *mut PipelineData, temp_zone: *mut Zone) {
        CopyingPhase_f507::Run(data, temp_zone);
    }
}

impl Pipeline {
    pub unsafe fn AllocateRegisters_RegisterConfiguration_ptr(
        this: *mut Self,
        config: *const RegisterConfiguration,
        run_verifier: bool,
    ) -> bool {
        // Don't track usage for this zone in compiler stats.
        let mut verifier_zone = unique_ptr_Zone::new_default_delete_Zone_0();
        let _verifier_zone = rt::guard(&raw mut verifier_zone);
        let mut verifier: *mut RegisterAllocatorVerifier = std::ptr::null_mut::<RegisterAllocatorVerifier>();
        if run_verifier {
            let allocator = PipelineData::allocator(Self::data(this));
            let p_1 = rt::operator_new(size_of::<Zone>()) as *mut Zone;
            Zone::ctor(p_1, allocator, kRegisterAllocatorVerifierZoneName.p() as *const i8);
            unique_ptr_Zone::reset(&raw mut verifier_zone, p_1);
            verifier = Zone::New_997d(
                verifier_zone.op_arrow(),
                &mut verifier_zone.get(),
                &mut PipelineData::sequence(Self::data(this)),
                &mut PipelineData::frame(Self::data(this)),
            );
        }
        PipelineData::InitializeRegisterComponent((*this).data_, config);
        let _clear_register_component =
            rt::scoped(Pipeline_AllocateRegisters_ClearRegisterComponentScope { data: (*this).data_ });
        if !Self::Run_MeetRegisterConstraintsPhase(this) {
            return false;
        }
        if !Self::Run_ResolvePhisPhase(this) {
            return false;
        }
        if !Self::Run_BuildLiveRangesPhase(this) {
            return false;
        }
        if !Self::Run_BuildLiveRangeBundlesPhase(this) {
            return false;
        }
        Self::TraceSequence(this, c"before register allocation".as_ptr());
        if !verifier.is_null() {
            rt::check!(
                !RegisterAllocationData::ExistsUseWithoutDefinition(PipelineData::register_allocation_data(
                    (*this).data_
                )),
                V8_Fatal,
                c"!data_->register_allocation_data()->ExistsUseWithoutDefinition()"
            );
            rt::check!(
                RegisterAllocationData::RangesDefinedInDeferredStayInDeferred(PipelineData::register_allocation_data(
                    (*this).data_
                )),
                V8_Fatal,
                c"data_->register_allocation_data() ->RangesDefinedInDeferredStayInDeferred()"
            );
        }
        if OptimizedCompilationInfo::trace_turbo_json(PipelineData::info((*this).data_))
            && !Self::MayHaveUnverifiableGraph(this)
        {
            rt::large!(tcf, TurboCfgFile);
            TurboCfgFile::ctor(tcf, PipelineData::isolate((*this).data_));
            let _tcf = rt::guard(tcf);
            op_shl_AsC1VRegisterAllocationData_ref(
                tcf as *mut ostream,
                &AsC1VRegisterAllocationData::new(
                    c"PreAllocation".as_ptr(),
                    PipelineData::register_allocation_data((*this).data_),
                ),
            );
        }
        if !Self::Run_d467(this) {
            return false;
        }
        if InstructionSequence::HasFPVirtualRegisters(PipelineData::sequence((*this).data_)) {
            if !Self::Run_ebaa(this) {
                return false;
            }
        }
        if InstructionSequence::HasSimd128VirtualRegisters(PipelineData::sequence((*this).data_))
            && kFPAliasing == aliasing_kind::kIndependent
        {
            if !Self::Run_5a12(this) {
                return false;
            }
        }
        if !Self::Run_AssignSpillSlotsPhase(this) {
            return false;
        }
        // The prologue grows the frame with a single stack pointer decrement, before
        // the function entry stack check runs. A frame no larger than the smallest OS
        // page cannot step over a guard page, so bail out rather than emit an
        // unchecked stack pointer jump of arbitrary size.
        // When replacing this bailout with a different strategy, consider doing the
        // same in Maglev as well.
        let kMaxStackSlots: i32 = 4 * KB / kSystemPointerSize;
        if OptimizedCompilationInfo::IsOptimizing(PipelineData::info((*this).data_))
            && Frame::GetTotalFrameSlotCount(PipelineData::frame((*this).data_)) > kMaxStackSlots
        {
            OptimizedCompilationInfo::AbortOptimization(
                PipelineData::info((*this).data_),
                bailout_reason::kFunctionTooBig,
            );
            return false;
        }
        if !Self::Run_CommitAssignmentPhase(this) {
            return false;
        }
        // TODO(chromium:725559): remove this check once
        // we understand the cause of the bug. We keep just the
        // check at the end of the allocation.
        if !verifier.is_null() {
            RegisterAllocatorVerifier::VerifyAssignment(verifier, c"Immediately after CommitAssignmentPhase.".as_ptr());
        }
        if !Self::Run_ConnectRangesPhase(this) {
            return false;
        }
        if !Self::Run_ResolveControlFlowPhase(this) {
            return false;
        }
        if !Self::Run_PopulateReferenceMapsPhase(this) {
            return false;
        }
        if (*v8_flags.p()).turbo_move_optimization.to_bool() {
            if !Self::Run_OptimizeMovesPhase(this) {
                return false;
            }
        }
        Self::TraceSequence(this, c"after register allocation".as_ptr());
        if !verifier.is_null() {
            RegisterAllocatorVerifier::VerifyAssignment(verifier, c"End of regalloc pipeline.".as_ptr());
            RegisterAllocatorVerifier::VerifyGapMoves(verifier);
        }
        if OptimizedCompilationInfo::trace_turbo_json(PipelineData::info((*this).data_))
            && !Self::MayHaveUnverifiableGraph(this)
        {
            rt::large!(tcf, TurboCfgFile);
            TurboCfgFile::ctor(tcf, PipelineData::isolate((*this).data_));
            let _tcf_2 = rt::guard(tcf);
            op_shl_AsC1VRegisterAllocationData_ref(
                tcf as *mut ostream,
                &AsC1VRegisterAllocationData::new(
                    c"CodeGen".as_ptr(),
                    PipelineData::register_allocation_data((*this).data_),
                ),
            );
        }
        true
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Pipeline_AllocateRegisters_ClearRegisterComponentScope {
    pub data: *mut PipelineData,
}

impl rt::Destroy for Pipeline_AllocateRegisters_ClearRegisterComponentScope {
    #[inline(always)]
    unsafe fn destroy(this: *mut Pipeline_AllocateRegisters_ClearRegisterComponentScope) {
        Pipeline_AllocateRegisters_ClearRegisterComponentScope::dtor(this)
    }
}

impl Pipeline_AllocateRegisters_ClearRegisterComponentScope {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { PipelineData::ClearRegisterComponent((*this).data); }
}

impl Pipeline {
    pub unsafe fn GenerateCode_Linkage_ptr(
        this: *mut Self,
        linkage: *mut Linkage,
        mut osr_helper: shared_ptr_OsrHelper,
        jump_optimization_info: *mut JumpOptimizationInfo,
        profile: *const ProfileDataFromFile,
        initial_graph_hash: i32,
    ) -> bool {
        let _osr_helper = rt::guard(&raw mut osr_helper);
        // Run code generation. If we optimize jumps, we repeat this a second time.
        PipelineData::InitializeCodegenComponent(
            Self::data(this),
            shared_ptr_OsrHelper::__Cr_new_shared_ptr_OsrHelper_ref_0a9f4(osr_helper),
            jump_optimization_info,
        );
        let mut clear_on_failure = Pipeline_ClearComponentsOnFailureScope::new(Self::data(this));
        let _clear_on_failure = rt::guard(&raw mut clear_on_failure);
        // Perform instruction selection and register allocation.
        if !Self::PrepareForInstructionSelection(this, profile) {
            return false;
        }
        if !Self::SelectInstructions(this, linkage) {
            return false;
        }
        if !Self::AllocateRegisters(this, Linkage::GetIncomingDescriptor(linkage)) {
            return false;
        }
        if !Self::AssembleCode(this, linkage) {
            return false;
        }
        if (*v8_flags.p()).turbo_profiling.to_bool() {
            BasicBlockProfilerData::SetHash(
                OptimizedCompilationInfo::profiler_data(Self::info(this)),
                initial_graph_hash,
            );
        }
        if !jump_optimization_info.is_null() && JumpOptimizationInfo::is_optimizable(jump_optimization_info) {
            // Reset data for a second run of instruction selection.
            PipelineData::ClearCodegenComponent(Self::data(this));
            JumpOptimizationInfo::set_optimizing(jump_optimization_info);
            // Perform instruction selection and register allocation.
            PipelineData::InitializeCodegenComponent(
                Self::data(this),
                shared_ptr_OsrHelper::__Cr_new_shared_ptr_OsrHelper_ref_0a9f4(osr_helper),
                jump_optimization_info,
            );
            if !Self::SelectInstructions(this, linkage) {
                return false;
            }
            if !Self::AllocateRegisters(this, Linkage::GetIncomingDescriptor(linkage)) {
                return false;
            }
            // Generate the final machine code.
            if !Self::AssembleCode(this, linkage) {
                return false;
            }
        }
        Pipeline_ClearComponentsOnFailureScope::MarkSucceeded(&raw mut clear_on_failure);
        true
    }
}

impl BuiltinPipeline {
    pub unsafe fn OptimizeBuiltin(this: *mut Self) {
        let mut tracing_scope = rt::room!(ContextualVariable_Tracing_Tracing_Scope);
        ContextualVariable_Tracing_Tracing_Scope::ctor_OptimizedCompilationInfo_ptr(
            &raw mut tracing_scope,
            PipelineData::info(Pipeline::data(this as *const Pipeline)),
        );
        let _tracing_scope = rt::guard(&raw mut tracing_scope);
        rt::check!(
            Pipeline::Run_CsaEarlyMachineOptimizationPhase(this as *mut Pipeline),
            V8_Fatal,
            c"Run<CsaEarlyMachineOptimizationPhase>()"
        );
        rt::check!(
            Pipeline::Run_CsaLoadEliminationPhase(this as *mut Pipeline),
            V8_Fatal,
            c"Run<CsaLoadEliminationPhase>()"
        );
        rt::check!(
            Pipeline::Run_CsaLateEscapeAnalysisPhase(this as *mut Pipeline),
            V8_Fatal,
            c"Run<CsaLateEscapeAnalysisPhase>()"
        );
        rt::check!(
            Pipeline::Run_CsaBranchEliminationPhase(this as *mut Pipeline),
            V8_Fatal,
            c"Run<CsaBranchEliminationPhase>()"
        );
        if !Isolate::builtins_effects_analyzer(PipelineData::isolate(Pipeline::data(this as *const Pipeline))).is_null()
        {
            rt::check!(
                Pipeline::Run_CsaEffectsComputationPhase(this as *mut Pipeline),
                V8_Fatal,
                c"Run<CsaEffectsComputationPhase>()"
            );
        }
        rt::check!(
            Pipeline::Run_CsaMemoryOptimizationPhase(this as *mut Pipeline),
            V8_Fatal,
            c"Run<CsaMemoryOptimizationPhase>()"
        );
        rt::check!(
            Pipeline::Run_e7d7(this as *mut Pipeline),
            V8_Fatal,
            c"Run<CodeEliminationAndSimplificationPhase>()"
        );
        if (*v8_flags.p()).turboshaft_enable_debug_features.to_bool() {
            rt::check!(
                Pipeline::Run_DebugFeatureLoweringPhase(this as *mut Pipeline),
                V8_Fatal,
                c"Run<DebugFeatureLoweringPhase>()"
            );
        }
    }
}

impl Pipeline {
    pub unsafe fn CreateGraphFromTurbofan(
        this: *mut Self,
        turbofan_data: *mut TFPipelineData,
        mut linkage: *mut Linkage,
    ) -> bool {
        let mut scope = rt::room!(UnparkedScopeIfNeeded);
        UnparkedScopeIfNeeded::ctor(
            &raw mut scope,
            PipelineData::broker((*this).data_),
            FlagValues::turboshaft_trace_reduction.to_bool() || FlagValues::turboshaft_trace_emitted.to_bool(),
        );
        let _scope = rt::guard(&raw mut scope);
        let mut tracing_scope = rt::room!(ContextualVariable_Tracing_Tracing_Scope);
        ContextualVariable_Tracing_Tracing_Scope::ctor_OptimizedCompilationInfo_ptr(
            &raw mut tracing_scope,
            PipelineData::info((*this).data_),
        );
        let _tracing_scope = rt::guard(&raw mut tracing_scope);
        let source_positions = TFPipelineData::source_positions(turbofan_data);
        let node_origins = TFPipelineData::node_origins(turbofan_data);
        // Save the schedule before releasing the graph zone.
        let mut schedule = TFPipelineData::schedule(turbofan_data);
        TFPipelineData::reset_schedule(turbofan_data);
        {
            rt::temp!(t_1, ZoneWithName_graph_zone);
            PipelineData::InitializeGraphComponentWithGraphZone(
                (*this).data_,
                {
                    TFPipelineData::ReleaseGraphZone(t_1.p(), turbofan_data);
                    t_1.live()
                },
                source_positions,
                node_origins,
                graph_origin::kCreatedFromTurbofan,
            );
        }
        let mut bailout = Self::Run_BuildGraphPhase_02a7(this, &raw mut schedule, &raw mut linkage);
        if bailout.to_bool() {
            OptimizedCompilationInfo::AbortOptimization(
                Self::info(this),
                *optional_BailoutReason::op_deref(&raw mut bailout),
            );
            return false;
        }
        true
    }
}

pub static kTempZoneName: rt::Const<[i8; 10]> = rt::Const::new(rt::chars(b"temp-zone"));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SimplificationAndNormalizationPhase {
    pub _empty: u8,
}

impl SimplificationAndNormalizationPhase {
    #[inline]
    pub unsafe fn phase_name() -> *const i8 { c"V8.TFTurboshaftSimplificationAndNormalization".as_ptr() }

    #[inline]
    pub unsafe fn synchronization_point_name() -> string_view {
        string_view { __data_: c"TurboshaftSimplificationAndNormalization".as_ptr(), __size_: 40 }
    }
}

pub type NoLinkage = i32;
pub mod no_linkage {
    pub const kNoLinkage: i32 = 0;
}

pub const kNoLinkage: NoLinkage = no_linkage::kNoLinkage;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Pipeline {
    pub data_: *mut PipelineData,
}

impl rt::Destroy for Pipeline {
    #[inline(always)]
    unsafe fn destroy(this: *mut Pipeline) { Pipeline::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Pipeline_ClearComponentsOnFailureScope {
    pub data_: *mut PipelineData,
    pub succeeded_: bool,
}

impl rt::Destroy for Pipeline_ClearComponentsOnFailureScope {
    #[inline(always)]
    unsafe fn destroy(this: *mut Pipeline_ClearComponentsOnFailureScope) {
        Pipeline_ClearComponentsOnFailureScope::dtor(this)
    }
}

impl Pipeline_ClearComponentsOnFailureScope {
    #[inline]
    pub unsafe fn new(data: *mut PipelineData) -> Self { Self { data_: data, succeeded_: false } }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        if (*this).succeeded_ {
            return;
        }
        PipelineData::ClearAllComponents((*this).data_);
        if !PipelineData::broker((*this).data_).is_null() {
            let mut scope = rt::room!(UnparkedScopeIfNeeded);
            UnparkedScopeIfNeeded::ctor(&raw mut scope, PipelineData::broker((*this).data_), true);
            let _scope = rt::guard(&raw mut scope);
            JSHeapBroker::DetachCanonicalHandles_OptimizedCompilationInfo(
                PipelineData::broker((*this).data_),
                PipelineData::info((*this).data_),
            );
        }
    }

    #[inline]
    pub unsafe fn MarkSucceeded(this: *mut Self) { (*this).succeeded_ = true; }
}

impl Pipeline {
    // TODO(dmercadier): remove Linkage for the arguments here and make it an
    // input to the PipelineData constructor instead.
    #[inline]
    pub unsafe fn new_Linkage_ptr(data: *mut PipelineData, linkage: *const Linkage) -> Self {
        let this = Self { data_: data };
        PipelineData::set_linkage(this.data_, linkage);
        this
    }

    #[inline]
    pub unsafe fn new(data: *mut PipelineData, p2: NoLinkage) -> Self { Self { data_: data } }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { PipelineData::set_linkage((*this).data_, std::ptr::null::<Linkage>()); }

    #[inline]
    pub unsafe fn data(this: *const Self) -> *mut PipelineData { (*this).data_ }

    #[inline]
    pub unsafe fn BeginPhaseKind(this: *mut Self, phase_kind_name: *const i8) {
        let statistics = PipelineData::pipeline_statistics(Self::data(this));
        if !statistics.is_null() {
            TurbofanPipelineStatistics::BeginPhaseKind(statistics, phase_kind_name);
        }
    }

    #[inline]
    pub unsafe fn EndPhaseKind(this: *mut Self) {
        let statistics = PipelineData::pipeline_statistics(Self::data(this));
        if !statistics.is_null() {
            TurbofanPipelineStatistics::EndPhaseKind(statistics);
        }
    }

    #[inline]
    pub unsafe fn Run_ebaa(this: *mut Self) -> bool {
        // Setup run scope.
        let _phase_scope = rt::scoped(PhaseScope::new(
            PipelineData::pipeline_statistics((*this).data_),
            AllocateFPRegistersPhase_LinearScanAllocator::phase_name(),
        ));
        let mut temp_zone = ZoneWithName_V8_TFAllocateFPRegisters::new(
            PipelineData::zone_stats((*this).data_),
            AllocateFPRegistersPhase_LinearScanAllocator::phase_name(),
            false,
        );
        let _temp_zone = rt::guard(&raw mut temp_zone);
        let mut origin_scope = rt::room!(NodeOriginTable_PhaseScope);
        NodeOriginTable_PhaseScope::ctor(
            &raw mut origin_scope,
            PipelineData::node_origins((*this).data_),
            AllocateFPRegistersPhase_LinearScanAllocator::phase_name(),
        );
        let _origin_scope = rt::guard(&raw mut origin_scope);
        let mut phase = rt::room!(AllocateFPRegistersPhase_LinearScanAllocator);
        SynchronizationPointSupport::BlockIfRequested(
            SynchronizationPointSupport::Get(),
            AllocateFPRegistersPhase_LinearScanAllocator::synchronization_point_name(),
        );
        AllocateFPRegistersPhase_LinearScanAllocator::Run(
            &raw mut phase,
            (*this).data_,
            ZoneWithName_V8_TFAllocateFPRegisters::to_Zone_ptr(&raw mut temp_zone),
        );
        !OptimizedCompilationInfo::was_cancelled(PipelineData::info((*this).data_))
    }

    #[inline]
    pub unsafe fn Run_d467(this: *mut Self) -> bool {
        // Setup run scope.
        let _phase_scope = rt::scoped(PhaseScope::new(
            PipelineData::pipeline_statistics((*this).data_),
            AllocateGeneralRegistersPhase_LinearScanAllocator::phase_name(),
        ));
        let mut temp_zone = ZoneWithName_V8_TFAllocateGeneralRegisters::new(
            PipelineData::zone_stats((*this).data_),
            AllocateGeneralRegistersPhase_LinearScanAllocator::phase_name(),
            false,
        );
        let _temp_zone = rt::guard(&raw mut temp_zone);
        let mut origin_scope = rt::room!(NodeOriginTable_PhaseScope);
        NodeOriginTable_PhaseScope::ctor(
            &raw mut origin_scope,
            PipelineData::node_origins((*this).data_),
            AllocateGeneralRegistersPhase_LinearScanAllocator::phase_name(),
        );
        let _origin_scope = rt::guard(&raw mut origin_scope);
        let mut phase = rt::room!(AllocateGeneralRegistersPhase_LinearScanAllocator);
        SynchronizationPointSupport::BlockIfRequested(
            SynchronizationPointSupport::Get(),
            AllocateGeneralRegistersPhase_LinearScanAllocator::synchronization_point_name(),
        );
        AllocateGeneralRegistersPhase_LinearScanAllocator::Run(
            &raw mut phase,
            (*this).data_,
            ZoneWithName_V8_TFAllocateGeneralRegisters::to_Zone_ptr(&raw mut temp_zone),
        );
        !OptimizedCompilationInfo::was_cancelled(PipelineData::info((*this).data_))
    }

    #[inline]
    pub unsafe fn Run_5a12(this: *mut Self) -> bool {
        // Setup run scope.
        let _phase_scope = rt::scoped(PhaseScope::new(
            PipelineData::pipeline_statistics((*this).data_),
            AllocateSimd128RegistersPhase_LinearScanAllocator::phase_name(),
        ));
        let mut temp_zone = ZoneWithName_V8_TFAllocateSimd128Registers::new(
            PipelineData::zone_stats((*this).data_),
            AllocateSimd128RegistersPhase_LinearScanAllocator::phase_name(),
            false,
        );
        let _temp_zone = rt::guard(&raw mut temp_zone);
        let mut origin_scope = rt::room!(NodeOriginTable_PhaseScope);
        NodeOriginTable_PhaseScope::ctor(
            &raw mut origin_scope,
            PipelineData::node_origins((*this).data_),
            AllocateSimd128RegistersPhase_LinearScanAllocator::phase_name(),
        );
        let _origin_scope = rt::guard(&raw mut origin_scope);
        let mut phase = rt::room!(AllocateSimd128RegistersPhase_LinearScanAllocator);
        SynchronizationPointSupport::BlockIfRequested(
            SynchronizationPointSupport::Get(),
            AllocateSimd128RegistersPhase_LinearScanAllocator::synchronization_point_name(),
        );
        AllocateSimd128RegistersPhase_LinearScanAllocator::Run(
            &raw mut phase,
            (*this).data_,
            ZoneWithName_V8_TFAllocateSimd128Registers::to_Zone_ptr(&raw mut temp_zone),
        );
        !OptimizedCompilationInfo::was_cancelled(PipelineData::info((*this).data_))
    }

    #[inline]
    pub unsafe fn Run_AssembleCodePhase(this: *mut Self) -> bool {
        // Setup run scope.
        let _phase_scope = rt::scoped(PhaseScope::new(
            PipelineData::pipeline_statistics((*this).data_),
            AssembleCodePhase::phase_name(),
        ));
        let mut temp_zone = ZoneWithName_V8_TFAssembleCode::new(
            PipelineData::zone_stats((*this).data_),
            AssembleCodePhase::phase_name(),
            false,
        );
        let _temp_zone = rt::guard(&raw mut temp_zone);
        let mut origin_scope = rt::room!(NodeOriginTable_PhaseScope);
        NodeOriginTable_PhaseScope::ctor(
            &raw mut origin_scope,
            PipelineData::node_origins((*this).data_),
            AssembleCodePhase::phase_name(),
        );
        let _origin_scope = rt::guard(&raw mut origin_scope);
        let mut phase = rt::room!(AssembleCodePhase);
        SynchronizationPointSupport::BlockIfRequested(
            SynchronizationPointSupport::Get(),
            AssembleCodePhase::synchronization_point_name(),
        );
        AssembleCodePhase::Run(
            &raw mut phase,
            (*this).data_,
            ZoneWithName_V8_TFAssembleCode::to_Zone_ptr(&raw mut temp_zone),
        );
        !OptimizedCompilationInfo::was_cancelled(PipelineData::info((*this).data_))
    }

    #[inline]
    pub unsafe fn Run_AssignSpillSlotsPhase(this: *mut Self) -> bool {
        // Setup run scope.
        let _phase_scope = rt::scoped(PhaseScope::new(
            PipelineData::pipeline_statistics((*this).data_),
            AssignSpillSlotsPhase::phase_name(),
        ));
        let mut temp_zone = ZoneWithName_V8_TFAssignSpillSlots::new(
            PipelineData::zone_stats((*this).data_),
            AssignSpillSlotsPhase::phase_name(),
            false,
        );
        let _temp_zone = rt::guard(&raw mut temp_zone);
        let mut origin_scope = rt::room!(NodeOriginTable_PhaseScope);
        NodeOriginTable_PhaseScope::ctor(
            &raw mut origin_scope,
            PipelineData::node_origins((*this).data_),
            AssignSpillSlotsPhase::phase_name(),
        );
        let _origin_scope = rt::guard(&raw mut origin_scope);
        let mut phase = rt::room!(AssignSpillSlotsPhase);
        SynchronizationPointSupport::BlockIfRequested(
            SynchronizationPointSupport::Get(),
            AssignSpillSlotsPhase::synchronization_point_name(),
        );
        AssignSpillSlotsPhase::Run(
            &raw mut phase,
            (*this).data_,
            ZoneWithName_V8_TFAssignSpillSlots::to_Zone_ptr(&raw mut temp_zone),
        );
        !OptimizedCompilationInfo::was_cancelled(PipelineData::info((*this).data_))
    }

    #[inline]
    pub unsafe fn Run_BlockInstrumentationPhase(this: *mut Self) -> bool {
        // Setup run scope.
        let _phase_scope = rt::scoped(PhaseScope::new(
            PipelineData::pipeline_statistics((*this).data_),
            BlockInstrumentationPhase::phase_name(),
        ));
        let mut temp_zone = ZoneWithName_4408::new(
            PipelineData::zone_stats((*this).data_),
            BlockInstrumentationPhase::phase_name(),
            false,
        );
        let _temp_zone = rt::guard(&raw mut temp_zone);
        let mut origin_scope = rt::room!(NodeOriginTable_PhaseScope);
        NodeOriginTable_PhaseScope::ctor(
            &raw mut origin_scope,
            PipelineData::node_origins((*this).data_),
            BlockInstrumentationPhase::phase_name(),
        );
        let _origin_scope = rt::guard(&raw mut origin_scope);
        let mut phase = rt::room!(BlockInstrumentationPhase);
        SynchronizationPointSupport::BlockIfRequested(
            SynchronizationPointSupport::Get(),
            BlockInstrumentationPhase::synchronization_point_name(),
        );
        BlockInstrumentationPhase::Run(
            &raw mut phase,
            (*this).data_,
            ZoneWithName_4408::to_Zone_ptr(&raw mut temp_zone),
        );
        Self::PrintGraph(this, BlockInstrumentationPhase::phase_name());
        !OptimizedCompilationInfo::was_cancelled(PipelineData::info((*this).data_))
    }

    #[inline]
    pub unsafe fn Run_BlockPositioningPhase(this: *mut Self) -> bool {
        // Setup run scope.
        let _phase_scope = rt::scoped(PhaseScope::new(
            PipelineData::pipeline_statistics((*this).data_),
            BlockPositioningPhase::phase_name(),
        ));
        let mut temp_zone = ZoneWithName_V8_TFBlockPositioning::new(
            PipelineData::zone_stats((*this).data_),
            BlockPositioningPhase::phase_name(),
            false,
        );
        let _temp_zone = rt::guard(&raw mut temp_zone);
        let mut origin_scope = rt::room!(NodeOriginTable_PhaseScope);
        NodeOriginTable_PhaseScope::ctor(
            &raw mut origin_scope,
            PipelineData::node_origins((*this).data_),
            BlockPositioningPhase::phase_name(),
        );
        let _origin_scope = rt::guard(&raw mut origin_scope);
        let mut phase = rt::room!(BlockPositioningPhase);
        SynchronizationPointSupport::BlockIfRequested(
            SynchronizationPointSupport::Get(),
            BlockPositioningPhase::synchronization_point_name(),
        );
        BlockPositioningPhase::Run(
            &raw mut phase,
            (*this).data_,
            ZoneWithName_V8_TFBlockPositioning::to_Zone_ptr(&raw mut temp_zone),
        );
        !OptimizedCompilationInfo::was_cancelled(PipelineData::info((*this).data_))
    }

    #[inline]
    pub unsafe fn Run_BuildGraphPhase_02a7(
        this: *mut Self,
        args: *mut *mut Schedule,
        args_2: *mut *mut Linkage,
    ) -> optional_BailoutReason {
        // Setup run scope.
        let _phase_scope = rt::scoped(PhaseScope::new(
            PipelineData::pipeline_statistics((*this).data_),
            BuildGraphPhase::phase_name(),
        ));
        let mut temp_zone = ZoneWithName_V8_TFTurboshaftBuildGraph::new(
            PipelineData::zone_stats((*this).data_),
            BuildGraphPhase::phase_name(),
            false,
        );
        let _temp_zone = rt::guard(&raw mut temp_zone);
        let mut origin_scope = rt::room!(NodeOriginTable_PhaseScope);
        NodeOriginTable_PhaseScope::ctor(
            &raw mut origin_scope,
            PipelineData::node_origins((*this).data_),
            BuildGraphPhase::phase_name(),
        );
        let _origin_scope = rt::guard(&raw mut origin_scope);
        let mut phase = rt::room!(BuildGraphPhase);
        SynchronizationPointSupport::BlockIfRequested(
            SynchronizationPointSupport::Get(),
            BuildGraphPhase::synchronization_point_name(),
        );
        let result = BuildGraphPhase::Run(
            &raw mut phase,
            (*this).data_,
            ZoneWithName_V8_TFTurboshaftBuildGraph::to_Zone_ptr(&raw mut temp_zone),
            *args,
            *args_2,
        );
        Self::PrintGraph(this, BuildGraphPhase::phase_name());
        if OptimizedCompilationInfo::was_cancelled(PipelineData::info((*this).data_)) {
            optional_BailoutReason::new_BailoutReason_0(bailout_reason::kCancelled)
        } else {
            result
        }
    }

    #[inline]
    pub unsafe fn Run_BuildLiveRangeBundlesPhase(this: *mut Self) -> bool {
        // Setup run scope.
        let _phase_scope = rt::scoped(PhaseScope::new(
            PipelineData::pipeline_statistics((*this).data_),
            BuildLiveRangeBundlesPhase::phase_name(),
        ));
        let mut temp_zone = ZoneWithName_V8_TFBuildLiveRangeBundles::new(
            PipelineData::zone_stats((*this).data_),
            BuildLiveRangeBundlesPhase::phase_name(),
            false,
        );
        let _temp_zone = rt::guard(&raw mut temp_zone);
        let mut origin_scope = rt::room!(NodeOriginTable_PhaseScope);
        NodeOriginTable_PhaseScope::ctor(
            &raw mut origin_scope,
            PipelineData::node_origins((*this).data_),
            BuildLiveRangeBundlesPhase::phase_name(),
        );
        let _origin_scope = rt::guard(&raw mut origin_scope);
        let mut phase = rt::room!(BuildLiveRangeBundlesPhase);
        SynchronizationPointSupport::BlockIfRequested(
            SynchronizationPointSupport::Get(),
            BuildLiveRangeBundlesPhase::synchronization_point_name(),
        );
        BuildLiveRangeBundlesPhase::Run(
            &raw mut phase,
            (*this).data_,
            ZoneWithName_V8_TFBuildLiveRangeBundles::to_Zone_ptr(&raw mut temp_zone),
        );
        !OptimizedCompilationInfo::was_cancelled(PipelineData::info((*this).data_))
    }

    #[inline]
    pub unsafe fn Run_BuildLiveRangesPhase(this: *mut Self) -> bool {
        // Setup run scope.
        let _phase_scope = rt::scoped(PhaseScope::new(
            PipelineData::pipeline_statistics((*this).data_),
            BuildLiveRangesPhase::phase_name(),
        ));
        let mut temp_zone = ZoneWithName_V8_TFBuildLiveRanges::new(
            PipelineData::zone_stats((*this).data_),
            BuildLiveRangesPhase::phase_name(),
            false,
        );
        let _temp_zone = rt::guard(&raw mut temp_zone);
        let mut origin_scope = rt::room!(NodeOriginTable_PhaseScope);
        NodeOriginTable_PhaseScope::ctor(
            &raw mut origin_scope,
            PipelineData::node_origins((*this).data_),
            BuildLiveRangesPhase::phase_name(),
        );
        let _origin_scope = rt::guard(&raw mut origin_scope);
        let mut phase = rt::room!(BuildLiveRangesPhase);
        SynchronizationPointSupport::BlockIfRequested(
            SynchronizationPointSupport::Get(),
            BuildLiveRangesPhase::synchronization_point_name(),
        );
        BuildLiveRangesPhase::Run(
            &raw mut phase,
            (*this).data_,
            ZoneWithName_V8_TFBuildLiveRanges::to_Zone_ptr(&raw mut temp_zone),
        );
        !OptimizedCompilationInfo::was_cancelled(PipelineData::info((*this).data_))
    }

    #[inline]
    pub unsafe fn Run_e7d7(this: *mut Self) -> bool {
        // Setup run scope.
        let _phase_scope = rt::scoped(PhaseScope::new(
            PipelineData::pipeline_statistics((*this).data_),
            CodeEliminationAndSimplificationPhase::phase_name(),
        ));
        let mut temp_zone = ZoneWithName_5a54::new(
            PipelineData::zone_stats((*this).data_),
            CodeEliminationAndSimplificationPhase::phase_name(),
            false,
        );
        let _temp_zone = rt::guard(&raw mut temp_zone);
        let mut origin_scope = rt::room!(NodeOriginTable_PhaseScope);
        NodeOriginTable_PhaseScope::ctor(
            &raw mut origin_scope,
            PipelineData::node_origins((*this).data_),
            CodeEliminationAndSimplificationPhase::phase_name(),
        );
        let _origin_scope = rt::guard(&raw mut origin_scope);
        let mut phase = rt::room!(CodeEliminationAndSimplificationPhase);
        SynchronizationPointSupport::BlockIfRequested(
            SynchronizationPointSupport::Get(),
            CodeEliminationAndSimplificationPhase::synchronization_point_name(),
        );
        CodeEliminationAndSimplificationPhase::Run(
            &raw mut phase,
            (*this).data_,
            ZoneWithName_5a54::to_Zone_ptr(&raw mut temp_zone),
        );
        Self::PrintGraph(this, CodeEliminationAndSimplificationPhase::phase_name());
        !OptimizedCompilationInfo::was_cancelled(PipelineData::info((*this).data_))
    }

    #[inline]
    pub unsafe fn Run_CommitAssignmentPhase(this: *mut Self) -> bool {
        // Setup run scope.
        let _phase_scope = rt::scoped(PhaseScope::new(
            PipelineData::pipeline_statistics((*this).data_),
            CommitAssignmentPhase::phase_name(),
        ));
        let mut temp_zone = ZoneWithName_V8_TFCommitAssignment::new(
            PipelineData::zone_stats((*this).data_),
            CommitAssignmentPhase::phase_name(),
            false,
        );
        let _temp_zone = rt::guard(&raw mut temp_zone);
        let mut origin_scope = rt::room!(NodeOriginTable_PhaseScope);
        NodeOriginTable_PhaseScope::ctor(
            &raw mut origin_scope,
            PipelineData::node_origins((*this).data_),
            CommitAssignmentPhase::phase_name(),
        );
        let _origin_scope = rt::guard(&raw mut origin_scope);
        let mut phase = rt::room!(CommitAssignmentPhase);
        SynchronizationPointSupport::BlockIfRequested(
            SynchronizationPointSupport::Get(),
            CommitAssignmentPhase::synchronization_point_name(),
        );
        CommitAssignmentPhase::Run(
            &raw mut phase,
            (*this).data_,
            ZoneWithName_V8_TFCommitAssignment::to_Zone_ptr(&raw mut temp_zone),
        );
        !OptimizedCompilationInfo::was_cancelled(PipelineData::info((*this).data_))
    }

    #[inline]
    pub unsafe fn Run_ConnectRangesPhase(this: *mut Self) -> bool {
        // Setup run scope.
        let _phase_scope = rt::scoped(PhaseScope::new(
            PipelineData::pipeline_statistics((*this).data_),
            ConnectRangesPhase::phase_name(),
        ));
        let mut temp_zone = ZoneWithName_V8_TFConnectRanges::new(
            PipelineData::zone_stats((*this).data_),
            ConnectRangesPhase::phase_name(),
            false,
        );
        let _temp_zone = rt::guard(&raw mut temp_zone);
        let mut origin_scope = rt::room!(NodeOriginTable_PhaseScope);
        NodeOriginTable_PhaseScope::ctor(
            &raw mut origin_scope,
            PipelineData::node_origins((*this).data_),
            ConnectRangesPhase::phase_name(),
        );
        let _origin_scope = rt::guard(&raw mut origin_scope);
        let mut phase = rt::room!(ConnectRangesPhase);
        SynchronizationPointSupport::BlockIfRequested(
            SynchronizationPointSupport::Get(),
            ConnectRangesPhase::synchronization_point_name(),
        );
        ConnectRangesPhase::Run(
            &raw mut phase,
            (*this).data_,
            ZoneWithName_V8_TFConnectRanges::to_Zone_ptr(&raw mut temp_zone),
        );
        !OptimizedCompilationInfo::was_cancelled(PipelineData::info((*this).data_))
    }

    #[inline]
    pub unsafe fn Run_CsaBranchEliminationPhase(this: *mut Self) -> bool {
        // Setup run scope.
        let _phase_scope = rt::scoped(PhaseScope::new(
            PipelineData::pipeline_statistics((*this).data_),
            CsaBranchEliminationPhase::phase_name(),
        ));
        let mut temp_zone = ZoneWithName_88c9::new(
            PipelineData::zone_stats((*this).data_),
            CsaBranchEliminationPhase::phase_name(),
            false,
        );
        let _temp_zone = rt::guard(&raw mut temp_zone);
        let mut origin_scope = rt::room!(NodeOriginTable_PhaseScope);
        NodeOriginTable_PhaseScope::ctor(
            &raw mut origin_scope,
            PipelineData::node_origins((*this).data_),
            CsaBranchEliminationPhase::phase_name(),
        );
        let _origin_scope = rt::guard(&raw mut origin_scope);
        let mut phase = rt::room!(CsaBranchEliminationPhase);
        SynchronizationPointSupport::BlockIfRequested(
            SynchronizationPointSupport::Get(),
            CsaBranchEliminationPhase::synchronization_point_name(),
        );
        CsaBranchEliminationPhase::Run(
            &raw mut phase,
            (*this).data_,
            ZoneWithName_88c9::to_Zone_ptr(&raw mut temp_zone),
        );
        Self::PrintGraph(this, CsaBranchEliminationPhase::phase_name());
        !OptimizedCompilationInfo::was_cancelled(PipelineData::info((*this).data_))
    }

    #[inline]
    pub unsafe fn Run_CsaEarlyMachineOptimizationPhase(this: *mut Self) -> bool {
        // Setup run scope.
        let _phase_scope = rt::scoped(PhaseScope::new(
            PipelineData::pipeline_statistics((*this).data_),
            CsaEarlyMachineOptimizationPhase::phase_name(),
        ));
        let mut temp_zone = ZoneWithName_bc65::new(
            PipelineData::zone_stats((*this).data_),
            CsaEarlyMachineOptimizationPhase::phase_name(),
            false,
        );
        let _temp_zone = rt::guard(&raw mut temp_zone);
        let mut origin_scope = rt::room!(NodeOriginTable_PhaseScope);
        NodeOriginTable_PhaseScope::ctor(
            &raw mut origin_scope,
            PipelineData::node_origins((*this).data_),
            CsaEarlyMachineOptimizationPhase::phase_name(),
        );
        let _origin_scope = rt::guard(&raw mut origin_scope);
        let mut phase = rt::room!(CsaEarlyMachineOptimizationPhase);
        SynchronizationPointSupport::BlockIfRequested(
            SynchronizationPointSupport::Get(),
            CsaEarlyMachineOptimizationPhase::synchronization_point_name(),
        );
        CsaEarlyMachineOptimizationPhase::Run(
            &raw mut phase,
            (*this).data_,
            ZoneWithName_bc65::to_Zone_ptr(&raw mut temp_zone),
        );
        Self::PrintGraph(this, CsaEarlyMachineOptimizationPhase::phase_name());
        !OptimizedCompilationInfo::was_cancelled(PipelineData::info((*this).data_))
    }

    #[inline]
    pub unsafe fn Run_CsaEffectsComputationPhase(this: *mut Self) -> bool {
        // Setup run scope.
        let _phase_scope = rt::scoped(PhaseScope::new(
            PipelineData::pipeline_statistics((*this).data_),
            CsaEffectsComputationPhase::phase_name(),
        ));
        let mut temp_zone = ZoneWithName_82f8::new(
            PipelineData::zone_stats((*this).data_),
            CsaEffectsComputationPhase::phase_name(),
            false,
        );
        let _temp_zone = rt::guard(&raw mut temp_zone);
        let mut origin_scope = rt::room!(NodeOriginTable_PhaseScope);
        NodeOriginTable_PhaseScope::ctor(
            &raw mut origin_scope,
            PipelineData::node_origins((*this).data_),
            CsaEffectsComputationPhase::phase_name(),
        );
        let _origin_scope = rt::guard(&raw mut origin_scope);
        let mut phase = rt::room!(CsaEffectsComputationPhase);
        SynchronizationPointSupport::BlockIfRequested(
            SynchronizationPointSupport::Get(),
            CsaEffectsComputationPhase::synchronization_point_name(),
        );
        CsaEffectsComputationPhase::Run(
            &raw mut phase,
            (*this).data_,
            ZoneWithName_82f8::to_Zone_ptr(&raw mut temp_zone),
        );
        Self::PrintGraph(this, CsaEffectsComputationPhase::phase_name());
        !OptimizedCompilationInfo::was_cancelled(PipelineData::info((*this).data_))
    }

    #[inline]
    pub unsafe fn Run_CsaLateEscapeAnalysisPhase(this: *mut Self) -> bool {
        // Setup run scope.
        let _phase_scope = rt::scoped(PhaseScope::new(
            PipelineData::pipeline_statistics((*this).data_),
            CsaLateEscapeAnalysisPhase::phase_name(),
        ));
        let mut temp_zone = ZoneWithName_f586::new(
            PipelineData::zone_stats((*this).data_),
            CsaLateEscapeAnalysisPhase::phase_name(),
            false,
        );
        let _temp_zone = rt::guard(&raw mut temp_zone);
        let mut origin_scope = rt::room!(NodeOriginTable_PhaseScope);
        NodeOriginTable_PhaseScope::ctor(
            &raw mut origin_scope,
            PipelineData::node_origins((*this).data_),
            CsaLateEscapeAnalysisPhase::phase_name(),
        );
        let _origin_scope = rt::guard(&raw mut origin_scope);
        let mut phase = rt::room!(CsaLateEscapeAnalysisPhase);
        SynchronizationPointSupport::BlockIfRequested(
            SynchronizationPointSupport::Get(),
            CsaLateEscapeAnalysisPhase::synchronization_point_name(),
        );
        CsaLateEscapeAnalysisPhase::Run(
            &raw mut phase,
            (*this).data_,
            ZoneWithName_f586::to_Zone_ptr(&raw mut temp_zone),
        );
        Self::PrintGraph(this, CsaLateEscapeAnalysisPhase::phase_name());
        !OptimizedCompilationInfo::was_cancelled(PipelineData::info((*this).data_))
    }

    #[inline]
    pub unsafe fn Run_CsaLoadEliminationPhase(this: *mut Self) -> bool {
        // Setup run scope.
        let _phase_scope = rt::scoped(PhaseScope::new(
            PipelineData::pipeline_statistics((*this).data_),
            CsaLoadEliminationPhase::phase_name(),
        ));
        let mut temp_zone = ZoneWithName_6529::new(
            PipelineData::zone_stats((*this).data_),
            CsaLoadEliminationPhase::phase_name(),
            false,
        );
        let _temp_zone = rt::guard(&raw mut temp_zone);
        let mut origin_scope = rt::room!(NodeOriginTable_PhaseScope);
        NodeOriginTable_PhaseScope::ctor(
            &raw mut origin_scope,
            PipelineData::node_origins((*this).data_),
            CsaLoadEliminationPhase::phase_name(),
        );
        let _origin_scope = rt::guard(&raw mut origin_scope);
        let mut phase = rt::room!(CsaLoadEliminationPhase);
        SynchronizationPointSupport::BlockIfRequested(
            SynchronizationPointSupport::Get(),
            CsaLoadEliminationPhase::synchronization_point_name(),
        );
        CsaLoadEliminationPhase::Run(&raw mut phase, (*this).data_, ZoneWithName_6529::to_Zone_ptr(&raw mut temp_zone));
        Self::PrintGraph(this, CsaLoadEliminationPhase::phase_name());
        !OptimizedCompilationInfo::was_cancelled(PipelineData::info((*this).data_))
    }

    #[inline]
    pub unsafe fn Run_CsaMemoryOptimizationPhase(this: *mut Self) -> bool {
        // Setup run scope.
        let _phase_scope = rt::scoped(PhaseScope::new(
            PipelineData::pipeline_statistics((*this).data_),
            CsaMemoryOptimizationPhase::phase_name(),
        ));
        let mut temp_zone = ZoneWithName_28be::new(
            PipelineData::zone_stats((*this).data_),
            CsaMemoryOptimizationPhase::phase_name(),
            false,
        );
        let _temp_zone = rt::guard(&raw mut temp_zone);
        let mut origin_scope = rt::room!(NodeOriginTable_PhaseScope);
        NodeOriginTable_PhaseScope::ctor(
            &raw mut origin_scope,
            PipelineData::node_origins((*this).data_),
            CsaMemoryOptimizationPhase::phase_name(),
        );
        let _origin_scope = rt::guard(&raw mut origin_scope);
        let mut phase = rt::room!(CsaMemoryOptimizationPhase);
        SynchronizationPointSupport::BlockIfRequested(
            SynchronizationPointSupport::Get(),
            CsaMemoryOptimizationPhase::synchronization_point_name(),
        );
        CsaMemoryOptimizationPhase::Run(
            &raw mut phase,
            (*this).data_,
            ZoneWithName_28be::to_Zone_ptr(&raw mut temp_zone),
        );
        Self::PrintGraph(this, CsaMemoryOptimizationPhase::phase_name());
        !OptimizedCompilationInfo::was_cancelled(PipelineData::info((*this).data_))
    }

    #[inline]
    pub unsafe fn Run_DebugFeatureLoweringPhase(this: *mut Self) -> bool {
        // Setup run scope.
        let _phase_scope = rt::scoped(PhaseScope::new(
            PipelineData::pipeline_statistics((*this).data_),
            DebugFeatureLoweringPhase::phase_name(),
        ));
        let mut temp_zone = ZoneWithName_17f4::new(
            PipelineData::zone_stats((*this).data_),
            DebugFeatureLoweringPhase::phase_name(),
            false,
        );
        let _temp_zone = rt::guard(&raw mut temp_zone);
        let mut origin_scope = rt::room!(NodeOriginTable_PhaseScope);
        NodeOriginTable_PhaseScope::ctor(
            &raw mut origin_scope,
            PipelineData::node_origins((*this).data_),
            DebugFeatureLoweringPhase::phase_name(),
        );
        let _origin_scope = rt::guard(&raw mut origin_scope);
        let mut phase = rt::room!(DebugFeatureLoweringPhase);
        SynchronizationPointSupport::BlockIfRequested(
            SynchronizationPointSupport::Get(),
            DebugFeatureLoweringPhase::synchronization_point_name(),
        );
        DebugFeatureLoweringPhase::Run(
            &raw mut phase,
            (*this).data_,
            ZoneWithName_17f4::to_Zone_ptr(&raw mut temp_zone),
        );
        Self::PrintGraph(this, DebugFeatureLoweringPhase::phase_name());
        !OptimizedCompilationInfo::was_cancelled(PipelineData::info((*this).data_))
    }

    #[inline]
    pub unsafe fn Run_DecompressionOptimizationPhase(this: *mut Self) -> bool {
        // Setup run scope.
        let _phase_scope = rt::scoped(PhaseScope::new(
            PipelineData::pipeline_statistics((*this).data_),
            DecompressionOptimizationPhase::phase_name(),
        ));
        let mut temp_zone = ZoneWithName_48d7::new(
            PipelineData::zone_stats((*this).data_),
            DecompressionOptimizationPhase::phase_name(),
            false,
        );
        let _temp_zone = rt::guard(&raw mut temp_zone);
        let mut origin_scope = rt::room!(NodeOriginTable_PhaseScope);
        NodeOriginTable_PhaseScope::ctor(
            &raw mut origin_scope,
            PipelineData::node_origins((*this).data_),
            DecompressionOptimizationPhase::phase_name(),
        );
        let _origin_scope = rt::guard(&raw mut origin_scope);
        let mut phase = rt::room!(DecompressionOptimizationPhase);
        SynchronizationPointSupport::BlockIfRequested(
            SynchronizationPointSupport::Get(),
            DecompressionOptimizationPhase::synchronization_point_name(),
        );
        DecompressionOptimizationPhase::Run(
            &raw mut phase,
            (*this).data_,
            ZoneWithName_48d7::to_Zone_ptr(&raw mut temp_zone),
        );
        Self::PrintGraph(this, DecompressionOptimizationPhase::phase_name());
        !OptimizedCompilationInfo::was_cancelled(PipelineData::info((*this).data_))
    }

    #[inline]
    pub unsafe fn Run_FinalizeCodePhase(this: *mut Self) -> bool {
        // Setup run scope.
        let _phase_scope = rt::scoped(PhaseScope::new(
            PipelineData::pipeline_statistics((*this).data_),
            FinalizeCodePhase::phase_name(),
        ));
        let mut temp_zone = ZoneWithName_V8_TFFinalizeCode::new(
            PipelineData::zone_stats((*this).data_),
            FinalizeCodePhase::phase_name(),
            false,
        );
        let _temp_zone = rt::guard(&raw mut temp_zone);
        let mut origin_scope = rt::room!(NodeOriginTable_PhaseScope);
        NodeOriginTable_PhaseScope::ctor(
            &raw mut origin_scope,
            PipelineData::node_origins((*this).data_),
            FinalizeCodePhase::phase_name(),
        );
        let _origin_scope = rt::guard(&raw mut origin_scope);
        let mut phase = rt::room!(FinalizeCodePhase);
        SynchronizationPointSupport::BlockIfRequested(
            SynchronizationPointSupport::Get(),
            FinalizeCodePhase::synchronization_point_name(),
        );
        FinalizeCodePhase::Run(
            &raw mut phase,
            (*this).data_,
            ZoneWithName_V8_TFFinalizeCode::to_Zone_ptr(&raw mut temp_zone),
        );
        !OptimizedCompilationInfo::was_cancelled(PipelineData::info((*this).data_))
    }

    #[inline]
    pub unsafe fn Run_FrameElisionPhase(this: *mut Self) -> bool {
        // Setup run scope.
        let _phase_scope = rt::scoped(PhaseScope::new(
            PipelineData::pipeline_statistics((*this).data_),
            FrameElisionPhase::phase_name(),
        ));
        let mut temp_zone = ZoneWithName_V8_TFFrameElision::new(
            PipelineData::zone_stats((*this).data_),
            FrameElisionPhase::phase_name(),
            false,
        );
        let _temp_zone = rt::guard(&raw mut temp_zone);
        let mut origin_scope = rt::room!(NodeOriginTable_PhaseScope);
        NodeOriginTable_PhaseScope::ctor(
            &raw mut origin_scope,
            PipelineData::node_origins((*this).data_),
            FrameElisionPhase::phase_name(),
        );
        let _origin_scope = rt::guard(&raw mut origin_scope);
        let mut phase = rt::room!(FrameElisionPhase);
        SynchronizationPointSupport::BlockIfRequested(
            SynchronizationPointSupport::Get(),
            FrameElisionPhase::synchronization_point_name(),
        );
        FrameElisionPhase::Run(
            &raw mut phase,
            (*this).data_,
            ZoneWithName_V8_TFFrameElision::to_Zone_ptr(&raw mut temp_zone),
        );
        !OptimizedCompilationInfo::was_cancelled(PipelineData::info((*this).data_))
    }

    #[inline]
    pub unsafe fn Run_4c55(
        this: *mut Self,
        args: *mut *mut CallDescriptor,
        args_2: *mut *mut Linkage,
        args_3: *mut *mut CodeTracer,
    ) -> optional_BailoutReason {
        // Setup run scope.
        let _phase_scope = rt::scoped(PhaseScope::new(
            PipelineData::pipeline_statistics((*this).data_),
            InstructionSelectionPhase::phase_name(),
        ));
        let mut temp_zone = ZoneWithName_90de::new(
            PipelineData::zone_stats((*this).data_),
            InstructionSelectionPhase::phase_name(),
            false,
        );
        let _temp_zone = rt::guard(&raw mut temp_zone);
        let mut origin_scope = rt::room!(NodeOriginTable_PhaseScope);
        NodeOriginTable_PhaseScope::ctor(
            &raw mut origin_scope,
            PipelineData::node_origins((*this).data_),
            InstructionSelectionPhase::phase_name(),
        );
        let _origin_scope = rt::guard(&raw mut origin_scope);
        let mut phase = rt::room!(InstructionSelectionPhase);
        SynchronizationPointSupport::BlockIfRequested(
            SynchronizationPointSupport::Get(),
            InstructionSelectionPhase::synchronization_point_name(),
        );
        let result = InstructionSelectionPhase::Run(
            &raw mut phase,
            (*this).data_,
            ZoneWithName_90de::to_Zone_ptr(&raw mut temp_zone),
            *args,
            *args_2,
            *args_3,
        );
        if OptimizedCompilationInfo::was_cancelled(PipelineData::info((*this).data_)) {
            optional_BailoutReason::new_BailoutReason_0(bailout_reason::kCancelled)
        } else {
            result
        }
    }

    #[inline]
    pub unsafe fn Run_Int64LoweringPhase(this: *mut Self) -> bool {
        // Setup run scope.
        let _phase_scope = rt::scoped(PhaseScope::new(
            PipelineData::pipeline_statistics((*this).data_),
            Int64LoweringPhase::phase_name(),
        ));
        let mut temp_zone = ZoneWithName_V8_TFTurboshaftInt64Lowering::new(
            PipelineData::zone_stats((*this).data_),
            Int64LoweringPhase::phase_name(),
            false,
        );
        let _temp_zone = rt::guard(&raw mut temp_zone);
        let mut origin_scope = rt::room!(NodeOriginTable_PhaseScope);
        NodeOriginTable_PhaseScope::ctor(
            &raw mut origin_scope,
            PipelineData::node_origins((*this).data_),
            Int64LoweringPhase::phase_name(),
        );
        let _origin_scope = rt::guard(&raw mut origin_scope);
        let mut phase = rt::room!(Int64LoweringPhase);
        SynchronizationPointSupport::BlockIfRequested(
            SynchronizationPointSupport::Get(),
            Int64LoweringPhase::synchronization_point_name(),
        );
        Int64LoweringPhase::Run(
            &raw mut phase,
            (*this).data_,
            ZoneWithName_V8_TFTurboshaftInt64Lowering::to_Zone_ptr(&raw mut temp_zone),
        );
        Self::PrintGraph(this, Int64LoweringPhase::phase_name());
        !OptimizedCompilationInfo::was_cancelled(PipelineData::info((*this).data_))
    }

    #[inline]
    pub unsafe fn Run_JumpThreadingPhase(this: *mut Self) -> bool {
        // Setup run scope.
        let _phase_scope = rt::scoped(PhaseScope::new(
            PipelineData::pipeline_statistics((*this).data_),
            JumpThreadingPhase::phase_name(),
        ));
        let mut temp_zone = ZoneWithName_V8_TFJumpThreading::new(
            PipelineData::zone_stats((*this).data_),
            JumpThreadingPhase::phase_name(),
            false,
        );
        let _temp_zone = rt::guard(&raw mut temp_zone);
        let mut origin_scope = rt::room!(NodeOriginTable_PhaseScope);
        NodeOriginTable_PhaseScope::ctor(
            &raw mut origin_scope,
            PipelineData::node_origins((*this).data_),
            JumpThreadingPhase::phase_name(),
        );
        let _origin_scope = rt::guard(&raw mut origin_scope);
        let mut phase = rt::room!(JumpThreadingPhase);
        SynchronizationPointSupport::BlockIfRequested(
            SynchronizationPointSupport::Get(),
            JumpThreadingPhase::synchronization_point_name(),
        );
        JumpThreadingPhase::Run(
            &raw mut phase,
            (*this).data_,
            ZoneWithName_V8_TFJumpThreading::to_Zone_ptr(&raw mut temp_zone),
        );
        !OptimizedCompilationInfo::was_cancelled(PipelineData::info((*this).data_))
    }

    #[inline]
    pub unsafe fn Run_LoadEliminationPhase(this: *mut Self) -> bool {
        // Setup run scope.
        let _phase_scope = rt::scoped(PhaseScope::new(
            PipelineData::pipeline_statistics((*this).data_),
            LoadEliminationPhase::phase_name(),
        ));
        let mut temp_zone = ZoneWithName_V8_TFTurboshaftLoadElimination::new(
            PipelineData::zone_stats((*this).data_),
            LoadEliminationPhase::phase_name(),
            false,
        );
        let _temp_zone = rt::guard(&raw mut temp_zone);
        let mut origin_scope = rt::room!(NodeOriginTable_PhaseScope);
        NodeOriginTable_PhaseScope::ctor(
            &raw mut origin_scope,
            PipelineData::node_origins((*this).data_),
            LoadEliminationPhase::phase_name(),
        );
        let _origin_scope = rt::guard(&raw mut origin_scope);
        let mut phase = rt::room!(LoadEliminationPhase);
        SynchronizationPointSupport::BlockIfRequested(
            SynchronizationPointSupport::Get(),
            LoadEliminationPhase::synchronization_point_name(),
        );
        LoadEliminationPhase::Run(
            &raw mut phase,
            (*this).data_,
            ZoneWithName_V8_TFTurboshaftLoadElimination::to_Zone_ptr(&raw mut temp_zone),
        );
        Self::PrintGraph(this, LoadEliminationPhase::phase_name());
        !OptimizedCompilationInfo::was_cancelled(PipelineData::info((*this).data_))
    }

    #[inline]
    pub unsafe fn Run_LoopOptimizationPhase(this: *mut Self) -> bool {
        // Setup run scope.
        let _phase_scope = rt::scoped(PhaseScope::new(
            PipelineData::pipeline_statistics((*this).data_),
            LoopOptimizationPhase::phase_name(),
        ));
        let mut temp_zone = ZoneWithName_V8_TFTurboshaftLoopOptimization::new(
            PipelineData::zone_stats((*this).data_),
            LoopOptimizationPhase::phase_name(),
            false,
        );
        let _temp_zone = rt::guard(&raw mut temp_zone);
        let mut origin_scope = rt::room!(NodeOriginTable_PhaseScope);
        NodeOriginTable_PhaseScope::ctor(
            &raw mut origin_scope,
            PipelineData::node_origins((*this).data_),
            LoopOptimizationPhase::phase_name(),
        );
        let _origin_scope = rt::guard(&raw mut origin_scope);
        let mut phase = rt::room!(LoopOptimizationPhase);
        SynchronizationPointSupport::BlockIfRequested(
            SynchronizationPointSupport::Get(),
            LoopOptimizationPhase::synchronization_point_name(),
        );
        LoopOptimizationPhase::Run(
            &raw mut phase,
            (*this).data_,
            ZoneWithName_V8_TFTurboshaftLoopOptimization::to_Zone_ptr(&raw mut temp_zone),
        );
        Self::PrintGraph(this, LoopOptimizationPhase::phase_name());
        !OptimizedCompilationInfo::was_cancelled(PipelineData::info((*this).data_))
    }

    #[inline]
    pub unsafe fn Run_LoopPeelingPhase(this: *mut Self) -> bool {
        // Setup run scope.
        let _phase_scope = rt::scoped(PhaseScope::new(
            PipelineData::pipeline_statistics((*this).data_),
            LoopPeelingPhase::phase_name(),
        ));
        let mut temp_zone = ZoneWithName_V8_TFTurboshaftLoopPeeling::new(
            PipelineData::zone_stats((*this).data_),
            LoopPeelingPhase::phase_name(),
            false,
        );
        let _temp_zone = rt::guard(&raw mut temp_zone);
        let mut origin_scope = rt::room!(NodeOriginTable_PhaseScope);
        NodeOriginTable_PhaseScope::ctor(
            &raw mut origin_scope,
            PipelineData::node_origins((*this).data_),
            LoopPeelingPhase::phase_name(),
        );
        let _origin_scope = rt::guard(&raw mut origin_scope);
        let mut phase = rt::room!(LoopPeelingPhase);
        SynchronizationPointSupport::BlockIfRequested(
            SynchronizationPointSupport::Get(),
            LoopPeelingPhase::synchronization_point_name(),
        );
        LoopPeelingPhase::Run(
            &raw mut phase,
            (*this).data_,
            ZoneWithName_V8_TFTurboshaftLoopPeeling::to_Zone_ptr(&raw mut temp_zone),
        );
        Self::PrintGraph(this, LoopPeelingPhase::phase_name());
        !OptimizedCompilationInfo::was_cancelled(PipelineData::info((*this).data_))
    }

    #[inline]
    pub unsafe fn Run_LoopUnrollingPhase(this: *mut Self) -> bool {
        // Setup run scope.
        let _phase_scope = rt::scoped(PhaseScope::new(
            PipelineData::pipeline_statistics((*this).data_),
            LoopUnrollingPhase::phase_name(),
        ));
        let mut temp_zone = ZoneWithName_V8_TFTurboshaftLoopUnrolling::new(
            PipelineData::zone_stats((*this).data_),
            LoopUnrollingPhase::phase_name(),
            false,
        );
        let _temp_zone = rt::guard(&raw mut temp_zone);
        let mut origin_scope = rt::room!(NodeOriginTable_PhaseScope);
        NodeOriginTable_PhaseScope::ctor(
            &raw mut origin_scope,
            PipelineData::node_origins((*this).data_),
            LoopUnrollingPhase::phase_name(),
        );
        let _origin_scope = rt::guard(&raw mut origin_scope);
        let mut phase = rt::room!(LoopUnrollingPhase);
        SynchronizationPointSupport::BlockIfRequested(
            SynchronizationPointSupport::Get(),
            LoopUnrollingPhase::synchronization_point_name(),
        );
        LoopUnrollingPhase::Run(
            &raw mut phase,
            (*this).data_,
            ZoneWithName_V8_TFTurboshaftLoopUnrolling::to_Zone_ptr(&raw mut temp_zone),
        );
        Self::PrintGraph(this, LoopUnrollingPhase::phase_name());
        !OptimizedCompilationInfo::was_cancelled(PipelineData::info((*this).data_))
    }

    #[inline]
    pub unsafe fn Run_MachineLoweringPhase(this: *mut Self) -> bool {
        // Setup run scope.
        let _phase_scope = rt::scoped(PhaseScope::new(
            PipelineData::pipeline_statistics((*this).data_),
            MachineLoweringPhase::phase_name(),
        ));
        let mut temp_zone = ZoneWithName_V8_TFTurboshaftMachineLowering::new(
            PipelineData::zone_stats((*this).data_),
            MachineLoweringPhase::phase_name(),
            false,
        );
        let _temp_zone = rt::guard(&raw mut temp_zone);
        let mut origin_scope = rt::room!(NodeOriginTable_PhaseScope);
        NodeOriginTable_PhaseScope::ctor(
            &raw mut origin_scope,
            PipelineData::node_origins((*this).data_),
            MachineLoweringPhase::phase_name(),
        );
        let _origin_scope = rt::guard(&raw mut origin_scope);
        let mut phase = rt::room!(MachineLoweringPhase);
        SynchronizationPointSupport::BlockIfRequested(
            SynchronizationPointSupport::Get(),
            MachineLoweringPhase::synchronization_point_name(),
        );
        MachineLoweringPhase::Run(
            &raw mut phase,
            (*this).data_,
            ZoneWithName_V8_TFTurboshaftMachineLowering::to_Zone_ptr(&raw mut temp_zone),
        );
        Self::PrintGraph(this, MachineLoweringPhase::phase_name());
        !OptimizedCompilationInfo::was_cancelled(PipelineData::info((*this).data_))
    }

    #[inline]
    pub unsafe fn Run_MeetRegisterConstraintsPhase(this: *mut Self) -> bool {
        // Setup run scope.
        let _phase_scope = rt::scoped(PhaseScope::new(
            PipelineData::pipeline_statistics((*this).data_),
            MeetRegisterConstraintsPhase::phase_name(),
        ));
        let mut temp_zone = ZoneWithName_V8_TFMeetRegisterConstraints::new(
            PipelineData::zone_stats((*this).data_),
            MeetRegisterConstraintsPhase::phase_name(),
            false,
        );
        let _temp_zone = rt::guard(&raw mut temp_zone);
        let mut origin_scope = rt::room!(NodeOriginTable_PhaseScope);
        NodeOriginTable_PhaseScope::ctor(
            &raw mut origin_scope,
            PipelineData::node_origins((*this).data_),
            MeetRegisterConstraintsPhase::phase_name(),
        );
        let _origin_scope = rt::guard(&raw mut origin_scope);
        let mut phase = rt::room!(MeetRegisterConstraintsPhase);
        SynchronizationPointSupport::BlockIfRequested(
            SynchronizationPointSupport::Get(),
            MeetRegisterConstraintsPhase::synchronization_point_name(),
        );
        MeetRegisterConstraintsPhase::Run(
            &raw mut phase,
            (*this).data_,
            ZoneWithName_V8_TFMeetRegisterConstraints::to_Zone_ptr(&raw mut temp_zone),
        );
        !OptimizedCompilationInfo::was_cancelled(PipelineData::info((*this).data_))
    }

    #[inline]
    pub unsafe fn Run_MemoryOptimizationPhase(this: *mut Self) -> bool {
        // Setup run scope.
        let _phase_scope = rt::scoped(PhaseScope::new(
            PipelineData::pipeline_statistics((*this).data_),
            MemoryOptimizationPhase::phase_name(),
        ));
        let mut temp_zone = ZoneWithName_8bcc::new(
            PipelineData::zone_stats((*this).data_),
            MemoryOptimizationPhase::phase_name(),
            false,
        );
        let _temp_zone = rt::guard(&raw mut temp_zone);
        let mut origin_scope = rt::room!(NodeOriginTable_PhaseScope);
        NodeOriginTable_PhaseScope::ctor(
            &raw mut origin_scope,
            PipelineData::node_origins((*this).data_),
            MemoryOptimizationPhase::phase_name(),
        );
        let _origin_scope = rt::guard(&raw mut origin_scope);
        let mut phase = rt::room!(MemoryOptimizationPhase);
        SynchronizationPointSupport::BlockIfRequested(
            SynchronizationPointSupport::Get(),
            MemoryOptimizationPhase::synchronization_point_name(),
        );
        MemoryOptimizationPhase::Run(&raw mut phase, (*this).data_, ZoneWithName_8bcc::to_Zone_ptr(&raw mut temp_zone));
        Self::PrintGraph(this, MemoryOptimizationPhase::phase_name());
        !OptimizedCompilationInfo::was_cancelled(PipelineData::info((*this).data_))
    }

    #[inline]
    pub unsafe fn Run_OptimizeMovesPhase(this: *mut Self) -> bool {
        // Setup run scope.
        let _phase_scope = rt::scoped(PhaseScope::new(
            PipelineData::pipeline_statistics((*this).data_),
            OptimizeMovesPhase::phase_name(),
        ));
        let mut temp_zone = ZoneWithName_V8_TFOptimizeMoves::new(
            PipelineData::zone_stats((*this).data_),
            OptimizeMovesPhase::phase_name(),
            false,
        );
        let _temp_zone = rt::guard(&raw mut temp_zone);
        let mut origin_scope = rt::room!(NodeOriginTable_PhaseScope);
        NodeOriginTable_PhaseScope::ctor(
            &raw mut origin_scope,
            PipelineData::node_origins((*this).data_),
            OptimizeMovesPhase::phase_name(),
        );
        let _origin_scope = rt::guard(&raw mut origin_scope);
        let mut phase = rt::room!(OptimizeMovesPhase);
        SynchronizationPointSupport::BlockIfRequested(
            SynchronizationPointSupport::Get(),
            OptimizeMovesPhase::synchronization_point_name(),
        );
        OptimizeMovesPhase::Run(
            &raw mut phase,
            (*this).data_,
            ZoneWithName_V8_TFOptimizeMoves::to_Zone_ptr(&raw mut temp_zone),
        );
        !OptimizedCompilationInfo::was_cancelled(PipelineData::info((*this).data_))
    }

    #[inline]
    pub unsafe fn Run_PopulateReferenceMapsPhase(this: *mut Self) -> bool {
        // Setup run scope.
        let _phase_scope = rt::scoped(PhaseScope::new(
            PipelineData::pipeline_statistics((*this).data_),
            PopulateReferenceMapsPhase::phase_name(),
        ));
        let mut temp_zone = ZoneWithName_V8_TFPopulateReferenceMaps::new(
            PipelineData::zone_stats((*this).data_),
            PopulateReferenceMapsPhase::phase_name(),
            false,
        );
        let _temp_zone = rt::guard(&raw mut temp_zone);
        let mut origin_scope = rt::room!(NodeOriginTable_PhaseScope);
        NodeOriginTable_PhaseScope::ctor(
            &raw mut origin_scope,
            PipelineData::node_origins((*this).data_),
            PopulateReferenceMapsPhase::phase_name(),
        );
        let _origin_scope = rt::guard(&raw mut origin_scope);
        let mut phase = rt::room!(PopulateReferenceMapsPhase);
        SynchronizationPointSupport::BlockIfRequested(
            SynchronizationPointSupport::Get(),
            PopulateReferenceMapsPhase::synchronization_point_name(),
        );
        PopulateReferenceMapsPhase::Run(
            &raw mut phase,
            (*this).data_,
            ZoneWithName_V8_TFPopulateReferenceMaps::to_Zone_ptr(&raw mut temp_zone),
        );
        !OptimizedCompilationInfo::was_cancelled(PipelineData::info((*this).data_))
    }

    #[inline]
    pub unsafe fn Run_530b(this: *mut Self, args: *mut *const ProfileDataFromFile) -> bool {
        // Setup run scope.
        let _phase_scope = rt::scoped(PhaseScope::new(
            PipelineData::pipeline_statistics((*this).data_),
            ProfileApplicationPhase::phase_name(),
        ));
        let mut temp_zone = ZoneWithName_339c::new(
            PipelineData::zone_stats((*this).data_),
            ProfileApplicationPhase::phase_name(),
            false,
        );
        let _temp_zone = rt::guard(&raw mut temp_zone);
        let mut origin_scope = rt::room!(NodeOriginTable_PhaseScope);
        NodeOriginTable_PhaseScope::ctor(
            &raw mut origin_scope,
            PipelineData::node_origins((*this).data_),
            ProfileApplicationPhase::phase_name(),
        );
        let _origin_scope = rt::guard(&raw mut origin_scope);
        let mut phase = rt::room!(ProfileApplicationPhase);
        SynchronizationPointSupport::BlockIfRequested(
            SynchronizationPointSupport::Get(),
            ProfileApplicationPhase::synchronization_point_name(),
        );
        ProfileApplicationPhase::Run(
            &raw mut phase,
            (*this).data_,
            ZoneWithName_339c::to_Zone_ptr(&raw mut temp_zone),
            *args,
        );
        Self::PrintGraph(this, ProfileApplicationPhase::phase_name());
        !OptimizedCompilationInfo::was_cancelled(PipelineData::info((*this).data_))
    }

    #[inline]
    pub unsafe fn Run_RandomReschedulingPhase(this: *mut Self) -> bool {
        // Setup run scope.
        let _phase_scope = rt::scoped(PhaseScope::new(
            PipelineData::pipeline_statistics((*this).data_),
            RandomReschedulingPhase::phase_name(),
        ));
        let mut temp_zone = ZoneWithName_a7f4::new(
            PipelineData::zone_stats((*this).data_),
            RandomReschedulingPhase::phase_name(),
            false,
        );
        let _temp_zone = rt::guard(&raw mut temp_zone);
        let mut origin_scope = rt::room!(NodeOriginTable_PhaseScope);
        NodeOriginTable_PhaseScope::ctor(
            &raw mut origin_scope,
            PipelineData::node_origins((*this).data_),
            RandomReschedulingPhase::phase_name(),
        );
        let _origin_scope = rt::guard(&raw mut origin_scope);
        let mut phase = rt::room!(RandomReschedulingPhase);
        SynchronizationPointSupport::BlockIfRequested(
            SynchronizationPointSupport::Get(),
            RandomReschedulingPhase::synchronization_point_name(),
        );
        RandomReschedulingPhase::Run(&raw mut phase, (*this).data_, ZoneWithName_a7f4::to_Zone_ptr(&raw mut temp_zone));
        Self::PrintGraph(this, RandomReschedulingPhase::phase_name());
        !OptimizedCompilationInfo::was_cancelled(PipelineData::info((*this).data_))
    }

    #[inline]
    pub unsafe fn Run_ResolveControlFlowPhase(this: *mut Self) -> bool {
        // Setup run scope.
        let _phase_scope = rt::scoped(PhaseScope::new(
            PipelineData::pipeline_statistics((*this).data_),
            ResolveControlFlowPhase::phase_name(),
        ));
        let mut temp_zone = ZoneWithName_V8_TFResolveControlFlow::new(
            PipelineData::zone_stats((*this).data_),
            ResolveControlFlowPhase::phase_name(),
            false,
        );
        let _temp_zone = rt::guard(&raw mut temp_zone);
        let mut origin_scope = rt::room!(NodeOriginTable_PhaseScope);
        NodeOriginTable_PhaseScope::ctor(
            &raw mut origin_scope,
            PipelineData::node_origins((*this).data_),
            ResolveControlFlowPhase::phase_name(),
        );
        let _origin_scope = rt::guard(&raw mut origin_scope);
        let mut phase = rt::room!(ResolveControlFlowPhase);
        SynchronizationPointSupport::BlockIfRequested(
            SynchronizationPointSupport::Get(),
            ResolveControlFlowPhase::synchronization_point_name(),
        );
        ResolveControlFlowPhase::Run(
            &raw mut phase,
            (*this).data_,
            ZoneWithName_V8_TFResolveControlFlow::to_Zone_ptr(&raw mut temp_zone),
        );
        !OptimizedCompilationInfo::was_cancelled(PipelineData::info((*this).data_))
    }

    #[inline]
    pub unsafe fn Run_ResolvePhisPhase(this: *mut Self) -> bool {
        // Setup run scope.
        let _phase_scope = rt::scoped(PhaseScope::new(
            PipelineData::pipeline_statistics((*this).data_),
            ResolvePhisPhase::phase_name(),
        ));
        let mut temp_zone = ZoneWithName_V8_TFResolvePhis::new(
            PipelineData::zone_stats((*this).data_),
            ResolvePhisPhase::phase_name(),
            false,
        );
        let _temp_zone = rt::guard(&raw mut temp_zone);
        let mut origin_scope = rt::room!(NodeOriginTable_PhaseScope);
        NodeOriginTable_PhaseScope::ctor(
            &raw mut origin_scope,
            PipelineData::node_origins((*this).data_),
            ResolvePhisPhase::phase_name(),
        );
        let _origin_scope = rt::guard(&raw mut origin_scope);
        let mut phase = rt::room!(ResolvePhisPhase);
        SynchronizationPointSupport::BlockIfRequested(
            SynchronizationPointSupport::Get(),
            ResolvePhisPhase::synchronization_point_name(),
        );
        ResolvePhisPhase::Run(
            &raw mut phase,
            (*this).data_,
            ZoneWithName_V8_TFResolvePhis::to_Zone_ptr(&raw mut temp_zone),
        );
        !OptimizedCompilationInfo::was_cancelled(PipelineData::info((*this).data_))
    }

    #[inline]
    pub unsafe fn Run_7b62(this: *mut Self) -> bool {
        // Setup run scope.
        let _phase_scope = rt::scoped(PhaseScope::new(
            PipelineData::pipeline_statistics((*this).data_),
            SimplificationAndNormalizationPhase::phase_name(),
        ));
        let mut temp_zone = ZoneWithName_86d5::new(
            PipelineData::zone_stats((*this).data_),
            SimplificationAndNormalizationPhase::phase_name(),
            false,
        );
        let _temp_zone = rt::guard(&raw mut temp_zone);
        let mut origin_scope = rt::room!(NodeOriginTable_PhaseScope);
        NodeOriginTable_PhaseScope::ctor(
            &raw mut origin_scope,
            PipelineData::node_origins((*this).data_),
            SimplificationAndNormalizationPhase::phase_name(),
        );
        let _origin_scope = rt::guard(&raw mut origin_scope);
        let mut phase = rt::room!(SimplificationAndNormalizationPhase);
        SynchronizationPointSupport::BlockIfRequested(
            SynchronizationPointSupport::Get(),
            SimplificationAndNormalizationPhase::synchronization_point_name(),
        );
        SimplificationAndNormalizationPhase::Run(
            &raw mut phase,
            (*this).data_,
            ZoneWithName_86d5::to_Zone_ptr(&raw mut temp_zone),
        );
        Self::PrintGraph(this, SimplificationAndNormalizationPhase::phase_name());
        !OptimizedCompilationInfo::was_cancelled(PipelineData::info((*this).data_))
    }

    #[inline]
    pub unsafe fn Run_SpecialRPOSchedulingPhase(this: *mut Self) -> bool {
        // Setup run scope.
        let _phase_scope = rt::scoped(PhaseScope::new(
            PipelineData::pipeline_statistics((*this).data_),
            SpecialRPOSchedulingPhase::phase_name(),
        ));
        let mut temp_zone = ZoneWithName_c085::new(
            PipelineData::zone_stats((*this).data_),
            SpecialRPOSchedulingPhase::phase_name(),
            false,
        );
        let _temp_zone = rt::guard(&raw mut temp_zone);
        let mut origin_scope = rt::room!(NodeOriginTable_PhaseScope);
        NodeOriginTable_PhaseScope::ctor(
            &raw mut origin_scope,
            PipelineData::node_origins((*this).data_),
            SpecialRPOSchedulingPhase::phase_name(),
        );
        let _origin_scope = rt::guard(&raw mut origin_scope);
        let mut phase = rt::room!(SpecialRPOSchedulingPhase);
        SynchronizationPointSupport::BlockIfRequested(
            SynchronizationPointSupport::Get(),
            SpecialRPOSchedulingPhase::synchronization_point_name(),
        );
        SpecialRPOSchedulingPhase::Run(
            &raw mut phase,
            (*this).data_,
            ZoneWithName_c085::to_Zone_ptr(&raw mut temp_zone),
        );
        Self::PrintGraph(this, SpecialRPOSchedulingPhase::phase_name());
        !OptimizedCompilationInfo::was_cancelled(PipelineData::info((*this).data_))
    }

    #[inline]
    pub unsafe fn Run_f532(this: *mut Self, args: *mut *mut Graph) -> optional_BailoutReason {
        // Setup run scope.
        let _phase_scope = rt::scoped(PhaseScope::new(
            PipelineData::pipeline_statistics((*this).data_),
            TurbolevGraphBuildingPhase::phase_name(),
        ));
        let mut temp_zone = ZoneWithName_9e7f::new(
            PipelineData::zone_stats((*this).data_),
            TurbolevGraphBuildingPhase::phase_name(),
            false,
        );
        let _temp_zone = rt::guard(&raw mut temp_zone);
        let mut origin_scope = rt::room!(NodeOriginTable_PhaseScope);
        NodeOriginTable_PhaseScope::ctor(
            &raw mut origin_scope,
            PipelineData::node_origins((*this).data_),
            TurbolevGraphBuildingPhase::phase_name(),
        );
        let _origin_scope = rt::guard(&raw mut origin_scope);
        let mut phase = rt::room!(TurbolevGraphBuildingPhase);
        SynchronizationPointSupport::BlockIfRequested(
            SynchronizationPointSupport::Get(),
            TurbolevGraphBuildingPhase::synchronization_point_name(),
        );
        let result = TurbolevGraphBuildingPhase::Run(
            &raw mut phase,
            (*this).data_,
            ZoneWithName_9e7f::to_Zone_ptr(&raw mut temp_zone),
            *args,
        );
        Self::PrintGraph(this, TurbolevGraphBuildingPhase::phase_name());
        if OptimizedCompilationInfo::was_cancelled(PipelineData::info((*this).data_)) {
            optional_BailoutReason::new_BailoutReason_0(bailout_reason::kCancelled)
        } else {
            result
        }
    }

    #[inline]
    pub unsafe fn Run_TypeAssertionsPhase(this: *mut Self) -> bool {
        // Setup run scope.
        let _phase_scope = rt::scoped(PhaseScope::new(
            PipelineData::pipeline_statistics((*this).data_),
            TypeAssertionsPhase::phase_name(),
        ));
        let mut temp_zone = ZoneWithName_V8_TFTurboshaftTypeAssertions::new(
            PipelineData::zone_stats((*this).data_),
            TypeAssertionsPhase::phase_name(),
            false,
        );
        let _temp_zone = rt::guard(&raw mut temp_zone);
        let mut origin_scope = rt::room!(NodeOriginTable_PhaseScope);
        NodeOriginTable_PhaseScope::ctor(
            &raw mut origin_scope,
            PipelineData::node_origins((*this).data_),
            TypeAssertionsPhase::phase_name(),
        );
        let _origin_scope = rt::guard(&raw mut origin_scope);
        let mut phase = rt::room!(TypeAssertionsPhase);
        SynchronizationPointSupport::BlockIfRequested(
            SynchronizationPointSupport::Get(),
            TypeAssertionsPhase::synchronization_point_name(),
        );
        TypeAssertionsPhase::Run(
            &raw mut phase,
            (*this).data_,
            ZoneWithName_V8_TFTurboshaftTypeAssertions::to_Zone_ptr(&raw mut temp_zone),
        );
        Self::PrintGraph(this, TypeAssertionsPhase::phase_name());
        !OptimizedCompilationInfo::was_cancelled(PipelineData::info((*this).data_))
    }

    #[inline]
    pub unsafe fn Run_TypedOptimizationsPhase(this: *mut Self) -> bool {
        // Setup run scope.
        let _phase_scope = rt::scoped(PhaseScope::new(
            PipelineData::pipeline_statistics((*this).data_),
            TypedOptimizationsPhase::phase_name(),
        ));
        let mut temp_zone = ZoneWithName_3cea::new(
            PipelineData::zone_stats((*this).data_),
            TypedOptimizationsPhase::phase_name(),
            false,
        );
        let _temp_zone = rt::guard(&raw mut temp_zone);
        let mut origin_scope = rt::room!(NodeOriginTable_PhaseScope);
        NodeOriginTable_PhaseScope::ctor(
            &raw mut origin_scope,
            PipelineData::node_origins((*this).data_),
            TypedOptimizationsPhase::phase_name(),
        );
        let _origin_scope = rt::guard(&raw mut origin_scope);
        let mut phase = rt::room!(TypedOptimizationsPhase);
        SynchronizationPointSupport::BlockIfRequested(
            SynchronizationPointSupport::Get(),
            TypedOptimizationsPhase::synchronization_point_name(),
        );
        TypedOptimizationsPhase::Run(&raw mut phase, (*this).data_, ZoneWithName_3cea::to_Zone_ptr(&raw mut temp_zone));
        Self::PrintGraph(this, TypedOptimizationsPhase::phase_name());
        !OptimizedCompilationInfo::was_cancelled(PipelineData::info((*this).data_))
    }

    #[inline]
    pub unsafe fn Run_WasmDeadCodeEliminationPhase(this: *mut Self) -> bool {
        // Setup run scope.
        let _phase_scope = rt::scoped(PhaseScope::new(
            PipelineData::pipeline_statistics((*this).data_),
            WasmDeadCodeEliminationPhase::phase_name(),
        ));
        let mut temp_zone = ZoneWithName_9258::new(
            PipelineData::zone_stats((*this).data_),
            WasmDeadCodeEliminationPhase::phase_name(),
            false,
        );
        let _temp_zone = rt::guard(&raw mut temp_zone);
        let mut origin_scope = rt::room!(NodeOriginTable_PhaseScope);
        NodeOriginTable_PhaseScope::ctor(
            &raw mut origin_scope,
            PipelineData::node_origins((*this).data_),
            WasmDeadCodeEliminationPhase::phase_name(),
        );
        let _origin_scope = rt::guard(&raw mut origin_scope);
        let mut phase = rt::room!(WasmDeadCodeEliminationPhase);
        SynchronizationPointSupport::BlockIfRequested(
            SynchronizationPointSupport::Get(),
            WasmDeadCodeEliminationPhase::synchronization_point_name(),
        );
        WasmDeadCodeEliminationPhase::Run(
            &raw mut phase,
            (*this).data_,
            ZoneWithName_9258::to_Zone_ptr(&raw mut temp_zone),
        );
        Self::PrintGraph(this, WasmDeadCodeEliminationPhase::phase_name());
        !OptimizedCompilationInfo::was_cancelled(PipelineData::info((*this).data_))
    }

    #[inline]
    pub unsafe fn Run_WasmGCOptimizePhase(this: *mut Self) -> bool {
        // Setup run scope.
        let _phase_scope = rt::scoped(PhaseScope::new(
            PipelineData::pipeline_statistics((*this).data_),
            WasmGCOptimizePhase::phase_name(),
        ));
        let mut temp_zone = ZoneWithName_V8_TFTurboshaftWasmGCOptimize::new(
            PipelineData::zone_stats((*this).data_),
            WasmGCOptimizePhase::phase_name(),
            false,
        );
        let _temp_zone = rt::guard(&raw mut temp_zone);
        let mut origin_scope = rt::room!(NodeOriginTable_PhaseScope);
        NodeOriginTable_PhaseScope::ctor(
            &raw mut origin_scope,
            PipelineData::node_origins((*this).data_),
            WasmGCOptimizePhase::phase_name(),
        );
        let _origin_scope = rt::guard(&raw mut origin_scope);
        let mut phase = rt::room!(WasmGCOptimizePhase);
        SynchronizationPointSupport::BlockIfRequested(
            SynchronizationPointSupport::Get(),
            WasmGCOptimizePhase::synchronization_point_name(),
        );
        WasmGCOptimizePhase::Run(
            &raw mut phase,
            (*this).data_,
            ZoneWithName_V8_TFTurboshaftWasmGCOptimize::to_Zone_ptr(&raw mut temp_zone),
        );
        Self::PrintGraph(this, WasmGCOptimizePhase::phase_name());
        !OptimizedCompilationInfo::was_cancelled(PipelineData::info((*this).data_))
    }

    #[inline]
    pub unsafe fn Run_WasmInJSInliningPhase(this: *mut Self) -> bool {
        // Setup run scope.
        let _phase_scope = rt::scoped(PhaseScope::new(
            PipelineData::pipeline_statistics((*this).data_),
            WasmInJSInliningPhase::phase_name(),
        ));
        let mut temp_zone = ZoneWithName_V8_TFTurboshaftWasmInJSInlining::new(
            PipelineData::zone_stats((*this).data_),
            WasmInJSInliningPhase::phase_name(),
            false,
        );
        let _temp_zone = rt::guard(&raw mut temp_zone);
        let mut origin_scope = rt::room!(NodeOriginTable_PhaseScope);
        NodeOriginTable_PhaseScope::ctor(
            &raw mut origin_scope,
            PipelineData::node_origins((*this).data_),
            WasmInJSInliningPhase::phase_name(),
        );
        let _origin_scope = rt::guard(&raw mut origin_scope);
        let mut phase = rt::room!(WasmInJSInliningPhase);
        SynchronizationPointSupport::BlockIfRequested(
            SynchronizationPointSupport::Get(),
            WasmInJSInliningPhase::synchronization_point_name(),
        );
        WasmInJSInliningPhase::Run(
            &raw mut phase,
            (*this).data_,
            ZoneWithName_V8_TFTurboshaftWasmInJSInlining::to_Zone_ptr(&raw mut temp_zone),
        );
        Self::PrintGraph(this, WasmInJSInliningPhase::phase_name());
        !OptimizedCompilationInfo::was_cancelled(PipelineData::info((*this).data_))
    }

    #[inline]
    pub unsafe fn Run_WasmLoweringPhase(this: *mut Self) -> bool {
        // Setup run scope.
        let _phase_scope = rt::scoped(PhaseScope::new(
            PipelineData::pipeline_statistics((*this).data_),
            WasmLoweringPhase::phase_name(),
        ));
        let mut temp_zone = ZoneWithName_V8_TFTurboshaftWasmLowering::new(
            PipelineData::zone_stats((*this).data_),
            WasmLoweringPhase::phase_name(),
            false,
        );
        let _temp_zone = rt::guard(&raw mut temp_zone);
        let mut origin_scope = rt::room!(NodeOriginTable_PhaseScope);
        NodeOriginTable_PhaseScope::ctor(
            &raw mut origin_scope,
            PipelineData::node_origins((*this).data_),
            WasmLoweringPhase::phase_name(),
        );
        let _origin_scope = rt::guard(&raw mut origin_scope);
        let mut phase = rt::room!(WasmLoweringPhase);
        SynchronizationPointSupport::BlockIfRequested(
            SynchronizationPointSupport::Get(),
            WasmLoweringPhase::synchronization_point_name(),
        );
        WasmLoweringPhase::Run(
            &raw mut phase,
            (*this).data_,
            ZoneWithName_V8_TFTurboshaftWasmLowering::to_Zone_ptr(&raw mut temp_zone),
        );
        Self::PrintGraph(this, WasmLoweringPhase::phase_name());
        !OptimizedCompilationInfo::was_cancelled(PipelineData::info((*this).data_))
    }

    #[inline]
    pub unsafe fn Run_WasmOptimizePhase(this: *mut Self) -> bool {
        // Setup run scope.
        let _phase_scope = rt::scoped(PhaseScope::new(
            PipelineData::pipeline_statistics((*this).data_),
            WasmOptimizePhase::phase_name(),
        ));
        let mut temp_zone = ZoneWithName_V8_TFTurboshaftWasmOptimize::new(
            PipelineData::zone_stats((*this).data_),
            WasmOptimizePhase::phase_name(),
            false,
        );
        let _temp_zone = rt::guard(&raw mut temp_zone);
        let mut origin_scope = rt::room!(NodeOriginTable_PhaseScope);
        NodeOriginTable_PhaseScope::ctor(
            &raw mut origin_scope,
            PipelineData::node_origins((*this).data_),
            WasmOptimizePhase::phase_name(),
        );
        let _origin_scope = rt::guard(&raw mut origin_scope);
        let mut phase = rt::room!(WasmOptimizePhase);
        SynchronizationPointSupport::BlockIfRequested(
            SynchronizationPointSupport::Get(),
            WasmOptimizePhase::synchronization_point_name(),
        );
        WasmOptimizePhase::Run(
            &raw mut phase,
            (*this).data_,
            ZoneWithName_V8_TFTurboshaftWasmOptimize::to_Zone_ptr(&raw mut temp_zone),
        );
        Self::PrintGraph(this, WasmOptimizePhase::phase_name());
        !OptimizedCompilationInfo::was_cancelled(PipelineData::info((*this).data_))
    }

    #[inline]
    pub unsafe fn Run_WasmRevecPhase(this: *mut Self) -> bool {
        // Setup run scope.
        let _phase_scope =
            rt::scoped(PhaseScope::new(PipelineData::pipeline_statistics((*this).data_), WasmRevecPhase::phase_name()));
        let mut temp_zone = ZoneWithName_V8_TFTurboshaftWasmRevec::new(
            PipelineData::zone_stats((*this).data_),
            WasmRevecPhase::phase_name(),
            false,
        );
        let _temp_zone = rt::guard(&raw mut temp_zone);
        let mut origin_scope = rt::room!(NodeOriginTable_PhaseScope);
        NodeOriginTable_PhaseScope::ctor(
            &raw mut origin_scope,
            PipelineData::node_origins((*this).data_),
            WasmRevecPhase::phase_name(),
        );
        let _origin_scope = rt::guard(&raw mut origin_scope);
        let mut phase = rt::room!(WasmRevecPhase);
        SynchronizationPointSupport::BlockIfRequested(
            SynchronizationPointSupport::Get(),
            WasmRevecPhase::synchronization_point_name(),
        );
        WasmRevecPhase::Run(
            &raw mut phase,
            (*this).data_,
            ZoneWithName_V8_TFTurboshaftWasmRevec::to_Zone_ptr(&raw mut temp_zone),
        );
        Self::PrintGraph(this, WasmRevecPhase::phase_name());
        !OptimizedCompilationInfo::was_cancelled(PipelineData::info((*this).data_))
    }

    #[inline]
    pub unsafe fn PrintGraph(this: *mut Self, phase_name: *const i8) {
        let mut code_tracer: *mut CodeTracer = std::ptr::null_mut::<CodeTracer>();
        if OptimizedCompilationInfo::trace_turbo_graph(PipelineData::info((*this).data_)) {
            // NOTE: We must not call `GetCodeTracer` if tracing is not enabled,
            // because it may not yet be initialized then and doing so from the
            // background thread is not threadsafe.
            code_tracer = PipelineData::GetCodeTracer((*this).data_);
        }
        PrintTurboshaftGraph((*this).data_, code_tracer, phase_name);
    }

    #[inline]
    pub unsafe fn TraceSequence(this: *mut Self, phase_name: *const i8) {
        if OptimizedCompilationInfo::trace_turbo_json(Self::info(this)) {
            let mut scope = rt::room!(UnparkedScopeIfNeeded);
            UnparkedScopeIfNeeded::ctor(&raw mut scope, PipelineData::broker(Self::data(this)), true);
            let _scope = rt::guard(&raw mut scope);
            rt::large!(json_of, TurboJsonFile);
            TurboJsonFile::ctor(json_of, Self::info(this), ios_base::app);
            let _json_of = rt::guard(json_of);
            op_shl_char_traits_i8_i8_ptr(
                op_shl_RegisterAllocationDataAsJSON_ref(
                    op_shl_char_traits_i8_i8_ptr(
                        op_shl_InstructionSequenceAsJSON_ref(
                            op_shl_char_traits_i8_i8_ptr(
                                op_shl_char_traits_i8_i8_ptr(
                                    op_shl_char_traits_i8_i8_ptr(
                                        op_shl_char_traits_i8_i8_ptr(json_of as *mut ostream, c"{\"name\":\"".as_ptr()),
                                        phase_name,
                                    ),
                                    c"\",\"type\":\"sequence\"".as_ptr(),
                                ),
                                c",\"blocks\":".as_ptr(),
                            ),
                            &InstructionSequenceAsJSON { sequence_: PipelineData::sequence(Self::data(this)) },
                        ),
                        c",\"register_allocation\":{".as_ptr(),
                    ),
                    &RegisterAllocationDataAsJSON {
                        data_: PipelineData::register_allocation_data(Self::data(this)),
                        code_: PipelineData::sequence(Self::data(this)),
                    },
                ),
                c"}},\n".as_ptr(),
            );
        }
        if OptimizedCompilationInfo::trace_turbo_graph(Self::info(this)) {
            let mut scope = rt::room!(UnparkedScopeIfNeeded);
            UnparkedScopeIfNeeded::ctor(&raw mut scope, PipelineData::broker(Self::data(this)), true);
            let _scope_2 = rt::guard(&raw mut scope);
            rt::large!(tracing_scope, CodeTracer_StreamScope);
            CodeTracer_StreamScope::ctor(tracing_scope, PipelineData::GetCodeTracer(Self::data(this)));
            let _tracing_scope = rt::guard(tracing_scope);
            op_shl_InstructionSequence_ref(
                op_shl_char_traits_i8_i8_ptr(
                    op_shl_char_traits_i8_i8_ptr(
                        op_shl_char_traits_i8_i8_ptr(
                            CodeTracer_StreamScope::stream(tracing_scope),
                            c"----- Instruction sequence ".as_ptr(),
                        ),
                        phase_name,
                    ),
                    c" -----\n".as_ptr(),
                ),
                PipelineData::sequence(Self::data(this)),
            );
        }
    }

    #[inline]
    pub unsafe fn CreateGraphWithMaglev(this: *mut Self, linkage: *mut Linkage) -> bool {
        let mut unparked_scope = rt::room!(UnparkedScopeIfNeeded);
        UnparkedScopeIfNeeded::ctor(&raw mut unparked_scope, PipelineData::broker((*this).data_), true);
        let _unparked_scope = rt::guard(&raw mut unparked_scope);
        // TODO(victorgomes): Should we rename this to V8.TurbolevFrontend instead?
        let _scope_kind = rt::scoped(PhaseScopeKind::new(
            PipelineData::pipeline_statistics((*this).data_),
            c"V8.TFGraphCreation".as_ptr(),
        ));
        let mut tracing_scope = rt::room!(ContextualVariable_Tracing_Tracing_Scope);
        ContextualVariable_Tracing_Tracing_Scope::ctor_OptimizedCompilationInfo_ptr(
            &raw mut tracing_scope,
            PipelineData::info((*this).data_),
        );
        let _tracing_scope = rt::guard(&raw mut tracing_scope);
        PipelineData::InitializeGraphComponent(
            (*this).data_,
            std::ptr::null_mut::<SourcePositionTable>(),
            graph_origin::kCreatedFromMaglev,
        );
        let mut frontend = rt::room!(TurbolevFrontendPipeline);
        TurbolevFrontendPipeline::ctor(&raw mut frontend, (*this).data_, linkage);
        let _frontend = rt::guard(&raw mut frontend);
        let mut current_thread_graph_labeller = rt::room!(MaglevGraphLabellerScope);
        MaglevGraphLabellerScope::ctor(
            &raw mut current_thread_graph_labeller,
            TurbolevFrontendPipeline::graph_labeller(&raw const frontend),
        );
        let _current_thread_graph_labeller = rt::guard(&raw mut current_thread_graph_labeller);
        let mut maglev_graph = TurbolevFrontendPipeline::Run(&raw mut frontend);
        if !maglev_graph.base.base.base.base.base.has_value() {
            OptimizedCompilationInfo::AbortOptimization(
                PipelineData::info((*this).data_),
                bailout_reason::kMaglevGraphBuildingFailed,
            );
            return false;
        }
        OptimizedCompilationInfo::set_inlined_bytecode_size(
            PipelineData::info((*this).data_),
            Graph::total_inlined_bytecode_size(*optional_Graph_ptr::op_deref(&raw mut maglev_graph)).wrapping_add(
                Graph::total_inlined_bytecode_size_small(*optional_Graph_ptr::op_deref(&raw mut maglev_graph)),
            ) as u32,
        );
        let mut bailout = Self::Run_f532(this, optional_Graph_ptr::op_deref(&raw mut maglev_graph));
        if bailout.base.base.base.base.base.has_value() {
            OptimizedCompilationInfo::AbortOptimization(
                PipelineData::info((*this).data_),
                *optional_BailoutReason::value(&raw mut bailout),
            );
            return false;
        }
        true
    }

    #[inline]
    pub unsafe fn OptimizeTurboshaftGraph(this: *mut Self, linkage: *mut Linkage) -> bool {
        let mut scope = rt::room!(UnparkedScopeIfNeeded);
        UnparkedScopeIfNeeded::ctor(
            &raw mut scope,
            PipelineData::broker((*this).data_),
            FlagValues::turboshaft_trace_reduction.to_bool() || FlagValues::turboshaft_trace_emitted.to_bool(),
        );
        let _scope = rt::guard(&raw mut scope);
        let mut tracing_scope = rt::room!(ContextualVariable_Tracing_Tracing_Scope);
        ContextualVariable_Tracing_Tracing_Scope::ctor_OptimizedCompilationInfo_ptr(
            &raw mut tracing_scope,
            PipelineData::info((*this).data_),
        );
        let _tracing_scope = rt::guard(&raw mut tracing_scope);
        Self::BeginPhaseKind(this, c"V8.TurboshaftOptimize".as_ptr());
        if ((*v8_flags.p()).wasm_in_js_inlining_body.to_bool() || (*v8_flags.p()).wasm_in_js_inlining_wrapper.to_bool())
            && PipelineData::turbolev_graph_has_inlineable_wasm_calls((*this).data_)
        {
            if !Self::Run_WasmInJSInliningPhase(this) {
                return false;
            }
            // These optimizations need a separate phase due to the analysis of the
            // input graph.
            if (*v8_flags.p()).wasm_in_js_inlining_opt.to_bool()
                && PipelineData::wasm_in_js_inlined_any_body((*this).data_)
            {
                if !Self::Run_WasmGCOptimizePhase(this) {
                    return false;
                }
            }
        }
        if (*v8_flags.p()).turboshaft_loop_optimization.to_bool() {
            if !Self::Run_LoopOptimizationPhase(this) {
                return false;
            }
        }
        if !Self::Run_MachineLoweringPhase(this) {
            return false;
        }
        if (*v8_flags.p()).turboshaft_loop_unrolling.to_bool() {
            if !Self::Run_LoopUnrollingPhase(this) {
                return false;
            }
        }
        if !Self::Run_LoadEliminationPhase(this) {
            return false;
        }
        if !Self::Run_MemoryOptimizationPhase(this) {
            return false;
        }
        if (*v8_flags.p()).turboshaft_random_rescheduling.to_bool() {
            if !Self::Run_RandomReschedulingPhase(this) {
                return false;
            }
        }
        if (*v8_flags.p()).turboshaft_typed_optimizations.to_bool() {
            if !Self::Run_TypedOptimizationsPhase(this) {
                return false;
            }
        }
        if (*v8_flags.p()).turboshaft_assert_types.to_bool() {
            if !Self::Run_TypeAssertionsPhase(this) {
                return false;
            }
        }
        if !Self::Run_e7d7(this) {
            return false;
        }
        true
    }

    #[inline]
    pub unsafe fn RunSimplificationAndNormalizationPhase(this: *mut Self) -> bool {
        if !Self::Run_7b62(this) {
            return false;
        }
        true
    }

    #[inline]
    pub unsafe fn PrepareForInstructionSelection(this: *mut Self, mut profile: *const ProfileDataFromFile) -> bool {
        if PipelineData::pipeline_kind(Self::data(this)) == turboshaft_pipeline_kind::kCSA
            || PipelineData::pipeline_kind(Self::data(this)) == turboshaft_pipeline_kind::kTSABuiltin
        {
            if (*v8_flags.p()).reorder_builtins.to_bool()
                && Builtins::IsBuiltinId_Builtin(OptimizedCompilationInfo::builtin(Self::info(this)))
            {
                let mut unparked_scope = rt::room!(UnparkedScopeIfNeeded);
                UnparkedScopeIfNeeded::ctor(&raw mut unparked_scope, PipelineData::broker(Self::data(this)), true);
                let _unparked_scope = rt::guard(&raw mut unparked_scope);
                BasicBlockCallGraphProfiler::StoreCallGraph(Self::info(this), PipelineData::graph(Self::data(this)));
            }
            if (*v8_flags.p()).turbo_profiling.to_bool() {
                let mut unparked_scope = rt::room!(UnparkedScopeIfNeeded);
                UnparkedScopeIfNeeded::ctor(&raw mut unparked_scope, PipelineData::broker(Self::data(this)), true);
                let _unparked_scope_2 = rt::guard(&raw mut unparked_scope);
                // Basic block profiling disables concurrent compilation, so handle
                // deref is fine.
                let block_count =
                    crate::src::compiler::turboshaft::graph::Graph::block_count(PipelineData::graph(Self::data(this)))
                        as usize;
                let profiler_data = BasicBlockProfiler::NewData(BasicBlockProfiler::Get(), block_count);
                // Set the function name.
                BasicBlockProfilerData::SetFunctionName(
                    profiler_data,
                    OptimizedCompilationInfo::GetDebugName(Self::info(this)),
                );
                // Capture the schedule string before instrumentation.
                if (*v8_flags.p()).turbo_profiling_verbose.to_bool() {
                    rt::large!(os, ostringstream);
                    ostringstream::ctor(os);
                    let _os = rt::guard(os);
                    op_shl_Graph_ref(os as *mut ostream, PipelineData::graph(Self::data(this)));
                    BasicBlockProfilerData::SetSchedule(profiler_data, os);
                }
                OptimizedCompilationInfo::set_profiler_data(Self::info(this), profiler_data);
                if !Self::Run_BlockInstrumentationPhase(this) {
                    return false;
                }
            } else {
                // We run an empty copying phase to make sure that we have the same
                // control flow as when taking the profile.
                let mut temp_zone = ZoneWithName_temp_zone::new(
                    PipelineData::zone_stats(Self::data(this)),
                    kTempZoneName.p() as *const i8,
                    false,
                );
                let _temp_zone = rt::guard(&raw mut temp_zone);
                CopyingPhase::Run(Self::data(this), ZoneWithName_temp_zone::to_Zone_ptr(&raw mut temp_zone));
                if !profile.is_null() {
                    if !Self::Run_530b(this, &raw mut profile) {
                        return false;
                    }
                }
            }
        }
        if !Self::Run_DecompressionOptimizationPhase(this) {
            return false;
        }
        Self::Run_SpecialRPOSchedulingPhase(this)
    }

    #[inline]
    pub unsafe fn SelectInstructions(this: *mut Self, mut linkage: *mut Linkage) -> bool {
        let mut call_descriptor = Linkage::GetIncomingDescriptor(linkage);
        // Depending on which code path led us to this function, the frame may or
        // may not have been initialized. If it hasn't yet, initialize it now.
        if PipelineData::frame((*this).data_).is_null() {
            PipelineData::InitializeFrameData((*this).data_, call_descriptor);
        }
        // Select and schedule instructions covering the scheduled graph.
        let mut code_tracer: *mut CodeTracer = std::ptr::null_mut::<CodeTracer>();
        if OptimizedCompilationInfo::trace_turbo_graph(Self::info(this)) {
            // NOTE: We must not call `GetCodeTracer` if tracing is not enabled,
            // because it may not yet be initialized then and doing so from the
            // background thread is not threadsafe.
            code_tracer = PipelineData::GetCodeTracer((*this).data_);
        }
        let mut bailout = Self::Run_4c55(this, &raw mut call_descriptor, &raw mut linkage, &raw mut code_tracer);
        if bailout.to_bool() {
            OptimizedCompilationInfo::AbortOptimization(
                PipelineData::info((*this).data_),
                *optional_BailoutReason::op_deref(&raw mut bailout),
            );
            PipelineData::ClearInstructionComponent((*this).data_);
            Self::EndPhaseKind(this);
            return false;
        }
        true
    }

    #[inline]
    pub unsafe fn AllocateRegisters(this: *mut Self, call_descriptor: *mut CallDescriptor) -> bool {
        let _scope_kind = rt::scoped(PhaseScopeKind::new(
            PipelineData::pipeline_statistics((*this).data_),
            c"V8.TFRegisterAllocation".as_ptr(),
        ));
        let run_verifier: bool = (*v8_flags.p()).turbo_verify_allocation.to_bool();
        // Allocate registers.
        let mut config = RegisterConfiguration::Default_();
        let mut restricted_config = unique_ptr_const_RegisterConfiguration::new_a00f();
        let _restricted_config = rt::guard(&raw mut restricted_config);
        if CallDescriptor::HasRestrictedAllocatableRegisters(call_descriptor) {
            let registers = CallDescriptor::AllocatableRegisters(call_descriptor);
            unique_ptr_const_RegisterConfiguration::reset(
                &raw mut restricted_config,
                RegisterConfiguration::RestrictGeneralRegisters(registers),
            );
            config = restricted_config.get();
        }
        if !Self::AllocateRegisters_RegisterConfiguration_ptr(this, config, run_verifier) {
            return false;
        }
        // Verify the instruction sequence has the same hash in two stages.
        Self::VerifyGeneratedCodeIsIdempotent(this);
        if PipelineData::pipeline_kind((*this).data_) == turboshaft_pipeline_kind::kCSA
            || PipelineData::pipeline_kind((*this).data_) == turboshaft_pipeline_kind::kTSABuiltin
        {
            if PipelineData::has_graph((*this).data_)
                && crate::src::compiler::turboshaft::graph::Graph::has_profile(PipelineData::graph((*this).data_))
            {
                if !Self::Run_BlockPositioningPhase(this) {
                    return false;
                }
                Self::TraceSequence(this, c"after block positioning".as_ptr());
            }
        }
        if !Self::Run_FrameElisionPhase(this) {
            return false;
        }
        // Optimimize jumps.
        if (*v8_flags.p()).turbo_jt.to_bool() {
            if !Self::Run_JumpThreadingPhase(this) {
                return false;
            }
        }
        !OptimizedCompilationInfo::was_cancelled(Self::info(this))
    }

    #[inline]
    pub unsafe fn MayHaveUnverifiableGraph(this: *const Self) -> bool {
        // TODO(nicohartmann): Are there any graph which are still verifiable?
        true
    }

    #[inline]
    pub unsafe fn VerifyGeneratedCodeIsIdempotent(this: *mut Self) {
        let jump_opt = PipelineData::jump_optimization_info(Self::data(this));
        if jump_opt.is_null() {
            return;
        }
        let code = PipelineData::sequence(Self::data(this));
        let instruction_blocks = InstructionSequence::InstructionBlockCount(code);
        let virtual_registers = InstructionSequence::VirtualRegisterCount(code);
        let mut hash_code = hash_combine_i32_i32(instruction_blocks, &raw const virtual_registers);
        let range_1: *mut InstructionSequence = code;
        for instr in rt::values(InstructionSequence::begin(range_1), InstructionSequence::end(range_1)) {
            hash_code = hash_combine_usize_u32_usize_usize(
                hash_code,
                &Instruction::opcode(instr),
                &Instruction::InputCount(instr),
                &Instruction::OutputCount(instr),
            );
        }
        for i in 0..virtual_registers {
            hash_code =
                hash_combine_usize_MachineRepresentation(hash_code, &InstructionSequence::GetRepresentation(code, i));
        }
        if JumpOptimizationInfo::is_collecting(jump_opt) {
            (*jump_opt).hash_code = hash_code;
        } else {
            let _cmp = CmpEQImpl_usize_usize(hash_code, (*jump_opt).hash_code);
            rt::check!(_cmp, V8_Fatal, c"hash_code == jump_opt->hash_code");
        }
    }

    #[inline]
    pub unsafe fn AssembleCode(this: *mut Self, linkage: *mut Linkage) -> bool {
        let mut unparked_scope = rt::room!(UnparkedScopeIfNeeded);
        UnparkedScopeIfNeeded::ctor(&raw mut unparked_scope, PipelineData::broker(Self::data(this)), true);
        let _unparked_scope = rt::guard(&raw mut unparked_scope);
        let mut success = false;
        {
            let _scope_kind = rt::scoped(PhaseScopeKind::new(
                PipelineData::pipeline_statistics((*this).data_),
                c"V8.TFCodeGeneration".as_ptr(),
            ));
            PipelineData::InitializeCodeGenerator(Self::data(this), linkage);
            success = Self::Run_AssembleCodePhase(this);
            if success && OptimizedCompilationInfo::trace_turbo_json(Self::info(this)) {
                rt::large!(json_of, TurboJsonFile);
                TurboJsonFile::ctor(json_of, Self::info(this), ios_base::app);
                let _json_of = rt::guard(json_of);
                op_shl_TurbolizerCodeOffsetsInfoAsJSON(
                    op_shl_InstructionStartsAsJSON(
                        op_shl_char_traits_i8_i8_ptr(
                            op_shl_char_traits_i8_i8_ptr(
                                json_of as *mut ostream,
                                c"{\"name\":\"code generation\"".as_ptr(),
                            ),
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
                op_shl_char_traits_i8_i8_ptr(json_of as *mut ostream, c"},\n".as_ptr());
            }
            PipelineData::ClearInstructionComponent(Self::data(this));
        }
        if !PipelineData::broker(Self::data(this)).is_null() {
            JSHeapBroker::DetachCanonicalHandles_OptimizedCompilationInfo(
                PipelineData::broker(Self::data(this)),
                Self::info(this),
            );
            if success && !CodeGenerator::has_background_code(PipelineData::code_generator(Self::data(this))) {
                if OptimizedCompilationInfo::bailout_reason(Self::info(this)) == bailout_reason::kNoReason {
                    OptimizedCompilationInfo::AbortOptimization(
                        Self::info(this),
                        bailout_reason::kTurbofanCodeGenerationFailed,
                    );
                }
                return false;
            }
        }
        success && !OptimizedCompilationInfo::was_cancelled(Self::info(this))
    }

    #[inline]
    pub unsafe fn GenerateCode(this: *mut Self, call_descriptor: *mut CallDescriptor) -> MaybeHandle_Code {
        let mut linkage = Linkage::new(call_descriptor);
        {
            let mut clear_on_failure = Pipeline_ClearComponentsOnFailureScope::new(Self::data(this));
            let _clear_on_failure = rt::guard(&raw mut clear_on_failure);
            if !Self::PrepareForInstructionSelection(this, std::ptr::null::<ProfileDataFromFile>()) {
                return MaybeHandle_Code::new();
            }
            if !Self::SelectInstructions(this, &raw mut linkage) {
                return MaybeHandle_Code::new();
            }
            if !Self::AllocateRegisters(this, Linkage::GetIncomingDescriptor(&raw const linkage)) {
                return MaybeHandle_Code::new();
            }
            if !Self::AssembleCode(this, &raw mut linkage) {
                return MaybeHandle_Code::new();
            }
            Pipeline_ClearComponentsOnFailureScope::MarkSucceeded(&raw mut clear_on_failure);
        }
        Self::FinalizeCode(this, true)
    }

    #[inline]
    pub unsafe fn info(this: *mut Self) -> *mut OptimizedCompilationInfo { PipelineData::info((*this).data_) }

    #[inline]
    pub unsafe fn FinalizeCode(this: *mut Self, retire_broker: bool) -> MaybeHandle_Code {
        Self::BeginPhaseKind(this, c"V8.TFFinalizeCode".as_ptr());
        if !PipelineData::broker((*this).data_).is_null() && retire_broker {
            JSHeapBroker::Retire(PipelineData::broker((*this).data_));
        }
        if !Self::Run_FinalizeCodePhase(this) {
            return MaybeHandle_Code::new();
        }
        let maybe_code = PipelineData::code((*this).data_);
        let mut code = Handle_Code::new();
        if !maybe_code.ToHandle_Code(&raw mut code) {
            return maybe_code;
        }
        OptimizedCompilationInfo::SetCode(PipelineData::info((*this).data_), code);
        PrintCode(
            PipelineData::isolate((*this).data_),
            DirectHandle_Code::new_Code(code),
            PipelineData::info((*this).data_),
        );
        // Functions with many inline candidates are sensitive to correct call
        // frequency feedback and should therefore not be tiered up early.
        if (*v8_flags.p()).profile_guided_optimization.to_bool()
            && OptimizedCompilationInfo::could_not_inline_all_candidates(Self::info(this))
            && SharedFunctionInfo::cached_tiering_decision(
                OptimizedCompilationInfo::shared_info(Self::info(this)).op_arrow().op_arrow(),
            ) != cached_tiering_decision::kDelayMaglev
        {
            SharedFunctionInfo::set_cached_tiering_decision(
                OptimizedCompilationInfo::shared_info(Self::info(this)).op_arrow().op_arrow(),
                cached_tiering_decision::kNormal,
            );
        }
        if OptimizedCompilationInfo::trace_turbo_json(Self::info(this)) {
            rt::large!(json_of, TurboJsonFile);
            TurboJsonFile::ctor(json_of, Self::info(this), ios_base::app);
            let _json_of = rt::guard(json_of);
            op_shl_char_traits_i8_i8_ptr(
                op_shl(
                    op_shl_char_traits_i8_i8_ptr(
                        json_of as *mut ostream,
                        c"{\"name\":\"disassembly\",\"type\":\"disassembly\"".as_ptr(),
                    ),
                    BlockStartsAsJSON {
                        block_starts: CodeGenerator::block_starts(PipelineData::code_generator((*this).data_)),
                    },
                ),
                c"\"data\":\"".as_ptr(),
            );
            op_shl_char_traits_i8_i8_ptr(json_of as *mut ostream, c"\"}\n],\n".as_ptr());
            op_shl_char_traits_i8_i8_ptr(json_of as *mut ostream, c"\"nodePositions\":".as_ptr());
            // TODO(nicohartmann): We should try to always provide source positions.
            {
                rt::temp!(t_2, string);
                rt::temp!(t_1, string);
                PipelineData::source_position_output(t_2.p(), (*this).data_);
                if string::empty(t_2.live()) {
                    string::ctor_0(t_1.p(), c"{}".as_ptr(), rt::zeroed!(allocator_i8));
                } else {
                    PipelineData::source_position_output(t_1.p(), (*this).data_);
                }
                op_shl_char_traits_i8_i8_ptr(
                    op_shl_i8_char_traits_i8_allocator_i8(json_of as *mut ostream, t_1.live()),
                    c",\n".as_ptr(),
                )
            };
            JsonPrintAllSourceWithPositions(
                json_of as *mut ostream,
                PipelineData::info((*this).data_),
                PipelineData::isolate((*this).data_),
            );
            if OptimizedCompilationInfo::has_bytecode_array(Self::info(this)) {
                op_shl_char_traits_i8_i8_ptr(json_of as *mut ostream, c",\n".as_ptr());
                JsonPrintAllBytecodeSources(
                    json_of as *mut ostream,
                    Self::info(this),
                    PipelineData::isolate((*this).data_),
                );
            }
            op_shl_char_traits_i8_i8_ptr(json_of as *mut ostream, c"\n}".as_ptr());
        }
        if OptimizedCompilationInfo::trace_turbo_json(Self::info(this))
            || OptimizedCompilationInfo::trace_turbo_graph(Self::info(this))
        {
            rt::large!(tracing_scope, CodeTracer_StreamScope);
            CodeTracer_StreamScope::ctor(tracing_scope, PipelineData::GetCodeTracer((*this).data_));
            let _tracing_scope = rt::guard(tracing_scope);
            ostream::__Cr_op_shl_fn_54236(
                op_shl_char_traits_i8_i8_ptr(
                    op_shl_char_traits_i8_i8_ptr(
                        op_shl_char_traits_i8_i8_ptr(
                            op_shl_char_traits_i8_i8_ptr(
                                CodeTracer_StreamScope::stream(tracing_scope),
                                c"---------------------------------------------------\n".as_ptr(),
                            ),
                            c"Finished compiling method ".as_ptr(),
                        ),
                        rt::scoped(OptimizedCompilationInfo::GetDebugName(Self::info(this))).0.get(),
                    ),
                    c" using TurboFan".as_ptr(),
                ),
                Some(endl_i8_char_traits_i8),
            );
        }
        Self::EndPhaseKind(this);
        MaybeHandle_Code::new_Code(code)
    }

    #[inline]
    pub unsafe fn CommitDependencies(this: *mut Self, code: Handle_Code) -> bool {
        PipelineData::depedencies((*this).data_).is_null()
            || CompilationDependencies::Commit(PipelineData::depedencies((*this).data_), code)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BuiltinPipeline {
    pub base: Pipeline,
}

impl rt::Destroy for BuiltinPipeline {
    #[inline(always)]
    unsafe fn destroy(this: *mut BuiltinPipeline) { BuiltinPipeline::dtor(this) }
}

impl BuiltinPipeline {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Pipeline::dtor(this as *mut Pipeline); }

    #[inline]
    pub unsafe fn new(data: *mut PipelineData, linkage: *const Linkage) -> Self {
        Self { base: Pipeline::new_Linkage_ptr(data, linkage) }
    }
}
