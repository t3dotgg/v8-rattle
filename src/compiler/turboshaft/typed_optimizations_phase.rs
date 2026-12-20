// Copyright 2023 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/turboshaft/typed-optimizations-phase.cc, src/compiler/turboshaft/typed-optimizations-phase.h

use crate::lib::__string::char_traits::char_traits_i8;
use crate::lib::string_view::basic_string_view;
use crate::src::base::contextual::ContextualVariable_Scope;
use crate::src::compiler::turboshaft::copying_phase::turboshaft_CopyingPhase_7743b;
use crate::src::compiler::turboshaft::phase::PipelineData;
use crate::src::compiler::turboshaft::type_inference_reducer::{
    TypeInferenceReducerArgs, type_inference_reducer_args_input_graph_typing,
    type_inference_reducer_args_output_graph_typing,
};
use crate::src::zone::zone::Zone;

impl TypedOptimizationsPhase {
    pub unsafe fn Run(this: *mut Self, data: *mut PipelineData, temp_zone: *mut Zone) {
        rt::local!(typing_args, ContextualVariable_Scope<TypeInferenceReducerArgs, TypeInferenceReducerArgs>);
        ContextualVariable_Scope::<TypeInferenceReducerArgs, TypeInferenceReducerArgs>::ctor_InputGraphTyping_5af8(
            typing_args,
            type_inference_reducer_args_input_graph_typing::kPrecise,
            type_inference_reducer_args_output_graph_typing::kNone,
        );
        let _typing_args = rt::guard(typing_args);
        turboshaft_CopyingPhase_7743b::turboshaft_Run_PipelineData_ptr_Zone_ptr_18d82(data, temp_zone);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TypedOptimizationsPhase {
    pub _empty: u8,
}

impl TypedOptimizationsPhase {
    #[inline]
    pub unsafe fn phase_name() -> *const i8 { c"V8.TFTurboshaftTypedOptimizations".as_ptr() }

    #[inline]
    pub unsafe fn synchronization_point_name() -> basic_string_view<i8, char_traits_i8> {
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"TurboshaftTypedOptimizations".as_ptr(),
            __size_: 28,
            _of: std::marker::PhantomData,
        }
    }
}
