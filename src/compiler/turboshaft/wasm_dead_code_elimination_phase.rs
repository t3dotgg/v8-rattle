// Copyright 2023 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/turboshaft/wasm-dead-code-elimination-phase.cc, src/compiler/turboshaft/wasm-dead-code-elimination-phase.h

use crate::lib::__string::char_traits::char_traits_i8;
use crate::lib::string_view::basic_string_view;
use crate::src::compiler::js_heap_broker::UnparkedScopeIfNeeded;
use crate::src::compiler::turboshaft::copying_phase::turboshaft_CopyingPhase_d9921;
use crate::src::compiler::turboshaft::phase::PipelineData;
use crate::src::zone::zone::Zone;

impl WasmDeadCodeEliminationPhase {
    pub unsafe fn Run(this: *mut Self, data: *mut PipelineData, temp_zone: *mut Zone) {
        rt::local!(scope, UnparkedScopeIfNeeded);
        UnparkedScopeIfNeeded::ctor(scope, PipelineData::broker(data), false);
        let _scope = rt::guard(scope);
        // The value numbering ensures that load with similar patterns in the complex
        // loads can share those calculations.
        // We make sure that DuplicationOptimizationReducer runs after
        // LoadStoreSimplificationReducer, so that it can optimize
        // Loads/Stores produced by LoadStoreSimplificationReducer
        // (which, for simplificy, doesn't use the Assembler helper
        // methods, but only calls Next::ReduceLoad/Store).
        turboshaft_CopyingPhase_d9921::turboshaft_Run_PipelineData_ptr_Zone_ptr_555fe(data, temp_zone);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmDeadCodeEliminationPhase {
    pub _empty: u8,
}

impl WasmDeadCodeEliminationPhase {
    #[inline]
    pub unsafe fn phase_name() -> *const i8 { c"V8.TFTurboshaftWasmDeadCodeElimination".as_ptr() }

    #[inline]
    pub unsafe fn synchronization_point_name() -> basic_string_view<i8, char_traits_i8> {
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"TurboshaftWasmDeadCodeElimination".as_ptr(),
            __size_: 33,
            _of: std::marker::PhantomData,
        }
    }
}
