// Copyright 2023 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/turboshaft/debug-feature-lowering-phase.cc, src/compiler/turboshaft/debug-feature-lowering-phase.h

use crate::lib::string_view::string_view;
use crate::src::compiler::turboshaft::phase::PipelineData;
use crate::src::zone::zone::Zone;
use rt::{Place as _, Ptr, Text as _};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DebugFeatureLoweringPhase {
    pub _empty: u8,
}

impl DebugFeatureLoweringPhase {
    #[inline]
    pub unsafe fn phase_name() -> Ptr<i8> { c"V8.TFTurboshaftDebugFeatureLowering".p() }

    #[inline]
    pub unsafe fn synchronization_point_name() -> string_view { string_view::of(c"TurboshaftDebugFeatureLowering") }

    pub unsafe fn run(&self, data: Ptr<PipelineData>, temp_zone: Ptr<Zone>) {}
}
