// Copyright 2014 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/loop-analysis.cc, src/compiler/loop-analysis.h

use crate::builtin_definitions::builtin;
use crate::experimental::redline::base::json_parser::ConstructCopy;
use crate::lib::algorithm::count;
use crate::lib::deque::DequeRecyclingZoneAllocator;
use crate::lib::hash_table::{HashConstIteratorNodePtrHashNodePtr, ne_hash_const_iterator};
use crate::lib::iterator::{begin_const, end_const};
use crate::lib::unordered_set::UnorderedSetNodeNodePtrZoneAllocator;
use crate::lib::vector::VectorNodePtrAllocator_2;
use crate::src::base::iterator::iterator_range;
use crate::src::base::logging::{check, unreachable, v8_fatal};
use crate::src::builtins::builtins::Builtin;
use crate::src::codegen::tick_counter::TickCounter;
use crate::src::compiler::all_nodes::AllNodes;
use crate::src::compiler::common_operator::RelocatablePtrConstantInfo;
use crate::src::compiler::compiler_source_position_table::{SourcePositionTable, SourcePositionTableScope};
use crate::src::compiler::node::{InputEdges, InputEdgesIterator, Node, UseEdgesIterator, UsesConstIterator};
use crate::src::compiler::node_marker::NodeMarker;
use crate::src::compiler::node_origin_table::{NodeOriginTable, NodeOriginTableScope};
use crate::src::compiler::node_properties::NodeProperties;
use crate::src::compiler::opcodes::IrOpcodeValue;
use crate::src::compiler::operator::{OpEqualTo, OpHash, Operator, op_parameter};
use crate::src::compiler::turbofan_graph::TFGraph;
use crate::src::flags::flags::FlagValues;
use crate::src::utils::utils::print_f;
use crate::src::zone::zone::Zone;
use crate::src::zone::zone_containers::{ZoneDeque, ZoneUnorderedSetNode, ZoneVector};

/// TODO(titzer): don't assume entry edges have a particular index.
/// assume loops are entered here.
pub const ASSUMED_LOOP_ENTRY_INDEX: i32 = 0;

/// Represents a tree of loops in a graph.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoopTree {
    pub zone: *mut Zone,
    pub outer_loops: ZoneVector<*mut LoopTreeLoop>,
    pub all_loops: ZoneVector<LoopTreeLoop>,
    pub node_to_loop_num: ZoneVector<i32>,
    pub loop_nodes: ZoneVector<*mut Node>,
}

/// Represents a loop in the tree of loops, including the header nodes,
/// the body, and any nested loops.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoopTreeLoop {
    pub parent: *mut LoopTreeLoop,
    pub depth: i32,
    pub children: ZoneVector<*mut LoopTreeLoop>,
    pub header_start: i32,
    pub body_start: i32,
    pub exits_start: i32,
    pub exits_end: i32,
}

impl LoopTreeLoop {
    #[inline]
    pub unsafe fn parent(this: *const Self) -> *mut Self { (*this).parent }

    #[inline]
    pub unsafe fn children(this: *const Self) -> *const ZoneVector<*mut Self> { &raw const (*this).children }

    #[inline]
    pub unsafe fn header_size(this: *const Self) -> u32 { (*this).body_start.wrapping_sub((*this).header_start) as u32 }

    #[inline]
    pub unsafe fn body_size(this: *const Self) -> u32 { (*this).exits_start.wrapping_sub((*this).body_start) as u32 }

    #[inline]
    pub unsafe fn total_size(this: *const Self) -> u32 { (*this).exits_end.wrapping_sub((*this).header_start) as u32 }

    #[inline]
    pub unsafe fn depth(this: *const Self) -> u32 { (*this).depth as u32 }

    #[inline]
    pub unsafe fn new(zone: *mut Zone) -> Self {
        Self {
            parent: std::ptr::null_mut::<Self>(),
            depth: 0,
            children: ZoneVector::<*mut Self>::new(zone),
            header_start: -1,
            body_start: -1,
            exits_start: -1,
            exits_end: -1,
        }
    }
}

impl LoopTree {
    #[inline]
    pub unsafe fn construct(this: *mut Self, num_nodes: usize, zone: *mut Zone) {
        (*this).zone = zone;
        (*this).outer_loops = ZoneVector::<*mut LoopTreeLoop>::new(zone);
        (*this).all_loops = ZoneVector::<LoopTreeLoop>::new(zone);
        (*this).node_to_loop_num = ZoneVector::<i32>::with_size_and_def(num_nodes as i32 as usize, -1, zone);
        (*this).loop_nodes = ZoneVector::<*mut Node>::new(zone);
    }
}

impl LoopTreeLoop {
    #[inline]
    pub unsafe fn construct_move(this: *mut Self, p1: *mut Self) {
        (*this).parent = (*p1).parent;
        (*this).depth = (*p1).depth;
        ZoneVector::<*mut Self>::construct_move(&raw mut (*this).children, &raw mut (*p1).children);
        (*this).header_start = (*p1).header_start;
        (*this).body_start = (*p1).body_start;
        (*this).exits_start = (*p1).exits_start;
        (*this).exits_end = (*p1).exits_end;
    }
}

impl LoopTree {
    /// Return the innermost nested loop, if any, that contains {node}.
    #[inline]
    pub unsafe fn containing_loop(this: *mut Self, node: *mut Node) -> *mut LoopTreeLoop {
        if Node::id(node) as usize >= ZoneVector::<i32>::size(&raw const (*this).node_to_loop_num) {
            return std::ptr::null_mut::<LoopTreeLoop>();
        }
        let num = *ZoneVector::<i32>::index(&raw mut (*this).node_to_loop_num, Node::id(node) as usize);
        if num > 0 {
            ZoneVector::<LoopTreeLoop>::index(&raw mut (*this).all_loops, (num - 1) as usize)
        } else {
            std::ptr::null_mut::<LoopTreeLoop>()
        }
    }

    /// Check if the {loop} contains the {node}, either directly or by containing
    /// a nested loop that contains {node}.
    #[inline]
    pub unsafe fn contains(this: *mut Self, loop_: *const LoopTreeLoop, node: *mut Node) -> bool {
        let mut c = Self::containing_loop(this, node);
        while !c.is_null() {
            if c as *const LoopTreeLoop == loop_ {
                return true;
            }
            c = (*c).parent;
        }
        false
    }

    /// Return the list of outer loops.
    #[inline]
    pub unsafe fn outer_loops(this: *const Self) -> *const ZoneVector<*mut LoopTreeLoop> {
        &raw const (*this).outer_loops
    }

    /// Return the unique loop number for a given loop. Loop numbers start at {1}.
    #[inline]
    pub unsafe fn loop_num(this: *const Self, loop_: *const LoopTreeLoop) -> i32 {
        1i32.wrapping_add(
            rt::ptr_diff(loop_, ZoneVector::<LoopTreeLoop>::index_const(&raw const (*this).all_loops, 0)) as i32
        )
    }

    /// Return a range which can iterate over the header nodes of {loop}.
    #[inline]
    pub unsafe fn header_nodes(this: *mut Self, loop_: *const LoopTreeLoop) -> iterator_range<*mut *mut Node> {
        iterator_range::<*mut *mut Node>::with_begin(
            ZoneVector::<*mut Node>::index(&raw mut (*this).loop_nodes, 0).offset((*loop_).header_start as isize),
            ZoneVector::<*mut Node>::index(&raw mut (*this).loop_nodes, 0).offset((*loop_).body_start as isize),
        )
    }

    /// Return a range which can iterate over the body nodes of {loop}.
    #[inline]
    pub unsafe fn body_nodes(this: *mut Self, loop_: *const LoopTreeLoop) -> iterator_range<*mut *mut Node> {
        iterator_range::<*mut *mut Node>::with_begin(
            ZoneVector::<*mut Node>::index(&raw mut (*this).loop_nodes, 0).offset((*loop_).body_start as isize),
            ZoneVector::<*mut Node>::index(&raw mut (*this).loop_nodes, 0).offset((*loop_).exits_start as isize),
        )
    }

    /// Return a range which can iterate over the body nodes of {loop}.
    #[inline]
    pub unsafe fn exit_nodes(this: *mut Self, loop_: *const LoopTreeLoop) -> iterator_range<*mut *mut Node> {
        iterator_range::<*mut *mut Node>::with_begin(
            ZoneVector::<*mut Node>::index(&raw mut (*this).loop_nodes, 0).offset((*loop_).exits_start as isize),
            ZoneVector::<*mut Node>::index(&raw mut (*this).loop_nodes, 0).offset((*loop_).exits_end as isize),
        )
    }

    /// Return a range which can iterate over the nodes of {loop}.
    #[inline]
    pub unsafe fn loop_nodes(this: *mut Self, loop_: *const LoopTreeLoop) -> iterator_range<*mut *mut Node> {
        iterator_range::<*mut *mut Node>::with_begin(
            ZoneVector::<*mut Node>::index(&raw mut (*this).loop_nodes, 0).offset((*loop_).header_start as isize),
            ZoneVector::<*mut Node>::index(&raw mut (*this).loop_nodes, 0).offset((*loop_).exits_end as isize),
        )
    }

    /// Return the node that represents the control, i.e. the loop node itself.
    #[inline]
    pub unsafe fn get_loop_control(this: *mut Self, loop_: *const LoopTreeLoop) -> *mut Node {
        // TODO(turbofan): make the loop control node always first?
        let range = Self::header_nodes(this, loop_);
        for node in rt::values(range.begin(), range.end()) {
            if matches!(Node::opcode(node), IrOpcodeValue::Loop) {
                return node;
            }
        }
        unreachable!()
    }

    #[inline]
    pub unsafe fn new_loop(this: *mut Self) -> *mut LoopTreeLoop {
        ZoneVector::<LoopTreeLoop>::push_back_move_4(&raw mut (*this).all_loops, &mut LoopTreeLoop::new((*this).zone));
        let result = ZoneVector::<LoopTreeLoop>::back(&raw mut (*this).all_loops);
        result
    }

    #[inline]
    pub unsafe fn set_parent(this: *mut Self, parent: *mut LoopTreeLoop, child: *mut LoopTreeLoop) {
        if !parent.is_null() {
            ZoneVector::<*mut LoopTreeLoop>::push_back(&raw mut (*parent).children, &raw const child);
            (*child).parent = parent;
            (*child).depth = (*parent).depth.wrapping_add(1);
        } else {
            ZoneVector::<*mut LoopTreeLoop>::push_back(&raw mut (*this).outer_loops, &raw const child);
        }
    }
}

impl ConstructCopy<*mut LoopTreeLoop, 0, (), (), (), (), (), (), (), (), (), (), 0> for LoopTreeLoop {
    #[inline(always)]
    unsafe fn construct_copy(this: *mut Self, p1: *mut Self) { LoopTreeLoop::construct_move(this, p1) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoopFinder {
    pub _empty: u8,
}

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum LoopFinderPurpose {
    LoopPeeling,
    LoopUnrolling,
}

/// Copies a range of nodes any number of times.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct NodeCopier {
    /// Maps a node to its index in the {copies} vector.
    pub node_map: NodeMarker<usize>,
    /// The vector which contains the mapped nodes.
    pub copies: *mut ZoneVector<*mut Node>,
    /// How many copies of the nodes should be generated.
    pub copy_count: u32,
}

impl NodeCopier {
    /// {max}: The maximum number of nodes that this copier will track, including
    ///        the original nodes and all copies.
    /// {p}: A vector that holds the original nodes and all copies.
    /// {copy_count}: How many times the nodes should be copied.
    #[inline]
    pub unsafe fn construct(
        this: *mut Self,
        graph: *mut TFGraph,
        max: u32,
        p: *mut ZoneVector<*mut Node>,
        copy_count: u32,
    ) {
        NodeMarker::<usize>::construct(&raw mut (*this).node_map, graph, max);
        (*this).copies = p;
        (*this).copy_count = copy_count;
    }

    /// Helper version of {map} for one copy.
    #[inline(always)]
    pub unsafe fn map(this: *mut Self, node: *mut Node) -> *mut Node { Self::map_with_copy_index(this, node, 0) }

    #[inline]
    pub unsafe fn copy_nodes_node_ptr_hash_node_ptr_hash_const_iterator(
        this: *mut Self,
        graph: *mut TFGraph,
        tmp_zone_: *mut Zone,
        dead: *mut Node,
        nodes: iterator_range<HashConstIteratorNodePtrHashNodePtr>,
        source_positions: *mut SourcePositionTable,
        node_origins: *mut NodeOriginTable,
    ) {
        // Copy all the nodes first.
        let mut begin = nodes.begin();
        let end = nodes.end();
        while ne_hash_const_iterator::<*mut Node, *mut Node>(begin, end) {
            {
                let original = *begin.deref();
                let _position = rt::scoped(SourcePositionTableScope::new(
                    source_positions,
                    SourcePositionTable::get_source_position(source_positions, original),
                ));
                let _origin_scope =
                    rt::scoped(NodeOriginTableScope::new(node_origins, c"copy nodes".as_ptr(), original));
                NodeMarker::<usize>::set(
                    &raw mut (*this).node_map,
                    original,
                    ZoneVector::<*mut Node>::size((*this).copies).wrapping_add(1),
                );
                ZoneVector::<*mut Node>::push_back((*this).copies, &raw const original);
                for _ in 0..(*this).copy_count {
                    let copy = TFGraph::clone_node(graph, original);
                    ZoneVector::<*mut Node>::push_back((*this).copies, &raw const copy);
                }
            }
            HashConstIteratorNodePtrHashNodePtr::inc(&raw mut begin);
        }
        // Fix inputs of the copies.
        let mut begin_2 = nodes.begin();
        let end_2 = nodes.end();
        while ne_hash_const_iterator::<*mut Node, *mut Node>(begin_2, end_2) {
            let original = *begin_2.deref();
            for copy_index in 0..(*this).copy_count {
                let copy = Self::map_with_copy_index(this, original, copy_index);
                let mut i: i32 = 0;
                while i < Node::input_count(copy) {
                    Node::replace_input(
                        copy,
                        i,
                        Self::map_with_copy_index(this, Node::input_at(original, i), copy_index),
                    );
                    i += 1;
                }
            }
            HashConstIteratorNodePtrHashNodePtr::inc(&raw mut begin_2);
        }
    }

    #[inline]
    pub unsafe fn copy_nodes_node_ptr_ptr(
        this: *mut Self,
        graph: *mut TFGraph,
        tmp_zone_: *mut Zone,
        dead: *mut Node,
        nodes: iterator_range<*mut *mut Node>,
        source_positions: *mut SourcePositionTable,
        node_origins: *mut NodeOriginTable,
    ) {
        // Copy all the nodes first.
        for original in rt::values(nodes.begin(), nodes.end()) {
            let _position = rt::scoped(SourcePositionTableScope::new(
                source_positions,
                SourcePositionTable::get_source_position(source_positions, original),
            ));
            let _origin_scope = rt::scoped(NodeOriginTableScope::new(node_origins, c"copy nodes".as_ptr(), original));
            NodeMarker::<usize>::set(
                &raw mut (*this).node_map,
                original,
                ZoneVector::<*mut Node>::size((*this).copies).wrapping_add(1),
            );
            ZoneVector::<*mut Node>::push_back((*this).copies, &raw const original);
            for _ in 0..(*this).copy_count {
                let copy = TFGraph::clone_node(graph, original);
                ZoneVector::<*mut Node>::push_back((*this).copies, &raw const copy);
            }
        }
        // Fix inputs of the copies.
        for original in rt::values(nodes.begin(), nodes.end()) {
            for copy_index in 0..(*this).copy_count {
                let copy = Self::map_with_copy_index(this, original, copy_index);
                let mut i: i32 = 0;
                while i < Node::input_count(copy) {
                    Node::replace_input(
                        copy,
                        i,
                        Self::map_with_copy_index(this, Node::input_at(original, i), copy_index),
                    );
                    i += 1;
                }
            }
        }
    }
}

/// Temporary information for each node during marking.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct NodeInfo {
    pub node: *mut Node,
    /// link in chaining loop members
    pub next: *mut NodeInfo,
    pub backwards_visited: bool,
}

/// Temporary loop info needed during traversal and building the loop tree.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TempLoopInfo {
    pub header: *mut Node,
    pub header_list: *mut NodeInfo,
    pub exit_list: *mut NodeInfo,
    pub body_list: *mut NodeInfo,
    pub loop_: *mut LoopTreeLoop,
}

/// Encapsulation of the loop finding algorithm.
/// -----------------------------------------------------------------------------
/// Conceptually, the contents of a loop are those nodes that are "between" the
/// loop header and the backedges of the loop. Graphs in the soup of nodes can
/// form improper cycles, so standard loop finding algorithms that work on CFGs
/// aren't sufficient. However, in valid TurboFan graphs, all cycles involve
/// either a {Loop} node or a phi. The {Loop} node itself and its accompanying
/// phis are treated together as a set referred to here as the loop header.
/// This loop finding algorithm works by traversing the graph in two directions,
/// first from nodes to their inputs, starting at {end}, then in the reverse
/// direction, from nodes to their uses, starting at loop headers.
/// 1 bit per loop per node per direction are required during the marking phase.
/// To handle nested loops correctly, the algorithm must filter some reachability
/// marks on edges into/out-of the loop header nodes.
/// Note: this algorithm assumes there are no unreachable loop header nodes
/// (including loop phis).
#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoopFinderImpl {
    pub zone: *mut Zone,
    pub end: *mut Node,
    pub queue: ZoneDeque<*mut Node>,
    pub queued: NodeMarker<bool>,
    pub info: ZoneVector<NodeInfo>,
    pub loops: ZoneVector<TempLoopInfo>,
    pub loop_num: ZoneVector<i32>,
    pub loop_tree: *mut LoopTree,
    pub loops_found: i32,
    pub width: i32,
    pub backward: *mut u32,
    pub forward: *mut u32,
    pub tick_counter: *mut TickCounter,
}

impl LoopFinderImpl {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { ZoneDeque::<*mut Node>::destroy::<64, 64>(&raw mut (*this).queue); }

    #[inline]
    pub unsafe fn construct(
        this: *mut Self,
        graph: *mut TFGraph,
        loop_tree: *mut LoopTree,
        tick_counter: *mut TickCounter,
        zone: *mut Zone,
    ) {
        (*this).zone = zone;
        (*this).end = TFGraph::end(graph);
        (*this).queue = ZoneDeque::<*mut Node>::new(zone);
        NodeMarker::<bool>::construct(&raw mut (*this).queued, graph, 2);
        (*this).info = ZoneVector::<NodeInfo>::with_size_and_def(
            TFGraph::node_count(graph),
            NodeInfo {
                node: std::ptr::null_mut::<Node>(),
                next: std::ptr::null_mut::<NodeInfo>(),
                backwards_visited: false,
            },
            zone,
        );
        (*this).loops = ZoneVector::<TempLoopInfo>::new(zone);
        (*this).loop_num = ZoneVector::<i32>::with_size_and_def(TFGraph::node_count(graph), -1, zone);
        (*this).loop_tree = loop_tree;
        (*this).loops_found = 0;
        (*this).width = 0;
        (*this).backward = std::ptr::null_mut::<u32>();
        (*this).forward = std::ptr::null_mut::<u32>();
        (*this).tick_counter = tick_counter;
    }

    #[inline]
    pub unsafe fn run(this: *mut Self) {
        Self::propagate_backward(this);
        Self::propagate_forward(this);
        Self::finish_loop_tree(this);
    }

    #[inline]
    pub unsafe fn print(this: *mut Self) {
        // Print out the results.
        for ni in rt::each(
            ZoneVector::<NodeInfo>::begin(&raw mut (*this).info),
            ZoneVector::<NodeInfo>::end(&raw mut (*this).info),
        ) {
            if (*ni).node.is_null() {
                continue;
            }
            let mut i: i32 = 1;
            while i <= (*this).loops_found {
                let index = (Node::id((*ni).node) as i32).wrapping_mul((*this).width).wrapping_add(i >> 5);
                let marked_forward = (*(*this).forward.offset(index as isize) & (1 << (i & 0x1F))) != 0;
                let marked_backward = (*(*this).backward.offset(index as isize) & (1 << (i & 0x1F))) != 0;
                if marked_forward && marked_backward {
                    print_f(c"X".as_ptr(), rt::va!());
                } else if marked_forward {
                    print_f(c">".as_ptr(), rt::va!());
                } else if marked_backward {
                    print_f(c"<".as_ptr(), rt::va!());
                } else {
                    print_f(c" ".as_ptr(), rt::va!());
                }
                i = i.wrapping_add(1);
            }
            print_f(c" #%d:%s\n".as_ptr(), rt::va!(Node::id((*ni).node), Operator::mnemonic(Node::op((*ni).node))));
        }
        let mut i: i32 = 0;
        for li in rt::each(
            ZoneVector::<TempLoopInfo>::begin(&raw mut (*this).loops),
            ZoneVector::<TempLoopInfo>::end(&raw mut (*this).loops),
        ) {
            print_f(c"Loop %d headed at #%d\n".as_ptr(), rt::va!(i, Node::id((*li).header)));
            i = i.wrapping_add(1);
        }
        for loop_ in rt::values(
            ZoneVector::<*mut LoopTreeLoop>::begin(&raw mut (*(*this).loop_tree).outer_loops),
            ZoneVector::<*mut LoopTreeLoop>::end(&raw mut (*(*this).loop_tree).outer_loops),
        ) {
            Self::print_loop(this, loop_);
        }
    }

    #[inline]
    pub unsafe fn num_nodes(this: *mut Self) -> i32 {
        ZoneVector::<i32>::size(&raw const (*(*this).loop_tree).node_to_loop_num) as i32
    }

    /// Tb = Tb | (Fb - loop_filter)
    #[inline]
    pub unsafe fn propagate_backward_marks(this: *mut Self, from: *mut Node, to: *mut Node, loop_filter: i32) -> bool {
        if from == to {
            return false;
        }
        let fp = (*this).backward.offset(Node::id(from).wrapping_mul((*this).width as u32) as isize);
        let tp = (*this).backward.offset(Node::id(to).wrapping_mul((*this).width as u32) as isize);
        let mut change = false;
        let mut i: i32 = 0;
        while i < (*this).width {
            let mask: u32 = if i == loop_filter >> 5 { !(1 << (loop_filter & 0x1F)) } else { 0xFFFFFFFF };
            let prev = *tp.offset(i as isize);
            let next = prev | (*fp.offset(i as isize) & mask);
            *tp.offset(i as isize) = next;
            if !change && prev != next {
                change = true;
            }
            i += 1;
        }
        change
    }

    /// Tb = Tb | B
    #[inline]
    pub unsafe fn set_backward_mark(this: *mut Self, to: *mut Node, loop_num: i32) -> bool {
        let tp = (*this)
            .backward
            .offset(Node::id(to).wrapping_mul((*this).width as u32).wrapping_add((loop_num >> 5) as u32) as isize);
        let prev = *tp.add(0);
        let next = prev | (1 << (loop_num & 0x1F));
        *tp.add(0) = next;
        next != prev
    }

    /// Tf = Tf | B
    #[inline]
    pub unsafe fn set_forward_mark(this: *mut Self, to: *mut Node, loop_num: i32) -> bool {
        let tp = (*this)
            .forward
            .offset(Node::id(to).wrapping_mul((*this).width as u32).wrapping_add((loop_num >> 5) as u32) as isize);
        let prev = *tp.add(0);
        let next = prev | (1 << (loop_num & 0x1F));
        *tp.add(0) = next;
        next != prev
    }

    /// Tf = Tf | (Ff & Tb)
    #[inline]
    pub unsafe fn propagate_forward_marks(this: *mut Self, from: *mut Node, to: *mut Node) -> bool {
        if from == to {
            return false;
        }
        let mut change = false;
        let findex = (Node::id(from) as i32).wrapping_mul((*this).width);
        let tindex = (Node::id(to) as i32).wrapping_mul((*this).width);
        let mut i: i32 = 0;
        while i < (*this).width {
            let marks = *(*this).backward.offset(tindex.wrapping_add(i) as isize)
                & *(*this).forward.offset(findex.wrapping_add(i) as isize);
            let prev = *(*this).forward.offset(tindex.wrapping_add(i) as isize);
            let next = prev | marks;
            *(*this).forward.offset(tindex.wrapping_add(i) as isize) = next;
            if !change && prev != next {
                change = true;
            }
            i += 1;
        }
        change
    }

    #[inline]
    pub unsafe fn is_in_loop(this: *mut Self, node: *mut Node, loop_num: i32) -> bool {
        let offset = (Node::id(node) as i32).wrapping_mul((*this).width).wrapping_add(loop_num >> 5);
        (*(*this).backward.offset(offset as isize)
            & *(*this).forward.offset(offset as isize)
            & (1 << (loop_num & 0x1F)))
            != 0
    }

    /// Propagate marks backward from loop headers.
    #[inline]
    pub unsafe fn propagate_backward(this: *mut Self) {
        Self::resize_backward_marks(this);
        Self::set_backward_mark(this, (*this).end, 0);
        Self::queue(this, (*this).end);
        while !DequeRecyclingZoneAllocator::<*mut Node>::empty(&raw const (*this).queue.base) {
            TickCounter::tick_and_maybe_enter_safepoint((*this).tick_counter);
            let node = *DequeRecyclingZoneAllocator::<*mut Node>::front::<64>(&raw mut (*this).queue.base);
            (*Self::info(this, node)).backwards_visited = true;
            DequeRecyclingZoneAllocator::<*mut Node>::pop_front::<64>(&raw mut (*this).queue.base);
            NodeMarker::<bool>::set(&raw mut (*this).queued, node, false);
            let mut loop_num: i32 = -1;
            // Setup loop headers first.
            if matches!(Node::opcode(node), IrOpcodeValue::Loop) {
                // found the loop node first.
                loop_num = Self::create_loop_info(this, node);
            } else if NodeProperties::is_phi(node) {
                // found a phi first.
                let merge = Node::input_at(node, Node::input_count(node).wrapping_sub(1));
                if matches!(Node::opcode(merge), IrOpcodeValue::Loop) {
                    loop_num = Self::create_loop_info(this, merge);
                }
            } else if matches!(Node::opcode(node), IrOpcodeValue::LoopExit) {
                // Intentionally ignore return value. Loop exit node marks
                // are propagated normally.
                Self::create_loop_info(this, Node::input_at(node, 1));
            } else if matches!(Node::opcode(node), IrOpcodeValue::LoopExitValue)
                || matches!(Node::opcode(node), IrOpcodeValue::LoopExitEffect)
            {
                let loop_exit = NodeProperties::get_control_input(node, 0);
                // Intentionally ignore return value. Loop exit node marks
                // are propagated normally.
                Self::create_loop_info(this, Node::input_at(loop_exit, 1));
            }
            // Propagate marks backwards from this node.
            let mut i: i32 = 0;
            while i < Node::input_count(node) {
                let input = Node::input_at(node, i);
                if Self::is_backedge(this, node, i) {
                    // Only propagate the loop mark on backedges.
                    if Self::set_backward_mark(this, input, loop_num) || !(*Self::info(this, input)).backwards_visited {
                        Self::queue(this, input);
                    }
                } else {
                    // Entry or normal edge. Propagate all marks except loop_num.
                    // TODO(manoskouk): Add test that needs backwards_visited to function
                    // correctly, probably using wasm loop unrolling when it is available.
                    if Self::propagate_backward_marks(this, node, input, loop_num)
                        || !(*Self::info(this, input)).backwards_visited
                    {
                        Self::queue(this, input);
                    }
                }
                i += 1;
            }
        }
    }

    /// Make a new loop if necessary for the given node.
    #[inline]
    pub unsafe fn create_loop_info(this: *mut Self, node: *mut Node) -> i32 {
        let mut loop_num = Self::loop_num(this, node);
        if loop_num > 0 {
            return loop_num;
        }
        (*this).loops_found = (*this).loops_found.wrapping_add(1);
        loop_num = (*this).loops_found;
        if loop_num >> 5 >= (*this).width {
            Self::resize_backward_marks(this);
        }
        // Create a new loop.
        ZoneVector::<TempLoopInfo>::push_back_move(
            &raw mut (*this).loops,
            &mut TempLoopInfo {
                header: node,
                header_list: std::ptr::null_mut::<NodeInfo>(),
                exit_list: std::ptr::null_mut::<NodeInfo>(),
                body_list: std::ptr::null_mut::<NodeInfo>(),
                loop_: std::ptr::null_mut::<LoopTreeLoop>(),
            },
        );
        LoopTree::new_loop((*this).loop_tree);
        Self::set_loop_mark_for_loop_header(this, node, loop_num);
        loop_num
    }

    #[inline]
    pub unsafe fn set_loop_mark(this: *mut Self, node: *mut Node, loop_num: i32) {
        Self::info(this, node); // create the NodeInfo
        Self::set_backward_mark(this, node, loop_num);
        *ZoneVector::<i32>::index(&raw mut (*(*this).loop_tree).node_to_loop_num, Node::id(node) as usize) = loop_num;
    }

    #[inline]
    pub unsafe fn set_loop_mark_for_loop_header(this: *mut Self, node: *mut Node, loop_num: i32) {
        Self::set_loop_mark(this, node, loop_num);
        let range = Node::uses(node);
        let mut begin = range.begin();
        let end = range.end();
        while begin.ne(end) {
            'next: {
                let use_ = begin.deref();
                if NodeProperties::is_phi(use_) {
                    Self::set_loop_mark(this, use_, loop_num);
                }
                // Do not keep the loop alive if it does not have any backedges.
                if Node::input_count(node) <= 1 {
                    break 'next;
                }
                if matches!(Node::opcode(use_), IrOpcodeValue::LoopExit) {
                    Self::set_loop_mark(this, use_, loop_num);
                    let range_2 = Node::uses(use_);
                    let mut begin_2 = range_2.begin();
                    let end_2 = range_2.end();
                    while begin_2.ne(end_2) {
                        let exit_use = begin_2.deref();
                        if matches!(Node::opcode(exit_use), IrOpcodeValue::LoopExitValue)
                            || matches!(Node::opcode(exit_use), IrOpcodeValue::LoopExitEffect)
                        {
                            Self::set_loop_mark(this, exit_use, loop_num);
                        }
                        UsesConstIterator::inc(&raw mut begin_2);
                    }
                }
            }
            UsesConstIterator::inc(&raw mut begin);
        }
    }

    #[inline]
    pub unsafe fn resize_backward_marks(this: *mut Self) {
        let new_width = (*this).width.wrapping_add(1);
        let max = Self::num_nodes(this);
        let new_backward = Zone::allocate_array::<u32>((*this).zone, new_width.wrapping_mul(max) as usize);
        rt::memset(
            new_backward as *mut rt::c_void,
            0i32,
            (new_width.wrapping_mul(max) as usize).wrapping_mul(size_of::<u32>()),
        );
        if (*this).width > 0 {
            // copy old matrix data.
            for i in 0..max {
                let np = new_backward.offset(i.wrapping_mul(new_width) as isize);
                let op = (*this).backward.offset(i.wrapping_mul((*this).width) as isize);
                let mut j: i32 = 0;
                while j < (*this).width {
                    *np.offset(j as isize) = *op.offset(j as isize);
                    j += 1;
                }
            }
        }
        (*this).width = new_width;
        (*this).backward = new_backward;
    }

    #[inline]
    pub unsafe fn resize_forward_marks(this: *mut Self) {
        let max = Self::num_nodes(this);
        (*this).forward = Zone::allocate_array::<u32>((*this).zone, (*this).width.wrapping_mul(max) as usize);
        rt::memset(
            (*this).forward as *mut rt::c_void,
            0i32,
            ((*this).width.wrapping_mul(max) as usize).wrapping_mul(size_of::<u32>()),
        );
    }

    /// Propagate marks forward from loops.
    #[inline]
    pub unsafe fn propagate_forward(this: *mut Self) {
        Self::resize_forward_marks(this);
        for li in rt::each(
            ZoneVector::<TempLoopInfo>::begin(&raw mut (*this).loops),
            ZoneVector::<TempLoopInfo>::end(&raw mut (*this).loops),
        ) {
            Self::set_forward_mark(this, (*li).header, Self::loop_num(this, (*li).header));
            Self::queue(this, (*li).header);
        }
        // Propagate forward on paths that were backward reachable from backedges.
        while !DequeRecyclingZoneAllocator::<*mut Node>::empty(&raw const (*this).queue.base) {
            TickCounter::tick_and_maybe_enter_safepoint((*this).tick_counter);
            let node = *DequeRecyclingZoneAllocator::<*mut Node>::front::<64>(&raw mut (*this).queue.base);
            DequeRecyclingZoneAllocator::<*mut Node>::pop_front::<64>(&raw mut (*this).queue.base);
            NodeMarker::<bool>::set(&raw mut (*this).queued, node, false);
            let range = Node::use_edges(node);
            let mut begin = range.begin();
            let end = range.end();
            while begin.ne(end) {
                let edge = begin.deref();
                let use_ = edge.from();
                if !Self::is_backedge(this, use_, edge.index()) {
                    if Self::propagate_forward_marks(this, node, use_) {
                        Self::queue(this, use_);
                    }
                }
                UseEdgesIterator::inc(&raw mut begin);
            }
        }
    }

    #[inline]
    pub unsafe fn is_loop_header_node(this: *mut Self, node: *mut Node) -> bool {
        matches!(Node::opcode(node), IrOpcodeValue::Loop) || NodeProperties::is_phi(node)
    }

    #[inline]
    pub unsafe fn is_backedge(this: *mut Self, use_: *mut Node, index: i32) -> bool {
        if Self::loop_num(this, use_) <= 0 {
            return false;
        }
        if NodeProperties::is_phi(use_) {
            return index != NodeProperties::first_control_index(use_) && index != ASSUMED_LOOP_ENTRY_INDEX;
        } else if matches!(Node::opcode(use_), IrOpcodeValue::Loop) {
            return index != ASSUMED_LOOP_ENTRY_INDEX;
        }
        false
    }

    #[inline]
    pub unsafe fn loop_num(this: *mut Self, node: *mut Node) -> i32 {
        *ZoneVector::<i32>::index(&raw mut (*(*this).loop_tree).node_to_loop_num, Node::id(node) as usize)
    }

    #[inline]
    pub unsafe fn info(this: *mut Self, node: *mut Node) -> *mut NodeInfo {
        let i = ZoneVector::<NodeInfo>::index(&raw mut (*this).info, Node::id(node) as usize);
        if (*i).node.is_null() {
            (*i).node = node;
        }
        i
    }

    #[inline]
    pub unsafe fn queue(this: *mut Self, node: *mut Node) {
        if !NodeMarker::<bool>::get(&raw mut (*this).queued, node) {
            DequeRecyclingZoneAllocator::<*mut Node>::push_back::<64>(&raw mut (*this).queue.base, &raw const node);
            NodeMarker::<bool>::set(&raw mut (*this).queued, node, true);
        }
    }

    #[inline]
    pub unsafe fn add_node_to_loop(this: *mut Self, node_info: *mut NodeInfo, loop_: *mut TempLoopInfo, loop_num: i32) {
        if Self::loop_num(this, (*node_info).node) == loop_num {
            if Self::is_loop_header_node(this, (*node_info).node) {
                (*node_info).next = (*loop_).header_list;
                (*loop_).header_list = node_info;
            } else {
                (*node_info).next = (*loop_).exit_list;
                (*loop_).exit_list = node_info;
            }
        } else {
            (*node_info).next = (*loop_).body_list;
            (*loop_).body_list = node_info;
        }
    }

    #[inline]
    pub unsafe fn finish_loop_tree(this: *mut Self) {
        // Degenerate cases.
        if (*this).loops_found == 0 {
            return;
        }
        if (*this).loops_found == 1 {
            Self::finish_single_loop(this);
            return;
        }
        let mut i: i32 = 1;
        while i <= (*this).loops_found {
            Self::connect_loop_tree(this, i);
            i = i.wrapping_add(1);
        }
        let mut count: usize = 0;
        // Place the node into the innermost nested loop of which it is a member.
        for ni in rt::each(
            ZoneVector::<NodeInfo>::begin(&raw mut (*this).info),
            ZoneVector::<NodeInfo>::end(&raw mut (*this).info),
        ) {
            if (*ni).node.is_null() {
                continue;
            }
            let mut innermost: *mut TempLoopInfo = std::ptr::null_mut::<TempLoopInfo>();
            let mut innermost_index: i32 = 0;
            let pos = (Node::id((*ni).node) as i32).wrapping_mul((*this).width);
            // Search the marks word by word.
            for i in 0..(*this).width {
                let marks = *(*this).backward.offset(pos.wrapping_add(i) as isize)
                    & *(*this).forward.offset(pos.wrapping_add(i) as isize);
                for j in 0..32i32 {
                    if (marks & (1 << j)) != 0 {
                        let loop_num = i.wrapping_mul(32).wrapping_add(j);
                        if loop_num == 0 {
                            continue;
                        }
                        let loop_ = ZoneVector::<TempLoopInfo>::index(
                            &raw mut (*this).loops,
                            loop_num.wrapping_sub(1) as usize,
                        );
                        if innermost.is_null() || (*(*loop_).loop_).depth > (*(*innermost).loop_).depth {
                            innermost = loop_;
                            innermost_index = loop_num;
                        }
                    }
                }
            }
            if innermost.is_null() {
                continue;
            }
            // Return statements should never be found by forward or backward walk.
            check!(
                !matches!(Node::opcode((*ni).node), IrOpcodeValue::Return),
                c"ni.node->opcode() != IrOpcode::kReturn"
            );
            Self::add_node_to_loop(this, ni, innermost, innermost_index);
            count = count.wrapping_add(1);
        }
        // Serialize the node lists for loops into the loop tree.
        ZoneVector::<*mut Node>::reserve(&raw mut (*(*this).loop_tree).loop_nodes, count);
        for loop_ in rt::values(
            ZoneVector::<*mut LoopTreeLoop>::begin(&raw mut (*(*this).loop_tree).outer_loops),
            ZoneVector::<*mut LoopTreeLoop>::end(&raw mut (*(*this).loop_tree).outer_loops),
        ) {
            Self::serialize_loop(this, loop_);
        }
    }

    /// Handle the simpler case of a single loop (no checks for nesting necessary).
    #[inline]
    pub unsafe fn finish_single_loop(this: *mut Self) {
        // Place nodes into the loop header and body.
        let li = ZoneVector::<TempLoopInfo>::index(&raw mut (*this).loops, 0);
        (*li).loop_ = ZoneVector::<LoopTreeLoop>::index(&raw mut (*(*this).loop_tree).all_loops, 0);
        LoopTree::set_parent((*this).loop_tree, std::ptr::null_mut::<LoopTreeLoop>(), (*li).loop_);
        let mut count: usize = 0;
        for ni in rt::each(
            ZoneVector::<NodeInfo>::begin(&raw mut (*this).info),
            ZoneVector::<NodeInfo>::end(&raw mut (*this).info),
        ) {
            if (*ni).node.is_null() || !Self::is_in_loop(this, (*ni).node, 1) {
                continue;
            }
            // Return statements should never be found by forward or backward walk.
            check!(
                !matches!(Node::opcode((*ni).node), IrOpcodeValue::Return),
                c"ni.node->opcode() != IrOpcode::kReturn"
            );
            Self::add_node_to_loop(this, ni, li, 1);
            count = count.wrapping_add(1);
        }
        // Serialize the node lists for the loop into the loop tree.
        ZoneVector::<*mut Node>::reserve(&raw mut (*(*this).loop_tree).loop_nodes, count);
        Self::serialize_loop(this, (*li).loop_);
    }

    /// Recursively serialize the list of header nodes and body nodes
    /// so that nested loops occupy nested intervals.
    #[inline]
    pub unsafe fn serialize_loop(this: *mut Self, loop_: *mut LoopTreeLoop) {
        let loop_num = LoopTree::loop_num((*this).loop_tree, loop_);
        let li = ZoneVector::<TempLoopInfo>::index(&raw mut (*this).loops, loop_num.wrapping_sub(1) as usize);
        // Serialize the header.
        (*loop_).header_start = ZoneVector::<*mut Node>::size(&raw const (*(*this).loop_tree).loop_nodes) as i32;
        let mut ni = (*li).header_list;
        while !ni.is_null() {
            ZoneVector::<*mut Node>::push_back(&raw mut (*(*this).loop_tree).loop_nodes, &raw const (*ni).node);
            *ZoneVector::<i32>::index(&raw mut (*(*this).loop_tree).node_to_loop_num, Node::id((*ni).node) as usize) =
                loop_num;
            ni = (*ni).next;
        }
        // Serialize the body.
        (*loop_).body_start = ZoneVector::<*mut Node>::size(&raw const (*(*this).loop_tree).loop_nodes) as i32;
        let mut ni = (*li).body_list;
        while !ni.is_null() {
            ZoneVector::<*mut Node>::push_back(&raw mut (*(*this).loop_tree).loop_nodes, &raw const (*ni).node);
            *ZoneVector::<i32>::index(&raw mut (*(*this).loop_tree).node_to_loop_num, Node::id((*ni).node) as usize) =
                loop_num;
            ni = (*ni).next;
        }
        // Serialize nested loops.
        for child in rt::values(
            ZoneVector::<*mut LoopTreeLoop>::begin(&raw mut (*loop_).children),
            ZoneVector::<*mut LoopTreeLoop>::end(&raw mut (*loop_).children),
        ) {
            Self::serialize_loop(this, child);
        }
        // Serialize the exits.
        (*loop_).exits_start = ZoneVector::<*mut Node>::size(&raw const (*(*this).loop_tree).loop_nodes) as i32;
        let mut ni = (*li).exit_list;
        while !ni.is_null() {
            ZoneVector::<*mut Node>::push_back(&raw mut (*(*this).loop_tree).loop_nodes, &raw const (*ni).node);
            *ZoneVector::<i32>::index(&raw mut (*(*this).loop_tree).node_to_loop_num, Node::id((*ni).node) as usize) =
                loop_num;
            ni = (*ni).next;
        }
        (*loop_).exits_end = ZoneVector::<*mut Node>::size(&raw const (*(*this).loop_tree).loop_nodes) as i32;
    }

    /// Connect the LoopTree loops to their parents recursively.
    #[inline]
    pub unsafe fn connect_loop_tree(this: *mut Self, loop_num: i32) -> *mut LoopTreeLoop {
        let li = ZoneVector::<TempLoopInfo>::index(&raw mut (*this).loops, loop_num.wrapping_sub(1) as usize);
        if !(*li).loop_.is_null() {
            return (*li).loop_;
        }
        let ni = Self::info(this, (*li).header);
        let mut parent: *mut LoopTreeLoop = std::ptr::null_mut::<LoopTreeLoop>();
        let mut i: i32 = 1;
        while i <= (*this).loops_found {
            'next: {
                if i == loop_num {
                    break 'next;
                }
                if Self::is_in_loop(this, (*ni).node, i) {
                    // recursively create potential parent loops first.
                    let upper = Self::connect_loop_tree(this, i);
                    if parent.is_null() || (*upper).depth > (*parent).depth {
                        parent = upper;
                    }
                }
            }
            i = i.wrapping_add(1);
        }
        (*li).loop_ = ZoneVector::<LoopTreeLoop>::index(
            &raw mut (*(*this).loop_tree).all_loops,
            loop_num.wrapping_sub(1) as usize,
        );
        LoopTree::set_parent((*this).loop_tree, parent, (*li).loop_);
        (*li).loop_
    }

    #[inline]
    pub unsafe fn print_loop(this: *mut Self, loop_: *mut LoopTreeLoop) {
        let mut i: i32 = 0;
        while i < (*loop_).depth {
            print_f(c"  ".as_ptr(), rt::va!());
            i += 1;
        }
        print_f(c"Loop depth = %d ".as_ptr(), rt::va!((*loop_).depth));
        let mut i = (*loop_).header_start;
        while i < (*loop_).body_start {
            print_f(
                c" H#%d".as_ptr(),
                rt::va!(Node::id(*ZoneVector::<*mut Node>::index(
                    &raw mut (*(*this).loop_tree).loop_nodes,
                    i as usize
                ))),
            );
            i += 1;
        }
        while i < (*loop_).exits_start {
            print_f(
                c" B#%d".as_ptr(),
                rt::va!(Node::id(*ZoneVector::<*mut Node>::index(
                    &raw mut (*(*this).loop_tree).loop_nodes,
                    i as usize
                ))),
            );
            i += 1;
        }
        while i < (*loop_).exits_end {
            print_f(
                c" E#%d".as_ptr(),
                rt::va!(Node::id(*ZoneVector::<*mut Node>::index(
                    &raw mut (*(*this).loop_tree).loop_nodes,
                    i as usize
                ))),
            );
            i += 1;
        }
        print_f(c"\n".as_ptr(), rt::va!());
        for child in rt::values(
            ZoneVector::<*mut LoopTreeLoop>::begin(&raw mut (*loop_).children),
            ZoneVector::<*mut LoopTreeLoop>::end(&raw mut (*loop_).children),
        ) {
            Self::print_loop(this, child);
        }
    }
}

impl rt::Destroy for LoopFinderImpl {
    #[inline(always)]
    unsafe fn destroy(this: *mut LoopFinderImpl) { LoopFinderImpl::destroy(this) }
}

impl LoopFinder {
    /// Build a loop tree for the entire graph.
    pub unsafe fn build_loop_tree(
        graph: *mut TFGraph,
        tick_counter: *mut TickCounter,
        zone: *mut Zone,
    ) -> *mut LoopTree {
        let loop_tree = Zone::make_loop_tree(TFGraph::zone(graph), TFGraph::node_count(graph), TFGraph::zone(graph));
        rt::object!(finder = LoopFinderImpl::construct(graph, loop_tree, tick_counter, zone));
        LoopFinderImpl::run(finder);
        if FlagValues::TRACE_TURBO_LOOP.to_bool() {
            LoopFinderImpl::print(finder);
        }
        loop_tree
    }

    /// Find all nodes in the loop headed by {loop_header} if it contains no nested
    /// loops.
    /// Assumption: *if* this loop has no nested loops, all exits from the loop are
    /// marked with loop_exit, loop_exit_effect, loop_exit_value, or End nodes.
    /// Returns {nullptr} if
    /// 1) the loop size (in graph nodes) exceeds {max_size},
    /// 2) {calls_are_large} and a function call is found in the loop, excluding
    ///    calls to a set of wasm builtins,
    /// 3) a nested loop is found in the loop.
    pub unsafe fn find_small_innermost_loop_from_header(
        loop_header: *mut Node,
        all_nodes: *mut AllNodes,
        zone: *mut Zone,
        max_size: usize,
        purpose: LoopFinderPurpose,
    ) -> *mut ZoneUnorderedSetNode {
        let visited = Zone::make_ptr_zone_unordered_set::<Node>(zone, zone, 0);
        rt::scoped!(VectorNodePtrAllocator_2, queue = VectorNodePtrAllocator_2::new());
        VectorNodePtrAllocator_2::push_back(&raw mut queue, loop_header);
        UnorderedSetNodeNodePtrZoneAllocator::insert_x(
            visited as *mut UnorderedSetNodeNodePtrZoneAllocator,
            &raw const loop_header,
        );
        let mut has_instruction_worth_peeling = false;
        while !VectorNodePtrAllocator_2::empty(&raw const queue) {
            let node = *VectorNodePtrAllocator_2::back(&raw mut queue);
            VectorNodePtrAllocator_2::pop_back(&raw mut queue);
            if matches!(Node::opcode(node), IrOpcodeValue::End) {
                // We reached the end of the graph. The end node is not part of the loop.
                UnorderedSetNodeNodePtrZoneAllocator::erase_k(
                    visited as *mut UnorderedSetNodeNodePtrZoneAllocator,
                    &raw const node,
                );
                continue;
            }
            if UnorderedSetNodeNodePtrZoneAllocator::size(visited as *const UnorderedSetNodeNodePtrZoneAllocator)
                > max_size
            {
                return std::ptr::null_mut::<ZoneUnorderedSetNode>();
            }
            let on = Node::opcode(node);
            match on {
                IrOpcodeValue::Loop => {
                    // Found nested loop.
                    if node != loop_header {
                        return std::ptr::null_mut::<ZoneUnorderedSetNode>();
                    }
                    enqueue_uses!(range, begin, end, use_, &raw const use_, use_, node, visited, queue);
                }
                IrOpcodeValue::LoopExit => {
                    // Found nested loop.
                    if Node::input_at(node, 1) != loop_header {
                        return std::ptr::null_mut::<ZoneUnorderedSetNode>();
                    }
                    // LoopExitValue/Effect uses are inside the loop. The rest are not.
                    let range = Node::uses(node);
                    let mut begin = range.begin();
                    let end = range.end();
                    while begin.ne(end) {
                        let use_ = begin.deref();
                        if (matches!(Node::opcode(use_), IrOpcodeValue::LoopExitEffect)
                            || matches!(Node::opcode(use_), IrOpcodeValue::LoopExitValue))
                            && UnorderedSetNodeNodePtrZoneAllocator::count(
                                visited as *const UnorderedSetNodeNodePtrZoneAllocator,
                                &raw const use_,
                            ) == 0
                        {
                            UnorderedSetNodeNodePtrZoneAllocator::insert_x(
                                visited as *mut UnorderedSetNodeNodePtrZoneAllocator,
                                &raw const use_,
                            );
                            VectorNodePtrAllocator_2::push_back(&raw mut queue, use_);
                        }
                        UsesConstIterator::inc(&raw mut begin);
                    }
                }
                IrOpcodeValue::LoopExitEffect | IrOpcodeValue::LoopExitValue => {
                    if Node::input_at(NodeProperties::get_control_input(node, 0), 1) != loop_header {
                        // Found nested loop.
                        return std::ptr::null_mut::<ZoneUnorderedSetNode>();
                    }
                }
                // If unrolling, call nodes are considered to have unbounded size,
                // i.e. >max_size, with the exception of certain wasm builtins.
                IrOpcodeValue::TailCall | IrOpcodeValue::JSWasmCall | IrOpcodeValue::JSCall => {
                    if matches!(purpose, LoopFinderPurpose::LoopUnrolling) {
                        return std::ptr::null_mut::<ZoneUnorderedSetNode>();
                    }
                    enqueue_uses!(range, begin, end, use_, &raw const use_, use_, node, visited, queue);
                }
                IrOpcodeValue::Call => 'switch: {
                    if matches!(purpose, LoopFinderPurpose::LoopPeeling) {
                        enqueue_uses!(range, begin, end, use_, &raw const use_, use_, node, visited, queue);
                        break 'switch;
                    }
                    let callee = Node::input_at(node, 0);
                    if !matches!(Node::opcode(callee), IrOpcodeValue::RelocatableInt32Constant)
                        && !matches!(Node::opcode(callee), IrOpcodeValue::RelocatableInt64Constant)
                    {
                        return std::ptr::null_mut::<ZoneUnorderedSetNode>();
                    }
                    let builtin = (*op_parameter::<
                        RelocatablePtrConstantInfo,
                        OpEqualTo<RelocatablePtrConstantInfo>,
                        OpHash<RelocatablePtrConstantInfo>,
                    >(Node::op(callee)))
                    .value() as Builtin;
                    if count::<*const Builtin, *const Builtin>(
                        begin_const::<Builtin, 14>(UNROLLABLE_BUILTINS.p()),
                        end_const::<Builtin, 14>(UNROLLABLE_BUILTINS.p()),
                        &raw const builtin,
                    ) == 0
                    {
                        return std::ptr::null_mut::<ZoneUnorderedSetNode>();
                    }
                    enqueue_uses!(range, begin, end, use_, &raw const use_, use_, node, visited, queue);
                }
                IrOpcodeValue::WasmStructGet => {
                    // When a chained load occurs in the loop, assume that peeling might
                    // help.
                    let object = Node::input_at(node, 0);
                    if matches!(Node::opcode(object), IrOpcodeValue::WasmStructGet)
                        && ne_hash_const_iterator::<*mut Node, *mut Node>(
                            UnorderedSetNodeNodePtrZoneAllocator::find(
                                visited as *mut UnorderedSetNodeNodePtrZoneAllocator,
                                &raw const object,
                            ),
                            UnorderedSetNodeNodePtrZoneAllocator::end(
                                visited as *mut UnorderedSetNodeNodePtrZoneAllocator,
                            ),
                        )
                    {
                        has_instruction_worth_peeling = true;
                    }
                    enqueue_uses!(range, begin, end, use_, &raw const use_, use_, node, visited, queue);
                }
                // Rationale for array.get: loops that contain an array.get also
                // contain a bounds check, which needs to load the array's length,
                // which benefits from load elimination after peeling.
                _ => {
                    if matches!(on, IrOpcodeValue::WasmArrayGet | IrOpcodeValue::StringPrepareForGetCodeunit) {
                        // Rationale for PrepareForGetCodeunit: this internal operation is
                        // specifically designed for being hoisted out of loops.
                        has_instruction_worth_peeling = true;
                    }
                    enqueue_uses!(range, begin, end, use_, &raw const use_, use_, node, visited, queue);
                }
            }
        }
        // Check that there is no floating control other than direct nodes to start().
        // We do this by checking that all non-start control inputs of loop nodes are
        // also in the loop.
        // TODO(manoskouk): This is a safety check. Consider making it DEBUG-only when
        // we are confident there is no incompatible floating control generated in
        // wasm.
        let mut begin =
            UnorderedSetNodeNodePtrZoneAllocator::begin(visited as *mut UnorderedSetNodeNodePtrZoneAllocator);
        let end = UnorderedSetNodeNodePtrZoneAllocator::end(visited as *mut UnorderedSetNodeNodePtrZoneAllocator);
        while ne_hash_const_iterator::<*mut Node, *mut Node>(begin, end) {
            'next: {
                let node = *begin.deref();
                // The loop header is allowed to point outside the loop.
                if node == loop_header {
                    break 'next;
                }
                if !AllNodes::is_live(all_nodes, node) {
                    break 'next;
                }
                let range = Node::input_edges(node);
                let mut begin_2 = InputEdges::begin(&raw const range);
                let end_2 = InputEdges::end(&raw const range);
                while begin_2.ne(end_2) {
                    let edge = begin_2.deref();
                    let input = edge.to();
                    if NodeProperties::is_control_edge(edge)
                        && UnorderedSetNodeNodePtrZoneAllocator::count(
                            visited as *const UnorderedSetNodeNodePtrZoneAllocator,
                            &raw const input,
                        ) == 0
                        && !matches!(Node::opcode(input), IrOpcodeValue::Start)
                    {
                        v8_fatal(c"Floating control detected in wasm turbofan graph: Node #%d:%s is inside loop headed by #%d, but its control dependency #%d:%s is outside".as_ptr(), rt::va!(Node::id(node), Operator::mnemonic(Node::op(node)), Node::id(loop_header), Node::id(input), Operator::mnemonic(Node::op(input))));
                    }
                    InputEdgesIterator::inc(&raw mut begin_2);
                }
            }
            HashConstIteratorNodePtrHashNodePtr::inc(&raw mut begin);
        }
        // Only peel functions containing instructions for which loop peeling is known
        // to be useful. TODO(14034): Add more instructions to get more benefits out
        // of loop peeling.
        if matches!(purpose, LoopFinderPurpose::LoopPeeling) && !has_instruction_worth_peeling {
            return std::ptr::null_mut::<ZoneUnorderedSetNode>();
        }
        visited
    }
}

pub static UNROLLABLE_BUILTINS: rt::Const<[Builtin; 14]> = rt::Const::new([
    builtin::WasmStackGuard,
    builtin::WasmTableGet,
    builtin::WasmTableSet,
    builtin::WasmTableGetFuncRef,
    builtin::WasmTableSetFuncRef,
    builtin::WasmTableGrow,
    builtin::WasmI32AtomicWait,
    builtin::WasmI64AtomicWait,
    builtin::WasmAllocateFixedArray,
    builtin::WasmThrow,
    builtin::WasmRethrow,
    builtin::WasmRethrowExplicitContext,
    builtin::WasmRefFunc,
    builtin::WasmStringViewWtf16GetCodeUnit,
]);

macro_rules! enqueue_uses {
    ($range:ident, $begin:ident, $end:ident, $use:ident, $use_name:expr, $use_name_2:expr, $node:expr, $visited:expr, $queue:expr) => {
        let $range = crate::src::compiler::node::Node::uses($node);
        let mut $begin = $range.begin();
        let $end = $range.end();
        while $begin.ne($end) {
            let $use = $begin.deref();
            if crate::lib::unordered_set::UnorderedSetNodeNodePtrZoneAllocator::count(
                $visited as *const crate::lib::unordered_set::UnorderedSetNodeNodePtrZoneAllocator,
                $use_name,
            ) == 0
            {
                crate::lib::unordered_set::UnorderedSetNodeNodePtrZoneAllocator::insert_x(
                    $visited as *mut crate::lib::unordered_set::UnorderedSetNodeNodePtrZoneAllocator,
                    $use_name,
                );
                crate::lib::vector::VectorNodePtrAllocator_2::push_back(&raw mut $queue, $use_name_2);
            }
            crate::src::compiler::node::UsesConstIterator::inc(&raw mut $begin);
        }
    };
}
pub(crate) use enqueue_uses;

impl LoopFinder {
    pub unsafe fn has_marked_exits(loop_tree: *mut LoopTree, loop_: *const LoopTreeLoop) -> bool {
        // Look for returns and if projections that are outside the loop but whose
        // control input is inside the loop.
        let loop_node = LoopTree::get_loop_control(loop_tree, loop_);
        let range = LoopTree::loop_nodes(loop_tree, loop_);
        for node in rt::values(range.begin(), range.end()) {
            let range_2 = Node::uses(node);
            let mut begin = range_2.begin();
            let end = range_2.end();
            while begin.ne(end) {
                let use_ = begin.deref();
                if !LoopTree::contains(loop_tree, loop_, use_) {
                    let unmarked_exit: bool = match Node::opcode(node) {
                        IrOpcodeValue::LoopExit => Node::input_at(node, 1) != loop_node,
                        IrOpcodeValue::LoopExitValue | IrOpcodeValue::LoopExitEffect => {
                            Node::input_at(Node::input_at(node, 1), 1) != loop_node
                        }
                        _ => !matches!(Node::opcode(use_), IrOpcodeValue::Terminate),
                    };
                    if unmarked_exit {
                        if FlagValues::TRACE_TURBO_LOOP.to_bool() {
                            print_f(c"Cannot peel loop %i. Loop exit without explicit mark: Node %i (%s) is inside loop, but its use %i (%s) is outside.\n".as_ptr(), rt::va!(Node::id(loop_node), Node::id(node), Operator::mnemonic(Node::op(node)), Node::id(use_), Operator::mnemonic(Node::op(use_))));
                        }
                        return false;
                    }
                }
                UsesConstIterator::inc(&raw mut begin);
            }
        }
        true
    }
}

impl LoopTree {
    /// Return the header control node for a loop.
    pub unsafe fn header_node(this: *mut Self, loop_: *const LoopTreeLoop) -> *mut Node {
        let first = *Self::header_nodes(this, loop_).begin();
        if matches!(Node::opcode(first), IrOpcodeValue::Loop) {
            return first;
        }
        let header = NodeProperties::get_control_input(first, 0);
        header
    }
}

impl NodeCopier {
    /// Returns the mapping of {node} in the {copy_index}'th copy, or {node} itself
    /// if it is not present in the mapping. The copies are 0-indexed.
    pub unsafe fn map_with_copy_index(this: *mut Self, node: *mut Node, copy_index: u32) -> *mut Node {
        if NodeMarker::<usize>::get(&raw mut (*this).node_map, node) == 0 {
            return node;
        }
        *ZoneVector::<*mut Node>::at(
            (*this).copies,
            NodeMarker::<usize>::get(&raw mut (*this).node_map, node).wrapping_add(copy_index as usize),
        )
    }

    /// Insert a new mapping from {original} to {new_copies} into the copier.
    pub unsafe fn insert(this: *mut Self, original: *mut Node, new_copies: *const ZoneVector<*mut Node>) {
        NodeMarker::<usize>::set(
            &raw mut (*this).node_map,
            original,
            ZoneVector::<*mut Node>::size((*this).copies).wrapping_add(1),
        );
        ZoneVector::<*mut Node>::push_back((*this).copies, &raw const original);
        ZoneVector::<*mut Node>::insert_ptr(
            (*this).copies,
            ZoneVector::<*mut Node>::end((*this).copies),
            ZoneVector::<*mut Node>::begin_const(new_copies),
            ZoneVector::<*mut Node>::end_const(new_copies),
        );
    }

    /// Helper version of {Insert} for one copy.
    pub unsafe fn insert_node(this: *mut Self, original: *mut Node, copy: *mut Node) {
        NodeMarker::<usize>::set(
            &raw mut (*this).node_map,
            original,
            ZoneVector::<*mut Node>::size((*this).copies).wrapping_add(1),
        );
        ZoneVector::<*mut Node>::push_back((*this).copies, &raw const original);
        ZoneVector::<*mut Node>::push_back((*this).copies, &raw const copy);
    }
}
