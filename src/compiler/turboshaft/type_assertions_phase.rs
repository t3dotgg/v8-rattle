// Copyright 2023 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/turboshaft/type-assertions-phase.cc, src/compiler/turboshaft/type-assertions-phase.h

use crate::lib::string_view::string_view;
use crate::src::base::contextual::ContextualVariableScope;
use crate::src::compiler::js_heap_broker::UnparkedScopeIfNeeded;
use crate::src::compiler::turboshaft::assembler::AssemblerAssertTypesReducer;
use crate::src::compiler::turboshaft::assert_types_reducer::AssertTypesReducer;
use crate::src::compiler::turboshaft::copying_phase::CopyingPhase;
use crate::src::compiler::turboshaft::phase::PipelineData;
use crate::src::compiler::turboshaft::type_inference_reducer::{
    InputGraphTyping, OutputGraphTyping, TypeInferenceReducerArgs,
};
use crate::src::zone::zone::Zone;
use rt::{Place as _, Ptr, Text as _};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TypeAssertionsPhase {
    pub _empty: u8,
}

impl TypeAssertionsPhase {
    #[inline]
    pub unsafe fn phase_name() -> Ptr<i8> { c"V8.TFTurboshaftTypeAssertions".p() }

    #[inline]
    pub unsafe fn synchronization_point_name() -> string_view { string_view::of(c"TurboshaftTypeAssertions") }

    pub unsafe fn run(&self, data: Ptr<PipelineData>, temp_zone: Ptr<Zone>) {
        rt::object!(scope = UnparkedScopeIfNeeded::construct(data.broker(), true));
        rt::object!(
            typing_args = ContextualVariableScope::<TypeInferenceReducerArgs, TypeInferenceReducerArgs>::construct(
                InputGraphTyping::Precise,
                OutputGraphTyping::PreserveFromInputGraph
            )
        );
        CopyingPhase::run::<AssemblerAssertTypesReducer, AssertTypesReducer>(data, temp_zone);
    }
}
