// Copyright 2023 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/turboshaft/load-elimination-phase.cc, src/compiler/turboshaft/load-elimination-phase.h

use crate::lib::string_view::string_view;
use crate::src::base::template_meta_programming::list::List1_2;
use crate::src::compiler::js_heap_broker::UnparkedScopeIfNeeded;
use crate::src::compiler::turboshaft::assembler::{
    AssemblerLoopStackCheckElisionReducerLateLoadEliminationReducer,
    AssemblerOpInterfaceLoopStackCheckElisionReducerLateLoadEliminationReducer, EmitProjectionReducer,
};
use crate::src::compiler::turboshaft::branch_elimination_reducer::BranchEliminationReducer;
use crate::src::compiler::turboshaft::copying_phase::CopyingPhaseValueNumberingReducer;
use crate::src::compiler::turboshaft::late_load_elimination_reducer::LateLoadEliminationReducerMachineOptimizationReducer;
use crate::src::compiler::turboshaft::loop_unrolling_reducer::LoopStackCheckElisionReducerReducerBase;
use crate::src::compiler::turboshaft::phase::PipelineData;
use crate::src::compiler::turboshaft::pipelines::{PhaseName, Run, SynchronizationPointName};
use crate::src::compiler::turboshaft::value_numbering_reducer::ValueNumberingReducer;
use crate::src::flags::flags::FlagValues;
use crate::src::zone::zone::Zone;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoadEliminationPhase {
    pub _empty: u8,
}

impl LoadEliminationPhase {
    #[inline]
    pub unsafe fn phase_name() -> *const i8 { c"V8.TFTurboshaftLoadElimination".as_ptr() }

    #[inline]
    pub unsafe fn synchronization_point_name() -> string_view { string_view::of(c"TurboshaftLoadElimination") }
}

rt::forward!(LoadEliminationPhase as PhaseName: phase_name() -> *const i8 = Self::phase_name);
rt::forward!(LoadEliminationPhase as SynchronizationPointName: synchronization_point_name() -> string_view = Self::synchronization_point_name);

impl LoadEliminationPhase {
    pub unsafe fn run(this: *mut Self, data: *mut PipelineData, temp_zone: *mut Zone) {
        rt::object!(
            unparked_scope = UnparkedScopeIfNeeded::construct(
                PipelineData::broker(data),
                FlagValues::TURBOSHAFT_TRACE_LOAD_ELIMINATION.to_value()
            )
        );
        CopyingPhaseValueNumberingReducer::run::<
            AssemblerLoopStackCheckElisionReducerLateLoadEliminationReducer,
            LoopStackCheckElisionReducerReducerBase,
            LateLoadEliminationReducerMachineOptimizationReducer<
                BranchEliminationReducer<
                    EmitProjectionReducer<
                        ValueNumberingReducer<
                            AssemblerOpInterfaceLoopStackCheckElisionReducerLateLoadEliminationReducer,
                        >,
                    >,
                >,
            >,
            AssemblerLoopStackCheckElisionReducerLateLoadEliminationReducer,
            List1_2,
        >(data, temp_zone);
    }
}

rt::forward!(LoadEliminationPhase as Run: run(this: *mut Self, data: *mut PipelineData, temp_zone: *mut Zone) = Self::run);
