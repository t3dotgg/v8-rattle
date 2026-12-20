// Copyright 2024 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/maglev/maglev-post-hoc-optimizations-processors.h

use crate::imports::cout;
use crate::lib::array::{array, array_0_2};
use crate::lib::initializer_list::initializer_list;
use crate::lib::map::{MapBoundsCheckInfo, MapInlinedAllocation, MapIteratorBoundsCheckInfo, __map_iterator, eq, ne};
use crate::lib::memory::allocator;
use crate::lib::optional::optional;
use crate::lib::ostream::{ostream, print_str, shl, shl_3, shl_stdout_stream};
use crate::lib::ranges::{eq_iterator, transform_view, transform_view_iterator};
use crate::lib::tree::{TreeIteratorInlinedAllocation, TreeNodeBoundsCheckInfo, TreeNodeInlinedAllocation};
use crate::lib::tuple::{
    Get, Get_2, apply_move_check_type, apply_move_move, apply_move_move_2, apply_tuple_3, tuple_0, tuple_1, tuple_2_2,
};
use crate::lib::type_traits::{CallWith2Opts, CallWith3Opts, CallWithOpts};
use crate::lib::utility::pair;
use crate::lib::vector::vector;
use crate::src::base::enum_set::UseRepresentationSet;
use crate::src::base::small_vector::{SmallVector, SmallVectorZoneAllocator};
use crate::src::base::threaded_list::{ThreadedListBase, ThreadedListBaseIterator};
use crate::src::codegen::bailout_reason::AbortReason;
use crate::src::compiler::feedback_source::FeedbackSource;
use crate::src::compiler::heap_refs::{HeapNumberRef, NameRef, ObjectRef};
use crate::src::copies::base::small_vector::INLINE_SIZE_8;
use crate::src::copies::lib::ostream::endl;
use crate::src::copies::lib::tuple::{TupleBool, TupleNameRef, TupleStringEqualInputMode, apply_try_cse_closure_2};
use crate::src::copies::maglev::maglev_known_node_aspects::{
    ADD_EXPRESSION_OP_ASSERT_PEELED, ADD_EXPRESSION_OP_CHECK_INSTANCE_TYPE,
    ADD_EXPRESSION_OP_FLOAT64_TO_SILENCED_FLOAT64, ADD_EXPRESSION_OP_STRING_EQUAL,
    ADD_EXPRESSION_OP_THROW_REFERENCE_ERROR_IF_TDZ_HOLE,
};
use crate::src::flags::flags::V8_FLAGS;
use crate::src::interpreter::bytecode_register::Register;
use crate::src::maglev::maglev_basic_block::BasicBlock;
use crate::src::maglev::maglev_cse::{
    FastHashCombine, Options, canonicalize_commutative, hash_node, hash_node_2, hash_node_check_instance_type,
    hash_node_float64_to_silenced_float64, hash_node_throw_reference_error_if_tdz_hole,
};
use crate::src::maglev::maglev_graph::Graph;
use crate::src::maglev::maglev_graph_labeller::{MaglevGraphLabeller, PrintNode, PrintNodeLabel, print_print_node_label};
use crate::src::maglev::maglev_graph_processor::{
    BlockProcessResult, ConstructMove, Destroy, Destroy_3, PostProcessBasicBlock, PostProcessBasicBlock_2,
    PostProcessGraph, PreProcessBasicBlock, PreProcessBasicBlock_2, ProcessAssumeType, ProcessCheckedSmiSizedInt32,
    ProcessNodeBase_2, ProcessResult, ProcessWithState_2, ProcessingState,
};
use crate::src::maglev::maglev_ir::{
    AllocationBlock, AssertCondition, AssertPeeled, AssumeType, CheckInstanceType, CheckInt32Condition,
    CheckInt32IsSmi, CheckSmi, CheckType, CheckTypedArrayBounds, CheckedSmiSizedInt32, Dead, DeoptFrame,
    EagerDeoptInfo, Eq, ExceptionHandlerInfo, Float64Constant, Float64ToSilencedFloat64, HeapConstant, InitialValue,
    InlinedAllocation, Input, Int32Constant, IsArrayLength, JumpLoop, LazyDeoptInfo, LoadTaggedField, NewConsString,
    Node, NodeBase, NodeBaseInputsClosure, Opcode, Phi, SmiConstant, StringEqual, StringEqualInputMode,
    ThrowReferenceErrorIfTdzHole, Uint32Constant, UnconditionalControlNode, UseRepresentation, ValueNode,
    ValueRepresentation, is_dead, is_dead_2, is_truncating_to_int32,
};
use crate::src::maglev::maglev_kna_processor::RecomputeKnownNodeAspectsProcessor;
use crate::src::maglev::maglev_known_node_aspects::KnownNodeAspects;
use crate::src::maglev::maglev_node_type::node_type;
use crate::src::numbers::conversions::{fast_d2_i, is_int32_double};
use crate::src::objects::instance_type::InstanceType;
use crate::src::objects::smi::Smi;
use crate::src::utils::boxed_float::Float64;
use crate::src::utils::ostreams::StdoutStream;
use crate::src::zone::zone::Zone;
use crate::src::zone::zone_containers::{
    SmallZoneVector, ZoneAbslFlatHashSetBasicBlock, ZoneAbslFlatHashSetPhi, ZoneAbslFlatHashSetValueNode, ZoneMap,
    ZoneVector,
};
use crate::third_party::abseil_cpp::absl::container::flat_hash_set::FlatHashSetPolicy;
use crate::third_party::abseil_cpp::absl::container::internal::container_memory::map_slot_type;
use crate::third_party::abseil_cpp::absl::container::internal::raw_hash_set::{
    RawHashSetBasicBlockBasicBlockFlatHashSetPolicy, RawHashSetDeoptFrame,
    RawHashSetIteratorDeoptFrameFlatHashMapPolicy, RawHashSetIteratorDeoptFrameFlatHashSetPolicy,
    RawHashSetPhiFlatHashSetPolicy, RawHashSetRegister, RawHashSetValueNodeValueNodeFlatHashSetPolicy,
    ne_const_iterator, raw_hash_set_const_iterator,
};
use crate::third_party::googletest::src::googlemock::include::gmock::internal::gmock_internal_utils;
#[cfg(not(feature = "libv8.so"))]
use crate::lib::type_traits::Call;
#[cfg(feature = "libv8.so")]
use crate::test_::cctest::test_api::Call;

/// Recomputes the use hints for all Phi nodes in the graph. This is
/// necessary after inlining, as the original use hints may be out of date.
/// For example, a Phi node in the caller's graph might now be used by a node
/// from the inlined function, and this new use needs to be recorded.
///
/// This processor first clears all existing use hints on all Phi nodes. Then,
/// it iterates through all nodes in the graph and re-calculates the use hints
/// for any Phi nodes that are used as inputs.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct RecomputePhiUseHintsProcessor {
    pub live_loop_phis: ZoneAbslFlatHashSetPhi,
}

impl RecomputePhiUseHintsProcessor {
    #[inline]
    pub unsafe fn new_move(other: *mut Self) -> Self {
        Self { live_loop_phis: ZoneAbslFlatHashSetPhi::new_move(&raw mut (*other).live_loop_phis) }
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { ZoneAbslFlatHashSetPhi::destroy(&raw mut (*this).live_loop_phis); }
}

rt::forward!(RecomputePhiUseHintsProcessor as Destroy_3: destroy(this: *mut Self) = Self::destroy);

impl RecomputePhiUseHintsProcessor {
    #[inline]
    pub unsafe fn construct(this: *mut Self, zone: *mut Zone) {
        ZoneAbslFlatHashSetPhi::construct(&raw mut (*this).live_loop_phis, zone, 0);
    }

    #[inline]
    pub unsafe fn post_process_graph(this: *mut Self, graph: *mut Graph) {
        // Record NonTruncated for Phis referenced by deopt frames, walking the
        // graph's deduplicated top-frame sets instead of every node's frame. This
        // uses the non-const for_each_input, which also unwraps the frames and moves
        // their deopt uses onto the unwrapped nodes, which unwrap_deopt_frames relies
        // on. Relies on every live top frame being registered there (the loop
        // peeler registers its cloned frames).
        let record_deopt_use = |input: *mut ValueNode| {
            let phi = NodeBase::try_cast_mut::<Phi, { NodeBase::OPCODE_OF_PHI as u16 }>(&raw mut (*input).base.base);
            if phi.is_null() {
                return;
            }
            Phi::record_use_repr_hint(
                phi,
                UseRepresentationSet { bits: -128, _of: std::marker::PhantomData },
                /* force_same_loop= */ false,
            );
            if V8_FLAGS.trace_maglev_phi_untagging.to_bool() {
                {
                    rt::temp!(t, StdoutStream);
                    StdoutStream::construct(t.p());
                    ostream::shl(
                        shl_stdout_stream::<UseRepresentationSet, UseRepresentation, i8>(
                            shl::<StdoutStream, 13>(
                                shl_3::<StdoutStream, *const PrintNodeLabel>(
                                    shl::<StdoutStream, 36>(
                                        shl::<StdoutStream, 17>(t.live(), rt::literal(b"[phi use hints] \0")),
                                        rt::literal(b"updating deopt-frame use hints for \0"),
                                    ),
                                    &PrintNodeLabel::new(&raw const (*phi).base.base),
                                ),
                                rt::literal(b": use_reprs=\0"),
                            ),
                            Phi::use_repr_hints(phi),
                        ) as *mut ostream,
                        Some(endl),
                    );
                }
            }
        };
        let range = Graph::eager_deopt_top_frames(graph);
        let mut begin = RawHashSetDeoptFrame::begin::<*mut DeoptFrame>(&raw const (*range).base.base);
        let end = RawHashSetDeoptFrame::end::<*mut DeoptFrame>(&raw const (*range).base.base);
        while ne_const_iterator::<RawHashSetIteratorDeoptFrameFlatHashSetPolicy>(&raw const begin, &raw const end) {
            {
                let top_frame = *raw_hash_set_const_iterator::<RawHashSetIteratorDeoptFrameFlatHashSetPolicy>::deref::<
                    *mut DeoptFrame,
                >(&raw const begin);
                rt::local!(info = EagerDeoptInfo::construct(Graph::zone(graph), top_frame, FeedbackSource::new()));
                EagerDeoptInfo::for_each_input(info, record_deopt_use);
            }
            raw_hash_set_const_iterator::<RawHashSetIteratorDeoptFrameFlatHashSetPolicy>::inc(&raw mut begin);
        }
        let range_2 = Graph::lazy_deopt_top_frames(graph);
        let mut begin_2 = RawHashSetRegister::begin::<map_slot_type<*mut DeoptFrame, pair<Register, i32>>>(
            &raw const (*range_2).base.base.base,
        );
        let end_2 = RawHashSetRegister::end::<map_slot_type<*mut DeoptFrame, pair<Register, i32>>>(
            &raw const (*range_2).base.base.base,
        );
        while ne_const_iterator::<RawHashSetIteratorDeoptFrameFlatHashMapPolicy>(&raw const begin_2, &raw const end_2) {
            {
                let pair { first: top_frame, second: result_location } = *raw_hash_set_const_iterator::<
                    RawHashSetIteratorDeoptFrameFlatHashMapPolicy,
                >::deref_2::<*mut DeoptFrame, pair<Register, i32>>(
                    &raw const begin_2
                );
                rt::local!(
                    info = LazyDeoptInfo::construct(
                        Graph::zone(graph),
                        top_frame,
                        result_location.first,
                        result_location.second,
                        FeedbackSource::new()
                    )
                );
                LazyDeoptInfo::for_each_input(info, record_deopt_use);
            }
            raw_hash_set_const_iterator::<RawHashSetIteratorDeoptFrameFlatHashMapPolicy>::inc(&raw mut begin_2);
        }
    }

    #[inline]
    pub unsafe fn post_process_basic_block(this: *mut Self, block: *mut BasicBlock) -> BlockProcessResult {
        BlockProcessResult::Continue
    }

    #[inline]
    pub unsafe fn pre_process_basic_block(this: *mut Self, block: *mut BasicBlock) -> BlockProcessResult {
        if !BasicBlock::has_phi(block) {
            return BlockProcessResult::Continue;
        }
        let phis = BasicBlock::phis(block);
        let is_loop_header = BasicBlock::is_loop(block);
        let mut it = <ThreadedListBase<Phi>>::begin_mut(phis);
        while !{
            let a = <ThreadedListBase<Phi>>::end_mut(phis);
            it.eq(a)
        } {
            if V8_FLAGS.trace_maglev_phi_untagging.to_bool() {
                {
                    rt::temp!(t, StdoutStream);
                    StdoutStream::construct(t.p());
                    ostream::shl(
                        shl_stdout_stream::<UseRepresentationSet, UseRepresentation, i8>(
                            shl::<StdoutStream, 26>(
                                shl_stdout_stream::<UseRepresentationSet, UseRepresentation, i8>(
                                    shl::<StdoutStream, 30>(
                                        shl_3::<StdoutStream, *const PrintNodeLabel>(
                                            shl::<StdoutStream, 24>(
                                                shl::<StdoutStream, 17>(t.live(), rt::literal(b"[phi use hints] \0")),
                                                rt::literal(b"cleaning use hints for \0"),
                                            ),
                                            &PrintNodeLabel::new(
                                                *<ThreadedListBaseIterator<Phi>>::deref(&raw mut it) as *const NodeBase
                                            ),
                                        ),
                                        rt::literal(b" previous values:  use_reprs=\0"),
                                    ),
                                    Phi::use_repr_hints(*<ThreadedListBaseIterator<Phi>>::deref(&raw mut it)),
                                ),
                                rt::literal(b" and same_loop_use_reprs=\0"),
                            ),
                            Phi::same_loop_use_repr_hints(*<ThreadedListBaseIterator<Phi>>::deref(&raw mut it)),
                        ) as *mut ostream,
                        Some(endl),
                    );
                }
            }
            Phi::clear_use_hints(<ThreadedListBaseIterator<Phi>>::arrow(&raw mut it));
            if is_loop_header {
                RawHashSetPhiFlatHashSetPolicy::insert_value(
                    &raw mut (*this).live_loop_phis.base.base,
                    <ThreadedListBaseIterator<Phi>>::deref(&raw mut it),
                );
            }
            <ThreadedListBaseIterator<Phi>>::inc(&raw mut it);
        }
        BlockProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process(this: *mut Self, node: *mut JumpLoop, state: *const ProcessingState) -> ProcessResult {
        let loop_header = UnconditionalControlNode::target(&raw const (*node).base.base.base.base);
        if !BasicBlock::has_phi(loop_header) {
            return ProcessResult::Continue;
        }
        let phis = BasicBlock::phis(loop_header);
        let mut it = <ThreadedListBase<Phi>>::begin_mut(phis);
        while !{
            let a = <ThreadedListBase<Phi>>::end_mut(phis);
            it.eq(a)
        } {
            let mut range = NodeBase::inputs_mut(<ThreadedListBaseIterator<Phi>>::arrow(&raw mut it) as *mut NodeBase);
            let mut begin = transform_view::<NodeBaseInputsClosure>::begin(&raw mut range);
            let end = transform_view::<NodeBaseInputsClosure>::end(&raw mut range);
            while !eq_iterator::<NodeBaseInputsClosure>(begin, end) {
                'next: {
                    let input = begin.deref::<Input, 0>();
                    if input.node().is_null() {
                        break 'next;
                    }
                    let input_phi = NodeBase::try_cast_mut::<Phi, { NodeBase::OPCODE_OF_PHI as u16 }>(
                        &raw mut (*input.node()).base.base,
                    );
                    if !input_phi.is_null() {
                        Phi::record_use_repr_hint(
                            input_phi,
                            Phi::use_repr_hints(*<ThreadedListBaseIterator<Phi>>::deref(&raw mut it)),
                            false,
                        );
                        if V8_FLAGS.trace_maglev_phi_untagging.to_bool() {
                            {
                                rt::temp!(t, StdoutStream);
                                StdoutStream::construct(t.p());
                                ostream::shl(
                                    shl_stdout_stream::<UseRepresentationSet, UseRepresentation, i8>(
                                        shl::<StdoutStream, 26>(
                                            shl_stdout_stream::<UseRepresentationSet, UseRepresentation, i8>(
                                                shl::<StdoutStream, 13>(
                                                    shl_3::<StdoutStream, *const PrintNodeLabel>(
                                                        shl::<StdoutStream, 24>(
                                                            shl::<StdoutStream, 17>(
                                                                t.live(),
                                                                rt::literal(b"[phi use hints] \0"),
                                                            ),
                                                            rt::literal(b"updating use hints for \0"),
                                                        ),
                                                        &PrintNodeLabel::new(&raw const (*input_phi).base.base),
                                                    ),
                                                    rt::literal(b": use_reprs=\0"),
                                                ),
                                                Phi::use_repr_hints(input_phi),
                                            ),
                                            rt::literal(b" and same_loop_use_reprs=\0"),
                                        ),
                                        Phi::same_loop_use_repr_hints(input_phi),
                                    ) as *mut ostream,
                                    Some(endl),
                                );
                            }
                        }
                    }
                }
                transform_view_iterator::<NodeBaseInputsClosure>::inc(&raw mut begin);
            }
            RawHashSetPhiFlatHashSetPolicy::erase::<*mut Phi, *mut Phi, FlatHashSetPolicy<*mut Phi>>(
                &raw mut (*this).live_loop_phis.base.base,
                <ThreadedListBaseIterator<Phi>>::deref(&raw mut it),
            );
            <ThreadedListBaseIterator<Phi>>::inc(&raw mut it);
        }
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_phi(this: *mut Self, node: *mut Phi, state: *const ProcessingState) -> ProcessResult {
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_check_smi(
        this: *mut Self,
        node: *mut CheckSmi,
        state: *const ProcessingState,
    ) -> ProcessResult {
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_assume_type(
        this: *mut Self,
        node: *mut AssumeType,
        state: *const ProcessingState,
    ) -> ProcessResult {
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_node_base(
        this: *mut Self,
        node: *mut NodeBase,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let value_node = NodeBase::try_cast_mut_value_node(node);
        if !value_node.is_null() {
            if ValueNode::use_count(value_node) == 0
                && !NodeBase::properties(&raw const (*value_node).base.base).is_required_when_unused()
            {
                return ProcessResult::Continue;
            }
        }
        let mut range = NodeBase::inputs_mut(node);
        let mut begin = transform_view::<NodeBaseInputsClosure>::begin(&raw mut range);
        let end = transform_view::<NodeBaseInputsClosure>::end(&raw mut range);
        while !eq_iterator::<NodeBaseInputsClosure>(begin, end) {
            'next: {
                let input = begin.deref::<Input, 0>();
                if input.node().is_null() {
                    break 'next;
                }
                let phi = NodeBase::try_cast_mut::<Phi, { NodeBase::OPCODE_OF_PHI as u16 }>(
                    &raw mut (*input.node()).base.base,
                );
                if !phi.is_null() {
                    let mut use_repr = UseRepresentation::Tagged;
                    if NodeBase::is_conversion(node) {
                        use_repr = Self::use_representation_from_value(
                            this,
                            ValueNode::value_representation(NodeBase::cast_mut::<ValueNode>(node)),
                        );
                    } else if NodeBase::is::<{ NodeBase::OPCODE_OF_RETURNED_VALUE as u16 }>(node) {
                        use_repr = Self::use_representation_from_value(
                            this,
                            ValueNode::value_representation(phi as *const ValueNode),
                        );
                    } else if is_truncating_to_int32(NodeBase::opcode(node)) {
                        use_repr = UseRepresentation::TruncatedInt32;
                    } else if NodeBase::is::<{ NodeBase::OPCODE_OF_NUMBER_TO_STRING as u16 }>(node) {
                        use_repr = UseRepresentation::TaggedForNumberToString;
                    } else if NodeBase::is::<{ NodeBase::OPCODE_OF_CHECKED_NUMBER_OR_ODDBALL_TO_UINT8_CLAMPED as u16 }>(
                        node,
                    ) || NodeBase::is::<
                        { NodeBase::OPCODE_OF_CHECKED_NUMBER_OR_ODDBALL_TO_HOLEY_FLOAT64 as u16 },
                    >(node)
                        || NodeBase::is::<{ NodeBase::OPCODE_OF_UNSAFE_NUMBER_OR_ODDBALL_TO_HOLEY_FLOAT64 as u16 }>(
                            node,
                        )
                    {
                        // These consume their input tagged, so is_conversion() is false and
                        // the use would otherwise default to kTagged, pinning the phi boxed.
                        // The two unboxers are how a holey-double element store consumes its
                        // value, so a phi feeding such a store can untag to holey_float64 and
                        // be stored raw instead of being boxed into a HeapNumber.
                        use_repr = UseRepresentation::HoleyFloat64;
                    }
                    Phi::record_use_repr_hint(
                        phi,
                        UseRepresentationSet::from_initializer_list(initializer_list::of(&[use_repr])),
                        RawHashSetPhiFlatHashSetPolicy::contains::<*mut Phi, *mut Phi, FlatHashSetPolicy<*mut Phi>>(
                            &raw const (*this).live_loop_phis.base.base,
                            &raw const phi,
                        ),
                    );
                    if V8_FLAGS.trace_maglev_phi_untagging.to_bool() {
                        {
                            rt::temp!(t, StdoutStream);
                            StdoutStream::construct(t.p());
                            ostream::shl(
                                shl_3::<StdoutStream, *const PrintNode>(
                                    shl::<StdoutStream, 23>(
                                        shl_stdout_stream::<UseRepresentationSet, UseRepresentation, i8>(
                                            shl::<StdoutStream, 26>(
                                                shl_stdout_stream::<UseRepresentationSet, UseRepresentation, i8>(
                                                    shl::<StdoutStream, 13>(
                                                        shl_3::<StdoutStream, *const PrintNodeLabel>(
                                                            shl::<StdoutStream, 24>(
                                                                shl::<StdoutStream, 17>(
                                                                    t.live(),
                                                                    rt::literal(b"[phi use hints] \0"),
                                                                ),
                                                                rt::literal(b"updating use hints for \0"),
                                                            ),
                                                            &PrintNodeLabel::new(&raw const (*phi).base.base),
                                                        ),
                                                        rt::literal(b": use_reprs=\0"),
                                                    ),
                                                    Phi::use_repr_hints(phi),
                                                ),
                                                rt::literal(b" and same_loop_use_reprs=\0"),
                                            ),
                                            Phi::same_loop_use_repr_hints(phi),
                                        ),
                                        rt::literal(b" after visiting input \0"),
                                    ),
                                    &PrintNode::new(node, false, false),
                                ) as *mut ostream,
                                Some(endl),
                            );
                        }
                    }
                }
            }
            transform_view_iterator::<NodeBaseInputsClosure>::inc(&raw mut begin);
        }
        // Deopt-frame uses are recorded in PostProcessGraph.
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn use_representation_from_value(this: *mut Self, repr: ValueRepresentation) -> UseRepresentation {
        match repr {
            ValueRepresentation::Int32 => UseRepresentation::Int32,
            ValueRepresentation::Uint32 => UseRepresentation::Uint32,
            ValueRepresentation::Float64 => UseRepresentation::Float64,
            ValueRepresentation::HoleyFloat64 => UseRepresentation::HoleyFloat64,
            _ => UseRepresentation::Tagged,
        }
    }
}

impl rt::Destroy for RecomputePhiUseHintsProcessor {
    #[inline(always)]
    unsafe fn destroy(this: *mut RecomputePhiUseHintsProcessor) { RecomputePhiUseHintsProcessor::destroy(this) }
}

rt::forward!(RecomputePhiUseHintsProcessor as PostProcessGraph: post_process_graph(this: *mut Self, graph: *mut Graph) = Self::post_process_graph);
rt::forward!(RecomputePhiUseHintsProcessor as PostProcessBasicBlock: post_process_basic_block(this: *mut Self, block: *mut BasicBlock) -> BlockProcessResult = Self::post_process_basic_block);
rt::forward!(RecomputePhiUseHintsProcessor as PreProcessBasicBlock: pre_process_basic_block(this: *mut Self, block: *mut BasicBlock) -> BlockProcessResult = Self::pre_process_basic_block);
rt::forward!(RecomputePhiUseHintsProcessor as ProcessAssumeType<JumpLoop>: process(this: *mut Self, node: *mut JumpLoop, state: *const ProcessingState) -> ProcessResult = Self::process);
rt::forward!(RecomputePhiUseHintsProcessor as ProcessAssumeType<Phi>: process(this: *mut Self, node: *mut Phi, state: *const ProcessingState) -> ProcessResult = Self::process_phi);
rt::forward!(RecomputePhiUseHintsProcessor as ProcessAssumeType<CheckSmi>: process(this: *mut Self, node: *mut CheckSmi, state: *const ProcessingState) -> ProcessResult = Self::process_check_smi);
rt::forward!(RecomputePhiUseHintsProcessor as ProcessAssumeType<AssumeType>: process(this: *mut Self, node: *mut AssumeType, state: *const ProcessingState) -> ProcessResult = Self::process_assume_type);
rt::forward!(RecomputePhiUseHintsProcessor as ProcessNodeBase_2: process(this: *mut Self, node: *mut NodeBase, state: *const ProcessingState) -> ProcessResult = Self::process_node_base);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AnyUseMarkingProcessor {
    pub stores_to_allocations: vector<*mut Node, allocator<*mut Node>>,
    pub drop_uses_stack: SmallVector<*mut ValueNode, 8>,
    pub run_maglev_escape_analysis: bool,
}

impl AnyUseMarkingProcessor {
    #[inline]
    pub unsafe fn construct_move(this: *mut Self, other: *mut Self) {
        (*this).stores_to_allocations =
            vector::<*mut Node, allocator<*mut Node>>::new_move(&raw mut (*other).stores_to_allocations);
        <SmallVector<*mut ValueNode, 8>>::construct_move_small_vector_move::<{ INLINE_SIZE_8 }>(
            &raw mut (*this).drop_uses_stack,
            &raw mut (*other).drop_uses_stack,
        );
        (*this).run_maglev_escape_analysis = (*other).run_maglev_escape_analysis;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        <SmallVector<*mut ValueNode, 8>>::destroy(&raw mut (*this).drop_uses_stack);
        vector::<*mut Node, allocator<*mut Node>>::destroy(&raw mut (*this).stores_to_allocations);
    }
}

rt::forward!(AnyUseMarkingProcessor as ConstructMove: construct_move(this: *mut Self, other: *mut Self) = Self::construct_move);
rt::forward!(AnyUseMarkingProcessor as Destroy: destroy(this: *mut Self) = Self::destroy);

impl AnyUseMarkingProcessor {
    /// TODO(victorgomes): extract the escape analysis to a separate processor.
    #[inline]
    pub unsafe fn construct(this: *mut Self, run_maglev_escape_analysis: bool) {
        (*this).stores_to_allocations = vector::<*mut Node, allocator<*mut Node>>::new();
        <SmallVector<*mut ValueNode, 8>>::construct::<{ INLINE_SIZE_8 }>(&raw mut (*this).drop_uses_stack);
        (*this).run_maglev_escape_analysis = run_maglev_escape_analysis;
    }

    #[inline]
    pub unsafe fn post_process_basic_block(this: *mut Self, block: *mut BasicBlock) -> BlockProcessResult {
        BlockProcessResult::Continue
    }

    #[inline]
    pub unsafe fn pre_process_basic_block(this: *mut Self, block: *mut BasicBlock) -> BlockProcessResult {
        BlockProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process<NodeT: Copy>(
        this: *mut Self,
        node: *mut NodeT,
        state: *const ProcessingState,
    ) -> ProcessResult {
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_2<NodeT: Copy>(
        this: *mut Self,
        node: *mut NodeT,
        state: *const ProcessingState,
    ) -> ProcessResult {
        if !ValueNode::is_used(node as *const ValueNode) {
            if !ValueNode::unused_inputs_were_visited(node as *const ValueNode) {
                Self::drop_input_uses_value_node(this, node as *mut ValueNode);
            }
            return ProcessResult::Remove;
        }
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_3<NodeT: Copy>(
        this: *mut Self,
        node: *mut NodeT,
        state: *const ProcessingState,
    ) -> ProcessResult {
        if NodeBase::is::<{ NodeBase::OPCODE_OF_INLINED_ALLOCATION as u16 }>(
            &raw const (*NodeBase::input_mut(node as *mut NodeBase, 0).node()).base.base,
        ) {
            vector::<*mut Node, allocator<*mut Node>>::push_back_move(
                &raw mut (*this).stores_to_allocations,
                node as *mut Node,
            );
        }
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_initial_value(
        this: *mut Self,
        node: *mut InitialValue,
        state: *const ProcessingState,
    ) -> ProcessResult {
        if !ValueNode::is_used(node as *const ValueNode) {
            if !ValueNode::unused_inputs_were_visited(node as *const ValueNode) {
                Self::drop_input_uses_value_node(this, node as *mut ValueNode);
            }
            InitialValue::mark_unused(node);
            return ProcessResult::Remove;
        }
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_dead(this: *mut Self, node: *mut Dead, state: *const ProcessingState) -> ProcessResult {
        ProcessResult::Remove
    }

    #[inline]
    pub unsafe fn post_process_graph(this: *mut Self, graph: *mut Graph) {
        if (*this).run_maglev_escape_analysis {
            Self::run_escape_analysis(this, graph);
            Self::drop_use_of_value_in_stores_to_captured_allocations(this);
        }
    }

    #[inline]
    pub unsafe fn escape_allocation(
        this: *mut Self,
        graph: *mut Graph,
        alloc_: *mut InlinedAllocation,
        deps: *mut SmallZoneVector<*mut InlinedAllocation, 2>,
    ) {
        if InlinedAllocation::has_been_analysed(alloc_) && InlinedAllocation::has_escaped(alloc_) {
            return;
        }
        InlinedAllocation::set_escaped(alloc_);
        for dep in rt::values(
            SmallVectorZoneAllocator::<*mut InlinedAllocation, 2>::begin_mut(
                deps as *mut SmallVectorZoneAllocator<*mut InlinedAllocation, 2>,
            ),
            SmallVectorZoneAllocator::<*mut InlinedAllocation, 2>::end_mut(
                deps as *mut SmallVectorZoneAllocator<*mut InlinedAllocation, 2>,
            ),
        ) {
            Self::escape_allocation(
                this,
                graph,
                dep,
                &raw mut (*__map_iterator::<TreeIteratorInlinedAllocation>::arrow(&MapInlinedAllocation::find_mut(
                    Graph::allocations_escape_map(graph) as *mut MapInlinedAllocation,
                    &raw const dep,
                )))
                .second,
            );
        }
    }

    #[inline]
    pub unsafe fn run_escape_analysis(this: *mut Self, graph: *mut Graph) {
        let range = Graph::allocations_escape_map(graph);
        let mut begin = MapInlinedAllocation::begin_mut(range as *mut MapInlinedAllocation);
        let end = MapInlinedAllocation::end_mut(range as *mut MapInlinedAllocation);
        while ne::<*mut InlinedAllocation, SmallZoneVector<*mut InlinedAllocation, 2>, TreeNodeInlinedAllocation>(
            begin, end,
        ) {
            'next: {
                let it = __map_iterator::<TreeIteratorInlinedAllocation>::deref(&raw const begin);
                let alloc_ = (*it).first;
                if InlinedAllocation::has_been_analysed(alloc_) {
                    break 'next;
                }
                // Check if all its uses are non escaping.
                if InlinedAllocation::has_escaping_uses(alloc_) {
                    // Escape this allocation and all its dependencies.
                    Self::escape_allocation(this, graph, alloc_, &raw mut (*it).second);
                } else {
                    // Try to capture the allocation. This can still change if a escaped
                    // allocation has this value as one of its dependencies.
                    InlinedAllocation::set_elided(alloc_);
                }
            }
            __map_iterator::<TreeIteratorInlinedAllocation>::inc(&raw mut begin);
        }
        // Check that we've reached a fixpoint.
    }

    #[inline]
    pub unsafe fn drop_use_of_value_in_stores_to_captured_allocations(this: *mut Self) {
        for node in rt::values(
            vector::<*mut Node, allocator<*mut Node>>::begin_mut(&raw mut (*this).stores_to_allocations).__i,
            vector::<*mut Node, allocator<*mut Node>>::end_mut(&raw mut (*this).stores_to_allocations).__i,
        ) {
            let alloc_ = NodeBase::cast_mut::<InlinedAllocation>(
                &raw mut (*NodeBase::input_mut(node as *mut NodeBase, 0).node()).base.base,
            );
            // Since we don't analyze if allocations will escape until a fixpoint,
            // this could drop an use of an allocation and turn it non-escaping.
            if InlinedAllocation::has_been_analysed(alloc_) && InlinedAllocation::has_been_elided(alloc_) {
                // Skip first input.
                let mut i: i32 = 1;
                while i < NodeBase::input_count(node as *const NodeBase) {
                    Self::drop_input_uses(this, NodeBase::input_mut(node as *mut NodeBase, i));
                    i += 1;
                }
            }
        }
    }

    #[inline]
    pub unsafe fn remove_use_and_push_if_unused(this: *mut Self, input: Input) {
        let input_node = input.node();
        if NodeBase::properties(&raw const (*input_node).base.base).is_required_when_unused()
            && !NodeBase::is::<{ NodeBase::OPCODE_OF_ARGUMENTS_ELEMENTS as u16 }>(&raw const (*input_node).base.base)
        {
            return;
        }
        ValueNode::remove_use(input_node);
        if !ValueNode::is_used(input_node) && !ValueNode::unused_inputs_were_visited(input_node) {
            ValueNode::mark_unused_inputs_visited(input_node);
            <SmallVector<*mut ValueNode, 8>>::push_back(&raw mut (*this).drop_uses_stack, input_node);
        }
    }

    #[inline]
    pub unsafe fn drain_drop_uses_stack(this: *mut Self) {
        while !<SmallVector<*mut ValueNode, 8>>::empty(&raw const (*this).drop_uses_stack) {
            let current = *<SmallVector<*mut ValueNode, 8>>::back_mut(&raw mut (*this).drop_uses_stack);
            <SmallVector<*mut ValueNode, 8>>::pop_back(&raw mut (*this).drop_uses_stack, 1);
            let mut range = NodeBase::inputs_mut(&raw mut (*current).base.base);
            let mut begin = transform_view::<NodeBaseInputsClosure>::begin(&raw mut range);
            let end = transform_view::<NodeBaseInputsClosure>::end(&raw mut range);
            while !eq_iterator::<NodeBaseInputsClosure>(begin, end) {
                let input = begin.deref::<Input, 0>();
                Self::remove_use_and_push_if_unused(this, input);
                transform_view_iterator::<NodeBaseInputsClosure>::inc(&raw mut begin);
            }
        }
    }

    #[inline]
    pub unsafe fn drop_input_uses(this: *mut Self, input: Input) {
        Self::remove_use_and_push_if_unused(this, input);
        Self::drain_drop_uses_stack(this);
    }

    #[inline]
    pub unsafe fn drop_input_uses_value_node(this: *mut Self, node: *mut ValueNode) {
        <SmallVector<*mut ValueNode, 8>>::push_back(&raw mut (*this).drop_uses_stack, node);
        ValueNode::mark_unused_inputs_visited(node);
        Self::drain_drop_uses_stack(this);
    }
}

impl rt::Destroy for AnyUseMarkingProcessor {
    #[inline(always)]
    unsafe fn destroy(this: *mut AnyUseMarkingProcessor) { AnyUseMarkingProcessor::destroy(this) }
}

rt::forward!(AnyUseMarkingProcessor as PostProcessBasicBlock: post_process_basic_block(this: *mut Self, block: *mut BasicBlock) -> BlockProcessResult = Self::post_process_basic_block);
rt::forward!(AnyUseMarkingProcessor as PreProcessBasicBlock: pre_process_basic_block(this: *mut Self, block: *mut BasicBlock) -> BlockProcessResult = Self::pre_process_basic_block);

impl<NodeT: Copy> ProcessWithState_2<NodeT, (), ()> for AnyUseMarkingProcessor {
    #[inline(always)]
    unsafe fn process(this: *mut Self, node: *mut NodeT, state: *const ProcessingState) -> ProcessResult {
        AnyUseMarkingProcessor::process::<NodeT>(this, node, state)
    }
}

rt::forward!(AnyUseMarkingProcessor as ProcessCheckedSmiSizedInt32<Dead>: process(this: *mut Self, node: *mut Dead, state: *const ProcessingState) -> ProcessResult = Self::process_dead);
rt::forward!(AnyUseMarkingProcessor as PostProcessGraph: post_process_graph(this: *mut Self, graph: *mut Graph) = Self::post_process_graph);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeadNodeSweepingProcessor {
    pub labeller: *mut MaglevGraphLabeller,
}

impl DeadNodeSweepingProcessor {
    #[inline]
    pub unsafe fn new() -> Self { Self { labeller: std::ptr::null_mut::<MaglevGraphLabeller>() } }

    #[inline]
    pub unsafe fn pre_process_graph(this: *mut Self, graph: *mut Graph) {
        if Graph::has_graph_labeller(graph) {
            (*this).labeller = Graph::graph_labeller(graph);
        }
    }

    #[inline]
    pub unsafe fn post_process_basic_block(this: *mut Self, block: *mut BasicBlock) -> BlockProcessResult {
        BlockProcessResult::Continue
    }

    #[inline]
    pub unsafe fn pre_process_basic_block(this: *mut Self, block: *mut BasicBlock) -> BlockProcessResult {
        BlockProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process(this: *mut Self, node: *mut AllocationBlock, state: *const ProcessingState) -> ProcessResult {
        // Note: this need to be done before ValueLocationConstraintProcessor, since
        // it access the allocation offsets.
        let mut size: i32 = 0;
        let range = AllocationBlock::allocation_list(node);
        let mut begin = <ThreadedListBase<InlinedAllocation>>::begin_mut(range);
        let end = <ThreadedListBase<InlinedAllocation>>::end_mut(range);
        while !begin.eq(end) {
            let alloc_ = *<ThreadedListBaseIterator<InlinedAllocation>>::deref(&raw mut begin);
            if !InlinedAllocation::has_been_analysed(alloc_) || InlinedAllocation::has_escaped(alloc_) {
                InlinedAllocation::set_offset(alloc_, size);
                size = size.wrapping_add(InlinedAllocation::size(alloc_) as i32);
            }
            <ThreadedListBaseIterator<InlinedAllocation>>::inc(&raw mut begin);
        }
        // ... and update its size.
        AllocationBlock::set_size(node, size);
        // If size is zero, then none of the inlined allocations have escaped, we
        // can remove the allocation block.
        if size == 0 {
            return ProcessResult::Remove;
        }
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_inlined_allocation(
        this: *mut Self,
        node: *mut InlinedAllocation,
        state: *const ProcessingState,
    ) -> ProcessResult {
        // Remove inlined allocation that became non-escaping.
        if InlinedAllocation::has_been_analysed(node) && InlinedAllocation::has_been_elided(node) {
            if V8_FLAGS.trace_maglev_escape_analysis.to_bool() {
                ostream::shl(
                    print_print_node_label(
                        print_str(cout.p(), c"* Removing allocation node ".as_ptr()),
                        &PrintNodeLabel::new(&raw const (*node).base.base.base.base.base.base),
                    ),
                    Some(endl),
                );
            }
            return ProcessResult::Remove;
        }
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_node<NodeT: Copy>(
        this: *mut Self,
        node: *mut NodeT,
        state: *const ProcessingState,
    ) -> ProcessResult {
        if Self::is_sweepable_dead_node_2::<NodeT>(node) {
            return ProcessResult::Remove;
        }
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_node_2<NodeT: Copy>(
        this: *mut Self,
        node: *mut NodeT,
        state: *const ProcessingState,
    ) -> ProcessResult {
        if Self::is_sweepable_dead_node_3::<NodeT>(node) {
            return ProcessResult::Remove;
        }
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_node_3<NodeT: Copy>(
        this: *mut Self,
        node: *mut NodeT,
        state: *const ProcessingState,
    ) -> ProcessResult {
        if V8_FLAGS.trace_maglev_escape_analysis.to_bool() && Self::is_sweepable_dead_node::<NodeT>(node) {
            let object = NodeBase::cast_mut::<InlinedAllocation>(
                &raw mut (*NodeBase::input_mut(node as *mut NodeBase, 0).node()).base.base,
            );
            ostream::shl(
                print_print_node_label(
                    print_str(
                        print_print_node_label(
                            print_str(cout.p(), c"* Removing store node ".as_ptr()),
                            &PrintNodeLabel::new(node as *const NodeBase),
                        ),
                        c" to allocation ".as_ptr(),
                    ),
                    &PrintNodeLabel::new(&raw const (*object).base.base.base.base.base.base),
                ),
                Some(endl),
            );
        }
        if Self::is_sweepable_dead_node::<NodeT>(node) {
            return ProcessResult::Remove;
        }
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn is_sweepable_dead_node_2<NodeT: Copy>(node: *mut NodeT) -> bool {
        if is_dead_2::<NodeT>(node) {
            return true;
        }
        false
    }

    #[inline]
    pub unsafe fn is_sweepable_dead_node_3<NodeT: Copy>(node: *mut NodeT) -> bool {
        if is_dead::<NodeT>(node) {
            return true;
        }
        false
    }

    #[inline]
    pub unsafe fn is_sweepable_dead_node<NodeT: Copy>(node: *mut NodeT) -> bool {
        if is_dead_2::<NodeT>(node) {
            return true;
        }
        let object = NodeBase::try_cast_mut::<InlinedAllocation, { NodeBase::OPCODE_OF_INLINED_ALLOCATION as u16 }>(
            &raw mut (*NodeBase::input_mut(node as *mut NodeBase, 0).node()).base.base,
        );
        if !object.is_null() {
            if !InlinedAllocation::has_been_analysed(object) {
                return false;
            }
            if !InlinedAllocation::has_escaped(object) {
                return true;
            }
        }
        false
    }
}

/// Tracks which exception handlers are reachable by collecting catch blocks
/// from throwing nodes. Unreachable exception handlers (and their successors)
/// are aborted and marked dead.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ReachableExceptionHandlerTracker {
    pub graph: *mut Graph,
    pub reachable_exception_handlers: ZoneAbslFlatHashSetBasicBlock,
}

impl ReachableExceptionHandlerTracker {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        ZoneAbslFlatHashSetBasicBlock::destroy(&raw mut (*this).reachable_exception_handlers);
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self, graph: *mut Graph) {
        (*this).graph = graph;
        ZoneAbslFlatHashSetBasicBlock::construct(&raw mut (*this).reachable_exception_handlers, Graph::zone(graph), 0);
    }

    #[inline]
    pub unsafe fn post_process_basic_block(this: *mut Self, block: *mut BasicBlock) -> BlockProcessResult {
        BlockProcessResult::Continue
    }

    #[inline]
    pub unsafe fn mark_reachable(this: *mut Self, block: *mut BasicBlock) {
        RawHashSetBasicBlockBasicBlockFlatHashSetPolicy::insert_value(
            &raw mut (*this).reachable_exception_handlers.base.base,
            &raw const block,
        );
    }

    #[inline]
    pub unsafe fn pre_process_basic_block(this: *mut Self, block: *mut BasicBlock) -> BlockProcessResult {
        // TODO(victorgomes): Support removing the unreachable blocks instead of
        // just skipping it.
        if BasicBlock::is_unreachable(block) {
            return Self::abort_block(this, block);
        }
        if BasicBlock::is_exception_handler_block(block) {
            if !Self::is_reachable(this, block) {
                return Self::abort_block(this, block);
            }
        }
        BlockProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process<NodeT: Copy>(
        this: *mut Self,
        node: *mut NodeT,
        state: *const ProcessingState,
    ) -> ProcessResult {
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_2<NodeT: Copy>(
        this: *mut Self,
        node: *mut NodeT,
        state: *const ProcessingState,
    ) -> ProcessResult {
        if ExceptionHandlerInfo::has_exception_handler(NodeBase::exception_handler_info_mut(node as *mut NodeBase))
            && !ExceptionHandlerInfo::should_lazy_deopt(NodeBase::exception_handler_info_mut(node as *mut NodeBase))
        {
            Self::mark_reachable(
                this,
                ExceptionHandlerInfo::catch_block(NodeBase::exception_handler_info_mut(node as *mut NodeBase)),
            );
        }
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn abort_block(this: *mut Self, block: *mut BasicBlock) -> BlockProcessResult {
        BasicBlock::overwrite_control_with_abort(block, AbortReason::Unreachable);
        BasicBlock::mark_dead(block);
        Graph::set_may_have_unreachable_blocks((*this).graph, true);
        BlockProcessResult::Skip
    }

    #[inline]
    pub unsafe fn is_reachable(this: *const Self, block: *mut BasicBlock) -> bool {
        RawHashSetBasicBlockBasicBlockFlatHashSetPolicy::contains::<
            *mut BasicBlock,
            *mut BasicBlock,
            FlatHashSetPolicy<*mut BasicBlock>,
        >(&raw const (*this).reachable_exception_handlers.base.base, &raw const block)
    }
}

impl rt::Destroy for ReachableExceptionHandlerTracker {
    #[inline(always)]
    unsafe fn destroy(this: *mut ReachableExceptionHandlerTracker) { ReachableExceptionHandlerTracker::destroy(this) }
}

rt::forward!(ReachableExceptionHandlerTracker as PostProcessBasicBlock_2: post_process_basic_block(this: *mut Self, block: *mut BasicBlock) -> BlockProcessResult = Self::post_process_basic_block);
rt::forward!(ReachableExceptionHandlerTracker as PreProcessBasicBlock_2: pre_process_basic_block(this: *mut Self, block: *mut BasicBlock) -> BlockProcessResult = Self::pre_process_basic_block);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CommonSubexpressionEliminationProcessor {
    pub kna_provider: *mut RecomputeKnownNodeAspectsProcessor,
}

impl CommonSubexpressionEliminationProcessor {
    #[inline]
    pub unsafe fn new(kna_provider: *mut RecomputeKnownNodeAspectsProcessor) -> Self { Self { kna_provider } }

    #[inline]
    pub unsafe fn pre_process_basic_block(this: *mut Self, block: *mut BasicBlock) -> BlockProcessResult {
        BlockProcessResult::Continue
    }

    #[inline]
    pub unsafe fn post_process_basic_block(this: *mut Self, block: *mut BasicBlock) -> BlockProcessResult {
        BlockProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process<NodeT: Copy>(
        this: *mut Self,
        node: *mut NodeT,
        state: *const ProcessingState,
    ) -> ProcessResult {
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_3<NodeT: Copy, const N: usize, const M: u16, const K: u16>(
        this: *mut Self,
        node: *mut NodeT,
        state: *const ProcessingState,
    ) -> ProcessResult {
        // A value node is CSE'd by overwriting it in place with an Identity to
        // its equivalent. The Identity stores the equivalent in input slot 0, so
        // a zero-input value cannot be eliminated here. Checks produce no value
        // and are just removed, so they stay eligible regardless of input count.
        // TODO(victorgomes): Support CSE of zero-input value nodes.
        Self::try_cse_3::<NodeT, N, M, K>(this, node)
    }

    #[inline]
    pub unsafe fn process_7<
        NodeT: Copy,
        const N: usize,
        T: Copy,
        U: Copy,
        const M: u16,
        V: Copy,
        W: Copy,
        X: Copy,
        const K: u16,
        const L: u16,
    >(
        this: *mut Self,
        node: *mut NodeT,
        state: *const ProcessingState,
    ) -> ProcessResult
    where
        *const NodeT: HashNode<N, T, U, M>,
        *const V: Eq<*const tuple_2_2<*const W, *const X>, ()>,
        NodeT: Options<V>,
        *mut V: Get<W, X> + Get_2<X, W>,
    {
        // A value node is CSE'd by overwriting it in place with an Identity to
        // its equivalent. The Identity stores the equivalent in input slot 0, so
        // a zero-input value cannot be eliminated here. Checks produce no value
        // and are just removed, so they stay eligible regardless of input count.
        // TODO(victorgomes): Support CSE of zero-input value nodes.
        Self::try_cse_6::<NodeT, N, T, U, M, V, W, X, K, L>(this, node)
    }

    #[inline]
    pub unsafe fn process_assert_peeled(
        this: *mut Self,
        node: *mut AssertPeeled,
        state: *const ProcessingState,
    ) -> ProcessResult {
        // A value node is CSE'd by overwriting it in place with an Identity to
        // its equivalent. The Identity stores the equivalent in input slot 0, so
        // a zero-input value cannot be eliminated here. Checks produce no value
        // and are just removed, so they stay eligible regardless of input count.
        // TODO(victorgomes): Support CSE of zero-input value nodes.
        Self::try_cse_assert_peeled(this, node)
    }

    #[inline]
    pub unsafe fn process_4<NodeT: Copy, const N: usize, T: Copy, U: Copy, const M: u16, V: Copy, const K: u16>(
        this: *mut Self,
        node: *mut NodeT,
        state: *const ProcessingState,
    ) -> ProcessResult
    where
        usize: FastHashCombine<*const U, *const U>,
        *mut T: gmock_internal_utils::Get<*mut U, U>,
        NodeT: Options<T>,
        *const T: Eq<*const tuple_1<*const U>, V>,
    {
        // A value node is CSE'd by overwriting it in place with an Identity to
        // its equivalent. The Identity stores the equivalent in input slot 0, so
        // a zero-input value cannot be eliminated here. Checks produce no value
        // and are just removed, so they stay eligible regardless of input count.
        // TODO(victorgomes): Support CSE of zero-input value nodes.
        Self::try_cse_2::<NodeT, N, T, U, M, V, K>(this, node)
    }

    #[inline]
    pub unsafe fn process_2<NodeT: Copy, const N: usize, const M: u16, const K: u16, const L: u16>(
        this: *mut Self,
        node: *mut NodeT,
        state: *const ProcessingState,
    ) -> ProcessResult
    where
        *mut TryCSEClosure<NodeT, array<*mut ValueNode, N>>:
            Apply<*mut NodeT, TryCSEClosure<NodeT, array<*mut ValueNode, N>>, tuple_0, K>,
    {
        // A value node is CSE'd by overwriting it in place with an Identity to
        // its equivalent. The Identity stores the equivalent in input slot 0, so
        // a zero-input value cannot be eliminated here. Checks produce no value
        // and are just removed, so they stay eligible regardless of input count.
        // TODO(victorgomes): Support CSE of zero-input value nodes.
        Self::try_cse::<NodeT, N, M, K, L>(this, node)
    }

    #[inline]
    pub unsafe fn process_5<NodeT: Copy, const N: usize, T: Copy, U: Copy, const M: u16, const K: u16>(
        this: *mut Self,
        node: *mut NodeT,
        state: *const ProcessingState,
    ) -> ProcessResult
    where
        usize: FastHashCombine<*const U, *const U>,
        *mut T: gmock_internal_utils::Get<*mut U, U>,
        NodeT: Options<T>,
        *const T: Eq<*const tuple_1<*const U>, ()>,
    {
        // A value node is CSE'd by overwriting it in place with an Identity to
        // its equivalent. The Identity stores the equivalent in input slot 0, so
        // a zero-input value cannot be eliminated here. Checks produce no value
        // and are just removed, so they stay eligible regardless of input count.
        // TODO(victorgomes): Support CSE of zero-input value nodes.
        Self::try_cse_5::<NodeT, N, T, U, M, K>(this, node)
    }

    #[inline]
    pub unsafe fn process_check_instance_type(
        this: *mut Self,
        node: *mut CheckInstanceType,
        state: *const ProcessingState,
    ) -> ProcessResult {
        // A value node is CSE'd by overwriting it in place with an Identity to
        // its equivalent. The Identity stores the equivalent in input slot 0, so
        // a zero-input value cannot be eliminated here. Checks produce no value
        // and are just removed, so they stay eligible regardless of input count.
        // TODO(victorgomes): Support CSE of zero-input value nodes.
        Self::try_cse_check_instance_type(this, node)
    }

    #[inline]
    pub unsafe fn process_8<NodeT: Copy, const N: u16, const M: u16>(
        this: *mut Self,
        node: *mut NodeT,
        state: *const ProcessingState,
    ) -> ProcessResult {
        // A value node is CSE'd by overwriting it in place with an Identity to
        // its equivalent. The Identity stores the equivalent in input slot 0, so
        // a zero-input value cannot be eliminated here. Checks produce no value
        // and are just removed, so they stay eligible regardless of input count.
        // TODO(victorgomes): Support CSE of zero-input value nodes.
        Self::try_cse_7::<NodeT, N, M>(this, node)
    }

    #[inline]
    pub unsafe fn process_6<NodeT: Copy, const N: u16, const M: u16>(
        this: *mut Self,
        node: *mut NodeT,
        state: *const ProcessingState,
    ) -> ProcessResult {
        // A value node is CSE'd by overwriting it in place with an Identity to
        // its equivalent. The Identity stores the equivalent in input slot 0, so
        // a zero-input value cannot be eliminated here. Checks produce no value
        // and are just removed, so they stay eligible regardless of input count.
        // TODO(victorgomes): Support CSE of zero-input value nodes.
        Self::try_cse_4::<NodeT, N, M>(this, node)
    }

    #[inline]
    pub unsafe fn process_float64_to_silenced_float64(
        this: *mut Self,
        node: *mut Float64ToSilencedFloat64,
        state: *const ProcessingState,
    ) -> ProcessResult {
        // A value node is CSE'd by overwriting it in place with an Identity to
        // its equivalent. The Identity stores the equivalent in input slot 0, so
        // a zero-input value cannot be eliminated here. Checks produce no value
        // and are just removed, so they stay eligible regardless of input count.
        // TODO(victorgomes): Support CSE of zero-input value nodes.
        Self::try_cse_float64_to_silenced_float64(this, node)
    }

    #[inline]
    pub unsafe fn process_string_equal(
        this: *mut Self,
        node: *mut StringEqual,
        state: *const ProcessingState,
    ) -> ProcessResult {
        // A value node is CSE'd by overwriting it in place with an Identity to
        // its equivalent. The Identity stores the equivalent in input slot 0, so
        // a zero-input value cannot be eliminated here. Checks produce no value
        // and are just removed, so they stay eligible regardless of input count.
        // TODO(victorgomes): Support CSE of zero-input value nodes.
        Self::try_cse_string_equal(this, node)
    }

    #[inline]
    pub unsafe fn process_throw_reference_error_if_tdz_hole(
        this: *mut Self,
        node: *mut ThrowReferenceErrorIfTdzHole,
        state: *const ProcessingState,
    ) -> ProcessResult {
        // A value node is CSE'd by overwriting it in place with an Identity to
        // its equivalent. The Identity stores the equivalent in input slot 0, so
        // a zero-input value cannot be eliminated here. Checks produce no value
        // and are just removed, so they stay eligible regardless of input count.
        // TODO(victorgomes): Support CSE of zero-input value nodes.
        Self::try_cse_throw_reference_error_if_tdz_hole(this, node)
    }

    #[inline]
    pub unsafe fn known_node_aspects(this: *mut Self) -> *mut KnownNodeAspects {
        RecomputeKnownNodeAspectsProcessor::known_node_aspects((*this).kna_provider)
    }

    #[inline]
    pub unsafe fn try_cse_3<NodeT: Copy, const N: usize, const M: u16, const K: u16>(
        this: *mut Self,
        node: *mut NodeT,
    ) -> ProcessResult {
        let mut inputs = rt::room::<array<*mut ValueNode, N>>();
        let mut i: i32 = 0;
        for input in rt::each(
            array::<*mut ValueNode, N>::begin_mut(&raw mut inputs).__i,
            array::<*mut ValueNode, N>::end_mut(&raw mut inputs).__i,
        ) {
            *input = ValueNode::unwrap_identities_mut(NodeBase::input_node_mut(node as *mut NodeBase, i));
            i = i.wrapping_add(1);
        }
        let mut hash = hash_node::<NodeT, array<*mut ValueNode, N>, M>(node, &raw mut inputs);
        let equivalent = apply_tuple_3::<
            *mut TryCSEClosure<NodeT, array<*mut ValueNode, N>>,
            *mut NodeT,
            TryCSEClosure<NodeT, array<*mut ValueNode, N>>,
            M,
        >(
            &mut TryCSEClosure::<NodeT, array<*mut ValueNode, N>> {
                this_: this,
                hash: &raw mut hash,
                inputs: &raw mut inputs,
                _of: std::marker::PhantomData,
            },
            NodeBase::options(node as *const NodeBase),
        );
        if !equivalent.is_null() {
            // Value nodes forward their uses to the equivalent via an Identity;
            // checks have no result, so a plain removal suffices.
            return ProcessResult::Remove;
        }
        KnownNodeAspects::add_expression::<NodeT, K>(Self::known_node_aspects(this), hash, node);
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn try_cse_6<
        NodeT: Copy,
        const N: usize,
        T: Copy,
        U: Copy,
        const M: u16,
        V: Copy,
        W: Copy,
        X: Copy,
        const K: u16,
        const L: u16,
    >(
        this: *mut Self,
        node: *mut NodeT,
    ) -> ProcessResult
    where
        *const NodeT: HashNode<N, T, U, M>,
        *const V: Eq<*const tuple_2_2<*const W, *const X>, ()>,
        NodeT: Options<V>,
        *mut V: Get<W, X> + Get_2<X, W>,
    {
        let mut inputs = rt::room::<array<*mut ValueNode, N>>();
        let mut i: i32 = 0;
        for input in rt::each(
            array::<*mut ValueNode, N>::begin_mut(&raw mut inputs).__i,
            array::<*mut ValueNode, N>::end_mut(&raw mut inputs).__i,
        ) {
            *input = ValueNode::unwrap_identities_mut(NodeBase::input_node_mut(node as *mut NodeBase, i));
            i = i.wrapping_add(1);
        }
        let mut hash = <*const NodeT as HashNode<N, T, U, M>>::hash_node(node, &raw mut inputs);
        let equivalent = apply_move_move_2::<TryCSEClosure<NodeT, array<*mut ValueNode, N>>, V, *mut NodeT, W, X, K, V>(
            &mut TryCSEClosure::<NodeT, array<*mut ValueNode, N>> {
                this_: this,
                hash: &raw mut hash,
                inputs: &raw mut inputs,
                _of: std::marker::PhantomData,
            },
            &mut <NodeT as Options<V>>::options(node),
        );
        if !equivalent.is_null() {
            // Value nodes forward their uses to the equivalent via an Identity;
            // checks have no result, so a plain removal suffices.
            return ProcessResult::Remove;
        }
        KnownNodeAspects::add_expression::<NodeT, L>(Self::known_node_aspects(this), hash, node);
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn try_cse_assert_peeled(this: *mut Self, node: *mut AssertPeeled) -> ProcessResult {
        rt::local!(inputs, array_0_2<*mut ValueNode>);
        let mut i: i32 = 0;
        for input in
            rt::each(array_0_2::<*mut ValueNode>::begin(inputs).__i, array_0_2::<*mut ValueNode>::end(inputs).__i)
        {
            *input = ValueNode::unwrap_identities_mut(NodeBase::input_node_mut(node as *mut NodeBase, i));
            i = i.wrapping_add(1);
        }
        let mut hash = hash_node_2::<
            AssertPeeled,
            array_0_2<*mut ValueNode>,
            TupleBool,
            bool,
            { NodeBase::OPCODE_OF_ASSERT_PEELED as u16 },
        >(node, inputs);
        let equivalent = apply_move_move::<
            TryCSEClosure<AssertPeeled, array_0_2<*mut ValueNode>>,
            TupleBool,
            *mut AssertPeeled,
            bool,
            { NodeBase::OPCODE_OF_ASSERT_PEELED as u16 },
            TupleBool,
            (),
        >(
            &mut TryCSEClosure::<AssertPeeled, array_0_2<*mut ValueNode>> {
                this_: this,
                hash: &raw mut hash,
                inputs,
                _of: std::marker::PhantomData,
            },
            &mut AssertPeeled::options(node),
        );
        if !equivalent.is_null() {
            // Value nodes forward their uses to the equivalent via an Identity;
            // checks have no result, so a plain removal suffices.
            return ProcessResult::Remove;
        }
        KnownNodeAspects::add_expression::<AssertPeeled, { ADD_EXPRESSION_OP_ASSERT_PEELED as u16 }>(
            Self::known_node_aspects(this),
            hash,
            node,
        );
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn try_cse_2<NodeT: Copy, const N: usize, T: Copy, U: Copy, const M: u16, V: Copy, const K: u16>(
        this: *mut Self,
        node: *mut NodeT,
    ) -> ProcessResult
    where
        usize: FastHashCombine<*const U, *const U>,
        *mut T: gmock_internal_utils::Get<*mut U, U>,
        NodeT: Options<T>,
        *const T: Eq<*const tuple_1<*const U>, V>,
    {
        let mut inputs = rt::room::<array<*mut ValueNode, N>>();
        let mut i: i32 = 0;
        for input in rt::each(
            array::<*mut ValueNode, N>::begin_mut(&raw mut inputs).__i,
            array::<*mut ValueNode, N>::end_mut(&raw mut inputs).__i,
        ) {
            *input = ValueNode::unwrap_identities_mut(NodeBase::input_node_mut(node as *mut NodeBase, i));
            i = i.wrapping_add(1);
        }
        let mut hash = hash_node_2::<NodeT, array<*mut ValueNode, N>, T, U, M>(node, &raw mut inputs);
        let equivalent = apply_move_move::<TryCSEClosure<NodeT, array<*mut ValueNode, N>>, T, *mut NodeT, U, M, T, V>(
            &mut TryCSEClosure::<NodeT, array<*mut ValueNode, N>> {
                this_: this,
                hash: &raw mut hash,
                inputs: &raw mut inputs,
                _of: std::marker::PhantomData,
            },
            &mut <NodeT as Options<T>>::options(node),
        );
        if !equivalent.is_null() {
            // Value nodes forward their uses to the equivalent via an Identity;
            // checks have no result, so a plain removal suffices.
            NodeBase::overwrite_with_identity_to(node as *mut NodeBase, equivalent as *mut ValueNode);
            return ProcessResult::Remove;
        }
        KnownNodeAspects::add_expression::<NodeT, K>(Self::known_node_aspects(this), hash, node);
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn try_cse<NodeT: Copy, const N: usize, const M: u16, const K: u16, const L: u16>(
        this: *mut Self,
        node: *mut NodeT,
    ) -> ProcessResult
    where
        *mut TryCSEClosure<NodeT, array<*mut ValueNode, N>>:
            Apply<*mut NodeT, TryCSEClosure<NodeT, array<*mut ValueNode, N>>, tuple_0, K>,
    {
        let mut inputs = rt::room::<array<*mut ValueNode, N>>();
        let mut i: i32 = 0;
        for input in rt::each(
            array::<*mut ValueNode, N>::begin_mut(&raw mut inputs).__i,
            array::<*mut ValueNode, N>::end_mut(&raw mut inputs).__i,
        ) {
            *input = ValueNode::unwrap_identities_mut(NodeBase::input_node_mut(node as *mut NodeBase, i));
            i = i.wrapping_add(1);
        }
        let mut hash = hash_node::<NodeT, array<*mut ValueNode, N>, M>(node, &raw mut inputs);
        let equivalent = <*mut TryCSEClosure<NodeT, array<*mut ValueNode, N>> as Apply<
            *mut NodeT,
            TryCSEClosure<NodeT, array<*mut ValueNode, N>>,
            tuple_0,
            K,
        >>::apply(
            &mut TryCSEClosure::<NodeT, array<*mut ValueNode, N>> {
                this_: this,
                hash: &raw mut hash,
                inputs: &raw mut inputs,
                _of: std::marker::PhantomData,
            },
            NodeBase::options(node as *const NodeBase),
        );
        if !equivalent.is_null() {
            // Value nodes forward their uses to the equivalent via an Identity;
            // checks have no result, so a plain removal suffices.
            NodeBase::overwrite_with_identity_to(node as *mut NodeBase, equivalent as *mut ValueNode);
            return ProcessResult::Remove;
        }
        KnownNodeAspects::add_expression::<NodeT, L>(Self::known_node_aspects(this), hash, node);
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn try_cse_5<NodeT: Copy, const N: usize, T: Copy, U: Copy, const M: u16, const K: u16>(
        this: *mut Self,
        node: *mut NodeT,
    ) -> ProcessResult
    where
        usize: FastHashCombine<*const U, *const U>,
        *mut T: gmock_internal_utils::Get<*mut U, U>,
        NodeT: Options<T>,
        *const T: Eq<*const tuple_1<*const U>, ()>,
    {
        let mut inputs = rt::room::<array<*mut ValueNode, N>>();
        let mut i: i32 = 0;
        for input in rt::each(
            array::<*mut ValueNode, N>::begin_mut(&raw mut inputs).__i,
            array::<*mut ValueNode, N>::end_mut(&raw mut inputs).__i,
        ) {
            *input = ValueNode::unwrap_identities_mut(NodeBase::input_node_mut(node as *mut NodeBase, i));
            i = i.wrapping_add(1);
        }
        let mut hash = hash_node_2::<NodeT, array<*mut ValueNode, N>, T, U, M>(node, &raw mut inputs);
        let equivalent = apply_move_move::<TryCSEClosure<NodeT, array<*mut ValueNode, N>>, T, *mut NodeT, U, M, T, ()>(
            &mut TryCSEClosure::<NodeT, array<*mut ValueNode, N>> {
                this_: this,
                hash: &raw mut hash,
                inputs: &raw mut inputs,
                _of: std::marker::PhantomData,
            },
            &mut <NodeT as Options<T>>::options(node),
        );
        if !equivalent.is_null() {
            // Value nodes forward their uses to the equivalent via an Identity;
            // checks have no result, so a plain removal suffices.
            return ProcessResult::Remove;
        }
        KnownNodeAspects::add_expression::<NodeT, K>(Self::known_node_aspects(this), hash, node);
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn try_cse_check_instance_type(this: *mut Self, node: *mut CheckInstanceType) -> ProcessResult {
        let mut inputs = rt::room!(array<*mut ValueNode, 1>);
        let mut i: i32 = 0;
        for input in rt::each(
            array::<*mut ValueNode, 1>::begin_mut(&raw mut inputs).__i,
            array::<*mut ValueNode, 1>::end_mut(&raw mut inputs).__i,
        ) {
            *input = ValueNode::unwrap_identities_mut(NodeBase::input_node_mut(node as *mut NodeBase, i));
            i = i.wrapping_add(1);
        }
        let mut hash = hash_node_check_instance_type(node, &raw mut inputs);
        let equivalent = apply_move_check_type::<TryCSEClosure<CheckInstanceType>, *mut CheckInstanceType>(
            &mut TryCSEClosure::<CheckInstanceType, array<*mut ValueNode, 1>> {
                this_: this,
                hash: &raw mut hash,
                inputs: &raw mut inputs,
                _of: std::marker::PhantomData,
            },
            &mut CheckInstanceType::options(node),
        );
        if !equivalent.is_null() {
            // Value nodes forward their uses to the equivalent via an Identity;
            // checks have no result, so a plain removal suffices.
            return ProcessResult::Remove;
        }
        KnownNodeAspects::add_expression::<CheckInstanceType, { ADD_EXPRESSION_OP_CHECK_INSTANCE_TYPE as u16 }>(
            Self::known_node_aspects(this),
            hash,
            node,
        );
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn try_cse_7<NodeT: Copy, const N: u16, const M: u16>(
        this: *mut Self,
        node: *mut NodeT,
    ) -> ProcessResult {
        rt::local!(inputs, array_0_2<*mut ValueNode>);
        let mut i: i32 = 0;
        for input in
            rt::each(array_0_2::<*mut ValueNode>::begin(inputs).__i, array_0_2::<*mut ValueNode>::end(inputs).__i)
        {
            *input = ValueNode::unwrap_identities_mut(NodeBase::input_node_mut(node as *mut NodeBase, i));
            i = i.wrapping_add(1);
        }
        let mut hash = hash_node::<NodeT, array_0_2<*mut ValueNode>, N>(node, inputs);
        let equivalent = apply_tuple_3::<
            *mut TryCSEClosure<NodeT, array_0_2<*mut ValueNode>>,
            *mut NodeT,
            TryCSEClosure<NodeT, array_0_2<*mut ValueNode>>,
            N,
        >(
            &mut TryCSEClosure::<NodeT, array_0_2<*mut ValueNode>> {
                this_: this,
                hash: &raw mut hash,
                inputs,
                _of: std::marker::PhantomData,
            },
            NodeBase::options(node as *const NodeBase),
        );
        if !equivalent.is_null() {
            // Value nodes forward their uses to the equivalent via an Identity;
            // checks have no result, so a plain removal suffices.
            return ProcessResult::Remove;
        }
        KnownNodeAspects::add_expression::<NodeT, M>(Self::known_node_aspects(this), hash, node);
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn try_cse_4<NodeT: Copy, const N: u16, const M: u16>(
        this: *mut Self,
        node: *mut NodeT,
    ) -> ProcessResult {
        let mut inputs = rt::room!(array<*mut ValueNode, 2>);
        let mut i: i32 = 0;
        for input in rt::each(
            array::<*mut ValueNode, 2>::begin_mut(&raw mut inputs).__i,
            array::<*mut ValueNode, 2>::end_mut(&raw mut inputs).__i,
        ) {
            *input = ValueNode::unwrap_identities_mut(NodeBase::input_node_mut(node as *mut NodeBase, i));
            i = i.wrapping_add(1);
        }
        canonicalize_commutative(&raw mut inputs);
        let mut hash = hash_node::<NodeT, array<*mut ValueNode, 2>, N>(node, &raw mut inputs);
        let equivalent = apply_tuple_3::<
            *mut TryCSEClosure<NodeT, array<*mut ValueNode, 2>>,
            *mut NodeT,
            TryCSEClosure<NodeT, array<*mut ValueNode, 2>>,
            N,
        >(
            &mut TryCSEClosure::<NodeT, array<*mut ValueNode, 2>> {
                this_: this,
                hash: &raw mut hash,
                inputs: &raw mut inputs,
                _of: std::marker::PhantomData,
            },
            NodeBase::options(node as *const NodeBase),
        );
        if !equivalent.is_null() {
            // Value nodes forward their uses to the equivalent via an Identity;
            // checks have no result, so a plain removal suffices.
            NodeBase::overwrite_with_identity_to(node as *mut NodeBase, equivalent as *mut ValueNode);
            return ProcessResult::Remove;
        }
        KnownNodeAspects::add_expression::<NodeT, M>(Self::known_node_aspects(this), hash, node);
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn try_cse_float64_to_silenced_float64(
        this: *mut Self,
        node: *mut Float64ToSilencedFloat64,
    ) -> ProcessResult {
        let mut inputs = rt::room!(array<*mut ValueNode, 1>);
        let mut i: i32 = 0;
        for input in rt::each(
            array::<*mut ValueNode, 1>::begin_mut(&raw mut inputs).__i,
            array::<*mut ValueNode, 1>::end_mut(&raw mut inputs).__i,
        ) {
            *input = ValueNode::unwrap_identities_mut(NodeBase::input_node_mut(node as *mut NodeBase, i));
            i = i.wrapping_add(1);
        }
        let mut hash = hash_node_float64_to_silenced_float64(node, &raw mut inputs);
        let equivalent = apply_try_cse_closure_2(
            &mut TryCSEClosure::<Float64ToSilencedFloat64, array<*mut ValueNode, 1>> {
                this_: this,
                hash: &raw mut hash,
                inputs: &raw mut inputs,
                _of: std::marker::PhantomData,
            },
            Float64ToSilencedFloat64::options(node),
        );
        if !equivalent.is_null() {
            // Value nodes forward their uses to the equivalent via an Identity;
            // checks have no result, so a plain removal suffices.
            NodeBase::overwrite_with_identity_to(node as *mut NodeBase, equivalent as *mut ValueNode);
            return ProcessResult::Remove;
        }
        KnownNodeAspects::add_expression::<
            Float64ToSilencedFloat64,
            { ADD_EXPRESSION_OP_FLOAT64_TO_SILENCED_FLOAT64 as u16 },
        >(Self::known_node_aspects(this), hash, node);
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn try_cse_string_equal(this: *mut Self, node: *mut StringEqual) -> ProcessResult {
        let mut inputs = rt::room!(array<*mut ValueNode, 2>);
        let mut i: i32 = 0;
        for input in rt::each(
            array::<*mut ValueNode, 2>::begin_mut(&raw mut inputs).__i,
            array::<*mut ValueNode, 2>::end_mut(&raw mut inputs).__i,
        ) {
            *input = ValueNode::unwrap_identities_mut(NodeBase::input_node_mut(node as *mut NodeBase, i));
            i = i.wrapping_add(1);
        }
        canonicalize_commutative(&raw mut inputs);
        let mut hash = hash_node_2::<
            StringEqual,
            array<*mut ValueNode, 2>,
            TupleStringEqualInputMode,
            StringEqualInputMode,
            { NodeBase::OPCODE_OF_STRING_EQUAL as u16 },
        >(node, &raw mut inputs);
        let equivalent = apply_move_move::<
            TryCSEClosure<StringEqual, array<*mut ValueNode, 2>>,
            TupleStringEqualInputMode,
            *mut StringEqual,
            StringEqualInputMode,
            { NodeBase::OPCODE_OF_STRING_EQUAL as u16 },
            TupleStringEqualInputMode,
            (),
        >(
            &mut TryCSEClosure::<StringEqual, array<*mut ValueNode, 2>> {
                this_: this,
                hash: &raw mut hash,
                inputs: &raw mut inputs,
                _of: std::marker::PhantomData,
            },
            &mut StringEqual::options(node),
        );
        if !equivalent.is_null() {
            // Value nodes forward their uses to the equivalent via an Identity;
            // checks have no result, so a plain removal suffices.
            NodeBase::overwrite_with_identity_to(node as *mut NodeBase, equivalent as *mut ValueNode);
            return ProcessResult::Remove;
        }
        KnownNodeAspects::add_expression::<StringEqual, { ADD_EXPRESSION_OP_STRING_EQUAL as u16 }>(
            Self::known_node_aspects(this),
            hash,
            node,
        );
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn try_cse_throw_reference_error_if_tdz_hole(
        this: *mut Self,
        node: *mut ThrowReferenceErrorIfTdzHole,
    ) -> ProcessResult {
        let mut inputs = rt::room!(array<*mut ValueNode, 1>);
        let mut i: i32 = 0;
        for input in rt::each(
            array::<*mut ValueNode, 1>::begin_mut(&raw mut inputs).__i,
            array::<*mut ValueNode, 1>::end_mut(&raw mut inputs).__i,
        ) {
            *input = ValueNode::unwrap_identities_mut(NodeBase::input_node_mut(node as *mut NodeBase, i));
            i = i.wrapping_add(1);
        }
        let mut hash = hash_node_throw_reference_error_if_tdz_hole(node, &raw mut inputs);
        let equivalent = apply_move_move::<
            TryCSEClosure<ThrowReferenceErrorIfTdzHole>,
            TupleNameRef,
            *mut ThrowReferenceErrorIfTdzHole,
            NameRef,
            { NodeBase::OPCODE_OF_THROW_REFERENCE_ERROR_IF_TDZ_HOLE as u16 },
            TupleNameRef,
            (),
        >(
            &mut TryCSEClosure::<ThrowReferenceErrorIfTdzHole, array<*mut ValueNode, 1>> {
                this_: this,
                hash: &raw mut hash,
                inputs: &raw mut inputs,
                _of: std::marker::PhantomData,
            },
            &mut ThrowReferenceErrorIfTdzHole::options(node),
        );
        if !equivalent.is_null() {
            // Value nodes forward their uses to the equivalent via an Identity;
            // checks have no result, so a plain removal suffices.
            return ProcessResult::Remove;
        }
        KnownNodeAspects::add_expression::<
            ThrowReferenceErrorIfTdzHole,
            { ADD_EXPRESSION_OP_THROW_REFERENCE_ERROR_IF_TDZ_HOLE as u16 },
        >(Self::known_node_aspects(this), hash, node);
        ProcessResult::Continue
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TryCSEClosure<NodeT, T = array<*mut ValueNode, 1>> {
    pub this_: *mut CommonSubexpressionEliminationProcessor,
    pub hash: *mut u32,
    pub inputs: *mut T,
    pub _of: std::marker::PhantomData<NodeT>,
}

impl<NodeT: Copy, T: Copy> TryCSEClosure<NodeT, T> {
    #[inline]
    pub unsafe fn call<const N: u16>(this: *const Self) -> *mut NodeT
    where
        KnownNodeAspects: FindExpression<T, NodeT, N>,
    {
        <KnownNodeAspects as FindExpression<T, NodeT, N>>::find_expression(
            CommonSubexpressionEliminationProcessor::known_node_aspects((*this).this_),
            *(*this).hash,
            (*this).inputs,
        )
    }

    #[inline]
    pub unsafe fn call_3<opts_auto0: Copy, const N: u16, U: Copy, V: Copy>(
        this: *const Self,
        opts: *const opts_auto0,
    ) -> *mut NodeT
    where
        KnownNodeAspects:
            FindExpressionWithArgs<T, *const opts_auto0, NodeT, *const opts_auto0, N, U, tuple_1<*const opts_auto0>, V>,
    {
        <KnownNodeAspects as FindExpressionWithArgs<
            T,
            *const opts_auto0,
            NodeT,
            *const opts_auto0,
            N,
            U,
            tuple_1<*const opts_auto0>,
            V,
        >>::find_expression(
            CommonSubexpressionEliminationProcessor::known_node_aspects((*this).this_),
            *(*this).hash,
            (*this).inputs,
            opts,
        )
    }
}

impl<NodeT: Copy, const N: usize> TryCSEClosure<NodeT, array<*mut ValueNode, N>> {
    #[inline]
    pub unsafe fn call_2<opts_auto0: Copy, opts_auto1: Copy, const M: u16, T: Copy>(
        this: *const Self,
        opts: *const opts_auto0,
        opts_2: *const opts_auto1,
    ) -> *mut NodeT
    where
        *const T: Eq<*const tuple_2_2<*const opts_auto0, *const opts_auto1>, ()>,
        NodeT: Options<T>,
    {
        KnownNodeAspects::find_expression_2::<
            N,
            *const opts_auto0,
            *const opts_auto1,
            NodeT,
            M,
            T,
            tuple_2_2<*const opts_auto0, *const opts_auto1>,
            *const opts_auto0,
            *const opts_auto1,
        >(
            CommonSubexpressionEliminationProcessor::known_node_aspects((*this).this_),
            *(*this).hash,
            (*this).inputs,
            opts,
            opts_2,
        )
    }
}

impl TryCSEClosure<CheckInstanceType> {
    #[inline]
    pub unsafe fn call_check_type(
        this: *const Self,
        opts: *const CheckType,
        opts_2: *const InstanceType,
        opts_3: *const InstanceType,
    ) -> *mut CheckInstanceType {
        KnownNodeAspects::find_expression_check_instance_type::<*const CheckType, *const InstanceType, *const CheckType>(
            CommonSubexpressionEliminationProcessor::known_node_aspects((*this).this_),
            *(*this).hash,
            (*this).inputs,
            opts,
            opts_2,
            opts_3,
        )
    }
}

impl TryCSEClosure<Float64ToSilencedFloat64> {
    #[inline]
    pub unsafe fn call_float64_to_silenced_float64(this: *const Self) -> *mut Float64ToSilencedFloat64 {
        KnownNodeAspects::find_expression_float64_to_silenced_float64(
            CommonSubexpressionEliminationProcessor::known_node_aspects((*this).this_),
            *(*this).hash,
            (*this).inputs,
        )
    }
}

impl TryCSEClosure<NewConsString, array<*mut ValueNode, 3>> {
    #[inline]
    pub unsafe fn call_new_cons_string(this: *const Self) -> *mut NewConsString {
        KnownNodeAspects::find_expression_new_cons_string(
            CommonSubexpressionEliminationProcessor::known_node_aspects((*this).this_),
            *(*this).hash,
            (*this).inputs,
        )
    }
}

rt::forward!(CommonSubexpressionEliminationProcessor as PreProcessBasicBlock_2: pre_process_basic_block(this: *mut Self, block: *mut BasicBlock) -> BlockProcessResult = Self::pre_process_basic_block);
rt::forward!(CommonSubexpressionEliminationProcessor as PostProcessBasicBlock_2: post_process_basic_block(this: *mut Self, block: *mut BasicBlock) -> BlockProcessResult = Self::post_process_basic_block);

pub trait HashNode<const N: usize, T, U, const M: u16>: Sized {
    unsafe fn hash_node(node: Self, inputs: *mut array<*mut ValueNode, N>) -> u32;
}

pub trait Apply<T, _Fn, _Tuple, const N: u16>: Sized {
    unsafe fn apply(__f: Self, __t: tuple_0) -> T;
}

pub trait FindExpression<T, NodeT, const N: u16>: Sized {
    unsafe fn find_expression(this: *mut KnownNodeAspects, hash: u32, inputs: *mut T) -> *mut NodeT;
}

pub trait FindExpressionWithArgs<T, U, NodeT, Args0, const N: u16, V, W, X>: Sized {
    unsafe fn find_expression(this: *mut KnownNodeAspects, hash: u32, inputs: *mut T, args: U) -> *mut NodeT;
}

impl<NodeT: Copy, T: Copy, const N: u16> Call<*mut NodeT, N, (), ()> for TryCSEClosure<NodeT, T>
where
    KnownNodeAspects: FindExpression<T, NodeT, N>,
{
    #[inline(always)]
    unsafe fn call(this: *const Self) -> *mut NodeT { TryCSEClosure::<NodeT, T>::call::<N>(this) }
}

impl<opts_auto0: Copy, opts_auto1: Copy, NodeT: Copy, const N: usize, const M: u16, T: Copy>
    CallWith2Opts<opts_auto0, opts_auto1, *mut NodeT, M, T> for TryCSEClosure<NodeT, array<*mut ValueNode, N>>
where
    *const T: Eq<*const tuple_2_2<*const opts_auto0, *const opts_auto1>, ()>,
    NodeT: Options<T>,
{
    #[inline(always)]
    unsafe fn call(this: *const Self, opts: *const opts_auto0, opts_2: *const opts_auto1) -> *mut NodeT {
        TryCSEClosure::<NodeT, array<*mut ValueNode, N>>::call_2::<opts_auto0, opts_auto1, M, T>(this, opts, opts_2)
    }
}

impl<opts_auto0: Copy, NodeT: Copy, T: Copy, const N: u16, U: Copy, V: Copy>
    CallWithOpts<opts_auto0, *mut NodeT, N, U, V> for TryCSEClosure<NodeT, T>
where
    KnownNodeAspects:
        FindExpressionWithArgs<T, *const opts_auto0, NodeT, *const opts_auto0, N, U, tuple_1<*const opts_auto0>, V>,
{
    #[inline(always)]
    unsafe fn call(this: *const Self, opts: *const opts_auto0) -> *mut NodeT {
        TryCSEClosure::<NodeT, T>::call_3::<opts_auto0, N, U, V>(this, opts)
    }
}

rt::forward!(TryCSEClosure<CheckInstanceType> as CallWith3Opts<*mut CheckInstanceType>: call(this: *const Self, opts: *const CheckType, opts_2: *const InstanceType, opts_3: *const InstanceType) -> *mut CheckInstanceType = <TryCSEClosure<CheckInstanceType>>::call_check_type);

/// TODO(victorgomes): This eliminator is block-local -- it clears its state at
/// every basic-block boundary (PreProcessBasicBlock), so a bounds check only
/// subsumes redundant checks, and only certifies Smi-safe indices, within the
/// same block. Extend it to a dominator-tree / whole-graph walk so a check in a
/// dominating block can eliminate checks (and fold Smi-size artifacts) in
/// dominated successor blocks.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct BoundsCheckEliminationProcessor {
    pub graph: *mut Graph,
    pub current_block: *mut BasicBlock,
    pub current_block_bounds_checks: ZoneMap<*mut ValueNode, BoundsCheckInfo>,
    pub current_block_smi_safe: ZoneAbslFlatHashSetValueNode,
    pub scanned_current_block: bool,
}

impl BoundsCheckEliminationProcessor {
    #[inline]
    pub unsafe fn construct_move(this: *mut Self, other: *mut Self) {
        (*this).graph = (*other).graph;
        (*this).current_block = (*other).current_block;
        <ZoneMap<*mut ValueNode, BoundsCheckInfo>>::construct_move(
            &raw mut (*this).current_block_bounds_checks,
            &raw mut (*other).current_block_bounds_checks,
        );
        (*this).current_block_smi_safe =
            ZoneAbslFlatHashSetValueNode::new_move(&raw mut (*other).current_block_smi_safe);
        (*this).scanned_current_block = (*other).scanned_current_block;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        ZoneAbslFlatHashSetValueNode::destroy(&raw mut (*this).current_block_smi_safe);
        <ZoneMap<*mut ValueNode, BoundsCheckInfo>>::destroy(&raw mut (*this).current_block_bounds_checks);
    }
}

rt::forward!(BoundsCheckEliminationProcessor as ConstructMove: construct_move(this: *mut Self, other: *mut Self) = Self::construct_move);
rt::forward!(BoundsCheckEliminationProcessor as Destroy: destroy(this: *mut Self) = Self::destroy);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BoundsCheckInfo {
    pub max_index: i32,
    pub emitted: bool,
}

impl BoundsCheckEliminationProcessor {
    #[inline]
    pub unsafe fn construct(this: *mut Self, graph: *mut Graph) {
        (*this).graph = graph;
        (*this).current_block = std::ptr::null_mut::<BasicBlock>();
        <ZoneMap<*mut ValueNode, BoundsCheckInfo>>::construct(
            &raw mut (*this).current_block_bounds_checks,
            Graph::zone(graph),
        );
        ZoneAbslFlatHashSetValueNode::construct(&raw mut (*this).current_block_smi_safe, Graph::zone(graph), 0);
        (*this).scanned_current_block = false;
    }

    #[inline]
    pub unsafe fn post_process_basic_block(this: *mut Self, block: *mut BasicBlock) -> BlockProcessResult {
        BlockProcessResult::Continue
    }

    #[inline]
    pub unsafe fn pre_process_basic_block(this: *mut Self, block: *mut BasicBlock) -> BlockProcessResult {
        (*this).current_block = block;
        MapBoundsCheckInfo::clear(&raw mut (*this).current_block_bounds_checks.base);
        RawHashSetValueNodeValueNodeFlatHashSetPolicy::clear::<true>(&raw mut (*this).current_block_smi_safe.base.base);
        (*this).scanned_current_block = false;
        BlockProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process(
        this: *mut Self,
        node: *mut CheckTypedArrayBounds,
        state: *const ProcessingState,
    ) -> ProcessResult {
        if Self::try_elide(this, &raw mut (*node).base.base.base.base, state) {
            return ProcessResult::Remove;
        }
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_check_int32_condition(
        this: *mut Self,
        node: *mut CheckInt32Condition,
        state: *const ProcessingState,
    ) -> ProcessResult {
        Self::record_if_smi_safe_index(this, node);
        if Self::try_elide(this, &raw mut (*node).base.base.base.base, state) {
            return ProcessResult::Remove;
        }
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_check_int32_is_smi(
        this: *mut Self,
        node: *mut CheckInt32IsSmi,
        p2: *const ProcessingState,
    ) -> ProcessResult {
        if Self::is_known_smi_safe(this, NodeBase::input_node_mut(&raw mut (*node).base.base.base.base.base, 0)) {
            return ProcessResult::Remove;
        }
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_checked_smi_sized_int32(
        this: *mut Self,
        node: *mut CheckedSmiSizedInt32,
        p2: *const ProcessingState,
    ) -> ProcessResult {
        if Self::is_known_smi_safe(this, NodeBase::input_node_mut(&raw mut (*node).base.base.base.base.base.base, 0)) {
            NodeBase::overwrite_with_identity_to(
                &raw mut (*node).base.base.base.base.base.base,
                NodeBase::input_node_mut(&raw mut (*node).base.base.base.base.base.base, 0),
            );
            return ProcessResult::Remove;
        }
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_node<NodeT: Copy>(
        this: *mut Self,
        node: *mut NodeT,
        state: *const ProcessingState,
    ) -> ProcessResult {
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn try_elide(this: *mut Self, node: *mut Node, state: *const ProcessingState) -> bool {
        let mut index: i32 = 0;
        let mut length: *mut ValueNode = std::ptr::null_mut::<ValueNode>();
        if !Self::try_get_constant_bounds_check(this, node, &raw mut index, &raw mut length) {
            return false;
        }
        if !(*this).scanned_current_block {
            Self::find_max_constant_indices_in_block(this, ProcessingState::node_index(state), index, length);
        }
        let it = MapBoundsCheckInfo::find_mut(&raw mut (*this).current_block_bounds_checks.base, &raw const length);
        if eq::<*mut ValueNode, BoundsCheckInfo, TreeNodeBoundsCheckInfo>(
            it,
            MapBoundsCheckInfo::end_mut(&raw mut (*this).current_block_bounds_checks.base),
        ) {
            return false;
        }
        let parts = &raw mut (*MapIteratorBoundsCheckInfo::arrow(&raw const it)).second;
        if !(*parts).emitted {
            // Rewrite the very first bounds check in the block to check the maximum
            // index.
            if index < (*parts).max_index {
                NodeBase::change_input(
                    node as *mut NodeBase,
                    0,
                    Graph::get_int32_constant((*this).graph, (*parts).max_index) as *mut ValueNode,
                );
            }
            (*parts).emitted = true;
            return false;
        } else if index > (*parts).max_index {
            // This bounds check did not exist when find_max_constant_indices_in_block was
            // called. Its index is larger than the maximum we found then, so we have
            // to emit a bounds check.

            // Future bounds checks can be elided if their index is less than the
            // index of this bounds check.
            (*parts).max_index = index;
            return false;
        }
        // Any subsequent constant bounds checks on this length are redundant.
        true
    }

    #[inline]
    pub unsafe fn try_get_constant_bounds_check(
        this: *mut Self,
        node: *mut Node,
        index_val: *mut i32,
        length: *mut *mut ValueNode,
    ) -> bool {
        let typed_bounds_check = NodeBase::try_cast_mut::<
            CheckTypedArrayBounds,
            { NodeBase::OPCODE_OF_CHECK_TYPED_ARRAY_BOUNDS as u16 },
        >(node as *mut NodeBase);
        let index: *mut ValueNode;
        if !typed_bounds_check.is_null() {
            index = CheckTypedArrayBounds::index_input(typed_bounds_check).node();
            *length = CheckTypedArrayBounds::length_input(typed_bounds_check).node();
        } else {
            let int_bounds_check = NodeBase::try_cast_mut::<
                CheckInt32Condition,
                { NodeBase::OPCODE_OF_CHECK_INT32_CONDITION as u16 },
            >(node as *mut NodeBase);
            if !int_bounds_check.is_null() {
                if matches!(CheckInt32Condition::condition(int_bounds_check), AssertCondition::UnsignedLessThan) {
                    index = NodeBase::input_node_mut(&raw mut (*int_bounds_check).base.base.base.base.base, 0);
                    *length = NodeBase::input_node_mut(&raw mut (*int_bounds_check).base.base.base.base.base, 1);
                } else {
                    return false;
                }
            } else {
                return false;
            }
        }
        let mut const_index = Self::try_get_int32_constant(this, index);
        if const_index.to_bool() {
            if *optional::<i32>::deref_mut(&raw mut const_index) >= 0 {
                *index_val = *optional::<i32>::deref_mut(&raw mut const_index);
                return true;
            }
        }
        false
    }

    /// TODO(ahaas): This is a copy of MaglevReducer::try_get_int32_constant. We
    /// should share this logic.
    #[inline]
    pub unsafe fn try_get_int32_constant(this: *mut Self, value: *mut ValueNode) -> optional<i32> {
        match NodeBase::opcode(&raw const (*value).base.base) {
            Opcode::HeapConstant => {
                let object = HeapConstant::object(NodeBase::cast_mut::<HeapConstant>(&raw mut (*value).base.base)).base;
                if ObjectRef::is_heap_number(&raw const object)
                    && is_int32_double(HeapNumberRef::value(&ObjectRef::as_heap_number(&raw const object)))
                {
                    return optional::from_v(rt::f64_to_i32(HeapNumberRef::value(&ObjectRef::as_heap_number(
                        &raw const object,
                    ))));
                }
                return optional::<i32>::new_2();
            }
            Opcode::Int32Constant => {
                return optional::<i32>::from_v(Int32Constant::value(NodeBase::cast_mut::<Int32Constant>(
                    &raw mut (*value).base.base,
                )));
            }
            Opcode::Uint32Constant => {
                let uint32_value =
                    Uint32Constant::value(NodeBase::cast_mut::<Uint32Constant>(&raw mut (*value).base.base));
                if uint32_value <= 2147483647 {
                    return optional::from_v(uint32_value as i32);
                }
                return optional::<i32>::new_2();
            }
            Opcode::SmiConstant => {
                return optional::<i32>::from_v(
                    SmiConstant::value(NodeBase::cast_mut::<SmiConstant>(&raw mut (*value).base.base)).value(),
                );
            }
            Opcode::Float64Constant => {
                let double_value = Float64::get_scalar(&Float64Constant::value(NodeBase::cast_mut::<Float64Constant>(
                    &raw mut (*value).base.base,
                )));
                if !is_int32_double(double_value) {
                    return optional::<i32>::new_2();
                }
                return optional::from_v(fast_d2_i(double_value));
            }
            _ => {}
        }
        optional::<i32>::new_2()
    }

    #[inline]
    pub unsafe fn find_max_constant_indices_in_block(
        this: *mut Self,
        start_index: i32,
        initial_index_val: i32,
        initial_length: *mut ValueNode,
    ) {
        (*this).scanned_current_block = true;
        // This function gets called when the first bounds check in the block with a
        // constant index is encountered. We can insert it directly into the map. We
        // then have to scan the rest of the block for other bounds checks with
        // constant indices.
        // emitted=
        MapBoundsCheckInfo::insert_pair(
            &raw mut (*this).current_block_bounds_checks.base,
            &mut pair::<*mut ValueNode, BoundsCheckInfo>::with_u1(
                initial_length,
                BoundsCheckInfo { max_index: initial_index_val, emitted: false },
            ),
        );
        let nodes = BasicBlock::nodes((*this).current_block) as *const ZoneVector<*mut Node>;
        let mut i = start_index.wrapping_add(1) as usize;
        while i < ZoneVector::<*mut Node>::size(nodes) {
            'next: {
                let node = *ZoneVector::<*mut Node>::index(nodes, i);
                if node.is_null() {
                    break 'next;
                }
                let mut index: i32 = 0;
                let mut length: *mut ValueNode = std::ptr::null_mut::<ValueNode>();
                if Self::try_get_constant_bounds_check(this, node, &raw mut index, &raw mut length) {
                    let it = MapBoundsCheckInfo::find_mut(
                        &raw mut (*this).current_block_bounds_checks.base,
                        &raw const length,
                    );
                    if ne::<*mut ValueNode, BoundsCheckInfo, TreeNodeBoundsCheckInfo>(
                        it,
                        MapBoundsCheckInfo::end_mut(&raw mut (*this).current_block_bounds_checks.base),
                    ) {
                        (*MapIteratorBoundsCheckInfo::arrow(&raw const it)).second.max_index =
                            (*MapIteratorBoundsCheckInfo::arrow(&raw const it)).second.max_index.max(index);
                    } else {
                        // emitted=
                        MapBoundsCheckInfo::insert_pair(
                            &raw mut (*this).current_block_bounds_checks.base,
                            &mut pair::<*mut ValueNode, BoundsCheckInfo>::with_u1(
                                length,
                                BoundsCheckInfo { max_index: index, emitted: false },
                            ),
                        );
                    }
                }
            }
            i += 1;
        }
    }

    #[inline]
    pub unsafe fn record_if_smi_safe_index(this: *mut Self, node: *mut CheckInt32Condition) {
        if !matches!(CheckInt32Condition::condition(node), AssertCondition::UnsignedLessThan) {
            return;
        }
        if !Self::is_smi_bounded_length(this, NodeBase::input_node_mut(&raw mut (*node).base.base.base.base.base, 1)) {
            return;
        }
        RawHashSetValueNodeValueNodeFlatHashSetPolicy::insert_move::<()>(
            &raw mut (*this).current_block_smi_safe.base.base,
            &mut ValueNode::unwrap_identities_mut(NodeBase::input_node_mut(
                &raw mut (*node).base.base.base.base.base,
                0,
            )),
        );
    }

    #[inline]
    pub unsafe fn is_known_smi_safe(this: *mut Self, node: *mut ValueNode) -> bool {
        RawHashSetValueNodeValueNodeFlatHashSetPolicy::contains::<
            *mut ValueNode,
            *mut ValueNode,
            FlatHashSetPolicy<*mut ValueNode>,
        >(&raw const (*this).current_block_smi_safe.base.base, &ValueNode::unwrap_identities_mut(node))
    }

    #[inline]
    pub unsafe fn is_smi_bounded_length(this: *mut Self, mut length: *mut ValueNode) -> bool {
        length = ValueNode::unwrap_identities_mut(length);
        while NodeBase::is::<{ NodeBase::OPCODE_OF_CHECKED_SMI_UNTAG as u16 }>(&raw const (*length).base.base)
            || NodeBase::is::<{ NodeBase::OPCODE_OF_UNSAFE_SMI_UNTAG as u16 }>(&raw const (*length).base.base)
        {
            length = ValueNode::unwrap_identities_mut(NodeBase::input_node_mut(&raw mut (*length).base.base, 0));
        }
        let load = NodeBase::try_cast_mut::<LoadTaggedField, { NodeBase::OPCODE_OF_LOAD_TAGGED_FIELD as u16 }>(
            &raw mut (*length).base.base,
        );
        if !load.is_null() {
            return matches!(LoadTaggedField::is_array_length(load), IsArrayLength::Yes)
                && LoadTaggedField::type_(load) == node_type::SMI;
        }
        let mut c = Self::try_get_int32_constant(this, length);
        if c.to_bool() {
            return *optional::<i32>::deref_mut(&raw mut c) >= 0
                && *optional::<i32>::deref_mut(&raw mut c) <= Smi::MAX_VALUE;
        }
        false
    }
}

impl rt::Destroy for BoundsCheckEliminationProcessor {
    #[inline(always)]
    unsafe fn destroy(this: *mut BoundsCheckEliminationProcessor) { BoundsCheckEliminationProcessor::destroy(this) }
}

rt::forward!(BoundsCheckEliminationProcessor as PostProcessBasicBlock: post_process_basic_block(this: *mut Self, block: *mut BasicBlock) -> BlockProcessResult = Self::post_process_basic_block);
rt::forward!(BoundsCheckEliminationProcessor as PreProcessBasicBlock: pre_process_basic_block(this: *mut Self, block: *mut BasicBlock) -> BlockProcessResult = Self::pre_process_basic_block);
rt::forward!(BoundsCheckEliminationProcessor as ProcessCheckedSmiSizedInt32<CheckTypedArrayBounds>: process(this: *mut Self, node: *mut CheckTypedArrayBounds, state: *const ProcessingState) -> ProcessResult = Self::process);
rt::forward!(BoundsCheckEliminationProcessor as ProcessCheckedSmiSizedInt32<CheckInt32Condition>: process(this: *mut Self, node: *mut CheckInt32Condition, state: *const ProcessingState) -> ProcessResult = Self::process_check_int32_condition);
rt::forward!(BoundsCheckEliminationProcessor as ProcessCheckedSmiSizedInt32<CheckInt32IsSmi>: process(this: *mut Self, node: *mut CheckInt32IsSmi, p2: *const ProcessingState) -> ProcessResult = Self::process_check_int32_is_smi);
rt::forward!(BoundsCheckEliminationProcessor as ProcessCheckedSmiSizedInt32<CheckedSmiSizedInt32>: process(this: *mut Self, node: *mut CheckedSmiSizedInt32, p2: *const ProcessingState) -> ProcessResult = Self::process_checked_smi_sized_int32);

impl<NodeT: Copy> ProcessWithState_2<NodeT, (), ()> for BoundsCheckEliminationProcessor {
    #[inline(always)]
    unsafe fn process(this: *mut Self, node: *mut NodeT, state: *const ProcessingState) -> ProcessResult {
        BoundsCheckEliminationProcessor::process_node::<NodeT>(this, node, state)
    }
}
