// Copyright 2026 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/turboshaft/loop-optimization-reducer.h

use crate::src::base::logging::check_3;
use crate::src::common::globals::SpeculationMode;
use crate::src::compiler::feedback_source::FeedbackSource;
use crate::src::compiler::turboshaft::assembler::{
    AssemblerData, AssemblerLoopOptimizationReducer, AssemblerOpInterfaceLoopOptimizationReducer, EmitProjectionReducer,
};
use crate::src::compiler::turboshaft::index::{EagerFrameState, None_, V};
use crate::src::compiler::turboshaft::phase::PipelineData;
use crate::src::compiler::turboshaft::value_numbering_reducer::ValueNumberingReducer;
use crate::src::deoptimizer::deoptimize_reason::DeoptimizeReason;
use crate::src::flags::flags::V8_FLAGS;
use rt::{Place as _, Ptr, Text as _};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoopOptimizationReducer {
    pub base: EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceLoopOptimizationReducer>>,
    pub data: Ptr<PipelineData>,
}

rt::derives!(LoopOptimizationReducer, base: EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceLoopOptimizationReducer>>);

impl LoopOptimizationReducer {
    #[inline]
    pub unsafe fn construct(&self) {
        EmitProjectionReducer::<ValueNumberingReducer<AssemblerOpInterfaceLoopOptimizationReducer>>::construct(self);
        self.m().data = self.asm().data();
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        EmitProjectionReducer::<ValueNumberingReducer<AssemblerOpInterfaceLoopOptimizationReducer>>::destroy(self);
    }

    #[inline]
    pub unsafe fn asm(&self) -> Ptr<AssemblerLoopOptimizationReducer> {
        self.p().cast::<u8>().sub(size_of::<AssemblerData>()).cast()
    }

    /// TODO(nicohartmann): This is currently only used for testing. Actual
    /// optimizations will come with following CLs.
    #[inline]
    pub unsafe fn reduce_prepare_for_loop(
        &self,
        frame_state: V<EagerFrameState>,
        feedback_source: FeedbackSource,
    ) -> V<None_> {
        check_3!(V8_FLAGS.turboshaft_loop_optimization, c"v8_flags.turboshaft_loop_optimization");
        if feedback_source.is_valid() {
            let speculation_mode = self.data.broker().get_feedback_for_jump_loop(feedback_source.p());
            if matches!(speculation_mode, SpeculationMode::AllowSpeculation) {
                // We emit a check here that will always deopt if speculation is enabled
                // and this can be used to test correct behavior of the speculation bit
                // from mjsunit tests.
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceLoopOptimizationReducer)
                    .deoptimize_deoptimize_reason(
                        frame_state,
                        DeoptimizeReason::LoopSpeculationFailed,
                        feedback_source.p(),
                    );
            }
        }
        V::invalid()
    }
}
