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

use crate::lib::__functional::operations::__Cr_less_755af;
use crate::lib::__memory::allocator::allocator;
use crate::lib::__type_traits::integral_constant::integral_constant;
use crate::lib::__utility::pair::{pair_4c4b, pair_c891, pair_const_u32_SmallVector_u8_8, pair_f35a, pair_usize_158c};
use crate::lib::__utility::piecewise_construct::piecewise_construct_t;
use crate::lib::third_party::abseil_cpp::absl::base::internal::hardening::HardeningAssert;
use crate::lib::tuple::{__Cr_tuple_39ed7, __Cr_tuple_ae173};
use crate::src::copies::lib::__iterator::next::next_cc47;
use crate::src::copies::lib::third_party::abseil_cpp::absl::base::internal::hardening::{
    HardeningAssertGE_i32_i32, HardeningAssertLT_i32_i32, HardeningAssertNonNull_6a61, HardeningAssertNonNull_8208,
};
use crate::src::copies::third_party::abseil_cpp::absl::container::internal::compressed_tuple::CompressedTuple_checked_compare_acec;
use crate::third_party::abseil_cpp::absl::container::btree_map::map_params_impl_u32_SmallVector_u8_8;
use crate::third_party::abseil_cpp::absl::container::internal::common_policy_traits::common_policy_traits;
use crate::third_party::abseil_cpp::absl::container::internal::container_memory::{
    AlignedType, Allocate, Deallocate, SanitizerPoisonMemoryRegion, SanitizerPoisonObject, SanitizerUnpoisonObject,
    map_slot_policy_u32_SmallVector_u8_8, map_slot_type_u32_SmallVector_u8_8,
};
use crate::third_party::abseil_cpp::absl::container::internal::layout::{
    LayoutWithStaticSizes_6dc5, LayoutWithStaticSizes_8726,
};

#[inline]
pub unsafe fn BtreeGenerationsEnabled() -> bool { false }

/// See below comments for checked_compare.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct checked_compare_base_less_u32_1 {
    pub _empty: u8,
}

impl checked_compare_base_less_u32_1 {
    #[inline]
    pub unsafe fn new(c: __Cr_less_755af<u32>) -> Self { Self { _empty: 0 } }

    #[inline]
    pub unsafe fn comp(this: *const Self) -> *const __Cr_less_755af<u32> { this as *const __Cr_less_755af<u32> }
}

/// Inherit from checked_compare_base to support function pointers and also
/// keep empty-base-optimization (EBO) support for classes.
/// Note: we can't use CompressedTuple here because that would interfere
/// with the EBO for `btree::rightmost_`. `btree::rightmost_` is itself a
/// CompressedTuple and nested `CompressedTuple`s don't support EBO.
/// TODO(b/214288561): use CompressedTuple instead once it supports EBO for
/// nested `CompressedTuple`s.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct key_compare_adapter_less_u32_u32_checked_compare {
    pub _empty: u8,
}

impl key_compare_adapter_less_u32_u32_checked_compare {
    /// NOLINT
    #[inline]
    pub unsafe fn new(cmp: __Cr_less_755af<u32>) -> Self {
        let this = Self { _empty: 0 };
        _ = checked_compare_base_less_u32_1::new(cmp);
        this
    }

    #[inline]
    pub unsafe fn call_u32_u32_0(this: *const Self, lhs: u32, rhs: u32) -> bool {
        // NOTE: if any of these assertions fail, then the comparator does not
        // establish a strict-weak-ordering (see
        // https://en.cppreference.com/w/cpp/named_req/Compare).
        let lhs_comp_rhs = (*checked_compare_base_less_u32_1::comp(this as *const checked_compare_base_less_u32_1))
            .call_u32_ref(lhs, rhs);
        lhs_comp_rhs
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct common_params_u32_less_u32_c08a {
    pub _empty: u8,
}

impl common_params_u32_less_u32_c08a {
    /// For the given lookup key type, returns whether we can have multiple
    /// equivalent keys in the btree. If this is a multi-container, then we can.
    /// Otherwise, we can have multiple equivalent keys only if all of the
    /// following conditions are met:
    /// - The comparator is transparent.
    /// - The lookup key type is not the same as key_type.
    /// - The comparator is not a StringBtreeDefault{Less,Greater} comparator
    ///   that we know has the same equivalence classes for all lookup types.
    #[inline]
    pub unsafe fn can_have_multiple_equivalent_keys_u32() -> bool { false }
}

/// An adapter class that converts a lower-bound compare into an upper-bound
/// compare. Note: there is no need to make a version of this adapter specialized
/// for key-compare-to functors because the upper-bound (the first value greater
/// than the input) is never an exact match.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct upper_bound_adapter_checked_compare {
    pub comp: key_compare_adapter_less_u32_u32_checked_compare,
}

impl upper_bound_adapter_checked_compare {
    #[inline]
    pub unsafe fn new(c: key_compare_adapter_less_u32_u32_checked_compare) -> Self { Self { comp: c } }

    #[inline]
    pub unsafe fn call_u32_u32(this: *const Self, a: u32, b: u32) -> bool {
        // Returns true when a is not greater than b.
        !key_compare_adapter_less_u32_u32_checked_compare::call_u32_u32_0(&raw const (*this).comp, b, a)
    }
}

pub type MatchKind = u8;
pub mod match_kind {
    pub const kEq: u8 = 0;
    pub const kNe: u8 = 1;
}

/// When we don't use CompareTo, `match` is not present.
/// This ensures that callers can't use it accidentally when it provides no
/// useful information.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct SearchResult<V> {
    pub value: V,
}

pub type SearchResult_717f = SearchResult<btree_iterator<*mut pair_const_u32_SmallVector_u8_8, *mut btree_node_c0b6>>;

impl SearchResult<usize> {
    #[inline]
    pub unsafe fn new(v: usize) -> Self { Self { value: v } }
}

impl SearchResult_717f {
    #[inline]
    pub unsafe fn new_btree_iterator_d9da(
        v: btree_iterator<*mut pair_const_u32_SmallVector_u8_8, *mut btree_node_c0b6>,
        p2: MatchKind,
    ) -> Self {
        Self { value: v }
    }

    #[inline]
    pub unsafe fn HasMatch() -> bool { false }
}

impl<V: Copy> SearchResult<V> {
    #[inline]
    pub unsafe fn IsEq() -> bool { false }
}

/// A node in the btree holding. The same node type is used for both internal
/// and leaf nodes in the btree, though the nodes are allocated in such a way
/// that the children array is only valid in internal nodes.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct btree_node_c0b6 {
    pub _empty: u8,
}

impl btree_node_c0b6 {
    pub const kNodeTargetSlots: usize = 6;

    /// We need a minimum of 3 slots per internal node in order to perform
    /// splitting (1 value for the two nodes involved in the split and 1 value
    /// propagated to the parent as the delimiter for the split). For performance
    /// reasons, we don't allow 3 slots-per-node due to bad worst case occupancy of
    /// 1/3 (for a node, not a b-tree).
    pub const kMinNodeSlots: usize = 4;

    pub const kNodeSlots: usize =
        if Self::kNodeTargetSlots >= Self::kMinNodeSlots { Self::kNodeTargetSlots } else { Self::kMinNodeSlots };

    /// The node is internal (i.e. is not a leaf node) if and only if `max_count`
    /// has this value.
    pub const kInternalNodeMaxCount: u8 = 0;

    /// Leaves can have less than kNodeSlots values.
    #[inline]
    pub unsafe fn LeafLayout(slot_count: usize) -> LayoutWithStaticSizes_6dc5 {
        LayoutWithStaticSizes_6dc5::new_usize(slot_count, 0)
    }

    #[inline]
    pub unsafe fn InternalLayout() -> LayoutWithStaticSizes_8726 { LayoutWithStaticSizes_8726::new() }

    #[inline]
    pub unsafe fn LeafSize(slot_count: usize) -> usize {
        Self::LeafLayout(slot_count).base.internal_layout_AllocSize_const_4f856()
    }

    #[inline]
    pub unsafe fn InternalSize() -> usize { Self::InternalLayout().base.internal_layout_AllocSize_const_0b01e() }

    /// N is the index of the type in the Layout definition.
    /// ElementType<N> is the Nth type in the Layout definition.
    #[inline]
    pub unsafe fn GetField_0(this: *mut Self) -> *mut *mut Self {
        // We assert that we don't read from values that aren't there.
        Self::InternalLayout().base.Pointer_0_i8(this as *mut i8)
    }

    #[inline]
    pub unsafe fn GetField_1(this: *mut Self) -> *mut u32 {
        // We assert that we don't read from values that aren't there.
        Self::InternalLayout().base.Pointer_1_i8(this as *mut i8)
    }

    #[inline]
    pub unsafe fn GetField_2(this: *mut Self) -> *mut u8 {
        // We assert that we don't read from values that aren't there.
        Self::InternalLayout().base.Pointer_2_i8(this as *mut i8)
    }

    #[inline]
    pub unsafe fn GetField_3(this: *mut Self) -> *mut map_slot_type_u32_SmallVector_u8_8 {
        // We assert that we don't read from values that aren't there.
        Self::InternalLayout().base.Pointer_3_i8(this as *mut i8)
    }

    #[inline]
    pub unsafe fn GetField_4(this: *mut Self) -> *mut *mut Self {
        // We assert that we don't read from values that aren't there.
        Self::InternalLayout().base.Pointer_4_i8(this as *mut i8)
    }

    #[inline]
    pub unsafe fn GetField_0_const(this: *const Self) -> *const *mut Self {
        Self::InternalLayout().base.Pointer_0_const_i8(this as *const i8)
    }

    #[inline]
    pub unsafe fn GetField_1_const(this: *const Self) -> *const u32 {
        Self::InternalLayout().base.Pointer_1_const_i8(this as *const i8)
    }

    #[inline]
    pub unsafe fn GetField_2_const(this: *const Self) -> *const u8 {
        Self::InternalLayout().base.Pointer_2_const_i8(this as *const i8)
    }

    #[inline]
    pub unsafe fn GetField_3_const(this: *const Self) -> *const map_slot_type_u32_SmallVector_u8_8 {
        Self::InternalLayout().base.Pointer_3_const_i8(this as *const i8)
    }

    #[inline]
    pub unsafe fn GetField_4_const(this: *const Self) -> *const *mut Self {
        Self::InternalLayout().base.Pointer_4_const_i8(this as *const i8)
    }

    #[inline]
    pub unsafe fn set_parent(this: *mut Self, p: *mut Self) { *Self::GetField_0(this) = p; }

    #[inline]
    pub unsafe fn mutable_finish(this: *mut Self) -> *mut u8 { Self::GetField_2(this).add(2) }

    #[inline]
    pub unsafe fn slot(this: *mut Self, i: usize) -> *mut map_slot_type_u32_SmallVector_u8_8 {
        Self::GetField_3(this).add(i)
    }

    #[inline]
    pub unsafe fn start_slot(this: *mut Self) -> *mut map_slot_type_u32_SmallVector_u8_8 {
        Self::slot(this, Self::start(this) as usize)
    }

    #[inline]
    pub unsafe fn finish_slot(this: *mut Self) -> *mut map_slot_type_u32_SmallVector_u8_8 {
        Self::slot(this, Self::finish(this) as usize)
    }

    #[inline]
    pub unsafe fn slot_const(this: *const Self, i: usize) -> *const map_slot_type_u32_SmallVector_u8_8 {
        Self::GetField_3_const(this).add(i)
    }

    #[inline]
    pub unsafe fn set_position(this: *mut Self, v: u8) { *Self::GetField_2(this).add(0) = v; }

    #[inline]
    pub unsafe fn set_start(this: *mut Self, v: u8) { *Self::GetField_2(this).add(1) = v; }

    #[inline]
    pub unsafe fn set_finish(this: *mut Self, v: u8) { *Self::GetField_2(this).add(2) = v; }

    /// This method is only called by the node init methods.
    #[inline]
    pub unsafe fn set_max_count(this: *mut Self, v: u8) { *Self::GetField_2(this).add(3) = v; }

    /// Whether this is a leaf node or not. This value doesn't change after the
    /// node is created.
    #[inline]
    pub unsafe fn is_leaf(this: *const Self) -> bool {
        *Self::GetField_2_const(this).add(3) != Self::kInternalNodeMaxCount
    }

    /// Whether this is an internal node or not. This value doesn't change after
    /// the node is created.
    #[inline]
    pub unsafe fn is_internal(this: *const Self) -> bool { !Self::is_leaf(this) }

    /// Getter for the position of this node in its parent.
    #[inline]
    pub unsafe fn position(this: *const Self) -> u8 { *Self::GetField_2_const(this).add(0) }

    /// Getter for the offset of the first value in the `values` array.
    #[inline]
    pub unsafe fn start(this: *const Self) -> u8 {
        // TODO(ezb): when floating storage is implemented, return GetField<2>()[1];
        0
    }

    /// Getter for the offset after the last value in the `values` array.
    #[inline]
    pub unsafe fn finish(this: *const Self) -> u8 { *Self::GetField_2_const(this).add(2) }

    /// Getters for the number of values stored in this node.
    #[inline]
    pub unsafe fn count(this: *const Self) -> u8 { Self::finish(this).wrapping_sub(Self::start(this)) }

    #[inline]
    pub unsafe fn max_count(this: *const Self) -> u8 {
        // Internal nodes have max_count==kInternalNodeMaxCount.
        // Leaf nodes have max_count in [1, kNodeSlots].
        let max_count = *Self::GetField_2_const(this).add(3);
        if max_count == Self::kInternalNodeMaxCount { Self::kNodeSlots as u8 } else { max_count }
    }

    /// Getter for the parent of this node.
    /// TODO(ezb): assert that the child of the returned node at position
    /// `node_->position()` maps to the current node.
    #[inline]
    pub unsafe fn parent(this: *const Self) -> *mut Self { *Self::GetField_0_const(this) }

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
        Self::GetField_1_const(curr).add(0) as *mut u32
    }

    /// Returns the generation for iterator validation.
    #[inline]
    pub unsafe fn generation(this: *const Self) -> u32 {
        if BtreeGenerationsEnabled() { *Self::get_root_generation(this) } else { 0 }
    }

    /// Updates generation. Should only be called on a root node or during node
    /// initialization.
    #[inline]
    pub unsafe fn set_generation(this: *mut Self, generation: u32) {
        if BtreeGenerationsEnabled() {
            *Self::GetField_1(this).add(0) = generation;
        }
    }

    /// Updates the generation. We do this whenever the node is mutated.
    #[inline]
    pub unsafe fn next_generation(this: *mut Self) {
        if BtreeGenerationsEnabled() {
            let p_1 = Self::get_root_generation(this);
            *p_1 = (*p_1).wrapping_add(1);
        }
    }

    /// Getters for the key/value at position i in the node.
    #[inline]
    pub unsafe fn key(this: *const Self, i: usize) -> *const u32 {
        map_params_impl_u32_SmallVector_u8_8::key(Self::slot_const(this, i))
    }

    #[inline]
    pub unsafe fn value(this: *mut Self, i: usize) -> *mut pair_const_u32_SmallVector_u8_8 {
        common_policy_traits::<map_slot_policy_u32_SmallVector_u8_8>::element_5a2f(Self::slot(this, i))
    }

    #[inline]
    pub unsafe fn value_const(this: *const Self, i: usize) -> *const pair_const_u32_SmallVector_u8_8 {
        common_policy_traits::<map_slot_policy_u32_SmallVector_u8_8>::element_a8e9(Self::slot_const(this, i))
    }

    /// Getters/setter for the child at position i in the node.
    #[inline]
    pub unsafe fn child(this: *const Self, i: u8) -> *mut Self { *Self::GetField_4_const(this).offset(i as isize) }

    #[inline]
    pub unsafe fn start_child(this: *const Self) -> *mut Self { Self::child(this, Self::start(this)) }

    #[inline]
    pub unsafe fn mutable_child(this: *mut Self, i: u8) -> *mut *mut Self { Self::GetField_4(this).offset(i as isize) }

    #[inline]
    pub unsafe fn clear_child(this: *mut Self, i: u8) {
        SanitizerPoisonObject::<*mut Self>(Self::mutable_child(this, i));
    }

    #[inline]
    pub unsafe fn set_child_noupdate_position(this: *mut Self, i: u8, c: *mut Self) {
        SanitizerUnpoisonObject::<*mut Self>(Self::mutable_child(this, i));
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
    pub unsafe fn lower_bound_u32(
        this: *const Self,
        k: *const u32,
        comp: *const key_compare_adapter_less_u32_u32_checked_compare,
    ) -> SearchResult<usize> {
        Self::linear_search_u32_checked_compare(this, k, comp)
    }

    /// Returns the position of the first value whose key is greater than k.
    #[inline]
    pub unsafe fn upper_bound_u32(
        this: *const Self,
        k: *const u32,
        comp: key_compare_adapter_less_u32_u32_checked_compare,
    ) -> usize {
        let upper_compare = upper_bound_adapter_checked_compare::new(comp);
        Self::linear_search_u32_ae66(this, k, &raw const upper_compare).value
    }

    #[inline]
    pub unsafe fn linear_search_u32_checked_compare(
        this: *const Self,
        k: *const u32,
        comp: *const key_compare_adapter_less_u32_u32_checked_compare,
    ) -> SearchResult<usize> {
        Self::linear_search_impl_u32_checked_compare(
            this,
            k,
            Self::start(this) as usize,
            Self::finish(this) as usize,
            comp,
            integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData },
        )
    }

    #[inline]
    pub unsafe fn linear_search_u32_ae66(
        this: *const Self,
        k: *const u32,
        comp: *const upper_bound_adapter_checked_compare,
    ) -> SearchResult<usize> {
        Self::linear_search_impl_u32_6c6d(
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
    pub unsafe fn linear_search_impl_u32_checked_compare(
        this: *const Self,
        k: *const u32,
        mut s: usize,
        e: usize,
        comp: *const key_compare_adapter_less_u32_u32_checked_compare,
        p5: integral_constant<bool>,
    ) -> SearchResult<usize> {
        while s < e {
            if !key_compare_adapter_less_u32_u32_checked_compare::call_u32_u32_0(comp, *Self::key(this, s), *k) {
                break;
            }
            s += 1;
        }
        SearchResult::<usize>::new(s)
    }

    #[inline]
    pub unsafe fn linear_search_impl_u32_6c6d(
        this: *const Self,
        k: *const u32,
        mut s: usize,
        e: usize,
        comp: *const upper_bound_adapter_checked_compare,
        p5: integral_constant<bool>,
    ) -> SearchResult<usize> {
        while s < e {
            if !upper_bound_adapter_checked_compare::call_u32_u32(comp, *Self::key(this, s), *k) {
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
        SanitizerPoisonMemoryRegion(
            Self::start_slot(this) as *const rt::c_void,
            max_count as usize * size_of::<map_slot_type_u32_SmallVector_u8_8>(),
        );
    }

    #[inline]
    pub unsafe fn init_internal(this: *mut Self, position: u8, parent: *mut Self) {
        Self::init_leaf(this, position, Self::kNodeSlots as u8, parent);
        // Set `max_count` to a sentinel value to indicate that this node is
        // internal.
        Self::set_max_count(this, Self::kInternalNodeMaxCount);
        SanitizerPoisonMemoryRegion(
            Self::mutable_child(this, Self::start(this)) as *const rt::c_void,
            (Self::kNodeSlots + 1) * size_of::<*mut Self>(),
        );
    }

    #[inline]
    pub unsafe fn deallocate(size: usize, node: *mut Self, alloc_: *mut allocator<pair_const_u32_SmallVector_u8_8>) {
        Deallocate::<pair_const_u32_SmallVector_u8_8, AlignedType<8>>(alloc_, node as *mut rt::c_void, size);
    }

    #[inline]
    pub unsafe fn value_init_42cb(
        this: *mut Self,
        i: u8,
        alloc_: *mut allocator<pair_const_u32_SmallVector_u8_8>,
        args: *mut *mut map_slot_type_u32_SmallVector_u8_8,
    ) {
        Self::next_generation(this);
        SanitizerUnpoisonObject::<map_slot_type_u32_SmallVector_u8_8>(Self::slot(this, i as usize));
        common_policy_traits::<map_slot_policy_u32_SmallVector_u8_8>::construct_f71a(
            alloc_,
            Self::slot(this, i as usize),
            *args,
        );
    }

    #[inline]
    pub unsafe fn value_init_4b23(
        this: *mut Self,
        i: u8,
        alloc_: *mut allocator<pair_const_u32_SmallVector_u8_8>,
        args: *const piecewise_construct_t,
        args_4: *mut __Cr_tuple_39ed7<*const u32>,
        args_5: *mut __Cr_tuple_ae173,
    ) {
        Self::next_generation(this);
        SanitizerUnpoisonObject::<map_slot_type_u32_SmallVector_u8_8>(Self::slot(this, i as usize));
        common_policy_traits::<map_slot_policy_u32_SmallVector_u8_8>::construct_109f(
            alloc_,
            Self::slot(this, i as usize),
            args,
            args_4,
            args_5,
        );
    }

    #[inline]
    pub unsafe fn value_init_d6ea(
        this: *mut Self,
        i: u8,
        alloc_: *mut allocator<pair_const_u32_SmallVector_u8_8>,
        args: *const piecewise_construct_t,
        args_4: *mut __Cr_tuple_39ed7<*mut u32>,
        args_5: *mut __Cr_tuple_ae173,
    ) {
        Self::next_generation(this);
        SanitizerUnpoisonObject::<map_slot_type_u32_SmallVector_u8_8>(Self::slot(this, i as usize));
        common_policy_traits::<map_slot_policy_u32_SmallVector_u8_8>::construct_efd3(
            alloc_,
            Self::slot(this, i as usize),
            args,
            args_4,
            args_5,
        );
    }

    #[inline]
    pub unsafe fn value_destroy(this: *mut Self, i: u8, alloc_: *mut allocator<pair_const_u32_SmallVector_u8_8>) {
        Self::next_generation(this);
        common_policy_traits::<map_slot_policy_u32_SmallVector_u8_8>::destroy_af13(
            alloc_,
            Self::slot(this, i as usize),
        );
        SanitizerPoisonObject::<map_slot_type_u32_SmallVector_u8_8>(Self::slot(this, i as usize));
    }

    #[inline]
    pub unsafe fn value_destroy_n(
        this: *mut Self,
        i: u8,
        n: u8,
        alloc_: *mut allocator<pair_const_u32_SmallVector_u8_8>,
    ) {
        Self::next_generation(this);
        let mut s = Self::slot(this, i as usize);
        let end = Self::slot(this, (i as i32 + n as i32) as usize);
        while s != end {
            common_policy_traits::<map_slot_policy_u32_SmallVector_u8_8>::destroy_af13(alloc_, s);
            s = s.add(1);
        }
    }

    #[inline]
    pub unsafe fn transfer(
        dest: *mut map_slot_type_u32_SmallVector_u8_8,
        src: *mut map_slot_type_u32_SmallVector_u8_8,
        alloc_: *mut allocator<pair_const_u32_SmallVector_u8_8>,
    ) {
        common_policy_traits::<map_slot_policy_u32_SmallVector_u8_8>::transfer_834a(alloc_, dest, src);
    }

    /// Transfers value from slot `src_i` in `src_node` to slot `dest_i` in `this`.
    #[inline]
    pub unsafe fn transfer_usize(
        this: *mut Self,
        dest_i: usize,
        src_i: usize,
        src_node: *mut Self,
        alloc_: *mut allocator<pair_const_u32_SmallVector_u8_8>,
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
        alloc_: *mut allocator<pair_const_u32_SmallVector_u8_8>,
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
        alloc_: *mut allocator<pair_const_u32_SmallVector_u8_8>,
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
    pub unsafe fn emplace_value_ed18(
        this: *mut Self,
        i: u8,
        alloc_: *mut allocator<pair_const_u32_SmallVector_u8_8>,
        args: *mut *mut map_slot_type_u32_SmallVector_u8_8,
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
        Self::value_init_42cb(this, i, alloc_, args);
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
    pub unsafe fn emplace_value_5f33(
        this: *mut Self,
        i: u8,
        alloc_: *mut allocator<pair_const_u32_SmallVector_u8_8>,
        args: *const piecewise_construct_t,
        args_4: *mut __Cr_tuple_39ed7<*const u32>,
        args_5: *mut __Cr_tuple_ae173,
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
        Self::value_init_4b23(this, i, alloc_, args, args_4, args_5);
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
    pub unsafe fn emplace_value_f94a(
        this: *mut Self,
        i: u8,
        alloc_: *mut allocator<pair_const_u32_SmallVector_u8_8>,
        args: *const piecewise_construct_t,
        args_4: *mut __Cr_tuple_39ed7<*mut u32>,
        args_5: *mut __Cr_tuple_ae173,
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
        Self::value_init_d6ea(this, i, alloc_, args, args_4, args_5);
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
    pub unsafe fn remove_values(
        this: *mut Self,
        i: u8,
        to_erase: u8,
        alloc_: *mut allocator<pair_const_u32_SmallVector_u8_8>,
    ) {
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
        alloc_: *mut allocator<pair_const_u32_SmallVector_u8_8>,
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
        alloc_: *mut allocator<pair_const_u32_SmallVector_u8_8>,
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
        alloc_: *mut allocator<pair_const_u32_SmallVector_u8_8>,
    ) {
        // We bias the split based on the position being inserted. If we're
        // inserting at the beginning of the left node then bias the split to put
        // more values on the right node. If we're inserting at the end of the
        // right node then bias the split to put more values on the left node.
        if insert_position == Self::start(this) as i32 {
            Self::set_finish(dest, Self::start(dest).wrapping_add(Self::finish(this)).wrapping_sub(1));
        } else if insert_position as usize == Self::kNodeSlots {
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
        let p_1 = Self::mutable_finish(this);
        *p_1 = (*p_1).wrapping_sub(1);
        Self::emplace_value_ed18(Self::parent(this), Self::position(this), alloc_, &mut Self::finish_slot(this));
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
    pub unsafe fn merge(this: *mut Self, src: *mut Self, alloc_: *mut allocator<pair_const_u32_SmallVector_u8_8>) {
        // Move the delimiting value to the left node.
        Self::value_init_42cb(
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
    pub unsafe fn clear_and_delete(mut node: *mut Self, alloc_: *mut allocator<pair_const_u32_SmallVector_u8_8>) {
        if Self::is_leaf(node) {
            Self::value_destroy_n(node, Self::start(node), Self::count(node), alloc_);
            Self::deallocate(Self::LeafSize(Self::max_count(node) as usize), node, alloc_);
            return;
        }
        if Self::count(node) == 0 {
            Self::deallocate(Self::InternalSize(), node, alloc_);
            return;
        }
        // The parent of the root of the subtree we are deleting.
        let delete_root_parent = Self::parent(node);
        // Navigate to the leftmost leaf under node, and then delete upwards.
        while Self::is_internal(node) {
            node = Self::start_child(node);
        }
        // Use `size_type` because `pos` needs to be able to hold `kNodeSlots+1`,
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
                Self::deallocate(Self::LeafSize(Self::max_count(node) as usize), node, alloc_);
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
                Self::deallocate(Self::InternalSize(), node, alloc_);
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
pub struct btree_iterator<Reference, T = *const btree_node_c0b6> {
    /// The node in the tree the iterator is pointing at.
    pub node_: T,
    /// The position within the node of the tree the iterator is pointing at.
    /// NOTE: this is an int rather than a field_type because iterators can point
    /// to invalid positions (such as -1) in certain circumstances.
    pub position_: i32,
    pub _of: std::marker::PhantomData<Reference>,
}

impl<Reference: Copy, T: Copy> btree_iterator<Reference, T> {
    #[inline]
    pub unsafe fn op_assign(this: *mut Self, p1: *mut Self) -> *mut Self {
        (*this).node_ = (*p1).node_;
        (*this).position_ = (*p1).position_;
        this
    }
}

impl btree_iterator<*mut pair_const_u32_SmallVector_u8_8, *mut btree_node_c0b6> {
    #[inline]
    pub unsafe fn container_internal_new_btree_node_c0b6_ptr_fa467(n: *mut btree_node_c0b6) -> Self {
        Self::container_internal_new_btree_node_c0b6_ptr_i32_fe7fa(n, btree_node_c0b6::start(n) as i32)
    }

    #[inline]
    pub unsafe fn container_internal_new_btree_node_c0b6_ptr_i32_fe7fa(n: *mut btree_node_c0b6, p: i32) -> Self {
        _ = btree_iterator_generation_info_disabled::new(if !n.is_null() {
            btree_node_c0b6::generation(n)
        } else {
            !0
        });
        Self { node_: n, position_: p, _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn op_eq(self, other: Self) -> bool {
        self.container_internal_Equals_btree_iterator_d441_const_327f0(<btree_iterator<
            *const pair_const_u32_SmallVector_u8_8,
        >>::new_a783(other))
    }

    #[inline]
    pub unsafe fn container_internal_op_ne_btree_iterator_d441_ref_const_707a1(
        self,
        other: btree_iterator<*const pair_const_u32_SmallVector_u8_8>,
    ) -> bool {
        !self.container_internal_Equals_btree_iterator_d441_const_327f0(other)
    }

    /// Returns n such that n calls to ++other yields *this.
    /// Precondition: n exists.
    #[inline]
    pub unsafe fn container_internal_op_sub_btree_iterator_d441_const_b0e38(
        self,
        other: btree_iterator<*const pair_const_u32_SmallVector_u8_8>,
    ) -> isize {
        if self.node_ as *const btree_node_c0b6 == other.node_ {
            if btree_node_c0b6::is_leaf(self.node_) {
                return self.position_.wrapping_sub(other.position_) as isize;
            }
            if self.position_ == other.position_ {
                return 0;
            }
        }
        self.container_internal_distance_slow_btree_iterator_d441_const_5e57b(other)
    }

    /// Accessors for the key/value the iterator is pointing at.
    #[inline]
    pub unsafe fn container_internal_op_deref_const_e61ba(self) -> *mut pair_const_u32_SmallVector_u8_8 {
        HardeningAssertNonNull_8208(self.node_);
        HardeningAssertGE_i32_i32(self.position_, btree_node_c0b6::start(self.node_) as i32);
        if self.position_ >= btree_node_c0b6::finish(self.node_) as i32 {
            // If this assertion fails, we have tried to dereference an end()
            // iterator.
            HardeningAssert(!self.container_internal_IsEndIterator_const_7f9a0());
            HardeningAssertLT_i32_i32(self.position_, btree_node_c0b6::finish(self.node_) as i32);
        }
        btree_node_c0b6::value(self.node_, self.position_ as u8 as usize)
    }

    #[inline]
    pub unsafe fn op_arrow(self) -> *mut pair_const_u32_SmallVector_u8_8 {
        self.container_internal_op_deref_const_e61ba()
    }

    #[inline]
    pub unsafe fn container_internal_op_inc_4d836(this: *mut Self) -> *mut Self {
        Self::container_internal_increment_b943d(this);
        this
    }

    #[inline]
    pub unsafe fn op_dec(this: *mut Self) -> *mut Self {
        Self::decrement(this);
        this
    }

    /// This SFINAE allows explicit conversions from const_iterator to
    /// iterator, but also avoids hiding the copy constructor.
    /// NOTE: the const_cast is safe because this constructor is only called by
    /// non-const methods and the container owns the nodes.
    #[inline]
    pub unsafe fn new_9a67(other: btree_iterator<*const pair_const_u32_SmallVector_u8_8>) -> Self {
        _ = btree_iterator_generation_info_disabled::new(btree_iterator_generation_info_disabled::generation());
        Self { node_: other.node_ as *mut btree_node_c0b6, position_: other.position_, _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn container_internal_Equals_btree_iterator_d441_const_327f0(
        self,
        other: btree_iterator<*const pair_const_u32_SmallVector_u8_8>,
    ) -> bool {
        HardeningAssert(
            ((self.node_.is_null() && other.node_.is_null()) || (!self.node_.is_null() && !other.node_.is_null()))
                && !c"Comparing default-constructed iterator with non-default-constructed iterator.".as_ptr().is_null(),
        );
        // Note: we use assert instead of ABSL_HARDENING_ASSERT here because this
        // changes the complexity of Equals from O(1) to O(log(N) + log(M)) where
        // N/M are sizes of the containers containing node_/other.node_.
        self.node_ as *const btree_node_c0b6 == other.node_ && self.position_ == other.position_
    }

    #[inline]
    pub unsafe fn container_internal_IsEndIterator_const_7f9a0(self) -> bool {
        if self.position_ != btree_node_c0b6::finish(self.node_) as i32 {
            return false;
        }
        let mut node = self.node_;
        while !btree_node_c0b6::is_root(node) {
            if btree_node_c0b6::position(node) != btree_node_c0b6::finish(btree_node_c0b6::parent(node)) {
                return false;
            }
            node = btree_node_c0b6::parent(node);
        }
        true
    }

    /// Increment/decrement the iterator.
    #[inline]
    pub unsafe fn container_internal_increment_b943d(this: *mut Self) {
        if btree_node_c0b6::is_leaf((*this).node_) && {
            (*this).position_ = (*this).position_.wrapping_add(1);
            (*this).position_
        } < btree_node_c0b6::finish((*this).node_) as i32
        {
            return;
        }
        Self::container_internal_increment_slow_206bf(this);
    }

    #[inline]
    pub unsafe fn decrement(this: *mut Self) {
        if btree_node_c0b6::is_leaf((*this).node_) && {
            (*this).position_ = (*this).position_.wrapping_sub(1);
            (*this).position_
        } >= btree_node_c0b6::start((*this).node_) as i32
        {
            return;
        }
        Self::decrement_slow(this);
    }

    #[inline]
    pub unsafe fn key(self) -> *const u32 { btree_node_c0b6::key(self.node_, self.position_ as usize) }

    //
    // btree_iterator methods

    /// Returns n such that n calls to ++other yields *this.
    /// Precondition: n exists && (this->node_ != other.node_ ||
    /// !this->node_->is_leaf() || this->position_ != other.position_).
    /// Note: the implementation here is based on btree_node::clear_and_delete.
    pub unsafe fn container_internal_distance_slow_btree_iterator_d441_const_5e57b(
        self,
        other: btree_iterator<*const pair_const_u32_SmallVector_u8_8>,
    ) -> isize {
        let begin = other;
        let end = <btree_iterator<*const pair_const_u32_SmallVector_u8_8>>::new_a783(self);
        let mut node = begin.node_;
        // We need to compensate for double counting if begin.node_ is a leaf node.
        let mut count = if btree_node_c0b6::is_leaf(node) { begin.position_.wrapping_neg() } else { 0i32 } as isize;
        // First navigate to the leftmost leaf node past begin.
        if btree_node_c0b6::is_internal(node) {
            count = count.wrapping_add(1);
            node = btree_node_c0b6::child(node, begin.position_.wrapping_add(1) as u8);
        }
        while btree_node_c0b6::is_internal(node) {
            node = btree_node_c0b6::start_child(node);
        }
        // Use `size_type` because `pos` needs to be able to hold `kNodeSlots+1`,
        // which isn't guaranteed to be a valid `field_type`.
        let mut pos = btree_node_c0b6::position(node) as usize;
        let mut parent = btree_node_c0b6::parent(node) as *const btree_node_c0b6;
        loop {
            // In each iteration of the next loop, we count one leaf node and go right.
            loop {
                node = btree_node_c0b6::child(parent, pos as u8);
                if btree_node_c0b6::is_internal(node) {
                    // Navigate to the leftmost leaf under node.
                    while btree_node_c0b6::is_internal(node) {
                        node = btree_node_c0b6::start_child(node);
                    }
                    pos = btree_node_c0b6::position(node) as usize;
                    parent = btree_node_c0b6::parent(node);
                }
                if node == end.node_ {
                    return count.wrapping_add(end.position_ as isize);
                }
                if parent == end.node_ && pos == end.position_ as usize {
                    return count.wrapping_add(btree_node_c0b6::count(node) as isize);
                }
                // +1 is for the next internal node value.
                count = count.wrapping_add((btree_node_c0b6::count(node) as i32 + 1) as isize);
                pos = pos.wrapping_add(1);
                if pos > btree_node_c0b6::finish(parent) as usize {
                    break;
                }
            }
            // Once we've counted all children of parent, go up/right.
            loop {
                node = parent;
                pos = btree_node_c0b6::position(node) as usize;
                parent = btree_node_c0b6::parent(node);
                // -1 because we counted the value at end and shouldn't.
                if parent == end.node_ && pos == end.position_ as usize {
                    return count.wrapping_sub(1);
                }
                pos = pos.wrapping_add(1);
                if pos <= btree_node_c0b6::finish(parent) as usize {
                    break;
                }
            }
        }
    }

    pub unsafe fn container_internal_increment_slow_206bf(this: *mut Self) {
        let mut node = (*this).node_;
        let mut position = (*this).position_;
        if btree_node_c0b6::is_leaf(node) {
            while position == btree_node_c0b6::finish(node) as i32 && !btree_node_c0b6::is_root(node) {
                position = btree_node_c0b6::position(node) as i32;
                node = btree_node_c0b6::parent(node);
            }
            // TODO(ezb): assert we aren't incrementing end() instead of handling.
            if position == btree_node_c0b6::finish(node) as i32 {
                return;
            }
        } else {
            node = btree_node_c0b6::child(node, position.wrapping_add(1) as u8);
            while btree_node_c0b6::is_internal(node) {
                node = btree_node_c0b6::start_child(node);
            }
            position = btree_node_c0b6::start(node) as i32;
        }
        Self::op_assign(this, &mut Self::container_internal_new_btree_node_c0b6_ptr_i32_fe7fa(node, position));
    }

    pub unsafe fn decrement_slow(this: *mut Self) {
        let mut node = (*this).node_;
        let mut position = (*this).position_;
        if btree_node_c0b6::is_leaf(node) {
            while position < btree_node_c0b6::start(node) as i32 && !btree_node_c0b6::is_root(node) {
                position = btree_node_c0b6::position(node) as i32 - 1;
                node = btree_node_c0b6::parent(node);
            }
            // TODO(ezb): assert we aren't decrementing begin() instead of handling.
            if position < btree_node_c0b6::start(node) as i32 {
                return;
            }
        } else {
            node = btree_node_c0b6::child(node, position as u8);
            while btree_node_c0b6::is_internal(node) {
                node = btree_node_c0b6::child(node, btree_node_c0b6::finish(node));
            }
            position = btree_node_c0b6::finish(node) as i32 - 1;
        }
        Self::op_assign(this, &mut Self::container_internal_new_btree_node_c0b6_ptr_i32_fe7fa(node, position));
    }
}

impl btree_iterator<*const pair_const_u32_SmallVector_u8_8> {
    #[inline]
    pub unsafe fn container_internal_new_btree_node_c0b6_ptr_f1013(n: *const btree_node_c0b6) -> Self {
        Self::container_internal_new_btree_node_c0b6_ptr_i32_fb101(n, btree_node_c0b6::start(n) as i32)
    }

    #[inline]
    pub unsafe fn container_internal_new_btree_node_c0b6_ptr_i32_fb101(n: *const btree_node_c0b6, p: i32) -> Self {
        _ = btree_iterator_generation_info_disabled::new(if !n.is_null() {
            btree_node_c0b6::generation(n)
        } else {
            !0
        });
        Self { node_: n, position_: p, _of: std::marker::PhantomData }
    }

    /// NOTE: this SFINAE allows for implicit conversions from iterator to
    /// const_iterator, but it specifically avoids hiding the copy constructor so
    /// that the trivial one will be used when possible.
    #[inline]
    pub unsafe fn new_a783(other: btree_iterator<*mut pair_const_u32_SmallVector_u8_8, *mut btree_node_c0b6>) -> Self {
        Self { node_: other.node_, position_: other.position_, _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn container_internal_op_ne_btree_iterator_d441_ref_const_6a6fd(self, other: Self) -> bool {
        !self.container_internal_Equals_btree_iterator_d441_const_26a0a(other)
    }

    #[inline]
    pub unsafe fn container_internal_op_sub_btree_iterator_d441_const_af95d(self, other: Self) -> isize {
        if self.node_ == other.node_ {
            if btree_node_c0b6::is_leaf(self.node_) {
                return self.position_.wrapping_sub(other.position_) as isize;
            }
            if self.position_ == other.position_ {
                return 0;
            }
        }
        self.container_internal_distance_slow_btree_iterator_d441_const_36c5b(other)
    }

    #[inline]
    pub unsafe fn container_internal_op_deref_const_925f1(self) -> *const pair_const_u32_SmallVector_u8_8 {
        HardeningAssertNonNull_6a61(self.node_);
        HardeningAssertGE_i32_i32(self.position_, btree_node_c0b6::start(self.node_) as i32);
        if self.position_ >= btree_node_c0b6::finish(self.node_) as i32 {
            // If this assertion fails, we have tried to dereference an end()
            // iterator.
            HardeningAssert(!self.container_internal_IsEndIterator_const_f1273());
            HardeningAssertLT_i32_i32(self.position_, btree_node_c0b6::finish(self.node_) as i32);
        }
        btree_node_c0b6::value_const(self.node_, self.position_ as u8 as usize)
    }

    #[inline]
    pub unsafe fn container_internal_op_inc_a5053(this: *mut Self) -> *mut Self {
        Self::container_internal_increment_bbc93(this);
        this
    }

    #[inline]
    pub unsafe fn container_internal_Equals_btree_iterator_d441_const_26a0a(self, other: Self) -> bool {
        HardeningAssert(
            ((self.node_.is_null() && other.node_.is_null()) || (!self.node_.is_null() && !other.node_.is_null()))
                && !c"Comparing default-constructed iterator with non-default-constructed iterator.".as_ptr().is_null(),
        );
        // Note: we use assert instead of ABSL_HARDENING_ASSERT here because this
        // changes the complexity of Equals from O(1) to O(log(N) + log(M)) where
        // N/M are sizes of the containers containing node_/other.node_.
        self.node_ == other.node_ && self.position_ == other.position_
    }

    #[inline]
    pub unsafe fn container_internal_IsEndIterator_const_f1273(self) -> bool {
        if self.position_ != btree_node_c0b6::finish(self.node_) as i32 {
            return false;
        }
        let mut node = self.node_;
        while !btree_node_c0b6::is_root(node) {
            if btree_node_c0b6::position(node) != btree_node_c0b6::finish(btree_node_c0b6::parent(node)) {
                return false;
            }
            node = btree_node_c0b6::parent(node);
        }
        true
    }

    #[inline]
    pub unsafe fn container_internal_increment_bbc93(this: *mut Self) {
        if btree_node_c0b6::is_leaf((*this).node_) && {
            (*this).position_ = (*this).position_.wrapping_add(1);
            (*this).position_
        } < btree_node_c0b6::finish((*this).node_) as i32
        {
            return;
        }
        Self::container_internal_increment_slow_a64b7(this);
    }

    pub unsafe fn container_internal_distance_slow_btree_iterator_d441_const_36c5b(self, other: Self) -> isize {
        let begin = other;
        let end = self;
        let mut node = begin.node_;
        // We need to compensate for double counting if begin.node_ is a leaf node.
        let mut count = if btree_node_c0b6::is_leaf(node) { begin.position_.wrapping_neg() } else { 0i32 } as isize;
        // First navigate to the leftmost leaf node past begin.
        if btree_node_c0b6::is_internal(node) {
            count = count.wrapping_add(1);
            node = btree_node_c0b6::child(node, begin.position_.wrapping_add(1) as u8);
        }
        while btree_node_c0b6::is_internal(node) {
            node = btree_node_c0b6::start_child(node);
        }
        // Use `size_type` because `pos` needs to be able to hold `kNodeSlots+1`,
        // which isn't guaranteed to be a valid `field_type`.
        let mut pos = btree_node_c0b6::position(node) as usize;
        let mut parent = btree_node_c0b6::parent(node) as *const btree_node_c0b6;
        loop {
            // In each iteration of the next loop, we count one leaf node and go right.
            loop {
                node = btree_node_c0b6::child(parent, pos as u8);
                if btree_node_c0b6::is_internal(node) {
                    // Navigate to the leftmost leaf under node.
                    while btree_node_c0b6::is_internal(node) {
                        node = btree_node_c0b6::start_child(node);
                    }
                    pos = btree_node_c0b6::position(node) as usize;
                    parent = btree_node_c0b6::parent(node);
                }
                if node == end.node_ {
                    return count.wrapping_add(end.position_ as isize);
                }
                if parent == end.node_ && pos == end.position_ as usize {
                    return count.wrapping_add(btree_node_c0b6::count(node) as isize);
                }
                // +1 is for the next internal node value.
                count = count.wrapping_add((btree_node_c0b6::count(node) as i32 + 1) as isize);
                pos = pos.wrapping_add(1);
                if pos > btree_node_c0b6::finish(parent) as usize {
                    break;
                }
            }
            // Once we've counted all children of parent, go up/right.
            loop {
                node = parent;
                pos = btree_node_c0b6::position(node) as usize;
                parent = btree_node_c0b6::parent(node);
                // -1 because we counted the value at end and shouldn't.
                if parent == end.node_ && pos == end.position_ as usize {
                    return count.wrapping_sub(1);
                }
                pos = pos.wrapping_add(1);
                if pos <= btree_node_c0b6::finish(parent) as usize {
                    break;
                }
            }
        }
    }

    pub unsafe fn container_internal_increment_slow_a64b7(this: *mut Self) {
        let mut node = (*this).node_;
        let mut position = (*this).position_;
        if btree_node_c0b6::is_leaf(node) {
            while position == btree_node_c0b6::finish(node) as i32 && !btree_node_c0b6::is_root(node) {
                position = btree_node_c0b6::position(node) as i32;
                node = btree_node_c0b6::parent(node);
            }
            // TODO(ezb): assert we aren't incrementing end() instead of handling.
            if position == btree_node_c0b6::finish(node) as i32 {
                return;
            }
        } else {
            node = btree_node_c0b6::child(node, position.wrapping_add(1) as u8);
            while btree_node_c0b6::is_internal(node) {
                node = btree_node_c0b6::start_child(node);
            }
            position = btree_node_c0b6::start(node) as i32;
        }
        Self::op_assign(this, &mut Self::container_internal_new_btree_node_c0b6_ptr_i32_fb101(node, position));
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct btree_9e70 {
    pub root_: *mut btree_node_c0b6,
    /// A pointer to the rightmost node. Note that the leftmost node is stored as
    /// the root's parent. We use compressed tuple in order to save space because
    /// key_compare and allocator_type are usually empty.
    pub rightmost_: CompressedTuple_checked_compare_acec,
    /// Number of values.
    pub size_: usize,
}

/// We use a static empty node for the root/leftmost/rightmost of empty btrees
/// in order to avoid branching in begin()/end().
#[repr(C)]
#[derive(Clone, Copy)]
pub struct btree_9e70_EmptyNodeType {
    pub parent: *mut btree_node_c0b6,
    pub position: u8,
    pub start: u8,
    pub finish: u8,
    /// max_count must be != kInternalNodeMaxCount (so that this node is regarded
    /// as a leaf node). max_count() is never called when the tree is empty.
    pub max_count: u8,
}

impl btree_9e70 {
    #[inline]
    pub unsafe fn EmptyNode() -> *mut btree_node_c0b6 { btree_9e70_EmptyNode_empty_node.p() as *mut btree_node_c0b6 }

    #[inline]
    pub unsafe fn new(
        comp: key_compare_adapter_less_u32_u32_checked_compare,
        alloc_: allocator<pair_const_u32_SmallVector_u8_8>,
    ) -> Self {
        Self {
            root_: Self::EmptyNode(),
            rightmost_: CompressedTuple_checked_compare_acec::new_03f2(comp, alloc_, Self::EmptyNode()),
            size_: 0,
        }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        // Put static_asserts in destructor to avoid triggering them before the type
        // is complete.
        Self::clear(this);
    }

    #[inline]
    pub unsafe fn begin(this: *const Self) -> btree_iterator<*const pair_const_u32_SmallVector_u8_8> {
        <btree_iterator<*const pair_const_u32_SmallVector_u8_8>>::container_internal_new_btree_node_c0b6_ptr_f1013(
            Self::leftmost(this),
        )
    }

    #[inline]
    pub unsafe fn end(this: *mut Self) -> btree_iterator<*mut pair_const_u32_SmallVector_u8_8, *mut btree_node_c0b6> {
        btree_iterator::<*mut pair_const_u32_SmallVector_u8_8, *mut btree_node_c0b6>::container_internal_new_btree_node_c0b6_ptr_i32_fe7fa(Self::rightmost(this), btree_node_c0b6::finish(Self::rightmost(this)) as i32)
    }

    #[inline]
    pub unsafe fn end_const(this: *const Self) -> btree_iterator<*const pair_const_u32_SmallVector_u8_8> {
        <btree_iterator<*const pair_const_u32_SmallVector_u8_8>>::container_internal_new_btree_node_c0b6_ptr_i32_fb101(
            Self::rightmost_const(this),
            btree_node_c0b6::finish(Self::rightmost_const(this)) as i32,
        )
    }

    /// Finds the first element whose key is greater than `key`.
    #[inline]
    pub unsafe fn upper_bound_u32(
        this: *mut Self,
        key: *const u32,
    ) -> btree_iterator<*mut pair_const_u32_SmallVector_u8_8, *mut btree_node_c0b6> {
        Self::internal_end(this, Self::internal_upper_bound_u32(this, key))
    }

    #[inline]
    pub unsafe fn equal_range_u32_const(this: *const Self, key: *const u32) -> pair_4c4b {
        pair_4c4b::new_0a61(&mut Self::equal_range_u32(this as *mut Self, key))
    }

    #[inline]
    pub unsafe fn key_comp(this: *const Self) -> *const key_compare_adapter_less_u32_u32_checked_compare {
        CompressedTuple_checked_compare_acec::get_0(&raw const (*this).rightmost_)
    }

    #[inline]
    pub unsafe fn compare_keys_u32_u32(this: *const Self, a: u32, b: u32) -> bool {
        key_compare_adapter_less_u32_u32_checked_compare::call_u32_u32_0(Self::key_comp(this), a, b)
    }

    /// Size routines.
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { (*this).size_ }

    #[inline]
    pub unsafe fn empty(this: *const Self) -> bool { (*this).size_ == 0 }

    /// Internal accessor routines.
    #[inline]
    pub unsafe fn root(this: *mut Self) -> *mut btree_node_c0b6 { (*this).root_ }

    #[inline]
    pub unsafe fn root_const(this: *const Self) -> *const btree_node_c0b6 { (*this).root_ }

    #[inline]
    pub unsafe fn mutable_root(this: *mut Self) -> *mut *mut btree_node_c0b6 { &raw mut (*this).root_ }

    #[inline]
    pub unsafe fn rightmost(this: *mut Self) -> *mut btree_node_c0b6 {
        *CompressedTuple_checked_compare_acec::get_2(&raw mut (*this).rightmost_)
    }

    #[inline]
    pub unsafe fn rightmost_const(this: *const Self) -> *const btree_node_c0b6 {
        *CompressedTuple_checked_compare_acec::get_2_const(&raw const (*this).rightmost_)
    }

    #[inline]
    pub unsafe fn mutable_rightmost(this: *mut Self) -> *mut *mut btree_node_c0b6 {
        CompressedTuple_checked_compare_acec::get_2(&raw mut (*this).rightmost_)
    }

    #[inline]
    pub unsafe fn leftmost(this: *const Self) -> *const btree_node_c0b6 {
        btree_node_c0b6::parent(Self::root_const(this))
    }

    /// Allocator routines.
    #[inline]
    pub unsafe fn mutable_allocator(this: *mut Self) -> *mut allocator<pair_const_u32_SmallVector_u8_8> {
        CompressedTuple_checked_compare_acec::get_1(&raw mut (*this).rightmost_)
    }

    /// Allocates a correctly aligned node of at least size bytes using the
    /// allocator.
    #[inline]
    pub unsafe fn allocate(this: *mut Self, size: usize) -> *mut btree_node_c0b6 {
        Allocate::<pair_const_u32_SmallVector_u8_8, AlignedType<8>>(Self::mutable_allocator(this), size)
            as *mut btree_node_c0b6
    }

    /// Node creation/deletion routines.
    #[inline]
    pub unsafe fn new_internal_node(
        this: *mut Self,
        position: u8,
        parent: *mut btree_node_c0b6,
    ) -> *mut btree_node_c0b6 {
        let n = Self::allocate(this, btree_node_c0b6::InternalSize());
        btree_node_c0b6::init_internal(n, position, parent);
        n
    }

    #[inline]
    pub unsafe fn new_leaf_node(this: *mut Self, position: u8, parent: *mut btree_node_c0b6) -> *mut btree_node_c0b6 {
        let n = Self::allocate(this, btree_node_c0b6::LeafSize(btree_node_c0b6::kNodeSlots));
        btree_node_c0b6::init_leaf(n, position, Self::kNodeSlots as u8, parent);
        n
    }

    #[inline]
    pub unsafe fn new_leaf_root_node(this: *mut Self, max_count: u8) -> *mut btree_node_c0b6 {
        let n = Self::allocate(this, btree_node_c0b6::LeafSize(max_count as usize));
        btree_node_c0b6::init_leaf(n, /* position= */ 0, max_count, /* parent= */ n);
        n
    }

    #[inline]
    pub unsafe fn internal_end(
        this: *mut Self,
        iter: btree_iterator<*mut pair_const_u32_SmallVector_u8_8, *mut btree_node_c0b6>,
    ) -> btree_iterator<*mut pair_const_u32_SmallVector_u8_8, *mut btree_node_c0b6> {
        if !iter.node_.is_null() { iter } else { Self::end(this) }
    }

    #[inline]
    pub unsafe fn internal_end_btree_iterator_d441(
        this: *const Self,
        iter: btree_iterator<*const pair_const_u32_SmallVector_u8_8>,
    ) -> btree_iterator<*const pair_const_u32_SmallVector_u8_8> {
        if !iter.node_.is_null() { iter } else { Self::end_const(this) }
    }

    /// Finds the first element whose key is not less than `key` and also returns
    /// whether that element is equal to `key`.
    pub unsafe fn lower_bound_equal_u32(this: *const Self, key: *const u32) -> pair_f35a {
        let res = Self::internal_lower_bound_u32(this, key);
        let lower = btree_iterator::<*mut pair_const_u32_SmallVector_u8_8, *mut btree_node_c0b6>::new_9a67(
            Self::internal_end_btree_iterator_d441(
                this,
                <btree_iterator<*const pair_const_u32_SmallVector_u8_8>>::new_a783(res.value),
            ),
        );
        let equal: bool = if SearchResult_717f::HasMatch() {
            SearchResult_717f::IsEq()
        } else {
            lower.container_internal_op_ne_btree_iterator_d441_ref_const_707a1(Self::end_const(this))
                && !Self::compare_keys_u32_u32(this, *key, *lower.key())
        };
        pair_f35a::__Cr_new_T_T_141_d5787(lower, equal)
    }

    /// Finds the range of values which compare equal to key. The first member of
    /// the returned pair is equal to lower_bound(key). The second member of the
    /// pair is equal to upper_bound(key).
    pub unsafe fn equal_range_u32(this: *mut Self, key: *const u32) -> pair_c891 {
        let lower_and_equal = Self::lower_bound_equal_u32(this, key);
        let lower = lower_and_equal.first;
        if !lower_and_equal.second {
            return pair_c891::__Cr_new_T_T_141_d5787(lower, lower);
        }
        let next = next_cc47(lower, 1);
        if !common_params_u32_less_u32_c08a::can_have_multiple_equivalent_keys_u32() {
            // The next iterator after lower must point to a key greater than `key`.
            // Note: if this assert fails, then it may indicate that the comparator does
            // not meet the equivalence requirements for Compare
            // (see https://en.cppreference.com/w/cpp/named_req/Compare).
            return pair_c891::__Cr_new_T_T_141_d5787(lower, next);
        }
        // Try once more to avoid the call to upper_bound() if there's only one
        // equivalent key. This should prevent all calls to upper_bound() in cases of
        // unique-containers with heterogeneous comparators in which all comparison
        // operators have the same equivalence classes.
        if next.op_eq(Self::end(this)) || Self::compare_keys_u32_u32(this, *key, *next.key()) {
            return pair_c891::__Cr_new_T_T_141_d5787(lower, next);
        }
        // In this case, we need to call upper_bound() to avoid worst case O(N)
        // behavior if we were to iterate over equal keys.
        pair_c891::__Cr_new_T_T_155_a811d(lower, Self::upper_bound_u32(this, key))
    }

    /// Inserts a value into the btree only if it does not already exist. The
    /// boolean return value indicates whether insertion succeeded or failed.
    /// Requirement: if `key` already exists in the btree, does not consume `args`.
    /// Requirement: `key` is never referenced after consuming `args`.
    pub unsafe fn insert_unique_u32_f88a(
        this: *mut Self,
        key: *const u32,
        args: *const piecewise_construct_t,
        args_3: *mut __Cr_tuple_39ed7<*const u32>,
        args_4: *mut __Cr_tuple_ae173,
    ) -> pair_f35a {
        if Self::empty(this) {
            let v_1 = Self::new_leaf_root_node(this, 1);
            let p_2 = Self::mutable_rightmost(this);
            *p_2 = v_1;
            *Self::mutable_root(this) = *p_2;
        }
        let res = Self::internal_locate_u32(this, key);
        let iter = res.value;
        if SearchResult_717f::HasMatch() {
            if SearchResult_717f::IsEq() {
                // The key already exists in the tree, do nothing.
                return pair_f35a::__Cr_new_T_T_155_a811d(iter, false);
            }
        } else {
            let last = Self::internal_last_cd79(iter);
            if !last.node_.is_null() && !Self::compare_keys_u32_u32(this, *key, *last.key()) {
                // The key already exists in the tree, do nothing.
                return pair_f35a::__Cr_new_T_T_155_a811d(last, false);
            }
        }
        pair_f35a::__Cr_new_T_T_155_a811d(Self::internal_emplace_e688(this, iter, args, args_3, args_4), true)
    }

    pub unsafe fn insert_unique_u32_2bf9(
        this: *mut Self,
        key: *const u32,
        args: *const piecewise_construct_t,
        args_3: *mut __Cr_tuple_39ed7<*mut u32>,
        args_4: *mut __Cr_tuple_ae173,
    ) -> pair_f35a {
        if Self::empty(this) {
            let v_1 = Self::new_leaf_root_node(this, 1);
            let p_2 = Self::mutable_rightmost(this);
            *p_2 = v_1;
            *Self::mutable_root(this) = *p_2;
        }
        let res = Self::internal_locate_u32(this, key);
        let iter = res.value;
        if SearchResult_717f::HasMatch() {
            if SearchResult_717f::IsEq() {
                // The key already exists in the tree, do nothing.
                return pair_f35a::__Cr_new_T_T_155_a811d(iter, false);
            }
        } else {
            let last = Self::internal_last_cd79(iter);
            if !last.node_.is_null() && !Self::compare_keys_u32_u32(this, *key, *last.key()) {
                // The key already exists in the tree, do nothing.
                return pair_f35a::__Cr_new_T_T_155_a811d(last, false);
            }
        }
        pair_f35a::__Cr_new_T_T_155_a811d(Self::internal_emplace_f868(this, iter, args, args_3, args_4), true)
    }

    /// Erase the specified iterator from the btree. The iterator must be valid
    /// (i.e. not equal to end()).  Return an iterator pointing to the node after
    /// the one that was erased (or end() if none exists).
    /// Requirement: does not read the value at `*iter`.
    pub unsafe fn erase(
        this: *mut Self,
        mut iter: btree_iterator<*mut pair_const_u32_SmallVector_u8_8, *mut btree_node_c0b6>,
    ) -> btree_iterator<*mut pair_const_u32_SmallVector_u8_8, *mut btree_node_c0b6> {
        btree_node_c0b6::value_destroy(iter.node_, iter.position_ as u8, Self::mutable_allocator(this));
        let internal_delete = btree_node_c0b6::is_internal(iter.node_);
        if internal_delete {
            // Deletion of a value on an internal node. First, transfer the largest
            // value from our left child here, then erase/rebalance from that position.
            // We can get to the largest value from our left child by decrementing iter.
            let internal_iter = iter;
            btree_iterator::<*mut pair_const_u32_SmallVector_u8_8, *mut btree_node_c0b6>::op_dec(&raw mut iter);
            btree_node_c0b6::transfer_usize(
                internal_iter.node_,
                internal_iter.position_ as usize,
                iter.position_ as usize,
                iter.node_,
                Self::mutable_allocator(this),
            );
        } else {
            // Shift values after erased position in leaf. In the internal case, we
            // don't need to do this because the leaf position is the end of the node.
            let transfer_from = iter.position_.wrapping_add(1) as u8;
            let num_to_transfer = btree_node_c0b6::finish(iter.node_).wrapping_sub(transfer_from);
            btree_node_c0b6::transfer_n(
                iter.node_,
                num_to_transfer as usize,
                iter.position_ as usize,
                transfer_from as usize,
                iter.node_,
                Self::mutable_allocator(this),
            );
        }
        // Update node finish and container size.
        btree_node_c0b6::set_finish(iter.node_, btree_node_c0b6::finish(iter.node_).wrapping_sub(1));
        (*this).size_ = (*this).size_.wrapping_sub(1);
        // We want to return the next value after the one we just erased. If we
        // erased from an internal node (internal_delete == true), then the next
        // value is ++(++iter). If we erased from a leaf node (internal_delete ==
        // false) then the next value is ++iter. Note that ++iter may point to an
        // internal node and the value in the internal node may move to a leaf node
        // (iter.node_) when rebalancing is performed at the leaf level.

        let mut res = Self::rebalance_after_delete(this, iter);
        // If we erased from an internal node, advance the iterator.
        if internal_delete {
            btree_iterator::<*mut pair_const_u32_SmallVector_u8_8, *mut btree_node_c0b6>::container_internal_op_inc_4d836(&raw mut res);
        }
        res
    }

    /// Deletion helper routines.
    pub unsafe fn rebalance_after_delete(
        this: *mut Self,
        mut iter: btree_iterator<*mut pair_const_u32_SmallVector_u8_8, *mut btree_node_c0b6>,
    ) -> btree_iterator<*mut pair_const_u32_SmallVector_u8_8, *mut btree_node_c0b6> {
        // Merge/rebalance as we walk back up the tree.
        let mut res = iter;
        let mut first_iteration = true;
        loop {
            if iter.node_ == Self::root(this) {
                Self::try_shrink(this);
                if Self::empty(this) {
                    return Self::end(this);
                }
                break;
            }
            if btree_node_c0b6::count(iter.node_) as u32 >= Self::kMinNodeValues {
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
            iter.position_ = btree_node_c0b6::position(iter.node_) as i32;
            iter.node_ = btree_node_c0b6::parent(iter.node_);
        }
        // Adjust our return value. If we're pointing at the end of a node, advance
        // the iterator.
        if res.position_ == btree_node_c0b6::finish(res.node_) as i32 {
            res.position_ = btree_node_c0b6::finish(res.node_) as i32 - 1;
            btree_iterator::<*mut pair_const_u32_SmallVector_u8_8, *mut btree_node_c0b6>::container_internal_op_inc_4d836(&raw mut res);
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
        mut begin: btree_iterator<*mut pair_const_u32_SmallVector_u8_8, *mut btree_node_c0b6>,
        end: btree_iterator<*mut pair_const_u32_SmallVector_u8_8, *mut btree_node_c0b6>,
    ) -> pair_usize_158c {
        let count = end.container_internal_op_sub_btree_iterator_d441_const_b0e38(<btree_iterator<
            *const pair_const_u32_SmallVector_u8_8,
        >>::new_a783(begin)) as usize;
        if count == 0 {
            return pair_usize_158c::__Cr_new_i32_ref_T_155_16bd7(0, begin);
        }
        if count == (*this).size_ {
            Self::clear(this);
            return pair_usize_158c::__Cr_new_T_T_155_a811d(count, Self::end(this));
        }
        if begin.node_ == end.node_ {
            btree_node_c0b6::remove_values(
                begin.node_,
                begin.position_ as u8,
                end.position_.wrapping_sub(begin.position_) as u8,
                Self::mutable_allocator(this),
            );
            (*this).size_ = (*this).size_.wrapping_sub(count);
            let a_2 = Self::rebalance_after_delete(this, begin);
            return pair_usize_158c::__Cr_new_T_T_155_a811d(count, a_2);
        }
        let target_size = (*this).size_.wrapping_sub(count);
        while (*this).size_ > target_size {
            if btree_node_c0b6::is_leaf(begin.node_) {
                let remaining_to_erase = (*this).size_.wrapping_sub(target_size);
                let remaining_in_node =
                    (btree_node_c0b6::finish(begin.node_) as i32).wrapping_sub(begin.position_) as usize;
                let to_erase = remaining_to_erase.min(remaining_in_node) as u8;
                btree_node_c0b6::remove_values(
                    begin.node_,
                    begin.position_ as u8,
                    to_erase,
                    Self::mutable_allocator(this),
                );
                (*this).size_ = (*this).size_.wrapping_sub(to_erase as usize);
                begin = Self::rebalance_after_delete(this, begin);
            } else {
                begin = Self::erase(this, begin);
            }
        }
        pair_usize_158c::__Cr_new_T_T_155_a811d(count, begin)
    }

    /// Clear the btree, deleting all of the values it contains.
    pub unsafe fn clear(this: *mut Self) {
        if !Self::empty(this) {
            btree_node_c0b6::clear_and_delete(Self::root(this), Self::mutable_allocator(this));
        }
        let p_1 = Self::mutable_rightmost(this);
        *p_1 = Self::EmptyNode();
        *Self::mutable_root(this) = *p_1;
        (*this).size_ = 0;
    }

    /// Rebalances or splits the node iter points to.
    pub unsafe fn rebalance_or_split(
        this: *mut Self,
        iter: *mut btree_iterator<*mut pair_const_u32_SmallVector_u8_8, *mut btree_node_c0b6>,
    ) {
        let node = &raw mut (*iter).node_;
        let insert_position = &raw mut (*iter).position_;
        // First try to make room on the node by rebalancing.
        let mut parent = btree_node_c0b6::parent(*node);
        if *node != Self::root(this) {
            if btree_node_c0b6::position(*node) > btree_node_c0b6::start(parent) {
                // Try rebalancing with our left sibling.
                let left = btree_node_c0b6::child(parent, btree_node_c0b6::position(*node).wrapping_sub(1));
                if (btree_node_c0b6::count(left) as u32) < Self::kNodeSlots {
                    // We bias rebalancing based on the position being inserted. If we're
                    // inserting at the end of the right node then we bias rebalancing to
                    // fill up the left node.
                    let mut to_move = (Self::kNodeSlots.wrapping_sub(btree_node_c0b6::count(left) as u32)
                        / (1 + ((*insert_position as u8 as u32) < Self::kNodeSlots) as i32) as u32)
                        as u8;
                    to_move = to_move.max(1);
                    if *insert_position as u8 as i32 - to_move as i32 >= btree_node_c0b6::start(*node) as i32
                        || (btree_node_c0b6::count(left) as u32).wrapping_add(to_move as u32) < Self::kNodeSlots
                    {
                        btree_node_c0b6::rebalance_right_to_left(left, to_move, *node, Self::mutable_allocator(this));
                        *insert_position = *insert_position as u8 as i32 - to_move as i32;
                        if *insert_position < btree_node_c0b6::start(*node) as i32 {
                            *insert_position =
                                (*insert_position).wrapping_add(btree_node_c0b6::count(left) as i32).wrapping_add(1);
                            *node = left;
                        }
                        return;
                    }
                }
            }
            if btree_node_c0b6::position(*node) < btree_node_c0b6::finish(parent) {
                // Try rebalancing with our right sibling.
                let right = btree_node_c0b6::child(parent, btree_node_c0b6::position(*node).wrapping_add(1));
                if (btree_node_c0b6::count(right) as u32) < Self::kNodeSlots {
                    // We bias rebalancing based on the position being inserted. If we're
                    // inserting at the beginning of the left node then we bias rebalancing
                    // to fill up the right node.
                    let mut to_move = (Self::kNodeSlots.wrapping_sub(btree_node_c0b6::count(right) as u32)
                        / (1 + (*insert_position > btree_node_c0b6::start(*node) as i32) as i32) as u32)
                        as u8;
                    to_move = to_move.max(1);
                    if *insert_position as u8 as i32 <= btree_node_c0b6::finish(*node) as i32 - to_move as i32
                        || (btree_node_c0b6::count(right) as u32).wrapping_add(to_move as u32) < Self::kNodeSlots
                    {
                        btree_node_c0b6::rebalance_left_to_right(*node, to_move, right, Self::mutable_allocator(this));
                        if *insert_position > btree_node_c0b6::finish(*node) as i32 {
                            *insert_position =
                                (*insert_position).wrapping_sub(btree_node_c0b6::count(*node) as i32).wrapping_sub(1);
                            *node = right;
                        }
                        return;
                    }
                }
            }
            // Rebalancing failed, make sure there is room on the parent node for a new
            // value.
            if btree_node_c0b6::count(parent) as u32 == Self::kNodeSlots {
                let mut parent_iter = btree_iterator::<*mut pair_const_u32_SmallVector_u8_8, *mut btree_node_c0b6>::container_internal_new_btree_node_c0b6_ptr_i32_fe7fa(parent, btree_node_c0b6::position(*node) as i32);
                Self::rebalance_or_split(this, &raw mut parent_iter);
                parent = btree_node_c0b6::parent(*node);
            }
        } else {
            // Rebalancing not possible because this is the root node.
            // Create a new root node and set the current root node as the child of the
            // new root.
            parent = Self::new_internal_node(this, /* position= */ 0, parent);
            btree_node_c0b6::set_generation(parent, btree_node_c0b6::generation(Self::root(this)));
            btree_node_c0b6::init_child(parent, btree_node_c0b6::start(parent), *node);
            *Self::mutable_root(this) = parent;
            // If the former root was a leaf node, then it's now the rightmost node.
        }
        // Split the node.
        let split_node: *mut btree_node_c0b6;
        if btree_node_c0b6::is_leaf(*node) {
            split_node = Self::new_leaf_node(this, btree_node_c0b6::position(*node).wrapping_add(1), parent);
            btree_node_c0b6::split(*node, *insert_position, split_node, Self::mutable_allocator(this));
            if Self::rightmost(this) == *node {
                *Self::mutable_rightmost(this) = split_node;
            }
        } else {
            split_node = Self::new_internal_node(this, btree_node_c0b6::position(*node).wrapping_add(1), parent);
            btree_node_c0b6::split(*node, *insert_position, split_node, Self::mutable_allocator(this));
        }
        if *insert_position > btree_node_c0b6::finish(*node) as i32 {
            *insert_position = (*insert_position).wrapping_sub(btree_node_c0b6::count(*node) as i32).wrapping_sub(1);
            *node = split_node;
        }
    }

    /// Merges the values of left, right and the delimiting key on their parent
    /// onto left, removing the delimiting key and deleting right.
    pub unsafe fn merge_nodes(this: *mut Self, left: *mut btree_node_c0b6, right: *mut btree_node_c0b6) {
        btree_node_c0b6::merge(left, right, Self::mutable_allocator(this));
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
        iter: *mut btree_iterator<*mut pair_const_u32_SmallVector_u8_8, *mut btree_node_c0b6>,
    ) -> bool {
        let parent = btree_node_c0b6::parent((*iter).node_);
        if btree_node_c0b6::position((*iter).node_) > btree_node_c0b6::start(parent) {
            // Try merging with our left sibling.
            let left = btree_node_c0b6::child(parent, btree_node_c0b6::position((*iter).node_).wrapping_sub(1));
            if 1 + btree_node_c0b6::count(left) as u32 + btree_node_c0b6::count((*iter).node_) as u32
                <= Self::kNodeSlots
            {
                (*iter).position_ = (*iter).position_.wrapping_add(1 + btree_node_c0b6::count(left) as i32);
                Self::merge_nodes(this, left, (*iter).node_);
                (*iter).node_ = left;
                return true;
            }
        }
        if btree_node_c0b6::position((*iter).node_) < btree_node_c0b6::finish(parent) {
            // Try merging with our right sibling.
            let right = btree_node_c0b6::child(parent, btree_node_c0b6::position((*iter).node_).wrapping_add(1));
            if 1 + btree_node_c0b6::count((*iter).node_) as u32 + btree_node_c0b6::count(right) as u32
                <= Self::kNodeSlots
            {
                Self::merge_nodes(this, (*iter).node_, right);
                return true;
            }
            // Try rebalancing with our right sibling. We don't perform rebalancing if
            // we deleted the first element from iter->node_ and the node is not
            // empty. This is a small optimization for the common pattern of deleting
            // from the front of the tree.
            if btree_node_c0b6::count(right) as u32 > Self::kMinNodeValues
                && (btree_node_c0b6::count((*iter).node_) == 0
                    || (*iter).position_ > btree_node_c0b6::start((*iter).node_) as i32)
            {
                let mut to_move =
                    ((btree_node_c0b6::count(right) as i32 - btree_node_c0b6::count((*iter).node_) as i32) / 2) as u8;
                to_move = to_move.min(btree_node_c0b6::count(right).wrapping_sub(1));
                btree_node_c0b6::rebalance_right_to_left((*iter).node_, to_move, right, Self::mutable_allocator(this));
                return false;
            }
        }
        if btree_node_c0b6::position((*iter).node_) > btree_node_c0b6::start(parent) {
            // Try rebalancing with our left sibling. We don't perform rebalancing if
            // we deleted the last element from iter->node_ and the node is not
            // empty. This is a small optimization for the common pattern of deleting
            // from the back of the tree.
            let left = btree_node_c0b6::child(parent, btree_node_c0b6::position((*iter).node_).wrapping_sub(1));
            if btree_node_c0b6::count(left) as u32 > Self::kMinNodeValues
                && (btree_node_c0b6::count((*iter).node_) == 0
                    || (*iter).position_ < btree_node_c0b6::finish((*iter).node_) as i32)
            {
                let mut to_move =
                    ((btree_node_c0b6::count(left) as i32 - btree_node_c0b6::count((*iter).node_) as i32) / 2) as u8;
                to_move = to_move.min(btree_node_c0b6::count(left).wrapping_sub(1));
                btree_node_c0b6::rebalance_left_to_right(left, to_move, (*iter).node_, Self::mutable_allocator(this));
                (*iter).position_ = (*iter).position_.wrapping_add(to_move as i32);
                return false;
            }
        }
        false
    }

    /// Tries to shrink the height of the tree by 1.
    pub unsafe fn try_shrink(this: *mut Self) {
        let orig_root = Self::root(this);
        if btree_node_c0b6::count(orig_root) > 0 {
            return;
        }
        // Deleted the last item on the root node, shrink the height of the tree.
        if btree_node_c0b6::is_leaf(orig_root) {
            let p_1 = Self::mutable_rightmost(this);
            *p_1 = Self::EmptyNode();
            *Self::mutable_root(this) = *p_1;
        } else {
            let child = btree_node_c0b6::start_child(orig_root);
            btree_node_c0b6::make_root(child);
            *Self::mutable_root(this) = child;
        }
        btree_node_c0b6::clear_and_delete(orig_root, Self::mutable_allocator(this));
    }

    /// Returns an iterator pointing to the first value >= the value "iter" is
    /// pointing at. Note that "iter" might be pointing to an invalid location such
    /// as iter.position_ == iter.node_->finish(). This routine simply moves iter
    /// up in the tree to a valid location. Requires: iter.node_ is non-null.
    #[inline]
    pub unsafe fn internal_last_cd79(
        mut iter: btree_iterator<*mut pair_const_u32_SmallVector_u8_8, *mut btree_node_c0b6>,
    ) -> btree_iterator<*mut pair_const_u32_SmallVector_u8_8, *mut btree_node_c0b6> {
        while iter.position_ == btree_node_c0b6::finish(iter.node_) as i32 {
            iter.position_ = btree_node_c0b6::position(iter.node_) as i32;
            iter.node_ = btree_node_c0b6::parent(iter.node_);
            if btree_node_c0b6::is_leaf(iter.node_) {
                iter.node_ = std::ptr::null_mut::<btree_node_c0b6>();
                break;
            }
        }
        iter
    }

    /// Emplaces a value into the btree immediately before iter. Requires that
    /// key(v) <= iter.key() and (--iter).key() <= key(v).
    #[inline]
    pub unsafe fn internal_emplace_e688(
        this: *mut Self,
        mut iter: btree_iterator<*mut pair_const_u32_SmallVector_u8_8, *mut btree_node_c0b6>,
        args: *const piecewise_construct_t,
        args_3: *mut __Cr_tuple_39ed7<*const u32>,
        args_4: *mut __Cr_tuple_ae173,
    ) -> btree_iterator<*mut pair_const_u32_SmallVector_u8_8, *mut btree_node_c0b6> {
        if btree_node_c0b6::is_internal(iter.node_) {
            // We can't insert on an internal node. Instead, we'll insert after the
            // previous value which is guaranteed to be on a leaf node.
            btree_iterator::<*mut pair_const_u32_SmallVector_u8_8, *mut btree_node_c0b6>::op_dec(&raw mut iter);
            iter.position_ = iter.position_.wrapping_add(1);
        }
        let max_count = btree_node_c0b6::max_count(iter.node_);
        let mut alloc_ = Self::mutable_allocator(this);
        let transfer_and_delete = btree_internal_emplace_Lambda_2932::<__Cr_tuple_39ed7<*const u32>> {
            alloc_: &raw mut alloc_,
            _of: std::marker::PhantomData,
        };
        let replace_leaf_root_node = btree_internal_emplace_Lambda_2941::<__Cr_tuple_39ed7<*const u32>> {
            iter: &raw mut iter,
            this_: this,
            transfer_and_delete: &raw const transfer_and_delete,
            _of: std::marker::PhantomData,
        };
        let mut replaced_node = false;
        if btree_node_c0b6::count(iter.node_) == max_count {
            // Make room in the leaf for the new item.
            if (max_count as u32) < Self::kNodeSlots {
                // Insertion into the root where the root is smaller than the full node
                // size. Simply grow the size of the root node.
                btree_internal_emplace_Lambda_2941::<__Cr_tuple_39ed7<*const u32>>::call(
                    &raw const replace_leaf_root_node,
                    (Self::kNodeSlots as i32).min(2 * max_count as i32) as u8,
                );
                replaced_node = true;
            } else {
                Self::rebalance_or_split(this, &raw mut iter);
            }
        }
        btree_node_c0b6::emplace_value_5f33(iter.node_, iter.position_ as u8, alloc_, args, args_3, args_4);
        (*this).size_ = (*this).size_.wrapping_add(1);
        iter
    }

    #[inline]
    pub unsafe fn internal_emplace_f868(
        this: *mut Self,
        mut iter: btree_iterator<*mut pair_const_u32_SmallVector_u8_8, *mut btree_node_c0b6>,
        args: *const piecewise_construct_t,
        args_3: *mut __Cr_tuple_39ed7<*mut u32>,
        args_4: *mut __Cr_tuple_ae173,
    ) -> btree_iterator<*mut pair_const_u32_SmallVector_u8_8, *mut btree_node_c0b6> {
        if btree_node_c0b6::is_internal(iter.node_) {
            // We can't insert on an internal node. Instead, we'll insert after the
            // previous value which is guaranteed to be on a leaf node.
            btree_iterator::<*mut pair_const_u32_SmallVector_u8_8, *mut btree_node_c0b6>::op_dec(&raw mut iter);
            iter.position_ = iter.position_.wrapping_add(1);
        }
        let max_count = btree_node_c0b6::max_count(iter.node_);
        let mut alloc_ = Self::mutable_allocator(this);
        let transfer_and_delete = btree_internal_emplace_Lambda_2932::<__Cr_tuple_39ed7<*mut u32>> {
            alloc_: &raw mut alloc_,
            _of: std::marker::PhantomData,
        };
        let replace_leaf_root_node = btree_internal_emplace_Lambda_2941::<__Cr_tuple_39ed7<*mut u32>> {
            iter: &raw mut iter,
            this_: this,
            transfer_and_delete: &raw const transfer_and_delete,
            _of: std::marker::PhantomData,
        };
        let mut replaced_node = false;
        if btree_node_c0b6::count(iter.node_) == max_count {
            // Make room in the leaf for the new item.
            if (max_count as u32) < Self::kNodeSlots {
                // Insertion into the root where the root is smaller than the full node
                // size. Simply grow the size of the root node.
                btree_internal_emplace_Lambda_2941::<__Cr_tuple_39ed7<*mut u32>>::call(
                    &raw const replace_leaf_root_node,
                    (Self::kNodeSlots as i32).min(2 * max_count as i32) as u8,
                );
                replaced_node = true;
            } else {
                Self::rebalance_or_split(this, &raw mut iter);
            }
        }
        btree_node_c0b6::emplace_value_f94a(iter.node_, iter.position_ as u8, alloc_, args, args_3, args_4);
        (*this).size_ = (*this).size_.wrapping_add(1);
        iter
    }

    /// Returns an iterator pointing to the leaf position at which key would
    /// reside in the tree, unless there is an exact match - in which case, the
    /// result may not be on a leaf. When there's a three-way comparator, we can
    /// return whether there was an exact match. This allows the caller to avoid a
    /// subsequent comparison to determine if an exact match was made, which is
    /// important for keys with expensive comparison, such as strings.
    #[inline]
    pub unsafe fn internal_locate_u32(this: *const Self, key: *const u32) -> SearchResult_717f {
        let mut iter = btree_iterator::<*mut pair_const_u32_SmallVector_u8_8, *mut btree_node_c0b6>::container_internal_new_btree_node_c0b6_ptr_fa467(Self::root_const(this) as *mut btree_node_c0b6);
        loop {
            let res = btree_node_c0b6::lower_bound_u32(iter.node_, key, Self::key_comp(this));
            iter.position_ = res.value as i32;
            if SearchResult::<usize>::IsEq() {
                return SearchResult_717f::new_btree_iterator_d9da(iter, match_kind::kEq);
            }
            // Note: in the non-key-compare-to case, we don't need to walk all the way
            // down the tree if the keys are equal, but determining equality would
            // require doing an extra comparison on each node on the way down, and we
            // will need to go all the way to the leaf node in the expected case.
            if btree_node_c0b6::is_leaf(iter.node_) {
                break;
            }
            iter.node_ = btree_node_c0b6::child(iter.node_, iter.position_ as u8);
        }
        // Note: in the non-key-compare-to case, the key may actually be equivalent
        // here (and the MatchKind::kNe is ignored).
        SearchResult_717f::new_btree_iterator_d9da(iter, match_kind::kNe)
    }

    /// Internal routine which implements lower_bound().
    pub unsafe fn internal_lower_bound_u32(this: *const Self, key: *const u32) -> SearchResult_717f {
        if !common_params_u32_less_u32_c08a::can_have_multiple_equivalent_keys_u32() {
            let mut ret_ = Self::internal_locate_u32(this, key);
            ret_.value = Self::internal_last_cd79(ret_.value);
            return ret_;
        }
        let mut iter = btree_iterator::<*mut pair_const_u32_SmallVector_u8_8, *mut btree_node_c0b6>::container_internal_new_btree_node_c0b6_ptr_fa467(Self::root_const(this) as *mut btree_node_c0b6);
        let mut res = rt::room!(SearchResult<usize>);
        let mut seen_eq = false;
        loop {
            res = btree_node_c0b6::lower_bound_u32(iter.node_, key, Self::key_comp(this));
            iter.position_ = res.value as i32;
            if btree_node_c0b6::is_leaf(iter.node_) {
                break;
            }
            seen_eq = seen_eq || SearchResult::<usize>::IsEq();
            iter.node_ = btree_node_c0b6::child(iter.node_, iter.position_ as u8);
        }
        if SearchResult::<usize>::IsEq() {
            return SearchResult_717f::new_btree_iterator_d9da(iter, match_kind::kEq);
        }
        SearchResult_717f::new_btree_iterator_d9da(
            Self::internal_last_cd79(iter),
            if seen_eq { match_kind::kEq } else { match_kind::kNe },
        )
    }

    /// Internal routine which implements upper_bound().
    pub unsafe fn internal_upper_bound_u32(
        this: *const Self,
        key: *const u32,
    ) -> btree_iterator<*mut pair_const_u32_SmallVector_u8_8, *mut btree_node_c0b6> {
        let mut iter = btree_iterator::<*mut pair_const_u32_SmallVector_u8_8, *mut btree_node_c0b6>::container_internal_new_btree_node_c0b6_ptr_fa467(Self::root_const(this) as *mut btree_node_c0b6);
        loop {
            iter.position_ = btree_node_c0b6::upper_bound_u32(iter.node_, key, *Self::key_comp(this)) as i32;
            if btree_node_c0b6::is_leaf(iter.node_) {
                break;
            }
            iter.node_ = btree_node_c0b6::child(iter.node_, iter.position_ as u8);
        }
        Self::internal_last_cd79(iter)
    }
}

pub static btree_9e70_EmptyNode_empty_node: rt::Const<btree_9e70_EmptyNodeType> =
    rt::Const::new(btree_9e70_EmptyNodeType {
        parent: btree_9e70_EmptyNode_empty_node.p() as *mut btree_node_c0b6,
        position: 0,
        start: 0,
        finish: 0,
        max_count: 1,
    });

pub type btree_9e70_Enum = u32;
impl btree_9e70 {
    pub const kNodeSlots: btree_9e70_Enum = btree_node_c0b6::kNodeSlots as u32;
    pub const kMinNodeValues: btree_9e70_Enum = Self::kNodeSlots / 2;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct btree_internal_emplace_Lambda_2932<Args1> {
    pub alloc_: *mut *mut allocator<pair_const_u32_SmallVector_u8_8>,
    pub _of: std::marker::PhantomData<Args1>,
}

impl<T: Copy> btree_internal_emplace_Lambda_2932<__Cr_tuple_39ed7<T>> {
    #[inline]
    pub unsafe fn call(this: *const Self, old_node: *mut btree_node_c0b6, new_node: *mut btree_node_c0b6) {
        btree_node_c0b6::transfer_n(
            new_node,
            btree_node_c0b6::count(old_node) as usize,
            btree_node_c0b6::start(new_node) as usize,
            btree_node_c0b6::start(old_node) as usize,
            old_node,
            *(*this).alloc_,
        );
        btree_node_c0b6::set_finish(new_node, btree_node_c0b6::finish(old_node));
        btree_node_c0b6::set_finish(old_node, btree_node_c0b6::start(old_node));
        btree_node_c0b6::set_generation(new_node, btree_node_c0b6::generation(old_node));
        btree_node_c0b6::clear_and_delete(old_node, *(*this).alloc_);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct btree_internal_emplace_Lambda_2941<Args1> {
    pub iter: *mut btree_iterator<*mut pair_const_u32_SmallVector_u8_8, *mut btree_node_c0b6>,
    pub this_: *mut btree_9e70,
    pub transfer_and_delete: *const btree_internal_emplace_Lambda_2932<Args1>,
    pub _of: std::marker::PhantomData<Args1>,
}

impl<T: Copy> btree_internal_emplace_Lambda_2941<__Cr_tuple_39ed7<T>> {
    #[inline]
    pub unsafe fn call(this: *const Self, new_node_size: u8) {
        let old_root = (*(*this).iter).node_;
        let p_1 = &raw mut (*(*this).iter).node_;
        *p_1 = btree_9e70::new_leaf_root_node((*this).this_, new_node_size);
        let new_root = *p_1;
        btree_internal_emplace_Lambda_2932::<__Cr_tuple_39ed7<T>>::call(
            (*this).transfer_and_delete,
            old_root,
            new_root,
        );
        let p_2 = btree_9e70::mutable_rightmost((*this).this_);
        *p_2 = new_root;
        *btree_9e70::mutable_root((*this).this_) = *p_2;
    }
}
