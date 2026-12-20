// Copyright 2023 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/turboshaft/type-assertions-phase.cc, src/compiler/turboshaft/type-assertions-phase.h

use crate::lib::__string::char_traits::char_traits_i8;
use crate::lib::string_view::basic_string_view;
use crate::src::base::contextual::ContextualVariable_Scope;
use crate::src::compiler::js_heap_broker::UnparkedScopeIfNeeded;
use crate::src::compiler::turboshaft::copying_phase::turboshaft_CopyingPhase_b9965;
use crate::src::compiler::turboshaft::phase::PipelineData;
use crate::src::compiler::turboshaft::type_inference_reducer::{
    TypeInferenceReducerArgs, type_inference_reducer_args_input_graph_typing,
    type_inference_reducer_args_output_graph_typing,
};
use crate::src::zone::zone::Zone;

impl TypeAssertionsPhase {
    pub unsafe fn Run(this: *mut Self, data: *mut PipelineData, temp_zone: *mut Zone) {
        rt::local!(scope, UnparkedScopeIfNeeded);
        UnparkedScopeIfNeeded::ctor(scope, PipelineData::broker(data), true);
        let _scope = rt::guard(scope);
        rt::local!(typing_args, ContextualVariable_Scope<TypeInferenceReducerArgs, TypeInferenceReducerArgs>);
        ContextualVariable_Scope::<TypeInferenceReducerArgs, TypeInferenceReducerArgs>::ctor_InputGraphTyping_5af8(
            typing_args,
            type_inference_reducer_args_input_graph_typing::kPrecise,
            type_inference_reducer_args_output_graph_typing::kPreserveFromInputGraph,
        );
        let _typing_args = rt::guard(typing_args);
        turboshaft_CopyingPhase_b9965::turboshaft_Run_PipelineData_ptr_Zone_ptr_66ca3(data, temp_zone);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TypeAssertionsPhase {
    pub _empty: u8,
}

impl TypeAssertionsPhase {
    #[inline]
    pub unsafe fn phase_name() -> *const i8 { c"V8.TFTurboshaftTypeAssertions".as_ptr() }

    #[inline]
    pub unsafe fn synchronization_point_name() -> basic_string_view<i8, char_traits_i8> {
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"TurboshaftTypeAssertions".as_ptr(),
            __size_: 24,
            _of: std::marker::PhantomData,
        }
    }
}
