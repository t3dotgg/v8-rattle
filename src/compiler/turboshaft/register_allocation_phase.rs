// Copyright 2024 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/turboshaft/register-allocation-phase.h

use crate::builtin_definitions::builtin;
use crate::lib::__string::char_traits::char_traits_i8;
use crate::lib::string_view::basic_string_view;
use crate::src::base::synchronization_point_support::SynchronizationPointSupport;
use crate::src::base::vector::base_VectorOf_T_256_de741;
use crate::src::codegen::optimized_compilation_info::OptimizedCompilationInfo;
use crate::src::compiler::backend::block_position::BlockPositionNumberer;
use crate::src::compiler::backend::code_generator::CodeGenerator;
use crate::src::compiler::backend::frame_elider::FrameElider;
use crate::src::compiler::backend::instruction::{InstructionSequence, RpoNumber};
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
    pub unsafe fn synchronization_point_name() -> basic_string_view<i8, char_traits_i8> {
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"TurboshaftMeetRegisterConstraints".as_ptr(),
            __size_: 33,
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn Run(this: *mut Self, data: *mut PipelineData, temp_zone: *mut Zone) {
        rt::local!(builder, ConstraintBuilder);
        ConstraintBuilder::ctor(builder, PipelineData::register_allocation_data(data));
        ConstraintBuilder::MeetRegisterConstraints(builder);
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
    pub unsafe fn synchronization_point_name() -> basic_string_view<i8, char_traits_i8> {
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"TurboshaftResolvePhis".as_ptr(),
            __size_: 21,
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn Run(this: *mut Self, data: *mut PipelineData, temp_zone: *mut Zone) {
        rt::local!(builder, ConstraintBuilder);
        ConstraintBuilder::ctor(builder, PipelineData::register_allocation_data(data));
        ConstraintBuilder::ResolvePhis(builder);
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
    pub unsafe fn synchronization_point_name() -> basic_string_view<i8, char_traits_i8> {
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"TurboshaftBuildLiveRanges".as_ptr(),
            __size_: 25,
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn Run(this: *mut Self, data: *mut PipelineData, temp_zone: *mut Zone) {
        rt::local!(builder, LiveRangeBuilder);
        LiveRangeBuilder::ctor(builder, PipelineData::register_allocation_data(data), temp_zone);
        let _builder = rt::guard(builder);
        LiveRangeBuilder::BuildLiveRanges(builder);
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
    pub unsafe fn synchronization_point_name() -> basic_string_view<i8, char_traits_i8> {
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"TurboshaftBuildLiveRangeBundles".as_ptr(),
            __size_: 31,
            _of: std::marker::PhantomData,
        }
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
    pub unsafe fn synchronization_point_name() -> basic_string_view<i8, char_traits_i8> {
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"TurboshaftAllocateGeneralRegisters".as_ptr(),
            __size_: 34,
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn Run(this: *mut Self, data: *mut PipelineData, temp_zone: *mut Zone) {
        rt::local!(allocator, LinearScanAllocator);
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
    pub unsafe fn synchronization_point_name() -> basic_string_view<i8, char_traits_i8> {
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"TurboshaftAllocateFPRegisters".as_ptr(),
            __size_: 29,
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn Run(this: *mut Self, data: *mut PipelineData, temp_zone: *mut Zone) {
        rt::local!(allocator, LinearScanAllocator);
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
    pub unsafe fn synchronization_point_name() -> basic_string_view<i8, char_traits_i8> {
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"TurboshaftAllocateSimd128Registers".as_ptr(),
            __size_: 34,
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn Run(this: *mut Self, data: *mut PipelineData, temp_zone: *mut Zone) {
        rt::local!(allocator, LinearScanAllocator);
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
    pub unsafe fn synchronization_point_name() -> basic_string_view<i8, char_traits_i8> {
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"TurboshaftAssignSpillSlots".as_ptr(),
            __size_: 26,
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn Run(this: *mut Self, data: *mut PipelineData, temp_zone: *mut Zone) {
        rt::local!(assigner, OperandAssigner);
        OperandAssigner::ctor(assigner, PipelineData::register_allocation_data(data));
        OperandAssigner::AssignSpillSlots(assigner);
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
    pub unsafe fn synchronization_point_name() -> basic_string_view<i8, char_traits_i8> {
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"TurboshaftCommitAssignment".as_ptr(),
            __size_: 26,
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn Run(this: *mut Self, data: *mut PipelineData, temp_zone: *mut Zone) {
        rt::local!(assigner, OperandAssigner);
        OperandAssigner::ctor(assigner, PipelineData::register_allocation_data(data));
        OperandAssigner::CommitAssignment(assigner);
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
    pub unsafe fn synchronization_point_name() -> basic_string_view<i8, char_traits_i8> {
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"TurboshaftPopulateReferenceMaps".as_ptr(),
            __size_: 31,
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn Run(this: *mut Self, data: *mut PipelineData, temp_zone: *mut Zone) {
        rt::local!(populator, ReferenceMapPopulator);
        ReferenceMapPopulator::ctor(populator, PipelineData::register_allocation_data(data));
        ReferenceMapPopulator::PopulateReferenceMaps(populator);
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
    pub unsafe fn synchronization_point_name() -> basic_string_view<i8, char_traits_i8> {
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"TurboshaftConnectRanges".as_ptr(),
            __size_: 23,
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn Run(this: *mut Self, data: *mut PipelineData, temp_zone: *mut Zone) {
        rt::local!(connector, LiveRangeConnector);
        LiveRangeConnector::ctor(connector, PipelineData::register_allocation_data(data));
        LiveRangeConnector::ConnectRanges(connector, temp_zone);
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
    pub unsafe fn synchronization_point_name() -> basic_string_view<i8, char_traits_i8> {
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"TurboshaftResolveControlFlow".as_ptr(),
            __size_: 28,
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn Run(this: *mut Self, data: *mut PipelineData, temp_zone: *mut Zone) {
        rt::local!(connector, LiveRangeConnector);
        LiveRangeConnector::ctor(connector, PipelineData::register_allocation_data(data));
        LiveRangeConnector::ResolveControlFlow(connector, temp_zone);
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
    pub unsafe fn synchronization_point_name() -> basic_string_view<i8, char_traits_i8> {
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"TurboshaftOptimizeMoves".as_ptr(),
            __size_: 23,
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn Run(this: *mut Self, data: *mut PipelineData, temp_zone: *mut Zone) {
        rt::local!(move_optimizer, MoveOptimizer);
        MoveOptimizer::ctor(move_optimizer, temp_zone, PipelineData::sequence(data));
        MoveOptimizer::Run(move_optimizer);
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
    pub unsafe fn synchronization_point_name() -> basic_string_view<i8, char_traits_i8> {
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"TurboshaftBlockPositioning".as_ptr(),
            __size_: 26,
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn Run(this: *mut Self, data: *mut PipelineData, temp_zone: *mut Zone) {
        let sequence = PipelineData::sequence(data);
        let mut block_position_numberer = BlockPositionNumberer::new(sequence, temp_zone);
        rt::local!(block_permutation, ZoneVector<i32>);
        BlockPositionNumberer::ComputeProfileGuidedBlockPosition(block_permutation, &raw mut block_position_numberer);
        InstructionSequence::ReorderBlocks(sequence, base_VectorOf_T_256_de741::<i32>(block_permutation));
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
    pub unsafe fn synchronization_point_name() -> basic_string_view<i8, char_traits_i8> {
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"TurboshaftFrameElision".as_ptr(),
            __size_: 22,
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn Run(this: *mut Self, data: *mut PipelineData, temp_zone: *mut Zone) {
        let is_wasm_to_js = OptimizedCompilationInfo::code_kind(PipelineData::info(data))
            == code_kind::WASM_TO_JS_FUNCTION
            || OptimizedCompilationInfo::builtin(PipelineData::info(data)) == builtin::WasmToJsWrapperCSA;
        {
            rt::local!(t_1, FrameElider);
            FrameElider::ctor(t_1, PipelineData::sequence(data), false, is_wasm_to_js);
            FrameElider::Run(t_1);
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
    pub unsafe fn synchronization_point_name() -> basic_string_view<i8, char_traits_i8> {
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"TurboshaftJumpThreading".as_ptr(),
            __size_: 23,
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn Run(this: *mut Self, data: *mut PipelineData, temp_zone: *mut Zone) {
        let mut result = ZoneVector::<RpoNumber>::new(temp_zone);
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
    pub unsafe fn synchronization_point_name() -> basic_string_view<i8, char_traits_i8> {
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"TurboshaftAssembleCode".as_ptr(),
            __size_: 22,
            _of: std::marker::PhantomData,
        }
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
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"TurboshaftAfterAssembleCode".as_ptr(),
                __size_: 27,
                _of: std::marker::PhantomData,
            },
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
    pub unsafe fn synchronization_point_name() -> basic_string_view<i8, char_traits_i8> {
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"TurboshaftFinalizeCode".as_ptr(),
            __size_: 22,
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn Run(this: *mut Self, data: *mut PipelineData, temp_zone: *mut Zone) {
        let code_generator = PipelineData::code_generator(data);
        PipelineData::set_code(data, CodeGenerator::FinalizeCode(code_generator));
    }
}
