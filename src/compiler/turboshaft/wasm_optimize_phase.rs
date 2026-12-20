// Copyright 2023 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/turboshaft/wasm-optimize-phase.cc, src/compiler/turboshaft/wasm-optimize-phase.h

use crate::lib::string_view::string_view;
use crate::src::compiler::js_heap_broker::UnparkedScopeIfNeeded;
use crate::src::compiler::turboshaft::copying_phase::CopyingPhase_2;
use crate::src::compiler::turboshaft::phase::PipelineData;
use crate::src::compiler::turboshaft::pipelines::{PhaseName, Run, SynchronizationPointName};
use crate::src::flags::flags::FlagValues;
use crate::src::zone::zone::Zone;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmOptimizePhase {
    pub _empty: u8,
}

impl WasmOptimizePhase {
    #[inline]
    pub unsafe fn phase_name() -> *const i8 { c"V8.TFTurboshaftWasmOptimize".as_ptr() }

    #[inline]
    pub unsafe fn synchronization_point_name() -> string_view { string_view::of(c"TurboshaftWasmOptimize") }
}

rt::forward!(WasmOptimizePhase as PhaseName: phase_name() -> *const i8 = Self::phase_name);
rt::forward!(WasmOptimizePhase as SynchronizationPointName: synchronization_point_name() -> string_view = Self::synchronization_point_name);

impl WasmOptimizePhase {
    pub unsafe fn run(this: *mut Self, data: *mut PipelineData, temp_zone: *mut Zone) {
        rt::object!(
            scope = UnparkedScopeIfNeeded::construct(
                PipelineData::broker(data),
                FlagValues::TURBOSHAFT_TRACE_REDUCTION.to_value()
            )
        );
        CopyingPhase_2::run_late_escape_analysis_reducer(data, temp_zone);
    }
}

rt::forward!(WasmOptimizePhase as Run: run(this: *mut Self, data: *mut PipelineData, temp_zone: *mut Zone) = Self::run);
