// Copyright 2024 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/turboshaft/block-instrumentation-phase.cc, src/compiler/turboshaft/block-instrumentation-phase.h

use crate::lib::string::CharTraitsI8;
use crate::lib::string_view::basic_string_view;
use crate::src::compiler::turboshaft::copying_phase::CopyingPhase_3;
use crate::src::compiler::turboshaft::phase::PipelineData;
use crate::src::zone::zone::Zone;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BlockInstrumentationPhase {
    pub _empty: u8,
}

impl BlockInstrumentationPhase {
    #[inline]
    pub unsafe fn phase_name() -> *const i8 { c"V8.TFTurboshaftBlockInstrumentation".as_ptr() }

    #[inline]
    pub unsafe fn synchronization_point_name() -> basic_string_view<i8, CharTraitsI8> {
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"TurboshaftBlockInstrumentation".as_ptr(),
            __size: 30,
            _of: std::marker::PhantomData,
        }
    }
}

pub trait PhaseName: Sized {
    unsafe fn phase_name() -> *const i8;
}

pub trait SynchronizationPointName: Sized {
    unsafe fn synchronization_point_name() -> basic_string_view<i8, CharTraitsI8>;
}

impl PhaseName for BlockInstrumentationPhase {
    #[inline(always)]
    unsafe fn phase_name() -> *const i8 { BlockInstrumentationPhase::phase_name() }
}

impl SynchronizationPointName for BlockInstrumentationPhase {
    #[inline(always)]
    unsafe fn synchronization_point_name() -> basic_string_view<i8, CharTraitsI8> {
        BlockInstrumentationPhase::synchronization_point_name()
    }
}

pub trait Run: Sized {
    unsafe fn run(this: *mut Self, data: *mut PipelineData, temp_zone: *mut Zone);
}

impl BlockInstrumentationPhase {
    pub unsafe fn run(this: *mut Self, data: *mut PipelineData, temp_zone: *mut Zone) {
        // BlockInstrumentationReducer introduces loads & stores that are not
        // normalized. We thus always add LoadStoreSimplificationReducer to the stack
        // to make sure that those loads & stores get normalized.
        CopyingPhase_3::run_block_instrumentation_reducer(data, temp_zone);
    }
}

impl Run for BlockInstrumentationPhase {
    #[inline(always)]
    unsafe fn run(this: *mut Self, data: *mut PipelineData, temp_zone: *mut Zone) {
        BlockInstrumentationPhase::run(this, data, temp_zone)
    }
}
