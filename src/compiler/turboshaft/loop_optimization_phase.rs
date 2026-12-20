// Copyright 2026 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/turboshaft/loop-optimization-phase.cc, src/compiler/turboshaft/loop-optimization-phase.h

use crate::lib::string::CharTraitsI8;
use crate::lib::string_view::basic_string_view;
use crate::src::compiler::js_heap_broker::UnparkedScopeIfNeeded;
use crate::src::compiler::turboshaft::block_instrumentation_phase::{PhaseName, Run, SynchronizationPointName};
use crate::src::compiler::turboshaft::copying_phase::CopyingPhase_4;
use crate::src::compiler::turboshaft::phase::PipelineData;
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
    pub unsafe fn synchronization_point_name() -> basic_string_view<i8, CharTraitsI8> {
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"TurboshaftLoopOptimization".as_ptr(),
            __size: 26,
            _of: std::marker::PhantomData,
        }
    }
}

impl PhaseName for LoopOptimizationPhase {
    #[inline(always)]
    unsafe fn phase_name() -> *const i8 { LoopOptimizationPhase::phase_name() }
}

impl SynchronizationPointName for LoopOptimizationPhase {
    #[inline(always)]
    unsafe fn synchronization_point_name() -> basic_string_view<i8, CharTraitsI8> {
        LoopOptimizationPhase::synchronization_point_name()
    }
}

impl LoopOptimizationPhase {
    pub unsafe fn run(this: *mut Self, data: *mut PipelineData, temp_zone: *mut Zone) {
        rt::object!(scope = UnparkedScopeIfNeeded::construct(PipelineData::broker(data), true));
        CopyingPhase_4::run_loop_optimization_reducer(data, temp_zone);
    }
}

impl Run for LoopOptimizationPhase {
    #[inline(always)]
    unsafe fn run(this: *mut Self, data: *mut PipelineData, temp_zone: *mut Zone) {
        LoopOptimizationPhase::run(this, data, temp_zone)
    }
}
