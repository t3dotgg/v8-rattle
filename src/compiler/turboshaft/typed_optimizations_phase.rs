// Copyright 2023 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/turboshaft/typed-optimizations-phase.cc, src/compiler/turboshaft/typed-optimizations-phase.h

use crate::lib::string::CharTraitsI8;
use crate::lib::string_view::basic_string_view;
use crate::src::base::contextual::ContextualVariableScope;
use crate::src::compiler::turboshaft::block_instrumentation_phase::{PhaseName, Run, SynchronizationPointName};
use crate::src::compiler::turboshaft::copying_phase::CopyingPhase_4;
use crate::src::compiler::turboshaft::phase::PipelineData;
use crate::src::compiler::turboshaft::type_inference_reducer::{
    InputGraphTyping, OutputGraphTyping, TypeInferenceReducerArgs,
};
use crate::src::zone::zone::Zone;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TypedOptimizationsPhase {
    pub _empty: u8,
}

impl TypedOptimizationsPhase {
    #[inline]
    pub unsafe fn phase_name() -> *const i8 { c"V8.TFTurboshaftTypedOptimizations".as_ptr() }

    #[inline]
    pub unsafe fn synchronization_point_name() -> basic_string_view<i8, CharTraitsI8> {
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"TurboshaftTypedOptimizations".as_ptr(),
            __size: 28,
            _of: std::marker::PhantomData,
        }
    }
}

impl PhaseName for TypedOptimizationsPhase {
    #[inline(always)]
    unsafe fn phase_name() -> *const i8 { TypedOptimizationsPhase::phase_name() }
}

impl SynchronizationPointName for TypedOptimizationsPhase {
    #[inline(always)]
    unsafe fn synchronization_point_name() -> basic_string_view<i8, CharTraitsI8> {
        TypedOptimizationsPhase::synchronization_point_name()
    }
}

impl TypedOptimizationsPhase {
    pub unsafe fn run(this: *mut Self, data: *mut PipelineData, temp_zone: *mut Zone) {
        rt::object!(typing_args = ContextualVariableScope::<TypeInferenceReducerArgs, TypeInferenceReducerArgs>::construct_input_graph_typing(InputGraphTyping::Precise, OutputGraphTyping::None));
        CopyingPhase_4::run_typed_optimizations_reducer(data, temp_zone);
    }
}

impl Run for TypedOptimizationsPhase {
    #[inline(always)]
    unsafe fn run(this: *mut Self, data: *mut PipelineData, temp_zone: *mut Zone) {
        TypedOptimizationsPhase::run(this, data, temp_zone)
    }
}
