// Copyright 2025 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/turboshaft/csa-late-escape-analysis-phase.cc, src/compiler/turboshaft/csa-late-escape-analysis-phase.h

use crate::lib::string_view::string_view;
use crate::src::compiler::turboshaft::assembler::{
    AssemblerLateEscapeAnalysisReducerValueNumberingReducer,
    AssemblerOpInterfaceLateEscapeAnalysisReducerValueNumberingReducer, EmitProjectionReducer,
};
use crate::src::compiler::turboshaft::copying_phase::CopyingPhase;
use crate::src::compiler::turboshaft::late_escape_analysis_reducer::LateEscapeAnalysisReducer;
use crate::src::compiler::turboshaft::machine_optimization_reducer::MachineOptimizationReducer;
use crate::src::compiler::turboshaft::phase::PipelineData;
use crate::src::compiler::turboshaft::value_numbering_reducer::ValueNumberingReducer;
use crate::src::zone::zone::Zone;
use rt::{Place as _, Ptr, Text as _};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CsaLateEscapeAnalysisPhase {
    pub _empty: u8,
}

impl CsaLateEscapeAnalysisPhase {
    #[inline]
    pub unsafe fn phase_name() -> Ptr<i8> { c"V8.TFTurboshaftCsaLateEscapeAnalysis".p() }

    #[inline]
    pub unsafe fn synchronization_point_name() -> string_view { string_view::of(c"TurboshaftCsaLateEscapeAnalysis") }

    pub unsafe fn run(&self, data: Ptr<PipelineData>, temp_zone: Ptr<Zone>) {
        CopyingPhase::run::<
            AssemblerLateEscapeAnalysisReducerValueNumberingReducer,
            LateEscapeAnalysisReducer<
                MachineOptimizationReducer<
                    EmitProjectionReducer<
                        ValueNumberingReducer<AssemblerOpInterfaceLateEscapeAnalysisReducerValueNumberingReducer>,
                    >,
                >,
            >,
        >(data, temp_zone);
    }
}
