// Copyright 2025 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/turboshaft/csa-early-machine-optimization-phase.cc, src/compiler/turboshaft/csa-early-machine-optimization-phase.h

use crate::lib::string_view::string_view;
use crate::src::compiler::turboshaft::assembler::{
    AssemblerMachineOptimizationReducerValueNumberingReducer,
    AssemblerOpInterfaceMachineOptimizationReducerValueNumberingReducer, EmitProjectionReducer,
};
use crate::src::compiler::turboshaft::copying_phase::CopyingPhase2;
use crate::src::compiler::turboshaft::machine_optimization_reducer::MachineOptimizationReducer;
use crate::src::compiler::turboshaft::phase::PipelineData;
use crate::src::compiler::turboshaft::value_numbering_reducer::ValueNumberingReducer;
use crate::src::zone::zone::Zone;
use rt::{Place as _, Ptr, Text as _};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CsaEarlyMachineOptimizationPhase {
    pub _empty: u8,
}

impl CsaEarlyMachineOptimizationPhase {
    #[inline]
    pub unsafe fn phase_name() -> Ptr<i8> { c"V8.TFTurboshaftCsaEarlyMachineOptimization".p() }

    #[inline]
    pub unsafe fn synchronization_point_name() -> string_view {
        string_view::of(c"TurboshaftCsaEarlyMachineOptimization")
    }

    pub unsafe fn run(&self, data: Ptr<PipelineData>, temp_zone: Ptr<Zone>) {
        CopyingPhase2::run::<
            AssemblerMachineOptimizationReducerValueNumberingReducer,
            MachineOptimizationReducer<
                EmitProjectionReducer<
                    ValueNumberingReducer<AssemblerOpInterfaceMachineOptimizationReducerValueNumberingReducer>,
                >,
            >,
        >(data, temp_zone);
    }
}
