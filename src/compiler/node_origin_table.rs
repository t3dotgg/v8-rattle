// Copyright 2014 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/node-origin-table.cc, src/compiler/node-origin-table.h

use std::ptr;
use crate::lib::ostream::{ostream, print_str};
use crate::src::compiler::node::Node;
use crate::src::compiler::node_aux_data::NodeAuxData;
use crate::src::compiler::turbofan_graph::{GraphDecorator, TFGraph};
use crate::src::zone::zone::{Zone, ZoneObject};
use rt::{Place as _, Ptr, Text as _};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NodeOrigin {
    pub phase_name: Ptr<i8>,
    pub reducer_name: Ptr<i8>,
    pub origin_kind: OriginKind,
    pub created_from: isize,
}

#[repr(u32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum OriginKind {
    WasmBytecode,
    GraphNode,
    JSBytecode,
}

impl NodeOrigin {
    #[inline]
    pub unsafe fn with_phase_name(phase_name: Ptr<i8>, reducer_name: Ptr<i8>, created_from: u32) -> Self {
        Self { phase_name, reducer_name, origin_kind: OriginKind::GraphNode, created_from: created_from as isize }
    }

    #[inline]
    pub unsafe fn with_phase_name_and_origin_kind(
        phase_name: Ptr<i8>,
        reducer_name: Ptr<i8>,
        origin_kind: OriginKind,
        created_from: usize,
    ) -> Self {
        Self { phase_name, reducer_name, origin_kind, created_from: created_from as isize }
    }

    #[inline]
    pub unsafe fn unknown() -> Self { Self::new() }

    #[inline]
    pub unsafe fn is_known(&self) -> bool { self.created_from >= 0 }

    #[inline]
    pub unsafe fn created_from(&self) -> isize { self.created_from }

    #[inline]
    pub unsafe fn reducer_name(&self) -> Ptr<i8> { self.reducer_name }

    #[inline]
    pub unsafe fn phase_name(&self) -> Ptr<i8> { self.phase_name }

    #[inline]
    pub unsafe fn eq(&self, o: Ptr<Self>) -> bool {
        self.phase_name == o.phase_name && self.reducer_name == o.reducer_name && self.created_from == o.created_from
    }

    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            phase_name: Ptr::new(rt::EMPTY.as_ptr()),
            reducer_name: Ptr::new(rt::EMPTY.as_ptr()),
            origin_kind: OriginKind::WasmBytecode,
            created_from: isize::MIN,
        }
    }
}

#[inline]
pub unsafe fn ne(lhs: Ptr<NodeOrigin>, rhs: Ptr<NodeOrigin>) -> bool { !(*lhs).eq(rhs) }

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NodeOriginTable {
    pub graph: Ptr<TFGraph>,
    pub decorator: Ptr<NodeOriginTableDecorator>,
    pub current_origin: NodeOrigin,
    pub current_bytecode_position: i32,
    pub current_phase_name: Ptr<i8>,
    pub previous_phase_name: Ptr<i8>,
    pub table: NodeAuxData<NodeOrigin>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NodeOriginTableScope {
    pub origins: Ptr<NodeOriginTable>,
    pub prev_origin: NodeOrigin,
}

impl NodeOriginTableScope {
    #[inline]
    pub unsafe fn new(origins: Ptr<NodeOriginTable>, reducer_name: Ptr<i8>, node: Ptr<Node>) -> Self {
        let mut this = Self { origins, prev_origin: NodeOrigin::unknown() };
        if !origins.is_null() {
            this.prev_origin = origins.current_origin;
            origins.m().current_origin =
                NodeOrigin::with_phase_name(origins.current_phase_name, reducer_name, node.id());
        }
        this
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        if !self.origins.is_null() {
            self.origins.m().current_origin = self.prev_origin;
        }
    }
}

impl rt::Destroy for NodeOriginTableScope {
    #[inline(always)]
    unsafe fn destroy(this: *mut NodeOriginTableScope) { NodeOriginTableScope::destroy(&*this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NodeOriginTablePhaseScope {
    pub origins: Ptr<NodeOriginTable>,
    pub prev_phase_name: Ptr<i8>,
}

impl rt::Destroy for NodeOriginTablePhaseScope {
    #[inline(always)]
    unsafe fn destroy(this: *mut NodeOriginTablePhaseScope) { NodeOriginTablePhaseScope::destroy(&*this) }
}

impl NodeOriginTable {
    #[inline]
    pub unsafe fn set_current_bytecode_position(&self, offset: i32) { self.m().current_bytecode_position = offset; }

    #[inline]
    pub unsafe fn get_current_bytecode_position(&self) -> i32 { self.current_bytecode_position }

    #[inline]
    pub unsafe fn previous_phase_name(&self) -> Ptr<i8> { self.previous_phase_name }

    #[inline]
    pub unsafe fn unknown_node_origin(zone: Ptr<Zone>) -> NodeOrigin { NodeOrigin::unknown() }
}

impl NodeOrigin {
    pub unsafe fn print_json(&self, out: Ptr<ostream>) {
        print_str(out, c"{ ".p());
        match self.origin_kind {
            OriginKind::GraphNode => {
                print_str(out, c"\"nodeId\" : ".p());
            }
            OriginKind::WasmBytecode | OriginKind::JSBytecode => {
                print_str(out, c"\"bytecodePosition\" : ".p());
            }
        }
        out.shl_isize(self.created_from());
        print_str(print_str(print_str(out, c", \"reducer\" : \"".p()), self.reducer_name()), c"\"".p());
        print_str(print_str(print_str(out, c", \"phase\" : \"".p()), self.phase_name()), c"\"".p());
        print_str(out, c"}".p());
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NodeOriginTableDecorator {
    pub base: GraphDecorator,
    pub origins: Ptr<NodeOriginTable>,
}

rt::derives!(NodeOriginTableDecorator, base: GraphDecorator);

impl NodeOriginTableDecorator {
    #[inline]
    pub unsafe fn destroy(&self) { GraphDecorator::destroy(self); }

    #[inline]
    pub unsafe fn new(origins: Ptr<NodeOriginTable>) -> Self {
        let mut this = Self { base: GraphDecorator::new(), origins };
        this.vptr = Ptr::new(rt::table!(NODE_ORIGIN_TABLE_DECORATOR_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn decorate(&self, node: Ptr<Node>) {
        self.origins.set_node_origin(node, self.origins.current_origin.p());
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NodeOriginTableDecoratorVtable {
    pub destroy: unsafe fn(*mut NodeOriginTableDecorator),
    pub delete: unsafe fn(*mut NodeOriginTableDecorator),
    pub decorate: unsafe fn(*mut NodeOriginTableDecorator, *mut Node),
}

pub static NODE_ORIGIN_TABLE_DECORATOR_VTABLE: rt::Const<(rt::VTable<NodeOriginTableDecoratorVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: NodeOriginTableDecoratorVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                ZoneObject::operator_delete(Ptr::new(p0 as *mut rt::c_void), size_of::<NodeOriginTableDecorator>());
            },
            decorate: |p0, p1| unsafe { (*p0).decorate(Ptr::new(p1)) },
        },
    },));

impl NodeOriginTablePhaseScope {
    pub unsafe fn construct(&self, origins: Ptr<NodeOriginTable>, phase_name: Ptr<i8>) {
        self.m().origins = origins;
        if !origins.is_null() {
            self.m().prev_phase_name = origins.current_phase_name;
            origins.m().current_phase_name = if phase_name.is_null() { c"unnamed".p() } else { phase_name };
        }
    }

    pub unsafe fn destroy(&self) {
        if !self.origins.is_null() {
            self.origins.m().previous_phase_name = self.origins.current_phase_name;
            self.origins.m().current_phase_name = self.prev_phase_name;
        }
    }
}

impl NodeOriginTable {
    pub unsafe fn construct(&self, graph: Ptr<TFGraph>) {
        self.m().graph = graph;
        self.m().decorator = Ptr::null();
        self.m().current_origin = NodeOrigin::unknown();
        self.m().current_bytecode_position = 0;
        self.m().current_phase_name = c"unknown".p();
        self.m().previous_phase_name = c"unknown".p();
        self.m().table = NodeAuxData::<NodeOrigin>::new(graph.zone());
    }

    pub unsafe fn construct_from_zone(&self, zone: Ptr<Zone>) {
        self.m().graph = Ptr::null();
        self.m().decorator = Ptr::null();
        self.m().current_origin = NodeOrigin::unknown();
        self.m().current_bytecode_position = 0;
        self.m().current_phase_name = c"unknown".p();
        self.m().previous_phase_name = c"unknown".p();
        self.m().table = NodeAuxData::<NodeOrigin>::new(zone);
    }

    pub unsafe fn add_decorator(&self) {
        rt::dcheck!(!self.graph.is_null());
        rt::dcheck!(self.decorator.is_null());
        self.m().decorator = self.graph.zone().make(NodeOriginTableDecorator::new(self.p()));
        self.graph.add_decorator(self.decorator.cast());
    }

    pub unsafe fn remove_decorator(&self) {
        rt::dcheck!(!self.graph.is_null());
        rt::dcheck!(!self.decorator.is_null());
        self.graph.remove_decorator(self.decorator.cast());
        self.m().decorator = Ptr::null();
    }

    pub unsafe fn get_node_origin(&self, node: Ptr<Node>) -> NodeOrigin { self.table.get_node_origin(node) }

    pub unsafe fn get_node_origin_u32(&self, id: u32) -> NodeOrigin { self.table.get_u32_node_origin(id) }

    pub unsafe fn set_node_origin(&self, node: Ptr<Node>, no: Ptr<NodeOrigin>) { self.table.set(node, no); }

    pub unsafe fn set_node_origin_u32(&self, id: u32, origin: u32) {
        self.table.set_u32(
            id,
            Ptr::to(&mut NodeOrigin::with_phase_name(self.current_phase_name, Ptr::new(rt::EMPTY.as_ptr()), origin)),
        );
    }

    pub unsafe fn set_node_origin_u32_with_phase_name(&self, id: u32, origin: u32, phase_name: Ptr<i8>) {
        self.table
            .set_u32(id, Ptr::to(&mut NodeOrigin::with_phase_name(phase_name, Ptr::new(rt::EMPTY.as_ptr()), origin)));
    }

    pub unsafe fn set_node_origin_u32_origin_kind(&self, id: u32, kind: OriginKind, origin: u32) {
        self.table.set_u32(
            id,
            Ptr::to(&mut NodeOrigin::with_phase_name_and_origin_kind(
                self.current_phase_name,
                Ptr::new(rt::EMPTY.as_ptr()),
                kind,
                origin as usize,
            )),
        );
    }

    pub unsafe fn print_json(&self, os: Ptr<ostream>) {
        print_str(os, c"{".p());
        let mut needs_comma = false;
        let begin = self.table.begin();
        let end = self.table.end();
        while begin.ne(end) {
            let i = begin.deref();
            let no = i.second;
            if no.is_known() {
                if needs_comma {
                    print_str(os, c",".p());
                }
                print_str(print_str(print_str(os, c"\"".p()).shl_usize(i.first), c"\"".p()), c": ".p());
                no.print_json(os);
                needs_comma = true;
            }
            begin.inc();
        }
        print_str(os, c"}".p());
    }
}
