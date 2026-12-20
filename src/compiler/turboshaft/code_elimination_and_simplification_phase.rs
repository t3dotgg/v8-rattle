// Copyright 2023 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/turboshaft/code-elimination-and-simplification-phase.cc, src/compiler/turboshaft/code-elimination-and-simplification-phase.h

use crate::lib::string::CharTraitsI8;
use crate::lib::string_view::basic_string_view;
use crate::src::compiler::js_heap_broker::UnparkedScopeIfNeeded;
use crate::src::compiler::turboshaft::block_instrumentation_phase::{PhaseName, Run, SynchronizationPointName};
use crate::src::compiler::turboshaft::copying_phase::CopyingPhaseMaglevAssertTypesReducer;
use crate::src::compiler::turboshaft::phase::PipelineData;
use crate::src::zone::zone::Zone;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeEliminationAndSimplificationPhase {
    pub _empty: u8,
}

impl CodeEliminationAndSimplificationPhase {
    #[inline]
    pub unsafe fn phase_name() -> *const i8 { c"V8.TFTurboshaftCodeEliminationAndSimplification".as_ptr() }

    #[inline]
    pub unsafe fn synchronization_point_name() -> basic_string_view<i8, CharTraitsI8> {
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"TurboshaftCodeEliminationAndSimplification".as_ptr(),
            __size: 42,
            _of: std::marker::PhantomData,
        }
    }
}

impl PhaseName for CodeEliminationAndSimplificationPhase {
    #[inline(always)]
    unsafe fn phase_name() -> *const i8 { CodeEliminationAndSimplificationPhase::phase_name() }
}

impl SynchronizationPointName for CodeEliminationAndSimplificationPhase {
    #[inline(always)]
    unsafe fn synchronization_point_name() -> basic_string_view<i8, CharTraitsI8> {
        CodeEliminationAndSimplificationPhase::synchronization_point_name()
    }
}

impl CodeEliminationAndSimplificationPhase {
    pub unsafe fn run(this: *mut Self, data: *mut PipelineData, temp_zone: *mut Zone) {
        // StoreStoreElimination needs the broken unparked in order to combine
        // consecutive stores of read-only objects (for the RO check).
        rt::object!(scope = UnparkedScopeIfNeeded::construct(PipelineData::broker(data), true));
        // We make sure that DuplicationOptimizationReducer runs after
        // LoadStoreSimplificationReducer, so that it can optimize
        // Loads/Stores produced by LoadStoreSimplificationReducer
        // (which, for simplificy, doesn't use the Assembler helper
        // methods, but only calls Next::ReduceLoad/Store).
        CopyingPhaseMaglevAssertTypesReducer::run(data, temp_zone);
    }
}

impl Run for CodeEliminationAndSimplificationPhase {
    #[inline(always)]
    unsafe fn run(this: *mut Self, data: *mut PipelineData, temp_zone: *mut Zone) {
        CodeEliminationAndSimplificationPhase::run(this, data, temp_zone)
    }
}
