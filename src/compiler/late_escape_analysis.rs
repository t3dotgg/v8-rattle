// Copyright 2022 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/late-escape-analysis.cc, src/compiler/late-escape-analysis.h

use std::ptr;
use crate::lib::deque::DequeRecyclingZoneAllocator;
use crate::lib::hash_table::{__hash_const_iterator, ne_hash_const_iterator};
use crate::lib::optional::optional;
use crate::lib::unordered_map::{UnorderedMapI32Node, eq};
use crate::lib::unordered_set::UnorderedSetNodeZoneAllocator;
use crate::src::compiler::common_operator::CommonOperatorBuilder;
use crate::src::compiler::graph_reducer::{AdvancedReducer, AdvancedReducerEditor, Reducer, Reduction};
use crate::src::compiler::node::{Edge, InputEdges, InputEdgesIterator, Node, UseEdgesIterator};
use crate::src::compiler::node_properties::NodeProperties;
use crate::src::compiler::opcodes::IrOpcodeValue;
use crate::src::compiler::turbofan_graph::TFGraph;
use crate::src::zone::zone::Zone;
use crate::src::zone::zone_containers::{NodeDeque, ZoneUnorderedMapI32, ZoneUnorderedSetNode};

/// Eliminate allocated objects that have no uses besides the stores initializing
/// the object.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct LateEscapeAnalysis {
    pub base: AdvancedReducer,
    pub dead: *mut Node,
    pub all_allocations: ZoneUnorderedSetNode,
    /// Key: Allocation; Value: Number of witnesses for the allocation escaping.
    pub escaping_allocations: ZoneUnorderedMapI32,
    pub revisit: NodeDeque,
}

impl LateEscapeAnalysis {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        NodeDeque::destroy::<64, 64>(&raw mut (*this).revisit);
        ZoneUnorderedMapI32::destroy(&raw mut (*this).escaping_allocations);
        ZoneUnorderedSetNode::destroy(&raw mut (*this).all_allocations);
        AdvancedReducer::destroy(this as *mut AdvancedReducer);
    }

    #[inline]
    pub unsafe fn reducer_name(this: *const Self) -> *const i8 { c"LateEscapeAnalysis".as_ptr() }

    #[inline]
    pub unsafe fn dead(this: *const Self) -> *mut Node { (*this).dead }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LateEscapeAnalysisVtable {
    pub destroy: unsafe fn(*mut LateEscapeAnalysis),
    pub delete: unsafe fn(*mut LateEscapeAnalysis),
    pub reducer_name: unsafe fn(*const LateEscapeAnalysis) -> *const i8,
    pub finalize: unsafe fn(*mut LateEscapeAnalysis),
    pub reduce: unsafe fn(*mut LateEscapeAnalysis, *mut Node) -> Reduction,
}

pub static LATE_ESCAPE_ANALYSIS_VTABLE: rt::Const<(rt::VTable<LateEscapeAnalysisVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: LateEscapeAnalysisVtable {
            destroy: LateEscapeAnalysis::destroy,
            delete: |p0| unsafe {
                LateEscapeAnalysis::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            reducer_name: LateEscapeAnalysis::reducer_name,
            finalize: LateEscapeAnalysis::finalize,
            reduce: LateEscapeAnalysis::reduce,
        },
    },));

impl LateEscapeAnalysis {
    pub unsafe fn construct(
        this: *mut Self,
        editor: *mut AdvancedReducerEditor,
        graph: *mut TFGraph,
        common: *mut CommonOperatorBuilder,
        zone: *mut Zone,
    ) {
        *(this as *mut AdvancedReducer) = AdvancedReducer::new(editor);
        (*this).base.base.vptr = rt::table!(LATE_ESCAPE_ANALYSIS_VTABLE);
        (*this).dead = TFGraph::new_node_2(graph, CommonOperatorBuilder::dead(common));
        ZoneUnorderedSetNode::construct(&raw mut (*this).all_allocations, zone, 0);
        ZoneUnorderedMapI32::construct(&raw mut (*this).escaping_allocations, zone, 0);
        (*this).revisit = NodeDeque::new(zone);
    }
}

pub unsafe fn is_store(edge: Edge) -> bool {
    rt::dcheck!(matches!(Node::opcode(edge.to()), IrOpcodeValue::AllocateRaw));
    rt::dcheck!(NodeProperties::is_value_edge(edge));
    match Node::opcode(edge.from()) {
        IrOpcodeValue::InitializeImmutableInObject
        | IrOpcodeValue::Store
        | IrOpcodeValue::StoreElement
        | IrOpcodeValue::StoreField
        | IrOpcodeValue::StoreToObject => edge.index() == 0,
        _ => false,
    }
}

pub unsafe fn is_escaping_allocation_witness(edge: Edge) -> bool {
    if !matches!(Node::opcode(edge.to()), IrOpcodeValue::AllocateRaw) {
        return false;
    }
    if !NodeProperties::is_value_edge(edge) {
        return false;
    }
    !is_store(edge)
}

impl LateEscapeAnalysis {
    pub unsafe fn reduce(this: *mut Self, node: *mut Node) -> Reduction {
        if matches!(Node::opcode(node), IrOpcodeValue::AllocateRaw) {
            UnorderedSetNodeZoneAllocator::insert_copy(&raw mut (*this).all_allocations.base, &raw const node);
            return Reducer::no_change();
        }
        let range = Node::input_edges(node);
        let mut begin = InputEdges::begin(&raw const range);
        let end = InputEdges::end(&raw const range);
        while begin.ne(end) {
            let edge = begin.deref();
            if is_escaping_allocation_witness(edge) {
                Self::record_escaping_allocation(this, edge.to());
            }
            InputEdgesIterator::inc(&raw mut begin);
        }
        Reducer::no_change()
    }

    pub unsafe fn finalize(this: *mut Self) {
        let mut begin = UnorderedSetNodeZoneAllocator::begin_mut(&raw mut (*this).all_allocations.base);
        let end = UnorderedSetNodeZoneAllocator::end_mut(&raw mut (*this).all_allocations.base);
        while ne_hash_const_iterator(begin, end) {
            let alloc_ = *begin.deref();
            if !Self::is_escaping(this, alloc_) {
                Self::remove_allocation(this, alloc_);
            }
            __hash_const_iterator::inc(&raw mut begin);
        }
        while !DequeRecyclingZoneAllocator::empty(&raw const (*this).revisit.base) {
            let alloc_ = *DequeRecyclingZoneAllocator::front::<64>(&raw mut (*this).revisit.base);
            DequeRecyclingZoneAllocator::pop_front::<64>(&raw mut (*this).revisit.base);
            if !Self::is_escaping(this, alloc_) && !Node::is_dead(alloc_) {
                Self::remove_allocation(this, alloc_);
            }
        }
    }
}

pub unsafe fn try_get_stored_value(node: *mut Node) -> optional<*mut Node> {
    let value_index: i32 = match Node::opcode(node) {
        IrOpcodeValue::InitializeImmutableInObject
        | IrOpcodeValue::Store
        | IrOpcodeValue::StoreElement
        | IrOpcodeValue::StoreToObject => 2,
        IrOpcodeValue::StoreField => 1,
        _ => return optional::<*mut Node>::new_2(),
    };
    optional::from_value(NodeProperties::get_value_input(node, value_index))
}

impl LateEscapeAnalysis {
    pub unsafe fn is_escaping(this: *mut Self, node: *mut Node) -> bool {
        rt::dcheck!(matches!(Node::opcode(node), IrOpcodeValue::AllocateRaw));
        let escaping = UnorderedMapI32Node::find_mut_2(&raw mut (*this).escaping_allocations.base, &raw const node);
        if eq(escaping, UnorderedMapI32Node::end_mut(&raw mut (*this).escaping_allocations.base)) {
            return false;
        }
        (*escaping.arrow()).second != 0
    }

    pub unsafe fn remove_allocation(this: *mut Self, node: *mut Node) {
        rt::dcheck!(matches!(Node::opcode(node), IrOpcodeValue::AllocateRaw));
        let range = Node::use_edges(node);
        let mut begin = range.begin();
        let end = range.end();
        while begin.ne(end) {
            'next: {
                let edge = begin.deref();
                if !NodeProperties::is_value_edge(edge) {
                    break 'next;
                }
                let use_ = edge.from();
                if Node::is_dead(use_) {
                    break 'next;
                }
                // The value stored by this Store node might be another allocation which has
                // no more uses. Affected allocations are revisited.
                let mut stored_value = try_get_stored_value(use_);
                if stored_value.base.base.base.base.base.has_value()
                    && matches!(Node::opcode(*optional::value_mut(&raw mut stored_value)), IrOpcodeValue::AllocateRaw)
                    && *optional::value_mut(&raw mut stored_value) != node
                {
                    Self::remove_witness(this, *optional::value_mut(&raw mut stored_value));
                    DequeRecyclingZoneAllocator::push_back_copy::<64>(
                        &raw mut (*this).revisit.base,
                        optional::value_mut(&raw mut stored_value),
                    );
                }
                AdvancedReducer::replace_with_value(
                    this as *mut AdvancedReducer,
                    use_,
                    Self::dead(this),
                    ptr::null_mut(),
                    ptr::null_mut(),
                );
                Node::kill(use_);
            }
            UseEdgesIterator::inc(&raw mut begin);
        }
        // Remove the allocation from the effect and control chains.
        AdvancedReducer::replace_with_value(
            this as *mut AdvancedReducer,
            node,
            Self::dead(this),
            ptr::null_mut(),
            ptr::null_mut(),
        );
        Node::kill(node);
    }

    pub unsafe fn record_escaping_allocation(this: *mut Self, allocation: *mut Node) {
        rt::dcheck!(matches!(Node::opcode(allocation), IrOpcodeValue::AllocateRaw));
        let p = UnorderedMapI32Node::index_copy_ptr(&raw mut (*this).escaping_allocations.base, &raw const allocation);
        *p = (*p).wrapping_add(1);
    }

    pub unsafe fn remove_witness(this: *mut Self, allocation: *mut Node) {
        rt::dcheck!(matches!(Node::opcode(allocation), IrOpcodeValue::AllocateRaw));
        // DCHECK_GT(escaping_allocations[allocation], 0);
        let p = UnorderedMapI32Node::index_copy_ptr(&raw mut (*this).escaping_allocations.base, &raw const allocation);
        *p = (*p).wrapping_sub(1);
    }
}
