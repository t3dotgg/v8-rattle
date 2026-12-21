// Copyright 2023 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/turboshaft/wasm-dead-code-elimination-phase.cc, src/compiler/turboshaft/wasm-dead-code-elimination-phase.h

use crate::lib::string_view::string_view;
use crate::src::compiler::js_heap_broker::UnparkedScopeIfNeeded;
use crate::src::compiler::turboshaft::assembler::AssemblerDeadCodeEliminationReducerStackCheckLoweringReducer;
use crate::src::compiler::turboshaft::copying_phase::CopyingPhase_2;
use crate::src::compiler::turboshaft::dead_code_elimination_reducer::DeadCodeEliminationReducer;
use crate::src::compiler::turboshaft::growable_stacks_reducer::GrowableStacksReducer;
use crate::src::compiler::turboshaft::phase::PipelineData;
use crate::src::compiler::turboshaft::stack_check_lowering_reducer::StackCheckLoweringReducer;
use crate::src::zone::zone::Zone;
use rt::{Place as _, Ptr, Text as _};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmDeadCodeEliminationPhase {
    pub _empty: u8,
}

impl WasmDeadCodeEliminationPhase {
    #[inline]
    pub unsafe fn phase_name() -> Ptr<i8> { c"V8.TFTurboshaftWasmDeadCodeElimination".p() }

    #[inline]
    pub unsafe fn synchronization_point_name() -> string_view { string_view::of(c"TurboshaftWasmDeadCodeElimination") }

    pub unsafe fn run(&self, data: Ptr<PipelineData>, temp_zone: Ptr<Zone>) {
        rt::object!(scope = UnparkedScopeIfNeeded::construct(data.broker(), false));
        // The value numbering ensures that load with similar patterns in the complex
        // loads can share those calculations.
        // We make sure that DuplicationOptimizationReducer runs after
        // LoadStoreSimplificationReducer, so that it can optimize
        // Loads/Stores produced by LoadStoreSimplificationReducer
        // (which, for simplificy, doesn't use the Assembler helper
        // methods, but only calls Next::ReduceLoad/Store).
        CopyingPhase_2::run::<
            AssemblerDeadCodeEliminationReducerStackCheckLoweringReducer,
            DeadCodeEliminationReducer<StackCheckLoweringReducer<GrowableStacksReducer>>,
        >(data, temp_zone);
    }
}
