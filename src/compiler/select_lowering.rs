// Copyright 2014 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/select-lowering.cc, src/compiler/select-lowering.h

use crate::src::compiler::common_operator::SelectParametersOf;
use crate::src::compiler::graph_assembler::{GraphAssembler, GraphAssemblerLabel_1, JSGraphAssembler};
use crate::src::compiler::graph_reducer::{Reducer, Reduction};
use crate::src::compiler::node::Node;
use crate::src::compiler::opcodes::IrOpcode;
use crate::src::compiler::turbofan_graph::TFGraph;

impl SelectLowering {
    pub unsafe fn ctor(this: *mut Self, graph_assembler: *mut JSGraphAssembler, graph: *mut TFGraph) {
        *(this as *mut Reducer) = Reducer::new();
        (*this).base.vptr = &raw const SelectLowering_VTABLE.0.0.slots as *const rt::Table;
        (*this).graph_assembler_ = graph_assembler;
        (*this).start_ = TFGraph::start(graph);
    }

    pub unsafe fn dtor(this: *mut Self) { Reducer::dtor(this as *mut Reducer); }

    pub unsafe fn Reduce(this: *mut Self, node: *mut Node) -> Reduction {
        if Node::opcode(node) != IrOpcode::kSelect {
            return Reducer::NoChange();
        }
        Self::LowerSelect(this, node)
    }

    pub unsafe fn LowerSelect(this: *mut Self, node: *mut Node) -> Reduction {
        let p = *SelectParametersOf(Node::op(node));
        let condition = Node::InputAt(node, 0);
        let vtrue = Node::InputAt(node, 1);
        let vfalse = Node::InputAt(node, 2);
        let mut reset_gasm = false;
        if GraphAssembler::control(Self::gasm(this) as *const GraphAssembler).base.to_Node_ptr().is_null() {
            GraphAssembler::InitializeEffectControl(
                Self::gasm(this) as *mut GraphAssembler,
                Self::start(this),
                Self::start(this),
            );
            reset_gasm = true;
        }
        let mut done = rt::room!(GraphAssemblerLabel_1);
        GraphAssembler::MakeLabel_MachineRepresentation(
            &raw mut done,
            Self::gasm(this) as *mut GraphAssembler,
            p.representation(),
        );
        GraphAssembler::GotoIf_Node_ptr(Self::gasm(this) as *mut GraphAssembler, condition, &raw mut done, vtrue);
        GraphAssembler::Goto_Node_ptr(Self::gasm(this) as *mut GraphAssembler, &raw mut done, vfalse);
        GraphAssembler::Bind::<1>(Self::gasm(this) as *mut GraphAssembler, &raw mut done);
        if reset_gasm {
            GraphAssembler::Reset(Self::gasm(this) as *mut GraphAssembler);
        }
        Reducer::Changed(GraphAssemblerLabel_1::compiler_PhiAt_usize_f98d5(&raw mut done, 0))
    }
}

/// Lowers Select nodes to diamonds.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct SelectLowering {
    pub base: Reducer,
    pub graph_assembler_: *mut JSGraphAssembler,
    pub start_: *mut Node,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SelectLowering_vtable {
    pub destroy: unsafe fn(*mut SelectLowering),
    pub delete: unsafe fn(*mut SelectLowering),
    pub reducer_name: unsafe fn(*const SelectLowering) -> *const i8,
    pub Finalize: unsafe fn(*mut SelectLowering),
    pub Reduce: unsafe fn(*mut SelectLowering, *mut Node) -> Reduction,
}

pub static SelectLowering_VTABLE: rt::Const<(rt::VTable<SelectLowering_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SelectLowering_vtable {
        destroy: SelectLowering::dtor,
        delete: |p0| unsafe {
            SelectLowering::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        reducer_name: SelectLowering::reducer_name,
        Finalize: |p0| unsafe { Reducer::Finalize(p0 as *mut Reducer) },
        Reduce: SelectLowering::Reduce,
    },
},));

impl SelectLowering {
    #[inline]
    pub unsafe fn reducer_name(this: *const Self) -> *const i8 { c"SelectLowering".as_ptr() }

    #[inline]
    pub unsafe fn gasm(this: *const Self) -> *mut JSGraphAssembler { (*this).graph_assembler_ }

    #[inline]
    pub unsafe fn start(this: *const Self) -> *mut Node { (*this).start_ }
}
