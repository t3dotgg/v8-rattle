// Copyright 2022 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/turboshaft/simplify-tf-loops.cc, src/compiler/turboshaft/simplify-tf-loops.h

use crate::src::base::small_vector::SmallVector;
use crate::src::compiler::common_operator::{CommonOperatorBuilder, phi_representation_of};
use crate::src::compiler::feedback_source::FeedbackSource;
use crate::src::compiler::graph_reducer::{AdvancedReducer, Reducer, Reduction};
use crate::src::compiler::machine_graph::MachineGraph;
use crate::src::compiler::node::{Edge, Node, UseEdgesIterator};
use crate::src::compiler::node_properties::NodeProperties;
use crate::src::compiler::opcodes::IrOpcodeValue;
use crate::src::compiler::turbofan_graph::TFGraph;
use crate::src::copies::base::small_vector::INLINE_SIZE_4;

/// Constrain loop nodes to have at most two inputs, by introducing additional
/// merges as needed.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct SimplifyTFLoops {
    pub base: AdvancedReducer,
    pub mcgraph: *mut MachineGraph,
}

impl SimplifyTFLoops {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { AdvancedReducer::destroy(this as *mut AdvancedReducer); }

    #[inline]
    pub unsafe fn reducer_name(this: *const Self) -> *const i8 { c"SimplifyTFLoops".as_ptr() }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SimplifyTFLoopsVtable {
    pub destroy: unsafe fn(*mut SimplifyTFLoops),
    pub delete: unsafe fn(*mut SimplifyTFLoops),
    pub reducer_name: unsafe fn(*const SimplifyTFLoops) -> *const i8,
    pub finalize: unsafe fn(*mut SimplifyTFLoops),
    pub reduce: unsafe fn(*mut SimplifyTFLoops, *mut Node) -> Reduction,
}

pub static SIMPLIFY_TF_LOOPS_VTABLE: rt::Const<(rt::VTable<SimplifyTFLoopsVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SimplifyTFLoopsVtable {
        destroy: SimplifyTFLoops::destroy,
        delete: |p0| unsafe {
            SimplifyTFLoops::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        reducer_name: SimplifyTFLoops::reducer_name,
        finalize: |p0| unsafe { Reducer::finalize(p0 as *mut Reducer) },
        reduce: SimplifyTFLoops::reduce,
    },
},));

impl SimplifyTFLoops {
    pub unsafe fn reduce(this: *mut Self, node: *mut Node) -> Reduction {
        if !matches!(Node::opcode(node), IrOpcodeValue::Loop) {
            return Reducer::no_change();
        }
        if Node::input_count(node) <= 2 {
            return Reducer::no_change();
        }
        let new_loop = TFGraph::new_node_node_operator_node(
            MachineGraph::graph((*this).mcgraph),
            CommonOperatorBuilder::loop_(MachineGraph::common((*this).mcgraph), 2, &FeedbackSource::new()),
            Node::input_at(node, 0),
            node,
        );
        Node::remove_input(node, 0);
        NodeProperties::change_op(
            node,
            CommonOperatorBuilder::merge(MachineGraph::common((*this).mcgraph), Node::input_count(node)),
        );
        rt::object!(SmallVector<Edge, 4>, control_uses = <SmallVector<Edge, 4>>::construct::<{ INLINE_SIZE_4 }>());
        let range = Node::use_edges(node);
        let mut begin = range.begin();
        let end = range.end();
        while begin.ne(end) {
            'next: {
                let mut edge = begin.deref();
                let use_ = edge.from();
                if !NodeProperties::is_phi(use_) {
                    <SmallVector<Edge, 4>>::emplace_back(control_uses, &raw mut edge);
                    break 'next;
                }
                let dominating_input = Node::input_at(use_, 0);
                Node::remove_input(use_, 0);
                NodeProperties::change_op(
                    use_,
                    if matches!(Node::opcode(use_), IrOpcodeValue::Phi) {
                        CommonOperatorBuilder::phi(
                            MachineGraph::common((*this).mcgraph),
                            phi_representation_of(Node::op(use_)),
                            Node::input_count(use_).wrapping_sub(1),
                        )
                    } else {
                        CommonOperatorBuilder::effect_phi(
                            MachineGraph::common((*this).mcgraph),
                            Node::input_count(use_).wrapping_sub(1),
                        )
                    },
                );
                let new_phi = TFGraph::new_node_node_node_operator_3(
                    MachineGraph::graph((*this).mcgraph),
                    if matches!(Node::opcode(use_), IrOpcodeValue::Phi) {
                        CommonOperatorBuilder::phi(
                            MachineGraph::common((*this).mcgraph),
                            phi_representation_of(Node::op(use_)),
                            2,
                        )
                    } else {
                        CommonOperatorBuilder::effect_phi(MachineGraph::common((*this).mcgraph), 2)
                    },
                    dominating_input,
                    use_,
                    new_loop,
                );
                AdvancedReducer::replace_with_value(this as *mut AdvancedReducer, use_, new_phi, new_phi, new_phi);
                // Restore the use <- new_phi edge we just broke.
                Node::replace_input(new_phi, 1, use_);
            }
            UseEdgesIterator::inc(&raw mut begin);
        }
        for edge in
            rt::values(<SmallVector<Edge, 4>>::begin_mut(control_uses), <SmallVector<Edge, 4>>::end_mut(control_uses))
        {
            if edge.from() != new_loop {
                Node::replace_input(edge.from(), edge.index(), new_loop);
            }
        }
        Reducer::no_change()
    }
}
