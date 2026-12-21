// Copyright 2014 the V8 project authors. All rights reserved.
// Copyright 2015 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/control-equivalence.cc, src/compiler/control-equivalence.h

use crate::lib::list::{__list_const_iterator, ne};
use crate::src::compiler::node::{InputEdgesIterator, Node, UseEdgesIterator};
use crate::src::compiler::node_properties::NodeProperties;
use crate::src::compiler::turbofan_graph::TFGraph;
use crate::src::flags::flags::FlagValues;
use crate::src::utils::utils::printf;
use crate::src::zone::zone::Zone;
use crate::src::zone::zone_containers::{ZoneLinkedList, ZoneQueue, ZoneStack, ZoneVector};
use rt::{Place as _, Ptr, Text as _};
#[cfg(feature = "dchecks")]
use crate::{lib::stack::stack, src::zone::zone_containers::ZoneDeque};

/// Determines control dependence equivalence classes for control nodes. Any two
/// nodes having the same set of control dependences land in one class. These
/// classes can in turn be used to:
///  - Build a program structure tree (PST) for controls in the graph.
///  - Determine single-entry single-exit (SESE) regions within the graph.
///
/// Note that this implementation actually uses cycle equivalence to establish
/// class numbers. Any two nodes are cycle equivalent if they occur in the same
/// set of cycles. It can be shown that control dependence equivalence reduces
/// to undirected cycle equivalence for strongly connected control flow graphs.
///
/// The algorithm is based on the paper, "The program structure tree: computing
/// control regions in linear time" by Johnson, Pearson & Pingali (PLDI94) which
/// also contains proofs for the aforementioned equivalence. References to line
/// numbers in the algorithm from figure 4 have been added [line:x].
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ControlEquivalence {
    pub zone: Ptr<Zone>,
    pub graph: Ptr<TFGraph>,
    /// Generates new DFS pre-order numbers on demand.
    pub dfs_number: i32,
    /// Generates new equivalence class numbers on demand.
    pub class_number: i32,
    /// Per-node data stored as a side-table.
    pub node_data: ZoneVector<Ptr<NodeData>>,
}

#[repr(u32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum DFSDirection {
    InputDirection,
    UseDirection,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ControlEquivalenceBracket {
    /// Direction in which this bracket was added.
    pub direction: DFSDirection,
    /// Cached class when bracket was topmost.
    pub recent_class: usize,
    /// Cached set-size when bracket was topmost.
    pub recent_size: usize,
    /// Node that this bracket originates from.
    pub from: Ptr<Node>,
    /// Node that this bracket points to.
    pub to: Ptr<Node>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DFSStackEntry {
    /// Direction currently used in DFS walk.
    pub direction: DFSDirection,
    /// Iterator used for "input" direction.
    pub input: InputEdgesIterator,
    /// Iterator used for "use" direction.
    pub use_: UseEdgesIterator,
    /// Parent node of entry during DFS walk.
    pub parent_node: Ptr<Node>,
    /// Node that this stack entry belongs to.
    pub node: Ptr<Node>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NodeData {
    /// Equivalence class number assigned to node.
    pub class_number: usize,
    /// List of brackets per node.
    pub blist: ZoneLinkedList<ControlEquivalenceBracket>,
    pub bits: u8,
}

impl NodeData {
    /// Indicates node has already been visited.
    #[inline(always)]
    pub unsafe fn visited(&self) -> bool { rt::bits_get(&raw const self.bits, 0, 1) != 0 }

    #[inline(always)]
    pub unsafe fn set_visited(&self, value: bool) { rt::bits_set((&raw const self.bits).cast_mut(), 0, 1, value as u8) }

    /// Indicates node is on DFS stack during walk.
    #[inline(always)]
    pub unsafe fn on_stack(&self) -> bool { rt::bits_get(&raw const self.bits, 1, 1) != 0 }

    #[inline(always)]
    pub unsafe fn set_on_stack(&self, value: bool) {
        rt::bits_set((&raw const self.bits).cast_mut(), 1, 1, value as u8)
    }
}

impl NodeData {
    #[inline]
    pub unsafe fn construct(&self, zone: Ptr<Zone>) {
        self.m().class_number = ControlEquivalence::INVALID_CLASS;
        self.blist.construct(zone);
        self.m().bits = 0;
    }
}

impl ControlEquivalence {
    #[inline]
    pub unsafe fn new(zone: Ptr<Zone>, graph: Ptr<TFGraph>) -> Self {
        Self {
            zone,
            graph,
            dfs_number: 0,
            class_number: 1,
            node_data: ZoneVector::with_size_usize_zone(graph.node_count(), zone),
        }
    }

    /// Retrieves a previously computed class number.
    #[inline]
    // DCHECK_NE(INVALID_CLASS, get_class(node));
    pub unsafe fn class_of(&self, node: Ptr<Node>) -> usize { self.get_class(node) }

    pub const INVALID_CLASS: usize = usize::MAX;

    #[inline]
    pub unsafe fn get_data(&self, node: Ptr<Node>) -> Ptr<NodeData> {
        let index = node.id() as usize;
        if index >= self.node_data.size() {
            self.node_data.resize_usize(index + 1);
        }
        *self.node_data.index_mut(index)
    }

    #[inline]
    pub unsafe fn allocate_data(&self, node: Ptr<Node>) {
        let index = node.id() as usize;
        if index >= self.node_data.size() {
            self.node_data.resize_usize(index + 1);
        }
        *self.node_data.index_mut(index).m() = self.zone.make_node_data(self.zone);
    }

    #[inline]
    pub unsafe fn new_class_number(&self) -> i32 {
        let v = self.class_number;
        self.m().class_number = v.wrapping_add(1);
        v
    }

    #[inline]
    pub unsafe fn participates(&self, node: Ptr<Node>) -> bool { !self.get_data(node).is_null() }

    /// Accessors for the equivalence class stored within the per-node data.
    #[inline]
    pub unsafe fn get_class(&self, node: Ptr<Node>) -> usize { self.get_data(node).class_number }

    #[inline]
    pub unsafe fn set_class(&self, node: Ptr<Node>, number: usize) {
        rt::dcheck!(self.participates(node));
        self.get_data(node).m().class_number = number;
    }

    /// Accessors for the bracket list stored within the per-node data.
    #[inline]
    // DCHECK(participates(node));
    pub unsafe fn get_bracket_list(&self, node: Ptr<Node>) -> Ptr<ZoneLinkedList<ControlEquivalenceBracket>> {
        self.get_data(node).blist.p()
    }

    /// Run the main algorithm starting from the {exit} control node. This causes
    /// the following iterations over control edges of the graph:
    ///  1) A breadth-first backwards traversal to determine the set of nodes that
    ///     participate in the next step. Takes O(E) time and O(N) space.
    ///  2) An undirected depth-first backwards traversal that determines class
    ///     numbers for all participating nodes. Takes O(E) time and O(N) space.
    pub unsafe fn run(&self, exit: Ptr<Node>) {
        if !self.participates(exit) || self.get_class(exit) == Self::INVALID_CLASS {
            self.determine_participation(exit);
            self.run_undirected_dfs(exit);
        }
    }

    /// Called at pre-visit during DFS walk.
    pub unsafe fn visit_pre(&self, node: Ptr<Node>) {
        if FlagValues::TRACE_TURBO_CEQ.to_value() {
            printf(c"CEQ: Pre-visit of #%d:%s\n".p(), rt::va!(node.id(), node.op().mnemonic()));
        }
    }

    /// Called at mid-visit during DFS walk.
    pub unsafe fn visit_mid(&self, node: Ptr<Node>, direction: DFSDirection) {
        if FlagValues::TRACE_TURBO_CEQ.to_value() {
            printf(c"CEQ: Mid-visit of #%d:%s\n".p(), rt::va!(node.id(), node.op().mnemonic()));
        }
        let blist = self.get_bracket_list(node);
        // Remove brackets pointing to this node [line:19].
        self.bracket_list_delete(blist, node, direction);
        // Potentially introduce artificial dependency from start to end.
        if blist.empty() {
            rt::dcheck!(matches!(direction, DFSDirection::InputDirection));
            self.visit_backedge(node, self.graph.end(), DFSDirection::InputDirection);
        }
        // Potentially start a new equivalence class [line:37].
        self.bracket_list_trace(blist);
        let recent = blist.back();
        if recent.recent_size != blist.size() {
            recent.m().recent_size = blist.size();
            recent.m().recent_class = self.new_class_number() as usize;
        }
        // Assign equivalence class to node.
        self.set_class(node, recent.recent_class);
        if FlagValues::TRACE_TURBO_CEQ.to_value() {
            printf(c"  Assigned class number is %zu\n".p(), rt::va!(self.get_class(node)));
        }
    }

    /// Called at post-visit during DFS walk.
    pub unsafe fn visit_post(&self, node: Ptr<Node>, parent_node: Ptr<Node>, direction: DFSDirection) {
        if FlagValues::TRACE_TURBO_CEQ.to_value() {
            printf(c"CEQ: Post-visit of #%d:%s\n".p(), rt::va!(node.id(), node.op().mnemonic()));
        }
        let blist = self.get_bracket_list(node);
        // Remove brackets pointing to this node [line:19].
        self.bracket_list_delete(blist, node, direction);
        // Propagate bracket list up the DFS tree [line:13].
        if !parent_node.is_null() {
            let parent_blist = self.get_bracket_list(parent_node);
            parent_blist.splice(__list_const_iterator::from___list_iterator(parent_blist.end()), blist.cast());
        }
    }

    /// Called when hitting a back edge in the DFS walk.
    pub unsafe fn visit_backedge(&self, from: Ptr<Node>, to: Ptr<Node>, direction: DFSDirection) {
        if FlagValues::TRACE_TURBO_CEQ.to_value() {
            printf(
                c"CEQ: Backedge from #%d:%s to #%d:%s\n".p(),
                rt::va!(from.id(), from.op().mnemonic(), to.id(), to.op().mnemonic()),
            );
        }
        // Push backedge onto the bracket list [line:25].
        let bracket =
            ControlEquivalenceBracket { direction, recent_class: Self::INVALID_CLASS, recent_size: 0, from, to };
        self.get_bracket_list(from).push_back_control_equivalence_bracket(bracket.p());
    }

    /// Performs and undirected DFS walk of the graph. Conceptually all nodes are
    /// expanded, splitting "input" and "use" out into separate nodes. During the
    /// traversal, edges towards the representative nodes are preferred.
    ///
    ///   \ /        - Pre-visit: When N1 is visited in direction D the preferred
    ///    x   N1      edge towards N is taken next, calling visit_pre(N).
    ///    |         - Mid-visit: After all edges out of N2 in direction D have
    ///    |   N       been visited, we switch the direction and start considering
    ///    |           edges out of N1 now, and we call visit_mid(N).
    ///    x   N2    - Post-visit: After all edges out of N1 in direction opposite
    ///   / \          to D have been visited, we pop N and call visit_post(N).
    ///
    /// This will yield a true spanning tree (without cross or forward edges) and
    /// also discover proper back edges in both directions.
    pub unsafe fn run_undirected_dfs(&self, exit: Ptr<Node>) {
        rt::scoped!(ZoneStack<DFSStackEntry>, stack = ZoneStack::<DFSStackEntry>::new(self.zone));
        self.dfs_push(stack.p(), exit, Ptr::null(), DFSDirection::InputDirection);
        self.visit_pre(exit);
        while !stack.empty() {
            // Undirected depth-first backwards traversal.
            let entry = stack.top_mut_dfs_stack_entry();
            let node = entry.node;
            if matches!(entry.direction, DFSDirection::InputDirection) {
                if entry.input.ne(node.input_edges().end()) {
                    let edge = entry.input.deref();
                    let input = edge.to();
                    entry.input.inc();
                    if NodeProperties::is_control_edge(edge) {
                        // Visit next control input.
                        if !self.participates(input) {
                            continue;
                        }
                        if self.get_data(input).visited() {
                            continue;
                        }
                        if self.get_data(input).on_stack() {
                            // Found backedge if input is on stack.
                            if input != entry.parent_node {
                                self.visit_backedge(node, input, DFSDirection::InputDirection);
                            }
                        } else {
                            // Push input onto stack.
                            self.dfs_push(stack.p(), input, node, DFSDirection::InputDirection);
                            self.visit_pre(input);
                        }
                    }
                    continue;
                }
                if entry.use_.ne(node.use_edges().end()) {
                    // Switch direction to uses.
                    entry.m().direction = DFSDirection::UseDirection;
                    self.visit_mid(node, DFSDirection::InputDirection);
                    continue;
                }
            }
            if matches!(entry.direction, DFSDirection::UseDirection) {
                if entry.use_.ne(node.use_edges().end()) {
                    let edge = entry.use_.deref();
                    let use_ = edge.from();
                    entry.use_.inc();
                    if NodeProperties::is_control_edge(edge) {
                        // Visit next control use.
                        if !self.participates(use_) {
                            continue;
                        }
                        if self.get_data(use_).visited() {
                            continue;
                        }
                        if self.get_data(use_).on_stack() {
                            // Found backedge if use is on stack.
                            if use_ != entry.parent_node {
                                self.visit_backedge(node, use_, DFSDirection::UseDirection);
                            }
                        } else {
                            // Push use onto stack.
                            self.dfs_push(stack.p(), use_, node, DFSDirection::UseDirection);
                            self.visit_pre(use_);
                        }
                    }
                    continue;
                }
                if entry.input.ne(node.input_edges().end()) {
                    // Switch direction to inputs.
                    entry.m().direction = DFSDirection::InputDirection;
                    self.visit_mid(node, DFSDirection::UseDirection);
                    continue;
                }
            }
            // Pop node from stack when done with all inputs and uses.
            rt::dcheck!(entry.input.eq(node.input_edges().end()));
            rt::dcheck!(entry.use_.eq(node.use_edges().end()));
            self.visit_post(node, entry.parent_node, entry.direction);
            self.dfs_pop(stack.p(), node);
        }
    }

    pub unsafe fn determine_participation_enqueue(&self, queue: Ptr<ZoneQueue<Ptr<Node>>>, node: Ptr<Node>) {
        if !self.participates(node) {
            self.allocate_data(node);
            queue.push_copy(node.p());
        }
    }

    pub unsafe fn determine_participation(&self, exit: Ptr<Node>) {
        rt::scoped!(ZoneQueue<Ptr<Node>>, queue = ZoneQueue::<Ptr<Node>>::new(self.zone));
        self.determine_participation_enqueue(queue.p(), exit);
        while !queue.empty() {
            // Breadth-first backwards traversal.
            let node = *queue.front();
            queue.pop();
            let max = NodeProperties::past_control_index(node);
            let mut i = NodeProperties::first_control_index(node);
            while i < max {
                self.determine_participation_enqueue(queue.p(), node.input_at(i));
                i += 1;
            }
        }
    }

    /// Mutates the DFS stack by pushing an entry.
    pub unsafe fn dfs_push(
        &self,
        stack: Ptr<ZoneStack<DFSStackEntry>>,
        node: Ptr<Node>,
        from: Ptr<Node>,
        dir: DFSDirection,
    ) {
        rt::dcheck!(self.participates(node));
        rt::dcheck!(!{
            let o_1 = self.get_data(node);
            o_1.visited()
        });
        self.get_data(node).set_on_stack(true);
        let input = node.input_edges().begin();
        let use_ = node.use_edges().begin();
        stack.push_move_2::<9>(Ptr::to(&mut DFSStackEntry { direction: dir, input, use_, parent_node: from, node }));
    }

    /// Mutates the DFS stack by popping an entry.
    pub unsafe fn dfs_pop(&self, stack: Ptr<ZoneStack<DFSStackEntry>>, node: Ptr<Node>) {
        rt::dcheck!(stack::<DFSStackEntry, ZoneDeque<DFSStackEntry>>::top_mut_dfs_stack_entry(&*stack).node == node);
        self.get_data(node).set_on_stack(false);
        self.get_data(node).set_visited(true);
        stack.pop::<9>();
    }

    pub unsafe fn bracket_list_delete(
        &self,
        blist: Ptr<ZoneLinkedList<ControlEquivalenceBracket>>,
        to: Ptr<Node>,
        direction: DFSDirection,
    ) {
        // TODO(turbofan): Optimize this to avoid linear search.
        // nop
        let mut i = blist.begin();
        while ne(i, blist.end()) {
            if i.to == to && i.direction != direction {
                if FlagValues::TRACE_TURBO_CEQ.to_value() {
                    printf(c"  BList erased: {%d->%d}\n".p(), rt::va!(i.from.id(), i.to.id()));
                }
                i = blist.erase(__list_const_iterator::from___list_iterator(i));
            } else {
                i.inc();
            }
        }
    }

    pub unsafe fn bracket_list_trace(&self, blist: Ptr<ZoneLinkedList<ControlEquivalenceBracket>>) {
        if FlagValues::TRACE_TURBO_CEQ.to_value() {
            if FlagValues::TRACE_TURBO_CEQ.to_value() {
                printf(c"  BList: ".p(), rt::va!());
            }
            let begin = blist.begin();
            let end = blist.end();
            while ne(begin, end) {
                let bracket = *begin.deref();
                if FlagValues::TRACE_TURBO_CEQ.to_value() {
                    printf(c"{%d->%d} ".p(), rt::va!(bracket.from.id(), bracket.to.id()));
                }
                begin.inc();
            }
            if FlagValues::TRACE_TURBO_CEQ.to_value() {
                printf(c"\n".p(), rt::va!());
            }
        }
    }
}
