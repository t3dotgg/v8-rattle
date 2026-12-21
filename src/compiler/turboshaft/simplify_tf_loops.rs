// Copyright 2022 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/turboshaft/simplify-tf-loops.cc, src/compiler/turboshaft/simplify-tf-loops.h

use std::ptr;
use crate::src::base::small_vector::SmallVector;
use crate::src::compiler::common_operator::phi_representation_of;
use crate::src::compiler::feedback_source::FeedbackSource;
use crate::src::compiler::graph_reducer::{AdvancedReducer, Reducer, Reduction};
use crate::src::compiler::machine_graph::MachineGraph;
use crate::src::compiler::node::{Edge, Node};
use crate::src::compiler::node_properties::NodeProperties;
use crate::src::compiler::opcodes::IrOpcodeValue;
use rt::{Place as _, Ptr, Text as _};

/// Constrain loop nodes to have at most two inputs, by introducing additional
/// merges as needed.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct SimplifyTFLoops {
    pub base: AdvancedReducer,
    pub mcgraph: Ptr<MachineGraph>,
}

rt::derives!(SimplifyTFLoops, base: AdvancedReducer);

impl SimplifyTFLoops {
    #[inline]
    pub unsafe fn destroy(&self) { AdvancedReducer::destroy(self); }

    #[inline]
    pub unsafe fn reducer_name(&self) -> Ptr<i8> { c"SimplifyTFLoops".p() }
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
    type_info: ptr::null(),
    slots: SimplifyTFLoopsVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        reducer_name: |p0| unsafe { (*p0).reducer_name().raw() as *const i8 },
        finalize: |p0| unsafe { Ptr::new(p0 as *mut Reducer).finalize() },
        reduce: |p0, p1| unsafe { (*p0).reduce(Ptr::new(p1)) },
    },
},));

impl SimplifyTFLoops {
    pub unsafe fn reduce(&self, node: Ptr<Node>) -> Reduction {
        if !matches!(node.opcode(), IrOpcodeValue::Loop) {
            return Reducer::no_change();
        }
        if node.input_count() <= 2 {
            return Reducer::no_change();
        }
        let new_loop = self.mcgraph.graph().new_node_with_2_nodes(
            self.mcgraph.common().loop_(2, Ptr::to(&mut FeedbackSource::new())),
            node.input_at(0),
            node,
        );
        node.remove_input(0);
        NodeProperties::change_op(node, self.mcgraph.common().merge(node.input_count()));
        rt::object!(SmallVector<Edge, 4>, control_uses = <SmallVector<Edge, 4>>::construct());
        let range = node.use_edges();
        let begin = range.begin();
        let end = range.end();
        while begin.ne(end) {
            'next: {
                let mut edge = begin.deref();
                let use_ = edge.from();
                if !NodeProperties::is_phi(use_) {
                    control_uses.emplace_back(edge.p());
                    break 'next;
                }
                let dominating_input = use_.input_at(0);
                use_.remove_input(0);
                NodeProperties::change_op(
                    use_,
                    if matches!(use_.opcode(), IrOpcodeValue::Phi) {
                        self.mcgraph.common().phi(phi_representation_of(use_.op()), use_.input_count().wrapping_sub(1))
                    } else {
                        self.mcgraph.common().effect_phi(use_.input_count().wrapping_sub(1))
                    },
                );
                let new_phi = self.mcgraph.graph().new_node_with_3_nodes(
                    if matches!(use_.opcode(), IrOpcodeValue::Phi) {
                        self.mcgraph.common().phi(phi_representation_of(use_.op()), 2)
                    } else {
                        self.mcgraph.common().effect_phi(2)
                    },
                    dominating_input,
                    use_,
                    new_loop,
                );
                self.replace_with_value(use_, new_phi, new_phi, new_phi);
                // Restore the use <- new_phi edge we just broke.
                new_phi.replace_input(1, use_);
            }
            begin.inc();
        }
        for edge in rt::values(control_uses.begin_mut(), control_uses.end_mut()) {
            if edge.from() != new_loop {
                edge.from().replace_input(edge.index(), new_loop);
            }
        }
        Reducer::no_change()
    }
}
