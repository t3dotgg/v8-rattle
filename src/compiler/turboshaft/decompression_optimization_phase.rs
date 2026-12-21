// Copyright 2023 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/turboshaft/decompression-optimization-phase.cc, src/compiler/turboshaft/decompression-optimization-phase.h

use crate::lib::string_view::string_view;
use crate::src::compiler::turboshaft::decompression_optimization::run_decompression_optimization;
use crate::src::compiler::turboshaft::phase::{PipelineData, TurboshaftPipelineKind};
use crate::src::zone::zone::Zone;
use rt::{Place as _, Ptr, Text as _};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DecompressionOptimizationPhase {
    pub _empty: u8,
}

impl DecompressionOptimizationPhase {
    #[inline]
    pub unsafe fn phase_name() -> Ptr<i8> { c"V8.TFTurboshaftDecompressionOptimization".p() }

    #[inline]
    pub unsafe fn synchronization_point_name() -> string_view {
        string_view::of(c"TurboshaftDecompressionOptimization")
    }

    pub unsafe fn run(&self, data: Ptr<PipelineData>, temp_zone: Ptr<Zone>) {
        if !true {
            return;
        }
        let is_wasm: bool = if !data.linkage().is_null() {
            data.linkage().get_incoming_descriptor().is_any_wasm_function_call()
                || data.linkage().get_incoming_descriptor().is_wasm_import_wrapper()
                || data.linkage().get_incoming_descriptor().is_wasm_capi_function()
        } else {
            matches!(data.pipeline_kind(), TurboshaftPipelineKind::Wasm)
        };
        run_decompression_optimization(data.graph(), temp_zone, is_wasm);
    }
}
