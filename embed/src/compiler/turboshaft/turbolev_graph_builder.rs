// Copyright 2023 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/turboshaft/turbolev-graph-builder.cc, src/compiler/turboshaft/turbolev-graph-builder.h
// What libv8.so has in another form than src/compiler/turboshaft/turbolev_graph_builder.rs, or alone.

use super::*;
use crate::src::base::logging::unreachable;

impl BlockOriginTrackingReducer {
    #[inline]
    pub unsafe fn bind(this: *mut Self, block: *mut Block) {
        VariableReducer::<
            RequiredOptimizationReducer<
                EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceTurbolevEarlyLoweringReducer>>,
            >,
        >::bind_2::<
            ValueNumberingReducer<AssemblerOpInterfaceTurbolevEarlyLoweringReducer>,
            AssemblerTurbolevEarlyLoweringReducer,
            List1RequiredOptimizationReducer,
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
        >(
            this as *mut VariableReducer<
                RequiredOptimizationReducer<
                    EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceTurbolevEarlyLoweringReducer>>,
                >,
            >,
            block,
        );
        *GrowingSidetable::<*const BasicBlock, BlockIndex>::index(
            &raw mut (*this).turboshaft_block_origins.base,
            Block::index(block),
        ) = (*this).maglev_input_block;
        Self::start_exception_phi_input_snapshot(this, block);
    }
}

impl GraphBuildingNodeProcessor {
    #[inline]
    pub unsafe fn start_multi_predecessor_exception_block(
        this: *mut Self,
        maglev_catch_handler: *mut BasicBlock,
        turboshaft_catch_handler: *mut Block,
    ) {
        if !BasicBlock::has_phi(maglev_catch_handler) {
            // The very simple case: the catch handler didn't have any Phis, we don't
            // have to do anything complex.

            // Binding the catch handler should always succeed since
            // start_exception_block should have already bailed out if the current block
            // isn't reachable (which is the only reason for which a Bind could fail).
            AssemblerTurbolevEarlyLoweringReducer::bind_reachable(Self::asm(this), turboshaft_catch_handler);
            (*this).catch_block_begin = AssemblerOpInterfaceTurbolevEarlyLoweringReducer::catch_block_begin::<
                EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceTurbolevEarlyLoweringReducer>>,
                Object,
                BlockOriginTrackingReducer,
                (),
                (),
                (),
                (),
            >(rt::base_after::<AssemblerData, _, _>(Self::asm(this)));
            return;
        }
        // Inserting the tagging in all of the predecessors.
        let mut predecessors = rt::room!(SmallVector<*mut Block, 8>);
        Block::predecessors(&raw mut predecessors, turboshaft_catch_handler);
        let _predecessors = rt::guard(&raw mut predecessors);
        Block::reset_all_predecessors(turboshaft_catch_handler);
        rt::object!(
            SmallVector<V<Object>, 16>,
            catch_block_begins = <SmallVector<V<Object>, 16>>::construct::<{ INLINE_SIZE_16 }>()
        );
        for predecessor in rt::values(
            <SmallVector<*mut Block, 8>>::begin_mut(&raw mut predecessors),
            <SmallVector<*mut Block, 8>>::end_mut(&raw mut predecessors),
        ) {
            // Recording the catch_block_begin of this predecessor.
            let catch_begin = V::<Object>::from_op_index(Block::begin(predecessor));
            <SmallVector<V<Object>, 16>>::push_back(catch_block_begins, catch_begin);
            Self::tag_exception_phi_inputs_for_block(this, predecessor, maglev_catch_handler, turboshaft_catch_handler);
        }
        // Finally binding the catch handler (should always succeeds since
        // start_exception_block bails out if the catch handler isn't reachable).
        AssemblerTurbolevEarlyLoweringReducer::bind_reachable(Self::asm(this), turboshaft_catch_handler);
        // We now need to insert a Phi for the CatchBlockBegins of the
        // predecessors (usually, we would just call `__ CatchBlockbegin`, which
        // takes care of creating a Phi node if necessary, but this won't work here,
        // because this mechanisms expects the catch_block_begin to be the 1st
        // instruction of the predecessors, and it isn't the case since the
        // predecessors are now the blocks with the tagging).
        (*this).catch_block_begin = AssemblerOpInterfaceTurbolevEarlyLoweringReducer::phi_object::<()>(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            &vector_of::<SmallVector<V<Object>, 16>, V<Object>>(catch_block_begins),
        );
    }

    #[inline]
    pub unsafe fn tag_exception_phi_inputs_for_block(
        this: *mut Self,
        old_block: *mut Block,
        maglev_catch_handler: *mut BasicBlock,
        turboshaft_catch_handler: *mut Block,
    ) {
        // We start by patching in-place the predecessors final Goto of {old_block}
        // to jump to a new block (in which we'll insert the tagging).
        let new_block = AssemblerTurbolevEarlyLoweringReducer::new_block(Self::asm(this));
        let old_goto = Operation::cast_mut::<GotoOp>(Block::last_operation_mut(
            old_block,
            AssemblerTurbolevEarlyLoweringReducer::output_graph(Self::asm(this)),
        )) as *const GotoOp;
        graph::Graph::replace_goto_op(
            AssemblerTurbolevEarlyLoweringReducer::output_graph(Self::asm(this)),
            graph::Graph::index(
                AssemblerTurbolevEarlyLoweringReducer::output_graph(Self::asm(this)),
                &raw const (*old_goto).base.base.base,
            ),
            new_block,
            /* is_backedge */ false,
        );
        AssemblerTurbolevEarlyLoweringReducer::add_predecessor(Self::asm(this), old_block, new_block, false);
        // Now, we bind the new block and insert the taggings
        AssemblerTurbolevEarlyLoweringReducer::bind_reachable(Self::asm(this), new_block);
        Self::insert_tagging_for_phis(this, maglev_catch_handler);
        // Finally, we just go from this block to the catch handler.
        AssemblerOpInterfaceTurbolevEarlyLoweringReducer::goto::<
            RequiredOptimizationReducer<
                EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceTurbolevEarlyLoweringReducer>>,
            >,
            ValueNumberingReducer<AssemblerOpInterfaceTurbolevEarlyLoweringReducer>,
            BlockOriginTrackingReducer,
            AssemblerTurbolevEarlyLoweringReducer,
        >(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), turboshaft_catch_handler);
    }

    #[inline]
    pub unsafe fn emit_loop_single_predecessor_block(this: *mut Self, maglev_loop_header: *mut BasicBlock) {
        // This loop header used to be bypassed by generator resume edges. It will
        // now act as a secondary switch for the generator resumes.
        let generator_preds = UnorderedMapGeneratorSplitEdge::index_copy_basic_block(
            &raw mut (*this).pre_loop_generator_blocks,
            &raw const maglev_loop_header as *const *const BasicBlock,
        );
        // {generator_preds} contains all of the edges that were bypassing this
        // loop header. Rather than adding that many predecessors to the loop
        // header, will create a single predecessor, {pred_for_generator}, to
        // which all of the edges of {generator_preds} will go.
        let pred_for_generator = AssemblerTurbolevEarlyLoweringReducer::new_block(Self::asm(this));
        for pred in rt::values(
            vector::<GeneratorSplitEdge, allocator<GeneratorSplitEdge>>::begin_mut(generator_preds).__i,
            vector::<GeneratorSplitEdge, allocator<GeneratorSplitEdge>>::end_mut(generator_preds).__i,
        ) {
            AssemblerTurbolevEarlyLoweringReducer::bind(Self::asm(this), pred.pre_loop_dst);
            VariableReducer::<
                RequiredOptimizationReducer<
                    EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceTurbolevEarlyLoweringReducer>>,
                >,
            >::set_variable::<AssemblerTurbolevEarlyLoweringReducer>(
                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                (*this).header_switch_input,
                AssemblerOpInterfaceTurbolevEarlyLoweringReducer::word32_constant_i32_block_origin_tracking_reducer(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    pred.switch_value,
                )
                .base,
            );
            AssemblerOpInterfaceTurbolevEarlyLoweringReducer::goto::<
                RequiredOptimizationReducer<
                    EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceTurbolevEarlyLoweringReducer>>,
                >,
                ValueNumberingReducer<AssemblerOpInterfaceTurbolevEarlyLoweringReducer>,
                BlockOriginTrackingReducer,
                AssemblerTurbolevEarlyLoweringReducer,
            >(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), pred_for_generator);
        }
        AssemblerTurbolevEarlyLoweringReducer::bind(Self::asm(this), pred_for_generator);
        let switch_var_first_input = V::<Word32>::from_op_index(VariableReducer::<
            RequiredOptimizationReducer<
                EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceTurbolevEarlyLoweringReducer>>,
            >,
        >::get_variable(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            (*this).header_switch_input,
        ));
        Self::build_jump(this, maglev_loop_header);
        (*this).on_generator_switch_loop = true;
        let loop_pred = *UnorderedMapBlock::index_copy(
            &raw mut (*this).loop_single_edge_predecessors.base,
            &raw const maglev_loop_header as *const *const BasicBlock,
        );
        AssemblerTurbolevEarlyLoweringReducer::bind(Self::asm(this), loop_pred);
        if BasicBlock::has_phi(maglev_loop_header) {
            Self::compute_predecessor_permutations(this, maglev_loop_header, loop_pred);
            // Now we need to emit Phis (one per loop phi in {block}, which should
            // contain the same input except for the backedge).
            <SmallVector<OpIndex, 16>>::clear(&raw mut (*this).loop_phis_first_input);
            (*this).loop_phis_first_input_index = 0;
            let range = BasicBlock::phis(maglev_loop_header);
            let mut begin = <ThreadedListBase<Phi>>::begin_mut(range);
            let end = <ThreadedListBase<Phi>>::end_mut(range);
            while !begin.eq(end) {
                let phi = *<ThreadedListBaseIterator<Phi>>::deref(&raw mut begin);
                let skip_backedge: i32 = 1;
                let input_count = NodeBase::input_count(&raw const (*phi).base.base).wrapping_sub(skip_backedge);
                // Adding an input to the Phis to account for the additional
                // generator-related predecessor.
                let additional_input: V<Any> = match ValueNode::value_representation(phi as *const ValueNode) {
                    ValueRepresentation::Tagged => V::<Any>::from_v::<Object>((*this).dummy_object_input),
                    ValueRepresentation::Int32 | ValueRepresentation::Uint32 => {
                        V::<Any>::from_v::<Word32>((*this).dummy_word32_input)
                    }
                    ValueRepresentation::Float64 | ValueRepresentation::HoleyFloat64 => {
                        V::<Any>::from_v::<Float64>((*this).dummy_float64_input)
                    }
                    ValueRepresentation::IntPtr | ValueRepresentation::RawPtr | ValueRepresentation::None => {
                        // Maglev doesn't have int_ptr / RawPtr Phis.
                        unreachable!()
                    }
                };
                <SmallVector<OpIndex, 16>>::push_back(
                    &raw mut (*this).loop_phis_first_input,
                    Self::make_phi_maybe_permute_inputs(
                        this,
                        phi as *mut ValueNode,
                        input_count,
                        OptionalV::<Any>::from_v(additional_input),
                    )
                    .base,
                );
                <ThreadedListBaseIterator<Phi>>::inc(&raw mut begin);
            }
        }
        // We now emit the Phi that will be used in the loop's main switch.
        rt::object!(SmallVector<OpIndex, 16>, inputs = <SmallVector<OpIndex, 16>>::construct::<{ INLINE_SIZE_16 }>());
        let skip_generator_predecessor: i32 = 1;
        // We insert a default input for all of the non-generator predecessor.
        let input_count_without_generator =
            Block::predecessor_count(loop_pred).wrapping_sub(skip_generator_predecessor);
        <SmallVector<OpIndex, 16>>::insert_usize(
            inputs,
            <SmallVector<OpIndex, 16>>::begin_mut(inputs),
            input_count_without_generator as usize,
            &raw const (*this).loop_default_generator_value.base,
        );
        // And we insert the "true" input for the generator predecessor (which is
        // {pred_for_generator} above).
        <SmallVector<OpIndex, 16>>::push_back(inputs, switch_var_first_input.base);
        VariableReducer::<
            RequiredOptimizationReducer<
                EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceTurbolevEarlyLoweringReducer>>,
            >,
        >::set_variable::<AssemblerTurbolevEarlyLoweringReducer>(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            (*this).header_switch_input,
            AssemblerOpInterfaceTurbolevEarlyLoweringReducer::phi_op_index::<
                RequiredOptimizationReducer<
                    EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceTurbolevEarlyLoweringReducer>>,
                >,
                (),
                (),
            >(
                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                vector_of::<SmallVector<OpIndex, 16>, OpIndex>(inputs).to_op_index_vector(),
                RegisterRepresentation::word32(),
            ),
        );
        // Actually jumping to the loop.
        AssemblerOpInterfaceTurbolevEarlyLoweringReducer::goto::<
            RequiredOptimizationReducer<
                EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceTurbolevEarlyLoweringReducer>>,
            >,
            ValueNumberingReducer<AssemblerOpInterfaceTurbolevEarlyLoweringReducer>,
            BlockOriginTrackingReducer,
            AssemblerTurbolevEarlyLoweringReducer,
        >(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), Self::map(this, maglev_loop_header));
    }

    #[inline]
    pub unsafe fn process_throw_super_already_called_if_not_tdz_hole(
        this: *mut Self,
        node: *mut ThrowSuperAlreadyCalledIfNotTdzHole,
        mut state: *const ProcessingState,
    ) -> ProcessResult {
        rt::object!(
            throwing_scope =
                GraphBuildingNodeProcessorThrowingScope::construct(this, &raw mut (*node).base.base.base.base.base)
        );
        {
            let mut state = rt::room!(ControlFlowHelperIfStateTurbolevEarlyLoweringReducer);
            let mut iteration: i32 = 0;
            let mut bound = false as i32;
            while iteration < 3 {
                if iteration == 2 {
                    AssemblerOpInterfaceTurbolevEarlyLoweringReducer::control_flow_helper_end_if(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                        &raw mut state,
                    );
                } else if iteration == 0 && {
                    bound = AssemblerOpInterfaceTurbolevEarlyLoweringReducer::control_flow_helper_bind_if_not(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                        ConditionWithHint::new(
                            AssemblerOpInterfaceTurbolevEarlyLoweringReducer::root_equal(
                                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                V::<Object>::from_op_index(Self::map_input(
                                    this,
                                    ThrowSuperAlreadyCalledIfNotTdzHole::value_input(node),
                                    true,
                                )),
                                RootIndex::TdzHoleValue,
                                (*this).isolate,
                            ),
                            BranchHint::True,
                        ),
                        &raw mut state,
                    ) as i32;
                    bound
                } != 0
                {
                    let _maybe_frame_state = Self::build_frame_state_lazy_deopt_info(
                        this,
                        NodeBase::lazy_deopt_info_mut(&raw mut (*node).base.base.base.base.base),
                    );
                    if !_maybe_frame_state.base.has_value() {
                        return ProcessResult::Abort;
                    }
                    let frame_state = _maybe_frame_state.value();
                    AssemblerOpInterfaceTurbolevEarlyLoweringReducer::call_runtime_lazy_frame_state_no_arguments::<
                        Any,
                        { ThrowSuperAlreadyCalledError::FUNCTION as i32 },
                        (),
                        ThrowSuperAlreadyCalledError,
                        (),
                    >(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                        OptionalV::<LazyFrameState>::from_v(frame_state),
                        V::<Context>::from_v::<NativeContext>(Self::native_context(this)),
                        &NoArguments { _empty: 0 },
                        Self::should_lazy_deopt_on_throw(this, &raw mut (*node).base.base.base.base.base),
                    );
                    // TODO(dmercadier): use runtime_abort here instead of Unreachable.
                    // However, before doing so, runtime_abort should be changed so that 1)
                    // it's a block terminator and 2) it doesn't call the runtime when
                    // v8_flags.trap_on_abort is true.
                    AssemblerOpInterfaceTurbolevEarlyLoweringReducer::unreachable::<
                        ValueNumberingReducer<AssemblerOpInterfaceTurbolevEarlyLoweringReducer>,
                        EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceTurbolevEarlyLoweringReducer>>,
                        AssemblerTurbolevEarlyLoweringReducer,
                        GraphEmitter<
                            StackBottom<AssemblerTurbolevEarlyLoweringReducer, List1RequiredOptimizationReducer>,
                        >,
                        BlockOriginTrackingReducer,
                    >(rt::base_after::<AssemblerData, _, _>(Self::asm(this)));
                }
                if bound != 0 {
                    AssemblerOpInterfaceTurbolevEarlyLoweringReducer::control_flow_helper_finish_if_block(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                        &raw mut state,
                    );
                }
                bound = false as i32;
                iteration += 1;
            }
        }
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_throw_super_not_called_if_tdz_hole(
        this: *mut Self,
        node: *mut ThrowSuperNotCalledIfTdzHole,
        mut state: *const ProcessingState,
    ) -> ProcessResult {
        rt::object!(
            throwing_scope =
                GraphBuildingNodeProcessorThrowingScope::construct(this, &raw mut (*node).base.base.base.base.base)
        );
        {
            let mut state = rt::room!(ControlFlowHelperIfStateTurbolevEarlyLoweringReducer);
            let mut iteration: i32 = 0;
            let mut bound = false as i32;
            while iteration < 3 {
                if iteration == 2 {
                    AssemblerOpInterfaceTurbolevEarlyLoweringReducer::control_flow_helper_end_if(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                        &raw mut state,
                    );
                } else if iteration == 0 && {
                    bound = AssemblerOpInterfaceTurbolevEarlyLoweringReducer::control_flow_helper_bind_if(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                        ConditionWithHint::new(
                            AssemblerOpInterfaceTurbolevEarlyLoweringReducer::root_equal(
                                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                V::<Object>::from_op_index(Self::map_input(
                                    this,
                                    ThrowSuperNotCalledIfTdzHole::value_input(node),
                                    true,
                                )),
                                RootIndex::TdzHoleValue,
                                (*this).isolate,
                            ),
                            BranchHint::False,
                        ),
                        &raw mut state,
                    ) as i32;
                    bound
                } != 0
                {
                    let _maybe_frame_state = Self::build_frame_state_lazy_deopt_info(
                        this,
                        NodeBase::lazy_deopt_info_mut(&raw mut (*node).base.base.base.base.base),
                    );
                    if !_maybe_frame_state.base.has_value() {
                        return ProcessResult::Abort;
                    }
                    let frame_state = _maybe_frame_state.value();
                    AssemblerOpInterfaceTurbolevEarlyLoweringReducer::call_runtime_lazy_frame_state_no_arguments::<
                        Any,
                        { ThrowSuperNotCalled::FUNCTION as i32 },
                        (),
                        ThrowSuperNotCalled,
                        (),
                    >(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                        OptionalV::<LazyFrameState>::from_v(frame_state),
                        V::<Context>::from_v::<NativeContext>(Self::native_context(this)),
                        &NoArguments { _empty: 0 },
                        Self::should_lazy_deopt_on_throw(this, &raw mut (*node).base.base.base.base.base),
                    );
                    // TODO(dmercadier): use runtime_abort here instead of Unreachable.
                    // However, before doing so, runtime_abort should be changed so that 1)
                    // it's a block terminator and 2) it doesn't call the runtime when
                    // v8_flags.trap_on_abort is true.
                    AssemblerOpInterfaceTurbolevEarlyLoweringReducer::unreachable::<
                        ValueNumberingReducer<AssemblerOpInterfaceTurbolevEarlyLoweringReducer>,
                        EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceTurbolevEarlyLoweringReducer>>,
                        AssemblerTurbolevEarlyLoweringReducer,
                        GraphEmitter<
                            StackBottom<AssemblerTurbolevEarlyLoweringReducer, List1RequiredOptimizationReducer>,
                        >,
                        BlockOriginTrackingReducer,
                    >(rt::base_after::<AssemblerData, _, _>(Self::asm(this)));
                }
                if bound != 0 {
                    AssemblerOpInterfaceTurbolevEarlyLoweringReducer::control_flow_helper_finish_if_block(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                        &raw mut state,
                    );
                }
                bound = false as i32;
                iteration += 1;
            }
        }
        ProcessResult::Continue
    }
}

impl GraphBuildingNodeProcessor {
    #[inline]
    pub unsafe fn check_maps(
        this: *mut Self,
        receiver_input: V<Object>,
        frame_state: V<EagerFrameState>,
        object_map: OptionalV<Map>,
        feedback: *const FeedbackSource,
        maps: *const ZoneCompactSet<MapRef>,
        check_heap_object: bool,
        flags: CheckMapsFlags,
    ) {
        rt::object!(
            Label<LabelBase_2<false>>,
            done = Label::<LabelBase_2<false>>::construct::<Self, AssemblerTurbolevEarlyLoweringReducer>(
                this,
                LabelBaseLikelyness::Unknown,
                SourceLocation::current_if_debug()
            )
        );
        if check_heap_object {
            let is_smi = AssemblerOpInterfaceTurbolevEarlyLoweringReducer::is_smi(
                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                receiver_input,
            )
            .base;
            if any_map_is_heap_number(maps) {
                // Smis count as matching the HeapNumber map, so we're done.
                AssemblerOpInterfaceTurbolevEarlyLoweringReducer::control_flow_helper_goto_if::<
                    LabelBase_2<false>,
                    tuple_0,
                    tuple_0,
                    tuple_0,
                    (),
                    (),
                >(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    ConditionWithHint::new_op_index(is_smi, BranchHint::None),
                    done,
                    rt::zeroed!(tuple_0),
                );
            } else {
                AssemblerOpInterfaceTurbolevEarlyLoweringReducer::deoptimize_if_deoptimize_reason::<(), ()>(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    V::<Word32>::from_op_index(is_smi),
                    frame_state,
                    DeoptimizeReason::WrongMap,
                    feedback,
                );
            }
        }
        AssemblerOpInterfaceTurbolevEarlyLoweringReducer::check_maps::<
            ValueNumberingReducer<AssemblerOpInterfaceTurbolevEarlyLoweringReducer>,
            EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceTurbolevEarlyLoweringReducer>>,
            AssemblerTurbolevEarlyLoweringReducer,
            GraphEmitter<StackBottom<AssemblerTurbolevEarlyLoweringReducer, List1RequiredOptimizationReducer>>,
            ReducerBase<
                GraphEmitter<StackBottom<AssemblerTurbolevEarlyLoweringReducer, List1RequiredOptimizationReducer>>,
            >,
            BlockOriginTrackingReducer,
        >(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            V::<HeapObject>::cast::<Object>(receiver_input),
            frame_state,
            object_map,
            *maps,
            flags,
            *feedback,
        );
        if LabelBase_2::<false>::has_incoming_jump(done as *const LabelBase_2<false>) {
            goto_2!(this, done);
            AssemblerOpInterfaceTurbolevEarlyLoweringReducer::control_flow_helper_bind::<
                LabelBase_2<false>,
                TupleBool,
                (),
                (),
                (),
            >(
                rt::base_after::<AssemblerData, _, _>(Self::asm(this)), done, SourceLocation::current_if_debug()
            )
            .parts();
        }
    }

    #[inline]
    pub unsafe fn string_concat_helper(
        this: *mut Self,
        node: *mut StringConcat,
        left: V<String>,
        right: V<String>,
    ) -> ProcessResult {
        // When coming from Turbofan, StringConcat is always guarded by a check that
        // the length is less than String::MAX_LENGTH, which prevents StringConcat
        // from ever throwing (and as a consequence of this, it does not need a
        // Context input). This is not the case for Maglev. To mimic Turbofan's
        // behavior, we thus insert here a length check.
        // TODO(dmercadier): I'm not convinced that these checks make a lot of
        // sense, since they make the graph bigger, and throwing before the builtin
        // call to StringConcat isn't super important since throwing is not supposed
        // to be fast. We should consider just calling the builtin and letting it
        // throw. With LazyDeopOnThrow, this is currently a bit verbose to
        // implement, so we should first find a way to have this LazyDeoptOnThrow
        // without adding a member to all throwing operations (like adding
        // LazyDeoptOnThrow in FrameStateOp).
        rt::object!(throwing_scope = GraphBuildingNodeProcessorThrowingScope::construct(this, node as *mut NodeBase));
        let left_len = AssemblerOpInterfaceTurbolevEarlyLoweringReducer::string_length::<
            ValueNumberingReducer<AssemblerOpInterfaceTurbolevEarlyLoweringReducer>,
            EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceTurbolevEarlyLoweringReducer>>,
            AssemblerTurbolevEarlyLoweringReducer,
            GraphEmitter<StackBottom<AssemblerTurbolevEarlyLoweringReducer, List1RequiredOptimizationReducer>>,
            ReducerBase<
                GraphEmitter<StackBottom<AssemblerTurbolevEarlyLoweringReducer, List1RequiredOptimizationReducer>>,
            >,
            BlockOriginTrackingReducer,
        >(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), left);
        let right_len = AssemblerOpInterfaceTurbolevEarlyLoweringReducer::string_length::<
            ValueNumberingReducer<AssemblerOpInterfaceTurbolevEarlyLoweringReducer>,
            EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceTurbolevEarlyLoweringReducer>>,
            AssemblerTurbolevEarlyLoweringReducer,
            GraphEmitter<StackBottom<AssemblerTurbolevEarlyLoweringReducer, List1RequiredOptimizationReducer>>,
            ReducerBase<
                GraphEmitter<StackBottom<AssemblerTurbolevEarlyLoweringReducer, List1RequiredOptimizationReducer>>,
            >,
            BlockOriginTrackingReducer,
        >(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), right);
        let len_and_ovf = AssemblerOpInterfaceTurbolevEarlyLoweringReducer::int32_add_check_overflow_2::<
            VariableReducer<
                RequiredOptimizationReducer<
                    EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceTurbolevEarlyLoweringReducer>>,
                >,
            >,
            BlockOriginTrackingReducer,
        >(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            ConstOrV::<Word32, u32>::from_v(left_len),
            ConstOrV::<Word32, u32>::from_v(right_len),
        );
        let len = AssemblerOpInterfaceTurbolevEarlyLoweringReducer::projection::<Word32Pair, 0>(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            len_and_ovf,
        );
        let ovf = AssemblerOpInterfaceTurbolevEarlyLoweringReducer::projection::<Word32Pair, 1>(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            len_and_ovf,
        );
        rt::object!(
            Label<LabelBase_2<false>>,
            throw_invalid_length = Label::<LabelBase_2<false>>::construct::<Self, AssemblerTurbolevEarlyLoweringReducer>(
                this,
                LabelBaseLikelyness::Unknown,
                SourceLocation::current_if_debug()
            )
        );
        rt::object!(
            Label<LabelBase_2<false>>,
            done = Label::<LabelBase_2<false>>::construct::<Self, AssemblerTurbolevEarlyLoweringReducer>(
                this,
                LabelBaseLikelyness::Unknown,
                SourceLocation::current_if_debug()
            )
        );
        AssemblerOpInterfaceTurbolevEarlyLoweringReducer::control_flow_helper_goto_if::<
            LabelBase_2<false>,
            tuple_0,
            tuple_0,
            tuple_0,
            (),
            (),
        >(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            ConditionWithHint::new(ovf, BranchHint::False),
            throw_invalid_length,
            rt::zeroed!(tuple_0),
        );
        AssemblerOpInterfaceTurbolevEarlyLoweringReducer::control_flow_helper_goto_if::<
            LabelBase_2<false>,
            tuple_0,
            tuple_0,
            tuple_0,
            (),
            (),
        >(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            ConditionWithHint::new(
                AssemblerOpInterfaceTurbolevEarlyLoweringReducer::uint32_less_than_or_equal(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    ConstOrV::<Word32, u32>::from_v(len),
                    ConstOrV::<Word32, u32>::new(String::MAX_LENGTH),
                ),
                BranchHint::True,
            ),
            done,
            rt::zeroed!(tuple_0),
        );
        goto_2!(this, throw_invalid_length);
        AssemblerOpInterfaceTurbolevEarlyLoweringReducer::control_flow_helper_bind::<
            LabelBase_2<false>,
            TupleBool,
            (),
            (),
            (),
        >(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            throw_invalid_length,
            SourceLocation::current_if_debug(),
        )
        .parts();
        let _maybe_frame_state =
            Self::build_frame_state_lazy_deopt_info(this, NodeBase::lazy_deopt_info_mut(node as *mut NodeBase));
        if !_maybe_frame_state.base.has_value() {
            return ProcessResult::Abort;
        }
        let frame_state = _maybe_frame_state.value();
        AssemblerOpInterfaceTurbolevEarlyLoweringReducer::call_runtime_lazy_frame_state_no_arguments::<
            Any,
            { ThrowInvalidStringLength::FUNCTION as i32 },
            (),
            ThrowInvalidStringLength,
            (),
        >(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            OptionalV::<LazyFrameState>::from_v(frame_state),
            V::<Context>::from_v::<NativeContext>(Self::native_context(this)),
            &NoArguments { _empty: 0 },
            Self::should_lazy_deopt_on_throw(this, node as *mut NodeBase),
        );
        // We should not return from Throw.
        AssemblerOpInterfaceTurbolevEarlyLoweringReducer::unreachable::<
            ValueNumberingReducer<AssemblerOpInterfaceTurbolevEarlyLoweringReducer>,
            EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceTurbolevEarlyLoweringReducer>>,
            AssemblerTurbolevEarlyLoweringReducer,
            GraphEmitter<StackBottom<AssemblerTurbolevEarlyLoweringReducer, List1RequiredOptimizationReducer>>,
            BlockOriginTrackingReducer,
        >(rt::base_after::<AssemblerData, _, _>(Self::asm(this)));
        AssemblerOpInterfaceTurbolevEarlyLoweringReducer::control_flow_helper_bind::<
            LabelBase_2<false>,
            TupleBool,
            (),
            (),
            (),
        >(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), done, SourceLocation::current_if_debug())
        .parts();
        Self::set_map(
            this,
            node as *mut NodeBase,
            V::<Any>::from_v::<String>(AssemblerOpInterfaceTurbolevEarlyLoweringReducer::string_concat::<
                ValueNumberingReducer<AssemblerOpInterfaceTurbolevEarlyLoweringReducer>,
                EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceTurbolevEarlyLoweringReducer>>,
                AssemblerTurbolevEarlyLoweringReducer,
                GraphEmitter<StackBottom<AssemblerTurbolevEarlyLoweringReducer, List1RequiredOptimizationReducer>>,
                ReducerBase<
                    GraphEmitter<StackBottom<AssemblerTurbolevEarlyLoweringReducer, List1RequiredOptimizationReducer>>,
                >,
                BlockOriginTrackingReducer,
            >(
                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                AssemblerOpInterfaceTurbolevEarlyLoweringReducer::tag_smi::<(), (), (), (), (), ()>(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    ConstOrV::<Word32, u32>::from_v(len),
                ),
                left,
                right,
            )),
        );
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_to_string(
        this: *mut Self,
        node: *mut ToString,
        mut state: *const ProcessingState,
    ) -> ProcessResult {
        rt::object!(
            throwing_scope = GraphBuildingNodeProcessorThrowingScope::construct(
                this,
                &raw mut (*node).base.base.base.base.base.base
            )
        );
        rt::object!(
            Label<LabelBase<false, String>>,
            done = Label::<LabelBase<false, String>>::construct::<Self, AssemblerTurbolevEarlyLoweringReducer>(
                this,
                LabelBaseLikelyness::Unknown,
                SourceLocation::current_if_debug()
            )
        );
        let value = V::<Object>::from_op_index(Self::map_input(this, ToString::value_input(node), true));
        let _maybe_frame_state = Self::build_frame_state_lazy_deopt_info(
            this,
            NodeBase::lazy_deopt_info_mut(&raw mut (*node).base.base.base.base.base.base),
        );
        if !_maybe_frame_state.base.has_value() {
            return ProcessResult::Abort;
        }
        let frame_state = _maybe_frame_state.value();
        AssemblerOpInterfaceTurbolevEarlyLoweringReducer::control_flow_helper_goto_if::<
            LabelBase<false, String>,
            *const TupleV<V<String>>,
            TupleV<V<String>>,
            TupleV<V<String>>,
            (),
            List1RequiredOptimizationReducer,
        >(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            ConditionWithHint::new(
                AssemblerOpInterfaceTurbolevEarlyLoweringReducer::object_is_string(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    value,
                ),
                BranchHint::None,
            ),
            done,
            &TupleV::<V<String>>::from_u(V::<String>::cast::<Object>(value)),
        );
        {
            let mut state = rt::room!(ControlFlowHelperIfStateTurbolevEarlyLoweringReducer);
            let mut iteration: i32 = 0;
            let mut bound = false as i32;
            while iteration < 3 {
                if iteration == 2 {
                    AssemblerOpInterfaceTurbolevEarlyLoweringReducer::control_flow_helper_end_if(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                        &raw mut state,
                    );
                } else if iteration == 0 && {
                    bound = AssemblerOpInterfaceTurbolevEarlyLoweringReducer::control_flow_helper_bind_if_not(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                        ConditionWithHint::new(
                            AssemblerOpInterfaceTurbolevEarlyLoweringReducer::is_smi(
                                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                value,
                            ),
                            BranchHint::None,
                        ),
                        &raw mut state,
                    ) as i32;
                    bound
                } != 0
                {
                    if matches!(ToString::mode(node), ConversionMode::ConvertSymbol) {
                        let map = AssemblerOpInterfaceTurbolevEarlyLoweringReducer::load_map_field(
                            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                            value,
                            SharedFlag::new(false),
                        );
                        let instance_type = AssemblerOpInterfaceTurbolevEarlyLoweringReducer::load_instance_type_field(
                            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                            map,
                        );
                        {
                            let mut state = rt::room!(ControlFlowHelperIfStateTurbolevEarlyLoweringReducer);
                            let mut iteration: i32 = 0;
                            let mut bound = false as i32;
                            while iteration < 3 {
                                if iteration == 2 {
                                    AssemblerOpInterfaceTurbolevEarlyLoweringReducer::control_flow_helper_end_if(
                                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                        &raw mut state,
                                    );
                                } else if iteration == 0 && {
                                    bound =
                                        AssemblerOpInterfaceTurbolevEarlyLoweringReducer::control_flow_helper_bind_if(
                                            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                            ConditionWithHint::new(
                                                AssemblerOpInterfaceTurbolevEarlyLoweringReducer::word32_equal(
                                                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                                    ConstOrV::<Word32, u32>::from_v(instance_type),
                                                    ConstOrV::<Word32, u32>::new(instance_types::SYMBOL_TYPE as u32),
                                                ),
                                                BranchHint::None,
                                            ),
                                            &raw mut state,
                                        ) as i32;
                                    bound
                                } != 0
                                {
                                    AssemblerOpInterfaceTurbolevEarlyLoweringReducer::control_flow_helper_goto::<LabelBase<false, String>, *const TupleV<V<String>>, TupleV<V<String>>, TupleV<V<String>>, (), List1RequiredOptimizationReducer>(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), done, &TupleV::<V<String>>::from_u(AssemblerOpInterfaceTurbolevEarlyLoweringReducer::call_runtime_lazy_frame_state::<SymbolDescriptiveStringArguments, String, { SymbolDescriptiveString::FUNCTION as i32 }, SymbolDescriptiveString>(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), OptionalV::<LazyFrameState>::from_v(frame_state), V::<Context>::from_op_index(Self::map_input(this, ToString::context_input(node), true)), &SymbolDescriptiveStringArguments { symbol: V::<Symbol>::cast::<Object>(value) }, Self::should_lazy_deopt_on_throw(this, &raw mut (*node).base.base.base.base.base.base))));
                                }
                                if bound != 0 {
                                    AssemblerOpInterfaceTurbolevEarlyLoweringReducer::control_flow_helper_finish_if_block(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), &raw mut state);
                                }
                                bound = false as i32;
                                iteration += 1;
                            }
                        }
                    }
                }
                if bound != 0 {
                    AssemblerOpInterfaceTurbolevEarlyLoweringReducer::control_flow_helper_finish_if_block(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                        &raw mut state,
                    );
                }
                bound = false as i32;
                iteration += 1;
            }
        }
        AssemblerOpInterfaceTurbolevEarlyLoweringReducer::control_flow_helper_goto::<
            LabelBase<false, String>,
            *const TupleV<V<String>>,
            TupleV<V<String>>,
            TupleV<V<String>>,
            (),
            List1RequiredOptimizationReducer,
        >(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            done,
            &TupleV::<V<String>>::from_u(
                AssemblerOpInterfaceTurbolevEarlyLoweringReducer::call_builtin_lazy_frame_state_context_to_string(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    OptionalV::<LazyFrameState>::from_v(frame_state),
                    V::<Context>::from_op_index(Self::map_input(this, ToString::context_input(node), true)),
                    &ToStringArguments { o: value },
                    Self::should_lazy_deopt_on_throw(this, &raw mut (*node).base.base.base.base.base.base),
                ),
            ),
        );
        let result = AssemblerOpInterfaceTurbolevEarlyLoweringReducer::control_flow_helper_bind::<
            LabelBase<false, String>,
            TupleBoolV<V<String>>,
            List1RequiredOptimizationReducer,
            (),
            (),
        >(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)), done, SourceLocation::current_if_debug()
        )
        .parts()
        .1;
        Self::set_map(this, &raw mut (*node).base.base.base.base.base.base, V::<Any>::from_v::<String>(result));
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_load_context_slot(
        this: *mut Self,
        node: *mut LoadContextSlot,
        mut state: *const ProcessingState,
    ) -> ProcessResult {
        let script_context =
            V::<Context>::cast_op_index(Self::map_input(this, LoadContextSlot::context_input(node), true));
        let value = AssemblerOpInterfaceTurbolevEarlyLoweringReducer::load_tagged_field::<Object>(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            V::<Object>::from_v::<Context>(script_context),
            LoadContextSlot::offset(node),
        );
        rt::object!(ScopedVar<Object, AssemblerTurbolevEarlyLoweringReducer>, result = ScopedVar::<Object, AssemblerTurbolevEarlyLoweringReducer>::construct::<Self, V<Object>, RequiredOptimizationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceTurbolevEarlyLoweringReducer>>>, List1RequiredOptimizationReducer>(this, value));
        {
            let mut state = rt::room!(ControlFlowHelperIfStateTurbolevEarlyLoweringReducer);
            let mut iteration: i32 = 0;
            let mut bound = false as i32;
            while iteration < 3 {
                if iteration == 2 {
                    AssemblerOpInterfaceTurbolevEarlyLoweringReducer::control_flow_helper_end_if(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                        &raw mut state,
                    );
                } else if iteration == 0 && {
                    bound = AssemblerOpInterfaceTurbolevEarlyLoweringReducer::control_flow_helper_bind_if_not(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                        ConditionWithHint::new(
                            AssemblerOpInterfaceTurbolevEarlyLoweringReducer::is_smi(
                                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                value,
                            ),
                            BranchHint::None,
                        ),
                        &raw mut state,
                    ) as i32;
                    bound
                } != 0
                {
                    let value_map = AssemblerOpInterfaceTurbolevEarlyLoweringReducer::load_map_field(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                        value,
                        SharedFlag::new(false),
                    );
                    {
                        let mut state = rt::room!(ControlFlowHelperIfStateTurbolevEarlyLoweringReducer);
                        let mut iteration: i32 = 0;
                        let mut bound = false as i32;
                        while iteration < 3 {
                            if iteration == 2 {
                                AssemblerOpInterfaceTurbolevEarlyLoweringReducer::control_flow_helper_end_if(
                                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                    &raw mut state,
                                );
                            } else if iteration == 0 && {
                                bound = AssemblerOpInterfaceTurbolevEarlyLoweringReducer::control_flow_helper_bind_if(
                                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                    ConditionWithHint::new(
                                        AssemblerOpInterfaceTurbolevEarlyLoweringReducer::tagged_equal(
                                            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                            V::<MaybeObject>::from_v::<Map>(value_map),
                                            V::<MaybeObject>::from_v::<Map>(
                                                AssemblerOpInterfaceTurbolevEarlyLoweringReducer::heap_constant::<
                                                    Map,
                                                    ValueNumberingReducer<
                                                        AssemblerOpInterfaceTurbolevEarlyLoweringReducer,
                                                    >,
                                                    EmitProjectionReducer<
                                                        ValueNumberingReducer<
                                                            AssemblerOpInterfaceTurbolevEarlyLoweringReducer,
                                                        >,
                                                    >,
                                                    BlockOriginTrackingReducer,
                                                    AssemblerTurbolevEarlyLoweringReducer,
                                                >(
                                                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                                    FactoryBase::<LocalFactory>::context_cell_map::<LocalIsolate>(
                                                        (*this).local_factory as *mut FactoryBase<LocalFactory>,
                                                    ),
                                                ),
                                            ),
                                        ),
                                        BranchHint::False,
                                    ),
                                    &raw mut state,
                                ) as i32;
                                bound
                            } != 0
                            {
                                let slot = V::<ContextCell>::cast::<Object>(value);
                                let slot_state = AssemblerOpInterfaceTurbolevEarlyLoweringReducer::load_field::<
                                    Word32,
                                    (),
                                    (),
                                    (),
                                    (),
                                    (),
                                    (),
                                >(
                                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                    V::<Object>::from_v::<ContextCell>(slot),
                                    &AccessBuilder::for_context_cell_state(),
                                );
                                const { assert!(ContextCellState::Const as i32 == 0) };
                                const { assert!(ContextCellState::Smi as i32 == 1) };
                                {
                                    let mut state = rt::room!(ControlFlowHelperIfStateTurbolevEarlyLoweringReducer);
                                    let mut iteration: i32 = 0;
                                    let mut bound = false as i32;
                                    while iteration < 3 {
                                        if iteration == 2 {
                                            AssemblerOpInterfaceTurbolevEarlyLoweringReducer::control_flow_helper_end_if(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), &raw mut state);
                                        } else if iteration == 0
                                            && {
                                                bound = AssemblerOpInterfaceTurbolevEarlyLoweringReducer::control_flow_helper_bind_if(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConditionWithHint::new(AssemblerOpInterfaceTurbolevEarlyLoweringReducer::int32_less_than_or_equal(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Word32, u32>::from_v(slot_state), ConstOrV::<Word32, u32>::new(ContextCellState::Smi as u32)), BranchHint::None), &raw mut state) as i32;
                                                bound
                                            } != 0
                                        {
                                            Var::<Object, AssemblerTurbolevEarlyLoweringReducer>::assign::<
                                                V<Object>,
                                                RequiredOptimizationReducer<
                                                    EmitProjectionReducer<
                                                        ValueNumberingReducer<
                                                            AssemblerOpInterfaceTurbolevEarlyLoweringReducer,
                                                        >,
                                                    >,
                                                >,
                                                List1RequiredOptimizationReducer,
                                            >(
                                                result as *mut Var<Object, AssemblerTurbolevEarlyLoweringReducer>,
                                                AssemblerOpInterfaceTurbolevEarlyLoweringReducer::load_field::<
                                                    Object,
                                                    (),
                                                    (),
                                                    (),
                                                    (),
                                                    (),
                                                    (),
                                                >(
                                                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                                    V::<Object>::from_v::<ContextCell>(slot),
                                                    &AccessBuilder::for_context_cell_tagged_value(),
                                                ),
                                            );
                                        } else if iteration == 1
                                            && {
                                                bound = AssemblerOpInterfaceTurbolevEarlyLoweringReducer::control_flow_helper_bind_else(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), &raw mut state) as i32;
                                                bound
                                            } != 0
                                        {
                                            {
                                                let mut state =
                                                    rt::room!(ControlFlowHelperIfStateTurbolevEarlyLoweringReducer);
                                                let mut iteration: i32 = 0;
                                                let mut bound = false as i32;
                                                while iteration < 3 {
                                                    if iteration == 2 {
                                                        AssemblerOpInterfaceTurbolevEarlyLoweringReducer::control_flow_helper_end_if(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), &raw mut state);
                                                    } else if iteration == 0
                                                        && {
                                                            bound = AssemblerOpInterfaceTurbolevEarlyLoweringReducer::control_flow_helper_bind_if(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConditionWithHint::new(AssemblerOpInterfaceTurbolevEarlyLoweringReducer::word32_equal(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Word32, u32>::from_v(slot_state), ConstOrV::<Word32, u32>::new(ContextCellState::Int32 as u32)), BranchHint::None), &raw mut state) as i32;
                                                            bound
                                                        } != 0
                                                    {
                                                        Var::<Object, AssemblerTurbolevEarlyLoweringReducer>::assign::<V<Object>, RequiredOptimizationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceTurbolevEarlyLoweringReducer>>>, List1RequiredOptimizationReducer>(result as *mut Var<Object, AssemblerTurbolevEarlyLoweringReducer>, V::<Object>::from_v::<Number>(V::<Number>::cast::<JSPrimitive>(AssemblerOpInterfaceTurbolevEarlyLoweringReducer::convert_untagged_to_js_primitive::<ValueNumberingReducer<AssemblerOpInterfaceTurbolevEarlyLoweringReducer>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceTurbolevEarlyLoweringReducer>>, AssemblerTurbolevEarlyLoweringReducer, GraphEmitter<StackBottom<AssemblerTurbolevEarlyLoweringReducer, List1RequiredOptimizationReducer>>, ReducerBase<GraphEmitter<StackBottom<AssemblerTurbolevEarlyLoweringReducer, List1RequiredOptimizationReducer>>>, BlockOriginTrackingReducer>(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), V::<Untagged>::from_v::<Word32>(AssemblerOpInterfaceTurbolevEarlyLoweringReducer::load_field::<Word32, (), (), (), (), (), ()>(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), V::<Object>::from_v::<ContextCell>(slot), &AccessBuilder::for_context_cell_int32_value())), ConvertUntaggedToJSPrimitiveOpJSPrimitiveKind::Number, RegisterRepresentation::word32(), ConvertUntaggedToJSPrimitiveOpInputInterpretation::Signed, CheckForMinusZeroMode::DontCheckForMinusZero))));
                                                    } else if iteration == 1
                                                        && {
                                                            bound = AssemblerOpInterfaceTurbolevEarlyLoweringReducer::control_flow_helper_bind_else(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), &raw mut state) as i32;
                                                            bound
                                                        } != 0
                                                    {
                                                        Var::<Object, AssemblerTurbolevEarlyLoweringReducer>::assign::<V<Object>, RequiredOptimizationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceTurbolevEarlyLoweringReducer>>>, List1RequiredOptimizationReducer>(result as *mut Var<Object, AssemblerTurbolevEarlyLoweringReducer>, V::<Object>::from_v::<HeapNumber>(AssemblerOpInterfaceTurbolevEarlyLoweringReducer::allocate_heap_number_with_value(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), AssemblerOpInterfaceTurbolevEarlyLoweringReducer::load_field::<Float64, (), (), (), (), (), ()>(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), V::<Object>::from_v::<ContextCell>(slot), &AccessBuilder::for_context_cell_float64_value()), Isolate::factory((*this).isolate))));
                                                    }
                                                    if bound != 0 {
                                                        AssemblerOpInterfaceTurbolevEarlyLoweringReducer::control_flow_helper_finish_if_block(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), &raw mut state);
                                                    }
                                                    bound = false as i32;
                                                    iteration += 1;
                                                }
                                            }
                                        }
                                        if bound != 0 {
                                            AssemblerOpInterfaceTurbolevEarlyLoweringReducer::control_flow_helper_finish_if_block(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), &raw mut state);
                                        }
                                        bound = false as i32;
                                        iteration += 1;
                                    }
                                }
                            }
                            if bound != 0 {
                                AssemblerOpInterfaceTurbolevEarlyLoweringReducer::control_flow_helper_finish_if_block(
                                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                    &raw mut state,
                                );
                            }
                            bound = false as i32;
                            iteration += 1;
                        }
                    }
                }
                if bound != 0 {
                    AssemblerOpInterfaceTurbolevEarlyLoweringReducer::control_flow_helper_finish_if_block(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                        &raw mut state,
                    );
                }
                bound = false as i32;
                iteration += 1;
            }
        }
        Self::set_map(
            this,
            &raw mut (*node).base.base,
            Var::<Object, AssemblerTurbolevEarlyLoweringReducer>::to_any_v::<
                RequiredOptimizationReducer<
                    EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceTurbolevEarlyLoweringReducer>>,
                >,
            >(result as *const Var<Object, AssemblerTurbolevEarlyLoweringReducer>),
        );
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_store_tagged_field_no_write_barrier(
        this: *mut Self,
        node: *mut StoreTaggedFieldNoWriteBarrier,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let mem_repr =
            Self::tagged_memory_representation_input(this, StoreTaggedFieldNoWriteBarrier::value_input(node));
        AssemblerOpInterfaceTurbolevEarlyLoweringReducer::store_i32::<
            VariableReducer<
                RequiredOptimizationReducer<
                    EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceTurbolevEarlyLoweringReducer>>,
                >,
            >,
            (),
            ValueNumberingReducer<AssemblerOpInterfaceTurbolevEarlyLoweringReducer>,
            AssemblerTurbolevEarlyLoweringReducer,
            GraphEmitter<StackBottom<AssemblerTurbolevEarlyLoweringReducer, List1RequiredOptimizationReducer>>,
            ReducerBase<
                GraphEmitter<StackBottom<AssemblerTurbolevEarlyLoweringReducer, List1RequiredOptimizationReducer>>,
            >,
            BlockOriginTrackingReducer,
        >(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            Self::map_input(this, StoreTaggedFieldNoWriteBarrier::object_input(node), true),
            Self::map_input(this, StoreTaggedFieldNoWriteBarrier::value_input(node), true),
            LoadOpKind::tagged_base(),
            mem_repr,
            Self::elided_write_barrier_kind(this, StoreTaggedFieldNoWriteBarrier::value_input(node)),
            StoreTaggedFieldNoWriteBarrier::offset(node),
            StoreTaggedFieldNoWriteBarrier::initializing_or_transitioning(node),
            TRUSTED_POINTER_NULL_TAG,
        );
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_store_tagged_field_with_write_barrier(
        this: *mut Self,
        node: *mut StoreTaggedFieldWithWriteBarrier,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let mem_repr =
            Self::tagged_memory_representation_input(this, StoreTaggedFieldWithWriteBarrier::value_input(node));
        AssemblerOpInterfaceTurbolevEarlyLoweringReducer::store_i32::<
            VariableReducer<
                RequiredOptimizationReducer<
                    EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceTurbolevEarlyLoweringReducer>>,
                >,
            >,
            (),
            ValueNumberingReducer<AssemblerOpInterfaceTurbolevEarlyLoweringReducer>,
            AssemblerTurbolevEarlyLoweringReducer,
            GraphEmitter<StackBottom<AssemblerTurbolevEarlyLoweringReducer, List1RequiredOptimizationReducer>>,
            ReducerBase<
                GraphEmitter<StackBottom<AssemblerTurbolevEarlyLoweringReducer, List1RequiredOptimizationReducer>>,
            >,
            BlockOriginTrackingReducer,
        >(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            Self::map_input(this, StoreTaggedFieldWithWriteBarrier::object_input(node), true),
            Self::map_input(this, StoreTaggedFieldWithWriteBarrier::value_input(node), true),
            LoadOpKind::tagged_base(),
            mem_repr,
            Self::write_barrier_kind_for(this, StoreTaggedFieldWithWriteBarrier::value_input(node), mem_repr),
            StoreTaggedFieldWithWriteBarrier::offset(node),
            StoreTaggedFieldWithWriteBarrier::initializing_or_transitioning(node),
            TRUSTED_POINTER_NULL_TAG,
        );
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_store_context_slot_with_write_barrier(
        this: *mut Self,
        node: *mut StoreContextSlotWithWriteBarrier,
        mut state: *const ProcessingState,
    ) -> ProcessResult {
        let context = V::<Context>::cast_op_index(Self::map_input(
            this,
            StoreContextSlotWithWriteBarrier::context_input(node),
            true,
        ));
        let new_value = V::<Object>::from_op_index(Self::map_input(
            this,
            StoreContextSlotWithWriteBarrier::new_value_input(node),
            true,
        ));
        let old_value = AssemblerOpInterfaceTurbolevEarlyLoweringReducer::load_tagged_field::<Object>(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            V::<Object>::from_v::<Context>(context),
            StoreContextSlotWithWriteBarrier::offset(node),
        );
        {
            let mut state = rt::room!(ControlFlowHelperIfStateTurbolevEarlyLoweringReducer);
            let mut iteration: i32 = 0;
            let mut bound = false as i32;
            while iteration < 3 {
                if iteration == 2 {
                    AssemblerOpInterfaceTurbolevEarlyLoweringReducer::control_flow_helper_end_if(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                        &raw mut state,
                    );
                } else if iteration == 0 && {
                    bound = AssemblerOpInterfaceTurbolevEarlyLoweringReducer::control_flow_helper_bind_if(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                        ConditionWithHint::new(
                            AssemblerOpInterfaceTurbolevEarlyLoweringReducer::is_smi(
                                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                old_value,
                            ),
                            BranchHint::None,
                        ),
                        &raw mut state,
                    ) as i32;
                    bound
                } != 0
                {
                    AssemblerOpInterfaceTurbolevEarlyLoweringReducer::store_i32::<
                        VariableReducer<
                            RequiredOptimizationReducer<
                                EmitProjectionReducer<
                                    ValueNumberingReducer<AssemblerOpInterfaceTurbolevEarlyLoweringReducer>,
                                >,
                            >,
                        >,
                        (),
                        ValueNumberingReducer<AssemblerOpInterfaceTurbolevEarlyLoweringReducer>,
                        AssemblerTurbolevEarlyLoweringReducer,
                        GraphEmitter<
                            StackBottom<AssemblerTurbolevEarlyLoweringReducer, List1RequiredOptimizationReducer>,
                        >,
                        ReducerBase<
                            GraphEmitter<
                                StackBottom<AssemblerTurbolevEarlyLoweringReducer, List1RequiredOptimizationReducer>,
                            >,
                        >,
                        BlockOriginTrackingReducer,
                    >(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                        context.base,
                        new_value.base,
                        LoadOpKind::tagged_base(),
                        MemoryRepresentation::any_tagged(),
                        WriteBarrierKind::FullWriteBarrier,
                        StoreContextSlotWithWriteBarrier::offset(node),
                        false,
                        TRUSTED_POINTER_NULL_TAG,
                    );
                } else if iteration == 1 && {
                    bound = AssemblerOpInterfaceTurbolevEarlyLoweringReducer::control_flow_helper_bind_else(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                        &raw mut state,
                    ) as i32;
                    bound
                } != 0
                {
                    let value_map = AssemblerOpInterfaceTurbolevEarlyLoweringReducer::load_map_field(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                        old_value,
                        SharedFlag::new(false),
                    );
                    {
                        let mut state = rt::room!(ControlFlowHelperIfStateTurbolevEarlyLoweringReducer);
                        let mut iteration: i32 = 0;
                        let mut bound = false as i32;
                        while iteration < 3 {
                            if iteration == 2 {
                                AssemblerOpInterfaceTurbolevEarlyLoweringReducer::control_flow_helper_end_if(
                                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                    &raw mut state,
                                );
                            } else if iteration == 0 && {
                                bound = AssemblerOpInterfaceTurbolevEarlyLoweringReducer::control_flow_helper_bind_if(
                                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                    ConditionWithHint::new(
                                        AssemblerOpInterfaceTurbolevEarlyLoweringReducer::tagged_equal(
                                            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                            V::<MaybeObject>::from_v::<Map>(value_map),
                                            V::<MaybeObject>::from_v::<Map>(
                                                AssemblerOpInterfaceTurbolevEarlyLoweringReducer::heap_constant::<
                                                    Map,
                                                    ValueNumberingReducer<
                                                        AssemblerOpInterfaceTurbolevEarlyLoweringReducer,
                                                    >,
                                                    EmitProjectionReducer<
                                                        ValueNumberingReducer<
                                                            AssemblerOpInterfaceTurbolevEarlyLoweringReducer,
                                                        >,
                                                    >,
                                                    BlockOriginTrackingReducer,
                                                    AssemblerTurbolevEarlyLoweringReducer,
                                                >(
                                                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                                    FactoryBase::<LocalFactory>::context_cell_map::<LocalIsolate>(
                                                        (*this).local_factory as *mut FactoryBase<LocalFactory>,
                                                    ),
                                                ),
                                            ),
                                        ),
                                        BranchHint::False,
                                    ),
                                    &raw mut state,
                                ) as i32;
                                bound
                            } != 0
                            {
                                let _maybe_frame_state = Self::build_frame_state_lazy_deopt_info(
                                    this,
                                    NodeBase::lazy_deopt_info_mut(&raw mut (*node).base.base.base.base.base),
                                );
                                if !_maybe_frame_state.base.has_value() {
                                    return ProcessResult::Abort;
                                }
                                let frame_state = _maybe_frame_state.value();
                                AssemblerOpInterfaceTurbolevEarlyLoweringReducer::call_builtin_lazy_frame_state(
                                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                    OptionalV::<LazyFrameState>::from_v(frame_state),
                                    &DetachContextCellArguments {
                                        the_context: context,
                                        new_value,
                                        i: AssemblerOpInterfaceTurbolevEarlyLoweringReducer::word_ptr_constant::<
                                            (),
                                            (),
                                            (),
                                            (),
                                        >(
                                            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                            StoreContextSlotWithWriteBarrier::index(node) as usize,
                                        ),
                                    },
                                    LazyDeoptOnThrow::new(false),
                                );
                            } else if iteration == 1 && {
                                bound = AssemblerOpInterfaceTurbolevEarlyLoweringReducer::control_flow_helper_bind_else(
                                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                    &raw mut state,
                                ) as i32;
                                bound
                            } != 0
                            {
                                AssemblerOpInterfaceTurbolevEarlyLoweringReducer::store_i32::<
                                    VariableReducer<
                                        RequiredOptimizationReducer<
                                            EmitProjectionReducer<
                                                ValueNumberingReducer<AssemblerOpInterfaceTurbolevEarlyLoweringReducer>,
                                            >,
                                        >,
                                    >,
                                    (),
                                    ValueNumberingReducer<AssemblerOpInterfaceTurbolevEarlyLoweringReducer>,
                                    AssemblerTurbolevEarlyLoweringReducer,
                                    GraphEmitter<
                                        StackBottom<
                                            AssemblerTurbolevEarlyLoweringReducer,
                                            List1RequiredOptimizationReducer,
                                        >,
                                    >,
                                    ReducerBase<
                                        GraphEmitter<
                                            StackBottom<
                                                AssemblerTurbolevEarlyLoweringReducer,
                                                List1RequiredOptimizationReducer,
                                            >,
                                        >,
                                    >,
                                    BlockOriginTrackingReducer,
                                >(
                                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                    context.base,
                                    new_value.base,
                                    LoadOpKind::tagged_base(),
                                    MemoryRepresentation::any_tagged(),
                                    WriteBarrierKind::FullWriteBarrier,
                                    StoreContextSlotWithWriteBarrier::offset(node),
                                    false,
                                    TRUSTED_POINTER_NULL_TAG,
                                );
                            }
                            if bound != 0 {
                                AssemblerOpInterfaceTurbolevEarlyLoweringReducer::control_flow_helper_finish_if_block(
                                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                    &raw mut state,
                                );
                            }
                            bound = false as i32;
                            iteration += 1;
                        }
                    }
                }
                if bound != 0 {
                    AssemblerOpInterfaceTurbolevEarlyLoweringReducer::control_flow_helper_finish_if_block(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                        &raw mut state,
                    );
                }
                bound = false as i32;
                iteration += 1;
            }
        }
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_store_smi_context_cell(
        this: *mut Self,
        node: *mut StoreSmiContextCell,
        state: *const ProcessingState,
    ) -> ProcessResult {
        AssemblerOpInterfaceTurbolevEarlyLoweringReducer::store_i32::<
            VariableReducer<
                RequiredOptimizationReducer<
                    EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceTurbolevEarlyLoweringReducer>>,
                >,
            >,
            (),
            ValueNumberingReducer<AssemblerOpInterfaceTurbolevEarlyLoweringReducer>,
            AssemblerTurbolevEarlyLoweringReducer,
            GraphEmitter<StackBottom<AssemblerTurbolevEarlyLoweringReducer, List1RequiredOptimizationReducer>>,
            ReducerBase<
                GraphEmitter<StackBottom<AssemblerTurbolevEarlyLoweringReducer, List1RequiredOptimizationReducer>>,
            >,
            BlockOriginTrackingReducer,
        >(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            Self::map_input(this, StoreSmiContextCell::cell_input(node), true),
            Self::map_input(this, StoreSmiContextCell::value_input(node), true),
            LoadOpKind::tagged_base(),
            MemoryRepresentation::tagged_signed(),
            Self::elided_write_barrier_kind(this, StoreSmiContextCell::value_input(node)),
            StoreSmiContextCell::offset(node),
            false,
            TRUSTED_POINTER_NULL_TAG,
        );
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_store_int32_context_cell(
        this: *mut Self,
        node: *mut StoreInt32ContextCell,
        state: *const ProcessingState,
    ) -> ProcessResult {
        AssemblerOpInterfaceTurbolevEarlyLoweringReducer::store_i32::<
            VariableReducer<
                RequiredOptimizationReducer<
                    EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceTurbolevEarlyLoweringReducer>>,
                >,
            >,
            (),
            ValueNumberingReducer<AssemblerOpInterfaceTurbolevEarlyLoweringReducer>,
            AssemblerTurbolevEarlyLoweringReducer,
            GraphEmitter<StackBottom<AssemblerTurbolevEarlyLoweringReducer, List1RequiredOptimizationReducer>>,
            ReducerBase<
                GraphEmitter<StackBottom<AssemblerTurbolevEarlyLoweringReducer, List1RequiredOptimizationReducer>>,
            >,
            BlockOriginTrackingReducer,
        >(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            Self::map_input(this, StoreInt32ContextCell::cell_input(node), true),
            Self::map_input(this, StoreInt32ContextCell::value_input(node), true),
            LoadOpKind::tagged_base(),
            MemoryRepresentation::int32(),
            WriteBarrierKind::NoWriteBarrier,
            StoreInt32ContextCell::offset(node),
            false,
            TRUSTED_POINTER_NULL_TAG,
        );
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_store_float64_context_cell(
        this: *mut Self,
        node: *mut StoreFloat64ContextCell,
        state: *const ProcessingState,
    ) -> ProcessResult {
        AssemblerOpInterfaceTurbolevEarlyLoweringReducer::store_i32::<
            VariableReducer<
                RequiredOptimizationReducer<
                    EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceTurbolevEarlyLoweringReducer>>,
                >,
            >,
            (),
            ValueNumberingReducer<AssemblerOpInterfaceTurbolevEarlyLoweringReducer>,
            AssemblerTurbolevEarlyLoweringReducer,
            GraphEmitter<StackBottom<AssemblerTurbolevEarlyLoweringReducer, List1RequiredOptimizationReducer>>,
            ReducerBase<
                GraphEmitter<StackBottom<AssemblerTurbolevEarlyLoweringReducer, List1RequiredOptimizationReducer>>,
            >,
            BlockOriginTrackingReducer,
        >(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            Self::map_input(this, StoreFloat64ContextCell::cell_input(node), true),
            Self::map_input(this, StoreFloat64ContextCell::value_input(node), true),
            LoadOpKind::tagged_base(),
            MemoryRepresentation::float64(),
            WriteBarrierKind::NoWriteBarrier,
            StoreFloat64ContextCell::offset(node),
            false,
            TRUSTED_POINTER_NULL_TAG,
        );
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_store_trusted_pointer_field_with_write_barrier(
        this: *mut Self,
        node: *mut StoreTrustedPointerFieldWithWriteBarrier,
        state: *const ProcessingState,
    ) -> ProcessResult {
        AssemblerOpInterfaceTurbolevEarlyLoweringReducer::store_i32::<
            VariableReducer<
                RequiredOptimizationReducer<
                    EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceTurbolevEarlyLoweringReducer>>,
                >,
            >,
            (),
            ValueNumberingReducer<AssemblerOpInterfaceTurbolevEarlyLoweringReducer>,
            AssemblerTurbolevEarlyLoweringReducer,
            GraphEmitter<StackBottom<AssemblerTurbolevEarlyLoweringReducer, List1RequiredOptimizationReducer>>,
            ReducerBase<
                GraphEmitter<StackBottom<AssemblerTurbolevEarlyLoweringReducer, List1RequiredOptimizationReducer>>,
            >,
            BlockOriginTrackingReducer,
        >(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            Self::map_input(this, StoreTrustedPointerFieldWithWriteBarrier::object_input(node), true),
            Self::map_input(this, StoreTrustedPointerFieldWithWriteBarrier::value_input(node), true),
            LoadOpKind::tagged_base(),
            MemoryRepresentation::trusted_pointer(),
            WriteBarrierKind::TrustedPointerWriteBarrier,
            StoreTrustedPointerFieldWithWriteBarrier::offset(node),
            StoreTrustedPointerFieldWithWriteBarrier::initializing_or_transitioning(node),
            StoreTrustedPointerFieldWithWriteBarrier::tag(node),
        );
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_store_fixed_array_element_no_write_barrier(
        this: *mut Self,
        node: *mut StoreFixedArrayElementNoWriteBarrier,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let mem_repr =
            Self::tagged_memory_representation_input(this, StoreFixedArrayElementNoWriteBarrier::value_input(node));
        AssemblerOpInterfaceTurbolevEarlyLoweringReducer::store_optional_op_index::<
            VariableReducer<
                RequiredOptimizationReducer<
                    EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceTurbolevEarlyLoweringReducer>>,
                >,
            >,
            (),
            ValueNumberingReducer<AssemblerOpInterfaceTurbolevEarlyLoweringReducer>,
            AssemblerTurbolevEarlyLoweringReducer,
            GraphEmitter<StackBottom<AssemblerTurbolevEarlyLoweringReducer, List1RequiredOptimizationReducer>>,
            ReducerBase<
                GraphEmitter<StackBottom<AssemblerTurbolevEarlyLoweringReducer, List1RequiredOptimizationReducer>>,
            >,
            BlockOriginTrackingReducer,
        >(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            Self::map_input(this, StoreFixedArrayElementNoWriteBarrier::elements_input(node), true),
            OptionalOpIndex::from_op_index(
                AssemblerOpInterfaceTurbolevEarlyLoweringReducer::change_int32_to_int_ptr(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    ConstOrV::<Word32, u32>::from_op_index(Self::map_input(
                        this,
                        StoreFixedArrayElementNoWriteBarrier::index_input(node),
                        true,
                    )),
                )
                .base,
            ),
            Self::map_input(this, StoreFixedArrayElementNoWriteBarrier::value_input(node), true),
            LoadOpKind::tagged_base(),
            mem_repr,
            Self::elided_write_barrier_kind(this, StoreFixedArrayElementNoWriteBarrier::value_input(node)),
            FixedArray::offset_of_data_start_fixed_array(),
            TAGGED_SIZE_LOG2 as u8,
            false,
            TRUSTED_POINTER_NULL_TAG,
        );
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_store_map(
        this: *mut Self,
        node: *mut StoreMap,
        state: *const ProcessingState,
    ) -> ProcessResult {
        AssemblerOpInterfaceTurbolevEarlyLoweringReducer::store_i32::<
            VariableReducer<
                RequiredOptimizationReducer<
                    EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceTurbolevEarlyLoweringReducer>>,
                >,
            >,
            (),
            ValueNumberingReducer<AssemblerOpInterfaceTurbolevEarlyLoweringReducer>,
            AssemblerTurbolevEarlyLoweringReducer,
            GraphEmitter<StackBottom<AssemblerTurbolevEarlyLoweringReducer, List1RequiredOptimizationReducer>>,
            ReducerBase<
                GraphEmitter<StackBottom<AssemblerTurbolevEarlyLoweringReducer, List1RequiredOptimizationReducer>>,
            >,
            BlockOriginTrackingReducer,
        >(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            Self::map_input(this, StoreMap::value_input_mut(node), true),
            AssemblerOpInterfaceTurbolevEarlyLoweringReducer::heap_constant::<
                Map,
                ValueNumberingReducer<AssemblerOpInterfaceTurbolevEarlyLoweringReducer>,
                EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceTurbolevEarlyLoweringReducer>>,
                BlockOriginTrackingReducer,
                AssemblerTurbolevEarlyLoweringReducer,
            >(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), MapRef::object(&StoreMap::map(node)))
            .base,
            LoadOpKind::tagged_base(),
            MemoryRepresentation::tagged_pointer(),
            WriteBarrierKind::MapWriteBarrier,
            offset_of!(HeapObject, map) as i32,
            /* maybe_initializing_or_transitioning */ true,
            TRUSTED_POINTER_NULL_TAG,
        );
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_store_float64(
        this: *mut Self,
        node: *mut StoreFloat64,
        state: *const ProcessingState,
    ) -> ProcessResult {
        AssemblerOpInterfaceTurbolevEarlyLoweringReducer::store_i32::<
            VariableReducer<
                RequiredOptimizationReducer<
                    EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceTurbolevEarlyLoweringReducer>>,
                >,
            >,
            (),
            ValueNumberingReducer<AssemblerOpInterfaceTurbolevEarlyLoweringReducer>,
            AssemblerTurbolevEarlyLoweringReducer,
            GraphEmitter<StackBottom<AssemblerTurbolevEarlyLoweringReducer, List1RequiredOptimizationReducer>>,
            ReducerBase<
                GraphEmitter<StackBottom<AssemblerTurbolevEarlyLoweringReducer, List1RequiredOptimizationReducer>>,
            >,
            BlockOriginTrackingReducer,
        >(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            Self::map_input(this, StoreFloat64::object_input(node), true),
            Self::map_input(this, StoreFloat64::value_input(node), true),
            LoadOpKind::tagged_base(),
            MemoryRepresentation::float64(),
            WriteBarrierKind::NoWriteBarrier,
            StoreFloat64::offset(node),
            false,
            TRUSTED_POINTER_NULL_TAG,
        );
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_store_int32(
        this: *mut Self,
        node: *mut StoreInt32,
        state: *const ProcessingState,
    ) -> ProcessResult {
        AssemblerOpInterfaceTurbolevEarlyLoweringReducer::store_i32::<
            VariableReducer<
                RequiredOptimizationReducer<
                    EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceTurbolevEarlyLoweringReducer>>,
                >,
            >,
            (),
            ValueNumberingReducer<AssemblerOpInterfaceTurbolevEarlyLoweringReducer>,
            AssemblerTurbolevEarlyLoweringReducer,
            GraphEmitter<StackBottom<AssemblerTurbolevEarlyLoweringReducer, List1RequiredOptimizationReducer>>,
            ReducerBase<
                GraphEmitter<StackBottom<AssemblerTurbolevEarlyLoweringReducer, List1RequiredOptimizationReducer>>,
            >,
            BlockOriginTrackingReducer,
        >(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            Self::map_input(this, StoreInt32::object_input(node), true),
            Self::map_input(this, StoreInt32::value_input(node), true),
            LoadOpKind::tagged_base(),
            MemoryRepresentation::int32(),
            WriteBarrierKind::NoWriteBarrier,
            StoreInt32::offset(node),
            false,
            TRUSTED_POINTER_NULL_TAG,
        );
        ProcessResult::Continue
    }

    /// For-in specific operations.
    #[inline]
    pub unsafe fn process_load_enum_cache_length(
        this: *mut Self,
        node: *mut LoadEnumCacheLength,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let bitfield3 = AssemblerOpInterfaceTurbolevEarlyLoweringReducer::load_field::<Word32, (), (), (), (), (), ()>(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            V::<Object>::from_v::<Map>(V::<Map>::cast_op_index(Self::map_input(
                this,
                LoadEnumCacheLength::map_input(node),
                true,
            ))),
            &AccessBuilder::for_map_bit_field3(),
        );
        let length = AssemblerOpInterfaceTurbolevEarlyLoweringReducer::word32_shift_right_logical::<
            VariableReducer<
                RequiredOptimizationReducer<
                    EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceTurbolevEarlyLoweringReducer>>,
                >,
            >,
            ValueNumberingReducer<AssemblerOpInterfaceTurbolevEarlyLoweringReducer>,
            AssemblerTurbolevEarlyLoweringReducer,
            GraphEmitter<StackBottom<AssemblerTurbolevEarlyLoweringReducer, List1RequiredOptimizationReducer>>,
            ReducerBase<
                GraphEmitter<StackBottom<AssemblerTurbolevEarlyLoweringReducer, List1RequiredOptimizationReducer>>,
            >,
            BlockOriginTrackingReducer,
        >(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            ConstOrV::<Word32, u32>::from_v(AssemblerOpInterfaceTurbolevEarlyLoweringReducer::word32_bitwise_and(
                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                ConstOrV::<Word32, u32>::from_v(bitfield3),
                ConstOrV::<Word32, u32>::new(<BitField<i32, 0, 10>>::MASK_I32),
            )),
            ConstOrV::<Word32, u32>::new(BIT_FIELD_SHIFT_0 as u32),
        );
        Self::set_map(this, &raw mut (*node).base.base.base.base.base.base, V::<Any>::from_v::<Word32>(length));
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_load_typed_array_length(
        this: *mut Self,
        node: *mut LoadTypedArrayLength,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let mut length = AssemblerOpInterfaceTurbolevEarlyLoweringReducer::load_field::<Word64, (), (), (), (), (), ()>(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            V::<Object>::from_v::<JSTypedArray>(Self::map_input_as::<JSTypedArray>(
                this,
                LoadTypedArrayLength::value_input(node),
                true,
            )),
            &AccessBuilder::for_js_typed_array_byte_length(),
        );
        let shift_size = elements_kind_to_shift_size(LoadTypedArrayLength::elements_kind(node));
        if shift_size > 0 {
            length = AssemblerOpInterfaceTurbolevEarlyLoweringReducer::word_ptr_shift_right_logical::<
                VariableReducer<
                    RequiredOptimizationReducer<
                        EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceTurbolevEarlyLoweringReducer>>,
                    >,
                >,
                BlockOriginTrackingReducer,
            >(
                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                ConstOrV::<Word64, usize>::from_v(length),
                ConstOrV::<Word32, u32>::new(shift_size as u32),
            );
        }
        Self::set_map(this, &raw mut (*node).base.base, V::<Any>::from_v::<Word64>(length));
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn build_jump(this: *mut Self, target: *mut BasicBlock) {
        let mut destination = Self::map(this, target);
        if BasicBlock::is_loop(target)
            && GeneratorAnalyzer::header_is_bypassed(&raw mut (*this).generator_analyzer, target)
        {
            // Resume jumps enter this loop without going through its header, so
            // we'll create an extra block in Turboshaft that will be the only
            // predecessor.
            let it = UnorderedMapBlock::find_mut(
                &raw mut (*this).loop_single_edge_predecessors.base,
                &raw const target as *const *const BasicBlock,
            );
            if !eq::<*const BasicBlock, *mut Block>(
                it,
                UnorderedMapBlock::end_mut(&raw mut (*this).loop_single_edge_predecessors.base),
            ) {
                destination = (*it.arrow()).second;
            } else {
                let loop_only_pred = AssemblerTurbolevEarlyLoweringReducer::new_block(Self::asm(this));
                *UnorderedMapBlock::index_copy(
                    &raw mut (*this).loop_single_edge_predecessors.base,
                    &raw const target as *const *const BasicBlock,
                ) = loop_only_pred;
                destination = loop_only_pred;
            }
        }
        AssemblerOpInterfaceTurbolevEarlyLoweringReducer::goto::<
            RequiredOptimizationReducer<
                EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceTurbolevEarlyLoweringReducer>>,
            >,
            ValueNumberingReducer<AssemblerOpInterfaceTurbolevEarlyLoweringReducer>,
            BlockOriginTrackingReducer,
            AssemblerTurbolevEarlyLoweringReducer,
        >(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), destination);
    }

    #[inline]
    pub unsafe fn process_jump_loop(
        this: *mut Self,
        node: *mut JumpLoop,
        state: *const ProcessingState,
    ) -> ProcessResult {
        if (*this).header_switch_input.valid() {
            VariableReducer::<
                RequiredOptimizationReducer<
                    EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceTurbolevEarlyLoweringReducer>>,
                >,
            >::set_variable::<AssemblerTurbolevEarlyLoweringReducer>(
                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                (*this).header_switch_input,
                (*this).loop_default_generator_value.base,
            );
        }
        AssemblerOpInterfaceTurbolevEarlyLoweringReducer::goto::<
            RequiredOptimizationReducer<
                EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceTurbolevEarlyLoweringReducer>>,
            >,
            ValueNumberingReducer<AssemblerOpInterfaceTurbolevEarlyLoweringReducer>,
            BlockOriginTrackingReducer,
            AssemblerTurbolevEarlyLoweringReducer,
        >(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            Self::map(this, UnconditionalControlNode::target(&raw const (*node).base.base.base.base)),
        );
        Self::fix_loop_phis(this, UnconditionalControlNode::target(&raw const (*node).base.base.base.base));
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_test_type_of(
        this: *mut Self,
        node: *mut TestTypeOf,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let input = V::<Object>::from_op_index(Self::map_input(this, TestTypeOf::value_input(node), true));
        let result: V<Boolean> = match TestTypeOf::literal(node) {
            LiteralFlag::Number => Self::convert_word32_to_js_bool(
                this,
                AssemblerOpInterfaceTurbolevEarlyLoweringReducer::object_is(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    input,
                    ObjectIsOpKind::Number,
                    ObjectIsOpInputAssumptions::None,
                ),
                false,
            ),
            LiteralFlag::String => Self::convert_word32_to_js_bool(
                this,
                AssemblerOpInterfaceTurbolevEarlyLoweringReducer::object_is(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    input,
                    ObjectIsOpKind::String,
                    ObjectIsOpInputAssumptions::None,
                ),
                false,
            ),
            LiteralFlag::Symbol => Self::convert_word32_to_js_bool(
                this,
                AssemblerOpInterfaceTurbolevEarlyLoweringReducer::object_is(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    input,
                    ObjectIsOpKind::Symbol,
                    ObjectIsOpInputAssumptions::None,
                ),
                false,
            ),
            LiteralFlag::BigInt => Self::convert_word32_to_js_bool(
                this,
                AssemblerOpInterfaceTurbolevEarlyLoweringReducer::object_is(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    input,
                    ObjectIsOpKind::BigInt,
                    ObjectIsOpInputAssumptions::None,
                ),
                false,
            ),
            LiteralFlag::Function => Self::convert_word32_to_js_bool(
                this,
                AssemblerOpInterfaceTurbolevEarlyLoweringReducer::object_is(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    input,
                    ObjectIsOpKind::DetectableCallable,
                    ObjectIsOpInputAssumptions::None,
                ),
                false,
            ),
            LiteralFlag::Boolean => AssemblerOpInterfaceTurbolevEarlyLoweringReducer::select::<
                True,
                Boolean,
                MachineOptimizationReducerGraphEmitter,
                ValueNumberingReducer<AssemblerOpInterfaceTurbolevEarlyLoweringReducer>,
                AssemblerTurbolevEarlyLoweringReducer,
                GraphEmitter<StackBottom<AssemblerTurbolevEarlyLoweringReducer, List1RequiredOptimizationReducer>>,
                ReducerBase<
                    GraphEmitter<StackBottom<AssemblerTurbolevEarlyLoweringReducer, List1RequiredOptimizationReducer>>,
                >,
                BlockOriginTrackingReducer,
            >(
                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                ConstOrV::<Word32, u32>::from_v(AssemblerOpInterfaceTurbolevEarlyLoweringReducer::root_equal(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    input,
                    RootIndex::TrueValue,
                    (*this).isolate,
                )),
                AssemblerOpInterfaceTurbolevEarlyLoweringReducer::heap_constant::<
                    True,
                    ValueNumberingReducer<AssemblerOpInterfaceTurbolevEarlyLoweringReducer>,
                    EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceTurbolevEarlyLoweringReducer>>,
                    BlockOriginTrackingReducer,
                    AssemblerTurbolevEarlyLoweringReducer,
                >(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    FactoryBase::<LocalFactory>::true_value((*this).local_factory as *mut FactoryBase<LocalFactory>),
                ),
                Self::convert_word32_to_js_bool(
                    this,
                    AssemblerOpInterfaceTurbolevEarlyLoweringReducer::root_equal(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                        input,
                        RootIndex::FalseValue,
                        (*this).isolate,
                    ),
                    false,
                ),
                RegisterRepresentation::tagged(),
                BranchHint::None,
                SelectOpImplementation::ForceBranch,
            ),
            LiteralFlag::Undefined => AssemblerOpInterfaceTurbolevEarlyLoweringReducer::select::<
                False,
                Boolean,
                MachineOptimizationReducerGraphEmitter,
                ValueNumberingReducer<AssemblerOpInterfaceTurbolevEarlyLoweringReducer>,
                AssemblerTurbolevEarlyLoweringReducer,
                GraphEmitter<StackBottom<AssemblerTurbolevEarlyLoweringReducer, List1RequiredOptimizationReducer>>,
                ReducerBase<
                    GraphEmitter<StackBottom<AssemblerTurbolevEarlyLoweringReducer, List1RequiredOptimizationReducer>>,
                >,
                BlockOriginTrackingReducer,
            >(
                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                ConstOrV::<Word32, u32>::from_v(AssemblerOpInterfaceTurbolevEarlyLoweringReducer::root_equal(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    input,
                    RootIndex::NullValue,
                    (*this).isolate,
                )),
                AssemblerOpInterfaceTurbolevEarlyLoweringReducer::heap_constant::<
                    False,
                    ValueNumberingReducer<AssemblerOpInterfaceTurbolevEarlyLoweringReducer>,
                    EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceTurbolevEarlyLoweringReducer>>,
                    BlockOriginTrackingReducer,
                    AssemblerTurbolevEarlyLoweringReducer,
                >(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    FactoryBase::<LocalFactory>::false_value((*this).local_factory as *mut FactoryBase<LocalFactory>),
                ),
                Self::convert_word32_to_js_bool(
                    this,
                    AssemblerOpInterfaceTurbolevEarlyLoweringReducer::object_is(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                        input,
                        ObjectIsOpKind::Undetectable,
                        ObjectIsOpInputAssumptions::None,
                    ),
                    false,
                ),
                RegisterRepresentation::tagged(),
                BranchHint::None,
                SelectOpImplementation::ForceBranch,
            ),
            LiteralFlag::Object => AssemblerOpInterfaceTurbolevEarlyLoweringReducer::select::<
                True,
                Boolean,
                MachineOptimizationReducerGraphEmitter,
                ValueNumberingReducer<AssemblerOpInterfaceTurbolevEarlyLoweringReducer>,
                AssemblerTurbolevEarlyLoweringReducer,
                GraphEmitter<StackBottom<AssemblerTurbolevEarlyLoweringReducer, List1RequiredOptimizationReducer>>,
                ReducerBase<
                    GraphEmitter<StackBottom<AssemblerTurbolevEarlyLoweringReducer, List1RequiredOptimizationReducer>>,
                >,
                BlockOriginTrackingReducer,
            >(
                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                ConstOrV::<Word32, u32>::from_v(AssemblerOpInterfaceTurbolevEarlyLoweringReducer::object_is(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    input,
                    ObjectIsOpKind::NonCallable,
                    ObjectIsOpInputAssumptions::None,
                )),
                AssemblerOpInterfaceTurbolevEarlyLoweringReducer::heap_constant::<
                    True,
                    ValueNumberingReducer<AssemblerOpInterfaceTurbolevEarlyLoweringReducer>,
                    EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceTurbolevEarlyLoweringReducer>>,
                    BlockOriginTrackingReducer,
                    AssemblerTurbolevEarlyLoweringReducer,
                >(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    FactoryBase::<LocalFactory>::true_value((*this).local_factory as *mut FactoryBase<LocalFactory>),
                ),
                Self::convert_word32_to_js_bool(
                    this,
                    AssemblerOpInterfaceTurbolevEarlyLoweringReducer::root_equal(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                        input,
                        RootIndex::NullValue,
                        (*this).isolate,
                    ),
                    false,
                ),
                RegisterRepresentation::tagged(),
                BranchHint::None,
                SelectOpImplementation::ForceBranch,
            ),
            LiteralFlag::Other => {
                // Should never be emitted.
                unreachable!()
            }
        };
        Self::set_map(this, &raw mut (*node).base.base, V::<Any>::from_v::<Boolean>(result));
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_int32_add_with_overflow(
        this: *mut Self,
        node: *mut Int32AddWithOverflow,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _maybe_frame_state = Self::build_frame_state(
            this,
            NodeBase::eager_deopt_info_mut(&raw mut (*node).base.base.base.base.base.base.base),
        );
        if !_maybe_frame_state.base.has_value() {
            return ProcessResult::Abort;
        }
        let frame_state = _maybe_frame_state.value();
        Self::set_map(this, &raw mut (*node).base.base.base.base.base.base.base, V::<Any>::from_op_index(AssemblerOpInterfaceTurbolevEarlyLoweringReducer::word32_signed_add_deopt_on_overflow(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Word32, u32>::from_op_index(Self::map_input(this, Int32BinaryWithOverflowNode::<Int32AddWithOverflow, { operation::Operation::Add as u8 }>::left_input(node as *mut Int32BinaryWithOverflowNode<Int32AddWithOverflow, { operation::Operation::Add as u8 }>), true)), ConstOrV::<Word32, u32>::from_op_index(Self::map_input(this, Int32BinaryWithOverflowNode::<Int32AddWithOverflow, { operation::Operation::Add as u8 }>::right_input(node as *mut Int32BinaryWithOverflowNode<Int32AddWithOverflow, { operation::Operation::Add as u8 }>), true)), frame_state, *DeoptInfo::feedback_to_update(NodeBase::eager_deopt_info_mut(&raw mut (*node).base.base.base.base.base.base.base) as *const DeoptInfo), CheckForMinusZeroMode::DontCheckForMinusZero)));
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_int32_subtract_with_overflow(
        this: *mut Self,
        node: *mut Int32SubtractWithOverflow,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _maybe_frame_state = Self::build_frame_state(
            this,
            NodeBase::eager_deopt_info_mut(&raw mut (*node).base.base.base.base.base.base.base),
        );
        if !_maybe_frame_state.base.has_value() {
            return ProcessResult::Abort;
        }
        let frame_state = _maybe_frame_state.value();
        Self::set_map(
            this,
            &raw mut (*node).base.base.base.base.base.base.base,
            V::<Any>::from_op_index(
                AssemblerOpInterfaceTurbolevEarlyLoweringReducer::word32_signed_sub_deopt_on_overflow(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    ConstOrV::<Word32, u32>::from_op_index(Self::map_input(
                        this,
                        Int32BinaryWithOverflowNode::<
                            Int32SubtractWithOverflow,
                            { operation::Operation::Subtract as u8 },
                        >::left_input(
                            node as *mut Int32BinaryWithOverflowNode<
                                Int32SubtractWithOverflow,
                                { operation::Operation::Subtract as u8 },
                            >,
                        ),
                        true,
                    )),
                    ConstOrV::<Word32, u32>::from_op_index(Self::map_input(
                        this,
                        Int32BinaryWithOverflowNode::<
                            Int32SubtractWithOverflow,
                            { operation::Operation::Subtract as u8 },
                        >::right_input(
                            node as *mut Int32BinaryWithOverflowNode<
                                Int32SubtractWithOverflow,
                                { operation::Operation::Subtract as u8 },
                            >,
                        ),
                        true,
                    )),
                    frame_state,
                    *DeoptInfo::feedback_to_update(NodeBase::eager_deopt_info_mut(
                        &raw mut (*node).base.base.base.base.base.base.base,
                    ) as *const DeoptInfo),
                    CheckForMinusZeroMode::DontCheckForMinusZero,
                ),
            ),
        );
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_int32_multiply_with_overflow(
        this: *mut Self,
        node: *mut Int32MultiplyWithOverflow,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _maybe_frame_state = Self::build_frame_state(
            this,
            NodeBase::eager_deopt_info_mut(&raw mut (*node).base.base.base.base.base.base.base),
        );
        if !_maybe_frame_state.base.has_value() {
            return ProcessResult::Abort;
        }
        let frame_state = _maybe_frame_state.value();
        Self::set_map(
            this,
            &raw mut (*node).base.base.base.base.base.base.base,
            V::<Any>::from_op_index(
                AssemblerOpInterfaceTurbolevEarlyLoweringReducer::word32_signed_mul_deopt_on_overflow(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    ConstOrV::<Word32, u32>::from_op_index(Self::map_input(
                        this,
                        Int32BinaryWithOverflowNode::<
                            Int32MultiplyWithOverflow,
                            { operation::Operation::Multiply as u8 },
                        >::left_input(
                            node as *mut Int32BinaryWithOverflowNode<
                                Int32MultiplyWithOverflow,
                                { operation::Operation::Multiply as u8 },
                            >,
                        ),
                        true,
                    )),
                    ConstOrV::<Word32, u32>::from_op_index(Self::map_input(
                        this,
                        Int32BinaryWithOverflowNode::<
                            Int32MultiplyWithOverflow,
                            { operation::Operation::Multiply as u8 },
                        >::right_input(
                            node as *mut Int32BinaryWithOverflowNode<
                                Int32MultiplyWithOverflow,
                                { operation::Operation::Multiply as u8 },
                            >,
                        ),
                        true,
                    )),
                    frame_state,
                    *DeoptInfo::feedback_to_update(NodeBase::eager_deopt_info_mut(
                        &raw mut (*node).base.base.base.base.base.base.base,
                    ) as *const DeoptInfo),
                    CheckForMinusZeroMode::CheckForMinusZero,
                ),
            ),
        );
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_int32_divide_with_overflow(
        this: *mut Self,
        node: *mut Int32DivideWithOverflow,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _maybe_frame_state = Self::build_frame_state(
            this,
            NodeBase::eager_deopt_info_mut(&raw mut (*node).base.base.base.base.base.base.base),
        );
        if !_maybe_frame_state.base.has_value() {
            return ProcessResult::Abort;
        }
        let frame_state = _maybe_frame_state.value();
        Self::set_map(
            this,
            &raw mut (*node).base.base.base.base.base.base.base,
            V::<Any>::from_op_index(
                AssemblerOpInterfaceTurbolevEarlyLoweringReducer::word32_signed_div_deopt_on_overflow(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    ConstOrV::<Word32, u32>::from_op_index(
                        Self::map_input(
                            this,
                            Int32BinaryWithOverflowNode::<
                                Int32DivideWithOverflow,
                                { operation::Operation::Divide as u8 },
                            >::left_input(
                                node as *mut Int32BinaryWithOverflowNode<
                                    Int32DivideWithOverflow,
                                    { operation::Operation::Divide as u8 },
                                >,
                            ),
                            true,
                        ),
                    ),
                    ConstOrV::<Word32, u32>::from_op_index(
                        Self::map_input(
                            this,
                            Int32BinaryWithOverflowNode::<
                                Int32DivideWithOverflow,
                                { operation::Operation::Divide as u8 },
                            >::right_input(
                                node as *mut Int32BinaryWithOverflowNode<
                                    Int32DivideWithOverflow,
                                    { operation::Operation::Divide as u8 },
                                >,
                            ),
                            true,
                        ),
                    ),
                    frame_state,
                    *DeoptInfo::feedback_to_update(NodeBase::eager_deopt_info_mut(
                        &raw mut (*node).base.base.base.base.base.base.base,
                    ) as *const DeoptInfo),
                    CheckForMinusZeroMode::CheckForMinusZero,
                ),
            ),
        );
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_int32_modulus_with_overflow(
        this: *mut Self,
        node: *mut Int32ModulusWithOverflow,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _maybe_frame_state = Self::build_frame_state(
            this,
            NodeBase::eager_deopt_info_mut(&raw mut (*node).base.base.base.base.base.base.base),
        );
        if !_maybe_frame_state.base.has_value() {
            return ProcessResult::Abort;
        }
        let frame_state = _maybe_frame_state.value();
        Self::set_map(
            this,
            &raw mut (*node).base.base.base.base.base.base.base,
            V::<Any>::from_op_index(
                AssemblerOpInterfaceTurbolevEarlyLoweringReducer::word32_signed_mod_deopt_on_overflow(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    ConstOrV::<Word32, u32>::from_op_index(
                        Self::map_input(
                            this,
                            Int32BinaryWithOverflowNode::<
                                Int32ModulusWithOverflow,
                                { operation::Operation::Modulus as u8 },
                            >::left_input(
                                node as *mut Int32BinaryWithOverflowNode<
                                    Int32ModulusWithOverflow,
                                    { operation::Operation::Modulus as u8 },
                                >,
                            ),
                            true,
                        ),
                    ),
                    ConstOrV::<Word32, u32>::from_op_index(
                        Self::map_input(
                            this,
                            Int32BinaryWithOverflowNode::<
                                Int32ModulusWithOverflow,
                                { operation::Operation::Modulus as u8 },
                            >::right_input(
                                node as *mut Int32BinaryWithOverflowNode<
                                    Int32ModulusWithOverflow,
                                    { operation::Operation::Modulus as u8 },
                                >,
                            ),
                            true,
                        ),
                    ),
                    frame_state,
                    *DeoptInfo::feedback_to_update(NodeBase::eager_deopt_info_mut(
                        &raw mut (*node).base.base.base.base.base.base.base,
                    ) as *const DeoptInfo),
                    CheckForMinusZeroMode::CheckForMinusZero,
                ),
            ),
        );
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_int32_increment_with_overflow(
        this: *mut Self,
        node: *mut Int32IncrementWithOverflow,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _maybe_frame_state = Self::build_frame_state(
            this,
            NodeBase::eager_deopt_info_mut(&raw mut (*node).base.base.base.base.base.base.base),
        );
        if !_maybe_frame_state.base.has_value() {
            return ProcessResult::Abort;
        }
        let frame_state = _maybe_frame_state.value();
        // Turboshaft doesn't have a dedicated Increment operation; we use a regular
        // addition instead.
        Self::set_map(
            this,
            &raw mut (*node).base.base.base.base.base.base.base,
            V::<Any>::from_op_index(
                AssemblerOpInterfaceTurbolevEarlyLoweringReducer::word32_signed_add_deopt_on_overflow(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    ConstOrV::<Word32, u32>::from_op_index(Self::map_input(
                        this,
                        Int32UnaryWithOverflowNode::<
                            Int32IncrementWithOverflow,
                            { operation::Operation::Increment as u8 },
                        >::value_input(
                            node as *mut Int32UnaryWithOverflowNode<
                                Int32IncrementWithOverflow,
                                { operation::Operation::Increment as u8 },
                            >,
                        ),
                        true,
                    )),
                    ConstOrV::<Word32, u32>::new(1),
                    frame_state,
                    *DeoptInfo::feedback_to_update(NodeBase::eager_deopt_info_mut(
                        &raw mut (*node).base.base.base.base.base.base.base,
                    ) as *const DeoptInfo),
                    CheckForMinusZeroMode::DontCheckForMinusZero,
                ),
            ),
        );
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_int32_decrement_with_overflow(
        this: *mut Self,
        node: *mut Int32DecrementWithOverflow,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _maybe_frame_state = Self::build_frame_state(
            this,
            NodeBase::eager_deopt_info_mut(&raw mut (*node).base.base.base.base.base.base.base),
        );
        if !_maybe_frame_state.base.has_value() {
            return ProcessResult::Abort;
        }
        let frame_state = _maybe_frame_state.value();
        // Turboshaft doesn't have a dedicated Decrement operation; we use a regular
        // addition instead.
        Self::set_map(
            this,
            &raw mut (*node).base.base.base.base.base.base.base,
            V::<Any>::from_op_index(
                AssemblerOpInterfaceTurbolevEarlyLoweringReducer::word32_signed_sub_deopt_on_overflow(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    ConstOrV::<Word32, u32>::from_op_index(Self::map_input(
                        this,
                        Int32UnaryWithOverflowNode::<
                            Int32DecrementWithOverflow,
                            { operation::Operation::Decrement as u8 },
                        >::value_input(
                            node as *mut Int32UnaryWithOverflowNode<
                                Int32DecrementWithOverflow,
                                { operation::Operation::Decrement as u8 },
                            >,
                        ),
                        true,
                    )),
                    ConstOrV::<Word32, u32>::new(1),
                    frame_state,
                    *DeoptInfo::feedback_to_update(NodeBase::eager_deopt_info_mut(
                        &raw mut (*node).base.base.base.base.base.base.base,
                    ) as *const DeoptInfo),
                    CheckForMinusZeroMode::DontCheckForMinusZero,
                ),
            ),
        );
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_int32_negate_with_overflow(
        this: *mut Self,
        node: *mut Int32NegateWithOverflow,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _maybe_frame_state = Self::build_frame_state(
            this,
            NodeBase::eager_deopt_info_mut(&raw mut (*node).base.base.base.base.base.base.base),
        );
        if !_maybe_frame_state.base.has_value() {
            return ProcessResult::Abort;
        }
        let frame_state = _maybe_frame_state.value();
        // Turboshaft doesn't have an Int32NegateWithOverflow operation, but
        // Turbofan emits multiplications by -1 for this, so using this as well
        // here.
        Self::set_map(this, &raw mut (*node).base.base.base.base.base.base.base, V::<Any>::from_op_index(AssemblerOpInterfaceTurbolevEarlyLoweringReducer::word32_signed_mul_deopt_on_overflow(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Word32, u32>::from_op_index(Self::map_input(this, Int32UnaryWithOverflowNode::<Int32NegateWithOverflow, { operation::Operation::Negate as u8 }>::value_input(node as *mut Int32UnaryWithOverflowNode<Int32NegateWithOverflow, { operation::Operation::Negate as u8 }>), true)), ConstOrV::<Word32, u32>::new(u32::MAX), frame_state, *DeoptInfo::feedback_to_update(NodeBase::eager_deopt_info_mut(&raw mut (*node).base.base.base.base.base.base.base) as *const DeoptInfo), CheckForMinusZeroMode::CheckForMinusZero)));
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_int32_shift_left(
        this: *mut Self,
        node: *mut Int32ShiftLeft,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let mut right = V::<Word32>::from_op_index(Self::map_input(
            this,
            Int32BinaryNode::<Int32ShiftLeft, { operation::Operation::ShiftLeft as u8 }>::right_input(
                node as *mut Int32BinaryNode<Int32ShiftLeft, { operation::Operation::ShiftLeft as u8 }>,
            ),
            true,
        ));
        if !SupportedOperations::word32_shift_is_safe() {
            right = AssemblerOpInterfaceTurbolevEarlyLoweringReducer::word32_bitwise_and(
                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                ConstOrV::<Word32, u32>::from_v(right),
                ConstOrV::<Word32, u32>::new(0x1f),
            );
        }
        Self::set_map(
            this,
            &raw mut (*node).base.base.base.base.base.base.base,
            V::<Any>::from_v::<Word32>(AssemblerOpInterfaceTurbolevEarlyLoweringReducer::word32_shift_left_3::<
                VariableReducer<
                    RequiredOptimizationReducer<
                        EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceTurbolevEarlyLoweringReducer>>,
                    >,
                >,
                ValueNumberingReducer<AssemblerOpInterfaceTurbolevEarlyLoweringReducer>,
                AssemblerTurbolevEarlyLoweringReducer,
                GraphEmitter<StackBottom<AssemblerTurbolevEarlyLoweringReducer, List1RequiredOptimizationReducer>>,
                ReducerBase<
                    GraphEmitter<StackBottom<AssemblerTurbolevEarlyLoweringReducer, List1RequiredOptimizationReducer>>,
                >,
                BlockOriginTrackingReducer,
            >(
                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                ConstOrV::<Word32, u32>::from_op_index(Self::map_input(
                    this,
                    Int32BinaryNode::<Int32ShiftLeft, { operation::Operation::ShiftLeft as u8 }>::left_input(
                        node as *mut Int32BinaryNode<Int32ShiftLeft, { operation::Operation::ShiftLeft as u8 }>,
                    ),
                    true,
                )),
                ConstOrV::<Word32, u32>::from_v(right),
            )),
        );
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_int32_shift_right(
        this: *mut Self,
        node: *mut Int32ShiftRight,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let mut right = V::<Word32>::from_op_index(Self::map_input(
            this,
            Int32BinaryNode::<Int32ShiftRight, { operation::Operation::ShiftRight as u8 }>::right_input(
                node as *mut Int32BinaryNode<Int32ShiftRight, { operation::Operation::ShiftRight as u8 }>,
            ),
            true,
        ));
        if !SupportedOperations::word32_shift_is_safe() {
            right = AssemblerOpInterfaceTurbolevEarlyLoweringReducer::word32_bitwise_and(
                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                ConstOrV::<Word32, u32>::from_v(right),
                ConstOrV::<Word32, u32>::new(0x1f),
            );
        }
        Self::set_map(
            this,
            &raw mut (*node).base.base.base.base.base.base.base,
            V::<Any>::from_v::<Word32>(
                AssemblerOpInterfaceTurbolevEarlyLoweringReducer::word32_shift_right_arithmetic::<
                    VariableReducer<
                        RequiredOptimizationReducer<
                            EmitProjectionReducer<
                                ValueNumberingReducer<AssemblerOpInterfaceTurbolevEarlyLoweringReducer>,
                            >,
                        >,
                    >,
                    BlockOriginTrackingReducer,
                >(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    ConstOrV::<Word32, u32>::from_op_index(Self::map_input(
                        this,
                        Int32BinaryNode::<Int32ShiftRight, { operation::Operation::ShiftRight as u8 }>::left_input(
                            node as *mut Int32BinaryNode<Int32ShiftRight, { operation::Operation::ShiftRight as u8 }>,
                        ),
                        true,
                    )),
                    ConstOrV::<Word32, u32>::from_v(right),
                ),
            ),
        );
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_int32_shift_right_logical(
        this: *mut Self,
        node: *mut Int32ShiftRightLogical,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let mut right =
            V::<Word32>::from_op_index(Self::map_input(this, Int32ShiftRightLogical::right_input(node), true));
        if !SupportedOperations::word32_shift_is_safe() {
            // JavaScript spec says that the right-hand side of a shift should be
            // taken modulo 32. Some architectures do this automatically, some
            // don't. For those that don't, which do this modulo 32 with a `& 0x1f`.
            right = AssemblerOpInterfaceTurbolevEarlyLoweringReducer::word32_bitwise_and(
                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                ConstOrV::<Word32, u32>::from_v(right),
                ConstOrV::<Word32, u32>::new(0x1f),
            );
        }
        let ts_op = AssemblerOpInterfaceTurbolevEarlyLoweringReducer::word32_shift_right_logical::<
            VariableReducer<
                RequiredOptimizationReducer<
                    EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceTurbolevEarlyLoweringReducer>>,
                >,
            >,
            ValueNumberingReducer<AssemblerOpInterfaceTurbolevEarlyLoweringReducer>,
            AssemblerTurbolevEarlyLoweringReducer,
            GraphEmitter<StackBottom<AssemblerTurbolevEarlyLoweringReducer, List1RequiredOptimizationReducer>>,
            ReducerBase<
                GraphEmitter<StackBottom<AssemblerTurbolevEarlyLoweringReducer, List1RequiredOptimizationReducer>>,
            >,
            BlockOriginTrackingReducer,
        >(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            ConstOrV::<Word32, u32>::from_op_index(Self::map_input(
                this,
                Int32ShiftRightLogical::left_input(node),
                true,
            )),
            ConstOrV::<Word32, u32>::from_v(right),
        );
        Self::set_map(this, &raw mut (*node).base.base.base.base.base.base, V::<Any>::from_v::<Word32>(ts_op));
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_checked_smi_increment(
        this: *mut Self,
        node: *mut CheckedSmiIncrement,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _maybe_frame_state = Self::build_frame_state(
            this,
            NodeBase::eager_deopt_info_mut(&raw mut (*node).base.base.base.base.base.base),
        );
        if !_maybe_frame_state.base.has_value() {
            return ProcessResult::Abort;
        }
        let frame_state = _maybe_frame_state.value();
        let result = AssemblerOpInterfaceTurbolevEarlyLoweringReducer::bitcast_word32_to_smi::<
            VariableReducer<
                RequiredOptimizationReducer<
                    EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceTurbolevEarlyLoweringReducer>>,
                >,
            >,
            ValueNumberingReducer<AssemblerOpInterfaceTurbolevEarlyLoweringReducer>,
            AssemblerTurbolevEarlyLoweringReducer,
            GraphEmitter<StackBottom<AssemblerTurbolevEarlyLoweringReducer, List1RequiredOptimizationReducer>>,
            ReducerBase<
                GraphEmitter<StackBottom<AssemblerTurbolevEarlyLoweringReducer, List1RequiredOptimizationReducer>>,
            >,
            BlockOriginTrackingReducer,
        >(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            V::<Word32>::from_op_index(
                AssemblerOpInterfaceTurbolevEarlyLoweringReducer::word32_signed_add_deopt_on_overflow(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    ConstOrV::<Word32, u32>::from_v(
                        AssemblerOpInterfaceTurbolevEarlyLoweringReducer::bitcast_smi_to_word32_2::<
                            VariableReducer<
                                RequiredOptimizationReducer<
                                    EmitProjectionReducer<
                                        ValueNumberingReducer<AssemblerOpInterfaceTurbolevEarlyLoweringReducer>,
                                    >,
                                >,
                            >,
                            ValueNumberingReducer<AssemblerOpInterfaceTurbolevEarlyLoweringReducer>,
                            AssemblerTurbolevEarlyLoweringReducer,
                            GraphEmitter<
                                StackBottom<AssemblerTurbolevEarlyLoweringReducer, List1RequiredOptimizationReducer>,
                            >,
                            ReducerBase<
                                GraphEmitter<
                                    StackBottom<
                                        AssemblerTurbolevEarlyLoweringReducer,
                                        List1RequiredOptimizationReducer,
                                    >,
                                >,
                            >,
                            BlockOriginTrackingReducer,
                        >(
                            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                            V::<Smi>::from_op_index(Self::map_input(
                                this,
                                CheckedSmiIncrement::value_input(node),
                                true,
                            )),
                        ),
                    ),
                    ConstOrV::<Word32, u32>::new(Smi::from_int(1).base.ptr() as u32),
                    frame_state,
                    *DeoptInfo::feedback_to_update(NodeBase::eager_deopt_info_mut(
                        &raw mut (*node).base.base.base.base.base.base,
                    ) as *const DeoptInfo),
                    CheckForMinusZeroMode::DontCheckForMinusZero,
                ),
            ),
        );
        Self::set_map(this, &raw mut (*node).base.base.base.base.base.base, V::<Any>::from_v::<Smi>(result));
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_checked_smi_decrement(
        this: *mut Self,
        node: *mut CheckedSmiDecrement,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _maybe_frame_state = Self::build_frame_state(
            this,
            NodeBase::eager_deopt_info_mut(&raw mut (*node).base.base.base.base.base.base),
        );
        if !_maybe_frame_state.base.has_value() {
            return ProcessResult::Abort;
        }
        let frame_state = _maybe_frame_state.value();
        let result = AssemblerOpInterfaceTurbolevEarlyLoweringReducer::bitcast_word32_to_smi::<
            VariableReducer<
                RequiredOptimizationReducer<
                    EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceTurbolevEarlyLoweringReducer>>,
                >,
            >,
            ValueNumberingReducer<AssemblerOpInterfaceTurbolevEarlyLoweringReducer>,
            AssemblerTurbolevEarlyLoweringReducer,
            GraphEmitter<StackBottom<AssemblerTurbolevEarlyLoweringReducer, List1RequiredOptimizationReducer>>,
            ReducerBase<
                GraphEmitter<StackBottom<AssemblerTurbolevEarlyLoweringReducer, List1RequiredOptimizationReducer>>,
            >,
            BlockOriginTrackingReducer,
        >(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            V::<Word32>::from_op_index(
                AssemblerOpInterfaceTurbolevEarlyLoweringReducer::word32_signed_sub_deopt_on_overflow(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    ConstOrV::<Word32, u32>::from_v(
                        AssemblerOpInterfaceTurbolevEarlyLoweringReducer::bitcast_smi_to_word32_2::<
                            VariableReducer<
                                RequiredOptimizationReducer<
                                    EmitProjectionReducer<
                                        ValueNumberingReducer<AssemblerOpInterfaceTurbolevEarlyLoweringReducer>,
                                    >,
                                >,
                            >,
                            ValueNumberingReducer<AssemblerOpInterfaceTurbolevEarlyLoweringReducer>,
                            AssemblerTurbolevEarlyLoweringReducer,
                            GraphEmitter<
                                StackBottom<AssemblerTurbolevEarlyLoweringReducer, List1RequiredOptimizationReducer>,
                            >,
                            ReducerBase<
                                GraphEmitter<
                                    StackBottom<
                                        AssemblerTurbolevEarlyLoweringReducer,
                                        List1RequiredOptimizationReducer,
                                    >,
                                >,
                            >,
                            BlockOriginTrackingReducer,
                        >(
                            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                            V::<Smi>::from_op_index(Self::map_input(
                                this,
                                CheckedSmiDecrement::value_input(node),
                                true,
                            )),
                        ),
                    ),
                    ConstOrV::<Word32, u32>::new(Smi::from_int(1).base.ptr() as u32),
                    frame_state,
                    *DeoptInfo::feedback_to_update(NodeBase::eager_deopt_info_mut(
                        &raw mut (*node).base.base.base.base.base.base,
                    ) as *const DeoptInfo),
                    CheckForMinusZeroMode::DontCheckForMinusZero,
                ),
            ),
        );
        Self::set_map(this, &raw mut (*node).base.base.base.base.base.base, V::<Any>::from_v::<Smi>(result));
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_convert_hole_to_undefined(
        this: *mut Self,
        node: *mut ConvertHoleToUndefined,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let cond = Self::root_equal(this, ConvertHoleToUndefined::object_input(node), RootIndex::TheHoleValue);
        Self::set_map(
            this,
            &raw mut (*node).base.base.base.base.base.base,
            V::<Any>::from_v::<Object>(AssemblerOpInterfaceTurbolevEarlyLoweringReducer::select::<
                HeapObject,
                Object,
                MachineOptimizationReducerGraphEmitter,
                ValueNumberingReducer<AssemblerOpInterfaceTurbolevEarlyLoweringReducer>,
                AssemblerTurbolevEarlyLoweringReducer,
                GraphEmitter<StackBottom<AssemblerTurbolevEarlyLoweringReducer, List1RequiredOptimizationReducer>>,
                ReducerBase<
                    GraphEmitter<StackBottom<AssemblerTurbolevEarlyLoweringReducer, List1RequiredOptimizationReducer>>,
                >,
                BlockOriginTrackingReducer,
            >(
                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                ConstOrV::<Word32, u32>::from_v(cond),
                (*this).undefined_value,
                Self::map_input_as::<Object>(this, ConvertHoleToUndefined::object_input(node), true),
                RegisterRepresentation::tagged(),
                BranchHint::None,
                SelectOpImplementation::ForceBranch,
            )),
        );
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_convert_receiver(
        this: *mut Self,
        node: *mut ConvertReceiver,
        state: *const ProcessingState,
    ) -> ProcessResult {
        rt::object!(
            Label<LabelBase<false, Object>>,
            done = Label::<LabelBase<false, Object>>::construct::<Self, AssemblerTurbolevEarlyLoweringReducer>(
                this,
                LabelBaseLikelyness::Unknown,
                SourceLocation::current_if_debug()
            )
        );
        rt::object!(
            Label<LabelBase_2<false>>,
            non_js_receiver = Label::<LabelBase_2<false>>::construct::<Self, AssemblerTurbolevEarlyLoweringReducer>(
                this,
                LabelBaseLikelyness::Unknown,
                SourceLocation::current_if_debug()
            )
        );
        let receiver = V::<Object>::from_op_index(Self::map_input(this, ConvertReceiver::receiver_input(node), true));
        AssemblerOpInterfaceTurbolevEarlyLoweringReducer::control_flow_helper_goto_if::<
            LabelBase_2<false>,
            tuple_0,
            tuple_0,
            tuple_0,
            (),
            (),
        >(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            ConditionWithHint::new(
                AssemblerOpInterfaceTurbolevEarlyLoweringReducer::is_smi(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    receiver,
                ),
                BranchHint::None,
            ),
            non_js_receiver,
            rt::zeroed!(tuple_0),
        );
        AssemblerOpInterfaceTurbolevEarlyLoweringReducer::control_flow_helper_goto_if::<
            LabelBase<false, Object>,
            *const TupleV<V<Object>>,
            TupleV<V<Object>>,
            TupleV<V<Object>>,
            (),
            List1RequiredOptimizationReducer,
        >(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            ConditionWithHint::new(
                TurbolevEarlyLoweringReducer::js_any_is_not_primitive(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    V::<HeapObject>::cast::<Object>(receiver),
                ),
                BranchHint::None,
            ),
            done,
            &TupleV::<V<Object>>::from_u(receiver),
        );
        if !matches!(ConvertReceiver::mode(node), ConvertReceiverMode::NotNullOrUndefined) {
            rt::object!(
                Label<LabelBase_2<false>>,
                convert_global_proxy = Label::<LabelBase_2<false>>::construct::<
                    Self,
                    AssemblerTurbolevEarlyLoweringReducer,
                >(
                    this, LabelBaseLikelyness::Unknown, SourceLocation::current_if_debug()
                )
            );
            AssemblerOpInterfaceTurbolevEarlyLoweringReducer::control_flow_helper_goto_if::<
                LabelBase_2<false>,
                tuple_0,
                tuple_0,
                tuple_0,
                (),
                (),
            >(
                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                ConditionWithHint::new(
                    AssemblerOpInterfaceTurbolevEarlyLoweringReducer::root_equal(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                        receiver,
                        RootIndex::UndefinedValue,
                        (*this).isolate,
                    ),
                    BranchHint::None,
                ),
                convert_global_proxy,
                rt::zeroed!(tuple_0),
            );
            goto_if_not_2!(
                this,
                ConditionWithHint::new(
                    AssemblerOpInterfaceTurbolevEarlyLoweringReducer::root_equal(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                        receiver,
                        RootIndex::NullValue,
                        (*this).isolate
                    ),
                    BranchHint::None
                ),
                non_js_receiver
            );
            goto_2!(this, convert_global_proxy);
            AssemblerOpInterfaceTurbolevEarlyLoweringReducer::control_flow_helper_bind::<
                LabelBase_2<false>,
                TupleBool,
                (),
                (),
                (),
            >(
                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                convert_global_proxy,
                SourceLocation::current_if_debug(),
            )
            .parts();
            AssemblerOpInterfaceTurbolevEarlyLoweringReducer::control_flow_helper_goto::<
                LabelBase<false, Object>,
                *const TupleV<V<Object>>,
                TupleV<V<Object>>,
                TupleV<V<Object>>,
                (),
                List1RequiredOptimizationReducer,
            >(
                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                done,
                &TupleV::<V<Object>>::from_u_2::<V<JSGlobalProxy>, JSGlobalProxy>(
                    AssemblerOpInterfaceTurbolevEarlyLoweringReducer::heap_constant::<
                        JSGlobalProxy,
                        ValueNumberingReducer<AssemblerOpInterfaceTurbolevEarlyLoweringReducer>,
                        EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceTurbolevEarlyLoweringReducer>>,
                        BlockOriginTrackingReducer,
                        AssemblerTurbolevEarlyLoweringReducer,
                    >(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                        JSGlobalProxyRef::object(&NativeContextRef::global_proxy_object(
                            &ConvertReceiver::native_context(node),
                            (*this).broker,
                        )),
                    ),
                ),
            );
        } else {
            goto_2!(this, non_js_receiver);
        }
        AssemblerOpInterfaceTurbolevEarlyLoweringReducer::control_flow_helper_bind::<
            LabelBase_2<false>,
            TupleBool,
            (),
            (),
            (),
        >(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)), non_js_receiver, SourceLocation::current_if_debug()
        )
        .parts();
        AssemblerOpInterfaceTurbolevEarlyLoweringReducer::control_flow_helper_goto::<
            LabelBase<false, Object>,
            *const TupleV<V<Object>>,
            TupleV<V<Object>>,
            TupleV<V<Object>>,
            (),
            List1RequiredOptimizationReducer,
        >(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            done,
            &TupleV::<V<Object>>::from_u_2::<V<JSReceiver>, JSReceiver>(
                AssemblerOpInterfaceTurbolevEarlyLoweringReducer::call_builtin_context_to_object(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    V::<Context>::from_v::<NativeContext>(
                        AssemblerOpInterfaceTurbolevEarlyLoweringReducer::heap_constant::<
                            NativeContext,
                            ValueNumberingReducer<AssemblerOpInterfaceTurbolevEarlyLoweringReducer>,
                            EmitProjectionReducer<
                                ValueNumberingReducer<AssemblerOpInterfaceTurbolevEarlyLoweringReducer>,
                            >,
                            BlockOriginTrackingReducer,
                            AssemblerTurbolevEarlyLoweringReducer,
                        >(
                            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                            NativeContextRef::object(&ConvertReceiver::native_context(node)),
                        ),
                    ),
                    &ToObjectArguments {
                        input: V::<Object>::from_v::<JSPrimitive>(V::<JSPrimitive>::cast::<Object>(receiver)),
                    },
                ),
            ),
        );
        let result = AssemblerOpInterfaceTurbolevEarlyLoweringReducer::control_flow_helper_bind::<
            LabelBase<false, Object>,
            TupleBoolV<V<Object>>,
            List1RequiredOptimizationReducer,
            (),
            (),
        >(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)), done, SourceLocation::current_if_debug()
        )
        .parts()
        .1;
        Self::set_map(this, &raw mut (*node).base.base.base.base.base.base, V::<Any>::from_v::<Object>(result));
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_generator_restore_register(
        this: *mut Self,
        node: *mut GeneratorRestoreRegister,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let array =
            V::<FixedArray>::from_op_index(Self::map_input(this, GeneratorRestoreRegister::array_input(node), true));
        let result = AssemblerOpInterfaceTurbolevEarlyLoweringReducer::load_tagged_field::<Object>(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            V::<Object>::from_v::<FixedArray>(array),
            <TaggedArrayBase<FixedArray, Object>>::offset_of_element_at(GeneratorRestoreRegister::index(node)),
        );
        let stale =
            V::<HeapObject>::from_op_index(Self::map_input(this, GeneratorRestoreRegister::stale_input(node), true));
        AssemblerOpInterfaceTurbolevEarlyLoweringReducer::store_i32::<
            VariableReducer<
                RequiredOptimizationReducer<
                    EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceTurbolevEarlyLoweringReducer>>,
                >,
            >,
            (),
            ValueNumberingReducer<AssemblerOpInterfaceTurbolevEarlyLoweringReducer>,
            AssemblerTurbolevEarlyLoweringReducer,
            GraphEmitter<StackBottom<AssemblerTurbolevEarlyLoweringReducer, List1RequiredOptimizationReducer>>,
            ReducerBase<
                GraphEmitter<StackBottom<AssemblerTurbolevEarlyLoweringReducer, List1RequiredOptimizationReducer>>,
            >,
            BlockOriginTrackingReducer,
        >(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            array.base,
            stale.base,
            LoadOpKind::tagged_base(),
            MemoryRepresentation::tagged_pointer(),
            WriteBarrierKind::NoWriteBarrier,
            <TaggedArrayBase<FixedArray, Object>>::offset_of_element_at(GeneratorRestoreRegister::index(node)),
            false,
            TRUSTED_POINTER_NULL_TAG,
        );
        Self::set_map(this, &raw mut (*node).base.base, V::<Any>::from_v::<Object>(result));
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_assert_int32(
        this: *mut Self,
        node: *mut AssertInt32,
        p2: *const ProcessingState,
    ) -> ProcessResult {
        let mut negate_result = false;
        let cmp = Self::convert_int32_compare(
            this,
            AssertInt32::left_input(node),
            AssertInt32::right_input(node),
            AssertInt32::condition(node),
            &raw mut negate_result,
        );
        rt::object!(
            Label<LabelBase_2<false>>,
            abort = Label::<LabelBase_2<false>>::construct::<Self, AssemblerTurbolevEarlyLoweringReducer>(
                this,
                LabelBaseLikelyness::Unknown,
                SourceLocation::current_if_debug()
            )
        );
        rt::object!(
            Label<LabelBase_2<false>>,
            end = Label::<LabelBase_2<false>>::construct::<Self, AssemblerTurbolevEarlyLoweringReducer>(
                this,
                LabelBaseLikelyness::Unknown,
                SourceLocation::current_if_debug()
            )
        );
        if negate_result {
            AssemblerOpInterfaceTurbolevEarlyLoweringReducer::control_flow_helper_goto_if::<
                LabelBase_2<false>,
                tuple_0,
                tuple_0,
                tuple_0,
                (),
                (),
            >(
                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                ConditionWithHint::new(cmp, BranchHint::None),
                abort,
                rt::zeroed!(tuple_0),
            );
        } else {
            goto_if_not_2!(this, ConditionWithHint::new(cmp, BranchHint::None), abort);
        }
        goto_2!(this, end);
        AssemblerOpInterfaceTurbolevEarlyLoweringReducer::control_flow_helper_bind::<
            LabelBase_2<false>,
            TupleBool,
            (),
            (),
            (),
        >(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), abort, SourceLocation::current_if_debug())
        .parts();
        AssemblerOpInterfaceTurbolevEarlyLoweringReducer::runtime_abort::<
            ValueNumberingReducer<AssemblerOpInterfaceTurbolevEarlyLoweringReducer>,
            EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceTurbolevEarlyLoweringReducer>>,
            AssemblerTurbolevEarlyLoweringReducer,
            GraphEmitter<StackBottom<AssemblerTurbolevEarlyLoweringReducer, List1RequiredOptimizationReducer>>,
            ReducerBase<
                GraphEmitter<StackBottom<AssemblerTurbolevEarlyLoweringReducer, List1RequiredOptimizationReducer>>,
            >,
            BlockOriginTrackingReducer,
        >(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), AssertInt32::reason(node));
        AssemblerOpInterfaceTurbolevEarlyLoweringReducer::control_flow_helper_bind::<
            LabelBase_2<false>,
            TupleBool,
            (),
            (),
            (),
        >(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), end, SourceLocation::current_if_debug())
        .parts();
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_assert_range_int32(
        this: *mut Self,
        node: *mut AssertRangeInt32,
        p2: *const ProcessingState,
    ) -> ProcessResult {
        check!(AssertRangeInt32::range(node).is_int32(), c"node->range().IsInt32()");
        check!(!AssertRangeInt32::range(node).is_all(), c"!node->range().is_all()");
        check!(!AssertRangeInt32::range(node).is_empty(), c"!node->range().is_empty()");
        rt::object!(
            Label<LabelBase_2<false>>,
            abort = Label::<LabelBase_2<false>>::construct::<Self, AssemblerTurbolevEarlyLoweringReducer>(
                this,
                LabelBaseLikelyness::Unknown,
                SourceLocation::current_if_debug()
            )
        );
        rt::object!(
            Label<LabelBase_2<false>>,
            end = Label::<LabelBase_2<false>>::construct::<Self, AssemblerTurbolevEarlyLoweringReducer>(
                this,
                LabelBaseLikelyness::Unknown,
                SourceLocation::current_if_debug()
            )
        );
        let value = V::<Word32>::from_op_index(Self::map_input(
            this,
            NodeBase::input_mut(&raw mut (*node).base.base.base.base.base, 0),
            true,
        ));
        goto_if_not_2!(
            this,
            ConditionWithHint::new(
                AssemblerOpInterfaceTurbolevEarlyLoweringReducer::int32_less_than_or_equal(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    ConstOrV::<Word32, u32>::from_v(value),
                    ConstOrV::<Word32, u32>::new(*optional::<isize>::deref_move(&mut Range::max(
                        &AssertRangeInt32::range(node)
                    )) as u32)
                ),
                BranchHint::None
            ),
            abort
        );
        goto_if_not_2!(
            this,
            ConditionWithHint::new(
                AssemblerOpInterfaceTurbolevEarlyLoweringReducer::int32_less_than_or_equal(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    ConstOrV::<Word32, u32>::new(*optional::<isize>::deref_move(&mut Range::min(
                        &AssertRangeInt32::range(node)
                    )) as u32),
                    ConstOrV::<Word32, u32>::from_v(value)
                ),
                BranchHint::None
            ),
            abort
        );
        goto_2!(this, end);
        AssemblerOpInterfaceTurbolevEarlyLoweringReducer::control_flow_helper_bind::<
            LabelBase_2<false>,
            TupleBool,
            (),
            (),
            (),
        >(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), abort, SourceLocation::current_if_debug())
        .parts();
        AssemblerOpInterfaceTurbolevEarlyLoweringReducer::runtime_abort::<
            ValueNumberingReducer<AssemblerOpInterfaceTurbolevEarlyLoweringReducer>,
            EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceTurbolevEarlyLoweringReducer>>,
            AssemblerTurbolevEarlyLoweringReducer,
            GraphEmitter<StackBottom<AssemblerTurbolevEarlyLoweringReducer, List1RequiredOptimizationReducer>>,
            ReducerBase<
                GraphEmitter<StackBottom<AssemblerTurbolevEarlyLoweringReducer, List1RequiredOptimizationReducer>>,
            >,
            BlockOriginTrackingReducer,
        >(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), AbortReason::UnexpectedValue);
        AssemblerOpInterfaceTurbolevEarlyLoweringReducer::control_flow_helper_bind::<
            LabelBase_2<false>,
            TupleBool,
            (),
            (),
            (),
        >(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), end, SourceLocation::current_if_debug())
        .parts();
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_assert_range_float64(
        this: *mut Self,
        node: *mut AssertRangeFloat64,
        p2: *const ProcessingState,
    ) -> ProcessResult {
        check!(!AssertRangeFloat64::range(node).is_all(), c"!node->range().is_all()");
        check!(!AssertRangeFloat64::range(node).is_empty(), c"!node->range().is_empty()");
        rt::object!(
            Label<LabelBase_2<false>>,
            abort = Label::<LabelBase_2<false>>::construct::<Self, AssemblerTurbolevEarlyLoweringReducer>(
                this,
                LabelBaseLikelyness::Unknown,
                SourceLocation::current_if_debug()
            )
        );
        rt::object!(
            Label<LabelBase_2<false>>,
            end = Label::<LabelBase_2<false>>::construct::<Self, AssemblerTurbolevEarlyLoweringReducer>(
                this,
                LabelBaseLikelyness::Unknown,
                SourceLocation::current_if_debug()
            )
        );
        let value = V::<Float64>::from_op_index(Self::map_input(
            this,
            NodeBase::input_mut(&raw mut (*node).base.base.base.base.base, 0),
            true,
        ));
        let mut max = Range::max(&AssertRangeFloat64::range(node));
        if max.to_bool() {
            goto_if_not_2!(
                this,
                ConditionWithHint::new(
                    AssemblerOpInterfaceTurbolevEarlyLoweringReducer::float64_less_than_or_equal(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                        ConstOrV::<Float64, f64>::from_v(value),
                        ConstOrV::<Float64, f64>::new(*optional::<isize>::deref_mut(&raw mut max) as f64)
                    ),
                    BranchHint::None
                ),
                abort
            );
        }
        let mut min = Range::min(&AssertRangeFloat64::range(node));
        if min.to_bool() {
            goto_if_not_2!(
                this,
                ConditionWithHint::new(
                    AssemblerOpInterfaceTurbolevEarlyLoweringReducer::float64_less_than_or_equal(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                        ConstOrV::<Float64, f64>::new(*optional::<isize>::deref_mut(&raw mut min) as f64),
                        ConstOrV::<Float64, f64>::from_v(value)
                    ),
                    BranchHint::None
                ),
                abort
            );
        }
        goto_2!(this, end);
        AssemblerOpInterfaceTurbolevEarlyLoweringReducer::control_flow_helper_bind::<
            LabelBase_2<false>,
            TupleBool,
            (),
            (),
            (),
        >(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), abort, SourceLocation::current_if_debug())
        .parts();
        AssemblerOpInterfaceTurbolevEarlyLoweringReducer::runtime_abort::<
            ValueNumberingReducer<AssemblerOpInterfaceTurbolevEarlyLoweringReducer>,
            EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceTurbolevEarlyLoweringReducer>>,
            AssemblerTurbolevEarlyLoweringReducer,
            GraphEmitter<StackBottom<AssemblerTurbolevEarlyLoweringReducer, List1RequiredOptimizationReducer>>,
            ReducerBase<
                GraphEmitter<StackBottom<AssemblerTurbolevEarlyLoweringReducer, List1RequiredOptimizationReducer>>,
            >,
            BlockOriginTrackingReducer,
        >(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), AbortReason::UnexpectedValue);
        AssemblerOpInterfaceTurbolevEarlyLoweringReducer::control_flow_helper_bind::<
            LabelBase_2<false>,
            TupleBool,
            (),
            (),
            (),
        >(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), end, SourceLocation::current_if_debug())
        .parts();
        ProcessResult::Continue
    }
}

impl GraphBuildingNodeProcessor {
    #[inline]
    pub unsafe fn float64_to_tagged(
        this: *mut Self,
        input: V<Float64>,
        conversion_mode: NumberConversionMode,
    ) -> V<Number> {
        // Float64ToTagged's conversion mode is used to control whether integer
        // floats should be converted to Smis or to HeapNumbers: CanonicalizeSmi
        // means that they can be converted to Smis, and otherwise they should
        // remain HeapNumbers.
        let kind: ConvertUntaggedToJSPrimitiveOpJSPrimitiveKind =
            if matches!(conversion_mode, NumberConversionMode::CanonicalizeSmi) {
                ConvertUntaggedToJSPrimitiveOpJSPrimitiveKind::Number
            } else {
                ConvertUntaggedToJSPrimitiveOpJSPrimitiveKind::HeapNumber
            };
        V::cast::<JSPrimitive>(AssemblerOpInterfaceTurbolevEarlyLoweringReducer::convert_untagged_to_js_primitive::<
            ValueNumberingReducer<AssemblerOpInterfaceTurbolevEarlyLoweringReducer>,
            EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceTurbolevEarlyLoweringReducer>>,
            AssemblerTurbolevEarlyLoweringReducer,
            GraphEmitter<StackBottom<AssemblerTurbolevEarlyLoweringReducer, List1RequiredOptimizationReducer>>,
            ReducerBase<
                GraphEmitter<StackBottom<AssemblerTurbolevEarlyLoweringReducer, List1RequiredOptimizationReducer>>,
            >,
            BlockOriginTrackingReducer,
        >(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            V::<Untagged>::from_v::<Float64>(input),
            kind,
            RegisterRepresentation::float64(),
            ConvertUntaggedToJSPrimitiveOpInputInterpretation::Double,
            CheckForMinusZeroMode::CheckForMinusZero,
        ))
    }

    #[inline]
    pub unsafe fn holey_float64_to_tagged(
        this: *mut Self,
        input: V<Float64>,
        conversion_mode: NumberConversionMode,
    ) -> V<Union3<Smi, HeapNumber, Undefined>> {
        rt::object!(
            Label<LabelBaseSmi>,
            done = Label::<LabelBaseSmi>::construct::<Self, AssemblerTurbolevEarlyLoweringReducer>(
                this,
                LabelBaseLikelyness::Unknown,
                SourceLocation::current_if_debug()
            )
        );
        if matches!(conversion_mode, NumberConversionMode::CanonicalizeSmi) {
            // convert_untagged_to_js_primitive cannot at the same time canonicalize smis
            // and handle holes. We thus manually insert a smi check when the
            // conversion_mode is canonicalize_smi.
            {
                let mut state = rt::room!(ControlFlowHelperIfStateTurbolevEarlyLoweringReducer);
                let mut iteration: i32 = 0;
                let mut bound = false as i32;
                while iteration < 3 {
                    if iteration == 2 {
                        AssemblerOpInterfaceTurbolevEarlyLoweringReducer::control_flow_helper_end_if(
                            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                            &raw mut state,
                        );
                    } else if iteration == 0 && {
                        bound = AssemblerOpInterfaceTurbolevEarlyLoweringReducer::control_flow_helper_bind_if(
                            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                            ConditionWithHint::new(
                                AssemblerOpInterfaceTurbolevEarlyLoweringReducer::float64_is_smi(
                                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                    input,
                                ),
                                BranchHint::None,
                            ),
                            &raw mut state,
                        ) as i32;
                        bound
                    } != 0
                    {
                        let as_int32 = AssemblerOpInterfaceTurbolevEarlyLoweringReducer::truncate_float64_to_int32_overflow_undefined_2(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Float64, f64>::from_v(input));
                        let as_smi = V::<Smi>::cast::<JSPrimitive>(
                            AssemblerOpInterfaceTurbolevEarlyLoweringReducer::convert_untagged_to_js_primitive::<
                                ValueNumberingReducer<AssemblerOpInterfaceTurbolevEarlyLoweringReducer>,
                                EmitProjectionReducer<
                                    ValueNumberingReducer<AssemblerOpInterfaceTurbolevEarlyLoweringReducer>,
                                >,
                                AssemblerTurbolevEarlyLoweringReducer,
                                GraphEmitter<
                                    StackBottom<
                                        AssemblerTurbolevEarlyLoweringReducer,
                                        List1RequiredOptimizationReducer,
                                    >,
                                >,
                                ReducerBase<
                                    GraphEmitter<
                                        StackBottom<
                                            AssemblerTurbolevEarlyLoweringReducer,
                                            List1RequiredOptimizationReducer,
                                        >,
                                    >,
                                >,
                                BlockOriginTrackingReducer,
                            >(
                                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                V::<Untagged>::from_v::<Word32>(as_int32),
                                ConvertUntaggedToJSPrimitiveOpJSPrimitiveKind::Smi,
                                RegisterRepresentation::word32(),
                                ConvertUntaggedToJSPrimitiveOpInputInterpretation::Signed,
                                CheckForMinusZeroMode::DontCheckForMinusZero,
                            ),
                        );
                        AssemblerOpInterfaceTurbolevEarlyLoweringReducer::control_flow_helper_goto::<
                            LabelBaseSmi,
                            *const TupleSmiUnion,
                            TupleSmiUnion,
                            TupleSmiUnion,
                            (),
                            List1RequiredOptimizationReducer,
                        >(
                            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                            done,
                            &TupleSmiUnion::from_u_2::<V<Smi>, Smi>(as_smi),
                        );
                    }
                    if bound != 0 {
                        AssemblerOpInterfaceTurbolevEarlyLoweringReducer::control_flow_helper_finish_if_block(
                            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                            &raw mut state,
                        );
                    }
                    bound = false as i32;
                    iteration += 1;
                }
            }
        }
        // V8_ENABLE_UNDEFINED_DOUBLE
        let as_obj = V::<Union3<Smi, HeapNumber, Undefined>>::cast::<JSPrimitive>(
            AssemblerOpInterfaceTurbolevEarlyLoweringReducer::convert_untagged_to_js_primitive::<
                ValueNumberingReducer<AssemblerOpInterfaceTurbolevEarlyLoweringReducer>,
                EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceTurbolevEarlyLoweringReducer>>,
                AssemblerTurbolevEarlyLoweringReducer,
                GraphEmitter<StackBottom<AssemblerTurbolevEarlyLoweringReducer, List1RequiredOptimizationReducer>>,
                ReducerBase<
                    GraphEmitter<StackBottom<AssemblerTurbolevEarlyLoweringReducer, List1RequiredOptimizationReducer>>,
                >,
                BlockOriginTrackingReducer,
            >(
                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                V::<Untagged>::from_v::<Float64>(input),
                ConvertUntaggedToJSPrimitiveOpJSPrimitiveKind::HeapNumberOrUndefined,
                RegisterRepresentation::float64(),
                ConvertUntaggedToJSPrimitiveOpInputInterpretation::DoubleOrUndefinedOrHole,
                CheckForMinusZeroMode::CheckForMinusZero,
            ),
        );
        if LabelBaseSmi::has_incoming_jump(done as *const LabelBaseSmi) {
            AssemblerOpInterfaceTurbolevEarlyLoweringReducer::control_flow_helper_goto::<
                LabelBaseSmi,
                *const TupleSmiUnion,
                TupleSmiUnion,
                TupleSmiUnion,
                (),
                List1RequiredOptimizationReducer,
            >(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), done, &TupleSmiUnion::from_u(as_obj));
            let result =
                AssemblerOpInterfaceTurbolevEarlyLoweringReducer::control_flow_helper_bind::<
                    LabelBaseSmi,
                    TupleBoolSmi,
                    List1RequiredOptimizationReducer,
                    (),
                    (),
                >(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)), done, SourceLocation::current_if_debug()
                )
                .parts()
                .1;
            result
        } else {
            // Avoid creating a new block if {as_obj} is the only possible return
            // value.
            as_obj
        }
    }

    /// TODO(dmercadier): Using a Branch would open more optimization opportunities
    /// for BranchElimination compared to using a Select. However, in most cases,
    /// Maglev should avoid materializing JS booleans, so there is a good chance
    /// that it we actually need to do it, it's because we have to, and
    /// BranchElimination probably cannot help. Thus, using a Select rather than a
    /// Branch leads to smaller graphs, which is generally beneficial. Still, once
    /// the graph builder is finished, we should evaluate whether Select or Branch
    /// is the best choice here.
    #[inline]
    pub unsafe fn convert_word32_to_js_bool(this: *mut Self, b: V<Word32>, flip: bool) -> V<Boolean> {
        let mut true_idx =
            V::<Boolean>::from_v::<True>(AssemblerOpInterfaceTurbolevEarlyLoweringReducer::heap_constant::<
                True,
                ValueNumberingReducer<AssemblerOpInterfaceTurbolevEarlyLoweringReducer>,
                EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceTurbolevEarlyLoweringReducer>>,
                BlockOriginTrackingReducer,
                AssemblerTurbolevEarlyLoweringReducer,
            >(
                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                FactoryBase::<LocalFactory>::true_value((*this).local_factory as *mut FactoryBase<LocalFactory>),
            ));
        let mut false_idx =
            V::<Boolean>::from_v::<False>(AssemblerOpInterfaceTurbolevEarlyLoweringReducer::heap_constant::<
                False,
                ValueNumberingReducer<AssemblerOpInterfaceTurbolevEarlyLoweringReducer>,
                EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceTurbolevEarlyLoweringReducer>>,
                BlockOriginTrackingReducer,
                AssemblerTurbolevEarlyLoweringReducer,
            >(
                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                FactoryBase::<LocalFactory>::false_value((*this).local_factory as *mut FactoryBase<LocalFactory>),
            ));
        if flip {
            swap_mut::<V<Boolean>>(&raw mut true_idx, &raw mut false_idx);
        }
        AssemblerOpInterfaceTurbolevEarlyLoweringReducer::select::<
            Boolean,
            Boolean,
            MachineOptimizationReducerGraphEmitter,
            ValueNumberingReducer<AssemblerOpInterfaceTurbolevEarlyLoweringReducer>,
            AssemblerTurbolevEarlyLoweringReducer,
            GraphEmitter<StackBottom<AssemblerTurbolevEarlyLoweringReducer, List1RequiredOptimizationReducer>>,
            ReducerBase<
                GraphEmitter<StackBottom<AssemblerTurbolevEarlyLoweringReducer, List1RequiredOptimizationReducer>>,
            >,
            BlockOriginTrackingReducer,
        >(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            ConstOrV::<Word32, u32>::from_v(b),
            true_idx,
            false_idx,
            RegisterRepresentation::tagged(),
            BranchHint::None,
            SelectOpImplementation::ForceBranch,
        )
    }

    #[inline]
    pub unsafe fn convert_word_ptr_to_js_bool(this: *mut Self, b: V<Word64>, flip: bool) -> V<Boolean> {
        let mut true_idx =
            V::<Boolean>::from_v::<True>(AssemblerOpInterfaceTurbolevEarlyLoweringReducer::heap_constant::<
                True,
                ValueNumberingReducer<AssemblerOpInterfaceTurbolevEarlyLoweringReducer>,
                EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceTurbolevEarlyLoweringReducer>>,
                BlockOriginTrackingReducer,
                AssemblerTurbolevEarlyLoweringReducer,
            >(
                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                FactoryBase::<LocalFactory>::true_value((*this).local_factory as *mut FactoryBase<LocalFactory>),
            ));
        let mut false_idx =
            V::<Boolean>::from_v::<False>(AssemblerOpInterfaceTurbolevEarlyLoweringReducer::heap_constant::<
                False,
                ValueNumberingReducer<AssemblerOpInterfaceTurbolevEarlyLoweringReducer>,
                EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceTurbolevEarlyLoweringReducer>>,
                BlockOriginTrackingReducer,
                AssemblerTurbolevEarlyLoweringReducer,
            >(
                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                FactoryBase::<LocalFactory>::false_value((*this).local_factory as *mut FactoryBase<LocalFactory>),
            ));
        if flip {
            swap_mut::<V<Boolean>>(&raw mut true_idx, &raw mut false_idx);
        }
        AssemblerOpInterfaceTurbolevEarlyLoweringReducer::select::<
            Boolean,
            Boolean,
            MachineOptimizationReducerGraphEmitter,
            ValueNumberingReducer<AssemblerOpInterfaceTurbolevEarlyLoweringReducer>,
            AssemblerTurbolevEarlyLoweringReducer,
            GraphEmitter<StackBottom<AssemblerTurbolevEarlyLoweringReducer, List1RequiredOptimizationReducer>>,
            ReducerBase<
                GraphEmitter<StackBottom<AssemblerTurbolevEarlyLoweringReducer, List1RequiredOptimizationReducer>>,
            >,
            BlockOriginTrackingReducer,
        >(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            ConstOrV::<Word32, u32>::from_v(AssemblerOpInterfaceTurbolevEarlyLoweringReducer::word_ptr_equal(
                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                ConstOrV::<Word64, usize>::from_v(b),
                ConstOrV::<Word64, usize>::new(0),
            )),
            false_idx,
            true_idx,
            RegisterRepresentation::tagged(),
            BranchHint::None,
            SelectOpImplementation::ForceBranch,
        )
    }
}
