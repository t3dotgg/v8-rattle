// Copyright 2024 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/turboshaft/block-instrumentation-phase.cc, src/compiler/turboshaft/block-instrumentation-phase.h

use crate::lib::__string::char_traits::char_traits_i8;
use crate::lib::string_view::basic_string_view;
use crate::src::compiler::turboshaft::copying_phase::turboshaft_CopyingPhase_b9965;
use crate::src::compiler::turboshaft::phase::PipelineData;
use crate::src::zone::zone::Zone;

impl BlockInstrumentationPhase {
    pub unsafe fn Run(this: *mut Self, data: *mut PipelineData, temp_zone: *mut Zone) {
        // BlockInstrumentationReducer introduces loads & stores that are not
        // normalized. We thus always add LoadStoreSimplificationReducer to the stack
        // to make sure that those loads & stores get normalized.
        turboshaft_CopyingPhase_b9965::turboshaft_Run_PipelineData_ptr_Zone_ptr_433b9(data, temp_zone);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BlockInstrumentationPhase {
    pub _empty: u8,
}

impl BlockInstrumentationPhase {
    #[inline]
    pub unsafe fn phase_name() -> *const i8 { c"V8.TFTurboshaftBlockInstrumentation".as_ptr() }

    #[inline]
    pub unsafe fn synchronization_point_name() -> basic_string_view<i8, char_traits_i8> {
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"TurboshaftBlockInstrumentation".as_ptr(),
            __size_: 30,
            _of: std::marker::PhantomData,
        }
    }
}
