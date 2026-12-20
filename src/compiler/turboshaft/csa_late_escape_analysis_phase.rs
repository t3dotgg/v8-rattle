// Copyright 2025 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/turboshaft/csa-late-escape-analysis-phase.cc, src/compiler/turboshaft/csa-late-escape-analysis-phase.h

use crate::lib::string_view::string_view;
use crate::src::base::template_meta_programming::list::List1;
use crate::src::compiler::turboshaft::assembler::{
    AssemblerLateEscapeAnalysisReducerValueNumberingReducer,
    AssemblerOpInterfaceLateEscapeAnalysisReducerValueNumberingReducer, EmitProjectionReducer,
};
use crate::src::compiler::turboshaft::copying_phase::CopyingPhase;
use crate::src::compiler::turboshaft::late_escape_analysis_reducer::LateEscapeAnalysisReducer;
use crate::src::compiler::turboshaft::machine_optimization_reducer::MachineOptimizationReducer;
use crate::src::compiler::turboshaft::phase::PipelineData;
use crate::src::compiler::turboshaft::pipelines::{PhaseName, Run, SynchronizationPointName};
use crate::src::compiler::turboshaft::value_numbering_reducer::ValueNumberingReducer;
use crate::src::zone::zone::Zone;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CsaLateEscapeAnalysisPhase {
    pub _empty: u8,
}

impl CsaLateEscapeAnalysisPhase {
    #[inline]
    pub unsafe fn phase_name() -> *const i8 { c"V8.TFTurboshaftCsaLateEscapeAnalysis".as_ptr() }

    #[inline]
    pub unsafe fn synchronization_point_name() -> string_view { string_view::of(c"TurboshaftCsaLateEscapeAnalysis") }
}

rt::forward!(CsaLateEscapeAnalysisPhase as PhaseName: phase_name() -> *const i8 = Self::phase_name);
rt::forward!(CsaLateEscapeAnalysisPhase as SynchronizationPointName: synchronization_point_name() -> string_view = Self::synchronization_point_name);

impl CsaLateEscapeAnalysisPhase {
    pub unsafe fn run(this: *mut Self, data: *mut PipelineData, temp_zone: *mut Zone) {
        CopyingPhase::run::<
            AssemblerLateEscapeAnalysisReducerValueNumberingReducer,
            LateEscapeAnalysisReducer<
                MachineOptimizationReducer<
                    EmitProjectionReducer<
                        ValueNumberingReducer<AssemblerOpInterfaceLateEscapeAnalysisReducerValueNumberingReducer>,
                    >,
                >,
            >,
            LateEscapeAnalysisReducer<
                MachineOptimizationReducer<
                    EmitProjectionReducer<
                        ValueNumberingReducer<AssemblerOpInterfaceLateEscapeAnalysisReducerValueNumberingReducer>,
                    >,
                >,
            >,
            (),
            AssemblerLateEscapeAnalysisReducerValueNumberingReducer,
            List1,
            AssemblerLateEscapeAnalysisReducerValueNumberingReducer,
            List1,
        >(data, temp_zone);
    }
}

rt::forward!(CsaLateEscapeAnalysisPhase as Run: run(this: *mut Self, data: *mut PipelineData, temp_zone: *mut Zone) = Self::run);
