// Copyright 2023 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/turboshaft/wasm-lowering-phase.cc, src/compiler/turboshaft/wasm-lowering-phase.h

use crate::lib::string_view::string_view;
use crate::src::base::template_meta_programming::list::List1ReducerBase;
use crate::src::compiler::js_heap_broker::UnparkedScopeIfNeeded;
use crate::src::compiler::turboshaft::assembler::{
    AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer,
    AssemblerWasmLoweringReducerMachineOptimizationReducer, EmitProjectionReducer,
};
use crate::src::compiler::turboshaft::copying_phase::CopyingPhase2;
use crate::src::compiler::turboshaft::machine_optimization_reducer::MachineOptimizationReducer;
use crate::src::compiler::turboshaft::phase::PipelineData;
use crate::src::compiler::turboshaft::pipelines::{PhaseName, Run, SynchronizationPointName};
use crate::src::compiler::turboshaft::wasm_lowering_reducer::WasmLoweringReducer;
use crate::src::flags::flags::FlagValues;
use crate::src::zone::zone::Zone;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmLoweringPhase {
    pub _empty: u8,
}

impl WasmLoweringPhase {
    #[inline]
    pub unsafe fn phase_name() -> *const i8 { c"V8.TFTurboshaftWasmLowering".as_ptr() }

    #[inline]
    pub unsafe fn synchronization_point_name() -> string_view { string_view::of(c"TurboshaftWasmLowering") }
}

rt::forward!(WasmLoweringPhase as PhaseName: phase_name() -> *const i8 = Self::phase_name);
rt::forward!(WasmLoweringPhase as SynchronizationPointName: synchronization_point_name() -> string_view = Self::synchronization_point_name);

impl WasmLoweringPhase {
    pub unsafe fn run(this: *mut Self, data: *mut PipelineData, temp_zone: *mut Zone) {
        rt::object!(
            scope = UnparkedScopeIfNeeded::construct(
                PipelineData::broker(data),
                FlagValues::TURBOSHAFT_TRACE_REDUCTION.to_value()
            )
        );
        // Also run the MachineOptimizationReducer as it can help the late load
        // elimination that follows this phase eliminate more loads.
        CopyingPhase2::run::<
            AssemblerWasmLoweringReducerMachineOptimizationReducer,
            WasmLoweringReducer<
                MachineOptimizationReducer<
                    EmitProjectionReducer<AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer>,
                >,
            >,
            AssemblerWasmLoweringReducerMachineOptimizationReducer,
            List1ReducerBase,
            AssemblerWasmLoweringReducerMachineOptimizationReducer,
            List1ReducerBase,
        >(data, temp_zone);
    }
}

rt::forward!(WasmLoweringPhase as Run: run(this: *mut Self, data: *mut PipelineData, temp_zone: *mut Zone) = Self::run);
