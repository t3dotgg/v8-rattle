// Copyright 2021 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/wasm-escape-analysis.cc, src/compiler/wasm-escape-analysis.h

use crate::src::compiler::graph_reducer::{AdvancedReducer, AdvancedReducer_Editor, Reducer, Reduction};
use crate::src::compiler::machine_graph::MachineGraph;
use crate::src::compiler::node::{Edge, Node, Node_UseEdges, Node_UseEdges_iterator};
use crate::src::compiler::node_properties::NodeProperties;
use crate::src::compiler::opcodes::IrOpcode;
use crate::src::copies::lib::__vector::vector::__Cr_vector_Edge_bf4dd;

impl WasmEscapeAnalysis {
    pub unsafe fn Reduce(this: *mut Self, node: *mut Node) -> Reduction {
        match Node::opcode(node) {
            IrOpcode::kAllocateRaw => Self::ReduceAllocateRaw(this, node),
            _ => Reducer::NoChange(),
        }
    }

    pub unsafe fn ReduceAllocateRaw(this: *mut Self, node: *mut Node) -> Reduction {
        // Collect all value edges of {node} in this vector.
        let mut value_edges = __Cr_vector_Edge_bf4dd::new();
        let _value_edges = rt::guard(&raw mut value_edges);
        let range_1 = Node::use_edges(node);
        let mut begin_1: Node_UseEdges_iterator = range_1.begin();
        let end_1: Node_UseEdges_iterator = range_1.end();
        while begin_1.op_ne(end_1) {
            let edge: Edge = begin_1.op_deref();
            if NodeProperties::IsValueEdge(edge) {
                if (Node::opcode(edge.from()) as i32 == IrOpcode::kPhi as i32
                    && Node_UseEdges::empty(&Node::use_edges(edge.from())))
                    || (edge.index() == 0
                        && (Node::opcode(edge.from()) as i32 == IrOpcode::kStoreToObject as i32
                            || Node::opcode(edge.from()) as i32 == IrOpcode::kInitializeImmutableInObject as i32))
                {
                    // StoreToObject, InitializeImmutableInObject and phis without uses can
                    // be replaced and do not require the allocation.
                    __Cr_vector_Edge_bf4dd::push_back(&raw mut value_edges, &raw const edge);
                } else {
                    // Allocation not reducible.
                    return Reducer::NoChange();
                }
            }
            Node_UseEdges_iterator::op_inc(&raw mut begin_1);
        }
        // Remove all discovered stores from the effect chain.
        for edge in rt::values(
            __Cr_vector_Edge_bf4dd::begin(&raw mut value_edges).__i_,
            __Cr_vector_Edge_bf4dd::end(&raw mut value_edges).__i_,
        ) {
            let use_: *mut Node = edge.from();
            if Node::opcode(use_) as i32 == IrOpcode::kPhi as i32 {
                // Useless phi. Kill it.
                Node::Kill(use_);
            } else {
                // The value stored by this StoreToObject node might be another allocation
                // which has no more uses. Therefore we have to revisit it. Note that this
                // will not happen automatically: ReplaceWithValue does not trigger
                // revisits of former inputs of the replaced node.
                let stored_value = NodeProperties::GetValueInput(use_, 2);
                AdvancedReducer::Revisit(this as *mut AdvancedReducer, stored_value);
                AdvancedReducer::ReplaceWithValue(
                    this as *mut AdvancedReducer,
                    use_,
                    MachineGraph::Dead((*this).mcgraph_),
                    NodeProperties::GetEffectInput(use_, 0),
                    MachineGraph::Dead((*this).mcgraph_),
                );
                Node::Kill(use_);
            }
        }
        // Remove the allocation from the effect and control chains.
        AdvancedReducer::ReplaceWithValue(
            this as *mut AdvancedReducer,
            node,
            MachineGraph::Dead((*this).mcgraph_),
            NodeProperties::GetEffectInput(node, 0),
            NodeProperties::GetControlInput(node, 0),
        );
        Reducer::Changed(node)
    }
}

// Eliminate allocated objects with no uses other than as store targets.
// Future work: Also exclude phis and renamings from uses.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmEscapeAnalysis {
    pub base: AdvancedReducer,
    pub mcgraph_: *mut MachineGraph,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmEscapeAnalysis_vtable {
    pub destroy: unsafe fn(*mut WasmEscapeAnalysis),
    pub delete: unsafe fn(*mut WasmEscapeAnalysis),
    pub reducer_name: unsafe fn(*const WasmEscapeAnalysis) -> *const i8,
    pub Finalize: unsafe fn(*mut WasmEscapeAnalysis),
    pub Reduce: unsafe fn(*mut WasmEscapeAnalysis, *mut Node) -> Reduction,
}

pub static WasmEscapeAnalysis_VTABLE: rt::Const<(rt::VTable<WasmEscapeAnalysis_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: WasmEscapeAnalysis_vtable {
            destroy: WasmEscapeAnalysis::dtor,
            delete: |p0| unsafe {
                WasmEscapeAnalysis::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            reducer_name: WasmEscapeAnalysis::reducer_name,
            Finalize: |p0| unsafe { Reducer::Finalize(p0 as *mut Reducer) },
            Reduce: WasmEscapeAnalysis::Reduce,
        },
    },));

impl WasmEscapeAnalysis {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { AdvancedReducer::dtor(this as *mut AdvancedReducer); }

    #[inline]
    pub unsafe fn new(editor: *mut AdvancedReducer_Editor, mcgraph: *mut MachineGraph) -> Self {
        let mut this = Self { base: AdvancedReducer::new(editor), mcgraph_: mcgraph };
        this.base.base.vptr = &raw const WasmEscapeAnalysis_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn reducer_name(this: *const Self) -> *const i8 { c"WasmEscapeAnalysis".as_ptr() }
}
