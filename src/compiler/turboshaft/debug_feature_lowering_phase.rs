// Copyright 2023 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/turboshaft/debug-feature-lowering-phase.cc, src/compiler/turboshaft/debug-feature-lowering-phase.h

use crate::lib::string::CharTraitsI8;
use crate::lib::string_view::basic_string_view;
use crate::src::compiler::turboshaft::block_instrumentation_phase::{PhaseName, Run, SynchronizationPointName};
use crate::src::compiler::turboshaft::phase::PipelineData;
use crate::src::zone::zone::Zone;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DebugFeatureLoweringPhase {
    pub _empty: u8,
}

impl DebugFeatureLoweringPhase {
    #[inline]
    pub unsafe fn phase_name() -> *const i8 { c"V8.TFTurboshaftDebugFeatureLowering".as_ptr() }

    #[inline]
    pub unsafe fn synchronization_point_name() -> basic_string_view<i8, CharTraitsI8> {
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"TurboshaftDebugFeatureLowering".as_ptr(),
            __size: 30,
            _of: std::marker::PhantomData,
        }
    }
}

impl PhaseName for DebugFeatureLoweringPhase {
    #[inline(always)]
    unsafe fn phase_name() -> *const i8 { DebugFeatureLoweringPhase::phase_name() }
}

impl SynchronizationPointName for DebugFeatureLoweringPhase {
    #[inline(always)]
    unsafe fn synchronization_point_name() -> basic_string_view<i8, CharTraitsI8> {
        DebugFeatureLoweringPhase::synchronization_point_name()
    }
}

impl DebugFeatureLoweringPhase {
    pub unsafe fn run(this: *mut Self, data: *mut PipelineData, temp_zone: *mut Zone) {}
}

impl Run for DebugFeatureLoweringPhase {
    #[inline(always)]
    unsafe fn run(this: *mut Self, data: *mut PipelineData, temp_zone: *mut Zone) {
        DebugFeatureLoweringPhase::run(this, data, temp_zone)
    }
}
