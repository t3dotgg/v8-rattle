// Copyright 2019 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/add-type-assertions-reducer.cc

use crate::lib::memory::allocator;
use crate::lib::vector::vector;
use crate::src::compiler::js_graph::JSGraph;
use crate::src::compiler::machine_graph::MachineGraph;
use crate::src::compiler::node::Node;
use crate::src::compiler::node_properties::NodeProperties;
use crate::src::compiler::opcodes::IrOpcodeValue;
use crate::src::compiler::operator::Operator;
use crate::src::compiler::schedule::{BasicBlock, Schedule};
use crate::src::compiler::simplified_operator::SimplifiedOperatorBuilder;
use crate::src::compiler::turbofan_graph::TFGraph;
use crate::src::compiler::turbofan_types::Type;
use crate::src::zone::zone::Zone;
use crate::src::zone::zone_containers::BasicBlockVector;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AddTypeAssertionsImpl {
    pub jsgraph: *mut JSGraph,
    pub schedule: *mut Schedule,
    pub phase_zone: *mut Zone,
    pub simplified: *mut SimplifiedOperatorBuilder,
    pub graph: *mut TFGraph,
}

impl AddTypeAssertionsImpl {
    pub unsafe fn run(this: *mut Self) {
        let range = Schedule::rpo_order_mut((*this).schedule);
        for block in rt::values(BasicBlockVector::begin_mut(range), BasicBlockVector::end_mut(range)) {
            Self::process_block(this, block);
        }
    }

    pub unsafe fn process_block(this: *mut Self, block: *mut BasicBlock) {
        // To keep things simple, this only inserts type assertions for nodes that are
        // followed by an effectful operation in the same basic block. We could build
        // a proper new effect chain like in the former EffectControlLinearizer, but
        // right now, this doesn't quite seem worth the effort.
        rt::scoped!(
            vector<*mut Node, allocator<*mut Node>>,
            pending = vector::<*mut Node, allocator<*mut Node>>::new()
        );
        let mut inside_of_region = false;
        for node in rt::values(BasicBlock::begin_mut(block), BasicBlock::end_mut(block)) {
            if matches!(Node::opcode(node), IrOpcodeValue::BeginRegion) {
                inside_of_region = true;
            } else if inside_of_region {
                if matches!(Node::opcode(node), IrOpcodeValue::FinishRegion) {
                    inside_of_region = false;
                }
                continue;
            }
            if Operator::effect_output_count(Node::op(node)) == 1 && Operator::effect_input_count(Node::op(node)) == 1 {
                for pending_node in rt::values(
                    vector::<*mut Node, allocator<*mut Node>>::begin_mut(&raw mut pending).__i,
                    vector::<*mut Node, allocator<*mut Node>>::end_mut(&raw mut pending).__i,
                ) {
                    Self::insert_assertion(this, pending_node, node);
                }
                vector::<*mut Node, allocator<*mut Node>>::clear(&raw mut pending);
            }
            if matches!(Node::opcode(node), IrOpcodeValue::AssertType)
                || matches!(Node::opcode(node), IrOpcodeValue::Allocate)
                || matches!(Node::opcode(node), IrOpcodeValue::ObjectState)
                || matches!(Node::opcode(node), IrOpcodeValue::ObjectId)
                || matches!(Node::opcode(node), IrOpcodeValue::Phi)
                || !NodeProperties::is_typed(node)
                || matches!(Node::opcode(node), IrOpcodeValue::Unreachable)
            {
                continue;
            }
            let type_ = NodeProperties::get_type(node);
            if Type::can_be_asserted(&raw const type_) {
                vector::<*mut Node, allocator<*mut Node>>::push_back_copy(&raw mut pending, node);
            }
        }
    }

    pub unsafe fn insert_assertion(this: *mut Self, asserted: *mut Node, effect_successor: *mut Node) {
        let assertion = TFGraph::new_node_node_operator_node(
            (*this).graph,
            SimplifiedOperatorBuilder::assert_type((*this).simplified, NodeProperties::get_type(asserted)),
            asserted,
            NodeProperties::get_effect_input(effect_successor, 0),
        );
        NodeProperties::replace_effect_input(effect_successor, assertion, 0);
    }
}

pub unsafe fn add_type_assertions(jsgraph: *mut JSGraph, schedule: *mut Schedule, phase_zone: *mut Zone) {
    {
        let mut t = rt::room!(AddTypeAssertionsImpl);
        t.jsgraph = jsgraph;
        t.schedule = schedule;
        t.phase_zone = phase_zone;
        t.simplified = JSGraph::simplified(t.jsgraph);
        t.graph = MachineGraph::graph(t.jsgraph as *const MachineGraph);
        AddTypeAssertionsImpl::run(&raw mut t);
    }
}
