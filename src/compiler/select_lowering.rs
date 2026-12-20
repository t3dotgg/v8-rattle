// Copyright 2014 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/select-lowering.cc, src/compiler/select-lowering.h

use crate::lib::array::array;
use crate::src::codegen::machine_type::MachineRepresentation;
use crate::src::compiler::common_operator::select_parameters_of;
use crate::src::compiler::graph_assembler::{GraphAssembler, GraphAssemblerLabel, JSGraphAssembler};
use crate::src::compiler::graph_reducer::{Reducer, Reduction};
use crate::src::compiler::node::Node;
use crate::src::compiler::opcodes::IrOpcodeValue;
use crate::src::compiler::turbofan_graph::TFGraph;

/// Lowers Select nodes to diamonds.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct SelectLowering {
    pub base: Reducer,
    pub graph_assembler: *mut JSGraphAssembler,
    pub start: *mut Node,
}

impl SelectLowering {
    #[inline]
    pub unsafe fn reducer_name(this: *const Self) -> *const i8 { c"SelectLowering".as_ptr() }

    #[inline]
    pub unsafe fn gasm(this: *const Self) -> *mut JSGraphAssembler { (*this).graph_assembler }

    #[inline]
    pub unsafe fn start(this: *const Self) -> *mut Node { (*this).start }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SelectLoweringVtable {
    pub destroy: unsafe fn(*mut SelectLowering),
    pub delete: unsafe fn(*mut SelectLowering),
    pub reducer_name: unsafe fn(*const SelectLowering) -> *const i8,
    pub finalize: unsafe fn(*mut SelectLowering),
    pub reduce: unsafe fn(*mut SelectLowering, *mut Node) -> Reduction,
}

pub static SELECT_LOWERING_VTABLE: rt::Const<(rt::VTable<SelectLoweringVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SelectLoweringVtable {
        destroy: SelectLowering::destroy,
        delete: |p0| unsafe {
            SelectLowering::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        reducer_name: SelectLowering::reducer_name,
        finalize: |p0| unsafe { Reducer::finalize(p0 as *mut Reducer) },
        reduce: SelectLowering::reduce,
    },
},));

impl SelectLowering {
    pub unsafe fn construct(this: *mut Self, graph_assembler: *mut JSGraphAssembler, graph: *mut TFGraph) {
        *(this as *mut Reducer) = Reducer::new();
        (*this).base.vptr = &raw const SELECT_LOWERING_VTABLE.0.0.slots as *const rt::Table;
        (*this).graph_assembler = graph_assembler;
        (*this).start = TFGraph::start(graph);
    }

    pub unsafe fn destroy(this: *mut Self) { Reducer::destroy(this as *mut Reducer); }

    pub unsafe fn reduce(this: *mut Self, node: *mut Node) -> Reduction {
        if !matches!(Node::opcode(node), IrOpcodeValue::Select) {
            return Reducer::no_change();
        }
        Self::lower_select(this, node)
    }

    pub unsafe fn lower_select(this: *mut Self, node: *mut Node) -> Reduction {
        let p = *select_parameters_of(Node::op(node));
        let condition = Node::input_at(node, 0);
        let vtrue = Node::input_at(node, 1);
        let vfalse = Node::input_at(node, 2);
        let mut reset_gasm = false;
        if GraphAssembler::control(Self::gasm(this) as *const GraphAssembler).base.to_node_ptr().is_null() {
            GraphAssembler::initialize_effect_control(
                Self::gasm(this) as *mut GraphAssembler,
                Self::start(this),
                Self::start(this),
            );
            reset_gasm = true;
        }
        let mut done = rt::room!(GraphAssemblerLabel<1>);
        GraphAssembler::make_label_machine_representation(
            &raw mut done,
            Self::gasm(this) as *mut GraphAssembler,
            p.representation(),
        );
        GraphAssembler::goto_if::<*mut Node>(Self::gasm(this) as *mut GraphAssembler, condition, &raw mut done, vtrue);
        GraphAssembler::goto::<*mut Node>(Self::gasm(this) as *mut GraphAssembler, &raw mut done, vfalse);
        GraphAssembler::bind::<1, array<*mut Node, 1>, array<MachineRepresentation, 1>>(
            Self::gasm(this) as *mut GraphAssembler,
            &raw mut done,
        );
        if reset_gasm {
            GraphAssembler::reset(Self::gasm(this) as *mut GraphAssembler);
        }
        Reducer::changed(<GraphAssemblerLabel<1>>::phi_at_2(&raw mut done, 0))
    }
}
