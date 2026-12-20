// Copyright 2024 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/turboshaft/register-allocation-phase.h

use crate::builtin_definitions::builtin;
use crate::lib::string_view::string_view;
use crate::src::base::synchronization_point_support::synchronization_point_test_only;
use crate::src::base::vector::vector_of;
use crate::src::codegen::optimized_compilation_info::OptimizedCompilationInfo;
use crate::src::compiler::backend::block_position::BlockPositionNumberer;
use crate::src::compiler::backend::code_generator::CodeGenerator;
use crate::src::compiler::backend::frame_elider::FrameElider;
use crate::src::compiler::backend::instruction::{InstructionSequence, RpoNumber};
use crate::src::compiler::backend::jump_threading::JumpThreading;
use crate::src::compiler::backend::move_optimizer::MoveOptimizer;
use crate::src::compiler::backend::register_allocation::RegisterKind;
use crate::src::compiler::backend::register_allocator::{
    BundleBuilder, ConstraintBuilder, LinearScanAllocator, LiveRangeBuilder, LiveRangeConnector, OperandAssigner,
    ReferenceMapPopulator,
};
use crate::src::compiler::js_heap_broker::JSHeapBroker;
use crate::src::compiler::turboshaft::phase::PipelineData;
use crate::src::compiler::turboshaft::pipelines::{PhaseName_2, Run_2, SynchronizationPointName_2};
use crate::src::objects::code_kind::CodeKind;
use crate::src::zone::zone::Zone;
use crate::src::zone::zone_containers::{IntVector, ZoneVector};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MeetRegisterConstraintsPhase {
    pub _empty: u8,
}

impl MeetRegisterConstraintsPhase {
    #[inline]
    pub unsafe fn phase_name() -> *const i8 { c"V8.TFMeetRegisterConstraints".as_ptr() }

    #[inline]
    pub unsafe fn synchronization_point_name() -> string_view { string_view::of(c"TurboshaftMeetRegisterConstraints") }

    #[inline]
    pub unsafe fn run(this: *mut Self, data: *mut PipelineData, temp_zone: *mut Zone) {
        rt::local!(builder = ConstraintBuilder::construct(PipelineData::register_allocation_data(data)));
        ConstraintBuilder::meet_register_constraints(builder);
    }
}

rt::forward!(MeetRegisterConstraintsPhase as PhaseName_2: phase_name() -> *const i8 = Self::phase_name);
rt::forward!(MeetRegisterConstraintsPhase as SynchronizationPointName_2: synchronization_point_name() -> string_view = Self::synchronization_point_name);
rt::forward!(MeetRegisterConstraintsPhase as Run_2: run(this: *mut Self, data: *mut PipelineData, temp_zone: *mut Zone) = Self::run);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ResolvePhisPhase {
    pub _empty: u8,
}

impl ResolvePhisPhase {
    #[inline]
    pub unsafe fn phase_name() -> *const i8 { c"V8.TFResolvePhis".as_ptr() }

    #[inline]
    pub unsafe fn synchronization_point_name() -> string_view { string_view::of(c"TurboshaftResolvePhis") }

    #[inline]
    pub unsafe fn run(this: *mut Self, data: *mut PipelineData, temp_zone: *mut Zone) {
        rt::local!(builder = ConstraintBuilder::construct(PipelineData::register_allocation_data(data)));
        ConstraintBuilder::resolve_phis(builder);
    }
}

rt::forward!(ResolvePhisPhase as PhaseName_2: phase_name() -> *const i8 = Self::phase_name);
rt::forward!(ResolvePhisPhase as SynchronizationPointName_2: synchronization_point_name() -> string_view = Self::synchronization_point_name);
rt::forward!(ResolvePhisPhase as Run_2: run(this: *mut Self, data: *mut PipelineData, temp_zone: *mut Zone) = Self::run);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BuildLiveRangesPhase {
    pub _empty: u8,
}

impl BuildLiveRangesPhase {
    #[inline]
    pub unsafe fn phase_name() -> *const i8 { c"V8.TFBuildLiveRanges".as_ptr() }

    #[inline]
    pub unsafe fn synchronization_point_name() -> string_view { string_view::of(c"TurboshaftBuildLiveRanges") }

    #[inline]
    pub unsafe fn run(this: *mut Self, data: *mut PipelineData, temp_zone: *mut Zone) {
        rt::object!(builder = LiveRangeBuilder::construct(PipelineData::register_allocation_data(data), temp_zone));
        LiveRangeBuilder::build_live_ranges(builder);
    }
}

rt::forward!(BuildLiveRangesPhase as PhaseName_2: phase_name() -> *const i8 = Self::phase_name);
rt::forward!(BuildLiveRangesPhase as SynchronizationPointName_2: synchronization_point_name() -> string_view = Self::synchronization_point_name);
rt::forward!(BuildLiveRangesPhase as Run_2: run(this: *mut Self, data: *mut PipelineData, temp_zone: *mut Zone) = Self::run);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BuildLiveRangeBundlesPhase {
    pub _empty: u8,
}

impl BuildLiveRangeBundlesPhase {
    #[inline]
    pub unsafe fn phase_name() -> *const i8 { c"V8.TFBuildLiveRangeBundles".as_ptr() }

    #[inline]
    pub unsafe fn synchronization_point_name() -> string_view { string_view::of(c"TurboshaftBuildLiveRangeBundles") }

    #[inline]
    pub unsafe fn run(this: *mut Self, data: *mut PipelineData, temp_zone: *mut Zone) {
        let mut builder = BundleBuilder::new(PipelineData::register_allocation_data(data));
        BundleBuilder::build_bundles(&raw mut builder);
    }
}

rt::forward!(BuildLiveRangeBundlesPhase as PhaseName_2: phase_name() -> *const i8 = Self::phase_name);
rt::forward!(BuildLiveRangeBundlesPhase as SynchronizationPointName_2: synchronization_point_name() -> string_view = Self::synchronization_point_name);
rt::forward!(BuildLiveRangeBundlesPhase as Run_2: run(this: *mut Self, data: *mut PipelineData, temp_zone: *mut Zone) = Self::run);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AllocateGeneralRegistersPhase {
    pub _empty: u8,
}

impl AllocateGeneralRegistersPhase {
    #[inline]
    pub unsafe fn phase_name() -> *const i8 { c"V8.TFAllocateGeneralRegisters".as_ptr() }

    #[inline]
    pub unsafe fn synchronization_point_name() -> string_view { string_view::of(c"TurboshaftAllocateGeneralRegisters") }

    #[inline]
    pub unsafe fn run(this: *mut Self, data: *mut PipelineData, temp_zone: *mut Zone) {
        rt::object!(
            allocator = LinearScanAllocator::construct(
                PipelineData::register_allocation_data(data),
                RegisterKind::General,
                temp_zone
            )
        );
        LinearScanAllocator::allocate_registers(allocator);
    }
}

rt::forward!(AllocateGeneralRegistersPhase as PhaseName_2: phase_name() -> *const i8 = Self::phase_name);
rt::forward!(AllocateGeneralRegistersPhase as SynchronizationPointName_2: synchronization_point_name() -> string_view = Self::synchronization_point_name);
rt::forward!(AllocateGeneralRegistersPhase as Run_2: run(this: *mut Self, data: *mut PipelineData, temp_zone: *mut Zone) = Self::run);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AllocateFPRegistersPhase {
    pub _empty: u8,
}

impl AllocateFPRegistersPhase {
    #[inline]
    pub unsafe fn phase_name() -> *const i8 { c"V8.TFAllocateFPRegisters".as_ptr() }

    #[inline]
    pub unsafe fn synchronization_point_name() -> string_view { string_view::of(c"TurboshaftAllocateFPRegisters") }

    #[inline]
    pub unsafe fn run(this: *mut Self, data: *mut PipelineData, temp_zone: *mut Zone) {
        rt::object!(
            allocator = LinearScanAllocator::construct(
                PipelineData::register_allocation_data(data),
                RegisterKind::Double,
                temp_zone
            )
        );
        LinearScanAllocator::allocate_registers(allocator);
    }
}

rt::forward!(AllocateFPRegistersPhase as PhaseName_2: phase_name() -> *const i8 = Self::phase_name);
rt::forward!(AllocateFPRegistersPhase as SynchronizationPointName_2: synchronization_point_name() -> string_view = Self::synchronization_point_name);
rt::forward!(AllocateFPRegistersPhase as Run_2: run(this: *mut Self, data: *mut PipelineData, temp_zone: *mut Zone) = Self::run);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AllocateSimd128RegistersPhase {
    pub _empty: u8,
}

impl AllocateSimd128RegistersPhase {
    #[inline]
    pub unsafe fn phase_name() -> *const i8 { c"V8.TFAllocateSimd128Registers".as_ptr() }

    #[inline]
    pub unsafe fn synchronization_point_name() -> string_view { string_view::of(c"TurboshaftAllocateSimd128Registers") }

    #[inline]
    pub unsafe fn run(this: *mut Self, data: *mut PipelineData, temp_zone: *mut Zone) {
        rt::object!(
            allocator = LinearScanAllocator::construct(
                PipelineData::register_allocation_data(data),
                RegisterKind::Simd128,
                temp_zone
            )
        );
        LinearScanAllocator::allocate_registers(allocator);
    }
}

rt::forward!(AllocateSimd128RegistersPhase as PhaseName_2: phase_name() -> *const i8 = Self::phase_name);
rt::forward!(AllocateSimd128RegistersPhase as SynchronizationPointName_2: synchronization_point_name() -> string_view = Self::synchronization_point_name);
rt::forward!(AllocateSimd128RegistersPhase as Run_2: run(this: *mut Self, data: *mut PipelineData, temp_zone: *mut Zone) = Self::run);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AssignSpillSlotsPhase {
    pub _empty: u8,
}

impl AssignSpillSlotsPhase {
    #[inline]
    pub unsafe fn phase_name() -> *const i8 { c"V8.TFAssignSpillSlots".as_ptr() }

    #[inline]
    pub unsafe fn synchronization_point_name() -> string_view { string_view::of(c"TurboshaftAssignSpillSlots") }

    #[inline]
    pub unsafe fn run(this: *mut Self, data: *mut PipelineData, temp_zone: *mut Zone) {
        rt::local!(assigner = OperandAssigner::construct(PipelineData::register_allocation_data(data)));
        OperandAssigner::assign_spill_slots(assigner);
    }
}

rt::forward!(AssignSpillSlotsPhase as PhaseName_2: phase_name() -> *const i8 = Self::phase_name);
rt::forward!(AssignSpillSlotsPhase as SynchronizationPointName_2: synchronization_point_name() -> string_view = Self::synchronization_point_name);
rt::forward!(AssignSpillSlotsPhase as Run_2: run(this: *mut Self, data: *mut PipelineData, temp_zone: *mut Zone) = Self::run);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CommitAssignmentPhase {
    pub _empty: u8,
}

impl CommitAssignmentPhase {
    #[inline]
    pub unsafe fn phase_name() -> *const i8 { c"V8.TFCommitAssignment".as_ptr() }

    #[inline]
    pub unsafe fn synchronization_point_name() -> string_view { string_view::of(c"TurboshaftCommitAssignment") }

    #[inline]
    pub unsafe fn run(this: *mut Self, data: *mut PipelineData, temp_zone: *mut Zone) {
        rt::local!(assigner = OperandAssigner::construct(PipelineData::register_allocation_data(data)));
        OperandAssigner::commit_assignment(assigner);
    }
}

rt::forward!(CommitAssignmentPhase as PhaseName_2: phase_name() -> *const i8 = Self::phase_name);
rt::forward!(CommitAssignmentPhase as SynchronizationPointName_2: synchronization_point_name() -> string_view = Self::synchronization_point_name);
rt::forward!(CommitAssignmentPhase as Run_2: run(this: *mut Self, data: *mut PipelineData, temp_zone: *mut Zone) = Self::run);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PopulateReferenceMapsPhase {
    pub _empty: u8,
}

impl PopulateReferenceMapsPhase {
    #[inline]
    pub unsafe fn phase_name() -> *const i8 { c"V8.TFPopulateReferenceMaps".as_ptr() }

    #[inline]
    pub unsafe fn synchronization_point_name() -> string_view { string_view::of(c"TurboshaftPopulateReferenceMaps") }

    #[inline]
    pub unsafe fn run(this: *mut Self, data: *mut PipelineData, temp_zone: *mut Zone) {
        rt::local!(populator = ReferenceMapPopulator::construct(PipelineData::register_allocation_data(data)));
        ReferenceMapPopulator::populate_reference_maps(populator);
    }
}

rt::forward!(PopulateReferenceMapsPhase as PhaseName_2: phase_name() -> *const i8 = Self::phase_name);
rt::forward!(PopulateReferenceMapsPhase as SynchronizationPointName_2: synchronization_point_name() -> string_view = Self::synchronization_point_name);
rt::forward!(PopulateReferenceMapsPhase as Run_2: run(this: *mut Self, data: *mut PipelineData, temp_zone: *mut Zone) = Self::run);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConnectRangesPhase {
    pub _empty: u8,
}

impl ConnectRangesPhase {
    #[inline]
    pub unsafe fn phase_name() -> *const i8 { c"V8.TFConnectRanges".as_ptr() }

    #[inline]
    pub unsafe fn synchronization_point_name() -> string_view { string_view::of(c"TurboshaftConnectRanges") }

    #[inline]
    pub unsafe fn run(this: *mut Self, data: *mut PipelineData, temp_zone: *mut Zone) {
        rt::local!(connector = LiveRangeConnector::construct(PipelineData::register_allocation_data(data)));
        LiveRangeConnector::connect_ranges(connector, temp_zone);
    }
}

rt::forward!(ConnectRangesPhase as PhaseName_2: phase_name() -> *const i8 = Self::phase_name);
rt::forward!(ConnectRangesPhase as SynchronizationPointName_2: synchronization_point_name() -> string_view = Self::synchronization_point_name);
rt::forward!(ConnectRangesPhase as Run_2: run(this: *mut Self, data: *mut PipelineData, temp_zone: *mut Zone) = Self::run);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ResolveControlFlowPhase {
    pub _empty: u8,
}

impl ResolveControlFlowPhase {
    #[inline]
    pub unsafe fn phase_name() -> *const i8 { c"V8.TFResolveControlFlow".as_ptr() }

    #[inline]
    pub unsafe fn synchronization_point_name() -> string_view { string_view::of(c"TurboshaftResolveControlFlow") }

    #[inline]
    pub unsafe fn run(this: *mut Self, data: *mut PipelineData, temp_zone: *mut Zone) {
        rt::local!(connector = LiveRangeConnector::construct(PipelineData::register_allocation_data(data)));
        LiveRangeConnector::resolve_control_flow(connector, temp_zone);
    }
}

rt::forward!(ResolveControlFlowPhase as PhaseName_2: phase_name() -> *const i8 = Self::phase_name);
rt::forward!(ResolveControlFlowPhase as SynchronizationPointName_2: synchronization_point_name() -> string_view = Self::synchronization_point_name);
rt::forward!(ResolveControlFlowPhase as Run_2: run(this: *mut Self, data: *mut PipelineData, temp_zone: *mut Zone) = Self::run);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OptimizeMovesPhase {
    pub _empty: u8,
}

impl OptimizeMovesPhase {
    #[inline]
    pub unsafe fn phase_name() -> *const i8 { c"V8.TFOptimizeMoves".as_ptr() }

    #[inline]
    pub unsafe fn synchronization_point_name() -> string_view { string_view::of(c"TurboshaftOptimizeMoves") }

    #[inline]
    pub unsafe fn run(this: *mut Self, data: *mut PipelineData, temp_zone: *mut Zone) {
        rt::local!(move_optimizer = MoveOptimizer::construct(temp_zone, PipelineData::sequence(data)));
        MoveOptimizer::run(move_optimizer);
    }
}

rt::forward!(OptimizeMovesPhase as PhaseName_2: phase_name() -> *const i8 = Self::phase_name);
rt::forward!(OptimizeMovesPhase as SynchronizationPointName_2: synchronization_point_name() -> string_view = Self::synchronization_point_name);
rt::forward!(OptimizeMovesPhase as Run_2: run(this: *mut Self, data: *mut PipelineData, temp_zone: *mut Zone) = Self::run);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BlockPositioningPhase {
    pub _empty: u8,
}

impl BlockPositioningPhase {
    #[inline]
    pub unsafe fn phase_name() -> *const i8 { c"V8.TFBlockPositioning".as_ptr() }

    #[inline]
    pub unsafe fn synchronization_point_name() -> string_view { string_view::of(c"TurboshaftBlockPositioning") }

    #[inline]
    pub unsafe fn run(this: *mut Self, data: *mut PipelineData, temp_zone: *mut Zone) {
        let sequence = PipelineData::sequence(data);
        let mut block_position_numberer = BlockPositionNumberer::new(sequence, temp_zone);
        rt::local!(
            IntVector,
            block_permutation =
                BlockPositionNumberer::compute_profile_guided_block_position(&raw mut block_position_numberer)
        );
        InstructionSequence::reorder_blocks(sequence, vector_of(block_permutation));
    }
}

rt::forward!(BlockPositioningPhase as PhaseName_2: phase_name() -> *const i8 = Self::phase_name);
rt::forward!(BlockPositioningPhase as SynchronizationPointName_2: synchronization_point_name() -> string_view = Self::synchronization_point_name);
rt::forward!(BlockPositioningPhase as Run_2: run(this: *mut Self, data: *mut PipelineData, temp_zone: *mut Zone) = Self::run);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FrameElisionPhase {
    pub _empty: u8,
}

impl FrameElisionPhase {
    #[inline]
    pub unsafe fn phase_name() -> *const i8 { c"V8.TFFrameElision".as_ptr() }

    #[inline]
    pub unsafe fn synchronization_point_name() -> string_view { string_view::of(c"TurboshaftFrameElision") }

    #[inline]
    pub unsafe fn run(this: *mut Self, data: *mut PipelineData, temp_zone: *mut Zone) {
        let is_wasm_to_js =
            matches!(OptimizedCompilationInfo::code_kind(PipelineData::info(data)), CodeKind::WASM_TO_JS_FUNCTION)
                || OptimizedCompilationInfo::builtin(PipelineData::info(data)) == builtin::WasmToJsWrapperCSA;
        {
            rt::local!(t = FrameElider::construct(PipelineData::sequence(data), false, is_wasm_to_js));
            FrameElider::run(t);
        }
    }
}

rt::forward!(FrameElisionPhase as PhaseName_2: phase_name() -> *const i8 = Self::phase_name);
rt::forward!(FrameElisionPhase as SynchronizationPointName_2: synchronization_point_name() -> string_view = Self::synchronization_point_name);
rt::forward!(FrameElisionPhase as Run_2: run(this: *mut Self, data: *mut PipelineData, temp_zone: *mut Zone) = Self::run);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JumpThreadingPhase {
    pub _empty: u8,
}

impl JumpThreadingPhase {
    #[inline]
    pub unsafe fn phase_name() -> *const i8 { c"V8.TFJumpThreading".as_ptr() }

    #[inline]
    pub unsafe fn synchronization_point_name() -> string_view { string_view::of(c"TurboshaftJumpThreading") }

    #[inline]
    pub unsafe fn run(this: *mut Self, data: *mut PipelineData, temp_zone: *mut Zone) {
        let mut result = ZoneVector::<RpoNumber>::new(temp_zone);
        if JumpThreading::compute_forwarding(temp_zone, &raw mut result, PipelineData::sequence(data)) {
            JumpThreading::apply_forwarding(temp_zone, &raw const result, PipelineData::sequence(data));
        }
    }
}

rt::forward!(JumpThreadingPhase as PhaseName_2: phase_name() -> *const i8 = Self::phase_name);
rt::forward!(JumpThreadingPhase as SynchronizationPointName_2: synchronization_point_name() -> string_view = Self::synchronization_point_name);
rt::forward!(JumpThreadingPhase as Run_2: run(this: *mut Self, data: *mut PipelineData, temp_zone: *mut Zone) = Self::run);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AssembleCodePhase {
    pub _empty: u8,
}

impl AssembleCodePhase {
    #[inline]
    pub unsafe fn phase_name() -> *const i8 { c"V8.TFAssembleCode".as_ptr() }

    #[inline]
    pub unsafe fn synchronization_point_name() -> string_view { string_view::of(c"TurboshaftAssembleCode") }

    #[inline]
    pub unsafe fn run(this: *mut Self, data: *mut PipelineData, temp_zone: *mut Zone) {
        let code_generator = PipelineData::code_generator(data);
        rt::dcheck!(!code_generator.is_null());
        CodeGenerator::assemble_code(code_generator);
        if !PipelineData::broker(data).is_null() {
            CodeGenerator::prepare_code_on_background(
                code_generator,
                JSHeapBroker::local_isolate(PipelineData::broker(data)),
            );
        }
        synchronization_point_test_only!(string_view::of(c"TurboshaftAfterAssembleCode"));
    }
}

rt::forward!(AssembleCodePhase as PhaseName_2: phase_name() -> *const i8 = Self::phase_name);
rt::forward!(AssembleCodePhase as SynchronizationPointName_2: synchronization_point_name() -> string_view = Self::synchronization_point_name);
rt::forward!(AssembleCodePhase as Run_2: run(this: *mut Self, data: *mut PipelineData, temp_zone: *mut Zone) = Self::run);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FinalizeCodePhase {
    pub _empty: u8,
}

impl FinalizeCodePhase {
    #[inline]
    pub unsafe fn phase_name() -> *const i8 { c"V8.TFFinalizeCode".as_ptr() }

    #[inline]
    pub unsafe fn synchronization_point_name() -> string_view { string_view::of(c"TurboshaftFinalizeCode") }

    #[inline]
    pub unsafe fn run(this: *mut Self, data: *mut PipelineData, temp_zone: *mut Zone) {
        let code_generator = PipelineData::code_generator(data);
        rt::dcheck!(!code_generator.is_null());
        PipelineData::set_code(data, CodeGenerator::finalize_code(code_generator));
    }
}

rt::forward!(FinalizeCodePhase as PhaseName_2: phase_name() -> *const i8 = Self::phase_name);
rt::forward!(FinalizeCodePhase as SynchronizationPointName_2: synchronization_point_name() -> string_view = Self::synchronization_point_name);
rt::forward!(FinalizeCodePhase as Run_2: run(this: *mut Self, data: *mut PipelineData, temp_zone: *mut Zone) = Self::run);
