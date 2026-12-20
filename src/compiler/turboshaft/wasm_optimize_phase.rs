// Copyright 2023 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/turboshaft/wasm-optimize-phase.cc, src/compiler/turboshaft/wasm-optimize-phase.h

use crate::lib::string::CharTraitsI8;
use crate::lib::string_view::basic_string_view;
use crate::src::compiler::js_heap_broker::UnparkedScopeIfNeeded;
use crate::src::compiler::turboshaft::assembler::AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer;
use crate::src::compiler::turboshaft::block_instrumentation_phase::{PhaseName, Run, SynchronizationPointName};
use crate::src::compiler::turboshaft::branch_elimination_reducer::BranchEliminationReducer;
use crate::src::compiler::turboshaft::copying_phase::CopyingPhase;
use crate::src::compiler::turboshaft::late_escape_analysis_reducer::LateEscapeAnalysisReducer;
use crate::src::compiler::turboshaft::late_load_elimination_reducer::LateLoadEliminationReducer_2;
use crate::src::compiler::turboshaft::machine_optimization_reducer::MachineOptimizationReducer;
use crate::src::compiler::turboshaft::memory_optimization_reducer::MemoryOptimizationReducerReducerBase;
use crate::src::compiler::turboshaft::phase::PipelineData;
use crate::src::compiler::turboshaft::wasm_code_coverage_reducer::WasmCodeCoverageReducer;
use crate::src::flags::flags::FlagValues;
use crate::src::zone::zone::Zone;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmOptimizePhase {
    pub _empty: u8,
}

impl WasmOptimizePhase {
    #[inline]
    pub unsafe fn phase_name() -> *const i8 { c"V8.TFTurboshaftWasmOptimize".as_ptr() }

    #[inline]
    pub unsafe fn synchronization_point_name() -> basic_string_view<i8, CharTraitsI8> {
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"TurboshaftWasmOptimize".as_ptr(),
            __size: 22,
            _of: std::marker::PhantomData,
        }
    }
}

impl PhaseName for WasmOptimizePhase {
    #[inline(always)]
    unsafe fn phase_name() -> *const i8 { WasmOptimizePhase::phase_name() }
}

impl SynchronizationPointName for WasmOptimizePhase {
    #[inline(always)]
    unsafe fn synchronization_point_name() -> basic_string_view<i8, CharTraitsI8> {
        WasmOptimizePhase::synchronization_point_name()
    }
}

impl WasmOptimizePhase {
    pub unsafe fn run(this: *mut Self, data: *mut PipelineData, temp_zone: *mut Zone) {
        rt::object!(
            scope = UnparkedScopeIfNeeded::construct(
                PipelineData::broker(data),
                FlagValues::TURBOSHAFT_TRACE_REDUCTION.to_bool()
            )
        );
        CopyingPhase::run::<
            LateEscapeAnalysisReducer<MachineOptimizationReducer<MemoryOptimizationReducerReducerBase>>,
            (),
            AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer,
            BranchEliminationReducer<LateLoadEliminationReducer_2<WasmCodeCoverageReducer>>,
        >(data, temp_zone);
    }
}

impl Run for WasmOptimizePhase {
    #[inline(always)]
    unsafe fn run(this: *mut Self, data: *mut PipelineData, temp_zone: *mut Zone) {
        WasmOptimizePhase::run(this, data, temp_zone)
    }
}
