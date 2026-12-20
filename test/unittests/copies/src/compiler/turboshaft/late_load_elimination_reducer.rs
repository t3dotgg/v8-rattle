// Copyright 2023 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/turboshaft/late-load-elimination-reducer.h

use crate::src::compiler::turboshaft::index::{OpIndex, V_HeapObject, V_None_, V_Object};
use crate::src::compiler::turboshaft::late_load_elimination_reducer::{
    LateLoadEliminationAnalyzer, LateLoadEliminationAnalyzer_RawBaseAssumption,
    late_load_elimination_analyzer_raw_base_assumption,
};
use crate::src::compiler::turboshaft::operations::{ChangeOp, LoadOp, LoadTrustedPointerOp, TaggedBitcastOp};
use crate::src::compiler::turboshaft::phase::{PipelineData, turboshaft_pipeline_kind};
use crate::src::compiler::turboshaft::representations::{MemoryRepresentation, RegisterRepresentation};
use crate::src::flags::flags::v8_flags;
use crate::src::zone::zone_compact_set::ZoneCompactSet_MapRef;
use crate::test_::unittests::copies::src::compiler::turboshaft::assembler::{
    AssemblerOpInterface_52c4, Assembler_GraphVisitor_accf, EmitProjectionReducer_6235,
};
use crate::test_::unittests::copies::src::compiler::turboshaft::copying_phase::GraphVisitor_a230;
use crate::test_::unittests::copies::src::compiler::turboshaft::uniform_reducer_adapter::UniformReducerAdapter_c8d0;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LateLoadEliminationReducer_4396 {
    pub base: EmitProjectionReducer_6235,
    pub raw_base_assumption_: LateLoadEliminationAnalyzer_RawBaseAssumption,
    pub analyzer_: LateLoadEliminationAnalyzer,
}

impl LateLoadEliminationReducer_4396 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        EmitProjectionReducer_6235::ctor(this as *mut EmitProjectionReducer_6235);
        (*this).raw_base_assumption_ =
            if PipelineData::pipeline_kind(Assembler_GraphVisitor_accf::data(Self::Asm(this)))
                == turboshaft_pipeline_kind::kCSA
            {
                late_load_elimination_analyzer_raw_base_assumption::kMaybeInnerPointer
            } else {
                late_load_elimination_analyzer_raw_base_assumption::kNoInnerPointer
            };
        LateLoadEliminationAnalyzer::ctor(
            &raw mut (*this).analyzer_,
            Assembler_GraphVisitor_accf::data(Self::Asm(this)),
            Assembler_GraphVisitor_accf::modifiable_input_graph(Self::Asm(this)),
            Assembler_GraphVisitor_accf::phase_zone(Self::Asm(this)),
            PipelineData::broker(Assembler_GraphVisitor_accf::data(Self::Asm(this))),
            (*this).raw_base_assumption_,
        );
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        LateLoadEliminationAnalyzer::dtor(&raw mut (*this).analyzer_);
        EmitProjectionReducer_6235::dtor(this as *mut EmitProjectionReducer_6235);
    }

    #[inline]
    pub unsafe fn Asm(this: *mut Self) -> *mut Assembler_GraphVisitor_accf {
        (this as *mut u8).sub(32) as *mut Assembler_GraphVisitor_accf
    }

    #[inline]
    pub unsafe fn Analyze(this: *mut Self) {
        if (*v8_flags.p()).turboshaft_load_elimination.to_bool() {
            LateLoadEliminationAnalyzer::Run(&raw mut (*this).analyzer_);
        }
    }

    #[inline]
    pub unsafe fn ReduceInputGraphLoad(this: *mut Self, ig_index: OpIndex, load: *const LoadOp) -> OpIndex {
        if (*v8_flags.p()).turboshaft_load_elimination.to_bool() {
            let replacement = LateLoadEliminationAnalyzer::GetReplacement(&raw mut (*this).analyzer_, ig_index);
            if replacement.IsLoadElimination() {
                let replacement_ig_index: OpIndex = replacement.replacement();
                let replacement_idx = GraphVisitor_a230::MapToNewGraph_0(
                    &raw mut (*Self::Asm(this)).base_GraphVisitor_a230,
                    replacement_ig_index,
                    -1,
                );
                // The replacement might itself be a load that int32-truncated.
                if LateLoadEliminationAnalyzer::GetReplacement(&raw mut (*this).analyzer_, replacement_ig_index)
                    .IsTaggedLoadToInt32Load()
                {}
                return replacement_idx;
            } else if replacement.IsTaggedLoadToInt32Load() {
                let mut loaded_rep = (*load).loaded_rep;
                let mut result_rep = (*load).result_rep;
                loaded_rep = MemoryRepresentation::Int32();
                result_rep = RegisterRepresentation::Word32();
                return AssemblerOpInterface_52c4::Load(
                    &raw mut (*Self::Asm(this)).base_GraphVisitor_a230.base.base.base.base.base.base.base,
                    GraphVisitor_a230::MapToNewGraph_0(
                        &raw mut (*Self::Asm(this)).base_GraphVisitor_a230,
                        LoadOp::base(load),
                        -1,
                    ),
                    GraphVisitor_a230::MapToNewGraph_0_OptionalOpIndex(
                        &raw mut (*Self::Asm(this)).base_GraphVisitor_a230,
                        LoadOp::index(load),
                        -1,
                    ),
                    (*load).kind,
                    loaded_rep,
                    result_rep,
                    (*load).offset,
                    (*load).element_size_log2,
                );
            }
        }
        UniformReducerAdapter_c8d0::ReduceInputGraphLoad(this as *mut UniformReducerAdapter_c8d0, ig_index, load)
    }

    #[inline]
    pub unsafe fn ReduceInputGraphChange(this: *mut Self, ig_index: OpIndex, change: *const ChangeOp) -> OpIndex {
        if (*v8_flags.p()).turboshaft_load_elimination.to_bool() {
            let replacement = LateLoadEliminationAnalyzer::GetReplacement(&raw mut (*this).analyzer_, ig_index);
            if replacement.IsInt32TruncationElimination() {
                return GraphVisitor_a230::MapToNewGraph_0(
                    &raw mut (*Self::Asm(this)).base_GraphVisitor_a230,
                    replacement.replacement(),
                    -1,
                );
            }
        }
        UniformReducerAdapter_c8d0::ReduceInputGraphChange(this as *mut UniformReducerAdapter_c8d0, ig_index, change)
    }

    #[inline]
    pub unsafe fn ReduceInputGraphTaggedBitcast(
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
        UniformReducerAdapter_c8d0::ReduceInputGraphTaggedBitcast(
            this as *mut UniformReducerAdapter_c8d0,
            ig_index,
            bitcast,
        )
    }

    #[inline]
    pub unsafe fn ReduceAssumeMap(this: *mut Self, p1: V_HeapObject, p2: ZoneCompactSet_MapRef) -> V_None_ {
        // AssumeMaps are currently not used after Load Elimination. We thus remove
        // them now. If they ever become needed for later optimizations, we could
        // consider leaving them in the graph and just ignoring them in the
        // Instruction Selector.
        V_None_::new()
    }

    #[inline]
    pub unsafe fn ReduceInputGraphLoadTrustedPointer(
        this: *mut Self,
        ig_index: V_Object,
        load: *const LoadTrustedPointerOp,
    ) -> V_Object {
        if (*v8_flags.p()).turboshaft_trusted_load_elimination.to_bool() {
            let replacement = LateLoadEliminationAnalyzer::GetReplacement(&raw mut (*this).analyzer_, ig_index.base);
            if replacement.IsLoadElimination() {
                let replacement_ig_index: OpIndex = replacement.replacement();
                let replacement_idx = GraphVisitor_a230::MapToNewGraph_0(
                    &raw mut (*Self::Asm(this)).base_GraphVisitor_a230,
                    replacement_ig_index,
                    -1,
                );
                return V_Object::new_OpIndex(replacement_idx);
            }
        }
        V_Object::new_OpIndex(UniformReducerAdapter_c8d0::ReduceInputGraphLoadTrustedPointer(
            this as *mut UniformReducerAdapter_c8d0,
            ig_index.base,
            load,
        ))
    }
}
