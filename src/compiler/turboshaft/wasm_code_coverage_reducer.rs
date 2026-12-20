// Copyright 2025 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/turboshaft/wasm-code-coverage-reducer.h

use crate::src::compiler::turboshaft::assembler::{
    AssemblerData, AssemblerOpInterface, Assembler_GraphVisitor_0103, EmitProjectionReducer, GraphEmitter_fd6c,
    ReducerBase,
};
use crate::src::compiler::turboshaft::index::{ConstOrV_Word32_u32, None_, V, WordWithBits};
use crate::src::compiler::turboshaft::representations::MemoryRepresentation;
use crate::src::compiler::turboshaft::value_numbering_reducer::ValueNumberingReducer_60ea;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmCodeCoverageReducer_4963 {
    pub base: EmitProjectionReducer<ValueNumberingReducer_60ea>,
}

impl WasmCodeCoverageReducer_4963 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        EmitProjectionReducer::<ValueNumberingReducer_60ea>::turboshaft_ctor_ed432(
            this as *mut EmitProjectionReducer<ValueNumberingReducer_60ea>,
        );
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        EmitProjectionReducer::<ValueNumberingReducer_60ea>::turboshaft_dtor_73c71(
            this as *mut EmitProjectionReducer<ValueNumberingReducer_60ea>,
        );
    }

    #[inline]
    pub unsafe fn Asm(this: *mut Self) -> *mut Assembler_GraphVisitor_0103 {
        (this as *mut u8).sub(size_of::<AssemblerData>()) as *mut Assembler_GraphVisitor_0103
    }

    /// Increments a coverage counter at a given address.
    #[inline]
    pub unsafe fn ReduceWasmIncCoverageCounter(this: *mut Self, address: usize) -> V<None_> {
        let counter_address =
            AssemblerOpInterface::<ReducerBase<GraphEmitter_fd6c>>::turboshaft_WordPtrConstant_usize_eaee2(
                &raw mut (*Self::Asm(this))
                    .base_GraphVisitor_98b2
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base,
                address,
            );
        let value = V::<WordWithBits<32>>::new_OpIndex(AssemblerOpInterface::<ReducerBase<GraphEmitter_fd6c>>::turboshaft_LoadOffHeap_OpIndex_i32_MemoryRepresentation_adb6f(&raw mut (*Self::Asm(this)).base_GraphVisitor_98b2.base.base.base.base.base.base.base.base.base.base.base.base.base, counter_address.base, 0, MemoryRepresentation::Uint32()));
        let incremented_value = AssemblerOpInterface::<ReducerBase<GraphEmitter_fd6c>>::turboshaft_Word32Add_ConstOrV_Word32_u32_ConstOrV_Word32_u32_22c05(&raw mut (*Self::Asm(this)).base_GraphVisitor_98b2.base.base.base.base.base.base.base.base.base.base.base.base.base, ConstOrV_Word32_u32::new_Word32(value), ConstOrV_Word32_u32::new(1));
        AssemblerOpInterface::<ReducerBase<GraphEmitter_fd6c>>::turboshaft_StoreOffHeap_OpIndex_OpIndex_MemoryRepresentation_i32_865f3(&raw mut (*Self::Asm(this)).base_GraphVisitor_98b2.base.base.base.base.base.base.base.base.base.base.base.base.base, counter_address.base, incremented_value.base, MemoryRepresentation::Uint32(), 0);
        V::<None_>::Invalid()
    }
}
