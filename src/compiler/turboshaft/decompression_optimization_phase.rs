// Copyright 2023 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/turboshaft/decompression-optimization-phase.cc, src/compiler/turboshaft/decompression-optimization-phase.h

use crate::lib::string::CharTraitsI8;
use crate::lib::string_view::basic_string_view;
use crate::src::compiler::linkage::{CallDescriptor, Linkage};
use crate::src::compiler::turboshaft::block_instrumentation_phase::{PhaseName, Run, SynchronizationPointName};
use crate::src::compiler::turboshaft::decompression_optimization::run_decompression_optimization;
use crate::src::compiler::turboshaft::phase::{PipelineData, TurboshaftPipelineKind};
use crate::src::zone::zone::Zone;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DecompressionOptimizationPhase {
    pub _empty: u8,
}

impl DecompressionOptimizationPhase {
    #[inline]
    pub unsafe fn phase_name() -> *const i8 { c"V8.TFTurboshaftDecompressionOptimization".as_ptr() }

    #[inline]
    pub unsafe fn synchronization_point_name() -> basic_string_view<i8, CharTraitsI8> {
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"TurboshaftDecompressionOptimization".as_ptr(),
            __size: 35,
            _of: std::marker::PhantomData,
        }
    }
}

impl PhaseName for DecompressionOptimizationPhase {
    #[inline(always)]
    unsafe fn phase_name() -> *const i8 { DecompressionOptimizationPhase::phase_name() }
}

impl SynchronizationPointName for DecompressionOptimizationPhase {
    #[inline(always)]
    unsafe fn synchronization_point_name() -> basic_string_view<i8, CharTraitsI8> {
        DecompressionOptimizationPhase::synchronization_point_name()
    }
}

impl DecompressionOptimizationPhase {
    pub unsafe fn run(this: *mut Self, data: *mut PipelineData, temp_zone: *mut Zone) {
        if !true {
            return;
        }
        let is_wasm: bool = if !PipelineData::linkage(data).is_null() {
            CallDescriptor::is_any_wasm_function_call(Linkage::get_incoming_descriptor(PipelineData::linkage(data)))
                || CallDescriptor::is_wasm_import_wrapper(Linkage::get_incoming_descriptor(PipelineData::linkage(data)))
                || CallDescriptor::is_wasm_capi_function(Linkage::get_incoming_descriptor(PipelineData::linkage(data)))
        } else {
            matches!(PipelineData::pipeline_kind(data), TurboshaftPipelineKind::Wasm)
        };
        run_decompression_optimization(PipelineData::graph(data), temp_zone, is_wasm);
    }
}

impl Run for DecompressionOptimizationPhase {
    #[inline(always)]
    unsafe fn run(this: *mut Self, data: *mut PipelineData, temp_zone: *mut Zone) {
        DecompressionOptimizationPhase::run(this, data, temp_zone)
    }
}
