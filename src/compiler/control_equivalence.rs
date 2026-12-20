// Copyright 2014 the V8 project authors. All rights reserved.
// Copyright 2015 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/control-equivalence.cc, src/compiler/control-equivalence.h

use crate::lib::list::{__Cr_op_ne_T_T_62e59, __list_const_iterator, __list_iterator, list_Bracket_ZoneAllocator_Bracket};
use crate::lib::queue::queue_Node_ptr_ZoneDeque_Node_ptr;
use crate::lib::stack::stack_DFSStackEntry_9771;
use crate::src::compiler::node::{Node, Node_InputEdges, Node_InputEdges_iterator, Node_UseEdges_iterator};
use crate::src::compiler::node_properties::NodeProperties;
use crate::src::compiler::operator::Operator;
use crate::src::compiler::turbofan_graph::TFGraph;
use crate::src::flags::flags::FlagValues;
use crate::src::utils::utils::PrintF;
use crate::src::zone::zone::Zone;
use crate::src::zone::zone_containers::{ZoneLinkedList, ZoneQueue, ZoneStack, ZoneVector};

impl ControlEquivalence {
    /// Run the main algorithm starting from the {exit} control node. This causes
    /// the following iterations over control edges of the graph:
    ///  1) A breadth-first backwards traversal to determine the set of nodes that
    ///     participate in the next step. Takes O(E) time and O(N) space.
    ///  2) An undirected depth-first backwards traversal that determines class
    ///     numbers for all participating nodes. Takes O(E) time and O(N) space.
    pub unsafe fn Run(this: *mut Self, exit: *mut Node) {
        if !Self::Participates(this, exit) || Self::GetClass(this, exit) == Self::kInvalidClass {
            Self::DetermineParticipation(this, exit);
            Self::RunUndirectedDFS(this, exit);
        }
    }

    /// Called at pre-visit during DFS walk.
    pub unsafe fn VisitPre(this: *mut Self, node: *mut Node) {
        if FlagValues::trace_turbo_ceq.to_bool() {
            PrintF(c"CEQ: Pre-visit of #%d:%s\n".as_ptr(), rt::va!(Node::id(node), Operator::mnemonic(Node::op(node))));
        }
    }

    /// Called at mid-visit during DFS walk.
    pub unsafe fn VisitMid(this: *mut Self, node: *mut Node, direction: ControlEquivalence_DFSDirection) {
        if FlagValues::trace_turbo_ceq.to_bool() {
            PrintF(c"CEQ: Mid-visit of #%d:%s\n".as_ptr(), rt::va!(Node::id(node), Operator::mnemonic(Node::op(node))));
        }
        let blist = Self::GetBracketList(this, node);
        // Remove brackets pointing to this node [line:19].
        Self::BracketListDelete(this, blist, node, direction);
        // Potentially introduce artificial dependency from start to end.
        if list_Bracket_ZoneAllocator_Bracket::empty(blist as *const list_Bracket_ZoneAllocator_Bracket) {
            Self::VisitBackedge(this, node, TFGraph::end((*this).graph_), Self::kInputDirection);
        }
        // Potentially start a new equivalence class [line:37].
        Self::BracketListTRACE(this, blist);
        let recent = list_Bracket_ZoneAllocator_Bracket::back(blist as *mut list_Bracket_ZoneAllocator_Bracket);
        if (*recent).recent_size
            != list_Bracket_ZoneAllocator_Bracket::size(blist as *const list_Bracket_ZoneAllocator_Bracket)
        {
            (*recent).recent_size =
                list_Bracket_ZoneAllocator_Bracket::size(blist as *const list_Bracket_ZoneAllocator_Bracket);
            (*recent).recent_class = Self::NewClassNumber(this) as usize;
        }
        // Assign equivalence class to node.
        Self::SetClass(this, node, (*recent).recent_class);
        if FlagValues::trace_turbo_ceq.to_bool() {
            PrintF(c"  Assigned class number is %zu\n".as_ptr(), rt::va!(Self::GetClass(this, node)));
        }
    }

    /// Called at post-visit during DFS walk.
    pub unsafe fn VisitPost(
        this: *mut Self,
        node: *mut Node,
        parent_node: *mut Node,
        direction: ControlEquivalence_DFSDirection,
    ) {
        if FlagValues::trace_turbo_ceq.to_bool() {
            PrintF(
                c"CEQ: Post-visit of #%d:%s\n".as_ptr(),
                rt::va!(Node::id(node), Operator::mnemonic(Node::op(node))),
            );
        }
        let blist = Self::GetBracketList(this, node);
        // Remove brackets pointing to this node [line:19].
        Self::BracketListDelete(this, blist, node, direction);
        // Propagate bracket list up the DFS tree [line:13].
        if !parent_node.is_null() {
            let parent_blist = Self::GetBracketList(this, parent_node);
            list_Bracket_ZoneAllocator_Bracket::splice(
                parent_blist as *mut list_Bracket_ZoneAllocator_Bracket,
                __list_const_iterator::<ControlEquivalence_Bracket>::__Cr_new_T_0113b(
                    list_Bracket_ZoneAllocator_Bracket::end(parent_blist as *mut list_Bracket_ZoneAllocator_Bracket),
                ),
                blist as *mut list_Bracket_ZoneAllocator_Bracket,
            );
        }
    }

    /// Called when hitting a back edge in the DFS walk.
    pub unsafe fn VisitBackedge(
        this: *mut Self,
        from: *mut Node,
        to: *mut Node,
        direction: ControlEquivalence_DFSDirection,
    ) {
        if FlagValues::trace_turbo_ceq.to_bool() {
            PrintF(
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
            ControlEquivalence_Bracket { direction, recent_class: Self::kInvalidClass, recent_size: 0, from, to };
        list_Bracket_ZoneAllocator_Bracket::push_back_Bracket_ref(
            Self::GetBracketList(this, from) as *mut list_Bracket_ZoneAllocator_Bracket,
            &raw const bracket,
        );
    }

    /// Performs and undirected DFS walk of the graph. Conceptually all nodes are
    /// expanded, splitting "input" and "use" out into separate nodes. During the
    /// traversal, edges towards the representative nodes are preferred.
    ///
    ///   \ /        - Pre-visit: When N1 is visited in direction D the preferred
    ///    x   N1      edge towards N is taken next, calling VisitPre(N).
    ///    |         - Mid-visit: After all edges out of N2 in direction D have
    ///    |   N       been visited, we switch the direction and start considering
    ///    |           edges out of N1 now, and we call VisitMid(N).
    ///    x   N2    - Post-visit: After all edges out of N1 in direction opposite
    ///   / \          to D have been visited, we pop N and call VisitPost(N).
    ///
    /// This will yield a true spanning tree (without cross or forward edges) and
    /// also discover proper back edges in both directions.
    pub unsafe fn RunUndirectedDFS(this: *mut Self, exit: *mut Node) {
        let mut stack = ZoneStack::<ControlEquivalence_DFSStackEntry>::new((*this).zone_);
        let _stack = rt::guard(&raw mut stack);
        Self::DFSPush(this, &raw mut stack, exit, std::ptr::null_mut::<Node>(), Self::kInputDirection);
        Self::VisitPre(this, exit);
        while !stack_DFSStackEntry_9771::__Cr_empty_const_c3bf3(&raw const stack.base) {
            // Undirected depth-first backwards traversal.
            let entry = stack_DFSStackEntry_9771::__Cr_top_ce181::<9>(&raw mut stack.base);
            let node = (*entry).node;
            if (*entry).direction == Self::kInputDirection {
                if (*entry).input.op_ne(Node_InputEdges::end(&Node::input_edges(node))) {
                    let edge = (*entry).input.op_deref();
                    let input = edge.to();
                    Node_InputEdges_iterator::op_inc(&raw mut (*entry).input);
                    if NodeProperties::IsControlEdge(edge) {
                        // Visit next control input.
                        if !Self::Participates(this, input) {
                            continue;
                        }
                        if (*Self::GetData(this, input)).visited() {
                            continue;
                        }
                        if (*Self::GetData(this, input)).on_stack() {
                            // Found backedge if input is on stack.
                            if input != (*entry).parent_node {
                                Self::VisitBackedge(this, node, input, Self::kInputDirection);
                            }
                        } else {
                            // Push input onto stack.
                            Self::DFSPush(this, &raw mut stack, input, node, Self::kInputDirection);
                            Self::VisitPre(this, input);
                        }
                    }
                    continue;
                }
                if (*entry).use_.op_ne(Node::use_edges(node).end()) {
                    // Switch direction to uses.
                    (*entry).direction = Self::kUseDirection;
                    Self::VisitMid(this, node, Self::kInputDirection);
                    continue;
                }
            }
            if (*entry).direction == Self::kUseDirection {
                if (*entry).use_.op_ne(Node::use_edges(node).end()) {
                    let edge = (*entry).use_.op_deref();
                    let use_ = edge.from();
                    Node_UseEdges_iterator::op_inc(&raw mut (*entry).use_);
                    if NodeProperties::IsControlEdge(edge) {
                        // Visit next control use.
                        if !Self::Participates(this, use_) {
                            continue;
                        }
                        if (*Self::GetData(this, use_)).visited() {
                            continue;
                        }
                        if (*Self::GetData(this, use_)).on_stack() {
                            // Found backedge if use is on stack.
                            if use_ != (*entry).parent_node {
                                Self::VisitBackedge(this, node, use_, Self::kUseDirection);
                            }
                        } else {
                            // Push use onto stack.
                            Self::DFSPush(this, &raw mut stack, use_, node, Self::kUseDirection);
                            Self::VisitPre(this, use_);
                        }
                    }
                    continue;
                }
                if (*entry).input.op_ne(Node_InputEdges::end(&Node::input_edges(node))) {
                    // Switch direction to inputs.
                    (*entry).direction = Self::kInputDirection;
                    Self::VisitMid(this, node, Self::kUseDirection);
                    continue;
                }
            }
            // Pop node from stack when done with all inputs and uses.
            Self::VisitPost(this, node, (*entry).parent_node, (*entry).direction);
            Self::DFSPop(this, &raw mut stack, node);
        }
    }

    pub unsafe fn DetermineParticipationEnqueue(this: *mut Self, queue: *mut ZoneQueue<*mut Node>, node: *mut Node) {
        if !Self::Participates(this, node) {
            Self::AllocateData(this, node);
            queue_Node_ptr_ZoneDeque_Node_ptr::__Cr_push_T_64019(
                queue as *mut queue_Node_ptr_ZoneDeque_Node_ptr,
                &raw const node,
            );
        }
    }

    pub unsafe fn DetermineParticipation(this: *mut Self, exit: *mut Node) {
        let mut queue = ZoneQueue::<*mut Node>::new((*this).zone_);
        let _queue = rt::guard(&raw mut queue);
        Self::DetermineParticipationEnqueue(this, &raw mut queue, exit);
        while !queue_Node_ptr_ZoneDeque_Node_ptr::__Cr_empty_const_58325(&raw const queue.base) {
            // Breadth-first backwards traversal.
            let node = *queue_Node_ptr_ZoneDeque_Node_ptr::__Cr_front_c336d::<64>(&raw mut queue.base);
            queue_Node_ptr_ZoneDeque_Node_ptr::__Cr_pop_d05ad::<64>(&raw mut queue.base);
            let max = NodeProperties::PastControlIndex(node);
            let mut i = NodeProperties::FirstControlIndex(node);
            while i < max {
                Self::DetermineParticipationEnqueue(this, &raw mut queue, Node::InputAt(node, i));
                i = i.wrapping_add(1);
            }
        }
    }

    /// Mutates the DFS stack by pushing an entry.
    pub unsafe fn DFSPush(
        this: *mut Self,
        stack: *mut ZoneStack<ControlEquivalence_DFSStackEntry>,
        node: *mut Node,
        from: *mut Node,
        dir: ControlEquivalence_DFSDirection,
    ) {
        (*Self::GetData(this, node)).set_on_stack(true);
        let input = Node_InputEdges::begin(&Node::input_edges(node));
        let use_ = Node::use_edges(node).begin();
        stack_DFSStackEntry_9771::__Cr_push_T_bdb95::<9>(
            stack as *mut stack_DFSStackEntry_9771,
            &mut ControlEquivalence_DFSStackEntry { direction: dir, input, use_, parent_node: from, node },
        );
    }

    /// Mutates the DFS stack by popping an entry.
    pub unsafe fn DFSPop(this: *mut Self, stack: *mut ZoneStack<ControlEquivalence_DFSStackEntry>, node: *mut Node) {
        (*Self::GetData(this, node)).set_on_stack(false);
        (*Self::GetData(this, node)).set_visited(true);
        stack_DFSStackEntry_9771::__Cr_pop_ab3a7::<9>(stack as *mut stack_DFSStackEntry_9771);
    }

    pub unsafe fn BracketListDelete(
        this: *mut Self,
        blist: *mut ZoneLinkedList<ControlEquivalence_Bracket>,
        to: *mut Node,
        direction: ControlEquivalence_DFSDirection,
    ) {
        // TODO(turbofan): Optimize this to avoid linear search.
        // nop
        let mut i = list_Bracket_ZoneAllocator_Bracket::begin(blist as *mut list_Bracket_ZoneAllocator_Bracket);
        while __Cr_op_ne_T_T_62e59::<ControlEquivalence_Bracket>(
            i,
            list_Bracket_ZoneAllocator_Bracket::end(blist as *mut list_Bracket_ZoneAllocator_Bracket),
        ) {
            if (*i.op_arrow()).to == to && (*i.op_arrow()).direction != direction {
                if FlagValues::trace_turbo_ceq.to_bool() {
                    PrintF(
                        c"  BList erased: {%d->%d}\n".as_ptr(),
                        rt::va!(Node::id((*i.op_arrow()).from), Node::id((*i.op_arrow()).to)),
                    );
                }
                i = list_Bracket_ZoneAllocator_Bracket::erase(
                    blist as *mut list_Bracket_ZoneAllocator_Bracket,
                    __list_const_iterator::<ControlEquivalence_Bracket>::__Cr_new_T_0113b(i),
                );
            } else {
                __list_iterator::<ControlEquivalence_Bracket>::op_inc(&raw mut i);
            }
        }
    }

    pub unsafe fn BracketListTRACE(this: *mut Self, blist: *mut ZoneLinkedList<ControlEquivalence_Bracket>) {
        if FlagValues::trace_turbo_ceq.to_bool() {
            if FlagValues::trace_turbo_ceq.to_bool() {
                PrintF(c"  BList: ".as_ptr(), rt::va!());
            }
            let mut begin_1 =
                list_Bracket_ZoneAllocator_Bracket::begin(blist as *mut list_Bracket_ZoneAllocator_Bracket);
            let end_1 = list_Bracket_ZoneAllocator_Bracket::end(blist as *mut list_Bracket_ZoneAllocator_Bracket);
            while __Cr_op_ne_T_T_62e59::<ControlEquivalence_Bracket>(begin_1, end_1) {
                let bracket = *begin_1.op_deref();
                if FlagValues::trace_turbo_ceq.to_bool() {
                    PrintF(c"{%d->%d} ".as_ptr(), rt::va!(Node::id(bracket.from), Node::id(bracket.to)));
                }
                __list_iterator::<ControlEquivalence_Bracket>::op_inc(&raw mut begin_1);
            }
            if FlagValues::trace_turbo_ceq.to_bool() {
                PrintF(c"\n".as_ptr(), rt::va!());
            }
        }
    }
}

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
    pub zone_: *mut Zone,
    pub graph_: *mut TFGraph,
    /// Generates new DFS pre-order numbers on demand.
    pub dfs_number_: i32,
    /// Generates new equivalence class numbers on demand.
    pub class_number_: i32,
    /// Per-node data stored as a side-table.
    pub node_data_: ZoneVector<*mut ControlEquivalence_NodeData>,
}

impl ControlEquivalence {
    #[inline]
    pub unsafe fn new(zone: *mut Zone, graph: *mut TFGraph) -> Self {
        Self {
            zone_: zone,
            graph_: graph,
            dfs_number_: 0,
            class_number_: 1,
            node_data_: ZoneVector::<*mut ControlEquivalence_NodeData>::internal_new_usize_Zone_ptr_b8ab7(
                TFGraph::NodeCount(graph),
                zone,
            ),
        }
    }

    /// Retrieves a previously computed class number.
    #[inline]
    pub unsafe fn ClassOf(this: *mut Self, node: *mut Node) -> usize { Self::GetClass(this, node) }

    pub const kInvalidClass: usize = usize::MAX;
}

pub type ControlEquivalence_DFSDirection = u32;
impl ControlEquivalence {
    pub const kInputDirection: ControlEquivalence_DFSDirection = 0;
    pub const kUseDirection: ControlEquivalence_DFSDirection = 1;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ControlEquivalence_Bracket {
    /// Direction in which this bracket was added.
    pub direction: ControlEquivalence_DFSDirection,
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
pub struct ControlEquivalence_DFSStackEntry {
    /// Direction currently used in DFS walk.
    pub direction: ControlEquivalence_DFSDirection,
    /// Iterator used for "input" direction.
    pub input: Node_InputEdges_iterator,
    /// Iterator used for "use" direction.
    pub use_: Node_UseEdges_iterator,
    /// Parent node of entry during DFS walk.
    pub parent_node: *mut Node,
    /// Node that this stack entry belongs to.
    pub node: *mut Node,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ControlEquivalence_NodeData {
    /// Equivalence class number assigned to node.
    pub class_number: usize,
    /// List of brackets per node.
    pub blist: ZoneLinkedList<ControlEquivalence_Bracket>,
    pub bits: u8,
}

impl ControlEquivalence_NodeData {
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

impl ControlEquivalence_NodeData {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, zone: *mut Zone) {
        (*this).class_number = ControlEquivalence::kInvalidClass;
        ZoneLinkedList::<ControlEquivalence_Bracket>::ctor(&raw mut (*this).blist, zone);
        (*this).bits = 0;
    }
}

impl ControlEquivalence {
    #[inline]
    pub unsafe fn GetData(this: *mut Self, node: *mut Node) -> *mut ControlEquivalence_NodeData {
        let index = Node::id(node) as usize;
        if index >= ZoneVector::<*mut ControlEquivalence_NodeData>::size(&raw const (*this).node_data_) {
            ZoneVector::<*mut ControlEquivalence_NodeData>::internal_resize_usize_c82b9(
                &raw mut (*this).node_data_,
                index.wrapping_add(1),
            );
        }
        *ZoneVector::<*mut ControlEquivalence_NodeData>::op_index(&raw mut (*this).node_data_, index)
    }

    #[inline]
    pub unsafe fn AllocateData(this: *mut Self, node: *mut Node) {
        let index = Node::id(node) as usize;
        if index >= ZoneVector::<*mut ControlEquivalence_NodeData>::size(&raw const (*this).node_data_) {
            ZoneVector::<*mut ControlEquivalence_NodeData>::internal_resize_usize_c82b9(
                &raw mut (*this).node_data_,
                index.wrapping_add(1),
            );
        }
        *ZoneVector::<*mut ControlEquivalence_NodeData>::op_index(&raw mut (*this).node_data_, index) =
            Zone::New_NodeData((*this).zone_, (*this).zone_);
    }

    #[inline]
    pub unsafe fn NewClassNumber(this: *mut Self) -> i32 {
        let v_1 = (*this).class_number_;
        (*this).class_number_ = v_1.wrapping_add(1);
        v_1
    }

    #[inline]
    pub unsafe fn Participates(this: *mut Self, node: *mut Node) -> bool { !Self::GetData(this, node).is_null() }

    /// Accessors for the equivalence class stored within the per-node data.
    #[inline]
    pub unsafe fn GetClass(this: *mut Self, node: *mut Node) -> usize { (*Self::GetData(this, node)).class_number }

    #[inline]
    pub unsafe fn SetClass(this: *mut Self, node: *mut Node, number: usize) {
        (*Self::GetData(this, node)).class_number = number;
    }

    /// Accessors for the bracket list stored within the per-node data.
    #[inline]
    pub unsafe fn GetBracketList(this: *mut Self, node: *mut Node) -> *mut ZoneLinkedList<ControlEquivalence_Bracket> {
        &raw mut (*Self::GetData(this, node)).blist
    }
}
