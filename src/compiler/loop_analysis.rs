// Copyright 2014 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/loop-analysis.cc, src/compiler/loop-analysis.h

use crate::builtin_definitions::builtin;
use crate::lib::__algorithm::count::count_const_Builtin_ptr_Builtin;
use crate::src::base::logging::V8_Fatal;
use crate::src::builtins::builtins::Builtin;
use crate::src::codegen::tick_counter::TickCounter;
use crate::src::compiler::all_nodes::AllNodes;
use crate::src::compiler::compiler_source_position_table::{SourcePositionTable, SourcePositionTable_Scope};
use crate::src::compiler::node::{
    Edge, Node, Node_InputEdges, Node_InputEdges_iterator, Node_UseEdges_iterator, Node_Uses_const_iterator,
};
use crate::src::compiler::node_marker::{NodeMarker_bool, NodeMarker_usize};
use crate::src::compiler::node_origin_table::{NodeOriginTable, NodeOriginTable_Scope};
use crate::src::compiler::node_properties::NodeProperties;
use crate::src::compiler::opcodes::IrOpcode;
use crate::src::compiler::operator::{OpParameter_RelocatablePtrConstantInfo, Operator};
use crate::src::compiler::turbofan_graph::TFGraph;
use crate::src::copies::base::iterator::{iterator_range_97d6, iterator_range_Node_ptr_ptr};
use crate::src::copies::lib::__hash_table::{__hash_const_iterator_8a8b, op_ne___hash_const_iterator_8a8b_ref};
use crate::src::copies::lib::__iterator::access::{begin_const_Builtin_14, end_const_Builtin_14};
use crate::src::copies::lib::__vector::vector::__Cr_vector_Node_ptr_6063a;
use crate::src::copies::lib::deque::deque_Node_ptr_4d47;
use crate::src::copies::lib::unordered_set::unordered_set_Node_ptr_a740;
use crate::src::flags::flags::FlagValues;
use crate::src::utils::utils::PrintF;
use crate::src::zone::zone::Zone;
use crate::src::zone::zone_containers::{
    IntVector, ZoneDeque_Node_ptr, ZoneUnorderedSet_Node_ptr, ZoneVector_Loop, ZoneVector_Loop_ptr,
    ZoneVector_TempLoopInfo, internal_ZoneVector_NodeInfo_5d981, internal_ZoneVector_Node_ptr_45226,
};

// Temporary information for each node during marking.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct NodeInfo {
    pub node: *mut Node,
    pub next: *mut NodeInfo,
    pub backwards_visited: bool,
}

// Temporary loop info needed during traversal and building the loop tree.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TempLoopInfo {
    pub header: *mut Node,
    pub header_list: *mut NodeInfo,
    pub exit_list: *mut NodeInfo,
    pub body_list: *mut NodeInfo,
    pub loop_: *mut LoopTree_Loop,
}

// Encapsulation of the loop finding algorithm.
// -----------------------------------------------------------------------------
// Conceptually, the contents of a loop are those nodes that are "between" the
// loop header and the backedges of the loop. Graphs in the soup of nodes can
// form improper cycles, so standard loop finding algorithms that work on CFGs
// aren't sufficient. However, in valid TurboFan graphs, all cycles involve
// either a {Loop} node or a phi. The {Loop} node itself and its accompanying
// phis are treated together as a set referred to here as the loop header.
// This loop finding algorithm works by traversing the graph in two directions,
// first from nodes to their inputs, starting at {end}, then in the reverse
// direction, from nodes to their uses, starting at loop headers.
// 1 bit per loop per node per direction are required during the marking phase.
// To handle nested loops correctly, the algorithm must filter some reachability
// marks on edges into/out-of the loop header nodes.
// Note: this algorithm assumes there are no unreachable loop header nodes
// (including loop phis).
#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoopFinderImpl {
    pub zone_: *mut Zone,
    pub end_: *mut Node,
    pub queue_: ZoneDeque_Node_ptr,
    pub queued_: NodeMarker_bool,
    pub info_: internal_ZoneVector_NodeInfo_5d981,
    pub loops_: ZoneVector_TempLoopInfo,
    pub loop_num_: IntVector,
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
    pub unsafe fn dtor(this: *mut Self) { ZoneDeque_Node_ptr::dtor(&raw mut (*this).queue_); }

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
        (*this).queue_ = ZoneDeque_Node_ptr::new(zone);
        NodeMarker_bool::ctor(&raw mut (*this).queued_, graph, 2);
        (*this).info_ = internal_ZoneVector_NodeInfo_5d981::new(
            TFGraph::NodeCount(graph),
            NodeInfo {
                node: std::ptr::null_mut::<Node>(),
                next: std::ptr::null_mut::<NodeInfo>(),
                backwards_visited: false,
            },
            zone,
        );
        (*this).loops_ = ZoneVector_TempLoopInfo::new(zone);
        (*this).loop_num_ = IntVector::new_usize_i32_Zone_ptr(TFGraph::NodeCount(graph), -1, zone);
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
            internal_ZoneVector_NodeInfo_5d981::begin(&raw mut (*this).info_),
            internal_ZoneVector_NodeInfo_5d981::end(&raw mut (*this).info_),
        ) {
            if (*ni).node.is_null() {
                continue;
            }
            let mut i: i32 = 1;
            while i <= (*this).loops_found_ {
                let index =
                    Node::id((*ni).node).wrapping_mul((*this).width_ as u32).wrapping_add((i >> 5) as u32) as i32;
                let marked_forward: bool =
                    (*(*this).forward_.offset(index as isize) & 1u32.wrapping_shl((i & 0x1F) as u32)) != 0;
                let marked_backward: bool =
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
            ZoneVector_TempLoopInfo::begin(&raw mut (*this).loops_),
            ZoneVector_TempLoopInfo::end(&raw mut (*this).loops_),
        ) {
            PrintF(c"Loop %d headed at #%d\n".as_ptr(), rt::va!(i, Node::id((*li).header)));
            i = i.wrapping_add(1);
        }
        let range_3: *mut ZoneVector_Loop_ptr = &raw mut (*(*this).loop_tree_).outer_loops_;
        for loop_ in rt::values(ZoneVector_Loop_ptr::begin(range_3), ZoneVector_Loop_ptr::end(range_3)) {
            Self::PrintLoop(this, loop_);
        }
    }

    #[inline]
    pub unsafe fn num_nodes(this: *mut Self) -> i32 {
        IntVector::size(&raw const (*(*this).loop_tree_).node_to_loop_num_) as i32
    }

    // Tb = Tb | (Fb - loop_filter)
    #[inline]
    pub unsafe fn PropagateBackwardMarks(this: *mut Self, from: *mut Node, to: *mut Node, loop_filter: i32) -> bool {
        if from == to {
            return false;
        }
        let fp: *mut u32 = (*this).backward_.offset(Node::id(from).wrapping_mul((*this).width_ as u32) as isize);
        let tp: *mut u32 = (*this).backward_.offset(Node::id(to).wrapping_mul((*this).width_ as u32) as isize);
        let mut change: bool = false;
        let mut i: i32 = 0;
        while i < (*this).width_ {
            let mask: u32 =
                if i == loop_filter >> 5 { !1u32.wrapping_shl((loop_filter & 0x1F) as u32) } else { 0xFFFFFFFF };
            let prev = *tp.offset(i as isize);
            let next: u32 = prev | (*fp.offset(i as isize) & mask);
            *tp.offset(i as isize) = next;
            if !change && prev != next {
                change = true;
            }
            i = i.wrapping_add(1);
        }
        change
    }

    // Tb = Tb | B
    #[inline]
    pub unsafe fn SetBackwardMark(this: *mut Self, to: *mut Node, loop_num: i32) -> bool {
        let tp: *mut u32 = (*this)
            .backward_
            .offset(Node::id(to).wrapping_mul((*this).width_ as u32).wrapping_add((loop_num >> 5) as u32) as isize);
        let prev = *tp.add(0);
        let next: u32 = prev | 1u32.wrapping_shl((loop_num & 0x1F) as u32);
        *tp.add(0) = next;
        next != prev
    }

    // Tf = Tf | B
    #[inline]
    pub unsafe fn SetForwardMark(this: *mut Self, to: *mut Node, loop_num: i32) -> bool {
        let tp: *mut u32 = (*this)
            .forward_
            .offset(Node::id(to).wrapping_mul((*this).width_ as u32).wrapping_add((loop_num >> 5) as u32) as isize);
        let prev = *tp.add(0);
        let next: u32 = prev | 1u32.wrapping_shl((loop_num & 0x1F) as u32);
        *tp.add(0) = next;
        next != prev
    }

    // Tf = Tf | (Ff & Tb)
    #[inline]
    pub unsafe fn PropagateForwardMarks(this: *mut Self, from: *mut Node, to: *mut Node) -> bool {
        if from == to {
            return false;
        }
        let mut change: bool = false;
        let findex = Node::id(from).wrapping_mul((*this).width_ as u32) as i32;
        let tindex = Node::id(to).wrapping_mul((*this).width_ as u32) as i32;
        let mut i: i32 = 0;
        while i < (*this).width_ {
            let marks: u32 = *(*this).backward_.offset(tindex.wrapping_add(i) as isize)
                & *(*this).forward_.offset(findex.wrapping_add(i) as isize);
            let prev = *(*this).forward_.offset(tindex.wrapping_add(i) as isize);
            let next: u32 = prev | marks;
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
        let offset = Node::id(node).wrapping_mul((*this).width_ as u32).wrapping_add((loop_num >> 5) as u32) as i32;
        (*(*this).backward_.offset(offset as isize)
            & *(*this).forward_.offset(offset as isize)
            & 1u32.wrapping_shl((loop_num & 0x1F) as u32))
            != 0
    }

    // Propagate marks backward from loop headers.
    #[inline]
    pub unsafe fn PropagateBackward(this: *mut Self) {
        Self::ResizeBackwardMarks(this);
        Self::SetBackwardMark(this, (*this).end_, 0);
        Self::Queue(this, (*this).end_);
        while !deque_Node_ptr_4d47::empty(&raw const (*this).queue_.base) {
            TickCounter::TickAndMaybeEnterSafepoint((*this).tick_counter_);
            let node = *deque_Node_ptr_4d47::front(&raw mut (*this).queue_.base);
            (*Self::info(this, node)).backwards_visited = true;
            deque_Node_ptr_4d47::pop_front(&raw mut (*this).queue_.base);
            NodeMarker_bool::Set(&raw mut (*this).queued_, node, false);
            let mut loop_num: i32 = -1;
            // Setup loop headers first.
            if Node::opcode(node) as i32 == IrOpcode::kLoop as i32 {
                // found the loop node first.
                loop_num = Self::CreateLoopInfo(this, node);
            } else if NodeProperties::IsPhi(node) {
                // found a phi first.
                let merge = Node::InputAt(node, Node::InputCount(node).wrapping_sub(1));
                if Node::opcode(merge) as i32 == IrOpcode::kLoop as i32 {
                    loop_num = Self::CreateLoopInfo(this, merge);
                }
            } else if Node::opcode(node) as i32 == IrOpcode::kLoopExit as i32 {
                // Intentionally ignore return value. Loop exit node marks
                // are propagated normally.
                Self::CreateLoopInfo(this, Node::InputAt(node, 1));
            } else if Node::opcode(node) as i32 == IrOpcode::kLoopExitValue as i32
                || Node::opcode(node) as i32 == IrOpcode::kLoopExitEffect as i32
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

    // Make a new loop if necessary for the given node.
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
        ZoneVector_TempLoopInfo::push_back(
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
        Self::info(this, node);
        Self::SetBackwardMark(this, node, loop_num);
        *IntVector::op_index(&raw mut (*(*this).loop_tree_).node_to_loop_num_, Node::id(node) as usize) = loop_num;
    }

    #[inline]
    pub unsafe fn SetLoopMarkForLoopHeader(this: *mut Self, node: *mut Node, loop_num: i32) {
        Self::SetLoopMark(this, node, loop_num);
        let range_1 = Node::uses(node);
        let mut begin_1: Node_Uses_const_iterator = range_1.begin();
        let end_1: Node_Uses_const_iterator = range_1.end();
        while begin_1.op_ne(end_1) {
            'next: {
                let use_: *mut Node = begin_1.op_deref();
                if NodeProperties::IsPhi(use_) {
                    Self::SetLoopMark(this, use_, loop_num);
                }
                // Do not keep the loop alive if it does not have any backedges.
                if Node::InputCount(node) <= 1 {
                    break 'next;
                }
                if Node::opcode(use_) as i32 == IrOpcode::kLoopExit as i32 {
                    Self::SetLoopMark(this, use_, loop_num);
                    let range_2 = Node::uses(use_);
                    let mut begin_2: Node_Uses_const_iterator = range_2.begin();
                    let end_2: Node_Uses_const_iterator = range_2.end();
                    while begin_2.op_ne(end_2) {
                        let exit_use: *mut Node = begin_2.op_deref();
                        if Node::opcode(exit_use) as i32 == IrOpcode::kLoopExitValue as i32
                            || Node::opcode(exit_use) as i32 == IrOpcode::kLoopExitEffect as i32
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
        let new_width: i32 = (*this).width_.wrapping_add(1);
        let max = Self::num_nodes(this);
        let new_backward = Zone::AllocateArray_u32_u32_array((*this).zone_, new_width.wrapping_mul(max) as usize);
        rt::memset(
            new_backward as *mut rt::c_void,
            0i32,
            (new_width.wrapping_mul(max) as usize).wrapping_mul(size_of::<u32>()),
        );
        if (*this).width_ > 0 {
            for i in 0..max {
                let np: *mut u32 = new_backward.offset(i.wrapping_mul(new_width) as isize);
                let op: *mut u32 = (*this).backward_.offset(i.wrapping_mul((*this).width_) as isize);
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
        (*this).forward_ = Zone::AllocateArray_u32_u32_array((*this).zone_, (*this).width_.wrapping_mul(max) as usize);
        rt::memset(
            (*this).forward_ as *mut rt::c_void,
            0i32,
            ((*this).width_.wrapping_mul(max) as usize).wrapping_mul(size_of::<u32>()),
        );
    }

    // Propagate marks forward from loops.
    #[inline]
    pub unsafe fn PropagateForward(this: *mut Self) {
        Self::ResizeForwardMarks(this);
        for li in rt::each(
            ZoneVector_TempLoopInfo::begin(&raw mut (*this).loops_),
            ZoneVector_TempLoopInfo::end(&raw mut (*this).loops_),
        ) {
            Self::SetForwardMark(this, (*li).header, Self::LoopNum(this, (*li).header));
            Self::Queue(this, (*li).header);
        }
        // Propagate forward on paths that were backward reachable from backedges.
        while !deque_Node_ptr_4d47::empty(&raw const (*this).queue_.base) {
            TickCounter::TickAndMaybeEnterSafepoint((*this).tick_counter_);
            let node = *deque_Node_ptr_4d47::front(&raw mut (*this).queue_.base);
            deque_Node_ptr_4d47::pop_front(&raw mut (*this).queue_.base);
            NodeMarker_bool::Set(&raw mut (*this).queued_, node, false);
            let range_2 = Node::use_edges(node);
            let mut begin_2: Node_UseEdges_iterator = range_2.begin();
            let end_2: Node_UseEdges_iterator = range_2.end();
            while begin_2.op_ne(end_2) {
                let edge: Edge = begin_2.op_deref();
                let use_: *mut Node = edge.from();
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
        Node::opcode(node) as i32 == IrOpcode::kLoop as i32 || NodeProperties::IsPhi(node)
    }

    #[inline]
    pub unsafe fn IsBackedge(this: *mut Self, use_: *mut Node, index: i32) -> bool {
        if Self::LoopNum(this, use_) <= 0 {
            return false;
        }
        if NodeProperties::IsPhi(use_) {
            return index != NodeProperties::FirstControlIndex(use_) && index != kAssumedLoopEntryIndex;
        } else if Node::opcode(use_) as i32 == IrOpcode::kLoop as i32 {
            return index != kAssumedLoopEntryIndex;
        }
        false
    }

    #[inline]
    pub unsafe fn LoopNum(this: *mut Self, node: *mut Node) -> i32 {
        *IntVector::op_index(&raw mut (*(*this).loop_tree_).node_to_loop_num_, Node::id(node) as usize)
    }

    #[inline]
    pub unsafe fn info(this: *mut Self, node: *mut Node) -> *mut NodeInfo {
        let i: *mut NodeInfo =
            internal_ZoneVector_NodeInfo_5d981::op_index(&raw mut (*this).info_, Node::id(node) as usize);
        if (*i).node.is_null() {
            (*i).node = node;
        }
        i
    }

    #[inline]
    pub unsafe fn Queue(this: *mut Self, node: *mut Node) {
        if !NodeMarker_bool::Get(&raw mut (*this).queued_, node) {
            deque_Node_ptr_4d47::__Cr_push_back_Node_ptr_ref_709d0(&raw mut (*this).queue_.base, &raw const node);
            NodeMarker_bool::Set(&raw mut (*this).queued_, node, true);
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
            internal_ZoneVector_NodeInfo_5d981::begin(&raw mut (*this).info_),
            internal_ZoneVector_NodeInfo_5d981::end(&raw mut (*this).info_),
        ) {
            if (*ni).node.is_null() {
                continue;
            }
            let mut innermost: *mut TempLoopInfo = std::ptr::null_mut::<TempLoopInfo>();
            let mut innermost_index: i32 = 0;
            let pos = Node::id((*ni).node).wrapping_mul((*this).width_ as u32) as i32;
            // Search the marks word by word.
            for i in 0..(*this).width_ {
                let marks: u32 = *(*this).backward_.offset(pos.wrapping_add(i) as isize)
                    & *(*this).forward_.offset(pos.wrapping_add(i) as isize);
                for j in 0..32i32 {
                    if (marks & 1u32.wrapping_shl(j as u32)) != 0 {
                        let loop_num: i32 = i.wrapping_mul(32).wrapping_add(j);
                        if loop_num == 0 {
                            continue;
                        }
                        let loop_ = ZoneVector_TempLoopInfo::op_index(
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
            rt::check!(
                Node::opcode((*ni).node) as i32 != IrOpcode::kReturn as i32,
                V8_Fatal,
                c"ni.node->opcode() != IrOpcode::kReturn"
            );
            Self::AddNodeToLoop(this, ni, innermost, innermost_index);
            count = count.wrapping_add(1);
        }
        // Serialize the node lists for loops into the loop tree.
        internal_ZoneVector_Node_ptr_45226::reserve(&raw mut (*(*this).loop_tree_).loop_nodes_, count);
        let range_2: *mut ZoneVector_Loop_ptr = &raw mut (*(*this).loop_tree_).outer_loops_;
        for loop_ in rt::values(ZoneVector_Loop_ptr::begin(range_2), ZoneVector_Loop_ptr::end(range_2)) {
            Self::SerializeLoop(this, loop_);
        }
    }

    // Handle the simpler case of a single loop (no checks for nesting necessary).
    #[inline]
    pub unsafe fn FinishSingleLoop(this: *mut Self) {
        // Place nodes into the loop header and body.
        let li = ZoneVector_TempLoopInfo::op_index(&raw mut (*this).loops_, 0);
        (*li).loop_ = ZoneVector_Loop::op_index(&raw mut (*(*this).loop_tree_).all_loops_, 0);
        LoopTree::SetParent((*this).loop_tree_, std::ptr::null_mut::<LoopTree_Loop>(), (*li).loop_);
        let mut count: usize = 0;
        for ni in rt::each(
            internal_ZoneVector_NodeInfo_5d981::begin(&raw mut (*this).info_),
            internal_ZoneVector_NodeInfo_5d981::end(&raw mut (*this).info_),
        ) {
            if (*ni).node.is_null() || !Self::IsInLoop(this, (*ni).node, 1) {
                continue;
            }
            rt::check!(
                Node::opcode((*ni).node) as i32 != IrOpcode::kReturn as i32,
                V8_Fatal,
                c"ni.node->opcode() != IrOpcode::kReturn"
            );
            Self::AddNodeToLoop(this, ni, li, 1);
            count = count.wrapping_add(1);
        }
        // Serialize the node lists for the loop into the loop tree.
        internal_ZoneVector_Node_ptr_45226::reserve(&raw mut (*(*this).loop_tree_).loop_nodes_, count);
        Self::SerializeLoop(this, (*li).loop_);
    }

    // Recursively serialize the list of header nodes and body nodes
    // so that nested loops occupy nested intervals.
    #[inline]
    pub unsafe fn SerializeLoop(this: *mut Self, loop_: *mut LoopTree_Loop) {
        let loop_num = LoopTree::LoopNum((*this).loop_tree_, loop_);
        let li: *mut TempLoopInfo =
            ZoneVector_TempLoopInfo::op_index(&raw mut (*this).loops_, loop_num.wrapping_sub(1) as usize);
        // Serialize the header.
        (*loop_).header_start_ =
            internal_ZoneVector_Node_ptr_45226::size(&raw const (*(*this).loop_tree_).loop_nodes_) as i32;
        let mut ni = (*li).header_list;
        while !ni.is_null() {
            internal_ZoneVector_Node_ptr_45226::internal_push_back_Node_ptr_ref_deb3f(
                &raw mut (*(*this).loop_tree_).loop_nodes_,
                &raw const (*ni).node,
            );
            *IntVector::op_index(&raw mut (*(*this).loop_tree_).node_to_loop_num_, Node::id((*ni).node) as usize) =
                loop_num;
            ni = (*ni).next;
        }
        // Serialize the body.
        (*loop_).body_start_ =
            internal_ZoneVector_Node_ptr_45226::size(&raw const (*(*this).loop_tree_).loop_nodes_) as i32;
        let mut ni = (*li).body_list;
        while !ni.is_null() {
            internal_ZoneVector_Node_ptr_45226::internal_push_back_Node_ptr_ref_deb3f(
                &raw mut (*(*this).loop_tree_).loop_nodes_,
                &raw const (*ni).node,
            );
            *IntVector::op_index(&raw mut (*(*this).loop_tree_).node_to_loop_num_, Node::id((*ni).node) as usize) =
                loop_num;
            ni = (*ni).next;
        }
        // Serialize nested loops.
        let range_1: *mut ZoneVector_Loop_ptr = &raw mut (*loop_).children_;
        for child in rt::values(ZoneVector_Loop_ptr::begin(range_1), ZoneVector_Loop_ptr::end(range_1)) {
            Self::SerializeLoop(this, child);
        }
        // Serialize the exits.
        (*loop_).exits_start_ =
            internal_ZoneVector_Node_ptr_45226::size(&raw const (*(*this).loop_tree_).loop_nodes_) as i32;
        let mut ni = (*li).exit_list;
        while !ni.is_null() {
            internal_ZoneVector_Node_ptr_45226::internal_push_back_Node_ptr_ref_deb3f(
                &raw mut (*(*this).loop_tree_).loop_nodes_,
                &raw const (*ni).node,
            );
            *IntVector::op_index(&raw mut (*(*this).loop_tree_).node_to_loop_num_, Node::id((*ni).node) as usize) =
                loop_num;
            ni = (*ni).next;
        }
        (*loop_).exits_end_ =
            internal_ZoneVector_Node_ptr_45226::size(&raw const (*(*this).loop_tree_).loop_nodes_) as i32;
    }

    // Connect the LoopTree loops to their parents recursively.
    #[inline]
    pub unsafe fn ConnectLoopTree(this: *mut Self, loop_num: i32) -> *mut LoopTree_Loop {
        let li: *mut TempLoopInfo =
            ZoneVector_TempLoopInfo::op_index(&raw mut (*this).loops_, loop_num.wrapping_sub(1) as usize);
        if !(*li).loop_.is_null() {
            return (*li).loop_;
        }
        let ni: *mut NodeInfo = Self::info(this, (*li).header);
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
        (*li).loop_ =
            ZoneVector_Loop::op_index(&raw mut (*(*this).loop_tree_).all_loops_, loop_num.wrapping_sub(1) as usize);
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
                rt::va!(Node::id(*internal_ZoneVector_Node_ptr_45226::op_index(
                    &raw mut (*(*this).loop_tree_).loop_nodes_,
                    i as usize
                ))),
            );
            i = i.wrapping_add(1);
        }
        while i < (*loop_).exits_start_ {
            PrintF(
                c" B#%d".as_ptr(),
                rt::va!(Node::id(*internal_ZoneVector_Node_ptr_45226::op_index(
                    &raw mut (*(*this).loop_tree_).loop_nodes_,
                    i as usize
                ))),
            );
            i = i.wrapping_add(1);
        }
        while i < (*loop_).exits_end_ {
            PrintF(
                c" E#%d".as_ptr(),
                rt::va!(Node::id(*internal_ZoneVector_Node_ptr_45226::op_index(
                    &raw mut (*(*this).loop_tree_).loop_nodes_,
                    i as usize
                ))),
            );
            i = i.wrapping_add(1);
        }
        PrintF(c"\n".as_ptr(), rt::va!());
        let range_1: *mut ZoneVector_Loop_ptr = &raw mut (*loop_).children_;
        for child in rt::values(ZoneVector_Loop_ptr::begin(range_1), ZoneVector_Loop_ptr::end(range_1)) {
            Self::PrintLoop(this, child);
        }
    }
}

impl LoopFinder {
    pub unsafe fn BuildLoopTree(graph: *mut TFGraph, tick_counter: *mut TickCounter, zone: *mut Zone) -> *mut LoopTree {
        let loop_tree = Zone::New_LoopTree_usize_Zone_ptr(
            TFGraph::zone(graph),
            &mut TFGraph::NodeCount(graph),
            &mut TFGraph::zone(graph),
        );
        rt::large!(finder, LoopFinderImpl);
        LoopFinderImpl::ctor(finder, graph, loop_tree, tick_counter, zone);
        let _finder = rt::guard(finder);
        LoopFinderImpl::Run(finder);
        if FlagValues::trace_turbo_loop.to_bool() {
            LoopFinderImpl::Print(finder);
        }
        loop_tree
    }

    // static
    pub unsafe fn FindSmallInnermostLoopFromHeader(
        loop_header: *mut Node,
        all_nodes: *mut AllNodes,
        mut zone: *mut Zone,
        max_size: usize,
        purpose: LoopFinder_Purpose,
    ) -> *mut ZoneUnorderedSet_Node_ptr {
        let visited = Zone::New_860e(zone, &raw mut zone);
        let mut queue = __Cr_vector_Node_ptr_6063a::new();
        let _queue = rt::guard(&raw mut queue);
        __Cr_vector_Node_ptr_6063a::__Cr_push_back_Node_ptr_ref_92d29(&raw mut queue, &raw const loop_header);
        unordered_set_Node_ptr_a740::insert(visited as *mut unordered_set_Node_ptr_a740, &raw const loop_header);
        let mut has_instruction_worth_peeling: bool = false;
        while !__Cr_vector_Node_ptr_6063a::empty(&raw const queue) {
            let node = *__Cr_vector_Node_ptr_6063a::back(&raw mut queue);
            __Cr_vector_Node_ptr_6063a::pop_back(&raw mut queue);
            if Node::opcode(node) as i32 == IrOpcode::kEnd as i32 {
                // We reached the end of the graph. The end node is not part of the loop.
                unordered_set_Node_ptr_a740::erase(visited as *mut unordered_set_Node_ptr_a740, &raw const node);
                continue;
            }
            if unordered_set_Node_ptr_a740::size(visited as *const unordered_set_Node_ptr_a740) > max_size {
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
                    let mut begin_1: Node_Uses_const_iterator = range_1.begin();
                    let end_1: Node_Uses_const_iterator = range_1.end();
                    while begin_1.op_ne(end_1) {
                        let use_: *mut Node = begin_1.op_deref();
                        if unordered_set_Node_ptr_a740::count(
                            visited as *const unordered_set_Node_ptr_a740,
                            &raw const use_,
                        ) == 0
                        {
                            unordered_set_Node_ptr_a740::insert(
                                visited as *mut unordered_set_Node_ptr_a740,
                                &raw const use_,
                            );
                            __Cr_vector_Node_ptr_6063a::__Cr_push_back_Node_ptr_ref_92d29(
                                &raw mut queue,
                                &raw const use_,
                            );
                        }
                        Node_Uses_const_iterator::op_inc(&raw mut begin_1);
                    }
                }
                IrOpcode::kLoopExit => {
                    // Found nested loop.
                    if Node::InputAt(node, 1) != loop_header {
                        return std::ptr::null_mut::<ZoneUnorderedSet_Node_ptr>();
                    }
                    let range_2 = Node::uses(node);
                    let mut begin_2: Node_Uses_const_iterator = range_2.begin();
                    let end_2: Node_Uses_const_iterator = range_2.end();
                    while begin_2.op_ne(end_2) {
                        let use_: *mut Node = begin_2.op_deref();
                        if (Node::opcode(use_) as i32 == IrOpcode::kLoopExitEffect as i32
                            || Node::opcode(use_) as i32 == IrOpcode::kLoopExitValue as i32)
                            && unordered_set_Node_ptr_a740::count(
                                visited as *const unordered_set_Node_ptr_a740,
                                &raw const use_,
                            ) == 0
                        {
                            unordered_set_Node_ptr_a740::insert(
                                visited as *mut unordered_set_Node_ptr_a740,
                                &raw const use_,
                            );
                            __Cr_vector_Node_ptr_6063a::__Cr_push_back_Node_ptr_ref_92d29(
                                &raw mut queue,
                                &raw const use_,
                            );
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
                IrOpcode::kTailCall | IrOpcode::kJSWasmCall | IrOpcode::kJSCall => {
                    if purpose == loop_finder_purpose::kLoopUnrolling {
                        return std::ptr::null_mut::<ZoneUnorderedSet_Node_ptr>();
                    }
                    let range_3 = Node::uses(node);
                    let mut begin_3: Node_Uses_const_iterator = range_3.begin();
                    let end_3: Node_Uses_const_iterator = range_3.end();
                    while begin_3.op_ne(end_3) {
                        let use_: *mut Node = begin_3.op_deref();
                        if unordered_set_Node_ptr_a740::count(
                            visited as *const unordered_set_Node_ptr_a740,
                            &raw const use_,
                        ) == 0
                        {
                            unordered_set_Node_ptr_a740::insert(
                                visited as *mut unordered_set_Node_ptr_a740,
                                &raw const use_,
                            );
                            __Cr_vector_Node_ptr_6063a::__Cr_push_back_Node_ptr_ref_92d29(
                                &raw mut queue,
                                &raw const use_,
                            );
                        }
                        Node_Uses_const_iterator::op_inc(&raw mut begin_3);
                    }
                }
                IrOpcode::kCall => 'switch: {
                    if purpose == loop_finder_purpose::kLoopPeeling {
                        let range_4 = Node::uses(node);
                        let mut begin_4: Node_Uses_const_iterator = range_4.begin();
                        let end_4: Node_Uses_const_iterator = range_4.end();
                        while begin_4.op_ne(end_4) {
                            let use_: *mut Node = begin_4.op_deref();
                            if unordered_set_Node_ptr_a740::count(
                                visited as *const unordered_set_Node_ptr_a740,
                                &raw const use_,
                            ) == 0
                            {
                                unordered_set_Node_ptr_a740::insert(
                                    visited as *mut unordered_set_Node_ptr_a740,
                                    &raw const use_,
                                );
                                __Cr_vector_Node_ptr_6063a::__Cr_push_back_Node_ptr_ref_92d29(
                                    &raw mut queue,
                                    &raw const use_,
                                );
                            }
                            Node_Uses_const_iterator::op_inc(&raw mut begin_4);
                        }
                        break 'switch;
                    }
                    let callee = Node::InputAt(node, 0);
                    if Node::opcode(callee) as i32 != IrOpcode::kRelocatableInt32Constant as i32
                        && Node::opcode(callee) as i32 != IrOpcode::kRelocatableInt64Constant as i32
                    {
                        return std::ptr::null_mut::<ZoneUnorderedSet_Node_ptr>();
                    }
                    let builtin = (*OpParameter_RelocatablePtrConstantInfo(Node::op(callee))).value() as Builtin;
                    if count_const_Builtin_ptr_Builtin(
                        begin_const_Builtin_14(LoopFinder_FindSmallInnermostLoopFromHeader_unrollable_builtins.p()),
                        end_const_Builtin_14(LoopFinder_FindSmallInnermostLoopFromHeader_unrollable_builtins.p()),
                        &raw const builtin,
                    ) == 0
                    {
                        return std::ptr::null_mut::<ZoneUnorderedSet_Node_ptr>();
                    }
                    let range_5 = Node::uses(node);
                    let mut begin_5: Node_Uses_const_iterator = range_5.begin();
                    let end_5: Node_Uses_const_iterator = range_5.end();
                    while begin_5.op_ne(end_5) {
                        let use_: *mut Node = begin_5.op_deref();
                        if unordered_set_Node_ptr_a740::count(
                            visited as *const unordered_set_Node_ptr_a740,
                            &raw const use_,
                        ) == 0
                        {
                            unordered_set_Node_ptr_a740::insert(
                                visited as *mut unordered_set_Node_ptr_a740,
                                &raw const use_,
                            );
                            __Cr_vector_Node_ptr_6063a::__Cr_push_back_Node_ptr_ref_92d29(
                                &raw mut queue,
                                &raw const use_,
                            );
                        }
                        Node_Uses_const_iterator::op_inc(&raw mut begin_5);
                    }
                }
                IrOpcode::kWasmStructGet => {
                    // When a chained load occurs in the loop, assume that peeling might
                    // help.
                    let object = Node::InputAt(node, 0);
                    if Node::opcode(object) as i32 == IrOpcode::kWasmStructGet as i32
                        && op_ne___hash_const_iterator_8a8b_ref(
                            unordered_set_Node_ptr_a740::find(
                                visited as *mut unordered_set_Node_ptr_a740,
                                &raw const object,
                            ),
                            unordered_set_Node_ptr_a740::end(visited as *mut unordered_set_Node_ptr_a740),
                        )
                    {
                        has_instruction_worth_peeling = true;
                    }
                    let range_6 = Node::uses(node);
                    let mut begin_6: Node_Uses_const_iterator = range_6.begin();
                    let end_6: Node_Uses_const_iterator = range_6.end();
                    while begin_6.op_ne(end_6) {
                        let use_: *mut Node = begin_6.op_deref();
                        if unordered_set_Node_ptr_a740::count(
                            visited as *const unordered_set_Node_ptr_a740,
                            &raw const use_,
                        ) == 0
                        {
                            unordered_set_Node_ptr_a740::insert(
                                visited as *mut unordered_set_Node_ptr_a740,
                                &raw const use_,
                            );
                            __Cr_vector_Node_ptr_6063a::__Cr_push_back_Node_ptr_ref_92d29(
                                &raw mut queue,
                                &raw const use_,
                            );
                        }
                        Node_Uses_const_iterator::op_inc(&raw mut begin_6);
                    }
                }
                _ => {
                    if matches!(on_1, IrOpcode::kWasmArrayGet | IrOpcode::kStringPrepareForGetCodeunit) {
                        // Rationale for PrepareForGetCodeunit: this internal operation is
                        // specifically designed for being hoisted out of loops.
                        has_instruction_worth_peeling = true;
                    }
                    let range_7 = Node::uses(node);
                    let mut begin_7: Node_Uses_const_iterator = range_7.begin();
                    let end_7: Node_Uses_const_iterator = range_7.end();
                    while begin_7.op_ne(end_7) {
                        let use_: *mut Node = begin_7.op_deref();
                        if unordered_set_Node_ptr_a740::count(
                            visited as *const unordered_set_Node_ptr_a740,
                            &raw const use_,
                        ) == 0
                        {
                            unordered_set_Node_ptr_a740::insert(
                                visited as *mut unordered_set_Node_ptr_a740,
                                &raw const use_,
                            );
                            __Cr_vector_Node_ptr_6063a::__Cr_push_back_Node_ptr_ref_92d29(
                                &raw mut queue,
                                &raw const use_,
                            );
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
        let range_8: *mut ZoneUnorderedSet_Node_ptr = visited;
        let mut begin_8 = unordered_set_Node_ptr_a740::begin(range_8 as *mut unordered_set_Node_ptr_a740);
        let end_8 = unordered_set_Node_ptr_a740::end(range_8 as *mut unordered_set_Node_ptr_a740);
        while op_ne___hash_const_iterator_8a8b_ref(begin_8, end_8) {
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
                    let edge: Edge = begin_9.op_deref();
                    let input: *mut Node = edge.to();
                    if NodeProperties::IsControlEdge(edge)
                        && unordered_set_Node_ptr_a740::count(
                            visited as *const unordered_set_Node_ptr_a740,
                            &raw const input,
                        ) == 0
                        && Node::opcode(input) as i32 != IrOpcode::kStart as i32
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
        for node in rt::values(range_1.begin(), range_1.end()) {
            let range_2 = Node::uses(node);
            let mut begin_2: Node_Uses_const_iterator = range_2.begin();
            let end_2: Node_Uses_const_iterator = range_2.end();
            while begin_2.op_ne(end_2) {
                let use_: *mut Node = begin_2.op_deref();
                if !LoopTree::Contains(loop_tree, loop_, use_) {
                    let mut unmarked_exit = false;
                    match Node::opcode(node) {
                        IrOpcode::kLoopExit => {
                            unmarked_exit = Node::InputAt(node, 1) != loop_node;
                        }
                        IrOpcode::kLoopExitValue | IrOpcode::kLoopExitEffect => {
                            unmarked_exit = Node::InputAt(Node::InputAt(node, 1), 1) != loop_node;
                        }
                        _ => {
                            unmarked_exit = Node::opcode(use_) as i32 != IrOpcode::kTerminate as i32;
                        }
                    }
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
    pub unsafe fn HeaderNode(this: *mut Self, loop_: *const LoopTree_Loop) -> *mut Node {
        let first = *Self::HeaderNodes(this, loop_).begin();
        if Node::opcode(first) as i32 == IrOpcode::kLoop as i32 {
            return first;
        }
        let header = NodeProperties::GetControlInput(first, 0);
        header
    }
}

impl NodeCopier {
    pub unsafe fn map_u32(this: *mut Self, node: *mut Node, copy_index: u32) -> *mut Node {
        if NodeMarker_usize::Get(&raw mut (*this).node_map_, node) == 0 {
            return node;
        }
        *internal_ZoneVector_Node_ptr_45226::at(
            (*this).copies_,
            NodeMarker_usize::Get(&raw mut (*this).node_map_, node).wrapping_add(copy_index as usize),
        )
    }

    pub unsafe fn Insert_ZoneVector_Node_ptr_ref(
        this: *mut Self,
        original: *mut Node,
        new_copies: *const internal_ZoneVector_Node_ptr_45226,
    ) {
        NodeMarker_usize::Set(
            &raw mut (*this).node_map_,
            original,
            internal_ZoneVector_Node_ptr_45226::size((*this).copies_).wrapping_add(1),
        );
        internal_ZoneVector_Node_ptr_45226::internal_push_back_Node_ptr_ref_deb3f((*this).copies_, &raw const original);
        internal_ZoneVector_Node_ptr_45226::insert_ad32(
            (*this).copies_,
            internal_ZoneVector_Node_ptr_45226::end((*this).copies_),
            internal_ZoneVector_Node_ptr_45226::begin_const(new_copies),
            internal_ZoneVector_Node_ptr_45226::end_const(new_copies),
        );
    }

    pub unsafe fn Insert(this: *mut Self, original: *mut Node, copy: *mut Node) {
        NodeMarker_usize::Set(
            &raw mut (*this).node_map_,
            original,
            internal_ZoneVector_Node_ptr_45226::size((*this).copies_).wrapping_add(1),
        );
        internal_ZoneVector_Node_ptr_45226::internal_push_back_Node_ptr_ref_deb3f((*this).copies_, &raw const original);
        internal_ZoneVector_Node_ptr_45226::internal_push_back_Node_ptr_ref_deb3f((*this).copies_, &raw const copy);
    }
}

// TODO(titzer): don't assume entry edges have a particular index.
pub const kAssumedLoopEntryIndex: i32 = 0;

// Represents a tree of loops in a graph.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoopTree {
    pub zone_: *mut Zone,
    pub outer_loops_: ZoneVector_Loop_ptr,
    pub all_loops_: ZoneVector_Loop,
    pub node_to_loop_num_: IntVector,
    pub loop_nodes_: internal_ZoneVector_Node_ptr_45226,
}

impl LoopTree {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, num_nodes: usize, zone: *mut Zone) {
        (*this).zone_ = zone;
        (*this).outer_loops_ = ZoneVector_Loop_ptr::new(zone);
        (*this).all_loops_ = ZoneVector_Loop::new(zone);
        (*this).node_to_loop_num_ = IntVector::new_usize_i32_Zone_ptr(num_nodes as i32 as usize, -1, zone);
        (*this).loop_nodes_ = internal_ZoneVector_Node_ptr_45226::new(zone);
    }
}

// Represents a loop in the tree of loops, including the header nodes,
// the body, and any nested loops.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoopTree_Loop {
    pub parent_: *mut LoopTree_Loop,
    pub depth_: i32,
    pub children_: ZoneVector_Loop_ptr,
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
        ZoneVector_Loop_ptr::ctor(&raw mut (*this).children_, &raw mut (*p1).children_);
        (*this).header_start_ = (*p1).header_start_;
        (*this).body_start_ = (*p1).body_start_;
        (*this).exits_start_ = (*p1).exits_start_;
        (*this).exits_end_ = (*p1).exits_end_;
    }

    #[inline]
    pub unsafe fn parent(this: *const Self) -> *mut Self { (*this).parent_ }

    #[inline]
    pub unsafe fn children(this: *const Self) -> *const ZoneVector_Loop_ptr { &raw const (*this).children_ }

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
            children_: ZoneVector_Loop_ptr::new(zone),
            header_start_: -1,
            body_start_: -1,
            exits_start_: -1,
            exits_end_: -1,
        }
    }
}

impl LoopTree {
    // Return the innermost nested loop, if any, that contains {node}.
    #[inline]
    pub unsafe fn ContainingLoop(this: *mut Self, node: *mut Node) -> *mut LoopTree_Loop {
        if Node::id(node) as usize >= IntVector::size(&raw const (*this).node_to_loop_num_) {
            return std::ptr::null_mut::<LoopTree_Loop>();
        }
        let num = *IntVector::op_index(&raw mut (*this).node_to_loop_num_, Node::id(node) as usize);
        if num > 0 {
            ZoneVector_Loop::op_index(&raw mut (*this).all_loops_, num.wrapping_sub(1) as usize)
        } else {
            std::ptr::null_mut::<LoopTree_Loop>()
        }
    }

    // Check if the {loop} contains the {node}, either directly or by containing
    // a nested loop that contains {node}.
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

    // Return the list of outer loops.
    #[inline]
    pub unsafe fn outer_loops(this: *const Self) -> *const ZoneVector_Loop_ptr { &raw const (*this).outer_loops_ }

    // Return the unique loop number for a given loop. Loop numbers start at {1}.
    #[inline]
    pub unsafe fn LoopNum(this: *const Self, loop_: *const LoopTree_Loop) -> i32 {
        1i32.wrapping_add(rt::ptr_diff(loop_, ZoneVector_Loop::op_index_const(&raw const (*this).all_loops_, 0)) as i32)
    }

    // Return a range which can iterate over the header nodes of {loop}.
    #[inline]
    pub unsafe fn HeaderNodes(this: *mut Self, loop_: *const LoopTree_Loop) -> iterator_range_Node_ptr_ptr {
        iterator_range_Node_ptr_ptr::new(
            internal_ZoneVector_Node_ptr_45226::op_index(&raw mut (*this).loop_nodes_, 0)
                .offset((*loop_).header_start_ as isize),
            internal_ZoneVector_Node_ptr_45226::op_index(&raw mut (*this).loop_nodes_, 0)
                .offset((*loop_).body_start_ as isize),
        )
    }

    // Return a range which can iterate over the body nodes of {loop}.
    #[inline]
    pub unsafe fn BodyNodes(this: *mut Self, loop_: *const LoopTree_Loop) -> iterator_range_Node_ptr_ptr {
        iterator_range_Node_ptr_ptr::new(
            internal_ZoneVector_Node_ptr_45226::op_index(&raw mut (*this).loop_nodes_, 0)
                .offset((*loop_).body_start_ as isize),
            internal_ZoneVector_Node_ptr_45226::op_index(&raw mut (*this).loop_nodes_, 0)
                .offset((*loop_).exits_start_ as isize),
        )
    }

    // Return a range which can iterate over the body nodes of {loop}.
    #[inline]
    pub unsafe fn ExitNodes(this: *mut Self, loop_: *const LoopTree_Loop) -> iterator_range_Node_ptr_ptr {
        iterator_range_Node_ptr_ptr::new(
            internal_ZoneVector_Node_ptr_45226::op_index(&raw mut (*this).loop_nodes_, 0)
                .offset((*loop_).exits_start_ as isize),
            internal_ZoneVector_Node_ptr_45226::op_index(&raw mut (*this).loop_nodes_, 0)
                .offset((*loop_).exits_end_ as isize),
        )
    }

    // Return a range which can iterate over the nodes of {loop}.
    #[inline]
    pub unsafe fn LoopNodes(this: *mut Self, loop_: *const LoopTree_Loop) -> iterator_range_Node_ptr_ptr {
        iterator_range_Node_ptr_ptr::new(
            internal_ZoneVector_Node_ptr_45226::op_index(&raw mut (*this).loop_nodes_, 0)
                .offset((*loop_).header_start_ as isize),
            internal_ZoneVector_Node_ptr_45226::op_index(&raw mut (*this).loop_nodes_, 0)
                .offset((*loop_).exits_end_ as isize),
        )
    }

    // Return the node that represents the control, i.e. the loop node itself.
    #[inline]
    pub unsafe fn GetLoopControl(this: *mut Self, loop_: *const LoopTree_Loop) -> *mut Node {
        // TODO(turbofan): make the loop control node always first?
        let range_1 = Self::HeaderNodes(this, loop_);
        for node in rt::values(range_1.begin(), range_1.end()) {
            if Node::opcode(node) as i32 == IrOpcode::kLoop as i32 {
                return node;
            }
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn NewLoop(this: *mut Self) -> *mut LoopTree_Loop {
        ZoneVector_Loop::push_back(&raw mut (*this).all_loops_, &mut LoopTree_Loop::new((*this).zone_));
        let result = ZoneVector_Loop::back(&raw mut (*this).all_loops_);
        result
    }

    #[inline]
    pub unsafe fn SetParent(this: *mut Self, parent: *mut LoopTree_Loop, child: *mut LoopTree_Loop) {
        if !parent.is_null() {
            ZoneVector_Loop_ptr::push_back(&raw mut (*parent).children_, &raw const child);
            (*child).parent_ = parent;
            (*child).depth_ = (*parent).depth_.wrapping_add(1);
        } else {
            ZoneVector_Loop_ptr::push_back(&raw mut (*this).outer_loops_, &raw const child);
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

// Copies a range of nodes any number of times.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct NodeCopier {
    // Maps a node to its index in the {copies_} vector.
    pub node_map_: NodeMarker_usize,
    // The vector which contains the mapped nodes.
    pub copies_: *mut internal_ZoneVector_Node_ptr_45226,
    // How many copies of the nodes should be generated.
    pub copy_count_: u32,
}

impl NodeCopier {
    // {max}: The maximum number of nodes that this copier will track, including
    //        the original nodes and all copies.
    // {p}: A vector that holds the original nodes and all copies.
    // {copy_count}: How many times the nodes should be copied.
    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        graph: *mut TFGraph,
        max: u32,
        p: *mut internal_ZoneVector_Node_ptr_45226,
        copy_count: u32,
    ) {
        NodeMarker_usize::ctor(&raw mut (*this).node_map_, graph, max);
        (*this).copies_ = p;
        (*this).copy_count_ = copy_count;
    }

    #[inline(always)]
    pub unsafe fn map(this: *mut Self, node: *mut Node) -> *mut Node { Self::map_u32(this, node, 0) }

    #[inline]
    pub unsafe fn CopyNodes_026d(
        this: *mut Self,
        graph: *mut TFGraph,
        tmp_zone_: *mut Zone,
        dead: *mut Node,
        nodes: iterator_range_97d6,
        source_positions: *mut SourcePositionTable,
        node_origins: *mut NodeOriginTable,
    ) {
        // Copy all the nodes first.
        let mut begin_1: __hash_const_iterator_8a8b = nodes.begin();
        let end_1: __hash_const_iterator_8a8b = nodes.end();
        while op_ne___hash_const_iterator_8a8b_ref(begin_1, end_1) {
            {
                let original = *begin_1.op_deref();
                let _position = rt::scoped(SourcePositionTable_Scope::new(
                    source_positions,
                    SourcePositionTable::GetSourcePosition_Node_ptr(source_positions, original),
                ));
                let _origin_scope =
                    rt::scoped(NodeOriginTable_Scope::new(node_origins, c"copy nodes".as_ptr(), original));
                NodeMarker_usize::Set(
                    &raw mut (*this).node_map_,
                    original,
                    internal_ZoneVector_Node_ptr_45226::size((*this).copies_).wrapping_add(1),
                );
                internal_ZoneVector_Node_ptr_45226::internal_push_back_Node_ptr_ref_deb3f(
                    (*this).copies_,
                    &raw const original,
                );
                for _ in 0..(*this).copy_count_ {
                    let copy = TFGraph::CloneNode(graph, original);
                    internal_ZoneVector_Node_ptr_45226::internal_push_back_Node_ptr_ref_deb3f(
                        (*this).copies_,
                        &raw const copy,
                    );
                }
            }
            __hash_const_iterator_8a8b::op_inc(&raw mut begin_1);
        }
        // Fix inputs of the copies.
        let mut begin_2: __hash_const_iterator_8a8b = nodes.begin();
        let end_2: __hash_const_iterator_8a8b = nodes.end();
        while op_ne___hash_const_iterator_8a8b_ref(begin_2, end_2) {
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
        nodes: iterator_range_Node_ptr_ptr,
        source_positions: *mut SourcePositionTable,
        node_origins: *mut NodeOriginTable,
    ) {
        // Copy all the nodes first.
        for original in rt::values(nodes.begin(), nodes.end()) {
            let _position = rt::scoped(SourcePositionTable_Scope::new(
                source_positions,
                SourcePositionTable::GetSourcePosition_Node_ptr(source_positions, original),
            ));
            let _origin_scope = rt::scoped(NodeOriginTable_Scope::new(node_origins, c"copy nodes".as_ptr(), original));
            NodeMarker_usize::Set(
                &raw mut (*this).node_map_,
                original,
                internal_ZoneVector_Node_ptr_45226::size((*this).copies_).wrapping_add(1),
            );
            internal_ZoneVector_Node_ptr_45226::internal_push_back_Node_ptr_ref_deb3f(
                (*this).copies_,
                &raw const original,
            );
            for _ in 0..(*this).copy_count_ {
                let copy = TFGraph::CloneNode(graph, original);
                internal_ZoneVector_Node_ptr_45226::internal_push_back_Node_ptr_ref_deb3f(
                    (*this).copies_,
                    &raw const copy,
                );
            }
        }
        // Fix inputs of the copies.
        for original in rt::values(nodes.begin(), nodes.end()) {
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
