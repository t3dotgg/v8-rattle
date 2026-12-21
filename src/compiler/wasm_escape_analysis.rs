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
use crate::src::compiler::node::{Edge, Node};
use crate::src::compiler::node_properties::NodeProperties;
use crate::src::compiler::opcodes::IrOpcodeValue;
use rt::{Place as _, Ptr, Text as _};

/// Eliminate allocated objects with no uses other than as store targets.
/// Future work: Also exclude phis and renamings from uses.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmEscapeAnalysis {
    pub base: AdvancedReducer,
    pub mcgraph: Ptr<MachineGraph>,
}

rt::derives!(WasmEscapeAnalysis, base: AdvancedReducer);

impl WasmEscapeAnalysis {
    #[inline]
    pub unsafe fn destroy(&self) { AdvancedReducer::destroy(self); }

    #[inline]
    pub unsafe fn new(editor: Ptr<AdvancedReducerEditor>, mcgraph: Ptr<MachineGraph>) -> Self {
        let mut this = Self { base: AdvancedReducer::new(editor), mcgraph };
        this.vptr = Ptr::new(rt::table!(WASM_ESCAPE_ANALYSIS_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn reducer_name(&self) -> Ptr<i8> { c"WasmEscapeAnalysis".p() }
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

impl WasmEscapeAnalysis {
    pub unsafe fn reduce(&self, node: Ptr<Node>) -> Reduction {
        match node.opcode() {
            IrOpcodeValue::AllocateRaw => self.reduce_allocate_raw(node),
            _ => Reducer::no_change(),
        }
    }

    pub unsafe fn reduce_allocate_raw(&self, node: Ptr<Node>) -> Reduction {
        rt::dcheck!(matches!(node.opcode(), IrOpcodeValue::AllocateRaw));
        // TODO(manoskouk): Account for phis that still have uses.

        // Collect all value edges of {node} in this vector.
        rt::scoped!(vector<Edge, allocator<Edge>>, value_edges = vector::<Edge, allocator<Edge>>::new());
        let range = node.use_edges();
        let begin = range.begin();
        let end = range.end();
        while begin.ne(end) {
            let edge = begin.deref();
            if NodeProperties::is_value_edge(edge) {
                if (matches!(edge.from().opcode(), IrOpcodeValue::Phi) && edge.from().use_edges().empty())
                    || (edge.index() == 0
                        && (matches!(edge.from().opcode(), IrOpcodeValue::StoreToObject)
                            || matches!(edge.from().opcode(), IrOpcodeValue::InitializeImmutableInObject)))
                {
                    // store_to_object, initialize_immutable_in_object and phis without uses can
                    // be replaced and do not require the allocation.
                    value_edges.push_back_copy(edge);
                } else {
                    // Allocation not reducible.
                    return Reducer::no_change();
                }
            }
            begin.inc();
        }
        // Remove all discovered stores from the effect chain.
        for edge in rt::values(value_edges.begin_mut().__i, value_edges.end_mut().__i) {
            rt::dcheck!(NodeProperties::is_value_edge(edge));
            let use_ = edge.from();
            if matches!(use_.opcode(), IrOpcodeValue::Phi) {
                rt::dcheck!(use_.use_edges().empty());
                // Useless phi. Kill it.
                use_.kill();
            } else {
                rt::dcheck!(edge.index() == 0);
                rt::dcheck!(!use_.is_dead());
                rt::dcheck!(
                    matches!(use_.opcode(), IrOpcodeValue::StoreToObject)
                        || matches!(use_.opcode(), IrOpcodeValue::InitializeImmutableInObject)
                );
                // The value stored by this store_to_object node might be another allocation
                // which has no more uses. Therefore we have to revisit it. Note that this
                // will not happen automatically: replace_with_value does not trigger
                // revisits of former inputs of the replaced node.
                let stored_value = NodeProperties::get_value_input(use_, 2);
                self.revisit(stored_value);
                self.replace_with_value(
                    use_,
                    self.mcgraph.dead(),
                    NodeProperties::get_effect_input(use_, 0),
                    self.mcgraph.dead(),
                );
                use_.kill();
            }
        }
        // Remove the allocation from the effect and control chains.
        self.replace_with_value(
            node,
            self.mcgraph.dead(),
            NodeProperties::get_effect_input(node, 0),
            NodeProperties::get_control_input(node, 0),
        );
        Reducer::changed(node)
    }
}
