// Copyright 2023 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/turboshaft/loop-peeling-reducer.h

use crate::src::base::enum_set::EnumSet;
use crate::src::common::scoped_modification::ScopedModification;
use crate::src::compiler::js_heap_broker::JSHeapBroker;
use crate::src::compiler::turboshaft::assembler::{
    AssemblerData, AssemblerLoopPeelingReducerMachineOptimizationReducer, AssemblerOpInterface, Construct, Destroy,
    EmitProjectionReducer, GraphEmitterLoopPeelingReducerMachineOptimizationReducer, ReducerBase,
};
use crate::src::compiler::turboshaft::copying_phase::GraphVisitor;
use crate::src::compiler::turboshaft::graph::Block;
use crate::src::compiler::turboshaft::index::{None_, OpIndex, V};
use crate::src::compiler::turboshaft::loop_finder::{ConfigFlags, LoopFinder};
use crate::src::compiler::turboshaft::machine_optimization_reducer::MachineOptimizationReducer;
use crate::src::compiler::turboshaft::operation_matcher::OperationMatcher;
use crate::src::compiler::turboshaft::operations::{GotoOp, JSStackCheckOp, PhiOp, WasmStackCheckOp};
use crate::src::compiler::turboshaft::phase::PipelineData;
use crate::src::compiler::turboshaft::uniform_reducer_adapter::UniformReducerAdapter;
use crate::src::compiler::turboshaft::utils::should_skip_optimization_step;
use crate::src::compiler::turboshaft::value_numbering_reducer::ValueNumberingReducerLoopPeelingReducer;
use crate::src::compiler::turboshaft::variable_reducer::VariableReducer;
use crate::src::zone::zone_containers::ZoneSetBlock;
#[cfg(feature = "unittests")]
use crate::test_::unittests::copies::src::compiler::turboshaft::loop_peeling_reducer::LoopPeelingReducerAssembler;

// LoopPeeling "peels" the first iteration of innermost loops (= it extracts the
// first iteration from the loop). The goal of this is mainly to hoist checks
// out of the loop (such as Smi-checks, type-checks, bound-checks, etc).

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoopPeelingReducerStackBottom {
    pub base: EmitProjectionReducer<ValueNumberingReducerLoopPeelingReducer>,
    pub broker_: *mut JSHeapBroker,
    pub matcher: *const OperationMatcher,
    /// Only wasm needs NaNs to be deterministic.
    pub ensure_deterministic_nan: bool,
    pub peeling: PeelingStatus,
    pub current_loop_header: *const Block,
    pub loop_finder: LoopFinder,
    pub broker: *mut JSHeapBroker,
}

impl LoopPeelingReducerStackBottom {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        MachineOptimizationReducer::<EmitProjectionReducer<ValueNumberingReducerLoopPeelingReducer>>::construct(
            this as *mut MachineOptimizationReducer<EmitProjectionReducer<ValueNumberingReducerLoopPeelingReducer>>,
        );
        (*this).peeling = PeelingStatus::NotPeeling;
        (*this).current_loop_header = std::ptr::null::<Block>();
        LoopFinder::construct(
            &raw mut (*this).loop_finder,
            AssemblerLoopPeelingReducerMachineOptimizationReducer::phase_zone(Self::asm(this)),
            AssemblerLoopPeelingReducerMachineOptimizationReducer::modifiable_input_graph(Self::asm(this)),
            EnumSet::<ConfigFlags, i8>::new_2(),
        );
        (*this).broker =
            PipelineData::broker(AssemblerLoopPeelingReducerMachineOptimizationReducer::data(Self::asm(this)));
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        LoopFinder::destroy(&raw mut (*this).loop_finder);
        MachineOptimizationReducer::<EmitProjectionReducer<ValueNumberingReducerLoopPeelingReducer>>::destroy(
            this as *mut MachineOptimizationReducer<EmitProjectionReducer<ValueNumberingReducerLoopPeelingReducer>>,
        );
    }

    #[inline]
    pub unsafe fn asm(this: *mut Self) -> *mut AssemblerLoopPeelingReducerMachineOptimizationReducer {
        (this as *mut u8).sub(size_of::<AssemblerData>()) as *mut AssemblerLoopPeelingReducerMachineOptimizationReducer
    }

    #[inline]
    pub unsafe fn reduce_input_graph_goto(this: *mut Self, ig_idx: V<None_>, gto: *const GotoOp) -> V<None_> {
        let dst = (*gto).destination as *const Block;
        'no_change: {
            if Block::is_loop(dst) && !(*gto).is_backedge && Self::can_peel_loop(this, dst) {
                if should_skip_optimization_step() {
                    break 'no_change;
                }
                if Self::peel_first_iteration(this, dst) {
                    return V::new();
                }
            } else if Self::is_emitting_peeled_iteration(this) && dst == (*this).current_loop_header {
                // We skip the backedge of the loop: PeelFirstIeration will instead emit a
                // forward edge to the non-peeled header.
                return V::new();
            }
        }
        V::from_op_index(UniformReducerAdapter::<ValueNumberingReducerLoopPeelingReducer>::reduce_input_graph_goto(
            this as *mut UniformReducerAdapter<ValueNumberingReducerLoopPeelingReducer>,
            ig_idx.base,
            gto,
        ))
    }

    #[inline]
    pub unsafe fn reduce_input_graph_js_stack_check(
        this: *mut Self,
        ig_idx: V<None_>,
        stack_check: *const JSStackCheckOp,
    ) -> V<None_> {
        if should_skip_optimization_step() || !Self::is_emitting_peeled_iteration(this) {
            return V::from_op_index(
                UniformReducerAdapter::<ValueNumberingReducerLoopPeelingReducer>::reduce_input_graph_js_stack_check(
                    this as *mut UniformReducerAdapter<ValueNumberingReducerLoopPeelingReducer>,
                    ig_idx.base,
                    stack_check,
                ),
            );
        }
        // We remove the stack check of the peeled iteration.
        V::invalid()
    }

    #[inline]
    pub unsafe fn reduce_input_graph_wasm_stack_check(
        this: *mut Self,
        ig_idx: V<None_>,
        stack_check: *const WasmStackCheckOp,
    ) -> V<None_> {
        if should_skip_optimization_step() || !Self::is_emitting_peeled_iteration(this) {
            return V::from_op_index(
                UniformReducerAdapter::<ValueNumberingReducerLoopPeelingReducer>::reduce_input_graph_wasm_stack_check(
                    this as *mut UniformReducerAdapter<ValueNumberingReducerLoopPeelingReducer>,
                    ig_idx.base,
                    stack_check,
                ),
            );
        }
        // We remove the stack check of the peeled iteration.
        V::invalid()
    }

    #[inline]
    pub unsafe fn reduce_input_graph_phi(this: *mut Self, ig_idx: OpIndex, phi: *const PhiOp) -> OpIndex {
        if !Self::is_emitting_unpeeled_body(this)
            || GraphVisitor::<Self>::current_input_block(&raw mut (*Self::asm(this)).base_reducer_stack)
                != (*this).current_loop_header
        {
            return UniformReducerAdapter::<ValueNumberingReducerLoopPeelingReducer>::reduce_input_graph_phi::<
                (),
                (),
                (),
                (),
                (),
                (),
            >(
                this as *mut UniformReducerAdapter<ValueNumberingReducerLoopPeelingReducer>, ig_idx, phi
            );
        }
        // The 1st input of the loop phis of the unpeeled loop header should be the
        // 2nd input of the original loop phis, since with the peeling, they
        // actually come from the backedge of the peeled iteration.
        AssemblerOpInterface::<ReducerBase<GraphEmitterLoopPeelingReducerMachineOptimizationReducer>>::pending_loop_phi_op_index(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterLoopPeelingReducerMachineOptimizationReducer>>, GraphVisitor::<Self>::map_to_new_graph_v_any(&raw mut (*Self::asm(this)).base_reducer_stack, PhiOp::back_edge(phi), -1).base, (*phi).rep)
    }

    #[inline]
    pub unsafe fn peel_first_iteration(this: *mut Self, header: *const Block) -> bool {
        let _scope = rt::scoped(ScopedModification::<PeelingStatus>::new(
            &raw mut (*this).peeling,
            PeelingStatus::EmittingPeeledLoop,
        ));
        (*this).current_loop_header = header;
        let number_of_loop_copies: i32 = 2; // peeled + unpeeled
        let op_count_upper_bound = LoopFinder::get_loop_info(&raw const (*this).loop_finder, header)
            .op_count
            .wrapping_mul(number_of_loop_copies as usize);
        if !VariableReducer::<Self>::can_create_n_variables::<AssemblerLoopPeelingReducerMachineOptimizationReducer>(
            &raw mut (*Self::asm(this)).base_reducer_stack as *mut VariableReducer<Self>,
            op_count_upper_bound,
        ) {
            return false;
        }
        // Emitting the peeled iteration.
        rt::object!(ZoneSetBlock, loop_body = LoopFinder::get_loop_body(&raw mut (*this).loop_finder, header));
        {
            rt::temp!(t, ZoneSetBlock);
            GraphVisitor::<Self>::clone_sub_graph(
                &raw mut (*Self::asm(this)).base_reducer_stack,
                {
                    ZoneSetBlock::construct_copy(t.p(), loop_body);
                    t.live()
                },
                /* keep_loop_kinds */ false,
            );
        }
        if AssemblerLoopPeelingReducerMachineOptimizationReducer::generating_unreachable_operations(Self::asm(this)) {
            return true;
        }
        // We now emit the regular unpeeled loop.
        (*this).peeling = PeelingStatus::EmittingUnpeeledBody;
        // is_loop_after_peeling
        {
            rt::temp!(t, ZoneSetBlock);
            GraphVisitor::<Self>::clone_sub_graph(
                &raw mut (*Self::asm(this)).base_reducer_stack,
                {
                    ZoneSetBlock::construct_copy(t.p(), loop_body);
                    t.live()
                },
                /* keep_loop_kinds */ true,
            );
        }
        true
    }

    #[inline]
    pub unsafe fn can_peel_loop(this: *mut Self, header: *const Block) -> bool {
        if Self::is_peeling(this) {
            return false;
        }
        let info = LoopFinder::get_loop_info(&raw const (*this).loop_finder, header);
        if info.has_inner_loops {
            return false;
        }
        if info.op_count > MAX_SIZE_FOR_PEELING as usize {
            return false;
        }
        true
    }

    #[inline]
    pub unsafe fn is_peeling(this: *const Self) -> bool {
        Self::is_emitting_peeled_iteration(this) || Self::is_emitting_unpeeled_body(this)
    }

    #[inline]
    pub unsafe fn is_emitting_peeled_iteration(this: *const Self) -> bool {
        matches!((*this).peeling, PeelingStatus::EmittingPeeledLoop)
    }

    #[inline]
    pub unsafe fn is_emitting_unpeeled_body(this: *const Self) -> bool {
        matches!((*this).peeling, PeelingStatus::EmittingUnpeeledBody)
    }
}

#[cfg(feature = "unittests")]
impl Construct<(), (), (), (), (), ()> for LoopPeelingReducerAssembler {
    #[inline(always)]
    unsafe fn construct(this: *mut Self) { LoopPeelingReducerAssembler::construct(this) }
}

#[cfg(feature = "unittests")]
impl Destroy for LoopPeelingReducerAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut Self) { LoopPeelingReducerAssembler::destroy(this) }
}

impl Construct<(), (), (), (), (), ()> for LoopPeelingReducerStackBottom {
    #[inline(always)]
    unsafe fn construct(this: *mut Self) { LoopPeelingReducerStackBottom::construct(this) }
}

impl Destroy for LoopPeelingReducerStackBottom {
    #[inline(always)]
    unsafe fn destroy(this: *mut Self) { LoopPeelingReducerStackBottom::destroy(this) }
}

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum PeelingStatus {
    NotPeeling,
    EmittingPeeledLoop,
    EmittingUnpeeledBody,
}

pub const MAX_SIZE_FOR_PEELING: i32 = 1000;
