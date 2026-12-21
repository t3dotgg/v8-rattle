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

use std::marker::PhantomData;
use crate::lib::iterator;
use crate::lib::absl::base::internal::hardening::{hardening_assert, hardening_assert_non_null};
use crate::lib::functional::less;
use crate::lib::memory::{AllocatorU32, allocator};
use crate::lib::tuple::{tuple_0, tuple_1};
use crate::lib::type_traits::false_type;
use crate::lib::utility::{pair, piecewise_construct_t};
use crate::src::base::small_vector::SmallVector;
use crate::src::copies::lib::absl::base::internal::hardening::{hardening_assert_ge, hardening_assert_lt};
use crate::src::copies::third_party::abseil_cpp::absl::container::internal::compressed_tuple::CompressedTupleU32;
use crate::third_party::abseil_cpp::absl::container::btree_map::map_params_impl;
use crate::third_party::abseil_cpp::absl::container::internal::common_policy_traits::CommonPolicyTraitsU8;
use crate::third_party::abseil_cpp::absl::container::internal::container_memory::{
    AlignedType, allocate, deallocate, map_slot_policy, map_slot_type, sanitizer_poison_memory_region,
    sanitizer_poison_object, sanitizer_unpoison_object,
};
use crate::third_party::abseil_cpp::absl::container::internal::layout::{
    LayoutImpl6, LayoutWithStaticSizes6, LayoutWithStaticSizesU32, Offset,
};
use rt::{Place as _, Ptr, Text as _};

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
    pub unsafe fn comp(&self) -> Ptr<less<u32>> { self.p().cast() }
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
    pub unsafe fn call(&self, lhs: u32, rhs: u32) -> bool {
        // NOTE: if any of these assertions fail, then the comparator does not
        // establish a strict-weak-ordering (see
        // https://en.cppreference.com/w/cpp/named_req/Compare).
        let lhs_comp_rhs = self.comp().call(lhs, rhs);
        lhs_comp_rhs
    }
}

rt::derives!(checked_compare as checked_compare_base);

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
    pub unsafe fn call(&self, a: u32, b: u32) -> bool {
        // Returns true when a is not greater than b.
        !self.comp.call(b, a)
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

impl SearchResult<usize> {
    #[inline]
    pub unsafe fn new(v: usize) -> Self { Self { value: v } }
}

impl SearchResult<btree_iterator> {
    #[inline]
    pub unsafe fn with_value(v: btree_iterator, p2: MatchKind) -> Self { Self { value: v } }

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
    pub unsafe fn get_field_mut<const N: usize, T: Copy>(&self) -> Ptr<T>
    where
        LayoutImpl6: Offset<N>,
    {
        // We assert that we don't read from values that aren't there.
        Self::internal_layout().pointer::<N, T>(self.p().cast())
    }

    #[inline]
    pub unsafe fn get_field<const N: usize, T: Copy>(&self) -> Ptr<T>
    where
        LayoutImpl6: Offset<N>,
    {
        Self::internal_layout().pointer::<N, T>(self.p().cast())
    }

    #[inline]
    pub unsafe fn set_parent(&self, p: Ptr<Self>) { *self.get_field_mut::<0, Ptr<Self>>().m() = p; }

    #[inline]
    pub unsafe fn mutable_finish(&self) -> Ptr<u8> { self.get_field_mut::<2, u8>().add(2) }

    #[inline]
    pub unsafe fn slot_mut(&self, i: usize) -> Ptr<map_slot_type<u32, SmallVector<u8, 8>>> {
        self.get_field_mut::<3, map_slot_type<u32, SmallVector<u8, 8>>>().add(i)
    }

    #[inline]
    pub unsafe fn start_slot(&self) -> Ptr<map_slot_type<u32, SmallVector<u8, 8>>> {
        self.slot_mut(self.start() as usize)
    }

    #[inline]
    pub unsafe fn finish_slot(&self) -> Ptr<map_slot_type<u32, SmallVector<u8, 8>>> {
        self.slot_mut(self.finish() as usize)
    }

    #[inline]
    pub unsafe fn slot(&self, i: usize) -> Ptr<map_slot_type<u32, SmallVector<u8, 8>>> {
        self.get_field::<3, map_slot_type<u32, SmallVector<u8, 8>>>().add(i)
    }

    #[inline]
    pub unsafe fn set_position(&self, v: u8) { *self.get_field_mut::<2, u8>().add(0).m() = v; }

    #[inline]
    pub unsafe fn set_start(&self, v: u8) { *self.get_field_mut::<2, u8>().add(1).m() = v; }

    #[inline]
    pub unsafe fn set_finish(&self, v: u8) { *self.get_field_mut::<2, u8>().add(2).m() = v; }

    /// This method is only called by the node init methods.
    #[inline]
    pub unsafe fn set_max_count(&self, v: u8) { *self.get_field_mut::<2, u8>().add(3).m() = v; }

    /// Whether this is a leaf node or not. This value doesn't change after the
    /// node is created.
    #[inline]
    pub unsafe fn is_leaf(&self) -> bool { *self.get_field::<2, u8>().add(3) != Self::INTERNAL_NODE_MAX_COUNT }

    /// Whether this is an internal node or not. This value doesn't change after
    /// the node is created.
    #[inline]
    pub unsafe fn is_internal(&self) -> bool { !self.is_leaf() }

    /// Getter for the position of this node in its parent.
    #[inline]
    pub unsafe fn position(&self) -> u8 { *self.get_field::<2, u8>().add(0) }

    /// Getter for the offset of the first value in the `values` array.
    #[inline]
    pub unsafe fn start(&self) -> u8 {
        // TODO(ezb): when floating storage is implemented, return get_field<2>()[1];
        0
    }

    /// Getter for the offset after the last value in the `values` array.
    #[inline]
    pub unsafe fn finish(&self) -> u8 { *self.get_field::<2, u8>().add(2) }

    /// Getters for the number of values stored in this node.
    #[inline]
    pub unsafe fn count(&self) -> u8 { self.finish().wrapping_sub(self.start()) }

    #[inline]
    pub unsafe fn max_count(&self) -> u8 {
        // Internal nodes have max_count==INTERNAL_NODE_MAX_COUNT.
        // Leaf nodes have max_count in [1, NODE_SLOTS].
        let max_count = *self.get_field::<2, u8>().add(3);
        if max_count == Self::INTERNAL_NODE_MAX_COUNT { Self::NODE_SLOTS as u8 } else { max_count }
    }

    /// Getter for the parent of this node.
    /// TODO(ezb): assert that the child of the returned node at position
    /// `node->position()` maps to the current node.
    #[inline]
    pub unsafe fn parent(&self) -> Ptr<Self> { *self.get_field::<0, Ptr<Self>>() }

    /// Getter for whether the node is the root of the tree. The parent of the
    /// root of the tree is the leftmost node in the tree which is guaranteed to
    /// be a leaf.
    #[inline]
    pub unsafe fn is_root(&self) -> bool { self.parent().is_leaf() }

    #[inline]
    pub unsafe fn make_root(&self) {
        self.set_generation(self.parent().generation());
        self.set_parent(self.parent().parent());
    }

    /// Gets the root node's generation integer, which is the one used by the tree.
    #[inline]
    pub unsafe fn get_root_generation(&self) -> Ptr<u32> {
        let mut curr = self.p();
        while !curr.is_root() {
            curr = curr.parent();
        }
        curr.get_field::<1, u32>().add(0)
    }

    /// Returns the generation for iterator validation.
    #[inline]
    pub unsafe fn generation(&self) -> u32 { if btree_generations_enabled() { *self.get_root_generation() } else { 0 } }

    /// Updates generation. Should only be called on a root node or during node
    /// initialization.
    #[inline]
    pub unsafe fn set_generation(&self, generation: u32) {
        if btree_generations_enabled() {
            *self.get_field_mut::<1, u32>().add(0).m() = generation;
        }
    }

    /// Updates the generation. We do this whenever the node is mutated.
    #[inline]
    pub unsafe fn next_generation(&self) {
        if btree_generations_enabled() {
            let p = self.get_root_generation();
            *p.m() = (*p).wrapping_add(1);
        }
    }

    /// Getters for the key/value at position i in the node.
    #[inline]
    pub unsafe fn key(&self, i: usize) -> Ptr<u32> { map_params_impl::key(self.slot(i)) }

    #[inline]
    pub unsafe fn value_mut(&self, i: usize) -> Ptr<pair<u32, SmallVector<u8, 8>>> {
        CommonPolicyTraitsU8::element::<_, pair<u32, SmallVector<u8, 8>>, map_slot_policy<u32, SmallVector<u8, 8>>>(
            self.slot_mut(i),
        )
    }

    #[inline]
    pub unsafe fn value(&self, i: usize) -> Ptr<pair<u32, SmallVector<u8, 8>>> {
        CommonPolicyTraitsU8::element_u32(self.slot(i))
    }

    /// Getters/setter for the child at position i in the node.
    #[inline]
    pub unsafe fn child(&self, i: u8) -> Ptr<Self> { *self.get_field::<4, Ptr<Self>>().offset(i as isize) }

    #[inline]
    pub unsafe fn start_child(&self) -> Ptr<Self> { self.child(self.start()) }

    #[inline]
    pub unsafe fn mutable_child(&self, i: u8) -> Ptr<Ptr<Self>> {
        self.get_field_mut::<4, Ptr<Self>>().offset(i as isize)
    }

    #[inline]
    pub unsafe fn clear_child(&self, i: u8) { sanitizer_poison_object(self.mutable_child(i)); }

    #[inline]
    pub unsafe fn set_child_noupdate_position(&self, i: u8, c: Ptr<Self>) {
        sanitizer_unpoison_object(self.mutable_child(i));
        *self.mutable_child(i).m() = c;
    }

    #[inline]
    pub unsafe fn set_child(&self, i: u8, c: Ptr<Self>) {
        self.set_child_noupdate_position(i, c);
        c.set_position(i);
    }

    #[inline]
    pub unsafe fn init_child(&self, i: u8, c: Ptr<Self>) {
        self.set_child(i, c);
        c.set_parent(self.p());
    }

    /// Returns the position of the first value whose key is not less than k.
    #[inline]
    pub unsafe fn lower_bound(&self, k: Ptr<u32>, comp: Ptr<checked_compare>) -> SearchResult<usize> {
        self.linear_search(k, comp)
    }

    /// Returns the position of the first value whose key is greater than k.
    #[inline]
    pub unsafe fn upper_bound(&self, k: Ptr<u32>, comp: checked_compare) -> usize {
        let upper_compare = upper_bound_adapter::new(comp);
        self.linear_search(k, upper_compare.p()).value
    }

    #[inline]
    pub unsafe fn linear_search<Compare: Copy>(&self, k: Ptr<u32>, comp: Ptr<Compare>) -> SearchResult<usize>
    where
        Self: LinearSearchImpl<Compare>,
    {
        <Self as LinearSearchImpl<Compare>>::linear_search_impl(
            self,
            k,
            self.start() as usize,
            self.finish() as usize,
            comp,
            false_type { _empty: 0, _of: PhantomData },
        )
    }

    /// Returns the position of the first value whose key is not less than k using
    /// linear search performed using plain compare.
    #[inline]
    pub unsafe fn linear_search_impl(
        &self,
        k: Ptr<u32>,
        mut s: usize,
        e: usize,
        comp: Ptr<checked_compare>,
        p5: false_type,
    ) -> SearchResult<usize> {
        while s < e {
            if !comp.call(*self.key(s), *k) {
                break;
            }
            s += 1;
        }
        SearchResult::<usize>::new(s)
    }

    #[inline]
    pub unsafe fn linear_search_impl_upper_bound_adapter(
        &self,
        k: Ptr<u32>,
        mut s: usize,
        e: usize,
        comp: Ptr<upper_bound_adapter>,
        p5: false_type,
    ) -> SearchResult<usize> {
        while s < e {
            if !comp.call(*self.key(s), *k) {
                break;
            }
            s += 1;
        }
        SearchResult::<usize>::new(s)
    }

    /// Node allocation/deletion routines.
    #[inline]
    pub unsafe fn init_leaf(&self, position: u8, max_count: u8, parent: Ptr<Self>) {
        self.set_generation(0);
        self.set_parent(parent);
        self.set_position(position);
        self.set_start(0);
        self.set_finish(0);
        self.set_max_count(max_count);
        sanitizer_poison_memory_region(
            self.start_slot().cast(),
            (max_count as usize).wrapping_mul(size_of::<map_slot_type<u32, SmallVector<u8, 8>>>()),
        );
    }

    #[inline]
    pub unsafe fn init_internal(&self, position: u8, parent: Ptr<Self>) {
        self.init_leaf(position, Self::NODE_SLOTS as u8, parent);
        // Set `max_count` to a sentinel value to indicate that this node is
        // internal.
        self.set_max_count(Self::INTERNAL_NODE_MAX_COUNT);
        sanitizer_poison_memory_region(
            self.mutable_child(self.start()).cast(),
            (Self::NODE_SLOTS + 1) * size_of::<Ptr<Self>>(),
        );
    }

    #[inline]
    pub unsafe fn deallocate(size: usize, node: Ptr<Self>, alloc_: Ptr<AllocatorU32>) {
        deallocate::<_, AlignedType<8>>(alloc_, node.cast(), size);
    }

    #[inline]
    pub unsafe fn value_init_u32(
        &self,
        i: u8,
        alloc_: Ptr<AllocatorU32>,
        args: Ptr<Ptr<map_slot_type<u32, SmallVector<u8, 8>>>>,
    ) {
        self.next_generation();
        sanitizer_unpoison_object(self.slot_mut(i as usize));
        CommonPolicyTraitsU8::construct_void(alloc_, self.slot_mut(i as usize), *args);
    }

    #[inline]
    pub unsafe fn value_init(
        &self,
        i: u8,
        alloc_: Ptr<AllocatorU32>,
        args: Ptr<piecewise_construct_t>,
        args_2: Ptr<tuple_1<Ptr<u32>>>,
        args_3: Ptr<tuple_0>,
    ) {
        self.next_generation();
        sanitizer_unpoison_object(self.slot_mut(i as usize));
        CommonPolicyTraitsU8::construct_tuple(alloc_, self.slot_mut(i as usize), args, args_2, args_3);
    }

    #[inline]
    pub unsafe fn value_destroy(&self, i: u8, alloc_: Ptr<AllocatorU32>) {
        self.next_generation();
        CommonPolicyTraitsU8::destroy(alloc_, self.slot_mut(i as usize));
        sanitizer_poison_object(self.slot_mut(i as usize));
    }

    #[inline]
    pub unsafe fn value_destroy_n(&self, i: u8, n: u8, alloc_: Ptr<AllocatorU32>) {
        self.next_generation();
        let mut s = self.slot_mut(i as usize);
        let end = self.slot_mut((i as i32 + n as i32) as usize);
        while s != end {
            CommonPolicyTraitsU8::destroy(alloc_, s);
            s = s.add(1);
        }
    }

    #[inline]
    pub unsafe fn transfer(
        dest: Ptr<map_slot_type<u32, SmallVector<u8, 8>>>,
        src: Ptr<map_slot_type<u32, SmallVector<u8, 8>>>,
        alloc_: Ptr<AllocatorU32>,
    ) {
        CommonPolicyTraitsU8::transfer_u32(alloc_, dest, src);
    }

    /// Transfers value from slot `src_i` in `src_node` to slot `dest_i` in `this`.
    #[inline]
    pub unsafe fn transfer_usize(&self, dest_i: usize, src_i: usize, src_node: Ptr<Self>, alloc_: Ptr<AllocatorU32>) {
        self.next_generation();
        Self::transfer(self.slot_mut(dest_i), src_node.slot_mut(src_i), alloc_);
    }

    /// Transfers `n` values starting at value `src_i` in `src_node` into the
    /// values starting at value `dest_i` in `this`.
    #[inline]
    pub unsafe fn transfer_n(
        &self,
        n: usize,
        dest_i: usize,
        src_i: usize,
        src_node: Ptr<Self>,
        alloc_: Ptr<AllocatorU32>,
    ) {
        self.next_generation();
        let mut src = src_node.slot_mut(src_i);
        let end = src.add(n);
        let mut dest = self.slot_mut(dest_i);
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
        &self,
        n: usize,
        dest_i: usize,
        src_i: usize,
        src_node: Ptr<Self>,
        alloc_: Ptr<AllocatorU32>,
    ) {
        self.next_generation();
        let mut src = src_node.slot_mut(src_i.wrapping_add(n));
        let end = src.offset((n as isize).wrapping_neg());
        let mut dest = self.slot_mut(dest_i.wrapping_add(n));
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
        &self,
        i: u8,
        alloc_: Ptr<AllocatorU32>,
        args: Ptr<Ptr<map_slot_type<u32, SmallVector<u8, 8>>>>,
    ) {
        // Shift old values to create space for new value and then construct it in
        // place.
        if i < self.finish() {
            self.transfer_n_backward(
                (self.finish() as i32 - i as i32) as usize,
                /* dest_i= */ (i as i32 + 1) as usize,
                /* src_i= */ i as usize,
                self.p(),
                alloc_,
            );
        }
        self.value_init_u32(i, alloc_, args);
        self.set_finish(self.finish().wrapping_add(1));
        if self.is_internal() && self.finish() as i32 > i as i32 + 1 {
            let mut j = self.finish();
            while j as i32 > i as i32 + 1 {
                self.set_child(j, self.child(j.wrapping_sub(1)));
                j -= 1;
            }
            self.clear_child(i.wrapping_add(1));
        }
    }

    #[inline]
    pub unsafe fn emplace_value(
        &self,
        i: u8,
        alloc_: Ptr<AllocatorU32>,
        args: Ptr<piecewise_construct_t>,
        args_2: Ptr<tuple_1<Ptr<u32>>>,
        args_3: Ptr<tuple_0>,
    ) {
        // Shift old values to create space for new value and then construct it in
        // place.
        if i < self.finish() {
            self.transfer_n_backward(
                (self.finish() as i32 - i as i32) as usize,
                /* dest_i= */ (i as i32 + 1) as usize,
                /* src_i= */ i as usize,
                self.p(),
                alloc_,
            );
        }
        self.value_init(i, alloc_, args, args_2, args_3);
        self.set_finish(self.finish().wrapping_add(1));
        if self.is_internal() && self.finish() as i32 > i as i32 + 1 {
            let mut j = self.finish();
            while j as i32 > i as i32 + 1 {
                self.set_child(j, self.child(j.wrapping_sub(1)));
                j -= 1;
            }
            self.clear_child(i.wrapping_add(1));
        }
    }

    /// Removes the values at positions [i, i + to_erase), shifting all existing
    /// values and children after that range to the left by to_erase. Clears all
    /// children between [i, i + to_erase).
    #[inline]
    pub unsafe fn remove_values(&self, i: u8, to_erase: u8, alloc_: Ptr<AllocatorU32>) {
        // Transfer values after the removed range into their new places.
        self.value_destroy_n(i, to_erase, alloc_);
        let orig_finish = self.finish();
        let src_i = i.wrapping_add(to_erase);
        self.transfer_n((orig_finish as i32 - src_i as i32) as usize, i as usize, src_i as usize, self.p(), alloc_);
        if self.is_internal() {
            // Delete all children between begin and end.
            for j in 0..to_erase {
                Self::clear_and_delete(self.child(i.wrapping_add(j).wrapping_add(1)), alloc_);
            }
            // Rotate children after end into new positions.
            let mut j = i.wrapping_add(to_erase).wrapping_add(1);
            while j <= orig_finish {
                self.set_child(j.wrapping_sub(to_erase), self.child(j));
                self.clear_child(j);
                j = j.wrapping_add(1);
            }
        }
        self.set_finish(orig_finish.wrapping_sub(to_erase));
    }

    /// Rebalances a node with its right sibling.
    pub unsafe fn rebalance_right_to_left(&self, to_move: u8, right: Ptr<Self>, alloc_: Ptr<AllocatorU32>) {
        // 1) Move the delimiting value in the parent to the left node.
        self.transfer_usize(self.finish() as usize, self.position() as usize, self.parent(), alloc_);
        // 2) Move the (to_move - 1) values from the right node to the left node.
        self.transfer_n(
            (to_move as i32 - 1) as usize,
            (self.finish() as i32 + 1) as usize,
            right.start() as usize,
            right,
            alloc_,
        );
        // 3) Move the new delimiting value to the parent from the right node.
        self.parent().transfer_usize(
            self.position() as usize,
            (right.start() as i32 + to_move as i32 - 1) as usize,
            right,
            alloc_,
        );
        // 4) Shift the values in the right node to their correct positions.
        right.transfer_n(
            (right.count() as i32 - to_move as i32) as usize,
            right.start() as usize,
            (right.start() as i32 + to_move as i32) as usize,
            right,
            alloc_,
        );
        if self.is_internal() {
            // Move the child pointers from the right to the left node.
            for i in 0..to_move {
                self.init_child(self.finish().wrapping_add(i).wrapping_add(1), right.child(i));
            }
            let mut i = right.start();
            while i as i32 <= right.finish() as i32 - to_move as i32 {
                right.init_child(i, right.child(i.wrapping_add(to_move)));
                right.clear_child(i.wrapping_add(to_move));
                i = i.wrapping_add(1);
            }
        }
        // Fixup `finish` on the left and right nodes.
        self.set_finish(self.finish().wrapping_add(to_move));
        right.set_finish(right.finish().wrapping_sub(to_move));
    }

    pub unsafe fn rebalance_left_to_right(&self, to_move: u8, right: Ptr<Self>, alloc_: Ptr<AllocatorU32>) {
        // Values in the right node are shifted to the right to make room for the
        // new to_move values. Then, the delimiting value in the parent and the
        // other (to_move - 1) values in the left node are moved into the right node.
        // Lastly, a new delimiting value is moved from the left node into the
        // parent, and the remaining empty left node entries are destroyed.

        // 1) Shift existing values in the right node to their correct positions.
        right.transfer_n_backward(
            right.count() as usize,
            (right.start() as i32 + to_move as i32) as usize,
            right.start() as usize,
            right,
            alloc_,
        );
        // 2) Move the delimiting value in the parent to the right node.
        right.transfer_usize(
            (right.start() as i32 + to_move as i32 - 1) as usize,
            self.position() as usize,
            self.parent(),
            alloc_,
        );
        // 3) Move the (to_move - 1) values from the left node to the right node.
        right.transfer_n(
            (to_move as i32 - 1) as usize,
            right.start() as usize,
            (self.finish() as i32 - (to_move as i32 - 1)) as usize,
            self.p(),
            alloc_,
        );
        // 4) Move the new delimiting value to the parent from the left node.
        self.parent().transfer_usize(
            self.position() as usize,
            (self.finish() as i32 - to_move as i32) as usize,
            self.p(),
            alloc_,
        );
        if self.is_internal() {
            // Move the child pointers from the left to the right node.
            let mut i = right.finish().wrapping_add(1);
            while i > right.start() {
                right.init_child(i.wrapping_sub(1).wrapping_add(to_move), right.child(i.wrapping_sub(1)));
                right.clear_child(i.wrapping_sub(1));
                i -= 1;
            }
            let mut i: u8 = 1;
            while i <= to_move {
                right.init_child(i.wrapping_sub(1), self.child(self.finish().wrapping_sub(to_move).wrapping_add(i)));
                self.clear_child(self.finish().wrapping_sub(to_move).wrapping_add(i));
                i = i.wrapping_add(1);
            }
        }
        // Fixup the counts on the left and right nodes.
        self.set_finish(self.finish().wrapping_sub(to_move));
        right.set_finish(right.finish().wrapping_add(to_move));
    }

    /// Splits a node, moving a portion of the node's values to its right sibling.
    pub unsafe fn split(&self, insert_position: i32, dest: Ptr<Self>, alloc_: Ptr<AllocatorU32>) {
        // We bias the split based on the position being inserted. If we're
        // inserting at the beginning of the left node then bias the split to put
        // more values on the right node. If we're inserting at the end of the
        // right node then bias the split to put more values on the left node.
        if insert_position == self.start() as i32 {
            dest.set_finish(dest.start().wrapping_add(self.finish()).wrapping_sub(1));
        } else if insert_position as usize == Self::NODE_SLOTS {
            dest.set_finish(dest.start());
        } else {
            dest.set_finish(dest.start().wrapping_add((self.count() as i32 / 2) as u8));
        }
        self.set_finish(self.finish().wrapping_sub(dest.count()));
        // Move values from the left sibling to the right sibling.
        dest.transfer_n(dest.count() as usize, dest.start() as usize, self.finish() as usize, self.p(), alloc_);
        // The split key is the largest value in the left sibling.
        let p = self.mutable_finish();
        *p.m() = (*p).wrapping_sub(1);
        self.parent().emplace_value_u32(self.position(), alloc_, Ptr::to(&mut self.finish_slot()));
        self.value_destroy(self.finish(), alloc_);
        self.parent().set_child_noupdate_position(self.position().wrapping_add(1), dest);
        if self.is_internal() {
            let mut i = dest.start();
            let mut j = self.finish().wrapping_add(1);
            while i <= dest.finish() {
                dest.init_child(i, self.child(j));
                self.clear_child(j);
                i = i.wrapping_add(1);
                j = j.wrapping_add(1);
            }
        }
    }

    /// Merges a node with its right sibling, moving all of the values and the
    /// delimiting key in the parent node onto itself, and deleting the src node.
    pub unsafe fn merge(&self, src: Ptr<Self>, alloc_: Ptr<AllocatorU32>) {
        // Move the delimiting value to the left node.
        self.value_init_u32(self.finish(), alloc_, Ptr::to(&mut self.parent().slot_mut(self.position() as usize)));
        // Move the values from the right to the left node.
        self.transfer_n(src.count() as usize, (self.finish() as i32 + 1) as usize, src.start() as usize, src, alloc_);
        if self.is_internal() {
            // Move the child pointers from the right to the left node.
            let mut i = src.start();
            let mut j = self.finish().wrapping_add(1);
            while i <= src.finish() {
                self.init_child(j, src.child(i));
                src.clear_child(i);
                i = i.wrapping_add(1);
                j = j.wrapping_add(1);
            }
        }
        // Fixup `finish` on the src and dest nodes.
        self.set_finish(self.start().wrapping_add(1).wrapping_add(self.count()).wrapping_add(src.count()));
        src.set_finish(src.start());
        // Remove the value on the parent node and delete the src node.
        self.parent().remove_values(self.position(), /* to_erase= */ 1, alloc_);
    }

    /// Deletes a node and all of its children.
    pub unsafe fn clear_and_delete(mut node: Ptr<Self>, alloc_: Ptr<AllocatorU32>) {
        if node.is_leaf() {
            node.value_destroy_n(node.start(), node.count(), alloc_);
            Self::deallocate(Self::leaf_size(node.max_count() as usize), node, alloc_);
            return;
        }
        if node.count() == 0 {
            Self::deallocate(Self::internal_size(), node, alloc_);
            return;
        }
        // The parent of the root of the subtree we are deleting.
        let delete_root_parent = node.parent();
        // Navigate to the leftmost leaf under node, and then delete upwards.
        while node.is_internal() {
            node = node.start_child();
        }
        // Use `size_type` because `pos` needs to be able to hold `NODE_SLOTS+1`,
        // which isn't guaranteed to be a valid `field_type`.
        let mut pos = node.position() as usize;
        let mut parent = node.parent();
        loop {
            // In each iteration of the next loop, we delete one leaf node and go right.
            loop {
                node = parent.child(pos as u8);
                if node.is_internal() {
                    // Navigate to the leftmost leaf under node.
                    while node.is_internal() {
                        node = node.start_child();
                    }
                    pos = node.position() as usize;
                    parent = node.parent();
                }
                node.value_destroy_n(node.start(), node.count(), alloc_);
                Self::deallocate(Self::leaf_size(node.max_count() as usize), node, alloc_);
                pos = pos.wrapping_add(1);
                if pos > parent.finish() as usize {
                    break;
                }
            }
            // Once we've deleted all children of parent, delete parent and go up/right.
            loop {
                node = parent;
                pos = node.position() as usize;
                parent = node.parent();
                node.value_destroy_n(node.start(), node.count(), alloc_);
                Self::deallocate(Self::internal_size(), node, alloc_);
                if parent == delete_root_parent {
                    return;
                }
                pos = pos.wrapping_add(1);
                if pos <= parent.finish() as usize {
                    break;
                }
            }
        }
    }
}

pub trait LinearSearchImpl<Compare>: Sized {
    unsafe fn linear_search_impl(
        &self,
        k: Ptr<u32>,
        s: usize,
        e: usize,
        comp: Ptr<Compare>,
        p5: false_type,
    ) -> SearchResult<usize>;
}

rt::forward!(btree_node as LinearSearchImpl<checked_compare>: linear_search_impl(&self, k: Ptr<u32>, s: usize, e: usize, comp: Ptr<checked_compare>, p5: false_type) -> SearchResult<usize> = Self::linear_search_impl);
rt::forward!(btree_node as LinearSearchImpl<upper_bound_adapter>: linear_search_impl(&self, k: Ptr<u32>, s: usize, e: usize, comp: Ptr<upper_bound_adapter>, p5: false_type) -> SearchResult<usize> = Self::linear_search_impl_upper_bound_adapter);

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
pub struct btree_iterator {
    /// The node in the tree the iterator is pointing at.
    pub node: Ptr<btree_node>,
    /// The position within the node of the tree the iterator is pointing at.
    /// NOTE: this is an int rather than a field_type because iterators can point
    /// to invalid positions (such as -1) in certain circumstances.
    pub position: i32,
}

impl btree_iterator {
    #[inline]
    pub unsafe fn assign_move(&self, other: Ptr<Self>) -> Ptr<Self> {
        self.m().node = other.node;
        self.m().position = other.position;
        self.p()
    }

    #[inline]
    pub unsafe fn new(n: Ptr<btree_node>) -> Self { Self::with_position(n, n.start() as i32) }

    #[inline]
    pub unsafe fn with_position(n: Ptr<btree_node>, p: i32) -> Self {
        _ = btree_iterator_generation_info_disabled::new(if !n.is_null() { n.generation() } else { !0 });
        Self { node: n, position: p }
    }

    #[inline]
    pub unsafe fn ne(self, other: Self) -> bool { !self.equals(other) }

    #[inline]
    pub unsafe fn inc(&self) -> Ptr<Self> {
        self.increment();
        self.p()
    }

    #[inline]
    pub unsafe fn equals(self, other: Self) -> bool {
        hardening_assert(
            ((self.node.is_null() && other.node.is_null()) || (!self.node.is_null() && !other.node.is_null()))
                && !c"Comparing default-constructed iterator with non-default-constructed iterator.".p().is_null(),
        );
        // Note: we use assert instead of ABSL_HARDENING_ASSERT here because this
        // changes the complexity of Equals from O(1) to O(log(N) + log(M)) where
        // N/M are sizes of the containers containing node_/other.node.
        self.node == other.node && self.position == other.position
    }

    #[inline]
    pub unsafe fn is_end_iterator(self) -> bool {
        if self.position != self.node.finish() as i32 {
            return false;
        }
        let mut node = self.node;
        while !node.is_root() {
            if node.position() != node.parent().finish() {
                return false;
            }
            node = node.parent();
        }
        true
    }

    /// Increment/decrement the iterator.
    #[inline]
    pub unsafe fn increment(&self) {
        if self.node.is_leaf() && {
            self.m().position = self.position.wrapping_add(1);
            self.position
        } < self.node.finish() as i32
        {
            return;
        }
        self.increment_slow();
    }

    pub unsafe fn increment_slow(&self) {
        let mut node = self.node;
        let mut position = self.position;
        if node.is_leaf() {
            while position == node.finish() as i32 && !node.is_root() {
                position = node.position() as i32;
                node = node.parent();
            }
            // TODO(ezb): assert we aren't incrementing end() instead of handling.
            if position == node.finish() as i32 {
                return;
            }
        } else {
            node = node.child(position.wrapping_add(1) as u8);
            while node.is_internal() {
                node = node.start_child();
            }
            position = node.start() as i32;
        }
        self.assign_move(Ptr::to(&mut Self::with_position(node, position)));
    }

    /// NOTE: this SFINAE allows for implicit conversions from iterator to
    /// const_iterator, but it specifically avoids hiding the copy constructor so
    /// that the trivial one will be used when possible.
    #[inline]
    pub unsafe fn from_btree_iterator(other: btree_iterator) -> Self {
        Self { node: other.node, position: other.position }
    }

    #[inline]
    pub unsafe fn eq(self, other: Self) -> bool { self.equals(btree_iterator::from_btree_iterator(other)) }

    /// Returns n such that n calls to ++other yields *this.
    /// Precondition: n exists.
    #[inline]
    pub unsafe fn sub(self, other: btree_iterator) -> isize {
        if self.node == other.node {
            if self.node.is_leaf() {
                return self.position.wrapping_sub(other.position) as isize;
            }
            if self.position == other.position {
                return 0;
            }
        }
        self.distance_slow(other)
    }

    #[inline]
    pub unsafe fn sub_const(self, other: Self) -> isize {
        if self.node == other.node {
            if self.node.is_leaf() {
                return self.position.wrapping_sub(other.position) as isize;
            }
            if self.position == other.position {
                return 0;
            }
        }
        self.distance_slow_const(other)
    }

    /// Accessors for the key/value the iterator is pointing at.
    #[inline]
    pub unsafe fn deref(self) -> Ptr<pair<u32, SmallVector<u8, 8>>> {
        hardening_assert_non_null(self.node);
        hardening_assert_ge(self.position, self.node.start() as i32);
        if self.position >= self.node.finish() as i32 {
            // If this assertion fails, we have tried to dereference an end()
            // iterator.
            hardening_assert(!self.is_end_iterator());
            hardening_assert_lt(self.position, self.node.finish() as i32);
        }
        self.node.value_mut(self.position as u8 as usize)
    }

    #[inline]
    pub unsafe fn deref_const(self) -> Ptr<pair<u32, SmallVector<u8, 8>>> {
        hardening_assert_non_null(self.node);
        hardening_assert_ge(self.position, self.node.start() as i32);
        if self.position >= self.node.finish() as i32 {
            // If this assertion fails, we have tried to dereference an end()
            // iterator.
            hardening_assert(!self.is_end_iterator());
            hardening_assert_lt(self.position, self.node.finish() as i32);
        }
        self.node.value(self.position as u8 as usize)
    }

    #[inline]
    pub unsafe fn arrow(self) -> Ptr<pair<u32, SmallVector<u8, 8>>> { self.deref() }

    #[inline]
    pub unsafe fn dec(&self) -> Ptr<Self> {
        self.decrement();
        self.p()
    }

    /// This SFINAE allows explicit conversions from const_iterator to
    /// iterator, but also avoids hiding the copy constructor.
    /// NOTE: the const_cast is safe because this constructor is only called by
    /// non-const methods and the container owns the nodes.
    #[inline]
    pub unsafe fn from_btree_iterator_const(other: btree_iterator) -> Self {
        _ = btree_iterator_generation_info_disabled::new(btree_iterator_generation_info_disabled::generation());
        Self { node: other.node, position: other.position }
    }

    #[inline]
    pub unsafe fn decrement(&self) {
        if self.node.is_leaf() && {
            self.m().position = self.position.wrapping_sub(1);
            self.position
        } >= self.node.start() as i32
        {
            return;
        }
        self.decrement_slow();
    }

    #[inline]
    pub unsafe fn key(self) -> Ptr<u32> { self.node.key(self.position as usize) }

    //
    // btree_iterator methods

    /// Returns n such that n calls to ++other yields *this.
    /// Precondition: n exists && (this->node != other.node ||
    /// !this->node->is_leaf() || this->position != other.position).
    /// Note: the implementation here is based on btree_node::clear_and_delete.
    pub unsafe fn distance_slow(self, other: btree_iterator) -> isize {
        let begin = other;
        let end = btree_iterator::from_btree_iterator(self);
        let mut node = begin.node;
        // We need to compensate for double counting if begin.node is a leaf node.
        let mut count = if node.is_leaf() { begin.position.wrapping_neg() } else { 0i32 } as isize;
        // First navigate to the leftmost leaf node past begin.
        if node.is_internal() {
            count = count.wrapping_add(1);
            node = node.child(begin.position.wrapping_add(1) as u8);
        }
        while node.is_internal() {
            node = node.start_child();
        }
        // Use `size_type` because `pos` needs to be able to hold `NODE_SLOTS+1`,
        // which isn't guaranteed to be a valid `field_type`.
        let mut pos = node.position() as usize;
        let mut parent = node.parent();
        loop {
            // In each iteration of the next loop, we count one leaf node and go right.
            loop {
                node = parent.child(pos as u8);
                if node.is_internal() {
                    // Navigate to the leftmost leaf under node.
                    while node.is_internal() {
                        node = node.start_child();
                    }
                    pos = node.position() as usize;
                    parent = node.parent();
                }
                if node == end.node {
                    return count.wrapping_add(end.position as isize);
                }
                if parent == end.node && pos == end.position as usize {
                    return count.wrapping_add(node.count() as isize);
                }
                // +1 is for the next internal node value.
                count = count.wrapping_add((node.count() as i32 + 1) as isize);
                pos = pos.wrapping_add(1);
                if pos > parent.finish() as usize {
                    break;
                }
            }
            // Once we've counted all children of parent, go up/right.
            loop {
                node = parent;
                pos = node.position() as usize;
                parent = node.parent();
                // -1 because we counted the value at end and shouldn't.
                if parent == end.node && pos == end.position as usize {
                    return count.wrapping_sub(1);
                }
                pos = pos.wrapping_add(1);
                if pos <= parent.finish() as usize {
                    break;
                }
            }
        }
    }

    pub unsafe fn distance_slow_const(self, other: Self) -> isize {
        let begin = other;
        let end = self;
        let mut node = begin.node;
        // We need to compensate for double counting if begin.node is a leaf node.
        let mut count = if node.is_leaf() { begin.position.wrapping_neg() } else { 0i32 } as isize;
        // First navigate to the leftmost leaf node past begin.
        if node.is_internal() {
            count = count.wrapping_add(1);
            node = node.child(begin.position.wrapping_add(1) as u8);
        }
        while node.is_internal() {
            node = node.start_child();
        }
        // Use `size_type` because `pos` needs to be able to hold `NODE_SLOTS+1`,
        // which isn't guaranteed to be a valid `field_type`.
        let mut pos = node.position() as usize;
        let mut parent = node.parent();
        loop {
            // In each iteration of the next loop, we count one leaf node and go right.
            loop {
                node = parent.child(pos as u8);
                if node.is_internal() {
                    // Navigate to the leftmost leaf under node.
                    while node.is_internal() {
                        node = node.start_child();
                    }
                    pos = node.position() as usize;
                    parent = node.parent();
                }
                if node == end.node {
                    return count.wrapping_add(end.position as isize);
                }
                if parent == end.node && pos == end.position as usize {
                    return count.wrapping_add(node.count() as isize);
                }
                // +1 is for the next internal node value.
                count = count.wrapping_add((node.count() as i32 + 1) as isize);
                pos = pos.wrapping_add(1);
                if pos > parent.finish() as usize {
                    break;
                }
            }
            // Once we've counted all children of parent, go up/right.
            loop {
                node = parent;
                pos = node.position() as usize;
                parent = node.parent();
                // -1 because we counted the value at end and shouldn't.
                if parent == end.node && pos == end.position as usize {
                    return count.wrapping_sub(1);
                }
                pos = pos.wrapping_add(1);
                if pos <= parent.finish() as usize {
                    break;
                }
            }
        }
    }

    pub unsafe fn decrement_slow(&self) {
        let mut node = self.node;
        let mut position = self.position;
        if node.is_leaf() {
            while position < node.start() as i32 && !node.is_root() {
                position = node.position() as i32 - 1;
                node = node.parent();
            }
            // TODO(ezb): assert we aren't decrementing begin() instead of handling.
            if position < node.start() as i32 {
                return;
            }
        } else {
            node = node.child(position as u8);
            while node.is_internal() {
                node = node.child(node.finish());
            }
            position = node.finish() as i32 - 1;
        }
        self.assign_move(Ptr::to(&mut Self::with_position(node, position)));
    }
}

rt::leads!(btree_iterator => pair<u32, SmallVector<u8, 8>>, |this| this.arrow());

#[repr(C)]
#[derive(Clone, Copy)]
pub struct btree {
    pub root: Ptr<btree_node>,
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
    pub parent: Ptr<btree_node>,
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
    pub unsafe fn empty_node() -> Ptr<btree_node> { EMPTY_NODE.p().cast() }

    #[inline]
    pub unsafe fn new(comp: checked_compare, alloc_: AllocatorU32) -> Self {
        Self { root: Self::empty_node(), rightmost: CompressedTupleU32::new(comp, alloc_, Self::empty_node()), size: 0 }
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        // Put static_asserts in destructor to avoid triggering them before the type
        // is complete.
        self.clear();
    }

    #[inline]
    pub unsafe fn begin(&self) -> btree_iterator { btree_iterator::new(self.leftmost()) }

    #[inline]
    pub unsafe fn end_mut(&self) -> btree_iterator {
        btree_iterator::with_position(self.rightmost_mut(), self.rightmost_mut().finish() as i32)
    }

    #[inline]
    pub unsafe fn end(&self) -> btree_iterator {
        btree_iterator::with_position(self.rightmost(), self.rightmost().finish() as i32)
    }

    /// Finds the first element whose key is greater than `key`.
    #[inline]
    pub unsafe fn upper_bound(&self, key: Ptr<u32>) -> btree_iterator {
        self.internal_end_mut(self.internal_upper_bound(key))
    }

    #[inline]
    pub unsafe fn equal_range(&self, key: Ptr<u32>) -> pair<btree_iterator, btree_iterator> {
        pair::<btree_iterator, btree_iterator>::from_pair(Ptr::to(&mut self.equal_range_mut(key)))
    }

    #[inline]
    pub unsafe fn key_comp(&self) -> Ptr<checked_compare> { self.rightmost.get_0() }

    #[inline]
    pub unsafe fn compare_keys(&self, a: u32, b: u32) -> bool { self.key_comp().call(a, b) }

    /// Size routines.
    #[inline]
    pub unsafe fn size(&self) -> usize { self.size }

    #[inline]
    pub unsafe fn empty(&self) -> bool { self.size == 0 }

    /// Internal accessor routines.
    #[inline]
    pub unsafe fn root_mut(&self) -> Ptr<btree_node> { self.root }

    #[inline]
    pub unsafe fn root(&self) -> Ptr<btree_node> { self.root }

    #[inline]
    pub unsafe fn mutable_root(&self) -> Ptr<Ptr<btree_node>> { self.root.p() }

    #[inline]
    pub unsafe fn rightmost_mut(&self) -> Ptr<btree_node> { *self.rightmost.get_mut_2() }

    #[inline]
    pub unsafe fn rightmost(&self) -> Ptr<btree_node> { *self.rightmost.get_2() }

    #[inline]
    pub unsafe fn mutable_rightmost(&self) -> Ptr<Ptr<btree_node>> { self.rightmost.get_mut_2() }

    #[inline]
    pub unsafe fn leftmost(&self) -> Ptr<btree_node> { self.root().parent() }

    /// Allocator routines.
    #[inline]
    pub unsafe fn mutable_allocator(&self) -> Ptr<AllocatorU32> { self.rightmost.get_mut_1() }

    /// Allocates a correctly aligned node of at least size bytes using the
    /// allocator.
    #[inline]
    pub unsafe fn allocate(&self, size: usize) -> Ptr<btree_node> {
        allocate::<_, allocator<AlignedType<8>>, _, _>(self.mutable_allocator(), size).cast()
    }

    /// Node creation/deletion routines.
    #[inline]
    pub unsafe fn new_internal_node(&self, position: u8, parent: Ptr<btree_node>) -> Ptr<btree_node> {
        let n = self.allocate(btree_node::internal_size());
        n.init_internal(position, parent);
        n
    }

    #[inline]
    pub unsafe fn new_leaf_node(&self, position: u8, parent: Ptr<btree_node>) -> Ptr<btree_node> {
        let n = self.allocate(btree_node::leaf_size(btree_node::NODE_SLOTS));
        n.init_leaf(position, Self::NODE_SLOTS as u8, parent);
        n
    }

    #[inline]
    pub unsafe fn new_leaf_root_node(&self, max_count: u8) -> Ptr<btree_node> {
        let n = self.allocate(btree_node::leaf_size(max_count as usize));
        n.init_leaf(/* position= */ 0, max_count, /* parent= */ n);
        n
    }

    #[inline]
    pub unsafe fn internal_end_mut(&self, iter: btree_iterator) -> btree_iterator {
        if !iter.node.is_null() { iter } else { self.end_mut() }
    }

    #[inline]
    pub unsafe fn internal_end(&self, iter: btree_iterator) -> btree_iterator {
        if !iter.node.is_null() { iter } else { self.end() }
    }

    /// Finds the first element whose key is not less than `key` and also returns
    /// whether that element is equal to `key`.
    pub unsafe fn lower_bound_equal(&self, key: Ptr<u32>) -> pair<btree_iterator, bool> {
        let res = self.internal_lower_bound(key);
        let lower = btree_iterator::from_btree_iterator_const(
            self.internal_end(btree_iterator::from_btree_iterator(res.value)),
        );
        let equal: bool = if SearchResult::<btree_iterator>::has_match() {
            SearchResult::<btree_iterator>::is_eq()
        } else {
            lower.ne(self.end()) && !self.compare_keys(*key, *lower.key())
        };
        pair::with_t1(lower, equal)
    }

    /// Finds the range of values which compare equal to key. The first member of
    /// the returned pair is equal to lower_bound(key). The second member of the
    /// pair is equal to upper_bound(key).
    pub unsafe fn equal_range_mut(&self, key: Ptr<u32>) -> pair<btree_iterator, btree_iterator> {
        let lower_and_equal = self.lower_bound_equal(key);
        let lower = lower_and_equal.first;
        if !lower_and_equal.second {
            return pair::with_t1(lower, lower);
        }
        let next = iterator::next(lower, 1);
        if !common_params::can_have_multiple_equivalent_keys() {
            // The next iterator after lower must point to a key greater than `key`.
            // Note: if this assert fails, then it may indicate that the comparator does
            // not meet the equivalence requirements for Compare
            // (see https://en.cppreference.com/w/cpp/named_req/Compare).
            return pair::with_t1(lower, next);
        }
        // Try once more to avoid the call to upper_bound() if there's only one
        // equivalent key. This should prevent all calls to upper_bound() in cases of
        // unique-containers with heterogeneous comparators in which all comparison
        // operators have the same equivalence classes.
        if next.eq(self.end_mut()) || self.compare_keys(*key, *next.key()) {
            return pair::with_t1(lower, next);
        }
        // In this case, we need to call upper_bound() to avoid worst case O(N)
        // behavior if we were to iterate over equal keys.
        pair::with_u1(lower, self.upper_bound(key))
    }

    /// Inserts a value into the btree only if it does not already exist. The
    /// boolean return value indicates whether insertion succeeded or failed.
    /// Requirement: if `key` already exists in the btree, does not consume `args`.
    /// Requirement: `key` is never referenced after consuming `args`.
    pub unsafe fn insert_unique(
        &self,
        key: Ptr<u32>,
        args: Ptr<piecewise_construct_t>,
        args_2: Ptr<tuple_1<Ptr<u32>>>,
        args_3: Ptr<tuple_0>,
    ) -> pair<btree_iterator, bool> {
        if self.empty() {
            let v = self.new_leaf_root_node(1);
            let p = self.mutable_rightmost();
            *p.m() = v;
            *self.mutable_root().m() = *p;
        }
        let res = self.internal_locate(key);
        let iter = res.value;
        if SearchResult::<btree_iterator>::has_match() {
            if SearchResult::<btree_iterator>::is_eq() {
                // The key already exists in the tree, do nothing.
                return pair::with_u1(iter, false);
            }
        } else {
            let last = Self::internal_last(iter);
            if !last.node.is_null() && !self.compare_keys(*key, *last.key()) {
                // The key already exists in the tree, do nothing.
                return pair::with_u1(last, false);
            }
        }
        pair::with_u1(self.internal_emplace(iter, args, args_2, args_3), true)
    }

    /// Erase the specified iterator from the btree. The iterator must be valid
    /// (i.e. not equal to end()).  Return an iterator pointing to the node after
    /// the one that was erased (or end() if none exists).
    /// Requirement: does not read the value at `*iter`.
    pub unsafe fn erase(&self, iter: btree_iterator) -> btree_iterator {
        iter.node.value_destroy(iter.position as u8, self.mutable_allocator());
        let internal_delete = iter.node.is_internal();
        if internal_delete {
            // Deletion of a value on an internal node. First, transfer the largest
            // value from our left child here, then erase/rebalance from that position.
            // We can get to the largest value from our left child by decrementing iter.
            let internal_iter = iter;
            iter.dec();
            internal_iter.node.transfer_usize(
                internal_iter.position as usize,
                iter.position as usize,
                iter.node,
                self.mutable_allocator(),
            );
        } else {
            // Shift values after erased position in leaf. In the internal case, we
            // don't need to do this because the leaf position is the end of the node.
            let transfer_from = iter.position.wrapping_add(1) as u8;
            let num_to_transfer = iter.node.finish().wrapping_sub(transfer_from);
            iter.node.transfer_n(
                num_to_transfer as usize,
                iter.position as usize,
                transfer_from as usize,
                iter.node,
                self.mutable_allocator(),
            );
        }
        // Update node finish and container size.
        iter.node.set_finish(iter.node.finish().wrapping_sub(1));
        self.m().size = self.size.wrapping_sub(1);
        // We want to return the next value after the one we just erased. If we
        // erased from an internal node (internal_delete == true), then the next
        // value is ++(++iter). If we erased from a leaf node (internal_delete ==
        // false) then the next value is ++iter. Note that ++iter may point to an
        // internal node and the value in the internal node may move to a leaf node
        // (iter.node) when rebalancing is performed at the leaf level.

        let res = self.rebalance_after_delete(iter);
        // If we erased from an internal node, advance the iterator.
        if internal_delete {
            res.inc();
        }
        res
    }

    /// Deletion helper routines.
    pub unsafe fn rebalance_after_delete(&self, mut iter: btree_iterator) -> btree_iterator {
        // Merge/rebalance as we walk back up the tree.
        let mut res = iter;
        let mut first_iteration = true;
        loop {
            if iter.node == self.root_mut() {
                self.try_shrink();
                if self.empty() {
                    return self.end_mut();
                }
                break;
            }
            if iter.node.count() as u32 >= Self::MIN_NODE_VALUES {
                break;
            }
            let merged = self.try_merge_or_rebalance(iter.p());
            // On the first iteration, we should update `res` with `iter` because `res`
            // may have been invalidated.
            if first_iteration {
                res = iter;
                first_iteration = false;
            }
            if !merged {
                break;
            }
            iter.position = iter.node.position() as i32;
            iter.node = iter.node.parent();
        }
        // Adjust our return value. If we're pointing at the end of a node, advance
        // the iterator.
        if res.position == res.node.finish() as i32 {
            res.position = res.node.finish() as i32 - 1;
            res.inc();
        }
        res
    }

    /// Erases range. Returns the number of keys erased and an iterator pointing
    /// to the element after the last erased element.
    /// Note: we tried implementing this more efficiently by erasing all of the
    /// elements in [begin, end) at once and then doing rebalancing once at the end
    /// (rather than interleaving deletion and rebalancing), but that adds a lot of
    /// complexity, which seems to outweigh the performance win.
    pub unsafe fn erase_range(&self, mut begin: btree_iterator, end: btree_iterator) -> pair<usize, btree_iterator> {
        let count = end.sub(btree_iterator::from_btree_iterator(begin)) as usize;
        if count == 0 {
            return pair::<usize, btree_iterator>::with_u1_i32_move(0, begin);
        }
        if count == self.size {
            self.clear();
            return pair::with_u1(count, self.end_mut());
        }
        if begin.node == end.node {
            begin.node.remove_values(
                begin.position as u8,
                end.position.wrapping_sub(begin.position) as u8,
                self.mutable_allocator(),
            );
            self.m().size = self.size.wrapping_sub(count);
            let a = self.rebalance_after_delete(begin);
            return pair::with_u1(count, a);
        }
        let target_size = self.size.wrapping_sub(count);
        while self.size > target_size {
            if begin.node.is_leaf() {
                let remaining_to_erase = self.size.wrapping_sub(target_size);
                let remaining_in_node = (begin.node.finish() as i32).wrapping_sub(begin.position) as usize;
                let to_erase = remaining_to_erase.min(remaining_in_node) as u8;
                begin.node.remove_values(begin.position as u8, to_erase, self.mutable_allocator());
                self.m().size = self.size.wrapping_sub(to_erase as usize);
                begin = self.rebalance_after_delete(begin);
            } else {
                begin = self.erase(begin);
            }
        }
        pair::with_u1(count, begin)
    }

    /// Clear the btree, deleting all of the values it contains.
    pub unsafe fn clear(&self) {
        if !self.empty() {
            btree_node::clear_and_delete(self.root_mut(), self.mutable_allocator());
        }
        let p = self.mutable_rightmost();
        *p.m() = Self::empty_node();
        *self.mutable_root().m() = *p;
        self.m().size = 0;
    }

    /// Rebalances or splits the node iter points to.
    pub unsafe fn rebalance_or_split(&self, iter: Ptr<btree_iterator>) {
        let node = iter.node.p();
        let insert_position = iter.position.p();
        // First try to make room on the node by rebalancing.
        let mut parent = (*node).parent();
        if *node != self.root_mut() {
            if (*node).position() > parent.start() {
                // Try rebalancing with our left sibling.
                let left = parent.child((*node).position().wrapping_sub(1));
                if (left.count() as u32) < Self::NODE_SLOTS {
                    // We bias rebalancing based on the position being inserted. If we're
                    // inserting at the end of the right node then we bias rebalancing to
                    // fill up the left node.
                    let mut to_move = (Self::NODE_SLOTS.wrapping_sub(left.count() as u32)
                        / (1 + ((*insert_position as u8 as u32) < Self::NODE_SLOTS) as i32) as u32)
                        as u8;
                    to_move = to_move.max(1);
                    if *insert_position as u8 as i32 - to_move as i32 >= (*node).start() as i32
                        || (left.count() as u32).wrapping_add(to_move as u32) < Self::NODE_SLOTS
                    {
                        left.rebalance_right_to_left(to_move, *node, self.mutable_allocator());
                        *insert_position.m() = *insert_position as u8 as i32 - to_move as i32;
                        if *insert_position < (*node).start() as i32 {
                            *insert_position.m() = (*insert_position).wrapping_add(left.count() as i32).wrapping_add(1);
                            *node.m() = left;
                        }
                        return;
                    }
                }
            }
            if (*node).position() < parent.finish() {
                // Try rebalancing with our right sibling.
                let right = parent.child((*node).position().wrapping_add(1));
                if (right.count() as u32) < Self::NODE_SLOTS {
                    // We bias rebalancing based on the position being inserted. If we're
                    // inserting at the beginning of the left node then we bias rebalancing
                    // to fill up the right node.
                    let mut to_move = (Self::NODE_SLOTS.wrapping_sub(right.count() as u32)
                        / (1 + (*insert_position > (*node).start() as i32) as i32) as u32)
                        as u8;
                    to_move = to_move.max(1);
                    if *insert_position as u8 as i32 <= (*node).finish() as i32 - to_move as i32
                        || (right.count() as u32).wrapping_add(to_move as u32) < Self::NODE_SLOTS
                    {
                        (*node).rebalance_left_to_right(to_move, right, self.mutable_allocator());
                        if *insert_position > (*node).finish() as i32 {
                            *insert_position.m() =
                                (*insert_position).wrapping_sub((*node).count() as i32).wrapping_sub(1);
                            *node.m() = right;
                        }
                        return;
                    }
                }
            }
            // Rebalancing failed, make sure there is room on the parent node for a new
            // value.
            if parent.count() as u32 == Self::NODE_SLOTS {
                let mut parent_iter = btree_iterator::with_position(parent, (*node).position() as i32);
                self.rebalance_or_split(parent_iter.p());
                parent = (*node).parent();
            }
        } else {
            // Rebalancing not possible because this is the root node.
            // Create a new root node and set the current root node as the child of the
            // new root.
            parent = self.new_internal_node(/* position= */ 0, parent);
            parent.set_generation(self.root_mut().generation());
            parent.init_child(parent.start(), *node);
            *self.mutable_root().m() = parent;
            // If the former root was a leaf node, then it's now the rightmost node.
        }
        // Split the node.
        let split_node: Ptr<btree_node>;
        if (*node).is_leaf() {
            split_node = self.new_leaf_node((*node).position().wrapping_add(1), parent);
            (*node).split(*insert_position, split_node, self.mutable_allocator());
            if self.rightmost_mut() == *node {
                *self.mutable_rightmost().m() = split_node;
            }
        } else {
            split_node = self.new_internal_node((*node).position().wrapping_add(1), parent);
            (*node).split(*insert_position, split_node, self.mutable_allocator());
        }
        if *insert_position > (*node).finish() as i32 {
            *insert_position.m() = (*insert_position).wrapping_sub((*node).count() as i32).wrapping_sub(1);
            *node.m() = split_node;
        }
    }

    /// Merges the values of left, right and the delimiting key on their parent
    /// onto left, removing the delimiting key and deleting right.
    pub unsafe fn merge_nodes(&self, left: Ptr<btree_node>, right: Ptr<btree_node>) {
        left.merge(right, self.mutable_allocator());
        if self.rightmost_mut() == right {
            *self.mutable_rightmost().m() = left;
        }
    }

    /// Tries to merge node with its left or right sibling, and failing that,
    /// rebalance with its left or right sibling. Returns true if a merge
    /// occurred, at which point it is no longer valid to access node. Returns
    /// false if no merging took place.
    pub unsafe fn try_merge_or_rebalance(&self, iter: Ptr<btree_iterator>) -> bool {
        let parent = iter.node.parent();
        if iter.node.position() > parent.start() {
            // Try merging with our left sibling.
            let left = parent.child(iter.node.position().wrapping_sub(1));
            if 1 + left.count() as u32 + iter.node.count() as u32 <= Self::NODE_SLOTS {
                iter.m().position = iter.position.wrapping_add(1 + left.count() as i32);
                self.merge_nodes(left, iter.node);
                iter.m().node = left;
                return true;
            }
        }
        if iter.node.position() < parent.finish() {
            // Try merging with our right sibling.
            let right = parent.child(iter.node.position().wrapping_add(1));
            if 1 + iter.node.count() as u32 + right.count() as u32 <= Self::NODE_SLOTS {
                self.merge_nodes(iter.node, right);
                return true;
            }
            // Try rebalancing with our right sibling. We don't perform rebalancing if
            // we deleted the first element from iter->node and the node is not
            // empty. This is a small optimization for the common pattern of deleting
            // from the front of the tree.
            if right.count() as u32 > Self::MIN_NODE_VALUES
                && (iter.node.count() == 0 || iter.position > iter.node.start() as i32)
            {
                let mut to_move = ((right.count() as i32 - iter.node.count() as i32) / 2) as u8;
                to_move = to_move.min(right.count().wrapping_sub(1));
                iter.node.rebalance_right_to_left(to_move, right, self.mutable_allocator());
                return false;
            }
        }
        if iter.node.position() > parent.start() {
            // Try rebalancing with our left sibling. We don't perform rebalancing if
            // we deleted the last element from iter->node and the node is not
            // empty. This is a small optimization for the common pattern of deleting
            // from the back of the tree.
            let left = parent.child(iter.node.position().wrapping_sub(1));
            if left.count() as u32 > Self::MIN_NODE_VALUES
                && (iter.node.count() == 0 || iter.position < iter.node.finish() as i32)
            {
                let mut to_move = ((left.count() as i32 - iter.node.count() as i32) / 2) as u8;
                to_move = to_move.min(left.count().wrapping_sub(1));
                left.rebalance_left_to_right(to_move, iter.node, self.mutable_allocator());
                iter.m().position = iter.position.wrapping_add(to_move as i32);
                return false;
            }
        }
        false
    }

    /// Tries to shrink the height of the tree by 1.
    pub unsafe fn try_shrink(&self) {
        let orig_root = self.root_mut();
        if orig_root.count() > 0 {
            return;
        }
        // Deleted the last item on the root node, shrink the height of the tree.
        if orig_root.is_leaf() {
            let p = self.mutable_rightmost();
            *p.m() = Self::empty_node();
            *self.mutable_root().m() = *p;
        } else {
            let child = orig_root.start_child();
            child.make_root();
            *self.mutable_root().m() = child;
        }
        btree_node::clear_and_delete(orig_root, self.mutable_allocator());
    }

    /// Returns an iterator pointing to the first value >= the value "iter" is
    /// pointing at. Note that "iter" might be pointing to an invalid location such
    /// as iter.position == iter.node->finish(). This routine simply moves iter
    /// up in the tree to a valid location. Requires: iter.node is non-null.
    #[inline]
    pub unsafe fn internal_last(mut iter: btree_iterator) -> btree_iterator {
        while iter.position == iter.node.finish() as i32 {
            iter.position = iter.node.position() as i32;
            iter.node = iter.node.parent();
            if iter.node.is_leaf() {
                iter.node = Ptr::null();
                break;
            }
        }
        iter
    }

    /// Emplaces a value into the btree immediately before iter. Requires that
    /// key(v) <= iter.key() and (--iter).key() <= key(v).
    #[inline]
    pub unsafe fn internal_emplace(
        &self,
        mut iter: btree_iterator,
        args: Ptr<piecewise_construct_t>,
        args_2: Ptr<tuple_1<Ptr<u32>>>,
        args_3: Ptr<tuple_0>,
    ) -> btree_iterator {
        if iter.node.is_internal() {
            // We can't insert on an internal node. Instead, we'll insert after the
            // previous value which is guaranteed to be on a leaf node.
            iter.dec();
            iter.position = iter.position.wrapping_add(1);
        }
        let max_count = iter.node.max_count();
        let alloc_ = self.mutable_allocator();
        let transfer_and_delete = move |old_node: Ptr<btree_node>, new_node: Ptr<btree_node>| {
            new_node.transfer_n(
                old_node.count() as usize,
                new_node.start() as usize,
                old_node.start() as usize,
                old_node,
                alloc_,
            );
            new_node.set_finish(old_node.finish());
            old_node.set_finish(old_node.start());
            new_node.set_generation(old_node.generation());
            btree_node::clear_and_delete(old_node, alloc_);
        };
        let replace_leaf_root_node = {
            let iter = iter.p();
            move |new_node_size: u8| {
                let old_root = iter.node;
                iter.m().node = self.new_leaf_root_node(new_node_size);
                let new_root = iter.node;
                transfer_and_delete(old_root, new_root);
                let p = self.mutable_rightmost();
                *p.m() = new_root;
                *self.mutable_root().m() = *p;
            }
        };
        let mut replaced_node = false;
        if iter.node.count() == max_count {
            // Make room in the leaf for the new item.
            if (max_count as u32) < Self::NODE_SLOTS {
                // Insertion into the root where the root is smaller than the full node
                // size. Simply grow the size of the root node.
                replace_leaf_root_node((Self::NODE_SLOTS as i32).min(2 * max_count as i32) as u8);
                replaced_node = true;
            } else {
                self.rebalance_or_split(iter.p());
            }
        }
        iter.node.emplace_value(iter.position as u8, alloc_, args, args_2, args_3);
        self.m().size = self.size.wrapping_add(1);
        iter
    }

    /// Returns an iterator pointing to the leaf position at which key would
    /// reside in the tree, unless there is an exact match - in which case, the
    /// result may not be on a leaf. When there's a three-way comparator, we can
    /// return whether there was an exact match. This allows the caller to avoid a
    /// subsequent comparison to determine if an exact match was made, which is
    /// important for keys with expensive comparison, such as strings.
    #[inline]
    pub unsafe fn internal_locate(&self, key: Ptr<u32>) -> SearchResult<btree_iterator> {
        let mut iter = btree_iterator::new(self.root());
        loop {
            let res = iter.node.lower_bound(key, self.key_comp());
            iter.position = res.value as i32;
            if SearchResult::<usize>::is_eq() {
                return SearchResult::<btree_iterator>::with_value(iter, MatchKind::Eq);
            }
            // Note: in the non-key-compare-to case, we don't need to walk all the way
            // down the tree if the keys are equal, but determining equality would
            // require doing an extra comparison on each node on the way down, and we
            // will need to go all the way to the leaf node in the expected case.
            if iter.node.is_leaf() {
                break;
            }
            iter.node = iter.node.child(iter.position as u8);
        }
        // Note: in the non-key-compare-to case, the key may actually be equivalent
        // here (and the MatchKind::Ne is ignored).
        SearchResult::<btree_iterator>::with_value(iter, MatchKind::Ne)
    }

    /// Internal routine which implements lower_bound().
    pub unsafe fn internal_lower_bound(&self, key: Ptr<u32>) -> SearchResult<btree_iterator> {
        if !common_params::can_have_multiple_equivalent_keys() {
            let mut ret_ = self.internal_locate(key);
            ret_.value = Self::internal_last(ret_.value);
            return ret_;
        }
        let mut iter = btree_iterator::new(self.root());
        let mut res = rt::room!(SearchResult<usize>);
        let mut seen_eq = false;
        loop {
            res = iter.node.lower_bound(key, self.key_comp());
            iter.position = res.value as i32;
            if iter.node.is_leaf() {
                break;
            }
            seen_eq = seen_eq || SearchResult::<usize>::is_eq();
            iter.node = iter.node.child(iter.position as u8);
        }
        if SearchResult::<usize>::is_eq() {
            return SearchResult::<btree_iterator>::with_value(iter, MatchKind::Eq);
        }
        SearchResult::<btree_iterator>::with_value(
            Self::internal_last(iter),
            if seen_eq { MatchKind::Eq } else { MatchKind::Ne },
        )
    }

    /// Internal routine which implements upper_bound().
    pub unsafe fn internal_upper_bound(&self, key: Ptr<u32>) -> btree_iterator {
        let mut iter = btree_iterator::new(self.root());
        loop {
            iter.position = iter.node.upper_bound(key, *self.key_comp()) as i32;
            if iter.node.is_leaf() {
                break;
            }
            iter.node = iter.node.child(iter.position as u8);
        }
        Self::internal_last(iter)
    }
}

pub static EMPTY_NODE: rt::Const<EmptyNodeType> =
    rt::Const::new(EmptyNodeType { parent: EMPTY_NODE.p().cast(), position: 0, start: 0, finish: 0, max_count: 1 });
