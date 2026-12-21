// Copyright 2015 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/state-values-utils.cc, src/compiler/state-values-utils.h

use crate::lib::array::array;
use crate::src::base::hashmap::{
    CustomMatcherTemplateHashMapImplZoneAllocationPolicy, DEFAULT_HASH_MAP_CAPACITY,
    TemplateHashMapImplVoidHashEqualityThenKeyMatcherZoneAllocationPolicy,
};
use crate::src::base::logging::{check, v8_fatal};
use crate::src::codegen::machine_type::MachineType;
use crate::src::compiler::bytecode_liveness_map::BytecodeLivenessState;
use crate::src::compiler::common_operator::{
    CommonOperatorBuilder, InputIterator, SparseInputMask, machine_types_of, ne_sparse_input_mask, sparse_input_mask_of,
};
use crate::src::compiler::js_graph::JSGraph;
use crate::src::compiler::node::Node;
use crate::src::compiler::opcodes::IrOpcodeValue;
use crate::src::compiler::turbofan_graph::TFGraph;
use crate::src::zone::zone::{Zone, ZoneAllocationPolicy};
use crate::src::zone::zone_containers::ZoneVector;
use rt::{Place as _, Ptr, Text as _};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StateValuesCache {
    pub js_graph: Ptr<JSGraph>,
    pub hash_map: CustomMatcherTemplateHashMapImplZoneAllocationPolicy,
    /// One working space per level.
    pub working_space: ZoneVector<array<Ptr<Node>, 8>>,
    pub empty_state_values: Ptr<Node>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NodeKey {
    pub node: Ptr<Node>,
}

impl NodeKey {
    #[inline]
    pub unsafe fn new(node: Ptr<Node>) -> Self { Self { node } }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StateValuesKey {
    pub base: NodeKey,
    /// ValueArray - array of nodes ({node} has to be nullptr).
    pub count: usize,
    pub mask: SparseInputMask,
    pub values: Ptr<Ptr<Node>>,
}

rt::derives!(StateValuesKey, base: NodeKey);

impl StateValuesKey {
    #[inline]
    pub unsafe fn new(count: usize, mask: SparseInputMask, values: Ptr<Ptr<Node>>) -> Self {
        Self { base: NodeKey::new(Ptr::null()), count, mask, values }
    }
}

impl StateValuesCache {
    pub const MAX_INPUT_COUNT: usize = 8;

    pub unsafe fn are_keys_equal_plain(p0: *mut rt::c_void, p1: *mut rt::c_void) -> bool {
        Self::are_keys_equal(Ptr::new(p0), Ptr::new(p1))
    }

    #[inline]
    pub unsafe fn graph(&self) -> Ptr<TFGraph> { self.js_graph.graph() }

    #[inline]
    pub unsafe fn common(&self) -> Ptr<CommonOperatorBuilder> { self.js_graph.common() }

    #[inline]
    pub unsafe fn zone(&self) -> Ptr<Zone> { self.graph().zone() }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StateValuesAccess {
    pub node: Ptr<Node>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TypedNode {
    pub node: Ptr<Node>,
    pub type_: MachineType,
}

impl TypedNode {
    #[inline]
    pub unsafe fn new(node: Ptr<Node>, type_: MachineType) -> Self { Self { node, type_ } }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StateValuesAccessIterator {
    pub stack: [InputIterator; StateValuesAccessIterator::MAX_INLINE_DEPTH as usize],
    pub current_depth: i32,
}

impl StateValuesAccessIterator {
    #[inline]
    pub unsafe fn done(&self) -> bool { self.current_depth < 0 }

    #[inline]
    pub unsafe fn construct(&self) { self.m().current_depth = -1; }

    pub const MAX_INLINE_DEPTH: i32 = 8;
}

impl StateValuesAccess {
    #[inline]
    pub unsafe fn new(node: Ptr<Node>) -> Self {
        let this = Self { node };
        // We must not iterate parameters if they have been dead code eliminated.
        let _cmp = !matches!(node.opcode(), IrOpcodeValue::DeadValue);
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
        *Ptr::to(&mut self.begin()).inc()
    }

    #[inline]
    pub unsafe fn begin_without_receiver_and_skip(&self, mut n_skips: i32) -> StateValuesAccessIterator {
        let it = self.begin_without_receiver();
        while n_skips > 0 && !it.done() {
            it.inc();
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
    pub unsafe fn construct(&self, js_graph: Ptr<JSGraph>) {
        self.m().js_graph = js_graph;
        self.hash_map.construct(
            Some(Self::are_keys_equal_plain),
            DEFAULT_HASH_MAP_CAPACITY,
            ZoneAllocationPolicy::with_zone(self.zone()),
        );
        self.m().working_space = ZoneVector::<array<Ptr<Node>, 8>>::new(self.zone());
        self.m().empty_state_values = Ptr::null();
    }

    pub unsafe fn are_keys_equal(key1: Ptr<rt::c_void>, key2: Ptr<rt::c_void>) -> bool {
        let node_key1 = key1.cast::<NodeKey>();
        let node_key2 = key2.cast::<NodeKey>();
        if node_key1.node.is_null() {
            if node_key2.node.is_null() {
                Self::are_value_keys_equal(key1.cast(), key2.cast())
            } else {
                Self::is_keys_equal_to_node(key1.cast(), node_key2.node)
            }
        } else if node_key2.node.is_null() {
            // If the nodes are already processed, they must be the same.
            Self::is_keys_equal_to_node(key2.cast(), node_key1.node)
        } else {
            node_key1.node == node_key2.node
        }
    }

    pub unsafe fn is_keys_equal_to_node(key: Ptr<StateValuesKey>, node: Ptr<Node>) -> bool {
        if key.count != node.input_count() as usize {
            return false;
        }
        rt::dcheck!(matches!(node.opcode(), IrOpcodeValue::StateValues));
        let node_mask = sparse_input_mask_of(node.op());
        if ne_sparse_input_mask(node_mask.p(), key.mask.p()) {
            return false;
        }
        // Comparing real inputs rather than sparse inputs, since we already know the
        // sparse input masks are the same.
        for i in 0..key.count {
            if *key.values.add(i) != node.input_at(i as i32) {
                return false;
            }
        }
        true
    }

    pub unsafe fn are_value_keys_equal(key1: Ptr<StateValuesKey>, key2: Ptr<StateValuesKey>) -> bool {
        if key1.count != key2.count {
            return false;
        }
        if ne_sparse_input_mask(key1.mask.p(), key2.mask.p()) {
            return false;
        }
        for i in 0..key1.count {
            if *key1.values.add(i) != *key2.values.add(i) {
                return false;
            }
        }
        true
    }

    pub unsafe fn get_empty_state_values(&self) -> Ptr<Node> {
        if self.empty_state_values.is_null() {
            self.m().empty_state_values =
                self.graph().new_node_2(self.common().state_values(0, SparseInputMask::dense()));
        }
        self.empty_state_values
    }

    pub unsafe fn get_working_space(&self, level_: usize) -> Ptr<array<Ptr<Node>, 8>> {
        if self.working_space.size() <= level_ {
            self.working_space.resize_usize_2(level_.wrapping_add(1));
        }
        self.working_space.index_mut(level_)
    }
}

pub unsafe fn state_values_hash_key(nodes: Ptr<Ptr<Node>>, count: usize) -> i32 {
    let mut hash = count;
    for i in 0..count {
        hash = hash
            .wrapping_mul(23)
            .wrapping_add(if (*nodes.add(i)).is_null() { 0u32 } else { (*nodes.add(i)).id() } as usize);
    }
    (hash & 0x7FFFFFFF) as i32
}

impl StateValuesCache {
    pub unsafe fn get_values_node_from_cache(
        &self,
        nodes: Ptr<Ptr<Node>>,
        count: usize,
        mask: SparseInputMask,
    ) -> Ptr<Node> {
        let mut key = StateValuesKey::new(count, mask, nodes);
        let hash = state_values_hash_key(nodes, count);
        let lookup = TemplateHashMapImplVoidHashEqualityThenKeyMatcherZoneAllocationPolicy::lookup_or_insert(
            &self.hash_map,
            Ptr::to(&mut key.p().cast()),
            hash as u32,
        );
        rt::dcheck!(!lookup.is_null());
        let node: Ptr<Node>;
        if lookup.value.is_null() {
            let node_count = count as i32;
            node = self.graph().new_node_with_input_count(
                self.common().state_values(node_count, mask),
                node_count,
                nodes,
                false,
            );
            let new_key = self.zone().make(NodeKey::new(node));
            lookup.m().key = new_key.cast();
            lookup.m().value = node.cast();
        } else {
            node = lookup.value.cast();
        }
        node
    }

    /// Fills {node_buffer}, starting from {node_count}, with {values}, starting
    /// at {values_idx}, sparsely encoding according to {liveness}. {node_count} is
    /// updated with the new number of inputs in {node_buffer}, and a bitmask of
    /// the sparse encoding is returned.
    pub unsafe fn fill_buffer_with_values(
        &self,
        node_buffer: Ptr<array<Ptr<Node>, 8>>,
        node_count: Ptr<usize>,
        values_idx: Ptr<usize>,
        values: Ptr<Ptr<Node>>,
        count: usize,
        liveness: Ptr<BytecodeLivenessState>,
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
            if liveness.is_null() || liveness.register_is_live(*values_idx as i32) {
                input_mask |= (1i32 << virtual_node_count) as u32;
                *node_buffer
                    .index_mut({
                        let v = *node_count;
                        *node_count.m() = v.wrapping_add(1);
                        v
                    })
                    .m() = *values.add(*values_idx);
            }
            virtual_node_count += 1;
            *values_idx.m() = (*values_idx).wrapping_add(1);
        }
        rt::dcheck!(Self::MAX_INPUT_COUNT >= *node_count);
        rt::dcheck!(SparseInputMask::MAX_SPARSE_INPUTS as usize >= virtual_node_count);
        // Add the end marker at the end of the mask.
        input_mask |= SparseInputMask::END_MARKER.wrapping_shl(virtual_node_count as u32);
        input_mask
    }

    pub unsafe fn build_tree(
        &self,
        values_idx: Ptr<usize>,
        values: Ptr<Ptr<Node>>,
        count: usize,
        liveness: Ptr<BytecodeLivenessState>,
        level_: usize,
    ) -> Ptr<Node> {
        let node_buffer = self.get_working_space(level_);
        let mut node_count: usize = 0;
        let mut input_mask = SparseInputMask::DENSE_BIT_MASK;
        if level_ == 0 {
            input_mask = self.fill_buffer_with_values(node_buffer, node_count.p(), values_idx, values, count, liveness);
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
                    input_mask =
                        self.fill_buffer_with_values(node_buffer, node_count.p(), values_idx, values, count, liveness);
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
                    let subtree = self.build_tree(values_idx, values, count, liveness, level_ - 1);
                    *node_buffer
                        .index_mut({
                            let v = node_count;
                            node_count = v.wrapping_add(1);
                            v
                        })
                        .m() = subtree;
                    // Don't touch the bitmask, so that it stays dense.
                }
            }
        }
        if node_count == 1 && input_mask == SparseInputMask::DENSE_BIT_MASK {
            // Elide the StateValue node if there is only one, dense input. This will
            // only happen if we built a single subtree (as nodes with values are always
            // sparse), and so we can replace ourselves with it.
            // DCHECK_EQ((*node_buffer)[0]->opcode(), IrOpcode::StateValues);
            *node_buffer.index_mut(0)
        } else {
            self.get_values_node_from_cache(node_buffer.data_mut(), node_count, SparseInputMask::new(input_mask))
        }
    }

    pub unsafe fn get_node_for_values(
        &self,
        values: Ptr<Ptr<Node>>,
        count: usize,
        liveness: Ptr<BytecodeLivenessState>,
    ) -> Ptr<Node> {
        if count == 0 {
            return self.get_empty_state_values();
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
        let tree = self.build_tree(values_idx.p(), values, count, liveness, height);
        // The values should be exhausted by the end of build_tree.
        rt::dcheck!(values_idx == count);
        // The 'tree' must be rooted with a state value node.
        rt::dcheck!(matches!(tree.opcode(), IrOpcodeValue::StateValues));
        tree
    }
}

impl StateValuesAccessIterator {
    pub unsafe fn construct_with_node(&self, node: Ptr<Node>) {
        self.m().current_depth = 0;
        *self.stack.p().cast::<InputIterator>().offset(self.current_depth as isize).m() =
            Ptr::to(&mut sparse_input_mask_of(node.op())).iterate_over_inputs(node);
        self.ensure_valid();
    }

    // DCHECK_LE(0, current_depth);
    // DCHECK_GT(MAX_INLINE_DEPTH, current_depth);
    pub unsafe fn top(&self) -> Ptr<InputIterator> {
        self.stack.p().cast::<InputIterator>().offset(self.current_depth as isize)
    }

    pub unsafe fn push(&self, node: Ptr<Node>) {
        self.m().current_depth = self.current_depth.wrapping_add(1);
        let _cmp = Self::MAX_INLINE_DEPTH > self.current_depth;
        rt::check!(_cmp, v8_fatal, c"kMaxInlineDepth > current_depth_");
        *self.stack.p().cast::<InputIterator>().offset(self.current_depth as isize).m() =
            Ptr::to(&mut sparse_input_mask_of(node.op())).iterate_over_inputs(node);
    }

    pub unsafe fn pop(&self) {
        rt::dcheck!(0 <= self.current_depth);
        self.m().current_depth = self.current_depth.wrapping_sub(1);
    }

    pub unsafe fn advance(&self) {
        self.top().advance();
        self.ensure_valid();
    }

    /// Returns the number of empty nodes that were skipped over.
    pub unsafe fn advance_till_not_empty(&self) -> usize {
        let mut count: usize = 0;
        while !self.done() && self.top().is_empty() {
            count = count.wrapping_add(self.top().advance_to_next_real_or_end());
            self.ensure_valid();
        }
        count
    }

    pub unsafe fn ensure_valid(&self) {
        loop {
            let top = self.top();
            if top.is_empty() {
                // We are on a valid (albeit optimized out) node.
                return;
            }
            if top.is_end() {
                // We have hit the end of this iterator. Pop the stack and move to the
                // next sibling iterator.
                self.pop();
                if self.done() {
                    // Stack is exhausted, we have reached the end.
                    return;
                }
                self.top().advance();
                continue;
            }
            // At this point the value is known to be live and within our input nodes.
            let value_node = top.get_real();
            if matches!(value_node.opcode(), IrOpcodeValue::StateValues)
                || matches!(value_node.opcode(), IrOpcodeValue::TypedStateValues)
            {
                // Nested state, we need to push to the stack.
                self.push(value_node);
                continue;
            }
            // We are on a valid node, we can stop the iteration.
            return;
        }
    }

    // DCHECK(!done());
    pub unsafe fn node(&self) -> Ptr<Node> { self.top().get(Ptr::null()) }

    pub unsafe fn type_(&self) -> MachineType {
        let parent = self.top().parent();
        rt::dcheck!(!self.top().is_empty());
        if matches!(parent.opcode(), IrOpcodeValue::StateValues) {
            MachineType::AnyTagged()
        } else {
            rt::dcheck!(matches!(parent.opcode(), IrOpcodeValue::TypedStateValues));
            let types = machine_types_of(parent.op());
            *types.index(self.top().real_index() as usize)
        }
    }

    pub unsafe fn ne(&self, other: Ptr<Self>) -> bool {
        // We only allow comparison with end().
        check!(other.done(), c"other.done()");
        !self.done()
    }

    pub unsafe fn inc(&self) -> Ptr<Self> {
        rt::dcheck!(!self.done());
        self.advance();
        self.p()
    }

    pub unsafe fn deref(&self) -> TypedNode { TypedNode::new(self.node(), self.type_()) }
}

impl StateValuesAccess {
    pub unsafe fn size(&self) -> usize {
        let mut count: usize = 0;
        let mask = sparse_input_mask_of(self.node.op());
        let iterator = mask.iterate_over_inputs(self.node);
        while !iterator.is_end() {
            if iterator.is_empty() {
                count = count.wrapping_add(1);
            } else {
                let value = iterator.get_real();
                if matches!(value.opcode(), IrOpcodeValue::StateValues)
                    || matches!(value.opcode(), IrOpcodeValue::TypedStateValues)
                {
                    count = count.wrapping_add(Self::new(value).size());
                } else {
                    count = count.wrapping_add(1);
                }
            }
            iterator.advance();
        }
        count
    }
}
