// Copyright 2024 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/turboshaft/register-allocation-phase.h

use crate::builtin_definitions::builtin;
use crate::lib::string_view::string_view;
use crate::src::base::synchronization_point_support::synchronization_point_test_only;
use crate::src::base::vector::vector_of;
use crate::src::compiler::backend::block_position::BlockPositionNumberer;
use crate::src::compiler::backend::frame_elider::FrameElider;
use crate::src::compiler::backend::instruction::RpoNumber;
use crate::src::compiler::backend::jump_threading::JumpThreading;
use crate::src::compiler::backend::move_optimizer::MoveOptimizer;
use crate::src::compiler::backend::register_allocation::RegisterKind;
use crate::src::compiler::backend::register_allocator::{
    BundleBuilder, ConstraintBuilder, LinearScanAllocator, LiveRangeBuilder, LiveRangeConnector, OperandAssigner,
    ReferenceMapPopulator,
};
use crate::src::compiler::turboshaft::phase::PipelineData;
use crate::src::objects::code_kind::CodeKind;
use crate::src::zone::zone::Zone;
use crate::src::zone::zone_containers::{IntVector, ZoneVector};
use rt::{Place as _, Ptr, Text as _};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MeetRegisterConstraintsPhase {
    pub _empty: u8,
}

impl MeetRegisterConstraintsPhase {
    #[inline]
    pub unsafe fn phase_name() -> Ptr<i8> { c"V8.TFMeetRegisterConstraints".p() }

    #[inline]
    pub unsafe fn synchronization_point_name() -> string_view { string_view::of(c"TurboshaftMeetRegisterConstraints") }

    #[inline]
    pub unsafe fn run(&self, data: Ptr<PipelineData>, temp_zone: Ptr<Zone>) {
        rt::local!(builder = ConstraintBuilder::construct(data.register_allocation_data()));
        builder.meet_register_constraints();
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ResolvePhisPhase {
    pub _empty: u8,
}

impl ResolvePhisPhase {
    #[inline]
    pub unsafe fn phase_name() -> Ptr<i8> { c"V8.TFResolvePhis".p() }

    #[inline]
    pub unsafe fn synchronization_point_name() -> string_view { string_view::of(c"TurboshaftResolvePhis") }

    #[inline]
    pub unsafe fn run(&self, data: Ptr<PipelineData>, temp_zone: Ptr<Zone>) {
        rt::local!(builder = ConstraintBuilder::construct(data.register_allocation_data()));
        builder.resolve_phis();
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BuildLiveRangesPhase {
    pub _empty: u8,
}

impl BuildLiveRangesPhase {
    #[inline]
    pub unsafe fn phase_name() -> Ptr<i8> { c"V8.TFBuildLiveRanges".p() }

    #[inline]
    pub unsafe fn synchronization_point_name() -> string_view { string_view::of(c"TurboshaftBuildLiveRanges") }

    #[inline]
    pub unsafe fn run(&self, data: Ptr<PipelineData>, temp_zone: Ptr<Zone>) {
        rt::object!(builder = LiveRangeBuilder::construct(data.register_allocation_data(), temp_zone));
        builder.build_live_ranges();
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BuildLiveRangeBundlesPhase {
    pub _empty: u8,
}

impl BuildLiveRangeBundlesPhase {
    #[inline]
    pub unsafe fn phase_name() -> Ptr<i8> { c"V8.TFBuildLiveRangeBundles".p() }

    #[inline]
    pub unsafe fn synchronization_point_name() -> string_view { string_view::of(c"TurboshaftBuildLiveRangeBundles") }

    #[inline]
    pub unsafe fn run(&self, data: Ptr<PipelineData>, temp_zone: Ptr<Zone>) {
        let builder = BundleBuilder::new(data.register_allocation_data());
        builder.build_bundles();
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AllocateGeneralRegistersPhase {
    pub _empty: u8,
}

impl AllocateGeneralRegistersPhase {
    #[inline]
    pub unsafe fn phase_name() -> Ptr<i8> { c"V8.TFAllocateGeneralRegisters".p() }

    #[inline]
    pub unsafe fn synchronization_point_name() -> string_view { string_view::of(c"TurboshaftAllocateGeneralRegisters") }

    #[inline]
    pub unsafe fn run(&self, data: Ptr<PipelineData>, temp_zone: Ptr<Zone>) {
        rt::local!(
            allocator =
                LinearScanAllocator::construct(data.register_allocation_data(), RegisterKind::General, temp_zone)
        );
        allocator.allocate_registers();
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AllocateFPRegistersPhase {
    pub _empty: u8,
}

impl AllocateFPRegistersPhase {
    #[inline]
    pub unsafe fn phase_name() -> Ptr<i8> { c"V8.TFAllocateFPRegisters".p() }

    #[inline]
    pub unsafe fn synchronization_point_name() -> string_view { string_view::of(c"TurboshaftAllocateFPRegisters") }

    #[inline]
    pub unsafe fn run(&self, data: Ptr<PipelineData>, temp_zone: Ptr<Zone>) {
        rt::local!(
            allocator =
                LinearScanAllocator::construct(data.register_allocation_data(), RegisterKind::Double, temp_zone)
        );
        allocator.allocate_registers();
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AllocateSimd128RegistersPhase {
    pub _empty: u8,
}

impl AllocateSimd128RegistersPhase {
    #[inline]
    pub unsafe fn phase_name() -> Ptr<i8> { c"V8.TFAllocateSimd128Registers".p() }

    #[inline]
    pub unsafe fn synchronization_point_name() -> string_view { string_view::of(c"TurboshaftAllocateSimd128Registers") }

    #[inline]
    pub unsafe fn run(&self, data: Ptr<PipelineData>, temp_zone: Ptr<Zone>) {
        rt::local!(
            allocator =
                LinearScanAllocator::construct(data.register_allocation_data(), RegisterKind::Simd128, temp_zone)
        );
        allocator.allocate_registers();
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AssignSpillSlotsPhase {
    pub _empty: u8,
}

impl AssignSpillSlotsPhase {
    #[inline]
    pub unsafe fn phase_name() -> Ptr<i8> { c"V8.TFAssignSpillSlots".p() }

    #[inline]
    pub unsafe fn synchronization_point_name() -> string_view { string_view::of(c"TurboshaftAssignSpillSlots") }

    #[inline]
    pub unsafe fn run(&self, data: Ptr<PipelineData>, temp_zone: Ptr<Zone>) {
        rt::local!(assigner = OperandAssigner::construct(data.register_allocation_data()));
        assigner.assign_spill_slots();
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CommitAssignmentPhase {
    pub _empty: u8,
}

impl CommitAssignmentPhase {
    #[inline]
    pub unsafe fn phase_name() -> Ptr<i8> { c"V8.TFCommitAssignment".p() }

    #[inline]
    pub unsafe fn synchronization_point_name() -> string_view { string_view::of(c"TurboshaftCommitAssignment") }

    #[inline]
    pub unsafe fn run(&self, data: Ptr<PipelineData>, temp_zone: Ptr<Zone>) {
        rt::local!(assigner = OperandAssigner::construct(data.register_allocation_data()));
        assigner.commit_assignment();
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PopulateReferenceMapsPhase {
    pub _empty: u8,
}

impl PopulateReferenceMapsPhase {
    #[inline]
    pub unsafe fn phase_name() -> Ptr<i8> { c"V8.TFPopulateReferenceMaps".p() }

    #[inline]
    pub unsafe fn synchronization_point_name() -> string_view { string_view::of(c"TurboshaftPopulateReferenceMaps") }

    #[inline]
    pub unsafe fn run(&self, data: Ptr<PipelineData>, temp_zone: Ptr<Zone>) {
        rt::local!(populator = ReferenceMapPopulator::construct(data.register_allocation_data()));
        populator.populate_reference_maps();
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConnectRangesPhase {
    pub _empty: u8,
}

impl ConnectRangesPhase {
    #[inline]
    pub unsafe fn phase_name() -> Ptr<i8> { c"V8.TFConnectRanges".p() }

    #[inline]
    pub unsafe fn synchronization_point_name() -> string_view { string_view::of(c"TurboshaftConnectRanges") }

    #[inline]
    pub unsafe fn run(&self, data: Ptr<PipelineData>, temp_zone: Ptr<Zone>) {
        rt::local!(connector = LiveRangeConnector::construct(data.register_allocation_data()));
        connector.connect_ranges(temp_zone);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ResolveControlFlowPhase {
    pub _empty: u8,
}

impl ResolveControlFlowPhase {
    #[inline]
    pub unsafe fn phase_name() -> Ptr<i8> { c"V8.TFResolveControlFlow".p() }

    #[inline]
    pub unsafe fn synchronization_point_name() -> string_view { string_view::of(c"TurboshaftResolveControlFlow") }

    #[inline]
    pub unsafe fn run(&self, data: Ptr<PipelineData>, temp_zone: Ptr<Zone>) {
        rt::local!(connector = LiveRangeConnector::construct(data.register_allocation_data()));
        connector.resolve_control_flow(temp_zone);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OptimizeMovesPhase {
    pub _empty: u8,
}

impl OptimizeMovesPhase {
    #[inline]
    pub unsafe fn phase_name() -> Ptr<i8> { c"V8.TFOptimizeMoves".p() }

    #[inline]
    pub unsafe fn synchronization_point_name() -> string_view { string_view::of(c"TurboshaftOptimizeMoves") }

    #[inline]
    pub unsafe fn run(&self, data: Ptr<PipelineData>, temp_zone: Ptr<Zone>) {
        rt::local!(move_optimizer = MoveOptimizer::construct(temp_zone, data.sequence()));
        move_optimizer.run();
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BlockPositioningPhase {
    pub _empty: u8,
}

impl BlockPositioningPhase {
    #[inline]
    pub unsafe fn phase_name() -> Ptr<i8> { c"V8.TFBlockPositioning".p() }

    #[inline]
    pub unsafe fn synchronization_point_name() -> string_view { string_view::of(c"TurboshaftBlockPositioning") }

    #[inline]
    pub unsafe fn run(&self, data: Ptr<PipelineData>, temp_zone: Ptr<Zone>) {
        let sequence = data.sequence();
        let block_position_numberer = BlockPositionNumberer::new(sequence, temp_zone);
        rt::local!(IntVector, block_permutation = block_position_numberer.compute_profile_guided_block_position());
        sequence.reorder_blocks(vector_of(block_permutation));
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FrameElisionPhase {
    pub _empty: u8,
}

impl FrameElisionPhase {
    #[inline]
    pub unsafe fn phase_name() -> Ptr<i8> { c"V8.TFFrameElision".p() }

    #[inline]
    pub unsafe fn synchronization_point_name() -> string_view { string_view::of(c"TurboshaftFrameElision") }

    #[inline]
    pub unsafe fn run(&self, data: Ptr<PipelineData>, temp_zone: Ptr<Zone>) {
        let is_wasm_to_js = matches!(data.info().code_kind(), CodeKind::WASM_TO_JS_FUNCTION)
            || data.info().builtin() == builtin::WasmToJsWrapperCSA;
        rt::local!(t = FrameElider::construct(data.sequence(), false, is_wasm_to_js));
        t.run();
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JumpThreadingPhase {
    pub _empty: u8,
}

impl JumpThreadingPhase {
    #[inline]
    pub unsafe fn phase_name() -> Ptr<i8> { c"V8.TFJumpThreading".p() }

    #[inline]
    pub unsafe fn synchronization_point_name() -> string_view { string_view::of(c"TurboshaftJumpThreading") }

    #[inline]
    pub unsafe fn run(&self, data: Ptr<PipelineData>, temp_zone: Ptr<Zone>) {
        let mut result = ZoneVector::<RpoNumber>::new(temp_zone);
        if JumpThreading::compute_forwarding(temp_zone, result.p(), data.sequence()) {
            JumpThreading::apply_forwarding(temp_zone, result.p(), data.sequence());
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AssembleCodePhase {
    pub _empty: u8,
}

impl AssembleCodePhase {
    #[inline]
    pub unsafe fn phase_name() -> Ptr<i8> { c"V8.TFAssembleCode".p() }

    #[inline]
    pub unsafe fn synchronization_point_name() -> string_view { string_view::of(c"TurboshaftAssembleCode") }

    #[inline]
    pub unsafe fn run(&self, data: Ptr<PipelineData>, temp_zone: Ptr<Zone>) {
        let code_generator = data.code_generator();
        rt::dcheck!(!code_generator.is_null());
        code_generator.assemble_code();
        if !data.broker().is_null() {
            code_generator.prepare_code_on_background(data.broker().local_isolate());
        }
        synchronization_point_test_only!(string_view::of(c"TurboshaftAfterAssembleCode"));
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FinalizeCodePhase {
    pub _empty: u8,
}

impl FinalizeCodePhase {
    #[inline]
    pub unsafe fn phase_name() -> Ptr<i8> { c"V8.TFFinalizeCode".p() }

    #[inline]
    pub unsafe fn synchronization_point_name() -> string_view { string_view::of(c"TurboshaftFinalizeCode") }

    #[inline]
    pub unsafe fn run(&self, data: Ptr<PipelineData>, temp_zone: Ptr<Zone>) {
        let code_generator = data.code_generator();
        rt::dcheck!(!code_generator.is_null());
        data.set_code(code_generator.finalize_code());
    }
}
