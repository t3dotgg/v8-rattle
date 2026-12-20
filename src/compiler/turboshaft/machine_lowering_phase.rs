// Copyright 2023 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/turboshaft/machine-lowering-phase.cc, src/compiler/turboshaft/machine-lowering-phase.h

use crate::lib::string::CharTraitsI8;
use crate::lib::string_view::basic_string_view;
use crate::src::compiler::turboshaft::block_instrumentation_phase::{PhaseName, Run, SynchronizationPointName};
use crate::src::compiler::turboshaft::copying_phase::CopyingPhaseWasmLoweringReducer;
use crate::src::compiler::turboshaft::phase::PipelineData;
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
    pub unsafe fn synchronization_point_name() -> basic_string_view<i8, CharTraitsI8> {
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"TurboshaftMachineLowering".as_ptr(),
            __size: 25,
            _of: std::marker::PhantomData,
        }
    }
}

impl PhaseName for MachineLoweringPhase {
    #[inline(always)]
    unsafe fn phase_name() -> *const i8 { MachineLoweringPhase::phase_name() }
}

impl SynchronizationPointName for MachineLoweringPhase {
    #[inline(always)]
    unsafe fn synchronization_point_name() -> basic_string_view<i8, CharTraitsI8> {
        MachineLoweringPhase::synchronization_point_name()
    }
}

impl MachineLoweringPhase {
    pub unsafe fn run(this: *mut Self, data: *mut PipelineData, temp_zone: *mut Zone) {
        // TODO(dmercadier): It would make sense to run JSGenericLoweringReducer
        // during SimplifiedLowering. However, SimplifiedLowering is currently WIP,
        // and it would be better to not tie the Maglev graph builder to
        // SimplifiedLowering just yet, so I'm hijacking MachineLoweringPhase to run
        // JSGenericLoweringReducer without requiring a whole phase just for that.
        // We need the `WasmLoweringReducer` for lowering, e.g., `global.get` etc.
        // if we ended up inlining any Wasm calls.
        CopyingPhaseWasmLoweringReducer::run(data, temp_zone);
    }
}

impl Run for MachineLoweringPhase {
    #[inline(always)]
    unsafe fn run(this: *mut Self, data: *mut PipelineData, temp_zone: *mut Zone) {
        MachineLoweringPhase::run(this, data, temp_zone)
    }
}
