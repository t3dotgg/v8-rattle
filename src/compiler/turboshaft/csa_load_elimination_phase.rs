// Copyright 2025 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/turboshaft/csa-load-elimination-phase.cc, src/compiler/turboshaft/csa-load-elimination-phase.h

use crate::lib::string::CharTraitsI8;
use crate::lib::string_view::basic_string_view;
use crate::src::compiler::turboshaft::block_instrumentation_phase::{PhaseName, Run, SynchronizationPointName};
use crate::src::compiler::turboshaft::copying_phase::CopyingPhase_3;
use crate::src::compiler::turboshaft::phase::PipelineData;
use crate::src::zone::zone::Zone;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CsaLoadEliminationPhase {
    pub _empty: u8,
}

impl CsaLoadEliminationPhase {
    #[inline]
    pub unsafe fn phase_name() -> *const i8 { c"V8.TFTurboshaftCsaLoadElimination".as_ptr() }

    #[inline]
    pub unsafe fn synchronization_point_name() -> basic_string_view<i8, CharTraitsI8> {
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"TurboshaftCsaLoadElimination".as_ptr(),
            __size: 28,
            _of: std::marker::PhantomData,
        }
    }
}

impl PhaseName for CsaLoadEliminationPhase {
    #[inline(always)]
    unsafe fn phase_name() -> *const i8 { CsaLoadEliminationPhase::phase_name() }
}

impl SynchronizationPointName for CsaLoadEliminationPhase {
    #[inline(always)]
    unsafe fn synchronization_point_name() -> basic_string_view<i8, CharTraitsI8> {
        CsaLoadEliminationPhase::synchronization_point_name()
    }
}

impl CsaLoadEliminationPhase {
    pub unsafe fn run(this: *mut Self, data: *mut PipelineData, temp_zone: *mut Zone) {
        CopyingPhase_3::run_late_load_elimination_reducer(data, temp_zone);
    }
}

impl Run for CsaLoadEliminationPhase {
    #[inline(always)]
    unsafe fn run(this: *mut Self, data: *mut PipelineData, temp_zone: *mut Zone) {
        CsaLoadEliminationPhase::run(this, data, temp_zone)
    }
}
