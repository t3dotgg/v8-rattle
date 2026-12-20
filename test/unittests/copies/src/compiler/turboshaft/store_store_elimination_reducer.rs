// Copyright 2023 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/turboshaft/store-store-elimination-reducer-inl.h

use crate::lib::map::MapUsizeOpIndex;
use crate::lib::set::SetOpIndexZoneAllocator;
use crate::src::compiler::turboshaft::assembler::{
    AssemblerData, AssemblerOpInterfaceStoreStoreEliminationReducer, EmitProjectionReducer,
};
use crate::src::compiler::turboshaft::copying_phase::GraphVisitor;
use crate::src::compiler::turboshaft::index::OpIndex;
use crate::src::compiler::turboshaft::operations::{LoadOpKind, StoreOp};
use crate::src::compiler::turboshaft::representations::MemoryRepresentation;
use crate::src::compiler::turboshaft::store_store_elimination_reducer::StoreStoreEliminationReducer;
use crate::src::compiler::turboshaft::uniform_reducer_adapter::UniformReducerAdapter;
use crate::src::compiler::turboshaft::utils::should_skip_optimization_step;
use crate::src::compiler::write_barrier_kind::WriteBarrierKind;
use crate::src::sandbox::trusted_pointer_tag::TRUSTED_POINTER_NULL_TAG;
use crate::test_::unittests::copies::src::compiler::turboshaft::assembler::AssemblerStoreStoreEliminationReducer;

impl StoreStoreEliminationReducer<EmitProjectionReducer<AssemblerOpInterfaceStoreStoreEliminationReducer>> {
    #[inline]
    pub unsafe fn reduce_input_graph_store(this: *mut Self, ig_index: OpIndex, store: *const StoreOp) -> OpIndex {
        if should_skip_optimization_step() {
            return UniformReducerAdapter::reduce_input_graph_store_5(
                this as *mut UniformReducerAdapter<AssemblerOpInterfaceStoreStoreEliminationReducer>,
                ig_index,
                store,
            );
        }
        if SetOpIndexZoneAllocator::count::<()>(&raw const (*this).eliminable_stores.base, &raw const ig_index) > 0 {
            return OpIndex::invalid();
        } else if MapUsizeOpIndex::count(&raw const (*this).mergeable_store_pairs.base, &raw const ig_index) > 0 {
            // DCHECK(COMPRESS_POINTERS_BOOL);
            let value = AssemblerOpInterfaceStoreStoreEliminationReducer::word64_constant(
                rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerStoreStoreEliminationReducer>(this)),
                *MapUsizeOpIndex::index_copy(&raw mut (*this).mergeable_store_pairs.base, &raw const ig_index),
            )
            .base;
            AssemblerOpInterfaceStoreStoreEliminationReducer::store_i32_2(
                rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerStoreStoreEliminationReducer>(this)),
                GraphVisitor::<
                    StoreStoreEliminationReducer<
                        EmitProjectionReducer<AssemblerOpInterfaceStoreStoreEliminationReducer>,
                    >,
                >::map_to_new_graph_op_index_op_index::<AssemblerStoreStoreEliminationReducer>(
                    rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerStoreStoreEliminationReducer>(this)),
                    StoreOp::base(store),
                    -1,
                ),
                value,
                LoadOpKind::tagged_base(),
                MemoryRepresentation::uint64(),
                WriteBarrierKind::NoWriteBarrier,
                (*store).offset,
                false,
                TRUSTED_POINTER_NULL_TAG,
            );
            return OpIndex::invalid();
        }
        UniformReducerAdapter::reduce_input_graph_store_5(
            this as *mut UniformReducerAdapter<AssemblerOpInterfaceStoreStoreEliminationReducer>,
            ig_index,
            store,
        )
    }
}
