// Copyright 2022 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/maglev/maglev-graph-builder.cc, src/maglev/maglev-graph-builder.h
// What libv8.so has in another form than src/maglev/maglev_graph_builder.rs, or alone.

use super::*;
use crate::lib::functional::{__policy_func, __policy_storage};
use crate::lib::tuple::__tuple_leaf;

impl MaglevGraphBuilder {
    pub unsafe fn add_new_node_ref_deoptimize_reason<
        NodeT: Copy,
        T: Copy,
        const N: u16,
        const M: u16,
        U: Copy,
        const K: usize,
        const L: u16,
    >(
        this: *mut Self,
        inputs: initializer_list<*mut ValueNode>,
        args: *mut T,
        args_2: *mut DeoptimizeReason,
    ) -> ReduceResult
    where
        NodeT: InputRepresentations + Options<U> + HasProperties + NewWithNativeContext<T, DeoptimizeReason>,
        usize: FastHashCombine<T, DeoptimizeReason, *mut T, *mut DeoptimizeReason>,
        *const U: Eq<
                *const tuple_2<
                    *mut T,
                    *mut DeoptimizeReason,
                    __tuple_leaf<0, *mut T>,
                    __tuple_leaf<1, *mut DeoptimizeReason>,
                >,
                (),
            >,
    {
        MaglevReducerMaglevGraphBuilder::add_new_node_ref_deoptimize_reason::<NodeT, _, N, M, U, K, L>(
            &raw mut (*this).reducer,
            inputs,
            args,
            args_2,
        )
    }

    pub unsafe fn add_new_node_ref<
        NodeT: Copy,
        Args1: Copy,
        T: Copy,
        U: Copy,
        const N: u16,
        const M: u16,
        const K: u16,
        V: Copy,
        const L: u16,
    >(
        this: *mut Self,
        inputs: initializer_list<*mut ValueNode>,
        args: *mut T,
        args_2: *mut U,
    ) -> ReduceResult
    where
        NodeT: InputRepresentations + Options<V> + HasProperties + NewWithNativeContext<T, U>,
        usize: FastHashCombine<T, U, *mut T, Args1>,
        *const V: maglev_known_node_aspects::Eq<T, U>,
        *mut T: ForwardAsTuple<
                *mut U,
                tuple_2<*mut T, *mut U, __tuple_leaf<0, *mut T>, __tuple_leaf<1, *mut U>>,
                *mut T,
                Args1,
            >,
    {
        MaglevReducerMaglevGraphBuilder::add_new_node_ref_2::<NodeT, Args1, _, _, N, M, K, V, L>(
            &raw mut (*this).reducer,
            inputs,
            args,
            args_2,
        )
    }
}

impl MaglevGraphBuilder {
    pub unsafe fn visit_jump_loop(this: *mut Self) -> ReduceResult {
        let relative_jump_bytecode_offset =
            BytecodeArrayIterator::get_unsigned_immediate_operand(&raw const (*this).iterator, 0);
        let loop_offset = BytecodeArrayIterator::get_immediate_operand(&raw const (*this).iterator, 1);
        let feedback_slot = BytecodeArrayIterator::get_slot_operand(&raw const (*this).iterator, 2);
        let mut target = BytecodeArrayIterator::get_jump_target_offset(&raw const (*this).iterator);
        let jump_loop_osr_offset =
            BytecodeOffset::new(BytecodeArrayIterator::current_offset(&raw const (*this).iterator));
        if !V8_FLAGS.disable_loop_stack_checks.to_value() {
            let osr = Self::should_emit_osr_interrupt_budget_checks(this, feedback_slot, jump_loop_osr_offset);
            if Self::should_emit_interrupt_budget_checks(this) {
                let reduction: i32 = rt::f64_to_i32(
                    relative_jump_bytecode_offset as f64 * V8_FLAGS.osr_from_maglev_interrupt_scale_factor.to_value(),
                );
                let mut osr_offset: BytecodeOffset = if osr { jump_loop_osr_offset } else { BytecodeOffset::none() };
                let mut slot: FeedbackSlot = if osr { feedback_slot } else { FeedbackSlot::invalid() };
                return_if_abort!(Self::add_new_node_with_4_args::<
                    ReduceInterruptBudgetForLoop,
                    i32,
                    *mut BytecodeOffset,
                    *const i32,
                    *mut FeedbackSlot,
                    i32,
                    _,
                    _,
                    _,
                >(
                    this,
                    initializer_list::of(&[Self::get_feedback_cell(this)]),
                    &mut if reduction > 0 { reduction } else { 1 },
                    &raw mut osr_offset,
                    &raw const loop_offset,
                    &raw mut slot
                ));
            } else if Self::add_new_node_handle_no_heap_writes_interrupt(this, initializer_list::new())
                .base
                .is_done_with_abort()
            {
                return ReduceResult::done_with_abort();
            }
        }
        let is_peeled_loop = BitVector::contains(&raw const (*this).loop_headers_to_peel, target);
        let finish_loop_block = VisitJumpLoopClosure { this_: this, target: &raw mut target };
        if is_peeled_loop && Self::in_peeled_iteration(this) {
            Self::clobber_accumulator(this);
            if Self::in_optimistic_peeling_iteration(this) {
                // Let's see if we can finish this loop without peeling it.
                if {
                    rt::temp!(t, function_2<__policy_func<unsafe fn(*const __policy_storage) -> *mut BasicBlock>>);
                    !LoopMergePointInterpreterFrameState::try_merge_loop(
                        MergePointInterpreterFrameState::as_loop_header(MergeStatePtr::arrow(ZoneVector::index_mut(
                            &raw mut (*this).merge_states,
                            target as usize,
                        ))),
                        Self::broker(this),
                        Self::graph(this),
                        Self::is_tracing(this),
                        Self::compilation_unit(this),
                        &raw mut (*this).current_interpreter_frame,
                        {
                            function_2::<__policy_func<unsafe fn(*const __policy_storage) -> *mut BasicBlock>>::construct(t.p(), finish_loop_block);
                            t.live()
                        },
                        Self::get_latest_checkpointed_frame(this),
                    )
                } {
                    MergePointInterpreterFrameState::merge_dead_loop(
                        MergeStatePtr::arrow(ZoneVector::index_mut(&raw mut (*this).merge_states, target as usize)),
                        Self::compilation_unit(this),
                    );
                }
                if Self::is_loop_effect_tracking_enabled(this) {
                    Self::end_loop_effects(this, target);
                }
            }
        } else {
            let block = VisitJumpLoopClosure::call(&raw const finish_loop_block);
            LoopMergePointInterpreterFrameState::merge_loop(
                MergePointInterpreterFrameState::as_loop_header(MergeStatePtr::arrow(ZoneVector::index_mut(
                    &raw mut (*this).merge_states,
                    target as usize,
                ))),
                Self::graph(this),
                Self::is_tracing(this),
                Self::compilation_unit(this),
                &raw mut (*this).current_interpreter_frame,
                block,
                Self::get_latest_checkpointed_frame(this),
            );
            BasicBlock::set_predecessor_id(
                block,
                MergePointInterpreterFrameState::predecessor_count(MergeStatePtr::arrow(ZoneVector::index_mut(
                    &raw mut (*this).merge_states,
                    target as usize,
                )))
                .wrapping_sub(1) as i32,
            );
            if Self::is_loop_effect_tracking_enabled(this) {
                Self::end_loop_effects(this, target);
            }
        }
        ReduceResult::done()
    }
}
