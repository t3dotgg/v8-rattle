// Copyright 2025 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/turboshaft/wasm-simd-phase.cc, src/compiler/turboshaft/wasm-simd-phase.h

use crate::src::compiler::turboshaft::copying_phase::turboshaft_CopyingPhase_383cb;
use crate::src::compiler::turboshaft::phase::PipelineData;
use crate::src::compiler::turboshaft::wasm_shuffle_reducer::WasmShuffleAnalyzer;
use crate::src::zone::zone::Zone;

impl WasmSimdPhase {
    pub unsafe fn Run(this: *mut Self, data: *mut PipelineData, temp_zone: *mut Zone) {
        rt::local!(analyzer, WasmShuffleAnalyzer);
        WasmShuffleAnalyzer::ctor(analyzer, temp_zone, PipelineData::graph(data));
        let _analyzer = rt::guard(analyzer);
        WasmShuffleAnalyzer::Run(analyzer);
        if WasmShuffleAnalyzer::ShouldReduce(analyzer) {
            PipelineData::set_wasm_shuffle_analyzer(data, analyzer);
            turboshaft_CopyingPhase_383cb::turboshaft_Run_PipelineData_ptr_Zone_ptr_3b28f(data, temp_zone);
            PipelineData::clear_wasm_shuffle_analyzer(data);
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmSimdPhase {
    pub _empty: u8,
}
