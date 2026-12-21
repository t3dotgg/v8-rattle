// Copyright 2023 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/turboshaft/machine-lowering-phase.cc, src/compiler/turboshaft/machine-lowering-phase.h

use crate::lib::string_view::string_view;
use crate::src::compiler::turboshaft::copying_phase::CopyingPhaseDataViewLoweringReducer;
use crate::src::compiler::turboshaft::phase::PipelineData;
use crate::src::zone::zone::Zone;
use rt::{Place as _, Ptr, Text as _};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MachineLoweringPhase {
    pub _empty: u8,
}

impl MachineLoweringPhase {
    #[inline]
    pub unsafe fn phase_name() -> Ptr<i8> { c"V8.TFTurboshaftMachineLowering".p() }

    #[inline]
    pub unsafe fn synchronization_point_name() -> string_view { string_view::of(c"TurboshaftMachineLowering") }

    pub unsafe fn run(&self, data: Ptr<PipelineData>, temp_zone: Ptr<Zone>) {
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
