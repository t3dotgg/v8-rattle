// Copyright 2025 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/turboshaft/csa-early-machine-optimization-phase.cc, src/compiler/turboshaft/csa-early-machine-optimization-phase.h

use crate::lib::string::CharTraitsI8;
use crate::lib::string_view::basic_string_view;
use crate::src::compiler::turboshaft::block_instrumentation_phase::{PhaseName, Run, SynchronizationPointName};
use crate::src::compiler::turboshaft::copying_phase::CopyingPhase_4;
use crate::src::compiler::turboshaft::phase::PipelineData;
use crate::src::zone::zone::Zone;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CsaEarlyMachineOptimizationPhase {
    pub _empty: u8,
}

impl CsaEarlyMachineOptimizationPhase {
    #[inline]
    pub unsafe fn phase_name() -> *const i8 { c"V8.TFTurboshaftCsaEarlyMachineOptimization".as_ptr() }

    #[inline]
    pub unsafe fn synchronization_point_name() -> basic_string_view<i8, CharTraitsI8> {
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"TurboshaftCsaEarlyMachineOptimization".as_ptr(),
            __size: 37,
            _of: std::marker::PhantomData,
        }
    }
}

impl PhaseName for CsaEarlyMachineOptimizationPhase {
    #[inline(always)]
    unsafe fn phase_name() -> *const i8 { CsaEarlyMachineOptimizationPhase::phase_name() }
}

impl SynchronizationPointName for CsaEarlyMachineOptimizationPhase {
    #[inline(always)]
    unsafe fn synchronization_point_name() -> basic_string_view<i8, CharTraitsI8> {
        CsaEarlyMachineOptimizationPhase::synchronization_point_name()
    }
}

impl CsaEarlyMachineOptimizationPhase {
    pub unsafe fn run(this: *mut Self, data: *mut PipelineData, temp_zone: *mut Zone) {
        CopyingPhase_4::run_machine_optimization_reducer(data, temp_zone);
    }
}

impl Run for CsaEarlyMachineOptimizationPhase {
    #[inline(always)]
    unsafe fn run(this: *mut Self, data: *mut PipelineData, temp_zone: *mut Zone) {
        CsaEarlyMachineOptimizationPhase::run(this, data, temp_zone)
    }
}
