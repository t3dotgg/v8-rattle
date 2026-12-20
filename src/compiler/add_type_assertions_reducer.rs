// Copyright 2019 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/add-type-assertions-reducer.cc

use crate::src::compiler::js_graph::JSGraph;
use crate::src::compiler::machine_graph::MachineGraph;
use crate::src::compiler::node::Node;
use crate::src::compiler::node_properties::NodeProperties;
use crate::src::compiler::opcodes::IrOpcode;
use crate::src::compiler::operator::Operator;
use crate::src::compiler::schedule::{BasicBlock, Schedule};
use crate::src::compiler::simplified_operator::SimplifiedOperatorBuilder;
use crate::src::compiler::turbofan_graph::TFGraph;
use crate::src::compiler::turbofan_types::Type;
use crate::src::copies::lib::__vector::vector::__Cr_vector_Node_ptr_6063a;
use crate::src::zone::zone::Zone;
use crate::src::zone::zone_containers::internal_ZoneVector_BasicBlock_ptr_6b328;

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
    pub unsafe fn Run(this: *mut Self) {
        let range_1: *mut internal_ZoneVector_BasicBlock_ptr_6b328 = Schedule::rpo_order((*this).schedule);
        for block in rt::values(
            internal_ZoneVector_BasicBlock_ptr_6b328::begin(range_1),
            internal_ZoneVector_BasicBlock_ptr_6b328::end(range_1),
        ) {
            Self::ProcessBlock(this, block);
        }
    }

    pub unsafe fn ProcessBlock(this: *mut Self, block: *mut BasicBlock) {
        // To keep things simple, this only inserts type assertions for nodes that are
        // followed by an effectful operation in the same basic block. We could build
        // a proper new effect chain like in the former EffectControlLinearizer, but
        // right now, this doesn't quite seem worth the effort.
        let mut pending = __Cr_vector_Node_ptr_6063a::new();
        let _pending = rt::guard(&raw mut pending);
        let mut inside_of_region: bool = false;
        let range_1: *mut BasicBlock = block;
        for node in rt::values(BasicBlock::begin(range_1), BasicBlock::end(range_1)) {
            if Node::opcode(node) as i32 == IrOpcode::kBeginRegion as i32 {
                inside_of_region = true;
            } else if inside_of_region {
                if Node::opcode(node) as i32 == IrOpcode::kFinishRegion as i32 {
                    inside_of_region = false;
                }
                continue;
            }
            if Operator::EffectOutputCount(Node::op(node)) == 1 && Operator::EffectInputCount(Node::op(node)) == 1 {
                for pending_node in rt::values(
                    __Cr_vector_Node_ptr_6063a::begin(&raw mut pending).__i_,
                    __Cr_vector_Node_ptr_6063a::end(&raw mut pending).__i_,
                ) {
                    Self::InsertAssertion(this, pending_node, node);
                }
                __Cr_vector_Node_ptr_6063a::clear(&raw mut pending);
            }
            if Node::opcode(node) as i32 == IrOpcode::kAssertType as i32
                || Node::opcode(node) as i32 == IrOpcode::kAllocate as i32
                || Node::opcode(node) as i32 == IrOpcode::kObjectState as i32
                || Node::opcode(node) as i32 == IrOpcode::kObjectId as i32
                || Node::opcode(node) as i32 == IrOpcode::kPhi as i32
                || !NodeProperties::IsTyped(node)
                || Node::opcode(node) as i32 == IrOpcode::kUnreachable as i32
            {
                continue;
            }
            let type_ = NodeProperties::GetType(node);
            if Type::CanBeAsserted(&raw const type_) {
                __Cr_vector_Node_ptr_6063a::__Cr_push_back_Node_ptr_ref_92d29(&raw mut pending, &raw const node);
            }
        }
    }

    pub unsafe fn InsertAssertion(this: *mut Self, asserted: *mut Node, effect_successor: *mut Node) {
        let assertion = TFGraph::NewNode_Node_ptr_Node_ptr(
            (*this).graph,
            SimplifiedOperatorBuilder::AssertType((*this).simplified, NodeProperties::GetType(asserted)),
            asserted,
            NodeProperties::GetEffectInput(effect_successor, 0),
        );
        NodeProperties::ReplaceEffectInput(effect_successor, assertion, 0);
    }
}

pub unsafe fn AddTypeAssertions(jsgraph: *mut JSGraph, schedule: *mut Schedule, phase_zone: *mut Zone) {
    {
        let mut t_1 = rt::room!(AddTypeAssertionsImpl);
        t_1.jsgraph = jsgraph;
        t_1.schedule = schedule;
        t_1.phase_zone = phase_zone;
        t_1.simplified = JSGraph::simplified(t_1.jsgraph);
        t_1.graph = MachineGraph::graph(t_1.jsgraph as *const MachineGraph);
        AddTypeAssertionsImpl::Run(&raw mut t_1);
    }
}
