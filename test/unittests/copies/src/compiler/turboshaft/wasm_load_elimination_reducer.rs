// Copyright 2023 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/turboshaft/wasm-load-elimination-reducer.h

use crate::src::compiler::turboshaft::assembler::{
    AssemblerOpInterface, EmitProjectionReducer_a2c5, GraphEmitter_4d23, ReducerBase,
};
use crate::src::compiler::turboshaft::copying_phase::GraphVisitor;
use crate::src::compiler::turboshaft::index::OpIndex;
use crate::src::compiler::turboshaft::operations::{
    AnyConvertExternOp, ArrayLengthOp, StringAsWtf16Op, StringPrepareForGetCodeUnitOp, StructGetOp, StructSetOp,
};
use crate::src::compiler::turboshaft::uniform_reducer_adapter::UniformReducerAdapter_09ef;
use crate::src::compiler::turboshaft::wasm_load_elimination_reducer::{
    WasmLoadEliminationAnalyzer, WasmLoadEliminationReducer,
};
use crate::src::flags::flags::v8_flags;
use crate::test_::unittests::copies::src::compiler::turboshaft::assembler::Assembler_GraphVisitor_d259;

impl WasmLoadEliminationReducer<EmitProjectionReducer_a2c5> {
    #[inline]
    pub unsafe fn turboshaft_ctor_0daf0(this: *mut Self) {
        EmitProjectionReducer_a2c5::turboshaft_ctor_53547(this as *mut EmitProjectionReducer_a2c5);
        WasmLoadEliminationAnalyzer::ctor(
            &raw mut (*this).analyzer_,
            Assembler_GraphVisitor_d259::data(Self::Asm::<Assembler_GraphVisitor_d259>(this)),
            Assembler_GraphVisitor_d259::modifiable_input_graph(Self::Asm::<Assembler_GraphVisitor_d259>(this)),
            Assembler_GraphVisitor_d259::phase_zone(Self::Asm::<Assembler_GraphVisitor_d259>(this)),
        );
    }

    #[inline]
    pub unsafe fn turboshaft_dtor_59b09(this: *mut Self) {
        WasmLoadEliminationAnalyzer::dtor(&raw mut (*this).analyzer_);
        EmitProjectionReducer_a2c5::turboshaft_dtor_1f635(this as *mut EmitProjectionReducer_a2c5);
    }

    #[inline]
    pub unsafe fn turboshaft_Analyze_82d19(this: *mut Self) {
        if (*v8_flags.p()).turboshaft_wasm_load_elimination.to_bool() {
            WasmLoadEliminationAnalyzer::Run(&raw mut (*this).analyzer_);
        }
    }

    #[inline]
    pub unsafe fn turboshaft_ReduceInputGraphArrayLength_OpIndex_ArrayLengthOp_ref_e3c8e(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const ArrayLengthOp,
    ) -> OpIndex {
        if (*v8_flags.p()).turboshaft_wasm_load_elimination.to_bool() {
            let ig_replacement_index = WasmLoadEliminationAnalyzer::Replacement(&raw mut (*this).analyzer_, ig_index);
            if ig_replacement_index.valid() {
                let replacement = GraphVisitor::<WasmLoadEliminationReducer<EmitProjectionReducer_a2c5>>::turboshaft_MapToNewGraph_0_OpIndex_i32_237_8800e(&raw mut (*Self::Asm::<Assembler_GraphVisitor_d259>(this)).base_GraphVisitor_4c4c, ig_replacement_index, -1);
                return replacement;
            }
        }
        UniformReducerAdapter_09ef::turboshaft_ReduceInputGraphArrayLength_OpIndex_ArrayLengthOp_ref_ba1ac(
            this as *mut UniformReducerAdapter_09ef,
            ig_index,
            op,
        )
    }

    #[inline]
    pub unsafe fn turboshaft_ReduceInputGraphStringAsWtf16_OpIndex_StringAsWtf16Op_ref_5b0b8(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const StringAsWtf16Op,
    ) -> OpIndex {
        if (*v8_flags.p()).turboshaft_wasm_load_elimination.to_bool() {
            let ig_replacement_index = WasmLoadEliminationAnalyzer::Replacement(&raw mut (*this).analyzer_, ig_index);
            if ig_replacement_index.valid() {
                let replacement = GraphVisitor::<WasmLoadEliminationReducer<EmitProjectionReducer_a2c5>>::turboshaft_MapToNewGraph_0_OpIndex_i32_237_8800e(&raw mut (*Self::Asm::<Assembler_GraphVisitor_d259>(this)).base_GraphVisitor_4c4c, ig_replacement_index, -1);
                return replacement;
            }
        }
        UniformReducerAdapter_09ef::turboshaft_ReduceInputGraphStringAsWtf16_OpIndex_StringAsWtf16Op_ref_f6979(
            this as *mut UniformReducerAdapter_09ef,
            ig_index,
            op,
        )
    }

    #[inline]
    pub unsafe fn turboshaft_ReduceInputGraphStringPrepareForGetCodeUnit_OpIndex_StringPrepareForGetCodeUnitOp_ref_58d60(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const StringPrepareForGetCodeUnitOp,
    ) -> OpIndex {
        if (*v8_flags.p()).turboshaft_wasm_load_elimination.to_bool() {
            let ig_replacement_index = WasmLoadEliminationAnalyzer::Replacement(&raw mut (*this).analyzer_, ig_index);
            if ig_replacement_index.valid() {
                let replacement = GraphVisitor::<WasmLoadEliminationReducer<EmitProjectionReducer_a2c5>>::turboshaft_MapToNewGraph_0_OpIndex_i32_237_8800e(&raw mut (*Self::Asm::<Assembler_GraphVisitor_d259>(this)).base_GraphVisitor_4c4c, ig_replacement_index, -1);
                return replacement;
            }
        }
        UniformReducerAdapter_09ef::turboshaft_ReduceInputGraphStringPrepareForGetCodeUnit_OpIndex_StringPrepareForGetCodeUnitOp_ref_8b8af(this as *mut UniformReducerAdapter_09ef, ig_index, op)
    }

    #[inline]
    pub unsafe fn turboshaft_ReduceInputGraphAnyConvertExtern_OpIndex_AnyConvertExternOp_ref_e61bf(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const AnyConvertExternOp,
    ) -> OpIndex {
        if (*v8_flags.p()).turboshaft_wasm_load_elimination.to_bool() {
            let ig_replacement_index = WasmLoadEliminationAnalyzer::Replacement(&raw mut (*this).analyzer_, ig_index);
            if ig_replacement_index.valid() {
                let replacement = GraphVisitor::<WasmLoadEliminationReducer<EmitProjectionReducer_a2c5>>::turboshaft_MapToNewGraph_0_OpIndex_i32_237_8800e(&raw mut (*Self::Asm::<Assembler_GraphVisitor_d259>(this)).base_GraphVisitor_4c4c, ig_replacement_index, -1);
                return replacement;
            }
        }
        UniformReducerAdapter_09ef::turboshaft_ReduceInputGraphAnyConvertExtern_OpIndex_AnyConvertExternOp_ref_d2ec7(
            this as *mut UniformReducerAdapter_09ef,
            ig_index,
            op,
        )
    }

    #[inline]
    pub unsafe fn turboshaft_ReduceInputGraphStructGet_OpIndex_StructGetOp_ref_3981d(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const StructGetOp,
    ) -> OpIndex {
        // Atomic loads are never eliminated (not even on unshared objects).
        if (*v8_flags.p()).turboshaft_wasm_load_elimination.to_bool() && !StructGetOp::is_atomic(op) {
            let ig_replacement_index = WasmLoadEliminationAnalyzer::Replacement(&raw mut (*this).analyzer_, ig_index);
            if ig_replacement_index.valid() {
                let replacement = GraphVisitor::<WasmLoadEliminationReducer<EmitProjectionReducer_a2c5>>::turboshaft_MapToNewGraph_0_OpIndex_i32_237_8800e(&raw mut (*Self::Asm::<Assembler_GraphVisitor_d259>(this)).base_GraphVisitor_4c4c, ig_replacement_index, -1);
                return replacement;
            }
        }
        UniformReducerAdapter_09ef::turboshaft_ReduceInputGraphStructGet_OpIndex_StructGetOp_ref_1284a(
            this as *mut UniformReducerAdapter_09ef,
            ig_index,
            op,
        )
    }

    #[inline]
    pub unsafe fn turboshaft_ReduceInputGraphStructSet_OpIndex_StructSetOp_ref_37486(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const StructSetOp,
    ) -> OpIndex {
        if (*v8_flags.p()).turboshaft_wasm_load_elimination.to_bool() {
            let ig_replacement_index = WasmLoadEliminationAnalyzer::Replacement(&raw mut (*this).analyzer_, ig_index);
            if ig_replacement_index.valid() {
                // For struct.set, "replace with itself" is a sentinel for
                // "unreachable", and those are the only replacements we schedule for
                // this operation.
                AssemblerOpInterface::<ReducerBase<GraphEmitter_4d23>>::turboshaft_Unreachable_1663f(
                    &raw mut (*Self::Asm::<Assembler_GraphVisitor_d259>(this))
                        .base_GraphVisitor_4c4c
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base,
                );
                return OpIndex::Invalid();
            }
        }
        UniformReducerAdapter_09ef::turboshaft_ReduceInputGraphStructSet_OpIndex_StructSetOp_ref_52d37(
            this as *mut UniformReducerAdapter_09ef,
            ig_index,
            op,
        )
    }
}
