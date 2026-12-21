// Copyright 2014 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/compiler-source-position-table.cc, src/compiler/compiler-source-position-table.h

use std::ptr;
use crate::lib::ostream::{ostream, print_str};
use crate::src::codegen::source_position::SourcePosition;
use crate::src::compiler::node::Node;
use crate::src::compiler::node_aux_data::NodeAuxData;
use crate::src::compiler::turbofan_graph::{GraphDecorator, TFGraph};
use crate::src::zone::zone::{Zone, ZoneObject};
use rt::{Place as _, Ptr, Text as _};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SourcePositionTable {
    pub graph: Ptr<TFGraph>,
    pub decorator: Ptr<SourcePositionTableDecorator>,
    pub current_position: SourcePosition,
    pub table: NodeAuxData<SourcePosition>,
    pub enabled: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SourcePositionTableScope {
    pub source_positions: Ptr<SourcePositionTable>,
    pub prev_position: SourcePosition,
}

impl SourcePositionTableScope {
    #[inline]
    pub unsafe fn new(source_positions: Ptr<SourcePositionTable>, position: SourcePosition) -> Self {
        let this = Self { source_positions, prev_position: source_positions.current_position };
        this.init(position);
        this
    }

    #[inline]
    pub unsafe fn destroy(&self) { self.source_positions.m().current_position = self.prev_position; }

    #[inline]
    pub unsafe fn init(&self, position: SourcePosition) {
        if position.is_known() {
            self.source_positions.m().current_position = position;
        }
    }
}

impl rt::Destroy for SourcePositionTableScope {
    #[inline(always)]
    unsafe fn destroy(this: *mut SourcePositionTableScope) { SourcePositionTableScope::destroy(&*this) }
}

impl SourcePositionTable {
    #[inline]
    pub unsafe fn set_current_position(&self, pos: SourcePosition) { self.m().current_position = pos; }

    #[inline]
    pub unsafe fn get_current_position(&self) -> SourcePosition { self.current_position }

    #[inline]
    pub unsafe fn disable(&self) { self.m().enabled = false; }

    #[inline]
    pub unsafe fn enable(&self) { self.m().enabled = true; }

    #[inline]
    pub unsafe fn is_enabled(&self) -> bool { self.enabled }

    #[inline]
    pub unsafe fn unknown_source_position(zone: Ptr<Zone>) -> SourcePosition { SourcePosition::unknown() }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SourcePositionTableDecorator {
    pub base: GraphDecorator,
    pub source_positions: Ptr<SourcePositionTable>,
}

rt::derives!(SourcePositionTableDecorator, base: GraphDecorator);

impl SourcePositionTableDecorator {
    #[inline]
    pub unsafe fn destroy(&self) { GraphDecorator::destroy(self); }

    #[inline]
    pub unsafe fn new(source_positions: Ptr<SourcePositionTable>) -> Self {
        let mut this = Self { base: GraphDecorator::new(), source_positions };
        this.vptr = Ptr::new(rt::table!(SOURCE_POSITION_TABLE_DECORATOR_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn decorate(&self, node: Ptr<Node>) {
        self.source_positions.set_source_position(node, self.source_positions.current_position);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SourcePositionTableDecoratorVtable {
    pub destroy: unsafe fn(*mut SourcePositionTableDecorator),
    pub delete: unsafe fn(*mut SourcePositionTableDecorator),
    pub decorate: unsafe fn(*mut SourcePositionTableDecorator, *mut Node),
}

pub static SOURCE_POSITION_TABLE_DECORATOR_VTABLE: rt::Const<(rt::VTable<SourcePositionTableDecoratorVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: SourcePositionTableDecoratorVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                ZoneObject::operator_delete(Ptr::new(p0 as *mut rt::c_void), size_of::<SourcePositionTableDecorator>());
            },
            decorate: |p0, p1| unsafe { (*p0).decorate(Ptr::new(p1)) },
        },
    },));

impl SourcePositionTable {
    pub unsafe fn construct(&self, graph: Ptr<TFGraph>) {
        self.m().graph = graph;
        self.m().decorator = Ptr::null();
        self.m().current_position = SourcePosition::unknown();
        self.m().table = NodeAuxData::<SourcePosition>::new(graph.zone());
        self.m().enabled = true;
    }

    pub unsafe fn add_decorator(&self) {
        rt::dcheck!(self.decorator.is_null());
        if !self.enabled {
            return;
        }
        self.m().decorator = self.graph.zone().make(SourcePositionTableDecorator::new(self.p()));
        self.graph.add_decorator(self.decorator.cast());
    }

    pub unsafe fn remove_decorator(&self) {
        if !self.enabled {
            rt::dcheck!(self.decorator.is_null());
            return;
        }
        rt::dcheck!(!self.decorator.is_null());
        self.graph.remove_decorator(self.decorator.cast());
        self.m().decorator = Ptr::null();
    }

    pub unsafe fn get_source_position(&self, node: Ptr<Node>) -> SourcePosition { self.table.get_source_position(node) }

    pub unsafe fn get_source_position_u32(&self, id: u32) -> SourcePosition { self.table.get_u32_source_position(id) }

    pub unsafe fn set_source_position(&self, node: Ptr<Node>, position: SourcePosition) {
        rt::dcheck!(self.is_enabled());
        self.table.set(node, position.p());
    }

    pub unsafe fn print_json(&self, os: Ptr<ostream>) {
        print_str(os, c"{".p());
        let mut needs_comma = false;
        let begin = self.table.begin();
        let end = self.table.end();
        while begin.ne(end) {
            let i = begin.deref();
            let pos = i.second;
            if pos.is_known() {
                if needs_comma {
                    print_str(os, c",".p());
                }
                print_str(print_str(os, c"\"".p()).shl_usize(i.first), c"\" : ".p());
                pos.print_json(os);
                needs_comma = true;
            }
            begin.inc();
        }
        print_str(os, c"}".p());
    }
}
