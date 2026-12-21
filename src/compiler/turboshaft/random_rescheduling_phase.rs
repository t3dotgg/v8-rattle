// Copyright 2026 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/turboshaft/random-rescheduling-phase.cc, src/compiler/turboshaft/random-rescheduling-phase.h

use crate::imports::cout;
use crate::lib::iomanip::{print___iom_t6, setw};
use crate::lib::optional::{OptionalMoveBaseAssemblerGraphVisitor, optional};
use crate::lib::ostream::print_str;
use crate::lib::string_view::string_view;
use crate::src::base::logging::{check, check_not_null, v8_fatal};
use crate::src::base::small_vector::SmallVector;
use crate::src::base::utils::random_number_generator::RandomNumberGenerator;
use crate::src::compiler::turboshaft::assembler::{
    AssemblerData, AssemblerGraphVisitor_2, AssemblerOpInterfaceGraphVisitorReschedulingReducer, CatchScopeImpl,
    EmitProjectionReducer,
};
use crate::src::compiler::turboshaft::copying_phase::GraphVisitor;
use crate::src::compiler::turboshaft::graph::{Block, BlockKind, Graph, OpIndexIterator};
use crate::src::compiler::turboshaft::index::{None_, OpIndex, V};
use crate::src::compiler::turboshaft::operations::{
    CatchBlockBeginOp, CheckExceptionOp, DidntThrowOp, EffectHandler, Operation, OperationT, ParameterOp, PhiOp,
    is_block_terminator, print_block_index, print_operation,
};
use crate::src::compiler::turboshaft::phase::PipelineData;
use crate::src::compiler::turboshaft::sidetable::FixedOpIndexSidetable;
use crate::src::flags::flags::V8_FLAGS;
use crate::src::zone::zone::Zone;
use crate::src::zone::zone_containers::ZoneVector;
use rt::{Place as _, Ptr, Text as _};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RandomReschedulingPhase {
    pub _empty: u8,
}

impl RandomReschedulingPhase {
    #[inline]
    pub unsafe fn phase_name() -> Ptr<i8> { c"V8.TFTurboshaftRandomRescheduling".p() }

    #[inline]
    pub unsafe fn synchronization_point_name() -> string_view { string_view::of(c"TurboshaftRandomRescheduling") }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ReschedulingReducer {
    pub base: GraphVisitor<EmitProjectionReducer<AssemblerOpInterfaceGraphVisitorReschedulingReducer>>,
    pub graph: Ptr<Graph>,
    pub trace_scheduling: bool,
    pub op_states: FixedOpIndexSidetable<OpState>,
}

rt::derives!(ReschedulingReducer, base: GraphVisitor<EmitProjectionReducer<AssemblerOpInterfaceGraphVisitorReschedulingReducer>>);

impl ReschedulingReducer {
    #[inline]
    pub unsafe fn destroy(&self) {
        GraphVisitor::<EmitProjectionReducer<AssemblerOpInterfaceGraphVisitorReschedulingReducer>>::destroy(self);
    }

    #[inline]
    pub unsafe fn asm(&self) -> Ptr<AssemblerGraphVisitor_2> {
        self.p().cast::<u8>().sub(size_of::<AssemblerData>()).cast()
    }

    #[inline]
    pub unsafe fn construct(&self) {
        GraphVisitor::<EmitProjectionReducer<AssemblerOpInterfaceGraphVisitorReschedulingReducer>>::construct(self);
        self.m().graph = self.asm().input_graph();
        self.m().trace_scheduling = false;
        self.m().op_states = FixedOpIndexSidetable::with_default_value(
            self.asm().input_graph().op_id_count() as usize,
            OpState::Pending,
            self.asm().phase_zone(),
            self.asm().input_graph(),
        );
    }

    #[inline]
    pub unsafe fn assemble_output_graph_check_exception(&self, op: Ptr<CheckExceptionOp>) -> V<None_> {
        rt::scoped!(
            optional<CatchScopeImpl<AssemblerGraphVisitor_2>, OptionalMoveBaseAssemblerGraphVisitor>,
            catch_scope =
                optional::<CatchScopeImpl<AssemblerGraphVisitor_2>, OptionalMoveBaseAssemblerGraphVisitor>::new()
        );
        if !op.catch_block.is_null() {
            catch_scope.emplace(self.asm(), Ptr::to(&mut self.map_to_new_graph(op.catch_block)));
        }
        if !op.effect_handlers.empty() {
            let output_handlers = self.asm().graph_zone().allocate_vector::<EffectHandler>(op.effect_handlers.size());
            let mut i: i32 = 0;
            while i < op.effect_handlers.length() {
                output_handlers.index(i as usize).m().tag_and_kind = op.effect_handlers.index(i as usize).tag_and_kind;
                output_handlers.index(i as usize).m().sig = op.effect_handlers.index(i as usize).sig;
                if !op.effect_handlers.index(i as usize).is_switch() {
                    output_handlers.index(i as usize).m().block =
                        self.map_to_new_graph(op.effect_handlers.index(i as usize).block);
                } else {
                    output_handlers.index(i as usize).m().block = Ptr::null();
                }
                i += 1;
            }
            self.asm().set_effect_handlers_for_next_call(output_handlers);
        }
        // We only inline the DidntThrowOp (which triggers the actual
        // reduction/emission of the throwing operation), but we do not inline the
        // rest of the success block here. Inlining the rest of the success block
        // inline would cause its operations to evade rescheduling. Instead, we emit
        // a Goto to the mapped success block, allowing its operations to be
        // properly scheduled when the rescheduler visits that block later. Note
        // that this will result in the DidntThrowOp being visited twice (once here,
        // and once when the success block is processed normally). This is safe
        // because the rescheduler's `VisitOpAndUpdateMapping` will see that it has
        // already been mapped and return early without emitting it again.
        let it = OpIndexIterator::new(op.didnt_throw_block.begin(), self.graph);
        check!(
            self.graph.get(it.deref()).is::<{ OperationT::<DidntThrowOp>::OPCODE as u8 }>(),
            c"graph_.Get(*it).template Is<DidntThrowOp>()"
        );
        if !rt::base_after!(
            self.asm(),
            AssemblerData,
            GraphVisitor<EmitProjectionReducer<AssemblerOpInterfaceGraphVisitorReschedulingReducer>>
        )
        .inline_op(it.deref(), op.didnt_throw_block)
        {
            self.asm().clear_effect_handlers();
            return V::invalid();
        }
        *self.op_states.index_mut(it.deref()).m() = OpState::Scheduled;
        self.asm().clear_effect_handlers();
        let successor_block = self.map_to_new_graph(op.didnt_throw_block);
        if self.trace_scheduling {
            print_str(
                print_str(
                    print_block_index(
                        print_str(cout.p(), c"CheckException: successor_block=".p()),
                        successor_block.index(),
                    ),
                    c" predecessor_count=".p(),
                )
                .shl_i32(successor_block.predecessor_count()),
                c"\n".p(),
            );
        }
        rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceGraphVisitorReschedulingReducer)
            .goto(successor_block);
        if self.trace_scheduling {
            print_str(
                print_str(cout.p(), c"CheckException: after Goto, predecessor_count=".p())
                    .shl_i32(successor_block.predecessor_count()),
                c"\n".p(),
            );
        }
        V::invalid()
    }

    /// We want to prevent automatically inlining blocks, because those blocks
    /// would evade the rescheduling.
    #[inline]
    pub unsafe fn can_auto_inline_blocks_with_single_predecessor(&self) -> bool { false }
}

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum OpState {
    /// This operation is not yet emitted and not yet ready to do so.
    Pending,
    /// This operation is not yet emitted but is ready to be emitted.
    Ready,
    /// This operation has a fixed location and will be handled
    /// specially (e.g. block terminators and Phis).
    Fixed,
    /// This operation has been emitted.
    Scheduled,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RandomRescheduler {
    pub base: AssemblerGraphVisitor_2,
    pub ready_ops: ZoneVector<OpIndex>,
    pub rng: RandomNumberGenerator,
}

rt::derives!(RandomRescheduler, base: AssemblerGraphVisitor_2);

impl RandomRescheduler {
    #[inline]
    pub unsafe fn destroy(&self) { AssemblerGraphVisitor_2::destroy(self); }

    #[inline]
    pub unsafe fn construct(
        &self,
        data: Ptr<PipelineData>,
        input_graph: Ptr<Graph>,
        output_graph: Ptr<Graph>,
        phase_zone: Ptr<Zone>,
    ) {
        AssemblerGraphVisitor_2::construct(self, data, input_graph, output_graph, phase_zone);
        self.m().ready_ops = ZoneVector::<OpIndex>::new(phase_zone);
        self.rng.construct_with_seed((V8_FLAGS.random_seed.to_value() as u32 ^ input_graph.op_id_count()) as isize);
    }

    #[inline]
    pub unsafe fn run(&self) {
        // Creating initial old-to-new Block mapping.
        let range = self.base_reducer_stack.graph.blocks();
        let begin = range.begin_2();
        let end = range.end_2();
        while !begin.eq(end) {
            let input_block = begin.deref();
            *self.base_reducer_stack.block_mapping.index_mut(input_block.index()).m() =
                self.base_reducer_stack.asm().output_graph().new_block_block_kind(
                    if input_block.is_loop() { BlockKind::LoopHeader } else { BlockKind::Merge },
                    input_block,
                );
            // Set Parameters, Phis and catch_block_begin to fixed.
            let range_2 = self.base_reducer_stack.graph.operation_indices(input_block);
            let begin_2 = range_2.begin();
            let end_2 = range_2.end();
            while begin_2.ne(end_2) {
                let index = begin_2.deref();
                let op = self.base_reducer_stack.graph.get(index);
                if op.is::<{ OperationT::<ParameterOp>::OPCODE as u8 }>()
                    || op.is::<{ OperationT::<PhiOp>::OPCODE as u8 }>()
                    || op.is::<{ OperationT::<CatchBlockBeginOp>::OPCODE as u8 }>()
                {
                    *self.base_reducer_stack.op_states.index_mut(index).m() = OpState::Fixed;
                }
                begin_2.inc();
            }
            // Set block terminators to fixed.
            let last_op = input_block.last_operation(self.base_reducer_stack.graph);
            check!(is_block_terminator(last_op.opcode), c"IsBlockTerminator(last_op.opcode)");
            *self.base_reducer_stack.op_states.index_mut(self.base_reducer_stack.graph.index(last_op)).m() =
                OpState::Fixed;
            begin.inc();
        }
        // Visiting the graph.
        self.visit_all_blocks();
        self.base_reducer_stack.finalize();
    }

    #[inline]
    pub unsafe fn visit_all_blocks(&self) {
        rt::object!(SmallVector<Ptr<Block>, 128>, visit_stack = <SmallVector<Ptr<Block>, 128>>::construct());
        visit_stack.push_back(self.base_reducer_stack.graph.start_block());
        while !visit_stack.empty() {
            let block = *visit_stack.back_mut();
            visit_stack.pop_back(1);
            self.visit_block(block);
            let mut child = block.last_child();
            while !child.is_null() {
                visit_stack.push_back(child);
                child = child.neighboring_child();
            }
        }
    }

    #[inline]
    pub unsafe fn visit_block(&self, input_block: Ptr<Block>) {
        if !self.base_reducer_stack.tick_counter.is_null() {
            self.base_reducer_stack.tick_counter.tick_and_maybe_enter_safepoint();
        }
        self.base_reducer_stack.asm().set_current_origin(OpIndex::invalid());
        let new_block = self.base_reducer_stack.map_to_new_graph(input_block);
        self.base_reducer_stack.asm().bind_reachable(new_block);
        if self.base_reducer_stack.trace_scheduling {
            print_str(
                print_block_index(print_str(cout.p(), c"VisitBlock: input ".p()), input_block.index()),
                c"\n".p(),
            );
        }
        self.visit_block_body(input_block);
    }

    #[inline]
    pub unsafe fn visit_block_body(&self, input_block: Ptr<Block>) {
        check_not_null!(self.base_reducer_stack.asm().current_block(), c"(Asm(). current_block()) != nullptr");
        self.m().base_reducer_stack.current_input_block = input_block;
        if self.base_reducer_stack.trace_scheduling {
            print_str(
                print_block_index(print_str(cout.p(), c"=== Processing block ".p()), input_block.index()),
                c"===\n".p(),
            );
        }
        // Entry block contains parameters and they need to stay in place.
        if input_block.index().eq(self.base_reducer_stack.graph.start_block().index()) {
            // Nothing to do for the entry block. The parameters are already in place.
            let range = self.base_reducer_stack.graph.operation_indices(input_block);
            let begin = range.begin();
            let end = range.end();
            while begin.ne(end) {
                let index = begin.deref();
                if self.base_reducer_stack.graph.get(index).is::<{ OperationT::<ParameterOp>::OPCODE as u8 }>() {
                    let _cmp = matches!(*self.base_reducer_stack.op_states.index_mut(index), OpState::Fixed);
                    rt::check!(_cmp, v8_fatal, c"op_states_[index] == OpState::kFixed");
                    self.visit_op_and_update_mapping(index, input_block);
                    *self.base_reducer_stack.op_states.index_mut(index).m() = OpState::Scheduled;
                    if self.base_reducer_stack.trace_scheduling {
                        print_str(
                            print_operation(
                                print_str(print___iom_t6(cout.p(), setw(4)).shl_u32(index.id()), c":".p()),
                                self.base_reducer_stack.graph.get(index),
                            ),
                            c" (because Parameter)\n".p(),
                        );
                    }
                }
                begin.inc();
            }
        }
        // Visit CatchBlockBeginOp if present.
        let it = OpIndexIterator::new(input_block.begin(), self.base_reducer_stack.graph);
        if self.base_reducer_stack.graph.get(it.deref()).is::<{ OperationT::<CatchBlockBeginOp>::OPCODE as u8 }>() {
            let _cmp = matches!(*self.base_reducer_stack.op_states.index_mut(it.deref()), OpState::Fixed);
            rt::check!(_cmp, v8_fatal, c"op_states_[*it] == OpState::kFixed");
            self.visit_op_and_update_mapping(it.deref(), input_block);
            *self.base_reducer_stack.op_states.index_mut(it.deref()).m() = OpState::Scheduled;
            if self.base_reducer_stack.trace_scheduling {
                print_str(
                    print_operation(
                        print_str(print___iom_t6(cout.p(), setw(4)).shl_u32(it.deref().id()), c":".p()),
                        self.base_reducer_stack.graph.get(it.deref()),
                    ),
                    c" (because CatchBlockBegin)\n".p(),
                );
            }
        }
        // Visiting Phis.
        let range = self.base_reducer_stack.graph.operation_indices(input_block);
        let begin = range.begin();
        let end = range.end();
        while begin.ne(end) {
            let index = begin.deref();
            check_not_null!(self.base_reducer_stack.asm().current_block(), c"(Asm(). current_block()) != nullptr");
            if self.base_reducer_stack.graph.get(index).is::<{ OperationT::<PhiOp>::OPCODE as u8 }>() {
                let _cmp = matches!(*self.base_reducer_stack.op_states.index_mut(index), OpState::Fixed);
                rt::check!(_cmp, v8_fatal, c"op_states_[index] == OpState::kFixed");
                self.visit_op_and_update_mapping(index, input_block);
                *self.base_reducer_stack.op_states.index_mut(index).m() = OpState::Scheduled;
                if self.base_reducer_stack.trace_scheduling {
                    print_str(
                        print_operation(
                            print_str(print___iom_t6(cout.p(), setw(4)).shl_u32(index.id()), c":".p()),
                            self.base_reducer_stack.graph.get(index),
                        ),
                        c" (because Phi)\n".p(),
                    );
                }
            }
            begin.inc();
        }
        // Now visit and schedule everything else.
        let mut first_unscheduled_iter = self.base_reducer_stack.graph.operation_indices(input_block).begin();
        loop {
            self.compute_ready_operations(input_block, first_unscheduled_iter.p());
            let next_op = self.pick_next_operation();
            if !next_op.valid() {
                break;
            }
            let _cmp = matches!(*self.base_reducer_stack.op_states.index_mut(next_op), OpState::Ready);
            rt::check!(_cmp, v8_fatal, c"op_states_[next_op] == OpState::kReady");
            self.visit_op_and_update_mapping(next_op, input_block);
            *self.base_reducer_stack.op_states.index_mut(next_op).m() = OpState::Scheduled;
            if self.base_reducer_stack.trace_scheduling {
                print_str(
                    print_operation(
                        print_str(print___iom_t6(cout.p(), setw(4)).shl_u32(next_op.id()), c":".p()),
                        self.base_reducer_stack.graph.get(next_op),
                    ),
                    c" out of {".p(),
                );
                for ready_op in rt::values(self.ready_ops.begin_mut(), self.ready_ops.end_mut()) {
                    print_str(cout.p().shl_u32(ready_op.id()), c", ".p());
                }
                print_str(cout.p(), c"}\n".p());
            }
        }
        // The final operation (which should be a block terminator) of the block
        // is processed separately, because it is generally fixed.
        let terminator = input_block.last_operation(self.base_reducer_stack.graph);
        check!(terminator.is_block_terminator(), c"terminator.IsBlockTerminator()");
        let terminator_index = self.base_reducer_stack.graph.index(terminator);
        let _cmp = matches!(*self.base_reducer_stack.op_states.index_mut(terminator_index), OpState::Fixed);
        rt::check!(_cmp, v8_fatal, c"op_states_[terminator_index] == OpState::kFixed");
        self.base_reducer_stack.visit_block_terminator(terminator, input_block);
        *self.base_reducer_stack.op_states.index_mut(terminator_index).m() = OpState::Scheduled;
        if self.base_reducer_stack.trace_scheduling {
            print_str(
                print_operation(
                    print_str(print___iom_t6(cout.p(), setw(4)).shl_u32(terminator_index.id()), c":".p()),
                    terminator,
                ),
                c" (because block terminator)\n".p(),
            );
        }
    }

    #[inline]
    pub unsafe fn visit_op_and_update_mapping(&self, index: OpIndex, input_block: Ptr<Block>) -> bool {
        if self.base_reducer_stack.asm().current_block().is_null() {
            return false;
        }
        // DidntThrowOp is emitted already during processing of CheckException, so
        // we need to prevent it being processed again here.
        if self.base_reducer_stack.op_mapping.index_mut(index).valid() {
            check!(
                self.base_reducer_stack.graph.get(index).is::<{ OperationT::<DidntThrowOp>::OPCODE as u8 }>(),
                c"graph_.Get(index).Is<DidntThrowOp>()"
            );
            return true;
        }
        rt::base_after!(
            self.p(),
            AssemblerData,
            GraphVisitor<EmitProjectionReducer<AssemblerOpInterfaceGraphVisitorReschedulingReducer>>
        )
        .visit_op_and_update_mapping(index, input_block)
    }

    #[inline]
    pub unsafe fn pick_next_operation(&self) -> OpIndex {
        let ready_op_count = self.ready_ops.size();
        if ready_op_count == 0 {
            return OpIndex::invalid();
        }
        let pick = self.rng.next_int64() as usize % ready_op_count;
        *self.ready_ops.index_mut(pick)
    }

    #[inline]
    pub unsafe fn all_inputs_scheduled(&self, index: OpIndex) -> bool {
        let range = self.base_reducer_stack.graph.get(index).inputs();
        for input in rt::values(range.begin(), range.end()) {
            if !matches!(*self.base_reducer_stack.op_states.index_mut(input), OpState::Scheduled) {
                return false;
            }
        }
        true
    }

    #[inline]
    pub unsafe fn is_ready(&self, index: OpIndex, op: Ptr<Operation>, produced_effects: u8) -> bool {
        // To be ready for scheduling, the operation has to satisfy two
        // requirements: 1.) None of the effects currently walked over during block
        // iteration does prevent this operation to flow up (because none of the
        // produced effects is consumed by this operation). 2.) All its inputs must
        // have been scheduled.
        let consumed_effects = op.effects().consumes.bits();
        if (consumed_effects & produced_effects) != 0 {
            return false;
        }
        self.all_inputs_scheduled(index)
    }

    #[inline]
    pub unsafe fn compute_ready_operations(
        &self,
        input_block: Ptr<Block>,
        first_unscheduled_iter: Ptr<OpIndexIterator>,
    ) {
        self.ready_ops.clear();
        let block_end = self.base_reducer_stack.graph.operation_indices(input_block).end();
        // When considering the next operation to schedule, this is the sum of all
        // effects that we have seen from the current position up to that operation,
        // so this is the effects that the operation would observe in the input
        // schedule.
        let mut produced_effects: u8 = 0;
        // Whether we found at least one new unscheduled operation.
        let mut has_advanced = false;
        let iter = *first_unscheduled_iter;
        while iter.ne(block_end) {
            'next: {
                let index = iter.deref();
                let op = self.base_reducer_stack.graph.get(index);
                let on = *self.base_reducer_stack.op_states.index_mut(index);
                match on {
                    OpState::Pending | OpState::Ready => 'switch: {
                        if on == OpState::Pending {
                            if !self.is_ready(index, op, produced_effects) {
                                break 'switch;
                            }
                            *self.base_reducer_stack.op_states.index_mut(index).m() = OpState::Ready;
                        }
                        // If this was ready before, it should still be.
                        check!(self.is_ready(index, op, produced_effects), c"IsReady(index, op, produced_effects)");
                        self.ready_ops.push_back_copy(index.p());
                        if !has_advanced {
                            has_advanced = true;
                            *first_unscheduled_iter.m() = iter;
                        }
                        if self.ready_ops.size() == 30 {
                            return;
                        }
                    }
                    OpState::Fixed => {
                        // This operation has a fixed position and cannot be rescheduled, but
                        // we need to record its effect.
                    }
                    OpState::Scheduled => {
                        // This operation is already scheduled and we can ignore it.
                        break 'next;
                    }
                }
                // Record this operation's produced effects, so that following
                // operations will prevented from flowing up if they consume any of
                // them.
                produced_effects |= op.effects().produces.bits();
            }
            iter.inc();
        }
    }
}

impl rt::Destroy for RandomRescheduler {
    #[inline(always)]
    unsafe fn destroy(this: *mut RandomRescheduler) { RandomRescheduler::destroy(&*this) }
}

impl RandomReschedulingPhase {
    pub unsafe fn run(&self, data: Ptr<PipelineData>, temp_zone: Ptr<Zone>) {
        let input_graph = data.graph();
        rt::object!(
            rescheduler =
                RandomRescheduler::construct(data, input_graph, input_graph.get_or_create_companion(), temp_zone)
        );
        rescheduler.run();
    }
}
