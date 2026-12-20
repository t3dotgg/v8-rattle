// Copyright 2025 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/turboshaft/csa-late-escape-analysis-phase.cc, src/compiler/turboshaft/csa-late-escape-analysis-phase.h

use crate::lib::string_view::string_view;
use crate::src::compiler::turboshaft::copying_phase::CopyingPhase_241e;
use crate::src::compiler::turboshaft::phase::PipelineData;
use crate::src::zone::zone::Zone;

impl CsaLateEscapeAnalysisPhase {
    pub unsafe fn Run(this: *mut Self, data: *mut PipelineData, temp_zone: *mut Zone) {
        CopyingPhase_241e::Run(data, temp_zone);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CsaLateEscapeAnalysisPhase {
    pub _empty: u8,
}

impl CsaLateEscapeAnalysisPhase {
    #[inline]
    pub unsafe fn phase_name() -> *const i8 { c"V8.TFTurboshaftCsaLateEscapeAnalysis".as_ptr() }

    #[inline]
    pub unsafe fn synchronization_point_name() -> string_view {
        string_view { __data_: c"TurboshaftCsaLateEscapeAnalysis".as_ptr(), __size_: 31 }
    }
}
