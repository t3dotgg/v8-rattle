// Copyright 2014 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/node-origin-table.cc, src/compiler/node-origin-table.h

use crate::lib::__ostream::basic_ostream::{op_shl_char_traits_i8_i8_ptr, ostream};
use crate::src::compiler::node::Node;
use crate::src::compiler::node_aux_data::{
    NodeAuxData_NodeOrigin_UnknownNodeOrigin, NodeAuxData_NodeOrigin_UnknownNodeOrigin_const_iterator,
};
use crate::src::compiler::turbofan_graph::{GraphDecorator, TFGraph};
use crate::src::zone::zone::{Zone, ZoneObject};

impl NodeOrigin {
    pub unsafe fn PrintJson(this: *const Self, out: *mut ostream) {
        op_shl_char_traits_i8_i8_ptr(out, c"{ ".as_ptr());
        match (*this).origin_kind_ {
            Self::kGraphNode => {
                op_shl_char_traits_i8_i8_ptr(out, c"\"nodeId\" : ".as_ptr());
            }
            Self::kWasmBytecode | Self::kJSBytecode => {
                op_shl_char_traits_i8_i8_ptr(out, c"\"bytecodePosition\" : ".as_ptr());
            }
            _ => {}
        }
        ostream::op_shl_isize(out, Self::created_from(this));
        op_shl_char_traits_i8_i8_ptr(
            op_shl_char_traits_i8_i8_ptr(
                op_shl_char_traits_i8_i8_ptr(out, c", \"reducer\" : \"".as_ptr()),
                Self::reducer_name(this),
            ),
            c"\"".as_ptr(),
        );
        op_shl_char_traits_i8_i8_ptr(
            op_shl_char_traits_i8_i8_ptr(
                op_shl_char_traits_i8_i8_ptr(out, c", \"phase\" : \"".as_ptr()),
                Self::phase_name(this),
            ),
            c"\"".as_ptr(),
        );
        op_shl_char_traits_i8_i8_ptr(out, c"}".as_ptr());
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NodeOriginTable_Decorator {
    pub base: GraphDecorator,
    pub origins_: *mut NodeOriginTable,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NodeOriginTable_Decorator_vtable {
    pub destroy: unsafe fn(*mut NodeOriginTable_Decorator),
    pub delete: unsafe fn(*mut NodeOriginTable_Decorator),
    pub Decorate: unsafe fn(*mut NodeOriginTable_Decorator, *mut Node),
}

pub static NodeOriginTable_Decorator_VTABLE: rt::Const<(rt::VTable<NodeOriginTable_Decorator_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: NodeOriginTable_Decorator_vtable {
            destroy: NodeOriginTable_Decorator::dtor,
            delete: |p0| unsafe {
                NodeOriginTable_Decorator::dtor(p0);
                ZoneObject::op_delete(p0 as *mut rt::c_void, size_of::<NodeOriginTable_Decorator>());
            },
            Decorate: NodeOriginTable_Decorator::Decorate,
        },
    },));

impl NodeOriginTable_Decorator {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { GraphDecorator::dtor(this as *mut GraphDecorator); }

    #[inline]
    pub unsafe fn new(origins: *mut NodeOriginTable) -> Self {
        let mut this = Self { base: GraphDecorator::new(), origins_: origins };
        this.base.vptr = &raw const NodeOriginTable_Decorator_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn Decorate(this: *mut Self, node: *mut Node) {
        NodeOriginTable::SetNodeOrigin_Node_ptr((*this).origins_, node, &raw const (*(*this).origins_).current_origin_);
    }
}

impl NodeOriginTable_PhaseScope {
    pub unsafe fn ctor(this: *mut Self, origins: *mut NodeOriginTable, phase_name: *const i8) {
        (*this).origins_ = origins;
        if !origins.is_null() {
            (*this).prev_phase_name_ = (*origins).current_phase_name_;
            (*origins).current_phase_name_ = if phase_name.is_null() { c"unnamed".as_ptr() } else { phase_name };
        }
    }

    pub unsafe fn dtor(this: *mut Self) {
        if !(*this).origins_.is_null() {
            (*(*this).origins_).previous_phase_name_ = (*(*this).origins_).current_phase_name_;
            (*(*this).origins_).current_phase_name_ = (*this).prev_phase_name_;
        }
    }
}

impl NodeOriginTable {
    pub unsafe fn ctor_TFGraph_ptr(this: *mut Self, graph: *mut TFGraph) {
        (*this).graph_ = graph;
        (*this).decorator_ = std::ptr::null_mut::<NodeOriginTable_Decorator>();
        (*this).current_origin_ = NodeOrigin::Unknown();
        (*this).current_bytecode_position_ = 0;
        (*this).current_phase_name_ = c"unknown".as_ptr();
        (*this).previous_phase_name_ = c"unknown".as_ptr();
        (*this).table_ = NodeAuxData_NodeOrigin_UnknownNodeOrigin::new(TFGraph::zone(graph));
    }

    pub unsafe fn ctor(this: *mut Self, zone: *mut Zone) {
        (*this).graph_ = std::ptr::null_mut::<TFGraph>();
        (*this).decorator_ = std::ptr::null_mut::<NodeOriginTable_Decorator>();
        (*this).current_origin_ = NodeOrigin::Unknown();
        (*this).current_bytecode_position_ = 0;
        (*this).current_phase_name_ = c"unknown".as_ptr();
        (*this).previous_phase_name_ = c"unknown".as_ptr();
        (*this).table_ = NodeAuxData_NodeOrigin_UnknownNodeOrigin::new(zone);
    }

    pub unsafe fn AddDecorator(this: *mut Self) {
        (*this).decorator_ = Zone::New_Decorator_NodeOriginTable_ptr(TFGraph::zone((*this).graph_), &mut { this });
        TFGraph::AddDecorator((*this).graph_, (*this).decorator_ as *mut GraphDecorator);
    }

    pub unsafe fn RemoveDecorator(this: *mut Self) {
        TFGraph::RemoveDecorator((*this).graph_, (*this).decorator_ as *mut GraphDecorator);
        (*this).decorator_ = std::ptr::null_mut::<NodeOriginTable_Decorator>();
    }

    pub unsafe fn GetNodeOrigin_Node_ptr(this: *const Self, node: *mut Node) -> NodeOrigin {
        NodeAuxData_NodeOrigin_UnknownNodeOrigin::Get_Node_ptr(&raw const (*this).table_, node)
    }

    pub unsafe fn GetNodeOrigin(this: *const Self, id: u32) -> NodeOrigin {
        NodeAuxData_NodeOrigin_UnknownNodeOrigin::Get(&raw const (*this).table_, id)
    }

    pub unsafe fn SetNodeOrigin_Node_ptr(this: *mut Self, node: *mut Node, no: *const NodeOrigin) {
        NodeAuxData_NodeOrigin_UnknownNodeOrigin::Set_Node_ptr(&raw mut (*this).table_, node, no);
    }

    pub unsafe fn SetNodeOrigin(this: *mut Self, id: u32, origin: u32) {
        NodeAuxData_NodeOrigin_UnknownNodeOrigin::Set(
            &raw mut (*this).table_,
            id,
            &NodeOrigin::new_i8_ptr_i8_ptr_u32((*this).current_phase_name_, rt::EMPTY.as_ptr(), origin),
        );
    }

    pub unsafe fn SetNodeOrigin_i8_ptr(this: *mut Self, id: u32, origin: u32, phase_name: *const i8) {
        NodeAuxData_NodeOrigin_UnknownNodeOrigin::Set(
            &raw mut (*this).table_,
            id,
            &NodeOrigin::new_i8_ptr_i8_ptr_u32(phase_name, rt::EMPTY.as_ptr(), origin),
        );
    }

    pub unsafe fn SetNodeOrigin_OriginKind(this: *mut Self, id: u32, kind: NodeOrigin_OriginKind, origin: u32) {
        NodeAuxData_NodeOrigin_UnknownNodeOrigin::Set(
            &raw mut (*this).table_,
            id,
            &NodeOrigin::new_i8_ptr_i8_ptr_OriginKind_usize(
                (*this).current_phase_name_,
                rt::EMPTY.as_ptr(),
                kind,
                origin as usize,
            ),
        );
    }

    pub unsafe fn PrintJson(this: *const Self, os: *mut ostream) {
        op_shl_char_traits_i8_i8_ptr(os, c"{".as_ptr());
        let mut needs_comma: bool = false;
        let mut begin_1 = NodeAuxData_NodeOrigin_UnknownNodeOrigin::begin(&raw const (*this).table_);
        let end_1 = NodeAuxData_NodeOrigin_UnknownNodeOrigin::end(&raw const (*this).table_);
        while begin_1.op_ne(end_1) {
            let i = NodeAuxData_NodeOrigin_UnknownNodeOrigin_const_iterator::op_deref(&raw const begin_1);
            let mut no = i.second;
            if NodeOrigin::IsKnown(&raw mut no) {
                if needs_comma {
                    op_shl_char_traits_i8_i8_ptr(os, c",".as_ptr());
                }
                op_shl_char_traits_i8_i8_ptr(
                    op_shl_char_traits_i8_i8_ptr(
                        ostream::op_shl_usize(op_shl_char_traits_i8_i8_ptr(os, c"\"".as_ptr()), i.first),
                        c"\"".as_ptr(),
                    ),
                    c": ".as_ptr(),
                );
                NodeOrigin::PrintJson(&raw const no, os);
                needs_comma = true;
            }
            NodeAuxData_NodeOrigin_UnknownNodeOrigin_const_iterator::op_inc(&raw mut begin_1);
        }
        op_shl_char_traits_i8_i8_ptr(os, c"}".as_ptr());
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NodeOrigin {
    pub phase_name_: *const i8,
    pub reducer_name_: *const i8,
    pub origin_kind_: NodeOrigin_OriginKind,
    pub created_from_: isize,
}

pub type NodeOrigin_OriginKind = u32;
impl NodeOrigin {
    pub const kWasmBytecode: NodeOrigin_OriginKind = 0;
    pub const kGraphNode: NodeOrigin_OriginKind = 1;
    pub const kJSBytecode: NodeOrigin_OriginKind = 2;

    #[inline]
    pub unsafe fn new_i8_ptr_i8_ptr_u32(phase_name: *const i8, reducer_name: *const i8, created_from: u32) -> Self {
        Self {
            phase_name_: phase_name,
            reducer_name_: reducer_name,
            origin_kind_: Self::kGraphNode,
            created_from_: created_from as isize,
        }
    }

    #[inline]
    pub unsafe fn new_i8_ptr_i8_ptr_OriginKind_usize(
        phase_name: *const i8,
        reducer_name: *const i8,
        origin_kind: NodeOrigin_OriginKind,
        created_from: usize,
    ) -> Self {
        Self {
            phase_name_: phase_name,
            reducer_name_: reducer_name,
            origin_kind_: origin_kind,
            created_from_: created_from as isize,
        }
    }

    #[inline]
    pub unsafe fn Unknown() -> Self { Self::new() }

    #[inline]
    pub unsafe fn IsKnown(this: *mut Self) -> bool { (*this).created_from_ >= 0 }

    #[inline]
    pub unsafe fn created_from(this: *const Self) -> isize { (*this).created_from_ }

    #[inline]
    pub unsafe fn reducer_name(this: *const Self) -> *const i8 { (*this).reducer_name_ }

    #[inline]
    pub unsafe fn phase_name(this: *const Self) -> *const i8 { (*this).phase_name_ }

    #[inline]
    pub unsafe fn op_eq(this: *const Self, o: *const Self) -> bool {
        (*this).phase_name_ == (*o).phase_name_
            && (*this).reducer_name_ == (*o).reducer_name_
            && (*this).created_from_ == (*o).created_from_
    }

    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            phase_name_: rt::EMPTY.as_ptr(),
            reducer_name_: rt::EMPTY.as_ptr(),
            origin_kind_: 0,
            created_from_: isize::MIN,
        }
    }
}

#[inline]
pub unsafe fn op_ne(lhs: *const NodeOrigin, rhs: *const NodeOrigin) -> bool { !NodeOrigin::op_eq(lhs, rhs) }

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NodeOriginTable {
    pub graph_: *mut TFGraph,
    pub decorator_: *mut NodeOriginTable_Decorator,
    pub current_origin_: NodeOrigin,
    pub current_bytecode_position_: i32,
    pub current_phase_name_: *const i8,
    pub previous_phase_name_: *const i8,
    pub table_: NodeAuxData_NodeOrigin_UnknownNodeOrigin,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NodeOriginTable_Scope {
    pub origins_: *mut NodeOriginTable,
    pub prev_origin_: NodeOrigin,
}

impl rt::Destroy for NodeOriginTable_Scope {
    #[inline(always)]
    unsafe fn destroy(this: *mut NodeOriginTable_Scope) { NodeOriginTable_Scope::dtor(this) }
}

impl NodeOriginTable_Scope {
    #[inline]
    pub unsafe fn new(origins: *mut NodeOriginTable, reducer_name: *const i8, node: *mut Node) -> Self {
        let mut this = Self { origins_: origins, prev_origin_: NodeOrigin::Unknown() };
        if !origins.is_null() {
            this.prev_origin_ = (*origins).current_origin_;
            (*origins).current_origin_ =
                NodeOrigin::new_i8_ptr_i8_ptr_u32((*origins).current_phase_name_, reducer_name, Node::id(node));
        }
        this
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        if !(*this).origins_.is_null() {
            (*(*this).origins_).current_origin_ = (*this).prev_origin_;
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NodeOriginTable_PhaseScope {
    pub origins_: *mut NodeOriginTable,
    pub prev_phase_name_: *const i8,
}

impl rt::Destroy for NodeOriginTable_PhaseScope {
    #[inline(always)]
    unsafe fn destroy(this: *mut NodeOriginTable_PhaseScope) { NodeOriginTable_PhaseScope::dtor(this) }
}

impl NodeOriginTable {
    #[inline]
    pub unsafe fn SetCurrentBytecodePosition(this: *mut Self, offset: i32) {
        (*this).current_bytecode_position_ = offset;
    }

    #[inline]
    pub unsafe fn GetCurrentBytecodePosition(this: *mut Self) -> i32 { (*this).current_bytecode_position_ }

    #[inline]
    pub unsafe fn previous_phase_name(this: *const Self) -> *const i8 { (*this).previous_phase_name_ }

    #[inline]
    pub unsafe fn UnknownNodeOrigin(zone: *mut Zone) -> NodeOrigin { NodeOrigin::Unknown() }
}
