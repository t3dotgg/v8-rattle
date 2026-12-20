// Copyright 2022 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/late-escape-analysis.cc, src/compiler/late-escape-analysis.h

use crate::lib::__hash_table::{__Cr_op_ne_T_T_abc4b, __hash_const_iterator_8a8b};
use crate::lib::__optional::optional::__Cr_optional_15d95;
use crate::lib::deque::__Cr_deque_ed089;
use crate::lib::unordered_map::{__Cr_op_eq_T_T_95895, unordered_map_Node_ptr_i32_78a0};
use crate::lib::unordered_set::unordered_set_Node_ptr_a740;
use crate::src::compiler::common_operator::CommonOperatorBuilder;
use crate::src::compiler::graph_reducer::{AdvancedReducer, AdvancedReducer_Editor, Reducer, Reduction};
use crate::src::compiler::node::{Edge, Node, Node_InputEdges, Node_InputEdges_iterator, Node_UseEdges_iterator};
use crate::src::compiler::node_properties::NodeProperties;
use crate::src::compiler::opcodes::IrOpcode;
use crate::src::compiler::turbofan_graph::TFGraph;
use crate::src::zone::zone::Zone;
use crate::src::zone::zone_containers::{ZoneDeque, ZoneUnorderedMap_Node_ptr_i32, ZoneUnorderedSet_Node_ptr};

impl LateEscapeAnalysis {
    pub unsafe fn ctor(
        this: *mut Self,
        editor: *mut AdvancedReducer_Editor,
        graph: *mut TFGraph,
        common: *mut CommonOperatorBuilder,
        zone: *mut Zone,
    ) {
        *(this as *mut AdvancedReducer) = AdvancedReducer::new(editor);
        (*this).base.base.vptr = &raw const LateEscapeAnalysis_VTABLE.0.0.slots as *const rt::Table;
        (*this).dead_ = TFGraph::NewNode(graph, CommonOperatorBuilder::Dead(common));
        ZoneUnorderedSet_Node_ptr::ctor(&raw mut (*this).all_allocations_, zone, 0);
        ZoneUnorderedMap_Node_ptr_i32::ctor_Zone_ptr(&raw mut (*this).escaping_allocations_, zone, 0);
        (*this).revisit_ = ZoneDeque::<*mut Node>::new_Zone_ptr(zone);
    }
}

pub unsafe fn IsStore(edge: Edge) -> bool {
    match Node::opcode(edge.from()) {
        IrOpcode::kInitializeImmutableInObject
        | IrOpcode::kStore
        | IrOpcode::kStoreElement
        | IrOpcode::kStoreField
        | IrOpcode::kStoreToObject => edge.index() == 0,
        _ => false,
    }
}

pub unsafe fn IsEscapingAllocationWitness(edge: Edge) -> bool {
    if Node::opcode(edge.to()) != IrOpcode::kAllocateRaw {
        return false;
    }
    if !NodeProperties::IsValueEdge(edge) {
        return false;
    }
    !IsStore(edge)
}

impl LateEscapeAnalysis {
    pub unsafe fn Reduce(this: *mut Self, node: *mut Node) -> Reduction {
        if Node::opcode(node) == IrOpcode::kAllocateRaw {
            unordered_set_Node_ptr_a740::__Cr_insert_T_6c4bf(&raw mut (*this).all_allocations_.base, &raw const node);
            return Reducer::NoChange();
        }
        let range_1 = Node::input_edges(node);
        let mut begin_1 = Node_InputEdges::begin(&raw const range_1);
        let end_1 = Node_InputEdges::end(&raw const range_1);
        while begin_1.op_ne(end_1) {
            let edge = begin_1.op_deref();
            if IsEscapingAllocationWitness(edge) {
                Self::RecordEscapingAllocation(this, edge.to());
            }
            Node_InputEdges_iterator::op_inc(&raw mut begin_1);
        }
        Reducer::NoChange()
    }

    pub unsafe fn Finalize(this: *mut Self) {
        let mut begin_1 = unordered_set_Node_ptr_a740::__Cr_begin_cd7a7(&raw mut (*this).all_allocations_.base);
        let end_1 = unordered_set_Node_ptr_a740::__Cr_end_03469(&raw mut (*this).all_allocations_.base);
        while __Cr_op_ne_T_T_abc4b::<*mut Node, *mut Node>(begin_1, end_1) {
            let alloc_ = *begin_1.op_deref();
            if !Self::IsEscaping(this, alloc_) {
                Self::RemoveAllocation(this, alloc_);
            }
            __hash_const_iterator_8a8b::op_inc(&raw mut begin_1);
        }
        while !__Cr_deque_ed089::<*mut Node>::empty(&raw const (*this).revisit_.base) {
            let alloc_ = *__Cr_deque_ed089::<*mut Node>::front::<64>(&raw mut (*this).revisit_.base);
            __Cr_deque_ed089::<*mut Node>::pop_front::<64>(&raw mut (*this).revisit_.base);
            if !Self::IsEscaping(this, alloc_) && !Node::IsDead(alloc_) {
                Self::RemoveAllocation(this, alloc_);
            }
        }
    }
}

pub unsafe fn TryGetStoredValue(node: *mut Node) -> __Cr_optional_15d95<*mut Node> {
    let value_index: i32 = match Node::opcode(node) {
        IrOpcode::kInitializeImmutableInObject
        | IrOpcode::kStore
        | IrOpcode::kStoreElement
        | IrOpcode::kStoreToObject => 2,
        IrOpcode::kStoreField => 1,
        _ => return __Cr_optional_15d95::<*mut Node>::__Cr_new_192e9(),
    };
    __Cr_optional_15d95::<*mut Node>::__Cr_new_T_389_124fd(NodeProperties::GetValueInput(node, value_index))
}

impl LateEscapeAnalysis {
    pub unsafe fn IsEscaping(this: *mut Self, node: *mut Node) -> bool {
        let escaping = unordered_map_Node_ptr_i32_78a0::__Cr_find_T_88feb(
            &raw mut (*this).escaping_allocations_.base,
            &raw const node,
        );
        if __Cr_op_eq_T_T_95895::<*mut Node, i32>(
            escaping,
            unordered_map_Node_ptr_i32_78a0::end(&raw mut (*this).escaping_allocations_.base),
        ) {
            return false;
        }
        (*escaping.op_arrow()).second != 0
    }

    pub unsafe fn RemoveAllocation(this: *mut Self, node: *mut Node) {
        let range_1 = Node::use_edges(node);
        let mut begin_1 = range_1.begin();
        let end_1 = range_1.end();
        while begin_1.op_ne(end_1) {
            'next: {
                let edge = begin_1.op_deref();
                if !NodeProperties::IsValueEdge(edge) {
                    break 'next;
                }
                let use_ = edge.from();
                if Node::IsDead(use_) {
                    break 'next;
                }
                // The value stored by this Store node might be another allocation which has
                // no more uses. Affected allocations are revisited.
                let mut stored_value = TryGetStoredValue(use_);
                if stored_value.base.base.base.base.base.__Cr_has_value_const_bef97()
                    && Node::opcode(*__Cr_optional_15d95::<*mut Node>::__Cr_value_f7c19(&raw mut stored_value))
                        == IrOpcode::kAllocateRaw
                    && *__Cr_optional_15d95::<*mut Node>::__Cr_value_f7c19(&raw mut stored_value) != node
                {
                    Self::RemoveWitness(
                        this,
                        *__Cr_optional_15d95::<*mut Node>::__Cr_value_f7c19(&raw mut stored_value),
                    );
                    __Cr_deque_ed089::<*mut Node>::__Cr_push_back_T_5aedd::<64>(
                        &raw mut (*this).revisit_.base,
                        __Cr_optional_15d95::<*mut Node>::__Cr_value_f7c19(&raw mut stored_value),
                    );
                }
                AdvancedReducer::ReplaceWithValue(
                    this as *mut AdvancedReducer,
                    use_,
                    Self::dead(this),
                    std::ptr::null_mut::<Node>(),
                    std::ptr::null_mut::<Node>(),
                );
                Node::Kill(use_);
            }
            Node_UseEdges_iterator::op_inc(&raw mut begin_1);
        }
        // Remove the allocation from the effect and control chains.
        AdvancedReducer::ReplaceWithValue(
            this as *mut AdvancedReducer,
            node,
            Self::dead(this),
            std::ptr::null_mut::<Node>(),
            std::ptr::null_mut::<Node>(),
        );
        Node::Kill(node);
    }

    pub unsafe fn RecordEscapingAllocation(this: *mut Self, allocation: *mut Node) {
        let p_1 = unordered_map_Node_ptr_i32_78a0::__Cr_op_index_Node_ptr_ref_24428(
            &raw mut (*this).escaping_allocations_.base,
            &raw const allocation,
        );
        *p_1 = (*p_1).wrapping_add(1);
    }

    pub unsafe fn RemoveWitness(this: *mut Self, allocation: *mut Node) {
        let p_1 = unordered_map_Node_ptr_i32_78a0::__Cr_op_index_Node_ptr_ref_24428(
            &raw mut (*this).escaping_allocations_.base,
            &raw const allocation,
        );
        *p_1 = (*p_1).wrapping_sub(1);
    }
}

/// Eliminate allocated objects that have no uses besides the stores initializing
/// the object.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct LateEscapeAnalysis {
    pub base: AdvancedReducer,
    pub dead_: *mut Node,
    pub all_allocations_: ZoneUnorderedSet_Node_ptr,
    /// Key: Allocation; Value: Number of witnesses for the allocation escaping.
    pub escaping_allocations_: ZoneUnorderedMap_Node_ptr_i32,
    pub revisit_: ZoneDeque<*mut Node>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LateEscapeAnalysis_vtable {
    pub destroy: unsafe fn(*mut LateEscapeAnalysis),
    pub delete: unsafe fn(*mut LateEscapeAnalysis),
    pub reducer_name: unsafe fn(*const LateEscapeAnalysis) -> *const i8,
    pub Finalize: unsafe fn(*mut LateEscapeAnalysis),
    pub Reduce: unsafe fn(*mut LateEscapeAnalysis, *mut Node) -> Reduction,
}

pub static LateEscapeAnalysis_VTABLE: rt::Const<(rt::VTable<LateEscapeAnalysis_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: LateEscapeAnalysis_vtable {
            destroy: LateEscapeAnalysis::dtor,
            delete: |p0| unsafe {
                LateEscapeAnalysis::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            reducer_name: LateEscapeAnalysis::reducer_name,
            Finalize: LateEscapeAnalysis::Finalize,
            Reduce: LateEscapeAnalysis::Reduce,
        },
    },));

impl LateEscapeAnalysis {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        ZoneDeque::<*mut Node>::dtor::<64, 64>(&raw mut (*this).revisit_);
        ZoneUnorderedMap_Node_ptr_i32::internal_dtor_01029(&raw mut (*this).escaping_allocations_);
        ZoneUnorderedSet_Node_ptr::dtor(&raw mut (*this).all_allocations_);
        AdvancedReducer::dtor(this as *mut AdvancedReducer);
    }

    #[inline]
    pub unsafe fn reducer_name(this: *const Self) -> *const i8 { c"LateEscapeAnalysis".as_ptr() }

    #[inline]
    pub unsafe fn dead(this: *const Self) -> *mut Node { (*this).dead_ }
}
