// Copyright 2023 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/turboshaft/store-store-elimination-reducer-inl.h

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
use rt::{Place as _, Ptr, Text as _};

impl StoreStoreEliminationReducer<EmitProjectionReducer<AssemblerOpInterfaceStoreStoreEliminationReducer>> {
    #[inline]
    pub unsafe fn construct(&self) {
        EmitProjectionReducer::<AssemblerOpInterfaceStoreStoreEliminationReducer>::construct(self);
        self.analysis.construct(
            self.asm::<AssemblerStoreStoreEliminationReducer>().input_graph(),
            self.asm::<AssemblerStoreStoreEliminationReducer>().phase_zone(),
        );
        self.eliminable_stores.construct(self.asm::<AssemblerStoreStoreEliminationReducer>().phase_zone());
        self.mergeable_store_pairs.construct(self.asm::<AssemblerStoreStoreEliminationReducer>().phase_zone());
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.mergeable_store_pairs.destroy();
        self.eliminable_stores.destroy();
        self.analysis.destroy();
        EmitProjectionReducer::<AssemblerOpInterfaceStoreStoreEliminationReducer>::destroy(self);
    }

    #[inline]
    pub unsafe fn reduce_input_graph_store(&self, ig_index: OpIndex, store: Ptr<StoreOp>) -> OpIndex {
        if should_skip_optimization_step() {
            return UniformReducerAdapter::<AssemblerOpInterfaceStoreStoreEliminationReducer>::reduce_input_graph_store_2::<AssemblerStoreStoreEliminationReducer, StoreStoreEliminationReducer<EmitProjectionReducer<AssemblerOpInterfaceStoreStoreEliminationReducer>>>(self, ig_index, store);
        }
        if SetOpIndexZoneAllocator::count(&self.eliminable_stores, ig_index.p()) > 0 {
            return OpIndex::invalid();
        } else if self.mergeable_store_pairs.count(ig_index.p()) > 0 {
            // DCHECK(COMPRESS_POINTERS_BOOL);
            let value = rt::base_after!(
                self.asm::<AssemblerStoreStoreEliminationReducer>(),
                AssemblerData,
                AssemblerOpInterfaceStoreStoreEliminationReducer
            )
            .word64_constant(*self.mergeable_store_pairs.index_copy(ig_index.p()))
            .base;
            rt::base_after!(
                self.asm::<AssemblerStoreStoreEliminationReducer>(),
                AssemblerData,
                AssemblerOpInterfaceStoreStoreEliminationReducer
            )
            .store(
                rt::base_after!(
                    self.asm::<AssemblerStoreStoreEliminationReducer>(),
                    AssemblerData,
                    GraphVisitor<
                        StoreStoreEliminationReducer<
                            EmitProjectionReducer<AssemblerOpInterfaceStoreStoreEliminationReducer>,
                        >,
                    >
                )
                .map_to_new_graph_op_index_op_index_no_can_be_invalid::<AssemblerStoreStoreEliminationReducer>(
                    store.base(),
                    -1,
                ),
                value,
                LoadOpKind::tagged_base(),
                MemoryRepresentation::uint64(),
                WriteBarrierKind::NoWriteBarrier,
                store.offset,
                false,
                TRUSTED_POINTER_NULL_TAG,
            );
            return OpIndex::invalid();
        }
        UniformReducerAdapter::<AssemblerOpInterfaceStoreStoreEliminationReducer>::reduce_input_graph_store_2::<
            AssemblerStoreStoreEliminationReducer,
            StoreStoreEliminationReducer<EmitProjectionReducer<AssemblerOpInterfaceStoreStoreEliminationReducer>>,
        >(self, ig_index, store)
    }
}
