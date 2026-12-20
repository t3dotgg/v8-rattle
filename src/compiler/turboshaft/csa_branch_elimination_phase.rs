// Copyright 2025 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/turboshaft/csa-branch-elimination-phase.cc, src/compiler/turboshaft/csa-branch-elimination-phase.h

use crate::lib::string::CharTraitsI8;
use crate::lib::string_view::basic_string_view;
use crate::src::compiler::turboshaft::block_instrumentation_phase::{PhaseName, Run, SynchronizationPointName};
use crate::src::compiler::turboshaft::copying_phase::CopyingPhase_3;
use crate::src::compiler::turboshaft::phase::PipelineData;
use crate::src::zone::zone::Zone;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CsaBranchEliminationPhase {
    pub _empty: u8,
}

impl CsaBranchEliminationPhase {
    #[inline]
    pub unsafe fn phase_name() -> *const i8 { c"V8.TFTurboshaftCsaBranchElimination".as_ptr() }

    #[inline]
    pub unsafe fn synchronization_point_name() -> basic_string_view<i8, CharTraitsI8> {
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"TurboshaftCsaBranchElimination".as_ptr(),
            __size: 30,
            _of: std::marker::PhantomData,
        }
    }
}

impl PhaseName for CsaBranchEliminationPhase {
    #[inline(always)]
    unsafe fn phase_name() -> *const i8 { CsaBranchEliminationPhase::phase_name() }
}

impl SynchronizationPointName for CsaBranchEliminationPhase {
    #[inline(always)]
    unsafe fn synchronization_point_name() -> basic_string_view<i8, CharTraitsI8> {
        CsaBranchEliminationPhase::synchronization_point_name()
    }
}

impl CsaBranchEliminationPhase {
    pub unsafe fn run(this: *mut Self, data: *mut PipelineData, temp_zone: *mut Zone) {
        CopyingPhase_3::run_machine_optimization_reducer_branch_elimination_reducer(data, temp_zone);
    }
}

impl Run for CsaBranchEliminationPhase {
    #[inline(always)]
    unsafe fn run(this: *mut Self, data: *mut PipelineData, temp_zone: *mut Zone) {
        CsaBranchEliminationPhase::run(this, data, temp_zone)
    }
}
