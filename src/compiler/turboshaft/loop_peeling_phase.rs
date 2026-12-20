// Copyright 2023 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/turboshaft/loop-peeling-phase.cc, src/compiler/turboshaft/loop-peeling-phase.h

use crate::lib::string_view::string_view;
use crate::src::compiler::turboshaft::assembler::AssemblerLoopPeelingReducerMachineOptimizationReducer;
use crate::src::compiler::turboshaft::copying_phase::CopyingPhase;
use crate::src::compiler::turboshaft::loop_peeling_reducer::LoopPeelingReducerStackBottom;
use crate::src::compiler::turboshaft::phase::PipelineData;
use crate::src::compiler::turboshaft::pipelines::{PhaseName, Run, SynchronizationPointName};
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
    pub unsafe fn synchronization_point_name() -> string_view { string_view::of(c"TurboshaftLoopPeeling") }
}

rt::forward!(LoopPeelingPhase as PhaseName: phase_name() -> *const i8 = Self::phase_name);
rt::forward!(LoopPeelingPhase as SynchronizationPointName: synchronization_point_name() -> string_view = Self::synchronization_point_name);

impl LoopPeelingPhase {
    pub unsafe fn run(this: *mut Self, data: *mut PipelineData, temp_zone: *mut Zone) {
        // Note that for wasm-gc it is relevant that the MachineOptimizationReducer is
        // run prior to other phases. Any attempt to skip the loop peeling phase (e.g.
        // if no loops are present) should evaluate how to run the
        // MachineOptimizationReducer then.
        CopyingPhase::run_2::<
            AssemblerLoopPeelingReducerMachineOptimizationReducer,
            LoopPeelingReducerStackBottom,
            (),
            (),
        >(data, temp_zone);
    }
}

rt::forward!(LoopPeelingPhase as Run: run(this: *mut Self, data: *mut PipelineData, temp_zone: *mut Zone) = Self::run);
