// Copyright 2023 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/turboshaft/wasm-lowering-phase.cc, src/compiler/turboshaft/wasm-lowering-phase.h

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
pub struct WasmLoweringPhase {
    pub _empty: u8,
}

impl WasmLoweringPhase {
    #[inline]
    pub unsafe fn phase_name() -> *const i8 { c"V8.TFTurboshaftWasmLowering".as_ptr() }

    #[inline]
    pub unsafe fn synchronization_point_name() -> basic_string_view<i8, CharTraitsI8> {
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"TurboshaftWasmLowering".as_ptr(),
            __size: 22,
            _of: std::marker::PhantomData,
        }
    }
}

impl PhaseName for WasmLoweringPhase {
    #[inline(always)]
    unsafe fn phase_name() -> *const i8 { WasmLoweringPhase::phase_name() }
}

impl SynchronizationPointName for WasmLoweringPhase {
    #[inline(always)]
    unsafe fn synchronization_point_name() -> basic_string_view<i8, CharTraitsI8> {
        WasmLoweringPhase::synchronization_point_name()
    }
}

impl WasmLoweringPhase {
    pub unsafe fn run(this: *mut Self, data: *mut PipelineData, temp_zone: *mut Zone) {
        rt::object!(
            scope = UnparkedScopeIfNeeded::construct(
                PipelineData::broker(data),
                FlagValues::TURBOSHAFT_TRACE_REDUCTION.to_bool()
            )
        );
        // Also run the MachineOptimizationReducer as it can help the late load
        // elimination that follows this phase eliminate more loads.
        CopyingPhase_4::run_wasm_lowering_reducer(data, temp_zone);
    }
}

impl Run for WasmLoweringPhase {
    #[inline(always)]
    unsafe fn run(this: *mut Self, data: *mut PipelineData, temp_zone: *mut Zone) {
        WasmLoweringPhase::run(this, data, temp_zone)
    }
}
