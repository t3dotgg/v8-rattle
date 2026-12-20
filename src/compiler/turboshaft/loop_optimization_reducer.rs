// Copyright 2026 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/turboshaft/loop-optimization-reducer.h

use crate::src::base::logging::check_3;
use crate::src::common::globals::SpeculationMode;
use crate::src::compiler::feedback_source::FeedbackSource;
use crate::src::compiler::js_heap_broker::JSHeapBroker;
use crate::src::compiler::turboshaft::assembler::{
    AssemblerData, AssemblerLoopOptimizationReducer, AssemblerOpInterface, Construct, Destroy, EmitProjectionReducer,
    GraphEmitterLoopOptimizationReducer, ReducerBase,
};
use crate::src::compiler::turboshaft::index::{EagerFrameState, None_, V};
use crate::src::compiler::turboshaft::phase::PipelineData;
use crate::src::compiler::turboshaft::value_numbering_reducer::ValueNumberingReducerLoopOptimizationReducer;
use crate::src::deoptimizer::deoptimize_reason::DeoptimizeReason;
use crate::src::flags::flags::V8_FLAGS;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoopOptimizationReducer {
    pub base: EmitProjectionReducer<ValueNumberingReducerLoopOptimizationReducer>,
    pub data: *mut PipelineData,
}

impl LoopOptimizationReducer {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        EmitProjectionReducer::<ValueNumberingReducerLoopOptimizationReducer>::construct::<
            AssemblerLoopOptimizationReducer,
            (),
        >(this as *mut EmitProjectionReducer<ValueNumberingReducerLoopOptimizationReducer>);
        (*this).data = AssemblerLoopOptimizationReducer::data(Self::asm(this));
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        EmitProjectionReducer::<ValueNumberingReducerLoopOptimizationReducer>::destroy(
            this as *mut EmitProjectionReducer<ValueNumberingReducerLoopOptimizationReducer>,
        );
    }

    #[inline]
    pub unsafe fn asm(this: *mut Self) -> *mut AssemblerLoopOptimizationReducer {
        (this as *mut u8).sub(size_of::<AssemblerData>()) as *mut AssemblerLoopOptimizationReducer
    }

    /// TODO(nicohartmann): This is currently only used for testing. Actual
    /// optimizations will come with following CLs.
    #[inline]
    pub unsafe fn reduce_prepare_for_loop(
        this: *mut Self,
        frame_state: V<EagerFrameState>,
        feedback_source: FeedbackSource,
    ) -> V<None_> {
        check_3!((*V8_FLAGS.p()).turboshaft_loop_optimization, c"v8_flags.turboshaft_loop_optimization");
        if feedback_source.is_valid() {
            let speculation_mode = JSHeapBroker::get_feedback_for_jump_loop(
                PipelineData::broker((*this).data),
                &raw const feedback_source,
            );
            if matches!(speculation_mode, SpeculationMode::AllowSpeculation) {
                // We emit a check here that will always deopt if speculation is enabled
                // and this can be used to test correct behavior of the speculation bit
                // from mjsunit tests.
                AssemblerOpInterface::<ReducerBase<GraphEmitterLoopOptimizationReducer>>::deoptimize_deoptimize_reason(
                    &raw mut (*Self::asm(this)).base_reducer_stack
                        as *mut AssemblerOpInterface<ReducerBase<GraphEmitterLoopOptimizationReducer>>,
                    frame_state,
                    DeoptimizeReason::LoopSpeculationFailed,
                    &raw const feedback_source,
                );
            }
        }
        V::invalid()
    }
}

impl Construct<(), (), (), (), (), ()> for LoopOptimizationReducer {
    #[inline(always)]
    unsafe fn construct(this: *mut Self) { LoopOptimizationReducer::construct(this) }
}

impl Destroy for LoopOptimizationReducer {
    #[inline(always)]
    unsafe fn destroy(this: *mut Self) { LoopOptimizationReducer::destroy(this) }
}
