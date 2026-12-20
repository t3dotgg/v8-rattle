// Copyright 2023 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/turboshaft/wasm-load-elimination-reducer.h

use crate::src::compiler::turboshaft::assembler::{
    AssemblerData, AssemblerOpInterfaceWasmLoadEliminationReducerGraphVisitor, EmitProjectionReducer,
};
use crate::src::compiler::turboshaft::copying_phase::GraphVisitor;
use crate::src::compiler::turboshaft::index::OpIndex;
use crate::src::compiler::turboshaft::operations::{
    AnyConvertExternOp, ArrayLengthOp, StringAsWtf16Op, StringPrepareForGetCodeUnitOp, StructGetOp, StructSetOp,
};
use crate::src::compiler::turboshaft::uniform_reducer_adapter::UniformReducerAdapter;
use crate::src::compiler::turboshaft::wasm_load_elimination_reducer::{
    WasmLoadEliminationAnalyzer, WasmLoadEliminationReducer,
};
use crate::src::flags::flags::V8_FLAGS;
use crate::test_::unittests::copies::src::compiler::turboshaft::assembler::AssemblerWasmLoadEliminationReducer;

impl WasmLoadEliminationReducer<EmitProjectionReducer<AssemblerOpInterfaceWasmLoadEliminationReducerGraphVisitor>> {
    #[inline]
    pub unsafe fn asm(this: *mut Self) -> *mut AssemblerWasmLoadEliminationReducer {
        (this as *mut u8).sub(size_of::<AssemblerData>()) as *mut AssemblerWasmLoadEliminationReducer
    }

    #[inline]
    pub unsafe fn analyze(this: *mut Self) {
        if V8_FLAGS.turboshaft_wasm_load_elimination.to_value() {
            // DCHECK(AllowHandleDereference::is_allowed());
            WasmLoadEliminationAnalyzer::run(&raw mut (*this).analyzer);
        }
    }

    #[inline]
    pub unsafe fn reduce_input_graph_array_length(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const ArrayLengthOp,
    ) -> OpIndex {
        if V8_FLAGS.turboshaft_wasm_load_elimination.to_value() {
            let ig_replacement_index = WasmLoadEliminationAnalyzer::replacement(&raw mut (*this).analyzer, ig_index);
            if ig_replacement_index.valid() {
                let replacement = GraphVisitor::<
                    WasmLoadEliminationReducer<
                        EmitProjectionReducer<AssemblerOpInterfaceWasmLoadEliminationReducerGraphVisitor>,
                    >,
                >::map_to_new_graph_op_index_op_index::<AssemblerWasmLoadEliminationReducer>(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    ig_replacement_index,
                    -1,
                );
                return replacement;
            }
        }
        UniformReducerAdapter::reduce_input_graph_array_length_2(
            this as *mut UniformReducerAdapter<AssemblerOpInterfaceWasmLoadEliminationReducerGraphVisitor>,
            ig_index,
            op,
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_string_as_wtf16(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const StringAsWtf16Op,
    ) -> OpIndex {
        if V8_FLAGS.turboshaft_wasm_load_elimination.to_value() {
            let ig_replacement_index = WasmLoadEliminationAnalyzer::replacement(&raw mut (*this).analyzer, ig_index);
            if ig_replacement_index.valid() {
                let replacement = GraphVisitor::<
                    WasmLoadEliminationReducer<
                        EmitProjectionReducer<AssemblerOpInterfaceWasmLoadEliminationReducerGraphVisitor>,
                    >,
                >::map_to_new_graph_op_index_op_index::<AssemblerWasmLoadEliminationReducer>(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    ig_replacement_index,
                    -1,
                );
                return replacement;
            }
        }
        UniformReducerAdapter::reduce_input_graph_string_as_wtf16_2(
            this as *mut UniformReducerAdapter<AssemblerOpInterfaceWasmLoadEliminationReducerGraphVisitor>,
            ig_index,
            op,
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_string_prepare_for_get_code_unit(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const StringPrepareForGetCodeUnitOp,
    ) -> OpIndex {
        if V8_FLAGS.turboshaft_wasm_load_elimination.to_value() {
            let ig_replacement_index = WasmLoadEliminationAnalyzer::replacement(&raw mut (*this).analyzer, ig_index);
            if ig_replacement_index.valid() {
                let replacement = GraphVisitor::<
                    WasmLoadEliminationReducer<
                        EmitProjectionReducer<AssemblerOpInterfaceWasmLoadEliminationReducerGraphVisitor>,
                    >,
                >::map_to_new_graph_op_index_op_index::<AssemblerWasmLoadEliminationReducer>(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    ig_replacement_index,
                    -1,
                );
                return replacement;
            }
        }
        UniformReducerAdapter::reduce_input_graph_string_prepare_for_get_code_unit_2(
            this as *mut UniformReducerAdapter<AssemblerOpInterfaceWasmLoadEliminationReducerGraphVisitor>,
            ig_index,
            op,
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_any_convert_extern(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const AnyConvertExternOp,
    ) -> OpIndex {
        if V8_FLAGS.turboshaft_wasm_load_elimination.to_value() {
            let ig_replacement_index = WasmLoadEliminationAnalyzer::replacement(&raw mut (*this).analyzer, ig_index);
            if ig_replacement_index.valid() {
                let replacement = GraphVisitor::<
                    WasmLoadEliminationReducer<
                        EmitProjectionReducer<AssemblerOpInterfaceWasmLoadEliminationReducerGraphVisitor>,
                    >,
                >::map_to_new_graph_op_index_op_index::<AssemblerWasmLoadEliminationReducer>(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    ig_replacement_index,
                    -1,
                );
                return replacement;
            }
        }
        UniformReducerAdapter::reduce_input_graph_any_convert_extern_2(
            this as *mut UniformReducerAdapter<AssemblerOpInterfaceWasmLoadEliminationReducerGraphVisitor>,
            ig_index,
            op,
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_struct_get(this: *mut Self, ig_index: OpIndex, op: *const StructGetOp) -> OpIndex {
        // Atomic loads are never eliminated (not even on unshared objects).
        if V8_FLAGS.turboshaft_wasm_load_elimination.to_value() && !StructGetOp::is_atomic(op) {
            let ig_replacement_index = WasmLoadEliminationAnalyzer::replacement(&raw mut (*this).analyzer, ig_index);
            if ig_replacement_index.valid() {
                let replacement = GraphVisitor::<
                    WasmLoadEliminationReducer<
                        EmitProjectionReducer<AssemblerOpInterfaceWasmLoadEliminationReducerGraphVisitor>,
                    >,
                >::map_to_new_graph_op_index_op_index::<AssemblerWasmLoadEliminationReducer>(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    ig_replacement_index,
                    -1,
                );
                return replacement;
            }
        }
        UniformReducerAdapter::reduce_input_graph_struct_get_2(
            this as *mut UniformReducerAdapter<AssemblerOpInterfaceWasmLoadEliminationReducerGraphVisitor>,
            ig_index,
            op,
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_struct_set(this: *mut Self, ig_index: OpIndex, op: *const StructSetOp) -> OpIndex {
        if V8_FLAGS.turboshaft_wasm_load_elimination.to_value() {
            let ig_replacement_index = WasmLoadEliminationAnalyzer::replacement(&raw mut (*this).analyzer, ig_index);
            if ig_replacement_index.valid() {
                // For struct.set, "replace with itself" is a sentinel for
                // "unreachable", and those are the only replacements we schedule for
                // this operation.
                // DCHECK_EQ(ig_replacement_index, ig_index);
                AssemblerOpInterfaceWasmLoadEliminationReducerGraphVisitor::unreachable_2(rt::base_after::<
                    AssemblerData,
                    _,
                    _,
                >(Self::asm(
                    this,
                )));
                return OpIndex::invalid();
            }
        }
        UniformReducerAdapter::reduce_input_graph_struct_set_2(
            this as *mut UniformReducerAdapter<AssemblerOpInterfaceWasmLoadEliminationReducerGraphVisitor>,
            ig_index,
            op,
        )
    }
}
