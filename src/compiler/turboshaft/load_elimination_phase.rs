// Copyright 2023 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/turboshaft/load-elimination-phase.cc, src/compiler/turboshaft/load-elimination-phase.h

use crate::lib::__string::char_traits::char_traits_i8;
use crate::lib::string_view::basic_string_view;
use crate::src::compiler::js_heap_broker::UnparkedScopeIfNeeded;
use crate::src::compiler::turboshaft::copying_phase::turboshaft_CopyingPhase_9d35b;
use crate::src::compiler::turboshaft::phase::PipelineData;
use crate::src::flags::flags::FlagValues;
use crate::src::zone::zone::Zone;

impl LoadEliminationPhase {
    pub unsafe fn Run(this: *mut Self, data: *mut PipelineData, temp_zone: *mut Zone) {
        rt::local!(unparked_scope, UnparkedScopeIfNeeded);
        UnparkedScopeIfNeeded::ctor(
            unparked_scope,
            PipelineData::broker(data),
            FlagValues::turboshaft_trace_load_elimination.to_bool(),
        );
        let _unparked_scope = rt::guard(unparked_scope);
        turboshaft_CopyingPhase_9d35b::turboshaft_Run_PipelineData_ptr_Zone_ptr_69652(data, temp_zone);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoadEliminationPhase {
    pub _empty: u8,
}

impl LoadEliminationPhase {
    #[inline]
    pub unsafe fn phase_name() -> *const i8 { c"V8.TFTurboshaftLoadElimination".as_ptr() }

    #[inline]
    pub unsafe fn synchronization_point_name() -> basic_string_view<i8, char_traits_i8> {
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"TurboshaftLoadElimination".as_ptr(),
            __size_: 25,
            _of: std::marker::PhantomData,
        }
    }
}
