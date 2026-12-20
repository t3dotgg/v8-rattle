// Copyright 2023 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/turboshaft/wasm-gc-optimize-phase.cc, src/compiler/turboshaft/wasm-gc-optimize-phase.h

use crate::lib::string_view::string_view;
use crate::src::base::template_meta_programming::list::List1ReducerBase;
use crate::src::compiler::js_heap_broker::UnparkedScopeIfNeeded;
use crate::src::compiler::turboshaft::assembler::AssemblerWasmLoadEliminationReducerWasmGCTypedOptimizationReducer;
use crate::src::compiler::turboshaft::copying_phase::CopyingPhase2;
use crate::src::compiler::turboshaft::phase::PipelineData;
use crate::src::compiler::turboshaft::pipelines::{PhaseName, Run, SynchronizationPointName};
use crate::src::compiler::turboshaft::wasm_gc_typed_optimization_reducer::WasmGCTypedOptimizationReducer;
use crate::src::compiler::turboshaft::wasm_load_elimination_reducer::WasmLoadEliminationReducer;
use crate::src::flags::flags::FlagValues;
use crate::src::zone::zone::Zone;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmGCOptimizePhase {
    pub _empty: u8,
}

impl WasmGCOptimizePhase {
    #[inline]
    pub unsafe fn phase_name() -> *const i8 { c"V8.TFTurboshaftWasmGCOptimize".as_ptr() }

    #[inline]
    pub unsafe fn synchronization_point_name() -> string_view { string_view::of(c"TurboshaftWasmGCOptimize") }
}

rt::forward!(WasmGCOptimizePhase as PhaseName: phase_name() -> *const i8 = Self::phase_name);
rt::forward!(WasmGCOptimizePhase as SynchronizationPointName: synchronization_point_name() -> string_view = Self::synchronization_point_name);

impl WasmGCOptimizePhase {
    pub unsafe fn run(this: *mut Self, data: *mut PipelineData, temp_zone: *mut Zone) {
        rt::object!(
            scope = UnparkedScopeIfNeeded::construct(
                PipelineData::broker(data),
                FlagValues::TURBOSHAFT_TRACE_REDUCTION.to_bool()
            )
        );
        CopyingPhase2::run_pipeline_data::<
            AssemblerWasmLoadEliminationReducerWasmGCTypedOptimizationReducer,
            WasmLoadEliminationReducer<WasmGCTypedOptimizationReducer>,
            WasmLoadEliminationReducer<WasmGCTypedOptimizationReducer>,
            (),
            AssemblerWasmLoadEliminationReducerWasmGCTypedOptimizationReducer,
            List1ReducerBase,
        >(data, temp_zone);
    }
}

rt::forward!(WasmGCOptimizePhase as Run: run(this: *mut Self, data: *mut PipelineData, temp_zone: *mut Zone) = Self::run);
