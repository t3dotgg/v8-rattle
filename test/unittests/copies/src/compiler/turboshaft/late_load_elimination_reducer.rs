// Copyright 2023 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/turboshaft/late-load-elimination-reducer.h

use crate::src::base::template_meta_programming::list::list1;
use crate::src::compiler::heap_refs::MapRef;
use crate::src::compiler::turboshaft::assembler::{
    AssemblerOpInterface, EmitProjectionReducerLateLoadEliminationReducer,
    GraphEmitterLateLoadEliminationReducerGraphVisitor, ReducerBase,
};
use crate::src::compiler::turboshaft::copying_phase::GraphVisitor;
use crate::src::compiler::turboshaft::index::{None_, OpIndex, V};
use crate::src::compiler::turboshaft::late_load_elimination_reducer::{
    LateLoadEliminationAnalyzer, LateLoadEliminationReducer_2,
};
use crate::src::compiler::turboshaft::operations::{ChangeOp, LoadOp, LoadTrustedPointerOp, TaggedBitcastOp};
use crate::src::compiler::turboshaft::representations::{MemoryRepresentation, RegisterRepresentation};
use crate::src::compiler::turboshaft::uniform_reducer_adapter::UniformReducerAdapterLateLoadEliminationReducer;
use crate::src::flags::flags::V8_FLAGS;
use crate::src::objects::heap_object::HeapObject;
use crate::src::objects::objects::Object;
use crate::src::zone::zone_compact_set::ZoneCompactSet;
use crate::test_::unittests::copies::src::compiler::turboshaft::assembler::AssemblerLateLoadEliminationReducer;

impl LateLoadEliminationReducer_2<EmitProjectionReducerLateLoadEliminationReducer> {
    #[inline]
    pub unsafe fn reduce_input_graph_load(this: *mut Self, ig_index: OpIndex, load: *const LoadOp) -> OpIndex {
        if (*V8_FLAGS.p()).turboshaft_load_elimination.to_bool() {
            let replacement = LateLoadEliminationAnalyzer::get_replacement(&raw mut (*this).analyzer, ig_index);
            if replacement.is_load_elimination() {
                let replacement_ig_index = replacement.replacement();
                let replacement_idx = GraphVisitor::<LateLoadEliminationReducer_2<EmitProjectionReducerLateLoadEliminationReducer>>::map_to_new_graph_op_index_op_index_assembler_stack_bottom_graph_emitter_reducer_base_assembler_op_interface_emit_projection_reducer_late_load_elimination_reducer_no_can_be_invalid(&raw mut (*Self::asm::<AssemblerLateLoadEliminationReducer>(this)).base_reducer_stack, replacement_ig_index, -1);
                // The replacement might itself be a load that int32-truncated.
                LateLoadEliminationAnalyzer::get_replacement(&raw mut (*this).analyzer, replacement_ig_index)
                    .is_tagged_load_to_int32_load();
                return replacement_idx;
            } else if replacement.is_tagged_load_to_int32_load() {
                let loaded_rep = MemoryRepresentation::int32();
                let result_rep = RegisterRepresentation::word32();
                return AssemblerOpInterface::<ReducerBase<GraphEmitterLateLoadEliminationReducerGraphVisitor>>::load_optional_op_index_register_representation(&raw mut (*Self::asm::<AssemblerLateLoadEliminationReducer>(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterLateLoadEliminationReducerGraphVisitor>>, GraphVisitor::<LateLoadEliminationReducer_2<EmitProjectionReducerLateLoadEliminationReducer>>::map_to_new_graph_op_index_op_index_assembler_stack_bottom_graph_emitter_reducer_base_assembler_op_interface_emit_projection_reducer_late_load_elimination_reducer_no_can_be_invalid(&raw mut (*Self::asm::<AssemblerLateLoadEliminationReducer>(this)).base_reducer_stack, LoadOp::base(load), -1), GraphVisitor::<LateLoadEliminationReducer_2<EmitProjectionReducerLateLoadEliminationReducer>>::map_to_new_graph_optional_op_index(&raw mut (*Self::asm::<AssemblerLateLoadEliminationReducer>(this)).base_reducer_stack, LoadOp::index(load), -1), (*load).kind, loaded_rep, result_rep, (*load).offset, (*load).element_size_log2);
            }
        }
        UniformReducerAdapterLateLoadEliminationReducer::reduce_input_graph_load_3::<
            AssemblerLateLoadEliminationReducer,
            list1,
        >(this as *mut UniformReducerAdapterLateLoadEliminationReducer, ig_index, load)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_change(this: *mut Self, ig_index: OpIndex, change: *const ChangeOp) -> OpIndex {
        if (*V8_FLAGS.p()).turboshaft_load_elimination.to_bool() {
            let replacement = LateLoadEliminationAnalyzer::get_replacement(&raw mut (*this).analyzer, ig_index);
            if replacement.is_int32_truncation_elimination() {
                return GraphVisitor::<LateLoadEliminationReducer_2<EmitProjectionReducerLateLoadEliminationReducer>>::map_to_new_graph_op_index_op_index_assembler_stack_bottom_graph_emitter_reducer_base_assembler_op_interface_emit_projection_reducer_late_load_elimination_reducer_no_can_be_invalid(&raw mut (*Self::asm::<AssemblerLateLoadEliminationReducer>(this)).base_reducer_stack, replacement.replacement(), -1);
            }
        }
        UniformReducerAdapterLateLoadEliminationReducer::reduce_input_graph_change_3::<
            AssemblerLateLoadEliminationReducer,
            list1,
        >(this as *mut UniformReducerAdapterLateLoadEliminationReducer, ig_index, change)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_tagged_bitcast(
        this: *mut Self,
        ig_index: OpIndex,
        bitcast: *const TaggedBitcastOp,
    ) -> OpIndex {
        if (*V8_FLAGS.p()).turboshaft_load_elimination.to_bool() {
            let replacement = LateLoadEliminationAnalyzer::get_replacement(&raw mut (*this).analyzer, ig_index);
            if replacement.is_tagged_bitcast_elimination() {
                return OpIndex::invalid();
            }
        }
        UniformReducerAdapterLateLoadEliminationReducer::reduce_input_graph_tagged_bitcast_3::<
            AssemblerLateLoadEliminationReducer,
            list1,
        >(this as *mut UniformReducerAdapterLateLoadEliminationReducer, ig_index, bitcast)
    }

    #[inline]
    pub unsafe fn reduce_assume_map(this: *mut Self, p1: V<HeapObject>, p2: ZoneCompactSet<MapRef>) -> V<None_> {
        // AssumeMaps are currently not used after Load Elimination. We thus remove
        // them now. If they ever become needed for later optimizations, we could
        // consider leaving them in the graph and just ignoring them in the
        // Instruction Selector.
        V::new()
    }

    #[inline]
    pub unsafe fn reduce_input_graph_load_trusted_pointer(
        this: *mut Self,
        ig_index: V<Object>,
        load: *const LoadTrustedPointerOp,
    ) -> V<Object> {
        if (*V8_FLAGS.p()).turboshaft_trusted_load_elimination.to_bool() {
            let replacement = LateLoadEliminationAnalyzer::get_replacement(&raw mut (*this).analyzer, ig_index.base);
            if replacement.is_load_elimination() {
                let replacement_ig_index = replacement.replacement();
                let replacement_idx = GraphVisitor::<LateLoadEliminationReducer_2<EmitProjectionReducerLateLoadEliminationReducer>>::map_to_new_graph_op_index_op_index_assembler_stack_bottom_graph_emitter_reducer_base_assembler_op_interface_emit_projection_reducer_late_load_elimination_reducer_no_can_be_invalid(&raw mut (*Self::asm::<AssemblerLateLoadEliminationReducer>(this)).base_reducer_stack, replacement_ig_index, -1);
                return V::from_op_index(replacement_idx);
            }
        }
        V::from_op_index(UniformReducerAdapterLateLoadEliminationReducer::reduce_input_graph_load_trusted_pointer_3::<
            AssemblerLateLoadEliminationReducer,
            list1,
        >(this as *mut UniformReducerAdapterLateLoadEliminationReducer, ig_index.base, load))
    }
}
