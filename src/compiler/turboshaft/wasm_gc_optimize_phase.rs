// Copyright 2023 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/turboshaft/wasm-gc-optimize-phase.cc, src/compiler/turboshaft/wasm-gc-optimize-phase.h

use crate::lib::string::CharTraitsI8;
use crate::lib::string_view::basic_string_view;
use crate::src::compiler::js_heap_broker::UnparkedScopeIfNeeded;
use crate::src::compiler::turboshaft::block_instrumentation_phase::{PhaseName, Run, SynchronizationPointName};
use crate::src::compiler::turboshaft::copying_phase::CopyingPhase_4;
use crate::src::compiler::turboshaft::phase::PipelineData;
use crate::src::flags::flags::FlagValues;
use crate::src::zone::zone::Zone;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmGCOptimizePhase {
    pub _empty: u8,
}

impl WasmGCOptimizePhase {
    #[inline]
    pub unsafe fn phase_name() -> *const i8 { c"V8.TFTurboshaftWasmGCOptimize".as_ptr() }

    #[inline]
    pub unsafe fn synchronization_point_name() -> basic_string_view<i8, CharTraitsI8> {
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"TurboshaftWasmGCOptimize".as_ptr(),
            __size: 24,
            _of: std::marker::PhantomData,
        }
    }
}

impl PhaseName for WasmGCOptimizePhase {
    #[inline(always)]
    unsafe fn phase_name() -> *const i8 { WasmGCOptimizePhase::phase_name() }
}

impl SynchronizationPointName for WasmGCOptimizePhase {
    #[inline(always)]
    unsafe fn synchronization_point_name() -> basic_string_view<i8, CharTraitsI8> {
        WasmGCOptimizePhase::synchronization_point_name()
    }
}

impl WasmGCOptimizePhase {
    pub unsafe fn run(this: *mut Self, data: *mut PipelineData, temp_zone: *mut Zone) {
        rt::object!(
            scope = UnparkedScopeIfNeeded::construct(
                PipelineData::broker(data),
                FlagValues::TURBOSHAFT_TRACE_REDUCTION.to_bool()
            )
        );
        CopyingPhase_4::run_wasm_load_elimination_reducer(data, temp_zone);
    }
}

impl Run for WasmGCOptimizePhase {
    #[inline(always)]
    unsafe fn run(this: *mut Self, data: *mut PipelineData, temp_zone: *mut Zone) {
        WasmGCOptimizePhase::run(this, data, temp_zone)
    }
}
