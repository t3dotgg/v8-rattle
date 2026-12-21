// Copyright 2025 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/turboshaft/wasm-simd-phase.cc, src/compiler/turboshaft/wasm-simd-phase.h

use crate::src::compiler::turboshaft::assembler::AssemblerWasmShuffleReducer;
use crate::src::compiler::turboshaft::copying_phase::CopyingPhase1;
use crate::src::compiler::turboshaft::phase::PipelineData;
use crate::src::compiler::turboshaft::wasm_shuffle_reducer::{WasmShuffleAnalyzer, WasmShuffleReducer};
use crate::src::zone::zone::Zone;
use rt::{Place as _, Ptr, Text as _};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmSimdPhase {
    pub _empty: u8,
}

impl WasmSimdPhase {
    pub unsafe fn run(&self, data: Ptr<PipelineData>, temp_zone: Ptr<Zone>) {
        rt::object!(analyzer = WasmShuffleAnalyzer::construct(temp_zone, data.graph()));
        analyzer.run();
        if analyzer.should_reduce() {
            data.set_wasm_shuffle_analyzer(analyzer);
            CopyingPhase1::run::<AssemblerWasmShuffleReducer, WasmShuffleReducer>(data, temp_zone);
            data.clear_wasm_shuffle_analyzer();
        }
    }
}
