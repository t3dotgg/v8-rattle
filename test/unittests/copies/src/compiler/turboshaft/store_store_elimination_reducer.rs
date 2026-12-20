// Copyright 2023 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/turboshaft/store-store-elimination-reducer-inl.h

use crate::src::compiler::turboshaft::index::OpIndex;
use crate::src::compiler::turboshaft::operations::{LoadOp_Kind, StoreOp};
use crate::src::compiler::turboshaft::representations::MemoryRepresentation;
use crate::src::compiler::turboshaft::store_store_elimination_reducer::RedundantStoreAnalysis;
use crate::src::compiler::turboshaft::utils::ShouldSkipOptimizationStep;
use crate::src::compiler::write_barrier_kind::kNoWriteBarrier;
use crate::src::copies::lib::map::map_OpIndex_usize_9cb4;
use crate::src::copies::lib::set::set_OpIndex_c1e0;
use crate::src::flags::flags::v8_flags;
use crate::src::sandbox::trusted_pointer_tag::kTrustedPointerNullTag;
use crate::src::zone::zone_containers::{ZoneMap_OpIndex_usize, ZoneSet_OpIndex};
use crate::test_::unittests::copies::src::compiler::turboshaft::assembler::{
    AssemblerOpInterface_3ea3, Assembler_GraphVisitor_79d5, EmitProjectionReducer_89b7,
};
use crate::test_::unittests::copies::src::compiler::turboshaft::copying_phase::GraphVisitor_eef9;
use crate::test_::unittests::copies::src::compiler::turboshaft::uniform_reducer_adapter::UniformReducerAdapter_81df;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StoreStoreEliminationReducer_9812 {
    pub base: EmitProjectionReducer_89b7,
    pub analysis_: RedundantStoreAnalysis,
    pub eliminable_stores_: ZoneSet_OpIndex,
    pub mergeable_store_pairs_: ZoneMap_OpIndex_usize,
}

impl StoreStoreEliminationReducer_9812 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        EmitProjectionReducer_89b7::ctor(this as *mut EmitProjectionReducer_89b7);
        RedundantStoreAnalysis::ctor(
            &raw mut (*this).analysis_,
            Assembler_GraphVisitor_79d5::input_graph(Self::Asm(this)),
            Assembler_GraphVisitor_79d5::phase_zone(Self::Asm(this)),
        );
        ZoneSet_OpIndex::ctor(
            &raw mut (*this).eliminable_stores_,
            Assembler_GraphVisitor_79d5::phase_zone(Self::Asm(this)),
        );
        ZoneMap_OpIndex_usize::ctor(
            &raw mut (*this).mergeable_store_pairs_,
            Assembler_GraphVisitor_79d5::phase_zone(Self::Asm(this)),
        );
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        ZoneMap_OpIndex_usize::dtor(&raw mut (*this).mergeable_store_pairs_);
        ZoneSet_OpIndex::dtor(&raw mut (*this).eliminable_stores_);
        RedundantStoreAnalysis::dtor(&raw mut (*this).analysis_);
        EmitProjectionReducer_89b7::dtor(this as *mut EmitProjectionReducer_89b7);
    }

    #[inline]
    pub unsafe fn Asm(this: *mut Self) -> *mut Assembler_GraphVisitor_79d5 {
        (this as *mut u8).sub(32) as *mut Assembler_GraphVisitor_79d5
    }

    #[inline]
    pub unsafe fn Analyze(this: *mut Self) {
        if (*v8_flags.p()).turbo_store_elimination.to_bool() {
            RedundantStoreAnalysis::Run(
                &raw mut (*this).analysis_,
                &raw mut (*this).eliminable_stores_,
                &raw mut (*this).mergeable_store_pairs_,
            );
        }
    }

    #[inline]
    pub unsafe fn ReduceInputGraphStore(this: *mut Self, ig_index: OpIndex, store: *const StoreOp) -> OpIndex {
        if ShouldSkipOptimizationStep() {
            return UniformReducerAdapter_81df::ReduceInputGraphStore(
                this as *mut UniformReducerAdapter_81df,
                ig_index,
                store,
            );
        }
        if set_OpIndex_c1e0::count(&raw const (*this).eliminable_stores_.base, &raw const ig_index) > 0 {
            return OpIndex::Invalid();
        } else if map_OpIndex_usize_9cb4::count(&raw const (*this).mergeable_store_pairs_.base, &raw const ig_index) > 0
        {
            let value = AssemblerOpInterface_3ea3::Word64Constant(
                &raw mut (*Self::Asm(this)).base_GraphVisitor_eef9.base.base.base.base.base.base.base,
                *map_OpIndex_usize_9cb4::op_index(&raw mut (*this).mergeable_store_pairs_.base, &raw const ig_index),
            )
            .base;
            AssemblerOpInterface_3ea3::Store(
                &raw mut (*Self::Asm(this)).base_GraphVisitor_eef9.base.base.base.base.base.base.base,
                GraphVisitor_eef9::MapToNewGraph_0(
                    &raw mut (*Self::Asm(this)).base_GraphVisitor_eef9,
                    StoreOp::base(store),
                    -1,
                ),
                value,
                LoadOp_Kind::TaggedBase(),
                MemoryRepresentation::Uint64(),
                kNoWriteBarrier,
                (*store).offset,
                false,
                kTrustedPointerNullTag,
            );
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_81df::ReduceInputGraphStore(this as *mut UniformReducerAdapter_81df, ig_index, store)
    }
}
