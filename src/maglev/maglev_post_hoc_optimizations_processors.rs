// Copyright 2024 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/maglev/maglev-post-hoc-optimizations-processors.h

use crate::experimental::redline::commands::selftest_selection;
use crate::imports::cout;
use crate::lib::array::{Array0_2, array};
use crate::lib::initializer_list::initializer_list;
use crate::lib::map::{
    LazySynthThreeWayComparatorBoundsCheckInfo, MapBoundsCheckInfo, MapInlinedAllocation,
    MapValueCompareBoundsCheckInfoVoid, __map_iterator, eq, ne,
};
use crate::lib::optional::optional;
use crate::lib::ostream::{basic_ostream, print_str, shl, shl_4, shl_stdout_stream};
use crate::lib::ranges::{eq_iterator, transform_view, transform_view_iterator};
use crate::lib::tree::{TreeIteratorBoundsCheckInfo, TreeIteratorInlinedAllocation, TreeNodeBoundsCheckInfo, __tree_node};
use crate::lib::tuple::{Apply_2, Apply_3, Eq, apply_move_4, apply_tuple_3, tuple, tuple_2, tuple_5};
use crate::lib::utility::{PairDeoptFramePtr, PairInlinedAllocationPtrConst, pair};
use crate::lib::vector::VectorNodePtrAllocator_3;
use crate::opaque::ValueTypeInlinedAllocation;
use crate::src::base::enum_set::EnumSet;
use crate::src::base::small_vector::{SmallVector, SmallVectorZoneAllocator};
use crate::src::base::threaded_list::{ThreadedListBase, ThreadedListBaseIterator};
use crate::src::codegen::bailout_reason::AbortReason;
use crate::src::compiler::feedback_source::FeedbackSource;
use crate::src::compiler::heap_refs::{HeapNumberRef, NameRef, ObjectRef};
use crate::src::copies::base::small_vector::INLINE_SIZE_8;
use crate::src::copies::lib::ostream::endl;
use crate::src::copies::lib::tuple::apply_try_cse_closure_2;
use crate::src::execution::isolate;
use crate::src::flags::flags::V8_FLAGS;
use crate::src::maglev::{maglev_graph_optimizer, maglev_inlining};
use crate::src::maglev::maglev_basic_block::BasicBlock;
use crate::src::maglev::maglev_code_generator::Call;
use crate::src::maglev::maglev_cse::{
    Call_2, Call_3, FastHashCombine, HashNodeClosure, canonicalize_commutative, hash_node, hash_node_2,
    hash_node_float64_to_silenced_float64, hash_node_throw_reference_error_if_tdz_hole,
};
use crate::src::maglev::maglev_graph::Graph;
use crate::src::maglev::maglev_graph_labeller::{MaglevGraphLabeller, PrintNode, PrintNodeLabel, print_print_node_label};
use crate::src::maglev::maglev_graph_processor::{BlockProcessResult, ProcessResult, ProcessingState};
use crate::src::maglev::maglev_inlining::{PostProcessBasicBlock, PreProcessBasicBlock};
use crate::src::maglev::maglev_ir::{
    AllocationBlock, AssertCondition, AssertInt32, AssertPeeled, AssumeType, BigIntBinaryOperation, BigIntCompare,
    CheckConstructResult, CheckDynamicValue, CheckInstanceType, CheckInt32Condition, CheckInt32IsSmi,
    CheckJSDataViewBounds, CheckSmi, CheckType, CheckTypedArrayBounds, CheckedSmiSizedInt32, ConsStringMap,
    ConstantGapMove, Dead, DeoptFrame, EagerDeoptInfo, ExceptionHandlerInfo, Float64Add, Float64Compare,
    Float64Constant, Float64Divide, Float64Exponentiate, Float64Ieee754Binary, Float64Max, Float64Min, Float64Modulus,
    Float64Multiply, Float64SameValue, Float64SpeculateSafeAdd, Float64Subtract, Float64ToSilencedFloat64, GapMove,
    HeapConstant, InitialValue, InlinedAllocation, Input, Int32Add, Int32AddWithOverflow, Int32BitwiseAnd,
    Int32BitwiseOr, Int32BitwiseXor, Int32Compare, Int32Constant, Int32Divide, Int32DivideWithOverflow,
    Int32ModulusWithOverflow, Int32Multiply, Int32MultiplyOverflownBits, Int32MultiplyWithOverflow, Int32ShiftLeft,
    Int32ShiftRight, Int32ShiftRightLogical, Int32Subtract, Int32SubtractWithOverflow, IsArrayLength, JumpLoop,
    LazyDeoptInfo, LoadTaggedField, NewConsString, Node, NodeBase, NodeBaseInputsClosure, Opcode, Options, Phi,
    SmiConstant, StringConcat, StringEqual, StringEqualInputMode, TaggedEqual, TaggedNotEqual,
    ThrowIfNotSuperConstructor, ThrowReferenceErrorIfTdzHole, Trap, Uint32Constant, UnconditionalControlNode,
    UseRepresentation, ValueNode, ValueRepresentation, is_dead, is_dead_2, is_truncating_to_int32,
};
use crate::src::maglev::maglev_kna_processor::RecomputeKnownNodeAspectsProcessor;
use crate::src::maglev::maglev_known_node_aspects::{
    ADD_EXPRESSION_OP_ASSERT_PEELED, ADD_EXPRESSION_OP_FLOAT64_TO_SILENCED_FLOAT64, ADD_EXPRESSION_OP_STRING_EQUAL,
    ADD_EXPRESSION_OP_THROW_REFERENCE_ERROR_IF_TDZ_HOLE, FindExpression, FindExpression_2, KnownNodeAspects,
};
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
use crate::third_party::abseil_cpp::absl::container::flat_hash_map::FlatHashMapPolicyRegister;
use crate::third_party::abseil_cpp::absl::container::flat_hash_set::FlatHashSetPolicy;
use crate::third_party::abseil_cpp::absl::container::internal::container_memory::MapSlotTypeRegister;
use crate::third_party::abseil_cpp::absl::container::internal::hash_function_defaults::{HashEqEq, HashEqHash};
use crate::third_party::abseil_cpp::absl::container::internal::raw_hash_set::{
    RawHashSetBasicBlockPtrZoneAllocator, RawHashSetConstIteratorDeoptFramePtrFlatHashMapPolicy,
    RawHashSetConstIteratorDeoptFramePtrFlatHashSetPolicy, RawHashSetDeoptFramePtrPairZoneAllocator,
    RawHashSetDeoptFramePtrZoneAllocator, RawHashSetPhiPtrZoneAllocator, RawHashSetValueNodePtrZoneAllocator,
    ne_const_iterator,
};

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
    pub unsafe fn new_move(p1: *mut Self) -> Self {
        Self { live_loop_phis: ZoneAbslFlatHashSetPhi::new_move(&raw mut (*p1).live_loop_phis) }
    }
}

pub trait Destroy_2: Sized {
    unsafe fn destroy(this: *mut Self);
}

impl RecomputePhiUseHintsProcessor {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { ZoneAbslFlatHashSetPhi::destroy(&raw mut (*this).live_loop_phis); }
}

impl Destroy_2 for RecomputePhiUseHintsProcessor {
    #[inline(always)]
    unsafe fn destroy(this: *mut Self) { RecomputePhiUseHintsProcessor::destroy(this) }
}

impl RecomputePhiUseHintsProcessor {
    #[inline]
    pub unsafe fn construct(this: *mut Self, zone: *mut Zone) {
        ZoneAbslFlatHashSetPhi::construct(&raw mut (*this).live_loop_phis, zone, 0);
    }

    #[inline]
    pub unsafe fn post_process_graph(this: *mut Self, graph: *mut Graph) {
        // Record NonTruncated for Phis referenced by deopt frames, walking the
        // graph's deduplicated top-frame sets instead of every node's frame. This
        // uses the non-const ForEachInput, which also unwraps the frames and moves
        // their deopt uses onto the unwrapped nodes, which unwrap_deopt_frames relies
        // on. Relies on every live top frame being registered there (the loop
        // peeler registers its cloned frames).
        let mut record_deopt_use = PostProcessGraphClosure { _empty: 0 };
        let range = Graph::eager_deopt_top_frames(graph);
        let mut begin =
            RawHashSetDeoptFramePtrZoneAllocator::begin_const::<*mut DeoptFrame>(&raw const (*range).base.base);
        let end = RawHashSetDeoptFramePtrZoneAllocator::end_const::<*mut DeoptFrame>(&raw const (*range).base.base);
        while ne_const_iterator::<
            FlatHashSetPolicy<*mut DeoptFrame>,
            HashEqHash<*mut DeoptFrame>,
            HashEqEq<*mut DeoptFrame>,
            *mut DeoptFrame,
            *mut DeoptFrame,
        >(&raw const begin, &raw const end)
        {
            {
                let top_frame = *RawHashSetConstIteratorDeoptFramePtrFlatHashSetPolicy::deref_2(&raw const begin);
                rt::local!(info = EagerDeoptInfo::construct(Graph::zone(graph), top_frame, FeedbackSource::new()));
                EagerDeoptInfo::for_each_input::<PostProcessGraphClosure>(info, &raw mut record_deopt_use);
            }
            RawHashSetConstIteratorDeoptFramePtrFlatHashSetPolicy::inc(&raw mut begin);
        }
        let range_2 = Graph::lazy_deopt_top_frames(graph);
        let mut begin_2 = RawHashSetDeoptFramePtrPairZoneAllocator::begin_const::<MapSlotTypeRegister>(
            &raw const (*range_2).base.base.base,
        );
        let end_2 = RawHashSetDeoptFramePtrPairZoneAllocator::end_const::<MapSlotTypeRegister>(
            &raw const (*range_2).base.base.base,
        );
        while ne_const_iterator::<
            FlatHashMapPolicyRegister,
            HashEqHash<*mut DeoptFrame>,
            HashEqEq<*mut DeoptFrame>,
            PairDeoptFramePtr,
            MapSlotTypeRegister,
        >(&raw const begin_2, &raw const end_2)
        {
            {
                let PairDeoptFramePtr { first: top_frame, second: result_location } =
                    *RawHashSetConstIteratorDeoptFramePtrFlatHashMapPolicy::deref(&raw const begin_2);
                rt::local!(
                    info = LazyDeoptInfo::construct(
                        Graph::zone(graph),
                        top_frame,
                        result_location.first,
                        result_location.second,
                        FeedbackSource::new()
                    )
                );
                LazyDeoptInfo::for_each_input::<PostProcessGraphClosure>(info, &raw mut record_deopt_use);
            }
            RawHashSetConstIteratorDeoptFramePtrFlatHashMapPolicy::inc(&raw mut begin_2);
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PostProcessGraphClosure {
    pub _empty: u8,
}

impl PostProcessGraphClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, input: *mut ValueNode) {
        let phi = NodeBase::try_cast::<Phi, { NodeBase::OPCODE_OF_PHI as u16 }>(&raw mut (*input).base.base);
        if phi.is_null() {
            return;
        }
        Phi::record_use_repr_hint(
            phi,
            EnumSet::<UseRepresentation, i8> { bits: -128, _of: std::marker::PhantomData },
            /* force_same_loop= */ false,
        );
        if (*V8_FLAGS.p()).trace_maglev_phi_untagging.to_bool() {
            {
                rt::temp!(t, StdoutStream);
                StdoutStream::construct(t.p());
                basic_ostream::shl(
                    shl_stdout_stream::<EnumSet<UseRepresentation, i8>, UseRepresentation, i8>(
                        shl::<StdoutStream, 13>(
                            shl_4::<StdoutStream, *const PrintNodeLabel>(
                                shl::<StdoutStream, 36>(
                                    shl::<StdoutStream, 17>(t.live(), rt::literal(b"[phi use hints] \0")),
                                    rt::literal(b"updating deopt-frame use hints for \0"),
                                ),
                                &PrintNodeLabel::new(&raw const (*phi).base.base),
                            ),
                            rt::literal(b": use_reprs=\0"),
                        ),
                        Phi::use_repr_hints(phi),
                    ) as *mut basic_ostream,
                    Some(endl),
                );
            }
        }
    }
}

impl RecomputePhiUseHintsProcessor {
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
        let mut it = <ThreadedListBase<Phi>>::begin(phis);
        while !{
            let a = <ThreadedListBase<Phi>>::end(phis);
            it.eq(a)
        } {
            if (*V8_FLAGS.p()).trace_maglev_phi_untagging.to_bool() {
                {
                    rt::temp!(t, StdoutStream);
                    StdoutStream::construct(t.p());
                    basic_ostream::shl(
                        shl_stdout_stream::<EnumSet<UseRepresentation, i8>, UseRepresentation, i8>(
                            shl::<StdoutStream, 26>(
                                shl_stdout_stream::<EnumSet<UseRepresentation, i8>, UseRepresentation, i8>(
                                    shl::<StdoutStream, 30>(
                                        shl_4::<StdoutStream, *const PrintNodeLabel>(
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
                        ) as *mut basic_ostream,
                        Some(endl),
                    );
                }
            }
            Phi::clear_use_hints(<ThreadedListBaseIterator<Phi>>::arrow(&raw mut it));
            if is_loop_header {
                RawHashSetPhiPtrZoneAllocator::insert_value(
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
        let mut it = <ThreadedListBase<Phi>>::begin(phis);
        while !{
            let a = <ThreadedListBase<Phi>>::end(phis);
            it.eq(a)
        } {
            let mut range = NodeBase::inputs(<ThreadedListBaseIterator<Phi>>::arrow(&raw mut it) as *mut NodeBase);
            let mut begin = transform_view::<NodeBaseInputsClosure>::begin(&raw mut range);
            let end = transform_view::<NodeBaseInputsClosure>::end(&raw mut range);
            while !eq_iterator::<NodeBaseInputsClosure>(begin, end) {
                'next: {
                    let input = begin.deref::<Input, 0>();
                    if input.node().is_null() {
                        break 'next;
                    }
                    let input_phi = NodeBase::try_cast::<Phi, { NodeBase::OPCODE_OF_PHI as u16 }>(
                        &raw mut (*input.node()).base.base,
                    );
                    if !input_phi.is_null() {
                        Phi::record_use_repr_hint(
                            input_phi,
                            Phi::use_repr_hints(*<ThreadedListBaseIterator<Phi>>::deref(&raw mut it)),
                            false,
                        );
                        if (*V8_FLAGS.p()).trace_maglev_phi_untagging.to_bool() {
                            {
                                rt::temp!(t, StdoutStream);
                                StdoutStream::construct(t.p());
                                basic_ostream::shl(
                                    shl_stdout_stream::<EnumSet<UseRepresentation, i8>, UseRepresentation, i8>(
                                        shl::<StdoutStream, 26>(
                                            shl_stdout_stream::<EnumSet<UseRepresentation, i8>, UseRepresentation, i8>(
                                                shl::<StdoutStream, 13>(
                                                    shl_4::<StdoutStream, *const PrintNodeLabel>(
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
                                    ) as *mut basic_ostream,
                                    Some(endl),
                                );
                            }
                        }
                    }
                }
                transform_view_iterator::<NodeBaseInputsClosure>::inc(&raw mut begin);
            }
            RawHashSetPhiPtrZoneAllocator::erase::<*mut Phi, *mut Phi, FlatHashSetPolicy<*mut Phi>>(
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
        let value_node = NodeBase::try_cast_value_node(node);
        if !value_node.is_null() {
            if ValueNode::use_count(value_node) == 0
                && !NodeBase::properties(&raw const (*value_node).base.base).is_required_when_unused()
            {
                return ProcessResult::Continue;
            }
        }
        let mut range = NodeBase::inputs(node);
        let mut begin = transform_view::<NodeBaseInputsClosure>::begin(&raw mut range);
        let end = transform_view::<NodeBaseInputsClosure>::end(&raw mut range);
        while !eq_iterator::<NodeBaseInputsClosure>(begin, end) {
            'next: {
                let input = begin.deref::<Input, 0>();
                if input.node().is_null() {
                    break 'next;
                }
                let phi =
                    NodeBase::try_cast::<Phi, { NodeBase::OPCODE_OF_PHI as u16 }>(&raw mut (*input.node()).base.base);
                if !phi.is_null() {
                    let mut use_repr = UseRepresentation::Tagged;
                    if NodeBase::is_conversion(node) {
                        use_repr = Self::use_representation_from_value(
                            this,
                            ValueNode::value_representation(NodeBase::cast::<ValueNode>(node)),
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
                        EnumSet::<UseRepresentation, i8>::from_initializer_list(
                            initializer_list::<UseRepresentation> {
                                __begin: &[use_repr] as *const [UseRepresentation; 1] as *const UseRepresentation,
                                __size: 1,
                            },
                        ),
                        RawHashSetPhiPtrZoneAllocator::contains::<*mut Phi, *mut Phi, FlatHashSetPolicy<*mut Phi>>(
                            &raw const (*this).live_loop_phis.base.base,
                            &raw const phi,
                        ),
                    );
                    if (*V8_FLAGS.p()).trace_maglev_phi_untagging.to_bool() {
                        {
                            rt::temp!(t, StdoutStream);
                            StdoutStream::construct(t.p());
                            basic_ostream::shl(
                                shl_4::<StdoutStream, *const PrintNode>(
                                    shl::<StdoutStream, 23>(
                                        shl_stdout_stream::<EnumSet<UseRepresentation, i8>, UseRepresentation, i8>(
                                            shl::<StdoutStream, 26>(
                                                shl_stdout_stream::<
                                                    EnumSet<UseRepresentation, i8>,
                                                    UseRepresentation,
                                                    i8,
                                                >(
                                                    shl::<StdoutStream, 13>(
                                                        shl_4::<StdoutStream, *const PrintNodeLabel>(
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
                                ) as *mut basic_ostream,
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

pub trait PostProcessGraph: Sized {
    unsafe fn post_process_graph(this: *mut Self, graph: *mut Graph);
}

impl PostProcessGraph for RecomputePhiUseHintsProcessor {
    #[inline(always)]
    unsafe fn post_process_graph(this: *mut Self, graph: *mut Graph) {
        RecomputePhiUseHintsProcessor::post_process_graph(this, graph)
    }
}

impl Call for PostProcessGraphClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self, input: *mut ValueNode) { PostProcessGraphClosure::call(this, input) }
}

impl PostProcessBasicBlock for RecomputePhiUseHintsProcessor {
    #[inline(always)]
    unsafe fn post_process_basic_block(this: *mut Self, block: *mut BasicBlock) -> BlockProcessResult {
        RecomputePhiUseHintsProcessor::post_process_basic_block(this, block)
    }
}

impl PreProcessBasicBlock for RecomputePhiUseHintsProcessor {
    #[inline(always)]
    unsafe fn pre_process_basic_block(this: *mut Self, block: *mut BasicBlock) -> BlockProcessResult {
        RecomputePhiUseHintsProcessor::pre_process_basic_block(this, block)
    }
}

impl maglev_inlining::Process<JumpLoop> for RecomputePhiUseHintsProcessor {
    #[inline(always)]
    unsafe fn process(this: *mut Self, node: *mut JumpLoop, state: *const ProcessingState) -> ProcessResult {
        RecomputePhiUseHintsProcessor::process(this, node, state)
    }
}

impl maglev_inlining::Process<Phi> for RecomputePhiUseHintsProcessor {
    #[inline(always)]
    unsafe fn process(this: *mut Self, node: *mut Phi, state: *const ProcessingState) -> ProcessResult {
        RecomputePhiUseHintsProcessor::process_phi(this, node, state)
    }
}

impl maglev_inlining::Process<CheckSmi> for RecomputePhiUseHintsProcessor {
    #[inline(always)]
    unsafe fn process(this: *mut Self, node: *mut CheckSmi, state: *const ProcessingState) -> ProcessResult {
        RecomputePhiUseHintsProcessor::process_check_smi(this, node, state)
    }
}

impl maglev_inlining::Process<AssumeType> for RecomputePhiUseHintsProcessor {
    #[inline(always)]
    unsafe fn process(this: *mut Self, node: *mut AssumeType, state: *const ProcessingState) -> ProcessResult {
        RecomputePhiUseHintsProcessor::process_assume_type(this, node, state)
    }
}

impl maglev_inlining::Process_2 for RecomputePhiUseHintsProcessor {
    #[inline(always)]
    unsafe fn process(this: *mut Self, node: *mut NodeBase, state: *const ProcessingState) -> ProcessResult {
        RecomputePhiUseHintsProcessor::process_node_base(this, node, state)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AnyUseMarkingProcessor {
    pub stores_to_allocations: VectorNodePtrAllocator_3,
    pub drop_uses_stack: SmallVector<*mut ValueNode, 8>,
    pub run_maglev_escape_analysis: bool,
}

pub trait ConstructMove: Sized {
    unsafe fn construct_move(this: *mut Self, p1: *mut Self);
}

impl AnyUseMarkingProcessor {
    #[inline]
    pub unsafe fn construct_move(this: *mut Self, p1: *mut Self) {
        (*this).stores_to_allocations = VectorNodePtrAllocator_3::new_move(&raw mut (*p1).stores_to_allocations);
        <SmallVector<*mut ValueNode, 8>>::construct_move::<{ INLINE_SIZE_8 }, 0>(
            &raw mut (*this).drop_uses_stack,
            &raw mut (*p1).drop_uses_stack,
        );
        (*this).run_maglev_escape_analysis = (*p1).run_maglev_escape_analysis;
    }
}

pub trait Destroy: Sized {
    unsafe fn destroy(this: *mut Self);
}

impl AnyUseMarkingProcessor {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        <SmallVector<*mut ValueNode, 8>>::destroy(&raw mut (*this).drop_uses_stack);
        VectorNodePtrAllocator_3::destroy(&raw mut (*this).stores_to_allocations);
    }
}

impl ConstructMove for AnyUseMarkingProcessor {
    #[inline(always)]
    unsafe fn construct_move(this: *mut Self, p1: *mut Self) { AnyUseMarkingProcessor::construct_move(this, p1) }
}

impl Destroy for AnyUseMarkingProcessor {
    #[inline(always)]
    unsafe fn destroy(this: *mut Self) { AnyUseMarkingProcessor::destroy(this) }
}

impl AnyUseMarkingProcessor {
    /// TODO(victorgomes): extract the escape analysis to a separate processor.
    #[inline]
    pub unsafe fn construct(this: *mut Self, run_maglev_escape_analysis: bool) {
        (*this).stores_to_allocations = VectorNodePtrAllocator_3::new();
        <SmallVector<*mut ValueNode, 8>>::construct_3(&raw mut (*this).drop_uses_stack);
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
            &raw const (*NodeBase::input(node as *mut NodeBase, 0).node()).base.base,
        ) {
            VectorNodePtrAllocator_3::push_back_move_move(&raw mut (*this).stores_to_allocations, node as *mut Node);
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
            SmallVectorZoneAllocator::<*mut InlinedAllocation, 2>::begin(
                deps as *mut SmallVectorZoneAllocator<*mut InlinedAllocation, 2>,
            ),
            SmallVectorZoneAllocator::<*mut InlinedAllocation, 2>::end(
                deps as *mut SmallVectorZoneAllocator<*mut InlinedAllocation, 2>,
            ),
        ) {
            Self::escape_allocation(
                this,
                graph,
                dep,
                &raw mut (*__map_iterator::<TreeIteratorInlinedAllocation>::arrow(&MapInlinedAllocation::find_ptr(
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
        let mut begin = MapInlinedAllocation::begin(range as *mut MapInlinedAllocation);
        let end = MapInlinedAllocation::end(range as *mut MapInlinedAllocation);
        while ne::<
            *mut InlinedAllocation,
            SmallZoneVector<*mut InlinedAllocation, 2>,
            __tree_node<ValueTypeInlinedAllocation, PairInlinedAllocationPtrConst>,
        >(begin, end)
        {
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
            VectorNodePtrAllocator_3::begin(&raw mut (*this).stores_to_allocations).__i,
            VectorNodePtrAllocator_3::end(&raw mut (*this).stores_to_allocations).__i,
        ) {
            let alloc_ = NodeBase::cast::<InlinedAllocation>(
                &raw mut (*NodeBase::input(node as *mut NodeBase, 0).node()).base.base,
            );
            // Since we don't analyze if allocations will escape until a fixpoint,
            // this could drop an use of an allocation and turn it non-escaping.
            if InlinedAllocation::has_been_analysed(alloc_) && InlinedAllocation::has_been_elided(alloc_) {
                // Skip first input.
                let mut i: i32 = 1;
                while i < NodeBase::input_count(node as *const NodeBase) {
                    Self::drop_input_uses(this, NodeBase::input(node as *mut NodeBase, i));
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
            let current = *<SmallVector<*mut ValueNode, 8>>::back(&raw mut (*this).drop_uses_stack);
            <SmallVector<*mut ValueNode, 8>>::pop_back(&raw mut (*this).drop_uses_stack, 1);
            let mut range = NodeBase::inputs(&raw mut (*current).base.base);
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

impl PostProcessBasicBlock for AnyUseMarkingProcessor {
    #[inline(always)]
    unsafe fn post_process_basic_block(this: *mut Self, block: *mut BasicBlock) -> BlockProcessResult {
        AnyUseMarkingProcessor::post_process_basic_block(this, block)
    }
}

impl PreProcessBasicBlock for AnyUseMarkingProcessor {
    #[inline(always)]
    unsafe fn pre_process_basic_block(this: *mut Self, block: *mut BasicBlock) -> BlockProcessResult {
        AnyUseMarkingProcessor::pre_process_basic_block(this, block)
    }
}

pub trait Process<NodeT, T, U>: Sized {
    unsafe fn process(this: *mut Self, node: *mut NodeT, state: *const ProcessingState) -> ProcessResult;
}

impl<NodeT: Copy> Process<NodeT, (), ()> for AnyUseMarkingProcessor {
    #[inline(always)]
    unsafe fn process(this: *mut Self, node: *mut NodeT, state: *const ProcessingState) -> ProcessResult {
        AnyUseMarkingProcessor::process::<NodeT>(this, node, state)
    }
}

pub trait Process_2<T>: Sized {
    unsafe fn process(this: *mut Self, node: *mut T, p2: *const ProcessingState) -> ProcessResult;
}

impl Process_2<Dead> for AnyUseMarkingProcessor {
    #[inline(always)]
    unsafe fn process(this: *mut Self, node: *mut Dead, state: *const ProcessingState) -> ProcessResult {
        AnyUseMarkingProcessor::process_dead(this, node, state)
    }
}

impl PostProcessGraph for AnyUseMarkingProcessor {
    #[inline(always)]
    unsafe fn post_process_graph(this: *mut Self, graph: *mut Graph) {
        AnyUseMarkingProcessor::post_process_graph(this, graph)
    }
}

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
        let mut begin = <ThreadedListBase<InlinedAllocation>>::begin(range);
        let end = <ThreadedListBase<InlinedAllocation>>::end(range);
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
            if (*V8_FLAGS.p()).trace_maglev_escape_analysis.to_bool() {
                basic_ostream::shl(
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
        if (*V8_FLAGS.p()).trace_maglev_escape_analysis.to_bool() && Self::is_sweepable_dead_node::<NodeT>(node) {
            let object = NodeBase::cast::<InlinedAllocation>(
                &raw mut (*NodeBase::input(node as *mut NodeBase, 0).node()).base.base,
            );
            basic_ostream::shl(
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
        let object = NodeBase::try_cast::<InlinedAllocation, { NodeBase::OPCODE_OF_INLINED_ALLOCATION as u16 }>(
            &raw mut (*NodeBase::input(node as *mut NodeBase, 0).node()).base.base,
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
        RawHashSetBasicBlockPtrZoneAllocator::insert_value(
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
        if ExceptionHandlerInfo::has_exception_handler(NodeBase::exception_handler_info(node as *mut NodeBase))
            && !ExceptionHandlerInfo::should_lazy_deopt(NodeBase::exception_handler_info(node as *mut NodeBase))
        {
            Self::mark_reachable(
                this,
                ExceptionHandlerInfo::catch_block(NodeBase::exception_handler_info(node as *mut NodeBase)),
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
        RawHashSetBasicBlockPtrZoneAllocator::contains::<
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

impl maglev_graph_optimizer::PostProcessBasicBlock for ReachableExceptionHandlerTracker {
    #[inline(always)]
    unsafe fn post_process_basic_block(this: *mut Self, block: *mut BasicBlock) -> BlockProcessResult {
        ReachableExceptionHandlerTracker::post_process_basic_block(this, block)
    }
}

impl maglev_graph_optimizer::PreProcessBasicBlock for ReachableExceptionHandlerTracker {
    #[inline(always)]
    unsafe fn pre_process_basic_block(this: *mut Self, block: *mut BasicBlock) -> BlockProcessResult {
        ReachableExceptionHandlerTracker::pre_process_basic_block(this, block)
    }
}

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
    pub unsafe fn process_2<NodeT: Copy, const N: usize, const M: u16, const K: u16>(
        this: *mut Self,
        node: *mut NodeT,
        state: *const ProcessingState,
    ) -> ProcessResult {
        // A value node is CSE'd by overwriting it in place with an Identity to
        // its equivalent. The Identity stores the equivalent in input slot 0, so
        // a zero-input value cannot be eliminated here. Checks produce no value
        // and are just removed, so they stay eligible regardless of input count.
        // TODO(victorgomes): Support CSE of zero-input value nodes.
        Self::try_cse_2::<NodeT, N, M, K>(this, node)
    }

    #[inline]
    pub unsafe fn process_3<NodeT: Copy, const N: usize, T: Copy, const M: u16, const K: u16>(
        this: *mut Self,
        node: *mut NodeT,
        state: *const ProcessingState,
    ) -> ProcessResult
    where
        *mut HashNodeClosure<NodeT>: Apply_3<T, usize, T, M>,
        NodeT: Options<T>,
        *mut CommonSubexpressionEliminationProcessorTryCSEClosure<NodeT, array<*mut ValueNode, N>>:
            Apply_3<T, *mut NodeT, T, M>,
    {
        // A value node is CSE'd by overwriting it in place with an Identity to
        // its equivalent. The Identity stores the equivalent in input slot 0, so
        // a zero-input value cannot be eliminated here. Checks produce no value
        // and are just removed, so they stay eligible regardless of input count.
        // TODO(victorgomes): Support CSE of zero-input value nodes.
        Self::try_cse_3::<NodeT, N, T, M, K>(this, node)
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
    pub unsafe fn process_4<NodeT: Copy, const N: usize, T: Copy, const M: u16, const K: u16>(
        this: *mut Self,
        node: *mut NodeT,
        state: *const ProcessingState,
    ) -> ProcessResult
    where
        usize: FastHashCombine<*const T, *const T>,
        NodeT: Options<tuple<T>>,
        *const tuple<T>: Eq<*const tuple<*const T>>,
    {
        // A value node is CSE'd by overwriting it in place with an Identity to
        // its equivalent. The Identity stores the equivalent in input slot 0, so
        // a zero-input value cannot be eliminated here. Checks produce no value
        // and are just removed, so they stay eligible regardless of input count.
        // TODO(victorgomes): Support CSE of zero-input value nodes.
        Self::try_cse_4::<NodeT, N, T, M, K>(this, node)
    }

    #[inline]
    pub unsafe fn process_5<NodeT: Copy, const N: usize, const M: u16, const K: u16, const L: u16>(
        this: *mut Self,
        node: *mut NodeT,
        state: *const ProcessingState,
    ) -> ProcessResult
    where
        *mut CommonSubexpressionEliminationProcessorTryCSEClosure<NodeT, array<*mut ValueNode, N>>: Apply_2<
                tuple_5,
                *mut NodeT,
                CommonSubexpressionEliminationProcessorTryCSEClosure<NodeT, array<*mut ValueNode, N>>,
                tuple_5,
                (),
                K,
                0,
                0,
                0,
            >,
    {
        // A value node is CSE'd by overwriting it in place with an Identity to
        // its equivalent. The Identity stores the equivalent in input slot 0, so
        // a zero-input value cannot be eliminated here. Checks produce no value
        // and are just removed, so they stay eligible regardless of input count.
        // TODO(victorgomes): Support CSE of zero-input value nodes.
        Self::try_cse::<NodeT, N, M, K, L>(this, node)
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
        Self::try_cse_5::<NodeT, N, M>(this, node)
    }

    #[inline]
    pub unsafe fn process_7<NodeT: Copy, const N: u16, const M: u16>(
        this: *mut Self,
        node: *mut NodeT,
        state: *const ProcessingState,
    ) -> ProcessResult {
        // A value node is CSE'd by overwriting it in place with an Identity to
        // its equivalent. The Identity stores the equivalent in input slot 0, so
        // a zero-input value cannot be eliminated here. Checks produce no value
        // and are just removed, so they stay eligible regardless of input count.
        // TODO(victorgomes): Support CSE of zero-input value nodes.
        Self::try_cse_6::<NodeT, N, M>(this, node)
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
    pub unsafe fn try_cse_2<NodeT: Copy, const N: usize, const M: u16, const K: u16>(
        this: *mut Self,
        node: *mut NodeT,
    ) -> ProcessResult {
        let mut inputs = rt::room::<array<*mut ValueNode, N>>();
        let mut i: i32 = 0;
        for input in rt::each(
            array::<*mut ValueNode, N>::begin(&raw mut inputs).__i,
            array::<*mut ValueNode, N>::end(&raw mut inputs).__i,
        ) {
            *input = ValueNode::unwrap_identities(NodeBase::input_node(node as *mut NodeBase, i));
            i = i.wrapping_add(1);
        }
        let mut hash = hash_node::<NodeT, array<*mut ValueNode, N>, M>(node, &raw mut inputs);
        let equivalent = apply_tuple_3::<
            *mut CommonSubexpressionEliminationProcessorTryCSEClosure<NodeT, array<*mut ValueNode, N>>,
            *mut NodeT,
            CommonSubexpressionEliminationProcessorTryCSEClosure<NodeT, array<*mut ValueNode, N>>,
            M,
        >(
            &mut CommonSubexpressionEliminationProcessorTryCSEClosure::<NodeT, array<*mut ValueNode, N>> {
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
    pub unsafe fn try_cse_3<NodeT: Copy, const N: usize, T: Copy, const M: u16, const K: u16>(
        this: *mut Self,
        node: *mut NodeT,
    ) -> ProcessResult
    where
        *mut HashNodeClosure<NodeT>: Apply_3<T, usize, T, M>,
        NodeT: Options<T>,
        *mut CommonSubexpressionEliminationProcessorTryCSEClosure<NodeT, array<*mut ValueNode, N>>:
            Apply_3<T, *mut NodeT, T, M>,
    {
        let mut inputs = rt::room::<array<*mut ValueNode, N>>();
        let mut i: i32 = 0;
        for input in rt::each(
            array::<*mut ValueNode, N>::begin(&raw mut inputs).__i,
            array::<*mut ValueNode, N>::end(&raw mut inputs).__i,
        ) {
            *input = ValueNode::unwrap_identities(NodeBase::input_node(node as *mut NodeBase, i));
            i = i.wrapping_add(1);
        }
        let mut hash = hash_node_2::<NodeT, array<*mut ValueNode, N>, T, M>(node, &raw mut inputs);
        let equivalent =
            <*mut CommonSubexpressionEliminationProcessorTryCSEClosure<NodeT, array<*mut ValueNode, N>> as Apply_3<
                T,
                *mut NodeT,
                T,
                M,
            >>::apply(
                &mut CommonSubexpressionEliminationProcessorTryCSEClosure::<NodeT, array<*mut ValueNode, N>> {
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
    pub unsafe fn try_cse_assert_peeled(this: *mut Self, node: *mut AssertPeeled) -> ProcessResult {
        rt::local!(inputs, Array0_2<*mut ValueNode>);
        let mut i: i32 = 0;
        for input in
            rt::each(Array0_2::<*mut ValueNode>::begin(inputs).__i, Array0_2::<*mut ValueNode>::end(inputs).__i)
        {
            *input = ValueNode::unwrap_identities(NodeBase::input_node(node as *mut NodeBase, i));
            i = i.wrapping_add(1);
        }
        let mut hash = hash_node_2::<
            AssertPeeled,
            Array0_2<*mut ValueNode>,
            tuple<bool>,
            { NodeBase::OPCODE_OF_ASSERT_PEELED as u16 },
        >(node, inputs);
        let equivalent = apply_move_4::<
            CommonSubexpressionEliminationProcessorTryCSEClosureAssertPeeled,
            bool,
            *mut AssertPeeled,
            tuple<bool>,
            { NodeBase::OPCODE_OF_ASSERT_PEELED as u16 },
        >(
            &mut CommonSubexpressionEliminationProcessorTryCSEClosureAssertPeeled {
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
    pub unsafe fn try_cse_4<NodeT: Copy, const N: usize, T: Copy, const M: u16, const K: u16>(
        this: *mut Self,
        node: *mut NodeT,
    ) -> ProcessResult
    where
        usize: FastHashCombine<*const T, *const T>,
        NodeT: Options<tuple<T>>,
        *const tuple<T>: Eq<*const tuple<*const T>>,
    {
        let mut inputs = rt::room::<array<*mut ValueNode, N>>();
        let mut i: i32 = 0;
        for input in rt::each(
            array::<*mut ValueNode, N>::begin(&raw mut inputs).__i,
            array::<*mut ValueNode, N>::end(&raw mut inputs).__i,
        ) {
            *input = ValueNode::unwrap_identities(NodeBase::input_node(node as *mut NodeBase, i));
            i = i.wrapping_add(1);
        }
        let mut hash = hash_node_2::<NodeT, array<*mut ValueNode, N>, tuple<T>, M>(node, &raw mut inputs);
        let equivalent = apply_move_4::<
            CommonSubexpressionEliminationProcessorTryCSEClosure<NodeT, array<*mut ValueNode, N>>,
            T,
            *mut NodeT,
            tuple<T>,
            M,
        >(
            &mut CommonSubexpressionEliminationProcessorTryCSEClosure::<NodeT, array<*mut ValueNode, N>> {
                this_: this,
                hash: &raw mut hash,
                inputs: &raw mut inputs,
                _of: std::marker::PhantomData,
            },
            &mut <NodeT as Options<tuple<T>>>::options(node),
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
        *mut CommonSubexpressionEliminationProcessorTryCSEClosure<NodeT, array<*mut ValueNode, N>>: Apply_2<
                tuple_5,
                *mut NodeT,
                CommonSubexpressionEliminationProcessorTryCSEClosure<NodeT, array<*mut ValueNode, N>>,
                tuple_5,
                (),
                K,
                0,
                0,
                0,
            >,
    {
        let mut inputs = rt::room::<array<*mut ValueNode, N>>();
        let mut i: i32 = 0;
        for input in rt::each(
            array::<*mut ValueNode, N>::begin(&raw mut inputs).__i,
            array::<*mut ValueNode, N>::end(&raw mut inputs).__i,
        ) {
            *input = ValueNode::unwrap_identities(NodeBase::input_node(node as *mut NodeBase, i));
            i = i.wrapping_add(1);
        }
        let mut hash = hash_node::<NodeT, array<*mut ValueNode, N>, M>(node, &raw mut inputs);
        let equivalent =
            <*mut CommonSubexpressionEliminationProcessorTryCSEClosure<NodeT, array<*mut ValueNode, N>> as Apply_2<
                tuple_5,
                *mut NodeT,
                CommonSubexpressionEliminationProcessorTryCSEClosure<NodeT, array<*mut ValueNode, N>>,
                tuple_5,
                (),
                K,
                0,
                0,
                0,
            >>::apply(
                &mut CommonSubexpressionEliminationProcessorTryCSEClosure::<NodeT, array<*mut ValueNode, N>> {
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
    pub unsafe fn try_cse_5<NodeT: Copy, const N: u16, const M: u16>(
        this: *mut Self,
        node: *mut NodeT,
    ) -> ProcessResult {
        rt::local!(inputs, Array0_2<*mut ValueNode>);
        let mut i: i32 = 0;
        for input in
            rt::each(Array0_2::<*mut ValueNode>::begin(inputs).__i, Array0_2::<*mut ValueNode>::end(inputs).__i)
        {
            *input = ValueNode::unwrap_identities(NodeBase::input_node(node as *mut NodeBase, i));
            i = i.wrapping_add(1);
        }
        let mut hash = hash_node::<NodeT, Array0_2<*mut ValueNode>, N>(node, inputs);
        let equivalent = apply_tuple_3::<
            *mut CommonSubexpressionEliminationProcessorTryCSEClosure<NodeT, Array0_2<*mut ValueNode>>,
            *mut NodeT,
            CommonSubexpressionEliminationProcessorTryCSEClosure<NodeT, Array0_2<*mut ValueNode>>,
            N,
        >(
            &mut CommonSubexpressionEliminationProcessorTryCSEClosure::<NodeT, Array0_2<*mut ValueNode>> {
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
    pub unsafe fn try_cse_6<NodeT: Copy, const N: u16, const M: u16>(
        this: *mut Self,
        node: *mut NodeT,
    ) -> ProcessResult {
        let mut inputs = rt::room!(array<*mut ValueNode, 2>);
        let mut i: i32 = 0;
        for input in rt::each(
            array::<*mut ValueNode, 2>::begin(&raw mut inputs).__i,
            array::<*mut ValueNode, 2>::end(&raw mut inputs).__i,
        ) {
            *input = ValueNode::unwrap_identities(NodeBase::input_node(node as *mut NodeBase, i));
            i = i.wrapping_add(1);
        }
        canonicalize_commutative(&raw mut inputs);
        let mut hash = hash_node::<NodeT, array<*mut ValueNode, 2>, N>(node, &raw mut inputs);
        let equivalent = apply_tuple_3::<
            *mut CommonSubexpressionEliminationProcessorTryCSEClosure<NodeT, array<*mut ValueNode, 2>>,
            *mut NodeT,
            CommonSubexpressionEliminationProcessorTryCSEClosure<NodeT, array<*mut ValueNode, 2>>,
            N,
        >(
            &mut CommonSubexpressionEliminationProcessorTryCSEClosure::<NodeT, array<*mut ValueNode, 2>> {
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
            array::<*mut ValueNode, 1>::begin(&raw mut inputs).__i,
            array::<*mut ValueNode, 1>::end(&raw mut inputs).__i,
        ) {
            *input = ValueNode::unwrap_identities(NodeBase::input_node(node as *mut NodeBase, i));
            i = i.wrapping_add(1);
        }
        let mut hash = hash_node_float64_to_silenced_float64(node, &raw mut inputs);
        let equivalent = apply_try_cse_closure_2(
            &mut CommonSubexpressionEliminationProcessorTryCSEClosure::<
                Float64ToSilencedFloat64,
                array<*mut ValueNode, 1>,
            > {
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
            array::<*mut ValueNode, 2>::begin(&raw mut inputs).__i,
            array::<*mut ValueNode, 2>::end(&raw mut inputs).__i,
        ) {
            *input = ValueNode::unwrap_identities(NodeBase::input_node(node as *mut NodeBase, i));
            i = i.wrapping_add(1);
        }
        canonicalize_commutative(&raw mut inputs);
        let mut hash = hash_node_2::<
            StringEqual,
            array<*mut ValueNode, 2>,
            tuple<StringEqualInputMode>,
            { NodeBase::OPCODE_OF_STRING_EQUAL as u16 },
        >(node, &raw mut inputs);
        let equivalent = apply_move_4::<
            CommonSubexpressionEliminationProcessorTryCSEClosureStringEqual,
            StringEqualInputMode,
            *mut StringEqual,
            tuple<StringEqualInputMode>,
            { NodeBase::OPCODE_OF_STRING_EQUAL as u16 },
        >(
            &mut CommonSubexpressionEliminationProcessorTryCSEClosureStringEqual {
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
            array::<*mut ValueNode, 1>::begin(&raw mut inputs).__i,
            array::<*mut ValueNode, 1>::end(&raw mut inputs).__i,
        ) {
            *input = ValueNode::unwrap_identities(NodeBase::input_node(node as *mut NodeBase, i));
            i = i.wrapping_add(1);
        }
        let mut hash = hash_node_throw_reference_error_if_tdz_hole(node, &raw mut inputs);
        let equivalent = apply_move_4::<
            CommonSubexpressionEliminationProcessorTryCSEClosure<ThrowReferenceErrorIfTdzHole>,
            NameRef,
            *mut ThrowReferenceErrorIfTdzHole,
            tuple<NameRef>,
            { NodeBase::OPCODE_OF_THROW_REFERENCE_ERROR_IF_TDZ_HOLE as u16 },
        >(
            &mut CommonSubexpressionEliminationProcessorTryCSEClosure::<
                ThrowReferenceErrorIfTdzHole,
                array<*mut ValueNode, 1>,
            > {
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
pub struct CommonSubexpressionEliminationProcessorTryCSEClosure<NodeT, T = array<*mut ValueNode, 1>> {
    pub this_: *mut CommonSubexpressionEliminationProcessor,
    pub hash: *mut u32,
    pub inputs: *mut T,
    pub _of: std::marker::PhantomData<NodeT>,
}

impl<NodeT: Copy, T: Copy> CommonSubexpressionEliminationProcessorTryCSEClosure<NodeT, T> {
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
    pub unsafe fn call_3<opts_auto0: Copy, const N: u16>(this: *const Self, opts: *const opts_auto0) -> *mut NodeT
    where
        KnownNodeAspects: FindExpression_2<T, *const opts_auto0, NodeT, *const opts_auto0, N, opts_auto0>,
    {
        <KnownNodeAspects as FindExpression_2<T, *const opts_auto0, NodeT, *const opts_auto0, N, opts_auto0>>::find_expression(CommonSubexpressionEliminationProcessor::known_node_aspects((*this).this_), *(*this).hash, (*this).inputs, opts)
    }
}

impl<NodeT: Copy, const N: usize>
    CommonSubexpressionEliminationProcessorTryCSEClosure<NodeT, array<*mut ValueNode, N>>
{
    #[inline]
    pub unsafe fn call_2<opts_auto0: Copy, opts_auto1: Copy, const M: u16>(
        this: *const Self,
        opts: *const opts_auto0,
        opts_2: *const opts_auto1,
    ) -> *mut NodeT
    where
        *const tuple_2<opts_auto0, opts_auto1>: Eq<*const tuple_2<*const opts_auto0, *const opts_auto1>>,
        NodeT: Options<tuple_2<opts_auto0, opts_auto1>>,
    {
        KnownNodeAspects::find_expression_2::<
            N,
            *const opts_auto0,
            *const opts_auto1,
            NodeT,
            M,
            opts_auto0,
            opts_auto1,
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

impl CommonSubexpressionEliminationProcessorTryCSEClosure<CheckInstanceType> {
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

impl CommonSubexpressionEliminationProcessorTryCSEClosure<Float64ToSilencedFloat64> {
    #[inline]
    pub unsafe fn call_float64_to_silenced_float64(this: *const Self) -> *mut Float64ToSilencedFloat64 {
        KnownNodeAspects::find_expression_float64_to_silenced_float64(
            CommonSubexpressionEliminationProcessor::known_node_aspects((*this).this_),
            *(*this).hash,
            (*this).inputs,
        )
    }
}

impl CommonSubexpressionEliminationProcessorTryCSEClosureNewConsString {
    #[inline]
    pub unsafe fn call_new_cons_string(this: *const Self) -> *mut NewConsString {
        KnownNodeAspects::find_expression_new_cons_string(
            CommonSubexpressionEliminationProcessor::known_node_aspects((*this).this_),
            *(*this).hash,
            (*this).inputs,
        )
    }
}

impl maglev_graph_optimizer::PreProcessBasicBlock for CommonSubexpressionEliminationProcessor {
    #[inline(always)]
    unsafe fn pre_process_basic_block(this: *mut Self, block: *mut BasicBlock) -> BlockProcessResult {
        CommonSubexpressionEliminationProcessor::pre_process_basic_block(this, block)
    }
}

impl maglev_graph_optimizer::PostProcessBasicBlock for CommonSubexpressionEliminationProcessor {
    #[inline(always)]
    unsafe fn post_process_basic_block(this: *mut Self, block: *mut BasicBlock) -> BlockProcessResult {
        CommonSubexpressionEliminationProcessor::post_process_basic_block(this, block)
    }
}

pub type CommonSubexpressionEliminationProcessorTryCSEClosureNewConsString =
    CommonSubexpressionEliminationProcessorTryCSEClosure<NewConsString, array<*mut ValueNode, 3>>;

pub type CommonSubexpressionEliminationProcessorTryCSEClosureFloat64Ieee754Binary =
    CommonSubexpressionEliminationProcessorTryCSEClosure<Float64Ieee754Binary, array<*mut ValueNode, 2>>;

pub type CommonSubexpressionEliminationProcessorTryCSEClosureInt32Divide =
    CommonSubexpressionEliminationProcessorTryCSEClosure<Int32Divide, array<*mut ValueNode, 2>>;

pub type CommonSubexpressionEliminationProcessorTryCSEClosureBigIntCompare =
    CommonSubexpressionEliminationProcessorTryCSEClosure<BigIntCompare, array<*mut ValueNode, 2>>;

pub type CommonSubexpressionEliminationProcessorTryCSEClosureFloat64Divide =
    CommonSubexpressionEliminationProcessorTryCSEClosure<Float64Divide, array<*mut ValueNode, 2>>;

pub type CommonSubexpressionEliminationProcessorTryCSEClosureTaggedNotEqual =
    CommonSubexpressionEliminationProcessorTryCSEClosure<TaggedNotEqual, array<*mut ValueNode, 2>>;

pub type CommonSubexpressionEliminationProcessorTryCSEClosureInt32BitwiseAnd =
    CommonSubexpressionEliminationProcessorTryCSEClosure<Int32BitwiseAnd, array<*mut ValueNode, 2>>;

pub type CommonSubexpressionEliminationProcessorTryCSEClosureInt32SubtractWithOverflow =
    CommonSubexpressionEliminationProcessorTryCSEClosure<Int32SubtractWithOverflow, array<*mut ValueNode, 2>>;

pub type CommonSubexpressionEliminationProcessorTryCSEClosureInt32Subtract =
    CommonSubexpressionEliminationProcessorTryCSEClosure<Int32Subtract, array<*mut ValueNode, 2>>;

pub type CommonSubexpressionEliminationProcessorTryCSEClosureFloat64Exponentiate =
    CommonSubexpressionEliminationProcessorTryCSEClosure<Float64Exponentiate, array<*mut ValueNode, 2>>;

pub type CommonSubexpressionEliminationProcessorTryCSEClosureCheckJSDataViewBounds =
    CommonSubexpressionEliminationProcessorTryCSEClosure<CheckJSDataViewBounds, array<*mut ValueNode, 2>>;

pub type CommonSubexpressionEliminationProcessorTryCSEClosureInt32DivideWithOverflow =
    CommonSubexpressionEliminationProcessorTryCSEClosure<Int32DivideWithOverflow, array<*mut ValueNode, 2>>;

pub type CommonSubexpressionEliminationProcessorTryCSEClosureStringEqual =
    CommonSubexpressionEliminationProcessorTryCSEClosure<StringEqual, array<*mut ValueNode, 2>>;

pub type CommonSubexpressionEliminationProcessorTryCSEClosureTaggedEqual =
    CommonSubexpressionEliminationProcessorTryCSEClosure<TaggedEqual, array<*mut ValueNode, 2>>;

pub type CommonSubexpressionEliminationProcessorTryCSEClosureFloat64Compare =
    CommonSubexpressionEliminationProcessorTryCSEClosure<Float64Compare, array<*mut ValueNode, 2>>;

pub type CommonSubexpressionEliminationProcessorTryCSEClosureCheckInt32Condition =
    CommonSubexpressionEliminationProcessorTryCSEClosure<CheckInt32Condition, array<*mut ValueNode, 2>>;

pub type CommonSubexpressionEliminationProcessorTryCSEClosureFloat64Max =
    CommonSubexpressionEliminationProcessorTryCSEClosure<Float64Max, array<*mut ValueNode, 2>>;

pub type CommonSubexpressionEliminationProcessorTryCSEClosureInt32MultiplyOverflownBits =
    CommonSubexpressionEliminationProcessorTryCSEClosure<Int32MultiplyOverflownBits, array<*mut ValueNode, 2>>;

pub type CommonSubexpressionEliminationProcessorTryCSEClosureInt32Compare =
    CommonSubexpressionEliminationProcessorTryCSEClosure<Int32Compare, array<*mut ValueNode, 2>>;

pub type CommonSubexpressionEliminationProcessorTryCSEClosureConsStringMap =
    CommonSubexpressionEliminationProcessorTryCSEClosure<ConsStringMap, array<*mut ValueNode, 2>>;

pub type CommonSubexpressionEliminationProcessorTryCSEClosureInt32Multiply =
    CommonSubexpressionEliminationProcessorTryCSEClosure<Int32Multiply, array<*mut ValueNode, 2>>;

pub type CommonSubexpressionEliminationProcessorTryCSEClosureInt32ShiftLeft =
    CommonSubexpressionEliminationProcessorTryCSEClosure<Int32ShiftLeft, array<*mut ValueNode, 2>>;

pub type CommonSubexpressionEliminationProcessorTryCSEClosureCheckTypedArrayBounds =
    CommonSubexpressionEliminationProcessorTryCSEClosure<CheckTypedArrayBounds, array<*mut ValueNode, 2>>;

pub type CommonSubexpressionEliminationProcessorTryCSEClosureThrowIfNotSuperConstructor =
    CommonSubexpressionEliminationProcessorTryCSEClosure<ThrowIfNotSuperConstructor, array<*mut ValueNode, 2>>;

pub type CommonSubexpressionEliminationProcessorTryCSEClosureInt32ShiftRightLogical =
    CommonSubexpressionEliminationProcessorTryCSEClosure<Int32ShiftRightLogical, array<*mut ValueNode, 2>>;

pub type CommonSubexpressionEliminationProcessorTryCSEClosureInt32AddWithOverflow =
    CommonSubexpressionEliminationProcessorTryCSEClosure<Int32AddWithOverflow, array<*mut ValueNode, 2>>;

pub type CommonSubexpressionEliminationProcessorTryCSEClosureInt32ShiftRight =
    CommonSubexpressionEliminationProcessorTryCSEClosure<Int32ShiftRight, array<*mut ValueNode, 2>>;

pub type CommonSubexpressionEliminationProcessorTryCSEClosureFloat64Min =
    CommonSubexpressionEliminationProcessorTryCSEClosure<Float64Min, array<*mut ValueNode, 2>>;

pub type CommonSubexpressionEliminationProcessorTryCSEClosureStringConcat =
    CommonSubexpressionEliminationProcessorTryCSEClosure<StringConcat, array<*mut ValueNode, 2>>;

pub type CommonSubexpressionEliminationProcessorTryCSEClosureBigIntBinaryOperation =
    CommonSubexpressionEliminationProcessorTryCSEClosure<BigIntBinaryOperation, array<*mut ValueNode, 2>>;

pub type CommonSubexpressionEliminationProcessorTryCSEClosureInt32BitwiseXor =
    CommonSubexpressionEliminationProcessorTryCSEClosure<Int32BitwiseXor, array<*mut ValueNode, 2>>;

pub type CommonSubexpressionEliminationProcessorTryCSEClosureInt32BitwiseOr =
    CommonSubexpressionEliminationProcessorTryCSEClosure<Int32BitwiseOr, array<*mut ValueNode, 2>>;

pub type CommonSubexpressionEliminationProcessorTryCSEClosureFloat64Multiply =
    CommonSubexpressionEliminationProcessorTryCSEClosure<Float64Multiply, array<*mut ValueNode, 2>>;

pub type CommonSubexpressionEliminationProcessorTryCSEClosureFloat64Subtract =
    CommonSubexpressionEliminationProcessorTryCSEClosure<Float64Subtract, array<*mut ValueNode, 2>>;

pub type CommonSubexpressionEliminationProcessorTryCSEClosureCheckDynamicValue =
    CommonSubexpressionEliminationProcessorTryCSEClosure<CheckDynamicValue, array<*mut ValueNode, 2>>;

pub type CommonSubexpressionEliminationProcessorTryCSEClosureFloat64SpeculateSafeAdd =
    CommonSubexpressionEliminationProcessorTryCSEClosure<Float64SpeculateSafeAdd, array<*mut ValueNode, 2>>;

pub type CommonSubexpressionEliminationProcessorTryCSEClosureInt32MultiplyWithOverflow =
    CommonSubexpressionEliminationProcessorTryCSEClosure<Int32MultiplyWithOverflow, array<*mut ValueNode, 2>>;

pub type CommonSubexpressionEliminationProcessorTryCSEClosureFloat64SameValue =
    CommonSubexpressionEliminationProcessorTryCSEClosure<Float64SameValue, array<*mut ValueNode, 2>>;

pub type CommonSubexpressionEliminationProcessorTryCSEClosureInt32ModulusWithOverflow =
    CommonSubexpressionEliminationProcessorTryCSEClosure<Int32ModulusWithOverflow, array<*mut ValueNode, 2>>;

pub type CommonSubexpressionEliminationProcessorTryCSEClosureAssertInt32 =
    CommonSubexpressionEliminationProcessorTryCSEClosure<AssertInt32, array<*mut ValueNode, 2>>;

pub type CommonSubexpressionEliminationProcessorTryCSEClosureCheckConstructResult =
    CommonSubexpressionEliminationProcessorTryCSEClosure<CheckConstructResult, array<*mut ValueNode, 2>>;

pub type CommonSubexpressionEliminationProcessorTryCSEClosureInt32Add =
    CommonSubexpressionEliminationProcessorTryCSEClosure<Int32Add, array<*mut ValueNode, 2>>;

pub type CommonSubexpressionEliminationProcessorTryCSEClosureFloat64Add =
    CommonSubexpressionEliminationProcessorTryCSEClosure<Float64Add, array<*mut ValueNode, 2>>;

pub type CommonSubexpressionEliminationProcessorTryCSEClosureFloat64Modulus =
    CommonSubexpressionEliminationProcessorTryCSEClosure<Float64Modulus, array<*mut ValueNode, 2>>;

pub type CommonSubexpressionEliminationProcessorTryCSEClosureDead =
    CommonSubexpressionEliminationProcessorTryCSEClosure<Dead, Array0_2<*mut ValueNode>>;

pub type CommonSubexpressionEliminationProcessorTryCSEClosureConstantGapMove =
    CommonSubexpressionEliminationProcessorTryCSEClosure<ConstantGapMove, Array0_2<*mut ValueNode>>;

pub type CommonSubexpressionEliminationProcessorTryCSEClosureGapMove =
    CommonSubexpressionEliminationProcessorTryCSEClosure<GapMove, Array0_2<*mut ValueNode>>;

pub type CommonSubexpressionEliminationProcessorTryCSEClosureTrap =
    CommonSubexpressionEliminationProcessorTryCSEClosure<Trap, Array0_2<*mut ValueNode>>;

pub type CommonSubexpressionEliminationProcessorTryCSEClosureAssertPeeled =
    CommonSubexpressionEliminationProcessorTryCSEClosure<AssertPeeled, Array0_2<*mut ValueNode>>;

impl<NodeT: Copy, T: Copy, const N: u16> selftest_selection::Call<*mut NodeT, N>
    for CommonSubexpressionEliminationProcessorTryCSEClosure<NodeT, T>
where
    KnownNodeAspects: FindExpression<T, NodeT, N>,
{
    #[inline(always)]
    unsafe fn call(this: *const Self) -> *mut NodeT {
        CommonSubexpressionEliminationProcessorTryCSEClosure::<NodeT, T>::call::<N>(this)
    }
}

impl<opts_auto0: Copy, opts_auto1: Copy, NodeT: Copy, const N: usize, const M: u16>
    Call_2<opts_auto0, opts_auto1, *mut NodeT, M>
    for CommonSubexpressionEliminationProcessorTryCSEClosure<NodeT, array<*mut ValueNode, N>>
where
    *const tuple_2<opts_auto0, opts_auto1>: Eq<*const tuple_2<*const opts_auto0, *const opts_auto1>>,
    NodeT: Options<tuple_2<opts_auto0, opts_auto1>>,
{
    #[inline(always)]
    unsafe fn call(this: *const Self, opts: *const opts_auto0, opts_2: *const opts_auto1) -> *mut NodeT {
        CommonSubexpressionEliminationProcessorTryCSEClosure::<NodeT, array<*mut ValueNode, N>>::call_2::<
            opts_auto0,
            opts_auto1,
            M,
        >(this, opts, opts_2)
    }
}

impl<opts_auto0: Copy, NodeT: Copy, T: Copy, const N: u16> isolate::Call<opts_auto0, *mut NodeT, N>
    for CommonSubexpressionEliminationProcessorTryCSEClosure<NodeT, T>
where
    KnownNodeAspects: FindExpression_2<T, *const opts_auto0, NodeT, *const opts_auto0, N, opts_auto0>,
{
    #[inline(always)]
    unsafe fn call(this: *const Self, opts: *const opts_auto0) -> *mut NodeT {
        CommonSubexpressionEliminationProcessorTryCSEClosure::<NodeT, T>::call_3::<opts_auto0, N>(this, opts)
    }
}

impl Call_3<*mut CheckInstanceType> for CommonSubexpressionEliminationProcessorTryCSEClosure<CheckInstanceType> {
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        opts: *const CheckType,
        opts_2: *const InstanceType,
        opts_3: *const InstanceType,
    ) -> *mut CheckInstanceType {
        <CommonSubexpressionEliminationProcessorTryCSEClosure<CheckInstanceType>>::call_check_type(
            this, opts, opts_2, opts_3,
        )
    }
}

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
    pub unsafe fn construct_move(this: *mut Self, p1: *mut Self) {
        (*this).graph = (*p1).graph;
        (*this).current_block = (*p1).current_block;
        <ZoneMap<*mut ValueNode, BoundsCheckInfo>>::construct_move(
            &raw mut (*this).current_block_bounds_checks,
            &raw mut (*p1).current_block_bounds_checks,
        );
        (*this).current_block_smi_safe = ZoneAbslFlatHashSetValueNode::new_move(&raw mut (*p1).current_block_smi_safe);
        (*this).scanned_current_block = (*p1).scanned_current_block;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        ZoneAbslFlatHashSetValueNode::destroy(&raw mut (*this).current_block_smi_safe);
        <ZoneMap<*mut ValueNode, BoundsCheckInfo>>::destroy(&raw mut (*this).current_block_bounds_checks);
    }
}

impl ConstructMove for BoundsCheckEliminationProcessor {
    #[inline(always)]
    unsafe fn construct_move(this: *mut Self, p1: *mut Self) {
        BoundsCheckEliminationProcessor::construct_move(this, p1)
    }
}

impl Destroy for BoundsCheckEliminationProcessor {
    #[inline(always)]
    unsafe fn destroy(this: *mut Self) { BoundsCheckEliminationProcessor::destroy(this) }
}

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
        RawHashSetValueNodePtrZoneAllocator::clear::<true>(&raw mut (*this).current_block_smi_safe.base.base);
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
        if Self::is_known_smi_safe(this, NodeBase::input_node(&raw mut (*node).base.base.base.base.base, 0)) {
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
        if Self::is_known_smi_safe(this, NodeBase::input_node(&raw mut (*node).base.base.base.base.base.base, 0)) {
            NodeBase::overwrite_with_identity_to(
                &raw mut (*node).base.base.base.base.base.base,
                NodeBase::input_node(&raw mut (*node).base.base.base.base.base.base, 0),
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
        let it = MapBoundsCheckInfo::find_ptr(&raw mut (*this).current_block_bounds_checks.base, &raw const length);
        if eq::<*mut ValueNode, BoundsCheckInfo, TreeNodeBoundsCheckInfo>(
            it,
            MapBoundsCheckInfo::end(&raw mut (*this).current_block_bounds_checks.base),
        ) {
            return false;
        }
        let parts = &raw mut (*__map_iterator::<TreeIteratorBoundsCheckInfo>::arrow(&raw const it)).second;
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
        let typed_bounds_check = NodeBase::try_cast::<
            CheckTypedArrayBounds,
            { NodeBase::OPCODE_OF_CHECK_TYPED_ARRAY_BOUNDS as u16 },
        >(node as *mut NodeBase);
        let index: *mut ValueNode;
        if !typed_bounds_check.is_null() {
            index = CheckTypedArrayBounds::index_input(typed_bounds_check).node();
            *length = CheckTypedArrayBounds::length_input(typed_bounds_check).node();
        } else {
            let int_bounds_check = NodeBase::try_cast::<
                CheckInt32Condition,
                { NodeBase::OPCODE_OF_CHECK_INT32_CONDITION as u16 },
            >(node as *mut NodeBase);
            if !int_bounds_check.is_null() {
                if matches!(CheckInt32Condition::condition(int_bounds_check), AssertCondition::UnsignedLessThan) {
                    index = NodeBase::input_node(&raw mut (*int_bounds_check).base.base.base.base.base, 0);
                    *length = NodeBase::input_node(&raw mut (*int_bounds_check).base.base.base.base.base, 1);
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
                let object = HeapConstant::object(NodeBase::cast::<HeapConstant>(&raw mut (*value).base.base)).base;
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
                return optional::<i32>::from_v(Int32Constant::value(NodeBase::cast::<Int32Constant>(
                    &raw mut (*value).base.base,
                )));
            }
            Opcode::Uint32Constant => {
                let uint32_value = Uint32Constant::value(NodeBase::cast::<Uint32Constant>(&raw mut (*value).base.base));
                if uint32_value <= 2147483647 {
                    return optional::from_v(uint32_value as i32);
                }
                return optional::<i32>::new_2();
            }
            Opcode::SmiConstant => {
                return optional::<i32>::from_v(
                    SmiConstant::value(NodeBase::cast::<SmiConstant>(&raw mut (*value).base.base)).value(),
                );
            }
            Opcode::Float64Constant => {
                let double_value = Float64::get_scalar(&Float64Constant::value(NodeBase::cast::<Float64Constant>(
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
        MapBoundsCheckInfo::insert_pair_3::<
            MapValueCompareBoundsCheckInfoVoid,
            LazySynthThreeWayComparatorBoundsCheckInfo,
        >(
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
                let node = *ZoneVector::<*mut Node>::index_const(nodes, i);
                if node.is_null() {
                    break 'next;
                }
                let mut index: i32 = 0;
                let mut length: *mut ValueNode = std::ptr::null_mut::<ValueNode>();
                if Self::try_get_constant_bounds_check(this, node, &raw mut index, &raw mut length) {
                    let it = MapBoundsCheckInfo::find_ptr(
                        &raw mut (*this).current_block_bounds_checks.base,
                        &raw const length,
                    );
                    if ne::<*mut ValueNode, BoundsCheckInfo, TreeNodeBoundsCheckInfo>(
                        it,
                        MapBoundsCheckInfo::end(&raw mut (*this).current_block_bounds_checks.base),
                    ) {
                        (*__map_iterator::<TreeIteratorBoundsCheckInfo>::arrow(&raw const it)).second.max_index =
                            (*__map_iterator::<TreeIteratorBoundsCheckInfo>::arrow(&raw const it))
                                .second
                                .max_index
                                .max(index);
                    } else {
                        // emitted=
                        MapBoundsCheckInfo::insert_pair_3::<
                            MapValueCompareBoundsCheckInfoVoid,
                            LazySynthThreeWayComparatorBoundsCheckInfo,
                        >(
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
        if !Self::is_smi_bounded_length(this, NodeBase::input_node(&raw mut (*node).base.base.base.base.base, 1)) {
            return;
        }
        RawHashSetValueNodePtrZoneAllocator::insert_move_move::<()>(
            &raw mut (*this).current_block_smi_safe.base.base,
            &mut ValueNode::unwrap_identities(NodeBase::input_node(&raw mut (*node).base.base.base.base.base, 0)),
        );
    }

    #[inline]
    pub unsafe fn is_known_smi_safe(this: *mut Self, node: *mut ValueNode) -> bool {
        RawHashSetValueNodePtrZoneAllocator::contains::<*mut ValueNode, *mut ValueNode, FlatHashSetPolicy<*mut ValueNode>>(
            &raw const (*this).current_block_smi_safe.base.base,
            &ValueNode::unwrap_identities(node),
        )
    }

    #[inline]
    pub unsafe fn is_smi_bounded_length(this: *mut Self, mut length: *mut ValueNode) -> bool {
        length = ValueNode::unwrap_identities(length);
        while NodeBase::is::<{ NodeBase::OPCODE_OF_CHECKED_SMI_UNTAG as u16 }>(&raw const (*length).base.base)
            || NodeBase::is::<{ NodeBase::OPCODE_OF_UNSAFE_SMI_UNTAG as u16 }>(&raw const (*length).base.base)
        {
            length = ValueNode::unwrap_identities(NodeBase::input_node(&raw mut (*length).base.base, 0));
        }
        let load = NodeBase::try_cast::<LoadTaggedField, { NodeBase::OPCODE_OF_LOAD_TAGGED_FIELD as u16 }>(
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

impl PostProcessBasicBlock for BoundsCheckEliminationProcessor {
    #[inline(always)]
    unsafe fn post_process_basic_block(this: *mut Self, block: *mut BasicBlock) -> BlockProcessResult {
        BoundsCheckEliminationProcessor::post_process_basic_block(this, block)
    }
}

impl PreProcessBasicBlock for BoundsCheckEliminationProcessor {
    #[inline(always)]
    unsafe fn pre_process_basic_block(this: *mut Self, block: *mut BasicBlock) -> BlockProcessResult {
        BoundsCheckEliminationProcessor::pre_process_basic_block(this, block)
    }
}

impl Process_2<CheckTypedArrayBounds> for BoundsCheckEliminationProcessor {
    #[inline(always)]
    unsafe fn process(
        this: *mut Self,
        node: *mut CheckTypedArrayBounds,
        state: *const ProcessingState,
    ) -> ProcessResult {
        BoundsCheckEliminationProcessor::process(this, node, state)
    }
}

impl Process_2<CheckInt32Condition> for BoundsCheckEliminationProcessor {
    #[inline(always)]
    unsafe fn process(this: *mut Self, node: *mut CheckInt32Condition, state: *const ProcessingState) -> ProcessResult {
        BoundsCheckEliminationProcessor::process_check_int32_condition(this, node, state)
    }
}

impl Process_2<CheckInt32IsSmi> for BoundsCheckEliminationProcessor {
    #[inline(always)]
    unsafe fn process(this: *mut Self, node: *mut CheckInt32IsSmi, p2: *const ProcessingState) -> ProcessResult {
        BoundsCheckEliminationProcessor::process_check_int32_is_smi(this, node, p2)
    }
}

impl Process_2<CheckedSmiSizedInt32> for BoundsCheckEliminationProcessor {
    #[inline(always)]
    unsafe fn process(this: *mut Self, node: *mut CheckedSmiSizedInt32, p2: *const ProcessingState) -> ProcessResult {
        BoundsCheckEliminationProcessor::process_checked_smi_sized_int32(this, node, p2)
    }
}

impl<NodeT: Copy> Process<NodeT, (), ()> for BoundsCheckEliminationProcessor {
    #[inline(always)]
    unsafe fn process(this: *mut Self, node: *mut NodeT, state: *const ProcessingState) -> ProcessResult {
        BoundsCheckEliminationProcessor::process_node::<NodeT>(this, node, state)
    }
}
