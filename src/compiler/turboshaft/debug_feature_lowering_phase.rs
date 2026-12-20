// Copyright 2023 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/turboshaft/debug-feature-lowering-phase.cc, src/compiler/turboshaft/debug-feature-lowering-phase.h

use crate::lib::string_view::string_view;
use crate::src::compiler::turboshaft::phase::PipelineData;
use crate::src::zone::zone::Zone;

impl DebugFeatureLoweringPhase {
    pub unsafe fn Run(this: *mut Self, data: *mut PipelineData, temp_zone: *mut Zone) {}
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DebugFeatureLoweringPhase {
    pub _empty: u8,
}

impl DebugFeatureLoweringPhase {
    #[inline]
    pub unsafe fn phase_name() -> *const i8 { c"V8.TFTurboshaftDebugFeatureLowering".as_ptr() }

    #[inline]
    pub unsafe fn synchronization_point_name() -> string_view {
        string_view { __data_: c"TurboshaftDebugFeatureLowering".as_ptr(), __size_: 30 }
    }
}
