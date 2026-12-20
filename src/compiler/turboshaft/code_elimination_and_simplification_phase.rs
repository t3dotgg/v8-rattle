// Copyright 2023 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/turboshaft/code-elimination-and-simplification-phase.cc, src/compiler/turboshaft/code-elimination-and-simplification-phase.h

use crate::lib::string_view::string_view;
use crate::src::compiler::js_heap_broker::UnparkedScopeIfNeeded;
use crate::src::compiler::turboshaft::copying_phase::CopyingPhaseStoreStoreEliminationReducer;
use crate::src::compiler::turboshaft::phase::PipelineData;
use crate::src::compiler::turboshaft::pipelines::{PhaseName, Run, SynchronizationPointName};
use crate::src::zone::zone::Zone;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeEliminationAndSimplificationPhase {
    pub _empty: u8,
}

impl CodeEliminationAndSimplificationPhase {
    #[inline]
    pub unsafe fn phase_name() -> *const i8 { c"V8.TFTurboshaftCodeEliminationAndSimplification".as_ptr() }

    #[inline]
    pub unsafe fn synchronization_point_name() -> string_view {
        string_view::of(c"TurboshaftCodeEliminationAndSimplification")
    }
}

rt::forward!(CodeEliminationAndSimplificationPhase as PhaseName: phase_name() -> *const i8 = Self::phase_name);
rt::forward!(CodeEliminationAndSimplificationPhase as SynchronizationPointName: synchronization_point_name() -> string_view = Self::synchronization_point_name);

impl CodeEliminationAndSimplificationPhase {
    pub unsafe fn run(this: *mut Self, data: *mut PipelineData, temp_zone: *mut Zone) {
        // StoreStoreElimination needs the broken unparked in order to combine
        // consecutive stores of read-only objects (for the RO check).
        rt::object!(scope = UnparkedScopeIfNeeded::construct(PipelineData::broker(data), true));
        // We make sure that DuplicationOptimizationReducer runs after
        // LoadStoreSimplificationReducer, so that it can optimize
        // Loads/Stores produced by LoadStoreSimplificationReducer
        // (which, for simplificy, doesn't use the Assembler helper
        // methods, but only calls Next::ReduceLoad/Store).
        CopyingPhaseStoreStoreEliminationReducer::run(data, temp_zone);
    }
}

rt::forward!(CodeEliminationAndSimplificationPhase as Run: run(this: *mut Self, data: *mut PipelineData, temp_zone: *mut Zone) = Self::run);
