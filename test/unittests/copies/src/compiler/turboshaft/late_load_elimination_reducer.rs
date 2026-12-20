// Copyright 2023 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/turboshaft/late-load-elimination-reducer.h

use crate::src::compiler::heap_refs::MapRef;
use crate::src::compiler::turboshaft::assembler::{
    AssemblerOpInterface, EmitProjectionReducer_6235, GraphEmitter_b1b8, ReducerBase,
};
use crate::src::compiler::turboshaft::copying_phase::GraphVisitor;
use crate::src::compiler::turboshaft::index::{None_, OpIndex, V};
use crate::src::compiler::turboshaft::late_load_elimination_reducer::{
    LateLoadEliminationAnalyzer, late_load_elimination_analyzer_raw_base_assumption,
    turboshaft_LateLoadEliminationReducer_5058f,
};
use crate::src::compiler::turboshaft::operations::{ChangeOp, LoadOp, LoadTrustedPointerOp, TaggedBitcastOp};
use crate::src::compiler::turboshaft::phase::{PipelineData, turboshaft_pipeline_kind};
use crate::src::compiler::turboshaft::representations::{MemoryRepresentation, RegisterRepresentation};
use crate::src::compiler::turboshaft::uniform_reducer_adapter::UniformReducerAdapter_c8d0;
use crate::src::flags::flags::v8_flags;
use crate::src::objects::heap_object::HeapObject;
use crate::src::objects::objects::Object;
use crate::src::zone::zone_compact_set::ZoneCompactSet;
use crate::test_::unittests::copies::src::compiler::turboshaft::assembler::Assembler_GraphVisitor_accf;

impl turboshaft_LateLoadEliminationReducer_5058f<EmitProjectionReducer_6235> {
    #[inline]
    pub unsafe fn turboshaft_ctor_9c40c(this: *mut Self) {
        EmitProjectionReducer_6235::turboshaft_ctor_7c4c5(this as *mut EmitProjectionReducer_6235);
        (*this).raw_base_assumption_ = if PipelineData::pipeline_kind(Assembler_GraphVisitor_accf::data(Self::Asm::<
            Assembler_GraphVisitor_accf,
        >(this)))
            == turboshaft_pipeline_kind::kCSA
        {
            late_load_elimination_analyzer_raw_base_assumption::kMaybeInnerPointer
        } else {
            late_load_elimination_analyzer_raw_base_assumption::kNoInnerPointer
        };
        LateLoadEliminationAnalyzer::ctor(
            &raw mut (*this).analyzer_,
            Assembler_GraphVisitor_accf::data(Self::Asm::<Assembler_GraphVisitor_accf>(this)),
            Assembler_GraphVisitor_accf::modifiable_input_graph(Self::Asm::<Assembler_GraphVisitor_accf>(this)),
            Assembler_GraphVisitor_accf::phase_zone(Self::Asm::<Assembler_GraphVisitor_accf>(this)),
            PipelineData::broker(Assembler_GraphVisitor_accf::data(Self::Asm::<Assembler_GraphVisitor_accf>(this))),
            (*this).raw_base_assumption_,
        );
    }

    #[inline]
    pub unsafe fn turboshaft_dtor_4ce13(this: *mut Self) {
        LateLoadEliminationAnalyzer::dtor(&raw mut (*this).analyzer_);
        EmitProjectionReducer_6235::turboshaft_dtor_1f635(this as *mut EmitProjectionReducer_6235);
    }

    #[inline]
    pub unsafe fn turboshaft_ReduceInputGraphLoad_OpIndex_LoadOp_ref_cdfed(
        this: *mut Self,
        ig_index: OpIndex,
        load: *const LoadOp,
    ) -> OpIndex {
        if (*v8_flags.p()).turboshaft_load_elimination.to_bool() {
            let replacement = LateLoadEliminationAnalyzer::GetReplacement(&raw mut (*this).analyzer_, ig_index);
            if replacement.IsLoadElimination() {
                let replacement_ig_index = replacement.replacement();
                let replacement_idx = GraphVisitor::<
                    turboshaft_LateLoadEliminationReducer_5058f<EmitProjectionReducer_6235>,
                >::turboshaft_MapToNewGraph_0_OpIndex_i32_237_d0c22(
                    &raw mut (*Self::Asm::<Assembler_GraphVisitor_accf>(this)).base_GraphVisitor_a230,
                    replacement_ig_index,
                    -1,
                );
                // The replacement might itself be a load that int32-truncated.
                LateLoadEliminationAnalyzer::GetReplacement(&raw mut (*this).analyzer_, replacement_ig_index)
                    .IsTaggedLoadToInt32Load();
                return replacement_idx;
            } else if replacement.IsTaggedLoadToInt32Load() {
                let loaded_rep = MemoryRepresentation::Int32();
                let result_rep = RegisterRepresentation::Word32();
                return AssemblerOpInterface::<ReducerBase<GraphEmitter_b1b8>>::turboshaft_Load_OpIndex_OptionalOpIndex_Kind_MemoryRepresentati_4db9a(&raw mut (*Self::Asm::<Assembler_GraphVisitor_accf>(this)).base_GraphVisitor_a230.base.base.base.base.base.base.base, GraphVisitor::<turboshaft_LateLoadEliminationReducer_5058f<EmitProjectionReducer_6235>>::turboshaft_MapToNewGraph_0_OpIndex_i32_237_d0c22(&raw mut (*Self::Asm::<Assembler_GraphVisitor_accf>(this)).base_GraphVisitor_a230, LoadOp::base(load), -1), GraphVisitor::<turboshaft_LateLoadEliminationReducer_5058f<EmitProjectionReducer_6235>>::turboshaft_MapToNewGraph_0_OptionalOpIndex_i32_464_ca7f7(&raw mut (*Self::Asm::<Assembler_GraphVisitor_accf>(this)).base_GraphVisitor_a230, LoadOp::index(load), -1), (*load).kind, loaded_rep, result_rep, (*load).offset, (*load).element_size_log2);
            }
        }
        UniformReducerAdapter_c8d0::turboshaft_ReduceInputGraphLoad_OpIndex_LoadOp_ref_1b0d2(
            this as *mut UniformReducerAdapter_c8d0,
            ig_index,
            load,
        )
    }

    #[inline]
    pub unsafe fn turboshaft_ReduceInputGraphChange_OpIndex_ChangeOp_ref_0c508(
        this: *mut Self,
        ig_index: OpIndex,
        change: *const ChangeOp,
    ) -> OpIndex {
        if (*v8_flags.p()).turboshaft_load_elimination.to_bool() {
            let replacement = LateLoadEliminationAnalyzer::GetReplacement(&raw mut (*this).analyzer_, ig_index);
            if replacement.IsInt32TruncationElimination() {
                return GraphVisitor::<turboshaft_LateLoadEliminationReducer_5058f<EmitProjectionReducer_6235>>::turboshaft_MapToNewGraph_0_OpIndex_i32_237_d0c22(&raw mut (*Self::Asm::<Assembler_GraphVisitor_accf>(this)).base_GraphVisitor_a230, replacement.replacement(), -1);
            }
        }
        UniformReducerAdapter_c8d0::turboshaft_ReduceInputGraphChange_OpIndex_ChangeOp_ref_e8c08(
            this as *mut UniformReducerAdapter_c8d0,
            ig_index,
            change,
        )
    }

    #[inline]
    pub unsafe fn turboshaft_ReduceInputGraphTaggedBitcast_OpIndex_TaggedBitcastOp_ref_021d0(
        this: *mut Self,
        ig_index: OpIndex,
        bitcast: *const TaggedBitcastOp,
    ) -> OpIndex {
        if (*v8_flags.p()).turboshaft_load_elimination.to_bool() {
            let replacement = LateLoadEliminationAnalyzer::GetReplacement(&raw mut (*this).analyzer_, ig_index);
            if replacement.IsTaggedBitcastElimination() {
                return OpIndex::Invalid();
            }
        }
        UniformReducerAdapter_c8d0::turboshaft_ReduceInputGraphTaggedBitcast_OpIndex_TaggedBitcastOp_ref_9c672(
            this as *mut UniformReducerAdapter_c8d0,
            ig_index,
            bitcast,
        )
    }

    #[inline]
    pub unsafe fn turboshaft_ReduceAssumeMap_V_HeapObject_ZoneCompactSet_MapRef_8875a(
        this: *mut Self,
        p1: V<HeapObject>,
        p2: ZoneCompactSet<MapRef>,
    ) -> V<None_> {
        // AssumeMaps are currently not used after Load Elimination. We thus remove
        // them now. If they ever become needed for later optimizations, we could
        // consider leaving them in the graph and just ignoring them in the
        // Instruction Selector.
        V::<None_>::new()
    }

    #[inline]
    pub unsafe fn turboshaft_ReduceInputGraphLoadTrustedPointer_V_Object_LoadTrustedPointerOp_ref_c4cc5(
        this: *mut Self,
        ig_index: V<Object>,
        load: *const LoadTrustedPointerOp,
    ) -> V<Object> {
        if (*v8_flags.p()).turboshaft_trusted_load_elimination.to_bool() {
            let replacement = LateLoadEliminationAnalyzer::GetReplacement(&raw mut (*this).analyzer_, ig_index.base);
            if replacement.IsLoadElimination() {
                let replacement_ig_index = replacement.replacement();
                let replacement_idx = GraphVisitor::<
                    turboshaft_LateLoadEliminationReducer_5058f<EmitProjectionReducer_6235>,
                >::turboshaft_MapToNewGraph_0_OpIndex_i32_237_d0c22(
                    &raw mut (*Self::Asm::<Assembler_GraphVisitor_accf>(this)).base_GraphVisitor_a230,
                    replacement_ig_index,
                    -1,
                );
                return V::<Object>::new_OpIndex(replacement_idx);
            }
        }
        V::<Object>::new_OpIndex(UniformReducerAdapter_c8d0::turboshaft_ReduceInputGraphLoadTrustedPointer_OpIndex_LoadTrustedPointerOp_ref_da64f(this as *mut UniformReducerAdapter_c8d0, ig_index.base, load))
    }
}
