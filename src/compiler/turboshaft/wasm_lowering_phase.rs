// Copyright 2023 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/turboshaft/wasm-lowering-phase.cc, src/compiler/turboshaft/wasm-lowering-phase.h

use crate::lib::string_view::string_view;
use crate::src::compiler::js_heap_broker::UnparkedScopeIfNeeded;
use crate::src::compiler::turboshaft::copying_phase::CopyingPhase_d581;
use crate::src::compiler::turboshaft::phase::PipelineData;
use crate::src::flags::flags::FlagValues;
use crate::src::zone::zone::Zone;

impl WasmLoweringPhase {
    pub unsafe fn Run(this: *mut Self, data: *mut PipelineData, temp_zone: *mut Zone) {
        let mut scope = rt::room!(UnparkedScopeIfNeeded);
        UnparkedScopeIfNeeded::ctor(
            &raw mut scope,
            PipelineData::broker(data),
            FlagValues::turboshaft_trace_reduction.to_bool(),
        );
        let _scope = rt::guard(&raw mut scope);
        // Also run the MachineOptimizationReducer as it can help the late load
        // elimination that follows this phase eliminate more loads.
        CopyingPhase_d581::Run(data, temp_zone);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmLoweringPhase {
    pub _empty: u8,
}

impl WasmLoweringPhase {
    #[inline]
    pub unsafe fn phase_name() -> *const i8 { c"V8.TFTurboshaftWasmLowering".as_ptr() }

    #[inline]
    pub unsafe fn synchronization_point_name() -> string_view {
        string_view { __data_: c"TurboshaftWasmLowering".as_ptr(), __size_: 22 }
    }
}
