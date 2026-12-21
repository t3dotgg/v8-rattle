// Copyright 2023 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/turboshaft/load-elimination-phase.cc, src/compiler/turboshaft/load-elimination-phase.h

use crate::lib::string_view::string_view;
use crate::src::compiler::js_heap_broker::UnparkedScopeIfNeeded;
use crate::src::compiler::turboshaft::assembler::AssemblerLoopStackCheckElisionReducerLateLoadEliminationReducer;
use crate::src::compiler::turboshaft::copying_phase::CopyingPhaseValueNumberingReducer;
use crate::src::compiler::turboshaft::loop_unrolling_reducer::LoopStackCheckElisionReducerReducerBase;
use crate::src::compiler::turboshaft::phase::PipelineData;
use crate::src::flags::flags::FlagValues;
use crate::src::zone::zone::Zone;
use rt::{Place as _, Ptr, Text as _};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoadEliminationPhase {
    pub _empty: u8,
}

impl LoadEliminationPhase {
    #[inline]
    pub unsafe fn phase_name() -> Ptr<i8> { c"V8.TFTurboshaftLoadElimination".p() }

    #[inline]
    pub unsafe fn synchronization_point_name() -> string_view { string_view::of(c"TurboshaftLoadElimination") }

    pub unsafe fn run(&self, data: Ptr<PipelineData>, temp_zone: Ptr<Zone>) {
        rt::object!(
            unparked_scope = UnparkedScopeIfNeeded::construct(
                data.broker(),
                FlagValues::TURBOSHAFT_TRACE_LOAD_ELIMINATION.to_value()
            )
        );
        CopyingPhaseValueNumberingReducer::run::<
            AssemblerLoopStackCheckElisionReducerLateLoadEliminationReducer,
            LoopStackCheckElisionReducerReducerBase,
        >(data, temp_zone);
    }
}
