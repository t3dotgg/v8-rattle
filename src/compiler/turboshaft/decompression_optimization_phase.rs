// Copyright 2023 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/turboshaft/decompression-optimization-phase.cc, src/compiler/turboshaft/decompression-optimization-phase.h

use crate::lib::__string::char_traits::char_traits_i8;
use crate::lib::string_view::basic_string_view;
use crate::src::compiler::linkage::{CallDescriptor, Linkage};
use crate::src::compiler::turboshaft::decompression_optimization::RunDecompressionOptimization;
use crate::src::compiler::turboshaft::phase::{PipelineData, turboshaft_pipeline_kind};
use crate::src::zone::zone::Zone;

impl DecompressionOptimizationPhase {
    pub unsafe fn Run(this: *mut Self, data: *mut PipelineData, temp_zone: *mut Zone) {
        let is_wasm: bool = if !PipelineData::linkage(data).is_null() {
            CallDescriptor::IsAnyWasmFunctionCall(Linkage::GetIncomingDescriptor(PipelineData::linkage(data)))
                || CallDescriptor::IsWasmImportWrapper(Linkage::GetIncomingDescriptor(PipelineData::linkage(data)))
                || CallDescriptor::IsWasmCapiFunction(Linkage::GetIncomingDescriptor(PipelineData::linkage(data)))
        } else {
            PipelineData::pipeline_kind(data) == turboshaft_pipeline_kind::kWasm
        };
        RunDecompressionOptimization(PipelineData::graph(data), temp_zone, is_wasm);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DecompressionOptimizationPhase {
    pub _empty: u8,
}

impl DecompressionOptimizationPhase {
    #[inline]
    pub unsafe fn phase_name() -> *const i8 { c"V8.TFTurboshaftDecompressionOptimization".as_ptr() }

    #[inline]
    pub unsafe fn synchronization_point_name() -> basic_string_view<i8, char_traits_i8> {
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"TurboshaftDecompressionOptimization".as_ptr(),
            __size_: 35,
            _of: std::marker::PhantomData,
        }
    }
}
