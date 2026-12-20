// Copyright 2025 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/turboshaft/csa-load-elimination-phase.cc, src/compiler/turboshaft/csa-load-elimination-phase.h

use crate::lib::__string::char_traits::char_traits_i8;
use crate::lib::string_view::basic_string_view;
use crate::src::compiler::turboshaft::copying_phase::turboshaft_CopyingPhase_b9965;
use crate::src::compiler::turboshaft::phase::PipelineData;
use crate::src::zone::zone::Zone;

impl CsaLoadEliminationPhase {
    pub unsafe fn Run(this: *mut Self, data: *mut PipelineData, temp_zone: *mut Zone) {
        turboshaft_CopyingPhase_b9965::turboshaft_Run_PipelineData_ptr_Zone_ptr_b2409(data, temp_zone);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CsaLoadEliminationPhase {
    pub _empty: u8,
}

impl CsaLoadEliminationPhase {
    #[inline]
    pub unsafe fn phase_name() -> *const i8 { c"V8.TFTurboshaftCsaLoadElimination".as_ptr() }

    #[inline]
    pub unsafe fn synchronization_point_name() -> basic_string_view<i8, char_traits_i8> {
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"TurboshaftCsaLoadElimination".as_ptr(),
            __size_: 28,
            _of: std::marker::PhantomData,
        }
    }
}
