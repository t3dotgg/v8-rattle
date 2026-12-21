// Copyright 2023 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/turboshaft/code-elimination-and-simplification-phase.cc, src/compiler/turboshaft/code-elimination-and-simplification-phase.h

use crate::lib::string_view::string_view;
use crate::src::compiler::js_heap_broker::UnparkedScopeIfNeeded;
use crate::src::compiler::turboshaft::copying_phase::CopyingPhaseStoreStoreEliminationReducer;
use crate::src::compiler::turboshaft::phase::PipelineData;
use crate::src::zone::zone::Zone;
use rt::{Place as _, Ptr, Text as _};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeEliminationAndSimplificationPhase {
    pub _empty: u8,
}

impl CodeEliminationAndSimplificationPhase {
    #[inline]
    pub unsafe fn phase_name() -> Ptr<i8> { c"V8.TFTurboshaftCodeEliminationAndSimplification".p() }

    #[inline]
    pub unsafe fn synchronization_point_name() -> string_view {
        string_view::of(c"TurboshaftCodeEliminationAndSimplification")
    }

    pub unsafe fn run(&self, data: Ptr<PipelineData>, temp_zone: Ptr<Zone>) {
        // StoreStoreElimination needs the broken unparked in order to combine
        // consecutive stores of read-only objects (for the RO check).
        rt::object!(scope = UnparkedScopeIfNeeded::construct(data.broker(), true));
        // We make sure that DuplicationOptimizationReducer runs after
        // LoadStoreSimplificationReducer, so that it can optimize
        // Loads/Stores produced by LoadStoreSimplificationReducer
        // (which, for simplificy, doesn't use the Assembler helper
        // methods, but only calls Next::ReduceLoad/Store).
        CopyingPhaseStoreStoreEliminationReducer::run(data, temp_zone);
    }
}
