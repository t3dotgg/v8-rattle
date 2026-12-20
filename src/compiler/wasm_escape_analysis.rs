// Copyright 2021 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/wasm-escape-analysis.cc, src/compiler/wasm-escape-analysis.h

use std::ptr;
use crate::lib::memory::allocator;
use crate::lib::vector::vector;
use crate::src::compiler::graph_reducer::{AdvancedReducer, AdvancedReducerEditor, Reducer, Reduction};
use crate::src::compiler::machine_graph::MachineGraph;
use crate::src::compiler::node::{Edge, Node, UseEdges, UseEdgesIterator};
use crate::src::compiler::node_properties::NodeProperties;
use crate::src::compiler::opcodes::IrOpcodeValue;

/// Eliminate allocated objects with no uses other than as store targets.
/// Future work: Also exclude phis and renamings from uses.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmEscapeAnalysis {
    pub base: AdvancedReducer,
    pub mcgraph: *mut MachineGraph,
}

impl WasmEscapeAnalysis {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { AdvancedReducer::destroy(this as *mut AdvancedReducer); }

    #[inline]
    pub unsafe fn new(editor: *mut AdvancedReducerEditor, mcgraph: *mut MachineGraph) -> Self {
        let mut this = Self { base: AdvancedReducer::new(editor), mcgraph };
        this.base.base.vptr = rt::table!(WASM_ESCAPE_ANALYSIS_VTABLE);
        this
    }

    #[inline]
    pub unsafe fn reducer_name(this: *const Self) -> *const i8 { c"WasmEscapeAnalysis".as_ptr() }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmEscapeAnalysisVtable {
    pub destroy: unsafe fn(*mut WasmEscapeAnalysis),
    pub delete: unsafe fn(*mut WasmEscapeAnalysis),
    pub reducer_name: unsafe fn(*const WasmEscapeAnalysis) -> *const i8,
    pub finalize: unsafe fn(*mut WasmEscapeAnalysis),
    pub reduce: unsafe fn(*mut WasmEscapeAnalysis, *mut Node) -> Reduction,
}

pub static WASM_ESCAPE_ANALYSIS_VTABLE: rt::Const<(rt::VTable<WasmEscapeAnalysisVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: WasmEscapeAnalysisVtable {
            destroy: WasmEscapeAnalysis::destroy,
            delete: |p0| unsafe {
                WasmEscapeAnalysis::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            reducer_name: WasmEscapeAnalysis::reducer_name,
            finalize: |p0| unsafe { Reducer::finalize(p0 as *mut Reducer) },
            reduce: WasmEscapeAnalysis::reduce,
        },
    },));

impl WasmEscapeAnalysis {
    pub unsafe fn reduce(this: *mut Self, node: *mut Node) -> Reduction {
        match Node::opcode(node) {
            IrOpcodeValue::AllocateRaw => Self::reduce_allocate_raw(this, node),
            _ => Reducer::no_change(),
        }
    }

    pub unsafe fn reduce_allocate_raw(this: *mut Self, node: *mut Node) -> Reduction {
        rt::dcheck!(matches!(Node::opcode(node), IrOpcodeValue::AllocateRaw));
        // TODO(manoskouk): Account for phis that still have uses.

        // Collect all value edges of {node} in this vector.
        rt::scoped!(vector<Edge, allocator<Edge>>, value_edges = vector::<Edge, allocator<Edge>>::new());
        let range = Node::use_edges(node);
        let mut begin = range.begin();
        let end = range.end();
        while begin.ne(end) {
            let edge = begin.deref();
            if NodeProperties::is_value_edge(edge) {
                if (matches!(Node::opcode(edge.from()), IrOpcodeValue::Phi)
                    && UseEdges::empty(&Node::use_edges(edge.from())))
                    || (edge.index() == 0
                        && (matches!(Node::opcode(edge.from()), IrOpcodeValue::StoreToObject)
                            || matches!(Node::opcode(edge.from()), IrOpcodeValue::InitializeImmutableInObject)))
                {
                    // store_to_object, initialize_immutable_in_object and phis without uses can
                    // be replaced and do not require the allocation.
                    vector::push_back_copy(&raw mut value_edges, edge);
                } else {
                    // Allocation not reducible.
                    return Reducer::no_change();
                }
            }
            UseEdgesIterator::inc(&raw mut begin);
        }
        // Remove all discovered stores from the effect chain.
        for edge in rt::values(vector::begin_mut(&raw mut value_edges).__i, vector::end_mut(&raw mut value_edges).__i) {
            rt::dcheck!(NodeProperties::is_value_edge(edge));
            let use_ = edge.from();
            if matches!(Node::opcode(use_), IrOpcodeValue::Phi) {
                rt::dcheck!(UseEdges::empty(&Node::use_edges(use_)));
                // Useless phi. Kill it.
                Node::kill(use_);
            } else {
                rt::dcheck!(edge.index() == 0);
                rt::dcheck!(!Node::is_dead(use_));
                rt::dcheck!(
                    matches!(Node::opcode(use_), IrOpcodeValue::StoreToObject)
                        || matches!(Node::opcode(use_), IrOpcodeValue::InitializeImmutableInObject)
                );
                // The value stored by this store_to_object node might be another allocation
                // which has no more uses. Therefore we have to revisit it. Note that this
                // will not happen automatically: replace_with_value does not trigger
                // revisits of former inputs of the replaced node.
                let stored_value = NodeProperties::get_value_input(use_, 2);
                AdvancedReducer::revisit(this as *mut AdvancedReducer, stored_value);
                AdvancedReducer::replace_with_value(
                    this as *mut AdvancedReducer,
                    use_,
                    MachineGraph::dead((*this).mcgraph),
                    NodeProperties::get_effect_input(use_, 0),
                    MachineGraph::dead((*this).mcgraph),
                );
                Node::kill(use_);
            }
        }
        // Remove the allocation from the effect and control chains.
        AdvancedReducer::replace_with_value(
            this as *mut AdvancedReducer,
            node,
            MachineGraph::dead((*this).mcgraph),
            NodeProperties::get_effect_input(node, 0),
            NodeProperties::get_control_input(node, 0),
        );
        Reducer::changed(node)
    }
}
