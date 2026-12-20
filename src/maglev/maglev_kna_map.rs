// Copyright 2026 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/maglev/maglev-kna-map.h

use crate::include::v8_maybe::{AssignMove, Destroy, NewWithZone};
use crate::lib::compare::{CmpUnspecifiedParam, lt_strong_ordering_2};
use crate::lib::new::launder;
use crate::lib::tuple::{forward_as_tuple, forward_as_tuple_9, forward_as_tuple_move, tuple_1, tuple_1_2};
use crate::lib::utility::{NewPiecewiseConstructTI32, NewWithN, PIECEWISE_CONSTRUCT, cmp, pair};
use crate::src::base::small_vector::SmallVector;
use crate::src::maglev::maglev_known_node_aspects;
use crate::src::maglev::maglev_known_node_aspects::{
    Includes, KnownNodeAspectsClosure, KnownNodeAspectsMergeClosure_3, KnownNodeAspectsMergeForLoopClosure_4,
    KnownNodeAspectsMergeForLoopClosure_6, KnownNodeAspectsMergeForLoopClosure_8,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::Eq;
#[cfg(feature = "unittests")]
use crate::lib::utility::PairI32;
#[cfg(feature = "unittests")]
use crate::src::base::small_vector::SmallVectorLeafNode_4;
#[cfg(feature = "unittests")]
use crate::test_::unittests::copies::src::maglev::maglev_kna_map;
#[cfg(feature = "unittests")]
use crate::test_::unittests::maglev::maglev_kna_map_unittest;
#[cfg(feature = "unittests")]
use crate::test_::unittests::maglev::maglev_kna_map_unittest::{
    DestructivelyMergeWith, DestructivelyMergeWithRunRandomizedDifferentialAgainstStdMapClosure,
    KnaMapTestCopyOnWriteAndPoolFreelistReuseTestTestBodyClosure,
    KnaMapTestDestructivelyMergeWithNodeInfoAndAvailableExpressionFlavorsTestTestBodyClosure,
    KnaMapTestDestructivelyMergeWithNodeInfoAndAvailableExpressionFlavorsTestTestBodyClosure_2,
    KnaMapTestDestructivelyMergeWithNodeInfoAndAvailableExpressionFlavorsTestTestBodyClosure_3,
    KnaMapTestDestructivelyMergeWithNodeInfoAndAvailableExpressionFlavorsTestTestBodyClosure_4,
    KnaMapTestFindConstVsMutableAndSharedInnerMapDestructiveMergeTestTestBodyClosure,
    KnaMapTestRunRandomizedDifferentialAgainstStdMapClosure4,
    KnaMapTestRunRandomizedDifferentialAgainstStdMapClosure4_3,
    KnaMapTestRunRandomizedDifferentialAgainstStdMapClosure4_4,
    KnaMapTestRunRandomizedDifferentialAgainstStdMapClosure4_5,
    KnaMapTestRunRandomizedDifferentialAgainstStdMapClosure8,
    KnaMapTestRunRandomizedDifferentialAgainstStdMapClosure8_3,
    KnaMapTestRunRandomizedDifferentialAgainstStdMapClosure8_4,
    KnaMapTestRunRandomizedDifferentialAgainstStdMapClosure8_5, MockAvailableExpression, MockNodeInfo,
};
#[cfg(feature = "v8")]
use crate::lib::utility::{PairKnaMapIterator_2, PairPropertyKey, PairValueNodePair};
#[cfg(feature = "v8")]
use crate::src::base::logging::check_lt;
#[cfg(feature = "v8")]
use crate::src::copies::base::small_vector::INLINE_SIZE_64;
#[cfg(feature = "v8")]
use crate::src::copies::lib::tuple::{TupleValueNode, cmp_value_node, eq_i32};
#[cfg(feature = "v8")]
use crate::src::copies::lib::utility::eq_value_node;
#[cfg(feature = "v8")]
use crate::src::copies::maglev::maglev_kna_map::{MAX_CHILDREN, MAX_DEPTH, MIN_KEYS};
#[cfg(feature = "v8")]
use crate::src::copies::maglev::maglev_known_node_aspects::{
    MaybeNullAspectIncludesClosure, RemapPropertyAndContextNodesClosure,
};
#[cfg(feature = "v8")]
use crate::src::maglev::maglev_ir::{LoadFixedArrayElement, PropertyKey, ValueNode};
#[cfg(feature = "v8")]
use crate::src::maglev::maglev_known_node_aspects::{
    AvailableExpression, KnownNodeAspectsClearUnstableNodeAspectsForElementsTransitionClosure_2,
    KnownNodeAspectsClosure_2, KnownNodeAspectsMergeClosure, KnownNodeAspectsMergeClosure_2,
    KnownNodeAspectsMergeForLoopClosure, KnownNodeAspectsMergeForLoopClosure_10, KnownNodeAspectsMergeForLoopClosure_2,
    KnownNodeAspectsMergeForLoopClosure_3, KnownNodeAspectsMergeForLoopClosure_5,
    KnownNodeAspectsMergeForLoopClosure_9, KnownNodeAspectsRemoveBackedgeNodesIfClosure_2,
    KnownNodeAspectsRemoveBackedgeNodesIfClosure_3, KnownNodeAspectsRemoveBackedgeNodesIfClosure_6, NodeInfo,
};
#[cfg(feature = "v8")]
use crate::src::zone::zone::Zone;
#[cfg(not(feature = "libv8.so"))]
use crate::include::v8_maybe::New;
#[cfg(not(feature = "libv8.so"))]
use crate::lib::functional::equal_to;
#[cfg(not(feature = "libv8.so"))]
use crate::src::base::small_vector::SmallVectorLeafNode;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DefaultMergeFunc {
    pub _empty: u8,
}

impl DefaultMergeFunc {
    #[cfg(feature = "v8")]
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
#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct KnaMap_2<Key, Value, const MAX_KEYS: usize, const N: usize> {
    pub root: *mut TreeNodeBase<Key, Value, MAX_KEYS>,
    pub pool: *mut KnaMapPool<Key, Value, MAX_KEYS, LeafNode_2<Key, Value, MAX_KEYS>, N>,
    pub size: u32,
}

#[cfg(feature = "v8")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct KnaMap<Key, Value, const MAX_KEYS: usize, const N: usize> {
    pub root: *mut TreeNodeBase<Key, Value, MAX_KEYS>,
    pub pool: *mut KnaMapPool<Key, Value, MAX_KEYS, LeafNode<Key, Value, MAX_KEYS>, N>,
    pub size: u32,
}

#[cfg(feature = "unittests")]
pub type KnaMapI32 = KnaMap<i32, KnaMap_2<i32, i32, 4, 5>, 4, 5>;

#[cfg(feature = "v8")]
pub type KnaMapValueNode = KnaMap<pair<*mut ValueNode, *mut ValueNode>, *mut ValueNode, 8, 9>;

#[cfg(feature = "v8")]
pub type KnaMapPropertyKey = KnaMap<PropertyKey, KnaMap<*mut ValueNode, *mut ValueNode, 8, 9>, 8, 9>;

#[cfg(feature = "v8")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct KnaMapPool<Key, Value, const MAX_KEYS: usize, T, const N: usize> {
    pub zone: *mut Zone,
    pub free_leaves: *mut T,
    pub free_internals: *mut InternalNode<Key, Value, MAX_KEYS, N>,
    pub _of: std::marker::PhantomData<Value>,
}

#[cfg(feature = "v8")]
impl<Key: Copy, Value: Copy, const MAX_KEYS: usize, T: Copy, const N: usize> KnaMapPool<Key, Value, MAX_KEYS, T, N> {
    #[inline]
    pub unsafe fn new(z: *mut Zone) -> Self {
        Self {
            zone: z,
            free_leaves: std::ptr::null_mut::<T>(),
            free_internals: std::ptr::null_mut::<InternalNode<Key, Value, MAX_KEYS, N>>(),
            _of: std::marker::PhantomData,
        }
    }
}

#[cfg(feature = "v8")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct KnaMapConstIterator<Key, Value, const MAX_KEYS: usize, T, const N: usize> {
    pub leaf: *const T,
    pub idx: u16,
    pub depth: u16,
    pub stack: [ConstIteratorStackEntry<Key, Value, MAX_KEYS, N>; MAX_DEPTH],
    pub _of: std::marker::PhantomData<Value>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConstIteratorStackEntry<Key, Value, const MAX_KEYS: usize, const N: usize> {
    pub node: *const InternalNode<Key, Value, MAX_KEYS, N>,
    pub child_idx: u16,
    pub _of: std::marker::PhantomData<Value>,
}

#[cfg(feature = "v8")]
impl<Key: Copy, Value: Copy, const MAX_KEYS: usize, T: Copy, const N: usize>
    KnaMapConstIterator<Key, Value, MAX_KEYS, T, N>
{
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        (*this).leaf = std::ptr::null::<T>();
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
        (*this).leaf = std::ptr::null::<T>();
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
    pub unsafe fn skip_current_leaf(this: *mut Self) { Self::advance_to_next_leaf(this); }

    #[inline]
    pub unsafe fn current_leaf(this: *const Self) -> *const T { (*this).leaf }

    #[inline]
    pub unsafe fn current_index(this: *const Self) -> u16 { (*this).idx }

    #[inline]
    pub unsafe fn descend_to_leftmost(this: *mut Self, mut curr: *const TreeNodeBase<Key, Value, MAX_KEYS>) {
        while !(*curr).is_leaf {
            let internal = curr as *const InternalNode<Key, Value, MAX_KEYS, N>;
            *(&raw mut (*this).stack as *mut ConstIteratorStackEntry<Key, Value, MAX_KEYS, N>).offset({
                let v = (*this).depth;
                (*this).depth = v.wrapping_add(1);
                v
            }
                as isize) = ConstIteratorStackEntry::<Key, Value, MAX_KEYS, N> {
                node: internal,
                child_idx: 0,
                _of: std::marker::PhantomData,
            };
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
        (*this).leaf = std::ptr::null::<T>();
        (*this).idx = 0;
    }
}

#[cfg(not(feature = "libv8.so"))]
#[cfg(feature = "v8")]
impl<Key: Copy, Value: Copy, const MAX_KEYS: usize, const N: usize>
    KnaMapConstIterator<Key, Value, MAX_KEYS, LeafNode_2<Key, Value, MAX_KEYS>, N>
{
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn inc(this: *mut Self) -> *mut Self {
        (*this).idx = (*this).idx.wrapping_add(1);
        if (*this).idx < (*(*this).leaf).base.num_keys {
            return this;
        }
        Self::advance_to_next_leaf(this);
        this
    }
}

#[cfg(feature = "v8")]
impl<Key: Copy, Value: Copy, const MAX_KEYS: usize, const N: usize>
    KnaMapConstIterator<Key, Value, MAX_KEYS, LeafNode<Key, Value, MAX_KEYS>, N>
{
    #[inline]
    pub unsafe fn inc(this: *mut Self) -> *mut Self {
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

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn eq<const N: usize>(
        self,
        other: *const KnaMapConstIterator<Key, Value, MAX_KEYS, LeafNode<Key, Value, MAX_KEYS>, N>,
    ) -> bool {
        self.ptr as *const pair<Key, Value>
            == if !KnaMapConstIterator::<Key, Value, MAX_KEYS, LeafNode<Key, Value, MAX_KEYS>, N>::current_leaf(other)
                .is_null()
            {
                KnaMapConstIterator::<Key, Value, MAX_KEYS, LeafNode<Key, Value, MAX_KEYS>, N>::deref(other)
            } else {
                std::ptr::null::<pair<Key, Value>>()
            }
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn ne<const N: usize>(
        self,
        other: *const KnaMapConstIterator<Key, Value, MAX_KEYS, LeafNode<Key, Value, MAX_KEYS>, N>,
    ) -> bool {
        !self.eq::<N>(other)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TreeNodeBase<Key, Value, const MAX_KEYS: usize = 8> {
    pub ref_count: u32,
    pub num_keys: u16,
    pub is_leaf: bool,
    pub _of: std::marker::PhantomData<(Key, Value)>,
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
        launder::<*const pair<Key, Value>>(&raw const (*this).storage as *const pair<Key, Value>)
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
        launder::<*const pair<Key, Value>>(&raw const (*this).storage as *const pair<Key, Value>)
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
    pub _of: std::marker::PhantomData<Value>,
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
    pub unsafe fn keys(this: *const Self) -> *const Key {
        launder::<*const Key>(&raw const (*this).key_storage as *const Key)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PathEntry<Key, Value, const MAX_KEYS: usize, const N: usize> {
    pub parent: *mut InternalNode<Key, Value, MAX_KEYS, N>,
    pub child_idx: u16,
    pub _of: std::marker::PhantomData<Value>,
}

#[cfg(feature = "unittests")]
impl<Key: Copy, Value: Copy, const MAX_KEYS: usize, const N: usize> KnaMap_2<Key, Value, MAX_KEYS, N> {
    #[inline]
    pub unsafe fn new(pool: *mut KnaMapPool<Key, Value, MAX_KEYS, LeafNode_2<Key, Value, MAX_KEYS>, N>) -> Self {
        Self { root: std::ptr::null_mut::<TreeNodeBase<Key, Value, MAX_KEYS>>(), pool, size: 0 }
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Self::release(this, (*this).root); }

    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { (*this).size as usize }

    #[inline]
    pub unsafe fn clear(this: *mut Self) {
        Self::release(this, (*this).root);
        (*this).root = std::ptr::null_mut::<TreeNodeBase<Key, Value, MAX_KEYS>>();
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
        rt::new_at(InternalNode::<Key, Value, MAX_KEYS, N>::keys_mut(node).add(i), k);
    }

    #[inline]
    pub unsafe fn min_key(mut node: *const TreeNodeBase<Key, Value, MAX_KEYS>) -> *const Key {
        while !(*node).is_leaf {
            node = (*(node as *const InternalNode<Key, Value, MAX_KEYS, N>)).children[0];
        }
        LeafNode_2::<Key, Value, MAX_KEYS>::key(node as *const LeafNode_2<Key, Value, MAX_KEYS>, 0)
    }

    #[inline]
    pub unsafe fn alloc_leaf(this: *mut Self) -> *mut LeafNode_2<Key, Value, MAX_KEYS> {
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
        let new_leaf = Self::alloc_leaf(this);
        let count = (*old_leaf).base.num_keys as usize;
        (*new_leaf).base.num_keys = count as u16;
        let src = LeafNode_2::<Key, Value, MAX_KEYS>::entries_mut(old_leaf) as *const pair<Key, Value>;
        let dst = LeafNode_2::<Key, Value, MAX_KEYS>::entries_mut(new_leaf);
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
        let new_internal = Self::alloc_internal(this);
        let count = (*old_internal).base.num_keys as usize;
        (*new_internal).base.num_keys = count as u16;
        let src_keys = InternalNode::<Key, Value, MAX_KEYS, N>::keys_mut(old_internal) as *const Key;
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
        if KnaMapConstIterator::<Key, Value, MAX_KEYS, LeafNode_2<Key, Value, MAX_KEYS>, N>::ne(
            &raw const it,
            &Self::end(this),
        ) {
            KnaMapConstIterator::<Key, Value, MAX_KEYS, LeafNode_2<Key, Value, MAX_KEYS>, N>::deref(&raw const it)
        } else {
            std::ptr::null::<pair<Key, Value>>()
        }
    }

    #[inline]
    pub unsafe fn collect_leaves(
        node: *mut TreeNodeBase<Key, Value, MAX_KEYS>,
        out: *mut SmallVector<*mut LeafNode_2<Key, Value, MAX_KEYS>, 64>,
    ) {
        if (*node).is_leaf {
            <SmallVector<*mut LeafNode_2<Key, Value, MAX_KEYS>, 64>>::push_back(
                out,
                node as *mut LeafNode_2<Key, Value, MAX_KEYS>,
            );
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
        if <SmallVector<*mut LeafNode_2<Key, Value, MAX_KEYS>, 64>>::empty(out_leaves) {
            <SmallVector<*mut LeafNode_2<Key, Value, MAX_KEYS>, 64>>::push_back(out_leaves, leaf);
            return;
        }
        let mut prev = *<SmallVector<*mut LeafNode_2<Key, Value, MAX_KEYS>, 64>>::back_mut(out_leaves);
        if (*prev).base.num_keys as usize >= M && (*leaf).base.num_keys as usize >= M {
            <SmallVector<*mut LeafNode_2<Key, Value, MAX_KEYS>, 64>>::push_back(out_leaves, leaf);
            return;
        }
        if (*prev).base.ref_count > 1 {
            prev = Self::unshare_leaf(this, prev);
            *<SmallVector<*mut LeafNode_2<Key, Value, MAX_KEYS>, 64>>::back_mut(out_leaves) = prev;
        }
        let prev_count = (*prev).base.num_keys as usize;
        let leaf_count = (*leaf).base.num_keys as usize;
        let total = prev_count + leaf_count;
        let prev_entries = LeafNode_2::<Key, Value, MAX_KEYS>::entries_mut(prev);
        if total <= MAX_KEYS {
            if (*leaf).base.ref_count == 1 {
                let leaf_entries = LeafNode_2::<Key, Value, MAX_KEYS>::entries_mut(leaf);
                for i in 0..leaf_count {
                    rt::new_at(prev_entries.add(prev_count + i), *leaf_entries.add(i));
                }
            } else {
                let leaf_entries = LeafNode_2::<Key, Value, MAX_KEYS>::entries_mut(leaf) as *const pair<Key, Value>;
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
        let leaf_entries = LeafNode_2::<Key, Value, MAX_KEYS>::entries_mut(leaf);
        let target_prev = total / 2;
        if prev_count < target_prev {
            let move_count = target_prev.wrapping_sub(prev_count);
            for i in 0..move_count {
                rt::new_at(prev_entries.add(prev_count.wrapping_add(i)), *leaf_entries.add(i));
            }
            for i in 0..leaf_count.wrapping_sub(move_count) {
                pair::<Key, Value>::assign_move(leaf_entries.add(i), leaf_entries.add(move_count.wrapping_add(i)));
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
                    pair::<Key, Value>::assign_move(leaf_entries.add(dst_idx), leaf_entries.add(src_idx));
                }
                i -= 1;
            }
            for i in 0..move_count {
                if i >= leaf_count {
                    rt::new_at(leaf_entries.add(i), *prev_entries.add(target_prev.wrapping_add(i)));
                } else {
                    pair::<Key, Value>::assign_move(leaf_entries.add(i), prev_entries.add(target_prev + i));
                }
            }
            (*prev).base.num_keys = target_prev as u16;
            (*leaf).base.num_keys = leaf_count.wrapping_add(move_count) as u16;
        }
        <SmallVector<*mut LeafNode_2<Key, Value, MAX_KEYS>, 64>>::push_back(out_leaves, leaf);
    }

    #[inline]
    pub unsafe fn build_tree_from_leaves<const M: usize, const K: usize>(
        this: *mut Self,
        leaves: *mut SmallVector<*mut LeafNode_2<Key, Value, MAX_KEYS>, 64>,
        total_size: usize,
    ) where
        SmallVector<*mut TreeNodeBase<Key, Value, MAX_KEYS>, 64>: rt::Destroy,
    {
        if <SmallVector<*mut LeafNode_2<Key, Value, MAX_KEYS>, 64>>::empty(leaves) {
            (*this).root = std::ptr::null_mut::<TreeNodeBase<Key, Value, MAX_KEYS>>();
            (*this).size = 0;
            return;
        }
        (*this).size = total_size as u32;
        if <SmallVector<*mut LeafNode_2<Key, Value, MAX_KEYS>, 64>>::size(leaves) == 1 {
            (*this).root = *<SmallVector<*mut LeafNode_2<Key, Value, MAX_KEYS>, 64>>::index_mut(leaves, 0)
                as *mut TreeNodeBase<Key, Value, MAX_KEYS>;
            return;
        }
        rt::object!(
            SmallVector<*mut TreeNodeBase<Key, Value, MAX_KEYS>, 64>,
            current_level =
                <SmallVector<*mut TreeNodeBase<Key, Value, MAX_KEYS>, 64>>::construct::<{ INLINE_SIZE_64 }>()
        );
        <SmallVector<*mut TreeNodeBase<Key, Value, MAX_KEYS>, 64>>::reserve(
            current_level,
            <SmallVector<*mut LeafNode_2<Key, Value, MAX_KEYS>, 64>>::size(leaves),
        );
        for l in rt::values(
            <SmallVector<*mut LeafNode_2<Key, Value, MAX_KEYS>, 64>>::begin_mut(leaves),
            <SmallVector<*mut LeafNode_2<Key, Value, MAX_KEYS>, 64>>::end_mut(leaves),
        ) {
            <SmallVector<*mut TreeNodeBase<Key, Value, MAX_KEYS>, 64>>::push_back(
                current_level,
                l as *mut TreeNodeBase<Key, Value, MAX_KEYS>,
            );
        }
        while <SmallVector<*mut TreeNodeBase<Key, Value, MAX_KEYS>, 64>>::size(current_level) > 1 {
            rt::object!(
                SmallVector<*mut TreeNodeBase<Key, Value, MAX_KEYS>, 64>,
                next_level =
                    <SmallVector<*mut TreeNodeBase<Key, Value, MAX_KEYS>, 64>>::construct::<{ INLINE_SIZE_64 }>()
            );
            let m = <SmallVector<*mut TreeNodeBase<Key, Value, MAX_KEYS>, 64>>::size(current_level);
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
                (*parent).children[0] =
                    *<SmallVector<*mut TreeNodeBase<Key, Value, MAX_KEYS>, 64>>::index_mut(current_level, idx);
                for j in 1..group_size {
                    let child = *<SmallVector<*mut TreeNodeBase<Key, Value, MAX_KEYS>, 64>>::index_mut(
                        current_level,
                        idx.wrapping_add(j),
                    );
                    *(&raw mut (*parent).children as *mut *mut TreeNodeBase<Key, Value, MAX_KEYS>).add(j) = child;
                    Self::set_key(parent, j - 1, *Self::min_key(child));
                }
                <SmallVector<*mut TreeNodeBase<Key, Value, MAX_KEYS>, 64>>::push_back(
                    next_level,
                    parent as *mut TreeNodeBase<Key, Value, MAX_KEYS>,
                );
                idx = idx.wrapping_add(group_size);
            }
            <SmallVector<*mut TreeNodeBase<Key, Value, MAX_KEYS>, 64>>::assign_move_small_vector_move::<
                { INLINE_SIZE_64 },
            >(current_level, next_level);
        }
        (*this).root = *<SmallVector<*mut TreeNodeBase<Key, Value, MAX_KEYS>, 64>>::index_mut(current_level, 0);
    }
}

#[cfg(feature = "v8")]
impl<Key: Copy, Value: Copy, const MAX_KEYS: usize, const N: usize> KnaMap<Key, Value, MAX_KEYS, N> {
    #[inline]
    pub unsafe fn new(pool: *mut KnaMapPool<Key, Value, MAX_KEYS, LeafNode<Key, Value, MAX_KEYS>, N>) -> Self {
        Self { root: std::ptr::null_mut::<TreeNodeBase<Key, Value, MAX_KEYS>>(), pool, size: 0 }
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
        (*this).root = std::ptr::null_mut::<TreeNodeBase<Key, Value, MAX_KEYS>>();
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
        KnaMapIterator::<Key, Value, MAX_KEYS>::new(<Self as FindMutableEntry<Key, Value>>::find_mutable_entry(this, k))
    }

    #[inline]
    pub unsafe fn try_emplace<T: Copy, Args0: Copy, U: Copy>(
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
    pub unsafe fn can_skip_shared_range_const_iterator_const_iterator<MergeFunc: Copy>(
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
        while KnaMapConstIterator::<Key, Value, MAX_KEYS, LeafNode<Key, Value, MAX_KEYS>, N>::ne(
            &raw const it,
            &raw const last,
        ) {
            if <Value as Empty>::empty(
                &raw const (*KnaMapConstIterator::<Key, Value, MAX_KEYS, LeafNode<Key, Value, MAX_KEYS>, N>::arrow(
                    &raw const it,
                ))
                .second,
            ) {
                return false;
            }
            KnaMapConstIterator::<Key, Value, MAX_KEYS, LeafNode<Key, Value, MAX_KEYS>, N>::inc(&raw mut it);
        }
        true
    }

    // LINT.ThenChange(maglev-known-node-aspects.cc:KnaMergeSkipShared)

    /// Tests whether a tentatively mutated copy `a` (initialized from `b`) is
    /// identical to `b`, allowing `EraseIf`, `mutate_values`, and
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
        rt::new_at(InternalNode::<Key, Value, MAX_KEYS, N>::keys_mut(node).add(i), k);
    }

    #[inline]
    pub unsafe fn min_key(mut node: *const TreeNodeBase<Key, Value, MAX_KEYS>) -> *const Key {
        while !(*node).is_leaf {
            node = (*(node as *const InternalNode<Key, Value, MAX_KEYS, N>)).children[0];
        }
        LeafNode::<Key, Value, MAX_KEYS>::key(node as *const LeafNode<Key, Value, MAX_KEYS>, 0)
    }

    #[inline]
    pub unsafe fn alloc_leaf(this: *mut Self) -> *mut LeafNode<Key, Value, MAX_KEYS> {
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
        Value: Destroy<(), (), (), 0, 0, 0>,
    {
        if node.is_null() {
            return;
        }
        (*node).ref_count = (*node).ref_count.wrapping_sub(1);
        if (*node).ref_count > 0 {
            return;
        }
        if (*node).is_leaf {
            let leaf = node as *mut LeafNode<Key, Value, MAX_KEYS>;
            let entries = LeafNode::<Key, Value, MAX_KEYS>::entries_mut(leaf);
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
        let new_leaf = Self::alloc_leaf(this);
        let count = (*old_leaf).base.num_keys as usize;
        (*new_leaf).base.num_keys = count as u16;
        let src = LeafNode::<Key, Value, MAX_KEYS>::entries_mut(old_leaf) as *const pair<Key, Value>;
        let dst = LeafNode::<Key, Value, MAX_KEYS>::entries_mut(new_leaf);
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
        let new_internal = Self::alloc_internal(this);
        let count = (*old_internal).base.num_keys as usize;
        (*new_internal).base.num_keys = count as u16;
        let src_keys = InternalNode::<Key, Value, MAX_KEYS, N>::keys_mut(old_internal) as *const Key;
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

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn insert_into_non_full_leaf_kna_map_pool<T: Copy, U: Copy>(
        leaf: *mut LeafNode<Key, Value, MAX_KEYS>,
        pos: usize,
        k: *const Key,
        args: *mut *mut KnaMapPool<T, T, MAX_KEYS, U, N>,
    ) -> *mut pair<Key, Value>
    where
        Value: NewWithZone<*mut Value, (), false, (), (), false>
            + Destroy<(), (), (), 0, 0, 0>
            + NewWithN<*mut KnaMapPool<T, T, MAX_KEYS, U, N>>
            + AssignMove<*mut Value, (), (), ()>,
    {
        let entries = LeafNode::<Key, Value, MAX_KEYS>::entries_mut(leaf);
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
            pair::<Key, Value>::with_pc_piecewise_construct_t_move::<*mut KnaMapPool<T, T, MAX_KEYS, U, N>>(
                PIECEWISE_CONSTRUCT,
                forward_as_tuple_9::<*const Key, tuple_1<*const Key>>(k),
                forward_as_tuple_move::<
                    *mut *mut KnaMapPool<T, T, MAX_KEYS, U, N>,
                    tuple_1_2<*mut *mut KnaMapPool<T, T, MAX_KEYS, U, N>>,
                    *mut KnaMapPool<T, T, MAX_KEYS, U, N>,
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
            <SmallVector<*mut LeafNode<Key, Value, MAX_KEYS>, 64>>::push_back(
                out,
                node as *mut LeafNode<Key, Value, MAX_KEYS>,
            );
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
            + Destroy<(), (), (), 0, 0, 0>
            + AssignMove<*mut Value, (), (), ()>,
    {
        if <SmallVector<*mut LeafNode<Key, Value, MAX_KEYS>, 64>>::empty(out_leaves) {
            <SmallVector<*mut LeafNode<Key, Value, MAX_KEYS>, 64>>::push_back(out_leaves, leaf);
            return;
        }
        let mut prev = *<SmallVector<*mut LeafNode<Key, Value, MAX_KEYS>, 64>>::back_mut(out_leaves);
        if (*prev).base.num_keys as usize >= M && (*leaf).base.num_keys as usize >= M {
            <SmallVector<*mut LeafNode<Key, Value, MAX_KEYS>, 64>>::push_back(out_leaves, leaf);
            return;
        }
        if (*prev).base.ref_count > 1 {
            prev = Self::unshare_leaf_2(this, prev);
            *<SmallVector<*mut LeafNode<Key, Value, MAX_KEYS>, 64>>::back_mut(out_leaves) = prev;
        }
        let prev_count = (*prev).base.num_keys as usize;
        let leaf_count = (*leaf).base.num_keys as usize;
        let total = prev_count + leaf_count;
        let prev_entries = LeafNode::<Key, Value, MAX_KEYS>::entries_mut(prev);
        if total <= MAX_KEYS {
            if (*leaf).base.ref_count == 1 {
                let leaf_entries = LeafNode::<Key, Value, MAX_KEYS>::entries_mut(leaf);
                for i in 0..leaf_count {
                    rt::new_at(
                        prev_entries.add(prev_count + i),
                        pair::<Key, Value>::new_move_pair_move::<(), false, (), (), false>(leaf_entries.add(i)),
                    );
                }
            } else {
                let leaf_entries = LeafNode::<Key, Value, MAX_KEYS>::entries_mut(leaf) as *const pair<Key, Value>;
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
        let leaf_entries = LeafNode::<Key, Value, MAX_KEYS>::entries_mut(leaf);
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
        <SmallVector<*mut LeafNode<Key, Value, MAX_KEYS>, 64>>::push_back(out_leaves, leaf);
    }

    #[inline]
    pub unsafe fn build_tree_from_leaves<const M: usize, const K: usize>(
        this: *mut Self,
        leaves: *mut SmallVector<*mut LeafNode<Key, Value, MAX_KEYS>, 64>,
        total_size: usize,
    ) where
        SmallVector<*mut TreeNodeBase<Key, Value, MAX_KEYS>, 64>: rt::Destroy,
    {
        if <SmallVector<*mut LeafNode<Key, Value, MAX_KEYS>, 64>>::empty(leaves) {
            (*this).root = std::ptr::null_mut::<TreeNodeBase<Key, Value, MAX_KEYS>>();
            (*this).size = 0;
            return;
        }
        (*this).size = total_size as u32;
        if <SmallVector<*mut LeafNode<Key, Value, MAX_KEYS>, 64>>::size(leaves) == 1 {
            (*this).root = *<SmallVector<*mut LeafNode<Key, Value, MAX_KEYS>, 64>>::index_mut(leaves, 0)
                as *mut TreeNodeBase<Key, Value, MAX_KEYS>;
            return;
        }
        rt::object!(
            SmallVector<*mut TreeNodeBase<Key, Value, MAX_KEYS>, 64>,
            current_level =
                <SmallVector<*mut TreeNodeBase<Key, Value, MAX_KEYS>, 64>>::construct::<{ INLINE_SIZE_64 }>()
        );
        <SmallVector<*mut TreeNodeBase<Key, Value, MAX_KEYS>, 64>>::reserve(
            current_level,
            <SmallVector<*mut LeafNode<Key, Value, MAX_KEYS>, 64>>::size(leaves),
        );
        for l in rt::values(
            <SmallVector<*mut LeafNode<Key, Value, MAX_KEYS>, 64>>::begin_mut(leaves),
            <SmallVector<*mut LeafNode<Key, Value, MAX_KEYS>, 64>>::end_mut(leaves),
        ) {
            <SmallVector<*mut TreeNodeBase<Key, Value, MAX_KEYS>, 64>>::push_back(
                current_level,
                l as *mut TreeNodeBase<Key, Value, MAX_KEYS>,
            );
        }
        while <SmallVector<*mut TreeNodeBase<Key, Value, MAX_KEYS>, 64>>::size(current_level) > 1 {
            rt::object!(
                SmallVector<*mut TreeNodeBase<Key, Value, MAX_KEYS>, 64>,
                next_level =
                    <SmallVector<*mut TreeNodeBase<Key, Value, MAX_KEYS>, 64>>::construct::<{ INLINE_SIZE_64 }>()
            );
            let m = <SmallVector<*mut TreeNodeBase<Key, Value, MAX_KEYS>, 64>>::size(current_level);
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
                (*parent).children[0] =
                    *<SmallVector<*mut TreeNodeBase<Key, Value, MAX_KEYS>, 64>>::index_mut(current_level, idx);
                for j in 1..group_size {
                    let child = *<SmallVector<*mut TreeNodeBase<Key, Value, MAX_KEYS>, 64>>::index_mut(
                        current_level,
                        idx.wrapping_add(j),
                    );
                    *(&raw mut (*parent).children as *mut *mut TreeNodeBase<Key, Value, MAX_KEYS>).add(j) = child;
                    Self::set_key(parent, j - 1, *Self::min_key(child));
                }
                <SmallVector<*mut TreeNodeBase<Key, Value, MAX_KEYS>, 64>>::push_back(
                    next_level,
                    parent as *mut TreeNodeBase<Key, Value, MAX_KEYS>,
                );
                idx = idx.wrapping_add(group_size);
            }
            <SmallVector<*mut TreeNodeBase<Key, Value, MAX_KEYS>, 64>>::assign_move_small_vector_move::<
                { INLINE_SIZE_64 },
            >(current_level, next_level);
        }
        (*this).root = *<SmallVector<*mut TreeNodeBase<Key, Value, MAX_KEYS>, 64>>::index_mut(current_level, 0);
    }
}

#[cfg(feature = "unittests")]
impl<Key: Copy, Value: Copy> KnaMap_2<Key, Value, 4, 5> {
    #[inline]
    pub unsafe fn new_copy(other: *const Self) -> Self {
        let this = Self { root: (*other).root, pool: (*other).pool, size: (*other).size };
        Self::add_ref(this.root);
        this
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
        let entries = LeafNode_2::<Key, Value, 4>::entries_mut(leaf);
        let count = (*leaf).base.num_keys as usize;
        if pos < count {
            rt::new_at(entries.add(count), *entries.add(count - 1));
            let mut i = count - 1;
            while i > pos {
                pair::<Key, Value>::assign_move(entries.add(i), entries.add(i - 1));
                i -= 1;
            }
        }
        let res = rt::new_at(
            entries.add(pos),
            pair::<Key, Value>::with_pc::<tuple_1<*const Key>, *const Key>(
                PIECEWISE_CONSTRUCT,
                forward_as_tuple_9::<*const Key, tuple_1<*const Key>>(k),
                forward_as_tuple(),
            ),
        );
        (*leaf).base.num_keys = (count + 1) as u16;
        res
    }
}

#[cfg(feature = "unittests")]
impl<const MAX_KEYS: usize, const N: usize> KnaMap_2<i32, i32, MAX_KEYS, N> {
    #[inline]
    pub unsafe fn assign(this: *mut Self, other: *const Self) -> *mut Self {
        if this as *const Self != other {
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
            Self::release(this, (*this).root);
            (*this).root = (*other).root;
            (*this).pool = (*other).pool;
            (*this).size = (*other).size;
            (*other).root = std::ptr::null_mut::<TreeNodeBase<i32, i32, MAX_KEYS>>();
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
    pub unsafe fn try_emplace<
        T: Copy,
        U: Copy,
        Args0: Copy,
        const M: u16,
        const K: usize,
        const L: usize,
        const N2: usize,
    >(
        this: *mut Self,
        k: *const i32,
        args: T,
    ) -> pair<KnaMapIterator<i32, i32, MAX_KEYS>, bool>
    where
        pair<i32, i32>: NewPiecewiseConstructTI32<tuple_1<*const i32>, U, *const i32, T>,
        T: ForwardAsTuple<U, Args0>,
    {
        let pair { first: ptr, second: inserted } = Self::insert_impl::<T, U, Args0, M, K, L, N2>(this, k, args);
        pair::with_u1(KnaMapIterator::<i32, i32, MAX_KEYS>::new(ptr), inserted)
    }

    #[inline]
    pub unsafe fn erase<const M: usize>(this: *mut Self, k: *const i32) -> usize
    where
        Self: EraseIf<MAX_KEYS, EraseClosure<i32, i32, MAX_KEYS>>,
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
            *(path as *mut PathEntry<i32, i32, MAX_KEYS, N>).add(depth) = PathEntry::<i32, i32, MAX_KEYS, N> {
                parent: internal,
                child_idx: idx as u16,
                _of: std::marker::PhantomData,
            };
            depth = depth.wrapping_add(1);
            curr = *(&raw mut (*internal).children as *mut *mut TreeNodeBase<i32, i32, MAX_KEYS>).add(idx);
        }
        let mut leaf = curr as *mut LeafNode_2<i32, i32, MAX_KEYS>;
        let pos = Self::lower_bound(leaf, k);
        if pos == (*leaf).base.num_keys as usize || *LeafNode_2::<i32, i32, MAX_KEYS>::key(leaf, pos) != *k {
            return 0;
        }
        if depth == 0 || (*leaf).base.num_keys as usize > M {
            if depth == 0 && (*leaf).base.num_keys == 1 {
                Self::release(this, (*this).root);
                (*this).root = std::ptr::null_mut::<TreeNodeBase<i32, i32, MAX_KEYS>>();
                (*this).size = 0;
                return 1;
            }
            leaf = Self::unshare_path_to_leaf(this, path as *mut PathEntry<i32, i32, MAX_KEYS, N>, depth, leaf);
            let entries = LeafNode_2::<i32, i32, MAX_KEYS>::entries_mut(leaf);
            let count = (*leaf).base.num_keys as usize;
            let mut i = pos;
            while i.wrapping_add(1) < count {
                pair::<i32, i32>::assign_move(entries.add(i), entries.add(i.wrapping_add(1)));
                i = i.wrapping_add(1);
            }
            (*leaf).base.num_keys = count.wrapping_sub(1) as u16;
            (*this).size = (*this).size.wrapping_sub(1);
            return 1;
        }
        <Self as EraseIf<MAX_KEYS, EraseClosure<i32, i32, MAX_KEYS>>>::erase_if(
            this,
            &mut EraseClosure::<i32, i32, MAX_KEYS> { k, _of: std::marker::PhantomData },
        )
    }

    /// Visits all entries in ascending key order, allowing `fn(const Key&,
    /// Value&)` to mutate `Value&` in place without changing keys or erasing
    /// entries. Unshares only leaves where `fn` actually modifies `val`.
    #[inline]
    pub unsafe fn mutate_values(this: *mut Self, fn_: impl Fn(i32, *mut i32) + Copy) {
        if (*this).root.is_null() {
            return;
        }
        rt::local!(path, [PathEntry<i32, i32, MAX_KEYS, N>; MAX_DEPTH]);
        Self::mutate_values_rec(
            this,
            (*this).root,
            path as *mut PathEntry<i32, i32, MAX_KEYS, N>,
            0,
            /* path_unshared= */ true,
            fn_,
        );
    }

    /// Rebuilds the map by applying `remap_key(const Key&)` to each key. If
    /// multiple keys map to the same normalized key, `combine(Value& dst, const
    /// Value& src)` merges subsequent colliding values into the first inserted
    /// value (visited in ascending original-key order).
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
        while KnaMapConstIterator::<i32, i32, MAX_KEYS, LeafNode_2<i32, i32, MAX_KEYS>, N>::ne(
            &raw const begin,
            &raw const end,
        ) {
            let parts =
                KnaMapConstIterator::<i32, i32, MAX_KEYS, LeafNode_2<i32, i32, MAX_KEYS>, N>::deref(&raw const begin);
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
        while KnaMapConstIterator::<i32, i32, MAX_KEYS, LeafNode_2<i32, i32, MAX_KEYS>, N>::ne(
            &raw const begin_2,
            &raw const end_2,
        ) {
            let parts =
                KnaMapConstIterator::<i32, i32, MAX_KEYS, LeafNode_2<i32, i32, MAX_KEYS>, N>::deref(&raw const begin_2);
            let k = &raw const (*parts).first;
            let v = &raw const (*parts).second;
            let pair { first: it, second: inserted } =
                Self::try_emplace::<*const i32, tuple_1<*const i32>, *const i32, M, K, L, N2>(
                    &raw mut remapped,
                    &remap_key(*k),
                    v,
                );
            if !inserted {
                combine(&raw mut (*it.arrow()).second, *v);
            }
            KnaMapConstIterator::<i32, i32, MAX_KEYS, LeafNode_2<i32, i32, MAX_KEYS>, N>::inc(&raw mut begin_2);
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
        compare: impl Fn(i32, i32) -> bool + Copy,
        is_empty: impl Fn(i32) -> bool + Copy,
    ) -> bool {
        if Self::is_shared_with(this, bs) {
            return true;
        }
        let mut a = Self::begin(this);
        let mut b = Self::begin(bs);
        while KnaMapConstIterator::<i32, i32, MAX_KEYS, LeafNode_2<i32, i32, MAX_KEYS>, N>::ne(
            &raw const a,
            &Self::end(this),
        ) {
            if KnaMapConstIterator::<i32, i32, MAX_KEYS, LeafNode_2<i32, i32, MAX_KEYS>, N>::ne(
                &raw const b,
                &Self::end(bs),
            ) && KnaMapConstIterator::<i32, i32, MAX_KEYS, LeafNode_2<i32, i32, MAX_KEYS>, N>::current_leaf(
                &raw const a,
            ) == KnaMapConstIterator::<i32, i32, MAX_KEYS, LeafNode_2<i32, i32, MAX_KEYS>, N>::current_leaf(
                &raw const b,
            ) && KnaMapConstIterator::<i32, i32, MAX_KEYS, LeafNode_2<i32, i32, MAX_KEYS>, N>::current_index(
                &raw const a,
            ) == KnaMapConstIterator::<i32, i32, MAX_KEYS, LeafNode_2<i32, i32, MAX_KEYS>, N>::current_index(
                &raw const b,
            ) {
                KnaMapConstIterator::<i32, i32, MAX_KEYS, LeafNode_2<i32, i32, MAX_KEYS>, N>::skip_current_leaf(
                    &raw mut a,
                );
                KnaMapConstIterator::<i32, i32, MAX_KEYS, LeafNode_2<i32, i32, MAX_KEYS>, N>::skip_current_leaf(
                    &raw mut b,
                );
                continue;
            }
            if is_empty(
                (*KnaMapConstIterator::<i32, i32, MAX_KEYS, LeafNode_2<i32, i32, MAX_KEYS>, N>::arrow(&raw const a))
                    .second,
            ) {
                KnaMapConstIterator::<i32, i32, MAX_KEYS, LeafNode_2<i32, i32, MAX_KEYS>, N>::inc(&raw mut a);
                continue;
            }
            if KnaMapConstIterator::<i32, i32, MAX_KEYS, LeafNode_2<i32, i32, MAX_KEYS>, N>::eq(
                &raw const b,
                &Self::end(bs),
            ) {
                return false;
            }
            while (*KnaMapConstIterator::<i32, i32, MAX_KEYS, LeafNode_2<i32, i32, MAX_KEYS>, N>::arrow(&raw const b))
                .first
                < (*KnaMapConstIterator::<i32, i32, MAX_KEYS, LeafNode_2<i32, i32, MAX_KEYS>, N>::arrow(&raw const a))
                    .first
            {
                KnaMapConstIterator::<i32, i32, MAX_KEYS, LeafNode_2<i32, i32, MAX_KEYS>, N>::inc(&raw mut b);
                if KnaMapConstIterator::<i32, i32, MAX_KEYS, LeafNode_2<i32, i32, MAX_KEYS>, N>::eq(
                    &raw const b,
                    &Self::end(bs),
                ) {
                    return false;
                }
            }
            if (*KnaMapConstIterator::<i32, i32, MAX_KEYS, LeafNode_2<i32, i32, MAX_KEYS>, N>::arrow(&raw const a))
                .first
                != (*KnaMapConstIterator::<i32, i32, MAX_KEYS, LeafNode_2<i32, i32, MAX_KEYS>, N>::arrow(&raw const b))
                    .first
            {
                return false;
            }
            if !compare(
                (*KnaMapConstIterator::<i32, i32, MAX_KEYS, LeafNode_2<i32, i32, MAX_KEYS>, N>::arrow(&raw const a))
                    .second,
                (*KnaMapConstIterator::<i32, i32, MAX_KEYS, LeafNode_2<i32, i32, MAX_KEYS>, N>::arrow(&raw const b))
                    .second,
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
        while KnaMapConstIterator::<i32, i32, MAX_KEYS, LeafNode_2<i32, i32, MAX_KEYS>, N>::ne(
            &raw const a,
            &Self::end(this),
        ) {
            if KnaMapConstIterator::<i32, i32, MAX_KEYS, LeafNode_2<i32, i32, MAX_KEYS>, N>::ne(
                &raw const b,
                &Self::end(bs),
            ) && KnaMapConstIterator::<i32, i32, MAX_KEYS, LeafNode_2<i32, i32, MAX_KEYS>, N>::current_leaf(
                &raw const a,
            ) == KnaMapConstIterator::<i32, i32, MAX_KEYS, LeafNode_2<i32, i32, MAX_KEYS>, N>::current_leaf(
                &raw const b,
            ) && KnaMapConstIterator::<i32, i32, MAX_KEYS, LeafNode_2<i32, i32, MAX_KEYS>, N>::current_index(
                &raw const a,
            ) == KnaMapConstIterator::<i32, i32, MAX_KEYS, LeafNode_2<i32, i32, MAX_KEYS>, N>::current_index(
                &raw const b,
            ) {
                KnaMapConstIterator::<i32, i32, MAX_KEYS, LeafNode_2<i32, i32, MAX_KEYS>, N>::skip_current_leaf(
                    &raw mut a,
                );
                KnaMapConstIterator::<i32, i32, MAX_KEYS, LeafNode_2<i32, i32, MAX_KEYS>, N>::skip_current_leaf(
                    &raw mut b,
                );
                continue;
            }
            if KnaMapConstIterator::<i32, i32, MAX_KEYS, LeafNode_2<i32, i32, MAX_KEYS>, N>::eq(
                &raw const b,
                &Self::end(bs),
            ) {
                return false;
            }
            while (*KnaMapConstIterator::<i32, i32, MAX_KEYS, LeafNode_2<i32, i32, MAX_KEYS>, N>::arrow(&raw const b))
                .first
                < (*KnaMapConstIterator::<i32, i32, MAX_KEYS, LeafNode_2<i32, i32, MAX_KEYS>, N>::arrow(&raw const a))
                    .first
            {
                KnaMapConstIterator::<i32, i32, MAX_KEYS, LeafNode_2<i32, i32, MAX_KEYS>, N>::inc(&raw mut b);
                if KnaMapConstIterator::<i32, i32, MAX_KEYS, LeafNode_2<i32, i32, MAX_KEYS>, N>::eq(
                    &raw const b,
                    &Self::end(bs),
                ) {
                    return false;
                }
            }
            if (*KnaMapConstIterator::<i32, i32, MAX_KEYS, LeafNode_2<i32, i32, MAX_KEYS>, N>::arrow(&raw const a))
                .first
                != (*KnaMapConstIterator::<i32, i32, MAX_KEYS, LeafNode_2<i32, i32, MAX_KEYS>, N>::arrow(&raw const b))
                    .first
            {
                return false;
            }
            if !(*compare).call(
                (*KnaMapConstIterator::<i32, i32, MAX_KEYS, LeafNode_2<i32, i32, MAX_KEYS>, N>::arrow(&raw const a))
                    .second,
                (*KnaMapConstIterator::<i32, i32, MAX_KEYS, LeafNode_2<i32, i32, MAX_KEYS>, N>::arrow(&raw const b))
                    .second,
            ) {
                return false;
            }
            KnaMapConstIterator::<i32, i32, MAX_KEYS, LeafNode_2<i32, i32, MAX_KEYS>, N>::inc(&raw mut a);
            KnaMapConstIterator::<i32, i32, MAX_KEYS, LeafNode_2<i32, i32, MAX_KEYS>, N>::inc(&raw mut b);
        }
        true
    }

    #[inline]
    pub unsafe fn can_skip_shared_range<Iter: Copy, T: Copy, const IS_DEFAULT_MERGE: bool>(
        first: Iter,
        last: Iter,
        merge: T,
    ) -> bool {
        IS_DEFAULT_MERGE
    }

    #[inline]
    pub unsafe fn value_equals(a: i32, b: i32) -> bool { a == b }

    #[inline]
    pub unsafe fn insert_into_non_full_leaf_i32(
        leaf: *mut LeafNode_2<i32, i32, MAX_KEYS>,
        pos: usize,
        k: *const i32,
    ) -> *mut pair<i32, i32> {
        let entries = LeafNode_2::<i32, i32, MAX_KEYS>::entries_mut(leaf);
        let count = (*leaf).base.num_keys as usize;
        if pos < count {
            rt::new_at(entries.add(count), *entries.add(count - 1));
            let mut i = count - 1;
            while i > pos {
                pair::<i32, i32>::assign_move(entries.add(i), entries.add(i - 1));
                i -= 1;
            }
        }
        let res = rt::new_at(
            entries.add(pos),
            pair::<i32, i32>::with_pc_tuple(
                PIECEWISE_CONSTRUCT,
                forward_as_tuple_9::<*const i32, tuple_1<*const i32>>(k),
                forward_as_tuple(),
            ),
        );
        (*leaf).base.num_keys = (count + 1) as u16;
        res
    }

    #[inline]
    pub unsafe fn insert_into_non_full_leaf_usize<T: Copy, U: Copy, Args0: Copy>(
        leaf: *mut LeafNode_2<i32, i32, MAX_KEYS>,
        pos: usize,
        k: *const i32,
        args: T,
    ) -> *mut pair<i32, i32>
    where
        pair<i32, i32>: NewPiecewiseConstructTI32<tuple_1<*const i32>, U, *const i32, T>,
        T: ForwardAsTuple<U, Args0>,
    {
        let entries = LeafNode_2::<i32, i32, MAX_KEYS>::entries_mut(leaf);
        let count = (*leaf).base.num_keys as usize;
        if pos < count {
            rt::new_at(entries.add(count), *entries.add(count - 1));
            let mut i = count - 1;
            while i > pos {
                pair::<i32, i32>::assign_move(entries.add(i), entries.add(i - 1));
                i -= 1;
            }
        }
        let res = rt::new_at(
            entries.add(pos),
            pair::<i32, i32>::with_pc_piecewise_construct_t::<tuple_1<*const i32>, U, *const i32, T>(
                PIECEWISE_CONSTRUCT,
                forward_as_tuple_9::<*const i32, tuple_1<*const i32>>(k),
                <T as ForwardAsTuple<U, Args0>>::forward_as_tuple(args),
            ),
        );
        (*leaf).base.num_keys = (count + 1) as u16;
        res
    }

    #[inline]
    pub unsafe fn insert_impl<
        T: Copy,
        U: Copy,
        Args0: Copy,
        const M: u16,
        const K: usize,
        const L: usize,
        const N2: usize,
    >(
        this: *mut Self,
        k: *const i32,
        args: T,
    ) -> pair<*mut pair<i32, i32>, bool>
    where
        pair<i32, i32>: NewPiecewiseConstructTI32<tuple_1<*const i32>, U, *const i32, T>,
        T: ForwardAsTuple<U, Args0>,
    {
        if (*this).root.is_null() {
            let mut leaf = Self::alloc_leaf(this);
            let res = Self::insert_into_non_full_leaf_usize::<T, U, Args0>(leaf, 0, k, args);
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
            *(path as *mut PathEntry<i32, i32, MAX_KEYS, N>).add(depth) = PathEntry::<i32, i32, MAX_KEYS, N> {
                parent: internal,
                child_idx: idx as u16,
                _of: std::marker::PhantomData,
            };
            depth = depth.wrapping_add(1);
            curr = *(&raw mut (*internal).children as *mut *mut TreeNodeBase<i32, i32, MAX_KEYS>).add(idx);
        }
        let mut leaf = curr as *mut LeafNode_2<i32, i32, MAX_KEYS>;
        let pos = Self::lower_bound(leaf, k);
        leaf = Self::unshare_path_to_leaf(this, path as *mut PathEntry<i32, i32, MAX_KEYS, N>, depth, leaf);
        if pos < (*leaf).base.num_keys as usize && *LeafNode_2::<i32, i32, MAX_KEYS>::key(leaf, pos) == *k {
            return pair::with_u1(LeafNode_2::<i32, i32, MAX_KEYS>::entries_mut(leaf).add(pos), false);
        }
        (*this).size = (*this).size.wrapping_add(1);
        if (*leaf).base.num_keys < M {
            return pair::with_u1(Self::insert_into_non_full_leaf_usize::<T, U, Args0>(leaf, pos, k, args), true);
        }
        // Split full leaf into `leaf` (left) and `right`.
        let right = Self::alloc_leaf(this);
        let left_entries = LeafNode_2::<i32, i32, MAX_KEYS>::entries_mut(leaf);
        let right_entries = LeafNode_2::<i32, i32, MAX_KEYS>::entries_mut(right);
        let inserted_ptr: *mut pair<i32, i32> = if pos <= K {
            for i in 0..K {
                rt::new_at(right_entries.add(i), *left_entries.add(K + i));
            }
            (*right).base.num_keys = K as u16;
            (*leaf).base.num_keys = K as u16;
            Self::insert_into_non_full_leaf_usize::<T, U, Args0>(leaf, pos, k, args)
        } else {
            let split = K + 1;
            let right_initial: usize = MAX_KEYS - (K + 1);
            for i in 0..right_initial {
                rt::new_at(right_entries.add(i), *left_entries.add(split + i));
            }
            (*leaf).base.num_keys = split as u16;
            (*right).base.num_keys = right_initial as u16;
            Self::insert_into_non_full_leaf_usize::<T, U, Args0>(right, pos - split, k, args)
        };
        let mut up_key = *LeafNode_2::<i32, i32, MAX_KEYS>::key(right, 0);
        let mut up_child = right as *mut TreeNodeBase<i32, i32, MAX_KEYS>;
        let mut d = (depth as i32).wrapping_sub(1);
        while d >= 0 {
            {
                let parent = (*(path as *mut PathEntry<i32, i32, MAX_KEYS, N>).offset(d as isize)).parent;
                let idx = (*(path as *mut PathEntry<i32, i32, MAX_KEYS, N>).offset(d as isize)).child_idx as usize;
                let p_count = (*parent).base.num_keys as usize;
                if p_count < MAX_KEYS {
                    let p_keys = InternalNode::<i32, i32, MAX_KEYS, N>::keys_mut(parent);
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
                let tmp_keys = launder::<*mut i32>(&raw mut (*tmp_keys_buf).0 as *mut i32);
                rt::local!(tmp_children, [*mut TreeNodeBase<i32, i32, MAX_KEYS>; N2]);
                let p_keys = InternalNode::<i32, i32, MAX_KEYS, N>::keys_mut(parent) as *const i32;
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
                    *(tmp_children as *mut *mut TreeNodeBase<i32, i32, MAX_KEYS>).add(i + 2) =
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
                    Self::set_key(right_internal, i, *tmp_keys.add(K + 1 + i));
                    *(&raw mut (*right_internal).children as *mut *mut TreeNodeBase<i32, i32, MAX_KEYS>).add(i) =
                        *(tmp_children as *mut *mut TreeNodeBase<i32, i32, MAX_KEYS>).add(K + 1 + i);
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
                        let mut temp_val = *LeafNode_2::<i32, i32, MAX_KEYS>::value(leaf, i);
                        fn_(*LeafNode_2::<i32, i32, MAX_KEYS>::key(leaf, i), &raw mut temp_val);
                        if Self::value_equals(temp_val, *LeafNode_2::<i32, i32, MAX_KEYS>::value(leaf, i)) {
                            break 'next;
                        }
                        leaf = Self::unshare_path_to_leaf(this, path, depth, leaf);
                        unshared = true;
                        *LeafNode_2::<i32, i32, MAX_KEYS>::value(leaf, i) = temp_val;
                        break 'next;
                    }
                    fn_(
                        *LeafNode_2::<i32, i32, MAX_KEYS>::key(leaf, i),
                        LeafNode_2::<i32, i32, MAX_KEYS>::value(leaf, i),
                    );
                }
                i += 1;
            }
            return;
        }
        let mut internal = curr as *mut InternalNode<i32, i32, MAX_KEYS, N>;
        let count = (*internal).base.num_keys as usize;
        let mut i: usize = 0;
        while i <= count {
            *path.add(depth) = PathEntry::<i32, i32, MAX_KEYS, N> {
                parent: internal,
                child_idx: i as u16,
                _of: std::marker::PhantomData,
            };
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

#[cfg(feature = "v8")]
impl<Key: Copy, Value: Copy> KnaMap<Key, Value, 8, 9> {
    #[inline]
    pub unsafe fn assign(this: *mut Self, other: *const Self) -> *mut Self
    where
        Self: Release<Key, Value, 8>,
    {
        if this as *const Self != other {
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
            Self::release(this, (*this).root);
            (*this).root = (*other).root;
            (*this).pool = (*other).pool;
            (*this).size = (*other).size;
            (*other).root = std::ptr::null_mut::<TreeNodeBase<Key, Value>>();
            (*other).size = 0;
        }
        this
    }

    #[inline]
    pub unsafe fn empty(this: *const Self) -> bool { (*this).size == 0 }

    #[inline]
    pub unsafe fn emplace_k<T: Copy, Args0: Copy, U: Copy>(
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
    pub unsafe fn emplace<T: Copy>(
        this: *mut Self,
        entry: *const pair<Key, Value>,
    ) -> pair<KnaMapIterator<Key, Value>, bool>
    where
        Self: InsertImplValueNodeWithArgs<Key, *const Value, Value, *const Value, T>,
    {
        let pair { first: ptr, second: inserted } =
            <Self as InsertImplValueNodeWithArgs<Key, *const Value, Value, *const Value, T>>::insert_impl(
                this,
                &raw const (*entry).first,
                &raw const (*entry).second,
            );
        pair::with_u1(<KnaMapIterator<Key, Value>>::new(ptr), inserted)
    }

    #[inline]
    pub unsafe fn mutate_values<T: Copy>(this: *mut Self, fn_: *mut T)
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
    pub unsafe fn can_skip_shared_range<Iter: Copy, T: Copy, const NEVER_KEEP_LHS_ONLY: bool>(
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
        let new_leaf = Self::alloc_leaf(this);
        let count = (*old_leaf).base.num_keys as usize;
        (*new_leaf).base.num_keys = count as u16;
        let src = <LeafNode<Key, Value>>::entries_mut(old_leaf) as *const pair<Key, Value>;
        let dst = <LeafNode<Key, Value>>::entries_mut(new_leaf);
        for i in 0..count {
            rt::new_at(dst.add(i), *src.add(i));
        }
        (*old_leaf).base.ref_count = (*old_leaf).base.ref_count.wrapping_sub(1);
        new_leaf
    }

    #[inline]
    pub unsafe fn insert_into_non_full_leaf<T: Copy, U: Copy, Args0: Copy>(
        leaf: *mut LeafNode<Key, Value>,
        pos: usize,
        k: *const Key,
        args: T,
    ) -> *mut pair<Key, Value>
    where
        pair<Key, Value>: NewPiecewiseConstructTI32<tuple_1<*const Key>, U, *const Key, T>,
        T: ForwardAsTuple<U, Args0>,
    {
        let entries = <LeafNode<Key, Value>>::entries_mut(leaf);
        let count = (*leaf).base.num_keys as usize;
        if pos < count {
            rt::new_at(entries.add(count), *entries.add(count - 1));
            let mut i = count - 1;
            while i > pos {
                pair::<Key, Value>::assign_move(entries.add(i), entries.add(i - 1));
                i -= 1;
            }
        }
        let res = rt::new_at(
            entries.add(pos),
            pair::<Key, Value>::with_pc_piecewise_construct_t::<tuple_1<*const Key>, U, *const Key, T>(
                PIECEWISE_CONSTRUCT,
                forward_as_tuple_9::<*const Key, tuple_1<*const Key>>(k),
                <T as ForwardAsTuple<U, Args0>>::forward_as_tuple(args),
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
        if <SmallVector<*mut LeafNode<Key, Value>, 64>>::empty(out_leaves) {
            <SmallVector<*mut LeafNode<Key, Value>, 64>>::push_back(out_leaves, leaf);
            return;
        }
        let mut prev = *<SmallVector<*mut LeafNode<Key, Value>, 64>>::back_mut(out_leaves);
        if (*prev).base.num_keys as usize >= MIN_KEYS && (*leaf).base.num_keys as usize >= MIN_KEYS {
            <SmallVector<*mut LeafNode<Key, Value>, 64>>::push_back(out_leaves, leaf);
            return;
        }
        if (*prev).base.ref_count > 1 {
            prev = Self::unshare_leaf(this, prev);
            *<SmallVector<*mut LeafNode<Key, Value>, 64>>::back_mut(out_leaves) = prev;
        }
        let prev_count = (*prev).base.num_keys as usize;
        let leaf_count = (*leaf).base.num_keys as usize;
        let total = prev_count + leaf_count;
        let prev_entries = <LeafNode<Key, Value>>::entries_mut(prev);
        if total <= 8 {
            if (*leaf).base.ref_count == 1 {
                let leaf_entries = <LeafNode<Key, Value>>::entries_mut(leaf);
                for i in 0..leaf_count {
                    rt::new_at(prev_entries.add(prev_count + i), *leaf_entries.add(i));
                }
            } else {
                let leaf_entries = <LeafNode<Key, Value>>::entries_mut(leaf) as *const pair<Key, Value>;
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
        let leaf_entries = <LeafNode<Key, Value>>::entries_mut(leaf);
        let target_prev = total / 2;
        if prev_count < target_prev {
            let move_count = target_prev.wrapping_sub(prev_count);
            for i in 0..move_count {
                rt::new_at(prev_entries.add(prev_count.wrapping_add(i)), *leaf_entries.add(i));
            }
            for i in 0..leaf_count.wrapping_sub(move_count) {
                pair::<Key, Value>::assign_move(leaf_entries.add(i), leaf_entries.add(move_count.wrapping_add(i)));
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
                    pair::<Key, Value>::assign_move(leaf_entries.add(dst_idx), leaf_entries.add(src_idx));
                }
                i -= 1;
            }
            for i in 0..move_count {
                if i >= leaf_count {
                    rt::new_at(leaf_entries.add(i), *prev_entries.add(target_prev.wrapping_add(i)));
                } else {
                    pair::<Key, Value>::assign_move(leaf_entries.add(i), prev_entries.add(target_prev + i));
                }
            }
            (*prev).base.num_keys = target_prev as u16;
            (*leaf).base.num_keys = leaf_count.wrapping_add(move_count) as u16;
        }
        <SmallVector<*mut LeafNode<Key, Value>, 64>>::push_back(out_leaves, leaf);
    }
}

#[cfg(feature = "v8")]
impl<Key: Copy> KnaMap<Key, *mut ValueNode, 8, 9> {
    #[inline]
    pub unsafe fn index(this: *mut Self, k: *const Key) -> *mut *mut ValueNode
    where
        Self: InsertImplValueNode<Key, *mut ValueNode>,
    {
        &raw mut (*<Self as InsertImplValueNode<Key, *mut ValueNode>>::insert_impl(this, k).first).second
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
        Key: AssignMove<*mut Key, (), (), ()>,
    {
        let entries = <LeafNode<Key, *mut ValueNode>>::entries_mut(leaf);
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
            pair::<Key, *mut ValueNode>::with_pc_piecewise_construct_t::<
                tuple_1<*const Key>,
                tuple_1<*const *mut ValueNode>,
                *const Key,
                *const *mut ValueNode,
            >(
                PIECEWISE_CONSTRUCT,
                forward_as_tuple_9::<*const Key, tuple_1<*const Key>>(k),
                forward_as_tuple_9::<*const *mut ValueNode, tuple_1<*const *mut ValueNode>>(args),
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
                        let mut temp_val = *<LeafNode<Key, *mut ValueNode>>::value(leaf, i);
                        RemapPropertyAndContextNodesClosure::call::<Key>(
                            fn_,
                            <LeafNode<Key, *mut ValueNode>>::key(leaf, i),
                            &raw mut temp_val,
                        );
                        if Self::value_equals(temp_val, *<LeafNode<Key, *mut ValueNode>>::value(leaf, i)) {
                            break 'next;
                        }
                        leaf = Self::unshare_path_to_leaf(this, path, depth, leaf);
                        unshared = true;
                        *<LeafNode<Key, *mut ValueNode>>::value(leaf, i) = temp_val;
                        break 'next;
                    }
                    RemapPropertyAndContextNodesClosure::call::<Key>(
                        fn_,
                        <LeafNode<Key, *mut ValueNode>>::key(leaf, i),
                        <LeafNode<Key, *mut ValueNode>>::value(leaf, i),
                    );
                }
                i += 1;
            }
            return;
        }
        let mut internal = curr as *mut InternalNode<Key, *mut ValueNode, 8, 9>;
        let count = (*internal).base.num_keys as usize;
        let mut i: usize = 0;
        while i <= count {
            *path.add(depth) = PathEntry::<Key, *mut ValueNode, 8, 9> {
                parent: internal,
                child_idx: i as u16,
                _of: std::marker::PhantomData,
            };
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
        Key: AssignMove<*mut Key, (), (), ()>,
    {
        if <SmallVector<*mut LeafNode<Key, *mut ValueNode>, 64>>::empty(out_leaves) {
            <SmallVector<*mut LeafNode<Key, *mut ValueNode>, 64>>::push_back(out_leaves, leaf);
            return;
        }
        let mut prev = *<SmallVector<*mut LeafNode<Key, *mut ValueNode>, 64>>::back_mut(out_leaves);
        if (*prev).base.num_keys as usize >= MIN_KEYS && (*leaf).base.num_keys as usize >= MIN_KEYS {
            <SmallVector<*mut LeafNode<Key, *mut ValueNode>, 64>>::push_back(out_leaves, leaf);
            return;
        }
        if (*prev).base.ref_count > 1 {
            prev = Self::unshare_leaf(this, prev);
            *<SmallVector<*mut LeafNode<Key, *mut ValueNode>, 64>>::back_mut(out_leaves) = prev;
        }
        let prev_count = (*prev).base.num_keys as usize;
        let leaf_count = (*leaf).base.num_keys as usize;
        let total = prev_count + leaf_count;
        let prev_entries = <LeafNode<Key, *mut ValueNode>>::entries_mut(prev);
        if total <= 8 {
            if (*leaf).base.ref_count == 1 {
                let leaf_entries = <LeafNode<Key, *mut ValueNode>>::entries_mut(leaf);
                for i in 0..leaf_count {
                    rt::new_at(prev_entries.add(prev_count + i), *leaf_entries.add(i));
                }
            } else {
                let leaf_entries =
                    <LeafNode<Key, *mut ValueNode>>::entries_mut(leaf) as *const pair<Key, *mut ValueNode>;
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
        let leaf_entries = <LeafNode<Key, *mut ValueNode>>::entries_mut(leaf);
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
        <SmallVector<*mut LeafNode<Key, *mut ValueNode>, 64>>::push_back(out_leaves, leaf);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EraseClosure<Key, Value, const MAX_KEYS: usize = 8> {
    pub k: *const Key,
    pub _of: std::marker::PhantomData<Value>,
}

impl<const MAX_KEYS: usize> EraseClosure<i32, i32, MAX_KEYS> {
    #[inline]
    pub unsafe fn call(this: *const Self, key: i32, p2: *const i32) -> bool { key == *(*this).k }
}

#[cfg(feature = "v8")]
impl KnaMapPropertyKey {
    #[inline]
    pub unsafe fn mutate_values_closure(
        this: *mut Self,
        fn_: impl Fn(PropertyKey, *mut KnaMap<*mut ValueNode, *mut ValueNode, 8, 9>) + Copy,
    ) {
        if (*this).root.is_null() {
            return;
        }
        rt::local!(path, [PathEntryPropertyKey; MAX_DEPTH]);
        Self::mutate_values_rec(
            this,
            (*this).root,
            path as *mut PathEntryPropertyKey,
            0,
            /* path_unshared= */ true,
            fn_,
        );
    }

    /// Visits entries in ascending key order, erasing those for which
    /// `pred(const Key&, Value&)` returns true. `pred` may mutate `Value&` in
    /// place for surviving entries. Preserves shared leaves when no entry in a
    /// leaf is erased or modified.
    #[inline]
    pub unsafe fn erase_if<Pred: Copy>(this: *mut Self, pred: *mut Pred) -> usize
    where
        Pred: CallWithK<PropertyKey, KnaMap<*mut ValueNode, *mut ValueNode, 8, 9>>,
    {
        if (*this).root.is_null() {
            return 0;
        }
        let process_leaf = KnaMapEraseIfClosure::<PropertyKey, KnaMap<*mut ValueNode, *mut ValueNode, 8, 9>, 8, Pred> {
            pred,
            _of: std::marker::PhantomData,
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
                (*this).root = std::ptr::null_mut::<TreeNodeBasePropertyKey>();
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
                for l in rt::values(
                    <SmallVector<*mut LeafNodePropertyKey, 64>>::begin_mut(old_leaves),
                    <SmallVector<*mut LeafNodePropertyKey, 64>>::end_mut(old_leaves),
                ) {
                    Self::add_ref(l as *mut TreeNodeBasePropertyKey);
                }
                Self::release_2(this, (*this).root);
                (*this).root = std::ptr::null_mut::<TreeNodeBasePropertyKey>();
                <SmallVector<*mut LeafNodePropertyKey, 64>>::reserve(
                    out_leaves,
                    <SmallVector<*mut LeafNodePropertyKey, 64>>::size(old_leaves),
                );
                let mut j: usize = 0;
                while j < *leaf_idx {
                    <SmallVector<*mut LeafNodePropertyKey, 64>>::push_back(
                        out_leaves,
                        *<SmallVector<*mut LeafNodePropertyKey, 64>>::index_mut(old_leaves, j),
                    );
                    j += 1;
                }
            }
        };
        let old_total_size = (*this).size as usize;
        let mut new_total_size: usize = 0;
        while leaf_idx < <SmallVector<*mut LeafNodePropertyKey, 64>>::size(old_leaves) {
            'next: {
                let mut leaf = *<SmallVector<*mut LeafNodePropertyKey, 64>>::index_mut(old_leaves, leaf_idx);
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

    /// Destructively merges `rhs` into `*this` in ascending key order (`rhs` must
    /// be a distinct `KnaMap` instance):
    /// - Keys in both maps: `merge(const Key&, Value& lhs, const Value& rhs)` may
    ///   mutate `lhs` and returns true to keep the entry, or false to erase it.
    ///   For `Value == ValueNode*`, if `merge` returns false and either value is
    ///   an Identity wrapper, `lhs` is updated to `lhs->unwrap_identities()` and
    ///   `merge` is retried with the unwrapped values. When `KeepLhsOnlyFunc` is
    ///   `NeverKeepLhsOnly`, `can_skip_shared_range` skips shared roots and leaves
    ///   once value-type-specific survival and side-effect invariants are met.
    /// - Keys only in `*this`: `keep_lhs_only(const Key&, Value& lhs)` may mutate
    ///   `lhs` and returns true to keep the entry, or false to erase it.
    /// - Keys only in `rhs`: dropped.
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
        if (*this).root.is_null() {
            return;
        }
        if (*rhs).root.is_null() {
            Self::clear(this);
            return;
        }
        if Self::is_shared_with(this, rhs)
            && Self::can_skip_shared_range_const_iterator_const_iterator::<T>(Self::begin(this), Self::end(this), merge)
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
            _of: std::marker::PhantomData,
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
            _of: std::marker::PhantomData,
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
                (*this).root = std::ptr::null_mut::<TreeNodeBasePropertyKey>();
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
                for l in rt::values(
                    <SmallVector<*mut LeafNodePropertyKey, 64>>::begin_mut(old_leaves),
                    <SmallVector<*mut LeafNodePropertyKey, 64>>::end_mut(old_leaves),
                ) {
                    Self::add_ref(l as *mut TreeNodeBasePropertyKey);
                }
                Self::release_2(this, (*this).root);
                (*this).root = std::ptr::null_mut::<TreeNodeBasePropertyKey>();
                <SmallVector<*mut LeafNodePropertyKey, 64>>::reserve(
                    out_leaves,
                    <SmallVector<*mut LeafNodePropertyKey, 64>>::size(old_leaves),
                );
                let mut j: usize = 0;
                while j < *leaf_idx {
                    <SmallVector<*mut LeafNodePropertyKey, 64>>::push_back(
                        out_leaves,
                        *<SmallVector<*mut LeafNodePropertyKey, 64>>::index_mut(old_leaves, j),
                    );
                    j += 1;
                }
            }
        };
        let mut new_total_size: usize = 0;
        while leaf_idx < <SmallVector<*mut LeafNodePropertyKey, 64>>::size(old_leaves) {
            'next: {
                let mut leaf = *<SmallVector<*mut LeafNodePropertyKey, 64>>::index_mut(old_leaves, leaf_idx);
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
                    && Self::can_skip_shared_range_pair_ptr::<T>(
                        LeafNodePropertyKey::entries_mut(leaf),
                        LeafNodePropertyKey::entries_mut(leaf).add(old_count),
                        merge,
                    )
                {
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
                            temp_val = KnaMap::<*mut ValueNode, *mut ValueNode, 8, 9>::new_copy(
                                LeafNodePropertyKey::value(leaf, i)
                            )
                        );
                        fn_(*LeafNodePropertyKey::key(leaf, i), &raw mut temp_val);
                        if Self::value_equals_kna_map(&raw const temp_val, LeafNodePropertyKey::value(leaf, i)) {
                            break 'next;
                        }
                        leaf = Self::unshare_path_to_leaf(this, path, depth, leaf);
                        unshared = true;
                        KnaMap::<*mut ValueNode, *mut ValueNode, 8, 9>::assign_move(
                            LeafNodePropertyKey::value(leaf, i),
                            &raw mut temp_val,
                        );
                        break 'next;
                    }
                    fn_(*LeafNodePropertyKey::key(leaf, i), LeafNodePropertyKey::value(leaf, i));
                }
                i += 1;
            }
            return;
        }
        let mut internal = curr as *mut InternalNodePropertyKey;
        let count = (*internal).base.num_keys as usize;
        let mut i: usize = 0;
        while i <= count {
            *path.add(depth) =
                PathEntryPropertyKey { parent: internal, child_idx: i as u16, _of: std::marker::PhantomData };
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

#[cfg(feature = "v8")]
impl KnaMap<*mut ValueNode, NodeInfo, 8, 9> {
    #[inline]
    pub unsafe fn mutate_values_closure(this: *mut Self, fn_: impl Fn(*mut ValueNode, *mut NodeInfo) + Copy) {
        if (*this).root.is_null() {
            return;
        }
        rt::local!(path, [PathEntry<*mut ValueNode, NodeInfo, 8, 9>; MAX_DEPTH]);
        Self::mutate_values_rec(
            this,
            (*this).root,
            path as *mut PathEntry<*mut ValueNode, NodeInfo, 8, 9>,
            0,
            /* path_unshared= */ true,
            fn_,
        );
    }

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
                        let mut temp_val = *<LeafNode<*mut ValueNode, NodeInfo>>::value(leaf, i);
                        fn_(*<LeafNode<*mut ValueNode, NodeInfo>>::key(leaf, i), &raw mut temp_val);
                        if KnaMap::<*mut ValueNode, NodeInfo, 8, 9>::value_equals(
                            &raw const temp_val,
                            <LeafNode<*mut ValueNode, NodeInfo>>::value(leaf, i),
                        ) {
                            break 'next;
                        }
                        leaf = Self::unshare_path_to_leaf(this, path, depth, leaf);
                        unshared = true;
                        *<LeafNode<*mut ValueNode, NodeInfo>>::value(leaf, i) = temp_val;
                        break 'next;
                    }
                    fn_(
                        *<LeafNode<*mut ValueNode, NodeInfo>>::key(leaf, i),
                        <LeafNode<*mut ValueNode, NodeInfo>>::value(leaf, i),
                    );
                }
                i += 1;
            }
            return;
        }
        let mut internal = curr as *mut InternalNode<*mut ValueNode, NodeInfo, 8, 9>;
        let count = (*internal).base.num_keys as usize;
        let mut i: usize = 0;
        while i <= count {
            *path.add(depth) = PathEntry::<*mut ValueNode, NodeInfo, 8, 9> {
                parent: internal,
                child_idx: i as u16,
                _of: std::marker::PhantomData,
            };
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

#[cfg(feature = "v8")]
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
                Self::try_emplace::<*const *mut ValueNode, *const *mut ValueNode, ()>(
                    &raw mut remapped,
                    &remap_key(*k),
                    v,
                );
            if !inserted {
                combine(&raw mut (*it.arrow()).second, *v);
            }
            KnaMapConstIteratorValueNodePair::inc(&raw mut begin_2);
        }
        Self::assign_move(this, &raw mut remapped);
    }

    #[inline]
    pub unsafe fn remap_keys(
        this: *mut Self,
        remap_key: impl Fn(pair<*mut ValueNode, *mut ValueNode>) -> pair<*mut ValueNode, *mut ValueNode> + Copy,
    ) {
        Self::remap_keys_with_combine(this, remap_key, |dst: *mut *mut ValueNode, src: *mut ValueNode| {
            *dst = src;
        });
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
            *(path as *mut PathEntryValueNode).add(depth) =
                PathEntryValueNode { parent: internal, child_idx: idx as u16, _of: std::marker::PhantomData };
            depth = depth.wrapping_add(1);
            curr = *(&raw mut (*internal).children
                as *mut *mut TreeNodeBase<pair<*mut ValueNode, *mut ValueNode>, *mut ValueNode>)
                .add(idx);
        }
        let mut leaf = curr as *mut LeafNode<pair<*mut ValueNode, *mut ValueNode>, *mut ValueNode>;
        let pos = KnaMapValueNode::lower_bound(leaf, k);
        leaf = Self::unshare_path_to_leaf(this, path as *mut PathEntryValueNode, depth, leaf);
        if pos < (*leaf).base.num_keys as usize
            && eq_value_node(*<LeafNode<pair<*mut ValueNode, *mut ValueNode>, *mut ValueNode>>::key(leaf, pos), *k)
        {
            return PairValueNodePair::with_u1(
                <LeafNode<pair<*mut ValueNode, *mut ValueNode>, *mut ValueNode>>::entries_mut(leaf).add(pos),
                false,
            );
        }
        (*this).size = (*this).size.wrapping_add(1);
        if (*leaf).base.num_keys < 8 {
            return PairValueNodePair::with_u1(<Self as InsertIntoNonFullLeafValueNodePair<pair<*mut ValueNode, *mut ValueNode>, Args0>>::insert_into_non_full_leaf(leaf, pos, k, args), true);
        }
        // Split full leaf into `leaf` (left) and `right`.
        let right = Self::alloc_leaf(this);
        let left_entries = <LeafNode<pair<*mut ValueNode, *mut ValueNode>, *mut ValueNode>>::entries_mut(leaf);
        let right_entries = <LeafNode<pair<*mut ValueNode, *mut ValueNode>, *mut ValueNode>>::entries_mut(right);
        let inserted_ptr: *mut pair<pair<*mut ValueNode, *mut ValueNode>, *mut ValueNode> = if pos <= MIN_KEYS {
            for i in 0..MIN_KEYS {
                rt::new_at(right_entries.add(i), *left_entries.add(MIN_KEYS + i));
            }
            (*right).base.num_keys = MIN_KEYS as u16;
            (*leaf).base.num_keys = MIN_KEYS as u16;
            <Self as InsertIntoNonFullLeafValueNodePair<pair<*mut ValueNode, *mut ValueNode>, Args0>>::insert_into_non_full_leaf(leaf, pos, k, args)
        } else {
            let split = MIN_KEYS + 1;
            let right_initial: usize = 8 - (MIN_KEYS + 1);
            for i in 0..right_initial {
                rt::new_at(right_entries.add(i), *left_entries.add(split + i));
            }
            (*leaf).base.num_keys = split as u16;
            (*right).base.num_keys = right_initial as u16;
            <Self as InsertIntoNonFullLeafValueNodePair<pair<*mut ValueNode, *mut ValueNode>, Args0>>::insert_into_non_full_leaf(right, pos - split, k, args)
        };
        let mut up_key = *<LeafNode<pair<*mut ValueNode, *mut ValueNode>, *mut ValueNode>>::key(right, 0);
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
                let tmp_keys = launder::<*mut pair<*mut ValueNode, *mut ValueNode>>(
                    &raw mut (*tmp_keys_buf).0 as *mut pair<*mut ValueNode, *mut ValueNode>,
                );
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
                        .add(i + 2) = *(&raw mut (*parent).children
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
                    Self::set_key(right_internal, i, *tmp_keys.add(MIN_KEYS + 1 + i));
                    *(&raw mut (*right_internal).children
                        as *mut *mut TreeNodeBase<pair<*mut ValueNode, *mut ValueNode>, *mut ValueNode>)
                        .add(i) = *(tmp_children
                        as *mut *mut TreeNodeBase<pair<*mut ValueNode, *mut ValueNode>, *mut ValueNode>)
                        .add(MIN_KEYS + 1 + i);
                }
                (*right_internal).children[MIN_KEYS] = (*tmp_children)[8 + 1];
                pair::<*mut ValueNode, *mut ValueNode>::assign(&raw mut up_key, tmp_keys.add(MIN_KEYS));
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

#[cfg(feature = "v8")]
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
            let pair { first: it, second: inserted } = Self::try_emplace::<
                *const *mut ValueNode,
                *const *mut ValueNode,
                (),
            >(&raw mut remapped, &remap_key(k), v);
            if !inserted {
                combine(&raw mut (*it.arrow()).second, *v);
            }
            KnaMapConstIteratorValueNodeTuple::inc(&raw mut begin_2);
        }
        Self::assign_move(this, &raw mut remapped);
    }

    #[inline]
    pub unsafe fn remap_keys(this: *mut Self, remap_key: impl Fn(*const TupleValueNode) -> TupleValueNode + Copy) {
        Self::remap_keys_with_combine(this, remap_key, |dst: *mut *mut ValueNode, src: *mut ValueNode| {
            *dst = src;
        });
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
        if (*this).root.is_null() {
            return;
        }
        if (*rhs).root.is_null() {
            Self::clear(this);
            return;
        }
        if Self::is_shared_with(this, rhs)
            && Self::can_skip_shared_range::<KnaMapConstIteratorValueNodeTuple, *mut MergeFunc, true>(
                Self::begin(this),
                Self::end(this),
                merge,
            )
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
            _of: std::marker::PhantomData,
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
            _of: std::marker::PhantomData,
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
                (*this).root = std::ptr::null_mut::<TreeNodeBase<TupleValueNode, *mut ValueNode>>();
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
                for l in rt::values(
                    <SmallVector<*mut LeafNode<TupleValueNode, *mut ValueNode>, 64>>::begin_mut(old_leaves),
                    <SmallVector<*mut LeafNode<TupleValueNode, *mut ValueNode>, 64>>::end_mut(old_leaves),
                ) {
                    Self::add_ref(l as *mut TreeNodeBase<TupleValueNode, *mut ValueNode>);
                }
                Self::release(this, (*this).root);
                (*this).root = std::ptr::null_mut::<TreeNodeBase<TupleValueNode, *mut ValueNode>>();
                <SmallVector<*mut LeafNode<TupleValueNode, *mut ValueNode>, 64>>::reserve(
                    out_leaves,
                    <SmallVector<*mut LeafNode<TupleValueNode, *mut ValueNode>, 64>>::size(old_leaves),
                );
                let mut j: usize = 0;
                while j < *leaf_idx {
                    <SmallVector<*mut LeafNode<TupleValueNode, *mut ValueNode>, 64>>::push_back(
                        out_leaves,
                        *<SmallVector<*mut LeafNode<TupleValueNode, *mut ValueNode>, 64>>::index_mut(old_leaves, j),
                    );
                    j += 1;
                }
            }
        };
        let mut new_total_size: usize = 0;
        while leaf_idx < <SmallVector<*mut LeafNode<TupleValueNode, *mut ValueNode>, 64>>::size(old_leaves) {
            'next: {
                let mut leaf =
                    *<SmallVector<*mut LeafNode<TupleValueNode, *mut ValueNode>, 64>>::index_mut(old_leaves, leaf_idx);
                let old_count = (*leaf).base.num_keys as usize;
                let first_k = <LeafNode<TupleValueNode, *mut ValueNode>>::key(leaf, 0);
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
                    && Self::can_skip_shared_range::<*mut pair<TupleValueNode, *mut ValueNode>, *mut MergeFunc, true>(
                        <LeafNode<TupleValueNode, *mut ValueNode>>::entries_mut(leaf),
                        <LeafNode<TupleValueNode, *mut ValueNode>>::entries_mut(leaf).add(old_count),
                        merge,
                    )
                {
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

#[cfg(feature = "v8")]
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
                Self::try_emplace::<*const *mut ValueNode, *const *mut ValueNode, tuple_1<*const *mut ValueNode>>(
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
    pub unsafe fn remap_keys<T: Copy>(this: *mut Self, remap_key: *mut T)
    where
        T: Call,
    {
        Self::remap_keys_with_combine::<T>(this, remap_key, |dst: *mut *mut ValueNode, src: *mut ValueNode| {
            *dst = src;
        });
    }

    #[inline]
    pub unsafe fn erase_if<Pred: Copy>(this: *mut Self, pred: *mut Pred) -> usize
    where
        Pred: CallWithK<*mut ValueNode, *mut ValueNode>,
    {
        if (*this).root.is_null() {
            return 0;
        }
        let process_leaf =
            KnaMapEraseIfClosure::<*mut ValueNode, *mut ValueNode, 8, Pred> { pred, _of: std::marker::PhantomData };
        if (*(*this).root).is_leaf {
            let mut leaf = (*this).root as *mut LeafNode<*mut ValueNode, *mut ValueNode>;
            let old_count = (*leaf).base.num_keys as usize;
            let write_idx = KnaMapEraseIfClosure::<*mut ValueNode, *mut ValueNode, 8, Pred>::call(
                &raw const process_leaf,
                &raw mut leaf,
                (*leaf).base.ref_count == 1,
                move |l: *mut *mut LeafNode<*mut ValueNode, *mut ValueNode>| {
                    *l = Self::unshare_leaf(this, *l);
                    (*this).root = *l as *mut TreeNodeBase<*mut ValueNode, *mut ValueNode>;
                },
            );
            let erased = old_count.wrapping_sub(write_idx);
            if erased == 0 {
                return 0;
            }
            if write_idx == 0 {
                Self::release(this, (*this).root);
                (*this).root = std::ptr::null_mut::<TreeNodeBase<*mut ValueNode, *mut ValueNode>>();
                (*this).size = 0;
                return erased;
            }
            (*leaf).base.num_keys = write_idx as u16;
            (*this).size = (*this).size.wrapping_sub(erased as u32);
            return erased;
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
                for l in rt::values(
                    <SmallVector<*mut LeafNode<*mut ValueNode, *mut ValueNode>, 64>>::begin_mut(old_leaves),
                    <SmallVector<*mut LeafNode<*mut ValueNode, *mut ValueNode>, 64>>::end_mut(old_leaves),
                ) {
                    Self::add_ref(l as *mut TreeNodeBase<*mut ValueNode, *mut ValueNode>);
                }
                Self::release(this, (*this).root);
                (*this).root = std::ptr::null_mut::<TreeNodeBase<*mut ValueNode, *mut ValueNode>>();
                <SmallVector<*mut LeafNode<*mut ValueNode, *mut ValueNode>, 64>>::reserve(
                    out_leaves,
                    <SmallVector<*mut LeafNode<*mut ValueNode, *mut ValueNode>, 64>>::size(old_leaves),
                );
                let mut j: usize = 0;
                while j < *leaf_idx {
                    <SmallVector<*mut LeafNode<*mut ValueNode, *mut ValueNode>, 64>>::push_back(
                        out_leaves,
                        *<SmallVector<*mut LeafNode<*mut ValueNode, *mut ValueNode>, 64>>::index_mut(old_leaves, j),
                    );
                    j += 1;
                }
            }
        };
        let old_total_size = (*this).size as usize;
        let mut new_total_size: usize = 0;
        while leaf_idx < <SmallVector<*mut LeafNode<*mut ValueNode, *mut ValueNode>, 64>>::size(old_leaves) {
            'next: {
                let mut leaf =
                    *<SmallVector<*mut LeafNode<*mut ValueNode, *mut ValueNode>, 64>>::index_mut(old_leaves, leaf_idx);
                let old_count = (*leaf).base.num_keys as usize;
                let write_idx = KnaMapEraseIfClosure::<*mut ValueNode, *mut ValueNode, 8, Pred>::call(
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
            return 0;
        }
        Self::build_tree_from_leaves::<{ MAX_CHILDREN }, { MIN_KEYS }>(this, out_leaves, new_total_size);
        old_total_size.wrapping_sub(new_total_size)
    }

    #[inline]
    pub unsafe fn erase_if_2<Pred: Copy>(this: *mut Self, pred: *mut Pred) -> usize
    where
        Pred: CallWithObj,
    {
        if (*this).root.is_null() {
            return 0;
        }
        let process_leaf =
            KnaMapEraseIfClosure::<*mut ValueNode, *mut ValueNode, 8, Pred> { pred, _of: std::marker::PhantomData };
        if (*(*this).root).is_leaf {
            let mut leaf = (*this).root as *mut LeafNode<*mut ValueNode, *mut ValueNode>;
            let old_count = (*leaf).base.num_keys as usize;
            let write_idx = KnaMapEraseIfClosure::<*mut ValueNode, *mut ValueNode, 8, Pred>::call_2(
                &raw const process_leaf,
                &raw mut leaf,
                (*leaf).base.ref_count == 1,
                move |l: *mut *mut LeafNode<*mut ValueNode, *mut ValueNode>| {
                    *l = Self::unshare_leaf(this, *l);
                    (*this).root = *l as *mut TreeNodeBase<*mut ValueNode, *mut ValueNode>;
                },
            );
            let erased = old_count.wrapping_sub(write_idx);
            if erased == 0 {
                return 0;
            }
            if write_idx == 0 {
                Self::release(this, (*this).root);
                (*this).root = std::ptr::null_mut::<TreeNodeBase<*mut ValueNode, *mut ValueNode>>();
                (*this).size = 0;
                return erased;
            }
            (*leaf).base.num_keys = write_idx as u16;
            (*this).size = (*this).size.wrapping_sub(erased as u32);
            return erased;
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
                for l in rt::values(
                    <SmallVector<*mut LeafNode<*mut ValueNode, *mut ValueNode>, 64>>::begin_mut(old_leaves),
                    <SmallVector<*mut LeafNode<*mut ValueNode, *mut ValueNode>, 64>>::end_mut(old_leaves),
                ) {
                    Self::add_ref(l as *mut TreeNodeBase<*mut ValueNode, *mut ValueNode>);
                }
                Self::release(this, (*this).root);
                (*this).root = std::ptr::null_mut::<TreeNodeBase<*mut ValueNode, *mut ValueNode>>();
                <SmallVector<*mut LeafNode<*mut ValueNode, *mut ValueNode>, 64>>::reserve(
                    out_leaves,
                    <SmallVector<*mut LeafNode<*mut ValueNode, *mut ValueNode>, 64>>::size(old_leaves),
                );
                let mut j: usize = 0;
                while j < *leaf_idx {
                    <SmallVector<*mut LeafNode<*mut ValueNode, *mut ValueNode>, 64>>::push_back(
                        out_leaves,
                        *<SmallVector<*mut LeafNode<*mut ValueNode, *mut ValueNode>, 64>>::index_mut(old_leaves, j),
                    );
                    j += 1;
                }
            }
        };
        let old_total_size = (*this).size as usize;
        let mut new_total_size: usize = 0;
        while leaf_idx < <SmallVector<*mut LeafNode<*mut ValueNode, *mut ValueNode>, 64>>::size(old_leaves) {
            'next: {
                let mut leaf =
                    *<SmallVector<*mut LeafNode<*mut ValueNode, *mut ValueNode>, 64>>::index_mut(old_leaves, leaf_idx);
                let old_count = (*leaf).base.num_keys as usize;
                let write_idx = KnaMapEraseIfClosure::<*mut ValueNode, *mut ValueNode, 8, Pred>::call_2(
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
            return 0;
        }
        Self::build_tree_from_leaves::<{ MAX_CHILDREN }, { MIN_KEYS }>(this, out_leaves, new_total_size);
        old_total_size.wrapping_sub(new_total_size)
    }
}

#[cfg(feature = "unittests")]
impl KnaMap_2<i32, i32, 4, 5> {
    #[inline]
    pub unsafe fn erase_if<Pred: Copy>(this: *mut Self, pred: *mut Pred) -> usize
    where
        Pred: CallWithK<*const i32, i32>,
    {
        if (*this).root.is_null() {
            return 0;
        }
        let process_leaf = KnaMapEraseIfClosure::<i32, i32, 4, Pred> { pred, _of: std::marker::PhantomData };
        if (*(*this).root).is_leaf {
            let mut leaf = (*this).root as *mut LeafNode_2<i32, i32, 4>;
            let old_count = (*leaf).base.num_keys as usize;
            let write_idx = KnaMapEraseIfClosure::<i32, i32, 4, Pred>::call(
                &raw const process_leaf,
                &raw mut leaf,
                (*leaf).base.ref_count == 1,
                move |l: *mut *mut LeafNode_2<i32, i32, 4>| {
                    *l = Self::unshare_leaf(this, *l);
                    (*this).root = *l as *mut TreeNodeBase<i32, i32, 4>;
                },
            );
            let erased = old_count.wrapping_sub(write_idx);
            if erased == 0 {
                return 0;
            }
            if write_idx == 0 {
                Self::release(this, (*this).root);
                (*this).root = std::ptr::null_mut::<TreeNodeBase<i32, i32, 4>>();
                (*this).size = 0;
                return erased;
            }
            (*leaf).base.num_keys = write_idx as u16;
            (*this).size = (*this).size.wrapping_sub(erased as u32);
            return erased;
        }
        rt::object!(SmallVectorLeafNode, old_leaves = SmallVectorLeafNode::construct::<{ INLINE_SIZE_64 }>());
        Self::collect_leaves((*this).root, old_leaves);
        rt::object!(SmallVectorLeafNode, out_leaves = SmallVectorLeafNode::construct::<{ INLINE_SIZE_64 }>());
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
                for l in
                    rt::values(SmallVectorLeafNode::begin_mut(old_leaves), SmallVectorLeafNode::end_mut(old_leaves))
                {
                    Self::add_ref(l as *mut TreeNodeBase<i32, i32, 4>);
                }
                Self::release(this, (*this).root);
                (*this).root = std::ptr::null_mut::<TreeNodeBase<i32, i32, 4>>();
                SmallVectorLeafNode::reserve(out_leaves, SmallVectorLeafNode::size(old_leaves));
                let mut j: usize = 0;
                while j < *leaf_idx {
                    SmallVectorLeafNode::push_back(out_leaves, *SmallVectorLeafNode::index_mut(old_leaves, j));
                    j += 1;
                }
            }
        };
        let old_total_size = (*this).size as usize;
        let mut new_total_size: usize = 0;
        while leaf_idx < SmallVectorLeafNode::size(old_leaves) {
            'next: {
                let mut leaf = *SmallVectorLeafNode::index_mut(old_leaves, leaf_idx);
                let old_count = (*leaf).base.num_keys as usize;
                let write_idx = KnaMapEraseIfClosure::<i32, i32, 4, Pred>::call(
                    &raw const process_leaf,
                    &raw mut leaf,
                    tree_detached && (*leaf).base.ref_count == 1,
                    move |l: *mut *mut LeafNode_2<i32, i32, 4>| {
                        ensure_detached();
                        if (**l).base.ref_count > 1 {
                            *l = Self::unshare_leaf(this, *l);
                        }
                    },
                );
                if write_idx == 0 {
                    ensure_detached();
                    Self::release(this, leaf as *mut TreeNodeBase<i32, i32, 4>);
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
            return 0;
        }
        Self::build_tree_from_leaves::<{ maglev_kna_map::MAX_CHILDREN }, { maglev_kna_map::MIN_KEYS }>(
            this,
            out_leaves,
            new_total_size,
        );
        old_total_size.wrapping_sub(new_total_size)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct KnaMapEraseIfClosure<Key, Value, const MAX_KEYS: usize, Pred> {
    pub pred: *mut Pred,
    pub _of: std::marker::PhantomData<(Key, Value)>,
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
                    *LeafNode_2::<i32, i32, 4>::key(*leaf, i),
                    LeafNode_2::<i32, i32, 4>::value(*leaf, i),
                ) {
                    continue;
                }
                if write_idx == i {
                    write_idx += 1;
                    continue;
                }
                unshare_fn(leaf);
                unshared = true;
                pair::<i32, i32>::assign_move(
                    LeafNode_2::<i32, i32, 4>::entries_mut(*leaf).add(write_idx),
                    LeafNode_2::<i32, i32, 4>::entries_mut(*leaf).add(i),
                );
                write_idx = write_idx.wrapping_add(1);
                continue;
            }
            if !EraseClosure::<i32, i32, 4>::call(
                (*this).pred,
                *LeafNode_2::<i32, i32, 4>::key(*leaf, i),
                LeafNode_2::<i32, i32, 4>::value(*leaf, i),
            ) {
                if write_idx != i {
                    pair::<i32, i32>::assign_move(
                        LeafNode_2::<i32, i32, 4>::entries_mut(*leaf).add(write_idx),
                        LeafNode_2::<i32, i32, 4>::entries_mut(*leaf).add(i),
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

#[cfg(not(feature = "libv8.so"))]
impl<Pred: Copy> KnaMapEraseIfClosure<i32, i32, 4, Pred> {
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        leaf: *mut *mut LeafNode_2<i32, i32, 4>,
        mut unshared: bool,
        unshare_fn: impl Fn(*mut *mut LeafNode_2<i32, i32, 4>) + Copy,
    ) -> usize
    where
        Pred: CallWithK<*const i32, i32>,
    {
        let old_count = (**leaf).base.num_keys as usize;
        let mut write_idx: usize = 0;
        for i in 0..old_count {
            if !unshared {
                let mut temp_val = *LeafNode_2::<i32, i32, 4>::value(*leaf, i);
                if <Pred as CallWithK<*const i32, i32>>::call(
                    (*this).pred,
                    LeafNode_2::<i32, i32, 4>::key(*leaf, i),
                    &raw mut temp_val,
                ) {
                    continue;
                }
                if write_idx == i
                    && KnaMap_2::<i32, i32, 4, 5>::value_equals(temp_val, *LeafNode_2::<i32, i32, 4>::value(*leaf, i))
                {
                    write_idx += 1;
                    continue;
                }
                unshare_fn(leaf);
                unshared = true;
                if write_idx != i {
                    (*LeafNode_2::<i32, i32, 4>::entries_mut(*leaf).add(write_idx)).first =
                        *LeafNode_2::<i32, i32, 4>::key(*leaf, i);
                }
                *LeafNode_2::<i32, i32, 4>::value(*leaf, {
                    let v = write_idx;
                    write_idx = v.wrapping_add(1);
                    v
                }) = temp_val;
                continue;
            }
            if !<Pred as CallWithK<*const i32, i32>>::call(
                (*this).pred,
                LeafNode_2::<i32, i32, 4>::key(*leaf, i),
                LeafNode_2::<i32, i32, 4>::value(*leaf, i),
            ) {
                if write_idx != i {
                    pair::<i32, i32>::assign_move(
                        LeafNode_2::<i32, i32, 4>::entries_mut(*leaf).add(write_idx),
                        LeafNode_2::<i32, i32, 4>::entries_mut(*leaf).add(i),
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
                let mut temp_val = *LeafNode_2::<i32, i32, 4>::value(*leaf, i);
                if KnaMapTestRunRandomizedDifferentialAgainstStdMapClosure4::call(
                    (*this).pred,
                    *LeafNode_2::<i32, i32, 4>::key(*leaf, i),
                    &raw mut temp_val,
                ) {
                    continue;
                }
                if write_idx == i
                    && KnaMap_2::<i32, i32, 4, 5>::value_equals(temp_val, *LeafNode_2::<i32, i32, 4>::value(*leaf, i))
                {
                    write_idx += 1;
                    continue;
                }
                unshare_fn(leaf);
                unshared = true;
                if write_idx != i {
                    (*LeafNode_2::<i32, i32, 4>::entries_mut(*leaf).add(write_idx)).first =
                        *LeafNode_2::<i32, i32, 4>::key(*leaf, i);
                }
                *LeafNode_2::<i32, i32, 4>::value(*leaf, {
                    let v = write_idx;
                    write_idx = v.wrapping_add(1);
                    v
                }) = temp_val;
                continue;
            }
            if !KnaMapTestRunRandomizedDifferentialAgainstStdMapClosure4::call(
                (*this).pred,
                *LeafNode_2::<i32, i32, 4>::key(*leaf, i),
                LeafNode_2::<i32, i32, 4>::value(*leaf, i),
            ) {
                if write_idx != i {
                    pair::<i32, i32>::assign_move(
                        LeafNode_2::<i32, i32, 4>::entries_mut(*leaf).add(write_idx),
                        LeafNode_2::<i32, i32, 4>::entries_mut(*leaf).add(i),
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
                    LeafNode_2::<i32, i32, 4>::key(*leaf, i),
                    LeafNode_2::<i32, i32, 4>::value(*leaf, i),
                ) {
                    continue;
                }
                if write_idx == i {
                    write_idx += 1;
                    continue;
                }
                unshare_fn(leaf);
                unshared = true;
                pair::<i32, i32>::assign_move(
                    LeafNode_2::<i32, i32, 4>::entries_mut(*leaf).add(write_idx),
                    LeafNode_2::<i32, i32, 4>::entries_mut(*leaf).add(i),
                );
                write_idx = write_idx.wrapping_add(1);
                continue;
            }
            if !KnaMapTestCopyOnWriteAndPoolFreelistReuseTestTestBodyClosure::call(
                (*this).pred,
                LeafNode_2::<i32, i32, 4>::key(*leaf, i),
                LeafNode_2::<i32, i32, 4>::value(*leaf, i),
            ) {
                if write_idx != i {
                    pair::<i32, i32>::assign_move(
                        LeafNode_2::<i32, i32, 4>::entries_mut(*leaf).add(write_idx),
                        LeafNode_2::<i32, i32, 4>::entries_mut(*leaf).add(i),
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
                if <EraseClosure<i32, i32>>::call(
                    (*this).pred,
                    *<LeafNode_2<i32, i32>>::key(*leaf, i),
                    <LeafNode_2<i32, i32>>::value(*leaf, i),
                ) {
                    continue;
                }
                if write_idx == i {
                    write_idx += 1;
                    continue;
                }
                unshare_fn(leaf);
                unshared = true;
                pair::<i32, i32>::assign_move(
                    <LeafNode_2<i32, i32>>::entries_mut(*leaf).add(write_idx),
                    <LeafNode_2<i32, i32>>::entries_mut(*leaf).add(i),
                );
                write_idx = write_idx.wrapping_add(1);
                continue;
            }
            if !<EraseClosure<i32, i32>>::call(
                (*this).pred,
                *<LeafNode_2<i32, i32>>::key(*leaf, i),
                <LeafNode_2<i32, i32>>::value(*leaf, i),
            ) {
                if write_idx != i {
                    pair::<i32, i32>::assign_move(
                        <LeafNode_2<i32, i32>>::entries_mut(*leaf).add(write_idx),
                        <LeafNode_2<i32, i32>>::entries_mut(*leaf).add(i),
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
                let mut temp_val = *<LeafNode_2<i32, i32>>::value(*leaf, i);
                if KnaMapDestructivelyMergeWithClosureI32RunRandomizedDifferentialAgainstStdMapClosureRunRandomizedDifferentialAgainstStdMapClosure_2::call::<*const i32>((*this).pred, <LeafNode_2<i32, i32>>::key(*leaf, i), &raw mut temp_val) {
                    continue;
                }
                if write_idx == i && KnaMap_2::<i32, i32, 8, 9>::value_equals(temp_val, *<LeafNode_2<i32, i32>>::value(*leaf, i)) {
                    write_idx += 1;
                    continue;
                }
                unshare_fn(leaf);
                unshared = true;
                if write_idx != i {
                    (*<LeafNode_2<i32, i32>>::entries_mut(*leaf).add(write_idx)).first = *<LeafNode_2<i32, i32>>::key(*leaf, i);
                }
                *<LeafNode_2<i32, i32>>::value(*leaf, {
                    let v = write_idx;
                    write_idx = v.wrapping_add(1);
                    v
                }) = temp_val;
                continue;
            }
            if !KnaMapDestructivelyMergeWithClosureI32RunRandomizedDifferentialAgainstStdMapClosureRunRandomizedDifferentialAgainstStdMapClosure_2::call::<*const i32>((*this).pred, <LeafNode_2<i32, i32>>::key(*leaf, i), <LeafNode_2<i32, i32>>::value(*leaf, i)) {
                if write_idx != i {
                    pair::<i32, i32>::assign_move(<LeafNode_2<i32, i32>>::entries_mut(*leaf).add(write_idx), <LeafNode_2<i32, i32>>::entries_mut(*leaf).add(i));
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
                let mut temp_val = *<LeafNode_2<i32, i32>>::value(*leaf, i);
                if KnaMapTestRunRandomizedDifferentialAgainstStdMapClosure8::call(
                    (*this).pred,
                    *<LeafNode_2<i32, i32>>::key(*leaf, i),
                    &raw mut temp_val,
                ) {
                    continue;
                }
                if write_idx == i
                    && KnaMap_2::<i32, i32, 8, 9>::value_equals(temp_val, *<LeafNode_2<i32, i32>>::value(*leaf, i))
                {
                    write_idx += 1;
                    continue;
                }
                unshare_fn(leaf);
                unshared = true;
                if write_idx != i {
                    (*<LeafNode_2<i32, i32>>::entries_mut(*leaf).add(write_idx)).first =
                        *<LeafNode_2<i32, i32>>::key(*leaf, i);
                }
                *<LeafNode_2<i32, i32>>::value(*leaf, {
                    let v = write_idx;
                    write_idx = v.wrapping_add(1);
                    v
                }) = temp_val;
                continue;
            }
            if !KnaMapTestRunRandomizedDifferentialAgainstStdMapClosure8::call(
                (*this).pred,
                *<LeafNode_2<i32, i32>>::key(*leaf, i),
                <LeafNode_2<i32, i32>>::value(*leaf, i),
            ) {
                if write_idx != i {
                    pair::<i32, i32>::assign_move(
                        <LeafNode_2<i32, i32>>::entries_mut(*leaf).add(write_idx),
                        <LeafNode_2<i32, i32>>::entries_mut(*leaf).add(i),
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

#[cfg(feature = "v8")]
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
                if KnownNodeAspectsRemoveBackedgeNodesIfClosure_6::call(
                    (*this).pred,
                    <LeafNode<pair<*mut ValueNode, *mut ValueNode>, *mut ValueNode>>::key(*leaf, i),
                    *<LeafNode<pair<*mut ValueNode, *mut ValueNode>, *mut ValueNode>>::value(*leaf, i),
                ) {
                    continue;
                }
                if write_idx == i {
                    write_idx += 1;
                    continue;
                }
                unshare_fn(leaf);
                unshared = true;
                pair::<pair<*mut ValueNode, *mut ValueNode>, *mut ValueNode>::assign_move_pair_move(
                    <LeafNode<pair<*mut ValueNode, *mut ValueNode>, *mut ValueNode>>::entries_mut(*leaf).add(write_idx),
                    <LeafNode<pair<*mut ValueNode, *mut ValueNode>, *mut ValueNode>>::entries_mut(*leaf).add(i),
                );
                write_idx = write_idx.wrapping_add(1);
                continue;
            }
            if !KnownNodeAspectsRemoveBackedgeNodesIfClosure_6::call(
                (*this).pred,
                <LeafNode<pair<*mut ValueNode, *mut ValueNode>, *mut ValueNode>>::key(*leaf, i),
                *<LeafNode<pair<*mut ValueNode, *mut ValueNode>, *mut ValueNode>>::value(*leaf, i),
            ) {
                if write_idx != i {
                    pair::<pair<*mut ValueNode, *mut ValueNode>, *mut ValueNode>::assign_move_pair_move(
                        <LeafNode<pair<*mut ValueNode, *mut ValueNode>, *mut ValueNode>>::entries_mut(*leaf)
                            .add(write_idx),
                        <LeafNode<pair<*mut ValueNode, *mut ValueNode>, *mut ValueNode>>::entries_mut(*leaf).add(i),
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

#[cfg(feature = "v8")]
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
                    <LeafNode<TupleValueNode, *mut ValueNode>>::key(*leaf, i),
                    <LeafNode<TupleValueNode, *mut ValueNode>>::value(*leaf, i),
                ) {
                    continue;
                }
                if write_idx == i {
                    write_idx += 1;
                    continue;
                }
                unshare_fn(leaf);
                unshared = true;
                pair::<TupleValueNode, *mut ValueNode>::assign_move_pair_move(
                    <LeafNode<TupleValueNode, *mut ValueNode>>::entries_mut(*leaf).add(write_idx),
                    <LeafNode<TupleValueNode, *mut ValueNode>>::entries_mut(*leaf).add(i),
                );
                write_idx = write_idx.wrapping_add(1);
                continue;
            }
            if !<EraseClosure<TupleValueNode, *mut ValueNode>>::call(
                (*this).pred,
                <LeafNode<TupleValueNode, *mut ValueNode>>::key(*leaf, i),
                <LeafNode<TupleValueNode, *mut ValueNode>>::value(*leaf, i),
            ) {
                if write_idx != i {
                    pair::<TupleValueNode, *mut ValueNode>::assign_move_pair_move(
                        <LeafNode<TupleValueNode, *mut ValueNode>>::entries_mut(*leaf).add(write_idx),
                        <LeafNode<TupleValueNode, *mut ValueNode>>::entries_mut(*leaf).add(i),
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

#[cfg(feature = "v8")]
impl KnaMapEraseIfClosure<TupleValueNode, *mut ValueNode, 8, KnownNodeAspectsRemoveBackedgeNodesIfClosure_2> {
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
                if KnownNodeAspectsRemoveBackedgeNodesIfClosure_2::call(
                    (*this).pred,
                    <LeafNode<TupleValueNode, *mut ValueNode>>::key(*leaf, i),
                    *<LeafNode<TupleValueNode, *mut ValueNode>>::value(*leaf, i),
                ) {
                    continue;
                }
                if write_idx == i {
                    write_idx += 1;
                    continue;
                }
                unshare_fn(leaf);
                unshared = true;
                pair::<TupleValueNode, *mut ValueNode>::assign_move_pair_move(
                    <LeafNode<TupleValueNode, *mut ValueNode>>::entries_mut(*leaf).add(write_idx),
                    <LeafNode<TupleValueNode, *mut ValueNode>>::entries_mut(*leaf).add(i),
                );
                write_idx = write_idx.wrapping_add(1);
                continue;
            }
            if !KnownNodeAspectsRemoveBackedgeNodesIfClosure_2::call(
                (*this).pred,
                <LeafNode<TupleValueNode, *mut ValueNode>>::key(*leaf, i),
                *<LeafNode<TupleValueNode, *mut ValueNode>>::value(*leaf, i),
            ) {
                if write_idx != i {
                    pair::<TupleValueNode, *mut ValueNode>::assign_move_pair_move(
                        <LeafNode<TupleValueNode, *mut ValueNode>>::entries_mut(*leaf).add(write_idx),
                        <LeafNode<TupleValueNode, *mut ValueNode>>::entries_mut(*leaf).add(i),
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

#[cfg(feature = "v8")]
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
                    *<LeafNode<u32, AvailableExpression>>::key(*leaf, i),
                    <LeafNode<u32, AvailableExpression>>::value(*leaf, i),
                ) {
                    continue;
                }
                if write_idx == i {
                    write_idx += 1;
                    continue;
                }
                unshare_fn(leaf);
                unshared = true;
                pair::<u32, AvailableExpression>::assign_move(
                    <LeafNode<u32, AvailableExpression>>::entries_mut(*leaf).add(write_idx),
                    <LeafNode<u32, AvailableExpression>>::entries_mut(*leaf).add(i),
                );
                write_idx = write_idx.wrapping_add(1);
                continue;
            }
            if !<EraseClosure<u32, AvailableExpression>>::call(
                (*this).pred,
                *<LeafNode<u32, AvailableExpression>>::key(*leaf, i),
                <LeafNode<u32, AvailableExpression>>::value(*leaf, i),
            ) {
                if write_idx != i {
                    pair::<u32, AvailableExpression>::assign_move(
                        <LeafNode<u32, AvailableExpression>>::entries_mut(*leaf).add(write_idx),
                        <LeafNode<u32, AvailableExpression>>::entries_mut(*leaf).add(i),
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

#[cfg(feature = "v8")]
impl KnaMapEraseIfClosure<u32, AvailableExpression, 8, KnownNodeAspectsMergeForLoopClosure_10> {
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
                if KnownNodeAspectsMergeForLoopClosure_10::call(
                    (*this).pred,
                    *<LeafNode<u32, AvailableExpression>>::key(*leaf, i),
                    *<LeafNode<u32, AvailableExpression>>::value(*leaf, i),
                ) {
                    continue;
                }
                if write_idx == i {
                    write_idx += 1;
                    continue;
                }
                unshare_fn(leaf);
                unshared = true;
                pair::<u32, AvailableExpression>::assign_move(
                    <LeafNode<u32, AvailableExpression>>::entries_mut(*leaf).add(write_idx),
                    <LeafNode<u32, AvailableExpression>>::entries_mut(*leaf).add(i),
                );
                write_idx = write_idx.wrapping_add(1);
                continue;
            }
            if !KnownNodeAspectsMergeForLoopClosure_10::call(
                (*this).pred,
                *<LeafNode<u32, AvailableExpression>>::key(*leaf, i),
                *<LeafNode<u32, AvailableExpression>>::value(*leaf, i),
            ) {
                if write_idx != i {
                    pair::<u32, AvailableExpression>::assign_move(
                        <LeafNode<u32, AvailableExpression>>::entries_mut(*leaf).add(write_idx),
                        <LeafNode<u32, AvailableExpression>>::entries_mut(*leaf).add(i),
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

#[cfg(feature = "v8")]
impl<Pred: Copy> KnaMapEraseIfClosure<PropertyKey, KnaMap<*mut ValueNode, *mut ValueNode, 8, 9>, 8, Pred> {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        leaf: *mut *mut LeafNodePropertyKey,
        mut unshared: bool,
        unshare_fn: impl Fn(*mut *mut LeafNodePropertyKey) + Copy,
    ) -> usize
    where
        Pred: CallWithK<PropertyKey, KnaMap<*mut ValueNode, *mut ValueNode, 8, 9>>,
    {
        let old_count = (**leaf).base.num_keys as usize;
        let mut write_idx: usize = 0;
        for i in 0..old_count {
            if !unshared {
                {
                    rt::scoped!(
                        KnaMap<*mut ValueNode, *mut ValueNode, 8, 9>,
                        temp_val = KnaMap::<*mut ValueNode, *mut ValueNode, 8, 9>::new_copy(
                            LeafNodePropertyKey::value(*leaf, i)
                        )
                    );
                    if <Pred as CallWithK<PropertyKey, KnaMap<*mut ValueNode, *mut ValueNode, 8, 9>>>::call(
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
                    KnaMap::<*mut ValueNode, *mut ValueNode, 8, 9>::assign_move(
                        LeafNodePropertyKey::value(*leaf, write_idx),
                        &raw mut temp_val,
                    );
                    write_idx = write_idx.wrapping_add(1);
                    continue;
                }
            }
            if !<Pred as CallWithK<PropertyKey, KnaMap<*mut ValueNode, *mut ValueNode, 8, 9>>>::call(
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

#[cfg(feature = "v8")]
impl<Pred: Copy> KnaMapEraseIfClosure<*mut ValueNode, *mut ValueNode, 8, Pred> {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        leaf: *mut *mut LeafNode<*mut ValueNode, *mut ValueNode>,
        mut unshared: bool,
        unshare_fn: impl Fn(*mut *mut LeafNode<*mut ValueNode, *mut ValueNode>) + Copy,
    ) -> usize
    where
        Pred: CallWithK<*mut ValueNode, *mut ValueNode>,
    {
        let old_count = (**leaf).base.num_keys as usize;
        let mut write_idx: usize = 0;
        for i in 0..old_count {
            if !unshared {
                let mut temp_val = *<LeafNode<*mut ValueNode, *mut ValueNode>>::value(*leaf, i);
                if <Pred as CallWithK<*mut ValueNode, *mut ValueNode>>::call(
                    (*this).pred,
                    *<LeafNode<*mut ValueNode, *mut ValueNode>>::key(*leaf, i),
                    &raw mut temp_val,
                ) {
                    continue;
                }
                if write_idx == i
                    && KnaMap::<*mut ValueNode, *mut ValueNode, 8, 9>::value_equals(
                        temp_val,
                        *<LeafNode<*mut ValueNode, *mut ValueNode>>::value(*leaf, i),
                    )
                {
                    write_idx += 1;
                    continue;
                }
                unshare_fn(leaf);
                unshared = true;
                if write_idx != i {
                    (*<LeafNode<*mut ValueNode, *mut ValueNode>>::entries_mut(*leaf).add(write_idx)).first =
                        *<LeafNode<*mut ValueNode, *mut ValueNode>>::key(*leaf, i);
                }
                *<LeafNode<*mut ValueNode, *mut ValueNode>>::value(*leaf, {
                    let v = write_idx;
                    write_idx = v.wrapping_add(1);
                    v
                }) = temp_val;
                continue;
            }
            if !<Pred as CallWithK<*mut ValueNode, *mut ValueNode>>::call(
                (*this).pred,
                *<LeafNode<*mut ValueNode, *mut ValueNode>>::key(*leaf, i),
                <LeafNode<*mut ValueNode, *mut ValueNode>>::value(*leaf, i),
            ) {
                if write_idx != i {
                    pair::<*mut ValueNode, *mut ValueNode>::assign_move(
                        <LeafNode<*mut ValueNode, *mut ValueNode>>::entries_mut(*leaf).add(write_idx),
                        <LeafNode<*mut ValueNode, *mut ValueNode>>::entries_mut(*leaf).add(i),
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
                if <Pred as CallWithObj>::call(
                    (*this).pred,
                    *<LeafNode<*mut ValueNode, *mut ValueNode>>::key(*leaf, i),
                    *<LeafNode<*mut ValueNode, *mut ValueNode>>::value(*leaf, i),
                ) {
                    continue;
                }
                if write_idx == i {
                    write_idx += 1;
                    continue;
                }
                unshare_fn(leaf);
                unshared = true;
                pair::<*mut ValueNode, *mut ValueNode>::assign_move(
                    <LeafNode<*mut ValueNode, *mut ValueNode>>::entries_mut(*leaf).add(write_idx),
                    <LeafNode<*mut ValueNode, *mut ValueNode>>::entries_mut(*leaf).add(i),
                );
                write_idx = write_idx.wrapping_add(1);
                continue;
            }
            if !<Pred as CallWithObj>::call(
                (*this).pred,
                *<LeafNode<*mut ValueNode, *mut ValueNode>>::key(*leaf, i),
                *<LeafNode<*mut ValueNode, *mut ValueNode>>::value(*leaf, i),
            ) {
                if write_idx != i {
                    pair::<*mut ValueNode, *mut ValueNode>::assign_move(
                        <LeafNode<*mut ValueNode, *mut ValueNode>>::entries_mut(*leaf).add(write_idx),
                        <LeafNode<*mut ValueNode, *mut ValueNode>>::entries_mut(*leaf).add(i),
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

#[cfg(feature = "v8")]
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
                    *<LeafNode<*mut ValueNode, *mut ValueNode>>::key(*leaf, i),
                    <LeafNode<*mut ValueNode, *mut ValueNode>>::value(*leaf, i),
                ) {
                    continue;
                }
                if write_idx == i {
                    write_idx += 1;
                    continue;
                }
                unshare_fn(leaf);
                unshared = true;
                pair::<*mut ValueNode, *mut ValueNode>::assign_move(
                    <LeafNode<*mut ValueNode, *mut ValueNode>>::entries_mut(*leaf).add(write_idx),
                    <LeafNode<*mut ValueNode, *mut ValueNode>>::entries_mut(*leaf).add(i),
                );
                write_idx = write_idx.wrapping_add(1);
                continue;
            }
            if !KnownNodeAspectsClearUnstableNodeAspectsForElementsTransitionClosure_2::call(
                (*this).pred,
                *<LeafNode<*mut ValueNode, *mut ValueNode>>::key(*leaf, i),
                <LeafNode<*mut ValueNode, *mut ValueNode>>::value(*leaf, i),
            ) {
                if write_idx != i {
                    pair::<*mut ValueNode, *mut ValueNode>::assign_move(
                        <LeafNode<*mut ValueNode, *mut ValueNode>>::entries_mut(*leaf).add(write_idx),
                        <LeafNode<*mut ValueNode, *mut ValueNode>>::entries_mut(*leaf).add(i),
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
        if (*this).root.is_null() {
            return;
        }
        if (*rhs).root.is_null() {
            Self::clear(this);
            return;
        }
        if Self::is_shared_with(this, rhs)
            && Self::can_skip_shared_range_const_iterator_const_iterator::<MergeFunc>(
                Self::begin(this),
                Self::end(this),
                merge,
            )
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
            _of: std::marker::PhantomData,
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
            _of: std::marker::PhantomData,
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
                (*this).root = std::ptr::null_mut::<TreeNodeBase<u32, MockAvailableExpression, 4>>();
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
                (*this).root = std::ptr::null_mut::<TreeNodeBase<u32, MockAvailableExpression, 4>>();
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
                let first_k = LeafNode_2::<u32, MockAvailableExpression, 4>::key(leaf, 0);
                while KnaMapConstIteratorMockAvailableExpression::ne(&raw const rhs_it, &raw const rhs_end)
                    && (*KnaMapConstIteratorMockAvailableExpression::arrow(&raw const rhs_it)).first < *first_k
                {
                    KnaMapConstIteratorMockAvailableExpression::inc(&raw mut rhs_it);
                }
                if KnaMapConstIteratorMockAvailableExpression::ne(&raw const rhs_it, &raw const rhs_end)
                    && KnaMapConstIteratorMockAvailableExpression::current_leaf(&raw const rhs_it)
                        == leaf as *const LeafNode_2<u32, MockAvailableExpression, 4>
                    && Self::can_skip_shared_range::<MergeFunc>(
                        LeafNode_2::<u32, MockAvailableExpression, 4>::entries_mut(leaf),
                        LeafNode_2::<u32, MockAvailableExpression, 4>::entries_mut(leaf).add(old_count),
                        merge,
                    )
                {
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
    pub unsafe fn can_skip_shared_range_const_iterator_const_iterator<MergeFunc: Copy>(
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
    pub _of: std::marker::PhantomData<(Key, Value, MergeFunc, KeepLhsOnlyFunc)>,
}

impl<Key: Copy, Value: Copy, const MAX_KEYS: usize, MergeFunc: Copy, KeepLhsOnlyFunc: Copy, T: Copy>
    KnaMapDestructivelyMergeWithClosure_3<Key, Value, MAX_KEYS, MergeFunc, KeepLhsOnlyFunc, T>
{
    #[inline]
    pub unsafe fn call<U: Copy>(this: *const Self, k: U, v: *mut Value) -> bool
    where
        T: CallWithKAndLhs<U, Value>,
    {
        !<T as CallWithKAndLhs<U, Value>>::call((*this).keep_lhs_only, k, v)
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
    pub _of: std::marker::PhantomData<(Key, Value, MergeFunc, KeepLhsOnlyFunc)>,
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

#[cfg(feature = "v8")]
impl<Key: Copy> KnaMapDestructivelyMergeWithClosure_2<Key, *mut ValueNode, 8, DefaultMergeFunc, NeverKeepLhsOnly> {
    #[inline]
    pub unsafe fn call_value_node(
        this: *const Self,
        k: *const Key,
        lhs_val: *mut *mut ValueNode,
        rhs_val: *mut ValueNode,
    ) -> bool {
        let mut keep_value = (*(*this).merge).call::<Key>(k, *lhs_val, rhs_val);
        if !keep_value && !(*lhs_val).is_null() && !rhs_val.is_null() {
            let l = ValueNode::unwrap_identities_mut(*lhs_val);
            let r = ValueNode::unwrap_identities_mut(rhs_val);
            if l != *lhs_val || r != rhs_val {
                *lhs_val = l;
                keep_value = (*(*this).merge).call::<Key>(k, *lhs_val, r);
            }
        }
        keep_value
    }
}

#[cfg(feature = "v8")]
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

#[cfg(feature = "v8")]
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
    pub _of: std::marker::PhantomData<(Value, MergeFunc, KeepLhsOnlyFunc)>,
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
            let k = LeafNode_2::<i32, i32, 4>::key(*leaf, i);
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
                std::ptr::null::<i32>()
            };
            if has_rhs {
                KnaMapConstIteratorI32_4::inc((*this).rhs_it);
            }
            if !has_rhs {
                continue;
            }
            if !unshared {
                let mut temp_val = *LeafNode_2::<i32, i32, 4>::value(*leaf, i);
                let keep: bool = if has_rhs {
                    KnaMapDestructivelyMergeWithClosureI32RunRandomizedDifferentialAgainstStdMapClosureNeverKeepLhsOnly::call::<*const i32, *mut i32, *const i32>((*this).eval_entry, k, &raw mut temp_val, rhs_val_ptr)
                } else {
                    (*(*this).keep_lhs_only).call::<i32, i32>(k, &raw mut temp_val)
                };
                if !keep {
                    continue;
                }
                if write_idx == i
                    && KnaMap_2::<i32, i32, 4, 5>::value_equals(temp_val, *LeafNode_2::<i32, i32, 4>::value(*leaf, i))
                {
                    write_idx += 1;
                    continue;
                }
                unshare_fn(leaf);
                unshared = true;
                if write_idx != i {
                    (*LeafNode_2::<i32, i32, 4>::entries_mut(*leaf).add(write_idx)).first =
                        *LeafNode_2::<i32, i32, 4>::key(*leaf, i);
                }
                *LeafNode_2::<i32, i32, 4>::value(*leaf, {
                    let v = write_idx;
                    write_idx = v.wrapping_add(1);
                    v
                }) = temp_val;
                continue;
            }
            let keep: bool = if has_rhs {
                KnaMapDestructivelyMergeWithClosureI32RunRandomizedDifferentialAgainstStdMapClosureNeverKeepLhsOnly::call::<*const i32, *mut i32, *const i32>((*this).eval_entry, k, LeafNode_2::<i32, i32, 4>::value(*leaf, i), rhs_val_ptr)
            } else {
                (*(*this).keep_lhs_only).call::<i32, i32>(k, LeafNode_2::<i32, i32, 4>::value(*leaf, i))
            };
            if keep {
                if write_idx != i {
                    pair::<i32, i32>::assign_move(
                        LeafNode_2::<i32, i32, 4>::entries_mut(*leaf).add(write_idx),
                        LeafNode_2::<i32, i32, 4>::entries_mut(*leaf).add(i),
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
            let k = LeafNode_2::<i32, i32, 4>::key(*leaf, i);
            while KnaMapConstIteratorI32_4::ne((*this).rhs_it, (*this).rhs_end) && (*KnaMapConstIteratorI32_4::arrow((*this).rhs_it)).first < *k {
                KnaMapConstIteratorI32_4::inc((*this).rhs_it);
            }
            let has_rhs = KnaMapConstIteratorI32_4::ne((*this).rhs_it, (*this).rhs_end) && (*KnaMapConstIteratorI32_4::arrow((*this).rhs_it)).first == *k;
            let rhs_val_ptr: *const i32 = if has_rhs { &raw const (*KnaMapConstIteratorI32_4::arrow((*this).rhs_it)).second } else { std::ptr::null::<i32>() };
            if has_rhs {
                KnaMapConstIteratorI32_4::inc((*this).rhs_it);
            }
            if !unshared {
                let mut temp_val = *LeafNode_2::<i32, i32, 4>::value(*leaf, i);
                let keep: bool = if has_rhs { KnaMapDestructivelyMergeWithClosureI32RunRandomizedDifferentialAgainstStdMapClosureRunRandomizedDifferentialAgainstStdMapClosure_3::call::<*const i32, *mut i32, i32>((*this).eval_entry, k, &raw mut temp_val, *rhs_val_ptr) } else { KnaMapTestRunRandomizedDifferentialAgainstStdMapClosure4_5::call((*this).keep_lhs_only, k, &raw mut temp_val) };
                if !keep {
                    continue;
                }
                if write_idx == i && KnaMap_2::<i32, i32, 4, 5>::value_equals(temp_val, *LeafNode_2::<i32, i32, 4>::value(*leaf, i)) {
                    write_idx += 1;
                    continue;
                }
                unshare_fn(leaf);
                unshared = true;
                if write_idx != i {
                    (*LeafNode_2::<i32, i32, 4>::entries_mut(*leaf).add(write_idx)).first = *LeafNode_2::<i32, i32, 4>::key(*leaf, i);
                }
                *LeafNode_2::<i32, i32, 4>::value(*leaf, {
                    let v = write_idx;
                    write_idx = v.wrapping_add(1);
                    v
                }) = temp_val;
                continue;
            }
            let keep: bool = if has_rhs { KnaMapDestructivelyMergeWithClosureI32RunRandomizedDifferentialAgainstStdMapClosureRunRandomizedDifferentialAgainstStdMapClosure_3::call::<*const i32, *mut i32, i32>((*this).eval_entry, k, LeafNode_2::<i32, i32, 4>::value(*leaf, i), *rhs_val_ptr) } else { KnaMapTestRunRandomizedDifferentialAgainstStdMapClosure4_5::call((*this).keep_lhs_only, k, LeafNode_2::<i32, i32, 4>::value(*leaf, i)) };
            if keep {
                if write_idx != i {
                    pair::<i32, i32>::assign_move(LeafNode_2::<i32, i32, 4>::entries_mut(*leaf).add(write_idx), LeafNode_2::<i32, i32, 4>::entries_mut(*leaf).add(i));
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
impl KnaMapDestructivelyMergeWithClosureI32DefaultMergeFunc_2 {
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
            let k = LeafNode_2::<i32, i32, 4>::key(*leaf, i);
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
                std::ptr::null::<i32>()
            };
            if has_rhs {
                KnaMapConstIteratorI32_4::inc((*this).rhs_it);
            }
            if !has_rhs {
                continue;
            }
            if !unshared {
                let mut temp_val = *LeafNode_2::<i32, i32, 4>::value(*leaf, i);
                let keep: bool = if has_rhs {
                    KnaMapDestructivelyMergeWithClosureI32DefaultMergeFunc::call_default_merge_func(
                        (*this).eval_entry,
                        k,
                        temp_val,
                        *rhs_val_ptr,
                    )
                } else {
                    (*(*this).keep_lhs_only).call::<i32, i32>(k, &raw mut temp_val)
                };
                if !keep {
                    continue;
                }
                if write_idx == i
                    && KnaMap_2::<i32, i32, 4, 5>::value_equals(temp_val, *LeafNode_2::<i32, i32, 4>::value(*leaf, i))
                {
                    write_idx += 1;
                    continue;
                }
                unshare_fn(leaf);
                unshared = true;
                if write_idx != i {
                    (*LeafNode_2::<i32, i32, 4>::entries_mut(*leaf).add(write_idx)).first =
                        *LeafNode_2::<i32, i32, 4>::key(*leaf, i);
                }
                *LeafNode_2::<i32, i32, 4>::value(*leaf, {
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
                    *LeafNode_2::<i32, i32, 4>::value(*leaf, i),
                    *rhs_val_ptr,
                )
            } else {
                (*(*this).keep_lhs_only).call::<i32, i32>(k, LeafNode_2::<i32, i32, 4>::value(*leaf, i))
            };
            if keep {
                if write_idx != i {
                    pair::<i32, i32>::assign_move(
                        LeafNode_2::<i32, i32, 4>::entries_mut(*leaf).add(write_idx),
                        LeafNode_2::<i32, i32, 4>::entries_mut(*leaf).add(i),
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
            let k = <LeafNode_2<i32, i32>>::key(*leaf, i);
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
                std::ptr::null::<i32>()
            };
            if has_rhs {
                KnaMapConstIteratorI32_8::inc((*this).rhs_it);
            }
            if !has_rhs {
                continue;
            }
            if !unshared {
                let mut temp_val = *<LeafNode_2<i32, i32>>::value(*leaf, i);
                let keep: bool = if has_rhs {
                    KnaMapDestructivelyMergeWithClosureI32RunRandomizedDifferentialAgainstStdMapClosureNeverKeepLhsOnly_2::call::<*const i32, *mut i32, *const i32>((*this).eval_entry, k, &raw mut temp_val, rhs_val_ptr)
                } else {
                    (*(*this).keep_lhs_only).call::<i32, i32>(k, &raw mut temp_val)
                };
                if !keep {
                    continue;
                }
                if write_idx == i
                    && KnaMap_2::<i32, i32, 8, 9>::value_equals(temp_val, *<LeafNode_2<i32, i32>>::value(*leaf, i))
                {
                    write_idx += 1;
                    continue;
                }
                unshare_fn(leaf);
                unshared = true;
                if write_idx != i {
                    (*<LeafNode_2<i32, i32>>::entries_mut(*leaf).add(write_idx)).first =
                        *<LeafNode_2<i32, i32>>::key(*leaf, i);
                }
                *<LeafNode_2<i32, i32>>::value(*leaf, {
                    let v = write_idx;
                    write_idx = v.wrapping_add(1);
                    v
                }) = temp_val;
                continue;
            }
            let keep: bool = if has_rhs {
                KnaMapDestructivelyMergeWithClosureI32RunRandomizedDifferentialAgainstStdMapClosureNeverKeepLhsOnly_2::call::<*const i32, *mut i32, *const i32>((*this).eval_entry, k, <LeafNode_2<i32, i32>>::value(*leaf, i), rhs_val_ptr)
            } else {
                (*(*this).keep_lhs_only).call::<i32, i32>(k, <LeafNode_2<i32, i32>>::value(*leaf, i))
            };
            if keep {
                if write_idx != i {
                    pair::<i32, i32>::assign_move(
                        <LeafNode_2<i32, i32>>::entries_mut(*leaf).add(write_idx),
                        <LeafNode_2<i32, i32>>::entries_mut(*leaf).add(i),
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
            let k = <LeafNode_2<i32, i32>>::key(*leaf, i);
            while KnaMapConstIteratorI32_8::ne((*this).rhs_it, (*this).rhs_end) && (*KnaMapConstIteratorI32_8::arrow((*this).rhs_it)).first < *k {
                KnaMapConstIteratorI32_8::inc((*this).rhs_it);
            }
            let has_rhs = KnaMapConstIteratorI32_8::ne((*this).rhs_it, (*this).rhs_end) && (*KnaMapConstIteratorI32_8::arrow((*this).rhs_it)).first == *k;
            let rhs_val_ptr: *const i32 = if has_rhs { &raw const (*KnaMapConstIteratorI32_8::arrow((*this).rhs_it)).second } else { std::ptr::null::<i32>() };
            if has_rhs {
                KnaMapConstIteratorI32_8::inc((*this).rhs_it);
            }
            if !unshared {
                let mut temp_val = *<LeafNode_2<i32, i32>>::value(*leaf, i);
                let keep: bool = if has_rhs { KnaMapDestructivelyMergeWithClosureI32RunRandomizedDifferentialAgainstStdMapClosureRunRandomizedDifferentialAgainstStdMapClosure_4::call::<*const i32, *mut i32, i32>((*this).eval_entry, k, &raw mut temp_val, *rhs_val_ptr) } else { KnaMapTestRunRandomizedDifferentialAgainstStdMapClosure8_5::call((*this).keep_lhs_only, k, &raw mut temp_val) };
                if !keep {
                    continue;
                }
                if write_idx == i && KnaMap_2::<i32, i32, 8, 9>::value_equals(temp_val, *<LeafNode_2<i32, i32>>::value(*leaf, i)) {
                    write_idx += 1;
                    continue;
                }
                unshare_fn(leaf);
                unshared = true;
                if write_idx != i {
                    (*<LeafNode_2<i32, i32>>::entries_mut(*leaf).add(write_idx)).first = *<LeafNode_2<i32, i32>>::key(*leaf, i);
                }
                *<LeafNode_2<i32, i32>>::value(*leaf, {
                    let v = write_idx;
                    write_idx = v.wrapping_add(1);
                    v
                }) = temp_val;
                continue;
            }
            let keep: bool = if has_rhs { KnaMapDestructivelyMergeWithClosureI32RunRandomizedDifferentialAgainstStdMapClosureRunRandomizedDifferentialAgainstStdMapClosure_4::call::<*const i32, *mut i32, i32>((*this).eval_entry, k, <LeafNode_2<i32, i32>>::value(*leaf, i), *rhs_val_ptr) } else { KnaMapTestRunRandomizedDifferentialAgainstStdMapClosure8_5::call((*this).keep_lhs_only, k, <LeafNode_2<i32, i32>>::value(*leaf, i)) };
            if keep {
                if write_idx != i {
                    pair::<i32, i32>::assign_move(<LeafNode_2<i32, i32>>::entries_mut(*leaf).add(write_idx), <LeafNode_2<i32, i32>>::entries_mut(*leaf).add(i));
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
            let k = LeafNode_2::<i32, MockNodeInfo, 4>::key(*leaf, i);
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
                std::ptr::null::<MockNodeInfo>()
            };
            if has_rhs {
                KnaMapConstIteratorMockNodeInfo::inc((*this).rhs_it);
            }
            if !has_rhs {
                continue;
            }
            if !unshared {
                let mut temp_val = *LeafNode_2::<i32, MockNodeInfo, 4>::value(*leaf, i);
                let keep: bool = if has_rhs {
                    KnaMapDestructivelyMergeWithClosureMockNodeInfo::call::<
                        *const i32,
                        *mut MockNodeInfo,
                        *const MockNodeInfo,
                    >((*this).eval_entry, k, &raw mut temp_val, rhs_val_ptr)
                } else {
                    (*(*this).keep_lhs_only).call::<i32, MockNodeInfo>(k, &raw mut temp_val)
                };
                if !keep {
                    continue;
                }
                if write_idx == i
                    && KnaMap_2::<i32, MockNodeInfo, 4, 5>::value_equals(
                        temp_val,
                        *LeafNode_2::<i32, MockNodeInfo, 4>::value(*leaf, i),
                    )
                {
                    write_idx += 1;
                    continue;
                }
                unshare_fn(leaf);
                unshared = true;
                if write_idx != i {
                    (*LeafNode_2::<i32, MockNodeInfo, 4>::entries_mut(*leaf).add(write_idx)).first =
                        *LeafNode_2::<i32, MockNodeInfo, 4>::key(*leaf, i);
                }
                MockNodeInfo::assign_move(
                    LeafNode_2::<i32, MockNodeInfo, 4>::value(*leaf, write_idx),
                    &raw mut temp_val,
                );
                write_idx = write_idx.wrapping_add(1);
                continue;
            }
            let keep: bool = if has_rhs {
                KnaMapDestructivelyMergeWithClosureMockNodeInfo::call::<
                    *const i32,
                    *mut MockNodeInfo,
                    *const MockNodeInfo,
                >(
                    (*this).eval_entry, k, LeafNode_2::<i32, MockNodeInfo, 4>::value(*leaf, i), rhs_val_ptr
                )
            } else {
                (*(*this).keep_lhs_only)
                    .call::<i32, MockNodeInfo>(k, LeafNode_2::<i32, MockNodeInfo, 4>::value(*leaf, i))
            };
            if keep {
                if write_idx != i {
                    pair::<i32, MockNodeInfo>::assign_move(
                        LeafNode_2::<i32, MockNodeInfo, 4>::entries_mut(*leaf).add(write_idx),
                        LeafNode_2::<i32, MockNodeInfo, 4>::entries_mut(*leaf).add(i),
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
            let k = LeafNode_2::<i32, MockNodeInfo, 4>::key(*leaf, i);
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
                std::ptr::null::<MockNodeInfo>()
            };
            if has_rhs {
                KnaMapConstIteratorMockNodeInfo::inc((*this).rhs_it);
            }
            if !has_rhs {
                continue;
            }
            if !unshared {
                let mut temp_val = *LeafNode_2::<i32, MockNodeInfo, 4>::value(*leaf, i);
                let keep: bool = if has_rhs {
                    KnaMapDestructivelyMergeWithClosureMockNodeInfo_2::call::<
                        *const i32,
                        MockNodeInfo,
                        *const MockNodeInfo,
                    >((*this).eval_entry, k, temp_val, rhs_val_ptr)
                } else {
                    (*(*this).keep_lhs_only).call::<i32, MockNodeInfo>(k, &raw mut temp_val)
                };
                if !keep {
                    continue;
                }
                if write_idx == i
                    && KnaMap_2::<i32, MockNodeInfo, 4, 5>::value_equals(
                        temp_val,
                        *LeafNode_2::<i32, MockNodeInfo, 4>::value(*leaf, i),
                    )
                {
                    write_idx += 1;
                    continue;
                }
                unshare_fn(leaf);
                unshared = true;
                if write_idx != i {
                    (*LeafNode_2::<i32, MockNodeInfo, 4>::entries_mut(*leaf).add(write_idx)).first =
                        *LeafNode_2::<i32, MockNodeInfo, 4>::key(*leaf, i);
                }
                MockNodeInfo::assign_move(
                    LeafNode_2::<i32, MockNodeInfo, 4>::value(*leaf, write_idx),
                    &raw mut temp_val,
                );
                write_idx = write_idx.wrapping_add(1);
                continue;
            }
            let keep: bool = if has_rhs {
                KnaMapDestructivelyMergeWithClosureMockNodeInfo_2::call::<*const i32, MockNodeInfo, *const MockNodeInfo>(
                    (*this).eval_entry,
                    k,
                    *LeafNode_2::<i32, MockNodeInfo, 4>::value(*leaf, i),
                    rhs_val_ptr,
                )
            } else {
                (*(*this).keep_lhs_only)
                    .call::<i32, MockNodeInfo>(k, LeafNode_2::<i32, MockNodeInfo, 4>::value(*leaf, i))
            };
            if keep {
                if write_idx != i {
                    pair::<i32, MockNodeInfo>::assign_move(
                        LeafNode_2::<i32, MockNodeInfo, 4>::entries_mut(*leaf).add(write_idx),
                        LeafNode_2::<i32, MockNodeInfo, 4>::entries_mut(*leaf).add(i),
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
                std::ptr::null::<KnaMap_2<i32, i32, 4, 5>>()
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
                    && KnaMap_2::<i32, i32, 4, 5>::is_shared_with(LeafNodeI32::value(*leaf, i), rhs_val_ptr)
                    && !KnaMap_2::<i32, i32, 4, 5>::empty(LeafNodeI32::value(*leaf, i))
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
                rt::scoped!(KnaMap_2<i32, i32, 4, 5>, temp_val = KnaMap_2::<i32, i32, 4, 5>::new_copy(LeafNodeI32::value(*leaf, i)));
                let keep: bool = if has_rhs {
                    KnaMapDestructivelyMergeWithClosureI32KnaMap::call::<
                        *const i32,
                        *mut KnaMap_2<i32, i32, 4, 5>,
                        *const KnaMap_2<i32, i32, 4, 5>,
                    >((*this).eval_entry, k, &raw mut temp_val, rhs_val_ptr)
                } else {
                    (*(*this).keep_lhs_only).call::<i32, KnaMap_2<i32, i32, 4, 5>>(k, &raw mut temp_val)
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
                KnaMap_2::<i32, i32, 4, 5>::assign_move(LeafNodeI32::value(*leaf, write_idx), &raw mut temp_val);
                write_idx = write_idx.wrapping_add(1);
                continue;
            }
            let keep: bool = if has_rhs {
                KnaMapDestructivelyMergeWithClosureI32KnaMap::call::<
                    *const i32,
                    *mut KnaMap_2<i32, i32, 4, 5>,
                    *const KnaMap_2<i32, i32, 4, 5>,
                >((*this).eval_entry, k, LeafNodeI32::value(*leaf, i), rhs_val_ptr)
            } else {
                (*(*this).keep_lhs_only).call::<i32, KnaMap_2<i32, i32, 4, 5>>(k, LeafNodeI32::value(*leaf, i))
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

#[cfg(feature = "v8")]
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
            let k = <LeafNode<pair<*mut ValueNode, *mut ValueNode>, *mut ValueNode>>::key(*leaf, i);
            while KnaMapConstIteratorValueNodePair::ne((*this).rhs_it, (*this).rhs_end)
                && lt_strong_ordering_2(
                    cmp::<*mut ValueNode, *mut ValueNode>(
                        (*KnaMapConstIteratorValueNodePair::arrow((*this).rhs_it)).first,
                        *k,
                    ),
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
                std::ptr::null::<*mut ValueNode>()
            };
            if has_rhs {
                KnaMapConstIteratorValueNodePair::inc((*this).rhs_it);
            }
            if !has_rhs {
                continue;
            }
            if !unshared {
                let mut temp_val = *<LeafNode<pair<*mut ValueNode, *mut ValueNode>, *mut ValueNode>>::value(*leaf, i);
                let keep: bool = if has_rhs {
                    KnaMapDestructivelyMergeWithClosureValueNodeDefaultMergeFuncPair::call_value_node(
                        (*this).eval_entry,
                        k,
                        &raw mut temp_val,
                        *rhs_val_ptr,
                    )
                } else {
                    (*(*this).keep_lhs_only)
                        .call::<pair<*mut ValueNode, *mut ValueNode>, *mut ValueNode>(k, &raw mut temp_val)
                };
                if !keep {
                    continue;
                }
                if write_idx == i
                    && KnaMapValueNode::value_equals(
                        temp_val,
                        *<LeafNode<pair<*mut ValueNode, *mut ValueNode>, *mut ValueNode>>::value(*leaf, i),
                    )
                {
                    write_idx += 1;
                    continue;
                }
                unshare_fn(leaf);
                unshared = true;
                if write_idx != i {
                    pair::<*mut ValueNode, *mut ValueNode>::assign(
                        &raw mut (*<LeafNode<pair<*mut ValueNode, *mut ValueNode>, *mut ValueNode>>::entries_mut(
                            *leaf,
                        )
                        .add(write_idx))
                        .first,
                        <LeafNode<pair<*mut ValueNode, *mut ValueNode>, *mut ValueNode>>::key(*leaf, i),
                    );
                }
                *<LeafNode<pair<*mut ValueNode, *mut ValueNode>, *mut ValueNode>>::value(*leaf, {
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
                    <LeafNode<pair<*mut ValueNode, *mut ValueNode>, *mut ValueNode>>::value(*leaf, i),
                    *rhs_val_ptr,
                )
            } else {
                (*(*this).keep_lhs_only).call::<pair<*mut ValueNode, *mut ValueNode>, *mut ValueNode>(
                    k,
                    <LeafNode<pair<*mut ValueNode, *mut ValueNode>, *mut ValueNode>>::value(*leaf, i),
                )
            };
            if keep {
                if write_idx != i {
                    pair::<pair<*mut ValueNode, *mut ValueNode>, *mut ValueNode>::assign_move_pair_move(
                        <LeafNode<pair<*mut ValueNode, *mut ValueNode>, *mut ValueNode>>::entries_mut(*leaf)
                            .add(write_idx),
                        <LeafNode<pair<*mut ValueNode, *mut ValueNode>, *mut ValueNode>>::entries_mut(*leaf).add(i),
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

#[cfg(feature = "v8")]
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
            let k = <LeafNode<TupleValueNode, *mut ValueNode>>::key(*leaf, i);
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
                std::ptr::null::<*mut ValueNode>()
            };
            if has_rhs {
                KnaMapConstIteratorValueNodeTuple::inc((*this).rhs_it);
            }
            if !has_rhs {
                continue;
            }
            if !unshared {
                let mut temp_val = *<LeafNode<TupleValueNode, *mut ValueNode>>::value(*leaf, i);
                let keep: bool = if has_rhs {
                    <KnaMapDestructivelyMergeWithClosure_2<
                        TupleValueNode,
                        *mut ValueNode,
                        8,
                        MergeFunc,
                        NeverKeepLhsOnly,
                    >>::call_value_node_2((*this).eval_entry, k, &raw mut temp_val, rhs_val_ptr)
                } else {
                    (*(*this).keep_lhs_only).call::<TupleValueNode, *mut ValueNode>(k, &raw mut temp_val)
                };
                if !keep {
                    continue;
                }
                if write_idx == i
                    && KnaMap::<TupleValueNode, *mut ValueNode, 8, 9>::value_equals(
                        temp_val,
                        *<LeafNode<TupleValueNode, *mut ValueNode>>::value(*leaf, i),
                    )
                {
                    write_idx += 1;
                    continue;
                }
                unshare_fn(leaf);
                unshared = true;
                if write_idx != i {
                    TupleValueNode::assign(
                        &raw mut (*<LeafNode<TupleValueNode, *mut ValueNode>>::entries_mut(*leaf).add(write_idx)).first,
                        <LeafNode<TupleValueNode, *mut ValueNode>>::key(*leaf, i),
                    );
                }
                *<LeafNode<TupleValueNode, *mut ValueNode>>::value(*leaf, {
                    let v = write_idx;
                    write_idx = v.wrapping_add(1);
                    v
                }) = temp_val;
                continue;
            }
            let keep: bool = if has_rhs {
                <KnaMapDestructivelyMergeWithClosure_2<TupleValueNode, *mut ValueNode, 8, MergeFunc, NeverKeepLhsOnly>>::call_value_node_2((*this).eval_entry, k, <LeafNode<TupleValueNode, *mut ValueNode>>::value(*leaf, i), rhs_val_ptr)
            } else {
                (*(*this).keep_lhs_only).call::<TupleValueNode, *mut ValueNode>(
                    k,
                    <LeafNode<TupleValueNode, *mut ValueNode>>::value(*leaf, i),
                )
            };
            if keep {
                if write_idx != i {
                    pair::<TupleValueNode, *mut ValueNode>::assign_move_pair_move(
                        <LeafNode<TupleValueNode, *mut ValueNode>>::entries_mut(*leaf).add(write_idx),
                        <LeafNode<TupleValueNode, *mut ValueNode>>::entries_mut(*leaf).add(i),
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

#[cfg(feature = "v8")]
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
            let k = <LeafNode<TupleValueNode, *mut ValueNode>>::key(*leaf, i);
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
                std::ptr::null::<*mut ValueNode>()
            };
            if has_rhs {
                KnaMapConstIteratorValueNodeTuple::inc((*this).rhs_it);
            }
            if !has_rhs {
                continue;
            }
            if !unshared {
                let mut temp_val = *<LeafNode<TupleValueNode, *mut ValueNode>>::value(*leaf, i);
                let keep: bool = if has_rhs {
                    KnaMapDestructivelyMergeWithClosureValueNodeDefaultMergeFuncTuple::call_value_node(
                        (*this).eval_entry,
                        k,
                        &raw mut temp_val,
                        *rhs_val_ptr,
                    )
                } else {
                    (*(*this).keep_lhs_only).call::<TupleValueNode, *mut ValueNode>(k, &raw mut temp_val)
                };
                if !keep {
                    continue;
                }
                if write_idx == i
                    && KnaMap::<TupleValueNode, *mut ValueNode, 8, 9>::value_equals(
                        temp_val,
                        *<LeafNode<TupleValueNode, *mut ValueNode>>::value(*leaf, i),
                    )
                {
                    write_idx += 1;
                    continue;
                }
                unshare_fn(leaf);
                unshared = true;
                if write_idx != i {
                    TupleValueNode::assign(
                        &raw mut (*<LeafNode<TupleValueNode, *mut ValueNode>>::entries_mut(*leaf).add(write_idx)).first,
                        <LeafNode<TupleValueNode, *mut ValueNode>>::key(*leaf, i),
                    );
                }
                *<LeafNode<TupleValueNode, *mut ValueNode>>::value(*leaf, {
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
                    <LeafNode<TupleValueNode, *mut ValueNode>>::value(*leaf, i),
                    *rhs_val_ptr,
                )
            } else {
                (*(*this).keep_lhs_only).call::<TupleValueNode, *mut ValueNode>(
                    k,
                    <LeafNode<TupleValueNode, *mut ValueNode>>::value(*leaf, i),
                )
            };
            if keep {
                if write_idx != i {
                    pair::<TupleValueNode, *mut ValueNode>::assign_move_pair_move(
                        <LeafNode<TupleValueNode, *mut ValueNode>>::entries_mut(*leaf).add(write_idx),
                        <LeafNode<TupleValueNode, *mut ValueNode>>::entries_mut(*leaf).add(i),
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
            let k = LeafNode_2::<u32, MockAvailableExpression, 4>::key(*leaf, i);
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
                std::ptr::null::<MockAvailableExpression>()
            };
            if has_rhs {
                KnaMapConstIteratorMockAvailableExpression::inc((*this).rhs_it);
            }
            if !has_rhs {
                continue;
            }
            if !unshared {
                let mut temp_val = *LeafNode_2::<u32, MockAvailableExpression, 4>::value(*leaf, i);
                let keep: bool = if has_rhs {
                    <KnaMapDestructivelyMergeWithClosure_2<u32, MockAvailableExpression, 4, MergeFunc, NeverKeepLhsOnly>>::call::<*const u32, MockAvailableExpression, MockAvailableExpression>((*this).eval_entry, k, temp_val, *rhs_val_ptr)
                } else {
                    (*(*this).keep_lhs_only).call::<u32, MockAvailableExpression>(k, &raw mut temp_val)
                };
                if !keep {
                    continue;
                }
                if write_idx == i
                    && KnaMap_2::<u32, MockAvailableExpression, 4, 5>::value_equals(
                        temp_val,
                        *LeafNode_2::<u32, MockAvailableExpression, 4>::value(*leaf, i),
                    )
                {
                    write_idx += 1;
                    continue;
                }
                unshare_fn(leaf);
                unshared = true;
                if write_idx != i {
                    (*LeafNode_2::<u32, MockAvailableExpression, 4>::entries_mut(*leaf).add(write_idx)).first =
                        *LeafNode_2::<u32, MockAvailableExpression, 4>::key(*leaf, i);
                }
                *LeafNode_2::<u32, MockAvailableExpression, 4>::value(*leaf, write_idx) = temp_val;
                write_idx = write_idx.wrapping_add(1);
                continue;
            }
            let keep: bool = if has_rhs {
                <KnaMapDestructivelyMergeWithClosure_2<u32, MockAvailableExpression, 4, MergeFunc, NeverKeepLhsOnly>>::call::<*const u32, MockAvailableExpression, MockAvailableExpression>((*this).eval_entry, k, *LeafNode_2::<u32, MockAvailableExpression, 4>::value(*leaf, i), *rhs_val_ptr)
            } else {
                (*(*this).keep_lhs_only).call::<u32, MockAvailableExpression>(
                    k,
                    LeafNode_2::<u32, MockAvailableExpression, 4>::value(*leaf, i),
                )
            };
            if keep {
                if write_idx != i {
                    pair::<u32, MockAvailableExpression>::assign_move(
                        LeafNode_2::<u32, MockAvailableExpression, 4>::entries_mut(*leaf).add(write_idx),
                        LeafNode_2::<u32, MockAvailableExpression, 4>::entries_mut(*leaf).add(i),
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

#[cfg(feature = "v8")]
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
            let k = <LeafNode<u32, AvailableExpression>>::key(*leaf, i);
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
                std::ptr::null::<AvailableExpression>()
            };
            if has_rhs {
                KnaMapConstIteratorAvailableExpression::inc((*this).rhs_it);
            }
            if !has_rhs {
                continue;
            }
            if !unshared {
                let mut temp_val = *<LeafNode<u32, AvailableExpression>>::value(*leaf, i);
                let keep: bool = if has_rhs {
                    KnaMapDestructivelyMergeWithClosureAvailableExpression::call::<
                        u32,
                        AvailableExpression,
                        *const AvailableExpression,
                    >((*this).eval_entry, *k, temp_val, rhs_val_ptr)
                } else {
                    (*(*this).keep_lhs_only).call::<u32, AvailableExpression>(k, &raw mut temp_val)
                };
                if !keep {
                    continue;
                }
                if write_idx == i
                    && KnaMap::<u32, AvailableExpression, 8, 9>::value_equals(
                        temp_val,
                        *<LeafNode<u32, AvailableExpression>>::value(*leaf, i),
                    )
                {
                    write_idx += 1;
                    continue;
                }
                unshare_fn(leaf);
                unshared = true;
                if write_idx != i {
                    (*<LeafNode<u32, AvailableExpression>>::entries_mut(*leaf).add(write_idx)).first =
                        *<LeafNode<u32, AvailableExpression>>::key(*leaf, i);
                }
                *<LeafNode<u32, AvailableExpression>>::value(*leaf, write_idx) = temp_val;
                write_idx = write_idx.wrapping_add(1);
                continue;
            }
            let keep: bool = if has_rhs {
                KnaMapDestructivelyMergeWithClosureAvailableExpression::call::<
                    u32,
                    AvailableExpression,
                    *const AvailableExpression,
                >(
                    (*this).eval_entry, *k, *<LeafNode<u32, AvailableExpression>>::value(*leaf, i), rhs_val_ptr
                )
            } else {
                (*(*this).keep_lhs_only)
                    .call::<u32, AvailableExpression>(k, <LeafNode<u32, AvailableExpression>>::value(*leaf, i))
            };
            if keep {
                if write_idx != i {
                    pair::<u32, AvailableExpression>::assign_move(
                        <LeafNode<u32, AvailableExpression>>::entries_mut(*leaf).add(write_idx),
                        <LeafNode<u32, AvailableExpression>>::entries_mut(*leaf).add(i),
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

#[cfg(feature = "v8")]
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
                std::ptr::null::<KnaMap<*mut ValueNode, *mut ValueNode, 8, 9>>()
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
                    && KnaMap::<*mut ValueNode, *mut ValueNode, 8, 9>::is_shared_with(
                        LeafNodePropertyKey::value(*leaf, i),
                        rhs_val_ptr,
                    )
                    && !KnaMap::<*mut ValueNode, *mut ValueNode, 8, 9>::empty(LeafNodePropertyKey::value(*leaf, i))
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
                    temp_val =
                        KnaMap::<*mut ValueNode, *mut ValueNode, 8, 9>::new_copy(LeafNodePropertyKey::value(*leaf, i))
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
                    (*(*this).keep_lhs_only)
                        .call::<PropertyKey, KnaMap<*mut ValueNode, *mut ValueNode, 8, 9>>(k, &raw mut temp_val)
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
                KnaMap::<*mut ValueNode, *mut ValueNode, 8, 9>::assign_move(
                    LeafNodePropertyKey::value(*leaf, write_idx),
                    &raw mut temp_val,
                );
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
                (*(*this).keep_lhs_only).call::<PropertyKey, KnaMap<*mut ValueNode, *mut ValueNode, 8, 9>>(
                    k,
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

#[cfg(feature = "v8")]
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
                std::ptr::null::<KnaMap<*mut ValueNode, *mut ValueNode, 8, 9>>()
            };
            if has_rhs {
                KnaMapConstIteratorValueNodeKnaMap::inc((*this).rhs_it);
            }
            if !unshared {
                rt::scoped!(
                    KnaMap<*mut ValueNode, *mut ValueNode, 8, 9>,
                    temp_val =
                        KnaMap::<*mut ValueNode, *mut ValueNode, 8, 9>::new_copy(LeafNodePropertyKey::value(*leaf, i))
                );
                let keep: bool = if has_rhs {
                    KnaMapDestructivelyMergeWithClosureValueNodeKnaMapMergeForLoopClosureMergeForLoopClosure_2::call::<
                        PropertyKey,
                        *mut KnaMap<*mut ValueNode, *mut ValueNode, 8, 9>,
                        *const KnaMap<*mut ValueNode, *mut ValueNode, 8, 9>,
                    >((*this).eval_entry, *k, &raw mut temp_val, rhs_val_ptr)
                } else {
                    KnownNodeAspectsMergeForLoopClosure_5::call((*this).keep_lhs_only, *k, &raw mut temp_val)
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
                KnaMap::<*mut ValueNode, *mut ValueNode, 8, 9>::assign_move(
                    LeafNodePropertyKey::value(*leaf, write_idx),
                    &raw mut temp_val,
                );
                write_idx = write_idx.wrapping_add(1);
                continue;
            }
            let keep: bool = if has_rhs {
                KnaMapDestructivelyMergeWithClosureValueNodeKnaMapMergeForLoopClosureMergeForLoopClosure_2::call::<
                    PropertyKey,
                    *mut KnaMap<*mut ValueNode, *mut ValueNode, 8, 9>,
                    *const KnaMap<*mut ValueNode, *mut ValueNode, 8, 9>,
                >((*this).eval_entry, *k, LeafNodePropertyKey::value(*leaf, i), rhs_val_ptr)
            } else {
                KnownNodeAspectsMergeForLoopClosure_5::call(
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

#[cfg(feature = "v8")]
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
            let k = <LeafNode<*mut ValueNode, NodeInfo>>::key(*leaf, i);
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
                std::ptr::null::<NodeInfo>()
            };
            if has_rhs {
                KnaMapConstIteratorNodeInfo::inc((*this).rhs_it);
            }
            if !has_rhs {
                continue;
            }
            if !unshared {
                let mut temp_val = *<LeafNode<*mut ValueNode, NodeInfo>>::value(*leaf, i);
                let keep: bool = if has_rhs {
                    KnaMapDestructivelyMergeWithClosureNodeInfo::call::<*mut ValueNode, *mut NodeInfo, *const NodeInfo>(
                        (*this).eval_entry,
                        *k,
                        &raw mut temp_val,
                        rhs_val_ptr,
                    )
                } else {
                    (*(*this).keep_lhs_only).call::<*mut ValueNode, NodeInfo>(k, &raw mut temp_val)
                };
                if !keep {
                    continue;
                }
                if write_idx == i
                    && KnaMap::<*mut ValueNode, NodeInfo, 8, 9>::value_equals(
                        &raw const temp_val,
                        <LeafNode<*mut ValueNode, NodeInfo>>::value(*leaf, i),
                    )
                {
                    write_idx += 1;
                    continue;
                }
                unshare_fn(leaf);
                unshared = true;
                if write_idx != i {
                    (*<LeafNode<*mut ValueNode, NodeInfo>>::entries_mut(*leaf).add(write_idx)).first =
                        *<LeafNode<*mut ValueNode, NodeInfo>>::key(*leaf, i);
                }
                *<LeafNode<*mut ValueNode, NodeInfo>>::value(*leaf, write_idx) = temp_val;
                write_idx = write_idx.wrapping_add(1);
                continue;
            }
            let keep: bool = if has_rhs {
                KnaMapDestructivelyMergeWithClosureNodeInfo::call::<*mut ValueNode, *mut NodeInfo, *const NodeInfo>(
                    (*this).eval_entry,
                    *k,
                    <LeafNode<*mut ValueNode, NodeInfo>>::value(*leaf, i),
                    rhs_val_ptr,
                )
            } else {
                (*(*this).keep_lhs_only)
                    .call::<*mut ValueNode, NodeInfo>(k, <LeafNode<*mut ValueNode, NodeInfo>>::value(*leaf, i))
            };
            if keep {
                if write_idx != i {
                    pair::<*mut ValueNode, NodeInfo>::assign_move(
                        <LeafNode<*mut ValueNode, NodeInfo>>::entries_mut(*leaf).add(write_idx),
                        <LeafNode<*mut ValueNode, NodeInfo>>::entries_mut(*leaf).add(i),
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

#[cfg(feature = "v8")]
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
            let k = <LeafNode<*mut ValueNode, *mut ValueNode>>::key(*leaf, i);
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
                std::ptr::null::<*mut ValueNode>()
            };
            if has_rhs {
                KnaMapConstIteratorValueNode::inc((*this).rhs_it);
            }
            if !has_rhs {
                continue;
            }
            if !unshared {
                let mut temp_val = *<LeafNode<*mut ValueNode, *mut ValueNode>>::value(*leaf, i);
                let keep: bool = if has_rhs {
                    KnaMapDestructivelyMergeWithClosureValueNodeMergeForLoopClosure::call_merge_for_loop_closure(
                        (*this).eval_entry,
                        k,
                        &raw mut temp_val,
                        rhs_val_ptr,
                    )
                } else {
                    (*(*this).keep_lhs_only).call::<*mut ValueNode, *mut ValueNode>(k, &raw mut temp_val)
                };
                if !keep {
                    continue;
                }
                if write_idx == i
                    && KnaMap::<*mut ValueNode, *mut ValueNode, 8, 9>::value_equals(
                        temp_val,
                        *<LeafNode<*mut ValueNode, *mut ValueNode>>::value(*leaf, i),
                    )
                {
                    write_idx += 1;
                    continue;
                }
                unshare_fn(leaf);
                unshared = true;
                if write_idx != i {
                    (*<LeafNode<*mut ValueNode, *mut ValueNode>>::entries_mut(*leaf).add(write_idx)).first =
                        *<LeafNode<*mut ValueNode, *mut ValueNode>>::key(*leaf, i);
                }
                *<LeafNode<*mut ValueNode, *mut ValueNode>>::value(*leaf, {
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
                    <LeafNode<*mut ValueNode, *mut ValueNode>>::value(*leaf, i),
                    rhs_val_ptr,
                )
            } else {
                (*(*this).keep_lhs_only).call::<*mut ValueNode, *mut ValueNode>(
                    k,
                    <LeafNode<*mut ValueNode, *mut ValueNode>>::value(*leaf, i),
                )
            };
            if keep {
                if write_idx != i {
                    pair::<*mut ValueNode, *mut ValueNode>::assign_move(
                        <LeafNode<*mut ValueNode, *mut ValueNode>>::entries_mut(*leaf).add(write_idx),
                        <LeafNode<*mut ValueNode, *mut ValueNode>>::entries_mut(*leaf).add(i),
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

#[cfg(feature = "v8")]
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
            let k = <LeafNode<*mut ValueNode, *mut ValueNode>>::key(*leaf, i);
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
                std::ptr::null::<*mut ValueNode>()
            };
            if has_rhs {
                KnaMapConstIteratorValueNode::inc((*this).rhs_it);
            }
            if !unshared {
                let mut temp_val = *<LeafNode<*mut ValueNode, *mut ValueNode>>::value(*leaf, i);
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
                        *<LeafNode<*mut ValueNode, *mut ValueNode>>::value(*leaf, i),
                    )
                {
                    write_idx += 1;
                    continue;
                }
                unshare_fn(leaf);
                unshared = true;
                if write_idx != i {
                    (*<LeafNode<*mut ValueNode, *mut ValueNode>>::entries_mut(*leaf).add(write_idx)).first =
                        *<LeafNode<*mut ValueNode, *mut ValueNode>>::key(*leaf, i);
                }
                *<LeafNode<*mut ValueNode, *mut ValueNode>>::value(*leaf, {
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
                    <LeafNode<*mut ValueNode, *mut ValueNode>>::value(*leaf, i),
                    rhs_val_ptr,
                )
            } else {
                KnownNodeAspectsMergeForLoopClosure::call(
                    (*this).keep_lhs_only,
                    *k,
                    <LeafNode<*mut ValueNode, *mut ValueNode>>::value(*leaf, i),
                )
            };
            if keep {
                if write_idx != i {
                    pair::<*mut ValueNode, *mut ValueNode>::assign_move(
                        <LeafNode<*mut ValueNode, *mut ValueNode>>::entries_mut(*leaf).add(write_idx),
                        <LeafNode<*mut ValueNode, *mut ValueNode>>::entries_mut(*leaf).add(i),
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

#[cfg(feature = "v8")]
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
            let k = <LeafNode<*mut ValueNode, *mut ValueNode>>::key(*leaf, i);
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
                std::ptr::null::<*mut ValueNode>()
            };
            if has_rhs {
                KnaMapConstIteratorValueNode::inc((*this).rhs_it);
            }
            if !has_rhs {
                continue;
            }
            if !unshared {
                let mut temp_val = *<LeafNode<*mut ValueNode, *mut ValueNode>>::value(*leaf, i);
                let keep: bool = if has_rhs {
                    KnaMapDestructivelyMergeWithClosureValueNodeDefaultMergeFunc::call_value_node(
                        (*this).eval_entry,
                        k,
                        &raw mut temp_val,
                        *rhs_val_ptr,
                    )
                } else {
                    (*(*this).keep_lhs_only).call::<*mut ValueNode, *mut ValueNode>(k, &raw mut temp_val)
                };
                if !keep {
                    continue;
                }
                if write_idx == i
                    && KnaMap::<*mut ValueNode, *mut ValueNode, 8, 9>::value_equals(
                        temp_val,
                        *<LeafNode<*mut ValueNode, *mut ValueNode>>::value(*leaf, i),
                    )
                {
                    write_idx += 1;
                    continue;
                }
                unshare_fn(leaf);
                unshared = true;
                if write_idx != i {
                    (*<LeafNode<*mut ValueNode, *mut ValueNode>>::entries_mut(*leaf).add(write_idx)).first =
                        *<LeafNode<*mut ValueNode, *mut ValueNode>>::key(*leaf, i);
                }
                *<LeafNode<*mut ValueNode, *mut ValueNode>>::value(*leaf, {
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
                    <LeafNode<*mut ValueNode, *mut ValueNode>>::value(*leaf, i),
                    *rhs_val_ptr,
                )
            } else {
                (*(*this).keep_lhs_only).call::<*mut ValueNode, *mut ValueNode>(
                    k,
                    <LeafNode<*mut ValueNode, *mut ValueNode>>::value(*leaf, i),
                )
            };
            if keep {
                if write_idx != i {
                    pair::<*mut ValueNode, *mut ValueNode>::assign_move(
                        <LeafNode<*mut ValueNode, *mut ValueNode>>::entries_mut(*leaf).add(write_idx),
                        <LeafNode<*mut ValueNode, *mut ValueNode>>::entries_mut(*leaf).add(i),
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
impl<Value: Copy, const MAX_KEYS: usize, const N: usize> KnaMap_2<i32, Value, MAX_KEYS, N> {
    #[inline]
    pub unsafe fn find_child_index(node: *const InternalNode<i32, Value, MAX_KEYS, N>, k: *const i32) -> usize {
        let mut i: usize = 0;
        let count = (*node).base.num_keys as usize;
        let keys = InternalNode::<i32, Value, MAX_KEYS, N>::keys(node);
        while i < count && *k >= *keys.add(i) {
            i += 1;
        }
        i
    }

    #[inline]
    pub unsafe fn lower_bound(leaf: *const LeafNode_2<i32, Value, MAX_KEYS>, k: *const i32) -> usize {
        let mut i: usize = 0;
        let count = (*leaf).base.num_keys as usize;
        let entries = LeafNode_2::<i32, Value, MAX_KEYS>::entries(leaf);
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
        if pos < (*leaf).base.num_keys as usize && *LeafNode_2::<i32, Value, MAX_KEYS>::key(leaf, pos) == *k {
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
            *(path as *mut PathEntry<i32, Value, MAX_KEYS, N>).add(depth) = PathEntry::<i32, Value, MAX_KEYS, N> {
                parent: internal,
                child_idx: idx as u16,
                _of: std::marker::PhantomData,
            };
            depth = depth.wrapping_add(1);
            curr = *(&raw mut (*internal).children as *mut *mut TreeNodeBase<i32, Value, MAX_KEYS>).add(idx);
        }
        let mut leaf = curr as *mut LeafNode_2<i32, Value, MAX_KEYS>;
        let pos = Self::lower_bound(leaf, k);
        leaf = Self::unshare_path_to_leaf(this, path as *mut PathEntry<i32, Value, MAX_KEYS, N>, depth, leaf);
        if pos < (*leaf).base.num_keys as usize && *LeafNode_2::<i32, Value, MAX_KEYS>::key(leaf, pos) == *k {
            return pair::with_u1(LeafNode_2::<i32, Value, MAX_KEYS>::entries_mut(leaf).add(pos), false);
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
        let left_entries = LeafNode_2::<i32, Value, MAX_KEYS>::entries_mut(leaf);
        let right_entries = LeafNode_2::<i32, Value, MAX_KEYS>::entries_mut(right);
        let inserted_ptr: *mut pair<i32, Value> = if pos <= K {
            for i in 0..K {
                rt::new_at(right_entries.add(i), *left_entries.add(K + i));
            }
            (*right).base.num_keys = K as u16;
            (*leaf).base.num_keys = K as u16;
            <Self as InsertIntoNonFullLeaf<i32, Value, MAX_KEYS>>::insert_into_non_full_leaf(leaf, pos, k)
        } else {
            let split = K + 1;
            let right_initial: usize = MAX_KEYS - (K + 1);
            for i in 0..right_initial {
                rt::new_at(right_entries.add(i), *left_entries.add(split + i));
            }
            (*leaf).base.num_keys = split as u16;
            (*right).base.num_keys = right_initial as u16;
            <Self as InsertIntoNonFullLeaf<i32, Value, MAX_KEYS>>::insert_into_non_full_leaf(right, pos - split, k)
        };
        let mut up_key = *LeafNode_2::<i32, Value, MAX_KEYS>::key(right, 0);
        let mut up_child = right as *mut TreeNodeBase<i32, Value, MAX_KEYS>;
        let mut d = (depth as i32).wrapping_sub(1);
        while d >= 0 {
            {
                let parent = (*(path as *mut PathEntry<i32, Value, MAX_KEYS, N>).offset(d as isize)).parent;
                let idx = (*(path as *mut PathEntry<i32, Value, MAX_KEYS, N>).offset(d as isize)).child_idx as usize;
                let p_count = (*parent).base.num_keys as usize;
                if p_count < MAX_KEYS {
                    let p_keys = InternalNode::<i32, Value, MAX_KEYS, N>::keys_mut(parent);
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
                let tmp_keys = launder::<*mut i32>(&raw mut (*tmp_keys_buf).0 as *mut i32);
                rt::local!(tmp_children, [*mut TreeNodeBase<i32, Value, MAX_KEYS>; N2]);
                let p_keys = InternalNode::<i32, Value, MAX_KEYS, N>::keys_mut(parent) as *const i32;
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
                    *(tmp_children as *mut *mut TreeNodeBase<i32, Value, MAX_KEYS>).add(i + 2) =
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
                    Self::set_key(right_internal, i, *tmp_keys.add(K + 1 + i));
                    *(&raw mut (*right_internal).children as *mut *mut TreeNodeBase<i32, Value, MAX_KEYS>).add(i) =
                        *(tmp_children as *mut *mut TreeNodeBase<i32, Value, MAX_KEYS>).add(K + 1 + i);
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

#[cfg(feature = "v8")]
impl<Value: Copy> KnaMap<*mut ValueNode, Value, 8, 9> {
    #[inline]
    pub unsafe fn find_child_index(
        node: *const InternalNode<*mut ValueNode, Value, 8, 9>,
        k: *const *mut ValueNode,
    ) -> usize {
        let mut i: usize = 0;
        let count = (*node).base.num_keys as usize;
        let keys = InternalNode::<*mut ValueNode, Value, 8, 9>::keys(node);
        while i < count && *k >= *keys.add(i) {
            i += 1;
        }
        i
    }

    #[inline]
    pub unsafe fn lower_bound(leaf: *const LeafNode<*mut ValueNode, Value>, k: *const *mut ValueNode) -> usize {
        let mut i: usize = 0;
        let count = (*leaf).base.num_keys as usize;
        let entries = <LeafNode<*mut ValueNode, Value>>::entries(leaf);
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
        if pos < (*leaf).base.num_keys as usize && *<LeafNode<*mut ValueNode, Value>>::key(leaf, pos) == *k {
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
            *(path as *mut PathEntry<*mut ValueNode, Value, 8, 9>).add(depth) =
                PathEntry::<*mut ValueNode, Value, 8, 9> {
                    parent: internal,
                    child_idx: idx as u16,
                    _of: std::marker::PhantomData,
                };
            depth = depth.wrapping_add(1);
            curr = *(&raw mut (*internal).children as *mut *mut TreeNodeBase<*mut ValueNode, Value>).add(idx);
        }
        let mut leaf = curr as *mut LeafNode<*mut ValueNode, Value>;
        let pos = Self::lower_bound(leaf, k);
        leaf = Self::unshare_path_to_leaf(this, path as *mut PathEntry<*mut ValueNode, Value, 8, 9>, depth, leaf);
        if pos < (*leaf).base.num_keys as usize && *<LeafNode<*mut ValueNode, Value>>::key(leaf, pos) == *k {
            return pair::with_u1(<LeafNode<*mut ValueNode, Value>>::entries_mut(leaf).add(pos), false);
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
        let left_entries = <LeafNode<*mut ValueNode, Value>>::entries_mut(leaf);
        let right_entries = <LeafNode<*mut ValueNode, Value>>::entries_mut(right);
        let inserted_ptr: *mut pair<*mut ValueNode, Value> = if pos <= MIN_KEYS {
            for i in 0..MIN_KEYS {
                rt::new_at(right_entries.add(i), *left_entries.add(MIN_KEYS + i));
            }
            (*right).base.num_keys = MIN_KEYS as u16;
            (*leaf).base.num_keys = MIN_KEYS as u16;
            <Self as InsertIntoNonFullLeafValueNode<Value>>::insert_into_non_full_leaf(leaf, pos, k)
        } else {
            let split = MIN_KEYS + 1;
            let right_initial: usize = 8 - (MIN_KEYS + 1);
            for i in 0..right_initial {
                rt::new_at(right_entries.add(i), *left_entries.add(split + i));
            }
            (*leaf).base.num_keys = split as u16;
            (*right).base.num_keys = right_initial as u16;
            <Self as InsertIntoNonFullLeafValueNode<Value>>::insert_into_non_full_leaf(right, pos - split, k)
        };
        let mut up_key = *<LeafNode<*mut ValueNode, Value>>::key(right, 0);
        let mut up_child = right as *mut TreeNodeBase<*mut ValueNode, Value>;
        let mut d = (depth as i32).wrapping_sub(1);
        while d >= 0 {
            {
                let parent = (*(path as *mut PathEntry<*mut ValueNode, Value, 8, 9>).offset(d as isize)).parent;
                let idx =
                    (*(path as *mut PathEntry<*mut ValueNode, Value, 8, 9>).offset(d as isize)).child_idx as usize;
                let p_count = (*parent).base.num_keys as usize;
                if p_count < 8 {
                    let p_keys = InternalNode::<*mut ValueNode, Value, 8, 9>::keys_mut(parent);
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
                let tmp_keys = launder::<*mut *mut ValueNode>(&raw mut (*tmp_keys_buf).0 as *mut *mut ValueNode);
                rt::local!(tmp_children, [*mut TreeNodeBase<*mut ValueNode, Value>; 10]);
                let p_keys = InternalNode::<*mut ValueNode, Value, 8, 9>::keys_mut(parent) as *const *mut ValueNode;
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
                    *(tmp_children as *mut *mut TreeNodeBase<*mut ValueNode, Value>).add(i + 2) =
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
                    Self::set_key(right_internal, i, *tmp_keys.add(MIN_KEYS + 1 + i));
                    *(&raw mut (*right_internal).children as *mut *mut TreeNodeBase<*mut ValueNode, Value>).add(i) =
                        *(tmp_children as *mut *mut TreeNodeBase<*mut ValueNode, Value>).add(MIN_KEYS + 1 + i);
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
        Args0: ForwardAsTuple<T, Args0>,
        Self: UnshareLeaf<*mut ValueNode, Value, 8>,
    {
        if (*this).root.is_null() {
            let mut leaf = Self::alloc_leaf(this);
            let res = Self::insert_into_non_full_leaf::<Args0, T, Args0>(leaf, 0, k, args);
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
            *(path as *mut PathEntry<*mut ValueNode, Value, 8, 9>).add(depth) =
                PathEntry::<*mut ValueNode, Value, 8, 9> {
                    parent: internal,
                    child_idx: idx as u16,
                    _of: std::marker::PhantomData,
                };
            depth = depth.wrapping_add(1);
            curr = *(&raw mut (*internal).children as *mut *mut TreeNodeBase<*mut ValueNode, Value>).add(idx);
        }
        let mut leaf = curr as *mut LeafNode<*mut ValueNode, Value>;
        let pos = Self::lower_bound(leaf, k);
        leaf = Self::unshare_path_to_leaf(this, path as *mut PathEntry<*mut ValueNode, Value, 8, 9>, depth, leaf);
        if pos < (*leaf).base.num_keys as usize && *<LeafNode<*mut ValueNode, Value>>::key(leaf, pos) == *k {
            return pair::with_u1(<LeafNode<*mut ValueNode, Value>>::entries_mut(leaf).add(pos), false);
        }
        (*this).size = (*this).size.wrapping_add(1);
        if (*leaf).base.num_keys < 8 {
            return pair::with_u1(Self::insert_into_non_full_leaf::<Args0, T, Args0>(leaf, pos, k, args), true);
        }
        // Split full leaf into `leaf` (left) and `right`.
        let right = Self::alloc_leaf(this);
        let left_entries = <LeafNode<*mut ValueNode, Value>>::entries_mut(leaf);
        let right_entries = <LeafNode<*mut ValueNode, Value>>::entries_mut(right);
        let inserted_ptr: *mut pair<*mut ValueNode, Value> = if pos <= MIN_KEYS {
            for i in 0..MIN_KEYS {
                rt::new_at(right_entries.add(i), *left_entries.add(MIN_KEYS + i));
            }
            (*right).base.num_keys = MIN_KEYS as u16;
            (*leaf).base.num_keys = MIN_KEYS as u16;
            Self::insert_into_non_full_leaf::<Args0, T, Args0>(leaf, pos, k, args)
        } else {
            let split = MIN_KEYS + 1;
            let right_initial: usize = 8 - (MIN_KEYS + 1);
            for i in 0..right_initial {
                rt::new_at(right_entries.add(i), *left_entries.add(split + i));
            }
            (*leaf).base.num_keys = split as u16;
            (*right).base.num_keys = right_initial as u16;
            Self::insert_into_non_full_leaf::<Args0, T, Args0>(right, pos - split, k, args)
        };
        let mut up_key = *<LeafNode<*mut ValueNode, Value>>::key(right, 0);
        let mut up_child = right as *mut TreeNodeBase<*mut ValueNode, Value>;
        let mut d = (depth as i32).wrapping_sub(1);
        while d >= 0 {
            {
                let parent = (*(path as *mut PathEntry<*mut ValueNode, Value, 8, 9>).offset(d as isize)).parent;
                let idx =
                    (*(path as *mut PathEntry<*mut ValueNode, Value, 8, 9>).offset(d as isize)).child_idx as usize;
                let p_count = (*parent).base.num_keys as usize;
                if p_count < 8 {
                    let p_keys = InternalNode::<*mut ValueNode, Value, 8, 9>::keys_mut(parent);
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
                let tmp_keys = launder::<*mut *mut ValueNode>(&raw mut (*tmp_keys_buf).0 as *mut *mut ValueNode);
                rt::local!(tmp_children, [*mut TreeNodeBase<*mut ValueNode, Value>; 10]);
                let p_keys = InternalNode::<*mut ValueNode, Value, 8, 9>::keys_mut(parent) as *const *mut ValueNode;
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
                    *(tmp_children as *mut *mut TreeNodeBase<*mut ValueNode, Value>).add(i + 2) =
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
                    Self::set_key(right_internal, i, *tmp_keys.add(MIN_KEYS + 1 + i));
                    *(&raw mut (*right_internal).children as *mut *mut TreeNodeBase<*mut ValueNode, Value>).add(i) =
                        *(tmp_children as *mut *mut TreeNodeBase<*mut ValueNode, Value>).add(MIN_KEYS + 1 + i);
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

#[cfg(feature = "v8")]
impl KnaMap<u32, AvailableExpression, 8, 9> {
    #[inline]
    pub unsafe fn insert_impl<T: Copy, U: Copy, Args0: Copy>(
        this: *mut Self,
        k: *const u32,
        args: T,
    ) -> pair<*mut pair<u32, AvailableExpression>, bool>
    where
        pair<u32, AvailableExpression>: NewPiecewiseConstructTI32<tuple_1<*const u32>, U, *const u32, T>,
        T: ForwardAsTuple<U, Args0>,
    {
        if (*this).root.is_null() {
            let mut leaf = Self::alloc_leaf(this);
            let res = Self::insert_into_non_full_leaf::<T, U, Args0>(leaf, 0, k, args);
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
            *(path as *mut PathEntry<u32, AvailableExpression, 8, 9>).add(depth) =
                PathEntry::<u32, AvailableExpression, 8, 9> {
                    parent: internal,
                    child_idx: idx as u16,
                    _of: std::marker::PhantomData,
                };
            depth = depth.wrapping_add(1);
            curr = *(&raw mut (*internal).children as *mut *mut TreeNodeBase<u32, AvailableExpression>).add(idx);
        }
        let mut leaf = curr as *mut LeafNode<u32, AvailableExpression>;
        let pos = KnaMap::<u32, AvailableExpression, 8, 9>::lower_bound(leaf, k);
        leaf = Self::unshare_path_to_leaf(this, path as *mut PathEntry<u32, AvailableExpression, 8, 9>, depth, leaf);
        if pos < (*leaf).base.num_keys as usize && *<LeafNode<u32, AvailableExpression>>::key(leaf, pos) == *k {
            return pair::with_u1(<LeafNode<u32, AvailableExpression>>::entries_mut(leaf).add(pos), false);
        }
        (*this).size = (*this).size.wrapping_add(1);
        if (*leaf).base.num_keys < 8 {
            return pair::with_u1(Self::insert_into_non_full_leaf::<T, U, Args0>(leaf, pos, k, args), true);
        }
        // Split full leaf into `leaf` (left) and `right`.
        let right = Self::alloc_leaf(this);
        let left_entries = <LeafNode<u32, AvailableExpression>>::entries_mut(leaf);
        let right_entries = <LeafNode<u32, AvailableExpression>>::entries_mut(right);
        let inserted_ptr: *mut pair<u32, AvailableExpression> = if pos <= MIN_KEYS {
            for i in 0..MIN_KEYS {
                rt::new_at(right_entries.add(i), *left_entries.add(MIN_KEYS + i));
            }
            (*right).base.num_keys = MIN_KEYS as u16;
            (*leaf).base.num_keys = MIN_KEYS as u16;
            Self::insert_into_non_full_leaf::<T, U, Args0>(leaf, pos, k, args)
        } else {
            let split = MIN_KEYS + 1;
            let right_initial: usize = 8 - (MIN_KEYS + 1);
            for i in 0..right_initial {
                rt::new_at(right_entries.add(i), *left_entries.add(split + i));
            }
            (*leaf).base.num_keys = split as u16;
            (*right).base.num_keys = right_initial as u16;
            Self::insert_into_non_full_leaf::<T, U, Args0>(right, pos - split, k, args)
        };
        let mut up_key = *<LeafNode<u32, AvailableExpression>>::key(right, 0);
        let mut up_child = right as *mut TreeNodeBase<u32, AvailableExpression>;
        let mut d = (depth as i32).wrapping_sub(1);
        while d >= 0 {
            {
                let parent = (*(path as *mut PathEntry<u32, AvailableExpression, 8, 9>).offset(d as isize)).parent;
                let idx =
                    (*(path as *mut PathEntry<u32, AvailableExpression, 8, 9>).offset(d as isize)).child_idx as usize;
                let p_count = (*parent).base.num_keys as usize;
                if p_count < 8 {
                    let p_keys = InternalNode::<u32, AvailableExpression, 8, 9>::keys_mut(parent);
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
                let tmp_keys = launder::<*mut u32>(&raw mut (*tmp_keys_buf).0 as *mut u32);
                rt::local!(tmp_children, [*mut TreeNodeBase<u32, AvailableExpression>; 10]);
                let p_keys = InternalNode::<u32, AvailableExpression, 8, 9>::keys_mut(parent) as *const u32;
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
                    *(tmp_children as *mut *mut TreeNodeBase<u32, AvailableExpression>).add(i + 2) =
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
                    Self::set_key(right_internal, i, *tmp_keys.add(MIN_KEYS + 1 + i));
                    *(&raw mut (*right_internal).children as *mut *mut TreeNodeBase<u32, AvailableExpression>).add(i) =
                        *(tmp_children as *mut *mut TreeNodeBase<u32, AvailableExpression>).add(MIN_KEYS + 1 + i);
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

#[cfg(feature = "unittests")]
impl<Key: Copy, Value: Copy, const MAX_KEYS: usize, const N: usize> rt::Destroy for KnaMap_2<Key, Value, MAX_KEYS, N> {
    #[inline(always)]
    unsafe fn destroy(this: *mut KnaMap_2<Key, Value, MAX_KEYS, N>) {
        KnaMap_2::<Key, Value, MAX_KEYS, N>::destroy(this)
    }
}

#[cfg(feature = "v8")]
impl<Key: Copy, Value: Copy, const MAX_KEYS: usize, const N: usize> rt::Destroy for KnaMap<Key, Value, MAX_KEYS, N>
where
    KnaMap<Key, Value, MAX_KEYS, N>: Release<Key, Value, MAX_KEYS>,
{
    #[inline(always)]
    unsafe fn destroy(this: *mut KnaMap<Key, Value, MAX_KEYS, N>) { KnaMap::<Key, Value, MAX_KEYS, N>::destroy(this) }
}

#[cfg(feature = "unittests")]
pub type KnaMapPoolI32_4 = KnaMapPool<i32, i32, 4, LeafNode_2<i32, i32, 4>, 5>;

#[cfg(feature = "unittests")]
pub type KnaMapPoolI32_8 = KnaMapPool<i32, i32, 8, LeafNode_2<i32, i32>, 9>;

#[cfg(feature = "unittests")]
pub type KnaMapPoolMockNodeInfo = KnaMapPool<i32, MockNodeInfo, 4, LeafNode_2<i32, MockNodeInfo, 4>, 5>;

#[cfg(feature = "unittests")]
pub type KnaMapPoolI32KnaMap = KnaMapPool<i32, KnaMap_2<i32, i32, 4, 5>, 4, LeafNodeI32, 5>;

#[cfg(feature = "v8")]
pub type KnaMapPoolValueNodePair = KnaMapPool<
    pair<*mut ValueNode, *mut ValueNode>,
    *mut ValueNode,
    8,
    LeafNode<pair<*mut ValueNode, *mut ValueNode>, *mut ValueNode>,
    9,
>;

#[cfg(feature = "v8")]
pub type KnaMapPoolValueNodeTuple =
    KnaMapPool<TupleValueNode, *mut ValueNode, 8, LeafNode<TupleValueNode, *mut ValueNode>, 9>;

#[cfg(feature = "unittests")]
pub type KnaMapPoolMockAvailableExpression =
    KnaMapPool<u32, MockAvailableExpression, 4, LeafNode_2<u32, MockAvailableExpression, 4>, 5>;

#[cfg(feature = "v8")]
pub type KnaMapPoolAvailableExpression = KnaMapPool<u32, AvailableExpression, 8, LeafNode<u32, AvailableExpression>, 9>;

#[cfg(feature = "v8")]
pub type KnaMapPoolValueNodeKnaMap =
    KnaMapPool<PropertyKey, KnaMap<*mut ValueNode, *mut ValueNode, 8, 9>, 8, LeafNodePropertyKey, 9>;

#[cfg(feature = "v8")]
pub type KnaMapPoolNodeInfo = KnaMapPool<*mut ValueNode, NodeInfo, 8, LeafNode<*mut ValueNode, NodeInfo>, 9>;

#[cfg(feature = "v8")]
pub type KnaMapPoolValueNode =
    KnaMapPool<*mut ValueNode, *mut ValueNode, 8, LeafNode<*mut ValueNode, *mut ValueNode>, 9>;

#[cfg(feature = "unittests")]
pub type KnaMapConstIteratorI32_4 = KnaMapConstIterator<i32, i32, 4, LeafNode_2<i32, i32, 4>, 5>;

#[cfg(feature = "unittests")]
pub type KnaMapConstIteratorI32_8 = KnaMapConstIterator<i32, i32, 8, LeafNode_2<i32, i32>, 9>;

#[cfg(feature = "unittests")]
pub type KnaMapConstIteratorMockNodeInfo =
    KnaMapConstIterator<i32, MockNodeInfo, 4, LeafNode_2<i32, MockNodeInfo, 4>, 5>;

#[cfg(feature = "unittests")]
pub type KnaMapConstIteratorI32KnaMap = KnaMapConstIterator<i32, KnaMap_2<i32, i32, 4, 5>, 4, LeafNodeI32, 5>;

#[cfg(feature = "v8")]
pub type KnaMapConstIteratorValueNodePair = KnaMapConstIterator<
    pair<*mut ValueNode, *mut ValueNode>,
    *mut ValueNode,
    8,
    LeafNode<pair<*mut ValueNode, *mut ValueNode>, *mut ValueNode>,
    9,
>;

#[cfg(feature = "v8")]
pub type KnaMapConstIteratorValueNodeTuple =
    KnaMapConstIterator<TupleValueNode, *mut ValueNode, 8, LeafNode<TupleValueNode, *mut ValueNode>, 9>;

#[cfg(feature = "unittests")]
pub type KnaMapConstIteratorMockAvailableExpression =
    KnaMapConstIterator<u32, MockAvailableExpression, 4, LeafNode_2<u32, MockAvailableExpression, 4>, 5>;

#[cfg(feature = "v8")]
pub type KnaMapConstIteratorAvailableExpression =
    KnaMapConstIterator<u32, AvailableExpression, 8, LeafNode<u32, AvailableExpression>, 9>;

#[cfg(feature = "v8")]
pub type KnaMapConstIteratorValueNodeKnaMap =
    KnaMapConstIterator<PropertyKey, KnaMap<*mut ValueNode, *mut ValueNode, 8, 9>, 8, LeafNodePropertyKey, 9>;

#[cfg(feature = "v8")]
pub type KnaMapConstIteratorNodeInfo =
    KnaMapConstIterator<*mut ValueNode, NodeInfo, 8, LeafNode<*mut ValueNode, NodeInfo>, 9>;

#[cfg(feature = "v8")]
pub type KnaMapConstIteratorValueNode =
    KnaMapConstIterator<*mut ValueNode, *mut ValueNode, 8, LeafNode<*mut ValueNode, *mut ValueNode>, 9>;

pub trait Entries<Key, Value>: Sized {
    unsafe fn entries(this: *const Self) -> *const pair<Key, Value>;
}

#[cfg(feature = "v8")]
impl<Key: Copy, Value: Copy, const MAX_KEYS: usize, T: Copy, const N: usize> Eq
    for KnaMapConstIterator<Key, Value, MAX_KEYS, T, N>
{
    #[inline(always)]
    unsafe fn eq(this: *const Self, other: *const Self) -> bool {
        KnaMapConstIterator::<Key, Value, MAX_KEYS, T, N>::eq(this, other)
    }
}

#[cfg(feature = "unittests")]
pub type ConstIteratorStackEntryI32 = ConstIteratorStackEntry<i32, KnaMap_2<i32, i32, 4, 5>, 4, 5>;

#[cfg(feature = "v8")]
pub type ConstIteratorStackEntryValueNode =
    ConstIteratorStackEntry<pair<*mut ValueNode, *mut ValueNode>, *mut ValueNode, 8, 9>;

#[cfg(feature = "v8")]
pub type ConstIteratorStackEntryPropertyKey =
    ConstIteratorStackEntry<PropertyKey, KnaMap<*mut ValueNode, *mut ValueNode, 8, 9>, 8, 9>;

#[cfg(feature = "unittests")]
pub type KnaMapIteratorI32 = KnaMapIterator<i32, KnaMap_2<i32, i32, 4, 5>, 4>;

#[cfg(feature = "v8")]
pub type KnaMapIteratorPropertyKey = KnaMapIterator<PropertyKey, KnaMap<*mut ValueNode, *mut ValueNode, 8, 9>>;

#[cfg(feature = "unittests")]
impl<Key: Copy, Value: Copy, const MAX_KEYS: usize, const N: usize>
    NewWithN<*mut KnaMapPool<Key, Value, MAX_KEYS, LeafNode_2<Key, Value, MAX_KEYS>, N>>
    for KnaMap_2<Key, Value, MAX_KEYS, N>
{
    #[inline(always)]
    unsafe fn new(pool: *mut KnaMapPool<Key, Value, MAX_KEYS, LeafNode_2<Key, Value, MAX_KEYS>, N>) -> Self {
        KnaMap_2::<Key, Value, MAX_KEYS, N>::new(pool)
    }
}

#[cfg(feature = "v8")]
impl<Key: Copy, Value: Copy, const MAX_KEYS: usize, const N: usize>
    NewWithN<*mut KnaMapPool<Key, Value, MAX_KEYS, LeafNode<Key, Value, MAX_KEYS>, N>>
    for KnaMap<Key, Value, MAX_KEYS, N>
{
    #[inline(always)]
    unsafe fn new(pool: *mut KnaMapPool<Key, Value, MAX_KEYS, LeafNode<Key, Value, MAX_KEYS>, N>) -> Self {
        KnaMap::<Key, Value, MAX_KEYS, N>::new(pool)
    }
}

#[cfg(feature = "unittests")]
impl<Key: Copy, Value: Copy> NewWithZone<*const KnaMap_2<Key, Value, 4, 5>, (), false, (), (), false>
    for KnaMap_2<Key, Value, 4, 5>
{
    #[inline(always)]
    unsafe fn new(other: *const Self) -> Self { KnaMap_2::<Key, Value, 4, 5>::new_copy(other) }
}

#[cfg(feature = "v8")]
impl<Key: Copy, Value: Copy, const MAX_KEYS: usize, const N: usize>
    NewWithZone<*const KnaMap<Key, Value, MAX_KEYS, N>, (), false, (), (), false> for KnaMap<Key, Value, MAX_KEYS, N>
{
    #[inline(always)]
    unsafe fn new(other: *const Self) -> Self { KnaMap::<Key, Value, MAX_KEYS, N>::new_copy(other) }
}

#[cfg(feature = "unittests")]
rt::forward!(KnaMap_2<i32, i32, 4, 5> as NewWithZone<*mut KnaMap_2<i32, i32, 4, 5>, (), false, (), (), false>: new(other: *mut Self) -> Self = KnaMap_2::<i32, i32, 4, 5>::new_move);
#[cfg(feature = "v8")]
rt::forward!(KnaMap<*mut ValueNode, *mut ValueNode, 8, 9> as NewWithZone<*mut KnaMap<*mut ValueNode, *mut ValueNode, 8, 9>, (), false, (), (), false>: new(other: *mut Self) -> Self = KnaMap::<*mut ValueNode, *mut ValueNode, 8, 9>::new_move);

pub trait Release<Key, Value, const MAX_KEYS: usize>: Sized {
    unsafe fn release(this: *mut Self, node: *mut TreeNodeBase<Key, Value, MAX_KEYS>);
}

#[cfg(feature = "unittests")]
impl<Key: Copy, Value: Copy, const MAX_KEYS: usize, const N: usize> Destroy<(), (), (), 0, 0, 0>
    for KnaMap_2<Key, Value, MAX_KEYS, N>
{
    #[inline(always)]
    unsafe fn destroy(this: *mut Self) { KnaMap_2::<Key, Value, MAX_KEYS, N>::destroy(this) }
}

#[cfg(feature = "v8")]
impl<Key: Copy, Value: Copy, const MAX_KEYS: usize, const N: usize> Destroy<(), (), (), 0, 0, 0>
    for KnaMap<Key, Value, MAX_KEYS, N>
where
    Self: Release<Key, Value, MAX_KEYS>,
{
    #[inline(always)]
    unsafe fn destroy(this: *mut Self) { KnaMap::<Key, Value, MAX_KEYS, N>::destroy(this) }
}

#[cfg(feature = "unittests")]
impl<const MAX_KEYS: usize, const N: usize> AssignMove<*mut KnaMap_2<i32, i32, MAX_KEYS, N>, (), (), ()>
    for KnaMap_2<i32, i32, MAX_KEYS, N>
{
    #[inline(always)]
    unsafe fn assign_move(this: *mut Self, other: *mut Self) -> *mut Self {
        KnaMap_2::<i32, i32, MAX_KEYS, N>::assign_move(this, other)
    }
}

#[cfg(feature = "v8")]
impl<Key: Copy, Value: Copy> AssignMove<*mut KnaMap<Key, Value, 8, 9>, (), (), ()> for KnaMap<Key, Value, 8, 9> {
    #[inline(always)]
    unsafe fn assign_move(this: *mut Self, other: *mut Self) -> *mut Self {
        KnaMap::<Key, Value, 8, 9>::assign_move(this, other)
    }
}

#[cfg(feature = "unittests")]
impl<const MAX_KEYS: usize, const N: usize> Empty for KnaMap_2<i32, i32, MAX_KEYS, N> {
    #[inline(always)]
    unsafe fn empty(this: *const Self) -> bool { KnaMap_2::<i32, i32, MAX_KEYS, N>::empty(this) }
}

#[cfg(feature = "v8")]
impl<Key: Copy, Value: Copy> Empty for KnaMap<Key, Value, 8, 9> {
    #[inline(always)]
    unsafe fn empty(this: *const Self) -> bool { KnaMap::<Key, Value, 8, 9>::empty(this) }
}

#[cfg(feature = "v8")]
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

pub trait EraseIf<const MAX_KEYS: usize, Pred>: Sized {
    unsafe fn erase_if(this: *mut Self, pred: *mut Pred) -> usize;
}

pub trait MutateValuesRec<Key, Value, MutateFn>: Sized {
    unsafe fn mutate_values_rec(
        this: *mut Self,
        curr: *mut TreeNodeBase<Key, Value>,
        path: *mut PathEntry<Key, Value, 8, 9>,
        depth: usize,
        path_unshared: bool,
        fn_: *mut MutateFn,
    );
}

#[cfg(feature = "v8")]
pub trait Call: Sized {
    unsafe fn call(this: *const Self, node: *mut ValueNode) -> *mut ValueNode;
}

#[cfg(feature = "unittests")]
rt::forward!(KnaMap_2<i32, i32, 4, 5> as EraseIf<4, EraseClosure<i32, i32, 4>>: erase_if(this: *mut Self, pred: *mut EraseClosure<i32, i32, 4>) -> usize = KnaMap_2::<i32, i32, 4, 5>::erase_if_erase_closure);
#[cfg(feature = "unittests")]
rt::forward!(KnaMap_2<i32, i32, 4, 5> as maglev_kna_map_unittest::EraseIf<KnaMapTestRunRandomizedDifferentialAgainstStdMapClosure4>: erase_if(this: *mut Self, pred: *mut KnaMapTestRunRandomizedDifferentialAgainstStdMapClosure4) -> usize = KnaMap_2::<i32, i32, 4, 5>::erase_if_run_randomized_differential_against_std_map_closure);
#[cfg(feature = "unittests")]
rt::forward!(KnaMap_2<i32, i32, 8, 9> as EraseIf<8, EraseClosure<i32, i32>>: erase_if(this: *mut Self, pred: *mut EraseClosure<i32, i32>) -> usize = KnaMap_2::<i32, i32, 8, 9>::erase_if);
#[cfg(feature = "unittests")]
rt::forward!(KnaMap_2<i32, i32, 8, 9> as maglev_kna_map_unittest::EraseIf<KnaMapTestRunRandomizedDifferentialAgainstStdMapClosure8>: erase_if(this: *mut Self, pred: *mut KnaMapTestRunRandomizedDifferentialAgainstStdMapClosure8) -> usize = KnaMap_2::<i32, i32, 8, 9>::erase_if_run_randomized_differential_against_std_map_closure);

#[cfg(feature = "v8")]
pub type KnaMapEraseIfClosureU32 =
    KnaMapEraseIfClosure<u32, AvailableExpression, 8, EraseClosure<u32, AvailableExpression>>;

pub type KnaMapEraseIfClosureI32_8 = KnaMapEraseIfClosure<i32, i32, 8, EraseClosure<i32, i32>>;

#[cfg(feature = "v8")]
pub type KnaMapEraseIfClosureValueNodePair = KnaMapEraseIfClosure<
    pair<*mut ValueNode, *mut ValueNode>,
    *mut ValueNode,
    8,
    KnownNodeAspectsRemoveBackedgeNodesIfClosure_6,
>;

#[cfg(feature = "v8")]
pub type KnaMapEraseIfClosurePropertyKeyDestructivelyMergeWithClosure = KnaMapEraseIfClosure<
    PropertyKey,
    KnaMap<*mut ValueNode, *mut ValueNode, 8, 9>,
    8,
    KnaMapDestructivelyMergeWithClosureValueNodeKnaMapMergeForLoopClosureMergeForLoopClosure,
>;

pub type KnaMapEraseIfClosureI32_4 = KnaMapEraseIfClosure<i32, i32, 4, EraseClosure<i32, i32, 4>>;

#[cfg(feature = "v8")]
pub type KnaMapEraseIfClosurePropertyKeyKnownNodeAspectsClosure =
    KnaMapEraseIfClosure<PropertyKey, KnaMap<*mut ValueNode, *mut ValueNode, 8, 9>, 8, KnownNodeAspectsClosure_2>;

#[cfg(feature = "v8")]
pub type KnaMapEraseIfClosurePropertyKeyRemoveBackedgeNodesIfClosure = KnaMapEraseIfClosure<
    PropertyKey,
    KnaMap<*mut ValueNode, *mut ValueNode, 8, 9>,
    8,
    KnownNodeAspectsRemoveBackedgeNodesIfClosure_3,
>;

#[cfg(feature = "v8")]
pub type KnaMapEraseIfClosureValueNodeTuple =
    KnaMapEraseIfClosure<TupleValueNode, *mut ValueNode, 8, EraseClosure<TupleValueNode, *mut ValueNode>>;

pub trait CallWithK<T, U>: Sized {
    unsafe fn call(this: *const Self, k: T, v: *mut U) -> bool;
}

#[cfg(feature = "v8")]
pub trait CallWithObj: Sized {
    unsafe fn call(this: *const Self, obj: *mut ValueNode, val: *mut ValueNode) -> bool;
}

#[cfg(feature = "unittests")]
rt::forward!(KnaMap_2<i32, i32, 4, 5> as DestructivelyMergeWith<KnaMapTestRunRandomizedDifferentialAgainstStdMapClosure4_3>: destructively_merge_with(this: *mut Self, rhs: *const Self, merge: *mut KnaMapTestRunRandomizedDifferentialAgainstStdMapClosure4_3, keep_lhs_only: *mut NeverKeepLhsOnly) = KnaMap_2::<i32, i32, 4, 5>::destructively_merge_with);
#[cfg(feature = "unittests")]
rt::forward!(KnaMap_2<i32, i32, 4, 5> as DestructivelyMergeWithRunRandomizedDifferentialAgainstStdMapClosure<KnaMapTestRunRandomizedDifferentialAgainstStdMapClosure4_4, KnaMapTestRunRandomizedDifferentialAgainstStdMapClosure4_5>: destructively_merge_with(this: *mut Self, rhs: *const Self, merge: *mut KnaMapTestRunRandomizedDifferentialAgainstStdMapClosure4_4, keep_lhs_only: *mut KnaMapTestRunRandomizedDifferentialAgainstStdMapClosure4_5) = KnaMap_2::<i32, i32, 4, 5>::destructively_merge_with_run_randomized_differential_against_std_map_closure);
#[cfg(feature = "unittests")]
rt::forward!(KnaMap_2<i32, i32, 8, 9> as DestructivelyMergeWith<KnaMapTestRunRandomizedDifferentialAgainstStdMapClosure8_3>: destructively_merge_with(this: *mut Self, rhs: *const Self, merge: *mut KnaMapTestRunRandomizedDifferentialAgainstStdMapClosure8_3, keep_lhs_only: *mut NeverKeepLhsOnly) = KnaMap_2::<i32, i32, 8, 9>::destructively_merge_with);
#[cfg(feature = "unittests")]
rt::forward!(KnaMap_2<i32, i32, 8, 9> as DestructivelyMergeWithRunRandomizedDifferentialAgainstStdMapClosure<KnaMapTestRunRandomizedDifferentialAgainstStdMapClosure8_4, KnaMapTestRunRandomizedDifferentialAgainstStdMapClosure8_5>: destructively_merge_with(this: *mut Self, rhs: *const Self, merge: *mut KnaMapTestRunRandomizedDifferentialAgainstStdMapClosure8_4, keep_lhs_only: *mut KnaMapTestRunRandomizedDifferentialAgainstStdMapClosure8_5) = KnaMap_2::<i32, i32, 8, 9>::destructively_merge_with_run_randomized_differential_against_std_map_closure);
#[cfg(feature = "v8")]
rt::forward!(KnaMapValueNode as maglev_known_node_aspects::DestructivelyMergeWith<DefaultMergeFunc, NeverKeepLhsOnly, DefaultMergeFunc, NeverKeepLhsOnly>: destructively_merge_with(this: *mut Self, rhs: *const Self, merge: *mut DefaultMergeFunc, keep_lhs_only: *mut NeverKeepLhsOnly) = Self::destructively_merge_with);

#[cfg(feature = "v8")]
impl<MergeFunc: Copy>
    maglev_known_node_aspects::DestructivelyMergeWith<MergeFunc, NeverKeepLhsOnly, MergeFunc, NeverKeepLhsOnly>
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

#[cfg(feature = "v8")]
rt::forward!(KnaMap<u32, AvailableExpression, 8, 9> as maglev_known_node_aspects::DestructivelyMergeWith<KnownNodeAspectsMergeClosure_2, NeverKeepLhsOnly, KnownNodeAspectsMergeClosure_2, NeverKeepLhsOnly>: destructively_merge_with(this: *mut Self, rhs: *const Self, merge: *mut KnownNodeAspectsMergeClosure_2, keep_lhs_only: *mut NeverKeepLhsOnly) = KnaMap::<u32, AvailableExpression, 8, 9>::destructively_merge_with);

#[cfg(feature = "v8")]
impl<T: Copy> maglev_known_node_aspects::DestructivelyMergeWith<T, NeverKeepLhsOnly, *mut T, NeverKeepLhsOnly>
    for KnaMapPropertyKey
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

#[cfg(feature = "v8")]
rt::forward!(KnaMapPropertyKey as maglev_known_node_aspects::DestructivelyMergeWith<KnownNodeAspectsMergeForLoopClosure_3, KnownNodeAspectsMergeForLoopClosure_5, *mut KnownNodeAspectsMergeForLoopClosure_3, *mut KnownNodeAspectsMergeForLoopClosure_5>: destructively_merge_with(this: *mut Self, rhs: *const Self, merge: *mut KnownNodeAspectsMergeForLoopClosure_3, keep_lhs_only: *mut KnownNodeAspectsMergeForLoopClosure_5) = Self::destructively_merge_with_value_node);
#[cfg(feature = "v8")]
rt::forward!(KnaMap<*mut ValueNode, NodeInfo, 8, 9> as maglev_known_node_aspects::DestructivelyMergeWith<KnownNodeAspectsMergeClosure, NeverKeepLhsOnly, KnownNodeAspectsMergeClosure, NeverKeepLhsOnly>: destructively_merge_with(this: *mut Self, rhs: *const Self, merge: *mut KnownNodeAspectsMergeClosure, keep_lhs_only: *mut NeverKeepLhsOnly) = KnaMap::<*mut ValueNode, NodeInfo, 8, 9>::destructively_merge_with);
#[cfg(feature = "v8")]
rt::forward!(KnaMap<*mut ValueNode, *mut ValueNode, 8, 9> as maglev_known_node_aspects::DestructivelyMergeWith<KnownNodeAspectsMergeForLoopClosure_4, NeverKeepLhsOnly, KnownNodeAspectsMergeForLoopClosure_4, NeverKeepLhsOnly>: destructively_merge_with(this: *mut Self, rhs: *const Self, merge: *mut KnownNodeAspectsMergeForLoopClosure_4, keep_lhs_only: *mut NeverKeepLhsOnly) = KnaMap::<*mut ValueNode, *mut ValueNode, 8, 9>::destructively_merge_with);
#[cfg(feature = "v8")]
rt::forward!(KnaMap<*mut ValueNode, *mut ValueNode, 8, 9> as maglev_known_node_aspects::DestructivelyMergeWith<KnownNodeAspectsMergeForLoopClosure_2, KnownNodeAspectsMergeForLoopClosure, *mut KnownNodeAspectsMergeForLoopClosure_2, *mut KnownNodeAspectsMergeForLoopClosure>: destructively_merge_with(this: *mut Self, rhs: *const Self, merge: *mut KnownNodeAspectsMergeForLoopClosure_2, keep_lhs_only: *mut KnownNodeAspectsMergeForLoopClosure) = KnaMap::<*mut ValueNode, *mut ValueNode, 8, 9>::destructively_merge_with_merge_for_loop_closure);
#[cfg(feature = "v8")]
rt::forward!(KnaMap<*mut ValueNode, *mut ValueNode, 8, 9> as maglev_known_node_aspects::DestructivelyMergeWith<DefaultMergeFunc, NeverKeepLhsOnly, DefaultMergeFunc, NeverKeepLhsOnly>: destructively_merge_with(this: *mut Self, rhs: *const Self, merge: *mut DefaultMergeFunc, keep_lhs_only: *mut NeverKeepLhsOnly) = KnaMap::<*mut ValueNode, *mut ValueNode, 8, 9>::destructively_merge_with_default_merge_func);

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

#[cfg(feature = "v8")]
pub type KnaMapDestructivelyMergeWithClosureValueNodeMergeForLoopClosureRef = KnaMapDestructivelyMergeWithClosure_3<
    *mut ValueNode,
    *mut ValueNode,
    8,
    *mut KnownNodeAspectsMergeForLoopClosure_2,
    *mut KnownNodeAspectsMergeForLoopClosure,
    KnownNodeAspectsMergeForLoopClosure,
>;

#[cfg(feature = "v8")]
pub type KnaMapDestructivelyMergeWithClosureValueNodeKnaMapMergeForLoopClosureMergeForLoopClosure =
    KnaMapDestructivelyMergeWithClosure_3<
        PropertyKey,
        KnaMap<*mut ValueNode, *mut ValueNode, 8, 9>,
        8,
        *mut KnownNodeAspectsMergeForLoopClosure_3,
        *mut KnownNodeAspectsMergeForLoopClosure_5,
        KnownNodeAspectsMergeForLoopClosure_5,
    >;

pub trait CallWithKAndLhs<T, U>: Sized {
    unsafe fn call(this: *const Self, k: T, lhs: *mut U) -> bool;
}

impl<U: Copy, Value: Copy, Key: Copy, const MAX_KEYS: usize, MergeFunc: Copy, KeepLhsOnlyFunc: Copy, T: Copy>
    CallWithK<U, Value> for KnaMapDestructivelyMergeWithClosure_3<Key, Value, MAX_KEYS, MergeFunc, KeepLhsOnlyFunc, T>
where
    T: CallWithKAndLhs<U, Value>,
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

#[cfg(feature = "v8")]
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

#[cfg(feature = "v8")]
pub type KnaMapDestructivelyMergeWithClosureValueNodeMergeForLoopClosure = KnaMapDestructivelyMergeWithClosure_2<
    *mut ValueNode,
    *mut ValueNode,
    8,
    KnownNodeAspectsMergeForLoopClosure_4,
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

#[cfg(feature = "v8")]
pub type KnaMapDestructivelyMergeWithClosureValueNodeKnaMapMergeForLoopClosureMergeForLoopClosure_2 =
    KnaMapDestructivelyMergeWithClosure_2<
        PropertyKey,
        KnaMap<*mut ValueNode, *mut ValueNode, 8, 9>,
        8,
        *mut KnownNodeAspectsMergeForLoopClosure_3,
        *mut KnownNodeAspectsMergeForLoopClosure_5,
        KnownNodeAspectsMergeForLoopClosure_3,
    >;

#[cfg(feature = "v8")]
pub type KnaMapDestructivelyMergeWithClosureValueNodeMergeForLoopClosureTuple = KnaMapDestructivelyMergeWithClosure_2<
    TupleValueNode,
    *mut ValueNode,
    8,
    KnownNodeAspectsMergeForLoopClosure_9,
    NeverKeepLhsOnly,
>;

#[cfg(feature = "v8")]
pub type KnaMapDestructivelyMergeWithClosureValueNodeKnaMapMergeClosure = KnaMapDestructivelyMergeWithClosure_2<
    PropertyKey,
    KnaMap<*mut ValueNode, *mut ValueNode, 8, 9>,
    8,
    *mut KnownNodeAspectsMergeClosure_3,
    NeverKeepLhsOnly,
    KnownNodeAspectsMergeClosure_3,
>;

#[cfg(feature = "v8")]
pub type KnaMapDestructivelyMergeWithClosureValueNodeMergeForLoopClosureTuple_2 = KnaMapDestructivelyMergeWithClosure_2<
    TupleValueNode,
    *mut ValueNode,
    8,
    KnownNodeAspectsMergeForLoopClosure_8,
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

#[cfg(feature = "v8")]
pub type KnaMapDestructivelyMergeWithClosureValueNodeMergeForLoopClosureRef_2 = KnaMapDestructivelyMergeWithClosure_2<
    *mut ValueNode,
    *mut ValueNode,
    8,
    *mut KnownNodeAspectsMergeForLoopClosure_2,
    *mut KnownNodeAspectsMergeForLoopClosure,
    KnownNodeAspectsMergeForLoopClosure_2,
>;

#[cfg(feature = "v8")]
pub type KnaMapDestructivelyMergeWithClosureValueNodeDefaultMergeFunc =
    KnaMapDestructivelyMergeWithClosure_2<*mut ValueNode, *mut ValueNode, 8, DefaultMergeFunc, NeverKeepLhsOnly>;

pub type KnaMapDestructivelyMergeWithClosureI32DefaultMergeFunc =
    KnaMapDestructivelyMergeWithClosure_2<i32, i32, 4, DefaultMergeFunc, NeverKeepLhsOnly>;

#[cfg(feature = "v8")]
pub type KnaMapDestructivelyMergeWithClosureValueNodeDefaultMergeFuncTuple =
    KnaMapDestructivelyMergeWithClosure_2<TupleValueNode, *mut ValueNode, 8, DefaultMergeFunc, NeverKeepLhsOnly>;

#[cfg(feature = "v8")]
pub type KnaMapDestructivelyMergeWithClosureValueNodeDefaultMergeFuncPair = KnaMapDestructivelyMergeWithClosure_2<
    pair<*mut ValueNode, *mut ValueNode>,
    *mut ValueNode,
    8,
    DefaultMergeFunc,
    NeverKeepLhsOnly,
>;

#[cfg(feature = "v8")]
pub type KnaMapDestructivelyMergeWithClosureValueNodeKnaMapMergeForLoopClosureNeverKeepLhsOnly =
    KnaMapDestructivelyMergeWithClosure_2<
        PropertyKey,
        KnaMap<*mut ValueNode, *mut ValueNode, 8, 9>,
        8,
        *mut KnownNodeAspectsMergeForLoopClosure_6,
        NeverKeepLhsOnly,
        KnownNodeAspectsMergeForLoopClosure_6,
    >;

#[cfg(feature = "v8")]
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

#[cfg(feature = "v8")]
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

#[cfg(feature = "v8")]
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

#[cfg(feature = "v8")]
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

#[cfg(feature = "unittests")]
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

#[cfg(feature = "v8")]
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

#[cfg(feature = "v8")]
pub type KnaMapDestructivelyMergeWithClosureValueNodeMergeForLoopClosureRef_3 = KnaMapDestructivelyMergeWithClosure<
    *mut ValueNode,
    *mut ValueNode,
    8,
    *mut KnownNodeAspectsMergeForLoopClosure_2,
    *mut KnownNodeAspectsMergeForLoopClosure,
    LeafNode<*mut ValueNode, *mut ValueNode>,
    KnownNodeAspectsMergeForLoopClosure_2,
    KnownNodeAspectsMergeForLoopClosure,
    9,
>;

#[cfg(feature = "v8")]
pub type KnaMapDestructivelyMergeWithClosureValueNodeMergeForLoopClosure_2 = KnaMapDestructivelyMergeWithClosure<
    *mut ValueNode,
    *mut ValueNode,
    8,
    KnownNodeAspectsMergeForLoopClosure_4,
    NeverKeepLhsOnly,
    LeafNode<*mut ValueNode, *mut ValueNode>,
    KnownNodeAspectsMergeForLoopClosure_4,
    NeverKeepLhsOnly,
    9,
>;

#[cfg(feature = "v8")]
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

#[cfg(feature = "v8")]
pub type KnaMapDestructivelyMergeWithClosureValueNodeKnaMapMergeForLoopClosureMergeForLoopClosure_3 =
    KnaMapDestructivelyMergeWithClosure<
        PropertyKey,
        KnaMap<*mut ValueNode, *mut ValueNode, 8, 9>,
        8,
        *mut KnownNodeAspectsMergeForLoopClosure_3,
        *mut KnownNodeAspectsMergeForLoopClosure_5,
        LeafNodePropertyKey,
        KnownNodeAspectsMergeForLoopClosure_3,
        KnownNodeAspectsMergeForLoopClosure_5,
        9,
    >;

#[cfg(feature = "v8")]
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

#[cfg(feature = "v8")]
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

#[cfg(feature = "v8")]
pub type KnaMapDestructivelyMergeWithClosureValueNodeMergeForLoopClosureTuple_4 = KnaMapDestructivelyMergeWithClosure<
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

#[cfg(feature = "v8")]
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

#[cfg(feature = "v8")]
pub type KnaMapDestructivelyMergeWithClosureValueNodeMergeForLoopClosureTuple_3 = KnaMapDestructivelyMergeWithClosure<
    TupleValueNode,
    *mut ValueNode,
    8,
    KnownNodeAspectsMergeForLoopClosure_8,
    NeverKeepLhsOnly,
    LeafNode<TupleValueNode, *mut ValueNode>,
    KnownNodeAspectsMergeForLoopClosure_8,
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

#[cfg(feature = "v8")]
rt::forward!(KnaMap<TupleValueNode, *mut ValueNode, 8, 9> as Includes<*mut ValueNode, MaybeNullAspectIncludesClosure>: includes(this: *const Self, bs: *const Self, compare: Option<unsafe fn(*mut ValueNode, *mut ValueNode) -> bool>, is_empty: MaybeNullAspectIncludesClosure) -> bool = KnaMap::<TupleValueNode, *mut ValueNode, 8, 9>::includes);
#[cfg(feature = "v8")]
rt::forward!(KnaMap<*mut ValueNode, NodeInfo, 8, 9> as Includes<*const NodeInfo, Option<unsafe fn(*const NodeInfo) -> bool>>: includes(this: *const Self, bs: *const Self, compare: Option<unsafe fn(*const NodeInfo, *const NodeInfo) -> bool>, is_empty: Option<unsafe fn(*const NodeInfo) -> bool>) -> bool = KnaMap::<*mut ValueNode, NodeInfo, 8, 9>::includes);

#[cfg(feature = "unittests")]
pub type TreeNodeBaseI32 = TreeNodeBase<i32, KnaMap_2<i32, i32, 4, 5>, 4>;

#[cfg(feature = "v8")]
pub type TreeNodeBasePropertyKey = TreeNodeBase<PropertyKey, KnaMap<*mut ValueNode, *mut ValueNode, 8, 9>>;

#[cfg(feature = "unittests")]
pub type LeafNodeI32 = LeafNode<i32, KnaMap_2<i32, i32, 4, 5>, 4>;

#[cfg(feature = "v8")]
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

#[cfg(feature = "unittests")]
pub type InternalNodeI32 = InternalNode<i32, KnaMap_2<i32, i32, 4, 5>, 4, 5>;

#[cfg(feature = "v8")]
pub type InternalNodeValueNode = InternalNode<pair<*mut ValueNode, *mut ValueNode>, *mut ValueNode, 8, 9>;

#[cfg(feature = "v8")]
pub type InternalNodePropertyKey = InternalNode<PropertyKey, KnaMap<*mut ValueNode, *mut ValueNode, 8, 9>, 8, 9>;

#[cfg(feature = "unittests")]
pub type PathEntryI32 = PathEntry<i32, KnaMap_2<i32, i32, 4, 5>, 4, 5>;

#[cfg(feature = "v8")]
pub type PathEntryValueNode = PathEntry<pair<*mut ValueNode, *mut ValueNode>, *mut ValueNode, 8, 9>;

#[cfg(feature = "v8")]
pub type PathEntryPropertyKey = PathEntry<PropertyKey, KnaMap<*mut ValueNode, *mut ValueNode, 8, 9>, 8, 9>;

#[cfg(feature = "unittests")]
impl<Key: Copy, Value: Copy, const MAX_KEYS: usize, const N: usize> IsSharedWith for KnaMap_2<Key, Value, MAX_KEYS, N> {
    #[inline(always)]
    unsafe fn is_shared_with(this: *const Self, other: *const Self) -> bool {
        KnaMap_2::<Key, Value, MAX_KEYS, N>::is_shared_with(this, other)
    }
}

#[cfg(feature = "v8")]
impl<Key: Copy, Value: Copy, const MAX_KEYS: usize, const N: usize> IsSharedWith for KnaMap<Key, Value, MAX_KEYS, N> {
    #[inline(always)]
    unsafe fn is_shared_with(this: *const Self, other: *const Self) -> bool {
        KnaMap::<Key, Value, MAX_KEYS, N>::is_shared_with(this, other)
    }
}

pub trait Empty: Sized {
    unsafe fn empty(this: *const Self) -> bool;
}

pub trait IsSharedWith: Sized {
    unsafe fn is_shared_with(this: *const Self, other: *const Self) -> bool;
}

#[cfg(feature = "unittests")]
rt::forward!(KnaMapI32 as Release<i32, KnaMap_2<i32, i32, 4, 5>, 4>: release(this: *mut Self, node: *mut TreeNodeBaseI32) = Self::release_2);
#[cfg(feature = "v8")]
rt::forward!(KnaMapPropertyKey as Release<PropertyKey, KnaMap<*mut ValueNode, *mut ValueNode, 8, 9>, 8>: release(this: *mut Self, node: *mut TreeNodeBasePropertyKey) = Self::release_2);

#[cfg(feature = "v8")]
impl<T: Copy> Release<T, *mut ValueNode, 8> for KnaMap<T, *mut ValueNode, 8, 9> {
    #[inline(always)]
    unsafe fn release(this: *mut Self, node: *mut TreeNodeBase<T, *mut ValueNode>) {
        KnaMap::<T, *mut ValueNode, 8, 9>::release(this, node)
    }
}

#[cfg(feature = "v8")]
rt::forward!(KnaMap<u32, AvailableExpression, 8, 9> as Release<u32, AvailableExpression, 8>: release(this: *mut Self, node: *mut TreeNodeBase<u32, AvailableExpression>) = Self::release);
#[cfg(feature = "v8")]
rt::forward!(KnaMap<*mut ValueNode, NodeInfo, 8, 9> as Release<*mut ValueNode, NodeInfo, 8>: release(this: *mut Self, node: *mut TreeNodeBase<*mut ValueNode, NodeInfo>) = Self::release);
#[cfg(feature = "unittests")]
rt::forward!(KnaMapI32 as UnshareLeaf<i32, KnaMap_2<i32, i32, 4, 5>, 4>: unshare_leaf(this: *mut Self, old_leaf: *mut LeafNodeI32) -> *mut LeafNodeI32 = Self::unshare_leaf_2);
#[cfg(feature = "v8")]
rt::forward!(KnaMapPropertyKey as UnshareLeaf<PropertyKey, KnaMap<*mut ValueNode, *mut ValueNode, 8, 9>, 8>: unshare_leaf(this: *mut Self, old_leaf: *mut LeafNodePropertyKey) -> *mut LeafNodePropertyKey = Self::unshare_leaf_2);

#[cfg(feature = "v8")]
impl<T: Copy> UnshareLeaf<T, *mut ValueNode, 8> for KnaMap<T, *mut ValueNode, 8, 9> {
    #[inline(always)]
    unsafe fn unshare_leaf(
        this: *mut Self,
        old_leaf: *mut LeafNode<T, *mut ValueNode>,
    ) -> *mut LeafNode<T, *mut ValueNode> {
        KnaMap::<T, *mut ValueNode, 8, 9>::unshare_leaf(this, old_leaf)
    }
}

#[cfg(feature = "v8")]
rt::forward!(KnaMap<u32, AvailableExpression, 8, 9> as UnshareLeaf<u32, AvailableExpression, 8>: unshare_leaf(this: *mut Self, old_leaf: *mut LeafNode<u32, AvailableExpression>) -> *mut LeafNode<u32, AvailableExpression> = Self::unshare_leaf);
#[cfg(feature = "v8")]
rt::forward!(KnaMap<*mut ValueNode, NodeInfo, 8, 9> as UnshareLeaf<*mut ValueNode, NodeInfo, 8>: unshare_leaf(this: *mut Self, old_leaf: *mut LeafNode<*mut ValueNode, NodeInfo>) -> *mut LeafNode<*mut ValueNode, NodeInfo> = Self::unshare_leaf);

pub trait UnshareLeaf<Key, Value, const MAX_KEYS: usize>: Sized {
    unsafe fn unshare_leaf(
        this: *mut Self,
        old_leaf: *mut LeafNode<Key, Value, MAX_KEYS>,
    ) -> *mut LeafNode<Key, Value, MAX_KEYS>;
}

#[cfg(feature = "unittests")]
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
#[cfg(feature = "v8")]
rt::forward!(KnaMapValueNode as FindConstIterator<pair<*mut ValueNode, *mut ValueNode>, *mut ValueNode, 8, 9>: find_const_iterator(this: *const Self, k: *const pair<*mut ValueNode, *mut ValueNode>) -> KnaMapConstIteratorValueNodePair = Self::find_const_iterator);
#[cfg(feature = "v8")]
rt::forward!(KnaMap<TupleValueNode, *mut ValueNode, 8, 9> as FindConstIterator<TupleValueNode, *mut ValueNode, 8, 9>: find_const_iterator(this: *const Self, k: *const TupleValueNode) -> KnaMapConstIteratorValueNodeTuple = KnaMap::<TupleValueNode, *mut ValueNode, 8, 9>::find_const_iterator);
#[cfg(feature = "unittests")]
rt::forward!(KnaMap_2<u32, MockAvailableExpression, 4, 5> as FindConstIteratorI32<u32, MockAvailableExpression, 4, 5>: find_const_iterator(this: *const Self, k: *const u32) -> KnaMapConstIteratorMockAvailableExpression = KnaMap_2::<u32, MockAvailableExpression, 4, 5>::find_const_iterator);
#[cfg(feature = "v8")]
rt::forward!(KnaMap<u32, AvailableExpression, 8, 9> as FindConstIterator<u32, AvailableExpression, 8, 9>: find_const_iterator(this: *const Self, k: *const u32) -> KnaMapConstIteratorAvailableExpression = KnaMap::<u32, AvailableExpression, 8, 9>::find_const_iterator);
#[cfg(feature = "v8")]
rt::forward!(KnaMapPropertyKey as FindConstIterator<PropertyKey, KnaMap<*mut ValueNode, *mut ValueNode, 8, 9>, 8, 9>: find_const_iterator(this: *const Self, k: *const PropertyKey) -> KnaMapConstIteratorValueNodeKnaMap = Self::find_const_iterator);

#[cfg(feature = "v8")]
impl<Value: Copy> FindConstIterator<*mut ValueNode, Value, 8, 9> for KnaMap<*mut ValueNode, Value, 8, 9> {
    #[inline(always)]
    unsafe fn find_const_iterator(
        this: *const Self,
        k: *const *mut ValueNode,
    ) -> KnaMapConstIterator<*mut ValueNode, Value, 8, LeafNode<*mut ValueNode, Value>, 9> {
        KnaMap::<*mut ValueNode, Value, 8, 9>::find_const_iterator(this, k)
    }
}

#[cfg(feature = "unittests")]
pub trait FindConstIteratorI32<Key, Value, const MAX_KEYS: usize, const N: usize>: Sized {
    unsafe fn find_const_iterator(
        this: *const Self,
        k: *const Key,
    ) -> KnaMapConstIterator<Key, Value, MAX_KEYS, LeafNode_2<Key, Value, MAX_KEYS>, N>;
}

#[cfg(feature = "unittests")]
rt::forward!(KnaMapI32 as FindMutableEntry<i32, KnaMap_2<i32, i32, 4, 5>>: find_mutable_entry(this: *mut Self, k: *const i32) -> *mut PairI32 = Self::find_mutable_entry);
#[cfg(feature = "v8")]
rt::forward!(KnaMapValueNode as FindMutableEntry<pair<*mut ValueNode, *mut ValueNode>, *mut ValueNode>: find_mutable_entry(this: *mut Self, k: *const pair<*mut ValueNode, *mut ValueNode>) -> *mut pair<pair<*mut ValueNode, *mut ValueNode>, *mut ValueNode> = Self::find_mutable_entry);
#[cfg(feature = "v8")]
rt::forward!(KnaMap<TupleValueNode, *mut ValueNode, 8, 9> as FindMutableEntry<TupleValueNode, *mut ValueNode>: find_mutable_entry(this: *mut Self, k: *const TupleValueNode) -> *mut pair<TupleValueNode, *mut ValueNode> = KnaMap::<TupleValueNode, *mut ValueNode, 8, 9>::find_mutable_entry);
#[cfg(feature = "v8")]
rt::forward!(KnaMapPropertyKey as FindMutableEntry<PropertyKey, KnaMap<*mut ValueNode, *mut ValueNode, 8, 9>>: find_mutable_entry(this: *mut Self, k: *const PropertyKey) -> *mut PairPropertyKey = Self::find_mutable_entry);
#[cfg(feature = "v8")]
rt::forward!(KnaMap<*mut ValueNode, NodeInfo, 8, 9> as FindMutableEntry<*mut ValueNode, NodeInfo>: find_mutable_entry(this: *mut Self, k: *const *mut ValueNode) -> *mut pair<*mut ValueNode, NodeInfo> = KnaMap::<*mut ValueNode, NodeInfo, 8, 9>::find_mutable_entry);

pub trait ForwardAsTuple<T, _Tp0>: Sized {
    unsafe fn forward_as_tuple(__t: Self) -> T;
}

#[cfg(feature = "unittests")]
impl<const MAX_KEYS: usize, const N: usize> InsertIntoNonFullLeaf<i32, i32, MAX_KEYS>
    for KnaMap_2<i32, i32, MAX_KEYS, N>
{
    #[inline(always)]
    unsafe fn insert_into_non_full_leaf(
        leaf: *mut LeafNode_2<i32, i32, MAX_KEYS>,
        pos: usize,
        k: *const i32,
    ) -> *mut pair<i32, i32> {
        KnaMap_2::<i32, i32, MAX_KEYS, N>::insert_into_non_full_leaf_i32(leaf, pos, k)
    }
}

#[cfg(feature = "unittests")]
rt::forward!(KnaMap_2<i32, MockNodeInfo, 4, 5> as InsertIntoNonFullLeaf<i32, MockNodeInfo, 4>: insert_into_non_full_leaf(leaf: *mut LeafNode_2<i32, MockNodeInfo, 4>, pos: usize, k: *const i32) -> *mut pair<i32, MockNodeInfo> = Self::insert_into_non_full_leaf);
#[cfg(feature = "unittests")]
rt::forward!(KnaMap_2<u32, MockAvailableExpression, 4, 5> as InsertIntoNonFullLeaf<u32, MockAvailableExpression, 4>: insert_into_non_full_leaf(leaf: *mut LeafNode_2<u32, MockAvailableExpression, 4>, pos: usize, k: *const u32) -> *mut pair<u32, MockAvailableExpression> = Self::insert_into_non_full_leaf);
#[cfg(feature = "v8")]
rt::forward!(KnaMapValueNode as InsertIntoNonFullLeafValueNodePair<pair<*mut ValueNode, *mut ValueNode>, *mut *mut LoadFixedArrayElement>: insert_into_non_full_leaf(leaf: *mut LeafNode<pair<*mut ValueNode, *mut ValueNode>, *mut ValueNode>, pos: usize, k: *const pair<*mut ValueNode, *mut ValueNode>, args: *mut *mut LoadFixedArrayElement) -> *mut pair<pair<*mut ValueNode, *mut ValueNode>, *mut ValueNode> = Self::insert_into_non_full_leaf_load_fixed_array_element);

#[cfg(feature = "v8")]
impl<Key: Copy> InsertIntoNonFullLeafValueNodePair<Key, *const *mut ValueNode> for KnaMap<Key, *mut ValueNode, 8, 9>
where
    Key: AssignMove<*mut Key, (), (), ()>,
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

#[cfg(feature = "v8")]
rt::forward!(KnaMap<*mut ValueNode, NodeInfo, 8, 9> as InsertIntoNonFullLeafValueNode<NodeInfo>: insert_into_non_full_leaf(leaf: *mut LeafNode<*mut ValueNode, NodeInfo>, pos: usize, k: *const *mut ValueNode) -> *mut pair<*mut ValueNode, NodeInfo> = KnaMap::<*mut ValueNode, NodeInfo, 8, 9>::insert_into_non_full_leaf_value_node_node_info);
#[cfg(feature = "v8")]
rt::forward!(KnaMap<*mut ValueNode, *mut ValueNode, 8, 9> as InsertIntoNonFullLeafValueNode<*mut ValueNode>: insert_into_non_full_leaf(leaf: *mut LeafNode<*mut ValueNode, *mut ValueNode>, pos: usize, k: *const *mut ValueNode) -> *mut pair<*mut ValueNode, *mut ValueNode> = KnaMap::<*mut ValueNode, *mut ValueNode, 8, 9>::insert_into_non_full_leaf_value_node_value_node);

pub trait InsertIntoNonFullLeaf<Key, Value, const MAX_KEYS: usize>: Sized {
    unsafe fn insert_into_non_full_leaf(
        leaf: *mut LeafNode_2<Key, Value, MAX_KEYS>,
        pos: usize,
        k: *const Key,
    ) -> *mut pair<Key, Value>;
}

#[cfg(feature = "v8")]
pub trait InsertIntoNonFullLeafValueNodePair<Key, Args0>: Sized {
    unsafe fn insert_into_non_full_leaf(
        leaf: *mut LeafNode<Key, *mut ValueNode>,
        pos: usize,
        k: *const Key,
        args: Args0,
    ) -> *mut pair<Key, *mut ValueNode>;
}

#[cfg(feature = "v8")]
pub trait InsertIntoNonFullLeafValueNode<Value>: Sized {
    unsafe fn insert_into_non_full_leaf(
        leaf: *mut LeafNode<*mut ValueNode, Value>,
        pos: usize,
        k: *const *mut ValueNode,
    ) -> *mut pair<*mut ValueNode, Value>;
}

#[cfg(feature = "unittests")]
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

#[cfg(feature = "v8")]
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

#[cfg(feature = "v8")]
rt::forward!(KnaMap<TupleValueNode, *mut ValueNode, 8, 9> as InsertImplValueNode<TupleValueNode, *mut ValueNode>: insert_impl(this: *mut Self, k: *const TupleValueNode) -> pair<*mut pair<TupleValueNode, *mut ValueNode>, bool> = KnaMap::<TupleValueNode, *mut ValueNode, 8, 9>::insert_impl);
#[cfg(feature = "v8")]
rt::forward!(KnaMap<TupleValueNode, *mut ValueNode, 8, 9> as InsertImplValueNodeWithArgs<TupleValueNode, *const *mut ValueNode, *mut ValueNode, *const *mut ValueNode, ()>: insert_impl(this: *mut Self, k: *const TupleValueNode, args: *const *mut ValueNode) -> pair<*mut pair<TupleValueNode, *mut ValueNode>, bool> = KnaMap::<TupleValueNode, *mut ValueNode, 8, 9>::insert_impl_tuple);
#[cfg(feature = "unittests")]
rt::forward!(KnaMap_2<u32, MockAvailableExpression, 4, 5> as InsertImpl<u32, MockAvailableExpression, 0, 0, 0, 0>: insert_impl(this: *mut Self, k: *const u32) -> pair<*mut pair<u32, MockAvailableExpression>, bool> = KnaMap_2::<u32, MockAvailableExpression, 4, 5>::insert_impl);

#[cfg(feature = "v8")]
impl<T: Copy, Args0: Copy, U: Copy> InsertImplValueNodeWithArgs<u32, T, AvailableExpression, Args0, U>
    for KnaMap<u32, AvailableExpression, 8, 9>
where
    pair<u32, AvailableExpression>: NewPiecewiseConstructTI32<tuple_1<*const u32>, U, *const u32, T>,
    T: ForwardAsTuple<U, Args0>,
{
    #[inline(always)]
    unsafe fn insert_impl(this: *mut Self, k: *const u32, args: T) -> pair<*mut pair<u32, AvailableExpression>, bool> {
        KnaMap::<u32, AvailableExpression, 8, 9>::insert_impl::<T, U, Args0>(this, k, args)
    }
}

#[cfg(feature = "v8")]
rt::forward!(KnaMapPropertyKey as InsertImplValueNodeWithArgs<PropertyKey, *mut *mut KnaMapPoolValueNode, KnaMap<*mut ValueNode, *mut ValueNode, 8, 9>, *mut KnaMapPoolValueNode, ()>: insert_impl(this: *mut Self, k: *const PropertyKey, args: *mut *mut KnaMapPoolValueNode) -> pair<*mut PairPropertyKey, bool> = Self::insert_impl);

#[cfg(feature = "v8")]
impl<Value: Copy> InsertImplValueNode<*mut ValueNode, Value> for KnaMap<*mut ValueNode, Value, 8, 9>
where
    Self: InsertIntoNonFullLeafValueNode<Value> + UnshareLeaf<*mut ValueNode, Value, 8>,
{
    #[inline(always)]
    unsafe fn insert_impl(this: *mut Self, k: *const *mut ValueNode) -> pair<*mut pair<*mut ValueNode, Value>, bool> {
        KnaMap::<*mut ValueNode, Value, 8, 9>::insert_impl(this, k)
    }
}

#[cfg(feature = "v8")]
impl<Args0: Copy, Value: Copy, T: Copy> InsertImplValueNodeWithArgs<*mut ValueNode, Args0, Value, Args0, T>
    for KnaMap<*mut ValueNode, Value, 8, 9>
where
    pair<*mut ValueNode, Value>:
        NewPiecewiseConstructTI32<tuple_1<*const *mut ValueNode>, T, *const *mut ValueNode, Args0>,
    Args0: ForwardAsTuple<T, Args0>,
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

#[cfg(feature = "v8")]
impl<Key: Copy> MutateValuesRec<Key, *mut ValueNode, RemapPropertyAndContextNodesClosure>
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

#[cfg(feature = "v8")]
rt::forward!(KnaMap<*mut ValueNode, NodeInfo, 8, 9> as MutateValuesRec<*mut ValueNode, NodeInfo, KnownNodeAspectsClosure>: mutate_values_rec(this: *mut Self, curr: *mut TreeNodeBase<*mut ValueNode, NodeInfo>, path: *mut PathEntry<*mut ValueNode, NodeInfo, 8, 9>, depth: usize, path_unshared: bool, fn_: *mut KnownNodeAspectsClosure) = KnaMap::<*mut ValueNode, NodeInfo, 8, 9>::mutate_values_rec_known_node_aspects_closure);

#[cfg(feature = "libv8.so")]
#[path = "../../embed/src/maglev/maglev_kna_map.rs"]
mod of_library;
#[cfg(feature = "libv8.so")]
pub use of_library::*;
