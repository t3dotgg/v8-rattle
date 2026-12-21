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
use crate::src::zone::zone::Zone;
use rt::{Place as _, Ptr, Text as _};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoopPeelingPhase {
    pub _empty: u8,
}

impl LoopPeelingPhase {
    #[inline]
    pub unsafe fn phase_name() -> Ptr<i8> { c"V8.TFTurboshaftLoopPeeling".p() }

    #[inline]
    pub unsafe fn synchronization_point_name() -> string_view { string_view::of(c"TurboshaftLoopPeeling") }

    pub unsafe fn run(&self, data: Ptr<PipelineData>, temp_zone: Ptr<Zone>) {
        // Note that for wasm-gc it is relevant that the MachineOptimizationReducer is
        // run prior to other phases. Any attempt to skip the loop peeling phase (e.g.
        // if no loops are present) should evaluate how to run the
        // MachineOptimizationReducer then.
        CopyingPhase::run::<AssemblerLoopPeelingReducerMachineOptimizationReducer, LoopPeelingReducerStackBottom>(
            data, temp_zone,
        );
    }
}
