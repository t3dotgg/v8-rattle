// Copyright 2025 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/turboshaft/csa-branch-elimination-phase.cc, src/compiler/turboshaft/csa-branch-elimination-phase.h

use crate::lib::string_view::string_view;
use crate::src::base::template_meta_programming::list::List1;
use crate::src::compiler::turboshaft::assembler::{
    AssemblerMachineOptimizationReducerBranchEliminationReducer,
    AssemblerOpInterfaceMachineOptimizationReducerBranchEliminationReducer, EmitProjectionReducer,
};
use crate::src::compiler::turboshaft::branch_elimination_reducer::BranchEliminationReducer;
use crate::src::compiler::turboshaft::copying_phase::CopyingPhase;
use crate::src::compiler::turboshaft::machine_optimization_reducer::MachineOptimizationReducer;
use crate::src::compiler::turboshaft::phase::PipelineData;
use crate::src::compiler::turboshaft::pipelines::{PhaseName, Run, SynchronizationPointName};
use crate::src::compiler::turboshaft::value_numbering_reducer::ValueNumberingReducer;
use crate::src::zone::zone::Zone;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CsaBranchEliminationPhase {
    pub _empty: u8,
}

impl CsaBranchEliminationPhase {
    #[inline]
    pub unsafe fn phase_name() -> *const i8 { c"V8.TFTurboshaftCsaBranchElimination".as_ptr() }

    #[inline]
    pub unsafe fn synchronization_point_name() -> string_view { string_view::of(c"TurboshaftCsaBranchElimination") }
}

rt::forward!(CsaBranchEliminationPhase as PhaseName: phase_name() -> *const i8 = Self::phase_name);
rt::forward!(CsaBranchEliminationPhase as SynchronizationPointName: synchronization_point_name() -> string_view = Self::synchronization_point_name);

impl CsaBranchEliminationPhase {
    pub unsafe fn run(this: *mut Self, data: *mut PipelineData, temp_zone: *mut Zone) {
        CopyingPhase::run_2::<
            AssemblerMachineOptimizationReducerBranchEliminationReducer,
            MachineOptimizationReducer<
                BranchEliminationReducer<
                    EmitProjectionReducer<
                        ValueNumberingReducer<AssemblerOpInterfaceMachineOptimizationReducerBranchEliminationReducer>,
                    >,
                >,
            >,
            AssemblerMachineOptimizationReducerBranchEliminationReducer,
            List1,
        >(data, temp_zone);
    }
}

rt::forward!(CsaBranchEliminationPhase as Run: run(this: *mut Self, data: *mut PipelineData, temp_zone: *mut Zone) = Self::run);
