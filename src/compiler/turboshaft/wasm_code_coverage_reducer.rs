// Copyright 2025 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/turboshaft/wasm-code-coverage-reducer.h

use crate::src::compiler::turboshaft::assembler::{
    AssemblerOpInterface_2bb6, Assembler_GraphVisitor_0103, EmitProjectionReducer_dddf,
};
use crate::src::compiler::turboshaft::index::{ConstOrV_Word32_u32, V_None_, V_Word32};
use crate::src::compiler::turboshaft::representations::MemoryRepresentation;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmCodeCoverageReducer_4963 {
    pub base: EmitProjectionReducer_dddf,
}

impl WasmCodeCoverageReducer_4963 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) { EmitProjectionReducer_dddf::ctor(this as *mut EmitProjectionReducer_dddf); }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { EmitProjectionReducer_dddf::dtor(this as *mut EmitProjectionReducer_dddf); }

    #[inline]
    pub unsafe fn Asm(this: *mut Self) -> *mut Assembler_GraphVisitor_0103 {
        (this as *mut u8).sub(32) as *mut Assembler_GraphVisitor_0103
    }

    // Increments a coverage counter at a given address.
    #[inline]
    pub unsafe fn ReduceWasmIncCoverageCounter(this: *mut Self, address: usize) -> V_None_ {
        let counter_address = AssemblerOpInterface_2bb6::WordPtrConstant(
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
        let value = V_Word32::new_OpIndex(AssemblerOpInterface_2bb6::LoadOffHeap_i32(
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
            counter_address.base,
            0,
            MemoryRepresentation::Uint32(),
        ));
        let incremented_value = AssemblerOpInterface_2bb6::Word32Add(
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
            ConstOrV_Word32_u32::new_Word32(value),
            ConstOrV_Word32_u32::new(1),
        );
        AssemblerOpInterface_2bb6::StoreOffHeap(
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
            counter_address.base,
            incremented_value.base,
            MemoryRepresentation::Uint32(),
            0,
        );
        V_None_::Invalid()
    }
}
