// Copyright 2025 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/maglev/maglev-range-analysis.h

use crate::imports::cout;
use crate::lib::optional::optional;
use crate::lib::ostream::{basic_ostream, print_str, shl, shl_3, shl_4};
use crate::lib::utility::pair;
use crate::src::ast::ast::Next_2;
use crate::src::base::logging::unreachable;
use crate::src::base::threaded_list::{ThreadedListBase, ThreadedListBaseIterator, ThreadedListBaseLessEqualConstraint};
use crate::src::base::vector::{Vector, VectorValueNodePtrHAMT};
use crate::src::common::globals::{MAX_UINT16, MAX_UINT8};
use crate::src::common::operation::Operation;
use crate::src::compiler::turboshaft::turbolev_graph_builder::Process_3;
use crate::src::copies::lib::ostream::endl;
use crate::src::flags::flags::V8_FLAGS;
use crate::src::maglev::hamt::{HAMT, HAMTIterator};
use crate::src::maglev::maglev_basic_block::{BasicBlock, Call};
use crate::src::maglev::maglev_graph::Graph;
use crate::src::maglev::maglev_graph_labeller::{PrintNodeBrief, print_print_node_brief};
use crate::src::maglev::maglev_graph_processor::{BlockProcessResult, GraphProcessor, ProcessResult, ProcessingState};
use crate::src::maglev::maglev_graph_serializer::New;
use crate::src::maglev::maglev_interpreter_frame_state::MergePointInterpreterFrameState;
use crate::src::maglev::maglev_ir::{
    BranchControlNode, BranchIfInt32Compare, BuiltinStringPrototypeCharCodeOrCodePointAt,
    BuiltinStringPrototypeCharCodeOrCodePointAtMode, CheckedSmiSizedInt32, CheckedSmiUntag, ControlNode,
    ExceptionHandlerInfo, Float64Add, Float64Multiply, Float64SpeculateSafeAdd, Float64Subtract, Int32Add,
    Int32AddWithOverflow, Int32BitwiseAnd, Int32BitwiseOr, Int32BitwiseXor, Int32Decrement, Int32DecrementWithOverflow,
    Int32Increment, Int32IncrementWithOverflow, Int32ModulusWithOverflow, Int32Multiply, Int32MultiplyWithOverflow,
    Int32ShiftLeft, Int32ShiftRight, Int32ShiftRightLogical, Int32Subtract, Int32SubtractWithOverflow, IsArrayLength,
    JumpLoop, LoadFixedArrayElement, LoadTaggedField, LoadType, LoadUnsignedIntConstantTypedArrayElement,
    LoadUnsignedIntTypedArrayElement, NodeBase, Opcode, Phi, UnconditionalControlNode, UnsafeSmiUntag, ValueNode,
    is_constant_node,
};
use crate::src::maglev::maglev_node_type::node_type;
use crate::src::maglev::maglev_range::{Range, print_range};
use crate::src::objects::elements_kind::ElementsKind;
use crate::src::objects::string::String;
use crate::src::utils::ostreams::StdoutStream;
use crate::src::zone::zone::Zone;
use crate::src::zone::zone_containers::ZoneVector;

macro_rules! trace_range {
    ($a:expr, $text:literal) => {
        if (*crate::src::flags::flags::V8_FLAGS.p()).trace_maglev_range_analysis.to_bool() {
            {
                rt::temp!(t, crate::src::utils::ostreams::StdoutStream);
                crate::src::utils::ostreams::StdoutStream::construct(t.p());
                crate::lib::ostream::basic_ostream::shl(
                    crate::lib::ostream::shl_4::<
                        crate::src::utils::ostreams::StdoutStream,
                        *const crate::src::maglev::maglev_range::Range,
                    >(
                        crate::lib::ostream::shl::<crate::src::utils::ostreams::StdoutStream, 23>(
                            t.live(),
                            rt::literal($text),
                        ),
                        $a,
                    ) as *mut crate::lib::ostream::basic_ostream,
                    Some(crate::src::copies::lib::ostream::endl),
                );
            }
        }
    };
}
pub(crate) use trace_range;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LessEqualConstraint {
    pub lhs: *mut ValueNode,
    pub rhs: *mut ValueNode,
    pub next: *mut LessEqualConstraint,
}

impl LessEqualConstraint {
    #[inline]
    pub unsafe fn new(lhs: *mut ValueNode, rhs: *mut ValueNode) -> Self {
        Self { lhs, rhs, next: std::ptr::null_mut::<Self>() }
    }

    #[inline]
    pub unsafe fn is(this: *mut Self, lhs: *mut ValueNode, rhs: *mut ValueNode) -> bool {
        (*this).lhs == lhs && (*this).rhs == rhs
    }

    #[inline]
    pub unsafe fn next(this: *mut Self) -> *mut *mut Self { &raw mut (*this).next }
}

impl Next_2 for LessEqualConstraint {
    #[inline(always)]
    unsafe fn next(this: *mut Self) -> *mut *mut LessEqualConstraint { LessEqualConstraint::next(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NodeRanges {
    pub graph: *mut Graph,
    pub block_states: Vector<NodeRangesBlockState>,
    pub ranges: VectorValueNodePtrHAMT,
    /// This is a very naive way to avoid CheckInt32Condition after a
    /// BranchIfInt32Compare(LessThan).
    pub less_equals: Vector<ThreadedListBaseLessEqualConstraint>,
}

/// A block's RangeMap is first copied from a predecessor (Initialized),
/// then also holds the block's own Phis and definitions (Processed).
#[repr(u8)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum NodeRangesBlockState {
    Uninitialized,
    Initialized,
    Processed,
}

impl NodeRanges {
    #[inline]
    pub unsafe fn new(graph: *mut Graph) -> Self {
        Self {
            graph,
            block_states: Zone::new_vector_with_value(
                Graph::zone(graph),
                Graph::max_block_id(graph) as usize,
                NodeRangesBlockState::Uninitialized,
            ),
            ranges: Zone::new_vector::<HAMT<*mut ValueNode, Range>>(
                Graph::zone(graph),
                Graph::max_block_id(graph) as usize,
            ),
            less_equals: Zone::new_vector_less_equal_constraint(
                Graph::zone(graph),
                Graph::max_block_id(graph) as usize,
            ),
        }
    }

    #[inline]
    pub unsafe fn get(this: *mut Self, block: *mut BasicBlock, node: *mut ValueNode) -> Range {
        if !Self::is_block_tracked(this, block) {
            return ValueNode::get_static_range(node);
        }
        let map = (*this).ranges.index(BasicBlock::id(block) as usize);
        let range = HAMT::<*mut ValueNode, Range>::find(map, &raw const node);
        if range.is_null() {
            return ValueNode::get_static_range(node);
        }
        *range
    }

    #[inline]
    pub unsafe fn initialize_range_if_missing(
        this: *mut Self,
        block: *mut BasicBlock,
        node: *mut ValueNode,
        range: Range,
    ) {
        let map = (*this).ranges.index(BasicBlock::id(block) as usize);
        if HAMT::<*mut ValueNode, Range>::find(map, &raw const node).is_null() {
            *map = HAMT::<*mut ValueNode, Range>::insert(map, Self::zone(this), node, range);
            if (*V8_FLAGS.p()).trace_maglev_range_analysis.to_bool() {
                {
                    rt::temp!(t, StdoutStream);
                    StdoutStream::construct(t.p());
                    basic_ostream::shl(
                        shl_4::<StdoutStream, *const Range>(
                            shl::<StdoutStream, 3>(
                                shl_4::<StdoutStream, *const PrintNodeBrief>(
                                    shl::<StdoutStream, 3>(
                                        shl_3::<StdoutStream, u32>(
                                            shl::<StdoutStream, 33>(
                                                t.live(),
                                                rt::literal(b"[ranges] Initializing in Block b\0"),
                                            ),
                                            BasicBlock::id(block),
                                        ),
                                        rt::literal(b": \0"),
                                    ),
                                    &PrintNodeBrief::new(&raw const (*node).base.base),
                                ),
                                rt::literal(b": \0"),
                            ),
                            &raw const range,
                        ) as *mut basic_ostream,
                        Some(endl),
                    );
                }
            }
        }
    }

    #[inline]
    pub unsafe fn union_update(this: *mut Self, block: *mut BasicBlock, node: *mut ValueNode, range: Range) {
        let map = (*this).ranges.index(BasicBlock::id(block) as usize);
        let current_range = HAMT::<*mut ValueNode, Range>::find(map, &raw const node);
        if current_range.is_null() {
            *map = HAMT::<*mut ValueNode, Range>::insert(map, Self::zone(this), node, range);
            if (*V8_FLAGS.p()).trace_maglev_range_analysis.to_bool() {
                {
                    rt::temp!(t, StdoutStream);
                    StdoutStream::construct(t.p());
                    basic_ostream::shl(
                        shl_4::<StdoutStream, *const Range>(
                            shl::<StdoutStream, 3>(
                                shl_4::<StdoutStream, *const PrintNodeBrief>(
                                    shl::<StdoutStream, 3>(
                                        shl_3::<StdoutStream, u32>(
                                            shl::<StdoutStream, 27>(
                                                t.live(),
                                                rt::literal(b"[ranges] Adding to Block b\0"),
                                            ),
                                            BasicBlock::id(block),
                                        ),
                                        rt::literal(b": \0"),
                                    ),
                                    &PrintNodeBrief::new(&raw const (*node).base.base),
                                ),
                                rt::literal(b": \0"),
                            ),
                            &raw const range,
                        ) as *mut basic_ostream,
                        Some(endl),
                    );
                }
            }
        } else {
            let new_range = Range::union_(*current_range, range);
            *map = HAMT::<*mut ValueNode, Range>::insert(map, Self::zone(this), node, new_range);
            if (*V8_FLAGS.p()).trace_maglev_range_analysis.to_bool() {
                {
                    rt::temp!(t, StdoutStream);
                    StdoutStream::construct(t.p());
                    basic_ostream::shl(
                        shl_4::<StdoutStream, *const Range>(
                            shl::<StdoutStream, 6>(
                                shl_4::<StdoutStream, *const Range>(
                                    shl::<StdoutStream, 9>(
                                        shl_4::<StdoutStream, *const PrintNodeBrief>(
                                            shl::<StdoutStream, 3>(
                                                shl_3::<StdoutStream, u32>(
                                                    shl::<StdoutStream, 33>(
                                                        t.live(),
                                                        rt::literal(b"[ranges] Union update in Block b\0"),
                                                    ),
                                                    BasicBlock::id(block),
                                                ),
                                                rt::literal(b": \0"),
                                            ),
                                            &PrintNodeBrief::new(&raw const (*node).base.base),
                                        ),
                                        rt::literal(b", from: \0"),
                                    ),
                                    current_range,
                                ),
                                rt::literal(b" to: \0"),
                            ),
                            &raw const new_range,
                        ) as *mut basic_ostream,
                        Some(endl),
                    );
                }
            }
        }
    }

    #[inline]
    pub unsafe fn print_ranges_for_block(this: *mut Self, id: i32) {
        print_str(basic_ostream::shl_i32(print_str(cout.p(), c"Block b".as_ptr()), id), c":".as_ptr());
        if matches!(*(*this).block_states.index(id as usize), NodeRangesBlockState::Uninitialized) {
            print_str(cout.p(), c" ranges not initialized.\n".as_ptr());
        }
        print_str(cout.p(), c"\n".as_ptr());
        let map = *(*this).ranges.index(id as usize);
        {
            let mut begin = rt::room!(HAMTIterator<*mut ValueNode, Range>);
            HAMT::<*mut ValueNode, Range>::begin(&raw mut begin, map);
            let _begin = rt::guard(&raw mut begin);
            let mut end = rt::room!(HAMTIterator<*mut ValueNode, Range>);
            HAMT::<*mut ValueNode, Range>::end(&raw mut end, map);
            let _end = rt::guard(&raw mut end);
            while HAMTIterator::<*mut ValueNode, Range>::ne(&raw const begin, &raw const end) {
                let pair { first: node, second: range } =
                    HAMTIterator::<*mut ValueNode, Range>::deref(&raw const begin);
                basic_ostream::shl(
                    print_range(
                        print_str(
                            print_print_node_brief(
                                print_str(cout.p(), c"  ".as_ptr()),
                                &PrintNodeBrief::new(&raw const (*node).base.base),
                            ),
                            c": ".as_ptr(),
                        ),
                        &raw const range,
                    ),
                    Some(endl),
                );
                HAMTIterator::<*mut ValueNode, Range>::inc(&raw mut begin);
            }
        }
    }

    #[inline]
    pub unsafe fn print(this: *mut Self) {
        print_str(cout.p(), c"Node ranges:\n".as_ptr());
        let range = Graph::blocks((*this).graph);
        for block in rt::values(ZoneVector::<*mut BasicBlock>::begin(range), ZoneVector::<*mut BasicBlock>::end(range))
        {
            Self::print_ranges_for_block(this, BasicBlock::id(block) as i32);
        }
    }

    #[inline]
    pub unsafe fn is_initialized(this: *const Self, block: *mut BasicBlock) -> bool {
        !matches!(*(*this).block_states.index(BasicBlock::id(block) as usize), NodeRangesBlockState::Uninitialized)
    }

    #[inline]
    pub unsafe fn mark_block_processed(this: *mut Self, block: *mut BasicBlock) {
        *(*this).block_states.index(BasicBlock::id(block) as usize) = NodeRangesBlockState::Processed;
    }

    #[inline]
    pub unsafe fn join(this: *mut Self, block: *mut BasicBlock, pred: *mut BasicBlock) {
        let map = (*this).ranges.index(BasicBlock::id(block) as usize);
        let pred_map = *(*this).ranges.index(BasicBlock::id(pred) as usize);
        let mut union_ranges = NodeRangesJoinClosure { _empty: 0 };
        match *(*this).block_states.index(BasicBlock::id(block) as usize) {
            NodeRangesBlockState::Uninitialized => {
                *map = pred_map;
                *(*this).block_states.index(BasicBlock::id(block) as usize) = NodeRangesBlockState::Initialized;
                if (*V8_FLAGS.p()).trace_maglev_range_analysis.to_bool() {
                    if (*V8_FLAGS.p()).trace_maglev_range_analysis.to_bool() {
                        {
                            rt::temp!(t, StdoutStream);
                            StdoutStream::construct(t.p());
                            basic_ostream::shl(
                                shl_3::<StdoutStream, u32>(
                                    shl::<StdoutStream, 14>(
                                        shl_3::<StdoutStream, u32>(
                                            shl::<StdoutStream, 30>(
                                                t.live(),
                                                rt::literal(b"[ranges] Initializing Block b\0"),
                                            ),
                                            BasicBlock::id(block),
                                        ),
                                        rt::literal(b" from Block b\0"),
                                    ),
                                    BasicBlock::id(pred),
                                ) as *mut basic_ostream,
                                Some(endl),
                            );
                        }
                    }
                    Self::print_ranges_for_block(this, BasicBlock::id(block) as i32);
                }
                return;
            }
            NodeRangesBlockState::Initialized => {
                // Absent keys mean get_static_range(), so drop non-shared keys.
                *map = HAMT::<*mut ValueNode, Range>::intersect::<*mut NodeRangesJoinClosure>(
                    map,
                    Self::zone(this),
                    pred_map,
                    &raw mut union_ranges,
                );
            }
            NodeRangesBlockState::Processed => {
                // Inherited keys are already shared by all preds (which never lose
                // keys), so merge_into is equivalent and keeps `block`'s definitions.
                *map = HAMT::<*mut ValueNode, Range>::merge_into::<*mut NodeRangesJoinClosure>(
                    map,
                    Self::zone(this),
                    pred_map,
                    &raw mut union_ranges,
                );
            }
        }
        if (*V8_FLAGS.p()).trace_maglev_range_analysis.to_bool() {
            if (*V8_FLAGS.p()).trace_maglev_range_analysis.to_bool() {
                {
                    rt::temp!(t, StdoutStream);
                    StdoutStream::construct(t.p());
                    basic_ostream::shl(
                        shl_3::<StdoutStream, u32>(
                            shl::<StdoutStream, 14>(
                                shl_3::<StdoutStream, u32>(
                                    shl::<StdoutStream, 25>(t.live(), rt::literal(b"[ranges] Merging Block b\0")),
                                    BasicBlock::id(pred),
                                ),
                                rt::literal(b" into Block b\0"),
                            ),
                            BasicBlock::id(block),
                        ) as *mut basic_ostream,
                        Some(endl),
                    );
                }
            }
            Self::print_ranges_for_block(this, BasicBlock::id(block) as i32);
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NodeRangesJoinClosure {
    pub _empty: u8,
}

impl NodeRangesJoinClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, r1: Range, r2: Range) -> Range { Range::union_(r1, r2) }
}

impl NodeRanges {
    #[inline]
    pub unsafe fn narrow_update(this: *mut Self, block: *mut BasicBlock, node: *mut ValueNode, narrowed_range: Range) {
        if is_constant_node(NodeBase::opcode(&raw const (*node).base.base)) {
            // Don't narrow update constants.
            return;
        }
        let map = (*this).ranges.index(BasicBlock::id(block) as usize);
        let current_range = HAMT::<*mut ValueNode, Range>::find(map, &raw const node);
        if current_range.is_null() {
            if (*V8_FLAGS.p()).trace_maglev_range_analysis.to_bool() {
                {
                    rt::temp!(t, StdoutStream);
                    StdoutStream::construct(t.p());
                    basic_ostream::shl(
                        shl_4::<StdoutStream, *const Range>(
                            shl::<StdoutStream, 3>(
                                shl_4::<StdoutStream, *const PrintNodeBrief>(
                                    shl::<StdoutStream, 3>(
                                        shl_3::<StdoutStream, u32>(
                                            shl::<StdoutStream, 34>(
                                                t.live(),
                                                rt::literal(b"[ranges] Narrow update in Block b\0"),
                                            ),
                                            BasicBlock::id(block),
                                        ),
                                        rt::literal(b": \0"),
                                    ),
                                    &PrintNodeBrief::new(&raw const (*node).base.base),
                                ),
                                rt::literal(b": \0"),
                            ),
                            &raw const narrowed_range,
                        ) as *mut basic_ostream,
                        Some(endl),
                    );
                }
            }
            *map = HAMT::<*mut ValueNode, Range>::insert(map, Self::zone(this), node, narrowed_range);
        } else if !narrowed_range.is_empty() {
            if (*V8_FLAGS.p()).trace_maglev_range_analysis.to_bool() {
                {
                    rt::temp!(t, StdoutStream);
                    StdoutStream::construct(t.p());
                    basic_ostream::shl(
                        shl_4::<StdoutStream, *const Range>(
                            shl::<StdoutStream, 7>(
                                shl_4::<StdoutStream, *const Range>(
                                    shl::<StdoutStream, 9>(
                                        shl_4::<StdoutStream, *const PrintNodeBrief>(
                                            shl::<StdoutStream, 3>(
                                                shl_3::<StdoutStream, u32>(
                                                    shl::<StdoutStream, 34>(
                                                        t.live(),
                                                        rt::literal(b"[ranges] Narrow update in Block b\0"),
                                                    ),
                                                    BasicBlock::id(block),
                                                ),
                                                rt::literal(b": \0"),
                                            ),
                                            &PrintNodeBrief::new(&raw const (*node).base.base),
                                        ),
                                        rt::literal(b", from: \0"),
                                    ),
                                    current_range,
                                ),
                                rt::literal(b", to: \0"),
                            ),
                            &raw const narrowed_range,
                        ) as *mut basic_ostream,
                        Some(endl),
                    );
                }
            }
            *map = HAMT::<*mut ValueNode, Range>::insert(map, Self::zone(this), node, narrowed_range);
        } else if (*V8_FLAGS.p()).trace_maglev_range_analysis.to_bool() {
            {
                rt::temp!(t, StdoutStream);
                StdoutStream::construct(t.p());
                basic_ostream::shl(
                    shl_4::<StdoutStream, *const Range>(
                        shl::<StdoutStream, 7>(
                            shl_4::<StdoutStream, *const Range>(
                                shl::<StdoutStream, 9>(
                                    shl_4::<StdoutStream, *const PrintNodeBrief>(
                                        shl_3::<StdoutStream, u32>(
                                            shl::<StdoutStream, 44>(
                                                t.live(),
                                                rt::literal(b"[ranges] Failed narrowing update in Block b\0"),
                                            ),
                                            BasicBlock::id(block),
                                        ),
                                        &PrintNodeBrief::new(&raw const (*node).base.base),
                                    ),
                                    rt::literal(b", from: \0"),
                                ),
                                current_range,
                            ),
                            rt::literal(b", to: \0"),
                        ),
                        &raw const narrowed_range,
                    ) as *mut basic_ostream,
                    Some(endl),
                );
            }
        }
    }

    #[inline]
    pub unsafe fn add_less_equal_constraint(
        this: *mut Self,
        block: *mut BasicBlock,
        lhs: *mut ValueNode,
        rhs: *mut ValueNode,
    ) {
        ThreadedListBaseLessEqualConstraint::add(
            (*this).less_equals.index(BasicBlock::id(block) as usize),
            Zone::make::<LessEqualConstraint>(Self::zone(this), LessEqualConstraint::new(lhs, rhs)),
        );
    }

    #[inline]
    pub unsafe fn is_less_equal_constraint(
        this: *mut Self,
        block: *mut BasicBlock,
        lhs: *mut ValueNode,
        rhs: *mut ValueNode,
    ) -> bool {
        if !Self::is_block_tracked(this, block) {
            return false;
        }
        let range = (*this).less_equals.index(BasicBlock::id(block) as usize);
        let mut begin = ThreadedListBaseLessEqualConstraint::begin(range);
        let end = ThreadedListBaseLessEqualConstraint::end(range);
        while !begin.eq(end) {
            let constraint = *<ThreadedListBaseIterator<LessEqualConstraint>>::deref(&raw mut begin);
            if LessEqualConstraint::is(constraint, lhs, rhs) {
                return true;
            }
            <ThreadedListBaseIterator<LessEqualConstraint>>::inc(&raw mut begin);
        }
        false
    }

    /// The graph optimizer that consumes these ranges can splice in new basic
    /// blocks (e.g. when expanding a node into a subgraph). Since range analysis
    /// does not run again over those blocks, they fall outside the analyzed id
    /// range and have no recorded ranges. Such untracked blocks are handled
    /// conservatively by returning the widest possible (static) range for their
    /// nodes.
    #[inline]
    pub unsafe fn is_block_tracked(this: *const Self, block: *mut BasicBlock) -> bool {
        BasicBlock::id(block) < (*this).block_states.size() as u32
    }

    #[inline]
    pub unsafe fn zone(this: *const Self) -> *mut Zone { Graph::zone((*this).graph) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RangeProcessor {
    pub ranges: *mut NodeRanges,
    pub current_block: *mut BasicBlock,
    pub is_done: bool,
}

impl RangeProcessor {
    #[inline]
    pub unsafe fn new(node_ranges: *mut NodeRanges) -> Self {
        Self { ranges: node_ranges, current_block: std::ptr::null_mut::<BasicBlock>(), is_done: false }
    }

    #[inline]
    pub unsafe fn pre_process_graph(this: *mut Self, graph: *mut Graph) { (*this).is_done = true; }

    #[inline]
    pub unsafe fn pre_process_basic_block(this: *mut Self, block: *mut BasicBlock) -> BlockProcessResult {
        (*this).current_block = block;
        NodeRanges::mark_block_processed((*this).ranges, block);
        if BasicBlock::has_phi(block) {
            Self::process_phis(this, block);
            if BasicBlock::is_loop(block) {
                // Resumable loop headers might not have a live forward predecessor:
                // that part of the code might be dead even though the loop is still
                // reachable via a resume point. Make sure we initialize phis in such
                // case. If the loop has a live predecessor, ProcessPhis is called
                // above, and this code is a no-op.
                Self::initialize_loop_phis_if_missing(this, block);
            }
        }
        BlockProcessResult::Continue
    }

    #[inline]
    pub unsafe fn post_process_basic_block(this: *mut Self, mut block: *mut BasicBlock) -> BlockProcessResult {
        let control = NodeBase::try_cast::<JumpLoop, { NodeBase::OPCODE_OF_JUMP_LOOP as u16 }>(
            BasicBlock::control_node(block) as *mut NodeBase,
        );
        if !control.is_null() {
            if !Self::process_loop_phis_backedge(
                this,
                UnconditionalControlNode::target(&raw const (*control).base.base.base.base),
                block,
            ) {
                // We didn't reach a fixpoint for this loop, try this loop header
                // again.
                (*this).is_done = false;
            }
        } else {
            let unconditional =
                NodeBase::try_cast_unconditional_control_node(BasicBlock::control_node(block) as *mut NodeBase);
            if !unconditional.is_null() {
                let succ = UnconditionalControlNode::target(unconditional);
                // Resume edges into a resumable loop bypass its forward predecessor.
                if !(BasicBlock::is_loop(succ)
                    && MergePointInterpreterFrameState::is_resumable_loop(BasicBlock::state(succ)))
                {
                    NodeRanges::join((*this).ranges, succ, block);
                }
            } else {
                BasicBlock::for_each_successor::<PostProcessBasicBlockClosure>(
                    block,
                    &mut PostProcessBasicBlockClosure { this_: this, block: &raw mut block },
                );
            }
        }
        BlockProcessResult::Continue
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PostProcessBasicBlockClosure {
    pub this_: *mut RangeProcessor,
    pub block: *mut *mut BasicBlock,
}

impl PostProcessBasicBlockClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, succ: *mut BasicBlock) {
        NodeRanges::join((*(*this).this_).ranges, succ, *(*this).block);
        // Because of split-edge, {succ} cannot have phis.
        RangeProcessor::process_node_base((*this).this_, BasicBlock::control_node(*(*this).block), succ);
    }
}

impl RangeProcessor {
    #[inline]
    pub unsafe fn process(this: *mut Self, node: *mut UnsafeSmiUntag, p2: *const ProcessingState) -> ProcessResult {
        Self::union_update(
            this,
            &raw mut (*node).base.base.base.base,
            Range::intersect(
                Self::get(this, NodeBase::input_node(&raw mut (*node).base.base.base.base.base.base, 0)),
                Range::smi(),
            ),
        );
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_checked_smi_untag(
        this: *mut Self,
        node: *mut CheckedSmiUntag,
        p2: *const ProcessingState,
    ) -> ProcessResult {
        Self::union_update(
            this,
            &raw mut (*node).base.base.base.base,
            Range::intersect(
                Self::get(this, NodeBase::input_node(&raw mut (*node).base.base.base.base.base.base, 0)),
                Range::smi(),
            ),
        );
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_checked_smi_sized_int32(
        this: *mut Self,
        node: *mut CheckedSmiSizedInt32,
        p2: *const ProcessingState,
    ) -> ProcessResult {
        Self::union_update(
            this,
            &raw mut (*node).base.base.base.base,
            Range::intersect(
                Self::get(this, NodeBase::input_node(&raw mut (*node).base.base.base.base.base.base, 0)),
                Range::smi(),
            ),
        );
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_int32_increment(
        this: *mut Self,
        node: *mut Int32Increment,
        p2: *const ProcessingState,
    ) -> ProcessResult {
        Self::union_update_truncating_int32(
            this,
            &raw mut (*node).base.base.base.base.base,
            Range::add(
                Self::get(this, NodeBase::input_node(&raw mut (*node).base.base.base.base.base.base.base, 0)),
                Range::new(1),
            ),
        );
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_int32_increment_with_overflow(
        this: *mut Self,
        node: *mut Int32IncrementWithOverflow,
        p2: *const ProcessingState,
    ) -> ProcessResult {
        Self::union_update_int32(
            this,
            &raw mut (*node).base.base.base.base.base,
            Range::add(
                Self::get(this, NodeBase::input_node(&raw mut (*node).base.base.base.base.base.base.base, 0)),
                Range::new(1),
            ),
        );
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_int32_add(this: *mut Self, node: *mut Int32Add, p2: *const ProcessingState) -> ProcessResult {
        Self::union_update_truncating_int32(
            this,
            &raw mut (*node).base.base.base.base.base,
            Range::add(
                Self::get(this, NodeBase::input_node(&raw mut (*node).base.base.base.base.base.base.base, 0)),
                Self::get(this, NodeBase::input_node(&raw mut (*node).base.base.base.base.base.base.base, 1)),
            ),
        );
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_int32_add_with_overflow(
        this: *mut Self,
        node: *mut Int32AddWithOverflow,
        p2: *const ProcessingState,
    ) -> ProcessResult {
        Self::union_update_int32(
            this,
            &raw mut (*node).base.base.base.base.base,
            Range::add(
                Self::get(this, NodeBase::input_node(&raw mut (*node).base.base.base.base.base.base.base, 0)),
                Self::get(this, NodeBase::input_node(&raw mut (*node).base.base.base.base.base.base.base, 1)),
            ),
        );
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_int32_decrement(
        this: *mut Self,
        node: *mut Int32Decrement,
        p2: *const ProcessingState,
    ) -> ProcessResult {
        Self::union_update_truncating_int32(
            this,
            &raw mut (*node).base.base.base.base.base,
            Range::sub(
                Self::get(this, NodeBase::input_node(&raw mut (*node).base.base.base.base.base.base.base, 0)),
                Range::new(1),
            ),
        );
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_int32_decrement_with_overflow(
        this: *mut Self,
        node: *mut Int32DecrementWithOverflow,
        p2: *const ProcessingState,
    ) -> ProcessResult {
        Self::union_update_int32(
            this,
            &raw mut (*node).base.base.base.base.base,
            Range::sub(
                Self::get(this, NodeBase::input_node(&raw mut (*node).base.base.base.base.base.base.base, 0)),
                Range::new(1),
            ),
        );
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_int32_subtract(
        this: *mut Self,
        node: *mut Int32Subtract,
        p2: *const ProcessingState,
    ) -> ProcessResult {
        Self::union_update_truncating_int32(
            this,
            &raw mut (*node).base.base.base.base.base,
            Range::sub(
                Self::get(this, NodeBase::input_node(&raw mut (*node).base.base.base.base.base.base.base, 0)),
                Self::get(this, NodeBase::input_node(&raw mut (*node).base.base.base.base.base.base.base, 1)),
            ),
        );
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_int32_subtract_with_overflow(
        this: *mut Self,
        node: *mut Int32SubtractWithOverflow,
        p2: *const ProcessingState,
    ) -> ProcessResult {
        Self::union_update_int32(
            this,
            &raw mut (*node).base.base.base.base.base,
            Range::sub(
                Self::get(this, NodeBase::input_node(&raw mut (*node).base.base.base.base.base.base.base, 0)),
                Self::get(this, NodeBase::input_node(&raw mut (*node).base.base.base.base.base.base.base, 1)),
            ),
        );
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_float64_add(
        this: *mut Self,
        node: *mut Float64Add,
        p2: *const ProcessingState,
    ) -> ProcessResult {
        Self::union_update(
            this,
            &raw mut (*node).base.base.base.base.base,
            Range::add(
                Self::get(this, NodeBase::input_node(&raw mut (*node).base.base.base.base.base.base.base, 0)),
                Self::get(this, NodeBase::input_node(&raw mut (*node).base.base.base.base.base.base.base, 1)),
            ),
        );
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_float64_speculate_safe_add(
        this: *mut Self,
        node: *mut Float64SpeculateSafeAdd,
        p2: *const ProcessingState,
    ) -> ProcessResult {
        Self::union_update(
            this,
            &raw mut (*node).base.base.base.base.base,
            Range::add(
                Self::get(this, NodeBase::input_node(&raw mut (*node).base.base.base.base.base.base.base, 0)),
                Self::get(this, NodeBase::input_node(&raw mut (*node).base.base.base.base.base.base.base, 1)),
            ),
        );
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_float64_subtract(
        this: *mut Self,
        node: *mut Float64Subtract,
        p2: *const ProcessingState,
    ) -> ProcessResult {
        Self::union_update(
            this,
            &raw mut (*node).base.base.base.base.base,
            Range::sub(
                Self::get(this, NodeBase::input_node(&raw mut (*node).base.base.base.base.base.base.base, 0)),
                Self::get(this, NodeBase::input_node(&raw mut (*node).base.base.base.base.base.base.base, 1)),
            ),
        );
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_float64_multiply(
        this: *mut Self,
        node: *mut Float64Multiply,
        p2: *const ProcessingState,
    ) -> ProcessResult {
        Self::union_update(
            this,
            &raw mut (*node).base.base.base.base.base,
            Range::mul(
                Self::get(this, NodeBase::input_node(&raw mut (*node).base.base.base.base.base.base.base, 0)),
                Self::get(this, NodeBase::input_node(&raw mut (*node).base.base.base.base.base.base.base, 1)),
            ),
        );
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_int32_multiply(
        this: *mut Self,
        node: *mut Int32Multiply,
        p2: *const ProcessingState,
    ) -> ProcessResult {
        Self::union_update_truncating_int32(
            this,
            &raw mut (*node).base.base.base.base.base,
            Range::mul(
                Self::get(this, NodeBase::input_node(&raw mut (*node).base.base.base.base.base.base.base, 0)),
                Self::get(this, NodeBase::input_node(&raw mut (*node).base.base.base.base.base.base.base, 1)),
            ),
        );
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_int32_multiply_with_overflow(
        this: *mut Self,
        node: *mut Int32MultiplyWithOverflow,
        p2: *const ProcessingState,
    ) -> ProcessResult {
        Self::union_update_int32(
            this,
            &raw mut (*node).base.base.base.base.base,
            Range::mul(
                Self::get(this, NodeBase::input_node(&raw mut (*node).base.base.base.base.base.base.base, 0)),
                Self::get(this, NodeBase::input_node(&raw mut (*node).base.base.base.base.base.base.base, 1)),
            ),
        );
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_int32_modulus_with_overflow(
        this: *mut Self,
        node: *mut Int32ModulusWithOverflow,
        p2: *const ProcessingState,
    ) -> ProcessResult {
        Self::union_update_int32(
            this,
            &raw mut (*node).base.base.base.base.base,
            Range::mod_(
                Self::get(this, NodeBase::input_node(&raw mut (*node).base.base.base.base.base.base.base, 0)),
                Self::get(this, NodeBase::input_node(&raw mut (*node).base.base.base.base.base.base.base, 1)),
            ),
        );
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_int32_bitwise_and(
        this: *mut Self,
        node: *mut Int32BitwiseAnd,
        p2: *const ProcessingState,
    ) -> ProcessResult {
        Self::union_update_int32(
            this,
            &raw mut (*node).base.base.base.base.base,
            Range::bitwise_and(
                Self::get(this, NodeBase::input_node(&raw mut (*node).base.base.base.base.base.base.base, 0)),
                Self::get(this, NodeBase::input_node(&raw mut (*node).base.base.base.base.base.base.base, 1)),
            ),
        );
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_int32_bitwise_or(
        this: *mut Self,
        node: *mut Int32BitwiseOr,
        p2: *const ProcessingState,
    ) -> ProcessResult {
        Self::union_update_int32(
            this,
            &raw mut (*node).base.base.base.base.base,
            Range::bitwise_or(
                Self::get(this, NodeBase::input_node(&raw mut (*node).base.base.base.base.base.base.base, 0)),
                Self::get(this, NodeBase::input_node(&raw mut (*node).base.base.base.base.base.base.base, 1)),
            ),
        );
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_int32_bitwise_xor(
        this: *mut Self,
        node: *mut Int32BitwiseXor,
        p2: *const ProcessingState,
    ) -> ProcessResult {
        Self::union_update_int32(
            this,
            &raw mut (*node).base.base.base.base.base,
            Range::bitwise_xor(
                Self::get(this, NodeBase::input_node(&raw mut (*node).base.base.base.base.base.base.base, 0)),
                Self::get(this, NodeBase::input_node(&raw mut (*node).base.base.base.base.base.base.base, 1)),
            ),
        );
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_int32_shift_left(
        this: *mut Self,
        node: *mut Int32ShiftLeft,
        p2: *const ProcessingState,
    ) -> ProcessResult {
        Self::union_update_int32(
            this,
            &raw mut (*node).base.base.base.base.base,
            Range::shift_left(
                Self::get(this, NodeBase::input_node(&raw mut (*node).base.base.base.base.base.base.base, 0)),
                Self::get(this, NodeBase::input_node(&raw mut (*node).base.base.base.base.base.base.base, 1)),
            ),
        );
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_int32_shift_right(
        this: *mut Self,
        node: *mut Int32ShiftRight,
        p2: *const ProcessingState,
    ) -> ProcessResult {
        Self::union_update_int32(
            this,
            &raw mut (*node).base.base.base.base.base,
            Range::shift_right(
                Self::get(this, NodeBase::input_node(&raw mut (*node).base.base.base.base.base.base.base, 0)),
                Self::get(this, NodeBase::input_node(&raw mut (*node).base.base.base.base.base.base.base, 1)),
            ),
        );
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_int32_shift_right_logical(
        this: *mut Self,
        node: *mut Int32ShiftRightLogical,
        p2: *const ProcessingState,
    ) -> ProcessResult {
        Self::union_update_uint32(
            this,
            &raw mut (*node).base.base.base.base,
            Range::shift_right_logical(
                Self::get(this, NodeBase::input_node(&raw mut (*node).base.base.base.base.base.base, 0)),
                Self::get(this, NodeBase::input_node(&raw mut (*node).base.base.base.base.base.base, 1)),
            ),
        );
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_builtin_string_prototype_char_code_or_code_point_at(
        this: *mut Self,
        node: *mut BuiltinStringPrototypeCharCodeOrCodePointAt,
        p2: *const ProcessingState,
    ) -> ProcessResult {
        Self::union_update_int32(
            this,
            &raw mut (*node).base.base.base.base,
            if matches!(
                BuiltinStringPrototypeCharCodeOrCodePointAt::mode(node),
                BuiltinStringPrototypeCharCodeOrCodePointAtMode::CharCodeAt
            ) {
                Range::with_max(0, String::MAX_UTF16_CODE_UNIT as isize)
            } else {
                Range::with_max(0, String::MAX_CODE_POINT as isize)
            },
        );
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_load_unsigned_int_typed_array_element(
        this: *mut Self,
        node: *mut LoadUnsignedIntTypedArrayElement,
        p2: *const ProcessingState,
    ) -> ProcessResult {
        Self::union_update_uint32(
            this,
            node as *mut ValueNode,
            Self::unsigned_typed_array_element_range(LoadUnsignedIntTypedArrayElement::elements_kind(node)),
        );
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_load_unsigned_int_constant_typed_array_element(
        this: *mut Self,
        node: *mut LoadUnsignedIntConstantTypedArrayElement,
        p2: *const ProcessingState,
    ) -> ProcessResult {
        Self::union_update_uint32(
            this,
            &raw mut (*node).base.base.base.base,
            Self::unsigned_typed_array_element_range(LoadUnsignedIntConstantTypedArrayElement::elements_kind(node)),
        );
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_load_tagged_field(
        this: *mut Self,
        node: *mut LoadTaggedField,
        p2: *const ProcessingState,
    ) -> ProcessResult {
        if LoadTaggedField::type_(node) == node_type::SMI {
            Self::union_update(
                this,
                node as *mut ValueNode,
                if matches!(LoadTaggedField::is_array_length(node), IsArrayLength::Yes) {
                    Range::non_negative_smi()
                } else {
                    Range::smi()
                },
            );
        }
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_load_fixed_array_element(
        this: *mut Self,
        node: *mut LoadFixedArrayElement,
        p2: *const ProcessingState,
    ) -> ProcessResult {
        if matches!(LoadFixedArrayElement::load_type(node), LoadType::Smi) {
            Self::union_update(this, &raw mut (*node).base.base.base.base, Range::smi());
        }
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_node<NodeT: Copy>(
        this: *mut Self,
        node: *mut NodeT,
        p2: *const ProcessingState,
    ) -> ProcessResult {
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_node_2<NodeT: Copy>(
        this: *mut Self,
        node: *mut NodeT,
        p2: *const ProcessingState,
    ) -> ProcessResult {
        Self::union_update(this, node as *mut ValueNode, Range::int32());
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_node_3<NodeT: Copy>(
        this: *mut Self,
        node: *mut NodeT,
        p2: *const ProcessingState,
    ) -> ProcessResult {
        let info = NodeBase::exception_handler_info(node as *mut NodeBase);
        if ExceptionHandlerInfo::has_exception_handler(info) && !ExceptionHandlerInfo::should_lazy_deopt(info) {
            let exception_handler =
                ExceptionHandlerInfo::catch_block(NodeBase::exception_handler_info(node as *mut NodeBase));
            NodeRanges::join((*this).ranges, exception_handler, (*this).current_block);
        }
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_control_node_for(this: *mut Self, node: *mut BranchIfInt32Compare, succ: *mut BasicBlock) {
        let lhs = NodeBase::input_node(&raw mut (*node).base.base.base.base.base.base.base, 0);
        let rhs = NodeBase::input_node(&raw mut (*node).base.base.base.base.base.base.base, 1);
        let lhs_range = Self::get(this, lhs);
        let rhs_range = Self::get(this, rhs);
        match BranchIfInt32Compare::operation(node) {
            Operation::LessThan => {
                if BranchControlNode::if_true(&raw const (*node).base.base.base.base) == succ {
                    NodeRanges::narrow_update(
                        (*this).ranges,
                        succ,
                        lhs,
                        Range::constrain_less_than(lhs_range, rhs_range),
                    );
                    NodeRanges::narrow_update(
                        (*this).ranges,
                        succ,
                        rhs,
                        Range::constrain_greater_than(rhs_range, lhs_range),
                    );
                } else {
                    NodeRanges::narrow_update(
                        (*this).ranges,
                        succ,
                        lhs,
                        Range::constrain_greater_than_or_equal(lhs_range, rhs_range),
                    );
                    NodeRanges::narrow_update(
                        (*this).ranges,
                        succ,
                        rhs,
                        Range::constrain_less_than_or_equal(rhs_range, lhs_range),
                    );
                }
            }
            Operation::LessThanOrEqual => {
                if BranchControlNode::if_true(&raw const (*node).base.base.base.base) == succ {
                    NodeRanges::narrow_update(
                        (*this).ranges,
                        succ,
                        lhs,
                        Range::constrain_less_than_or_equal(lhs_range, rhs_range),
                    );
                    NodeRanges::narrow_update(
                        (*this).ranges,
                        succ,
                        rhs,
                        Range::constrain_greater_than_or_equal(rhs_range, lhs_range),
                    );
                } else {
                    NodeRanges::narrow_update(
                        (*this).ranges,
                        succ,
                        lhs,
                        Range::constrain_greater_than(lhs_range, rhs_range),
                    );
                    NodeRanges::narrow_update(
                        (*this).ranges,
                        succ,
                        rhs,
                        Range::constrain_less_than(rhs_range, lhs_range),
                    );
                }
            }
            Operation::GreaterThan => {
                if BranchControlNode::if_true(&raw const (*node).base.base.base.base) == succ {
                    NodeRanges::narrow_update(
                        (*this).ranges,
                        succ,
                        lhs,
                        Range::constrain_greater_than(lhs_range, rhs_range),
                    );
                    NodeRanges::narrow_update(
                        (*this).ranges,
                        succ,
                        rhs,
                        Range::constrain_less_than(rhs_range, lhs_range),
                    );
                } else {
                    NodeRanges::narrow_update(
                        (*this).ranges,
                        succ,
                        lhs,
                        Range::constrain_less_than_or_equal(lhs_range, rhs_range),
                    );
                    NodeRanges::narrow_update(
                        (*this).ranges,
                        succ,
                        rhs,
                        Range::constrain_greater_than_or_equal(rhs_range, lhs_range),
                    );
                }
            }
            Operation::GreaterThanOrEqual => {
                if BranchControlNode::if_true(&raw const (*node).base.base.base.base) == succ {
                    NodeRanges::narrow_update(
                        (*this).ranges,
                        succ,
                        lhs,
                        Range::constrain_greater_than_or_equal(lhs_range, rhs_range),
                    );
                    NodeRanges::narrow_update(
                        (*this).ranges,
                        succ,
                        rhs,
                        Range::constrain_less_than_or_equal(rhs_range, lhs_range),
                    );
                } else {
                    NodeRanges::narrow_update(
                        (*this).ranges,
                        succ,
                        lhs,
                        Range::constrain_less_than(lhs_range, rhs_range),
                    );
                    NodeRanges::narrow_update(
                        (*this).ranges,
                        succ,
                        rhs,
                        Range::constrain_greater_than(rhs_range, lhs_range),
                    );
                }
            }
            Operation::Equal | Operation::StrictEqual => {
                if BranchControlNode::if_true(&raw const (*node).base.base.base.base) == succ {
                    let eq = Range::intersect(lhs_range, rhs_range);
                    NodeRanges::narrow_update((*this).ranges, succ, lhs, eq);
                    NodeRanges::narrow_update((*this).ranges, succ, rhs, eq);
                }
            }
            _ => {
                unreachable!();
            }
        }
        if matches!(BranchIfInt32Compare::operation(node), Operation::LessThan)
            && BranchControlNode::if_true(&raw const (*node).base.base.base.base) == succ
        {
            NodeRanges::add_less_equal_constraint((*this).ranges, succ, lhs, rhs);
        }
    }

    #[inline]
    pub unsafe fn process_node_base(this: *mut Self, node: *mut ControlNode, succ: *mut BasicBlock) {
        match NodeBase::opcode(node as *const NodeBase) {
            Opcode::Abort => {}
            Opcode::Return => {}
            Opcode::Deopt => {}
            Opcode::Throw => {}
            Opcode::Switch => {}
            Opcode::BranchIfSmi => {}
            Opcode::BranchIfRootConstant => {}
            Opcode::BranchIfToBooleanTrue => {}
            Opcode::BranchIfInt32ToBooleanTrue => {}
            Opcode::BranchIfInt32BitwiseAndNonZero => {}
            Opcode::BranchIfIntPtrToBooleanTrue => {}
            Opcode::BranchIfFloat64ToBooleanTrue => {}
            Opcode::BranchIfHoleyFloat64ToBooleanTrue => {}
            Opcode::BranchIfFloat64IsHole => {}
            Opcode::BranchIfFloat64IsUndefinedOrHole => {}
            Opcode::BranchIfReferenceEqual => {}
            Opcode::BranchIfInt32Compare => {
                Self::process_control_node_for(
                    this,
                    NodeBase::cast::<BranchIfInt32Compare>(node as *mut NodeBase),
                    succ,
                );
            }
            Opcode::BranchIfUint32Compare => {}
            Opcode::BranchIfFloat64Compare => {}
            Opcode::BranchIfUndefinedOrNull => {}
            Opcode::BranchIfUndetectable => {}
            Opcode::BranchIfJSReceiver => {}
            Opcode::BranchIfTypedArrayBounds => {}
            Opcode::Jump => {}
            Opcode::CheckpointedJump => {}
            Opcode::JumpLoop => {}
            _ => {
                unreachable!();
            }
        }
    }

    #[inline]
    pub unsafe fn is_done(this: *const Self) -> bool { (*this).is_done }

    #[inline]
    pub unsafe fn get(this: *mut Self, node: *mut ValueNode) -> Range {
        NodeRanges::get((*this).ranges, (*this).current_block, node)
    }

    #[inline]
    pub unsafe fn union_update(this: *mut Self, node: *mut ValueNode, range: Range) {
        NodeRanges::union_update((*this).ranges, (*this).current_block, node, range);
    }

    #[inline]
    pub unsafe fn union_update_int32(this: *mut Self, node: *mut ValueNode, range: Range) {
        // WARNING: This entails that the current range analysis cannot be used to
        // identify truncation, since we always intersect Int32 operations range.
        NodeRanges::union_update((*this).ranges, (*this).current_block, node, Range::intersect(Range::int32(), range));
    }

    #[inline]
    pub unsafe fn union_update_truncating_int32(this: *mut Self, node: *mut ValueNode, range: Range) {
        // Nodes with Int32 value representation without overflow check will
        // truncate their values back to Int32. If they overflow, their ranges are
        // approximated to Range::Int32().
        NodeRanges::union_update(
            (*this).ranges,
            (*this).current_block,
            node,
            if range.is_int32() { range } else { Range::int32() },
        );
    }

    #[inline]
    pub unsafe fn unsigned_typed_array_element_range(kind: ElementsKind) -> Range {
        match kind {
            ElementsKind::UINT8_ELEMENTS | ElementsKind::UINT8_CLAMPED_ELEMENTS => {
                Range::with_max(0, MAX_UINT8 as isize)
            }
            ElementsKind::UINT16_ELEMENTS => Range::with_max(0, MAX_UINT16 as isize),
            _ => Range::uint32(),
        }
    }

    #[inline]
    pub unsafe fn union_update_uint32(this: *mut Self, node: *mut ValueNode, range: Range) {
        // WARNING: This entails that the current range analysis cannot be used to
        // identify truncation, since we always intersect Int32 operations range.
        NodeRanges::union_update((*this).ranges, (*this).current_block, node, Range::intersect(Range::uint32(), range));
    }

    #[inline]
    pub unsafe fn process_phis(this: *mut Self, block: *mut BasicBlock) {
        let pred_count: i32 = if BasicBlock::is_loop(block) {
            BasicBlock::predecessor_count(block).wrapping_sub(1)
        } else {
            BasicBlock::predecessor_count(block)
        };
        let range = BasicBlock::phis(block);
        let mut begin = <ThreadedListBase<Phi>>::begin(range);
        let end = <ThreadedListBase<Phi>>::end(range);
        while !begin.eq(end) {
            let phi = *<ThreadedListBaseIterator<Phi>>::deref(&raw mut begin);
            // Union all inputs first, so the phi is inserted only once.
            let mut phi_range = optional::<Range>::new();
            for i in 0..pred_count {
                let pred = BasicBlock::predecessor_at(block, i);
                if !NodeRanges::is_initialized((*this).ranges, pred) {
                    // Live forward preds are processed before `block`.
                    continue;
                }
                let mut input_range =
                    NodeRanges::get((*this).ranges, pred, NodeBase::input_node(&raw mut (*phi).base.base, i));
                if ValueNode::is_int32(phi as *const ValueNode) {
                    // Since phi representation selector promoted this phi to Int32,
                    // take its range into consideration.
                    input_range = Range::intersect(Range::int32(), input_range);
                }
                optional::<Range>::assign_v_3(
                    &raw mut phi_range,
                    if optional::<Range>::to_bool_2(&raw const phi_range) {
                        Range::union_(*optional::<Range>::deref_mut_2(&raw mut phi_range), input_range)
                    } else {
                        input_range
                    },
                );
            }
            if optional::<Range>::to_bool_2(&raw const phi_range) {
                NodeRanges::union_update(
                    (*this).ranges,
                    block,
                    phi as *mut ValueNode,
                    *optional::<Range>::deref_mut_2(&raw mut phi_range),
                );
            }
            <ThreadedListBaseIterator<Phi>>::inc(&raw mut begin);
        }
    }

    #[inline]
    pub unsafe fn initialize_loop_phis_if_missing(this: *mut Self, block: *mut BasicBlock) {
        if !BasicBlock::has_phi(block) {
            return;
        }
        let range = BasicBlock::phis(block);
        let mut begin = <ThreadedListBase<Phi>>::begin(range);
        let end = <ThreadedListBase<Phi>>::end(range);
        while !begin.eq(end) {
            let phi = *<ThreadedListBaseIterator<Phi>>::deref(&raw mut begin);
            NodeRanges::initialize_range_if_missing(
                (*this).ranges,
                block,
                phi as *mut ValueNode,
                if ValueNode::is_int32(phi as *const ValueNode) { Range::int32() } else { Range::all() },
            );
            <ThreadedListBaseIterator<Phi>>::inc(&raw mut begin);
        }
    }

    /// Returns true if the loop reach a fixpoint.
    #[inline]
    pub unsafe fn process_loop_phis_backedge(
        this: *mut Self,
        block: *mut BasicBlock,
        backedge_pred: *mut BasicBlock,
    ) -> bool {
        if !BasicBlock::has_phi(block) {
            return true;
        }
        if (*V8_FLAGS.p()).trace_maglev_range_analysis.to_bool() {
            {
                rt::temp!(t, StdoutStream);
                StdoutStream::construct(t.p());
                basic_ostream::shl(
                    shl_3::<StdoutStream, u32>(
                        shl::<StdoutStream, 47>(
                            t.live(),
                            rt::literal(b"[ranges] >>>> Processing backedges for Block b\0"),
                        ),
                        BasicBlock::id(block),
                    ) as *mut basic_ostream,
                    Some(endl),
                );
            }
        }
        let mut is_done = true;
        let range = BasicBlock::phis(block);
        let mut begin = <ThreadedListBase<Phi>>::begin(range);
        let end = <ThreadedListBase<Phi>>::end(range);
        while !begin.eq(end) {
            let phi = *<ThreadedListBaseIterator<Phi>>::deref(&raw mut begin);
            let range = NodeRanges::get((*this).ranges, block, phi as *mut ValueNode);
            let backedge = NodeRanges::get((*this).ranges, backedge_pred, Phi::backedge(phi));
            let mut widened = Range::widen(range, backedge);
            if ValueNode::is_int32(phi as *const ValueNode) {
                // Since phi representation selector promoted this phi to Int32,
                // take its range into consideration when widening.
                widened = Range::intersect(Range::int32(), widened);
            }
            if (*V8_FLAGS.p()).trace_maglev_range_analysis.to_bool() {
                {
                    rt::temp!(t, StdoutStream);
                    StdoutStream::construct(t.p());
                    basic_ostream::shl(
                        shl::<StdoutStream, 2>(
                            shl_4::<StdoutStream, *const PrintNodeBrief>(
                                shl::<StdoutStream, 21>(t.live(), rt::literal(b"[ranges] Processing \0")),
                                &PrintNodeBrief::new(&raw const (*phi).base.base),
                            ),
                            rt::literal(b":\0"),
                        ) as *mut basic_ostream,
                        Some(endl),
                    );
                }
            }
            trace_range!(&raw const range, b"[ranges]     before = \0");
            trace_range!(&raw const backedge, b"[ranges]     new    = \0");
            trace_range!(&raw const widened, b"[ranges]     widen  = \0");
            if !range.eq(widened) {
                if (*V8_FLAGS.p()).trace_maglev_range_analysis.to_bool() {
                    {
                        rt::temp!(t, StdoutStream);
                        StdoutStream::construct(t.p());
                        basic_ostream::shl(
                            shl::<StdoutStream, 30>(t.live(), rt::literal(b"[ranges] FIXPOINT NOT REACHED\0"))
                                as *mut basic_ostream,
                            Some(endl),
                        );
                    }
                }
                is_done = false;
                NodeRanges::union_update((*this).ranges, block, phi as *mut ValueNode, widened);
            }
            if (*V8_FLAGS.p()).trace_maglev_range_analysis.to_bool() {
                {
                    rt::temp!(t, StdoutStream);
                    StdoutStream::construct(t.p());
                    basic_ostream::shl(
                        shl_3::<StdoutStream, u32>(
                            shl::<StdoutStream, 54>(
                                t.live(),
                                rt::literal(b"[ranges] <<<< End of processing backedges for Block b\0"),
                            ),
                            BasicBlock::id(block),
                        ) as *mut basic_ostream,
                        Some(endl),
                    );
                }
            }
            <ThreadedListBaseIterator<Phi>>::inc(&raw mut begin);
        }
        is_done
    }
}

impl New<NodeRanges> for RangeProcessor {
    #[inline(always)]
    unsafe fn new(node_ranges: *mut NodeRanges) -> Self { RangeProcessor::new(node_ranges) }
}

impl Call for PostProcessBasicBlockClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self, succ: *mut BasicBlock) { PostProcessBasicBlockClosure::call(this, succ) }
}

impl<NodeT: Copy> Process_3<NodeT, ()> for RangeProcessor {
    #[inline(always)]
    unsafe fn process(this: *mut Self, node: *mut NodeT, p2: *const ProcessingState) -> ProcessResult {
        RangeProcessor::process_node::<NodeT>(this, node, p2)
    }
}

impl NodeRanges {
    #[inline]
    pub unsafe fn process_graph(this: *mut Self) {
        // TODO(victorgomes): The first pass could be shared with another
        // optimization.
        let mut processor = GraphProcessor::<RangeProcessor>::new::<Self>(this);
        while !RangeProcessor::is_done(GraphProcessor::<RangeProcessor>::node_processor(&raw mut processor)) {
            GraphProcessor::<RangeProcessor>::process_graph_range_processor(&raw mut processor, (*this).graph);
        }
    }
}
