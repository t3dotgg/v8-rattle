// Copyright 2025 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/maglev/maglev-range-analysis.h

use crate::imports::cout;
use crate::lib::algorithm::find;
use crate::lib::memory::New;
use crate::lib::optional::optional_3;
use crate::lib::ostream::{ostream, print_str, shl, shl_2, shl_3};
use crate::lib::utility::pair;
use crate::src::base::logging::unreachable;
use crate::src::base::vector::Vector;
use crate::src::common::globals::{MAX_UINT16, MAX_UINT8};
use crate::src::common::operation::Operation;
use crate::src::copies::lib::algorithm::any_of_basic_block;
use crate::src::copies::lib::ostream::endl_plain;
use crate::src::flags::flags::V8_FLAGS;
use crate::src::maglev::maglev_graph_processor;
use crate::src::maglev::hamt::{HAMT, HAMTIterator};
use crate::src::maglev::maglev_basic_block::BasicBlock;
use crate::src::maglev::maglev_graph::Graph;
use crate::src::maglev::maglev_graph_labeller::{PrintNodeBrief, print_print_node_brief};
use crate::src::maglev::maglev_graph_processor::{BlockProcessResult, GraphProcessor, ProcessResult, ProcessingState};
use crate::src::maglev::maglev_ir::{
    BranchIfInt32Compare, BranchIfUint32Compare, BuiltinStringPrototypeCharCodeOrCodePointAt,
    BuiltinStringPrototypeCharCodeOrCodePointAtMode, CheckedInt32ToUint32, CheckedSmiSizedInt32, CheckedSmiUntag,
    CheckedUint32ToInt32, ControlNode, Float64Add, Float64Multiply, Float64SpeculateSafeAdd, Float64Subtract, Int32Add,
    Int32AddWithOverflow, Int32BitwiseAnd, Int32BitwiseOr, Int32BitwiseXor, Int32Decrement, Int32DecrementWithOverflow,
    Int32Increment, Int32IncrementWithOverflow, Int32ModulusWithOverflow, Int32Multiply, Int32MultiplyWithOverflow,
    Int32ShiftLeft, Int32ShiftRight, Int32ShiftRightLogical, Int32Subtract, Int32SubtractWithOverflow, IsArrayLength,
    JumpLoop, LoadFixedArrayElement, LoadTaggedField, LoadType, LoadUnsignedIntConstantTypedArrayElement,
    LoadUnsignedIntTypedArrayElement, NodeBase, Opcode, TruncateUint32ToInt32, UnsafeInt32ToUint32, UnsafeSmiUntag,
    ValueNode, is_constant_node,
};
use crate::src::maglev::maglev_node_type::node_type;
use crate::src::maglev::maglev_range::{Range, print_range};
use crate::src::objects::elements_kind::ElementsKind;
use crate::src::objects::string::String;
use crate::src::utils::ostreams::StdoutStream;
use crate::src::zone::zone::Zone;
use crate::src::zone::zone_containers::ZoneAbslFlatHashMapBasicBlockZoneVector;
use crate::third_party::abseil_cpp::absl::container::flat_hash_map::FlatHashMapPolicyBase;
use crate::third_party::abseil_cpp::absl::container::internal::container_memory::MapSlotTypeBasicBlock;
use crate::third_party::abseil_cpp::absl::container::internal::raw_hash_map::raw_hash_map;
use crate::third_party::abseil_cpp::absl::container::internal::raw_hash_set::{
    RawHashSetBasicBlockZoneVector, RawHashSetIteratorValueNodePair, eq,
};
use rt::{Place as _, Ptr, Text as _};

macro_rules! trace_range {
    ($a:expr, $text:literal) => {
        if crate::src::flags::flags::V8_FLAGS.trace_maglev_range_analysis.to_value() {
            rt::object!(
                crate::src::utils::ostreams::StdoutStream,
                t = crate::src::utils::ostreams::StdoutStream::construct()
            );
            crate::lib::ostream::shl_3(crate::lib::ostream::shl::<_, 23>(t, Ptr::new(rt::literal($text))), $a)
                .cast::<crate::lib::ostream::ostream>()
                .shl(Some(crate::src::copies::lib::ostream::endl_plain));
        }
    };
}
pub(crate) use trace_range;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NodeRanges {
    pub graph: Ptr<Graph>,
    pub block_states: Vector<NodeRangesBlockState>,
    pub ranges: Vector<HAMT<Ptr<ValueNode>, Range>>,
    /// By the id of the dominated block.
    pub dominators: Vector<NodeRangesDominator>,
    /// What is known about pairs of values from branches on their comparison, for
    /// instance that an index is below the length after a loop's test: for each
    /// pair, the blocks from which on the first one is less than the second one.
    pub less_than: ZoneAbslFlatHashMapBasicBlockZoneVector,
}

impl NodeRanges {
    #[inline]
    pub unsafe fn destroy(&self) { self.less_than.destroy(); }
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

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NodeRangesDominator {
    /// The immediate one.
    pub block: Ptr<BasicBlock>,
    /// One that is further up. See {Dominates}.
    pub jump: Ptr<BasicBlock>,
    pub depth: i32,
}

impl NodeRanges {
    #[inline]
    pub unsafe fn construct(&self, graph: Ptr<Graph>) {
        self.m().graph = graph;
        self.m().block_states =
            graph.zone().new_vector_with_value(graph.max_block_id() as usize, NodeRangesBlockState::Uninitialized);
        self.m().ranges = graph.zone().new_vector::<HAMT<Ptr<ValueNode>, Range>>(graph.max_block_id() as usize);
        self.m().dominators = graph.zone().new_vector::<NodeRangesDominator>(graph.max_block_id() as usize);
        self.less_than.construct(graph.zone(), 0);
    }

    #[inline]
    pub unsafe fn get(&self, block: Ptr<BasicBlock>, node: Ptr<ValueNode>) -> Range {
        if !self.is_block_tracked(block) {
            return node.get_static_range();
        }
        rt::dcheck!(self.is_initialized(block));
        let map = self.ranges.index(block.id() as usize);
        let range = map.find(node.p());
        if range.is_null() {
            return node.get_static_range();
        }
        *range
    }

    #[inline]
    pub unsafe fn initialize_range_if_missing(&self, block: Ptr<BasicBlock>, node: Ptr<ValueNode>, range: Range) {
        rt::dcheck!(self.is_initialized(block));
        let map = self.ranges.index(block.id() as usize);
        if map.find(node.p()).is_null() {
            *map.m() = map.insert(self.zone(), node, range);
            if V8_FLAGS.trace_maglev_range_analysis.to_value() {
                rt::object!(t = StdoutStream::construct());
                shl_3(
                    shl::<_, 3>(
                        shl_3::<_, Ptr<PrintNodeBrief>>(
                            shl::<_, 3>(
                                shl_2(
                                    shl::<_, 33>(t, Ptr::new(rt::literal(b"[ranges] Initializing in Block b\0"))),
                                    block.id(),
                                ),
                                Ptr::new(rt::literal(b": \0")),
                            ),
                            Ptr::to(&mut PrintNodeBrief::new(node.base.base.p())),
                        ),
                        Ptr::new(rt::literal(b": \0")),
                    ),
                    range.p(),
                )
                .cast::<ostream>()
                .shl(Some(endl_plain));
            }
        }
    }

    #[inline]
    pub unsafe fn union_update(&self, block: Ptr<BasicBlock>, node: Ptr<ValueNode>, range: Range) {
        rt::dcheck!(self.is_initialized(block));
        let map = self.ranges.index(block.id() as usize);
        let current_range = map.find(node.p());
        if current_range.is_null() {
            *map.m() = map.insert(self.zone(), node, range);
            if V8_FLAGS.trace_maglev_range_analysis.to_value() {
                rt::object!(t = StdoutStream::construct());
                shl_3(
                    shl::<_, 3>(
                        shl_3::<_, Ptr<PrintNodeBrief>>(
                            shl::<_, 3>(
                                shl_2(
                                    shl::<_, 27>(t, Ptr::new(rt::literal(b"[ranges] Adding to Block b\0"))),
                                    block.id(),
                                ),
                                Ptr::new(rt::literal(b": \0")),
                            ),
                            Ptr::to(&mut PrintNodeBrief::new(node.base.base.p())),
                        ),
                        Ptr::new(rt::literal(b": \0")),
                    ),
                    range.p(),
                )
                .cast::<ostream>()
                .shl(Some(endl_plain));
            }
        } else {
            let new_range = Range::union_(*current_range, range);
            *map.m() = map.insert(self.zone(), node, new_range);
            if V8_FLAGS.trace_maglev_range_analysis.to_value() {
                rt::object!(t = StdoutStream::construct());
                shl_3(
                    shl::<_, 6>(
                        shl_3(
                            shl::<_, 9>(
                                shl_3::<_, Ptr<PrintNodeBrief>>(
                                    shl::<_, 3>(
                                        shl_2(
                                            shl::<_, 33>(
                                                t,
                                                Ptr::new(rt::literal(b"[ranges] Union update in Block b\0")),
                                            ),
                                            block.id(),
                                        ),
                                        Ptr::new(rt::literal(b": \0")),
                                    ),
                                    Ptr::to(&mut PrintNodeBrief::new(node.base.base.p())),
                                ),
                                Ptr::new(rt::literal(b", from: \0")),
                            ),
                            current_range,
                        ),
                        Ptr::new(rt::literal(b" to: \0")),
                    ),
                    new_range.p(),
                )
                .cast::<ostream>()
                .shl(Some(endl_plain));
            }
        }
    }

    #[inline]
    pub unsafe fn print_ranges_for_block(&self, id: i32) {
        print_str(print_str(cout.p(), c"Block b".p()).shl_i32(id), c":".p());
        if matches!(*self.block_states.index(id as usize), NodeRangesBlockState::Uninitialized) {
            print_str(cout.p(), c" ranges not initialized.\n".p());
        }
        print_str(cout.p(), c"\n".p());
        let map = *self.ranges.index(id as usize);
        rt::object!(HAMTIterator<Ptr<ValueNode>, Range>, mut begin = map.begin());
        rt::object!(HAMTIterator<Ptr<ValueNode>, Range>, mut end = map.end());
        while begin.ne(end.p()) {
            let pair { first: node, second: range } = begin.deref();
            print_range(
                print_str(
                    print_print_node_brief(
                        print_str(cout.p(), c"  ".p()),
                        Ptr::to(&mut PrintNodeBrief::new(node.base.base.p())),
                    ),
                    c": ".p(),
                ),
                range.p(),
            )
            .shl(Some(endl_plain));
            begin.inc();
        }
    }

    #[inline]
    pub unsafe fn print(&self) {
        print_str(cout.p(), c"Node ranges:\n".p());
        let range = self.graph.blocks();
        for block in rt::values(range.begin_mut(), range.end_mut()) {
            self.print_ranges_for_block(block.id() as i32);
        }
    }

    #[inline]
    pub unsafe fn is_initialized(&self, block: Ptr<BasicBlock>) -> bool {
        !matches!(*self.block_states.index(block.id() as usize), NodeRangesBlockState::Uninitialized)
    }

    #[inline]
    pub unsafe fn mark_block_processed(&self, block: Ptr<BasicBlock>) {
        *self.block_states.index(block.id() as usize).m() = NodeRangesBlockState::Processed;
    }

    /// UnsafeInt32ToUint32 keeps the bits, and so makes large numbers of negative
    /// ones. All others stay the same.
    #[inline]
    pub unsafe fn is_same_as_uint32(int32_range: Range) -> bool { int32_range.is_non_negative_int32() }

    #[inline]
    pub unsafe fn join(&self, block: Ptr<BasicBlock>, pred: Ptr<BasicBlock>) {
        let map = self.ranges.index(block.id() as usize);
        let pred_map = *self.ranges.index(pred.id() as usize);
        let union_ranges = |r1: Range, r2: Range| Range::union_(r1, r2);
        match *self.block_states.index(block.id() as usize) {
            NodeRangesBlockState::Uninitialized => {
                *map.m() = pred_map;
                *self.block_states.index(block.id() as usize).m() = NodeRangesBlockState::Initialized;
                if V8_FLAGS.trace_maglev_range_analysis.to_value() {
                    if V8_FLAGS.trace_maglev_range_analysis.to_value() {
                        rt::object!(t = StdoutStream::construct());
                        shl_2(
                            shl::<_, 14>(
                                shl_2(
                                    shl::<_, 30>(t, Ptr::new(rt::literal(b"[ranges] Initializing Block b\0"))),
                                    block.id(),
                                ),
                                Ptr::new(rt::literal(b" from Block b\0")),
                            ),
                            pred.id(),
                        )
                        .cast::<ostream>()
                        .shl(Some(endl_plain));
                    }
                    self.print_ranges_for_block(block.id() as i32);
                }
                return;
            }
            NodeRangesBlockState::Initialized => {
                // Absent keys mean get_static_range(), so drop non-shared keys.
                *map.m() = map.intersect(self.zone(), pred_map, union_ranges);
            }
            NodeRangesBlockState::Processed => {
                // Inherited keys are already shared by all preds (which never lose
                // keys), so merge_into is equivalent and keeps `block`'s definitions.
                *map.m() =
                    map.merge_into::<{ HAMT::<Ptr<ValueNode>, Range>::MASK }>(self.zone(), pred_map, union_ranges);
            }
        }
        if V8_FLAGS.trace_maglev_range_analysis.to_value() {
            if V8_FLAGS.trace_maglev_range_analysis.to_value() {
                rt::object!(t = StdoutStream::construct());
                shl_2(
                    shl::<_, 14>(
                        shl_2(shl::<_, 25>(t, Ptr::new(rt::literal(b"[ranges] Merging Block b\0"))), pred.id()),
                        Ptr::new(rt::literal(b" into Block b\0")),
                    ),
                    block.id(),
                )
                .cast::<ostream>()
                .shl(Some(endl_plain));
            }
            self.print_ranges_for_block(block.id() as i32);
        }
    }

    #[inline]
    pub unsafe fn narrow_update(&self, block: Ptr<BasicBlock>, node: Ptr<ValueNode>, narrowed_range: Range) {
        if is_constant_node(node.opcode()) {
            // Don't narrow update constants.
            return;
        }
        let map = self.ranges.index(block.id() as usize);
        rt::dcheck!(self.is_initialized(block));
        let current_range = map.find(node.p());
        if current_range.is_null() {
            if V8_FLAGS.trace_maglev_range_analysis.to_value() {
                rt::object!(t = StdoutStream::construct());
                shl_3(
                    shl::<_, 3>(
                        shl_3::<_, Ptr<PrintNodeBrief>>(
                            shl::<_, 3>(
                                shl_2(
                                    shl::<_, 34>(t, Ptr::new(rt::literal(b"[ranges] Narrow update in Block b\0"))),
                                    block.id(),
                                ),
                                Ptr::new(rt::literal(b": \0")),
                            ),
                            Ptr::to(&mut PrintNodeBrief::new(node.base.base.p())),
                        ),
                        Ptr::new(rt::literal(b": \0")),
                    ),
                    narrowed_range.p(),
                )
                .cast::<ostream>()
                .shl(Some(endl_plain));
            }
            *map.m() = map.insert(self.zone(), node, narrowed_range);
        } else if !narrowed_range.is_empty() {
            if V8_FLAGS.trace_maglev_range_analysis.to_value() {
                rt::object!(t = StdoutStream::construct());
                shl_3(
                    shl::<_, 7>(
                        shl_3(
                            shl::<_, 9>(
                                shl_3::<_, Ptr<PrintNodeBrief>>(
                                    shl::<_, 3>(
                                        shl_2(
                                            shl::<_, 34>(
                                                t,
                                                Ptr::new(rt::literal(b"[ranges] Narrow update in Block b\0")),
                                            ),
                                            block.id(),
                                        ),
                                        Ptr::new(rt::literal(b": \0")),
                                    ),
                                    Ptr::to(&mut PrintNodeBrief::new(node.base.base.p())),
                                ),
                                Ptr::new(rt::literal(b", from: \0")),
                            ),
                            current_range,
                        ),
                        Ptr::new(rt::literal(b", to: \0")),
                    ),
                    narrowed_range.p(),
                )
                .cast::<ostream>()
                .shl(Some(endl_plain));
            }
            *map.m() = map.insert(self.zone(), node, narrowed_range);
        } else if V8_FLAGS.trace_maglev_range_analysis.to_value() {
            rt::object!(t = StdoutStream::construct());
            shl_3(
                shl::<_, 7>(
                    shl_3(
                        shl::<_, 9>(
                            shl_3::<_, Ptr<PrintNodeBrief>>(
                                shl_2(
                                    shl::<_, 44>(
                                        t,
                                        Ptr::new(rt::literal(b"[ranges] Failed narrowing update in Block b\0")),
                                    ),
                                    block.id(),
                                ),
                                Ptr::to(&mut PrintNodeBrief::new(node.base.base.p())),
                            ),
                            Ptr::new(rt::literal(b", from: \0")),
                        ),
                        current_range,
                    ),
                    Ptr::new(rt::literal(b", to: \0")),
                ),
                narrowed_range.p(),
            )
            .cast::<ostream>()
            .shl(Some(endl_plain));
        }
    }

    /// Records that the number {lhs} is less than {rhs} from {block} on, which is
    /// where the branch that found it goes to. As the values never change, it then
    /// holds in all blocks that {block} dominates.
    #[inline]
    pub unsafe fn add_less_than(&self, block: Ptr<BasicBlock>, lhs: Ptr<ValueNode>, rhs: Ptr<ValueNode>) {
        let key = pair::with_u1(self.number_of(block, lhs), self.number_of(block, rhs));
        let blocks = raw_hash_map::<RawHashSetBasicBlockZoneVector>::try_emplace_4::<
            pair<Ptr<ValueNode>, Ptr<ValueNode>>,
            Ptr<Zone>,
            RawHashSetIteratorValueNodePair,
            Ptr<Zone>,
            FlatHashMapPolicyBase,
        >(&self.less_than, key.p(), Ptr::to(&mut self.zone()))
        .first
        .arrow()
        .second
        .p();
        if find::<_, _, *mut BasicBlock>(blocks.begin_mut(), blocks.end_mut(), block.p()) != blocks.end_mut() {
            return;
        }
        blocks.push_back_copy(block.p());
    }

    /// Ranges grow until they are final, and what a branch tells about the source of
    /// a conversion can depend on them. So each pass starts anew.
    #[inline]
    pub unsafe fn forget_less_than(&self) { RawHashSetBasicBlockZoneVector::clear(&self.less_than); }

    #[inline]
    pub unsafe fn is_less_than(&self, block: Ptr<BasicBlock>, lhs: Ptr<ValueNode>, rhs: Ptr<ValueNode>) -> bool {
        if !self.is_block_tracked(block) {
            return false;
        }
        let it = RawHashSetBasicBlockZoneVector::find_mut::<
            pair<Ptr<ValueNode>, Ptr<ValueNode>>,
            MapSlotTypeBasicBlock,
            FlatHashMapPolicyBase,
        >(
            &self.less_than, Ptr::to(&mut pair::with_u1(self.number_of(block, lhs), self.number_of(block, rhs)))
        );
        if eq(it.p(), Ptr::to(&mut RawHashSetBasicBlockZoneVector::end_mut::<MapSlotTypeBasicBlock>(&self.less_than))) {
            return false;
        }
        any_of_basic_block(it.arrow().second.begin_mut(), it.arrow().second.end_mut(), move |from: Ptr<BasicBlock>| {
            self.dominates(from, block)
        })
    }

    /// The graph optimizer that consumes these ranges can splice in new basic
    /// blocks (e.g. when expanding a node into a subgraph). Since range analysis
    /// does not run again over those blocks, they fall outside the analyzed id
    /// range and have no recorded ranges. Such untracked blocks are handled
    /// conservatively by returning the widest possible (static) range for their
    /// nodes.
    #[inline]
    pub unsafe fn is_block_tracked(&self, block: Ptr<BasicBlock>) -> bool {
        block.id() < self.block_states.size() as u32
    }
}

impl NodeRangesDominator {
    #[inline]
    pub unsafe fn new() -> Self { Self { block: Ptr::null(), jump: Ptr::null(), depth: 0 } }

    #[inline]
    pub unsafe fn assign_move(&self, other: Ptr<Self>) -> Ptr<Self> {
        self.m().block = other.block;
        self.m().jump = other.jump;
        self.m().depth = other.depth;
        self.p()
    }
}

impl NodeRanges {
    #[inline]
    pub unsafe fn zone(&self) -> Ptr<Zone> { self.graph.zone() }

    /// The value that {node} is a conversion of, as long as it is the same number
    /// in {block}. A pass that reads the ranges may remove conversions that they
    /// make needless.
    #[inline]
    pub unsafe fn number_of(&self, block: Ptr<BasicBlock>, mut node: Ptr<ValueNode>) -> Ptr<ValueNode> {
        while node.is_conversion()
            || node.is::<{ NodeBase::OPCODE_OF_IDENTITY as u16 }>()
            || node.is::<{ NodeBase::OPCODE_OF_RETURNED_VALUE as u16 }>()
        {
            let input = node.input_node_mut(0);
            if node.is::<{ NodeBase::OPCODE_OF_UNSAFE_INT32_TO_UINT32 as u16 }>()
                && !Self::is_same_as_uint32(self.get(block, input))
            {
                break;
            }
            node = input;
        }
        node
    }

    /// The graph is reducible and predecessors come first, except for backedges.
    /// So one pass is enough.
    #[inline]
    pub unsafe fn compute_dominators(&self) {
        let range = self.graph.blocks();
        for block in rt::values(range.begin_mut(), range.end_mut()) {
            let mut dominator: Ptr<BasicBlock> = Ptr::null();
            let mut is_first = true;
            // Nothing dominates blocks that are entered from places that aren't
            // among their predecessors.
            if !block.is_exception_handler_block() && !(block.is_loop() && block.state().is_resumable_loop()) {
                block.for_each_predecessor({
                    let dominator = dominator.p();
                    let is_first = is_first.p();
                    move |predecessor: Ptr<BasicBlock>| {
                        if predecessor.is_dead() {
                            return;
                        }
                        if block.is_loop() && predecessor == block.backedge_predecessor() {
                            return;
                        }
                        // {common_dominator} is null if nothing dominates both, and then it
                        // stays null.
                        *dominator.m() =
                            if *is_first { predecessor } else { self.common_dominator(*dominator, predecessor) };
                        *is_first.m() = false;
                    }
                });
            }
            self.set_dominator(block, dominator);
        }
    }

    #[inline]
    pub unsafe fn set_dominator(&self, block: Ptr<BasicBlock>, dominator: Ptr<BasicBlock>) {
        if dominator.is_null() {
            self.dominators.index(block.id() as usize).assign_move(Ptr::to(&mut NodeRangesDominator {
                block: Ptr::null(),
                jump: block,
                depth: 0,
            }));
            return;
        }
        // If the last two jumps from {dominator} on have the same length, then this
        // one is as long as both together, else it only goes to {dominator}. As in
        // Turboshaft's RandomAccessStackDominatorNode.
        let first = self.dominators.index(dominator.id() as usize);
        rt::dcheck!(!first.jump.is_null()); // Dominators come first.
        let second = self.dominators.index(first.jump.id() as usize);
        let third = self.dominators.index(second.jump.id() as usize);
        let same_length = first.depth.wrapping_sub(second.depth) == second.depth.wrapping_sub(third.depth);
        self.dominators.index(block.id() as usize).assign_move(Ptr::to(&mut NodeRangesDominator {
            block: dominator,
            jump: if same_length { second.jump } else { dominator },
            depth: first.depth.wrapping_add(1),
        }));
    }

    #[inline]
    pub unsafe fn common_dominator(&self, mut a: Ptr<BasicBlock>, mut b: Ptr<BasicBlock>) -> Ptr<BasicBlock> {
        while a != b {
            if a.is_null() || b.is_null() {
                return Ptr::null();
            }
            if self.dominators.index(a.id() as usize).depth >= self.dominators.index(b.id() as usize).depth {
                a = self.dominators.index(a.id() as usize).block;
            } else {
                b = self.dominators.index(b.id() as usize).block;
            }
        }
        a
    }

    /// Takes a number of steps that is logarithmic in the depth of {block}, since a
    /// large function can have many facts about the same two values.
    #[inline]
    pub unsafe fn dominates(&self, dominator: Ptr<BasicBlock>, mut block: Ptr<BasicBlock>) -> bool {
        let depth = self.dominators.index(dominator.id() as usize).depth;
        while self.dominators.index(block.id() as usize).depth > depth {
            let next = self.dominators.index(block.id() as usize);
            block = if self.dominators.index(next.jump.id() as usize).depth >= depth { next.jump } else { next.block };
        }
        block == dominator
    }
}

impl rt::Destroy for NodeRanges {
    #[inline(always)]
    unsafe fn destroy(this: *mut NodeRanges) { NodeRanges::destroy(&*this) }
}

rt::forward!(NodeRangesDominator as New: new() -> Self = Self::new);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RangeProcessor {
    pub ranges: Ptr<NodeRanges>,
    pub current_block: Ptr<BasicBlock>,
    pub is_done: bool,
}

impl RangeProcessor {
    #[inline]
    pub unsafe fn new(node_ranges: Ptr<NodeRanges>) -> Self {
        Self { ranges: node_ranges, current_block: Ptr::null(), is_done: false }
    }

    #[inline]
    pub unsafe fn pre_process_graph(&self, graph: Ptr<Graph>) {
        self.m().is_done = true;
        self.ranges.forget_less_than();
    }

    #[inline]
    pub unsafe fn pre_process_basic_block(&self, block: Ptr<BasicBlock>) -> BlockProcessResult {
        self.m().current_block = block;
        self.ranges.mark_block_processed(block);
        if block.has_phi() {
            self.process_phis(block);
            if block.is_loop() {
                // Resumable loop headers might not have a live forward predecessor:
                // that part of the code might be dead even though the loop is still
                // reachable via a resume point. Make sure we initialize phis in such
                // case. If the loop has a live predecessor, ProcessPhis is called
                // above, and this code is a no-op.
                self.initialize_loop_phis_if_missing(block);
            }
        }
        BlockProcessResult::Continue
    }

    #[inline]
    pub unsafe fn post_process_basic_block(&self, block: Ptr<BasicBlock>) -> BlockProcessResult {
        let control = block.control_node().try_cast_mut::<JumpLoop, { NodeBase::OPCODE_OF_JUMP_LOOP as u16 }>();
        if !control.is_null() {
            if !self.process_loop_phis_backedge(control.target(), block) {
                // We didn't reach a fixpoint for this loop, try this loop header
                // again.
                self.m().is_done = false;
            }
        } else {
            let unconditional = block.control_node().try_cast_mut_unconditional_control_node();
            if !unconditional.is_null() {
                let succ = unconditional.target();
                // Resume edges into a resumable loop bypass its forward predecessor.
                if !(succ.is_loop() && succ.state().is_resumable_loop()) {
                    self.ranges.join(succ, block);
                }
            } else {
                block.for_each_successor(move |succ: Ptr<BasicBlock>| {
                    rt::dcheck!(!(succ.is_loop() && succ.state().is_resumable_loop()));
                    self.ranges.join(succ, block);
                    // Because of split-edge, {succ} cannot have phis.
                    rt::dcheck!(!succ.has_state() || !succ.has_phi());
                    self.process_node_base(block.control_node(), succ);
                });
            }
        }
        BlockProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process(&self, node: Ptr<UnsafeSmiUntag>, p2: Ptr<ProcessingState>) -> ProcessResult {
        self.union_update(
            node.base.base.base.base.p(),
            Range::intersect(self.get(NodeBase::input_node_mut(&*node, 0)), Range::smi()),
        );
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_checked_smi_untag(
        &self,
        node: Ptr<CheckedSmiUntag>,
        p2: Ptr<ProcessingState>,
    ) -> ProcessResult {
        self.union_update(
            node.base.base.base.base.p(),
            Range::intersect(self.get(NodeBase::input_node_mut(&*node, 0)), Range::smi()),
        );
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_checked_smi_sized_int32(
        &self,
        node: Ptr<CheckedSmiSizedInt32>,
        p2: Ptr<ProcessingState>,
    ) -> ProcessResult {
        self.union_update(
            node.base.base.base.base.p(),
            Range::intersect(self.get(NodeBase::input_node_mut(&*node, 0)), Range::smi()),
        );
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_int32_increment(&self, node: Ptr<Int32Increment>, p2: Ptr<ProcessingState>) -> ProcessResult {
        self.union_update_truncating_int32(
            node.base.base.base.base.base.p(),
            Range::add(self.get(NodeBase::input_node_mut(&*node, 0)), Range::new(1)),
        );
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_int32_increment_with_overflow(
        &self,
        node: Ptr<Int32IncrementWithOverflow>,
        p2: Ptr<ProcessingState>,
    ) -> ProcessResult {
        self.union_update_int32(
            node.base.base.base.base.base.p(),
            Range::add(self.get(NodeBase::input_node_mut(&*node, 0)), Range::new(1)),
        );
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_int32_add(&self, node: Ptr<Int32Add>, p2: Ptr<ProcessingState>) -> ProcessResult {
        self.union_update_truncating_int32(
            node.base.base.base.base.base.p(),
            Range::add(self.get(NodeBase::input_node_mut(&*node, 0)), self.get(NodeBase::input_node_mut(&*node, 1))),
        );
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_int32_add_with_overflow(
        &self,
        node: Ptr<Int32AddWithOverflow>,
        p2: Ptr<ProcessingState>,
    ) -> ProcessResult {
        self.union_update_int32(
            node.base.base.base.base.base.p(),
            Range::add(self.get(NodeBase::input_node_mut(&*node, 0)), self.get(NodeBase::input_node_mut(&*node, 1))),
        );
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_int32_decrement(&self, node: Ptr<Int32Decrement>, p2: Ptr<ProcessingState>) -> ProcessResult {
        self.union_update_truncating_int32(
            node.base.base.base.base.base.p(),
            Range::sub(self.get(NodeBase::input_node_mut(&*node, 0)), Range::new(1)),
        );
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_int32_decrement_with_overflow(
        &self,
        node: Ptr<Int32DecrementWithOverflow>,
        p2: Ptr<ProcessingState>,
    ) -> ProcessResult {
        self.union_update_int32(
            node.base.base.base.base.base.p(),
            Range::sub(self.get(NodeBase::input_node_mut(&*node, 0)), Range::new(1)),
        );
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_int32_subtract(&self, node: Ptr<Int32Subtract>, p2: Ptr<ProcessingState>) -> ProcessResult {
        self.union_update_truncating_int32(
            node.base.base.base.base.base.p(),
            Range::sub(self.get(NodeBase::input_node_mut(&*node, 0)), self.get(NodeBase::input_node_mut(&*node, 1))),
        );
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_int32_subtract_with_overflow(
        &self,
        node: Ptr<Int32SubtractWithOverflow>,
        p2: Ptr<ProcessingState>,
    ) -> ProcessResult {
        self.union_update_int32(
            node.base.base.base.base.base.p(),
            Range::sub(self.get(NodeBase::input_node_mut(&*node, 0)), self.get(NodeBase::input_node_mut(&*node, 1))),
        );
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_float64_add(&self, node: Ptr<Float64Add>, p2: Ptr<ProcessingState>) -> ProcessResult {
        self.union_update(
            node.base.base.base.base.base.p(),
            Range::add(self.get(NodeBase::input_node_mut(&*node, 0)), self.get(NodeBase::input_node_mut(&*node, 1))),
        );
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_float64_speculate_safe_add(
        &self,
        node: Ptr<Float64SpeculateSafeAdd>,
        p2: Ptr<ProcessingState>,
    ) -> ProcessResult {
        self.union_update(
            node.base.base.base.base.base.p(),
            Range::add(self.get(NodeBase::input_node_mut(&*node, 0)), self.get(NodeBase::input_node_mut(&*node, 1))),
        );
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_float64_subtract(
        &self,
        node: Ptr<Float64Subtract>,
        p2: Ptr<ProcessingState>,
    ) -> ProcessResult {
        self.union_update(
            node.base.base.base.base.base.p(),
            Range::sub(self.get(NodeBase::input_node_mut(&*node, 0)), self.get(NodeBase::input_node_mut(&*node, 1))),
        );
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_float64_multiply(
        &self,
        node: Ptr<Float64Multiply>,
        p2: Ptr<ProcessingState>,
    ) -> ProcessResult {
        self.union_update(
            node.base.base.base.base.base.p(),
            Range::mul(self.get(NodeBase::input_node_mut(&*node, 0)), self.get(NodeBase::input_node_mut(&*node, 1))),
        );
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_int32_multiply(&self, node: Ptr<Int32Multiply>, p2: Ptr<ProcessingState>) -> ProcessResult {
        self.union_update_truncating_int32(
            node.base.base.base.base.base.p(),
            Range::mul(self.get(NodeBase::input_node_mut(&*node, 0)), self.get(NodeBase::input_node_mut(&*node, 1))),
        );
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_int32_multiply_with_overflow(
        &self,
        node: Ptr<Int32MultiplyWithOverflow>,
        p2: Ptr<ProcessingState>,
    ) -> ProcessResult {
        self.union_update_int32(
            node.base.base.base.base.base.p(),
            Range::mul(self.get(NodeBase::input_node_mut(&*node, 0)), self.get(NodeBase::input_node_mut(&*node, 1))),
        );
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_int32_modulus_with_overflow(
        &self,
        node: Ptr<Int32ModulusWithOverflow>,
        p2: Ptr<ProcessingState>,
    ) -> ProcessResult {
        self.union_update_int32(
            node.base.base.base.base.base.p(),
            Range::mod_(self.get(NodeBase::input_node_mut(&*node, 0)), self.get(NodeBase::input_node_mut(&*node, 1))),
        );
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_int32_bitwise_and(
        &self,
        node: Ptr<Int32BitwiseAnd>,
        p2: Ptr<ProcessingState>,
    ) -> ProcessResult {
        self.union_update_int32(
            node.base.base.base.base.base.p(),
            Range::bitwise_and(
                self.get(NodeBase::input_node_mut(&*node, 0)),
                self.get(NodeBase::input_node_mut(&*node, 1)),
            ),
        );
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_int32_bitwise_or(
        &self,
        node: Ptr<Int32BitwiseOr>,
        p2: Ptr<ProcessingState>,
    ) -> ProcessResult {
        self.union_update_int32(
            node.base.base.base.base.base.p(),
            Range::bitwise_or(
                self.get(NodeBase::input_node_mut(&*node, 0)),
                self.get(NodeBase::input_node_mut(&*node, 1)),
            ),
        );
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_int32_bitwise_xor(
        &self,
        node: Ptr<Int32BitwiseXor>,
        p2: Ptr<ProcessingState>,
    ) -> ProcessResult {
        self.union_update_int32(
            node.base.base.base.base.base.p(),
            Range::bitwise_xor(
                self.get(NodeBase::input_node_mut(&*node, 0)),
                self.get(NodeBase::input_node_mut(&*node, 1)),
            ),
        );
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_int32_shift_left(
        &self,
        node: Ptr<Int32ShiftLeft>,
        p2: Ptr<ProcessingState>,
    ) -> ProcessResult {
        self.union_update_int32(
            node.base.base.base.base.base.p(),
            Range::shift_left(
                self.get(NodeBase::input_node_mut(&*node, 0)),
                self.get(NodeBase::input_node_mut(&*node, 1)),
            ),
        );
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_int32_shift_right(
        &self,
        node: Ptr<Int32ShiftRight>,
        p2: Ptr<ProcessingState>,
    ) -> ProcessResult {
        self.union_update_int32(
            node.base.base.base.base.base.p(),
            Range::shift_right(
                self.get(NodeBase::input_node_mut(&*node, 0)),
                self.get(NodeBase::input_node_mut(&*node, 1)),
            ),
        );
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_int32_shift_right_logical(
        &self,
        node: Ptr<Int32ShiftRightLogical>,
        p2: Ptr<ProcessingState>,
    ) -> ProcessResult {
        self.union_update_uint32(
            node.base.base.base.base.p(),
            Range::shift_right_logical(
                self.get(NodeBase::input_node_mut(&*node, 0)),
                self.get(NodeBase::input_node_mut(&*node, 1)),
            ),
        );
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_truncate_uint32_to_int32(
        &self,
        node: Ptr<TruncateUint32ToInt32>,
        p2: Ptr<ProcessingState>,
    ) -> ProcessResult {
        self.union_update_truncating_int32(node.base.base.base.base.p(), self.get(NodeBase::input_node_mut(&*node, 0)));
        ProcessResult::Continue
    }

    /// These conversions don't change the number, and numbers that don't have the
    /// other representation don't get here.
    #[inline]
    pub unsafe fn process_checked_uint32_to_int32(
        &self,
        node: Ptr<CheckedUint32ToInt32>,
        p2: Ptr<ProcessingState>,
    ) -> ProcessResult {
        self.union_update_int32(
            node.base.base.base.base.p(),
            Range::intersect(Range::non_negative_int32(), self.get(NodeBase::input_node_mut(&*node, 0))),
        );
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_checked_int32_to_uint32(
        &self,
        node: Ptr<CheckedInt32ToUint32>,
        p2: Ptr<ProcessingState>,
    ) -> ProcessResult {
        self.union_update_uint32(
            node.base.base.base.base.p(),
            Range::intersect(Range::non_negative_int32(), self.get(NodeBase::input_node_mut(&*node, 0))),
        );
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_unsafe_int32_to_uint32(
        &self,
        node: Ptr<UnsafeInt32ToUint32>,
        p2: Ptr<ProcessingState>,
    ) -> ProcessResult {
        let range = self.get(NodeBase::input_node_mut(&*node, 0));
        self.union_update_uint32(
            node.base.base.base.base.p(),
            if NodeRanges::is_same_as_uint32(range) { range } else { Range::uint32() },
        );
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_builtin_string_prototype_char_code_or_code_point_at(
        &self,
        node: Ptr<BuiltinStringPrototypeCharCodeOrCodePointAt>,
        p2: Ptr<ProcessingState>,
    ) -> ProcessResult {
        self.union_update_int32(
            node.base.base.base.base.p(),
            if matches!(node.mode(), BuiltinStringPrototypeCharCodeOrCodePointAtMode::CharCodeAt) {
                Range::with_max(0, String::MAX_UTF16_CODE_UNIT as isize)
            } else {
                Range::with_max(0, String::MAX_CODE_POINT as isize)
            },
        );
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_load_unsigned_int_typed_array_element(
        &self,
        node: Ptr<LoadUnsignedIntTypedArrayElement>,
        p2: Ptr<ProcessingState>,
    ) -> ProcessResult {
        self.union_update_uint32(node.cast(), Self::unsigned_typed_array_element_range(node.elements_kind()));
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_load_unsigned_int_constant_typed_array_element(
        &self,
        node: Ptr<LoadUnsignedIntConstantTypedArrayElement>,
        p2: Ptr<ProcessingState>,
    ) -> ProcessResult {
        self.union_update_uint32(
            node.base.base.base.base.p(),
            Self::unsigned_typed_array_element_range(node.elements_kind()),
        );
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_load_tagged_field(
        &self,
        node: Ptr<LoadTaggedField>,
        p2: Ptr<ProcessingState>,
    ) -> ProcessResult {
        if node.type_() == node_type::SMI {
            self.union_update(
                node.cast(),
                if matches!(node.is_array_length(), IsArrayLength::Yes) {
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
        &self,
        node: Ptr<LoadFixedArrayElement>,
        p2: Ptr<ProcessingState>,
    ) -> ProcessResult {
        if matches!(node.load_type(), LoadType::Smi) {
            self.union_update(node.base.base.base.base.p(), Range::smi());
        }
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_node<NodeT: Copy>(&self, node: Ptr<NodeT>, p2: Ptr<ProcessingState>) -> ProcessResult {
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_node_3<NodeT: Copy>(&self, node: Ptr<NodeT>, p2: Ptr<ProcessingState>) -> ProcessResult {
        self.union_update(node.cast(), Range::int32());
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_node_2<NodeT: Copy>(&self, node: Ptr<NodeT>, p2: Ptr<ProcessingState>) -> ProcessResult {
        let info = node.cast::<NodeBase>().exception_handler_info_mut();
        if info.has_exception_handler() && !info.should_lazy_deopt() {
            let exception_handler = node.cast::<NodeBase>().exception_handler_info_mut().catch_block();
            // DCHECK(exception_handler->is_exception_handler_block());
            self.ranges.join(exception_handler, self.current_block);
        }
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_control_node_for(&self, node: Ptr<BranchIfInt32Compare>, succ: Ptr<BasicBlock>) {
        self.process_compare_branch_if_int32_compare(node, succ);
    }

    #[inline]
    pub unsafe fn process_control_node_for_branch_if_uint32_compare(
        &self,
        node: Ptr<BranchIfUint32Compare>,
        succ: Ptr<BasicBlock>,
    ) {
        self.process_compare_branch_if_uint32_compare(node, succ);
    }

    #[inline]
    pub unsafe fn process_compare_branch_if_int32_compare(
        &self,
        node: Ptr<BranchIfInt32Compare>,
        succ: Ptr<BasicBlock>,
    ) {
        // DCHECK_EQ(succ->predecessor_count(), 1);
        let lhs = node.input_node_mut(0);
        let rhs = node.input_node_mut(1);
        let lhs_range = self.get(lhs);
        let rhs_range = self.get(rhs);
        match node.operation() {
            Operation::LessThan => {
                if node.if_true() == succ {
                    self.narrow_number(succ, lhs, Range::constrain_less_than(lhs_range, rhs_range));
                    self.narrow_number(succ, rhs, Range::constrain_greater_than(rhs_range, lhs_range));
                } else {
                    // DCHECK_EQ(node->if_false(), succ);
                    self.narrow_number(succ, lhs, Range::constrain_greater_than_or_equal(lhs_range, rhs_range));
                    self.narrow_number(succ, rhs, Range::constrain_less_than_or_equal(rhs_range, lhs_range));
                }
            }
            Operation::LessThanOrEqual => {
                if node.if_true() == succ {
                    self.narrow_number(succ, lhs, Range::constrain_less_than_or_equal(lhs_range, rhs_range));
                    self.narrow_number(succ, rhs, Range::constrain_greater_than_or_equal(rhs_range, lhs_range));
                } else {
                    // DCHECK_EQ(node->if_false(), succ);
                    self.narrow_number(succ, lhs, Range::constrain_greater_than(lhs_range, rhs_range));
                    self.narrow_number(succ, rhs, Range::constrain_less_than(rhs_range, lhs_range));
                }
            }
            Operation::GreaterThan => {
                if node.if_true() == succ {
                    self.narrow_number(succ, lhs, Range::constrain_greater_than(lhs_range, rhs_range));
                    self.narrow_number(succ, rhs, Range::constrain_less_than(rhs_range, lhs_range));
                } else {
                    // DCHECK_EQ(node->if_false(), succ);
                    self.narrow_number(succ, lhs, Range::constrain_less_than_or_equal(lhs_range, rhs_range));
                    self.narrow_number(succ, rhs, Range::constrain_greater_than_or_equal(rhs_range, lhs_range));
                }
            }
            Operation::GreaterThanOrEqual => {
                if node.if_true() == succ {
                    self.narrow_number(succ, lhs, Range::constrain_greater_than_or_equal(lhs_range, rhs_range));
                    self.narrow_number(succ, rhs, Range::constrain_less_than_or_equal(rhs_range, lhs_range));
                } else {
                    // DCHECK_EQ(node->if_false(), succ);
                    self.narrow_number(succ, lhs, Range::constrain_less_than(lhs_range, rhs_range));
                    self.narrow_number(succ, rhs, Range::constrain_greater_than(rhs_range, lhs_range));
                }
            }
            Operation::Equal | Operation::StrictEqual => {
                if node.if_true() == succ {
                    let eq = Range::intersect(lhs_range, rhs_range);
                    self.narrow_number(succ, lhs, eq);
                    self.narrow_number(succ, rhs, eq);
                }
            }
            _ => {
                unreachable!();
            }
        }
        if node.operation() == if node.if_true() == succ { Operation::LessThan } else { Operation::GreaterThanOrEqual }
        {
            self.ranges.add_less_than(succ, lhs, rhs);
        } else if node.operation()
            == if node.if_true() == succ { Operation::GreaterThan } else { Operation::LessThanOrEqual }
        {
            self.ranges.add_less_than(succ, rhs, lhs);
        }
    }

    #[inline]
    pub unsafe fn process_compare_branch_if_uint32_compare(
        &self,
        node: Ptr<BranchIfUint32Compare>,
        succ: Ptr<BasicBlock>,
    ) {
        // DCHECK_EQ(succ->predecessor_count(), 1);
        let lhs = node.input_node_mut(0);
        let rhs = node.input_node_mut(1);
        let lhs_range = self.get(lhs);
        let rhs_range = self.get(rhs);
        match node.operation() {
            Operation::LessThan => {
                if node.if_true() == succ {
                    self.narrow_number(succ, lhs, Range::constrain_less_than(lhs_range, rhs_range));
                    self.narrow_number(succ, rhs, Range::constrain_greater_than(rhs_range, lhs_range));
                } else {
                    // DCHECK_EQ(node->if_false(), succ);
                    self.narrow_number(succ, lhs, Range::constrain_greater_than_or_equal(lhs_range, rhs_range));
                    self.narrow_number(succ, rhs, Range::constrain_less_than_or_equal(rhs_range, lhs_range));
                }
            }
            Operation::LessThanOrEqual => {
                if node.if_true() == succ {
                    self.narrow_number(succ, lhs, Range::constrain_less_than_or_equal(lhs_range, rhs_range));
                    self.narrow_number(succ, rhs, Range::constrain_greater_than_or_equal(rhs_range, lhs_range));
                } else {
                    // DCHECK_EQ(node->if_false(), succ);
                    self.narrow_number(succ, lhs, Range::constrain_greater_than(lhs_range, rhs_range));
                    self.narrow_number(succ, rhs, Range::constrain_less_than(rhs_range, lhs_range));
                }
            }
            Operation::GreaterThan => {
                if node.if_true() == succ {
                    self.narrow_number(succ, lhs, Range::constrain_greater_than(lhs_range, rhs_range));
                    self.narrow_number(succ, rhs, Range::constrain_less_than(rhs_range, lhs_range));
                } else {
                    // DCHECK_EQ(node->if_false(), succ);
                    self.narrow_number(succ, lhs, Range::constrain_less_than_or_equal(lhs_range, rhs_range));
                    self.narrow_number(succ, rhs, Range::constrain_greater_than_or_equal(rhs_range, lhs_range));
                }
            }
            Operation::GreaterThanOrEqual => {
                if node.if_true() == succ {
                    self.narrow_number(succ, lhs, Range::constrain_greater_than_or_equal(lhs_range, rhs_range));
                    self.narrow_number(succ, rhs, Range::constrain_less_than_or_equal(rhs_range, lhs_range));
                } else {
                    // DCHECK_EQ(node->if_false(), succ);
                    self.narrow_number(succ, lhs, Range::constrain_less_than(lhs_range, rhs_range));
                    self.narrow_number(succ, rhs, Range::constrain_greater_than(rhs_range, lhs_range));
                }
            }
            Operation::Equal | Operation::StrictEqual => {
                if node.if_true() == succ {
                    let eq = Range::intersect(lhs_range, rhs_range);
                    self.narrow_number(succ, lhs, eq);
                    self.narrow_number(succ, rhs, eq);
                }
            }
            _ => {
                unreachable!();
            }
        }
        if node.operation() == if node.if_true() == succ { Operation::LessThan } else { Operation::GreaterThanOrEqual }
        {
            self.ranges.add_less_than(succ, lhs, rhs);
        } else if node.operation()
            == if node.if_true() == succ { Operation::GreaterThan } else { Operation::LessThanOrEqual }
        {
            self.ranges.add_less_than(succ, rhs, lhs);
        }
    }

    /// Narrows {node}, and also what it is a conversion of.
    #[inline]
    pub unsafe fn narrow_number(&self, block: Ptr<BasicBlock>, mut node: Ptr<ValueNode>, range: Range) {
        self.ranges.narrow_update(block, node, range);
        while node.is::<{ NodeBase::OPCODE_OF_CHECKED_INT32_TO_UINT32 as u16 }>()
            || node.is::<{ NodeBase::OPCODE_OF_UNSAFE_INT32_TO_UINT32 as u16 }>()
            || node.is::<{ NodeBase::OPCODE_OF_CHECKED_UINT32_TO_INT32 as u16 }>()
            || node.is::<{ NodeBase::OPCODE_OF_IDENTITY as u16 }>()
        {
            let input = node.input_node_mut(0);
            let input_range = self.ranges.get(block, input);
            if node.is::<{ NodeBase::OPCODE_OF_UNSAFE_INT32_TO_UINT32 as u16 }>()
                && !NodeRanges::is_same_as_uint32(range)
                && !NodeRanges::is_same_as_uint32(input_range)
            {
                break;
            }
            self.ranges.narrow_update(block, input, Range::intersect(range, input_range));
            node = input;
        }
    }

    #[inline]
    pub unsafe fn process_node_base(&self, node: Ptr<ControlNode>, succ: Ptr<BasicBlock>) {
        match node.opcode() {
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
                self.process_control_node_for((*node).cast_mut::<BranchIfInt32Compare>(), succ);
            }
            Opcode::BranchIfUint32Compare => {
                self.process_control_node_for_branch_if_uint32_compare(
                    (*node).cast_mut::<BranchIfUint32Compare>(),
                    succ,
                );
            }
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
    pub unsafe fn is_done(&self) -> bool { self.is_done }

    #[inline]
    // DCHECK_NOT_NULL(current_block);
    pub unsafe fn get(&self, node: Ptr<ValueNode>) -> Range { self.ranges.get(self.current_block, node) }

    #[inline]
    pub unsafe fn union_update(&self, node: Ptr<ValueNode>, range: Range) {
        rt::dcheck!(!self.current_block.is_null());
        self.ranges.union_update(self.current_block, node, range);
    }

    #[inline]
    pub unsafe fn union_update_int32(&self, node: Ptr<ValueNode>, range: Range) {
        // WARNING: This entails that the current range analysis cannot be used to
        // identify truncation, since we always intersect Int32 operations range.
        rt::dcheck!(!self.current_block.is_null());
        self.ranges.union_update(self.current_block, node, Range::intersect(Range::int32(), range));
    }

    #[inline]
    pub unsafe fn union_update_truncating_int32(&self, node: Ptr<ValueNode>, range: Range) {
        // Nodes with Int32 value representation without overflow check will
        // truncate their values back to Int32. If they overflow, their ranges are
        // approximated to Range::Int32().
        rt::dcheck!(!self.current_block.is_null());
        self.ranges.union_update(self.current_block, node, if range.is_int32() { range } else { Range::int32() });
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
    pub unsafe fn union_update_uint32(&self, node: Ptr<ValueNode>, range: Range) {
        // WARNING: This entails that the current range analysis cannot be used to
        // identify truncation, since we always intersect Int32 operations range.
        rt::dcheck!(!self.current_block.is_null());
        self.ranges.union_update(self.current_block, node, Range::intersect(Range::uint32(), range));
    }

    #[inline]
    pub unsafe fn process_phis(&self, block: Ptr<BasicBlock>) {
        let pred_count: i32 =
            if block.is_loop() { block.predecessor_count().wrapping_sub(1) } else { block.predecessor_count() };
        let range = block.phis();
        let begin = range.begin_mut();
        let end = range.end_mut();
        while !begin.eq(end) {
            let phi = *begin.deref();
            // Union all inputs first, so the phi is inserted only once.
            let phi_range = optional_3::<Range>::new();
            for i in 0..pred_count {
                let pred = block.predecessor_at(i);
                if !self.ranges.is_initialized(pred) {
                    // Live forward preds are processed before `block`.
                    rt::dcheck!(pred.is_dead());
                    continue;
                }
                let mut input_range = self.ranges.get(pred, phi.input_node_mut(i));
                if phi.cast::<ValueNode>().is_int32() {
                    // Since phi representation selector promoted this phi to Int32,
                    // take its range into consideration.
                    input_range = Range::intersect(Range::int32(), input_range);
                }
                phi_range.assign_value_2::<Range>(if phi_range.to_bool_2() {
                    Range::union_(*phi_range.deref_mut(), input_range)
                } else {
                    input_range
                });
            }
            if phi_range.to_bool_2() {
                self.ranges.union_update(block, phi.cast(), *phi_range.deref_mut());
            }
            begin.inc();
        }
    }

    #[inline]
    pub unsafe fn initialize_loop_phis_if_missing(&self, block: Ptr<BasicBlock>) {
        if !block.has_phi() {
            return;
        }
        let range = block.phis();
        let begin = range.begin_mut();
        let end = range.end_mut();
        while !begin.eq(end) {
            let phi = *begin.deref();
            self.ranges.initialize_range_if_missing(
                block,
                phi.cast(),
                if phi.cast::<ValueNode>().is_int32() { Range::int32() } else { Range::all() },
            );
            begin.inc();
        }
    }

    /// Returns true if the loop reach a fixpoint.
    #[inline]
    pub unsafe fn process_loop_phis_backedge(&self, block: Ptr<BasicBlock>, backedge_pred: Ptr<BasicBlock>) -> bool {
        if !block.has_phi() {
            return true;
        }
        rt::dcheck!(backedge_pred == block.backedge_predecessor());
        // DCHECK(ranges.IsProcessed(block));
        if V8_FLAGS.trace_maglev_range_analysis.to_value() {
            rt::object!(t = StdoutStream::construct());
            shl_2(
                shl::<_, 47>(t, Ptr::new(rt::literal(b"[ranges] >>>> Processing backedges for Block b\0"))),
                block.id(),
            )
            .cast::<ostream>()
            .shl(Some(endl_plain));
        }
        let mut is_done = true;
        let range_2 = block.phis();
        let begin = range_2.begin_mut();
        let end = range_2.end_mut();
        while !begin.eq(end) {
            let phi = *begin.deref();
            let range = self.ranges.get(block, phi.cast());
            let backedge = self.ranges.get(backedge_pred, phi.backedge());
            let mut widened = Range::widen(range, backedge);
            if phi.cast::<ValueNode>().is_int32() {
                // Since phi representation selector promoted this phi to Int32,
                // take its range into consideration when widening.
                widened = Range::intersect(Range::int32(), widened);
            }
            if V8_FLAGS.trace_maglev_range_analysis.to_value() {
                rt::object!(t = StdoutStream::construct());
                shl::<_, 2>(
                    shl_3::<_, Ptr<PrintNodeBrief>>(
                        shl::<_, 21>(t, Ptr::new(rt::literal(b"[ranges] Processing \0"))),
                        Ptr::to(&mut PrintNodeBrief::new(phi.base.base.p())),
                    ),
                    Ptr::new(rt::literal(b":\0")),
                )
                .cast::<ostream>()
                .shl(Some(endl_plain));
            }
            trace_range!(range.p(), b"[ranges]     before = \0");
            trace_range!(backedge.p(), b"[ranges]     new    = \0");
            trace_range!(widened.p(), b"[ranges]     widen  = \0");
            if !range.eq(widened) {
                if V8_FLAGS.trace_maglev_range_analysis.to_value() {
                    rt::object!(t = StdoutStream::construct());
                    shl::<_, 30>(t, Ptr::new(rt::literal(b"[ranges] FIXPOINT NOT REACHED\0")))
                        .cast::<ostream>()
                        .shl(Some(endl_plain));
                }
                is_done = false;
                self.ranges.union_update(block, phi.cast(), widened);
            }
            if V8_FLAGS.trace_maglev_range_analysis.to_value() {
                rt::object!(t = StdoutStream::construct());
                shl_2(
                    shl::<_, 54>(t, Ptr::new(rt::literal(b"[ranges] <<<< End of processing backedges for Block b\0"))),
                    block.id(),
                )
                .cast::<ostream>()
                .shl(Some(endl_plain));
            }
            begin.inc();
        }
        is_done
    }
}

rt::forward!(RangeProcessor as maglev_graph_processor::New<NodeRanges>: new(node_ranges: Ptr<NodeRanges>) -> Self = Self::new);

impl NodeRanges {
    #[inline]
    pub unsafe fn process_graph(&self) {
        self.compute_dominators();
        // TODO(victorgomes): The first pass could be shared with another
        // optimization.
        let processor = GraphProcessor::<RangeProcessor>::new(self.p());
        while !processor.node_processor().is_done() {
            processor.process_graph(self.graph);
        }
    }
}
