// Copyright 2023 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/turboshaft/loop-peeling-phase.cc, src/compiler/turboshaft/loop-peeling-phase.h

use crate::lib::__string::char_traits::char_traits_i8;
use crate::lib::string_view::basic_string_view;
use crate::src::compiler::turboshaft::copying_phase::turboshaft_CopyingPhase_b9965;
use crate::src::compiler::turboshaft::phase::PipelineData;
use crate::src::zone::zone::Zone;

impl LoopPeelingPhase {
    pub unsafe fn Run(this: *mut Self, data: *mut PipelineData, temp_zone: *mut Zone) {
        // Note that for wasm-gc it is relevant that the MachineOptimizationReducer is
        // run prior to other phases. Any attempt to skip the loop peeling phase (e.g.
        // if no loops are present) should evaluate how to run the
        // MachineOptimizationReducer then.
        turboshaft_CopyingPhase_b9965::turboshaft_Run_PipelineData_ptr_Zone_ptr_0f389(data, temp_zone);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoopPeelingPhase {
    pub _empty: u8,
}

impl LoopPeelingPhase {
    #[inline]
    pub unsafe fn phase_name() -> *const i8 { c"V8.TFTurboshaftLoopPeeling".as_ptr() }

    #[inline]
    pub unsafe fn synchronization_point_name() -> basic_string_view<i8, char_traits_i8> {
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"TurboshaftLoopPeeling".as_ptr(),
            __size_: 21,
            _of: std::marker::PhantomData,
        }
    }
}
