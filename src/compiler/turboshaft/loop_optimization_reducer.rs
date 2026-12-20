// Copyright 2026 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/turboshaft/loop-optimization-reducer.h

use crate::src::base::logging::V8_Fatal;
use crate::src::common::globals::speculation_mode;
use crate::src::compiler::feedback_source::FeedbackSource;
use crate::src::compiler::js_heap_broker::JSHeapBroker;
use crate::src::compiler::turboshaft::assembler::{
    AssemblerData, AssemblerOpInterface, Assembler_GraphVisitor_8128, EmitProjectionReducer, GraphEmitter_924c,
    ReducerBase,
};
use crate::src::compiler::turboshaft::index::{EagerFrameState, None_, V};
use crate::src::compiler::turboshaft::phase::PipelineData;
use crate::src::compiler::turboshaft::value_numbering_reducer::ValueNumberingReducer_d082;
use crate::src::deoptimizer::deoptimize_reason::deoptimize_reason;
use crate::src::flags::flags::v8_flags;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoopOptimizationReducer_e641 {
    pub base: EmitProjectionReducer<ValueNumberingReducer_d082>,
    pub data_: *mut PipelineData,
}

impl LoopOptimizationReducer_e641 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        EmitProjectionReducer::<ValueNumberingReducer_d082>::turboshaft_ctor_0eee4(
            this as *mut EmitProjectionReducer<ValueNumberingReducer_d082>,
        );
        (*this).data_ = Assembler_GraphVisitor_8128::data(Self::Asm(this));
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        EmitProjectionReducer::<ValueNumberingReducer_d082>::turboshaft_dtor_73c71(
            this as *mut EmitProjectionReducer<ValueNumberingReducer_d082>,
        );
    }

    #[inline]
    pub unsafe fn Asm(this: *mut Self) -> *mut Assembler_GraphVisitor_8128 {
        (this as *mut u8).sub(size_of::<AssemblerData>()) as *mut Assembler_GraphVisitor_8128
    }

    /// TODO(nicohartmann): This is currently only used for testing. Actual
    /// optimizations will come with following CLs.
    #[inline]
    pub unsafe fn ReducePrepareForLoop(
        this: *mut Self,
        frame_state: V<EagerFrameState>,
        feedback_source: FeedbackSource,
    ) -> V<None_> {
        rt::check!(
            (*v8_flags.p()).turboshaft_loop_optimization.to_bool(),
            V8_Fatal,
            c"v8_flags.turboshaft_loop_optimization"
        );
        if feedback_source.IsValid() {
            let speculation_mode =
                JSHeapBroker::GetFeedbackForJumpLoop(PipelineData::broker((*this).data_), &raw const feedback_source);
            if speculation_mode == speculation_mode::kAllowSpeculation {
                // We emit a check here that will always deopt if speculation is enabled
                // and this can be used to test correct behavior of the speculation bit
                // from mjsunit tests.
                AssemblerOpInterface::<ReducerBase<GraphEmitter_924c>>::turboshaft_Deoptimize_V_EagerFrameState_DeoptimizeReason_FeedbackSour_42531(&raw mut (*Self::Asm(this)).base_GraphVisitor_1f8f.base.base.base.base.base.base.base.base, frame_state, deoptimize_reason::kLoopSpeculationFailed, &raw const feedback_source);
            }
        }
        V::<None_>::Invalid()
    }
}
