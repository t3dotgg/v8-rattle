// Copyright 2023 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/turboshaft/typed-optimizations-phase.cc, src/compiler/turboshaft/typed-optimizations-phase.h

use crate::lib::string_view::string_view;
use crate::src::base::contextual::ContextualVariableScope;
use crate::src::compiler::turboshaft::assembler::AssemblerTypedOptimizationsReducer;
use crate::src::compiler::turboshaft::copying_phase::CopyingPhase2;
use crate::src::compiler::turboshaft::phase::PipelineData;
use crate::src::compiler::turboshaft::type_inference_reducer::{
    InputGraphTyping, OutputGraphTyping, TypeInferenceReducerArgs,
};
use crate::src::compiler::turboshaft::typed_optimizations_reducer::TypedOptimizationsReducer;
use crate::src::zone::zone::Zone;
use rt::{Place as _, Ptr, Text as _};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TypedOptimizationsPhase {
    pub _empty: u8,
}

impl TypedOptimizationsPhase {
    #[inline]
    pub unsafe fn phase_name() -> Ptr<i8> { c"V8.TFTurboshaftTypedOptimizations".p() }

    #[inline]
    pub unsafe fn synchronization_point_name() -> string_view { string_view::of(c"TurboshaftTypedOptimizations") }

    pub unsafe fn run(&self, data: Ptr<PipelineData>, temp_zone: Ptr<Zone>) {
        rt::object!(
            typing_args = ContextualVariableScope::<TypeInferenceReducerArgs, TypeInferenceReducerArgs>::construct(
                InputGraphTyping::Precise,
                OutputGraphTyping::None
            )
        );
        CopyingPhase2::run::<AssemblerTypedOptimizationsReducer, TypedOptimizationsReducer>(data, temp_zone);
    }
}
