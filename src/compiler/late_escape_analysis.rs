// Copyright 2022 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/late-escape-analysis.cc, src/compiler/late-escape-analysis.h

use crate::src::compiler::common_operator::CommonOperatorBuilder;
use crate::src::compiler::graph_reducer::{AdvancedReducer, AdvancedReducer_Editor, Reducer, Reduction};
use crate::src::compiler::node::{Edge, Node, Node_InputEdges, Node_InputEdges_iterator, Node_UseEdges_iterator};
use crate::src::compiler::node_properties::NodeProperties;
use crate::src::compiler::opcodes::IrOpcode;
use crate::src::compiler::turbofan_graph::TFGraph;
use crate::src::copies::lib::__hash_table::{__hash_const_iterator_8a8b, op_ne___hash_const_iterator_8a8b_ref};
use crate::src::copies::lib::__optional::optional::optional_Node_ptr;
use crate::src::copies::lib::deque::deque_Node_ptr_4d47;
use crate::src::copies::lib::unordered_map::{op_eq___hash_map_iterator_d7dc_ref, unordered_map_Node_ptr_i32_78a0};
use crate::src::copies::lib::unordered_set::unordered_set_Node_ptr_a740;
use crate::src::zone::zone::Zone;
use crate::src::zone::zone_containers::{ZoneDeque_Node_ptr, ZoneUnorderedMap_Node_ptr_i32, ZoneUnorderedSet_Node_ptr};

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
        ZoneUnorderedMap_Node_ptr_i32::ctor(&raw mut (*this).escaping_allocations_, zone, 0);
        (*this).revisit_ = ZoneDeque_Node_ptr::new(zone);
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
    if Node::opcode(edge.to()) as i32 != IrOpcode::kAllocateRaw as i32 {
        return false;
    }
    if !NodeProperties::IsValueEdge(edge) {
        return false;
    }
    !IsStore(edge)
}

impl LateEscapeAnalysis {
    pub unsafe fn Reduce(this: *mut Self, node: *mut Node) -> Reduction {
        if Node::opcode(node) as i32 == IrOpcode::kAllocateRaw as i32 {
            unordered_set_Node_ptr_a740::insert(&raw mut (*this).all_allocations_.base, &raw const node);
            return Reducer::NoChange();
        }
        let range_1 = Node::input_edges(node);
        let mut begin_1 = Node_InputEdges::begin(&raw const range_1);
        let end_1 = Node_InputEdges::end(&raw const range_1);
        while begin_1.op_ne(end_1) {
            let edge: Edge = begin_1.op_deref();
            if IsEscapingAllocationWitness(edge) {
                Self::RecordEscapingAllocation(this, edge.to());
            }
            Node_InputEdges_iterator::op_inc(&raw mut begin_1);
        }
        Reducer::NoChange()
    }

    pub unsafe fn Finalize(this: *mut Self) {
        let mut begin_1 = unordered_set_Node_ptr_a740::begin(&raw mut (*this).all_allocations_.base);
        let end_1 = unordered_set_Node_ptr_a740::end(&raw mut (*this).all_allocations_.base);
        while op_ne___hash_const_iterator_8a8b_ref(begin_1, end_1) {
            let alloc_ = *begin_1.op_deref();
            if !Self::IsEscaping(this, alloc_) {
                Self::RemoveAllocation(this, alloc_);
            }
            __hash_const_iterator_8a8b::op_inc(&raw mut begin_1);
        }
        while !deque_Node_ptr_4d47::empty(&raw const (*this).revisit_.base) {
            let alloc_ = *deque_Node_ptr_4d47::front(&raw mut (*this).revisit_.base);
            deque_Node_ptr_4d47::pop_front(&raw mut (*this).revisit_.base);
            if !Self::IsEscaping(this, alloc_) && !Node::IsDead(alloc_) {
                Self::RemoveAllocation(this, alloc_);
            }
        }
    }
}

pub unsafe fn TryGetStoredValue(node: *mut Node) -> optional_Node_ptr {
    let mut value_index: i32 = 0;
    match Node::opcode(node) {
        IrOpcode::kInitializeImmutableInObject
        | IrOpcode::kStore
        | IrOpcode::kStoreElement
        | IrOpcode::kStoreToObject => {
            value_index = 2;
        }
        IrOpcode::kStoreField => {
            value_index = 1;
        }
        _ => return optional_Node_ptr::new(),
    }
    optional_Node_ptr::new_Node_ptr_0(NodeProperties::GetValueInput(node, value_index))
}

impl LateEscapeAnalysis {
    pub unsafe fn IsEscaping(this: *mut Self, node: *mut Node) -> bool {
        let escaping =
            unordered_map_Node_ptr_i32_78a0::find(&raw mut (*this).escaping_allocations_.base, &raw const node);
        if op_eq___hash_map_iterator_d7dc_ref(
            escaping,
            unordered_map_Node_ptr_i32_78a0::end(&raw mut (*this).escaping_allocations_.base),
        ) {
            return false;
        }
        (*escaping.op_arrow()).second != 0
    }

    pub unsafe fn RemoveAllocation(this: *mut Self, node: *mut Node) {
        let range_1 = Node::use_edges(node);
        let mut begin_1: Node_UseEdges_iterator = range_1.begin();
        let end_1: Node_UseEdges_iterator = range_1.end();
        while begin_1.op_ne(end_1) {
            'next: {
                let edge: Edge = begin_1.op_deref();
                if !NodeProperties::IsValueEdge(edge) {
                    break 'next;
                }
                let use_: *mut Node = edge.from();
                if Node::IsDead(use_) {
                    break 'next;
                }
                // The value stored by this Store node might be another allocation which has
                // no more uses. Affected allocations are revisited.
                let mut stored_value = TryGetStoredValue(use_);
                if stored_value.base.base.base.base.base.has_value()
                    && Node::opcode(*optional_Node_ptr::value(&raw mut stored_value)) as i32
                        == IrOpcode::kAllocateRaw as i32
                    && *optional_Node_ptr::value(&raw mut stored_value) != node
                {
                    Self::RemoveWitness(this, *optional_Node_ptr::value(&raw mut stored_value));
                    deque_Node_ptr_4d47::__Cr_push_back_Node_ptr_ref_709d0(
                        &raw mut (*this).revisit_.base,
                        optional_Node_ptr::value(&raw mut stored_value),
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
        let p_1 = unordered_map_Node_ptr_i32_78a0::op_index(
            &raw mut (*this).escaping_allocations_.base,
            &raw const allocation,
        );
        *p_1 = (*p_1).wrapping_add(1);
    }

    pub unsafe fn RemoveWitness(this: *mut Self, allocation: *mut Node) {
        let p_1 = unordered_map_Node_ptr_i32_78a0::op_index(
            &raw mut (*this).escaping_allocations_.base,
            &raw const allocation,
        );
        *p_1 = (*p_1).wrapping_sub(1);
    }
}

// Eliminate allocated objects that have no uses besides the stores initializing
// the object.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct LateEscapeAnalysis {
    pub base: AdvancedReducer,
    pub dead_: *mut Node,
    pub all_allocations_: ZoneUnorderedSet_Node_ptr,
    // Key: Allocation; Value: Number of witnesses for the allocation escaping.
    pub escaping_allocations_: ZoneUnorderedMap_Node_ptr_i32,
    pub revisit_: ZoneDeque_Node_ptr,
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
        ZoneDeque_Node_ptr::dtor(&raw mut (*this).revisit_);
        ZoneUnorderedMap_Node_ptr_i32::dtor(&raw mut (*this).escaping_allocations_);
        ZoneUnorderedSet_Node_ptr::dtor(&raw mut (*this).all_allocations_);
        AdvancedReducer::dtor(this as *mut AdvancedReducer);
    }

    #[inline]
    pub unsafe fn reducer_name(this: *const Self) -> *const i8 { c"LateEscapeAnalysis".as_ptr() }

    #[inline]
    pub unsafe fn dead(this: *const Self) -> *mut Node { (*this).dead_ }
}
