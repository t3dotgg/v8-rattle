// Copyright 2014 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/node-origin-table.cc, src/compiler/node-origin-table.h

use crate::lib::ostream::{basic_ostream, print_str};
use crate::src::ast::ast_source_ranges;
use crate::src::compiler::compiler_source_position_table::Construct;
use crate::src::compiler::node::Node;
use crate::src::compiler::node_aux_data::{NodeAuxData, NodeAuxDataConstIterator};
use crate::src::compiler::turbofan_graph::{GraphDecorator, TFGraph};
use crate::src::zone::zone::{Zone, ZoneObject};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NodeOrigin {
    pub phase_name: *const i8,
    pub reducer_name: *const i8,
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
    pub unsafe fn with_phase_name(phase_name: *const i8, reducer_name: *const i8, created_from: u32) -> Self {
        Self { phase_name, reducer_name, origin_kind: OriginKind::GraphNode, created_from: created_from as isize }
    }

    #[inline]
    pub unsafe fn with_phase_name_and_origin_kind(
        phase_name: *const i8,
        reducer_name: *const i8,
        origin_kind: OriginKind,
        created_from: usize,
    ) -> Self {
        Self { phase_name, reducer_name, origin_kind, created_from: created_from as isize }
    }

    #[inline]
    pub unsafe fn unknown() -> Self { Self::new() }

    #[inline]
    pub unsafe fn is_known(this: *mut Self) -> bool { (*this).created_from >= 0 }

    #[inline]
    pub unsafe fn created_from(this: *const Self) -> isize { (*this).created_from }

    #[inline]
    pub unsafe fn reducer_name(this: *const Self) -> *const i8 { (*this).reducer_name }

    #[inline]
    pub unsafe fn phase_name(this: *const Self) -> *const i8 { (*this).phase_name }

    #[inline]
    pub unsafe fn eq(this: *const Self, o: *const Self) -> bool {
        (*this).phase_name == (*o).phase_name
            && (*this).reducer_name == (*o).reducer_name
            && (*this).created_from == (*o).created_from
    }

    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            phase_name: rt::EMPTY.as_ptr(),
            reducer_name: rt::EMPTY.as_ptr(),
            origin_kind: OriginKind::WasmBytecode,
            created_from: isize::MIN,
        }
    }
}

#[inline]
pub unsafe fn ne(lhs: *const NodeOrigin, rhs: *const NodeOrigin) -> bool { !NodeOrigin::eq(lhs, rhs) }

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NodeOriginTable {
    pub graph: *mut TFGraph,
    pub decorator: *mut NodeOriginTableDecorator,
    pub current_origin: NodeOrigin,
    pub current_bytecode_position: i32,
    pub current_phase_name: *const i8,
    pub previous_phase_name: *const i8,
    pub table: NodeAuxData<NodeOrigin>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NodeOriginTableScope {
    pub origins: *mut NodeOriginTable,
    pub prev_origin: NodeOrigin,
}

impl NodeOriginTableScope {
    #[inline]
    pub unsafe fn new(origins: *mut NodeOriginTable, reducer_name: *const i8, node: *mut Node) -> Self {
        let mut this = Self { origins, prev_origin: NodeOrigin::unknown() };
        if !origins.is_null() {
            this.prev_origin = (*origins).current_origin;
            (*origins).current_origin =
                NodeOrigin::with_phase_name((*origins).current_phase_name, reducer_name, Node::id(node));
        }
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        if !(*this).origins.is_null() {
            (*(*this).origins).current_origin = (*this).prev_origin;
        }
    }
}

impl rt::Destroy for NodeOriginTableScope {
    #[inline(always)]
    unsafe fn destroy(this: *mut NodeOriginTableScope) { NodeOriginTableScope::destroy(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NodeOriginTablePhaseScope {
    pub origins: *mut NodeOriginTable,
    pub prev_phase_name: *const i8,
}

impl rt::Destroy for NodeOriginTablePhaseScope {
    #[inline(always)]
    unsafe fn destroy(this: *mut NodeOriginTablePhaseScope) { NodeOriginTablePhaseScope::destroy(this) }
}

impl NodeOriginTable {
    #[inline]
    pub unsafe fn set_current_bytecode_position(this: *mut Self, offset: i32) {
        (*this).current_bytecode_position = offset;
    }

    #[inline]
    pub unsafe fn get_current_bytecode_position(this: *mut Self) -> i32 { (*this).current_bytecode_position }

    #[inline]
    pub unsafe fn previous_phase_name(this: *const Self) -> *const i8 { (*this).previous_phase_name }

    #[inline]
    pub unsafe fn unknown_node_origin(zone: *mut Zone) -> NodeOrigin { NodeOrigin::unknown() }
}

impl NodeOrigin {
    pub unsafe fn print_json(this: *const Self, out: *mut basic_ostream) {
        print_str(out, c"{ ".as_ptr());
        match (*this).origin_kind {
            OriginKind::GraphNode => {
                print_str(out, c"\"nodeId\" : ".as_ptr());
            }
            OriginKind::WasmBytecode | OriginKind::JSBytecode => {
                print_str(out, c"\"bytecodePosition\" : ".as_ptr());
            }
        }
        basic_ostream::shl_isize(out, Self::created_from(this));
        print_str(print_str(print_str(out, c", \"reducer\" : \"".as_ptr()), Self::reducer_name(this)), c"\"".as_ptr());
        print_str(print_str(print_str(out, c", \"phase\" : \"".as_ptr()), Self::phase_name(this)), c"\"".as_ptr());
        print_str(out, c"}".as_ptr());
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NodeOriginTableDecorator {
    pub base: GraphDecorator,
    pub origins: *mut NodeOriginTable,
}

impl NodeOriginTableDecorator {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { GraphDecorator::destroy(this as *mut GraphDecorator); }

    #[inline]
    pub unsafe fn new(origins: *mut NodeOriginTable) -> Self {
        let mut this = Self { base: GraphDecorator::new(), origins };
        this.base.vptr = &raw const NODE_ORIGIN_TABLE_DECORATOR_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn decorate(this: *mut Self, node: *mut Node) {
        NodeOriginTable::set_node_origin((*this).origins, node, &raw const (*(*this).origins).current_origin);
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
        type_info: std::ptr::null(),
        slots: NodeOriginTableDecoratorVtable {
            destroy: NodeOriginTableDecorator::destroy,
            delete: |p0| unsafe {
                NodeOriginTableDecorator::destroy(p0);
                ZoneObject::operator_delete(p0 as *mut rt::c_void, size_of::<NodeOriginTableDecorator>());
            },
            decorate: NodeOriginTableDecorator::decorate,
        },
    },));

impl NodeOriginTablePhaseScope {
    pub unsafe fn construct(this: *mut Self, origins: *mut NodeOriginTable, phase_name: *const i8) {
        (*this).origins = origins;
        if !origins.is_null() {
            (*this).prev_phase_name = (*origins).current_phase_name;
            (*origins).current_phase_name = if phase_name.is_null() { c"unnamed".as_ptr() } else { phase_name };
        }
    }

    pub unsafe fn destroy(this: *mut Self) {
        if !(*this).origins.is_null() {
            (*(*this).origins).previous_phase_name = (*(*this).origins).current_phase_name;
            (*(*this).origins).current_phase_name = (*this).prev_phase_name;
        }
    }
}

impl NodeOriginTable {
    pub unsafe fn construct(this: *mut Self, graph: *mut TFGraph) {
        (*this).graph = graph;
        (*this).decorator = std::ptr::null_mut::<NodeOriginTableDecorator>();
        (*this).current_origin = NodeOrigin::unknown();
        (*this).current_bytecode_position = 0;
        (*this).current_phase_name = c"unknown".as_ptr();
        (*this).previous_phase_name = c"unknown".as_ptr();
        (*this).table = NodeAuxData::<NodeOrigin>::new(TFGraph::zone(graph));
    }
}

impl Construct for NodeOriginTable {
    #[inline(always)]
    unsafe fn construct(this: *mut Self, graph: *mut TFGraph) { NodeOriginTable::construct(this, graph) }
}

impl NodeOriginTable {
    pub unsafe fn construct_from_zone(this: *mut Self, zone: *mut Zone) {
        (*this).graph = std::ptr::null_mut::<TFGraph>();
        (*this).decorator = std::ptr::null_mut::<NodeOriginTableDecorator>();
        (*this).current_origin = NodeOrigin::unknown();
        (*this).current_bytecode_position = 0;
        (*this).current_phase_name = c"unknown".as_ptr();
        (*this).previous_phase_name = c"unknown".as_ptr();
        (*this).table = NodeAuxData::<NodeOrigin>::new(zone);
    }
}

impl ast_source_ranges::Construct for NodeOriginTable {
    #[inline(always)]
    unsafe fn construct(this: *mut Self, zone: *mut Zone) { NodeOriginTable::construct_from_zone(this, zone) }
}

impl NodeOriginTable {
    pub unsafe fn add_decorator(this: *mut Self) {
        (*this).decorator =
            Zone::make::<NodeOriginTableDecorator>(TFGraph::zone((*this).graph), NodeOriginTableDecorator::new(this));
        TFGraph::add_decorator((*this).graph, (*this).decorator as *mut GraphDecorator);
    }

    pub unsafe fn remove_decorator(this: *mut Self) {
        TFGraph::remove_decorator((*this).graph, (*this).decorator as *mut GraphDecorator);
        (*this).decorator = std::ptr::null_mut::<NodeOriginTableDecorator>();
    }

    pub unsafe fn get_node_origin(this: *const Self, node: *mut Node) -> NodeOrigin {
        NodeAuxData::<NodeOrigin>::get_node_origin(&raw const (*this).table, node)
    }

    pub unsafe fn get_node_origin_u32(this: *const Self, id: u32) -> NodeOrigin {
        NodeAuxData::<NodeOrigin>::get_u32_node_origin(&raw const (*this).table, id)
    }

    pub unsafe fn set_node_origin(this: *mut Self, node: *mut Node, no: *const NodeOrigin) {
        NodeAuxData::<NodeOrigin>::set(&raw mut (*this).table, node, no);
    }

    pub unsafe fn set_node_origin_u32(this: *mut Self, id: u32, origin: u32) {
        NodeAuxData::<NodeOrigin>::set_u32_node_origin(
            &raw mut (*this).table,
            id,
            &NodeOrigin::with_phase_name((*this).current_phase_name, rt::EMPTY.as_ptr(), origin),
        );
    }

    pub unsafe fn set_node_origin_u32_with_phase_name(this: *mut Self, id: u32, origin: u32, phase_name: *const i8) {
        NodeAuxData::<NodeOrigin>::set_u32_node_origin(
            &raw mut (*this).table,
            id,
            &NodeOrigin::with_phase_name(phase_name, rt::EMPTY.as_ptr(), origin),
        );
    }

    pub unsafe fn set_node_origin_u32_origin_kind(this: *mut Self, id: u32, kind: OriginKind, origin: u32) {
        NodeAuxData::<NodeOrigin>::set_u32_node_origin(
            &raw mut (*this).table,
            id,
            &NodeOrigin::with_phase_name_and_origin_kind(
                (*this).current_phase_name,
                rt::EMPTY.as_ptr(),
                kind,
                origin as usize,
            ),
        );
    }

    pub unsafe fn print_json(this: *const Self, os: *mut basic_ostream) {
        print_str(os, c"{".as_ptr());
        let mut needs_comma = false;
        let mut begin = NodeAuxData::<NodeOrigin>::begin(&raw const (*this).table);
        let end = NodeAuxData::<NodeOrigin>::end(&raw const (*this).table);
        while begin.ne(end) {
            let i = NodeAuxDataConstIterator::<NodeOrigin>::deref(&raw const begin);
            let mut no = i.second;
            if NodeOrigin::is_known(&raw mut no) {
                if needs_comma {
                    print_str(os, c",".as_ptr());
                }
                print_str(
                    print_str(basic_ostream::shl_usize(print_str(os, c"\"".as_ptr()), i.first), c"\"".as_ptr()),
                    c": ".as_ptr(),
                );
                NodeOrigin::print_json(&raw const no, os);
                needs_comma = true;
            }
            NodeAuxDataConstIterator::<NodeOrigin>::inc(&raw mut begin);
        }
        print_str(os, c"}".as_ptr());
    }
}
