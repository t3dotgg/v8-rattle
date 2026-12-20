// Copyright 2014 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/node-aux-data.h

use crate::src::codegen::source_position::{SourcePosition, op_ne};
use crate::src::compiler::compiler_source_position_table::SourcePositionTable;
use crate::src::compiler::control_path_state::{ControlPathState_BranchCondition_0, ControlPathState_NodeWithType_1};
use crate::src::compiler::csa_load_elimination::CsaLoadElimination_AbstractState;
use crate::src::compiler::functional_list::FunctionalList_Constraint;
use crate::src::compiler::node::Node;
use crate::src::compiler::node_origin_table::{NodeOrigin, NodeOriginTable};
use crate::src::compiler::turboshaft::index::OpIndex;
use crate::src::compiler::wasm_load_elimination::WasmLoadElimination_AbstractState;
use crate::src::copies::lib::__utility::pair::{
    make_pair_usize_ref_NodeOrigin_ref, make_pair_usize_ref_SourcePosition_ref, pair_usize_NodeOrigin,
    pair_usize_SourcePosition,
};
use crate::src::zone::zone::Zone;
use crate::src::zone::zone_containers::{
    ZoneUnorderedMap_u32_i32, ZoneVector_ControlPathState_NodeWithType_1, ZoneVector_FunctionalList_Constraint,
    ZoneVector_NodeOrigin, ZoneVector_OpIndex, ZoneVector_SourcePosition, ZoneVector_bool, ZoneVector_e0e6,
    internal_ZoneVector_const_AbstractState_ptr_e3cdf, internal_ZoneVector_const_AbstractState_ptr_fe619,
};

pub unsafe fn DefaultConstruct_bool(zone: *mut Zone) -> bool { false }

pub unsafe fn compiler_DefaultConstruct_const_AbstractState_ptr_Zone_ptr_19_fd80f(
    zone: *mut Zone,
) -> *const CsaLoadElimination_AbstractState {
    std::ptr::null::<CsaLoadElimination_AbstractState>()
}

pub unsafe fn compiler_DefaultConstruct_const_AbstractState_ptr_Zone_ptr_19_edfd2(
    zone: *mut Zone,
) -> *const WasmLoadElimination_AbstractState {
    std::ptr::null::<WasmLoadElimination_AbstractState>()
}

pub unsafe fn DefaultConstruct_FunctionalList_Constraint(zone: *mut Zone) -> FunctionalList_Constraint {
    FunctionalList_Constraint::new()
}

pub unsafe fn DefaultConstruct_OpIndex(zone: *mut Zone) -> OpIndex { OpIndex::new() }

pub unsafe fn ZoneConstruct_3965(zone: *mut Zone) -> ControlPathState_BranchCondition_0 {
    ControlPathState_BranchCondition_0::new(zone)
}

pub unsafe fn ZoneConstruct_ControlPathState_NodeWithType_1(zone: *mut Zone) -> ControlPathState_NodeWithType_1 {
    ControlPathState_NodeWithType_1::new(zone)
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NodeAuxData_bool_DefaultConstruct_bool {
    pub zone_: *mut Zone,
    pub aux_data_: ZoneVector_bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NodeAuxData_c842 {
    pub zone_: *mut Zone,
    pub aux_data_: internal_ZoneVector_const_AbstractState_ptr_fe619,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NodeAuxData_2040 {
    pub zone_: *mut Zone,
    pub aux_data_: internal_ZoneVector_const_AbstractState_ptr_e3cdf,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NodeAuxData_SourcePosition_f104 {
    pub zone_: *mut Zone,
    pub aux_data_: ZoneVector_SourcePosition,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NodeAuxData_b7bc {
    pub zone_: *mut Zone,
    pub aux_data_: ZoneVector_e0e6,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NodeAuxData_7969 {
    pub zone_: *mut Zone,
    pub aux_data_: ZoneVector_ControlPathState_NodeWithType_1,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NodeAuxData_e666 {
    pub zone_: *mut Zone,
    pub aux_data_: ZoneVector_FunctionalList_Constraint,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NodeAuxData_NodeOrigin_UnknownNodeOrigin {
    pub zone_: *mut Zone,
    pub aux_data_: ZoneVector_NodeOrigin,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NodeAuxData_OpIndex_DefaultConstruct_OpIndex {
    pub zone_: *mut Zone,
    pub aux_data_: ZoneVector_OpIndex,
}

impl NodeAuxData_SourcePosition_f104 {
    #[inline]
    pub unsafe fn new(zone: *mut Zone) -> Self { Self { zone_: zone, aux_data_: ZoneVector_SourcePosition::new(zone) } }
}

impl NodeAuxData_NodeOrigin_UnknownNodeOrigin {
    #[inline]
    pub unsafe fn new(zone: *mut Zone) -> Self { Self { zone_: zone, aux_data_: ZoneVector_NodeOrigin::new(zone) } }
}

impl NodeAuxData_OpIndex_DefaultConstruct_OpIndex {
    #[inline]
    pub unsafe fn new(zone: *mut Zone) -> Self { Self { zone_: zone, aux_data_: ZoneVector_OpIndex::new(zone) } }
}

impl NodeAuxData_bool_DefaultConstruct_bool {
    #[inline]
    pub unsafe fn new(initial_size: usize, zone: *mut Zone) -> Self {
        Self {
            zone_: zone,
            aux_data_: ZoneVector_bool::new_usize_bool_Zone_ptr(initial_size, DefaultConstruct_bool(zone), zone),
        }
    }
}

impl NodeAuxData_c842 {
    #[inline]
    pub unsafe fn new(initial_size: usize, zone: *mut Zone) -> Self {
        Self {
            zone_: zone,
            aux_data_: internal_ZoneVector_const_AbstractState_ptr_fe619::new(
                initial_size,
                compiler_DefaultConstruct_const_AbstractState_ptr_Zone_ptr_19_fd80f(zone),
                zone,
            ),
        }
    }
}

impl NodeAuxData_2040 {
    #[inline]
    pub unsafe fn new(initial_size: usize, zone: *mut Zone) -> Self {
        Self {
            zone_: zone,
            aux_data_: internal_ZoneVector_const_AbstractState_ptr_e3cdf::new(
                initial_size,
                compiler_DefaultConstruct_const_AbstractState_ptr_Zone_ptr_19_edfd2(zone),
                zone,
            ),
        }
    }
}

impl NodeAuxData_b7bc {
    #[inline]
    pub unsafe fn new(initial_size: usize, zone: *mut Zone) -> Self {
        Self { zone_: zone, aux_data_: ZoneVector_e0e6::new(initial_size, ZoneConstruct_3965(zone), zone) }
    }
}

impl NodeAuxData_7969 {
    #[inline]
    pub unsafe fn new(initial_size: usize, zone: *mut Zone) -> Self {
        Self {
            zone_: zone,
            aux_data_: ZoneVector_ControlPathState_NodeWithType_1::new(
                initial_size,
                ZoneConstruct_ControlPathState_NodeWithType_1(zone),
                zone,
            ),
        }
    }
}

impl NodeAuxData_e666 {
    #[inline]
    pub unsafe fn new(initial_size: usize, zone: *mut Zone) -> Self {
        Self {
            zone_: zone,
            aux_data_: ZoneVector_FunctionalList_Constraint::new(
                initial_size,
                DefaultConstruct_FunctionalList_Constraint(zone),
                zone,
            ),
        }
    }
}

impl NodeAuxData_bool_DefaultConstruct_bool {
    // Update entry. Returns true iff entry was changed.
    #[inline]
    pub unsafe fn Set_Node_ptr(this: *mut Self, node: *mut Node, data: *const bool) -> bool {
        let id = Node::id(node);
        Self::Set(this, id, data)
    }
}

impl NodeAuxData_c842 {
    #[inline]
    pub unsafe fn Set_Node_ptr(
        this: *mut Self,
        node: *mut Node,
        data: *const *const CsaLoadElimination_AbstractState,
    ) -> bool {
        let id = Node::id(node);
        Self::Set(this, id, data)
    }
}

impl NodeAuxData_2040 {
    #[inline]
    pub unsafe fn Set_Node_ptr(
        this: *mut Self,
        node: *mut Node,
        data: *const *const WasmLoadElimination_AbstractState,
    ) -> bool {
        let id = Node::id(node);
        Self::Set(this, id, data)
    }
}

impl NodeAuxData_SourcePosition_f104 {
    #[inline]
    pub unsafe fn Set_Node_ptr(this: *mut Self, node: *mut Node, data: *const SourcePosition) -> bool {
        let id = Node::id(node);
        Self::Set(this, id, data)
    }
}

impl NodeAuxData_b7bc {
    #[inline]
    pub unsafe fn Set_Node_ptr(
        this: *mut Self,
        node: *mut Node,
        data: *const ControlPathState_BranchCondition_0,
    ) -> bool {
        let id = Node::id(node);
        Self::Set(this, id, data)
    }
}

impl NodeAuxData_7969 {
    #[inline]
    pub unsafe fn Set_Node_ptr(this: *mut Self, node: *mut Node, data: *const ControlPathState_NodeWithType_1) -> bool {
        let id = Node::id(node);
        Self::Set(this, id, data)
    }
}

impl NodeAuxData_e666 {
    #[inline]
    pub unsafe fn Set_Node_ptr(this: *mut Self, node: *mut Node, data: *const FunctionalList_Constraint) -> bool {
        let id = Node::id(node);
        Self::Set(this, id, data)
    }
}

impl NodeAuxData_NodeOrigin_UnknownNodeOrigin {
    #[inline]
    pub unsafe fn Set_Node_ptr(this: *mut Self, node: *mut Node, data: *const NodeOrigin) -> bool {
        let id = Node::id(node);
        Self::Set(this, id, data)
    }
}

impl NodeAuxData_OpIndex_DefaultConstruct_OpIndex {
    #[inline]
    pub unsafe fn Set_Node_ptr(this: *mut Self, node: *mut Node, data: *const OpIndex) -> bool {
        let id = Node::id(node);
        Self::Set(this, id, data)
    }
}

impl NodeAuxData_bool_DefaultConstruct_bool {
    #[inline]
    pub unsafe fn Set(this: *mut Self, id: u32, data: *const bool) -> bool {
        if id as usize >= ZoneVector_bool::size(&raw const (*this).aux_data_) {
            ZoneVector_bool::resize(
                &raw mut (*this).aux_data_,
                id.wrapping_add(1) as usize,
                &DefaultConstruct_bool((*this).zone_),
            );
        }
        if *ZoneVector_bool::op_index(&raw mut (*this).aux_data_, id as usize) != *data {
            *ZoneVector_bool::op_index(&raw mut (*this).aux_data_, id as usize) = *data;
            return true;
        }
        false
    }
}

impl NodeAuxData_c842 {
    #[inline]
    pub unsafe fn Set(this: *mut Self, id: u32, data: *const *const CsaLoadElimination_AbstractState) -> bool {
        if id as usize >= internal_ZoneVector_const_AbstractState_ptr_fe619::size(&raw const (*this).aux_data_) {
            internal_ZoneVector_const_AbstractState_ptr_fe619::resize(
                &raw mut (*this).aux_data_,
                id.wrapping_add(1) as usize,
                &compiler_DefaultConstruct_const_AbstractState_ptr_Zone_ptr_19_fd80f((*this).zone_),
            );
        }
        if *internal_ZoneVector_const_AbstractState_ptr_fe619::op_index(&raw mut (*this).aux_data_, id as usize)
            != *data
        {
            *internal_ZoneVector_const_AbstractState_ptr_fe619::op_index(&raw mut (*this).aux_data_, id as usize) =
                *data;
            return true;
        }
        false
    }
}

impl NodeAuxData_2040 {
    #[inline]
    pub unsafe fn Set(this: *mut Self, id: u32, data: *const *const WasmLoadElimination_AbstractState) -> bool {
        if id as usize >= internal_ZoneVector_const_AbstractState_ptr_e3cdf::size(&raw const (*this).aux_data_) {
            internal_ZoneVector_const_AbstractState_ptr_e3cdf::resize(
                &raw mut (*this).aux_data_,
                id.wrapping_add(1) as usize,
                &compiler_DefaultConstruct_const_AbstractState_ptr_Zone_ptr_19_edfd2((*this).zone_),
            );
        }
        if *internal_ZoneVector_const_AbstractState_ptr_e3cdf::op_index(&raw mut (*this).aux_data_, id as usize)
            != *data
        {
            *internal_ZoneVector_const_AbstractState_ptr_e3cdf::op_index(&raw mut (*this).aux_data_, id as usize) =
                *data;
            return true;
        }
        false
    }
}

impl NodeAuxData_SourcePosition_f104 {
    #[inline]
    pub unsafe fn Set(this: *mut Self, id: u32, data: *const SourcePosition) -> bool {
        if id as usize >= ZoneVector_SourcePosition::size(&raw const (*this).aux_data_) {
            ZoneVector_SourcePosition::resize_SourcePosition_ref(
                &raw mut (*this).aux_data_,
                id.wrapping_add(1) as usize,
                &SourcePositionTable::UnknownSourcePosition((*this).zone_),
            );
        }
        if op_ne(*ZoneVector_SourcePosition::op_index(&raw mut (*this).aux_data_, id as usize), *data) {
            *ZoneVector_SourcePosition::op_index(&raw mut (*this).aux_data_, id as usize) = *data;
            return true;
        }
        false
    }
}

impl NodeAuxData_b7bc {
    #[inline]
    pub unsafe fn Set(this: *mut Self, id: u32, data: *const ControlPathState_BranchCondition_0) -> bool {
        if id as usize >= ZoneVector_e0e6::size(&raw const (*this).aux_data_) {
            ZoneVector_e0e6::resize(
                &raw mut (*this).aux_data_,
                id.wrapping_add(1) as usize,
                &ZoneConstruct_3965((*this).zone_),
            );
        }
        if ControlPathState_BranchCondition_0::op_ne(
            ZoneVector_e0e6::op_index(&raw mut (*this).aux_data_, id as usize),
            data,
        ) {
            *ZoneVector_e0e6::op_index(&raw mut (*this).aux_data_, id as usize) = *data;
            return true;
        }
        false
    }
}

impl NodeAuxData_7969 {
    #[inline]
    pub unsafe fn Set(this: *mut Self, id: u32, data: *const ControlPathState_NodeWithType_1) -> bool {
        if id as usize >= ZoneVector_ControlPathState_NodeWithType_1::size(&raw const (*this).aux_data_) {
            ZoneVector_ControlPathState_NodeWithType_1::resize(
                &raw mut (*this).aux_data_,
                id.wrapping_add(1) as usize,
                &ZoneConstruct_ControlPathState_NodeWithType_1((*this).zone_),
            );
        }
        if ControlPathState_NodeWithType_1::op_ne(
            ZoneVector_ControlPathState_NodeWithType_1::op_index(&raw mut (*this).aux_data_, id as usize),
            data,
        ) {
            *ZoneVector_ControlPathState_NodeWithType_1::op_index(&raw mut (*this).aux_data_, id as usize) = *data;
            return true;
        }
        false
    }
}

impl NodeAuxData_e666 {
    #[inline]
    pub unsafe fn Set(this: *mut Self, id: u32, data: *const FunctionalList_Constraint) -> bool {
        if id as usize >= ZoneVector_FunctionalList_Constraint::size(&raw const (*this).aux_data_) {
            ZoneVector_FunctionalList_Constraint::resize(
                &raw mut (*this).aux_data_,
                id.wrapping_add(1) as usize,
                &DefaultConstruct_FunctionalList_Constraint((*this).zone_),
            );
        }
        if (*ZoneVector_FunctionalList_Constraint::op_index(&raw mut (*this).aux_data_, id as usize)).op_ne(*data) {
            *ZoneVector_FunctionalList_Constraint::op_index(&raw mut (*this).aux_data_, id as usize) = *data;
            return true;
        }
        false
    }
}

impl NodeAuxData_NodeOrigin_UnknownNodeOrigin {
    #[inline]
    pub unsafe fn Set(this: *mut Self, id: u32, data: *const NodeOrigin) -> bool {
        if id as usize >= ZoneVector_NodeOrigin::size(&raw const (*this).aux_data_) {
            ZoneVector_NodeOrigin::resize(
                &raw mut (*this).aux_data_,
                id.wrapping_add(1) as usize,
                &NodeOriginTable::UnknownNodeOrigin((*this).zone_),
            );
        }
        if crate::src::compiler::node_origin_table::op_ne(
            ZoneVector_NodeOrigin::op_index(&raw mut (*this).aux_data_, id as usize),
            data,
        ) {
            *ZoneVector_NodeOrigin::op_index(&raw mut (*this).aux_data_, id as usize) = *data;
            return true;
        }
        false
    }
}

impl NodeAuxData_OpIndex_DefaultConstruct_OpIndex {
    #[inline]
    pub unsafe fn Set(this: *mut Self, id: u32, data: *const OpIndex) -> bool {
        if id as usize >= ZoneVector_OpIndex::size(&raw const (*this).aux_data_) {
            ZoneVector_OpIndex::resize_OpIndex_ref(
                &raw mut (*this).aux_data_,
                id.wrapping_add(1) as usize,
                &DefaultConstruct_OpIndex((*this).zone_),
            );
        }
        if (*ZoneVector_OpIndex::op_index(&raw mut (*this).aux_data_, id as usize)).op_ne(*data) {
            *ZoneVector_OpIndex::op_index(&raw mut (*this).aux_data_, id as usize) = *data;
            return true;
        }
        false
    }
}

impl NodeAuxData_bool_DefaultConstruct_bool {
    #[inline]
    pub unsafe fn Get_Node_ptr(this: *const Self, node: *mut Node) -> bool { Self::Get(this, Node::id(node)) }
}

impl NodeAuxData_c842 {
    #[inline]
    pub unsafe fn Get_Node_ptr(this: *const Self, node: *mut Node) -> *const CsaLoadElimination_AbstractState {
        Self::Get(this, Node::id(node))
    }
}

impl NodeAuxData_2040 {
    #[inline]
    pub unsafe fn Get_Node_ptr(this: *const Self, node: *mut Node) -> *const WasmLoadElimination_AbstractState {
        Self::Get(this, Node::id(node))
    }
}

impl NodeAuxData_SourcePosition_f104 {
    #[inline]
    pub unsafe fn Get_Node_ptr(this: *const Self, node: *mut Node) -> SourcePosition { Self::Get(this, Node::id(node)) }
}

impl NodeAuxData_b7bc {
    #[inline]
    pub unsafe fn Get_Node_ptr(this: *const Self, node: *mut Node) -> ControlPathState_BranchCondition_0 {
        Self::Get(this, Node::id(node))
    }
}

impl NodeAuxData_7969 {
    #[inline]
    pub unsafe fn Get_Node_ptr(this: *const Self, node: *mut Node) -> ControlPathState_NodeWithType_1 {
        Self::Get(this, Node::id(node))
    }
}

impl NodeAuxData_e666 {
    #[inline]
    pub unsafe fn Get_Node_ptr(this: *const Self, node: *mut Node) -> FunctionalList_Constraint {
        Self::Get(this, Node::id(node))
    }
}

impl NodeAuxData_NodeOrigin_UnknownNodeOrigin {
    #[inline]
    pub unsafe fn Get_Node_ptr(this: *const Self, node: *mut Node) -> NodeOrigin { Self::Get(this, Node::id(node)) }
}

impl NodeAuxData_OpIndex_DefaultConstruct_OpIndex {
    #[inline]
    pub unsafe fn Get_Node_ptr(this: *const Self, node: *mut Node) -> OpIndex { Self::Get(this, Node::id(node)) }
}

impl NodeAuxData_bool_DefaultConstruct_bool {
    #[inline]
    pub unsafe fn Get(this: *const Self, id: u32) -> bool {
        if (id as usize) < ZoneVector_bool::size(&raw const (*this).aux_data_) {
            *ZoneVector_bool::op_index_const(&raw const (*this).aux_data_, id as usize)
        } else {
            DefaultConstruct_bool((*this).zone_)
        }
    }
}

impl NodeAuxData_c842 {
    #[inline]
    pub unsafe fn Get(this: *const Self, id: u32) -> *const CsaLoadElimination_AbstractState {
        if (id as usize) < internal_ZoneVector_const_AbstractState_ptr_fe619::size(&raw const (*this).aux_data_) {
            *internal_ZoneVector_const_AbstractState_ptr_fe619::op_index_const(
                &raw const (*this).aux_data_,
                id as usize,
            )
        } else {
            compiler_DefaultConstruct_const_AbstractState_ptr_Zone_ptr_19_fd80f((*this).zone_)
        }
    }
}

impl NodeAuxData_2040 {
    #[inline]
    pub unsafe fn Get(this: *const Self, id: u32) -> *const WasmLoadElimination_AbstractState {
        if (id as usize) < internal_ZoneVector_const_AbstractState_ptr_e3cdf::size(&raw const (*this).aux_data_) {
            *internal_ZoneVector_const_AbstractState_ptr_e3cdf::op_index_const(
                &raw const (*this).aux_data_,
                id as usize,
            )
        } else {
            compiler_DefaultConstruct_const_AbstractState_ptr_Zone_ptr_19_edfd2((*this).zone_)
        }
    }
}

impl NodeAuxData_SourcePosition_f104 {
    #[inline]
    pub unsafe fn Get(this: *const Self, id: u32) -> SourcePosition {
        if (id as usize) < ZoneVector_SourcePosition::size(&raw const (*this).aux_data_) {
            *ZoneVector_SourcePosition::op_index_const(&raw const (*this).aux_data_, id as usize)
        } else {
            SourcePositionTable::UnknownSourcePosition((*this).zone_)
        }
    }
}

impl NodeAuxData_b7bc {
    #[inline]
    pub unsafe fn Get(this: *const Self, id: u32) -> ControlPathState_BranchCondition_0 {
        if (id as usize) < ZoneVector_e0e6::size(&raw const (*this).aux_data_) {
            *ZoneVector_e0e6::op_index_const(&raw const (*this).aux_data_, id as usize)
        } else {
            ZoneConstruct_3965((*this).zone_)
        }
    }
}

impl NodeAuxData_7969 {
    #[inline]
    pub unsafe fn Get(this: *const Self, id: u32) -> ControlPathState_NodeWithType_1 {
        if (id as usize) < ZoneVector_ControlPathState_NodeWithType_1::size(&raw const (*this).aux_data_) {
            *ZoneVector_ControlPathState_NodeWithType_1::op_index_const(&raw const (*this).aux_data_, id as usize)
        } else {
            ZoneConstruct_ControlPathState_NodeWithType_1((*this).zone_)
        }
    }
}

impl NodeAuxData_e666 {
    #[inline]
    pub unsafe fn Get(this: *const Self, id: u32) -> FunctionalList_Constraint {
        if (id as usize) < ZoneVector_FunctionalList_Constraint::size(&raw const (*this).aux_data_) {
            *ZoneVector_FunctionalList_Constraint::op_index_const(&raw const (*this).aux_data_, id as usize)
        } else {
            DefaultConstruct_FunctionalList_Constraint((*this).zone_)
        }
    }
}

impl NodeAuxData_NodeOrigin_UnknownNodeOrigin {
    #[inline]
    pub unsafe fn Get(this: *const Self, id: u32) -> NodeOrigin {
        if (id as usize) < ZoneVector_NodeOrigin::size(&raw const (*this).aux_data_) {
            *ZoneVector_NodeOrigin::op_index_const(&raw const (*this).aux_data_, id as usize)
        } else {
            NodeOriginTable::UnknownNodeOrigin((*this).zone_)
        }
    }
}

impl NodeAuxData_OpIndex_DefaultConstruct_OpIndex {
    #[inline]
    pub unsafe fn Get(this: *const Self, id: u32) -> OpIndex {
        if (id as usize) < ZoneVector_OpIndex::size(&raw const (*this).aux_data_) {
            *ZoneVector_OpIndex::op_index_const(&raw const (*this).aux_data_, id as usize)
        } else {
            DefaultConstruct_OpIndex((*this).zone_)
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NodeAuxData_SourcePosition_f104_const_iterator {
    pub data_: *const ZoneVector_SourcePosition,
    pub current_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NodeAuxData_NodeOrigin_UnknownNodeOrigin_const_iterator {
    pub data_: *const ZoneVector_NodeOrigin,
    pub current_: usize,
}

impl NodeAuxData_SourcePosition_f104_const_iterator {
    #[inline]
    pub unsafe fn new(data: *const ZoneVector_SourcePosition, current: usize) -> Self {
        Self { data_: data, current_: current }
    }
}

impl NodeAuxData_NodeOrigin_UnknownNodeOrigin_const_iterator {
    #[inline]
    pub unsafe fn new(data: *const ZoneVector_NodeOrigin, current: usize) -> Self {
        Self { data_: data, current_: current }
    }
}

impl NodeAuxData_SourcePosition_f104_const_iterator {
    #[inline]
    pub unsafe fn op_deref(this: *const Self) -> pair_usize_SourcePosition {
        make_pair_usize_ref_SourcePosition_ref(
            (*this).current_,
            *ZoneVector_SourcePosition::op_index_const((*this).data_, (*this).current_),
        )
    }
}

impl NodeAuxData_NodeOrigin_UnknownNodeOrigin_const_iterator {
    #[inline]
    pub unsafe fn op_deref(this: *const Self) -> pair_usize_NodeOrigin {
        make_pair_usize_ref_NodeOrigin_ref(
            (*this).current_,
            ZoneVector_NodeOrigin::op_index_const((*this).data_, (*this).current_),
        )
    }
}

impl NodeAuxData_SourcePosition_f104_const_iterator {
    #[inline]
    pub unsafe fn op_eq(self, other: Self) -> bool { self.current_ == other.current_ && self.data_ == other.data_ }
}

impl NodeAuxData_NodeOrigin_UnknownNodeOrigin_const_iterator {
    #[inline]
    pub unsafe fn op_eq(self, other: Self) -> bool { self.current_ == other.current_ && self.data_ == other.data_ }
}

impl NodeAuxData_SourcePosition_f104_const_iterator {
    #[inline]
    pub unsafe fn op_ne(self, other: Self) -> bool { !self.op_eq(other) }
}

impl NodeAuxData_NodeOrigin_UnknownNodeOrigin_const_iterator {
    #[inline]
    pub unsafe fn op_ne(self, other: Self) -> bool { !self.op_eq(other) }
}

impl NodeAuxData_SourcePosition_f104_const_iterator {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).current_ = (*this).current_.wrapping_add(1);
        this
    }
}

impl NodeAuxData_NodeOrigin_UnknownNodeOrigin_const_iterator {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).current_ = (*this).current_.wrapping_add(1);
        this
    }
}

impl NodeAuxData_SourcePosition_f104 {
    pub unsafe fn begin(this: *const Self) -> NodeAuxData_SourcePosition_f104_const_iterator {
        NodeAuxData_SourcePosition_f104_const_iterator::new(&raw const (*this).aux_data_, 0)
    }
}

impl NodeAuxData_NodeOrigin_UnknownNodeOrigin {
    pub unsafe fn begin(this: *const Self) -> NodeAuxData_NodeOrigin_UnknownNodeOrigin_const_iterator {
        NodeAuxData_NodeOrigin_UnknownNodeOrigin_const_iterator::new(&raw const (*this).aux_data_, 0)
    }
}

impl NodeAuxData_SourcePosition_f104 {
    pub unsafe fn end(this: *const Self) -> NodeAuxData_SourcePosition_f104_const_iterator {
        NodeAuxData_SourcePosition_f104_const_iterator::new(
            &raw const (*this).aux_data_,
            ZoneVector_SourcePosition::size(&raw const (*this).aux_data_),
        )
    }
}

impl NodeAuxData_NodeOrigin_UnknownNodeOrigin {
    pub unsafe fn end(this: *const Self) -> NodeAuxData_NodeOrigin_UnknownNodeOrigin_const_iterator {
        NodeAuxData_NodeOrigin_UnknownNodeOrigin_const_iterator::new(
            &raw const (*this).aux_data_,
            ZoneVector_NodeOrigin::size(&raw const (*this).aux_data_),
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NodeAuxDataMap_i32_m1 {
    pub map_: ZoneUnorderedMap_u32_i32,
}

impl NodeAuxDataMap_i32_m1 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, zone: *mut Zone) {
        ZoneUnorderedMap_u32_i32::ctor(&raw mut (*this).map_, zone, 0);
    }
}
