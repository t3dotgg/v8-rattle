// Copyright 2023 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/turboshaft/type-assertions-phase.cc, src/compiler/turboshaft/type-assertions-phase.h

use crate::lib::string::CharTraitsI8;
use crate::lib::string_view::basic_string_view;
use crate::src::base::contextual::ContextualVariableScope;
use crate::src::compiler::js_heap_broker::UnparkedScopeIfNeeded;
use crate::src::compiler::turboshaft::block_instrumentation_phase::{PhaseName, Run, SynchronizationPointName};
use crate::src::compiler::turboshaft::copying_phase::CopyingPhase_3;
use crate::src::compiler::turboshaft::phase::PipelineData;
use crate::src::compiler::turboshaft::type_inference_reducer::{
    InputGraphTyping, OutputGraphTyping, TypeInferenceReducerArgs,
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
    pub unsafe fn synchronization_point_name() -> basic_string_view<i8, CharTraitsI8> {
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"TurboshaftTypeAssertions".as_ptr(),
            __size: 24,
            _of: std::marker::PhantomData,
        }
    }
}

impl PhaseName for TypeAssertionsPhase {
    #[inline(always)]
    unsafe fn phase_name() -> *const i8 { TypeAssertionsPhase::phase_name() }
}

impl SynchronizationPointName for TypeAssertionsPhase {
    #[inline(always)]
    unsafe fn synchronization_point_name() -> basic_string_view<i8, CharTraitsI8> {
        TypeAssertionsPhase::synchronization_point_name()
    }
}

impl TypeAssertionsPhase {
    pub unsafe fn run(this: *mut Self, data: *mut PipelineData, temp_zone: *mut Zone) {
        rt::object!(scope = UnparkedScopeIfNeeded::construct(PipelineData::broker(data), true));
        rt::object!(typing_args = ContextualVariableScope::<TypeInferenceReducerArgs, TypeInferenceReducerArgs>::construct_input_graph_typing(InputGraphTyping::Precise, OutputGraphTyping::PreserveFromInputGraph));
        CopyingPhase_3::run_assert_types_reducer(data, temp_zone);
    }
}

impl Run for TypeAssertionsPhase {
    #[inline(always)]
    unsafe fn run(this: *mut Self, data: *mut PipelineData, temp_zone: *mut Zone) {
        TypeAssertionsPhase::run(this, data, temp_zone)
    }
}
