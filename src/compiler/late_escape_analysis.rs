// Copyright 2022 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/late-escape-analysis.cc, src/compiler/late-escape-analysis.h

use std::ptr;
use crate::lib::deque::DequeRecyclingZoneAllocator;
use crate::lib::hash_table::ne_hash_const_iterator;
use crate::lib::optional::optional_2;
use crate::lib::unordered_map::{UnorderedMapI32Node, eq};
use crate::lib::unordered_set::UnorderedSetNodeZoneAllocator;
use crate::src::compiler::common_operator::CommonOperatorBuilder;
use crate::src::compiler::graph_reducer::{AdvancedReducer, AdvancedReducerEditor, Reducer, Reduction};
use crate::src::compiler::node::{Edge, Node};
use crate::src::compiler::node_properties::NodeProperties;
use crate::src::compiler::opcodes::IrOpcodeValue;
use crate::src::compiler::turbofan_graph::TFGraph;
use crate::src::zone::zone::Zone;
use crate::src::zone::zone_containers::{NodeDeque, ZoneUnorderedMapI32, ZoneUnorderedSetNode};
use rt::{Place as _, Ptr, Text as _};

/// Eliminate allocated objects that have no uses besides the stores initializing
/// the object.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct LateEscapeAnalysis {
    pub base: AdvancedReducer,
    pub dead: Ptr<Node>,
    pub all_allocations: ZoneUnorderedSetNode,
    /// Key: Allocation; Value: Number of witnesses for the allocation escaping.
    pub escaping_allocations: ZoneUnorderedMapI32,
    pub revisit: NodeDeque,
}

rt::derives!(LateEscapeAnalysis, base: AdvancedReducer);

impl LateEscapeAnalysis {
    #[inline]
    pub unsafe fn destroy(&self) {
        self.revisit.destroy::<64, 64>();
        self.escaping_allocations.destroy();
        self.all_allocations.destroy();
        AdvancedReducer::destroy(self);
    }

    #[inline]
    pub unsafe fn reducer_name(&self) -> Ptr<i8> { c"LateEscapeAnalysis".p() }

    #[inline]
    pub unsafe fn dead(&self) -> Ptr<Node> { self.dead }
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
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            reducer_name: |p0| unsafe { (*p0).reducer_name().raw() as *const i8 },
            finalize: |p0| unsafe { (*p0).finalize() },
            reduce: |p0, p1| unsafe { (*p0).reduce(Ptr::new(p1)) },
        },
    },));

impl LateEscapeAnalysis {
    pub unsafe fn construct(
        &self,
        editor: Ptr<AdvancedReducerEditor>,
        graph: Ptr<TFGraph>,
        common: Ptr<CommonOperatorBuilder>,
        zone: Ptr<Zone>,
    ) {
        *self.p().cast::<AdvancedReducer>().m() = AdvancedReducer::new(editor);
        self.m().vptr = Ptr::new(rt::table!(LATE_ESCAPE_ANALYSIS_VTABLE));
        self.m().dead = graph.new_node_2(common.dead());
        self.all_allocations.construct(zone, 0);
        self.escaping_allocations.construct(zone, 0);
        self.m().revisit = NodeDeque::new(zone);
    }
}

pub unsafe fn is_store(edge: Edge) -> bool {
    rt::dcheck!(matches!(edge.to().opcode(), IrOpcodeValue::AllocateRaw));
    rt::dcheck!(NodeProperties::is_value_edge(edge));
    match edge.from().opcode() {
        IrOpcodeValue::InitializeImmutableInObject
        | IrOpcodeValue::Store
        | IrOpcodeValue::StoreElement
        | IrOpcodeValue::StoreField
        | IrOpcodeValue::StoreToObject => edge.index() == 0,
        _ => false,
    }
}

pub unsafe fn is_escaping_allocation_witness(edge: Edge) -> bool {
    if !matches!(edge.to().opcode(), IrOpcodeValue::AllocateRaw) {
        return false;
    }
    if !NodeProperties::is_value_edge(edge) {
        return false;
    }
    !is_store(edge)
}

impl LateEscapeAnalysis {
    pub unsafe fn reduce(&self, node: Ptr<Node>) -> Reduction {
        if matches!(node.opcode(), IrOpcodeValue::AllocateRaw) {
            UnorderedSetNodeZoneAllocator::insert_copy(&self.all_allocations, node.p());
            return Reducer::no_change();
        }
        let range = node.input_edges();
        let begin = range.begin();
        let end = range.end();
        while begin.ne(end) {
            let edge = begin.deref();
            if is_escaping_allocation_witness(edge) {
                self.record_escaping_allocation(edge.to());
            }
            begin.inc();
        }
        Reducer::no_change()
    }

    pub unsafe fn finalize(&self) {
        let begin = UnorderedSetNodeZoneAllocator::begin_mut(&self.all_allocations);
        let end = UnorderedSetNodeZoneAllocator::end_mut(&self.all_allocations);
        while ne_hash_const_iterator(begin, end) {
            let alloc_ = *begin.deref();
            if !self.is_escaping(alloc_) {
                self.remove_allocation(alloc_);
            }
            begin.inc();
        }
        while !DequeRecyclingZoneAllocator::<Ptr<Node>>::empty(&self.revisit) {
            let alloc_ = *DequeRecyclingZoneAllocator::<Ptr<Node>>::front::<64>(&self.revisit);
            DequeRecyclingZoneAllocator::<Ptr<Node>>::pop_front::<64>(&self.revisit);
            if !self.is_escaping(alloc_) && !alloc_.is_dead() {
                self.remove_allocation(alloc_);
            }
        }
    }
}

pub unsafe fn try_get_stored_value(node: Ptr<Node>) -> optional_2<Ptr<Node>> {
    let value_index: i32 = match node.opcode() {
        IrOpcodeValue::InitializeImmutableInObject
        | IrOpcodeValue::Store
        | IrOpcodeValue::StoreElement
        | IrOpcodeValue::StoreToObject => 2,
        IrOpcodeValue::StoreField => 1,
        _ => return optional_2::new(),
    };
    optional_2::from_value(NodeProperties::get_value_input(node, value_index))
}

impl LateEscapeAnalysis {
    pub unsafe fn is_escaping(&self, node: Ptr<Node>) -> bool {
        rt::dcheck!(matches!(node.opcode(), IrOpcodeValue::AllocateRaw));
        let escaping = UnorderedMapI32Node::find_mut_2(&self.escaping_allocations, node.p());
        if eq(escaping, UnorderedMapI32Node::end_mut(&self.escaping_allocations)) {
            return false;
        }
        escaping.second != 0
    }

    pub unsafe fn remove_allocation(&self, node: Ptr<Node>) {
        rt::dcheck!(matches!(node.opcode(), IrOpcodeValue::AllocateRaw));
        let range = node.use_edges();
        let begin = range.begin();
        let end = range.end();
        while begin.ne(end) {
            'next: {
                let edge = begin.deref();
                if !NodeProperties::is_value_edge(edge) {
                    break 'next;
                }
                let use_ = edge.from();
                if use_.is_dead() {
                    break 'next;
                }
                // The value stored by this Store node might be another allocation which has
                // no more uses. Affected allocations are revisited.
                let stored_value = try_get_stored_value(use_);
                if stored_value.has_value()
                    && matches!((*stored_value.value_mut()).opcode(), IrOpcodeValue::AllocateRaw)
                    && *stored_value.value_mut() != node
                {
                    self.remove_witness(*stored_value.value_mut());
                    DequeRecyclingZoneAllocator::<Ptr<Node>>::push_back_copy::<64>(
                        &self.revisit,
                        stored_value.value_mut(),
                    );
                }
                self.replace_with_value(use_, self.dead(), Ptr::null(), Ptr::null());
                use_.kill();
            }
            begin.inc();
        }
        // Remove the allocation from the effect and control chains.
        self.replace_with_value(node, self.dead(), Ptr::null(), Ptr::null());
        node.kill();
    }

    pub unsafe fn record_escaping_allocation(&self, allocation: Ptr<Node>) {
        rt::dcheck!(matches!(allocation.opcode(), IrOpcodeValue::AllocateRaw));
        let p = UnorderedMapI32Node::index_copy(&self.escaping_allocations, allocation.p());
        *p.m() = (*p).wrapping_add(1);
    }

    pub unsafe fn remove_witness(&self, allocation: Ptr<Node>) {
        rt::dcheck!(matches!(allocation.opcode(), IrOpcodeValue::AllocateRaw));
        // DCHECK_GT(escaping_allocations[allocation], 0);
        let p = UnorderedMapI32Node::index_copy(&self.escaping_allocations, allocation.p());
        *p.m() = (*p).wrapping_sub(1);
    }
}
