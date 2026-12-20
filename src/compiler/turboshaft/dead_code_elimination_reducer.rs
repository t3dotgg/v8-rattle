// Copyright 2022 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/turboshaft/dead-code-elimination-reducer.h

use crate::lib::optional::{OptionalMoveBaseOperationStateLiveness, optional_2};
use crate::lib::tuple::{TupleOperationStateLiveness, tie};
use crate::lib::utility::pair;
use crate::src::base::iterator::iterator_range;
use crate::src::base::small_vector::SmallVector;
use crate::src::base::template_meta_programming::list::{List1GraphVisitor, List1WasmJSLoweringReducer};
use crate::src::compiler::turboshaft::assembler::{
    AssemblerData, AssemblerDeadCodeEliminationReducerStackCheckLoweringReducer, AssemblerMaglevAssertTypesReducer,
    AssemblerOpInterface, AssemblerOpInterfaceDeadCodeEliminationReducerStackCheckLoweringReducer,
    AssemblerOpInterfaceMaglevAssertTypesReducer, EmitProjectionReducer, Goto, GraphEmitter, InputGraph, ReducerBase,
    StackBottom,
};
use crate::src::compiler::turboshaft::assert_types_reducer::{New, ReduceInputGraph};
use crate::src::compiler::turboshaft::branch_elimination_reducer::{Construct, Destroy, PhaseZone};
use crate::src::compiler::turboshaft::copying_phase::{
    Analyze, CanAutoInlineBlocksWithSinglePredecessor, GraphVisitor, ModifiableInputGraph,
};
use crate::src::compiler::turboshaft::duplication_optimization_reducer::DuplicationOptimizationReducer;
use crate::src::compiler::turboshaft::graph::{Block, Graph, OpIndexIterator};
use crate::src::compiler::turboshaft::growable_stacks_reducer::GrowableStacksReducer;
use crate::src::compiler::turboshaft::index::{BlockIndex, None_, OpIndex, V};
use crate::src::compiler::turboshaft::instruction_selection_normalization_reducer::InstructionSelectionNormalizationReducer;
use crate::src::compiler::turboshaft::maglev_assert_types_reducer::MaglevAssertTypesReducer;
use crate::src::compiler::turboshaft::operations::{
    BranchOp, CallOp, CheckExceptionOp, DeadOp, GotoOp, Operation, OperationT, PhiOp, SelectOp, successor_blocks,
};
use crate::src::compiler::turboshaft::sidetable::{
    FixedBlockSidetable, FixedOpIndexSidetable, FixedSidetable, SparseOpIndexSideTable,
};
use crate::src::compiler::turboshaft::stack_check_lowering_reducer::StackCheckLoweringReducer;
use crate::src::compiler::turboshaft::store_store_elimination_reducer::StoreStoreEliminationReducer;
use crate::src::compiler::turboshaft::uniform_reducer_adapter::{
    ReduceCheckExceptionContinuation, ReduceInputGraphOperation, ReduceInputGraphSelect, ReduceSelectContinuation,
    UniformReducerAdapter,
};
use crate::src::compiler::turboshaft::value_numbering_reducer::ValueNumberingReducer;
use crate::src::compiler::turboshaft::wasm_js_lowering_reducer::WasmJSLoweringReducer;
use crate::src::zone::zone::Zone;

// General overview
//
// DeadCodeAnalysis iterates the graph backwards to propagate liveness
// information. This information consists of the ControlState and the
// OperationState.
//
// OperationState reflects the liveness of operations. An operation is live if
//
//   1) The operation has the `is_required_when_unused()` property.
//   2) Any of its outputs is live (is used in a live operation).
//
// If the operation is not live, it is dead and can be eliminated.
//
// ControlState describes to which block we could jump immediately without
// changing the program semantics. That is missing any side effects, required
// control flow or any live operations. This information is then used
// at BranchOps to rewrite them to a GotoOp towards the corresponding block.
// From the output control state(s) c after an operation, the control state c'
// before the operation is computed as follows:
//
//                           | Bi               if ct, cf are Bi or Unreachable
//   c' = [Branch](ct, cf) = {
//                           | not_eliminatable  otherwise
//
// And if c' = Bi, then the BranchOp can be rewritten into GotoOp(Bi).
//
//                           | not_eliminatable  if Op is live
//            c' = [Op](c) = {
//                           | c                otherwise
//
//                           | Bk               if c = Bk
//       c' = [Merge i](c) = { Bi               if Merge i has no live phis
//                           | not_eliminatable  otherwise
//
// Where Merge is an imaginary operation at the start of every merge block. This
// is the important part for the analysis. If block `Merge i` does not have any
// live phi operations, then we don't necessarily need to distinguish the
// control flow paths going into that block and if we further don't encounter
// any live operations along any of the paths leading to `Merge i`
// starting at some BranchOp, we can skip both branches and eliminate the
// control flow entirely by rewriting the BranchOp into a GotoOp(Bi). Notice
// that if the control state already describes a potential Goto-target Bk, then
// we do not replace that in order to track the farthest block we can jump to.

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ControlState {
    pub kind: ControlStateKind,
    pub block: BlockIndex,
}

/// Lattice:
///
///  not_eliminatable
///     /  |  \
///    B1 ... Bn
///     \  |  /
///    Unreachable
///
/// We use ControlState to propagate information during the analysis about how
/// branches can be rewritten. Read the values like this:
/// - not_eliminatable: We cannot rewrite a branch, because we need the control
/// flow (e.g. because we have seen live operations on either branch or need
/// the phi at the merge).
/// - Bj: Control can be rewritten to go directly to Block Bj, because all
/// paths to that block are free of live operations.
/// - Unreachable: This is the bottom element and it represents that we haven't
/// seen anything live yet and are free to rewrite branches to any block
/// reachable from the current block.
#[repr(u32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum ControlStateKind {
    Unreachable,
    Block,
    NotEliminatable,
}

impl ControlState {
    #[inline]
    pub unsafe fn not_eliminatable() -> Self { Self::new(ControlStateKind::NotEliminatable, BlockIndex::invalid()) }

    #[inline]
    pub unsafe fn block(block: BlockIndex) -> Self { Self::new(ControlStateKind::Block, block) }

    #[inline]
    pub unsafe fn unreachable() -> Self { Self::new(ControlStateKind::Unreachable, BlockIndex::invalid()) }

    #[inline]
    pub unsafe fn new(kind: ControlStateKind, block: BlockIndex) -> Self { Self { kind, block } }

    #[inline]
    pub unsafe fn least_upper_bound(lhs: Self, rhs: *const Self) -> Self {
        match lhs.kind {
            ControlStateKind::Unreachable => *rhs,
            ControlStateKind::Block => {
                if matches!((*rhs).kind, ControlStateKind::Unreachable) {
                    return lhs;
                }
                if matches!((*rhs).kind, ControlStateKind::NotEliminatable) {
                    return *rhs;
                }
                if lhs.block.eq((*rhs).block) {
                    return lhs;
                }
                Self::not_eliminatable()
            }
            ControlStateKind::NotEliminatable => lhs,
        }
    }
}

#[inline]
pub unsafe fn eq(lhs: ControlState, rhs: ControlState) -> bool {
    if lhs.kind != rhs.kind {
        return false;
    }
    if matches!(lhs.kind, ControlStateKind::Block) {
        return lhs.block.eq(rhs.block);
    }
    true
}

#[inline]
pub unsafe fn ne(lhs: ControlState, rhs: ControlState) -> bool { !eq(lhs, rhs) }

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OperationState {
    pub _empty: u8,
}

/// Lattice:
///
///   Live
///    |
///   Dead
///
/// Describes the liveness state of an operation.
#[repr(u8)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum OperationStateLiveness {
    Dead,
    Live,
}

impl OperationStateLiveness {
    // The one with this number. There has to be one.
    #[inline(always)]
    pub const fn from_raw(number: u8) -> Self {
        if number > Self::Live as u8 {
            rt::no_enumerator();
        }
        unsafe { std::mem::transmute(number) }
    }
}

impl OperationState {
    #[inline]
    pub unsafe fn least_upper_bound(
        lhs: OperationStateLiveness,
        rhs: OperationStateLiveness,
    ) -> OperationStateLiveness {
        const { assert!(OperationStateLiveness::Dead as i32 == 0 && OperationStateLiveness::Live as i32 == 1) };
        OperationStateLiveness::from_raw((lhs as i32 | rhs as i32) as u8)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeadCodeAnalysis {
    pub graph: *mut Graph,
    pub liveness: FixedOpIndexSidetable<OperationStateLiveness>,
    pub entry_control_state: FixedBlockSidetable<ControlState>,
    pub rewritable_branch_targets: SparseOpIndexSideTable<BlockIndex>,
    /// The stack check at function entry of leaf functions can be eliminated, as
    /// it is guaranteed that another stack check will be hit eventually. This flag
    /// records if the current function is a leaf function.
    pub is_leaf_function: bool,
}

impl DeadCodeAnalysis {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        SparseOpIndexSideTable::<BlockIndex>::destroy(&raw mut (*this).rewritable_branch_targets);
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self, graph: *mut Graph, phase_zone: *mut Zone) {
        (*this).graph = graph;
        (*this).liveness = FixedOpIndexSidetable::<OperationStateLiveness>::with_default_value(
            Graph::op_id_count(graph) as usize,
            OperationStateLiveness::Dead,
            phase_zone,
            graph,
        );
        (*this).entry_control_state = FixedBlockSidetable::<ControlState>::with_initial_value(
            Graph::block_count(graph) as usize,
            ControlState::unreachable(),
            phase_zone,
        );
        SparseOpIndexSideTable::<BlockIndex>::construct(&raw mut (*this).rewritable_branch_targets, phase_zone, graph);
        (*this).is_leaf_function = true;
    }

    #[inline]
    pub unsafe fn run(
        ret: *mut pair<FixedOpIndexSidetable<OperationStateLiveness>, SparseOpIndexSideTable<BlockIndex>>,
        this: *mut Self,
    ) {
        let mut unprocessed_count = Graph::block_count((*this).graph);
        while unprocessed_count > 0 {
            let block_index = BlockIndex::with_id(unprocessed_count.wrapping_sub(1));
            unprocessed_count = unprocessed_count.wrapping_sub(1);
            let block = Graph::get_block_index_mut((*this).graph, block_index) as *const Block;
            Self::process_block(this, block, &raw mut unprocessed_count);
        }
        pair::<FixedOpIndexSidetable<OperationStateLiveness>, SparseOpIndexSideTable<BlockIndex>>::construct_with_u1_move_2::<*mut SparseOpIndexSideTable<BlockIndex>>(ret, &raw mut (*this).liveness, &raw mut (*this).rewritable_branch_targets);
    }

    #[inline]
    pub unsafe fn process_block(this: *mut Self, block: *const Block, unprocessed_count: *mut u32) {
        let mut successors = rt::room!(SmallVector<*mut Block, 4>);
        successor_blocks(&raw mut successors, Block::last_operation_mut(block, (*this).graph));
        let _successors = rt::guard(&raw mut successors);
        let mut control_state = ControlState::unreachable();
        let mut i: usize = 0;
        while i < <SmallVector<*mut Block, 4>>::size(&raw const successors) {
            let r = FixedSidetable::<ControlState, BlockIndex>::index_mut(
                &raw mut (*this).entry_control_state.base,
                Block::index(*<SmallVector<*mut Block, 4>>::index_mut(&raw mut successors, i)),
            ) as *const ControlState;
            control_state = ControlState::least_upper_bound(control_state, r);
            i += 1;
        }
        // If control_state == ControlState::Block(b), then the merge block b is
        // reachable through every path starting at the current block without any
        // live operations.

        let op_range = Graph::operation_indices((*this).graph, block);
        let mut has_live_phis = false;
        let mut it = iterator_range::<OpIndexIterator>::end_2(&raw const op_range);
        while it.ne(iterator_range::<OpIndexIterator>::begin_2(&raw const op_range)) {
            OpIndexIterator::dec(&raw mut it);
            let index = it.deref();
            let op = Graph::get_mut((*this).graph, index) as *const Operation;
            let mut op_state =
                *FixedOpIndexSidetable::<OperationStateLiveness>::index_mut(&raw mut (*this).liveness, index);
            if Operation::is::<{ OperationT::<DeadOp>::OPCODE as u8 }>(op) {
                // Operation is already recognized as dead by a previous analysis.
            } else if Operation::is::<{ OperationT::<CallOp>::OPCODE as u8 }>(op) {
                // The function contains a call, so it's not a leaf function.
                (*this).is_leaf_function = false;
            } else if Operation::is::<{ OperationT::<BranchOp>::OPCODE as u8 }>(op)
                || Operation::is::<{ OperationT::<GotoOp>::OPCODE as u8 }>(op)
            {
                if ne(control_state, ControlState::not_eliminatable()) {
                    // Branch is still dead.
                    // If we know a target block we can rewrite into a goto.
                    if matches!(control_state.kind, ControlStateKind::Block) {
                        let target = control_state.block;
                        *SparseOpIndexSideTable::<BlockIndex>::index(
                            &raw mut (*this).rewritable_branch_targets,
                            index,
                        ) = target;
                    }
                } else {
                    // Branch is live. We cannot rewrite it.
                    op_state = OperationStateLiveness::Live;
                    SparseOpIndexSideTable::<BlockIndex>::remove(&raw mut (*this).rewritable_branch_targets, index);
                }
            } else if Operation::is_required_when_unused(op) {
                op_state = OperationStateLiveness::Live;
            } else if Operation::is::<{ OperationT::<PhiOp>::OPCODE as u8 }>(op) {
                has_live_phis = has_live_phis || matches!(op_state, OperationStateLiveness::Live);
                if Block::is_loop(block) {
                    let phi = Operation::cast::<PhiOp>(op);
                    // Check if the operation state of the input coming from the backedge
                    // changes the liveness of the phi. In that case, trigger a revisit of
                    // the loop.
                    if (*FixedOpIndexSidetable::<OperationStateLiveness>::index_mut(
                        &raw mut (*this).liveness,
                        *OperationT::<PhiOp>::inputs_2(phi as *const OperationT<PhiOp>)
                            .index(PhiOp::LOOP_PHI_BACK_EDGE_INDEX),
                    ) as i32)
                        < op_state as i32
                    {
                        let backedge = Block::last_predecessor(block);
                        // Revisit the loop by increasing the {unprocessed_count} to include
                        // all blocks of the loop.
                        *unprocessed_count = (*unprocessed_count).max(Block::index(backedge).id().wrapping_add(1));
                    }
                }
            }
            // TODO(nicohartmann@): Handle Stack Guards to allow elimination of
            // otherwise empty loops.
            //
            // if(const CallOp* call = op.try_cast<CallOp>()) {
            //   if(std::string(call->descriptor->descriptor->debug_name())
            //     == "StackGuard") {
            //       DCHECK_EQ(op_state, OperationState::Live);
            //       op_state = OperationState::kWeakLive;
            //     }
            // }

            // If everything is still dead. We don't need to update anything.
            if matches!(op_state, OperationStateLiveness::Dead) {
                continue;
            }
            // We have a live operation.
            *FixedOpIndexSidetable::<OperationStateLiveness>::index_mut(&raw mut (*this).liveness, index) = op_state;
            let range = Operation::inputs(op);
            for input in rt::values(range.begin(), range.end()) {
                let old_input_state =
                    *FixedOpIndexSidetable::<OperationStateLiveness>::index_mut(&raw mut (*this).liveness, input);
                let new_input_state = OperationState::least_upper_bound(old_input_state, op_state);
                *FixedOpIndexSidetable::<OperationStateLiveness>::index_mut(&raw mut (*this).liveness, input) =
                    new_input_state;
            }
            if matches!(op_state, OperationStateLiveness::Live) && ne(control_state, ControlState::not_eliminatable()) {
                // This block has live operations, which means that we can't skip it.
                // Reset the ControlState to not_eliminatable.
                control_state = ControlState::not_eliminatable();
            }
        }
        // If this block is a merge and we don't have any live phis, it is a
        // potential target for branch redirection.
        if Block::is_merge(block) {
            if !has_live_phis {
                if !matches!(control_state.kind, ControlStateKind::Block) {
                    control_state = ControlState::block(Block::index(block));
                }
            }
        } else if Block::is_loop(block) {
            // If this is a loop, we reset the control state to avoid jumps into the
            // middle of the loop. In particular, this is required to prevent
            // introducing new backedges when blocks towards the end of the loop body
            // want to jump to a block at the beginning (past the header).
            control_state = ControlState::not_eliminatable();
            if ne(
                *FixedSidetable::<ControlState, BlockIndex>::index_mut(
                    &raw mut (*this).entry_control_state.base,
                    Block::index(block),
                ),
                control_state,
            ) {
                let backedge = Block::last_predecessor(block);
                // Revisit the loop by increasing the {unprocessed_count} to include
                // all blocks of the loop.
                *unprocessed_count = (*unprocessed_count).max(Block::index(backedge).id().wrapping_add(1));
            }
        }
        *FixedSidetable::<ControlState, BlockIndex>::index_mut(
            &raw mut (*this).entry_control_state.base,
            Block::index(block),
        ) = control_state;
    }

    #[inline]
    pub unsafe fn is_leaf_function(this: *const Self) -> bool { (*this).is_leaf_function }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeadCodeEliminationReducer<Next> {
    pub base: UniformReducerAdapter<Next>,
    pub liveness: optional_2<FixedOpIndexSidetable<OperationStateLiveness>, OptionalMoveBaseOperationStateLiveness>,
    pub branch_rewrite_targets: SparseOpIndexSideTable<BlockIndex>,
    pub analyzer: DeadCodeAnalysis,
}

impl<Next: Copy> DeadCodeEliminationReducer<Next> {
    #[inline]
    pub unsafe fn construct<T: Copy, U: Copy>(this: *mut Self)
    where
        Next: Construct<U, (), (), (), (), (), (), (), (), ()>,
        T: PhaseZone + InputGraph + ModifiableInputGraph,
    {
        UniformReducerAdapter::<Next>::construct::<(), (), U, (), (), (), ()>(this as *mut UniformReducerAdapter<Next>);
        (*this).liveness =
            optional_2::<FixedOpIndexSidetable<OperationStateLiveness>, OptionalMoveBaseOperationStateLiveness>::new();
        SparseOpIndexSideTable::<BlockIndex>::construct(
            &raw mut (*this).branch_rewrite_targets,
            <T as PhaseZone>::phase_zone(Self::asm::<T>(this)),
            <T as InputGraph>::input_graph(Self::asm::<T>(this)),
        );
        DeadCodeAnalysis::construct(
            &raw mut (*this).analyzer,
            <T as ModifiableInputGraph>::modifiable_input_graph(Self::asm::<T>(this)),
            <T as PhaseZone>::phase_zone(Self::asm::<T>(this)),
        );
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self)
    where
        Next: Destroy,
    {
        DeadCodeAnalysis::destroy(&raw mut (*this).analyzer);
        SparseOpIndexSideTable::<BlockIndex>::destroy(&raw mut (*this).branch_rewrite_targets);
        optional_2::<FixedOpIndexSidetable<OperationStateLiveness>, OptionalMoveBaseOperationStateLiveness>::destroy_2(
            &raw mut (*this).liveness,
        );
        UniformReducerAdapter::<Next>::destroy(this as *mut UniformReducerAdapter<Next>);
    }

    #[inline]
    pub unsafe fn asm<T: Copy>(this: *mut Self) -> *mut T {
        (this as *mut u8).sub(size_of::<AssemblerData>()) as *mut T
    }

    /// DeadCodeElimination can change the control flow in somewhat unexpected ways
    /// (ie, a block with a single predecessor in the input graph can end up with
    /// multiple predecessors in the output graph), so we prevent the CopyingPhase
    /// from automatically inlining blocks with a single predecessor when we run
    /// the DeadCodeEliminationReducer.
    #[inline]
    pub unsafe fn can_auto_inline_blocks_with_single_predecessor(this: *const Self) -> bool { false }

    #[inline]
    pub unsafe fn analyze(this: *mut Self) {
        // TODO(nicohartmann@): We might want to make this a flag.
        {
            rt::temp!(t, pair<FixedOpIndexSidetable<OperationStateLiveness>, SparseOpIndexSideTable<BlockIndex>>);
            DeadCodeAnalysis::run(t.p(), &raw mut (*this).analyzer);
            let a = t.live();
            TupleOperationStateLiveness::assign_pair(
                &mut tie::<
                    *mut optional_2<
                        FixedOpIndexSidetable<OperationStateLiveness>,
                        OptionalMoveBaseOperationStateLiveness,
                    >,
                    *mut SparseOpIndexSideTable<BlockIndex>,
                    TupleOperationStateLiveness,
                >(&raw mut (*this).liveness, &raw mut (*this).branch_rewrite_targets),
                a,
            );
        }
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation<
        Op: Copy,
        Continuation: Copy,
        T: Copy,
        U: Copy,
        V: Copy,
        W: Copy,
        X: Copy,
        Y: Copy,
        Z: Copy,
        T2: Copy,
        T2_2: Copy,
        T2_3: Copy,
    >(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const Op,
    ) -> OpIndex
    where
        Continuation: ReduceInputGraph<Op, T, U, V, W, X, Y, Z, T2, T2_2, T2_3, T2_2, T2_3> + New<Next>,
    {
        if matches!(*FixedOpIndexSidetable::<OperationStateLiveness>::index_mut(optional_2::<FixedOpIndexSidetable<OperationStateLiveness>, OptionalMoveBaseOperationStateLiveness>::deref_mut(&raw mut (*this).liveness), ig_index), OperationStateLiveness::Dead) {
            return OpIndex::invalid();
        }
        <Continuation as ReduceInputGraph<Op, T, U, V, W, X, Y, Z, T2, T2_2, T2_3, T2_2, T2_3>>::reduce_input_graph(
            &mut <Continuation as New<Next>>::new(this as *mut Next),
            ig_index,
            op,
        )
    }

    #[inline]
    pub unsafe fn try_rewrite_branch<T: Copy, U: Copy, V: Copy>(this: *mut Self, index: OpIndex) -> bool
    where
        AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>: Goto,
        T: InputGraph,
    {
        let mut goto_target = std::ptr::null::<BlockIndex>();
        if SparseOpIndexSideTable::<BlockIndex>::contains(
            &raw const (*this).branch_rewrite_targets,
            index,
            &raw mut goto_target,
        ) {
            <AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>> as Goto>::goto(
                rt::base_after::<AssemblerData, _, _>(Self::asm::<T>(this)),
                GraphVisitor::<V>::map_to_new_graph(
                    (Self::asm::<T>(this) as *const u8).add(size_of::<AssemblerData>()) as *const GraphVisitor<V>,
                    Graph::get_block_index(<T as InputGraph>::input_graph(Self::asm::<T>(this)), *goto_target),
                ),
            );
            return true;
        }
        false
    }
}

impl<Next: Copy, T: Copy, U: Copy> Construct<T, U, (), (), (), (), (), (), (), ()> for DeadCodeEliminationReducer<Next>
where
    Next: Construct<U, (), (), (), (), (), (), (), (), ()>,
    T: PhaseZone + InputGraph + ModifiableInputGraph,
{
    #[inline(always)]
    unsafe fn construct(this: *mut Self) { DeadCodeEliminationReducer::<Next>::construct::<T, U>(this) }
}

impl<Next: Copy> Destroy for DeadCodeEliminationReducer<Next>
where
    Next: Destroy,
{
    #[inline(always)]
    unsafe fn destroy(this: *mut Self) { DeadCodeEliminationReducer::<Next>::destroy(this) }
}

impl DeadCodeEliminationReducer<StackCheckLoweringReducer<StoreStoreEliminationReducer<WasmJSLoweringReducer>>> {
    #[inline]
    pub unsafe fn analyze_emit_projection_reducer(this: *mut Self) {
        // TODO(nicohartmann@): We might want to make this a flag.
        {
            rt::temp!(t, pair<FixedOpIndexSidetable<OperationStateLiveness>, SparseOpIndexSideTable<BlockIndex>>);
            DeadCodeAnalysis::run(t.p(), &raw mut (*this).analyzer);
            let a = t.live();
            TupleOperationStateLiveness::assign_pair(
                &mut tie::<
                    *mut optional_2<
                        FixedOpIndexSidetable<OperationStateLiveness>,
                        OptionalMoveBaseOperationStateLiveness,
                    >,
                    *mut SparseOpIndexSideTable<BlockIndex>,
                    TupleOperationStateLiveness,
                >(&raw mut (*this).liveness, &raw mut (*this).branch_rewrite_targets),
                a,
            );
        }
        StoreStoreEliminationReducer::<WasmJSLoweringReducer>::analyze(
            this as *mut StoreStoreEliminationReducer<WasmJSLoweringReducer>,
        );
    }

    #[inline]
    pub unsafe fn reduce_input_graph_branch(this: *mut Self, ig_index: V<None_>, branch: *const BranchOp) -> V<None_> {
        if Self::try_rewrite_branch::<
            AssemblerMaglevAssertTypesReducer,
            List1WasmJSLoweringReducer,
            MaglevAssertTypesReducer,
        >(this, ig_index.base)
        {
            return V::invalid();
        }
        DuplicationOptimizationReducer::<
            InstructionSelectionNormalizationReducer<
                EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceMaglevAssertTypesReducer>>,
            >,
        >::reduce_input_graph_branch(
            this as *mut DuplicationOptimizationReducer<
                InstructionSelectionNormalizationReducer<
                    EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceMaglevAssertTypesReducer>>,
                >,
            >,
            ig_index,
            branch,
        )
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn reduce_input_graph_goto(this: *mut Self, ig_index: V<None_>, gto: *const GotoOp) -> V<None_> {
        if Self::try_rewrite_branch::<
            AssemblerMaglevAssertTypesReducer,
            List1WasmJSLoweringReducer,
            MaglevAssertTypesReducer,
        >(this, ig_index.base)
        {
            return V::new();
        }
        V::from_op_index(UniformReducerAdapter::<ValueNumberingReducer<AssemblerOpInterfaceMaglevAssertTypesReducer>>::reduce_input_graph_goto_op_index_2::<AssemblerMaglevAssertTypesReducer, List1WasmJSLoweringReducer, MaglevAssertTypesReducer, ReducerBase<GraphEmitter<StackBottom<AssemblerMaglevAssertTypesReducer, List1WasmJSLoweringReducer>>>, MaglevAssertTypesReducer, StackCheckLoweringReducer<StoreStoreEliminationReducer<WasmJSLoweringReducer>>, ValueNumberingReducer<AssemblerOpInterfaceMaglevAssertTypesReducer>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceMaglevAssertTypesReducer>>, GraphEmitter<StackBottom<AssemblerMaglevAssertTypesReducer, List1WasmJSLoweringReducer>>, AssemblerMaglevAssertTypesReducer>(this as *mut UniformReducerAdapter<ValueNumberingReducer<AssemblerOpInterfaceMaglevAssertTypesReducer>>, ig_index.base, gto))
    }
}

impl DeadCodeEliminationReducer<StackCheckLoweringReducer<GrowableStacksReducer>> {
    #[inline]
    pub unsafe fn reduce_input_graph_branch(this: *mut Self, ig_index: V<None_>, branch: *const BranchOp) -> V<None_> {
        if Self::try_rewrite_branch::<
            AssemblerDeadCodeEliminationReducerStackCheckLoweringReducer,
            List1GraphVisitor,
            DeadCodeEliminationReducer<StackCheckLoweringReducer<GrowableStacksReducer>>,
        >(this, ig_index.base)
        {
            return V::invalid();
        }
        DuplicationOptimizationReducer::<
            InstructionSelectionNormalizationReducer<
                EmitProjectionReducer<
                    ValueNumberingReducer<AssemblerOpInterfaceDeadCodeEliminationReducerStackCheckLoweringReducer>,
                >,
            >,
        >::reduce_input_graph_branch(
            this as *mut DuplicationOptimizationReducer<
                InstructionSelectionNormalizationReducer<
                    EmitProjectionReducer<
                        ValueNumberingReducer<AssemblerOpInterfaceDeadCodeEliminationReducerStackCheckLoweringReducer>,
                    >,
                >,
            >,
            ig_index,
            branch,
        )
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn reduce_input_graph_goto(this: *mut Self, ig_index: V<None_>, gto: *const GotoOp) -> V<None_> {
        if Self::try_rewrite_branch::<
            AssemblerDeadCodeEliminationReducerStackCheckLoweringReducer,
            List1GraphVisitor,
            DeadCodeEliminationReducer<StackCheckLoweringReducer<GrowableStacksReducer>>,
        >(this, ig_index.base)
        {
            return V::new();
        }
        V::from_op_index(UniformReducerAdapter::<
            ValueNumberingReducer<AssemblerOpInterfaceDeadCodeEliminationReducerStackCheckLoweringReducer>,
        >::reduce_input_graph_goto_op_index_2::<
            AssemblerDeadCodeEliminationReducerStackCheckLoweringReducer,
            List1GraphVisitor,
            DeadCodeEliminationReducer<StackCheckLoweringReducer<GrowableStacksReducer>>,
            ReducerBase<
                GraphEmitter<
                    StackBottom<AssemblerDeadCodeEliminationReducerStackCheckLoweringReducer, List1GraphVisitor>,
                >,
            >,
            DeadCodeEliminationReducer<StackCheckLoweringReducer<GrowableStacksReducer>>,
            StackCheckLoweringReducer<GrowableStacksReducer>,
            ValueNumberingReducer<AssemblerOpInterfaceDeadCodeEliminationReducerStackCheckLoweringReducer>,
            EmitProjectionReducer<
                ValueNumberingReducer<AssemblerOpInterfaceDeadCodeEliminationReducerStackCheckLoweringReducer>,
            >,
            GraphEmitter<StackBottom<AssemblerDeadCodeEliminationReducerStackCheckLoweringReducer, List1GraphVisitor>>,
            AssemblerDeadCodeEliminationReducerStackCheckLoweringReducer,
        >(
            this as *mut UniformReducerAdapter<
                ValueNumberingReducer<AssemblerOpInterfaceDeadCodeEliminationReducerStackCheckLoweringReducer>,
            >,
            ig_index.base,
            gto,
        ))
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_check_exception_op(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const CheckExceptionOp,
    ) -> OpIndex {
        if matches!(*FixedOpIndexSidetable::<OperationStateLiveness>::index_mut(optional_2::<FixedOpIndexSidetable<OperationStateLiveness>, OptionalMoveBaseOperationStateLiveness>::deref_mut(&raw mut (*this).liveness), ig_index), OperationStateLiveness::Dead) {
            return OpIndex::invalid();
        }
        ReduceCheckExceptionContinuation::<StackCheckLoweringReducer<GrowableStacksReducer>>::reduce_input_graph_dead_code_elimination_reducer(&mut ReduceCheckExceptionContinuation::<StackCheckLoweringReducer<GrowableStacksReducer>>::new(this as *mut StackCheckLoweringReducer<GrowableStacksReducer>), ig_index, op)
    }
}

impl<T: Copy> DeadCodeEliminationReducer<StackCheckLoweringReducer<T>> {
    #[inline]
    pub unsafe fn reduce_input_graph_operation_select_op<U: Copy, V: Copy>(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const SelectOp,
    ) -> OpIndex
    where
        DuplicationOptimizationReducer<
            InstructionSelectionNormalizationReducer<
                EmitProjectionReducer<
                    ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>>,
                >,
            >,
        >: ReduceInputGraphSelect,
    {
        if matches!(*FixedOpIndexSidetable::<OperationStateLiveness>::index_mut(optional_2::<FixedOpIndexSidetable<OperationStateLiveness>, OptionalMoveBaseOperationStateLiveness>::deref_mut(&raw mut (*this).liveness), ig_index), OperationStateLiveness::Dead) {
            return OpIndex::invalid();
        }
        ReduceSelectContinuation::<StackCheckLoweringReducer<T>>::reduce_input_graph_op_index_3::<U, V>(
            &mut ReduceSelectContinuation::<StackCheckLoweringReducer<T>>::new(
                this as *mut StackCheckLoweringReducer<T>,
            ),
            ig_index,
            op,
        )
        .base
    }

    #[inline]
    pub unsafe fn is_leaf_function(this: *const Self) -> bool {
        DeadCodeAnalysis::is_leaf_function(&raw const (*this).analyzer)
    }
}

impl<Next: Copy> CanAutoInlineBlocksWithSinglePredecessor for DeadCodeEliminationReducer<Next> {
    #[inline(always)]
    unsafe fn can_auto_inline_blocks_with_single_predecessor(this: *const Self) -> bool {
        DeadCodeEliminationReducer::<Next>::can_auto_inline_blocks_with_single_predecessor(this)
    }
}

rt::forward!(DeadCodeEliminationReducer<StackCheckLoweringReducer<StoreStoreEliminationReducer<WasmJSLoweringReducer>>> as Analyze<()>: analyze(this: *mut Self) = DeadCodeEliminationReducer::<StackCheckLoweringReducer<StoreStoreEliminationReducer<WasmJSLoweringReducer>>>::analyze_emit_projection_reducer);

#[cfg(not(feature = "libv8.so"))]
impl<
    Op: Copy,
    Continuation: Copy,
    Next: Copy,
    T: Copy,
    U: Copy,
    V: Copy,
    W: Copy,
    X: Copy,
    Y: Copy,
    Z: Copy,
    T2: Copy,
    T2_2: Copy,
    T2_3: Copy,
>
    ReduceInputGraphOperation<
        Op,
        Continuation,
        T,
        U,
        V,
        W,
        X,
        Y,
        Z,
        T2,
        0,
        T2_2,
        T2_3,
        (),
        (),
        (),
        (),
        (),
        (),
        (),
        (),
        (),
        (),
        (),
        (),
        (),
        (),
        (),
        (),
        (),
        (),
        (),
        (),
    > for DeadCodeEliminationReducer<Next>
where
    Continuation: ReduceInputGraph<Op, T, U, V, W, X, Y, Z, T2, T2_2, T2_3, T2_2, T2_3> + New<Next>,
{
    #[inline(always)]
    unsafe fn reduce_input_graph_operation(this: *mut Self, ig_index: OpIndex, op: *const Op) -> OpIndex {
        DeadCodeEliminationReducer::<Next>::reduce_input_graph_operation::<
            Op,
            Continuation,
            T,
            U,
            V,
            W,
            X,
            Y,
            Z,
            T2,
            T2_2,
            T2_3,
        >(this, ig_index, op)
    }
}

#[cfg(feature = "libv8.so")]
#[path = "../../../embed/src/compiler/turboshaft/dead_code_elimination_reducer.rs"]
mod of_library;
#[cfg(feature = "libv8.so")]
pub use of_library::*;
