// Copyright 2014 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/loop-analysis.cc, src/compiler/loop-analysis.h

use crate::builtin_definitions::builtin;
use crate::lib::__algorithm::count::count_const_Builtin_ptr_Builtin;
use crate::lib::__hash_table::{__Cr_op_ne_T_T_abc4b, __hash_const_iterator_8a8b};
use crate::lib::__iterator::access::{__Cr_begin_T_23_2e67b, __Cr_end_T_28_45b61};
use crate::lib::__vector::vector::__Cr_vector_Node_ptr_6063a;
use crate::lib::deque::__Cr_deque_ed089;
use crate::lib::unordered_set::unordered_set_Node_ptr_a740;
use crate::src::base::iterator::iterator_range;
use crate::src::base::logging::V8_Fatal;
use crate::src::builtins::builtins::Builtin;
use crate::src::codegen::tick_counter::TickCounter;
use crate::src::compiler::all_nodes::AllNodes;
use crate::src::compiler::common_operator::RelocatablePtrConstantInfo;
use crate::src::compiler::compiler_source_position_table::{SourcePositionTable, SourcePositionTable_Scope};
use crate::src::compiler::node::{
    Node, Node_InputEdges, Node_InputEdges_iterator, Node_UseEdges_iterator, Node_Uses_const_iterator,
};
use crate::src::compiler::node_marker::NodeMarker;
use crate::src::compiler::node_origin_table::{NodeOriginTable, NodeOriginTable_Scope};
use crate::src::compiler::node_properties::NodeProperties;
use crate::src::compiler::opcodes::IrOpcode;
use crate::src::compiler::operator::{OpParameter, Operator, compiler_OpEqualTo_686cf, compiler_OpHash_b52b5};
use crate::src::compiler::turbofan_graph::TFGraph;
use crate::src::flags::flags::FlagValues;
use crate::src::utils::utils::PrintF;
use crate::src::zone::zone::Zone;
use crate::src::zone::zone_containers::{ZoneDeque, ZoneUnorderedSet_Node_ptr, ZoneVector};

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
    pub loop_: *mut LoopTree_Loop,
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
    pub zone_: *mut Zone,
    pub end_: *mut Node,
    pub queue_: ZoneDeque<*mut Node>,
    pub queued_: NodeMarker<bool>,
    pub info_: ZoneVector<NodeInfo>,
    pub loops_: ZoneVector<TempLoopInfo>,
    pub loop_num_: ZoneVector<i32>,
    pub loop_tree_: *mut LoopTree,
    pub loops_found_: i32,
    pub width_: i32,
    pub backward_: *mut u32,
    pub forward_: *mut u32,
    pub tick_counter_: *mut TickCounter,
}

impl rt::Destroy for LoopFinderImpl {
    #[inline(always)]
    unsafe fn destroy(this: *mut LoopFinderImpl) { LoopFinderImpl::dtor(this) }
}

impl LoopFinderImpl {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { ZoneDeque::<*mut Node>::dtor::<64, 64>(&raw mut (*this).queue_); }

    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        graph: *mut TFGraph,
        loop_tree: *mut LoopTree,
        tick_counter: *mut TickCounter,
        zone: *mut Zone,
    ) {
        (*this).zone_ = zone;
        (*this).end_ = TFGraph::end(graph);
        (*this).queue_ = ZoneDeque::<*mut Node>::new_Zone_ptr(zone);
        NodeMarker::<bool>::ctor(&raw mut (*this).queued_, graph, 2);
        (*this).info_ = ZoneVector::<NodeInfo>::new_usize_T_Zone_ptr(
            TFGraph::NodeCount(graph),
            NodeInfo {
                node: std::ptr::null_mut::<Node>(),
                next: std::ptr::null_mut::<NodeInfo>(),
                backwards_visited: false,
            },
            zone,
        );
        (*this).loops_ = ZoneVector::<TempLoopInfo>::new(zone);
        (*this).loop_num_ = ZoneVector::<i32>::new_usize_T_Zone_ptr(TFGraph::NodeCount(graph), -1, zone);
        (*this).loop_tree_ = loop_tree;
        (*this).loops_found_ = 0;
        (*this).width_ = 0;
        (*this).backward_ = std::ptr::null_mut::<u32>();
        (*this).forward_ = std::ptr::null_mut::<u32>();
        (*this).tick_counter_ = tick_counter;
    }

    #[inline]
    pub unsafe fn Run(this: *mut Self) {
        Self::PropagateBackward(this);
        Self::PropagateForward(this);
        Self::FinishLoopTree(this);
    }

    #[inline]
    pub unsafe fn Print(this: *mut Self) {
        // Print out the results.
        for ni in rt::each(
            ZoneVector::<NodeInfo>::begin(&raw mut (*this).info_),
            ZoneVector::<NodeInfo>::end(&raw mut (*this).info_),
        ) {
            if (*ni).node.is_null() {
                continue;
            }
            let mut i: i32 = 1;
            while i <= (*this).loops_found_ {
                let index = (Node::id((*ni).node) as i32).wrapping_mul((*this).width_).wrapping_add(i >> 5);
                let marked_forward =
                    (*(*this).forward_.offset(index as isize) & 1u32.wrapping_shl((i & 0x1F) as u32)) != 0;
                let marked_backward =
                    (*(*this).backward_.offset(index as isize) & 1u32.wrapping_shl((i & 0x1F) as u32)) != 0;
                if marked_forward && marked_backward {
                    PrintF(c"X".as_ptr(), rt::va!());
                } else if marked_forward {
                    PrintF(c">".as_ptr(), rt::va!());
                } else if marked_backward {
                    PrintF(c"<".as_ptr(), rt::va!());
                } else {
                    PrintF(c" ".as_ptr(), rt::va!());
                }
                i = i.wrapping_add(1);
            }
            PrintF(c" #%d:%s\n".as_ptr(), rt::va!(Node::id((*ni).node), Operator::mnemonic(Node::op((*ni).node))));
        }
        let mut i: i32 = 0;
        for li in rt::each(
            ZoneVector::<TempLoopInfo>::begin(&raw mut (*this).loops_),
            ZoneVector::<TempLoopInfo>::end(&raw mut (*this).loops_),
        ) {
            PrintF(c"Loop %d headed at #%d\n".as_ptr(), rt::va!(i, Node::id((*li).header)));
            i = i.wrapping_add(1);
        }
        for loop_ in rt::values(
            ZoneVector::<*mut LoopTree_Loop>::begin(&raw mut (*(*this).loop_tree_).outer_loops_),
            ZoneVector::<*mut LoopTree_Loop>::end(&raw mut (*(*this).loop_tree_).outer_loops_),
        ) {
            Self::PrintLoop(this, loop_);
        }
    }

    #[inline]
    pub unsafe fn num_nodes(this: *mut Self) -> i32 {
        ZoneVector::<i32>::size(&raw const (*(*this).loop_tree_).node_to_loop_num_) as i32
    }

    /// Tb = Tb | (Fb - loop_filter)
    #[inline]
    pub unsafe fn PropagateBackwardMarks(this: *mut Self, from: *mut Node, to: *mut Node, loop_filter: i32) -> bool {
        if from == to {
            return false;
        }
        let fp = (*this).backward_.offset(Node::id(from).wrapping_mul((*this).width_ as u32) as isize);
        let tp = (*this).backward_.offset(Node::id(to).wrapping_mul((*this).width_ as u32) as isize);
        let mut change = false;
        let mut i: i32 = 0;
        while i < (*this).width_ {
            let mask: u32 =
                if i == loop_filter >> 5 { !1u32.wrapping_shl((loop_filter & 0x1F) as u32) } else { 0xFFFFFFFF };
            let prev = *tp.offset(i as isize);
            let next = prev | (*fp.offset(i as isize) & mask);
            *tp.offset(i as isize) = next;
            if !change && prev != next {
                change = true;
            }
            i = i.wrapping_add(1);
        }
        change
    }

    /// Tb = Tb | B
    #[inline]
    pub unsafe fn SetBackwardMark(this: *mut Self, to: *mut Node, loop_num: i32) -> bool {
        let tp = (*this)
            .backward_
            .offset(Node::id(to).wrapping_mul((*this).width_ as u32).wrapping_add((loop_num >> 5) as u32) as isize);
        let prev = *tp.add(0);
        let next = prev | 1u32.wrapping_shl((loop_num & 0x1F) as u32);
        *tp.add(0) = next;
        next != prev
    }

    /// Tf = Tf | B
    #[inline]
    pub unsafe fn SetForwardMark(this: *mut Self, to: *mut Node, loop_num: i32) -> bool {
        let tp = (*this)
            .forward_
            .offset(Node::id(to).wrapping_mul((*this).width_ as u32).wrapping_add((loop_num >> 5) as u32) as isize);
        let prev = *tp.add(0);
        let next = prev | 1u32.wrapping_shl((loop_num & 0x1F) as u32);
        *tp.add(0) = next;
        next != prev
    }

    /// Tf = Tf | (Ff & Tb)
    #[inline]
    pub unsafe fn PropagateForwardMarks(this: *mut Self, from: *mut Node, to: *mut Node) -> bool {
        if from == to {
            return false;
        }
        let mut change = false;
        let findex = (Node::id(from) as i32).wrapping_mul((*this).width_);
        let tindex = (Node::id(to) as i32).wrapping_mul((*this).width_);
        let mut i: i32 = 0;
        while i < (*this).width_ {
            let marks = *(*this).backward_.offset(tindex.wrapping_add(i) as isize)
                & *(*this).forward_.offset(findex.wrapping_add(i) as isize);
            let prev = *(*this).forward_.offset(tindex.wrapping_add(i) as isize);
            let next = prev | marks;
            *(*this).forward_.offset(tindex.wrapping_add(i) as isize) = next;
            if !change && prev != next {
                change = true;
            }
            i = i.wrapping_add(1);
        }
        change
    }

    #[inline]
    pub unsafe fn IsInLoop(this: *mut Self, node: *mut Node, loop_num: i32) -> bool {
        let offset = (Node::id(node) as i32).wrapping_mul((*this).width_).wrapping_add(loop_num >> 5);
        (*(*this).backward_.offset(offset as isize)
            & *(*this).forward_.offset(offset as isize)
            & 1u32.wrapping_shl((loop_num & 0x1F) as u32))
            != 0
    }

    /// Propagate marks backward from loop headers.
    #[inline]
    pub unsafe fn PropagateBackward(this: *mut Self) {
        Self::ResizeBackwardMarks(this);
        Self::SetBackwardMark(this, (*this).end_, 0);
        Self::Queue(this, (*this).end_);
        while !__Cr_deque_ed089::<*mut Node>::empty(&raw const (*this).queue_.base) {
            TickCounter::TickAndMaybeEnterSafepoint((*this).tick_counter_);
            let node = *__Cr_deque_ed089::<*mut Node>::front::<64>(&raw mut (*this).queue_.base);
            (*Self::info(this, node)).backwards_visited = true;
            __Cr_deque_ed089::<*mut Node>::pop_front::<64>(&raw mut (*this).queue_.base);
            NodeMarker::<bool>::Set(&raw mut (*this).queued_, node, false);
            let mut loop_num: i32 = -1;
            // Setup loop headers first.
            if Node::opcode(node) == IrOpcode::kLoop {
                // found the loop node first.
                loop_num = Self::CreateLoopInfo(this, node);
            } else if NodeProperties::IsPhi(node) {
                // found a phi first.
                let merge = Node::InputAt(node, Node::InputCount(node).wrapping_sub(1));
                if Node::opcode(merge) == IrOpcode::kLoop {
                    loop_num = Self::CreateLoopInfo(this, merge);
                }
            } else if Node::opcode(node) == IrOpcode::kLoopExit {
                // Intentionally ignore return value. Loop exit node marks
                // are propagated normally.
                Self::CreateLoopInfo(this, Node::InputAt(node, 1));
            } else if Node::opcode(node) == IrOpcode::kLoopExitValue || Node::opcode(node) == IrOpcode::kLoopExitEffect
            {
                let loop_exit = NodeProperties::GetControlInput(node, 0);
                // Intentionally ignore return value. Loop exit node marks
                // are propagated normally.
                Self::CreateLoopInfo(this, Node::InputAt(loop_exit, 1));
            }
            // Propagate marks backwards from this node.
            let mut i: i32 = 0;
            while i < Node::InputCount(node) {
                let input = Node::InputAt(node, i);
                if Self::IsBackedge(this, node, i) {
                    // Only propagate the loop mark on backedges.
                    if Self::SetBackwardMark(this, input, loop_num) || !(*Self::info(this, input)).backwards_visited {
                        Self::Queue(this, input);
                    }
                } else {
                    // Entry or normal edge. Propagate all marks except loop_num.
                    // TODO(manoskouk): Add test that needs backwards_visited to function
                    // correctly, probably using wasm loop unrolling when it is available.
                    if Self::PropagateBackwardMarks(this, node, input, loop_num)
                        || !(*Self::info(this, input)).backwards_visited
                    {
                        Self::Queue(this, input);
                    }
                }
                i = i.wrapping_add(1);
            }
        }
    }

    /// Make a new loop if necessary for the given node.
    #[inline]
    pub unsafe fn CreateLoopInfo(this: *mut Self, node: *mut Node) -> i32 {
        let mut loop_num = Self::LoopNum(this, node);
        if loop_num > 0 {
            return loop_num;
        }
        (*this).loops_found_ = (*this).loops_found_.wrapping_add(1);
        loop_num = (*this).loops_found_;
        if loop_num >> 5 >= (*this).width_ {
            Self::ResizeBackwardMarks(this);
        }
        // Create a new loop.
        ZoneVector::<TempLoopInfo>::internal_push_back_T_ed28d(
            &raw mut (*this).loops_,
            &mut TempLoopInfo {
                header: node,
                header_list: std::ptr::null_mut::<NodeInfo>(),
                exit_list: std::ptr::null_mut::<NodeInfo>(),
                body_list: std::ptr::null_mut::<NodeInfo>(),
                loop_: std::ptr::null_mut::<LoopTree_Loop>(),
            },
        );
        LoopTree::NewLoop((*this).loop_tree_);
        Self::SetLoopMarkForLoopHeader(this, node, loop_num);
        loop_num
    }

    #[inline]
    pub unsafe fn SetLoopMark(this: *mut Self, node: *mut Node, loop_num: i32) {
        Self::info(this, node); // create the NodeInfo
        Self::SetBackwardMark(this, node, loop_num);
        *ZoneVector::<i32>::op_index(&raw mut (*(*this).loop_tree_).node_to_loop_num_, Node::id(node) as usize) =
            loop_num;
    }

    #[inline]
    pub unsafe fn SetLoopMarkForLoopHeader(this: *mut Self, node: *mut Node, loop_num: i32) {
        Self::SetLoopMark(this, node, loop_num);
        let range_1 = Node::uses(node);
        let mut begin_1 = range_1.begin();
        let end_1 = range_1.end();
        while begin_1.op_ne(end_1) {
            'next: {
                let use_ = begin_1.op_deref();
                if NodeProperties::IsPhi(use_) {
                    Self::SetLoopMark(this, use_, loop_num);
                }
                // Do not keep the loop alive if it does not have any backedges.
                if Node::InputCount(node) <= 1 {
                    break 'next;
                }
                if Node::opcode(use_) == IrOpcode::kLoopExit {
                    Self::SetLoopMark(this, use_, loop_num);
                    let range_2 = Node::uses(use_);
                    let mut begin_2 = range_2.begin();
                    let end_2 = range_2.end();
                    while begin_2.op_ne(end_2) {
                        let exit_use = begin_2.op_deref();
                        if Node::opcode(exit_use) == IrOpcode::kLoopExitValue
                            || Node::opcode(exit_use) == IrOpcode::kLoopExitEffect
                        {
                            Self::SetLoopMark(this, exit_use, loop_num);
                        }
                        Node_Uses_const_iterator::op_inc(&raw mut begin_2);
                    }
                }
            }
            Node_Uses_const_iterator::op_inc(&raw mut begin_1);
        }
    }

    #[inline]
    pub unsafe fn ResizeBackwardMarks(this: *mut Self) {
        let new_width = (*this).width_.wrapping_add(1);
        let max = Self::num_nodes(this);
        let new_backward = Zone::AllocateArray::<u32>((*this).zone_, new_width.wrapping_mul(max) as usize);
        rt::memset(
            new_backward as *mut rt::c_void,
            0i32,
            (new_width.wrapping_mul(max) as usize).wrapping_mul(size_of::<u32>()),
        );
        if (*this).width_ > 0 {
            // copy old matrix data.
            for i in 0..max {
                let np = new_backward.offset(i.wrapping_mul(new_width) as isize);
                let op = (*this).backward_.offset(i.wrapping_mul((*this).width_) as isize);
                let mut j: i32 = 0;
                while j < (*this).width_ {
                    *np.offset(j as isize) = *op.offset(j as isize);
                    j = j.wrapping_add(1);
                }
            }
        }
        (*this).width_ = new_width;
        (*this).backward_ = new_backward;
    }

    #[inline]
    pub unsafe fn ResizeForwardMarks(this: *mut Self) {
        let max = Self::num_nodes(this);
        (*this).forward_ = Zone::AllocateArray::<u32>((*this).zone_, (*this).width_.wrapping_mul(max) as usize);
        rt::memset(
            (*this).forward_ as *mut rt::c_void,
            0i32,
            ((*this).width_.wrapping_mul(max) as usize).wrapping_mul(size_of::<u32>()),
        );
    }

    /// Propagate marks forward from loops.
    #[inline]
    pub unsafe fn PropagateForward(this: *mut Self) {
        Self::ResizeForwardMarks(this);
        for li in rt::each(
            ZoneVector::<TempLoopInfo>::begin(&raw mut (*this).loops_),
            ZoneVector::<TempLoopInfo>::end(&raw mut (*this).loops_),
        ) {
            Self::SetForwardMark(this, (*li).header, Self::LoopNum(this, (*li).header));
            Self::Queue(this, (*li).header);
        }
        // Propagate forward on paths that were backward reachable from backedges.
        while !__Cr_deque_ed089::<*mut Node>::empty(&raw const (*this).queue_.base) {
            TickCounter::TickAndMaybeEnterSafepoint((*this).tick_counter_);
            let node = *__Cr_deque_ed089::<*mut Node>::front::<64>(&raw mut (*this).queue_.base);
            __Cr_deque_ed089::<*mut Node>::pop_front::<64>(&raw mut (*this).queue_.base);
            NodeMarker::<bool>::Set(&raw mut (*this).queued_, node, false);
            let range_2 = Node::use_edges(node);
            let mut begin_2 = range_2.begin();
            let end_2 = range_2.end();
            while begin_2.op_ne(end_2) {
                let edge = begin_2.op_deref();
                let use_ = edge.from();
                if !Self::IsBackedge(this, use_, edge.index()) {
                    if Self::PropagateForwardMarks(this, node, use_) {
                        Self::Queue(this, use_);
                    }
                }
                Node_UseEdges_iterator::op_inc(&raw mut begin_2);
            }
        }
    }

    #[inline]
    pub unsafe fn IsLoopHeaderNode(this: *mut Self, node: *mut Node) -> bool {
        Node::opcode(node) == IrOpcode::kLoop || NodeProperties::IsPhi(node)
    }

    #[inline]
    pub unsafe fn IsBackedge(this: *mut Self, use_: *mut Node, index: i32) -> bool {
        if Self::LoopNum(this, use_) <= 0 {
            return false;
        }
        if NodeProperties::IsPhi(use_) {
            return index != NodeProperties::FirstControlIndex(use_) && index != kAssumedLoopEntryIndex;
        } else if Node::opcode(use_) == IrOpcode::kLoop {
            return index != kAssumedLoopEntryIndex;
        }
        false
    }

    #[inline]
    pub unsafe fn LoopNum(this: *mut Self, node: *mut Node) -> i32 {
        *ZoneVector::<i32>::op_index(&raw mut (*(*this).loop_tree_).node_to_loop_num_, Node::id(node) as usize)
    }

    #[inline]
    pub unsafe fn info(this: *mut Self, node: *mut Node) -> *mut NodeInfo {
        let i = ZoneVector::<NodeInfo>::op_index(&raw mut (*this).info_, Node::id(node) as usize);
        if (*i).node.is_null() {
            (*i).node = node;
        }
        i
    }

    #[inline]
    pub unsafe fn Queue(this: *mut Self, node: *mut Node) {
        if !NodeMarker::<bool>::compiler_Get_Node_ptr_4777c(&raw mut (*this).queued_, node) {
            __Cr_deque_ed089::<*mut Node>::__Cr_push_back_T_5aedd::<64>(&raw mut (*this).queue_.base, &raw const node);
            NodeMarker::<bool>::Set(&raw mut (*this).queued_, node, true);
        }
    }

    #[inline]
    pub unsafe fn AddNodeToLoop(this: *mut Self, node_info: *mut NodeInfo, loop_: *mut TempLoopInfo, loop_num: i32) {
        if Self::LoopNum(this, (*node_info).node) == loop_num {
            if Self::IsLoopHeaderNode(this, (*node_info).node) {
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
    pub unsafe fn FinishLoopTree(this: *mut Self) {
        // Degenerate cases.
        if (*this).loops_found_ == 0 {
            return;
        }
        if (*this).loops_found_ == 1 {
            Self::FinishSingleLoop(this);
            return;
        }
        let mut i: i32 = 1;
        while i <= (*this).loops_found_ {
            Self::ConnectLoopTree(this, i);
            i = i.wrapping_add(1);
        }
        let mut count: usize = 0;
        // Place the node into the innermost nested loop of which it is a member.
        for ni in rt::each(
            ZoneVector::<NodeInfo>::begin(&raw mut (*this).info_),
            ZoneVector::<NodeInfo>::end(&raw mut (*this).info_),
        ) {
            if (*ni).node.is_null() {
                continue;
            }
            let mut innermost: *mut TempLoopInfo = std::ptr::null_mut::<TempLoopInfo>();
            let mut innermost_index: i32 = 0;
            let pos = (Node::id((*ni).node) as i32).wrapping_mul((*this).width_);
            // Search the marks word by word.
            for i in 0..(*this).width_ {
                let marks = *(*this).backward_.offset(pos.wrapping_add(i) as isize)
                    & *(*this).forward_.offset(pos.wrapping_add(i) as isize);
                for j in 0..32i32 {
                    if (marks & 1u32.wrapping_shl(j as u32)) != 0 {
                        let loop_num = i.wrapping_mul(32).wrapping_add(j);
                        if loop_num == 0 {
                            continue;
                        }
                        let loop_ = ZoneVector::<TempLoopInfo>::op_index(
                            &raw mut (*this).loops_,
                            loop_num.wrapping_sub(1) as usize,
                        );
                        if innermost.is_null() || (*(*loop_).loop_).depth_ > (*(*innermost).loop_).depth_ {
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
            rt::check!(
                Node::opcode((*ni).node) != IrOpcode::kReturn,
                V8_Fatal,
                c"ni.node->opcode() != IrOpcode::kReturn"
            );
            Self::AddNodeToLoop(this, ni, innermost, innermost_index);
            count = count.wrapping_add(1);
        }
        // Serialize the node lists for loops into the loop tree.
        ZoneVector::<*mut Node>::internal_reserve_usize_5e1d3(&raw mut (*(*this).loop_tree_).loop_nodes_, count);
        for loop_ in rt::values(
            ZoneVector::<*mut LoopTree_Loop>::begin(&raw mut (*(*this).loop_tree_).outer_loops_),
            ZoneVector::<*mut LoopTree_Loop>::end(&raw mut (*(*this).loop_tree_).outer_loops_),
        ) {
            Self::SerializeLoop(this, loop_);
        }
    }

    /// Handle the simpler case of a single loop (no checks for nesting necessary).
    #[inline]
    pub unsafe fn FinishSingleLoop(this: *mut Self) {
        // Place nodes into the loop header and body.
        let li = ZoneVector::<TempLoopInfo>::op_index(&raw mut (*this).loops_, 0);
        (*li).loop_ = ZoneVector::<LoopTree_Loop>::op_index(&raw mut (*(*this).loop_tree_).all_loops_, 0);
        LoopTree::SetParent((*this).loop_tree_, std::ptr::null_mut::<LoopTree_Loop>(), (*li).loop_);
        let mut count: usize = 0;
        for ni in rt::each(
            ZoneVector::<NodeInfo>::begin(&raw mut (*this).info_),
            ZoneVector::<NodeInfo>::end(&raw mut (*this).info_),
        ) {
            if (*ni).node.is_null() || !Self::IsInLoop(this, (*ni).node, 1) {
                continue;
            }
            // Return statements should never be found by forward or backward walk.
            rt::check!(
                Node::opcode((*ni).node) != IrOpcode::kReturn,
                V8_Fatal,
                c"ni.node->opcode() != IrOpcode::kReturn"
            );
            Self::AddNodeToLoop(this, ni, li, 1);
            count = count.wrapping_add(1);
        }
        // Serialize the node lists for the loop into the loop tree.
        ZoneVector::<*mut Node>::internal_reserve_usize_5e1d3(&raw mut (*(*this).loop_tree_).loop_nodes_, count);
        Self::SerializeLoop(this, (*li).loop_);
    }

    /// Recursively serialize the list of header nodes and body nodes
    /// so that nested loops occupy nested intervals.
    #[inline]
    pub unsafe fn SerializeLoop(this: *mut Self, loop_: *mut LoopTree_Loop) {
        let loop_num = LoopTree::LoopNum((*this).loop_tree_, loop_);
        let li = ZoneVector::<TempLoopInfo>::op_index(&raw mut (*this).loops_, loop_num.wrapping_sub(1) as usize);
        // Serialize the header.
        (*loop_).header_start_ = ZoneVector::<*mut Node>::size(&raw const (*(*this).loop_tree_).loop_nodes_) as i32;
        let mut ni = (*li).header_list;
        while !ni.is_null() {
            ZoneVector::<*mut Node>::internal_push_back_T_8c5cf(
                &raw mut (*(*this).loop_tree_).loop_nodes_,
                &raw const (*ni).node,
            );
            *ZoneVector::<i32>::op_index(
                &raw mut (*(*this).loop_tree_).node_to_loop_num_,
                Node::id((*ni).node) as usize,
            ) = loop_num;
            ni = (*ni).next;
        }
        // Serialize the body.
        (*loop_).body_start_ = ZoneVector::<*mut Node>::size(&raw const (*(*this).loop_tree_).loop_nodes_) as i32;
        let mut ni = (*li).body_list;
        while !ni.is_null() {
            ZoneVector::<*mut Node>::internal_push_back_T_8c5cf(
                &raw mut (*(*this).loop_tree_).loop_nodes_,
                &raw const (*ni).node,
            );
            *ZoneVector::<i32>::op_index(
                &raw mut (*(*this).loop_tree_).node_to_loop_num_,
                Node::id((*ni).node) as usize,
            ) = loop_num;
            ni = (*ni).next;
        }
        // Serialize nested loops.
        for child in rt::values(
            ZoneVector::<*mut LoopTree_Loop>::begin(&raw mut (*loop_).children_),
            ZoneVector::<*mut LoopTree_Loop>::end(&raw mut (*loop_).children_),
        ) {
            Self::SerializeLoop(this, child);
        }
        // Serialize the exits.
        (*loop_).exits_start_ = ZoneVector::<*mut Node>::size(&raw const (*(*this).loop_tree_).loop_nodes_) as i32;
        let mut ni = (*li).exit_list;
        while !ni.is_null() {
            ZoneVector::<*mut Node>::internal_push_back_T_8c5cf(
                &raw mut (*(*this).loop_tree_).loop_nodes_,
                &raw const (*ni).node,
            );
            *ZoneVector::<i32>::op_index(
                &raw mut (*(*this).loop_tree_).node_to_loop_num_,
                Node::id((*ni).node) as usize,
            ) = loop_num;
            ni = (*ni).next;
        }
        (*loop_).exits_end_ = ZoneVector::<*mut Node>::size(&raw const (*(*this).loop_tree_).loop_nodes_) as i32;
    }

    /// Connect the LoopTree loops to their parents recursively.
    #[inline]
    pub unsafe fn ConnectLoopTree(this: *mut Self, loop_num: i32) -> *mut LoopTree_Loop {
        let li = ZoneVector::<TempLoopInfo>::op_index(&raw mut (*this).loops_, loop_num.wrapping_sub(1) as usize);
        if !(*li).loop_.is_null() {
            return (*li).loop_;
        }
        let ni = Self::info(this, (*li).header);
        let mut parent: *mut LoopTree_Loop = std::ptr::null_mut::<LoopTree_Loop>();
        let mut i: i32 = 1;
        while i <= (*this).loops_found_ {
            'next: {
                if i == loop_num {
                    break 'next;
                }
                if Self::IsInLoop(this, (*ni).node, i) {
                    // recursively create potential parent loops first.
                    let upper = Self::ConnectLoopTree(this, i);
                    if parent.is_null() || (*upper).depth_ > (*parent).depth_ {
                        parent = upper;
                    }
                }
            }
            i = i.wrapping_add(1);
        }
        (*li).loop_ = ZoneVector::<LoopTree_Loop>::op_index(
            &raw mut (*(*this).loop_tree_).all_loops_,
            loop_num.wrapping_sub(1) as usize,
        );
        LoopTree::SetParent((*this).loop_tree_, parent, (*li).loop_);
        (*li).loop_
    }

    #[inline]
    pub unsafe fn PrintLoop(this: *mut Self, loop_: *mut LoopTree_Loop) {
        let mut i: i32 = 0;
        while i < (*loop_).depth_ {
            PrintF(c"  ".as_ptr(), rt::va!());
            i = i.wrapping_add(1);
        }
        PrintF(c"Loop depth = %d ".as_ptr(), rt::va!((*loop_).depth_));
        let mut i = (*loop_).header_start_;
        while i < (*loop_).body_start_ {
            PrintF(
                c" H#%d".as_ptr(),
                rt::va!(Node::id(*ZoneVector::<*mut Node>::op_index(
                    &raw mut (*(*this).loop_tree_).loop_nodes_,
                    i as usize
                ))),
            );
            i = i.wrapping_add(1);
        }
        while i < (*loop_).exits_start_ {
            PrintF(
                c" B#%d".as_ptr(),
                rt::va!(Node::id(*ZoneVector::<*mut Node>::op_index(
                    &raw mut (*(*this).loop_tree_).loop_nodes_,
                    i as usize
                ))),
            );
            i = i.wrapping_add(1);
        }
        while i < (*loop_).exits_end_ {
            PrintF(
                c" E#%d".as_ptr(),
                rt::va!(Node::id(*ZoneVector::<*mut Node>::op_index(
                    &raw mut (*(*this).loop_tree_).loop_nodes_,
                    i as usize
                ))),
            );
            i = i.wrapping_add(1);
        }
        PrintF(c"\n".as_ptr(), rt::va!());
        for child in rt::values(
            ZoneVector::<*mut LoopTree_Loop>::begin(&raw mut (*loop_).children_),
            ZoneVector::<*mut LoopTree_Loop>::end(&raw mut (*loop_).children_),
        ) {
            Self::PrintLoop(this, child);
        }
    }
}

impl LoopFinder {
    /// Build a loop tree for the entire graph.
    pub unsafe fn BuildLoopTree(graph: *mut TFGraph, tick_counter: *mut TickCounter, zone: *mut Zone) -> *mut LoopTree {
        let loop_tree = Zone::New_LoopTree(TFGraph::zone(graph), TFGraph::NodeCount(graph), TFGraph::zone(graph));
        rt::local!(finder, LoopFinderImpl);
        LoopFinderImpl::ctor(finder, graph, loop_tree, tick_counter, zone);
        let _finder = rt::guard(finder);
        LoopFinderImpl::Run(finder);
        if FlagValues::trace_turbo_loop.to_bool() {
            LoopFinderImpl::Print(finder);
        }
        loop_tree
    }

    /// Find all nodes in the loop headed by {loop_header} if it contains no nested
    /// loops.
    /// Assumption: *if* this loop has no nested loops, all exits from the loop are
    /// marked with LoopExit, LoopExitEffect, LoopExitValue, or End nodes.
    /// Returns {nullptr} if
    /// 1) the loop size (in graph nodes) exceeds {max_size},
    /// 2) {calls_are_large} and a function call is found in the loop, excluding
    ///    calls to a set of wasm builtins,
    /// 3) a nested loop is found in the loop.
    pub unsafe fn FindSmallInnermostLoopFromHeader(
        loop_header: *mut Node,
        all_nodes: *mut AllNodes,
        zone: *mut Zone,
        max_size: usize,
        purpose: LoopFinder_Purpose,
    ) -> *mut ZoneUnorderedSet_Node_ptr {
        let visited = Zone::New_Zone_ptr_usize_102::<Node>(zone, zone, 0);
        let mut queue = __Cr_vector_Node_ptr_6063a::new();
        let _queue = rt::guard(&raw mut queue);
        __Cr_vector_Node_ptr_6063a::__Cr_push_back_T_7444b(&raw mut queue, loop_header);
        unordered_set_Node_ptr_a740::__Cr_insert_T_6c4bf(
            visited as *mut unordered_set_Node_ptr_a740,
            &raw const loop_header,
        );
        let mut has_instruction_worth_peeling = false;
        while !__Cr_vector_Node_ptr_6063a::empty(&raw const queue) {
            let node = *__Cr_vector_Node_ptr_6063a::back(&raw mut queue);
            __Cr_vector_Node_ptr_6063a::__Cr_pop_back_a6347(&raw mut queue);
            if Node::opcode(node) == IrOpcode::kEnd {
                // We reached the end of the graph. The end node is not part of the loop.
                unordered_set_Node_ptr_a740::erase_Node_ptr_ref(
                    visited as *mut unordered_set_Node_ptr_a740,
                    &raw const node,
                );
                continue;
            }
            if unordered_set_Node_ptr_a740::__Cr_size_const_87a48(visited as *const unordered_set_Node_ptr_a740)
                > max_size
            {
                return std::ptr::null_mut::<ZoneUnorderedSet_Node_ptr>();
            }
            let on_1 = Node::opcode(node);
            match on_1 {
                IrOpcode::kLoop => {
                    // Found nested loop.
                    if node != loop_header {
                        return std::ptr::null_mut::<ZoneUnorderedSet_Node_ptr>();
                    }
                    let range_1 = Node::uses(node);
                    let mut begin_1 = range_1.begin();
                    let end_1 = range_1.end();
                    while begin_1.op_ne(end_1) {
                        let use_ = begin_1.op_deref();
                        if unordered_set_Node_ptr_a740::count_Node_ptr_ref(
                            visited as *const unordered_set_Node_ptr_a740,
                            &raw const use_,
                        ) == 0
                        {
                            unordered_set_Node_ptr_a740::__Cr_insert_T_6c4bf(
                                visited as *mut unordered_set_Node_ptr_a740,
                                &raw const use_,
                            );
                            __Cr_vector_Node_ptr_6063a::__Cr_push_back_T_7444b(&raw mut queue, use_);
                        }
                        Node_Uses_const_iterator::op_inc(&raw mut begin_1);
                    }
                }
                IrOpcode::kLoopExit => {
                    // Found nested loop.
                    if Node::InputAt(node, 1) != loop_header {
                        return std::ptr::null_mut::<ZoneUnorderedSet_Node_ptr>();
                    }
                    // LoopExitValue/Effect uses are inside the loop. The rest are not.
                    let range_2 = Node::uses(node);
                    let mut begin_2 = range_2.begin();
                    let end_2 = range_2.end();
                    while begin_2.op_ne(end_2) {
                        let use_ = begin_2.op_deref();
                        if (Node::opcode(use_) == IrOpcode::kLoopExitEffect
                            || Node::opcode(use_) == IrOpcode::kLoopExitValue)
                            && unordered_set_Node_ptr_a740::count_Node_ptr_ref(
                                visited as *const unordered_set_Node_ptr_a740,
                                &raw const use_,
                            ) == 0
                        {
                            unordered_set_Node_ptr_a740::__Cr_insert_T_6c4bf(
                                visited as *mut unordered_set_Node_ptr_a740,
                                &raw const use_,
                            );
                            __Cr_vector_Node_ptr_6063a::__Cr_push_back_T_7444b(&raw mut queue, use_);
                        }
                        Node_Uses_const_iterator::op_inc(&raw mut begin_2);
                    }
                }
                IrOpcode::kLoopExitEffect | IrOpcode::kLoopExitValue => {
                    if Node::InputAt(NodeProperties::GetControlInput(node, 0), 1) != loop_header {
                        // Found nested loop.
                        return std::ptr::null_mut::<ZoneUnorderedSet_Node_ptr>();
                    }
                }
                // If unrolling, call nodes are considered to have unbounded size,
                // i.e. >max_size, with the exception of certain wasm builtins.
                IrOpcode::kTailCall | IrOpcode::kJSWasmCall | IrOpcode::kJSCall => {
                    if purpose == loop_finder_purpose::kLoopUnrolling {
                        return std::ptr::null_mut::<ZoneUnorderedSet_Node_ptr>();
                    }
                    let range_3 = Node::uses(node);
                    let mut begin_3 = range_3.begin();
                    let end_3 = range_3.end();
                    while begin_3.op_ne(end_3) {
                        let use_ = begin_3.op_deref();
                        if unordered_set_Node_ptr_a740::count_Node_ptr_ref(
                            visited as *const unordered_set_Node_ptr_a740,
                            &raw const use_,
                        ) == 0
                        {
                            unordered_set_Node_ptr_a740::__Cr_insert_T_6c4bf(
                                visited as *mut unordered_set_Node_ptr_a740,
                                &raw const use_,
                            );
                            __Cr_vector_Node_ptr_6063a::__Cr_push_back_T_7444b(&raw mut queue, use_);
                        }
                        Node_Uses_const_iterator::op_inc(&raw mut begin_3);
                    }
                }
                IrOpcode::kCall => 'switch: {
                    if purpose == loop_finder_purpose::kLoopPeeling {
                        let range_4 = Node::uses(node);
                        let mut begin_4 = range_4.begin();
                        let end_4 = range_4.end();
                        while begin_4.op_ne(end_4) {
                            let use_ = begin_4.op_deref();
                            if unordered_set_Node_ptr_a740::count_Node_ptr_ref(
                                visited as *const unordered_set_Node_ptr_a740,
                                &raw const use_,
                            ) == 0
                            {
                                unordered_set_Node_ptr_a740::__Cr_insert_T_6c4bf(
                                    visited as *mut unordered_set_Node_ptr_a740,
                                    &raw const use_,
                                );
                                __Cr_vector_Node_ptr_6063a::__Cr_push_back_T_7444b(&raw mut queue, use_);
                            }
                            Node_Uses_const_iterator::op_inc(&raw mut begin_4);
                        }
                        break 'switch;
                    }
                    let callee = Node::InputAt(node, 0);
                    if Node::opcode(callee) != IrOpcode::kRelocatableInt32Constant
                        && Node::opcode(callee) != IrOpcode::kRelocatableInt64Constant
                    {
                        return std::ptr::null_mut::<ZoneUnorderedSet_Node_ptr>();
                    }
                    let builtin = (*OpParameter::<
                        RelocatablePtrConstantInfo,
                        compiler_OpEqualTo_686cf<RelocatablePtrConstantInfo>,
                        compiler_OpHash_b52b5<RelocatablePtrConstantInfo>,
                    >(Node::op(callee)))
                    .value() as Builtin;
                    if count_const_Builtin_ptr_Builtin(
                        __Cr_begin_T_23_2e67b::<Builtin, 14>(
                            LoopFinder_FindSmallInnermostLoopFromHeader_unrollable_builtins.p(),
                        ),
                        __Cr_end_T_28_45b61::<Builtin, 14>(
                            LoopFinder_FindSmallInnermostLoopFromHeader_unrollable_builtins.p(),
                        ),
                        &raw const builtin,
                    ) == 0
                    {
                        return std::ptr::null_mut::<ZoneUnorderedSet_Node_ptr>();
                    }
                    let range_5 = Node::uses(node);
                    let mut begin_5 = range_5.begin();
                    let end_5 = range_5.end();
                    while begin_5.op_ne(end_5) {
                        let use_ = begin_5.op_deref();
                        if unordered_set_Node_ptr_a740::count_Node_ptr_ref(
                            visited as *const unordered_set_Node_ptr_a740,
                            &raw const use_,
                        ) == 0
                        {
                            unordered_set_Node_ptr_a740::__Cr_insert_T_6c4bf(
                                visited as *mut unordered_set_Node_ptr_a740,
                                &raw const use_,
                            );
                            __Cr_vector_Node_ptr_6063a::__Cr_push_back_T_7444b(&raw mut queue, use_);
                        }
                        Node_Uses_const_iterator::op_inc(&raw mut begin_5);
                    }
                }
                IrOpcode::kWasmStructGet => {
                    // When a chained load occurs in the loop, assume that peeling might
                    // help.
                    let object = Node::InputAt(node, 0);
                    if Node::opcode(object) == IrOpcode::kWasmStructGet
                        && __Cr_op_ne_T_T_abc4b::<*mut Node, *mut Node>(
                            unordered_set_Node_ptr_a740::__Cr_find_Node_ptr_ref_985db(
                                visited as *mut unordered_set_Node_ptr_a740,
                                &raw const object,
                            ),
                            unordered_set_Node_ptr_a740::__Cr_end_03469(visited as *mut unordered_set_Node_ptr_a740),
                        )
                    {
                        has_instruction_worth_peeling = true;
                    }
                    let range_6 = Node::uses(node);
                    let mut begin_6 = range_6.begin();
                    let end_6 = range_6.end();
                    while begin_6.op_ne(end_6) {
                        let use_ = begin_6.op_deref();
                        if unordered_set_Node_ptr_a740::count_Node_ptr_ref(
                            visited as *const unordered_set_Node_ptr_a740,
                            &raw const use_,
                        ) == 0
                        {
                            unordered_set_Node_ptr_a740::__Cr_insert_T_6c4bf(
                                visited as *mut unordered_set_Node_ptr_a740,
                                &raw const use_,
                            );
                            __Cr_vector_Node_ptr_6063a::__Cr_push_back_T_7444b(&raw mut queue, use_);
                        }
                        Node_Uses_const_iterator::op_inc(&raw mut begin_6);
                    }
                }
                // Rationale for array.get: loops that contain an array.get also
                // contain a bounds check, which needs to load the array's length,
                // which benefits from load elimination after peeling.
                _ => {
                    if matches!(on_1, IrOpcode::kWasmArrayGet | IrOpcode::kStringPrepareForGetCodeunit) {
                        // Rationale for PrepareForGetCodeunit: this internal operation is
                        // specifically designed for being hoisted out of loops.
                        has_instruction_worth_peeling = true;
                    }
                    let range_7 = Node::uses(node);
                    let mut begin_7 = range_7.begin();
                    let end_7 = range_7.end();
                    while begin_7.op_ne(end_7) {
                        let use_ = begin_7.op_deref();
                        if unordered_set_Node_ptr_a740::count_Node_ptr_ref(
                            visited as *const unordered_set_Node_ptr_a740,
                            &raw const use_,
                        ) == 0
                        {
                            unordered_set_Node_ptr_a740::__Cr_insert_T_6c4bf(
                                visited as *mut unordered_set_Node_ptr_a740,
                                &raw const use_,
                            );
                            __Cr_vector_Node_ptr_6063a::__Cr_push_back_T_7444b(&raw mut queue, use_);
                        }
                        Node_Uses_const_iterator::op_inc(&raw mut begin_7);
                    }
                }
            }
        }
        // Check that there is no floating control other than direct nodes to start().
        // We do this by checking that all non-start control inputs of loop nodes are
        // also in the loop.
        // TODO(manoskouk): This is a safety check. Consider making it DEBUG-only when
        // we are confident there is no incompatible floating control generated in
        // wasm.
        let mut begin_8 = unordered_set_Node_ptr_a740::__Cr_begin_cd7a7(visited as *mut unordered_set_Node_ptr_a740);
        let end_8 = unordered_set_Node_ptr_a740::__Cr_end_03469(visited as *mut unordered_set_Node_ptr_a740);
        while __Cr_op_ne_T_T_abc4b::<*mut Node, *mut Node>(begin_8, end_8) {
            'next: {
                let node = *begin_8.op_deref();
                // The loop header is allowed to point outside the loop.
                if node == loop_header {
                    break 'next;
                }
                if !AllNodes::IsLive(all_nodes, node) {
                    break 'next;
                }
                let range_9 = Node::input_edges(node);
                let mut begin_9 = Node_InputEdges::begin(&raw const range_9);
                let end_9 = Node_InputEdges::end(&raw const range_9);
                while begin_9.op_ne(end_9) {
                    let edge = begin_9.op_deref();
                    let input = edge.to();
                    if NodeProperties::IsControlEdge(edge)
                        && unordered_set_Node_ptr_a740::count_Node_ptr_ref(
                            visited as *const unordered_set_Node_ptr_a740,
                            &raw const input,
                        ) == 0
                        && Node::opcode(input) != IrOpcode::kStart
                    {
                        V8_Fatal(c"Floating control detected in wasm turbofan graph: Node #%d:%s is inside loop headed by #%d, but its control dependency #%d:%s is outside".as_ptr(), rt::va!(Node::id(node), Operator::mnemonic(Node::op(node)), Node::id(loop_header), Node::id(input), Operator::mnemonic(Node::op(input))));
                    }
                    Node_InputEdges_iterator::op_inc(&raw mut begin_9);
                }
            }
            __hash_const_iterator_8a8b::op_inc(&raw mut begin_8);
        }
        // Only peel functions containing instructions for which loop peeling is known
        // to be useful. TODO(14034): Add more instructions to get more benefits out
        // of loop peeling.
        if purpose == loop_finder_purpose::kLoopPeeling && !has_instruction_worth_peeling {
            return std::ptr::null_mut::<ZoneUnorderedSet_Node_ptr>();
        }
        visited
    }
}

pub static LoopFinder_FindSmallInnermostLoopFromHeader_unrollable_builtins: rt::Const<[Builtin; 14]> =
    rt::Const::new([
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

impl LoopFinder {
    pub unsafe fn HasMarkedExits(loop_tree: *mut LoopTree, loop_: *const LoopTree_Loop) -> bool {
        // Look for returns and if projections that are outside the loop but whose
        // control input is inside the loop.
        let loop_node = LoopTree::GetLoopControl(loop_tree, loop_);
        let range_1 = LoopTree::LoopNodes(loop_tree, loop_);
        for node in rt::values(range_1.base_begin_const_9c209(), range_1.base_end_const_3780d()) {
            let range_2 = Node::uses(node);
            let mut begin_2 = range_2.begin();
            let end_2 = range_2.end();
            while begin_2.op_ne(end_2) {
                let use_ = begin_2.op_deref();
                if !LoopTree::Contains(loop_tree, loop_, use_) {
                    let unmarked_exit: bool = match Node::opcode(node) {
                        IrOpcode::kLoopExit => Node::InputAt(node, 1) != loop_node,
                        IrOpcode::kLoopExitValue | IrOpcode::kLoopExitEffect => {
                            Node::InputAt(Node::InputAt(node, 1), 1) != loop_node
                        }
                        _ => Node::opcode(use_) != IrOpcode::kTerminate,
                    };
                    if unmarked_exit {
                        if FlagValues::trace_turbo_loop.to_bool() {
                            PrintF(c"Cannot peel loop %i. Loop exit without explicit mark: Node %i (%s) is inside loop, but its use %i (%s) is outside.\n".as_ptr(), rt::va!(Node::id(loop_node), Node::id(node), Operator::mnemonic(Node::op(node)), Node::id(use_), Operator::mnemonic(Node::op(use_))));
                        }
                        return false;
                    }
                }
                Node_Uses_const_iterator::op_inc(&raw mut begin_2);
            }
        }
        true
    }
}

impl LoopTree {
    /// Return the header control node for a loop.
    pub unsafe fn HeaderNode(this: *mut Self, loop_: *const LoopTree_Loop) -> *mut Node {
        let first = *Self::HeaderNodes(this, loop_).base_begin_const_9c209();
        if Node::opcode(first) == IrOpcode::kLoop {
            return first;
        }
        let header = NodeProperties::GetControlInput(first, 0);
        header
    }
}

impl NodeCopier {
    /// Returns the mapping of {node} in the {copy_index}'th copy, or {node} itself
    /// if it is not present in the mapping. The copies are 0-indexed.
    pub unsafe fn map_u32(this: *mut Self, node: *mut Node, copy_index: u32) -> *mut Node {
        if NodeMarker::<usize>::compiler_Get_Node_ptr_33fb6(&raw mut (*this).node_map_, node) == 0 {
            return node;
        }
        *ZoneVector::<*mut Node>::at(
            (*this).copies_,
            NodeMarker::<usize>::compiler_Get_Node_ptr_33fb6(&raw mut (*this).node_map_, node)
                .wrapping_add(copy_index as usize),
        )
    }

    /// Insert a new mapping from {original} to {new_copies} into the copier.
    pub unsafe fn Insert_ZoneVector_Node_ptr_ref(
        this: *mut Self,
        original: *mut Node,
        new_copies: *const ZoneVector<*mut Node>,
    ) {
        NodeMarker::<usize>::Set_usize(
            &raw mut (*this).node_map_,
            original,
            ZoneVector::<*mut Node>::size((*this).copies_).wrapping_add(1),
        );
        ZoneVector::<*mut Node>::internal_push_back_T_8c5cf((*this).copies_, &raw const original);
        ZoneVector::<*mut Node>::internal_insert_T_T_T_332_303ed(
            (*this).copies_,
            ZoneVector::<*mut Node>::end((*this).copies_),
            ZoneVector::<*mut Node>::begin_const(new_copies),
            ZoneVector::<*mut Node>::end_const(new_copies),
        );
    }

    /// Helper version of {Insert} for one copy.
    pub unsafe fn Insert(this: *mut Self, original: *mut Node, copy: *mut Node) {
        NodeMarker::<usize>::Set_usize(
            &raw mut (*this).node_map_,
            original,
            ZoneVector::<*mut Node>::size((*this).copies_).wrapping_add(1),
        );
        ZoneVector::<*mut Node>::internal_push_back_T_8c5cf((*this).copies_, &raw const original);
        ZoneVector::<*mut Node>::internal_push_back_T_8c5cf((*this).copies_, &raw const copy);
    }
}

/// TODO(titzer): don't assume entry edges have a particular index.
/// assume loops are entered here.
pub const kAssumedLoopEntryIndex: i32 = 0;

/// Represents a tree of loops in a graph.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoopTree {
    pub zone_: *mut Zone,
    pub outer_loops_: ZoneVector<*mut LoopTree_Loop>,
    pub all_loops_: ZoneVector<LoopTree_Loop>,
    pub node_to_loop_num_: ZoneVector<i32>,
    pub loop_nodes_: ZoneVector<*mut Node>,
}

impl LoopTree {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, num_nodes: usize, zone: *mut Zone) {
        (*this).zone_ = zone;
        (*this).outer_loops_ = ZoneVector::<*mut LoopTree_Loop>::new(zone);
        (*this).all_loops_ = ZoneVector::<LoopTree_Loop>::new(zone);
        (*this).node_to_loop_num_ = ZoneVector::<i32>::new_usize_T_Zone_ptr(num_nodes as i32 as usize, -1, zone);
        (*this).loop_nodes_ = ZoneVector::<*mut Node>::new(zone);
    }
}

/// Represents a loop in the tree of loops, including the header nodes,
/// the body, and any nested loops.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoopTree_Loop {
    pub parent_: *mut LoopTree_Loop,
    pub depth_: i32,
    pub children_: ZoneVector<*mut LoopTree_Loop>,
    pub header_start_: i32,
    pub body_start_: i32,
    pub exits_start_: i32,
    pub exits_end_: i32,
}

impl LoopTree_Loop {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, p1: *mut Self) {
        (*this).parent_ = (*p1).parent_;
        (*this).depth_ = (*p1).depth_;
        ZoneVector::<*mut Self>::internal_ctor_T_526a1(&raw mut (*this).children_, &raw mut (*p1).children_);
        (*this).header_start_ = (*p1).header_start_;
        (*this).body_start_ = (*p1).body_start_;
        (*this).exits_start_ = (*p1).exits_start_;
        (*this).exits_end_ = (*p1).exits_end_;
    }

    #[inline]
    pub unsafe fn parent(this: *const Self) -> *mut Self { (*this).parent_ }

    #[inline]
    pub unsafe fn children(this: *const Self) -> *const ZoneVector<*mut Self> { &raw const (*this).children_ }

    #[inline]
    pub unsafe fn HeaderSize(this: *const Self) -> u32 {
        (*this).body_start_.wrapping_sub((*this).header_start_) as u32
    }

    #[inline]
    pub unsafe fn BodySize(this: *const Self) -> u32 { (*this).exits_start_.wrapping_sub((*this).body_start_) as u32 }

    #[inline]
    pub unsafe fn TotalSize(this: *const Self) -> u32 { (*this).exits_end_.wrapping_sub((*this).header_start_) as u32 }

    #[inline]
    pub unsafe fn depth(this: *const Self) -> u32 { (*this).depth_ as u32 }

    #[inline]
    pub unsafe fn new(zone: *mut Zone) -> Self {
        Self {
            parent_: std::ptr::null_mut::<Self>(),
            depth_: 0,
            children_: ZoneVector::<*mut Self>::new(zone),
            header_start_: -1,
            body_start_: -1,
            exits_start_: -1,
            exits_end_: -1,
        }
    }
}

impl LoopTree {
    /// Return the innermost nested loop, if any, that contains {node}.
    #[inline]
    pub unsafe fn ContainingLoop(this: *mut Self, node: *mut Node) -> *mut LoopTree_Loop {
        if Node::id(node) as usize >= ZoneVector::<i32>::size(&raw const (*this).node_to_loop_num_) {
            return std::ptr::null_mut::<LoopTree_Loop>();
        }
        let num = *ZoneVector::<i32>::op_index(&raw mut (*this).node_to_loop_num_, Node::id(node) as usize);
        if num > 0 {
            ZoneVector::<LoopTree_Loop>::op_index(&raw mut (*this).all_loops_, num.wrapping_sub(1) as usize)
        } else {
            std::ptr::null_mut::<LoopTree_Loop>()
        }
    }

    /// Check if the {loop} contains the {node}, either directly or by containing
    /// a nested loop that contains {node}.
    #[inline]
    pub unsafe fn Contains(this: *mut Self, loop_: *const LoopTree_Loop, node: *mut Node) -> bool {
        let mut c = Self::ContainingLoop(this, node);
        while !c.is_null() {
            if c as *const LoopTree_Loop == loop_ {
                return true;
            }
            c = (*c).parent_;
        }
        false
    }

    /// Return the list of outer loops.
    #[inline]
    pub unsafe fn outer_loops(this: *const Self) -> *const ZoneVector<*mut LoopTree_Loop> {
        &raw const (*this).outer_loops_
    }

    /// Return the unique loop number for a given loop. Loop numbers start at {1}.
    #[inline]
    pub unsafe fn LoopNum(this: *const Self, loop_: *const LoopTree_Loop) -> i32 {
        1i32.wrapping_add(rt::ptr_diff(
            loop_,
            ZoneVector::<LoopTree_Loop>::op_index_const(&raw const (*this).all_loops_, 0),
        ) as i32)
    }

    /// Return a range which can iterate over the header nodes of {loop}.
    #[inline]
    pub unsafe fn HeaderNodes(this: *mut Self, loop_: *const LoopTree_Loop) -> iterator_range<*mut *mut Node> {
        iterator_range::<*mut *mut Node>::new_T(
            ZoneVector::<*mut Node>::op_index(&raw mut (*this).loop_nodes_, 0).offset((*loop_).header_start_ as isize),
            ZoneVector::<*mut Node>::op_index(&raw mut (*this).loop_nodes_, 0).offset((*loop_).body_start_ as isize),
        )
    }

    /// Return a range which can iterate over the body nodes of {loop}.
    #[inline]
    pub unsafe fn BodyNodes(this: *mut Self, loop_: *const LoopTree_Loop) -> iterator_range<*mut *mut Node> {
        iterator_range::<*mut *mut Node>::new_T(
            ZoneVector::<*mut Node>::op_index(&raw mut (*this).loop_nodes_, 0).offset((*loop_).body_start_ as isize),
            ZoneVector::<*mut Node>::op_index(&raw mut (*this).loop_nodes_, 0).offset((*loop_).exits_start_ as isize),
        )
    }

    /// Return a range which can iterate over the body nodes of {loop}.
    #[inline]
    pub unsafe fn ExitNodes(this: *mut Self, loop_: *const LoopTree_Loop) -> iterator_range<*mut *mut Node> {
        iterator_range::<*mut *mut Node>::new_T(
            ZoneVector::<*mut Node>::op_index(&raw mut (*this).loop_nodes_, 0).offset((*loop_).exits_start_ as isize),
            ZoneVector::<*mut Node>::op_index(&raw mut (*this).loop_nodes_, 0).offset((*loop_).exits_end_ as isize),
        )
    }

    /// Return a range which can iterate over the nodes of {loop}.
    #[inline]
    pub unsafe fn LoopNodes(this: *mut Self, loop_: *const LoopTree_Loop) -> iterator_range<*mut *mut Node> {
        iterator_range::<*mut *mut Node>::new_T(
            ZoneVector::<*mut Node>::op_index(&raw mut (*this).loop_nodes_, 0).offset((*loop_).header_start_ as isize),
            ZoneVector::<*mut Node>::op_index(&raw mut (*this).loop_nodes_, 0).offset((*loop_).exits_end_ as isize),
        )
    }

    /// Return the node that represents the control, i.e. the loop node itself.
    #[inline]
    pub unsafe fn GetLoopControl(this: *mut Self, loop_: *const LoopTree_Loop) -> *mut Node {
        // TODO(turbofan): make the loop control node always first?
        let range_1 = Self::HeaderNodes(this, loop_);
        for node in rt::values(range_1.base_begin_const_9c209(), range_1.base_end_const_3780d()) {
            if Node::opcode(node) == IrOpcode::kLoop {
                return node;
            }
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn NewLoop(this: *mut Self) -> *mut LoopTree_Loop {
        ZoneVector::<LoopTree_Loop>::push_back_Loop_ref(
            &raw mut (*this).all_loops_,
            &mut LoopTree_Loop::new((*this).zone_),
        );
        let result = ZoneVector::<LoopTree_Loop>::back(&raw mut (*this).all_loops_);
        result
    }

    #[inline]
    pub unsafe fn SetParent(this: *mut Self, parent: *mut LoopTree_Loop, child: *mut LoopTree_Loop) {
        if !parent.is_null() {
            ZoneVector::<*mut LoopTree_Loop>::internal_push_back_T_8c5cf(
                &raw mut (*parent).children_,
                &raw const child,
            );
            (*child).parent_ = parent;
            (*child).depth_ = (*parent).depth_.wrapping_add(1);
        } else {
            ZoneVector::<*mut LoopTree_Loop>::internal_push_back_T_8c5cf(
                &raw mut (*this).outer_loops_,
                &raw const child,
            );
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoopFinder {
    pub _empty: u8,
}

pub type LoopFinder_Purpose = i32;
pub mod loop_finder_purpose {
    pub const kLoopPeeling: i32 = 0;
    pub const kLoopUnrolling: i32 = 1;
}

/// Copies a range of nodes any number of times.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct NodeCopier {
    /// Maps a node to its index in the {copies_} vector.
    pub node_map_: NodeMarker<usize>,
    /// The vector which contains the mapped nodes.
    pub copies_: *mut ZoneVector<*mut Node>,
    /// How many copies of the nodes should be generated.
    pub copy_count_: u32,
}

impl NodeCopier {
    /// {max}: The maximum number of nodes that this copier will track, including
    ///        the original nodes and all copies.
    /// {p}: A vector that holds the original nodes and all copies.
    /// {copy_count}: How many times the nodes should be copied.
    #[inline]
    pub unsafe fn ctor(this: *mut Self, graph: *mut TFGraph, max: u32, p: *mut ZoneVector<*mut Node>, copy_count: u32) {
        NodeMarker::<usize>::ctor(&raw mut (*this).node_map_, graph, max);
        (*this).copies_ = p;
        (*this).copy_count_ = copy_count;
    }

    /// Helper version of {map} for one copy.
    #[inline(always)]
    pub unsafe fn map(this: *mut Self, node: *mut Node) -> *mut Node { Self::map_u32(this, node, 0) }

    #[inline]
    pub unsafe fn CopyNodes_026d(
        this: *mut Self,
        graph: *mut TFGraph,
        tmp_zone_: *mut Zone,
        dead: *mut Node,
        nodes: iterator_range<__hash_const_iterator_8a8b>,
        source_positions: *mut SourcePositionTable,
        node_origins: *mut NodeOriginTable,
    ) {
        // Copy all the nodes first.
        let mut begin_1 = nodes.base_begin_const_9c209();
        let end_1 = nodes.base_end_const_3780d();
        while __Cr_op_ne_T_T_abc4b::<*mut Node, *mut Node>(begin_1, end_1) {
            {
                let original = *begin_1.op_deref();
                let _position = rt::scoped(SourcePositionTable_Scope::new(
                    source_positions,
                    SourcePositionTable::GetSourcePosition_Node_ptr(source_positions, original),
                ));
                let _origin_scope =
                    rt::scoped(NodeOriginTable_Scope::new(node_origins, c"copy nodes".as_ptr(), original));
                NodeMarker::<usize>::Set_usize(
                    &raw mut (*this).node_map_,
                    original,
                    ZoneVector::<*mut Node>::size((*this).copies_).wrapping_add(1),
                );
                ZoneVector::<*mut Node>::internal_push_back_T_8c5cf((*this).copies_, &raw const original);
                for _ in 0..(*this).copy_count_ {
                    let copy = TFGraph::CloneNode(graph, original);
                    ZoneVector::<*mut Node>::internal_push_back_T_8c5cf((*this).copies_, &raw const copy);
                }
            }
            __hash_const_iterator_8a8b::op_inc(&raw mut begin_1);
        }
        // Fix inputs of the copies.
        let mut begin_2 = nodes.base_begin_const_9c209();
        let end_2 = nodes.base_end_const_3780d();
        while __Cr_op_ne_T_T_abc4b::<*mut Node, *mut Node>(begin_2, end_2) {
            let original = *begin_2.op_deref();
            for copy_index in 0..(*this).copy_count_ {
                let copy = Self::map_u32(this, original, copy_index);
                let mut i: i32 = 0;
                while i < Node::InputCount(copy) {
                    Node::ReplaceInput(copy, i, Self::map_u32(this, Node::InputAt(original, i), copy_index));
                    i = i.wrapping_add(1);
                }
            }
            __hash_const_iterator_8a8b::op_inc(&raw mut begin_2);
        }
    }

    #[inline]
    pub unsafe fn CopyNodes_Node_ptr_ptr(
        this: *mut Self,
        graph: *mut TFGraph,
        tmp_zone_: *mut Zone,
        dead: *mut Node,
        nodes: iterator_range<*mut *mut Node>,
        source_positions: *mut SourcePositionTable,
        node_origins: *mut NodeOriginTable,
    ) {
        // Copy all the nodes first.
        for original in rt::values(nodes.base_begin_const_9c209(), nodes.base_end_const_3780d()) {
            let _position = rt::scoped(SourcePositionTable_Scope::new(
                source_positions,
                SourcePositionTable::GetSourcePosition_Node_ptr(source_positions, original),
            ));
            let _origin_scope = rt::scoped(NodeOriginTable_Scope::new(node_origins, c"copy nodes".as_ptr(), original));
            NodeMarker::<usize>::Set_usize(
                &raw mut (*this).node_map_,
                original,
                ZoneVector::<*mut Node>::size((*this).copies_).wrapping_add(1),
            );
            ZoneVector::<*mut Node>::internal_push_back_T_8c5cf((*this).copies_, &raw const original);
            for _ in 0..(*this).copy_count_ {
                let copy = TFGraph::CloneNode(graph, original);
                ZoneVector::<*mut Node>::internal_push_back_T_8c5cf((*this).copies_, &raw const copy);
            }
        }
        // Fix inputs of the copies.
        for original in rt::values(nodes.base_begin_const_9c209(), nodes.base_end_const_3780d()) {
            for copy_index in 0..(*this).copy_count_ {
                let copy = Self::map_u32(this, original, copy_index);
                let mut i: i32 = 0;
                while i < Node::InputCount(copy) {
                    Node::ReplaceInput(copy, i, Self::map_u32(this, Node::InputAt(original, i), copy_index));
                    i = i.wrapping_add(1);
                }
            }
        }
    }
}
