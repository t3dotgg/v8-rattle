// Copyright 2023 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/turboshaft/memory-optimization-phase.cc, src/compiler/turboshaft/memory-optimization-phase.h

use crate::lib::string_view::string_view;
use crate::src::compiler::js_heap_broker::UnparkedScopeIfNeeded;
use crate::src::compiler::turboshaft::assembler::AssemblerIfElseCascadeToSwitchReducer;
use crate::src::compiler::turboshaft::copying_phase::CopyingPhaseValueNumberingReducer;
use crate::src::compiler::turboshaft::if_else_cascade_to_switch_reducer::IfElseCascadeToSwitchReducer;
use crate::src::compiler::turboshaft::phase::PipelineData;
use crate::src::flags::flags::FlagValues;
use crate::src::zone::zone::Zone;
use rt::{Place as _, Ptr, Text as _};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MemoryOptimizationPhase {
    pub _empty: u8,
}

impl MemoryOptimizationPhase {
    #[inline]
    pub unsafe fn phase_name() -> Ptr<i8> { c"V8.TFTurboshaftMemoryOptimization".p() }

    #[inline]
    pub unsafe fn synchronization_point_name() -> string_view { string_view::of(c"TurboshaftMemoryOptimization") }

    pub unsafe fn run(&self, data: Ptr<PipelineData>, temp_zone: Ptr<Zone>) {
        rt::object!(
            scope = UnparkedScopeIfNeeded::construct(data.broker(), FlagValues::TURBOSHAFT_TRACE_REDUCTION.to_value())
        );
        CopyingPhaseValueNumberingReducer::run::<AssemblerIfElseCascadeToSwitchReducer, IfElseCascadeToSwitchReducer>(
            data, temp_zone,
        );
    }
}
