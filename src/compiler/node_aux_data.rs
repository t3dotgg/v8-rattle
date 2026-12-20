// Copyright 2014 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/node-aux-data.h

use crate::lib::__utility::pair::{__Cr_make_pair_T_T_525_a8df9, pair};
use crate::src::codegen::source_position::{SourcePosition, op_ne};
use crate::src::compiler::branch_elimination::BranchCondition;
use crate::src::compiler::compiler_source_position_table::SourcePositionTable;
use crate::src::compiler::control_path_state::ControlPathState;
use crate::src::compiler::functional_list::FunctionalList;
use crate::src::compiler::loop_variable_optimizer::LoopVariableOptimizer_Constraint;
use crate::src::compiler::node::Node;
use crate::src::compiler::node_origin_table::{NodeOrigin, NodeOriginTable};
use crate::src::compiler::turboshaft::index::OpIndex;
use crate::src::compiler::wasm_gc_operator_reducer::NodeWithType;
use crate::src::copies::lib::__utility::pair::make_pair_usize_ref_NodeOrigin_ref;
use crate::src::zone::zone::Zone;
use crate::src::zone::zone_containers::{
    ZoneUnorderedMap_u32_i32, ZoneVector, ZoneVector_ControlPathState_NodeWithType_1, ZoneVector_e0e6,
};

pub unsafe fn DefaultConstruct_bool(zone: *mut Zone) -> bool { false }

pub unsafe fn DefaultConstruct<T: Copy>(zone: *mut Zone) -> *const T { std::ptr::null::<T>() }

pub unsafe fn DefaultConstruct_FunctionalList_Constraint(
    zone: *mut Zone,
) -> FunctionalList<LoopVariableOptimizer_Constraint> {
    FunctionalList::<LoopVariableOptimizer_Constraint>::new()
}

pub unsafe fn DefaultConstruct_OpIndex(zone: *mut Zone) -> OpIndex { OpIndex::new() }

pub unsafe fn ZoneConstruct_3965(zone: *mut Zone) -> ControlPathState<BranchCondition, 0> {
    ControlPathState::<BranchCondition, 0>::compiler_new_Zone_ptr_beca1(zone)
}

pub unsafe fn ZoneConstruct_ControlPathState_NodeWithType_1(zone: *mut Zone) -> ControlPathState<NodeWithType, 1> {
    ControlPathState::<NodeWithType, 1>::compiler_new_Zone_ptr_24ff7(zone)
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NodeAuxData<T> {
    pub zone_: *mut Zone,
    pub aux_data_: ZoneVector<T>,
}

pub type NodeAuxData_b7bc = NodeAuxData<ControlPathState<BranchCondition, 0>>;

pub type NodeAuxData_7969 = NodeAuxData<ControlPathState<NodeWithType, 1>>;

impl<T: Copy> NodeAuxData<T> {
    #[inline]
    pub unsafe fn new(zone: *mut Zone) -> Self { Self { zone_: zone, aux_data_: ZoneVector::<T>::new(zone) } }

    pub unsafe fn begin(this: *const Self) -> NodeAuxData_const_iterator<T> {
        NodeAuxData_const_iterator::<T>::new(&raw const (*this).aux_data_, 0)
    }

    pub unsafe fn end(this: *const Self) -> NodeAuxData_const_iterator<T> {
        NodeAuxData_const_iterator::<T>::new(
            &raw const (*this).aux_data_,
            ZoneVector::<T>::size(&raw const (*this).aux_data_),
        )
    }
}

impl NodeAuxData<bool> {
    #[inline]
    pub unsafe fn compiler_new_usize_Zone_ptr_b5fa9(initial_size: usize, zone: *mut Zone) -> Self {
        Self {
            zone_: zone,
            aux_data_: ZoneVector::<bool>::internal_new_usize_T_Zone_ptr_47b1f(
                initial_size,
                DefaultConstruct_bool(zone),
                zone,
            ),
        }
    }

    /// Update entry. Returns true iff entry was changed.
    #[inline]
    pub unsafe fn Set_Node_ptr_bool_ref(this: *mut Self, node: *mut Node, data: *const bool) -> bool {
        let id = Node::id(node);
        Self::Set(this, id, data)
    }

    #[inline]
    pub unsafe fn Set(this: *mut Self, id: u32, data: *const bool) -> bool {
        if id as usize >= ZoneVector::<bool>::size(&raw const (*this).aux_data_) {
            ZoneVector::<bool>::internal_resize_usize_T_1a58f(
                &raw mut (*this).aux_data_,
                id.wrapping_add(1) as usize,
                &DefaultConstruct_bool((*this).zone_),
            );
        }
        if *ZoneVector::<bool>::op_index(&raw mut (*this).aux_data_, id as usize) != *data {
            *ZoneVector::<bool>::op_index(&raw mut (*this).aux_data_, id as usize) = *data;
            return true;
        }
        false
    }

    #[inline]
    pub unsafe fn compiler_Get_Node_ptr_const_9407c(this: *const Self, node: *mut Node) -> bool {
        Self::compiler_Get_u32_const_47120(this, Node::id(node))
    }

    #[inline]
    pub unsafe fn compiler_Get_u32_const_47120(this: *const Self, id: u32) -> bool {
        if (id as usize) < ZoneVector::<bool>::size(&raw const (*this).aux_data_) {
            *ZoneVector::<bool>::op_index_const(&raw const (*this).aux_data_, id as usize)
        } else {
            DefaultConstruct_bool((*this).zone_)
        }
    }
}

impl<T: Copy> NodeAuxData<*const T> {
    #[inline]
    pub unsafe fn compiler_new_usize_Zone_ptr_a0e49(initial_size: usize, zone: *mut Zone) -> Self {
        Self {
            zone_: zone,
            aux_data_: ZoneVector::<*const T>::internal_new_usize_T_Zone_ptr_9f577(
                initial_size,
                DefaultConstruct::<T>(zone),
                zone,
            ),
        }
    }

    #[inline]
    pub unsafe fn Set_Node_ptr_AbstractState_ptr_ref(this: *mut Self, node: *mut Node, data: *const *const T) -> bool {
        let id = Node::id(node);
        Self::Set_AbstractState_ptr_ref(this, id, data)
    }

    #[inline]
    pub unsafe fn Set_AbstractState_ptr_ref(this: *mut Self, id: u32, data: *const *const T) -> bool {
        if id as usize >= ZoneVector::<*const T>::size(&raw const (*this).aux_data_) {
            ZoneVector::<*const T>::internal_resize_usize_T_6a373(
                &raw mut (*this).aux_data_,
                id.wrapping_add(1) as usize,
                &DefaultConstruct::<T>((*this).zone_),
            );
        }
        if *ZoneVector::<*const T>::op_index(&raw mut (*this).aux_data_, id as usize) != *data {
            *ZoneVector::<*const T>::op_index(&raw mut (*this).aux_data_, id as usize) = *data;
            return true;
        }
        false
    }

    #[inline]
    pub unsafe fn compiler_Get_Node_ptr_const_0fbe5(this: *const Self, node: *mut Node) -> *const T {
        Self::compiler_Get_u32_const_b3b53(this, Node::id(node))
    }

    #[inline]
    pub unsafe fn compiler_Get_u32_const_b3b53(this: *const Self, id: u32) -> *const T {
        if (id as usize) < ZoneVector::<*const T>::size(&raw const (*this).aux_data_) {
            *ZoneVector::<*const T>::op_index_const(&raw const (*this).aux_data_, id as usize)
        } else {
            DefaultConstruct::<T>((*this).zone_)
        }
    }
}

impl NodeAuxData_b7bc {
    #[inline]
    pub unsafe fn compiler_new_usize_Zone_ptr_87a04(initial_size: usize, zone: *mut Zone) -> Self {
        Self {
            zone_: zone,
            aux_data_: ZoneVector_e0e6::internal_new_usize_T_Zone_ptr_9f577(
                initial_size,
                ZoneConstruct_3965(zone),
                zone,
            ),
        }
    }

    #[inline]
    pub unsafe fn Set_Node_ptr_ControlPathState_BranchCondition_0_ref(
        this: *mut Self,
        node: *mut Node,
        data: *const ControlPathState<BranchCondition, 0>,
    ) -> bool {
        let id = Node::id(node);
        Self::Set_ControlPathState_BranchCondition_0_ref(this, id, data)
    }

    #[inline]
    pub unsafe fn Set_ControlPathState_BranchCondition_0_ref(
        this: *mut Self,
        id: u32,
        data: *const ControlPathState<BranchCondition, 0>,
    ) -> bool {
        if id as usize >= ZoneVector_e0e6::size(&raw const (*this).aux_data_) {
            ZoneVector_e0e6::internal_resize_usize_T_6a373(
                &raw mut (*this).aux_data_,
                id.wrapping_add(1) as usize,
                &ZoneConstruct_3965((*this).zone_),
            );
        }
        if ControlPathState::<BranchCondition, 0>::op_ne_ControlPathState_BranchCondition_0_ref(
            ZoneVector_e0e6::op_index(&raw mut (*this).aux_data_, id as usize),
            data,
        ) {
            *ZoneVector_e0e6::op_index(&raw mut (*this).aux_data_, id as usize) = *data;
            return true;
        }
        false
    }

    #[inline]
    pub unsafe fn compiler_Get_Node_ptr_const_b38ea(
        this: *const Self,
        node: *mut Node,
    ) -> ControlPathState<BranchCondition, 0> {
        Self::compiler_Get_u32_const_190ef(this, Node::id(node))
    }

    #[inline]
    pub unsafe fn compiler_Get_u32_const_190ef(this: *const Self, id: u32) -> ControlPathState<BranchCondition, 0> {
        if (id as usize) < ZoneVector_e0e6::size(&raw const (*this).aux_data_) {
            *ZoneVector_e0e6::op_index_const(&raw const (*this).aux_data_, id as usize)
        } else {
            ZoneConstruct_3965((*this).zone_)
        }
    }
}

impl NodeAuxData_7969 {
    #[inline]
    pub unsafe fn compiler_new_usize_Zone_ptr_61810(initial_size: usize, zone: *mut Zone) -> Self {
        Self {
            zone_: zone,
            aux_data_: ZoneVector_ControlPathState_NodeWithType_1::internal_new_usize_T_Zone_ptr_9f577(
                initial_size,
                ZoneConstruct_ControlPathState_NodeWithType_1(zone),
                zone,
            ),
        }
    }

    #[inline]
    pub unsafe fn Set_Node_ptr_ControlPathState_NodeWithType_1_ref(
        this: *mut Self,
        node: *mut Node,
        data: *const ControlPathState<NodeWithType, 1>,
    ) -> bool {
        let id = Node::id(node);
        Self::Set_ControlPathState_NodeWithType_1_ref(this, id, data)
    }

    #[inline]
    pub unsafe fn Set_ControlPathState_NodeWithType_1_ref(
        this: *mut Self,
        id: u32,
        data: *const ControlPathState<NodeWithType, 1>,
    ) -> bool {
        if id as usize >= ZoneVector_ControlPathState_NodeWithType_1::size(&raw const (*this).aux_data_) {
            ZoneVector_ControlPathState_NodeWithType_1::internal_resize_usize_T_6a373(
                &raw mut (*this).aux_data_,
                id.wrapping_add(1) as usize,
                &ZoneConstruct_ControlPathState_NodeWithType_1((*this).zone_),
            );
        }
        if ControlPathState::<NodeWithType, 1>::op_ne(
            ZoneVector_ControlPathState_NodeWithType_1::op_index(&raw mut (*this).aux_data_, id as usize),
            data,
        ) {
            *ZoneVector_ControlPathState_NodeWithType_1::op_index(&raw mut (*this).aux_data_, id as usize) = *data;
            return true;
        }
        false
    }

    #[inline]
    pub unsafe fn compiler_Get_Node_ptr_const_6ef38(
        this: *const Self,
        node: *mut Node,
    ) -> ControlPathState<NodeWithType, 1> {
        Self::compiler_Get_u32_const_710b9(this, Node::id(node))
    }

    #[inline]
    pub unsafe fn compiler_Get_u32_const_710b9(this: *const Self, id: u32) -> ControlPathState<NodeWithType, 1> {
        if (id as usize) < ZoneVector_ControlPathState_NodeWithType_1::size(&raw const (*this).aux_data_) {
            *ZoneVector_ControlPathState_NodeWithType_1::op_index_const(&raw const (*this).aux_data_, id as usize)
        } else {
            ZoneConstruct_ControlPathState_NodeWithType_1((*this).zone_)
        }
    }
}

impl NodeAuxData<FunctionalList<LoopVariableOptimizer_Constraint>> {
    #[inline]
    pub unsafe fn compiler_new_usize_Zone_ptr_76235(initial_size: usize, zone: *mut Zone) -> Self {
        Self {
            zone_: zone,
            aux_data_:
                ZoneVector::<FunctionalList<LoopVariableOptimizer_Constraint>>::internal_new_usize_T_Zone_ptr_9f577(
                    initial_size,
                    DefaultConstruct_FunctionalList_Constraint(zone),
                    zone,
                ),
        }
    }

    #[inline]
    pub unsafe fn Set_Node_ptr_FunctionalList_Constraint_ref(
        this: *mut Self,
        node: *mut Node,
        data: *const FunctionalList<LoopVariableOptimizer_Constraint>,
    ) -> bool {
        let id = Node::id(node);
        Self::Set_FunctionalList_Constraint_ref(this, id, data)
    }

    #[inline]
    pub unsafe fn Set_FunctionalList_Constraint_ref(
        this: *mut Self,
        id: u32,
        data: *const FunctionalList<LoopVariableOptimizer_Constraint>,
    ) -> bool {
        if id as usize
            >= ZoneVector::<FunctionalList<LoopVariableOptimizer_Constraint>>::size(&raw const (*this).aux_data_)
        {
            ZoneVector::<FunctionalList<LoopVariableOptimizer_Constraint>>::internal_resize_usize_T_6a373(
                &raw mut (*this).aux_data_,
                id.wrapping_add(1) as usize,
                &DefaultConstruct_FunctionalList_Constraint((*this).zone_),
            );
        }
        if (*ZoneVector::<FunctionalList<LoopVariableOptimizer_Constraint>>::op_index(
            &raw mut (*this).aux_data_,
            id as usize,
        ))
        .op_ne(*data)
        {
            *ZoneVector::<FunctionalList<LoopVariableOptimizer_Constraint>>::op_index(
                &raw mut (*this).aux_data_,
                id as usize,
            ) = *data;
            return true;
        }
        false
    }

    #[inline]
    pub unsafe fn compiler_Get_Node_ptr_const_97646(
        this: *const Self,
        node: *mut Node,
    ) -> FunctionalList<LoopVariableOptimizer_Constraint> {
        Self::compiler_Get_u32_const_f5d97(this, Node::id(node))
    }

    #[inline]
    pub unsafe fn compiler_Get_u32_const_f5d97(
        this: *const Self,
        id: u32,
    ) -> FunctionalList<LoopVariableOptimizer_Constraint> {
        if (id as usize)
            < ZoneVector::<FunctionalList<LoopVariableOptimizer_Constraint>>::size(&raw const (*this).aux_data_)
        {
            *ZoneVector::<FunctionalList<LoopVariableOptimizer_Constraint>>::op_index_const(
                &raw const (*this).aux_data_,
                id as usize,
            )
        } else {
            DefaultConstruct_FunctionalList_Constraint((*this).zone_)
        }
    }
}

impl NodeAuxData<SourcePosition> {
    #[inline]
    pub unsafe fn Set_Node_ptr_SourcePosition_ref(
        this: *mut Self,
        node: *mut Node,
        data: *const SourcePosition,
    ) -> bool {
        let id = Node::id(node);
        Self::Set_SourcePosition_ref(this, id, data)
    }

    #[inline]
    pub unsafe fn Set_SourcePosition_ref(this: *mut Self, id: u32, data: *const SourcePosition) -> bool {
        if id as usize >= ZoneVector::<SourcePosition>::size(&raw const (*this).aux_data_) {
            ZoneVector::<SourcePosition>::internal_resize_usize_T_6a373(
                &raw mut (*this).aux_data_,
                id.wrapping_add(1) as usize,
                &SourcePositionTable::UnknownSourcePosition((*this).zone_),
            );
        }
        if op_ne(*ZoneVector::<SourcePosition>::op_index(&raw mut (*this).aux_data_, id as usize), *data) {
            *ZoneVector::<SourcePosition>::op_index(&raw mut (*this).aux_data_, id as usize) = *data;
            return true;
        }
        false
    }

    #[inline]
    pub unsafe fn compiler_Get_Node_ptr_const_342cd(this: *const Self, node: *mut Node) -> SourcePosition {
        Self::compiler_Get_u32_const_78164(this, Node::id(node))
    }

    #[inline]
    pub unsafe fn compiler_Get_u32_const_78164(this: *const Self, id: u32) -> SourcePosition {
        if (id as usize) < ZoneVector::<SourcePosition>::size(&raw const (*this).aux_data_) {
            *ZoneVector::<SourcePosition>::op_index_const(&raw const (*this).aux_data_, id as usize)
        } else {
            SourcePositionTable::UnknownSourcePosition((*this).zone_)
        }
    }
}

impl NodeAuxData<NodeOrigin> {
    #[inline]
    pub unsafe fn Set_Node_ptr_NodeOrigin_ref(this: *mut Self, node: *mut Node, data: *const NodeOrigin) -> bool {
        let id = Node::id(node);
        Self::Set_NodeOrigin_ref(this, id, data)
    }

    #[inline]
    pub unsafe fn Set_NodeOrigin_ref(this: *mut Self, id: u32, data: *const NodeOrigin) -> bool {
        if id as usize >= ZoneVector::<NodeOrigin>::size(&raw const (*this).aux_data_) {
            ZoneVector::<NodeOrigin>::internal_resize_usize_T_6a373(
                &raw mut (*this).aux_data_,
                id.wrapping_add(1) as usize,
                &NodeOriginTable::UnknownNodeOrigin((*this).zone_),
            );
        }
        if crate::src::compiler::node_origin_table::op_ne(
            ZoneVector::<NodeOrigin>::op_index(&raw mut (*this).aux_data_, id as usize),
            data,
        ) {
            *ZoneVector::<NodeOrigin>::op_index(&raw mut (*this).aux_data_, id as usize) = *data;
            return true;
        }
        false
    }

    #[inline]
    pub unsafe fn compiler_Get_Node_ptr_const_a305f(this: *const Self, node: *mut Node) -> NodeOrigin {
        Self::compiler_Get_u32_const_68c84(this, Node::id(node))
    }

    #[inline]
    pub unsafe fn compiler_Get_u32_const_68c84(this: *const Self, id: u32) -> NodeOrigin {
        if (id as usize) < ZoneVector::<NodeOrigin>::size(&raw const (*this).aux_data_) {
            *ZoneVector::<NodeOrigin>::op_index_const(&raw const (*this).aux_data_, id as usize)
        } else {
            NodeOriginTable::UnknownNodeOrigin((*this).zone_)
        }
    }
}

impl NodeAuxData<OpIndex> {
    #[inline]
    pub unsafe fn Set_Node_ptr_OpIndex_ref(this: *mut Self, node: *mut Node, data: *const OpIndex) -> bool {
        let id = Node::id(node);
        Self::Set_OpIndex_ref(this, id, data)
    }

    #[inline]
    pub unsafe fn Set_OpIndex_ref(this: *mut Self, id: u32, data: *const OpIndex) -> bool {
        if id as usize >= ZoneVector::<OpIndex>::size(&raw const (*this).aux_data_) {
            ZoneVector::<OpIndex>::internal_resize_usize_T_6a373(
                &raw mut (*this).aux_data_,
                id.wrapping_add(1) as usize,
                &DefaultConstruct_OpIndex((*this).zone_),
            );
        }
        if (*ZoneVector::<OpIndex>::op_index(&raw mut (*this).aux_data_, id as usize)).op_ne(*data) {
            *ZoneVector::<OpIndex>::op_index(&raw mut (*this).aux_data_, id as usize) = *data;
            return true;
        }
        false
    }

    #[inline]
    pub unsafe fn compiler_Get_Node_ptr_const_d539b(this: *const Self, node: *mut Node) -> OpIndex {
        Self::compiler_Get_u32_const_25894(this, Node::id(node))
    }

    #[inline]
    pub unsafe fn compiler_Get_u32_const_25894(this: *const Self, id: u32) -> OpIndex {
        if (id as usize) < ZoneVector::<OpIndex>::size(&raw const (*this).aux_data_) {
            *ZoneVector::<OpIndex>::op_index_const(&raw const (*this).aux_data_, id as usize)
        } else {
            DefaultConstruct_OpIndex((*this).zone_)
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NodeAuxData_const_iterator<T> {
    pub data_: *const ZoneVector<T>,
    pub current_: usize,
}

impl<T: Copy> NodeAuxData_const_iterator<T> {
    #[inline]
    pub unsafe fn new(data: *const ZoneVector<T>, current: usize) -> Self { Self { data_: data, current_: current } }

    #[inline]
    pub unsafe fn op_eq(self, other: Self) -> bool { self.current_ == other.current_ && self.data_ == other.data_ }

    #[inline]
    pub unsafe fn op_ne(self, other: Self) -> bool { !self.op_eq(other) }

    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).current_ = (*this).current_.wrapping_add(1);
        this
    }
}

impl NodeAuxData_const_iterator<SourcePosition> {
    #[inline]
    pub unsafe fn compiler_op_deref_const_655b7(this: *const Self) -> pair<usize, SourcePosition> {
        __Cr_make_pair_T_T_525_a8df9::<usize, SourcePosition>(
            (*this).current_,
            *ZoneVector::<SourcePosition>::op_index_const((*this).data_, (*this).current_),
        )
    }
}

impl NodeAuxData_const_iterator<NodeOrigin> {
    #[inline]
    pub unsafe fn compiler_op_deref_const_207fb(this: *const Self) -> pair<usize, NodeOrigin> {
        make_pair_usize_ref_NodeOrigin_ref(
            (*this).current_,
            ZoneVector::<NodeOrigin>::op_index_const((*this).data_, (*this).current_),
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
        ZoneUnorderedMap_u32_i32::ctor_Zone_ptr(&raw mut (*this).map_, zone, 0);
    }
}
