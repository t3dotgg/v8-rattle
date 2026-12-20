// Copyright 2015 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/state-values-utils.cc, src/compiler/state-values-utils.h

use crate::lib::array::__Cr_array_b7f31;
use crate::src::base::hashmap::{
    CustomMatcherTemplateHashMapImpl, TemplateHashMapImpl_void_ptr_9024, TemplateHashMapImpl_void_ptr_9024_Impl,
    kDefaultHashMapCapacity,
};
use crate::src::base::logging::{CmpGTImpl_i32_i32, V8_Fatal, base_CmpNEImpl_T_T_425_f2b8f};
use crate::src::codegen::machine_type::MachineType;
use crate::src::compiler::bytecode_liveness_map::BytecodeLivenessState;
use crate::src::compiler::common_operator::{
    CommonOperatorBuilder, MachineTypesOf, SparseInputMask, SparseInputMaskOf, SparseInputMask_InputIterator,
    op_ne_SparseInputMask_ref,
};
use crate::src::compiler::js_graph::JSGraph;
use crate::src::compiler::machine_graph::MachineGraph;
use crate::src::compiler::node::Node;
use crate::src::compiler::opcodes::IrOpcode;
use crate::src::compiler::turbofan_graph::TFGraph;
use crate::src::zone::zone::{Zone, ZoneAllocationPolicy};
use crate::src::zone::zone_containers::{ZoneVector, ZoneVector_array_Node_ptr_8};

impl StateValuesCache {
    pub unsafe fn ctor(this: *mut Self, js_graph: *mut JSGraph) {
        (*this).js_graph_ = js_graph;
        CustomMatcherTemplateHashMapImpl::<ZoneAllocationPolicy, TemplateHashMapImpl_void_ptr_9024_Impl>::ctor(
            &raw mut (*this).hash_map_,
            Some(Self::AreKeysEqual),
            kDefaultHashMapCapacity,
            ZoneAllocationPolicy::new_Zone_ptr(Self::zone(this)),
        );
        (*this).working_space_ = ZoneVector_array_Node_ptr_8::new(Self::zone(this));
        (*this).empty_state_values_ = std::ptr::null_mut::<Node>();
    }

    pub unsafe fn AreKeysEqual(key1: *mut rt::c_void, key2: *mut rt::c_void) -> bool {
        let node_key1 = key1 as *mut StateValuesCache_NodeKey;
        let node_key2 = key2 as *mut StateValuesCache_NodeKey;
        if (*node_key1).node.is_null() {
            if (*node_key2).node.is_null() {
                Self::AreValueKeysEqual(
                    key1 as *mut StateValuesCache_StateValuesKey,
                    key2 as *mut StateValuesCache_StateValuesKey,
                )
            } else {
                Self::IsKeysEqualToNode(key1 as *mut StateValuesCache_StateValuesKey, (*node_key2).node)
            }
        } else if (*node_key2).node.is_null() {
            // If the nodes are already processed, they must be the same.
            Self::IsKeysEqualToNode(key2 as *mut StateValuesCache_StateValuesKey, (*node_key1).node)
        } else {
            (*node_key1).node == (*node_key2).node
        }
    }

    pub unsafe fn IsKeysEqualToNode(key: *mut StateValuesCache_StateValuesKey, node: *mut Node) -> bool {
        if (*key).count != Node::InputCount(node) as usize {
            return false;
        }
        let node_mask = SparseInputMaskOf(Node::op(node));
        if op_ne_SparseInputMask_ref(&raw const node_mask, &raw const (*key).mask) {
            return false;
        }
        // Comparing real inputs rather than sparse inputs, since we already know the
        // sparse input masks are the same.
        for i in 0..(*key).count {
            if *(*key).values.add(i) != Node::InputAt(node, i as i32) {
                return false;
            }
        }
        true
    }

    pub unsafe fn AreValueKeysEqual(
        key1: *mut StateValuesCache_StateValuesKey,
        key2: *mut StateValuesCache_StateValuesKey,
    ) -> bool {
        if (*key1).count != (*key2).count {
            return false;
        }
        if op_ne_SparseInputMask_ref(&raw const (*key1).mask, &raw const (*key2).mask) {
            return false;
        }
        for i in 0..(*key1).count {
            if *(*key1).values.add(i) != *(*key2).values.add(i) {
                return false;
            }
        }
        true
    }

    pub unsafe fn GetEmptyStateValues(this: *mut Self) -> *mut Node {
        if (*this).empty_state_values_.is_null() {
            (*this).empty_state_values_ = TFGraph::NewNode(
                Self::graph(this),
                CommonOperatorBuilder::StateValues(Self::common(this), 0, SparseInputMask::Dense()),
            );
        }
        (*this).empty_state_values_
    }

    pub unsafe fn GetWorkingSpace(this: *mut Self, level_: usize) -> *mut __Cr_array_b7f31<*mut Node, 8> {
        if ZoneVector_array_Node_ptr_8::size(&raw const (*this).working_space_) <= level_ {
            ZoneVector_array_Node_ptr_8::internal_resize_usize_135c5(
                &raw mut (*this).working_space_,
                level_.wrapping_add(1),
            );
        }
        ZoneVector_array_Node_ptr_8::op_index(&raw mut (*this).working_space_, level_)
    }
}

pub unsafe fn StateValuesHashKey(nodes: *mut *mut Node, count: usize) -> i32 {
    let mut hash = count;
    for i in 0..count {
        hash = hash
            .wrapping_mul(23)
            .wrapping_add(if (*nodes.add(i)).is_null() { 0u32 } else { Node::id(*nodes.add(i)) } as usize);
    }
    (hash & 0x7FFFFFFF) as i32
}

impl StateValuesCache {
    pub unsafe fn GetValuesNodeFromCache(
        this: *mut Self,
        nodes: *mut *mut Node,
        count: usize,
        mask: SparseInputMask,
    ) -> *mut Node {
        let mut key = StateValuesCache_StateValuesKey::new(count, mask, nodes);
        let hash = StateValuesHashKey(nodes, count);
        let lookup = TemplateHashMapImpl_void_ptr_9024::base_LookupOrInsert_void_ptr_ref_u32_a29da(
            &raw mut (*this).hash_map_.base,
            &(&raw mut key as *mut rt::c_void),
            hash as u32,
        );
        let node: *mut Node;
        if (*lookup).value.is_null() {
            let node_count = count as i32;
            node = TFGraph::NewNode_i32(
                Self::graph(this),
                CommonOperatorBuilder::StateValues(Self::common(this), node_count, mask),
                node_count,
                nodes,
                false,
            );
            let new_key = Zone::internal_New_T_102_41a51::<StateValuesCache_NodeKey>(
                Self::zone(this),
                StateValuesCache_NodeKey::new(node),
            );
            (*lookup).key = new_key as *mut rt::c_void;
            (*lookup).value = node as *mut rt::c_void;
        } else {
            node = (*lookup).value as *mut Node;
        }
        node
    }

    /// Fills {node_buffer}, starting from {node_count}, with {values}, starting
    /// at {values_idx}, sparsely encoding according to {liveness}. {node_count} is
    /// updated with the new number of inputs in {node_buffer}, and a bitmask of
    /// the sparse encoding is returned.
    pub unsafe fn FillBufferWithValues(
        this: *mut Self,
        node_buffer: *mut __Cr_array_b7f31<*mut Node, 8>,
        node_count: *mut usize,
        values_idx: *mut usize,
        values: *mut *mut Node,
        count: usize,
        liveness: *const BytecodeLivenessState,
    ) -> u32 {
        let mut input_mask: u32 = 0;
        // Virtual nodes are the live nodes plus the implicit optimized out nodes,
        // which are implied by the liveness mask.
        let mut virtual_node_count = *node_count;
        while *values_idx < count
            && *node_count < Self::kMaxInputCount
            && virtual_node_count < SparseInputMask::kMaxSparseInputs as usize
        {
            if liveness.is_null() || BytecodeLivenessState::RegisterIsLive(liveness, *values_idx as i32) {
                input_mask |= 1i32.wrapping_shl(virtual_node_count as u32) as u32;
                *__Cr_array_b7f31::<*mut Node, 8>::op_index(node_buffer, {
                    let v_1 = *node_count;
                    *node_count = v_1.wrapping_add(1);
                    v_1
                }) = *values.add(*values_idx);
            }
            virtual_node_count = virtual_node_count.wrapping_add(1);
            *values_idx = (*values_idx).wrapping_add(1);
        }
        // Add the end marker at the end of the mask.
        input_mask |= SparseInputMask::kEndMarker.wrapping_shl(virtual_node_count as u32);
        input_mask
    }

    pub unsafe fn BuildTree(
        this: *mut Self,
        values_idx: *mut usize,
        values: *mut *mut Node,
        count: usize,
        liveness: *const BytecodeLivenessState,
        level_: usize,
    ) -> *mut Node {
        let node_buffer = Self::GetWorkingSpace(this, level_);
        let mut node_count: usize = 0;
        let mut input_mask = SparseInputMask::kDenseBitMask;
        if level_ == 0 {
            input_mask =
                Self::FillBufferWithValues(this, node_buffer, &raw mut node_count, values_idx, values, count, liveness);
            // Make sure we returned a sparse input mask.
        } else {
            while *values_idx < count && node_count < Self::kMaxInputCount {
                if count.wrapping_sub(*values_idx) < Self::kMaxInputCount.wrapping_sub(node_count) {
                    // If we have fewer values remaining than inputs remaining, dump the
                    // remaining values into this node.
                    // TODO(leszeks): We could optimise this further by only counting
                    // remaining live nodes.

                    let previous_input_count = node_count;
                    input_mask = Self::FillBufferWithValues(
                        this,
                        node_buffer,
                        &raw mut node_count,
                        values_idx,
                        values,
                        count,
                        liveness,
                    );
                    // Make sure we have exhausted our values.
                    // Make sure we returned a sparse input mask.
                    // Make sure we haven't touched inputs below previous_input_count in the
                    // mask.
                    // Mark all previous inputs as live.
                    input_mask |= 1i32.wrapping_shl(previous_input_count as u32).wrapping_sub(1) as u32;
                    break;
                } else {
                    // Otherwise, add the values to a subtree and add that as an input.
                    let subtree = Self::BuildTree(this, values_idx, values, count, liveness, level_.wrapping_sub(1));
                    let v_1 = node_count;
                    node_count = v_1.wrapping_add(1);
                    *__Cr_array_b7f31::<*mut Node, 8>::op_index(node_buffer, v_1) = subtree;
                    // Don't touch the bitmask, so that it stays dense.
                }
            }
        }
        if node_count == 1 && input_mask == SparseInputMask::kDenseBitMask {
            // Elide the StateValue node if there is only one, dense input. This will
            // only happen if we built a single subtree (as nodes with values are always
            // sparse), and so we can replace ourselves with it.
            *__Cr_array_b7f31::<*mut Node, 8>::op_index(node_buffer, 0)
        } else {
            Self::GetValuesNodeFromCache(
                this,
                __Cr_array_b7f31::<*mut Node, 8>::data(node_buffer),
                node_count,
                SparseInputMask::new(input_mask),
            )
        }
    }

    pub unsafe fn GetNodeForValues(
        this: *mut Self,
        values: *mut *mut Node,
        count: usize,
        liveness: *const BytecodeLivenessState,
    ) -> *mut Node {
        if count == 0 {
            return Self::GetEmptyStateValues(this);
        }
        // This is a worst-case tree height estimate, assuming that all values are
        // live. We could get a better estimate by counting zeroes in the liveness
        // vector, but there's no point -- any excess height in the tree will be
        // collapsed by the single-input elision at the end of BuildTree.
        let mut height: usize = 0;
        let mut max_inputs = Self::kMaxInputCount;
        while count > max_inputs {
            height = height.wrapping_add(1);
            max_inputs = max_inputs.wrapping_mul(Self::kMaxInputCount);
        }
        let mut values_idx: usize = 0;
        let tree = Self::BuildTree(this, &raw mut values_idx, values, count, liveness, height);
        // The values should be exhausted by the end of BuildTree.
        // The 'tree' must be rooted with a state value node.
        tree
    }
}

impl StateValuesAccess_iterator {
    pub unsafe fn ctor_Node_ptr(this: *mut Self, node: *mut Node) {
        (*this).current_depth_ = 0;
        *(&raw mut (*this).stack_ as *mut SparseInputMask_InputIterator).offset((*this).current_depth_ as isize) =
            SparseInputMask::IterateOverInputs(&mut SparseInputMaskOf(Node::op(node)), node);
        Self::EnsureValid(this);
    }

    pub unsafe fn Top(this: *mut Self) -> *mut SparseInputMask_InputIterator {
        (&raw mut (*this).stack_ as *mut SparseInputMask_InputIterator).offset((*this).current_depth_ as isize)
    }

    pub unsafe fn Push(this: *mut Self, node: *mut Node) {
        (*this).current_depth_ = (*this).current_depth_.wrapping_add(1);
        let _cmp = CmpGTImpl_i32_i32(Self::kMaxInlineDepth, (*this).current_depth_);
        rt::check!(_cmp, V8_Fatal, c"kMaxInlineDepth > current_depth_");
        *(&raw mut (*this).stack_ as *mut SparseInputMask_InputIterator).offset((*this).current_depth_ as isize) =
            SparseInputMask::IterateOverInputs(&mut SparseInputMaskOf(Node::op(node)), node);
    }

    pub unsafe fn Pop(this: *mut Self) { (*this).current_depth_ = (*this).current_depth_.wrapping_sub(1); }

    pub unsafe fn Advance(this: *mut Self) {
        SparseInputMask_InputIterator::Advance(Self::Top(this));
        Self::EnsureValid(this);
    }

    /// Returns the number of empty nodes that were skipped over.
    pub unsafe fn AdvanceTillNotEmpty(this: *mut Self) -> usize {
        let mut count: usize = 0;
        while !Self::done(this) && SparseInputMask_InputIterator::IsEmpty(Self::Top(this)) {
            count = count.wrapping_add(SparseInputMask_InputIterator::AdvanceToNextRealOrEnd(Self::Top(this)));
            Self::EnsureValid(this);
        }
        count
    }

    pub unsafe fn EnsureValid(this: *mut Self) {
        loop {
            let top = Self::Top(this);
            if SparseInputMask_InputIterator::IsEmpty(top) {
                // We are on a valid (albeit optimized out) node.
                return;
            }
            if SparseInputMask_InputIterator::IsEnd(top) {
                // We have hit the end of this iterator. Pop the stack and move to the
                // next sibling iterator.
                Self::Pop(this);
                if Self::done(this) {
                    // Stack is exhausted, we have reached the end.
                    return;
                }
                SparseInputMask_InputIterator::Advance(Self::Top(this));
                continue;
            }
            // At this point the value is known to be live and within our input nodes.
            let value_node = SparseInputMask_InputIterator::GetReal(top);
            if Node::opcode(value_node) == IrOpcode::kStateValues
                || Node::opcode(value_node) == IrOpcode::kTypedStateValues
            {
                // Nested state, we need to push to the stack.
                Self::Push(this, value_node);
                continue;
            }
            // We are on a valid node, we can stop the iteration.
            return;
        }
    }

    pub unsafe fn node(this: *mut Self) -> *mut Node {
        SparseInputMask_InputIterator::Get(Self::Top(this), std::ptr::null_mut::<Node>())
    }

    pub unsafe fn type_(this: *mut Self) -> MachineType {
        let parent = SparseInputMask_InputIterator::parent(Self::Top(this));
        if Node::opcode(parent) == IrOpcode::kStateValues {
            MachineType::AnyTagged()
        } else {
            let types = MachineTypesOf(Node::op(parent));
            *ZoneVector::<MachineType>::op_index_const(
                types,
                SparseInputMask_InputIterator::real_index(Self::Top(this)) as usize,
            )
        }
    }

    pub unsafe fn op_ne(this: *const Self, other: *const Self) -> bool {
        // We only allow comparison with end().
        rt::check!(Self::done(other), V8_Fatal, c"other.done()");
        !Self::done(this)
    }

    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        Self::Advance(this);
        this
    }

    pub unsafe fn op_deref(this: *mut Self) -> StateValuesAccess_TypedNode {
        StateValuesAccess_TypedNode::new(Self::node(this), Self::type_(this))
    }
}

impl StateValuesAccess {
    pub unsafe fn size(this: *const Self) -> usize {
        let mut count: usize = 0;
        let mut mask = SparseInputMaskOf(Node::op((*this).node_));
        let mut iterator = SparseInputMask::IterateOverInputs(&raw mut mask, (*this).node_);
        while !SparseInputMask_InputIterator::IsEnd(&raw const iterator) {
            if SparseInputMask_InputIterator::IsEmpty(&raw const iterator) {
                count = count.wrapping_add(1);
            } else {
                let value = SparseInputMask_InputIterator::GetReal(&raw const iterator);
                if Node::opcode(value) == IrOpcode::kStateValues || Node::opcode(value) == IrOpcode::kTypedStateValues {
                    count = count.wrapping_add(Self::size(&Self::new(value)));
                } else {
                    count = count.wrapping_add(1);
                }
            }
            SparseInputMask_InputIterator::Advance(&raw mut iterator);
        }
        count
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StateValuesCache {
    pub js_graph_: *mut JSGraph,
    pub hash_map_: CustomMatcherTemplateHashMapImpl<ZoneAllocationPolicy, TemplateHashMapImpl_void_ptr_9024_Impl>,
    /// One working space per level.
    pub working_space_: ZoneVector_array_Node_ptr_8,
    pub empty_state_values_: *mut Node,
}

impl StateValuesCache {
    pub const kMaxInputCount: usize = 8;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StateValuesCache_NodeKey {
    pub node: *mut Node,
}

impl StateValuesCache_NodeKey {
    #[inline]
    pub unsafe fn new(node: *mut Node) -> Self { Self { node } }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StateValuesCache_StateValuesKey {
    pub base: StateValuesCache_NodeKey,
    /// ValueArray - array of nodes ({node} has to be nullptr).
    pub count: usize,
    pub mask: SparseInputMask,
    pub values: *mut *mut Node,
}

impl StateValuesCache_StateValuesKey {
    #[inline]
    pub unsafe fn new(count: usize, mask: SparseInputMask, values: *mut *mut Node) -> Self {
        Self { base: StateValuesCache_NodeKey::new(std::ptr::null_mut::<Node>()), count, mask, values }
    }
}

impl StateValuesCache {
    #[inline]
    pub unsafe fn graph(this: *mut Self) -> *mut TFGraph {
        MachineGraph::graph((*this).js_graph_ as *const MachineGraph)
    }

    #[inline]
    pub unsafe fn common(this: *mut Self) -> *mut CommonOperatorBuilder {
        MachineGraph::common((*this).js_graph_ as *const MachineGraph)
    }

    #[inline]
    pub unsafe fn zone(this: *mut Self) -> *mut Zone { TFGraph::zone(Self::graph(this)) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StateValuesAccess {
    pub node_: *mut Node,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StateValuesAccess_TypedNode {
    pub node: *mut Node,
    pub type_: MachineType,
}

impl StateValuesAccess_TypedNode {
    #[inline]
    pub unsafe fn new(node: *mut Node, type_: MachineType) -> Self { Self { node, type_ } }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StateValuesAccess_iterator {
    pub stack_: [SparseInputMask_InputIterator; StateValuesAccess_iterator::kMaxInlineDepth as usize],
    pub current_depth_: i32,
}

impl StateValuesAccess_iterator {
    #[inline]
    pub unsafe fn done(this: *const Self) -> bool { (*this).current_depth_ < 0 }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) { (*this).current_depth_ = -1; }

    pub const kMaxInlineDepth: i32 = 8;
}

impl StateValuesAccess {
    #[inline]
    pub unsafe fn new(node: *mut Node) -> Self {
        let this = Self { node_: node };
        // We must not iterate parameters if they have been dead code eliminated.
        let _cmp = base_CmpNEImpl_T_T_425_f2b8f(Node::opcode(node), IrOpcode::kDeadValue);
        rt::check!(_cmp, V8_Fatal, c"node->opcode() != IrOpcode::kDeadValue");
        this
    }

    #[inline]
    pub unsafe fn begin(self) -> StateValuesAccess_iterator {
        rt::local!(v_1, StateValuesAccess_iterator);
        StateValuesAccess_iterator::ctor_Node_ptr(v_1, self.node_);
        *v_1
    }

    #[inline]
    pub unsafe fn begin_without_receiver(self) -> StateValuesAccess_iterator {
        // Skip the receiver.
        *StateValuesAccess_iterator::op_inc(&mut self.begin())
    }

    #[inline]
    pub unsafe fn begin_without_receiver_and_skip(this: *mut Self, mut n_skips: i32) -> StateValuesAccess_iterator {
        let mut it = (*this).begin_without_receiver();
        while n_skips > 0 && !StateValuesAccess_iterator::done(&raw const it) {
            StateValuesAccess_iterator::op_inc(&raw mut it);
            n_skips = n_skips.wrapping_sub(1);
        }
        it
    }

    #[inline]
    pub unsafe fn end(self) -> StateValuesAccess_iterator {
        rt::local!(v_1, StateValuesAccess_iterator);
        StateValuesAccess_iterator::ctor(v_1);
        *v_1
    }
}
