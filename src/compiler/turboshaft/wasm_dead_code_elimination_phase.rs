// Copyright 2023 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/turboshaft/wasm-dead-code-elimination-phase.cc, src/compiler/turboshaft/wasm-dead-code-elimination-phase.h

use crate::lib::string::CharTraitsI8;
use crate::lib::string_view::basic_string_view;
use crate::src::compiler::js_heap_broker::UnparkedScopeIfNeeded;
use crate::src::compiler::turboshaft::assembler::AssemblerDeadCodeEliminationReducerStackCheckLoweringReducer;
use crate::src::compiler::turboshaft::block_instrumentation_phase::{PhaseName, Run, SynchronizationPointName};
use crate::src::compiler::turboshaft::copying_phase::CopyingPhase;
use crate::src::compiler::turboshaft::dead_code_elimination_reducer::DeadCodeEliminationReducer;
use crate::src::compiler::turboshaft::growable_stacks_reducer::GrowableStacksReducer;
use crate::src::compiler::turboshaft::phase::PipelineData;
use crate::src::compiler::turboshaft::stack_check_lowering_reducer::StackCheckLoweringReducer;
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
    pub unsafe fn synchronization_point_name() -> basic_string_view<i8, CharTraitsI8> {
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"TurboshaftWasmDeadCodeElimination".as_ptr(),
            __size: 33,
            _of: std::marker::PhantomData,
        }
    }
}

impl PhaseName for WasmDeadCodeEliminationPhase {
    #[inline(always)]
    unsafe fn phase_name() -> *const i8 { WasmDeadCodeEliminationPhase::phase_name() }
}

impl SynchronizationPointName for WasmDeadCodeEliminationPhase {
    #[inline(always)]
    unsafe fn synchronization_point_name() -> basic_string_view<i8, CharTraitsI8> {
        WasmDeadCodeEliminationPhase::synchronization_point_name()
    }
}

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
        CopyingPhase::run::<
            DeadCodeEliminationReducer<StackCheckLoweringReducer<GrowableStacksReducer>>,
            AssemblerDeadCodeEliminationReducerStackCheckLoweringReducer,
            (),
            (),
        >(data, temp_zone);
    }
}

impl Run for WasmDeadCodeEliminationPhase {
    #[inline(always)]
    unsafe fn run(this: *mut Self, data: *mut PipelineData, temp_zone: *mut Zone) {
        WasmDeadCodeEliminationPhase::run(this, data, temp_zone)
    }
}
