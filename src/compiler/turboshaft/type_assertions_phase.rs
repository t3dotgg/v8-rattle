// Copyright 2023 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/turboshaft/type-assertions-phase.cc, src/compiler/turboshaft/type-assertions-phase.h

use crate::lib::string_view::string_view;
use crate::src::base::contextual::ContextualVariableScope;
use crate::src::compiler::js_heap_broker::UnparkedScopeIfNeeded;
use crate::src::compiler::turboshaft::assembler::{AssemblerAssertTypesReducer, AssemblerOpInterfaceAssertTypesReducer};
use crate::src::compiler::turboshaft::assert_types_reducer::AssertTypesReducer;
use crate::src::compiler::turboshaft::copying_phase::CopyingPhase;
use crate::src::compiler::turboshaft::phase::PipelineData;
use crate::src::compiler::turboshaft::pipelines::{PhaseName, Run, SynchronizationPointName};
use crate::src::compiler::turboshaft::type_inference_reducer::{
    InputGraphTyping, OutputGraphTyping, TypeInferenceReducer, TypeInferenceReducerArgs,
};
use crate::src::zone::zone::Zone;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TypeAssertionsPhase {
    pub _empty: u8,
}

impl TypeAssertionsPhase {
    #[inline]
    pub unsafe fn phase_name() -> *const i8 { c"V8.TFTurboshaftTypeAssertions".as_ptr() }

    #[inline]
    pub unsafe fn synchronization_point_name() -> string_view { string_view::of(c"TurboshaftTypeAssertions") }
}

rt::forward!(TypeAssertionsPhase as PhaseName: phase_name() -> *const i8 = Self::phase_name);
rt::forward!(TypeAssertionsPhase as SynchronizationPointName: synchronization_point_name() -> string_view = Self::synchronization_point_name);

impl TypeAssertionsPhase {
    pub unsafe fn run(this: *mut Self, data: *mut PipelineData, temp_zone: *mut Zone) {
        rt::object!(scope = UnparkedScopeIfNeeded::construct(PipelineData::broker(data), true));
        rt::object!(
            typing_args = ContextualVariableScope::<TypeInferenceReducerArgs, TypeInferenceReducerArgs>::construct(
                InputGraphTyping::Precise,
                OutputGraphTyping::PreserveFromInputGraph
            )
        );
        CopyingPhase::run::<
            AssemblerAssertTypesReducer,
            AssertTypesReducer,
            TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>,
            AssemblerAssertTypesReducer,
            (),
            (),
            (),
            (),
        >(data, temp_zone);
    }
}

rt::forward!(TypeAssertionsPhase as Run: run(this: *mut Self, data: *mut PipelineData, temp_zone: *mut Zone) = Self::run);
