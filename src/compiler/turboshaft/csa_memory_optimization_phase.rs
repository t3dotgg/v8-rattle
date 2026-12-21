// Copyright 2023 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/turboshaft/csa-memory-optimization-phase.cc, src/compiler/turboshaft/csa-memory-optimization-phase.h

use crate::lib::string_view::string_view;
use crate::src::compiler::js_heap_broker::UnparkedScopeIfNeeded;
use crate::src::compiler::turboshaft::assembler::{
    AssemblerMachineOptimizationReducerMemoryOptimizationReducer,
    AssemblerOpInterfaceMachineOptimizationReducerMemoryOptimizationReducer, EmitProjectionReducer,
};
use crate::src::compiler::turboshaft::copying_phase::CopyingPhase;
use crate::src::compiler::turboshaft::machine_optimization_reducer::MachineOptimizationReducer;
use crate::src::compiler::turboshaft::memory_optimization_reducer::MemoryOptimizationReducer;
use crate::src::compiler::turboshaft::phase::PipelineData;
use crate::src::compiler::turboshaft::value_numbering_reducer::ValueNumberingReducer;
use crate::src::flags::flags::FlagValues;
use crate::src::zone::zone::Zone;
use rt::{Place as _, Ptr, Text as _};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CsaMemoryOptimizationPhase {
    pub _empty: u8,
}

impl CsaMemoryOptimizationPhase {
    #[inline]
    pub unsafe fn phase_name() -> Ptr<i8> { c"V8.TFTurboshaftCsaMemoryOptimization".p() }

    #[inline]
    pub unsafe fn synchronization_point_name() -> string_view { string_view::of(c"TurboshaftCsaMemoryOptimization") }

    pub unsafe fn run(&self, data: Ptr<PipelineData>, temp_zone: Ptr<Zone>) {
        rt::object!(
            scope = UnparkedScopeIfNeeded::construct(data.broker(), FlagValues::TURBOSHAFT_TRACE_REDUCTION.to_value())
        );
        CopyingPhase::run::<
            AssemblerMachineOptimizationReducerMemoryOptimizationReducer,
            MachineOptimizationReducer<
                MemoryOptimizationReducer<
                    EmitProjectionReducer<
                        ValueNumberingReducer<AssemblerOpInterfaceMachineOptimizationReducerMemoryOptimizationReducer>,
                    >,
                >,
            >,
        >(data, temp_zone);
    }
}
