// Copyright 2019 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/add-type-assertions-reducer.cc

use crate::lib::memory::allocator;
use crate::lib::vector::vector;
use crate::src::compiler::js_graph::JSGraph;
use crate::src::compiler::node::Node;
use crate::src::compiler::node_properties::NodeProperties;
use crate::src::compiler::opcodes::IrOpcodeValue;
use crate::src::compiler::schedule::{BasicBlock, Schedule};
use crate::src::compiler::simplified_operator::SimplifiedOperatorBuilder;
use crate::src::compiler::turbofan_graph::TFGraph;
use crate::src::zone::zone::Zone;
use rt::{Place as _, Ptr, Text as _};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AddTypeAssertionsImpl {
    pub jsgraph: Ptr<JSGraph>,
    pub schedule: Ptr<Schedule>,
    pub phase_zone: Ptr<Zone>,
    pub simplified: Ptr<SimplifiedOperatorBuilder>,
    pub graph: Ptr<TFGraph>,
}

impl AddTypeAssertionsImpl {
    pub unsafe fn run(&self) {
        let range = self.schedule.rpo_order_mut();
        for block in rt::values(range.begin_mut(), range.end_mut()) {
            self.process_block(block);
        }
    }

    pub unsafe fn process_block(&self, block: Ptr<BasicBlock>) {
        // To keep things simple, this only inserts type assertions for nodes that are
        // followed by an effectful operation in the same basic block. We could build
        // a proper new effect chain like in the former EffectControlLinearizer, but
        // right now, this doesn't quite seem worth the effort.
        rt::scoped!(
            vector<Ptr<Node>, allocator<Ptr<Node>>>,
            pending = vector::<Ptr<Node>, allocator<Ptr<Node>>>::new()
        );
        let mut inside_of_region = false;
        for node in rt::values(block.begin_mut(), block.end_mut()) {
            if matches!(node.opcode(), IrOpcodeValue::BeginRegion) {
                inside_of_region = true;
            } else if inside_of_region {
                if matches!(node.opcode(), IrOpcodeValue::FinishRegion) {
                    inside_of_region = false;
                }
                continue;
            }
            if node.op().effect_output_count() == 1 && node.op().effect_input_count() == 1 {
                for pending_node in rt::values(pending.begin_mut().__i, pending.end_mut().__i) {
                    self.insert_assertion(pending_node, node);
                }
                pending.clear();
            }
            if matches!(node.opcode(), IrOpcodeValue::AssertType)
                || matches!(node.opcode(), IrOpcodeValue::Allocate)
                || matches!(node.opcode(), IrOpcodeValue::ObjectState)
                || matches!(node.opcode(), IrOpcodeValue::ObjectId)
                || matches!(node.opcode(), IrOpcodeValue::Phi)
                || !NodeProperties::is_typed(node)
                || matches!(node.opcode(), IrOpcodeValue::Unreachable)
            {
                continue;
            }
            let type_ = NodeProperties::get_type(node);
            if type_.can_be_asserted() {
                pending.push_back_copy(node);
            }
        }
    }

    pub unsafe fn insert_assertion(&self, asserted: Ptr<Node>, effect_successor: Ptr<Node>) {
        let assertion = self.graph.new_node_with_2_nodes(
            self.simplified.assert_type(NodeProperties::get_type(asserted)),
            asserted,
            NodeProperties::get_effect_input(effect_successor, 0),
        );
        NodeProperties::replace_effect_input(effect_successor, assertion, 0);
    }
}

pub unsafe fn add_type_assertions(jsgraph: Ptr<JSGraph>, schedule: Ptr<Schedule>, phase_zone: Ptr<Zone>) {
    let mut t = rt::room!(AddTypeAssertionsImpl);
    t.jsgraph = jsgraph;
    t.schedule = schedule;
    t.phase_zone = phase_zone;
    t.simplified = t.jsgraph.simplified();
    t.graph = t.jsgraph.graph();
    t.run();
}
