// Copyright 2023 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/turboshaft/memory-optimization-phase.cc, src/compiler/turboshaft/memory-optimization-phase.h

use crate::lib::string::CharTraitsI8;
use crate::lib::string_view::basic_string_view;
use crate::src::compiler::js_heap_broker::UnparkedScopeIfNeeded;
use crate::src::compiler::turboshaft::block_instrumentation_phase::{PhaseName, Run, SynchronizationPointName};
use crate::src::compiler::turboshaft::copying_phase::CopyingPhaseValueNumberingReducer;
use crate::src::compiler::turboshaft::phase::PipelineData;
use crate::src::flags::flags::FlagValues;
use crate::src::zone::zone::Zone;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MemoryOptimizationPhase {
    pub _empty: u8,
}

impl MemoryOptimizationPhase {
    #[inline]
    pub unsafe fn phase_name() -> *const i8 { c"V8.TFTurboshaftMemoryOptimization".as_ptr() }

    #[inline]
    pub unsafe fn synchronization_point_name() -> basic_string_view<i8, CharTraitsI8> {
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"TurboshaftMemoryOptimization".as_ptr(),
            __size: 28,
            _of: std::marker::PhantomData,
        }
    }
}

impl PhaseName for MemoryOptimizationPhase {
    #[inline(always)]
    unsafe fn phase_name() -> *const i8 { MemoryOptimizationPhase::phase_name() }
}

impl SynchronizationPointName for MemoryOptimizationPhase {
    #[inline(always)]
    unsafe fn synchronization_point_name() -> basic_string_view<i8, CharTraitsI8> {
        MemoryOptimizationPhase::synchronization_point_name()
    }
}

impl MemoryOptimizationPhase {
    pub unsafe fn run(this: *mut Self, data: *mut PipelineData, temp_zone: *mut Zone) {
        rt::object!(
            scope = UnparkedScopeIfNeeded::construct(
                PipelineData::broker(data),
                FlagValues::TURBOSHAFT_TRACE_REDUCTION.to_bool()
            )
        );
        CopyingPhaseValueNumberingReducer::run_if_else_cascade_to_switch_reducer(data, temp_zone);
    }
}

impl Run for MemoryOptimizationPhase {
    #[inline(always)]
    unsafe fn run(this: *mut Self, data: *mut PipelineData, temp_zone: *mut Zone) {
        MemoryOptimizationPhase::run(this, data, temp_zone)
    }
}
