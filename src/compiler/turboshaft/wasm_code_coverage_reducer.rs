// Copyright 2025 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/turboshaft/wasm-code-coverage-reducer.h

use crate::src::compiler::turboshaft::assembler::{
    AssemblerData, AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer,
    AssemblerOpInterfaceLateEscapeAnalysisReducerMemoryOptimizationReducer, EmitProjectionReducer,
};
use crate::src::compiler::turboshaft::index::{ConstOrV, None_, V, Word32};
use crate::src::compiler::turboshaft::representations::MemoryRepresentation;
use crate::src::compiler::turboshaft::value_numbering_reducer::ValueNumberingReducer;
use rt::{Place as _, Ptr, Text as _};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmCodeCoverageReducer {
    pub base: EmitProjectionReducer<
        ValueNumberingReducer<AssemblerOpInterfaceLateEscapeAnalysisReducerMemoryOptimizationReducer>,
    >,
}

rt::derives!(WasmCodeCoverageReducer, base: EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceLateEscapeAnalysisReducerMemoryOptimizationReducer>>);

impl WasmCodeCoverageReducer {
    #[inline]
    pub unsafe fn construct(&self) {
        EmitProjectionReducer::<
            ValueNumberingReducer<AssemblerOpInterfaceLateEscapeAnalysisReducerMemoryOptimizationReducer>,
        >::construct(self);
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        EmitProjectionReducer::<
            ValueNumberingReducer<AssemblerOpInterfaceLateEscapeAnalysisReducerMemoryOptimizationReducer>,
        >::destroy(self);
    }

    #[inline]
    pub unsafe fn asm(&self) -> Ptr<AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer> {
        self.p().cast::<u8>().sub(size_of::<AssemblerData>()).cast()
    }

    /// Increments a coverage counter at a given address.
    #[inline]
    pub unsafe fn reduce_wasm_inc_coverage_counter(&self, address: usize) -> V<None_> {
        let counter_address = rt::base_after!(
            self.asm(),
            AssemblerData,
            AssemblerOpInterfaceLateEscapeAnalysisReducerMemoryOptimizationReducer
        )
        .word_ptr_constant(address);
        let value = V::<Word32>::from_op_index(
            rt::base_after!(
                self.asm(),
                AssemblerData,
                AssemblerOpInterfaceLateEscapeAnalysisReducerMemoryOptimizationReducer
            )
            .load_off_heap_i32(counter_address.base, 0, MemoryRepresentation::uint32()),
        );
        let incremented_value = rt::base_after!(
            self.asm(),
            AssemblerData,
            AssemblerOpInterfaceLateEscapeAnalysisReducerMemoryOptimizationReducer
        )
        .word32_add(ConstOrV::from_v(value), <ConstOrV<Word32, u32>>::new(1));
        rt::base_after!(
            self.asm(),
            AssemblerData,
            AssemblerOpInterfaceLateEscapeAnalysisReducerMemoryOptimizationReducer
        )
        .store_off_heap(counter_address.base, incremented_value.base, MemoryRepresentation::uint32(), 0);
        V::invalid()
    }
}
