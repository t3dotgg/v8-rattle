// Copyright 2024 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/turboshaft/block-instrumentation-phase.cc, src/compiler/turboshaft/block-instrumentation-phase.h

use crate::lib::string_view::string_view;
use crate::src::compiler::turboshaft::assembler::AssemblerBlockInstrumentationReducer;
use crate::src::compiler::turboshaft::block_instrumentation_reducer::BlockInstrumentationReducer;
use crate::src::compiler::turboshaft::copying_phase::CopyingPhase;
use crate::src::compiler::turboshaft::phase::PipelineData;
use crate::src::compiler::turboshaft::pipelines::{PhaseName, Run, SynchronizationPointName};
use crate::src::zone::zone::Zone;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BlockInstrumentationPhase {
    pub _empty: u8,
}

impl BlockInstrumentationPhase {
    #[inline]
    pub unsafe fn phase_name() -> *const i8 { c"V8.TFTurboshaftBlockInstrumentation".as_ptr() }

    #[inline]
    pub unsafe fn synchronization_point_name() -> string_view { string_view::of(c"TurboshaftBlockInstrumentation") }
}

rt::forward!(BlockInstrumentationPhase as PhaseName: phase_name() -> *const i8 = Self::phase_name);
rt::forward!(BlockInstrumentationPhase as SynchronizationPointName: synchronization_point_name() -> string_view = Self::synchronization_point_name);

impl BlockInstrumentationPhase {
    pub unsafe fn run(this: *mut Self, data: *mut PipelineData, temp_zone: *mut Zone) {
        // BlockInstrumentationReducer introduces loads & stores that are not
        // normalized. We thus always add LoadStoreSimplificationReducer to the stack
        // to make sure that those loads & stores get normalized.
        CopyingPhase::run_2::<AssemblerBlockInstrumentationReducer, BlockInstrumentationReducer, (), ()>(
            data, temp_zone,
        );
    }
}

rt::forward!(BlockInstrumentationPhase as Run: run(this: *mut Self, data: *mut PipelineData, temp_zone: *mut Zone) = Self::run);
