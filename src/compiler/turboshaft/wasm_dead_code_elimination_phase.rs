// Copyright 2023 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/turboshaft/wasm-dead-code-elimination-phase.cc, src/compiler/turboshaft/wasm-dead-code-elimination-phase.h

use crate::lib::string_view::string_view;
use crate::src::compiler::js_heap_broker::UnparkedScopeIfNeeded;
use crate::src::compiler::turboshaft::copying_phase::CopyingPhase_2;
use crate::src::compiler::turboshaft::phase::PipelineData;
use crate::src::compiler::turboshaft::pipelines::{PhaseName, Run, SynchronizationPointName};
use crate::src::zone::zone::Zone;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmDeadCodeEliminationPhase {
    pub _empty: u8,
}

impl WasmDeadCodeEliminationPhase {
    #[inline]
    pub unsafe fn phase_name() -> *const i8 { c"V8.TFTurboshaftWasmDeadCodeElimination".as_ptr() }

    #[inline]
    pub unsafe fn synchronization_point_name() -> string_view { string_view::of(c"TurboshaftWasmDeadCodeElimination") }
}

rt::forward!(WasmDeadCodeEliminationPhase as PhaseName: phase_name() -> *const i8 = Self::phase_name);
rt::forward!(WasmDeadCodeEliminationPhase as SynchronizationPointName: synchronization_point_name() -> string_view = Self::synchronization_point_name);

impl WasmDeadCodeEliminationPhase {
    pub unsafe fn run(this: *mut Self, data: *mut PipelineData, temp_zone: *mut Zone) {
        rt::object!(scope = UnparkedScopeIfNeeded::construct(PipelineData::broker(data), false));
        // The value numbering ensures that load with similar patterns in the complex
        // loads can share those calculations.
        // We make sure that DuplicationOptimizationReducer runs after
        // LoadStoreSimplificationReducer, so that it can optimize
        // Loads/Stores produced by LoadStoreSimplificationReducer
        // (which, for simplificy, doesn't use the Assembler helper
        // methods, but only calls Next::ReduceLoad/Store).
        CopyingPhase_2::run_dead_code_elimination_reducer(data, temp_zone);
    }
}

rt::forward!(WasmDeadCodeEliminationPhase as Run: run(this: *mut Self, data: *mut PipelineData, temp_zone: *mut Zone) = Self::run);
