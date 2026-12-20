// Copyright 2024 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/turboshaft/register-allocation-phase.h

use crate::builtin_definitions::builtin;
use crate::lib::string::CharTraitsI8;
use crate::lib::string_view::basic_string_view;
use crate::src::base::synchronization_point_support::SynchronizationPointSupport;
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
use crate::src::objects::code_kind::CodeKind;
use crate::src::zone::zone::Zone;
use crate::src::zone::zone_containers::ZoneVector;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MeetRegisterConstraintsPhase {
    pub _empty: u8,
}

impl MeetRegisterConstraintsPhase {
    #[inline]
    pub unsafe fn phase_name() -> *const i8 { c"V8.TFMeetRegisterConstraints".as_ptr() }

    #[inline]
    pub unsafe fn synchronization_point_name() -> basic_string_view<i8, CharTraitsI8> {
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"TurboshaftMeetRegisterConstraints".as_ptr(),
            __size: 33,
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn run(this: *mut Self, data: *mut PipelineData, temp_zone: *mut Zone) {
        rt::local!(builder = ConstraintBuilder::construct(PipelineData::register_allocation_data(data)));
        ConstraintBuilder::meet_register_constraints(builder);
    }
}

pub trait PhaseName: Sized {
    unsafe fn phase_name() -> *const i8;
}

pub trait SynchronizationPointName: Sized {
    unsafe fn synchronization_point_name() -> basic_string_view<i8, CharTraitsI8>;
}

impl PhaseName for MeetRegisterConstraintsPhase {
    #[inline(always)]
    unsafe fn phase_name() -> *const i8 { MeetRegisterConstraintsPhase::phase_name() }
}

impl SynchronizationPointName for MeetRegisterConstraintsPhase {
    #[inline(always)]
    unsafe fn synchronization_point_name() -> basic_string_view<i8, CharTraitsI8> {
        MeetRegisterConstraintsPhase::synchronization_point_name()
    }
}

pub trait Run: Sized {
    unsafe fn run(this: *mut Self, data: *mut PipelineData, temp_zone: *mut Zone);
}

impl Run for MeetRegisterConstraintsPhase {
    #[inline(always)]
    unsafe fn run(this: *mut Self, data: *mut PipelineData, temp_zone: *mut Zone) {
        MeetRegisterConstraintsPhase::run(this, data, temp_zone)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ResolvePhisPhase {
    pub _empty: u8,
}

impl ResolvePhisPhase {
    #[inline]
    pub unsafe fn phase_name() -> *const i8 { c"V8.TFResolvePhis".as_ptr() }

    #[inline]
    pub unsafe fn synchronization_point_name() -> basic_string_view<i8, CharTraitsI8> {
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"TurboshaftResolvePhis".as_ptr(),
            __size: 21,
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn run(this: *mut Self, data: *mut PipelineData, temp_zone: *mut Zone) {
        rt::local!(builder = ConstraintBuilder::construct(PipelineData::register_allocation_data(data)));
        ConstraintBuilder::resolve_phis(builder);
    }
}

impl PhaseName for ResolvePhisPhase {
    #[inline(always)]
    unsafe fn phase_name() -> *const i8 { ResolvePhisPhase::phase_name() }
}

impl SynchronizationPointName for ResolvePhisPhase {
    #[inline(always)]
    unsafe fn synchronization_point_name() -> basic_string_view<i8, CharTraitsI8> {
        ResolvePhisPhase::synchronization_point_name()
    }
}

impl Run for ResolvePhisPhase {
    #[inline(always)]
    unsafe fn run(this: *mut Self, data: *mut PipelineData, temp_zone: *mut Zone) {
        ResolvePhisPhase::run(this, data, temp_zone)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BuildLiveRangesPhase {
    pub _empty: u8,
}

impl BuildLiveRangesPhase {
    #[inline]
    pub unsafe fn phase_name() -> *const i8 { c"V8.TFBuildLiveRanges".as_ptr() }

    #[inline]
    pub unsafe fn synchronization_point_name() -> basic_string_view<i8, CharTraitsI8> {
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"TurboshaftBuildLiveRanges".as_ptr(),
            __size: 25,
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn run(this: *mut Self, data: *mut PipelineData, temp_zone: *mut Zone) {
        rt::object!(builder = LiveRangeBuilder::construct(PipelineData::register_allocation_data(data), temp_zone));
        LiveRangeBuilder::build_live_ranges(builder);
    }
}

impl PhaseName for BuildLiveRangesPhase {
    #[inline(always)]
    unsafe fn phase_name() -> *const i8 { BuildLiveRangesPhase::phase_name() }
}

impl SynchronizationPointName for BuildLiveRangesPhase {
    #[inline(always)]
    unsafe fn synchronization_point_name() -> basic_string_view<i8, CharTraitsI8> {
        BuildLiveRangesPhase::synchronization_point_name()
    }
}

impl Run for BuildLiveRangesPhase {
    #[inline(always)]
    unsafe fn run(this: *mut Self, data: *mut PipelineData, temp_zone: *mut Zone) {
        BuildLiveRangesPhase::run(this, data, temp_zone)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BuildLiveRangeBundlesPhase {
    pub _empty: u8,
}

impl BuildLiveRangeBundlesPhase {
    #[inline]
    pub unsafe fn phase_name() -> *const i8 { c"V8.TFBuildLiveRangeBundles".as_ptr() }

    #[inline]
    pub unsafe fn synchronization_point_name() -> basic_string_view<i8, CharTraitsI8> {
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"TurboshaftBuildLiveRangeBundles".as_ptr(),
            __size: 31,
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn run(this: *mut Self, data: *mut PipelineData, temp_zone: *mut Zone) {
        let mut builder = BundleBuilder::new(PipelineData::register_allocation_data(data));
        BundleBuilder::build_bundles(&raw mut builder);
    }
}

impl PhaseName for BuildLiveRangeBundlesPhase {
    #[inline(always)]
    unsafe fn phase_name() -> *const i8 { BuildLiveRangeBundlesPhase::phase_name() }
}

impl SynchronizationPointName for BuildLiveRangeBundlesPhase {
    #[inline(always)]
    unsafe fn synchronization_point_name() -> basic_string_view<i8, CharTraitsI8> {
        BuildLiveRangeBundlesPhase::synchronization_point_name()
    }
}

impl Run for BuildLiveRangeBundlesPhase {
    #[inline(always)]
    unsafe fn run(this: *mut Self, data: *mut PipelineData, temp_zone: *mut Zone) {
        BuildLiveRangeBundlesPhase::run(this, data, temp_zone)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AllocateGeneralRegistersPhase {
    pub _empty: u8,
}

impl AllocateGeneralRegistersPhase {
    #[inline]
    pub unsafe fn phase_name() -> *const i8 { c"V8.TFAllocateGeneralRegisters".as_ptr() }

    #[inline]
    pub unsafe fn synchronization_point_name() -> basic_string_view<i8, CharTraitsI8> {
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"TurboshaftAllocateGeneralRegisters".as_ptr(),
            __size: 34,
            _of: std::marker::PhantomData,
        }
    }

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

impl PhaseName for AllocateGeneralRegistersPhase {
    #[inline(always)]
    unsafe fn phase_name() -> *const i8 { AllocateGeneralRegistersPhase::phase_name() }
}

impl SynchronizationPointName for AllocateGeneralRegistersPhase {
    #[inline(always)]
    unsafe fn synchronization_point_name() -> basic_string_view<i8, CharTraitsI8> {
        AllocateGeneralRegistersPhase::synchronization_point_name()
    }
}

impl Run for AllocateGeneralRegistersPhase {
    #[inline(always)]
    unsafe fn run(this: *mut Self, data: *mut PipelineData, temp_zone: *mut Zone) {
        AllocateGeneralRegistersPhase::run(this, data, temp_zone)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AllocateFPRegistersPhase {
    pub _empty: u8,
}

impl AllocateFPRegistersPhase {
    #[inline]
    pub unsafe fn phase_name() -> *const i8 { c"V8.TFAllocateFPRegisters".as_ptr() }

    #[inline]
    pub unsafe fn synchronization_point_name() -> basic_string_view<i8, CharTraitsI8> {
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"TurboshaftAllocateFPRegisters".as_ptr(),
            __size: 29,
            _of: std::marker::PhantomData,
        }
    }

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

impl PhaseName for AllocateFPRegistersPhase {
    #[inline(always)]
    unsafe fn phase_name() -> *const i8 { AllocateFPRegistersPhase::phase_name() }
}

impl SynchronizationPointName for AllocateFPRegistersPhase {
    #[inline(always)]
    unsafe fn synchronization_point_name() -> basic_string_view<i8, CharTraitsI8> {
        AllocateFPRegistersPhase::synchronization_point_name()
    }
}

impl Run for AllocateFPRegistersPhase {
    #[inline(always)]
    unsafe fn run(this: *mut Self, data: *mut PipelineData, temp_zone: *mut Zone) {
        AllocateFPRegistersPhase::run(this, data, temp_zone)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AllocateSimd128RegistersPhase {
    pub _empty: u8,
}

impl AllocateSimd128RegistersPhase {
    #[inline]
    pub unsafe fn phase_name() -> *const i8 { c"V8.TFAllocateSimd128Registers".as_ptr() }

    #[inline]
    pub unsafe fn synchronization_point_name() -> basic_string_view<i8, CharTraitsI8> {
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"TurboshaftAllocateSimd128Registers".as_ptr(),
            __size: 34,
            _of: std::marker::PhantomData,
        }
    }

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

impl PhaseName for AllocateSimd128RegistersPhase {
    #[inline(always)]
    unsafe fn phase_name() -> *const i8 { AllocateSimd128RegistersPhase::phase_name() }
}

impl SynchronizationPointName for AllocateSimd128RegistersPhase {
    #[inline(always)]
    unsafe fn synchronization_point_name() -> basic_string_view<i8, CharTraitsI8> {
        AllocateSimd128RegistersPhase::synchronization_point_name()
    }
}

impl Run for AllocateSimd128RegistersPhase {
    #[inline(always)]
    unsafe fn run(this: *mut Self, data: *mut PipelineData, temp_zone: *mut Zone) {
        AllocateSimd128RegistersPhase::run(this, data, temp_zone)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AssignSpillSlotsPhase {
    pub _empty: u8,
}

impl AssignSpillSlotsPhase {
    #[inline]
    pub unsafe fn phase_name() -> *const i8 { c"V8.TFAssignSpillSlots".as_ptr() }

    #[inline]
    pub unsafe fn synchronization_point_name() -> basic_string_view<i8, CharTraitsI8> {
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"TurboshaftAssignSpillSlots".as_ptr(),
            __size: 26,
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn run(this: *mut Self, data: *mut PipelineData, temp_zone: *mut Zone) {
        rt::local!(assigner = OperandAssigner::construct(PipelineData::register_allocation_data(data)));
        OperandAssigner::assign_spill_slots(assigner);
    }
}

impl PhaseName for AssignSpillSlotsPhase {
    #[inline(always)]
    unsafe fn phase_name() -> *const i8 { AssignSpillSlotsPhase::phase_name() }
}

impl SynchronizationPointName for AssignSpillSlotsPhase {
    #[inline(always)]
    unsafe fn synchronization_point_name() -> basic_string_view<i8, CharTraitsI8> {
        AssignSpillSlotsPhase::synchronization_point_name()
    }
}

impl Run for AssignSpillSlotsPhase {
    #[inline(always)]
    unsafe fn run(this: *mut Self, data: *mut PipelineData, temp_zone: *mut Zone) {
        AssignSpillSlotsPhase::run(this, data, temp_zone)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CommitAssignmentPhase {
    pub _empty: u8,
}

impl CommitAssignmentPhase {
    #[inline]
    pub unsafe fn phase_name() -> *const i8 { c"V8.TFCommitAssignment".as_ptr() }

    #[inline]
    pub unsafe fn synchronization_point_name() -> basic_string_view<i8, CharTraitsI8> {
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"TurboshaftCommitAssignment".as_ptr(),
            __size: 26,
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn run(this: *mut Self, data: *mut PipelineData, temp_zone: *mut Zone) {
        rt::local!(assigner = OperandAssigner::construct(PipelineData::register_allocation_data(data)));
        OperandAssigner::commit_assignment(assigner);
    }
}

impl PhaseName for CommitAssignmentPhase {
    #[inline(always)]
    unsafe fn phase_name() -> *const i8 { CommitAssignmentPhase::phase_name() }
}

impl SynchronizationPointName for CommitAssignmentPhase {
    #[inline(always)]
    unsafe fn synchronization_point_name() -> basic_string_view<i8, CharTraitsI8> {
        CommitAssignmentPhase::synchronization_point_name()
    }
}

impl Run for CommitAssignmentPhase {
    #[inline(always)]
    unsafe fn run(this: *mut Self, data: *mut PipelineData, temp_zone: *mut Zone) {
        CommitAssignmentPhase::run(this, data, temp_zone)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PopulateReferenceMapsPhase {
    pub _empty: u8,
}

impl PopulateReferenceMapsPhase {
    #[inline]
    pub unsafe fn phase_name() -> *const i8 { c"V8.TFPopulateReferenceMaps".as_ptr() }

    #[inline]
    pub unsafe fn synchronization_point_name() -> basic_string_view<i8, CharTraitsI8> {
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"TurboshaftPopulateReferenceMaps".as_ptr(),
            __size: 31,
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn run(this: *mut Self, data: *mut PipelineData, temp_zone: *mut Zone) {
        rt::local!(populator = ReferenceMapPopulator::construct(PipelineData::register_allocation_data(data)));
        ReferenceMapPopulator::populate_reference_maps(populator);
    }
}

impl PhaseName for PopulateReferenceMapsPhase {
    #[inline(always)]
    unsafe fn phase_name() -> *const i8 { PopulateReferenceMapsPhase::phase_name() }
}

impl SynchronizationPointName for PopulateReferenceMapsPhase {
    #[inline(always)]
    unsafe fn synchronization_point_name() -> basic_string_view<i8, CharTraitsI8> {
        PopulateReferenceMapsPhase::synchronization_point_name()
    }
}

impl Run for PopulateReferenceMapsPhase {
    #[inline(always)]
    unsafe fn run(this: *mut Self, data: *mut PipelineData, temp_zone: *mut Zone) {
        PopulateReferenceMapsPhase::run(this, data, temp_zone)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConnectRangesPhase {
    pub _empty: u8,
}

impl ConnectRangesPhase {
    #[inline]
    pub unsafe fn phase_name() -> *const i8 { c"V8.TFConnectRanges".as_ptr() }

    #[inline]
    pub unsafe fn synchronization_point_name() -> basic_string_view<i8, CharTraitsI8> {
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"TurboshaftConnectRanges".as_ptr(),
            __size: 23,
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn run(this: *mut Self, data: *mut PipelineData, temp_zone: *mut Zone) {
        rt::local!(connector = LiveRangeConnector::construct(PipelineData::register_allocation_data(data)));
        LiveRangeConnector::connect_ranges(connector, temp_zone);
    }
}

impl PhaseName for ConnectRangesPhase {
    #[inline(always)]
    unsafe fn phase_name() -> *const i8 { ConnectRangesPhase::phase_name() }
}

impl SynchronizationPointName for ConnectRangesPhase {
    #[inline(always)]
    unsafe fn synchronization_point_name() -> basic_string_view<i8, CharTraitsI8> {
        ConnectRangesPhase::synchronization_point_name()
    }
}

impl Run for ConnectRangesPhase {
    #[inline(always)]
    unsafe fn run(this: *mut Self, data: *mut PipelineData, temp_zone: *mut Zone) {
        ConnectRangesPhase::run(this, data, temp_zone)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ResolveControlFlowPhase {
    pub _empty: u8,
}

impl ResolveControlFlowPhase {
    #[inline]
    pub unsafe fn phase_name() -> *const i8 { c"V8.TFResolveControlFlow".as_ptr() }

    #[inline]
    pub unsafe fn synchronization_point_name() -> basic_string_view<i8, CharTraitsI8> {
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"TurboshaftResolveControlFlow".as_ptr(),
            __size: 28,
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn run(this: *mut Self, data: *mut PipelineData, temp_zone: *mut Zone) {
        rt::local!(connector = LiveRangeConnector::construct(PipelineData::register_allocation_data(data)));
        LiveRangeConnector::resolve_control_flow(connector, temp_zone);
    }
}

impl PhaseName for ResolveControlFlowPhase {
    #[inline(always)]
    unsafe fn phase_name() -> *const i8 { ResolveControlFlowPhase::phase_name() }
}

impl SynchronizationPointName for ResolveControlFlowPhase {
    #[inline(always)]
    unsafe fn synchronization_point_name() -> basic_string_view<i8, CharTraitsI8> {
        ResolveControlFlowPhase::synchronization_point_name()
    }
}

impl Run for ResolveControlFlowPhase {
    #[inline(always)]
    unsafe fn run(this: *mut Self, data: *mut PipelineData, temp_zone: *mut Zone) {
        ResolveControlFlowPhase::run(this, data, temp_zone)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OptimizeMovesPhase {
    pub _empty: u8,
}

impl OptimizeMovesPhase {
    #[inline]
    pub unsafe fn phase_name() -> *const i8 { c"V8.TFOptimizeMoves".as_ptr() }

    #[inline]
    pub unsafe fn synchronization_point_name() -> basic_string_view<i8, CharTraitsI8> {
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"TurboshaftOptimizeMoves".as_ptr(),
            __size: 23,
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn run(this: *mut Self, data: *mut PipelineData, temp_zone: *mut Zone) {
        rt::local!(move_optimizer = MoveOptimizer::construct(temp_zone, PipelineData::sequence(data)));
        MoveOptimizer::run(move_optimizer);
    }
}

impl PhaseName for OptimizeMovesPhase {
    #[inline(always)]
    unsafe fn phase_name() -> *const i8 { OptimizeMovesPhase::phase_name() }
}

impl SynchronizationPointName for OptimizeMovesPhase {
    #[inline(always)]
    unsafe fn synchronization_point_name() -> basic_string_view<i8, CharTraitsI8> {
        OptimizeMovesPhase::synchronization_point_name()
    }
}

impl Run for OptimizeMovesPhase {
    #[inline(always)]
    unsafe fn run(this: *mut Self, data: *mut PipelineData, temp_zone: *mut Zone) {
        OptimizeMovesPhase::run(this, data, temp_zone)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BlockPositioningPhase {
    pub _empty: u8,
}

impl BlockPositioningPhase {
    #[inline]
    pub unsafe fn phase_name() -> *const i8 { c"V8.TFBlockPositioning".as_ptr() }

    #[inline]
    pub unsafe fn synchronization_point_name() -> basic_string_view<i8, CharTraitsI8> {
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"TurboshaftBlockPositioning".as_ptr(),
            __size: 26,
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn run(this: *mut Self, data: *mut PipelineData, temp_zone: *mut Zone) {
        let sequence = PipelineData::sequence(data);
        let mut block_position_numberer = BlockPositionNumberer::new(sequence, temp_zone);
        rt::local!(
            ZoneVector<i32>,
            block_permutation =
                BlockPositionNumberer::compute_profile_guided_block_position(&raw mut block_position_numberer)
        );
        InstructionSequence::reorder_blocks(sequence, vector_of::<ZoneVector<i32>, i32>(block_permutation));
    }
}

impl PhaseName for BlockPositioningPhase {
    #[inline(always)]
    unsafe fn phase_name() -> *const i8 { BlockPositioningPhase::phase_name() }
}

impl SynchronizationPointName for BlockPositioningPhase {
    #[inline(always)]
    unsafe fn synchronization_point_name() -> basic_string_view<i8, CharTraitsI8> {
        BlockPositioningPhase::synchronization_point_name()
    }
}

impl Run for BlockPositioningPhase {
    #[inline(always)]
    unsafe fn run(this: *mut Self, data: *mut PipelineData, temp_zone: *mut Zone) {
        BlockPositioningPhase::run(this, data, temp_zone)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FrameElisionPhase {
    pub _empty: u8,
}

impl FrameElisionPhase {
    #[inline]
    pub unsafe fn phase_name() -> *const i8 { c"V8.TFFrameElision".as_ptr() }

    #[inline]
    pub unsafe fn synchronization_point_name() -> basic_string_view<i8, CharTraitsI8> {
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"TurboshaftFrameElision".as_ptr(),
            __size: 22,
            _of: std::marker::PhantomData,
        }
    }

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

impl PhaseName for FrameElisionPhase {
    #[inline(always)]
    unsafe fn phase_name() -> *const i8 { FrameElisionPhase::phase_name() }
}

impl SynchronizationPointName for FrameElisionPhase {
    #[inline(always)]
    unsafe fn synchronization_point_name() -> basic_string_view<i8, CharTraitsI8> {
        FrameElisionPhase::synchronization_point_name()
    }
}

impl Run for FrameElisionPhase {
    #[inline(always)]
    unsafe fn run(this: *mut Self, data: *mut PipelineData, temp_zone: *mut Zone) {
        FrameElisionPhase::run(this, data, temp_zone)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JumpThreadingPhase {
    pub _empty: u8,
}

impl JumpThreadingPhase {
    #[inline]
    pub unsafe fn phase_name() -> *const i8 { c"V8.TFJumpThreading".as_ptr() }

    #[inline]
    pub unsafe fn synchronization_point_name() -> basic_string_view<i8, CharTraitsI8> {
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"TurboshaftJumpThreading".as_ptr(),
            __size: 23,
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn run(this: *mut Self, data: *mut PipelineData, temp_zone: *mut Zone) {
        let mut result = ZoneVector::<RpoNumber>::new(temp_zone);
        if JumpThreading::compute_forwarding(temp_zone, &raw mut result, PipelineData::sequence(data)) {
            JumpThreading::apply_forwarding(temp_zone, &raw const result, PipelineData::sequence(data));
        }
    }
}

impl PhaseName for JumpThreadingPhase {
    #[inline(always)]
    unsafe fn phase_name() -> *const i8 { JumpThreadingPhase::phase_name() }
}

impl SynchronizationPointName for JumpThreadingPhase {
    #[inline(always)]
    unsafe fn synchronization_point_name() -> basic_string_view<i8, CharTraitsI8> {
        JumpThreadingPhase::synchronization_point_name()
    }
}

impl Run for JumpThreadingPhase {
    #[inline(always)]
    unsafe fn run(this: *mut Self, data: *mut PipelineData, temp_zone: *mut Zone) {
        JumpThreadingPhase::run(this, data, temp_zone)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AssembleCodePhase {
    pub _empty: u8,
}

impl AssembleCodePhase {
    #[inline]
    pub unsafe fn phase_name() -> *const i8 { c"V8.TFAssembleCode".as_ptr() }

    #[inline]
    pub unsafe fn synchronization_point_name() -> basic_string_view<i8, CharTraitsI8> {
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"TurboshaftAssembleCode".as_ptr(),
            __size: 22,
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn run(this: *mut Self, data: *mut PipelineData, temp_zone: *mut Zone) {
        let code_generator = PipelineData::code_generator(data);
        CodeGenerator::assemble_code(code_generator);
        if !PipelineData::broker(data).is_null() {
            CodeGenerator::prepare_code_on_background(
                code_generator,
                JSHeapBroker::local_isolate(PipelineData::broker(data)),
            );
        }
        SynchronizationPointSupport::block_if_requested(
            SynchronizationPointSupport::get(),
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"TurboshaftAfterAssembleCode".as_ptr(),
                __size: 27,
                _of: std::marker::PhantomData,
            },
        );
    }
}

impl PhaseName for AssembleCodePhase {
    #[inline(always)]
    unsafe fn phase_name() -> *const i8 { AssembleCodePhase::phase_name() }
}

impl SynchronizationPointName for AssembleCodePhase {
    #[inline(always)]
    unsafe fn synchronization_point_name() -> basic_string_view<i8, CharTraitsI8> {
        AssembleCodePhase::synchronization_point_name()
    }
}

impl Run for AssembleCodePhase {
    #[inline(always)]
    unsafe fn run(this: *mut Self, data: *mut PipelineData, temp_zone: *mut Zone) {
        AssembleCodePhase::run(this, data, temp_zone)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FinalizeCodePhase {
    pub _empty: u8,
}

impl FinalizeCodePhase {
    #[inline]
    pub unsafe fn phase_name() -> *const i8 { c"V8.TFFinalizeCode".as_ptr() }

    #[inline]
    pub unsafe fn synchronization_point_name() -> basic_string_view<i8, CharTraitsI8> {
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"TurboshaftFinalizeCode".as_ptr(),
            __size: 22,
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn run(this: *mut Self, data: *mut PipelineData, temp_zone: *mut Zone) {
        let code_generator = PipelineData::code_generator(data);
        PipelineData::set_code(data, CodeGenerator::finalize_code(code_generator));
    }
}

impl PhaseName for FinalizeCodePhase {
    #[inline(always)]
    unsafe fn phase_name() -> *const i8 { FinalizeCodePhase::phase_name() }
}

impl SynchronizationPointName for FinalizeCodePhase {
    #[inline(always)]
    unsafe fn synchronization_point_name() -> basic_string_view<i8, CharTraitsI8> {
        FinalizeCodePhase::synchronization_point_name()
    }
}

impl Run for FinalizeCodePhase {
    #[inline(always)]
    unsafe fn run(this: *mut Self, data: *mut PipelineData, temp_zone: *mut Zone) {
        FinalizeCodePhase::run(this, data, temp_zone)
    }
}
