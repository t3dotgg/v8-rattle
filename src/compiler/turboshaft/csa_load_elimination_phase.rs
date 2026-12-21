// Copyright 2025 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/turboshaft/csa-load-elimination-phase.cc, src/compiler/turboshaft/csa-load-elimination-phase.h

use crate::lib::string_view::string_view;
use crate::src::compiler::turboshaft::assembler::{
    AssemblerLateLoadEliminationReducerMachineOptimizationReducer,
    AssemblerOpInterfaceLateLoadEliminationReducerMachineOptimizationReducer, EmitProjectionReducer,
};
use crate::src::compiler::turboshaft::copying_phase::CopyingPhase;
use crate::src::compiler::turboshaft::late_load_elimination_reducer::LateLoadEliminationReducerMachineOptimizationReducer;
use crate::src::compiler::turboshaft::phase::PipelineData;
use crate::src::compiler::turboshaft::value_numbering_reducer::ValueNumberingReducer;
use crate::src::zone::zone::Zone;
use rt::{Place as _, Ptr, Text as _};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CsaLoadEliminationPhase {
    pub _empty: u8,
}

impl CsaLoadEliminationPhase {
    #[inline]
    pub unsafe fn phase_name() -> Ptr<i8> { c"V8.TFTurboshaftCsaLoadElimination".p() }

    #[inline]
    pub unsafe fn synchronization_point_name() -> string_view { string_view::of(c"TurboshaftCsaLoadElimination") }

    pub unsafe fn run(&self, data: Ptr<PipelineData>, temp_zone: Ptr<Zone>) {
        CopyingPhase::run::<
            AssemblerLateLoadEliminationReducerMachineOptimizationReducer,
            LateLoadEliminationReducerMachineOptimizationReducer<
                EmitProjectionReducer<
                    ValueNumberingReducer<AssemblerOpInterfaceLateLoadEliminationReducerMachineOptimizationReducer>,
                >,
            >,
        >(data, temp_zone);
    }
}
