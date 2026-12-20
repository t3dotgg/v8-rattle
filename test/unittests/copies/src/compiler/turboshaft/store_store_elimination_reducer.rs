// Copyright 2023 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/turboshaft/store-store-elimination-reducer-inl.h

use crate::lib::map::MapUsizeOpIndex;
use crate::lib::set::SetOpIndexZoneAllocator;
use crate::src::base::template_meta_programming::list::list1;
use crate::src::compiler::turboshaft::assembler::{
    AssemblerOpInterface, EmitProjectionReducerStoreStoreEliminationReducer, GraphEmitterStoreStoreEliminationReducer,
    ReducerBase,
};
use crate::src::compiler::turboshaft::copying_phase::GraphVisitor;
use crate::src::compiler::turboshaft::index::OpIndex;
use crate::src::compiler::turboshaft::operations::{LoadOpKind, StoreOp};
use crate::src::compiler::turboshaft::representations::MemoryRepresentation;
use crate::src::compiler::turboshaft::store_store_elimination_reducer::StoreStoreEliminationReducer;
use crate::src::compiler::turboshaft::uniform_reducer_adapter::UniformReducerAdapterStoreStoreEliminationReducer;
use crate::src::compiler::turboshaft::utils::should_skip_optimization_step;
use crate::src::compiler::write_barrier_kind::WriteBarrierKind;
use crate::src::sandbox::trusted_pointer_tag::TRUSTED_POINTER_NULL_TAG;
use crate::test_::unittests::copies::src::compiler::turboshaft::assembler::AssemblerStoreStoreEliminationReducer;

impl StoreStoreEliminationReducer<EmitProjectionReducerStoreStoreEliminationReducer> {
    #[inline]
    pub unsafe fn reduce_input_graph_store(this: *mut Self, ig_index: OpIndex, store: *const StoreOp) -> OpIndex {
        if should_skip_optimization_step() {
            return UniformReducerAdapterStoreStoreEliminationReducer::reduce_input_graph_store_3::<
                AssemblerStoreStoreEliminationReducer,
                list1,
            >(this as *mut UniformReducerAdapterStoreStoreEliminationReducer, ig_index, store);
        }
        if SetOpIndexZoneAllocator::count::<()>(&raw const (*this).eliminable_stores.base, &raw const ig_index) > 0 {
            return OpIndex::invalid();
        } else if MapUsizeOpIndex::count(&raw const (*this).mergeable_store_pairs.base, &raw const ig_index) > 0 {
            let value = AssemblerOpInterface::<ReducerBase<GraphEmitterStoreStoreEliminationReducer>>::word64_constant(
                &raw mut (*Self::asm::<AssemblerStoreStoreEliminationReducer>(this)).base_reducer_stack
                    as *mut AssemblerOpInterface<ReducerBase<GraphEmitterStoreStoreEliminationReducer>>,
                *MapUsizeOpIndex::index(&raw mut (*this).mergeable_store_pairs.base, &raw const ig_index),
            )
            .base;
            AssemblerOpInterface::<ReducerBase<GraphEmitterStoreStoreEliminationReducer>>::store(&raw mut (*Self::asm::<AssemblerStoreStoreEliminationReducer>(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterStoreStoreEliminationReducer>>, GraphVisitor::<StoreStoreEliminationReducer<EmitProjectionReducerStoreStoreEliminationReducer>>::map_to_new_graph_op_index_op_index_assembler_stack_bottom_graph_emitter_reducer_base_assembler_op_interface_emit_projection_reducer_store_store_elimination_reducer_no_can_be_invalid(&raw mut (*Self::asm::<AssemblerStoreStoreEliminationReducer>(this)).base_reducer_stack, StoreOp::base(store), -1), value, LoadOpKind::tagged_base(), MemoryRepresentation::uint64(), WriteBarrierKind::NoWriteBarrier, (*store).offset, false, TRUSTED_POINTER_NULL_TAG);
            return OpIndex::invalid();
        }
        UniformReducerAdapterStoreStoreEliminationReducer::reduce_input_graph_store_3::<
            AssemblerStoreStoreEliminationReducer,
            list1,
        >(this as *mut UniformReducerAdapterStoreStoreEliminationReducer, ig_index, store)
    }
}
