// Copyright 2014 the V8 project authors. All rights reserved.
// Copyright 2015 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/control-equivalence.cc, src/compiler/control-equivalence.h

use std::ptr;
use crate::lib::list::{ListControlEquivalenceBracket, __list_const_iterator, __list_iterator, ne};
use crate::lib::queue::queue;
use crate::lib::stack::stack;
use crate::src::compiler::node::{InputEdges, InputEdgesIterator, Node, UseEdgesIterator};
use crate::src::compiler::node_properties::NodeProperties;
use crate::src::compiler::operator::Operator;
use crate::src::compiler::turbofan_graph::TFGraph;
use crate::src::flags::flags::FlagValues;
use crate::src::utils::utils::printf;
use crate::src::zone::zone::{ConstructWithZone, Zone};
use crate::src::zone::zone_containers::{NodeDeque, ZoneDeque, ZoneLinkedList, ZoneQueue, ZoneStack, ZoneVector};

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
    pub zone: *mut Zone,
    pub graph: *mut TFGraph,
    /// Generates new DFS pre-order numbers on demand.
    pub dfs_number: i32,
    /// Generates new equivalence class numbers on demand.
    pub class_number: i32,
    /// Per-node data stored as a side-table.
    pub node_data: ZoneVector<*mut NodeData>,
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
    pub from: *mut Node,
    /// Node that this bracket points to.
    pub to: *mut Node,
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
    pub parent_node: *mut Node,
    /// Node that this stack entry belongs to.
    pub node: *mut Node,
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
    pub unsafe fn set_visited(&mut self, value: bool) { rt::bits_set(&raw mut self.bits, 0, 1, value as u8) }

    /// Indicates node is on DFS stack during walk.
    #[inline(always)]
    pub unsafe fn on_stack(&self) -> bool { rt::bits_get(&raw const self.bits, 1, 1) != 0 }

    #[inline(always)]
    pub unsafe fn set_on_stack(&mut self, value: bool) { rt::bits_set(&raw mut self.bits, 1, 1, value as u8) }
}

impl NodeData {
    #[inline]
    pub unsafe fn construct(this: *mut Self, zone: *mut Zone) {
        (*this).class_number = ControlEquivalence::INVALID_CLASS;
        ZoneLinkedList::construct(&raw mut (*this).blist, zone);
        (*this).bits = 0;
    }
}

impl ControlEquivalence {
    #[inline]
    pub unsafe fn new(zone: *mut Zone, graph: *mut TFGraph) -> Self {
        Self {
            zone,
            graph,
            dfs_number: 0,
            class_number: 1,
            node_data: ZoneVector::with_size_usize_zone(TFGraph::node_count(graph), zone),
        }
    }

    /// Retrieves a previously computed class number.
    #[inline]
    // DCHECK_NE(INVALID_CLASS, get_class(node));
    pub unsafe fn class_of(this: *mut Self, node: *mut Node) -> usize { Self::get_class(this, node) }

    pub const INVALID_CLASS: usize = usize::MAX;

    #[inline]
    pub unsafe fn get_data(this: *mut Self, node: *mut Node) -> *mut NodeData {
        let index = Node::id(node) as usize;
        if index >= ZoneVector::size(&raw const (*this).node_data) {
            ZoneVector::<*mut NodeData>::resize_usize(&raw mut (*this).node_data, index + 1);
        }
        *ZoneVector::index_mut(&raw mut (*this).node_data, index)
    }

    #[inline]
    pub unsafe fn allocate_data(this: *mut Self, node: *mut Node) {
        let index = Node::id(node) as usize;
        if index >= ZoneVector::size(&raw const (*this).node_data) {
            ZoneVector::<*mut NodeData>::resize_usize(&raw mut (*this).node_data, index + 1);
        }
        *ZoneVector::index_mut(&raw mut (*this).node_data, index) =
            Zone::make_zone::<NodeData>((*this).zone, (*this).zone);
    }

    #[inline]
    pub unsafe fn new_class_number(this: *mut Self) -> i32 {
        let v = (*this).class_number;
        (*this).class_number = v.wrapping_add(1);
        v
    }

    #[inline]
    pub unsafe fn participates(this: *mut Self, node: *mut Node) -> bool { !Self::get_data(this, node).is_null() }

    /// Accessors for the equivalence class stored within the per-node data.
    #[inline]
    pub unsafe fn get_class(this: *mut Self, node: *mut Node) -> usize { (*Self::get_data(this, node)).class_number }

    #[inline]
    pub unsafe fn set_class(this: *mut Self, node: *mut Node, number: usize) {
        rt::dcheck!(Self::participates(this, node));
        (*Self::get_data(this, node)).class_number = number;
    }

    /// Accessors for the bracket list stored within the per-node data.
    #[inline]
    // DCHECK(participates(node));
    pub unsafe fn get_bracket_list(this: *mut Self, node: *mut Node) -> *mut ZoneLinkedList<ControlEquivalenceBracket> {
        &raw mut (*Self::get_data(this, node)).blist
    }
}

rt::forward!(NodeData as ConstructWithZone: construct(this: *mut Self, zone: *mut Zone) = Self::construct);

impl ControlEquivalence {
    /// Run the main algorithm starting from the {exit} control node. This causes
    /// the following iterations over control edges of the graph:
    ///  1) A breadth-first backwards traversal to determine the set of nodes that
    ///     participate in the next step. Takes O(E) time and O(N) space.
    ///  2) An undirected depth-first backwards traversal that determines class
    ///     numbers for all participating nodes. Takes O(E) time and O(N) space.
    pub unsafe fn run(this: *mut Self, exit: *mut Node) {
        if !Self::participates(this, exit) || Self::get_class(this, exit) == Self::INVALID_CLASS {
            Self::determine_participation(this, exit);
            Self::run_undirected_dfs(this, exit);
        }
    }

    /// Called at pre-visit during DFS walk.
    pub unsafe fn visit_pre(this: *mut Self, node: *mut Node) {
        if FlagValues::TRACE_TURBO_CEQ.to_value() {
            printf(c"CEQ: Pre-visit of #%d:%s\n".as_ptr(), rt::va!(Node::id(node), Operator::mnemonic(Node::op(node))));
        }
    }

    /// Called at mid-visit during DFS walk.
    pub unsafe fn visit_mid(this: *mut Self, node: *mut Node, direction: DFSDirection) {
        if FlagValues::TRACE_TURBO_CEQ.to_value() {
            printf(c"CEQ: Mid-visit of #%d:%s\n".as_ptr(), rt::va!(Node::id(node), Operator::mnemonic(Node::op(node))));
        }
        let blist = Self::get_bracket_list(this, node);
        // Remove brackets pointing to this node [line:19].
        Self::bracket_list_delete(this, blist, node, direction);
        // Potentially introduce artificial dependency from start to end.
        if ListControlEquivalenceBracket::empty(blist as *const ListControlEquivalenceBracket) {
            rt::dcheck!(matches!(direction, DFSDirection::InputDirection));
            Self::visit_backedge(this, node, TFGraph::end((*this).graph), DFSDirection::InputDirection);
        }
        // Potentially start a new equivalence class [line:37].
        Self::bracket_list_trace(this, blist);
        let recent = ListControlEquivalenceBracket::back(blist as *mut ListControlEquivalenceBracket);
        if (*recent).recent_size != ListControlEquivalenceBracket::size(blist as *const ListControlEquivalenceBracket) {
            (*recent).recent_size = ListControlEquivalenceBracket::size(blist as *const ListControlEquivalenceBracket);
            (*recent).recent_class = Self::new_class_number(this) as usize;
        }
        // Assign equivalence class to node.
        Self::set_class(this, node, (*recent).recent_class);
        if FlagValues::TRACE_TURBO_CEQ.to_value() {
            printf(c"  Assigned class number is %zu\n".as_ptr(), rt::va!(Self::get_class(this, node)));
        }
    }

    /// Called at post-visit during DFS walk.
    pub unsafe fn visit_post(this: *mut Self, node: *mut Node, parent_node: *mut Node, direction: DFSDirection) {
        if FlagValues::TRACE_TURBO_CEQ.to_value() {
            printf(
                c"CEQ: Post-visit of #%d:%s\n".as_ptr(),
                rt::va!(Node::id(node), Operator::mnemonic(Node::op(node))),
            );
        }
        let blist = Self::get_bracket_list(this, node);
        // Remove brackets pointing to this node [line:19].
        Self::bracket_list_delete(this, blist, node, direction);
        // Propagate bracket list up the DFS tree [line:13].
        if !parent_node.is_null() {
            let parent_blist = Self::get_bracket_list(this, parent_node);
            ListControlEquivalenceBracket::splice(
                parent_blist as *mut ListControlEquivalenceBracket,
                __list_const_iterator::from___list_iterator(ListControlEquivalenceBracket::end(
                    parent_blist as *mut ListControlEquivalenceBracket,
                )),
                blist as *mut ListControlEquivalenceBracket,
            );
        }
    }

    /// Called when hitting a back edge in the DFS walk.
    pub unsafe fn visit_backedge(this: *mut Self, from: *mut Node, to: *mut Node, direction: DFSDirection) {
        if FlagValues::TRACE_TURBO_CEQ.to_value() {
            printf(
                c"CEQ: Backedge from #%d:%s to #%d:%s\n".as_ptr(),
                rt::va!(
                    Node::id(from),
                    Operator::mnemonic(Node::op(from)),
                    Node::id(to),
                    Operator::mnemonic(Node::op(to))
                ),
            );
        }
        // Push backedge onto the bracket list [line:25].
        let bracket =
            ControlEquivalenceBracket { direction, recent_class: Self::INVALID_CLASS, recent_size: 0, from, to };
        ListControlEquivalenceBracket::push_back(
            Self::get_bracket_list(this, from) as *mut ListControlEquivalenceBracket,
            &raw const bracket,
        );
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
    pub unsafe fn run_undirected_dfs(this: *mut Self, exit: *mut Node) {
        rt::scoped!(ZoneStack<DFSStackEntry>, stack = ZoneStack::<DFSStackEntry>::new((*this).zone));
        Self::dfs_push(this, &raw mut stack, exit, ptr::null_mut(), DFSDirection::InputDirection);
        Self::visit_pre(this, exit);
        while !stack::<DFSStackEntry, ZoneDeque<DFSStackEntry>>::empty(&raw const stack.base) {
            // Undirected depth-first backwards traversal.
            let entry = stack::top_mut_2::<9>(&raw mut stack.base);
            let node = (*entry).node;
            if matches!((*entry).direction, DFSDirection::InputDirection) {
                if (*entry).input.ne(InputEdges::end(&Node::input_edges(node))) {
                    let edge = (*entry).input.deref();
                    let input = edge.to();
                    InputEdgesIterator::inc(&raw mut (*entry).input);
                    if NodeProperties::is_control_edge(edge) {
                        // Visit next control input.
                        if !Self::participates(this, input) {
                            continue;
                        }
                        if (*Self::get_data(this, input)).visited() {
                            continue;
                        }
                        if (*Self::get_data(this, input)).on_stack() {
                            // Found backedge if input is on stack.
                            if input != (*entry).parent_node {
                                Self::visit_backedge(this, node, input, DFSDirection::InputDirection);
                            }
                        } else {
                            // Push input onto stack.
                            Self::dfs_push(this, &raw mut stack, input, node, DFSDirection::InputDirection);
                            Self::visit_pre(this, input);
                        }
                    }
                    continue;
                }
                if (*entry).use_.ne(Node::use_edges(node).end()) {
                    // Switch direction to uses.
                    (*entry).direction = DFSDirection::UseDirection;
                    Self::visit_mid(this, node, DFSDirection::InputDirection);
                    continue;
                }
            }
            if matches!((*entry).direction, DFSDirection::UseDirection) {
                if (*entry).use_.ne(Node::use_edges(node).end()) {
                    let edge = (*entry).use_.deref();
                    let use_ = edge.from();
                    UseEdgesIterator::inc(&raw mut (*entry).use_);
                    if NodeProperties::is_control_edge(edge) {
                        // Visit next control use.
                        if !Self::participates(this, use_) {
                            continue;
                        }
                        if (*Self::get_data(this, use_)).visited() {
                            continue;
                        }
                        if (*Self::get_data(this, use_)).on_stack() {
                            // Found backedge if use is on stack.
                            if use_ != (*entry).parent_node {
                                Self::visit_backedge(this, node, use_, DFSDirection::UseDirection);
                            }
                        } else {
                            // Push use onto stack.
                            Self::dfs_push(this, &raw mut stack, use_, node, DFSDirection::UseDirection);
                            Self::visit_pre(this, use_);
                        }
                    }
                    continue;
                }
                if (*entry).input.ne(InputEdges::end(&Node::input_edges(node))) {
                    // Switch direction to inputs.
                    (*entry).direction = DFSDirection::InputDirection;
                    Self::visit_mid(this, node, DFSDirection::UseDirection);
                    continue;
                }
            }
            // Pop node from stack when done with all inputs and uses.
            rt::dcheck!((*entry).input.eq(InputEdges::end(&Node::input_edges(node))));
            rt::dcheck!((*entry).use_.eq(Node::use_edges(node).end()));
            Self::visit_post(this, node, (*entry).parent_node, (*entry).direction);
            Self::dfs_pop(this, &raw mut stack, node);
        }
    }

    pub unsafe fn determine_participation_enqueue(this: *mut Self, queue: *mut ZoneQueue<*mut Node>, node: *mut Node) {
        if !Self::participates(this, node) {
            Self::allocate_data(this, node);
            queue::<*mut Node, NodeDeque>::push_copy(queue as *mut queue<*mut Node, NodeDeque>, &raw const node);
        }
    }

    pub unsafe fn determine_participation(this: *mut Self, exit: *mut Node) {
        rt::scoped!(ZoneQueue<*mut Node>, queue = ZoneQueue::<*mut Node>::new((*this).zone));
        Self::determine_participation_enqueue(this, &raw mut queue, exit);
        while !queue::<*mut Node, NodeDeque>::empty(&raw const queue.base) {
            // Breadth-first backwards traversal.
            let node = *queue::<*mut Node, NodeDeque>::front(&raw mut queue.base);
            queue::<*mut Node, NodeDeque>::pop::<64>(&raw mut queue.base);
            let max = NodeProperties::past_control_index(node);
            let mut i = NodeProperties::first_control_index(node);
            while i < max {
                Self::determine_participation_enqueue(this, &raw mut queue, Node::input_at(node, i));
                i += 1;
            }
        }
    }

    /// Mutates the DFS stack by pushing an entry.
    pub unsafe fn dfs_push(
        this: *mut Self,
        stack: *mut ZoneStack<DFSStackEntry>,
        node: *mut Node,
        from: *mut Node,
        dir: DFSDirection,
    ) {
        rt::dcheck!(Self::participates(this, node));
        rt::dcheck!(!{
            let o_1 = Self::get_data(this, node);
            (*o_1).visited()
        });
        (*Self::get_data(this, node)).set_on_stack(true);
        let input = InputEdges::begin(&Node::input_edges(node));
        let use_ = Node::use_edges(node).begin();
        stack::push_move_2::<9>(
            stack as *mut stack<DFSStackEntry, ZoneDeque<DFSStackEntry>>,
            &mut DFSStackEntry { direction: dir, input, use_, parent_node: from, node },
        );
    }

    /// Mutates the DFS stack by popping an entry.
    pub unsafe fn dfs_pop(this: *mut Self, stack: *mut ZoneStack<DFSStackEntry>, node: *mut Node) {
        // DCHECK_EQ(stack.top().node, node);
        (*Self::get_data(this, node)).set_on_stack(false);
        (*Self::get_data(this, node)).set_visited(true);
        stack::<DFSStackEntry, ZoneDeque<DFSStackEntry>>::pop::<9>(
            stack as *mut stack<DFSStackEntry, ZoneDeque<DFSStackEntry>>,
        );
    }

    pub unsafe fn bracket_list_delete(
        this: *mut Self,
        blist: *mut ZoneLinkedList<ControlEquivalenceBracket>,
        to: *mut Node,
        direction: DFSDirection,
    ) {
        // TODO(turbofan): Optimize this to avoid linear search.
        // nop
        let mut i = ListControlEquivalenceBracket::begin(blist as *mut ListControlEquivalenceBracket);
        while ne(i, ListControlEquivalenceBracket::end(blist as *mut ListControlEquivalenceBracket)) {
            if (*i.arrow()).to == to && (*i.arrow()).direction != direction {
                if FlagValues::TRACE_TURBO_CEQ.to_value() {
                    printf(
                        c"  BList erased: {%d->%d}\n".as_ptr(),
                        rt::va!(Node::id((*i.arrow()).from), Node::id((*i.arrow()).to)),
                    );
                }
                i = ListControlEquivalenceBracket::erase(
                    blist as *mut ListControlEquivalenceBracket,
                    __list_const_iterator::from___list_iterator(i),
                );
            } else {
                __list_iterator::inc(&raw mut i);
            }
        }
    }

    pub unsafe fn bracket_list_trace(this: *mut Self, blist: *mut ZoneLinkedList<ControlEquivalenceBracket>) {
        if FlagValues::TRACE_TURBO_CEQ.to_value() {
            if FlagValues::TRACE_TURBO_CEQ.to_value() {
                printf(c"  BList: ".as_ptr(), rt::va!());
            }
            let mut begin = ListControlEquivalenceBracket::begin(blist as *mut ListControlEquivalenceBracket);
            let end = ListControlEquivalenceBracket::end(blist as *mut ListControlEquivalenceBracket);
            while ne(begin, end) {
                let bracket = *begin.deref();
                if FlagValues::TRACE_TURBO_CEQ.to_value() {
                    printf(c"{%d->%d} ".as_ptr(), rt::va!(Node::id(bracket.from), Node::id(bracket.to)));
                }
                __list_iterator::inc(&raw mut begin);
            }
            if FlagValues::TRACE_TURBO_CEQ.to_value() {
                printf(c"\n".as_ptr(), rt::va!());
            }
        }
    }
}
