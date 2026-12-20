// Copyright 2023 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/turboshaft/load-elimination-phase.cc, src/compiler/turboshaft/load-elimination-phase.h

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
pub struct LoadEliminationPhase {
    pub _empty: u8,
}

impl LoadEliminationPhase {
    #[inline]
    pub unsafe fn phase_name() -> *const i8 { c"V8.TFTurboshaftLoadElimination".as_ptr() }

    #[inline]
    pub unsafe fn synchronization_point_name() -> basic_string_view<i8, CharTraitsI8> {
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"TurboshaftLoadElimination".as_ptr(),
            __size: 25,
            _of: std::marker::PhantomData,
        }
    }
}

impl PhaseName for LoadEliminationPhase {
    #[inline(always)]
    unsafe fn phase_name() -> *const i8 { LoadEliminationPhase::phase_name() }
}

impl SynchronizationPointName for LoadEliminationPhase {
    #[inline(always)]
    unsafe fn synchronization_point_name() -> basic_string_view<i8, CharTraitsI8> {
        LoadEliminationPhase::synchronization_point_name()
    }
}

impl LoadEliminationPhase {
    pub unsafe fn run(this: *mut Self, data: *mut PipelineData, temp_zone: *mut Zone) {
        rt::object!(
            unparked_scope = UnparkedScopeIfNeeded::construct(
                PipelineData::broker(data),
                FlagValues::TURBOSHAFT_TRACE_LOAD_ELIMINATION.to_bool()
            )
        );
        CopyingPhaseValueNumberingReducer::run_loop_stack_check_elision_reducer(data, temp_zone);
    }
}

impl Run for LoadEliminationPhase {
    #[inline(always)]
    unsafe fn run(this: *mut Self, data: *mut PipelineData, temp_zone: *mut Zone) {
        LoadEliminationPhase::run(this, data, temp_zone)
    }
}
