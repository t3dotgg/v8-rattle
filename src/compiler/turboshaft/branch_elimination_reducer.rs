// Copyright 2022 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/turboshaft/branch-elimination-reducer.h

use crate::lib::iterator::{ne, reverse_iterator};
use crate::lib::optional::{NULLOPT, optional};
use crate::src::base::iterator::{iterate_without_last, iterator_range, reversed};
use crate::src::base::logging::unreachable;
use crate::src::base::small_vector::SmallVector;
use crate::src::base::template_meta_programming::list::{List1, List1GraphVisitor, List1_2};
use crate::src::base::vector::Vector;
use crate::src::common::globals::BranchHint;
use crate::src::compiler::common_operator::{DeoptimizeParameters, TrapId};
use crate::src::compiler::turboshaft::machine_optimization_reducer;
use crate::src::compiler::turboshaft::assembler::{
    AssemblerData, AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer,
    AssemblerLoopStackCheckElisionReducerLateLoadEliminationReducer,
    AssemblerMachineOptimizationReducerBranchEliminationReducer, AssemblerOpInterface,
    AssemblerOpInterfaceLateEscapeAnalysisReducerMemoryOptimizationReducer,
    AssemblerOpInterfaceLoopStackCheckElisionReducerLateLoadEliminationReducer,
    AssemblerOpInterfaceMachineOptimizationReducerBranchEliminationReducer, CurrentBlock, EmitProjectionReducer,
    GraphEmitter, InputGraph, OutputGraph, ReduceSelect, ReduceTrapIf, ReducerBase, StackBottom,
};
use crate::src::compiler::turboshaft::copying_phase::{
    GraphVisitor, GraphVisitorBranchEliminationReducer, ReduceBranch, ReduceDeoptimizeIf, ReduceSwitch,
};
use crate::src::compiler::turboshaft::graph::{Block, Graph, OperationIterator, RandomAccessStackDominatorNode};
use crate::src::compiler::turboshaft::index::{
    Any, AnyOrNone, ConstOrV, EagerFrameState, None_, OpIndex, OptionalV, V, Word32,
};
use crate::src::compiler::turboshaft::late_escape_analysis_reducer::LateEscapeAnalysisReducerValueNumberingReducer;
use crate::src::compiler::turboshaft::late_load_elimination_reducer::LateLoadEliminationReducer;
use crate::src::compiler::turboshaft::layered_hash_map::LayeredHashMap;
use crate::src::compiler::turboshaft::loop_unrolling_reducer::{Bind, LoopStackCheckElisionReducerReducerBase};
use crate::src::compiler::turboshaft::machine_optimization_reducer::MachineOptimizationReducer;
use crate::src::compiler::turboshaft::operations::{
    BranchOp, DeoptimizeIfOp, GotoOp, OPERATION_T_OPCODE, OpEffects, Operation, OperationT, PhiOp, ReturnOp,
    SelectOpImplementation, SwitchOp, SwitchOpCase,
};
use crate::src::compiler::turboshaft::phase::PipelineData;
use crate::src::compiler::turboshaft::representations::RegisterRepresentation;
use crate::src::compiler::turboshaft::uniform_reducer_adapter::{ReduceGoto, UniformReducerAdapter};
use crate::src::compiler::turboshaft::utils::should_skip_optimization_step;
use crate::src::compiler::turboshaft::value_numbering_reducer::ValueNumberingReducer;
use crate::src::compiler::turboshaft::variable_reducer::{VariableReducer, VariableReducerBranchEliminationReducer};
use crate::src::compiler::turboshaft::wasm_code_coverage_reducer::WasmCodeCoverageReducer;
use crate::src::copies::base::small_vector::INLINE_SIZE_32;
use crate::src::zone::zone::Zone;
use crate::src::zone::zone_containers::ZoneVector;
#[cfg(feature = "unittests")]
use crate::src::compiler::turboshaft::assembler::{
    AssemblerOpInterfaceBranchEliminationReducerGraphVisitor,
    AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer,
};

pub trait Construct<T, U, V, W, X, Y, Z, T2, T2_2, T2_3>: Sized {
    unsafe fn construct(this: *mut Self);
}

pub trait Destroy: Sized {
    unsafe fn destroy(this: *mut Self);
}

pub trait PhaseZone: Sized {
    unsafe fn phase_zone(this: *mut Self) -> *mut Zone;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BranchEliminationReducer<Next> {
    pub base: Next,
    /// TODO(dmercadier): use the SnapshotTable to replace {dominator_path} and
    /// {known_conditions}, and to reuse the existing merging/replay logic of the
    /// SnapshotTable.
    pub dominator_path: ZoneVector<*mut Block>,
    pub known_conditions: LayeredHashMap<KnownCondition<Next>>,
}

impl<Next: Copy> BranchEliminationReducer<Next> {
    #[inline]
    pub unsafe fn construct<T: Copy, U: Copy, V: Copy, W: Copy>(this: *mut Self)
    where
        Next: Construct<W, V, (), (), (), (), (), (), (), ()>,
        T: PhaseZone + InputGraph,
    {
        <Next as Construct<W, V, (), (), (), (), (), (), (), ()>>::construct(this as *mut Next);
        (*this).dominator_path = ZoneVector::<*mut Block>::new(<T as PhaseZone>::phase_zone(Self::asm::<T>(this)));
        LayeredHashMap::<KnownCondition<Next>>::construct(
            &raw mut (*this).known_conditions,
            <T as PhaseZone>::phase_zone(Self::asm::<T>(this)),
            Graph::dominator_tree_depth(<T as InputGraph>::input_graph(Self::asm::<T>(this))).wrapping_mul(2),
        );
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self)
    where
        Next: Destroy,
    {
        <Next as Destroy>::destroy(this as *mut Next);
    }

    // # General overview
    //
    // BranchEliminationAssembler optimizes branches in a few ways:
    //
    //   1- When a branch is nested in another branch and uses the same condition,
    //     then we can get rid of this branch and keep only the correct target.
    //     For instance:
    //
    //         if (cond) {
    //              if (cond) print("B1");
    //              else print("B2");
    //         } else {
    //              if (cond) print("B3");
    //              else print("B4");
    //         }
    //
    //     Will be simplified to:
    //
    //         if (cond) {
    //              print("B1");
    //         } else {
    //              print("B4");
    //         }
    //
    //     Because the 1st nested "if (cond)" is always true, and the 2nd is
    //     always false.
    //
    //     Or, if you prefer a more graph-oriented visual representation:
    //
    //           condition                             condition
    //           |   |   |                                 |
    //       -----   |   ------                            |
    //       |       |        |                            |
    //       |       v        |                            v
    //       |     branch     |                         branch
    //       |     /     \    |                          /   \
    //       |    /       \   |                         /     \
    //       v   /         \  v         becomes        v       v
    //       branch      branch         ======>       B1       B4
    //        /  \        /  \
    //       /    \      /    \
    //      B1     B2   B3     B4
    //
    //
    //   2- When 2 consecutive branches (where the 2nd one is after the merging of
    //     the 1st one) have the same condition, we can pull up the 2nd branch to
    //     get rid of the merge of the 1st branch and the branch of the 2nd
    //     branch. For instance:
    //
    //         if (cond) {
    //             B1;
    //         } else {
    //             B2;
    //         }
    //         B3;
    //         if (cond) {
    //             B4;
    //         } else {
    //             B5;
    //         }
    //
    //     Will be simplified to:
    //
    //         if (cond) {
    //             B1;
    //             B3;
    //             B4;
    //         } else {
    //             B2;
    //             B3;
    //             B5;
    //         }
    //
    //     Or, if you prefer a more graph-oriented visual representation:
    //
    //           condition                           condition
    //           |     |                                 |
    //     -------     |                                 |
    //     |           v                                 v
    //     |        branch                            branch
    //     |         /  \                              /  \
    //     |        /    \                            /    \
    //     |       B1    B2                          B1    B2
    //     |        \    /                           |     |
    //     |         \  /         becomes            |     |
    //     |        merge1        ======>            B3    B3
    //     |          B3                             |     |
    //     -------> branch                           |     |
    //               /  \                            B4    B5
    //              /    \                            \    /
    //             B4    B5                            \  /
    //              \    /                             merge
    //               \  /
    //              merge2
    //
    //   2bis- In the 2nd optimization, if `cond` is a Phi of 2 values that come
    //   from B1 and B2, then the same optimization can be applied for a similar
    //   result. For instance:
    //
    //     if (cond) {                                if (cond) {
    //       x = 1                                        x = 1;
    //     } else {                becomes                B1
    //       x = 0                 ======>            } else {
    //     }                                              x = 0;
    //     if (x) B1 else B2                              B2;
    //                                                }
    //
    //   If `x` is more complex than a simple boolean, then the 2nd branch will
    //   remain, except that it will be on `x`'s value directly rather than on a
    //   Phi (so, it avoids creating a Phi, and it will probably be better for
    //   branch prediction).
    //
    //
    //   3- Optimizing {Return} nodes through merges. It checks that
    //    the return value is actually a {Phi} and the Return is dominated
    //    only by the Phi.
    //
    //    if (c) {                         if (c) {
    //       v = 42;            ====>         v = 42;
    //    } else {                            return v;
    //       v = 5;                        } else {
    //    }                                   v = 5;
    //    return v;                           return v;
    //                                     }
    //
    //    And here's the graph representation:
    //
    //    +----B1----+    <Some other           +----B1'----+     +----B2'----+
    //    | p1 = ... |      block(s):           | p1 = ...  |     | p2 = ...  |
    //    | <...>    |      B2,...>             | <...>     |     | <...>     |
    //    +----------+        /                 | return p1 |     | return p2 |
    //         \             /                  +-----------+     +-----------+
    //          \           /          =====>
    //           \         /
    //            \       |
    //        +--------B3-------+
    //        | p = Phi(p1,...) |
    //        | <...>           |
    //        | return p        |
    //        +-----------------+
    //
    //
    //    4- Eliminating merges: if the 2 merged branches are empty,
    //    and the merge block doesn't have a Phi (which is either the first
    //    operation or is only preceded by FrameState operations),
    //    we can remove the merge and instead Goto the block from the new graph.
    //
    //    5- Eliminating unneeded control flow edges: if a block has only one
    //    successor and the successor only has one predecessor, we can merge these
    //    blocks.
    //
    // # Technical overview of the implementation
    //
    // We iterate the graph in dominator order, and maintain a hash map of
    // conditions with a resolved value along the current path. For instance, if
    // we have:
    //     if (c) { B1 } else { B2 }
    // when iterating B1, we'll know that |c| is true, while when iterating
    // over B2, we'll know that |c| is false.
    // When reaching a Branch, we'll insert the condition in the hash map, while
    // when reaching a Merge, we'll remove it.
    //
    // Then, the 1st optimization (nested branches with the same condition) is
    // trivial: we just look in the hashmap if the condition is known, and only
    // generate the right branch target without generating the branch itself.
    //
    // For the 2nd optimization, when generating a Goto, we check if the
    // destination block ends with a branch whose condition is already known. If
    // that's the case, then we copy the destination block, and the 1st
    // optimization will replace its final Branch by a Goto when reaching it.

    #[inline]
    pub unsafe fn asm<T: Copy>(this: *mut Self) -> *mut T {
        (this as *mut u8).sub(size_of::<AssemblerData>()) as *mut T
    }

    // TODO(dmercadier): Add static_assert that this is ran as part of a
    // CopyingPhase.

    #[inline]
    pub unsafe fn bind_2<T: Copy>(this: *mut Self, new_block: *mut Block)
    where
        T: OutputGraph,
    {
        if should_skip_optimization_step() {
            // It's important to have a should_skip_optimization_step here, because
            // {known_conditions} assumes that we perform all branch elimination
            // possible (which implies that we don't ever insert twice the same thing
            // in {known_conditions}). If we stop doing ReduceBranch because of
            // should_skip_optimization_step, then this assumption doesn't hold anymore,
            // and we should thus stop updating {known_conditions} to not trigger
            // some DCHECKs.
            return;
        }
        // Update {known_conditions} based on where {new_block} is in the dominator
        // tree.
        Self::reset_to_block(this, new_block);
        Self::replay_missing_predecessors::<T>(this, new_block);
        Self::start_layer(this, new_block);
        if Block::is_branch_target(new_block) {
            // The current block is a branch target, so we add the branch condition
            // along with its value in {known_conditions}.
            let op = Block::last_operation_mut(
                Block::last_predecessor(new_block),
                <T as OutputGraph>::output_graph(Self::asm::<T>(this)),
            ) as *const Operation;
            let branch = Operation::try_cast::<BranchOp, { OperationT::<BranchOp>::OPCODE as u8 }>(op);
            if !branch.is_null() {
                if LayeredHashMap::<KnownCondition<Next>>::contains(
                    &raw mut (*this).known_conditions,
                    BranchOp::condition(branch),
                ) {
                    // We won't learn anything new about the condition here.
                    return;
                }
                let condition_value: KnownCondition<Next> = if (*branch).if_true == new_block {
                    KnownCondition::<Next>::non_zero()
                } else {
                    KnownCondition::<Next>::zero()
                };
                LayeredHashMap::<KnownCondition<Next>>::insert_new_key(
                    &raw mut (*this).known_conditions,
                    BranchOp::condition(branch),
                    condition_value,
                );
            } else {
                let switch_op = Operation::try_cast::<SwitchOp, { OperationT::<SwitchOp>::OPCODE as u8 }>(op);
                if !switch_op.is_null() {
                    if LayeredHashMap::<KnownCondition<Next>>::contains(
                        &raw mut (*this).known_conditions,
                        SwitchOp::input(switch_op),
                    ) {
                        // TODO(dmercadier): The LayeredHashMap doesn't support updating
                        // existing entries. If it did, then we could here only skip Exact and
                        // still update the entry in the AnyNonZero case. Switching to a
                        // SnapshotTable would fix this issue.
                        return;
                    }
                    for cas in rt::each((*switch_op).cases.begin(), (*switch_op).cases.end()) {
                        if (*cas).destination == new_block {
                            LayeredHashMap::<KnownCondition<Next>>::insert_new_key(
                                &raw mut (*this).known_conditions,
                                SwitchOp::input(switch_op),
                                KnownCondition::<Next>::exact((*cas).value),
                            );
                            return;
                        }
                    }
                    // We are in the default case, which means that we are not learning
                    // anything about `switch_op->input()`.
                }
            }
        }
    }

    #[inline]
    pub unsafe fn bind<T: Copy, U: Copy>(this: *mut Self, new_block: *mut Block)
    where
        T: OutputGraph,
    {
        ValueNumberingReducer::<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>>::bind(
            this as *mut ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>>,
            new_block,
        );
        if should_skip_optimization_step() {
            // It's important to have a should_skip_optimization_step here, because
            // {known_conditions} assumes that we perform all branch elimination
            // possible (which implies that we don't ever insert twice the same thing
            // in {known_conditions}). If we stop doing ReduceBranch because of
            // should_skip_optimization_step, then this assumption doesn't hold anymore,
            // and we should thus stop updating {known_conditions} to not trigger
            // some DCHECKs.
            return;
        }
        // Update {known_conditions} based on where {new_block} is in the dominator
        // tree.
        Self::reset_to_block(this, new_block);
        Self::replay_missing_predecessors::<T>(this, new_block);
        Self::start_layer(this, new_block);
        if Block::is_branch_target(new_block) {
            // The current block is a branch target, so we add the branch condition
            // along with its value in {known_conditions}.
            let op = Block::last_operation_mut(
                Block::last_predecessor(new_block),
                <T as OutputGraph>::output_graph(Self::asm::<T>(this)),
            ) as *const Operation;
            let branch = Operation::try_cast::<BranchOp, { OperationT::<BranchOp>::OPCODE as u8 }>(op);
            if !branch.is_null() {
                if LayeredHashMap::<KnownCondition<Next>>::contains(
                    &raw mut (*this).known_conditions,
                    BranchOp::condition(branch),
                ) {
                    // We won't learn anything new about the condition here.
                    return;
                }
                let condition_value: KnownCondition<Next> = if (*branch).if_true == new_block {
                    KnownCondition::<Next>::non_zero()
                } else {
                    KnownCondition::<Next>::zero()
                };
                LayeredHashMap::<KnownCondition<Next>>::insert_new_key(
                    &raw mut (*this).known_conditions,
                    BranchOp::condition(branch),
                    condition_value,
                );
            } else {
                let switch_op = Operation::try_cast::<SwitchOp, { OperationT::<SwitchOp>::OPCODE as u8 }>(op);
                if !switch_op.is_null() {
                    if LayeredHashMap::<KnownCondition<Next>>::contains(
                        &raw mut (*this).known_conditions,
                        SwitchOp::input(switch_op),
                    ) {
                        // TODO(dmercadier): The LayeredHashMap doesn't support updating
                        // existing entries. If it did, then we could here only skip Exact and
                        // still update the entry in the AnyNonZero case. Switching to a
                        // SnapshotTable would fix this issue.
                        return;
                    }
                    for cas in rt::each((*switch_op).cases.begin(), (*switch_op).cases.end()) {
                        if (*cas).destination == new_block {
                            LayeredHashMap::<KnownCondition<Next>>::insert_new_key(
                                &raw mut (*this).known_conditions,
                                SwitchOp::input(switch_op),
                                KnownCondition::<Next>::exact((*cas).value),
                            );
                            return;
                        }
                    }
                    // We are in the default case, which means that we are not learning
                    // anything about `switch_op->input()`.
                }
            }
        }
    }

    /// Resets {known_conditions} and {dominator_path} up to the 1st dominator of
    /// {block} that they contain.
    #[inline]
    pub unsafe fn reset_to_block(this: *mut Self, block: *mut Block) {
        let mut target = RandomAccessStackDominatorNode::get_dominator(block as *const RandomAccessStackDominatorNode);
        while !ZoneVector::<*mut Block>::empty(&raw const (*this).dominator_path)
            && !target.is_null()
            && *ZoneVector::<*mut Block>::back_mut(&raw mut (*this).dominator_path) != target
        {
            if RandomAccessStackDominatorNode::depth(*ZoneVector::<*mut Block>::back_mut(
                &raw mut (*this).dominator_path,
            ) as *const RandomAccessStackDominatorNode)
                > RandomAccessStackDominatorNode::depth(target as *const RandomAccessStackDominatorNode)
            {
                Self::clear_current_entries(this);
            } else if RandomAccessStackDominatorNode::depth(*ZoneVector::<*mut Block>::back_mut(
                &raw mut (*this).dominator_path,
            ) as *const RandomAccessStackDominatorNode)
                < RandomAccessStackDominatorNode::depth(target as *const RandomAccessStackDominatorNode)
            {
                target = RandomAccessStackDominatorNode::get_dominator(target as *const RandomAccessStackDominatorNode);
            } else {
                // {target} and {dominator_path.back} have the same depth but are not
                // equal, so we go one level up for both.
                Self::clear_current_entries(this);
                target = RandomAccessStackDominatorNode::get_dominator(target as *const RandomAccessStackDominatorNode);
            }
        }
    }

    /// Removes the latest entry in {known_conditions} and {dominator_path}.
    #[inline]
    pub unsafe fn clear_current_entries(this: *mut Self) {
        LayeredHashMap::<KnownCondition<Next>>::drop_last_layer(&raw mut (*this).known_conditions);
        ZoneVector::<*mut Block>::pop_back(&raw mut (*this).dominator_path);
    }

    #[inline]
    pub unsafe fn start_layer(this: *mut Self, block: *mut Block) {
        LayeredHashMap::<KnownCondition<Next>>::start_layer(&raw mut (*this).known_conditions);
        ZoneVector::<*mut Block>::push_back_copy(&raw mut (*this).dominator_path, &raw const block);
    }

    /// replay_missing_predecessors adds to {known_conditions} and {dominator_path}
    /// the conditions/blocks that related to the dominators of {block} that are
    /// not already present. This can happen when control-flow changes during the
    /// CopyingPhase, which results in a block being visited not right after
    /// its dominator. For instance, when optimizing a double-diamond like:
    ///
    ///                  B0
    ///                 /  \
    ///                /    \
    ///               B1    B2
    ///                \    /
    ///                 \  /
    ///                  B3
    ///                 /  \
    ///                /    \
    ///               B4    B5
    ///                \    /
    ///                 \  /
    ///                  B6
    ///                 /  \
    ///                /    \
    ///               B7    B8
    ///                \    /
    ///                 \  /
    ///                  B9
    ///
    /// In this example, where B0, B3 and B6 branch on the same condition, the
    /// blocks are actually visited in the following order: B0 - B1 - B3/1 - B2 -
    /// B3/2 - B4 - B5 - ... (note how B3 is duplicated and visited twice because
    /// from B1/B2 its branch condition is already known; I've noted the duplicated
    /// blocks as B3/1 and B3/2). In the new graph, the dominator of B4 is B3/1 and
    /// the dominator of B5 is B3/2. Except that upon visiting B4, the last visited
    /// block is not B3/1 but rather B3/2, so, we have to reset {known_conditions}
    /// to B0, and thus miss that we actually know branch condition of B0/B3/B6 and
    /// we thus won't optimize the 3rd diamond.
    ///
    /// To overcome this issue, replay_missing_predecessors will add the information
    /// of the missing predecessors of the current block to {known_conditions}. In
    /// the example above, this means that when visiting B4,
    /// replay_missing_predecessors will add the information of B3/1 to
    /// {known_conditions}.
    #[inline]
    pub unsafe fn replay_missing_predecessors<T: Copy>(this: *mut Self, new_block: *mut Block)
    where
        T: OutputGraph,
    {
        // Collect blocks that need to be replayed.
        rt::object!(
            SmallVector<*mut Block, 32>,
            missing_blocks = <SmallVector<*mut Block, 32>>::construct::<{ INLINE_SIZE_32 }>()
        );
        let mut dom = RandomAccessStackDominatorNode::get_dominator(new_block as *const RandomAccessStackDominatorNode);
        while !dom.is_null() && dom != *ZoneVector::<*mut Block>::back_mut(&raw mut (*this).dominator_path) {
            <SmallVector<*mut Block, 32>>::push_back(missing_blocks, dom);
            dom = RandomAccessStackDominatorNode::get_dominator(dom as *const RandomAccessStackDominatorNode);
        }
        // Actually does the replaying, starting from the oldest block and finishing
        // with the newest one (so that they will later be removed in the correct
        // order).
        let range = reversed::<
            *mut SmallVector<*mut Block, 32>,
            reverse_iterator<*mut *mut Block>,
            SmallVector<*mut Block, 32>,
        >(missing_blocks);
        let mut begin = range.begin();
        let end = range.end();
        while ne::<*mut Block>(begin, end) {
            'next: {
                let block = *begin.deref();
                Self::start_layer(this, block);
                if Block::is_branch_target(block) {
                    let op = Block::last_operation_mut(
                        Block::last_predecessor(block),
                        <T as OutputGraph>::output_graph(Self::asm::<T>(this)),
                    ) as *const Operation;
                    let branch = Operation::try_cast::<BranchOp, { OperationT::<BranchOp>::OPCODE as u8 }>(op);
                    if !branch.is_null() {
                        if LayeredHashMap::<KnownCondition<Next>>::contains(
                            &raw mut (*this).known_conditions,
                            BranchOp::condition(branch),
                        ) {
                            // We won't learn anything new about the condition here.
                            break 'next;
                        }
                        let condition_value: KnownCondition<Next> = if Block::index((*branch).if_true).valid() {
                            if Block::index((*branch).if_true).eq(Block::index(block)) {
                                KnownCondition::<Next>::non_zero()
                            } else {
                                KnownCondition::<Next>::zero()
                            }
                        } else if Block::index((*branch).if_false).eq(Block::index(block)) {
                            KnownCondition::<Next>::zero()
                        } else {
                            KnownCondition::<Next>::non_zero()
                        };
                        LayeredHashMap::<KnownCondition<Next>>::insert_new_key(
                            &raw mut (*this).known_conditions,
                            BranchOp::condition(branch),
                            condition_value,
                        );
                    } else {
                        let switch_op = Operation::try_cast::<SwitchOp, { OperationT::<SwitchOp>::OPCODE as u8 }>(op);
                        if !switch_op.is_null() {
                            if LayeredHashMap::<KnownCondition<Next>>::contains(
                                &raw mut (*this).known_conditions,
                                SwitchOp::input(switch_op),
                            ) {
                                // TODO(dmercadier): The LayeredHashMap doesn't support updating
                                // existing entries. If it did, then we could here only skip Exact
                                // and still update the entry in the AnyNonZero case. Switching to a
                                // SnapshotTable would fix this issue.
                                break 'next;
                            }
                            for cas in rt::each((*switch_op).cases.begin(), (*switch_op).cases.end()) {
                                if Block::index((*cas).destination).eq(Block::index(block)) {
                                    LayeredHashMap::<KnownCondition<Next>>::insert_new_key(
                                        &raw mut (*this).known_conditions,
                                        SwitchOp::input(switch_op),
                                        KnownCondition::<Next>::exact((*cas).value),
                                    );
                                    break;
                                }
                            }
                        }
                    }
                }
            }
            reverse_iterator::<*mut *mut Block>::inc(&raw mut begin);
        }
    }

    /// Checks that {idx} only depends on only on Constants or on Phi whose input
    /// from the current block is a Constant, and on a least one Phi (whose input
    /// from the current block is a Constant). If it is the case and {idx} is used
    /// in a Branch, then the Branch's block could be cloned in the current block,
    /// and {idx} could then be constant-folded away such that the Branch becomes a
    /// Goto.
    #[inline]
    pub unsafe fn can_be_constant_folded<T: Copy>(
        this: *mut Self,
        idx: OpIndex,
        cond_input_block: *const Block,
        has_phi: bool,
        depth: i32,
    ) -> bool
    where
        T: InputGraph + CurrentBlock,
    {
        // We limit the depth of the search to {MAX_DEPTH} in order to avoid
        // potentially visiting a lot of nodes.
        if depth > MAX_DEPTH {
            return false;
        }
        let op = Graph::get(<T as InputGraph>::input_graph(Self::asm::<T>(this)), idx);
        if !Block::contains(cond_input_block, idx) {
            // If we reach a ConstantOp without having gone through a Phi, then the
            // condition can be constant-folded without performing block cloning.
            return has_phi && Operation::is::<{ OPERATION_T_OPCODE as u8 }>(op);
        }
        if Operation::is::<{ OperationT::<PhiOp>::OPCODE as u8 }>(op) {
            let curr_block_pred_idx = Block::get_predecessor_index(
                cond_input_block,
                Block::origin_for_block_end(<T as CurrentBlock>::current_block(Self::asm::<T>(this))),
            );
            // There is no need to increment {depth} on this recursive call, because
            // it will anyways exit early because {idx} won't be in
            // {cond_input_block}.
            return Self::can_be_constant_folded::<T>(
                this,
                Operation::input(op, curr_block_pred_idx as usize),
                cond_input_block,
                /* has_phi */ true,
                depth,
            );
        } else if Operation::is::<{ OPERATION_T_OPCODE as u8 }>(op) {
            return true;
        } else if (*op).input_count == 0 {
            // Any operation that has no input but is not a ConstantOp probably won't
            // be able to be constant-folded away (eg, LoadRootRegister).
            return false;
        } else if !OpEffects::can_be_constant_folded(&Operation::effects(op)) {
            // Operations with side-effects won't be able to be constant-folded.
            return false;
        }
        for i in 0..(*op).input_count as i32 {
            if !Self::can_be_constant_folded::<T>(
                this,
                Operation::input(op, i as usize),
                cond_input_block,
                has_phi,
                depth + 1,
            ) {
                return false;
            }
        }
        has_phi
    }

    #[inline]
    pub unsafe fn contains_only_phis_and_goto<T: Copy>(this: *mut Self, block: *const Block) -> bool
    where
        T: InputGraph,
    {
        let range = iterate_without_last::<OperationIterator<*const Graph>>(&Graph::operations(
            <T as InputGraph>::input_graph(Self::asm::<T>(this)),
            block,
        ));
        let mut begin = iterator_range::<OperationIterator<*const Graph>>::begin_2(&raw const range);
        let end = iterator_range::<OperationIterator<*const Graph>>::end_2(&raw const range);
        while begin.ne(end) {
            let op = OperationIterator::<*const Graph>::deref(&raw mut begin);
            if !Operation::is::<{ OperationT::<PhiOp>::OPCODE as u8 }>(op) {
                return false;
            }
            OperationIterator::<*const Graph>::inc(&raw mut begin);
        }
        true
    }

    #[inline]
    pub unsafe fn get_exact(this: *mut Self, index: OpIndex) -> optional<i32> {
        let mut cond_value = LayeredHashMap::<KnownCondition<Next>>::get(
            &raw mut (*this).known_conditions,
            V::<Word32>::from_op_index(index),
        );
        if cond_value.base.base.base.base.base.has_value()
            && (*optional::<KnownCondition<Next>>::arrow_mut_2(&raw mut cond_value)).is_exact()
        {
            return optional::from_v((*optional::<KnownCondition<Next>>::arrow_mut_2(&raw mut cond_value)).value());
        }
        optional::<i32>::from_nullopt_t_nullopt_t(NULLOPT)
    }
}

impl<Next: Copy, T: Copy, U: Copy, V: Copy, W: Copy> Construct<T, U, V, W, (), (), (), (), (), ()>
    for BranchEliminationReducer<Next>
where
    Next: Construct<W, V, (), (), (), (), (), (), (), ()>,
    T: PhaseZone + InputGraph,
{
    #[inline(always)]
    unsafe fn construct(this: *mut Self) { BranchEliminationReducer::<Next>::construct::<T, U, V, W>(this) }
}

impl<Next: Copy> Destroy for BranchEliminationReducer<Next>
where
    Next: Destroy,
{
    #[inline(always)]
    unsafe fn destroy(this: *mut Self) { BranchEliminationReducer::<Next>::destroy(this) }
}

#[repr(u8)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum KnownConditionType {
    Invalid,
    AnyNonZero,
    Exact,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct KnownCondition<Next> {
    pub type_: KnownConditionType,
    /// Only set if {type} is Exact.
    pub value: i32,
    pub _of: std::marker::PhantomData<Next>,
}

impl<Next: Copy> KnownCondition<Next> {
    /// TODO(dmercadier): remove this constructor once we've moved to using a
    /// SnapshotTable instead of a LayeredHashMap.
    #[inline]
    pub unsafe fn new() -> Self { Self { type_: KnownConditionType::Invalid, value: 0, _of: std::marker::PhantomData } }

    #[inline]
    pub unsafe fn non_zero() -> Self { Self::with_type(KnownConditionType::AnyNonZero) }

    #[inline]
    pub unsafe fn zero() -> Self { Self::exact(0) }

    #[inline]
    pub unsafe fn exact(value: i32) -> Self { Self::with_type_and_value(KnownConditionType::Exact, value) }

    #[inline]
    pub unsafe fn is_exact(self) -> bool { matches!(self.type_, KnownConditionType::Exact) }

    #[inline]
    pub unsafe fn is_zero(self) -> bool {
        match self.type_ {
            KnownConditionType::Exact => self.value() == 0,
            KnownConditionType::AnyNonZero => false,
            KnownConditionType::Invalid => unreachable!(),
        }
    }

    #[inline]
    pub unsafe fn is_non_zero(self) -> bool { !self.is_zero() }

    #[inline]
    pub unsafe fn value(self) -> i32 { self.value }

    #[inline]
    pub unsafe fn with_type_and_value(type_: KnownConditionType, value: i32) -> Self {
        Self { type_, value, _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn with_type(type_: KnownConditionType) -> Self {
        Self { type_, value: 0, _of: std::marker::PhantomData }
    }
}

impl
    BranchEliminationReducer<
        EmitProjectionReducer<
            ValueNumberingReducer<AssemblerOpInterfaceLoopStackCheckElisionReducerLateLoadEliminationReducer>,
        >,
    >
{
    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn reduce_switch(
        this: *mut Self,
        input: V<Word32>,
        cases: Vector<SwitchOpCase>,
        default_case: *mut Block,
        default_hint: BranchHint,
    ) -> V<None_> {
        'no_change: {
            if should_skip_optimization_step() {
                break 'no_change;
            }
            let mut cond_value = Self::get_exact(this, input.base);
            if cond_value.to_bool() {
                // We already know the value of {cond}. We thus remove this switch and
                // just Goto to the right destination.
                for cas in rt::each(cases.begin(), cases.end()) {
                    if (*cas).value == *optional::<i32>::deref_mut(&raw mut cond_value) {
                        AssemblerOpInterfaceLoopStackCheckElisionReducerLateLoadEliminationReducer::goto_3::<
                            LoopStackCheckElisionReducerReducerBase,
                            BranchEliminationReducer<
                                EmitProjectionReducer<
                                    ValueNumberingReducer<
                                        AssemblerOpInterfaceLoopStackCheckElisionReducerLateLoadEliminationReducer,
                                    >,
                                >,
                            >,
                            (),
                            (),
                            (),
                            (),
                        >(
                            rt::base_after::<AssemblerData, _, _>(Self::asm::<
                                AssemblerLoopStackCheckElisionReducerLateLoadEliminationReducer,
                            >(this)),
                            (*cas).destination,
                        );
                        return V::invalid();
                    }
                }
                // No case matched the current value of the input, which means that we'll
                // end up in the default case.
                AssemblerOpInterfaceLoopStackCheckElisionReducerLateLoadEliminationReducer::goto_3::<
                    LoopStackCheckElisionReducerReducerBase,
                    BranchEliminationReducer<
                        EmitProjectionReducer<
                            ValueNumberingReducer<
                                AssemblerOpInterfaceLoopStackCheckElisionReducerLateLoadEliminationReducer,
                            >,
                        >,
                    >,
                    (),
                    (),
                    (),
                    (),
                >(
                    rt::base_after::<AssemblerData, _, _>(Self::asm::<
                        AssemblerLoopStackCheckElisionReducerLateLoadEliminationReducer,
                    >(this)),
                    default_case,
                );
                return V::invalid();
            }
            // We can't optimize this branch.
        }
        V::from_op_index(UniformReducerAdapter::<
            ValueNumberingReducer<AssemblerOpInterfaceLoopStackCheckElisionReducerLateLoadEliminationReducer>,
        >::reduce_switch::<
            V<Word32>,
            EmitProjectionReducer<
                ValueNumberingReducer<AssemblerOpInterfaceLoopStackCheckElisionReducerLateLoadEliminationReducer>,
            >,
            GraphEmitter<StackBottom<AssemblerLoopStackCheckElisionReducerLateLoadEliminationReducer, List1_2>>,
            AssemblerLoopStackCheckElisionReducerLateLoadEliminationReducer,
        >(
            this as *mut UniformReducerAdapter<
                ValueNumberingReducer<AssemblerOpInterfaceLoopStackCheckElisionReducerLateLoadEliminationReducer>,
            >,
            input,
            cases,
            default_case,
            default_hint,
        ))
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn reduce_branch(
        this: *mut Self,
        cond: V<Word32>,
        if_true: *mut Block,
        if_false: *mut Block,
        hint: BranchHint,
    ) -> V<None_> {
        'no_change: {
            if should_skip_optimization_step() {
                break 'no_change;
            }
            let if_true_origin = GraphVisitor::<LoopStackCheckElisionReducerReducerBase>::origin_for_block_start(
                (Self::asm::<AssemblerLoopStackCheckElisionReducerLateLoadEliminationReducer>(this) as *const u8)
                    .add(size_of::<AssemblerData>())
                    as *const GraphVisitor<LoopStackCheckElisionReducerReducerBase>,
                if_true,
            );
            if !if_true_origin.is_null() {
                let if_false_origin = GraphVisitor::<LoopStackCheckElisionReducerReducerBase>::origin_for_block_start(
                    (Self::asm::<AssemblerLoopStackCheckElisionReducerLateLoadEliminationReducer>(this) as *const u8)
                        .add(size_of::<AssemblerData>())
                        as *const GraphVisitor<LoopStackCheckElisionReducerReducerBase>,
                    if_false,
                );
                if !if_false_origin.is_null() {
                    let first_op_true = Block::first_operation(
                        if_true_origin,
                        AssemblerLoopStackCheckElisionReducerLateLoadEliminationReducer::input_graph(Self::asm::<
                            AssemblerLoopStackCheckElisionReducerLateLoadEliminationReducer,
                        >(
                            this
                        )),
                    );
                    let first_op_false = Block::first_operation(
                        if_false_origin,
                        AssemblerLoopStackCheckElisionReducerLateLoadEliminationReducer::input_graph(Self::asm::<
                            AssemblerLoopStackCheckElisionReducerLateLoadEliminationReducer,
                        >(
                            this
                        )),
                    );
                    let true_goto =
                        Operation::try_cast::<GotoOp, { OperationT::<GotoOp>::OPCODE as u8 }>(first_op_true);
                    let false_goto =
                        Operation::try_cast::<GotoOp, { OperationT::<GotoOp>::OPCODE as u8 }>(first_op_false);
                    // We apply the fourth optimization, replacing empty braches with a
                    // Goto to their destination (if it's the same block).
                    if !true_goto.is_null()
                        && !false_goto.is_null()
                        && (*true_goto).destination == (*false_goto).destination
                    {
                        let merge_block = (*true_goto).destination;
                        if !Block::has_phis(
                            merge_block,
                            AssemblerLoopStackCheckElisionReducerLateLoadEliminationReducer::input_graph(Self::asm::<
                                AssemblerLoopStackCheckElisionReducerLateLoadEliminationReducer,
                            >(
                                this
                            )),
                        ) {
                            // Using `ReduceInputGraphGoto()` here enables more optimizations.
                            AssemblerOpInterfaceLoopStackCheckElisionReducerLateLoadEliminationReducer::goto_3::<
                                LoopStackCheckElisionReducerReducerBase,
                                BranchEliminationReducer<
                                    EmitProjectionReducer<
                                        ValueNumberingReducer<
                                            AssemblerOpInterfaceLoopStackCheckElisionReducerLateLoadEliminationReducer,
                                        >,
                                    >,
                                >,
                                (),
                                (),
                                (),
                                (),
                            >(
                                rt::base_after::<AssemblerData, _, _>(Self::asm::<
                                    AssemblerLoopStackCheckElisionReducerLateLoadEliminationReducer,
                                >(this)),
                                GraphVisitor::<LoopStackCheckElisionReducerReducerBase>::map_to_new_graph(
                                    (Self::asm::<AssemblerLoopStackCheckElisionReducerLateLoadEliminationReducer>(this)
                                        as *const u8)
                                        .add(size_of::<AssemblerData>())
                                        as *const GraphVisitor<LoopStackCheckElisionReducerReducerBase>,
                                    merge_block,
                                ),
                            );
                            return V::invalid();
                        }
                    }
                }
            }
            let mut cond_value = LayeredHashMap::<
                KnownCondition<
                    EmitProjectionReducer<
                        ValueNumberingReducer<
                            AssemblerOpInterfaceLoopStackCheckElisionReducerLateLoadEliminationReducer,
                        >,
                    >,
                >,
            >::get(&raw mut (*this).known_conditions, cond);
            if cond_value.to_bool() {
                // We already know the value of {cond}. We thus remove the branch (this is
                // the "first" optimization in the documentation at the top of this
                // module).
                AssemblerOpInterfaceLoopStackCheckElisionReducerLateLoadEliminationReducer::goto_3::<
                    LoopStackCheckElisionReducerReducerBase,
                    BranchEliminationReducer<
                        EmitProjectionReducer<
                            ValueNumberingReducer<
                                AssemblerOpInterfaceLoopStackCheckElisionReducerLateLoadEliminationReducer,
                            >,
                        >,
                    >,
                    (),
                    (),
                    (),
                    (),
                >(
                    rt::base_after::<AssemblerData, _, _>(Self::asm::<
                        AssemblerLoopStackCheckElisionReducerLateLoadEliminationReducer,
                    >(this)),
                    if (*optional::<
                        KnownCondition<
                            EmitProjectionReducer<
                                ValueNumberingReducer<
                                    AssemblerOpInterfaceLoopStackCheckElisionReducerLateLoadEliminationReducer,
                                >,
                            >,
                        >,
                    >::arrow_mut_2(&raw mut cond_value))
                    .is_zero()
                    {
                        if_false
                    } else {
                        if_true
                    },
                );
                return V::invalid();
            }
            // We can't optimize this branch.
        }
        V::from_op_index(UniformReducerAdapter::<
            ValueNumberingReducer<AssemblerOpInterfaceLoopStackCheckElisionReducerLateLoadEliminationReducer>,
        >::reduce_branch::<
            V<Word32>,
            EmitProjectionReducer<
                ValueNumberingReducer<AssemblerOpInterfaceLoopStackCheckElisionReducerLateLoadEliminationReducer>,
            >,
            GraphEmitter<StackBottom<AssemblerLoopStackCheckElisionReducerLateLoadEliminationReducer, List1_2>>,
            AssemblerLoopStackCheckElisionReducerLateLoadEliminationReducer,
        >(
            this as *mut UniformReducerAdapter<
                ValueNumberingReducer<AssemblerOpInterfaceLoopStackCheckElisionReducerLateLoadEliminationReducer>,
            >,
            cond,
            if_true,
            if_false,
            hint,
        ))
    }

    #[inline]
    pub unsafe fn reduce_select(
        this: *mut Self,
        cond: V<Word32>,
        vtrue: V<Any>,
        vfalse: V<Any>,
        rep: RegisterRepresentation,
        hint: BranchHint,
        implem: SelectOpImplementation,
    ) -> V<Any> {
        'no_change: {
            if should_skip_optimization_step() {
                break 'no_change;
            }
            let mut cond_value = LayeredHashMap::<
                KnownCondition<
                    EmitProjectionReducer<
                        ValueNumberingReducer<
                            AssemblerOpInterfaceLoopStackCheckElisionReducerLateLoadEliminationReducer,
                        >,
                    >,
                >,
            >::get(&raw mut (*this).known_conditions, cond);
            if cond_value.to_bool() {
                if (*optional::<
                    KnownCondition<
                        EmitProjectionReducer<
                            ValueNumberingReducer<
                                AssemblerOpInterfaceLoopStackCheckElisionReducerLateLoadEliminationReducer,
                            >,
                        >,
                    >,
                >::arrow_mut_2(&raw mut cond_value))
                .is_zero()
                {
                    return vfalse;
                } else {
                    return vtrue;
                }
            }
        }
        V::from_op_index(UniformReducerAdapter::<
            ValueNumberingReducer<AssemblerOpInterfaceLoopStackCheckElisionReducerLateLoadEliminationReducer>,
        >::reduce_select::<
            V<Word32>,
            V<Any>,
            V<Any>,
            EmitProjectionReducer<
                ValueNumberingReducer<AssemblerOpInterfaceLoopStackCheckElisionReducerLateLoadEliminationReducer>,
            >,
            AssemblerLoopStackCheckElisionReducerLateLoadEliminationReducer,
            GraphEmitter<StackBottom<AssemblerLoopStackCheckElisionReducerLateLoadEliminationReducer, List1_2>>,
            ReducerBase<
                GraphEmitter<StackBottom<AssemblerLoopStackCheckElisionReducerLateLoadEliminationReducer, List1_2>>,
            >,
            GraphEmitter<StackBottom<AssemblerLoopStackCheckElisionReducerLateLoadEliminationReducer, List1_2>>,
            (),
            GraphEmitter<StackBottom<AssemblerLoopStackCheckElisionReducerLateLoadEliminationReducer, List1_2>>,
            ReducerBase<
                GraphEmitter<StackBottom<AssemblerLoopStackCheckElisionReducerLateLoadEliminationReducer, List1_2>>,
            >,
            (),
        >(
            this as *mut UniformReducerAdapter<
                ValueNumberingReducer<AssemblerOpInterfaceLoopStackCheckElisionReducerLateLoadEliminationReducer>,
            >,
            cond,
            vtrue,
            vfalse,
            rep,
            hint,
            implem,
        ))
    }

    #[inline]
    pub unsafe fn reduce_goto(this: *mut Self, destination: *mut Block, is_backedge: bool) -> V<None_> {
        'no_change: {
            if should_skip_optimization_step() {
                break 'no_change;
            }
            let destination_origin = GraphVisitor::<LoopStackCheckElisionReducerReducerBase>::origin_for_block_start(
                (Self::asm::<AssemblerLoopStackCheckElisionReducerLateLoadEliminationReducer>(this) as *const u8)
                    .add(size_of::<AssemblerData>())
                    as *const GraphVisitor<LoopStackCheckElisionReducerReducerBase>,
                destination,
            );
            if destination_origin.is_null() || !Block::is_merge(destination_origin) {
                break 'no_change;
            }
            // Maximum size up to which we allow cloning a block. Cloning too large
            // blocks will lead to increasing the size of the graph too much, which will
            // lead to slower compile time, and larger generated code.
            // TODO(dmercadier): we might want to exclude Phis from this, since they are
            // typically removed when we clone a block. However, computing the number of
            // operations in a block excluding Phis is more costly (because we'd have to
            // iterate all of the operations one by one).
            // TODO(dmercadier): this "13" was selected fairly arbitrarily (= it sounded
            // reasonable). It could be useful to run a few benchmarks to see if we can
            // find a more optimal number.
            let last_op = Block::last_operation(
                destination_origin,
                AssemblerLoopStackCheckElisionReducerLateLoadEliminationReducer::input_graph(Self::asm::<
                    AssemblerLoopStackCheckElisionReducerLateLoadEliminationReducer,
                >(this)),
            );
            if Block::op_count_upper_bound(destination_origin) > MAX_OP_COUNT_FOR_CLONING {
                break 'no_change;
            }
            if !VariableReducer::<LoopStackCheckElisionReducerReducerBase>::can_create_n_variables::<
                AssemblerLoopStackCheckElisionReducerLateLoadEliminationReducer,
            >(
                rt::base_after::<AssemblerData, _, _>(Self::asm::<
                    AssemblerLoopStackCheckElisionReducerLateLoadEliminationReducer,
                >(this)),
                Block::op_count_upper_bound(destination_origin) as usize,
            ) {
                break 'no_change;
            }
            if PipelineData::is_wasm(AssemblerLoopStackCheckElisionReducerLateLoadEliminationReducer::data(
                Self::asm::<AssemblerLoopStackCheckElisionReducerLateLoadEliminationReducer>(this),
            )) {
                // Wasm cannot handle it if too many deoptimization exits are created
                // (TooManyDeoptimizationBailouts in the CodeGenerator). In Wasm,
                // DeoptimizeIfOps are rare and cloning them is probably not worth the
                // metadata overhead.
                let range = Graph::operations(
                    AssemblerLoopStackCheckElisionReducerLateLoadEliminationReducer::input_graph(Self::asm::<
                        AssemblerLoopStackCheckElisionReducerLateLoadEliminationReducer,
                    >(
                        this
                    )),
                    destination_origin,
                );
                let mut begin = iterator_range::<OperationIterator<*const Graph>>::begin_2(&raw const range);
                let end = iterator_range::<OperationIterator<*const Graph>>::end_2(&raw const range);
                while begin.ne(end) {
                    let op = OperationIterator::<*const Graph>::deref(&raw mut begin);
                    if Operation::is::<{ OperationT::<DeoptimizeIfOp>::OPCODE as u8 }>(op) {
                        break 'no_change;
                    }
                    OperationIterator::<*const Graph>::inc(&raw mut begin);
                }
            }
            let branch = Operation::try_cast::<BranchOp, { OperationT::<BranchOp>::OPCODE as u8 }>(last_op);
            if !branch.is_null() {
                let condition = GraphVisitor::<LoopStackCheckElisionReducerReducerBase>::map_to_new_graph_v::<
                    Word32,
                    true,
                    AssemblerLoopStackCheckElisionReducerLateLoadEliminationReducer,
                >(
                    rt::base_after::<AssemblerData, _, _>(Self::asm::<
                        AssemblerLoopStackCheckElisionReducerLateLoadEliminationReducer,
                    >(this)),
                    BranchOp::condition(branch),
                    -1,
                );
                if condition.base.valid() {
                    if !LayeredHashMap::<
                        KnownCondition<
                            EmitProjectionReducer<
                                ValueNumberingReducer<
                                    AssemblerOpInterfaceLoopStackCheckElisionReducerLateLoadEliminationReducer,
                                >,
                            >,
                        >,
                    >::contains(&raw mut (*this).known_conditions, condition)
                    {
                        // We've already visited the subsequent block's Branch condition, but
                        // we don't know its value right now.
                        break 'no_change;
                    }
                    // The next block {new_dst} is a Merge, and ends with a Branch whose
                    // condition is already known. As per the 2nd optimization, we'll
                    // process {new_dst} right away, and we'll end it with a Goto instead of
                    // its current Branch.
                    GraphVisitor::<LoopStackCheckElisionReducerReducerBase>::clone_block_and_goto::<
                        AssemblerLoopStackCheckElisionReducerLateLoadEliminationReducer,
                        List1_2,
                    >(
                        rt::base_after::<AssemblerData, _, _>(Self::asm::<
                            AssemblerLoopStackCheckElisionReducerLateLoadEliminationReducer,
                        >(this)),
                        destination_origin,
                    );
                    return V::new();
                } else {
                    // Optimization 2bis:
                    // {condition} hasn't been visited yet, and thus it doesn't have a
                    // mapping to the new graph. However, if it's the result of a Phi whose
                    // input is coming from the current block, then it still makes sense to
                    // inline {destination_origin}: the condition will then be known.
                    if Block::contains(destination_origin, BranchOp::condition(branch).base) {
                        if Operation::is::<{ OperationT::<PhiOp>::OPCODE as u8 }>(Graph::get(
                            AssemblerLoopStackCheckElisionReducerLateLoadEliminationReducer::input_graph(Self::asm::<
                                AssemblerLoopStackCheckElisionReducerLateLoadEliminationReducer,
                            >(
                                this
                            )),
                            BranchOp::condition(branch).base,
                        )) {
                            GraphVisitor::<LoopStackCheckElisionReducerReducerBase>::clone_block_and_goto::<
                                AssemblerLoopStackCheckElisionReducerLateLoadEliminationReducer,
                                List1_2,
                            >(
                                rt::base_after::<AssemblerData, _, _>(Self::asm::<
                                    AssemblerLoopStackCheckElisionReducerLateLoadEliminationReducer,
                                >(this)),
                                destination_origin,
                            );
                            return V::new();
                        } else if Self::can_be_constant_folded::<
                            AssemblerLoopStackCheckElisionReducerLateLoadEliminationReducer,
                        >(
                            this, BranchOp::condition(branch).base, destination_origin, false, 0
                        ) {
                            // If the {cond} only uses constant Phis that come from the current
                            // block, it's probably worth it to clone the block in order to
                            // constant-fold away the Branch.
                            GraphVisitor::<LoopStackCheckElisionReducerReducerBase>::clone_block_and_goto::<
                                AssemblerLoopStackCheckElisionReducerLateLoadEliminationReducer,
                                List1_2,
                            >(
                                rt::base_after::<AssemblerData, _, _>(Self::asm::<
                                    AssemblerLoopStackCheckElisionReducerLateLoadEliminationReducer,
                                >(this)),
                                destination_origin,
                            );
                            return V::new();
                        } else {
                            break 'no_change;
                        }
                    }
                }
            } else if Operation::is::<{ OperationT::<ReturnOp>::OPCODE as u8 }>(last_op) {
                // In case of the following pattern, the `Goto` is most likely going to be
                // folded into a jump table, so duplicating Block 5 will only increase the
                // amount of different targets within the jump table.
                //
                // Block 1:
                // [...]
                // SwitchOp()[2, 3, 4]
                //
                // Block 2:    Block 3:    Block 4:
                // Goto  5     Goto  5     Goto  6
                //
                // Block 5:                Block 6:
                // [...]                   [...]
                // ReturnOp
                if Block::predecessor_count(
                    AssemblerLoopStackCheckElisionReducerLateLoadEliminationReducer::current_block(Self::asm::<
                        AssemblerLoopStackCheckElisionReducerLateLoadEliminationReducer,
                    >(
                        this
                    )),
                ) == 1
                    && Block::begin(AssemblerLoopStackCheckElisionReducerLateLoadEliminationReducer::current_block(
                        Self::asm::<AssemblerLoopStackCheckElisionReducerLateLoadEliminationReducer>(this),
                    ))
                    .eq(Graph::next_operation_index(
                        AssemblerLoopStackCheckElisionReducerLateLoadEliminationReducer::output_graph(Self::asm::<
                            AssemblerLoopStackCheckElisionReducerLateLoadEliminationReducer,
                        >(
                            this
                        )),
                    ))
                {
                    let prev_block =
                        Block::last_predecessor(
                            AssemblerLoopStackCheckElisionReducerLateLoadEliminationReducer::current_block(
                                Self::asm::<AssemblerLoopStackCheckElisionReducerLateLoadEliminationReducer>(this),
                            ),
                        ) as *const Block;
                    if Operation::is::<{ OperationT::<SwitchOp>::OPCODE as u8 }>(Block::last_operation_mut(
                        prev_block,
                        AssemblerLoopStackCheckElisionReducerLateLoadEliminationReducer::output_graph(Self::asm::<
                            AssemblerLoopStackCheckElisionReducerLateLoadEliminationReducer,
                        >(
                            this
                        )),
                    )) {
                        break 'no_change;
                    }
                }
                // The destination block in the old graph ends with a Return
                // and the old destination is a merge block, so we can directly
                // inline the destination block in place of the Goto.
                GraphVisitor::<LoopStackCheckElisionReducerReducerBase>::clone_and_inline_block::<
                    AssemblerLoopStackCheckElisionReducerLateLoadEliminationReducer,
                    AssemblerLoopStackCheckElisionReducerLateLoadEliminationReducer,
                    List1_2,
                >(
                    rt::base_after::<AssemblerData, _, _>(Self::asm::<
                        AssemblerLoopStackCheckElisionReducerLateLoadEliminationReducer,
                    >(this)),
                    destination_origin,
                );
                return V::new();
            } else {
                let goto_op = Operation::try_cast::<GotoOp, { OperationT::<GotoOp>::OPCODE as u8 }>(last_op);
                if !goto_op.is_null() {
                    if Block::is_merge((*goto_op).destination)
                        && Block::predecessor_count((*goto_op).destination) > 1
                        && Self::contains_only_phis_and_goto::<
                            AssemblerLoopStackCheckElisionReducerLateLoadEliminationReducer,
                        >(this, destination_origin)
                    {
                        // The destination block in the old graph is a merge block that only
                        // merges Phis and immediately jumps to another merge block, so we can
                        // inline it into the current block and jump directly to the outer merge
                        // block.
                        GraphVisitor::<LoopStackCheckElisionReducerReducerBase>::clone_and_inline_block::<
                            AssemblerLoopStackCheckElisionReducerLateLoadEliminationReducer,
                            AssemblerLoopStackCheckElisionReducerLateLoadEliminationReducer,
                            List1_2,
                        >(
                            rt::base_after::<AssemblerData, _, _>(Self::asm::<
                                AssemblerLoopStackCheckElisionReducerLateLoadEliminationReducer,
                            >(this)),
                            destination_origin,
                        );
                        return V::new();
                    }
                }
            }
        }
        V::from_op_index(UniformReducerAdapter::<
            ValueNumberingReducer<AssemblerOpInterfaceLoopStackCheckElisionReducerLateLoadEliminationReducer>,
        >::reduce_goto::<
            EmitProjectionReducer<
                ValueNumberingReducer<AssemblerOpInterfaceLoopStackCheckElisionReducerLateLoadEliminationReducer>,
            >,
            GraphEmitter<StackBottom<AssemblerLoopStackCheckElisionReducerLateLoadEliminationReducer, List1_2>>,
            AssemblerLoopStackCheckElisionReducerLateLoadEliminationReducer,
        >(
            this as *mut UniformReducerAdapter<
                ValueNumberingReducer<AssemblerOpInterfaceLoopStackCheckElisionReducerLateLoadEliminationReducer>,
            >,
            destination,
            is_backedge,
        ))
    }

    #[inline]
    pub unsafe fn reduce_deoptimize_if(
        this: *mut Self,
        condition: V<Word32>,
        frame_state: V<EagerFrameState>,
        negated: bool,
        parameters: *const DeoptimizeParameters,
    ) -> V<None_> {
        'no_change: {
            if should_skip_optimization_step() {
                break 'no_change;
            }
            let mut condition_value = LayeredHashMap::<
                KnownCondition<
                    EmitProjectionReducer<
                        ValueNumberingReducer<
                            AssemblerOpInterfaceLoopStackCheckElisionReducerLateLoadEliminationReducer,
                        >,
                    >,
                >,
            >::get(&raw mut (*this).known_conditions, condition);
            if !condition_value.base.base.base.base.base.has_value() {
                LayeredHashMap::<
                    KnownCondition<
                        EmitProjectionReducer<
                            ValueNumberingReducer<
                                AssemblerOpInterfaceLoopStackCheckElisionReducerLateLoadEliminationReducer,
                            >,
                        >,
                    >,
                >::insert_new_key(
                    &raw mut (*this).known_conditions,
                    condition,
                    if negated {
                        KnownCondition::<
                            EmitProjectionReducer<
                                ValueNumberingReducer<
                                    AssemblerOpInterfaceLoopStackCheckElisionReducerLateLoadEliminationReducer,
                                >,
                            >,
                        >::non_zero()
                    } else {
                        KnownCondition::<
                            EmitProjectionReducer<
                                ValueNumberingReducer<
                                    AssemblerOpInterfaceLoopStackCheckElisionReducerLateLoadEliminationReducer,
                                >,
                            >,
                        >::zero()
                    },
                );
                break 'no_change;
            }
            if ((*optional::<
                KnownCondition<
                    EmitProjectionReducer<
                        ValueNumberingReducer<
                            AssemblerOpInterfaceLoopStackCheckElisionReducerLateLoadEliminationReducer,
                        >,
                    >,
                >,
            >::arrow_mut_2(&raw mut condition_value))
            .is_non_zero()
                && !negated)
                || ((*optional::<
                    KnownCondition<
                        EmitProjectionReducer<
                            ValueNumberingReducer<
                                AssemblerOpInterfaceLoopStackCheckElisionReducerLateLoadEliminationReducer,
                            >,
                        >,
                    >,
                >::arrow_mut_2(&raw mut condition_value))
                .is_zero()
                    && negated)
            {
                // The condition is true, so we always deoptimize.
                return V::from_op_index(UniformReducerAdapter::<
                    ValueNumberingReducer<AssemblerOpInterfaceLoopStackCheckElisionReducerLateLoadEliminationReducer>,
                >::reduce_deoptimize::<
                    V<EagerFrameState>,
                    EmitProjectionReducer<
                        ValueNumberingReducer<
                            AssemblerOpInterfaceLoopStackCheckElisionReducerLateLoadEliminationReducer,
                        >,
                    >,
                    AssemblerLoopStackCheckElisionReducerLateLoadEliminationReducer,
                    GraphEmitter<StackBottom<AssemblerLoopStackCheckElisionReducerLateLoadEliminationReducer, List1_2>>,
                    GraphEmitter<StackBottom<AssemblerLoopStackCheckElisionReducerLateLoadEliminationReducer, List1_2>>,
                    (),
                    (),
                >(
                    this as *mut UniformReducerAdapter<
                        ValueNumberingReducer<
                            AssemblerOpInterfaceLoopStackCheckElisionReducerLateLoadEliminationReducer,
                        >,
                    >,
                    frame_state,
                    parameters,
                ));
            } else {
                // The condition is false, so we never deoptimize.
                return V::invalid();
            }
        }
        V::from_op_index(UniformReducerAdapter::<
            ValueNumberingReducer<AssemblerOpInterfaceLoopStackCheckElisionReducerLateLoadEliminationReducer>,
        >::reduce_deoptimize_if::<
            V<Word32>,
            V<EagerFrameState>,
            EmitProjectionReducer<
                ValueNumberingReducer<AssemblerOpInterfaceLoopStackCheckElisionReducerLateLoadEliminationReducer>,
            >,
            AssemblerLoopStackCheckElisionReducerLateLoadEliminationReducer,
            GraphEmitter<StackBottom<AssemblerLoopStackCheckElisionReducerLateLoadEliminationReducer, List1_2>>,
            ReducerBase<
                GraphEmitter<StackBottom<AssemblerLoopStackCheckElisionReducerLateLoadEliminationReducer, List1_2>>,
            >,
            ReducerBase<
                GraphEmitter<StackBottom<AssemblerLoopStackCheckElisionReducerLateLoadEliminationReducer, List1_2>>,
            >,
            GraphEmitter<StackBottom<AssemblerLoopStackCheckElisionReducerLateLoadEliminationReducer, List1_2>>,
            (),
            (),
        >(
            this as *mut UniformReducerAdapter<
                ValueNumberingReducer<AssemblerOpInterfaceLoopStackCheckElisionReducerLateLoadEliminationReducer>,
            >,
            condition,
            frame_state,
            negated,
            parameters,
        ))
    }

    #[inline]
    pub unsafe fn reduce_trap_if(
        this: *mut Self,
        condition: V<Word32>,
        frame_state: OptionalV<EagerFrameState>,
        negated: bool,
        trap_id: TrapId,
    ) -> V<None_> {
        'no_change: {
            if should_skip_optimization_step() {
                break 'no_change;
            }
            let mut condition_value = LayeredHashMap::<
                KnownCondition<
                    EmitProjectionReducer<
                        ValueNumberingReducer<
                            AssemblerOpInterfaceLoopStackCheckElisionReducerLateLoadEliminationReducer,
                        >,
                    >,
                >,
            >::get(&raw mut (*this).known_conditions, condition);
            if !condition_value.base.base.base.base.base.has_value() {
                LayeredHashMap::<
                    KnownCondition<
                        EmitProjectionReducer<
                            ValueNumberingReducer<
                                AssemblerOpInterfaceLoopStackCheckElisionReducerLateLoadEliminationReducer,
                            >,
                        >,
                    >,
                >::insert_new_key(
                    &raw mut (*this).known_conditions,
                    condition,
                    if negated {
                        KnownCondition::<
                            EmitProjectionReducer<
                                ValueNumberingReducer<
                                    AssemblerOpInterfaceLoopStackCheckElisionReducerLateLoadEliminationReducer,
                                >,
                            >,
                        >::non_zero()
                    } else {
                        KnownCondition::<
                            EmitProjectionReducer<
                                ValueNumberingReducer<
                                    AssemblerOpInterfaceLoopStackCheckElisionReducerLateLoadEliminationReducer,
                                >,
                            >,
                        >::zero()
                    },
                );
                break 'no_change;
            }
            if (*AssemblerOpInterfaceLoopStackCheckElisionReducerLateLoadEliminationReducer::matcher(
                (Self::asm::<AssemblerLoopStackCheckElisionReducerLateLoadEliminationReducer>(this) as *const u8)
                    .add(size_of::<AssemblerData>())
                    as *const AssemblerOpInterfaceLoopStackCheckElisionReducerLateLoadEliminationReducer,
            ))
            .is::<{ OPERATION_T_OPCODE as u8 }>(V::<AnyOrNone>::from_v::<Word32>(condition))
            {
                break 'no_change;
            }
            let static_condition =
                AssemblerOpInterfaceLoopStackCheckElisionReducerLateLoadEliminationReducer::word32_constant_i32_3(
                    rt::base_after::<AssemblerData, _, _>(Self::asm::<
                        AssemblerLoopStackCheckElisionReducerLateLoadEliminationReducer,
                    >(this)),
                    if (*optional::<
                        KnownCondition<
                            EmitProjectionReducer<
                                ValueNumberingReducer<
                                    AssemblerOpInterfaceLoopStackCheckElisionReducerLateLoadEliminationReducer,
                                >,
                            >,
                        >,
                    >::arrow_mut_2(&raw mut condition_value))
                    .is_zero()
                    {
                        0
                    } else {
                        1
                    },
                );
            if negated {
                AssemblerOpInterfaceLoopStackCheckElisionReducerLateLoadEliminationReducer::trap_if_not_eager_frame_state(rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerLoopStackCheckElisionReducerLateLoadEliminationReducer>(this)), ConstOrV::<Word32, u32>::from_v(static_condition), frame_state, trap_id);
            } else {
                AssemblerOpInterfaceLoopStackCheckElisionReducerLateLoadEliminationReducer::trap_if_eager_frame_state(
                    rt::base_after::<AssemblerData, _, _>(Self::asm::<
                        AssemblerLoopStackCheckElisionReducerLateLoadEliminationReducer,
                    >(this)),
                    ConstOrV::<Word32, u32>::from_v(static_condition),
                    frame_state,
                    trap_id,
                );
            }
            return V::invalid();
        }
        V::from_op_index(UniformReducerAdapter::<
            ValueNumberingReducer<AssemblerOpInterfaceLoopStackCheckElisionReducerLateLoadEliminationReducer>,
        >::reduce_trap_if::<
            V<Word32>,
            OptionalV<EagerFrameState>,
            EmitProjectionReducer<
                ValueNumberingReducer<AssemblerOpInterfaceLoopStackCheckElisionReducerLateLoadEliminationReducer>,
            >,
            AssemblerLoopStackCheckElisionReducerLateLoadEliminationReducer,
            GraphEmitter<StackBottom<AssemblerLoopStackCheckElisionReducerLateLoadEliminationReducer, List1_2>>,
            ReducerBase<
                GraphEmitter<StackBottom<AssemblerLoopStackCheckElisionReducerLateLoadEliminationReducer, List1_2>>,
            >,
            GraphEmitter<StackBottom<AssemblerLoopStackCheckElisionReducerLateLoadEliminationReducer, List1_2>>,
            (),
            GraphEmitter<StackBottom<AssemblerLoopStackCheckElisionReducerLateLoadEliminationReducer, List1_2>>,
            ReducerBase<
                GraphEmitter<StackBottom<AssemblerLoopStackCheckElisionReducerLateLoadEliminationReducer, List1_2>>,
            >,
            (),
        >(
            this as *mut UniformReducerAdapter<
                ValueNumberingReducer<AssemblerOpInterfaceLoopStackCheckElisionReducerLateLoadEliminationReducer>,
            >,
            condition,
            frame_state,
            negated,
            trap_id,
        ))
    }
}

impl
    BranchEliminationReducer<
        EmitProjectionReducer<
            ValueNumberingReducer<AssemblerOpInterfaceMachineOptimizationReducerBranchEliminationReducer>,
        >,
    >
{
    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn reduce_switch(
        this: *mut Self,
        input: V<Word32>,
        cases: Vector<SwitchOpCase>,
        default_case: *mut Block,
        default_hint: BranchHint,
    ) -> V<None_> {
        'no_change: {
            if should_skip_optimization_step() {
                break 'no_change;
            }
            let mut cond_value = Self::get_exact(this, input.base);
            if cond_value.to_bool() {
                // We already know the value of {cond}. We thus remove this switch and
                // just Goto to the right destination.
                for cas in rt::each(cases.begin(), cases.end()) {
                    if (*cas).value == *optional::<i32>::deref_mut(&raw mut cond_value) {
                        AssemblerOpInterfaceMachineOptimizationReducerBranchEliminationReducer::goto_3::<
                            MachineOptimizationReducer<
                                BranchEliminationReducer<
                                    EmitProjectionReducer<
                                        ValueNumberingReducer<
                                            AssemblerOpInterfaceMachineOptimizationReducerBranchEliminationReducer,
                                        >,
                                    >,
                                >,
                            >,
                            BranchEliminationReducer<
                                EmitProjectionReducer<
                                    ValueNumberingReducer<
                                        AssemblerOpInterfaceMachineOptimizationReducerBranchEliminationReducer,
                                    >,
                                >,
                            >,
                            (),
                            (),
                            (),
                            (),
                        >(
                            rt::base_after::<AssemblerData, _, _>(Self::asm::<
                                AssemblerMachineOptimizationReducerBranchEliminationReducer,
                            >(this)),
                            (*cas).destination,
                        );
                        return V::invalid();
                    }
                }
                // No case matched the current value of the input, which means that we'll
                // end up in the default case.
                AssemblerOpInterfaceMachineOptimizationReducerBranchEliminationReducer::goto_3::<
                    MachineOptimizationReducer<
                        BranchEliminationReducer<
                            EmitProjectionReducer<
                                ValueNumberingReducer<
                                    AssemblerOpInterfaceMachineOptimizationReducerBranchEliminationReducer,
                                >,
                            >,
                        >,
                    >,
                    BranchEliminationReducer<
                        EmitProjectionReducer<
                            ValueNumberingReducer<
                                AssemblerOpInterfaceMachineOptimizationReducerBranchEliminationReducer,
                            >,
                        >,
                    >,
                    (),
                    (),
                    (),
                    (),
                >(
                    rt::base_after::<AssemblerData, _, _>(Self::asm::<
                        AssemblerMachineOptimizationReducerBranchEliminationReducer,
                    >(this)),
                    default_case,
                );
                return V::invalid();
            }
            // We can't optimize this branch.
        }
        V::from_op_index(UniformReducerAdapter::<
            ValueNumberingReducer<AssemblerOpInterfaceMachineOptimizationReducerBranchEliminationReducer>,
        >::reduce_switch::<
            V<Word32>,
            EmitProjectionReducer<
                ValueNumberingReducer<AssemblerOpInterfaceMachineOptimizationReducerBranchEliminationReducer>,
            >,
            GraphEmitter<StackBottom<AssemblerMachineOptimizationReducerBranchEliminationReducer, List1>>,
            AssemblerMachineOptimizationReducerBranchEliminationReducer,
        >(
            this as *mut UniformReducerAdapter<
                ValueNumberingReducer<AssemblerOpInterfaceMachineOptimizationReducerBranchEliminationReducer>,
            >,
            input,
            cases,
            default_case,
            default_hint,
        ))
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn reduce_branch(
        this: *mut Self,
        cond: V<Word32>,
        if_true: *mut Block,
        if_false: *mut Block,
        hint: BranchHint,
    ) -> V<None_> {
        'no_change: {
            if should_skip_optimization_step() {
                break 'no_change;
            }
            let if_true_origin = GraphVisitorBranchEliminationReducer::origin_for_block_start(
                (Self::asm::<AssemblerMachineOptimizationReducerBranchEliminationReducer>(this) as *const u8)
                    .add(size_of::<AssemblerData>()) as *const GraphVisitorBranchEliminationReducer,
                if_true,
            );
            if !if_true_origin.is_null() {
                let if_false_origin = GraphVisitorBranchEliminationReducer::origin_for_block_start(
                    (Self::asm::<AssemblerMachineOptimizationReducerBranchEliminationReducer>(this) as *const u8)
                        .add(size_of::<AssemblerData>())
                        as *const GraphVisitorBranchEliminationReducer,
                    if_false,
                );
                if !if_false_origin.is_null() {
                    let first_op_true = Block::first_operation(
                        if_true_origin,
                        AssemblerMachineOptimizationReducerBranchEliminationReducer::input_graph(Self::asm::<
                            AssemblerMachineOptimizationReducerBranchEliminationReducer,
                        >(
                            this
                        )),
                    );
                    let first_op_false = Block::first_operation(
                        if_false_origin,
                        AssemblerMachineOptimizationReducerBranchEliminationReducer::input_graph(Self::asm::<
                            AssemblerMachineOptimizationReducerBranchEliminationReducer,
                        >(
                            this
                        )),
                    );
                    let true_goto =
                        Operation::try_cast::<GotoOp, { OperationT::<GotoOp>::OPCODE as u8 }>(first_op_true);
                    let false_goto =
                        Operation::try_cast::<GotoOp, { OperationT::<GotoOp>::OPCODE as u8 }>(first_op_false);
                    // We apply the fourth optimization, replacing empty braches with a
                    // Goto to their destination (if it's the same block).
                    if !true_goto.is_null()
                        && !false_goto.is_null()
                        && (*true_goto).destination == (*false_goto).destination
                    {
                        let merge_block = (*true_goto).destination;
                        if !Block::has_phis(
                            merge_block,
                            AssemblerMachineOptimizationReducerBranchEliminationReducer::input_graph(Self::asm::<
                                AssemblerMachineOptimizationReducerBranchEliminationReducer,
                            >(
                                this
                            )),
                        ) {
                            // Using `ReduceInputGraphGoto()` here enables more optimizations.
                            AssemblerOpInterfaceMachineOptimizationReducerBranchEliminationReducer::goto_3::<
                                MachineOptimizationReducer<
                                    BranchEliminationReducer<
                                        EmitProjectionReducer<
                                            ValueNumberingReducer<
                                                AssemblerOpInterfaceMachineOptimizationReducerBranchEliminationReducer,
                                            >,
                                        >,
                                    >,
                                >,
                                BranchEliminationReducer<
                                    EmitProjectionReducer<
                                        ValueNumberingReducer<
                                            AssemblerOpInterfaceMachineOptimizationReducerBranchEliminationReducer,
                                        >,
                                    >,
                                >,
                                (),
                                (),
                                (),
                                (),
                            >(
                                rt::base_after::<AssemblerData, _, _>(Self::asm::<
                                    AssemblerMachineOptimizationReducerBranchEliminationReducer,
                                >(this)),
                                GraphVisitorBranchEliminationReducer::map_to_new_graph(
                                    (Self::asm::<AssemblerMachineOptimizationReducerBranchEliminationReducer>(this)
                                        as *const u8)
                                        .add(size_of::<AssemblerData>())
                                        as *const GraphVisitorBranchEliminationReducer,
                                    merge_block,
                                ),
                            );
                            return V::invalid();
                        }
                    }
                }
            }
            let mut cond_value = LayeredHashMap::<
                KnownCondition<
                    EmitProjectionReducer<
                        ValueNumberingReducer<AssemblerOpInterfaceMachineOptimizationReducerBranchEliminationReducer>,
                    >,
                >,
            >::get(&raw mut (*this).known_conditions, cond);
            if cond_value.to_bool() {
                // We already know the value of {cond}. We thus remove the branch (this is
                // the "first" optimization in the documentation at the top of this
                // module).
                AssemblerOpInterfaceMachineOptimizationReducerBranchEliminationReducer::goto_3::<
                    MachineOptimizationReducer<
                        BranchEliminationReducer<
                            EmitProjectionReducer<
                                ValueNumberingReducer<
                                    AssemblerOpInterfaceMachineOptimizationReducerBranchEliminationReducer,
                                >,
                            >,
                        >,
                    >,
                    BranchEliminationReducer<
                        EmitProjectionReducer<
                            ValueNumberingReducer<
                                AssemblerOpInterfaceMachineOptimizationReducerBranchEliminationReducer,
                            >,
                        >,
                    >,
                    (),
                    (),
                    (),
                    (),
                >(
                    rt::base_after::<AssemblerData, _, _>(Self::asm::<
                        AssemblerMachineOptimizationReducerBranchEliminationReducer,
                    >(this)),
                    if (*optional::<
                        KnownCondition<
                            EmitProjectionReducer<
                                ValueNumberingReducer<
                                    AssemblerOpInterfaceMachineOptimizationReducerBranchEliminationReducer,
                                >,
                            >,
                        >,
                    >::arrow_mut_2(&raw mut cond_value))
                    .is_zero()
                    {
                        if_false
                    } else {
                        if_true
                    },
                );
                return V::invalid();
            }
            // We can't optimize this branch.
        }
        V::from_op_index(UniformReducerAdapter::<
            ValueNumberingReducer<AssemblerOpInterfaceMachineOptimizationReducerBranchEliminationReducer>,
        >::reduce_branch::<
            V<Word32>,
            EmitProjectionReducer<
                ValueNumberingReducer<AssemblerOpInterfaceMachineOptimizationReducerBranchEliminationReducer>,
            >,
            GraphEmitter<StackBottom<AssemblerMachineOptimizationReducerBranchEliminationReducer, List1>>,
            AssemblerMachineOptimizationReducerBranchEliminationReducer,
        >(
            this as *mut UniformReducerAdapter<
                ValueNumberingReducer<AssemblerOpInterfaceMachineOptimizationReducerBranchEliminationReducer>,
            >,
            cond,
            if_true,
            if_false,
            hint,
        ))
    }

    #[inline]
    pub unsafe fn reduce_select(
        this: *mut Self,
        cond: V<Word32>,
        vtrue: V<Any>,
        vfalse: V<Any>,
        rep: RegisterRepresentation,
        hint: BranchHint,
        implem: SelectOpImplementation,
    ) -> V<Any> {
        'no_change: {
            if should_skip_optimization_step() {
                break 'no_change;
            }
            let mut cond_value = LayeredHashMap::<
                KnownCondition<
                    EmitProjectionReducer<
                        ValueNumberingReducer<AssemblerOpInterfaceMachineOptimizationReducerBranchEliminationReducer>,
                    >,
                >,
            >::get(&raw mut (*this).known_conditions, cond);
            if cond_value.to_bool() {
                if (*optional::<
                    KnownCondition<
                        EmitProjectionReducer<
                            ValueNumberingReducer<
                                AssemblerOpInterfaceMachineOptimizationReducerBranchEliminationReducer,
                            >,
                        >,
                    >,
                >::arrow_mut_2(&raw mut cond_value))
                .is_zero()
                {
                    return vfalse;
                } else {
                    return vtrue;
                }
            }
        }
        V::from_op_index(UniformReducerAdapter::<
            ValueNumberingReducer<AssemblerOpInterfaceMachineOptimizationReducerBranchEliminationReducer>,
        >::reduce_select::<
            V<Word32>,
            V<Any>,
            V<Any>,
            EmitProjectionReducer<
                ValueNumberingReducer<AssemblerOpInterfaceMachineOptimizationReducerBranchEliminationReducer>,
            >,
            AssemblerMachineOptimizationReducerBranchEliminationReducer,
            GraphEmitter<StackBottom<AssemblerMachineOptimizationReducerBranchEliminationReducer, List1>>,
            ReducerBase<GraphEmitter<StackBottom<AssemblerMachineOptimizationReducerBranchEliminationReducer, List1>>>,
            GraphEmitter<StackBottom<AssemblerMachineOptimizationReducerBranchEliminationReducer, List1>>,
            (),
            GraphEmitter<StackBottom<AssemblerMachineOptimizationReducerBranchEliminationReducer, List1>>,
            ReducerBase<GraphEmitter<StackBottom<AssemblerMachineOptimizationReducerBranchEliminationReducer, List1>>>,
            (),
        >(
            this as *mut UniformReducerAdapter<
                ValueNumberingReducer<AssemblerOpInterfaceMachineOptimizationReducerBranchEliminationReducer>,
            >,
            cond,
            vtrue,
            vfalse,
            rep,
            hint,
            implem,
        ))
    }

    #[inline]
    pub unsafe fn reduce_goto(this: *mut Self, destination: *mut Block, is_backedge: bool) -> V<None_> {
        'no_change: {
            if should_skip_optimization_step() {
                break 'no_change;
            }
            let destination_origin = GraphVisitorBranchEliminationReducer::origin_for_block_start(
                (Self::asm::<AssemblerMachineOptimizationReducerBranchEliminationReducer>(this) as *const u8)
                    .add(size_of::<AssemblerData>()) as *const GraphVisitorBranchEliminationReducer,
                destination,
            );
            if destination_origin.is_null() || !Block::is_merge(destination_origin) {
                break 'no_change;
            }
            // Maximum size up to which we allow cloning a block. Cloning too large
            // blocks will lead to increasing the size of the graph too much, which will
            // lead to slower compile time, and larger generated code.
            // TODO(dmercadier): we might want to exclude Phis from this, since they are
            // typically removed when we clone a block. However, computing the number of
            // operations in a block excluding Phis is more costly (because we'd have to
            // iterate all of the operations one by one).
            // TODO(dmercadier): this "13" was selected fairly arbitrarily (= it sounded
            // reasonable). It could be useful to run a few benchmarks to see if we can
            // find a more optimal number.
            let last_op = Block::last_operation(
                destination_origin,
                AssemblerMachineOptimizationReducerBranchEliminationReducer::input_graph(Self::asm::<
                    AssemblerMachineOptimizationReducerBranchEliminationReducer,
                >(this)),
            );
            if Block::op_count_upper_bound(destination_origin) > MAX_OP_COUNT_FOR_CLONING {
                break 'no_change;
            }
            if !VariableReducerBranchEliminationReducer::can_create_n_variables::<
                AssemblerMachineOptimizationReducerBranchEliminationReducer,
            >(
                rt::base_after::<AssemblerData, _, _>(Self::asm::<
                    AssemblerMachineOptimizationReducerBranchEliminationReducer,
                >(this)),
                Block::op_count_upper_bound(destination_origin) as usize,
            ) {
                break 'no_change;
            }
            if PipelineData::is_wasm(AssemblerMachineOptimizationReducerBranchEliminationReducer::data(Self::asm::<
                AssemblerMachineOptimizationReducerBranchEliminationReducer,
            >(
                this
            ))) {
                // Wasm cannot handle it if too many deoptimization exits are created
                // (TooManyDeoptimizationBailouts in the CodeGenerator). In Wasm,
                // DeoptimizeIfOps are rare and cloning them is probably not worth the
                // metadata overhead.
                let range = Graph::operations(
                    AssemblerMachineOptimizationReducerBranchEliminationReducer::input_graph(Self::asm::<
                        AssemblerMachineOptimizationReducerBranchEliminationReducer,
                    >(
                        this
                    )),
                    destination_origin,
                );
                let mut begin = iterator_range::<OperationIterator<*const Graph>>::begin_2(&raw const range);
                let end = iterator_range::<OperationIterator<*const Graph>>::end_2(&raw const range);
                while begin.ne(end) {
                    let op = OperationIterator::<*const Graph>::deref(&raw mut begin);
                    if Operation::is::<{ OperationT::<DeoptimizeIfOp>::OPCODE as u8 }>(op) {
                        break 'no_change;
                    }
                    OperationIterator::<*const Graph>::inc(&raw mut begin);
                }
            }
            let branch = Operation::try_cast::<BranchOp, { OperationT::<BranchOp>::OPCODE as u8 }>(last_op);
            if !branch.is_null() {
                let condition = GraphVisitorBranchEliminationReducer::map_to_new_graph_v::<
                    Word32,
                    true,
                    AssemblerMachineOptimizationReducerBranchEliminationReducer,
                >(
                    rt::base_after::<AssemblerData, _, _>(Self::asm::<
                        AssemblerMachineOptimizationReducerBranchEliminationReducer,
                    >(this)),
                    BranchOp::condition(branch),
                    -1,
                );
                if condition.base.valid() {
                    if !LayeredHashMap::<
                        KnownCondition<
                            EmitProjectionReducer<
                                ValueNumberingReducer<
                                    AssemblerOpInterfaceMachineOptimizationReducerBranchEliminationReducer,
                                >,
                            >,
                        >,
                    >::contains(&raw mut (*this).known_conditions, condition)
                    {
                        // We've already visited the subsequent block's Branch condition, but
                        // we don't know its value right now.
                        break 'no_change;
                    }
                    // The next block {new_dst} is a Merge, and ends with a Branch whose
                    // condition is already known. As per the 2nd optimization, we'll
                    // process {new_dst} right away, and we'll end it with a Goto instead of
                    // its current Branch.
                    GraphVisitorBranchEliminationReducer::clone_block_and_goto::<
                        AssemblerMachineOptimizationReducerBranchEliminationReducer,
                        List1,
                    >(
                        rt::base_after::<AssemblerData, _, _>(Self::asm::<
                            AssemblerMachineOptimizationReducerBranchEliminationReducer,
                        >(this)),
                        destination_origin,
                    );
                    return V::new();
                } else {
                    // Optimization 2bis:
                    // {condition} hasn't been visited yet, and thus it doesn't have a
                    // mapping to the new graph. However, if it's the result of a Phi whose
                    // input is coming from the current block, then it still makes sense to
                    // inline {destination_origin}: the condition will then be known.
                    if Block::contains(destination_origin, BranchOp::condition(branch).base) {
                        if Operation::is::<{ OperationT::<PhiOp>::OPCODE as u8 }>(Graph::get(
                            AssemblerMachineOptimizationReducerBranchEliminationReducer::input_graph(Self::asm::<
                                AssemblerMachineOptimizationReducerBranchEliminationReducer,
                            >(
                                this
                            )),
                            BranchOp::condition(branch).base,
                        )) {
                            GraphVisitorBranchEliminationReducer::clone_block_and_goto::<
                                AssemblerMachineOptimizationReducerBranchEliminationReducer,
                                List1,
                            >(
                                rt::base_after::<AssemblerData, _, _>(Self::asm::<
                                    AssemblerMachineOptimizationReducerBranchEliminationReducer,
                                >(this)),
                                destination_origin,
                            );
                            return V::new();
                        } else if Self::can_be_constant_folded::<
                            AssemblerMachineOptimizationReducerBranchEliminationReducer,
                        >(
                            this, BranchOp::condition(branch).base, destination_origin, false, 0
                        ) {
                            // If the {cond} only uses constant Phis that come from the current
                            // block, it's probably worth it to clone the block in order to
                            // constant-fold away the Branch.
                            GraphVisitorBranchEliminationReducer::clone_block_and_goto::<
                                AssemblerMachineOptimizationReducerBranchEliminationReducer,
                                List1,
                            >(
                                rt::base_after::<AssemblerData, _, _>(Self::asm::<
                                    AssemblerMachineOptimizationReducerBranchEliminationReducer,
                                >(this)),
                                destination_origin,
                            );
                            return V::new();
                        } else {
                            break 'no_change;
                        }
                    }
                }
            } else if Operation::is::<{ OperationT::<ReturnOp>::OPCODE as u8 }>(last_op) {
                // In case of the following pattern, the `Goto` is most likely going to be
                // folded into a jump table, so duplicating Block 5 will only increase the
                // amount of different targets within the jump table.
                //
                // Block 1:
                // [...]
                // SwitchOp()[2, 3, 4]
                //
                // Block 2:    Block 3:    Block 4:
                // Goto  5     Goto  5     Goto  6
                //
                // Block 5:                Block 6:
                // [...]                   [...]
                // ReturnOp
                if Block::predecessor_count(AssemblerMachineOptimizationReducerBranchEliminationReducer::current_block(
                    Self::asm::<AssemblerMachineOptimizationReducerBranchEliminationReducer>(this),
                )) == 1
                    && Block::begin(AssemblerMachineOptimizationReducerBranchEliminationReducer::current_block(
                        Self::asm::<AssemblerMachineOptimizationReducerBranchEliminationReducer>(this),
                    ))
                    .eq(Graph::next_operation_index(
                        AssemblerMachineOptimizationReducerBranchEliminationReducer::output_graph(Self::asm::<
                            AssemblerMachineOptimizationReducerBranchEliminationReducer,
                        >(
                            this
                        )),
                    ))
                {
                    let prev_block = Block::last_predecessor(
                        AssemblerMachineOptimizationReducerBranchEliminationReducer::current_block(Self::asm::<
                            AssemblerMachineOptimizationReducerBranchEliminationReducer,
                        >(
                            this
                        )),
                    ) as *const Block;
                    if Operation::is::<{ OperationT::<SwitchOp>::OPCODE as u8 }>(Block::last_operation_mut(
                        prev_block,
                        AssemblerMachineOptimizationReducerBranchEliminationReducer::output_graph(Self::asm::<
                            AssemblerMachineOptimizationReducerBranchEliminationReducer,
                        >(
                            this
                        )),
                    )) {
                        break 'no_change;
                    }
                }
                // The destination block in the old graph ends with a Return
                // and the old destination is a merge block, so we can directly
                // inline the destination block in place of the Goto.
                GraphVisitorBranchEliminationReducer::clone_and_inline_block::<
                    AssemblerMachineOptimizationReducerBranchEliminationReducer,
                    (),
                    List1,
                >(
                    rt::base_after::<AssemblerData, _, _>(Self::asm::<
                        AssemblerMachineOptimizationReducerBranchEliminationReducer,
                    >(this)),
                    destination_origin,
                );
                return V::new();
            } else {
                let goto_op = Operation::try_cast::<GotoOp, { OperationT::<GotoOp>::OPCODE as u8 }>(last_op);
                if !goto_op.is_null() {
                    if Block::is_merge((*goto_op).destination)
                        && Block::predecessor_count((*goto_op).destination) > 1
                        && Self::contains_only_phis_and_goto::<
                            AssemblerMachineOptimizationReducerBranchEliminationReducer,
                        >(this, destination_origin)
                    {
                        // The destination block in the old graph is a merge block that only
                        // merges Phis and immediately jumps to another merge block, so we can
                        // inline it into the current block and jump directly to the outer merge
                        // block.
                        GraphVisitorBranchEliminationReducer::clone_and_inline_block::<
                            AssemblerMachineOptimizationReducerBranchEliminationReducer,
                            (),
                            List1,
                        >(
                            rt::base_after::<AssemblerData, _, _>(Self::asm::<
                                AssemblerMachineOptimizationReducerBranchEliminationReducer,
                            >(this)),
                            destination_origin,
                        );
                        return V::new();
                    }
                }
            }
        }
        V::from_op_index(UniformReducerAdapter::<
            ValueNumberingReducer<AssemblerOpInterfaceMachineOptimizationReducerBranchEliminationReducer>,
        >::reduce_goto::<
            EmitProjectionReducer<
                ValueNumberingReducer<AssemblerOpInterfaceMachineOptimizationReducerBranchEliminationReducer>,
            >,
            GraphEmitter<StackBottom<AssemblerMachineOptimizationReducerBranchEliminationReducer, List1>>,
            AssemblerMachineOptimizationReducerBranchEliminationReducer,
        >(
            this as *mut UniformReducerAdapter<
                ValueNumberingReducer<AssemblerOpInterfaceMachineOptimizationReducerBranchEliminationReducer>,
            >,
            destination,
            is_backedge,
        ))
    }

    #[inline]
    pub unsafe fn reduce_deoptimize_if(
        this: *mut Self,
        condition: V<Word32>,
        frame_state: V<EagerFrameState>,
        negated: bool,
        parameters: *const DeoptimizeParameters,
    ) -> V<None_> {
        'no_change: {
            if should_skip_optimization_step() {
                break 'no_change;
            }
            let mut condition_value = LayeredHashMap::<
                KnownCondition<
                    EmitProjectionReducer<
                        ValueNumberingReducer<AssemblerOpInterfaceMachineOptimizationReducerBranchEliminationReducer>,
                    >,
                >,
            >::get(&raw mut (*this).known_conditions, condition);
            if !condition_value.base.base.base.base.base.has_value() {
                LayeredHashMap::<
                    KnownCondition<
                        EmitProjectionReducer<
                            ValueNumberingReducer<
                                AssemblerOpInterfaceMachineOptimizationReducerBranchEliminationReducer,
                            >,
                        >,
                    >,
                >::insert_new_key(
                    &raw mut (*this).known_conditions,
                    condition,
                    if negated {
                        KnownCondition::<
                            EmitProjectionReducer<
                                ValueNumberingReducer<
                                    AssemblerOpInterfaceMachineOptimizationReducerBranchEliminationReducer,
                                >,
                            >,
                        >::non_zero()
                    } else {
                        KnownCondition::<
                            EmitProjectionReducer<
                                ValueNumberingReducer<
                                    AssemblerOpInterfaceMachineOptimizationReducerBranchEliminationReducer,
                                >,
                            >,
                        >::zero()
                    },
                );
                break 'no_change;
            }
            if ((*optional::<
                KnownCondition<
                    EmitProjectionReducer<
                        ValueNumberingReducer<AssemblerOpInterfaceMachineOptimizationReducerBranchEliminationReducer>,
                    >,
                >,
            >::arrow_mut_2(&raw mut condition_value))
            .is_non_zero()
                && !negated)
                || ((*optional::<
                    KnownCondition<
                        EmitProjectionReducer<
                            ValueNumberingReducer<
                                AssemblerOpInterfaceMachineOptimizationReducerBranchEliminationReducer,
                            >,
                        >,
                    >,
                >::arrow_mut_2(&raw mut condition_value))
                .is_zero()
                    && negated)
            {
                // The condition is true, so we always deoptimize.
                return V::from_op_index(UniformReducerAdapter::<
                    ValueNumberingReducer<AssemblerOpInterfaceMachineOptimizationReducerBranchEliminationReducer>,
                >::reduce_deoptimize::<
                    V<EagerFrameState>,
                    EmitProjectionReducer<
                        ValueNumberingReducer<AssemblerOpInterfaceMachineOptimizationReducerBranchEliminationReducer>,
                    >,
                    AssemblerMachineOptimizationReducerBranchEliminationReducer,
                    GraphEmitter<StackBottom<AssemblerMachineOptimizationReducerBranchEliminationReducer, List1>>,
                    GraphEmitter<StackBottom<AssemblerMachineOptimizationReducerBranchEliminationReducer, List1>>,
                    (),
                    (),
                >(
                    this as *mut UniformReducerAdapter<
                        ValueNumberingReducer<AssemblerOpInterfaceMachineOptimizationReducerBranchEliminationReducer>,
                    >,
                    frame_state,
                    parameters,
                ));
            } else {
                // The condition is false, so we never deoptimize.
                return V::invalid();
            }
        }
        V::from_op_index(UniformReducerAdapter::<
            ValueNumberingReducer<AssemblerOpInterfaceMachineOptimizationReducerBranchEliminationReducer>,
        >::reduce_deoptimize_if::<
            V<Word32>,
            V<EagerFrameState>,
            EmitProjectionReducer<
                ValueNumberingReducer<AssemblerOpInterfaceMachineOptimizationReducerBranchEliminationReducer>,
            >,
            AssemblerMachineOptimizationReducerBranchEliminationReducer,
            GraphEmitter<StackBottom<AssemblerMachineOptimizationReducerBranchEliminationReducer, List1>>,
            ReducerBase<GraphEmitter<StackBottom<AssemblerMachineOptimizationReducerBranchEliminationReducer, List1>>>,
            ReducerBase<GraphEmitter<StackBottom<AssemblerMachineOptimizationReducerBranchEliminationReducer, List1>>>,
            GraphEmitter<StackBottom<AssemblerMachineOptimizationReducerBranchEliminationReducer, List1>>,
            (),
            (),
        >(
            this as *mut UniformReducerAdapter<
                ValueNumberingReducer<AssemblerOpInterfaceMachineOptimizationReducerBranchEliminationReducer>,
            >,
            condition,
            frame_state,
            negated,
            parameters,
        ))
    }

    #[inline]
    pub unsafe fn reduce_trap_if(
        this: *mut Self,
        condition: V<Word32>,
        frame_state: OptionalV<EagerFrameState>,
        negated: bool,
        trap_id: TrapId,
    ) -> V<None_> {
        'no_change: {
            if should_skip_optimization_step() {
                break 'no_change;
            }
            let mut condition_value = LayeredHashMap::<
                KnownCondition<
                    EmitProjectionReducer<
                        ValueNumberingReducer<AssemblerOpInterfaceMachineOptimizationReducerBranchEliminationReducer>,
                    >,
                >,
            >::get(&raw mut (*this).known_conditions, condition);
            if !condition_value.base.base.base.base.base.has_value() {
                LayeredHashMap::<
                    KnownCondition<
                        EmitProjectionReducer<
                            ValueNumberingReducer<
                                AssemblerOpInterfaceMachineOptimizationReducerBranchEliminationReducer,
                            >,
                        >,
                    >,
                >::insert_new_key(
                    &raw mut (*this).known_conditions,
                    condition,
                    if negated {
                        KnownCondition::<
                            EmitProjectionReducer<
                                ValueNumberingReducer<
                                    AssemblerOpInterfaceMachineOptimizationReducerBranchEliminationReducer,
                                >,
                            >,
                        >::non_zero()
                    } else {
                        KnownCondition::<
                            EmitProjectionReducer<
                                ValueNumberingReducer<
                                    AssemblerOpInterfaceMachineOptimizationReducerBranchEliminationReducer,
                                >,
                            >,
                        >::zero()
                    },
                );
                break 'no_change;
            }
            if (*AssemblerOpInterfaceMachineOptimizationReducerBranchEliminationReducer::matcher(
                (Self::asm::<AssemblerMachineOptimizationReducerBranchEliminationReducer>(this) as *const u8)
                    .add(size_of::<AssemblerData>())
                    as *const AssemblerOpInterfaceMachineOptimizationReducerBranchEliminationReducer,
            ))
            .is::<{ OPERATION_T_OPCODE as u8 }>(V::<AnyOrNone>::from_v::<Word32>(condition))
            {
                break 'no_change;
            }
            let static_condition =
                AssemblerOpInterfaceMachineOptimizationReducerBranchEliminationReducer::word32_constant_i32_3(
                    rt::base_after::<AssemblerData, _, _>(Self::asm::<
                        AssemblerMachineOptimizationReducerBranchEliminationReducer,
                    >(this)),
                    if (*optional::<
                        KnownCondition<
                            EmitProjectionReducer<
                                ValueNumberingReducer<
                                    AssemblerOpInterfaceMachineOptimizationReducerBranchEliminationReducer,
                                >,
                            >,
                        >,
                    >::arrow_mut_2(&raw mut condition_value))
                    .is_zero()
                    {
                        0
                    } else {
                        1
                    },
                );
            if negated {
                AssemblerOpInterfaceMachineOptimizationReducerBranchEliminationReducer::trap_if_not_eager_frame_state(
                    rt::base_after::<AssemblerData, _, _>(Self::asm::<
                        AssemblerMachineOptimizationReducerBranchEliminationReducer,
                    >(this)),
                    ConstOrV::<Word32, u32>::from_v(static_condition),
                    frame_state,
                    trap_id,
                );
            } else {
                AssemblerOpInterfaceMachineOptimizationReducerBranchEliminationReducer::trap_if_eager_frame_state(
                    rt::base_after::<AssemblerData, _, _>(Self::asm::<
                        AssemblerMachineOptimizationReducerBranchEliminationReducer,
                    >(this)),
                    ConstOrV::<Word32, u32>::from_v(static_condition),
                    frame_state,
                    trap_id,
                );
            }
            return V::invalid();
        }
        V::from_op_index(UniformReducerAdapter::<
            ValueNumberingReducer<AssemblerOpInterfaceMachineOptimizationReducerBranchEliminationReducer>,
        >::reduce_trap_if::<
            V<Word32>,
            OptionalV<EagerFrameState>,
            EmitProjectionReducer<
                ValueNumberingReducer<AssemblerOpInterfaceMachineOptimizationReducerBranchEliminationReducer>,
            >,
            AssemblerMachineOptimizationReducerBranchEliminationReducer,
            GraphEmitter<StackBottom<AssemblerMachineOptimizationReducerBranchEliminationReducer, List1>>,
            ReducerBase<GraphEmitter<StackBottom<AssemblerMachineOptimizationReducerBranchEliminationReducer, List1>>>,
            GraphEmitter<StackBottom<AssemblerMachineOptimizationReducerBranchEliminationReducer, List1>>,
            (),
            GraphEmitter<StackBottom<AssemblerMachineOptimizationReducerBranchEliminationReducer, List1>>,
            ReducerBase<GraphEmitter<StackBottom<AssemblerMachineOptimizationReducerBranchEliminationReducer, List1>>>,
            (),
        >(
            this as *mut UniformReducerAdapter<
                ValueNumberingReducer<AssemblerOpInterfaceMachineOptimizationReducerBranchEliminationReducer>,
            >,
            condition,
            frame_state,
            negated,
            trap_id,
        ))
    }
}

impl BranchEliminationReducer<LateLoadEliminationReducer<WasmCodeCoverageReducer>> {
    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn reduce_switch(
        this: *mut Self,
        input: V<Word32>,
        cases: Vector<SwitchOpCase>,
        default_case: *mut Block,
        default_hint: BranchHint,
    ) -> V<None_> {
        'no_change: {
            if should_skip_optimization_step() {
                break 'no_change;
            }
            let mut cond_value = Self::get_exact(this, input.base);
            if cond_value.to_bool() {
                // We already know the value of {cond}. We thus remove this switch and
                // just Goto to the right destination.
                for cas in rt::each(cases.begin(), cases.end()) {
                    if (*cas).value == *optional::<i32>::deref_mut(&raw mut cond_value) {
                        AssemblerOpInterfaceLateEscapeAnalysisReducerMemoryOptimizationReducer::goto_3::<
                            LateEscapeAnalysisReducerValueNumberingReducer,
                            BranchEliminationReducer<LateLoadEliminationReducer<WasmCodeCoverageReducer>>,
                            (),
                            (),
                            (),
                            (),
                        >(
                            rt::base_after::<AssemblerData, _, _>(Self::asm::<
                                AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer,
                            >(this)),
                            (*cas).destination,
                        );
                        return V::invalid();
                    }
                }
                // No case matched the current value of the input, which means that we'll
                // end up in the default case.
                AssemblerOpInterfaceLateEscapeAnalysisReducerMemoryOptimizationReducer::goto_3::<
                    LateEscapeAnalysisReducerValueNumberingReducer,
                    BranchEliminationReducer<LateLoadEliminationReducer<WasmCodeCoverageReducer>>,
                    (),
                    (),
                    (),
                    (),
                >(
                    rt::base_after::<AssemblerData, _, _>(Self::asm::<
                        AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer,
                    >(this)),
                    default_case,
                );
                return V::invalid();
            }
            // We can't optimize this branch.
        }
        V::from_op_index(UniformReducerAdapter::<
            ValueNumberingReducer<AssemblerOpInterfaceLateEscapeAnalysisReducerMemoryOptimizationReducer>,
        >::reduce_switch::<
            V<Word32>,
            EmitProjectionReducer<
                ValueNumberingReducer<AssemblerOpInterfaceLateEscapeAnalysisReducerMemoryOptimizationReducer>,
            >,
            GraphEmitter<StackBottom<AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer, List1GraphVisitor>>,
            AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer,
        >(
            this as *mut UniformReducerAdapter<
                ValueNumberingReducer<AssemblerOpInterfaceLateEscapeAnalysisReducerMemoryOptimizationReducer>,
            >,
            input,
            cases,
            default_case,
            default_hint,
        ))
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn reduce_branch(
        this: *mut Self,
        cond: V<Word32>,
        if_true: *mut Block,
        if_false: *mut Block,
        hint: BranchHint,
    ) -> V<None_> {
        'no_change: {
            if should_skip_optimization_step() {
                break 'no_change;
            }
            let if_true_origin = GraphVisitor::<LateEscapeAnalysisReducerValueNumberingReducer>::origin_for_block_start(
                (Self::asm::<AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer>(this) as *const u8)
                    .add(size_of::<AssemblerData>())
                    as *const GraphVisitor<LateEscapeAnalysisReducerValueNumberingReducer>,
                if_true,
            );
            if !if_true_origin.is_null() {
                let if_false_origin =
                    GraphVisitor::<LateEscapeAnalysisReducerValueNumberingReducer>::origin_for_block_start(
                        (Self::asm::<AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer>(this) as *const u8)
                            .add(size_of::<AssemblerData>())
                            as *const GraphVisitor<LateEscapeAnalysisReducerValueNumberingReducer>,
                        if_false,
                    );
                if !if_false_origin.is_null() {
                    let first_op_true = Block::first_operation(
                        if_true_origin,
                        AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer::input_graph(Self::asm::<
                            AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer,
                        >(
                            this
                        )),
                    );
                    let first_op_false = Block::first_operation(
                        if_false_origin,
                        AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer::input_graph(Self::asm::<
                            AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer,
                        >(
                            this
                        )),
                    );
                    let true_goto =
                        Operation::try_cast::<GotoOp, { OperationT::<GotoOp>::OPCODE as u8 }>(first_op_true);
                    let false_goto =
                        Operation::try_cast::<GotoOp, { OperationT::<GotoOp>::OPCODE as u8 }>(first_op_false);
                    // We apply the fourth optimization, replacing empty braches with a
                    // Goto to their destination (if it's the same block).
                    if !true_goto.is_null()
                        && !false_goto.is_null()
                        && (*true_goto).destination == (*false_goto).destination
                    {
                        let merge_block = (*true_goto).destination;
                        if !Block::has_phis(
                            merge_block,
                            AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer::input_graph(Self::asm::<
                                AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer,
                            >(
                                this
                            )),
                        ) {
                            // Using `ReduceInputGraphGoto()` here enables more optimizations.
                            AssemblerOpInterfaceLateEscapeAnalysisReducerMemoryOptimizationReducer::goto_3::<
                                LateEscapeAnalysisReducerValueNumberingReducer,
                                BranchEliminationReducer<LateLoadEliminationReducer<WasmCodeCoverageReducer>>,
                                (),
                                (),
                                (),
                                (),
                            >(
                                rt::base_after::<AssemblerData, _, _>(Self::asm::<
                                    AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer,
                                >(this)),
                                GraphVisitor::<LateEscapeAnalysisReducerValueNumberingReducer>::map_to_new_graph(
                                    (Self::asm::<AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer>(this)
                                        as *const u8)
                                        .add(size_of::<AssemblerData>())
                                        as *const GraphVisitor<LateEscapeAnalysisReducerValueNumberingReducer>,
                                    merge_block,
                                ),
                            );
                            return V::invalid();
                        }
                    }
                }
            }
            let mut cond_value =
                LayeredHashMap::<KnownCondition<LateLoadEliminationReducer<WasmCodeCoverageReducer>>>::get(
                    &raw mut (*this).known_conditions,
                    cond,
                );
            if cond_value.to_bool() {
                // We already know the value of {cond}. We thus remove the branch (this is
                // the "first" optimization in the documentation at the top of this
                // module).
                AssemblerOpInterfaceLateEscapeAnalysisReducerMemoryOptimizationReducer::goto_3::<
                    LateEscapeAnalysisReducerValueNumberingReducer,
                    BranchEliminationReducer<LateLoadEliminationReducer<WasmCodeCoverageReducer>>,
                    (),
                    (),
                    (),
                    (),
                >(
                    rt::base_after::<AssemblerData, _, _>(Self::asm::<
                        AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer,
                    >(this)),
                    if (*optional::<KnownCondition<LateLoadEliminationReducer<WasmCodeCoverageReducer>>>::arrow_mut_2(
                        &raw mut cond_value,
                    ))
                    .is_zero()
                    {
                        if_false
                    } else {
                        if_true
                    },
                );
                return V::invalid();
            }
            // We can't optimize this branch.
        }
        V::from_op_index(UniformReducerAdapter::<
            ValueNumberingReducer<AssemblerOpInterfaceLateEscapeAnalysisReducerMemoryOptimizationReducer>,
        >::reduce_branch::<
            V<Word32>,
            EmitProjectionReducer<
                ValueNumberingReducer<AssemblerOpInterfaceLateEscapeAnalysisReducerMemoryOptimizationReducer>,
            >,
            GraphEmitter<StackBottom<AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer, List1GraphVisitor>>,
            AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer,
        >(
            this as *mut UniformReducerAdapter<
                ValueNumberingReducer<AssemblerOpInterfaceLateEscapeAnalysisReducerMemoryOptimizationReducer>,
            >,
            cond,
            if_true,
            if_false,
            hint,
        ))
    }

    #[inline]
    pub unsafe fn reduce_select(
        this: *mut Self,
        cond: V<Word32>,
        vtrue: V<Any>,
        vfalse: V<Any>,
        rep: RegisterRepresentation,
        hint: BranchHint,
        implem: SelectOpImplementation,
    ) -> V<Any> {
        'no_change: {
            if should_skip_optimization_step() {
                break 'no_change;
            }
            let mut cond_value =
                LayeredHashMap::<KnownCondition<LateLoadEliminationReducer<WasmCodeCoverageReducer>>>::get(
                    &raw mut (*this).known_conditions,
                    cond,
                );
            if cond_value.to_bool() {
                if (*optional::<KnownCondition<LateLoadEliminationReducer<WasmCodeCoverageReducer>>>::arrow_mut_2(
                    &raw mut cond_value,
                ))
                .is_zero()
                {
                    return vfalse;
                } else {
                    return vtrue;
                }
            }
        }
        V::from_op_index(UniformReducerAdapter::<
            ValueNumberingReducer<AssemblerOpInterfaceLateEscapeAnalysisReducerMemoryOptimizationReducer>,
        >::reduce_select::<
            V<Word32>,
            V<Any>,
            V<Any>,
            EmitProjectionReducer<
                ValueNumberingReducer<AssemblerOpInterfaceLateEscapeAnalysisReducerMemoryOptimizationReducer>,
            >,
            AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer,
            GraphEmitter<StackBottom<AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer, List1GraphVisitor>>,
            ReducerBase<
                GraphEmitter<
                    StackBottom<AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer, List1GraphVisitor>,
                >,
            >,
            GraphEmitter<StackBottom<AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer, List1GraphVisitor>>,
            (),
            GraphEmitter<StackBottom<AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer, List1GraphVisitor>>,
            ReducerBase<
                GraphEmitter<
                    StackBottom<AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer, List1GraphVisitor>,
                >,
            >,
            (),
        >(
            this as *mut UniformReducerAdapter<
                ValueNumberingReducer<AssemblerOpInterfaceLateEscapeAnalysisReducerMemoryOptimizationReducer>,
            >,
            cond,
            vtrue,
            vfalse,
            rep,
            hint,
            implem,
        ))
    }

    #[inline]
    pub unsafe fn reduce_goto(this: *mut Self, destination: *mut Block, is_backedge: bool) -> V<None_> {
        'no_change: {
            if should_skip_optimization_step() {
                break 'no_change;
            }
            let destination_origin =
                GraphVisitor::<LateEscapeAnalysisReducerValueNumberingReducer>::origin_for_block_start(
                    (Self::asm::<AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer>(this) as *const u8)
                        .add(size_of::<AssemblerData>())
                        as *const GraphVisitor<LateEscapeAnalysisReducerValueNumberingReducer>,
                    destination,
                );
            if destination_origin.is_null() || !Block::is_merge(destination_origin) {
                break 'no_change;
            }
            // Maximum size up to which we allow cloning a block. Cloning too large
            // blocks will lead to increasing the size of the graph too much, which will
            // lead to slower compile time, and larger generated code.
            // TODO(dmercadier): we might want to exclude Phis from this, since they are
            // typically removed when we clone a block. However, computing the number of
            // operations in a block excluding Phis is more costly (because we'd have to
            // iterate all of the operations one by one).
            // TODO(dmercadier): this "13" was selected fairly arbitrarily (= it sounded
            // reasonable). It could be useful to run a few benchmarks to see if we can
            // find a more optimal number.
            let last_op = Block::last_operation(
                destination_origin,
                AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer::input_graph(Self::asm::<
                    AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer,
                >(this)),
            );
            if Block::op_count_upper_bound(destination_origin) > MAX_OP_COUNT_FOR_CLONING {
                break 'no_change;
            }
            if !VariableReducer::<LateEscapeAnalysisReducerValueNumberingReducer>::can_create_n_variables::<
                AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer,
            >(
                rt::base_after::<AssemblerData, _, _>(Self::asm::<
                    AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer,
                >(this)),
                Block::op_count_upper_bound(destination_origin) as usize,
            ) {
                break 'no_change;
            }
            if PipelineData::is_wasm(AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer::data(Self::asm::<
                AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer,
            >(
                this
            ))) {
                // Wasm cannot handle it if too many deoptimization exits are created
                // (TooManyDeoptimizationBailouts in the CodeGenerator). In Wasm,
                // DeoptimizeIfOps are rare and cloning them is probably not worth the
                // metadata overhead.
                let range = Graph::operations(
                    AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer::input_graph(Self::asm::<
                        AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer,
                    >(
                        this
                    )),
                    destination_origin,
                );
                let mut begin = iterator_range::<OperationIterator<*const Graph>>::begin_2(&raw const range);
                let end = iterator_range::<OperationIterator<*const Graph>>::end_2(&raw const range);
                while begin.ne(end) {
                    let op = OperationIterator::<*const Graph>::deref(&raw mut begin);
                    if Operation::is::<{ OperationT::<DeoptimizeIfOp>::OPCODE as u8 }>(op) {
                        break 'no_change;
                    }
                    OperationIterator::<*const Graph>::inc(&raw mut begin);
                }
            }
            let branch = Operation::try_cast::<BranchOp, { OperationT::<BranchOp>::OPCODE as u8 }>(last_op);
            if !branch.is_null() {
                let condition = GraphVisitor::<LateEscapeAnalysisReducerValueNumberingReducer>::map_to_new_graph_v::<
                    Word32,
                    true,
                    AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer,
                >(
                    rt::base_after::<AssemblerData, _, _>(Self::asm::<
                        AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer,
                    >(this)),
                    BranchOp::condition(branch),
                    -1,
                );
                if condition.base.valid() {
                    if !LayeredHashMap::<KnownCondition<LateLoadEliminationReducer<WasmCodeCoverageReducer>>>::contains(
                        &raw mut (*this).known_conditions,
                        condition,
                    ) {
                        // We've already visited the subsequent block's Branch condition, but
                        // we don't know its value right now.
                        break 'no_change;
                    }
                    // The next block {new_dst} is a Merge, and ends with a Branch whose
                    // condition is already known. As per the 2nd optimization, we'll
                    // process {new_dst} right away, and we'll end it with a Goto instead of
                    // its current Branch.
                    GraphVisitor::<LateEscapeAnalysisReducerValueNumberingReducer>::clone_block_and_goto::<
                        AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer,
                        List1GraphVisitor,
                    >(
                        rt::base_after::<AssemblerData, _, _>(Self::asm::<
                            AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer,
                        >(this)),
                        destination_origin,
                    );
                    return V::new();
                } else {
                    // Optimization 2bis:
                    // {condition} hasn't been visited yet, and thus it doesn't have a
                    // mapping to the new graph. However, if it's the result of a Phi whose
                    // input is coming from the current block, then it still makes sense to
                    // inline {destination_origin}: the condition will then be known.
                    if Block::contains(destination_origin, BranchOp::condition(branch).base) {
                        if Operation::is::<{ OperationT::<PhiOp>::OPCODE as u8 }>(Graph::get(
                            AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer::input_graph(Self::asm::<
                                AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer,
                            >(
                                this
                            )),
                            BranchOp::condition(branch).base,
                        )) {
                            GraphVisitor::<LateEscapeAnalysisReducerValueNumberingReducer>::clone_block_and_goto::<
                                AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer,
                                List1GraphVisitor,
                            >(
                                rt::base_after::<AssemblerData, _, _>(Self::asm::<
                                    AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer,
                                >(this)),
                                destination_origin,
                            );
                            return V::new();
                        } else if Self::can_be_constant_folded::<
                            AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer,
                        >(
                            this, BranchOp::condition(branch).base, destination_origin, false, 0
                        ) {
                            // If the {cond} only uses constant Phis that come from the current
                            // block, it's probably worth it to clone the block in order to
                            // constant-fold away the Branch.
                            GraphVisitor::<LateEscapeAnalysisReducerValueNumberingReducer>::clone_block_and_goto::<
                                AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer,
                                List1GraphVisitor,
                            >(
                                rt::base_after::<AssemblerData, _, _>(Self::asm::<
                                    AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer,
                                >(this)),
                                destination_origin,
                            );
                            return V::new();
                        } else {
                            break 'no_change;
                        }
                    }
                }
            } else if Operation::is::<{ OperationT::<ReturnOp>::OPCODE as u8 }>(last_op) {
                // In case of the following pattern, the `Goto` is most likely going to be
                // folded into a jump table, so duplicating Block 5 will only increase the
                // amount of different targets within the jump table.
                //
                // Block 1:
                // [...]
                // SwitchOp()[2, 3, 4]
                //
                // Block 2:    Block 3:    Block 4:
                // Goto  5     Goto  5     Goto  6
                //
                // Block 5:                Block 6:
                // [...]                   [...]
                // ReturnOp
                if Block::predecessor_count(AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer::current_block(
                    Self::asm::<AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer>(this),
                )) == 1
                    && Block::begin(AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer::current_block(
                        Self::asm::<AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer>(this),
                    ))
                    .eq(Graph::next_operation_index(
                        AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer::output_graph(Self::asm::<
                            AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer,
                        >(
                            this
                        )),
                    ))
                {
                    let prev_block = Block::last_predecessor(
                        AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer::current_block(Self::asm::<
                            AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer,
                        >(
                            this
                        )),
                    ) as *const Block;
                    if Operation::is::<{ OperationT::<SwitchOp>::OPCODE as u8 }>(Block::last_operation_mut(
                        prev_block,
                        AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer::output_graph(Self::asm::<
                            AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer,
                        >(
                            this
                        )),
                    )) {
                        break 'no_change;
                    }
                }
                // The destination block in the old graph ends with a Return
                // and the old destination is a merge block, so we can directly
                // inline the destination block in place of the Goto.
                GraphVisitor::<LateEscapeAnalysisReducerValueNumberingReducer>::clone_and_inline_block::<
                    AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer,
                    AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer,
                    List1GraphVisitor,
                >(
                    rt::base_after::<AssemblerData, _, _>(Self::asm::<
                        AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer,
                    >(this)),
                    destination_origin,
                );
                return V::new();
            } else {
                let goto_op = Operation::try_cast::<GotoOp, { OperationT::<GotoOp>::OPCODE as u8 }>(last_op);
                if !goto_op.is_null() {
                    if Block::is_merge((*goto_op).destination)
                        && Block::predecessor_count((*goto_op).destination) > 1
                        && Self::contains_only_phis_and_goto::<
                            AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer,
                        >(this, destination_origin)
                    {
                        // The destination block in the old graph is a merge block that only
                        // merges Phis and immediately jumps to another merge block, so we can
                        // inline it into the current block and jump directly to the outer merge
                        // block.
                        GraphVisitor::<LateEscapeAnalysisReducerValueNumberingReducer>::clone_and_inline_block::<
                            AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer,
                            AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer,
                            List1GraphVisitor,
                        >(
                            rt::base_after::<AssemblerData, _, _>(Self::asm::<
                                AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer,
                            >(this)),
                            destination_origin,
                        );
                        return V::new();
                    }
                }
            }
        }
        V::from_op_index(UniformReducerAdapter::<
            ValueNumberingReducer<AssemblerOpInterfaceLateEscapeAnalysisReducerMemoryOptimizationReducer>,
        >::reduce_goto::<
            EmitProjectionReducer<
                ValueNumberingReducer<AssemblerOpInterfaceLateEscapeAnalysisReducerMemoryOptimizationReducer>,
            >,
            GraphEmitter<StackBottom<AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer, List1GraphVisitor>>,
            AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer,
        >(
            this as *mut UniformReducerAdapter<
                ValueNumberingReducer<AssemblerOpInterfaceLateEscapeAnalysisReducerMemoryOptimizationReducer>,
            >,
            destination,
            is_backedge,
        ))
    }

    #[inline]
    pub unsafe fn reduce_deoptimize_if(
        this: *mut Self,
        condition: V<Word32>,
        frame_state: V<EagerFrameState>,
        negated: bool,
        parameters: *const DeoptimizeParameters,
    ) -> V<None_> {
        'no_change: {
            if should_skip_optimization_step() {
                break 'no_change;
            }
            let mut condition_value = LayeredHashMap::<
                KnownCondition<LateLoadEliminationReducer<WasmCodeCoverageReducer>>,
            >::get(&raw mut (*this).known_conditions, condition);
            if !condition_value.base.base.base.base.base.has_value() {
                LayeredHashMap::<KnownCondition<LateLoadEliminationReducer<WasmCodeCoverageReducer>>>::insert_new_key(
                    &raw mut (*this).known_conditions,
                    condition,
                    if negated {
                        KnownCondition::<LateLoadEliminationReducer<WasmCodeCoverageReducer>>::non_zero()
                    } else {
                        KnownCondition::<LateLoadEliminationReducer<WasmCodeCoverageReducer>>::zero()
                    },
                );
                break 'no_change;
            }
            if ((*optional::<KnownCondition<LateLoadEliminationReducer<WasmCodeCoverageReducer>>>::arrow_mut_2(
                &raw mut condition_value,
            ))
            .is_non_zero()
                && !negated)
                || ((*optional::<KnownCondition<LateLoadEliminationReducer<WasmCodeCoverageReducer>>>::arrow_mut_2(
                    &raw mut condition_value,
                ))
                .is_zero()
                    && negated)
            {
                // The condition is true, so we always deoptimize.
                return V::from_op_index(UniformReducerAdapter::<
                    ValueNumberingReducer<AssemblerOpInterfaceLateEscapeAnalysisReducerMemoryOptimizationReducer>,
                >::reduce_deoptimize::<
                    V<EagerFrameState>,
                    EmitProjectionReducer<
                        ValueNumberingReducer<AssemblerOpInterfaceLateEscapeAnalysisReducerMemoryOptimizationReducer>,
                    >,
                    AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer,
                    GraphEmitter<
                        StackBottom<AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer, List1GraphVisitor>,
                    >,
                    GraphEmitter<
                        StackBottom<AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer, List1GraphVisitor>,
                    >,
                    (),
                    (),
                >(
                    this as *mut UniformReducerAdapter<
                        ValueNumberingReducer<AssemblerOpInterfaceLateEscapeAnalysisReducerMemoryOptimizationReducer>,
                    >,
                    frame_state,
                    parameters,
                ));
            } else {
                // The condition is false, so we never deoptimize.
                return V::invalid();
            }
        }
        V::from_op_index(UniformReducerAdapter::<
            ValueNumberingReducer<AssemblerOpInterfaceLateEscapeAnalysisReducerMemoryOptimizationReducer>,
        >::reduce_deoptimize_if::<
            V<Word32>,
            V<EagerFrameState>,
            EmitProjectionReducer<
                ValueNumberingReducer<AssemblerOpInterfaceLateEscapeAnalysisReducerMemoryOptimizationReducer>,
            >,
            AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer,
            GraphEmitter<StackBottom<AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer, List1GraphVisitor>>,
            ReducerBase<
                GraphEmitter<
                    StackBottom<AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer, List1GraphVisitor>,
                >,
            >,
            ReducerBase<
                GraphEmitter<
                    StackBottom<AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer, List1GraphVisitor>,
                >,
            >,
            GraphEmitter<StackBottom<AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer, List1GraphVisitor>>,
            (),
            (),
        >(
            this as *mut UniformReducerAdapter<
                ValueNumberingReducer<AssemblerOpInterfaceLateEscapeAnalysisReducerMemoryOptimizationReducer>,
            >,
            condition,
            frame_state,
            negated,
            parameters,
        ))
    }

    #[inline]
    pub unsafe fn reduce_trap_if(
        this: *mut Self,
        condition: V<Word32>,
        frame_state: OptionalV<EagerFrameState>,
        negated: bool,
        trap_id: TrapId,
    ) -> V<None_> {
        'no_change: {
            if should_skip_optimization_step() {
                break 'no_change;
            }
            let mut condition_value = LayeredHashMap::<
                KnownCondition<LateLoadEliminationReducer<WasmCodeCoverageReducer>>,
            >::get(&raw mut (*this).known_conditions, condition);
            if !condition_value.base.base.base.base.base.has_value() {
                LayeredHashMap::<KnownCondition<LateLoadEliminationReducer<WasmCodeCoverageReducer>>>::insert_new_key(
                    &raw mut (*this).known_conditions,
                    condition,
                    if negated {
                        KnownCondition::<LateLoadEliminationReducer<WasmCodeCoverageReducer>>::non_zero()
                    } else {
                        KnownCondition::<LateLoadEliminationReducer<WasmCodeCoverageReducer>>::zero()
                    },
                );
                break 'no_change;
            }
            if (*AssemblerOpInterfaceLateEscapeAnalysisReducerMemoryOptimizationReducer::matcher(
                (Self::asm::<AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer>(this) as *const u8)
                    .add(size_of::<AssemblerData>())
                    as *const AssemblerOpInterfaceLateEscapeAnalysisReducerMemoryOptimizationReducer,
            ))
            .is::<{ OPERATION_T_OPCODE as u8 }>(V::<AnyOrNone>::from_v::<Word32>(condition))
            {
                break 'no_change;
            }
            let static_condition =
                AssemblerOpInterfaceLateEscapeAnalysisReducerMemoryOptimizationReducer::word32_constant_i32_3(
                    rt::base_after::<AssemblerData, _, _>(Self::asm::<
                        AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer,
                    >(this)),
                    if (*optional::<KnownCondition<LateLoadEliminationReducer<WasmCodeCoverageReducer>>>::arrow_mut_2(
                        &raw mut condition_value,
                    ))
                    .is_zero()
                    {
                        0
                    } else {
                        1
                    },
                );
            if negated {
                AssemblerOpInterfaceLateEscapeAnalysisReducerMemoryOptimizationReducer::trap_if_not_eager_frame_state(
                    rt::base_after::<AssemblerData, _, _>(Self::asm::<
                        AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer,
                    >(this)),
                    ConstOrV::<Word32, u32>::from_v(static_condition),
                    frame_state,
                    trap_id,
                );
            } else {
                AssemblerOpInterfaceLateEscapeAnalysisReducerMemoryOptimizationReducer::trap_if_eager_frame_state(
                    rt::base_after::<AssemblerData, _, _>(Self::asm::<
                        AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer,
                    >(this)),
                    ConstOrV::<Word32, u32>::from_v(static_condition),
                    frame_state,
                    trap_id,
                );
            }
            return V::invalid();
        }
        V::from_op_index(UniformReducerAdapter::<
            ValueNumberingReducer<AssemblerOpInterfaceLateEscapeAnalysisReducerMemoryOptimizationReducer>,
        >::reduce_trap_if::<
            V<Word32>,
            OptionalV<EagerFrameState>,
            EmitProjectionReducer<
                ValueNumberingReducer<AssemblerOpInterfaceLateEscapeAnalysisReducerMemoryOptimizationReducer>,
            >,
            AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer,
            GraphEmitter<StackBottom<AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer, List1GraphVisitor>>,
            ReducerBase<
                GraphEmitter<
                    StackBottom<AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer, List1GraphVisitor>,
                >,
            >,
            GraphEmitter<StackBottom<AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer, List1GraphVisitor>>,
            (),
            GraphEmitter<StackBottom<AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer, List1GraphVisitor>>,
            ReducerBase<
                GraphEmitter<
                    StackBottom<AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer, List1GraphVisitor>,
                >,
            >,
            (),
        >(
            this as *mut UniformReducerAdapter<
                ValueNumberingReducer<AssemblerOpInterfaceLateEscapeAnalysisReducerMemoryOptimizationReducer>,
            >,
            condition,
            frame_state,
            negated,
            trap_id,
        ))
    }
}

/// Maximum size up to which we allow cloning a block. Cloning too large
/// blocks will lead to increasing the size of the graph too much, which will
/// lead to slower compile time, and larger generated code.
/// TODO(dmercadier): we might want to exclude Phis from this, since they are
/// typically removed when we clone a block. However, computing the number of
/// operations in a block excluding Phis is more costly (because we'd have to
/// iterate all of the operations one by one).
/// TODO(dmercadier): this "13" was selected fairly arbitrarily (= it sounded
/// reasonable). It could be useful to run a few benchmarks to see if we can
/// find a more optimal number.
pub const MAX_OP_COUNT_FOR_CLONING: i32 = 13;

/// We limit the depth of the search to {MAX_DEPTH} in order to avoid
/// potentially visiting a lot of nodes.
pub const MAX_DEPTH: i32 = 4;

#[cfg(not(feature = "libv8.so"))]
impl<Next: Copy, T: Copy, U: Copy> Bind<T, U, (), (), (), (), (), (), (), (), ()> for BranchEliminationReducer<Next>
where
    T: OutputGraph,
{
    #[inline(always)]
    unsafe fn bind(this: *mut Self, new_block: *mut Block) {
        BranchEliminationReducer::<Next>::bind::<T, U>(this, new_block)
    }
}

#[cfg(feature = "unittests")]
rt::forward!(BranchEliminationReducer<EmitProjectionReducer<AssemblerOpInterfaceBranchEliminationReducerGraphVisitor>> as ReduceSwitch<()>: reduce_switch(this: *mut Self, input: V<Word32>, cases: Vector<SwitchOpCase>, default_case: *mut Block, default_hint: BranchHint) -> V<None_> = BranchEliminationReducer::<EmitProjectionReducer<AssemblerOpInterfaceBranchEliminationReducerGraphVisitor>>::reduce_switch);
rt::forward!(BranchEliminationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceLoopStackCheckElisionReducerLateLoadEliminationReducer>>> as machine_optimization_reducer::ReduceSwitch: reduce_switch(this: *mut Self, input: V<Word32>, cases: Vector<SwitchOpCase>, default_case: *mut Block, default_hint: BranchHint) -> V<None_> = BranchEliminationReducer::<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceLoopStackCheckElisionReducerLateLoadEliminationReducer>>>::reduce_switch);
rt::forward!(BranchEliminationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceMachineOptimizationReducerBranchEliminationReducer>>> as machine_optimization_reducer::ReduceSwitch: reduce_switch(this: *mut Self, input: V<Word32>, cases: Vector<SwitchOpCase>, default_case: *mut Block, default_hint: BranchHint) -> V<None_> = BranchEliminationReducer::<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceMachineOptimizationReducerBranchEliminationReducer>>>::reduce_switch);
rt::forward!(BranchEliminationReducer<LateLoadEliminationReducer<WasmCodeCoverageReducer>> as machine_optimization_reducer::ReduceSwitch: reduce_switch(this: *mut Self, input: V<Word32>, cases: Vector<SwitchOpCase>, default_case: *mut Block, default_hint: BranchHint) -> V<None_> = BranchEliminationReducer::<LateLoadEliminationReducer<WasmCodeCoverageReducer>>::reduce_switch);
#[cfg(feature = "unittests")]
rt::forward!(BranchEliminationReducer<MachineOptimizationReducer<EmitProjectionReducer<AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer>>> as ReduceSwitch<()>: reduce_switch(this: *mut Self, input: V<Word32>, cases: Vector<SwitchOpCase>, default_case: *mut Block, default_hint: BranchHint) -> V<None_> = BranchEliminationReducer::<MachineOptimizationReducer<EmitProjectionReducer<AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer>>>::reduce_switch);
#[cfg(feature = "unittests")]
rt::forward!(BranchEliminationReducer<EmitProjectionReducer<AssemblerOpInterfaceBranchEliminationReducerGraphVisitor>> as ReduceBranch: reduce_branch(this: *mut Self, cond: V<Word32>, if_true: *mut Block, if_false: *mut Block, hint: BranchHint) -> V<None_> = BranchEliminationReducer::<EmitProjectionReducer<AssemblerOpInterfaceBranchEliminationReducerGraphVisitor>>::reduce_branch);
rt::forward!(BranchEliminationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceLoopStackCheckElisionReducerLateLoadEliminationReducer>>> as machine_optimization_reducer::ReduceBranch: reduce_branch(this: *mut Self, cond: V<Word32>, if_true: *mut Block, if_false: *mut Block, hint: BranchHint) -> V<None_> = BranchEliminationReducer::<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceLoopStackCheckElisionReducerLateLoadEliminationReducer>>>::reduce_branch);
rt::forward!(BranchEliminationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceMachineOptimizationReducerBranchEliminationReducer>>> as machine_optimization_reducer::ReduceBranch: reduce_branch(this: *mut Self, cond: V<Word32>, if_true: *mut Block, if_false: *mut Block, hint: BranchHint) -> V<None_> = BranchEliminationReducer::<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceMachineOptimizationReducerBranchEliminationReducer>>>::reduce_branch);
rt::forward!(BranchEliminationReducer<LateLoadEliminationReducer<WasmCodeCoverageReducer>> as machine_optimization_reducer::ReduceBranch: reduce_branch(this: *mut Self, cond: V<Word32>, if_true: *mut Block, if_false: *mut Block, hint: BranchHint) -> V<None_> = BranchEliminationReducer::<LateLoadEliminationReducer<WasmCodeCoverageReducer>>::reduce_branch);
#[cfg(feature = "unittests")]
rt::forward!(BranchEliminationReducer<MachineOptimizationReducer<EmitProjectionReducer<AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer>>> as ReduceBranch: reduce_branch(this: *mut Self, cond: V<Word32>, if_true: *mut Block, if_false: *mut Block, hint: BranchHint) -> V<None_> = BranchEliminationReducer::<MachineOptimizationReducer<EmitProjectionReducer<AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer>>>::reduce_branch);
#[cfg(feature = "unittests")]
rt::forward!(BranchEliminationReducer<EmitProjectionReducer<AssemblerOpInterfaceBranchEliminationReducerGraphVisitor>> as ReduceSelect<(), (), (), (), ()>: reduce_select(this: *mut Self, cond: V<Word32>, vtrue: V<Any>, vfalse: V<Any>, rep: RegisterRepresentation, hint: BranchHint, implem: SelectOpImplementation) -> V<Any> = BranchEliminationReducer::<EmitProjectionReducer<AssemblerOpInterfaceBranchEliminationReducerGraphVisitor>>::reduce_select);
rt::forward!(BranchEliminationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceLoopStackCheckElisionReducerLateLoadEliminationReducer>>> as machine_optimization_reducer::ReduceSelect: reduce_select(this: *mut Self, cond: V<Word32>, vtrue: V<Any>, vfalse: V<Any>, rep: RegisterRepresentation, hint: BranchHint, implem: SelectOpImplementation) -> V<Any> = BranchEliminationReducer::<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceLoopStackCheckElisionReducerLateLoadEliminationReducer>>>::reduce_select);
rt::forward!(BranchEliminationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceMachineOptimizationReducerBranchEliminationReducer>>> as machine_optimization_reducer::ReduceSelect: reduce_select(this: *mut Self, cond: V<Word32>, vtrue: V<Any>, vfalse: V<Any>, rep: RegisterRepresentation, hint: BranchHint, implem: SelectOpImplementation) -> V<Any> = BranchEliminationReducer::<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceMachineOptimizationReducerBranchEliminationReducer>>>::reduce_select);
rt::forward!(BranchEliminationReducer<LateLoadEliminationReducer<WasmCodeCoverageReducer>> as machine_optimization_reducer::ReduceSelect: reduce_select(this: *mut Self, cond: V<Word32>, vtrue: V<Any>, vfalse: V<Any>, rep: RegisterRepresentation, hint: BranchHint, implem: SelectOpImplementation) -> V<Any> = BranchEliminationReducer::<LateLoadEliminationReducer<WasmCodeCoverageReducer>>::reduce_select);
#[cfg(feature = "unittests")]
rt::forward!(BranchEliminationReducer<MachineOptimizationReducer<EmitProjectionReducer<AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer>>> as ReduceSelect<(), (), (), (), ()>: reduce_select(this: *mut Self, cond: V<Word32>, vtrue: V<Any>, vfalse: V<Any>, rep: RegisterRepresentation, hint: BranchHint, implem: SelectOpImplementation) -> V<Any> = BranchEliminationReducer::<MachineOptimizationReducer<EmitProjectionReducer<AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer>>>::reduce_select);
#[cfg(not(feature = "libv8.so"))]
rt::forward!(BranchEliminationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceLoopStackCheckElisionReducerLateLoadEliminationReducer>>> as ReduceGoto<(), (), (), (), ()>: reduce_goto(this: *mut Self, destination: *mut Block, is_backedge: bool) -> V<None_> = BranchEliminationReducer::<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceLoopStackCheckElisionReducerLateLoadEliminationReducer>>>::reduce_goto);
#[cfg(not(feature = "libv8.so"))]
rt::forward!(BranchEliminationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceMachineOptimizationReducerBranchEliminationReducer>>> as ReduceGoto<(), (), (), (), ()>: reduce_goto(this: *mut Self, destination: *mut Block, is_backedge: bool) -> V<None_> = BranchEliminationReducer::<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceMachineOptimizationReducerBranchEliminationReducer>>>::reduce_goto);
#[cfg(not(feature = "libv8.so"))]
rt::forward!(BranchEliminationReducer<LateLoadEliminationReducer<WasmCodeCoverageReducer>> as ReduceGoto<(), (), (), (), ()>: reduce_goto(this: *mut Self, destination: *mut Block, is_backedge: bool) -> V<None_> = BranchEliminationReducer::<LateLoadEliminationReducer<WasmCodeCoverageReducer>>::reduce_goto);
#[cfg(feature = "unittests")]
rt::forward!(BranchEliminationReducer<EmitProjectionReducer<AssemblerOpInterfaceBranchEliminationReducerGraphVisitor>> as ReduceDeoptimizeIf: reduce_deoptimize_if(this: *mut Self, condition: V<Word32>, frame_state: V<EagerFrameState>, negated: bool, parameters: *const DeoptimizeParameters) -> V<None_> = BranchEliminationReducer::<EmitProjectionReducer<AssemblerOpInterfaceBranchEliminationReducerGraphVisitor>>::reduce_deoptimize_if);
rt::forward!(BranchEliminationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceLoopStackCheckElisionReducerLateLoadEliminationReducer>>> as machine_optimization_reducer::ReduceDeoptimizeIf: reduce_deoptimize_if(this: *mut Self, condition: V<Word32>, frame_state: V<EagerFrameState>, negated: bool, parameters: *const DeoptimizeParameters) -> V<None_> = BranchEliminationReducer::<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceLoopStackCheckElisionReducerLateLoadEliminationReducer>>>::reduce_deoptimize_if);
rt::forward!(BranchEliminationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceMachineOptimizationReducerBranchEliminationReducer>>> as machine_optimization_reducer::ReduceDeoptimizeIf: reduce_deoptimize_if(this: *mut Self, condition: V<Word32>, frame_state: V<EagerFrameState>, negated: bool, parameters: *const DeoptimizeParameters) -> V<None_> = BranchEliminationReducer::<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceMachineOptimizationReducerBranchEliminationReducer>>>::reduce_deoptimize_if);
rt::forward!(BranchEliminationReducer<LateLoadEliminationReducer<WasmCodeCoverageReducer>> as machine_optimization_reducer::ReduceDeoptimizeIf: reduce_deoptimize_if(this: *mut Self, condition: V<Word32>, frame_state: V<EagerFrameState>, negated: bool, parameters: *const DeoptimizeParameters) -> V<None_> = BranchEliminationReducer::<LateLoadEliminationReducer<WasmCodeCoverageReducer>>::reduce_deoptimize_if);
#[cfg(feature = "unittests")]
rt::forward!(BranchEliminationReducer<MachineOptimizationReducer<EmitProjectionReducer<AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer>>> as ReduceDeoptimizeIf: reduce_deoptimize_if(this: *mut Self, condition: V<Word32>, frame_state: V<EagerFrameState>, negated: bool, parameters: *const DeoptimizeParameters) -> V<None_> = BranchEliminationReducer::<MachineOptimizationReducer<EmitProjectionReducer<AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer>>>::reduce_deoptimize_if);
#[cfg(feature = "unittests")]
rt::forward!(BranchEliminationReducer<EmitProjectionReducer<AssemblerOpInterfaceBranchEliminationReducerGraphVisitor>> as ReduceTrapIf<(), (), (), (), (), ()>: reduce_trap_if(this: *mut Self, condition: V<Word32>, frame_state: OptionalV<EagerFrameState>, negated: bool, trap_id: TrapId) -> V<None_> = BranchEliminationReducer::<EmitProjectionReducer<AssemblerOpInterfaceBranchEliminationReducerGraphVisitor>>::reduce_trap_if);
rt::forward!(BranchEliminationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceLoopStackCheckElisionReducerLateLoadEliminationReducer>>> as machine_optimization_reducer::ReduceTrapIf: reduce_trap_if(this: *mut Self, condition: V<Word32>, frame_state: OptionalV<EagerFrameState>, negated: bool, trap_id: TrapId) -> V<None_> = BranchEliminationReducer::<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceLoopStackCheckElisionReducerLateLoadEliminationReducer>>>::reduce_trap_if);
rt::forward!(BranchEliminationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceMachineOptimizationReducerBranchEliminationReducer>>> as machine_optimization_reducer::ReduceTrapIf: reduce_trap_if(this: *mut Self, condition: V<Word32>, frame_state: OptionalV<EagerFrameState>, negated: bool, trap_id: TrapId) -> V<None_> = BranchEliminationReducer::<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceMachineOptimizationReducerBranchEliminationReducer>>>::reduce_trap_if);
rt::forward!(BranchEliminationReducer<LateLoadEliminationReducer<WasmCodeCoverageReducer>> as machine_optimization_reducer::ReduceTrapIf: reduce_trap_if(this: *mut Self, condition: V<Word32>, frame_state: OptionalV<EagerFrameState>, negated: bool, trap_id: TrapId) -> V<None_> = BranchEliminationReducer::<LateLoadEliminationReducer<WasmCodeCoverageReducer>>::reduce_trap_if);
#[cfg(feature = "unittests")]
rt::forward!(BranchEliminationReducer<MachineOptimizationReducer<EmitProjectionReducer<AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer>>> as ReduceTrapIf<(), (), (), (), (), ()>: reduce_trap_if(this: *mut Self, condition: V<Word32>, frame_state: OptionalV<EagerFrameState>, negated: bool, trap_id: TrapId) -> V<None_> = BranchEliminationReducer::<MachineOptimizationReducer<EmitProjectionReducer<AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer>>>::reduce_trap_if);

#[cfg(feature = "libv8.so")]
#[path = "../../../embed/src/compiler/turboshaft/branch_elimination_reducer.rs"]
mod of_library;
#[cfg(feature = "libv8.so")]
pub use of_library::*;
