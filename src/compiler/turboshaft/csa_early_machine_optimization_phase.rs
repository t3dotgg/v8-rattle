// Copyright 2025 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/turboshaft/csa-early-machine-optimization-phase.cc, src/compiler/turboshaft/csa-early-machine-optimization-phase.h

use crate::lib::string_view::string_view;
use crate::src::base::template_meta_programming::list::List1ReducerBase;
use crate::src::compiler::turboshaft::assembler::{
    AssemblerMachineOptimizationReducerValueNumberingReducer,
    AssemblerOpInterfaceMachineOptimizationReducerValueNumberingReducer, EmitProjectionReducer,
};
use crate::src::compiler::turboshaft::copying_phase::CopyingPhase2;
use crate::src::compiler::turboshaft::machine_optimization_reducer::MachineOptimizationReducer;
use crate::src::compiler::turboshaft::phase::PipelineData;
use crate::src::compiler::turboshaft::pipelines::{PhaseName, Run, SynchronizationPointName};
use crate::src::compiler::turboshaft::value_numbering_reducer::ValueNumberingReducer;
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
    pub unsafe fn synchronization_point_name() -> string_view {
        string_view::of(c"TurboshaftCsaEarlyMachineOptimization")
    }
}

rt::forward!(CsaEarlyMachineOptimizationPhase as PhaseName: phase_name() -> *const i8 = Self::phase_name);
rt::forward!(CsaEarlyMachineOptimizationPhase as SynchronizationPointName: synchronization_point_name() -> string_view = Self::synchronization_point_name);

impl CsaEarlyMachineOptimizationPhase {
    pub unsafe fn run(this: *mut Self, data: *mut PipelineData, temp_zone: *mut Zone) {
        CopyingPhase2::run::<
            AssemblerMachineOptimizationReducerValueNumberingReducer,
            MachineOptimizationReducer<
                EmitProjectionReducer<
                    ValueNumberingReducer<AssemblerOpInterfaceMachineOptimizationReducerValueNumberingReducer>,
                >,
            >,
            (),
            (),
            AssemblerMachineOptimizationReducerValueNumberingReducer,
            List1ReducerBase,
        >(data, temp_zone);
    }
}

rt::forward!(CsaEarlyMachineOptimizationPhase as Run: run(this: *mut Self, data: *mut PipelineData, temp_zone: *mut Zone) = Self::run);
