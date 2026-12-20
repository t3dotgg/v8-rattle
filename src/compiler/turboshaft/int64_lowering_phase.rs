// Copyright 2023 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/turboshaft/int64-lowering-phase.cc, src/compiler/turboshaft/int64-lowering-phase.h

use crate::lib::string::CharTraitsI8;
use crate::lib::string_view::basic_string_view;
use crate::src::base::logging::unreachable;
use crate::src::compiler::turboshaft::block_instrumentation_phase::{PhaseName, Run, SynchronizationPointName};
use crate::src::compiler::turboshaft::phase::PipelineData;
use crate::src::zone::zone::Zone;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Int64LoweringPhase {
    pub _empty: u8,
}

impl Int64LoweringPhase {
    #[inline]
    pub unsafe fn phase_name() -> *const i8 { c"V8.TFTurboshaftInt64Lowering".as_ptr() }

    #[inline]
    pub unsafe fn synchronization_point_name() -> basic_string_view<i8, CharTraitsI8> {
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"TurboshaftInt64Lowering".as_ptr(),
            __size: 23,
            _of: std::marker::PhantomData,
        }
    }
}

impl PhaseName for Int64LoweringPhase {
    #[inline(always)]
    unsafe fn phase_name() -> *const i8 { Int64LoweringPhase::phase_name() }
}

impl SynchronizationPointName for Int64LoweringPhase {
    #[inline(always)]
    unsafe fn synchronization_point_name() -> basic_string_view<i8, CharTraitsI8> {
        Int64LoweringPhase::synchronization_point_name()
    }
}

impl Int64LoweringPhase {
    pub unsafe fn run(this: *mut Self, data: *mut PipelineData, temp_zone: *mut Zone) { unreachable!() }
}

impl Run for Int64LoweringPhase {
    #[inline(always)]
    unsafe fn run(this: *mut Self, data: *mut PipelineData, temp_zone: *mut Zone) {
        Int64LoweringPhase::run(this, data, temp_zone)
    }
}
