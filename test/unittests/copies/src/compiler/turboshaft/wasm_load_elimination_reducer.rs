// Copyright 2023 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/turboshaft/wasm-load-elimination-reducer.h

use crate::src::base::template_meta_programming::list::list1;
use crate::src::compiler::turboshaft::assembler::{
    AssemblerData, AssemblerOpInterface, EmitProjectionReducerWasmLoadEliminationReducerGraphVisitor,
    GraphEmitterWasmLoadEliminationReducerGraphVisitor, ReducerBase,
};
use crate::src::compiler::turboshaft::copying_phase::GraphVisitor;
use crate::src::compiler::turboshaft::index::OpIndex;
use crate::src::compiler::turboshaft::operations::{
    AnyConvertExternOp, ArrayLengthOp, StringAsWtf16Op, StringPrepareForGetCodeUnitOp, StructGetOp, StructSetOp,
};
use crate::src::compiler::turboshaft::uniform_reducer_adapter::UniformReducerAdapterWasmLoadEliminationReducerGraphVisitor;
use crate::src::compiler::turboshaft::wasm_load_elimination_reducer::{
    WasmLoadEliminationAnalyzer, WasmLoadEliminationReducer,
};
use crate::src::flags::flags::V8_FLAGS;
use crate::test_::unittests::copies::src::compiler::turboshaft::assembler::AssemblerWasmLoadEliminationReducer;

impl WasmLoadEliminationReducer<EmitProjectionReducerWasmLoadEliminationReducerGraphVisitor> {
    #[inline]
    pub unsafe fn asm(this: *mut Self) -> *mut AssemblerWasmLoadEliminationReducer {
        (this as *mut u8).sub(size_of::<AssemblerData>()) as *mut AssemblerWasmLoadEliminationReducer
    }

    #[inline]
    pub unsafe fn analyze(this: *mut Self) {
        if (*V8_FLAGS.p()).turboshaft_wasm_load_elimination.to_bool() {
            WasmLoadEliminationAnalyzer::run(&raw mut (*this).analyzer);
        }
    }

    #[inline]
    pub unsafe fn reduce_input_graph_array_length(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const ArrayLengthOp,
    ) -> OpIndex {
        if (*V8_FLAGS.p()).turboshaft_wasm_load_elimination.to_bool() {
            let ig_replacement_index = WasmLoadEliminationAnalyzer::replacement(&raw mut (*this).analyzer, ig_index);
            if ig_replacement_index.valid() {
                let replacement = GraphVisitor::<WasmLoadEliminationReducer<EmitProjectionReducerWasmLoadEliminationReducerGraphVisitor>>::map_to_new_graph_op_index_op_index_assembler_stack_bottom_graph_emitter_reducer_base_assembler_op_interface_emit_projection_reducer_wasm_load_elimination_reducer_no_can_be_invalid(&raw mut (*Self::asm(this)).base_reducer_stack, ig_replacement_index, -1);
                return replacement;
            }
        }
        UniformReducerAdapterWasmLoadEliminationReducerGraphVisitor::reduce_input_graph_array_length_3::<
            AssemblerWasmLoadEliminationReducer,
            list1,
        >(this as *mut UniformReducerAdapterWasmLoadEliminationReducerGraphVisitor, ig_index, op)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_string_as_wtf16(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const StringAsWtf16Op,
    ) -> OpIndex {
        if (*V8_FLAGS.p()).turboshaft_wasm_load_elimination.to_bool() {
            let ig_replacement_index = WasmLoadEliminationAnalyzer::replacement(&raw mut (*this).analyzer, ig_index);
            if ig_replacement_index.valid() {
                let replacement = GraphVisitor::<WasmLoadEliminationReducer<EmitProjectionReducerWasmLoadEliminationReducerGraphVisitor>>::map_to_new_graph_op_index_op_index_assembler_stack_bottom_graph_emitter_reducer_base_assembler_op_interface_emit_projection_reducer_wasm_load_elimination_reducer_no_can_be_invalid(&raw mut (*Self::asm(this)).base_reducer_stack, ig_replacement_index, -1);
                return replacement;
            }
        }
        UniformReducerAdapterWasmLoadEliminationReducerGraphVisitor::reduce_input_graph_string_as_wtf16_3::<
            AssemblerWasmLoadEliminationReducer,
            list1,
        >(this as *mut UniformReducerAdapterWasmLoadEliminationReducerGraphVisitor, ig_index, op)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_string_prepare_for_get_code_unit(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const StringPrepareForGetCodeUnitOp,
    ) -> OpIndex {
        if (*V8_FLAGS.p()).turboshaft_wasm_load_elimination.to_bool() {
            let ig_replacement_index = WasmLoadEliminationAnalyzer::replacement(&raw mut (*this).analyzer, ig_index);
            if ig_replacement_index.valid() {
                let replacement = GraphVisitor::<WasmLoadEliminationReducer<EmitProjectionReducerWasmLoadEliminationReducerGraphVisitor>>::map_to_new_graph_op_index_op_index_assembler_stack_bottom_graph_emitter_reducer_base_assembler_op_interface_emit_projection_reducer_wasm_load_elimination_reducer_no_can_be_invalid(&raw mut (*Self::asm(this)).base_reducer_stack, ig_replacement_index, -1);
                return replacement;
            }
        }
        UniformReducerAdapterWasmLoadEliminationReducerGraphVisitor::reduce_input_graph_string_prepare_for_get_code_unit_3::<AssemblerWasmLoadEliminationReducer, list1>(this as *mut UniformReducerAdapterWasmLoadEliminationReducerGraphVisitor, ig_index, op)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_any_convert_extern(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const AnyConvertExternOp,
    ) -> OpIndex {
        if (*V8_FLAGS.p()).turboshaft_wasm_load_elimination.to_bool() {
            let ig_replacement_index = WasmLoadEliminationAnalyzer::replacement(&raw mut (*this).analyzer, ig_index);
            if ig_replacement_index.valid() {
                let replacement = GraphVisitor::<WasmLoadEliminationReducer<EmitProjectionReducerWasmLoadEliminationReducerGraphVisitor>>::map_to_new_graph_op_index_op_index_assembler_stack_bottom_graph_emitter_reducer_base_assembler_op_interface_emit_projection_reducer_wasm_load_elimination_reducer_no_can_be_invalid(&raw mut (*Self::asm(this)).base_reducer_stack, ig_replacement_index, -1);
                return replacement;
            }
        }
        UniformReducerAdapterWasmLoadEliminationReducerGraphVisitor::reduce_input_graph_any_convert_extern_3::<
            AssemblerWasmLoadEliminationReducer,
            list1,
        >(this as *mut UniformReducerAdapterWasmLoadEliminationReducerGraphVisitor, ig_index, op)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_struct_get(this: *mut Self, ig_index: OpIndex, op: *const StructGetOp) -> OpIndex {
        // Atomic loads are never eliminated (not even on unshared objects).
        if (*V8_FLAGS.p()).turboshaft_wasm_load_elimination.to_bool() && !StructGetOp::is_atomic(op) {
            let ig_replacement_index = WasmLoadEliminationAnalyzer::replacement(&raw mut (*this).analyzer, ig_index);
            if ig_replacement_index.valid() {
                let replacement = GraphVisitor::<WasmLoadEliminationReducer<EmitProjectionReducerWasmLoadEliminationReducerGraphVisitor>>::map_to_new_graph_op_index_op_index_assembler_stack_bottom_graph_emitter_reducer_base_assembler_op_interface_emit_projection_reducer_wasm_load_elimination_reducer_no_can_be_invalid(&raw mut (*Self::asm(this)).base_reducer_stack, ig_replacement_index, -1);
                return replacement;
            }
        }
        UniformReducerAdapterWasmLoadEliminationReducerGraphVisitor::reduce_input_graph_struct_get_3::<
            AssemblerWasmLoadEliminationReducer,
            list1,
        >(this as *mut UniformReducerAdapterWasmLoadEliminationReducerGraphVisitor, ig_index, op)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_struct_set(this: *mut Self, ig_index: OpIndex, op: *const StructSetOp) -> OpIndex {
        if (*V8_FLAGS.p()).turboshaft_wasm_load_elimination.to_bool() {
            let ig_replacement_index = WasmLoadEliminationAnalyzer::replacement(&raw mut (*this).analyzer, ig_index);
            if ig_replacement_index.valid() {
                // For struct.set, "replace with itself" is a sentinel for
                // "unreachable", and those are the only replacements we schedule for
                // this operation.
                AssemblerOpInterface::<ReducerBase<GraphEmitterWasmLoadEliminationReducerGraphVisitor>>::unreachable(
                    &raw mut (*Self::asm(this)).base_reducer_stack
                        as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmLoadEliminationReducerGraphVisitor>>,
                );
                return OpIndex::invalid();
            }
        }
        UniformReducerAdapterWasmLoadEliminationReducerGraphVisitor::reduce_input_graph_struct_set_3::<
            AssemblerWasmLoadEliminationReducer,
            list1,
        >(this as *mut UniformReducerAdapterWasmLoadEliminationReducerGraphVisitor, ig_index, op)
    }
}
