// Copyright 2023 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/turboshaft/loop-peeling-phase.cc, src/compiler/turboshaft/loop-peeling-phase.h

use crate::lib::string::CharTraitsI8;
use crate::lib::string_view::basic_string_view;
use crate::src::compiler::turboshaft::block_instrumentation_phase::{PhaseName, Run, SynchronizationPointName};
use crate::src::compiler::turboshaft::copying_phase::CopyingPhase_3;
use crate::src::compiler::turboshaft::phase::PipelineData;
use crate::src::zone::zone::Zone;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoopPeelingPhase {
    pub _empty: u8,
}

impl LoopPeelingPhase {
    #[inline]
    pub unsafe fn phase_name() -> *const i8 { c"V8.TFTurboshaftLoopPeeling".as_ptr() }

    #[inline]
    pub unsafe fn synchronization_point_name() -> basic_string_view<i8, CharTraitsI8> {
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"TurboshaftLoopPeeling".as_ptr(),
            __size: 21,
            _of: std::marker::PhantomData,
        }
    }
}

impl PhaseName for LoopPeelingPhase {
    #[inline(always)]
    unsafe fn phase_name() -> *const i8 { LoopPeelingPhase::phase_name() }
}

impl SynchronizationPointName for LoopPeelingPhase {
    #[inline(always)]
    unsafe fn synchronization_point_name() -> basic_string_view<i8, CharTraitsI8> {
        LoopPeelingPhase::synchronization_point_name()
    }
}

impl LoopPeelingPhase {
    pub unsafe fn run(this: *mut Self, data: *mut PipelineData, temp_zone: *mut Zone) {
        // Note that for wasm-gc it is relevant that the MachineOptimizationReducer is
        // run prior to other phases. Any attempt to skip the loop peeling phase (e.g.
        // if no loops are present) should evaluate how to run the
        // MachineOptimizationReducer then.
        CopyingPhase_3::run_loop_peeling_reducer(data, temp_zone);
    }
}

impl Run for LoopPeelingPhase {
    #[inline(always)]
    unsafe fn run(this: *mut Self, data: *mut PipelineData, temp_zone: *mut Zone) {
        LoopPeelingPhase::run(this, data, temp_zone)
    }
}
