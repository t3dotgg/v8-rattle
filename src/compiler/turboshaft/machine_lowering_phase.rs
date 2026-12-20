// Copyright 2023 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/turboshaft/machine-lowering-phase.cc, src/compiler/turboshaft/machine-lowering-phase.h

use crate::lib::string_view::string_view;
use crate::src::compiler::turboshaft::copying_phase::CopyingPhaseDataViewLoweringReducer;
use crate::src::compiler::turboshaft::phase::PipelineData;
use crate::src::compiler::turboshaft::pipelines::{PhaseName, Run, SynchronizationPointName};
use crate::src::zone::zone::Zone;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MachineLoweringPhase {
    pub _empty: u8,
}

impl MachineLoweringPhase {
    #[inline]
    pub unsafe fn phase_name() -> *const i8 { c"V8.TFTurboshaftMachineLowering".as_ptr() }

    #[inline]
    pub unsafe fn synchronization_point_name() -> string_view { string_view::of(c"TurboshaftMachineLowering") }
}

rt::forward!(MachineLoweringPhase as PhaseName: phase_name() -> *const i8 = Self::phase_name);
rt::forward!(MachineLoweringPhase as SynchronizationPointName: synchronization_point_name() -> string_view = Self::synchronization_point_name);

impl MachineLoweringPhase {
    pub unsafe fn run(this: *mut Self, data: *mut PipelineData, temp_zone: *mut Zone) {
        // TODO(dmercadier): It would make sense to run JSGenericLoweringReducer
        // during SimplifiedLowering. However, SimplifiedLowering is currently WIP,
        // and it would be better to not tie the Maglev graph builder to
        // SimplifiedLowering just yet, so I'm hijacking MachineLoweringPhase to run
        // JSGenericLoweringReducer without requiring a whole phase just for that.
        // We need the `WasmLoweringReducer` for lowering, e.g., `global.get` etc.
        // if we ended up inlining any Wasm calls.
        CopyingPhaseDataViewLoweringReducer::run(data, temp_zone);
    }
}

rt::forward!(MachineLoweringPhase as Run: run(this: *mut Self, data: *mut PipelineData, temp_zone: *mut Zone) = Self::run);
