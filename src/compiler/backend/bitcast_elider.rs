// Copyright 2016 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/backend/bitcast-elider.cc, src/compiler/backend/bitcast-elider.h

use crate::lib::queue::queue;
use crate::src::compiler::node::{Edge, Node, UseEdgesIterator, UsesConstIterator};
use crate::src::compiler::node_marker::NodeMarker;
use crate::src::compiler::opcodes::IrOpcodeValue;
use crate::src::compiler::turbofan_graph::TFGraph;
use crate::src::zone::zone::Zone;
use crate::src::zone::zone_containers::{NodeDeque, ZoneQueue};

/// Elide all the Bitcast and TruncateInt64ToInt32 nodes which are required by
/// MachineGraphVerifier. This avoid generating redundant move instructions in
/// instruction selection phase.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitcastElider {
    pub graph: *mut TFGraph,
    pub to_visit: ZoneQueue<*mut Node>,
    pub seen: NodeMarker<bool>,
    pub is_builtin: bool,
}

pub unsafe fn is_bitcast(node: *mut Node) -> bool {
    // We can only elide BitcastTaggedToWordForTagAndSmiBits and
    // BitcastWordToTaggedSigned because others might affect GC / safepoint
    // tables.
    matches!(Node::opcode(node), IrOpcodeValue::BitcastTaggedToWordForTagAndSmiBits)
        || matches!(Node::opcode(node), IrOpcodeValue::BitcastWordToTaggedSigned)
}

pub unsafe fn owned_by_word32_op(node: *mut Node) -> bool {
    let range = Node::uses(node);
    let mut begin = range.begin();
    let end = range.end();
    while begin.ne(end) {
        let use_ = begin.deref();
        match Node::opcode(use_) {
            IrOpcodeValue::Word32Equal
            | IrOpcodeValue::Int32LessThan
            | IrOpcodeValue::Int32LessThanOrEqual
            | IrOpcodeValue::Uint32LessThan
            | IrOpcodeValue::Uint32LessThanOrEqual
            | IrOpcodeValue::ChangeInt32ToInt64
            | IrOpcodeValue::Word32And
            | IrOpcodeValue::Word32Or
            | IrOpcodeValue::Word32Xor
            | IrOpcodeValue::Word32Shl
            | IrOpcodeValue::Word32Shr
            | IrOpcodeValue::Word32Sar
            | IrOpcodeValue::Word32Rol
            | IrOpcodeValue::Word32Ror
            | IrOpcodeValue::Int32Add
            | IrOpcodeValue::Int32AddWithOverflow
            | IrOpcodeValue::Int32Sub
            | IrOpcodeValue::Int32SubWithOverflow
            | IrOpcodeValue::Int32Mul
            | IrOpcodeValue::Int32MulWithOverflow
            | IrOpcodeValue::Int32MulHigh
            | IrOpcodeValue::Int32Div
            | IrOpcodeValue::Int32Mod
            | IrOpcodeValue::Uint32Div
            | IrOpcodeValue::Uint32Mod
            | IrOpcodeValue::Uint32MulHigh => {}
            _ => return false,
        }
        UsesConstIterator::inc(&raw mut begin);
    }
    true
}

pub unsafe fn replace(node: *mut Node, replacement: *mut Node) {
    let range = Node::use_edges(node);
    let mut begin = range.begin();
    let end = range.end();
    while begin.ne(end) {
        let mut edge = begin.deref();
        Edge::update_to(&raw mut edge, replacement);
        UseEdgesIterator::inc(&raw mut begin);
    }
    Node::kill(node);
}

impl BitcastElider {
    pub unsafe fn enqueue(this: *mut Self, node: *mut Node) {
        if NodeMarker::<bool>::get(&raw mut (*this).seen, node) {
            return;
        }
        NodeMarker::<bool>::set(&raw mut (*this).seen, node, true);
        queue::<*mut Node, NodeDeque>::push_copy(&raw mut (*this).to_visit.base, &raw const node);
    }

    pub unsafe fn revisit(this: *mut Self, node: *mut Node) {
        queue::<*mut Node, NodeDeque>::push_copy(&raw mut (*this).to_visit.base, &raw const node);
    }

    pub unsafe fn visit_node(this: *mut Self, node: *mut Node) {
        let mut i: i32 = 0;
        while i < Node::input_count(node) {
            'next: {
                let input = Node::input_at(node, i);
                // This can happen as a result of previous replacements.
                if input.is_null() {
                    break 'next;
                }
                if matches!(Node::opcode(input), IrOpcodeValue::TruncateInt64ToInt32) && owned_by_word32_op(input) {
                    replace(input, Node::input_at(input, 0));
                    Self::revisit(this, node);
                } else if (*this).is_builtin && is_bitcast(input) {
                    replace(input, Node::input_at(input, 0));
                    Self::revisit(this, node);
                } else {
                    Self::enqueue(this, input);
                }
            }
            i += 1;
        }
    }

    pub unsafe fn process_graph(this: *mut Self) {
        Self::enqueue(this, TFGraph::end((*this).graph));
        while !queue::<*mut Node, NodeDeque>::empty(&raw const (*this).to_visit.base) {
            let node = *queue::<*mut Node, NodeDeque>::front(&raw mut (*this).to_visit.base);
            queue::<*mut Node, NodeDeque>::pop::<64>(&raw mut (*this).to_visit.base);
            Self::visit_node(this, node);
        }
    }

    pub unsafe fn construct(this: *mut Self, zone: *mut Zone, graph: *mut TFGraph, is_builtin: bool) {
        (*this).graph = graph;
        (*this).to_visit = ZoneQueue::<*mut Node>::new(zone);
        NodeMarker::<bool>::construct(&raw mut (*this).seen, graph, 2);
        (*this).is_builtin = is_builtin;
    }

    pub unsafe fn reduce(this: *mut Self) { Self::process_graph(this); }
}
