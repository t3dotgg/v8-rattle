// Copyright 2023 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/turboshaft/wasm-optimize-phase.cc, src/compiler/turboshaft/wasm-optimize-phase.h

use crate::lib::string_view::string_view;
use crate::src::compiler::js_heap_broker::UnparkedScopeIfNeeded;
use crate::src::compiler::turboshaft::assembler::AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer;
use crate::src::compiler::turboshaft::copying_phase::CopyingPhase_2;
use crate::src::compiler::turboshaft::late_escape_analysis_reducer::LateEscapeAnalysisReducerValueNumberingReducer;
use crate::src::compiler::turboshaft::phase::PipelineData;
use crate::src::flags::flags::FlagValues;
use crate::src::zone::zone::Zone;
use rt::{Place as _, Ptr, Text as _};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmOptimizePhase {
    pub _empty: u8,
}

impl WasmOptimizePhase {
    #[inline]
    pub unsafe fn phase_name() -> Ptr<i8> { c"V8.TFTurboshaftWasmOptimize".p() }

    #[inline]
    pub unsafe fn synchronization_point_name() -> string_view { string_view::of(c"TurboshaftWasmOptimize") }

    pub unsafe fn run(&self, data: Ptr<PipelineData>, temp_zone: Ptr<Zone>) {
        rt::object!(
            scope = UnparkedScopeIfNeeded::construct(data.broker(), FlagValues::TURBOSHAFT_TRACE_REDUCTION.to_value())
        );
        CopyingPhase_2::run::<
            AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer,
            LateEscapeAnalysisReducerValueNumberingReducer,
        >(data, temp_zone);
    }
}
