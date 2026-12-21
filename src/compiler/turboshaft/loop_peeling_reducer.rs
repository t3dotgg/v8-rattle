// Copyright 2023 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/turboshaft/loop-peeling-reducer.h

use crate::src::base::enum_set::EnumSet;
use crate::src::common::scoped_modification::ScopedModification;
use crate::src::compiler::js_heap_broker::JSHeapBroker;
use crate::src::compiler::turboshaft::assembler::{
    AssemblerData, AssemblerLoopPeelingReducerMachineOptimizationReducer,
    AssemblerOpInterfaceLoopPeelingReducerMachineOptimizationReducer, EmitProjectionReducer,
};
use crate::src::compiler::turboshaft::copying_phase::GraphVisitor;
use crate::src::compiler::turboshaft::graph::Block;
use crate::src::compiler::turboshaft::index::{None_, OpIndex, V};
use crate::src::compiler::turboshaft::loop_finder::{ConfigFlags, LoopFinder};
use crate::src::compiler::turboshaft::machine_optimization_reducer::MachineOptimizationReducer;
use crate::src::compiler::turboshaft::operation_matcher::OperationMatcher;
use crate::src::compiler::turboshaft::operations::{GotoOp, JSStackCheckOp, PhiOp, WasmStackCheckOp};
use crate::src::compiler::turboshaft::uniform_reducer_adapter::UniformReducerAdapter;
use crate::src::compiler::turboshaft::utils::should_skip_optimization_step;
use crate::src::compiler::turboshaft::value_numbering_reducer::ValueNumberingReducer;
use crate::src::compiler::turboshaft::variable_reducer::VariableReducer;
use crate::src::zone::zone_containers::ZoneSetBlock;
use rt::{Place as _, Ptr, Text as _};

// LoopPeeling "peels" the first iteration of innermost loops (= it extracts the
// first iteration from the loop). The goal of this is mainly to hoist checks
// out of the loop (such as Smi-checks, type-checks, bound-checks, etc).

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoopPeelingReducerStackBottom {
    pub base:
        EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceLoopPeelingReducerMachineOptimizationReducer>>,
    pub broker_: Ptr<JSHeapBroker>,
    pub matcher: Ptr<OperationMatcher>,
    /// Only wasm needs NaNs to be deterministic.
    pub ensure_deterministic_nan: bool,
    pub peeling: PeelingStatus,
    pub current_loop_header: Ptr<Block>,
    pub loop_finder: LoopFinder,
    pub broker: Ptr<JSHeapBroker>,
}

rt::derives!(LoopPeelingReducerStackBottom, base: EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceLoopPeelingReducerMachineOptimizationReducer>>);

impl LoopPeelingReducerStackBottom {
    #[inline]
    pub unsafe fn construct(&self) {
        self.p()
            .cast::<MachineOptimizationReducer<
                EmitProjectionReducer<
                    ValueNumberingReducer<AssemblerOpInterfaceLoopPeelingReducerMachineOptimizationReducer>,
                >,
            >>()
            .construct();
        self.m().peeling = PeelingStatus::NotPeeling;
        self.m().current_loop_header = Ptr::null();
        self.loop_finder.construct(
            self.asm().phase_zone(),
            self.asm().modifiable_input_graph(),
            EnumSet::<ConfigFlags, i8>::new(),
        );
        self.m().broker = self.asm().data().broker();
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.loop_finder.destroy();
        self.p()
            .cast::<MachineOptimizationReducer<
                EmitProjectionReducer<
                    ValueNumberingReducer<AssemblerOpInterfaceLoopPeelingReducerMachineOptimizationReducer>,
                >,
            >>()
            .destroy();
    }

    #[inline]
    pub unsafe fn asm(&self) -> Ptr<AssemblerLoopPeelingReducerMachineOptimizationReducer> {
        self.p().cast::<u8>().sub(size_of::<AssemblerData>()).cast()
    }

    #[inline]
    pub unsafe fn reduce_input_graph_goto(&self, ig_idx: V<None_>, gto: Ptr<GotoOp>) -> V<None_> {
        let dst = gto.destination;
        'no_change: {
            if dst.is_loop() && !gto.is_backedge && self.can_peel_loop(dst) {
                if should_skip_optimization_step() {
                    break 'no_change;
                }
                if self.peel_first_iteration(dst) {
                    return V::new();
                }
            } else if self.is_emitting_peeled_iteration() && dst == self.current_loop_header {
                // We skip the backedge of the loop: PeelFirstIeration will instead emit a
                // forward edge to the non-peeled header.
                return V::new();
            }
        }
        V::from_op_index(UniformReducerAdapter::<
            ValueNumberingReducer<AssemblerOpInterfaceLoopPeelingReducerMachineOptimizationReducer>,
        >::reduce_input_graph_goto::<Self>(self, ig_idx.base, gto))
    }

    #[inline]
    pub unsafe fn reduce_input_graph_js_stack_check(
        &self,
        ig_idx: V<None_>,
        stack_check: Ptr<JSStackCheckOp>,
    ) -> V<None_> {
        if should_skip_optimization_step() || !self.is_emitting_peeled_iteration() {
            return V::from_op_index(UniformReducerAdapter::<
                ValueNumberingReducer<AssemblerOpInterfaceLoopPeelingReducerMachineOptimizationReducer>,
            >::reduce_input_graph_js_stack_check::<()>(
                self, ig_idx.base, stack_check
            ));
        }
        // We remove the stack check of the peeled iteration.
        V::invalid()
    }

    #[inline]
    pub unsafe fn reduce_input_graph_wasm_stack_check(
        &self,
        ig_idx: V<None_>,
        stack_check: Ptr<WasmStackCheckOp>,
    ) -> V<None_> {
        if should_skip_optimization_step() || !self.is_emitting_peeled_iteration() {
            return V::from_op_index(UniformReducerAdapter::<
                ValueNumberingReducer<AssemblerOpInterfaceLoopPeelingReducerMachineOptimizationReducer>,
            >::reduce_input_graph_wasm_stack_check::<()>(
                self, ig_idx.base, stack_check
            ));
        }
        // We remove the stack check of the peeled iteration.
        V::invalid()
    }

    #[inline]
    pub unsafe fn reduce_input_graph_phi(&self, ig_idx: OpIndex, phi: Ptr<PhiOp>) -> OpIndex {
        if !self.is_emitting_unpeeled_body()
            || rt::base_after!(self.asm(), AssemblerData, GraphVisitor<Self>).current_input_block()
                != self.current_loop_header
        {
            return UniformReducerAdapter::<
                ValueNumberingReducer<AssemblerOpInterfaceLoopPeelingReducerMachineOptimizationReducer>,
            >::reduce_input_graph_phi::<Self>(self, ig_idx, phi);
        }
        // The 1st input of the loop phis of the unpeeled loop header should be the
        // 2nd input of the original loop phis, since with the peeling, they
        // actually come from the backedge of the peeled iteration.
        rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceLoopPeelingReducerMachineOptimizationReducer)
            .pending_loop_phi_op_index(
                rt::base_after!(self.asm(), AssemblerData, GraphVisitor<Self>)
                    .map_to_new_graph_v::<false, _, AssemblerLoopPeelingReducerMachineOptimizationReducer>(
                        phi.back_edge(),
                        -1,
                    )
                    .base,
                phi.rep,
            )
    }

    #[inline]
    pub unsafe fn peel_first_iteration(&self, header: Ptr<Block>) -> bool {
        // DCHECK_EQ(peeling, PeelingStatus::NotPeeling);
        let _scope = rt::scoped(ScopedModification::new(self.peeling.p(), PeelingStatus::EmittingPeeledLoop));
        self.m().current_loop_header = header;
        let number_of_loop_copies: i32 = 2; // peeled + unpeeled
        let op_count_upper_bound =
            self.loop_finder.get_loop_info(header).op_count.wrapping_mul(number_of_loop_copies as usize);
        if !rt::base_after!(self.asm(), AssemblerData, VariableReducer<Self>)
            .can_create_n_variables(op_count_upper_bound)
        {
            return false;
        }
        // Emitting the peeled iteration.
        rt::object!(ZoneSetBlock, loop_body = self.loop_finder.get_loop_body(header));
        {
            rt::temp!(t, ZoneSetBlock);
            rt::base_after!(self.asm(), AssemblerData, GraphVisitor<Self>).clone_sub_graph(
                {
                    t.p().construct_copy(loop_body);
                    t.live()
                },
                /* keep_loop_kinds */ false,
            );
        }
        if self.asm().generating_unreachable_operations() {
            return true;
        }
        // We now emit the regular unpeeled loop.
        self.m().peeling = PeelingStatus::EmittingUnpeeledBody;
        // is_loop_after_peeling
        {
            rt::temp!(t, ZoneSetBlock);
            rt::base_after!(self.asm(), AssemblerData, GraphVisitor<Self>).clone_sub_graph(
                {
                    t.p().construct_copy(loop_body);
                    t.live()
                },
                /* keep_loop_kinds */ true,
            );
        }
        true
    }

    #[inline]
    pub unsafe fn can_peel_loop(&self, header: Ptr<Block>) -> bool {
        if self.is_peeling() {
            return false;
        }
        let info = self.loop_finder.get_loop_info(header);
        if info.has_inner_loops {
            return false;
        }
        if info.op_count > MAX_SIZE_FOR_PEELING as usize {
            return false;
        }
        true
    }

    #[inline]
    pub unsafe fn is_peeling(&self) -> bool { self.is_emitting_peeled_iteration() || self.is_emitting_unpeeled_body() }

    #[inline]
    pub unsafe fn is_emitting_peeled_iteration(&self) -> bool {
        matches!(self.peeling, PeelingStatus::EmittingPeeledLoop)
    }

    #[inline]
    pub unsafe fn is_emitting_unpeeled_body(&self) -> bool {
        matches!(self.peeling, PeelingStatus::EmittingUnpeeledBody)
    }
}

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum PeelingStatus {
    NotPeeling,
    EmittingPeeledLoop,
    EmittingUnpeeledBody,
}

pub const MAX_SIZE_FOR_PEELING: i32 = 1000;
