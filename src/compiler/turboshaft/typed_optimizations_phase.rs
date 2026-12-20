// Copyright 2023 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/turboshaft/typed-optimizations-phase.cc, src/compiler/turboshaft/typed-optimizations-phase.h

use crate::lib::string_view::string_view;
use crate::src::compiler::turboshaft::copying_phase::CopyingPhase_4336;
use crate::src::compiler::turboshaft::phase::PipelineData;
use crate::src::compiler::turboshaft::type_inference_reducer::{
    type_inference_reducer_args_input_graph_typing, type_inference_reducer_args_output_graph_typing,
};
use crate::src::copies::base::contextual::ContextualVariable_222a_Scope;
use crate::src::zone::zone::Zone;

impl TypedOptimizationsPhase {
    pub unsafe fn Run(this: *mut Self, data: *mut PipelineData, temp_zone: *mut Zone) {
        let mut typing_args = rt::room!(ContextualVariable_222a_Scope);
        ContextualVariable_222a_Scope::ctor_InputGraphTyping_5af8(
            &raw mut typing_args,
            type_inference_reducer_args_input_graph_typing::kPrecise,
            type_inference_reducer_args_output_graph_typing::kNone,
        );
        let _typing_args = rt::guard(&raw mut typing_args);
        CopyingPhase_4336::Run(data, temp_zone);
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
    pub unsafe fn synchronization_point_name() -> string_view {
        string_view { __data_: c"TurboshaftTypedOptimizations".as_ptr(), __size_: 28 }
    }
}
