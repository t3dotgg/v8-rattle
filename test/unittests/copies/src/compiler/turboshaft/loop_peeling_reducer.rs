// Copyright 2023 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/turboshaft/loop-peeling-reducer.h

use crate::src::base::enum_set::EnumSet;
use crate::src::common::scoped_modification::ScopedModification;
use crate::src::compiler::js_heap_broker::JSHeapBroker;
use crate::src::compiler::turboshaft::assembler::{
    AssemblerData, AssemblerOpInterface, EmitProjectionReducer_4070, GraphEmitter_9147, ReducerBase,
};
use crate::src::compiler::turboshaft::copying_phase::GraphVisitor;
use crate::src::compiler::turboshaft::graph::Block;
use crate::src::compiler::turboshaft::index::{Any, None_, OpIndex, V};
use crate::src::compiler::turboshaft::loop_finder::LoopFinder;
use crate::src::compiler::turboshaft::loop_peeling_reducer::{
    LoopPeelingReducer_PeelingStatus, kMaxSizeForPeeling, loop_peeling_reducer_peeling_status,
};
use crate::src::compiler::turboshaft::operations::{GotoOp, JSStackCheckOp, PhiOp, WasmStackCheckOp};
use crate::src::compiler::turboshaft::phase::PipelineData;
use crate::src::compiler::turboshaft::uniform_reducer_adapter::UniformReducerAdapter_1add;
use crate::src::compiler::turboshaft::utils::ShouldSkipOptimizationStep;
use crate::src::compiler::turboshaft::variable_reducer::VariableReducer;
use crate::src::zone::zone_containers::ZoneSet_const_Block_ptr_BlockCmp;
use crate::test_::unittests::copies::src::compiler::turboshaft::assembler::Assembler_GraphVisitor_LoopPeelingReducer;

// LoopPeeling "peels" the first iteration of innermost loops (= it extracts the
// first iteration from the loop). The goal of this is mainly to hoist checks
// out of the loop (such as Smi-checks, type-checks, bound-checks, etc).

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoopPeelingReducer_ec23 {
    pub base: EmitProjectionReducer_4070,
    pub peeling_: LoopPeelingReducer_PeelingStatus,
    pub current_loop_header_: *const Block,
    pub loop_finder_: LoopFinder,
    pub broker_: *mut JSHeapBroker,
}

impl LoopPeelingReducer_ec23 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        EmitProjectionReducer_4070::turboshaft_ctor_0615c(this as *mut EmitProjectionReducer_4070);
        (*this).peeling_ = loop_peeling_reducer_peeling_status::kNotPeeling;
        (*this).current_loop_header_ = std::ptr::null::<Block>();
        LoopFinder::ctor(
            &raw mut (*this).loop_finder_,
            Assembler_GraphVisitor_LoopPeelingReducer::phase_zone(Self::Asm(this)),
            Assembler_GraphVisitor_LoopPeelingReducer::modifiable_input_graph(Self::Asm(this)),
            EnumSet::<u8, i8>::base_new_cc213(),
        );
        (*this).broker_ = PipelineData::broker(Assembler_GraphVisitor_LoopPeelingReducer::data(Self::Asm(this)));
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        LoopFinder::dtor(&raw mut (*this).loop_finder_);
        EmitProjectionReducer_4070::turboshaft_dtor_1f635(this as *mut EmitProjectionReducer_4070);
    }

    #[inline]
    pub unsafe fn Asm(this: *mut Self) -> *mut Assembler_GraphVisitor_LoopPeelingReducer {
        (this as *mut u8).sub(size_of::<AssemblerData>()) as *mut Assembler_GraphVisitor_LoopPeelingReducer
    }

    #[inline]
    pub unsafe fn ReduceInputGraphGoto(this: *mut Self, ig_idx: V<None_>, gto: *const GotoOp) -> V<None_> {
        let dst = (*gto).destination as *const Block;
        'no_change: {
            if Block::IsLoop(dst) && !(*gto).is_backedge && Self::CanPeelLoop(this, dst) {
                if ShouldSkipOptimizationStep() {
                    break 'no_change;
                }
                if Self::PeelFirstIteration(this, dst) {
                    return V::<None_>::new();
                }
            } else if Self::IsEmittingPeeledIteration(this) && dst == (*this).current_loop_header_ {
                // We skip the backedge of the loop: PeelFirstIeration will instead emit a
                // forward edge to the non-peeled header.
                return V::<None_>::new();
            }
        }
        V::<None_>::new_OpIndex(UniformReducerAdapter_1add::turboshaft_ReduceInputGraphGoto_OpIndex_GotoOp_ref_3766f(
            this as *mut UniformReducerAdapter_1add,
            ig_idx.base,
            gto,
        ))
    }

    #[inline]
    pub unsafe fn ReduceInputGraphJSStackCheck(
        this: *mut Self,
        ig_idx: V<None_>,
        stack_check: *const JSStackCheckOp,
    ) -> V<None_> {
        if ShouldSkipOptimizationStep() || !Self::IsEmittingPeeledIteration(this) {
            return V::<None_>::new_OpIndex(
                UniformReducerAdapter_1add::turboshaft_ReduceInputGraphJSStackCheck_OpIndex_JSStackCheckOp_ref_8eead(
                    this as *mut UniformReducerAdapter_1add,
                    ig_idx.base,
                    stack_check,
                ),
            );
        }
        // We remove the stack check of the peeled iteration.
        V::<None_>::Invalid()
    }

    #[inline]
    pub unsafe fn ReduceInputGraphWasmStackCheck(
        this: *mut Self,
        ig_idx: V<None_>,
        stack_check: *const WasmStackCheckOp,
    ) -> V<None_> {
        if ShouldSkipOptimizationStep() || !Self::IsEmittingPeeledIteration(this) {
            return V::<None_>::new_OpIndex(UniformReducerAdapter_1add::turboshaft_ReduceInputGraphWasmStackCheck_OpIndex_WasmStackCheckOp_ref_679bd(this as *mut UniformReducerAdapter_1add, ig_idx.base, stack_check));
        }
        // We remove the stack check of the peeled iteration.
        V::<None_>::Invalid()
    }

    #[inline]
    pub unsafe fn ReduceInputGraphPhi(this: *mut Self, ig_idx: OpIndex, phi: *const PhiOp) -> OpIndex {
        if !Self::IsEmittingUnpeeledBody(this)
            || GraphVisitor::<Self>::current_input_block(&raw mut (*Self::Asm(this)).base_GraphVisitor_d639)
                != (*this).current_loop_header_
        {
            return UniformReducerAdapter_1add::turboshaft_ReduceInputGraphPhi_OpIndex_PhiOp_ref_05869(
                this as *mut UniformReducerAdapter_1add,
                ig_idx,
                phi,
            );
        }
        // The 1st input of the loop phis of the unpeeled loop header should be the
        // 2nd input of the original loop phis, since with the peeling, they
        // actually come from the backedge of the peeled iteration.
        AssemblerOpInterface::<ReducerBase<GraphEmitter_9147>>::turboshaft_PendingLoopPhi_OpIndex_RegisterRepresentation_a2f97(&raw mut (*Self::Asm(this)).base_GraphVisitor_d639.base.base.base.base.base.base.base, GraphVisitor::<Self>::turboshaft_MapToNewGraph_T_i32_263_d1241::<Any>(&raw mut (*Self::Asm(this)).base_GraphVisitor_d639, PhiOp::back_edge(phi), -1).base, (*phi).rep)
    }

    #[inline]
    pub unsafe fn PeelFirstIteration(this: *mut Self, header: *const Block) -> bool {
        let _scope = rt::scoped(ScopedModification::<i32>::new(
            &raw mut (*this).peeling_,
            loop_peeling_reducer_peeling_status::kEmittingPeeledLoop,
        ));
        (*this).current_loop_header_ = header;
        let kNumberOfLoopCopies: i32 = 2; // peeled + unpeeled
        let op_count_upper_bound = LoopFinder::GetLoopInfo(&raw const (*this).loop_finder_, header)
            .op_count
            .wrapping_mul(kNumberOfLoopCopies as usize);
        if !VariableReducer::<Self>::turboshaft_CanCreateNVariables_usize_d94e5(
            &raw mut (*Self::Asm(this)).base_GraphVisitor_d639.base.base,
            op_count_upper_bound,
        ) {
            return false;
        }
        // Emitting the peeled iteration.
        rt::local!(loop_body, ZoneSet_const_Block_ptr_BlockCmp);
        LoopFinder::GetLoopBody(loop_body, &raw mut (*this).loop_finder_, header);
        let _loop_body = rt::guard(loop_body);
        {
            rt::temp!(t_1, ZoneSet_const_Block_ptr_BlockCmp);
            GraphVisitor::<Self>::turboshaft_CloneSubGraph_ZoneSet_const_Block_ptr_BlockCmp_ZoneSet_const_Block_ptr_BlockCmp_bool_bool_411_e393d(&raw mut (*Self::Asm(this)).base_GraphVisitor_d639, {
                ZoneSet_const_Block_ptr_BlockCmp::ctor_ZoneSet_const_Block_ptr_BlockCmp_ref(t_1.p(), loop_body);
                t_1.live()
            }, /* keep_loop_kinds */ false, false);
        }
        if Assembler_GraphVisitor_LoopPeelingReducer::generating_unreachable_operations(Self::Asm(this)) {
            return true;
        }
        // We now emit the regular unpeeled loop.
        (*this).peeling_ = loop_peeling_reducer_peeling_status::kEmittingUnpeeledBody;
        {
            rt::temp!(t_2, ZoneSet_const_Block_ptr_BlockCmp);
            GraphVisitor::<Self>::turboshaft_CloneSubGraph_ZoneSet_const_Block_ptr_BlockCmp_ZoneSet_const_Block_ptr_BlockCmp_bool_bool_411_e393d(&raw mut (*Self::Asm(this)).base_GraphVisitor_d639, {
                ZoneSet_const_Block_ptr_BlockCmp::ctor_ZoneSet_const_Block_ptr_BlockCmp_ref(t_2.p(), loop_body);
                t_2.live()
            }, /* keep_loop_kinds */ true, /* is_loop_after_peeling */ true);
        }
        true
    }

    #[inline]
    pub unsafe fn CanPeelLoop(this: *mut Self, header: *const Block) -> bool {
        if Self::IsPeeling(this) {
            return false;
        }
        let info = LoopFinder::GetLoopInfo(&raw const (*this).loop_finder_, header);
        if info.has_inner_loops {
            return false;
        }
        if info.op_count > kMaxSizeForPeeling as usize {
            return false;
        }
        true
    }

    #[inline]
    pub unsafe fn IsPeeling(this: *const Self) -> bool {
        Self::IsEmittingPeeledIteration(this) || Self::IsEmittingUnpeeledBody(this)
    }

    #[inline]
    pub unsafe fn IsEmittingPeeledIteration(this: *const Self) -> bool {
        (*this).peeling_ == loop_peeling_reducer_peeling_status::kEmittingPeeledLoop
    }

    #[inline]
    pub unsafe fn IsEmittingUnpeeledBody(this: *const Self) -> bool {
        (*this).peeling_ == loop_peeling_reducer_peeling_status::kEmittingUnpeeledBody
    }
}
