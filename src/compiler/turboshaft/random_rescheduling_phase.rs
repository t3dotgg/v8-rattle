// Copyright 2026 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/turboshaft/random-rescheduling-phase.cc, src/compiler/turboshaft/random-rescheduling-phase.h

use crate::imports::cout;
use crate::lib::iomanip::{print___iom_t6, setw};
use crate::lib::optional::{OptionalMoveBaseAssemblerGraphVisitor, optional_2};
use crate::lib::ostream::{ostream, print_str};
use crate::lib::string_view::string_view;
use crate::src::base::iterator::{DerefPtrIterator, iterator_range};
use crate::src::base::logging::{check, check_not_null, v8_fatal};
use crate::src::base::small_vector::SmallVector;
use crate::src::base::utils::random_number_generator::RandomNumberGenerator;
use crate::src::codegen::tick_counter::TickCounter;
use crate::src::compiler::turboshaft::assembler::{
    AssembleOutputGraphCheckException, AssemblerData, AssemblerGraphVisitor_2,
    AssemblerOpInterfaceGraphVisitorReschedulingReducer, CatchScopeImpl, EmitProjectionReducer,
};
use crate::src::compiler::turboshaft::copying_phase::{CanAutoInlineBlocksWithSinglePredecessor, GraphVisitor};
use crate::src::compiler::turboshaft::graph::{Block, BlockKind, Graph, OpIndexIterator};
use crate::src::compiler::turboshaft::index::{BlockIndex, None_, OpIndex, V};
use crate::src::compiler::turboshaft::operations::{
    CatchBlockBeginOp, CheckExceptionOp, DidntThrowOp, EffectDimensions, EffectHandler, Operation, OperationT,
    ParameterOp, PhiOp, is_block_terminator, print_block_index, print_operation,
};
use crate::src::compiler::turboshaft::phase::PipelineData;
use crate::src::compiler::turboshaft::pipelines::{PhaseName, Run, SynchronizationPointName};
use crate::src::compiler::turboshaft::sidetable::{FixedOpIndexSidetable, FixedSidetable};
use crate::src::copies::base::logging::cmp_eq_impl_op_state;
use crate::src::copies::base::small_vector::INLINE_SIZE_128;
use crate::src::flags::flags::V8_FLAGS;
use crate::src::zone::zone::Zone;
use crate::src::zone::zone_containers::ZoneVector;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RandomReschedulingPhase {
    pub _empty: u8,
}

impl RandomReschedulingPhase {
    #[inline]
    pub unsafe fn phase_name() -> *const i8 { c"V8.TFTurboshaftRandomRescheduling".as_ptr() }

    #[inline]
    pub unsafe fn synchronization_point_name() -> string_view { string_view::of(c"TurboshaftRandomRescheduling") }
}

rt::forward!(RandomReschedulingPhase as PhaseName: phase_name() -> *const i8 = Self::phase_name);
rt::forward!(RandomReschedulingPhase as SynchronizationPointName: synchronization_point_name() -> string_view = Self::synchronization_point_name);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ReschedulingReducer {
    pub base: GraphVisitor<EmitProjectionReducer<AssemblerOpInterfaceGraphVisitorReschedulingReducer>>,
    pub graph: *const Graph,
    pub trace_scheduling: bool,
    pub op_states: FixedOpIndexSidetable<OpState>,
}

impl ReschedulingReducer {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        GraphVisitor::<EmitProjectionReducer<AssemblerOpInterfaceGraphVisitorReschedulingReducer>>::destroy(
            this as *mut GraphVisitor<EmitProjectionReducer<AssemblerOpInterfaceGraphVisitorReschedulingReducer>>,
        );
    }

    #[inline]
    pub unsafe fn asm(this: *mut Self) -> *mut AssemblerGraphVisitor_2 {
        (this as *mut u8).sub(size_of::<AssemblerData>()) as *mut AssemblerGraphVisitor_2
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        GraphVisitor::<EmitProjectionReducer<AssemblerOpInterfaceGraphVisitorReschedulingReducer>>::construct::<
            AssemblerGraphVisitor_2,
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
        >(this as *mut GraphVisitor<EmitProjectionReducer<AssemblerOpInterfaceGraphVisitorReschedulingReducer>>);
        (*this).graph = AssemblerGraphVisitor_2::input_graph(Self::asm(this));
        (*this).trace_scheduling = false;
        (*this).op_states = FixedOpIndexSidetable::<OpState>::with_default_value_2(
            Graph::op_id_count(AssemblerGraphVisitor_2::input_graph(Self::asm(this))) as usize,
            OpState::Pending,
            AssemblerGraphVisitor_2::phase_zone(Self::asm(this)),
            AssemblerGraphVisitor_2::input_graph(Self::asm(this)),
        );
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn assemble_output_graph_check_exception(this: *mut Self, op: *const CheckExceptionOp) -> V<None_> {
        rt::scoped!(
            optional_2<CatchScopeImpl<AssemblerGraphVisitor_2>, OptionalMoveBaseAssemblerGraphVisitor>,
            catch_scope =
                optional_2::<CatchScopeImpl<AssemblerGraphVisitor_2>, OptionalMoveBaseAssemblerGraphVisitor>::new()
        );
        if !(*op).catch_block.is_null() {
            optional_2::<CatchScopeImpl<AssemblerGraphVisitor_2>, OptionalMoveBaseAssemblerGraphVisitor>::emplace_assembler::<Block>(&raw mut catch_scope, Self::asm(this), &mut GraphVisitor::<EmitProjectionReducer<AssemblerOpInterfaceGraphVisitorReschedulingReducer>>::map_to_new_graph(this as *const GraphVisitor<EmitProjectionReducer<AssemblerOpInterfaceGraphVisitorReschedulingReducer>>, (*op).catch_block));
        }
        if !(*op).effect_handlers.empty() {
            let output_handlers = Zone::allocate_vector::<EffectHandler>(
                AssemblerGraphVisitor_2::graph_zone(Self::asm(this)),
                (*op).effect_handlers.size(),
            );
            let mut i: i32 = 0;
            while i < (*op).effect_handlers.length() {
                (*output_handlers.index(i as usize)).tag_and_kind =
                    (*(*op).effect_handlers.index(i as usize)).tag_and_kind;
                (*output_handlers.index(i as usize)).sig = (*(*op).effect_handlers.index(i as usize)).sig;
                if !EffectHandler::is_switch((*op).effect_handlers.index(i as usize)) {
                    (*output_handlers.index(i as usize)).block = GraphVisitor::<
                        EmitProjectionReducer<AssemblerOpInterfaceGraphVisitorReschedulingReducer>,
                    >::map_to_new_graph(
                        this as *const GraphVisitor<
                            EmitProjectionReducer<AssemblerOpInterfaceGraphVisitorReschedulingReducer>,
                        >,
                        (*(*op).effect_handlers.index(i as usize)).block,
                    );
                } else {
                    (*output_handlers.index(i as usize)).block = std::ptr::null_mut::<Block>();
                }
                i += 1;
            }
            AssemblerGraphVisitor_2::set_effect_handlers_for_next_call(Self::asm(this), output_handlers);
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
        let it = OpIndexIterator::new(Block::begin((*op).didnt_throw_block), (*this).graph);
        check!(
            Operation::is::<{ OperationT::<DidntThrowOp>::OPCODE as u8 }>(Graph::get((*this).graph, it.deref())),
            c"graph_.Get(*it).template Is<DidntThrowOp>()"
        );
        if !GraphVisitor::<EmitProjectionReducer<AssemblerOpInterfaceGraphVisitorReschedulingReducer>>::inline_op::<()>(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            it.deref(),
            (*op).didnt_throw_block,
        ) {
            AssemblerGraphVisitor_2::clear_effect_handlers(Self::asm(this));
            return V::invalid();
        }
        *FixedOpIndexSidetable::<OpState>::index_mut(&raw mut (*this).op_states, it.deref()) = OpState::Scheduled;
        AssemblerGraphVisitor_2::clear_effect_handlers(Self::asm(this));
        let successor_block = GraphVisitor::<EmitProjectionReducer<AssemblerOpInterfaceGraphVisitorReschedulingReducer>>::map_to_new_graph(this as *const GraphVisitor<EmitProjectionReducer<AssemblerOpInterfaceGraphVisitorReschedulingReducer>>, (*op).didnt_throw_block);
        if (*this).trace_scheduling {
            print_str(
                ostream::shl_i32(
                    print_str(
                        print_block_index(
                            print_str(cout.p(), c"CheckException: successor_block=".as_ptr()),
                            Block::index(successor_block),
                        ),
                        c" predecessor_count=".as_ptr(),
                    ),
                    Block::predecessor_count(successor_block),
                ),
                c"\n".as_ptr(),
            );
        }
        AssemblerOpInterfaceGraphVisitorReschedulingReducer::goto::<
            EmitProjectionReducer<AssemblerOpInterfaceGraphVisitorReschedulingReducer>,
            AssemblerOpInterfaceGraphVisitorReschedulingReducer,
            EmitProjectionReducer<AssemblerOpInterfaceGraphVisitorReschedulingReducer>,
            (),
            (),
        >(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), successor_block);
        if (*this).trace_scheduling {
            print_str(
                ostream::shl_i32(
                    print_str(cout.p(), c"CheckException: after Goto, predecessor_count=".as_ptr()),
                    Block::predecessor_count(successor_block),
                ),
                c"\n".as_ptr(),
            );
        }
        V::invalid()
    }

    /// We want to prevent automatically inlining blocks, because those blocks
    /// would evade the rescheduling.
    #[inline]
    pub unsafe fn can_auto_inline_blocks_with_single_predecessor(this: *const Self) -> bool { false }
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

rt::forward!(ReschedulingReducer as AssembleOutputGraphCheckException<(), ()>: assemble_output_graph_check_exception(this: *mut Self, op: *const CheckExceptionOp) -> V<None_> = Self::assemble_output_graph_check_exception);
rt::forward!(ReschedulingReducer as CanAutoInlineBlocksWithSinglePredecessor: can_auto_inline_blocks_with_single_predecessor(this: *const Self) -> bool = Self::can_auto_inline_blocks_with_single_predecessor);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RandomRescheduler {
    pub base: AssemblerGraphVisitor_2,
    pub ready_ops: ZoneVector<OpIndex>,
    pub rng: RandomNumberGenerator,
}

impl RandomRescheduler {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { AssemblerGraphVisitor_2::destroy(this as *mut AssemblerGraphVisitor_2); }

    #[inline]
    pub unsafe fn construct(
        this: *mut Self,
        data: *mut PipelineData,
        input_graph: *mut Graph,
        output_graph: *mut Graph,
        phase_zone: *mut Zone,
    ) {
        AssemblerGraphVisitor_2::construct(
            this as *mut AssemblerGraphVisitor_2,
            data,
            input_graph,
            output_graph,
            phase_zone,
        );
        (*this).ready_ops = ZoneVector::<OpIndex>::new(phase_zone);
        RandomNumberGenerator::construct_with_seed(
            &raw mut (*this).rng,
            (V8_FLAGS.random_seed.to_i32() as u32 ^ Graph::op_id_count(input_graph)) as isize,
        );
    }

    #[inline]
    pub unsafe fn run(this: *mut Self) {
        // Creating initial old-to-new Block mapping.
        let range = Graph::blocks((*this).base.base_reducer_stack.graph);
        let mut begin = range.begin();
        let end = range.end();
        while !begin.eq(end) {
            let input_block = begin.deref();
            *FixedSidetable::<*mut Block, BlockIndex>::index_mut(
                &raw mut (*this).base.base_reducer_stack.base.block_mapping.base,
                Block::index(input_block),
            ) = Graph::new_block_block_kind(
                AssemblerGraphVisitor_2::output_graph(ReschedulingReducer::asm(
                    &raw mut (*this).base.base_reducer_stack,
                )),
                if Block::is_loop(input_block) { BlockKind::LoopHeader } else { BlockKind::Merge },
                input_block,
            );
            // Set Parameters, Phis and catch_block_begin to fixed.
            let range_2 = Graph::operation_indices((*this).base.base_reducer_stack.graph, input_block);
            let mut begin_2 = iterator_range::<OpIndexIterator>::begin_2(&raw const range_2);
            let end_2 = iterator_range::<OpIndexIterator>::end_2(&raw const range_2);
            while begin_2.ne(end_2) {
                let index = begin_2.deref();
                let op = Graph::get((*this).base.base_reducer_stack.graph, index);
                if Operation::is::<{ OperationT::<ParameterOp>::OPCODE as u8 }>(op)
                    || Operation::is::<{ OperationT::<PhiOp>::OPCODE as u8 }>(op)
                    || Operation::is::<{ OperationT::<CatchBlockBeginOp>::OPCODE as u8 }>(op)
                {
                    *FixedOpIndexSidetable::<OpState>::index_mut(
                        &raw mut (*this).base.base_reducer_stack.op_states,
                        index,
                    ) = OpState::Fixed;
                }
                OpIndexIterator::inc(&raw mut begin_2);
            }
            // Set block terminators to fixed.
            let last_op = Block::last_operation(input_block, (*this).base.base_reducer_stack.graph);
            check!(is_block_terminator((*last_op).opcode), c"IsBlockTerminator(last_op.opcode)");
            *FixedOpIndexSidetable::<OpState>::index_mut(
                &raw mut (*this).base.base_reducer_stack.op_states,
                Graph::index((*this).base.base_reducer_stack.graph, last_op),
            ) = OpState::Fixed;
            DerefPtrIterator::<*const Block>::inc(&raw mut begin);
        }
        // Visiting the graph.
        Self::visit_all_blocks(this);
        GraphVisitor::<EmitProjectionReducer<AssemblerOpInterfaceGraphVisitorReschedulingReducer>>::finalize::<
            AssemblerGraphVisitor_2,
        >(
            &raw mut (*this).base.base_reducer_stack
                as *mut GraphVisitor<EmitProjectionReducer<AssemblerOpInterfaceGraphVisitorReschedulingReducer>>,
        );
    }

    #[inline]
    pub unsafe fn visit_all_blocks(this: *mut Self) {
        rt::object!(
            SmallVector<*const Block, 128>,
            visit_stack = <SmallVector<*const Block, 128>>::construct::<{ INLINE_SIZE_128 }>()
        );
        <SmallVector<*const Block, 128>>::push_back(
            visit_stack,
            Graph::start_block((*this).base.base_reducer_stack.graph),
        );
        while !<SmallVector<*const Block, 128>>::empty(visit_stack) {
            let block = *<SmallVector<*const Block, 128>>::back_mut(visit_stack);
            <SmallVector<*const Block, 128>>::pop_back(visit_stack, 1);
            Self::visit_block(this, block);
            let mut child = (*block).base.base.last_child();
            while !child.is_null() {
                <SmallVector<*const Block, 128>>::push_back(visit_stack, child);
                child = (*child).base.base.neighboring_child();
            }
        }
    }

    #[inline]
    pub unsafe fn visit_block(this: *mut Self, input_block: *const Block) {
        if !(*this).base.base_reducer_stack.base.tick_counter.is_null() {
            TickCounter::tick_and_maybe_enter_safepoint((*this).base.base_reducer_stack.base.tick_counter);
        }
        AssemblerGraphVisitor_2::set_current_origin(
            ReschedulingReducer::asm(&raw mut (*this).base.base_reducer_stack),
            OpIndex::invalid(),
        );
        let new_block = GraphVisitor::<EmitProjectionReducer<AssemblerOpInterfaceGraphVisitorReschedulingReducer>>::map_to_new_graph(&raw mut (*this).base.base_reducer_stack as *const GraphVisitor<EmitProjectionReducer<AssemblerOpInterfaceGraphVisitorReschedulingReducer>>, input_block);
        AssemblerGraphVisitor_2::bind_reachable(
            ReschedulingReducer::asm(&raw mut (*this).base.base_reducer_stack),
            new_block,
        );
        if (*this).base.base_reducer_stack.trace_scheduling {
            print_str(
                print_block_index(print_str(cout.p(), c"VisitBlock: input ".as_ptr()), Block::index(input_block)),
                c"\n".as_ptr(),
            );
        }
        Self::visit_block_body(this, input_block);
    }

    #[inline]
    pub unsafe fn visit_block_body(this: *mut Self, input_block: *const Block) {
        check_not_null!(
            AssemblerGraphVisitor_2::current_block(ReschedulingReducer::asm(&raw mut (*this).base.base_reducer_stack)),
            c"(Asm(). current_block()) != nullptr"
        );
        (*this).base.base_reducer_stack.base.current_input_block = input_block;
        if (*this).base.base_reducer_stack.trace_scheduling {
            print_str(
                print_block_index(print_str(cout.p(), c"=== Processing block ".as_ptr()), Block::index(input_block)),
                c"===\n".as_ptr(),
            );
        }
        // Entry block contains parameters and they need to stay in place.
        if Block::index(input_block).eq(Block::index(Graph::start_block((*this).base.base_reducer_stack.graph))) {
            // Nothing to do for the entry block. The parameters are already in place.
            let range = Graph::operation_indices((*this).base.base_reducer_stack.graph, input_block);
            let mut begin = iterator_range::<OpIndexIterator>::begin_2(&raw const range);
            let end = iterator_range::<OpIndexIterator>::end_2(&raw const range);
            while begin.ne(end) {
                let index = begin.deref();
                if Operation::is::<{ OperationT::<ParameterOp>::OPCODE as u8 }>(Graph::get(
                    (*this).base.base_reducer_stack.graph,
                    index,
                )) {
                    let _cmp = cmp_eq_impl_op_state(
                        *FixedOpIndexSidetable::<OpState>::index_mut(
                            &raw mut (*this).base.base_reducer_stack.op_states,
                            index,
                        ),
                        OpState::Fixed,
                    );
                    rt::check!(_cmp, v8_fatal, c"op_states_[index] == OpState::kFixed");
                    Self::visit_op_and_update_mapping(this, index, input_block);
                    *FixedOpIndexSidetable::<OpState>::index_mut(
                        &raw mut (*this).base.base_reducer_stack.op_states,
                        index,
                    ) = OpState::Scheduled;
                    if (*this).base.base_reducer_stack.trace_scheduling {
                        print_str(
                            print_operation(
                                print_str(
                                    ostream::shl_u32(print___iom_t6(cout.p(), setw(4)), index.id()),
                                    c":".as_ptr(),
                                ),
                                Graph::get((*this).base.base_reducer_stack.graph, index),
                            ),
                            c" (because Parameter)\n".as_ptr(),
                        );
                    }
                }
                OpIndexIterator::inc(&raw mut begin);
            }
        }
        // Visit CatchBlockBeginOp if present.
        let it = OpIndexIterator::new(Block::begin(input_block), (*this).base.base_reducer_stack.graph);
        if Operation::is::<{ OperationT::<CatchBlockBeginOp>::OPCODE as u8 }>(Graph::get(
            (*this).base.base_reducer_stack.graph,
            it.deref(),
        )) {
            let _cmp = cmp_eq_impl_op_state(
                *FixedOpIndexSidetable::<OpState>::index_mut(
                    &raw mut (*this).base.base_reducer_stack.op_states,
                    it.deref(),
                ),
                OpState::Fixed,
            );
            rt::check!(_cmp, v8_fatal, c"op_states_[*it] == OpState::kFixed");
            Self::visit_op_and_update_mapping(this, it.deref(), input_block);
            *FixedOpIndexSidetable::<OpState>::index_mut(
                &raw mut (*this).base.base_reducer_stack.op_states,
                it.deref(),
            ) = OpState::Scheduled;
            if (*this).base.base_reducer_stack.trace_scheduling {
                print_str(
                    print_operation(
                        print_str(ostream::shl_u32(print___iom_t6(cout.p(), setw(4)), it.deref().id()), c":".as_ptr()),
                        Graph::get((*this).base.base_reducer_stack.graph, it.deref()),
                    ),
                    c" (because CatchBlockBegin)\n".as_ptr(),
                );
            }
        }
        // Visiting Phis.
        let range = Graph::operation_indices((*this).base.base_reducer_stack.graph, input_block);
        let mut begin = iterator_range::<OpIndexIterator>::begin_2(&raw const range);
        let end = iterator_range::<OpIndexIterator>::end_2(&raw const range);
        while begin.ne(end) {
            let index = begin.deref();
            check_not_null!(
                AssemblerGraphVisitor_2::current_block(ReschedulingReducer::asm(
                    &raw mut (*this).base.base_reducer_stack
                )),
                c"(Asm(). current_block()) != nullptr"
            );
            if Operation::is::<{ OperationT::<PhiOp>::OPCODE as u8 }>(Graph::get(
                (*this).base.base_reducer_stack.graph,
                index,
            )) {
                let _cmp = cmp_eq_impl_op_state(
                    *FixedOpIndexSidetable::<OpState>::index_mut(
                        &raw mut (*this).base.base_reducer_stack.op_states,
                        index,
                    ),
                    OpState::Fixed,
                );
                rt::check!(_cmp, v8_fatal, c"op_states_[index] == OpState::kFixed");
                Self::visit_op_and_update_mapping(this, index, input_block);
                *FixedOpIndexSidetable::<OpState>::index_mut(
                    &raw mut (*this).base.base_reducer_stack.op_states,
                    index,
                ) = OpState::Scheduled;
                if (*this).base.base_reducer_stack.trace_scheduling {
                    print_str(
                        print_operation(
                            print_str(ostream::shl_u32(print___iom_t6(cout.p(), setw(4)), index.id()), c":".as_ptr()),
                            Graph::get((*this).base.base_reducer_stack.graph, index),
                        ),
                        c" (because Phi)\n".as_ptr(),
                    );
                }
            }
            OpIndexIterator::inc(&raw mut begin);
        }
        // Now visit and schedule everything else.
        let mut first_unscheduled_iter = iterator_range::<OpIndexIterator>::begin_2(&Graph::operation_indices(
            (*this).base.base_reducer_stack.graph,
            input_block,
        ));
        loop {
            Self::compute_ready_operations(this, input_block, &raw mut first_unscheduled_iter);
            let next_op = Self::pick_next_operation(this);
            if !next_op.valid() {
                break;
            }
            let _cmp = cmp_eq_impl_op_state(
                *FixedOpIndexSidetable::<OpState>::index_mut(
                    &raw mut (*this).base.base_reducer_stack.op_states,
                    next_op,
                ),
                OpState::Ready,
            );
            rt::check!(_cmp, v8_fatal, c"op_states_[next_op] == OpState::kReady");
            Self::visit_op_and_update_mapping(this, next_op, input_block);
            *FixedOpIndexSidetable::<OpState>::index_mut(&raw mut (*this).base.base_reducer_stack.op_states, next_op) =
                OpState::Scheduled;
            if (*this).base.base_reducer_stack.trace_scheduling {
                print_str(
                    print_operation(
                        print_str(ostream::shl_u32(print___iom_t6(cout.p(), setw(4)), next_op.id()), c":".as_ptr()),
                        Graph::get((*this).base.base_reducer_stack.graph, next_op),
                    ),
                    c" out of {".as_ptr(),
                );
                for ready_op in rt::values(
                    ZoneVector::<OpIndex>::begin_mut(&raw mut (*this).ready_ops),
                    ZoneVector::<OpIndex>::end_mut(&raw mut (*this).ready_ops),
                ) {
                    print_str(ostream::shl_u32(cout.p(), ready_op.id()), c", ".as_ptr());
                }
                print_str(cout.p(), c"}\n".as_ptr());
            }
        }
        // The final operation (which should be a block terminator) of the block
        // is processed separately, because it is generally fixed.
        let terminator = Block::last_operation(input_block, (*this).base.base_reducer_stack.graph);
        check!(Operation::is_block_terminator(terminator), c"terminator.IsBlockTerminator()");
        let terminator_index = Graph::index((*this).base.base_reducer_stack.graph, terminator);
        let _cmp = cmp_eq_impl_op_state(
            *FixedOpIndexSidetable::<OpState>::index_mut(
                &raw mut (*this).base.base_reducer_stack.op_states,
                terminator_index,
            ),
            OpState::Fixed,
        );
        rt::check!(_cmp, v8_fatal, c"op_states_[terminator_index] == OpState::kFixed");
        GraphVisitor::<EmitProjectionReducer<AssemblerOpInterfaceGraphVisitorReschedulingReducer>>::visit_block_terminator_2::<ReschedulingReducer, AssemblerGraphVisitor_2>(&raw mut (*this).base.base_reducer_stack as *mut GraphVisitor<EmitProjectionReducer<AssemblerOpInterfaceGraphVisitorReschedulingReducer>>, terminator, input_block);
        *FixedOpIndexSidetable::<OpState>::index_mut(
            &raw mut (*this).base.base_reducer_stack.op_states,
            terminator_index,
        ) = OpState::Scheduled;
        if (*this).base.base_reducer_stack.trace_scheduling {
            print_str(
                print_operation(
                    print_str(
                        ostream::shl_u32(print___iom_t6(cout.p(), setw(4)), terminator_index.id()),
                        c":".as_ptr(),
                    ),
                    terminator,
                ),
                c" (because block terminator)\n".as_ptr(),
            );
        }
    }

    #[inline]
    pub unsafe fn visit_op_and_update_mapping(this: *mut Self, index: OpIndex, input_block: *const Block) -> bool {
        if AssemblerGraphVisitor_2::current_block(ReschedulingReducer::asm(&raw mut (*this).base.base_reducer_stack))
            .is_null()
        {
            return false;
        }
        // DidntThrowOp is emitted already during processing of CheckException, so
        // we need to prevent it being processed again here.
        if (*FixedOpIndexSidetable::<OpIndex>::index_mut(
            &raw mut (*this).base.base_reducer_stack.base.op_mapping,
            index,
        ))
        .valid()
        {
            check!(
                Operation::is::<{ OperationT::<DidntThrowOp>::OPCODE as u8 }>(Graph::get(
                    (*this).base.base_reducer_stack.graph,
                    index
                )),
                c"graph_.Get(index).Is<DidntThrowOp>()"
            );
            return true;
        }
        GraphVisitor::<EmitProjectionReducer<AssemblerOpInterfaceGraphVisitorReschedulingReducer>>::visit_op_and_update_mapping_assembler(rt::base_after::<AssemblerData, _, _>(this as *mut AssemblerGraphVisitor_2), index, input_block)
    }

    #[inline]
    pub unsafe fn pick_next_operation(this: *mut Self) -> OpIndex {
        let ready_op_count = ZoneVector::<OpIndex>::size(&raw const (*this).ready_ops);
        if ready_op_count == 0 {
            return OpIndex::invalid();
        }
        let pick = RandomNumberGenerator::next_int64(&raw mut (*this).rng) as usize % ready_op_count;
        *ZoneVector::<OpIndex>::index_mut(&raw mut (*this).ready_ops, pick)
    }

    #[inline]
    pub unsafe fn all_inputs_scheduled(this: *mut Self, index: OpIndex) -> bool {
        let range = Operation::inputs(Graph::get((*this).base.base_reducer_stack.graph, index));
        for input in rt::values(range.begin(), range.end()) {
            if !matches!(
                *FixedOpIndexSidetable::<OpState>::index_mut(&raw mut (*this).base.base_reducer_stack.op_states, input),
                OpState::Scheduled
            ) {
                return false;
            }
        }
        true
    }

    #[inline]
    pub unsafe fn is_ready(this: *mut Self, index: OpIndex, op: *const Operation, produced_effects: u8) -> bool {
        // To be ready for scheduling, the operation has to satisfy two
        // requirements: 1.) None of the effects currently walked over during block
        // iteration does prevent this operation to flow up (because none of the
        // produced effects is consumed by this operation). 2.) All its inputs must
        // have been scheduled.
        let consumed_effects = EffectDimensions::bits(&Operation::effects(op).consumes);
        if (consumed_effects & produced_effects) != 0 {
            return false;
        }
        Self::all_inputs_scheduled(this, index)
    }

    #[inline]
    pub unsafe fn compute_ready_operations(
        this: *mut Self,
        input_block: *const Block,
        first_unscheduled_iter: *mut OpIndexIterator,
    ) {
        ZoneVector::<OpIndex>::clear(&raw mut (*this).ready_ops);
        let block_end = iterator_range::<OpIndexIterator>::end_2(&Graph::operation_indices(
            (*this).base.base_reducer_stack.graph,
            input_block,
        ));
        // When considering the next operation to schedule, this is the sum of all
        // effects that we have seen from the current position up to that operation,
        // so this is the effects that the operation would observe in the input
        // schedule.
        let mut produced_effects: u8 = 0;
        // Whether we found at least one new unscheduled operation.
        let mut has_advanced = false;
        let mut iter = *first_unscheduled_iter;
        while iter.ne(block_end) {
            'next: {
                let index = iter.deref();
                let op = Graph::get((*this).base.base_reducer_stack.graph, index);
                let on = *FixedOpIndexSidetable::<OpState>::index_mut(
                    &raw mut (*this).base.base_reducer_stack.op_states,
                    index,
                );
                match on {
                    OpState::Pending | OpState::Ready => 'switch: {
                        if on == OpState::Pending {
                            if !Self::is_ready(this, index, op, produced_effects) {
                                break 'switch;
                            }
                            *FixedOpIndexSidetable::<OpState>::index_mut(
                                &raw mut (*this).base.base_reducer_stack.op_states,
                                index,
                            ) = OpState::Ready;
                        }
                        // If this was ready before, it should still be.
                        check!(
                            Self::is_ready(this, index, op, produced_effects),
                            c"IsReady(index, op, produced_effects)"
                        );
                        ZoneVector::<OpIndex>::push_back_copy(&raw mut (*this).ready_ops, &raw const index);
                        if !has_advanced {
                            has_advanced = true;
                            *first_unscheduled_iter = iter;
                        }
                        if ZoneVector::<OpIndex>::size(&raw const (*this).ready_ops) == 30 {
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
                produced_effects |= EffectDimensions::bits(&Operation::effects(op).produces);
            }
            OpIndexIterator::inc(&raw mut iter);
        }
    }
}

impl rt::Destroy for RandomRescheduler {
    #[inline(always)]
    unsafe fn destroy(this: *mut RandomRescheduler) { RandomRescheduler::destroy(this) }
}

impl RandomReschedulingPhase {
    pub unsafe fn run(this: *mut Self, data: *mut PipelineData, temp_zone: *mut Zone) {
        let input_graph = PipelineData::graph(data);
        rt::object!(
            rescheduler =
                RandomRescheduler::construct(data, input_graph, Graph::get_or_create_companion(input_graph), temp_zone)
        );
        RandomRescheduler::run(rescheduler);
    }
}

rt::forward!(RandomReschedulingPhase as Run: run(this: *mut Self, data: *mut PipelineData, temp_zone: *mut Zone) = Self::run);

#[cfg(feature = "libv8.so")]
#[path = "../../../embed/src/compiler/turboshaft/random_rescheduling_phase.rs"]
mod of_library;
#[cfg(feature = "libv8.so")]
pub use of_library::*;
