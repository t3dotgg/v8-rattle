// Copyright 2023 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/turboshaft/wasm-gc-optimize-phase.cc, src/compiler/turboshaft/wasm-gc-optimize-phase.h

use crate::lib::string_view::string_view;
use crate::src::compiler::js_heap_broker::UnparkedScopeIfNeeded;
use crate::src::compiler::turboshaft::copying_phase::CopyingPhase_5bf4;
use crate::src::compiler::turboshaft::phase::PipelineData;
use crate::src::flags::flags::FlagValues;
use crate::src::zone::zone::Zone;

impl WasmGCOptimizePhase {
    pub unsafe fn Run(this: *mut Self, data: *mut PipelineData, temp_zone: *mut Zone) {
        let mut scope = rt::room!(UnparkedScopeIfNeeded);
        UnparkedScopeIfNeeded::ctor(
            &raw mut scope,
            PipelineData::broker(data),
            FlagValues::turboshaft_trace_reduction.to_bool(),
        );
        let _scope = rt::guard(&raw mut scope);
        CopyingPhase_5bf4::Run(data, temp_zone);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmGCOptimizePhase {
    pub _empty: u8,
}

impl WasmGCOptimizePhase {
    #[inline]
    pub unsafe fn phase_name() -> *const i8 { c"V8.TFTurboshaftWasmGCOptimize".as_ptr() }

    #[inline]
    pub unsafe fn synchronization_point_name() -> string_view {
        string_view { __data_: c"TurboshaftWasmGCOptimize".as_ptr(), __size_: 24 }
    }
}
