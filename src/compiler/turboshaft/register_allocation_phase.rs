// Copyright 2024 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/turboshaft/register-allocation-phase.h

use crate::builtin_definitions::builtin;
use crate::lib::string_view::string_view;
use crate::src::base::synchronization_point_support::SynchronizationPointSupport;
use crate::src::base::vector::VectorOf_IntVector_ref;
use crate::src::codegen::optimized_compilation_info::OptimizedCompilationInfo;
use crate::src::compiler::backend::block_position::BlockPositionNumberer;
use crate::src::compiler::backend::code_generator::CodeGenerator;
use crate::src::compiler::backend::frame_elider::FrameElider;
use crate::src::compiler::backend::instruction::InstructionSequence;
use crate::src::compiler::backend::jump_threading::JumpThreading;
use crate::src::compiler::backend::move_optimizer::MoveOptimizer;
use crate::src::compiler::backend::register_allocation::register_kind;
use crate::src::compiler::backend::register_allocator::{
    BundleBuilder, ConstraintBuilder, LinearScanAllocator, LiveRangeBuilder, LiveRangeConnector, OperandAssigner,
    ReferenceMapPopulator,
};
use crate::src::compiler::js_heap_broker::JSHeapBroker;
use crate::src::compiler::turboshaft::phase::PipelineData;
use crate::src::objects::code_kind::code_kind;
use crate::src::zone::zone::Zone;
use crate::src::zone::zone_containers::{IntVector, ZoneVector_RpoNumber};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MeetRegisterConstraintsPhase {
    pub _empty: u8,
}

impl MeetRegisterConstraintsPhase {
    #[inline]
    pub unsafe fn phase_name() -> *const i8 { c"V8.TFMeetRegisterConstraints".as_ptr() }

    #[inline]
    pub unsafe fn synchronization_point_name() -> string_view {
        string_view { __data_: c"TurboshaftMeetRegisterConstraints".as_ptr(), __size_: 33 }
    }

    #[inline]
    pub unsafe fn Run(this: *mut Self, data: *mut PipelineData, temp_zone: *mut Zone) {
        let mut builder = rt::room!(ConstraintBuilder);
        ConstraintBuilder::ctor(&raw mut builder, PipelineData::register_allocation_data(data));
        ConstraintBuilder::MeetRegisterConstraints(&raw mut builder);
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
    pub unsafe fn synchronization_point_name() -> string_view {
        string_view { __data_: c"TurboshaftResolvePhis".as_ptr(), __size_: 21 }
    }

    #[inline]
    pub unsafe fn Run(this: *mut Self, data: *mut PipelineData, temp_zone: *mut Zone) {
        let mut builder = rt::room!(ConstraintBuilder);
        ConstraintBuilder::ctor(&raw mut builder, PipelineData::register_allocation_data(data));
        ConstraintBuilder::ResolvePhis(&raw mut builder);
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
    pub unsafe fn synchronization_point_name() -> string_view {
        string_view { __data_: c"TurboshaftBuildLiveRanges".as_ptr(), __size_: 25 }
    }

    #[inline]
    pub unsafe fn Run(this: *mut Self, data: *mut PipelineData, temp_zone: *mut Zone) {
        let mut builder = rt::room!(LiveRangeBuilder);
        LiveRangeBuilder::ctor(&raw mut builder, PipelineData::register_allocation_data(data), temp_zone);
        let _builder = rt::guard(&raw mut builder);
        LiveRangeBuilder::BuildLiveRanges(&raw mut builder);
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
    pub unsafe fn synchronization_point_name() -> string_view {
        string_view { __data_: c"TurboshaftBuildLiveRangeBundles".as_ptr(), __size_: 31 }
    }

    #[inline]
    pub unsafe fn Run(this: *mut Self, data: *mut PipelineData, temp_zone: *mut Zone) {
        let mut builder = BundleBuilder::new(PipelineData::register_allocation_data(data));
        BundleBuilder::BuildBundles(&raw mut builder);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AllocateGeneralRegistersPhase_LinearScanAllocator {
    pub _empty: u8,
}

impl AllocateGeneralRegistersPhase_LinearScanAllocator {
    #[inline]
    pub unsafe fn phase_name() -> *const i8 { c"V8.TFAllocateGeneralRegisters".as_ptr() }

    #[inline]
    pub unsafe fn synchronization_point_name() -> string_view {
        string_view { __data_: c"TurboshaftAllocateGeneralRegisters".as_ptr(), __size_: 34 }
    }

    #[inline]
    pub unsafe fn Run(this: *mut Self, data: *mut PipelineData, temp_zone: *mut Zone) {
        rt::large!(allocator, LinearScanAllocator);
        LinearScanAllocator::ctor(
            allocator,
            PipelineData::register_allocation_data(data),
            register_kind::kGeneral,
            temp_zone,
        );
        let _allocator = rt::guard(allocator);
        LinearScanAllocator::AllocateRegisters(allocator);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AllocateFPRegistersPhase_LinearScanAllocator {
    pub _empty: u8,
}

impl AllocateFPRegistersPhase_LinearScanAllocator {
    #[inline]
    pub unsafe fn phase_name() -> *const i8 { c"V8.TFAllocateFPRegisters".as_ptr() }

    #[inline]
    pub unsafe fn synchronization_point_name() -> string_view {
        string_view { __data_: c"TurboshaftAllocateFPRegisters".as_ptr(), __size_: 29 }
    }

    #[inline]
    pub unsafe fn Run(this: *mut Self, data: *mut PipelineData, temp_zone: *mut Zone) {
        rt::large!(allocator, LinearScanAllocator);
        LinearScanAllocator::ctor(
            allocator,
            PipelineData::register_allocation_data(data),
            register_kind::kDouble,
            temp_zone,
        );
        let _allocator = rt::guard(allocator);
        LinearScanAllocator::AllocateRegisters(allocator);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AllocateSimd128RegistersPhase_LinearScanAllocator {
    pub _empty: u8,
}

impl AllocateSimd128RegistersPhase_LinearScanAllocator {
    #[inline]
    pub unsafe fn phase_name() -> *const i8 { c"V8.TFAllocateSimd128Registers".as_ptr() }

    #[inline]
    pub unsafe fn synchronization_point_name() -> string_view {
        string_view { __data_: c"TurboshaftAllocateSimd128Registers".as_ptr(), __size_: 34 }
    }

    #[inline]
    pub unsafe fn Run(this: *mut Self, data: *mut PipelineData, temp_zone: *mut Zone) {
        rt::large!(allocator, LinearScanAllocator);
        LinearScanAllocator::ctor(
            allocator,
            PipelineData::register_allocation_data(data),
            register_kind::kSimd128,
            temp_zone,
        );
        let _allocator = rt::guard(allocator);
        LinearScanAllocator::AllocateRegisters(allocator);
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
    pub unsafe fn synchronization_point_name() -> string_view {
        string_view { __data_: c"TurboshaftAssignSpillSlots".as_ptr(), __size_: 26 }
    }

    #[inline]
    pub unsafe fn Run(this: *mut Self, data: *mut PipelineData, temp_zone: *mut Zone) {
        let mut assigner = rt::room!(OperandAssigner);
        OperandAssigner::ctor(&raw mut assigner, PipelineData::register_allocation_data(data));
        OperandAssigner::AssignSpillSlots(&raw mut assigner);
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
    pub unsafe fn synchronization_point_name() -> string_view {
        string_view { __data_: c"TurboshaftCommitAssignment".as_ptr(), __size_: 26 }
    }

    #[inline]
    pub unsafe fn Run(this: *mut Self, data: *mut PipelineData, temp_zone: *mut Zone) {
        let mut assigner = rt::room!(OperandAssigner);
        OperandAssigner::ctor(&raw mut assigner, PipelineData::register_allocation_data(data));
        OperandAssigner::CommitAssignment(&raw mut assigner);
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
    pub unsafe fn synchronization_point_name() -> string_view {
        string_view { __data_: c"TurboshaftPopulateReferenceMaps".as_ptr(), __size_: 31 }
    }

    #[inline]
    pub unsafe fn Run(this: *mut Self, data: *mut PipelineData, temp_zone: *mut Zone) {
        let mut populator = rt::room!(ReferenceMapPopulator);
        ReferenceMapPopulator::ctor(&raw mut populator, PipelineData::register_allocation_data(data));
        ReferenceMapPopulator::PopulateReferenceMaps(&raw mut populator);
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
    pub unsafe fn synchronization_point_name() -> string_view {
        string_view { __data_: c"TurboshaftConnectRanges".as_ptr(), __size_: 23 }
    }

    #[inline]
    pub unsafe fn Run(this: *mut Self, data: *mut PipelineData, temp_zone: *mut Zone) {
        let mut connector = rt::room!(LiveRangeConnector);
        LiveRangeConnector::ctor(&raw mut connector, PipelineData::register_allocation_data(data));
        LiveRangeConnector::ConnectRanges(&raw mut connector, temp_zone);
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
    pub unsafe fn synchronization_point_name() -> string_view {
        string_view { __data_: c"TurboshaftResolveControlFlow".as_ptr(), __size_: 28 }
    }

    #[inline]
    pub unsafe fn Run(this: *mut Self, data: *mut PipelineData, temp_zone: *mut Zone) {
        let mut connector = rt::room!(LiveRangeConnector);
        LiveRangeConnector::ctor(&raw mut connector, PipelineData::register_allocation_data(data));
        LiveRangeConnector::ResolveControlFlow(&raw mut connector, temp_zone);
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
    pub unsafe fn synchronization_point_name() -> string_view {
        string_view { __data_: c"TurboshaftOptimizeMoves".as_ptr(), __size_: 23 }
    }

    #[inline]
    pub unsafe fn Run(this: *mut Self, data: *mut PipelineData, temp_zone: *mut Zone) {
        let mut move_optimizer = rt::room!(MoveOptimizer);
        MoveOptimizer::ctor(&raw mut move_optimizer, temp_zone, PipelineData::sequence(data));
        MoveOptimizer::Run(&raw mut move_optimizer);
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
    pub unsafe fn synchronization_point_name() -> string_view {
        string_view { __data_: c"TurboshaftBlockPositioning".as_ptr(), __size_: 26 }
    }

    #[inline]
    pub unsafe fn Run(this: *mut Self, data: *mut PipelineData, temp_zone: *mut Zone) {
        let sequence = PipelineData::sequence(data);
        let mut block_position_numberer = BlockPositionNumberer::new(sequence, temp_zone);
        let mut block_permutation = rt::room!(IntVector);
        BlockPositionNumberer::ComputeProfileGuidedBlockPosition(
            &raw mut block_permutation,
            &raw mut block_position_numberer,
        );
        InstructionSequence::ReorderBlocks(sequence, VectorOf_IntVector_ref(&raw mut block_permutation));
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
    pub unsafe fn synchronization_point_name() -> string_view {
        string_view { __data_: c"TurboshaftFrameElision".as_ptr(), __size_: 22 }
    }

    #[inline]
    pub unsafe fn Run(this: *mut Self, data: *mut PipelineData, temp_zone: *mut Zone) {
        let is_wasm_to_js: bool = OptimizedCompilationInfo::code_kind(PipelineData::info(data))
            == code_kind::WASM_TO_JS_FUNCTION
            || OptimizedCompilationInfo::builtin(PipelineData::info(data)) == builtin::WasmToJsWrapperCSA;
        {
            let mut t_1 = rt::room!(FrameElider);
            FrameElider::ctor(&raw mut t_1, PipelineData::sequence(data), false, is_wasm_to_js);
            FrameElider::Run(&raw mut t_1);
        }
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
    pub unsafe fn synchronization_point_name() -> string_view {
        string_view { __data_: c"TurboshaftJumpThreading".as_ptr(), __size_: 23 }
    }

    #[inline]
    pub unsafe fn Run(this: *mut Self, data: *mut PipelineData, temp_zone: *mut Zone) {
        let mut result = ZoneVector_RpoNumber::new(temp_zone);
        if JumpThreading::ComputeForwarding(temp_zone, &raw mut result, PipelineData::sequence(data)) {
            JumpThreading::ApplyForwarding(temp_zone, &raw const result, PipelineData::sequence(data));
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
    pub unsafe fn phase_name() -> *const i8 { c"V8.TFAssembleCode".as_ptr() }

    #[inline]
    pub unsafe fn synchronization_point_name() -> string_view {
        string_view { __data_: c"TurboshaftAssembleCode".as_ptr(), __size_: 22 }
    }

    #[inline]
    pub unsafe fn Run(this: *mut Self, data: *mut PipelineData, temp_zone: *mut Zone) {
        let code_generator = PipelineData::code_generator(data);
        CodeGenerator::AssembleCode(code_generator);
        if !PipelineData::broker(data).is_null() {
            CodeGenerator::PrepareCodeOnBackground(
                code_generator,
                JSHeapBroker::local_isolate(PipelineData::broker(data)),
            );
        }
        SynchronizationPointSupport::BlockIfRequested(
            SynchronizationPointSupport::Get(),
            string_view { __data_: c"TurboshaftAfterAssembleCode".as_ptr(), __size_: 27 },
        );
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
    pub unsafe fn synchronization_point_name() -> string_view {
        string_view { __data_: c"TurboshaftFinalizeCode".as_ptr(), __size_: 22 }
    }

    #[inline]
    pub unsafe fn Run(this: *mut Self, data: *mut PipelineData, temp_zone: *mut Zone) {
        let code_generator = PipelineData::code_generator(data);
        PipelineData::set_code(data, CodeGenerator::FinalizeCode(code_generator));
    }
}
