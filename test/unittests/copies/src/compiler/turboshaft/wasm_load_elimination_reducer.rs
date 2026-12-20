// Copyright 2023 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/turboshaft/wasm-load-elimination-reducer.h

use crate::src::compiler::turboshaft::index::OpIndex;
use crate::src::compiler::turboshaft::operations::{
    AnyConvertExternOp, ArrayLengthOp, StringAsWtf16Op, StringPrepareForGetCodeUnitOp, StructGetOp, StructSetOp,
};
use crate::src::compiler::turboshaft::wasm_load_elimination_reducer::WasmLoadEliminationAnalyzer;
use crate::src::flags::flags::v8_flags;
use crate::test_::unittests::copies::src::compiler::turboshaft::assembler::{
    AssemblerOpInterface_5c68, Assembler_GraphVisitor_d259, EmitProjectionReducer_a2c5,
};
use crate::test_::unittests::copies::src::compiler::turboshaft::copying_phase::GraphVisitor_4c4c;
use crate::test_::unittests::copies::src::compiler::turboshaft::uniform_reducer_adapter::UniformReducerAdapter_09ef;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmLoadEliminationReducer_d31f {
    pub base: EmitProjectionReducer_a2c5,
    pub analyzer_: WasmLoadEliminationAnalyzer,
}

impl WasmLoadEliminationReducer_d31f {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        EmitProjectionReducer_a2c5::ctor(this as *mut EmitProjectionReducer_a2c5);
        WasmLoadEliminationAnalyzer::ctor(
            &raw mut (*this).analyzer_,
            Assembler_GraphVisitor_d259::data(Self::Asm(this)),
            Assembler_GraphVisitor_d259::modifiable_input_graph(Self::Asm(this)),
            Assembler_GraphVisitor_d259::phase_zone(Self::Asm(this)),
        );
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WasmLoadEliminationAnalyzer::dtor(&raw mut (*this).analyzer_);
        EmitProjectionReducer_a2c5::dtor(this as *mut EmitProjectionReducer_a2c5);
    }

    #[inline]
    pub unsafe fn Asm(this: *mut Self) -> *mut Assembler_GraphVisitor_d259 {
        (this as *mut u8).sub(32) as *mut Assembler_GraphVisitor_d259
    }

    #[inline]
    pub unsafe fn Analyze(this: *mut Self) {
        if (*v8_flags.p()).turboshaft_wasm_load_elimination.to_bool() {
            WasmLoadEliminationAnalyzer::Run(&raw mut (*this).analyzer_);
        }
    }

    #[inline]
    pub unsafe fn ReduceInputGraphArrayLength(this: *mut Self, ig_index: OpIndex, op: *const ArrayLengthOp) -> OpIndex {
        if (*v8_flags.p()).turboshaft_wasm_load_elimination.to_bool() {
            let ig_replacement_index = WasmLoadEliminationAnalyzer::Replacement(&raw mut (*this).analyzer_, ig_index);
            if ig_replacement_index.valid() {
                let replacement = GraphVisitor_4c4c::MapToNewGraph_0(
                    &raw mut (*Self::Asm(this)).base_GraphVisitor_4c4c,
                    ig_replacement_index,
                    -1,
                );
                return replacement;
            }
        }
        UniformReducerAdapter_09ef::ReduceInputGraphArrayLength(this as *mut UniformReducerAdapter_09ef, ig_index, op)
    }

    #[inline]
    pub unsafe fn ReduceInputGraphStringAsWtf16(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const StringAsWtf16Op,
    ) -> OpIndex {
        if (*v8_flags.p()).turboshaft_wasm_load_elimination.to_bool() {
            let ig_replacement_index = WasmLoadEliminationAnalyzer::Replacement(&raw mut (*this).analyzer_, ig_index);
            if ig_replacement_index.valid() {
                let replacement = GraphVisitor_4c4c::MapToNewGraph_0(
                    &raw mut (*Self::Asm(this)).base_GraphVisitor_4c4c,
                    ig_replacement_index,
                    -1,
                );
                return replacement;
            }
        }
        UniformReducerAdapter_09ef::ReduceInputGraphStringAsWtf16(this as *mut UniformReducerAdapter_09ef, ig_index, op)
    }

    #[inline]
    pub unsafe fn ReduceInputGraphStringPrepareForGetCodeUnit(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const StringPrepareForGetCodeUnitOp,
    ) -> OpIndex {
        if (*v8_flags.p()).turboshaft_wasm_load_elimination.to_bool() {
            let ig_replacement_index = WasmLoadEliminationAnalyzer::Replacement(&raw mut (*this).analyzer_, ig_index);
            if ig_replacement_index.valid() {
                let replacement = GraphVisitor_4c4c::MapToNewGraph_0(
                    &raw mut (*Self::Asm(this)).base_GraphVisitor_4c4c,
                    ig_replacement_index,
                    -1,
                );
                return replacement;
            }
        }
        UniformReducerAdapter_09ef::ReduceInputGraphStringPrepareForGetCodeUnit(
            this as *mut UniformReducerAdapter_09ef,
            ig_index,
            op,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphAnyConvertExtern(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const AnyConvertExternOp,
    ) -> OpIndex {
        if (*v8_flags.p()).turboshaft_wasm_load_elimination.to_bool() {
            let ig_replacement_index = WasmLoadEliminationAnalyzer::Replacement(&raw mut (*this).analyzer_, ig_index);
            if ig_replacement_index.valid() {
                let replacement = GraphVisitor_4c4c::MapToNewGraph_0(
                    &raw mut (*Self::Asm(this)).base_GraphVisitor_4c4c,
                    ig_replacement_index,
                    -1,
                );
                return replacement;
            }
        }
        UniformReducerAdapter_09ef::ReduceInputGraphAnyConvertExtern(
            this as *mut UniformReducerAdapter_09ef,
            ig_index,
            op,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphStructGet(this: *mut Self, ig_index: OpIndex, op: *const StructGetOp) -> OpIndex {
        // Atomic loads are never eliminated (not even on unshared objects).
        if (*v8_flags.p()).turboshaft_wasm_load_elimination.to_bool() && !StructGetOp::is_atomic(op) {
            let ig_replacement_index = WasmLoadEliminationAnalyzer::Replacement(&raw mut (*this).analyzer_, ig_index);
            if ig_replacement_index.valid() {
                let replacement = GraphVisitor_4c4c::MapToNewGraph_0(
                    &raw mut (*Self::Asm(this)).base_GraphVisitor_4c4c,
                    ig_replacement_index,
                    -1,
                );
                return replacement;
            }
        }
        UniformReducerAdapter_09ef::ReduceInputGraphStructGet(this as *mut UniformReducerAdapter_09ef, ig_index, op)
    }

    #[inline]
    pub unsafe fn ReduceInputGraphStructSet(this: *mut Self, ig_index: OpIndex, op: *const StructSetOp) -> OpIndex {
        if (*v8_flags.p()).turboshaft_wasm_load_elimination.to_bool() {
            let ig_replacement_index = WasmLoadEliminationAnalyzer::Replacement(&raw mut (*this).analyzer_, ig_index);
            if ig_replacement_index.valid() {
                AssemblerOpInterface_5c68::Unreachable(
                    &raw mut (*Self::Asm(this)).base_GraphVisitor_4c4c.base.base.base.base.base.base.base,
                );
                return OpIndex::Invalid();
            }
        }
        UniformReducerAdapter_09ef::ReduceInputGraphStructSet(this as *mut UniformReducerAdapter_09ef, ig_index, op)
    }
}
