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
use crate::src::compiler::turboshaft::pipelines::{PhaseName, Run, SynchronizationPointName};
use crate::src::zone::zone::Zone;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoopOptimizationPhase {
    pub _empty: u8,
}

impl LoopOptimizationPhase {
    #[inline]
    pub unsafe fn phase_name() -> *const i8 { c"V8.TFTurboshaftLoopOptimization".as_ptr() }

    #[inline]
    pub unsafe fn synchronization_point_name() -> string_view { string_view::of(c"TurboshaftLoopOptimization") }
}

rt::forward!(LoopOptimizationPhase as PhaseName: phase_name() -> *const i8 = Self::phase_name);
rt::forward!(LoopOptimizationPhase as SynchronizationPointName: synchronization_point_name() -> string_view = Self::synchronization_point_name);

impl LoopOptimizationPhase {
    pub unsafe fn run(this: *mut Self, data: *mut PipelineData, temp_zone: *mut Zone) {
        rt::object!(scope = UnparkedScopeIfNeeded::construct(PipelineData::broker(data), true));
        CopyingPhase2::run::<AssemblerLoopOptimizationReducer, LoopOptimizationReducer, (), (), (), ()>(
            data, temp_zone,
        );
    }
}

rt::forward!(LoopOptimizationPhase as Run: run(this: *mut Self, data: *mut PipelineData, temp_zone: *mut Zone) = Self::run);
