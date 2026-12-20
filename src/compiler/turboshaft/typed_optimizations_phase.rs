// Copyright 2023 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/turboshaft/typed-optimizations-phase.cc, src/compiler/turboshaft/typed-optimizations-phase.h

use crate::lib::string_view::string_view;
use crate::src::base::contextual::ContextualVariableScope;
use crate::src::compiler::turboshaft::assembler::{
    AssemblerOpInterfaceTypedOptimizationsReducer, AssemblerTypedOptimizationsReducer, EmitProjectionReducer,
};
use crate::src::compiler::turboshaft::copying_phase::CopyingPhase2;
use crate::src::compiler::turboshaft::phase::PipelineData;
use crate::src::compiler::turboshaft::pipelines::{PhaseName, Run, SynchronizationPointName};
use crate::src::compiler::turboshaft::type_inference_reducer::{
    InputGraphTyping, OutputGraphTyping, TypeInferenceReducer, TypeInferenceReducerArgs,
};
use crate::src::compiler::turboshaft::typed_optimizations_reducer::TypedOptimizationsReducer;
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
    pub unsafe fn synchronization_point_name() -> string_view { string_view::of(c"TurboshaftTypedOptimizations") }
}

rt::forward!(TypedOptimizationsPhase as PhaseName: phase_name() -> *const i8 = Self::phase_name);
rt::forward!(TypedOptimizationsPhase as SynchronizationPointName: synchronization_point_name() -> string_view = Self::synchronization_point_name);

impl TypedOptimizationsPhase {
    pub unsafe fn run(this: *mut Self, data: *mut PipelineData, temp_zone: *mut Zone) {
        rt::object!(
            typing_args = ContextualVariableScope::<TypeInferenceReducerArgs, TypeInferenceReducerArgs>::construct(
                InputGraphTyping::Precise,
                OutputGraphTyping::None
            )
        );
        CopyingPhase2::run_pipeline_data::<
            AssemblerTypedOptimizationsReducer,
            TypedOptimizationsReducer,
            TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
            AssemblerTypedOptimizationsReducer,
            (),
            (),
        >(data, temp_zone);
    }
}

rt::forward!(TypedOptimizationsPhase as Run: run(this: *mut Self, data: *mut PipelineData, temp_zone: *mut Zone) = Self::run);
