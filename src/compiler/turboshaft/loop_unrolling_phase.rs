// Copyright 2023 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/turboshaft/loop-unrolling-phase.cc, src/compiler/turboshaft/loop-unrolling-phase.h

use crate::lib::string::CharTraitsI8;
use crate::lib::string_view::basic_string_view;
use crate::src::compiler::turboshaft::block_instrumentation_phase::{PhaseName, Run, SynchronizationPointName};
use crate::src::compiler::turboshaft::copying_phase::CopyingPhaseLoopStackCheckElisionReducer;
use crate::src::compiler::turboshaft::graph::Graph;
use crate::src::compiler::turboshaft::loop_unrolling_reducer::LoopUnrollingAnalyzer;
use crate::src::compiler::turboshaft::phase::PipelineData;
use crate::src::zone::zone::Zone;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoopUnrollingPhase {
    pub _empty: u8,
}

impl LoopUnrollingPhase {
    #[inline]
    pub unsafe fn phase_name() -> *const i8 { c"V8.TFTurboshaftLoopUnrolling".as_ptr() }

    #[inline]
    pub unsafe fn synchronization_point_name() -> basic_string_view<i8, CharTraitsI8> {
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"TurboshaftLoopUnrolling".as_ptr(),
            __size: 23,
            _of: std::marker::PhantomData,
        }
    }
}

impl PhaseName for LoopUnrollingPhase {
    #[inline(always)]
    unsafe fn phase_name() -> *const i8 { LoopUnrollingPhase::phase_name() }
}

impl SynchronizationPointName for LoopUnrollingPhase {
    #[inline(always)]
    unsafe fn synchronization_point_name() -> basic_string_view<i8, CharTraitsI8> {
        LoopUnrollingPhase::synchronization_point_name()
    }
}

impl LoopUnrollingPhase {
    pub unsafe fn run(this: *mut Self, data: *mut PipelineData, temp_zone: *mut Zone) {
        rt::object!(
            analyzer =
                LoopUnrollingAnalyzer::construct(temp_zone, PipelineData::graph(data), PipelineData::is_wasm(data))
        );
        if LoopUnrollingAnalyzer::can_unroll_at_least_one_loop(analyzer) {
            Graph::set_loop_unrolling_analyzer(PipelineData::graph(data), analyzer);
            CopyingPhaseLoopStackCheckElisionReducer::run(data, temp_zone);
            // When the CopyingPhase finishes, it calls swap_with_companion, which resets
            // the current graph's LoopUnrollingAnalyzer (since the old input_graph is
            // now somewhat out-dated).
            // The LoopUnrollingAnalyzer should not be copied to the output_graph during
            // CopyingPhase, since it's refering to the input_graph.
        }
    }
}

impl Run for LoopUnrollingPhase {
    #[inline(always)]
    unsafe fn run(this: *mut Self, data: *mut PipelineData, temp_zone: *mut Zone) {
        LoopUnrollingPhase::run(this, data, temp_zone)
    }
}
