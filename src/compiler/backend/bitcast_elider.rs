// Copyright 2016 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/backend/bitcast-elider.cc, src/compiler/backend/bitcast-elider.h

use crate::src::compiler::node::{Edge, Node, Node_UseEdges_iterator, Node_Uses_const_iterator};
use crate::src::compiler::node_marker::NodeMarker_bool;
use crate::src::compiler::opcodes::IrOpcode;
use crate::src::compiler::turbofan_graph::TFGraph;
use crate::src::copies::lib::queue::queue_Node_ptr_ZoneDeque_Node_ptr;
use crate::src::zone::zone::Zone;
use crate::src::zone::zone_containers::ZoneQueue_Node_ptr;

pub unsafe fn IsBitcast(node: *mut Node) -> bool {
    // We can only elide kBitcastTaggedToWordForTagAndSmiBits and
    // kBitcastWordToTaggedSigned because others might affect GC / safepoint
    // tables.
    Node::opcode(node) as i32 == IrOpcode::kBitcastTaggedToWordForTagAndSmiBits as i32
        || Node::opcode(node) as i32 == IrOpcode::kBitcastWordToTaggedSigned as i32
}

pub unsafe fn OwnedByWord32Op(node: *mut Node) -> bool {
    let range_1 = Node::uses(node);
    let mut begin_1: Node_Uses_const_iterator = range_1.begin();
    let end_1: Node_Uses_const_iterator = range_1.end();
    while begin_1.op_ne(end_1) {
        let use_: *mut Node = begin_1.op_deref();
        match Node::opcode(use_) {
            IrOpcode::kWord32Equal
            | IrOpcode::kInt32LessThan
            | IrOpcode::kInt32LessThanOrEqual
            | IrOpcode::kUint32LessThan
            | IrOpcode::kUint32LessThanOrEqual
            | IrOpcode::kChangeInt32ToInt64
            | IrOpcode::kWord32And
            | IrOpcode::kWord32Or
            | IrOpcode::kWord32Xor
            | IrOpcode::kWord32Shl
            | IrOpcode::kWord32Shr
            | IrOpcode::kWord32Sar
            | IrOpcode::kWord32Rol
            | IrOpcode::kWord32Ror
            | IrOpcode::kInt32Add
            | IrOpcode::kInt32AddWithOverflow
            | IrOpcode::kInt32Sub
            | IrOpcode::kInt32SubWithOverflow
            | IrOpcode::kInt32Mul
            | IrOpcode::kInt32MulWithOverflow
            | IrOpcode::kInt32MulHigh
            | IrOpcode::kInt32Div
            | IrOpcode::kInt32Mod
            | IrOpcode::kUint32Div
            | IrOpcode::kUint32Mod
            | IrOpcode::kUint32MulHigh => {}
            _ => return false,
        }
        Node_Uses_const_iterator::op_inc(&raw mut begin_1);
    }
    true
}

pub unsafe fn Replace(node: *mut Node, replacement: *mut Node) {
    let range_1 = Node::use_edges(node);
    let mut begin_1: Node_UseEdges_iterator = range_1.begin();
    let end_1: Node_UseEdges_iterator = range_1.end();
    while begin_1.op_ne(end_1) {
        let mut edge: Edge = begin_1.op_deref();
        Edge::UpdateTo(&raw mut edge, replacement);
        Node_UseEdges_iterator::op_inc(&raw mut begin_1);
    }
    Node::Kill(node);
}

impl BitcastElider {
    pub unsafe fn Enqueue(this: *mut Self, node: *mut Node) {
        if NodeMarker_bool::Get(&raw mut (*this).seen_, node) {
            return;
        }
        NodeMarker_bool::Set(&raw mut (*this).seen_, node, true);
        queue_Node_ptr_ZoneDeque_Node_ptr::__Cr_push_Node_ptr_ref_877c5(
            &raw mut (*this).to_visit_.base,
            &raw const node,
        );
    }

    pub unsafe fn Revisit(this: *mut Self, node: *mut Node) {
        queue_Node_ptr_ZoneDeque_Node_ptr::__Cr_push_Node_ptr_ref_877c5(
            &raw mut (*this).to_visit_.base,
            &raw const node,
        );
    }

    pub unsafe fn VisitNode(this: *mut Self, node: *mut Node) {
        let mut i: i32 = 0;
        while i < Node::InputCount(node) {
            'next: {
                let input = Node::InputAt(node, i);
                // This can happen as a result of previous replacements.
                if input.is_null() {
                    break 'next;
                }
                if Node::opcode(input) as i32 == IrOpcode::kTruncateInt64ToInt32 as i32 && OwnedByWord32Op(input) {
                    Replace(input, Node::InputAt(input, 0));
                    Self::Revisit(this, node);
                } else if (*this).is_builtin_ && IsBitcast(input) {
                    Replace(input, Node::InputAt(input, 0));
                    Self::Revisit(this, node);
                } else {
                    Self::Enqueue(this, input);
                }
            }
            i = i.wrapping_add(1);
        }
    }

    pub unsafe fn ProcessGraph(this: *mut Self) {
        Self::Enqueue(this, TFGraph::end((*this).graph_));
        while !queue_Node_ptr_ZoneDeque_Node_ptr::empty(&raw const (*this).to_visit_.base) {
            let node = *queue_Node_ptr_ZoneDeque_Node_ptr::front(&raw mut (*this).to_visit_.base);
            queue_Node_ptr_ZoneDeque_Node_ptr::pop(&raw mut (*this).to_visit_.base);
            Self::VisitNode(this, node);
        }
    }

    pub unsafe fn ctor(this: *mut Self, zone: *mut Zone, graph: *mut TFGraph, is_builtin: bool) {
        (*this).graph_ = graph;
        (*this).to_visit_ = ZoneQueue_Node_ptr::new(zone);
        NodeMarker_bool::ctor(&raw mut (*this).seen_, graph, 2);
        (*this).is_builtin_ = is_builtin;
    }

    pub unsafe fn Reduce(this: *mut Self) { Self::ProcessGraph(this); }
}

// Elide all the Bitcast and TruncateInt64ToInt32 nodes which are required by
// MachineGraphVerifier. This avoid generating redundant move instructions in
// instruction selection phase.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitcastElider {
    pub graph_: *mut TFGraph,
    pub to_visit_: ZoneQueue_Node_ptr,
    pub seen_: NodeMarker_bool,
    pub is_builtin_: bool,
}
