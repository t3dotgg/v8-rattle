// Copyright 2023 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/turboshaft/loop-unrolling-phase.cc, src/compiler/turboshaft/loop-unrolling-phase.h

use crate::lib::string_view::string_view;
use crate::src::compiler::turboshaft::copying_phase::CopyingPhaseValueNumberingReducer_2;
use crate::src::compiler::turboshaft::loop_unrolling_reducer::LoopUnrollingAnalyzer;
use crate::src::compiler::turboshaft::phase::PipelineData;
use crate::src::zone::zone::Zone;
use rt::{Place as _, Ptr, Text as _};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoopUnrollingPhase {
    pub _empty: u8,
}

impl LoopUnrollingPhase {
    #[inline]
    pub unsafe fn phase_name() -> Ptr<i8> { c"V8.TFTurboshaftLoopUnrolling".p() }

    #[inline]
    pub unsafe fn synchronization_point_name() -> string_view { string_view::of(c"TurboshaftLoopUnrolling") }

    pub unsafe fn run(&self, data: Ptr<PipelineData>, temp_zone: Ptr<Zone>) {
        rt::object!(analyzer = LoopUnrollingAnalyzer::construct(temp_zone, data.graph(), data.is_wasm()));
        if analyzer.can_unroll_at_least_one_loop() {
            data.graph().set_loop_unrolling_analyzer(analyzer);
            CopyingPhaseValueNumberingReducer_2::run(data, temp_zone);
            // When the CopyingPhase finishes, it calls swap_with_companion, which resets
            // the current graph's LoopUnrollingAnalyzer (since the old input_graph is
            // now somewhat out-dated).
            // DCHECK(!data->graph().has_loop_unrolling_analyzer());
            // The LoopUnrollingAnalyzer should not be copied to the output_graph during
            // CopyingPhase, since it's refering to the input_graph.
            // DCHECK(!data->graph().get_or_create_companion().has_loop_unrolling_analyzer());
        }
    }
}
