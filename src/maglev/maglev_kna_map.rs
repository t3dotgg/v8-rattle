// Copyright 2026 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/maglev/maglev-kna-map.h

use std::marker::PhantomData;
use std::ptr;
use crate::include::v8_maybe::{Dtor, New, NewWithZone, OpAssign};
use crate::lib::compare::{CmpUnspecifiedParam, lt_strong_ordering_2};
use crate::lib::functional::equal_to;
use crate::lib::new::launder;
use crate::lib::tuple::{NewWithFn, forward_as_tuple, forward_as_tuple_2, forward_as_tuple_with_arg, tuple_1, tuple_1_2};
use crate::lib::utility::{
    NewPiecewiseConstructTI32, NewWithN, PIECEWISE_CONSTRUCT, PairKnaMapIterator_2, PairPropertyKey, PairValueNodePair,
    cmp, pair,
};
use crate::src::base::logging::check_lt;
use crate::src::base::small_vector::{SmallVector, SmallVectorLeafNode_3};
use crate::src::copies::base::small_vector::INLINE_SIZE_64;
use crate::src::copies::lib::tuple::{TupleValueNode, cmp_value_node, eq_i32};
use crate::src::copies::lib::utility::eq_value_node;
use crate::src::copies::maglev::maglev_known_node_aspects::{
    MaybeEmptyAspectIncludesClosure, MaybeNullAspectIncludesClosure, RemapPropertyAndContextNodesClosure,
};
use crate::src::flags::flags::V8_FLAGS;
use crate::src::maglev::maglev_ir::{LoadFixedArrayElement, PropertyKey, ValueNode};
use crate::src::maglev::maglev_known_node_aspects::{
    AvailableExpression, DestructivelyMergeWith, Includes, IsCompatibleWithLoopHeaderClosure,
    KnownNodeAspectsClearUnstableNodeAspectsForElementsTransitionClosure_2, KnownNodeAspectsClosure,
    KnownNodeAspectsClosure_2, KnownNodeAspectsClosure_3, KnownNodeAspectsMergeClosure, KnownNodeAspectsMergeClosure_2,
    KnownNodeAspectsMergeClosure_3, KnownNodeAspectsMergeForLoopClosure, KnownNodeAspectsMergeForLoopClosure_10,
    KnownNodeAspectsMergeForLoopClosure_11, KnownNodeAspectsMergeForLoopClosure_2,
    KnownNodeAspectsMergeForLoopClosure_3, KnownNodeAspectsMergeForLoopClosure_4,
    KnownNodeAspectsMergeForLoopClosure_6, KnownNodeAspectsMergeForLoopClosure_7,
    KnownNodeAspectsMergeForLoopClosure_8, KnownNodeAspectsMergeForLoopClosure_9,
    KnownNodeAspectsRemoveBackedgeNodesIfClosure_2, KnownNodeAspectsRemoveBackedgeNodesIfClosure_4,
    KnownNodeAspectsRemoveBackedgeNodesIfClosure_5, KnownNodeAspectsRemoveBackedgeNodesIfClosure_7, NodeInfo,
    UnwrapIdentitiesAndPhisInKeysClosure,
};
use crate::src::zone::zone::Zone;
use crate::third_party::googletest::src::googletest::include::gtest::gtest;
use crate::third_party::googletest::src::googletest::include::gtest::gtest::Eq_2;
#[cfg(feature = "unittests")]
use crate::lib::utility::PairI32;
#[cfg(feature = "unittests")]
use crate::src::base::small_vector::SmallVectorLeafNode_4;
#[cfg(feature = "unittests")]
use crate::test_::unittests::copies::src::maglev::maglev_kna_map;
#[cfg(feature = "unittests")]
use crate::test_::unittests::maglev::maglev_kna_map_unittest::{
    KnaMapTestCopyOnWriteAndPoolFreelistReuseTestTestBodyClosure,
    KnaMapTestDestructivelyMergeWithNodeInfoAndAvailableExpressionFlavorsTestTestBodyClosure,
    KnaMapTestDestructivelyMergeWithNodeInfoAndAvailableExpressionFlavorsTestTestBodyClosure_2,
    KnaMapTestDestructivelyMergeWithNodeInfoAndAvailableExpressionFlavorsTestTestBodyClosure_3,
    KnaMapTestDestructivelyMergeWithNodeInfoAndAvailableExpressionFlavorsTestTestBodyClosure_4,
    KnaMapTestEraseAllInSharedLeafDoesNotAllocateNewLeafTestTestBodyClosure,
    KnaMapTestFindConstVsMutableAndSharedInnerMapDestructiveMergeTestTestBodyClosure,
    KnaMapTestRunRandomizedDifferentialAgainstStdMapClosure, KnaMapTestRunRandomizedDifferentialAgainstStdMapClosure4,
    KnaMapTestRunRandomizedDifferentialAgainstStdMapClosure4_3,
    KnaMapTestRunRandomizedDifferentialAgainstStdMapClosure4_4,
    KnaMapTestRunRandomizedDifferentialAgainstStdMapClosure4_5,
    KnaMapTestRunRandomizedDifferentialAgainstStdMapClosure8,
    KnaMapTestRunRandomizedDifferentialAgainstStdMapClosure8_3,
    KnaMapTestRunRandomizedDifferentialAgainstStdMapClosure8_4,
    KnaMapTestRunRandomizedDifferentialAgainstStdMapClosure8_5,
    KnaMapTestRunRandomizedDifferentialAgainstStdMapClosure_2, MockAvailableExpression, MockNodeInfo,
};
use rt::offset_of;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DefaultMergeFunc {
    pub _empty: u8,
}

impl DefaultMergeFunc {
    #[inline]
    pub unsafe fn call<Key: Copy>(self, p1: *const Key, lhs: *mut ValueNode, rhs: *mut ValueNode) -> bool { lhs == rhs }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NeverKeepLhsOnly {
    pub _empty: u8,
}

impl NeverKeepLhsOnly {
    #[inline]
    pub unsafe fn call<Key: Copy, Value: Copy>(self, p1: *const Key, p2: *mut Value) -> bool { false }
}

/// A Copy-on-Write (CoW) B+Tree map backed by a Zone-allocated freelist pool.
///
/// Values live exclusively in LeafNodes (up to MAX_KEYS sorted key-value pairs
/// per leaf); InternalNodes hold only separator keys and child pointers. Cloning
/// a map is O(1) (increments root->ref_count). Mutations unshare only the
/// root-to-leaf path on demand, and nodes whose ref_count drops to 0 are
/// recycled via Pool's intrusive freelists.
///
/// Pointer / reference invalidation contract:
/// - Raw pointers and references to entries (`Value&` from `operator[]`, or
///   `iterator` from `find()`/`try_emplace()`/`emplace()`/`insert()`) are
///   invalidated by any subsequent insertion, erasure, merge, or copy
///   construction/assignment (`Clone`) of the map, which may shift entries
///   within a leaf, split/coalesce leaves, or unshare a leaf into a new node.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct KnaMap_2<Key, Value, const MAX_KEYS: usize, const N: usize> {
    pub root: *mut TreeNodeBase<Key, Value, MAX_KEYS>,
    pub pool: *mut KnaMapPool<Key, Value, MAX_KEYS, LeafNode_2<Key, Value, MAX_KEYS>, N>,
    pub size: u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct KnaMap<Key, Value, const MAX_KEYS: usize, const N: usize> {
    pub root: *mut TreeNodeBase<Key, Value, MAX_KEYS>,
    pub pool: *mut KnaMapPool<Key, Value, MAX_KEYS, LeafNode<Key, Value, MAX_KEYS>, N>,
    pub size: u32,
}

pub type KnaMapI32 = KnaMap<i32, KnaMap_2<i32, i32, 4, 5>, 4, 5>;

pub type KnaMapValueNode = KnaMap<pair<*mut ValueNode, *mut ValueNode>, *mut ValueNode, 8, 9>;

pub type KnaMapPropertyKey = KnaMap<PropertyKey, KnaMap<*mut ValueNode, *mut ValueNode, 8, 9>, 8, 9>;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct KnaMapPool<Key, Value, const MAX_KEYS: usize, T, const N: usize> {
    pub zone: *mut Zone,
    pub free_leaves: *mut T,
    pub free_internals: *mut InternalNode<Key, Value, MAX_KEYS, N>,
    pub _of: PhantomData<Value>,
}

impl<Key: Copy, Value: Copy, const MAX_KEYS: usize, T: Copy, const N: usize> KnaMapPool<Key, Value, MAX_KEYS, T, N> {
    #[inline]
    pub unsafe fn new(z: *mut Zone) -> Self {
        Self { zone: z, free_leaves: ptr::null_mut(), free_internals: ptr::null_mut(), _of: PhantomData }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct KnaMapConstIterator<Key, Value, const MAX_KEYS: usize, T, const N: usize> {
    pub leaf: *const T,
    pub idx: u16,
    pub depth: u16,
    pub stack: [ConstIteratorStackEntry<Key, Value, MAX_KEYS, N>; MAX_DEPTH],
    pub _of: PhantomData<Value>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConstIteratorStackEntry<Key, Value, const MAX_KEYS: usize, const N: usize> {
    pub node: *const InternalNode<Key, Value, MAX_KEYS, N>,
    pub child_idx: u16,
    pub _of: PhantomData<Value>,
}

impl<Key: Copy, Value: Copy, const MAX_KEYS: usize, T: Copy, const N: usize>
    KnaMapConstIterator<Key, Value, MAX_KEYS, T, N>
{
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        (*this).leaf = ptr::null();
        (*this).idx = 0;
        (*this).depth = 0;
    }

    #[inline]
    pub unsafe fn construct_with_leaf(this: *mut Self, leaf: *const T, idx: u16) {
        (*this).leaf = leaf;
        (*this).idx = idx;
        (*this).depth = 0;
    }

    #[inline]
    pub unsafe fn construct_with_root(this: *mut Self, root: *const TreeNodeBase<Key, Value, MAX_KEYS>) {
        (*this).leaf = ptr::null();
        (*this).idx = 0;
        (*this).depth = 0;
        if root.is_null() {
            return;
        }
        Self::descend_to_leftmost(this, root);
    }

    #[inline]
    pub unsafe fn deref(this: *const Self) -> *const pair<Key, Value>
    where
        T: Entries<Key, Value>,
    {
        <T as Entries<Key, Value>>::entries((*this).leaf).offset((*this).idx as isize)
    }

    #[inline]
    pub unsafe fn arrow(this: *const Self) -> *const pair<Key, Value>
    where
        T: Entries<Key, Value>,
    {
        <T as Entries<Key, Value>>::entries((*this).leaf).offset((*this).idx as isize)
    }

    #[inline]
    pub unsafe fn eq(this: *const Self, other: *const Self) -> bool {
        (*this).leaf == (*other).leaf && (*this).idx == (*other).idx
    }

    #[inline]
    pub unsafe fn ne(this: *const Self, other: *const Self) -> bool { !Self::eq(this, other) }

    #[inline]
    pub unsafe fn skip_current_leaf(this: *mut Self) {
        // DCHECK_NOT_NULL(leaf);
        // DCHECK(can_advance);
        Self::advance_to_next_leaf(this);
    }

    #[inline]
    pub unsafe fn current_leaf(this: *const Self) -> *const T { (*this).leaf }

    #[inline]
    pub unsafe fn current_index(this: *const Self) -> u16 { (*this).idx }

    #[inline]
    pub unsafe fn descend_to_leftmost(this: *mut Self, mut curr: *const TreeNodeBase<Key, Value, MAX_KEYS>) {
        while !(*curr).is_leaf {
            let internal = curr as *const InternalNode<Key, Value, MAX_KEYS, N>;
            // DCHECK_LT(depth, MAX_DEPTH);
            *(&raw mut (*this).stack as *mut ConstIteratorStackEntry<Key, Value, MAX_KEYS, N>).offset({
                let v = (*this).depth;
                (*this).depth = v.wrapping_add(1);
                v
            }
                as isize) =
                ConstIteratorStackEntry::<Key, Value, MAX_KEYS, N> { node: internal, child_idx: 0, _of: PhantomData };
            curr = (*internal).children[0];
        }
        (*this).leaf = curr as *const T;
        (*this).idx = 0;
    }

    #[inline]
    pub unsafe fn advance_to_next_leaf(this: *mut Self) {
        while (*this).depth > 0 {
            let top = (&raw mut (*this).stack as *mut ConstIteratorStackEntry<Key, Value, MAX_KEYS, N>)
                .offset(((*this).depth as i32 - 1) as isize);
            (*top).child_idx = (*top).child_idx.wrapping_add(1);
            if (*top).child_idx <= (*(*top).node).base.num_keys {
                Self::descend_to_leftmost(
                    this,
                    *(&raw const (*(*top).node).children as *const *mut TreeNodeBase<Key, Value, MAX_KEYS>)
                        .offset((*top).child_idx as isize),
                );
                return;
            }
            (*this).depth = (*this).depth.wrapping_sub(1);
        }
        (*this).leaf = ptr::null();
        (*this).idx = 0;
    }
}

impl<Key: Copy, Value: Copy, const MAX_KEYS: usize, const N: usize>
    KnaMapConstIterator<Key, Value, MAX_KEYS, LeafNode_2<Key, Value, MAX_KEYS>, N>
{
    #[inline]
    pub unsafe fn inc(this: *mut Self) -> *mut Self {
        // DCHECK_NOT_NULL(leaf);
        // DCHECK(can_advance);
        (*this).idx = (*this).idx.wrapping_add(1);
        if (*this).idx < (*(*this).leaf).base.num_keys {
            return this;
        }
        Self::advance_to_next_leaf(this);
        this
    }
}

impl<Key: Copy, Value: Copy, const MAX_KEYS: usize, const N: usize>
    KnaMapConstIterator<Key, Value, MAX_KEYS, LeafNode<Key, Value, MAX_KEYS>, N>
{
    #[inline]
    pub unsafe fn inc(this: *mut Self) -> *mut Self {
        // DCHECK_NOT_NULL(leaf);
        // DCHECK(can_advance);
        (*this).idx = (*this).idx.wrapping_add(1);
        if (*this).idx < (*(*this).leaf).base.num_keys {
            return this;
        }
        Self::advance_to_next_leaf(this);
        this
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct KnaMapIterator<Key, Value, const MAX_KEYS: usize = 8> {
    pub ptr: *mut pair<Key, Value>,
}

impl<Key: Copy, Value: Copy, const MAX_KEYS: usize> KnaMapIterator<Key, Value, MAX_KEYS> {
    #[inline]
    pub unsafe fn new(ptr: *mut pair<Key, Value>) -> Self { Self { ptr } }

    #[inline]
    pub unsafe fn arrow(self) -> *mut pair<Key, Value> { self.ptr }

    #[inline]
    pub unsafe fn eq<const N: usize>(
        self,
        other: *const KnaMapConstIterator<Key, Value, MAX_KEYS, LeafNode<Key, Value, MAX_KEYS>, N>,
    ) -> bool {
        self.ptr as *const pair<Key, Value>
            == if !KnaMapConstIterator::current_leaf(other).is_null() {
                KnaMapConstIterator::deref(other)
            } else {
                ptr::null::<pair<Key, Value>>()
            }
    }

    #[inline]
    pub unsafe fn ne<const N: usize>(
        self,
        other: *const KnaMapConstIterator<Key, Value, MAX_KEYS, LeafNode<Key, Value, MAX_KEYS>, N>,
    ) -> bool {
        !self.eq(other)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TreeNodeBase<Key, Value, const MAX_KEYS: usize = 8> {
    pub ref_count: u32,
    pub num_keys: u16,
    pub is_leaf: bool,
    pub _of: PhantomData<(Key, Value)>,
}

#[repr(C, align(8))]
#[derive(Clone, Copy)]
pub struct LeafNode_2<Key, Value, const MAX_KEYS: usize = 8> {
    pub base: TreeNodeBase<Key, Value, MAX_KEYS>,
    pub storage: [rt::Room<pair<Key, Value>>; MAX_KEYS],
}

impl<Key: Copy, Value: Copy, const MAX_KEYS: usize> LeafNode_2<Key, Value, MAX_KEYS> {
    #[inline(always)]
    pub unsafe fn next_free(&self) -> *mut *mut LeafNode_2<Key, Value, MAX_KEYS> {
        &raw const self.storage as *mut *mut LeafNode_2<Key, Value, MAX_KEYS>
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LeafNode<Key, Value, const MAX_KEYS: usize = 8> {
    pub base: TreeNodeBase<Key, Value, MAX_KEYS>,
    pub storage: [rt::Room<pair<Key, Value>>; MAX_KEYS],
}

impl<Key: Copy, Value: Copy, const MAX_KEYS: usize> LeafNode<Key, Value, MAX_KEYS> {
    #[inline(always)]
    pub unsafe fn next_free(&self) -> *mut *mut LeafNode<Key, Value, MAX_KEYS> {
        &raw const self.storage as *mut *mut LeafNode<Key, Value, MAX_KEYS>
    }
}

impl<Key: Copy, Value: Copy, const MAX_KEYS: usize> LeafNode_2<Key, Value, MAX_KEYS> {
    #[inline]
    pub unsafe fn entries_mut(this: *mut Self) -> *mut pair<Key, Value> {
        launder::<*mut pair<Key, Value>>(&raw mut (*this).storage as *mut pair<Key, Value>)
    }

    #[inline]
    pub unsafe fn entries(this: *const Self) -> *const pair<Key, Value> {
        launder(&raw const (*this).storage as *const pair<Key, Value>)
    }

    #[inline]
    pub unsafe fn key(this: *const Self, i: usize) -> *const Key { &raw const (*Self::entries(this).add(i)).first }

    #[inline]
    pub unsafe fn value(this: *mut Self, i: usize) -> *mut Value { &raw mut (*Self::entries_mut(this).add(i)).second }
}

impl<Key: Copy, Value: Copy, const MAX_KEYS: usize> LeafNode<Key, Value, MAX_KEYS> {
    #[inline]
    pub unsafe fn entries_mut(this: *mut Self) -> *mut pair<Key, Value> {
        launder::<*mut pair<Key, Value>>(&raw mut (*this).storage as *mut pair<Key, Value>)
    }

    #[inline]
    pub unsafe fn entries(this: *const Self) -> *const pair<Key, Value> {
        launder(&raw const (*this).storage as *const pair<Key, Value>)
    }

    #[inline]
    pub unsafe fn key(this: *const Self, i: usize) -> *const Key { &raw const (*Self::entries(this).add(i)).first }

    #[inline]
    pub unsafe fn value(this: *mut Self, i: usize) -> *mut Value { &raw mut (*Self::entries_mut(this).add(i)).second }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InternalNode<Key, Value, const MAX_KEYS: usize, const N: usize> {
    pub base: TreeNodeBase<Key, Value, MAX_KEYS>,
    pub key_storage: [rt::Room<Key>; MAX_KEYS],
    pub children: [*mut TreeNodeBase<Key, Value, MAX_KEYS>; N],
    pub _of: PhantomData<Value>,
}

impl<Key: Copy, Value: Copy, const MAX_KEYS: usize, const N: usize> InternalNode<Key, Value, MAX_KEYS, N> {
    #[inline(always)]
    pub unsafe fn next_free(&self) -> *mut *mut InternalNode<Key, Value, MAX_KEYS, N> {
        &raw const self.children as *mut *mut InternalNode<Key, Value, MAX_KEYS, N>
    }
}

impl<Key: Copy, Value: Copy, const MAX_KEYS: usize, const N: usize> InternalNode<Key, Value, MAX_KEYS, N> {
    #[inline]
    pub unsafe fn keys_mut(this: *mut Self) -> *mut Key {
        launder::<*mut Key>(&raw mut (*this).key_storage as *mut Key)
    }

    #[inline]
    pub unsafe fn keys(this: *const Self) -> *const Key { launder(&raw const (*this).key_storage as *const Key) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PathEntry<Key, Value, const MAX_KEYS: usize, const N: usize> {
    pub parent: *mut InternalNode<Key, Value, MAX_KEYS, N>,
    pub child_idx: u16,
    pub _of: PhantomData<Value>,
}

pub const MIN_KEYS: usize = 8 / 2;

pub const MAX_CHILDREN: usize = 8 + 1;

/// With MIN_KEYS >= 2 (minimum internal branching factor >= 3, or 5 for
/// MAX_KEYS = 8), depth 12 supports > 4 * 5^12 (> 9e8) entries, far exceeding
/// any Maglev compilation unit.
pub const MAX_DEPTH: usize = 12;

impl<Key: Copy, Value: Copy, const MAX_KEYS: usize, const N: usize> KnaMap_2<Key, Value, MAX_KEYS, N> {
    #[inline]
    // DCHECK_NOT_NULL(pool);
    pub unsafe fn new(pool: *mut KnaMapPool<Key, Value, MAX_KEYS, LeafNode_2<Key, Value, MAX_KEYS>, N>) -> Self {
        Self { root: ptr::null_mut(), pool, size: 0 }
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Self::release(this, (*this).root); }

    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { (*this).size as usize }

    #[inline]
    pub unsafe fn clear(this: *mut Self) {
        Self::release(this, (*this).root);
        (*this).root = ptr::null_mut();
        (*this).size = 0;
    }

    #[inline]
    pub unsafe fn begin(
        this: *const Self,
    ) -> KnaMapConstIterator<Key, Value, MAX_KEYS, LeafNode_2<Key, Value, MAX_KEYS>, N> {
        rt::local!(
            v = KnaMapConstIterator::<Key, Value, MAX_KEYS, LeafNode_2<Key, Value, MAX_KEYS>, N>::construct_with_root(
                (*this).root
            )
        );
        *v
    }

    #[inline]
    pub unsafe fn end(
        this: *const Self,
    ) -> KnaMapConstIterator<Key, Value, MAX_KEYS, LeafNode_2<Key, Value, MAX_KEYS>, N> {
        rt::local!(v = KnaMapConstIterator::<Key, Value, MAX_KEYS, LeafNode_2<Key, Value, MAX_KEYS>, N>::construct());
        *v
    }

    #[inline]
    pub unsafe fn contains(this: *const Self, k: *const Key) -> bool
    where
        Self: FindConstIteratorI32<Key, Value, MAX_KEYS, N>,
    {
        !Self::find_entry(this, k).is_null()
    }

    #[inline]
    pub unsafe fn index<const M: u16, const K: usize, const L: usize, const N2: usize>(
        this: *mut Self,
        k: *const Key,
    ) -> *mut Value
    where
        Self: InsertImpl<Key, Value, M, K, L, N2>,
    {
        &raw mut (*<Self as InsertImpl<Key, Value, M, K, L, N2>>::insert_impl(this, k).first).second
    }

    #[inline]
    pub unsafe fn is_shared_with(this: *const Self, other: *const Self) -> bool { (*this).root == (*other).root }

    #[inline]
    pub unsafe fn set_key(node: *mut InternalNode<Key, Value, MAX_KEYS, N>, i: usize, k: Key) {
        rt::new_at(InternalNode::keys_mut(node).add(i), k);
    }

    #[inline]
    pub unsafe fn min_key(mut node: *const TreeNodeBase<Key, Value, MAX_KEYS>) -> *const Key {
        while !(*node).is_leaf {
            node = (*(node as *const InternalNode<Key, Value, MAX_KEYS, N>)).children[0];
        }
        LeafNode_2::key(node as *const LeafNode_2<Key, Value, MAX_KEYS>, 0)
    }

    #[inline]
    pub unsafe fn alloc_leaf(this: *mut Self) -> *mut LeafNode_2<Key, Value, MAX_KEYS> {
        // DCHECK_NOT_NULL(pool);
        let node: *mut LeafNode_2<Key, Value, MAX_KEYS>;
        if !(*(*this).pool).free_leaves.is_null() {
            node = (*(*this).pool).free_leaves;
            (*(*this).pool).free_leaves = *(*node).next_free();
        } else {
            node = Zone::allocate((*(*this).pool).zone, size_of::<LeafNode_2<Key, Value, MAX_KEYS>>())
                as *mut LeafNode_2<Key, Value, MAX_KEYS>;
        }
        (*node).base.ref_count = 1;
        (*node).base.num_keys = 0;
        (*node).base.is_leaf = true;
        node
    }

    #[inline]
    pub unsafe fn alloc_internal(this: *mut Self) -> *mut InternalNode<Key, Value, MAX_KEYS, N> {
        // DCHECK_NOT_NULL(pool);
        let node: *mut InternalNode<Key, Value, MAX_KEYS, N>;
        if !(*(*this).pool).free_internals.is_null() {
            node = (*(*this).pool).free_internals;
            (*(*this).pool).free_internals = *(*node).next_free();
        } else {
            node = Zone::allocate((*(*this).pool).zone, size_of::<InternalNode<Key, Value, MAX_KEYS, N>>())
                as *mut InternalNode<Key, Value, MAX_KEYS, N>;
        }
        (*node).base.ref_count = 1;
        (*node).base.num_keys = 0;
        (*node).base.is_leaf = false;
        node
    }

    #[inline]
    pub unsafe fn add_ref(node: *mut TreeNodeBase<Key, Value, MAX_KEYS>) {
        if !node.is_null() {
            (*node).ref_count = (*node).ref_count.wrapping_add(1);
        }
    }

    #[inline]
    pub unsafe fn release(this: *mut Self, node: *mut TreeNodeBase<Key, Value, MAX_KEYS>) {
        if node.is_null() {
            return;
        }
        // DCHECK_GT(node->ref_count, 0u);
        (*node).ref_count = (*node).ref_count.wrapping_sub(1);
        if (*node).ref_count > 0 {
            return;
        }
        if (*node).is_leaf {
            let leaf = node as *mut LeafNode_2<Key, Value, MAX_KEYS>;
            *(*leaf).next_free() = (*(*this).pool).free_leaves;
            (*(*this).pool).free_leaves = leaf;
        } else {
            let internal = node as *mut InternalNode<Key, Value, MAX_KEYS, N>;
            let mut i: usize = 0;
            let n = (*internal).base.num_keys as usize;
            while i <= n {
                Self::release(
                    this,
                    *(&raw mut (*internal).children as *mut *mut TreeNodeBase<Key, Value, MAX_KEYS>).add(i),
                );
                i += 1;
            }
            *(*internal).next_free() = (*(*this).pool).free_internals;
            (*(*this).pool).free_internals = internal;
        }
    }

    #[inline]
    pub unsafe fn unshare_leaf(
        this: *mut Self,
        old_leaf: *mut LeafNode_2<Key, Value, MAX_KEYS>,
    ) -> *mut LeafNode_2<Key, Value, MAX_KEYS> {
        // DCHECK_GT(old_leaf->ref_count, 1u);
        let new_leaf = Self::alloc_leaf(this);
        let count = (*old_leaf).base.num_keys as usize;
        (*new_leaf).base.num_keys = count as u16;
        let src = LeafNode_2::entries_mut(old_leaf) as *const pair<Key, Value>;
        let dst = LeafNode_2::entries_mut(new_leaf);
        for i in 0..count {
            rt::new_at(dst.add(i), *src.add(i));
        }
        (*old_leaf).base.ref_count = (*old_leaf).base.ref_count.wrapping_sub(1);
        new_leaf
    }

    #[inline]
    pub unsafe fn unshare_internal(
        this: *mut Self,
        old_internal: *mut InternalNode<Key, Value, MAX_KEYS, N>,
    ) -> *mut InternalNode<Key, Value, MAX_KEYS, N> {
        // DCHECK_GT(old_internal->ref_count, 1u);
        let new_internal = Self::alloc_internal(this);
        let count = (*old_internal).base.num_keys as usize;
        (*new_internal).base.num_keys = count as u16;
        let src_keys = InternalNode::keys_mut(old_internal) as *const Key;
        for i in 0..count {
            Self::set_key(new_internal, i, *src_keys.add(i));
        }
        let mut i: usize = 0;
        while i <= count {
            let child = *(&raw mut (*old_internal).children as *mut *mut TreeNodeBase<Key, Value, MAX_KEYS>).add(i);
            Self::add_ref(child);
            *(&raw mut (*new_internal).children as *mut *mut TreeNodeBase<Key, Value, MAX_KEYS>).add(i) = child;
            i += 1;
        }
        (*old_internal).base.ref_count = (*old_internal).base.ref_count.wrapping_sub(1);
        new_internal
    }

    #[inline]
    pub unsafe fn unshare_path_to_leaf(
        this: *mut Self,
        path: *mut PathEntry<Key, Value, MAX_KEYS, N>,
        depth: usize,
        mut leaf: *mut LeafNode_2<Key, Value, MAX_KEYS>,
    ) -> *mut LeafNode_2<Key, Value, MAX_KEYS> {
        if depth == 0 {
            if (*leaf).base.ref_count > 1 {
                leaf = Self::unshare_leaf(this, leaf);
                (*this).root = leaf as *mut TreeNodeBase<Key, Value, MAX_KEYS>;
            }
            return leaf;
        }
        if (*(*path.add(0)).parent).base.ref_count > 1 {
            (*path.add(0)).parent = Self::unshare_internal(this, (*path.add(0)).parent);
            (*this).root = (*path.add(0)).parent as *mut TreeNodeBase<Key, Value, MAX_KEYS>;
        }
        for d in 1..depth {
            if (*(*path.add(d)).parent).base.ref_count > 1 {
                (*path.add(d)).parent = Self::unshare_internal(this, (*path.add(d)).parent);
                *(&raw mut (*(*path.add(d - 1)).parent).children as *mut *mut TreeNodeBase<Key, Value, MAX_KEYS>)
                    .offset((*path.add(d - 1)).child_idx as isize) =
                    (*path.add(d)).parent as *mut TreeNodeBase<Key, Value, MAX_KEYS>;
            }
        }
        if (*leaf).base.ref_count > 1 {
            leaf = Self::unshare_leaf(this, leaf);
            *(&raw mut (*(*path.add(depth - 1)).parent).children as *mut *mut TreeNodeBase<Key, Value, MAX_KEYS>)
                .offset((*path.add(depth - 1)).child_idx as isize) = leaf as *mut TreeNodeBase<Key, Value, MAX_KEYS>;
        }
        leaf
    }

    #[inline]
    pub unsafe fn find_entry(this: *const Self, k: *const Key) -> *const pair<Key, Value>
    where
        Self: FindConstIteratorI32<Key, Value, MAX_KEYS, N>,
    {
        let it = <Self as FindConstIteratorI32<Key, Value, MAX_KEYS, N>>::find_const_iterator(this, k);
        if KnaMapConstIterator::ne(&raw const it, &Self::end(this)) {
            KnaMapConstIterator::deref(&raw const it)
        } else {
            ptr::null()
        }
    }

    #[inline]
    pub unsafe fn collect_leaves(
        node: *mut TreeNodeBase<Key, Value, MAX_KEYS>,
        out: *mut SmallVector<*mut LeafNode_2<Key, Value, MAX_KEYS>, 64>,
    ) {
        if (*node).is_leaf {
            SmallVector::push_back(out, node as *mut LeafNode_2<Key, Value, MAX_KEYS>);
            return;
        }
        let internal = node as *mut InternalNode<Key, Value, MAX_KEYS, N>;
        let mut i: usize = 0;
        let n = (*internal).base.num_keys as usize;
        while i <= n {
            Self::collect_leaves(
                *(&raw mut (*internal).children as *mut *mut TreeNodeBase<Key, Value, MAX_KEYS>).add(i),
                out,
            );
            i += 1;
        }
    }

    #[inline]
    pub unsafe fn append_or_coalesce_leaf<const M: usize>(
        this: *mut Self,
        out_leaves: *mut SmallVector<*mut LeafNode_2<Key, Value, MAX_KEYS>, 64>,
        mut leaf: *mut LeafNode_2<Key, Value, MAX_KEYS>,
    ) {
        if SmallVector::empty(out_leaves) {
            SmallVector::push_back(out_leaves, leaf);
            return;
        }
        let mut prev = *SmallVector::back_mut(out_leaves);
        if (*prev).base.num_keys as usize >= M && (*leaf).base.num_keys as usize >= M {
            SmallVector::push_back(out_leaves, leaf);
            return;
        }
        if (*prev).base.ref_count > 1 {
            prev = Self::unshare_leaf(this, prev);
            *SmallVector::back_mut(out_leaves) = prev;
        }
        let prev_count = (*prev).base.num_keys as usize;
        let leaf_count = (*leaf).base.num_keys as usize;
        let total = prev_count + leaf_count;
        let prev_entries = LeafNode_2::entries_mut(prev);
        if total <= MAX_KEYS {
            if (*leaf).base.ref_count == 1 {
                let leaf_entries = LeafNode_2::entries_mut(leaf);
                for i in 0..leaf_count {
                    rt::new_at(prev_entries.add(prev_count + i), *leaf_entries.add(i));
                }
            } else {
                let leaf_entries = LeafNode_2::entries_mut(leaf) as *const pair<Key, Value>;
                for i in 0..leaf_count {
                    rt::new_at(prev_entries.add(prev_count + i), *leaf_entries.add(i));
                }
            }
            (*prev).base.num_keys = total as u16;
            Self::release(this, leaf as *mut TreeNodeBase<Key, Value, MAX_KEYS>);
            return;
        }
        if (*leaf).base.ref_count > 1 {
            leaf = Self::unshare_leaf(this, leaf);
        }
        let leaf_entries = LeafNode_2::entries_mut(leaf);
        let target_prev = total / 2;
        if prev_count < target_prev {
            let move_count = target_prev.wrapping_sub(prev_count);
            for i in 0..move_count {
                rt::new_at(prev_entries.add(prev_count.wrapping_add(i)), *leaf_entries.add(i));
            }
            for i in 0..leaf_count.wrapping_sub(move_count) {
                pair::assign_move(leaf_entries.add(i), leaf_entries.add(move_count.wrapping_add(i)));
            }
            (*prev).base.num_keys = target_prev as u16;
            (*leaf).base.num_keys = leaf_count.wrapping_sub(move_count) as u16;
        } else if prev_count > target_prev {
            let move_count = prev_count.wrapping_sub(target_prev);
            let mut i = leaf_count.wrapping_add(move_count);
            while i > move_count {
                let dst_idx = i - 1;
                let src_idx = dst_idx.wrapping_sub(move_count);
                if dst_idx >= leaf_count {
                    rt::new_at(leaf_entries.add(dst_idx), *leaf_entries.add(src_idx));
                } else {
                    pair::assign_move(leaf_entries.add(dst_idx), leaf_entries.add(src_idx));
                }
                i -= 1;
            }
            for i in 0..move_count {
                if i >= leaf_count {
                    rt::new_at(leaf_entries.add(i), *prev_entries.add(target_prev.wrapping_add(i)));
                } else {
                    pair::assign_move(leaf_entries.add(i), prev_entries.add(target_prev + i));
                }
            }
            (*prev).base.num_keys = target_prev as u16;
            (*leaf).base.num_keys = leaf_count.wrapping_add(move_count) as u16;
        }
        SmallVector::push_back(out_leaves, leaf);
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn build_tree_from_leaves<const M: usize, const K: usize>(
        this: *mut Self,
        leaves: *mut SmallVector<*mut LeafNode_2<Key, Value, MAX_KEYS>, 64>,
        total_size: usize,
    ) where
        SmallVector<*mut TreeNodeBase<Key, Value, MAX_KEYS>, 64>: rt::Destroy,
    {
        if SmallVector::empty(leaves) {
            (*this).root = ptr::null_mut();
            (*this).size = 0;
            return;
        }
        (*this).size = total_size as u32;
        if SmallVector::size(leaves) == 1 {
            (*this).root = *SmallVector::index_mut(leaves, 0) as *mut TreeNodeBase<Key, Value, MAX_KEYS>;
            return;
        }
        rt::object!(
            SmallVector<*mut TreeNodeBase<Key, Value, MAX_KEYS>, 64>,
            current_level =
                <SmallVector<*mut TreeNodeBase<Key, Value, MAX_KEYS>, 64>>::construct::<{ INLINE_SIZE_64 }>()
        );
        SmallVector::reserve(current_level, SmallVector::size(leaves));
        for l in rt::values(SmallVector::begin_mut(leaves), SmallVector::end_mut(leaves)) {
            SmallVector::push_back(current_level, l as *mut TreeNodeBase<Key, Value, MAX_KEYS>);
        }
        while SmallVector::size(current_level) > 1 {
            rt::object!(
                SmallVector<*mut TreeNodeBase<Key, Value, MAX_KEYS>, 64>,
                next_level =
                    <SmallVector<*mut TreeNodeBase<Key, Value, MAX_KEYS>, 64>>::construct::<{ INLINE_SIZE_64 }>()
            );
            let m = SmallVector::size(current_level);
            let mut idx: usize = 0;
            while idx < m {
                let remaining = m.wrapping_sub(idx);
                let group_size: usize = if remaining <= M {
                    remaining
                } else if remaining <= M + K + 1 {
                    // Avoid leaving a trailing group with fewer than `MIN_KEYS + 1`
                    // children by splitting the last two groups evenly.
                    remaining / 2
                } else {
                    M
                };
                let parent = Self::alloc_internal(this);
                (*parent).base.num_keys = group_size.wrapping_sub(1) as u16;
                (*parent).children[0] = *SmallVector::index_mut(current_level, idx);
                for j in 1..group_size {
                    let child = *SmallVector::index_mut(current_level, idx.wrapping_add(j));
                    *(&raw mut (*parent).children as *mut *mut TreeNodeBase<Key, Value, MAX_KEYS>).add(j) = child;
                    Self::set_key(parent, j - 1, *Self::min_key(child));
                }
                SmallVector::push_back(next_level, parent as *mut TreeNodeBase<Key, Value, MAX_KEYS>);
                idx = idx.wrapping_add(group_size);
            }
            SmallVector::assign_move_small_vector_move::<{ INLINE_SIZE_64 }>(current_level, next_level);
        }
        (*this).root = *SmallVector::index_mut(current_level, 0);
    }
}

impl<Key: Copy, Value: Copy, const MAX_KEYS: usize, const N: usize> KnaMap<Key, Value, MAX_KEYS, N> {
    #[inline]
    // DCHECK_NOT_NULL(pool);
    pub unsafe fn new(pool: *mut KnaMapPool<Key, Value, MAX_KEYS, LeafNode<Key, Value, MAX_KEYS>, N>) -> Self {
        Self { root: ptr::null_mut(), pool, size: 0 }
    }

    #[inline]
    pub unsafe fn new_copy(other: *const Self) -> Self {
        let this = Self { root: (*other).root, pool: (*other).pool, size: (*other).size };
        Self::add_ref(this.root);
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self)
    where
        Self: Release<Key, Value, MAX_KEYS>,
    {
        <Self as Release<Key, Value, MAX_KEYS>>::release(this, (*this).root);
    }

    #[inline]
    pub unsafe fn clear(this: *mut Self)
    where
        Self: Release<Key, Value, MAX_KEYS>,
    {
        <Self as Release<Key, Value, MAX_KEYS>>::release(this, (*this).root);
        (*this).root = ptr::null_mut();
        (*this).size = 0;
    }

    #[inline]
    pub unsafe fn begin(
        this: *const Self,
    ) -> KnaMapConstIterator<Key, Value, MAX_KEYS, LeafNode<Key, Value, MAX_KEYS>, N> {
        rt::local!(
            v = KnaMapConstIterator::<Key, Value, MAX_KEYS, LeafNode<Key, Value, MAX_KEYS>, N>::construct_with_root(
                (*this).root
            )
        );
        *v
    }

    #[inline]
    pub unsafe fn end(
        this: *const Self,
    ) -> KnaMapConstIterator<Key, Value, MAX_KEYS, LeafNode<Key, Value, MAX_KEYS>, N> {
        rt::local!(v = KnaMapConstIterator::<Key, Value, MAX_KEYS, LeafNode<Key, Value, MAX_KEYS>, N>::construct());
        *v
    }

    #[inline]
    pub unsafe fn find(
        this: *const Self,
        k: *const Key,
    ) -> KnaMapConstIterator<Key, Value, MAX_KEYS, LeafNode<Key, Value, MAX_KEYS>, N>
    where
        Self: FindConstIterator<Key, Value, MAX_KEYS, N>,
    {
        <Self as FindConstIterator<Key, Value, MAX_KEYS, N>>::find_const_iterator(this, k)
    }

    #[inline]
    pub unsafe fn find_mut(this: *mut Self, k: *const Key) -> KnaMapIterator<Key, Value, MAX_KEYS>
    where
        Self: FindMutableEntry<Key, Value>,
    {
        KnaMapIterator::new(<Self as FindMutableEntry<Key, Value>>::find_mutable_entry(this, k))
    }

    #[inline]
    pub unsafe fn try_emplace<Args0: Copy, T: Copy, U: Copy>(
        this: *mut Self,
        k: *const Key,
        args: T,
    ) -> pair<KnaMapIterator<Key, Value, MAX_KEYS>, bool>
    where
        Self: InsertImplValueNodeWithArgs<Key, T, Value, Args0, U>,
    {
        let pair { first: ptr, second: inserted } =
            <Self as InsertImplValueNodeWithArgs<Key, T, Value, Args0, U>>::insert_impl(this, k, args);
        pair::with_u1(KnaMapIterator::<Key, Value, MAX_KEYS>::new(ptr), inserted)
    }

    #[inline]
    pub unsafe fn is_shared_with(this: *const Self, other: *const Self) -> bool { (*this).root == (*other).root }

    /// LINT.IfChange(KnaMergeSkipShared)
    #[inline]
    pub unsafe fn can_skip_shared_range_pair_ptr<MergeFunc: Copy>(
        first: *mut pair<Key, Value>,
        last: *mut pair<Key, Value>,
        merge: *mut MergeFunc,
    ) -> bool
    where
        Value: Empty,
    {
        // `LoadedPropertyMap` (`KnaMap<PropertyKey, PropertyObjectMap>`) retains
        // an entry only if its merged inner map is non-empty, while
        // `clear_loaded_properties_for_key` clears an inner map in place without
        // erasing the outer entry. Only skip the merge if every inner map is
        // non-empty.
        let mut it = first;
        while it != last {
            if <Value as Empty>::empty(&raw const (*it).second) {
                return false;
            }
            it = it.add(1);
        }
        true
    }

    #[inline]
    pub unsafe fn can_skip_shared_range_2_const_iterators<MergeFunc: Copy>(
        first: KnaMapConstIterator<Key, Value, MAX_KEYS, LeafNode<Key, Value, MAX_KEYS>, N>,
        last: KnaMapConstIterator<Key, Value, MAX_KEYS, LeafNode<Key, Value, MAX_KEYS>, N>,
        merge: *mut MergeFunc,
    ) -> bool
    where
        Value: Empty,
    {
        // `LoadedPropertyMap` (`KnaMap<PropertyKey, PropertyObjectMap>`) retains
        // an entry only if its merged inner map is non-empty, while
        // `clear_loaded_properties_for_key` clears an inner map in place without
        // erasing the outer entry. Only skip the merge if every inner map is
        // non-empty.
        let mut it = first;
        while KnaMapConstIterator::ne(&raw const it, &raw const last) {
            if <Value as Empty>::empty(&raw const (*KnaMapConstIterator::arrow(&raw const it)).second) {
                return false;
            }
            KnaMapConstIterator::<Key, Value, MAX_KEYS, LeafNode<Key, Value, MAX_KEYS>, N>::inc(&raw mut it);
        }
        true
    }

    // LINT.ThenChange(maglev-known-node-aspects.cc:KnaMergeSkipShared)

    /// Tests whether a tentatively mutated copy `a` (initialized from `b`) is
    /// identical to `b`, allowing `erase_if`, `mutate_values`, and
    /// `DestructivelyMergeWith` to avoid unsharing a leaf when a callback leaves
    /// the value unchanged.
    #[inline]
    pub unsafe fn value_equals_kna_map(a: *const Value, b: *const Value) -> bool
    where
        Value: IsSharedWith,
    {
        // `a` was copy-constructed from `b` before invoking the callback; if the
        // callback did not mutate `a`, `a.root == b.root`.
        <Value as IsSharedWith>::is_shared_with(a, b)
    }

    #[inline]
    pub unsafe fn set_key(node: *mut InternalNode<Key, Value, MAX_KEYS, N>, i: usize, k: Key) {
        rt::new_at(InternalNode::keys_mut(node).add(i), k);
    }

    #[inline]
    pub unsafe fn min_key(mut node: *const TreeNodeBase<Key, Value, MAX_KEYS>) -> *const Key {
        while !(*node).is_leaf {
            node = (*(node as *const InternalNode<Key, Value, MAX_KEYS, N>)).children[0];
        }
        LeafNode::key(node as *const LeafNode<Key, Value, MAX_KEYS>, 0)
    }

    #[inline]
    pub unsafe fn alloc_leaf(this: *mut Self) -> *mut LeafNode<Key, Value, MAX_KEYS> {
        // DCHECK_NOT_NULL(pool);
        let node: *mut LeafNode<Key, Value, MAX_KEYS>;
        if !(*(*this).pool).free_leaves.is_null() {
            node = (*(*this).pool).free_leaves;
            (*(*this).pool).free_leaves = *(*node).next_free();
        } else {
            node = Zone::allocate((*(*this).pool).zone, size_of::<LeafNode<Key, Value, MAX_KEYS>>())
                as *mut LeafNode<Key, Value, MAX_KEYS>;
        }
        (*node).base.ref_count = 1;
        (*node).base.num_keys = 0;
        (*node).base.is_leaf = true;
        node
    }

    #[inline]
    pub unsafe fn alloc_internal(this: *mut Self) -> *mut InternalNode<Key, Value, MAX_KEYS, N> {
        // DCHECK_NOT_NULL(pool);
        let node: *mut InternalNode<Key, Value, MAX_KEYS, N>;
        if !(*(*this).pool).free_internals.is_null() {
            node = (*(*this).pool).free_internals;
            (*(*this).pool).free_internals = *(*node).next_free();
        } else {
            node = Zone::allocate((*(*this).pool).zone, size_of::<InternalNode<Key, Value, MAX_KEYS, N>>())
                as *mut InternalNode<Key, Value, MAX_KEYS, N>;
        }
        (*node).base.ref_count = 1;
        (*node).base.num_keys = 0;
        (*node).base.is_leaf = false;
        node
    }

    #[inline]
    pub unsafe fn add_ref(node: *mut TreeNodeBase<Key, Value, MAX_KEYS>) {
        if !node.is_null() {
            (*node).ref_count = (*node).ref_count.wrapping_add(1);
        }
    }

    #[inline]
    pub unsafe fn release_2(this: *mut Self, node: *mut TreeNodeBase<Key, Value, MAX_KEYS>)
    where
        Value: Dtor<(), (), (), 0, 0, 0>,
    {
        if node.is_null() {
            return;
        }
        // DCHECK_GT(node->ref_count, 0u);
        (*node).ref_count = (*node).ref_count.wrapping_sub(1);
        if (*node).ref_count > 0 {
            return;
        }
        if (*node).is_leaf {
            let leaf = node as *mut LeafNode<Key, Value, MAX_KEYS>;
            let entries = LeafNode::entries_mut(leaf);
            let mut i: usize = 0;
            let n = (*leaf).base.num_keys as usize;
            while i < n {
                pair::<Key, Value>::destroy::<(), 0>(entries.add(i));
                i += 1;
            }
            *(*leaf).next_free() = (*(*this).pool).free_leaves;
            (*(*this).pool).free_leaves = leaf;
        } else {
            let internal = node as *mut InternalNode<Key, Value, MAX_KEYS, N>;
            let mut i: usize = 0;
            let n = (*internal).base.num_keys as usize;
            while i <= n {
                Self::release_2(
                    this,
                    *(&raw mut (*internal).children as *mut *mut TreeNodeBase<Key, Value, MAX_KEYS>).add(i),
                );
                i += 1;
            }
            *(*internal).next_free() = (*(*this).pool).free_internals;
            (*(*this).pool).free_internals = internal;
        }
    }

    #[inline]
    pub unsafe fn unshare_leaf_2(
        this: *mut Self,
        old_leaf: *mut LeafNode<Key, Value, MAX_KEYS>,
    ) -> *mut LeafNode<Key, Value, MAX_KEYS>
    where
        Value: NewWithZone<*const Value, (), false, (), (), false>,
    {
        // DCHECK_GT(old_leaf->ref_count, 1u);
        let new_leaf = Self::alloc_leaf(this);
        let count = (*old_leaf).base.num_keys as usize;
        (*new_leaf).base.num_keys = count as u16;
        let src = LeafNode::entries_mut(old_leaf) as *const pair<Key, Value>;
        let dst = LeafNode::entries_mut(new_leaf);
        for i in 0..count {
            rt::new_at(dst.add(i), pair::<Key, Value>::new_copy_pair(src.add(i)));
        }
        (*old_leaf).base.ref_count = (*old_leaf).base.ref_count.wrapping_sub(1);
        new_leaf
    }

    #[inline]
    pub unsafe fn unshare_internal(
        this: *mut Self,
        old_internal: *mut InternalNode<Key, Value, MAX_KEYS, N>,
    ) -> *mut InternalNode<Key, Value, MAX_KEYS, N> {
        // DCHECK_GT(old_internal->ref_count, 1u);
        let new_internal = Self::alloc_internal(this);
        let count = (*old_internal).base.num_keys as usize;
        (*new_internal).base.num_keys = count as u16;
        let src_keys = InternalNode::keys_mut(old_internal) as *const Key;
        for i in 0..count {
            Self::set_key(new_internal, i, *src_keys.add(i));
        }
        let mut i: usize = 0;
        while i <= count {
            let child = *(&raw mut (*old_internal).children as *mut *mut TreeNodeBase<Key, Value, MAX_KEYS>).add(i);
            Self::add_ref(child);
            *(&raw mut (*new_internal).children as *mut *mut TreeNodeBase<Key, Value, MAX_KEYS>).add(i) = child;
            i += 1;
        }
        (*old_internal).base.ref_count = (*old_internal).base.ref_count.wrapping_sub(1);
        new_internal
    }

    #[inline]
    pub unsafe fn unshare_path_to_leaf(
        this: *mut Self,
        path: *mut PathEntry<Key, Value, MAX_KEYS, N>,
        depth: usize,
        mut leaf: *mut LeafNode<Key, Value, MAX_KEYS>,
    ) -> *mut LeafNode<Key, Value, MAX_KEYS>
    where
        Self: UnshareLeaf<Key, Value, MAX_KEYS>,
    {
        if depth == 0 {
            if (*leaf).base.ref_count > 1 {
                leaf = <Self as UnshareLeaf<Key, Value, MAX_KEYS>>::unshare_leaf(this, leaf);
                (*this).root = leaf as *mut TreeNodeBase<Key, Value, MAX_KEYS>;
            }
            return leaf;
        }
        if (*(*path.add(0)).parent).base.ref_count > 1 {
            (*path.add(0)).parent = Self::unshare_internal(this, (*path.add(0)).parent);
            (*this).root = (*path.add(0)).parent as *mut TreeNodeBase<Key, Value, MAX_KEYS>;
        }
        for d in 1..depth {
            if (*(*path.add(d)).parent).base.ref_count > 1 {
                (*path.add(d)).parent = Self::unshare_internal(this, (*path.add(d)).parent);
                *(&raw mut (*(*path.add(d - 1)).parent).children as *mut *mut TreeNodeBase<Key, Value, MAX_KEYS>)
                    .offset((*path.add(d - 1)).child_idx as isize) =
                    (*path.add(d)).parent as *mut TreeNodeBase<Key, Value, MAX_KEYS>;
            }
        }
        if (*leaf).base.ref_count > 1 {
            leaf = <Self as UnshareLeaf<Key, Value, MAX_KEYS>>::unshare_leaf(this, leaf);
            *(&raw mut (*(*path.add(depth - 1)).parent).children as *mut *mut TreeNodeBase<Key, Value, MAX_KEYS>)
                .offset((*path.add(depth - 1)).child_idx as isize) = leaf as *mut TreeNodeBase<Key, Value, MAX_KEYS>;
        }
        leaf
    }

    #[inline]
    pub unsafe fn insert_into_non_full_leaf_kna_map_pool<T: Copy, U: Copy>(
        leaf: *mut LeafNode<Key, Value, MAX_KEYS>,
        pos: usize,
        k: *const Key,
        args: *mut *mut KnaMapPool<T, T, MAX_KEYS, U, N>,
    ) -> *mut pair<Key, Value>
    where
        Value: NewWithZone<*mut Value, (), false, (), (), false>
            + OpAssign<*mut Value, (), (), ()>
            + Dtor<(), (), (), 0, 0, 0>
            + NewWithN<*mut KnaMapPool<T, T, MAX_KEYS, U, N>>,
    {
        // DCHECK_LT(leaf->num_keys, MAX_KEYS);
        let entries = LeafNode::entries_mut(leaf);
        let count = (*leaf).base.num_keys as usize;
        if pos < count {
            rt::new_at(
                entries.add(count),
                pair::<Key, Value>::new_move_pair_move::<(), false, (), (), false>(entries.add(count - 1)),
            );
            let mut i = count - 1;
            while i > pos {
                pair::<Key, Value>::assign_move_pair_move_2(entries.add(i), entries.add(i - 1));
                i -= 1;
            }
            pair::<Key, Value>::destroy::<(), 0>(entries.add(pos));
        }
        let res = rt::new_at(
            entries.add(pos),
            pair::<Key, Value>::with_pc_piecewise_construct_t::<*mut KnaMapPool<T, T, MAX_KEYS, U, N>>(
                PIECEWISE_CONSTRUCT,
                forward_as_tuple_with_arg::<_, tuple_1<*const Key>>(k),
                forward_as_tuple_2::<
                    *mut KnaMapPool<T, T, MAX_KEYS, U, N>,
                    _,
                    tuple_1_2<*mut *mut KnaMapPool<T, T, MAX_KEYS, U, N>>,
                >(args),
            ),
        );
        (*leaf).base.num_keys = (count + 1) as u16;
        res
    }

    #[inline]
    pub unsafe fn collect_leaves(
        node: *mut TreeNodeBase<Key, Value, MAX_KEYS>,
        out: *mut SmallVector<*mut LeafNode<Key, Value, MAX_KEYS>, 64>,
    ) {
        if (*node).is_leaf {
            SmallVector::push_back(out, node as *mut LeafNode<Key, Value, MAX_KEYS>);
            return;
        }
        let internal = node as *mut InternalNode<Key, Value, MAX_KEYS, N>;
        let mut i: usize = 0;
        let n = (*internal).base.num_keys as usize;
        while i <= n {
            Self::collect_leaves(
                *(&raw mut (*internal).children as *mut *mut TreeNodeBase<Key, Value, MAX_KEYS>).add(i),
                out,
            );
            i += 1;
        }
    }

    #[inline]
    pub unsafe fn append_or_coalesce_leaf_3<const M: usize>(
        this: *mut Self,
        out_leaves: *mut SmallVector<*mut LeafNode<Key, Value, MAX_KEYS>, 64>,
        mut leaf: *mut LeafNode<Key, Value, MAX_KEYS>,
    ) where
        Value: NewWithZone<*const Value, (), false, (), (), false>
            + NewWithZone<*mut Value, (), false, (), (), false>
            + Dtor<(), (), (), 0, 0, 0>
            + OpAssign<*mut Value, (), (), ()>,
    {
        if SmallVector::empty(out_leaves) {
            SmallVector::push_back(out_leaves, leaf);
            return;
        }
        let mut prev = *SmallVector::back_mut(out_leaves);
        if (*prev).base.num_keys as usize >= M && (*leaf).base.num_keys as usize >= M {
            SmallVector::push_back(out_leaves, leaf);
            return;
        }
        if (*prev).base.ref_count > 1 {
            prev = Self::unshare_leaf_2(this, prev);
            *SmallVector::back_mut(out_leaves) = prev;
        }
        let prev_count = (*prev).base.num_keys as usize;
        let leaf_count = (*leaf).base.num_keys as usize;
        let total = prev_count + leaf_count;
        let prev_entries = LeafNode::entries_mut(prev);
        if total <= MAX_KEYS {
            if (*leaf).base.ref_count == 1 {
                let leaf_entries = LeafNode::entries_mut(leaf);
                for i in 0..leaf_count {
                    rt::new_at(
                        prev_entries.add(prev_count + i),
                        pair::<Key, Value>::new_move_pair_move::<(), false, (), (), false>(leaf_entries.add(i)),
                    );
                }
            } else {
                let leaf_entries = LeafNode::entries_mut(leaf) as *const pair<Key, Value>;
                for i in 0..leaf_count {
                    rt::new_at(
                        prev_entries.add(prev_count + i),
                        pair::<Key, Value>::new_copy_pair(leaf_entries.add(i)),
                    );
                }
            }
            (*prev).base.num_keys = total as u16;
            Self::release_2(this, leaf as *mut TreeNodeBase<Key, Value, MAX_KEYS>);
            return;
        }
        if (*leaf).base.ref_count > 1 {
            leaf = Self::unshare_leaf_2(this, leaf);
        }
        let leaf_entries = LeafNode::entries_mut(leaf);
        let target_prev = total / 2;
        if prev_count < target_prev {
            let move_count = target_prev.wrapping_sub(prev_count);
            for i in 0..move_count {
                rt::new_at(
                    prev_entries.add(prev_count.wrapping_add(i)),
                    pair::<Key, Value>::new_move_pair_move::<(), false, (), (), false>(leaf_entries.add(i)),
                );
            }
            for i in 0..leaf_count.wrapping_sub(move_count) {
                pair::<Key, Value>::assign_move_pair_move_2(
                    leaf_entries.add(i),
                    leaf_entries.add(move_count.wrapping_add(i)),
                );
            }
            for i in leaf_count.wrapping_sub(move_count)..leaf_count {
                pair::<Key, Value>::destroy::<(), 0>(leaf_entries.add(i));
            }
            (*prev).base.num_keys = target_prev as u16;
            (*leaf).base.num_keys = leaf_count.wrapping_sub(move_count) as u16;
        } else if prev_count > target_prev {
            let move_count = prev_count.wrapping_sub(target_prev);
            let mut i = leaf_count.wrapping_add(move_count);
            while i > move_count {
                let dst_idx = i - 1;
                let src_idx = dst_idx.wrapping_sub(move_count);
                if dst_idx >= leaf_count {
                    rt::new_at(
                        leaf_entries.add(dst_idx),
                        pair::<Key, Value>::new_move_pair_move::<(), false, (), (), false>(leaf_entries.add(src_idx)),
                    );
                } else {
                    pair::<Key, Value>::assign_move_pair_move_2(leaf_entries.add(dst_idx), leaf_entries.add(src_idx));
                }
                i -= 1;
            }
            for i in 0..move_count {
                if i >= leaf_count {
                    rt::new_at(
                        leaf_entries.add(i),
                        pair::<Key, Value>::new_move_pair_move::<(), false, (), (), false>(
                            prev_entries.add(target_prev.wrapping_add(i)),
                        ),
                    );
                } else {
                    pair::<Key, Value>::assign_move_pair_move_2(leaf_entries.add(i), prev_entries.add(target_prev + i));
                }
                pair::<Key, Value>::destroy::<(), 0>(prev_entries.add(target_prev.wrapping_add(i)));
            }
            (*prev).base.num_keys = target_prev as u16;
            (*leaf).base.num_keys = leaf_count.wrapping_add(move_count) as u16;
        }
        SmallVector::push_back(out_leaves, leaf);
    }

    #[inline]
    pub unsafe fn build_tree_from_leaves<const M: usize, const K: usize>(
        this: *mut Self,
        leaves: *mut SmallVector<*mut LeafNode<Key, Value, MAX_KEYS>, 64>,
        total_size: usize,
    ) where
        SmallVector<*mut TreeNodeBase<Key, Value, MAX_KEYS>, 64>: rt::Destroy,
    {
        if SmallVector::empty(leaves) {
            (*this).root = ptr::null_mut();
            (*this).size = 0;
            return;
        }
        (*this).size = total_size as u32;
        if SmallVector::size(leaves) == 1 {
            (*this).root = *SmallVector::index_mut(leaves, 0) as *mut TreeNodeBase<Key, Value, MAX_KEYS>;
            return;
        }
        rt::object!(
            SmallVector<*mut TreeNodeBase<Key, Value, MAX_KEYS>, 64>,
            current_level =
                <SmallVector<*mut TreeNodeBase<Key, Value, MAX_KEYS>, 64>>::construct::<{ INLINE_SIZE_64 }>()
        );
        SmallVector::reserve(current_level, SmallVector::size(leaves));
        for l in rt::values(SmallVector::begin_mut(leaves), SmallVector::end_mut(leaves)) {
            SmallVector::push_back(current_level, l as *mut TreeNodeBase<Key, Value, MAX_KEYS>);
        }
        while SmallVector::size(current_level) > 1 {
            rt::object!(
                SmallVector<*mut TreeNodeBase<Key, Value, MAX_KEYS>, 64>,
                next_level =
                    <SmallVector<*mut TreeNodeBase<Key, Value, MAX_KEYS>, 64>>::construct::<{ INLINE_SIZE_64 }>()
            );
            let m = SmallVector::size(current_level);
            let mut idx: usize = 0;
            while idx < m {
                let remaining = m.wrapping_sub(idx);
                let group_size: usize = if remaining <= M {
                    remaining
                } else if remaining <= M + K + 1 {
                    // Avoid leaving a trailing group with fewer than `MIN_KEYS + 1`
                    // children by splitting the last two groups evenly.
                    remaining / 2
                } else {
                    M
                };
                let parent = Self::alloc_internal(this);
                (*parent).base.num_keys = group_size.wrapping_sub(1) as u16;
                (*parent).children[0] = *SmallVector::index_mut(current_level, idx);
                for j in 1..group_size {
                    let child = *SmallVector::index_mut(current_level, idx.wrapping_add(j));
                    *(&raw mut (*parent).children as *mut *mut TreeNodeBase<Key, Value, MAX_KEYS>).add(j) = child;
                    Self::set_key(parent, j - 1, *Self::min_key(child));
                }
                SmallVector::push_back(next_level, parent as *mut TreeNodeBase<Key, Value, MAX_KEYS>);
                idx = idx.wrapping_add(group_size);
            }
            SmallVector::assign_move_small_vector_move::<{ INLINE_SIZE_64 }>(current_level, next_level);
        }
        (*this).root = *SmallVector::index_mut(current_level, 0);
    }
}

impl<Key: Copy, Value: Copy> KnaMap_2<Key, Value, 4, 5> {
    #[inline]
    pub unsafe fn new_copy(other: *const Self) -> Self {
        let this = Self { root: (*other).root, pool: (*other).pool, size: (*other).size };
        Self::add_ref(this.root);
        this
    }

    #[inline]
    pub unsafe fn value_equals_2(a: Value, b: Value) -> bool
    where
        Value: Eq,
    {
        <Value as Eq>::eq(a, b)
    }

    #[inline]
    pub unsafe fn insert_into_non_full_leaf(
        leaf: *mut LeafNode_2<Key, Value, 4>,
        pos: usize,
        k: *const Key,
    ) -> *mut pair<Key, Value>
    where
        Value: New,
    {
        // DCHECK_LT(leaf->num_keys, MAX_KEYS);
        let entries = LeafNode_2::entries_mut(leaf);
        let count = (*leaf).base.num_keys as usize;
        if pos < count {
            rt::new_at(entries.add(count), *entries.add(count - 1));
            let mut i = count - 1;
            while i > pos {
                pair::assign_move(entries.add(i), entries.add(i - 1));
                i -= 1;
            }
        }
        let res = rt::new_at(
            entries.add(pos),
            pair::<Key, Value>::with_pc_tuple::<*const Key, _>(
                PIECEWISE_CONSTRUCT,
                forward_as_tuple_with_arg::<_, tuple_1<*const Key>>(k),
                forward_as_tuple(),
            ),
        );
        (*leaf).base.num_keys = (count + 1) as u16;
        res
    }
}

impl KnaMap<*mut ValueNode, NodeInfo, 8, 9> {
    #[inline]
    pub unsafe fn construct(this: *mut Self, other: *const Self, mutate: *mut KnownNodeAspectsClosure) {
        let made = Self::new_copy(other);
        rt::copy_bytes(this as *mut u8, &raw const made as *const u8, offset_of!(Self, size) + size_of::<u32>());
        Self::mutate_values_2(this, mutate);
    }

    #[inline]
    pub unsafe fn try_emplace_value_node(
        this: *mut Self,
        k: *const *mut ValueNode,
    ) -> pair<KnaMapIterator<*mut ValueNode, NodeInfo>, bool> {
        let pair { first: ptr, second: inserted } = Self::insert_impl(this, k);
        pair::with_u1(<KnaMapIterator<*mut ValueNode, NodeInfo>>::new(ptr), inserted)
    }

    /// Rebuilds the map by applying `remap_key(const Key&)` to each key. If
    /// multiple keys map to the same normalized key, `combine(Value& dst, const
    /// Value& src)` merges subsequent colliding values into the first inserted
    /// value (visited in ascending original-key order).
    #[inline]
    pub unsafe fn remap_keys_with_combine(
        this: *mut Self,
        remap_key: *mut UnwrapIdentitiesAndPhisInKeysClosure,
        combine: impl Fn(*mut NodeInfo, *const NodeInfo) + Copy,
    ) {
        if (*this).root.is_null() {
            return;
        }
        let mut any_changed = false;
        let mut begin = Self::begin(this);
        let end = Self::end(this);
        while KnaMapConstIteratorNodeInfo::ne(&raw const begin, &raw const end) {
            let parts = KnaMapConstIteratorNodeInfo::deref(&raw const begin);
            let k = &raw const (*parts).first;
            if UnwrapIdentitiesAndPhisInKeysClosure::call(remap_key, *k) != *k {
                any_changed = true;
                break;
            }
            KnaMapConstIteratorNodeInfo::inc(&raw mut begin);
        }
        if !any_changed {
            return;
        }
        rt::scoped!(Self, remapped = Self::new((*this).pool));
        let mut begin_2 = Self::begin(this);
        let end_2 = Self::end(this);
        while KnaMapConstIteratorNodeInfo::ne(&raw const begin_2, &raw const end_2) {
            let parts = KnaMapConstIteratorNodeInfo::deref(&raw const begin_2);
            let k = &raw const (*parts).first;
            let v = &raw const (*parts).second;
            let pair { first: it, second: inserted } = Self::try_emplace::<*const NodeInfo, _, tuple_1<*const NodeInfo>>(
                &raw mut remapped,
                &UnwrapIdentitiesAndPhisInKeysClosure::call(remap_key, *k),
                v,
            );
            if !inserted {
                combine(&raw mut (*it.arrow()).second, v);
            }
            KnaMapConstIteratorNodeInfo::inc(&raw mut begin_2);
        }
        Self::assign_move(this, &raw mut remapped);
    }

    /// Returns true iff every entry `(k, a_val)` in `*this` (excluding entries
    /// where `is_empty(a_val)` is true) has a matching key `k` in `bs` with
    /// `compare(a_val, b_val)` returning true. Requires `compare(v, v) == true`
    /// (reflexivity) so shared subtrees and leaves can be skipped in O(1).
    #[inline]
    pub unsafe fn includes(
        this: *const Self,
        bs: *const Self,
        compare: Option<unsafe fn(*const NodeInfo, *const NodeInfo) -> bool>,
        is_empty: Option<unsafe fn(*const NodeInfo) -> bool>,
    ) -> bool {
        if Self::is_shared_with(this, bs) {
            return true;
        }
        let mut a = Self::begin(this);
        let mut b = Self::begin(bs);
        while KnaMapConstIteratorNodeInfo::ne(&raw const a, &Self::end(this)) {
            if KnaMapConstIteratorNodeInfo::ne(&raw const b, &Self::end(bs))
                && KnaMapConstIteratorNodeInfo::current_leaf(&raw const a)
                    == KnaMapConstIteratorNodeInfo::current_leaf(&raw const b)
                && KnaMapConstIteratorNodeInfo::current_index(&raw const a)
                    == KnaMapConstIteratorNodeInfo::current_index(&raw const b)
            {
                KnaMapConstIteratorNodeInfo::skip_current_leaf(&raw mut a);
                KnaMapConstIteratorNodeInfo::skip_current_leaf(&raw mut b);
                continue;
            }
            if rt::known(is_empty)(&raw const (*KnaMapConstIteratorNodeInfo::arrow(&raw const a)).second) {
                KnaMapConstIteratorNodeInfo::inc(&raw mut a);
                continue;
            }
            if KnaMapConstIteratorNodeInfo::eq(&raw const b, &Self::end(bs)) {
                return false;
            }
            while (*KnaMapConstIteratorNodeInfo::arrow(&raw const b)).first
                < (*KnaMapConstIteratorNodeInfo::arrow(&raw const a)).first
            {
                KnaMapConstIteratorNodeInfo::inc(&raw mut b);
                if KnaMapConstIteratorNodeInfo::eq(&raw const b, &Self::end(bs)) {
                    return false;
                }
            }
            if (*KnaMapConstIteratorNodeInfo::arrow(&raw const a)).first
                != (*KnaMapConstIteratorNodeInfo::arrow(&raw const b)).first
            {
                return false;
            }
            if !rt::known(compare)(
                &raw const (*KnaMapConstIteratorNodeInfo::arrow(&raw const a)).second,
                &raw const (*KnaMapConstIteratorNodeInfo::arrow(&raw const b)).second,
            ) {
                return false;
            }
            KnaMapConstIteratorNodeInfo::inc(&raw mut a);
            KnaMapConstIteratorNodeInfo::inc(&raw mut b);
        }
        true
    }

    #[inline]
    pub unsafe fn can_skip_shared_range_value_node(
        first: *mut pair<*mut ValueNode, NodeInfo>,
        last: *mut pair<*mut ValueNode, NodeInfo>,
        merge: *mut KnownNodeAspectsMergeClosure,
    ) -> bool {
        // When two control-flow paths share the exact same `node_infos` tree or
        // leaf, merging any entry `(k, v)` with itself is idempotent and retains
        // the entry unless `v.no_info_available()` is true. However,
        // `KnownNodeAspects::Merge` has a side-effecting callback on the merge
        // lambda (`side_effects_require_invalidation |= ...`) whenever an entry
        // has unstable non-stale maps, so we must invoke `merge` on at least one
        // such entry to preserve that flag.
        if V8_FLAGS.trace_maglev_kna.to_value() {
            return false;
        }
        let mut unstable_entry: *const pair<*mut ValueNode, NodeInfo> = ptr::null();
        let mut it = first;
        while it != last {
            if NodeInfo::no_info_available(&raw const (*it).second) {
                return false;
            }
            if unstable_entry.is_null()
                && NodeInfo::any_map_is_unstable(&raw const (*it).second)
                && !NodeInfo::maps_are_stale(&raw const (*it).second)
            {
                unstable_entry = it;
            }
            it = it.add(1);
        }
        if !unstable_entry.is_null() {
            let mut temp_val = (*unstable_entry).second;
            KnownNodeAspectsMergeClosure::call(
                merge,
                (*unstable_entry).first,
                &raw mut temp_val,
                &raw const (*unstable_entry).second,
            );
        }
        true
    }

    #[inline]
    pub unsafe fn can_skip_shared_range_const_iterator_value_node(
        first: KnaMapConstIteratorNodeInfo,
        last: KnaMapConstIteratorNodeInfo,
        merge: *mut KnownNodeAspectsMergeClosure,
    ) -> bool {
        // When two control-flow paths share the exact same `node_infos` tree or
        // leaf, merging any entry `(k, v)` with itself is idempotent and retains
        // the entry unless `v.no_info_available()` is true. However,
        // `KnownNodeAspects::Merge` has a side-effecting callback on the merge
        // lambda (`side_effects_require_invalidation |= ...`) whenever an entry
        // has unstable non-stale maps, so we must invoke `merge` on at least one
        // such entry to preserve that flag.
        if V8_FLAGS.trace_maglev_kna.to_value() {
            return false;
        }
        let mut unstable_entry: *const pair<*mut ValueNode, NodeInfo> = ptr::null();
        let mut it = first;
        while KnaMapConstIteratorNodeInfo::ne(&raw const it, &raw const last) {
            if NodeInfo::no_info_available(&raw const (*KnaMapConstIteratorNodeInfo::arrow(&raw const it)).second) {
                return false;
            }
            if unstable_entry.is_null()
                && NodeInfo::any_map_is_unstable(&raw const (*KnaMapConstIteratorNodeInfo::arrow(&raw const it)).second)
                && !NodeInfo::maps_are_stale(&raw const (*KnaMapConstIteratorNodeInfo::arrow(&raw const it)).second)
            {
                unstable_entry = KnaMapConstIteratorNodeInfo::deref(&raw const it);
            }
            KnaMapConstIteratorNodeInfo::inc(&raw mut it);
        }
        if !unstable_entry.is_null() {
            let mut temp_val = (*unstable_entry).second;
            KnownNodeAspectsMergeClosure::call(
                merge,
                (*unstable_entry).first,
                &raw mut temp_val,
                &raw const (*unstable_entry).second,
            );
        }
        true
    }

    #[inline]
    pub unsafe fn value_equals(a: *const NodeInfo, b: *const NodeInfo) -> bool { NodeInfo::eq(a, b) }

    #[inline]
    pub unsafe fn find_mutable_entry(this: *mut Self, k: *const *mut ValueNode) -> *mut pair<*mut ValueNode, NodeInfo> {
        if (*this).root.is_null() {
            return ptr::null_mut();
        }
        rt::local!(path, [PathEntry<*mut ValueNode, NodeInfo, 8, 9>; MAX_DEPTH]);
        let mut depth: usize = 0;
        let mut curr = (*this).root;
        while !(*curr).is_leaf {
            let internal = curr as *mut InternalNode<*mut ValueNode, NodeInfo, 8, 9>;
            let idx = Self::find_child_index(internal, k);
            // DCHECK_LT(depth, MAX_DEPTH);
            *(path as *mut PathEntry<*mut ValueNode, NodeInfo, 8, 9>).add(depth) =
                PathEntry::<*mut ValueNode, NodeInfo, 8, 9> {
                    parent: internal,
                    child_idx: idx as u16,
                    _of: PhantomData,
                };
            depth = depth.wrapping_add(1);
            curr = *(&raw mut (*internal).children as *mut *mut TreeNodeBase<*mut ValueNode, NodeInfo>).add(idx);
        }
        let mut leaf = curr as *mut LeafNode<*mut ValueNode, NodeInfo>;
        let pos = Self::lower_bound(leaf, k);
        if pos == (*leaf).base.num_keys as usize || *LeafNode::key(leaf, pos) != *k {
            return ptr::null_mut();
        }
        leaf = Self::unshare_path_to_leaf(this, path as *mut PathEntry<*mut ValueNode, NodeInfo, 8, 9>, depth, leaf);
        LeafNode::entries_mut(leaf).add(pos)
    }

    #[inline]
    pub unsafe fn insert_into_non_full_leaf_value_node_node_info(
        leaf: *mut LeafNode<*mut ValueNode, NodeInfo>,
        pos: usize,
        k: *const *mut ValueNode,
    ) -> *mut pair<*mut ValueNode, NodeInfo> {
        // DCHECK_LT(leaf->num_keys, MAX_KEYS);
        let entries = LeafNode::entries_mut(leaf);
        let count = (*leaf).base.num_keys as usize;
        if pos < count {
            rt::new_at(entries.add(count), *entries.add(count - 1));
            let mut i = count - 1;
            while i > pos {
                pair::assign_move(entries.add(i), entries.add(i - 1));
                i -= 1;
            }
        }
        let res = rt::new_at(
            entries.add(pos),
            pair::<*mut ValueNode, NodeInfo>::with_pc_tuple::<*const *mut ValueNode, _>(
                PIECEWISE_CONSTRUCT,
                forward_as_tuple_with_arg::<_, tuple_1<*const *mut ValueNode>>(k),
                forward_as_tuple(),
            ),
        );
        (*leaf).base.num_keys = (count + 1) as u16;
        res
    }

    #[inline]
    pub unsafe fn mutate_values_rec_known_node_aspects_closure(
        this: *mut Self,
        curr: *mut TreeNodeBase<*mut ValueNode, NodeInfo>,
        path: *mut PathEntry<*mut ValueNode, NodeInfo, 8, 9>,
        depth: usize,
        mut path_unshared: bool,
        fn_: *mut KnownNodeAspectsClosure,
    ) {
        if (*curr).is_leaf {
            let mut leaf = curr as *mut LeafNode<*mut ValueNode, NodeInfo>;
            let mut unshared = path_unshared && (*leaf).base.ref_count == 1;
            let mut i: usize = 0;
            let n = (*leaf).base.num_keys as usize;
            while i < n {
                'next: {
                    if !unshared {
                        let mut temp_val = *LeafNode::value(leaf, i);
                        KnownNodeAspectsClosure::call(fn_, *LeafNode::key(leaf, i), &raw mut temp_val);
                        if Self::value_equals(&raw const temp_val, LeafNode::value(leaf, i)) {
                            break 'next;
                        }
                        leaf = Self::unshare_path_to_leaf(this, path, depth, leaf);
                        unshared = true;
                        *LeafNode::value(leaf, i) = temp_val;
                        break 'next;
                    }
                    KnownNodeAspectsClosure::call(fn_, *LeafNode::key(leaf, i), LeafNode::value(leaf, i));
                }
                i += 1;
            }
            return;
        }
        // DCHECK_LT(depth, MAX_DEPTH);
        let mut internal = curr as *mut InternalNode<*mut ValueNode, NodeInfo, 8, 9>;
        let count = (*internal).base.num_keys as usize;
        let mut i: usize = 0;
        while i <= count {
            *path.add(depth) =
                PathEntry::<*mut ValueNode, NodeInfo, 8, 9> { parent: internal, child_idx: i as u16, _of: PhantomData };
            Self::mutate_values_rec_known_node_aspects_closure(
                this,
                *(&raw mut (*internal).children as *mut *mut TreeNodeBase<*mut ValueNode, NodeInfo>).add(i),
                path,
                depth.wrapping_add(1),
                path_unshared && (*internal).base.ref_count == 1,
                fn_,
            );
            // Reload `internal` in case a descendant unshared the path; if so, the
            // path down to `internal` is now exclusively owned (`ref_count == 1`).
            if (*path.add(depth)).parent != internal {
                internal = (*path.add(depth)).parent;
                path_unshared = true;
            }
            i += 1;
        }
    }
}

impl KnaMap<*mut ValueNode, *mut ValueNode, 8, 9> {
    #[inline]
    pub unsafe fn new_move(other: *mut Self) -> Self {
        let this = Self { root: (*other).root, pool: (*other).pool, size: (*other).size };
        (*other).root = ptr::null_mut();
        (*other).size = 0;
        this
    }

    /// Destructively merges `rhs` into `*this` in ascending key order (`rhs` must
    /// be a distinct `KnaMap` instance):
    /// - Keys in both maps: `merge(const Key&, Value& lhs, const Value& rhs)` may
    ///   mutate `lhs` and returns true to keep the entry, or false to erase it.
    ///   For `Value == ValueNode*`, if `merge` returns false and either value is
    ///   an Identity wrapper, `lhs` is updated to `lhs->unwrap_identities()` and
    ///   `merge` is retried with the unwrapped values. When `KeepLhsOnlyFunc` is
    ///   `NeverKeepLhsOnly`, `CanSkipSharedRange` skips shared roots and leaves
    ///   once value-type-specific survival and side-effect invariants are met.
    /// - Keys only in `*this`: `keep_lhs_only(const Key&, Value& lhs)` may mutate
    ///   `lhs` and returns true to keep the entry, or false to erase it.
    /// - Keys only in `rhs`: dropped.
    #[inline]
    pub unsafe fn destructively_merge_with_merge_for_loop_closure(
        this: *mut Self,
        rhs: *const Self,
        merge: *mut KnownNodeAspectsMergeForLoopClosure_3,
        keep_lhs_only: *mut KnownNodeAspectsMergeForLoopClosure,
    ) {
        // DCHECK_NE(this, &rhs);
        // DCHECK_EQ(pool->zone, rhs.pool->zone);
        if (*this).root.is_null() {
            return;
        }
        if (*rhs).root.is_null() {
            Self::erase_if(
                this,
                &mut KnaMapDestructivelyMergeWithClosureValueNodeMergeForLoopClosureRef {
                    keep_lhs_only,
                    _of: PhantomData,
                },
            );
            return;
        }
        if Self::is_shared_with(this, rhs)
            && Self::can_skip_shared_range::<false, _, _>(Self::begin(this), Self::end(this), merge)
        {
            return;
        }
        let mut rhs_it = Self::begin(rhs);
        let mut rhs_end = Self::end(rhs);
        let mut eval_entry =
            KnaMapDestructivelyMergeWithClosureValueNodeMergeForLoopClosureRef_2 { merge, _of: PhantomData };
        let process_leaf = KnaMapDestructivelyMergeWithClosureValueNodeMergeForLoopClosureRef_3 {
            rhs_it: &raw mut rhs_it,
            rhs_end: &raw mut rhs_end,
            eval_entry: &raw mut eval_entry,
            keep_lhs_only,
            _of: PhantomData,
        };
        if (*(*this).root).is_leaf {
            let mut leaf = (*this).root as *mut LeafNode<*mut ValueNode, *mut ValueNode>;
            let old_count = (*leaf).base.num_keys as usize;
            let write_idx = KnaMapDestructivelyMergeWithClosureValueNodeMergeForLoopClosureRef_3::call(
                &raw const process_leaf,
                &raw mut leaf,
                (*leaf).base.ref_count == 1,
                move |l: *mut *mut LeafNode<*mut ValueNode, *mut ValueNode>| {
                    *l = Self::unshare_leaf(this, *l);
                    (*this).root = *l as *mut TreeNodeBase<*mut ValueNode, *mut ValueNode>;
                },
            );
            if write_idx == old_count {
                return;
            }
            if write_idx == 0 {
                Self::release(this, (*this).root);
                (*this).root = ptr::null_mut();
                (*this).size = 0;
                return;
            }
            (*leaf).base.num_keys = write_idx as u16;
            (*this).size = write_idx as u32;
            return;
        }
        rt::object!(
            SmallVector<*mut LeafNode<*mut ValueNode, *mut ValueNode>, 64>,
            old_leaves =
                <SmallVector<*mut LeafNode<*mut ValueNode, *mut ValueNode>, 64>>::construct::<{ INLINE_SIZE_64 }>()
        );
        Self::collect_leaves((*this).root, old_leaves);
        rt::object!(
            SmallVector<*mut LeafNode<*mut ValueNode, *mut ValueNode>, 64>,
            out_leaves =
                <SmallVector<*mut LeafNode<*mut ValueNode, *mut ValueNode>, 64>>::construct::<{ INLINE_SIZE_64 }>()
        );
        let mut tree_detached = false;
        let mut leaf_idx: usize = 0;
        let ensure_detached = {
            let tree_detached = &raw mut tree_detached;
            let leaf_idx = &raw const leaf_idx;
            move || {
                if *tree_detached {
                    return;
                }
                *tree_detached = true;
                for l in rt::values(SmallVector::begin_mut(old_leaves), SmallVector::end_mut(old_leaves)) {
                    Self::add_ref(l as *mut TreeNodeBase<*mut ValueNode, *mut ValueNode>);
                }
                Self::release(this, (*this).root);
                (*this).root = ptr::null_mut();
                SmallVector::reserve(out_leaves, SmallVector::size(old_leaves));
                let mut j: usize = 0;
                while j < *leaf_idx {
                    SmallVector::push_back(out_leaves, *SmallVector::index_mut(old_leaves, j));
                    j += 1;
                }
            }
        };
        let mut new_total_size: usize = 0;
        while leaf_idx < SmallVector::size(old_leaves) {
            'next: {
                let mut leaf = *SmallVector::index_mut(old_leaves, leaf_idx);
                let old_count = (*leaf).base.num_keys as usize;
                let first_k = LeafNode::key(leaf, 0);
                while KnaMapConstIteratorValueNode::ne(&raw const rhs_it, &raw const rhs_end)
                    && (*KnaMapConstIteratorValueNode::arrow(&raw const rhs_it)).first < *first_k
                {
                    KnaMapConstIteratorValueNode::inc(&raw mut rhs_it);
                }
                if KnaMapConstIteratorValueNode::ne(&raw const rhs_it, &raw const rhs_end)
                    && KnaMapConstIteratorValueNode::current_leaf(&raw const rhs_it)
                        == leaf as *const LeafNode<*mut ValueNode, *mut ValueNode>
                    && Self::can_skip_shared_range::<false, _, _>(
                        LeafNode::entries_mut(leaf),
                        LeafNode::entries_mut(leaf).add(old_count),
                        merge,
                    )
                {
                    // DCHECK_EQ(rhs_it.current_index(), 0);
                    KnaMapConstIteratorValueNode::skip_current_leaf(&raw mut rhs_it);
                    new_total_size = new_total_size.wrapping_add(old_count);
                    if tree_detached {
                        Self::append_or_coalesce_leaf(this, out_leaves, leaf);
                    }
                    break 'next;
                }
                let write_idx = KnaMapDestructivelyMergeWithClosureValueNodeMergeForLoopClosureRef_3::call(
                    &raw const process_leaf,
                    &raw mut leaf,
                    tree_detached && (*leaf).base.ref_count == 1,
                    move |l: *mut *mut LeafNode<*mut ValueNode, *mut ValueNode>| {
                        ensure_detached();
                        if (**l).base.ref_count > 1 {
                            *l = Self::unshare_leaf(this, *l);
                        }
                    },
                );
                if write_idx == 0 {
                    ensure_detached();
                    Self::release(this, leaf as *mut TreeNodeBase<*mut ValueNode, *mut ValueNode>);
                    break 'next;
                }
                if write_idx < old_count {
                    (*leaf).base.num_keys = write_idx as u16;
                }
                new_total_size = new_total_size.wrapping_add(write_idx);
                if tree_detached {
                    Self::append_or_coalesce_leaf(this, out_leaves, leaf);
                }
            }
            leaf_idx = leaf_idx.wrapping_add(1);
        }
        if !tree_detached {
            return;
        }
        Self::build_tree_from_leaves::<{ MAX_CHILDREN }, { MIN_KEYS }>(this, out_leaves, new_total_size);
    }

    #[inline]
    pub unsafe fn destructively_merge_with_default_merge_func(
        this: *mut Self,
        rhs: *const Self,
        merge: *mut DefaultMergeFunc,
        keep_lhs_only: *mut NeverKeepLhsOnly,
    ) {
        // DCHECK_NE(this, &rhs);
        // DCHECK_EQ(pool->zone, rhs.pool->zone);
        if (*this).root.is_null() {
            return;
        }
        if (*rhs).root.is_null() {
            Self::clear(this);
            return;
        }
        if Self::is_shared_with(this, rhs)
            && Self::can_skip_shared_range::<true, _, _>(Self::begin(this), Self::end(this), *merge)
        {
            return;
        }
        let mut rhs_it = Self::begin(rhs);
        let mut rhs_end = Self::end(rhs);
        let mut eval_entry = KnaMapDestructivelyMergeWithClosureValueNodeDefaultMergeFunc { merge, _of: PhantomData };
        let process_leaf = KnaMapDestructivelyMergeWithClosureValueNodeDefaultMergeFunc_2 {
            rhs_it: &raw mut rhs_it,
            rhs_end: &raw mut rhs_end,
            eval_entry: &raw mut eval_entry,
            keep_lhs_only,
            _of: PhantomData,
        };
        if (*(*this).root).is_leaf {
            let mut leaf = (*this).root as *mut LeafNode<*mut ValueNode, *mut ValueNode>;
            let old_count = (*leaf).base.num_keys as usize;
            let write_idx = KnaMapDestructivelyMergeWithClosureValueNodeDefaultMergeFunc_2::call(
                &raw const process_leaf,
                &raw mut leaf,
                (*leaf).base.ref_count == 1,
                move |l: *mut *mut LeafNode<*mut ValueNode, *mut ValueNode>| {
                    *l = Self::unshare_leaf(this, *l);
                    (*this).root = *l as *mut TreeNodeBase<*mut ValueNode, *mut ValueNode>;
                },
            );
            if write_idx == old_count {
                return;
            }
            if write_idx == 0 {
                Self::release(this, (*this).root);
                (*this).root = ptr::null_mut();
                (*this).size = 0;
                return;
            }
            (*leaf).base.num_keys = write_idx as u16;
            (*this).size = write_idx as u32;
            return;
        }
        rt::object!(
            SmallVector<*mut LeafNode<*mut ValueNode, *mut ValueNode>, 64>,
            old_leaves =
                <SmallVector<*mut LeafNode<*mut ValueNode, *mut ValueNode>, 64>>::construct::<{ INLINE_SIZE_64 }>()
        );
        Self::collect_leaves((*this).root, old_leaves);
        rt::object!(
            SmallVector<*mut LeafNode<*mut ValueNode, *mut ValueNode>, 64>,
            out_leaves =
                <SmallVector<*mut LeafNode<*mut ValueNode, *mut ValueNode>, 64>>::construct::<{ INLINE_SIZE_64 }>()
        );
        let mut tree_detached = false;
        let mut leaf_idx: usize = 0;
        let ensure_detached = {
            let tree_detached = &raw mut tree_detached;
            let leaf_idx = &raw const leaf_idx;
            move || {
                if *tree_detached {
                    return;
                }
                *tree_detached = true;
                for l in rt::values(SmallVector::begin_mut(old_leaves), SmallVector::end_mut(old_leaves)) {
                    Self::add_ref(l as *mut TreeNodeBase<*mut ValueNode, *mut ValueNode>);
                }
                Self::release(this, (*this).root);
                (*this).root = ptr::null_mut();
                SmallVector::reserve(out_leaves, SmallVector::size(old_leaves));
                let mut j: usize = 0;
                while j < *leaf_idx {
                    SmallVector::push_back(out_leaves, *SmallVector::index_mut(old_leaves, j));
                    j += 1;
                }
            }
        };
        let mut new_total_size: usize = 0;
        while leaf_idx < SmallVector::size(old_leaves) {
            'next: {
                let mut leaf = *SmallVector::index_mut(old_leaves, leaf_idx);
                let old_count = (*leaf).base.num_keys as usize;
                let first_k = LeafNode::key(leaf, 0);
                while KnaMapConstIteratorValueNode::ne(&raw const rhs_it, &raw const rhs_end)
                    && (*KnaMapConstIteratorValueNode::arrow(&raw const rhs_it)).first < *first_k
                {
                    KnaMapConstIteratorValueNode::inc(&raw mut rhs_it);
                }
                if KnaMapConstIteratorValueNode::ne(&raw const rhs_it, &raw const rhs_end)
                    && KnaMapConstIteratorValueNode::current_leaf(&raw const rhs_it)
                        == leaf as *const LeafNode<*mut ValueNode, *mut ValueNode>
                    && Self::can_skip_shared_range::<true, _, _>(
                        LeafNode::entries_mut(leaf),
                        LeafNode::entries_mut(leaf).add(old_count),
                        *merge,
                    )
                {
                    // DCHECK_EQ(rhs_it.current_index(), 0);
                    KnaMapConstIteratorValueNode::skip_current_leaf(&raw mut rhs_it);
                    new_total_size = new_total_size.wrapping_add(old_count);
                    if tree_detached {
                        Self::append_or_coalesce_leaf(this, out_leaves, leaf);
                    }
                    break 'next;
                }
                let write_idx = KnaMapDestructivelyMergeWithClosureValueNodeDefaultMergeFunc_2::call(
                    &raw const process_leaf,
                    &raw mut leaf,
                    tree_detached && (*leaf).base.ref_count == 1,
                    move |l: *mut *mut LeafNode<*mut ValueNode, *mut ValueNode>| {
                        ensure_detached();
                        if (**l).base.ref_count > 1 {
                            *l = Self::unshare_leaf(this, *l);
                        }
                    },
                );
                if write_idx == 0 {
                    ensure_detached();
                    Self::release(this, leaf as *mut TreeNodeBase<*mut ValueNode, *mut ValueNode>);
                    break 'next;
                }
                if write_idx < old_count {
                    (*leaf).base.num_keys = write_idx as u16;
                }
                new_total_size = new_total_size.wrapping_add(write_idx);
                if tree_detached {
                    Self::append_or_coalesce_leaf(this, out_leaves, leaf);
                }
            }
            leaf_idx = leaf_idx.wrapping_add(1);
        }
        if !tree_detached {
            return;
        }
        Self::build_tree_from_leaves::<{ MAX_CHILDREN }, { MIN_KEYS }>(this, out_leaves, new_total_size);
    }

    #[inline]
    pub unsafe fn includes(
        this: *const Self,
        bs: *const Self,
        compare: Option<unsafe fn(*mut ValueNode, *mut ValueNode) -> bool>,
    ) -> bool {
        if Self::is_shared_with(this, bs) {
            return true;
        }
        let mut a = Self::begin(this);
        let mut b = Self::begin(bs);
        while KnaMapConstIteratorValueNode::ne(&raw const a, &Self::end(this)) {
            if KnaMapConstIteratorValueNode::ne(&raw const b, &Self::end(bs))
                && KnaMapConstIteratorValueNode::current_leaf(&raw const a)
                    == KnaMapConstIteratorValueNode::current_leaf(&raw const b)
                && KnaMapConstIteratorValueNode::current_index(&raw const a)
                    == KnaMapConstIteratorValueNode::current_index(&raw const b)
            {
                KnaMapConstIteratorValueNode::skip_current_leaf(&raw mut a);
                KnaMapConstIteratorValueNode::skip_current_leaf(&raw mut b);
                continue;
            }
            if KnaMapConstIteratorValueNode::eq(&raw const b, &Self::end(bs)) {
                return false;
            }
            while (*KnaMapConstIteratorValueNode::arrow(&raw const b)).first
                < (*KnaMapConstIteratorValueNode::arrow(&raw const a)).first
            {
                KnaMapConstIteratorValueNode::inc(&raw mut b);
                if KnaMapConstIteratorValueNode::eq(&raw const b, &Self::end(bs)) {
                    return false;
                }
            }
            if (*KnaMapConstIteratorValueNode::arrow(&raw const a)).first
                != (*KnaMapConstIteratorValueNode::arrow(&raw const b)).first
            {
                return false;
            }
            if !rt::known(compare)(
                (*KnaMapConstIteratorValueNode::arrow(&raw const a)).second,
                (*KnaMapConstIteratorValueNode::arrow(&raw const b)).second,
            ) {
                return false;
            }
            KnaMapConstIteratorValueNode::inc(&raw mut a);
            KnaMapConstIteratorValueNode::inc(&raw mut b);
        }
        true
    }

    #[inline]
    pub unsafe fn insert_into_non_full_leaf_value_node_value_node(
        leaf: *mut LeafNode<*mut ValueNode, *mut ValueNode>,
        pos: usize,
        k: *const *mut ValueNode,
    ) -> *mut pair<*mut ValueNode, *mut ValueNode> {
        // DCHECK_LT(leaf->num_keys, MAX_KEYS);
        let entries = LeafNode::entries_mut(leaf);
        let count = (*leaf).base.num_keys as usize;
        if pos < count {
            rt::new_at(entries.add(count), *entries.add(count - 1));
            let mut i = count - 1;
            while i > pos {
                pair::assign_move(entries.add(i), entries.add(i - 1));
                i -= 1;
            }
        }
        let res = rt::new_at(
            entries.add(pos),
            pair::<*mut ValueNode, *mut ValueNode>::with_pc_tuple_2(
                PIECEWISE_CONSTRUCT,
                forward_as_tuple_with_arg::<_, tuple_1<*const *mut ValueNode>>(k),
                forward_as_tuple(),
            ),
        );
        (*leaf).base.num_keys = (count + 1) as u16;
        res
    }
}

impl<const MAX_KEYS: usize, const N: usize> KnaMap_2<i32, i32, MAX_KEYS, N> {
    #[inline]
    pub unsafe fn assign(this: *mut Self, other: *const Self) -> *mut Self {
        if this as *const Self != other {
            // DCHECK_EQ(pool->zone, other.pool->zone);
            Self::add_ref((*other).root);
            Self::release(this, (*this).root);
            (*this).root = (*other).root;
            (*this).pool = (*other).pool;
            (*this).size = (*other).size;
        }
        this
    }

    #[inline]
    pub unsafe fn assign_move(this: *mut Self, other: *mut Self) -> *mut Self {
        if this != other {
            // DCHECK_EQ(pool->zone, other.pool->zone);
            Self::release(this, (*this).root);
            (*this).root = (*other).root;
            (*this).pool = (*other).pool;
            (*this).size = (*other).size;
            (*other).root = ptr::null_mut();
            (*other).size = 0;
        }
        this
    }

    #[inline]
    pub unsafe fn empty(this: *const Self) -> bool { (*this).size == 0 }

    #[inline]
    pub unsafe fn find(
        this: *const Self,
        k: *const i32,
    ) -> KnaMapConstIterator<i32, i32, MAX_KEYS, LeafNode_2<i32, i32, MAX_KEYS>, N> {
        Self::find_const_iterator(this, k)
    }

    #[inline]
    pub unsafe fn try_emplace<Args0: Copy, T: Copy, const M: u16, const K: usize, const L: usize, const N2: usize>(
        this: *mut Self,
        k: *const i32,
        args: T,
    ) -> pair<KnaMapIterator<i32, i32, MAX_KEYS>, bool>
    where
        Self: InsertIntoNonFullLeafWithArgs<MAX_KEYS, T, Args0>,
    {
        let pair { first: ptr, second: inserted } = Self::insert_impl::<Args0, T, M, K, L, N2>(this, k, args);
        pair::with_u1(KnaMapIterator::<i32, i32, MAX_KEYS>::new(ptr), inserted)
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn erase<const M: usize, const K: usize>(this: *mut Self, k: *const i32) -> usize
    where
        SmallVector<*mut TreeNodeBase<i32, i32, MAX_KEYS>, 64>: rt::Destroy,
        SmallVector<*mut LeafNode_2<i32, i32, MAX_KEYS>, 64>: rt::Destroy,
        KnaMapEraseIfClosure<i32, i32, MAX_KEYS, EraseClosure<i32, i32, MAX_KEYS>>:
            CallWithLeaf<MAX_KEYS> + CallWithLeaf<MAX_KEYS>,
    {
        if (*this).root.is_null() {
            return 0;
        }
        rt::local!(path, [PathEntry<i32, i32, MAX_KEYS, N>; MAX_DEPTH]);
        let mut depth: usize = 0;
        let mut curr = (*this).root;
        while !(*curr).is_leaf {
            let internal = curr as *mut InternalNode<i32, i32, MAX_KEYS, N>;
            let idx = Self::find_child_index(internal, k);
            // DCHECK_LT(depth, MAX_DEPTH);
            *(path as *mut PathEntry<i32, i32, MAX_KEYS, N>).add(depth) =
                PathEntry::<i32, i32, MAX_KEYS, N> { parent: internal, child_idx: idx as u16, _of: PhantomData };
            depth = depth.wrapping_add(1);
            curr = *(&raw mut (*internal).children as *mut *mut TreeNodeBase<i32, i32, MAX_KEYS>).add(idx);
        }
        let mut leaf = curr as *mut LeafNode_2<i32, i32, MAX_KEYS>;
        let pos = Self::lower_bound(leaf, k);
        if pos == (*leaf).base.num_keys as usize || *LeafNode_2::key(leaf, pos) != *k {
            return 0;
        }
        if depth == 0 || (*leaf).base.num_keys as usize > M {
            if depth == 0 && (*leaf).base.num_keys == 1 {
                Self::release(this, (*this).root);
                (*this).root = ptr::null_mut();
                (*this).size = 0;
                return 1;
            }
            leaf = Self::unshare_path_to_leaf(this, path as *mut PathEntry<i32, i32, MAX_KEYS, N>, depth, leaf);
            let entries = LeafNode_2::entries_mut(leaf);
            let count = (*leaf).base.num_keys as usize;
            let mut i = pos;
            while i.wrapping_add(1) < count {
                pair::assign_move(entries.add(i), entries.add(i.wrapping_add(1)));
                i = i.wrapping_add(1);
            }
            (*leaf).base.num_keys = count.wrapping_sub(1) as u16;
            (*this).size = (*this).size.wrapping_sub(1);
            return 1;
        }
        Self::erase_if::<EraseClosure<i32, i32, MAX_KEYS>, M, K>(
            this,
            &mut EraseClosure::<i32, i32, MAX_KEYS> { k, _of: PhantomData },
        )
    }

    /// Visits all entries in ascending key order, allowing `fn(const Key&,
    /// Value&)` to mutate `Value&` in place without changing keys or erasing
    /// entries. Unshares only leaves where `fn` actually modifies `val`.
    #[inline]
    pub unsafe fn mutate_values<T: Copy>(this: *mut Self, fn_: impl Fn(T, *mut i32) + Copy)
    where
        Self: MutateValuesRec_2<MAX_KEYS, N, T>,
    {
        if (*this).root.is_null() {
            return;
        }
        rt::local!(path, [PathEntry<i32, i32, MAX_KEYS, N>; MAX_DEPTH]);
        <Self as MutateValuesRec_2<MAX_KEYS, N, T>>::mutate_values_rec(
            this,
            (*this).root,
            path as *mut PathEntry<i32, i32, MAX_KEYS, N>,
            0,
            /* path_unshared= */ true,
            fn_,
        );
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn remap_keys<const M: u16, const K: usize, const L: usize, const N2: usize>(
        this: *mut Self,
        remap_key: impl Fn(i32) -> i32 + Copy,
        combine: impl Fn(*mut i32, i32) + Copy,
    ) {
        if (*this).root.is_null() {
            return;
        }
        let mut any_changed = false;
        let mut begin = Self::begin(this);
        let end = Self::end(this);
        while KnaMapConstIterator::ne(&raw const begin, &raw const end) {
            let parts = KnaMapConstIterator::deref(&raw const begin);
            let k = &raw const (*parts).first;
            if remap_key(*k) != *k {
                any_changed = true;
                break;
            }
            KnaMapConstIterator::<i32, i32, MAX_KEYS, LeafNode_2<i32, i32, MAX_KEYS>, N>::inc(&raw mut begin);
        }
        if !any_changed {
            return;
        }
        rt::scoped!(Self, remapped = Self::new((*this).pool));
        let mut begin_2 = Self::begin(this);
        let end_2 = Self::end(this);
        while KnaMapConstIterator::ne(&raw const begin_2, &raw const end_2) {
            let parts = KnaMapConstIterator::deref(&raw const begin_2);
            let k = &raw const (*parts).first;
            let v = &raw const (*parts).second;
            let pair { first: it, second: inserted } =
                Self::try_emplace::<*const i32, _, M, K, L, N2>(&raw mut remapped, &remap_key(*k), v);
            if !inserted {
                combine(&raw mut (*it.arrow()).second, *v);
            }
            KnaMapConstIterator::<i32, i32, MAX_KEYS, LeafNode_2<i32, i32, MAX_KEYS>, N>::inc(&raw mut begin_2);
        }
        Self::assign_move(this, &raw mut remapped);
    }

    /// Visits entries in ascending key order, erasing those for which
    /// `pred(const Key&, Value&)` returns true. `pred` may mutate `Value&` in
    /// place for surviving entries. Preserves shared leaves when no entry in a
    /// leaf is erased or modified.
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn erase_if<Pred: Copy, const M: usize, const K: usize>(this: *mut Self, pred: *mut Pred) -> usize
    where
        SmallVector<*mut TreeNodeBase<i32, i32, MAX_KEYS>, 64>: rt::Destroy,
        SmallVector<*mut LeafNode_2<i32, i32, MAX_KEYS>, 64>: rt::Destroy,
        KnaMapEraseIfClosure<i32, i32, MAX_KEYS, Pred>: CallWithLeaf<MAX_KEYS> + CallWithLeaf<MAX_KEYS>,
    {
        if (*this).root.is_null() {
            return 0;
        }
        let process_leaf = KnaMapEraseIfClosure::<i32, i32, MAX_KEYS, Pred> { pred, _of: PhantomData };
        if (*(*this).root).is_leaf {
            let mut leaf = (*this).root as *mut LeafNode_2<i32, i32, MAX_KEYS>;
            let old_count = (*leaf).base.num_keys as usize;
            let write_idx = <KnaMapEraseIfClosure<i32, i32, MAX_KEYS, Pred> as CallWithLeaf<MAX_KEYS>>::call(
                &raw const process_leaf,
                &raw mut leaf,
                (*leaf).base.ref_count == 1,
                move |l: *mut *mut LeafNode_2<i32, i32, MAX_KEYS>| {
                    *l = Self::unshare_leaf(this, *l);
                    (*this).root = *l as *mut TreeNodeBase<i32, i32, MAX_KEYS>;
                },
            );
            let erased = old_count.wrapping_sub(write_idx);
            if erased == 0 {
                return 0;
            }
            if write_idx == 0 {
                Self::release(this, (*this).root);
                (*this).root = ptr::null_mut();
                (*this).size = 0;
                return erased;
            }
            (*leaf).base.num_keys = write_idx as u16;
            (*this).size = (*this).size.wrapping_sub(erased as u32);
            return erased;
        }
        rt::object!(
            SmallVector<*mut LeafNode_2<i32, i32, MAX_KEYS>, 64>,
            old_leaves = <SmallVector<*mut LeafNode_2<i32, i32, MAX_KEYS>, 64>>::construct::<{ INLINE_SIZE_64 }>()
        );
        Self::collect_leaves((*this).root, old_leaves);
        rt::object!(
            SmallVector<*mut LeafNode_2<i32, i32, MAX_KEYS>, 64>,
            out_leaves = <SmallVector<*mut LeafNode_2<i32, i32, MAX_KEYS>, 64>>::construct::<{ INLINE_SIZE_64 }>()
        );
        let mut tree_detached = false;
        let mut leaf_idx: usize = 0;
        // Transfers ownership of all leaves from the internal tree to `old_leaves`
        // on the first mutation/erasure: increments each leaf's ref_count before
        // releasing `root` (which drops the internal nodes' references), so leaves
        // exclusively owned by `*this` end up with `ref_count == 1`.
        let ensure_detached = {
            let tree_detached = &raw mut tree_detached;
            let leaf_idx = &raw const leaf_idx;
            move || {
                if *tree_detached {
                    return;
                }
                *tree_detached = true;
                for l in rt::values(SmallVector::begin_mut(old_leaves), SmallVector::end_mut(old_leaves)) {
                    Self::add_ref(l as *mut TreeNodeBase<i32, i32, MAX_KEYS>);
                }
                Self::release(this, (*this).root);
                (*this).root = ptr::null_mut();
                SmallVector::reserve(out_leaves, SmallVector::size(old_leaves));
                let mut j: usize = 0;
                while j < *leaf_idx {
                    SmallVector::push_back(out_leaves, *SmallVector::index_mut(old_leaves, j));
                    j += 1;
                }
            }
        };
        let old_total_size = (*this).size as usize;
        let mut new_total_size: usize = 0;
        while leaf_idx < SmallVector::size(old_leaves) {
            'next: {
                let mut leaf = *SmallVector::index_mut(old_leaves, leaf_idx);
                let old_count = (*leaf).base.num_keys as usize;
                let write_idx = <KnaMapEraseIfClosure<i32, i32, MAX_KEYS, Pred> as CallWithLeaf<MAX_KEYS>>::call(
                    &raw const process_leaf,
                    &raw mut leaf,
                    tree_detached && (*leaf).base.ref_count == 1,
                    move |l: *mut *mut LeafNode_2<i32, i32, MAX_KEYS>| {
                        ensure_detached();
                        if (**l).base.ref_count > 1 {
                            *l = Self::unshare_leaf(this, *l);
                        }
                    },
                );
                if write_idx == 0 {
                    ensure_detached();
                    Self::release(this, leaf as *mut TreeNodeBase<i32, i32, MAX_KEYS>);
                    break 'next;
                }
                if write_idx < old_count {
                    (*leaf).base.num_keys = write_idx as u16;
                }
                new_total_size = new_total_size.wrapping_add(write_idx);
                if tree_detached {
                    Self::append_or_coalesce_leaf::<M>(this, out_leaves, leaf);
                }
            }
            leaf_idx = leaf_idx.wrapping_add(1);
        }
        if !tree_detached {
            return 0;
        }
        Self::build_tree_from_leaves::<K, M>(this, out_leaves, new_total_size);
        old_total_size.wrapping_sub(new_total_size)
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn destructively_merge_with_run_randomized_differential_against_std_map_closure<
        const M: usize,
        const K: usize,
    >(
        this: *mut Self,
        rhs: *const Self,
        merge: *mut KnaMapTestRunRandomizedDifferentialAgainstStdMapClosure_2<Self>,
        keep_lhs_only: *mut KnaMapTestRunRandomizedDifferentialAgainstStdMapClosure<Self>,
    ) where
        SmallVector<*mut TreeNodeBase<i32, i32, MAX_KEYS>, 64>: rt::Destroy,
        SmallVector<*mut LeafNode_2<i32, i32, MAX_KEYS>, 64>: rt::Destroy,
        KnaMapEraseIfClosure<
            i32,
            i32,
            MAX_KEYS,
            KnaMapDestructivelyMergeWithClosure_3<
                i32,
                i32,
                MAX_KEYS,
                KnaMapTestRunRandomizedDifferentialAgainstStdMapClosure_2<Self>,
                KnaMapTestRunRandomizedDifferentialAgainstStdMapClosure<Self>,
            >,
        >: CallWithLeaf<MAX_KEYS> + CallWithLeaf<MAX_KEYS>,
        KnaMapDestructivelyMergeWithClosure<
            i32,
            i32,
            MAX_KEYS,
            KnaMapTestRunRandomizedDifferentialAgainstStdMapClosure_2<Self>,
            KnaMapTestRunRandomizedDifferentialAgainstStdMapClosure<Self>,
            LeafNode_2<i32, i32, MAX_KEYS>,
            KnaMapTestRunRandomizedDifferentialAgainstStdMapClosure_2<Self>,
            KnaMapTestRunRandomizedDifferentialAgainstStdMapClosure<Self>,
            N,
        >: CallWithLeaf_4<MAX_KEYS> + CallWithLeaf_4<MAX_KEYS>,
    {
        // DCHECK_NE(this, &rhs);
        if (*this).root.is_null() {
            return;
        }
        if (*rhs).root.is_null() {
            Self::erase_if::<
                KnaMapDestructivelyMergeWithClosure_3<
                    i32,
                    i32,
                    MAX_KEYS,
                    KnaMapTestRunRandomizedDifferentialAgainstStdMapClosure_2<KnaMap_2<i32, i32, MAX_KEYS, N>>,
                    KnaMapTestRunRandomizedDifferentialAgainstStdMapClosure<KnaMap_2<i32, i32, MAX_KEYS, N>>,
                >,
                M,
                K,
            >(
                this,
                &mut KnaMapDestructivelyMergeWithClosure_3::<
                    i32,
                    i32,
                    MAX_KEYS,
                    KnaMapTestRunRandomizedDifferentialAgainstStdMapClosure_2<KnaMap_2<i32, i32, MAX_KEYS, N>>,
                    KnaMapTestRunRandomizedDifferentialAgainstStdMapClosure<KnaMap_2<i32, i32, MAX_KEYS, N>>,
                    KnaMapTestRunRandomizedDifferentialAgainstStdMapClosure<KnaMap_2<i32, i32, MAX_KEYS, N>>,
                > {
                    keep_lhs_only,
                    _of: PhantomData,
                },
            );
            return;
        }
        if Self::is_shared_with(this, rhs)
            && Self::can_skip_shared_range::<false, _, _>(Self::begin(this), Self::end(this), merge)
        {
            return;
        }
        let mut rhs_it = Self::begin(rhs);
        let mut rhs_end = Self::end(rhs);
        let mut eval_entry = KnaMapDestructivelyMergeWithClosure_2::<
            i32,
            i32,
            MAX_KEYS,
            KnaMapTestRunRandomizedDifferentialAgainstStdMapClosure_2<KnaMap_2<i32, i32, MAX_KEYS, N>>,
            KnaMapTestRunRandomizedDifferentialAgainstStdMapClosure<KnaMap_2<i32, i32, MAX_KEYS, N>>,
            KnaMapTestRunRandomizedDifferentialAgainstStdMapClosure_2<KnaMap_2<i32, i32, MAX_KEYS, N>>,
        > {
            merge,
            _of: PhantomData,
        };
        let process_leaf = KnaMapDestructivelyMergeWithClosure::<
            i32,
            i32,
            MAX_KEYS,
            KnaMapTestRunRandomizedDifferentialAgainstStdMapClosure_2<KnaMap_2<i32, i32, MAX_KEYS, N>>,
            KnaMapTestRunRandomizedDifferentialAgainstStdMapClosure<KnaMap_2<i32, i32, MAX_KEYS, N>>,
            LeafNode_2<i32, i32, MAX_KEYS>,
            KnaMapTestRunRandomizedDifferentialAgainstStdMapClosure_2<KnaMap_2<i32, i32, MAX_KEYS, N>>,
            KnaMapTestRunRandomizedDifferentialAgainstStdMapClosure<KnaMap_2<i32, i32, MAX_KEYS, N>>,
            N,
        > {
            rhs_it: &raw mut rhs_it,
            rhs_end: &raw mut rhs_end,
            eval_entry: &raw mut eval_entry,
            keep_lhs_only,
            _of: PhantomData,
        };
        if (*(*this).root).is_leaf {
            let mut leaf = (*this).root as *mut LeafNode_2<i32, i32, MAX_KEYS>;
            let old_count = (*leaf).base.num_keys as usize;
            let write_idx = <KnaMapDestructivelyMergeWithClosure<
                i32,
                i32,
                MAX_KEYS,
                KnaMapTestRunRandomizedDifferentialAgainstStdMapClosure_2<Self>,
                KnaMapTestRunRandomizedDifferentialAgainstStdMapClosure<Self>,
                LeafNode_2<i32, i32, MAX_KEYS>,
                KnaMapTestRunRandomizedDifferentialAgainstStdMapClosure_2<Self>,
                KnaMapTestRunRandomizedDifferentialAgainstStdMapClosure<Self>,
                N,
            > as CallWithLeaf_4<MAX_KEYS>>::call(
                &raw const process_leaf,
                &raw mut leaf,
                (*leaf).base.ref_count == 1,
                move |l: *mut *mut LeafNode_2<i32, i32, MAX_KEYS>| {
                    *l = Self::unshare_leaf(this, *l);
                    (*this).root = *l as *mut TreeNodeBase<i32, i32, MAX_KEYS>;
                },
            );
            if write_idx == old_count {
                return;
            }
            if write_idx == 0 {
                Self::release(this, (*this).root);
                (*this).root = ptr::null_mut();
                (*this).size = 0;
                return;
            }
            (*leaf).base.num_keys = write_idx as u16;
            (*this).size = write_idx as u32;
            return;
        }
        rt::object!(
            SmallVector<*mut LeafNode_2<i32, i32, MAX_KEYS>, 64>,
            old_leaves = <SmallVector<*mut LeafNode_2<i32, i32, MAX_KEYS>, 64>>::construct::<{ INLINE_SIZE_64 }>()
        );
        Self::collect_leaves((*this).root, old_leaves);
        rt::object!(
            SmallVector<*mut LeafNode_2<i32, i32, MAX_KEYS>, 64>,
            out_leaves = <SmallVector<*mut LeafNode_2<i32, i32, MAX_KEYS>, 64>>::construct::<{ INLINE_SIZE_64 }>()
        );
        let mut tree_detached = false;
        let mut leaf_idx: usize = 0;
        let ensure_detached = {
            let tree_detached = &raw mut tree_detached;
            let leaf_idx = &raw const leaf_idx;
            move || {
                if *tree_detached {
                    return;
                }
                *tree_detached = true;
                for l in rt::values(SmallVector::begin_mut(old_leaves), SmallVector::end_mut(old_leaves)) {
                    Self::add_ref(l as *mut TreeNodeBase<i32, i32, MAX_KEYS>);
                }
                Self::release(this, (*this).root);
                (*this).root = ptr::null_mut();
                SmallVector::reserve(out_leaves, SmallVector::size(old_leaves));
                let mut j: usize = 0;
                while j < *leaf_idx {
                    SmallVector::push_back(out_leaves, *SmallVector::index_mut(old_leaves, j));
                    j += 1;
                }
            }
        };
        let mut new_total_size: usize = 0;
        while leaf_idx < SmallVector::size(old_leaves) {
            'next: {
                let mut leaf = *SmallVector::index_mut(old_leaves, leaf_idx);
                let old_count = (*leaf).base.num_keys as usize;
                let first_k = LeafNode_2::key(leaf, 0);
                while KnaMapConstIterator::ne(&raw const rhs_it, &raw const rhs_end)
                    && (*KnaMapConstIterator::arrow(&raw const rhs_it)).first < *first_k
                {
                    KnaMapConstIterator::<i32, i32, MAX_KEYS, LeafNode_2<i32, i32, MAX_KEYS>, N>::inc(&raw mut rhs_it);
                }
                if KnaMapConstIterator::ne(&raw const rhs_it, &raw const rhs_end)
                    && KnaMapConstIterator::current_leaf(&raw const rhs_it)
                        == leaf as *const LeafNode_2<i32, i32, MAX_KEYS>
                    && Self::can_skip_shared_range::<false, _, _>(
                        LeafNode_2::entries_mut(leaf),
                        LeafNode_2::entries_mut(leaf).add(old_count),
                        merge,
                    )
                {
                    // DCHECK_EQ(rhs_it.current_index(), 0);
                    KnaMapConstIterator::skip_current_leaf(&raw mut rhs_it);
                    new_total_size = new_total_size.wrapping_add(old_count);
                    if tree_detached {
                        Self::append_or_coalesce_leaf::<M>(this, out_leaves, leaf);
                    }
                    break 'next;
                }
                let write_idx = <KnaMapDestructivelyMergeWithClosure<
                    i32,
                    i32,
                    MAX_KEYS,
                    KnaMapTestRunRandomizedDifferentialAgainstStdMapClosure_2<Self>,
                    KnaMapTestRunRandomizedDifferentialAgainstStdMapClosure<Self>,
                    LeafNode_2<i32, i32, MAX_KEYS>,
                    KnaMapTestRunRandomizedDifferentialAgainstStdMapClosure_2<Self>,
                    KnaMapTestRunRandomizedDifferentialAgainstStdMapClosure<Self>,
                    N,
                > as CallWithLeaf_4<MAX_KEYS>>::call(
                    &raw const process_leaf,
                    &raw mut leaf,
                    tree_detached && (*leaf).base.ref_count == 1,
                    move |l: *mut *mut LeafNode_2<i32, i32, MAX_KEYS>| {
                        ensure_detached();
                        if (**l).base.ref_count > 1 {
                            *l = Self::unshare_leaf(this, *l);
                        }
                    },
                );
                if write_idx == 0 {
                    ensure_detached();
                    Self::release(this, leaf as *mut TreeNodeBase<i32, i32, MAX_KEYS>);
                    break 'next;
                }
                if write_idx < old_count {
                    (*leaf).base.num_keys = write_idx as u16;
                }
                new_total_size = new_total_size.wrapping_add(write_idx);
                if tree_detached {
                    Self::append_or_coalesce_leaf::<M>(this, out_leaves, leaf);
                }
            }
            leaf_idx = leaf_idx.wrapping_add(1);
        }
        if !tree_detached {
            return;
        }
        Self::build_tree_from_leaves::<K, M>(this, out_leaves, new_total_size);
    }

    #[inline]
    pub unsafe fn includes(
        this: *const Self,
        bs: *const Self,
        compare: impl Fn(i32, i32) -> bool + Copy,
        is_empty: impl Fn(i32) -> bool + Copy,
    ) -> bool {
        if Self::is_shared_with(this, bs) {
            return true;
        }
        let mut a = Self::begin(this);
        let mut b = Self::begin(bs);
        while KnaMapConstIterator::ne(&raw const a, &Self::end(this)) {
            if KnaMapConstIterator::ne(&raw const b, &Self::end(bs))
                && KnaMapConstIterator::current_leaf(&raw const a) == KnaMapConstIterator::current_leaf(&raw const b)
                && KnaMapConstIterator::current_index(&raw const a) == KnaMapConstIterator::current_index(&raw const b)
            {
                KnaMapConstIterator::skip_current_leaf(&raw mut a);
                KnaMapConstIterator::skip_current_leaf(&raw mut b);
                continue;
            }
            if is_empty((*KnaMapConstIterator::arrow(&raw const a)).second) {
                KnaMapConstIterator::<i32, i32, MAX_KEYS, LeafNode_2<i32, i32, MAX_KEYS>, N>::inc(&raw mut a);
                continue;
            }
            if KnaMapConstIterator::eq(&raw const b, &Self::end(bs)) {
                return false;
            }
            while (*KnaMapConstIterator::arrow(&raw const b)).first < (*KnaMapConstIterator::arrow(&raw const a)).first
            {
                KnaMapConstIterator::<i32, i32, MAX_KEYS, LeafNode_2<i32, i32, MAX_KEYS>, N>::inc(&raw mut b);
                if KnaMapConstIterator::eq(&raw const b, &Self::end(bs)) {
                    return false;
                }
            }
            if (*KnaMapConstIterator::arrow(&raw const a)).first != (*KnaMapConstIterator::arrow(&raw const b)).first {
                return false;
            }
            if !compare(
                (*KnaMapConstIterator::arrow(&raw const a)).second,
                (*KnaMapConstIterator::arrow(&raw const b)).second,
            ) {
                return false;
            }
            KnaMapConstIterator::<i32, i32, MAX_KEYS, LeafNode_2<i32, i32, MAX_KEYS>, N>::inc(&raw mut a);
            KnaMapConstIterator::<i32, i32, MAX_KEYS, LeafNode_2<i32, i32, MAX_KEYS>, N>::inc(&raw mut b);
        }
        true
    }

    #[inline]
    pub unsafe fn includes_i32(this: *const Self, bs: *const Self, compare: *const equal_to<i32>) -> bool {
        if Self::is_shared_with(this, bs) {
            return true;
        }
        let mut a = Self::begin(this);
        let mut b = Self::begin(bs);
        while KnaMapConstIterator::ne(&raw const a, &Self::end(this)) {
            if KnaMapConstIterator::ne(&raw const b, &Self::end(bs))
                && KnaMapConstIterator::current_leaf(&raw const a) == KnaMapConstIterator::current_leaf(&raw const b)
                && KnaMapConstIterator::current_index(&raw const a) == KnaMapConstIterator::current_index(&raw const b)
            {
                KnaMapConstIterator::skip_current_leaf(&raw mut a);
                KnaMapConstIterator::skip_current_leaf(&raw mut b);
                continue;
            }
            if KnaMapConstIterator::eq(&raw const b, &Self::end(bs)) {
                return false;
            }
            while (*KnaMapConstIterator::arrow(&raw const b)).first < (*KnaMapConstIterator::arrow(&raw const a)).first
            {
                KnaMapConstIterator::<i32, i32, MAX_KEYS, LeafNode_2<i32, i32, MAX_KEYS>, N>::inc(&raw mut b);
                if KnaMapConstIterator::eq(&raw const b, &Self::end(bs)) {
                    return false;
                }
            }
            if (*KnaMapConstIterator::arrow(&raw const a)).first != (*KnaMapConstIterator::arrow(&raw const b)).first {
                return false;
            }
            if !(*compare).call_2(
                (*KnaMapConstIterator::arrow(&raw const a)).second,
                (*KnaMapConstIterator::arrow(&raw const b)).second,
            ) {
                return false;
            }
            KnaMapConstIterator::<i32, i32, MAX_KEYS, LeafNode_2<i32, i32, MAX_KEYS>, N>::inc(&raw mut a);
            KnaMapConstIterator::<i32, i32, MAX_KEYS, LeafNode_2<i32, i32, MAX_KEYS>, N>::inc(&raw mut b);
        }
        true
    }

    #[inline]
    pub unsafe fn can_skip_shared_range<const IS_DEFAULT_MERGE: bool, Iter: Copy, T: Copy>(
        first: Iter,
        last: Iter,
        merge: T,
    ) -> bool {
        IS_DEFAULT_MERGE
    }

    #[inline]
    pub unsafe fn value_equals(a: i32, b: i32) -> bool { a == b }

    #[inline]
    pub unsafe fn insert_into_non_full_leaf_leaf_node(
        leaf: *mut LeafNode_2<i32, i32, MAX_KEYS>,
        pos: usize,
        k: *const i32,
    ) -> *mut pair<i32, i32> {
        // DCHECK_LT(leaf->num_keys, MAX_KEYS);
        let entries = LeafNode_2::entries_mut(leaf);
        let count = (*leaf).base.num_keys as usize;
        if pos < count {
            rt::new_at(entries.add(count), *entries.add(count - 1));
            let mut i = count - 1;
            while i > pos {
                pair::assign_move(entries.add(i), entries.add(i - 1));
                i -= 1;
            }
        }
        let res = rt::new_at(
            entries.add(pos),
            pair::<i32, i32>::with_pc_tuple_2(
                PIECEWISE_CONSTRUCT,
                forward_as_tuple_with_arg::<_, tuple_1<*const i32>>(k),
                forward_as_tuple(),
            ),
        );
        (*leaf).base.num_keys = (count + 1) as u16;
        res
    }

    #[inline]
    pub unsafe fn insert_into_non_full_leaf_2<Args0: Copy, T: Copy>(
        leaf: *mut LeafNode_2<i32, i32, MAX_KEYS>,
        pos: usize,
        k: *const i32,
        args: Args0,
    ) -> *mut pair<i32, i32>
    where
        pair<i32, i32>: NewPiecewiseConstructTI32<tuple_1<*const i32>, T, *const i32, Args0>,
        T: NewWithFn<Args0>,
    {
        // DCHECK_LT(leaf->num_keys, MAX_KEYS);
        let entries = LeafNode_2::entries_mut(leaf);
        let count = (*leaf).base.num_keys as usize;
        if pos < count {
            rt::new_at(entries.add(count), *entries.add(count - 1));
            let mut i = count - 1;
            while i > pos {
                pair::assign_move(entries.add(i), entries.add(i - 1));
                i -= 1;
            }
        }
        let res = rt::new_at(
            entries.add(pos),
            pair::<i32, i32>::with_pc::<*const i32, Args0, tuple_1<*const i32>, T>(
                PIECEWISE_CONSTRUCT,
                forward_as_tuple_with_arg::<*const i32, tuple_1<*const i32>>(k),
                forward_as_tuple_with_arg::<_, T>(args),
            ),
        );
        (*leaf).base.num_keys = (count + 1) as u16;
        res
    }

    #[inline]
    pub unsafe fn insert_into_non_full_leaf_i32(
        leaf: *mut LeafNode_2<i32, i32, MAX_KEYS>,
        pos: usize,
        k: *const i32,
        args: *mut i32,
    ) -> *mut pair<i32, i32> {
        // DCHECK_LT(leaf->num_keys, MAX_KEYS);
        let entries = LeafNode_2::entries_mut(leaf);
        let count = (*leaf).base.num_keys as usize;
        if pos < count {
            rt::new_at(entries.add(count), *entries.add(count - 1));
            let mut i = count - 1;
            while i > pos {
                pair::assign_move(entries.add(i), entries.add(i - 1));
                i -= 1;
            }
        }
        let res = rt::new_at(
            entries.add(pos),
            pair::<i32, i32>::with_pc::<*const i32, *mut i32, _, _>(
                PIECEWISE_CONSTRUCT,
                forward_as_tuple_with_arg::<_, tuple_1<*const i32>>(k),
                forward_as_tuple_2::<i32, _, tuple_1_2<*mut i32>>(args),
            ),
        );
        (*leaf).base.num_keys = (count + 1) as u16;
        res
    }

    #[inline]
    pub unsafe fn insert_impl<Args0: Copy, T: Copy, const M: u16, const K: usize, const L: usize, const N2: usize>(
        this: *mut Self,
        k: *const i32,
        args: T,
    ) -> pair<*mut pair<i32, i32>, bool>
    where
        Self: InsertIntoNonFullLeafWithArgs<MAX_KEYS, T, Args0>,
    {
        if (*this).root.is_null() {
            let mut leaf = Self::alloc_leaf(this);
            let res = <Self as InsertIntoNonFullLeafWithArgs<MAX_KEYS, T, Args0>>::insert_into_non_full_leaf(
                leaf, 0, k, args,
            );
            (*this).root = leaf as *mut TreeNodeBase<i32, i32, MAX_KEYS>;
            (*this).size = 1;
            return pair::with_u1(res, true);
        }
        rt::local!(path, [PathEntry<i32, i32, MAX_KEYS, N>; MAX_DEPTH]);
        let mut depth: usize = 0;
        let mut curr = (*this).root;
        while !(*curr).is_leaf {
            let internal = curr as *mut InternalNode<i32, i32, MAX_KEYS, N>;
            let idx = Self::find_child_index(internal, k);
            // DCHECK_LT(depth, MAX_DEPTH);
            *(path as *mut PathEntry<i32, i32, MAX_KEYS, N>).add(depth) =
                PathEntry::<i32, i32, MAX_KEYS, N> { parent: internal, child_idx: idx as u16, _of: PhantomData };
            depth = depth.wrapping_add(1);
            curr = *(&raw mut (*internal).children as *mut *mut TreeNodeBase<i32, i32, MAX_KEYS>).add(idx);
        }
        let mut leaf = curr as *mut LeafNode_2<i32, i32, MAX_KEYS>;
        let pos = Self::lower_bound(leaf, k);
        leaf = Self::unshare_path_to_leaf(this, path as *mut PathEntry<i32, i32, MAX_KEYS, N>, depth, leaf);
        if pos < (*leaf).base.num_keys as usize && *LeafNode_2::key(leaf, pos) == *k {
            return pair::with_u1(LeafNode_2::entries_mut(leaf).add(pos), false);
        }
        (*this).size = (*this).size.wrapping_add(1);
        if (*leaf).base.num_keys < M {
            return pair::with_u1(
                <Self as InsertIntoNonFullLeafWithArgs<MAX_KEYS, T, Args0>>::insert_into_non_full_leaf(
                    leaf, pos, k, args,
                ),
                true,
            );
        }
        // Split full leaf into `leaf` (left) and `right`.
        let right = Self::alloc_leaf(this);
        let left_entries = LeafNode_2::entries_mut(leaf);
        let right_entries = LeafNode_2::entries_mut(right);
        let inserted_ptr: *mut pair<i32, i32> = if pos <= K {
            for i in 0..K {
                rt::new_at(right_entries.add(i), *left_entries.add(K.wrapping_add(i)));
            }
            (*right).base.num_keys = K as u16;
            (*leaf).base.num_keys = K as u16;
            <Self as InsertIntoNonFullLeafWithArgs<MAX_KEYS, T, Args0>>::insert_into_non_full_leaf(leaf, pos, k, args)
        } else {
            let split = K + 1;
            let right_initial: usize = MAX_KEYS - (K + 1);
            for i in 0..right_initial {
                rt::new_at(right_entries.add(i), *left_entries.add(split.wrapping_add(i)));
            }
            (*leaf).base.num_keys = split as u16;
            (*right).base.num_keys = right_initial as u16;
            <Self as InsertIntoNonFullLeafWithArgs<MAX_KEYS, T, Args0>>::insert_into_non_full_leaf(
                right,
                pos.wrapping_sub(split),
                k,
                args,
            )
        };
        let mut up_key = *LeafNode_2::key(right, 0);
        let mut up_child = right as *mut TreeNodeBase<i32, i32, MAX_KEYS>;
        let mut d = (depth as i32).wrapping_sub(1);
        while d >= 0 {
            {
                let parent = (*(path as *mut PathEntry<i32, i32, MAX_KEYS, N>).offset(d as isize)).parent;
                let idx = (*(path as *mut PathEntry<i32, i32, MAX_KEYS, N>).offset(d as isize)).child_idx as usize;
                let p_count = (*parent).base.num_keys as usize;
                if p_count < MAX_KEYS {
                    let p_keys = InternalNode::keys_mut(parent);
                    let mut i = p_count;
                    while i > idx {
                        Self::set_key(parent, i, *p_keys.add(i - 1));
                        *(&raw mut (*parent).children as *mut *mut TreeNodeBase<i32, i32, MAX_KEYS>)
                            .add(i.wrapping_add(1)) =
                            *(&raw mut (*parent).children as *mut *mut TreeNodeBase<i32, i32, MAX_KEYS>).add(i);
                        i -= 1;
                    }
                    Self::set_key(parent, idx, up_key);
                    *(&raw mut (*parent).children as *mut *mut TreeNodeBase<i32, i32, MAX_KEYS>).add(idx + 1) =
                        up_child;
                    (*parent).base.num_keys = (p_count + 1) as u16;
                    return pair::with_u1(inserted_ptr, true);
                }
                // Split full InternalNode `parent`.
                rt::local!(tmp_keys_buf, rt::Align4<[i8; L]>);
                let tmp_keys = launder(&raw mut (*tmp_keys_buf).0 as *mut i32);
                rt::local!(tmp_children, [*mut TreeNodeBase<i32, i32, MAX_KEYS>; N2]);
                let p_keys = InternalNode::keys_mut(parent) as *const i32;
                for i in 0..idx {
                    rt::new_at(tmp_keys.add(i), *p_keys.add(i));
                    *(tmp_children as *mut *mut TreeNodeBase<i32, i32, MAX_KEYS>).add(i) =
                        *(&raw mut (*parent).children as *mut *mut TreeNodeBase<i32, i32, MAX_KEYS>).add(i);
                }
                *(tmp_children as *mut *mut TreeNodeBase<i32, i32, MAX_KEYS>).add(idx) =
                    *(&raw mut (*parent).children as *mut *mut TreeNodeBase<i32, i32, MAX_KEYS>).add(idx);
                rt::new_at(tmp_keys.add(idx), up_key);
                *(tmp_children as *mut *mut TreeNodeBase<i32, i32, MAX_KEYS>).add(idx + 1) = up_child;
                for i in idx..MAX_KEYS {
                    rt::new_at(tmp_keys.add(i + 1), *p_keys.add(i));
                    *(tmp_children as *mut *mut TreeNodeBase<i32, i32, MAX_KEYS>).add(i.wrapping_add(2)) =
                        *(&raw mut (*parent).children as *mut *mut TreeNodeBase<i32, i32, MAX_KEYS>).add(i + 1);
                }
                (*parent).base.num_keys = K as u16;
                for i in 0..K {
                    Self::set_key(parent, i, *tmp_keys.add(i));
                    *(&raw mut (*parent).children as *mut *mut TreeNodeBase<i32, i32, MAX_KEYS>).add(i) =
                        *(tmp_children as *mut *mut TreeNodeBase<i32, i32, MAX_KEYS>).add(i);
                }
                (*parent).children[K] = (*tmp_children)[K];
                let right_internal = Self::alloc_internal(this);
                (*right_internal).base.num_keys = K as u16;
                for i in 0..K {
                    Self::set_key(right_internal, i, *tmp_keys.add((K + 1).wrapping_add(i)));
                    *(&raw mut (*right_internal).children as *mut *mut TreeNodeBase<i32, i32, MAX_KEYS>).add(i) =
                        *(tmp_children as *mut *mut TreeNodeBase<i32, i32, MAX_KEYS>).add((K + 1).wrapping_add(i));
                }
                (*right_internal).children[K] = (*tmp_children)[MAX_KEYS + 1];
                up_key = *tmp_keys.add(K);
                up_child = right_internal as *mut TreeNodeBase<i32, i32, MAX_KEYS>;
            }
            d -= 1;
        }
        check_lt!(depth.wrapping_add(1));
        let new_root = Self::alloc_internal(this);
        (*new_root).base.num_keys = 1;
        Self::set_key(new_root, 0, up_key);
        (*new_root).children[0] = (*this).root;
        (*new_root).children[1] = up_child;
        (*this).root = new_root as *mut TreeNodeBase<i32, i32, MAX_KEYS>;
        pair::with_u1(inserted_ptr, true)
    }

    #[inline]
    pub unsafe fn mutate_values_rec(
        this: *mut Self,
        curr: *mut TreeNodeBase<i32, i32, MAX_KEYS>,
        path: *mut PathEntry<i32, i32, MAX_KEYS, N>,
        depth: usize,
        mut path_unshared: bool,
        fn_: impl Fn(i32, *mut i32) + Copy,
    ) {
        if (*curr).is_leaf {
            let mut leaf = curr as *mut LeafNode_2<i32, i32, MAX_KEYS>;
            let mut unshared = path_unshared && (*leaf).base.ref_count == 1;
            let mut i: usize = 0;
            let n = (*leaf).base.num_keys as usize;
            while i < n {
                'next: {
                    if !unshared {
                        let mut temp_val = *LeafNode_2::value(leaf, i);
                        fn_(*LeafNode_2::key(leaf, i), &raw mut temp_val);
                        if Self::value_equals(temp_val, *LeafNode_2::value(leaf, i)) {
                            break 'next;
                        }
                        leaf = Self::unshare_path_to_leaf(this, path, depth, leaf);
                        unshared = true;
                        *LeafNode_2::value(leaf, i) = temp_val;
                        break 'next;
                    }
                    fn_(*LeafNode_2::key(leaf, i), LeafNode_2::value(leaf, i));
                }
                i += 1;
            }
            return;
        }
        // DCHECK_LT(depth, MAX_DEPTH);
        let mut internal = curr as *mut InternalNode<i32, i32, MAX_KEYS, N>;
        let count = (*internal).base.num_keys as usize;
        let mut i: usize = 0;
        while i <= count {
            *path.add(depth) =
                PathEntry::<i32, i32, MAX_KEYS, N> { parent: internal, child_idx: i as u16, _of: PhantomData };
            Self::mutate_values_rec(
                this,
                *(&raw mut (*internal).children as *mut *mut TreeNodeBase<i32, i32, MAX_KEYS>).add(i),
                path,
                depth.wrapping_add(1),
                path_unshared && (*internal).base.ref_count == 1,
                fn_,
            );
            // Reload `internal` in case a descendant unshared the path; if so, the
            // path down to `internal` is now exclusively owned (`ref_count == 1`).
            if (*path.add(depth)).parent != internal {
                internal = (*path.add(depth)).parent;
                path_unshared = true;
            }
            i += 1;
        }
    }
}

impl<Key: Copy, Value: Copy> KnaMap<Key, Value, 8, 9> {
    #[inline]
    pub unsafe fn assign(this: *mut Self, other: *const Self) -> *mut Self
    where
        Self: Release<Key, Value, 8>,
    {
        if this as *const Self != other {
            // DCHECK_EQ(pool->zone, other.pool->zone);
            Self::add_ref((*other).root);
            <Self as Release<Key, Value, 8>>::release(this, (*this).root);
            (*this).root = (*other).root;
            (*this).pool = (*other).pool;
            (*this).size = (*other).size;
        }
        this
    }

    #[inline]
    pub unsafe fn assign_move(this: *mut Self, other: *mut Self) -> *mut Self {
        if this != other {
            // DCHECK_EQ(pool->zone, other.pool->zone);
            Self::release(this, (*this).root);
            (*this).root = (*other).root;
            (*this).pool = (*other).pool;
            (*this).size = (*other).size;
            (*other).root = ptr::null_mut();
            (*other).size = 0;
        }
        this
    }

    #[inline]
    pub unsafe fn empty(this: *const Self) -> bool { (*this).size == 0 }

    #[inline]
    pub unsafe fn emplace_value<Args0: Copy, T: Copy, U: Copy>(
        this: *mut Self,
        k: *const Key,
        args: *mut T,
    ) -> pair<KnaMapIterator<Key, Value>, bool>
    where
        Self: InsertImplValueNodeWithArgs<Key, *mut T, Value, Args0, U>,
    {
        let pair { first: ptr, second: inserted } =
            <Self as InsertImplValueNodeWithArgs<Key, *mut T, Value, Args0, U>>::insert_impl(this, k, args);
        pair::with_u1(<KnaMapIterator<Key, Value>>::new(ptr), inserted)
    }

    #[inline]
    pub unsafe fn emplace(this: *mut Self, entry: *const pair<Key, Value>) -> pair<KnaMapIterator<Key, Value>, bool>
    where
        Self: InsertImplValueNodeWithArgs<Key, *const Value, Value, *const Value, ()>,
    {
        let pair { first: ptr, second: inserted } =
            <Self as InsertImplValueNodeWithArgs<Key, *const Value, Value, *const Value, ()>>::insert_impl(
                this,
                &raw const (*entry).first,
                &raw const (*entry).second,
            );
        pair::with_u1(<KnaMapIterator<Key, Value>>::new(ptr), inserted)
    }

    #[inline]
    pub unsafe fn mutate_values_2<T: Copy>(this: *mut Self, fn_: *mut T)
    where
        Self: MutateValuesRecRemapPropertyAndContextNodesClosure<Key, Value, T>,
    {
        if (*this).root.is_null() {
            return;
        }
        rt::local!(path, [PathEntry<Key, Value, 8, 9>; MAX_DEPTH]);
        <Self as MutateValuesRecRemapPropertyAndContextNodesClosure<Key, Value, T>>::mutate_values_rec(
            this,
            (*this).root,
            path as *mut PathEntry<Key, Value, 8, 9>,
            0,
            /* path_unshared= */ true,
            fn_,
        );
    }

    #[inline]
    pub unsafe fn mutate_values<T: Copy>(this: *mut Self, fn_: impl Fn(T, *mut Value) + Copy)
    where
        Self: MutateValuesRec<Key, Value, T>,
    {
        if (*this).root.is_null() {
            return;
        }
        rt::local!(path, [PathEntry<Key, Value, 8, 9>; MAX_DEPTH]);
        <Self as MutateValuesRec<Key, Value, T>>::mutate_values_rec(
            this,
            (*this).root,
            path as *mut PathEntry<Key, Value, 8, 9>,
            0,
            /* path_unshared= */ true,
            fn_,
        );
    }

    #[inline]
    pub unsafe fn erase_if<Pred: Copy>(this: *mut Self, pred: *mut Pred) -> usize
    where
        SmallVector<*mut TreeNodeBase<Key, Value>, 64>: rt::Destroy,
        SmallVector<*mut LeafNode<Key, Value>, 64>: rt::Destroy,
        KnaMapEraseIfClosure<Key, Value, 8, Pred>: CallWithLeaf_2<Key, Value> + CallWithLeaf_2<Key, Value>,
        Self: AppendOrCoalesceLeaf<Key, Value>,
    {
        if (*this).root.is_null() {
            return 0;
        }
        let process_leaf = KnaMapEraseIfClosure::<Key, Value, 8, Pred> { pred, _of: PhantomData };
        if (*(*this).root).is_leaf {
            let mut leaf = (*this).root as *mut LeafNode<Key, Value>;
            let old_count = (*leaf).base.num_keys as usize;
            let write_idx = <KnaMapEraseIfClosure<Key, Value, 8, Pred> as CallWithLeaf_2<Key, Value>>::call(
                &raw const process_leaf,
                &raw mut leaf,
                (*leaf).base.ref_count == 1,
                move |l: *mut *mut LeafNode<Key, Value>| {
                    *l = Self::unshare_leaf(this, *l);
                    (*this).root = *l as *mut TreeNodeBase<Key, Value>;
                },
            );
            let erased = old_count.wrapping_sub(write_idx);
            if erased == 0 {
                return 0;
            }
            if write_idx == 0 {
                Self::release(this, (*this).root);
                (*this).root = ptr::null_mut();
                (*this).size = 0;
                return erased;
            }
            (*leaf).base.num_keys = write_idx as u16;
            (*this).size = (*this).size.wrapping_sub(erased as u32);
            return erased;
        }
        rt::object!(
            SmallVector<*mut LeafNode<Key, Value>, 64>,
            old_leaves = <SmallVector<*mut LeafNode<Key, Value>, 64>>::construct::<{ INLINE_SIZE_64 }>()
        );
        Self::collect_leaves((*this).root, old_leaves);
        rt::object!(
            SmallVector<*mut LeafNode<Key, Value>, 64>,
            out_leaves = <SmallVector<*mut LeafNode<Key, Value>, 64>>::construct::<{ INLINE_SIZE_64 }>()
        );
        let mut tree_detached = false;
        let mut leaf_idx: usize = 0;
        // Transfers ownership of all leaves from the internal tree to `old_leaves`
        // on the first mutation/erasure: increments each leaf's ref_count before
        // releasing `root` (which drops the internal nodes' references), so leaves
        // exclusively owned by `*this` end up with `ref_count == 1`.
        let ensure_detached = {
            let tree_detached = &raw mut tree_detached;
            let leaf_idx = &raw const leaf_idx;
            move || {
                if *tree_detached {
                    return;
                }
                *tree_detached = true;
                for l in rt::values(SmallVector::begin_mut(old_leaves), SmallVector::end_mut(old_leaves)) {
                    Self::add_ref(l as *mut TreeNodeBase<Key, Value>);
                }
                Self::release(this, (*this).root);
                (*this).root = ptr::null_mut();
                SmallVector::reserve(out_leaves, SmallVector::size(old_leaves));
                let mut j: usize = 0;
                while j < *leaf_idx {
                    SmallVector::push_back(out_leaves, *SmallVector::index_mut(old_leaves, j));
                    j += 1;
                }
            }
        };
        let old_total_size = (*this).size as usize;
        let mut new_total_size: usize = 0;
        while leaf_idx < SmallVector::size(old_leaves) {
            'next: {
                let mut leaf = *SmallVector::index_mut(old_leaves, leaf_idx);
                let old_count = (*leaf).base.num_keys as usize;
                let write_idx = <KnaMapEraseIfClosure<Key, Value, 8, Pred> as CallWithLeaf_2<Key, Value>>::call(
                    &raw const process_leaf,
                    &raw mut leaf,
                    tree_detached && (*leaf).base.ref_count == 1,
                    move |l: *mut *mut LeafNode<Key, Value>| {
                        ensure_detached();
                        if (**l).base.ref_count > 1 {
                            *l = Self::unshare_leaf(this, *l);
                        }
                    },
                );
                if write_idx == 0 {
                    ensure_detached();
                    Self::release(this, leaf as *mut TreeNodeBase<Key, Value>);
                    break 'next;
                }
                if write_idx < old_count {
                    (*leaf).base.num_keys = write_idx as u16;
                }
                new_total_size = new_total_size.wrapping_add(write_idx);
                if tree_detached {
                    <Self as AppendOrCoalesceLeaf<Key, Value>>::append_or_coalesce_leaf(this, out_leaves, leaf);
                }
            }
            leaf_idx = leaf_idx.wrapping_add(1);
        }
        if !tree_detached {
            return 0;
        }
        Self::build_tree_from_leaves::<{ MAX_CHILDREN }, { MIN_KEYS }>(this, out_leaves, new_total_size);
        old_total_size.wrapping_sub(new_total_size)
    }

    #[inline]
    pub unsafe fn can_skip_shared_range<const NEVER_KEEP_LHS_ONLY: bool, Iter: Copy, T: Copy>(
        first: Iter,
        last: Iter,
        merge: T,
    ) -> bool {
        NEVER_KEEP_LHS_ONLY
    }

    #[inline]
    pub unsafe fn release(this: *mut Self, node: *mut TreeNodeBase<Key, Value>) {
        if node.is_null() {
            return;
        }
        // DCHECK_GT(node->ref_count, 0u);
        (*node).ref_count = (*node).ref_count.wrapping_sub(1);
        if (*node).ref_count > 0 {
            return;
        }
        if (*node).is_leaf {
            let leaf = node as *mut LeafNode<Key, Value>;
            *(*leaf).next_free() = (*(*this).pool).free_leaves;
            (*(*this).pool).free_leaves = leaf;
        } else {
            let internal = node as *mut InternalNode<Key, Value, 8, 9>;
            let mut i: usize = 0;
            let n = (*internal).base.num_keys as usize;
            while i <= n {
                Self::release(this, *(&raw mut (*internal).children as *mut *mut TreeNodeBase<Key, Value>).add(i));
                i += 1;
            }
            *(*internal).next_free() = (*(*this).pool).free_internals;
            (*(*this).pool).free_internals = internal;
        }
    }

    #[inline]
    pub unsafe fn unshare_leaf(this: *mut Self, old_leaf: *mut LeafNode<Key, Value>) -> *mut LeafNode<Key, Value> {
        // DCHECK_GT(old_leaf->ref_count, 1u);
        let new_leaf = Self::alloc_leaf(this);
        let count = (*old_leaf).base.num_keys as usize;
        (*new_leaf).base.num_keys = count as u16;
        let src = LeafNode::entries_mut(old_leaf) as *const pair<Key, Value>;
        let dst = LeafNode::entries_mut(new_leaf);
        for i in 0..count {
            rt::new_at(dst.add(i), *src.add(i));
        }
        (*old_leaf).base.ref_count = (*old_leaf).base.ref_count.wrapping_sub(1);
        new_leaf
    }

    #[inline]
    pub unsafe fn insert_into_non_full_leaf<Args0: Copy, T: Copy>(
        leaf: *mut LeafNode<Key, Value>,
        pos: usize,
        k: *const Key,
        args: Args0,
    ) -> *mut pair<Key, Value>
    where
        pair<Key, Value>: NewPiecewiseConstructTI32<tuple_1<*const Key>, T, *const Key, Args0>,
        T: NewWithFn<Args0>,
    {
        // DCHECK_LT(leaf->num_keys, MAX_KEYS);
        let entries = LeafNode::entries_mut(leaf);
        let count = (*leaf).base.num_keys as usize;
        if pos < count {
            rt::new_at(entries.add(count), *entries.add(count - 1));
            let mut i = count - 1;
            while i > pos {
                pair::assign_move(entries.add(i), entries.add(i - 1));
                i -= 1;
            }
        }
        let res = rt::new_at(
            entries.add(pos),
            pair::<Key, Value>::with_pc::<*const Key, Args0, tuple_1<*const Key>, T>(
                PIECEWISE_CONSTRUCT,
                forward_as_tuple_with_arg::<*const Key, tuple_1<*const Key>>(k),
                forward_as_tuple_with_arg::<_, T>(args),
            ),
        );
        (*leaf).base.num_keys = (count + 1) as u16;
        res
    }

    #[inline]
    pub unsafe fn append_or_coalesce_leaf(
        this: *mut Self,
        out_leaves: *mut SmallVector<*mut LeafNode<Key, Value>, 64>,
        mut leaf: *mut LeafNode<Key, Value>,
    ) {
        if SmallVector::empty(out_leaves) {
            SmallVector::push_back(out_leaves, leaf);
            return;
        }
        let mut prev = *SmallVector::back_mut(out_leaves);
        if (*prev).base.num_keys as usize >= MIN_KEYS && (*leaf).base.num_keys as usize >= MIN_KEYS {
            SmallVector::push_back(out_leaves, leaf);
            return;
        }
        if (*prev).base.ref_count > 1 {
            prev = Self::unshare_leaf(this, prev);
            *SmallVector::back_mut(out_leaves) = prev;
        }
        let prev_count = (*prev).base.num_keys as usize;
        let leaf_count = (*leaf).base.num_keys as usize;
        let total = prev_count + leaf_count;
        let prev_entries = LeafNode::entries_mut(prev);
        if total <= 8 {
            if (*leaf).base.ref_count == 1 {
                let leaf_entries = LeafNode::entries_mut(leaf);
                for i in 0..leaf_count {
                    rt::new_at(prev_entries.add(prev_count + i), *leaf_entries.add(i));
                }
            } else {
                let leaf_entries = LeafNode::entries_mut(leaf) as *const pair<Key, Value>;
                for i in 0..leaf_count {
                    rt::new_at(prev_entries.add(prev_count + i), *leaf_entries.add(i));
                }
            }
            (*prev).base.num_keys = total as u16;
            Self::release(this, leaf as *mut TreeNodeBase<Key, Value>);
            return;
        }
        if (*leaf).base.ref_count > 1 {
            leaf = Self::unshare_leaf(this, leaf);
        }
        let leaf_entries = LeafNode::entries_mut(leaf);
        let target_prev = total / 2;
        if prev_count < target_prev {
            let move_count = target_prev.wrapping_sub(prev_count);
            for i in 0..move_count {
                rt::new_at(prev_entries.add(prev_count.wrapping_add(i)), *leaf_entries.add(i));
            }
            for i in 0..leaf_count.wrapping_sub(move_count) {
                pair::assign_move(leaf_entries.add(i), leaf_entries.add(move_count.wrapping_add(i)));
            }
            (*prev).base.num_keys = target_prev as u16;
            (*leaf).base.num_keys = leaf_count.wrapping_sub(move_count) as u16;
        } else if prev_count > target_prev {
            let move_count = prev_count.wrapping_sub(target_prev);
            let mut i = leaf_count.wrapping_add(move_count);
            while i > move_count {
                let dst_idx = i - 1;
                let src_idx = dst_idx.wrapping_sub(move_count);
                if dst_idx >= leaf_count {
                    rt::new_at(leaf_entries.add(dst_idx), *leaf_entries.add(src_idx));
                } else {
                    pair::assign_move(leaf_entries.add(dst_idx), leaf_entries.add(src_idx));
                }
                i -= 1;
            }
            for i in 0..move_count {
                if i >= leaf_count {
                    rt::new_at(leaf_entries.add(i), *prev_entries.add(target_prev.wrapping_add(i)));
                } else {
                    pair::assign_move(leaf_entries.add(i), prev_entries.add(target_prev + i));
                }
            }
            (*prev).base.num_keys = target_prev as u16;
            (*leaf).base.num_keys = leaf_count.wrapping_add(move_count) as u16;
        }
        SmallVector::push_back(out_leaves, leaf);
    }
}

impl KnaMapValueNode {
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { (*this).size as usize }

    #[inline]
    pub unsafe fn destructively_merge_with(
        this: *mut Self,
        rhs: *const Self,
        merge: *mut DefaultMergeFunc,
        keep_lhs_only: *mut NeverKeepLhsOnly,
    ) {
        // DCHECK_NE(this, &rhs);
        // DCHECK_EQ(pool->zone, rhs.pool->zone);
        if (*this).root.is_null() {
            return;
        }
        if (*rhs).root.is_null() {
            Self::clear(this);
            return;
        }
        if Self::is_shared_with(this, rhs)
            && Self::can_skip_shared_range::<true, _, _>(Self::begin(this), Self::end(this), *merge)
        {
            return;
        }
        let mut rhs_it = Self::begin(rhs);
        let mut rhs_end = Self::end(rhs);
        let mut eval_entry =
            KnaMapDestructivelyMergeWithClosureValueNodeDefaultMergeFuncPair { merge, _of: PhantomData };
        let process_leaf = KnaMapDestructivelyMergeWithClosureValueNodeDefaultMergeFuncPair_2 {
            rhs_it: &raw mut rhs_it,
            rhs_end: &raw mut rhs_end,
            eval_entry: &raw mut eval_entry,
            keep_lhs_only,
            _of: PhantomData,
        };
        if (*(*this).root).is_leaf {
            let mut leaf = (*this).root as *mut LeafNode<pair<*mut ValueNode, *mut ValueNode>, *mut ValueNode>;
            let old_count = (*leaf).base.num_keys as usize;
            let write_idx = KnaMapDestructivelyMergeWithClosureValueNodeDefaultMergeFuncPair_2::call(
                &raw const process_leaf,
                &raw mut leaf,
                (*leaf).base.ref_count == 1,
                move |l: *mut *mut LeafNode<pair<*mut ValueNode, *mut ValueNode>, *mut ValueNode>| {
                    *l = Self::unshare_leaf(this, *l);
                    (*this).root = *l as *mut TreeNodeBase<pair<*mut ValueNode, *mut ValueNode>, *mut ValueNode>;
                },
            );
            if write_idx == old_count {
                return;
            }
            if write_idx == 0 {
                Self::release(this, (*this).root);
                (*this).root = ptr::null_mut();
                (*this).size = 0;
                return;
            }
            (*leaf).base.num_keys = write_idx as u16;
            (*this).size = write_idx as u32;
            return;
        }
        rt::object!(SmallVectorLeafNode_3, old_leaves = SmallVectorLeafNode_3::construct::<{ INLINE_SIZE_64 }>());
        Self::collect_leaves((*this).root, old_leaves);
        rt::object!(SmallVectorLeafNode_3, out_leaves = SmallVectorLeafNode_3::construct::<{ INLINE_SIZE_64 }>());
        let mut tree_detached = false;
        let mut leaf_idx: usize = 0;
        let ensure_detached = {
            let tree_detached = &raw mut tree_detached;
            let leaf_idx = &raw const leaf_idx;
            move || {
                if *tree_detached {
                    return;
                }
                *tree_detached = true;
                for l in
                    rt::values(SmallVectorLeafNode_3::begin_mut(old_leaves), SmallVectorLeafNode_3::end_mut(old_leaves))
                {
                    Self::add_ref(l as *mut TreeNodeBase<pair<*mut ValueNode, *mut ValueNode>, *mut ValueNode>);
                }
                Self::release(this, (*this).root);
                (*this).root = ptr::null_mut();
                SmallVectorLeafNode_3::reserve(out_leaves, SmallVectorLeafNode_3::size(old_leaves));
                let mut j: usize = 0;
                while j < *leaf_idx {
                    SmallVectorLeafNode_3::push_back(out_leaves, *SmallVectorLeafNode_3::index_mut(old_leaves, j));
                    j += 1;
                }
            }
        };
        let mut new_total_size: usize = 0;
        while leaf_idx < SmallVectorLeafNode_3::size(old_leaves) {
            'next: {
                let mut leaf = *SmallVectorLeafNode_3::index_mut(old_leaves, leaf_idx);
                let old_count = (*leaf).base.num_keys as usize;
                let first_k = LeafNode::key(leaf, 0);
                while KnaMapConstIteratorValueNodePair::ne(&raw const rhs_it, &raw const rhs_end)
                    && lt_strong_ordering_2(
                        cmp((*KnaMapConstIteratorValueNodePair::arrow(&raw const rhs_it)).first, *first_k),
                        CmpUnspecifiedParam { _empty: 0 },
                    )
                {
                    KnaMapConstIteratorValueNodePair::inc(&raw mut rhs_it);
                }
                if KnaMapConstIteratorValueNodePair::ne(&raw const rhs_it, &raw const rhs_end)
                    && KnaMapConstIteratorValueNodePair::current_leaf(&raw const rhs_it)
                        == leaf as *const LeafNode<pair<*mut ValueNode, *mut ValueNode>, *mut ValueNode>
                    && Self::can_skip_shared_range::<true, _, _>(
                        LeafNode::entries_mut(leaf),
                        LeafNode::entries_mut(leaf).add(old_count),
                        *merge,
                    )
                {
                    // DCHECK_EQ(rhs_it.current_index(), 0);
                    KnaMapConstIteratorValueNodePair::skip_current_leaf(&raw mut rhs_it);
                    new_total_size = new_total_size.wrapping_add(old_count);
                    if tree_detached {
                        Self::append_or_coalesce_leaf_2(this, out_leaves, leaf);
                    }
                    break 'next;
                }
                let write_idx = KnaMapDestructivelyMergeWithClosureValueNodeDefaultMergeFuncPair_2::call(
                    &raw const process_leaf,
                    &raw mut leaf,
                    tree_detached && (*leaf).base.ref_count == 1,
                    move |l: *mut *mut LeafNode<pair<*mut ValueNode, *mut ValueNode>, *mut ValueNode>| {
                        ensure_detached();
                        if (**l).base.ref_count > 1 {
                            *l = Self::unshare_leaf(this, *l);
                        }
                    },
                );
                if write_idx == 0 {
                    ensure_detached();
                    Self::release(
                        this,
                        leaf as *mut TreeNodeBase<pair<*mut ValueNode, *mut ValueNode>, *mut ValueNode>,
                    );
                    break 'next;
                }
                if write_idx < old_count {
                    (*leaf).base.num_keys = write_idx as u16;
                }
                new_total_size = new_total_size.wrapping_add(write_idx);
                if tree_detached {
                    Self::append_or_coalesce_leaf_2(this, out_leaves, leaf);
                }
            }
            leaf_idx = leaf_idx.wrapping_add(1);
        }
        if !tree_detached {
            return;
        }
        Self::build_tree_from_leaves::<{ MAX_CHILDREN }, { MIN_KEYS }>(this, out_leaves, new_total_size);
    }

    #[inline]
    pub unsafe fn find_child_index(
        node: *const InternalNodeValueNode,
        k: *const pair<*mut ValueNode, *mut ValueNode>,
    ) -> usize {
        let mut i: usize = 0;
        let count = (*node).base.num_keys as usize;
        let keys = InternalNodeValueNode::keys(node);
        while i < count && !lt_strong_ordering_2(cmp(*k, *keys.add(i)), CmpUnspecifiedParam { _empty: 0 }) {
            i += 1;
        }
        i
    }

    #[inline]
    pub unsafe fn lower_bound(
        leaf: *const LeafNode<pair<*mut ValueNode, *mut ValueNode>, *mut ValueNode>,
        k: *const pair<*mut ValueNode, *mut ValueNode>,
    ) -> usize {
        let mut i: usize = 0;
        let count = (*leaf).base.num_keys as usize;
        let entries = LeafNode::entries(leaf);
        while i < count && lt_strong_ordering_2(cmp((*entries.add(i)).first, *k), CmpUnspecifiedParam { _empty: 0 }) {
            i += 1;
        }
        i
    }

    #[inline]
    pub unsafe fn find_const_iterator(
        this: *const Self,
        k: *const pair<*mut ValueNode, *mut ValueNode>,
    ) -> KnaMapConstIteratorValueNodePair {
        if (*this).root.is_null() {
            return {
                rt::local!(v = KnaMapConstIteratorValueNodePair::construct());
                *v
            };
        }
        let mut curr = (*this).root as *const TreeNodeBase<pair<*mut ValueNode, *mut ValueNode>, *mut ValueNode>;
        while !(*curr).is_leaf {
            let internal = curr as *const InternalNodeValueNode;
            curr = *(&raw const (*internal).children
                as *const *mut TreeNodeBase<pair<*mut ValueNode, *mut ValueNode>, *mut ValueNode>)
                .add(Self::find_child_index(internal, k));
        }
        let leaf = curr as *const LeafNode<pair<*mut ValueNode, *mut ValueNode>, *mut ValueNode>;
        let pos = Self::lower_bound(leaf, k);
        if pos < (*leaf).base.num_keys as usize && eq_value_node(*LeafNode::key(leaf, pos), *k) {
            return {
                rt::local!(v = KnaMapConstIteratorValueNodePair::construct_with_leaf(leaf, pos as u16));
                *v
            };
        }
        {
            rt::local!(v = KnaMapConstIteratorValueNodePair::construct());
            *v
        }
    }

    #[inline]
    pub unsafe fn find_mutable_entry(
        this: *mut Self,
        k: *const pair<*mut ValueNode, *mut ValueNode>,
    ) -> *mut pair<pair<*mut ValueNode, *mut ValueNode>, *mut ValueNode> {
        if (*this).root.is_null() {
            return ptr::null_mut();
        }
        rt::local!(path, [PathEntryValueNode; MAX_DEPTH]);
        let mut depth: usize = 0;
        let mut curr = (*this).root;
        while !(*curr).is_leaf {
            let internal = curr as *mut InternalNodeValueNode;
            let idx = Self::find_child_index(internal, k);
            // DCHECK_LT(depth, MAX_DEPTH);
            *(path as *mut PathEntryValueNode).add(depth) =
                PathEntryValueNode { parent: internal, child_idx: idx as u16, _of: PhantomData };
            depth = depth.wrapping_add(1);
            curr = *(&raw mut (*internal).children
                as *mut *mut TreeNodeBase<pair<*mut ValueNode, *mut ValueNode>, *mut ValueNode>)
                .add(idx);
        }
        let mut leaf = curr as *mut LeafNode<pair<*mut ValueNode, *mut ValueNode>, *mut ValueNode>;
        let pos = Self::lower_bound(leaf, k);
        if pos == (*leaf).base.num_keys as usize || !eq_value_node(*LeafNode::key(leaf, pos), *k) {
            return ptr::null_mut();
        }
        leaf = Self::unshare_path_to_leaf(this, path as *mut PathEntryValueNode, depth, leaf);
        LeafNode::entries_mut(leaf).add(pos)
    }

    #[inline]
    pub unsafe fn insert_into_non_full_leaf_load_fixed_array_element(
        leaf: *mut LeafNode<pair<*mut ValueNode, *mut ValueNode>, *mut ValueNode>,
        pos: usize,
        k: *const pair<*mut ValueNode, *mut ValueNode>,
        args: *mut *mut LoadFixedArrayElement,
    ) -> *mut pair<pair<*mut ValueNode, *mut ValueNode>, *mut ValueNode> {
        // DCHECK_LT(leaf->num_keys, MAX_KEYS);
        let entries = LeafNode::entries_mut(leaf);
        let count = (*leaf).base.num_keys as usize;
        if pos < count {
            rt::new_at(entries.add(count), *entries.add(count - 1));
            let mut i = count - 1;
            while i > pos {
                pair::assign_move_pair_move(entries.add(i), entries.add(i - 1));
                i -= 1;
            }
        }
        let res = rt::new_at(
            entries.add(pos),
            pair::<pair<*mut ValueNode, *mut ValueNode>, *mut ValueNode>::with_pc_value_node(
                PIECEWISE_CONSTRUCT,
                forward_as_tuple_with_arg(k),
                forward_as_tuple_with_arg(args),
            ),
        );
        (*leaf).base.num_keys = (count + 1) as u16;
        res
    }
}

impl<Key: Copy> KnaMap<Key, *mut ValueNode, 8, 9> {
    #[inline]
    pub unsafe fn index(this: *mut Self, k: *const Key) -> *mut *mut ValueNode
    where
        Self: InsertImplValueNode<Key, *mut ValueNode>,
    {
        &raw mut (*<Self as InsertImplValueNode<Key, *mut ValueNode>>::insert_impl(this, k).first).second
    }

    #[inline]
    pub unsafe fn remap_keys<T: Copy>(this: *mut Self, remap_key: impl Fn(T) -> Key + Copy)
    where
        Self: RemapKeys<T, Key>,
    {
        <Self as RemapKeys<T, Key>>::remap_keys(this, remap_key, |dst: *mut *mut ValueNode, src: *mut ValueNode| {
            *dst = src;
        });
    }

    #[inline]
    pub unsafe fn value_equals(a: *mut ValueNode, b: *mut ValueNode) -> bool { a == b }

    #[inline]
    pub unsafe fn insert_into_non_full_leaf_value_node_leaf_node(
        leaf: *mut LeafNode<Key, *mut ValueNode>,
        pos: usize,
        k: *const Key,
        args: *const *mut ValueNode,
    ) -> *mut pair<Key, *mut ValueNode>
    where
        Key: OpAssign<*mut Key, (), (), ()>,
    {
        // DCHECK_LT(leaf->num_keys, MAX_KEYS);
        let entries = LeafNode::entries_mut(leaf);
        let count = (*leaf).base.num_keys as usize;
        if pos < count {
            rt::new_at(entries.add(count), *entries.add(count - 1));
            let mut i = count - 1;
            while i > pos {
                pair::<Key, *mut ValueNode>::assign_move_pair_move(entries.add(i), entries.add(i - 1));
                i -= 1;
            }
        }
        let res = rt::new_at(
            entries.add(pos),
            pair::<Key, *mut ValueNode>::with_pc::<*const Key, *const *mut ValueNode, _, _>(
                PIECEWISE_CONSTRUCT,
                forward_as_tuple_with_arg::<_, tuple_1<*const Key>>(k),
                forward_as_tuple_with_arg::<_, tuple_1<*const *mut ValueNode>>(args),
            ),
        );
        (*leaf).base.num_keys = (count + 1) as u16;
        res
    }

    #[inline]
    pub unsafe fn mutate_values_rec(
        this: *mut Self,
        curr: *mut TreeNodeBase<Key, *mut ValueNode>,
        path: *mut PathEntry<Key, *mut ValueNode, 8, 9>,
        depth: usize,
        mut path_unshared: bool,
        fn_: *mut RemapPropertyAndContextNodesClosure,
    ) {
        if (*curr).is_leaf {
            let mut leaf = curr as *mut LeafNode<Key, *mut ValueNode>;
            let mut unshared = path_unshared && (*leaf).base.ref_count == 1;
            let mut i: usize = 0;
            let n = (*leaf).base.num_keys as usize;
            while i < n {
                'next: {
                    if !unshared {
                        let mut temp_val = *LeafNode::value(leaf, i);
                        RemapPropertyAndContextNodesClosure::call(fn_, LeafNode::key(leaf, i), &raw mut temp_val);
                        if Self::value_equals(temp_val, *LeafNode::value(leaf, i)) {
                            break 'next;
                        }
                        leaf = Self::unshare_path_to_leaf(this, path, depth, leaf);
                        unshared = true;
                        *LeafNode::value(leaf, i) = temp_val;
                        break 'next;
                    }
                    RemapPropertyAndContextNodesClosure::call(fn_, LeafNode::key(leaf, i), LeafNode::value(leaf, i));
                }
                i += 1;
            }
            return;
        }
        // DCHECK_LT(depth, MAX_DEPTH);
        let mut internal = curr as *mut InternalNode<Key, *mut ValueNode, 8, 9>;
        let count = (*internal).base.num_keys as usize;
        let mut i: usize = 0;
        while i <= count {
            *path.add(depth) =
                PathEntry::<Key, *mut ValueNode, 8, 9> { parent: internal, child_idx: i as u16, _of: PhantomData };
            Self::mutate_values_rec(
                this,
                *(&raw mut (*internal).children as *mut *mut TreeNodeBase<Key, *mut ValueNode>).add(i),
                path,
                depth.wrapping_add(1),
                path_unshared && (*internal).base.ref_count == 1,
                fn_,
            );
            // Reload `internal` in case a descendant unshared the path; if so, the
            // path down to `internal` is now exclusively owned (`ref_count == 1`).
            if (*path.add(depth)).parent != internal {
                internal = (*path.add(depth)).parent;
                path_unshared = true;
            }
            i += 1;
        }
    }

    #[inline]
    pub unsafe fn append_or_coalesce_leaf_2(
        this: *mut Self,
        out_leaves: *mut SmallVector<*mut LeafNode<Key, *mut ValueNode>, 64>,
        mut leaf: *mut LeafNode<Key, *mut ValueNode>,
    ) where
        Key: OpAssign<*mut Key, (), (), ()>,
    {
        if SmallVector::empty(out_leaves) {
            SmallVector::push_back(out_leaves, leaf);
            return;
        }
        let mut prev = *SmallVector::back_mut(out_leaves);
        if (*prev).base.num_keys as usize >= MIN_KEYS && (*leaf).base.num_keys as usize >= MIN_KEYS {
            SmallVector::push_back(out_leaves, leaf);
            return;
        }
        if (*prev).base.ref_count > 1 {
            prev = Self::unshare_leaf(this, prev);
            *SmallVector::back_mut(out_leaves) = prev;
        }
        let prev_count = (*prev).base.num_keys as usize;
        let leaf_count = (*leaf).base.num_keys as usize;
        let total = prev_count + leaf_count;
        let prev_entries = LeafNode::entries_mut(prev);
        if total <= 8 {
            if (*leaf).base.ref_count == 1 {
                let leaf_entries = LeafNode::entries_mut(leaf);
                for i in 0..leaf_count {
                    rt::new_at(prev_entries.add(prev_count + i), *leaf_entries.add(i));
                }
            } else {
                let leaf_entries = LeafNode::entries_mut(leaf) as *const pair<Key, *mut ValueNode>;
                for i in 0..leaf_count {
                    rt::new_at(prev_entries.add(prev_count + i), *leaf_entries.add(i));
                }
            }
            (*prev).base.num_keys = total as u16;
            Self::release(this, leaf as *mut TreeNodeBase<Key, *mut ValueNode>);
            return;
        }
        if (*leaf).base.ref_count > 1 {
            leaf = Self::unshare_leaf(this, leaf);
        }
        let leaf_entries = LeafNode::entries_mut(leaf);
        let target_prev = total / 2;
        if prev_count < target_prev {
            let move_count = target_prev.wrapping_sub(prev_count);
            for i in 0..move_count {
                rt::new_at(prev_entries.add(prev_count.wrapping_add(i)), *leaf_entries.add(i));
            }
            for i in 0..leaf_count.wrapping_sub(move_count) {
                pair::<Key, *mut ValueNode>::assign_move_pair_move(
                    leaf_entries.add(i),
                    leaf_entries.add(move_count.wrapping_add(i)),
                );
            }
            (*prev).base.num_keys = target_prev as u16;
            (*leaf).base.num_keys = leaf_count.wrapping_sub(move_count) as u16;
        } else if prev_count > target_prev {
            let move_count = prev_count.wrapping_sub(target_prev);
            let mut i = leaf_count.wrapping_add(move_count);
            while i > move_count {
                let dst_idx = i - 1;
                let src_idx = dst_idx.wrapping_sub(move_count);
                if dst_idx >= leaf_count {
                    rt::new_at(leaf_entries.add(dst_idx), *leaf_entries.add(src_idx));
                } else {
                    pair::<Key, *mut ValueNode>::assign_move_pair_move(
                        leaf_entries.add(dst_idx),
                        leaf_entries.add(src_idx),
                    );
                }
                i -= 1;
            }
            for i in 0..move_count {
                if i >= leaf_count {
                    rt::new_at(leaf_entries.add(i), *prev_entries.add(target_prev.wrapping_add(i)));
                } else {
                    pair::<Key, *mut ValueNode>::assign_move_pair_move(
                        leaf_entries.add(i),
                        prev_entries.add(target_prev + i),
                    );
                }
            }
            (*prev).base.num_keys = target_prev as u16;
            (*leaf).base.num_keys = leaf_count.wrapping_add(move_count) as u16;
        }
        SmallVector::push_back(out_leaves, leaf);
    }
}

impl KnaMap<TupleValueNode, *mut ValueNode, 8, 9> {
    #[inline]
    pub unsafe fn insert(
        this: *mut Self,
        entry: *const pair<TupleValueNode, *mut ValueNode>,
    ) -> pair<KnaMapIterator<TupleValueNode, *mut ValueNode>, bool> {
        let pair { first: ptr, second: inserted } =
            Self::insert_impl_tuple(this, &raw const (*entry).first, &raw const (*entry).second);
        pair::with_u1(<KnaMapIterator<TupleValueNode, *mut ValueNode>>::new(ptr), inserted)
    }

    #[inline]
    pub unsafe fn erase(this: *mut Self, k: *const TupleValueNode) -> usize {
        if (*this).root.is_null() {
            return 0;
        }
        rt::local!(path, [PathEntry<TupleValueNode, *mut ValueNode, 8, 9>; MAX_DEPTH]);
        let mut depth: usize = 0;
        let mut curr = (*this).root;
        while !(*curr).is_leaf {
            let internal = curr as *mut InternalNode<TupleValueNode, *mut ValueNode, 8, 9>;
            let idx = Self::find_child_index(internal, k);
            // DCHECK_LT(depth, MAX_DEPTH);
            *(path as *mut PathEntry<TupleValueNode, *mut ValueNode, 8, 9>).add(depth) =
                PathEntry::<TupleValueNode, *mut ValueNode, 8, 9> {
                    parent: internal,
                    child_idx: idx as u16,
                    _of: PhantomData,
                };
            depth = depth.wrapping_add(1);
            curr = *(&raw mut (*internal).children as *mut *mut TreeNodeBase<TupleValueNode, *mut ValueNode>).add(idx);
        }
        let mut leaf = curr as *mut LeafNode<TupleValueNode, *mut ValueNode>;
        let pos = Self::lower_bound(leaf, k);
        if pos == (*leaf).base.num_keys as usize || !eq_i32(LeafNode::key(leaf, pos), k) {
            return 0;
        }
        if depth == 0 || (*leaf).base.num_keys as usize > MIN_KEYS {
            if depth == 0 && (*leaf).base.num_keys == 1 {
                Self::release(this, (*this).root);
                (*this).root = ptr::null_mut();
                (*this).size = 0;
                return 1;
            }
            leaf = Self::unshare_path_to_leaf(
                this,
                path as *mut PathEntry<TupleValueNode, *mut ValueNode, 8, 9>,
                depth,
                leaf,
            );
            let entries = LeafNode::entries_mut(leaf);
            let count = (*leaf).base.num_keys as usize;
            let mut i = pos;
            while i.wrapping_add(1) < count {
                pair::assign_move_pair_move(entries.add(i), entries.add(i.wrapping_add(1)));
                i = i.wrapping_add(1);
            }
            (*leaf).base.num_keys = count.wrapping_sub(1) as u16;
            (*this).size = (*this).size.wrapping_sub(1);
            return 1;
        }
        Self::erase_if(this, &mut EraseClosure::<TupleValueNode, *mut ValueNode, 8> { k, _of: PhantomData })
    }

    #[inline]
    pub unsafe fn destructively_merge_with_i32(
        this: *mut Self,
        rhs: *const Self,
        merge: *mut DefaultMergeFunc,
        keep_lhs_only: *mut NeverKeepLhsOnly,
    ) {
        // DCHECK_NE(this, &rhs);
        // DCHECK_EQ(pool->zone, rhs.pool->zone);
        if (*this).root.is_null() {
            return;
        }
        if (*rhs).root.is_null() {
            Self::clear(this);
            return;
        }
        if Self::is_shared_with(this, rhs)
            && Self::can_skip_shared_range::<true, _, _>(Self::begin(this), Self::end(this), *merge)
        {
            return;
        }
        let mut rhs_it = Self::begin(rhs);
        let mut rhs_end = Self::end(rhs);
        let mut eval_entry =
            KnaMapDestructivelyMergeWithClosureValueNodeDefaultMergeFuncTuple { merge, _of: PhantomData };
        let process_leaf = KnaMapDestructivelyMergeWithClosureValueNodeDefaultMergeFuncTuple_2 {
            rhs_it: &raw mut rhs_it,
            rhs_end: &raw mut rhs_end,
            eval_entry: &raw mut eval_entry,
            keep_lhs_only,
            _of: PhantomData,
        };
        if (*(*this).root).is_leaf {
            let mut leaf = (*this).root as *mut LeafNode<TupleValueNode, *mut ValueNode>;
            let old_count = (*leaf).base.num_keys as usize;
            let write_idx = KnaMapDestructivelyMergeWithClosureValueNodeDefaultMergeFuncTuple_2::call_2(
                &raw const process_leaf,
                &raw mut leaf,
                (*leaf).base.ref_count == 1,
                move |l: *mut *mut LeafNode<TupleValueNode, *mut ValueNode>| {
                    *l = Self::unshare_leaf(this, *l);
                    (*this).root = *l as *mut TreeNodeBase<TupleValueNode, *mut ValueNode>;
                },
            );
            if write_idx == old_count {
                return;
            }
            if write_idx == 0 {
                Self::release(this, (*this).root);
                (*this).root = ptr::null_mut();
                (*this).size = 0;
                return;
            }
            (*leaf).base.num_keys = write_idx as u16;
            (*this).size = write_idx as u32;
            return;
        }
        rt::object!(
            SmallVector<*mut LeafNode<TupleValueNode, *mut ValueNode>, 64>,
            old_leaves =
                <SmallVector<*mut LeafNode<TupleValueNode, *mut ValueNode>, 64>>::construct::<{ INLINE_SIZE_64 }>()
        );
        Self::collect_leaves((*this).root, old_leaves);
        rt::object!(
            SmallVector<*mut LeafNode<TupleValueNode, *mut ValueNode>, 64>,
            out_leaves =
                <SmallVector<*mut LeafNode<TupleValueNode, *mut ValueNode>, 64>>::construct::<{ INLINE_SIZE_64 }>()
        );
        let mut tree_detached = false;
        let mut leaf_idx: usize = 0;
        let ensure_detached = {
            let tree_detached = &raw mut tree_detached;
            let leaf_idx = &raw const leaf_idx;
            move || {
                if *tree_detached {
                    return;
                }
                *tree_detached = true;
                for l in rt::values(SmallVector::begin_mut(old_leaves), SmallVector::end_mut(old_leaves)) {
                    Self::add_ref(l as *mut TreeNodeBase<TupleValueNode, *mut ValueNode>);
                }
                Self::release(this, (*this).root);
                (*this).root = ptr::null_mut();
                SmallVector::reserve(out_leaves, SmallVector::size(old_leaves));
                let mut j: usize = 0;
                while j < *leaf_idx {
                    SmallVector::push_back(out_leaves, *SmallVector::index_mut(old_leaves, j));
                    j += 1;
                }
            }
        };
        let mut new_total_size: usize = 0;
        while leaf_idx < SmallVector::size(old_leaves) {
            'next: {
                let mut leaf = *SmallVector::index_mut(old_leaves, leaf_idx);
                let old_count = (*leaf).base.num_keys as usize;
                let first_k = LeafNode::key(leaf, 0);
                while KnaMapConstIteratorValueNodeTuple::ne(&raw const rhs_it, &raw const rhs_end)
                    && lt_strong_ordering_2(
                        cmp_value_node(
                            &raw const (*KnaMapConstIteratorValueNodeTuple::arrow(&raw const rhs_it)).first,
                            first_k,
                        ),
                        CmpUnspecifiedParam { _empty: 0 },
                    )
                {
                    KnaMapConstIteratorValueNodeTuple::inc(&raw mut rhs_it);
                }
                if KnaMapConstIteratorValueNodeTuple::ne(&raw const rhs_it, &raw const rhs_end)
                    && KnaMapConstIteratorValueNodeTuple::current_leaf(&raw const rhs_it)
                        == leaf as *const LeafNode<TupleValueNode, *mut ValueNode>
                    && Self::can_skip_shared_range::<true, _, _>(
                        LeafNode::entries_mut(leaf),
                        LeafNode::entries_mut(leaf).add(old_count),
                        *merge,
                    )
                {
                    // DCHECK_EQ(rhs_it.current_index(), 0);
                    KnaMapConstIteratorValueNodeTuple::skip_current_leaf(&raw mut rhs_it);
                    new_total_size = new_total_size.wrapping_add(old_count);
                    if tree_detached {
                        Self::append_or_coalesce_leaf_2(this, out_leaves, leaf);
                    }
                    break 'next;
                }
                let write_idx = KnaMapDestructivelyMergeWithClosureValueNodeDefaultMergeFuncTuple_2::call_2(
                    &raw const process_leaf,
                    &raw mut leaf,
                    tree_detached && (*leaf).base.ref_count == 1,
                    move |l: *mut *mut LeafNode<TupleValueNode, *mut ValueNode>| {
                        ensure_detached();
                        if (**l).base.ref_count > 1 {
                            *l = Self::unshare_leaf(this, *l);
                        }
                    },
                );
                if write_idx == 0 {
                    ensure_detached();
                    Self::release(this, leaf as *mut TreeNodeBase<TupleValueNode, *mut ValueNode>);
                    break 'next;
                }
                if write_idx < old_count {
                    (*leaf).base.num_keys = write_idx as u16;
                }
                new_total_size = new_total_size.wrapping_add(write_idx);
                if tree_detached {
                    Self::append_or_coalesce_leaf_2(this, out_leaves, leaf);
                }
            }
            leaf_idx = leaf_idx.wrapping_add(1);
        }
        if !tree_detached {
            return;
        }
        Self::build_tree_from_leaves::<{ MAX_CHILDREN }, { MIN_KEYS }>(this, out_leaves, new_total_size);
    }

    #[inline]
    pub unsafe fn includes(
        this: *const Self,
        bs: *const Self,
        compare: Option<unsafe fn(*mut ValueNode, *mut ValueNode) -> bool>,
        is_empty: MaybeNullAspectIncludesClosure,
    ) -> bool {
        if Self::is_shared_with(this, bs) {
            return true;
        }
        let mut a = Self::begin(this);
        let mut b = Self::begin(bs);
        while KnaMapConstIteratorValueNodeTuple::ne(&raw const a, &Self::end(this)) {
            if KnaMapConstIteratorValueNodeTuple::ne(&raw const b, &Self::end(bs))
                && KnaMapConstIteratorValueNodeTuple::current_leaf(&raw const a)
                    == KnaMapConstIteratorValueNodeTuple::current_leaf(&raw const b)
                && KnaMapConstIteratorValueNodeTuple::current_index(&raw const a)
                    == KnaMapConstIteratorValueNodeTuple::current_index(&raw const b)
            {
                KnaMapConstIteratorValueNodeTuple::skip_current_leaf(&raw mut a);
                KnaMapConstIteratorValueNodeTuple::skip_current_leaf(&raw mut b);
                continue;
            }
            if MaybeNullAspectIncludesClosure::call(
                &raw const is_empty,
                (*KnaMapConstIteratorValueNodeTuple::arrow(&raw const a)).second,
            ) {
                KnaMapConstIteratorValueNodeTuple::inc(&raw mut a);
                continue;
            }
            if KnaMapConstIteratorValueNodeTuple::eq(&raw const b, &Self::end(bs)) {
                return false;
            }
            while lt_strong_ordering_2(
                cmp_value_node(
                    &raw const (*KnaMapConstIteratorValueNodeTuple::arrow(&raw const b)).first,
                    &raw const (*KnaMapConstIteratorValueNodeTuple::arrow(&raw const a)).first,
                ),
                CmpUnspecifiedParam { _empty: 0 },
            ) {
                KnaMapConstIteratorValueNodeTuple::inc(&raw mut b);
                if KnaMapConstIteratorValueNodeTuple::eq(&raw const b, &Self::end(bs)) {
                    return false;
                }
            }
            if !eq_i32(
                &raw const (*KnaMapConstIteratorValueNodeTuple::arrow(&raw const a)).first,
                &raw const (*KnaMapConstIteratorValueNodeTuple::arrow(&raw const b)).first,
            ) {
                return false;
            }
            if !rt::known(compare)(
                (*KnaMapConstIteratorValueNodeTuple::arrow(&raw const a)).second,
                (*KnaMapConstIteratorValueNodeTuple::arrow(&raw const b)).second,
            ) {
                return false;
            }
            KnaMapConstIteratorValueNodeTuple::inc(&raw mut a);
            KnaMapConstIteratorValueNodeTuple::inc(&raw mut b);
        }
        true
    }

    #[inline]
    pub unsafe fn find_child_index(
        node: *const InternalNode<TupleValueNode, *mut ValueNode, 8, 9>,
        k: *const TupleValueNode,
    ) -> usize {
        let mut i: usize = 0;
        let count = (*node).base.num_keys as usize;
        let keys = InternalNode::keys(node);
        while i < count && !lt_strong_ordering_2(cmp_value_node(k, keys.add(i)), CmpUnspecifiedParam { _empty: 0 }) {
            i += 1;
        }
        i
    }

    #[inline]
    pub unsafe fn lower_bound(
        leaf: *const LeafNode<TupleValueNode, *mut ValueNode>,
        k: *const TupleValueNode,
    ) -> usize {
        let mut i: usize = 0;
        let count = (*leaf).base.num_keys as usize;
        let entries = LeafNode::entries(leaf);
        while i < count
            && lt_strong_ordering_2(
                cmp_value_node(&raw const (*entries.add(i)).first, k),
                CmpUnspecifiedParam { _empty: 0 },
            )
        {
            i += 1;
        }
        i
    }

    #[inline]
    pub unsafe fn find_const_iterator(
        this: *const Self,
        k: *const TupleValueNode,
    ) -> KnaMapConstIteratorValueNodeTuple {
        if (*this).root.is_null() {
            return {
                rt::local!(v = KnaMapConstIteratorValueNodeTuple::construct());
                *v
            };
        }
        let mut curr = (*this).root as *const TreeNodeBase<TupleValueNode, *mut ValueNode>;
        while !(*curr).is_leaf {
            let internal = curr as *const InternalNode<TupleValueNode, *mut ValueNode, 8, 9>;
            curr = *(&raw const (*internal).children as *const *mut TreeNodeBase<TupleValueNode, *mut ValueNode>)
                .add(Self::find_child_index(internal, k));
        }
        let leaf = curr as *const LeafNode<TupleValueNode, *mut ValueNode>;
        let pos = Self::lower_bound(leaf, k);
        if pos < (*leaf).base.num_keys as usize && eq_i32(LeafNode::key(leaf, pos), k) {
            return {
                rt::local!(v = KnaMapConstIteratorValueNodeTuple::construct_with_leaf(leaf, pos as u16));
                *v
            };
        }
        {
            rt::local!(v = KnaMapConstIteratorValueNodeTuple::construct());
            *v
        }
    }

    #[inline]
    pub unsafe fn find_mutable_entry(
        this: *mut Self,
        k: *const TupleValueNode,
    ) -> *mut pair<TupleValueNode, *mut ValueNode> {
        if (*this).root.is_null() {
            return ptr::null_mut();
        }
        rt::local!(path, [PathEntry<TupleValueNode, *mut ValueNode, 8, 9>; MAX_DEPTH]);
        let mut depth: usize = 0;
        let mut curr = (*this).root;
        while !(*curr).is_leaf {
            let internal = curr as *mut InternalNode<TupleValueNode, *mut ValueNode, 8, 9>;
            let idx = Self::find_child_index(internal, k);
            // DCHECK_LT(depth, MAX_DEPTH);
            *(path as *mut PathEntry<TupleValueNode, *mut ValueNode, 8, 9>).add(depth) =
                PathEntry::<TupleValueNode, *mut ValueNode, 8, 9> {
                    parent: internal,
                    child_idx: idx as u16,
                    _of: PhantomData,
                };
            depth = depth.wrapping_add(1);
            curr = *(&raw mut (*internal).children as *mut *mut TreeNodeBase<TupleValueNode, *mut ValueNode>).add(idx);
        }
        let mut leaf = curr as *mut LeafNode<TupleValueNode, *mut ValueNode>;
        let pos = Self::lower_bound(leaf, k);
        if pos == (*leaf).base.num_keys as usize || !eq_i32(LeafNode::key(leaf, pos), k) {
            return ptr::null_mut();
        }
        leaf =
            Self::unshare_path_to_leaf(this, path as *mut PathEntry<TupleValueNode, *mut ValueNode, 8, 9>, depth, leaf);
        LeafNode::entries_mut(leaf).add(pos)
    }

    #[inline]
    pub unsafe fn insert_into_non_full_leaf_value_node_tuple(
        leaf: *mut LeafNode<TupleValueNode, *mut ValueNode>,
        pos: usize,
        k: *const TupleValueNode,
    ) -> *mut pair<TupleValueNode, *mut ValueNode> {
        // DCHECK_LT(leaf->num_keys, MAX_KEYS);
        let entries = LeafNode::entries_mut(leaf);
        let count = (*leaf).base.num_keys as usize;
        if pos < count {
            rt::new_at(entries.add(count), *entries.add(count - 1));
            let mut i = count - 1;
            while i > pos {
                pair::assign_move_pair_move(entries.add(i), entries.add(i - 1));
                i -= 1;
            }
        }
        let res = rt::new_at(
            entries.add(pos),
            pair::<TupleValueNode, *mut ValueNode>::with_pc_tuple_2(
                PIECEWISE_CONSTRUCT,
                forward_as_tuple_with_arg::<_, tuple_1<*const TupleValueNode>>(k),
                forward_as_tuple(),
            ),
        );
        (*leaf).base.num_keys = (count + 1) as u16;
        res
    }

    #[inline]
    pub unsafe fn insert_impl(
        this: *mut Self,
        k: *const TupleValueNode,
    ) -> pair<*mut pair<TupleValueNode, *mut ValueNode>, bool> {
        if (*this).root.is_null() {
            let mut leaf = Self::alloc_leaf(this);
            let res = Self::insert_into_non_full_leaf_value_node_tuple(leaf, 0, k);
            (*this).root = leaf as *mut TreeNodeBase<TupleValueNode, *mut ValueNode>;
            (*this).size = 1;
            return pair::with_u1(res, true);
        }
        rt::local!(path, [PathEntry<TupleValueNode, *mut ValueNode, 8, 9>; MAX_DEPTH]);
        let mut depth: usize = 0;
        let mut curr = (*this).root;
        while !(*curr).is_leaf {
            let internal = curr as *mut InternalNode<TupleValueNode, *mut ValueNode, 8, 9>;
            let idx = Self::find_child_index(internal, k);
            // DCHECK_LT(depth, MAX_DEPTH);
            *(path as *mut PathEntry<TupleValueNode, *mut ValueNode, 8, 9>).add(depth) =
                PathEntry::<TupleValueNode, *mut ValueNode, 8, 9> {
                    parent: internal,
                    child_idx: idx as u16,
                    _of: PhantomData,
                };
            depth = depth.wrapping_add(1);
            curr = *(&raw mut (*internal).children as *mut *mut TreeNodeBase<TupleValueNode, *mut ValueNode>).add(idx);
        }
        let mut leaf = curr as *mut LeafNode<TupleValueNode, *mut ValueNode>;
        let pos = Self::lower_bound(leaf, k);
        leaf =
            Self::unshare_path_to_leaf(this, path as *mut PathEntry<TupleValueNode, *mut ValueNode, 8, 9>, depth, leaf);
        if pos < (*leaf).base.num_keys as usize && eq_i32(LeafNode::key(leaf, pos), k) {
            return pair::with_u1(LeafNode::entries_mut(leaf).add(pos), false);
        }
        (*this).size = (*this).size.wrapping_add(1);
        if (*leaf).base.num_keys < 8 {
            return pair::with_u1(Self::insert_into_non_full_leaf_value_node_tuple(leaf, pos, k), true);
        }
        // Split full leaf into `leaf` (left) and `right`.
        let right = Self::alloc_leaf(this);
        let left_entries = LeafNode::entries_mut(leaf);
        let right_entries = LeafNode::entries_mut(right);
        let inserted_ptr: *mut pair<TupleValueNode, *mut ValueNode> = if pos <= MIN_KEYS {
            for i in 0..MIN_KEYS {
                rt::new_at(right_entries.add(i), *left_entries.add(MIN_KEYS.wrapping_add(i)));
            }
            (*right).base.num_keys = MIN_KEYS as u16;
            (*leaf).base.num_keys = MIN_KEYS as u16;
            Self::insert_into_non_full_leaf_value_node_tuple(leaf, pos, k)
        } else {
            let split = MIN_KEYS + 1;
            let right_initial: usize = 8 - (MIN_KEYS + 1);
            for i in 0..right_initial {
                rt::new_at(right_entries.add(i), *left_entries.add(split.wrapping_add(i)));
            }
            (*leaf).base.num_keys = split as u16;
            (*right).base.num_keys = right_initial as u16;
            Self::insert_into_non_full_leaf_value_node_tuple(right, pos.wrapping_sub(split), k)
        };
        let mut up_key = *LeafNode::key(right, 0);
        let mut up_child = right as *mut TreeNodeBase<TupleValueNode, *mut ValueNode>;
        let mut d = (depth as i32).wrapping_sub(1);
        while d >= 0 {
            {
                let parent =
                    (*(path as *mut PathEntry<TupleValueNode, *mut ValueNode, 8, 9>).offset(d as isize)).parent;
                let idx = (*(path as *mut PathEntry<TupleValueNode, *mut ValueNode, 8, 9>).offset(d as isize)).child_idx
                    as usize;
                let p_count = (*parent).base.num_keys as usize;
                if p_count < 8 {
                    let p_keys = InternalNode::keys_mut(parent);
                    let mut i = p_count;
                    while i > idx {
                        Self::set_key(parent, i, *p_keys.add(i - 1));
                        *(&raw mut (*parent).children as *mut *mut TreeNodeBase<TupleValueNode, *mut ValueNode>)
                            .add(i.wrapping_add(1)) = *(&raw mut (*parent).children
                            as *mut *mut TreeNodeBase<TupleValueNode, *mut ValueNode>)
                            .add(i);
                        i -= 1;
                    }
                    Self::set_key(parent, idx, up_key);
                    *(&raw mut (*parent).children as *mut *mut TreeNodeBase<TupleValueNode, *mut ValueNode>)
                        .add(idx + 1) = up_child;
                    (*parent).base.num_keys = (p_count + 1) as u16;
                    return pair::with_u1(inserted_ptr, true);
                }
                // Split full InternalNode `parent`.
                rt::local!(tmp_keys_buf, rt::Align8<[i8; 144]>);
                let tmp_keys = launder(&raw mut (*tmp_keys_buf).0 as *mut TupleValueNode);
                rt::local!(tmp_children, [*mut TreeNodeBase<TupleValueNode, *mut ValueNode>; 10]);
                let p_keys = InternalNode::keys_mut(parent) as *const TupleValueNode;
                for i in 0..idx {
                    rt::new_at(tmp_keys.add(i), *p_keys.add(i));
                    *(tmp_children as *mut *mut TreeNodeBase<TupleValueNode, *mut ValueNode>).add(i) =
                        *(&raw mut (*parent).children as *mut *mut TreeNodeBase<TupleValueNode, *mut ValueNode>).add(i);
                }
                *(tmp_children as *mut *mut TreeNodeBase<TupleValueNode, *mut ValueNode>).add(idx) =
                    *(&raw mut (*parent).children as *mut *mut TreeNodeBase<TupleValueNode, *mut ValueNode>).add(idx);
                rt::new_at(tmp_keys.add(idx), up_key);
                *(tmp_children as *mut *mut TreeNodeBase<TupleValueNode, *mut ValueNode>).add(idx + 1) = up_child;
                for i in idx..8 {
                    rt::new_at(tmp_keys.add(i + 1), *p_keys.add(i));
                    *(tmp_children as *mut *mut TreeNodeBase<TupleValueNode, *mut ValueNode>).add(i.wrapping_add(2)) =
                        *(&raw mut (*parent).children as *mut *mut TreeNodeBase<TupleValueNode, *mut ValueNode>)
                            .add(i + 1);
                }
                (*parent).base.num_keys = MIN_KEYS as u16;
                for i in 0..MIN_KEYS {
                    Self::set_key(parent, i, *tmp_keys.add(i));
                    *(&raw mut (*parent).children as *mut *mut TreeNodeBase<TupleValueNode, *mut ValueNode>).add(i) =
                        *(tmp_children as *mut *mut TreeNodeBase<TupleValueNode, *mut ValueNode>).add(i);
                }
                (*parent).children[MIN_KEYS] = (*tmp_children)[MIN_KEYS];
                let right_internal = Self::alloc_internal(this);
                (*right_internal).base.num_keys = MIN_KEYS as u16;
                for i in 0..MIN_KEYS {
                    Self::set_key(right_internal, i, *tmp_keys.add((MIN_KEYS + 1).wrapping_add(i)));
                    *(&raw mut (*right_internal).children as *mut *mut TreeNodeBase<TupleValueNode, *mut ValueNode>)
                        .add(i) = *(tmp_children as *mut *mut TreeNodeBase<TupleValueNode, *mut ValueNode>)
                        .add((MIN_KEYS + 1).wrapping_add(i));
                }
                (*right_internal).children[MIN_KEYS] = (*tmp_children)[8 + 1];
                TupleValueNode::assign(&raw mut up_key, tmp_keys.add(MIN_KEYS));
                up_child = right_internal as *mut TreeNodeBase<TupleValueNode, *mut ValueNode>;
            }
            d -= 1;
        }
        check_lt!(depth.wrapping_add(1));
        let new_root = Self::alloc_internal(this);
        (*new_root).base.num_keys = 1;
        Self::set_key(new_root, 0, up_key);
        (*new_root).children[0] = (*this).root;
        (*new_root).children[1] = up_child;
        (*this).root = new_root as *mut TreeNodeBase<TupleValueNode, *mut ValueNode>;
        pair::with_u1(inserted_ptr, true)
    }

    #[inline]
    pub unsafe fn insert_impl_tuple(
        this: *mut Self,
        k: *const TupleValueNode,
        args: *const *mut ValueNode,
    ) -> pair<*mut pair<TupleValueNode, *mut ValueNode>, bool> {
        if (*this).root.is_null() {
            let mut leaf = Self::alloc_leaf(this);
            let res = Self::insert_into_non_full_leaf_value_node_leaf_node(leaf, 0, k, args);
            (*this).root = leaf as *mut TreeNodeBase<TupleValueNode, *mut ValueNode>;
            (*this).size = 1;
            return pair::with_u1(res, true);
        }
        rt::local!(path, [PathEntry<TupleValueNode, *mut ValueNode, 8, 9>; MAX_DEPTH]);
        let mut depth: usize = 0;
        let mut curr = (*this).root;
        while !(*curr).is_leaf {
            let internal = curr as *mut InternalNode<TupleValueNode, *mut ValueNode, 8, 9>;
            let idx = Self::find_child_index(internal, k);
            // DCHECK_LT(depth, MAX_DEPTH);
            *(path as *mut PathEntry<TupleValueNode, *mut ValueNode, 8, 9>).add(depth) =
                PathEntry::<TupleValueNode, *mut ValueNode, 8, 9> {
                    parent: internal,
                    child_idx: idx as u16,
                    _of: PhantomData,
                };
            depth = depth.wrapping_add(1);
            curr = *(&raw mut (*internal).children as *mut *mut TreeNodeBase<TupleValueNode, *mut ValueNode>).add(idx);
        }
        let mut leaf = curr as *mut LeafNode<TupleValueNode, *mut ValueNode>;
        let pos = Self::lower_bound(leaf, k);
        leaf =
            Self::unshare_path_to_leaf(this, path as *mut PathEntry<TupleValueNode, *mut ValueNode, 8, 9>, depth, leaf);
        if pos < (*leaf).base.num_keys as usize && eq_i32(LeafNode::key(leaf, pos), k) {
            return pair::with_u1(LeafNode::entries_mut(leaf).add(pos), false);
        }
        (*this).size = (*this).size.wrapping_add(1);
        if (*leaf).base.num_keys < 8 {
            return pair::with_u1(Self::insert_into_non_full_leaf_value_node_leaf_node(leaf, pos, k, args), true);
        }
        // Split full leaf into `leaf` (left) and `right`.
        let right = Self::alloc_leaf(this);
        let left_entries = LeafNode::entries_mut(leaf);
        let right_entries = LeafNode::entries_mut(right);
        let inserted_ptr: *mut pair<TupleValueNode, *mut ValueNode> = if pos <= MIN_KEYS {
            for i in 0..MIN_KEYS {
                rt::new_at(right_entries.add(i), *left_entries.add(MIN_KEYS.wrapping_add(i)));
            }
            (*right).base.num_keys = MIN_KEYS as u16;
            (*leaf).base.num_keys = MIN_KEYS as u16;
            Self::insert_into_non_full_leaf_value_node_leaf_node(leaf, pos, k, args)
        } else {
            let split = MIN_KEYS + 1;
            let right_initial: usize = 8 - (MIN_KEYS + 1);
            for i in 0..right_initial {
                rt::new_at(right_entries.add(i), *left_entries.add(split.wrapping_add(i)));
            }
            (*leaf).base.num_keys = split as u16;
            (*right).base.num_keys = right_initial as u16;
            Self::insert_into_non_full_leaf_value_node_leaf_node(right, pos.wrapping_sub(split), k, args)
        };
        let mut up_key = *LeafNode::key(right, 0);
        let mut up_child = right as *mut TreeNodeBase<TupleValueNode, *mut ValueNode>;
        let mut d = (depth as i32).wrapping_sub(1);
        while d >= 0 {
            {
                let parent =
                    (*(path as *mut PathEntry<TupleValueNode, *mut ValueNode, 8, 9>).offset(d as isize)).parent;
                let idx = (*(path as *mut PathEntry<TupleValueNode, *mut ValueNode, 8, 9>).offset(d as isize)).child_idx
                    as usize;
                let p_count = (*parent).base.num_keys as usize;
                if p_count < 8 {
                    let p_keys = InternalNode::keys_mut(parent);
                    let mut i = p_count;
                    while i > idx {
                        Self::set_key(parent, i, *p_keys.add(i - 1));
                        *(&raw mut (*parent).children as *mut *mut TreeNodeBase<TupleValueNode, *mut ValueNode>)
                            .add(i.wrapping_add(1)) = *(&raw mut (*parent).children
                            as *mut *mut TreeNodeBase<TupleValueNode, *mut ValueNode>)
                            .add(i);
                        i -= 1;
                    }
                    Self::set_key(parent, idx, up_key);
                    *(&raw mut (*parent).children as *mut *mut TreeNodeBase<TupleValueNode, *mut ValueNode>)
                        .add(idx + 1) = up_child;
                    (*parent).base.num_keys = (p_count + 1) as u16;
                    return pair::with_u1(inserted_ptr, true);
                }
                // Split full InternalNode `parent`.
                rt::local!(tmp_keys_buf, rt::Align8<[i8; 144]>);
                let tmp_keys = launder(&raw mut (*tmp_keys_buf).0 as *mut TupleValueNode);
                rt::local!(tmp_children, [*mut TreeNodeBase<TupleValueNode, *mut ValueNode>; 10]);
                let p_keys = InternalNode::keys_mut(parent) as *const TupleValueNode;
                for i in 0..idx {
                    rt::new_at(tmp_keys.add(i), *p_keys.add(i));
                    *(tmp_children as *mut *mut TreeNodeBase<TupleValueNode, *mut ValueNode>).add(i) =
                        *(&raw mut (*parent).children as *mut *mut TreeNodeBase<TupleValueNode, *mut ValueNode>).add(i);
                }
                *(tmp_children as *mut *mut TreeNodeBase<TupleValueNode, *mut ValueNode>).add(idx) =
                    *(&raw mut (*parent).children as *mut *mut TreeNodeBase<TupleValueNode, *mut ValueNode>).add(idx);
                rt::new_at(tmp_keys.add(idx), up_key);
                *(tmp_children as *mut *mut TreeNodeBase<TupleValueNode, *mut ValueNode>).add(idx + 1) = up_child;
                for i in idx..8 {
                    rt::new_at(tmp_keys.add(i + 1), *p_keys.add(i));
                    *(tmp_children as *mut *mut TreeNodeBase<TupleValueNode, *mut ValueNode>).add(i.wrapping_add(2)) =
                        *(&raw mut (*parent).children as *mut *mut TreeNodeBase<TupleValueNode, *mut ValueNode>)
                            .add(i + 1);
                }
                (*parent).base.num_keys = MIN_KEYS as u16;
                for i in 0..MIN_KEYS {
                    Self::set_key(parent, i, *tmp_keys.add(i));
                    *(&raw mut (*parent).children as *mut *mut TreeNodeBase<TupleValueNode, *mut ValueNode>).add(i) =
                        *(tmp_children as *mut *mut TreeNodeBase<TupleValueNode, *mut ValueNode>).add(i);
                }
                (*parent).children[MIN_KEYS] = (*tmp_children)[MIN_KEYS];
                let right_internal = Self::alloc_internal(this);
                (*right_internal).base.num_keys = MIN_KEYS as u16;
                for i in 0..MIN_KEYS {
                    Self::set_key(right_internal, i, *tmp_keys.add((MIN_KEYS + 1).wrapping_add(i)));
                    *(&raw mut (*right_internal).children as *mut *mut TreeNodeBase<TupleValueNode, *mut ValueNode>)
                        .add(i) = *(tmp_children as *mut *mut TreeNodeBase<TupleValueNode, *mut ValueNode>)
                        .add((MIN_KEYS + 1).wrapping_add(i));
                }
                (*right_internal).children[MIN_KEYS] = (*tmp_children)[8 + 1];
                TupleValueNode::assign(&raw mut up_key, tmp_keys.add(MIN_KEYS));
                up_child = right_internal as *mut TreeNodeBase<TupleValueNode, *mut ValueNode>;
            }
            d -= 1;
        }
        check_lt!(depth.wrapping_add(1));
        let new_root = Self::alloc_internal(this);
        (*new_root).base.num_keys = 1;
        Self::set_key(new_root, 0, up_key);
        (*new_root).children[0] = (*this).root;
        (*new_root).children[1] = up_child;
        (*this).root = new_root as *mut TreeNodeBase<TupleValueNode, *mut ValueNode>;
        pair::with_u1(inserted_ptr, true)
    }

    #[inline]
    pub unsafe fn mutate_values_rec_value_node(
        this: *mut Self,
        curr: *mut TreeNodeBase<TupleValueNode, *mut ValueNode>,
        path: *mut PathEntry<TupleValueNode, *mut ValueNode, 8, 9>,
        depth: usize,
        mut path_unshared: bool,
        fn_: impl Fn(*const TupleValueNode, *mut *mut ValueNode) + Copy,
    ) {
        if (*curr).is_leaf {
            let mut leaf = curr as *mut LeafNode<TupleValueNode, *mut ValueNode>;
            let mut unshared = path_unshared && (*leaf).base.ref_count == 1;
            let mut i: usize = 0;
            let n = (*leaf).base.num_keys as usize;
            while i < n {
                'next: {
                    if !unshared {
                        let mut temp_val = *LeafNode::value(leaf, i);
                        fn_(LeafNode::key(leaf, i), &raw mut temp_val);
                        if Self::value_equals(temp_val, *LeafNode::value(leaf, i)) {
                            break 'next;
                        }
                        leaf = Self::unshare_path_to_leaf(this, path, depth, leaf);
                        unshared = true;
                        *LeafNode::value(leaf, i) = temp_val;
                        break 'next;
                    }
                    fn_(LeafNode::key(leaf, i), LeafNode::value(leaf, i));
                }
                i += 1;
            }
            return;
        }
        // DCHECK_LT(depth, MAX_DEPTH);
        let mut internal = curr as *mut InternalNode<TupleValueNode, *mut ValueNode, 8, 9>;
        let count = (*internal).base.num_keys as usize;
        let mut i: usize = 0;
        while i <= count {
            *path.add(depth) = PathEntry::<TupleValueNode, *mut ValueNode, 8, 9> {
                parent: internal,
                child_idx: i as u16,
                _of: PhantomData,
            };
            Self::mutate_values_rec_value_node(
                this,
                *(&raw mut (*internal).children as *mut *mut TreeNodeBase<TupleValueNode, *mut ValueNode>).add(i),
                path,
                depth.wrapping_add(1),
                path_unshared && (*internal).base.ref_count == 1,
                fn_,
            );
            // Reload `internal` in case a descendant unshared the path; if so, the
            // path down to `internal` is now exclusively owned (`ref_count == 1`).
            if (*path.add(depth)).parent != internal {
                internal = (*path.add(depth)).parent;
                path_unshared = true;
            }
            i += 1;
        }
    }
}

impl KnaMap<u32, AvailableExpression, 8, 9> {
    #[inline]
    pub unsafe fn erase(this: *mut Self, k: *const u32) -> usize {
        if (*this).root.is_null() {
            return 0;
        }
        rt::local!(path, [PathEntry<u32, AvailableExpression, 8, 9>; MAX_DEPTH]);
        let mut depth: usize = 0;
        let mut curr = (*this).root;
        while !(*curr).is_leaf {
            let internal = curr as *mut InternalNode<u32, AvailableExpression, 8, 9>;
            let idx = Self::find_child_index(internal, k);
            // DCHECK_LT(depth, MAX_DEPTH);
            *(path as *mut PathEntry<u32, AvailableExpression, 8, 9>).add(depth) =
                PathEntry::<u32, AvailableExpression, 8, 9> {
                    parent: internal,
                    child_idx: idx as u16,
                    _of: PhantomData,
                };
            depth = depth.wrapping_add(1);
            curr = *(&raw mut (*internal).children as *mut *mut TreeNodeBase<u32, AvailableExpression>).add(idx);
        }
        let mut leaf = curr as *mut LeafNode<u32, AvailableExpression>;
        let pos = Self::lower_bound(leaf, k);
        if pos == (*leaf).base.num_keys as usize || *LeafNode::key(leaf, pos) != *k {
            return 0;
        }
        if depth == 0 || (*leaf).base.num_keys as usize > MIN_KEYS {
            if depth == 0 && (*leaf).base.num_keys == 1 {
                Self::release(this, (*this).root);
                (*this).root = ptr::null_mut();
                (*this).size = 0;
                return 1;
            }
            leaf =
                Self::unshare_path_to_leaf(this, path as *mut PathEntry<u32, AvailableExpression, 8, 9>, depth, leaf);
            let entries = LeafNode::entries_mut(leaf);
            let count = (*leaf).base.num_keys as usize;
            let mut i = pos;
            while i.wrapping_add(1) < count {
                pair::assign_move(entries.add(i), entries.add(i.wrapping_add(1)));
                i = i.wrapping_add(1);
            }
            (*leaf).base.num_keys = count.wrapping_sub(1) as u16;
            (*this).size = (*this).size.wrapping_sub(1);
            return 1;
        }
        Self::erase_if(this, &mut EraseClosure::<u32, AvailableExpression, 8> { k, _of: PhantomData })
    }

    #[inline]
    pub unsafe fn destructively_merge_with(
        this: *mut Self,
        rhs: *const Self,
        merge: *mut KnownNodeAspectsMergeClosure_2,
        keep_lhs_only: *mut NeverKeepLhsOnly,
    ) {
        // DCHECK_NE(this, &rhs);
        // DCHECK_EQ(pool->zone, rhs.pool->zone);
        if (*this).root.is_null() {
            return;
        }
        if (*rhs).root.is_null() {
            Self::clear(this);
            return;
        }
        if Self::is_shared_with(this, rhs)
            && Self::can_skip_shared_range_const_iterator_u32(Self::begin(this), Self::end(this), merge)
        {
            return;
        }
        let mut rhs_it = Self::begin(rhs);
        let mut rhs_end = Self::end(rhs);
        let mut eval_entry = KnaMapDestructivelyMergeWithClosureAvailableExpression { merge, _of: PhantomData };
        let process_leaf = KnaMapDestructivelyMergeWithClosureAvailableExpression_2 {
            rhs_it: &raw mut rhs_it,
            rhs_end: &raw mut rhs_end,
            eval_entry: &raw mut eval_entry,
            keep_lhs_only,
            _of: PhantomData,
        };
        if (*(*this).root).is_leaf {
            let mut leaf = (*this).root as *mut LeafNode<u32, AvailableExpression>;
            let old_count = (*leaf).base.num_keys as usize;
            let write_idx = KnaMapDestructivelyMergeWithClosureAvailableExpression_2::call(
                &raw const process_leaf,
                &raw mut leaf,
                (*leaf).base.ref_count == 1,
                move |l: *mut *mut LeafNode<u32, AvailableExpression>| {
                    *l = Self::unshare_leaf(this, *l);
                    (*this).root = *l as *mut TreeNodeBase<u32, AvailableExpression>;
                },
            );
            if write_idx == old_count {
                return;
            }
            if write_idx == 0 {
                Self::release(this, (*this).root);
                (*this).root = ptr::null_mut();
                (*this).size = 0;
                return;
            }
            (*leaf).base.num_keys = write_idx as u16;
            (*this).size = write_idx as u32;
            return;
        }
        rt::object!(
            SmallVector<*mut LeafNode<u32, AvailableExpression>, 64>,
            old_leaves = <SmallVector<*mut LeafNode<u32, AvailableExpression>, 64>>::construct::<{ INLINE_SIZE_64 }>()
        );
        Self::collect_leaves((*this).root, old_leaves);
        rt::object!(
            SmallVector<*mut LeafNode<u32, AvailableExpression>, 64>,
            out_leaves = <SmallVector<*mut LeafNode<u32, AvailableExpression>, 64>>::construct::<{ INLINE_SIZE_64 }>()
        );
        let mut tree_detached = false;
        let mut leaf_idx: usize = 0;
        let ensure_detached = {
            let tree_detached = &raw mut tree_detached;
            let leaf_idx = &raw const leaf_idx;
            move || {
                if *tree_detached {
                    return;
                }
                *tree_detached = true;
                for l in rt::values(SmallVector::begin_mut(old_leaves), SmallVector::end_mut(old_leaves)) {
                    Self::add_ref(l as *mut TreeNodeBase<u32, AvailableExpression>);
                }
                Self::release(this, (*this).root);
                (*this).root = ptr::null_mut();
                SmallVector::reserve(out_leaves, SmallVector::size(old_leaves));
                let mut j: usize = 0;
                while j < *leaf_idx {
                    SmallVector::push_back(out_leaves, *SmallVector::index_mut(old_leaves, j));
                    j += 1;
                }
            }
        };
        let mut new_total_size: usize = 0;
        while leaf_idx < SmallVector::size(old_leaves) {
            'next: {
                let mut leaf = *SmallVector::index_mut(old_leaves, leaf_idx);
                let old_count = (*leaf).base.num_keys as usize;
                let first_k = LeafNode::key(leaf, 0);
                while KnaMapConstIteratorAvailableExpression::ne(&raw const rhs_it, &raw const rhs_end)
                    && (*KnaMapConstIteratorAvailableExpression::arrow(&raw const rhs_it)).first < *first_k
                {
                    KnaMapConstIteratorAvailableExpression::inc(&raw mut rhs_it);
                }
                if KnaMapConstIteratorAvailableExpression::ne(&raw const rhs_it, &raw const rhs_end)
                    && KnaMapConstIteratorAvailableExpression::current_leaf(&raw const rhs_it)
                        == leaf as *const LeafNode<u32, AvailableExpression>
                    && Self::can_skip_shared_range_u32(
                        LeafNode::entries_mut(leaf),
                        LeafNode::entries_mut(leaf).add(old_count),
                        merge,
                    )
                {
                    // DCHECK_EQ(rhs_it.current_index(), 0);
                    KnaMapConstIteratorAvailableExpression::skip_current_leaf(&raw mut rhs_it);
                    new_total_size = new_total_size.wrapping_add(old_count);
                    if tree_detached {
                        Self::append_or_coalesce_leaf(this, out_leaves, leaf);
                    }
                    break 'next;
                }
                let write_idx = KnaMapDestructivelyMergeWithClosureAvailableExpression_2::call(
                    &raw const process_leaf,
                    &raw mut leaf,
                    tree_detached && (*leaf).base.ref_count == 1,
                    move |l: *mut *mut LeafNode<u32, AvailableExpression>| {
                        ensure_detached();
                        if (**l).base.ref_count > 1 {
                            *l = Self::unshare_leaf(this, *l);
                        }
                    },
                );
                if write_idx == 0 {
                    ensure_detached();
                    Self::release(this, leaf as *mut TreeNodeBase<u32, AvailableExpression>);
                    break 'next;
                }
                if write_idx < old_count {
                    (*leaf).base.num_keys = write_idx as u16;
                }
                new_total_size = new_total_size.wrapping_add(write_idx);
                if tree_detached {
                    Self::append_or_coalesce_leaf(this, out_leaves, leaf);
                }
            }
            leaf_idx = leaf_idx.wrapping_add(1);
        }
        if !tree_detached {
            return;
        }
        Self::build_tree_from_leaves::<{ MAX_CHILDREN }, { MIN_KEYS }>(this, out_leaves, new_total_size);
    }

    #[inline]
    pub unsafe fn can_skip_shared_range_u32(
        first: *mut pair<u32, AvailableExpression>,
        last: *mut pair<u32, AvailableExpression>,
        merge: *mut KnownNodeAspectsMergeClosure_2,
    ) -> bool {
        let mut it = first;
        while it != last {
            let temp_val = (*it).second;
            if !KnownNodeAspectsMergeClosure_2::call(merge, (*it).first, temp_val, &raw const (*it).second) {
                return false;
            }
            it = it.add(1);
        }
        true
    }

    #[inline]
    pub unsafe fn can_skip_shared_range_const_iterator_u32(
        first: KnaMapConstIteratorAvailableExpression,
        last: KnaMapConstIteratorAvailableExpression,
        merge: *mut KnownNodeAspectsMergeClosure_2,
    ) -> bool {
        let mut it = first;
        while KnaMapConstIteratorAvailableExpression::ne(&raw const it, &raw const last) {
            let temp_val = (*KnaMapConstIteratorAvailableExpression::arrow(&raw const it)).second;
            if !KnownNodeAspectsMergeClosure_2::call(
                merge,
                (*KnaMapConstIteratorAvailableExpression::arrow(&raw const it)).first,
                temp_val,
                &raw const (*KnaMapConstIteratorAvailableExpression::arrow(&raw const it)).second,
            ) {
                return false;
            }
            KnaMapConstIteratorAvailableExpression::inc(&raw mut it);
        }
        true
    }

    #[inline]
    pub unsafe fn value_equals(a: AvailableExpression, b: AvailableExpression) -> bool { a.eq(b) }

    #[inline]
    pub unsafe fn find_child_index(node: *const InternalNode<u32, AvailableExpression, 8, 9>, k: *const u32) -> usize {
        let mut i: usize = 0;
        let count = (*node).base.num_keys as usize;
        let keys = InternalNode::keys(node);
        while i < count && *k >= *keys.add(i) {
            i += 1;
        }
        i
    }

    #[inline]
    pub unsafe fn lower_bound(leaf: *const LeafNode<u32, AvailableExpression>, k: *const u32) -> usize {
        let mut i: usize = 0;
        let count = (*leaf).base.num_keys as usize;
        let entries = LeafNode::entries(leaf);
        while i < count && (*entries.add(i)).first < *k {
            i += 1;
        }
        i
    }

    #[inline]
    pub unsafe fn find_const_iterator(this: *const Self, k: *const u32) -> KnaMapConstIteratorAvailableExpression {
        if (*this).root.is_null() {
            return {
                rt::local!(v = KnaMapConstIteratorAvailableExpression::construct());
                *v
            };
        }
        let mut curr = (*this).root as *const TreeNodeBase<u32, AvailableExpression>;
        while !(*curr).is_leaf {
            let internal = curr as *const InternalNode<u32, AvailableExpression, 8, 9>;
            curr = *(&raw const (*internal).children as *const *mut TreeNodeBase<u32, AvailableExpression>)
                .add(Self::find_child_index(internal, k));
        }
        let leaf = curr as *const LeafNode<u32, AvailableExpression>;
        let pos = Self::lower_bound(leaf, k);
        if pos < (*leaf).base.num_keys as usize && *LeafNode::key(leaf, pos) == *k {
            return {
                rt::local!(v = KnaMapConstIteratorAvailableExpression::construct_with_leaf(leaf, pos as u16));
                *v
            };
        }
        {
            rt::local!(v = KnaMapConstIteratorAvailableExpression::construct());
            *v
        }
    }

    #[inline]
    pub unsafe fn insert_into_non_full_leaf_available_expression(
        leaf: *mut LeafNode<u32, AvailableExpression>,
        pos: usize,
        k: *const u32,
        args: *mut AvailableExpression,
    ) -> *mut pair<u32, AvailableExpression> {
        // DCHECK_LT(leaf->num_keys, MAX_KEYS);
        let entries = LeafNode::entries_mut(leaf);
        let count = (*leaf).base.num_keys as usize;
        if pos < count {
            rt::new_at(entries.add(count), *entries.add(count - 1));
            let mut i = count - 1;
            while i > pos {
                pair::assign_move(entries.add(i), entries.add(i - 1));
                i -= 1;
            }
        }
        let res = rt::new_at(
            entries.add(pos),
            pair::<u32, AvailableExpression>::with_pc::<*const u32, *mut AvailableExpression, _, _>(
                PIECEWISE_CONSTRUCT,
                forward_as_tuple_with_arg::<_, tuple_1<*const u32>>(k),
                forward_as_tuple_2::<AvailableExpression, _, tuple_1_2<*mut AvailableExpression>>(args),
            ),
        );
        (*leaf).base.num_keys = (count + 1) as u16;
        res
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EraseClosure<Key, Value, const MAX_KEYS: usize = 8> {
    pub k: *const Key,
    pub _of: PhantomData<Value>,
}

impl<const MAX_KEYS: usize> EraseClosure<i32, i32, MAX_KEYS> {
    #[inline]
    pub unsafe fn call(this: *const Self, key: i32, p2: *const i32) -> bool { key == *(*this).k }
}

impl EraseClosure<TupleValueNode, *mut ValueNode> {
    #[inline]
    pub unsafe fn call(this: *const Self, key: *const TupleValueNode, p2: *const *mut ValueNode) -> bool {
        eq_i32(key, (*this).k)
    }
}

impl EraseClosure<u32, AvailableExpression> {
    #[inline]
    pub unsafe fn call(this: *const Self, key: u32, p2: *const AvailableExpression) -> bool { key == *(*this).k }
}

impl KnaMapValueNode {
    #[inline]
    pub unsafe fn remap_keys_with_combine(
        this: *mut Self,
        remap_key: impl Fn(pair<*mut ValueNode, *mut ValueNode>) -> pair<*mut ValueNode, *mut ValueNode> + Copy,
        combine: impl Fn(*mut *mut ValueNode, *mut ValueNode) + Copy,
    ) {
        if (*this).root.is_null() {
            return;
        }
        let mut any_changed = false;
        let mut begin = Self::begin(this);
        let end = Self::end(this);
        while KnaMapConstIteratorValueNodePair::ne(&raw const begin, &raw const end) {
            let parts = KnaMapConstIteratorValueNodePair::deref(&raw const begin);
            let k = &raw const (*parts).first;
            if !eq_value_node(remap_key(*k), *k) {
                any_changed = true;
                break;
            }
            KnaMapConstIteratorValueNodePair::inc(&raw mut begin);
        }
        if !any_changed {
            return;
        }
        rt::scoped!(Self, remapped = Self::new((*this).pool));
        let mut begin_2 = Self::begin(this);
        let end_2 = Self::end(this);
        while KnaMapConstIteratorValueNodePair::ne(&raw const begin_2, &raw const end_2) {
            let parts = KnaMapConstIteratorValueNodePair::deref(&raw const begin_2);
            let k = &raw const (*parts).first;
            let v = &raw const (*parts).second;
            let PairKnaMapIterator_2 { first: it, second: inserted } =
                Self::try_emplace::<*const *mut ValueNode, _, ()>(&raw mut remapped, &remap_key(*k), v);
            if !inserted {
                combine(&raw mut (*it.arrow()).second, *v);
            }
            KnaMapConstIteratorValueNodePair::inc(&raw mut begin_2);
        }
        Self::assign_move(this, &raw mut remapped);
    }

    #[inline]
    pub unsafe fn insert_impl<Args0: Copy>(
        this: *mut Self,
        k: *const pair<*mut ValueNode, *mut ValueNode>,
        args: Args0,
    ) -> PairValueNodePair
    where
        Self: InsertIntoNonFullLeafValueNodePair<pair<*mut ValueNode, *mut ValueNode>, Args0>,
    {
        if (*this).root.is_null() {
            let mut leaf = Self::alloc_leaf(this);
            let res = <Self as InsertIntoNonFullLeafValueNodePair<pair<*mut ValueNode, *mut ValueNode>, Args0>>::insert_into_non_full_leaf(leaf, 0, k, args);
            (*this).root = leaf as *mut TreeNodeBase<pair<*mut ValueNode, *mut ValueNode>, *mut ValueNode>;
            (*this).size = 1;
            return PairValueNodePair::with_u1(res, true);
        }
        rt::local!(path, [PathEntryValueNode; MAX_DEPTH]);
        let mut depth: usize = 0;
        let mut curr = (*this).root;
        while !(*curr).is_leaf {
            let internal = curr as *mut InternalNodeValueNode;
            let idx = KnaMapValueNode::find_child_index(internal, k);
            // DCHECK_LT(depth, MAX_DEPTH);
            *(path as *mut PathEntryValueNode).add(depth) =
                PathEntryValueNode { parent: internal, child_idx: idx as u16, _of: PhantomData };
            depth = depth.wrapping_add(1);
            curr = *(&raw mut (*internal).children
                as *mut *mut TreeNodeBase<pair<*mut ValueNode, *mut ValueNode>, *mut ValueNode>)
                .add(idx);
        }
        let mut leaf = curr as *mut LeafNode<pair<*mut ValueNode, *mut ValueNode>, *mut ValueNode>;
        let pos = KnaMapValueNode::lower_bound(leaf, k);
        leaf = Self::unshare_path_to_leaf(this, path as *mut PathEntryValueNode, depth, leaf);
        if pos < (*leaf).base.num_keys as usize && eq_value_node(*LeafNode::key(leaf, pos), *k) {
            return PairValueNodePair::with_u1(LeafNode::entries_mut(leaf).add(pos), false);
        }
        (*this).size = (*this).size.wrapping_add(1);
        if (*leaf).base.num_keys < 8 {
            return PairValueNodePair::with_u1(<Self as InsertIntoNonFullLeafValueNodePair<pair<*mut ValueNode, *mut ValueNode>, Args0>>::insert_into_non_full_leaf(leaf, pos, k, args), true);
        }
        // Split full leaf into `leaf` (left) and `right`.
        let right = Self::alloc_leaf(this);
        let left_entries = LeafNode::entries_mut(leaf);
        let right_entries = LeafNode::entries_mut(right);
        let inserted_ptr: *mut pair<pair<*mut ValueNode, *mut ValueNode>, *mut ValueNode> = if pos <= MIN_KEYS {
            for i in 0..MIN_KEYS {
                rt::new_at(right_entries.add(i), *left_entries.add(MIN_KEYS.wrapping_add(i)));
            }
            (*right).base.num_keys = MIN_KEYS as u16;
            (*leaf).base.num_keys = MIN_KEYS as u16;
            <Self as InsertIntoNonFullLeafValueNodePair<pair<*mut ValueNode, *mut ValueNode>, Args0>>::insert_into_non_full_leaf(leaf, pos, k, args)
        } else {
            let split = MIN_KEYS + 1;
            let right_initial: usize = 8 - (MIN_KEYS + 1);
            for i in 0..right_initial {
                rt::new_at(right_entries.add(i), *left_entries.add(split.wrapping_add(i)));
            }
            (*leaf).base.num_keys = split as u16;
            (*right).base.num_keys = right_initial as u16;
            <Self as InsertIntoNonFullLeafValueNodePair<pair<*mut ValueNode, *mut ValueNode>, Args0>>::insert_into_non_full_leaf(right, pos.wrapping_sub(split), k, args)
        };
        let mut up_key = *LeafNode::key(right, 0);
        let mut up_child = right as *mut TreeNodeBase<pair<*mut ValueNode, *mut ValueNode>, *mut ValueNode>;
        let mut d = (depth as i32).wrapping_sub(1);
        while d >= 0 {
            {
                let parent = (*(path as *mut PathEntryValueNode).offset(d as isize)).parent;
                let idx = (*(path as *mut PathEntryValueNode).offset(d as isize)).child_idx as usize;
                let p_count = (*parent).base.num_keys as usize;
                if p_count < 8 {
                    let p_keys = InternalNodeValueNode::keys_mut(parent);
                    let mut i = p_count;
                    while i > idx {
                        Self::set_key(parent, i, *p_keys.add(i - 1));
                        *(&raw mut (*parent).children
                            as *mut *mut TreeNodeBase<pair<*mut ValueNode, *mut ValueNode>, *mut ValueNode>)
                            .add(i.wrapping_add(1)) = *(&raw mut (*parent).children
                            as *mut *mut TreeNodeBase<pair<*mut ValueNode, *mut ValueNode>, *mut ValueNode>)
                            .add(i);
                        i -= 1;
                    }
                    Self::set_key(parent, idx, up_key);
                    *(&raw mut (*parent).children
                        as *mut *mut TreeNodeBase<pair<*mut ValueNode, *mut ValueNode>, *mut ValueNode>)
                        .add(idx + 1) = up_child;
                    (*parent).base.num_keys = (p_count + 1) as u16;
                    return PairValueNodePair::with_u1(inserted_ptr, true);
                }
                // Split full InternalNode `parent`.
                rt::local!(tmp_keys_buf, rt::Align8<[i8; 144]>);
                let tmp_keys = launder(&raw mut (*tmp_keys_buf).0 as *mut pair<*mut ValueNode, *mut ValueNode>);
                rt::local!(tmp_children, [*mut TreeNodeBase<pair<*mut ValueNode, *mut ValueNode>, *mut ValueNode>; 10]);
                let p_keys = InternalNodeValueNode::keys_mut(parent) as *const pair<*mut ValueNode, *mut ValueNode>;
                for i in 0..idx {
                    rt::new_at(tmp_keys.add(i), *p_keys.add(i));
                    *(tmp_children as *mut *mut TreeNodeBase<pair<*mut ValueNode, *mut ValueNode>, *mut ValueNode>)
                        .add(i) = *(&raw mut (*parent).children
                        as *mut *mut TreeNodeBase<pair<*mut ValueNode, *mut ValueNode>, *mut ValueNode>)
                        .add(i);
                }
                *(tmp_children as *mut *mut TreeNodeBase<pair<*mut ValueNode, *mut ValueNode>, *mut ValueNode>)
                    .add(idx) = *(&raw mut (*parent).children
                    as *mut *mut TreeNodeBase<pair<*mut ValueNode, *mut ValueNode>, *mut ValueNode>)
                    .add(idx);
                rt::new_at(tmp_keys.add(idx), up_key);
                *(tmp_children as *mut *mut TreeNodeBase<pair<*mut ValueNode, *mut ValueNode>, *mut ValueNode>)
                    .add(idx + 1) = up_child;
                for i in idx..8 {
                    rt::new_at(tmp_keys.add(i + 1), *p_keys.add(i));
                    *(tmp_children as *mut *mut TreeNodeBase<pair<*mut ValueNode, *mut ValueNode>, *mut ValueNode>)
                        .add(i.wrapping_add(2)) = *(&raw mut (*parent).children
                        as *mut *mut TreeNodeBase<pair<*mut ValueNode, *mut ValueNode>, *mut ValueNode>)
                        .add(i + 1);
                }
                (*parent).base.num_keys = MIN_KEYS as u16;
                for i in 0..MIN_KEYS {
                    Self::set_key(parent, i, *tmp_keys.add(i));
                    *(&raw mut (*parent).children
                        as *mut *mut TreeNodeBase<pair<*mut ValueNode, *mut ValueNode>, *mut ValueNode>)
                        .add(i) = *(tmp_children
                        as *mut *mut TreeNodeBase<pair<*mut ValueNode, *mut ValueNode>, *mut ValueNode>)
                        .add(i);
                }
                (*parent).children[MIN_KEYS] = (*tmp_children)[MIN_KEYS];
                let right_internal = Self::alloc_internal(this);
                (*right_internal).base.num_keys = MIN_KEYS as u16;
                for i in 0..MIN_KEYS {
                    Self::set_key(right_internal, i, *tmp_keys.add((MIN_KEYS + 1).wrapping_add(i)));
                    *(&raw mut (*right_internal).children
                        as *mut *mut TreeNodeBase<pair<*mut ValueNode, *mut ValueNode>, *mut ValueNode>)
                        .add(i) = *(tmp_children
                        as *mut *mut TreeNodeBase<pair<*mut ValueNode, *mut ValueNode>, *mut ValueNode>)
                        .add((MIN_KEYS + 1).wrapping_add(i));
                }
                (*right_internal).children[MIN_KEYS] = (*tmp_children)[8 + 1];
                pair::assign(&raw mut up_key, tmp_keys.add(MIN_KEYS));
                up_child = right_internal as *mut TreeNodeBase<pair<*mut ValueNode, *mut ValueNode>, *mut ValueNode>;
            }
            d -= 1;
        }
        check_lt!(depth.wrapping_add(1));
        let new_root = Self::alloc_internal(this);
        (*new_root).base.num_keys = 1;
        Self::set_key(new_root, 0, up_key);
        (*new_root).children[0] = (*this).root;
        (*new_root).children[1] = up_child;
        (*this).root = new_root as *mut TreeNodeBase<pair<*mut ValueNode, *mut ValueNode>, *mut ValueNode>;
        PairValueNodePair::with_u1(inserted_ptr, true)
    }
}

impl KnaMap<TupleValueNode, *mut ValueNode, 8, 9> {
    #[inline]
    pub unsafe fn remap_keys_with_combine(
        this: *mut Self,
        remap_key: impl Fn(*const TupleValueNode) -> TupleValueNode + Copy,
        combine: impl Fn(*mut *mut ValueNode, *mut ValueNode) + Copy,
    ) {
        if (*this).root.is_null() {
            return;
        }
        let mut any_changed = false;
        let mut begin = Self::begin(this);
        let end = Self::end(this);
        while KnaMapConstIteratorValueNodeTuple::ne(&raw const begin, &raw const end) {
            let parts = KnaMapConstIteratorValueNodeTuple::deref(&raw const begin);
            let k = &raw const (*parts).first;
            if !eq_i32(&remap_key(k), k) {
                any_changed = true;
                break;
            }
            KnaMapConstIteratorValueNodeTuple::inc(&raw mut begin);
        }
        if !any_changed {
            return;
        }
        rt::scoped!(Self, remapped = Self::new((*this).pool));
        let mut begin_2 = Self::begin(this);
        let end_2 = Self::end(this);
        while KnaMapConstIteratorValueNodeTuple::ne(&raw const begin_2, &raw const end_2) {
            let parts = KnaMapConstIteratorValueNodeTuple::deref(&raw const begin_2);
            let k = &raw const (*parts).first;
            let v = &raw const (*parts).second;
            let pair { first: it, second: inserted } =
                Self::try_emplace::<*const *mut ValueNode, _, ()>(&raw mut remapped, &remap_key(k), v);
            if !inserted {
                combine(&raw mut (*it.arrow()).second, *v);
            }
            KnaMapConstIteratorValueNodeTuple::inc(&raw mut begin_2);
        }
        Self::assign_move(this, &raw mut remapped);
    }

    #[inline]
    pub unsafe fn destructively_merge_with<MergeFunc: Copy>(
        this: *mut Self,
        rhs: *const Self,
        merge: *mut MergeFunc,
        keep_lhs_only: *mut NeverKeepLhsOnly,
    ) where
        MergeFunc: CallWithKey,
    {
        // DCHECK_NE(this, &rhs);
        // DCHECK_EQ(pool->zone, rhs.pool->zone);
        if (*this).root.is_null() {
            return;
        }
        if (*rhs).root.is_null() {
            Self::clear(this);
            return;
        }
        if Self::is_shared_with(this, rhs)
            && Self::can_skip_shared_range::<true, _, _>(Self::begin(this), Self::end(this), merge)
        {
            return;
        }
        let mut rhs_it = Self::begin(rhs);
        let mut rhs_end = Self::end(rhs);
        let mut eval_entry = KnaMapDestructivelyMergeWithClosure_2::<
            TupleValueNode,
            *mut ValueNode,
            8,
            MergeFunc,
            NeverKeepLhsOnly,
            MergeFunc,
        > {
            merge,
            _of: PhantomData,
        };
        let process_leaf = KnaMapDestructivelyMergeWithClosure::<
            TupleValueNode,
            *mut ValueNode,
            8,
            MergeFunc,
            NeverKeepLhsOnly,
            LeafNode<TupleValueNode, *mut ValueNode>,
            MergeFunc,
            NeverKeepLhsOnly,
            9,
        > {
            rhs_it: &raw mut rhs_it,
            rhs_end: &raw mut rhs_end,
            eval_entry: &raw mut eval_entry,
            keep_lhs_only,
            _of: PhantomData,
        };
        if (*(*this).root).is_leaf {
            let mut leaf = (*this).root as *mut LeafNode<TupleValueNode, *mut ValueNode>;
            let old_count = (*leaf).base.num_keys as usize;
            let write_idx = KnaMapDestructivelyMergeWithClosure::<
                TupleValueNode,
                *mut ValueNode,
                8,
                MergeFunc,
                NeverKeepLhsOnly,
                LeafNode<TupleValueNode, *mut ValueNode>,
                MergeFunc,
                NeverKeepLhsOnly,
                9,
            >::call(
                &raw const process_leaf,
                &raw mut leaf,
                (*leaf).base.ref_count == 1,
                move |l: *mut *mut LeafNode<TupleValueNode, *mut ValueNode>| {
                    *l = Self::unshare_leaf(this, *l);
                    (*this).root = *l as *mut TreeNodeBase<TupleValueNode, *mut ValueNode>;
                },
            );
            if write_idx == old_count {
                return;
            }
            if write_idx == 0 {
                Self::release(this, (*this).root);
                (*this).root = ptr::null_mut();
                (*this).size = 0;
                return;
            }
            (*leaf).base.num_keys = write_idx as u16;
            (*this).size = write_idx as u32;
            return;
        }
        rt::object!(
            SmallVector<*mut LeafNode<TupleValueNode, *mut ValueNode>, 64>,
            old_leaves =
                <SmallVector<*mut LeafNode<TupleValueNode, *mut ValueNode>, 64>>::construct::<{ INLINE_SIZE_64 }>()
        );
        Self::collect_leaves((*this).root, old_leaves);
        rt::object!(
            SmallVector<*mut LeafNode<TupleValueNode, *mut ValueNode>, 64>,
            out_leaves =
                <SmallVector<*mut LeafNode<TupleValueNode, *mut ValueNode>, 64>>::construct::<{ INLINE_SIZE_64 }>()
        );
        let mut tree_detached = false;
        let mut leaf_idx: usize = 0;
        let ensure_detached = {
            let tree_detached = &raw mut tree_detached;
            let leaf_idx = &raw const leaf_idx;
            move || {
                if *tree_detached {
                    return;
                }
                *tree_detached = true;
                for l in rt::values(SmallVector::begin_mut(old_leaves), SmallVector::end_mut(old_leaves)) {
                    Self::add_ref(l as *mut TreeNodeBase<TupleValueNode, *mut ValueNode>);
                }
                Self::release(this, (*this).root);
                (*this).root = ptr::null_mut();
                SmallVector::reserve(out_leaves, SmallVector::size(old_leaves));
                let mut j: usize = 0;
                while j < *leaf_idx {
                    SmallVector::push_back(out_leaves, *SmallVector::index_mut(old_leaves, j));
                    j += 1;
                }
            }
        };
        let mut new_total_size: usize = 0;
        while leaf_idx < SmallVector::size(old_leaves) {
            'next: {
                let mut leaf = *SmallVector::index_mut(old_leaves, leaf_idx);
                let old_count = (*leaf).base.num_keys as usize;
                let first_k = LeafNode::key(leaf, 0);
                while KnaMapConstIteratorValueNodeTuple::ne(&raw const rhs_it, &raw const rhs_end)
                    && lt_strong_ordering_2(
                        cmp_value_node(
                            &raw const (*KnaMapConstIteratorValueNodeTuple::arrow(&raw const rhs_it)).first,
                            first_k,
                        ),
                        CmpUnspecifiedParam { _empty: 0 },
                    )
                {
                    KnaMapConstIteratorValueNodeTuple::inc(&raw mut rhs_it);
                }
                if KnaMapConstIteratorValueNodeTuple::ne(&raw const rhs_it, &raw const rhs_end)
                    && KnaMapConstIteratorValueNodeTuple::current_leaf(&raw const rhs_it)
                        == leaf as *const LeafNode<TupleValueNode, *mut ValueNode>
                    && Self::can_skip_shared_range::<true, _, _>(
                        LeafNode::entries_mut(leaf),
                        LeafNode::entries_mut(leaf).add(old_count),
                        merge,
                    )
                {
                    // DCHECK_EQ(rhs_it.current_index(), 0);
                    KnaMapConstIteratorValueNodeTuple::skip_current_leaf(&raw mut rhs_it);
                    new_total_size = new_total_size.wrapping_add(old_count);
                    if tree_detached {
                        Self::append_or_coalesce_leaf_2(this, out_leaves, leaf);
                    }
                    break 'next;
                }
                let write_idx = KnaMapDestructivelyMergeWithClosure::<
                    TupleValueNode,
                    *mut ValueNode,
                    8,
                    MergeFunc,
                    NeverKeepLhsOnly,
                    LeafNode<TupleValueNode, *mut ValueNode>,
                    MergeFunc,
                    NeverKeepLhsOnly,
                    9,
                >::call(
                    &raw const process_leaf,
                    &raw mut leaf,
                    tree_detached && (*leaf).base.ref_count == 1,
                    move |l: *mut *mut LeafNode<TupleValueNode, *mut ValueNode>| {
                        ensure_detached();
                        if (**l).base.ref_count > 1 {
                            *l = Self::unshare_leaf(this, *l);
                        }
                    },
                );
                if write_idx == 0 {
                    ensure_detached();
                    Self::release(this, leaf as *mut TreeNodeBase<TupleValueNode, *mut ValueNode>);
                    break 'next;
                }
                if write_idx < old_count {
                    (*leaf).base.num_keys = write_idx as u16;
                }
                new_total_size = new_total_size.wrapping_add(write_idx);
                if tree_detached {
                    Self::append_or_coalesce_leaf_2(this, out_leaves, leaf);
                }
            }
            leaf_idx = leaf_idx.wrapping_add(1);
        }
        if !tree_detached {
            return;
        }
        Self::build_tree_from_leaves::<{ MAX_CHILDREN }, { MIN_KEYS }>(this, out_leaves, new_total_size);
    }
}

impl KnaMap<*mut ValueNode, *mut ValueNode, 8, 9> {
    #[inline]
    pub unsafe fn remap_keys_with_combine<T: Copy>(
        this: *mut Self,
        remap_key: *mut T,
        combine: impl Fn(*mut *mut ValueNode, *mut ValueNode) + Copy,
    ) where
        T: Call,
    {
        if (*this).root.is_null() {
            return;
        }
        let mut any_changed = false;
        let mut begin = Self::begin(this);
        let end = Self::end(this);
        while KnaMapConstIteratorValueNode::ne(&raw const begin, &raw const end) {
            let parts = KnaMapConstIteratorValueNode::deref(&raw const begin);
            let k = &raw const (*parts).first;
            if <T as Call>::call(remap_key, *k) != *k {
                any_changed = true;
                break;
            }
            KnaMapConstIteratorValueNode::inc(&raw mut begin);
        }
        if !any_changed {
            return;
        }
        rt::scoped!(Self, remapped = Self::new((*this).pool));
        let mut begin_2 = Self::begin(this);
        let end_2 = Self::end(this);
        while KnaMapConstIteratorValueNode::ne(&raw const begin_2, &raw const end_2) {
            let parts = KnaMapConstIteratorValueNode::deref(&raw const begin_2);
            let k = &raw const (*parts).first;
            let v = &raw const (*parts).second;
            let pair { first: it, second: inserted } =
                Self::try_emplace::<*const *mut ValueNode, _, tuple_1<*const *mut ValueNode>>(
                    &raw mut remapped,
                    &<T as Call>::call(remap_key, *k),
                    v,
                );
            if !inserted {
                combine(&raw mut (*it.arrow()).second, *v);
            }
            KnaMapConstIteratorValueNode::inc(&raw mut begin_2);
        }
        Self::assign_move(this, &raw mut remapped);
    }

    #[inline]
    pub unsafe fn remap_keys_ref<T: Copy>(this: *mut Self, remap_key: *mut T)
    where
        T: Call,
    {
        Self::remap_keys_with_combine(this, remap_key, |dst: *mut *mut ValueNode, src: *mut ValueNode| {
            *dst = src;
        });
    }
}

impl KnaMapPropertyKey {
    #[inline]
    pub unsafe fn erase_if_2<Pred: Copy>(this: *mut Self, pred: *mut Pred) -> usize
    where
        Pred: CallWithValue<PropertyKey, KnaMap<*mut ValueNode, *mut ValueNode, 8, 9>>,
    {
        if (*this).root.is_null() {
            return 0;
        }
        let process_leaf = KnaMapEraseIfClosure::<PropertyKey, KnaMap<*mut ValueNode, *mut ValueNode, 8, 9>, 8, Pred> {
            pred,
            _of: PhantomData,
        };
        if (*(*this).root).is_leaf {
            let mut leaf = (*this).root as *mut LeafNodePropertyKey;
            let old_count = (*leaf).base.num_keys as usize;
            let write_idx =
                KnaMapEraseIfClosure::<PropertyKey, KnaMap<*mut ValueNode, *mut ValueNode, 8, 9>, 8, Pred>::call(
                    &raw const process_leaf,
                    &raw mut leaf,
                    (*leaf).base.ref_count == 1,
                    move |l: *mut *mut LeafNodePropertyKey| {
                        *l = Self::unshare_leaf_2(this, *l);
                        (*this).root = *l as *mut TreeNodeBasePropertyKey;
                    },
                );
            let erased = old_count.wrapping_sub(write_idx);
            if erased == 0 {
                return 0;
            }
            if write_idx == 0 {
                Self::release_2(this, (*this).root);
                (*this).root = ptr::null_mut();
                (*this).size = 0;
                return erased;
            }
            for i in write_idx..old_count {
                PairPropertyKey::destroy::<(), 0>(LeafNodePropertyKey::entries_mut(leaf).add(i));
            }
            (*leaf).base.num_keys = write_idx as u16;
            (*this).size = (*this).size.wrapping_sub(erased as u32);
            return erased;
        }
        rt::object!(
            SmallVector<*mut LeafNodePropertyKey, 64>,
            old_leaves = <SmallVector<*mut LeafNodePropertyKey, 64>>::construct::<{ INLINE_SIZE_64 }>()
        );
        Self::collect_leaves((*this).root, old_leaves);
        rt::object!(
            SmallVector<*mut LeafNodePropertyKey, 64>,
            out_leaves = <SmallVector<*mut LeafNodePropertyKey, 64>>::construct::<{ INLINE_SIZE_64 }>()
        );
        let mut tree_detached = false;
        let mut leaf_idx: usize = 0;
        // Transfers ownership of all leaves from the internal tree to `old_leaves`
        // on the first mutation/erasure: increments each leaf's ref_count before
        // releasing `root` (which drops the internal nodes' references), so leaves
        // exclusively owned by `*this` end up with `ref_count == 1`.
        let ensure_detached = {
            let tree_detached = &raw mut tree_detached;
            let leaf_idx = &raw const leaf_idx;
            move || {
                if *tree_detached {
                    return;
                }
                *tree_detached = true;
                for l in rt::values(SmallVector::begin_mut(old_leaves), SmallVector::end_mut(old_leaves)) {
                    Self::add_ref(l as *mut TreeNodeBasePropertyKey);
                }
                Self::release_2(this, (*this).root);
                (*this).root = ptr::null_mut();
                SmallVector::reserve(out_leaves, SmallVector::size(old_leaves));
                let mut j: usize = 0;
                while j < *leaf_idx {
                    SmallVector::push_back(out_leaves, *SmallVector::index_mut(old_leaves, j));
                    j += 1;
                }
            }
        };
        let old_total_size = (*this).size as usize;
        let mut new_total_size: usize = 0;
        while leaf_idx < SmallVector::size(old_leaves) {
            'next: {
                let mut leaf = *SmallVector::index_mut(old_leaves, leaf_idx);
                let old_count = (*leaf).base.num_keys as usize;
                let write_idx =
                    KnaMapEraseIfClosure::<PropertyKey, KnaMap<*mut ValueNode, *mut ValueNode, 8, 9>, 8, Pred>::call(
                        &raw const process_leaf,
                        &raw mut leaf,
                        tree_detached && (*leaf).base.ref_count == 1,
                        move |l: *mut *mut LeafNodePropertyKey| {
                            ensure_detached();
                            if (**l).base.ref_count > 1 {
                                *l = Self::unshare_leaf_2(this, *l);
                            }
                        },
                    );
                if write_idx == 0 {
                    ensure_detached();
                    Self::release_2(this, leaf as *mut TreeNodeBasePropertyKey);
                    break 'next;
                }
                if write_idx < old_count {
                    for i in write_idx..old_count {
                        PairPropertyKey::destroy::<(), 0>(LeafNodePropertyKey::entries_mut(leaf).add(i));
                    }
                    (*leaf).base.num_keys = write_idx as u16;
                }
                new_total_size = new_total_size.wrapping_add(write_idx);
                if tree_detached {
                    Self::append_or_coalesce_leaf_3::<{ MIN_KEYS }>(this, out_leaves, leaf);
                }
            }
            leaf_idx = leaf_idx.wrapping_add(1);
        }
        if !tree_detached {
            return 0;
        }
        Self::build_tree_from_leaves::<{ MAX_CHILDREN }, { MIN_KEYS }>(this, out_leaves, new_total_size);
        old_total_size.wrapping_sub(new_total_size)
    }

    #[inline]
    pub unsafe fn destructively_merge_with<T: Copy>(
        this: *mut Self,
        rhs: *const Self,
        merge: *mut T,
        keep_lhs_only: *mut NeverKeepLhsOnly,
    ) where
        T: CallI32<
                PropertyKey,
                *mut KnaMap<*mut ValueNode, *mut ValueNode, 8, 9>,
                *const KnaMap<*mut ValueNode, *mut ValueNode, 8, 9>,
            >,
    {
        // DCHECK_NE(this, &rhs);
        // DCHECK_EQ(pool->zone, rhs.pool->zone);
        if (*this).root.is_null() {
            return;
        }
        if (*rhs).root.is_null() {
            Self::clear(this);
            return;
        }
        if Self::is_shared_with(this, rhs)
            && Self::can_skip_shared_range_2_const_iterators(Self::begin(this), Self::end(this), merge)
        {
            return;
        }
        let mut rhs_it = Self::begin(rhs);
        let mut rhs_end = Self::end(rhs);
        let mut eval_entry = KnaMapDestructivelyMergeWithClosure_2::<
            PropertyKey,
            KnaMap<*mut ValueNode, *mut ValueNode, 8, 9>,
            8,
            *mut T,
            NeverKeepLhsOnly,
            T,
        > {
            merge,
            _of: PhantomData,
        };
        let process_leaf = KnaMapDestructivelyMergeWithClosure::<
            PropertyKey,
            KnaMap<*mut ValueNode, *mut ValueNode, 8, 9>,
            8,
            *mut T,
            NeverKeepLhsOnly,
            LeafNodePropertyKey,
            T,
            NeverKeepLhsOnly,
            9,
        > {
            rhs_it: &raw mut rhs_it,
            rhs_end: &raw mut rhs_end,
            eval_entry: &raw mut eval_entry,
            keep_lhs_only,
            _of: PhantomData,
        };
        if (*(*this).root).is_leaf {
            let mut leaf = (*this).root as *mut LeafNodePropertyKey;
            let old_count = (*leaf).base.num_keys as usize;
            let write_idx = KnaMapDestructivelyMergeWithClosure::<
                PropertyKey,
                KnaMap<*mut ValueNode, *mut ValueNode, 8, 9>,
                8,
                *mut T,
                NeverKeepLhsOnly,
                LeafNodePropertyKey,
                T,
                NeverKeepLhsOnly,
                9,
            >::call(
                &raw const process_leaf,
                &raw mut leaf,
                (*leaf).base.ref_count == 1,
                move |l: *mut *mut LeafNodePropertyKey| {
                    *l = Self::unshare_leaf_2(this, *l);
                    (*this).root = *l as *mut TreeNodeBasePropertyKey;
                },
            );
            if write_idx == old_count {
                return;
            }
            if write_idx == 0 {
                Self::release_2(this, (*this).root);
                (*this).root = ptr::null_mut();
                (*this).size = 0;
                return;
            }
            for i in write_idx..old_count {
                PairPropertyKey::destroy::<(), 0>(LeafNodePropertyKey::entries_mut(leaf).add(i));
            }
            (*leaf).base.num_keys = write_idx as u16;
            (*this).size = write_idx as u32;
            return;
        }
        rt::object!(
            SmallVector<*mut LeafNodePropertyKey, 64>,
            old_leaves = <SmallVector<*mut LeafNodePropertyKey, 64>>::construct::<{ INLINE_SIZE_64 }>()
        );
        Self::collect_leaves((*this).root, old_leaves);
        rt::object!(
            SmallVector<*mut LeafNodePropertyKey, 64>,
            out_leaves = <SmallVector<*mut LeafNodePropertyKey, 64>>::construct::<{ INLINE_SIZE_64 }>()
        );
        let mut tree_detached = false;
        let mut leaf_idx: usize = 0;
        let ensure_detached = {
            let tree_detached = &raw mut tree_detached;
            let leaf_idx = &raw const leaf_idx;
            move || {
                if *tree_detached {
                    return;
                }
                *tree_detached = true;
                for l in rt::values(SmallVector::begin_mut(old_leaves), SmallVector::end_mut(old_leaves)) {
                    Self::add_ref(l as *mut TreeNodeBasePropertyKey);
                }
                Self::release_2(this, (*this).root);
                (*this).root = ptr::null_mut();
                SmallVector::reserve(out_leaves, SmallVector::size(old_leaves));
                let mut j: usize = 0;
                while j < *leaf_idx {
                    SmallVector::push_back(out_leaves, *SmallVector::index_mut(old_leaves, j));
                    j += 1;
                }
            }
        };
        let mut new_total_size: usize = 0;
        while leaf_idx < SmallVector::size(old_leaves) {
            'next: {
                let mut leaf = *SmallVector::index_mut(old_leaves, leaf_idx);
                let old_count = (*leaf).base.num_keys as usize;
                let first_k = LeafNodePropertyKey::key(leaf, 0);
                while KnaMapConstIteratorValueNodeKnaMap::ne(&raw const rhs_it, &raw const rhs_end)
                    && (*KnaMapConstIteratorValueNodeKnaMap::arrow(&raw const rhs_it)).first.lt(*first_k)
                {
                    KnaMapConstIteratorValueNodeKnaMap::inc(&raw mut rhs_it);
                }
                if KnaMapConstIteratorValueNodeKnaMap::ne(&raw const rhs_it, &raw const rhs_end)
                    && KnaMapConstIteratorValueNodeKnaMap::current_leaf(&raw const rhs_it)
                        == leaf as *const LeafNodePropertyKey
                    && Self::can_skip_shared_range_pair_ptr(
                        LeafNodePropertyKey::entries_mut(leaf),
                        LeafNodePropertyKey::entries_mut(leaf).add(old_count),
                        merge,
                    )
                {
                    // DCHECK_EQ(rhs_it.current_index(), 0);
                    KnaMapConstIteratorValueNodeKnaMap::skip_current_leaf(&raw mut rhs_it);
                    new_total_size = new_total_size.wrapping_add(old_count);
                    if tree_detached {
                        Self::append_or_coalesce_leaf_3::<{ MIN_KEYS }>(this, out_leaves, leaf);
                    }
                    break 'next;
                }
                let write_idx = KnaMapDestructivelyMergeWithClosure::<
                    PropertyKey,
                    KnaMap<*mut ValueNode, *mut ValueNode, 8, 9>,
                    8,
                    *mut T,
                    NeverKeepLhsOnly,
                    LeafNodePropertyKey,
                    T,
                    NeverKeepLhsOnly,
                    9,
                >::call(
                    &raw const process_leaf,
                    &raw mut leaf,
                    tree_detached && (*leaf).base.ref_count == 1,
                    move |l: *mut *mut LeafNodePropertyKey| {
                        ensure_detached();
                        if (**l).base.ref_count > 1 {
                            *l = Self::unshare_leaf_2(this, *l);
                        }
                    },
                );
                if write_idx == 0 {
                    ensure_detached();
                    Self::release_2(this, leaf as *mut TreeNodeBasePropertyKey);
                    break 'next;
                }
                if write_idx < old_count {
                    for i in write_idx..old_count {
                        PairPropertyKey::destroy::<(), 0>(LeafNodePropertyKey::entries_mut(leaf).add(i));
                    }
                    (*leaf).base.num_keys = write_idx as u16;
                }
                new_total_size = new_total_size.wrapping_add(write_idx);
                if tree_detached {
                    Self::append_or_coalesce_leaf_3::<{ MIN_KEYS }>(this, out_leaves, leaf);
                }
            }
            leaf_idx = leaf_idx.wrapping_add(1);
        }
        if !tree_detached {
            return;
        }
        Self::build_tree_from_leaves::<{ MAX_CHILDREN }, { MIN_KEYS }>(this, out_leaves, new_total_size);
    }

    #[inline]
    pub unsafe fn mutate_values_rec(
        this: *mut Self,
        curr: *mut TreeNodeBasePropertyKey,
        path: *mut PathEntryPropertyKey,
        depth: usize,
        mut path_unshared: bool,
        fn_: impl Fn(PropertyKey, *mut KnaMap<*mut ValueNode, *mut ValueNode, 8, 9>) + Copy,
    ) {
        if (*curr).is_leaf {
            let mut leaf = curr as *mut LeafNodePropertyKey;
            let mut unshared = path_unshared && (*leaf).base.ref_count == 1;
            let mut i: usize = 0;
            let n = (*leaf).base.num_keys as usize;
            while i < n {
                'next: {
                    if !unshared {
                        rt::scoped!(
                            KnaMap<*mut ValueNode, *mut ValueNode, 8, 9>,
                            temp_val = KnaMap::new_copy(LeafNodePropertyKey::value(leaf, i))
                        );
                        fn_(*LeafNodePropertyKey::key(leaf, i), &raw mut temp_val);
                        if Self::value_equals_kna_map(&raw const temp_val, LeafNodePropertyKey::value(leaf, i)) {
                            break 'next;
                        }
                        leaf = Self::unshare_path_to_leaf(this, path, depth, leaf);
                        unshared = true;
                        KnaMap::assign_move(LeafNodePropertyKey::value(leaf, i), &raw mut temp_val);
                        break 'next;
                    }
                    fn_(*LeafNodePropertyKey::key(leaf, i), LeafNodePropertyKey::value(leaf, i));
                }
                i += 1;
            }
            return;
        }
        // DCHECK_LT(depth, MAX_DEPTH);
        let mut internal = curr as *mut InternalNodePropertyKey;
        let count = (*internal).base.num_keys as usize;
        let mut i: usize = 0;
        while i <= count {
            *path.add(depth) = PathEntryPropertyKey { parent: internal, child_idx: i as u16, _of: PhantomData };
            Self::mutate_values_rec(
                this,
                *(&raw mut (*internal).children as *mut *mut TreeNodeBasePropertyKey).add(i),
                path,
                depth.wrapping_add(1),
                path_unshared && (*internal).base.ref_count == 1,
                fn_,
            );
            // Reload `internal` in case a descendant unshared the path; if so, the
            // path down to `internal` is now exclusively owned (`ref_count == 1`).
            if (*path.add(depth)).parent != internal {
                internal = (*path.add(depth)).parent;
                path_unshared = true;
            }
            i += 1;
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct KnaMapEraseIfClosure<Key, Value, const MAX_KEYS: usize, Pred> {
    pub pred: *mut Pred,
    pub _of: PhantomData<(Key, Value)>,
}

impl KnaMapEraseIfClosureI32_4 {
    #[inline]
    pub unsafe fn call_2(
        this: *const Self,
        leaf: *mut *mut LeafNode_2<i32, i32, 4>,
        mut unshared: bool,
        unshare_fn: impl Fn(*mut *mut LeafNode_2<i32, i32, 4>) + Copy,
    ) -> usize {
        let old_count = (**leaf).base.num_keys as usize;
        let mut write_idx: usize = 0;
        for i in 0..old_count {
            if !unshared {
                if EraseClosure::<i32, i32, 4>::call(
                    (*this).pred,
                    *LeafNode_2::key(*leaf, i),
                    LeafNode_2::value(*leaf, i),
                ) {
                    continue;
                }
                if write_idx == i {
                    write_idx += 1;
                    continue;
                }
                unshare_fn(leaf);
                unshared = true;
                pair::assign_move(LeafNode_2::entries_mut(*leaf).add(write_idx), LeafNode_2::entries_mut(*leaf).add(i));
                write_idx = write_idx.wrapping_add(1);
                continue;
            }
            if !EraseClosure::<i32, i32, 4>::call((*this).pred, *LeafNode_2::key(*leaf, i), LeafNode_2::value(*leaf, i))
            {
                if write_idx != i {
                    pair::assign_move(
                        LeafNode_2::entries_mut(*leaf).add(write_idx),
                        LeafNode_2::entries_mut(*leaf).add(i),
                    );
                }
                write_idx = write_idx.wrapping_add(1);
            }
        }
        if !unshared && write_idx > 0 && write_idx < old_count {
            unshare_fn(leaf);
        }
        write_idx
    }
}

impl<Pred: Copy> KnaMapEraseIfClosure<i32, i32, 4, Pred> {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        leaf: *mut *mut LeafNode_2<i32, i32, 4>,
        mut unshared: bool,
        unshare_fn: impl Fn(*mut *mut LeafNode_2<i32, i32, 4>) + Copy,
    ) -> usize
    where
        Pred: CallWithValue<*const i32, i32>,
    {
        let old_count = (**leaf).base.num_keys as usize;
        let mut write_idx: usize = 0;
        for i in 0..old_count {
            if !unshared {
                let mut temp_val = *LeafNode_2::value(*leaf, i);
                if <Pred as CallWithValue<*const i32, i32>>::call(
                    (*this).pred,
                    LeafNode_2::key(*leaf, i),
                    &raw mut temp_val,
                ) {
                    continue;
                }
                if write_idx == i && KnaMap_2::<i32, i32, 4, 5>::value_equals(temp_val, *LeafNode_2::value(*leaf, i)) {
                    write_idx += 1;
                    continue;
                }
                unshare_fn(leaf);
                unshared = true;
                if write_idx != i {
                    (*LeafNode_2::entries_mut(*leaf).add(write_idx)).first = *LeafNode_2::key(*leaf, i);
                }
                *LeafNode_2::value(*leaf, {
                    let v = write_idx;
                    write_idx = v.wrapping_add(1);
                    v
                }) = temp_val;
                continue;
            }
            if !<Pred as CallWithValue<*const i32, i32>>::call(
                (*this).pred,
                LeafNode_2::key(*leaf, i),
                LeafNode_2::value(*leaf, i),
            ) {
                if write_idx != i {
                    pair::assign_move(
                        LeafNode_2::entries_mut(*leaf).add(write_idx),
                        LeafNode_2::entries_mut(*leaf).add(i),
                    );
                }
                write_idx = write_idx.wrapping_add(1);
            }
        }
        if !unshared && write_idx > 0 && write_idx < old_count {
            unshare_fn(leaf);
        }
        write_idx
    }
}

#[cfg(feature = "unittests")]
impl KnaMapEraseIfClosure<i32, i32, 4, KnaMapTestRunRandomizedDifferentialAgainstStdMapClosure4> {
    #[inline]
    pub unsafe fn call_2(
        this: *const Self,
        leaf: *mut *mut LeafNode_2<i32, i32, 4>,
        mut unshared: bool,
        unshare_fn: impl Fn(*mut *mut LeafNode_2<i32, i32, 4>) + Copy,
    ) -> usize {
        let old_count = (**leaf).base.num_keys as usize;
        let mut write_idx: usize = 0;
        for i in 0..old_count {
            if !unshared {
                let mut temp_val = *LeafNode_2::value(*leaf, i);
                if KnaMapTestRunRandomizedDifferentialAgainstStdMapClosure4::call(
                    (*this).pred,
                    *LeafNode_2::key(*leaf, i),
                    &raw mut temp_val,
                ) {
                    continue;
                }
                if write_idx == i && KnaMap_2::<i32, i32, 4, 5>::value_equals(temp_val, *LeafNode_2::value(*leaf, i)) {
                    write_idx += 1;
                    continue;
                }
                unshare_fn(leaf);
                unshared = true;
                if write_idx != i {
                    (*LeafNode_2::entries_mut(*leaf).add(write_idx)).first = *LeafNode_2::key(*leaf, i);
                }
                *LeafNode_2::value(*leaf, {
                    let v = write_idx;
                    write_idx = v.wrapping_add(1);
                    v
                }) = temp_val;
                continue;
            }
            if !KnaMapTestRunRandomizedDifferentialAgainstStdMapClosure4::call(
                (*this).pred,
                *LeafNode_2::key(*leaf, i),
                LeafNode_2::value(*leaf, i),
            ) {
                if write_idx != i {
                    pair::assign_move(
                        LeafNode_2::entries_mut(*leaf).add(write_idx),
                        LeafNode_2::entries_mut(*leaf).add(i),
                    );
                }
                write_idx = write_idx.wrapping_add(1);
            }
        }
        if !unshared && write_idx > 0 && write_idx < old_count {
            unshare_fn(leaf);
        }
        write_idx
    }
}

#[cfg(feature = "unittests")]
impl KnaMapEraseIfClosure<i32, i32, 4, KnaMapTestCopyOnWriteAndPoolFreelistReuseTestTestBodyClosure> {
    #[inline]
    pub unsafe fn call_2(
        this: *const Self,
        leaf: *mut *mut LeafNode_2<i32, i32, 4>,
        mut unshared: bool,
        unshare_fn: impl Fn(*mut *mut LeafNode_2<i32, i32, 4>) + Copy,
    ) -> usize {
        let old_count = (**leaf).base.num_keys as usize;
        let mut write_idx: usize = 0;
        for i in 0..old_count {
            if !unshared {
                if KnaMapTestCopyOnWriteAndPoolFreelistReuseTestTestBodyClosure::call(
                    (*this).pred,
                    LeafNode_2::key(*leaf, i),
                    LeafNode_2::value(*leaf, i),
                ) {
                    continue;
                }
                if write_idx == i {
                    write_idx += 1;
                    continue;
                }
                unshare_fn(leaf);
                unshared = true;
                pair::assign_move(LeafNode_2::entries_mut(*leaf).add(write_idx), LeafNode_2::entries_mut(*leaf).add(i));
                write_idx = write_idx.wrapping_add(1);
                continue;
            }
            if !KnaMapTestCopyOnWriteAndPoolFreelistReuseTestTestBodyClosure::call(
                (*this).pred,
                LeafNode_2::key(*leaf, i),
                LeafNode_2::value(*leaf, i),
            ) {
                if write_idx != i {
                    pair::assign_move(
                        LeafNode_2::entries_mut(*leaf).add(write_idx),
                        LeafNode_2::entries_mut(*leaf).add(i),
                    );
                }
                write_idx = write_idx.wrapping_add(1);
            }
        }
        if !unshared && write_idx > 0 && write_idx < old_count {
            unshare_fn(leaf);
        }
        write_idx
    }
}

impl KnaMapEraseIfClosureI32_8 {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        leaf: *mut *mut LeafNode_2<i32, i32>,
        mut unshared: bool,
        unshare_fn: impl Fn(*mut *mut LeafNode_2<i32, i32>) + Copy,
    ) -> usize {
        let old_count = (**leaf).base.num_keys as usize;
        let mut write_idx: usize = 0;
        for i in 0..old_count {
            if !unshared {
                if <EraseClosure<i32, i32>>::call((*this).pred, *LeafNode_2::key(*leaf, i), LeafNode_2::value(*leaf, i))
                {
                    continue;
                }
                if write_idx == i {
                    write_idx += 1;
                    continue;
                }
                unshare_fn(leaf);
                unshared = true;
                pair::assign_move(LeafNode_2::entries_mut(*leaf).add(write_idx), LeafNode_2::entries_mut(*leaf).add(i));
                write_idx = write_idx.wrapping_add(1);
                continue;
            }
            if !<EraseClosure<i32, i32>>::call((*this).pred, *LeafNode_2::key(*leaf, i), LeafNode_2::value(*leaf, i)) {
                if write_idx != i {
                    pair::assign_move(
                        LeafNode_2::entries_mut(*leaf).add(write_idx),
                        LeafNode_2::entries_mut(*leaf).add(i),
                    );
                }
                write_idx = write_idx.wrapping_add(1);
            }
        }
        if !unshared && write_idx > 0 && write_idx < old_count {
            unshare_fn(leaf);
        }
        write_idx
    }
}

#[cfg(feature = "unittests")]
impl KnaMapEraseIfClosure<i32, i32, 8, KnaMapDestructivelyMergeWithClosureI32RunRandomizedDifferentialAgainstStdMapClosureRunRandomizedDifferentialAgainstStdMapClosure_2> {
    #[inline]
    pub unsafe fn call(this: *const Self, leaf: *mut *mut LeafNode_2<i32, i32>, mut unshared: bool, unshare_fn: impl Fn(*mut *mut LeafNode_2<i32, i32>) + Copy) -> usize {
        let old_count = (**leaf).base.num_keys as usize;
        let mut write_idx: usize = 0;
        for i in 0..old_count {
            if !unshared {
                let mut temp_val = *LeafNode_2::value(*leaf, i);
                if KnaMapDestructivelyMergeWithClosureI32RunRandomizedDifferentialAgainstStdMapClosureRunRandomizedDifferentialAgainstStdMapClosure_2::call((*this).pred, LeafNode_2::key(*leaf, i), &raw mut temp_val) {
                    continue;
                }
                if write_idx == i && KnaMap_2::<i32, i32, 8, 9>::value_equals(temp_val, *LeafNode_2::value(*leaf, i)) {
                    write_idx += 1;
                    continue;
                }
                unshare_fn(leaf);
                unshared = true;
                if write_idx != i {
                    (*LeafNode_2::entries_mut(*leaf).add(write_idx)).first = *LeafNode_2::key(*leaf, i);
                }
                *LeafNode_2::value(*leaf, {
                    let v = write_idx;
                    write_idx = v.wrapping_add(1);
                    v
                }) = temp_val;
                continue;
            }
            if !KnaMapDestructivelyMergeWithClosureI32RunRandomizedDifferentialAgainstStdMapClosureRunRandomizedDifferentialAgainstStdMapClosure_2::call((*this).pred, LeafNode_2::key(*leaf, i), LeafNode_2::value(*leaf, i)) {
                if write_idx != i {
                    pair::assign_move(LeafNode_2::entries_mut(*leaf).add(write_idx), LeafNode_2::entries_mut(*leaf).add(i));
                }
                write_idx = write_idx.wrapping_add(1);
            }
        }
        if !unshared && write_idx > 0 && write_idx < old_count {
            unshare_fn(leaf);
        }
        write_idx
    }
}

#[cfg(feature = "unittests")]
impl KnaMapEraseIfClosure<i32, i32, 8, KnaMapTestRunRandomizedDifferentialAgainstStdMapClosure8> {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        leaf: *mut *mut LeafNode_2<i32, i32>,
        mut unshared: bool,
        unshare_fn: impl Fn(*mut *mut LeafNode_2<i32, i32>) + Copy,
    ) -> usize {
        let old_count = (**leaf).base.num_keys as usize;
        let mut write_idx: usize = 0;
        for i in 0..old_count {
            if !unshared {
                let mut temp_val = *LeafNode_2::value(*leaf, i);
                if KnaMapTestRunRandomizedDifferentialAgainstStdMapClosure8::call(
                    (*this).pred,
                    *LeafNode_2::key(*leaf, i),
                    &raw mut temp_val,
                ) {
                    continue;
                }
                if write_idx == i && KnaMap_2::<i32, i32, 8, 9>::value_equals(temp_val, *LeafNode_2::value(*leaf, i)) {
                    write_idx += 1;
                    continue;
                }
                unshare_fn(leaf);
                unshared = true;
                if write_idx != i {
                    (*LeafNode_2::entries_mut(*leaf).add(write_idx)).first = *LeafNode_2::key(*leaf, i);
                }
                *LeafNode_2::value(*leaf, {
                    let v = write_idx;
                    write_idx = v.wrapping_add(1);
                    v
                }) = temp_val;
                continue;
            }
            if !KnaMapTestRunRandomizedDifferentialAgainstStdMapClosure8::call(
                (*this).pred,
                *LeafNode_2::key(*leaf, i),
                LeafNode_2::value(*leaf, i),
            ) {
                if write_idx != i {
                    pair::assign_move(
                        LeafNode_2::entries_mut(*leaf).add(write_idx),
                        LeafNode_2::entries_mut(*leaf).add(i),
                    );
                }
                write_idx = write_idx.wrapping_add(1);
            }
        }
        if !unshared && write_idx > 0 && write_idx < old_count {
            unshare_fn(leaf);
        }
        write_idx
    }
}

impl KnaMapEraseIfClosureValueNodePair {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        leaf: *mut *mut LeafNode<pair<*mut ValueNode, *mut ValueNode>, *mut ValueNode>,
        mut unshared: bool,
        unshare_fn: impl Fn(*mut *mut LeafNode<pair<*mut ValueNode, *mut ValueNode>, *mut ValueNode>) + Copy,
    ) -> usize {
        let old_count = (**leaf).base.num_keys as usize;
        let mut write_idx: usize = 0;
        for i in 0..old_count {
            if !unshared {
                if KnownNodeAspectsRemoveBackedgeNodesIfClosure_7::call(
                    (*this).pred,
                    LeafNode::key(*leaf, i),
                    *LeafNode::value(*leaf, i),
                ) {
                    continue;
                }
                if write_idx == i {
                    write_idx += 1;
                    continue;
                }
                unshare_fn(leaf);
                unshared = true;
                pair::assign_move_pair_move(
                    LeafNode::entries_mut(*leaf).add(write_idx),
                    LeafNode::entries_mut(*leaf).add(i),
                );
                write_idx = write_idx.wrapping_add(1);
                continue;
            }
            if !KnownNodeAspectsRemoveBackedgeNodesIfClosure_7::call(
                (*this).pred,
                LeafNode::key(*leaf, i),
                *LeafNode::value(*leaf, i),
            ) {
                if write_idx != i {
                    pair::assign_move_pair_move(
                        LeafNode::entries_mut(*leaf).add(write_idx),
                        LeafNode::entries_mut(*leaf).add(i),
                    );
                }
                write_idx = write_idx.wrapping_add(1);
            }
        }
        if !unshared && write_idx > 0 && write_idx < old_count {
            unshare_fn(leaf);
        }
        write_idx
    }
}

impl KnaMapEraseIfClosureValueNodeTuple {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        leaf: *mut *mut LeafNode<TupleValueNode, *mut ValueNode>,
        mut unshared: bool,
        unshare_fn: impl Fn(*mut *mut LeafNode<TupleValueNode, *mut ValueNode>) + Copy,
    ) -> usize {
        let old_count = (**leaf).base.num_keys as usize;
        let mut write_idx: usize = 0;
        for i in 0..old_count {
            if !unshared {
                if <EraseClosure<TupleValueNode, *mut ValueNode>>::call(
                    (*this).pred,
                    LeafNode::key(*leaf, i),
                    LeafNode::value(*leaf, i),
                ) {
                    continue;
                }
                if write_idx == i {
                    write_idx += 1;
                    continue;
                }
                unshare_fn(leaf);
                unshared = true;
                pair::assign_move_pair_move(
                    LeafNode::entries_mut(*leaf).add(write_idx),
                    LeafNode::entries_mut(*leaf).add(i),
                );
                write_idx = write_idx.wrapping_add(1);
                continue;
            }
            if !<EraseClosure<TupleValueNode, *mut ValueNode>>::call(
                (*this).pred,
                LeafNode::key(*leaf, i),
                LeafNode::value(*leaf, i),
            ) {
                if write_idx != i {
                    pair::assign_move_pair_move(
                        LeafNode::entries_mut(*leaf).add(write_idx),
                        LeafNode::entries_mut(*leaf).add(i),
                    );
                }
                write_idx = write_idx.wrapping_add(1);
            }
        }
        if !unshared && write_idx > 0 && write_idx < old_count {
            unshare_fn(leaf);
        }
        write_idx
    }
}

impl KnaMapEraseIfClosure<TupleValueNode, *mut ValueNode, 8, KnownNodeAspectsRemoveBackedgeNodesIfClosure_5> {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        leaf: *mut *mut LeafNode<TupleValueNode, *mut ValueNode>,
        mut unshared: bool,
        unshare_fn: impl Fn(*mut *mut LeafNode<TupleValueNode, *mut ValueNode>) + Copy,
    ) -> usize {
        let old_count = (**leaf).base.num_keys as usize;
        let mut write_idx: usize = 0;
        for i in 0..old_count {
            if !unshared {
                if KnownNodeAspectsRemoveBackedgeNodesIfClosure_5::call(
                    (*this).pred,
                    LeafNode::key(*leaf, i),
                    *LeafNode::value(*leaf, i),
                ) {
                    continue;
                }
                if write_idx == i {
                    write_idx += 1;
                    continue;
                }
                unshare_fn(leaf);
                unshared = true;
                pair::assign_move_pair_move(
                    LeafNode::entries_mut(*leaf).add(write_idx),
                    LeafNode::entries_mut(*leaf).add(i),
                );
                write_idx = write_idx.wrapping_add(1);
                continue;
            }
            if !KnownNodeAspectsRemoveBackedgeNodesIfClosure_5::call(
                (*this).pred,
                LeafNode::key(*leaf, i),
                *LeafNode::value(*leaf, i),
            ) {
                if write_idx != i {
                    pair::assign_move_pair_move(
                        LeafNode::entries_mut(*leaf).add(write_idx),
                        LeafNode::entries_mut(*leaf).add(i),
                    );
                }
                write_idx = write_idx.wrapping_add(1);
            }
        }
        if !unshared && write_idx > 0 && write_idx < old_count {
            unshare_fn(leaf);
        }
        write_idx
    }
}

impl KnaMapEraseIfClosureU32 {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        leaf: *mut *mut LeafNode<u32, AvailableExpression>,
        mut unshared: bool,
        unshare_fn: impl Fn(*mut *mut LeafNode<u32, AvailableExpression>) + Copy,
    ) -> usize {
        let old_count = (**leaf).base.num_keys as usize;
        let mut write_idx: usize = 0;
        for i in 0..old_count {
            if !unshared {
                if <EraseClosure<u32, AvailableExpression>>::call(
                    (*this).pred,
                    *LeafNode::key(*leaf, i),
                    LeafNode::value(*leaf, i),
                ) {
                    continue;
                }
                if write_idx == i {
                    write_idx += 1;
                    continue;
                }
                unshare_fn(leaf);
                unshared = true;
                pair::assign_move(LeafNode::entries_mut(*leaf).add(write_idx), LeafNode::entries_mut(*leaf).add(i));
                write_idx = write_idx.wrapping_add(1);
                continue;
            }
            if !<EraseClosure<u32, AvailableExpression>>::call(
                (*this).pred,
                *LeafNode::key(*leaf, i),
                LeafNode::value(*leaf, i),
            ) {
                if write_idx != i {
                    pair::assign_move(LeafNode::entries_mut(*leaf).add(write_idx), LeafNode::entries_mut(*leaf).add(i));
                }
                write_idx = write_idx.wrapping_add(1);
            }
        }
        if !unshared && write_idx > 0 && write_idx < old_count {
            unshare_fn(leaf);
        }
        write_idx
    }
}

impl KnaMapEraseIfClosure<u32, AvailableExpression, 8, KnownNodeAspectsMergeForLoopClosure_11> {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        leaf: *mut *mut LeafNode<u32, AvailableExpression>,
        mut unshared: bool,
        unshare_fn: impl Fn(*mut *mut LeafNode<u32, AvailableExpression>) + Copy,
    ) -> usize {
        let old_count = (**leaf).base.num_keys as usize;
        let mut write_idx: usize = 0;
        for i in 0..old_count {
            if !unshared {
                if KnownNodeAspectsMergeForLoopClosure_11::call(
                    (*this).pred,
                    *LeafNode::key(*leaf, i),
                    *LeafNode::value(*leaf, i),
                ) {
                    continue;
                }
                if write_idx == i {
                    write_idx += 1;
                    continue;
                }
                unshare_fn(leaf);
                unshared = true;
                pair::assign_move(LeafNode::entries_mut(*leaf).add(write_idx), LeafNode::entries_mut(*leaf).add(i));
                write_idx = write_idx.wrapping_add(1);
                continue;
            }
            if !KnownNodeAspectsMergeForLoopClosure_11::call(
                (*this).pred,
                *LeafNode::key(*leaf, i),
                *LeafNode::value(*leaf, i),
            ) {
                if write_idx != i {
                    pair::assign_move(LeafNode::entries_mut(*leaf).add(write_idx), LeafNode::entries_mut(*leaf).add(i));
                }
                write_idx = write_idx.wrapping_add(1);
            }
        }
        if !unshared && write_idx > 0 && write_idx < old_count {
            unshare_fn(leaf);
        }
        write_idx
    }
}

impl<Pred: Copy> KnaMapEraseIfClosure<PropertyKey, KnaMap<*mut ValueNode, *mut ValueNode, 8, 9>, 8, Pred> {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        leaf: *mut *mut LeafNodePropertyKey,
        mut unshared: bool,
        unshare_fn: impl Fn(*mut *mut LeafNodePropertyKey) + Copy,
    ) -> usize
    where
        Pred: CallWithValue<PropertyKey, KnaMap<*mut ValueNode, *mut ValueNode, 8, 9>>,
    {
        let old_count = (**leaf).base.num_keys as usize;
        let mut write_idx: usize = 0;
        for i in 0..old_count {
            if !unshared {
                {
                    rt::scoped!(
                        KnaMap<*mut ValueNode, *mut ValueNode, 8, 9>,
                        temp_val = KnaMap::new_copy(LeafNodePropertyKey::value(*leaf, i))
                    );
                    if <Pred as CallWithValue<PropertyKey, KnaMap<*mut ValueNode, *mut ValueNode, 8, 9>>>::call(
                        (*this).pred,
                        *LeafNodePropertyKey::key(*leaf, i),
                        &raw mut temp_val,
                    ) {
                        continue;
                    }
                    if write_idx == i
                        && KnaMapPropertyKey::value_equals_kna_map(
                            &raw const temp_val,
                            LeafNodePropertyKey::value(*leaf, i),
                        )
                    {
                        write_idx += 1;
                        continue;
                    }
                    unshare_fn(leaf);
                    unshared = true;
                    if write_idx != i {
                        (*LeafNodePropertyKey::entries_mut(*leaf).add(write_idx)).first =
                            *LeafNodePropertyKey::key(*leaf, i);
                    }
                    KnaMap::assign_move(LeafNodePropertyKey::value(*leaf, write_idx), &raw mut temp_val);
                    write_idx = write_idx.wrapping_add(1);
                    continue;
                }
            }
            if !<Pred as CallWithValue<PropertyKey, KnaMap<*mut ValueNode, *mut ValueNode, 8, 9>>>::call(
                (*this).pred,
                *LeafNodePropertyKey::key(*leaf, i),
                LeafNodePropertyKey::value(*leaf, i),
            ) {
                if write_idx != i {
                    PairPropertyKey::assign_move_pair_move_2(
                        LeafNodePropertyKey::entries_mut(*leaf).add(write_idx),
                        LeafNodePropertyKey::entries_mut(*leaf).add(i),
                    );
                }
                write_idx = write_idx.wrapping_add(1);
            }
        }
        if !unshared && write_idx > 0 && write_idx < old_count {
            unshare_fn(leaf);
        }
        write_idx
    }
}

impl<Pred: Copy> KnaMapEraseIfClosure<*mut ValueNode, *mut ValueNode, 8, Pred> {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        leaf: *mut *mut LeafNode<*mut ValueNode, *mut ValueNode>,
        mut unshared: bool,
        unshare_fn: impl Fn(*mut *mut LeafNode<*mut ValueNode, *mut ValueNode>) + Copy,
    ) -> usize
    where
        Pred: CallWithValue<*mut ValueNode, *mut ValueNode>,
    {
        let old_count = (**leaf).base.num_keys as usize;
        let mut write_idx: usize = 0;
        for i in 0..old_count {
            if !unshared {
                let mut temp_val = *LeafNode::value(*leaf, i);
                if <Pred as CallWithValue<*mut ValueNode, *mut ValueNode>>::call(
                    (*this).pred,
                    *LeafNode::key(*leaf, i),
                    &raw mut temp_val,
                ) {
                    continue;
                }
                if write_idx == i
                    && KnaMap::<*mut ValueNode, *mut ValueNode, 8, 9>::value_equals(
                        temp_val,
                        *LeafNode::value(*leaf, i),
                    )
                {
                    write_idx += 1;
                    continue;
                }
                unshare_fn(leaf);
                unshared = true;
                if write_idx != i {
                    (*LeafNode::entries_mut(*leaf).add(write_idx)).first = *LeafNode::key(*leaf, i);
                }
                *LeafNode::value(*leaf, {
                    let v = write_idx;
                    write_idx = v.wrapping_add(1);
                    v
                }) = temp_val;
                continue;
            }
            if !<Pred as CallWithValue<*mut ValueNode, *mut ValueNode>>::call(
                (*this).pred,
                *LeafNode::key(*leaf, i),
                LeafNode::value(*leaf, i),
            ) {
                if write_idx != i {
                    pair::assign_move(LeafNode::entries_mut(*leaf).add(write_idx), LeafNode::entries_mut(*leaf).add(i));
                }
                write_idx = write_idx.wrapping_add(1);
            }
        }
        if !unshared && write_idx > 0 && write_idx < old_count {
            unshare_fn(leaf);
        }
        write_idx
    }

    #[inline]
    pub unsafe fn call_2(
        this: *const Self,
        leaf: *mut *mut LeafNode<*mut ValueNode, *mut ValueNode>,
        mut unshared: bool,
        unshare_fn: impl Fn(*mut *mut LeafNode<*mut ValueNode, *mut ValueNode>) + Copy,
    ) -> usize
    where
        Pred: CallWithObj,
    {
        let old_count = (**leaf).base.num_keys as usize;
        let mut write_idx: usize = 0;
        for i in 0..old_count {
            if !unshared {
                if <Pred as CallWithObj>::call((*this).pred, *LeafNode::key(*leaf, i), *LeafNode::value(*leaf, i)) {
                    continue;
                }
                if write_idx == i {
                    write_idx += 1;
                    continue;
                }
                unshare_fn(leaf);
                unshared = true;
                pair::assign_move(LeafNode::entries_mut(*leaf).add(write_idx), LeafNode::entries_mut(*leaf).add(i));
                write_idx = write_idx.wrapping_add(1);
                continue;
            }
            if !<Pred as CallWithObj>::call((*this).pred, *LeafNode::key(*leaf, i), *LeafNode::value(*leaf, i)) {
                if write_idx != i {
                    pair::assign_move(LeafNode::entries_mut(*leaf).add(write_idx), LeafNode::entries_mut(*leaf).add(i));
                }
                write_idx = write_idx.wrapping_add(1);
            }
        }
        if !unshared && write_idx > 0 && write_idx < old_count {
            unshare_fn(leaf);
        }
        write_idx
    }
}

impl
    KnaMapEraseIfClosure<
        *mut ValueNode,
        *mut ValueNode,
        8,
        KnownNodeAspectsClearUnstableNodeAspectsForElementsTransitionClosure_2,
    >
{
    #[inline]
    pub unsafe fn call_3(
        this: *const Self,
        leaf: *mut *mut LeafNode<*mut ValueNode, *mut ValueNode>,
        mut unshared: bool,
        unshare_fn: impl Fn(*mut *mut LeafNode<*mut ValueNode, *mut ValueNode>) + Copy,
    ) -> usize {
        let old_count = (**leaf).base.num_keys as usize;
        let mut write_idx: usize = 0;
        for i in 0..old_count {
            if !unshared {
                if KnownNodeAspectsClearUnstableNodeAspectsForElementsTransitionClosure_2::call(
                    (*this).pred,
                    *LeafNode::key(*leaf, i),
                    LeafNode::value(*leaf, i),
                ) {
                    continue;
                }
                if write_idx == i {
                    write_idx += 1;
                    continue;
                }
                unshare_fn(leaf);
                unshared = true;
                pair::assign_move(LeafNode::entries_mut(*leaf).add(write_idx), LeafNode::entries_mut(*leaf).add(i));
                write_idx = write_idx.wrapping_add(1);
                continue;
            }
            if !KnownNodeAspectsClearUnstableNodeAspectsForElementsTransitionClosure_2::call(
                (*this).pred,
                *LeafNode::key(*leaf, i),
                LeafNode::value(*leaf, i),
            ) {
                if write_idx != i {
                    pair::assign_move(LeafNode::entries_mut(*leaf).add(write_idx), LeafNode::entries_mut(*leaf).add(i));
                }
                write_idx = write_idx.wrapping_add(1);
            }
        }
        if !unshared && write_idx > 0 && write_idx < old_count {
            unshare_fn(leaf);
        }
        write_idx
    }
}

impl<Value: Copy, const MAX_KEYS: usize, const N: usize> KnaMap_2<i32, Value, MAX_KEYS, N> {
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn destructively_merge_with<MergeFunc: Copy, const M: usize, const K: usize>(
        this: *mut Self,
        rhs: *const Self,
        merge: *mut MergeFunc,
        keep_lhs_only: *mut NeverKeepLhsOnly,
    ) where
        SmallVector<*mut TreeNodeBase<i32, Value, MAX_KEYS>, 64>: rt::Destroy,
        SmallVector<*mut LeafNode_2<i32, Value, MAX_KEYS>, 64>: rt::Destroy,
        Self: CanSkipSharedRangeI32<
                KnaMapConstIterator<i32, Value, MAX_KEYS, LeafNode_2<i32, Value, MAX_KEYS>, N>,
                *mut MergeFunc,
                true,
                false,
                MergeFunc,
            > + CanSkipSharedRangeI32<*mut pair<i32, Value>, *mut MergeFunc, true, false, MergeFunc>,
        KnaMapDestructivelyMergeWithClosure<
            i32,
            Value,
            MAX_KEYS,
            MergeFunc,
            NeverKeepLhsOnly,
            LeafNode_2<i32, Value, MAX_KEYS>,
            MergeFunc,
            NeverKeepLhsOnly,
            N,
        >: CallWithLeaf_3<Value, MAX_KEYS> + CallWithLeaf_3<Value, MAX_KEYS>,
    {
        // DCHECK_NE(this, &rhs);
        if (*this).root.is_null() {
            return;
        }
        if (*rhs).root.is_null() {
            Self::clear(this);
            return;
        }
        if Self::is_shared_with(this, rhs)
            && <Self as CanSkipSharedRangeI32<
                KnaMapConstIterator<i32, Value, MAX_KEYS, LeafNode_2<i32, Value, MAX_KEYS>, N>,
                *mut MergeFunc,
                true,
                false,
                MergeFunc,
            >>::can_skip_shared_range(Self::begin(this), Self::end(this), merge)
        {
            return;
        }
        let mut rhs_it = Self::begin(rhs);
        let mut rhs_end = Self::end(rhs);
        let mut eval_entry =
            KnaMapDestructivelyMergeWithClosure_2::<i32, Value, MAX_KEYS, MergeFunc, NeverKeepLhsOnly, MergeFunc> {
                merge,
                _of: PhantomData,
            };
        let process_leaf = KnaMapDestructivelyMergeWithClosure::<
            i32,
            Value,
            MAX_KEYS,
            MergeFunc,
            NeverKeepLhsOnly,
            LeafNode_2<i32, Value, MAX_KEYS>,
            MergeFunc,
            NeverKeepLhsOnly,
            N,
        > {
            rhs_it: &raw mut rhs_it,
            rhs_end: &raw mut rhs_end,
            eval_entry: &raw mut eval_entry,
            keep_lhs_only,
            _of: PhantomData,
        };
        if (*(*this).root).is_leaf {
            let mut leaf = (*this).root as *mut LeafNode_2<i32, Value, MAX_KEYS>;
            let old_count = (*leaf).base.num_keys as usize;
            let write_idx = <KnaMapDestructivelyMergeWithClosure<
                i32,
                Value,
                MAX_KEYS,
                MergeFunc,
                NeverKeepLhsOnly,
                LeafNode_2<i32, Value, MAX_KEYS>,
                MergeFunc,
                NeverKeepLhsOnly,
                N,
            > as CallWithLeaf_3<Value, MAX_KEYS>>::call(
                &raw const process_leaf,
                &raw mut leaf,
                (*leaf).base.ref_count == 1,
                move |l: *mut *mut LeafNode_2<i32, Value, MAX_KEYS>| {
                    *l = Self::unshare_leaf(this, *l);
                    (*this).root = *l as *mut TreeNodeBase<i32, Value, MAX_KEYS>;
                },
            );
            if write_idx == old_count {
                return;
            }
            if write_idx == 0 {
                Self::release(this, (*this).root);
                (*this).root = ptr::null_mut();
                (*this).size = 0;
                return;
            }
            (*leaf).base.num_keys = write_idx as u16;
            (*this).size = write_idx as u32;
            return;
        }
        rt::object!(
            SmallVector<*mut LeafNode_2<i32, Value, MAX_KEYS>, 64>,
            old_leaves = <SmallVector<*mut LeafNode_2<i32, Value, MAX_KEYS>, 64>>::construct::<{ INLINE_SIZE_64 }>()
        );
        Self::collect_leaves((*this).root, old_leaves);
        rt::object!(
            SmallVector<*mut LeafNode_2<i32, Value, MAX_KEYS>, 64>,
            out_leaves = <SmallVector<*mut LeafNode_2<i32, Value, MAX_KEYS>, 64>>::construct::<{ INLINE_SIZE_64 }>()
        );
        let mut tree_detached = false;
        let mut leaf_idx: usize = 0;
        let ensure_detached = {
            let tree_detached = &raw mut tree_detached;
            let leaf_idx = &raw const leaf_idx;
            move || {
                if *tree_detached {
                    return;
                }
                *tree_detached = true;
                for l in rt::values(SmallVector::begin_mut(old_leaves), SmallVector::end_mut(old_leaves)) {
                    Self::add_ref(l as *mut TreeNodeBase<i32, Value, MAX_KEYS>);
                }
                Self::release(this, (*this).root);
                (*this).root = ptr::null_mut();
                SmallVector::reserve(out_leaves, SmallVector::size(old_leaves));
                let mut j: usize = 0;
                while j < *leaf_idx {
                    SmallVector::push_back(out_leaves, *SmallVector::index_mut(old_leaves, j));
                    j += 1;
                }
            }
        };
        let mut new_total_size: usize = 0;
        while leaf_idx < SmallVector::size(old_leaves) {
            'next: {
                let mut leaf = *SmallVector::index_mut(old_leaves, leaf_idx);
                let old_count = (*leaf).base.num_keys as usize;
                let first_k = LeafNode_2::key(leaf, 0);
                while KnaMapConstIterator::ne(&raw const rhs_it, &raw const rhs_end)
                    && (*KnaMapConstIterator::arrow(&raw const rhs_it)).first < *first_k
                {
                    KnaMapConstIterator::<i32, Value, MAX_KEYS, LeafNode_2<i32, Value, MAX_KEYS>, N>::inc(
                        &raw mut rhs_it,
                    );
                }
                if KnaMapConstIterator::ne(&raw const rhs_it, &raw const rhs_end) && KnaMapConstIterator::current_leaf(&raw const rhs_it) == leaf as *const LeafNode_2<i32, Value, MAX_KEYS> && <Self as CanSkipSharedRangeI32<*mut pair<i32, Value>, *mut MergeFunc, true, false, MergeFunc>>::can_skip_shared_range(LeafNode_2::entries_mut(leaf), LeafNode_2::entries_mut(leaf).add(old_count), merge) {
    // DCHECK_EQ(rhs_it.current_index(), 0);
                    KnaMapConstIterator::skip_current_leaf(&raw mut rhs_it);
                    new_total_size = new_total_size.wrapping_add(old_count);
                    if tree_detached {
                        Self::append_or_coalesce_leaf::<M>(this, out_leaves, leaf);
                    }
                    break 'next;
                }
                let write_idx = <KnaMapDestructivelyMergeWithClosure<
                    i32,
                    Value,
                    MAX_KEYS,
                    MergeFunc,
                    NeverKeepLhsOnly,
                    LeafNode_2<i32, Value, MAX_KEYS>,
                    MergeFunc,
                    NeverKeepLhsOnly,
                    N,
                > as CallWithLeaf_3<Value, MAX_KEYS>>::call(
                    &raw const process_leaf,
                    &raw mut leaf,
                    tree_detached && (*leaf).base.ref_count == 1,
                    move |l: *mut *mut LeafNode_2<i32, Value, MAX_KEYS>| {
                        ensure_detached();
                        if (**l).base.ref_count > 1 {
                            *l = Self::unshare_leaf(this, *l);
                        }
                    },
                );
                if write_idx == 0 {
                    ensure_detached();
                    Self::release(this, leaf as *mut TreeNodeBase<i32, Value, MAX_KEYS>);
                    break 'next;
                }
                if write_idx < old_count {
                    (*leaf).base.num_keys = write_idx as u16;
                }
                new_total_size = new_total_size.wrapping_add(write_idx);
                if tree_detached {
                    Self::append_or_coalesce_leaf::<M>(this, out_leaves, leaf);
                }
            }
            leaf_idx = leaf_idx.wrapping_add(1);
        }
        if !tree_detached {
            return;
        }
        Self::build_tree_from_leaves::<K, M>(this, out_leaves, new_total_size);
    }

    #[inline]
    pub unsafe fn find_child_index(node: *const InternalNode<i32, Value, MAX_KEYS, N>, k: *const i32) -> usize {
        let mut i: usize = 0;
        let count = (*node).base.num_keys as usize;
        let keys = InternalNode::keys(node);
        while i < count && *k >= *keys.add(i) {
            i += 1;
        }
        i
    }

    #[inline]
    pub unsafe fn lower_bound(leaf: *const LeafNode_2<i32, Value, MAX_KEYS>, k: *const i32) -> usize {
        let mut i: usize = 0;
        let count = (*leaf).base.num_keys as usize;
        let entries = LeafNode_2::entries(leaf);
        while i < count && (*entries.add(i)).first < *k {
            i += 1;
        }
        i
    }

    #[inline]
    pub unsafe fn find_const_iterator(
        this: *const Self,
        k: *const i32,
    ) -> KnaMapConstIterator<i32, Value, MAX_KEYS, LeafNode_2<i32, Value, MAX_KEYS>, N> {
        if (*this).root.is_null() {
            return {
                rt::local!(
                    v = KnaMapConstIterator::<i32, Value, MAX_KEYS, LeafNode_2<i32, Value, MAX_KEYS>, N>::construct()
                );
                *v
            };
        }
        let mut curr = (*this).root as *const TreeNodeBase<i32, Value, MAX_KEYS>;
        while !(*curr).is_leaf {
            let internal = curr as *const InternalNode<i32, Value, MAX_KEYS, N>;
            curr = *(&raw const (*internal).children as *const *mut TreeNodeBase<i32, Value, MAX_KEYS>)
                .add(Self::find_child_index(internal, k));
        }
        let leaf = curr as *const LeafNode_2<i32, Value, MAX_KEYS>;
        let pos = Self::lower_bound(leaf, k);
        if pos < (*leaf).base.num_keys as usize && *LeafNode_2::key(leaf, pos) == *k {
            return {
                rt::local!(v = KnaMapConstIterator::<i32, Value, MAX_KEYS, LeafNode_2<i32, Value, MAX_KEYS>, N>::construct_with_leaf(leaf, pos as u16));
                *v
            };
        }
        {
            rt::local!(
                v = KnaMapConstIterator::<i32, Value, MAX_KEYS, LeafNode_2<i32, Value, MAX_KEYS>, N>::construct()
            );
            *v
        }
    }

    #[inline]
    pub unsafe fn insert_impl_i32<const M: u16, const K: usize, const L: usize, const N2: usize>(
        this: *mut Self,
        k: *const i32,
    ) -> pair<*mut pair<i32, Value>, bool>
    where
        Self: InsertIntoNonFullLeaf<i32, Value, MAX_KEYS>,
    {
        if (*this).root.is_null() {
            let mut leaf = Self::alloc_leaf(this);
            let res = <Self as InsertIntoNonFullLeaf<i32, Value, MAX_KEYS>>::insert_into_non_full_leaf(leaf, 0, k);
            (*this).root = leaf as *mut TreeNodeBase<i32, Value, MAX_KEYS>;
            (*this).size = 1;
            return pair::with_u1(res, true);
        }
        rt::local!(path, [PathEntry<i32, Value, MAX_KEYS, N>; MAX_DEPTH]);
        let mut depth: usize = 0;
        let mut curr = (*this).root;
        while !(*curr).is_leaf {
            let internal = curr as *mut InternalNode<i32, Value, MAX_KEYS, N>;
            let idx = Self::find_child_index(internal, k);
            // DCHECK_LT(depth, MAX_DEPTH);
            *(path as *mut PathEntry<i32, Value, MAX_KEYS, N>).add(depth) =
                PathEntry::<i32, Value, MAX_KEYS, N> { parent: internal, child_idx: idx as u16, _of: PhantomData };
            depth = depth.wrapping_add(1);
            curr = *(&raw mut (*internal).children as *mut *mut TreeNodeBase<i32, Value, MAX_KEYS>).add(idx);
        }
        let mut leaf = curr as *mut LeafNode_2<i32, Value, MAX_KEYS>;
        let pos = Self::lower_bound(leaf, k);
        leaf = Self::unshare_path_to_leaf(this, path as *mut PathEntry<i32, Value, MAX_KEYS, N>, depth, leaf);
        if pos < (*leaf).base.num_keys as usize && *LeafNode_2::key(leaf, pos) == *k {
            return pair::with_u1(LeafNode_2::entries_mut(leaf).add(pos), false);
        }
        (*this).size = (*this).size.wrapping_add(1);
        if (*leaf).base.num_keys < M {
            return pair::with_u1(
                <Self as InsertIntoNonFullLeaf<i32, Value, MAX_KEYS>>::insert_into_non_full_leaf(leaf, pos, k),
                true,
            );
        }
        // Split full leaf into `leaf` (left) and `right`.
        let right = Self::alloc_leaf(this);
        let left_entries = LeafNode_2::entries_mut(leaf);
        let right_entries = LeafNode_2::entries_mut(right);
        let inserted_ptr: *mut pair<i32, Value> = if pos <= K {
            for i in 0..K {
                rt::new_at(right_entries.add(i), *left_entries.add(K.wrapping_add(i)));
            }
            (*right).base.num_keys = K as u16;
            (*leaf).base.num_keys = K as u16;
            <Self as InsertIntoNonFullLeaf<i32, Value, MAX_KEYS>>::insert_into_non_full_leaf(leaf, pos, k)
        } else {
            let split = K + 1;
            let right_initial: usize = MAX_KEYS - (K + 1);
            for i in 0..right_initial {
                rt::new_at(right_entries.add(i), *left_entries.add(split.wrapping_add(i)));
            }
            (*leaf).base.num_keys = split as u16;
            (*right).base.num_keys = right_initial as u16;
            <Self as InsertIntoNonFullLeaf<i32, Value, MAX_KEYS>>::insert_into_non_full_leaf(
                right,
                pos.wrapping_sub(split),
                k,
            )
        };
        let mut up_key = *LeafNode_2::key(right, 0);
        let mut up_child = right as *mut TreeNodeBase<i32, Value, MAX_KEYS>;
        let mut d = (depth as i32).wrapping_sub(1);
        while d >= 0 {
            {
                let parent = (*(path as *mut PathEntry<i32, Value, MAX_KEYS, N>).offset(d as isize)).parent;
                let idx = (*(path as *mut PathEntry<i32, Value, MAX_KEYS, N>).offset(d as isize)).child_idx as usize;
                let p_count = (*parent).base.num_keys as usize;
                if p_count < MAX_KEYS {
                    let p_keys = InternalNode::keys_mut(parent);
                    let mut i = p_count;
                    while i > idx {
                        Self::set_key(parent, i, *p_keys.add(i - 1));
                        *(&raw mut (*parent).children as *mut *mut TreeNodeBase<i32, Value, MAX_KEYS>)
                            .add(i.wrapping_add(1)) =
                            *(&raw mut (*parent).children as *mut *mut TreeNodeBase<i32, Value, MAX_KEYS>).add(i);
                        i -= 1;
                    }
                    Self::set_key(parent, idx, up_key);
                    *(&raw mut (*parent).children as *mut *mut TreeNodeBase<i32, Value, MAX_KEYS>).add(idx + 1) =
                        up_child;
                    (*parent).base.num_keys = (p_count + 1) as u16;
                    return pair::with_u1(inserted_ptr, true);
                }
                // Split full InternalNode `parent`.
                rt::local!(tmp_keys_buf, rt::Align4<[i8; L]>);
                let tmp_keys = launder(&raw mut (*tmp_keys_buf).0 as *mut i32);
                rt::local!(tmp_children, [*mut TreeNodeBase<i32, Value, MAX_KEYS>; N2]);
                let p_keys = InternalNode::keys_mut(parent) as *const i32;
                for i in 0..idx {
                    rt::new_at(tmp_keys.add(i), *p_keys.add(i));
                    *(tmp_children as *mut *mut TreeNodeBase<i32, Value, MAX_KEYS>).add(i) =
                        *(&raw mut (*parent).children as *mut *mut TreeNodeBase<i32, Value, MAX_KEYS>).add(i);
                }
                *(tmp_children as *mut *mut TreeNodeBase<i32, Value, MAX_KEYS>).add(idx) =
                    *(&raw mut (*parent).children as *mut *mut TreeNodeBase<i32, Value, MAX_KEYS>).add(idx);
                rt::new_at(tmp_keys.add(idx), up_key);
                *(tmp_children as *mut *mut TreeNodeBase<i32, Value, MAX_KEYS>).add(idx + 1) = up_child;
                for i in idx..MAX_KEYS {
                    rt::new_at(tmp_keys.add(i + 1), *p_keys.add(i));
                    *(tmp_children as *mut *mut TreeNodeBase<i32, Value, MAX_KEYS>).add(i.wrapping_add(2)) =
                        *(&raw mut (*parent).children as *mut *mut TreeNodeBase<i32, Value, MAX_KEYS>).add(i + 1);
                }
                (*parent).base.num_keys = K as u16;
                for i in 0..K {
                    Self::set_key(parent, i, *tmp_keys.add(i));
                    *(&raw mut (*parent).children as *mut *mut TreeNodeBase<i32, Value, MAX_KEYS>).add(i) =
                        *(tmp_children as *mut *mut TreeNodeBase<i32, Value, MAX_KEYS>).add(i);
                }
                (*parent).children[K] = (*tmp_children)[K];
                let right_internal = Self::alloc_internal(this);
                (*right_internal).base.num_keys = K as u16;
                for i in 0..K {
                    Self::set_key(right_internal, i, *tmp_keys.add((K + 1).wrapping_add(i)));
                    *(&raw mut (*right_internal).children as *mut *mut TreeNodeBase<i32, Value, MAX_KEYS>).add(i) =
                        *(tmp_children as *mut *mut TreeNodeBase<i32, Value, MAX_KEYS>).add((K + 1).wrapping_add(i));
                }
                (*right_internal).children[K] = (*tmp_children)[MAX_KEYS + 1];
                up_key = *tmp_keys.add(K);
                up_child = right_internal as *mut TreeNodeBase<i32, Value, MAX_KEYS>;
            }
            d -= 1;
        }
        check_lt!(depth.wrapping_add(1));
        let new_root = Self::alloc_internal(this);
        (*new_root).base.num_keys = 1;
        Self::set_key(new_root, 0, up_key);
        (*new_root).children[0] = (*this).root;
        (*new_root).children[1] = up_child;
        (*this).root = new_root as *mut TreeNodeBase<i32, Value, MAX_KEYS>;
        pair::with_u1(inserted_ptr, true)
    }
}

#[cfg(feature = "unittests")]
impl KnaMap_2<u32, MockAvailableExpression, 4, 5> {
    #[inline]
    pub unsafe fn destructively_merge_with<MergeFunc: Copy>(
        this: *mut Self,
        rhs: *const Self,
        merge: *mut MergeFunc,
        keep_lhs_only: *mut NeverKeepLhsOnly,
    ) where
        MergeFunc: CallI32<*const u32, MockAvailableExpression, MockAvailableExpression>,
    {
        // DCHECK_NE(this, &rhs);
        // DCHECK_EQ(pool->zone, rhs.pool->zone);
        if (*this).root.is_null() {
            return;
        }
        if (*rhs).root.is_null() {
            Self::clear(this);
            return;
        }
        if Self::is_shared_with(this, rhs)
            && Self::can_skip_shared_range_2_const_iterators(Self::begin(this), Self::end(this), merge)
        {
            return;
        }
        let mut rhs_it = Self::begin(rhs);
        let mut rhs_end = Self::end(rhs);
        let mut eval_entry = KnaMapDestructivelyMergeWithClosure_2::<
            u32,
            MockAvailableExpression,
            4,
            MergeFunc,
            NeverKeepLhsOnly,
            MergeFunc,
        > {
            merge,
            _of: PhantomData,
        };
        let process_leaf = KnaMapDestructivelyMergeWithClosure::<
            u32,
            MockAvailableExpression,
            4,
            MergeFunc,
            NeverKeepLhsOnly,
            LeafNode_2<u32, MockAvailableExpression, 4>,
            MergeFunc,
            NeverKeepLhsOnly,
            5,
        > {
            rhs_it: &raw mut rhs_it,
            rhs_end: &raw mut rhs_end,
            eval_entry: &raw mut eval_entry,
            keep_lhs_only,
            _of: PhantomData,
        };
        if (*(*this).root).is_leaf {
            let mut leaf = (*this).root as *mut LeafNode_2<u32, MockAvailableExpression, 4>;
            let old_count = (*leaf).base.num_keys as usize;
            let write_idx = KnaMapDestructivelyMergeWithClosure::<
                u32,
                MockAvailableExpression,
                4,
                MergeFunc,
                NeverKeepLhsOnly,
                LeafNode_2<u32, MockAvailableExpression, 4>,
                MergeFunc,
                NeverKeepLhsOnly,
                5,
            >::call(
                &raw const process_leaf,
                &raw mut leaf,
                (*leaf).base.ref_count == 1,
                move |l: *mut *mut LeafNode_2<u32, MockAvailableExpression, 4>| {
                    *l = Self::unshare_leaf(this, *l);
                    (*this).root = *l as *mut TreeNodeBase<u32, MockAvailableExpression, 4>;
                },
            );
            if write_idx == old_count {
                return;
            }
            if write_idx == 0 {
                Self::release(this, (*this).root);
                (*this).root = ptr::null_mut();
                (*this).size = 0;
                return;
            }
            (*leaf).base.num_keys = write_idx as u16;
            (*this).size = write_idx as u32;
            return;
        }
        rt::object!(SmallVectorLeafNode_4, old_leaves = SmallVectorLeafNode_4::construct::<{ INLINE_SIZE_64 }>());
        Self::collect_leaves((*this).root, old_leaves);
        rt::object!(SmallVectorLeafNode_4, out_leaves = SmallVectorLeafNode_4::construct::<{ INLINE_SIZE_64 }>());
        let mut tree_detached = false;
        let mut leaf_idx: usize = 0;
        let ensure_detached = {
            let tree_detached = &raw mut tree_detached;
            let leaf_idx = &raw const leaf_idx;
            move || {
                if *tree_detached {
                    return;
                }
                *tree_detached = true;
                for l in
                    rt::values(SmallVectorLeafNode_4::begin_mut(old_leaves), SmallVectorLeafNode_4::end_mut(old_leaves))
                {
                    Self::add_ref(l as *mut TreeNodeBase<u32, MockAvailableExpression, 4>);
                }
                Self::release(this, (*this).root);
                (*this).root = ptr::null_mut();
                SmallVectorLeafNode_4::reserve(out_leaves, SmallVectorLeafNode_4::size(old_leaves));
                let mut j: usize = 0;
                while j < *leaf_idx {
                    SmallVectorLeafNode_4::push_back(out_leaves, *SmallVectorLeafNode_4::index_mut(old_leaves, j));
                    j += 1;
                }
            }
        };
        let mut new_total_size: usize = 0;
        while leaf_idx < SmallVectorLeafNode_4::size(old_leaves) {
            'next: {
                let mut leaf = *SmallVectorLeafNode_4::index_mut(old_leaves, leaf_idx);
                let old_count = (*leaf).base.num_keys as usize;
                let first_k = LeafNode_2::key(leaf, 0);
                while KnaMapConstIteratorMockAvailableExpression::ne(&raw const rhs_it, &raw const rhs_end)
                    && (*KnaMapConstIteratorMockAvailableExpression::arrow(&raw const rhs_it)).first < *first_k
                {
                    KnaMapConstIteratorMockAvailableExpression::inc(&raw mut rhs_it);
                }
                if KnaMapConstIteratorMockAvailableExpression::ne(&raw const rhs_it, &raw const rhs_end)
                    && KnaMapConstIteratorMockAvailableExpression::current_leaf(&raw const rhs_it)
                        == leaf as *const LeafNode_2<u32, MockAvailableExpression, 4>
                    && Self::can_skip_shared_range(
                        LeafNode_2::entries_mut(leaf),
                        LeafNode_2::entries_mut(leaf).add(old_count),
                        merge,
                    )
                {
                    // DCHECK_EQ(rhs_it.current_index(), 0);
                    KnaMapConstIteratorMockAvailableExpression::skip_current_leaf(&raw mut rhs_it);
                    new_total_size = new_total_size.wrapping_add(old_count);
                    if tree_detached {
                        Self::append_or_coalesce_leaf::<{ maglev_kna_map::MIN_KEYS }>(this, out_leaves, leaf);
                    }
                    break 'next;
                }
                let write_idx = KnaMapDestructivelyMergeWithClosure::<
                    u32,
                    MockAvailableExpression,
                    4,
                    MergeFunc,
                    NeverKeepLhsOnly,
                    LeafNode_2<u32, MockAvailableExpression, 4>,
                    MergeFunc,
                    NeverKeepLhsOnly,
                    5,
                >::call(
                    &raw const process_leaf,
                    &raw mut leaf,
                    tree_detached && (*leaf).base.ref_count == 1,
                    move |l: *mut *mut LeafNode_2<u32, MockAvailableExpression, 4>| {
                        ensure_detached();
                        if (**l).base.ref_count > 1 {
                            *l = Self::unshare_leaf(this, *l);
                        }
                    },
                );
                if write_idx == 0 {
                    ensure_detached();
                    Self::release(this, leaf as *mut TreeNodeBase<u32, MockAvailableExpression, 4>);
                    break 'next;
                }
                if write_idx < old_count {
                    (*leaf).base.num_keys = write_idx as u16;
                }
                new_total_size = new_total_size.wrapping_add(write_idx);
                if tree_detached {
                    Self::append_or_coalesce_leaf::<{ maglev_kna_map::MIN_KEYS }>(this, out_leaves, leaf);
                }
            }
            leaf_idx = leaf_idx.wrapping_add(1);
        }
        if !tree_detached {
            return;
        }
        Self::build_tree_from_leaves::<{ maglev_kna_map::MAX_CHILDREN }, { maglev_kna_map::MIN_KEYS }>(
            this,
            out_leaves,
            new_total_size,
        );
    }

    #[inline]
    pub unsafe fn can_skip_shared_range<MergeFunc: Copy>(
        first: *mut pair<u32, MockAvailableExpression>,
        last: *mut pair<u32, MockAvailableExpression>,
        merge: *mut MergeFunc,
    ) -> bool
    where
        MergeFunc: CallI32<*const u32, MockAvailableExpression, MockAvailableExpression>,
    {
        let mut it = first;
        while it != last {
            let temp_val = (*it).second;
            if !<MergeFunc as CallI32<*const u32, MockAvailableExpression, MockAvailableExpression>>::call(
                merge,
                &raw const (*it).first,
                temp_val,
                (*it).second,
            ) {
                return false;
            }
            it = it.add(1);
        }
        true
    }

    #[inline]
    pub unsafe fn can_skip_shared_range_2_const_iterators<MergeFunc: Copy>(
        first: KnaMapConstIteratorMockAvailableExpression,
        last: KnaMapConstIteratorMockAvailableExpression,
        merge: *mut MergeFunc,
    ) -> bool
    where
        MergeFunc: CallI32<*const u32, MockAvailableExpression, MockAvailableExpression>,
    {
        let mut it = first;
        while KnaMapConstIteratorMockAvailableExpression::ne(&raw const it, &raw const last) {
            let temp_val = (*KnaMapConstIteratorMockAvailableExpression::arrow(&raw const it)).second;
            if !<MergeFunc as CallI32<*const u32, MockAvailableExpression, MockAvailableExpression>>::call(
                merge,
                &raw const (*KnaMapConstIteratorMockAvailableExpression::arrow(&raw const it)).first,
                temp_val,
                (*KnaMapConstIteratorMockAvailableExpression::arrow(&raw const it)).second,
            ) {
                return false;
            }
            KnaMapConstIteratorMockAvailableExpression::inc(&raw mut it);
        }
        true
    }
}

impl KnaMapPropertyKey {
    #[inline]
    pub unsafe fn destructively_merge_with_value_node(
        this: *mut Self,
        rhs: *const Self,
        merge: *mut KnownNodeAspectsMergeForLoopClosure_2,
        keep_lhs_only: *mut KnownNodeAspectsMergeForLoopClosure_4,
    ) {
        // DCHECK_NE(this, &rhs);
        // DCHECK_EQ(pool->zone, rhs.pool->zone);
        if (*this).root.is_null() {
            return;
        }
        if (*rhs).root.is_null() {
            Self::erase_if_2(
                this,
                &mut KnaMapDestructivelyMergeWithClosureValueNodeKnaMapMergeForLoopClosureMergeForLoopClosure {
                    keep_lhs_only,
                    _of: PhantomData,
                },
            );
            return;
        }
        if Self::is_shared_with(this, rhs)
            && Self::can_skip_shared_range::<false, _, _>(Self::begin(this), Self::end(this), merge)
        {
            return;
        }
        let mut rhs_it = Self::begin(rhs);
        let mut rhs_end = Self::end(rhs);
        let mut eval_entry =
            KnaMapDestructivelyMergeWithClosureValueNodeKnaMapMergeForLoopClosureMergeForLoopClosure_2 {
                merge,
                _of: PhantomData,
            };
        let process_leaf = KnaMapDestructivelyMergeWithClosureValueNodeKnaMapMergeForLoopClosureMergeForLoopClosure_3 {
            rhs_it: &raw mut rhs_it,
            rhs_end: &raw mut rhs_end,
            eval_entry: &raw mut eval_entry,
            keep_lhs_only,
            _of: PhantomData,
        };
        if (*(*this).root).is_leaf {
            let mut leaf = (*this).root as *mut LeafNodePropertyKey;
            let old_count = (*leaf).base.num_keys as usize;
            let write_idx =
                KnaMapDestructivelyMergeWithClosureValueNodeKnaMapMergeForLoopClosureMergeForLoopClosure_3::call(
                    &raw const process_leaf,
                    &raw mut leaf,
                    (*leaf).base.ref_count == 1,
                    move |l: *mut *mut LeafNodePropertyKey| {
                        *l = Self::unshare_leaf_2(this, *l);
                        (*this).root = *l as *mut TreeNodeBasePropertyKey;
                    },
                );
            if write_idx == old_count {
                return;
            }
            if write_idx == 0 {
                Self::release_2(this, (*this).root);
                (*this).root = ptr::null_mut();
                (*this).size = 0;
                return;
            }
            for i in write_idx..old_count {
                PairPropertyKey::destroy::<(), 0>(LeafNodePropertyKey::entries_mut(leaf).add(i));
            }
            (*leaf).base.num_keys = write_idx as u16;
            (*this).size = write_idx as u32;
            return;
        }
        rt::object!(
            SmallVector<*mut LeafNodePropertyKey, 64>,
            old_leaves = <SmallVector<*mut LeafNodePropertyKey, 64>>::construct::<{ INLINE_SIZE_64 }>()
        );
        Self::collect_leaves((*this).root, old_leaves);
        rt::object!(
            SmallVector<*mut LeafNodePropertyKey, 64>,
            out_leaves = <SmallVector<*mut LeafNodePropertyKey, 64>>::construct::<{ INLINE_SIZE_64 }>()
        );
        let mut tree_detached = false;
        let mut leaf_idx: usize = 0;
        let ensure_detached = {
            let tree_detached = &raw mut tree_detached;
            let leaf_idx = &raw const leaf_idx;
            move || {
                if *tree_detached {
                    return;
                }
                *tree_detached = true;
                for l in rt::values(SmallVector::begin_mut(old_leaves), SmallVector::end_mut(old_leaves)) {
                    Self::add_ref(l as *mut TreeNodeBasePropertyKey);
                }
                Self::release_2(this, (*this).root);
                (*this).root = ptr::null_mut();
                SmallVector::reserve(out_leaves, SmallVector::size(old_leaves));
                let mut j: usize = 0;
                while j < *leaf_idx {
                    SmallVector::push_back(out_leaves, *SmallVector::index_mut(old_leaves, j));
                    j += 1;
                }
            }
        };
        let mut new_total_size: usize = 0;
        while leaf_idx < SmallVector::size(old_leaves) {
            'next: {
                let mut leaf = *SmallVector::index_mut(old_leaves, leaf_idx);
                let old_count = (*leaf).base.num_keys as usize;
                let first_k = LeafNodePropertyKey::key(leaf, 0);
                while KnaMapConstIteratorValueNodeKnaMap::ne(&raw const rhs_it, &raw const rhs_end)
                    && (*KnaMapConstIteratorValueNodeKnaMap::arrow(&raw const rhs_it)).first.lt(*first_k)
                {
                    KnaMapConstIteratorValueNodeKnaMap::inc(&raw mut rhs_it);
                }
                if KnaMapConstIteratorValueNodeKnaMap::ne(&raw const rhs_it, &raw const rhs_end)
                    && KnaMapConstIteratorValueNodeKnaMap::current_leaf(&raw const rhs_it)
                        == leaf as *const LeafNodePropertyKey
                    && Self::can_skip_shared_range::<false, _, _>(
                        LeafNodePropertyKey::entries_mut(leaf),
                        LeafNodePropertyKey::entries_mut(leaf).add(old_count),
                        merge,
                    )
                {
                    // DCHECK_EQ(rhs_it.current_index(), 0);
                    KnaMapConstIteratorValueNodeKnaMap::skip_current_leaf(&raw mut rhs_it);
                    new_total_size = new_total_size.wrapping_add(old_count);
                    if tree_detached {
                        Self::append_or_coalesce_leaf_3::<{ MIN_KEYS }>(this, out_leaves, leaf);
                    }
                    break 'next;
                }
                let write_idx =
                    KnaMapDestructivelyMergeWithClosureValueNodeKnaMapMergeForLoopClosureMergeForLoopClosure_3::call(
                        &raw const process_leaf,
                        &raw mut leaf,
                        tree_detached && (*leaf).base.ref_count == 1,
                        move |l: *mut *mut LeafNodePropertyKey| {
                            ensure_detached();
                            if (**l).base.ref_count > 1 {
                                *l = Self::unshare_leaf_2(this, *l);
                            }
                        },
                    );
                if write_idx == 0 {
                    ensure_detached();
                    Self::release_2(this, leaf as *mut TreeNodeBasePropertyKey);
                    break 'next;
                }
                if write_idx < old_count {
                    for i in write_idx..old_count {
                        PairPropertyKey::destroy::<(), 0>(LeafNodePropertyKey::entries_mut(leaf).add(i));
                    }
                    (*leaf).base.num_keys = write_idx as u16;
                }
                new_total_size = new_total_size.wrapping_add(write_idx);
                if tree_detached {
                    Self::append_or_coalesce_leaf_3::<{ MIN_KEYS }>(this, out_leaves, leaf);
                }
            }
            leaf_idx = leaf_idx.wrapping_add(1);
        }
        if !tree_detached {
            return;
        }
        Self::build_tree_from_leaves::<{ MAX_CHILDREN }, { MIN_KEYS }>(this, out_leaves, new_total_size);
    }

    #[inline]
    pub unsafe fn includes(
        this: *const Self,
        bs: *const Self,
        compare: *const IsCompatibleWithLoopHeaderClosure,
        is_empty: MaybeEmptyAspectIncludesClosure,
    ) -> bool {
        if Self::is_shared_with(this, bs) {
            return true;
        }
        let mut a = Self::begin(this);
        let mut b = Self::begin(bs);
        while KnaMapConstIteratorValueNodeKnaMap::ne(&raw const a, &Self::end(this)) {
            if KnaMapConstIteratorValueNodeKnaMap::ne(&raw const b, &Self::end(bs))
                && KnaMapConstIteratorValueNodeKnaMap::current_leaf(&raw const a)
                    == KnaMapConstIteratorValueNodeKnaMap::current_leaf(&raw const b)
                && KnaMapConstIteratorValueNodeKnaMap::current_index(&raw const a)
                    == KnaMapConstIteratorValueNodeKnaMap::current_index(&raw const b)
            {
                KnaMapConstIteratorValueNodeKnaMap::skip_current_leaf(&raw mut a);
                KnaMapConstIteratorValueNodeKnaMap::skip_current_leaf(&raw mut b);
                continue;
            }
            if MaybeEmptyAspectIncludesClosure::call(
                &raw const is_empty,
                &raw const (*KnaMapConstIteratorValueNodeKnaMap::arrow(&raw const a)).second,
            ) {
                KnaMapConstIteratorValueNodeKnaMap::inc(&raw mut a);
                continue;
            }
            if KnaMapConstIteratorValueNodeKnaMap::eq(&raw const b, &Self::end(bs)) {
                return false;
            }
            while (*KnaMapConstIteratorValueNodeKnaMap::arrow(&raw const b))
                .first
                .lt((*KnaMapConstIteratorValueNodeKnaMap::arrow(&raw const a)).first)
            {
                KnaMapConstIteratorValueNodeKnaMap::inc(&raw mut b);
                if KnaMapConstIteratorValueNodeKnaMap::eq(&raw const b, &Self::end(bs)) {
                    return false;
                }
            }
            if !(*KnaMapConstIteratorValueNodeKnaMap::arrow(&raw const a))
                .first
                .eq((*KnaMapConstIteratorValueNodeKnaMap::arrow(&raw const b)).first)
            {
                return false;
            }
            if !IsCompatibleWithLoopHeaderClosure::call(
                compare,
                &raw const (*KnaMapConstIteratorValueNodeKnaMap::arrow(&raw const a)).second,
                &raw const (*KnaMapConstIteratorValueNodeKnaMap::arrow(&raw const b)).second,
            ) {
                return false;
            }
            KnaMapConstIteratorValueNodeKnaMap::inc(&raw mut a);
            KnaMapConstIteratorValueNodeKnaMap::inc(&raw mut b);
        }
        true
    }

    #[inline]
    pub unsafe fn find_child_index(node: *const InternalNodePropertyKey, k: *const PropertyKey) -> usize {
        let mut i: usize = 0;
        let count = (*node).base.num_keys as usize;
        let keys = InternalNodePropertyKey::keys(node);
        while i < count && !(*k).lt(*keys.add(i)) {
            i += 1;
        }
        i
    }

    #[inline]
    pub unsafe fn lower_bound(leaf: *const LeafNodePropertyKey, k: *const PropertyKey) -> usize {
        let mut i: usize = 0;
        let count = (*leaf).base.num_keys as usize;
        let entries = LeafNodePropertyKey::entries(leaf);
        while i < count && (*entries.add(i)).first.lt(*k) {
            i += 1;
        }
        i
    }

    #[inline]
    pub unsafe fn find_const_iterator(this: *const Self, k: *const PropertyKey) -> KnaMapConstIteratorValueNodeKnaMap {
        if (*this).root.is_null() {
            return {
                rt::local!(v = KnaMapConstIteratorValueNodeKnaMap::construct());
                *v
            };
        }
        let mut curr = (*this).root as *const TreeNodeBasePropertyKey;
        while !(*curr).is_leaf {
            let internal = curr as *const InternalNodePropertyKey;
            curr = *(&raw const (*internal).children as *const *mut TreeNodeBasePropertyKey)
                .add(Self::find_child_index(internal, k));
        }
        let leaf = curr as *const LeafNodePropertyKey;
        let pos = Self::lower_bound(leaf, k);
        if pos < (*leaf).base.num_keys as usize && (*LeafNodePropertyKey::key(leaf, pos)).eq(*k) {
            return {
                rt::local!(v = KnaMapConstIteratorValueNodeKnaMap::construct_with_leaf(leaf, pos as u16));
                *v
            };
        }
        {
            rt::local!(v = KnaMapConstIteratorValueNodeKnaMap::construct());
            *v
        }
    }

    #[inline]
    pub unsafe fn find_mutable_entry(this: *mut Self, k: *const PropertyKey) -> *mut PairPropertyKey {
        if (*this).root.is_null() {
            return ptr::null_mut();
        }
        rt::local!(path, [PathEntryPropertyKey; MAX_DEPTH]);
        let mut depth: usize = 0;
        let mut curr = (*this).root;
        while !(*curr).is_leaf {
            let internal = curr as *mut InternalNodePropertyKey;
            let idx = Self::find_child_index(internal, k);
            // DCHECK_LT(depth, MAX_DEPTH);
            *(path as *mut PathEntryPropertyKey).add(depth) =
                PathEntryPropertyKey { parent: internal, child_idx: idx as u16, _of: PhantomData };
            depth = depth.wrapping_add(1);
            curr = *(&raw mut (*internal).children as *mut *mut TreeNodeBasePropertyKey).add(idx);
        }
        let mut leaf = curr as *mut LeafNodePropertyKey;
        let pos = Self::lower_bound(leaf, k);
        if pos == (*leaf).base.num_keys as usize || !(*LeafNodePropertyKey::key(leaf, pos)).eq(*k) {
            return ptr::null_mut();
        }
        leaf = Self::unshare_path_to_leaf(this, path as *mut PathEntryPropertyKey, depth, leaf);
        LeafNodePropertyKey::entries_mut(leaf).add(pos)
    }

    #[inline]
    pub unsafe fn insert_impl(
        this: *mut Self,
        k: *const PropertyKey,
        args: *mut *mut KnaMapPoolValueNode,
    ) -> pair<*mut PairPropertyKey, bool> {
        if (*this).root.is_null() {
            let mut leaf = Self::alloc_leaf(this);
            let res = Self::insert_into_non_full_leaf_kna_map_pool(leaf, 0, k, args);
            (*this).root = leaf as *mut TreeNodeBasePropertyKey;
            (*this).size = 1;
            return pair::with_u1(res, true);
        }
        rt::local!(path, [PathEntryPropertyKey; MAX_DEPTH]);
        let mut depth: usize = 0;
        let mut curr = (*this).root;
        while !(*curr).is_leaf {
            let internal = curr as *mut InternalNodePropertyKey;
            let idx = Self::find_child_index(internal, k);
            // DCHECK_LT(depth, MAX_DEPTH);
            *(path as *mut PathEntryPropertyKey).add(depth) =
                PathEntryPropertyKey { parent: internal, child_idx: idx as u16, _of: PhantomData };
            depth = depth.wrapping_add(1);
            curr = *(&raw mut (*internal).children as *mut *mut TreeNodeBasePropertyKey).add(idx);
        }
        let mut leaf = curr as *mut LeafNodePropertyKey;
        let pos = Self::lower_bound(leaf, k);
        leaf = Self::unshare_path_to_leaf(this, path as *mut PathEntryPropertyKey, depth, leaf);
        if pos < (*leaf).base.num_keys as usize && (*LeafNodePropertyKey::key(leaf, pos)).eq(*k) {
            return pair::with_u1(LeafNodePropertyKey::entries_mut(leaf).add(pos), false);
        }
        (*this).size = (*this).size.wrapping_add(1);
        if (*leaf).base.num_keys < 8 {
            return pair::with_u1(Self::insert_into_non_full_leaf_kna_map_pool(leaf, pos, k, args), true);
        }
        // Split full leaf into `leaf` (left) and `right`.
        let right = Self::alloc_leaf(this);
        let left_entries = LeafNodePropertyKey::entries_mut(leaf);
        let right_entries = LeafNodePropertyKey::entries_mut(right);
        let inserted_ptr: *mut PairPropertyKey = if pos <= MIN_KEYS {
            for i in 0..MIN_KEYS {
                rt::new_at(
                    right_entries.add(i),
                    PairPropertyKey::new_move_pair_move::<(), false, (), (), false>(
                        left_entries.add(MIN_KEYS.wrapping_add(i)),
                    ),
                );
                PairPropertyKey::destroy::<(), 0>(left_entries.add(MIN_KEYS.wrapping_add(i)));
            }
            (*right).base.num_keys = MIN_KEYS as u16;
            (*leaf).base.num_keys = MIN_KEYS as u16;
            Self::insert_into_non_full_leaf_kna_map_pool(leaf, pos, k, args)
        } else {
            let split = MIN_KEYS + 1;
            let right_initial: usize = 8 - (MIN_KEYS + 1);
            for i in 0..right_initial {
                rt::new_at(
                    right_entries.add(i),
                    PairPropertyKey::new_move_pair_move::<(), false, (), (), false>(
                        left_entries.add(split.wrapping_add(i)),
                    ),
                );
                PairPropertyKey::destroy::<(), 0>(left_entries.add(split.wrapping_add(i)));
            }
            (*leaf).base.num_keys = split as u16;
            (*right).base.num_keys = right_initial as u16;
            Self::insert_into_non_full_leaf_kna_map_pool(right, pos.wrapping_sub(split), k, args)
        };
        let mut up_key = *LeafNodePropertyKey::key(right, 0);
        let mut up_child = right as *mut TreeNodeBasePropertyKey;
        let mut d = (depth as i32).wrapping_sub(1);
        while d >= 0 {
            {
                let parent = (*(path as *mut PathEntryPropertyKey).offset(d as isize)).parent;
                let idx = (*(path as *mut PathEntryPropertyKey).offset(d as isize)).child_idx as usize;
                let p_count = (*parent).base.num_keys as usize;
                if p_count < 8 {
                    let p_keys = InternalNodePropertyKey::keys_mut(parent);
                    let mut i = p_count;
                    while i > idx {
                        Self::set_key(parent, i, *p_keys.add(i - 1));
                        *(&raw mut (*parent).children as *mut *mut TreeNodeBasePropertyKey).add(i.wrapping_add(1)) =
                            *(&raw mut (*parent).children as *mut *mut TreeNodeBasePropertyKey).add(i);
                        i -= 1;
                    }
                    Self::set_key(parent, idx, up_key);
                    *(&raw mut (*parent).children as *mut *mut TreeNodeBasePropertyKey).add(idx + 1) = up_child;
                    (*parent).base.num_keys = (p_count + 1) as u16;
                    return pair::with_u1(inserted_ptr, true);
                }
                // Split full InternalNode `parent`.
                rt::local!(tmp_keys_buf, rt::Align8<[i8; 72]>);
                let tmp_keys = launder(&raw mut (*tmp_keys_buf).0 as *mut PropertyKey);
                rt::local!(tmp_children, [*mut TreeNodeBasePropertyKey; 10]);
                let p_keys = InternalNodePropertyKey::keys_mut(parent) as *const PropertyKey;
                for i in 0..idx {
                    rt::new_at(tmp_keys.add(i), *p_keys.add(i));
                    *(tmp_children as *mut *mut TreeNodeBasePropertyKey).add(i) =
                        *(&raw mut (*parent).children as *mut *mut TreeNodeBasePropertyKey).add(i);
                }
                *(tmp_children as *mut *mut TreeNodeBasePropertyKey).add(idx) =
                    *(&raw mut (*parent).children as *mut *mut TreeNodeBasePropertyKey).add(idx);
                rt::new_at(tmp_keys.add(idx), up_key);
                *(tmp_children as *mut *mut TreeNodeBasePropertyKey).add(idx + 1) = up_child;
                for i in idx..8 {
                    rt::new_at(tmp_keys.add(i + 1), *p_keys.add(i));
                    *(tmp_children as *mut *mut TreeNodeBasePropertyKey).add(i.wrapping_add(2)) =
                        *(&raw mut (*parent).children as *mut *mut TreeNodeBasePropertyKey).add(i + 1);
                }
                (*parent).base.num_keys = MIN_KEYS as u16;
                for i in 0..MIN_KEYS {
                    Self::set_key(parent, i, *tmp_keys.add(i));
                    *(&raw mut (*parent).children as *mut *mut TreeNodeBasePropertyKey).add(i) =
                        *(tmp_children as *mut *mut TreeNodeBasePropertyKey).add(i);
                }
                (*parent).children[MIN_KEYS] = (*tmp_children)[MIN_KEYS];
                let right_internal = Self::alloc_internal(this);
                (*right_internal).base.num_keys = MIN_KEYS as u16;
                for i in 0..MIN_KEYS {
                    Self::set_key(right_internal, i, *tmp_keys.add((MIN_KEYS + 1).wrapping_add(i)));
                    *(&raw mut (*right_internal).children as *mut *mut TreeNodeBasePropertyKey).add(i) =
                        *(tmp_children as *mut *mut TreeNodeBasePropertyKey).add((MIN_KEYS + 1).wrapping_add(i));
                }
                (*right_internal).children[MIN_KEYS] = (*tmp_children)[8 + 1];
                up_key = *tmp_keys.add(MIN_KEYS);
                up_child = right_internal as *mut TreeNodeBasePropertyKey;
            }
            d -= 1;
        }
        check_lt!(depth.wrapping_add(1));
        let new_root = Self::alloc_internal(this);
        (*new_root).base.num_keys = 1;
        Self::set_key(new_root, 0, up_key);
        (*new_root).children[0] = (*this).root;
        (*new_root).children[1] = up_child;
        (*this).root = new_root as *mut TreeNodeBasePropertyKey;
        pair::with_u1(inserted_ptr, true)
    }
}

impl<Value: Copy> KnaMap<*mut ValueNode, Value, 8, 9> {
    #[inline]
    pub unsafe fn destructively_merge_with<MergeFunc: Copy>(
        this: *mut Self,
        rhs: *const Self,
        merge: *mut MergeFunc,
        keep_lhs_only: *mut NeverKeepLhsOnly,
    ) where
        SmallVector<*mut TreeNodeBase<*mut ValueNode, Value>, 64>: rt::Destroy,
        SmallVector<*mut LeafNode<*mut ValueNode, Value>, 64>: rt::Destroy,
        Self: Release<*mut ValueNode, Value, 8>
            + CanSkipSharedRange<
                KnaMapConstIterator<*mut ValueNode, Value, 8, LeafNode<*mut ValueNode, Value>, 9>,
                *mut MergeFunc,
                true,
                false,
                MergeFunc,
            > + CanSkipSharedRange<*mut pair<*mut ValueNode, Value>, *mut MergeFunc, true, false, MergeFunc>,
        KnaMapDestructivelyMergeWithClosure<
            *mut ValueNode,
            Value,
            8,
            MergeFunc,
            NeverKeepLhsOnly,
            LeafNode<*mut ValueNode, Value>,
            MergeFunc,
            NeverKeepLhsOnly,
            9,
        >: CallWithLeaf_5<Value> + CallWithLeaf_5<Value>,
    {
        // DCHECK_NE(this, &rhs);
        // DCHECK_EQ(pool->zone, rhs.pool->zone);
        if (*this).root.is_null() {
            return;
        }
        if (*rhs).root.is_null() {
            Self::clear(this);
            return;
        }
        if Self::is_shared_with(this, rhs)
            && <Self as CanSkipSharedRange<
                KnaMapConstIterator<*mut ValueNode, Value, 8, LeafNode<*mut ValueNode, Value>, 9>,
                *mut MergeFunc,
                true,
                false,
                MergeFunc,
            >>::can_skip_shared_range(Self::begin(this), Self::end(this), merge)
        {
            return;
        }
        let mut rhs_it = Self::begin(rhs);
        let mut rhs_end = Self::end(rhs);
        let mut eval_entry =
            KnaMapDestructivelyMergeWithClosure_2::<*mut ValueNode, Value, 8, MergeFunc, NeverKeepLhsOnly, MergeFunc> {
                merge,
                _of: PhantomData,
            };
        let process_leaf = KnaMapDestructivelyMergeWithClosure::<
            *mut ValueNode,
            Value,
            8,
            MergeFunc,
            NeverKeepLhsOnly,
            LeafNode<*mut ValueNode, Value>,
            MergeFunc,
            NeverKeepLhsOnly,
            9,
        > {
            rhs_it: &raw mut rhs_it,
            rhs_end: &raw mut rhs_end,
            eval_entry: &raw mut eval_entry,
            keep_lhs_only,
            _of: PhantomData,
        };
        if (*(*this).root).is_leaf {
            let mut leaf = (*this).root as *mut LeafNode<*mut ValueNode, Value>;
            let old_count = (*leaf).base.num_keys as usize;
            let write_idx = <KnaMapDestructivelyMergeWithClosure<
                *mut ValueNode,
                Value,
                8,
                MergeFunc,
                NeverKeepLhsOnly,
                LeafNode<*mut ValueNode, Value>,
                MergeFunc,
                NeverKeepLhsOnly,
                9,
            > as CallWithLeaf_5<Value>>::call(
                &raw const process_leaf,
                &raw mut leaf,
                (*leaf).base.ref_count == 1,
                move |l: *mut *mut LeafNode<*mut ValueNode, Value>| {
                    *l = Self::unshare_leaf(this, *l);
                    (*this).root = *l as *mut TreeNodeBase<*mut ValueNode, Value>;
                },
            );
            if write_idx == old_count {
                return;
            }
            if write_idx == 0 {
                Self::release(this, (*this).root);
                (*this).root = ptr::null_mut();
                (*this).size = 0;
                return;
            }
            (*leaf).base.num_keys = write_idx as u16;
            (*this).size = write_idx as u32;
            return;
        }
        rt::object!(
            SmallVector<*mut LeafNode<*mut ValueNode, Value>, 64>,
            old_leaves = <SmallVector<*mut LeafNode<*mut ValueNode, Value>, 64>>::construct::<{ INLINE_SIZE_64 }>()
        );
        Self::collect_leaves((*this).root, old_leaves);
        rt::object!(
            SmallVector<*mut LeafNode<*mut ValueNode, Value>, 64>,
            out_leaves = <SmallVector<*mut LeafNode<*mut ValueNode, Value>, 64>>::construct::<{ INLINE_SIZE_64 }>()
        );
        let mut tree_detached = false;
        let mut leaf_idx: usize = 0;
        let ensure_detached = {
            let tree_detached = &raw mut tree_detached;
            let leaf_idx = &raw const leaf_idx;
            move || {
                if *tree_detached {
                    return;
                }
                *tree_detached = true;
                for l in rt::values(SmallVector::begin_mut(old_leaves), SmallVector::end_mut(old_leaves)) {
                    Self::add_ref(l as *mut TreeNodeBase<*mut ValueNode, Value>);
                }
                Self::release(this, (*this).root);
                (*this).root = ptr::null_mut();
                SmallVector::reserve(out_leaves, SmallVector::size(old_leaves));
                let mut j: usize = 0;
                while j < *leaf_idx {
                    SmallVector::push_back(out_leaves, *SmallVector::index_mut(old_leaves, j));
                    j += 1;
                }
            }
        };
        let mut new_total_size: usize = 0;
        while leaf_idx < SmallVector::size(old_leaves) {
            'next: {
                let mut leaf = *SmallVector::index_mut(old_leaves, leaf_idx);
                let old_count = (*leaf).base.num_keys as usize;
                let first_k = LeafNode::key(leaf, 0);
                while KnaMapConstIterator::ne(&raw const rhs_it, &raw const rhs_end)
                    && (*KnaMapConstIterator::arrow(&raw const rhs_it)).first < *first_k
                {
                    KnaMapConstIterator::<*mut ValueNode, Value, 8, LeafNode<*mut ValueNode, Value>, 9>::inc(
                        &raw mut rhs_it,
                    );
                }
                if KnaMapConstIterator::ne(&raw const rhs_it, &raw const rhs_end)
                    && KnaMapConstIterator::current_leaf(&raw const rhs_it)
                        == leaf as *const LeafNode<*mut ValueNode, Value>
                    && <Self as CanSkipSharedRange<
                        *mut pair<*mut ValueNode, Value>,
                        *mut MergeFunc,
                        true,
                        false,
                        MergeFunc,
                    >>::can_skip_shared_range(
                        LeafNode::entries_mut(leaf),
                        LeafNode::entries_mut(leaf).add(old_count),
                        merge,
                    )
                {
                    // DCHECK_EQ(rhs_it.current_index(), 0);
                    KnaMapConstIterator::skip_current_leaf(&raw mut rhs_it);
                    new_total_size = new_total_size.wrapping_add(old_count);
                    if tree_detached {
                        Self::append_or_coalesce_leaf(this, out_leaves, leaf);
                    }
                    break 'next;
                }
                let write_idx = <KnaMapDestructivelyMergeWithClosure<
                    *mut ValueNode,
                    Value,
                    8,
                    MergeFunc,
                    NeverKeepLhsOnly,
                    LeafNode<*mut ValueNode, Value>,
                    MergeFunc,
                    NeverKeepLhsOnly,
                    9,
                > as CallWithLeaf_5<Value>>::call(
                    &raw const process_leaf,
                    &raw mut leaf,
                    tree_detached && (*leaf).base.ref_count == 1,
                    move |l: *mut *mut LeafNode<*mut ValueNode, Value>| {
                        ensure_detached();
                        if (**l).base.ref_count > 1 {
                            *l = Self::unshare_leaf(this, *l);
                        }
                    },
                );
                if write_idx == 0 {
                    ensure_detached();
                    Self::release(this, leaf as *mut TreeNodeBase<*mut ValueNode, Value>);
                    break 'next;
                }
                if write_idx < old_count {
                    (*leaf).base.num_keys = write_idx as u16;
                }
                new_total_size = new_total_size.wrapping_add(write_idx);
                if tree_detached {
                    Self::append_or_coalesce_leaf(this, out_leaves, leaf);
                }
            }
            leaf_idx = leaf_idx.wrapping_add(1);
        }
        if !tree_detached {
            return;
        }
        Self::build_tree_from_leaves::<{ MAX_CHILDREN }, { MIN_KEYS }>(this, out_leaves, new_total_size);
    }

    #[inline]
    pub unsafe fn find_child_index(
        node: *const InternalNode<*mut ValueNode, Value, 8, 9>,
        k: *const *mut ValueNode,
    ) -> usize {
        let mut i: usize = 0;
        let count = (*node).base.num_keys as usize;
        let keys = InternalNode::keys(node);
        while i < count && *k >= *keys.add(i) {
            i += 1;
        }
        i
    }

    #[inline]
    pub unsafe fn lower_bound(leaf: *const LeafNode<*mut ValueNode, Value>, k: *const *mut ValueNode) -> usize {
        let mut i: usize = 0;
        let count = (*leaf).base.num_keys as usize;
        let entries = LeafNode::entries(leaf);
        while i < count && (*entries.add(i)).first < *k {
            i += 1;
        }
        i
    }

    #[inline]
    pub unsafe fn find_const_iterator(
        this: *const Self,
        k: *const *mut ValueNode,
    ) -> KnaMapConstIterator<*mut ValueNode, Value, 8, LeafNode<*mut ValueNode, Value>, 9> {
        if (*this).root.is_null() {
            return {
                rt::local!(
                    v = KnaMapConstIterator::<*mut ValueNode, Value, 8, LeafNode<*mut ValueNode, Value>, 9>::construct(
                    )
                );
                *v
            };
        }
        let mut curr = (*this).root as *const TreeNodeBase<*mut ValueNode, Value>;
        while !(*curr).is_leaf {
            let internal = curr as *const InternalNode<*mut ValueNode, Value, 8, 9>;
            curr = *(&raw const (*internal).children as *const *mut TreeNodeBase<*mut ValueNode, Value>)
                .add(Self::find_child_index(internal, k));
        }
        let leaf = curr as *const LeafNode<*mut ValueNode, Value>;
        let pos = Self::lower_bound(leaf, k);
        if pos < (*leaf).base.num_keys as usize && *LeafNode::key(leaf, pos) == *k {
            return {
                rt::local!(v = KnaMapConstIterator::<*mut ValueNode, Value, 8, LeafNode<*mut ValueNode, Value>, 9>::construct_with_leaf(leaf, pos as u16));
                *v
            };
        }
        {
            rt::local!(
                v = KnaMapConstIterator::<*mut ValueNode, Value, 8, LeafNode<*mut ValueNode, Value>, 9>::construct()
            );
            *v
        }
    }

    #[inline]
    pub unsafe fn insert_impl(this: *mut Self, k: *const *mut ValueNode) -> pair<*mut pair<*mut ValueNode, Value>, bool>
    where
        Self: InsertIntoNonFullLeafValueNode<Value> + UnshareLeaf<*mut ValueNode, Value, 8>,
    {
        if (*this).root.is_null() {
            let mut leaf = Self::alloc_leaf(this);
            let res = <Self as InsertIntoNonFullLeafValueNode<Value>>::insert_into_non_full_leaf(leaf, 0, k);
            (*this).root = leaf as *mut TreeNodeBase<*mut ValueNode, Value>;
            (*this).size = 1;
            return pair::with_u1(res, true);
        }
        rt::local!(path, [PathEntry<*mut ValueNode, Value, 8, 9>; MAX_DEPTH]);
        let mut depth: usize = 0;
        let mut curr = (*this).root;
        while !(*curr).is_leaf {
            let internal = curr as *mut InternalNode<*mut ValueNode, Value, 8, 9>;
            let idx = Self::find_child_index(internal, k);
            // DCHECK_LT(depth, MAX_DEPTH);
            *(path as *mut PathEntry<*mut ValueNode, Value, 8, 9>).add(depth) =
                PathEntry::<*mut ValueNode, Value, 8, 9> { parent: internal, child_idx: idx as u16, _of: PhantomData };
            depth = depth.wrapping_add(1);
            curr = *(&raw mut (*internal).children as *mut *mut TreeNodeBase<*mut ValueNode, Value>).add(idx);
        }
        let mut leaf = curr as *mut LeafNode<*mut ValueNode, Value>;
        let pos = Self::lower_bound(leaf, k);
        leaf = Self::unshare_path_to_leaf(this, path as *mut PathEntry<*mut ValueNode, Value, 8, 9>, depth, leaf);
        if pos < (*leaf).base.num_keys as usize && *LeafNode::key(leaf, pos) == *k {
            return pair::with_u1(LeafNode::entries_mut(leaf).add(pos), false);
        }
        (*this).size = (*this).size.wrapping_add(1);
        if (*leaf).base.num_keys < 8 {
            return pair::with_u1(
                <Self as InsertIntoNonFullLeafValueNode<Value>>::insert_into_non_full_leaf(leaf, pos, k),
                true,
            );
        }
        // Split full leaf into `leaf` (left) and `right`.
        let right = Self::alloc_leaf(this);
        let left_entries = LeafNode::entries_mut(leaf);
        let right_entries = LeafNode::entries_mut(right);
        let inserted_ptr: *mut pair<*mut ValueNode, Value> = if pos <= MIN_KEYS {
            for i in 0..MIN_KEYS {
                rt::new_at(right_entries.add(i), *left_entries.add(MIN_KEYS.wrapping_add(i)));
            }
            (*right).base.num_keys = MIN_KEYS as u16;
            (*leaf).base.num_keys = MIN_KEYS as u16;
            <Self as InsertIntoNonFullLeafValueNode<Value>>::insert_into_non_full_leaf(leaf, pos, k)
        } else {
            let split = MIN_KEYS + 1;
            let right_initial: usize = 8 - (MIN_KEYS + 1);
            for i in 0..right_initial {
                rt::new_at(right_entries.add(i), *left_entries.add(split.wrapping_add(i)));
            }
            (*leaf).base.num_keys = split as u16;
            (*right).base.num_keys = right_initial as u16;
            <Self as InsertIntoNonFullLeafValueNode<Value>>::insert_into_non_full_leaf(
                right,
                pos.wrapping_sub(split),
                k,
            )
        };
        let mut up_key = *LeafNode::key(right, 0);
        let mut up_child = right as *mut TreeNodeBase<*mut ValueNode, Value>;
        let mut d = (depth as i32).wrapping_sub(1);
        while d >= 0 {
            {
                let parent = (*(path as *mut PathEntry<*mut ValueNode, Value, 8, 9>).offset(d as isize)).parent;
                let idx =
                    (*(path as *mut PathEntry<*mut ValueNode, Value, 8, 9>).offset(d as isize)).child_idx as usize;
                let p_count = (*parent).base.num_keys as usize;
                if p_count < 8 {
                    let p_keys = InternalNode::keys_mut(parent);
                    let mut i = p_count;
                    while i > idx {
                        Self::set_key(parent, i, *p_keys.add(i - 1));
                        *(&raw mut (*parent).children as *mut *mut TreeNodeBase<*mut ValueNode, Value>)
                            .add(i.wrapping_add(1)) =
                            *(&raw mut (*parent).children as *mut *mut TreeNodeBase<*mut ValueNode, Value>).add(i);
                        i -= 1;
                    }
                    Self::set_key(parent, idx, up_key);
                    *(&raw mut (*parent).children as *mut *mut TreeNodeBase<*mut ValueNode, Value>).add(idx + 1) =
                        up_child;
                    (*parent).base.num_keys = (p_count + 1) as u16;
                    return pair::with_u1(inserted_ptr, true);
                }
                // Split full InternalNode `parent`.
                rt::local!(tmp_keys_buf, rt::Align8<[i8; 72]>);
                let tmp_keys = launder(&raw mut (*tmp_keys_buf).0 as *mut *mut ValueNode);
                rt::local!(tmp_children, [*mut TreeNodeBase<*mut ValueNode, Value>; 10]);
                let p_keys = InternalNode::keys_mut(parent) as *const *mut ValueNode;
                for i in 0..idx {
                    rt::new_at(tmp_keys.add(i), *p_keys.add(i));
                    *(tmp_children as *mut *mut TreeNodeBase<*mut ValueNode, Value>).add(i) =
                        *(&raw mut (*parent).children as *mut *mut TreeNodeBase<*mut ValueNode, Value>).add(i);
                }
                *(tmp_children as *mut *mut TreeNodeBase<*mut ValueNode, Value>).add(idx) =
                    *(&raw mut (*parent).children as *mut *mut TreeNodeBase<*mut ValueNode, Value>).add(idx);
                rt::new_at(tmp_keys.add(idx), up_key);
                *(tmp_children as *mut *mut TreeNodeBase<*mut ValueNode, Value>).add(idx + 1) = up_child;
                for i in idx..8 {
                    rt::new_at(tmp_keys.add(i + 1), *p_keys.add(i));
                    *(tmp_children as *mut *mut TreeNodeBase<*mut ValueNode, Value>).add(i.wrapping_add(2)) =
                        *(&raw mut (*parent).children as *mut *mut TreeNodeBase<*mut ValueNode, Value>).add(i + 1);
                }
                (*parent).base.num_keys = MIN_KEYS as u16;
                for i in 0..MIN_KEYS {
                    Self::set_key(parent, i, *tmp_keys.add(i));
                    *(&raw mut (*parent).children as *mut *mut TreeNodeBase<*mut ValueNode, Value>).add(i) =
                        *(tmp_children as *mut *mut TreeNodeBase<*mut ValueNode, Value>).add(i);
                }
                (*parent).children[MIN_KEYS] = (*tmp_children)[MIN_KEYS];
                let right_internal = Self::alloc_internal(this);
                (*right_internal).base.num_keys = MIN_KEYS as u16;
                for i in 0..MIN_KEYS {
                    Self::set_key(right_internal, i, *tmp_keys.add((MIN_KEYS + 1).wrapping_add(i)));
                    *(&raw mut (*right_internal).children as *mut *mut TreeNodeBase<*mut ValueNode, Value>).add(i) =
                        *(tmp_children as *mut *mut TreeNodeBase<*mut ValueNode, Value>)
                            .add((MIN_KEYS + 1).wrapping_add(i));
                }
                (*right_internal).children[MIN_KEYS] = (*tmp_children)[8 + 1];
                up_key = *tmp_keys.add(MIN_KEYS);
                up_child = right_internal as *mut TreeNodeBase<*mut ValueNode, Value>;
            }
            d -= 1;
        }
        check_lt!(depth.wrapping_add(1));
        let new_root = Self::alloc_internal(this);
        (*new_root).base.num_keys = 1;
        Self::set_key(new_root, 0, up_key);
        (*new_root).children[0] = (*this).root;
        (*new_root).children[1] = up_child;
        (*this).root = new_root as *mut TreeNodeBase<*mut ValueNode, Value>;
        pair::with_u1(inserted_ptr, true)
    }

    #[inline]
    pub unsafe fn insert_impl_2<Args0: Copy, T: Copy>(
        this: *mut Self,
        k: *const *mut ValueNode,
        args: Args0,
    ) -> pair<*mut pair<*mut ValueNode, Value>, bool>
    where
        pair<*mut ValueNode, Value>:
            NewPiecewiseConstructTI32<tuple_1<*const *mut ValueNode>, T, *const *mut ValueNode, Args0>,
        T: NewWithFn<Args0>,
        Self: UnshareLeaf<*mut ValueNode, Value, 8>,
    {
        if (*this).root.is_null() {
            let mut leaf = Self::alloc_leaf(this);
            let res = Self::insert_into_non_full_leaf::<Args0, T>(leaf, 0, k, args);
            (*this).root = leaf as *mut TreeNodeBase<*mut ValueNode, Value>;
            (*this).size = 1;
            return pair::with_u1(res, true);
        }
        rt::local!(path, [PathEntry<*mut ValueNode, Value, 8, 9>; MAX_DEPTH]);
        let mut depth: usize = 0;
        let mut curr = (*this).root;
        while !(*curr).is_leaf {
            let internal = curr as *mut InternalNode<*mut ValueNode, Value, 8, 9>;
            let idx = Self::find_child_index(internal, k);
            // DCHECK_LT(depth, MAX_DEPTH);
            *(path as *mut PathEntry<*mut ValueNode, Value, 8, 9>).add(depth) =
                PathEntry::<*mut ValueNode, Value, 8, 9> { parent: internal, child_idx: idx as u16, _of: PhantomData };
            depth = depth.wrapping_add(1);
            curr = *(&raw mut (*internal).children as *mut *mut TreeNodeBase<*mut ValueNode, Value>).add(idx);
        }
        let mut leaf = curr as *mut LeafNode<*mut ValueNode, Value>;
        let pos = Self::lower_bound(leaf, k);
        leaf = Self::unshare_path_to_leaf(this, path as *mut PathEntry<*mut ValueNode, Value, 8, 9>, depth, leaf);
        if pos < (*leaf).base.num_keys as usize && *LeafNode::key(leaf, pos) == *k {
            return pair::with_u1(LeafNode::entries_mut(leaf).add(pos), false);
        }
        (*this).size = (*this).size.wrapping_add(1);
        if (*leaf).base.num_keys < 8 {
            return pair::with_u1(Self::insert_into_non_full_leaf::<Args0, T>(leaf, pos, k, args), true);
        }
        // Split full leaf into `leaf` (left) and `right`.
        let right = Self::alloc_leaf(this);
        let left_entries = LeafNode::entries_mut(leaf);
        let right_entries = LeafNode::entries_mut(right);
        let inserted_ptr: *mut pair<*mut ValueNode, Value> = if pos <= MIN_KEYS {
            for i in 0..MIN_KEYS {
                rt::new_at(right_entries.add(i), *left_entries.add(MIN_KEYS.wrapping_add(i)));
            }
            (*right).base.num_keys = MIN_KEYS as u16;
            (*leaf).base.num_keys = MIN_KEYS as u16;
            Self::insert_into_non_full_leaf::<Args0, T>(leaf, pos, k, args)
        } else {
            let split = MIN_KEYS + 1;
            let right_initial: usize = 8 - (MIN_KEYS + 1);
            for i in 0..right_initial {
                rt::new_at(right_entries.add(i), *left_entries.add(split.wrapping_add(i)));
            }
            (*leaf).base.num_keys = split as u16;
            (*right).base.num_keys = right_initial as u16;
            Self::insert_into_non_full_leaf::<Args0, T>(right, pos.wrapping_sub(split), k, args)
        };
        let mut up_key = *LeafNode::key(right, 0);
        let mut up_child = right as *mut TreeNodeBase<*mut ValueNode, Value>;
        let mut d = (depth as i32).wrapping_sub(1);
        while d >= 0 {
            {
                let parent = (*(path as *mut PathEntry<*mut ValueNode, Value, 8, 9>).offset(d as isize)).parent;
                let idx =
                    (*(path as *mut PathEntry<*mut ValueNode, Value, 8, 9>).offset(d as isize)).child_idx as usize;
                let p_count = (*parent).base.num_keys as usize;
                if p_count < 8 {
                    let p_keys = InternalNode::keys_mut(parent);
                    let mut i = p_count;
                    while i > idx {
                        Self::set_key(parent, i, *p_keys.add(i - 1));
                        *(&raw mut (*parent).children as *mut *mut TreeNodeBase<*mut ValueNode, Value>)
                            .add(i.wrapping_add(1)) =
                            *(&raw mut (*parent).children as *mut *mut TreeNodeBase<*mut ValueNode, Value>).add(i);
                        i -= 1;
                    }
                    Self::set_key(parent, idx, up_key);
                    *(&raw mut (*parent).children as *mut *mut TreeNodeBase<*mut ValueNode, Value>).add(idx + 1) =
                        up_child;
                    (*parent).base.num_keys = (p_count + 1) as u16;
                    return pair::with_u1(inserted_ptr, true);
                }
                // Split full InternalNode `parent`.
                rt::local!(tmp_keys_buf, rt::Align8<[i8; 72]>);
                let tmp_keys = launder(&raw mut (*tmp_keys_buf).0 as *mut *mut ValueNode);
                rt::local!(tmp_children, [*mut TreeNodeBase<*mut ValueNode, Value>; 10]);
                let p_keys = InternalNode::keys_mut(parent) as *const *mut ValueNode;
                for i in 0..idx {
                    rt::new_at(tmp_keys.add(i), *p_keys.add(i));
                    *(tmp_children as *mut *mut TreeNodeBase<*mut ValueNode, Value>).add(i) =
                        *(&raw mut (*parent).children as *mut *mut TreeNodeBase<*mut ValueNode, Value>).add(i);
                }
                *(tmp_children as *mut *mut TreeNodeBase<*mut ValueNode, Value>).add(idx) =
                    *(&raw mut (*parent).children as *mut *mut TreeNodeBase<*mut ValueNode, Value>).add(idx);
                rt::new_at(tmp_keys.add(idx), up_key);
                *(tmp_children as *mut *mut TreeNodeBase<*mut ValueNode, Value>).add(idx + 1) = up_child;
                for i in idx..8 {
                    rt::new_at(tmp_keys.add(i + 1), *p_keys.add(i));
                    *(tmp_children as *mut *mut TreeNodeBase<*mut ValueNode, Value>).add(i.wrapping_add(2)) =
                        *(&raw mut (*parent).children as *mut *mut TreeNodeBase<*mut ValueNode, Value>).add(i + 1);
                }
                (*parent).base.num_keys = MIN_KEYS as u16;
                for i in 0..MIN_KEYS {
                    Self::set_key(parent, i, *tmp_keys.add(i));
                    *(&raw mut (*parent).children as *mut *mut TreeNodeBase<*mut ValueNode, Value>).add(i) =
                        *(tmp_children as *mut *mut TreeNodeBase<*mut ValueNode, Value>).add(i);
                }
                (*parent).children[MIN_KEYS] = (*tmp_children)[MIN_KEYS];
                let right_internal = Self::alloc_internal(this);
                (*right_internal).base.num_keys = MIN_KEYS as u16;
                for i in 0..MIN_KEYS {
                    Self::set_key(right_internal, i, *tmp_keys.add((MIN_KEYS + 1).wrapping_add(i)));
                    *(&raw mut (*right_internal).children as *mut *mut TreeNodeBase<*mut ValueNode, Value>).add(i) =
                        *(tmp_children as *mut *mut TreeNodeBase<*mut ValueNode, Value>)
                            .add((MIN_KEYS + 1).wrapping_add(i));
                }
                (*right_internal).children[MIN_KEYS] = (*tmp_children)[8 + 1];
                up_key = *tmp_keys.add(MIN_KEYS);
                up_child = right_internal as *mut TreeNodeBase<*mut ValueNode, Value>;
            }
            d -= 1;
        }
        check_lt!(depth.wrapping_add(1));
        let new_root = Self::alloc_internal(this);
        (*new_root).base.num_keys = 1;
        Self::set_key(new_root, 0, up_key);
        (*new_root).children[0] = (*this).root;
        (*new_root).children[1] = up_child;
        (*this).root = new_root as *mut TreeNodeBase<*mut ValueNode, Value>;
        pair::with_u1(inserted_ptr, true)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct KnaMapDestructivelyMergeWithClosure_3<
    Key,
    Value,
    const MAX_KEYS: usize,
    MergeFunc,
    KeepLhsOnlyFunc,
    T = KeepLhsOnlyFunc,
> {
    pub keep_lhs_only: *mut T,
    pub _of: PhantomData<(Key, Value, MergeFunc, KeepLhsOnlyFunc)>,
}

impl<Key: Copy, Value: Copy, const MAX_KEYS: usize, MergeFunc: Copy, KeepLhsOnlyFunc: Copy, T: Copy>
    KnaMapDestructivelyMergeWithClosure_3<Key, Value, MAX_KEYS, MergeFunc, KeepLhsOnlyFunc, T>
{
    #[inline]
    pub unsafe fn call<U: Copy>(this: *const Self, k: U, v: *mut Value) -> bool
    where
        T: CallWithValueAndLhs<U, Value>,
    {
        !<T as CallWithValueAndLhs<U, Value>>::call((*this).keep_lhs_only, k, v)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct KnaMapDestructivelyMergeWithClosure_2<
    Key,
    Value,
    const MAX_KEYS: usize,
    MergeFunc,
    KeepLhsOnlyFunc,
    T = MergeFunc,
> {
    pub merge: *mut T,
    pub _of: PhantomData<(Key, Value, MergeFunc, KeepLhsOnlyFunc)>,
}

impl<Key: Copy, Value: Copy, const MAX_KEYS: usize, MergeFunc: Copy, KeepLhsOnlyFunc: Copy, T: Copy>
    KnaMapDestructivelyMergeWithClosure_2<Key, Value, MAX_KEYS, MergeFunc, KeepLhsOnlyFunc, T>
{
    #[inline]
    pub unsafe fn call<U: Copy, V: Copy, W: Copy>(this: *const Self, k: U, lhs_val: V, rhs_val: W) -> bool
    where
        T: CallI32<U, V, W>,
    {
        let keep_value = <T as CallI32<U, V, W>>::call((*this).merge, k, lhs_val, rhs_val);
        keep_value
    }
}

impl<Key: Copy> KnaMapDestructivelyMergeWithClosure_2<Key, *mut ValueNode, 8, DefaultMergeFunc, NeverKeepLhsOnly> {
    #[inline]
    pub unsafe fn call_value_node(
        this: *const Self,
        k: *const Key,
        lhs_val: *mut *mut ValueNode,
        rhs_val: *mut ValueNode,
    ) -> bool {
        let mut keep_value = (*(*this).merge).call(k, *lhs_val, rhs_val);
        if !keep_value && !(*lhs_val).is_null() && !rhs_val.is_null() {
            let l = ValueNode::unwrap_identities_mut(*lhs_val);
            let r = ValueNode::unwrap_identities_mut(rhs_val);
            if l != *lhs_val || r != rhs_val {
                *lhs_val = l;
                keep_value = (*(*this).merge).call(k, *lhs_val, r);
            }
        }
        keep_value
    }
}

impl<MergeFunc: Copy>
    KnaMapDestructivelyMergeWithClosure_2<TupleValueNode, *mut ValueNode, 8, MergeFunc, NeverKeepLhsOnly>
{
    #[inline]
    pub unsafe fn call_value_node_2(
        this: *const Self,
        k: *const TupleValueNode,
        lhs_val: *mut *mut ValueNode,
        rhs_val: *const *mut ValueNode,
    ) -> bool
    where
        MergeFunc: CallWithKey,
    {
        let mut keep_value = <MergeFunc as CallWithKey>::call((*this).merge, *k, *lhs_val, *rhs_val);
        if !keep_value && !(*lhs_val).is_null() && !(*rhs_val).is_null() {
            let l = ValueNode::unwrap_identities_mut(*lhs_val);
            let r = ValueNode::unwrap_identities_mut(*rhs_val);
            if l != *lhs_val || r != *rhs_val {
                *lhs_val = l;
                keep_value = <MergeFunc as CallWithKey>::call((*this).merge, *k, *lhs_val, r);
            }
        }
        keep_value
    }
}

impl KnaMapDestructivelyMergeWithClosureValueNodeMergeForLoopClosure {
    #[inline]
    pub unsafe fn call_merge_for_loop_closure(
        this: *const Self,
        k: *const *mut ValueNode,
        lhs_val: *mut *mut ValueNode,
        rhs_val: *const *mut ValueNode,
    ) -> bool {
        let mut keep_value = KnownNodeAspectsMergeForLoopClosure_7::call((*this).merge, *k, *lhs_val, *rhs_val);
        if !keep_value && !(*lhs_val).is_null() && !(*rhs_val).is_null() {
            let l = ValueNode::unwrap_identities_mut(*lhs_val);
            let r = ValueNode::unwrap_identities_mut(*rhs_val);
            if l != *lhs_val || r != *rhs_val {
                *lhs_val = l;
                keep_value = KnownNodeAspectsMergeForLoopClosure_7::call((*this).merge, *k, *lhs_val, r);
            }
        }
        keep_value
    }
}

impl KnaMapDestructivelyMergeWithClosureValueNodeMergeForLoopClosureRef_2 {
    #[inline]
    pub unsafe fn call_merge_for_loop_closure_ref(
        this: *const Self,
        k: *const *mut ValueNode,
        lhs_val: *mut *mut ValueNode,
        rhs_val: *const *mut ValueNode,
    ) -> bool {
        let mut keep_value = KnownNodeAspectsMergeForLoopClosure_3::call((*this).merge, *k, lhs_val, *rhs_val);
        if !keep_value && !(*lhs_val).is_null() && !(*rhs_val).is_null() {
            let l = ValueNode::unwrap_identities_mut(*lhs_val);
            let r = ValueNode::unwrap_identities_mut(*rhs_val);
            if l != *lhs_val || r != *rhs_val {
                *lhs_val = l;
                keep_value = KnownNodeAspectsMergeForLoopClosure_3::call((*this).merge, *k, lhs_val, r);
            }
        }
        keep_value
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct KnaMapDestructivelyMergeWithClosure<
    Key,
    Value,
    const MAX_KEYS: usize,
    MergeFunc,
    KeepLhsOnlyFunc,
    T,
    U,
    V,
    const N: usize,
> {
    pub rhs_it: *mut KnaMapConstIterator<Key, Value, MAX_KEYS, T, N>,
    pub rhs_end: *mut KnaMapConstIterator<Key, Value, MAX_KEYS, T, N>,
    pub eval_entry: *mut KnaMapDestructivelyMergeWithClosure_2<Key, Value, MAX_KEYS, MergeFunc, KeepLhsOnlyFunc, U>,
    pub keep_lhs_only: *mut V,
    pub _of: PhantomData<(Value, MergeFunc, KeepLhsOnlyFunc)>,
}

#[cfg(feature = "unittests")]
impl KnaMapDestructivelyMergeWithClosureI32RunRandomizedDifferentialAgainstStdMapClosureNeverKeepLhsOnly_4 {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        leaf: *mut *mut LeafNode_2<i32, i32, 4>,
        mut unshared: bool,
        unshare_fn: impl Fn(*mut *mut LeafNode_2<i32, i32, 4>) + Copy,
    ) -> usize {
        let old_count = (**leaf).base.num_keys as usize;
        let mut write_idx: usize = 0;
        for i in 0..old_count {
            let k = LeafNode_2::key(*leaf, i);
            while KnaMapConstIteratorI32_4::ne((*this).rhs_it, (*this).rhs_end)
                && (*KnaMapConstIteratorI32_4::arrow((*this).rhs_it)).first < *k
            {
                KnaMapConstIteratorI32_4::inc((*this).rhs_it);
            }
            let has_rhs = KnaMapConstIteratorI32_4::ne((*this).rhs_it, (*this).rhs_end)
                && (*KnaMapConstIteratorI32_4::arrow((*this).rhs_it)).first == *k;
            let rhs_val_ptr: *const i32 = if has_rhs {
                &raw const (*KnaMapConstIteratorI32_4::arrow((*this).rhs_it)).second
            } else {
                ptr::null()
            };
            if has_rhs {
                KnaMapConstIteratorI32_4::inc((*this).rhs_it);
            }
            if !has_rhs {
                continue;
            }
            if !unshared {
                let mut temp_val = *LeafNode_2::value(*leaf, i);
                let keep: bool = if has_rhs {
                    KnaMapDestructivelyMergeWithClosureI32RunRandomizedDifferentialAgainstStdMapClosureNeverKeepLhsOnly::call((*this).eval_entry, k, &raw mut temp_val, rhs_val_ptr)
                } else {
                    (*(*this).keep_lhs_only).call(k, &raw mut temp_val)
                };
                if !keep {
                    continue;
                }
                if write_idx == i && KnaMap_2::<i32, i32, 4, 5>::value_equals(temp_val, *LeafNode_2::value(*leaf, i)) {
                    write_idx += 1;
                    continue;
                }
                unshare_fn(leaf);
                unshared = true;
                if write_idx != i {
                    (*LeafNode_2::entries_mut(*leaf).add(write_idx)).first = *LeafNode_2::key(*leaf, i);
                }
                *LeafNode_2::value(*leaf, {
                    let v = write_idx;
                    write_idx = v.wrapping_add(1);
                    v
                }) = temp_val;
                continue;
            }
            let keep: bool = if has_rhs {
                KnaMapDestructivelyMergeWithClosureI32RunRandomizedDifferentialAgainstStdMapClosureNeverKeepLhsOnly::call((*this).eval_entry, k, LeafNode_2::value(*leaf, i), rhs_val_ptr)
            } else {
                (*(*this).keep_lhs_only).call(k, LeafNode_2::value(*leaf, i))
            };
            if keep {
                if write_idx != i {
                    pair::assign_move(
                        LeafNode_2::entries_mut(*leaf).add(write_idx),
                        LeafNode_2::entries_mut(*leaf).add(i),
                    );
                }
                write_idx = write_idx.wrapping_add(1);
            }
        }
        if !unshared && write_idx > 0 && write_idx < old_count {
            unshare_fn(leaf);
        }
        write_idx
    }
}

#[cfg(feature = "unittests")]
impl KnaMapDestructivelyMergeWithClosureI32RunRandomizedDifferentialAgainstStdMapClosureRunRandomizedDifferentialAgainstStdMapClosure_6 {
    #[inline]
    pub unsafe fn call(this: *const Self, leaf: *mut *mut LeafNode_2<i32, i32, 4>, mut unshared: bool, unshare_fn: impl Fn(*mut *mut LeafNode_2<i32, i32, 4>) + Copy) -> usize {
        let old_count = (**leaf).base.num_keys as usize;
        let mut write_idx: usize = 0;
        for i in 0..old_count {
            let k = LeafNode_2::key(*leaf, i);
            while KnaMapConstIteratorI32_4::ne((*this).rhs_it, (*this).rhs_end) && (*KnaMapConstIteratorI32_4::arrow((*this).rhs_it)).first < *k {
                KnaMapConstIteratorI32_4::inc((*this).rhs_it);
            }
            let has_rhs = KnaMapConstIteratorI32_4::ne((*this).rhs_it, (*this).rhs_end) && (*KnaMapConstIteratorI32_4::arrow((*this).rhs_it)).first == *k;
            let rhs_val_ptr: *const i32 = if has_rhs { &raw const (*KnaMapConstIteratorI32_4::arrow((*this).rhs_it)).second } else { ptr::null() };
            if has_rhs {
                KnaMapConstIteratorI32_4::inc((*this).rhs_it);
            }
            if !unshared {
                let mut temp_val = *LeafNode_2::value(*leaf, i);
                let keep: bool = if has_rhs { KnaMapDestructivelyMergeWithClosureI32RunRandomizedDifferentialAgainstStdMapClosureRunRandomizedDifferentialAgainstStdMapClosure_3::call((*this).eval_entry, k, &raw mut temp_val, *rhs_val_ptr) } else { KnaMapTestRunRandomizedDifferentialAgainstStdMapClosure4_5::call((*this).keep_lhs_only, k, &raw mut temp_val) };
                if !keep {
                    continue;
                }
                if write_idx == i && KnaMap_2::<i32, i32, 4, 5>::value_equals(temp_val, *LeafNode_2::value(*leaf, i)) {
                    write_idx += 1;
                    continue;
                }
                unshare_fn(leaf);
                unshared = true;
                if write_idx != i {
                    (*LeafNode_2::entries_mut(*leaf).add(write_idx)).first = *LeafNode_2::key(*leaf, i);
                }
                *LeafNode_2::value(*leaf, {
                    let v = write_idx;
                    write_idx = v.wrapping_add(1);
                    v
                }) = temp_val;
                continue;
            }
            let keep: bool = if has_rhs { KnaMapDestructivelyMergeWithClosureI32RunRandomizedDifferentialAgainstStdMapClosureRunRandomizedDifferentialAgainstStdMapClosure_3::call((*this).eval_entry, k, LeafNode_2::value(*leaf, i), *rhs_val_ptr) } else { KnaMapTestRunRandomizedDifferentialAgainstStdMapClosure4_5::call((*this).keep_lhs_only, k, LeafNode_2::value(*leaf, i)) };
            if keep {
                if write_idx != i {
                    pair::assign_move(LeafNode_2::entries_mut(*leaf).add(write_idx), LeafNode_2::entries_mut(*leaf).add(i));
                }
                write_idx = write_idx.wrapping_add(1);
            }
        }
        if !unshared && write_idx > 0 && write_idx < old_count {
            unshare_fn(leaf);
        }
        write_idx
    }
}

impl KnaMapDestructivelyMergeWithClosureI32DefaultMergeFunc_2 {
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        leaf: *mut *mut LeafNode_2<i32, i32, 4>,
        mut unshared: bool,
        unshare_fn: impl Fn(*mut *mut LeafNode_2<i32, i32, 4>) + Copy,
    ) -> usize {
        let old_count = (**leaf).base.num_keys as usize;
        let mut write_idx: usize = 0;
        for i in 0..old_count {
            let k = LeafNode_2::key(*leaf, i);
            while KnaMapConstIteratorI32_4::ne((*this).rhs_it, (*this).rhs_end)
                && (*KnaMapConstIteratorI32_4::arrow((*this).rhs_it)).first < *k
            {
                KnaMapConstIteratorI32_4::inc((*this).rhs_it);
            }
            let has_rhs = KnaMapConstIteratorI32_4::ne((*this).rhs_it, (*this).rhs_end)
                && (*KnaMapConstIteratorI32_4::arrow((*this).rhs_it)).first == *k;
            let rhs_val_ptr: *const i32 = if has_rhs {
                &raw const (*KnaMapConstIteratorI32_4::arrow((*this).rhs_it)).second
            } else {
                ptr::null()
            };
            if has_rhs {
                KnaMapConstIteratorI32_4::inc((*this).rhs_it);
            }
            if !has_rhs {
                continue;
            }
            if !unshared {
                let mut temp_val = *LeafNode_2::value(*leaf, i);
                let keep: bool = if has_rhs {
                    KnaMapDestructivelyMergeWithClosureI32DefaultMergeFunc::call_default_merge_func(
                        (*this).eval_entry,
                        k,
                        temp_val,
                        *rhs_val_ptr,
                    )
                } else {
                    (*(*this).keep_lhs_only).call(k, &raw mut temp_val)
                };
                if !keep {
                    continue;
                }
                if write_idx == i && KnaMap_2::<i32, i32, 4, 5>::value_equals(temp_val, *LeafNode_2::value(*leaf, i)) {
                    write_idx += 1;
                    continue;
                }
                unshare_fn(leaf);
                unshared = true;
                if write_idx != i {
                    (*LeafNode_2::entries_mut(*leaf).add(write_idx)).first = *LeafNode_2::key(*leaf, i);
                }
                *LeafNode_2::value(*leaf, {
                    let v = write_idx;
                    write_idx = v.wrapping_add(1);
                    v
                }) = temp_val;
                continue;
            }
            let keep: bool = if has_rhs {
                KnaMapDestructivelyMergeWithClosureI32DefaultMergeFunc::call_default_merge_func(
                    (*this).eval_entry,
                    k,
                    *LeafNode_2::value(*leaf, i),
                    *rhs_val_ptr,
                )
            } else {
                (*(*this).keep_lhs_only).call(k, LeafNode_2::value(*leaf, i))
            };
            if keep {
                if write_idx != i {
                    pair::assign_move(
                        LeafNode_2::entries_mut(*leaf).add(write_idx),
                        LeafNode_2::entries_mut(*leaf).add(i),
                    );
                }
                write_idx = write_idx.wrapping_add(1);
            }
        }
        if !unshared && write_idx > 0 && write_idx < old_count {
            unshare_fn(leaf);
        }
        write_idx
    }
}

#[cfg(feature = "unittests")]
impl KnaMapDestructivelyMergeWithClosureI32RunRandomizedDifferentialAgainstStdMapClosureNeverKeepLhsOnly_3 {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        leaf: *mut *mut LeafNode_2<i32, i32>,
        mut unshared: bool,
        unshare_fn: impl Fn(*mut *mut LeafNode_2<i32, i32>) + Copy,
    ) -> usize {
        let old_count = (**leaf).base.num_keys as usize;
        let mut write_idx: usize = 0;
        for i in 0..old_count {
            let k = LeafNode_2::key(*leaf, i);
            while KnaMapConstIteratorI32_8::ne((*this).rhs_it, (*this).rhs_end)
                && (*KnaMapConstIteratorI32_8::arrow((*this).rhs_it)).first < *k
            {
                KnaMapConstIteratorI32_8::inc((*this).rhs_it);
            }
            let has_rhs = KnaMapConstIteratorI32_8::ne((*this).rhs_it, (*this).rhs_end)
                && (*KnaMapConstIteratorI32_8::arrow((*this).rhs_it)).first == *k;
            let rhs_val_ptr: *const i32 = if has_rhs {
                &raw const (*KnaMapConstIteratorI32_8::arrow((*this).rhs_it)).second
            } else {
                ptr::null()
            };
            if has_rhs {
                KnaMapConstIteratorI32_8::inc((*this).rhs_it);
            }
            if !has_rhs {
                continue;
            }
            if !unshared {
                let mut temp_val = *LeafNode_2::value(*leaf, i);
                let keep: bool = if has_rhs {
                    KnaMapDestructivelyMergeWithClosureI32RunRandomizedDifferentialAgainstStdMapClosureNeverKeepLhsOnly_2::call((*this).eval_entry, k, &raw mut temp_val, rhs_val_ptr)
                } else {
                    (*(*this).keep_lhs_only).call(k, &raw mut temp_val)
                };
                if !keep {
                    continue;
                }
                if write_idx == i && KnaMap_2::<i32, i32, 8, 9>::value_equals(temp_val, *LeafNode_2::value(*leaf, i)) {
                    write_idx += 1;
                    continue;
                }
                unshare_fn(leaf);
                unshared = true;
                if write_idx != i {
                    (*LeafNode_2::entries_mut(*leaf).add(write_idx)).first = *LeafNode_2::key(*leaf, i);
                }
                *LeafNode_2::value(*leaf, {
                    let v = write_idx;
                    write_idx = v.wrapping_add(1);
                    v
                }) = temp_val;
                continue;
            }
            let keep: bool = if has_rhs {
                KnaMapDestructivelyMergeWithClosureI32RunRandomizedDifferentialAgainstStdMapClosureNeverKeepLhsOnly_2::call((*this).eval_entry, k, LeafNode_2::value(*leaf, i), rhs_val_ptr)
            } else {
                (*(*this).keep_lhs_only).call(k, LeafNode_2::value(*leaf, i))
            };
            if keep {
                if write_idx != i {
                    pair::assign_move(
                        LeafNode_2::entries_mut(*leaf).add(write_idx),
                        LeafNode_2::entries_mut(*leaf).add(i),
                    );
                }
                write_idx = write_idx.wrapping_add(1);
            }
        }
        if !unshared && write_idx > 0 && write_idx < old_count {
            unshare_fn(leaf);
        }
        write_idx
    }
}

#[cfg(feature = "unittests")]
impl KnaMapDestructivelyMergeWithClosureI32RunRandomizedDifferentialAgainstStdMapClosureRunRandomizedDifferentialAgainstStdMapClosure_5 {
    #[inline]
    pub unsafe fn call(this: *const Self, leaf: *mut *mut LeafNode_2<i32, i32>, mut unshared: bool, unshare_fn: impl Fn(*mut *mut LeafNode_2<i32, i32>) + Copy) -> usize {
        let old_count = (**leaf).base.num_keys as usize;
        let mut write_idx: usize = 0;
        for i in 0..old_count {
            let k = LeafNode_2::key(*leaf, i);
            while KnaMapConstIteratorI32_8::ne((*this).rhs_it, (*this).rhs_end) && (*KnaMapConstIteratorI32_8::arrow((*this).rhs_it)).first < *k {
                KnaMapConstIteratorI32_8::inc((*this).rhs_it);
            }
            let has_rhs = KnaMapConstIteratorI32_8::ne((*this).rhs_it, (*this).rhs_end) && (*KnaMapConstIteratorI32_8::arrow((*this).rhs_it)).first == *k;
            let rhs_val_ptr: *const i32 = if has_rhs { &raw const (*KnaMapConstIteratorI32_8::arrow((*this).rhs_it)).second } else { ptr::null() };
            if has_rhs {
                KnaMapConstIteratorI32_8::inc((*this).rhs_it);
            }
            if !unshared {
                let mut temp_val = *LeafNode_2::value(*leaf, i);
                let keep: bool = if has_rhs { KnaMapDestructivelyMergeWithClosureI32RunRandomizedDifferentialAgainstStdMapClosureRunRandomizedDifferentialAgainstStdMapClosure_4::call((*this).eval_entry, k, &raw mut temp_val, *rhs_val_ptr) } else { KnaMapTestRunRandomizedDifferentialAgainstStdMapClosure8_5::call((*this).keep_lhs_only, k, &raw mut temp_val) };
                if !keep {
                    continue;
                }
                if write_idx == i && KnaMap_2::<i32, i32, 8, 9>::value_equals(temp_val, *LeafNode_2::value(*leaf, i)) {
                    write_idx += 1;
                    continue;
                }
                unshare_fn(leaf);
                unshared = true;
                if write_idx != i {
                    (*LeafNode_2::entries_mut(*leaf).add(write_idx)).first = *LeafNode_2::key(*leaf, i);
                }
                *LeafNode_2::value(*leaf, {
                    let v = write_idx;
                    write_idx = v.wrapping_add(1);
                    v
                }) = temp_val;
                continue;
            }
            let keep: bool = if has_rhs { KnaMapDestructivelyMergeWithClosureI32RunRandomizedDifferentialAgainstStdMapClosureRunRandomizedDifferentialAgainstStdMapClosure_4::call((*this).eval_entry, k, LeafNode_2::value(*leaf, i), *rhs_val_ptr) } else { KnaMapTestRunRandomizedDifferentialAgainstStdMapClosure8_5::call((*this).keep_lhs_only, k, LeafNode_2::value(*leaf, i)) };
            if keep {
                if write_idx != i {
                    pair::assign_move(LeafNode_2::entries_mut(*leaf).add(write_idx), LeafNode_2::entries_mut(*leaf).add(i));
                }
                write_idx = write_idx.wrapping_add(1);
            }
        }
        if !unshared && write_idx > 0 && write_idx < old_count {
            unshare_fn(leaf);
        }
        write_idx
    }
}

#[cfg(feature = "unittests")]
impl KnaMapDestructivelyMergeWithClosureMockNodeInfo_3 {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        leaf: *mut *mut LeafNode_2<i32, MockNodeInfo, 4>,
        mut unshared: bool,
        unshare_fn: impl Fn(*mut *mut LeafNode_2<i32, MockNodeInfo, 4>) + Copy,
    ) -> usize {
        let old_count = (**leaf).base.num_keys as usize;
        let mut write_idx: usize = 0;
        for i in 0..old_count {
            let k = LeafNode_2::key(*leaf, i);
            while KnaMapConstIteratorMockNodeInfo::ne((*this).rhs_it, (*this).rhs_end)
                && (*KnaMapConstIteratorMockNodeInfo::arrow((*this).rhs_it)).first < *k
            {
                KnaMapConstIteratorMockNodeInfo::inc((*this).rhs_it);
            }
            let has_rhs = KnaMapConstIteratorMockNodeInfo::ne((*this).rhs_it, (*this).rhs_end)
                && (*KnaMapConstIteratorMockNodeInfo::arrow((*this).rhs_it)).first == *k;
            let rhs_val_ptr: *const MockNodeInfo = if has_rhs {
                &raw const (*KnaMapConstIteratorMockNodeInfo::arrow((*this).rhs_it)).second
            } else {
                ptr::null()
            };
            if has_rhs {
                KnaMapConstIteratorMockNodeInfo::inc((*this).rhs_it);
            }
            if !has_rhs {
                continue;
            }
            if !unshared {
                let mut temp_val = *LeafNode_2::value(*leaf, i);
                let keep: bool = if has_rhs {
                    KnaMapDestructivelyMergeWithClosureMockNodeInfo::call(
                        (*this).eval_entry,
                        k,
                        &raw mut temp_val,
                        rhs_val_ptr,
                    )
                } else {
                    (*(*this).keep_lhs_only).call(k, &raw mut temp_val)
                };
                if !keep {
                    continue;
                }
                if write_idx == i
                    && KnaMap_2::<i32, MockNodeInfo, 4, 5>::value_equals_2(temp_val, *LeafNode_2::value(*leaf, i))
                {
                    write_idx += 1;
                    continue;
                }
                unshare_fn(leaf);
                unshared = true;
                if write_idx != i {
                    (*LeafNode_2::entries_mut(*leaf).add(write_idx)).first = *LeafNode_2::key(*leaf, i);
                }
                MockNodeInfo::assign_move(LeafNode_2::value(*leaf, write_idx), &raw mut temp_val);
                write_idx = write_idx.wrapping_add(1);
                continue;
            }
            let keep: bool = if has_rhs {
                KnaMapDestructivelyMergeWithClosureMockNodeInfo::call(
                    (*this).eval_entry,
                    k,
                    LeafNode_2::value(*leaf, i),
                    rhs_val_ptr,
                )
            } else {
                (*(*this).keep_lhs_only).call(k, LeafNode_2::value(*leaf, i))
            };
            if keep {
                if write_idx != i {
                    pair::assign_move(
                        LeafNode_2::entries_mut(*leaf).add(write_idx),
                        LeafNode_2::entries_mut(*leaf).add(i),
                    );
                }
                write_idx = write_idx.wrapping_add(1);
            }
        }
        if !unshared && write_idx > 0 && write_idx < old_count {
            unshare_fn(leaf);
        }
        write_idx
    }
}

#[cfg(feature = "unittests")]
impl KnaMapDestructivelyMergeWithClosureMockNodeInfo_4 {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        leaf: *mut *mut LeafNode_2<i32, MockNodeInfo, 4>,
        mut unshared: bool,
        unshare_fn: impl Fn(*mut *mut LeafNode_2<i32, MockNodeInfo, 4>) + Copy,
    ) -> usize {
        let old_count = (**leaf).base.num_keys as usize;
        let mut write_idx: usize = 0;
        for i in 0..old_count {
            let k = LeafNode_2::key(*leaf, i);
            while KnaMapConstIteratorMockNodeInfo::ne((*this).rhs_it, (*this).rhs_end)
                && (*KnaMapConstIteratorMockNodeInfo::arrow((*this).rhs_it)).first < *k
            {
                KnaMapConstIteratorMockNodeInfo::inc((*this).rhs_it);
            }
            let has_rhs = KnaMapConstIteratorMockNodeInfo::ne((*this).rhs_it, (*this).rhs_end)
                && (*KnaMapConstIteratorMockNodeInfo::arrow((*this).rhs_it)).first == *k;
            let rhs_val_ptr: *const MockNodeInfo = if has_rhs {
                &raw const (*KnaMapConstIteratorMockNodeInfo::arrow((*this).rhs_it)).second
            } else {
                ptr::null()
            };
            if has_rhs {
                KnaMapConstIteratorMockNodeInfo::inc((*this).rhs_it);
            }
            if !has_rhs {
                continue;
            }
            if !unshared {
                let mut temp_val = *LeafNode_2::value(*leaf, i);
                let keep: bool = if has_rhs {
                    KnaMapDestructivelyMergeWithClosureMockNodeInfo_2::call(
                        (*this).eval_entry,
                        k,
                        temp_val,
                        rhs_val_ptr,
                    )
                } else {
                    (*(*this).keep_lhs_only).call(k, &raw mut temp_val)
                };
                if !keep {
                    continue;
                }
                if write_idx == i
                    && KnaMap_2::<i32, MockNodeInfo, 4, 5>::value_equals_2(temp_val, *LeafNode_2::value(*leaf, i))
                {
                    write_idx += 1;
                    continue;
                }
                unshare_fn(leaf);
                unshared = true;
                if write_idx != i {
                    (*LeafNode_2::entries_mut(*leaf).add(write_idx)).first = *LeafNode_2::key(*leaf, i);
                }
                MockNodeInfo::assign_move(LeafNode_2::value(*leaf, write_idx), &raw mut temp_val);
                write_idx = write_idx.wrapping_add(1);
                continue;
            }
            let keep: bool = if has_rhs {
                KnaMapDestructivelyMergeWithClosureMockNodeInfo_2::call(
                    (*this).eval_entry,
                    k,
                    *LeafNode_2::value(*leaf, i),
                    rhs_val_ptr,
                )
            } else {
                (*(*this).keep_lhs_only).call(k, LeafNode_2::value(*leaf, i))
            };
            if keep {
                if write_idx != i {
                    pair::assign_move(
                        LeafNode_2::entries_mut(*leaf).add(write_idx),
                        LeafNode_2::entries_mut(*leaf).add(i),
                    );
                }
                write_idx = write_idx.wrapping_add(1);
            }
        }
        if !unshared && write_idx > 0 && write_idx < old_count {
            unshare_fn(leaf);
        }
        write_idx
    }
}

#[cfg(feature = "unittests")]
impl KnaMapDestructivelyMergeWithClosureI32KnaMap_2 {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        leaf: *mut *mut LeafNodeI32,
        mut unshared: bool,
        unshare_fn: impl Fn(*mut *mut LeafNodeI32) + Copy,
    ) -> usize {
        let old_count = (**leaf).base.num_keys as usize;
        let mut write_idx: usize = 0;
        for i in 0..old_count {
            let k = LeafNodeI32::key(*leaf, i);
            while KnaMapConstIteratorI32KnaMap::ne((*this).rhs_it, (*this).rhs_end)
                && (*KnaMapConstIteratorI32KnaMap::arrow((*this).rhs_it)).first < *k
            {
                KnaMapConstIteratorI32KnaMap::inc((*this).rhs_it);
            }
            let has_rhs = KnaMapConstIteratorI32KnaMap::ne((*this).rhs_it, (*this).rhs_end)
                && (*KnaMapConstIteratorI32KnaMap::arrow((*this).rhs_it)).first == *k;
            let rhs_val_ptr: *const KnaMap_2<i32, i32, 4, 5> = if has_rhs {
                &raw const (*KnaMapConstIteratorI32KnaMap::arrow((*this).rhs_it)).second
            } else {
                ptr::null()
            };
            if has_rhs {
                KnaMapConstIteratorI32KnaMap::inc((*this).rhs_it);
            }
            if !has_rhs {
                continue;
            }
            if !unshared {
                // `clear_loaded_properties_for_key` clears an inner map in place
                // without erasing the outer entry, while `merge_loaded_properties`
                // returns `!lhs.empty()` to prune empty inner maps during merge.
                if has_rhs
                    && KnaMap_2::is_shared_with(LeafNodeI32::value(*leaf, i), rhs_val_ptr)
                    && !KnaMap_2::empty(LeafNodeI32::value(*leaf, i))
                {
                    if write_idx != i {
                        unshare_fn(leaf);
                        unshared = true;
                        PairI32::assign_move_pair_move_2(
                            LeafNodeI32::entries_mut(*leaf).add(write_idx),
                            LeafNodeI32::entries_mut(*leaf).add(i),
                        );
                    }
                    write_idx = write_idx.wrapping_add(1);
                    continue;
                }
                rt::scoped!(KnaMap_2<i32, i32, 4, 5>, temp_val = KnaMap_2::new_copy(LeafNodeI32::value(*leaf, i)));
                let keep: bool = if has_rhs {
                    KnaMapDestructivelyMergeWithClosureI32KnaMap::call(
                        (*this).eval_entry,
                        k,
                        &raw mut temp_val,
                        rhs_val_ptr,
                    )
                } else {
                    (*(*this).keep_lhs_only).call(k, &raw mut temp_val)
                };
                if !keep {
                    continue;
                }
                if write_idx == i && KnaMapI32::value_equals_kna_map(&raw const temp_val, LeafNodeI32::value(*leaf, i))
                {
                    write_idx += 1;
                    continue;
                }
                unshare_fn(leaf);
                unshared = true;
                if write_idx != i {
                    (*LeafNodeI32::entries_mut(*leaf).add(write_idx)).first = *LeafNodeI32::key(*leaf, i);
                }
                KnaMap_2::assign_move(LeafNodeI32::value(*leaf, write_idx), &raw mut temp_val);
                write_idx = write_idx.wrapping_add(1);
                continue;
            }
            let keep: bool = if has_rhs {
                KnaMapDestructivelyMergeWithClosureI32KnaMap::call(
                    (*this).eval_entry,
                    k,
                    LeafNodeI32::value(*leaf, i),
                    rhs_val_ptr,
                )
            } else {
                (*(*this).keep_lhs_only).call(k, LeafNodeI32::value(*leaf, i))
            };
            if keep {
                if write_idx != i {
                    PairI32::assign_move_pair_move_2(
                        LeafNodeI32::entries_mut(*leaf).add(write_idx),
                        LeafNodeI32::entries_mut(*leaf).add(i),
                    );
                }
                write_idx = write_idx.wrapping_add(1);
            }
        }
        if !unshared && write_idx > 0 && write_idx < old_count {
            unshare_fn(leaf);
        }
        write_idx
    }
}

impl KnaMapDestructivelyMergeWithClosureValueNodeDefaultMergeFuncPair_2 {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        leaf: *mut *mut LeafNode<pair<*mut ValueNode, *mut ValueNode>, *mut ValueNode>,
        mut unshared: bool,
        unshare_fn: impl Fn(*mut *mut LeafNode<pair<*mut ValueNode, *mut ValueNode>, *mut ValueNode>) + Copy,
    ) -> usize {
        let old_count = (**leaf).base.num_keys as usize;
        let mut write_idx: usize = 0;
        for i in 0..old_count {
            let k = LeafNode::key(*leaf, i);
            while KnaMapConstIteratorValueNodePair::ne((*this).rhs_it, (*this).rhs_end)
                && lt_strong_ordering_2(
                    cmp((*KnaMapConstIteratorValueNodePair::arrow((*this).rhs_it)).first, *k),
                    CmpUnspecifiedParam { _empty: 0 },
                )
            {
                KnaMapConstIteratorValueNodePair::inc((*this).rhs_it);
            }
            let has_rhs = KnaMapConstIteratorValueNodePair::ne((*this).rhs_it, (*this).rhs_end)
                && eq_value_node((*KnaMapConstIteratorValueNodePair::arrow((*this).rhs_it)).first, *k);
            let rhs_val_ptr: *const *mut ValueNode = if has_rhs {
                &raw const (*KnaMapConstIteratorValueNodePair::arrow((*this).rhs_it)).second
            } else {
                ptr::null()
            };
            if has_rhs {
                KnaMapConstIteratorValueNodePair::inc((*this).rhs_it);
            }
            if !has_rhs {
                continue;
            }
            if !unshared {
                let mut temp_val = *LeafNode::value(*leaf, i);
                let keep: bool = if has_rhs {
                    KnaMapDestructivelyMergeWithClosureValueNodeDefaultMergeFuncPair::call_value_node(
                        (*this).eval_entry,
                        k,
                        &raw mut temp_val,
                        *rhs_val_ptr,
                    )
                } else {
                    (*(*this).keep_lhs_only).call(k, &raw mut temp_val)
                };
                if !keep {
                    continue;
                }
                if write_idx == i && KnaMapValueNode::value_equals(temp_val, *LeafNode::value(*leaf, i)) {
                    write_idx += 1;
                    continue;
                }
                unshare_fn(leaf);
                unshared = true;
                if write_idx != i {
                    pair::assign(
                        &raw mut (*LeafNode::entries_mut(*leaf).add(write_idx)).first,
                        LeafNode::key(*leaf, i),
                    );
                }
                *LeafNode::value(*leaf, {
                    let v = write_idx;
                    write_idx = v.wrapping_add(1);
                    v
                }) = temp_val;
                continue;
            }
            let keep: bool = if has_rhs {
                KnaMapDestructivelyMergeWithClosureValueNodeDefaultMergeFuncPair::call_value_node(
                    (*this).eval_entry,
                    k,
                    LeafNode::value(*leaf, i),
                    *rhs_val_ptr,
                )
            } else {
                (*(*this).keep_lhs_only).call(k, LeafNode::value(*leaf, i))
            };
            if keep {
                if write_idx != i {
                    pair::assign_move_pair_move(
                        LeafNode::entries_mut(*leaf).add(write_idx),
                        LeafNode::entries_mut(*leaf).add(i),
                    );
                }
                write_idx = write_idx.wrapping_add(1);
            }
        }
        if !unshared && write_idx > 0 && write_idx < old_count {
            unshare_fn(leaf);
        }
        write_idx
    }
}

impl<MergeFunc: Copy>
    KnaMapDestructivelyMergeWithClosure<
        TupleValueNode,
        *mut ValueNode,
        8,
        MergeFunc,
        NeverKeepLhsOnly,
        LeafNode<TupleValueNode, *mut ValueNode>,
        MergeFunc,
        NeverKeepLhsOnly,
        9,
    >
{
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        leaf: *mut *mut LeafNode<TupleValueNode, *mut ValueNode>,
        mut unshared: bool,
        unshare_fn: impl Fn(*mut *mut LeafNode<TupleValueNode, *mut ValueNode>) + Copy,
    ) -> usize
    where
        MergeFunc: CallWithKey,
    {
        let old_count = (**leaf).base.num_keys as usize;
        let mut write_idx: usize = 0;
        for i in 0..old_count {
            let k = LeafNode::key(*leaf, i);
            while KnaMapConstIteratorValueNodeTuple::ne((*this).rhs_it, (*this).rhs_end)
                && lt_strong_ordering_2(
                    cmp_value_node(&raw const (*KnaMapConstIteratorValueNodeTuple::arrow((*this).rhs_it)).first, k),
                    CmpUnspecifiedParam { _empty: 0 },
                )
            {
                KnaMapConstIteratorValueNodeTuple::inc((*this).rhs_it);
            }
            let has_rhs = KnaMapConstIteratorValueNodeTuple::ne((*this).rhs_it, (*this).rhs_end)
                && eq_i32(&raw const (*KnaMapConstIteratorValueNodeTuple::arrow((*this).rhs_it)).first, k);
            let rhs_val_ptr: *const *mut ValueNode = if has_rhs {
                &raw const (*KnaMapConstIteratorValueNodeTuple::arrow((*this).rhs_it)).second
            } else {
                ptr::null()
            };
            if has_rhs {
                KnaMapConstIteratorValueNodeTuple::inc((*this).rhs_it);
            }
            if !has_rhs {
                continue;
            }
            if !unshared {
                let mut temp_val = *LeafNode::value(*leaf, i);
                let keep: bool = if has_rhs {
                    <KnaMapDestructivelyMergeWithClosure_2<
                        TupleValueNode,
                        *mut ValueNode,
                        8,
                        MergeFunc,
                        NeverKeepLhsOnly,
                    >>::call_value_node_2((*this).eval_entry, k, &raw mut temp_val, rhs_val_ptr)
                } else {
                    (*(*this).keep_lhs_only).call(k, &raw mut temp_val)
                };
                if !keep {
                    continue;
                }
                if write_idx == i
                    && KnaMap::<TupleValueNode, *mut ValueNode, 8, 9>::value_equals(
                        temp_val,
                        *LeafNode::value(*leaf, i),
                    )
                {
                    write_idx += 1;
                    continue;
                }
                unshare_fn(leaf);
                unshared = true;
                if write_idx != i {
                    TupleValueNode::assign(
                        &raw mut (*LeafNode::entries_mut(*leaf).add(write_idx)).first,
                        LeafNode::key(*leaf, i),
                    );
                }
                *LeafNode::value(*leaf, {
                    let v = write_idx;
                    write_idx = v.wrapping_add(1);
                    v
                }) = temp_val;
                continue;
            }
            let keep: bool = if has_rhs {
                <KnaMapDestructivelyMergeWithClosure_2<TupleValueNode, *mut ValueNode, 8, MergeFunc, NeverKeepLhsOnly>>::call_value_node_2((*this).eval_entry, k, LeafNode::value(*leaf, i), rhs_val_ptr)
            } else {
                (*(*this).keep_lhs_only).call(k, LeafNode::value(*leaf, i))
            };
            if keep {
                if write_idx != i {
                    pair::assign_move_pair_move(
                        LeafNode::entries_mut(*leaf).add(write_idx),
                        LeafNode::entries_mut(*leaf).add(i),
                    );
                }
                write_idx = write_idx.wrapping_add(1);
            }
        }
        if !unshared && write_idx > 0 && write_idx < old_count {
            unshare_fn(leaf);
        }
        write_idx
    }
}

impl KnaMapDestructivelyMergeWithClosureValueNodeDefaultMergeFuncTuple_2 {
    #[inline]
    pub unsafe fn call_2(
        this: *const Self,
        leaf: *mut *mut LeafNode<TupleValueNode, *mut ValueNode>,
        mut unshared: bool,
        unshare_fn: impl Fn(*mut *mut LeafNode<TupleValueNode, *mut ValueNode>) + Copy,
    ) -> usize {
        let old_count = (**leaf).base.num_keys as usize;
        let mut write_idx: usize = 0;
        for i in 0..old_count {
            let k = LeafNode::key(*leaf, i);
            while KnaMapConstIteratorValueNodeTuple::ne((*this).rhs_it, (*this).rhs_end)
                && lt_strong_ordering_2(
                    cmp_value_node(&raw const (*KnaMapConstIteratorValueNodeTuple::arrow((*this).rhs_it)).first, k),
                    CmpUnspecifiedParam { _empty: 0 },
                )
            {
                KnaMapConstIteratorValueNodeTuple::inc((*this).rhs_it);
            }
            let has_rhs = KnaMapConstIteratorValueNodeTuple::ne((*this).rhs_it, (*this).rhs_end)
                && eq_i32(&raw const (*KnaMapConstIteratorValueNodeTuple::arrow((*this).rhs_it)).first, k);
            let rhs_val_ptr: *const *mut ValueNode = if has_rhs {
                &raw const (*KnaMapConstIteratorValueNodeTuple::arrow((*this).rhs_it)).second
            } else {
                ptr::null()
            };
            if has_rhs {
                KnaMapConstIteratorValueNodeTuple::inc((*this).rhs_it);
            }
            if !has_rhs {
                continue;
            }
            if !unshared {
                let mut temp_val = *LeafNode::value(*leaf, i);
                let keep: bool = if has_rhs {
                    KnaMapDestructivelyMergeWithClosureValueNodeDefaultMergeFuncTuple::call_value_node(
                        (*this).eval_entry,
                        k,
                        &raw mut temp_val,
                        *rhs_val_ptr,
                    )
                } else {
                    (*(*this).keep_lhs_only).call(k, &raw mut temp_val)
                };
                if !keep {
                    continue;
                }
                if write_idx == i
                    && KnaMap::<TupleValueNode, *mut ValueNode, 8, 9>::value_equals(
                        temp_val,
                        *LeafNode::value(*leaf, i),
                    )
                {
                    write_idx += 1;
                    continue;
                }
                unshare_fn(leaf);
                unshared = true;
                if write_idx != i {
                    TupleValueNode::assign(
                        &raw mut (*LeafNode::entries_mut(*leaf).add(write_idx)).first,
                        LeafNode::key(*leaf, i),
                    );
                }
                *LeafNode::value(*leaf, {
                    let v = write_idx;
                    write_idx = v.wrapping_add(1);
                    v
                }) = temp_val;
                continue;
            }
            let keep: bool = if has_rhs {
                KnaMapDestructivelyMergeWithClosureValueNodeDefaultMergeFuncTuple::call_value_node(
                    (*this).eval_entry,
                    k,
                    LeafNode::value(*leaf, i),
                    *rhs_val_ptr,
                )
            } else {
                (*(*this).keep_lhs_only).call(k, LeafNode::value(*leaf, i))
            };
            if keep {
                if write_idx != i {
                    pair::assign_move_pair_move(
                        LeafNode::entries_mut(*leaf).add(write_idx),
                        LeafNode::entries_mut(*leaf).add(i),
                    );
                }
                write_idx = write_idx.wrapping_add(1);
            }
        }
        if !unshared && write_idx > 0 && write_idx < old_count {
            unshare_fn(leaf);
        }
        write_idx
    }
}

#[cfg(feature = "unittests")]
impl<MergeFunc: Copy>
    KnaMapDestructivelyMergeWithClosure<
        u32,
        MockAvailableExpression,
        4,
        MergeFunc,
        NeverKeepLhsOnly,
        LeafNode_2<u32, MockAvailableExpression, 4>,
        MergeFunc,
        NeverKeepLhsOnly,
        5,
    >
{
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        leaf: *mut *mut LeafNode_2<u32, MockAvailableExpression, 4>,
        mut unshared: bool,
        unshare_fn: impl Fn(*mut *mut LeafNode_2<u32, MockAvailableExpression, 4>) + Copy,
    ) -> usize
    where
        MergeFunc: CallI32<*const u32, MockAvailableExpression, MockAvailableExpression>,
    {
        let old_count = (**leaf).base.num_keys as usize;
        let mut write_idx: usize = 0;
        for i in 0..old_count {
            let k = LeafNode_2::key(*leaf, i);
            while KnaMapConstIteratorMockAvailableExpression::ne((*this).rhs_it, (*this).rhs_end)
                && (*KnaMapConstIteratorMockAvailableExpression::arrow((*this).rhs_it)).first < *k
            {
                KnaMapConstIteratorMockAvailableExpression::inc((*this).rhs_it);
            }
            let has_rhs = KnaMapConstIteratorMockAvailableExpression::ne((*this).rhs_it, (*this).rhs_end)
                && (*KnaMapConstIteratorMockAvailableExpression::arrow((*this).rhs_it)).first == *k;
            let rhs_val_ptr: *const MockAvailableExpression = if has_rhs {
                &raw const (*KnaMapConstIteratorMockAvailableExpression::arrow((*this).rhs_it)).second
            } else {
                ptr::null()
            };
            if has_rhs {
                KnaMapConstIteratorMockAvailableExpression::inc((*this).rhs_it);
            }
            if !has_rhs {
                continue;
            }
            if !unshared {
                let mut temp_val = *LeafNode_2::value(*leaf, i);
                let keep: bool = if has_rhs {
                    <KnaMapDestructivelyMergeWithClosure_2<u32, MockAvailableExpression, 4, MergeFunc, NeverKeepLhsOnly>>::call::<*const u32, MockAvailableExpression, MockAvailableExpression>((*this).eval_entry, k, temp_val, *rhs_val_ptr)
                } else {
                    (*(*this).keep_lhs_only).call(k, &raw mut temp_val)
                };
                if !keep {
                    continue;
                }
                if write_idx == i
                    && KnaMap_2::<u32, MockAvailableExpression, 4, 5>::value_equals_2(
                        temp_val,
                        *LeafNode_2::value(*leaf, i),
                    )
                {
                    write_idx += 1;
                    continue;
                }
                unshare_fn(leaf);
                unshared = true;
                if write_idx != i {
                    (*LeafNode_2::entries_mut(*leaf).add(write_idx)).first = *LeafNode_2::key(*leaf, i);
                }
                *LeafNode_2::value(*leaf, write_idx) = temp_val;
                write_idx = write_idx.wrapping_add(1);
                continue;
            }
            let keep: bool = if has_rhs {
                <KnaMapDestructivelyMergeWithClosure_2<u32, MockAvailableExpression, 4, MergeFunc, NeverKeepLhsOnly>>::call::<*const u32, MockAvailableExpression, MockAvailableExpression>((*this).eval_entry, k, *LeafNode_2::value(*leaf, i), *rhs_val_ptr)
            } else {
                (*(*this).keep_lhs_only).call(k, LeafNode_2::value(*leaf, i))
            };
            if keep {
                if write_idx != i {
                    pair::assign_move(
                        LeafNode_2::entries_mut(*leaf).add(write_idx),
                        LeafNode_2::entries_mut(*leaf).add(i),
                    );
                }
                write_idx = write_idx.wrapping_add(1);
            }
        }
        if !unshared && write_idx > 0 && write_idx < old_count {
            unshare_fn(leaf);
        }
        write_idx
    }
}

impl KnaMapDestructivelyMergeWithClosureAvailableExpression_2 {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        leaf: *mut *mut LeafNode<u32, AvailableExpression>,
        mut unshared: bool,
        unshare_fn: impl Fn(*mut *mut LeafNode<u32, AvailableExpression>) + Copy,
    ) -> usize {
        let old_count = (**leaf).base.num_keys as usize;
        let mut write_idx: usize = 0;
        for i in 0..old_count {
            let k = LeafNode::key(*leaf, i);
            while KnaMapConstIteratorAvailableExpression::ne((*this).rhs_it, (*this).rhs_end)
                && (*KnaMapConstIteratorAvailableExpression::arrow((*this).rhs_it)).first < *k
            {
                KnaMapConstIteratorAvailableExpression::inc((*this).rhs_it);
            }
            let has_rhs = KnaMapConstIteratorAvailableExpression::ne((*this).rhs_it, (*this).rhs_end)
                && (*KnaMapConstIteratorAvailableExpression::arrow((*this).rhs_it)).first == *k;
            let rhs_val_ptr: *const AvailableExpression = if has_rhs {
                &raw const (*KnaMapConstIteratorAvailableExpression::arrow((*this).rhs_it)).second
            } else {
                ptr::null()
            };
            if has_rhs {
                KnaMapConstIteratorAvailableExpression::inc((*this).rhs_it);
            }
            if !has_rhs {
                continue;
            }
            if !unshared {
                let mut temp_val = *LeafNode::value(*leaf, i);
                let keep: bool = if has_rhs {
                    KnaMapDestructivelyMergeWithClosureAvailableExpression::call(
                        (*this).eval_entry,
                        *k,
                        temp_val,
                        rhs_val_ptr,
                    )
                } else {
                    (*(*this).keep_lhs_only).call(k, &raw mut temp_val)
                };
                if !keep {
                    continue;
                }
                if write_idx == i
                    && KnaMap::<u32, AvailableExpression, 8, 9>::value_equals(temp_val, *LeafNode::value(*leaf, i))
                {
                    write_idx += 1;
                    continue;
                }
                unshare_fn(leaf);
                unshared = true;
                if write_idx != i {
                    (*LeafNode::entries_mut(*leaf).add(write_idx)).first = *LeafNode::key(*leaf, i);
                }
                *LeafNode::value(*leaf, write_idx) = temp_val;
                write_idx = write_idx.wrapping_add(1);
                continue;
            }
            let keep: bool = if has_rhs {
                KnaMapDestructivelyMergeWithClosureAvailableExpression::call(
                    (*this).eval_entry,
                    *k,
                    *LeafNode::value(*leaf, i),
                    rhs_val_ptr,
                )
            } else {
                (*(*this).keep_lhs_only).call(k, LeafNode::value(*leaf, i))
            };
            if keep {
                if write_idx != i {
                    pair::assign_move(LeafNode::entries_mut(*leaf).add(write_idx), LeafNode::entries_mut(*leaf).add(i));
                }
                write_idx = write_idx.wrapping_add(1);
            }
        }
        if !unshared && write_idx > 0 && write_idx < old_count {
            unshare_fn(leaf);
        }
        write_idx
    }
}

impl<T: Copy>
    KnaMapDestructivelyMergeWithClosure<
        PropertyKey,
        KnaMap<*mut ValueNode, *mut ValueNode, 8, 9>,
        8,
        *mut T,
        NeverKeepLhsOnly,
        LeafNodePropertyKey,
        T,
        NeverKeepLhsOnly,
        9,
    >
{
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        leaf: *mut *mut LeafNodePropertyKey,
        mut unshared: bool,
        unshare_fn: impl Fn(*mut *mut LeafNodePropertyKey) + Copy,
    ) -> usize
    where
        T: CallI32<
                PropertyKey,
                *mut KnaMap<*mut ValueNode, *mut ValueNode, 8, 9>,
                *const KnaMap<*mut ValueNode, *mut ValueNode, 8, 9>,
            >,
    {
        let old_count = (**leaf).base.num_keys as usize;
        let mut write_idx: usize = 0;
        for i in 0..old_count {
            let k = LeafNodePropertyKey::key(*leaf, i);
            while KnaMapConstIteratorValueNodeKnaMap::ne((*this).rhs_it, (*this).rhs_end)
                && (*KnaMapConstIteratorValueNodeKnaMap::arrow((*this).rhs_it)).first.lt(*k)
            {
                KnaMapConstIteratorValueNodeKnaMap::inc((*this).rhs_it);
            }
            let has_rhs = KnaMapConstIteratorValueNodeKnaMap::ne((*this).rhs_it, (*this).rhs_end)
                && (*KnaMapConstIteratorValueNodeKnaMap::arrow((*this).rhs_it)).first.eq(*k);
            let rhs_val_ptr: *const KnaMap<*mut ValueNode, *mut ValueNode, 8, 9> = if has_rhs {
                &raw const (*KnaMapConstIteratorValueNodeKnaMap::arrow((*this).rhs_it)).second
            } else {
                ptr::null()
            };
            if has_rhs {
                KnaMapConstIteratorValueNodeKnaMap::inc((*this).rhs_it);
            }
            if !has_rhs {
                continue;
            }
            if !unshared {
                // `clear_loaded_properties_for_key` clears an inner map in place
                // without erasing the outer entry, while `merge_loaded_properties`
                // returns `!lhs.empty()` to prune empty inner maps during merge.
                if has_rhs
                    && KnaMap::is_shared_with(LeafNodePropertyKey::value(*leaf, i), rhs_val_ptr)
                    && !KnaMap::empty(LeafNodePropertyKey::value(*leaf, i))
                {
                    if write_idx != i {
                        unshare_fn(leaf);
                        unshared = true;
                        PairPropertyKey::assign_move_pair_move_2(
                            LeafNodePropertyKey::entries_mut(*leaf).add(write_idx),
                            LeafNodePropertyKey::entries_mut(*leaf).add(i),
                        );
                    }
                    write_idx = write_idx.wrapping_add(1);
                    continue;
                }
                rt::scoped!(
                    KnaMap<*mut ValueNode, *mut ValueNode, 8, 9>,
                    temp_val = KnaMap::new_copy(LeafNodePropertyKey::value(*leaf, i))
                );
                let keep: bool = if has_rhs {
                    KnaMapDestructivelyMergeWithClosure_2::<
                        PropertyKey,
                        KnaMap<*mut ValueNode, *mut ValueNode, 8, 9>,
                        8,
                        *mut T,
                        NeverKeepLhsOnly,
                        T,
                    >::call::<
                        PropertyKey,
                        *mut KnaMap<*mut ValueNode, *mut ValueNode, 8, 9>,
                        *const KnaMap<*mut ValueNode, *mut ValueNode, 8, 9>,
                    >((*this).eval_entry, *k, &raw mut temp_val, rhs_val_ptr)
                } else {
                    (*(*this).keep_lhs_only).call(k, &raw mut temp_val)
                };
                if !keep {
                    continue;
                }
                if write_idx == i
                    && KnaMapPropertyKey::value_equals_kna_map(
                        &raw const temp_val,
                        LeafNodePropertyKey::value(*leaf, i),
                    )
                {
                    write_idx += 1;
                    continue;
                }
                unshare_fn(leaf);
                unshared = true;
                if write_idx != i {
                    (*LeafNodePropertyKey::entries_mut(*leaf).add(write_idx)).first =
                        *LeafNodePropertyKey::key(*leaf, i);
                }
                KnaMap::assign_move(LeafNodePropertyKey::value(*leaf, write_idx), &raw mut temp_val);
                write_idx = write_idx.wrapping_add(1);
                continue;
            }
            let keep: bool = if has_rhs {
                KnaMapDestructivelyMergeWithClosure_2::<
                    PropertyKey,
                    KnaMap<*mut ValueNode, *mut ValueNode, 8, 9>,
                    8,
                    *mut T,
                    NeverKeepLhsOnly,
                    T,
                >::call::<
                    PropertyKey,
                    *mut KnaMap<*mut ValueNode, *mut ValueNode, 8, 9>,
                    *const KnaMap<*mut ValueNode, *mut ValueNode, 8, 9>,
                >((*this).eval_entry, *k, LeafNodePropertyKey::value(*leaf, i), rhs_val_ptr)
            } else {
                (*(*this).keep_lhs_only).call(k, LeafNodePropertyKey::value(*leaf, i))
            };
            if keep {
                if write_idx != i {
                    PairPropertyKey::assign_move_pair_move_2(
                        LeafNodePropertyKey::entries_mut(*leaf).add(write_idx),
                        LeafNodePropertyKey::entries_mut(*leaf).add(i),
                    );
                }
                write_idx = write_idx.wrapping_add(1);
            }
        }
        if !unshared && write_idx > 0 && write_idx < old_count {
            unshare_fn(leaf);
        }
        write_idx
    }
}

impl KnaMapDestructivelyMergeWithClosureValueNodeKnaMapMergeForLoopClosureMergeForLoopClosure_3 {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        leaf: *mut *mut LeafNodePropertyKey,
        mut unshared: bool,
        unshare_fn: impl Fn(*mut *mut LeafNodePropertyKey) + Copy,
    ) -> usize {
        let old_count = (**leaf).base.num_keys as usize;
        let mut write_idx: usize = 0;
        for i in 0..old_count {
            let k = LeafNodePropertyKey::key(*leaf, i);
            while KnaMapConstIteratorValueNodeKnaMap::ne((*this).rhs_it, (*this).rhs_end)
                && (*KnaMapConstIteratorValueNodeKnaMap::arrow((*this).rhs_it)).first.lt(*k)
            {
                KnaMapConstIteratorValueNodeKnaMap::inc((*this).rhs_it);
            }
            let has_rhs = KnaMapConstIteratorValueNodeKnaMap::ne((*this).rhs_it, (*this).rhs_end)
                && (*KnaMapConstIteratorValueNodeKnaMap::arrow((*this).rhs_it)).first.eq(*k);
            let rhs_val_ptr: *const KnaMap<*mut ValueNode, *mut ValueNode, 8, 9> = if has_rhs {
                &raw const (*KnaMapConstIteratorValueNodeKnaMap::arrow((*this).rhs_it)).second
            } else {
                ptr::null()
            };
            if has_rhs {
                KnaMapConstIteratorValueNodeKnaMap::inc((*this).rhs_it);
            }
            if !unshared {
                rt::scoped!(
                    KnaMap<*mut ValueNode, *mut ValueNode, 8, 9>,
                    temp_val = KnaMap::new_copy(LeafNodePropertyKey::value(*leaf, i))
                );
                let keep: bool = if has_rhs {
                    KnaMapDestructivelyMergeWithClosureValueNodeKnaMapMergeForLoopClosureMergeForLoopClosure_2::call(
                        (*this).eval_entry,
                        *k,
                        &raw mut temp_val,
                        rhs_val_ptr,
                    )
                } else {
                    KnownNodeAspectsMergeForLoopClosure_4::call((*this).keep_lhs_only, *k, &raw mut temp_val)
                };
                if !keep {
                    continue;
                }
                if write_idx == i
                    && KnaMapPropertyKey::value_equals_kna_map(
                        &raw const temp_val,
                        LeafNodePropertyKey::value(*leaf, i),
                    )
                {
                    write_idx += 1;
                    continue;
                }
                unshare_fn(leaf);
                unshared = true;
                if write_idx != i {
                    (*LeafNodePropertyKey::entries_mut(*leaf).add(write_idx)).first =
                        *LeafNodePropertyKey::key(*leaf, i);
                }
                KnaMap::assign_move(LeafNodePropertyKey::value(*leaf, write_idx), &raw mut temp_val);
                write_idx = write_idx.wrapping_add(1);
                continue;
            }
            let keep: bool = if has_rhs {
                KnaMapDestructivelyMergeWithClosureValueNodeKnaMapMergeForLoopClosureMergeForLoopClosure_2::call(
                    (*this).eval_entry,
                    *k,
                    LeafNodePropertyKey::value(*leaf, i),
                    rhs_val_ptr,
                )
            } else {
                KnownNodeAspectsMergeForLoopClosure_4::call(
                    (*this).keep_lhs_only,
                    *k,
                    LeafNodePropertyKey::value(*leaf, i),
                )
            };
            if keep {
                if write_idx != i {
                    PairPropertyKey::assign_move_pair_move_2(
                        LeafNodePropertyKey::entries_mut(*leaf).add(write_idx),
                        LeafNodePropertyKey::entries_mut(*leaf).add(i),
                    );
                }
                write_idx = write_idx.wrapping_add(1);
            }
        }
        if !unshared && write_idx > 0 && write_idx < old_count {
            unshare_fn(leaf);
        }
        write_idx
    }
}

impl KnaMapDestructivelyMergeWithClosureNodeInfo_2 {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        leaf: *mut *mut LeafNode<*mut ValueNode, NodeInfo>,
        mut unshared: bool,
        unshare_fn: impl Fn(*mut *mut LeafNode<*mut ValueNode, NodeInfo>) + Copy,
    ) -> usize {
        let old_count = (**leaf).base.num_keys as usize;
        let mut write_idx: usize = 0;
        for i in 0..old_count {
            let k = LeafNode::key(*leaf, i);
            while KnaMapConstIteratorNodeInfo::ne((*this).rhs_it, (*this).rhs_end)
                && (*KnaMapConstIteratorNodeInfo::arrow((*this).rhs_it)).first < *k
            {
                KnaMapConstIteratorNodeInfo::inc((*this).rhs_it);
            }
            let has_rhs = KnaMapConstIteratorNodeInfo::ne((*this).rhs_it, (*this).rhs_end)
                && (*KnaMapConstIteratorNodeInfo::arrow((*this).rhs_it)).first == *k;
            let rhs_val_ptr: *const NodeInfo = if has_rhs {
                &raw const (*KnaMapConstIteratorNodeInfo::arrow((*this).rhs_it)).second
            } else {
                ptr::null()
            };
            if has_rhs {
                KnaMapConstIteratorNodeInfo::inc((*this).rhs_it);
            }
            if !has_rhs {
                continue;
            }
            if !unshared {
                let mut temp_val = *LeafNode::value(*leaf, i);
                let keep: bool = if has_rhs {
                    KnaMapDestructivelyMergeWithClosureNodeInfo::call(
                        (*this).eval_entry,
                        *k,
                        &raw mut temp_val,
                        rhs_val_ptr,
                    )
                } else {
                    (*(*this).keep_lhs_only).call(k, &raw mut temp_val)
                };
                if !keep {
                    continue;
                }
                if write_idx == i
                    && KnaMap::<*mut ValueNode, NodeInfo, 8, 9>::value_equals(
                        &raw const temp_val,
                        LeafNode::value(*leaf, i),
                    )
                {
                    write_idx += 1;
                    continue;
                }
                unshare_fn(leaf);
                unshared = true;
                if write_idx != i {
                    (*LeafNode::entries_mut(*leaf).add(write_idx)).first = *LeafNode::key(*leaf, i);
                }
                *LeafNode::value(*leaf, write_idx) = temp_val;
                write_idx = write_idx.wrapping_add(1);
                continue;
            }
            let keep: bool = if has_rhs {
                KnaMapDestructivelyMergeWithClosureNodeInfo::call(
                    (*this).eval_entry,
                    *k,
                    LeafNode::value(*leaf, i),
                    rhs_val_ptr,
                )
            } else {
                (*(*this).keep_lhs_only).call(k, LeafNode::value(*leaf, i))
            };
            if keep {
                if write_idx != i {
                    pair::assign_move(LeafNode::entries_mut(*leaf).add(write_idx), LeafNode::entries_mut(*leaf).add(i));
                }
                write_idx = write_idx.wrapping_add(1);
            }
        }
        if !unshared && write_idx > 0 && write_idx < old_count {
            unshare_fn(leaf);
        }
        write_idx
    }
}

impl KnaMapDestructivelyMergeWithClosureValueNodeMergeForLoopClosure_2 {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        leaf: *mut *mut LeafNode<*mut ValueNode, *mut ValueNode>,
        mut unshared: bool,
        unshare_fn: impl Fn(*mut *mut LeafNode<*mut ValueNode, *mut ValueNode>) + Copy,
    ) -> usize {
        let old_count = (**leaf).base.num_keys as usize;
        let mut write_idx: usize = 0;
        for i in 0..old_count {
            let k = LeafNode::key(*leaf, i);
            while KnaMapConstIteratorValueNode::ne((*this).rhs_it, (*this).rhs_end)
                && (*KnaMapConstIteratorValueNode::arrow((*this).rhs_it)).first < *k
            {
                KnaMapConstIteratorValueNode::inc((*this).rhs_it);
            }
            let has_rhs = KnaMapConstIteratorValueNode::ne((*this).rhs_it, (*this).rhs_end)
                && (*KnaMapConstIteratorValueNode::arrow((*this).rhs_it)).first == *k;
            let rhs_val_ptr: *const *mut ValueNode = if has_rhs {
                &raw const (*KnaMapConstIteratorValueNode::arrow((*this).rhs_it)).second
            } else {
                ptr::null()
            };
            if has_rhs {
                KnaMapConstIteratorValueNode::inc((*this).rhs_it);
            }
            if !has_rhs {
                continue;
            }
            if !unshared {
                let mut temp_val = *LeafNode::value(*leaf, i);
                let keep: bool = if has_rhs {
                    KnaMapDestructivelyMergeWithClosureValueNodeMergeForLoopClosure::call_merge_for_loop_closure(
                        (*this).eval_entry,
                        k,
                        &raw mut temp_val,
                        rhs_val_ptr,
                    )
                } else {
                    (*(*this).keep_lhs_only).call(k, &raw mut temp_val)
                };
                if !keep {
                    continue;
                }
                if write_idx == i
                    && KnaMap::<*mut ValueNode, *mut ValueNode, 8, 9>::value_equals(
                        temp_val,
                        *LeafNode::value(*leaf, i),
                    )
                {
                    write_idx += 1;
                    continue;
                }
                unshare_fn(leaf);
                unshared = true;
                if write_idx != i {
                    (*LeafNode::entries_mut(*leaf).add(write_idx)).first = *LeafNode::key(*leaf, i);
                }
                *LeafNode::value(*leaf, {
                    let v = write_idx;
                    write_idx = v.wrapping_add(1);
                    v
                }) = temp_val;
                continue;
            }
            let keep: bool = if has_rhs {
                KnaMapDestructivelyMergeWithClosureValueNodeMergeForLoopClosure::call_merge_for_loop_closure(
                    (*this).eval_entry,
                    k,
                    LeafNode::value(*leaf, i),
                    rhs_val_ptr,
                )
            } else {
                (*(*this).keep_lhs_only).call(k, LeafNode::value(*leaf, i))
            };
            if keep {
                if write_idx != i {
                    pair::assign_move(LeafNode::entries_mut(*leaf).add(write_idx), LeafNode::entries_mut(*leaf).add(i));
                }
                write_idx = write_idx.wrapping_add(1);
            }
        }
        if !unshared && write_idx > 0 && write_idx < old_count {
            unshare_fn(leaf);
        }
        write_idx
    }
}

impl KnaMapDestructivelyMergeWithClosureValueNodeMergeForLoopClosureRef_3 {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        leaf: *mut *mut LeafNode<*mut ValueNode, *mut ValueNode>,
        mut unshared: bool,
        unshare_fn: impl Fn(*mut *mut LeafNode<*mut ValueNode, *mut ValueNode>) + Copy,
    ) -> usize {
        let old_count = (**leaf).base.num_keys as usize;
        let mut write_idx: usize = 0;
        for i in 0..old_count {
            let k = LeafNode::key(*leaf, i);
            while KnaMapConstIteratorValueNode::ne((*this).rhs_it, (*this).rhs_end)
                && (*KnaMapConstIteratorValueNode::arrow((*this).rhs_it)).first < *k
            {
                KnaMapConstIteratorValueNode::inc((*this).rhs_it);
            }
            let has_rhs = KnaMapConstIteratorValueNode::ne((*this).rhs_it, (*this).rhs_end)
                && (*KnaMapConstIteratorValueNode::arrow((*this).rhs_it)).first == *k;
            let rhs_val_ptr: *const *mut ValueNode = if has_rhs {
                &raw const (*KnaMapConstIteratorValueNode::arrow((*this).rhs_it)).second
            } else {
                ptr::null()
            };
            if has_rhs {
                KnaMapConstIteratorValueNode::inc((*this).rhs_it);
            }
            if !unshared {
                let mut temp_val = *LeafNode::value(*leaf, i);
                let keep: bool = if has_rhs {
                    KnaMapDestructivelyMergeWithClosureValueNodeMergeForLoopClosureRef_2::call_merge_for_loop_closure_ref((*this).eval_entry, k, &raw mut temp_val, rhs_val_ptr)
                } else {
                    KnownNodeAspectsMergeForLoopClosure::call((*this).keep_lhs_only, *k, &raw mut temp_val)
                };
                if !keep {
                    continue;
                }
                if write_idx == i
                    && KnaMap::<*mut ValueNode, *mut ValueNode, 8, 9>::value_equals(
                        temp_val,
                        *LeafNode::value(*leaf, i),
                    )
                {
                    write_idx += 1;
                    continue;
                }
                unshare_fn(leaf);
                unshared = true;
                if write_idx != i {
                    (*LeafNode::entries_mut(*leaf).add(write_idx)).first = *LeafNode::key(*leaf, i);
                }
                *LeafNode::value(*leaf, {
                    let v = write_idx;
                    write_idx = v.wrapping_add(1);
                    v
                }) = temp_val;
                continue;
            }
            let keep: bool = if has_rhs {
                KnaMapDestructivelyMergeWithClosureValueNodeMergeForLoopClosureRef_2::call_merge_for_loop_closure_ref(
                    (*this).eval_entry,
                    k,
                    LeafNode::value(*leaf, i),
                    rhs_val_ptr,
                )
            } else {
                KnownNodeAspectsMergeForLoopClosure::call((*this).keep_lhs_only, *k, LeafNode::value(*leaf, i))
            };
            if keep {
                if write_idx != i {
                    pair::assign_move(LeafNode::entries_mut(*leaf).add(write_idx), LeafNode::entries_mut(*leaf).add(i));
                }
                write_idx = write_idx.wrapping_add(1);
            }
        }
        if !unshared && write_idx > 0 && write_idx < old_count {
            unshare_fn(leaf);
        }
        write_idx
    }
}

impl KnaMapDestructivelyMergeWithClosureValueNodeDefaultMergeFunc_2 {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        leaf: *mut *mut LeafNode<*mut ValueNode, *mut ValueNode>,
        mut unshared: bool,
        unshare_fn: impl Fn(*mut *mut LeafNode<*mut ValueNode, *mut ValueNode>) + Copy,
    ) -> usize {
        let old_count = (**leaf).base.num_keys as usize;
        let mut write_idx: usize = 0;
        for i in 0..old_count {
            let k = LeafNode::key(*leaf, i);
            while KnaMapConstIteratorValueNode::ne((*this).rhs_it, (*this).rhs_end)
                && (*KnaMapConstIteratorValueNode::arrow((*this).rhs_it)).first < *k
            {
                KnaMapConstIteratorValueNode::inc((*this).rhs_it);
            }
            let has_rhs = KnaMapConstIteratorValueNode::ne((*this).rhs_it, (*this).rhs_end)
                && (*KnaMapConstIteratorValueNode::arrow((*this).rhs_it)).first == *k;
            let rhs_val_ptr: *const *mut ValueNode = if has_rhs {
                &raw const (*KnaMapConstIteratorValueNode::arrow((*this).rhs_it)).second
            } else {
                ptr::null()
            };
            if has_rhs {
                KnaMapConstIteratorValueNode::inc((*this).rhs_it);
            }
            if !has_rhs {
                continue;
            }
            if !unshared {
                let mut temp_val = *LeafNode::value(*leaf, i);
                let keep: bool = if has_rhs {
                    KnaMapDestructivelyMergeWithClosureValueNodeDefaultMergeFunc::call_value_node(
                        (*this).eval_entry,
                        k,
                        &raw mut temp_val,
                        *rhs_val_ptr,
                    )
                } else {
                    (*(*this).keep_lhs_only).call(k, &raw mut temp_val)
                };
                if !keep {
                    continue;
                }
                if write_idx == i
                    && KnaMap::<*mut ValueNode, *mut ValueNode, 8, 9>::value_equals(
                        temp_val,
                        *LeafNode::value(*leaf, i),
                    )
                {
                    write_idx += 1;
                    continue;
                }
                unshare_fn(leaf);
                unshared = true;
                if write_idx != i {
                    (*LeafNode::entries_mut(*leaf).add(write_idx)).first = *LeafNode::key(*leaf, i);
                }
                *LeafNode::value(*leaf, {
                    let v = write_idx;
                    write_idx = v.wrapping_add(1);
                    v
                }) = temp_val;
                continue;
            }
            let keep: bool = if has_rhs {
                KnaMapDestructivelyMergeWithClosureValueNodeDefaultMergeFunc::call_value_node(
                    (*this).eval_entry,
                    k,
                    LeafNode::value(*leaf, i),
                    *rhs_val_ptr,
                )
            } else {
                (*(*this).keep_lhs_only).call(k, LeafNode::value(*leaf, i))
            };
            if keep {
                if write_idx != i {
                    pair::assign_move(LeafNode::entries_mut(*leaf).add(write_idx), LeafNode::entries_mut(*leaf).add(i));
                }
                write_idx = write_idx.wrapping_add(1);
            }
        }
        if !unshared && write_idx > 0 && write_idx < old_count {
            unshare_fn(leaf);
        }
        write_idx
    }
}

impl KnaMap<u32, AvailableExpression, 8, 9> {
    #[inline]
    pub unsafe fn insert_impl<Args0: Copy, T: Copy>(
        this: *mut Self,
        k: *const u32,
        args: T,
    ) -> pair<*mut pair<u32, AvailableExpression>, bool>
    where
        Self: InsertIntoNonFullLeafU32<u32, AvailableExpression, T, Args0, ()>,
    {
        if (*this).root.is_null() {
            let mut leaf = Self::alloc_leaf(this);
            let res =
                <Self as InsertIntoNonFullLeafU32<u32, AvailableExpression, T, Args0, ()>>::insert_into_non_full_leaf(
                    leaf, 0, k, args,
                );
            (*this).root = leaf as *mut TreeNodeBase<u32, AvailableExpression>;
            (*this).size = 1;
            return pair::with_u1(res, true);
        }
        rt::local!(path, [PathEntry<u32, AvailableExpression, 8, 9>; MAX_DEPTH]);
        let mut depth: usize = 0;
        let mut curr = (*this).root;
        while !(*curr).is_leaf {
            let internal = curr as *mut InternalNode<u32, AvailableExpression, 8, 9>;
            let idx = KnaMap::<u32, AvailableExpression, 8, 9>::find_child_index(internal, k);
            // DCHECK_LT(depth, MAX_DEPTH);
            *(path as *mut PathEntry<u32, AvailableExpression, 8, 9>).add(depth) =
                PathEntry::<u32, AvailableExpression, 8, 9> {
                    parent: internal,
                    child_idx: idx as u16,
                    _of: PhantomData,
                };
            depth = depth.wrapping_add(1);
            curr = *(&raw mut (*internal).children as *mut *mut TreeNodeBase<u32, AvailableExpression>).add(idx);
        }
        let mut leaf = curr as *mut LeafNode<u32, AvailableExpression>;
        let pos = KnaMap::<u32, AvailableExpression, 8, 9>::lower_bound(leaf, k);
        leaf = Self::unshare_path_to_leaf(this, path as *mut PathEntry<u32, AvailableExpression, 8, 9>, depth, leaf);
        if pos < (*leaf).base.num_keys as usize && *LeafNode::key(leaf, pos) == *k {
            return pair::with_u1(LeafNode::entries_mut(leaf).add(pos), false);
        }
        (*this).size = (*this).size.wrapping_add(1);
        if (*leaf).base.num_keys < 8 {
            return pair::with_u1(
                <Self as InsertIntoNonFullLeafU32<u32, AvailableExpression, T, Args0, ()>>::insert_into_non_full_leaf(
                    leaf, pos, k, args,
                ),
                true,
            );
        }
        // Split full leaf into `leaf` (left) and `right`.
        let right = Self::alloc_leaf(this);
        let left_entries = LeafNode::entries_mut(leaf);
        let right_entries = LeafNode::entries_mut(right);
        let inserted_ptr: *mut pair<u32, AvailableExpression> = if pos <= MIN_KEYS {
            for i in 0..MIN_KEYS {
                rt::new_at(right_entries.add(i), *left_entries.add(MIN_KEYS.wrapping_add(i)));
            }
            (*right).base.num_keys = MIN_KEYS as u16;
            (*leaf).base.num_keys = MIN_KEYS as u16;
            <Self as InsertIntoNonFullLeafU32<u32, AvailableExpression, T, Args0, ()>>::insert_into_non_full_leaf(
                leaf, pos, k, args,
            )
        } else {
            let split = MIN_KEYS + 1;
            let right_initial: usize = 8 - (MIN_KEYS + 1);
            for i in 0..right_initial {
                rt::new_at(right_entries.add(i), *left_entries.add(split.wrapping_add(i)));
            }
            (*leaf).base.num_keys = split as u16;
            (*right).base.num_keys = right_initial as u16;
            <Self as InsertIntoNonFullLeafU32<u32, AvailableExpression, T, Args0, ()>>::insert_into_non_full_leaf(
                right,
                pos.wrapping_sub(split),
                k,
                args,
            )
        };
        let mut up_key = *LeafNode::key(right, 0);
        let mut up_child = right as *mut TreeNodeBase<u32, AvailableExpression>;
        let mut d = (depth as i32).wrapping_sub(1);
        while d >= 0 {
            {
                let parent = (*(path as *mut PathEntry<u32, AvailableExpression, 8, 9>).offset(d as isize)).parent;
                let idx =
                    (*(path as *mut PathEntry<u32, AvailableExpression, 8, 9>).offset(d as isize)).child_idx as usize;
                let p_count = (*parent).base.num_keys as usize;
                if p_count < 8 {
                    let p_keys = InternalNode::keys_mut(parent);
                    let mut i = p_count;
                    while i > idx {
                        Self::set_key(parent, i, *p_keys.add(i - 1));
                        *(&raw mut (*parent).children as *mut *mut TreeNodeBase<u32, AvailableExpression>)
                            .add(i.wrapping_add(1)) =
                            *(&raw mut (*parent).children as *mut *mut TreeNodeBase<u32, AvailableExpression>).add(i);
                        i -= 1;
                    }
                    Self::set_key(parent, idx, up_key);
                    *(&raw mut (*parent).children as *mut *mut TreeNodeBase<u32, AvailableExpression>).add(idx + 1) =
                        up_child;
                    (*parent).base.num_keys = (p_count + 1) as u16;
                    return pair::with_u1(inserted_ptr, true);
                }
                // Split full InternalNode `parent`.
                rt::local!(tmp_keys_buf, rt::Align4<[i8; 36]>);
                let tmp_keys = launder(&raw mut (*tmp_keys_buf).0 as *mut u32);
                rt::local!(tmp_children, [*mut TreeNodeBase<u32, AvailableExpression>; 10]);
                let p_keys = InternalNode::keys_mut(parent) as *const u32;
                for i in 0..idx {
                    rt::new_at(tmp_keys.add(i), *p_keys.add(i));
                    *(tmp_children as *mut *mut TreeNodeBase<u32, AvailableExpression>).add(i) =
                        *(&raw mut (*parent).children as *mut *mut TreeNodeBase<u32, AvailableExpression>).add(i);
                }
                *(tmp_children as *mut *mut TreeNodeBase<u32, AvailableExpression>).add(idx) =
                    *(&raw mut (*parent).children as *mut *mut TreeNodeBase<u32, AvailableExpression>).add(idx);
                rt::new_at(tmp_keys.add(idx), up_key);
                *(tmp_children as *mut *mut TreeNodeBase<u32, AvailableExpression>).add(idx + 1) = up_child;
                for i in idx..8 {
                    rt::new_at(tmp_keys.add(i + 1), *p_keys.add(i));
                    *(tmp_children as *mut *mut TreeNodeBase<u32, AvailableExpression>).add(i.wrapping_add(2)) =
                        *(&raw mut (*parent).children as *mut *mut TreeNodeBase<u32, AvailableExpression>).add(i + 1);
                }
                (*parent).base.num_keys = MIN_KEYS as u16;
                for i in 0..MIN_KEYS {
                    Self::set_key(parent, i, *tmp_keys.add(i));
                    *(&raw mut (*parent).children as *mut *mut TreeNodeBase<u32, AvailableExpression>).add(i) =
                        *(tmp_children as *mut *mut TreeNodeBase<u32, AvailableExpression>).add(i);
                }
                (*parent).children[MIN_KEYS] = (*tmp_children)[MIN_KEYS];
                let right_internal = Self::alloc_internal(this);
                (*right_internal).base.num_keys = MIN_KEYS as u16;
                for i in 0..MIN_KEYS {
                    Self::set_key(right_internal, i, *tmp_keys.add((MIN_KEYS + 1).wrapping_add(i)));
                    *(&raw mut (*right_internal).children as *mut *mut TreeNodeBase<u32, AvailableExpression>).add(i) =
                        *(tmp_children as *mut *mut TreeNodeBase<u32, AvailableExpression>)
                            .add((MIN_KEYS + 1).wrapping_add(i));
                }
                (*right_internal).children[MIN_KEYS] = (*tmp_children)[8 + 1];
                up_key = *tmp_keys.add(MIN_KEYS);
                up_child = right_internal as *mut TreeNodeBase<u32, AvailableExpression>;
            }
            d -= 1;
        }
        check_lt!(depth.wrapping_add(1));
        let new_root = Self::alloc_internal(this);
        (*new_root).base.num_keys = 1;
        Self::set_key(new_root, 0, up_key);
        (*new_root).children[0] = (*this).root;
        (*new_root).children[1] = up_child;
        (*this).root = new_root as *mut TreeNodeBase<u32, AvailableExpression>;
        pair::with_u1(inserted_ptr, true)
    }
}

impl KnaMap<*mut ValueNode, NodeInfo, 8, 9> {
    #[inline]
    pub unsafe fn mutate_values_rec(
        this: *mut Self,
        curr: *mut TreeNodeBase<*mut ValueNode, NodeInfo>,
        path: *mut PathEntry<*mut ValueNode, NodeInfo, 8, 9>,
        depth: usize,
        mut path_unshared: bool,
        fn_: impl Fn(*mut ValueNode, *mut NodeInfo) + Copy,
    ) {
        if (*curr).is_leaf {
            let mut leaf = curr as *mut LeafNode<*mut ValueNode, NodeInfo>;
            let mut unshared = path_unshared && (*leaf).base.ref_count == 1;
            let mut i: usize = 0;
            let n = (*leaf).base.num_keys as usize;
            while i < n {
                'next: {
                    if !unshared {
                        let mut temp_val = *LeafNode::value(leaf, i);
                        fn_(*LeafNode::key(leaf, i), &raw mut temp_val);
                        if KnaMap::<*mut ValueNode, NodeInfo, 8, 9>::value_equals(
                            &raw const temp_val,
                            LeafNode::value(leaf, i),
                        ) {
                            break 'next;
                        }
                        leaf = Self::unshare_path_to_leaf(this, path, depth, leaf);
                        unshared = true;
                        *LeafNode::value(leaf, i) = temp_val;
                        break 'next;
                    }
                    fn_(*LeafNode::key(leaf, i), LeafNode::value(leaf, i));
                }
                i += 1;
            }
            return;
        }
        // DCHECK_LT(depth, MAX_DEPTH);
        let mut internal = curr as *mut InternalNode<*mut ValueNode, NodeInfo, 8, 9>;
        let count = (*internal).base.num_keys as usize;
        let mut i: usize = 0;
        while i <= count {
            *path.add(depth) =
                PathEntry::<*mut ValueNode, NodeInfo, 8, 9> { parent: internal, child_idx: i as u16, _of: PhantomData };
            Self::mutate_values_rec(
                this,
                *(&raw mut (*internal).children as *mut *mut TreeNodeBase<*mut ValueNode, NodeInfo>).add(i),
                path,
                depth.wrapping_add(1),
                path_unshared && (*internal).base.ref_count == 1,
                fn_,
            );
            // Reload `internal` in case a descendant unshared the path; if so, the
            // path down to `internal` is now exclusively owned (`ref_count == 1`).
            if (*path.add(depth)).parent != internal {
                internal = (*path.add(depth)).parent;
                path_unshared = true;
            }
            i += 1;
        }
    }
}

impl<Key: Copy, Value: Copy, const MAX_KEYS: usize, const N: usize> rt::Destroy for KnaMap_2<Key, Value, MAX_KEYS, N> {
    #[inline(always)]
    unsafe fn destroy(this: *mut KnaMap_2<Key, Value, MAX_KEYS, N>) { KnaMap_2::destroy(this) }
}

impl<Key: Copy, Value: Copy, const MAX_KEYS: usize, const N: usize> rt::Destroy for KnaMap<Key, Value, MAX_KEYS, N>
where
    KnaMap<Key, Value, MAX_KEYS, N>: Release<Key, Value, MAX_KEYS>,
{
    #[inline(always)]
    unsafe fn destroy(this: *mut KnaMap<Key, Value, MAX_KEYS, N>) { KnaMap::<Key, Value, MAX_KEYS, N>::destroy(this) }
}

pub type KnaMapPoolI32_4 = KnaMapPool<i32, i32, 4, LeafNode_2<i32, i32, 4>, 5>;

pub type KnaMapPoolI32_8 = KnaMapPool<i32, i32, 8, LeafNode_2<i32, i32>, 9>;

#[cfg(feature = "unittests")]
pub type KnaMapPoolMockNodeInfo = KnaMapPool<i32, MockNodeInfo, 4, LeafNode_2<i32, MockNodeInfo, 4>, 5>;

pub type KnaMapPoolI32KnaMap = KnaMapPool<i32, KnaMap_2<i32, i32, 4, 5>, 4, LeafNodeI32, 5>;

pub type KnaMapPoolValueNodePair = KnaMapPool<
    pair<*mut ValueNode, *mut ValueNode>,
    *mut ValueNode,
    8,
    LeafNode<pair<*mut ValueNode, *mut ValueNode>, *mut ValueNode>,
    9,
>;

pub type KnaMapPoolValueNodeTuple =
    KnaMapPool<TupleValueNode, *mut ValueNode, 8, LeafNode<TupleValueNode, *mut ValueNode>, 9>;

#[cfg(feature = "unittests")]
pub type KnaMapPoolMockAvailableExpression =
    KnaMapPool<u32, MockAvailableExpression, 4, LeafNode_2<u32, MockAvailableExpression, 4>, 5>;

pub type KnaMapPoolAvailableExpression = KnaMapPool<u32, AvailableExpression, 8, LeafNode<u32, AvailableExpression>, 9>;

pub type KnaMapPoolValueNodeKnaMap =
    KnaMapPool<PropertyKey, KnaMap<*mut ValueNode, *mut ValueNode, 8, 9>, 8, LeafNodePropertyKey, 9>;

pub type KnaMapPoolNodeInfo = KnaMapPool<*mut ValueNode, NodeInfo, 8, LeafNode<*mut ValueNode, NodeInfo>, 9>;

pub type KnaMapPoolValueNode =
    KnaMapPool<*mut ValueNode, *mut ValueNode, 8, LeafNode<*mut ValueNode, *mut ValueNode>, 9>;

pub type KnaMapConstIteratorI32_4 = KnaMapConstIterator<i32, i32, 4, LeafNode_2<i32, i32, 4>, 5>;

pub type KnaMapConstIteratorI32_8 = KnaMapConstIterator<i32, i32, 8, LeafNode_2<i32, i32>, 9>;

#[cfg(feature = "unittests")]
pub type KnaMapConstIteratorMockNodeInfo =
    KnaMapConstIterator<i32, MockNodeInfo, 4, LeafNode_2<i32, MockNodeInfo, 4>, 5>;

pub type KnaMapConstIteratorI32KnaMap = KnaMapConstIterator<i32, KnaMap_2<i32, i32, 4, 5>, 4, LeafNodeI32, 5>;

pub type KnaMapConstIteratorValueNodePair = KnaMapConstIterator<
    pair<*mut ValueNode, *mut ValueNode>,
    *mut ValueNode,
    8,
    LeafNode<pair<*mut ValueNode, *mut ValueNode>, *mut ValueNode>,
    9,
>;

pub type KnaMapConstIteratorValueNodeTuple =
    KnaMapConstIterator<TupleValueNode, *mut ValueNode, 8, LeafNode<TupleValueNode, *mut ValueNode>, 9>;

#[cfg(feature = "unittests")]
pub type KnaMapConstIteratorMockAvailableExpression =
    KnaMapConstIterator<u32, MockAvailableExpression, 4, LeafNode_2<u32, MockAvailableExpression, 4>, 5>;

pub type KnaMapConstIteratorAvailableExpression =
    KnaMapConstIterator<u32, AvailableExpression, 8, LeafNode<u32, AvailableExpression>, 9>;

pub type KnaMapConstIteratorValueNodeKnaMap =
    KnaMapConstIterator<PropertyKey, KnaMap<*mut ValueNode, *mut ValueNode, 8, 9>, 8, LeafNodePropertyKey, 9>;

pub type KnaMapConstIteratorNodeInfo =
    KnaMapConstIterator<*mut ValueNode, NodeInfo, 8, LeafNode<*mut ValueNode, NodeInfo>, 9>;

pub type KnaMapConstIteratorValueNode =
    KnaMapConstIterator<*mut ValueNode, *mut ValueNode, 8, LeafNode<*mut ValueNode, *mut ValueNode>, 9>;

pub trait Entries<Key, Value>: Sized {
    unsafe fn entries(this: *const Self) -> *const pair<Key, Value>;
}

impl<Key: Copy, Value: Copy, const MAX_KEYS: usize, T: Copy, const N: usize> gtest::Eq
    for KnaMapConstIterator<Key, Value, MAX_KEYS, T, N>
{
    #[inline(always)]
    unsafe fn eq(this: *const Self, other: *const Self) -> bool {
        KnaMapConstIterator::<Key, Value, MAX_KEYS, T, N>::eq(this, other)
    }
}

pub type ConstIteratorStackEntryI32 = ConstIteratorStackEntry<i32, KnaMap_2<i32, i32, 4, 5>, 4, 5>;

pub type ConstIteratorStackEntryValueNode =
    ConstIteratorStackEntry<pair<*mut ValueNode, *mut ValueNode>, *mut ValueNode, 8, 9>;

pub type ConstIteratorStackEntryPropertyKey =
    ConstIteratorStackEntry<PropertyKey, KnaMap<*mut ValueNode, *mut ValueNode, 8, 9>, 8, 9>;

pub type KnaMapIteratorI32 = KnaMapIterator<i32, KnaMap_2<i32, i32, 4, 5>, 4>;

pub type KnaMapIteratorPropertyKey = KnaMapIterator<PropertyKey, KnaMap<*mut ValueNode, *mut ValueNode, 8, 9>>;

impl<Key: Copy, Value: Copy, const MAX_KEYS: usize, const N: usize>
    Eq_2<KnaMapConstIterator<Key, Value, MAX_KEYS, LeafNode<Key, Value, MAX_KEYS>, N>>
    for KnaMapIterator<Key, Value, MAX_KEYS>
{
    #[inline(always)]
    unsafe fn eq(
        this: Self,
        other: *const KnaMapConstIterator<Key, Value, MAX_KEYS, LeafNode<Key, Value, MAX_KEYS>, N>,
    ) -> bool {
        KnaMapIterator::<Key, Value, MAX_KEYS>::eq::<N>(this, other)
    }
}

impl<Key: Copy, Value: Copy, const MAX_KEYS: usize, const N: usize>
    NewWithN<*mut KnaMapPool<Key, Value, MAX_KEYS, LeafNode_2<Key, Value, MAX_KEYS>, N>>
    for KnaMap_2<Key, Value, MAX_KEYS, N>
{
    #[inline(always)]
    unsafe fn new(pool: *mut KnaMapPool<Key, Value, MAX_KEYS, LeafNode_2<Key, Value, MAX_KEYS>, N>) -> Self {
        KnaMap_2::<Key, Value, MAX_KEYS, N>::new(pool)
    }
}

impl<Key: Copy, Value: Copy, const MAX_KEYS: usize, const N: usize>
    NewWithN<*mut KnaMapPool<Key, Value, MAX_KEYS, LeafNode<Key, Value, MAX_KEYS>, N>>
    for KnaMap<Key, Value, MAX_KEYS, N>
{
    #[inline(always)]
    unsafe fn new(pool: *mut KnaMapPool<Key, Value, MAX_KEYS, LeafNode<Key, Value, MAX_KEYS>, N>) -> Self {
        KnaMap::<Key, Value, MAX_KEYS, N>::new(pool)
    }
}

impl<Key: Copy, Value: Copy> NewWithZone<*const KnaMap_2<Key, Value, 4, 5>, (), false, (), (), false>
    for KnaMap_2<Key, Value, 4, 5>
{
    #[inline(always)]
    unsafe fn new(other: *const Self) -> Self { KnaMap_2::<Key, Value, 4, 5>::new_copy(other) }
}

impl<Key: Copy, Value: Copy, const MAX_KEYS: usize, const N: usize>
    NewWithZone<*const KnaMap<Key, Value, MAX_KEYS, N>, (), false, (), (), false> for KnaMap<Key, Value, MAX_KEYS, N>
{
    #[inline(always)]
    unsafe fn new(other: *const Self) -> Self { KnaMap::<Key, Value, MAX_KEYS, N>::new_copy(other) }
}

#[cfg(feature = "unittests")]
rt::forward!(KnaMap_2<i32, i32, 4, 5> as NewWithZone<*mut KnaMap_2<i32, i32, 4, 5>, (), false, (), (), false>: new(other: *mut Self) -> Self = Self::new_move);
rt::forward!(KnaMap<*mut ValueNode, *mut ValueNode, 8, 9> as NewWithZone<*mut KnaMap<*mut ValueNode, *mut ValueNode, 8, 9>, (), false, (), (), false>: new(other: *mut Self) -> Self = Self::new_move);

pub trait Release<Key, Value, const MAX_KEYS: usize>: Sized {
    unsafe fn release(this: *mut Self, node: *mut TreeNodeBase<Key, Value, MAX_KEYS>);
}

impl<Key: Copy, Value: Copy, const MAX_KEYS: usize, const N: usize> Dtor<(), (), (), 0, 0, 0>
    for KnaMap_2<Key, Value, MAX_KEYS, N>
{
    #[inline(always)]
    unsafe fn dtor(this: *mut Self) { KnaMap_2::<Key, Value, MAX_KEYS, N>::destroy(this) }
}

impl<Key: Copy, Value: Copy, const MAX_KEYS: usize, const N: usize> Dtor<(), (), (), 0, 0, 0>
    for KnaMap<Key, Value, MAX_KEYS, N>
where
    Self: Release<Key, Value, MAX_KEYS>,
{
    #[inline(always)]
    unsafe fn dtor(this: *mut Self) { KnaMap::<Key, Value, MAX_KEYS, N>::destroy(this) }
}

impl<const MAX_KEYS: usize, const N: usize> OpAssign<*mut KnaMap_2<i32, i32, MAX_KEYS, N>, (), (), ()>
    for KnaMap_2<i32, i32, MAX_KEYS, N>
{
    #[inline(always)]
    unsafe fn op_assign(this: *mut Self, other: *mut Self) -> *mut Self {
        KnaMap_2::<i32, i32, MAX_KEYS, N>::assign_move(this, other)
    }
}

impl<Key: Copy, Value: Copy> OpAssign<*mut KnaMap<Key, Value, 8, 9>, (), (), ()> for KnaMap<Key, Value, 8, 9> {
    #[inline(always)]
    unsafe fn op_assign(this: *mut Self, other: *mut Self) -> *mut Self {
        KnaMap::<Key, Value, 8, 9>::assign_move(this, other)
    }
}

impl<const MAX_KEYS: usize, const N: usize> Empty for KnaMap_2<i32, i32, MAX_KEYS, N> {
    #[inline(always)]
    unsafe fn empty(this: *const Self) -> bool { KnaMap_2::<i32, i32, MAX_KEYS, N>::empty(this) }
}

impl<Key: Copy, Value: Copy> Empty for KnaMap<Key, Value, 8, 9> {
    #[inline(always)]
    unsafe fn empty(this: *const Self) -> bool { KnaMap::<Key, Value, 8, 9>::empty(this) }
}

pub trait FindConstIterator<Key, Value, const MAX_KEYS: usize, const N: usize>: Sized {
    unsafe fn find_const_iterator(
        this: *const Self,
        k: *const Key,
    ) -> KnaMapConstIterator<Key, Value, MAX_KEYS, LeafNode<Key, Value, MAX_KEYS>, N>;
}

pub trait FindMutableEntry<Key, Value>: Sized {
    unsafe fn find_mutable_entry(this: *mut Self, k: *const Key) -> *mut pair<Key, Value>;
}

pub trait InsertImpl<Key, Value, const N: u16, const M: usize, const K: usize, const L: usize>: Sized {
    unsafe fn insert_impl(this: *mut Self, k: *const Key) -> pair<*mut pair<Key, Value>, bool>;
}

pub trait InsertImplValueNode<Key, Value>: Sized {
    unsafe fn insert_impl(this: *mut Self, k: *const Key) -> pair<*mut pair<Key, Value>, bool>;
}

pub trait InsertImplValueNodeWithArgs<Key, T, Value, Args0, U>: Sized {
    unsafe fn insert_impl(this: *mut Self, k: *const Key, args: T) -> pair<*mut pair<Key, Value>, bool>;
}

pub trait MutateValuesRec_2<const MAX_KEYS: usize, const N: usize, T>: Sized {
    unsafe fn mutate_values_rec(
        this: *mut Self,
        curr: *mut TreeNodeBase<i32, i32, MAX_KEYS>,
        path: *mut PathEntry<i32, i32, MAX_KEYS, N>,
        depth: usize,
        path_unshared: bool,
        fn_: impl Fn(T, *mut i32) + Copy,
    );
}

pub trait MutateValuesRecRemapPropertyAndContextNodesClosure<Key, Value, MutateFn>: Sized {
    unsafe fn mutate_values_rec(
        this: *mut Self,
        curr: *mut TreeNodeBase<Key, Value>,
        path: *mut PathEntry<Key, Value, 8, 9>,
        depth: usize,
        path_unshared: bool,
        fn_: *mut MutateFn,
    );
}

pub trait MutateValuesRec<Key, Value, T>: Sized {
    unsafe fn mutate_values_rec(
        this: *mut Self,
        curr: *mut TreeNodeBase<Key, Value>,
        path: *mut PathEntry<Key, Value, 8, 9>,
        depth: usize,
        path_unshared: bool,
        fn_: impl Fn(T, *mut Value) + Copy,
    );
}

pub trait Call: Sized {
    unsafe fn call(this: *const Self, node: *mut ValueNode) -> *mut ValueNode;
}

impl RemapKeys<pair<*mut ValueNode, *mut ValueNode>, pair<*mut ValueNode, *mut ValueNode>> for KnaMapValueNode {
    #[inline(always)]
    unsafe fn remap_keys(
        this: *mut Self,
        remap_key: impl Fn(pair<*mut ValueNode, *mut ValueNode>) -> pair<*mut ValueNode, *mut ValueNode> + Copy,
        combine: impl Fn(*mut *mut ValueNode, *mut ValueNode) + Copy,
    ) {
        KnaMapValueNode::remap_keys_with_combine(this, remap_key, combine)
    }
}

impl RemapKeys<*const TupleValueNode, TupleValueNode> for KnaMap<TupleValueNode, *mut ValueNode, 8, 9> {
    #[inline(always)]
    unsafe fn remap_keys(
        this: *mut Self,
        remap_key: impl Fn(*const TupleValueNode) -> TupleValueNode + Copy,
        combine: impl Fn(*mut *mut ValueNode, *mut ValueNode) + Copy,
    ) {
        KnaMap::<TupleValueNode, *mut ValueNode, 8, 9>::remap_keys_with_combine(this, remap_key, combine)
    }
}

pub trait RemapKeys<T, Key>: Sized {
    unsafe fn remap_keys(
        this: *mut Self,
        remap_key: impl Fn(T) -> Key + Copy,
        combine: impl Fn(*mut *mut ValueNode, *mut ValueNode) + Copy,
    );
}

pub trait CallWithLeaf<const MAX_KEYS: usize>: Sized {
    unsafe fn call(
        this: *const Self,
        leaf: *mut *mut LeafNode_2<i32, i32, MAX_KEYS>,
        unshared: bool,
        unshare_fn: impl Fn(*mut *mut LeafNode_2<i32, i32, MAX_KEYS>) + Copy,
    ) -> usize;
}

pub trait CallWithLeaf_2<Key, Value>: Sized {
    unsafe fn call(
        this: *const Self,
        leaf: *mut *mut LeafNode<Key, Value>,
        unshared: bool,
        unshare_fn: impl Fn(*mut *mut LeafNode<Key, Value>) + Copy,
    ) -> usize;
}

pub trait AppendOrCoalesceLeaf<Key, Value>: Sized {
    unsafe fn append_or_coalesce_leaf(
        this: *mut Self,
        out_leaves: *mut SmallVector<*mut LeafNode<Key, Value>, 64>,
        leaf: *mut LeafNode<Key, Value>,
    );
}

pub type KnaMapEraseIfClosureU32 =
    KnaMapEraseIfClosure<u32, AvailableExpression, 8, EraseClosure<u32, AvailableExpression>>;

pub type KnaMapEraseIfClosureI32_8 = KnaMapEraseIfClosure<i32, i32, 8, EraseClosure<i32, i32>>;

pub type KnaMapEraseIfClosureValueNodePair = KnaMapEraseIfClosure<
    pair<*mut ValueNode, *mut ValueNode>,
    *mut ValueNode,
    8,
    KnownNodeAspectsRemoveBackedgeNodesIfClosure_7,
>;

pub type KnaMapEraseIfClosurePropertyKeyDestructivelyMergeWithClosure = KnaMapEraseIfClosure<
    PropertyKey,
    KnaMap<*mut ValueNode, *mut ValueNode, 8, 9>,
    8,
    KnaMapDestructivelyMergeWithClosureValueNodeKnaMapMergeForLoopClosureMergeForLoopClosure,
>;

pub type KnaMapEraseIfClosureI32_4 = KnaMapEraseIfClosure<i32, i32, 4, EraseClosure<i32, i32, 4>>;

pub type KnaMapEraseIfClosurePropertyKeyKnownNodeAspectsClosure =
    KnaMapEraseIfClosure<PropertyKey, KnaMap<*mut ValueNode, *mut ValueNode, 8, 9>, 8, KnownNodeAspectsClosure_3>;

pub type KnaMapEraseIfClosurePropertyKeyRemoveBackedgeNodesIfClosure = KnaMapEraseIfClosure<
    PropertyKey,
    KnaMap<*mut ValueNode, *mut ValueNode, 8, 9>,
    8,
    KnownNodeAspectsRemoveBackedgeNodesIfClosure_4,
>;

pub type KnaMapEraseIfClosureValueNodeTuple =
    KnaMapEraseIfClosure<TupleValueNode, *mut ValueNode, 8, EraseClosure<TupleValueNode, *mut ValueNode>>;

pub trait CallWithValue<T, U>: Sized {
    unsafe fn call(this: *const Self, k: T, v: *mut U) -> bool;
}

pub trait CallWithObj: Sized {
    unsafe fn call(this: *const Self, obj: *mut ValueNode, val: *mut ValueNode) -> bool;
}

impl CallWithLeaf<4> for KnaMapEraseIfClosureI32_4 {
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        leaf: *mut *mut LeafNode_2<i32, i32, 4>,
        unshared: bool,
        unshare_fn: impl Fn(*mut *mut LeafNode_2<i32, i32, 4>) + Copy,
    ) -> usize {
        KnaMapEraseIfClosureI32_4::call_2(this, leaf, unshared, unshare_fn)
    }
}

#[cfg(feature = "unittests")]
impl CallWithLeaf<4> for KnaMapEraseIfClosure<i32, i32, 4, KnaMapDestructivelyMergeWithClosureI32RunRandomizedDifferentialAgainstStdMapClosureRunRandomizedDifferentialAgainstStdMapClosure> {
    #[inline(always)]
    unsafe fn call(this: *const Self, leaf: *mut *mut LeafNode_2<i32, i32, 4>, unshared: bool, unshare_fn: impl Fn(*mut *mut LeafNode_2<i32, i32, 4>) + Copy) -> usize { KnaMapEraseIfClosure::<i32, i32, 4, KnaMapDestructivelyMergeWithClosureI32RunRandomizedDifferentialAgainstStdMapClosureRunRandomizedDifferentialAgainstStdMapClosure>::call(this, leaf, unshared, unshare_fn) }
}

#[cfg(feature = "unittests")]
impl CallWithLeaf<4>
    for KnaMapEraseIfClosure<i32, i32, 4, KnaMapTestEraseAllInSharedLeafDoesNotAllocateNewLeafTestTestBodyClosure>
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        leaf: *mut *mut LeafNode_2<i32, i32, 4>,
        unshared: bool,
        unshare_fn: impl Fn(*mut *mut LeafNode_2<i32, i32, 4>) + Copy,
    ) -> usize {
        KnaMapEraseIfClosure::<i32, i32, 4, KnaMapTestEraseAllInSharedLeafDoesNotAllocateNewLeafTestTestBodyClosure>::call(this, leaf, unshared, unshare_fn)
    }
}

#[cfg(feature = "unittests")]
impl CallWithLeaf<4> for KnaMapEraseIfClosure<i32, i32, 4, KnaMapTestRunRandomizedDifferentialAgainstStdMapClosure4> {
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        leaf: *mut *mut LeafNode_2<i32, i32, 4>,
        unshared: bool,
        unshare_fn: impl Fn(*mut *mut LeafNode_2<i32, i32, 4>) + Copy,
    ) -> usize {
        KnaMapEraseIfClosure::<i32, i32, 4, KnaMapTestRunRandomizedDifferentialAgainstStdMapClosure4>::call_2(
            this, leaf, unshared, unshare_fn,
        )
    }
}

#[cfg(feature = "unittests")]
impl CallWithLeaf<4>
    for KnaMapEraseIfClosure<i32, i32, 4, KnaMapTestCopyOnWriteAndPoolFreelistReuseTestTestBodyClosure>
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        leaf: *mut *mut LeafNode_2<i32, i32, 4>,
        unshared: bool,
        unshare_fn: impl Fn(*mut *mut LeafNode_2<i32, i32, 4>) + Copy,
    ) -> usize {
        KnaMapEraseIfClosure::<i32, i32, 4, KnaMapTestCopyOnWriteAndPoolFreelistReuseTestTestBodyClosure>::call_2(
            this, leaf, unshared, unshare_fn,
        )
    }
}

impl CallWithLeaf<8> for KnaMapEraseIfClosureI32_8 {
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        leaf: *mut *mut LeafNode_2<i32, i32>,
        unshared: bool,
        unshare_fn: impl Fn(*mut *mut LeafNode_2<i32, i32>) + Copy,
    ) -> usize {
        KnaMapEraseIfClosureI32_8::call(this, leaf, unshared, unshare_fn)
    }
}

#[cfg(feature = "unittests")]
impl CallWithLeaf<8> for KnaMapEraseIfClosure<i32, i32, 8, KnaMapDestructivelyMergeWithClosureI32RunRandomizedDifferentialAgainstStdMapClosureRunRandomizedDifferentialAgainstStdMapClosure_2> {
    #[inline(always)]
    unsafe fn call(this: *const Self, leaf: *mut *mut LeafNode_2<i32, i32>, unshared: bool, unshare_fn: impl Fn(*mut *mut LeafNode_2<i32, i32>) + Copy) -> usize { KnaMapEraseIfClosure::<i32, i32, 8, KnaMapDestructivelyMergeWithClosureI32RunRandomizedDifferentialAgainstStdMapClosureRunRandomizedDifferentialAgainstStdMapClosure_2>::call(this, leaf, unshared, unshare_fn) }
}

#[cfg(feature = "unittests")]
impl CallWithLeaf<8> for KnaMapEraseIfClosure<i32, i32, 8, KnaMapTestRunRandomizedDifferentialAgainstStdMapClosure8> {
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        leaf: *mut *mut LeafNode_2<i32, i32>,
        unshared: bool,
        unshare_fn: impl Fn(*mut *mut LeafNode_2<i32, i32>) + Copy,
    ) -> usize {
        KnaMapEraseIfClosure::<i32, i32, 8, KnaMapTestRunRandomizedDifferentialAgainstStdMapClosure8>::call(
            this, leaf, unshared, unshare_fn,
        )
    }
}

impl CallWithLeaf_2<pair<*mut ValueNode, *mut ValueNode>, *mut ValueNode> for KnaMapEraseIfClosureValueNodePair {
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        leaf: *mut *mut LeafNode<pair<*mut ValueNode, *mut ValueNode>, *mut ValueNode>,
        unshared: bool,
        unshare_fn: impl Fn(*mut *mut LeafNode<pair<*mut ValueNode, *mut ValueNode>, *mut ValueNode>) + Copy,
    ) -> usize {
        KnaMapEraseIfClosureValueNodePair::call(this, leaf, unshared, unshare_fn)
    }
}

impl CallWithLeaf_2<TupleValueNode, *mut ValueNode> for KnaMapEraseIfClosureValueNodeTuple {
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        leaf: *mut *mut LeafNode<TupleValueNode, *mut ValueNode>,
        unshared: bool,
        unshare_fn: impl Fn(*mut *mut LeafNode<TupleValueNode, *mut ValueNode>) + Copy,
    ) -> usize {
        KnaMapEraseIfClosureValueNodeTuple::call(this, leaf, unshared, unshare_fn)
    }
}

impl CallWithLeaf_2<TupleValueNode, *mut ValueNode>
    for KnaMapEraseIfClosure<TupleValueNode, *mut ValueNode, 8, KnownNodeAspectsRemoveBackedgeNodesIfClosure_5>
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        leaf: *mut *mut LeafNode<TupleValueNode, *mut ValueNode>,
        unshared: bool,
        unshare_fn: impl Fn(*mut *mut LeafNode<TupleValueNode, *mut ValueNode>) + Copy,
    ) -> usize {
        KnaMapEraseIfClosure::<TupleValueNode, *mut ValueNode, 8, KnownNodeAspectsRemoveBackedgeNodesIfClosure_5>::call(
            this, leaf, unshared, unshare_fn,
        )
    }
}

impl CallWithLeaf_2<u32, AvailableExpression> for KnaMapEraseIfClosureU32 {
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        leaf: *mut *mut LeafNode<u32, AvailableExpression>,
        unshared: bool,
        unshare_fn: impl Fn(*mut *mut LeafNode<u32, AvailableExpression>) + Copy,
    ) -> usize {
        KnaMapEraseIfClosureU32::call(this, leaf, unshared, unshare_fn)
    }
}

impl CallWithLeaf_2<u32, AvailableExpression>
    for KnaMapEraseIfClosure<u32, AvailableExpression, 8, KnownNodeAspectsMergeForLoopClosure_11>
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        leaf: *mut *mut LeafNode<u32, AvailableExpression>,
        unshared: bool,
        unshare_fn: impl Fn(*mut *mut LeafNode<u32, AvailableExpression>) + Copy,
    ) -> usize {
        KnaMapEraseIfClosure::<u32, AvailableExpression, 8, KnownNodeAspectsMergeForLoopClosure_11>::call(
            this, leaf, unshared, unshare_fn,
        )
    }
}

impl CallWithLeaf_2<*mut ValueNode, *mut ValueNode>
    for KnaMapEraseIfClosure<
        *mut ValueNode,
        *mut ValueNode,
        8,
        KnaMapDestructivelyMergeWithClosureValueNodeMergeForLoopClosureRef,
    >
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        leaf: *mut *mut LeafNode<*mut ValueNode, *mut ValueNode>,
        unshared: bool,
        unshare_fn: impl Fn(*mut *mut LeafNode<*mut ValueNode, *mut ValueNode>) + Copy,
    ) -> usize {
        KnaMapEraseIfClosure::<
            *mut ValueNode,
            *mut ValueNode,
            8,
            KnaMapDestructivelyMergeWithClosureValueNodeMergeForLoopClosureRef,
        >::call(this, leaf, unshared, unshare_fn)
    }
}

impl CallWithLeaf_2<*mut ValueNode, *mut ValueNode>
    for KnaMapEraseIfClosure<*mut ValueNode, *mut ValueNode, 8, KnownNodeAspectsMergeForLoopClosure_8>
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        leaf: *mut *mut LeafNode<*mut ValueNode, *mut ValueNode>,
        unshared: bool,
        unshare_fn: impl Fn(*mut *mut LeafNode<*mut ValueNode, *mut ValueNode>) + Copy,
    ) -> usize {
        KnaMapEraseIfClosure::<*mut ValueNode, *mut ValueNode, 8, KnownNodeAspectsMergeForLoopClosure_8>::call(
            this, leaf, unshared, unshare_fn,
        )
    }
}

impl CallWithLeaf_2<*mut ValueNode, *mut ValueNode>
    for KnaMapEraseIfClosure<*mut ValueNode, *mut ValueNode, 8, KnownNodeAspectsRemoveBackedgeNodesIfClosure_2>
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        leaf: *mut *mut LeafNode<*mut ValueNode, *mut ValueNode>,
        unshared: bool,
        unshare_fn: impl Fn(*mut *mut LeafNode<*mut ValueNode, *mut ValueNode>) + Copy,
    ) -> usize {
        KnaMapEraseIfClosure::<*mut ValueNode, *mut ValueNode, 8, KnownNodeAspectsRemoveBackedgeNodesIfClosure_2>::call_2(this, leaf, unshared, unshare_fn)
    }
}

impl CallWithLeaf_2<*mut ValueNode, *mut ValueNode>
    for KnaMapEraseIfClosure<*mut ValueNode, *mut ValueNode, 8, KnownNodeAspectsClosure_2>
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        leaf: *mut *mut LeafNode<*mut ValueNode, *mut ValueNode>,
        unshared: bool,
        unshare_fn: impl Fn(*mut *mut LeafNode<*mut ValueNode, *mut ValueNode>) + Copy,
    ) -> usize {
        KnaMapEraseIfClosure::<*mut ValueNode, *mut ValueNode, 8, KnownNodeAspectsClosure_2>::call_2(
            this, leaf, unshared, unshare_fn,
        )
    }
}

impl CallWithLeaf_2<*mut ValueNode, *mut ValueNode>
    for KnaMapEraseIfClosure<
        *mut ValueNode,
        *mut ValueNode,
        8,
        KnownNodeAspectsClearUnstableNodeAspectsForElementsTransitionClosure_2,
    >
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        leaf: *mut *mut LeafNode<*mut ValueNode, *mut ValueNode>,
        unshared: bool,
        unshare_fn: impl Fn(*mut *mut LeafNode<*mut ValueNode, *mut ValueNode>) + Copy,
    ) -> usize {
        KnaMapEraseIfClosure::<
            *mut ValueNode,
            *mut ValueNode,
            8,
            KnownNodeAspectsClearUnstableNodeAspectsForElementsTransitionClosure_2,
        >::call_3(this, leaf, unshared, unshare_fn)
    }
}

pub trait CallWithLeaf_3<Value, const MAX_KEYS: usize>: Sized {
    unsafe fn call(
        this: *const Self,
        leaf: *mut *mut LeafNode_2<i32, Value, MAX_KEYS>,
        unshared: bool,
        unshare_fn: impl Fn(*mut *mut LeafNode_2<i32, Value, MAX_KEYS>) + Copy,
    ) -> usize;
}

pub trait CallWithLeaf_4<const MAX_KEYS: usize>: Sized {
    unsafe fn call(
        this: *const Self,
        leaf: *mut *mut LeafNode_2<i32, i32, MAX_KEYS>,
        unshared: bool,
        unshare_fn: impl Fn(*mut *mut LeafNode_2<i32, i32, MAX_KEYS>) + Copy,
    ) -> usize;
}

pub trait CallWithLeaf_5<Value>: Sized {
    unsafe fn call(
        this: *const Self,
        leaf: *mut *mut LeafNode<*mut ValueNode, Value>,
        unshared: bool,
        unshare_fn: impl Fn(*mut *mut LeafNode<*mut ValueNode, Value>) + Copy,
    ) -> usize;
}

pub trait CanSkipSharedRangeI32<Iter, T, const NEVER_KEEP_LHS_ONLY: bool, const IS_DEFAULT_MERGE: bool, MergeFunc>:
    Sized
{
    unsafe fn can_skip_shared_range(first: Iter, last: Iter, merge: T) -> bool;
}

pub trait CanSkipSharedRange<Iter, T, const NEVER_KEEP_LHS_ONLY: bool, const IS_DEFAULT_MERGE: bool, MergeFunc>:
    Sized
{
    unsafe fn can_skip_shared_range(first: Iter, last: Iter, merge: T) -> bool;
}

rt::forward!(KnaMapValueNode as DestructivelyMergeWith<DefaultMergeFunc, NeverKeepLhsOnly, DefaultMergeFunc, NeverKeepLhsOnly>: destructively_merge_with(this: *mut Self, rhs: *const Self, merge: *mut DefaultMergeFunc, keep_lhs_only: *mut NeverKeepLhsOnly) = Self::destructively_merge_with);

impl<MergeFunc: Copy> DestructivelyMergeWith<MergeFunc, NeverKeepLhsOnly, MergeFunc, NeverKeepLhsOnly>
    for KnaMap<TupleValueNode, *mut ValueNode, 8, 9>
where
    MergeFunc: CallWithKey,
{
    #[inline(always)]
    unsafe fn destructively_merge_with(
        this: *mut Self,
        rhs: *const Self,
        merge: *mut MergeFunc,
        keep_lhs_only: *mut NeverKeepLhsOnly,
    ) {
        KnaMap::<TupleValueNode, *mut ValueNode, 8, 9>::destructively_merge_with::<MergeFunc>(
            this,
            rhs,
            merge,
            keep_lhs_only,
        )
    }
}

rt::forward!(KnaMap<u32, AvailableExpression, 8, 9> as DestructivelyMergeWith<KnownNodeAspectsMergeClosure_2, NeverKeepLhsOnly, KnownNodeAspectsMergeClosure_2, NeverKeepLhsOnly>: destructively_merge_with(this: *mut Self, rhs: *const Self, merge: *mut KnownNodeAspectsMergeClosure_2, keep_lhs_only: *mut NeverKeepLhsOnly) = Self::destructively_merge_with);

impl<T: Copy> DestructivelyMergeWith<T, NeverKeepLhsOnly, *mut T, NeverKeepLhsOnly> for KnaMapPropertyKey
where
    T: CallI32<
            PropertyKey,
            *mut KnaMap<*mut ValueNode, *mut ValueNode, 8, 9>,
            *const KnaMap<*mut ValueNode, *mut ValueNode, 8, 9>,
        >,
{
    #[inline(always)]
    unsafe fn destructively_merge_with(
        this: *mut Self,
        rhs: *const Self,
        merge: *mut T,
        keep_lhs_only: *mut NeverKeepLhsOnly,
    ) {
        KnaMapPropertyKey::destructively_merge_with::<T>(this, rhs, merge, keep_lhs_only)
    }
}

rt::forward!(KnaMapPropertyKey as DestructivelyMergeWith<KnownNodeAspectsMergeForLoopClosure_2, KnownNodeAspectsMergeForLoopClosure_4, *mut KnownNodeAspectsMergeForLoopClosure_2, *mut KnownNodeAspectsMergeForLoopClosure_4>: destructively_merge_with(this: *mut Self, rhs: *const Self, merge: *mut KnownNodeAspectsMergeForLoopClosure_2, keep_lhs_only: *mut KnownNodeAspectsMergeForLoopClosure_4) = Self::destructively_merge_with_value_node);

impl<MergeFunc: Copy, Value: Copy> DestructivelyMergeWith<MergeFunc, NeverKeepLhsOnly, MergeFunc, NeverKeepLhsOnly>
    for KnaMap<*mut ValueNode, Value, 8, 9>
where
    SmallVector<*mut TreeNodeBase<*mut ValueNode, Value>, 64>: rt::Destroy,
    SmallVector<*mut LeafNode<*mut ValueNode, Value>, 64>: rt::Destroy,
    Self: Release<*mut ValueNode, Value, 8>
        + CanSkipSharedRange<
            KnaMapConstIterator<*mut ValueNode, Value, 8, LeafNode<*mut ValueNode, Value>, 9>,
            *mut MergeFunc,
            true,
            false,
            MergeFunc,
        > + CanSkipSharedRange<*mut pair<*mut ValueNode, Value>, *mut MergeFunc, true, false, MergeFunc>,
    KnaMapDestructivelyMergeWithClosure<
        *mut ValueNode,
        Value,
        8,
        MergeFunc,
        NeverKeepLhsOnly,
        LeafNode<*mut ValueNode, Value>,
        MergeFunc,
        NeverKeepLhsOnly,
        9,
    >: CallWithLeaf_5<Value> + CallWithLeaf_5<Value>,
{
    #[inline(always)]
    unsafe fn destructively_merge_with(
        this: *mut Self,
        rhs: *const Self,
        merge: *mut MergeFunc,
        keep_lhs_only: *mut NeverKeepLhsOnly,
    ) {
        KnaMap::<*mut ValueNode, Value, 8, 9>::destructively_merge_with::<MergeFunc>(this, rhs, merge, keep_lhs_only)
    }
}

rt::forward!(KnaMap<*mut ValueNode, *mut ValueNode, 8, 9> as DestructivelyMergeWith<KnownNodeAspectsMergeForLoopClosure_3, KnownNodeAspectsMergeForLoopClosure, *mut KnownNodeAspectsMergeForLoopClosure_3, *mut KnownNodeAspectsMergeForLoopClosure>: destructively_merge_with(this: *mut Self, rhs: *const Self, merge: *mut KnownNodeAspectsMergeForLoopClosure_3, keep_lhs_only: *mut KnownNodeAspectsMergeForLoopClosure) = Self::destructively_merge_with_merge_for_loop_closure);

#[cfg(feature = "unittests")]
pub type KnaMapDestructivelyMergeWithClosureI32RunRandomizedDifferentialAgainstStdMapClosureRunRandomizedDifferentialAgainstStdMapClosure_2 =
    KnaMapDestructivelyMergeWithClosure_3<
        i32,
        i32,
        8,
        KnaMapTestRunRandomizedDifferentialAgainstStdMapClosure8_4,
        KnaMapTestRunRandomizedDifferentialAgainstStdMapClosure8_5,
    >;

#[cfg(feature = "unittests")]
pub type KnaMapDestructivelyMergeWithClosureI32RunRandomizedDifferentialAgainstStdMapClosureRunRandomizedDifferentialAgainstStdMapClosure =
    KnaMapDestructivelyMergeWithClosure_3<
        i32,
        i32,
        4,
        KnaMapTestRunRandomizedDifferentialAgainstStdMapClosure4_4,
        KnaMapTestRunRandomizedDifferentialAgainstStdMapClosure4_5,
    >;

pub type KnaMapDestructivelyMergeWithClosureValueNodeMergeForLoopClosureRef = KnaMapDestructivelyMergeWithClosure_3<
    *mut ValueNode,
    *mut ValueNode,
    8,
    *mut KnownNodeAspectsMergeForLoopClosure_3,
    *mut KnownNodeAspectsMergeForLoopClosure,
    KnownNodeAspectsMergeForLoopClosure,
>;

pub type KnaMapDestructivelyMergeWithClosureValueNodeKnaMapMergeForLoopClosureMergeForLoopClosure =
    KnaMapDestructivelyMergeWithClosure_3<
        PropertyKey,
        KnaMap<*mut ValueNode, *mut ValueNode, 8, 9>,
        8,
        *mut KnownNodeAspectsMergeForLoopClosure_2,
        *mut KnownNodeAspectsMergeForLoopClosure_4,
        KnownNodeAspectsMergeForLoopClosure_4,
    >;

pub trait CallWithValueAndLhs<T, U>: Sized {
    unsafe fn call(this: *const Self, k: T, lhs: *mut U) -> bool;
}

impl<U: Copy, Value: Copy, Key: Copy, const MAX_KEYS: usize, MergeFunc: Copy, KeepLhsOnlyFunc: Copy, T: Copy>
    CallWithValue<U, Value>
    for KnaMapDestructivelyMergeWithClosure_3<Key, Value, MAX_KEYS, MergeFunc, KeepLhsOnlyFunc, T>
where
    T: CallWithValueAndLhs<U, Value>,
{
    #[inline(always)]
    unsafe fn call(this: *const Self, k: U, v: *mut Value) -> bool {
        KnaMapDestructivelyMergeWithClosure_3::<Key, Value, MAX_KEYS, MergeFunc, KeepLhsOnlyFunc, T>::call::<U>(
            this, k, v,
        )
    }
}

#[cfg(feature = "unittests")]
pub type KnaMapDestructivelyMergeWithClosureMockAvailableExpression = KnaMapDestructivelyMergeWithClosure_2<
    u32,
    MockAvailableExpression,
    4,
    KnaMapTestDestructivelyMergeWithNodeInfoAndAvailableExpressionFlavorsTestTestBodyClosure_4,
    NeverKeepLhsOnly,
>;

#[cfg(feature = "unittests")]
pub type KnaMapDestructivelyMergeWithClosureMockNodeInfo = KnaMapDestructivelyMergeWithClosure_2<
    i32,
    MockNodeInfo,
    4,
    KnaMapTestDestructivelyMergeWithNodeInfoAndAvailableExpressionFlavorsTestTestBodyClosure,
    NeverKeepLhsOnly,
>;

pub type KnaMapDestructivelyMergeWithClosureAvailableExpression = KnaMapDestructivelyMergeWithClosure_2<
    u32,
    AvailableExpression,
    8,
    KnownNodeAspectsMergeClosure_2,
    NeverKeepLhsOnly,
>;

#[cfg(feature = "unittests")]
pub type KnaMapDestructivelyMergeWithClosureMockNodeInfo_2 = KnaMapDestructivelyMergeWithClosure_2<
    i32,
    MockNodeInfo,
    4,
    KnaMapTestDestructivelyMergeWithNodeInfoAndAvailableExpressionFlavorsTestTestBodyClosure_2,
    NeverKeepLhsOnly,
>;

pub type KnaMapDestructivelyMergeWithClosureValueNodeMergeForLoopClosure = KnaMapDestructivelyMergeWithClosure_2<
    *mut ValueNode,
    *mut ValueNode,
    8,
    KnownNodeAspectsMergeForLoopClosure_7,
    NeverKeepLhsOnly,
>;

#[cfg(feature = "unittests")]
pub type KnaMapDestructivelyMergeWithClosureI32RunRandomizedDifferentialAgainstStdMapClosureNeverKeepLhsOnly_2 =
    KnaMapDestructivelyMergeWithClosure_2<
        i32,
        i32,
        8,
        KnaMapTestRunRandomizedDifferentialAgainstStdMapClosure8_3,
        NeverKeepLhsOnly,
    >;

#[cfg(feature = "unittests")]
pub type KnaMapDestructivelyMergeWithClosureI32RunRandomizedDifferentialAgainstStdMapClosureRunRandomizedDifferentialAgainstStdMapClosure_3 =
    KnaMapDestructivelyMergeWithClosure_2<
        i32,
        i32,
        4,
        KnaMapTestRunRandomizedDifferentialAgainstStdMapClosure4_4,
        KnaMapTestRunRandomizedDifferentialAgainstStdMapClosure4_5,
    >;

#[cfg(feature = "unittests")]
pub type KnaMapDestructivelyMergeWithClosureI32RunRandomizedDifferentialAgainstStdMapClosureNeverKeepLhsOnly =
    KnaMapDestructivelyMergeWithClosure_2<
        i32,
        i32,
        4,
        KnaMapTestRunRandomizedDifferentialAgainstStdMapClosure4_3,
        NeverKeepLhsOnly,
    >;

pub type KnaMapDestructivelyMergeWithClosureValueNodeKnaMapMergeForLoopClosureMergeForLoopClosure_2 =
    KnaMapDestructivelyMergeWithClosure_2<
        PropertyKey,
        KnaMap<*mut ValueNode, *mut ValueNode, 8, 9>,
        8,
        *mut KnownNodeAspectsMergeForLoopClosure_2,
        *mut KnownNodeAspectsMergeForLoopClosure_4,
        KnownNodeAspectsMergeForLoopClosure_2,
    >;

pub type KnaMapDestructivelyMergeWithClosureValueNodeMergeForLoopClosureTuple = KnaMapDestructivelyMergeWithClosure_2<
    TupleValueNode,
    *mut ValueNode,
    8,
    KnownNodeAspectsMergeForLoopClosure_10,
    NeverKeepLhsOnly,
>;

pub type KnaMapDestructivelyMergeWithClosureValueNodeKnaMapMergeClosure = KnaMapDestructivelyMergeWithClosure_2<
    PropertyKey,
    KnaMap<*mut ValueNode, *mut ValueNode, 8, 9>,
    8,
    *mut KnownNodeAspectsMergeClosure_3,
    NeverKeepLhsOnly,
    KnownNodeAspectsMergeClosure_3,
>;

pub type KnaMapDestructivelyMergeWithClosureValueNodeMergeForLoopClosureTuple_2 = KnaMapDestructivelyMergeWithClosure_2<
    TupleValueNode,
    *mut ValueNode,
    8,
    KnownNodeAspectsMergeForLoopClosure_9,
    NeverKeepLhsOnly,
>;

#[cfg(feature = "unittests")]
pub type KnaMapDestructivelyMergeWithClosureMockAvailableExpression_2 = KnaMapDestructivelyMergeWithClosure_2<
    u32,
    MockAvailableExpression,
    4,
    KnaMapTestDestructivelyMergeWithNodeInfoAndAvailableExpressionFlavorsTestTestBodyClosure_3,
    NeverKeepLhsOnly,
>;

#[cfg(feature = "unittests")]
pub type KnaMapDestructivelyMergeWithClosureI32RunRandomizedDifferentialAgainstStdMapClosureRunRandomizedDifferentialAgainstStdMapClosure_4 =
    KnaMapDestructivelyMergeWithClosure_2<
        i32,
        i32,
        8,
        KnaMapTestRunRandomizedDifferentialAgainstStdMapClosure8_4,
        KnaMapTestRunRandomizedDifferentialAgainstStdMapClosure8_5,
    >;

pub type KnaMapDestructivelyMergeWithClosureValueNodeMergeForLoopClosureRef_2 = KnaMapDestructivelyMergeWithClosure_2<
    *mut ValueNode,
    *mut ValueNode,
    8,
    *mut KnownNodeAspectsMergeForLoopClosure_3,
    *mut KnownNodeAspectsMergeForLoopClosure,
    KnownNodeAspectsMergeForLoopClosure_3,
>;

pub type KnaMapDestructivelyMergeWithClosureValueNodeDefaultMergeFunc =
    KnaMapDestructivelyMergeWithClosure_2<*mut ValueNode, *mut ValueNode, 8, DefaultMergeFunc, NeverKeepLhsOnly>;

pub type KnaMapDestructivelyMergeWithClosureI32DefaultMergeFunc =
    KnaMapDestructivelyMergeWithClosure_2<i32, i32, 4, DefaultMergeFunc, NeverKeepLhsOnly>;

pub type KnaMapDestructivelyMergeWithClosureValueNodeDefaultMergeFuncTuple =
    KnaMapDestructivelyMergeWithClosure_2<TupleValueNode, *mut ValueNode, 8, DefaultMergeFunc, NeverKeepLhsOnly>;

pub type KnaMapDestructivelyMergeWithClosureValueNodeDefaultMergeFuncPair = KnaMapDestructivelyMergeWithClosure_2<
    pair<*mut ValueNode, *mut ValueNode>,
    *mut ValueNode,
    8,
    DefaultMergeFunc,
    NeverKeepLhsOnly,
>;

pub type KnaMapDestructivelyMergeWithClosureValueNodeKnaMapMergeForLoopClosureNeverKeepLhsOnly =
    KnaMapDestructivelyMergeWithClosure_2<
        PropertyKey,
        KnaMap<*mut ValueNode, *mut ValueNode, 8, 9>,
        8,
        *mut KnownNodeAspectsMergeForLoopClosure_6,
        NeverKeepLhsOnly,
        KnownNodeAspectsMergeForLoopClosure_6,
    >;

pub type KnaMapDestructivelyMergeWithClosureNodeInfo =
    KnaMapDestructivelyMergeWithClosure_2<*mut ValueNode, NodeInfo, 8, KnownNodeAspectsMergeClosure, NeverKeepLhsOnly>;

#[cfg(feature = "unittests")]
pub type KnaMapDestructivelyMergeWithClosureI32KnaMap = KnaMapDestructivelyMergeWithClosure_2<
    i32,
    KnaMap_2<i32, i32, 4, 5>,
    4,
    KnaMapTestFindConstVsMutableAndSharedInnerMapDestructiveMergeTestTestBodyClosure,
    NeverKeepLhsOnly,
>;

pub trait CallI32<T, U, V>: Sized {
    unsafe fn call(this: *const Self, p1: T, lhs: U, rhs: V) -> bool;
}

pub trait CallWithKey: Sized {
    unsafe fn call(this: *const Self, key: TupleValueNode, l: *mut ValueNode, r: *mut ValueNode) -> bool;
}

#[cfg(feature = "unittests")]
pub type KnaMapDestructivelyMergeWithClosureI32KnaMap_2 = KnaMapDestructivelyMergeWithClosure<
    i32,
    KnaMap_2<i32, i32, 4, 5>,
    4,
    KnaMapTestFindConstVsMutableAndSharedInnerMapDestructiveMergeTestTestBodyClosure,
    NeverKeepLhsOnly,
    LeafNodeI32,
    KnaMapTestFindConstVsMutableAndSharedInnerMapDestructiveMergeTestTestBodyClosure,
    NeverKeepLhsOnly,
    5,
>;

pub type KnaMapDestructivelyMergeWithClosureAvailableExpression_2 = KnaMapDestructivelyMergeWithClosure<
    u32,
    AvailableExpression,
    8,
    KnownNodeAspectsMergeClosure_2,
    NeverKeepLhsOnly,
    LeafNode<u32, AvailableExpression>,
    KnownNodeAspectsMergeClosure_2,
    NeverKeepLhsOnly,
    9,
>;

#[cfg(feature = "unittests")]
pub type KnaMapDestructivelyMergeWithClosureMockAvailableExpression_4 = KnaMapDestructivelyMergeWithClosure<
    u32,
    MockAvailableExpression,
    4,
    KnaMapTestDestructivelyMergeWithNodeInfoAndAvailableExpressionFlavorsTestTestBodyClosure_4,
    NeverKeepLhsOnly,
    LeafNode_2<u32, MockAvailableExpression, 4>,
    KnaMapTestDestructivelyMergeWithNodeInfoAndAvailableExpressionFlavorsTestTestBodyClosure_4,
    NeverKeepLhsOnly,
    5,
>;

#[cfg(feature = "unittests")]
pub type KnaMapDestructivelyMergeWithClosureMockAvailableExpression_3 = KnaMapDestructivelyMergeWithClosure<
    u32,
    MockAvailableExpression,
    4,
    KnaMapTestDestructivelyMergeWithNodeInfoAndAvailableExpressionFlavorsTestTestBodyClosure_3,
    NeverKeepLhsOnly,
    LeafNode_2<u32, MockAvailableExpression, 4>,
    KnaMapTestDestructivelyMergeWithNodeInfoAndAvailableExpressionFlavorsTestTestBodyClosure_3,
    NeverKeepLhsOnly,
    5,
>;

#[cfg(feature = "unittests")]
pub type KnaMapDestructivelyMergeWithClosureI32RunRandomizedDifferentialAgainstStdMapClosureRunRandomizedDifferentialAgainstStdMapClosure_5 =
    KnaMapDestructivelyMergeWithClosure<
        i32,
        i32,
        8,
        KnaMapTestRunRandomizedDifferentialAgainstStdMapClosure8_4,
        KnaMapTestRunRandomizedDifferentialAgainstStdMapClosure8_5,
        LeafNode_2<i32, i32>,
        KnaMapTestRunRandomizedDifferentialAgainstStdMapClosure8_4,
        KnaMapTestRunRandomizedDifferentialAgainstStdMapClosure8_5,
        9,
    >;

#[cfg(feature = "unittests")]
pub type KnaMapDestructivelyMergeWithClosureI32RunRandomizedDifferentialAgainstStdMapClosureNeverKeepLhsOnly_3 =
    KnaMapDestructivelyMergeWithClosure<
        i32,
        i32,
        8,
        KnaMapTestRunRandomizedDifferentialAgainstStdMapClosure8_3,
        NeverKeepLhsOnly,
        LeafNode_2<i32, i32>,
        KnaMapTestRunRandomizedDifferentialAgainstStdMapClosure8_3,
        NeverKeepLhsOnly,
        9,
    >;

pub type KnaMapDestructivelyMergeWithClosureValueNodeDefaultMergeFuncPair_2 = KnaMapDestructivelyMergeWithClosure<
    pair<*mut ValueNode, *mut ValueNode>,
    *mut ValueNode,
    8,
    DefaultMergeFunc,
    NeverKeepLhsOnly,
    LeafNode<pair<*mut ValueNode, *mut ValueNode>, *mut ValueNode>,
    DefaultMergeFunc,
    NeverKeepLhsOnly,
    9,
>;

#[cfg(feature = "unittests")]
pub type KnaMapDestructivelyMergeWithClosureI32RunRandomizedDifferentialAgainstStdMapClosureRunRandomizedDifferentialAgainstStdMapClosure_6 =
    KnaMapDestructivelyMergeWithClosure<
        i32,
        i32,
        4,
        KnaMapTestRunRandomizedDifferentialAgainstStdMapClosure4_4,
        KnaMapTestRunRandomizedDifferentialAgainstStdMapClosure4_5,
        LeafNode_2<i32, i32, 4>,
        KnaMapTestRunRandomizedDifferentialAgainstStdMapClosure4_4,
        KnaMapTestRunRandomizedDifferentialAgainstStdMapClosure4_5,
        5,
    >;

#[cfg(feature = "unittests")]
pub type KnaMapDestructivelyMergeWithClosureI32RunRandomizedDifferentialAgainstStdMapClosureNeverKeepLhsOnly_4 =
    KnaMapDestructivelyMergeWithClosure<
        i32,
        i32,
        4,
        KnaMapTestRunRandomizedDifferentialAgainstStdMapClosure4_3,
        NeverKeepLhsOnly,
        LeafNode_2<i32, i32, 4>,
        KnaMapTestRunRandomizedDifferentialAgainstStdMapClosure4_3,
        NeverKeepLhsOnly,
        5,
    >;

pub type KnaMapDestructivelyMergeWithClosureI32DefaultMergeFunc_2 = KnaMapDestructivelyMergeWithClosure<
    i32,
    i32,
    4,
    DefaultMergeFunc,
    NeverKeepLhsOnly,
    LeafNode_2<i32, i32, 4>,
    DefaultMergeFunc,
    NeverKeepLhsOnly,
    5,
>;

pub type KnaMapDestructivelyMergeWithClosureValueNodeDefaultMergeFunc_2 = KnaMapDestructivelyMergeWithClosure<
    *mut ValueNode,
    *mut ValueNode,
    8,
    DefaultMergeFunc,
    NeverKeepLhsOnly,
    LeafNode<*mut ValueNode, *mut ValueNode>,
    DefaultMergeFunc,
    NeverKeepLhsOnly,
    9,
>;

pub type KnaMapDestructivelyMergeWithClosureValueNodeMergeForLoopClosureRef_3 = KnaMapDestructivelyMergeWithClosure<
    *mut ValueNode,
    *mut ValueNode,
    8,
    *mut KnownNodeAspectsMergeForLoopClosure_3,
    *mut KnownNodeAspectsMergeForLoopClosure,
    LeafNode<*mut ValueNode, *mut ValueNode>,
    KnownNodeAspectsMergeForLoopClosure_3,
    KnownNodeAspectsMergeForLoopClosure,
    9,
>;

pub type KnaMapDestructivelyMergeWithClosureValueNodeMergeForLoopClosure_2 = KnaMapDestructivelyMergeWithClosure<
    *mut ValueNode,
    *mut ValueNode,
    8,
    KnownNodeAspectsMergeForLoopClosure_7,
    NeverKeepLhsOnly,
    LeafNode<*mut ValueNode, *mut ValueNode>,
    KnownNodeAspectsMergeForLoopClosure_7,
    NeverKeepLhsOnly,
    9,
>;

pub type KnaMapDestructivelyMergeWithClosureValueNodeKnaMapMergeForLoopClosureNeverKeepLhsOnly_2 =
    KnaMapDestructivelyMergeWithClosure<
        PropertyKey,
        KnaMap<*mut ValueNode, *mut ValueNode, 8, 9>,
        8,
        *mut KnownNodeAspectsMergeForLoopClosure_6,
        NeverKeepLhsOnly,
        LeafNodePropertyKey,
        KnownNodeAspectsMergeForLoopClosure_6,
        NeverKeepLhsOnly,
        9,
    >;

pub type KnaMapDestructivelyMergeWithClosureValueNodeKnaMapMergeForLoopClosureMergeForLoopClosure_3 =
    KnaMapDestructivelyMergeWithClosure<
        PropertyKey,
        KnaMap<*mut ValueNode, *mut ValueNode, 8, 9>,
        8,
        *mut KnownNodeAspectsMergeForLoopClosure_2,
        *mut KnownNodeAspectsMergeForLoopClosure_4,
        LeafNodePropertyKey,
        KnownNodeAspectsMergeForLoopClosure_2,
        KnownNodeAspectsMergeForLoopClosure_4,
        9,
    >;

pub type KnaMapDestructivelyMergeWithClosureValueNodeKnaMapMergeClosure_2 = KnaMapDestructivelyMergeWithClosure<
    PropertyKey,
    KnaMap<*mut ValueNode, *mut ValueNode, 8, 9>,
    8,
    *mut KnownNodeAspectsMergeClosure_3,
    NeverKeepLhsOnly,
    LeafNodePropertyKey,
    KnownNodeAspectsMergeClosure_3,
    NeverKeepLhsOnly,
    9,
>;

pub type KnaMapDestructivelyMergeWithClosureNodeInfo_2 = KnaMapDestructivelyMergeWithClosure<
    *mut ValueNode,
    NodeInfo,
    8,
    KnownNodeAspectsMergeClosure,
    NeverKeepLhsOnly,
    LeafNode<*mut ValueNode, NodeInfo>,
    KnownNodeAspectsMergeClosure,
    NeverKeepLhsOnly,
    9,
>;

pub type KnaMapDestructivelyMergeWithClosureValueNodeMergeForLoopClosureTuple_4 = KnaMapDestructivelyMergeWithClosure<
    TupleValueNode,
    *mut ValueNode,
    8,
    KnownNodeAspectsMergeForLoopClosure_10,
    NeverKeepLhsOnly,
    LeafNode<TupleValueNode, *mut ValueNode>,
    KnownNodeAspectsMergeForLoopClosure_10,
    NeverKeepLhsOnly,
    9,
>;

pub type KnaMapDestructivelyMergeWithClosureValueNodeDefaultMergeFuncTuple_2 = KnaMapDestructivelyMergeWithClosure<
    TupleValueNode,
    *mut ValueNode,
    8,
    DefaultMergeFunc,
    NeverKeepLhsOnly,
    LeafNode<TupleValueNode, *mut ValueNode>,
    DefaultMergeFunc,
    NeverKeepLhsOnly,
    9,
>;

pub type KnaMapDestructivelyMergeWithClosureValueNodeMergeForLoopClosureTuple_3 = KnaMapDestructivelyMergeWithClosure<
    TupleValueNode,
    *mut ValueNode,
    8,
    KnownNodeAspectsMergeForLoopClosure_9,
    NeverKeepLhsOnly,
    LeafNode<TupleValueNode, *mut ValueNode>,
    KnownNodeAspectsMergeForLoopClosure_9,
    NeverKeepLhsOnly,
    9,
>;

#[cfg(feature = "unittests")]
pub type KnaMapDestructivelyMergeWithClosureMockNodeInfo_3 = KnaMapDestructivelyMergeWithClosure<
    i32,
    MockNodeInfo,
    4,
    KnaMapTestDestructivelyMergeWithNodeInfoAndAvailableExpressionFlavorsTestTestBodyClosure,
    NeverKeepLhsOnly,
    LeafNode_2<i32, MockNodeInfo, 4>,
    KnaMapTestDestructivelyMergeWithNodeInfoAndAvailableExpressionFlavorsTestTestBodyClosure,
    NeverKeepLhsOnly,
    5,
>;

#[cfg(feature = "unittests")]
pub type KnaMapDestructivelyMergeWithClosureMockNodeInfo_4 = KnaMapDestructivelyMergeWithClosure<
    i32,
    MockNodeInfo,
    4,
    KnaMapTestDestructivelyMergeWithNodeInfoAndAvailableExpressionFlavorsTestTestBodyClosure_2,
    NeverKeepLhsOnly,
    LeafNode_2<i32, MockNodeInfo, 4>,
    KnaMapTestDestructivelyMergeWithNodeInfoAndAvailableExpressionFlavorsTestTestBodyClosure_2,
    NeverKeepLhsOnly,
    5,
>;

#[cfg(feature = "unittests")]
impl CallWithLeaf_3<i32, 4>
    for KnaMapDestructivelyMergeWithClosureI32RunRandomizedDifferentialAgainstStdMapClosureNeverKeepLhsOnly_4
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        leaf: *mut *mut LeafNode_2<i32, i32, 4>,
        unshared: bool,
        unshare_fn: impl Fn(*mut *mut LeafNode_2<i32, i32, 4>) + Copy,
    ) -> usize {
        KnaMapDestructivelyMergeWithClosureI32RunRandomizedDifferentialAgainstStdMapClosureNeverKeepLhsOnly_4::call(
            this, leaf, unshared, unshare_fn,
        )
    }
}

#[cfg(feature = "unittests")]
impl CallWithLeaf_4<4> for KnaMapDestructivelyMergeWithClosureI32RunRandomizedDifferentialAgainstStdMapClosureRunRandomizedDifferentialAgainstStdMapClosure_6 {
    #[inline(always)]
    unsafe fn call(this: *const Self, leaf: *mut *mut LeafNode_2<i32, i32, 4>, unshared: bool, unshare_fn: impl Fn(*mut *mut LeafNode_2<i32, i32, 4>) + Copy) -> usize { KnaMapDestructivelyMergeWithClosureI32RunRandomizedDifferentialAgainstStdMapClosureRunRandomizedDifferentialAgainstStdMapClosure_6::call(this, leaf, unshared, unshare_fn) }
}

#[cfg(feature = "unittests")]
impl CallWithLeaf_3<i32, 8>
    for KnaMapDestructivelyMergeWithClosureI32RunRandomizedDifferentialAgainstStdMapClosureNeverKeepLhsOnly_3
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        leaf: *mut *mut LeafNode_2<i32, i32>,
        unshared: bool,
        unshare_fn: impl Fn(*mut *mut LeafNode_2<i32, i32>) + Copy,
    ) -> usize {
        KnaMapDestructivelyMergeWithClosureI32RunRandomizedDifferentialAgainstStdMapClosureNeverKeepLhsOnly_3::call(
            this, leaf, unshared, unshare_fn,
        )
    }
}

#[cfg(feature = "unittests")]
impl CallWithLeaf_4<8> for KnaMapDestructivelyMergeWithClosureI32RunRandomizedDifferentialAgainstStdMapClosureRunRandomizedDifferentialAgainstStdMapClosure_5 {
    #[inline(always)]
    unsafe fn call(this: *const Self, leaf: *mut *mut LeafNode_2<i32, i32>, unshared: bool, unshare_fn: impl Fn(*mut *mut LeafNode_2<i32, i32>) + Copy) -> usize { KnaMapDestructivelyMergeWithClosureI32RunRandomizedDifferentialAgainstStdMapClosureRunRandomizedDifferentialAgainstStdMapClosure_5::call(this, leaf, unshared, unshare_fn) }
}

#[cfg(feature = "unittests")]
impl CallWithLeaf_3<MockNodeInfo, 4> for KnaMapDestructivelyMergeWithClosureMockNodeInfo_3 {
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        leaf: *mut *mut LeafNode_2<i32, MockNodeInfo, 4>,
        unshared: bool,
        unshare_fn: impl Fn(*mut *mut LeafNode_2<i32, MockNodeInfo, 4>) + Copy,
    ) -> usize {
        KnaMapDestructivelyMergeWithClosureMockNodeInfo_3::call(this, leaf, unshared, unshare_fn)
    }
}

#[cfg(feature = "unittests")]
impl CallWithLeaf_3<MockNodeInfo, 4> for KnaMapDestructivelyMergeWithClosureMockNodeInfo_4 {
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        leaf: *mut *mut LeafNode_2<i32, MockNodeInfo, 4>,
        unshared: bool,
        unshare_fn: impl Fn(*mut *mut LeafNode_2<i32, MockNodeInfo, 4>) + Copy,
    ) -> usize {
        KnaMapDestructivelyMergeWithClosureMockNodeInfo_4::call(this, leaf, unshared, unshare_fn)
    }
}

impl CallWithLeaf_5<NodeInfo> for KnaMapDestructivelyMergeWithClosureNodeInfo_2 {
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        leaf: *mut *mut LeafNode<*mut ValueNode, NodeInfo>,
        unshared: bool,
        unshare_fn: impl Fn(*mut *mut LeafNode<*mut ValueNode, NodeInfo>) + Copy,
    ) -> usize {
        KnaMapDestructivelyMergeWithClosureNodeInfo_2::call(this, leaf, unshared, unshare_fn)
    }
}

impl CallWithLeaf_5<*mut ValueNode> for KnaMapDestructivelyMergeWithClosureValueNodeMergeForLoopClosure_2 {
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        leaf: *mut *mut LeafNode<*mut ValueNode, *mut ValueNode>,
        unshared: bool,
        unshare_fn: impl Fn(*mut *mut LeafNode<*mut ValueNode, *mut ValueNode>) + Copy,
    ) -> usize {
        KnaMapDestructivelyMergeWithClosureValueNodeMergeForLoopClosure_2::call(this, leaf, unshared, unshare_fn)
    }
}

rt::forward!(KnaMap<TupleValueNode, *mut ValueNode, 8, 9> as Includes<*mut ValueNode, MaybeNullAspectIncludesClosure>: includes(this: *const Self, bs: *const Self, compare: Option<unsafe fn(*mut ValueNode, *mut ValueNode) -> bool>, is_empty: MaybeNullAspectIncludesClosure) -> bool = Self::includes);
rt::forward!(KnaMap<*mut ValueNode, NodeInfo, 8, 9> as Includes<*const NodeInfo, Option<unsafe fn(*const NodeInfo) -> bool>>: includes(this: *const Self, bs: *const Self, compare: Option<unsafe fn(*const NodeInfo, *const NodeInfo) -> bool>, is_empty: Option<unsafe fn(*const NodeInfo) -> bool>) -> bool = Self::includes);

pub type TreeNodeBaseI32 = TreeNodeBase<i32, KnaMap_2<i32, i32, 4, 5>, 4>;

pub type TreeNodeBasePropertyKey = TreeNodeBase<PropertyKey, KnaMap<*mut ValueNode, *mut ValueNode, 8, 9>>;

pub type LeafNodeI32 = LeafNode<i32, KnaMap_2<i32, i32, 4, 5>, 4>;

pub type LeafNodePropertyKey = LeafNode<PropertyKey, KnaMap<*mut ValueNode, *mut ValueNode, 8, 9>>;

impl<Key: Copy, Value: Copy, const MAX_KEYS: usize> Entries<Key, Value> for LeafNode_2<Key, Value, MAX_KEYS> {
    #[inline(always)]
    unsafe fn entries(this: *const Self) -> *const pair<Key, Value> {
        LeafNode_2::<Key, Value, MAX_KEYS>::entries(this)
    }
}

impl<Key: Copy, Value: Copy, const MAX_KEYS: usize> Entries<Key, Value> for LeafNode<Key, Value, MAX_KEYS> {
    #[inline(always)]
    unsafe fn entries(this: *const Self) -> *const pair<Key, Value> { LeafNode::<Key, Value, MAX_KEYS>::entries(this) }
}

pub type InternalNodeI32 = InternalNode<i32, KnaMap_2<i32, i32, 4, 5>, 4, 5>;

pub type InternalNodeValueNode = InternalNode<pair<*mut ValueNode, *mut ValueNode>, *mut ValueNode, 8, 9>;

pub type InternalNodePropertyKey = InternalNode<PropertyKey, KnaMap<*mut ValueNode, *mut ValueNode, 8, 9>, 8, 9>;

pub type PathEntryI32 = PathEntry<i32, KnaMap_2<i32, i32, 4, 5>, 4, 5>;

pub type PathEntryValueNode = PathEntry<pair<*mut ValueNode, *mut ValueNode>, *mut ValueNode, 8, 9>;

pub type PathEntryPropertyKey = PathEntry<PropertyKey, KnaMap<*mut ValueNode, *mut ValueNode, 8, 9>, 8, 9>;

impl<Key: Copy, Value: Copy, const MAX_KEYS: usize, const N: usize> IsSharedWith for KnaMap_2<Key, Value, MAX_KEYS, N> {
    #[inline(always)]
    unsafe fn is_shared_with(this: *const Self, other: *const Self) -> bool {
        KnaMap_2::<Key, Value, MAX_KEYS, N>::is_shared_with(this, other)
    }
}

impl<Key: Copy, Value: Copy, const MAX_KEYS: usize, const N: usize> IsSharedWith for KnaMap<Key, Value, MAX_KEYS, N> {
    #[inline(always)]
    unsafe fn is_shared_with(this: *const Self, other: *const Self) -> bool {
        KnaMap::<Key, Value, MAX_KEYS, N>::is_shared_with(this, other)
    }
}

pub trait Empty: Sized {
    unsafe fn empty(this: *const Self) -> bool;
}

impl<Iter: Copy, T: Copy, const N: bool, const IS_DEFAULT_MERGE: bool, U: Copy, const MAX_KEYS: usize, const N_2: usize>
    CanSkipSharedRangeI32<Iter, T, N, IS_DEFAULT_MERGE, U> for KnaMap_2<i32, i32, MAX_KEYS, N_2>
{
    #[inline(always)]
    unsafe fn can_skip_shared_range(first: Iter, last: Iter, merge: T) -> bool {
        KnaMap_2::<i32, i32, MAX_KEYS, N_2>::can_skip_shared_range::<IS_DEFAULT_MERGE, Iter, T>(first, last, merge)
    }
}

#[cfg(feature = "unittests")]
rt::forward!(KnaMap_2<i32, MockNodeInfo, 4, 5> as CanSkipSharedRangeI32<*mut pair<i32, MockNodeInfo>, *mut KnaMapTestDestructivelyMergeWithNodeInfoAndAvailableExpressionFlavorsTestTestBodyClosure, true, false, KnaMapTestDestructivelyMergeWithNodeInfoAndAvailableExpressionFlavorsTestTestBodyClosure>: can_skip_shared_range(first: *mut pair<i32, MockNodeInfo>, last: *mut pair<i32, MockNodeInfo>, merge: *mut KnaMapTestDestructivelyMergeWithNodeInfoAndAvailableExpressionFlavorsTestTestBodyClosure) -> bool = Self::can_skip_shared_range);
#[cfg(feature = "unittests")]
rt::forward!(KnaMap_2<i32, MockNodeInfo, 4, 5> as CanSkipSharedRangeI32<*mut pair<i32, MockNodeInfo>, *mut KnaMapTestDestructivelyMergeWithNodeInfoAndAvailableExpressionFlavorsTestTestBodyClosure_2, true, false, KnaMapTestDestructivelyMergeWithNodeInfoAndAvailableExpressionFlavorsTestTestBodyClosure_2>: can_skip_shared_range(first: *mut pair<i32, MockNodeInfo>, last: *mut pair<i32, MockNodeInfo>, merge: *mut KnaMapTestDestructivelyMergeWithNodeInfoAndAvailableExpressionFlavorsTestTestBodyClosure_2) -> bool = Self::can_skip_shared_range_i32);
#[cfg(feature = "unittests")]
rt::forward!(KnaMap_2<i32, MockNodeInfo, 4, 5> as CanSkipSharedRangeI32<KnaMapConstIteratorMockNodeInfo, *mut KnaMapTestDestructivelyMergeWithNodeInfoAndAvailableExpressionFlavorsTestTestBodyClosure, true, false, KnaMapTestDestructivelyMergeWithNodeInfoAndAvailableExpressionFlavorsTestTestBodyClosure>: can_skip_shared_range(first: KnaMapConstIteratorMockNodeInfo, last: KnaMapConstIteratorMockNodeInfo, merge: *mut KnaMapTestDestructivelyMergeWithNodeInfoAndAvailableExpressionFlavorsTestTestBodyClosure) -> bool = Self::can_skip_shared_range_const_iterator_i32);
#[cfg(feature = "unittests")]
rt::forward!(KnaMap_2<i32, MockNodeInfo, 4, 5> as CanSkipSharedRangeI32<KnaMapConstIteratorMockNodeInfo, *mut KnaMapTestDestructivelyMergeWithNodeInfoAndAvailableExpressionFlavorsTestTestBodyClosure_2, true, false, KnaMapTestDestructivelyMergeWithNodeInfoAndAvailableExpressionFlavorsTestTestBodyClosure_2>: can_skip_shared_range(first: KnaMapConstIteratorMockNodeInfo, last: KnaMapConstIteratorMockNodeInfo, merge: *mut KnaMapTestDestructivelyMergeWithNodeInfoAndAvailableExpressionFlavorsTestTestBodyClosure_2) -> bool = Self::can_skip_shared_range_const_iterator_i32_2);

impl<T: Copy, U: Copy, const N: bool, const M: bool, V: Copy, W: Copy> CanSkipSharedRange<T, U, N, M, V>
    for KnaMap<W, *mut ValueNode, 8, 9>
{
    #[inline(always)]
    unsafe fn can_skip_shared_range(first: T, last: T, merge: U) -> bool {
        KnaMap::<W, *mut ValueNode, 8, 9>::can_skip_shared_range::<N, T, U>(first, last, merge)
    }
}

impl<T: Copy>
    CanSkipSharedRange<
        T,
        *mut KnownNodeAspectsMergeForLoopClosure_2,
        false,
        false,
        KnownNodeAspectsMergeForLoopClosure_2,
    > for KnaMapPropertyKey
{
    #[inline(always)]
    unsafe fn can_skip_shared_range(first: T, last: T, merge: *mut KnownNodeAspectsMergeForLoopClosure_2) -> bool {
        KnaMapPropertyKey::can_skip_shared_range::<false, T, *mut KnownNodeAspectsMergeForLoopClosure_2>(
            first, last, merge,
        )
    }
}

rt::forward!(KnaMap<*mut ValueNode, NodeInfo, 8, 9> as CanSkipSharedRange<*mut pair<*mut ValueNode, NodeInfo>, *mut KnownNodeAspectsMergeClosure, true, false, KnownNodeAspectsMergeClosure>: can_skip_shared_range(first: *mut pair<*mut ValueNode, NodeInfo>, last: *mut pair<*mut ValueNode, NodeInfo>, merge: *mut KnownNodeAspectsMergeClosure) -> bool = Self::can_skip_shared_range_value_node);
rt::forward!(KnaMap<*mut ValueNode, NodeInfo, 8, 9> as CanSkipSharedRange<KnaMapConstIteratorNodeInfo, *mut KnownNodeAspectsMergeClosure, true, false, KnownNodeAspectsMergeClosure>: can_skip_shared_range(first: KnaMapConstIteratorNodeInfo, last: KnaMapConstIteratorNodeInfo, merge: *mut KnownNodeAspectsMergeClosure) -> bool = Self::can_skip_shared_range_const_iterator_value_node);

pub trait IsSharedWith: Sized {
    unsafe fn is_shared_with(this: *const Self, other: *const Self) -> bool;
}

pub trait Eq: Sized {
    unsafe fn eq(this: Self, other: Self) -> bool;
}

rt::forward!(KnaMapI32 as Release<i32, KnaMap_2<i32, i32, 4, 5>, 4>: release(this: *mut Self, node: *mut TreeNodeBaseI32) = Self::release_2);
rt::forward!(KnaMapPropertyKey as Release<PropertyKey, KnaMap<*mut ValueNode, *mut ValueNode, 8, 9>, 8>: release(this: *mut Self, node: *mut TreeNodeBasePropertyKey) = Self::release_2);

impl<T: Copy> Release<T, *mut ValueNode, 8> for KnaMap<T, *mut ValueNode, 8, 9> {
    #[inline(always)]
    unsafe fn release(this: *mut Self, node: *mut TreeNodeBase<T, *mut ValueNode>) {
        KnaMap::<T, *mut ValueNode, 8, 9>::release(this, node)
    }
}

rt::forward!(KnaMap<u32, AvailableExpression, 8, 9> as Release<u32, AvailableExpression, 8>: release(this: *mut Self, node: *mut TreeNodeBase<u32, AvailableExpression>) = Self::release);
rt::forward!(KnaMap<*mut ValueNode, NodeInfo, 8, 9> as Release<*mut ValueNode, NodeInfo, 8>: release(this: *mut Self, node: *mut TreeNodeBase<*mut ValueNode, NodeInfo>) = Self::release);
rt::forward!(KnaMapI32 as UnshareLeaf<i32, KnaMap_2<i32, i32, 4, 5>, 4>: unshare_leaf(this: *mut Self, old_leaf: *mut LeafNodeI32) -> *mut LeafNodeI32 = Self::unshare_leaf_2);
rt::forward!(KnaMapPropertyKey as UnshareLeaf<PropertyKey, KnaMap<*mut ValueNode, *mut ValueNode, 8, 9>, 8>: unshare_leaf(this: *mut Self, old_leaf: *mut LeafNodePropertyKey) -> *mut LeafNodePropertyKey = Self::unshare_leaf_2);

impl<T: Copy> UnshareLeaf<T, *mut ValueNode, 8> for KnaMap<T, *mut ValueNode, 8, 9> {
    #[inline(always)]
    unsafe fn unshare_leaf(
        this: *mut Self,
        old_leaf: *mut LeafNode<T, *mut ValueNode>,
    ) -> *mut LeafNode<T, *mut ValueNode> {
        KnaMap::<T, *mut ValueNode, 8, 9>::unshare_leaf(this, old_leaf)
    }
}

rt::forward!(KnaMap<u32, AvailableExpression, 8, 9> as UnshareLeaf<u32, AvailableExpression, 8>: unshare_leaf(this: *mut Self, old_leaf: *mut LeafNode<u32, AvailableExpression>) -> *mut LeafNode<u32, AvailableExpression> = Self::unshare_leaf);
rt::forward!(KnaMap<*mut ValueNode, NodeInfo, 8, 9> as UnshareLeaf<*mut ValueNode, NodeInfo, 8>: unshare_leaf(this: *mut Self, old_leaf: *mut LeafNode<*mut ValueNode, NodeInfo>) -> *mut LeafNode<*mut ValueNode, NodeInfo> = Self::unshare_leaf);

pub trait UnshareLeaf<Key, Value, const MAX_KEYS: usize>: Sized {
    unsafe fn unshare_leaf(
        this: *mut Self,
        old_leaf: *mut LeafNode<Key, Value, MAX_KEYS>,
    ) -> *mut LeafNode<Key, Value, MAX_KEYS>;
}

impl<Value: Copy, const MAX_KEYS: usize, const N: usize> FindConstIteratorI32<i32, Value, MAX_KEYS, N>
    for KnaMap_2<i32, Value, MAX_KEYS, N>
{
    #[inline(always)]
    unsafe fn find_const_iterator(
        this: *const Self,
        k: *const i32,
    ) -> KnaMapConstIterator<i32, Value, MAX_KEYS, LeafNode_2<i32, Value, MAX_KEYS>, N> {
        KnaMap_2::<i32, Value, MAX_KEYS, N>::find_const_iterator(this, k)
    }
}

#[cfg(feature = "unittests")]
rt::forward!(KnaMapI32 as FindConstIterator<i32, KnaMap_2<i32, i32, 4, 5>, 4, 5>: find_const_iterator(this: *const Self, k: *const i32) -> KnaMapConstIteratorI32KnaMap = Self::find_const_iterator);
rt::forward!(KnaMapValueNode as FindConstIterator<pair<*mut ValueNode, *mut ValueNode>, *mut ValueNode, 8, 9>: find_const_iterator(this: *const Self, k: *const pair<*mut ValueNode, *mut ValueNode>) -> KnaMapConstIteratorValueNodePair = Self::find_const_iterator);
rt::forward!(KnaMap<TupleValueNode, *mut ValueNode, 8, 9> as FindConstIterator<TupleValueNode, *mut ValueNode, 8, 9>: find_const_iterator(this: *const Self, k: *const TupleValueNode) -> KnaMapConstIteratorValueNodeTuple = Self::find_const_iterator);
#[cfg(feature = "unittests")]
rt::forward!(KnaMap_2<u32, MockAvailableExpression, 4, 5> as FindConstIteratorI32<u32, MockAvailableExpression, 4, 5>: find_const_iterator(this: *const Self, k: *const u32) -> KnaMapConstIteratorMockAvailableExpression = Self::find_const_iterator);
rt::forward!(KnaMap<u32, AvailableExpression, 8, 9> as FindConstIterator<u32, AvailableExpression, 8, 9>: find_const_iterator(this: *const Self, k: *const u32) -> KnaMapConstIteratorAvailableExpression = Self::find_const_iterator);
rt::forward!(KnaMapPropertyKey as FindConstIterator<PropertyKey, KnaMap<*mut ValueNode, *mut ValueNode, 8, 9>, 8, 9>: find_const_iterator(this: *const Self, k: *const PropertyKey) -> KnaMapConstIteratorValueNodeKnaMap = Self::find_const_iterator);

impl<Value: Copy> FindConstIterator<*mut ValueNode, Value, 8, 9> for KnaMap<*mut ValueNode, Value, 8, 9> {
    #[inline(always)]
    unsafe fn find_const_iterator(
        this: *const Self,
        k: *const *mut ValueNode,
    ) -> KnaMapConstIterator<*mut ValueNode, Value, 8, LeafNode<*mut ValueNode, Value>, 9> {
        KnaMap::<*mut ValueNode, Value, 8, 9>::find_const_iterator(this, k)
    }
}

pub trait FindConstIteratorI32<Key, Value, const MAX_KEYS: usize, const N: usize>: Sized {
    unsafe fn find_const_iterator(
        this: *const Self,
        k: *const Key,
    ) -> KnaMapConstIterator<Key, Value, MAX_KEYS, LeafNode_2<Key, Value, MAX_KEYS>, N>;
}

#[cfg(feature = "unittests")]
rt::forward!(KnaMapI32 as FindMutableEntry<i32, KnaMap_2<i32, i32, 4, 5>>: find_mutable_entry(this: *mut Self, k: *const i32) -> *mut PairI32 = Self::find_mutable_entry);
rt::forward!(KnaMapValueNode as FindMutableEntry<pair<*mut ValueNode, *mut ValueNode>, *mut ValueNode>: find_mutable_entry(this: *mut Self, k: *const pair<*mut ValueNode, *mut ValueNode>) -> *mut pair<pair<*mut ValueNode, *mut ValueNode>, *mut ValueNode> = Self::find_mutable_entry);
rt::forward!(KnaMap<TupleValueNode, *mut ValueNode, 8, 9> as FindMutableEntry<TupleValueNode, *mut ValueNode>: find_mutable_entry(this: *mut Self, k: *const TupleValueNode) -> *mut pair<TupleValueNode, *mut ValueNode> = Self::find_mutable_entry);
rt::forward!(KnaMapPropertyKey as FindMutableEntry<PropertyKey, KnaMap<*mut ValueNode, *mut ValueNode, 8, 9>>: find_mutable_entry(this: *mut Self, k: *const PropertyKey) -> *mut PairPropertyKey = Self::find_mutable_entry);
rt::forward!(KnaMap<*mut ValueNode, NodeInfo, 8, 9> as FindMutableEntry<*mut ValueNode, NodeInfo>: find_mutable_entry(this: *mut Self, k: *const *mut ValueNode) -> *mut pair<*mut ValueNode, NodeInfo> = Self::find_mutable_entry);

impl<const MAX_KEYS: usize, const N: usize> InsertIntoNonFullLeaf<i32, i32, MAX_KEYS>
    for KnaMap_2<i32, i32, MAX_KEYS, N>
{
    #[inline(always)]
    unsafe fn insert_into_non_full_leaf(
        leaf: *mut LeafNode_2<i32, i32, MAX_KEYS>,
        pos: usize,
        k: *const i32,
    ) -> *mut pair<i32, i32> {
        KnaMap_2::<i32, i32, MAX_KEYS, N>::insert_into_non_full_leaf_leaf_node(leaf, pos, k)
    }
}

impl<const N: usize, const M: usize> InsertIntoNonFullLeafWithArgs<N, *const i32, *const i32>
    for KnaMap_2<i32, i32, N, M>
{
    #[inline(always)]
    unsafe fn insert_into_non_full_leaf(
        leaf: *mut LeafNode_2<i32, i32, N>,
        pos: usize,
        k: *const i32,
        args: *const i32,
    ) -> *mut pair<i32, i32> {
        KnaMap_2::<i32, i32, N, M>::insert_into_non_full_leaf_2::<*const i32, tuple_1<*const i32>>(leaf, pos, k, args)
    }
}

impl<const N: usize, const M: usize> InsertIntoNonFullLeafWithArgs<N, *mut i32, *mut i32> for KnaMap_2<i32, i32, N, M> {
    #[inline(always)]
    unsafe fn insert_into_non_full_leaf(
        leaf: *mut LeafNode_2<i32, i32, N>,
        pos: usize,
        k: *const i32,
        args: *mut i32,
    ) -> *mut pair<i32, i32> {
        KnaMap_2::<i32, i32, N, M>::insert_into_non_full_leaf_2::<*mut i32, tuple_1_2<*mut i32>>(leaf, pos, k, args)
    }
}

impl<const MAX_KEYS: usize, const N: usize> InsertIntoNonFullLeafWithArgs<MAX_KEYS, *mut i32, i32>
    for KnaMap_2<i32, i32, MAX_KEYS, N>
{
    #[inline(always)]
    unsafe fn insert_into_non_full_leaf(
        leaf: *mut LeafNode_2<i32, i32, MAX_KEYS>,
        pos: usize,
        k: *const i32,
        args: *mut i32,
    ) -> *mut pair<i32, i32> {
        KnaMap_2::<i32, i32, MAX_KEYS, N>::insert_into_non_full_leaf_i32(leaf, pos, k, args)
    }
}

#[cfg(feature = "unittests")]
rt::forward!(KnaMap_2<i32, MockNodeInfo, 4, 5> as InsertIntoNonFullLeaf<i32, MockNodeInfo, 4>: insert_into_non_full_leaf(leaf: *mut LeafNode_2<i32, MockNodeInfo, 4>, pos: usize, k: *const i32) -> *mut pair<i32, MockNodeInfo> = Self::insert_into_non_full_leaf);
#[cfg(feature = "unittests")]
rt::forward!(KnaMap_2<u32, MockAvailableExpression, 4, 5> as InsertIntoNonFullLeaf<u32, MockAvailableExpression, 4>: insert_into_non_full_leaf(leaf: *mut LeafNode_2<u32, MockAvailableExpression, 4>, pos: usize, k: *const u32) -> *mut pair<u32, MockAvailableExpression> = Self::insert_into_non_full_leaf);
rt::forward!(KnaMapValueNode as InsertIntoNonFullLeafValueNodePair<pair<*mut ValueNode, *mut ValueNode>, *mut *mut LoadFixedArrayElement>: insert_into_non_full_leaf(leaf: *mut LeafNode<pair<*mut ValueNode, *mut ValueNode>, *mut ValueNode>, pos: usize, k: *const pair<*mut ValueNode, *mut ValueNode>, args: *mut *mut LoadFixedArrayElement) -> *mut pair<pair<*mut ValueNode, *mut ValueNode>, *mut ValueNode> = Self::insert_into_non_full_leaf_load_fixed_array_element);

impl<Key: Copy> InsertIntoNonFullLeafValueNodePair<Key, *const *mut ValueNode> for KnaMap<Key, *mut ValueNode, 8, 9>
where
    Key: OpAssign<*mut Key, (), (), ()>,
{
    #[inline(always)]
    unsafe fn insert_into_non_full_leaf(
        leaf: *mut LeafNode<Key, *mut ValueNode>,
        pos: usize,
        k: *const Key,
        args: *const *mut ValueNode,
    ) -> *mut pair<Key, *mut ValueNode> {
        KnaMap::<Key, *mut ValueNode, 8, 9>::insert_into_non_full_leaf_value_node_leaf_node(leaf, pos, k, args)
    }
}

rt::forward!(KnaMap<u32, AvailableExpression, 8, 9> as InsertIntoNonFullLeafU32<u32, AvailableExpression, *const AvailableExpression, *const AvailableExpression, ()>: insert_into_non_full_leaf(leaf: *mut LeafNode<u32, AvailableExpression>, pos: usize, k: *const u32, args: *const AvailableExpression) -> *mut pair<u32, AvailableExpression> = Self::insert_into_non_full_leaf::<*const AvailableExpression, tuple_1<*const AvailableExpression>>);

impl<T: Copy, U: Copy, V: Copy> InsertIntoNonFullLeafU32<*mut ValueNode, T, U, U, V> for KnaMap<*mut ValueNode, T, 8, 9>
where
    pair<*mut ValueNode, T>: NewPiecewiseConstructTI32<tuple_1<*const *mut ValueNode>, V, *const *mut ValueNode, U>,
    V: NewWithFn<U>,
{
    #[inline(always)]
    unsafe fn insert_into_non_full_leaf(
        leaf: *mut LeafNode<*mut ValueNode, T>,
        pos: usize,
        k: *const *mut ValueNode,
        args: U,
    ) -> *mut pair<*mut ValueNode, T> {
        KnaMap::<*mut ValueNode, T, 8, 9>::insert_into_non_full_leaf::<U, V>(leaf, pos, k, args)
    }
}

rt::forward!(KnaMap<u32, AvailableExpression, 8, 9> as InsertIntoNonFullLeafU32<u32, AvailableExpression, *mut AvailableExpression, AvailableExpression, ()>: insert_into_non_full_leaf(leaf: *mut LeafNode<u32, AvailableExpression>, pos: usize, k: *const u32, args: *mut AvailableExpression) -> *mut pair<u32, AvailableExpression> = Self::insert_into_non_full_leaf_available_expression);
rt::forward!(KnaMap<*mut ValueNode, NodeInfo, 8, 9> as InsertIntoNonFullLeafValueNode<NodeInfo>: insert_into_non_full_leaf(leaf: *mut LeafNode<*mut ValueNode, NodeInfo>, pos: usize, k: *const *mut ValueNode) -> *mut pair<*mut ValueNode, NodeInfo> = Self::insert_into_non_full_leaf_value_node_node_info);
rt::forward!(KnaMap<*mut ValueNode, *mut ValueNode, 8, 9> as InsertIntoNonFullLeafValueNode<*mut ValueNode>: insert_into_non_full_leaf(leaf: *mut LeafNode<*mut ValueNode, *mut ValueNode>, pos: usize, k: *const *mut ValueNode) -> *mut pair<*mut ValueNode, *mut ValueNode> = Self::insert_into_non_full_leaf_value_node_value_node);

pub trait InsertIntoNonFullLeaf<Key, Value, const MAX_KEYS: usize>: Sized {
    unsafe fn insert_into_non_full_leaf(
        leaf: *mut LeafNode_2<Key, Value, MAX_KEYS>,
        pos: usize,
        k: *const Key,
    ) -> *mut pair<Key, Value>;
}

pub trait InsertIntoNonFullLeafWithArgs<const MAX_KEYS: usize, T, Args0>: Sized {
    unsafe fn insert_into_non_full_leaf(
        leaf: *mut LeafNode_2<i32, i32, MAX_KEYS>,
        pos: usize,
        k: *const i32,
        args: T,
    ) -> *mut pair<i32, i32>;
}

pub trait InsertIntoNonFullLeafValueNodePair<Key, Args0>: Sized {
    unsafe fn insert_into_non_full_leaf(
        leaf: *mut LeafNode<Key, *mut ValueNode>,
        pos: usize,
        k: *const Key,
        args: Args0,
    ) -> *mut pair<Key, *mut ValueNode>;
}

pub trait InsertIntoNonFullLeafU32<Key, Value, T, Args0, U>: Sized {
    unsafe fn insert_into_non_full_leaf(
        leaf: *mut LeafNode<Key, Value>,
        pos: usize,
        k: *const Key,
        args: T,
    ) -> *mut pair<Key, Value>;
}

pub trait InsertIntoNonFullLeafValueNode<Value>: Sized {
    unsafe fn insert_into_non_full_leaf(
        leaf: *mut LeafNode<*mut ValueNode, Value>,
        pos: usize,
        k: *const *mut ValueNode,
    ) -> *mut pair<*mut ValueNode, Value>;
}

impl<Value: Copy, const MAX_KEYS: usize, const N: usize, const M: u16, const K: usize, const L: usize, const N2: usize>
    InsertImpl<i32, Value, M, K, L, N2> for KnaMap_2<i32, Value, MAX_KEYS, N>
where
    Self: InsertIntoNonFullLeaf<i32, Value, MAX_KEYS>,
{
    #[inline(always)]
    unsafe fn insert_impl(this: *mut Self, k: *const i32) -> pair<*mut pair<i32, Value>, bool> {
        KnaMap_2::<i32, Value, MAX_KEYS, N>::insert_impl_i32::<M, K, L, N2>(this, k)
    }
}

#[cfg(feature = "unittests")]
rt::forward!(KnaMapI32 as InsertImplValueNodeWithArgs<i32, *mut *mut KnaMapPoolI32_4, KnaMap_2<i32, i32, 4, 5>, *mut KnaMapPoolI32_4, ()>: insert_impl(this: *mut Self, k: *const i32, args: *mut *mut KnaMapPoolI32_4) -> pair<*mut PairI32, bool> = Self::insert_impl);

impl<Args0: Copy> InsertImplValueNodeWithArgs<pair<*mut ValueNode, *mut ValueNode>, Args0, *mut ValueNode, Args0, ()>
    for KnaMapValueNode
where
    Self: InsertIntoNonFullLeafValueNodePair<pair<*mut ValueNode, *mut ValueNode>, Args0>,
{
    #[inline(always)]
    unsafe fn insert_impl(
        this: *mut Self,
        k: *const pair<*mut ValueNode, *mut ValueNode>,
        args: Args0,
    ) -> PairValueNodePair {
        KnaMapValueNode::insert_impl::<Args0>(this, k, args)
    }
}

rt::forward!(KnaMap<TupleValueNode, *mut ValueNode, 8, 9> as InsertImplValueNode<TupleValueNode, *mut ValueNode>: insert_impl(this: *mut Self, k: *const TupleValueNode) -> pair<*mut pair<TupleValueNode, *mut ValueNode>, bool> = Self::insert_impl);
rt::forward!(KnaMap<TupleValueNode, *mut ValueNode, 8, 9> as InsertImplValueNodeWithArgs<TupleValueNode, *const *mut ValueNode, *mut ValueNode, *const *mut ValueNode, ()>: insert_impl(this: *mut Self, k: *const TupleValueNode, args: *const *mut ValueNode) -> pair<*mut pair<TupleValueNode, *mut ValueNode>, bool> = Self::insert_impl_tuple);
#[cfg(feature = "unittests")]
rt::forward!(KnaMap_2<u32, MockAvailableExpression, 4, 5> as InsertImpl<u32, MockAvailableExpression, 0, 0, 0, 0>: insert_impl(this: *mut Self, k: *const u32) -> pair<*mut pair<u32, MockAvailableExpression>, bool> = Self::insert_impl);

impl<T: Copy, Args0: Copy> InsertImplValueNodeWithArgs<u32, T, AvailableExpression, Args0, ()>
    for KnaMap<u32, AvailableExpression, 8, 9>
where
    Self: InsertIntoNonFullLeafU32<u32, AvailableExpression, T, Args0, ()>,
{
    #[inline(always)]
    unsafe fn insert_impl(this: *mut Self, k: *const u32, args: T) -> pair<*mut pair<u32, AvailableExpression>, bool> {
        KnaMap::<u32, AvailableExpression, 8, 9>::insert_impl::<Args0, T>(this, k, args)
    }
}

rt::forward!(KnaMapPropertyKey as InsertImplValueNodeWithArgs<PropertyKey, *mut *mut KnaMapPoolValueNode, KnaMap<*mut ValueNode, *mut ValueNode, 8, 9>, *mut KnaMapPoolValueNode, ()>: insert_impl(this: *mut Self, k: *const PropertyKey, args: *mut *mut KnaMapPoolValueNode) -> pair<*mut PairPropertyKey, bool> = Self::insert_impl);

impl<Value: Copy> InsertImplValueNode<*mut ValueNode, Value> for KnaMap<*mut ValueNode, Value, 8, 9>
where
    Self: InsertIntoNonFullLeafValueNode<Value> + UnshareLeaf<*mut ValueNode, Value, 8>,
{
    #[inline(always)]
    unsafe fn insert_impl(this: *mut Self, k: *const *mut ValueNode) -> pair<*mut pair<*mut ValueNode, Value>, bool> {
        KnaMap::<*mut ValueNode, Value, 8, 9>::insert_impl(this, k)
    }
}

impl<Args0: Copy, Value: Copy, T: Copy> InsertImplValueNodeWithArgs<*mut ValueNode, Args0, Value, Args0, T>
    for KnaMap<*mut ValueNode, Value, 8, 9>
where
    pair<*mut ValueNode, Value>:
        NewPiecewiseConstructTI32<tuple_1<*const *mut ValueNode>, T, *const *mut ValueNode, Args0>,
    T: NewWithFn<Args0>,
    Self: UnshareLeaf<*mut ValueNode, Value, 8>,
{
    #[inline(always)]
    unsafe fn insert_impl(
        this: *mut Self,
        k: *const *mut ValueNode,
        args: Args0,
    ) -> pair<*mut pair<*mut ValueNode, Value>, bool> {
        KnaMap::<*mut ValueNode, Value, 8, 9>::insert_impl_2::<Args0, T>(this, k, args)
    }
}

impl<const MAX_KEYS: usize, const N: usize> MutateValuesRec_2<MAX_KEYS, N, i32> for KnaMap_2<i32, i32, MAX_KEYS, N> {
    #[inline(always)]
    unsafe fn mutate_values_rec(
        this: *mut Self,
        curr: *mut TreeNodeBase<i32, i32, MAX_KEYS>,
        path: *mut PathEntry<i32, i32, MAX_KEYS, N>,
        depth: usize,
        path_unshared: bool,
        fn_: impl Fn(i32, *mut i32) + Copy,
    ) {
        KnaMap_2::<i32, i32, MAX_KEYS, N>::mutate_values_rec(this, curr, path, depth, path_unshared, fn_)
    }
}

#[cfg(feature = "unittests")]
rt::forward!(KnaMap_2<i32, i32, 4, 5> as MutateValuesRec_2<4, 5, *const i32>: mutate_values_rec(this: *mut Self, curr: *mut TreeNodeBase<i32, i32, 4>, path: *mut PathEntry<i32, i32, 4, 5>, depth: usize, path_unshared: bool, fn_: impl Fn(*const i32, *mut i32) + Copy) = Self::mutate_values_rec_i32);

impl<Key: Copy>
    MutateValuesRecRemapPropertyAndContextNodesClosure<Key, *mut ValueNode, RemapPropertyAndContextNodesClosure>
    for KnaMap<Key, *mut ValueNode, 8, 9>
{
    #[inline(always)]
    unsafe fn mutate_values_rec(
        this: *mut Self,
        curr: *mut TreeNodeBase<Key, *mut ValueNode>,
        path: *mut PathEntry<Key, *mut ValueNode, 8, 9>,
        depth: usize,
        path_unshared: bool,
        fn_: *mut RemapPropertyAndContextNodesClosure,
    ) {
        KnaMap::<Key, *mut ValueNode, 8, 9>::mutate_values_rec(this, curr, path, depth, path_unshared, fn_)
    }
}

rt::forward!(KnaMap<TupleValueNode, *mut ValueNode, 8, 9> as MutateValuesRec<TupleValueNode, *mut ValueNode, *const TupleValueNode>: mutate_values_rec(this: *mut Self, curr: *mut TreeNodeBase<TupleValueNode, *mut ValueNode>, path: *mut PathEntry<TupleValueNode, *mut ValueNode, 8, 9>, depth: usize, path_unshared: bool, fn_: impl Fn(*const TupleValueNode, *mut *mut ValueNode) + Copy) = Self::mutate_values_rec_value_node);

impl MutateValuesRec<PropertyKey, KnaMap<*mut ValueNode, *mut ValueNode, 8, 9>, PropertyKey> for KnaMapPropertyKey {
    #[inline(always)]
    unsafe fn mutate_values_rec(
        this: *mut Self,
        curr: *mut TreeNodeBasePropertyKey,
        path: *mut PathEntryPropertyKey,
        depth: usize,
        path_unshared: bool,
        fn_: impl Fn(PropertyKey, *mut KnaMap<*mut ValueNode, *mut ValueNode, 8, 9>) + Copy,
    ) {
        KnaMapPropertyKey::mutate_values_rec(this, curr, path, depth, path_unshared, fn_)
    }
}

rt::forward!(KnaMap<*mut ValueNode, NodeInfo, 8, 9> as MutateValuesRecRemapPropertyAndContextNodesClosure<*mut ValueNode, NodeInfo, KnownNodeAspectsClosure>: mutate_values_rec(this: *mut Self, curr: *mut TreeNodeBase<*mut ValueNode, NodeInfo>, path: *mut PathEntry<*mut ValueNode, NodeInfo, 8, 9>, depth: usize, path_unshared: bool, fn_: *mut KnownNodeAspectsClosure) = Self::mutate_values_rec_known_node_aspects_closure);

impl MutateValuesRec<*mut ValueNode, NodeInfo, *mut ValueNode> for KnaMap<*mut ValueNode, NodeInfo, 8, 9> {
    #[inline(always)]
    unsafe fn mutate_values_rec(
        this: *mut Self,
        curr: *mut TreeNodeBase<*mut ValueNode, NodeInfo>,
        path: *mut PathEntry<*mut ValueNode, NodeInfo, 8, 9>,
        depth: usize,
        path_unshared: bool,
        fn_: impl Fn(*mut ValueNode, *mut NodeInfo) + Copy,
    ) {
        KnaMap::<*mut ValueNode, NodeInfo, 8, 9>::mutate_values_rec(this, curr, path, depth, path_unshared, fn_)
    }
}

rt::forward!(KnaMapValueNode as AppendOrCoalesceLeaf<pair<*mut ValueNode, *mut ValueNode>, *mut ValueNode>: append_or_coalesce_leaf(this: *mut Self, out_leaves: *mut SmallVectorLeafNode_3, leaf: *mut LeafNode<pair<*mut ValueNode, *mut ValueNode>, *mut ValueNode>) = Self::append_or_coalesce_leaf_2);
rt::forward!(KnaMap<TupleValueNode, *mut ValueNode, 8, 9> as AppendOrCoalesceLeaf<TupleValueNode, *mut ValueNode>: append_or_coalesce_leaf(this: *mut Self, out_leaves: *mut SmallVector<*mut LeafNode<TupleValueNode, *mut ValueNode>, 64>, leaf: *mut LeafNode<TupleValueNode, *mut ValueNode>) = Self::append_or_coalesce_leaf_2);
rt::forward!(KnaMap<u32, AvailableExpression, 8, 9> as AppendOrCoalesceLeaf<u32, AvailableExpression>: append_or_coalesce_leaf(this: *mut Self, out_leaves: *mut SmallVector<*mut LeafNode<u32, AvailableExpression>, 64>, leaf: *mut LeafNode<u32, AvailableExpression>) = Self::append_or_coalesce_leaf);

impl<T: Copy> AppendOrCoalesceLeaf<*mut ValueNode, T> for KnaMap<*mut ValueNode, T, 8, 9> {
    #[inline(always)]
    unsafe fn append_or_coalesce_leaf(
        this: *mut Self,
        out_leaves: *mut SmallVector<*mut LeafNode<*mut ValueNode, T>, 64>,
        leaf: *mut LeafNode<*mut ValueNode, T>,
    ) {
        KnaMap::<*mut ValueNode, T, 8, 9>::append_or_coalesce_leaf(this, out_leaves, leaf)
    }
}
