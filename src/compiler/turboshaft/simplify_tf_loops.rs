// Copyright 2022 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/turboshaft/simplify-tf-loops.cc, src/compiler/turboshaft/simplify-tf-loops.h

use crate::src::base::small_vector::{base_SmallVector_fb147, base_kInlineSize_b0ac7};
use crate::src::compiler::common_operator::{CommonOperatorBuilder, PhiRepresentationOf};
use crate::src::compiler::feedback_source::FeedbackSource;
use crate::src::compiler::graph_reducer::{AdvancedReducer, Reducer, Reduction};
use crate::src::compiler::machine_graph::MachineGraph;
use crate::src::compiler::node::{Edge, Node, Node_UseEdges_iterator};
use crate::src::compiler::node_properties::NodeProperties;
use crate::src::compiler::opcodes::IrOpcode;
use crate::src::compiler::turbofan_graph::TFGraph;

impl SimplifyTFLoops {
    pub unsafe fn Reduce(this: *mut Self, node: *mut Node) -> Reduction {
        if Node::opcode(node) != IrOpcode::kLoop {
            return Reducer::NoChange();
        }
        if Node::InputCount(node) <= 2 {
            return Reducer::NoChange();
        }
        let new_loop = TFGraph::NewNode_Node_ptr_Node_ptr(
            MachineGraph::graph((*this).mcgraph_),
            CommonOperatorBuilder::Loop(MachineGraph::common((*this).mcgraph_), 2, &FeedbackSource::new()),
            Node::InputAt(node, 0),
            node,
        );
        Node::RemoveInput(node, 0);
        NodeProperties::ChangeOp(
            node,
            CommonOperatorBuilder::Merge(MachineGraph::common((*this).mcgraph_), Node::InputCount(node)),
        );
        rt::local!(control_uses, base_SmallVector_fb147<Edge, 4>);
        <base_SmallVector_fb147<Edge, 4>>::ctor::<{ base_kInlineSize_b0ac7 }>(control_uses);
        let _control_uses = rt::guard(control_uses);
        let range_1 = Node::use_edges(node);
        let mut begin_1 = range_1.begin();
        let end_1 = range_1.end();
        while begin_1.op_ne(end_1) {
            'next: {
                let mut edge = begin_1.op_deref();
                let use_ = edge.from();
                if !NodeProperties::IsPhi(use_) {
                    <base_SmallVector_fb147<Edge, 4>>::base_emplace_back_T_219_b70d1(control_uses, &raw mut edge);
                    break 'next;
                }
                let dominating_input = Node::InputAt(use_, 0);
                Node::RemoveInput(use_, 0);
                NodeProperties::ChangeOp(
                    use_,
                    if Node::opcode(use_) == IrOpcode::kPhi {
                        CommonOperatorBuilder::Phi(
                            MachineGraph::common((*this).mcgraph_),
                            PhiRepresentationOf(Node::op(use_)),
                            Node::InputCount(use_).wrapping_sub(1),
                        )
                    } else {
                        CommonOperatorBuilder::EffectPhi(
                            MachineGraph::common((*this).mcgraph_),
                            Node::InputCount(use_).wrapping_sub(1),
                        )
                    },
                );
                let new_phi = TFGraph::NewNode_Node_ptr_Node_ptr_Node_ptr(
                    MachineGraph::graph((*this).mcgraph_),
                    if Node::opcode(use_) == IrOpcode::kPhi {
                        CommonOperatorBuilder::Phi(
                            MachineGraph::common((*this).mcgraph_),
                            PhiRepresentationOf(Node::op(use_)),
                            2,
                        )
                    } else {
                        CommonOperatorBuilder::EffectPhi(MachineGraph::common((*this).mcgraph_), 2)
                    },
                    dominating_input,
                    use_,
                    new_loop,
                );
                AdvancedReducer::ReplaceWithValue(this as *mut AdvancedReducer, use_, new_phi, new_phi, new_phi);
                // Restore the use <- new_phi edge we just broke.
                Node::ReplaceInput(new_phi, 1, use_);
            }
            Node_UseEdges_iterator::op_inc(&raw mut begin_1);
        }
        for edge in rt::values(
            <base_SmallVector_fb147<Edge, 4>>::begin(control_uses),
            <base_SmallVector_fb147<Edge, 4>>::end(control_uses),
        ) {
            if edge.from() != new_loop {
                Node::ReplaceInput(edge.from(), edge.index(), new_loop);
            }
        }
        Reducer::NoChange()
    }
}

/// Constrain loop nodes to have at most two inputs, by introducing additional
/// merges as needed.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct SimplifyTFLoops {
    pub base: AdvancedReducer,
    pub mcgraph_: *mut MachineGraph,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SimplifyTFLoops_vtable {
    pub destroy: unsafe fn(*mut SimplifyTFLoops),
    pub delete: unsafe fn(*mut SimplifyTFLoops),
    pub reducer_name: unsafe fn(*const SimplifyTFLoops) -> *const i8,
    pub Finalize: unsafe fn(*mut SimplifyTFLoops),
    pub Reduce: unsafe fn(*mut SimplifyTFLoops, *mut Node) -> Reduction,
}

pub static SimplifyTFLoops_VTABLE: rt::Const<(rt::VTable<SimplifyTFLoops_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SimplifyTFLoops_vtable {
        destroy: SimplifyTFLoops::dtor,
        delete: |p0| unsafe {
            SimplifyTFLoops::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        reducer_name: SimplifyTFLoops::reducer_name,
        Finalize: |p0| unsafe { Reducer::Finalize(p0 as *mut Reducer) },
        Reduce: SimplifyTFLoops::Reduce,
    },
},));

impl SimplifyTFLoops {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { AdvancedReducer::dtor(this as *mut AdvancedReducer); }

    #[inline]
    pub unsafe fn reducer_name(this: *const Self) -> *const i8 { c"SimplifyTFLoops".as_ptr() }
}
