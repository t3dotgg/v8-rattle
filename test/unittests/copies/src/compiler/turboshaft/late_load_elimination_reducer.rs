// Copyright 2023 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/turboshaft/late-load-elimination-reducer.h

use crate::src::compiler::heap_refs::MapRef;
use crate::src::compiler::turboshaft::assembler::{
    AssemblerData, AssemblerOpInterfaceLateLoadEliminationReducerGraphVisitor, EmitProjectionReducer,
};
use crate::src::compiler::turboshaft::copying_phase::GraphVisitor;
use crate::src::compiler::turboshaft::index::{None_, OpIndex, V};
use crate::src::compiler::turboshaft::late_load_elimination_reducer::{
    LateLoadEliminationAnalyzer, LateLoadEliminationReducer,
};
use crate::src::compiler::turboshaft::operations::{ChangeOp, LoadOp, LoadTrustedPointerOp, TaggedBitcastOp};
use crate::src::compiler::turboshaft::representations::{MemoryRepresentation, RegisterRepresentation};
use crate::src::compiler::turboshaft::uniform_reducer_adapter::UniformReducerAdapter;
use crate::src::flags::flags::V8_FLAGS;
use crate::src::objects::heap_object::HeapObject;
use crate::src::objects::objects::Object;
use crate::src::zone::zone_compact_set::ZoneCompactSet;
use crate::test_::unittests::copies::src::compiler::turboshaft::assembler::AssemblerLateLoadEliminationReducer;

impl LateLoadEliminationReducer<EmitProjectionReducer<AssemblerOpInterfaceLateLoadEliminationReducerGraphVisitor>> {
    #[inline]
    pub unsafe fn reduce_input_graph_load(this: *mut Self, ig_index: OpIndex, load: *const LoadOp) -> OpIndex {
        if V8_FLAGS.turboshaft_load_elimination.to_value() {
            let replacement = LateLoadEliminationAnalyzer::get_replacement(&raw mut (*this).analyzer, ig_index);
            if replacement.is_load_elimination() {
                let replacement_ig_index = replacement.replacement();
                let replacement_idx = GraphVisitor::<
                    LateLoadEliminationReducer<
                        EmitProjectionReducer<AssemblerOpInterfaceLateLoadEliminationReducerGraphVisitor>,
                    >,
                >::map_to_new_graph_op_index_op_index::<AssemblerLateLoadEliminationReducer>(
                    rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerLateLoadEliminationReducer>(this)),
                    replacement_ig_index,
                    -1,
                );
                // The replacement might itself be a load that int32-truncated.
                // DCHECK_EQ(Asm().output_graph().Get(replacement_idx).outputs_rep()[0], RegisterRepresentation::word32());
                // DCHECK(Asm() .output_graph() .Get(replacement_idx) .outputs_rep()[0]
                //     .AllowImplicitRepresentationChangeTo(load.outputs_rep()[0],
                //     Asm().output_graph().IsCreatedFromTurbofan(), Asm().output_graph().IsTurbolev()));
                LateLoadEliminationAnalyzer::get_replacement(&raw mut (*this).analyzer, replacement_ig_index)
                    .is_tagged_load_to_int32_load();
                return replacement_idx;
            } else if replacement.is_tagged_load_to_int32_load() {
                // DCHECK_EQ(result_rep, RegisterRepresentation::Tagged());
                let loaded_rep = MemoryRepresentation::int32();
                let result_rep = RegisterRepresentation::word32();
                return AssemblerOpInterfaceLateLoadEliminationReducerGraphVisitor::load_optional_op_index_register_representation(rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerLateLoadEliminationReducer>(this)), GraphVisitor::<LateLoadEliminationReducer<EmitProjectionReducer<AssemblerOpInterfaceLateLoadEliminationReducerGraphVisitor>>>::map_to_new_graph_op_index_op_index::<AssemblerLateLoadEliminationReducer>(rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerLateLoadEliminationReducer>(this)), LoadOp::base(load), -1), GraphVisitor::<LateLoadEliminationReducer<EmitProjectionReducer<AssemblerOpInterfaceLateLoadEliminationReducerGraphVisitor>>>::map_to_new_graph_optional_op_index::<AssemblerLateLoadEliminationReducer>(rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerLateLoadEliminationReducer>(this)), LoadOp::index(load), -1), (*load).kind, loaded_rep, result_rep, (*load).offset, (*load).element_size_log2);
            }
        }
        UniformReducerAdapter::reduce_input_graph_load_2(
            this as *mut UniformReducerAdapter<AssemblerOpInterfaceLateLoadEliminationReducerGraphVisitor>,
            ig_index,
            load,
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_change(this: *mut Self, ig_index: OpIndex, change: *const ChangeOp) -> OpIndex {
        if V8_FLAGS.turboshaft_load_elimination.to_value() {
            let replacement = LateLoadEliminationAnalyzer::get_replacement(&raw mut (*this).analyzer, ig_index);
            if replacement.is_int32_truncation_elimination() {
                // DCHECK(is_int32_truncated_load_pattern(Asm().input_graph(), ig_index, change));
                return GraphVisitor::<
                    LateLoadEliminationReducer<
                        EmitProjectionReducer<AssemblerOpInterfaceLateLoadEliminationReducerGraphVisitor>,
                    >,
                >::map_to_new_graph_op_index_op_index::<AssemblerLateLoadEliminationReducer>(
                    rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerLateLoadEliminationReducer>(this)),
                    replacement.replacement(),
                    -1,
                );
            }
        }
        UniformReducerAdapter::reduce_input_graph_change_2(
            this as *mut UniformReducerAdapter<AssemblerOpInterfaceLateLoadEliminationReducerGraphVisitor>,
            ig_index,
            change,
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_tagged_bitcast(
        this: *mut Self,
        ig_index: OpIndex,
        bitcast: *const TaggedBitcastOp,
    ) -> OpIndex {
        if V8_FLAGS.turboshaft_load_elimination.to_value() {
            let replacement = LateLoadEliminationAnalyzer::get_replacement(&raw mut (*this).analyzer, ig_index);
            if replacement.is_tagged_bitcast_elimination() {
                return OpIndex::invalid();
            }
        }
        UniformReducerAdapter::reduce_input_graph_tagged_bitcast_2(
            this as *mut UniformReducerAdapter<AssemblerOpInterfaceLateLoadEliminationReducerGraphVisitor>,
            ig_index,
            bitcast,
        )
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
        if V8_FLAGS.turboshaft_trusted_load_elimination.to_value() {
            let replacement = LateLoadEliminationAnalyzer::get_replacement(&raw mut (*this).analyzer, ig_index.base);
            if replacement.is_load_elimination() {
                let replacement_ig_index = replacement.replacement();
                let replacement_idx = GraphVisitor::<
                    LateLoadEliminationReducer<
                        EmitProjectionReducer<AssemblerOpInterfaceLateLoadEliminationReducerGraphVisitor>,
                    >,
                >::map_to_new_graph_op_index_op_index::<AssemblerLateLoadEliminationReducer>(
                    rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerLateLoadEliminationReducer>(this)),
                    replacement_ig_index,
                    -1,
                );
                return V::from_op_index(replacement_idx);
            }
        }
        V::from_op_index(UniformReducerAdapter::reduce_input_graph_load_trusted_pointer_2(
            this as *mut UniformReducerAdapter<AssemblerOpInterfaceLateLoadEliminationReducerGraphVisitor>,
            ig_index.base,
            load,
        ))
    }
}
