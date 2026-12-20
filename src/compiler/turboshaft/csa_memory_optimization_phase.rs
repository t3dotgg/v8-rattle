// Copyright 2023 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/turboshaft/csa-memory-optimization-phase.cc, src/compiler/turboshaft/csa-memory-optimization-phase.h

use crate::lib::__string::char_traits::char_traits_i8;
use crate::lib::string_view::basic_string_view;
use crate::src::compiler::js_heap_broker::UnparkedScopeIfNeeded;
use crate::src::compiler::turboshaft::copying_phase::turboshaft_CopyingPhase_b9965;
use crate::src::compiler::turboshaft::phase::PipelineData;
use crate::src::flags::flags::FlagValues;
use crate::src::zone::zone::Zone;

impl CsaMemoryOptimizationPhase {
    pub unsafe fn Run(this: *mut Self, data: *mut PipelineData, temp_zone: *mut Zone) {
        rt::local!(scope, UnparkedScopeIfNeeded);
        UnparkedScopeIfNeeded::ctor(
            scope,
            PipelineData::broker(data),
            FlagValues::turboshaft_trace_reduction.to_bool(),
        );
        let _scope = rt::guard(scope);
        turboshaft_CopyingPhase_b9965::turboshaft_Run_PipelineData_ptr_Zone_ptr_7561e(data, temp_zone);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CsaMemoryOptimizationPhase {
    pub _empty: u8,
}

impl CsaMemoryOptimizationPhase {
    #[inline]
    pub unsafe fn phase_name() -> *const i8 { c"V8.TFTurboshaftCsaMemoryOptimization".as_ptr() }

    #[inline]
    pub unsafe fn synchronization_point_name() -> basic_string_view<i8, char_traits_i8> {
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"TurboshaftCsaMemoryOptimization".as_ptr(),
            __size_: 31,
            _of: std::marker::PhantomData,
        }
    }
}
