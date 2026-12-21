// Copyright 2026 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/turboshaft/loop-optimization-phase.cc, src/compiler/turboshaft/loop-optimization-phase.h

use crate::lib::string_view::string_view;
use crate::src::compiler::js_heap_broker::UnparkedScopeIfNeeded;
use crate::src::compiler::turboshaft::assembler::AssemblerLoopOptimizationReducer;
use crate::src::compiler::turboshaft::copying_phase::CopyingPhase2;
use crate::src::compiler::turboshaft::loop_optimization_reducer::LoopOptimizationReducer;
use crate::src::compiler::turboshaft::phase::PipelineData;
use crate::src::zone::zone::Zone;
use rt::{Place as _, Ptr, Text as _};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoopOptimizationPhase {
    pub _empty: u8,
}

impl LoopOptimizationPhase {
    #[inline]
    pub unsafe fn phase_name() -> Ptr<i8> { c"V8.TFTurboshaftLoopOptimization".p() }

    #[inline]
    pub unsafe fn synchronization_point_name() -> string_view { string_view::of(c"TurboshaftLoopOptimization") }

    pub unsafe fn run(&self, data: Ptr<PipelineData>, temp_zone: Ptr<Zone>) {
        rt::object!(scope = UnparkedScopeIfNeeded::construct(data.broker(), true));
        CopyingPhase2::run::<AssemblerLoopOptimizationReducer, LoopOptimizationReducer>(data, temp_zone);
    }
}
