// Copyright 2014 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/compiler-source-position-table.cc, src/compiler/compiler-source-position-table.h

use crate::lib::ostream::{basic_ostream, print_str};
use crate::src::codegen::source_position::SourcePosition;
use crate::src::compiler::node::Node;
use crate::src::compiler::node_aux_data::{NodeAuxData, NodeAuxDataConstIterator};
use crate::src::compiler::turbofan_graph::{GraphDecorator, TFGraph};
use crate::src::zone::zone::{Zone, ZoneObject};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SourcePositionTable {
    pub graph: *mut TFGraph,
    pub decorator: *mut SourcePositionTableDecorator,
    pub current_position: SourcePosition,
    pub table: NodeAuxData<SourcePosition>,
    pub enabled: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SourcePositionTableScope {
    pub source_positions: *mut SourcePositionTable,
    pub prev_position: SourcePosition,
}

impl SourcePositionTableScope {
    #[inline]
    pub unsafe fn new(source_positions: *mut SourcePositionTable, position: SourcePosition) -> Self {
        let mut this = Self { source_positions, prev_position: (*source_positions).current_position };
        Self::init(&raw mut this, position);
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { (*(*this).source_positions).current_position = (*this).prev_position; }

    #[inline]
    pub unsafe fn init(this: *mut Self, position: SourcePosition) {
        if position.is_known() {
            (*(*this).source_positions).current_position = position;
        }
    }
}

impl rt::Destroy for SourcePositionTableScope {
    #[inline(always)]
    unsafe fn destroy(this: *mut SourcePositionTableScope) { SourcePositionTableScope::destroy(this) }
}

impl SourcePositionTable {
    #[inline]
    pub unsafe fn set_current_position(this: *mut Self, pos: SourcePosition) { (*this).current_position = pos; }

    #[inline]
    pub unsafe fn get_current_position(this: *const Self) -> SourcePosition { (*this).current_position }

    #[inline]
    pub unsafe fn disable(this: *mut Self) { (*this).enabled = false; }

    #[inline]
    pub unsafe fn enable(this: *mut Self) { (*this).enabled = true; }

    #[inline]
    pub unsafe fn is_enabled(this: *const Self) -> bool { (*this).enabled }

    #[inline]
    pub unsafe fn unknown_source_position(zone: *mut Zone) -> SourcePosition { SourcePosition::unknown() }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SourcePositionTableDecorator {
    pub base: GraphDecorator,
    pub source_positions: *mut SourcePositionTable,
}

impl SourcePositionTableDecorator {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { GraphDecorator::destroy(this as *mut GraphDecorator); }

    #[inline]
    pub unsafe fn new(source_positions: *mut SourcePositionTable) -> Self {
        let mut this = Self { base: GraphDecorator::new(), source_positions };
        this.base.vptr = &raw const SOURCE_POSITION_TABLE_DECORATOR_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn decorate(this: *mut Self, node: *mut Node) {
        SourcePositionTable::set_source_position(
            (*this).source_positions,
            node,
            (*(*this).source_positions).current_position,
        );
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
        type_info: std::ptr::null(),
        slots: SourcePositionTableDecoratorVtable {
            destroy: SourcePositionTableDecorator::destroy,
            delete: |p0| unsafe {
                SourcePositionTableDecorator::destroy(p0);
                ZoneObject::operator_delete(p0 as *mut rt::c_void, size_of::<SourcePositionTableDecorator>());
            },
            decorate: SourcePositionTableDecorator::decorate,
        },
    },));

pub trait Construct: Sized {
    unsafe fn construct(this: *mut Self, graph: *mut TFGraph);
}

impl SourcePositionTable {
    pub unsafe fn construct(this: *mut Self, graph: *mut TFGraph) {
        (*this).graph = graph;
        (*this).decorator = std::ptr::null_mut::<SourcePositionTableDecorator>();
        (*this).current_position = SourcePosition::unknown();
        (*this).table = NodeAuxData::<SourcePosition>::new(TFGraph::zone(graph));
        (*this).enabled = true;
    }
}

impl Construct for SourcePositionTable {
    #[inline(always)]
    unsafe fn construct(this: *mut Self, graph: *mut TFGraph) { SourcePositionTable::construct(this, graph) }
}

impl SourcePositionTable {
    pub unsafe fn add_decorator(this: *mut Self) {
        if !(*this).enabled {
            return;
        }
        (*this).decorator = Zone::make::<SourcePositionTableDecorator>(
            TFGraph::zone((*this).graph),
            SourcePositionTableDecorator::new(this),
        );
        TFGraph::add_decorator((*this).graph, (*this).decorator as *mut GraphDecorator);
    }

    pub unsafe fn remove_decorator(this: *mut Self) {
        if !(*this).enabled {
            return;
        }
        TFGraph::remove_decorator((*this).graph, (*this).decorator as *mut GraphDecorator);
        (*this).decorator = std::ptr::null_mut::<SourcePositionTableDecorator>();
    }

    pub unsafe fn get_source_position(this: *const Self, node: *mut Node) -> SourcePosition {
        NodeAuxData::<SourcePosition>::get_source_position(&raw const (*this).table, node)
    }

    pub unsafe fn get_source_position_u32(this: *const Self, id: u32) -> SourcePosition {
        NodeAuxData::<SourcePosition>::get_u32_source_position(&raw const (*this).table, id)
    }

    pub unsafe fn set_source_position(this: *mut Self, node: *mut Node, position: SourcePosition) {
        NodeAuxData::<SourcePosition>::set(&raw mut (*this).table, node, &raw const position);
    }

    pub unsafe fn print_json(this: *const Self, os: *mut basic_ostream) {
        print_str(os, c"{".as_ptr());
        let mut needs_comma = false;
        let mut begin = NodeAuxData::<SourcePosition>::begin(&raw const (*this).table);
        let end = NodeAuxData::<SourcePosition>::end(&raw const (*this).table);
        while begin.ne(end) {
            let i = NodeAuxDataConstIterator::<SourcePosition>::deref(&raw const begin);
            let pos = i.second;
            if pos.is_known() {
                if needs_comma {
                    print_str(os, c",".as_ptr());
                }
                print_str(basic_ostream::shl_usize(print_str(os, c"\"".as_ptr()), i.first), c"\" : ".as_ptr());
                SourcePosition::print_json(&raw const pos, os);
                needs_comma = true;
            }
            NodeAuxDataConstIterator::<SourcePosition>::inc(&raw mut begin);
        }
        print_str(os, c"}".as_ptr());
    }
}
