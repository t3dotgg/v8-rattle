// Copyright 2014 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/select-lowering.cc, src/compiler/select-lowering.h

use std::ptr;
use crate::src::compiler::common_operator::select_parameters_of;
use crate::src::compiler::graph_assembler::{GraphAssemblerLabel, JSGraphAssembler};
use crate::src::compiler::graph_reducer::{Reducer, Reduction};
use crate::src::compiler::node::Node;
use crate::src::compiler::opcodes::IrOpcodeValue;
use crate::src::compiler::turbofan_graph::TFGraph;
use rt::{Place as _, Ptr, Text as _};

/// Lowers Select nodes to diamonds.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct SelectLowering {
    pub base: Reducer,
    pub graph_assembler: Ptr<JSGraphAssembler>,
    pub start: Ptr<Node>,
}

rt::derives!(SelectLowering, base: Reducer);

impl SelectLowering {
    #[inline]
    pub unsafe fn reducer_name(&self) -> Ptr<i8> { c"SelectLowering".p() }

    #[inline]
    pub unsafe fn gasm(&self) -> Ptr<JSGraphAssembler> { self.graph_assembler }

    #[inline]
    pub unsafe fn start(&self) -> Ptr<Node> { self.start }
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
    type_info: ptr::null(),
    slots: SelectLoweringVtable {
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

impl SelectLowering {
    pub unsafe fn construct(&self, graph_assembler: Ptr<JSGraphAssembler>, graph: Ptr<TFGraph>) {
        *self.p().cast::<Reducer>().m() = Reducer::new();
        self.m().vptr = Ptr::new(rt::table!(SELECT_LOWERING_VTABLE));
        self.m().graph_assembler = graph_assembler;
        self.m().start = graph.start();
    }

    pub unsafe fn destroy(&self) { Reducer::destroy(self); }

    pub unsafe fn reduce(&self, node: Ptr<Node>) -> Reduction {
        if !matches!(node.opcode(), IrOpcodeValue::Select) {
            return Reducer::no_change();
        }
        self.lower_select(node)
    }

    pub unsafe fn lower_select(&self, node: Ptr<Node>) -> Reduction {
        let p = *select_parameters_of(node.op());
        let condition = node.input_at(0);
        let vtrue = node.input_at(1);
        let vfalse = node.input_at(2);
        let mut reset_gasm = false;
        if self.gasm().control().to_node_ptr().is_null() {
            self.gasm().initialize_effect_control(self.start(), self.start());
            reset_gasm = true;
        }
        rt::local!(GraphAssemblerLabel<1>, mut done = self.gasm().make_label_with_rep(p.representation()));
        self.gasm().goto_if::<Ptr<Node>>(condition, done.p(), vtrue);
        self.gasm().goto::<Ptr<Node>>(done.p(), vfalse);
        self.gasm().bind::<1>(done.p());
        if reset_gasm {
            self.gasm().reset();
        }
        Reducer::changed(done.phi_at(0))
    }
}
