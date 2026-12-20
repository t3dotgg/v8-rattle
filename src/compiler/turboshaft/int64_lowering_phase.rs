// Copyright 2023 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/turboshaft/int64-lowering-phase.cc, src/compiler/turboshaft/int64-lowering-phase.h

use crate::lib::string_view::string_view;
use crate::src::base::logging::V8_Fatal;
use crate::src::compiler::turboshaft::phase::PipelineData;
use crate::src::zone::zone::Zone;

impl Int64LoweringPhase {
    pub unsafe fn Run(this: *mut Self, data: *mut PipelineData, temp_zone: *mut Zone) {
        rt::fatal!(V8_Fatal, c"unreachable code")
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Int64LoweringPhase {
    pub _empty: u8,
}

impl Int64LoweringPhase {
    #[inline]
    pub unsafe fn phase_name() -> *const i8 { c"V8.TFTurboshaftInt64Lowering".as_ptr() }

    #[inline]
    pub unsafe fn synchronization_point_name() -> string_view {
        string_view { __data_: c"TurboshaftInt64Lowering".as_ptr(), __size_: 23 }
    }
}
