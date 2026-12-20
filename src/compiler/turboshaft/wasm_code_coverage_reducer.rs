// Copyright 2025 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/turboshaft/wasm-code-coverage-reducer.h

use crate::src::compiler::turboshaft::assembler::{
    AssemblerData, AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer,
    AssemblerOpInterfaceLateEscapeAnalysisReducerMemoryOptimizationReducer, EmitProjectionReducer,
};
use crate::src::compiler::turboshaft::branch_elimination_reducer::{Construct, Destroy};
use crate::src::compiler::turboshaft::index::{ConstOrV, None_, V, Word32};
use crate::src::compiler::turboshaft::representations::MemoryRepresentation;
use crate::src::compiler::turboshaft::value_numbering_reducer::ValueNumberingReducer;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmCodeCoverageReducer {
    pub base: EmitProjectionReducer<
        ValueNumberingReducer<AssemblerOpInterfaceLateEscapeAnalysisReducerMemoryOptimizationReducer>,
    >,
}

impl WasmCodeCoverageReducer {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        EmitProjectionReducer::<
            ValueNumberingReducer<AssemblerOpInterfaceLateEscapeAnalysisReducerMemoryOptimizationReducer>,
        >::construct::<AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer, ()>(
            this as *mut EmitProjectionReducer<
                ValueNumberingReducer<AssemblerOpInterfaceLateEscapeAnalysisReducerMemoryOptimizationReducer>,
            >,
        );
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        EmitProjectionReducer::<
            ValueNumberingReducer<AssemblerOpInterfaceLateEscapeAnalysisReducerMemoryOptimizationReducer>,
        >::destroy(
            this as *mut EmitProjectionReducer<
                ValueNumberingReducer<AssemblerOpInterfaceLateEscapeAnalysisReducerMemoryOptimizationReducer>,
            >,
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
        let counter_address = AssemblerOpInterfaceLateEscapeAnalysisReducerMemoryOptimizationReducer::word_ptr_constant::<
            (),
            (),
            (),
            (),
        >(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), address);
        let value = V::<Word32>::from_op_index(
            AssemblerOpInterfaceLateEscapeAnalysisReducerMemoryOptimizationReducer::load_off_heap_i32(
                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                counter_address.base,
                0,
                MemoryRepresentation::uint32(),
            ),
        );
        let incremented_value = AssemblerOpInterfaceLateEscapeAnalysisReducerMemoryOptimizationReducer::word32_add(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            ConstOrV::<Word32, u32>::from_v(value),
            ConstOrV::<Word32, u32>::new(1),
        );
        AssemblerOpInterfaceLateEscapeAnalysisReducerMemoryOptimizationReducer::store_off_heap(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            counter_address.base,
            incremented_value.base,
            MemoryRepresentation::uint32(),
            0,
        );
        V::invalid()
    }
}

rt::forward!(WasmCodeCoverageReducer as Construct<(), (), (), (), (), (), (), (), (), ()>: construct(this: *mut Self) = Self::construct);
rt::forward!(WasmCodeCoverageReducer as Destroy: destroy(this: *mut Self) = Self::destroy);
