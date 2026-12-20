// Copyright 2023 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/turboshaft/loop-unrolling-phase.cc, src/compiler/turboshaft/loop-unrolling-phase.h

use crate::lib::__string::char_traits::char_traits_i8;
use crate::lib::string_view::basic_string_view;
use crate::src::compiler::turboshaft::copying_phase::CopyingPhase_ace2;
use crate::src::compiler::turboshaft::graph::Graph;
use crate::src::compiler::turboshaft::loop_unrolling_reducer::LoopUnrollingAnalyzer;
use crate::src::compiler::turboshaft::phase::PipelineData;
use crate::src::zone::zone::Zone;

impl LoopUnrollingPhase {
    pub unsafe fn Run(this: *mut Self, data: *mut PipelineData, temp_zone: *mut Zone) {
        rt::local!(analyzer, LoopUnrollingAnalyzer);
        LoopUnrollingAnalyzer::ctor(analyzer, temp_zone, PipelineData::graph(data), PipelineData::is_wasm(data));
        let _analyzer = rt::guard(analyzer);
        if LoopUnrollingAnalyzer::CanUnrollAtLeastOneLoop(analyzer) {
            Graph::set_loop_unrolling_analyzer(PipelineData::graph(data), analyzer);
            CopyingPhase_ace2::Run(data, temp_zone);
            // When the CopyingPhase finishes, it calls SwapWithCompanion, which resets
            // the current graph's LoopUnrollingAnalyzer (since the old input_graph is
            // now somewhat out-dated).
            // The LoopUnrollingAnalyzer should not be copied to the output_graph during
            // CopyingPhase, since it's refering to the input_graph.
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoopUnrollingPhase {
    pub _empty: u8,
}

impl LoopUnrollingPhase {
    #[inline]
    pub unsafe fn phase_name() -> *const i8 { c"V8.TFTurboshaftLoopUnrolling".as_ptr() }

    #[inline]
    pub unsafe fn synchronization_point_name() -> basic_string_view<i8, char_traits_i8> {
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"TurboshaftLoopUnrolling".as_ptr(),
            __size_: 23,
            _of: std::marker::PhantomData,
        }
    }
}
