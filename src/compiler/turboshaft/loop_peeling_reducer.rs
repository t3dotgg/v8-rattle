// Copyright 2023 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/turboshaft/loop-peeling-reducer.h

use crate::src::base::enum_set::EnumSet_ConfigFlags_i8;
use crate::src::common::scoped_modification::ScopedModification_PeelingStatus;
use crate::src::compiler::js_heap_broker::JSHeapBroker;
use crate::src::compiler::turboshaft::assembler::{
    AssemblerOpInterface_f377, Assembler_GraphVisitor_9720, EmitProjectionReducer_7a7b,
};
use crate::src::compiler::turboshaft::copying_phase::GraphVisitor_20bd;
use crate::src::compiler::turboshaft::graph::Block;
use crate::src::compiler::turboshaft::index::{OpIndex, V_None_};
use crate::src::compiler::turboshaft::loop_finder::LoopFinder;
use crate::src::compiler::turboshaft::machine_optimization_reducer::MachineOptimizationReducer_421c;
use crate::src::compiler::turboshaft::operation_matcher::OperationMatcher;
use crate::src::compiler::turboshaft::operations::{GotoOp, JSStackCheckOp, PhiOp, WasmStackCheckOp};
use crate::src::compiler::turboshaft::phase::PipelineData;
use crate::src::compiler::turboshaft::uniform_reducer_adapter::UniformReducerAdapter_6738;
use crate::src::compiler::turboshaft::utils::ShouldSkipOptimizationStep;
use crate::src::compiler::turboshaft::variable_reducer::VariableReducer_7d8e;
use crate::src::zone::zone_containers::ZoneSet_const_Block_ptr_BlockCmp;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoopPeelingReducer_c5ed {
    pub base: EmitProjectionReducer_7a7b,
    pub broker: *mut JSHeapBroker,
    pub matcher_: *const OperationMatcher,
    // Only wasm needs NaNs to be deterministic.
    pub ensure_deterministic_nan: bool,
    pub peeling_: LoopPeelingReducer_c5ed_PeelingStatus,
    pub current_loop_header_: *const Block,
    pub loop_finder_: LoopFinder,
    pub broker_: *mut JSHeapBroker,
}

impl LoopPeelingReducer_c5ed {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        MachineOptimizationReducer_421c::ctor(this as *mut MachineOptimizationReducer_421c);
        (*this).peeling_ = loop_peeling_reducer_c5ed_peeling_status::kNotPeeling;
        (*this).current_loop_header_ = std::ptr::null::<Block>();
        LoopFinder::ctor(
            &raw mut (*this).loop_finder_,
            Assembler_GraphVisitor_9720::phase_zone(Self::Asm(this)),
            Assembler_GraphVisitor_9720::modifiable_input_graph(Self::Asm(this)),
            EnumSet_ConfigFlags_i8::new(),
        );
        (*this).broker_ = PipelineData::broker(Assembler_GraphVisitor_9720::data(Self::Asm(this)));
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        LoopFinder::dtor(&raw mut (*this).loop_finder_);
        MachineOptimizationReducer_421c::dtor(this as *mut MachineOptimizationReducer_421c);
    }

    #[inline]
    pub unsafe fn Asm(this: *mut Self) -> *mut Assembler_GraphVisitor_9720 {
        (this as *mut u8).sub(32) as *mut Assembler_GraphVisitor_9720
    }

    #[inline]
    pub unsafe fn ReduceInputGraphGoto(this: *mut Self, ig_idx: V_None_, gto: *const GotoOp) -> V_None_ {
        let dst = (*gto).destination as *const Block;
        'no_change: {
            if Block::IsLoop(dst) && !(*gto).is_backedge && Self::CanPeelLoop(this, dst) {
                if ShouldSkipOptimizationStep() {
                    break 'no_change;
                }
                if Self::PeelFirstIteration(this, dst) {
                    return V_None_::new();
                }
            } else if Self::IsEmittingPeeledIteration(this) && dst == (*this).current_loop_header_ {
                // We skip the backedge of the loop: PeelFirstIeration will instead emit a
                // forward edge to the non-peeled header.
                return V_None_::new();
            }
        }
        V_None_::new_OpIndex(UniformReducerAdapter_6738::ReduceInputGraphGoto(
            this as *mut UniformReducerAdapter_6738,
            ig_idx.base,
            gto,
        ))
    }

    #[inline]
    pub unsafe fn ReduceInputGraphJSStackCheck(
        this: *mut Self,
        ig_idx: V_None_,
        stack_check: *const JSStackCheckOp,
    ) -> V_None_ {
        if ShouldSkipOptimizationStep() || !Self::IsEmittingPeeledIteration(this) {
            return V_None_::new_OpIndex(UniformReducerAdapter_6738::ReduceInputGraphJSStackCheck(
                this as *mut UniformReducerAdapter_6738,
                ig_idx.base,
                stack_check,
            ));
        }
        // We remove the stack check of the peeled iteration.
        V_None_::Invalid()
    }

    #[inline]
    pub unsafe fn ReduceInputGraphWasmStackCheck(
        this: *mut Self,
        ig_idx: V_None_,
        stack_check: *const WasmStackCheckOp,
    ) -> V_None_ {
        if ShouldSkipOptimizationStep() || !Self::IsEmittingPeeledIteration(this) {
            return V_None_::new_OpIndex(UniformReducerAdapter_6738::ReduceInputGraphWasmStackCheck(
                this as *mut UniformReducerAdapter_6738,
                ig_idx.base,
                stack_check,
            ));
        }
        // We remove the stack check of the peeled iteration.
        V_None_::Invalid()
    }

    #[inline]
    pub unsafe fn ReduceInputGraphPhi(this: *mut Self, ig_idx: OpIndex, phi: *const PhiOp) -> OpIndex {
        if !Self::IsEmittingUnpeeledBody(this)
            || GraphVisitor_20bd::current_input_block(&raw mut (*Self::Asm(this)).base_GraphVisitor_20bd)
                != (*this).current_loop_header_
        {
            return UniformReducerAdapter_6738::ReduceInputGraphPhi(
                this as *mut UniformReducerAdapter_6738,
                ig_idx,
                phi,
            );
        }
        // The 1st input of the loop phis of the unpeeled loop header should be the
        // 2nd input of the original loop phis, since with the peeling, they
        // actually come from the backedge of the peeled iteration.
        AssemblerOpInterface_f377::PendingLoopPhi(
            &raw mut (*Self::Asm(this)).base_GraphVisitor_20bd.base.base.base.base.base.base.base.base,
            GraphVisitor_20bd::MapToNewGraph_0_Any(
                &raw mut (*Self::Asm(this)).base_GraphVisitor_20bd,
                PhiOp::back_edge(phi),
                -1,
            )
            .base,
            (*phi).rep,
        )
    }

    pub const kMaxSizeForPeeling: i32 = 1000;
}

pub type LoopPeelingReducer_c5ed_PeelingStatus = i32;
pub mod loop_peeling_reducer_c5ed_peeling_status {
    pub const kNotPeeling: i32 = 0;
    pub const kEmittingPeeledLoop: i32 = 1;
    pub const kEmittingUnpeeledBody: i32 = 2;
}

impl LoopPeelingReducer_c5ed {
    #[inline]
    pub unsafe fn PeelFirstIteration(this: *mut Self, header: *const Block) -> bool {
        let _scope = rt::scoped(ScopedModification_PeelingStatus::new(
            &raw mut (*this).peeling_,
            loop_peeling_reducer_c5ed_peeling_status::kEmittingPeeledLoop,
        ));
        (*this).current_loop_header_ = header;
        let kNumberOfLoopCopies: i32 = 2;
        let op_count_upper_bound: usize = LoopFinder::GetLoopInfo(&raw const (*this).loop_finder_, header)
            .op_count
            .wrapping_mul(kNumberOfLoopCopies as usize);
        if !VariableReducer_7d8e::CanCreateNVariables(
            &raw mut (*Self::Asm(this)).base_GraphVisitor_20bd.base.base,
            op_count_upper_bound,
        ) {
            return false;
        }
        // Emitting the peeled iteration.
        let mut loop_body = rt::room!(ZoneSet_const_Block_ptr_BlockCmp);
        LoopFinder::GetLoopBody(&raw mut loop_body, &raw mut (*this).loop_finder_, header);
        let _loop_body = rt::guard(&raw mut loop_body);
        {
            rt::temp!(t_1, ZoneSet_const_Block_ptr_BlockCmp);
            GraphVisitor_20bd::CloneSubGraph_ZoneSet_const_Block_ptr_BlockCmp(
                &raw mut (*Self::Asm(this)).base_GraphVisitor_20bd,
                {
                    ZoneSet_const_Block_ptr_BlockCmp::ctor_ZoneSet_const_Block_ptr_BlockCmp_ref(
                        t_1.p(),
                        &raw const loop_body,
                    );
                    t_1.live()
                },
                false,
                false,
            )
        };
        if Assembler_GraphVisitor_9720::generating_unreachable_operations(Self::Asm(this)) {
            return true;
        }
        // We now emit the regular unpeeled loop.
        (*this).peeling_ = loop_peeling_reducer_c5ed_peeling_status::kEmittingUnpeeledBody;
        {
            rt::temp!(t_2, ZoneSet_const_Block_ptr_BlockCmp);
            GraphVisitor_20bd::CloneSubGraph_ZoneSet_const_Block_ptr_BlockCmp(
                &raw mut (*Self::Asm(this)).base_GraphVisitor_20bd,
                {
                    ZoneSet_const_Block_ptr_BlockCmp::ctor_ZoneSet_const_Block_ptr_BlockCmp_ref(
                        t_2.p(),
                        &raw const loop_body,
                    );
                    t_2.live()
                },
                true,
                true,
            )
        };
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
        if info.op_count > Self::kMaxSizeForPeeling as usize {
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
        (*this).peeling_ == loop_peeling_reducer_c5ed_peeling_status::kEmittingPeeledLoop
    }

    #[inline]
    pub unsafe fn IsEmittingUnpeeledBody(this: *const Self) -> bool {
        (*this).peeling_ == loop_peeling_reducer_c5ed_peeling_status::kEmittingUnpeeledBody
    }
}
