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
use crate::src::zone::zone::Zone;
use rt::{Place as _, Ptr, Text as _};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BlockInstrumentationPhase {
    pub _empty: u8,
}

impl BlockInstrumentationPhase {
    #[inline]
    pub unsafe fn phase_name() -> Ptr<i8> { c"V8.TFTurboshaftBlockInstrumentation".p() }

    #[inline]
    pub unsafe fn synchronization_point_name() -> string_view { string_view::of(c"TurboshaftBlockInstrumentation") }

    pub unsafe fn run(&self, data: Ptr<PipelineData>, temp_zone: Ptr<Zone>) {
        // BlockInstrumentationReducer introduces loads & stores that are not
        // normalized. We thus always add LoadStoreSimplificationReducer to the stack
        // to make sure that those loads & stores get normalized.
        CopyingPhase::run::<AssemblerBlockInstrumentationReducer, BlockInstrumentationReducer>(data, temp_zone);
    }
}
