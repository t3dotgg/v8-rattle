// Copyright 2023 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/turboshaft/type-assertions-phase.cc, src/compiler/turboshaft/type-assertions-phase.h

use crate::lib::string_view::string_view;
use crate::src::compiler::js_heap_broker::UnparkedScopeIfNeeded;
use crate::src::compiler::turboshaft::copying_phase::CopyingPhase_7b84;
use crate::src::compiler::turboshaft::phase::PipelineData;
use crate::src::compiler::turboshaft::type_inference_reducer::{
    type_inference_reducer_args_input_graph_typing, type_inference_reducer_args_output_graph_typing,
};
use crate::src::copies::base::contextual::ContextualVariable_222a_Scope;
use crate::src::zone::zone::Zone;

impl TypeAssertionsPhase {
    pub unsafe fn Run(this: *mut Self, data: *mut PipelineData, temp_zone: *mut Zone) {
        let mut scope = rt::room!(UnparkedScopeIfNeeded);
        UnparkedScopeIfNeeded::ctor(&raw mut scope, PipelineData::broker(data), true);
        let _scope = rt::guard(&raw mut scope);
        let mut typing_args = rt::room!(ContextualVariable_222a_Scope);
        ContextualVariable_222a_Scope::ctor_InputGraphTyping_5af8(
            &raw mut typing_args,
            type_inference_reducer_args_input_graph_typing::kPrecise,
            type_inference_reducer_args_output_graph_typing::kPreserveFromInputGraph,
        );
        let _typing_args = rt::guard(&raw mut typing_args);
        CopyingPhase_7b84::Run(data, temp_zone);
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
    pub unsafe fn synchronization_point_name() -> string_view {
        string_view { __data_: c"TurboshaftTypeAssertions".as_ptr(), __size_: 24 }
    }
}
