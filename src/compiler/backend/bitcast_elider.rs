// Copyright 2016 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/backend/bitcast-elider.cc, src/compiler/backend/bitcast-elider.h

use crate::src::compiler::node::Node;
use crate::src::compiler::node_marker::NodeMarker;
use crate::src::compiler::opcodes::IrOpcodeValue;
use crate::src::compiler::turbofan_graph::TFGraph;
use crate::src::zone::zone::Zone;
use crate::src::zone::zone_containers::ZoneQueue;
use rt::{Place as _, Ptr, Text as _};

/// Elide all the Bitcast and TruncateInt64ToInt32 nodes which are required by
/// MachineGraphVerifier. This avoid generating redundant move instructions in
/// instruction selection phase.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitcastElider {
    pub graph: Ptr<TFGraph>,
    pub to_visit: ZoneQueue<Ptr<Node>>,
    pub seen: NodeMarker<bool>,
    pub is_builtin: bool,
}

pub unsafe fn is_bitcast(node: Ptr<Node>) -> bool {
    // We can only elide BitcastTaggedToWordForTagAndSmiBits and
    // BitcastWordToTaggedSigned because others might affect GC / safepoint
    // tables.
    matches!(node.opcode(), IrOpcodeValue::BitcastTaggedToWordForTagAndSmiBits)
        || matches!(node.opcode(), IrOpcodeValue::BitcastWordToTaggedSigned)
}

pub unsafe fn owned_by_word32_op(node: Ptr<Node>) -> bool {
    let range = node.uses();
    let begin = range.begin();
    let end = range.end();
    while begin.ne(end) {
        let use_ = begin.deref();
        match use_.opcode() {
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
        begin.inc();
    }
    true
}

pub unsafe fn replace(node: Ptr<Node>, replacement: Ptr<Node>) {
    let range = node.use_edges();
    let begin = range.begin();
    let end = range.end();
    while begin.ne(end) {
        let edge = begin.deref();
        edge.update_to(replacement);
        begin.inc();
    }
    node.kill();
}

impl BitcastElider {
    pub unsafe fn enqueue(&self, node: Ptr<Node>) {
        if self.seen.get(node) {
            return;
        }
        self.seen.set(node, true);
        self.to_visit.push_copy(node.p());
    }

    pub unsafe fn revisit(&self, node: Ptr<Node>) { self.to_visit.push_copy(node.p()); }

    pub unsafe fn visit_node(&self, node: Ptr<Node>) {
        let mut i: i32 = 0;
        while i < node.input_count() {
            'next: {
                let input = node.input_at(i);
                // This can happen as a result of previous replacements.
                if input.is_null() {
                    break 'next;
                }
                if matches!(input.opcode(), IrOpcodeValue::TruncateInt64ToInt32) && owned_by_word32_op(input) {
                    replace(input, input.input_at(0));
                    self.revisit(node);
                } else if self.is_builtin && is_bitcast(input) {
                    replace(input, input.input_at(0));
                    self.revisit(node);
                } else {
                    self.enqueue(input);
                }
            }
            i += 1;
        }
    }

    pub unsafe fn process_graph(&self) {
        self.enqueue(self.graph.end());
        while !self.to_visit.empty() {
            let node = *self.to_visit.front();
            self.to_visit.pop();
            self.visit_node(node);
        }
    }

    pub unsafe fn construct(&self, zone: Ptr<Zone>, graph: Ptr<TFGraph>, is_builtin: bool) {
        self.m().graph = graph;
        self.m().to_visit = ZoneQueue::<Ptr<Node>>::new(zone);
        self.seen.construct(graph, 2);
        self.m().is_builtin = is_builtin;
    }

    pub unsafe fn reduce(&self) { self.process_graph(); }
}
