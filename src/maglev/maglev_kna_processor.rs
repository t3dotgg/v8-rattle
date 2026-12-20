// Copyright 2025 the V8 project authors. All rights reserved.
// Copyright 2026 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/maglev/maglev-kna-processor.cc, src/maglev/maglev-kna-processor.h

use crate::lib::memory::unique_ptr;
use crate::src::base::logging::{check, v8_fatal};
use crate::src::base::threaded_list::{ThreadedListBase, ThreadedListBaseIterator};
use crate::src::codegen::bailout_reason::AbortReason;
use crate::src::common::globals::MaybeAssignedFlag;
use crate::src::compiler::heap_refs::MapRef;
use crate::src::compiler::js_heap_broker::JSHeapBroker;
use crate::src::deoptimizer::deoptimize_reason::DeoptimizeReason;
use crate::src::flags::flags::V8_FLAGS;
use crate::src::maglev::{maglev_graph_optimizer, maglev_ir};
use crate::src::maglev::maglev_basic_block::BasicBlock;
use crate::src::maglev::maglev_compilation_info::MaglevCompilationInfo;
use crate::src::maglev::maglev_compilation_unit::MaglevCompilationUnit;
use crate::src::maglev::maglev_graph::Graph;
use crate::src::maglev::maglev_graph_processor::{
    BlockProcessResult, PostProcessBasicBlock_3, PreProcessBasicBlock_3, PreProcessGraph, ProcessBranchControlNode,
    ProcessJumpLoop, ProcessResult, ProcessWithState_5, ProcessingState,
};
use crate::src::maglev::maglev_interpreter_frame_state::{
    LoopMergePointInterpreterFrameState, MergePointInterpreterFrameState,
};
use crate::src::maglev::maglev_ir::{
    AssumeMap, AssumeType, BasicBlockRef, BranchControlNode, CallBuiltin, ChangeInt32ToFloat64,
    ChangeInt32ToHoleyFloat64, ChangeIntPtrToFloat64, CheckHoleyFloat64NotHoleOrUndefined, CheckInt32IsSmi, CheckMaps,
    CheckMapsWithMigration, CheckMapsWithMigrationAndDeopt, CheckNumber, CheckSmi, CheckString, CheckStringOrOddball,
    CheckStringOrStringWrapper, CheckSymbol, CheckedFloat64ToInt32, CheckedHoleyFloat64ToFloat64,
    CheckedHoleyFloat64ToInt32, CheckedIntPtrToInt32, CheckedNumberOrOddballToFloat64, CheckedNumberToFloat64,
    CheckedNumberToInt32, CheckedSmiTagFloat64, CheckedSmiTagInt32, CheckedSmiTagIntPtr, CheckedSmiTagUint32,
    CheckedSmiUntag, CheckedUint32ToInt32, CheckpointedJump, DeoptFrame, DeoptInfo, EnsureWritableFastElements,
    ExceptionHandlerInfo, Input, Jump, JumpLoop, LoadContextSlot, LoadContextSlotNoCells, LoadDataViewByteLength,
    LoadDataViewDataPointer, LoadFixedArrayElement, LoadTaggedField, LoadTypedArrayLength, MaybeGrowFastElements,
    MigrateMapIfNeeded, Node, NodeBase, NodeTMixin, Opcode, Phi, PropertyKeyType, StoreContextSlotWithWriteBarrier,
    StoreFloat64ContextCell, StoreInt32ContextCell, StoreMap, StoreSmiContextCell, StoreTaggedFieldNoWriteBarrier,
    StoreTaggedFieldWithWriteBarrier, Switch, TerminalControlNode, Throw, ThrowReferenceErrorIfTdzHole,
    TruncateCheckedNumberOrOddballToInt32, TruncateUnsafeNumberOrOddballToInt32, UnconditionalControlNode,
    UnsafeFloat64ToInt32, UnsafeHoleyFloat64ToFloat64, UnsafeHoleyFloat64ToInt32, UnsafeNumberOrOddballToFloat64,
    UnsafeNumberToFloat64, UnsafeSmiTagFloat64, UnsafeSmiTagHoleyFloat64, UnsafeSmiTagInt32, UnsafeSmiTagIntPtr,
    UnsafeSmiTagUint32, UnsafeSmiUntag, ValueNode,
};
use crate::src::maglev::maglev_kna_map::KnaMap;
use crate::src::maglev::maglev_known_node_aspects::{
    AlternativeNodes, ContextStoreResult, EnsureTypeResult, KnownMapsMerger, KnownNodeAspects, KnownNodeAspectsDeleter,
    NodeInfo, ReceiverInput, TransitionSources,
};
use crate::src::maglev::maglev_node_type::{
    NodeType, NodeTypeIsVariant, node_type, node_type_is, static_type_for_map, union_type,
};
use crate::src::maglev::maglev_post_hoc_optimizations_processors::ReachableExceptionHandlerTracker;
use crate::src::maglev::maglev_reducer::{
    GetDeoptFrameForEagerDeopt, MaglevReducerRecomputeKnownNodeAspectsProcessor, ReduceResult,
};
use crate::src::maglev::maglev_tracer::{TraceLogger, TraceNewline, Tracer};
use crate::src::objects::elements_kind::is_rab_gsab_typed_array_elements_kind;
use crate::src::objects::objects::ObjectConversion;
use crate::src::objects::property_details::PropertyConstness;
use crate::src::zone::zone::Zone;
use crate::src::zone::zone_compact_set::ZoneCompactSet;
use crate::src::zone::zone_containers::ZoneVector;

/// Recomputes the Known Node Aspects (KNA) for the entire graph. KNA tracks
/// information about nodes that can be used for optimizations, such as
/// eliminating redundant checks or loads.
///
/// It performs a forward data-flow analysis over the graph. Starting with
/// empty KNA, it iterates through nodes in each basic block. When it
/// encounters a node with potential side effects (e.g., writing to an array or
/// field), it updates the KNA to reflect that some previously known information
/// may no longer be valid. This updated information is then merged into
/// successor basic blocks.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct RecomputeKnownNodeAspectsProcessor {
    pub graph: *mut Graph,
    pub known_node_aspects: unique_ptr<KnownNodeAspects, KnownNodeAspectsDeleter>,
    pub tracker: *mut ReachableExceptionHandlerTracker,
    pub tracer: Tracer,
    pub reducer: MaglevReducerRecomputeKnownNodeAspectsProcessor,
    pub current_node: *mut NodeBase,
}

impl RecomputeKnownNodeAspectsProcessor {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        MaglevReducerRecomputeKnownNodeAspectsProcessor::destroy(&raw mut (*this).reducer);
        Tracer::destroy(&raw mut (*this).tracer);
        unique_ptr::<KnownNodeAspects, KnownNodeAspectsDeleter>::destroy::<(), (), ()>(
            &raw mut (*this).known_node_aspects,
        );
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self, graph: *mut Graph, tracker: *mut ReachableExceptionHandlerTracker) {
        (*this).graph = graph;
        (*this).known_node_aspects = unique_ptr::<KnownNodeAspects, KnownNodeAspectsDeleter>::from_mutrtcvoid(
            std::ptr::null_mut::<rt::c_void>(),
        );
        (*this).tracker = tracker;
        (*this).tracer = Tracer::new(Graph::compilation_info(graph));
        MaglevReducerRecomputeKnownNodeAspectsProcessor::construct(
            &raw mut (*this).reducer,
            this,
            graph,
            std::ptr::null_mut::<MaglevCompilationUnit>(),
        );
        (*this).current_node = std::ptr::null_mut::<NodeBase>();
    }

    #[inline]
    pub unsafe fn pre_process_graph(this: *mut Self, graph: *mut Graph) {
        unique_ptr::<KnownNodeAspects, KnownNodeAspectsDeleter>::assign_move::<(), (), ()>(
            &raw mut (*this).known_node_aspects,
            &mut rt::scoped(KnownNodeAspects::make(Graph::kna_pool(graph))).0,
        );
        let range = Graph::blocks(graph);
        for block in
            rt::values(ZoneVector::<*mut BasicBlock>::begin_mut(range), ZoneVector::<*mut BasicBlock>::end_mut(range))
        {
            if BasicBlock::has_state(block) {
                MergePointInterpreterFrameState::clear_known_node_aspects(BasicBlock::state(block));
            }
        }
    }

    #[inline]
    pub unsafe fn post_process_basic_block(this: *mut Self, block: *mut BasicBlock) -> BlockProcessResult {
        BlockProcessResult::Continue
    }

    #[inline]
    pub unsafe fn current_node(this: *const Self) -> *mut NodeBase { (*this).current_node }

    #[inline]
    pub unsafe fn can_eager_deopt(this: *const Self) -> bool {
        NodeBase::properties(Self::current_node(this)).has_eager_deopt_info()
    }

    #[inline]
    pub unsafe fn get_deopt_frame_for_eager_deopt(this: *mut Self) -> *mut DeoptFrame {
        check!(Self::can_eager_deopt(this), c"CanEagerDeopt()");
        DeoptInfo::top_frame_mut(NodeBase::eager_deopt_info_mut(Self::current_node(this)) as *mut DeoptInfo)
    }

    #[inline]
    pub unsafe fn skip_edge_splits(mut block: *mut BasicBlock) -> *mut BasicBlock {
        while BasicBlock::is_edge_split_block(block) {
            block = UnconditionalControlNode::target(NodeBase::cast_mut::<Jump>(
                BasicBlock::control_node(block) as *mut NodeBase
            ) as *const UnconditionalControlNode);
        }
        block
    }

    #[inline]
    pub unsafe fn pre_process_basic_block(this: *mut Self, block: *mut BasicBlock) -> BlockProcessResult {
        // TODO(victorgomes): Clean up set_current_block usage; now both
        // MaglevGraphOptimizer and RecomputeKnownNodeAspectsProcessor set it.
        MaglevReducerRecomputeKnownNodeAspectsProcessor::set_current_block(&raw mut (*this).reducer, block);
        let mut is_fallthrough = false;
        if BasicBlock::is_loop(block) && MergePointInterpreterFrameState::is_resumable_loop(BasicBlock::state(block)) {
            // TODO(victorgomes): Ideally, we should use the loop backedge KNA cache
            // for all loops.
            MergePointInterpreterFrameState::clear_known_node_aspects(BasicBlock::state(block));
            unique_ptr::<KnownNodeAspects, KnownNodeAspectsDeleter>::assign_move::<(), (), ()>(
                &raw mut (*this).known_node_aspects,
                &mut rt::scoped(KnownNodeAspects::make(Graph::kna_pool((*this).graph))).0,
            );
        } else if BasicBlock::is_loop(block) {
            unique_ptr::<KnownNodeAspects, KnownNodeAspectsDeleter>::assign_move::<(), (), ()>(
                &raw mut (*this).known_node_aspects,
                &mut rt::scoped(MergePointInterpreterFrameState::take_known_node_aspects(BasicBlock::state(block))).0,
            );
            let backedge_known_node_aspects = LoopMergePointInterpreterFrameState::backedge_known_node_aspects(
                MergePointInterpreterFrameState::as_loop_header(BasicBlock::state(block)),
            );
            // Merge saved backedge KNA to the forward one.
            if Self::is_tracing(this) {
                {
                    rt::temp!(t, TraceLogger);
                    TraceLogger::construct(t.p(), &raw const (*this).tracer);
                    TraceLogger::shl_2::<*const KnownNodeAspects>(
                        TraceLogger::shl_trace_newline(
                            TraceLogger::shl_i8::<17>(
                                TraceLogger::shl_trace_newline(
                                    TraceLogger::shl_2::<*const KnownNodeAspects>(
                                        TraceLogger::shl_trace_newline(
                                            TraceLogger::shl_i8::<16>(
                                                TraceLogger::shl_trace_newline(
                                                    TraceLogger::shl_i8::<2>(
                                                        TraceLogger::shl::<u32>(
                                                            TraceLogger::shl_i8::<29>(
                                                                t.live(),
                                                                rt::literal(b"Merging KNA at loop header B\0"),
                                                            ),
                                                            BasicBlock::id(block),
                                                        ),
                                                        rt::literal(b":\0"),
                                                    ),
                                                    TraceNewline { _empty: 0 },
                                                ),
                                                rt::literal(b"## Forward KNA:\0"),
                                            ),
                                            TraceNewline { _empty: 0 },
                                        ),
                                        (*this).known_node_aspects.deref(),
                                    ),
                                    TraceNewline { _empty: 0 },
                                ),
                                rt::literal(b"## Backward KNA:\0"),
                            ),
                            TraceNewline { _empty: 0 },
                        ),
                        backedge_known_node_aspects,
                    );
                }
            }
            KnownNodeAspects::unwrap_identities_and_phis_in_keys(backedge_known_node_aspects);
            KnownNodeAspects::merge_for_loop(
                (*this).known_node_aspects.arrow(),
                backedge_known_node_aspects,
                Self::zone(this),
                LoopMergePointInterpreterFrameState::loop_effects(MergePointInterpreterFrameState::as_loop_header(
                    BasicBlock::state(block),
                )),
                LoopMergePointInterpreterFrameState::loop_has_effects(MergePointInterpreterFrameState::as_loop_header(
                    BasicBlock::state(block),
                )),
            );
        } else if BasicBlock::has_state(block) {
            unique_ptr::<KnownNodeAspects, KnownNodeAspectsDeleter>::assign_move::<(), (), ()>(
                &raw mut (*this).known_node_aspects,
                &mut rt::scoped(MergePointInterpreterFrameState::take_known_node_aspects(BasicBlock::state(block))).0,
            );
        } else if BasicBlock::is_edge_split_block(block) {
            // Clone the next available KNA.
            unique_ptr::<KnownNodeAspects, KnownNodeAspectsDeleter>::assign_move::<(), (), ()>(
                &raw mut (*this).known_node_aspects,
                &mut rt::scoped(MergePointInterpreterFrameState::clone_known_node_aspects(BasicBlock::state(
                    Self::skip_edge_splits(block),
                )))
                .0,
            );
        } else {
            is_fallthrough = true;
        }
        if BasicBlock::is_exception_handler_block(block) {
            KnownNodeAspects::clear_available_expressions((*this).known_node_aspects.arrow());
            KnownNodeAspects::clear_tagged_keyed_properties((*this).known_node_aspects.arrow());
        }
        // We might now have more accurate types for phi inputs; recompute the phi
        // types based on them.
        Self::recompute_phi_types(this, block);
        if !is_fallthrough {
            if Self::is_tracing(this) {
                {
                    rt::temp!(t, TraceLogger);
                    TraceLogger::construct(t.p(), &raw const (*this).tracer);
                    TraceLogger::shl_2::<*const KnownNodeAspects>(
                        TraceLogger::shl_trace_newline(
                            TraceLogger::shl_i8::<2>(
                                TraceLogger::shl::<u32>(
                                    TraceLogger::shl_i8::<24>(t.live(), rt::literal(b"KNA at entry of block B\0")),
                                    BasicBlock::id(block),
                                ),
                                rt::literal(b":\0"),
                            ),
                            TraceNewline { _empty: 0 },
                        ),
                        (*this).known_node_aspects.deref(),
                    );
                }
            }
        }
        BlockProcessResult::Continue
    }

    #[inline]
    pub unsafe fn recompute_phi_types(this: *mut Self, block: *mut BasicBlock) {
        if !BasicBlock::has_state(block) {
            return;
        }
        if BasicBlock::is_exception_handler_block(block) {
            return;
        }
        if !BasicBlock::has_phi(block) {
            return;
        }
        // Loop-header phis can use other phis of the same block
        // as input, so we iterate until we reach a fixpoint.
        let mut changed = false;
        loop {
            changed = false;
            let range = MergePointInterpreterFrameState::phis(BasicBlock::state(block));
            let mut begin = <ThreadedListBase<Phi>>::begin_mut(range);
            let end = <ThreadedListBase<Phi>>::end_mut(range);
            while !begin.eq(end) {
                let phi = *<ThreadedListBaseIterator<Phi>>::deref(&raw mut begin);
                let mut new_type = node_type::NONE;
                let mut i: i32 = 0;
                while i < NodeBase::input_count(&raw const (*phi).base.base) {
                    let input =
                        ValueNode::unwrap_identities_mut(NodeBase::input_node_mut(&raw mut (*phi).base.base, i));
                    let input_type = KnownNodeAspects::get_type_unchecked(
                        (*this).known_node_aspects.arrow(),
                        Self::broker(this),
                        input,
                    );
                    new_type = union_type(new_type, input_type);
                    i += 1;
                }
                let info = KnownNodeAspects::get_or_create_info_for(
                    (*this).known_node_aspects.arrow(),
                    Self::broker(this),
                    phi as *mut ValueNode,
                );
                let old_type = NodeInfo::type_(info);
                NodeInfo::intersect_type(info, new_type);
                changed |= NodeInfo::type_(info) != old_type;
                Phi::set_type(phi, NodeInfo::type_(info));
                <ThreadedListBaseIterator<Phi>>::inc(&raw mut begin);
            }
            if !(changed && BasicBlock::is_loop(block)) {
                break;
            }
        }
    }

    #[inline]
    pub unsafe fn process_throwing_node(this: *mut Self, node: *mut NodeBase, mark_handler_reachable: bool) {
        let info = NodeBase::exception_handler_info_mut(node);
        if ExceptionHandlerInfo::has_exception_handler(info) && !ExceptionHandlerInfo::should_lazy_deopt(info) {
            let exception_handler = ExceptionHandlerInfo::catch_block(info);
            if mark_handler_reachable {
                ReachableExceptionHandlerTracker::mark_reachable((*this).tracker, exception_handler);
            }
            // Temporarily clear the cached constant value before merging into the
            // exception handler so that the catch block does not cache this load. On
            // the exception path, the value is guaranteed to be the_hole, and the
            // catch block may resume a generator that initializes the variable.
            // Restore the cached value afterward for the non-throwing fallthrough
            // path where the value is known not to be the_hole.
            // TODO(verwaest): Look into making loaded_context_constants monotonic,
            // e.g. by folding the hole check into the context load rather than
            // temporarily clearing the cached constant here.
            let mut cached_load: *mut LoadContextSlotNoCells = std::ptr::null_mut::<LoadContextSlotNoCells>();
            let throw_if_hole = NodeBase::try_cast_mut::<
                ThrowReferenceErrorIfTdzHole,
                { NodeBase::OPCODE_OF_THROW_REFERENCE_ERROR_IF_TDZ_HOLE as u16 },
            >(node);
            if !throw_if_hole.is_null() {
                let value = ThrowReferenceErrorIfTdzHole::value_input(throw_if_hole).node();
                let load = NodeBase::try_cast_mut::<
                    LoadContextSlotNoCells,
                    { NodeBase::OPCODE_OF_LOAD_CONTEXT_SLOT_NO_CELLS as u16 },
                >(&raw mut (*value).base.base);
                if !load.is_null()
                    && matches!(LoadContextSlotNoCells::maybe_assigned(load), MaybeAssignedFlag::NotAssigned)
                {
                    let slot = KnownNodeAspects::get_context_cached_value(
                        Self::known_node_aspects(this),
                        NodeBase::input_mut(&raw mut (*load).base.base, 0).node(),
                        LoadContextSlotNoCells::offset(load),
                        MaybeAssignedFlag::NotAssigned,
                    );
                    if *slot == value {
                        cached_load = load;
                        *slot = std::ptr::null_mut::<ValueNode>();
                    }
                }
            }
            Self::merge(this, exception_handler);
            if !cached_load.is_null() {
                *KnownNodeAspects::get_context_cached_value(
                    Self::known_node_aspects(this),
                    NodeBase::input_mut(&raw mut (*cached_load).base.base, 0).node(),
                    LoadContextSlotNoCells::offset(cached_load),
                    MaybeAssignedFlag::NotAssigned,
                ) = cached_load as *mut ValueNode;
            }
        }
    }

    #[inline]
    pub unsafe fn process<NodeT: Copy>(
        this: *mut Self,
        node: *mut NodeT,
        state: *const ProcessingState,
    ) -> ProcessResult {
        (*this).current_node = node as *mut NodeBase;
        Self::mark_possible_side_effect::<NodeT>(this, node);
        Self::process_node_node(this, node as *mut Node)
    }

    #[inline]
    pub unsafe fn process_2<NodeT: Copy>(
        this: *mut Self,
        node: *mut NodeT,
        state: *const ProcessingState,
    ) -> ProcessResult
    where
        Self: ProcessNode<NodeT>,
    {
        (*this).current_node = node as *mut NodeBase;
        Self::mark_possible_side_effect::<NodeT>(this, node);
        <Self as ProcessNode<NodeT>>::process_node(this, node)
    }

    #[inline]
    pub unsafe fn process_3<NodeT: Copy>(
        this: *mut Self,
        node: *mut NodeT,
        state: *const ProcessingState,
    ) -> ProcessResult {
        (*this).current_node = node as *mut NodeBase;
        Self::process_throwing_node(this, node as *mut NodeBase, true);
        Self::mark_possible_side_effect_2::<NodeT>(this, node);
        Self::process_node_node(this, node as *mut Node)
    }

    #[inline]
    pub unsafe fn process_5<NodeT: Copy>(
        this: *mut Self,
        node: *mut NodeT,
        state: *const ProcessingState,
    ) -> ProcessResult {
        (*this).current_node = node as *mut NodeBase;
        Self::process_throwing_node(this, node as *mut NodeBase, true);
        Self::mark_possible_side_effect::<NodeT>(this, node);
        Self::process_node_node(this, node as *mut Node)
    }

    #[inline]
    pub unsafe fn process_9<NodeT: Copy>(
        this: *mut Self,
        node: *mut NodeT,
        state: *const ProcessingState,
    ) -> ProcessResult
    where
        NodeT: ReceiverInput,
        Self: ProcessNodeCheckMapsWithMigrationAndDeopt<NodeT>,
    {
        (*this).current_node = node as *mut NodeBase;
        Self::mark_possible_side_effect_4::<NodeT>(this, node);
        <Self as ProcessNodeCheckMapsWithMigrationAndDeopt<NodeT>>::process_node(this, node)
    }

    #[inline]
    pub unsafe fn process_6<NodeT: Copy>(
        this: *mut Self,
        node: *mut NodeT,
        state: *const ProcessingState,
    ) -> ProcessResult {
        (*this).current_node = node as *mut NodeBase;
        Self::mark_possible_side_effect_2::<NodeT>(this, node);
        Self::process_node_node(this, node as *mut Node)
    }

    #[inline]
    pub unsafe fn process_7<NodeT: Copy>(
        this: *mut Self,
        node: *mut NodeT,
        state: *const ProcessingState,
    ) -> ProcessResult
    where
        Self: ProcessNodeStoreInt32ContextCell<NodeT>,
    {
        (*this).current_node = node as *mut NodeBase;
        Self::mark_possible_side_effect_3::<NodeT>(this, node);
        <Self as ProcessNodeStoreInt32ContextCell<NodeT>>::process_node(this, node)
    }

    #[inline]
    pub unsafe fn process_4<NodeT: Copy>(
        this: *mut Self,
        node: *mut NodeT,
        state: *const ProcessingState,
    ) -> ProcessResult {
        (*this).current_node = node as *mut NodeBase;
        Self::mark_possible_side_effect_3::<NodeT>(this, node);
        Self::process_node_node(this, node as *mut Node)
    }

    #[inline]
    pub unsafe fn process_8<NodeT: Copy>(
        this: *mut Self,
        node: *mut NodeT,
        state: *const ProcessingState,
    ) -> ProcessResult {
        (*this).current_node = node as *mut NodeBase;
        Self::mark_possible_side_effect_5::<NodeT>(this, node);
        Self::process_node_node(this, node as *mut Node)
    }

    #[inline]
    pub unsafe fn process_10<NodeT: Copy>(
        this: *mut Self,
        node: *mut NodeT,
        state: *const ProcessingState,
    ) -> ProcessResult
    where
        NodeT: TransitionSources,
    {
        (*this).current_node = node as *mut NodeBase;
        Self::mark_possible_side_effect_6::<NodeT>(this, node);
        Self::process_node_node(this, node as *mut Node)
    }

    #[inline]
    pub unsafe fn mark_possible_side_effect<NodeT: Copy>(this: *mut Self, node: *mut NodeT) {
        KnownNodeAspects::mark_possible_side_effect_6::<NodeT>(
            Self::known_node_aspects(this),
            node,
            Self::broker(this),
            Graph::is_tracing_enabled((*this).graph),
        );
    }

    #[inline]
    pub unsafe fn mark_possible_side_effect_2<NodeT: Copy>(this: *mut Self, node: *mut NodeT) {
        KnownNodeAspects::mark_possible_side_effect::<NodeT>(
            Self::known_node_aspects(this),
            node,
            Self::broker(this),
            Graph::is_tracing_enabled((*this).graph),
        );
    }

    #[inline]
    pub unsafe fn mark_possible_side_effect_4<NodeT: Copy>(this: *mut Self, node: *mut NodeT)
    where
        NodeT: ReceiverInput,
    {
        KnownNodeAspects::mark_possible_side_effect_3::<NodeT>(
            Self::known_node_aspects(this),
            node,
            Self::broker(this),
            Graph::is_tracing_enabled((*this).graph),
        );
    }

    #[inline]
    pub unsafe fn mark_possible_side_effect_3<NodeT: Copy>(this: *mut Self, node: *mut NodeT) {
        KnownNodeAspects::mark_possible_side_effect_2::<NodeT>(
            Self::known_node_aspects(this),
            node,
            Self::broker(this),
            Graph::is_tracing_enabled((*this).graph),
        );
    }

    #[inline]
    pub unsafe fn mark_possible_side_effect_5<NodeT: Copy>(this: *mut Self, node: *mut NodeT) {
        KnownNodeAspects::mark_possible_side_effect_4::<NodeT>(
            Self::known_node_aspects(this),
            node,
            Self::broker(this),
            Graph::is_tracing_enabled((*this).graph),
        );
    }

    #[inline]
    pub unsafe fn mark_possible_side_effect_6<NodeT: Copy>(this: *mut Self, node: *mut NodeT)
    where
        NodeT: TransitionSources,
    {
        KnownNodeAspects::mark_possible_side_effect_5::<NodeT>(
            Self::known_node_aspects(this),
            node,
            Self::broker(this),
            Graph::is_tracing_enabled((*this).graph),
        );
    }

    #[inline]
    pub unsafe fn process_store_tagged_field<NodeT: Copy>(this: *mut Self, node: *mut NodeT)
    where
        NodeT: IsStoreToContext + ObjectInput + ValueInput + Offset + MaybeAssigned + PropertyKey,
    {
        // If a store to a context, we use the specialized context slot cache.
        if <NodeT as IsStoreToContext>::is_store_to_context(node) {
            Self::process_store_context_slot(
                this,
                <NodeT as ObjectInput>::object_input(node).node(),
                <NodeT as ValueInput>::value_input(node).node(),
                <NodeT as Offset>::offset(node),
                <NodeT as MaybeAssigned>::maybe_assigned(node),
            );
            return;
        }
        // ... otherwise we try the properties cache.
        if <NodeT as PropertyKey>::property_key(node).is_none() {
            return;
        }
        // Transitioning stores only mark maps as stale without clearing
        // loaded_properties, so a store to a tagged field must also invalidate
        // any cached double-field HeapNumber box for the same property name (and
        // vice versa for transitioning double-field box stores).
        if matches!(<NodeT as PropertyKey>::property_key(node).type_(), PropertyKeyType::Name) {
            KnownNodeAspects::clear_loaded_properties_for_key(
                Self::known_node_aspects(this),
                maglev_ir::PropertyKey::double_field(<NodeT as PropertyKey>::property_key(node).name()),
            );
        } else if matches!(<NodeT as PropertyKey>::property_key(node).type_(), PropertyKeyType::DoubleField) {
            KnownNodeAspects::clear_loaded_properties_for_key(
                Self::known_node_aspects(this),
                maglev_ir::PropertyKey::new(<NodeT as PropertyKey>::property_key(node).name()),
            );
        }
        let props_for_key = KnownNodeAspects::get_loaded_properties_for_key(
            Self::known_node_aspects(this),
            PropertyConstness::Mutable,
            <NodeT as PropertyKey>::property_key(node),
        );
        // We don't do any aliasing analysis, so stores clobber all other cached
        // loads of a property with that key. We only need to do this for
        // non-constant properties, since constant properties are known not to
        // change and therefore can't be clobbered.
        // TODO(leszeks): Do some light aliasing analysis here, e.g. checking
        // whether there's an intersection of known maps.
        KnaMap::<*mut ValueNode, *mut ValueNode, 8, 9>::clear(props_for_key);
        *KnaMap::<*mut ValueNode, *mut ValueNode, 8, 9>::index(
            props_for_key,
            &<NodeT as ObjectInput>::object_input(node).node(),
        ) = <NodeT as ValueInput>::value_input(node).node();
    }

    #[inline]
    pub unsafe fn process_load_context_slot<NodeT: Copy>(this: *mut Self, node: *mut NodeT)
    where
        NodeT: maglev_graph_optimizer::MaybeAssigned + maglev_graph_optimizer::Offset,
    {
        let context = NodeBase::input_node_mut(node as *mut NodeBase, 0);
        let assigned = <NodeT as maglev_graph_optimizer::MaybeAssigned>::maybe_assigned(node);
        let cached_value = KnownNodeAspects::get_context_cached_value(
            Self::known_node_aspects(this),
            context,
            <NodeT as maglev_graph_optimizer::Offset>::offset(node),
            assigned,
        );
        if (*cached_value).is_null() {
            *cached_value = node as *mut ValueNode;
        }
        if matches!(assigned, MaybeAssignedFlag::MaybeAssigned) {
            KnownNodeAspects::update_may_have_aliasing_contexts(
                Self::known_node_aspects(this),
                Self::broker(this),
                JSHeapBroker::local_isolate(Self::broker(this)),
                context,
            );
        }
    }

    #[inline]
    pub unsafe fn process_call_builtin(
        this: *mut Self,
        node: *mut CallBuiltin,
        state: *const ProcessingState,
    ) -> ProcessResult {
        (*this).current_node = node as *mut NodeBase;
        Self::process_throwing_node(this, node as *mut NodeBase, true);
        Self::mark_possible_side_effect_call_builtin(this, node);
        Self::process_node_node(this, node as *mut Node)
    }

    #[inline]
    pub unsafe fn process_ensure_writable_fast_elements(
        this: *mut Self,
        node: *mut EnsureWritableFastElements,
        state: *const ProcessingState,
    ) -> ProcessResult {
        (*this).current_node = node as *mut NodeBase;
        Self::mark_possible_side_effect_ensure_writable_fast_elements(this, node);
        Self::process_node_node(this, node as *mut Node)
    }

    #[inline]
    pub unsafe fn process_maybe_grow_fast_elements(
        this: *mut Self,
        node: *mut MaybeGrowFastElements,
        state: *const ProcessingState,
    ) -> ProcessResult {
        (*this).current_node = node as *mut NodeBase;
        Self::mark_possible_side_effect_maybe_grow_fast_elements(this, node);
        Self::process_node_node(this, node as *mut Node)
    }

    #[inline]
    pub unsafe fn process_migrate_map_if_needed(
        this: *mut Self,
        node: *mut MigrateMapIfNeeded,
        state: *const ProcessingState,
    ) -> ProcessResult {
        (*this).current_node = node as *mut NodeBase;
        Self::mark_possible_side_effect_4::<MigrateMapIfNeeded>(this, node);
        Self::process_node_node(this, node as *mut Node)
    }

    #[inline]
    pub unsafe fn process_store_map(
        this: *mut Self,
        node: *mut StoreMap,
        state: *const ProcessingState,
    ) -> ProcessResult {
        (*this).current_node = node as *mut NodeBase;
        Self::mark_possible_side_effect_store_map(this, node);
        Self::process_node_store_map(this, node)
    }

    #[inline]
    pub unsafe fn process_switch(this: *mut Self, node: *mut Switch, state: *const ProcessingState) -> ProcessResult {
        let mut i: i32 = 0;
        while i < Switch::size(node) {
            Self::merge(this, BasicBlockRef::block_ptr(Switch::targets(node).offset(i as isize)));
            i += 1;
        }
        if Switch::has_fallthrough(node) {
            Self::merge(this, Switch::fallthrough(node));
        }
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_branch_control_node(
        this: *mut Self,
        node: *mut BranchControlNode,
        state: *const ProcessingState,
    ) -> ProcessResult {
        Self::merge(this, BranchControlNode::if_true(node));
        Self::merge(this, BranchControlNode::if_false(node));
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_jump(this: *mut Self, node: *mut Jump, state: *const ProcessingState) -> ProcessResult {
        Self::merge_from_dead_source(this, UnconditionalControlNode::target(&raw const (*node).base.base.base.base));
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_checkpointed_jump(
        this: *mut Self,
        node: *mut CheckpointedJump,
        state: *const ProcessingState,
    ) -> ProcessResult {
        Self::merge_from_dead_source(this, UnconditionalControlNode::target(&raw const (*node).base.base.base.base));
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_jump_loop(
        this: *mut Self,
        node: *mut JumpLoop,
        state: *const ProcessingState,
    ) -> ProcessResult {
        unique_ptr::<KnownNodeAspects, KnownNodeAspectsDeleter>::assign_mutrtcvoid(
            &raw mut (*this).known_node_aspects,
            std::ptr::null_mut::<rt::c_void>(),
        );
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_throw(this: *mut Self, node: *mut Throw, state: *const ProcessingState) -> ProcessResult {
        Self::process_throwing_node(this, &raw mut (*node).base.base.base.base.base.base, true);
        unique_ptr::<KnownNodeAspects, KnownNodeAspectsDeleter>::assign_mutrtcvoid(
            &raw mut (*this).known_node_aspects,
            std::ptr::null_mut::<rt::c_void>(),
        );
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_terminal_control_node(
        this: *mut Self,
        node: *mut TerminalControlNode,
        state: *const ProcessingState,
    ) -> ProcessResult {
        unique_ptr::<KnownNodeAspects, KnownNodeAspectsDeleter>::assign_mutrtcvoid(
            &raw mut (*this).known_node_aspects,
            std::ptr::null_mut::<rt::c_void>(),
        );
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn known_node_aspects(this: *mut Self) -> *mut KnownNodeAspects { (*this).known_node_aspects.deref() }

    /// Move or replace the active KNA pointer. Used by
    /// Subgraph<MaglevGraphOptimizer> to maintain a per-branch KNA snapshot during
    /// off-graph subgraph construction.
    #[inline]
    pub unsafe fn take_known_node_aspects(this: *mut Self) -> unique_ptr<KnownNodeAspects, KnownNodeAspectsDeleter> {
        unique_ptr::<KnownNodeAspects, KnownNodeAspectsDeleter>::new_move(&raw mut (*this).known_node_aspects)
    }

    #[inline]
    pub unsafe fn set_known_node_aspects(
        this: *mut Self,
        mut known_node_aspects: unique_ptr<KnownNodeAspects, KnownNodeAspectsDeleter>,
    ) {
        let _known_node_aspects = rt::guard(&raw mut known_node_aspects);
        unique_ptr::<KnownNodeAspects, KnownNodeAspectsDeleter>::assign_move::<(), (), ()>(
            &raw mut (*this).known_node_aspects,
            &raw mut known_node_aspects,
        );
    }

    #[inline]
    pub unsafe fn is_tracing(this: *const Self) -> bool {
        V8_FLAGS.trace_maglev_kna_processor.to_bool()
            && MaglevCompilationInfo::is_tracing_enabled(Graph::compilation_info((*this).graph))
    }

    #[inline]
    pub unsafe fn zone(this: *mut Self) -> *mut Zone { Graph::zone((*this).graph) }

    #[inline]
    pub unsafe fn broker(this: *mut Self) -> *mut JSHeapBroker { Graph::broker((*this).graph) }

    #[inline]
    pub unsafe fn get_or_create_info_for(this: *mut Self, node: *mut ValueNode) -> *mut NodeInfo {
        KnownNodeAspects::get_or_create_info_for(Self::known_node_aspects(this), Self::broker(this), node)
    }

    #[inline]
    pub unsafe fn merge(this: *mut Self, mut block: *mut BasicBlock) {
        block = Self::skip_edge_splits(block);
        // If we don't have state, this must be a fallthrough basic block.
        if !BasicBlock::has_state(block) {
            return;
        }
        MergePointInterpreterFrameState::merge_node_aspects(
            BasicBlock::state(block),
            Self::zone(this),
            (*this).known_node_aspects.deref(),
        );
    }

    /// Like Merge, but consume known_node_aspects instead of copying it.
    #[inline]
    pub unsafe fn merge_from_dead_source(this: *mut Self, mut block: *mut BasicBlock) {
        block = Self::skip_edge_splits(block);
        // If we don't have state, this must be a fallthrough basic block.
        if !BasicBlock::has_state(block) {
            return;
        }
        MergePointInterpreterFrameState::merge_node_aspects_unique_ptr(
            BasicBlock::state(block),
            Self::zone(this),
            unique_ptr::<KnownNodeAspects, KnownNodeAspectsDeleter>::new_move(&raw mut (*this).known_node_aspects),
        );
    }

    #[inline]
    pub unsafe fn mark_possible_side_effect_call_builtin(this: *mut Self, node: *mut CallBuiltin) {
        KnownNodeAspects::mark_possible_side_effect_call_builtin(
            Self::known_node_aspects(this),
            node,
            Self::broker(this),
            Graph::is_tracing_enabled((*this).graph),
        );
    }

    #[inline]
    pub unsafe fn mark_possible_side_effect_ensure_writable_fast_elements(
        this: *mut Self,
        node: *mut EnsureWritableFastElements,
    ) {
        KnownNodeAspects::mark_possible_side_effect_ensure_writable_fast_elements(
            Self::known_node_aspects(this),
            node,
            Self::broker(this),
            Graph::is_tracing_enabled((*this).graph),
        );
    }

    #[inline]
    pub unsafe fn mark_possible_side_effect_maybe_grow_fast_elements(
        this: *mut Self,
        node: *mut MaybeGrowFastElements,
    ) {
        KnownNodeAspects::mark_possible_side_effect_maybe_grow_fast_elements(
            Self::known_node_aspects(this),
            node,
            Self::broker(this),
            Graph::is_tracing_enabled((*this).graph),
        );
    }

    #[inline]
    pub unsafe fn mark_possible_side_effect_store_map(this: *mut Self, node: *mut StoreMap) {
        KnownNodeAspects::mark_possible_side_effect_store_map(
            Self::known_node_aspects(this),
            node,
            Self::broker(this),
            Graph::is_tracing_enabled((*this).graph),
        );
    }

    #[inline]
    pub unsafe fn process_node(this: *mut Self, node: *mut CheckSmi) -> ProcessResult {
        Self::record_type(this, NodeBase::input_node_mut(&raw mut (*node).base.base.base.base.base, 0), node_type::SMI)
    }

    #[inline]
    pub unsafe fn process_node_check_string(this: *mut Self, node: *mut CheckString) -> ProcessResult {
        Self::record_type(
            this,
            NodeBase::input_node_mut(&raw mut (*node).base.base.base.base.base, 0),
            node_type::STRING,
        )
    }

    #[inline]
    pub unsafe fn process_node_check_string_or_string_wrapper(
        this: *mut Self,
        node: *mut CheckStringOrStringWrapper,
    ) -> ProcessResult {
        Self::record_type(
            this,
            NodeBase::input_node_mut(&raw mut (*node).base.base.base.base.base, 0),
            node_type::STRING_OR_STRING_WRAPPER,
        )
    }

    #[inline]
    pub unsafe fn process_node_check_string_or_oddball(
        this: *mut Self,
        node: *mut CheckStringOrOddball,
    ) -> ProcessResult {
        Self::record_type(
            this,
            NodeBase::input_node_mut(&raw mut (*node).base.base.base.base.base, 0),
            node_type::STRING_OR_ODDBALL,
        )
    }

    #[inline]
    pub unsafe fn process_node_check_symbol(this: *mut Self, node: *mut CheckSymbol) -> ProcessResult {
        Self::record_type(
            this,
            NodeBase::input_node_mut(&raw mut (*node).base.base.base.base.base, 0),
            node_type::SYMBOL,
        )
    }

    #[inline]
    pub unsafe fn process_node_check_number(this: *mut Self, node: *mut CheckNumber) -> ProcessResult {
        match CheckNumber::mode(node) {
            ObjectConversion::ToNumber => Self::record_type(
                this,
                NodeBase::input_node_mut(&raw mut (*node).base.base.base.base.base, 0),
                node_type::NUMBER,
            ),
            ObjectConversion::ToNumeric => {
                // Smi, HeapNumber or BigInt.
                Self::record_type(
                    this,
                    NodeBase::input_node_mut(&raw mut (*node).base.base.base.base.base, 0),
                    node_type::NUMERIC,
                )
            }
        }
    }

    #[inline]
    pub unsafe fn process_node_check_holey_float64_not_hole_or_undefined(
        this: *mut Self,
        node: *mut CheckHoleyFloat64NotHoleOrUndefined,
    ) -> ProcessResult {
        Self::record_type(
            this,
            NodeBase::input_node_mut(&raw mut (*node).base.base.base.base.base, 0),
            node_type::NUMBER,
        )
    }

    #[inline]
    pub unsafe fn process_node_unsafe_smi_untag(this: *mut Self, node: *mut UnsafeSmiUntag) -> ProcessResult {
        let info = Self::get_or_create_info_for(
            this,
            NodeBase::input_node_mut(&raw mut (*node).base.base.base.base.base.base, 0),
        );
        if AlternativeNodes::int32(NodeInfo::alternative_mut(info)).is_null() {
            AlternativeNodes::set_int32(NodeInfo::alternative_mut(info), &raw mut (*node).base.base.base.base);
        }
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_node_unsafe_smi_tag_int32(this: *mut Self, node: *mut UnsafeSmiTagInt32) -> ProcessResult {
        let info = Self::get_or_create_info_for(
            this,
            NodeBase::input_node_mut(&raw mut (*node).base.base.base.base.base.base, 0),
        );
        if AlternativeNodes::tagged(NodeInfo::alternative_mut(info)).is_null() {
            AlternativeNodes::set_tagged(NodeInfo::alternative_mut(info), &raw mut (*node).base.base.base.base);
        }
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_node_unsafe_smi_tag_uint32(this: *mut Self, node: *mut UnsafeSmiTagUint32) -> ProcessResult {
        let info = Self::get_or_create_info_for(
            this,
            NodeBase::input_node_mut(&raw mut (*node).base.base.base.base.base.base, 0),
        );
        if AlternativeNodes::tagged(NodeInfo::alternative_mut(info)).is_null() {
            AlternativeNodes::set_tagged(NodeInfo::alternative_mut(info), &raw mut (*node).base.base.base.base);
        }
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_node_unsafe_smi_tag_int_ptr(this: *mut Self, node: *mut UnsafeSmiTagIntPtr) -> ProcessResult {
        let info = Self::get_or_create_info_for(
            this,
            NodeBase::input_node_mut(&raw mut (*node).base.base.base.base.base.base, 0),
        );
        if AlternativeNodes::tagged(NodeInfo::alternative_mut(info)).is_null() {
            AlternativeNodes::set_tagged(NodeInfo::alternative_mut(info), &raw mut (*node).base.base.base.base);
        }
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_node_unsafe_smi_tag_float64(
        this: *mut Self,
        node: *mut UnsafeSmiTagFloat64,
    ) -> ProcessResult {
        let info = Self::get_or_create_info_for(
            this,
            NodeBase::input_node_mut(&raw mut (*node).base.base.base.base.base.base, 0),
        );
        if AlternativeNodes::tagged(NodeInfo::alternative_mut(info)).is_null() {
            AlternativeNodes::set_tagged(NodeInfo::alternative_mut(info), &raw mut (*node).base.base.base.base);
        }
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_node_unsafe_smi_tag_holey_float64(
        this: *mut Self,
        node: *mut UnsafeSmiTagHoleyFloat64,
    ) -> ProcessResult {
        let info = Self::get_or_create_info_for(
            this,
            NodeBase::input_node_mut(&raw mut (*node).base.base.base.base.base.base, 0),
        );
        if AlternativeNodes::tagged(NodeInfo::alternative_mut(info)).is_null() {
            AlternativeNodes::set_tagged(NodeInfo::alternative_mut(info), &raw mut (*node).base.base.base.base);
        }
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_node_truncate_unsafe_number_or_oddball_to_int32(
        this: *mut Self,
        node: *mut TruncateUnsafeNumberOrOddballToInt32,
    ) -> ProcessResult {
        let info = Self::get_or_create_info_for(this, NodeBase::input_node_mut(&raw mut (*node).base.base, 0));
        if AlternativeNodes::truncated_int32_to_number(NodeInfo::alternative_mut(info)).is_null() {
            AlternativeNodes::set_truncated_int32_to_number(NodeInfo::alternative_mut(info), node as *mut ValueNode);
        }
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_node_unsafe_float64_to_int32(
        this: *mut Self,
        node: *mut UnsafeFloat64ToInt32,
    ) -> ProcessResult {
        let info = Self::get_or_create_info_for(
            this,
            NodeBase::input_node_mut(&raw mut (*node).base.base.base.base.base.base, 0),
        );
        if AlternativeNodes::int32(NodeInfo::alternative_mut(info)).is_null() {
            AlternativeNodes::set_int32(NodeInfo::alternative_mut(info), &raw mut (*node).base.base.base.base);
        }
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_node_unsafe_holey_float64_to_int32(
        this: *mut Self,
        node: *mut UnsafeHoleyFloat64ToInt32,
    ) -> ProcessResult {
        let info = Self::get_or_create_info_for(
            this,
            NodeBase::input_node_mut(&raw mut (*node).base.base.base.base.base.base, 0),
        );
        if AlternativeNodes::int32(NodeInfo::alternative_mut(info)).is_null() {
            AlternativeNodes::set_int32(NodeInfo::alternative_mut(info), &raw mut (*node).base.base.base.base);
        }
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_node_change_int_ptr_to_float64(
        this: *mut Self,
        node: *mut ChangeIntPtrToFloat64,
    ) -> ProcessResult {
        let info = Self::get_or_create_info_for(
            this,
            NodeBase::input_node_mut(&raw mut (*node).base.base.base.base.base.base, 0),
        );
        if AlternativeNodes::float64(NodeInfo::alternative_mut(info)).is_null() {
            AlternativeNodes::set_float64(NodeInfo::alternative_mut(info), &raw mut (*node).base.base.base.base);
        }
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_node_unsafe_number_to_float64(
        this: *mut Self,
        node: *mut UnsafeNumberToFloat64,
    ) -> ProcessResult {
        let info = Self::get_or_create_info_for(
            this,
            NodeBase::input_node_mut(&raw mut (*node).base.base.base.base.base.base, 0),
        );
        if AlternativeNodes::float64(NodeInfo::alternative_mut(info)).is_null() {
            AlternativeNodes::set_float64(NodeInfo::alternative_mut(info), &raw mut (*node).base.base.base.base);
        }
        ProcessResult::Continue
    }

    // Note: number_or_oddball->Float64 conversions (such as
    // UnsafeNumberOrOddballToFloat64 and UnsafeHoleyFloat64ToFloat64) lose
    // oddball identity and are promoted to float64 alternative by explicit
    // handlers if and only if KNA has statically proven the input is strictly
    // NodeType::NUMBER without oddballs.

    #[inline]
    pub unsafe fn process_node_check_maps(this: *mut Self, node: *mut CheckMaps) -> ProcessResult {
        // Re-establish map knowledge implied by an emitted check, so that later
        // phases re-running check building (e.g. the graph optimizer) do not
        // pessimize checks that the graph builder could fold.
        Self::record_maps(this, CheckMaps::receiver_input(node).node(), CheckMaps::maps(node))
    }

    #[inline]
    pub unsafe fn process_node_check_maps_with_migration(
        this: *mut Self,
        node: *mut CheckMapsWithMigration,
    ) -> ProcessResult {
        Self::record_maps(this, CheckMapsWithMigration::receiver_input(node).node(), CheckMapsWithMigration::maps(node))
    }

    #[inline]
    pub unsafe fn process_node_check_maps_with_migration_and_deopt(
        this: *mut Self,
        node: *mut CheckMapsWithMigrationAndDeopt,
    ) -> ProcessResult {
        Self::record_maps(
            this,
            CheckMapsWithMigrationAndDeopt::receiver_input(node).node(),
            CheckMapsWithMigrationAndDeopt::maps(node),
        )
    }

    #[inline]
    pub unsafe fn process_node_store_map(this: *mut Self, node: *mut StoreMap) -> ProcessResult {
        let map = StoreMap::map(node);
        let object = StoreMap::value_input_mut(node).node();
        if !NodeInfo::set_possible_maps(
            Self::get_or_create_info_for(this, object),
            &ZoneCompactSet::<MapRef>::with_handle(map),
            !MapRef::is_stable(&raw const map),
            static_type_for_map(map, Self::broker(this)),
            Self::broker(this),
            Self::known_node_aspects(this),
        ) {
            return Self::on_contradiction(this);
        }
        if !MapRef::is_stable(&raw const map) {
            KnownNodeAspects::mark_side_effects_require_invalidation(Self::known_node_aspects(this));
        }
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_node_load_tagged_field(this: *mut Self, node: *mut LoadTaggedField) -> ProcessResult {
        // Re-establish the static type recorded at graph building time (field
        // representation / stable field map derived).
        if LoadTaggedField::type_(node) != node_type::UNKNOWN {
            let result = Self::record_type(this, node as *mut ValueNode, LoadTaggedField::type_(node));
            if !matches!(result, ProcessResult::Continue) {
                return result;
            }
        }
        if LoadTaggedField::stable_field_map(node).has_value() {
            let map = LoadTaggedField::stable_field_map(node).value();
            if !NodeInfo::set_possible_maps(
                Self::get_or_create_info_for(this, node as *mut ValueNode),
                &ZoneCompactSet::<MapRef>::with_handle(map),
                false,
                static_type_for_map(map, Self::broker(this)),
                Self::broker(this),
                Self::known_node_aspects(this),
            ) {
                return Self::on_contradiction(this);
            }
        }
        if !LoadTaggedField::property_key(node).is_none() {
            let props_for_key = KnownNodeAspects::get_loaded_properties_for_key(
                Self::known_node_aspects(this),
                LoadTaggedField::constness(node),
                LoadTaggedField::property_key(node),
            );
            *KnaMap::<*mut ValueNode, *mut ValueNode, 8, 9>::index(
                props_for_key,
                &LoadTaggedField::value_input(node).node(),
            ) = node as *mut ValueNode;
        }
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_node_load_fixed_array_element(
        this: *mut Self,
        node: *mut LoadFixedArrayElement,
    ) -> ProcessResult {
        KnownNodeAspects::record_tagged_keyed_property(
            Self::known_node_aspects(this),
            LoadFixedArrayElement::elements_input(node).node(),
            LoadFixedArrayElement::index_input(node).node(),
            node,
        );
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_node_load_data_view_byte_length(
        this: *mut Self,
        node: *mut LoadDataViewByteLength,
    ) -> ProcessResult {
        let constness: PropertyConstness = if V8_FLAGS.track_array_buffer_views.to_bool() {
            PropertyConstness::Mutable
        } else {
            PropertyConstness::Const
        };
        let props_for_key = KnownNodeAspects::get_loaded_properties_for_key(
            Self::known_node_aspects(this),
            constness,
            maglev_ir::PropertyKey::array_buffer_view_byte_length(),
        );
        *KnaMap::<*mut ValueNode, *mut ValueNode, 8, 9>::index(
            props_for_key,
            &LoadDataViewByteLength::value_input(node).node(),
        ) = &raw mut (*node).base.base.base.base;
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_node_load_data_view_data_pointer(
        this: *mut Self,
        node: *mut LoadDataViewDataPointer,
    ) -> ProcessResult {
        let constness: PropertyConstness = if V8_FLAGS.track_array_buffer_views.to_bool() {
            PropertyConstness::Mutable
        } else {
            PropertyConstness::Const
        };
        let props_for_key = KnownNodeAspects::get_loaded_properties_for_key(
            Self::known_node_aspects(this),
            constness,
            maglev_ir::PropertyKey::array_buffer_view_data_pointer(),
        );
        *KnaMap::<*mut ValueNode, *mut ValueNode, 8, 9>::index(
            props_for_key,
            &LoadDataViewDataPointer::value_input(node).node(),
        ) = &raw mut (*node).base.base.base.base;
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_node_load_typed_array_length(
        this: *mut Self,
        node: *mut LoadTypedArrayLength,
    ) -> ProcessResult {
        if !is_rab_gsab_typed_array_elements_kind(LoadTypedArrayLength::elements_kind(node)) {
            let constness: PropertyConstness = if V8_FLAGS.track_array_buffer_views.to_bool() {
                PropertyConstness::Mutable
            } else {
                PropertyConstness::Const
            };
            let props_for_key = KnownNodeAspects::get_loaded_properties_for_key(
                Self::known_node_aspects(this),
                constness,
                maglev_ir::PropertyKey::typed_array_length(),
            );
            *KnaMap::<*mut ValueNode, *mut ValueNode, 8, 9>::index(
                props_for_key,
                &LoadTypedArrayLength::value_input(node).node(),
            ) = node as *mut ValueNode;
        }
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_store_context_slot(
        this: *mut Self,
        context: *mut ValueNode,
        value: *mut ValueNode,
        offset: i32,
        maybe_assigned: MaybeAssignedFlag,
    ) {
        {
            rt::local!(
                ContextStoreResult,
                t = KnownNodeAspects::record_context_slot_store(
                    Self::known_node_aspects(this),
                    (*this).graph,
                    context,
                    offset,
                    value,
                    maybe_assigned
                )
            );
        }
    }

    #[inline]
    pub unsafe fn process_node_store_tagged_field_no_write_barrier(
        this: *mut Self,
        node: *mut StoreTaggedFieldNoWriteBarrier,
    ) -> ProcessResult {
        Self::process_store_tagged_field::<StoreTaggedFieldNoWriteBarrier>(this, node);
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_node_store_tagged_field_with_write_barrier(
        this: *mut Self,
        node: *mut StoreTaggedFieldWithWriteBarrier,
    ) -> ProcessResult {
        Self::process_store_tagged_field::<StoreTaggedFieldWithWriteBarrier>(this, node);
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_node_load_context_slot(this: *mut Self, node: *mut LoadContextSlot) -> ProcessResult {
        Self::process_load_context_slot::<LoadContextSlot>(this, node);
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_node_load_context_slot_no_cells(
        this: *mut Self,
        node: *mut LoadContextSlotNoCells,
    ) -> ProcessResult {
        Self::process_load_context_slot::<LoadContextSlotNoCells>(this, node);
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_node_store_context_slot_with_write_barrier(
        this: *mut Self,
        node: *mut StoreContextSlotWithWriteBarrier,
    ) -> ProcessResult {
        Self::process_store_context_slot(
            this,
            StoreContextSlotWithWriteBarrier::context_input(node).node(),
            StoreContextSlotWithWriteBarrier::new_value_input(node).node(),
            StoreContextSlotWithWriteBarrier::offset(node),
            MaybeAssignedFlag::MaybeAssigned,
        );
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_node_store_smi_context_cell(
        this: *mut Self,
        node: *mut StoreSmiContextCell,
    ) -> ProcessResult {
        Self::process_store_context_slot(
            this,
            Graph::get_constant((*this).graph, StoreSmiContextCell::context(node).base.base),
            StoreSmiContextCell::value_input(node).node(),
            StoreSmiContextCell::slot_offset(node),
            MaybeAssignedFlag::MaybeAssigned,
        );
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_node_store_int32_context_cell(
        this: *mut Self,
        node: *mut StoreInt32ContextCell,
    ) -> ProcessResult {
        Self::process_store_context_slot(
            this,
            Graph::get_constant((*this).graph, StoreInt32ContextCell::context(node).base.base),
            StoreInt32ContextCell::value_input(node).node(),
            StoreInt32ContextCell::slot_offset(node),
            MaybeAssignedFlag::MaybeAssigned,
        );
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_node_store_float64_context_cell(
        this: *mut Self,
        node: *mut StoreFloat64ContextCell,
    ) -> ProcessResult {
        Self::process_store_context_slot(
            this,
            Graph::get_constant((*this).graph, StoreFloat64ContextCell::context(node).base.base),
            StoreFloat64ContextCell::value_input(node).node(),
            StoreFloat64ContextCell::slot_offset(node),
            MaybeAssignedFlag::MaybeAssigned,
        );
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_node_assume_type(this: *mut Self, node: *mut AssumeType) -> ProcessResult {
        Self::record_type(
            this,
            NodeBase::input_node_mut(&raw mut (*node).base.base.base, 0),
            AssumeType::asserted_type(node),
        )
    }

    #[inline]
    pub unsafe fn process_node_check_int32_is_smi(this: *mut Self, node: *mut CheckInt32IsSmi) -> ProcessResult {
        Self::record_type(this, NodeBase::input_node_mut(&raw mut (*node).base.base.base.base.base, 0), node_type::SMI)
    }

    #[inline]
    pub unsafe fn process_node_node(this: *mut Self, node: *mut Node) -> ProcessResult { ProcessResult::Continue }
}

impl rt::Destroy for RecomputeKnownNodeAspectsProcessor {
    #[inline(always)]
    unsafe fn destroy(this: *mut RecomputeKnownNodeAspectsProcessor) {
        RecomputeKnownNodeAspectsProcessor::destroy(this)
    }
}

rt::forward!(RecomputeKnownNodeAspectsProcessor as PreProcessGraph: pre_process_graph(this: *mut Self, graph: *mut Graph) = Self::pre_process_graph);
rt::forward!(RecomputeKnownNodeAspectsProcessor as PostProcessBasicBlock_3: post_process_basic_block(this: *mut Self, block: *mut BasicBlock) -> BlockProcessResult = Self::post_process_basic_block);
rt::forward!(RecomputeKnownNodeAspectsProcessor as GetDeoptFrameForEagerDeopt: get_deopt_frame_for_eager_deopt(this: *mut Self) -> *mut DeoptFrame = Self::get_deopt_frame_for_eager_deopt);
rt::forward!(RecomputeKnownNodeAspectsProcessor as PreProcessBasicBlock_3: pre_process_basic_block(this: *mut Self, block: *mut BasicBlock) -> BlockProcessResult = Self::pre_process_basic_block);

pub trait ProcessNode<T>: Sized {
    unsafe fn process_node(this: *mut RecomputeKnownNodeAspectsProcessor, node: *mut T) -> ProcessResult;
}

pub trait ProcessNodeCheckMapsWithMigrationAndDeopt<T>: Sized {
    unsafe fn process_node(this: *mut RecomputeKnownNodeAspectsProcessor, node: *mut T) -> ProcessResult;
}

pub trait ProcessNodeStoreInt32ContextCell<T>: Sized {
    unsafe fn process_node(this: *mut RecomputeKnownNodeAspectsProcessor, node: *mut T) -> ProcessResult;
}

impl<NodeT: Copy> ProcessWithState_5<NodeT, 0, (), 0> for RecomputeKnownNodeAspectsProcessor {
    #[inline(always)]
    unsafe fn process(this: *mut Self, node: *mut NodeT, state: *const ProcessingState) -> ProcessResult {
        RecomputeKnownNodeAspectsProcessor::process::<NodeT>(this, node, state)
    }
}

rt::forward!(RecomputeKnownNodeAspectsProcessor as ProcessJumpLoop<Switch>: process(this: *mut Self, node: *mut Switch, state: *const ProcessingState) -> ProcessResult = Self::process_switch);
rt::forward!(RecomputeKnownNodeAspectsProcessor as ProcessBranchControlNode<BranchControlNode>: process(this: *mut Self, node: *mut BranchControlNode, state: *const ProcessingState) -> ProcessResult = Self::process_branch_control_node);
rt::forward!(RecomputeKnownNodeAspectsProcessor as ProcessJumpLoop<Jump>: process(this: *mut Self, node: *mut Jump, state: *const ProcessingState) -> ProcessResult = Self::process_jump);
rt::forward!(RecomputeKnownNodeAspectsProcessor as ProcessJumpLoop<CheckpointedJump>: process(this: *mut Self, node: *mut CheckpointedJump, state: *const ProcessingState) -> ProcessResult = Self::process_checkpointed_jump);
rt::forward!(RecomputeKnownNodeAspectsProcessor as ProcessJumpLoop<JumpLoop>: process(this: *mut Self, node: *mut JumpLoop, state: *const ProcessingState) -> ProcessResult = Self::process_jump_loop);
rt::forward!(RecomputeKnownNodeAspectsProcessor as ProcessJumpLoop<Throw>: process(this: *mut Self, node: *mut Throw, state: *const ProcessingState) -> ProcessResult = Self::process_throw);
rt::forward!(RecomputeKnownNodeAspectsProcessor as ProcessBranchControlNode<TerminalControlNode>: process(this: *mut Self, node: *mut TerminalControlNode, state: *const ProcessingState) -> ProcessResult = Self::process_terminal_control_node);
rt::forward!(RecomputeKnownNodeAspectsProcessor as ProcessNode<CheckSmi>: process_node(this: *mut Self, node: *mut CheckSmi) -> ProcessResult = Self::process_node);
rt::forward!(RecomputeKnownNodeAspectsProcessor as ProcessNode<CheckString>: process_node(this: *mut Self, node: *mut CheckString) -> ProcessResult = Self::process_node_check_string);
rt::forward!(RecomputeKnownNodeAspectsProcessor as ProcessNode<CheckStringOrStringWrapper>: process_node(this: *mut Self, node: *mut CheckStringOrStringWrapper) -> ProcessResult = Self::process_node_check_string_or_string_wrapper);
rt::forward!(RecomputeKnownNodeAspectsProcessor as ProcessNode<CheckStringOrOddball>: process_node(this: *mut Self, node: *mut CheckStringOrOddball) -> ProcessResult = Self::process_node_check_string_or_oddball);
rt::forward!(RecomputeKnownNodeAspectsProcessor as ProcessNode<CheckSymbol>: process_node(this: *mut Self, node: *mut CheckSymbol) -> ProcessResult = Self::process_node_check_symbol);
rt::forward!(RecomputeKnownNodeAspectsProcessor as ProcessNode<CheckNumber>: process_node(this: *mut Self, node: *mut CheckNumber) -> ProcessResult = Self::process_node_check_number);
rt::forward!(RecomputeKnownNodeAspectsProcessor as ProcessNode<CheckHoleyFloat64NotHoleOrUndefined>: process_node(this: *mut Self, node: *mut CheckHoleyFloat64NotHoleOrUndefined) -> ProcessResult = Self::process_node_check_holey_float64_not_hole_or_undefined);
rt::forward!(RecomputeKnownNodeAspectsProcessor as ProcessNode<UnsafeSmiUntag>: process_node(this: *mut Self, node: *mut UnsafeSmiUntag) -> ProcessResult = Self::process_node_unsafe_smi_untag);
rt::forward!(RecomputeKnownNodeAspectsProcessor as ProcessNode<UnsafeSmiTagInt32>: process_node(this: *mut Self, node: *mut UnsafeSmiTagInt32) -> ProcessResult = Self::process_node_unsafe_smi_tag_int32);
rt::forward!(RecomputeKnownNodeAspectsProcessor as ProcessNode<UnsafeSmiTagUint32>: process_node(this: *mut Self, node: *mut UnsafeSmiTagUint32) -> ProcessResult = Self::process_node_unsafe_smi_tag_uint32);
rt::forward!(RecomputeKnownNodeAspectsProcessor as ProcessNode<UnsafeSmiTagIntPtr>: process_node(this: *mut Self, node: *mut UnsafeSmiTagIntPtr) -> ProcessResult = Self::process_node_unsafe_smi_tag_int_ptr);
rt::forward!(RecomputeKnownNodeAspectsProcessor as ProcessNode<UnsafeSmiTagFloat64>: process_node(this: *mut Self, node: *mut UnsafeSmiTagFloat64) -> ProcessResult = Self::process_node_unsafe_smi_tag_float64);
rt::forward!(RecomputeKnownNodeAspectsProcessor as ProcessNode<UnsafeSmiTagHoleyFloat64>: process_node(this: *mut Self, node: *mut UnsafeSmiTagHoleyFloat64) -> ProcessResult = Self::process_node_unsafe_smi_tag_holey_float64);
rt::forward!(RecomputeKnownNodeAspectsProcessor as ProcessNode<TruncateUnsafeNumberOrOddballToInt32>: process_node(this: *mut Self, node: *mut TruncateUnsafeNumberOrOddballToInt32) -> ProcessResult = Self::process_node_truncate_unsafe_number_or_oddball_to_int32);
rt::forward!(RecomputeKnownNodeAspectsProcessor as ProcessNode<UnsafeFloat64ToInt32>: process_node(this: *mut Self, node: *mut UnsafeFloat64ToInt32) -> ProcessResult = Self::process_node_unsafe_float64_to_int32);
rt::forward!(RecomputeKnownNodeAspectsProcessor as ProcessNode<UnsafeHoleyFloat64ToInt32>: process_node(this: *mut Self, node: *mut UnsafeHoleyFloat64ToInt32) -> ProcessResult = Self::process_node_unsafe_holey_float64_to_int32);
rt::forward!(RecomputeKnownNodeAspectsProcessor as ProcessNode<ChangeIntPtrToFloat64>: process_node(this: *mut Self, node: *mut ChangeIntPtrToFloat64) -> ProcessResult = Self::process_node_change_int_ptr_to_float64);
rt::forward!(RecomputeKnownNodeAspectsProcessor as ProcessNode<UnsafeNumberToFloat64>: process_node(this: *mut Self, node: *mut UnsafeNumberToFloat64) -> ProcessResult = Self::process_node_unsafe_number_to_float64);
rt::forward!(RecomputeKnownNodeAspectsProcessor as ProcessNode<CheckMaps>: process_node(this: *mut Self, node: *mut CheckMaps) -> ProcessResult = Self::process_node_check_maps);
rt::forward!(RecomputeKnownNodeAspectsProcessor as ProcessNodeCheckMapsWithMigrationAndDeopt<CheckMapsWithMigration>: process_node(this: *mut Self, node: *mut CheckMapsWithMigration) -> ProcessResult = Self::process_node_check_maps_with_migration);
rt::forward!(RecomputeKnownNodeAspectsProcessor as ProcessNodeCheckMapsWithMigrationAndDeopt<CheckMapsWithMigrationAndDeopt>: process_node(this: *mut Self, node: *mut CheckMapsWithMigrationAndDeopt) -> ProcessResult = Self::process_node_check_maps_with_migration_and_deopt);
rt::forward!(RecomputeKnownNodeAspectsProcessor as ProcessNode<LoadTaggedField>: process_node(this: *mut Self, node: *mut LoadTaggedField) -> ProcessResult = Self::process_node_load_tagged_field);
rt::forward!(RecomputeKnownNodeAspectsProcessor as ProcessNode<LoadFixedArrayElement>: process_node(this: *mut Self, node: *mut LoadFixedArrayElement) -> ProcessResult = Self::process_node_load_fixed_array_element);
rt::forward!(RecomputeKnownNodeAspectsProcessor as ProcessNode<LoadDataViewByteLength>: process_node(this: *mut Self, node: *mut LoadDataViewByteLength) -> ProcessResult = Self::process_node_load_data_view_byte_length);
rt::forward!(RecomputeKnownNodeAspectsProcessor as ProcessNode<LoadDataViewDataPointer>: process_node(this: *mut Self, node: *mut LoadDataViewDataPointer) -> ProcessResult = Self::process_node_load_data_view_data_pointer);
rt::forward!(RecomputeKnownNodeAspectsProcessor as ProcessNode<LoadTypedArrayLength>: process_node(this: *mut Self, node: *mut LoadTypedArrayLength) -> ProcessResult = Self::process_node_load_typed_array_length);

pub trait ObjectInput: Sized {
    unsafe fn object_input(this: *mut Self) -> Input;
}

pub trait ValueInput: Sized {
    unsafe fn value_input(this: *mut Self) -> Input;
}

pub trait Offset: Sized {
    unsafe fn offset(this: *const Self) -> i32;
}

pub trait IsStoreToContext: Sized {
    unsafe fn is_store_to_context(this: *const Self) -> bool;
}

pub trait MaybeAssigned: Sized {
    unsafe fn maybe_assigned(this: *const Self) -> MaybeAssignedFlag;
}

pub trait PropertyKey: Sized {
    unsafe fn property_key(this: *const Self) -> maglev_ir::PropertyKey;
}

rt::forward!(RecomputeKnownNodeAspectsProcessor as ProcessNodeStoreInt32ContextCell<StoreTaggedFieldNoWriteBarrier>: process_node(this: *mut Self, node: *mut StoreTaggedFieldNoWriteBarrier) -> ProcessResult = Self::process_node_store_tagged_field_no_write_barrier);
rt::forward!(RecomputeKnownNodeAspectsProcessor as ProcessNodeStoreInt32ContextCell<StoreTaggedFieldWithWriteBarrier>: process_node(this: *mut Self, node: *mut StoreTaggedFieldWithWriteBarrier) -> ProcessResult = Self::process_node_store_tagged_field_with_write_barrier);
rt::forward!(RecomputeKnownNodeAspectsProcessor as ProcessNode<LoadContextSlot>: process_node(this: *mut Self, node: *mut LoadContextSlot) -> ProcessResult = Self::process_node_load_context_slot);
rt::forward!(RecomputeKnownNodeAspectsProcessor as ProcessNode<LoadContextSlotNoCells>: process_node(this: *mut Self, node: *mut LoadContextSlotNoCells) -> ProcessResult = Self::process_node_load_context_slot_no_cells);
rt::forward!(RecomputeKnownNodeAspectsProcessor as ProcessNodeStoreInt32ContextCell<StoreContextSlotWithWriteBarrier>: process_node(this: *mut Self, node: *mut StoreContextSlotWithWriteBarrier) -> ProcessResult = Self::process_node_store_context_slot_with_write_barrier);
rt::forward!(RecomputeKnownNodeAspectsProcessor as ProcessNodeStoreInt32ContextCell<StoreSmiContextCell>: process_node(this: *mut Self, node: *mut StoreSmiContextCell) -> ProcessResult = Self::process_node_store_smi_context_cell);
rt::forward!(RecomputeKnownNodeAspectsProcessor as ProcessNodeStoreInt32ContextCell<StoreInt32ContextCell>: process_node(this: *mut Self, node: *mut StoreInt32ContextCell) -> ProcessResult = Self::process_node_store_int32_context_cell);
rt::forward!(RecomputeKnownNodeAspectsProcessor as ProcessNodeStoreInt32ContextCell<StoreFloat64ContextCell>: process_node(this: *mut Self, node: *mut StoreFloat64ContextCell) -> ProcessResult = Self::process_node_store_float64_context_cell);
rt::forward!(RecomputeKnownNodeAspectsProcessor as ProcessNode<AssumeType>: process_node(this: *mut Self, node: *mut AssumeType) -> ProcessResult = Self::process_node_assume_type);
rt::forward!(RecomputeKnownNodeAspectsProcessor as ProcessNode<CheckInt32IsSmi>: process_node(this: *mut Self, node: *mut CheckInt32IsSmi) -> ProcessResult = Self::process_node_check_int32_is_smi);

impl RecomputeKnownNodeAspectsProcessor {
    pub unsafe fn on_contradiction(this: *mut Self) -> ProcessResult {
        let result: ReduceResult = if NodeBase::properties(Self::current_node(this)).can_eager_deopt() {
            // TODO(marja): Ideally, we would detect the empty type already when
            // MaglevGraphOptimizer processes the node and just insert an Abort here.
            // However, the current MaglevGraphOptimizer is incomplete, and sometimes
            // this is where empty types pop up the first time, thus we need to deopt
            // gracefully.
            MaglevReducerRecomputeKnownNodeAspectsProcessor::emit_unconditional_deopt(
                &raw mut (*this).reducer,
                DeoptimizeReason::WrongValue,
            )
        } else {
            // We should never produce an empty type here but still execute the
            // code we generate after. This can be reached from AssumeType and from
            // re-establishing recorded facts on loads and inlined-call-result
            // wrappers.
            check!(matches!(NodeBase::opcode(Self::current_node(this)), Opcode::AssumeType) || matches!(NodeBase::opcode(Self::current_node(this)), Opcode::AssumeMap) || matches!(NodeBase::opcode(Self::current_node(this)), Opcode::LoadTaggedField) || matches!(NodeBase::opcode(Self::current_node(this)), Opcode::StoreMap) || matches!(NodeBase::opcode(Self::current_node(this)), Opcode::ReturnedValue) || matches!(NodeBase::opcode(Self::current_node(this)), Opcode::Identity), c"current_node()->opcode() == Opcode::kAssumeType || current_node()->opcode() == Opcode::kAssumeMap || current_node()->opcode() == Opcode::kLoadTaggedField || current_node()->opcode() == Opcode::kStoreMap || current_node()->opcode() == Opcode::kReturnedValue || current_node()->opcode() == Opcode::kIdentity");
            MaglevReducerRecomputeKnownNodeAspectsProcessor::build_abort(
                &raw mut (*this).reducer,
                AbortReason::Unreachable,
            )
        };
        check!(result.base.is_done_with_abort(), c"result.IsDoneWithAbort()");
        ProcessResult::TruncateBlock
    }

    pub unsafe fn record_type(this: *mut Self, node: *mut ValueNode, type_: NodeType) -> ProcessResult {
        if matches!(
            KnownNodeAspects::ensure_type(
                Self::known_node_aspects(this),
                Self::broker(this),
                node,
                type_,
                std::ptr::null_mut::<NodeType>()
            ),
            EnsureTypeResult::Contradiction
        ) {
            return Self::on_contradiction(this);
        }
        ProcessResult::Continue
    }

    pub unsafe fn record_maps(
        this: *mut Self,
        object: *mut ValueNode,
        maps: *const ZoneCompactSet<MapRef>,
    ) -> ProcessResult {
        let mut merger = KnownMapsMerger::<ZoneCompactSet<MapRef>>::new(Self::broker(this), Self::zone(this), maps);
        KnownMapsMerger::<ZoneCompactSet<MapRef>>::intersect_with_known_node_aspects_zone_compact_set(
            &raw mut merger,
            object,
            Self::known_node_aspects(this),
        );
        if (*KnownMapsMerger::<ZoneCompactSet<MapRef>>::intersect_set(&raw const merger)).is_empty() {
            return Self::on_contradiction(this);
        }
        if !KnownMapsMerger::<ZoneCompactSet<MapRef>>::update_known_node_aspects(
            &raw mut merger,
            object,
            Self::known_node_aspects(this),
        ) {
            return Self::on_contradiction(this);
        }
        ProcessResult::Continue
    }

    pub unsafe fn process_node_assume_map(this: *mut Self, node: *mut AssumeMap) -> ProcessResult {
        Self::record_maps(this, AssumeMap::object_input(node).node(), AssumeMap::maps(node))
    }
}

rt::forward!(RecomputeKnownNodeAspectsProcessor as ProcessNode<AssumeMap>: process_node(this: *mut Self, node: *mut AssumeMap) -> ProcessResult = Self::process_node_assume_map);

pub unsafe fn assumed_or_static_input_type<NodeT: Copy>(node: *mut NodeT, default_type: NodeType) -> NodeType {
    default_type
}

pub unsafe fn assumed_or_static_input_type_truncate_checked_number_or_oddball_to_int32(
    node: *mut TruncateCheckedNumberOrOddballToInt32,
    default_type: NodeType,
) -> NodeType {
    TruncateCheckedNumberOrOddballToInt32::assumed_input_type(node)
}

impl RecomputeKnownNodeAspectsProcessor {
    pub unsafe fn process_node_checked_smi_tag_int32(this: *mut Self, node: *mut CheckedSmiTagInt32) -> ProcessResult {
        let info = Self::get_or_create_info_for(
            this,
            NodeBase::input_node_mut(&raw mut (*node).base.base.base.base.base.base, 0),
        );
        if AlternativeNodes::tagged(NodeInfo::alternative_mut(info)).is_null() {
            AlternativeNodes::set_tagged(NodeInfo::alternative_mut(info), &raw mut (*node).base.base.base.base);
        }
        NodeInfo::intersect_type(info, assumed_or_static_input_type::<CheckedSmiTagInt32>(node, node_type::SMI));
        if NodeInfo::type_(info) == node_type::NONE {
            let result = MaglevReducerRecomputeKnownNodeAspectsProcessor::emit_unconditional_deopt(
                &raw mut (*this).reducer,
                DeoptimizeReason::WrongValue,
            );
            rt::check!(result.base.is_done_with_abort(), v8_fatal, c"result.IsDoneWithAbort()");
            return ProcessResult::TruncateBlock;
        }
        ProcessResult::Continue
    }

    pub unsafe fn process_node_checked_holey_float64_to_int32(
        this: *mut Self,
        node: *mut CheckedHoleyFloat64ToInt32,
    ) -> ProcessResult {
        let info = Self::get_or_create_info_for(
            this,
            NodeBase::input_node_mut(&raw mut (*node).base.base.base.base.base.base, 0),
        );
        if AlternativeNodes::int32(NodeInfo::alternative_mut(info)).is_null() {
            AlternativeNodes::set_int32(NodeInfo::alternative_mut(info), &raw mut (*node).base.base.base.base);
        }
        NodeInfo::intersect_type(
            info,
            assumed_or_static_input_type::<CheckedHoleyFloat64ToInt32>(node, node_type::NUMBER),
        );
        if NodeInfo::type_(info) == node_type::NONE {
            let result = MaglevReducerRecomputeKnownNodeAspectsProcessor::emit_unconditional_deopt(
                &raw mut (*this).reducer,
                DeoptimizeReason::WrongValue,
            );
            rt::check!(result.base.is_done_with_abort(), v8_fatal, c"result.IsDoneWithAbort()");
            return ProcessResult::TruncateBlock;
        }
        ProcessResult::Continue
    }

    pub unsafe fn process_node_change_int32_to_holey_float64(
        this: *mut Self,
        node: *mut ChangeInt32ToHoleyFloat64,
    ) -> ProcessResult {
        let info = Self::get_or_create_info_for(
            this,
            NodeBase::input_node_mut(&raw mut (*node).base.base.base.base.base.base, 0),
        );
        if AlternativeNodes::holey_float64(NodeInfo::alternative_mut(info)).is_null() {
            AlternativeNodes::set_holey_float64(NodeInfo::alternative_mut(info), &raw mut (*node).base.base.base.base);
        }
        NodeInfo::intersect_type(
            info,
            assumed_or_static_input_type::<ChangeInt32ToHoleyFloat64>(node, node_type::NUMBER),
        );
        if NodeInfo::type_(info) == node_type::NONE {
            rt::check!(matches!(NodeTMixin::<NodeTMixin<ValueNode, ChangeInt32ToHoleyFloat64>, ChangeInt32ToHoleyFloat64>::opcode::<{ NodeBase::OPCODE_OF_CHANGE_INT32_TO_HOLEY_FLOAT64 as u16 }>(&raw const (*node).base.base), Opcode::ChangeInt32ToFloat64) || matches!(NodeTMixin::<NodeTMixin<ValueNode, ChangeInt32ToHoleyFloat64>, ChangeInt32ToHoleyFloat64>::opcode::<{ NodeBase::OPCODE_OF_CHANGE_INT32_TO_HOLEY_FLOAT64 as u16 }>(&raw const (*node).base.base), Opcode::ChangeInt32ToHoleyFloat64), v8_fatal, c"node->opcode() == Opcode::kChangeInt32ToFloat64 || node->opcode() == Opcode::kChangeInt32ToHoleyFloat64");
            let result = MaglevReducerRecomputeKnownNodeAspectsProcessor::build_abort(
                &raw mut (*this).reducer,
                AbortReason::Unreachable,
            );
            rt::check!(result.base.is_done_with_abort(), v8_fatal, c"result.IsDoneWithAbort()");
            return ProcessResult::TruncateBlock;
        }
        ProcessResult::Continue
    }

    pub unsafe fn process_node_checked_number_to_float64(
        this: *mut Self,
        node: *mut CheckedNumberToFloat64,
    ) -> ProcessResult {
        let info = Self::get_or_create_info_for(
            this,
            NodeBase::input_node_mut(&raw mut (*node).base.base.base.base.base.base, 0),
        );
        if AlternativeNodes::float64(NodeInfo::alternative_mut(info)).is_null() {
            AlternativeNodes::set_float64(NodeInfo::alternative_mut(info), &raw mut (*node).base.base.base.base);
        }
        NodeInfo::intersect_type(info, assumed_or_static_input_type::<CheckedNumberToFloat64>(node, node_type::NUMBER));
        if NodeInfo::type_(info) == node_type::NONE {
            let result = MaglevReducerRecomputeKnownNodeAspectsProcessor::emit_unconditional_deopt(
                &raw mut (*this).reducer,
                DeoptimizeReason::WrongValue,
            );
            rt::check!(result.base.is_done_with_abort(), v8_fatal, c"result.IsDoneWithAbort()");
            return ProcessResult::TruncateBlock;
        }
        ProcessResult::Continue
    }

    pub unsafe fn process_node_checked_smi_tag_float64(
        this: *mut Self,
        node: *mut CheckedSmiTagFloat64,
    ) -> ProcessResult {
        let info = Self::get_or_create_info_for(
            this,
            NodeBase::input_node_mut(&raw mut (*node).base.base.base.base.base.base, 0),
        );
        if AlternativeNodes::tagged(NodeInfo::alternative_mut(info)).is_null() {
            AlternativeNodes::set_tagged(NodeInfo::alternative_mut(info), &raw mut (*node).base.base.base.base);
        }
        NodeInfo::intersect_type(info, assumed_or_static_input_type::<CheckedSmiTagFloat64>(node, node_type::SMI));
        if NodeInfo::type_(info) == node_type::NONE {
            let result = MaglevReducerRecomputeKnownNodeAspectsProcessor::emit_unconditional_deopt(
                &raw mut (*this).reducer,
                DeoptimizeReason::WrongValue,
            );
            rt::check!(result.base.is_done_with_abort(), v8_fatal, c"result.IsDoneWithAbort()");
            return ProcessResult::TruncateBlock;
        }
        ProcessResult::Continue
    }

    pub unsafe fn process_node_checked_uint32_to_int32(
        this: *mut Self,
        node: *mut CheckedUint32ToInt32,
    ) -> ProcessResult {
        let info = Self::get_or_create_info_for(
            this,
            NodeBase::input_node_mut(&raw mut (*node).base.base.base.base.base.base, 0),
        );
        if AlternativeNodes::int32(NodeInfo::alternative_mut(info)).is_null() {
            AlternativeNodes::set_int32(NodeInfo::alternative_mut(info), &raw mut (*node).base.base.base.base);
        }
        NodeInfo::intersect_type(info, assumed_or_static_input_type::<CheckedUint32ToInt32>(node, node_type::NUMBER));
        if NodeInfo::type_(info) == node_type::NONE {
            let result = MaglevReducerRecomputeKnownNodeAspectsProcessor::emit_unconditional_deopt(
                &raw mut (*this).reducer,
                DeoptimizeReason::WrongValue,
            );
            rt::check!(result.base.is_done_with_abort(), v8_fatal, c"result.IsDoneWithAbort()");
            return ProcessResult::TruncateBlock;
        }
        ProcessResult::Continue
    }

    pub unsafe fn process_node_checked_number_to_int32(
        this: *mut Self,
        node: *mut CheckedNumberToInt32,
    ) -> ProcessResult {
        let info = Self::get_or_create_info_for(
            this,
            NodeBase::input_node_mut(&raw mut (*node).base.base.base.base.base.base, 0),
        );
        if AlternativeNodes::int32(NodeInfo::alternative_mut(info)).is_null() {
            AlternativeNodes::set_int32(NodeInfo::alternative_mut(info), &raw mut (*node).base.base.base.base);
        }
        NodeInfo::intersect_type(info, assumed_or_static_input_type::<CheckedNumberToInt32>(node, node_type::NUMBER));
        if NodeInfo::type_(info) == node_type::NONE {
            let result = MaglevReducerRecomputeKnownNodeAspectsProcessor::emit_unconditional_deopt(
                &raw mut (*this).reducer,
                DeoptimizeReason::WrongValue,
            );
            rt::check!(result.base.is_done_with_abort(), v8_fatal, c"result.IsDoneWithAbort()");
            return ProcessResult::TruncateBlock;
        }
        ProcessResult::Continue
    }

    pub unsafe fn process_node_checked_smi_tag_int_ptr(
        this: *mut Self,
        node: *mut CheckedSmiTagIntPtr,
    ) -> ProcessResult {
        let info = Self::get_or_create_info_for(
            this,
            NodeBase::input_node_mut(&raw mut (*node).base.base.base.base.base.base, 0),
        );
        if AlternativeNodes::tagged(NodeInfo::alternative_mut(info)).is_null() {
            AlternativeNodes::set_tagged(NodeInfo::alternative_mut(info), &raw mut (*node).base.base.base.base);
        }
        NodeInfo::intersect_type(info, assumed_or_static_input_type::<CheckedSmiTagIntPtr>(node, node_type::SMI));
        if NodeInfo::type_(info) == node_type::NONE {
            let result = MaglevReducerRecomputeKnownNodeAspectsProcessor::emit_unconditional_deopt(
                &raw mut (*this).reducer,
                DeoptimizeReason::WrongValue,
            );
            rt::check!(result.base.is_done_with_abort(), v8_fatal, c"result.IsDoneWithAbort()");
            return ProcessResult::TruncateBlock;
        }
        ProcessResult::Continue
    }

    pub unsafe fn process_node_checked_int_ptr_to_int32(
        this: *mut Self,
        node: *mut CheckedIntPtrToInt32,
    ) -> ProcessResult {
        let info = Self::get_or_create_info_for(
            this,
            NodeBase::input_node_mut(&raw mut (*node).base.base.base.base.base.base, 0),
        );
        if AlternativeNodes::int32(NodeInfo::alternative_mut(info)).is_null() {
            AlternativeNodes::set_int32(NodeInfo::alternative_mut(info), &raw mut (*node).base.base.base.base);
        }
        NodeInfo::intersect_type(info, assumed_or_static_input_type::<CheckedIntPtrToInt32>(node, node_type::NUMBER));
        if NodeInfo::type_(info) == node_type::NONE {
            let result = MaglevReducerRecomputeKnownNodeAspectsProcessor::emit_unconditional_deopt(
                &raw mut (*this).reducer,
                DeoptimizeReason::WrongValue,
            );
            rt::check!(result.base.is_done_with_abort(), v8_fatal, c"result.IsDoneWithAbort()");
            return ProcessResult::TruncateBlock;
        }
        ProcessResult::Continue
    }

    pub unsafe fn process_node_checked_float64_to_int32(
        this: *mut Self,
        node: *mut CheckedFloat64ToInt32,
    ) -> ProcessResult {
        let info = Self::get_or_create_info_for(
            this,
            NodeBase::input_node_mut(&raw mut (*node).base.base.base.base.base.base, 0),
        );
        if AlternativeNodes::int32(NodeInfo::alternative_mut(info)).is_null() {
            AlternativeNodes::set_int32(NodeInfo::alternative_mut(info), &raw mut (*node).base.base.base.base);
        }
        NodeInfo::intersect_type(info, assumed_or_static_input_type::<CheckedFloat64ToInt32>(node, node_type::NUMBER));
        if NodeInfo::type_(info) == node_type::NONE {
            let result = MaglevReducerRecomputeKnownNodeAspectsProcessor::emit_unconditional_deopt(
                &raw mut (*this).reducer,
                DeoptimizeReason::WrongValue,
            );
            rt::check!(result.base.is_done_with_abort(), v8_fatal, c"result.IsDoneWithAbort()");
            return ProcessResult::TruncateBlock;
        }
        ProcessResult::Continue
    }

    pub unsafe fn process_node_checked_smi_tag_uint32(
        this: *mut Self,
        node: *mut CheckedSmiTagUint32,
    ) -> ProcessResult {
        let info = Self::get_or_create_info_for(
            this,
            NodeBase::input_node_mut(&raw mut (*node).base.base.base.base.base.base, 0),
        );
        if AlternativeNodes::tagged(NodeInfo::alternative_mut(info)).is_null() {
            AlternativeNodes::set_tagged(NodeInfo::alternative_mut(info), &raw mut (*node).base.base.base.base);
        }
        NodeInfo::intersect_type(info, assumed_or_static_input_type::<CheckedSmiTagUint32>(node, node_type::SMI));
        if NodeInfo::type_(info) == node_type::NONE {
            let result = MaglevReducerRecomputeKnownNodeAspectsProcessor::emit_unconditional_deopt(
                &raw mut (*this).reducer,
                DeoptimizeReason::WrongValue,
            );
            rt::check!(result.base.is_done_with_abort(), v8_fatal, c"result.IsDoneWithAbort()");
            return ProcessResult::TruncateBlock;
        }
        ProcessResult::Continue
    }

    pub unsafe fn process_node_checked_smi_untag(this: *mut Self, node: *mut CheckedSmiUntag) -> ProcessResult {
        let info = Self::get_or_create_info_for(
            this,
            NodeBase::input_node_mut(&raw mut (*node).base.base.base.base.base.base, 0),
        );
        if AlternativeNodes::int32(NodeInfo::alternative_mut(info)).is_null() {
            AlternativeNodes::set_int32(NodeInfo::alternative_mut(info), &raw mut (*node).base.base.base.base);
        }
        NodeInfo::intersect_type(info, assumed_or_static_input_type::<CheckedSmiUntag>(node, node_type::SMI));
        if NodeInfo::type_(info) == node_type::NONE {
            let result = MaglevReducerRecomputeKnownNodeAspectsProcessor::emit_unconditional_deopt(
                &raw mut (*this).reducer,
                DeoptimizeReason::WrongValue,
            );
            rt::check!(result.base.is_done_with_abort(), v8_fatal, c"result.IsDoneWithAbort()");
            return ProcessResult::TruncateBlock;
        }
        ProcessResult::Continue
    }

    pub unsafe fn process_node_truncate_checked_number_or_oddball_to_int32(
        this: *mut Self,
        node: *mut TruncateCheckedNumberOrOddballToInt32,
    ) -> ProcessResult {
        let info = Self::get_or_create_info_for(this, NodeBase::input_node_mut(&raw mut (*node).base.base, 0));
        if AlternativeNodes::truncated_int32_to_number(NodeInfo::alternative_mut(info)).is_null() {
            AlternativeNodes::set_truncated_int32_to_number(NodeInfo::alternative_mut(info), node as *mut ValueNode);
        }
        NodeInfo::intersect_type(
            info,
            assumed_or_static_input_type_truncate_checked_number_or_oddball_to_int32(
                node,
                node_type::NUMBER_OR_ODDBALL,
            ),
        );
        if NodeInfo::type_(info) == node_type::NONE {
            let result = MaglevReducerRecomputeKnownNodeAspectsProcessor::emit_unconditional_deopt(
                &raw mut (*this).reducer,
                DeoptimizeReason::WrongValue,
            );
            rt::check!(result.base.is_done_with_abort(), v8_fatal, c"result.IsDoneWithAbort()");
            return ProcessResult::TruncateBlock;
        }
        ProcessResult::Continue
    }

    pub unsafe fn process_node_checked_holey_float64_to_float64(
        this: *mut Self,
        node: *mut CheckedHoleyFloat64ToFloat64,
    ) -> ProcessResult {
        let info = Self::get_or_create_info_for(
            this,
            NodeBase::input_node_mut(&raw mut (*node).base.base.base.base.base.base, 0),
        );
        if AlternativeNodes::float64(NodeInfo::alternative_mut(info)).is_null() {
            AlternativeNodes::set_float64(NodeInfo::alternative_mut(info), &raw mut (*node).base.base.base.base);
        }
        NodeInfo::intersect_type(
            info,
            assumed_or_static_input_type::<CheckedHoleyFloat64ToFloat64>(node, node_type::NUMBER),
        );
        if NodeInfo::type_(info) == node_type::NONE {
            let result = MaglevReducerRecomputeKnownNodeAspectsProcessor::emit_unconditional_deopt(
                &raw mut (*this).reducer,
                DeoptimizeReason::WrongValue,
            );
            rt::check!(result.base.is_done_with_abort(), v8_fatal, c"result.IsDoneWithAbort()");
            return ProcessResult::TruncateBlock;
        }
        ProcessResult::Continue
    }

    pub unsafe fn process_node_change_int32_to_float64(
        this: *mut Self,
        node: *mut ChangeInt32ToFloat64,
    ) -> ProcessResult {
        let info = Self::get_or_create_info_for(
            this,
            NodeBase::input_node_mut(&raw mut (*node).base.base.base.base.base.base, 0),
        );
        if AlternativeNodes::float64(NodeInfo::alternative_mut(info)).is_null() {
            AlternativeNodes::set_float64(NodeInfo::alternative_mut(info), &raw mut (*node).base.base.base.base);
        }
        NodeInfo::intersect_type(info, assumed_or_static_input_type::<ChangeInt32ToFloat64>(node, node_type::NUMBER));
        if NodeInfo::type_(info) == node_type::NONE {
            rt::check!(matches!(NodeTMixin::<NodeTMixin<ValueNode, ChangeInt32ToFloat64>, ChangeInt32ToFloat64>::opcode::<{ NodeBase::OPCODE_OF_CHANGE_INT32_TO_FLOAT64 as u16 }>(&raw const (*node).base.base), Opcode::ChangeInt32ToFloat64) || matches!(NodeTMixin::<NodeTMixin<ValueNode, ChangeInt32ToFloat64>, ChangeInt32ToFloat64>::opcode::<{ NodeBase::OPCODE_OF_CHANGE_INT32_TO_FLOAT64 as u16 }>(&raw const (*node).base.base), Opcode::ChangeInt32ToHoleyFloat64), v8_fatal, c"node->opcode() == Opcode::kChangeInt32ToFloat64 || node->opcode() == Opcode::kChangeInt32ToHoleyFloat64");
            let result = MaglevReducerRecomputeKnownNodeAspectsProcessor::build_abort(
                &raw mut (*this).reducer,
                AbortReason::Unreachable,
            );
            rt::check!(result.base.is_done_with_abort(), v8_fatal, c"result.IsDoneWithAbort()");
            return ProcessResult::TruncateBlock;
        }
        ProcessResult::Continue
    }
}

rt::forward!(RecomputeKnownNodeAspectsProcessor as ProcessNode<CheckedSmiTagInt32>: process_node(this: *mut Self, node: *mut CheckedSmiTagInt32) -> ProcessResult = Self::process_node_checked_smi_tag_int32);
rt::forward!(RecomputeKnownNodeAspectsProcessor as ProcessNode<CheckedHoleyFloat64ToInt32>: process_node(this: *mut Self, node: *mut CheckedHoleyFloat64ToInt32) -> ProcessResult = Self::process_node_checked_holey_float64_to_int32);
rt::forward!(RecomputeKnownNodeAspectsProcessor as ProcessNode<ChangeInt32ToHoleyFloat64>: process_node(this: *mut Self, node: *mut ChangeInt32ToHoleyFloat64) -> ProcessResult = Self::process_node_change_int32_to_holey_float64);
rt::forward!(RecomputeKnownNodeAspectsProcessor as ProcessNode<CheckedNumberToFloat64>: process_node(this: *mut Self, node: *mut CheckedNumberToFloat64) -> ProcessResult = Self::process_node_checked_number_to_float64);
rt::forward!(RecomputeKnownNodeAspectsProcessor as ProcessNode<CheckedSmiTagFloat64>: process_node(this: *mut Self, node: *mut CheckedSmiTagFloat64) -> ProcessResult = Self::process_node_checked_smi_tag_float64);
rt::forward!(RecomputeKnownNodeAspectsProcessor as ProcessNode<CheckedUint32ToInt32>: process_node(this: *mut Self, node: *mut CheckedUint32ToInt32) -> ProcessResult = Self::process_node_checked_uint32_to_int32);
rt::forward!(RecomputeKnownNodeAspectsProcessor as ProcessNode<CheckedNumberToInt32>: process_node(this: *mut Self, node: *mut CheckedNumberToInt32) -> ProcessResult = Self::process_node_checked_number_to_int32);
rt::forward!(RecomputeKnownNodeAspectsProcessor as ProcessNode<CheckedSmiTagIntPtr>: process_node(this: *mut Self, node: *mut CheckedSmiTagIntPtr) -> ProcessResult = Self::process_node_checked_smi_tag_int_ptr);
rt::forward!(RecomputeKnownNodeAspectsProcessor as ProcessNode<CheckedIntPtrToInt32>: process_node(this: *mut Self, node: *mut CheckedIntPtrToInt32) -> ProcessResult = Self::process_node_checked_int_ptr_to_int32);
rt::forward!(RecomputeKnownNodeAspectsProcessor as ProcessNode<CheckedFloat64ToInt32>: process_node(this: *mut Self, node: *mut CheckedFloat64ToInt32) -> ProcessResult = Self::process_node_checked_float64_to_int32);
rt::forward!(RecomputeKnownNodeAspectsProcessor as ProcessNode<CheckedSmiTagUint32>: process_node(this: *mut Self, node: *mut CheckedSmiTagUint32) -> ProcessResult = Self::process_node_checked_smi_tag_uint32);
rt::forward!(RecomputeKnownNodeAspectsProcessor as ProcessNode<CheckedSmiUntag>: process_node(this: *mut Self, node: *mut CheckedSmiUntag) -> ProcessResult = Self::process_node_checked_smi_untag);
rt::forward!(RecomputeKnownNodeAspectsProcessor as ProcessNode<TruncateCheckedNumberOrOddballToInt32>: process_node(this: *mut Self, node: *mut TruncateCheckedNumberOrOddballToInt32) -> ProcessResult = Self::process_node_truncate_checked_number_or_oddball_to_int32);
rt::forward!(RecomputeKnownNodeAspectsProcessor as ProcessNode<CheckedHoleyFloat64ToFloat64>: process_node(this: *mut Self, node: *mut CheckedHoleyFloat64ToFloat64) -> ProcessResult = Self::process_node_checked_holey_float64_to_float64);
rt::forward!(RecomputeKnownNodeAspectsProcessor as ProcessNode<ChangeInt32ToFloat64>: process_node(this: *mut Self, node: *mut ChangeInt32ToFloat64) -> ProcessResult = Self::process_node_change_int32_to_float64);

impl RecomputeKnownNodeAspectsProcessor {
    pub unsafe fn process_node_checked_number_or_oddball_to_float64(
        this: *mut Self,
        node: *mut CheckedNumberOrOddballToFloat64,
    ) -> ProcessResult {
        let info = Self::get_or_create_info_for(this, NodeBase::input_node_mut(&raw mut (*node).base.base, 0));
        NodeInfo::intersect_type(info, CheckedNumberOrOddballToFloat64::assumed_input_type(node));
        if AlternativeNodes::float64(NodeInfo::alternative_mut(info)).is_null()
            && node_type_is(NodeInfo::type_(info), node_type::NUMBER, NodeTypeIsVariant::AllowNone)
        {
            AlternativeNodes::set_float64(NodeInfo::alternative_mut(info), node as *mut ValueNode);
        }
        if NodeInfo::type_(info) == node_type::NONE {
            let result = MaglevReducerRecomputeKnownNodeAspectsProcessor::emit_unconditional_deopt(
                &raw mut (*this).reducer,
                DeoptimizeReason::WrongValue,
            );
            check!(result.base.is_done_with_abort(), c"result.IsDoneWithAbort()");
            return ProcessResult::TruncateBlock;
        }
        ProcessResult::Continue
    }
}

rt::forward!(RecomputeKnownNodeAspectsProcessor as ProcessNode<CheckedNumberOrOddballToFloat64>: process_node(this: *mut Self, node: *mut CheckedNumberOrOddballToFloat64) -> ProcessResult = Self::process_node_checked_number_or_oddball_to_float64);

impl RecomputeKnownNodeAspectsProcessor {
    pub unsafe fn process_node_unsafe_number_or_oddball_to_float64(
        this: *mut Self,
        node: *mut UnsafeNumberOrOddballToFloat64,
    ) -> ProcessResult {
        let info = Self::get_or_create_info_for(this, NodeBase::input_node_mut(&raw mut (*node).base.base, 0));
        if AlternativeNodes::float64(NodeInfo::alternative_mut(info)).is_null()
            && node_type_is(NodeInfo::type_(info), node_type::NUMBER, NodeTypeIsVariant::AllowNone)
        {
            AlternativeNodes::set_float64(NodeInfo::alternative_mut(info), node as *mut ValueNode);
        }
        ProcessResult::Continue
    }
}

rt::forward!(RecomputeKnownNodeAspectsProcessor as ProcessNode<UnsafeNumberOrOddballToFloat64>: process_node(this: *mut Self, node: *mut UnsafeNumberOrOddballToFloat64) -> ProcessResult = Self::process_node_unsafe_number_or_oddball_to_float64);

impl RecomputeKnownNodeAspectsProcessor {
    pub unsafe fn process_node_unsafe_holey_float64_to_float64(
        this: *mut Self,
        node: *mut UnsafeHoleyFloat64ToFloat64,
    ) -> ProcessResult {
        let info = Self::get_or_create_info_for(
            this,
            NodeBase::input_node_mut(&raw mut (*node).base.base.base.base.base.base, 0),
        );
        if AlternativeNodes::float64(NodeInfo::alternative_mut(info)).is_null()
            && node_type_is(NodeInfo::type_(info), node_type::NUMBER, NodeTypeIsVariant::AllowNone)
        {
            AlternativeNodes::set_float64(NodeInfo::alternative_mut(info), &raw mut (*node).base.base.base.base);
        }
        ProcessResult::Continue
    }
}

rt::forward!(RecomputeKnownNodeAspectsProcessor as ProcessNode<UnsafeHoleyFloat64ToFloat64>: process_node(this: *mut Self, node: *mut UnsafeHoleyFloat64ToFloat64) -> ProcessResult = Self::process_node_unsafe_holey_float64_to_float64);
