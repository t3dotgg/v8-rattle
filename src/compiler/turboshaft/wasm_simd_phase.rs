// Copyright 2025 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/turboshaft/wasm-simd-phase.cc, src/compiler/turboshaft/wasm-simd-phase.h

use crate::src::compiler::turboshaft::copying_phase::CopyingPhase_5;
use crate::src::compiler::turboshaft::phase::PipelineData;
use crate::src::compiler::turboshaft::wasm_shuffle_reducer::WasmShuffleAnalyzer;
use crate::src::zone::zone::Zone;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmSimdPhase {
    pub _empty: u8,
}

impl WasmSimdPhase {
    pub unsafe fn run(this: *mut Self, data: *mut PipelineData, temp_zone: *mut Zone) {
        rt::object!(analyzer = WasmShuffleAnalyzer::construct(temp_zone, PipelineData::graph(data)));
        WasmShuffleAnalyzer::run(analyzer);
        if WasmShuffleAnalyzer::should_reduce(analyzer) {
            PipelineData::set_wasm_shuffle_analyzer(data, analyzer);
            CopyingPhase_5::run_wasm_shuffle_reducer(data, temp_zone);
            PipelineData::clear_wasm_shuffle_analyzer(data);
        }
    }
}
