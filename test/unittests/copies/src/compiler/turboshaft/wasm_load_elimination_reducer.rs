// Copyright 2023 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/turboshaft/wasm-load-elimination-reducer.h

use crate::src::base::template_meta_programming::list::List1;
use crate::src::compiler::turboshaft::assembler::{
    AssemblerData, AssemblerOpInterfaceWasmLoadEliminationReducerGraphVisitor, EmitProjectionReducer,
};
use crate::src::compiler::turboshaft::copying_phase::GraphVisitor;
use crate::src::compiler::turboshaft::index::OpIndex;
use crate::src::compiler::turboshaft::operations::{
    AnyConvertExternOp, ArrayLengthOp, StringAsWtf16Op, StringPrepareForGetCodeUnitOp, StructGetOp, StructSetOp,
};
use crate::src::compiler::turboshaft::uniform_reducer_adapter::UniformReducerAdapter;
use crate::src::compiler::turboshaft::wasm_load_elimination_reducer::WasmLoadEliminationReducer;
use crate::src::flags::flags::V8_FLAGS;
use crate::test_::unittests::copies::src::compiler::turboshaft::assembler::AssemblerWasmLoadEliminationReducer;
use rt::{Place as _, Ptr, Text as _};

impl WasmLoadEliminationReducer<EmitProjectionReducer<AssemblerOpInterfaceWasmLoadEliminationReducerGraphVisitor>> {
    #[inline]
    pub unsafe fn construct(&self) {
        EmitProjectionReducer::<AssemblerOpInterfaceWasmLoadEliminationReducerGraphVisitor>::construct(self);
        self.analyzer.construct(self.asm().data(), self.asm().modifiable_input_graph(), self.asm().phase_zone());
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.analyzer.destroy();
        EmitProjectionReducer::<AssemblerOpInterfaceWasmLoadEliminationReducerGraphVisitor>::destroy(self);
    }

    #[inline]
    pub unsafe fn asm(&self) -> Ptr<AssemblerWasmLoadEliminationReducer> {
        self.p().cast::<u8>().sub(size_of::<AssemblerData>()).cast()
    }

    #[inline]
    pub unsafe fn analyze(&self) {
        if V8_FLAGS.turboshaft_wasm_load_elimination.to_value() {
            // DCHECK(AllowHandleDereference::is_allowed());
            self.analyzer.run();
        }
    }

    #[inline]
    pub unsafe fn reduce_input_graph_array_length(&self, ig_index: OpIndex, op: Ptr<ArrayLengthOp>) -> OpIndex {
        if V8_FLAGS.turboshaft_wasm_load_elimination.to_value() {
            let ig_replacement_index = self.analyzer.replacement(ig_index);
            if ig_replacement_index.valid() {
                let replacement = rt::base_after!(
                    self.asm(),
                    AssemblerData,
                    GraphVisitor<
                        WasmLoadEliminationReducer<
                            EmitProjectionReducer<AssemblerOpInterfaceWasmLoadEliminationReducerGraphVisitor>,
                        >,
                    >
                )
                .map_to_new_graph_op_index_op_index_no_can_be_invalid::<AssemblerWasmLoadEliminationReducer>(
                    ig_replacement_index,
                    -1,
                );
                return replacement;
            }
        }
        UniformReducerAdapter::<AssemblerOpInterfaceWasmLoadEliminationReducerGraphVisitor>::reduce_input_graph_array_length_2::<AssemblerWasmLoadEliminationReducer, List1, WasmLoadEliminationReducer<EmitProjectionReducer<AssemblerOpInterfaceWasmLoadEliminationReducerGraphVisitor>>>(self, ig_index, op)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_string_as_wtf16(&self, ig_index: OpIndex, op: Ptr<StringAsWtf16Op>) -> OpIndex {
        if V8_FLAGS.turboshaft_wasm_load_elimination.to_value() {
            let ig_replacement_index = self.analyzer.replacement(ig_index);
            if ig_replacement_index.valid() {
                let replacement = rt::base_after!(
                    self.asm(),
                    AssemblerData,
                    GraphVisitor<
                        WasmLoadEliminationReducer<
                            EmitProjectionReducer<AssemblerOpInterfaceWasmLoadEliminationReducerGraphVisitor>,
                        >,
                    >
                )
                .map_to_new_graph_op_index_op_index_no_can_be_invalid::<AssemblerWasmLoadEliminationReducer>(
                    ig_replacement_index,
                    -1,
                );
                return replacement;
            }
        }
        UniformReducerAdapter::<AssemblerOpInterfaceWasmLoadEliminationReducerGraphVisitor>::reduce_input_graph_string_as_wtf16_2::<AssemblerWasmLoadEliminationReducer, List1, WasmLoadEliminationReducer<EmitProjectionReducer<AssemblerOpInterfaceWasmLoadEliminationReducerGraphVisitor>>>(self, ig_index, op)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_string_prepare_for_get_code_unit(
        &self,
        ig_index: OpIndex,
        op: Ptr<StringPrepareForGetCodeUnitOp>,
    ) -> OpIndex {
        if V8_FLAGS.turboshaft_wasm_load_elimination.to_value() {
            let ig_replacement_index = self.analyzer.replacement(ig_index);
            if ig_replacement_index.valid() {
                let replacement = rt::base_after!(
                    self.asm(),
                    AssemblerData,
                    GraphVisitor<
                        WasmLoadEliminationReducer<
                            EmitProjectionReducer<AssemblerOpInterfaceWasmLoadEliminationReducerGraphVisitor>,
                        >,
                    >
                )
                .map_to_new_graph_op_index_op_index_no_can_be_invalid::<AssemblerWasmLoadEliminationReducer>(
                    ig_replacement_index,
                    -1,
                );
                return replacement;
            }
        }
        UniformReducerAdapter::<AssemblerOpInterfaceWasmLoadEliminationReducerGraphVisitor>::reduce_input_graph_string_prepare_for_get_code_unit_2::<AssemblerWasmLoadEliminationReducer, List1, WasmLoadEliminationReducer<EmitProjectionReducer<AssemblerOpInterfaceWasmLoadEliminationReducerGraphVisitor>>>(self, ig_index, op)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_any_convert_extern(
        &self,
        ig_index: OpIndex,
        op: Ptr<AnyConvertExternOp>,
    ) -> OpIndex {
        if V8_FLAGS.turboshaft_wasm_load_elimination.to_value() {
            let ig_replacement_index = self.analyzer.replacement(ig_index);
            if ig_replacement_index.valid() {
                let replacement = rt::base_after!(
                    self.asm(),
                    AssemblerData,
                    GraphVisitor<
                        WasmLoadEliminationReducer<
                            EmitProjectionReducer<AssemblerOpInterfaceWasmLoadEliminationReducerGraphVisitor>,
                        >,
                    >
                )
                .map_to_new_graph_op_index_op_index_no_can_be_invalid::<AssemblerWasmLoadEliminationReducer>(
                    ig_replacement_index,
                    -1,
                );
                return replacement;
            }
        }
        UniformReducerAdapter::<AssemblerOpInterfaceWasmLoadEliminationReducerGraphVisitor>::reduce_input_graph_any_convert_extern_2::<AssemblerWasmLoadEliminationReducer, List1, WasmLoadEliminationReducer<EmitProjectionReducer<AssemblerOpInterfaceWasmLoadEliminationReducerGraphVisitor>>>(self, ig_index, op)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_struct_get(&self, ig_index: OpIndex, op: Ptr<StructGetOp>) -> OpIndex {
        // Atomic loads are never eliminated (not even on unshared objects).
        if V8_FLAGS.turboshaft_wasm_load_elimination.to_value() && !op.is_atomic() {
            let ig_replacement_index = self.analyzer.replacement(ig_index);
            if ig_replacement_index.valid() {
                let replacement = rt::base_after!(
                    self.asm(),
                    AssemblerData,
                    GraphVisitor<
                        WasmLoadEliminationReducer<
                            EmitProjectionReducer<AssemblerOpInterfaceWasmLoadEliminationReducerGraphVisitor>,
                        >,
                    >
                )
                .map_to_new_graph_op_index_op_index_no_can_be_invalid::<AssemblerWasmLoadEliminationReducer>(
                    ig_replacement_index,
                    -1,
                );
                return replacement;
            }
        }
        UniformReducerAdapter::<AssemblerOpInterfaceWasmLoadEliminationReducerGraphVisitor>::reduce_input_graph_struct_get_2::<AssemblerWasmLoadEliminationReducer, List1, WasmLoadEliminationReducer<EmitProjectionReducer<AssemblerOpInterfaceWasmLoadEliminationReducerGraphVisitor>>>(self, ig_index, op)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_struct_set(&self, ig_index: OpIndex, op: Ptr<StructSetOp>) -> OpIndex {
        if V8_FLAGS.turboshaft_wasm_load_elimination.to_value() {
            let ig_replacement_index = self.analyzer.replacement(ig_index);
            if ig_replacement_index.valid() {
                // For struct.set, "replace with itself" is a sentinel for
                // "unreachable", and those are the only replacements we schedule for
                // this operation.
                // DCHECK_EQ(ig_replacement_index, ig_index);
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceWasmLoadEliminationReducerGraphVisitor)
                    .unreachable();
                return OpIndex::invalid();
            }
        }
        UniformReducerAdapter::<AssemblerOpInterfaceWasmLoadEliminationReducerGraphVisitor>::reduce_input_graph_struct_set_2::<AssemblerWasmLoadEliminationReducer, List1, WasmLoadEliminationReducer<EmitProjectionReducer<AssemblerOpInterfaceWasmLoadEliminationReducerGraphVisitor>>>(self, ig_index, op)
    }
}
