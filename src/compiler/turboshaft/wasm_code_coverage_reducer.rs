// Copyright 2025 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/turboshaft/wasm-code-coverage-reducer.h

use crate::src::compiler::turboshaft::assembler::{
    AssemblerData, AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer, AssemblerOpInterface, Construct,
    Destroy, EmitProjectionReducer, GraphEmitterLateEscapeAnalysisReducerMemoryOptimizationReducer, ReducerBase,
};
use crate::src::compiler::turboshaft::index::{ConstOrVWord32, None_, V, WordWithBits};
use crate::src::compiler::turboshaft::representations::MemoryRepresentation;
use crate::src::compiler::turboshaft::value_numbering_reducer::ValueNumberingReducerLateEscapeAnalysisReducerMemoryOptimizationReducer;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmCodeCoverageReducer {
    pub base: EmitProjectionReducer<ValueNumberingReducerLateEscapeAnalysisReducerMemoryOptimizationReducer>,
}

impl WasmCodeCoverageReducer {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        EmitProjectionReducer::<ValueNumberingReducerLateEscapeAnalysisReducerMemoryOptimizationReducer>::construct::<
            AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer,
            (),
        >(
            this as *mut EmitProjectionReducer<ValueNumberingReducerLateEscapeAnalysisReducerMemoryOptimizationReducer>
        );
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        EmitProjectionReducer::<ValueNumberingReducerLateEscapeAnalysisReducerMemoryOptimizationReducer>::destroy(
            this as *mut EmitProjectionReducer<ValueNumberingReducerLateEscapeAnalysisReducerMemoryOptimizationReducer>,
        );
    }

    #[inline]
    pub unsafe fn asm(this: *mut Self) -> *mut AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer {
        (this as *mut u8).sub(size_of::<AssemblerData>())
            as *mut AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer
    }

    /// Increments a coverage counter at a given address.
    #[inline]
    pub unsafe fn reduce_wasm_inc_coverage_counter(this: *mut Self, address: usize) -> V<None_> {
        let counter_address = AssemblerOpInterface::<
            ReducerBase<GraphEmitterLateEscapeAnalysisReducerMemoryOptimizationReducer>,
        >::word_ptr_constant_late_escape_analysis_reducer(
            &raw mut (*Self::asm(this)).base_reducer_stack
                as *mut AssemblerOpInterface<
                    ReducerBase<GraphEmitterLateEscapeAnalysisReducerMemoryOptimizationReducer>,
                >,
            address,
        );
        let value = V::<WordWithBits<32>>::from_op_index(AssemblerOpInterface::<
            ReducerBase<GraphEmitterLateEscapeAnalysisReducerMemoryOptimizationReducer>,
        >::load_off_heap_i32(
            &raw mut (*Self::asm(this)).base_reducer_stack
                as *mut AssemblerOpInterface<
                    ReducerBase<GraphEmitterLateEscapeAnalysisReducerMemoryOptimizationReducer>,
                >,
            counter_address.base,
            0,
            MemoryRepresentation::uint32(),
        ));
        let incremented_value = AssemblerOpInterface::<
            ReducerBase<GraphEmitterLateEscapeAnalysisReducerMemoryOptimizationReducer>,
        >::word32_add_assembler(
            &raw mut (*Self::asm(this)).base_reducer_stack
                as *mut AssemblerOpInterface<
                    ReducerBase<GraphEmitterLateEscapeAnalysisReducerMemoryOptimizationReducer>,
                >,
            ConstOrVWord32::from_v(value),
            ConstOrVWord32::new(1),
        );
        AssemblerOpInterface::<ReducerBase<GraphEmitterLateEscapeAnalysisReducerMemoryOptimizationReducer>>::store_off_heap(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterLateEscapeAnalysisReducerMemoryOptimizationReducer>>, counter_address.base, incremented_value.base, MemoryRepresentation::uint32(), 0);
        V::invalid()
    }
}

impl Construct<(), (), (), (), (), ()> for WasmCodeCoverageReducer {
    #[inline(always)]
    unsafe fn construct(this: *mut Self) { WasmCodeCoverageReducer::construct(this) }
}

impl Destroy for WasmCodeCoverageReducer {
    #[inline(always)]
    unsafe fn destroy(this: *mut Self) { WasmCodeCoverageReducer::destroy(this) }
}
