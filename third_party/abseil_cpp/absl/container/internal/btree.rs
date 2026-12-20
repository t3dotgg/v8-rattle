// Copyright 2018 The Abseil Authors.
//
// Licensed under the Apache License, Version 2.0 (the "License");
// you may not use this file except in compliance with the License.
// You may obtain a copy of the License at
//
//      https://www.apache.org/licenses/LICENSE-2.0
//
// Unless required by applicable law or agreed to in writing, software
// distributed under the License is distributed on an "AS IS" BASIS,
// WITHOUT WARRANTIES OR CONDITIONS OF ANY KIND, either express or implied.
// See the License for the specific language governing permissions and
// limitations under the License.
//
// From third_party/abseil-cpp/absl/container/internal/btree.h

use crate::lib::iterator;
use crate::lib::absl::base::internal::hardening::hardening_assert;
use crate::lib::functional::less;
use crate::lib::memory::allocator;
use crate::lib::tuple::{tuple, tuple_5};
use crate::lib::type_traits::integral_constant;
use crate::lib::utility::{
    PairU32ConstU8, PairU32MapParamsImplBtreeNodeBtreeIteratorU32MapParamsImpl,
    PairU32MapParamsImplBtreeNodeBtreeIteratorU32MapParamsImplBtreeNode,
    PairU32MapParamsImplBtreeNodeBtreeIteratorU32MapParamsImplBtreeNodeConst, PairUsize, piecewise_construct_t,
};
use crate::src::base::iterator::Dec;
use crate::src::copies::lib::absl::base::internal::hardening::{
    hardening_assert_ge, hardening_assert_lt, hardening_assert_non_null, hardening_assert_non_null_2,
};
use crate::src::copies::third_party::abseil_cpp::absl::container::internal::compressed_tuple::CompressedTupleU32;
use crate::src::sandbox::segmented_table::Inc;
use crate::third_party::abseil_cpp::absl::container::btree_map::map_params_impl;
use crate::third_party::abseil_cpp::absl::container::internal::common_policy_traits::common_policy_traits;
use crate::third_party::abseil_cpp::absl::container::internal::container_memory::{
    AlignedType, MapSlotPolicyU8, MapSlotTypeU8, allocate, deallocate, sanitizer_poison_memory_region,
    sanitizer_poison_object, sanitizer_unpoison_object,
};
use crate::third_party::abseil_cpp::absl::container::internal::layout::{LayoutWithStaticSizes6, LayoutWithStaticSizesU32};

#[inline]
pub unsafe fn btree_generations_enabled() -> bool { false }

/// See below comments for checked_compare.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct checked_compare_base {
    pub _empty: u8,
}

impl checked_compare_base {
    #[inline]
    pub unsafe fn new(c: less<u32>) -> Self { Self { _empty: 0 } }

    #[inline]
    pub unsafe fn comp(this: *const Self) -> *const less<u32> { this as *const less<u32> }
}

/// Inherit from checked_compare_base to support function pointers and also
/// keep empty-base-optimization (EBO) support for classes.
/// Note: we can't use CompressedTuple here because that would interfere
/// with the EBO for `btree::rightmost`. `btree::rightmost` is itself a
/// CompressedTuple and nested `CompressedTuple`s don't support EBO.
/// TODO(b/214288561): use CompressedTuple instead once it supports EBO for
/// nested `CompressedTuple`s.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct checked_compare {
    pub _empty: u8,
}

impl checked_compare {
    /// NOLINT
    #[inline]
    pub unsafe fn new(cmp: less<u32>) -> Self {
        let this = Self { _empty: 0 };
        _ = checked_compare_base::new(cmp);
        this
    }

    #[inline]
    pub unsafe fn call(this: *const Self, lhs: u32, rhs: u32) -> bool {
        // NOTE: if any of these assertions fail, then the comparator does not
        // establish a strict-weak-ordering (see
        // https://en.cppreference.com/w/cpp/named_req/Compare).
        let lhs_comp_rhs = (*checked_compare_base::comp(this as *const checked_compare_base)).call_u32(lhs, rhs);
        lhs_comp_rhs
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct common_params {
    pub _empty: u8,
}

impl common_params {
    /// For the given lookup key type, returns whether we can have multiple
    /// equivalent keys in the btree. If this is a multi-container, then we can.
    /// Otherwise, we can have multiple equivalent keys only if all of the
    /// following conditions are met:
    /// - The comparator is transparent.
    /// - The lookup key type is not the same as key_type.
    /// - The comparator is not a StringBtreeDefault{Less,Greater} comparator
    ///   that we know has the same equivalence classes for all lookup types.
    #[inline]
    pub unsafe fn can_have_multiple_equivalent_keys() -> bool { false }
}

/// An adapter class that converts a lower-bound compare into an upper-bound
/// compare. Note: there is no need to make a version of this adapter specialized
/// for key-compare-to functors because the upper-bound (the first value greater
/// than the input) is never an exact match.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct upper_bound_adapter {
    pub comp: checked_compare,
}

impl upper_bound_adapter {
    #[inline]
    pub unsafe fn new(c: checked_compare) -> Self { Self { comp: c } }

    #[inline]
    pub unsafe fn call(this: *const Self, a: u32, b: u32) -> bool {
        // Returns true when a is not greater than b.
        !checked_compare::call(&raw const (*this).comp, b, a)
    }
}

#[repr(u8)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum MatchKind {
    Eq,
    Ne,
}

/// When we don't use CompareTo, `match` is not present.
/// This ensures that callers can't use it accidentally when it provides no
/// useful information.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct SearchResult<V> {
    pub value: V,
}

pub type SearchResultU32 = SearchResult<btree_iterator<*mut PairU32ConstU8, *mut btree_node>>;

impl SearchResult<usize> {
    #[inline]
    pub unsafe fn new(v: usize) -> Self { Self { value: v } }
}

impl SearchResultU32 {
    #[inline]
    pub unsafe fn new_u32(v: btree_iterator<*mut PairU32ConstU8, *mut btree_node>, p2: MatchKind) -> Self {
        Self { value: v }
    }

    #[inline]
    pub unsafe fn has_match() -> bool { false }
}

impl<V: Copy> SearchResult<V> {
    #[inline]
    pub unsafe fn is_eq() -> bool { false }
}

/// A node in the btree holding. The same node type is used for both internal
/// and leaf nodes in the btree, though the nodes are allocated in such a way
/// that the children array is only valid in internal nodes.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct btree_node {
    pub _empty: u8,
}

impl btree_node {
    pub const NODE_TARGET_SLOTS: usize = 6;

    /// We need a minimum of 3 slots per internal node in order to perform
    /// splitting (1 value for the two nodes involved in the split and 1 value
    /// propagated to the parent as the delimiter for the split). For performance
    /// reasons, we don't allow 3 slots-per-node due to bad worst case occupancy of
    /// 1/3 (for a node, not a b-tree).
    pub const MIN_NODE_SLOTS: usize = 4;

    pub const NODE_SLOTS: usize =
        if Self::NODE_TARGET_SLOTS >= Self::MIN_NODE_SLOTS { Self::NODE_TARGET_SLOTS } else { Self::MIN_NODE_SLOTS };

    /// The node is internal (i.e. is not a leaf node) if and only if `max_count`
    /// has this value.
    pub const INTERNAL_NODE_MAX_COUNT: u8 = 0;

    /// Leaves can have less than NODE_SLOTS values.
    #[inline]
    pub unsafe fn leaf_layout(slot_count: usize) -> LayoutWithStaticSizesU32 {
        LayoutWithStaticSizesU32::with_usize(slot_count, 0)
    }

    #[inline]
    pub unsafe fn internal_layout() -> LayoutWithStaticSizes6 { LayoutWithStaticSizes6::new() }

    #[inline]
    pub unsafe fn leaf_size(slot_count: usize) -> usize { Self::leaf_layout(slot_count).base.alloc_size() }

    #[inline]
    pub unsafe fn internal_size() -> usize { Self::internal_layout().base.alloc_size() }

    /// N is the index of the type in the Layout definition.
    /// ElementType<N> is the Nth type in the Layout definition.
    #[inline]
    pub unsafe fn get_field_0(this: *mut Self) -> *mut *mut Self {
        // We assert that we don't read from values that aren't there.
        Self::internal_layout().base.pointer_0_i8(this as *mut i8)
    }

    #[inline]
    pub unsafe fn get_field_1(this: *mut Self) -> *mut u32 {
        // We assert that we don't read from values that aren't there.
        Self::internal_layout().base.pointer_1_i8(this as *mut i8)
    }

    #[inline]
    pub unsafe fn get_field_2(this: *mut Self) -> *mut u8 {
        // We assert that we don't read from values that aren't there.
        Self::internal_layout().base.pointer_2_i8(this as *mut i8)
    }

    #[inline]
    pub unsafe fn get_field_3(this: *mut Self) -> *mut MapSlotTypeU8 {
        // We assert that we don't read from values that aren't there.
        Self::internal_layout().base.pointer_3_i8(this as *mut i8)
    }

    #[inline]
    pub unsafe fn get_field_4(this: *mut Self) -> *mut *mut Self {
        // We assert that we don't read from values that aren't there.
        Self::internal_layout().base.pointer_4_i8(this as *mut i8)
    }

    #[inline]
    pub unsafe fn get_field_const_0(this: *const Self) -> *const *mut Self {
        Self::internal_layout().base.pointer_0_i8_const(this as *const i8)
    }

    #[inline]
    pub unsafe fn get_field_const_1(this: *const Self) -> *const u32 {
        Self::internal_layout().base.pointer_1_i8_const(this as *const i8)
    }

    #[inline]
    pub unsafe fn get_field_const_2(this: *const Self) -> *const u8 {
        Self::internal_layout().base.pointer_2_i8_const(this as *const i8)
    }

    #[inline]
    pub unsafe fn get_field_const_3(this: *const Self) -> *const MapSlotTypeU8 {
        Self::internal_layout().base.pointer_3_i8_const(this as *const i8)
    }

    #[inline]
    pub unsafe fn get_field_const_4(this: *const Self) -> *const *mut Self {
        Self::internal_layout().base.pointer_4_i8_const(this as *const i8)
    }

    #[inline]
    pub unsafe fn set_parent(this: *mut Self, p: *mut Self) { *Self::get_field_0(this) = p; }

    #[inline]
    pub unsafe fn mutable_finish(this: *mut Self) -> *mut u8 { Self::get_field_2(this).add(2) }

    #[inline]
    pub unsafe fn slot(this: *mut Self, i: usize) -> *mut MapSlotTypeU8 { Self::get_field_3(this).add(i) }

    #[inline]
    pub unsafe fn start_slot(this: *mut Self) -> *mut MapSlotTypeU8 { Self::slot(this, Self::start(this) as usize) }

    #[inline]
    pub unsafe fn finish_slot(this: *mut Self) -> *mut MapSlotTypeU8 { Self::slot(this, Self::finish(this) as usize) }

    #[inline]
    pub unsafe fn slot_const(this: *const Self, i: usize) -> *const MapSlotTypeU8 {
        Self::get_field_const_3(this).add(i)
    }

    #[inline]
    pub unsafe fn set_position(this: *mut Self, v: u8) { *Self::get_field_2(this).add(0) = v; }

    #[inline]
    pub unsafe fn set_start(this: *mut Self, v: u8) { *Self::get_field_2(this).add(1) = v; }

    #[inline]
    pub unsafe fn set_finish(this: *mut Self, v: u8) { *Self::get_field_2(this).add(2) = v; }

    /// This method is only called by the node init methods.
    #[inline]
    pub unsafe fn set_max_count(this: *mut Self, v: u8) { *Self::get_field_2(this).add(3) = v; }

    /// Whether this is a leaf node or not. This value doesn't change after the
    /// node is created.
    #[inline]
    pub unsafe fn is_leaf(this: *const Self) -> bool {
        *Self::get_field_const_2(this).add(3) != Self::INTERNAL_NODE_MAX_COUNT
    }

    /// Whether this is an internal node or not. This value doesn't change after
    /// the node is created.
    #[inline]
    pub unsafe fn is_internal(this: *const Self) -> bool { !Self::is_leaf(this) }

    /// Getter for the position of this node in its parent.
    #[inline]
    pub unsafe fn position(this: *const Self) -> u8 { *Self::get_field_const_2(this).add(0) }

    /// Getter for the offset of the first value in the `values` array.
    #[inline]
    pub unsafe fn start(this: *const Self) -> u8 {
        // TODO(ezb): when floating storage is implemented, return get_field<2>()[1];
        0
    }

    /// Getter for the offset after the last value in the `values` array.
    #[inline]
    pub unsafe fn finish(this: *const Self) -> u8 { *Self::get_field_const_2(this).add(2) }

    /// Getters for the number of values stored in this node.
    #[inline]
    pub unsafe fn count(this: *const Self) -> u8 { Self::finish(this).wrapping_sub(Self::start(this)) }

    #[inline]
    pub unsafe fn max_count(this: *const Self) -> u8 {
        // Internal nodes have max_count==INTERNAL_NODE_MAX_COUNT.
        // Leaf nodes have max_count in [1, NODE_SLOTS].
        let max_count = *Self::get_field_const_2(this).add(3);
        if max_count == Self::INTERNAL_NODE_MAX_COUNT { Self::NODE_SLOTS as u8 } else { max_count }
    }

    /// Getter for the parent of this node.
    /// TODO(ezb): assert that the child of the returned node at position
    /// `node->position()` maps to the current node.
    #[inline]
    pub unsafe fn parent(this: *const Self) -> *mut Self { *Self::get_field_const_0(this) }

    /// Getter for whether the node is the root of the tree. The parent of the
    /// root of the tree is the leftmost node in the tree which is guaranteed to
    /// be a leaf.
    #[inline]
    pub unsafe fn is_root(this: *const Self) -> bool { Self::is_leaf(Self::parent(this)) }

    #[inline]
    pub unsafe fn make_root(this: *mut Self) {
        Self::set_generation(this, Self::generation(Self::parent(this)));
        Self::set_parent(this, Self::parent(Self::parent(this)));
    }

    /// Gets the root node's generation integer, which is the one used by the tree.
    #[inline]
    pub unsafe fn get_root_generation(this: *const Self) -> *mut u32 {
        let mut curr = this;
        while !Self::is_root(curr) {
            curr = Self::parent(curr);
        }
        Self::get_field_const_1(curr).add(0) as *mut u32
    }

    /// Returns the generation for iterator validation.
    #[inline]
    pub unsafe fn generation(this: *const Self) -> u32 {
        if btree_generations_enabled() { *Self::get_root_generation(this) } else { 0 }
    }

    /// Updates generation. Should only be called on a root node or during node
    /// initialization.
    #[inline]
    pub unsafe fn set_generation(this: *mut Self, generation: u32) {
        if btree_generations_enabled() {
            *Self::get_field_1(this).add(0) = generation;
        }
    }

    /// Updates the generation. We do this whenever the node is mutated.
    #[inline]
    pub unsafe fn next_generation(this: *mut Self) {
        if btree_generations_enabled() {
            let p = Self::get_root_generation(this);
            *p = (*p).wrapping_add(1);
        }
    }

    /// Getters for the key/value at position i in the node.
    #[inline]
    pub unsafe fn key(this: *const Self, i: usize) -> *const u32 { map_params_impl::key(Self::slot_const(this, i)) }

    #[inline]
    pub unsafe fn value(this: *mut Self, i: usize) -> *mut PairU32ConstU8 {
        common_policy_traits::<MapSlotPolicyU8>::element::<MapSlotTypeU8, PairU32ConstU8, MapSlotPolicyU8>(Self::slot(
            this, i,
        ))
    }

    #[inline]
    pub unsafe fn value_const(this: *const Self, i: usize) -> *const PairU32ConstU8 {
        common_policy_traits::<MapSlotPolicyU8>::element_u32(Self::slot_const(this, i))
    }

    /// Getters/setter for the child at position i in the node.
    #[inline]
    pub unsafe fn child(this: *const Self, i: u8) -> *mut Self { *Self::get_field_const_4(this).offset(i as isize) }

    #[inline]
    pub unsafe fn start_child(this: *const Self) -> *mut Self { Self::child(this, Self::start(this)) }

    #[inline]
    pub unsafe fn mutable_child(this: *mut Self, i: u8) -> *mut *mut Self { Self::get_field_4(this).offset(i as isize) }

    #[inline]
    pub unsafe fn clear_child(this: *mut Self, i: u8) {
        sanitizer_poison_object::<*mut Self>(Self::mutable_child(this, i));
    }

    #[inline]
    pub unsafe fn set_child_noupdate_position(this: *mut Self, i: u8, c: *mut Self) {
        sanitizer_unpoison_object::<*mut Self>(Self::mutable_child(this, i));
        *Self::mutable_child(this, i) = c;
    }

    #[inline]
    pub unsafe fn set_child(this: *mut Self, i: u8, c: *mut Self) {
        Self::set_child_noupdate_position(this, i, c);
        Self::set_position(c, i);
    }

    #[inline]
    pub unsafe fn init_child(this: *mut Self, i: u8, c: *mut Self) {
        Self::set_child(this, i, c);
        Self::set_parent(c, this);
    }

    /// Returns the position of the first value whose key is not less than k.
    #[inline]
    pub unsafe fn lower_bound(this: *const Self, k: *const u32, comp: *const checked_compare) -> SearchResult<usize> {
        Self::linear_search::<checked_compare>(this, k, comp)
    }

    /// Returns the position of the first value whose key is greater than k.
    #[inline]
    pub unsafe fn upper_bound(this: *const Self, k: *const u32, comp: checked_compare) -> usize {
        let upper_compare = upper_bound_adapter::new(comp);
        Self::linear_search::<upper_bound_adapter>(this, k, &raw const upper_compare).value
    }

    #[inline]
    pub unsafe fn linear_search<Compare: Copy>(
        this: *const Self,
        k: *const u32,
        comp: *const Compare,
    ) -> SearchResult<usize>
    where
        Self: LinearSearchImpl<Compare>,
    {
        <Self as LinearSearchImpl<Compare>>::linear_search_impl(
            this,
            k,
            Self::start(this) as usize,
            Self::finish(this) as usize,
            comp,
            integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData },
        )
    }

    /// Returns the position of the first value whose key is not less than k using
    /// linear search performed using plain compare.
    #[inline]
    pub unsafe fn linear_search_impl_checked_compare(
        this: *const Self,
        k: *const u32,
        mut s: usize,
        e: usize,
        comp: *const checked_compare,
        p5: integral_constant<bool>,
    ) -> SearchResult<usize> {
        while s < e {
            if !checked_compare::call(comp, *Self::key(this, s), *k) {
                break;
            }
            s += 1;
        }
        SearchResult::<usize>::new(s)
    }

    #[inline]
    pub unsafe fn linear_search_impl_checked_compare_upper_bound_adapter(
        this: *const Self,
        k: *const u32,
        mut s: usize,
        e: usize,
        comp: *const upper_bound_adapter,
        p5: integral_constant<bool>,
    ) -> SearchResult<usize> {
        while s < e {
            if !upper_bound_adapter::call(comp, *Self::key(this, s), *k) {
                break;
            }
            s += 1;
        }
        SearchResult::<usize>::new(s)
    }

    /// Node allocation/deletion routines.
    #[inline]
    pub unsafe fn init_leaf(this: *mut Self, position: u8, max_count: u8, parent: *mut Self) {
        Self::set_generation(this, 0);
        Self::set_parent(this, parent);
        Self::set_position(this, position);
        Self::set_start(this, 0);
        Self::set_finish(this, 0);
        Self::set_max_count(this, max_count);
        sanitizer_poison_memory_region(
            Self::start_slot(this) as *const rt::c_void,
            max_count as usize * size_of::<MapSlotTypeU8>(),
        );
    }

    #[inline]
    pub unsafe fn init_internal(this: *mut Self, position: u8, parent: *mut Self) {
        Self::init_leaf(this, position, Self::NODE_SLOTS as u8, parent);
        // Set `max_count` to a sentinel value to indicate that this node is
        // internal.
        Self::set_max_count(this, Self::INTERNAL_NODE_MAX_COUNT);
        sanitizer_poison_memory_region(
            Self::mutable_child(this, Self::start(this)) as *const rt::c_void,
            (Self::NODE_SLOTS + 1) * size_of::<*mut Self>(),
        );
    }

    #[inline]
    pub unsafe fn deallocate(size: usize, node: *mut Self, alloc_: *mut allocator<PairU32ConstU8>) {
        deallocate::<PairU32ConstU8, AlignedType<8>>(alloc_, node as *mut rt::c_void, size);
    }

    #[inline]
    pub unsafe fn value_init_u32_map_params_impl(
        this: *mut Self,
        i: u8,
        alloc_: *mut allocator<PairU32ConstU8>,
        args: *mut *mut MapSlotTypeU8,
    ) {
        Self::next_generation(this);
        sanitizer_unpoison_object::<MapSlotTypeU8>(Self::slot(this, i as usize));
        common_policy_traits::<MapSlotPolicyU8>::construct_u32_pair_allocator_u32(
            alloc_,
            Self::slot(this, i as usize),
            *args,
        );
    }

    #[inline]
    pub unsafe fn value_init_u32_tuple(
        this: *mut Self,
        i: u8,
        alloc_: *mut allocator<PairU32ConstU8>,
        args: *const piecewise_construct_t,
        args_4: *mut tuple<*const u32>,
        args_5: *mut tuple_5,
    ) {
        Self::next_generation(this);
        sanitizer_unpoison_object::<MapSlotTypeU8>(Self::slot(this, i as usize));
        common_policy_traits::<MapSlotPolicyU8>::construct_u32_pair_allocator_piecewise_construct_t(
            alloc_,
            Self::slot(this, i as usize),
            args,
            args_4,
            args_5,
        );
    }

    #[inline]
    pub unsafe fn value_init_u32_move_tuple(
        this: *mut Self,
        i: u8,
        alloc_: *mut allocator<PairU32ConstU8>,
        args: *const piecewise_construct_t,
        args_4: *mut tuple<*mut u32>,
        args_5: *mut tuple_5,
    ) {
        Self::next_generation(this);
        sanitizer_unpoison_object::<MapSlotTypeU8>(Self::slot(this, i as usize));
        common_policy_traits::<MapSlotPolicyU8>::construct_tuple::<
            allocator<PairU32ConstU8>,
            MapSlotTypeU8,
            *const piecewise_construct_t,
            *mut tuple<*mut u32>,
            *mut tuple_5,
            MapSlotPolicyU8,
            *mut u32,
            tuple_5,
        >(alloc_, Self::slot(this, i as usize), args, args_4, args_5);
    }

    #[inline]
    pub unsafe fn value_destroy(this: *mut Self, i: u8, alloc_: *mut allocator<PairU32ConstU8>) {
        Self::next_generation(this);
        common_policy_traits::<MapSlotPolicyU8>::destroy::<allocator<PairU32ConstU8>, MapSlotTypeU8>(
            alloc_,
            Self::slot(this, i as usize),
        );
        sanitizer_poison_object::<MapSlotTypeU8>(Self::slot(this, i as usize));
    }

    #[inline]
    pub unsafe fn value_destroy_n(this: *mut Self, i: u8, n: u8, alloc_: *mut allocator<PairU32ConstU8>) {
        Self::next_generation(this);
        let mut s = Self::slot(this, i as usize);
        let end = Self::slot(this, (i as i32 + n as i32) as usize);
        while s != end {
            common_policy_traits::<MapSlotPolicyU8>::destroy::<allocator<PairU32ConstU8>, MapSlotTypeU8>(alloc_, s);
            s = s.add(1);
        }
    }

    #[inline]
    pub unsafe fn transfer(dest: *mut MapSlotTypeU8, src: *mut MapSlotTypeU8, alloc_: *mut allocator<PairU32ConstU8>) {
        common_policy_traits::<MapSlotPolicyU8>::transfer_u32_map_slot_policy(alloc_, dest, src);
    }

    /// Transfers value from slot `src_i` in `src_node` to slot `dest_i` in `this`.
    #[inline]
    pub unsafe fn transfer_usize(
        this: *mut Self,
        dest_i: usize,
        src_i: usize,
        src_node: *mut Self,
        alloc_: *mut allocator<PairU32ConstU8>,
    ) {
        Self::next_generation(this);
        Self::transfer(Self::slot(this, dest_i), Self::slot(src_node, src_i), alloc_);
    }

    /// Transfers `n` values starting at value `src_i` in `src_node` into the
    /// values starting at value `dest_i` in `this`.
    #[inline]
    pub unsafe fn transfer_n(
        this: *mut Self,
        n: usize,
        dest_i: usize,
        src_i: usize,
        src_node: *mut Self,
        alloc_: *mut allocator<PairU32ConstU8>,
    ) {
        Self::next_generation(this);
        let mut src = Self::slot(src_node, src_i);
        let end = src.add(n);
        let mut dest = Self::slot(this, dest_i);
        while src != end {
            Self::transfer(dest, src, alloc_);
            src = src.add(1);
            dest = dest.add(1);
        }
    }

    /// Same as above, except that we start at the end and work our way to the
    /// beginning.
    #[inline]
    pub unsafe fn transfer_n_backward(
        this: *mut Self,
        n: usize,
        dest_i: usize,
        src_i: usize,
        src_node: *mut Self,
        alloc_: *mut allocator<PairU32ConstU8>,
    ) {
        Self::next_generation(this);
        let mut src = Self::slot(src_node, src_i.wrapping_add(n));
        let end = src.offset((n as isize).wrapping_neg());
        let mut dest = Self::slot(this, dest_i.wrapping_add(n));
        while src != end {
            // If we modified the loop index calculations above to avoid the -1s here,
            // it would result in UB in the computation of `end` (and possibly `src`
            // as well, if n == 0), since slot() is effectively an array index and it
            // is UB to compute the address of any out-of-bounds array element except
            // for one-past-the-end.
            Self::transfer(dest.sub(1), src.sub(1), alloc_);
            src = src.sub(1);
            dest = dest.sub(1);
        }
    }

    /// Emplaces a value at position i, shifting all existing values and
    /// children at positions >= i to the right by 1.
    #[inline]
    pub unsafe fn emplace_value_u32(
        this: *mut Self,
        i: u8,
        alloc_: *mut allocator<PairU32ConstU8>,
        args: *mut *mut MapSlotTypeU8,
    ) {
        // Shift old values to create space for new value and then construct it in
        // place.
        if i < Self::finish(this) {
            Self::transfer_n_backward(
                this,
                (Self::finish(this) as i32 - i as i32) as usize,
                /* dest_i= */ (i as i32 + 1) as usize,
                /* src_i= */ i as usize,
                this,
                alloc_,
            );
        }
        Self::value_init_u32_map_params_impl(this, i, alloc_, args);
        Self::set_finish(this, Self::finish(this).wrapping_add(1));
        if Self::is_internal(this) && Self::finish(this) as i32 > i as i32 + 1 {
            let mut j = Self::finish(this);
            while j as i32 > i as i32 + 1 {
                Self::set_child(this, j, Self::child(this, j.wrapping_sub(1)));
                j -= 1;
            }
            Self::clear_child(this, i.wrapping_add(1));
        }
    }

    #[inline]
    pub unsafe fn emplace_value<T: Copy>(
        this: *mut Self,
        i: u8,
        alloc_: *mut allocator<PairU32ConstU8>,
        args: *const piecewise_construct_t,
        args_4: *mut tuple<T>,
        args_5: *mut tuple_5,
    ) where
        Self: ValueInit<T, tuple<T>>,
    {
        // Shift old values to create space for new value and then construct it in
        // place.
        if i < Self::finish(this) {
            Self::transfer_n_backward(
                this,
                (Self::finish(this) as i32 - i as i32) as usize,
                /* dest_i= */ (i as i32 + 1) as usize,
                /* src_i= */ i as usize,
                this,
                alloc_,
            );
        }
        <Self as ValueInit<T, tuple<T>>>::value_init(this, i, alloc_, args, args_4, args_5);
        Self::set_finish(this, Self::finish(this).wrapping_add(1));
        if Self::is_internal(this) && Self::finish(this) as i32 > i as i32 + 1 {
            let mut j = Self::finish(this);
            while j as i32 > i as i32 + 1 {
                Self::set_child(this, j, Self::child(this, j.wrapping_sub(1)));
                j -= 1;
            }
            Self::clear_child(this, i.wrapping_add(1));
        }
    }

    /// Removes the values at positions [i, i + to_erase), shifting all existing
    /// values and children after that range to the left by to_erase. Clears all
    /// children between [i, i + to_erase).
    #[inline]
    pub unsafe fn remove_values(this: *mut Self, i: u8, to_erase: u8, alloc_: *mut allocator<PairU32ConstU8>) {
        // Transfer values after the removed range into their new places.
        Self::value_destroy_n(this, i, to_erase, alloc_);
        let orig_finish = Self::finish(this);
        let src_i = i.wrapping_add(to_erase);
        Self::transfer_n(this, (orig_finish as i32 - src_i as i32) as usize, i as usize, src_i as usize, this, alloc_);
        if Self::is_internal(this) {
            // Delete all children between begin and end.
            for j in 0..to_erase {
                Self::clear_and_delete(Self::child(this, i.wrapping_add(j).wrapping_add(1)), alloc_);
            }
            // Rotate children after end into new positions.
            let mut j = i.wrapping_add(to_erase).wrapping_add(1);
            while j <= orig_finish {
                Self::set_child(this, j.wrapping_sub(to_erase), Self::child(this, j));
                Self::clear_child(this, j);
                j = j.wrapping_add(1);
            }
        }
        Self::set_finish(this, orig_finish.wrapping_sub(to_erase));
    }

    /// Rebalances a node with its right sibling.
    pub unsafe fn rebalance_right_to_left(
        this: *mut Self,
        to_move: u8,
        right: *mut Self,
        alloc_: *mut allocator<PairU32ConstU8>,
    ) {
        // 1) Move the delimiting value in the parent to the left node.
        Self::transfer_usize(
            this,
            Self::finish(this) as usize,
            Self::position(this) as usize,
            Self::parent(this),
            alloc_,
        );
        // 2) Move the (to_move - 1) values from the right node to the left node.
        Self::transfer_n(
            this,
            (to_move as i32 - 1) as usize,
            (Self::finish(this) as i32 + 1) as usize,
            Self::start(right) as usize,
            right,
            alloc_,
        );
        // 3) Move the new delimiting value to the parent from the right node.
        Self::transfer_usize(
            Self::parent(this),
            Self::position(this) as usize,
            (Self::start(right) as i32 + to_move as i32 - 1) as usize,
            right,
            alloc_,
        );
        // 4) Shift the values in the right node to their correct positions.
        Self::transfer_n(
            right,
            (Self::count(right) as i32 - to_move as i32) as usize,
            Self::start(right) as usize,
            (Self::start(right) as i32 + to_move as i32) as usize,
            right,
            alloc_,
        );
        if Self::is_internal(this) {
            // Move the child pointers from the right to the left node.
            for i in 0..to_move {
                Self::init_child(this, Self::finish(this).wrapping_add(i).wrapping_add(1), Self::child(right, i));
            }
            let mut i = Self::start(right);
            while i as i32 <= Self::finish(right) as i32 - to_move as i32 {
                Self::init_child(right, i, Self::child(right, i.wrapping_add(to_move)));
                Self::clear_child(right, i.wrapping_add(to_move));
                i = i.wrapping_add(1);
            }
        }
        // Fixup `finish` on the left and right nodes.
        Self::set_finish(this, Self::finish(this).wrapping_add(to_move));
        Self::set_finish(right, Self::finish(right).wrapping_sub(to_move));
    }

    pub unsafe fn rebalance_left_to_right(
        this: *mut Self,
        to_move: u8,
        right: *mut Self,
        alloc_: *mut allocator<PairU32ConstU8>,
    ) {
        // Values in the right node are shifted to the right to make room for the
        // new to_move values. Then, the delimiting value in the parent and the
        // other (to_move - 1) values in the left node are moved into the right node.
        // Lastly, a new delimiting value is moved from the left node into the
        // parent, and the remaining empty left node entries are destroyed.

        // 1) Shift existing values in the right node to their correct positions.
        Self::transfer_n_backward(
            right,
            Self::count(right) as usize,
            (Self::start(right) as i32 + to_move as i32) as usize,
            Self::start(right) as usize,
            right,
            alloc_,
        );
        // 2) Move the delimiting value in the parent to the right node.
        Self::transfer_usize(
            right,
            (Self::start(right) as i32 + to_move as i32 - 1) as usize,
            Self::position(this) as usize,
            Self::parent(this),
            alloc_,
        );
        // 3) Move the (to_move - 1) values from the left node to the right node.
        Self::transfer_n(
            right,
            (to_move as i32 - 1) as usize,
            Self::start(right) as usize,
            (Self::finish(this) as i32 - (to_move as i32 - 1)) as usize,
            this,
            alloc_,
        );
        // 4) Move the new delimiting value to the parent from the left node.
        Self::transfer_usize(
            Self::parent(this),
            Self::position(this) as usize,
            (Self::finish(this) as i32 - to_move as i32) as usize,
            this,
            alloc_,
        );
        if Self::is_internal(this) {
            // Move the child pointers from the left to the right node.
            let mut i = Self::finish(right).wrapping_add(1);
            while i > Self::start(right) {
                Self::init_child(right, i.wrapping_sub(1).wrapping_add(to_move), Self::child(right, i.wrapping_sub(1)));
                Self::clear_child(right, i.wrapping_sub(1));
                i -= 1;
            }
            let mut i: u8 = 1;
            while i <= to_move {
                Self::init_child(
                    right,
                    i.wrapping_sub(1),
                    Self::child(this, Self::finish(this).wrapping_sub(to_move).wrapping_add(i)),
                );
                Self::clear_child(this, Self::finish(this).wrapping_sub(to_move).wrapping_add(i));
                i = i.wrapping_add(1);
            }
        }
        // Fixup the counts on the left and right nodes.
        Self::set_finish(this, Self::finish(this).wrapping_sub(to_move));
        Self::set_finish(right, Self::finish(right).wrapping_add(to_move));
    }

    /// Splits a node, moving a portion of the node's values to its right sibling.
    pub unsafe fn split(
        this: *mut Self,
        insert_position: i32,
        dest: *mut Self,
        alloc_: *mut allocator<PairU32ConstU8>,
    ) {
        // We bias the split based on the position being inserted. If we're
        // inserting at the beginning of the left node then bias the split to put
        // more values on the right node. If we're inserting at the end of the
        // right node then bias the split to put more values on the left node.
        if insert_position == Self::start(this) as i32 {
            Self::set_finish(dest, Self::start(dest).wrapping_add(Self::finish(this)).wrapping_sub(1));
        } else if insert_position as usize == Self::NODE_SLOTS {
            Self::set_finish(dest, Self::start(dest));
        } else {
            Self::set_finish(dest, Self::start(dest).wrapping_add((Self::count(this) as i32 / 2) as u8));
        }
        Self::set_finish(this, Self::finish(this).wrapping_sub(Self::count(dest)));
        // Move values from the left sibling to the right sibling.
        Self::transfer_n(
            dest,
            Self::count(dest) as usize,
            Self::start(dest) as usize,
            Self::finish(this) as usize,
            this,
            alloc_,
        );
        // The split key is the largest value in the left sibling.
        let p = Self::mutable_finish(this);
        *p = (*p).wrapping_sub(1);
        Self::emplace_value_u32(Self::parent(this), Self::position(this), alloc_, &mut Self::finish_slot(this));
        Self::value_destroy(this, Self::finish(this), alloc_);
        Self::set_child_noupdate_position(Self::parent(this), Self::position(this).wrapping_add(1), dest);
        if Self::is_internal(this) {
            let mut i = Self::start(dest);
            let mut j = Self::finish(this).wrapping_add(1);
            while i <= Self::finish(dest) {
                Self::init_child(dest, i, Self::child(this, j));
                Self::clear_child(this, j);
                i = i.wrapping_add(1);
                j = j.wrapping_add(1);
            }
        }
    }

    /// Merges a node with its right sibling, moving all of the values and the
    /// delimiting key in the parent node onto itself, and deleting the src node.
    pub unsafe fn merge(this: *mut Self, src: *mut Self, alloc_: *mut allocator<PairU32ConstU8>) {
        // Move the delimiting value to the left node.
        Self::value_init_u32_map_params_impl(
            this,
            Self::finish(this),
            alloc_,
            &mut Self::slot(Self::parent(this), Self::position(this) as usize),
        );
        // Move the values from the right to the left node.
        Self::transfer_n(
            this,
            Self::count(src) as usize,
            (Self::finish(this) as i32 + 1) as usize,
            Self::start(src) as usize,
            src,
            alloc_,
        );
        if Self::is_internal(this) {
            // Move the child pointers from the right to the left node.
            let mut i = Self::start(src);
            let mut j = Self::finish(this).wrapping_add(1);
            while i <= Self::finish(src) {
                Self::init_child(this, j, Self::child(src, i));
                Self::clear_child(src, i);
                i = i.wrapping_add(1);
                j = j.wrapping_add(1);
            }
        }
        // Fixup `finish` on the src and dest nodes.
        Self::set_finish(
            this,
            Self::start(this).wrapping_add(1).wrapping_add(Self::count(this)).wrapping_add(Self::count(src)),
        );
        Self::set_finish(src, Self::start(src));
        // Remove the value on the parent node and delete the src node.
        Self::remove_values(Self::parent(this), Self::position(this), /* to_erase= */ 1, alloc_);
    }

    /// Deletes a node and all of its children.
    pub unsafe fn clear_and_delete(mut node: *mut Self, alloc_: *mut allocator<PairU32ConstU8>) {
        if Self::is_leaf(node) {
            Self::value_destroy_n(node, Self::start(node), Self::count(node), alloc_);
            Self::deallocate(Self::leaf_size(Self::max_count(node) as usize), node, alloc_);
            return;
        }
        if Self::count(node) == 0 {
            Self::deallocate(Self::internal_size(), node, alloc_);
            return;
        }
        // The parent of the root of the subtree we are deleting.
        let delete_root_parent = Self::parent(node);
        // Navigate to the leftmost leaf under node, and then delete upwards.
        while Self::is_internal(node) {
            node = Self::start_child(node);
        }
        // Use `size_type` because `pos` needs to be able to hold `NODE_SLOTS+1`,
        // which isn't guaranteed to be a valid `field_type`.
        let mut pos = Self::position(node) as usize;
        let mut parent = Self::parent(node);
        loop {
            // In each iteration of the next loop, we delete one leaf node and go right.
            loop {
                node = Self::child(parent, pos as u8);
                if Self::is_internal(node) {
                    // Navigate to the leftmost leaf under node.
                    while Self::is_internal(node) {
                        node = Self::start_child(node);
                    }
                    pos = Self::position(node) as usize;
                    parent = Self::parent(node);
                }
                Self::value_destroy_n(node, Self::start(node), Self::count(node), alloc_);
                Self::deallocate(Self::leaf_size(Self::max_count(node) as usize), node, alloc_);
                pos = pos.wrapping_add(1);
                if pos > Self::finish(parent) as usize {
                    break;
                }
            }
            // Once we've deleted all children of parent, delete parent and go up/right.
            loop {
                node = parent;
                pos = Self::position(node) as usize;
                parent = Self::parent(node);
                Self::value_destroy_n(node, Self::start(node), Self::count(node), alloc_);
                Self::deallocate(Self::internal_size(), node, alloc_);
                if parent == delete_root_parent {
                    return;
                }
                pos = pos.wrapping_add(1);
                if pos <= Self::finish(parent) as usize {
                    break;
                }
            }
        }
    }
}

pub trait LinearSearchImpl<Compare>: Sized {
    unsafe fn linear_search_impl(
        this: *const btree_node,
        k: *const u32,
        s: usize,
        e: usize,
        comp: *const Compare,
        p5: integral_constant<bool>,
    ) -> SearchResult<usize>;
}

impl LinearSearchImpl<checked_compare> for btree_node {
    #[inline(always)]
    unsafe fn linear_search_impl(
        this: *const Self,
        k: *const u32,
        s: usize,
        e: usize,
        comp: *const checked_compare,
        p5: integral_constant<bool>,
    ) -> SearchResult<usize> {
        btree_node::linear_search_impl_checked_compare(this, k, s, e, comp, p5)
    }
}

impl LinearSearchImpl<upper_bound_adapter> for btree_node {
    #[inline(always)]
    unsafe fn linear_search_impl(
        this: *const Self,
        k: *const u32,
        s: usize,
        e: usize,
        comp: *const upper_bound_adapter,
        p5: integral_constant<bool>,
    ) -> SearchResult<usize> {
        btree_node::linear_search_impl_checked_compare_upper_bound_adapter(this, k, s, e, comp, p5)
    }
}

pub trait ValueInit<T, Args1>: Sized {
    unsafe fn value_init(
        this: *mut btree_node,
        i: u8,
        alloc_: *mut allocator<PairU32ConstU8>,
        args: *const piecewise_construct_t,
        args_4: *mut Args1,
        args_5: *mut tuple_5,
    );
}

impl ValueInit<*const u32, tuple<*const u32>> for btree_node {
    #[inline(always)]
    unsafe fn value_init(
        this: *mut Self,
        i: u8,
        alloc_: *mut allocator<PairU32ConstU8>,
        args: *const piecewise_construct_t,
        args_4: *mut tuple<*const u32>,
        args_5: *mut tuple_5,
    ) {
        btree_node::value_init_u32_tuple(this, i, alloc_, args, args_4, args_5)
    }
}

impl ValueInit<*mut u32, tuple<*mut u32>> for btree_node {
    #[inline(always)]
    unsafe fn value_init(
        this: *mut Self,
        i: u8,
        alloc_: *mut allocator<PairU32ConstU8>,
        args: *const piecewise_construct_t,
        args_4: *mut tuple<*mut u32>,
        args_5: *mut tuple_5,
    ) {
        btree_node::value_init_u32_move_tuple(this, i, alloc_, args, args_4, args_5)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct btree_iterator_generation_info_disabled {
    pub _empty: u8,
}

impl btree_iterator_generation_info_disabled {
    #[inline]
    pub unsafe fn new(p1: u32) -> Self { Self { _empty: 0 } }

    #[inline]
    pub unsafe fn generation() -> u32 { 0 }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct btree_iterator<Reference, T = *const btree_node> {
    /// The node in the tree the iterator is pointing at.
    pub node: T,
    /// The position within the node of the tree the iterator is pointing at.
    /// NOTE: this is an int rather than a field_type because iterators can point
    /// to invalid positions (such as -1) in certain circumstances.
    pub position: i32,
    pub _of: std::marker::PhantomData<Reference>,
}

impl<Reference: Copy, T: Copy> btree_iterator<Reference, T> {
    #[inline]
    pub unsafe fn assign_move(this: *mut Self, p1: *mut Self) -> *mut Self {
        (*this).node = (*p1).node;
        (*this).position = (*p1).position;
        this
    }

    #[inline]
    pub unsafe fn inc(this: *mut Self) -> *mut Self
    where
        Self: Increment,
    {
        <Self as Increment>::increment(this);
        this
    }
}

impl btree_iterator<*mut PairU32ConstU8, *mut btree_node> {
    #[inline]
    pub unsafe fn new(n: *mut btree_node) -> Self { Self::with_p(n, btree_node::start(n) as i32) }

    #[inline]
    pub unsafe fn with_p(n: *mut btree_node, p: i32) -> Self {
        _ = btree_iterator_generation_info_disabled::new(if !n.is_null() { btree_node::generation(n) } else { !0 });
        Self { node: n, position: p, _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn eq(self, other: Self) -> bool {
        self.equals(<btree_iterator<*const PairU32ConstU8>>::from_btree_iterator(other))
    }

    #[inline]
    pub unsafe fn ne(self, other: btree_iterator<*const PairU32ConstU8>) -> bool { !self.equals(other) }

    /// Returns n such that n calls to ++other yields *this.
    /// Precondition: n exists.
    #[inline]
    pub unsafe fn sub(self, other: btree_iterator<*const PairU32ConstU8>) -> isize {
        if self.node as *const btree_node == other.node {
            if btree_node::is_leaf(self.node) {
                return self.position.wrapping_sub(other.position) as isize;
            }
            if self.position == other.position {
                return 0;
            }
        }
        self.distance_slow(other)
    }

    /// Accessors for the key/value the iterator is pointing at.
    #[inline]
    pub unsafe fn deref(self) -> *mut PairU32ConstU8 {
        hardening_assert_non_null(self.node);
        hardening_assert_ge(self.position, btree_node::start(self.node) as i32);
        if self.position >= btree_node::finish(self.node) as i32 {
            // If this assertion fails, we have tried to dereference an end()
            // iterator.
            hardening_assert(!self.is_end_iterator());
            hardening_assert_lt(self.position, btree_node::finish(self.node) as i32);
        }
        btree_node::value(self.node, self.position as u8 as usize)
    }

    #[inline]
    pub unsafe fn arrow(self) -> *mut PairU32ConstU8 { self.deref() }

    #[inline]
    pub unsafe fn dec(this: *mut Self) -> *mut Self {
        Self::decrement(this);
        this
    }

    /// This SFINAE allows explicit conversions from const_iterator to
    /// iterator, but also avoids hiding the copy constructor.
    /// NOTE: the const_cast is safe because this constructor is only called by
    /// non-const methods and the container owns the nodes.
    #[inline]
    pub unsafe fn from_btree_iterator_const(other: btree_iterator<*const PairU32ConstU8>) -> Self {
        _ = btree_iterator_generation_info_disabled::new(btree_iterator_generation_info_disabled::generation());
        Self { node: other.node as *mut btree_node, position: other.position, _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn equals(self, other: btree_iterator<*const PairU32ConstU8>) -> bool {
        hardening_assert(
            ((self.node.is_null() && other.node.is_null()) || (!self.node.is_null() && !other.node.is_null()))
                && !c"Comparing default-constructed iterator with non-default-constructed iterator.".as_ptr().is_null(),
        );
        // Note: we use assert instead of ABSL_HARDENING_ASSERT here because this
        // changes the complexity of Equals from O(1) to O(log(N) + log(M)) where
        // N/M are sizes of the containers containing node_/other.node.
        self.node as *const btree_node == other.node && self.position == other.position
    }

    #[inline]
    pub unsafe fn is_end_iterator(self) -> bool {
        if self.position != btree_node::finish(self.node) as i32 {
            return false;
        }
        let mut node = self.node;
        while !btree_node::is_root(node) {
            if btree_node::position(node) != btree_node::finish(btree_node::parent(node)) {
                return false;
            }
            node = btree_node::parent(node);
        }
        true
    }

    /// Increment/decrement the iterator.
    #[inline]
    pub unsafe fn increment(this: *mut Self) {
        if btree_node::is_leaf((*this).node) && {
            (*this).position = (*this).position.wrapping_add(1);
            (*this).position
        } < btree_node::finish((*this).node) as i32
        {
            return;
        }
        Self::increment_slow(this);
    }

    #[inline]
    pub unsafe fn decrement(this: *mut Self) {
        if btree_node::is_leaf((*this).node) && {
            (*this).position = (*this).position.wrapping_sub(1);
            (*this).position
        } >= btree_node::start((*this).node) as i32
        {
            return;
        }
        Self::decrement_slow(this);
    }

    #[inline]
    pub unsafe fn key(self) -> *const u32 { btree_node::key(self.node, self.position as usize) }

    //
    // btree_iterator methods

    /// Returns n such that n calls to ++other yields *this.
    /// Precondition: n exists && (this->node != other.node ||
    /// !this->node->is_leaf() || this->position != other.position).
    /// Note: the implementation here is based on btree_node::clear_and_delete.
    pub unsafe fn distance_slow(self, other: btree_iterator<*const PairU32ConstU8>) -> isize {
        let begin = other;
        let end = <btree_iterator<*const PairU32ConstU8>>::from_btree_iterator(self);
        let mut node = begin.node;
        // We need to compensate for double counting if begin.node is a leaf node.
        let mut count = if btree_node::is_leaf(node) { begin.position.wrapping_neg() } else { 0i32 } as isize;
        // First navigate to the leftmost leaf node past begin.
        if btree_node::is_internal(node) {
            count = count.wrapping_add(1);
            node = btree_node::child(node, begin.position.wrapping_add(1) as u8);
        }
        while btree_node::is_internal(node) {
            node = btree_node::start_child(node);
        }
        // Use `size_type` because `pos` needs to be able to hold `NODE_SLOTS+1`,
        // which isn't guaranteed to be a valid `field_type`.
        let mut pos = btree_node::position(node) as usize;
        let mut parent = btree_node::parent(node) as *const btree_node;
        loop {
            // In each iteration of the next loop, we count one leaf node and go right.
            loop {
                node = btree_node::child(parent, pos as u8);
                if btree_node::is_internal(node) {
                    // Navigate to the leftmost leaf under node.
                    while btree_node::is_internal(node) {
                        node = btree_node::start_child(node);
                    }
                    pos = btree_node::position(node) as usize;
                    parent = btree_node::parent(node);
                }
                if node == end.node {
                    return count.wrapping_add(end.position as isize);
                }
                if parent == end.node && pos == end.position as usize {
                    return count.wrapping_add(btree_node::count(node) as isize);
                }
                // +1 is for the next internal node value.
                count = count.wrapping_add((btree_node::count(node) as i32 + 1) as isize);
                pos = pos.wrapping_add(1);
                if pos > btree_node::finish(parent) as usize {
                    break;
                }
            }
            // Once we've counted all children of parent, go up/right.
            loop {
                node = parent;
                pos = btree_node::position(node) as usize;
                parent = btree_node::parent(node);
                // -1 because we counted the value at end and shouldn't.
                if parent == end.node && pos == end.position as usize {
                    return count.wrapping_sub(1);
                }
                pos = pos.wrapping_add(1);
                if pos <= btree_node::finish(parent) as usize {
                    break;
                }
            }
        }
    }

    pub unsafe fn increment_slow(this: *mut Self) {
        let mut node = (*this).node;
        let mut position = (*this).position;
        if btree_node::is_leaf(node) {
            while position == btree_node::finish(node) as i32 && !btree_node::is_root(node) {
                position = btree_node::position(node) as i32;
                node = btree_node::parent(node);
            }
            // TODO(ezb): assert we aren't incrementing end() instead of handling.
            if position == btree_node::finish(node) as i32 {
                return;
            }
        } else {
            node = btree_node::child(node, position.wrapping_add(1) as u8);
            while btree_node::is_internal(node) {
                node = btree_node::start_child(node);
            }
            position = btree_node::start(node) as i32;
        }
        Self::assign_move(this, &mut Self::with_p(node, position));
    }

    pub unsafe fn decrement_slow(this: *mut Self) {
        let mut node = (*this).node;
        let mut position = (*this).position;
        if btree_node::is_leaf(node) {
            while position < btree_node::start(node) as i32 && !btree_node::is_root(node) {
                position = btree_node::position(node) as i32 - 1;
                node = btree_node::parent(node);
            }
            // TODO(ezb): assert we aren't decrementing begin() instead of handling.
            if position < btree_node::start(node) as i32 {
                return;
            }
        } else {
            node = btree_node::child(node, position as u8);
            while btree_node::is_internal(node) {
                node = btree_node::child(node, btree_node::finish(node));
            }
            position = btree_node::finish(node) as i32 - 1;
        }
        Self::assign_move(this, &mut Self::with_p(node, position));
    }
}

impl btree_iterator<*const PairU32ConstU8> {
    #[inline]
    pub unsafe fn new(n: *const btree_node) -> Self { Self::with_p(n, btree_node::start(n) as i32) }

    #[inline]
    pub unsafe fn with_p(n: *const btree_node, p: i32) -> Self {
        _ = btree_iterator_generation_info_disabled::new(if !n.is_null() { btree_node::generation(n) } else { !0 });
        Self { node: n, position: p, _of: std::marker::PhantomData }
    }

    /// NOTE: this SFINAE allows for implicit conversions from iterator to
    /// const_iterator, but it specifically avoids hiding the copy constructor so
    /// that the trivial one will be used when possible.
    #[inline]
    pub unsafe fn from_btree_iterator(other: btree_iterator<*mut PairU32ConstU8, *mut btree_node>) -> Self {
        Self { node: other.node, position: other.position, _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn ne(self, other: Self) -> bool { !self.equals(other) }

    #[inline]
    pub unsafe fn sub(self, other: Self) -> isize {
        if self.node == other.node {
            if btree_node::is_leaf(self.node) {
                return self.position.wrapping_sub(other.position) as isize;
            }
            if self.position == other.position {
                return 0;
            }
        }
        self.distance_slow(other)
    }

    #[inline]
    pub unsafe fn deref(self) -> *const PairU32ConstU8 {
        hardening_assert_non_null_2(self.node);
        hardening_assert_ge(self.position, btree_node::start(self.node) as i32);
        if self.position >= btree_node::finish(self.node) as i32 {
            // If this assertion fails, we have tried to dereference an end()
            // iterator.
            hardening_assert(!self.is_end_iterator());
            hardening_assert_lt(self.position, btree_node::finish(self.node) as i32);
        }
        btree_node::value_const(self.node, self.position as u8 as usize)
    }

    #[inline]
    pub unsafe fn equals(self, other: Self) -> bool {
        hardening_assert(
            ((self.node.is_null() && other.node.is_null()) || (!self.node.is_null() && !other.node.is_null()))
                && !c"Comparing default-constructed iterator with non-default-constructed iterator.".as_ptr().is_null(),
        );
        // Note: we use assert instead of ABSL_HARDENING_ASSERT here because this
        // changes the complexity of Equals from O(1) to O(log(N) + log(M)) where
        // N/M are sizes of the containers containing node_/other.node.
        self.node == other.node && self.position == other.position
    }

    #[inline]
    pub unsafe fn is_end_iterator(self) -> bool {
        if self.position != btree_node::finish(self.node) as i32 {
            return false;
        }
        let mut node = self.node;
        while !btree_node::is_root(node) {
            if btree_node::position(node) != btree_node::finish(btree_node::parent(node)) {
                return false;
            }
            node = btree_node::parent(node);
        }
        true
    }

    #[inline]
    pub unsafe fn increment(this: *mut Self) {
        if btree_node::is_leaf((*this).node) && {
            (*this).position = (*this).position.wrapping_add(1);
            (*this).position
        } < btree_node::finish((*this).node) as i32
        {
            return;
        }
        Self::increment_slow(this);
    }

    pub unsafe fn distance_slow(self, other: Self) -> isize {
        let begin = other;
        let end = self;
        let mut node = begin.node;
        // We need to compensate for double counting if begin.node is a leaf node.
        let mut count = if btree_node::is_leaf(node) { begin.position.wrapping_neg() } else { 0i32 } as isize;
        // First navigate to the leftmost leaf node past begin.
        if btree_node::is_internal(node) {
            count = count.wrapping_add(1);
            node = btree_node::child(node, begin.position.wrapping_add(1) as u8);
        }
        while btree_node::is_internal(node) {
            node = btree_node::start_child(node);
        }
        // Use `size_type` because `pos` needs to be able to hold `NODE_SLOTS+1`,
        // which isn't guaranteed to be a valid `field_type`.
        let mut pos = btree_node::position(node) as usize;
        let mut parent = btree_node::parent(node) as *const btree_node;
        loop {
            // In each iteration of the next loop, we count one leaf node and go right.
            loop {
                node = btree_node::child(parent, pos as u8);
                if btree_node::is_internal(node) {
                    // Navigate to the leftmost leaf under node.
                    while btree_node::is_internal(node) {
                        node = btree_node::start_child(node);
                    }
                    pos = btree_node::position(node) as usize;
                    parent = btree_node::parent(node);
                }
                if node == end.node {
                    return count.wrapping_add(end.position as isize);
                }
                if parent == end.node && pos == end.position as usize {
                    return count.wrapping_add(btree_node::count(node) as isize);
                }
                // +1 is for the next internal node value.
                count = count.wrapping_add((btree_node::count(node) as i32 + 1) as isize);
                pos = pos.wrapping_add(1);
                if pos > btree_node::finish(parent) as usize {
                    break;
                }
            }
            // Once we've counted all children of parent, go up/right.
            loop {
                node = parent;
                pos = btree_node::position(node) as usize;
                parent = btree_node::parent(node);
                // -1 because we counted the value at end and shouldn't.
                if parent == end.node && pos == end.position as usize {
                    return count.wrapping_sub(1);
                }
                pos = pos.wrapping_add(1);
                if pos <= btree_node::finish(parent) as usize {
                    break;
                }
            }
        }
    }

    pub unsafe fn increment_slow(this: *mut Self) {
        let mut node = (*this).node;
        let mut position = (*this).position;
        if btree_node::is_leaf(node) {
            while position == btree_node::finish(node) as i32 && !btree_node::is_root(node) {
                position = btree_node::position(node) as i32;
                node = btree_node::parent(node);
            }
            // TODO(ezb): assert we aren't incrementing end() instead of handling.
            if position == btree_node::finish(node) as i32 {
                return;
            }
        } else {
            node = btree_node::child(node, position.wrapping_add(1) as u8);
            while btree_node::is_internal(node) {
                node = btree_node::start_child(node);
            }
            position = btree_node::start(node) as i32;
        }
        Self::assign_move(this, &mut Self::with_p(node, position));
    }
}

impl<Reference: Copy, T: Copy> Inc for btree_iterator<Reference, T>
where
    Self: Increment,
{
    #[inline(always)]
    unsafe fn inc(this: *mut Self) -> *mut Self { btree_iterator::<Reference, T>::inc(this) }
}

impl Dec for btree_iterator<*mut PairU32ConstU8, *mut btree_node> {
    #[inline(always)]
    unsafe fn dec(this: *mut Self) -> *mut Self { btree_iterator::<*mut PairU32ConstU8, *mut btree_node>::dec(this) }
}

pub trait Increment: Sized {
    unsafe fn increment(this: *mut Self);
}

impl Increment for btree_iterator<*mut PairU32ConstU8, *mut btree_node> {
    #[inline(always)]
    unsafe fn increment(this: *mut Self) { btree_iterator::<*mut PairU32ConstU8, *mut btree_node>::increment(this) }
}

impl Increment for btree_iterator<*const PairU32ConstU8> {
    #[inline(always)]
    unsafe fn increment(this: *mut Self) { <btree_iterator<*const PairU32ConstU8>>::increment(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct btree {
    pub root: *mut btree_node,
    /// A pointer to the rightmost node. Note that the leftmost node is stored as
    /// the root's parent. We use compressed tuple in order to save space because
    /// key_compare and allocator_type are usually empty.
    pub rightmost: CompressedTupleU32,
    /// Number of values.
    pub size: usize,
}

/// We use a static empty node for the root/leftmost/rightmost of empty btrees
/// in order to avoid branching in begin()/end().
#[repr(C)]
#[derive(Clone, Copy)]
pub struct EmptyNodeType {
    pub parent: *mut btree_node,
    pub position: u8,
    pub start: u8,
    pub finish: u8,
    /// max_count must be != INTERNAL_NODE_MAX_COUNT (so that this node is regarded
    /// as a leaf node). max_count() is never called when the tree is empty.
    pub max_count: u8,
}

pub type BtreeEnum = u32;
impl btree {
    pub const NODE_SLOTS: BtreeEnum = btree_node::NODE_SLOTS as u32;
    pub const MIN_NODE_VALUES: BtreeEnum = Self::NODE_SLOTS / 2;

    #[inline]
    pub unsafe fn empty_node() -> *mut btree_node { EMPTY_NODE.p() as *mut btree_node }

    #[inline]
    pub unsafe fn new(comp: checked_compare, alloc_: allocator<PairU32ConstU8>) -> Self {
        Self { root: Self::empty_node(), rightmost: CompressedTupleU32::new(comp, alloc_, Self::empty_node()), size: 0 }
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        // Put static_asserts in destructor to avoid triggering them before the type
        // is complete.
        Self::clear(this);
    }

    #[inline]
    pub unsafe fn begin(this: *const Self) -> btree_iterator<*const PairU32ConstU8> {
        <btree_iterator<*const PairU32ConstU8>>::new(Self::leftmost(this))
    }

    #[inline]
    pub unsafe fn end(this: *mut Self) -> btree_iterator<*mut PairU32ConstU8, *mut btree_node> {
        btree_iterator::<*mut PairU32ConstU8, *mut btree_node>::with_p(
            Self::rightmost(this),
            btree_node::finish(Self::rightmost(this)) as i32,
        )
    }

    #[inline]
    pub unsafe fn end_const(this: *const Self) -> btree_iterator<*const PairU32ConstU8> {
        <btree_iterator<*const PairU32ConstU8>>::with_p(
            Self::rightmost_const(this),
            btree_node::finish(Self::rightmost_const(this)) as i32,
        )
    }

    /// Finds the first element whose key is greater than `key`.
    #[inline]
    pub unsafe fn upper_bound(
        this: *mut Self,
        key: *const u32,
    ) -> btree_iterator<*mut PairU32ConstU8, *mut btree_node> {
        Self::internal_end(this, Self::internal_upper_bound(this, key))
    }

    #[inline]
    pub unsafe fn equal_range(
        this: *const Self,
        key: *const u32,
    ) -> PairU32MapParamsImplBtreeNodeBtreeIteratorU32MapParamsImplBtreeNodeConst {
        PairU32MapParamsImplBtreeNodeBtreeIteratorU32MapParamsImplBtreeNodeConst::from_pair_move_u32_map_params_impl_btree_node_btree_iterator(&mut Self::equal_range_mut(this as *mut Self, key))
    }

    #[inline]
    pub unsafe fn key_comp(this: *const Self) -> *const checked_compare {
        CompressedTupleU32::get_const_0(&raw const (*this).rightmost)
    }

    #[inline]
    pub unsafe fn compare_keys(this: *const Self, a: u32, b: u32) -> bool {
        checked_compare::call(Self::key_comp(this), a, b)
    }

    /// Size routines.
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { (*this).size }

    #[inline]
    pub unsafe fn empty(this: *const Self) -> bool { (*this).size == 0 }

    /// Internal accessor routines.
    #[inline]
    pub unsafe fn root(this: *mut Self) -> *mut btree_node { (*this).root }

    #[inline]
    pub unsafe fn root_const(this: *const Self) -> *const btree_node { (*this).root }

    #[inline]
    pub unsafe fn mutable_root(this: *mut Self) -> *mut *mut btree_node { &raw mut (*this).root }

    #[inline]
    pub unsafe fn rightmost(this: *mut Self) -> *mut btree_node {
        *CompressedTupleU32::get_2(&raw mut (*this).rightmost)
    }

    #[inline]
    pub unsafe fn rightmost_const(this: *const Self) -> *const btree_node {
        *CompressedTupleU32::get_const_2(&raw const (*this).rightmost)
    }

    #[inline]
    pub unsafe fn mutable_rightmost(this: *mut Self) -> *mut *mut btree_node {
        CompressedTupleU32::get_2(&raw mut (*this).rightmost)
    }

    #[inline]
    pub unsafe fn leftmost(this: *const Self) -> *const btree_node { btree_node::parent(Self::root_const(this)) }

    /// Allocator routines.
    #[inline]
    pub unsafe fn mutable_allocator(this: *mut Self) -> *mut allocator<PairU32ConstU8> {
        CompressedTupleU32::get_1(&raw mut (*this).rightmost)
    }

    /// Allocates a correctly aligned node of at least size bytes using the
    /// allocator.
    #[inline]
    pub unsafe fn allocate(this: *mut Self, size: usize) -> *mut btree_node {
        allocate::<allocator<PairU32ConstU8>, allocator<AlignedType<8>>, PairU32ConstU8, AlignedType<8>>(
            Self::mutable_allocator(this),
            size,
        ) as *mut btree_node
    }

    /// Node creation/deletion routines.
    #[inline]
    pub unsafe fn new_internal_node(this: *mut Self, position: u8, parent: *mut btree_node) -> *mut btree_node {
        let n = Self::allocate(this, btree_node::internal_size());
        btree_node::init_internal(n, position, parent);
        n
    }

    #[inline]
    pub unsafe fn new_leaf_node(this: *mut Self, position: u8, parent: *mut btree_node) -> *mut btree_node {
        let n = Self::allocate(this, btree_node::leaf_size(btree_node::NODE_SLOTS));
        btree_node::init_leaf(n, position, Self::NODE_SLOTS as u8, parent);
        n
    }

    #[inline]
    pub unsafe fn new_leaf_root_node(this: *mut Self, max_count: u8) -> *mut btree_node {
        let n = Self::allocate(this, btree_node::leaf_size(max_count as usize));
        btree_node::init_leaf(n, /* position= */ 0, max_count, /* parent= */ n);
        n
    }

    #[inline]
    pub unsafe fn internal_end(
        this: *mut Self,
        iter: btree_iterator<*mut PairU32ConstU8, *mut btree_node>,
    ) -> btree_iterator<*mut PairU32ConstU8, *mut btree_node> {
        if !iter.node.is_null() { iter } else { Self::end(this) }
    }

    #[inline]
    pub unsafe fn internal_end_const(
        this: *const Self,
        iter: btree_iterator<*const PairU32ConstU8>,
    ) -> btree_iterator<*const PairU32ConstU8> {
        if !iter.node.is_null() { iter } else { Self::end_const(this) }
    }

    /// Finds the first element whose key is not less than `key` and also returns
    /// whether that element is equal to `key`.
    pub unsafe fn lower_bound_equal(
        this: *const Self,
        key: *const u32,
    ) -> PairU32MapParamsImplBtreeNodeBtreeIteratorU32MapParamsImpl {
        let res = Self::internal_lower_bound(this, key);
        let lower = btree_iterator::<*mut PairU32ConstU8, *mut btree_node>::from_btree_iterator_const(
            Self::internal_end_const(this, <btree_iterator<*const PairU32ConstU8>>::from_btree_iterator(res.value)),
        );
        let equal: bool = if SearchResultU32::has_match() {
            SearchResultU32::is_eq()
        } else {
            lower.ne(Self::end_const(this)) && !Self::compare_keys(this, *key, *lower.key())
        };
        PairU32MapParamsImplBtreeNodeBtreeIteratorU32MapParamsImpl::with_t1(lower, equal)
    }

    /// Finds the range of values which compare equal to key. The first member of
    /// the returned pair is equal to lower_bound(key). The second member of the
    /// pair is equal to upper_bound(key).
    pub unsafe fn equal_range_mut(
        this: *mut Self,
        key: *const u32,
    ) -> PairU32MapParamsImplBtreeNodeBtreeIteratorU32MapParamsImplBtreeNode {
        let lower_and_equal = Self::lower_bound_equal(this, key);
        let lower = lower_and_equal.first;
        if !lower_and_equal.second {
            return PairU32MapParamsImplBtreeNodeBtreeIteratorU32MapParamsImplBtreeNode::with_t1(lower, lower);
        }
        let next = iterator::next::<btree_iterator<*mut PairU32ConstU8, *mut btree_node>>(lower, 1);
        if !common_params::can_have_multiple_equivalent_keys() {
            // The next iterator after lower must point to a key greater than `key`.
            // Note: if this assert fails, then it may indicate that the comparator does
            // not meet the equivalence requirements for Compare
            // (see https://en.cppreference.com/w/cpp/named_req/Compare).
            return PairU32MapParamsImplBtreeNodeBtreeIteratorU32MapParamsImplBtreeNode::with_t1(lower, next);
        }
        // Try once more to avoid the call to upper_bound() if there's only one
        // equivalent key. This should prevent all calls to upper_bound() in cases of
        // unique-containers with heterogeneous comparators in which all comparison
        // operators have the same equivalence classes.
        if next.eq(Self::end(this)) || Self::compare_keys(this, *key, *next.key()) {
            return PairU32MapParamsImplBtreeNodeBtreeIteratorU32MapParamsImplBtreeNode::with_t1(lower, next);
        }
        // In this case, we need to call upper_bound() to avoid worst case O(N)
        // behavior if we were to iterate over equal keys.
        PairU32MapParamsImplBtreeNodeBtreeIteratorU32MapParamsImplBtreeNode::with_u1(
            lower,
            Self::upper_bound(this, key),
        )
    }

    /// Inserts a value into the btree only if it does not already exist. The
    /// boolean return value indicates whether insertion succeeded or failed.
    /// Requirement: if `key` already exists in the btree, does not consume `args`.
    /// Requirement: `key` is never referenced after consuming `args`.
    pub unsafe fn insert_unique<T: Copy>(
        this: *mut Self,
        key: *const u32,
        args: *const piecewise_construct_t,
        args_3: *mut tuple<T>,
        args_4: *mut tuple_5,
    ) -> PairU32MapParamsImplBtreeNodeBtreeIteratorU32MapParamsImpl
    where
        btree_node: ValueInit<T, tuple<T>>,
    {
        if Self::empty(this) {
            let v = Self::new_leaf_root_node(this, 1);
            let p = Self::mutable_rightmost(this);
            *p = v;
            *Self::mutable_root(this) = *p;
        }
        let res = Self::internal_locate(this, key);
        let iter = res.value;
        if SearchResultU32::has_match() {
            if SearchResultU32::is_eq() {
                // The key already exists in the tree, do nothing.
                return PairU32MapParamsImplBtreeNodeBtreeIteratorU32MapParamsImpl::with_u1(iter, false);
            }
        } else {
            let last = Self::internal_last(iter);
            if !last.node.is_null() && !Self::compare_keys(this, *key, *last.key()) {
                // The key already exists in the tree, do nothing.
                return PairU32MapParamsImplBtreeNodeBtreeIteratorU32MapParamsImpl::with_u1(last, false);
            }
        }
        PairU32MapParamsImplBtreeNodeBtreeIteratorU32MapParamsImpl::with_u1(
            Self::internal_emplace::<T>(this, iter, args, args_3, args_4),
            true,
        )
    }

    /// Erase the specified iterator from the btree. The iterator must be valid
    /// (i.e. not equal to end()).  Return an iterator pointing to the node after
    /// the one that was erased (or end() if none exists).
    /// Requirement: does not read the value at `*iter`.
    pub unsafe fn erase(
        this: *mut Self,
        mut iter: btree_iterator<*mut PairU32ConstU8, *mut btree_node>,
    ) -> btree_iterator<*mut PairU32ConstU8, *mut btree_node> {
        btree_node::value_destroy(iter.node, iter.position as u8, Self::mutable_allocator(this));
        let internal_delete = btree_node::is_internal(iter.node);
        if internal_delete {
            // Deletion of a value on an internal node. First, transfer the largest
            // value from our left child here, then erase/rebalance from that position.
            // We can get to the largest value from our left child by decrementing iter.
            let internal_iter = iter;
            btree_iterator::<*mut PairU32ConstU8, *mut btree_node>::dec(&raw mut iter);
            btree_node::transfer_usize(
                internal_iter.node,
                internal_iter.position as usize,
                iter.position as usize,
                iter.node,
                Self::mutable_allocator(this),
            );
        } else {
            // Shift values after erased position in leaf. In the internal case, we
            // don't need to do this because the leaf position is the end of the node.
            let transfer_from = iter.position.wrapping_add(1) as u8;
            let num_to_transfer = btree_node::finish(iter.node).wrapping_sub(transfer_from);
            btree_node::transfer_n(
                iter.node,
                num_to_transfer as usize,
                iter.position as usize,
                transfer_from as usize,
                iter.node,
                Self::mutable_allocator(this),
            );
        }
        // Update node finish and container size.
        btree_node::set_finish(iter.node, btree_node::finish(iter.node).wrapping_sub(1));
        (*this).size = (*this).size.wrapping_sub(1);
        // We want to return the next value after the one we just erased. If we
        // erased from an internal node (internal_delete == true), then the next
        // value is ++(++iter). If we erased from a leaf node (internal_delete ==
        // false) then the next value is ++iter. Note that ++iter may point to an
        // internal node and the value in the internal node may move to a leaf node
        // (iter.node) when rebalancing is performed at the leaf level.

        let mut res = Self::rebalance_after_delete(this, iter);
        // If we erased from an internal node, advance the iterator.
        if internal_delete {
            btree_iterator::<*mut PairU32ConstU8, *mut btree_node>::inc(&raw mut res);
        }
        res
    }

    /// Deletion helper routines.
    pub unsafe fn rebalance_after_delete(
        this: *mut Self,
        mut iter: btree_iterator<*mut PairU32ConstU8, *mut btree_node>,
    ) -> btree_iterator<*mut PairU32ConstU8, *mut btree_node> {
        // Merge/rebalance as we walk back up the tree.
        let mut res = iter;
        let mut first_iteration = true;
        loop {
            if iter.node == Self::root(this) {
                Self::try_shrink(this);
                if Self::empty(this) {
                    return Self::end(this);
                }
                break;
            }
            if btree_node::count(iter.node) as u32 >= Self::MIN_NODE_VALUES {
                break;
            }
            let merged = Self::try_merge_or_rebalance(this, &raw mut iter);
            // On the first iteration, we should update `res` with `iter` because `res`
            // may have been invalidated.
            if first_iteration {
                res = iter;
                first_iteration = false;
            }
            if !merged {
                break;
            }
            iter.position = btree_node::position(iter.node) as i32;
            iter.node = btree_node::parent(iter.node);
        }
        // Adjust our return value. If we're pointing at the end of a node, advance
        // the iterator.
        if res.position == btree_node::finish(res.node) as i32 {
            res.position = btree_node::finish(res.node) as i32 - 1;
            btree_iterator::<*mut PairU32ConstU8, *mut btree_node>::inc(&raw mut res);
        }
        res
    }

    /// Erases range. Returns the number of keys erased and an iterator pointing
    /// to the element after the last erased element.
    /// Note: we tried implementing this more efficiently by erasing all of the
    /// elements in [begin, end) at once and then doing rebalancing once at the end
    /// (rather than interleaving deletion and rebalancing), but that adds a lot of
    /// complexity, which seems to outweigh the performance win.
    pub unsafe fn erase_range(
        this: *mut Self,
        mut begin: btree_iterator<*mut PairU32ConstU8, *mut btree_node>,
        end: btree_iterator<*mut PairU32ConstU8, *mut btree_node>,
    ) -> PairUsize {
        let count = end.sub(<btree_iterator<*const PairU32ConstU8>>::from_btree_iterator(begin)) as usize;
        if count == 0 {
            return PairUsize::with_u1_i32_i32_ref(0, begin);
        }
        if count == (*this).size {
            Self::clear(this);
            return PairUsize::with_u1(count, Self::end(this));
        }
        if begin.node == end.node {
            btree_node::remove_values(
                begin.node,
                begin.position as u8,
                end.position.wrapping_sub(begin.position) as u8,
                Self::mutable_allocator(this),
            );
            (*this).size = (*this).size.wrapping_sub(count);
            let a = Self::rebalance_after_delete(this, begin);
            return PairUsize::with_u1(count, a);
        }
        let target_size = (*this).size.wrapping_sub(count);
        while (*this).size > target_size {
            if btree_node::is_leaf(begin.node) {
                let remaining_to_erase = (*this).size.wrapping_sub(target_size);
                let remaining_in_node = (btree_node::finish(begin.node) as i32).wrapping_sub(begin.position) as usize;
                let to_erase = remaining_to_erase.min(remaining_in_node) as u8;
                btree_node::remove_values(begin.node, begin.position as u8, to_erase, Self::mutable_allocator(this));
                (*this).size = (*this).size.wrapping_sub(to_erase as usize);
                begin = Self::rebalance_after_delete(this, begin);
            } else {
                begin = Self::erase(this, begin);
            }
        }
        PairUsize::with_u1(count, begin)
    }

    /// Clear the btree, deleting all of the values it contains.
    pub unsafe fn clear(this: *mut Self) {
        if !Self::empty(this) {
            btree_node::clear_and_delete(Self::root(this), Self::mutable_allocator(this));
        }
        let p = Self::mutable_rightmost(this);
        *p = Self::empty_node();
        *Self::mutable_root(this) = *p;
        (*this).size = 0;
    }

    /// Rebalances or splits the node iter points to.
    pub unsafe fn rebalance_or_split(this: *mut Self, iter: *mut btree_iterator<*mut PairU32ConstU8, *mut btree_node>) {
        let node = &raw mut (*iter).node;
        let insert_position = &raw mut (*iter).position;
        // First try to make room on the node by rebalancing.
        let mut parent = btree_node::parent(*node);
        if *node != Self::root(this) {
            if btree_node::position(*node) > btree_node::start(parent) {
                // Try rebalancing with our left sibling.
                let left = btree_node::child(parent, btree_node::position(*node).wrapping_sub(1));
                if (btree_node::count(left) as u32) < Self::NODE_SLOTS {
                    // We bias rebalancing based on the position being inserted. If we're
                    // inserting at the end of the right node then we bias rebalancing to
                    // fill up the left node.
                    let mut to_move = (Self::NODE_SLOTS.wrapping_sub(btree_node::count(left) as u32)
                        / (1 + ((*insert_position as u8 as u32) < Self::NODE_SLOTS) as i32) as u32)
                        as u8;
                    to_move = to_move.max(1);
                    if *insert_position as u8 as i32 - to_move as i32 >= btree_node::start(*node) as i32
                        || (btree_node::count(left) as u32).wrapping_add(to_move as u32) < Self::NODE_SLOTS
                    {
                        btree_node::rebalance_right_to_left(left, to_move, *node, Self::mutable_allocator(this));
                        *insert_position = *insert_position as u8 as i32 - to_move as i32;
                        if *insert_position < btree_node::start(*node) as i32 {
                            *insert_position =
                                (*insert_position).wrapping_add(btree_node::count(left) as i32).wrapping_add(1);
                            *node = left;
                        }
                        return;
                    }
                }
            }
            if btree_node::position(*node) < btree_node::finish(parent) {
                // Try rebalancing with our right sibling.
                let right = btree_node::child(parent, btree_node::position(*node).wrapping_add(1));
                if (btree_node::count(right) as u32) < Self::NODE_SLOTS {
                    // We bias rebalancing based on the position being inserted. If we're
                    // inserting at the beginning of the left node then we bias rebalancing
                    // to fill up the right node.
                    let mut to_move = (Self::NODE_SLOTS.wrapping_sub(btree_node::count(right) as u32)
                        / (1 + (*insert_position > btree_node::start(*node) as i32) as i32) as u32)
                        as u8;
                    to_move = to_move.max(1);
                    if *insert_position as u8 as i32 <= btree_node::finish(*node) as i32 - to_move as i32
                        || (btree_node::count(right) as u32).wrapping_add(to_move as u32) < Self::NODE_SLOTS
                    {
                        btree_node::rebalance_left_to_right(*node, to_move, right, Self::mutable_allocator(this));
                        if *insert_position > btree_node::finish(*node) as i32 {
                            *insert_position =
                                (*insert_position).wrapping_sub(btree_node::count(*node) as i32).wrapping_sub(1);
                            *node = right;
                        }
                        return;
                    }
                }
            }
            // Rebalancing failed, make sure there is room on the parent node for a new
            // value.
            if btree_node::count(parent) as u32 == Self::NODE_SLOTS {
                let mut parent_iter = btree_iterator::<*mut PairU32ConstU8, *mut btree_node>::with_p(
                    parent,
                    btree_node::position(*node) as i32,
                );
                Self::rebalance_or_split(this, &raw mut parent_iter);
                parent = btree_node::parent(*node);
            }
        } else {
            // Rebalancing not possible because this is the root node.
            // Create a new root node and set the current root node as the child of the
            // new root.
            parent = Self::new_internal_node(this, /* position= */ 0, parent);
            btree_node::set_generation(parent, btree_node::generation(Self::root(this)));
            btree_node::init_child(parent, btree_node::start(parent), *node);
            *Self::mutable_root(this) = parent;
            // If the former root was a leaf node, then it's now the rightmost node.
        }
        // Split the node.
        let split_node: *mut btree_node;
        if btree_node::is_leaf(*node) {
            split_node = Self::new_leaf_node(this, btree_node::position(*node).wrapping_add(1), parent);
            btree_node::split(*node, *insert_position, split_node, Self::mutable_allocator(this));
            if Self::rightmost(this) == *node {
                *Self::mutable_rightmost(this) = split_node;
            }
        } else {
            split_node = Self::new_internal_node(this, btree_node::position(*node).wrapping_add(1), parent);
            btree_node::split(*node, *insert_position, split_node, Self::mutable_allocator(this));
        }
        if *insert_position > btree_node::finish(*node) as i32 {
            *insert_position = (*insert_position).wrapping_sub(btree_node::count(*node) as i32).wrapping_sub(1);
            *node = split_node;
        }
    }

    /// Merges the values of left, right and the delimiting key on their parent
    /// onto left, removing the delimiting key and deleting right.
    pub unsafe fn merge_nodes(this: *mut Self, left: *mut btree_node, right: *mut btree_node) {
        btree_node::merge(left, right, Self::mutable_allocator(this));
        if Self::rightmost(this) == right {
            *Self::mutable_rightmost(this) = left;
        }
    }

    /// Tries to merge node with its left or right sibling, and failing that,
    /// rebalance with its left or right sibling. Returns true if a merge
    /// occurred, at which point it is no longer valid to access node. Returns
    /// false if no merging took place.
    pub unsafe fn try_merge_or_rebalance(
        this: *mut Self,
        iter: *mut btree_iterator<*mut PairU32ConstU8, *mut btree_node>,
    ) -> bool {
        let parent = btree_node::parent((*iter).node);
        if btree_node::position((*iter).node) > btree_node::start(parent) {
            // Try merging with our left sibling.
            let left = btree_node::child(parent, btree_node::position((*iter).node).wrapping_sub(1));
            if 1 + btree_node::count(left) as u32 + btree_node::count((*iter).node) as u32 <= Self::NODE_SLOTS {
                (*iter).position = (*iter).position.wrapping_add(1 + btree_node::count(left) as i32);
                Self::merge_nodes(this, left, (*iter).node);
                (*iter).node = left;
                return true;
            }
        }
        if btree_node::position((*iter).node) < btree_node::finish(parent) {
            // Try merging with our right sibling.
            let right = btree_node::child(parent, btree_node::position((*iter).node).wrapping_add(1));
            if 1 + btree_node::count((*iter).node) as u32 + btree_node::count(right) as u32 <= Self::NODE_SLOTS {
                Self::merge_nodes(this, (*iter).node, right);
                return true;
            }
            // Try rebalancing with our right sibling. We don't perform rebalancing if
            // we deleted the first element from iter->node and the node is not
            // empty. This is a small optimization for the common pattern of deleting
            // from the front of the tree.
            if btree_node::count(right) as u32 > Self::MIN_NODE_VALUES
                && (btree_node::count((*iter).node) == 0 || (*iter).position > btree_node::start((*iter).node) as i32)
            {
                let mut to_move =
                    ((btree_node::count(right) as i32 - btree_node::count((*iter).node) as i32) / 2) as u8;
                to_move = to_move.min(btree_node::count(right).wrapping_sub(1));
                btree_node::rebalance_right_to_left((*iter).node, to_move, right, Self::mutable_allocator(this));
                return false;
            }
        }
        if btree_node::position((*iter).node) > btree_node::start(parent) {
            // Try rebalancing with our left sibling. We don't perform rebalancing if
            // we deleted the last element from iter->node and the node is not
            // empty. This is a small optimization for the common pattern of deleting
            // from the back of the tree.
            let left = btree_node::child(parent, btree_node::position((*iter).node).wrapping_sub(1));
            if btree_node::count(left) as u32 > Self::MIN_NODE_VALUES
                && (btree_node::count((*iter).node) == 0 || (*iter).position < btree_node::finish((*iter).node) as i32)
            {
                let mut to_move = ((btree_node::count(left) as i32 - btree_node::count((*iter).node) as i32) / 2) as u8;
                to_move = to_move.min(btree_node::count(left).wrapping_sub(1));
                btree_node::rebalance_left_to_right(left, to_move, (*iter).node, Self::mutable_allocator(this));
                (*iter).position = (*iter).position.wrapping_add(to_move as i32);
                return false;
            }
        }
        false
    }

    /// Tries to shrink the height of the tree by 1.
    pub unsafe fn try_shrink(this: *mut Self) {
        let orig_root = Self::root(this);
        if btree_node::count(orig_root) > 0 {
            return;
        }
        // Deleted the last item on the root node, shrink the height of the tree.
        if btree_node::is_leaf(orig_root) {
            let p = Self::mutable_rightmost(this);
            *p = Self::empty_node();
            *Self::mutable_root(this) = *p;
        } else {
            let child = btree_node::start_child(orig_root);
            btree_node::make_root(child);
            *Self::mutable_root(this) = child;
        }
        btree_node::clear_and_delete(orig_root, Self::mutable_allocator(this));
    }

    /// Returns an iterator pointing to the first value >= the value "iter" is
    /// pointing at. Note that "iter" might be pointing to an invalid location such
    /// as iter.position == iter.node->finish(). This routine simply moves iter
    /// up in the tree to a valid location. Requires: iter.node is non-null.
    #[inline]
    pub unsafe fn internal_last(
        mut iter: btree_iterator<*mut PairU32ConstU8, *mut btree_node>,
    ) -> btree_iterator<*mut PairU32ConstU8, *mut btree_node> {
        while iter.position == btree_node::finish(iter.node) as i32 {
            iter.position = btree_node::position(iter.node) as i32;
            iter.node = btree_node::parent(iter.node);
            if btree_node::is_leaf(iter.node) {
                iter.node = std::ptr::null_mut::<btree_node>();
                break;
            }
        }
        iter
    }

    /// Emplaces a value into the btree immediately before iter. Requires that
    /// key(v) <= iter.key() and (--iter).key() <= key(v).
    #[inline]
    pub unsafe fn internal_emplace<T: Copy>(
        this: *mut Self,
        mut iter: btree_iterator<*mut PairU32ConstU8, *mut btree_node>,
        args: *const piecewise_construct_t,
        args_3: *mut tuple<T>,
        args_4: *mut tuple_5,
    ) -> btree_iterator<*mut PairU32ConstU8, *mut btree_node>
    where
        btree_node: ValueInit<T, tuple<T>>,
    {
        if btree_node::is_internal(iter.node) {
            // We can't insert on an internal node. Instead, we'll insert after the
            // previous value which is guaranteed to be on a leaf node.
            btree_iterator::<*mut PairU32ConstU8, *mut btree_node>::dec(&raw mut iter);
            iter.position = iter.position.wrapping_add(1);
        }
        let max_count = btree_node::max_count(iter.node);
        let mut alloc_ = Self::mutable_allocator(this);
        let transfer_and_delete =
            BtreeInternalEmplaceClosure::<tuple<T>> { alloc_: &raw mut alloc_, _of: std::marker::PhantomData };
        let replace_leaf_root_node = BtreeInternalEmplaceClosure_2::<tuple<T>> {
            iter: &raw mut iter,
            this_: this,
            transfer_and_delete: &raw const transfer_and_delete,
            _of: std::marker::PhantomData,
        };
        let mut replaced_node = false;
        if btree_node::count(iter.node) == max_count {
            // Make room in the leaf for the new item.
            if (max_count as u32) < Self::NODE_SLOTS {
                // Insertion into the root where the root is smaller than the full node
                // size. Simply grow the size of the root node.
                BtreeInternalEmplaceClosure_2::<tuple<T>>::call(
                    &raw const replace_leaf_root_node,
                    (Self::NODE_SLOTS as i32).min(2 * max_count as i32) as u8,
                );
                replaced_node = true;
            } else {
                Self::rebalance_or_split(this, &raw mut iter);
            }
        }
        btree_node::emplace_value::<T>(iter.node, iter.position as u8, alloc_, args, args_3, args_4);
        (*this).size = (*this).size.wrapping_add(1);
        iter
    }

    /// Returns an iterator pointing to the leaf position at which key would
    /// reside in the tree, unless there is an exact match - in which case, the
    /// result may not be on a leaf. When there's a three-way comparator, we can
    /// return whether there was an exact match. This allows the caller to avoid a
    /// subsequent comparison to determine if an exact match was made, which is
    /// important for keys with expensive comparison, such as strings.
    #[inline]
    pub unsafe fn internal_locate(this: *const Self, key: *const u32) -> SearchResultU32 {
        let mut iter =
            btree_iterator::<*mut PairU32ConstU8, *mut btree_node>::new(Self::root_const(this) as *mut btree_node);
        loop {
            let res = btree_node::lower_bound(iter.node, key, Self::key_comp(this));
            iter.position = res.value as i32;
            if SearchResult::<usize>::is_eq() {
                return SearchResultU32::new_u32(iter, MatchKind::Eq);
            }
            // Note: in the non-key-compare-to case, we don't need to walk all the way
            // down the tree if the keys are equal, but determining equality would
            // require doing an extra comparison on each node on the way down, and we
            // will need to go all the way to the leaf node in the expected case.
            if btree_node::is_leaf(iter.node) {
                break;
            }
            iter.node = btree_node::child(iter.node, iter.position as u8);
        }
        // Note: in the non-key-compare-to case, the key may actually be equivalent
        // here (and the MatchKind::Ne is ignored).
        SearchResultU32::new_u32(iter, MatchKind::Ne)
    }

    /// Internal routine which implements lower_bound().
    pub unsafe fn internal_lower_bound(this: *const Self, key: *const u32) -> SearchResultU32 {
        if !common_params::can_have_multiple_equivalent_keys() {
            let mut ret_ = Self::internal_locate(this, key);
            ret_.value = Self::internal_last(ret_.value);
            return ret_;
        }
        let mut iter =
            btree_iterator::<*mut PairU32ConstU8, *mut btree_node>::new(Self::root_const(this) as *mut btree_node);
        let mut res = rt::room!(SearchResult<usize>);
        let mut seen_eq = false;
        loop {
            res = btree_node::lower_bound(iter.node, key, Self::key_comp(this));
            iter.position = res.value as i32;
            if btree_node::is_leaf(iter.node) {
                break;
            }
            seen_eq = seen_eq || SearchResult::<usize>::is_eq();
            iter.node = btree_node::child(iter.node, iter.position as u8);
        }
        if SearchResult::<usize>::is_eq() {
            return SearchResultU32::new_u32(iter, MatchKind::Eq);
        }
        SearchResultU32::new_u32(Self::internal_last(iter), if seen_eq { MatchKind::Eq } else { MatchKind::Ne })
    }

    /// Internal routine which implements upper_bound().
    pub unsafe fn internal_upper_bound(
        this: *const Self,
        key: *const u32,
    ) -> btree_iterator<*mut PairU32ConstU8, *mut btree_node> {
        let mut iter =
            btree_iterator::<*mut PairU32ConstU8, *mut btree_node>::new(Self::root_const(this) as *mut btree_node);
        loop {
            iter.position = btree_node::upper_bound(iter.node, key, *Self::key_comp(this)) as i32;
            if btree_node::is_leaf(iter.node) {
                break;
            }
            iter.node = btree_node::child(iter.node, iter.position as u8);
        }
        Self::internal_last(iter)
    }
}

pub static EMPTY_NODE: rt::Const<EmptyNodeType> = rt::Const::new(EmptyNodeType {
    parent: EMPTY_NODE.p() as *mut btree_node,
    position: 0,
    start: 0,
    finish: 0,
    max_count: 1,
});

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BtreeInternalEmplaceClosure<Args1> {
    pub alloc_: *mut *mut allocator<PairU32ConstU8>,
    pub _of: std::marker::PhantomData<Args1>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BtreeInternalEmplaceClosure_2<Args1> {
    pub iter: *mut btree_iterator<*mut PairU32ConstU8, *mut btree_node>,
    pub this_: *mut btree,
    pub transfer_and_delete: *const BtreeInternalEmplaceClosure<Args1>,
    pub _of: std::marker::PhantomData<Args1>,
}

impl<T: Copy> BtreeInternalEmplaceClosure<tuple<T>> {
    #[inline]
    pub unsafe fn call(this: *const Self, old_node: *mut btree_node, new_node: *mut btree_node) {
        btree_node::transfer_n(
            new_node,
            btree_node::count(old_node) as usize,
            btree_node::start(new_node) as usize,
            btree_node::start(old_node) as usize,
            old_node,
            *(*this).alloc_,
        );
        btree_node::set_finish(new_node, btree_node::finish(old_node));
        btree_node::set_finish(old_node, btree_node::start(old_node));
        btree_node::set_generation(new_node, btree_node::generation(old_node));
        btree_node::clear_and_delete(old_node, *(*this).alloc_);
    }
}

impl<T: Copy> BtreeInternalEmplaceClosure_2<tuple<T>> {
    #[inline]
    pub unsafe fn call(this: *const Self, new_node_size: u8) {
        let old_root = (*(*this).iter).node;
        let p = &raw mut (*(*this).iter).node;
        *p = btree::new_leaf_root_node((*this).this_, new_node_size);
        let new_root = *p;
        BtreeInternalEmplaceClosure::<tuple<T>>::call((*this).transfer_and_delete, old_root, new_root);
        let p_2 = btree::mutable_rightmost((*this).this_);
        *p_2 = new_root;
        *btree::mutable_root((*this).this_) = *p_2;
    }
}
