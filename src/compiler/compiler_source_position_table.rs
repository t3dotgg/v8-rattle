// Copyright 2014 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/compiler-source-position-table.cc, src/compiler/compiler-source-position-table.h

use crate::copies::lib::__ostream::basic_ostream::{op_shl_char_traits_i8_i8_ptr, ostream};
use crate::src::codegen::source_position::SourcePosition;
use crate::src::compiler::node::Node;
use crate::src::compiler::node_aux_data::{NodeAuxData, NodeAuxData_const_iterator};
use crate::src::compiler::turbofan_graph::{GraphDecorator, TFGraph};
use crate::src::zone::zone::{Zone, ZoneObject};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SourcePositionTable_Decorator {
    pub base: GraphDecorator,
    pub source_positions_: *mut SourcePositionTable,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SourcePositionTable_Decorator_vtable {
    pub destroy: unsafe fn(*mut SourcePositionTable_Decorator),
    pub delete: unsafe fn(*mut SourcePositionTable_Decorator),
    pub Decorate: unsafe fn(*mut SourcePositionTable_Decorator, *mut Node),
}

pub static SourcePositionTable_Decorator_VTABLE: rt::Const<(rt::VTable<SourcePositionTable_Decorator_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: SourcePositionTable_Decorator_vtable {
            destroy: SourcePositionTable_Decorator::dtor,
            delete: |p0| unsafe {
                SourcePositionTable_Decorator::dtor(p0);
                ZoneObject::op_delete(p0 as *mut rt::c_void, size_of::<SourcePositionTable_Decorator>());
            },
            Decorate: SourcePositionTable_Decorator::Decorate,
        },
    },));

impl SourcePositionTable_Decorator {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { GraphDecorator::dtor(this as *mut GraphDecorator); }

    #[inline]
    pub unsafe fn new(source_positions: *mut SourcePositionTable) -> Self {
        let mut this = Self { base: GraphDecorator::new(), source_positions_: source_positions };
        this.base.vptr = &raw const SourcePositionTable_Decorator_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn Decorate(this: *mut Self, node: *mut Node) {
        SourcePositionTable::SetSourcePosition(
            (*this).source_positions_,
            node,
            (*(*this).source_positions_).current_position_,
        );
    }
}

impl SourcePositionTable {
    pub unsafe fn ctor(this: *mut Self, graph: *mut TFGraph) {
        (*this).graph_ = graph;
        (*this).decorator_ = std::ptr::null_mut::<SourcePositionTable_Decorator>();
        (*this).current_position_ = SourcePosition::Unknown();
        (*this).table_ = NodeAuxData::<SourcePosition>::new(TFGraph::zone(graph));
        (*this).enabled_ = true;
    }

    pub unsafe fn AddDecorator(this: *mut Self) {
        if !(*this).enabled_ {
            return;
        }
        (*this).decorator_ = Zone::internal_New_T_102_41a51::<SourcePositionTable_Decorator>(
            TFGraph::zone((*this).graph_),
            SourcePositionTable_Decorator::new(this),
        );
        TFGraph::AddDecorator((*this).graph_, (*this).decorator_ as *mut GraphDecorator);
    }

    pub unsafe fn RemoveDecorator(this: *mut Self) {
        if !(*this).enabled_ {
            return;
        }
        TFGraph::RemoveDecorator((*this).graph_, (*this).decorator_ as *mut GraphDecorator);
        (*this).decorator_ = std::ptr::null_mut::<SourcePositionTable_Decorator>();
    }

    pub unsafe fn GetSourcePosition_Node_ptr(this: *const Self, node: *mut Node) -> SourcePosition {
        NodeAuxData::<SourcePosition>::compiler_Get_Node_ptr_const_342cd(&raw const (*this).table_, node)
    }

    pub unsafe fn GetSourcePosition(this: *const Self, id: u32) -> SourcePosition {
        NodeAuxData::<SourcePosition>::compiler_Get_u32_const_78164(&raw const (*this).table_, id)
    }

    pub unsafe fn SetSourcePosition(this: *mut Self, node: *mut Node, position: SourcePosition) {
        NodeAuxData::<SourcePosition>::Set_Node_ptr_SourcePosition_ref(
            &raw mut (*this).table_,
            node,
            &raw const position,
        );
    }

    pub unsafe fn PrintJson(this: *const Self, os: *mut ostream) {
        op_shl_char_traits_i8_i8_ptr(os, c"{".as_ptr());
        let mut needs_comma = false;
        let mut begin_1 = NodeAuxData::<SourcePosition>::begin(&raw const (*this).table_);
        let end_1 = NodeAuxData::<SourcePosition>::end(&raw const (*this).table_);
        while begin_1.op_ne(end_1) {
            let i = NodeAuxData_const_iterator::<SourcePosition>::compiler_op_deref_const_655b7(&raw const begin_1);
            let pos = i.second;
            if pos.IsKnown() {
                if needs_comma {
                    op_shl_char_traits_i8_i8_ptr(os, c",".as_ptr());
                }
                op_shl_char_traits_i8_i8_ptr(
                    ostream::op_shl_usize(op_shl_char_traits_i8_i8_ptr(os, c"\"".as_ptr()), i.first),
                    c"\" : ".as_ptr(),
                );
                SourcePosition::PrintJson(&raw const pos, os);
                needs_comma = true;
            }
            NodeAuxData_const_iterator::<SourcePosition>::op_inc(&raw mut begin_1);
        }
        op_shl_char_traits_i8_i8_ptr(os, c"}".as_ptr());
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SourcePositionTable {
    pub graph_: *mut TFGraph,
    pub decorator_: *mut SourcePositionTable_Decorator,
    pub current_position_: SourcePosition,
    pub table_: NodeAuxData<SourcePosition>,
    pub enabled_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SourcePositionTable_Scope {
    pub source_positions_: *mut SourcePositionTable,
    pub prev_position_: SourcePosition,
}

impl rt::Destroy for SourcePositionTable_Scope {
    #[inline(always)]
    unsafe fn destroy(this: *mut SourcePositionTable_Scope) { SourcePositionTable_Scope::dtor(this) }
}

impl SourcePositionTable_Scope {
    #[inline]
    pub unsafe fn new(source_positions: *mut SourcePositionTable, position: SourcePosition) -> Self {
        let mut this =
            Self { source_positions_: source_positions, prev_position_: (*source_positions).current_position_ };
        Self::Init(&raw mut this, position);
        this
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { (*(*this).source_positions_).current_position_ = (*this).prev_position_; }

    #[inline]
    pub unsafe fn Init(this: *mut Self, position: SourcePosition) {
        if position.IsKnown() {
            (*(*this).source_positions_).current_position_ = position;
        }
    }
}

impl SourcePositionTable {
    #[inline]
    pub unsafe fn SetCurrentPosition(this: *mut Self, pos: SourcePosition) { (*this).current_position_ = pos; }

    #[inline]
    pub unsafe fn GetCurrentPosition(this: *const Self) -> SourcePosition { (*this).current_position_ }

    #[inline]
    pub unsafe fn Disable(this: *mut Self) { (*this).enabled_ = false; }

    #[inline]
    pub unsafe fn Enable(this: *mut Self) { (*this).enabled_ = true; }

    #[inline]
    pub unsafe fn IsEnabled(this: *const Self) -> bool { (*this).enabled_ }

    #[inline]
    pub unsafe fn UnknownSourcePosition(zone: *mut Zone) -> SourcePosition { SourcePosition::Unknown() }
}
