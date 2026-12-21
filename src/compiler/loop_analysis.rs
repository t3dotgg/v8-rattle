// Copyright 2014 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/loop-analysis.cc, src/compiler/loop-analysis.h

use crate::builtin_definitions::builtin;
use crate::lib::iterator;
use crate::lib::algorithm::count;
use crate::lib::deque::DequeRecyclingZoneAllocator;
use crate::lib::hash_table::{__hash_const_iterator, __hash_node, ne_hash_const_iterator};
use crate::lib::memory::allocator;
use crate::lib::unordered_set::UnorderedSetNodeZoneAllocator;
use crate::lib::vector::vector;
use crate::src::base::iterator::iterator_range;
use crate::src::base::logging::{check, unreachable, v8_fatal};
use crate::src::builtins::builtins::Builtin;
use crate::src::codegen::tick_counter::TickCounter;
use crate::src::compiler::all_nodes::AllNodes;
use crate::src::compiler::common_operator::RelocatablePtrConstantInfo;
use crate::src::compiler::compiler_source_position_table::{SourcePositionTable, SourcePositionTableScope};
use crate::src::compiler::node::Node;
use crate::src::compiler::node_marker::NodeMarker;
use crate::src::compiler::node_origin_table::{NodeOriginTable, NodeOriginTableScope};
use crate::src::compiler::node_properties::NodeProperties;
use crate::src::compiler::opcodes::IrOpcodeValue;
use crate::src::compiler::operator::{OpEqualTo, OpHash, op_parameter};
use crate::src::compiler::turbofan_graph::TFGraph;
use crate::src::flags::flags::FlagValues;
use crate::src::utils::utils::printf;
use crate::src::zone::zone::Zone;
use crate::src::zone::zone_containers::{IntVector, NodeDeque, NodeVector, ZoneUnorderedSetNode, ZoneVector};
use rt::{Place as _, Ptr, Text as _};
#[cfg(feature = "dchecks")]
use crate::{src::compiler::opcodes::IrOpcode};

/// TODO(titzer): don't assume entry edges have a particular index.
/// assume loops are entered here.
pub const ASSUMED_LOOP_ENTRY_INDEX: i32 = 0;

/// Represents a tree of loops in a graph.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoopTree {
    pub zone: Ptr<Zone>,
    pub outer_loops: ZoneVector<Ptr<LoopTreeLoop>>,
    pub all_loops: ZoneVector<LoopTreeLoop>,
    pub node_to_loop_num: IntVector,
    pub loop_nodes: NodeVector,
}

/// Represents a loop in the tree of loops, including the header nodes,
/// the body, and any nested loops.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoopTreeLoop {
    pub parent: Ptr<LoopTreeLoop>,
    pub depth: i32,
    pub children: ZoneVector<Ptr<LoopTreeLoop>>,
    pub header_start: i32,
    pub body_start: i32,
    pub exits_start: i32,
    pub exits_end: i32,
}

impl LoopTreeLoop {
    #[inline]
    pub unsafe fn parent(&self) -> Ptr<Self> { self.parent }

    #[inline]
    pub unsafe fn children(&self) -> Ptr<ZoneVector<Ptr<Self>>> { self.children.p() }

    #[inline]
    pub unsafe fn header_size(&self) -> u32 { self.body_start.wrapping_sub(self.header_start) as u32 }

    #[inline]
    pub unsafe fn body_size(&self) -> u32 { self.exits_start.wrapping_sub(self.body_start) as u32 }

    #[inline]
    pub unsafe fn total_size(&self) -> u32 { self.exits_end.wrapping_sub(self.header_start) as u32 }

    #[inline]
    pub unsafe fn depth(&self) -> u32 { self.depth as u32 }

    #[inline]
    pub unsafe fn new(zone: Ptr<Zone>) -> Self {
        Self {
            parent: Ptr::null(),
            depth: 0,
            children: ZoneVector::new(zone),
            header_start: -1,
            body_start: -1,
            exits_start: -1,
            exits_end: -1,
        }
    }
}

impl LoopTree {
    #[inline]
    pub unsafe fn construct(&self, num_nodes: usize, zone: Ptr<Zone>) {
        self.m().zone = zone;
        self.m().outer_loops = ZoneVector::<Ptr<LoopTreeLoop>>::new(zone);
        self.m().all_loops = ZoneVector::<LoopTreeLoop>::new(zone);
        self.m().node_to_loop_num = IntVector::with_size_and_def(num_nodes as i32 as usize, -1, zone);
        self.m().loop_nodes = NodeVector::new(zone);
    }
}

impl LoopTreeLoop {
    #[inline]
    pub unsafe fn construct_move(&self, other: Ptr<Self>) {
        self.m().parent = other.parent;
        self.m().depth = other.depth;
        self.children.construct_move(other.children.p());
        self.m().header_start = other.header_start;
        self.m().body_start = other.body_start;
        self.m().exits_start = other.exits_start;
        self.m().exits_end = other.exits_end;
    }
}

impl LoopTree {
    /// Return the innermost nested loop, if any, that contains {node}.
    #[inline]
    pub unsafe fn containing_loop(&self, node: Ptr<Node>) -> Ptr<LoopTreeLoop> {
        if node.id() as usize >= self.node_to_loop_num.size() {
            return Ptr::null();
        }
        let num = *self.node_to_loop_num.index_mut(node.id() as usize);
        if num > 0 { self.all_loops.index_mut((num - 1) as usize) } else { Ptr::null() }
    }

    /// Check if the {loop} contains the {node}, either directly or by containing
    /// a nested loop that contains {node}.
    #[inline]
    pub unsafe fn contains(&self, loop_: Ptr<LoopTreeLoop>, node: Ptr<Node>) -> bool {
        let mut c = self.containing_loop(node);
        while !c.is_null() {
            if c == loop_ {
                return true;
            }
            c = c.parent;
        }
        false
    }

    /// Return the list of outer loops.
    #[inline]
    pub unsafe fn outer_loops(&self) -> Ptr<ZoneVector<Ptr<LoopTreeLoop>>> { self.outer_loops.p() }

    /// Return the unique loop number for a given loop. Loop numbers start at {1}.
    #[inline]
    pub unsafe fn loop_num(&self, loop_: Ptr<LoopTreeLoop>) -> i32 {
        1i32.wrapping_add(rt::ptr_diff(loop_, self.all_loops.index(0)) as i32)
    }

    /// Return a range which can iterate over the header nodes of {loop}.
    #[inline]
    pub unsafe fn header_nodes(&self, loop_: Ptr<LoopTreeLoop>) -> iterator_range<Ptr<Ptr<Node>>> {
        iterator_range::with_begin(
            self.loop_nodes.index_mut(0).offset(loop_.header_start as isize),
            self.loop_nodes.index_mut(0).offset(loop_.body_start as isize),
        )
    }

    /// Return a range which can iterate over the body nodes of {loop}.
    #[inline]
    pub unsafe fn body_nodes(&self, loop_: Ptr<LoopTreeLoop>) -> iterator_range<Ptr<Ptr<Node>>> {
        iterator_range::with_begin(
            self.loop_nodes.index_mut(0).offset(loop_.body_start as isize),
            self.loop_nodes.index_mut(0).offset(loop_.exits_start as isize),
        )
    }

    /// Return a range which can iterate over the body nodes of {loop}.
    #[inline]
    pub unsafe fn exit_nodes(&self, loop_: Ptr<LoopTreeLoop>) -> iterator_range<Ptr<Ptr<Node>>> {
        iterator_range::with_begin(
            self.loop_nodes.index_mut(0).offset(loop_.exits_start as isize),
            self.loop_nodes.index_mut(0).offset(loop_.exits_end as isize),
        )
    }

    /// Return a range which can iterate over the nodes of {loop}.
    #[inline]
    pub unsafe fn loop_nodes(&self, loop_: Ptr<LoopTreeLoop>) -> iterator_range<Ptr<Ptr<Node>>> {
        iterator_range::with_begin(
            self.loop_nodes.index_mut(0).offset(loop_.header_start as isize),
            self.loop_nodes.index_mut(0).offset(loop_.exits_end as isize),
        )
    }

    /// Return the node that represents the control, i.e. the loop node itself.
    #[inline]
    pub unsafe fn get_loop_control(&self, loop_: Ptr<LoopTreeLoop>) -> Ptr<Node> {
        // TODO(turbofan): make the loop control node always first?
        let range = self.header_nodes(loop_);
        for node in rt::values(range.begin_2(), range.end_2()) {
            if matches!(node.opcode(), IrOpcodeValue::Loop) {
                return node;
            }
        }
        unreachable!()
    }

    #[inline]
    pub unsafe fn new_loop(&self) -> Ptr<LoopTreeLoop> {
        self.all_loops.push_back_loop_tree_loop(Ptr::to(&mut LoopTreeLoop::new(self.zone)));
        let result = self.all_loops.back_mut();
        result
    }

    #[inline]
    pub unsafe fn set_parent(&self, parent: Ptr<LoopTreeLoop>, child: Ptr<LoopTreeLoop>) {
        if !parent.is_null() {
            parent.children.push_back_copy(child.p());
            child.m().parent = parent;
            child.m().depth = parent.depth.wrapping_add(1);
        } else {
            self.outer_loops.push_back_copy(child.p());
        }
    }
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
    pub copies: Ptr<NodeVector>,
    /// How many copies of the nodes should be generated.
    pub copy_count: u32,
}

impl NodeCopier {
    /// {max}: The maximum number of nodes that this copier will track, including
    ///        the original nodes and all copies.
    /// {p}: A vector that holds the original nodes and all copies.
    /// {copy_count}: How many times the nodes should be copied.
    #[inline]
    pub unsafe fn construct(&self, graph: Ptr<TFGraph>, max: u32, p: Ptr<NodeVector>, copy_count: u32) {
        self.node_map.construct(graph, max);
        self.m().copies = p;
        self.m().copy_count = copy_count;
        rt::dcheck!(copy_count > 0);
    }

    /// Helper version of {map} for one copy.
    #[inline(always)]
    pub unsafe fn map(&self, node: Ptr<Node>) -> Ptr<Node> { self.map_with_copy_index(node, 0) }

    #[inline]
    pub unsafe fn copy_nodes_hash_node(
        &self,
        graph: Ptr<TFGraph>,
        tmp_zone_: Ptr<Zone>,
        dead: Ptr<Node>,
        nodes: iterator_range<__hash_const_iterator<Ptr<__hash_node<Ptr<Node>, Ptr<Node>>>>>,
        source_positions: Ptr<SourcePositionTable>,
        node_origins: Ptr<NodeOriginTable>,
    ) {
        // Copy all the nodes first.
        let begin = nodes.begin_2();
        let end = nodes.end_2();
        while ne_hash_const_iterator(begin, end) {
            {
                let original = *begin.deref();
                let _position = rt::scoped(SourcePositionTableScope::new(
                    source_positions,
                    source_positions.get_source_position(original),
                ));
                let _origin_scope = rt::scoped(NodeOriginTableScope::new(node_origins, c"copy nodes".p(), original));
                self.node_map.set(original, self.copies.size().wrapping_add(1));
                self.copies.push_back_copy(original.p());
                for _ in 0..self.copy_count {
                    let copy = graph.clone_node(original);
                    self.copies.push_back_copy(copy.p());
                }
            }
            begin.inc();
        }
        // Fix inputs of the copies.
        let begin_2 = nodes.begin_2();
        let end_2 = nodes.end_2();
        while ne_hash_const_iterator(begin_2, end_2) {
            let original = *begin_2.deref();
            for copy_index in 0..self.copy_count {
                let copy = self.map_with_copy_index(original, copy_index);
                let mut i: i32 = 0;
                while i < copy.input_count() {
                    copy.replace_input(i, self.map_with_copy_index(original.input_at(i), copy_index));
                    i += 1;
                }
            }
            begin_2.inc();
        }
    }

    #[inline]
    pub unsafe fn copy_nodes_ptr(
        &self,
        graph: Ptr<TFGraph>,
        tmp_zone_: Ptr<Zone>,
        dead: Ptr<Node>,
        nodes: iterator_range<Ptr<Ptr<Node>>>,
        source_positions: Ptr<SourcePositionTable>,
        node_origins: Ptr<NodeOriginTable>,
    ) {
        // Copy all the nodes first.
        for original in rt::values(nodes.begin_2(), nodes.end_2()) {
            let _position = rt::scoped(SourcePositionTableScope::new(
                source_positions,
                source_positions.get_source_position(original),
            ));
            let _origin_scope = rt::scoped(NodeOriginTableScope::new(node_origins, c"copy nodes".p(), original));
            self.node_map.set(original, self.copies.size().wrapping_add(1));
            self.copies.push_back_copy(original.p());
            for _ in 0..self.copy_count {
                let copy = graph.clone_node(original);
                self.copies.push_back_copy(copy.p());
            }
        }
        // Fix inputs of the copies.
        for original in rt::values(nodes.begin_2(), nodes.end_2()) {
            for copy_index in 0..self.copy_count {
                let copy = self.map_with_copy_index(original, copy_index);
                let mut i: i32 = 0;
                while i < copy.input_count() {
                    copy.replace_input(i, self.map_with_copy_index(original.input_at(i), copy_index));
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
    pub node: Ptr<Node>,
    /// link in chaining loop members
    pub next: Ptr<NodeInfo>,
    pub backwards_visited: bool,
}

/// Temporary loop info needed during traversal and building the loop tree.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TempLoopInfo {
    pub header: Ptr<Node>,
    pub header_list: Ptr<NodeInfo>,
    pub exit_list: Ptr<NodeInfo>,
    pub body_list: Ptr<NodeInfo>,
    pub loop_: Ptr<LoopTreeLoop>,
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
    pub zone: Ptr<Zone>,
    pub end: Ptr<Node>,
    pub queue: NodeDeque,
    pub queued: NodeMarker<bool>,
    pub info: ZoneVector<NodeInfo>,
    pub loops: ZoneVector<TempLoopInfo>,
    pub loop_num: IntVector,
    pub loop_tree: Ptr<LoopTree>,
    pub loops_found: i32,
    pub width: i32,
    pub backward: Ptr<u32>,
    pub forward: Ptr<u32>,
    pub tick_counter: Ptr<TickCounter>,
}

impl LoopFinderImpl {
    #[inline]
    pub unsafe fn destroy(&self) { self.queue.destroy::<64, 64>(); }

    #[inline]
    pub unsafe fn construct(
        &self,
        graph: Ptr<TFGraph>,
        loop_tree: Ptr<LoopTree>,
        tick_counter: Ptr<TickCounter>,
        zone: Ptr<Zone>,
    ) {
        self.m().zone = zone;
        self.m().end = graph.end();
        self.m().queue = NodeDeque::new(zone);
        self.queued.construct(graph, 2);
        self.m().info = ZoneVector::with_size_and_def(
            graph.node_count(),
            NodeInfo { node: Ptr::null(), next: Ptr::null(), backwards_visited: false },
            zone,
        );
        self.m().loops = ZoneVector::<TempLoopInfo>::new(zone);
        self.m().loop_num = IntVector::with_size_and_def(graph.node_count(), -1, zone);
        self.m().loop_tree = loop_tree;
        self.m().loops_found = 0;
        self.m().width = 0;
        self.m().backward = Ptr::null();
        self.m().forward = Ptr::null();
        self.m().tick_counter = tick_counter;
    }

    #[inline]
    pub unsafe fn run(&self) {
        self.propagate_backward();
        self.propagate_forward();
        self.finish_loop_tree();
    }

    #[inline]
    pub unsafe fn print(&self) {
        // Print out the results.
        for ni in rt::each(self.info.begin_mut(), self.info.end_mut()) {
            if ni.node.is_null() {
                continue;
            }
            let mut i: i32 = 1;
            while i <= self.loops_found {
                let index = (ni.node.id() as i32).wrapping_mul(self.width).wrapping_add(i >> 5);
                let marked_forward = (*self.forward.offset(index as isize) & (1 << (i & 0x1F))) != 0;
                let marked_backward = (*self.backward.offset(index as isize) & (1 << (i & 0x1F))) != 0;
                if marked_forward && marked_backward {
                    printf(c"X".p(), rt::va!());
                } else if marked_forward {
                    printf(c">".p(), rt::va!());
                } else if marked_backward {
                    printf(c"<".p(), rt::va!());
                } else {
                    printf(c" ".p(), rt::va!());
                }
                i = i.wrapping_add(1);
            }
            printf(c" #%d:%s\n".p(), rt::va!(ni.node.id(), ni.node.op().mnemonic()));
        }
        let mut i: i32 = 0;
        for li in rt::each(self.loops.begin_mut(), self.loops.end_mut()) {
            printf(c"Loop %d headed at #%d\n".p(), rt::va!(i, li.header.id()));
            i = i.wrapping_add(1);
        }
        for loop_ in rt::values(self.loop_tree.outer_loops.begin_mut(), self.loop_tree.outer_loops.end_mut()) {
            self.print_loop(loop_);
        }
    }

    #[inline]
    pub unsafe fn num_nodes(&self) -> i32 { self.loop_tree.node_to_loop_num.size() as i32 }

    /// Tb = Tb | (Fb - loop_filter)
    #[inline]
    pub unsafe fn propagate_backward_marks(&self, from: Ptr<Node>, to: Ptr<Node>, loop_filter: i32) -> bool {
        if from == to {
            return false;
        }
        let fp = self.backward.offset(from.id().wrapping_mul(self.width as u32) as isize);
        let tp = self.backward.offset(to.id().wrapping_mul(self.width as u32) as isize);
        let mut change = false;
        let mut i: i32 = 0;
        while i < self.width {
            let mask: u32 = if i == loop_filter >> 5 { !(1 << (loop_filter & 0x1F)) } else { 0xFFFFFFFF };
            let prev = *tp.offset(i as isize);
            let next = prev | (*fp.offset(i as isize) & mask);
            *tp.offset(i as isize).m() = next;
            if !change && prev != next {
                change = true;
            }
            i += 1;
        }
        change
    }

    /// Tb = Tb | B
    #[inline]
    pub unsafe fn set_backward_mark(&self, to: Ptr<Node>, loop_num: i32) -> bool {
        let tp =
            self.backward.offset(to.id().wrapping_mul(self.width as u32).wrapping_add((loop_num >> 5) as u32) as isize);
        let prev = *tp.add(0);
        let next = prev | (1 << (loop_num & 0x1F));
        *tp.add(0).m() = next;
        next != prev
    }

    /// Tf = Tf | B
    #[inline]
    pub unsafe fn set_forward_mark(&self, to: Ptr<Node>, loop_num: i32) -> bool {
        let tp =
            self.forward.offset(to.id().wrapping_mul(self.width as u32).wrapping_add((loop_num >> 5) as u32) as isize);
        let prev = *tp.add(0);
        let next = prev | (1 << (loop_num & 0x1F));
        *tp.add(0).m() = next;
        next != prev
    }

    /// Tf = Tf | (Ff & Tb)
    #[inline]
    pub unsafe fn propagate_forward_marks(&self, from: Ptr<Node>, to: Ptr<Node>) -> bool {
        if from == to {
            return false;
        }
        let mut change = false;
        let findex = (from.id() as i32).wrapping_mul(self.width);
        let tindex = (to.id() as i32).wrapping_mul(self.width);
        let mut i: i32 = 0;
        while i < self.width {
            let marks = *self.backward.offset(tindex.wrapping_add(i) as isize)
                & *self.forward.offset(findex.wrapping_add(i) as isize);
            let prev = *self.forward.offset(tindex.wrapping_add(i) as isize);
            let next = prev | marks;
            *self.forward.offset(tindex.wrapping_add(i) as isize).m() = next;
            if !change && prev != next {
                change = true;
            }
            i += 1;
        }
        change
    }

    #[inline]
    pub unsafe fn is_in_loop(&self, node: Ptr<Node>, loop_num: i32) -> bool {
        let offset = (node.id() as i32).wrapping_mul(self.width).wrapping_add(loop_num >> 5);
        (*self.backward.offset(offset as isize) & *self.forward.offset(offset as isize) & (1 << (loop_num & 0x1F))) != 0
    }

    /// Propagate marks backward from loop headers.
    #[inline]
    pub unsafe fn propagate_backward(&self) {
        self.resize_backward_marks();
        self.set_backward_mark(self.end, 0);
        self.queue(self.end);
        while !DequeRecyclingZoneAllocator::<Ptr<Node>>::empty(&self.queue) {
            self.tick_counter.tick_and_maybe_enter_safepoint();
            let node = *DequeRecyclingZoneAllocator::<Ptr<Node>>::front::<64>(&self.queue);
            self.info(node).m().backwards_visited = true;
            DequeRecyclingZoneAllocator::<Ptr<Node>>::pop_front::<64>(&self.queue);
            self.queued.set(node, false);
            let mut loop_num: i32 = -1;
            // Setup loop headers first.
            if matches!(node.opcode(), IrOpcodeValue::Loop) {
                // found the loop node first.
                loop_num = self.create_loop_info(node);
            } else if NodeProperties::is_phi(node) {
                // found a phi first.
                let merge = node.input_at(node.input_count().wrapping_sub(1));
                if matches!(merge.opcode(), IrOpcodeValue::Loop) {
                    loop_num = self.create_loop_info(merge);
                }
            } else if matches!(node.opcode(), IrOpcodeValue::LoopExit) {
                // Intentionally ignore return value. Loop exit node marks
                // are propagated normally.
                self.create_loop_info(node.input_at(1));
            } else if matches!(node.opcode(), IrOpcodeValue::LoopExitValue)
                || matches!(node.opcode(), IrOpcodeValue::LoopExitEffect)
            {
                let loop_exit = NodeProperties::get_control_input(node, 0);
                // Intentionally ignore return value. Loop exit node marks
                // are propagated normally.
                self.create_loop_info(loop_exit.input_at(1));
            }
            // Propagate marks backwards from this node.
            let mut i: i32 = 0;
            while i < node.input_count() {
                let input = node.input_at(i);
                if self.is_backedge(node, i) {
                    // Only propagate the loop mark on backedges.
                    if self.set_backward_mark(input, loop_num) || !self.info(input).backwards_visited {
                        self.queue(input);
                    }
                } else {
                    // Entry or normal edge. Propagate all marks except loop_num.
                    // TODO(manoskouk): Add test that needs backwards_visited to function
                    // correctly, probably using wasm loop unrolling when it is available.
                    if self.propagate_backward_marks(node, input, loop_num) || !self.info(input).backwards_visited {
                        self.queue(input);
                    }
                }
                i += 1;
            }
        }
    }

    /// Make a new loop if necessary for the given node.
    #[inline]
    pub unsafe fn create_loop_info(&self, node: Ptr<Node>) -> i32 {
        rt::dcheck!(matches!(node.opcode(), IrOpcodeValue::Loop));
        let mut loop_num = self.loop_num(node);
        if loop_num > 0 {
            return loop_num;
        }
        self.m().loops_found = self.loops_found.wrapping_add(1);
        loop_num = self.loops_found;
        if loop_num >> 5 >= self.width {
            self.resize_backward_marks();
        }
        // Create a new loop.
        self.loops.push_back(Ptr::to(&mut TempLoopInfo {
            header: node,
            header_list: Ptr::null(),
            exit_list: Ptr::null(),
            body_list: Ptr::null(),
            loop_: Ptr::null(),
        }));
        self.loop_tree.new_loop();
        self.set_loop_mark_for_loop_header(node, loop_num);
        loop_num
    }

    #[inline]
    pub unsafe fn set_loop_mark(&self, node: Ptr<Node>, loop_num: i32) {
        self.info(node); // create the NodeInfo
        self.set_backward_mark(node, loop_num);
        *self.loop_tree.node_to_loop_num.index_mut(node.id() as usize).m() = loop_num;
    }

    #[inline]
    pub unsafe fn set_loop_mark_for_loop_header(&self, node: Ptr<Node>, loop_num: i32) {
        rt::dcheck!(matches!(node.opcode(), IrOpcodeValue::Loop));
        self.set_loop_mark(node, loop_num);
        let range = node.uses();
        let begin = range.begin();
        let end = range.end();
        while begin.ne(end) {
            'next: {
                let use_ = begin.deref();
                if NodeProperties::is_phi(use_) {
                    self.set_loop_mark(use_, loop_num);
                }
                // Do not keep the loop alive if it does not have any backedges.
                if node.input_count() <= 1 {
                    break 'next;
                }
                if matches!(use_.opcode(), IrOpcodeValue::LoopExit) {
                    self.set_loop_mark(use_, loop_num);
                    let range_2 = use_.uses();
                    let begin_2 = range_2.begin();
                    let end_2 = range_2.end();
                    while begin_2.ne(end_2) {
                        let exit_use = begin_2.deref();
                        if matches!(exit_use.opcode(), IrOpcodeValue::LoopExitValue)
                            || matches!(exit_use.opcode(), IrOpcodeValue::LoopExitEffect)
                        {
                            self.set_loop_mark(exit_use, loop_num);
                        }
                        begin_2.inc();
                    }
                }
            }
            begin.inc();
        }
    }

    #[inline]
    pub unsafe fn resize_backward_marks(&self) {
        let new_width = self.width.wrapping_add(1);
        let max = self.num_nodes();
        let new_backward = self.zone.allocate_array::<u32>(new_width.wrapping_mul(max) as usize);
        rt::memset(
            new_backward.cast::<rt::c_void>(),
            0i32,
            (new_width.wrapping_mul(max) as usize).wrapping_mul(size_of::<u32>()),
        );
        if self.width > 0 {
            // copy old matrix data.
            for i in 0..max {
                let np = new_backward.offset(i.wrapping_mul(new_width) as isize);
                let op = self.backward.offset(i.wrapping_mul(self.width) as isize);
                let mut j: i32 = 0;
                while j < self.width {
                    *np.offset(j as isize).m() = *op.offset(j as isize);
                    j += 1;
                }
            }
        }
        self.m().width = new_width;
        self.m().backward = new_backward;
    }

    #[inline]
    pub unsafe fn resize_forward_marks(&self) {
        let max = self.num_nodes();
        self.m().forward = self.zone.allocate_array::<u32>(self.width.wrapping_mul(max) as usize);
        rt::memset(
            self.forward.cast::<rt::c_void>(),
            0i32,
            (self.width.wrapping_mul(max) as usize).wrapping_mul(size_of::<u32>()),
        );
    }

    /// Propagate marks forward from loops.
    #[inline]
    pub unsafe fn propagate_forward(&self) {
        self.resize_forward_marks();
        for li in rt::each(self.loops.begin_mut(), self.loops.end_mut()) {
            self.set_forward_mark(li.header, self.loop_num(li.header));
            self.queue(li.header);
        }
        // Propagate forward on paths that were backward reachable from backedges.
        while !DequeRecyclingZoneAllocator::<Ptr<Node>>::empty(&self.queue) {
            self.tick_counter.tick_and_maybe_enter_safepoint();
            let node = *DequeRecyclingZoneAllocator::<Ptr<Node>>::front::<64>(&self.queue);
            DequeRecyclingZoneAllocator::<Ptr<Node>>::pop_front::<64>(&self.queue);
            self.queued.set(node, false);
            let range = node.use_edges();
            let begin = range.begin();
            let end = range.end();
            while begin.ne(end) {
                let edge = begin.deref();
                let use_ = edge.from();
                if !self.is_backedge(use_, edge.index()) {
                    if self.propagate_forward_marks(node, use_) {
                        self.queue(use_);
                    }
                }
                begin.inc();
            }
        }
    }

    #[inline]
    pub unsafe fn is_loop_header_node(&self, node: Ptr<Node>) -> bool {
        matches!(node.opcode(), IrOpcodeValue::Loop) || NodeProperties::is_phi(node)
    }

    #[inline]
    pub unsafe fn is_backedge(&self, use_: Ptr<Node>, index: i32) -> bool {
        if self.loop_num(use_) <= 0 {
            return false;
        }
        if NodeProperties::is_phi(use_) {
            return index != NodeProperties::first_control_index(use_) && index != ASSUMED_LOOP_ENTRY_INDEX;
        } else if matches!(use_.opcode(), IrOpcodeValue::Loop) {
            return index != ASSUMED_LOOP_ENTRY_INDEX;
        }
        // DCHECK(IsLoopExitNode(use));
        false
    }

    #[inline]
    pub unsafe fn loop_num(&self, node: Ptr<Node>) -> i32 {
        *self.loop_tree.node_to_loop_num.index_mut(node.id() as usize)
    }

    #[inline]
    pub unsafe fn info(&self, node: Ptr<Node>) -> Ptr<NodeInfo> {
        let i = self.info.index_mut(node.id() as usize);
        if i.node.is_null() {
            i.m().node = node;
        }
        i
    }

    #[inline]
    pub unsafe fn queue(&self, node: Ptr<Node>) {
        if !self.queued.get(node) {
            DequeRecyclingZoneAllocator::<Ptr<Node>>::push_back_copy::<64>(&self.queue, node.p());
            self.queued.set(node, true);
        }
    }

    #[inline]
    pub unsafe fn add_node_to_loop(&self, node_info: Ptr<NodeInfo>, loop_: Ptr<TempLoopInfo>, loop_num: i32) {
        if self.loop_num(node_info.node) == loop_num {
            if self.is_loop_header_node(node_info.node) {
                node_info.m().next = loop_.header_list;
                loop_.m().header_list = node_info;
            } else {
                // DCHECK(IsLoopExitNode(node_info->node));
                node_info.m().next = loop_.exit_list;
                loop_.m().exit_list = node_info;
            }
        } else {
            node_info.m().next = loop_.body_list;
            loop_.m().body_list = node_info;
        }
    }

    #[inline]
    pub unsafe fn finish_loop_tree(&self) {
        // DCHECK(loops_found == static_cast<int>(loops.size()));
        // DCHECK(loops_found == static_cast<int>(loop_tree->all_loops.size()));
        // Degenerate cases.
        if self.loops_found == 0 {
            return;
        }
        if self.loops_found == 1 {
            self.finish_single_loop();
            return;
        }
        let mut i: i32 = 1;
        while i <= self.loops_found {
            self.connect_loop_tree(i);
            i = i.wrapping_add(1);
        }
        let mut count: usize = 0;
        // Place the node into the innermost nested loop of which it is a member.
        for ni in rt::each(self.info.begin_mut(), self.info.end_mut()) {
            if ni.node.is_null() {
                continue;
            }
            let mut innermost: Ptr<TempLoopInfo> = Ptr::null();
            let mut innermost_index: i32 = 0;
            let pos = (ni.node.id() as i32).wrapping_mul(self.width);
            // Search the marks word by word.
            for i in 0..self.width {
                let marks = *self.backward.offset(pos.wrapping_add(i) as isize)
                    & *self.forward.offset(pos.wrapping_add(i) as isize);
                for j in 0..32i32 {
                    if (marks & (1 << j)) != 0 {
                        let loop_num = i.wrapping_mul(32).wrapping_add(j);
                        if loop_num == 0 {
                            continue;
                        }
                        let loop_ = self.loops.index_mut(loop_num.wrapping_sub(1) as usize);
                        if innermost.is_null() || loop_.loop_.depth > innermost.loop_.depth {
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
            check!(!matches!(ni.node.opcode(), IrOpcodeValue::Return), c"ni.node->opcode() != IrOpcode::kReturn");
            self.add_node_to_loop(ni, innermost, innermost_index);
            count = count.wrapping_add(1);
        }
        // Serialize the node lists for loops into the loop tree.
        self.loop_tree.loop_nodes.reserve(count);
        for loop_ in rt::values(self.loop_tree.outer_loops.begin_mut(), self.loop_tree.outer_loops.end_mut()) {
            self.serialize_loop(loop_);
        }
    }

    /// Handle the simpler case of a single loop (no checks for nesting necessary).
    #[inline]
    pub unsafe fn finish_single_loop(&self) {
        // Place nodes into the loop header and body.
        let li = self.loops.index_mut(0);
        li.m().loop_ = self.loop_tree.all_loops.index_mut(0);
        self.loop_tree.set_parent(Ptr::null(), li.loop_);
        let mut count: usize = 0;
        for ni in rt::each(self.info.begin_mut(), self.info.end_mut()) {
            if ni.node.is_null() || !self.is_in_loop(ni.node, 1) {
                continue;
            }
            // Return statements should never be found by forward or backward walk.
            check!(!matches!(ni.node.opcode(), IrOpcodeValue::Return), c"ni.node->opcode() != IrOpcode::kReturn");
            self.add_node_to_loop(ni, li, 1);
            count = count.wrapping_add(1);
        }
        // Serialize the node lists for the loop into the loop tree.
        self.loop_tree.loop_nodes.reserve(count);
        self.serialize_loop(li.loop_);
    }

    /// Recursively serialize the list of header nodes and body nodes
    /// so that nested loops occupy nested intervals.
    #[inline]
    pub unsafe fn serialize_loop(&self, loop_: Ptr<LoopTreeLoop>) {
        let loop_num = self.loop_tree.loop_num(loop_);
        let li = self.loops.index_mut(loop_num.wrapping_sub(1) as usize);
        // Serialize the header.
        loop_.m().header_start = self.loop_tree.loop_nodes.size() as i32;
        let mut ni = li.header_list;
        while !ni.is_null() {
            self.loop_tree.loop_nodes.push_back_copy(ni.node.p());
            *self.loop_tree.node_to_loop_num.index_mut(ni.node.id() as usize).m() = loop_num;
            ni = ni.next;
        }
        // Serialize the body.
        loop_.m().body_start = self.loop_tree.loop_nodes.size() as i32;
        let mut ni = li.body_list;
        while !ni.is_null() {
            self.loop_tree.loop_nodes.push_back_copy(ni.node.p());
            *self.loop_tree.node_to_loop_num.index_mut(ni.node.id() as usize).m() = loop_num;
            ni = ni.next;
        }
        // Serialize nested loops.
        for child in rt::values(loop_.children.begin_mut(), loop_.children.end_mut()) {
            self.serialize_loop(child);
        }
        // Serialize the exits.
        loop_.m().exits_start = self.loop_tree.loop_nodes.size() as i32;
        let mut ni = li.exit_list;
        while !ni.is_null() {
            self.loop_tree.loop_nodes.push_back_copy(ni.node.p());
            *self.loop_tree.node_to_loop_num.index_mut(ni.node.id() as usize).m() = loop_num;
            ni = ni.next;
        }
        loop_.m().exits_end = self.loop_tree.loop_nodes.size() as i32;
    }

    /// Connect the LoopTree loops to their parents recursively.
    #[inline]
    pub unsafe fn connect_loop_tree(&self, loop_num: i32) -> Ptr<LoopTreeLoop> {
        let li = self.loops.index_mut(loop_num.wrapping_sub(1) as usize);
        if !li.loop_.is_null() {
            return li.loop_;
        }
        let ni = self.info(li.header);
        let mut parent: Ptr<LoopTreeLoop> = Ptr::null();
        let mut i: i32 = 1;
        while i <= self.loops_found {
            'next: {
                if i == loop_num {
                    break 'next;
                }
                if self.is_in_loop(ni.node, i) {
                    // recursively create potential parent loops first.
                    let upper = self.connect_loop_tree(i);
                    if parent.is_null() || upper.depth > parent.depth {
                        parent = upper;
                    }
                }
            }
            i = i.wrapping_add(1);
        }
        li.m().loop_ = self.loop_tree.all_loops.index_mut(loop_num.wrapping_sub(1) as usize);
        self.loop_tree.set_parent(parent, li.loop_);
        li.loop_
    }

    #[inline]
    pub unsafe fn print_loop(&self, loop_: Ptr<LoopTreeLoop>) {
        let mut i: i32 = 0;
        while i < loop_.depth {
            printf(c"  ".p(), rt::va!());
            i += 1;
        }
        printf(c"Loop depth = %d ".p(), rt::va!(loop_.depth));
        let mut i = loop_.header_start;
        while i < loop_.body_start {
            printf(c" H#%d".p(), rt::va!((*self.loop_tree.loop_nodes.index_mut(i as usize)).id()));
            i += 1;
        }
        while i < loop_.exits_start {
            printf(c" B#%d".p(), rt::va!((*self.loop_tree.loop_nodes.index_mut(i as usize)).id()));
            i += 1;
        }
        while i < loop_.exits_end {
            printf(c" E#%d".p(), rt::va!((*self.loop_tree.loop_nodes.index_mut(i as usize)).id()));
            i += 1;
        }
        printf(c"\n".p(), rt::va!());
        for child in rt::values(loop_.children.begin_mut(), loop_.children.end_mut()) {
            self.print_loop(child);
        }
    }
}

impl rt::Destroy for LoopFinderImpl {
    #[inline(always)]
    unsafe fn destroy(this: *mut LoopFinderImpl) { LoopFinderImpl::destroy(&*this) }
}

impl LoopFinder {
    /// Build a loop tree for the entire graph.
    pub unsafe fn build_loop_tree(
        graph: Ptr<TFGraph>,
        tick_counter: Ptr<TickCounter>,
        zone: Ptr<Zone>,
    ) -> Ptr<LoopTree> {
        let loop_tree = graph.zone().make_loop_tree(graph.node_count(), graph.zone());
        rt::object!(finder = LoopFinderImpl::construct(graph, loop_tree, tick_counter, zone));
        finder.run();
        if FlagValues::TRACE_TURBO_LOOP.to_value() {
            finder.print();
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
        loop_header: Ptr<Node>,
        all_nodes: Ptr<AllNodes>,
        zone: Ptr<Zone>,
        max_size: usize,
        purpose: LoopFinderPurpose,
    ) -> Ptr<ZoneUnorderedSetNode> {
        let visited = zone.make_ptr::<Node>(zone, 0);
        rt::scoped!(vector<Ptr<Node>, allocator<Ptr<Node>>>, queue = vector::<Ptr<Node>, allocator<Ptr<Node>>>::new());
        rt::dcheck!(matches!(loop_header.opcode(), IrOpcodeValue::Loop));
        queue.push_back_copy(loop_header);
        UnorderedSetNodeZoneAllocator::insert_copy(&*visited, loop_header.p());
        let mut has_instruction_worth_peeling = false;
        while !queue.empty() {
            let node = *queue.back_mut();
            queue.pop_back();
            if matches!(node.opcode(), IrOpcodeValue::End) {
                // We reached the end of the graph. The end node is not part of the loop.
                UnorderedSetNodeZoneAllocator::erase_value(&*visited, node.p());
                continue;
            }
            if UnorderedSetNodeZoneAllocator::size(&*visited) > max_size {
                return Ptr::null();
            }
            let on = node.opcode();
            match on {
                IrOpcodeValue::Loop => {
                    // Found nested loop.
                    if node != loop_header {
                        return Ptr::null();
                    }
                    enqueue_uses!(range, begin, end, use_, use_.p(), use_, node, visited, queue);
                }
                IrOpcodeValue::LoopExit => {
                    // Found nested loop.
                    if node.input_at(1) != loop_header {
                        return Ptr::null();
                    }
                    // LoopExitValue/Effect uses are inside the loop. The rest are not.
                    let range = node.uses();
                    let begin = range.begin();
                    let end = range.end();
                    while begin.ne(end) {
                        let use_ = begin.deref();
                        if (matches!(use_.opcode(), IrOpcodeValue::LoopExitEffect)
                            || matches!(use_.opcode(), IrOpcodeValue::LoopExitValue))
                            && UnorderedSetNodeZoneAllocator::count(&*visited, use_.p()) == 0
                        {
                            UnorderedSetNodeZoneAllocator::insert_copy(&*visited, use_.p());
                            queue.push_back_copy(use_);
                        }
                        begin.inc();
                    }
                }
                IrOpcodeValue::LoopExitEffect | IrOpcodeValue::LoopExitValue => {
                    if NodeProperties::get_control_input(node, 0).input_at(1) != loop_header {
                        // Found nested loop.
                        return Ptr::null();
                    }
                }
                // If unrolling, call nodes are considered to have unbounded size,
                // i.e. >max_size, with the exception of certain wasm builtins.
                IrOpcodeValue::TailCall | IrOpcodeValue::JSWasmCall | IrOpcodeValue::JSCall => {
                    if matches!(purpose, LoopFinderPurpose::LoopUnrolling) {
                        return Ptr::null();
                    }
                    enqueue_uses!(range, begin, end, use_, use_.p(), use_, node, visited, queue);
                }
                IrOpcodeValue::Call => 'switch: {
                    if matches!(purpose, LoopFinderPurpose::LoopPeeling) {
                        enqueue_uses!(range, begin, end, use_, use_.p(), use_, node, visited, queue);
                        break 'switch;
                    }
                    let callee = node.input_at(0);
                    if !matches!(callee.opcode(), IrOpcodeValue::RelocatableInt32Constant)
                        && !matches!(callee.opcode(), IrOpcodeValue::RelocatableInt64Constant)
                    {
                        return Ptr::null();
                    }
                    let builtin = op_parameter::<
                        RelocatablePtrConstantInfo,
                        OpEqualTo<RelocatablePtrConstantInfo>,
                        OpHash<RelocatablePtrConstantInfo>,
                    >(callee.op())
                    .value() as Builtin;
                    if count(
                        iterator::begin::<Builtin, 14>(UNROLLABLE_BUILTINS.p()),
                        iterator::end::<Builtin, 14>(UNROLLABLE_BUILTINS.p()),
                        builtin.p(),
                    ) == 0
                    {
                        return Ptr::null();
                    }
                    enqueue_uses!(range, begin, end, use_, use_.p(), use_, node, visited, queue);
                }
                IrOpcodeValue::WasmStructGet => {
                    // When a chained load occurs in the loop, assume that peeling might
                    // help.
                    let object = node.input_at(0);
                    if matches!(object.opcode(), IrOpcodeValue::WasmStructGet)
                        && ne_hash_const_iterator(
                            UnorderedSetNodeZoneAllocator::find_mut(&*visited, object.p()),
                            UnorderedSetNodeZoneAllocator::end_mut(&*visited),
                        )
                    {
                        has_instruction_worth_peeling = true;
                    }
                    enqueue_uses!(range, begin, end, use_, use_.p(), use_, node, visited, queue);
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
                    enqueue_uses!(range, begin, end, use_, use_.p(), use_, node, visited, queue);
                }
            }
        }
        // Check that there is no floating control other than direct nodes to start().
        // We do this by checking that all non-start control inputs of loop nodes are
        // also in the loop.
        // TODO(manoskouk): This is a safety check. Consider making it DEBUG-only when
        // we are confident there is no incompatible floating control generated in
        // wasm.
        let begin = UnorderedSetNodeZoneAllocator::begin_mut(&*visited);
        let end = UnorderedSetNodeZoneAllocator::end_mut(&*visited);
        while ne_hash_const_iterator(begin, end) {
            'next: {
                let node = *begin.deref();
                // The loop header is allowed to point outside the loop.
                if node == loop_header {
                    break 'next;
                }
                if !all_nodes.is_live(node) {
                    break 'next;
                }
                let range = node.input_edges();
                let begin_2 = range.begin();
                let end_2 = range.end();
                while begin_2.ne(end_2) {
                    let edge = begin_2.deref();
                    let input = edge.to();
                    if NodeProperties::is_control_edge(edge)
                        && UnorderedSetNodeZoneAllocator::count(&*visited, input.p()) == 0
                        && !matches!(input.opcode(), IrOpcodeValue::Start)
                    {
                        v8_fatal(c"Floating control detected in wasm turbofan graph: Node #%d:%s is inside loop headed by #%d, but its control dependency #%d:%s is outside".p(), rt::va!(node.id(), node.op().mnemonic(), loop_header.id(), input.id(), input.op().mnemonic()));
                    }
                    begin_2.inc();
                }
            }
            begin.inc();
        }
        // Only peel functions containing instructions for which loop peeling is known
        // to be useful. TODO(14034): Add more instructions to get more benefits out
        // of loop peeling.
        if matches!(purpose, LoopFinderPurpose::LoopPeeling) && !has_instruction_worth_peeling {
            return Ptr::null();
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
        let $range = $node.uses();
        let $begin = $range.begin();
        let $end = $range.end();
        while $begin.ne($end) {
            let $use = $begin.deref();
            if crate::lib::unordered_set::UnorderedSetNodeZoneAllocator::count(&*$visited, $use_name) == 0 {
                crate::lib::unordered_set::UnorderedSetNodeZoneAllocator::insert_copy(&*$visited, $use_name);
                $queue.push_back_copy($use_name_2);
            }
            $begin.inc();
        }
    };
}
pub(crate) use enqueue_uses;

impl LoopFinder {
    pub unsafe fn has_marked_exits(loop_tree: Ptr<LoopTree>, loop_: Ptr<LoopTreeLoop>) -> bool {
        // Look for returns and if projections that are outside the loop but whose
        // control input is inside the loop.
        let loop_node = loop_tree.get_loop_control(loop_);
        let range = loop_tree.loop_nodes(loop_);
        for node in rt::values(range.begin_2(), range.end_2()) {
            let range_2 = node.uses();
            let begin = range_2.begin();
            let end = range_2.end();
            while begin.ne(end) {
                let use_ = begin.deref();
                if !loop_tree.contains(loop_, use_) {
                    let unmarked_exit: bool = match node.opcode() {
                        IrOpcodeValue::LoopExit => node.input_at(1) != loop_node,
                        IrOpcodeValue::LoopExitValue | IrOpcodeValue::LoopExitEffect => {
                            node.input_at(1).input_at(1) != loop_node
                        }
                        _ => !matches!(use_.opcode(), IrOpcodeValue::Terminate),
                    };
                    if unmarked_exit {
                        if FlagValues::TRACE_TURBO_LOOP.to_value() {
                            printf(c"Cannot peel loop %i. Loop exit without explicit mark: Node %i (%s) is inside loop, but its use %i (%s) is outside.\n".p(), rt::va!(loop_node.id(), node.id(), node.op().mnemonic(), use_.id(), use_.op().mnemonic()));
                        }
                        return false;
                    }
                }
                begin.inc();
            }
        }
        true
    }
}

impl LoopTree {
    /// Return the header control node for a loop.
    pub unsafe fn header_node(&self, loop_: Ptr<LoopTreeLoop>) -> Ptr<Node> {
        let first = *self.header_nodes(loop_).begin_2();
        if matches!(first.opcode(), IrOpcodeValue::Loop) {
            return first;
        }
        rt::dcheck!(IrOpcode::is_phi_opcode(first.opcode()));
        let header = NodeProperties::get_control_input(first, 0);
        rt::dcheck!(matches!(header.opcode(), IrOpcodeValue::Loop));
        header
    }
}

impl NodeCopier {
    /// Returns the mapping of {node} in the {copy_index}'th copy, or {node} itself
    /// if it is not present in the mapping. The copies are 0-indexed.
    pub unsafe fn map_with_copy_index(&self, node: Ptr<Node>, copy_index: u32) -> Ptr<Node> {
        rt::dcheck!(copy_index < self.copy_count);
        if self.node_map.get(node) == 0 {
            return node;
        }
        *self.copies.at_mut(self.node_map.get(node).wrapping_add(copy_index as usize))
    }

    /// Insert a new mapping from {original} to {new_copies} into the copier.
    pub unsafe fn insert(&self, original: Ptr<Node>, new_copies: Ptr<NodeVector>) {
        // DCHECK_EQ(new_copies.size(), copy_count);
        self.node_map.set(original, self.copies.size().wrapping_add(1));
        self.copies.push_back_copy(original.p());
        self.copies.insert(self.copies.end_mut(), new_copies.begin(), new_copies.end());
    }

    /// Helper version of {Insert} for one copy.
    pub unsafe fn insert_node(&self, original: Ptr<Node>, copy: Ptr<Node>) {
        rt::dcheck!(self.copy_count == 1);
        self.node_map.set(original, self.copies.size().wrapping_add(1));
        self.copies.push_back_copy(original.p());
        self.copies.push_back_copy(copy.p());
    }
}
