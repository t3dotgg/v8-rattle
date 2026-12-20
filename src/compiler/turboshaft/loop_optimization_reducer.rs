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
    AssemblerOpInterface_ac77, Assembler_GraphVisitor_8128, EmitProjectionReducer_6540,
};
use crate::src::compiler::turboshaft::index::{V_EagerFrameState, V_None_};
use crate::src::compiler::turboshaft::phase::PipelineData;
use crate::src::deoptimizer::deoptimize_reason::deoptimize_reason;
use crate::src::flags::flags::v8_flags;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoopOptimizationReducer_e641 {
    pub base: EmitProjectionReducer_6540,
    pub data_: *mut PipelineData,
}

impl LoopOptimizationReducer_e641 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        EmitProjectionReducer_6540::ctor(this as *mut EmitProjectionReducer_6540);
        (*this).data_ = Assembler_GraphVisitor_8128::data(Self::Asm(this));
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { EmitProjectionReducer_6540::dtor(this as *mut EmitProjectionReducer_6540); }

    #[inline]
    pub unsafe fn Asm(this: *mut Self) -> *mut Assembler_GraphVisitor_8128 {
        (this as *mut u8).sub(32) as *mut Assembler_GraphVisitor_8128
    }

    // TODO(nicohartmann): This is currently only used for testing. Actual
    // optimizations will come with following CLs.
    #[inline]
    pub unsafe fn ReducePrepareForLoop(
        this: *mut Self,
        frame_state: V_EagerFrameState,
        feedback_source: FeedbackSource,
    ) -> V_None_ {
        rt::check!(
            (*v8_flags.p()).turboshaft_loop_optimization.to_bool(),
            V8_Fatal,
            c"v8_flags.turboshaft_loop_optimization"
        );
        if feedback_source.IsValid() {
            let speculation_mode =
                JSHeapBroker::GetFeedbackForJumpLoop(PipelineData::broker((*this).data_), &raw const feedback_source);
            if speculation_mode == speculation_mode::kAllowSpeculation {
                AssemblerOpInterface_ac77::Deoptimize_DeoptimizeReason(
                    &raw mut (*Self::Asm(this)).base_GraphVisitor_1f8f.base.base.base.base.base.base.base.base,
                    frame_state,
                    deoptimize_reason::kLoopSpeculationFailed,
                    &raw const feedback_source,
                );
            }
        }
        V_None_::Invalid()
    }
}
