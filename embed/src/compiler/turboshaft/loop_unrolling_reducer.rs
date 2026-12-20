// Copyright 2023 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/turboshaft/loop-unrolling-reducer.cc, src/compiler/turboshaft/loop-unrolling-reducer.h
// What libv8.so has in another form than src/compiler/turboshaft/loop_unrolling_reducer.rs, or alone.

use super::*;

impl<Next: Copy> LoopStackCheckElisionReducer<Next> {
    #[inline]
    pub unsafe fn bind<T: Copy, U: Copy, V: Copy>(this: *mut Self, new_block: *mut Block)
    where
        T: Bind<U, V, (), (), (), (), (), (), (), (), (), (), ()>,
    {
        <T as Bind<U, V, (), (), (), (), (), (), (), (), (), (), ()>>::bind(this as *mut T, new_block);
        if !(*this).remove_stack_checks {
            return;
        }
        if Block::is_loop(new_block) {
            let origin = Block::origin_for_block_end(new_block);
            if !origin.is_null() {
                if RawHashSetU32U32FlatHashSetPolicy::contains::<u32, u32, FlatHashSetPolicy<u32>>(
                    &raw const (*(*this).stack_checks_to_remove).base.base,
                    &Block::index(origin).id(),
                ) {
                    (*this).skip_next_stack_check = true;
                }
            }
        }
    }
}

pub trait Bind<T, U, V, W, X, Y, Z, T2, T2_2, T2_3, T2_4, T2_5, T2_6>: Sized {
    unsafe fn bind(this: *mut Self, new_block: *mut Block);
}

impl<Next: Copy, T: Copy, U: Copy, V: Copy> Bind<T, U, V, (), (), (), (), (), (), (), (), (), ()>
    for LoopStackCheckElisionReducer<Next>
where
    T: Bind<U, V, (), (), (), (), (), (), (), (), (), (), ()>,
{
    #[inline(always)]
    unsafe fn bind(this: *mut Self, new_block: *mut Block) {
        LoopStackCheckElisionReducer::<Next>::bind::<T, U, V>(this, new_block)
    }
}

impl LoopUnrollingReducer {
    #[inline]
    pub unsafe fn reduce_input_graph_branch(this: *mut Self, ig_idx: V<None_>, branch: *const BranchOp) -> V<None_> {
        if matches!((*this).unrolling, UnrollingStatus::RemoveLoop) {
            // We know that the branch of the final inlined header of a fully unrolled
            // loop never actually goes to the loop, so we can replace it by a Goto
            // (so that the non-unrolled loop doesn't get emitted). We still need to
            // figure out if we should Goto to the true or false side of the BranchOp.
            let header = Block::origin_for_block_end(
                AssemblerLoopStackCheckElisionReducerLoopUnrollingReducer::current_block(Self::asm(this)),
            );
            let is_true_in_loop = LoopUnrollingAnalyzer::get_loop_header((*this).analyzer, (*branch).if_true) == header;
            let is_false_in_loop =
                LoopUnrollingAnalyzer::get_loop_header((*this).analyzer, (*branch).if_false) == header;
            if is_true_in_loop && !is_false_in_loop {
                AssemblerOpInterfaceLoopStackCheckElisionReducerLoopUnrollingReducer::goto::<
                    LoopStackCheckElisionReducer<Self>,
                    ValueNumberingReducer<AssemblerOpInterfaceLoopStackCheckElisionReducerLoopUnrollingReducer>,
                    GraphEmitter<
                        StackBottom<
                            AssemblerLoopStackCheckElisionReducerLoopUnrollingReducer,
                            List1ValueNumberingReducer,
                        >,
                    >,
                    AssemblerLoopStackCheckElisionReducerLoopUnrollingReducer,
                >(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    GraphVisitor::<LoopStackCheckElisionReducer<Self>>::map_to_new_graph(
                        (Self::asm(this) as *const u8).add(size_of::<AssemblerData>())
                            as *const GraphVisitor<LoopStackCheckElisionReducer<Self>>,
                        (*branch).if_false,
                    ),
                );
                return V::from_op_index(OpIndex::invalid());
            } else if is_false_in_loop && !is_true_in_loop {
                AssemblerOpInterfaceLoopStackCheckElisionReducerLoopUnrollingReducer::goto::<
                    LoopStackCheckElisionReducer<Self>,
                    ValueNumberingReducer<AssemblerOpInterfaceLoopStackCheckElisionReducerLoopUnrollingReducer>,
                    GraphEmitter<
                        StackBottom<
                            AssemblerLoopStackCheckElisionReducerLoopUnrollingReducer,
                            List1ValueNumberingReducer,
                        >,
                    >,
                    AssemblerLoopStackCheckElisionReducerLoopUnrollingReducer,
                >(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    GraphVisitor::<LoopStackCheckElisionReducer<Self>>::map_to_new_graph(
                        (Self::asm(this) as *const u8).add(size_of::<AssemblerData>())
                            as *const GraphVisitor<LoopStackCheckElisionReducer<Self>>,
                        (*branch).if_true,
                    ),
                );
                return V::from_op_index(OpIndex::invalid());
            } else {
                // Both the true and false destinations of this block are in the loop,
                // which means that the exit of the loop is later down the graph. We
                // thus still emit the branch, which will lead to the loop being emitted
                // (unless some other reducers in the stack manage to get rid of the
                // loop).
            }
        }
        V::from_op_index(UniformReducerAdapter::<
            ValueNumberingReducer<AssemblerOpInterfaceLoopStackCheckElisionReducerLoopUnrollingReducer>,
        >::reduce_input_graph_branch(
            this as *mut UniformReducerAdapter<
                ValueNumberingReducer<AssemblerOpInterfaceLoopStackCheckElisionReducerLoopUnrollingReducer>,
            >,
            ig_idx.base,
            branch,
        ))
    }

    pub unsafe fn partially_unroll_loop(this: *mut Self, header: *const Block) -> bool {
        if !VariableReducer::<LoopStackCheckElisionReducer<Self>>::can_create_n_variables::<
            AssemblerLoopStackCheckElisionReducerLoopUnrollingReducer,
        >(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            LoopUnrollingAnalyzer::get_loop_op_count((*this).analyzer, header),
        ) {
            return false;
        }
        (*this).unrolling = UnrollingStatus::Unrolling;
        let mut loop_body = rt::room!(ZoneSetBlock);
        LoopUnrollingAnalyzer::get_loop_body(&raw mut loop_body, (*this).analyzer, header);
        let _loop_body = rt::guard(&raw mut loop_body);
        (*this).current_loop_header = header;
        let unroll_count = LoopUnrollingAnalyzer::get_partial_unroll_count((*this).analyzer, header);
        let _set_true = rt::scoped(ScopedModification::<bool>::new(
            GraphVisitor::<LoopStackCheckElisionReducer<Self>>::turn_loop_without_backedge_into_merge(
                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            ),
            false,
        ));
        // We remove the stack check of all iterations but the last one.
        // Emitting the 1st iteration of the loop (with a proper loop header). We
        // remove the stack check of all iterations except the last one.
        let _skip_stack_checks =
            rt::scoped(ScopedModification::<bool>::new(&raw mut (*this).skip_next_stack_check, true));
        let output_graph_header: *mut Block = {
            rt::temp!(t, ZoneSetBlock);
            GraphVisitor::<LoopStackCheckElisionReducer<Self>>::clone_sub_graph::<
                AssemblerLoopStackCheckElisionReducerLoopUnrollingReducer,
                List1ValueNumberingReducer,
                AssemblerLoopStackCheckElisionReducerLoopUnrollingReducer,
                List1ValueNumberingReducer,
            >(
                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                {
                    ZoneSetBlock::construct_copy(t.p(), &raw const loop_body);
                    t.live()
                },
                /* keep_loop_kinds */ true,
            )
        };
        if Self::stop_unrolling_if_unreachable(this, optional::<*mut Block>::from_v_ref(output_graph_header)) {
            return true;
        }
        // Emitting the subsequent folded iterations. We set `unrolling` to
        // Unrolling so that stack checks are skipped.
        (*this).unrolling = UnrollingStatus::Unrolling;
        for i in 0..unroll_count.wrapping_sub(1) {
            let is_last_iteration = i == unroll_count.wrapping_sub(2);
            let skip_stack_check = !is_last_iteration
                || RawHashSetU32U32FlatHashSetPolicy::contains::<u32, u32, FlatHashSetPolicy<u32>>(
                    &raw const (*(*this).stack_checks_to_remove).base.base,
                    &Block::index(header).id(),
                );
            let _inner_skip_stack_checks =
                rt::scoped(ScopedModification::<bool>::new(&raw mut (*this).skip_next_stack_check, skip_stack_check));
            {
                rt::temp!(t, ZoneSetBlock);
                GraphVisitor::<LoopStackCheckElisionReducer<Self>>::clone_sub_graph::<
                    AssemblerLoopStackCheckElisionReducerLoopUnrollingReducer,
                    List1ValueNumberingReducer,
                    AssemblerLoopStackCheckElisionReducerLoopUnrollingReducer,
                    List1ValueNumberingReducer,
                >(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    {
                        ZoneSetBlock::construct_copy(t.p(), &raw const loop_body);
                        t.live()
                    },
                    /* keep_loop_kinds */ false,
                );
            }
            if Self::stop_unrolling_if_unreachable(this, optional::<*mut Block>::from_v_ref(output_graph_header)) {
                return true;
            }
        }
        // ReduceInputGraphGoto ignores backedge Gotos while Unrolling is true, which
        // means that we are still missing the loop's backedge, which we thus emit
        // now.
        let backedge_block = AssemblerLoopStackCheckElisionReducerLoopUnrollingReducer::current_block(Self::asm(this));
        AssemblerOpInterfaceLoopStackCheckElisionReducerLoopUnrollingReducer::goto::<
            LoopStackCheckElisionReducer<Self>,
            ValueNumberingReducer<AssemblerOpInterfaceLoopStackCheckElisionReducerLoopUnrollingReducer>,
            GraphEmitter<
                StackBottom<AssemblerLoopStackCheckElisionReducerLoopUnrollingReducer, List1ValueNumberingReducer>,
            >,
            AssemblerLoopStackCheckElisionReducerLoopUnrollingReducer,
        >(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), output_graph_header);
        Self::fix_loop_phis(this, header, output_graph_header, backedge_block);
        (*this).unrolling = UnrollingStatus::NotUnrolling;
        true
    }
}
