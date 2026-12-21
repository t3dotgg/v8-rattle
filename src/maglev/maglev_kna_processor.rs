// Copyright 2025 the V8 project authors. All rights reserved.
// Copyright 2026 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/maglev/maglev-kna-processor.cc, src/maglev/maglev-kna-processor.h

use crate::lib::iterator::ne;
use crate::lib::memory::unique_ptr;
use crate::lib::tuple::tuple_3;
use crate::src::base::logging::{check, v8_fatal};
use crate::src::codegen::bailout_reason::AbortReason;
use crate::src::common::globals::MaybeAssignedFlag;
use crate::src::compiler::heap_refs::MapRef;
use crate::src::compiler::js_heap_broker::JSHeapBroker;
use crate::src::deoptimizer::deoptimize_reason::DeoptimizeReason;
use crate::src::flags::flags::V8_FLAGS;
use crate::src::maglev::maglev_basic_block::BasicBlock;
use crate::src::maglev::maglev_graph::Graph;
use crate::src::maglev::maglev_graph_processor::{
    BlockProcessResult, ProcessBranchControlNode, ProcessJumpLoop, ProcessResult, ProcessingState,
};
use crate::src::maglev::maglev_interpreter_frame_state::LoopEffects;
use crate::src::maglev::maglev_ir::{
    AssumeMap, AssumeType, BranchControlNode, CallBuiltin, ChangeInt32ToFloat64, ChangeInt32ToHoleyFloat64,
    ChangeIntPtrToFloat64, CheckHoleyFloat64NotHoleOrUndefined, CheckInt32IsSmi, CheckMaps, CheckMapsWithMigration,
    CheckMapsWithMigrationAndDeopt, CheckNumber, CheckSmi, CheckString, CheckStringOrOddball,
    CheckStringOrStringWrapper, CheckSymbol, CheckedFloat64ToInt32, CheckedHoleyFloat64ToFloat64,
    CheckedHoleyFloat64ToInt32, CheckedIntPtrToInt32, CheckedNumberOrOddballToFloat64, CheckedNumberToFloat64,
    CheckedNumberToInt32, CheckedSmiTagFloat64, CheckedSmiTagInt32, CheckedSmiTagIntPtr, CheckedSmiTagUint32,
    CheckedSmiUntag, CheckedUint32ToInt32, CheckpointedJump, DeoptFrame, EnsureWritableFastElements, Jump, JumpLoop,
    LoadContextSlot, LoadContextSlotNoCells, LoadDataViewByteLength, LoadDataViewDataPointer, LoadFixedArrayElement,
    LoadTaggedField, LoadTypedArrayLength, MaybeGrowFastElements, MigrateMapIfNeeded, Node, NodeBase, NodeTMixin,
    Opcode, PropertyKey, PropertyKeyType, StoreContextSlotWithWriteBarrier, StoreFloat64ContextCell,
    StoreInt32ContextCell, StoreMap, StoreSmiContextCell, StoreTaggedFieldNoWriteBarrier,
    StoreTaggedFieldWithWriteBarrier, Switch, TerminalControlNode, Throw, ThrowReferenceErrorIfTdzHole,
    TransitionElementsKind, TransitionElementsKindOrCheckMap, TruncateCheckedNumberOrOddballToInt32,
    TruncateUnsafeNumberOrOddballToInt32, UnconditionalControlNode, UnsafeFloat64ToInt32, UnsafeHoleyFloat64ToFloat64,
    UnsafeHoleyFloat64ToInt32, UnsafeNumberOrOddballToFloat64, UnsafeNumberToFloat64, UnsafeSmiTagFloat64,
    UnsafeSmiTagHoleyFloat64, UnsafeSmiTagInt32, UnsafeSmiTagIntPtr, UnsafeSmiTagUint32, UnsafeSmiUntag,
    UpdateJSArrayLength, ValueNode, is_elements_array_write, is_simple_field_store, is_typed_array_store,
    preserves_tagged_keyed_properties,
};
use crate::src::maglev::maglev_known_node_aspects::{
    ContextStoreResult, EnsureTypeResult, KnownMapsMerger, KnownNodeAspects, KnownNodeAspectsDeleter, NodeInfo,
};
use crate::src::maglev::maglev_node_type::{
    NodeType, NodeTypeIsVariant, node_type, node_type_is, static_type_for_map, union_type,
};
use crate::src::maglev::maglev_post_hoc_optimizations_processors::ReachableExceptionHandlerTracker;
use crate::src::maglev::maglev_reducer::{MaglevReducerRecomputeKnownNodeAspectsProcessor, ReduceResult};
use crate::src::maglev::maglev_tracer::{TraceLogger, TraceNewline, Tracer};
use crate::src::objects::elements_kind::is_rab_gsab_typed_array_elements_kind;
use crate::src::objects::objects::ObjectConversion;
use crate::src::objects::property_details::PropertyConstness;
use crate::src::zone::zone::Zone;
use crate::src::zone::zone_compact_set::ZoneCompactSet;
use crate::src::zone::zone_containers::{ZoneAbslFlatHashSetValueNode, ZoneVector};
use crate::third_party::abseil_cpp::absl::container::internal::raw_hash_set::RawHashSetValueNodeValueNodeFlatHashSetPolicy;
use rt::{Place as _, Ptr, Text as _};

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
    pub graph: Ptr<Graph>,
    pub known_node_aspects: unique_ptr<KnownNodeAspects, KnownNodeAspectsDeleter>,
    pub tracker: Ptr<ReachableExceptionHandlerTracker>,
    pub tracer: Tracer,
    pub reducer: MaglevReducerRecomputeKnownNodeAspectsProcessor,
    pub current_node: Ptr<NodeBase>,
}

impl RecomputeKnownNodeAspectsProcessor {
    #[inline]
    pub unsafe fn destroy(&self) {
        self.reducer.destroy();
        self.known_node_aspects.destroy::<(), (), (), ()>();
    }

    #[inline]
    pub unsafe fn construct(&self, graph: Ptr<Graph>, tracker: Ptr<ReachableExceptionHandlerTracker>) {
        self.m().graph = graph;
        self.m().known_node_aspects =
            unique_ptr::<KnownNodeAspects, KnownNodeAspectsDeleter>::from_ptrrtcvoid(Ptr::null());
        self.m().tracker = tracker;
        self.m().tracer = Tracer::new(graph.compilation_info());
        self.reducer.construct(self.p(), graph, Ptr::null());
        self.m().current_node = Ptr::null();
    }

    #[inline]
    pub unsafe fn pre_process_graph(&self, graph: Ptr<Graph>) {
        self.known_node_aspects
            .assign_move::<(), (), ()>(Ptr::to(&mut rt::scoped(KnownNodeAspects::make(graph.kna_pool())).0));
        let range = graph.blocks();
        for block in rt::values(range.begin_mut(), range.end_mut()) {
            if block.has_state() {
                block.state().clear_known_node_aspects();
            }
        }
        self.recompute_loop_effects();
    }

    #[inline]
    pub unsafe fn post_process_basic_block(&self, block: Ptr<BasicBlock>) -> BlockProcessResult {
        BlockProcessResult::Continue
    }

    #[inline]
    pub unsafe fn current_node(&self) -> Ptr<NodeBase> { self.current_node }

    #[inline]
    pub unsafe fn can_eager_deopt(&self) -> bool { self.current_node().properties().has_eager_deopt_info() }

    #[inline]
    pub unsafe fn get_deopt_frame_for_eager_deopt(&self) -> Ptr<DeoptFrame> {
        check!(self.can_eager_deopt(), c"CanEagerDeopt()");
        self.current_node().eager_deopt_info_mut().top_frame_mut()
    }

    #[inline]
    pub unsafe fn skip_edge_splits(mut block: Ptr<BasicBlock>) -> Ptr<BasicBlock> {
        while block.is_edge_split_block() {
            block = (*block.control_node()).cast_mut::<Jump>().target();
        }
        block
    }

    /// Records in the current KNA what is known here about the inputs that the
    /// phis of the merge behind {jump} take from this edge.
    #[inline]
    pub unsafe fn record_phi_inputs(&self, jump: Ptr<UnconditionalControlNode>) {
        let target = jump.target();
        if !target.has_phi() {
            return;
        }
        // Loop phis also depend on the backedge, which isn't known yet.
        if target.is_loop() || target.is_exception_handler_block() {
            return;
        }
        let range = target.phis();
        let begin = range.begin_mut();
        let end = range.end_mut();
        while !begin.eq(end) {
            let phi = *begin.deref();
            self.known_node_aspects.record_phi_input(
                self.broker(),
                phi,
                phi.input_node_mut(jump.predecessor_id()).unwrap_identities_mut(),
            );
            begin.inc();
        }
    }

    #[inline]
    pub unsafe fn pre_process_basic_block(&self, block: Ptr<BasicBlock>) -> BlockProcessResult {
        // TODO(victorgomes): Clean up set_current_block usage; now both
        // MaglevGraphOptimizer and RecomputeKnownNodeAspectsProcessor set it.
        self.reducer.set_current_block(block);
        let mut is_fallthrough = false;
        if block.is_loop() && block.state().is_resumable_loop() {
            // TODO(victorgomes): Ideally, we should use the loop backedge KNA cache
            // for all loops.
            block.state().clear_known_node_aspects();
            self.known_node_aspects
                .assign_move::<(), (), ()>(Ptr::to(&mut rt::scoped(KnownNodeAspects::make(self.graph.kna_pool())).0));
        } else if block.is_loop() {
            rt::dcheck!(block.predecessor_count() == 2);
            self.known_node_aspects
                .assign_move::<(), (), ()>(Ptr::to(&mut rt::scoped(block.state().take_known_node_aspects()).0));
            let backedge_known_node_aspects = block.state().as_loop_header().backedge_known_node_aspects();
            // Merge saved backedge KNA to the forward one.
            if self.is_tracing() {
                rt::object!(t = TraceLogger::construct(self.tracer));
                t.shl_i8::<29>(Ptr::new(rt::literal(b"Merging KNA at loop header B\0")))
                    .shl(block.id())
                    .shl_i8::<2>(Ptr::new(rt::literal(b":\0")))
                    .shl_trace_newline(TraceNewline { _empty: 0 })
                    .shl_i8::<16>(Ptr::new(rt::literal(b"## Forward KNA:\0")))
                    .shl_trace_newline(TraceNewline { _empty: 0 })
                    .shl_2(self.known_node_aspects.deref())
                    .shl_trace_newline(TraceNewline { _empty: 0 })
                    .shl_i8::<17>(Ptr::new(rt::literal(b"## Backward KNA:\0")))
                    .shl_trace_newline(TraceNewline { _empty: 0 })
                    .shl_2(backedge_known_node_aspects);
            }
            backedge_known_node_aspects.unwrap_identities_and_phis_in_keys();
            self.known_node_aspects.merge_for_loop(
                backedge_known_node_aspects,
                self.zone(),
                block.state().as_loop_header().loop_effects(),
                block.state().as_loop_header().loop_has_effects(),
            );
        } else if block.has_state() {
            self.known_node_aspects
                .assign_move::<(), (), ()>(Ptr::to(&mut rt::scoped(block.state().take_known_node_aspects()).0));
        } else if block.is_edge_split_block() {
            // Clone the next available KNA.
            self.known_node_aspects.assign_move::<(), (), ()>(Ptr::to(
                &mut rt::scoped(Self::skip_edge_splits(block).state().clone_known_node_aspects()).0,
            ));
        } else {
            is_fallthrough = true;
        }
        // DCHECK_NOT_NULL(known_node_aspects);
        if block.is_exception_handler_block() {
            self.known_node_aspects.clear_available_expressions();
            self.known_node_aspects.clear_tagged_keyed_properties();
        }
        // We might now have more accurate types for phi inputs; recompute the phi
        // types based on them.
        self.recompute_phi_types(block);
        if !is_fallthrough {
            if self.is_tracing() {
                rt::object!(t = TraceLogger::construct(self.tracer));
                t.shl_i8::<24>(Ptr::new(rt::literal(b"KNA at entry of block B\0")))
                    .shl(block.id())
                    .shl_i8::<2>(Ptr::new(rt::literal(b":\0")))
                    .shl_trace_newline(TraceNewline { _empty: 0 })
                    .shl_2(self.known_node_aspects.deref());
            }
        }
        BlockProcessResult::Continue
    }

    #[inline]
    pub unsafe fn recompute_phi_types(&self, block: Ptr<BasicBlock>) {
        if !block.has_state() {
            return;
        }
        if block.is_exception_handler_block() {
            return;
        }
        if !block.has_phi() {
            return;
        }
        // Loop-header phis can use other phis of the same block
        // as input, so we iterate until we reach a fixpoint.
        let mut changed = false;
        loop {
            changed = false;
            let range = block.state().phis();
            let begin = range.begin_mut();
            let end = range.end_mut();
            while !begin.eq(end) {
                let phi = *begin.deref();
                rt::dcheck!(NodeBase::input_count(&*phi) >= 1);
                let mut new_type = node_type::NONE;
                let mut i: i32 = 0;
                while i < phi.input_count() {
                    let input = phi.input_node_mut(i).unwrap_identities_mut();
                    let input_type = self.known_node_aspects.get_type_unchecked(self.broker(), input);
                    new_type = union_type(new_type, input_type);
                    i += 1;
                }
                let info = self.known_node_aspects.get_or_create_info_for(self.broker(), phi.cast());
                // What was recorded for this phi on the incoming edges may be less
                // precise than its own type.
                info.intersect_type(phi.cast::<ValueNode>().get_static_type(self.broker()));
                let old_type = info.type_();
                info.intersect_type(new_type);
                changed |= info.type_() != old_type;
                phi.set_type(info.type_());
                begin.inc();
            }
            if !(changed && block.is_loop()) {
                break;
            }
        }
    }

    #[inline]
    pub unsafe fn process_throwing_node(&self, node: Ptr<NodeBase>, mark_handler_reachable: bool) {
        rt::dcheck!(node.properties().can_throw());
        let info = node.exception_handler_info_mut();
        if info.has_exception_handler() && !info.should_lazy_deopt() {
            let exception_handler = info.catch_block();
            if mark_handler_reachable {
                self.tracker.mark_reachable(exception_handler);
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
            let mut cached_load: Ptr<LoadContextSlotNoCells> = Ptr::null();
            let throw_if_hole = node.try_cast_mut::<ThrowReferenceErrorIfTdzHole, { NodeBase::OPCODE_OF_THROW_REFERENCE_ERROR_IF_TDZ_HOLE as u16 }>();
            if !throw_if_hole.is_null() {
                let value = throw_if_hole.value_input().node();
                let load = value
                    .try_cast_mut::<LoadContextSlotNoCells, { NodeBase::OPCODE_OF_LOAD_CONTEXT_SLOT_NO_CELLS as u16 }>(
                    );
                if !load.is_null() && matches!(load.maybe_assigned(), MaybeAssignedFlag::NotAssigned) {
                    let slot = self.known_node_aspects().get_context_cached_value(
                        load.input_mut(0).node(),
                        (*load).offset(),
                        MaybeAssignedFlag::NotAssigned,
                    );
                    if *slot == value {
                        cached_load = load;
                        *slot.m() = Ptr::null();
                    }
                }
            }
            self.merge(exception_handler);
            if !cached_load.is_null() {
                *self
                    .known_node_aspects()
                    .get_context_cached_value(
                        cached_load.input_mut(0).node(),
                        (*cached_load).offset(),
                        MaybeAssignedFlag::NotAssigned,
                    )
                    .m() = cached_load.cast();
            }
        }
    }

    #[inline]
    pub unsafe fn process<NodeT: Copy>(&self, node: Ptr<NodeT>, state: Ptr<ProcessingState>) -> ProcessResult {
        self.m().current_node = node.cast();
        self.mark_possible_side_effect(node);
        self.process_node_node(node.cast())
    }

    #[inline]
    pub unsafe fn process_2<NodeT: Copy>(&self, node: Ptr<NodeT>, state: Ptr<ProcessingState>) -> ProcessResult
    where
        Self: ProcessNode<NodeT>,
    {
        self.m().current_node = node.cast();
        self.mark_possible_side_effect(node);
        <Self as ProcessNode<NodeT>>::process_node(self, node)
    }

    #[inline]
    pub unsafe fn process_3<NodeT: Copy>(&self, node: Ptr<NodeT>, state: Ptr<ProcessingState>) -> ProcessResult {
        self.m().current_node = node.cast();
        self.process_throwing_node(node.cast(), true);
        self.mark_possible_side_effect_2(node);
        self.process_node_node(node.cast())
    }

    #[inline]
    pub unsafe fn process_5<NodeT: Copy>(&self, node: Ptr<NodeT>, state: Ptr<ProcessingState>) -> ProcessResult {
        self.m().current_node = node.cast();
        self.process_throwing_node(node.cast(), true);
        self.mark_possible_side_effect(node);
        self.process_node_node(node.cast())
    }

    #[inline]
    pub unsafe fn process_6<NodeT: Copy>(&self, node: Ptr<NodeT>, state: Ptr<ProcessingState>) -> ProcessResult {
        self.m().current_node = node.cast();
        self.mark_possible_side_effect_2(node);
        self.process_node_node(node.cast())
    }

    #[inline]
    pub unsafe fn process_7<NodeT: Copy>(&self, node: Ptr<NodeT>, state: Ptr<ProcessingState>) -> ProcessResult
    where
        Self: ProcessNodeStoreInt32ContextCell<NodeT>,
    {
        self.m().current_node = node.cast();
        self.mark_possible_side_effect_3(node);
        <Self as ProcessNodeStoreInt32ContextCell<NodeT>>::process_node(self, node)
    }

    #[inline]
    pub unsafe fn process_4<NodeT: Copy>(&self, node: Ptr<NodeT>, state: Ptr<ProcessingState>) -> ProcessResult {
        self.m().current_node = node.cast();
        self.mark_possible_side_effect_3(node);
        self.process_node_node(node.cast())
    }

    #[inline]
    pub unsafe fn process_8<NodeT: Copy>(&self, node: Ptr<NodeT>, state: Ptr<ProcessingState>) -> ProcessResult {
        self.m().current_node = node.cast();
        self.mark_possible_side_effect_4(node);
        self.process_node_node(node.cast())
    }

    #[inline]
    pub unsafe fn mark_possible_side_effect<NodeT: Copy>(&self, node: Ptr<NodeT>) {
        self.known_node_aspects().mark_possible_side_effect_4(node, self.broker(), self.graph.is_tracing_enabled());
    }

    #[inline]
    pub unsafe fn mark_possible_side_effect_2<NodeT: Copy>(&self, node: Ptr<NodeT>) {
        self.known_node_aspects().mark_possible_side_effect(node, self.broker(), self.graph.is_tracing_enabled());
    }

    #[inline]
    pub unsafe fn mark_possible_side_effect_3<NodeT: Copy>(&self, node: Ptr<NodeT>) {
        self.known_node_aspects().mark_possible_side_effect_2(node, self.broker(), self.graph.is_tracing_enabled());
    }

    #[inline]
    pub unsafe fn mark_possible_side_effect_4<NodeT: Copy>(&self, node: Ptr<NodeT>) {
        self.known_node_aspects().mark_possible_side_effect_3(node, self.broker(), self.graph.is_tracing_enabled());
    }

    #[inline]
    pub unsafe fn process_call_builtin(&self, node: Ptr<CallBuiltin>, state: Ptr<ProcessingState>) -> ProcessResult {
        self.m().current_node = node.cast();
        self.process_throwing_node(node.cast(), true);
        self.mark_possible_side_effect_call_builtin(node);
        self.process_node_node(node.cast())
    }

    #[inline]
    pub unsafe fn process_check_maps_with_migration(
        &self,
        node: Ptr<CheckMapsWithMigration>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        self.m().current_node = node.cast();
        self.mark_possible_side_effect_check_maps_with_migration(node);
        self.process_node_check_maps_with_migration(node)
    }

    #[inline]
    pub unsafe fn process_check_maps_with_migration_and_deopt(
        &self,
        node: Ptr<CheckMapsWithMigrationAndDeopt>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        self.m().current_node = node.cast();
        self.mark_possible_side_effect_check_maps_with_migration_and_deopt(node);
        self.process_node_check_maps_with_migration_and_deopt(node)
    }

    #[inline]
    pub unsafe fn process_ensure_writable_fast_elements(
        &self,
        node: Ptr<EnsureWritableFastElements>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        self.m().current_node = node.cast();
        self.mark_possible_side_effect_ensure_writable_fast_elements(node);
        self.process_node_node(node.cast())
    }

    #[inline]
    pub unsafe fn process_maybe_grow_fast_elements(
        &self,
        node: Ptr<MaybeGrowFastElements>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        self.m().current_node = node.cast();
        self.mark_possible_side_effect_maybe_grow_fast_elements(node);
        self.process_node_node(node.cast())
    }

    #[inline]
    pub unsafe fn process_migrate_map_if_needed(
        &self,
        node: Ptr<MigrateMapIfNeeded>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        self.m().current_node = node.cast();
        self.mark_possible_side_effect_migrate_map_if_needed(node);
        self.process_node_node(node.cast())
    }

    #[inline]
    pub unsafe fn process_store_map(&self, node: Ptr<StoreMap>, state: Ptr<ProcessingState>) -> ProcessResult {
        self.m().current_node = node.cast();
        self.mark_possible_side_effect_store_map(node);
        self.process_node_store_map(node)
    }

    #[inline]
    pub unsafe fn process_transition_elements_kind(
        &self,
        node: Ptr<TransitionElementsKind>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        self.m().current_node = node.cast();
        self.mark_possible_side_effect_transition_elements_kind(node);
        self.process_node_node(node.cast())
    }

    #[inline]
    pub unsafe fn process_transition_elements_kind_or_check_map(
        &self,
        node: Ptr<TransitionElementsKindOrCheckMap>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        self.m().current_node = node.cast();
        self.mark_possible_side_effect_transition_elements_kind_or_check_map(node);
        self.process_node_node(node.cast())
    }

    #[inline]
    pub unsafe fn process_switch(&self, node: Ptr<Switch>, state: Ptr<ProcessingState>) -> ProcessResult {
        let mut i: i32 = 0;
        while i < node.size() {
            self.merge(node.targets().offset(i as isize).block_ptr());
            i += 1;
        }
        if node.has_fallthrough() {
            self.merge(node.fallthrough());
        }
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_branch_control_node(
        &self,
        node: Ptr<BranchControlNode>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        self.merge(node.if_true());
        self.merge(node.if_false());
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_jump(&self, node: Ptr<Jump>, state: Ptr<ProcessingState>) -> ProcessResult {
        if state.block().is_edge_split_block() {
            // The branch in front of this block has already merged into the target.
            // By now the target may know less than this edge does.
            self.known_node_aspects.assign_ptrrtcvoid(Ptr::null());
            return ProcessResult::Continue;
        }
        self.merge_from_dead_source(node.base.base.base.base.p());
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_checkpointed_jump(
        &self,
        node: Ptr<CheckpointedJump>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        self.merge_from_dead_source(node.base.base.base.base.p());
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_jump_loop(&self, node: Ptr<JumpLoop>, state: Ptr<ProcessingState>) -> ProcessResult {
        self.known_node_aspects.assign_ptrrtcvoid(Ptr::null());
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_throw(&self, node: Ptr<Throw>, state: Ptr<ProcessingState>) -> ProcessResult {
        self.process_throwing_node(node.base.base.base.base.base.base.p(), true);
        self.known_node_aspects.assign_ptrrtcvoid(Ptr::null());
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_terminal_control_node(
        &self,
        node: Ptr<TerminalControlNode>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        self.known_node_aspects.assign_ptrrtcvoid(Ptr::null());
        ProcessResult::Continue
    }

    #[inline]
    // DCHECK_NOT_NULL(known_node_aspects);
    pub unsafe fn known_node_aspects(&self) -> Ptr<KnownNodeAspects> { self.known_node_aspects.deref() }

    /// Move or replace the active KNA pointer. Used by
    /// Subgraph<MaglevGraphOptimizer> to maintain a per-branch KNA snapshot during
    /// off-graph subgraph construction.
    #[inline]
    pub unsafe fn take_known_node_aspects(&self) -> unique_ptr<KnownNodeAspects, KnownNodeAspectsDeleter> {
        unique_ptr::new_move(self.known_node_aspects.p())
    }

    #[inline]
    pub unsafe fn set_known_node_aspects(
        &self,
        mut known_node_aspects: unique_ptr<KnownNodeAspects, KnownNodeAspectsDeleter>,
    ) {
        let _known_node_aspects = rt::guard(known_node_aspects.p());
        self.known_node_aspects.assign_move::<(), (), ()>(known_node_aspects.p());
    }

    #[inline]
    pub unsafe fn is_tracing(&self) -> bool {
        V8_FLAGS.trace_maglev_kna_processor.to_value() && self.graph.compilation_info().is_tracing_enabled()
    }

    #[inline]
    pub unsafe fn zone(&self) -> Ptr<Zone> { self.graph.zone() }

    #[inline]
    pub unsafe fn broker(&self) -> Ptr<JSHeapBroker> { self.graph.broker() }

    #[inline]
    pub unsafe fn get_or_create_info_for(&self, node: Ptr<ValueNode>) -> Ptr<NodeInfo> {
        self.known_node_aspects().get_or_create_info_for(self.broker(), node)
    }

    #[inline]
    pub unsafe fn merge(&self, mut block: Ptr<BasicBlock>) {
        while block.is_edge_split_block() {
            let jump = (*block.control_node()).cast_mut::<Jump>();
            self.record_phi_inputs(jump.base.base.base.base.p());
            block = jump.target();
        }
        // If we don't have state, this must be a fallthrough basic block.
        if !block.has_state() {
            return;
        }
        block.state().merge_node_aspects(self.zone(), self.known_node_aspects.deref());
    }

    /// Like Merge, but for the only way out of the current block, so that it can
    /// consume known_node_aspects instead of copying it.
    #[inline]
    pub unsafe fn merge_from_dead_source(&self, mut jump: Ptr<UnconditionalControlNode>) {
        self.record_phi_inputs(jump);
        let mut block = jump.target();
        while block.is_edge_split_block() {
            jump = (*block.control_node()).cast_mut::<Jump>().cast();
            self.record_phi_inputs(jump);
            block = jump.target();
        }
        // If we don't have state, this must be a fallthrough basic block.
        if !block.has_state() {
            return;
        }
        block.state().merge_node_aspects_unique_ptr(self.zone(), unique_ptr::new_move(self.known_node_aspects.p()));
    }

    #[inline]
    pub unsafe fn mark_possible_side_effect_call_builtin(&self, node: Ptr<CallBuiltin>) {
        self.known_node_aspects().mark_possible_side_effect_call_builtin(
            node,
            self.broker(),
            self.graph.is_tracing_enabled(),
        );
    }

    #[inline]
    pub unsafe fn mark_possible_side_effect_check_maps_with_migration(&self, node: Ptr<CheckMapsWithMigration>) {
        self.known_node_aspects().mark_possible_side_effect_check_maps_with_migration(
            node,
            self.broker(),
            self.graph.is_tracing_enabled(),
        );
    }

    #[inline]
    pub unsafe fn mark_possible_side_effect_check_maps_with_migration_and_deopt(
        &self,
        node: Ptr<CheckMapsWithMigrationAndDeopt>,
    ) {
        self.known_node_aspects().mark_possible_side_effect_check_maps_with_migration_and_deopt(
            node,
            self.broker(),
            self.graph.is_tracing_enabled(),
        );
    }

    #[inline]
    pub unsafe fn mark_possible_side_effect_ensure_writable_fast_elements(
        &self,
        node: Ptr<EnsureWritableFastElements>,
    ) {
        self.known_node_aspects().mark_possible_side_effect_ensure_writable_fast_elements(
            node,
            self.broker(),
            self.graph.is_tracing_enabled(),
        );
    }

    #[inline]
    pub unsafe fn mark_possible_side_effect_maybe_grow_fast_elements(&self, node: Ptr<MaybeGrowFastElements>) {
        self.known_node_aspects().mark_possible_side_effect_maybe_grow_fast_elements(
            node,
            self.broker(),
            self.graph.is_tracing_enabled(),
        );
    }

    #[inline]
    pub unsafe fn mark_possible_side_effect_migrate_map_if_needed(&self, node: Ptr<MigrateMapIfNeeded>) {
        self.known_node_aspects().mark_possible_side_effect_migrate_map_if_needed(
            node,
            self.broker(),
            self.graph.is_tracing_enabled(),
        );
    }

    #[inline]
    pub unsafe fn mark_possible_side_effect_store_map(&self, node: Ptr<StoreMap>) {
        self.known_node_aspects().mark_possible_side_effect_store_map(
            node,
            self.broker(),
            self.graph.is_tracing_enabled(),
        );
    }

    #[inline]
    pub unsafe fn mark_possible_side_effect_transition_elements_kind(&self, node: Ptr<TransitionElementsKind>) {
        self.known_node_aspects().mark_possible_side_effect_transition_elements_kind(
            node,
            self.broker(),
            self.graph.is_tracing_enabled(),
        );
    }

    #[inline]
    pub unsafe fn mark_possible_side_effect_transition_elements_kind_or_check_map(
        &self,
        node: Ptr<TransitionElementsKindOrCheckMap>,
    ) {
        self.known_node_aspects().mark_possible_side_effect_transition_elements_kind_or_check_map(
            node,
            self.broker(),
            self.graph.is_tracing_enabled(),
        );
    }

    #[inline]
    pub unsafe fn process_node(&self, node: Ptr<CheckSmi>) -> ProcessResult {
        self.record_type(NodeBase::input_node_mut(&*node, 0), node_type::SMI)
    }

    #[inline]
    pub unsafe fn process_node_check_string(&self, node: Ptr<CheckString>) -> ProcessResult {
        self.record_type(NodeBase::input_node_mut(&*node, 0), node_type::STRING)
    }

    #[inline]
    pub unsafe fn process_node_check_string_or_string_wrapper(
        &self,
        node: Ptr<CheckStringOrStringWrapper>,
    ) -> ProcessResult {
        self.record_type(NodeBase::input_node_mut(&*node, 0), node_type::STRING_OR_STRING_WRAPPER)
    }

    #[inline]
    pub unsafe fn process_node_check_string_or_oddball(&self, node: Ptr<CheckStringOrOddball>) -> ProcessResult {
        self.record_type(NodeBase::input_node_mut(&*node, 0), node_type::STRING_OR_ODDBALL)
    }

    #[inline]
    pub unsafe fn process_node_check_symbol(&self, node: Ptr<CheckSymbol>) -> ProcessResult {
        self.record_type(NodeBase::input_node_mut(&*node, 0), node_type::SYMBOL)
    }

    #[inline]
    pub unsafe fn process_node_check_number(&self, node: Ptr<CheckNumber>) -> ProcessResult {
        match node.mode() {
            ObjectConversion::ToNumber => self.record_type(NodeBase::input_node_mut(&*node, 0), node_type::NUMBER),
            ObjectConversion::ToNumeric => {
                // Smi, HeapNumber or BigInt.
                self.record_type(NodeBase::input_node_mut(&*node, 0), node_type::NUMERIC)
            }
        }
    }

    #[inline]
    pub unsafe fn process_node_check_holey_float64_not_hole_or_undefined(
        &self,
        node: Ptr<CheckHoleyFloat64NotHoleOrUndefined>,
    ) -> ProcessResult {
        self.record_type(NodeBase::input_node_mut(&*node, 0), node_type::NUMBER)
    }

    #[inline]
    pub unsafe fn process_node_unsafe_smi_untag(&self, node: Ptr<UnsafeSmiUntag>) -> ProcessResult {
        let info = self.get_or_create_info_for(NodeBase::input_node_mut(&*node, 0));
        if info.alternative_mut().int32().is_null() {
            info.alternative_mut().set_int32(node.base.base.base.base.p());
        }
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_node_unsafe_smi_tag_int32(&self, node: Ptr<UnsafeSmiTagInt32>) -> ProcessResult {
        let info = self.get_or_create_info_for(NodeBase::input_node_mut(&*node, 0));
        if info.alternative_mut().tagged().is_null() {
            info.alternative_mut().set_tagged(node.base.base.base.base.p());
        }
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_node_unsafe_smi_tag_uint32(&self, node: Ptr<UnsafeSmiTagUint32>) -> ProcessResult {
        let info = self.get_or_create_info_for(NodeBase::input_node_mut(&*node, 0));
        if info.alternative_mut().tagged().is_null() {
            info.alternative_mut().set_tagged(node.base.base.base.base.p());
        }
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_node_unsafe_smi_tag_int_ptr(&self, node: Ptr<UnsafeSmiTagIntPtr>) -> ProcessResult {
        let info = self.get_or_create_info_for(NodeBase::input_node_mut(&*node, 0));
        if info.alternative_mut().tagged().is_null() {
            info.alternative_mut().set_tagged(node.base.base.base.base.p());
        }
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_node_unsafe_smi_tag_float64(&self, node: Ptr<UnsafeSmiTagFloat64>) -> ProcessResult {
        let info = self.get_or_create_info_for(NodeBase::input_node_mut(&*node, 0));
        if info.alternative_mut().tagged().is_null() {
            info.alternative_mut().set_tagged(node.base.base.base.base.p());
        }
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_node_unsafe_smi_tag_holey_float64(
        &self,
        node: Ptr<UnsafeSmiTagHoleyFloat64>,
    ) -> ProcessResult {
        let info = self.get_or_create_info_for(NodeBase::input_node_mut(&*node, 0));
        if info.alternative_mut().tagged().is_null() {
            info.alternative_mut().set_tagged(node.base.base.base.base.p());
        }
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_node_truncate_unsafe_number_or_oddball_to_int32(
        &self,
        node: Ptr<TruncateUnsafeNumberOrOddballToInt32>,
    ) -> ProcessResult {
        let info = self.get_or_create_info_for(node.input_node_mut(0));
        if info.alternative_mut().truncated_int32_to_number().is_null() {
            info.alternative_mut().set_truncated_int32_to_number(node.cast());
        }
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_node_unsafe_float64_to_int32(&self, node: Ptr<UnsafeFloat64ToInt32>) -> ProcessResult {
        let info = self.get_or_create_info_for(NodeBase::input_node_mut(&*node, 0));
        if info.alternative_mut().int32().is_null() {
            info.alternative_mut().set_int32(node.base.base.base.base.p());
        }
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_node_unsafe_holey_float64_to_int32(
        &self,
        node: Ptr<UnsafeHoleyFloat64ToInt32>,
    ) -> ProcessResult {
        let info = self.get_or_create_info_for(NodeBase::input_node_mut(&*node, 0));
        if info.alternative_mut().int32().is_null() {
            info.alternative_mut().set_int32(node.base.base.base.base.p());
        }
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_node_change_int_ptr_to_float64(&self, node: Ptr<ChangeIntPtrToFloat64>) -> ProcessResult {
        let info = self.get_or_create_info_for(NodeBase::input_node_mut(&*node, 0));
        if info.alternative_mut().float64().is_null() {
            info.alternative_mut().set_float64(node.base.base.base.base.p());
        }
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_node_unsafe_number_to_float64(&self, node: Ptr<UnsafeNumberToFloat64>) -> ProcessResult {
        let info = self.get_or_create_info_for(NodeBase::input_node_mut(&*node, 0));
        if info.alternative_mut().float64().is_null() {
            info.alternative_mut().set_float64(node.base.base.base.base.p());
        }
        ProcessResult::Continue
    }

    // Note: number_or_oddball->Float64 conversions (such as
    // UnsafeNumberOrOddballToFloat64 and UnsafeHoleyFloat64ToFloat64) lose
    // oddball identity and are promoted to float64 alternative by explicit
    // handlers if and only if KNA has statically proven the input is strictly
    // NodeType::kNumber without oddballs.

    #[inline]
    pub unsafe fn process_node_check_maps(&self, node: Ptr<CheckMaps>) -> ProcessResult {
        // Re-establish map knowledge implied by an emitted check, so that later
        // phases re-running check building (e.g. the graph optimizer) do not
        // pessimize checks that the graph builder could fold.
        self.record_maps(node.receiver_input().node(), node.maps())
    }

    #[inline]
    pub unsafe fn process_node_check_maps_with_migration(&self, node: Ptr<CheckMapsWithMigration>) -> ProcessResult {
        self.record_maps(node.receiver_input().node(), node.maps())
    }

    #[inline]
    pub unsafe fn process_node_check_maps_with_migration_and_deopt(
        &self,
        node: Ptr<CheckMapsWithMigrationAndDeopt>,
    ) -> ProcessResult {
        self.record_maps(node.receiver_input().node(), node.maps())
    }

    #[inline]
    pub unsafe fn process_node_store_map(&self, node: Ptr<StoreMap>) -> ProcessResult {
        let map = node.map();
        let object = node.value_input_mut().node();
        if !self.get_or_create_info_for(object).set_possible_maps(
            Ptr::to(&mut ZoneCompactSet::<MapRef>::with_handle(map)),
            !map.is_stable(),
            static_type_for_map(map, self.broker()),
            self.broker(),
            self.known_node_aspects(),
        ) {
            return self.on_contradiction();
        }
        if !map.is_stable() {
            self.known_node_aspects().mark_side_effects_require_invalidation();
        }
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_node_load_tagged_field(&self, node: Ptr<LoadTaggedField>) -> ProcessResult {
        // Re-establish the static type recorded at graph building time (field
        // representation / stable field map derived).
        if node.type_() != node_type::UNKNOWN {
            let result = self.record_type(node.cast(), node.type_());
            if !matches!(result, ProcessResult::Continue) {
                return result;
            }
        }
        if node.stable_field_map().has_value() {
            let map = node.stable_field_map().value();
            if !self.get_or_create_info_for(node.cast()).set_possible_maps(
                Ptr::to(&mut ZoneCompactSet::<MapRef>::with_handle(map)),
                false,
                static_type_for_map(map, self.broker()),
                self.broker(),
                self.known_node_aspects(),
            ) {
                return self.on_contradiction();
            }
        }
        if !node.property_key().is_none() {
            let props_for_key =
                self.known_node_aspects().get_loaded_properties_for_key(node.constness(), node.property_key());
            *props_for_key.index(Ptr::to(&mut node.value_input().node())).m() = node.cast();
        }
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_node_load_fixed_array_element(&self, node: Ptr<LoadFixedArrayElement>) -> ProcessResult {
        self.known_node_aspects().record_tagged_keyed_property(
            node.elements_input().node(),
            node.index_input().node(),
            node,
        );
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_node_load_data_view_byte_length(&self, node: Ptr<LoadDataViewByteLength>) -> ProcessResult {
        let constness: PropertyConstness = if V8_FLAGS.track_array_buffer_views.to_value() {
            PropertyConstness::Mutable
        } else {
            PropertyConstness::Const
        };
        let props_for_key = self
            .known_node_aspects()
            .get_loaded_properties_for_key(constness, PropertyKey::array_buffer_view_byte_length());
        *props_for_key.index(Ptr::to(&mut node.value_input().node())).m() = node.base.base.base.base.p();
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_node_load_data_view_data_pointer(&self, node: Ptr<LoadDataViewDataPointer>) -> ProcessResult {
        let constness: PropertyConstness = if V8_FLAGS.track_array_buffer_views.to_value() {
            PropertyConstness::Mutable
        } else {
            PropertyConstness::Const
        };
        let props_for_key = self
            .known_node_aspects()
            .get_loaded_properties_for_key(constness, PropertyKey::array_buffer_view_data_pointer());
        *props_for_key.index(Ptr::to(&mut node.value_input().node())).m() = node.base.base.base.base.p();
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_node_load_typed_array_length(&self, node: Ptr<LoadTypedArrayLength>) -> ProcessResult {
        if !is_rab_gsab_typed_array_elements_kind(node.elements_kind()) {
            let constness: PropertyConstness = if V8_FLAGS.track_array_buffer_views.to_value() {
                PropertyConstness::Mutable
            } else {
                PropertyConstness::Const
            };
            let props_for_key =
                self.known_node_aspects().get_loaded_properties_for_key(constness, PropertyKey::typed_array_length());
            *props_for_key.index(Ptr::to(&mut node.value_input().node())).m() = node.cast();
        }
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_store_context_slot(
        &self,
        context: Ptr<ValueNode>,
        value: Ptr<ValueNode>,
        offset: i32,
        maybe_assigned: MaybeAssignedFlag,
    ) {
        rt::local!(
            ContextStoreResult,
            t = self.known_node_aspects().record_context_slot_store(self.graph, context, offset, value, maybe_assigned)
        );
    }

    #[inline]
    pub unsafe fn process_store_tagged_field_store_tagged_field_no_write_barrier(
        &self,
        node: Ptr<StoreTaggedFieldNoWriteBarrier>,
    ) {
        // If a store to a context, we use the specialized context slot cache.
        if node.is_store_to_context() {
            self.process_store_context_slot(
                node.object_input().node(),
                node.value_input().node(),
                (*node).offset(),
                node.maybe_assigned(),
            );
            return;
        }
        // ... otherwise we try the properties cache.
        if node.property_key().is_none() {
            return;
        }
        // Transitioning stores only mark maps as stale without clearing
        // loaded_properties, so a store to a tagged field must also invalidate
        // any cached double-field HeapNumber box for the same property name (and
        // vice versa for transitioning double-field box stores).
        if matches!(node.property_key().type_(), PropertyKeyType::Name) {
            self.known_node_aspects()
                .clear_loaded_properties_for_key(PropertyKey::double_field(node.property_key().name()));
        } else if matches!(node.property_key().type_(), PropertyKeyType::DoubleField) {
            self.known_node_aspects().clear_loaded_properties_for_key(PropertyKey::new(node.property_key().name()));
        }
        let props_for_key =
            self.known_node_aspects().get_loaded_properties_for_key(PropertyConstness::Mutable, node.property_key());
        // We don't do any aliasing analysis, so stores clobber all other cached
        // loads of a property with that key. We only need to do this for
        // non-constant properties, since constant properties are known not to
        // change and therefore can't be clobbered.
        // TODO(leszeks): Do some light aliasing analysis here, e.g. checking
        // whether there's an intersection of known maps.
        props_for_key.clear();
        *props_for_key.index(Ptr::to(&mut node.object_input().node())).m() = node.value_input().node();
    }

    #[inline]
    pub unsafe fn process_store_tagged_field_store_tagged_field_with_write_barrier(
        &self,
        node: Ptr<StoreTaggedFieldWithWriteBarrier>,
    ) {
        // If a store to a context, we use the specialized context slot cache.
        if node.is_store_to_context() {
            self.process_store_context_slot(
                node.object_input().node(),
                node.value_input().node(),
                (*node).offset(),
                node.maybe_assigned(),
            );
            return;
        }
        // ... otherwise we try the properties cache.
        if node.property_key().is_none() {
            return;
        }
        // Transitioning stores only mark maps as stale without clearing
        // loaded_properties, so a store to a tagged field must also invalidate
        // any cached double-field HeapNumber box for the same property name (and
        // vice versa for transitioning double-field box stores).
        if matches!(node.property_key().type_(), PropertyKeyType::Name) {
            self.known_node_aspects()
                .clear_loaded_properties_for_key(PropertyKey::double_field(node.property_key().name()));
        } else if matches!(node.property_key().type_(), PropertyKeyType::DoubleField) {
            self.known_node_aspects().clear_loaded_properties_for_key(PropertyKey::new(node.property_key().name()));
        }
        let props_for_key =
            self.known_node_aspects().get_loaded_properties_for_key(PropertyConstness::Mutable, node.property_key());
        // We don't do any aliasing analysis, so stores clobber all other cached
        // loads of a property with that key. We only need to do this for
        // non-constant properties, since constant properties are known not to
        // change and therefore can't be clobbered.
        // TODO(leszeks): Do some light aliasing analysis here, e.g. checking
        // whether there's an intersection of known maps.
        props_for_key.clear();
        *props_for_key.index(Ptr::to(&mut node.object_input().node())).m() = node.value_input().node();
    }

    #[inline]
    pub unsafe fn process_node_store_tagged_field_no_write_barrier(
        &self,
        node: Ptr<StoreTaggedFieldNoWriteBarrier>,
    ) -> ProcessResult {
        self.process_store_tagged_field_store_tagged_field_no_write_barrier(node);
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_node_store_tagged_field_with_write_barrier(
        &self,
        node: Ptr<StoreTaggedFieldWithWriteBarrier>,
    ) -> ProcessResult {
        self.process_store_tagged_field_store_tagged_field_with_write_barrier(node);
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_load_context_slot_load_context_slot(&self, node: Ptr<LoadContextSlot>) {
        let context = node.input_node_mut(0);
        let assigned = node.maybe_assigned();
        let cached_value = self.known_node_aspects().get_context_cached_value(context, (*node).offset(), assigned);
        if (*cached_value).is_null() {
            *cached_value.m() = node.cast();
        }
        if matches!(assigned, MaybeAssignedFlag::MaybeAssigned) {
            self.known_node_aspects().update_may_have_aliasing_contexts(
                self.broker(),
                self.broker().local_isolate(),
                context,
            );
        }
    }

    #[inline]
    pub unsafe fn process_load_context_slot_load_context_slot_no_cells(&self, node: Ptr<LoadContextSlotNoCells>) {
        let context = node.input_node_mut(0);
        let assigned = node.maybe_assigned();
        let cached_value = self.known_node_aspects().get_context_cached_value(context, (*node).offset(), assigned);
        if (*cached_value).is_null() {
            *cached_value.m() = node.cast();
        }
        if matches!(assigned, MaybeAssignedFlag::MaybeAssigned) {
            self.known_node_aspects().update_may_have_aliasing_contexts(
                self.broker(),
                self.broker().local_isolate(),
                context,
            );
        }
    }

    #[inline]
    pub unsafe fn process_node_load_context_slot(&self, node: Ptr<LoadContextSlot>) -> ProcessResult {
        self.process_load_context_slot_load_context_slot(node);
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_node_load_context_slot_no_cells(&self, node: Ptr<LoadContextSlotNoCells>) -> ProcessResult {
        self.process_load_context_slot_load_context_slot_no_cells(node);
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_node_store_context_slot_with_write_barrier(
        &self,
        node: Ptr<StoreContextSlotWithWriteBarrier>,
    ) -> ProcessResult {
        self.process_store_context_slot(
            node.context_input().node(),
            node.new_value_input().node(),
            (*node).offset(),
            MaybeAssignedFlag::MaybeAssigned,
        );
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_node_store_smi_context_cell(&self, node: Ptr<StoreSmiContextCell>) -> ProcessResult {
        self.process_store_context_slot(
            self.graph.get_constant(node.context().base.base),
            node.value_input().node(),
            node.slot_offset(),
            MaybeAssignedFlag::MaybeAssigned,
        );
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_node_store_int32_context_cell(&self, node: Ptr<StoreInt32ContextCell>) -> ProcessResult {
        self.process_store_context_slot(
            self.graph.get_constant(node.context().base.base),
            node.value_input().node(),
            node.slot_offset(),
            MaybeAssignedFlag::MaybeAssigned,
        );
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_node_store_float64_context_cell(&self, node: Ptr<StoreFloat64ContextCell>) -> ProcessResult {
        self.process_store_context_slot(
            self.graph.get_constant(node.context().base.base),
            node.value_input().node(),
            node.slot_offset(),
            MaybeAssignedFlag::MaybeAssigned,
        );
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_node_assume_type(&self, node: Ptr<AssumeType>) -> ProcessResult {
        self.record_type(node.input_node_mut(0), node.asserted_type())
    }

    #[inline]
    pub unsafe fn process_node_check_int32_is_smi(&self, node: Ptr<CheckInt32IsSmi>) -> ProcessResult {
        self.record_type(NodeBase::input_node_mut(&*node, 0), node_type::SMI)
    }

    #[inline]
    pub unsafe fn process_node_node(&self, node: Ptr<Node>) -> ProcessResult { ProcessResult::Continue }
}

impl rt::Destroy for RecomputeKnownNodeAspectsProcessor {
    #[inline(always)]
    unsafe fn destroy(this: *mut RecomputeKnownNodeAspectsProcessor) {
        RecomputeKnownNodeAspectsProcessor::destroy(&*this)
    }
}

pub trait ProcessNode<T>: Sized {
    unsafe fn process_node(&self, node: Ptr<T>) -> ProcessResult;
}

pub trait ProcessNodeStoreInt32ContextCell<T>: Sized {
    unsafe fn process_node(&self, node: Ptr<T>) -> ProcessResult;
}

rt::forward!(RecomputeKnownNodeAspectsProcessor as ProcessJumpLoop<Switch>: process(&self, node: Ptr<Switch>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_switch);
rt::forward!(RecomputeKnownNodeAspectsProcessor as ProcessBranchControlNode<BranchControlNode>: process(&self, node: Ptr<BranchControlNode>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_branch_control_node);
rt::forward!(RecomputeKnownNodeAspectsProcessor as ProcessJumpLoop<Jump>: process(&self, node: Ptr<Jump>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_jump);
rt::forward!(RecomputeKnownNodeAspectsProcessor as ProcessJumpLoop<CheckpointedJump>: process(&self, node: Ptr<CheckpointedJump>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_checkpointed_jump);
rt::forward!(RecomputeKnownNodeAspectsProcessor as ProcessJumpLoop<JumpLoop>: process(&self, node: Ptr<JumpLoop>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_jump_loop);
rt::forward!(RecomputeKnownNodeAspectsProcessor as ProcessJumpLoop<Throw>: process(&self, node: Ptr<Throw>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_throw);
rt::forward!(RecomputeKnownNodeAspectsProcessor as ProcessBranchControlNode<TerminalControlNode>: process(&self, node: Ptr<TerminalControlNode>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_terminal_control_node);
rt::forward!(RecomputeKnownNodeAspectsProcessor as ProcessNode<CheckSmi>: process_node(&self, node: Ptr<CheckSmi>) -> ProcessResult = Self::process_node);
rt::forward!(RecomputeKnownNodeAspectsProcessor as ProcessNode<CheckString>: process_node(&self, node: Ptr<CheckString>) -> ProcessResult = Self::process_node_check_string);
rt::forward!(RecomputeKnownNodeAspectsProcessor as ProcessNode<CheckStringOrStringWrapper>: process_node(&self, node: Ptr<CheckStringOrStringWrapper>) -> ProcessResult = Self::process_node_check_string_or_string_wrapper);
rt::forward!(RecomputeKnownNodeAspectsProcessor as ProcessNode<CheckStringOrOddball>: process_node(&self, node: Ptr<CheckStringOrOddball>) -> ProcessResult = Self::process_node_check_string_or_oddball);
rt::forward!(RecomputeKnownNodeAspectsProcessor as ProcessNode<CheckSymbol>: process_node(&self, node: Ptr<CheckSymbol>) -> ProcessResult = Self::process_node_check_symbol);
rt::forward!(RecomputeKnownNodeAspectsProcessor as ProcessNode<CheckNumber>: process_node(&self, node: Ptr<CheckNumber>) -> ProcessResult = Self::process_node_check_number);
rt::forward!(RecomputeKnownNodeAspectsProcessor as ProcessNode<CheckHoleyFloat64NotHoleOrUndefined>: process_node(&self, node: Ptr<CheckHoleyFloat64NotHoleOrUndefined>) -> ProcessResult = Self::process_node_check_holey_float64_not_hole_or_undefined);
rt::forward!(RecomputeKnownNodeAspectsProcessor as ProcessNode<UnsafeSmiUntag>: process_node(&self, node: Ptr<UnsafeSmiUntag>) -> ProcessResult = Self::process_node_unsafe_smi_untag);
rt::forward!(RecomputeKnownNodeAspectsProcessor as ProcessNode<UnsafeSmiTagInt32>: process_node(&self, node: Ptr<UnsafeSmiTagInt32>) -> ProcessResult = Self::process_node_unsafe_smi_tag_int32);
rt::forward!(RecomputeKnownNodeAspectsProcessor as ProcessNode<UnsafeSmiTagUint32>: process_node(&self, node: Ptr<UnsafeSmiTagUint32>) -> ProcessResult = Self::process_node_unsafe_smi_tag_uint32);
rt::forward!(RecomputeKnownNodeAspectsProcessor as ProcessNode<UnsafeSmiTagIntPtr>: process_node(&self, node: Ptr<UnsafeSmiTagIntPtr>) -> ProcessResult = Self::process_node_unsafe_smi_tag_int_ptr);
rt::forward!(RecomputeKnownNodeAspectsProcessor as ProcessNode<UnsafeSmiTagFloat64>: process_node(&self, node: Ptr<UnsafeSmiTagFloat64>) -> ProcessResult = Self::process_node_unsafe_smi_tag_float64);
rt::forward!(RecomputeKnownNodeAspectsProcessor as ProcessNode<UnsafeSmiTagHoleyFloat64>: process_node(&self, node: Ptr<UnsafeSmiTagHoleyFloat64>) -> ProcessResult = Self::process_node_unsafe_smi_tag_holey_float64);
rt::forward!(RecomputeKnownNodeAspectsProcessor as ProcessNode<TruncateUnsafeNumberOrOddballToInt32>: process_node(&self, node: Ptr<TruncateUnsafeNumberOrOddballToInt32>) -> ProcessResult = Self::process_node_truncate_unsafe_number_or_oddball_to_int32);
rt::forward!(RecomputeKnownNodeAspectsProcessor as ProcessNode<UnsafeFloat64ToInt32>: process_node(&self, node: Ptr<UnsafeFloat64ToInt32>) -> ProcessResult = Self::process_node_unsafe_float64_to_int32);
rt::forward!(RecomputeKnownNodeAspectsProcessor as ProcessNode<UnsafeHoleyFloat64ToInt32>: process_node(&self, node: Ptr<UnsafeHoleyFloat64ToInt32>) -> ProcessResult = Self::process_node_unsafe_holey_float64_to_int32);
rt::forward!(RecomputeKnownNodeAspectsProcessor as ProcessNode<ChangeIntPtrToFloat64>: process_node(&self, node: Ptr<ChangeIntPtrToFloat64>) -> ProcessResult = Self::process_node_change_int_ptr_to_float64);
rt::forward!(RecomputeKnownNodeAspectsProcessor as ProcessNode<UnsafeNumberToFloat64>: process_node(&self, node: Ptr<UnsafeNumberToFloat64>) -> ProcessResult = Self::process_node_unsafe_number_to_float64);
rt::forward!(RecomputeKnownNodeAspectsProcessor as ProcessNode<CheckMaps>: process_node(&self, node: Ptr<CheckMaps>) -> ProcessResult = Self::process_node_check_maps);
rt::forward!(RecomputeKnownNodeAspectsProcessor as ProcessNode<LoadTaggedField>: process_node(&self, node: Ptr<LoadTaggedField>) -> ProcessResult = Self::process_node_load_tagged_field);
rt::forward!(RecomputeKnownNodeAspectsProcessor as ProcessNode<LoadFixedArrayElement>: process_node(&self, node: Ptr<LoadFixedArrayElement>) -> ProcessResult = Self::process_node_load_fixed_array_element);
rt::forward!(RecomputeKnownNodeAspectsProcessor as ProcessNode<LoadDataViewByteLength>: process_node(&self, node: Ptr<LoadDataViewByteLength>) -> ProcessResult = Self::process_node_load_data_view_byte_length);
rt::forward!(RecomputeKnownNodeAspectsProcessor as ProcessNode<LoadDataViewDataPointer>: process_node(&self, node: Ptr<LoadDataViewDataPointer>) -> ProcessResult = Self::process_node_load_data_view_data_pointer);
rt::forward!(RecomputeKnownNodeAspectsProcessor as ProcessNode<LoadTypedArrayLength>: process_node(&self, node: Ptr<LoadTypedArrayLength>) -> ProcessResult = Self::process_node_load_typed_array_length);
rt::forward!(RecomputeKnownNodeAspectsProcessor as ProcessNodeStoreInt32ContextCell<StoreTaggedFieldNoWriteBarrier>: process_node(&self, node: Ptr<StoreTaggedFieldNoWriteBarrier>) -> ProcessResult = Self::process_node_store_tagged_field_no_write_barrier);
rt::forward!(RecomputeKnownNodeAspectsProcessor as ProcessNodeStoreInt32ContextCell<StoreTaggedFieldWithWriteBarrier>: process_node(&self, node: Ptr<StoreTaggedFieldWithWriteBarrier>) -> ProcessResult = Self::process_node_store_tagged_field_with_write_barrier);
rt::forward!(RecomputeKnownNodeAspectsProcessor as ProcessNode<LoadContextSlot>: process_node(&self, node: Ptr<LoadContextSlot>) -> ProcessResult = Self::process_node_load_context_slot);
rt::forward!(RecomputeKnownNodeAspectsProcessor as ProcessNode<LoadContextSlotNoCells>: process_node(&self, node: Ptr<LoadContextSlotNoCells>) -> ProcessResult = Self::process_node_load_context_slot_no_cells);
rt::forward!(RecomputeKnownNodeAspectsProcessor as ProcessNodeStoreInt32ContextCell<StoreContextSlotWithWriteBarrier>: process_node(&self, node: Ptr<StoreContextSlotWithWriteBarrier>) -> ProcessResult = Self::process_node_store_context_slot_with_write_barrier);
rt::forward!(RecomputeKnownNodeAspectsProcessor as ProcessNodeStoreInt32ContextCell<StoreSmiContextCell>: process_node(&self, node: Ptr<StoreSmiContextCell>) -> ProcessResult = Self::process_node_store_smi_context_cell);
rt::forward!(RecomputeKnownNodeAspectsProcessor as ProcessNodeStoreInt32ContextCell<StoreInt32ContextCell>: process_node(&self, node: Ptr<StoreInt32ContextCell>) -> ProcessResult = Self::process_node_store_int32_context_cell);
rt::forward!(RecomputeKnownNodeAspectsProcessor as ProcessNodeStoreInt32ContextCell<StoreFloat64ContextCell>: process_node(&self, node: Ptr<StoreFloat64ContextCell>) -> ProcessResult = Self::process_node_store_float64_context_cell);
rt::forward!(RecomputeKnownNodeAspectsProcessor as ProcessNode<AssumeType>: process_node(&self, node: Ptr<AssumeType>) -> ProcessResult = Self::process_node_assume_type);
rt::forward!(RecomputeKnownNodeAspectsProcessor as ProcessNode<CheckInt32IsSmi>: process_node(&self, node: Ptr<CheckInt32IsSmi>) -> ProcessResult = Self::process_node_check_int32_is_smi);

/// The object that {node} writes to, if that is all it writes to.
pub unsafe fn written_object(node: Ptr<NodeBase>) -> Ptr<ValueNode> {
    let opcode = node.opcode();
    if matches!(opcode, Opcode::StoreSmiContextCell | Opcode::StoreInt32ContextCell | Opcode::StoreFloat64ContextCell) {
        // Their input is the cell, not the context.
        return Ptr::null();
    }
    if matches!(opcode, Opcode::UpdateJSArrayLength) {
        return (*node).cast_mut::<UpdateJSArrayLength>().object_input().node().unwrap();
    }
    if is_simple_field_store(opcode) || matches!(opcode, Opcode::StoreMap) {
        return node.input_node_mut(0).unwrap();
    }
    Ptr::null()
}

pub unsafe fn add_effects(
    node: Ptr<NodeBase>,
    broker: Ptr<JSHeapBroker>,
    graph: Ptr<Graph>,
    mut effects: Ptr<LoopEffects>,
) {
    // Keep this in sync with KnownNodeAspects::MarkPossibleSideEffect and with
    // the stores in RecomputeKnownNodeAspectsProcessor::ProcessNode.
    let opcode = node.opcode();
    effects.m().has_writes = true;
    if !preserves_tagged_keyed_properties(opcode) {
        effects.m().tagged_elements_written = true;
    }
    if is_elements_array_write(opcode) {
        effects.keys_cleared.insert(Ptr::to(&mut PropertyKey::elements()));
        if matches!(opcode, Opcode::MaybeGrowFastElements) {
            effects.keys_cleared.insert(Ptr::to(&mut PropertyKey::new(broker.length_string().base.base)));
        }
        return;
    }
    if is_typed_array_store(opcode) {
        return;
    }
    let mut store_field = AddEffectsClosure { effects: effects.p() };
    let mut store_context_slot = AddEffectsClosure_2 { effects: effects.p() };
    let store_tagged_field =
        AddEffectsClosure_3 { store_context_slot: store_context_slot.p(), store_field: store_field.p() };
    match opcode {
        Opcode::StoreTaggedFieldNoWriteBarrier => {
            store_tagged_field
                .call_store_tagged_field_no_write_barrier((*node).cast_mut::<StoreTaggedFieldNoWriteBarrier>());
            return;
        }
        Opcode::StoreTaggedFieldWithWriteBarrier => {
            store_tagged_field
                .call_store_tagged_field_with_write_barrier((*node).cast_mut::<StoreTaggedFieldWithWriteBarrier>());
            return;
        }
        Opcode::StoreContextSlotWithWriteBarrier => {
            let store = (*node).cast_mut::<StoreContextSlotWithWriteBarrier>();
            store_context_slot.call(store.context_input().node().unwrap(), (*store).offset());
            return;
        }
        Opcode::StoreSmiContextCell => {
            let store = (*node).cast_mut::<StoreSmiContextCell>();
            store_context_slot.call(graph.get_constant(store.context().base.base), store.slot_offset());
            return;
        }
        Opcode::StoreInt32ContextCell => {
            let store = (*node).cast_mut::<StoreInt32ContextCell>();
            store_context_slot.call(graph.get_constant(store.context().base.base), store.slot_offset());
            return;
        }
        Opcode::StoreFloat64ContextCell => {
            let store = (*node).cast_mut::<StoreFloat64ContextCell>();
            store_context_slot.call(graph.get_constant(store.context().base.base), store.slot_offset());
            return;
        }
        Opcode::UpdateJSArrayLength => {
            effects.keys_cleared.insert(Ptr::to(&mut PropertyKey::new(broker.length_string().base.base)));
            return;
        }
        Opcode::StoreMap => {
            if (*node).cast_mut::<StoreMap>().is_transitioning() {
                effects.m().maps_transitioned = true;
            }
            return;
        }
        Opcode::TransitionElementsKind | Opcode::TransitionElementsKindOrCheckMap => {
            effects.m().elements_kind_transitioned = true;
            return;
        }
        Opcode::CallBuiltin => {
            if !KnownNodeAspects::builtin_invalidates_kna((*node).cast_mut::<CallBuiltin>().builtin()) {
                return;
            }
        }
        _ => {
            if is_simple_field_store(opcode) {
                return;
            }
        }
    }
    effects.m().unstable_aspects_cleared = true;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AddEffectsClosure {
    pub effects: Ptr<Ptr<LoopEffects>>,
}

impl AddEffectsClosure {
    #[inline]
    pub unsafe fn call(&self, key: PropertyKey) {
        if key.is_none() {
            return;
        }
        (*self.effects).keys_cleared.insert_copy(key.p());
        if matches!(key.type_(), PropertyKeyType::Name) {
            (*self.effects).keys_cleared.insert(Ptr::to(&mut PropertyKey::double_field(key.name())));
        } else if matches!(key.type_(), PropertyKeyType::DoubleField) {
            (*self.effects).keys_cleared.insert(Ptr::to(&mut PropertyKey::new(key.name())));
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AddEffectsClosure_2 {
    pub effects: Ptr<Ptr<LoopEffects>>,
}

impl AddEffectsClosure_2 {
    #[inline]
    pub unsafe fn call(&self, context: Ptr<ValueNode>, offset: i32) {
        (*self.effects).context_slot_written.insert(Ptr::to(&mut tuple_3::<Ptr<ValueNode>>::new(context, offset)));
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AddEffectsClosure_3 {
    pub store_context_slot: Ptr<AddEffectsClosure_2>,
    pub store_field: Ptr<AddEffectsClosure>,
}

impl AddEffectsClosure_3 {
    #[inline]
    pub unsafe fn call_store_tagged_field_no_write_barrier(&self, store: Ptr<StoreTaggedFieldNoWriteBarrier>) {
        if store.is_store_to_context() {
            self.store_context_slot.call(store.object_input().node().unwrap(), (*store).offset());
        } else {
            self.store_field.call(store.property_key());
        }
    }

    #[inline]
    pub unsafe fn call_store_tagged_field_with_write_barrier(&self, store: Ptr<StoreTaggedFieldWithWriteBarrier>) {
        if store.is_store_to_context() {
            self.store_context_slot.call(store.object_input().node().unwrap(), (*store).offset());
        } else {
            self.store_field.call(store.property_key());
        }
    }
}

impl RecomputeKnownNodeAspectsProcessor {
    /// Replaces the loop effects that the graph builder recorded by those of the
    /// graph as it is now, with all calls inlined.
    pub unsafe fn recompute_loop_effects(&self) {
        rt::scoped!(ZoneVector<OpenLoop>, open_loops = ZoneVector::<OpenLoop>::new(self.zone()));
        let process_node = {
            let open_loops = open_loops.p();
            move |node: Ptr<NodeBase>| {
                let opcode = node.opcode();
                if matches!(opcode, Opcode::InlinedAllocation | Opcode::CreateFunctionContext) {
                    for loop_ in rt::each(open_loops.begin_mut(), open_loops.end_mut()) {
                        RawHashSetValueNodeValueNodeFlatHashSetPolicy::insert_move::<Ptr<ValueNode>>(
                            &loop_.allocations,
                            Ptr::to(&mut (*node).cast_mut::<ValueNode>()),
                        );
                    }
                }
                if !node.properties().can_write() {
                    return;
                }
                let object = written_object(node);
                let loop_ = open_loops.rbegin_mut();
                while ne(loop_, open_loops.rend_mut()) {
                    if !object.is_null()
                        && RawHashSetValueNodeValueNodeFlatHashSetPolicy::contains::<Ptr<ValueNode>, Ptr<ValueNode>>(
                            &loop_.arrow().allocations,
                            object.p(),
                        )
                    {
                        // Then it was allocated in all outer loops, too.
                        loop_.arrow().effects.m().has_writes = true;
                        loop_.inc();
                        while ne(loop_, open_loops.rend_mut()) {
                            loop_.arrow().effects.m().has_writes = true;
                            loop_.inc();
                        }
                        break;
                    }
                    add_effects(node, self.broker(), self.graph, loop_.arrow().effects);
                    loop_.inc();
                }
            }
        };
        // All blocks of a loop lie between its header and its JumpLoop.
        let range = self.graph.blocks();
        for block in rt::values(range.begin_mut(), range.end_mut()) {
            if block.is_loop() {
                let loop_header = block.state().merge_offset();
                let effects = self.zone().make_loop_effects(loop_header, self.zone());
                effects.m().is_recomputed = true;
                rt::temp!(t, OpenLoop);
                open_loops.push_back_open_loop({
                    let v = t.p();
                    v.m().header = block;
                    v.m().effects = effects;
                    v.allocations.construct(self.zone(), 0);
                    t.live()
                });
            }
            if open_loops.empty() {
                continue;
            }
            block.for_each_node_and_control(process_node);
            let jump = block.control_node().try_cast_mut::<JumpLoop, { NodeBase::OPCODE_OF_JUMP_LOOP as u16 }>();
            if !jump.is_null() {
                // DCHECK_EQ(open_loops.back().header, jump->target());
                open_loops.back_mut().header.state().as_loop_header().set_loop_effects(open_loops.back_mut().effects);
                open_loops.pop_back_open_loop();
            }
        }
        // DCHECK(open_loops.empty());
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OpenLoop {
    pub header: Ptr<BasicBlock>,
    pub effects: Ptr<LoopEffects>,
    /// Objects that were allocated in this loop. What is known about older
    /// objects doesn't change when these are written.
    pub allocations: ZoneAbslFlatHashSetValueNode,
}

impl OpenLoop {
    #[inline]
    pub unsafe fn new_move(other: Ptr<Self>) -> Self {
        Self {
            header: other.header,
            effects: other.effects,
            allocations: ZoneAbslFlatHashSetValueNode::new_move(other.allocations.p()),
        }
    }

    #[inline]
    pub unsafe fn destroy(&self) { self.allocations.destroy(); }
}

impl rt::Destroy for OpenLoop {
    #[inline(always)]
    unsafe fn destroy(this: *mut OpenLoop) { OpenLoop::destroy(&*this) }
}

impl RecomputeKnownNodeAspectsProcessor {
    pub unsafe fn on_contradiction(&self) -> ProcessResult {
        let result: ReduceResult = if self.current_node().properties().can_eager_deopt() {
            // TODO(marja): Ideally, we would detect the empty type already when
            // MaglevGraphOptimizer processes the node and just insert an Abort here.
            // However, the current MaglevGraphOptimizer is incomplete, and sometimes
            // this is where empty types pop up the first time, thus we need to deopt
            // gracefully.
            self.reducer.emit_unconditional_deopt(DeoptimizeReason::WrongValue)
        } else {
            // We should never produce an empty type here but still execute the
            // code we generate after. This can be reached from AssumeType and from
            // re-establishing recorded facts on loads and inlined-call-result
            // wrappers.
            check!(matches!(self.current_node().opcode(), Opcode::AssumeType) || matches!(self.current_node().opcode(), Opcode::AssumeMap) || matches!(self.current_node().opcode(), Opcode::LoadTaggedField) || matches!(self.current_node().opcode(), Opcode::StoreMap) || matches!(self.current_node().opcode(), Opcode::ReturnedValue) || matches!(self.current_node().opcode(), Opcode::Identity), c"current_node()->opcode() == Opcode::kAssumeType || current_node()->opcode() == Opcode::kAssumeMap || current_node()->opcode() == Opcode::kLoadTaggedField || current_node()->opcode() == Opcode::kStoreMap || current_node()->opcode() == Opcode::kReturnedValue || current_node()->opcode() == Opcode::kIdentity");
            self.reducer.build_abort(AbortReason::Unreachable)
        };
        check!(result.is_done_with_abort(), c"result.IsDoneWithAbort()");
        ProcessResult::TruncateBlock
    }

    pub unsafe fn record_type(&self, node: Ptr<ValueNode>, type_: NodeType) -> ProcessResult {
        if matches!(
            self.known_node_aspects().ensure_type(self.broker(), node, type_, Ptr::null()),
            EnsureTypeResult::Contradiction
        ) {
            return self.on_contradiction();
        }
        ProcessResult::Continue
    }

    pub unsafe fn record_maps(&self, object: Ptr<ValueNode>, maps: Ptr<ZoneCompactSet<MapRef>>) -> ProcessResult {
        let merger = KnownMapsMerger::new(self.broker(), self.zone(), maps);
        merger.intersect_with_known_node_aspects(object, self.known_node_aspects());
        if merger.intersect_set().is_empty() {
            return self.on_contradiction();
        }
        if !merger.update_known_node_aspects(object, self.known_node_aspects()) {
            return self.on_contradiction();
        }
        ProcessResult::Continue
    }

    pub unsafe fn process_node_assume_map(&self, node: Ptr<AssumeMap>) -> ProcessResult {
        self.record_maps(node.object_input().node(), node.maps())
    }
}

rt::forward!(RecomputeKnownNodeAspectsProcessor as ProcessNode<AssumeMap>: process_node(&self, node: Ptr<AssumeMap>) -> ProcessResult = Self::process_node_assume_map);

pub unsafe fn assumed_or_static_input_type<NodeT: Copy>(node: Ptr<NodeT>, default_type: NodeType) -> NodeType {
    default_type
}

// DCHECK(node_type_is(node->assumed_input_type(), default_type));
pub unsafe fn assumed_or_static_input_type_truncate_checked_number_or_oddball_to_int32(
    node: Ptr<TruncateCheckedNumberOrOddballToInt32>,
    default_type: NodeType,
) -> NodeType {
    node.assumed_input_type()
}

impl RecomputeKnownNodeAspectsProcessor {
    pub unsafe fn process_node_checked_smi_tag_int32(&self, node: Ptr<CheckedSmiTagInt32>) -> ProcessResult {
        let info = self.get_or_create_info_for(NodeBase::input_node_mut(&*node, 0));
        if info.alternative_mut().tagged().is_null() {
            info.alternative_mut().set_tagged(node.base.base.base.base.p());
        }
        info.intersect_type(assumed_or_static_input_type(node, node_type::SMI));
        if info.type_() == node_type::NONE {
            let result = self.reducer.emit_unconditional_deopt(DeoptimizeReason::WrongValue);
            rt::check!(result.is_done_with_abort(), v8_fatal, c"result.IsDoneWithAbort()");
            return ProcessResult::TruncateBlock;
        }
        ProcessResult::Continue
    }

    pub unsafe fn process_node_checked_holey_float64_to_int32(
        &self,
        node: Ptr<CheckedHoleyFloat64ToInt32>,
    ) -> ProcessResult {
        let info = self.get_or_create_info_for(NodeBase::input_node_mut(&*node, 0));
        if info.alternative_mut().int32().is_null() {
            info.alternative_mut().set_int32(node.base.base.base.base.p());
        }
        info.intersect_type(assumed_or_static_input_type(node, node_type::NUMBER));
        if info.type_() == node_type::NONE {
            let result = self.reducer.emit_unconditional_deopt(DeoptimizeReason::WrongValue);
            rt::check!(result.is_done_with_abort(), v8_fatal, c"result.IsDoneWithAbort()");
            return ProcessResult::TruncateBlock;
        }
        ProcessResult::Continue
    }

    pub unsafe fn process_node_change_int32_to_holey_float64(
        &self,
        node: Ptr<ChangeInt32ToHoleyFloat64>,
    ) -> ProcessResult {
        let info = self.get_or_create_info_for(NodeBase::input_node_mut(&*node, 0));
        if info.alternative_mut().holey_float64().is_null() {
            info.alternative_mut().set_holey_float64(node.base.base.base.base.p());
        }
        info.intersect_type(assumed_or_static_input_type(node, node_type::NUMBER));
        if info.type_() == node_type::NONE {
            rt::check!(matches!(NodeTMixin::<NodeTMixin<ValueNode, ChangeInt32ToHoleyFloat64>, ChangeInt32ToHoleyFloat64>::opcode::<{ NodeBase::OPCODE_OF_CHANGE_INT32_TO_HOLEY_FLOAT64 as u16 }>(&*node), Opcode::ChangeInt32ToFloat64) || matches!(NodeTMixin::<NodeTMixin<ValueNode, ChangeInt32ToHoleyFloat64>, ChangeInt32ToHoleyFloat64>::opcode::<{ NodeBase::OPCODE_OF_CHANGE_INT32_TO_HOLEY_FLOAT64 as u16 }>(&*node), Opcode::ChangeInt32ToHoleyFloat64), v8_fatal, c"node->opcode() == Opcode::kChangeInt32ToFloat64 || node->opcode() == Opcode::kChangeInt32ToHoleyFloat64");
            let result = self.reducer.build_abort(AbortReason::Unreachable);
            rt::check!(result.is_done_with_abort(), v8_fatal, c"result.IsDoneWithAbort()");
            return ProcessResult::TruncateBlock;
        }
        ProcessResult::Continue
    }

    pub unsafe fn process_node_checked_number_to_float64(&self, node: Ptr<CheckedNumberToFloat64>) -> ProcessResult {
        let info = self.get_or_create_info_for(NodeBase::input_node_mut(&*node, 0));
        if info.alternative_mut().float64().is_null() {
            info.alternative_mut().set_float64(node.base.base.base.base.p());
        }
        info.intersect_type(assumed_or_static_input_type(node, node_type::NUMBER));
        if info.type_() == node_type::NONE {
            let result = self.reducer.emit_unconditional_deopt(DeoptimizeReason::WrongValue);
            rt::check!(result.is_done_with_abort(), v8_fatal, c"result.IsDoneWithAbort()");
            return ProcessResult::TruncateBlock;
        }
        ProcessResult::Continue
    }

    pub unsafe fn process_node_checked_smi_tag_float64(&self, node: Ptr<CheckedSmiTagFloat64>) -> ProcessResult {
        let info = self.get_or_create_info_for(NodeBase::input_node_mut(&*node, 0));
        if info.alternative_mut().tagged().is_null() {
            info.alternative_mut().set_tagged(node.base.base.base.base.p());
        }
        info.intersect_type(assumed_or_static_input_type(node, node_type::SMI));
        if info.type_() == node_type::NONE {
            let result = self.reducer.emit_unconditional_deopt(DeoptimizeReason::WrongValue);
            rt::check!(result.is_done_with_abort(), v8_fatal, c"result.IsDoneWithAbort()");
            return ProcessResult::TruncateBlock;
        }
        ProcessResult::Continue
    }

    pub unsafe fn process_node_checked_uint32_to_int32(&self, node: Ptr<CheckedUint32ToInt32>) -> ProcessResult {
        let info = self.get_or_create_info_for(NodeBase::input_node_mut(&*node, 0));
        if info.alternative_mut().int32().is_null() {
            info.alternative_mut().set_int32(node.base.base.base.base.p());
        }
        info.intersect_type(assumed_or_static_input_type(node, node_type::NUMBER));
        if info.type_() == node_type::NONE {
            let result = self.reducer.emit_unconditional_deopt(DeoptimizeReason::WrongValue);
            rt::check!(result.is_done_with_abort(), v8_fatal, c"result.IsDoneWithAbort()");
            return ProcessResult::TruncateBlock;
        }
        ProcessResult::Continue
    }

    pub unsafe fn process_node_checked_number_to_int32(&self, node: Ptr<CheckedNumberToInt32>) -> ProcessResult {
        let info = self.get_or_create_info_for(NodeBase::input_node_mut(&*node, 0));
        if info.alternative_mut().int32().is_null() {
            info.alternative_mut().set_int32(node.base.base.base.base.p());
        }
        info.intersect_type(assumed_or_static_input_type(node, node_type::NUMBER));
        if info.type_() == node_type::NONE {
            let result = self.reducer.emit_unconditional_deopt(DeoptimizeReason::WrongValue);
            rt::check!(result.is_done_with_abort(), v8_fatal, c"result.IsDoneWithAbort()");
            return ProcessResult::TruncateBlock;
        }
        ProcessResult::Continue
    }

    pub unsafe fn process_node_checked_smi_tag_int_ptr(&self, node: Ptr<CheckedSmiTagIntPtr>) -> ProcessResult {
        let info = self.get_or_create_info_for(NodeBase::input_node_mut(&*node, 0));
        if info.alternative_mut().tagged().is_null() {
            info.alternative_mut().set_tagged(node.base.base.base.base.p());
        }
        info.intersect_type(assumed_or_static_input_type(node, node_type::SMI));
        if info.type_() == node_type::NONE {
            let result = self.reducer.emit_unconditional_deopt(DeoptimizeReason::WrongValue);
            rt::check!(result.is_done_with_abort(), v8_fatal, c"result.IsDoneWithAbort()");
            return ProcessResult::TruncateBlock;
        }
        ProcessResult::Continue
    }

    pub unsafe fn process_node_checked_int_ptr_to_int32(&self, node: Ptr<CheckedIntPtrToInt32>) -> ProcessResult {
        let info = self.get_or_create_info_for(NodeBase::input_node_mut(&*node, 0));
        if info.alternative_mut().int32().is_null() {
            info.alternative_mut().set_int32(node.base.base.base.base.p());
        }
        info.intersect_type(assumed_or_static_input_type(node, node_type::NUMBER));
        if info.type_() == node_type::NONE {
            let result = self.reducer.emit_unconditional_deopt(DeoptimizeReason::WrongValue);
            rt::check!(result.is_done_with_abort(), v8_fatal, c"result.IsDoneWithAbort()");
            return ProcessResult::TruncateBlock;
        }
        ProcessResult::Continue
    }

    pub unsafe fn process_node_checked_float64_to_int32(&self, node: Ptr<CheckedFloat64ToInt32>) -> ProcessResult {
        let info = self.get_or_create_info_for(NodeBase::input_node_mut(&*node, 0));
        if info.alternative_mut().int32().is_null() {
            info.alternative_mut().set_int32(node.base.base.base.base.p());
        }
        info.intersect_type(assumed_or_static_input_type(node, node_type::NUMBER));
        if info.type_() == node_type::NONE {
            let result = self.reducer.emit_unconditional_deopt(DeoptimizeReason::WrongValue);
            rt::check!(result.is_done_with_abort(), v8_fatal, c"result.IsDoneWithAbort()");
            return ProcessResult::TruncateBlock;
        }
        ProcessResult::Continue
    }

    pub unsafe fn process_node_checked_smi_tag_uint32(&self, node: Ptr<CheckedSmiTagUint32>) -> ProcessResult {
        let info = self.get_or_create_info_for(NodeBase::input_node_mut(&*node, 0));
        if info.alternative_mut().tagged().is_null() {
            info.alternative_mut().set_tagged(node.base.base.base.base.p());
        }
        info.intersect_type(assumed_or_static_input_type(node, node_type::SMI));
        if info.type_() == node_type::NONE {
            let result = self.reducer.emit_unconditional_deopt(DeoptimizeReason::WrongValue);
            rt::check!(result.is_done_with_abort(), v8_fatal, c"result.IsDoneWithAbort()");
            return ProcessResult::TruncateBlock;
        }
        ProcessResult::Continue
    }

    pub unsafe fn process_node_checked_smi_untag(&self, node: Ptr<CheckedSmiUntag>) -> ProcessResult {
        let info = self.get_or_create_info_for(NodeBase::input_node_mut(&*node, 0));
        if info.alternative_mut().int32().is_null() {
            info.alternative_mut().set_int32(node.base.base.base.base.p());
        }
        info.intersect_type(assumed_or_static_input_type(node, node_type::SMI));
        if info.type_() == node_type::NONE {
            let result = self.reducer.emit_unconditional_deopt(DeoptimizeReason::WrongValue);
            rt::check!(result.is_done_with_abort(), v8_fatal, c"result.IsDoneWithAbort()");
            return ProcessResult::TruncateBlock;
        }
        ProcessResult::Continue
    }

    pub unsafe fn process_node_truncate_checked_number_or_oddball_to_int32(
        &self,
        node: Ptr<TruncateCheckedNumberOrOddballToInt32>,
    ) -> ProcessResult {
        let info = self.get_or_create_info_for(node.input_node_mut(0));
        if info.alternative_mut().truncated_int32_to_number().is_null() {
            info.alternative_mut().set_truncated_int32_to_number(node.cast());
        }
        info.intersect_type(assumed_or_static_input_type_truncate_checked_number_or_oddball_to_int32(
            node,
            node_type::NUMBER_OR_ODDBALL,
        ));
        if info.type_() == node_type::NONE {
            let result = self.reducer.emit_unconditional_deopt(DeoptimizeReason::WrongValue);
            rt::check!(result.is_done_with_abort(), v8_fatal, c"result.IsDoneWithAbort()");
            return ProcessResult::TruncateBlock;
        }
        ProcessResult::Continue
    }

    pub unsafe fn process_node_checked_holey_float64_to_float64(
        &self,
        node: Ptr<CheckedHoleyFloat64ToFloat64>,
    ) -> ProcessResult {
        let info = self.get_or_create_info_for(NodeBase::input_node_mut(&*node, 0));
        if info.alternative_mut().float64().is_null() {
            info.alternative_mut().set_float64(node.base.base.base.base.p());
        }
        info.intersect_type(assumed_or_static_input_type(node, node_type::NUMBER));
        if info.type_() == node_type::NONE {
            let result = self.reducer.emit_unconditional_deopt(DeoptimizeReason::WrongValue);
            rt::check!(result.is_done_with_abort(), v8_fatal, c"result.IsDoneWithAbort()");
            return ProcessResult::TruncateBlock;
        }
        ProcessResult::Continue
    }

    pub unsafe fn process_node_change_int32_to_float64(&self, node: Ptr<ChangeInt32ToFloat64>) -> ProcessResult {
        let info = self.get_or_create_info_for(NodeBase::input_node_mut(&*node, 0));
        if info.alternative_mut().float64().is_null() {
            info.alternative_mut().set_float64(node.base.base.base.base.p());
        }
        info.intersect_type(assumed_or_static_input_type(node, node_type::NUMBER));
        if info.type_() == node_type::NONE {
            rt::check!(matches!(NodeTMixin::<NodeTMixin<ValueNode, ChangeInt32ToFloat64>, ChangeInt32ToFloat64>::opcode::<{ NodeBase::OPCODE_OF_CHANGE_INT32_TO_FLOAT64 as u16 }>(&*node), Opcode::ChangeInt32ToFloat64) || matches!(NodeTMixin::<NodeTMixin<ValueNode, ChangeInt32ToFloat64>, ChangeInt32ToFloat64>::opcode::<{ NodeBase::OPCODE_OF_CHANGE_INT32_TO_FLOAT64 as u16 }>(&*node), Opcode::ChangeInt32ToHoleyFloat64), v8_fatal, c"node->opcode() == Opcode::kChangeInt32ToFloat64 || node->opcode() == Opcode::kChangeInt32ToHoleyFloat64");
            let result = self.reducer.build_abort(AbortReason::Unreachable);
            rt::check!(result.is_done_with_abort(), v8_fatal, c"result.IsDoneWithAbort()");
            return ProcessResult::TruncateBlock;
        }
        ProcessResult::Continue
    }
}

rt::forward!(RecomputeKnownNodeAspectsProcessor as ProcessNode<CheckedSmiTagInt32>: process_node(&self, node: Ptr<CheckedSmiTagInt32>) -> ProcessResult = Self::process_node_checked_smi_tag_int32);
rt::forward!(RecomputeKnownNodeAspectsProcessor as ProcessNode<CheckedHoleyFloat64ToInt32>: process_node(&self, node: Ptr<CheckedHoleyFloat64ToInt32>) -> ProcessResult = Self::process_node_checked_holey_float64_to_int32);
rt::forward!(RecomputeKnownNodeAspectsProcessor as ProcessNode<ChangeInt32ToHoleyFloat64>: process_node(&self, node: Ptr<ChangeInt32ToHoleyFloat64>) -> ProcessResult = Self::process_node_change_int32_to_holey_float64);
rt::forward!(RecomputeKnownNodeAspectsProcessor as ProcessNode<CheckedNumberToFloat64>: process_node(&self, node: Ptr<CheckedNumberToFloat64>) -> ProcessResult = Self::process_node_checked_number_to_float64);
rt::forward!(RecomputeKnownNodeAspectsProcessor as ProcessNode<CheckedSmiTagFloat64>: process_node(&self, node: Ptr<CheckedSmiTagFloat64>) -> ProcessResult = Self::process_node_checked_smi_tag_float64);
rt::forward!(RecomputeKnownNodeAspectsProcessor as ProcessNode<CheckedUint32ToInt32>: process_node(&self, node: Ptr<CheckedUint32ToInt32>) -> ProcessResult = Self::process_node_checked_uint32_to_int32);
rt::forward!(RecomputeKnownNodeAspectsProcessor as ProcessNode<CheckedNumberToInt32>: process_node(&self, node: Ptr<CheckedNumberToInt32>) -> ProcessResult = Self::process_node_checked_number_to_int32);
rt::forward!(RecomputeKnownNodeAspectsProcessor as ProcessNode<CheckedSmiTagIntPtr>: process_node(&self, node: Ptr<CheckedSmiTagIntPtr>) -> ProcessResult = Self::process_node_checked_smi_tag_int_ptr);
rt::forward!(RecomputeKnownNodeAspectsProcessor as ProcessNode<CheckedIntPtrToInt32>: process_node(&self, node: Ptr<CheckedIntPtrToInt32>) -> ProcessResult = Self::process_node_checked_int_ptr_to_int32);
rt::forward!(RecomputeKnownNodeAspectsProcessor as ProcessNode<CheckedFloat64ToInt32>: process_node(&self, node: Ptr<CheckedFloat64ToInt32>) -> ProcessResult = Self::process_node_checked_float64_to_int32);
rt::forward!(RecomputeKnownNodeAspectsProcessor as ProcessNode<CheckedSmiTagUint32>: process_node(&self, node: Ptr<CheckedSmiTagUint32>) -> ProcessResult = Self::process_node_checked_smi_tag_uint32);
rt::forward!(RecomputeKnownNodeAspectsProcessor as ProcessNode<CheckedSmiUntag>: process_node(&self, node: Ptr<CheckedSmiUntag>) -> ProcessResult = Self::process_node_checked_smi_untag);
rt::forward!(RecomputeKnownNodeAspectsProcessor as ProcessNode<TruncateCheckedNumberOrOddballToInt32>: process_node(&self, node: Ptr<TruncateCheckedNumberOrOddballToInt32>) -> ProcessResult = Self::process_node_truncate_checked_number_or_oddball_to_int32);
rt::forward!(RecomputeKnownNodeAspectsProcessor as ProcessNode<CheckedHoleyFloat64ToFloat64>: process_node(&self, node: Ptr<CheckedHoleyFloat64ToFloat64>) -> ProcessResult = Self::process_node_checked_holey_float64_to_float64);
rt::forward!(RecomputeKnownNodeAspectsProcessor as ProcessNode<ChangeInt32ToFloat64>: process_node(&self, node: Ptr<ChangeInt32ToFloat64>) -> ProcessResult = Self::process_node_change_int32_to_float64);

impl RecomputeKnownNodeAspectsProcessor {
    pub unsafe fn process_node_checked_number_or_oddball_to_float64(
        &self,
        node: Ptr<CheckedNumberOrOddballToFloat64>,
    ) -> ProcessResult {
        let info = self.get_or_create_info_for(node.input_node_mut(0));
        info.intersect_type(node.assumed_input_type());
        if info.alternative_mut().float64().is_null()
            && node_type_is(info.type_(), node_type::NUMBER, NodeTypeIsVariant::AllowNone)
        {
            info.alternative_mut().set_float64(node.cast());
        }
        if info.type_() == node_type::NONE {
            let result = self.reducer.emit_unconditional_deopt(DeoptimizeReason::WrongValue);
            check!(result.is_done_with_abort(), c"result.IsDoneWithAbort()");
            return ProcessResult::TruncateBlock;
        }
        ProcessResult::Continue
    }
}

rt::forward!(RecomputeKnownNodeAspectsProcessor as ProcessNode<CheckedNumberOrOddballToFloat64>: process_node(&self, node: Ptr<CheckedNumberOrOddballToFloat64>) -> ProcessResult = Self::process_node_checked_number_or_oddball_to_float64);

impl RecomputeKnownNodeAspectsProcessor {
    pub unsafe fn process_node_unsafe_number_or_oddball_to_float64(
        &self,
        node: Ptr<UnsafeNumberOrOddballToFloat64>,
    ) -> ProcessResult {
        let info = self.get_or_create_info_for(node.input_node_mut(0));
        if info.alternative_mut().float64().is_null()
            && node_type_is(info.type_(), node_type::NUMBER, NodeTypeIsVariant::AllowNone)
        {
            info.alternative_mut().set_float64(node.cast());
        }
        ProcessResult::Continue
    }
}

rt::forward!(RecomputeKnownNodeAspectsProcessor as ProcessNode<UnsafeNumberOrOddballToFloat64>: process_node(&self, node: Ptr<UnsafeNumberOrOddballToFloat64>) -> ProcessResult = Self::process_node_unsafe_number_or_oddball_to_float64);

impl RecomputeKnownNodeAspectsProcessor {
    pub unsafe fn process_node_unsafe_holey_float64_to_float64(
        &self,
        node: Ptr<UnsafeHoleyFloat64ToFloat64>,
    ) -> ProcessResult {
        let info = self.get_or_create_info_for(NodeBase::input_node_mut(&*node, 0));
        if info.alternative_mut().float64().is_null()
            && node_type_is(info.type_(), node_type::NUMBER, NodeTypeIsVariant::AllowNone)
        {
            info.alternative_mut().set_float64(node.base.base.base.base.p());
        }
        ProcessResult::Continue
    }
}

rt::forward!(RecomputeKnownNodeAspectsProcessor as ProcessNode<UnsafeHoleyFloat64ToFloat64>: process_node(&self, node: Ptr<UnsafeHoleyFloat64ToFloat64>) -> ProcessResult = Self::process_node_unsafe_holey_float64_to_float64);
