// Copyright 2023 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/turboshaft/store-store-elimination-reducer-inl.h

use crate::lib::map::map_OpIndex_usize_9cb4;
use crate::lib::set::set_OpIndex_c1e0;
use crate::src::compiler::turboshaft::assembler::{
    AssemblerOpInterface, EmitProjectionReducer_89b7, GraphEmitter_95e7, ReducerBase,
};
use crate::src::compiler::turboshaft::copying_phase::GraphVisitor;
use crate::src::compiler::turboshaft::index::OpIndex;
use crate::src::compiler::turboshaft::operations::{LoadOp_Kind, StoreOp};
use crate::src::compiler::turboshaft::representations::MemoryRepresentation;
use crate::src::compiler::turboshaft::store_store_elimination_reducer::{
    RedundantStoreAnalysis, StoreStoreEliminationReducer,
};
use crate::src::compiler::turboshaft::uniform_reducer_adapter::UniformReducerAdapter_81df;
use crate::src::compiler::turboshaft::utils::ShouldSkipOptimizationStep;
use crate::src::compiler::write_barrier_kind::kNoWriteBarrier;
use crate::src::sandbox::trusted_pointer_tag::kTrustedPointerNullTag;
use crate::src::zone::zone_containers::{ZoneMap_OpIndex_usize, ZoneSet_OpIndex};
use crate::test_::unittests::copies::src::compiler::turboshaft::assembler::Assembler_GraphVisitor_79d5;

impl StoreStoreEliminationReducer<EmitProjectionReducer_89b7> {
    #[inline]
    pub unsafe fn turboshaft_ctor_abdba(this: *mut Self) {
        EmitProjectionReducer_89b7::turboshaft_ctor_36362(this as *mut EmitProjectionReducer_89b7);
        RedundantStoreAnalysis::ctor(
            &raw mut (*this).analysis_,
            Assembler_GraphVisitor_79d5::input_graph(Self::Asm::<Assembler_GraphVisitor_79d5>(this)),
            Assembler_GraphVisitor_79d5::phase_zone(Self::Asm::<Assembler_GraphVisitor_79d5>(this)),
        );
        ZoneSet_OpIndex::ctor(
            &raw mut (*this).eliminable_stores_,
            Assembler_GraphVisitor_79d5::phase_zone(Self::Asm::<Assembler_GraphVisitor_79d5>(this)),
        );
        ZoneMap_OpIndex_usize::ctor(
            &raw mut (*this).mergeable_store_pairs_,
            Assembler_GraphVisitor_79d5::phase_zone(Self::Asm::<Assembler_GraphVisitor_79d5>(this)),
        );
    }

    #[inline]
    pub unsafe fn turboshaft_dtor_b199d(this: *mut Self) {
        ZoneMap_OpIndex_usize::dtor(&raw mut (*this).mergeable_store_pairs_);
        ZoneSet_OpIndex::internal_dtor_76297(&raw mut (*this).eliminable_stores_);
        RedundantStoreAnalysis::dtor(&raw mut (*this).analysis_);
        EmitProjectionReducer_89b7::turboshaft_dtor_1f635(this as *mut EmitProjectionReducer_89b7);
    }

    #[inline]
    pub unsafe fn turboshaft_ReduceInputGraphStore_OpIndex_StoreOp_ref_dc564(
        this: *mut Self,
        ig_index: OpIndex,
        store: *const StoreOp,
    ) -> OpIndex {
        if ShouldSkipOptimizationStep() {
            return UniformReducerAdapter_81df::turboshaft_ReduceInputGraphStore_OpIndex_StoreOp_ref_6c474(
                this as *mut UniformReducerAdapter_81df,
                ig_index,
                store,
            );
        }
        if set_OpIndex_c1e0::count_OpIndex_ref(&raw const (*this).eliminable_stores_.base, &raw const ig_index) > 0 {
            return OpIndex::Invalid();
        } else if map_OpIndex_usize_9cb4::count(&raw const (*this).mergeable_store_pairs_.base, &raw const ig_index) > 0
        {
            let value = AssemblerOpInterface::<ReducerBase<GraphEmitter_95e7>>::turboshaft_Word64Constant_usize_87910(
                &raw mut (*Self::Asm::<Assembler_GraphVisitor_79d5>(this))
                    .base_GraphVisitor_eef9
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base,
                *map_OpIndex_usize_9cb4::op_index_OpIndex_ref(
                    &raw mut (*this).mergeable_store_pairs_.base,
                    &raw const ig_index,
                ),
            )
            .base;
            AssemblerOpInterface::<ReducerBase<GraphEmitter_95e7>>::turboshaft_Store_OpIndex_OpIndex_Kind_MemoryRepresentation_Write_e7da2(&raw mut (*Self::Asm::<Assembler_GraphVisitor_79d5>(this)).base_GraphVisitor_eef9.base.base.base.base.base.base.base, GraphVisitor::<StoreStoreEliminationReducer<EmitProjectionReducer_89b7>>::turboshaft_MapToNewGraph_0_OpIndex_i32_237_bd8fe(&raw mut (*Self::Asm::<Assembler_GraphVisitor_79d5>(this)).base_GraphVisitor_eef9, StoreOp::base(store), -1), value, LoadOp_Kind::TaggedBase(), MemoryRepresentation::Uint64(), kNoWriteBarrier, (*store).offset, false, kTrustedPointerNullTag);
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_81df::turboshaft_ReduceInputGraphStore_OpIndex_StoreOp_ref_6c474(
            this as *mut UniformReducerAdapter_81df,
            ig_index,
            store,
        )
    }
}
