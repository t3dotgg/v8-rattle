// Copyright 2015 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/state-values-utils.cc, src/compiler/state-values-utils.h

use std::ptr;
use crate::lib::array::array;
use crate::src::base::hashmap::{
    CustomMatcherTemplateHashMapImplZoneAllocationPolicy, DEFAULT_HASH_MAP_CAPACITY,
    TemplateHashMapImplVoidHashEqualityThenKeyMatcherZoneAllocationPolicy,
};
use crate::src::base::logging::{check, cmp_gt_impl, v8_fatal};
use crate::src::codegen::machine_type::MachineType;
use crate::src::compiler::bytecode_liveness_map::BytecodeLivenessState;
use crate::src::compiler::common_operator::{
    CommonOperatorBuilder, InputIterator, SparseInputMask, machine_types_of, ne_sparse_input_mask, sparse_input_mask_of,
};
use crate::src::compiler::js_graph::JSGraph;
use crate::src::compiler::machine_graph::MachineGraph;
use crate::src::compiler::node::Node;
use crate::src::compiler::opcodes::IrOpcodeValue;
use crate::src::compiler::turbofan_graph::TFGraph;
use crate::src::copies::base::logging::cmp_ne_impl_ir_opcode_value;
use crate::src::zone::zone::{Zone, ZoneAllocationPolicy};
use crate::src::zone::zone_containers::ZoneVector;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StateValuesCache {
    pub js_graph: *mut JSGraph,
    pub hash_map: CustomMatcherTemplateHashMapImplZoneAllocationPolicy,
    /// One working space per level.
    pub working_space: ZoneVector<array<*mut Node, 8>>,
    pub empty_state_values: *mut Node,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NodeKey {
    pub node: *mut Node,
}

impl NodeKey {
    #[inline]
    pub unsafe fn new(node: *mut Node) -> Self { Self { node } }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StateValuesKey {
    pub base: NodeKey,
    /// ValueArray - array of nodes ({node} has to be nullptr).
    pub count: usize,
    pub mask: SparseInputMask,
    pub values: *mut *mut Node,
}

impl StateValuesKey {
    #[inline]
    pub unsafe fn new(count: usize, mask: SparseInputMask, values: *mut *mut Node) -> Self {
        Self { base: NodeKey::new(ptr::null_mut()), count, mask, values }
    }
}

impl StateValuesCache {
    pub const MAX_INPUT_COUNT: usize = 8;

    #[inline]
    pub unsafe fn graph(this: *mut Self) -> *mut TFGraph {
        MachineGraph::graph((*this).js_graph as *const MachineGraph)
    }

    #[inline]
    pub unsafe fn common(this: *mut Self) -> *mut CommonOperatorBuilder {
        MachineGraph::common((*this).js_graph as *const MachineGraph)
    }

    #[inline]
    pub unsafe fn zone(this: *mut Self) -> *mut Zone { TFGraph::zone(Self::graph(this)) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StateValuesAccess {
    pub node: *mut Node,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TypedNode {
    pub node: *mut Node,
    pub type_: MachineType,
}

impl TypedNode {
    #[inline]
    pub unsafe fn new(node: *mut Node, type_: MachineType) -> Self { Self { node, type_ } }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StateValuesAccessIterator {
    pub stack: [InputIterator; StateValuesAccessIterator::MAX_INLINE_DEPTH as usize],
    pub current_depth: i32,
}

impl StateValuesAccessIterator {
    #[inline]
    pub unsafe fn done(this: *const Self) -> bool { (*this).current_depth < 0 }

    #[inline]
    pub unsafe fn construct(this: *mut Self) { (*this).current_depth = -1; }

    pub const MAX_INLINE_DEPTH: i32 = 8;
}

impl StateValuesAccess {
    #[inline]
    pub unsafe fn new(node: *mut Node) -> Self {
        let this = Self { node };
        // We must not iterate parameters if they have been dead code eliminated.
        let _cmp = cmp_ne_impl_ir_opcode_value(Node::opcode(node), IrOpcodeValue::DeadValue);
        rt::check!(_cmp, v8_fatal, c"node->opcode() != IrOpcode::kDeadValue");
        this
    }

    #[inline]
    pub unsafe fn begin(self) -> StateValuesAccessIterator {
        rt::local!(v = StateValuesAccessIterator::construct_with_node(self.node));
        *v
    }

    #[inline]
    pub unsafe fn begin_without_receiver(self) -> StateValuesAccessIterator {
        // Skip the receiver.
        *StateValuesAccessIterator::inc(&mut self.begin())
    }

    #[inline]
    pub unsafe fn begin_without_receiver_and_skip(this: *mut Self, mut n_skips: i32) -> StateValuesAccessIterator {
        let mut it = (*this).begin_without_receiver();
        while n_skips > 0 && !StateValuesAccessIterator::done(&raw const it) {
            StateValuesAccessIterator::inc(&raw mut it);
            n_skips -= 1;
        }
        it
    }

    #[inline]
    pub unsafe fn end(self) -> StateValuesAccessIterator {
        rt::local!(v = StateValuesAccessIterator::construct());
        *v
    }
}

impl StateValuesCache {
    pub unsafe fn construct(this: *mut Self, js_graph: *mut JSGraph) {
        (*this).js_graph = js_graph;
        CustomMatcherTemplateHashMapImplZoneAllocationPolicy::construct(
            &raw mut (*this).hash_map,
            Some(Self::are_keys_equal),
            DEFAULT_HASH_MAP_CAPACITY,
            ZoneAllocationPolicy::with_zone(Self::zone(this)),
        );
        (*this).working_space = ZoneVector::new(Self::zone(this));
        (*this).empty_state_values = ptr::null_mut();
    }

    pub unsafe fn are_keys_equal(key1: *mut rt::c_void, key2: *mut rt::c_void) -> bool {
        let node_key1 = key1 as *mut NodeKey;
        let node_key2 = key2 as *mut NodeKey;
        if (*node_key1).node.is_null() {
            if (*node_key2).node.is_null() {
                Self::are_value_keys_equal(key1 as *mut StateValuesKey, key2 as *mut StateValuesKey)
            } else {
                Self::is_keys_equal_to_node(key1 as *mut StateValuesKey, (*node_key2).node)
            }
        } else if (*node_key2).node.is_null() {
            // If the nodes are already processed, they must be the same.
            Self::is_keys_equal_to_node(key2 as *mut StateValuesKey, (*node_key1).node)
        } else {
            (*node_key1).node == (*node_key2).node
        }
    }

    pub unsafe fn is_keys_equal_to_node(key: *mut StateValuesKey, node: *mut Node) -> bool {
        if (*key).count != Node::input_count(node) as usize {
            return false;
        }
        rt::dcheck!(matches!(Node::opcode(node), IrOpcodeValue::StateValues));
        let node_mask = sparse_input_mask_of(Node::op(node));
        if ne_sparse_input_mask(&raw const node_mask, &raw const (*key).mask) {
            return false;
        }
        // Comparing real inputs rather than sparse inputs, since we already know the
        // sparse input masks are the same.
        for i in 0..(*key).count {
            if *(*key).values.add(i) != Node::input_at(node, i as i32) {
                return false;
            }
        }
        true
    }

    pub unsafe fn are_value_keys_equal(key1: *mut StateValuesKey, key2: *mut StateValuesKey) -> bool {
        if (*key1).count != (*key2).count {
            return false;
        }
        if ne_sparse_input_mask(&raw const (*key1).mask, &raw const (*key2).mask) {
            return false;
        }
        for i in 0..(*key1).count {
            if *(*key1).values.add(i) != *(*key2).values.add(i) {
                return false;
            }
        }
        true
    }

    pub unsafe fn get_empty_state_values(this: *mut Self) -> *mut Node {
        if (*this).empty_state_values.is_null() {
            (*this).empty_state_values = TFGraph::new_node_2(
                Self::graph(this),
                CommonOperatorBuilder::state_values(Self::common(this), 0, SparseInputMask::dense()),
            );
        }
        (*this).empty_state_values
    }

    pub unsafe fn get_working_space(this: *mut Self, level_: usize) -> *mut array<*mut Node, 8> {
        if ZoneVector::size(&raw const (*this).working_space) <= level_ {
            ZoneVector::resize_usize_2(&raw mut (*this).working_space, level_.wrapping_add(1));
        }
        ZoneVector::index_mut(&raw mut (*this).working_space, level_)
    }
}

pub unsafe fn state_values_hash_key(nodes: *mut *mut Node, count: usize) -> i32 {
    let mut hash = count;
    for i in 0..count {
        hash = hash
            .wrapping_mul(23)
            .wrapping_add(if (*nodes.add(i)).is_null() { 0u32 } else { Node::id(*nodes.add(i)) } as usize);
    }
    (hash & 0x7FFFFFFF) as i32
}

impl StateValuesCache {
    pub unsafe fn get_values_node_from_cache(
        this: *mut Self,
        nodes: *mut *mut Node,
        count: usize,
        mask: SparseInputMask,
    ) -> *mut Node {
        let mut key = StateValuesKey::new(count, mask, nodes);
        let hash = state_values_hash_key(nodes, count);
        let lookup = TemplateHashMapImplVoidHashEqualityThenKeyMatcherZoneAllocationPolicy::lookup_or_insert(
            &raw mut (*this).hash_map.base,
            &(&raw mut key as *mut rt::c_void),
            hash as u32,
        );
        rt::dcheck!(!lookup.is_null());
        let node: *mut Node;
        if (*lookup).value.is_null() {
            let node_count = count as i32;
            node = TFGraph::new_node_with_input_count(
                Self::graph(this),
                CommonOperatorBuilder::state_values(Self::common(this), node_count, mask),
                node_count,
                nodes,
                false,
            );
            let new_key = Zone::make(Self::zone(this), NodeKey::new(node));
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
    pub unsafe fn fill_buffer_with_values(
        this: *mut Self,
        node_buffer: *mut array<*mut Node, 8>,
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
            && *node_count < Self::MAX_INPUT_COUNT
            && virtual_node_count < SparseInputMask::MAX_SPARSE_INPUTS as usize
        {
            rt::dcheck!(*values_idx <= 2147483647);
            if liveness.is_null() || BytecodeLivenessState::register_is_live(liveness, *values_idx as i32) {
                input_mask |= (1i32 << virtual_node_count) as u32;
                *array::index_mut(node_buffer, {
                    let v = *node_count;
                    *node_count = v.wrapping_add(1);
                    v
                }) = *values.add(*values_idx);
            }
            virtual_node_count += 1;
            *values_idx = (*values_idx).wrapping_add(1);
        }
        rt::dcheck!(Self::MAX_INPUT_COUNT >= *node_count);
        rt::dcheck!(SparseInputMask::MAX_SPARSE_INPUTS as usize >= virtual_node_count);
        // Add the end marker at the end of the mask.
        input_mask |= SparseInputMask::END_MARKER.wrapping_shl(virtual_node_count as u32);
        input_mask
    }

    pub unsafe fn build_tree(
        this: *mut Self,
        values_idx: *mut usize,
        values: *mut *mut Node,
        count: usize,
        liveness: *const BytecodeLivenessState,
        level_: usize,
    ) -> *mut Node {
        let node_buffer = Self::get_working_space(this, level_);
        let mut node_count: usize = 0;
        let mut input_mask = SparseInputMask::DENSE_BIT_MASK;
        if level_ == 0 {
            input_mask = Self::fill_buffer_with_values(
                this,
                node_buffer,
                &raw mut node_count,
                values_idx,
                values,
                count,
                liveness,
            );
            // Make sure we returned a sparse input mask.
            rt::dcheck!(input_mask != SparseInputMask::DENSE_BIT_MASK);
        } else {
            while *values_idx < count && node_count < Self::MAX_INPUT_COUNT {
                if count.wrapping_sub(*values_idx) < Self::MAX_INPUT_COUNT.wrapping_sub(node_count) {
                    // If we have fewer values remaining than inputs remaining, dump the
                    // remaining values into this node.
                    // TODO(leszeks): We could optimise this further by only counting
                    // remaining live nodes.

                    let previous_input_count = node_count;
                    input_mask = Self::fill_buffer_with_values(
                        this,
                        node_buffer,
                        &raw mut node_count,
                        values_idx,
                        values,
                        count,
                        liveness,
                    );
                    // Make sure we have exhausted our values.
                    rt::dcheck!(*values_idx == count);
                    // Make sure we returned a sparse input mask.
                    rt::dcheck!(input_mask != SparseInputMask::DENSE_BIT_MASK);
                    // Make sure we haven't touched inputs below previous_input_count in the
                    // mask.
                    rt::dcheck!(
                        (input_mask & 1i32.wrapping_shl(previous_input_count as u32).wrapping_sub(1) as u32) == 0
                    );
                    // Mark all previous inputs as live.
                    input_mask |= 1i32.wrapping_shl(previous_input_count as u32).wrapping_sub(1) as u32;
                    break;
                } else {
                    // Otherwise, add the values to a subtree and add that as an input.
                    let subtree = Self::build_tree(this, values_idx, values, count, liveness, level_ - 1);
                    let v = node_count;
                    node_count = v.wrapping_add(1);
                    *array::index_mut(node_buffer, v) = subtree;
                    // Don't touch the bitmask, so that it stays dense.
                }
            }
        }
        if node_count == 1 && input_mask == SparseInputMask::DENSE_BIT_MASK {
            // Elide the StateValue node if there is only one, dense input. This will
            // only happen if we built a single subtree (as nodes with values are always
            // sparse), and so we can replace ourselves with it.
            // DCHECK_EQ((*node_buffer)[0]->opcode(), IrOpcode::StateValues);
            *array::index_mut(node_buffer, 0)
        } else {
            Self::get_values_node_from_cache(
                this,
                array::data_mut(node_buffer),
                node_count,
                SparseInputMask::new(input_mask),
            )
        }
    }

    pub unsafe fn get_node_for_values(
        this: *mut Self,
        values: *mut *mut Node,
        count: usize,
        liveness: *const BytecodeLivenessState,
    ) -> *mut Node {
        if count == 0 {
            return Self::get_empty_state_values(this);
        }
        // This is a worst-case tree height estimate, assuming that all values are
        // live. We could get a better estimate by counting zeroes in the liveness
        // vector, but there's no point -- any excess height in the tree will be
        // collapsed by the single-input elision at the end of build_tree.
        let mut height: usize = 0;
        let mut max_inputs = Self::MAX_INPUT_COUNT;
        while count > max_inputs {
            height = height.wrapping_add(1);
            max_inputs = max_inputs.wrapping_mul(Self::MAX_INPUT_COUNT);
        }
        let mut values_idx: usize = 0;
        let tree = Self::build_tree(this, &raw mut values_idx, values, count, liveness, height);
        // The values should be exhausted by the end of build_tree.
        rt::dcheck!(values_idx == count);
        // The 'tree' must be rooted with a state value node.
        rt::dcheck!(matches!(Node::opcode(tree), IrOpcodeValue::StateValues));
        tree
    }
}

impl StateValuesAccessIterator {
    pub unsafe fn construct_with_node(this: *mut Self, node: *mut Node) {
        (*this).current_depth = 0;
        *(&raw mut (*this).stack as *mut InputIterator).offset((*this).current_depth as isize) =
            SparseInputMask::iterate_over_inputs(&mut sparse_input_mask_of(Node::op(node)), node);
        Self::ensure_valid(this);
    }

    // DCHECK_LE(0, current_depth);
    // DCHECK_GT(MAX_INLINE_DEPTH, current_depth);
    pub unsafe fn top(this: *mut Self) -> *mut InputIterator {
        (&raw mut (*this).stack as *mut InputIterator).offset((*this).current_depth as isize)
    }

    pub unsafe fn push(this: *mut Self, node: *mut Node) {
        (*this).current_depth = (*this).current_depth.wrapping_add(1);
        let _cmp = cmp_gt_impl(Self::MAX_INLINE_DEPTH, (*this).current_depth);
        rt::check!(_cmp, v8_fatal, c"kMaxInlineDepth > current_depth_");
        *(&raw mut (*this).stack as *mut InputIterator).offset((*this).current_depth as isize) =
            SparseInputMask::iterate_over_inputs(&mut sparse_input_mask_of(Node::op(node)), node);
    }

    pub unsafe fn pop(this: *mut Self) {
        rt::dcheck!(0 <= (*this).current_depth);
        (*this).current_depth = (*this).current_depth.wrapping_sub(1);
    }

    pub unsafe fn advance(this: *mut Self) {
        InputIterator::advance(Self::top(this));
        Self::ensure_valid(this);
    }

    /// Returns the number of empty nodes that were skipped over.
    pub unsafe fn advance_till_not_empty(this: *mut Self) -> usize {
        let mut count: usize = 0;
        while !Self::done(this) && InputIterator::is_empty(Self::top(this)) {
            count = count.wrapping_add(InputIterator::advance_to_next_real_or_end(Self::top(this)));
            Self::ensure_valid(this);
        }
        count
    }

    pub unsafe fn ensure_valid(this: *mut Self) {
        loop {
            let top = Self::top(this);
            if InputIterator::is_empty(top) {
                // We are on a valid (albeit optimized out) node.
                return;
            }
            if InputIterator::is_end(top) {
                // We have hit the end of this iterator. Pop the stack and move to the
                // next sibling iterator.
                Self::pop(this);
                if Self::done(this) {
                    // Stack is exhausted, we have reached the end.
                    return;
                }
                InputIterator::advance(Self::top(this));
                continue;
            }
            // At this point the value is known to be live and within our input nodes.
            let value_node = InputIterator::get_real(top);
            if matches!(Node::opcode(value_node), IrOpcodeValue::StateValues)
                || matches!(Node::opcode(value_node), IrOpcodeValue::TypedStateValues)
            {
                // Nested state, we need to push to the stack.
                Self::push(this, value_node);
                continue;
            }
            // We are on a valid node, we can stop the iteration.
            return;
        }
    }

    // DCHECK(!done());
    pub unsafe fn node(this: *mut Self) -> *mut Node { InputIterator::get(Self::top(this), ptr::null_mut()) }

    pub unsafe fn type_(this: *mut Self) -> MachineType {
        let parent = InputIterator::parent(Self::top(this));
        rt::dcheck!(!InputIterator::is_empty(Self::top(this)));
        if matches!(Node::opcode(parent), IrOpcodeValue::StateValues) {
            MachineType::AnyTagged()
        } else {
            rt::dcheck!(matches!(Node::opcode(parent), IrOpcodeValue::TypedStateValues));
            let types = machine_types_of(Node::op(parent));
            *ZoneVector::index(types, InputIterator::real_index(Self::top(this)) as usize)
        }
    }

    pub unsafe fn ne(this: *const Self, other: *const Self) -> bool {
        // We only allow comparison with end().
        check!(Self::done(other), c"other.done()");
        !Self::done(this)
    }

    pub unsafe fn inc(this: *mut Self) -> *mut Self {
        rt::dcheck!(!Self::done(this));
        Self::advance(this);
        this
    }

    pub unsafe fn deref(this: *mut Self) -> TypedNode { TypedNode::new(Self::node(this), Self::type_(this)) }
}

impl StateValuesAccess {
    pub unsafe fn size(this: *const Self) -> usize {
        let mut count: usize = 0;
        let mut mask = sparse_input_mask_of(Node::op((*this).node));
        let mut iterator = SparseInputMask::iterate_over_inputs(&raw mut mask, (*this).node);
        while !InputIterator::is_end(&raw const iterator) {
            if InputIterator::is_empty(&raw const iterator) {
                count = count.wrapping_add(1);
            } else {
                let value = InputIterator::get_real(&raw const iterator);
                if matches!(Node::opcode(value), IrOpcodeValue::StateValues)
                    || matches!(Node::opcode(value), IrOpcodeValue::TypedStateValues)
                {
                    count = count.wrapping_add(Self::size(&Self::new(value)));
                } else {
                    count = count.wrapping_add(1);
                }
            }
            InputIterator::advance(&raw mut iterator);
        }
        count
    }
}
