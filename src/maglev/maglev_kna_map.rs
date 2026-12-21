// Copyright 2026 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/maglev/maglev-kna-map.h

use crate::lib::compare::{CmpUnspecifiedParam, lt_strong_ordering_2};
use crate::lib::new::launder;
use crate::lib::tuple::{forward_as_tuple, forward_as_tuple_2, forward_as_tuple_with_arg, tuple_0, tuple_1, tuple_3};
use crate::lib::utility::{
    NewCopy, NewWithN, NewWithPiecewiseConstructT, PIECEWISE_CONSTRUCT, cmp, eq, pair, piecewise_construct_t,
};
use crate::src::base::logging::check_lt;
use crate::src::base::small_vector::SmallVector;
use rt::{Place as _, Ptr, Text as _};
use std::marker::PhantomData;
#[cfg(feature = "unittests")]
use crate::lib::utility::PairI32;
#[cfg(feature = "unittests")]
use crate::src::base::small_vector::SmallVectorLeafNode_5;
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
    KnaMapTestRunRandomizedDifferentialAgainstStdMapClosure,
    KnaMapTestRunRandomizedDifferentialAgainstStdMapClosure4_3,
    KnaMapTestRunRandomizedDifferentialAgainstStdMapClosure4_4,
    KnaMapTestRunRandomizedDifferentialAgainstStdMapClosure4_5,
    KnaMapTestRunRandomizedDifferentialAgainstStdMapClosure8_3,
    KnaMapTestRunRandomizedDifferentialAgainstStdMapClosure8_4,
    KnaMapTestRunRandomizedDifferentialAgainstStdMapClosure8_5,
    KnaMapTestRunRandomizedDifferentialAgainstStdMapClosure_2,
    KnaMapTestRunRandomizedDifferentialAgainstStdMapClosure_3,
    KnaMapTestRunRandomizedDifferentialAgainstStdMapClosure_4, MockAvailableExpression, MockNodeInfo,
};
#[cfg(feature = "v8")]
use crate::lib::utility::{
    PairKnaMapIterator_2, PairKnaMapIterator_3, PairPropertyKey, PairValueNodePairPair, PairValueNodeTuple,
};
#[cfg(feature = "v8")]
use crate::src::base::small_vector::SmallVectorLeafNode_4;
#[cfg(feature = "v8")]
use crate::src::copies::base::small_vector::INLINE_SIZE_64;
#[cfg(feature = "v8")]
use crate::src::copies::lib::tuple::{cmp_value_node, eq_value_node};
#[cfg(feature = "v8")]
use crate::src::copies::maglev::maglev_kna_map::{MAX_CHILDREN, MAX_DEPTH, MIN_KEYS};
#[cfg(feature = "v8")]
use crate::src::maglev::maglev_ir::{PropertyKey, ValueNode};
#[cfg(feature = "v8")]
use crate::src::maglev::maglev_known_node_aspects::{
    AvailableExpression, DestructivelyMergeWith, Includes,
    KnownNodeAspectsClearUnstableNodeAspectsForElementsTransitionClosure_2, KnownNodeAspectsClosure,
    KnownNodeAspectsClosure_2, KnownNodeAspectsClosure_3, KnownNodeAspectsMergeClosure, KnownNodeAspectsMergeClosure_2,
    KnownNodeAspectsMergeClosure_3, KnownNodeAspectsMergeForLoopClosure, KnownNodeAspectsMergeForLoopClosure_10,
    KnownNodeAspectsMergeForLoopClosure_12, KnownNodeAspectsMergeForLoopClosure_14,
    KnownNodeAspectsMergeForLoopClosure_2, KnownNodeAspectsMergeForLoopClosure_3,
    KnownNodeAspectsMergeForLoopClosure_4, KnownNodeAspectsMergeForLoopClosure_5,
    KnownNodeAspectsMergeForLoopClosure_6, KnownNodeAspectsMergeForLoopClosure_7,
    KnownNodeAspectsMergeForLoopClosure_9, KnownNodeAspectsRemoveBackedgeNodesIfClosure_3,
    KnownNodeAspectsRemoveBackedgeNodesIfClosure_5, KnownNodeAspectsRemoveBackedgeNodesIfClosure_6,
    KnownNodeAspectsRemoveBackedgeNodesIfClosure_7, MaybeNullAspectIncludesClosure, NodeInfo,
    RemapLoopHeaderPhisClosure, RemapPropertyAndContextNodesClosure, UnwrapIdentitiesAndPhisInKeysClosure,
};
#[cfg(feature = "v8")]
use crate::src::zone::zone::Zone;
#[cfg(not(feature = "libv8.so"))]
use crate::lib::functional::equal_to;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DefaultMergeFunc {
    pub _empty: u8,
}

impl DefaultMergeFunc {
    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn call<Key: Copy>(self, p1: Ptr<Key>, lhs: Ptr<ValueNode>, rhs: Ptr<ValueNode>) -> bool { lhs == rhs }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NeverKeepLhsOnly {
    pub _empty: u8,
}

impl NeverKeepLhsOnly {
    #[inline]
    pub unsafe fn call<Key: Copy, Value: Copy>(self, p1: Ptr<Key>, p2: Ptr<Value>) -> bool { false }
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
    pub root: Ptr<TreeNodeBase<Key, Value, MAX_KEYS>>,
    pub pool: Ptr<KnaMapPool<Key, Value, MAX_KEYS, LeafNode_2<Key, Value, MAX_KEYS>, N>>,
    pub size: u32,
}

#[cfg(feature = "v8")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct KnaMap<Key, Value, const MAX_KEYS: usize, const N: usize> {
    pub root: Ptr<TreeNodeBase<Key, Value, MAX_KEYS>>,
    pub pool: Ptr<KnaMapPool<Key, Value, MAX_KEYS, LeafNode<Key, Value, MAX_KEYS>, N>>,
    pub size: u32,
}

#[cfg(feature = "unittests")]
pub type KnaMapI32 = KnaMap<i32, KnaMap_2<i32, i32, 4, 5>, 4, 5>;

#[cfg(feature = "v8")]
pub type KnaMapValueNodePair = KnaMap<pair<Ptr<ValueNode>, Ptr<ValueNode>>, Ptr<ValueNode>, 8, 9>;

#[cfg(feature = "v8")]
pub type KnaMapValueNodeTuple = KnaMap<tuple_3<Ptr<ValueNode>>, Ptr<ValueNode>, 8, 9>;

#[cfg(feature = "v8")]
pub type KnaMapPropertyKey = KnaMap<PropertyKey, KnaMap<Ptr<ValueNode>, Ptr<ValueNode>, 8, 9>, 8, 9>;

#[cfg(feature = "v8")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct KnaMapPool<Key, Value, const MAX_KEYS: usize, T, const N: usize> {
    pub zone: Ptr<Zone>,
    pub free_leaves: Ptr<T>,
    pub free_internals: Ptr<InternalNode<Key, Value, MAX_KEYS, N>>,
    pub _of: PhantomData<Value>,
}

#[cfg(feature = "v8")]
impl<Key: Copy, Value: Copy, const MAX_KEYS: usize, T: Copy, const N: usize> KnaMapPool<Key, Value, MAX_KEYS, T, N> {
    #[inline]
    pub unsafe fn new(z: Ptr<Zone>) -> Self {
        Self { zone: z, free_leaves: Ptr::null(), free_internals: Ptr::null(), _of: PhantomData }
    }
}

#[cfg(feature = "v8")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct KnaMapConstIterator<Key, Value, const MAX_KEYS: usize, T, const N: usize> {
    pub leaf: Ptr<T>,
    pub idx: u16,
    pub depth: u16,
    pub stack: [ConstIteratorStackEntry<Key, Value, MAX_KEYS, N>; MAX_DEPTH],
    pub _of: PhantomData<Value>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConstIteratorStackEntry<Key, Value, const MAX_KEYS: usize, const N: usize> {
    pub node: Ptr<InternalNode<Key, Value, MAX_KEYS, N>>,
    pub child_idx: u16,
    pub _of: PhantomData<Value>,
}

#[cfg(feature = "v8")]
impl<Key: Copy, Value: Copy, const MAX_KEYS: usize, T: Copy, const N: usize>
    KnaMapConstIterator<Key, Value, MAX_KEYS, T, N>
{
    #[inline]
    pub unsafe fn construct(&self) {
        self.m().leaf = Ptr::null();
        self.m().idx = 0;
        self.m().depth = 0;
    }

    #[inline]
    pub unsafe fn construct_with_leaf(&self, leaf: Ptr<T>, idx: u16) {
        self.m().leaf = leaf;
        self.m().idx = idx;
        self.m().depth = 0;
    }

    #[inline]
    pub unsafe fn construct_with_root(&self, root: Ptr<TreeNodeBase<Key, Value, MAX_KEYS>>) {
        self.m().leaf = Ptr::null();
        self.m().idx = 0;
        self.m().depth = 0;
        if root.is_null() {
            return;
        }
        self.descend_to_leftmost(root);
    }

    #[inline]
    pub unsafe fn eq(&self, other: Ptr<Self>) -> bool { self.leaf == other.leaf && self.idx == other.idx }

    #[inline]
    pub unsafe fn ne(&self, other: Ptr<Self>) -> bool { !self.eq(other) }

    #[inline]
    pub unsafe fn skip_current_leaf(&self) {
        // DCHECK_NOT_NULL(leaf);
        // DCHECK(can_advance);
        self.advance_to_next_leaf();
    }

    #[inline]
    pub unsafe fn current_leaf(&self) -> Ptr<T> { self.leaf }

    #[inline]
    pub unsafe fn current_index(&self) -> u16 { self.idx }

    #[inline]
    pub unsafe fn descend_to_leftmost(&self, mut curr: Ptr<TreeNodeBase<Key, Value, MAX_KEYS>>) {
        while !curr.is_leaf {
            let internal = curr.cast::<InternalNode<Key, Value, MAX_KEYS, N>>();
            // DCHECK_LT(depth, MAX_DEPTH);
            *self
                .stack
                .p()
                .cast::<ConstIteratorStackEntry<Key, Value, MAX_KEYS, N>>()
                .offset({
                    let v = self.depth;
                    self.m().depth = v.wrapping_add(1);
                    v
                } as isize)
                .m() =
                ConstIteratorStackEntry::<Key, Value, MAX_KEYS, N> { node: internal, child_idx: 0, _of: PhantomData };
            curr = internal.children[0];
        }
        self.m().leaf = curr.cast();
        self.m().idx = 0;
    }

    #[inline]
    pub unsafe fn advance_to_next_leaf(&self) {
        while self.depth > 0 {
            let top = self
                .stack
                .p()
                .cast::<ConstIteratorStackEntry<Key, Value, MAX_KEYS, N>>()
                .offset((self.depth as i32 - 1) as isize);
            top.m().child_idx = top.child_idx.wrapping_add(1);
            if top.child_idx <= top.node.num_keys {
                self.descend_to_leftmost(
                    *top.node
                        .children
                        .p()
                        .cast::<Ptr<TreeNodeBase<Key, Value, MAX_KEYS>>>()
                        .offset(top.child_idx as isize),
                );
                return;
            }
            self.m().depth = self.depth.wrapping_sub(1);
        }
        self.m().leaf = Ptr::null();
        self.m().idx = 0;
    }
}

#[cfg(not(feature = "libv8.so"))]
#[cfg(feature = "v8")]
impl<Key: Copy, Value: Copy, const MAX_KEYS: usize, const N: usize>
    KnaMapConstIterator<Key, Value, MAX_KEYS, LeafNode_2<Key, Value, MAX_KEYS>, N>
{
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn deref(&self) -> Ptr<pair<Key, Value>> { self.leaf.entries().offset(self.idx as isize) }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn arrow(&self) -> Ptr<pair<Key, Value>> { self.leaf.entries().offset(self.idx as isize) }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn inc(&self) -> Ptr<Self> {
        // DCHECK_NOT_NULL(leaf);
        self.m().idx = self.idx.wrapping_add(1);
        if self.idx < self.leaf.num_keys {
            return self.p();
        }
        self.advance_to_next_leaf();
        self.p()
    }
}

#[cfg(feature = "v8")]
impl<Key: Copy, Value: Copy, const MAX_KEYS: usize, const N: usize>
    KnaMapConstIterator<Key, Value, MAX_KEYS, LeafNode<Key, Value, MAX_KEYS>, N>
{
    #[inline]
    pub unsafe fn deref(&self) -> Ptr<pair<Key, Value>> { self.leaf.entries().offset(self.idx as isize) }

    #[inline]
    pub unsafe fn arrow(&self) -> Ptr<pair<Key, Value>> { self.leaf.entries().offset(self.idx as isize) }

    #[inline]
    pub unsafe fn inc(&self) -> Ptr<Self> {
        // DCHECK_NOT_NULL(leaf);
        // DCHECK(can_advance);
        self.m().idx = self.idx.wrapping_add(1);
        if self.idx < self.leaf.num_keys {
            return self.p();
        }
        self.advance_to_next_leaf();
        self.p()
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct KnaMapIterator<Key, Value, const MAX_KEYS: usize = 8> {
    pub ptr: Ptr<pair<Key, Value>>,
}

impl<Key: Copy, Value: Copy, const MAX_KEYS: usize> KnaMapIterator<Key, Value, MAX_KEYS> {
    #[inline]
    pub unsafe fn new(ptr: Ptr<pair<Key, Value>>) -> Self { Self { ptr } }

    #[inline]
    pub unsafe fn arrow(self) -> Ptr<pair<Key, Value>> { self.ptr }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn eq<const N: usize>(
        self,
        other: Ptr<KnaMapConstIterator<Key, Value, MAX_KEYS, LeafNode<Key, Value, MAX_KEYS>, N>>,
    ) -> bool {
        self.ptr == if !other.current_leaf().is_null() { (*other).deref() } else { Ptr::null() }
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn ne<const N: usize>(
        self,
        other: Ptr<KnaMapConstIterator<Key, Value, MAX_KEYS, LeafNode<Key, Value, MAX_KEYS>, N>>,
    ) -> bool {
        !self.eq(other)
    }
}

rt::leads!([Key: Copy, Value: Copy, const MAX_KEYS: usize] KnaMapIterator<Key, Value, MAX_KEYS> => pair<Key, Value>, |this| this.arrow());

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
    pub unsafe fn next_free(&self) -> Ptr<Ptr<LeafNode_2<Key, Value, MAX_KEYS>>> {
        Ptr::new(&raw const self.storage as *mut Ptr<LeafNode_2<Key, Value, MAX_KEYS>>)
    }
}

rt::derives!([Key: Copy, Value: Copy, const MAX_KEYS: usize] LeafNode_2<Key, Value, MAX_KEYS>, base: TreeNodeBase<Key, Value, MAX_KEYS>);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LeafNode<Key, Value, const MAX_KEYS: usize = 8> {
    pub base: TreeNodeBase<Key, Value, MAX_KEYS>,
    pub storage: [rt::Room<pair<Key, Value>>; MAX_KEYS],
}

impl<Key: Copy, Value: Copy, const MAX_KEYS: usize> LeafNode<Key, Value, MAX_KEYS> {
    #[inline(always)]
    pub unsafe fn next_free(&self) -> Ptr<Ptr<LeafNode<Key, Value, MAX_KEYS>>> {
        Ptr::new(&raw const self.storage as *mut Ptr<LeafNode<Key, Value, MAX_KEYS>>)
    }
}

rt::derives!([Key: Copy, Value: Copy, const MAX_KEYS: usize] LeafNode<Key, Value, MAX_KEYS>, base: TreeNodeBase<Key, Value, MAX_KEYS>);

impl<Key: Copy, Value: Copy, const MAX_KEYS: usize> LeafNode_2<Key, Value, MAX_KEYS> {
    #[inline]
    pub unsafe fn entries_mut(&self) -> Ptr<pair<Key, Value>> { launder::<pair<Key, Value>>(self.storage.p().cast()) }

    #[inline]
    pub unsafe fn entries(&self) -> Ptr<pair<Key, Value>> { launder::<pair<Key, Value>>(self.storage.p().cast()) }

    #[inline]
    pub unsafe fn key(&self, i: usize) -> Ptr<Key> { self.entries().add(i).first.p() }

    #[inline]
    pub unsafe fn value(&self, i: usize) -> Ptr<Value> { self.entries_mut().add(i).second.p() }
}

impl<Key: Copy, Value: Copy, const MAX_KEYS: usize> LeafNode<Key, Value, MAX_KEYS> {
    #[inline]
    pub unsafe fn entries_mut(&self) -> Ptr<pair<Key, Value>> { launder::<pair<Key, Value>>(self.storage.p().cast()) }

    #[inline]
    pub unsafe fn entries(&self) -> Ptr<pair<Key, Value>> { launder::<pair<Key, Value>>(self.storage.p().cast()) }

    #[inline]
    pub unsafe fn key(&self, i: usize) -> Ptr<Key> { self.entries().add(i).first.p() }

    #[inline]
    pub unsafe fn value(&self, i: usize) -> Ptr<Value> { self.entries_mut().add(i).second.p() }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InternalNode<Key, Value, const MAX_KEYS: usize, const N: usize> {
    pub base: TreeNodeBase<Key, Value, MAX_KEYS>,
    pub key_storage: [rt::Room<Key>; MAX_KEYS],
    pub children: [Ptr<TreeNodeBase<Key, Value, MAX_KEYS>>; N],
    pub _of: PhantomData<Value>,
}

impl<Key: Copy, Value: Copy, const MAX_KEYS: usize, const N: usize> InternalNode<Key, Value, MAX_KEYS, N> {
    #[inline(always)]
    pub unsafe fn next_free(&self) -> Ptr<Ptr<InternalNode<Key, Value, MAX_KEYS, N>>> {
        Ptr::new(&raw const self.children as *mut Ptr<InternalNode<Key, Value, MAX_KEYS, N>>)
    }
}

rt::derives!([Key: Copy, Value: Copy, const MAX_KEYS: usize, const N: usize] InternalNode<Key, Value, MAX_KEYS, N>, base: TreeNodeBase<Key, Value, MAX_KEYS>);

impl<Key: Copy, Value: Copy, const MAX_KEYS: usize, const N: usize> InternalNode<Key, Value, MAX_KEYS, N> {
    #[inline]
    pub unsafe fn keys_mut(&self) -> Ptr<Key> { launder::<Key>(self.key_storage.p().cast()) }

    #[inline]
    pub unsafe fn keys(&self) -> Ptr<Key> { launder::<Key>(self.key_storage.p().cast()) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PathEntry<Key, Value, const MAX_KEYS: usize, const N: usize> {
    pub parent: Ptr<InternalNode<Key, Value, MAX_KEYS, N>>,
    pub child_idx: u16,
    pub _of: PhantomData<Value>,
}

#[cfg(feature = "unittests")]
impl<Key: Copy, Value: Copy, const MAX_KEYS: usize, const N: usize> KnaMap_2<Key, Value, MAX_KEYS, N> {
    #[inline]
    // DCHECK_NOT_NULL(pool);
    pub unsafe fn new(pool: Ptr<KnaMapPool<Key, Value, MAX_KEYS, LeafNode_2<Key, Value, MAX_KEYS>, N>>) -> Self {
        Self { root: Ptr::null(), pool, size: 0 }
    }

    #[inline]
    pub unsafe fn destroy(&self) { self.release(self.root); }

    #[inline]
    pub unsafe fn size(&self) -> usize { self.size as usize }

    #[inline]
    pub unsafe fn clear(&self) {
        self.release(self.root);
        self.m().root = Ptr::null();
        self.m().size = 0;
    }

    #[inline]
    pub unsafe fn begin(&self) -> KnaMapConstIterator<Key, Value, MAX_KEYS, LeafNode_2<Key, Value, MAX_KEYS>, N> {
        rt::local!(
            v = KnaMapConstIterator::<Key, Value, MAX_KEYS, LeafNode_2<Key, Value, MAX_KEYS>, N>::construct_with_root(
                self.root
            )
        );
        *v
    }

    #[inline]
    pub unsafe fn end(&self) -> KnaMapConstIterator<Key, Value, MAX_KEYS, LeafNode_2<Key, Value, MAX_KEYS>, N> {
        rt::local!(v = KnaMapConstIterator::<Key, Value, MAX_KEYS, LeafNode_2<Key, Value, MAX_KEYS>, N>::construct());
        *v
    }

    #[inline]
    pub unsafe fn contains(&self, k: Ptr<Key>) -> bool
    where
        Self: FindConstIteratorI32<Key, Value, MAX_KEYS, N>,
    {
        !self.find_entry(k).is_null()
    }

    #[inline]
    pub unsafe fn index<const M: u16, const K: usize, const L: usize, const N2: usize>(&self, k: Ptr<Key>) -> Ptr<Value>
    where
        Self: InsertImpl<Key, Value, M, K, L, N2>,
    {
        <Self as InsertImpl<Key, Value, M, K, L, N2>>::insert_impl(self, k).first.second.p()
    }

    #[inline]
    pub unsafe fn is_shared_with(&self, other: Ptr<Self>) -> bool { self.root == other.root }

    #[inline]
    pub unsafe fn set_key(node: Ptr<InternalNode<Key, Value, MAX_KEYS, N>>, i: usize, k: Key) {
        rt::new_at(node.keys_mut().add(i), k);
    }

    #[inline]
    pub unsafe fn min_key(mut node: Ptr<TreeNodeBase<Key, Value, MAX_KEYS>>) -> Ptr<Key> {
        while !node.is_leaf {
            node = node.cast::<InternalNode<Key, Value, MAX_KEYS, N>>().children[0];
        }
        node.cast::<LeafNode_2<Key, Value, MAX_KEYS>>().key(0)
    }

    #[inline]
    pub unsafe fn alloc_leaf(&self) -> Ptr<LeafNode_2<Key, Value, MAX_KEYS>> {
        // DCHECK_NOT_NULL(pool);
        let node: Ptr<LeafNode_2<Key, Value, MAX_KEYS>>;
        if !self.pool.free_leaves.is_null() {
            node = self.pool.free_leaves;
            self.pool.m().free_leaves = *node.next_free();
        } else {
            node = self.pool.zone.allocate(size_of::<LeafNode_2<Key, Value, MAX_KEYS>>()).cast();
        }
        node.m().ref_count = 1;
        node.m().num_keys = 0;
        node.m().is_leaf = true;
        node
    }

    #[inline]
    pub unsafe fn alloc_internal(&self) -> Ptr<InternalNode<Key, Value, MAX_KEYS, N>> {
        // DCHECK_NOT_NULL(pool);
        let node: Ptr<InternalNode<Key, Value, MAX_KEYS, N>>;
        if !self.pool.free_internals.is_null() {
            node = self.pool.free_internals;
            self.pool.m().free_internals = *node.next_free();
        } else {
            node = self.pool.zone.allocate(size_of::<InternalNode<Key, Value, MAX_KEYS, N>>()).cast();
        }
        node.m().ref_count = 1;
        node.m().num_keys = 0;
        node.m().is_leaf = false;
        node
    }

    #[inline]
    pub unsafe fn add_ref(node: Ptr<TreeNodeBase<Key, Value, MAX_KEYS>>) {
        if !node.is_null() {
            node.m().ref_count = node.ref_count.wrapping_add(1);
        }
    }

    #[inline]
    pub unsafe fn release(&self, node: Ptr<TreeNodeBase<Key, Value, MAX_KEYS>>) {
        if node.is_null() {
            return;
        }
        // DCHECK_GT(node->ref_count, 0u);
        node.m().ref_count = node.ref_count.wrapping_sub(1);
        if node.ref_count > 0 {
            return;
        }
        if node.is_leaf {
            let leaf = node.cast::<LeafNode_2<Key, Value, MAX_KEYS>>();
            *leaf.next_free().m() = self.pool.free_leaves;
            self.pool.m().free_leaves = leaf;
        } else {
            let internal = node.cast::<InternalNode<Key, Value, MAX_KEYS, N>>();
            let mut i: usize = 0;
            let n = internal.num_keys as usize;
            while i <= n {
                self.release(*internal.children.p().cast::<Ptr<TreeNodeBase<Key, Value, MAX_KEYS>>>().add(i));
                i += 1;
            }
            *internal.next_free().m() = self.pool.free_internals;
            self.pool.m().free_internals = internal;
        }
    }

    #[inline]
    pub unsafe fn unshare_leaf(
        &self,
        old_leaf: Ptr<LeafNode_2<Key, Value, MAX_KEYS>>,
    ) -> Ptr<LeafNode_2<Key, Value, MAX_KEYS>> {
        // DCHECK_GT(old_leaf->ref_count, 1u);
        let new_leaf = self.alloc_leaf();
        let count = old_leaf.num_keys as usize;
        new_leaf.m().num_keys = count as u16;
        let src = old_leaf.entries_mut();
        let dst = new_leaf.entries_mut();
        for i in 0..count {
            rt::new_at(dst.add(i), *src.add(i));
        }
        old_leaf.m().ref_count = old_leaf.ref_count.wrapping_sub(1);
        new_leaf
    }

    #[inline]
    pub unsafe fn unshare_internal(
        &self,
        old_internal: Ptr<InternalNode<Key, Value, MAX_KEYS, N>>,
    ) -> Ptr<InternalNode<Key, Value, MAX_KEYS, N>> {
        // DCHECK_GT(old_internal->ref_count, 1u);
        let new_internal = self.alloc_internal();
        let count = old_internal.num_keys as usize;
        new_internal.m().num_keys = count as u16;
        let src_keys = old_internal.keys_mut();
        for i in 0..count {
            Self::set_key(new_internal, i, *src_keys.add(i));
        }
        let mut i: usize = 0;
        while i <= count {
            let child = *old_internal.children.p().cast::<Ptr<TreeNodeBase<Key, Value, MAX_KEYS>>>().add(i);
            Self::add_ref(child);
            *new_internal.children.p().cast::<Ptr<TreeNodeBase<Key, Value, MAX_KEYS>>>().add(i).m() = child;
            i += 1;
        }
        old_internal.m().ref_count = old_internal.ref_count.wrapping_sub(1);
        new_internal
    }

    #[inline]
    pub unsafe fn unshare_path_to_leaf(
        &self,
        path: Ptr<PathEntry<Key, Value, MAX_KEYS, N>>,
        depth: usize,
        mut leaf: Ptr<LeafNode_2<Key, Value, MAX_KEYS>>,
    ) -> Ptr<LeafNode_2<Key, Value, MAX_KEYS>> {
        if depth == 0 {
            if leaf.ref_count > 1 {
                leaf = self.unshare_leaf(leaf);
                self.m().root = leaf.cast();
            }
            return leaf;
        }
        if path.add(0).parent.ref_count > 1 {
            path.add(0).m().parent = self.unshare_internal(path.add(0).parent);
            self.m().root = path.add(0).parent.cast();
        }
        for d in 1..depth {
            if path.add(d).parent.ref_count > 1 {
                path.add(d).m().parent = self.unshare_internal(path.add(d).parent);
                *path
                    .add(d - 1)
                    .parent
                    .children
                    .p()
                    .cast::<Ptr<TreeNodeBase<Key, Value, MAX_KEYS>>>()
                    .offset(path.add(d - 1).child_idx as isize)
                    .m() = path.add(d).parent.cast();
            }
        }
        if leaf.ref_count > 1 {
            leaf = self.unshare_leaf(leaf);
            *path
                .add(depth - 1)
                .parent
                .children
                .p()
                .cast::<Ptr<TreeNodeBase<Key, Value, MAX_KEYS>>>()
                .offset(path.add(depth - 1).child_idx as isize)
                .m() = leaf.cast();
        }
        leaf
    }

    #[inline]
    pub unsafe fn find_entry(&self, k: Ptr<Key>) -> Ptr<pair<Key, Value>>
    where
        Self: FindConstIteratorI32<Key, Value, MAX_KEYS, N>,
    {
        let it = <Self as FindConstIteratorI32<Key, Value, MAX_KEYS, N>>::find_const_iterator(self, k);
        if it.ne(Ptr::to(&mut self.end())) { it.deref() } else { Ptr::null() }
    }

    #[inline]
    pub unsafe fn insert_into_non_full_leaf(
        leaf: Ptr<LeafNode_2<Key, Value, MAX_KEYS>>,
        pos: usize,
        k: Ptr<Key>,
    ) -> Ptr<pair<Key, Value>>
    where
        pair<Key, Value>: New<Key, Ptr<Key>>,
    {
        // DCHECK_LT(leaf->num_keys, MAX_KEYS);
        let entries = leaf.entries_mut();
        let count = leaf.num_keys as usize;
        if pos < count {
            rt::new_at(entries.add(count), *entries.add(count - 1));
            let mut i = count - 1;
            while i > pos {
                entries.add(i).assign_move(entries.add(i - 1));
                i -= 1;
            }
        }
        let res = rt::new_at(
            entries.add(pos),
            <pair<Key, Value> as New<Key, Ptr<Key>>>::new(
                PIECEWISE_CONSTRUCT,
                forward_as_tuple_with_arg(k),
                forward_as_tuple_2(),
            ),
        );
        leaf.m().num_keys = (count + 1) as u16;
        res
    }

    #[inline]
    pub unsafe fn collect_leaves(
        node: Ptr<TreeNodeBase<Key, Value, MAX_KEYS>>,
        out: Ptr<SmallVector<Ptr<LeafNode_2<Key, Value, MAX_KEYS>>, 64>>,
    ) {
        if node.is_leaf {
            out.push_back(node.cast());
            return;
        }
        let internal = node.cast::<InternalNode<Key, Value, MAX_KEYS, N>>();
        let mut i: usize = 0;
        let n = internal.num_keys as usize;
        while i <= n {
            Self::collect_leaves(*internal.children.p().cast::<Ptr<TreeNodeBase<Key, Value, MAX_KEYS>>>().add(i), out);
            i += 1;
        }
    }

    #[inline]
    pub unsafe fn append_or_coalesce_leaf<const M: usize>(
        &self,
        out_leaves: Ptr<SmallVector<Ptr<LeafNode_2<Key, Value, MAX_KEYS>>, 64>>,
        mut leaf: Ptr<LeafNode_2<Key, Value, MAX_KEYS>>,
    ) {
        if out_leaves.empty() {
            out_leaves.push_back(leaf);
            return;
        }
        let mut prev = *out_leaves.back_mut();
        if prev.num_keys as usize >= M && leaf.num_keys as usize >= M {
            out_leaves.push_back(leaf);
            return;
        }
        if prev.ref_count > 1 {
            prev = self.unshare_leaf(prev);
            *out_leaves.back_mut().m() = prev;
        }
        let prev_count = prev.num_keys as usize;
        let leaf_count = leaf.num_keys as usize;
        let total = prev_count + leaf_count;
        let prev_entries = prev.entries_mut();
        if total <= MAX_KEYS {
            if leaf.ref_count == 1 {
                let leaf_entries = leaf.entries_mut();
                for i in 0..leaf_count {
                    rt::new_at(prev_entries.add(prev_count + i), *leaf_entries.add(i));
                }
            } else {
                let leaf_entries = leaf.entries_mut();
                for i in 0..leaf_count {
                    rt::new_at(prev_entries.add(prev_count + i), *leaf_entries.add(i));
                }
            }
            prev.m().num_keys = total as u16;
            self.release(leaf.cast());
            return;
        }
        if leaf.ref_count > 1 {
            leaf = self.unshare_leaf(leaf);
        }
        let leaf_entries = leaf.entries_mut();
        let target_prev = total / 2;
        if prev_count < target_prev {
            let move_count = target_prev.wrapping_sub(prev_count);
            for i in 0..move_count {
                rt::new_at(prev_entries.add(prev_count.wrapping_add(i)), *leaf_entries.add(i));
            }
            for i in 0..leaf_count.wrapping_sub(move_count) {
                leaf_entries.add(i).assign_move(leaf_entries.add(move_count.wrapping_add(i)));
            }
            prev.m().num_keys = target_prev as u16;
            leaf.m().num_keys = leaf_count.wrapping_sub(move_count) as u16;
        } else if prev_count > target_prev {
            let move_count = prev_count.wrapping_sub(target_prev);
            let mut i = leaf_count.wrapping_add(move_count);
            while i > move_count {
                let dst_idx = i - 1;
                let src_idx = dst_idx.wrapping_sub(move_count);
                if dst_idx >= leaf_count {
                    rt::new_at(leaf_entries.add(dst_idx), *leaf_entries.add(src_idx));
                } else {
                    leaf_entries.add(dst_idx).assign_move(leaf_entries.add(src_idx));
                }
                i -= 1;
            }
            for i in 0..move_count {
                if i >= leaf_count {
                    rt::new_at(leaf_entries.add(i), *prev_entries.add(target_prev.wrapping_add(i)));
                } else {
                    leaf_entries.add(i).assign_move(prev_entries.add(target_prev + i));
                }
            }
            prev.m().num_keys = target_prev as u16;
            leaf.m().num_keys = leaf_count.wrapping_add(move_count) as u16;
        }
        out_leaves.push_back(leaf);
    }

    #[inline]
    pub unsafe fn build_tree_from_leaves<const M: usize, const K: usize>(
        &self,
        leaves: Ptr<SmallVector<Ptr<LeafNode_2<Key, Value, MAX_KEYS>>, 64>>,
        total_size: usize,
    ) where
        SmallVector<Ptr<TreeNodeBase<Key, Value, MAX_KEYS>>, 64>: rt::Destroy,
    {
        if leaves.empty() {
            self.m().root = Ptr::null();
            self.m().size = 0;
            return;
        }
        self.m().size = total_size as u32;
        if leaves.size() == 1 {
            self.m().root = (*leaves.index_mut(0)).cast();
            return;
        }
        rt::object!(
            SmallVector<Ptr<TreeNodeBase<Key, Value, MAX_KEYS>>, 64>,
            current_level = <SmallVector<Ptr<TreeNodeBase<Key, Value, MAX_KEYS>>, 64>>::construct()
        );
        current_level.reserve(leaves.size());
        for l in rt::values(leaves.begin_mut(), leaves.end_mut()) {
            current_level.push_back(l.cast());
        }
        while current_level.size() > 1 {
            rt::object!(
                SmallVector<Ptr<TreeNodeBase<Key, Value, MAX_KEYS>>, 64>,
                next_level = <SmallVector<Ptr<TreeNodeBase<Key, Value, MAX_KEYS>>, 64>>::construct()
            );
            let m = current_level.size();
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
                let parent = self.alloc_internal();
                parent.m().num_keys = group_size.wrapping_sub(1) as u16;
                parent.m().children[0] = *current_level.index_mut(idx);
                for j in 1..group_size {
                    let child = *current_level.index_mut(idx.wrapping_add(j));
                    *parent.children.p().cast::<Ptr<TreeNodeBase<Key, Value, MAX_KEYS>>>().add(j).m() = child;
                    Self::set_key(parent, j - 1, *Self::min_key(child));
                }
                next_level.push_back(parent.cast());
                idx = idx.wrapping_add(group_size);
            }
            current_level.assign_move_small_vector_move::<{ INLINE_SIZE_64 }>(next_level);
        }
        self.m().root = *current_level.index_mut(0);
    }
}

#[cfg(feature = "v8")]
impl<Key: Copy, Value: Copy, const MAX_KEYS: usize, const N: usize> KnaMap<Key, Value, MAX_KEYS, N> {
    #[inline]
    // DCHECK_NOT_NULL(pool);
    pub unsafe fn new(pool: Ptr<KnaMapPool<Key, Value, MAX_KEYS, LeafNode<Key, Value, MAX_KEYS>, N>>) -> Self {
        Self { root: Ptr::null(), pool, size: 0 }
    }

    #[inline]
    pub unsafe fn new_copy(other: Ptr<Self>) -> Self {
        let this = Self { root: other.root, pool: other.pool, size: other.size };
        Self::add_ref(this.root);
        this
    }

    #[inline]
    pub unsafe fn destroy(&self)
    where
        Self: Release<Key, Value, MAX_KEYS>,
    {
        <Self as Release<Key, Value, MAX_KEYS>>::release(self, self.root);
    }

    #[inline]
    pub unsafe fn clear(&self)
    where
        Self: Release<Key, Value, MAX_KEYS>,
    {
        <Self as Release<Key, Value, MAX_KEYS>>::release(self, self.root);
        self.m().root = Ptr::null();
        self.m().size = 0;
    }

    #[inline]
    pub unsafe fn begin(&self) -> KnaMapConstIterator<Key, Value, MAX_KEYS, LeafNode<Key, Value, MAX_KEYS>, N> {
        rt::local!(
            v = KnaMapConstIterator::<Key, Value, MAX_KEYS, LeafNode<Key, Value, MAX_KEYS>, N>::construct_with_root(
                self.root
            )
        );
        *v
    }

    #[inline]
    pub unsafe fn end(&self) -> KnaMapConstIterator<Key, Value, MAX_KEYS, LeafNode<Key, Value, MAX_KEYS>, N> {
        rt::local!(v = KnaMapConstIterator::<Key, Value, MAX_KEYS, LeafNode<Key, Value, MAX_KEYS>, N>::construct());
        *v
    }

    #[inline]
    pub unsafe fn find(
        &self,
        k: Ptr<Key>,
    ) -> KnaMapConstIterator<Key, Value, MAX_KEYS, LeafNode<Key, Value, MAX_KEYS>, N>
    where
        Self: FindConstIterator<Key, Value, MAX_KEYS, N>,
    {
        <Self as FindConstIterator<Key, Value, MAX_KEYS, N>>::find_const_iterator(self, k)
    }

    #[inline]
    pub unsafe fn find_mut(&self, k: Ptr<Key>) -> KnaMapIterator<Key, Value, MAX_KEYS>
    where
        Self: FindMutableEntry<Key, Value>,
    {
        KnaMapIterator::new(<Self as FindMutableEntry<Key, Value>>::find_mutable_entry(self, k))
    }

    #[inline]
    pub unsafe fn try_emplace<T: Copy, U: Copy>(
        &self,
        k: Ptr<Key>,
        args: Ptr<T>,
    ) -> pair<KnaMapIterator<Key, Value, MAX_KEYS>, bool>
    where
        Self: InsertImplValueNodeWithArgs<Key, T, Value, Ptr<U>>,
    {
        let pair { first: ptr, second: inserted } =
            <Self as InsertImplValueNodeWithArgs<Key, T, Value, Ptr<U>>>::insert_impl(self, k, args);
        pair::with_u1(KnaMapIterator::<Key, Value, MAX_KEYS>::new(ptr), inserted)
    }

    #[inline]
    pub unsafe fn is_shared_with(&self, other: Ptr<Self>) -> bool { self.root == other.root }

    #[inline]
    pub unsafe fn set_key(node: Ptr<InternalNode<Key, Value, MAX_KEYS, N>>, i: usize, k: Key) {
        rt::new_at(node.keys_mut().add(i), k);
    }

    #[inline]
    pub unsafe fn min_key(mut node: Ptr<TreeNodeBase<Key, Value, MAX_KEYS>>) -> Ptr<Key> {
        while !node.is_leaf {
            node = node.cast::<InternalNode<Key, Value, MAX_KEYS, N>>().children[0];
        }
        node.cast::<LeafNode<Key, Value, MAX_KEYS>>().key(0)
    }

    #[inline]
    pub unsafe fn alloc_leaf(&self) -> Ptr<LeafNode<Key, Value, MAX_KEYS>> {
        // DCHECK_NOT_NULL(pool);
        let node: Ptr<LeafNode<Key, Value, MAX_KEYS>>;
        if !self.pool.free_leaves.is_null() {
            node = self.pool.free_leaves;
            self.pool.m().free_leaves = *node.next_free();
        } else {
            node = self.pool.zone.allocate(size_of::<LeafNode<Key, Value, MAX_KEYS>>()).cast();
        }
        node.m().ref_count = 1;
        node.m().num_keys = 0;
        node.m().is_leaf = true;
        node
    }

    #[inline]
    pub unsafe fn alloc_internal(&self) -> Ptr<InternalNode<Key, Value, MAX_KEYS, N>> {
        // DCHECK_NOT_NULL(pool);
        let node: Ptr<InternalNode<Key, Value, MAX_KEYS, N>>;
        if !self.pool.free_internals.is_null() {
            node = self.pool.free_internals;
            self.pool.m().free_internals = *node.next_free();
        } else {
            node = self.pool.zone.allocate(size_of::<InternalNode<Key, Value, MAX_KEYS, N>>()).cast();
        }
        node.m().ref_count = 1;
        node.m().num_keys = 0;
        node.m().is_leaf = false;
        node
    }

    #[inline]
    pub unsafe fn add_ref(node: Ptr<TreeNodeBase<Key, Value, MAX_KEYS>>) {
        if !node.is_null() {
            node.m().ref_count = node.ref_count.wrapping_add(1);
        }
    }

    #[inline]
    pub unsafe fn release_2(&self, node: Ptr<TreeNodeBase<Key, Value, MAX_KEYS>>)
    where
        pair<Key, Value>: Destroy,
    {
        if node.is_null() {
            return;
        }
        // DCHECK_GT(node->ref_count, 0u);
        node.m().ref_count = node.ref_count.wrapping_sub(1);
        if node.ref_count > 0 {
            return;
        }
        if node.is_leaf {
            let leaf = node.cast::<LeafNode<Key, Value, MAX_KEYS>>();
            let entries = leaf.entries_mut();
            let mut i: usize = 0;
            let n = leaf.num_keys as usize;
            while i < n {
                <pair<Key, Value> as Destroy>::destroy(&entries.add(i));
                i += 1;
            }
            *leaf.next_free().m() = self.pool.free_leaves;
            self.pool.m().free_leaves = leaf;
        } else {
            let internal = node.cast::<InternalNode<Key, Value, MAX_KEYS, N>>();
            let mut i: usize = 0;
            let n = internal.num_keys as usize;
            while i <= n {
                self.release_2(*internal.children.p().cast::<Ptr<TreeNodeBase<Key, Value, MAX_KEYS>>>().add(i));
                i += 1;
            }
            *internal.next_free().m() = self.pool.free_internals;
            self.pool.m().free_internals = internal;
        }
    }

    #[inline]
    pub unsafe fn unshare_leaf_2(
        &self,
        old_leaf: Ptr<LeafNode<Key, Value, MAX_KEYS>>,
    ) -> Ptr<LeafNode<Key, Value, MAX_KEYS>>
    where
        Value: NewCopy,
    {
        // DCHECK_GT(old_leaf->ref_count, 1u);
        let new_leaf = self.alloc_leaf();
        let count = old_leaf.num_keys as usize;
        new_leaf.m().num_keys = count as u16;
        let src = old_leaf.entries_mut();
        let dst = new_leaf.entries_mut();
        for i in 0..count {
            rt::new_at(dst.add(i), pair::<Key, Value>::new_copy_pair_2(src.add(i)));
        }
        old_leaf.m().ref_count = old_leaf.ref_count.wrapping_sub(1);
        new_leaf
    }

    #[inline]
    pub unsafe fn unshare_internal(
        &self,
        old_internal: Ptr<InternalNode<Key, Value, MAX_KEYS, N>>,
    ) -> Ptr<InternalNode<Key, Value, MAX_KEYS, N>> {
        // DCHECK_GT(old_internal->ref_count, 1u);
        let new_internal = self.alloc_internal();
        let count = old_internal.num_keys as usize;
        new_internal.m().num_keys = count as u16;
        let src_keys = old_internal.keys_mut();
        for i in 0..count {
            Self::set_key(new_internal, i, *src_keys.add(i));
        }
        let mut i: usize = 0;
        while i <= count {
            let child = *old_internal.children.p().cast::<Ptr<TreeNodeBase<Key, Value, MAX_KEYS>>>().add(i);
            Self::add_ref(child);
            *new_internal.children.p().cast::<Ptr<TreeNodeBase<Key, Value, MAX_KEYS>>>().add(i).m() = child;
            i += 1;
        }
        old_internal.m().ref_count = old_internal.ref_count.wrapping_sub(1);
        new_internal
    }

    #[inline]
    pub unsafe fn unshare_path_to_leaf(
        &self,
        path: Ptr<PathEntry<Key, Value, MAX_KEYS, N>>,
        depth: usize,
        mut leaf: Ptr<LeafNode<Key, Value, MAX_KEYS>>,
    ) -> Ptr<LeafNode<Key, Value, MAX_KEYS>>
    where
        Self: UnshareLeaf<Key, Value, MAX_KEYS>,
    {
        if depth == 0 {
            if leaf.ref_count > 1 {
                leaf = <Self as UnshareLeaf<Key, Value, MAX_KEYS>>::unshare_leaf(self, leaf);
                self.m().root = leaf.cast();
            }
            return leaf;
        }
        if path.add(0).parent.ref_count > 1 {
            path.add(0).m().parent = self.unshare_internal(path.add(0).parent);
            self.m().root = path.add(0).parent.cast();
        }
        for d in 1..depth {
            if path.add(d).parent.ref_count > 1 {
                path.add(d).m().parent = self.unshare_internal(path.add(d).parent);
                *path
                    .add(d - 1)
                    .parent
                    .children
                    .p()
                    .cast::<Ptr<TreeNodeBase<Key, Value, MAX_KEYS>>>()
                    .offset(path.add(d - 1).child_idx as isize)
                    .m() = path.add(d).parent.cast();
            }
        }
        if leaf.ref_count > 1 {
            leaf = <Self as UnshareLeaf<Key, Value, MAX_KEYS>>::unshare_leaf(self, leaf);
            *path
                .add(depth - 1)
                .parent
                .children
                .p()
                .cast::<Ptr<TreeNodeBase<Key, Value, MAX_KEYS>>>()
                .offset(path.add(depth - 1).child_idx as isize)
                .m() = leaf.cast();
        }
        leaf
    }

    #[inline]
    pub unsafe fn insert_into_non_full_leaf_kna_map_pool<T: Copy, U: Copy>(
        leaf: Ptr<LeafNode<Key, Value, MAX_KEYS>>,
        pos: usize,
        k: Ptr<Key>,
        args: Ptr<Ptr<KnaMapPool<T, T, MAX_KEYS, U, N>>>,
    ) -> Ptr<pair<Key, Value>>
    where
        pair<Key, Value>: NewMove
            + AssignMoveI32
            + Destroy
            + NewWithPiecewiseConstructT<
                Key,
                Ptr<KnaMapPool<T, T, MAX_KEYS, U, N>>,
                Ptr<Key>,
                Ptr<Ptr<KnaMapPool<T, T, MAX_KEYS, U, N>>>,
            >,
    {
        // DCHECK_LT(leaf->num_keys, MAX_KEYS);
        let entries = leaf.entries_mut();
        let count = leaf.num_keys as usize;
        if pos < count {
            rt::new_at(entries.add(count), <pair<Key, Value> as NewMove>::new_move(entries.add(count - 1)));
            let mut i = count - 1;
            while i > pos {
                <pair<Key, Value> as AssignMoveI32>::assign_move(&entries.add(i), entries.add(i - 1));
                i -= 1;
            }
            <pair<Key, Value> as Destroy>::destroy(&entries.add(pos));
        }
        let res = rt::new_at(
            entries.add(pos),
            pair::<Key, Value>::with_pc_piecewise_construct_t::<Ptr<KnaMapPool<T, T, MAX_KEYS, U, N>>>(
                PIECEWISE_CONSTRUCT,
                forward_as_tuple_with_arg(k),
                forward_as_tuple(args),
            ),
        );
        leaf.m().num_keys = (count + 1) as u16;
        res
    }

    #[inline]
    pub unsafe fn collect_leaves(
        node: Ptr<TreeNodeBase<Key, Value, MAX_KEYS>>,
        out: Ptr<SmallVector<Ptr<LeafNode<Key, Value, MAX_KEYS>>, 64>>,
    ) {
        if node.is_leaf {
            out.push_back(node.cast());
            return;
        }
        let internal = node.cast::<InternalNode<Key, Value, MAX_KEYS, N>>();
        let mut i: usize = 0;
        let n = internal.num_keys as usize;
        while i <= n {
            Self::collect_leaves(*internal.children.p().cast::<Ptr<TreeNodeBase<Key, Value, MAX_KEYS>>>().add(i), out);
            i += 1;
        }
    }

    #[inline]
    pub unsafe fn append_or_coalesce_leaf_2<const M: usize>(
        &self,
        out_leaves: Ptr<SmallVector<Ptr<LeafNode<Key, Value, MAX_KEYS>>, 64>>,
        mut leaf: Ptr<LeafNode<Key, Value, MAX_KEYS>>,
    ) where
        Value: NewCopy,
        pair<Key, Value>: NewMove + Destroy + AssignMoveI32,
    {
        if out_leaves.empty() {
            out_leaves.push_back(leaf);
            return;
        }
        let mut prev = *out_leaves.back_mut();
        if prev.num_keys as usize >= M && leaf.num_keys as usize >= M {
            out_leaves.push_back(leaf);
            return;
        }
        if prev.ref_count > 1 {
            prev = self.unshare_leaf_2(prev);
            *out_leaves.back_mut().m() = prev;
        }
        let prev_count = prev.num_keys as usize;
        let leaf_count = leaf.num_keys as usize;
        let total = prev_count + leaf_count;
        let prev_entries = prev.entries_mut();
        if total <= MAX_KEYS {
            if leaf.ref_count == 1 {
                let leaf_entries = leaf.entries_mut();
                for i in 0..leaf_count {
                    rt::new_at(
                        prev_entries.add(prev_count + i),
                        <pair<Key, Value> as NewMove>::new_move(leaf_entries.add(i)),
                    );
                }
            } else {
                let leaf_entries = leaf.entries_mut();
                for i in 0..leaf_count {
                    rt::new_at(
                        prev_entries.add(prev_count + i),
                        pair::<Key, Value>::new_copy_pair_2(leaf_entries.add(i)),
                    );
                }
            }
            prev.m().num_keys = total as u16;
            self.release_2(leaf.cast());
            return;
        }
        if leaf.ref_count > 1 {
            leaf = self.unshare_leaf_2(leaf);
        }
        let leaf_entries = leaf.entries_mut();
        let target_prev = total / 2;
        if prev_count < target_prev {
            let move_count = target_prev.wrapping_sub(prev_count);
            for i in 0..move_count {
                rt::new_at(
                    prev_entries.add(prev_count.wrapping_add(i)),
                    <pair<Key, Value> as NewMove>::new_move(leaf_entries.add(i)),
                );
            }
            for i in 0..leaf_count.wrapping_sub(move_count) {
                <pair<Key, Value> as AssignMoveI32>::assign_move(
                    &leaf_entries.add(i),
                    leaf_entries.add(move_count.wrapping_add(i)),
                );
            }
            for i in leaf_count.wrapping_sub(move_count)..leaf_count {
                <pair<Key, Value> as Destroy>::destroy(&leaf_entries.add(i));
            }
            prev.m().num_keys = target_prev as u16;
            leaf.m().num_keys = leaf_count.wrapping_sub(move_count) as u16;
        } else if prev_count > target_prev {
            let move_count = prev_count.wrapping_sub(target_prev);
            let mut i = leaf_count.wrapping_add(move_count);
            while i > move_count {
                let dst_idx = i - 1;
                let src_idx = dst_idx.wrapping_sub(move_count);
                if dst_idx >= leaf_count {
                    rt::new_at(
                        leaf_entries.add(dst_idx),
                        <pair<Key, Value> as NewMove>::new_move(leaf_entries.add(src_idx)),
                    );
                } else {
                    <pair<Key, Value> as AssignMoveI32>::assign_move(
                        &leaf_entries.add(dst_idx),
                        leaf_entries.add(src_idx),
                    );
                }
                i -= 1;
            }
            for i in 0..move_count {
                if i >= leaf_count {
                    rt::new_at(
                        leaf_entries.add(i),
                        <pair<Key, Value> as NewMove>::new_move(prev_entries.add(target_prev.wrapping_add(i))),
                    );
                } else {
                    <pair<Key, Value> as AssignMoveI32>::assign_move(
                        &leaf_entries.add(i),
                        prev_entries.add(target_prev + i),
                    );
                }
                <pair<Key, Value> as Destroy>::destroy(&prev_entries.add(target_prev.wrapping_add(i)));
            }
            prev.m().num_keys = target_prev as u16;
            leaf.m().num_keys = leaf_count.wrapping_add(move_count) as u16;
        }
        out_leaves.push_back(leaf);
    }

    #[inline]
    pub unsafe fn build_tree_from_leaves<const M: usize, const K: usize>(
        &self,
        leaves: Ptr<SmallVector<Ptr<LeafNode<Key, Value, MAX_KEYS>>, 64>>,
        total_size: usize,
    ) where
        SmallVector<Ptr<TreeNodeBase<Key, Value, MAX_KEYS>>, 64>: rt::Destroy,
    {
        if leaves.empty() {
            self.m().root = Ptr::null();
            self.m().size = 0;
            return;
        }
        self.m().size = total_size as u32;
        if leaves.size() == 1 {
            self.m().root = (*leaves.index_mut(0)).cast();
            return;
        }
        rt::object!(
            SmallVector<Ptr<TreeNodeBase<Key, Value, MAX_KEYS>>, 64>,
            current_level = <SmallVector<Ptr<TreeNodeBase<Key, Value, MAX_KEYS>>, 64>>::construct()
        );
        current_level.reserve(leaves.size());
        for l in rt::values(leaves.begin_mut(), leaves.end_mut()) {
            current_level.push_back(l.cast());
        }
        while current_level.size() > 1 {
            rt::object!(
                SmallVector<Ptr<TreeNodeBase<Key, Value, MAX_KEYS>>, 64>,
                next_level = <SmallVector<Ptr<TreeNodeBase<Key, Value, MAX_KEYS>>, 64>>::construct()
            );
            let m = current_level.size();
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
                let parent = self.alloc_internal();
                parent.m().num_keys = group_size.wrapping_sub(1) as u16;
                parent.m().children[0] = *current_level.index_mut(idx);
                for j in 1..group_size {
                    let child = *current_level.index_mut(idx.wrapping_add(j));
                    *parent.children.p().cast::<Ptr<TreeNodeBase<Key, Value, MAX_KEYS>>>().add(j).m() = child;
                    Self::set_key(parent, j - 1, *Self::min_key(child));
                }
                next_level.push_back(parent.cast());
                idx = idx.wrapping_add(group_size);
            }
            current_level.assign_move_small_vector_move::<{ INLINE_SIZE_64 }>(next_level);
        }
        self.m().root = *current_level.index_mut(0);
    }
}

#[cfg(feature = "unittests")]
impl<Key: Copy, Value: Copy> KnaMap_2<Key, Value, 4, 5> {
    #[inline]
    pub unsafe fn new_copy(other: Ptr<Self>) -> Self {
        let this = Self { root: other.root, pool: other.pool, size: other.size };
        Self::add_ref(this.root);
        this
    }
}

#[cfg(feature = "unittests")]
impl<const MAX_KEYS: usize, const N: usize> KnaMap_2<i32, i32, MAX_KEYS, N> {
    #[inline]
    pub unsafe fn assign(&self, other: Ptr<Self>) -> Ptr<Self> {
        if self.p() != other {
            // DCHECK_EQ(pool->zone, other.pool->zone);
            Self::add_ref(other.root);
            self.release(self.root);
            self.m().root = other.root;
            self.m().pool = other.pool;
            self.m().size = other.size;
        }
        self.p()
    }

    #[inline]
    pub unsafe fn assign_move(&self, other: Ptr<Self>) -> Ptr<Self> {
        if self.p() != other {
            // DCHECK_EQ(pool->zone, other.pool->zone);
            self.release(self.root);
            self.m().root = other.root;
            self.m().pool = other.pool;
            self.m().size = other.size;
            other.m().root = Ptr::null();
            other.m().size = 0;
        }
        self.p()
    }

    #[inline]
    pub unsafe fn empty(&self) -> bool { self.size == 0 }

    #[inline]
    pub unsafe fn find(
        &self,
        k: Ptr<i32>,
    ) -> KnaMapConstIterator<i32, i32, MAX_KEYS, LeafNode_2<i32, i32, MAX_KEYS>, N> {
        self.find_const_iterator(k)
    }

    #[inline]
    pub unsafe fn try_emplace<Args0: Copy, const M: u16, const K: usize, const L: usize, const N2: usize>(
        &self,
        k: Ptr<i32>,
        args: Ptr<i32>,
    ) -> pair<KnaMapIterator<i32, i32, MAX_KEYS>, bool>
    where
        Ptr<i32>: ForwardAsTuple<Args0>,
    {
        let pair { first: ptr, second: inserted } = self.insert_impl::<Args0, M, K, L, N2>(k, args);
        pair::with_u1(KnaMapIterator::<i32, i32, MAX_KEYS>::new(ptr), inserted)
    }

    #[inline]
    pub unsafe fn erase<const M: usize, const K: usize>(&self, k: Ptr<i32>) -> usize
    where
        SmallVector<Ptr<TreeNodeBase<i32, i32, MAX_KEYS>>, 64>: rt::Destroy,
        SmallVector<Ptr<LeafNode_2<i32, i32, MAX_KEYS>>, 64>: rt::Destroy,
    {
        if self.root.is_null() {
            return 0;
        }
        rt::local!(path, [PathEntry<i32, i32, MAX_KEYS, N>; MAX_DEPTH]);
        let mut depth: usize = 0;
        let mut curr = self.root;
        while !curr.is_leaf {
            let internal = curr.cast::<InternalNode<i32, i32, MAX_KEYS, N>>();
            let idx = Self::find_child_index(internal, k);
            // DCHECK_LT(depth, MAX_DEPTH);
            *path.cast::<PathEntry<i32, i32, MAX_KEYS, N>>().add(depth).m() =
                PathEntry::<i32, i32, MAX_KEYS, N> { parent: internal, child_idx: idx as u16, _of: PhantomData };
            depth = depth.wrapping_add(1);
            curr = *internal.children.p().cast::<Ptr<TreeNodeBase<i32, i32, MAX_KEYS>>>().add(idx);
        }
        let mut leaf = curr.cast::<LeafNode_2<i32, i32, MAX_KEYS>>();
        let pos = Self::lower_bound(leaf, k);
        if pos == leaf.num_keys as usize || *leaf.key(pos) != *k {
            return 0;
        }
        if depth == 0 || leaf.num_keys as usize > M {
            if depth == 0 && leaf.num_keys == 1 {
                self.release(self.root);
                self.m().root = Ptr::null();
                self.m().size = 0;
                return 1;
            }
            leaf = self.unshare_path_to_leaf(path.cast(), depth, leaf);
            let entries = leaf.entries_mut();
            let count = leaf.num_keys as usize;
            let mut i = pos;
            while i.wrapping_add(1) < count {
                entries.add(i).assign_move(entries.add(i.wrapping_add(1)));
                i = i.wrapping_add(1);
            }
            leaf.m().num_keys = count.wrapping_sub(1) as u16;
            self.m().size = self.size.wrapping_sub(1);
            return 1;
        }
        self.erase_if::<_, M, K>(Ptr::to(&mut EraseClosure::<i32, i32, MAX_KEYS> { k, _of: PhantomData }))
    }

    /// Visits all entries in ascending key order, allowing `fn(const Key&,
    /// Value&)` to mutate `Value&` in place without changing keys or erasing
    /// entries. Unshares only leaves where `fn` actually modifies `val`.
    #[inline]
    pub unsafe fn mutate_values<T: Copy>(&self, fn_: impl Fn(T, Ptr<i32>) + Copy)
    where
        Self: MutateValuesRec_2<MAX_KEYS, N, T>,
    {
        if self.root.is_null() {
            return;
        }
        rt::local!(path, [PathEntry<i32, i32, MAX_KEYS, N>; MAX_DEPTH]);
        <Self as MutateValuesRec_2<MAX_KEYS, N, T>>::mutate_values_rec(
            self,
            self.root,
            path.cast(),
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
        &self,
        remap_key: impl Fn(i32) -> i32 + Copy,
        combine: impl Fn(Ptr<i32>, i32) + Copy,
    ) {
        if self.root.is_null() {
            return;
        }
        let mut any_changed = false;
        let begin = self.begin();
        let end = self.end();
        while begin.ne(end.p()) {
            let parts = begin.deref();
            let k = parts.first.p();
            if remap_key(*k) != *k {
                any_changed = true;
                break;
            }
            begin.inc();
        }
        if !any_changed {
            return;
        }
        rt::scoped!(Self, remapped = Self::new(self.pool));
        let begin_2 = self.begin();
        let end_2 = self.end();
        while begin_2.ne(end_2.p()) {
            let parts = begin_2.deref();
            let k = parts.first.p();
            let v = parts.second.p();
            let pair { first: it, second: inserted } =
                remapped.try_emplace::<Ptr<i32>, M, K, L, N2>(Ptr::to(&mut remap_key(*k)), v);
            if !inserted {
                combine(it.second.p(), *v);
            }
            begin_2.inc();
        }
        self.assign_move(remapped.p());
    }

    /// Visits entries in ascending key order, erasing those for which
    /// `pred(const Key&, Value&)` returns true. `pred` may mutate `Value&` in
    /// place for surviving entries. Preserves shared leaves when no entry in a
    /// leaf is erased or modified.
    #[inline]
    pub unsafe fn erase_if<Pred: Copy, const M: usize, const K: usize>(&self, pred: Ptr<Pred>) -> usize
    where
        SmallVector<Ptr<TreeNodeBase<i32, i32, MAX_KEYS>>, 64>: rt::Destroy,
        SmallVector<Ptr<LeafNode_2<i32, i32, MAX_KEYS>>, 64>: rt::Destroy,
        KnaMapEraseIfClosure<i32, i32, MAX_KEYS, Pred>: Call_2<MAX_KEYS> + Call_2<MAX_KEYS>,
    {
        if self.root.is_null() {
            return 0;
        }
        let process_leaf = KnaMapEraseIfClosure::<i32, i32, MAX_KEYS, Pred> { pred, _of: PhantomData };
        if self.root.is_leaf {
            let mut leaf = self.root.cast::<LeafNode_2<i32, i32, MAX_KEYS>>();
            let old_count = leaf.num_keys as usize;
            let write_idx = <KnaMapEraseIfClosure<i32, i32, MAX_KEYS, Pred> as Call_2<MAX_KEYS>>::call(
                &process_leaf,
                leaf.p(),
                leaf.ref_count == 1,
                move |l: Ptr<Ptr<LeafNode_2<i32, i32, MAX_KEYS>>>| {
                    *l.m() = self.unshare_leaf(*l);
                    self.m().root = (*l).cast();
                },
            );
            let erased = old_count.wrapping_sub(write_idx);
            if erased == 0 {
                return 0;
            }
            if write_idx == 0 {
                self.release(self.root);
                self.m().root = Ptr::null();
                self.m().size = 0;
                return erased;
            }
            leaf.m().num_keys = write_idx as u16;
            self.m().size = self.size.wrapping_sub(erased as u32);
            return erased;
        }
        rt::object!(
            SmallVector<Ptr<LeafNode_2<i32, i32, MAX_KEYS>>, 64>,
            old_leaves = <SmallVector<Ptr<LeafNode_2<i32, i32, MAX_KEYS>>, 64>>::construct()
        );
        Self::collect_leaves(self.root, old_leaves);
        rt::object!(
            SmallVector<Ptr<LeafNode_2<i32, i32, MAX_KEYS>>, 64>,
            out_leaves = <SmallVector<Ptr<LeafNode_2<i32, i32, MAX_KEYS>>, 64>>::construct()
        );
        let mut tree_detached = false;
        let mut leaf_idx: usize = 0;
        // Transfers ownership of all leaves from the internal tree to `old_leaves`
        // on the first mutation/erasure: increments each leaf's ref_count before
        // releasing `root` (which drops the internal nodes' references), so leaves
        // exclusively owned by `*this` end up with `ref_count == 1`.
        let ensure_detached = {
            let tree_detached = tree_detached.p();
            let leaf_idx = leaf_idx.p();
            move || {
                if *tree_detached {
                    return;
                }
                *tree_detached.m() = true;
                for l in rt::values(old_leaves.begin_mut(), old_leaves.end_mut()) {
                    Self::add_ref(l.cast());
                }
                self.release(self.root);
                self.m().root = Ptr::null();
                out_leaves.reserve(old_leaves.size());
                let mut j: usize = 0;
                while j < *leaf_idx {
                    out_leaves.push_back(*old_leaves.index_mut(j));
                    j += 1;
                }
            }
        };
        let old_total_size = self.size as usize;
        let mut new_total_size: usize = 0;
        while leaf_idx < old_leaves.size() {
            'next: {
                let mut leaf = *old_leaves.index_mut(leaf_idx);
                let old_count = leaf.num_keys as usize;
                let write_idx = <KnaMapEraseIfClosure<i32, i32, MAX_KEYS, Pred> as Call_2<MAX_KEYS>>::call(
                    &process_leaf,
                    leaf.p(),
                    tree_detached && leaf.ref_count == 1,
                    move |l: Ptr<Ptr<LeafNode_2<i32, i32, MAX_KEYS>>>| {
                        ensure_detached();
                        if (*l).ref_count > 1 {
                            *l.m() = self.unshare_leaf(*l);
                        }
                    },
                );
                if write_idx == 0 {
                    ensure_detached();
                    self.release(leaf.cast());
                    break 'next;
                }
                if write_idx < old_count {
                    leaf.m().num_keys = write_idx as u16;
                }
                new_total_size = new_total_size.wrapping_add(write_idx);
                if tree_detached {
                    self.append_or_coalesce_leaf::<M>(out_leaves, leaf);
                }
            }
            leaf_idx = leaf_idx.wrapping_add(1);
        }
        if !tree_detached {
            return 0;
        }
        self.build_tree_from_leaves::<K, M>(out_leaves, new_total_size);
        old_total_size.wrapping_sub(new_total_size)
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
    pub unsafe fn destructively_merge_with_run_randomized_differential_against_std_map_closure<
        const M: usize,
        const K: usize,
    >(
        &self,
        rhs: Ptr<Self>,
        merge: Ptr<KnaMapTestRunRandomizedDifferentialAgainstStdMapClosure<Self>>,
        keep_lhs_only: Ptr<KnaMapTestRunRandomizedDifferentialAgainstStdMapClosure_2<Self>>,
    ) where
        SmallVector<Ptr<TreeNodeBase<i32, i32, MAX_KEYS>>, 64>: rt::Destroy,
        SmallVector<Ptr<LeafNode_2<i32, i32, MAX_KEYS>>, 64>: rt::Destroy,
    {
        // DCHECK_NE(this, &rhs);
        // DCHECK_EQ(pool->zone, rhs.pool->zone);
        if self.root.is_null() {
            return;
        }
        if rhs.root.is_null() {
            self.erase_if::<_, M, K>(Ptr::to(&mut KnaMapDestructivelyMergeWithClosure_3::<
                i32,
                i32,
                MAX_KEYS,
                KnaMapTestRunRandomizedDifferentialAgainstStdMapClosure<KnaMap_2<i32, i32, MAX_KEYS, N>>,
                KnaMapTestRunRandomizedDifferentialAgainstStdMapClosure_2<KnaMap_2<i32, i32, MAX_KEYS, N>>,
                KnaMapTestRunRandomizedDifferentialAgainstStdMapClosure_2<KnaMap_2<i32, i32, MAX_KEYS, N>>,
            > {
                keep_lhs_only,
                _of: PhantomData,
            }));
            return;
        }
        if self.is_shared_with(rhs) && Self::can_skip_shared_range::<false, _, _>(self.begin(), self.end(), merge) {
            return;
        }
        let mut rhs_it = rhs.begin();
        let mut rhs_end = rhs.end();
        let mut eval_entry = KnaMapDestructivelyMergeWithClosure::<
            i32,
            i32,
            MAX_KEYS,
            KnaMapTestRunRandomizedDifferentialAgainstStdMapClosure<KnaMap_2<i32, i32, MAX_KEYS, N>>,
            KnaMapTestRunRandomizedDifferentialAgainstStdMapClosure_2<KnaMap_2<i32, i32, MAX_KEYS, N>>,
            KnaMapTestRunRandomizedDifferentialAgainstStdMapClosure<KnaMap_2<i32, i32, MAX_KEYS, N>>,
        > {
            merge,
            _of: PhantomData,
        };
        let process_leaf = KnaMapDestructivelyMergeWithClosure_2::<
            i32,
            i32,
            MAX_KEYS,
            KnaMapTestRunRandomizedDifferentialAgainstStdMapClosure<KnaMap_2<i32, i32, MAX_KEYS, N>>,
            KnaMapTestRunRandomizedDifferentialAgainstStdMapClosure_2<KnaMap_2<i32, i32, MAX_KEYS, N>>,
            LeafNode_2<i32, i32, MAX_KEYS>,
            KnaMapTestRunRandomizedDifferentialAgainstStdMapClosure<KnaMap_2<i32, i32, MAX_KEYS, N>>,
            KnaMapTestRunRandomizedDifferentialAgainstStdMapClosure_2<KnaMap_2<i32, i32, MAX_KEYS, N>>,
            N,
        > {
            rhs_it: rhs_it.p(),
            rhs_end: rhs_end.p(),
            eval_entry: eval_entry.p(),
            keep_lhs_only,
            _of: PhantomData,
        };
        if self.root.is_leaf {
            let mut leaf = self.root.cast::<LeafNode_2<i32, i32, MAX_KEYS>>();
            let old_count = leaf.num_keys as usize;
            let write_idx =
                process_leaf.call(leaf.p(), leaf.ref_count == 1, move |l: Ptr<Ptr<LeafNode_2<i32, i32, MAX_KEYS>>>| {
                    *l.m() = self.unshare_leaf(*l);
                    self.m().root = (*l).cast();
                });
            if write_idx == old_count {
                return;
            }
            if write_idx == 0 {
                self.release(self.root);
                self.m().root = Ptr::null();
                self.m().size = 0;
                return;
            }
            leaf.m().num_keys = write_idx as u16;
            self.m().size = write_idx as u32;
            return;
        }
        rt::object!(
            SmallVector<Ptr<LeafNode_2<i32, i32, MAX_KEYS>>, 64>,
            old_leaves = <SmallVector<Ptr<LeafNode_2<i32, i32, MAX_KEYS>>, 64>>::construct()
        );
        Self::collect_leaves(self.root, old_leaves);
        rt::object!(
            SmallVector<Ptr<LeafNode_2<i32, i32, MAX_KEYS>>, 64>,
            out_leaves = <SmallVector<Ptr<LeafNode_2<i32, i32, MAX_KEYS>>, 64>>::construct()
        );
        let mut tree_detached = false;
        let mut leaf_idx: usize = 0;
        let ensure_detached = {
            let tree_detached = tree_detached.p();
            let leaf_idx = leaf_idx.p();
            move || {
                if *tree_detached {
                    return;
                }
                *tree_detached.m() = true;
                for l in rt::values(old_leaves.begin_mut(), old_leaves.end_mut()) {
                    Self::add_ref(l.cast());
                }
                self.release(self.root);
                self.m().root = Ptr::null();
                out_leaves.reserve(old_leaves.size());
                let mut j: usize = 0;
                while j < *leaf_idx {
                    out_leaves.push_back(*old_leaves.index_mut(j));
                    j += 1;
                }
            }
        };
        let mut new_total_size: usize = 0;
        while leaf_idx < old_leaves.size() {
            'next: {
                let mut leaf = *old_leaves.index_mut(leaf_idx);
                let old_count = leaf.num_keys as usize;
                let first_k = leaf.key(0);
                while rhs_it.ne(rhs_end.p()) && rhs_it.arrow().first < *first_k {
                    rhs_it.inc();
                }
                if rhs_it.ne(rhs_end.p())
                    && rhs_it.current_leaf() == leaf
                    && Self::can_skip_shared_range::<false, _, _>(
                        leaf.entries_mut(),
                        leaf.entries_mut().add(old_count),
                        merge,
                    )
                {
                    // DCHECK_EQ(rhs_it.current_index(), 0);
                    rhs_it.skip_current_leaf();
                    new_total_size = new_total_size.wrapping_add(old_count);
                    if tree_detached {
                        self.append_or_coalesce_leaf::<M>(out_leaves, leaf);
                    }
                    break 'next;
                }
                let write_idx = process_leaf.call(
                    leaf.p(),
                    tree_detached && leaf.ref_count == 1,
                    move |l: Ptr<Ptr<LeafNode_2<i32, i32, MAX_KEYS>>>| {
                        ensure_detached();
                        if (*l).ref_count > 1 {
                            *l.m() = self.unshare_leaf(*l);
                        }
                    },
                );
                if write_idx == 0 {
                    ensure_detached();
                    self.release(leaf.cast());
                    break 'next;
                }
                if write_idx < old_count {
                    leaf.m().num_keys = write_idx as u16;
                }
                new_total_size = new_total_size.wrapping_add(write_idx);
                if tree_detached {
                    self.append_or_coalesce_leaf::<M>(out_leaves, leaf);
                }
            }
            leaf_idx = leaf_idx.wrapping_add(1);
        }
        if !tree_detached {
            return;
        }
        self.build_tree_from_leaves::<K, M>(out_leaves, new_total_size);
    }

    /// Returns true iff every entry `(k, a_val)` in `*this` (excluding entries
    /// where `is_empty(a_val)` is true) has a matching key `k` in `bs` with
    /// `compare(a_val, b_val)` returning true. Requires `compare(v, v) == true`
    /// (reflexivity) so shared subtrees and leaves can be skipped in O(1).
    #[inline]
    pub unsafe fn includes(
        &self,
        bs: Ptr<Self>,
        compare: impl Fn(i32, i32) -> bool + Copy,
        is_empty: impl Fn(i32) -> bool + Copy,
    ) -> bool {
        if self.is_shared_with(bs) {
            return true;
        }
        let a = self.begin();
        let b = bs.begin();
        while a.ne(Ptr::to(&mut self.end())) {
            if b.ne(Ptr::to(&mut bs.end()))
                && a.current_leaf() == b.current_leaf()
                && a.current_index() == b.current_index()
            {
                a.skip_current_leaf();
                b.skip_current_leaf();
                continue;
            }
            if is_empty(a.arrow().second) {
                a.inc();
                continue;
            }
            if b.eq(Ptr::to(&mut bs.end())) {
                return false;
            }
            while b.arrow().first < a.arrow().first {
                b.inc();
                if b.eq(Ptr::to(&mut bs.end())) {
                    return false;
                }
            }
            if a.arrow().first != b.arrow().first {
                return false;
            }
            if !compare(a.arrow().second, b.arrow().second) {
                return false;
            }
            a.inc();
            b.inc();
        }
        true
    }

    #[inline]
    pub unsafe fn includes_i32(&self, bs: Ptr<Self>, compare: Ptr<equal_to<i32>>) -> bool {
        if self.is_shared_with(bs) {
            return true;
        }
        let a = self.begin();
        let b = bs.begin();
        while a.ne(Ptr::to(&mut self.end())) {
            if b.ne(Ptr::to(&mut bs.end()))
                && a.current_leaf() == b.current_leaf()
                && a.current_index() == b.current_index()
            {
                a.skip_current_leaf();
                b.skip_current_leaf();
                continue;
            }
            if b.eq(Ptr::to(&mut bs.end())) {
                return false;
            }
            while b.arrow().first < a.arrow().first {
                b.inc();
                if b.eq(Ptr::to(&mut bs.end())) {
                    return false;
                }
            }
            if a.arrow().first != b.arrow().first {
                return false;
            }
            if !compare.call_2(a.arrow().second, b.arrow().second) {
                return false;
            }
            a.inc();
            b.inc();
        }
        true
    }

    /// LINT.IfChange(KnaMergeSkipShared)
    #[inline]
    pub unsafe fn can_skip_shared_range<const IS_DEFAULT_MERGE: bool, Iter: Copy, T: Copy>(
        first: Iter,
        last: Iter,
        merge: T,
    ) -> bool {
        IS_DEFAULT_MERGE
    }

    // LINT.ThenChange(maglev-known-node-aspects.cc:KnaMergeSkipShared)

    /// Tests whether a tentatively mutated copy `a` (initialized from `b`) is
    /// identical to `b`, allowing `erase_if`, `mutate_values`, and
    /// `DestructivelyMergeWith` to avoid unsharing a leaf when a callback leaves
    /// the value unchanged.
    #[inline]
    pub unsafe fn value_equals(a: i32, b: i32) -> bool { a == b }

    #[inline]
    pub unsafe fn insert_into_non_full_leaf_2<Args0: Copy>(
        leaf: Ptr<LeafNode_2<i32, i32, MAX_KEYS>>,
        pos: usize,
        k: Ptr<i32>,
        args: Ptr<i32>,
    ) -> Ptr<pair<i32, i32>>
    where
        Ptr<i32>: ForwardAsTuple<Args0>,
    {
        // DCHECK_LT(leaf->num_keys, MAX_KEYS);
        let entries = leaf.entries_mut();
        let count = leaf.num_keys as usize;
        if pos < count {
            rt::new_at(entries.add(count), *entries.add(count - 1));
            let mut i = count - 1;
            while i > pos {
                entries.add(i).assign_move(entries.add(i - 1));
                i -= 1;
            }
        }
        let res = rt::new_at(
            entries.add(pos),
            pair::<i32, i32>::with_pc_piecewise_construct_t(
                PIECEWISE_CONSTRUCT,
                forward_as_tuple_with_arg(k),
                <Ptr<i32> as ForwardAsTuple<Args0>>::forward_as_tuple(args),
            ),
        );
        leaf.m().num_keys = (count + 1) as u16;
        res
    }

    #[inline]
    pub unsafe fn insert_impl<Args0: Copy, const M: u16, const K: usize, const L: usize, const N2: usize>(
        &self,
        k: Ptr<i32>,
        args: Ptr<i32>,
    ) -> pair<Ptr<pair<i32, i32>>, bool>
    where
        Ptr<i32>: ForwardAsTuple<Args0>,
    {
        if self.root.is_null() {
            let mut leaf = self.alloc_leaf();
            let res = Self::insert_into_non_full_leaf_2::<Args0>(leaf, 0, k, args);
            self.m().root = leaf.cast();
            self.m().size = 1;
            return pair::with_u1(res, true);
        }
        rt::local!(path, [PathEntry<i32, i32, MAX_KEYS, N>; MAX_DEPTH]);
        let mut depth: usize = 0;
        let mut curr = self.root;
        while !curr.is_leaf {
            let internal = curr.cast::<InternalNode<i32, i32, MAX_KEYS, N>>();
            let idx = Self::find_child_index(internal, k);
            // DCHECK_LT(depth, MAX_DEPTH);
            *path.cast::<PathEntry<i32, i32, MAX_KEYS, N>>().add(depth).m() =
                PathEntry::<i32, i32, MAX_KEYS, N> { parent: internal, child_idx: idx as u16, _of: PhantomData };
            depth = depth.wrapping_add(1);
            curr = *internal.children.p().cast::<Ptr<TreeNodeBase<i32, i32, MAX_KEYS>>>().add(idx);
        }
        let mut leaf = curr.cast::<LeafNode_2<i32, i32, MAX_KEYS>>();
        let pos = Self::lower_bound(leaf, k);
        leaf = self.unshare_path_to_leaf(path.cast(), depth, leaf);
        if pos < leaf.num_keys as usize && *leaf.key(pos) == *k {
            return pair::with_u1(leaf.entries_mut().add(pos), false);
        }
        self.m().size = self.size.wrapping_add(1);
        if leaf.num_keys < M {
            return pair::with_u1(Self::insert_into_non_full_leaf_2::<Args0>(leaf, pos, k, args), true);
        }
        // Split full leaf into `leaf` (left) and `right`.
        let right = self.alloc_leaf();
        let left_entries = leaf.entries_mut();
        let right_entries = right.entries_mut();
        let inserted_ptr: Ptr<pair<i32, i32>> = if pos <= K {
            for i in 0..K {
                rt::new_at(right_entries.add(i), *left_entries.add(K.wrapping_add(i)));
            }
            right.m().num_keys = K as u16;
            leaf.m().num_keys = K as u16;
            Self::insert_into_non_full_leaf_2::<Args0>(leaf, pos, k, args)
        } else {
            let split = K + 1;
            let right_initial: usize = MAX_KEYS - (K + 1);
            for i in 0..right_initial {
                rt::new_at(right_entries.add(i), *left_entries.add(split.wrapping_add(i)));
            }
            leaf.m().num_keys = split as u16;
            right.m().num_keys = right_initial as u16;
            Self::insert_into_non_full_leaf_2::<Args0>(right, pos.wrapping_sub(split), k, args)
        };
        let mut up_key = *right.key(0);
        let mut up_child = right.cast::<TreeNodeBase<i32, i32, MAX_KEYS>>();
        let mut d = (depth as i32).wrapping_sub(1);
        while d >= 0 {
            {
                let parent = path.cast::<PathEntry<i32, i32, MAX_KEYS, N>>().offset(d as isize).parent;
                let idx = path.cast::<PathEntry<i32, i32, MAX_KEYS, N>>().offset(d as isize).child_idx as usize;
                let p_count = parent.num_keys as usize;
                if p_count < MAX_KEYS {
                    let p_keys = parent.keys_mut();
                    let mut i = p_count;
                    while i > idx {
                        Self::set_key(parent, i, *p_keys.add(i - 1));
                        *parent
                            .children
                            .p()
                            .cast::<Ptr<TreeNodeBase<i32, i32, MAX_KEYS>>>()
                            .add(i.wrapping_add(1))
                            .m() = *parent.children.p().cast::<Ptr<TreeNodeBase<i32, i32, MAX_KEYS>>>().add(i);
                        i -= 1;
                    }
                    Self::set_key(parent, idx, up_key);
                    *parent.children.p().cast::<Ptr<TreeNodeBase<i32, i32, MAX_KEYS>>>().add(idx + 1).m() = up_child;
                    parent.m().num_keys = (p_count + 1) as u16;
                    return pair::with_u1(inserted_ptr, true);
                }
                // Split full InternalNode `parent`.
                rt::local!(tmp_keys_buf, rt::Align4<[i8; L]>);
                let tmp_keys = launder::<i32>((*tmp_keys_buf).0.p().cast());
                rt::local!(tmp_children, [Ptr<TreeNodeBase<i32, i32, MAX_KEYS>>; N2]);
                let p_keys = parent.keys_mut();
                for i in 0..idx {
                    rt::new_at(tmp_keys.add(i), *p_keys.add(i));
                    *tmp_children.cast::<Ptr<TreeNodeBase<i32, i32, MAX_KEYS>>>().add(i).m() =
                        *parent.children.p().cast::<Ptr<TreeNodeBase<i32, i32, MAX_KEYS>>>().add(i);
                }
                *tmp_children.cast::<Ptr<TreeNodeBase<i32, i32, MAX_KEYS>>>().add(idx).m() =
                    *parent.children.p().cast::<Ptr<TreeNodeBase<i32, i32, MAX_KEYS>>>().add(idx);
                rt::new_at(tmp_keys.add(idx), up_key);
                *tmp_children.cast::<Ptr<TreeNodeBase<i32, i32, MAX_KEYS>>>().add(idx + 1).m() = up_child;
                for i in idx..MAX_KEYS {
                    rt::new_at(tmp_keys.add(i + 1), *p_keys.add(i));
                    *tmp_children.cast::<Ptr<TreeNodeBase<i32, i32, MAX_KEYS>>>().add(i.wrapping_add(2)).m() =
                        *parent.children.p().cast::<Ptr<TreeNodeBase<i32, i32, MAX_KEYS>>>().add(i + 1);
                }
                parent.m().num_keys = K as u16;
                for i in 0..K {
                    Self::set_key(parent, i, *tmp_keys.add(i));
                    *parent.children.p().cast::<Ptr<TreeNodeBase<i32, i32, MAX_KEYS>>>().add(i).m() =
                        *tmp_children.cast::<Ptr<TreeNodeBase<i32, i32, MAX_KEYS>>>().add(i);
                }
                parent.m().children[K] = tmp_children[K];
                let right_internal = self.alloc_internal();
                right_internal.m().num_keys = K as u16;
                for i in 0..K {
                    Self::set_key(right_internal, i, *tmp_keys.add((K + 1).wrapping_add(i)));
                    *right_internal.children.p().cast::<Ptr<TreeNodeBase<i32, i32, MAX_KEYS>>>().add(i).m() =
                        *tmp_children.cast::<Ptr<TreeNodeBase<i32, i32, MAX_KEYS>>>().add((K + 1).wrapping_add(i));
                }
                right_internal.m().children[K] = tmp_children[MAX_KEYS + 1];
                up_key = *tmp_keys.add(K);
                up_child = right_internal.cast();
            }
            d -= 1;
        }
        check_lt!(depth.wrapping_add(1));
        let new_root = self.alloc_internal();
        new_root.m().num_keys = 1;
        Self::set_key(new_root, 0, up_key);
        new_root.m().children[0] = self.root;
        new_root.m().children[1] = up_child;
        self.m().root = new_root.cast();
        pair::with_u1(inserted_ptr, true)
    }

    #[inline]
    pub unsafe fn mutate_values_rec(
        &self,
        curr: Ptr<TreeNodeBase<i32, i32, MAX_KEYS>>,
        path: Ptr<PathEntry<i32, i32, MAX_KEYS, N>>,
        depth: usize,
        mut path_unshared: bool,
        fn_: impl Fn(i32, Ptr<i32>) + Copy,
    ) {
        if curr.is_leaf {
            let mut leaf = curr.cast::<LeafNode_2<i32, i32, MAX_KEYS>>();
            let mut unshared = path_unshared && leaf.ref_count == 1;
            let mut i: usize = 0;
            let n = leaf.num_keys as usize;
            while i < n {
                'next: {
                    if !unshared {
                        let mut temp_val = *leaf.value(i);
                        fn_(*leaf.key(i), temp_val.p());
                        if Self::value_equals(temp_val, *leaf.value(i)) {
                            break 'next;
                        }
                        leaf = self.unshare_path_to_leaf(path, depth, leaf);
                        unshared = true;
                        *leaf.value(i).m() = temp_val;
                        break 'next;
                    }
                    fn_(*leaf.key(i), leaf.value(i));
                }
                i += 1;
            }
            return;
        }
        // DCHECK_LT(depth, MAX_DEPTH);
        let mut internal = curr.cast::<InternalNode<i32, i32, MAX_KEYS, N>>();
        let count = internal.num_keys as usize;
        let mut i: usize = 0;
        while i <= count {
            *path.add(depth).m() =
                PathEntry::<i32, i32, MAX_KEYS, N> { parent: internal, child_idx: i as u16, _of: PhantomData };
            self.mutate_values_rec(
                *internal.children.p().cast::<Ptr<TreeNodeBase<i32, i32, MAX_KEYS>>>().add(i),
                path,
                depth.wrapping_add(1),
                path_unshared && internal.ref_count == 1,
                fn_,
            );
            // Reload `internal` in case a descendant unshared the path; if so, the
            // path down to `internal` is now exclusively owned (`ref_count == 1`).
            if path.add(depth).parent != internal {
                internal = path.add(depth).parent;
                path_unshared = true;
            }
            i += 1;
        }
    }
}

#[cfg(feature = "v8")]
impl<Key: Copy, Value: Copy> KnaMap<Key, Value, 8, 9> {
    #[inline]
    pub unsafe fn assign(&self, other: Ptr<Self>) -> Ptr<Self>
    where
        Self: Release<Key, Value, 8>,
    {
        if self.p() != other {
            // DCHECK_EQ(pool->zone, other.pool->zone);
            Self::add_ref(other.root);
            <Self as Release<Key, Value, 8>>::release(self, self.root);
            self.m().root = other.root;
            self.m().pool = other.pool;
            self.m().size = other.size;
        }
        self.p()
    }

    #[inline]
    pub unsafe fn assign_move(&self, other: Ptr<Self>) -> Ptr<Self> {
        if self.p() != other {
            // DCHECK_EQ(pool->zone, other.pool->zone);
            self.release(self.root);
            self.m().root = other.root;
            self.m().pool = other.pool;
            self.m().size = other.size;
            other.m().root = Ptr::null();
            other.m().size = 0;
        }
        self.p()
    }

    #[inline]
    pub unsafe fn empty(&self) -> bool { self.size == 0 }

    #[inline]
    pub unsafe fn emplace_value<Args0: Copy, T: Copy>(
        &self,
        k: Ptr<Key>,
        args: Ptr<T>,
    ) -> pair<KnaMapIterator<Key, Value>, bool>
    where
        Self: InsertImplValueNodeWithArgs<Key, T, Value, Args0>,
    {
        let pair { first: ptr, second: inserted } =
            <Self as InsertImplValueNodeWithArgs<Key, T, Value, Args0>>::insert_impl(self, k, args);
        pair::with_u1(<KnaMapIterator<Key, Value>>::new(ptr), inserted)
    }

    #[inline]
    pub unsafe fn emplace(&self, entry: Ptr<pair<Key, Value>>) -> pair<KnaMapIterator<Key, Value>, bool>
    where
        Self: InsertImplValueNodeWithArgs<Key, Value, Value, Ptr<Value>>,
    {
        let pair { first: ptr, second: inserted } = <Self as InsertImplValueNodeWithArgs<
            Key,
            Value,
            Value,
            Ptr<Value>,
        >>::insert_impl(self, entry.first.p(), entry.second.p());
        pair::with_u1(<KnaMapIterator<Key, Value>>::new(ptr), inserted)
    }

    #[inline]
    pub unsafe fn mutate_values_2<T: Copy>(&self, fn_: Ptr<T>)
    where
        Self: MutateValuesRecRemapPropertyAndContextNodesClosure<Key, Value, T>,
    {
        if self.root.is_null() {
            return;
        }
        rt::local!(path, [PathEntry<Key, Value, 8, 9>; MAX_DEPTH]);
        <Self as MutateValuesRecRemapPropertyAndContextNodesClosure<Key, Value, T>>::mutate_values_rec(
            self,
            self.root,
            path.cast(),
            0,
            /* path_unshared= */ true,
            fn_,
        );
    }

    #[inline]
    pub unsafe fn mutate_values<T: Copy>(&self, fn_: impl Fn(T, Ptr<Value>) + Copy)
    where
        Self: MutateValuesRec<Key, Value, T>,
    {
        if self.root.is_null() {
            return;
        }
        rt::local!(path, [PathEntry<Key, Value, 8, 9>; MAX_DEPTH]);
        <Self as MutateValuesRec<Key, Value, T>>::mutate_values_rec(
            self,
            self.root,
            path.cast(),
            0,
            /* path_unshared= */ true,
            fn_,
        );
    }

    #[inline]
    pub unsafe fn erase_if<Pred: Copy>(&self, pred: Ptr<Pred>) -> usize
    where
        SmallVector<Ptr<TreeNodeBase<Key, Value>>, 64>: rt::Destroy,
        SmallVector<Ptr<LeafNode<Key, Value>>, 64>: rt::Destroy,
        KnaMapEraseIfClosure<Key, Value, 8, Pred>: Call<Key, Value> + Call<Key, Value>,
        pair<Key, Value>: AssignMove,
    {
        if self.root.is_null() {
            return 0;
        }
        let process_leaf = KnaMapEraseIfClosure::<Key, Value, 8, Pred> { pred, _of: PhantomData };
        if self.root.is_leaf {
            let mut leaf = self.root.cast::<LeafNode<Key, Value>>();
            let old_count = leaf.num_keys as usize;
            let write_idx = <KnaMapEraseIfClosure<Key, Value, 8, Pred> as Call<Key, Value>>::call(
                &process_leaf,
                leaf.p(),
                leaf.ref_count == 1,
                move |l: Ptr<Ptr<LeafNode<Key, Value>>>| {
                    *l.m() = self.unshare_leaf(*l);
                    self.m().root = (*l).cast();
                },
            );
            let erased = old_count.wrapping_sub(write_idx);
            if erased == 0 {
                return 0;
            }
            if write_idx == 0 {
                self.release(self.root);
                self.m().root = Ptr::null();
                self.m().size = 0;
                return erased;
            }
            leaf.m().num_keys = write_idx as u16;
            self.m().size = self.size.wrapping_sub(erased as u32);
            return erased;
        }
        rt::object!(
            SmallVector<Ptr<LeafNode<Key, Value>>, 64>,
            old_leaves = <SmallVector<Ptr<LeafNode<Key, Value>>, 64>>::construct()
        );
        Self::collect_leaves(self.root, old_leaves);
        rt::object!(
            SmallVector<Ptr<LeafNode<Key, Value>>, 64>,
            out_leaves = <SmallVector<Ptr<LeafNode<Key, Value>>, 64>>::construct()
        );
        let mut tree_detached = false;
        let mut leaf_idx: usize = 0;
        // Transfers ownership of all leaves from the internal tree to `old_leaves`
        // on the first mutation/erasure: increments each leaf's ref_count before
        // releasing `root` (which drops the internal nodes' references), so leaves
        // exclusively owned by `*this` end up with `ref_count == 1`.
        let ensure_detached = {
            let tree_detached = tree_detached.p();
            let leaf_idx = leaf_idx.p();
            move || {
                if *tree_detached {
                    return;
                }
                *tree_detached.m() = true;
                for l in rt::values(old_leaves.begin_mut(), old_leaves.end_mut()) {
                    Self::add_ref(l.cast());
                }
                self.release(self.root);
                self.m().root = Ptr::null();
                out_leaves.reserve(old_leaves.size());
                let mut j: usize = 0;
                while j < *leaf_idx {
                    out_leaves.push_back(*old_leaves.index_mut(j));
                    j += 1;
                }
            }
        };
        let old_total_size = self.size as usize;
        let mut new_total_size: usize = 0;
        while leaf_idx < old_leaves.size() {
            'next: {
                let mut leaf = *old_leaves.index_mut(leaf_idx);
                let old_count = leaf.num_keys as usize;
                let write_idx = <KnaMapEraseIfClosure<Key, Value, 8, Pred> as Call<Key, Value>>::call(
                    &process_leaf,
                    leaf.p(),
                    tree_detached && leaf.ref_count == 1,
                    move |l: Ptr<Ptr<LeafNode<Key, Value>>>| {
                        ensure_detached();
                        if (*l).ref_count > 1 {
                            *l.m() = self.unshare_leaf(*l);
                        }
                    },
                );
                if write_idx == 0 {
                    ensure_detached();
                    self.release(leaf.cast());
                    break 'next;
                }
                if write_idx < old_count {
                    leaf.m().num_keys = write_idx as u16;
                }
                new_total_size = new_total_size.wrapping_add(write_idx);
                if tree_detached {
                    self.append_or_coalesce_leaf(out_leaves, leaf);
                }
            }
            leaf_idx = leaf_idx.wrapping_add(1);
        }
        if !tree_detached {
            return 0;
        }
        self.build_tree_from_leaves::<{ MAX_CHILDREN }, { MIN_KEYS }>(out_leaves, new_total_size);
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
    pub unsafe fn release(&self, node: Ptr<TreeNodeBase<Key, Value>>) {
        if node.is_null() {
            return;
        }
        // DCHECK_GT(node->ref_count, 0u);
        node.m().ref_count = node.ref_count.wrapping_sub(1);
        if node.ref_count > 0 {
            return;
        }
        if node.is_leaf {
            let leaf = node.cast::<LeafNode<Key, Value>>();
            *leaf.next_free().m() = self.pool.free_leaves;
            self.pool.m().free_leaves = leaf;
        } else {
            let internal = node.cast::<InternalNode<Key, Value, 8, 9>>();
            let mut i: usize = 0;
            let n = internal.num_keys as usize;
            while i <= n {
                self.release(*internal.children.p().cast::<Ptr<TreeNodeBase<Key, Value>>>().add(i));
                i += 1;
            }
            *internal.next_free().m() = self.pool.free_internals;
            self.pool.m().free_internals = internal;
        }
    }

    #[inline]
    pub unsafe fn unshare_leaf(&self, old_leaf: Ptr<LeafNode<Key, Value>>) -> Ptr<LeafNode<Key, Value>> {
        // DCHECK_GT(old_leaf->ref_count, 1u);
        let new_leaf = self.alloc_leaf();
        let count = old_leaf.num_keys as usize;
        new_leaf.m().num_keys = count as u16;
        let src = old_leaf.entries_mut();
        let dst = new_leaf.entries_mut();
        for i in 0..count {
            rt::new_at(dst.add(i), *src.add(i));
        }
        old_leaf.m().ref_count = old_leaf.ref_count.wrapping_sub(1);
        new_leaf
    }

    #[inline]
    pub unsafe fn insert_into_non_full_leaf<Args0: Copy, T: Copy>(
        leaf: Ptr<LeafNode<Key, Value>>,
        pos: usize,
        k: Ptr<Key>,
        args: Ptr<T>,
    ) -> Ptr<pair<Key, Value>>
    where
        pair<Key, Value>: AssignMove + NewWithPiecewiseConstructT<Key, T, Ptr<Key>, Ptr<T>>,
        Ptr<T>: ForwardAsTuple<Args0>,
    {
        // DCHECK_LT(leaf->num_keys, MAX_KEYS);
        let entries = leaf.entries_mut();
        let count = leaf.num_keys as usize;
        if pos < count {
            rt::new_at(entries.add(count), *entries.add(count - 1));
            let mut i = count - 1;
            while i > pos {
                <pair<Key, Value> as AssignMove>::assign_move(&entries.add(i), entries.add(i - 1));
                i -= 1;
            }
        }
        let res = rt::new_at(
            entries.add(pos),
            pair::<Key, Value>::with_pc_piecewise_construct_t::<T>(
                PIECEWISE_CONSTRUCT,
                forward_as_tuple_with_arg(k),
                <Ptr<T> as ForwardAsTuple<Args0>>::forward_as_tuple(args),
            ),
        );
        leaf.m().num_keys = (count + 1) as u16;
        res
    }

    #[inline]
    pub unsafe fn insert_into_non_full_leaf_leaf_node(
        leaf: Ptr<LeafNode<Key, Value>>,
        pos: usize,
        k: Ptr<Key>,
    ) -> Ptr<pair<Key, Value>>
    where
        pair<Key, Value>: AssignMove + New<Key, Ptr<Key>>,
    {
        // DCHECK_LT(leaf->num_keys, MAX_KEYS);
        let entries = leaf.entries_mut();
        let count = leaf.num_keys as usize;
        if pos < count {
            rt::new_at(entries.add(count), *entries.add(count - 1));
            let mut i = count - 1;
            while i > pos {
                <pair<Key, Value> as AssignMove>::assign_move(&entries.add(i), entries.add(i - 1));
                i -= 1;
            }
        }
        let res = rt::new_at(
            entries.add(pos),
            <pair<Key, Value> as New<Key, Ptr<Key>>>::new(
                PIECEWISE_CONSTRUCT,
                forward_as_tuple_with_arg(k),
                forward_as_tuple_2(),
            ),
        );
        leaf.m().num_keys = (count + 1) as u16;
        res
    }

    #[inline]
    pub unsafe fn append_or_coalesce_leaf(
        &self,
        out_leaves: Ptr<SmallVector<Ptr<LeafNode<Key, Value>>, 64>>,
        mut leaf: Ptr<LeafNode<Key, Value>>,
    ) where
        pair<Key, Value>: AssignMove,
    {
        if out_leaves.empty() {
            out_leaves.push_back(leaf);
            return;
        }
        let mut prev = *out_leaves.back_mut();
        if prev.num_keys as usize >= MIN_KEYS && leaf.num_keys as usize >= MIN_KEYS {
            out_leaves.push_back(leaf);
            return;
        }
        if prev.ref_count > 1 {
            prev = self.unshare_leaf(prev);
            *out_leaves.back_mut().m() = prev;
        }
        let prev_count = prev.num_keys as usize;
        let leaf_count = leaf.num_keys as usize;
        let total = prev_count + leaf_count;
        let prev_entries = prev.entries_mut();
        if total <= 8 {
            if leaf.ref_count == 1 {
                let leaf_entries = leaf.entries_mut();
                for i in 0..leaf_count {
                    rt::new_at(prev_entries.add(prev_count + i), *leaf_entries.add(i));
                }
            } else {
                let leaf_entries = leaf.entries_mut();
                for i in 0..leaf_count {
                    rt::new_at(prev_entries.add(prev_count + i), *leaf_entries.add(i));
                }
            }
            prev.m().num_keys = total as u16;
            self.release(leaf.cast());
            return;
        }
        if leaf.ref_count > 1 {
            leaf = self.unshare_leaf(leaf);
        }
        let leaf_entries = leaf.entries_mut();
        let target_prev = total / 2;
        if prev_count < target_prev {
            let move_count = target_prev.wrapping_sub(prev_count);
            for i in 0..move_count {
                rt::new_at(prev_entries.add(prev_count.wrapping_add(i)), *leaf_entries.add(i));
            }
            for i in 0..leaf_count.wrapping_sub(move_count) {
                <pair<Key, Value> as AssignMove>::assign_move(
                    &leaf_entries.add(i),
                    leaf_entries.add(move_count.wrapping_add(i)),
                );
            }
            prev.m().num_keys = target_prev as u16;
            leaf.m().num_keys = leaf_count.wrapping_sub(move_count) as u16;
        } else if prev_count > target_prev {
            let move_count = prev_count.wrapping_sub(target_prev);
            let mut i = leaf_count.wrapping_add(move_count);
            while i > move_count {
                let dst_idx = i - 1;
                let src_idx = dst_idx.wrapping_sub(move_count);
                if dst_idx >= leaf_count {
                    rt::new_at(leaf_entries.add(dst_idx), *leaf_entries.add(src_idx));
                } else {
                    <pair<Key, Value> as AssignMove>::assign_move(
                        &leaf_entries.add(dst_idx),
                        leaf_entries.add(src_idx),
                    );
                }
                i -= 1;
            }
            for i in 0..move_count {
                if i >= leaf_count {
                    rt::new_at(leaf_entries.add(i), *prev_entries.add(target_prev.wrapping_add(i)));
                } else {
                    <pair<Key, Value> as AssignMove>::assign_move(
                        &leaf_entries.add(i),
                        prev_entries.add(target_prev + i),
                    );
                }
            }
            prev.m().num_keys = target_prev as u16;
            leaf.m().num_keys = leaf_count.wrapping_add(move_count) as u16;
        }
        out_leaves.push_back(leaf);
    }
}

#[cfg(feature = "v8")]
impl<Key: Copy> KnaMap<Key, Ptr<ValueNode>, 8, 9> {
    #[inline]
    pub unsafe fn index(&self, k: Ptr<Key>) -> Ptr<Ptr<ValueNode>>
    where
        Self: InsertImplValueNode<Key, Ptr<ValueNode>>,
    {
        <Self as InsertImplValueNode<Key, Ptr<ValueNode>>>::insert_impl(self, k).first.second.p()
    }

    #[inline]
    pub unsafe fn remap_keys<T: Copy>(&self, remap_key: impl Fn(T) -> Key + Copy)
    where
        Self: RemapKeys<T, Key>,
    {
        <Self as RemapKeys<T, Key>>::remap_keys(self, remap_key, |dst: Ptr<Ptr<ValueNode>>, src: Ptr<ValueNode>| {
            *dst.m() = src;
        });
    }

    #[inline]
    pub unsafe fn value_equals(a: Ptr<ValueNode>, b: Ptr<ValueNode>) -> bool { a == b }

    #[inline]
    pub unsafe fn mutate_values_rec(
        &self,
        curr: Ptr<TreeNodeBase<Key, Ptr<ValueNode>>>,
        path: Ptr<PathEntry<Key, Ptr<ValueNode>, 8, 9>>,
        depth: usize,
        mut path_unshared: bool,
        fn_: Ptr<RemapPropertyAndContextNodesClosure>,
    ) {
        if curr.is_leaf {
            let mut leaf = curr.cast::<LeafNode<Key, Ptr<ValueNode>>>();
            let mut unshared = path_unshared && leaf.ref_count == 1;
            let mut i: usize = 0;
            let n = leaf.num_keys as usize;
            while i < n {
                'next: {
                    if !unshared {
                        let mut temp_val = *leaf.value(i);
                        fn_.call(leaf.key(i), temp_val.p());
                        if Self::value_equals(temp_val, *leaf.value(i)) {
                            break 'next;
                        }
                        leaf = self.unshare_path_to_leaf(path, depth, leaf);
                        unshared = true;
                        *leaf.value(i).m() = temp_val;
                        break 'next;
                    }
                    fn_.call(leaf.key(i), leaf.value(i));
                }
                i += 1;
            }
            return;
        }
        // DCHECK_LT(depth, MAX_DEPTH);
        let mut internal = curr.cast::<InternalNode<Key, Ptr<ValueNode>, 8, 9>>();
        let count = internal.num_keys as usize;
        let mut i: usize = 0;
        while i <= count {
            *path.add(depth).m() =
                PathEntry::<Key, Ptr<ValueNode>, 8, 9> { parent: internal, child_idx: i as u16, _of: PhantomData };
            self.mutate_values_rec(
                *internal.children.p().cast::<Ptr<TreeNodeBase<Key, Ptr<ValueNode>>>>().add(i),
                path,
                depth.wrapping_add(1),
                path_unshared && internal.ref_count == 1,
                fn_,
            );
            // Reload `internal` in case a descendant unshared the path; if so, the
            // path down to `internal` is now exclusively owned (`ref_count == 1`).
            if path.add(depth).parent != internal {
                internal = path.add(depth).parent;
                path_unshared = true;
            }
            i += 1;
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EraseClosure<Key, Value, const MAX_KEYS: usize = 8> {
    pub k: Ptr<Key>,
    pub _of: PhantomData<Value>,
}

impl<const MAX_KEYS: usize> EraseClosure<i32, i32, MAX_KEYS> {
    #[inline]
    pub unsafe fn call(&self, key: i32, p2: Ptr<i32>) -> bool { key == *self.k }
}

#[cfg(feature = "v8")]
impl KnaMapValueNodePair {
    #[inline]
    pub unsafe fn remap_keys_with_combine(
        &self,
        remap_key: impl Fn(pair<Ptr<ValueNode>, Ptr<ValueNode>>) -> pair<Ptr<ValueNode>, Ptr<ValueNode>> + Copy,
        combine: impl Fn(Ptr<Ptr<ValueNode>>, Ptr<ValueNode>) + Copy,
    ) {
        if self.root.is_null() {
            return;
        }
        let mut any_changed = false;
        let begin = self.begin();
        let end = self.end();
        while begin.ne(end.p()) {
            let parts = begin.deref();
            let k = parts.first.p();
            if !eq(remap_key(*k), *k) {
                any_changed = true;
                break;
            }
            begin.inc();
        }
        if !any_changed {
            return;
        }
        rt::scoped!(Self, remapped = Self::new(self.pool));
        let begin_2 = self.begin();
        let end_2 = self.end();
        while begin_2.ne(end_2.p()) {
            let parts = begin_2.deref();
            let k = parts.first.p();
            let v = parts.second.p();
            let PairKnaMapIterator_2 { first: it, second: inserted } =
                remapped.try_emplace::<_, Ptr<ValueNode>>(Ptr::to(&mut remap_key(*k)), v);
            if !inserted {
                combine(it.second.p(), *v);
            }
            begin_2.inc();
        }
        self.assign_move(remapped.p());
    }

    #[inline]
    pub unsafe fn insert_impl<T: Copy>(
        &self,
        k: Ptr<pair<Ptr<ValueNode>, Ptr<ValueNode>>>,
        args: Ptr<Ptr<T>>,
    ) -> PairValueNodePairPair
    where
        pair<pair<Ptr<ValueNode>, Ptr<ValueNode>>, Ptr<ValueNode>>: NewWithPiecewiseConstructT<
                pair<Ptr<ValueNode>, Ptr<ValueNode>>,
                Ptr<T>,
                Ptr<pair<Ptr<ValueNode>, Ptr<ValueNode>>>,
                Ptr<Ptr<T>>,
            >,
    {
        if self.root.is_null() {
            let mut leaf = self.alloc_leaf();
            let res = Self::insert_into_non_full_leaf::<Ptr<Ptr<T>>, Ptr<T>>(leaf, 0, k, args);
            self.m().root = leaf.cast();
            self.m().size = 1;
            return PairValueNodePairPair::with_u1(res, true);
        }
        rt::local!(path, [PathEntryValueNodePair; MAX_DEPTH]);
        let mut depth: usize = 0;
        let mut curr = self.root;
        while !curr.is_leaf {
            let internal = curr.cast::<InternalNodeValueNodePair>();
            let idx = KnaMapValueNodePair::find_child_index(internal, k);
            // DCHECK_LT(depth, MAX_DEPTH);
            *path.cast::<PathEntryValueNodePair>().add(depth).m() =
                PathEntryValueNodePair { parent: internal, child_idx: idx as u16, _of: PhantomData };
            depth = depth.wrapping_add(1);
            curr = *internal
                .children
                .p()
                .cast::<Ptr<TreeNodeBase<pair<Ptr<ValueNode>, Ptr<ValueNode>>, Ptr<ValueNode>>>>()
                .add(idx);
        }
        let mut leaf = curr.cast::<LeafNode<pair<Ptr<ValueNode>, Ptr<ValueNode>>, Ptr<ValueNode>>>();
        let pos = KnaMapValueNodePair::lower_bound(leaf, k);
        leaf = self.unshare_path_to_leaf(path.cast(), depth, leaf);
        if pos < leaf.num_keys as usize && eq(*leaf.key(pos), *k) {
            return PairValueNodePairPair::with_u1(leaf.entries_mut().add(pos), false);
        }
        self.m().size = self.size.wrapping_add(1);
        if leaf.num_keys < 8 {
            return PairValueNodePairPair::with_u1(
                Self::insert_into_non_full_leaf::<Ptr<Ptr<T>>, Ptr<T>>(leaf, pos, k, args),
                true,
            );
        }
        // Split full leaf into `leaf` (left) and `right`.
        let right = self.alloc_leaf();
        let left_entries = leaf.entries_mut();
        let right_entries = right.entries_mut();
        let inserted_ptr: Ptr<pair<pair<Ptr<ValueNode>, Ptr<ValueNode>>, Ptr<ValueNode>>> = if pos <= MIN_KEYS {
            for i in 0..MIN_KEYS {
                rt::new_at(right_entries.add(i), *left_entries.add(MIN_KEYS.wrapping_add(i)));
            }
            right.m().num_keys = MIN_KEYS as u16;
            leaf.m().num_keys = MIN_KEYS as u16;
            Self::insert_into_non_full_leaf::<Ptr<Ptr<T>>, Ptr<T>>(leaf, pos, k, args)
        } else {
            let split = MIN_KEYS + 1;
            let right_initial: usize = 8 - (MIN_KEYS + 1);
            for i in 0..right_initial {
                rt::new_at(right_entries.add(i), *left_entries.add(split.wrapping_add(i)));
            }
            leaf.m().num_keys = split as u16;
            right.m().num_keys = right_initial as u16;
            Self::insert_into_non_full_leaf::<Ptr<Ptr<T>>, Ptr<T>>(right, pos.wrapping_sub(split), k, args)
        };
        let up_key = *right.key(0);
        let mut up_child = right.cast::<TreeNodeBase<pair<Ptr<ValueNode>, Ptr<ValueNode>>, Ptr<ValueNode>>>();
        let mut d = (depth as i32).wrapping_sub(1);
        while d >= 0 {
            {
                let parent = path.cast::<PathEntryValueNodePair>().offset(d as isize).parent;
                let idx = path.cast::<PathEntryValueNodePair>().offset(d as isize).child_idx as usize;
                let p_count = parent.num_keys as usize;
                if p_count < 8 {
                    let p_keys = parent.keys_mut();
                    let mut i = p_count;
                    while i > idx {
                        Self::set_key(parent, i, *p_keys.add(i - 1));
                        *parent
                            .children
                            .p()
                            .cast::<Ptr<TreeNodeBase<pair<Ptr<ValueNode>, Ptr<ValueNode>>, Ptr<ValueNode>>>>()
                            .add(i.wrapping_add(1))
                            .m() = *parent
                            .children
                            .p()
                            .cast::<Ptr<TreeNodeBase<pair<Ptr<ValueNode>, Ptr<ValueNode>>, Ptr<ValueNode>>>>()
                            .add(i);
                        i -= 1;
                    }
                    Self::set_key(parent, idx, up_key);
                    *parent
                        .children
                        .p()
                        .cast::<Ptr<TreeNodeBase<pair<Ptr<ValueNode>, Ptr<ValueNode>>, Ptr<ValueNode>>>>()
                        .add(idx + 1)
                        .m() = up_child;
                    parent.m().num_keys = (p_count + 1) as u16;
                    return PairValueNodePairPair::with_u1(inserted_ptr, true);
                }
                // Split full InternalNode `parent`.
                rt::local!(tmp_keys_buf, rt::Align8<[i8; 144]>);
                let tmp_keys = launder::<pair<Ptr<ValueNode>, Ptr<ValueNode>>>((*tmp_keys_buf).0.p().cast());
                rt::local!(tmp_children, [Ptr<TreeNodeBase<pair<Ptr<ValueNode>, Ptr<ValueNode>>, Ptr<ValueNode>>>; 10]);
                let p_keys = parent.keys_mut();
                for i in 0..idx {
                    rt::new_at(tmp_keys.add(i), *p_keys.add(i));
                    *tmp_children
                        .cast::<Ptr<TreeNodeBase<pair<Ptr<ValueNode>, Ptr<ValueNode>>, Ptr<ValueNode>>>>()
                        .add(i)
                        .m() = *parent
                        .children
                        .p()
                        .cast::<Ptr<TreeNodeBase<pair<Ptr<ValueNode>, Ptr<ValueNode>>, Ptr<ValueNode>>>>()
                        .add(i);
                }
                *tmp_children
                    .cast::<Ptr<TreeNodeBase<pair<Ptr<ValueNode>, Ptr<ValueNode>>, Ptr<ValueNode>>>>()
                    .add(idx)
                    .m() = *parent
                    .children
                    .p()
                    .cast::<Ptr<TreeNodeBase<pair<Ptr<ValueNode>, Ptr<ValueNode>>, Ptr<ValueNode>>>>()
                    .add(idx);
                rt::new_at(tmp_keys.add(idx), up_key);
                *tmp_children
                    .cast::<Ptr<TreeNodeBase<pair<Ptr<ValueNode>, Ptr<ValueNode>>, Ptr<ValueNode>>>>()
                    .add(idx + 1)
                    .m() = up_child;
                for i in idx..8 {
                    rt::new_at(tmp_keys.add(i + 1), *p_keys.add(i));
                    *tmp_children
                        .cast::<Ptr<TreeNodeBase<pair<Ptr<ValueNode>, Ptr<ValueNode>>, Ptr<ValueNode>>>>()
                        .add(i.wrapping_add(2))
                        .m() = *parent
                        .children
                        .p()
                        .cast::<Ptr<TreeNodeBase<pair<Ptr<ValueNode>, Ptr<ValueNode>>, Ptr<ValueNode>>>>()
                        .add(i + 1);
                }
                parent.m().num_keys = MIN_KEYS as u16;
                for i in 0..MIN_KEYS {
                    Self::set_key(parent, i, *tmp_keys.add(i));
                    *parent
                        .children
                        .p()
                        .cast::<Ptr<TreeNodeBase<pair<Ptr<ValueNode>, Ptr<ValueNode>>, Ptr<ValueNode>>>>()
                        .add(i)
                        .m() = *tmp_children
                        .cast::<Ptr<TreeNodeBase<pair<Ptr<ValueNode>, Ptr<ValueNode>>, Ptr<ValueNode>>>>()
                        .add(i);
                }
                parent.m().children[MIN_KEYS] = tmp_children[MIN_KEYS];
                let right_internal = self.alloc_internal();
                right_internal.m().num_keys = MIN_KEYS as u16;
                for i in 0..MIN_KEYS {
                    Self::set_key(right_internal, i, *tmp_keys.add((MIN_KEYS + 1).wrapping_add(i)));
                    *right_internal
                        .children
                        .p()
                        .cast::<Ptr<TreeNodeBase<pair<Ptr<ValueNode>, Ptr<ValueNode>>, Ptr<ValueNode>>>>()
                        .add(i)
                        .m() = *tmp_children
                        .cast::<Ptr<TreeNodeBase<pair<Ptr<ValueNode>, Ptr<ValueNode>>, Ptr<ValueNode>>>>()
                        .add((MIN_KEYS + 1).wrapping_add(i));
                }
                right_internal.m().children[MIN_KEYS] = tmp_children[8 + 1];
                up_key.assign(tmp_keys.add(MIN_KEYS));
                up_child = right_internal.cast();
            }
            d -= 1;
        }
        check_lt!(depth.wrapping_add(1));
        let new_root = self.alloc_internal();
        new_root.m().num_keys = 1;
        Self::set_key(new_root, 0, up_key);
        new_root.m().children[0] = self.root;
        new_root.m().children[1] = up_child;
        self.m().root = new_root.cast();
        PairValueNodePairPair::with_u1(inserted_ptr, true)
    }
}

#[cfg(feature = "v8")]
impl KnaMapValueNodeTuple {
    #[inline]
    pub unsafe fn remap_keys_with_combine(
        &self,
        remap_key: impl Fn(Ptr<tuple_3<Ptr<ValueNode>>>) -> tuple_3<Ptr<ValueNode>> + Copy,
        combine: impl Fn(Ptr<Ptr<ValueNode>>, Ptr<ValueNode>) + Copy,
    ) {
        if self.root.is_null() {
            return;
        }
        let mut any_changed = false;
        let begin = self.begin();
        let end = self.end();
        while begin.ne(end.p()) {
            let parts = begin.deref();
            let k = parts.first.p();
            if !eq_value_node(Ptr::to(&mut remap_key(k)), k) {
                any_changed = true;
                break;
            }
            begin.inc();
        }
        if !any_changed {
            return;
        }
        rt::scoped!(Self, remapped = Self::new(self.pool));
        let begin_2 = self.begin();
        let end_2 = self.end();
        while begin_2.ne(end_2.p()) {
            let parts = begin_2.deref();
            let k = parts.first.p();
            let v = parts.second.p();
            let PairKnaMapIterator_3 { first: it, second: inserted } =
                remapped.try_emplace::<_, Ptr<ValueNode>>(Ptr::to(&mut remap_key(k)), v);
            if !inserted {
                combine(it.second.p(), *v);
            }
            begin_2.inc();
        }
        self.assign_move(remapped.p());
    }

    #[inline]
    pub unsafe fn destructively_merge_with<MergeFunc: Copy>(
        &self,
        rhs: Ptr<Self>,
        merge: Ptr<MergeFunc>,
        keep_lhs_only: Ptr<NeverKeepLhsOnly>,
    ) where
        KnaMapDestructivelyMergeWithClosure<tuple_3<Ptr<ValueNode>>, Ptr<ValueNode>, 8, MergeFunc, NeverKeepLhsOnly>:
            CallWithValueValueNode,
    {
        // DCHECK_NE(this, &rhs);
        // DCHECK_EQ(pool->zone, rhs.pool->zone);
        if self.root.is_null() {
            return;
        }
        if rhs.root.is_null() {
            self.clear();
            return;
        }
        if self.is_shared_with(rhs) && Self::can_skip_shared_range::<true, _, _>(self.begin(), self.end(), merge) {
            return;
        }
        let mut rhs_it = rhs.begin();
        let mut rhs_end = rhs.end();
        let mut eval_entry = KnaMapDestructivelyMergeWithClosure::<
            tuple_3<Ptr<ValueNode>>,
            Ptr<ValueNode>,
            8,
            MergeFunc,
            NeverKeepLhsOnly,
            MergeFunc,
        > {
            merge,
            _of: PhantomData,
        };
        let process_leaf = KnaMapDestructivelyMergeWithClosure_2::<
            tuple_3<Ptr<ValueNode>>,
            Ptr<ValueNode>,
            8,
            MergeFunc,
            NeverKeepLhsOnly,
            LeafNode<tuple_3<Ptr<ValueNode>>, Ptr<ValueNode>>,
            MergeFunc,
            NeverKeepLhsOnly,
            9,
        > {
            rhs_it: rhs_it.p(),
            rhs_end: rhs_end.p(),
            eval_entry: eval_entry.p(),
            keep_lhs_only,
            _of: PhantomData,
        };
        if self.root.is_leaf {
            let mut leaf = self.root.cast::<LeafNode<tuple_3<Ptr<ValueNode>>, Ptr<ValueNode>>>();
            let old_count = leaf.num_keys as usize;
            let write_idx = process_leaf.call(
                leaf.p(),
                leaf.ref_count == 1,
                move |l: Ptr<Ptr<LeafNode<tuple_3<Ptr<ValueNode>>, Ptr<ValueNode>>>>| {
                    *l.m() = self.unshare_leaf(*l);
                    self.m().root = (*l).cast();
                },
            );
            if write_idx == old_count {
                return;
            }
            if write_idx == 0 {
                self.release(self.root);
                self.m().root = Ptr::null();
                self.m().size = 0;
                return;
            }
            leaf.m().num_keys = write_idx as u16;
            self.m().size = write_idx as u32;
            return;
        }
        rt::object!(old_leaves = SmallVectorLeafNode_4::construct());
        Self::collect_leaves(self.root, old_leaves);
        rt::object!(out_leaves = SmallVectorLeafNode_4::construct());
        let mut tree_detached = false;
        let mut leaf_idx: usize = 0;
        let ensure_detached = {
            let tree_detached = tree_detached.p();
            let leaf_idx = leaf_idx.p();
            move || {
                if *tree_detached {
                    return;
                }
                *tree_detached.m() = true;
                for l in rt::values(old_leaves.begin_mut(), old_leaves.end_mut()) {
                    Self::add_ref(l.cast());
                }
                self.release(self.root);
                self.m().root = Ptr::null();
                out_leaves.reserve(old_leaves.size());
                let mut j: usize = 0;
                while j < *leaf_idx {
                    out_leaves.push_back(*old_leaves.index_mut(j));
                    j += 1;
                }
            }
        };
        let mut new_total_size: usize = 0;
        while leaf_idx < old_leaves.size() {
            'next: {
                let mut leaf = *old_leaves.index_mut(leaf_idx);
                let old_count = leaf.num_keys as usize;
                let first_k = leaf.key(0);
                while rhs_it.ne(rhs_end.p())
                    && lt_strong_ordering_2(
                        cmp_value_node(rhs_it.first.p(), first_k),
                        CmpUnspecifiedParam { _empty: 0 },
                    )
                {
                    rhs_it.inc();
                }
                if rhs_it.ne(rhs_end.p())
                    && rhs_it.current_leaf() == leaf
                    && Self::can_skip_shared_range::<true, _, _>(
                        leaf.entries_mut(),
                        leaf.entries_mut().add(old_count),
                        merge,
                    )
                {
                    // DCHECK_EQ(rhs_it.current_index(), 0);
                    rhs_it.skip_current_leaf();
                    new_total_size = new_total_size.wrapping_add(old_count);
                    if tree_detached {
                        self.append_or_coalesce_leaf(out_leaves, leaf);
                    }
                    break 'next;
                }
                let write_idx = process_leaf.call(
                    leaf.p(),
                    tree_detached && leaf.ref_count == 1,
                    move |l: Ptr<Ptr<LeafNode<tuple_3<Ptr<ValueNode>>, Ptr<ValueNode>>>>| {
                        ensure_detached();
                        if (*l).ref_count > 1 {
                            *l.m() = self.unshare_leaf(*l);
                        }
                    },
                );
                if write_idx == 0 {
                    ensure_detached();
                    self.release(leaf.cast());
                    break 'next;
                }
                if write_idx < old_count {
                    leaf.m().num_keys = write_idx as u16;
                }
                new_total_size = new_total_size.wrapping_add(write_idx);
                if tree_detached {
                    self.append_or_coalesce_leaf(out_leaves, leaf);
                }
            }
            leaf_idx = leaf_idx.wrapping_add(1);
        }
        if !tree_detached {
            return;
        }
        self.build_tree_from_leaves::<{ MAX_CHILDREN }, { MIN_KEYS }>(out_leaves, new_total_size);
    }
}

#[cfg(feature = "v8")]
impl KnaMap<Ptr<ValueNode>, Ptr<ValueNode>, 8, 9> {
    #[inline]
    pub unsafe fn remap_keys_ref<T: Copy>(&self, remap_key: Ptr<T>)
    where
        Self: RemapKeysUnwrapIdentitiesAndPhisInKeysClosure<T, Ptr<T>>,
    {
        <Self as RemapKeysUnwrapIdentitiesAndPhisInKeysClosure<T, Ptr<T>>>::remap_keys(
            self,
            remap_key,
            |dst: Ptr<Ptr<ValueNode>>, src: Ptr<ValueNode>| {
                *dst.m() = src;
            },
        );
    }
}

#[cfg(feature = "v8")]
impl KnaMapPropertyKey {
    #[inline]
    pub unsafe fn erase_if_2<Pred: Copy>(&self, pred: Ptr<Pred>) -> usize
    where
        KnaMapEraseIfClosure<PropertyKey, KnaMap<Ptr<ValueNode>, Ptr<ValueNode>, 8, 9>, 8, Pred>: Call_3 + Call_3,
    {
        if self.root.is_null() {
            return 0;
        }
        let process_leaf = KnaMapEraseIfClosure::<PropertyKey, KnaMap<Ptr<ValueNode>, Ptr<ValueNode>, 8, 9>, 8, Pred> {
            pred,
            _of: PhantomData,
        };
        if self.root.is_leaf {
            let mut leaf = self.root.cast::<LeafNodePropertyKey>();
            let old_count = leaf.num_keys as usize;
            let write_idx = <KnaMapEraseIfClosure<PropertyKey, KnaMap<Ptr<ValueNode>, Ptr<ValueNode>, 8, 9>, 8, Pred> as Call_3>::call(&process_leaf, leaf.p(), leaf.ref_count == 1, move |l: Ptr<Ptr<LeafNodePropertyKey>>| {
                *l.m() = self.unshare_leaf_2(*l);
                self.m().root = (*l).cast();
            });
            let erased = old_count.wrapping_sub(write_idx);
            if erased == 0 {
                return 0;
            }
            if write_idx == 0 {
                self.release_2(self.root);
                self.m().root = Ptr::null();
                self.m().size = 0;
                return erased;
            }
            for i in write_idx..old_count {
                leaf.entries_mut().add(i).destroy();
            }
            leaf.m().num_keys = write_idx as u16;
            self.m().size = self.size.wrapping_sub(erased as u32);
            return erased;
        }
        rt::object!(
            SmallVector<Ptr<LeafNodePropertyKey>, 64>,
            old_leaves = <SmallVector<Ptr<LeafNodePropertyKey>, 64>>::construct()
        );
        Self::collect_leaves(self.root, old_leaves);
        rt::object!(
            SmallVector<Ptr<LeafNodePropertyKey>, 64>,
            out_leaves = <SmallVector<Ptr<LeafNodePropertyKey>, 64>>::construct()
        );
        let mut tree_detached = false;
        let mut leaf_idx: usize = 0;
        // Transfers ownership of all leaves from the internal tree to `old_leaves`
        // on the first mutation/erasure: increments each leaf's ref_count before
        // releasing `root` (which drops the internal nodes' references), so leaves
        // exclusively owned by `*this` end up with `ref_count == 1`.
        let ensure_detached = {
            let tree_detached = tree_detached.p();
            let leaf_idx = leaf_idx.p();
            move || {
                if *tree_detached {
                    return;
                }
                *tree_detached.m() = true;
                for l in rt::values(old_leaves.begin_mut(), old_leaves.end_mut()) {
                    Self::add_ref(l.cast());
                }
                self.release_2(self.root);
                self.m().root = Ptr::null();
                out_leaves.reserve(old_leaves.size());
                let mut j: usize = 0;
                while j < *leaf_idx {
                    out_leaves.push_back(*old_leaves.index_mut(j));
                    j += 1;
                }
            }
        };
        let old_total_size = self.size as usize;
        let mut new_total_size: usize = 0;
        while leaf_idx < old_leaves.size() {
            'next: {
                let mut leaf = *old_leaves.index_mut(leaf_idx);
                let old_count = leaf.num_keys as usize;
                let write_idx = <KnaMapEraseIfClosure<
                    PropertyKey,
                    KnaMap<Ptr<ValueNode>, Ptr<ValueNode>, 8, 9>,
                    8,
                    Pred,
                > as Call_3>::call(
                    &process_leaf,
                    leaf.p(),
                    tree_detached && leaf.ref_count == 1,
                    move |l: Ptr<Ptr<LeafNodePropertyKey>>| {
                        ensure_detached();
                        if (*l).ref_count > 1 {
                            *l.m() = self.unshare_leaf_2(*l);
                        }
                    },
                );
                if write_idx == 0 {
                    ensure_detached();
                    self.release_2(leaf.cast());
                    break 'next;
                }
                if write_idx < old_count {
                    for i in write_idx..old_count {
                        leaf.entries_mut().add(i).destroy();
                    }
                    leaf.m().num_keys = write_idx as u16;
                }
                new_total_size = new_total_size.wrapping_add(write_idx);
                if tree_detached {
                    self.append_or_coalesce_leaf_2::<{ MIN_KEYS }>(out_leaves, leaf);
                }
            }
            leaf_idx = leaf_idx.wrapping_add(1);
        }
        if !tree_detached {
            return 0;
        }
        self.build_tree_from_leaves::<{ MAX_CHILDREN }, { MIN_KEYS }>(out_leaves, new_total_size);
        old_total_size.wrapping_sub(new_total_size)
    }

    #[inline]
    pub unsafe fn destructively_merge_with<T: Copy>(
        &self,
        rhs: Ptr<Self>,
        merge: Ptr<T>,
        keep_lhs_only: Ptr<NeverKeepLhsOnly>,
    ) where
        KnaMapDestructivelyMergeWithClosure<
            PropertyKey,
            KnaMap<Ptr<ValueNode>, Ptr<ValueNode>, 8, 9>,
            8,
            Ptr<T>,
            NeverKeepLhsOnly,
            T,
        >: CallWithValue,
    {
        // DCHECK_NE(this, &rhs);
        // DCHECK_EQ(pool->zone, rhs.pool->zone);
        if self.root.is_null() {
            return;
        }
        if rhs.root.is_null() {
            self.clear();
            return;
        }
        if self.is_shared_with(rhs) && Self::can_skip_shared_range_const_iterator(self.begin(), self.end(), merge) {
            return;
        }
        let mut rhs_it = rhs.begin();
        let mut rhs_end = rhs.end();
        let mut eval_entry = KnaMapDestructivelyMergeWithClosure::<
            PropertyKey,
            KnaMap<Ptr<ValueNode>, Ptr<ValueNode>, 8, 9>,
            8,
            Ptr<T>,
            NeverKeepLhsOnly,
            T,
        > {
            merge,
            _of: PhantomData,
        };
        let process_leaf = KnaMapDestructivelyMergeWithClosure_2::<
            PropertyKey,
            KnaMap<Ptr<ValueNode>, Ptr<ValueNode>, 8, 9>,
            8,
            Ptr<T>,
            NeverKeepLhsOnly,
            LeafNodePropertyKey,
            T,
            NeverKeepLhsOnly,
            9,
        > {
            rhs_it: rhs_it.p(),
            rhs_end: rhs_end.p(),
            eval_entry: eval_entry.p(),
            keep_lhs_only,
            _of: PhantomData,
        };
        if self.root.is_leaf {
            let mut leaf = self.root.cast::<LeafNodePropertyKey>();
            let old_count = leaf.num_keys as usize;
            let write_idx =
                process_leaf.call(leaf.p(), leaf.ref_count == 1, move |l: Ptr<Ptr<LeafNodePropertyKey>>| {
                    *l.m() = self.unshare_leaf_2(*l);
                    self.m().root = (*l).cast();
                });
            if write_idx == old_count {
                return;
            }
            if write_idx == 0 {
                self.release_2(self.root);
                self.m().root = Ptr::null();
                self.m().size = 0;
                return;
            }
            for i in write_idx..old_count {
                leaf.entries_mut().add(i).destroy();
            }
            leaf.m().num_keys = write_idx as u16;
            self.m().size = write_idx as u32;
            return;
        }
        rt::object!(
            SmallVector<Ptr<LeafNodePropertyKey>, 64>,
            old_leaves = <SmallVector<Ptr<LeafNodePropertyKey>, 64>>::construct()
        );
        Self::collect_leaves(self.root, old_leaves);
        rt::object!(
            SmallVector<Ptr<LeafNodePropertyKey>, 64>,
            out_leaves = <SmallVector<Ptr<LeafNodePropertyKey>, 64>>::construct()
        );
        let mut tree_detached = false;
        let mut leaf_idx: usize = 0;
        let ensure_detached = {
            let tree_detached = tree_detached.p();
            let leaf_idx = leaf_idx.p();
            move || {
                if *tree_detached {
                    return;
                }
                *tree_detached.m() = true;
                for l in rt::values(old_leaves.begin_mut(), old_leaves.end_mut()) {
                    Self::add_ref(l.cast());
                }
                self.release_2(self.root);
                self.m().root = Ptr::null();
                out_leaves.reserve(old_leaves.size());
                let mut j: usize = 0;
                while j < *leaf_idx {
                    out_leaves.push_back(*old_leaves.index_mut(j));
                    j += 1;
                }
            }
        };
        let mut new_total_size: usize = 0;
        while leaf_idx < old_leaves.size() {
            'next: {
                let mut leaf = *old_leaves.index_mut(leaf_idx);
                let old_count = leaf.num_keys as usize;
                let first_k = leaf.key(0);
                while rhs_it.ne(rhs_end.p()) && rhs_it.first.lt(*first_k) {
                    rhs_it.inc();
                }
                if rhs_it.ne(rhs_end.p())
                    && rhs_it.current_leaf() == leaf
                    && Self::can_skip_shared_range_property_key(
                        leaf.entries_mut(),
                        leaf.entries_mut().add(old_count),
                        merge,
                    )
                {
                    // DCHECK_EQ(rhs_it.current_index(), 0);
                    rhs_it.skip_current_leaf();
                    new_total_size = new_total_size.wrapping_add(old_count);
                    if tree_detached {
                        self.append_or_coalesce_leaf_2::<{ MIN_KEYS }>(out_leaves, leaf);
                    }
                    break 'next;
                }
                let write_idx = process_leaf.call(
                    leaf.p(),
                    tree_detached && leaf.ref_count == 1,
                    move |l: Ptr<Ptr<LeafNodePropertyKey>>| {
                        ensure_detached();
                        if (*l).ref_count > 1 {
                            *l.m() = self.unshare_leaf_2(*l);
                        }
                    },
                );
                if write_idx == 0 {
                    ensure_detached();
                    self.release_2(leaf.cast());
                    break 'next;
                }
                if write_idx < old_count {
                    for i in write_idx..old_count {
                        leaf.entries_mut().add(i).destroy();
                    }
                    leaf.m().num_keys = write_idx as u16;
                }
                new_total_size = new_total_size.wrapping_add(write_idx);
                if tree_detached {
                    self.append_or_coalesce_leaf_2::<{ MIN_KEYS }>(out_leaves, leaf);
                }
            }
            leaf_idx = leaf_idx.wrapping_add(1);
        }
        if !tree_detached {
            return;
        }
        self.build_tree_from_leaves::<{ MAX_CHILDREN }, { MIN_KEYS }>(out_leaves, new_total_size);
    }

    #[inline]
    pub unsafe fn can_skip_shared_range_property_key<MergeFunc: Copy>(
        first: Ptr<PairPropertyKey>,
        last: Ptr<PairPropertyKey>,
        merge: Ptr<MergeFunc>,
    ) -> bool {
        // `LoadedPropertyMap` (`KnaMap<PropertyKey, PropertyObjectMap>`) retains
        // an entry only if its merged inner map is non-empty, while
        // `clear_loaded_properties_for_key` clears an inner map in place without
        // erasing the outer entry. Only skip the merge if every inner map is
        // non-empty.
        let mut it = first;
        while it != last {
            if it.second.empty() {
                return false;
            }
            it = it.add(1);
        }
        true
    }

    #[inline]
    pub unsafe fn can_skip_shared_range_const_iterator<MergeFunc: Copy>(
        first: KnaMapConstIteratorValueNodeKnaMap,
        last: KnaMapConstIteratorValueNodeKnaMap,
        merge: Ptr<MergeFunc>,
    ) -> bool {
        // `LoadedPropertyMap` (`KnaMap<PropertyKey, PropertyObjectMap>`) retains
        // an entry only if its merged inner map is non-empty, while
        // `clear_loaded_properties_for_key` clears an inner map in place without
        // erasing the outer entry. Only skip the merge if every inner map is
        // non-empty.
        let it = first;
        while it.ne(last.p()) {
            if it.second.empty() {
                return false;
            }
            it.inc();
        }
        true
    }

    #[inline]
    pub unsafe fn mutate_values_rec(
        &self,
        curr: Ptr<TreeNodeBasePropertyKey>,
        path: Ptr<PathEntryPropertyKey>,
        depth: usize,
        mut path_unshared: bool,
        fn_: impl Fn(PropertyKey, Ptr<KnaMap<Ptr<ValueNode>, Ptr<ValueNode>, 8, 9>>) + Copy,
    ) {
        if curr.is_leaf {
            let mut leaf = curr.cast::<LeafNodePropertyKey>();
            let mut unshared = path_unshared && leaf.ref_count == 1;
            let mut i: usize = 0;
            let n = leaf.num_keys as usize;
            while i < n {
                'next: {
                    if !unshared {
                        rt::scoped!(
                            KnaMap<Ptr<ValueNode>, Ptr<ValueNode>, 8, 9>,
                            temp_val = KnaMap::new_copy(leaf.value(i))
                        );
                        fn_(*leaf.key(i), temp_val.p());
                        if KnaMapPropertyKey::value_equals(temp_val.p(), leaf.value(i)) {
                            break 'next;
                        }
                        leaf = self.unshare_path_to_leaf(path, depth, leaf);
                        unshared = true;
                        leaf.value(i).assign_move(temp_val.p());
                        break 'next;
                    }
                    fn_(*leaf.key(i), leaf.value(i));
                }
                i += 1;
            }
            return;
        }
        // DCHECK_LT(depth, MAX_DEPTH);
        let mut internal = curr.cast::<InternalNodePropertyKey>();
        let count = internal.num_keys as usize;
        let mut i: usize = 0;
        while i <= count {
            *path.add(depth).m() = PathEntryPropertyKey { parent: internal, child_idx: i as u16, _of: PhantomData };
            self.mutate_values_rec(
                *internal.children.p().cast::<Ptr<TreeNodeBasePropertyKey>>().add(i),
                path,
                depth.wrapping_add(1),
                path_unshared && internal.ref_count == 1,
                fn_,
            );
            // Reload `internal` in case a descendant unshared the path; if so, the
            // path down to `internal` is now exclusively owned (`ref_count == 1`).
            if path.add(depth).parent != internal {
                internal = path.add(depth).parent;
                path_unshared = true;
            }
            i += 1;
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct KnaMapEraseIfClosure<Key, Value, const MAX_KEYS: usize, Pred> {
    pub pred: Ptr<Pred>,
    pub _of: PhantomData<(Key, Value)>,
}

impl<const MAX_KEYS: usize> KnaMapEraseIfClosure<i32, i32, MAX_KEYS, EraseClosure<i32, i32, MAX_KEYS>> {
    #[inline]
    pub unsafe fn call(
        &self,
        leaf: Ptr<Ptr<LeafNode_2<i32, i32, MAX_KEYS>>>,
        mut unshared: bool,
        unshare_fn: impl Fn(Ptr<Ptr<LeafNode_2<i32, i32, MAX_KEYS>>>) + Copy,
    ) -> usize {
        let old_count = (*leaf).num_keys as usize;
        let mut write_idx: usize = 0;
        for i in 0..old_count {
            if !unshared {
                if self.pred.call(*(*leaf).key(i), (*leaf).value(i)) {
                    continue;
                }
                if write_idx == i {
                    write_idx += 1;
                    continue;
                }
                unshare_fn(leaf);
                unshared = true;
                (*leaf).entries_mut().add(write_idx).assign_move((*leaf).entries_mut().add(i));
                write_idx = write_idx.wrapping_add(1);
                continue;
            }
            if !self.pred.call(*(*leaf).key(i), (*leaf).value(i)) {
                if write_idx != i {
                    (*leaf).entries_mut().add(write_idx).assign_move((*leaf).entries_mut().add(i));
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
impl<const MAX_KEYS: usize, const N: usize>
    KnaMapEraseIfClosure<
        i32,
        i32,
        MAX_KEYS,
        KnaMapDestructivelyMergeWithClosure_3<
            i32,
            i32,
            MAX_KEYS,
            KnaMapTestRunRandomizedDifferentialAgainstStdMapClosure<KnaMap_2<i32, i32, MAX_KEYS, N>>,
            KnaMapTestRunRandomizedDifferentialAgainstStdMapClosure_2<KnaMap_2<i32, i32, MAX_KEYS, N>>,
        >,
    >
{
    #[inline]
    pub unsafe fn call(
        &self,
        leaf: Ptr<Ptr<LeafNode_2<i32, i32, MAX_KEYS>>>,
        mut unshared: bool,
        unshare_fn: impl Fn(Ptr<Ptr<LeafNode_2<i32, i32, MAX_KEYS>>>) + Copy,
    ) -> usize {
        let old_count = (*leaf).num_keys as usize;
        let mut write_idx: usize = 0;
        for i in 0..old_count {
            if !unshared {
                let mut temp_val = *(*leaf).value(i);
                if self.pred.call((*leaf).key(i), temp_val.p()) {
                    continue;
                }
                if write_idx == i && KnaMap_2::<i32, i32, MAX_KEYS, N>::value_equals(temp_val, *(*leaf).value(i)) {
                    write_idx += 1;
                    continue;
                }
                unshare_fn(leaf);
                unshared = true;
                if write_idx != i {
                    (*leaf).entries_mut().add(write_idx).m().first = *(*leaf).key(i);
                }
                *(*leaf)
                    .value({
                        let v = write_idx;
                        write_idx = v.wrapping_add(1);
                        v
                    })
                    .m() = temp_val;
                continue;
            }
            if !self.pred.call((*leaf).key(i), (*leaf).value(i)) {
                if write_idx != i {
                    (*leaf).entries_mut().add(write_idx).assign_move((*leaf).entries_mut().add(i));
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
impl<const MAX_KEYS: usize, const N: usize>
    KnaMapEraseIfClosure<
        i32,
        i32,
        MAX_KEYS,
        KnaMapTestRunRandomizedDifferentialAgainstStdMapClosure_4<KnaMap_2<i32, i32, MAX_KEYS, N>>,
    >
{
    #[inline]
    pub unsafe fn call(
        &self,
        leaf: Ptr<Ptr<LeafNode_2<i32, i32, MAX_KEYS>>>,
        mut unshared: bool,
        unshare_fn: impl Fn(Ptr<Ptr<LeafNode_2<i32, i32, MAX_KEYS>>>) + Copy,
    ) -> usize {
        let old_count = (*leaf).num_keys as usize;
        let mut write_idx: usize = 0;
        for i in 0..old_count {
            if !unshared {
                let mut temp_val = *(*leaf).value(i);
                if self.pred.call(*(*leaf).key(i), temp_val.p()) {
                    continue;
                }
                if write_idx == i && KnaMap_2::<i32, i32, MAX_KEYS, N>::value_equals(temp_val, *(*leaf).value(i)) {
                    write_idx += 1;
                    continue;
                }
                unshare_fn(leaf);
                unshared = true;
                if write_idx != i {
                    (*leaf).entries_mut().add(write_idx).m().first = *(*leaf).key(i);
                }
                *(*leaf)
                    .value({
                        let v = write_idx;
                        write_idx = v.wrapping_add(1);
                        v
                    })
                    .m() = temp_val;
                continue;
            }
            if !self.pred.call(*(*leaf).key(i), (*leaf).value(i)) {
                if write_idx != i {
                    (*leaf).entries_mut().add(write_idx).assign_move((*leaf).entries_mut().add(i));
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
    pub unsafe fn call(
        &self,
        leaf: Ptr<Ptr<LeafNode_2<i32, i32, 4>>>,
        mut unshared: bool,
        unshare_fn: impl Fn(Ptr<Ptr<LeafNode_2<i32, i32, 4>>>) + Copy,
    ) -> usize {
        let old_count = (*leaf).num_keys as usize;
        let mut write_idx: usize = 0;
        for i in 0..old_count {
            if !unshared {
                if self.pred.call((*leaf).key(i), (*leaf).value(i)) {
                    continue;
                }
                if write_idx == i {
                    write_idx += 1;
                    continue;
                }
                unshare_fn(leaf);
                unshared = true;
                (*leaf).entries_mut().add(write_idx).assign_move((*leaf).entries_mut().add(i));
                write_idx = write_idx.wrapping_add(1);
                continue;
            }
            if !self.pred.call((*leaf).key(i), (*leaf).value(i)) {
                if write_idx != i {
                    (*leaf).entries_mut().add(write_idx).assign_move((*leaf).entries_mut().add(i));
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
impl KnaMapEraseIfClosure<i32, i32, 4, KnaMapTestEraseAllInSharedLeafDoesNotAllocateNewLeafTestTestBodyClosure> {
    #[inline]
    pub unsafe fn call(
        &self,
        leaf: Ptr<Ptr<LeafNode_2<i32, i32, 4>>>,
        mut unshared: bool,
        unshare_fn: impl Fn(Ptr<Ptr<LeafNode_2<i32, i32, 4>>>) + Copy,
    ) -> usize {
        let old_count = (*leaf).num_keys as usize;
        let mut write_idx: usize = 0;
        for i in 0..old_count {
            if !unshared {
                let mut temp_val = *(*leaf).value(i);
                if self.pred.call((*leaf).key(i), temp_val.p()) {
                    continue;
                }
                if write_idx == i && KnaMap_2::<i32, i32, 4, 5>::value_equals(temp_val, *(*leaf).value(i)) {
                    write_idx += 1;
                    continue;
                }
                unshare_fn(leaf);
                unshared = true;
                if write_idx != i {
                    (*leaf).entries_mut().add(write_idx).m().first = *(*leaf).key(i);
                }
                *(*leaf)
                    .value({
                        let v = write_idx;
                        write_idx = v.wrapping_add(1);
                        v
                    })
                    .m() = temp_val;
                continue;
            }
            if !self.pred.call((*leaf).key(i), (*leaf).value(i)) {
                if write_idx != i {
                    (*leaf).entries_mut().add(write_idx).assign_move((*leaf).entries_mut().add(i));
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
impl KnaMapEraseIfClosureRemoveBackedgeNodesIfClosureValueNodePair {
    #[inline]
    pub unsafe fn call(
        &self,
        leaf: Ptr<Ptr<LeafNode<pair<Ptr<ValueNode>, Ptr<ValueNode>>, Ptr<ValueNode>>>>,
        mut unshared: bool,
        unshare_fn: impl Fn(Ptr<Ptr<LeafNode<pair<Ptr<ValueNode>, Ptr<ValueNode>>, Ptr<ValueNode>>>>) + Copy,
    ) -> usize {
        let old_count = (*leaf).num_keys as usize;
        let mut write_idx: usize = 0;
        for i in 0..old_count {
            if !unshared {
                if self.pred.call((*leaf).key(i), *(*leaf).value(i)) {
                    continue;
                }
                if write_idx == i {
                    write_idx += 1;
                    continue;
                }
                unshare_fn(leaf);
                unshared = true;
                (*leaf).entries_mut().add(write_idx).assign_move_value_node_pair((*leaf).entries_mut().add(i));
                write_idx = write_idx.wrapping_add(1);
                continue;
            }
            if !self.pred.call((*leaf).key(i), *(*leaf).value(i)) {
                if write_idx != i {
                    (*leaf).entries_mut().add(write_idx).assign_move_value_node_pair((*leaf).entries_mut().add(i));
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
impl KnaMapEraseIfClosureEraseClosureValueNode {
    #[inline]
    pub unsafe fn call(
        &self,
        leaf: Ptr<Ptr<LeafNode<tuple_3<Ptr<ValueNode>>, Ptr<ValueNode>>>>,
        mut unshared: bool,
        unshare_fn: impl Fn(Ptr<Ptr<LeafNode<tuple_3<Ptr<ValueNode>>, Ptr<ValueNode>>>>) + Copy,
    ) -> usize {
        let old_count = (*leaf).num_keys as usize;
        let mut write_idx: usize = 0;
        for i in 0..old_count {
            if !unshared {
                if self.pred.call((*leaf).key(i), (*leaf).value(i)) {
                    continue;
                }
                if write_idx == i {
                    write_idx += 1;
                    continue;
                }
                unshare_fn(leaf);
                unshared = true;
                (*leaf).entries_mut().add(write_idx).assign_move_value_node_tuple((*leaf).entries_mut().add(i));
                write_idx = write_idx.wrapping_add(1);
                continue;
            }
            if !self.pred.call((*leaf).key(i), (*leaf).value(i)) {
                if write_idx != i {
                    (*leaf).entries_mut().add(write_idx).assign_move_value_node_tuple((*leaf).entries_mut().add(i));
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
impl KnaMapEraseIfClosureMergeForLoopClosure {
    #[inline]
    pub unsafe fn call(
        &self,
        leaf: Ptr<Ptr<LeafNode<tuple_3<Ptr<ValueNode>>, Ptr<ValueNode>>>>,
        mut unshared: bool,
        unshare_fn: impl Fn(Ptr<Ptr<LeafNode<tuple_3<Ptr<ValueNode>>, Ptr<ValueNode>>>>) + Copy,
    ) -> usize {
        let old_count = (*leaf).num_keys as usize;
        let mut write_idx: usize = 0;
        for i in 0..old_count {
            if !unshared {
                let mut temp_val = *(*leaf).value(i);
                if self.pred.call(*(*leaf).key(i), temp_val.p()) {
                    continue;
                }
                if write_idx == i && KnaMapValueNodeTuple::value_equals(temp_val, *(*leaf).value(i)) {
                    write_idx += 1;
                    continue;
                }
                unshare_fn(leaf);
                unshared = true;
                if write_idx != i {
                    (*leaf).entries_mut().add(write_idx).first.assign((*leaf).key(i));
                }
                *(*leaf)
                    .value({
                        let v = write_idx;
                        write_idx = v.wrapping_add(1);
                        v
                    })
                    .m() = temp_val;
                continue;
            }
            if !self.pred.call(*(*leaf).key(i), (*leaf).value(i)) {
                if write_idx != i {
                    (*leaf).entries_mut().add(write_idx).assign_move_value_node_tuple((*leaf).entries_mut().add(i));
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
impl KnaMapEraseIfClosureRemoveBackedgeNodesIfClosureValueNodeTuple {
    #[inline]
    pub unsafe fn call(
        &self,
        leaf: Ptr<Ptr<LeafNode<tuple_3<Ptr<ValueNode>>, Ptr<ValueNode>>>>,
        mut unshared: bool,
        unshare_fn: impl Fn(Ptr<Ptr<LeafNode<tuple_3<Ptr<ValueNode>>, Ptr<ValueNode>>>>) + Copy,
    ) -> usize {
        let old_count = (*leaf).num_keys as usize;
        let mut write_idx: usize = 0;
        for i in 0..old_count {
            if !unshared {
                if self.pred.call((*leaf).key(i), *(*leaf).value(i)) {
                    continue;
                }
                if write_idx == i {
                    write_idx += 1;
                    continue;
                }
                unshare_fn(leaf);
                unshared = true;
                (*leaf).entries_mut().add(write_idx).assign_move_value_node_tuple((*leaf).entries_mut().add(i));
                write_idx = write_idx.wrapping_add(1);
                continue;
            }
            if !self.pred.call((*leaf).key(i), *(*leaf).value(i)) {
                if write_idx != i {
                    (*leaf).entries_mut().add(write_idx).assign_move_value_node_tuple((*leaf).entries_mut().add(i));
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
impl KnaMapEraseIfClosureEraseClosureU32 {
    #[inline]
    pub unsafe fn call(
        &self,
        leaf: Ptr<Ptr<LeafNode<u32, AvailableExpression>>>,
        mut unshared: bool,
        unshare_fn: impl Fn(Ptr<Ptr<LeafNode<u32, AvailableExpression>>>) + Copy,
    ) -> usize {
        let old_count = (*leaf).num_keys as usize;
        let mut write_idx: usize = 0;
        for i in 0..old_count {
            if !unshared {
                if self.pred.call(*(*leaf).key(i), (*leaf).value(i)) {
                    continue;
                }
                if write_idx == i {
                    write_idx += 1;
                    continue;
                }
                unshare_fn(leaf);
                unshared = true;
                (*leaf).entries_mut().add(write_idx).assign_move((*leaf).entries_mut().add(i));
                write_idx = write_idx.wrapping_add(1);
                continue;
            }
            if !self.pred.call(*(*leaf).key(i), (*leaf).value(i)) {
                if write_idx != i {
                    (*leaf).entries_mut().add(write_idx).assign_move((*leaf).entries_mut().add(i));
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
        &self,
        leaf: Ptr<Ptr<LeafNode<u32, AvailableExpression>>>,
        mut unshared: bool,
        unshare_fn: impl Fn(Ptr<Ptr<LeafNode<u32, AvailableExpression>>>) + Copy,
    ) -> usize {
        let old_count = (*leaf).num_keys as usize;
        let mut write_idx: usize = 0;
        for i in 0..old_count {
            if !unshared {
                if self.pred.call(*(*leaf).key(i), *(*leaf).value(i)) {
                    continue;
                }
                if write_idx == i {
                    write_idx += 1;
                    continue;
                }
                unshare_fn(leaf);
                unshared = true;
                (*leaf).entries_mut().add(write_idx).assign_move((*leaf).entries_mut().add(i));
                write_idx = write_idx.wrapping_add(1);
                continue;
            }
            if !self.pred.call(*(*leaf).key(i), *(*leaf).value(i)) {
                if write_idx != i {
                    (*leaf).entries_mut().add(write_idx).assign_move((*leaf).entries_mut().add(i));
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
impl KnaMapEraseIfClosureDestructivelyMergeWithClosure {
    #[inline]
    pub unsafe fn call(
        &self,
        leaf: Ptr<Ptr<LeafNodePropertyKey>>,
        mut unshared: bool,
        unshare_fn: impl Fn(Ptr<Ptr<LeafNodePropertyKey>>) + Copy,
    ) -> usize {
        let old_count = (*leaf).num_keys as usize;
        let mut write_idx: usize = 0;
        for i in 0..old_count {
            if !unshared {
                rt::scoped!(
                    KnaMap<Ptr<ValueNode>, Ptr<ValueNode>, 8, 9>,
                    temp_val = KnaMap::new_copy((*leaf).value(i))
                );
                if self.pred.call(*(*leaf).key(i), temp_val.p()) {
                    continue;
                }
                if write_idx == i && KnaMapPropertyKey::value_equals(temp_val.p(), (*leaf).value(i)) {
                    write_idx += 1;
                    continue;
                }
                unshare_fn(leaf);
                unshared = true;
                if write_idx != i {
                    (*leaf).entries_mut().add(write_idx).m().first = *(*leaf).key(i);
                }
                (*leaf).value(write_idx).assign_move(temp_val.p());
                write_idx = write_idx.wrapping_add(1);
                continue;
            }
            if !self.pred.call(*(*leaf).key(i), (*leaf).value(i)) {
                if write_idx != i {
                    (*leaf).entries_mut().add(write_idx).assign_move_property_key((*leaf).entries_mut().add(i));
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
impl KnaMapEraseIfClosureRemoveBackedgeNodesIfClosurePropertyKey {
    #[inline]
    pub unsafe fn call(
        &self,
        leaf: Ptr<Ptr<LeafNodePropertyKey>>,
        mut unshared: bool,
        unshare_fn: impl Fn(Ptr<Ptr<LeafNodePropertyKey>>) + Copy,
    ) -> usize {
        let old_count = (*leaf).num_keys as usize;
        let mut write_idx: usize = 0;
        for i in 0..old_count {
            if !unshared {
                rt::scoped!(
                    KnaMap<Ptr<ValueNode>, Ptr<ValueNode>, 8, 9>,
                    temp_val = KnaMap::new_copy((*leaf).value(i))
                );
                if self.pred.call(*(*leaf).key(i), temp_val.p()) {
                    continue;
                }
                if write_idx == i && KnaMapPropertyKey::value_equals(temp_val.p(), (*leaf).value(i)) {
                    write_idx += 1;
                    continue;
                }
                unshare_fn(leaf);
                unshared = true;
                if write_idx != i {
                    (*leaf).entries_mut().add(write_idx).m().first = *(*leaf).key(i);
                }
                (*leaf).value(write_idx).assign_move(temp_val.p());
                write_idx = write_idx.wrapping_add(1);
                continue;
            }
            if !self.pred.call(*(*leaf).key(i), (*leaf).value(i)) {
                if write_idx != i {
                    (*leaf).entries_mut().add(write_idx).assign_move_property_key((*leaf).entries_mut().add(i));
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
impl KnaMapEraseIfClosureKnownNodeAspectsClosure {
    #[inline]
    pub unsafe fn call(
        &self,
        leaf: Ptr<Ptr<LeafNodePropertyKey>>,
        mut unshared: bool,
        unshare_fn: impl Fn(Ptr<Ptr<LeafNodePropertyKey>>) + Copy,
    ) -> usize {
        let old_count = (*leaf).num_keys as usize;
        let mut write_idx: usize = 0;
        for i in 0..old_count {
            if !unshared {
                rt::scoped!(
                    KnaMap<Ptr<ValueNode>, Ptr<ValueNode>, 8, 9>,
                    temp_val = KnaMap::new_copy((*leaf).value(i))
                );
                if self.pred.call(*(*leaf).key(i), temp_val.p()) {
                    continue;
                }
                if write_idx == i && KnaMapPropertyKey::value_equals(temp_val.p(), (*leaf).value(i)) {
                    write_idx += 1;
                    continue;
                }
                unshare_fn(leaf);
                unshared = true;
                if write_idx != i {
                    (*leaf).entries_mut().add(write_idx).m().first = *(*leaf).key(i);
                }
                (*leaf).value(write_idx).assign_move(temp_val.p());
                write_idx = write_idx.wrapping_add(1);
                continue;
            }
            if !self.pred.call(*(*leaf).key(i), (*leaf).value(i)) {
                if write_idx != i {
                    (*leaf).entries_mut().add(write_idx).assign_move_property_key((*leaf).entries_mut().add(i));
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
        Ptr<ValueNode>,
        Ptr<ValueNode>,
        8,
        KnaMapDestructivelyMergeWithClosureValueNodeMergeForLoopClosureRef,
    >
{
    #[inline]
    pub unsafe fn call(
        &self,
        leaf: Ptr<Ptr<LeafNode<Ptr<ValueNode>, Ptr<ValueNode>>>>,
        mut unshared: bool,
        unshare_fn: impl Fn(Ptr<Ptr<LeafNode<Ptr<ValueNode>, Ptr<ValueNode>>>>) + Copy,
    ) -> usize {
        let old_count = (*leaf).num_keys as usize;
        let mut write_idx: usize = 0;
        for i in 0..old_count {
            if !unshared {
                let mut temp_val = *(*leaf).value(i);
                if self.pred.call(*(*leaf).key(i), temp_val.p()) {
                    continue;
                }
                if write_idx == i
                    && KnaMap::<Ptr<ValueNode>, Ptr<ValueNode>, 8, 9>::value_equals(temp_val, *(*leaf).value(i))
                {
                    write_idx += 1;
                    continue;
                }
                unshare_fn(leaf);
                unshared = true;
                if write_idx != i {
                    (*leaf).entries_mut().add(write_idx).m().first = *(*leaf).key(i);
                }
                *(*leaf)
                    .value({
                        let v = write_idx;
                        write_idx = v.wrapping_add(1);
                        v
                    })
                    .m() = temp_val;
                continue;
            }
            if !self.pred.call(*(*leaf).key(i), (*leaf).value(i)) {
                if write_idx != i {
                    (*leaf).entries_mut().add(write_idx).assign_move((*leaf).entries_mut().add(i));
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
impl KnaMapEraseIfClosure<Ptr<ValueNode>, Ptr<ValueNode>, 8, KnownNodeAspectsMergeForLoopClosure_12> {
    #[inline]
    pub unsafe fn call(
        &self,
        leaf: Ptr<Ptr<LeafNode<Ptr<ValueNode>, Ptr<ValueNode>>>>,
        mut unshared: bool,
        unshare_fn: impl Fn(Ptr<Ptr<LeafNode<Ptr<ValueNode>, Ptr<ValueNode>>>>) + Copy,
    ) -> usize {
        let old_count = (*leaf).num_keys as usize;
        let mut write_idx: usize = 0;
        for i in 0..old_count {
            if !unshared {
                let mut temp_val = *(*leaf).value(i);
                if self.pred.call(*(*leaf).key(i), temp_val.p()) {
                    continue;
                }
                if write_idx == i
                    && KnaMap::<Ptr<ValueNode>, Ptr<ValueNode>, 8, 9>::value_equals(temp_val, *(*leaf).value(i))
                {
                    write_idx += 1;
                    continue;
                }
                unshare_fn(leaf);
                unshared = true;
                if write_idx != i {
                    (*leaf).entries_mut().add(write_idx).m().first = *(*leaf).key(i);
                }
                *(*leaf)
                    .value({
                        let v = write_idx;
                        write_idx = v.wrapping_add(1);
                        v
                    })
                    .m() = temp_val;
                continue;
            }
            if !self.pred.call(*(*leaf).key(i), (*leaf).value(i)) {
                if write_idx != i {
                    (*leaf).entries_mut().add(write_idx).assign_move((*leaf).entries_mut().add(i));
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
impl KnaMapEraseIfClosure<Ptr<ValueNode>, Ptr<ValueNode>, 8, KnownNodeAspectsRemoveBackedgeNodesIfClosure_3> {
    #[inline]
    pub unsafe fn call(
        &self,
        leaf: Ptr<Ptr<LeafNode<Ptr<ValueNode>, Ptr<ValueNode>>>>,
        mut unshared: bool,
        unshare_fn: impl Fn(Ptr<Ptr<LeafNode<Ptr<ValueNode>, Ptr<ValueNode>>>>) + Copy,
    ) -> usize {
        let old_count = (*leaf).num_keys as usize;
        let mut write_idx: usize = 0;
        for i in 0..old_count {
            if !unshared {
                if self.pred.call(*(*leaf).key(i), *(*leaf).value(i)) {
                    continue;
                }
                if write_idx == i {
                    write_idx += 1;
                    continue;
                }
                unshare_fn(leaf);
                unshared = true;
                (*leaf).entries_mut().add(write_idx).assign_move((*leaf).entries_mut().add(i));
                write_idx = write_idx.wrapping_add(1);
                continue;
            }
            if !self.pred.call(*(*leaf).key(i), *(*leaf).value(i)) {
                if write_idx != i {
                    (*leaf).entries_mut().add(write_idx).assign_move((*leaf).entries_mut().add(i));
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
        Ptr<ValueNode>,
        Ptr<ValueNode>,
        8,
        KnownNodeAspectsClearUnstableNodeAspectsForElementsTransitionClosure_2,
    >
{
    #[inline]
    pub unsafe fn call(
        &self,
        leaf: Ptr<Ptr<LeafNode<Ptr<ValueNode>, Ptr<ValueNode>>>>,
        mut unshared: bool,
        unshare_fn: impl Fn(Ptr<Ptr<LeafNode<Ptr<ValueNode>, Ptr<ValueNode>>>>) + Copy,
    ) -> usize {
        let old_count = (*leaf).num_keys as usize;
        let mut write_idx: usize = 0;
        for i in 0..old_count {
            if !unshared {
                if self.pred.call(*(*leaf).key(i), (*leaf).value(i)) {
                    continue;
                }
                if write_idx == i {
                    write_idx += 1;
                    continue;
                }
                unshare_fn(leaf);
                unshared = true;
                (*leaf).entries_mut().add(write_idx).assign_move((*leaf).entries_mut().add(i));
                write_idx = write_idx.wrapping_add(1);
                continue;
            }
            if !self.pred.call(*(*leaf).key(i), (*leaf).value(i)) {
                if write_idx != i {
                    (*leaf).entries_mut().add(write_idx).assign_move((*leaf).entries_mut().add(i));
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
impl KnaMapEraseIfClosure<Ptr<ValueNode>, Ptr<ValueNode>, 8, KnownNodeAspectsClosure_2> {
    #[inline]
    pub unsafe fn call(
        &self,
        leaf: Ptr<Ptr<LeafNode<Ptr<ValueNode>, Ptr<ValueNode>>>>,
        mut unshared: bool,
        unshare_fn: impl Fn(Ptr<Ptr<LeafNode<Ptr<ValueNode>, Ptr<ValueNode>>>>) + Copy,
    ) -> usize {
        let old_count = (*leaf).num_keys as usize;
        let mut write_idx: usize = 0;
        for i in 0..old_count {
            if !unshared {
                if self.pred.call(*(*leaf).key(i), *(*leaf).value(i)) {
                    continue;
                }
                if write_idx == i {
                    write_idx += 1;
                    continue;
                }
                unshare_fn(leaf);
                unshared = true;
                (*leaf).entries_mut().add(write_idx).assign_move((*leaf).entries_mut().add(i));
                write_idx = write_idx.wrapping_add(1);
                continue;
            }
            if !self.pred.call(*(*leaf).key(i), *(*leaf).value(i)) {
                if write_idx != i {
                    (*leaf).entries_mut().add(write_idx).assign_move((*leaf).entries_mut().add(i));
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
    pub unsafe fn destructively_merge_with<MergeFunc: Copy, const M: usize, const K: usize>(
        &self,
        rhs: Ptr<Self>,
        merge: Ptr<MergeFunc>,
        keep_lhs_only: Ptr<NeverKeepLhsOnly>,
    ) where
        SmallVector<Ptr<TreeNodeBase<i32, Value, MAX_KEYS>>, 64>: rt::Destroy,
        SmallVector<Ptr<LeafNode_2<i32, Value, MAX_KEYS>>, 64>: rt::Destroy,
        Self: CanSkipSharedRange<
                KnaMapConstIterator<i32, Value, MAX_KEYS, LeafNode_2<i32, Value, MAX_KEYS>, N>,
                Ptr<MergeFunc>,
                true,
                false,
                MergeFunc,
            > + CanSkipSharedRange<Ptr<pair<i32, Value>>, Ptr<MergeFunc>, true, false, MergeFunc>,
        KnaMapDestructivelyMergeWithClosure_2<
            i32,
            Value,
            MAX_KEYS,
            MergeFunc,
            NeverKeepLhsOnly,
            LeafNode_2<i32, Value, MAX_KEYS>,
            MergeFunc,
            NeverKeepLhsOnly,
            N,
        >: Call_4<Value, MAX_KEYS> + Call_4<Value, MAX_KEYS>,
    {
        // DCHECK_NE(this, &rhs);
        // DCHECK_EQ(pool->zone, rhs.pool->zone);
        if self.root.is_null() {
            return;
        }
        if rhs.root.is_null() {
            self.clear();
            return;
        }
        if self.is_shared_with(rhs)
            && <Self as CanSkipSharedRange<
                KnaMapConstIterator<i32, Value, MAX_KEYS, LeafNode_2<i32, Value, MAX_KEYS>, N>,
                Ptr<MergeFunc>,
                true,
                false,
                MergeFunc,
            >>::can_skip_shared_range(self.begin(), self.end(), merge)
        {
            return;
        }
        let mut rhs_it = rhs.begin();
        let mut rhs_end = rhs.end();
        let mut eval_entry =
            KnaMapDestructivelyMergeWithClosure::<i32, Value, MAX_KEYS, MergeFunc, NeverKeepLhsOnly, MergeFunc> {
                merge,
                _of: PhantomData,
            };
        let process_leaf = KnaMapDestructivelyMergeWithClosure_2::<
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
            rhs_it: rhs_it.p(),
            rhs_end: rhs_end.p(),
            eval_entry: eval_entry.p(),
            keep_lhs_only,
            _of: PhantomData,
        };
        if self.root.is_leaf {
            let mut leaf = self.root.cast::<LeafNode_2<i32, Value, MAX_KEYS>>();
            let old_count = leaf.num_keys as usize;
            let write_idx = <KnaMapDestructivelyMergeWithClosure_2<
                i32,
                Value,
                MAX_KEYS,
                MergeFunc,
                NeverKeepLhsOnly,
                LeafNode_2<i32, Value, MAX_KEYS>,
                MergeFunc,
                NeverKeepLhsOnly,
                N,
            > as Call_4<Value, MAX_KEYS>>::call(
                &process_leaf,
                leaf.p(),
                leaf.ref_count == 1,
                move |l: Ptr<Ptr<LeafNode_2<i32, Value, MAX_KEYS>>>| {
                    *l.m() = self.unshare_leaf(*l);
                    self.m().root = (*l).cast();
                },
            );
            if write_idx == old_count {
                return;
            }
            if write_idx == 0 {
                self.release(self.root);
                self.m().root = Ptr::null();
                self.m().size = 0;
                return;
            }
            leaf.m().num_keys = write_idx as u16;
            self.m().size = write_idx as u32;
            return;
        }
        rt::object!(
            SmallVector<Ptr<LeafNode_2<i32, Value, MAX_KEYS>>, 64>,
            old_leaves = <SmallVector<Ptr<LeafNode_2<i32, Value, MAX_KEYS>>, 64>>::construct()
        );
        Self::collect_leaves(self.root, old_leaves);
        rt::object!(
            SmallVector<Ptr<LeafNode_2<i32, Value, MAX_KEYS>>, 64>,
            out_leaves = <SmallVector<Ptr<LeafNode_2<i32, Value, MAX_KEYS>>, 64>>::construct()
        );
        let mut tree_detached = false;
        let mut leaf_idx: usize = 0;
        let ensure_detached = {
            let tree_detached = tree_detached.p();
            let leaf_idx = leaf_idx.p();
            move || {
                if *tree_detached {
                    return;
                }
                *tree_detached.m() = true;
                for l in rt::values(old_leaves.begin_mut(), old_leaves.end_mut()) {
                    Self::add_ref(l.cast());
                }
                self.release(self.root);
                self.m().root = Ptr::null();
                out_leaves.reserve(old_leaves.size());
                let mut j: usize = 0;
                while j < *leaf_idx {
                    out_leaves.push_back(*old_leaves.index_mut(j));
                    j += 1;
                }
            }
        };
        let mut new_total_size: usize = 0;
        while leaf_idx < old_leaves.size() {
            'next: {
                let mut leaf = *old_leaves.index_mut(leaf_idx);
                let old_count = leaf.num_keys as usize;
                let first_k = leaf.key(0);
                while rhs_it.ne(rhs_end.p()) && rhs_it.arrow().first < *first_k {
                    rhs_it.inc();
                }
                if rhs_it.ne(rhs_end.p()) && rhs_it.current_leaf() == leaf && <Self as CanSkipSharedRange<Ptr<pair<i32, Value>>, Ptr<MergeFunc>, true, false, MergeFunc>>::can_skip_shared_range(leaf.entries_mut(), leaf.entries_mut().add(old_count), merge) {
    // DCHECK_EQ(rhs_it.current_index(), 0);
                    rhs_it.skip_current_leaf();
                    new_total_size = new_total_size.wrapping_add(old_count);
                    if tree_detached {
                        self.append_or_coalesce_leaf::<M>(out_leaves, leaf);
                    }
                    break 'next;
                }
                let write_idx = <KnaMapDestructivelyMergeWithClosure_2<
                    i32,
                    Value,
                    MAX_KEYS,
                    MergeFunc,
                    NeverKeepLhsOnly,
                    LeafNode_2<i32, Value, MAX_KEYS>,
                    MergeFunc,
                    NeverKeepLhsOnly,
                    N,
                > as Call_4<Value, MAX_KEYS>>::call(
                    &process_leaf,
                    leaf.p(),
                    tree_detached && leaf.ref_count == 1,
                    move |l: Ptr<Ptr<LeafNode_2<i32, Value, MAX_KEYS>>>| {
                        ensure_detached();
                        if (*l).ref_count > 1 {
                            *l.m() = self.unshare_leaf(*l);
                        }
                    },
                );
                if write_idx == 0 {
                    ensure_detached();
                    self.release(leaf.cast());
                    break 'next;
                }
                if write_idx < old_count {
                    leaf.m().num_keys = write_idx as u16;
                }
                new_total_size = new_total_size.wrapping_add(write_idx);
                if tree_detached {
                    self.append_or_coalesce_leaf::<M>(out_leaves, leaf);
                }
            }
            leaf_idx = leaf_idx.wrapping_add(1);
        }
        if !tree_detached {
            return;
        }
        self.build_tree_from_leaves::<K, M>(out_leaves, new_total_size);
    }

    #[inline]
    pub unsafe fn find_child_index(node: Ptr<InternalNode<i32, Value, MAX_KEYS, N>>, k: Ptr<i32>) -> usize {
        let mut i: usize = 0;
        let count = node.num_keys as usize;
        let keys = node.keys();
        while i < count && *k >= *keys.add(i) {
            i += 1;
        }
        i
    }

    #[inline]
    pub unsafe fn lower_bound(leaf: Ptr<LeafNode_2<i32, Value, MAX_KEYS>>, k: Ptr<i32>) -> usize {
        let mut i: usize = 0;
        let count = leaf.num_keys as usize;
        let entries = leaf.entries();
        while i < count && entries.add(i).first < *k {
            i += 1;
        }
        i
    }

    #[inline]
    pub unsafe fn find_const_iterator(
        &self,
        k: Ptr<i32>,
    ) -> KnaMapConstIterator<i32, Value, MAX_KEYS, LeafNode_2<i32, Value, MAX_KEYS>, N> {
        if self.root.is_null() {
            rt::local!(
                v = KnaMapConstIterator::<i32, Value, MAX_KEYS, LeafNode_2<i32, Value, MAX_KEYS>, N>::construct()
            );
            return *v;
        }
        let mut curr = self.root;
        while !curr.is_leaf {
            let internal = curr.cast::<InternalNode<i32, Value, MAX_KEYS, N>>();
            curr = *internal
                .children
                .p()
                .cast::<Ptr<TreeNodeBase<i32, Value, MAX_KEYS>>>()
                .add(Self::find_child_index(internal, k));
        }
        let leaf = curr.cast::<LeafNode_2<i32, Value, MAX_KEYS>>();
        let pos = Self::lower_bound(leaf, k);
        if pos < leaf.num_keys as usize && *leaf.key(pos) == *k {
            rt::local!(v = KnaMapConstIterator::<i32, Value, MAX_KEYS, LeafNode_2<i32, Value, MAX_KEYS>, N>::construct_with_leaf(leaf, pos as u16));
            return *v;
        }
        rt::local!(v = KnaMapConstIterator::<i32, Value, MAX_KEYS, LeafNode_2<i32, Value, MAX_KEYS>, N>::construct());
        *v
    }

    #[inline]
    pub unsafe fn insert_impl_i32<const M: u16, const K: usize, const L: usize, const N2: usize>(
        &self,
        k: Ptr<i32>,
    ) -> pair<Ptr<pair<i32, Value>>, bool>
    where
        pair<i32, Value>: New<i32, Ptr<i32>>,
    {
        if self.root.is_null() {
            let mut leaf = self.alloc_leaf();
            let res = Self::insert_into_non_full_leaf(leaf, 0, k);
            self.m().root = leaf.cast();
            self.m().size = 1;
            return pair::with_u1(res, true);
        }
        rt::local!(path, [PathEntry<i32, Value, MAX_KEYS, N>; MAX_DEPTH]);
        let mut depth: usize = 0;
        let mut curr = self.root;
        while !curr.is_leaf {
            let internal = curr.cast::<InternalNode<i32, Value, MAX_KEYS, N>>();
            let idx = Self::find_child_index(internal, k);
            // DCHECK_LT(depth, MAX_DEPTH);
            *path.cast::<PathEntry<i32, Value, MAX_KEYS, N>>().add(depth).m() =
                PathEntry::<i32, Value, MAX_KEYS, N> { parent: internal, child_idx: idx as u16, _of: PhantomData };
            depth = depth.wrapping_add(1);
            curr = *internal.children.p().cast::<Ptr<TreeNodeBase<i32, Value, MAX_KEYS>>>().add(idx);
        }
        let mut leaf = curr.cast::<LeafNode_2<i32, Value, MAX_KEYS>>();
        let pos = Self::lower_bound(leaf, k);
        leaf = self.unshare_path_to_leaf(path.cast(), depth, leaf);
        if pos < leaf.num_keys as usize && *leaf.key(pos) == *k {
            return pair::with_u1(leaf.entries_mut().add(pos), false);
        }
        self.m().size = self.size.wrapping_add(1);
        if leaf.num_keys < M {
            return pair::with_u1(Self::insert_into_non_full_leaf(leaf, pos, k), true);
        }
        // Split full leaf into `leaf` (left) and `right`.
        let right = self.alloc_leaf();
        let left_entries = leaf.entries_mut();
        let right_entries = right.entries_mut();
        let inserted_ptr: Ptr<pair<i32, Value>> = if pos <= K {
            for i in 0..K {
                rt::new_at(right_entries.add(i), *left_entries.add(K.wrapping_add(i)));
            }
            right.m().num_keys = K as u16;
            leaf.m().num_keys = K as u16;
            Self::insert_into_non_full_leaf(leaf, pos, k)
        } else {
            let split = K + 1;
            let right_initial: usize = MAX_KEYS - (K + 1);
            for i in 0..right_initial {
                rt::new_at(right_entries.add(i), *left_entries.add(split.wrapping_add(i)));
            }
            leaf.m().num_keys = split as u16;
            right.m().num_keys = right_initial as u16;
            Self::insert_into_non_full_leaf(right, pos.wrapping_sub(split), k)
        };
        let mut up_key = *right.key(0);
        let mut up_child = right.cast::<TreeNodeBase<i32, Value, MAX_KEYS>>();
        let mut d = (depth as i32).wrapping_sub(1);
        while d >= 0 {
            {
                let parent = path.cast::<PathEntry<i32, Value, MAX_KEYS, N>>().offset(d as isize).parent;
                let idx = path.cast::<PathEntry<i32, Value, MAX_KEYS, N>>().offset(d as isize).child_idx as usize;
                let p_count = parent.num_keys as usize;
                if p_count < MAX_KEYS {
                    let p_keys = parent.keys_mut();
                    let mut i = p_count;
                    while i > idx {
                        Self::set_key(parent, i, *p_keys.add(i - 1));
                        *parent
                            .children
                            .p()
                            .cast::<Ptr<TreeNodeBase<i32, Value, MAX_KEYS>>>()
                            .add(i.wrapping_add(1))
                            .m() = *parent.children.p().cast::<Ptr<TreeNodeBase<i32, Value, MAX_KEYS>>>().add(i);
                        i -= 1;
                    }
                    Self::set_key(parent, idx, up_key);
                    *parent.children.p().cast::<Ptr<TreeNodeBase<i32, Value, MAX_KEYS>>>().add(idx + 1).m() = up_child;
                    parent.m().num_keys = (p_count + 1) as u16;
                    return pair::with_u1(inserted_ptr, true);
                }
                // Split full InternalNode `parent`.
                rt::local!(tmp_keys_buf, rt::Align4<[i8; L]>);
                let tmp_keys = launder::<i32>((*tmp_keys_buf).0.p().cast());
                rt::local!(tmp_children, [Ptr<TreeNodeBase<i32, Value, MAX_KEYS>>; N2]);
                let p_keys = parent.keys_mut();
                for i in 0..idx {
                    rt::new_at(tmp_keys.add(i), *p_keys.add(i));
                    *tmp_children.cast::<Ptr<TreeNodeBase<i32, Value, MAX_KEYS>>>().add(i).m() =
                        *parent.children.p().cast::<Ptr<TreeNodeBase<i32, Value, MAX_KEYS>>>().add(i);
                }
                *tmp_children.cast::<Ptr<TreeNodeBase<i32, Value, MAX_KEYS>>>().add(idx).m() =
                    *parent.children.p().cast::<Ptr<TreeNodeBase<i32, Value, MAX_KEYS>>>().add(idx);
                rt::new_at(tmp_keys.add(idx), up_key);
                *tmp_children.cast::<Ptr<TreeNodeBase<i32, Value, MAX_KEYS>>>().add(idx + 1).m() = up_child;
                for i in idx..MAX_KEYS {
                    rt::new_at(tmp_keys.add(i + 1), *p_keys.add(i));
                    *tmp_children.cast::<Ptr<TreeNodeBase<i32, Value, MAX_KEYS>>>().add(i.wrapping_add(2)).m() =
                        *parent.children.p().cast::<Ptr<TreeNodeBase<i32, Value, MAX_KEYS>>>().add(i + 1);
                }
                parent.m().num_keys = K as u16;
                for i in 0..K {
                    Self::set_key(parent, i, *tmp_keys.add(i));
                    *parent.children.p().cast::<Ptr<TreeNodeBase<i32, Value, MAX_KEYS>>>().add(i).m() =
                        *tmp_children.cast::<Ptr<TreeNodeBase<i32, Value, MAX_KEYS>>>().add(i);
                }
                parent.m().children[K] = tmp_children[K];
                let right_internal = self.alloc_internal();
                right_internal.m().num_keys = K as u16;
                for i in 0..K {
                    Self::set_key(right_internal, i, *tmp_keys.add((K + 1).wrapping_add(i)));
                    *right_internal.children.p().cast::<Ptr<TreeNodeBase<i32, Value, MAX_KEYS>>>().add(i).m() =
                        *tmp_children.cast::<Ptr<TreeNodeBase<i32, Value, MAX_KEYS>>>().add((K + 1).wrapping_add(i));
                }
                right_internal.m().children[K] = tmp_children[MAX_KEYS + 1];
                up_key = *tmp_keys.add(K);
                up_child = right_internal.cast();
            }
            d -= 1;
        }
        check_lt!(depth.wrapping_add(1));
        let new_root = self.alloc_internal();
        new_root.m().num_keys = 1;
        Self::set_key(new_root, 0, up_key);
        new_root.m().children[0] = self.root;
        new_root.m().children[1] = up_child;
        self.m().root = new_root.cast();
        pair::with_u1(inserted_ptr, true)
    }
}

#[cfg(feature = "unittests")]
impl KnaMap_2<u32, MockAvailableExpression, 4, 5> {
    #[inline]
    pub unsafe fn destructively_merge_with<MergeFunc: Copy>(
        &self,
        rhs: Ptr<Self>,
        merge: Ptr<MergeFunc>,
        keep_lhs_only: Ptr<NeverKeepLhsOnly>,
    ) where
        Self: CanSkipSharedRangeConstIterator<MergeFunc> + CanSkipSharedRangeU32<MergeFunc>,
        KnaMapDestructivelyMergeWithClosure<u32, MockAvailableExpression, 4, MergeFunc, NeverKeepLhsOnly>:
            CallWithValueU32,
    {
        // DCHECK_NE(this, &rhs);
        // DCHECK_EQ(pool->zone, rhs.pool->zone);
        if self.root.is_null() {
            return;
        }
        if rhs.root.is_null() {
            self.clear();
            return;
        }
        if self.is_shared_with(rhs)
            && <Self as CanSkipSharedRangeConstIterator<MergeFunc>>::can_skip_shared_range(
                self.begin(),
                self.end(),
                merge,
            )
        {
            return;
        }
        let mut rhs_it = rhs.begin();
        let mut rhs_end = rhs.end();
        let mut eval_entry = KnaMapDestructivelyMergeWithClosure::<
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
        let process_leaf = KnaMapDestructivelyMergeWithClosure_2::<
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
            rhs_it: rhs_it.p(),
            rhs_end: rhs_end.p(),
            eval_entry: eval_entry.p(),
            keep_lhs_only,
            _of: PhantomData,
        };
        if self.root.is_leaf {
            let mut leaf = self.root.cast::<LeafNode_2<u32, MockAvailableExpression, 4>>();
            let old_count = leaf.num_keys as usize;
            let write_idx = process_leaf.call(
                leaf.p(),
                leaf.ref_count == 1,
                move |l: Ptr<Ptr<LeafNode_2<u32, MockAvailableExpression, 4>>>| {
                    *l.m() = self.unshare_leaf(*l);
                    self.m().root = (*l).cast();
                },
            );
            if write_idx == old_count {
                return;
            }
            if write_idx == 0 {
                self.release(self.root);
                self.m().root = Ptr::null();
                self.m().size = 0;
                return;
            }
            leaf.m().num_keys = write_idx as u16;
            self.m().size = write_idx as u32;
            return;
        }
        rt::object!(old_leaves = SmallVectorLeafNode_5::construct());
        Self::collect_leaves(self.root, old_leaves);
        rt::object!(out_leaves = SmallVectorLeafNode_5::construct());
        let mut tree_detached = false;
        let mut leaf_idx: usize = 0;
        let ensure_detached = {
            let tree_detached = tree_detached.p();
            let leaf_idx = leaf_idx.p();
            move || {
                if *tree_detached {
                    return;
                }
                *tree_detached.m() = true;
                for l in rt::values(old_leaves.begin_mut(), old_leaves.end_mut()) {
                    Self::add_ref(l.cast());
                }
                self.release(self.root);
                self.m().root = Ptr::null();
                out_leaves.reserve(old_leaves.size());
                let mut j: usize = 0;
                while j < *leaf_idx {
                    out_leaves.push_back(*old_leaves.index_mut(j));
                    j += 1;
                }
            }
        };
        let mut new_total_size: usize = 0;
        while leaf_idx < old_leaves.size() {
            'next: {
                let mut leaf = *old_leaves.index_mut(leaf_idx);
                let old_count = leaf.num_keys as usize;
                let first_k = leaf.key(0);
                while rhs_it.ne(rhs_end.p()) && rhs_it.first < *first_k {
                    rhs_it.inc();
                }
                if rhs_it.ne(rhs_end.p())
                    && rhs_it.current_leaf() == leaf
                    && <Self as CanSkipSharedRangeU32<MergeFunc>>::can_skip_shared_range(
                        leaf.entries_mut(),
                        leaf.entries_mut().add(old_count),
                        merge,
                    )
                {
                    // DCHECK_EQ(rhs_it.current_index(), 0);
                    rhs_it.skip_current_leaf();
                    new_total_size = new_total_size.wrapping_add(old_count);
                    if tree_detached {
                        self.append_or_coalesce_leaf::<{ maglev_kna_map::MIN_KEYS }>(out_leaves, leaf);
                    }
                    break 'next;
                }
                let write_idx = process_leaf.call(
                    leaf.p(),
                    tree_detached && leaf.ref_count == 1,
                    move |l: Ptr<Ptr<LeafNode_2<u32, MockAvailableExpression, 4>>>| {
                        ensure_detached();
                        if (*l).ref_count > 1 {
                            *l.m() = self.unshare_leaf(*l);
                        }
                    },
                );
                if write_idx == 0 {
                    ensure_detached();
                    self.release(leaf.cast());
                    break 'next;
                }
                if write_idx < old_count {
                    leaf.m().num_keys = write_idx as u16;
                }
                new_total_size = new_total_size.wrapping_add(write_idx);
                if tree_detached {
                    self.append_or_coalesce_leaf::<{ maglev_kna_map::MIN_KEYS }>(out_leaves, leaf);
                }
            }
            leaf_idx = leaf_idx.wrapping_add(1);
        }
        if !tree_detached {
            return;
        }
        self.build_tree_from_leaves::<{ maglev_kna_map::MAX_CHILDREN }, { maglev_kna_map::MIN_KEYS }>(
            out_leaves,
            new_total_size,
        );
    }
}

#[cfg(feature = "v8")]
impl<Value: Copy> KnaMap<Ptr<ValueNode>, Value, 8, 9> {
    #[inline]
    pub unsafe fn destructively_merge_with<MergeFunc: Copy>(
        &self,
        rhs: Ptr<Self>,
        merge: Ptr<MergeFunc>,
        keep_lhs_only: Ptr<NeverKeepLhsOnly>,
    ) where
        SmallVector<Ptr<TreeNodeBase<Ptr<ValueNode>, Value>>, 64>: rt::Destroy,
        SmallVector<Ptr<LeafNode<Ptr<ValueNode>, Value>>, 64>: rt::Destroy,
        Self: Release<Ptr<ValueNode>, Value, 8>
            + CanSkipSharedRangeValueNode<
                KnaMapConstIterator<Ptr<ValueNode>, Value, 8, LeafNode<Ptr<ValueNode>, Value>, 9>,
                Ptr<MergeFunc>,
                true,
                false,
                MergeFunc,
            > + CanSkipSharedRangeValueNode<Ptr<pair<Ptr<ValueNode>, Value>>, Ptr<MergeFunc>, true, false, MergeFunc>,
        KnaMapDestructivelyMergeWithClosure_2<
            Ptr<ValueNode>,
            Value,
            8,
            MergeFunc,
            NeverKeepLhsOnly,
            LeafNode<Ptr<ValueNode>, Value>,
            MergeFunc,
            NeverKeepLhsOnly,
            9,
        >: Call_5<Value> + Call_5<Value>,
    {
        // DCHECK_NE(this, &rhs);
        // DCHECK_EQ(pool->zone, rhs.pool->zone);
        if self.root.is_null() {
            return;
        }
        if rhs.root.is_null() {
            self.clear();
            return;
        }
        if self.is_shared_with(rhs)
            && <Self as CanSkipSharedRangeValueNode<
                KnaMapConstIterator<Ptr<ValueNode>, Value, 8, LeafNode<Ptr<ValueNode>, Value>, 9>,
                Ptr<MergeFunc>,
                true,
                false,
                MergeFunc,
            >>::can_skip_shared_range(self.begin(), self.end(), merge)
        {
            return;
        }
        let mut rhs_it = rhs.begin();
        let mut rhs_end = rhs.end();
        let mut eval_entry =
            KnaMapDestructivelyMergeWithClosure::<Ptr<ValueNode>, Value, 8, MergeFunc, NeverKeepLhsOnly, MergeFunc> {
                merge,
                _of: PhantomData,
            };
        let process_leaf = KnaMapDestructivelyMergeWithClosure_2::<
            Ptr<ValueNode>,
            Value,
            8,
            MergeFunc,
            NeverKeepLhsOnly,
            LeafNode<Ptr<ValueNode>, Value>,
            MergeFunc,
            NeverKeepLhsOnly,
            9,
        > {
            rhs_it: rhs_it.p(),
            rhs_end: rhs_end.p(),
            eval_entry: eval_entry.p(),
            keep_lhs_only,
            _of: PhantomData,
        };
        if self.root.is_leaf {
            let mut leaf = self.root.cast::<LeafNode<Ptr<ValueNode>, Value>>();
            let old_count = leaf.num_keys as usize;
            let write_idx = <KnaMapDestructivelyMergeWithClosure_2<
                Ptr<ValueNode>,
                Value,
                8,
                MergeFunc,
                NeverKeepLhsOnly,
                LeafNode<Ptr<ValueNode>, Value>,
                MergeFunc,
                NeverKeepLhsOnly,
                9,
            > as Call_5<Value>>::call(
                &process_leaf,
                leaf.p(),
                leaf.ref_count == 1,
                move |l: Ptr<Ptr<LeafNode<Ptr<ValueNode>, Value>>>| {
                    *l.m() = self.unshare_leaf(*l);
                    self.m().root = (*l).cast();
                },
            );
            if write_idx == old_count {
                return;
            }
            if write_idx == 0 {
                self.release(self.root);
                self.m().root = Ptr::null();
                self.m().size = 0;
                return;
            }
            leaf.m().num_keys = write_idx as u16;
            self.m().size = write_idx as u32;
            return;
        }
        rt::object!(
            SmallVector<Ptr<LeafNode<Ptr<ValueNode>, Value>>, 64>,
            old_leaves = <SmallVector<Ptr<LeafNode<Ptr<ValueNode>, Value>>, 64>>::construct()
        );
        Self::collect_leaves(self.root, old_leaves);
        rt::object!(
            SmallVector<Ptr<LeafNode<Ptr<ValueNode>, Value>>, 64>,
            out_leaves = <SmallVector<Ptr<LeafNode<Ptr<ValueNode>, Value>>, 64>>::construct()
        );
        let mut tree_detached = false;
        let mut leaf_idx: usize = 0;
        let ensure_detached = {
            let tree_detached = tree_detached.p();
            let leaf_idx = leaf_idx.p();
            move || {
                if *tree_detached {
                    return;
                }
                *tree_detached.m() = true;
                for l in rt::values(old_leaves.begin_mut(), old_leaves.end_mut()) {
                    Self::add_ref(l.cast());
                }
                self.release(self.root);
                self.m().root = Ptr::null();
                out_leaves.reserve(old_leaves.size());
                let mut j: usize = 0;
                while j < *leaf_idx {
                    out_leaves.push_back(*old_leaves.index_mut(j));
                    j += 1;
                }
            }
        };
        let mut new_total_size: usize = 0;
        while leaf_idx < old_leaves.size() {
            'next: {
                let mut leaf = *old_leaves.index_mut(leaf_idx);
                let old_count = leaf.num_keys as usize;
                let first_k = leaf.key(0);
                while rhs_it.ne(rhs_end.p()) && rhs_it.arrow().first < *first_k {
                    rhs_it.inc();
                }
                if rhs_it.ne(rhs_end.p())
                    && rhs_it.current_leaf() == leaf
                    && <Self as CanSkipSharedRangeValueNode<
                        Ptr<pair<Ptr<ValueNode>, Value>>,
                        Ptr<MergeFunc>,
                        true,
                        false,
                        MergeFunc,
                    >>::can_skip_shared_range(
                        leaf.entries_mut(), leaf.entries_mut().add(old_count), merge
                    )
                {
                    // DCHECK_EQ(rhs_it.current_index(), 0);
                    rhs_it.skip_current_leaf();
                    new_total_size = new_total_size.wrapping_add(old_count);
                    if tree_detached {
                        self.append_or_coalesce_leaf(out_leaves, leaf);
                    }
                    break 'next;
                }
                let write_idx = <KnaMapDestructivelyMergeWithClosure_2<
                    Ptr<ValueNode>,
                    Value,
                    8,
                    MergeFunc,
                    NeverKeepLhsOnly,
                    LeafNode<Ptr<ValueNode>, Value>,
                    MergeFunc,
                    NeverKeepLhsOnly,
                    9,
                > as Call_5<Value>>::call(
                    &process_leaf,
                    leaf.p(),
                    tree_detached && leaf.ref_count == 1,
                    move |l: Ptr<Ptr<LeafNode<Ptr<ValueNode>, Value>>>| {
                        ensure_detached();
                        if (*l).ref_count > 1 {
                            *l.m() = self.unshare_leaf(*l);
                        }
                    },
                );
                if write_idx == 0 {
                    ensure_detached();
                    self.release(leaf.cast());
                    break 'next;
                }
                if write_idx < old_count {
                    leaf.m().num_keys = write_idx as u16;
                }
                new_total_size = new_total_size.wrapping_add(write_idx);
                if tree_detached {
                    self.append_or_coalesce_leaf(out_leaves, leaf);
                }
            }
            leaf_idx = leaf_idx.wrapping_add(1);
        }
        if !tree_detached {
            return;
        }
        self.build_tree_from_leaves::<{ MAX_CHILDREN }, { MIN_KEYS }>(out_leaves, new_total_size);
    }

    #[inline]
    pub unsafe fn find_child_index(
        node: Ptr<InternalNode<Ptr<ValueNode>, Value, 8, 9>>,
        k: Ptr<Ptr<ValueNode>>,
    ) -> usize {
        let mut i: usize = 0;
        let count = node.num_keys as usize;
        let keys = node.keys();
        while i < count && *k >= *keys.add(i) {
            i += 1;
        }
        i
    }

    #[inline]
    pub unsafe fn lower_bound(leaf: Ptr<LeafNode<Ptr<ValueNode>, Value>>, k: Ptr<Ptr<ValueNode>>) -> usize {
        let mut i: usize = 0;
        let count = leaf.num_keys as usize;
        let entries = leaf.entries();
        while i < count && entries.add(i).first < *k {
            i += 1;
        }
        i
    }

    #[inline]
    pub unsafe fn find_const_iterator(
        &self,
        k: Ptr<Ptr<ValueNode>>,
    ) -> KnaMapConstIterator<Ptr<ValueNode>, Value, 8, LeafNode<Ptr<ValueNode>, Value>, 9> {
        if self.root.is_null() {
            rt::local!(
                v = KnaMapConstIterator::<Ptr<ValueNode>, Value, 8, LeafNode<Ptr<ValueNode>, Value>, 9>::construct()
            );
            return *v;
        }
        let mut curr = self.root;
        while !curr.is_leaf {
            let internal = curr.cast::<InternalNode<Ptr<ValueNode>, Value, 8, 9>>();
            curr = *internal
                .children
                .p()
                .cast::<Ptr<TreeNodeBase<Ptr<ValueNode>, Value>>>()
                .add(Self::find_child_index(internal, k));
        }
        let leaf = curr.cast::<LeafNode<Ptr<ValueNode>, Value>>();
        let pos = Self::lower_bound(leaf, k);
        if pos < leaf.num_keys as usize && *leaf.key(pos) == *k {
            rt::local!(v = KnaMapConstIterator::<Ptr<ValueNode>, Value, 8, LeafNode<Ptr<ValueNode>, Value>, 9>::construct_with_leaf(leaf, pos as u16));
            return *v;
        }
        rt::local!(
            v = KnaMapConstIterator::<Ptr<ValueNode>, Value, 8, LeafNode<Ptr<ValueNode>, Value>, 9>::construct()
        );
        *v
    }

    #[inline]
    pub unsafe fn insert_impl(&self, k: Ptr<Ptr<ValueNode>>) -> pair<Ptr<pair<Ptr<ValueNode>, Value>>, bool>
    where
        pair<Ptr<ValueNode>, Value>: New<Ptr<ValueNode>, Ptr<Ptr<ValueNode>>>,
        Self: UnshareLeaf<Ptr<ValueNode>, Value, 8>,
    {
        if self.root.is_null() {
            let mut leaf = self.alloc_leaf();
            let res = Self::insert_into_non_full_leaf_leaf_node(leaf, 0, k);
            self.m().root = leaf.cast();
            self.m().size = 1;
            return pair::with_u1(res, true);
        }
        rt::local!(path, [PathEntry<Ptr<ValueNode>, Value, 8, 9>; MAX_DEPTH]);
        let mut depth: usize = 0;
        let mut curr = self.root;
        while !curr.is_leaf {
            let internal = curr.cast::<InternalNode<Ptr<ValueNode>, Value, 8, 9>>();
            let idx = Self::find_child_index(internal, k);
            // DCHECK_LT(depth, MAX_DEPTH);
            *path.cast::<PathEntry<Ptr<ValueNode>, Value, 8, 9>>().add(depth).m() =
                PathEntry::<Ptr<ValueNode>, Value, 8, 9> { parent: internal, child_idx: idx as u16, _of: PhantomData };
            depth = depth.wrapping_add(1);
            curr = *internal.children.p().cast::<Ptr<TreeNodeBase<Ptr<ValueNode>, Value>>>().add(idx);
        }
        let mut leaf = curr.cast::<LeafNode<Ptr<ValueNode>, Value>>();
        let pos = Self::lower_bound(leaf, k);
        leaf = self.unshare_path_to_leaf(path.cast(), depth, leaf);
        if pos < leaf.num_keys as usize && *leaf.key(pos) == *k {
            return pair::with_u1(leaf.entries_mut().add(pos), false);
        }
        self.m().size = self.size.wrapping_add(1);
        if leaf.num_keys < 8 {
            return pair::with_u1(Self::insert_into_non_full_leaf_leaf_node(leaf, pos, k), true);
        }
        // Split full leaf into `leaf` (left) and `right`.
        let right = self.alloc_leaf();
        let left_entries = leaf.entries_mut();
        let right_entries = right.entries_mut();
        let inserted_ptr: Ptr<pair<Ptr<ValueNode>, Value>> = if pos <= MIN_KEYS {
            for i in 0..MIN_KEYS {
                rt::new_at(right_entries.add(i), *left_entries.add(MIN_KEYS.wrapping_add(i)));
            }
            right.m().num_keys = MIN_KEYS as u16;
            leaf.m().num_keys = MIN_KEYS as u16;
            Self::insert_into_non_full_leaf_leaf_node(leaf, pos, k)
        } else {
            let split = MIN_KEYS + 1;
            let right_initial: usize = 8 - (MIN_KEYS + 1);
            for i in 0..right_initial {
                rt::new_at(right_entries.add(i), *left_entries.add(split.wrapping_add(i)));
            }
            leaf.m().num_keys = split as u16;
            right.m().num_keys = right_initial as u16;
            Self::insert_into_non_full_leaf_leaf_node(right, pos.wrapping_sub(split), k)
        };
        let mut up_key = *right.key(0);
        let mut up_child = right.cast::<TreeNodeBase<Ptr<ValueNode>, Value>>();
        let mut d = (depth as i32).wrapping_sub(1);
        while d >= 0 {
            {
                let parent = path.cast::<PathEntry<Ptr<ValueNode>, Value, 8, 9>>().offset(d as isize).parent;
                let idx = path.cast::<PathEntry<Ptr<ValueNode>, Value, 8, 9>>().offset(d as isize).child_idx as usize;
                let p_count = parent.num_keys as usize;
                if p_count < 8 {
                    let p_keys = parent.keys_mut();
                    let mut i = p_count;
                    while i > idx {
                        Self::set_key(parent, i, *p_keys.add(i - 1));
                        *parent
                            .children
                            .p()
                            .cast::<Ptr<TreeNodeBase<Ptr<ValueNode>, Value>>>()
                            .add(i.wrapping_add(1))
                            .m() = *parent.children.p().cast::<Ptr<TreeNodeBase<Ptr<ValueNode>, Value>>>().add(i);
                        i -= 1;
                    }
                    Self::set_key(parent, idx, up_key);
                    *parent.children.p().cast::<Ptr<TreeNodeBase<Ptr<ValueNode>, Value>>>().add(idx + 1).m() = up_child;
                    parent.m().num_keys = (p_count + 1) as u16;
                    return pair::with_u1(inserted_ptr, true);
                }
                // Split full InternalNode `parent`.
                rt::local!(tmp_keys_buf, rt::Align8<[i8; 72]>);
                let tmp_keys = launder::<Ptr<ValueNode>>((*tmp_keys_buf).0.p().cast());
                rt::local!(tmp_children, [Ptr<TreeNodeBase<Ptr<ValueNode>, Value>>; 10]);
                let p_keys = parent.keys_mut();
                for i in 0..idx {
                    rt::new_at(tmp_keys.add(i), *p_keys.add(i));
                    *tmp_children.cast::<Ptr<TreeNodeBase<Ptr<ValueNode>, Value>>>().add(i).m() =
                        *parent.children.p().cast::<Ptr<TreeNodeBase<Ptr<ValueNode>, Value>>>().add(i);
                }
                *tmp_children.cast::<Ptr<TreeNodeBase<Ptr<ValueNode>, Value>>>().add(idx).m() =
                    *parent.children.p().cast::<Ptr<TreeNodeBase<Ptr<ValueNode>, Value>>>().add(idx);
                rt::new_at(tmp_keys.add(idx), up_key);
                *tmp_children.cast::<Ptr<TreeNodeBase<Ptr<ValueNode>, Value>>>().add(idx + 1).m() = up_child;
                for i in idx..8 {
                    rt::new_at(tmp_keys.add(i + 1), *p_keys.add(i));
                    *tmp_children.cast::<Ptr<TreeNodeBase<Ptr<ValueNode>, Value>>>().add(i.wrapping_add(2)).m() =
                        *parent.children.p().cast::<Ptr<TreeNodeBase<Ptr<ValueNode>, Value>>>().add(i + 1);
                }
                parent.m().num_keys = MIN_KEYS as u16;
                for i in 0..MIN_KEYS {
                    Self::set_key(parent, i, *tmp_keys.add(i));
                    *parent.children.p().cast::<Ptr<TreeNodeBase<Ptr<ValueNode>, Value>>>().add(i).m() =
                        *tmp_children.cast::<Ptr<TreeNodeBase<Ptr<ValueNode>, Value>>>().add(i);
                }
                parent.m().children[MIN_KEYS] = tmp_children[MIN_KEYS];
                let right_internal = self.alloc_internal();
                right_internal.m().num_keys = MIN_KEYS as u16;
                for i in 0..MIN_KEYS {
                    Self::set_key(right_internal, i, *tmp_keys.add((MIN_KEYS + 1).wrapping_add(i)));
                    *right_internal.children.p().cast::<Ptr<TreeNodeBase<Ptr<ValueNode>, Value>>>().add(i).m() =
                        *tmp_children
                            .cast::<Ptr<TreeNodeBase<Ptr<ValueNode>, Value>>>()
                            .add((MIN_KEYS + 1).wrapping_add(i));
                }
                right_internal.m().children[MIN_KEYS] = tmp_children[8 + 1];
                up_key = *tmp_keys.add(MIN_KEYS);
                up_child = right_internal.cast();
            }
            d -= 1;
        }
        check_lt!(depth.wrapping_add(1));
        let new_root = self.alloc_internal();
        new_root.m().num_keys = 1;
        Self::set_key(new_root, 0, up_key);
        new_root.m().children[0] = self.root;
        new_root.m().children[1] = up_child;
        self.m().root = new_root.cast();
        pair::with_u1(inserted_ptr, true)
    }

    #[inline]
    pub unsafe fn insert_impl_2(
        &self,
        k: Ptr<Ptr<ValueNode>>,
        args: Ptr<Value>,
    ) -> pair<Ptr<pair<Ptr<ValueNode>, Value>>, bool>
    where
        pair<Ptr<ValueNode>, Value>: NewWithPiecewiseConstructT<Ptr<ValueNode>, Value, Ptr<Ptr<ValueNode>>, Ptr<Value>>,
        Ptr<Value>: ForwardAsTuple<Ptr<Value>>,
        Self: UnshareLeaf<Ptr<ValueNode>, Value, 8>,
    {
        if self.root.is_null() {
            let mut leaf = self.alloc_leaf();
            let res = Self::insert_into_non_full_leaf::<Ptr<Value>, Value>(leaf, 0, k, args);
            self.m().root = leaf.cast();
            self.m().size = 1;
            return pair::with_u1(res, true);
        }
        rt::local!(path, [PathEntry<Ptr<ValueNode>, Value, 8, 9>; MAX_DEPTH]);
        let mut depth: usize = 0;
        let mut curr = self.root;
        while !curr.is_leaf {
            let internal = curr.cast::<InternalNode<Ptr<ValueNode>, Value, 8, 9>>();
            let idx = Self::find_child_index(internal, k);
            // DCHECK_LT(depth, MAX_DEPTH);
            *path.cast::<PathEntry<Ptr<ValueNode>, Value, 8, 9>>().add(depth).m() =
                PathEntry::<Ptr<ValueNode>, Value, 8, 9> { parent: internal, child_idx: idx as u16, _of: PhantomData };
            depth = depth.wrapping_add(1);
            curr = *internal.children.p().cast::<Ptr<TreeNodeBase<Ptr<ValueNode>, Value>>>().add(idx);
        }
        let mut leaf = curr.cast::<LeafNode<Ptr<ValueNode>, Value>>();
        let pos = Self::lower_bound(leaf, k);
        leaf = self.unshare_path_to_leaf(path.cast(), depth, leaf);
        if pos < leaf.num_keys as usize && *leaf.key(pos) == *k {
            return pair::with_u1(leaf.entries_mut().add(pos), false);
        }
        self.m().size = self.size.wrapping_add(1);
        if leaf.num_keys < 8 {
            return pair::with_u1(Self::insert_into_non_full_leaf::<Ptr<Value>, Value>(leaf, pos, k, args), true);
        }
        // Split full leaf into `leaf` (left) and `right`.
        let right = self.alloc_leaf();
        let left_entries = leaf.entries_mut();
        let right_entries = right.entries_mut();
        let inserted_ptr: Ptr<pair<Ptr<ValueNode>, Value>> = if pos <= MIN_KEYS {
            for i in 0..MIN_KEYS {
                rt::new_at(right_entries.add(i), *left_entries.add(MIN_KEYS.wrapping_add(i)));
            }
            right.m().num_keys = MIN_KEYS as u16;
            leaf.m().num_keys = MIN_KEYS as u16;
            Self::insert_into_non_full_leaf::<Ptr<Value>, Value>(leaf, pos, k, args)
        } else {
            let split = MIN_KEYS + 1;
            let right_initial: usize = 8 - (MIN_KEYS + 1);
            for i in 0..right_initial {
                rt::new_at(right_entries.add(i), *left_entries.add(split.wrapping_add(i)));
            }
            leaf.m().num_keys = split as u16;
            right.m().num_keys = right_initial as u16;
            Self::insert_into_non_full_leaf::<Ptr<Value>, Value>(right, pos.wrapping_sub(split), k, args)
        };
        let mut up_key = *right.key(0);
        let mut up_child = right.cast::<TreeNodeBase<Ptr<ValueNode>, Value>>();
        let mut d = (depth as i32).wrapping_sub(1);
        while d >= 0 {
            {
                let parent = path.cast::<PathEntry<Ptr<ValueNode>, Value, 8, 9>>().offset(d as isize).parent;
                let idx = path.cast::<PathEntry<Ptr<ValueNode>, Value, 8, 9>>().offset(d as isize).child_idx as usize;
                let p_count = parent.num_keys as usize;
                if p_count < 8 {
                    let p_keys = parent.keys_mut();
                    let mut i = p_count;
                    while i > idx {
                        Self::set_key(parent, i, *p_keys.add(i - 1));
                        *parent
                            .children
                            .p()
                            .cast::<Ptr<TreeNodeBase<Ptr<ValueNode>, Value>>>()
                            .add(i.wrapping_add(1))
                            .m() = *parent.children.p().cast::<Ptr<TreeNodeBase<Ptr<ValueNode>, Value>>>().add(i);
                        i -= 1;
                    }
                    Self::set_key(parent, idx, up_key);
                    *parent.children.p().cast::<Ptr<TreeNodeBase<Ptr<ValueNode>, Value>>>().add(idx + 1).m() = up_child;
                    parent.m().num_keys = (p_count + 1) as u16;
                    return pair::with_u1(inserted_ptr, true);
                }
                // Split full InternalNode `parent`.
                rt::local!(tmp_keys_buf, rt::Align8<[i8; 72]>);
                let tmp_keys = launder::<Ptr<ValueNode>>((*tmp_keys_buf).0.p().cast());
                rt::local!(tmp_children, [Ptr<TreeNodeBase<Ptr<ValueNode>, Value>>; 10]);
                let p_keys = parent.keys_mut();
                for i in 0..idx {
                    rt::new_at(tmp_keys.add(i), *p_keys.add(i));
                    *tmp_children.cast::<Ptr<TreeNodeBase<Ptr<ValueNode>, Value>>>().add(i).m() =
                        *parent.children.p().cast::<Ptr<TreeNodeBase<Ptr<ValueNode>, Value>>>().add(i);
                }
                *tmp_children.cast::<Ptr<TreeNodeBase<Ptr<ValueNode>, Value>>>().add(idx).m() =
                    *parent.children.p().cast::<Ptr<TreeNodeBase<Ptr<ValueNode>, Value>>>().add(idx);
                rt::new_at(tmp_keys.add(idx), up_key);
                *tmp_children.cast::<Ptr<TreeNodeBase<Ptr<ValueNode>, Value>>>().add(idx + 1).m() = up_child;
                for i in idx..8 {
                    rt::new_at(tmp_keys.add(i + 1), *p_keys.add(i));
                    *tmp_children.cast::<Ptr<TreeNodeBase<Ptr<ValueNode>, Value>>>().add(i.wrapping_add(2)).m() =
                        *parent.children.p().cast::<Ptr<TreeNodeBase<Ptr<ValueNode>, Value>>>().add(i + 1);
                }
                parent.m().num_keys = MIN_KEYS as u16;
                for i in 0..MIN_KEYS {
                    Self::set_key(parent, i, *tmp_keys.add(i));
                    *parent.children.p().cast::<Ptr<TreeNodeBase<Ptr<ValueNode>, Value>>>().add(i).m() =
                        *tmp_children.cast::<Ptr<TreeNodeBase<Ptr<ValueNode>, Value>>>().add(i);
                }
                parent.m().children[MIN_KEYS] = tmp_children[MIN_KEYS];
                let right_internal = self.alloc_internal();
                right_internal.m().num_keys = MIN_KEYS as u16;
                for i in 0..MIN_KEYS {
                    Self::set_key(right_internal, i, *tmp_keys.add((MIN_KEYS + 1).wrapping_add(i)));
                    *right_internal.children.p().cast::<Ptr<TreeNodeBase<Ptr<ValueNode>, Value>>>().add(i).m() =
                        *tmp_children
                            .cast::<Ptr<TreeNodeBase<Ptr<ValueNode>, Value>>>()
                            .add((MIN_KEYS + 1).wrapping_add(i));
                }
                right_internal.m().children[MIN_KEYS] = tmp_children[8 + 1];
                up_key = *tmp_keys.add(MIN_KEYS);
                up_child = right_internal.cast();
            }
            d -= 1;
        }
        check_lt!(depth.wrapping_add(1));
        let new_root = self.alloc_internal();
        new_root.m().num_keys = 1;
        Self::set_key(new_root, 0, up_key);
        new_root.m().children[0] = self.root;
        new_root.m().children[1] = up_child;
        self.m().root = new_root.cast();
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
    pub keep_lhs_only: Ptr<T>,
    pub _of: PhantomData<(Key, Value, MergeFunc, KeepLhsOnlyFunc)>,
}

#[cfg(feature = "unittests")]
impl<const MAX_KEYS: usize, const N: usize>
    KnaMapDestructivelyMergeWithClosure_3<
        i32,
        i32,
        MAX_KEYS,
        KnaMapTestRunRandomizedDifferentialAgainstStdMapClosure<KnaMap_2<i32, i32, MAX_KEYS, N>>,
        KnaMapTestRunRandomizedDifferentialAgainstStdMapClosure_2<KnaMap_2<i32, i32, MAX_KEYS, N>>,
    >
{
    #[inline]
    pub unsafe fn call(&self, k: Ptr<i32>, v: Ptr<i32>) -> bool { !self.keep_lhs_only.call(k, v) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct KnaMapDestructivelyMergeWithClosure<
    Key,
    Value,
    const MAX_KEYS: usize,
    MergeFunc,
    KeepLhsOnlyFunc,
    T = MergeFunc,
> {
    pub merge: Ptr<T>,
    pub _of: PhantomData<(Key, Value, MergeFunc, KeepLhsOnlyFunc)>,
}

#[cfg(feature = "unittests")]
impl<const MAX_KEYS: usize, const N: usize>
    KnaMapDestructivelyMergeWithClosure<
        i32,
        i32,
        MAX_KEYS,
        KnaMapTestRunRandomizedDifferentialAgainstStdMapClosure_3<KnaMap_2<i32, i32, MAX_KEYS, N>>,
        NeverKeepLhsOnly,
    >
{
    #[inline]
    pub unsafe fn call(&self, k: Ptr<i32>, lhs_val: Ptr<i32>, rhs_val: Ptr<i32>) -> bool {
        let keep_value = self.merge.call(k, lhs_val, rhs_val);
        keep_value
    }
}

#[cfg(feature = "unittests")]
impl<const MAX_KEYS: usize, const N: usize>
    KnaMapDestructivelyMergeWithClosure<
        i32,
        i32,
        MAX_KEYS,
        KnaMapTestRunRandomizedDifferentialAgainstStdMapClosure<KnaMap_2<i32, i32, MAX_KEYS, N>>,
        KnaMapTestRunRandomizedDifferentialAgainstStdMapClosure_2<KnaMap_2<i32, i32, MAX_KEYS, N>>,
    >
{
    #[inline]
    pub unsafe fn call(&self, k: Ptr<i32>, lhs_val: Ptr<i32>, rhs_val: i32) -> bool {
        let keep_value = self.merge.call(k, lhs_val, rhs_val);
        keep_value
    }
}

#[cfg(feature = "v8")]
impl<Key: Copy> KnaMapDestructivelyMergeWithClosure<Key, Ptr<ValueNode>, 8, DefaultMergeFunc, NeverKeepLhsOnly> {
    #[inline]
    pub unsafe fn call(&self, k: Ptr<Key>, lhs_val: Ptr<Ptr<ValueNode>>, rhs_val: Ptr<ValueNode>) -> bool {
        let mut keep_value = self.merge.call(k, *lhs_val, rhs_val);
        if !keep_value && !(*lhs_val).is_null() && !rhs_val.is_null() {
            let l = (*lhs_val).unwrap_identities_mut();
            let r = rhs_val.unwrap_identities_mut();
            if l != *lhs_val || r != rhs_val {
                *lhs_val.m() = l;
                keep_value = self.merge.call(k, *lhs_val, r);
            }
        }
        keep_value
    }
}

#[cfg(feature = "v8")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct KnaMapDestructivelyMergeWithClosure_2<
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
    pub rhs_it: Ptr<KnaMapConstIterator<Key, Value, MAX_KEYS, T, N>>,
    pub rhs_end: Ptr<KnaMapConstIterator<Key, Value, MAX_KEYS, T, N>>,
    pub eval_entry: Ptr<KnaMapDestructivelyMergeWithClosure<Key, Value, MAX_KEYS, MergeFunc, KeepLhsOnlyFunc, U>>,
    pub keep_lhs_only: Ptr<V>,
    pub _of: PhantomData<(Value, MergeFunc, KeepLhsOnlyFunc)>,
}

#[cfg(feature = "unittests")]
impl<const MAX_KEYS: usize, const N: usize>
    KnaMapDestructivelyMergeWithClosure_2<
        i32,
        i32,
        MAX_KEYS,
        KnaMapTestRunRandomizedDifferentialAgainstStdMapClosure_3<KnaMap_2<i32, i32, MAX_KEYS, N>>,
        NeverKeepLhsOnly,
        LeafNode_2<i32, i32, MAX_KEYS>,
        KnaMapTestRunRandomizedDifferentialAgainstStdMapClosure_3<KnaMap_2<i32, i32, MAX_KEYS, N>>,
        NeverKeepLhsOnly,
        N,
    >
{
    #[inline]
    pub unsafe fn call(
        &self,
        leaf: Ptr<Ptr<LeafNode_2<i32, i32, MAX_KEYS>>>,
        mut unshared: bool,
        unshare_fn: impl Fn(Ptr<Ptr<LeafNode_2<i32, i32, MAX_KEYS>>>) + Copy,
    ) -> usize {
        let old_count = (*leaf).num_keys as usize;
        let mut write_idx: usize = 0;
        for i in 0..old_count {
            let k = (*leaf).key(i);
            while (*self.rhs_it).ne(self.rhs_end) && self.rhs_it.arrow().first < *k {
                self.rhs_it.inc();
            }
            let has_rhs = (*self.rhs_it).ne(self.rhs_end) && self.rhs_it.arrow().first == *k;
            let rhs_val_ptr: Ptr<i32> = if has_rhs { self.rhs_it.arrow().second.p() } else { Ptr::null() };
            if has_rhs {
                self.rhs_it.inc();
            }
            if !has_rhs {
                continue;
            }
            if !unshared {
                let mut temp_val = *(*leaf).value(i);
                let keep: bool = if has_rhs {
                    self.eval_entry.call(k, temp_val.p(), rhs_val_ptr)
                } else {
                    self.keep_lhs_only.call(k, temp_val.p())
                };
                if !keep {
                    continue;
                }
                if write_idx == i && KnaMap_2::<i32, i32, MAX_KEYS, N>::value_equals(temp_val, *(*leaf).value(i)) {
                    write_idx += 1;
                    continue;
                }
                unshare_fn(leaf);
                unshared = true;
                if write_idx != i {
                    (*leaf).entries_mut().add(write_idx).m().first = *(*leaf).key(i);
                }
                *(*leaf)
                    .value({
                        let v = write_idx;
                        write_idx = v.wrapping_add(1);
                        v
                    })
                    .m() = temp_val;
                continue;
            }
            let keep: bool = if has_rhs {
                self.eval_entry.call(k, (*leaf).value(i), rhs_val_ptr)
            } else {
                self.keep_lhs_only.call(k, (*leaf).value(i))
            };
            if keep {
                if write_idx != i {
                    (*leaf).entries_mut().add(write_idx).assign_move((*leaf).entries_mut().add(i));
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
impl<const MAX_KEYS: usize, const N: usize>
    KnaMapDestructivelyMergeWithClosure_2<
        i32,
        i32,
        MAX_KEYS,
        KnaMapTestRunRandomizedDifferentialAgainstStdMapClosure<KnaMap_2<i32, i32, MAX_KEYS, N>>,
        KnaMapTestRunRandomizedDifferentialAgainstStdMapClosure_2<KnaMap_2<i32, i32, MAX_KEYS, N>>,
        LeafNode_2<i32, i32, MAX_KEYS>,
        KnaMapTestRunRandomizedDifferentialAgainstStdMapClosure<KnaMap_2<i32, i32, MAX_KEYS, N>>,
        KnaMapTestRunRandomizedDifferentialAgainstStdMapClosure_2<KnaMap_2<i32, i32, MAX_KEYS, N>>,
        N,
    >
{
    #[inline]
    pub unsafe fn call(
        &self,
        leaf: Ptr<Ptr<LeafNode_2<i32, i32, MAX_KEYS>>>,
        mut unshared: bool,
        unshare_fn: impl Fn(Ptr<Ptr<LeafNode_2<i32, i32, MAX_KEYS>>>) + Copy,
    ) -> usize {
        let old_count = (*leaf).num_keys as usize;
        let mut write_idx: usize = 0;
        for i in 0..old_count {
            let k = (*leaf).key(i);
            while (*self.rhs_it).ne(self.rhs_end) && self.rhs_it.arrow().first < *k {
                self.rhs_it.inc();
            }
            let has_rhs = (*self.rhs_it).ne(self.rhs_end) && self.rhs_it.arrow().first == *k;
            let rhs_val_ptr: Ptr<i32> = if has_rhs { self.rhs_it.arrow().second.p() } else { Ptr::null() };
            if has_rhs {
                self.rhs_it.inc();
            }
            if !unshared {
                let mut temp_val = *(*leaf).value(i);
                let keep: bool = if has_rhs {
                    self.eval_entry.call(k, temp_val.p(), *rhs_val_ptr)
                } else {
                    self.keep_lhs_only.call(k, temp_val.p())
                };
                if !keep {
                    continue;
                }
                if write_idx == i && KnaMap_2::<i32, i32, MAX_KEYS, N>::value_equals(temp_val, *(*leaf).value(i)) {
                    write_idx += 1;
                    continue;
                }
                unshare_fn(leaf);
                unshared = true;
                if write_idx != i {
                    (*leaf).entries_mut().add(write_idx).m().first = *(*leaf).key(i);
                }
                *(*leaf)
                    .value({
                        let v = write_idx;
                        write_idx = v.wrapping_add(1);
                        v
                    })
                    .m() = temp_val;
                continue;
            }
            let keep: bool = if has_rhs {
                self.eval_entry.call(k, (*leaf).value(i), *rhs_val_ptr)
            } else {
                self.keep_lhs_only.call(k, (*leaf).value(i))
            };
            if keep {
                if write_idx != i {
                    (*leaf).entries_mut().add(write_idx).assign_move((*leaf).entries_mut().add(i));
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
        &self,
        leaf: Ptr<Ptr<LeafNode_2<i32, i32, 4>>>,
        mut unshared: bool,
        unshare_fn: impl Fn(Ptr<Ptr<LeafNode_2<i32, i32, 4>>>) + Copy,
    ) -> usize {
        let old_count = (*leaf).num_keys as usize;
        let mut write_idx: usize = 0;
        for i in 0..old_count {
            let k = (*leaf).key(i);
            while (*self.rhs_it).ne(self.rhs_end) && self.rhs_it.first < *k {
                self.rhs_it.inc();
            }
            let has_rhs = (*self.rhs_it).ne(self.rhs_end) && self.rhs_it.first == *k;
            let rhs_val_ptr: Ptr<i32> = if has_rhs { self.rhs_it.second.p() } else { Ptr::null() };
            if has_rhs {
                self.rhs_it.inc();
            }
            if !has_rhs {
                continue;
            }
            if !unshared {
                let mut temp_val = *(*leaf).value(i);
                let keep: bool = if has_rhs {
                    self.eval_entry.call(k, temp_val, *rhs_val_ptr)
                } else {
                    self.keep_lhs_only.call(k, temp_val.p())
                };
                if !keep {
                    continue;
                }
                if write_idx == i && KnaMap_2::<i32, i32, 4, 5>::value_equals(temp_val, *(*leaf).value(i)) {
                    write_idx += 1;
                    continue;
                }
                unshare_fn(leaf);
                unshared = true;
                if write_idx != i {
                    (*leaf).entries_mut().add(write_idx).m().first = *(*leaf).key(i);
                }
                *(*leaf)
                    .value({
                        let v = write_idx;
                        write_idx = v.wrapping_add(1);
                        v
                    })
                    .m() = temp_val;
                continue;
            }
            let keep: bool = if has_rhs {
                self.eval_entry.call(k, *(*leaf).value(i), *rhs_val_ptr)
            } else {
                self.keep_lhs_only.call(k, (*leaf).value(i))
            };
            if keep {
                if write_idx != i {
                    (*leaf).entries_mut().add(write_idx).assign_move((*leaf).entries_mut().add(i));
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
        &self,
        leaf: Ptr<Ptr<LeafNode_2<i32, MockNodeInfo, 4>>>,
        mut unshared: bool,
        unshare_fn: impl Fn(Ptr<Ptr<LeafNode_2<i32, MockNodeInfo, 4>>>) + Copy,
    ) -> usize {
        let old_count = (*leaf).num_keys as usize;
        let mut write_idx: usize = 0;
        for i in 0..old_count {
            let k = (*leaf).key(i);
            while (*self.rhs_it).ne(self.rhs_end) && self.rhs_it.first < *k {
                self.rhs_it.inc();
            }
            let has_rhs = (*self.rhs_it).ne(self.rhs_end) && self.rhs_it.first == *k;
            let rhs_val_ptr: Ptr<MockNodeInfo> = if has_rhs { self.rhs_it.second.p() } else { Ptr::null() };
            if has_rhs {
                self.rhs_it.inc();
            }
            if !has_rhs {
                continue;
            }
            if !unshared {
                let mut temp_val = *(*leaf).value(i);
                let keep: bool = if has_rhs {
                    self.eval_entry.call(k, temp_val.p(), rhs_val_ptr)
                } else {
                    self.keep_lhs_only.call(k, temp_val.p())
                };
                if !keep {
                    continue;
                }
                if write_idx == i && KnaMap_2::<i32, MockNodeInfo, 4, 5>::value_equals(temp_val, *(*leaf).value(i)) {
                    write_idx += 1;
                    continue;
                }
                unshare_fn(leaf);
                unshared = true;
                if write_idx != i {
                    (*leaf).entries_mut().add(write_idx).m().first = *(*leaf).key(i);
                }
                (*leaf).value(write_idx).assign_move(temp_val.p());
                write_idx = write_idx.wrapping_add(1);
                continue;
            }
            let keep: bool = if has_rhs {
                self.eval_entry.call(k, (*leaf).value(i), rhs_val_ptr)
            } else {
                self.keep_lhs_only.call(k, (*leaf).value(i))
            };
            if keep {
                if write_idx != i {
                    (*leaf).entries_mut().add(write_idx).assign_move((*leaf).entries_mut().add(i));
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
        &self,
        leaf: Ptr<Ptr<LeafNode_2<i32, MockNodeInfo, 4>>>,
        mut unshared: bool,
        unshare_fn: impl Fn(Ptr<Ptr<LeafNode_2<i32, MockNodeInfo, 4>>>) + Copy,
    ) -> usize {
        let old_count = (*leaf).num_keys as usize;
        let mut write_idx: usize = 0;
        for i in 0..old_count {
            let k = (*leaf).key(i);
            while (*self.rhs_it).ne(self.rhs_end) && self.rhs_it.first < *k {
                self.rhs_it.inc();
            }
            let has_rhs = (*self.rhs_it).ne(self.rhs_end) && self.rhs_it.first == *k;
            let rhs_val_ptr: Ptr<MockNodeInfo> = if has_rhs { self.rhs_it.second.p() } else { Ptr::null() };
            if has_rhs {
                self.rhs_it.inc();
            }
            if !has_rhs {
                continue;
            }
            if !unshared {
                let mut temp_val = *(*leaf).value(i);
                let keep: bool = if has_rhs {
                    self.eval_entry.call(k, temp_val, rhs_val_ptr)
                } else {
                    self.keep_lhs_only.call(k, temp_val.p())
                };
                if !keep {
                    continue;
                }
                if write_idx == i && KnaMap_2::<i32, MockNodeInfo, 4, 5>::value_equals(temp_val, *(*leaf).value(i)) {
                    write_idx += 1;
                    continue;
                }
                unshare_fn(leaf);
                unshared = true;
                if write_idx != i {
                    (*leaf).entries_mut().add(write_idx).m().first = *(*leaf).key(i);
                }
                (*leaf).value(write_idx).assign_move(temp_val.p());
                write_idx = write_idx.wrapping_add(1);
                continue;
            }
            let keep: bool = if has_rhs {
                self.eval_entry.call(k, *(*leaf).value(i), rhs_val_ptr)
            } else {
                self.keep_lhs_only.call(k, (*leaf).value(i))
            };
            if keep {
                if write_idx != i {
                    (*leaf).entries_mut().add(write_idx).assign_move((*leaf).entries_mut().add(i));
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
        &self,
        leaf: Ptr<Ptr<LeafNodeI32>>,
        mut unshared: bool,
        unshare_fn: impl Fn(Ptr<Ptr<LeafNodeI32>>) + Copy,
    ) -> usize {
        let old_count = (*leaf).num_keys as usize;
        let mut write_idx: usize = 0;
        for i in 0..old_count {
            let k = (*leaf).key(i);
            while (*self.rhs_it).ne(self.rhs_end) && self.rhs_it.first < *k {
                self.rhs_it.inc();
            }
            let has_rhs = (*self.rhs_it).ne(self.rhs_end) && self.rhs_it.first == *k;
            let rhs_val_ptr: Ptr<KnaMap_2<i32, i32, 4, 5>> = if has_rhs { self.rhs_it.second.p() } else { Ptr::null() };
            if has_rhs {
                self.rhs_it.inc();
            }
            if !has_rhs {
                continue;
            }
            if !unshared {
                // `clear_loaded_properties_for_key` clears an inner map in place
                // without erasing the outer entry, while `merge_loaded_properties`
                // returns `!lhs.empty()` to prune empty inner maps during merge.
                if has_rhs && (*leaf).value(i).is_shared_with(rhs_val_ptr) && !(*leaf).value(i).empty() {
                    if write_idx != i {
                        unshare_fn(leaf);
                        unshared = true;
                        (*leaf).entries_mut().add(write_idx).assign_move_i32((*leaf).entries_mut().add(i));
                    }
                    write_idx = write_idx.wrapping_add(1);
                    continue;
                }
                rt::scoped!(KnaMap_2<i32, i32, 4, 5>, temp_val = KnaMap_2::new_copy((*leaf).value(i)));
                let keep: bool = if has_rhs {
                    self.eval_entry.call(k, temp_val.p(), rhs_val_ptr)
                } else {
                    self.keep_lhs_only.call(k, temp_val.p())
                };
                if !keep {
                    continue;
                }
                if write_idx == i && KnaMapI32::value_equals(temp_val.p(), (*leaf).value(i)) {
                    write_idx += 1;
                    continue;
                }
                unshare_fn(leaf);
                unshared = true;
                if write_idx != i {
                    (*leaf).entries_mut().add(write_idx).m().first = *(*leaf).key(i);
                }
                (*leaf).value(write_idx).assign_move(temp_val.p());
                write_idx = write_idx.wrapping_add(1);
                continue;
            }
            let keep: bool = if has_rhs {
                self.eval_entry.call(k, (*leaf).value(i), rhs_val_ptr)
            } else {
                self.keep_lhs_only.call(k, (*leaf).value(i))
            };
            if keep {
                if write_idx != i {
                    (*leaf).entries_mut().add(write_idx).assign_move_i32((*leaf).entries_mut().add(i));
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
        &self,
        leaf: Ptr<Ptr<LeafNode<pair<Ptr<ValueNode>, Ptr<ValueNode>>, Ptr<ValueNode>>>>,
        mut unshared: bool,
        unshare_fn: impl Fn(Ptr<Ptr<LeafNode<pair<Ptr<ValueNode>, Ptr<ValueNode>>, Ptr<ValueNode>>>>) + Copy,
    ) -> usize {
        let old_count = (*leaf).num_keys as usize;
        let mut write_idx: usize = 0;
        for i in 0..old_count {
            let k = (*leaf).key(i);
            while (*self.rhs_it).ne(self.rhs_end)
                && lt_strong_ordering_2(cmp(self.rhs_it.first, *k), CmpUnspecifiedParam { _empty: 0 })
            {
                self.rhs_it.inc();
            }
            let has_rhs = (*self.rhs_it).ne(self.rhs_end) && eq(self.rhs_it.first, *k);
            let rhs_val_ptr: Ptr<Ptr<ValueNode>> = if has_rhs { self.rhs_it.second.p() } else { Ptr::null() };
            if has_rhs {
                self.rhs_it.inc();
            }
            if !has_rhs {
                continue;
            }
            if !unshared {
                let mut temp_val = *(*leaf).value(i);
                let keep: bool = if has_rhs {
                    self.eval_entry.call(k, temp_val.p(), *rhs_val_ptr)
                } else {
                    self.keep_lhs_only.call(k, temp_val.p())
                };
                if !keep {
                    continue;
                }
                if write_idx == i && KnaMapValueNodePair::value_equals(temp_val, *(*leaf).value(i)) {
                    write_idx += 1;
                    continue;
                }
                unshare_fn(leaf);
                unshared = true;
                if write_idx != i {
                    (*leaf).entries_mut().add(write_idx).first.assign((*leaf).key(i));
                }
                *(*leaf)
                    .value({
                        let v = write_idx;
                        write_idx = v.wrapping_add(1);
                        v
                    })
                    .m() = temp_val;
                continue;
            }
            let keep: bool = if has_rhs {
                self.eval_entry.call(k, (*leaf).value(i), *rhs_val_ptr)
            } else {
                self.keep_lhs_only.call(k, (*leaf).value(i))
            };
            if keep {
                if write_idx != i {
                    (*leaf).entries_mut().add(write_idx).assign_move_value_node_pair((*leaf).entries_mut().add(i));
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
    KnaMapDestructivelyMergeWithClosure_2<
        tuple_3<Ptr<ValueNode>>,
        Ptr<ValueNode>,
        8,
        MergeFunc,
        NeverKeepLhsOnly,
        LeafNode<tuple_3<Ptr<ValueNode>>, Ptr<ValueNode>>,
        MergeFunc,
        NeverKeepLhsOnly,
        9,
    >
{
    #[inline]
    pub unsafe fn call(
        &self,
        leaf: Ptr<Ptr<LeafNode<tuple_3<Ptr<ValueNode>>, Ptr<ValueNode>>>>,
        mut unshared: bool,
        unshare_fn: impl Fn(Ptr<Ptr<LeafNode<tuple_3<Ptr<ValueNode>>, Ptr<ValueNode>>>>) + Copy,
    ) -> usize
    where
        KnaMapDestructivelyMergeWithClosure<tuple_3<Ptr<ValueNode>>, Ptr<ValueNode>, 8, MergeFunc, NeverKeepLhsOnly>:
            CallWithValueValueNode,
    {
        let old_count = (*leaf).num_keys as usize;
        let mut write_idx: usize = 0;
        for i in 0..old_count {
            let k = (*leaf).key(i);
            while (*self.rhs_it).ne(self.rhs_end)
                && lt_strong_ordering_2(cmp_value_node(self.rhs_it.first.p(), k), CmpUnspecifiedParam { _empty: 0 })
            {
                self.rhs_it.inc();
            }
            let has_rhs = (*self.rhs_it).ne(self.rhs_end) && eq_value_node(self.rhs_it.first.p(), k);
            let rhs_val_ptr: Ptr<Ptr<ValueNode>> = if has_rhs { self.rhs_it.second.p() } else { Ptr::null() };
            if has_rhs {
                self.rhs_it.inc();
            }
            if !has_rhs {
                continue;
            }
            if !unshared {
                let mut temp_val = *(*leaf).value(i);
                let keep: bool = if has_rhs {
                    <KnaMapDestructivelyMergeWithClosure<
                        tuple_3<Ptr<ValueNode>>,
                        Ptr<ValueNode>,
                        8,
                        MergeFunc,
                        NeverKeepLhsOnly,
                    > as CallWithValueValueNode>::call(
                        &self.eval_entry, k, temp_val.p(), rhs_val_ptr
                    )
                } else {
                    self.keep_lhs_only.call(k, temp_val.p())
                };
                if !keep {
                    continue;
                }
                if write_idx == i && KnaMapValueNodeTuple::value_equals(temp_val, *(*leaf).value(i)) {
                    write_idx += 1;
                    continue;
                }
                unshare_fn(leaf);
                unshared = true;
                if write_idx != i {
                    (*leaf).entries_mut().add(write_idx).first.assign((*leaf).key(i));
                }
                *(*leaf)
                    .value({
                        let v = write_idx;
                        write_idx = v.wrapping_add(1);
                        v
                    })
                    .m() = temp_val;
                continue;
            }
            let keep: bool = if has_rhs {
                <KnaMapDestructivelyMergeWithClosure<
                    tuple_3<Ptr<ValueNode>>,
                    Ptr<ValueNode>,
                    8,
                    MergeFunc,
                    NeverKeepLhsOnly,
                > as CallWithValueValueNode>::call(&self.eval_entry, k, (*leaf).value(i), rhs_val_ptr)
            } else {
                self.keep_lhs_only.call(k, (*leaf).value(i))
            };
            if keep {
                if write_idx != i {
                    (*leaf).entries_mut().add(write_idx).assign_move_value_node_tuple((*leaf).entries_mut().add(i));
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
        &self,
        leaf: Ptr<Ptr<LeafNode<tuple_3<Ptr<ValueNode>>, Ptr<ValueNode>>>>,
        mut unshared: bool,
        unshare_fn: impl Fn(Ptr<Ptr<LeafNode<tuple_3<Ptr<ValueNode>>, Ptr<ValueNode>>>>) + Copy,
    ) -> usize {
        let old_count = (*leaf).num_keys as usize;
        let mut write_idx: usize = 0;
        for i in 0..old_count {
            let k = (*leaf).key(i);
            while (*self.rhs_it).ne(self.rhs_end)
                && lt_strong_ordering_2(cmp_value_node(self.rhs_it.first.p(), k), CmpUnspecifiedParam { _empty: 0 })
            {
                self.rhs_it.inc();
            }
            let has_rhs = (*self.rhs_it).ne(self.rhs_end) && eq_value_node(self.rhs_it.first.p(), k);
            let rhs_val_ptr: Ptr<Ptr<ValueNode>> = if has_rhs { self.rhs_it.second.p() } else { Ptr::null() };
            if has_rhs {
                self.rhs_it.inc();
            }
            if !has_rhs {
                continue;
            }
            if !unshared {
                let mut temp_val = *(*leaf).value(i);
                let keep: bool = if has_rhs {
                    self.eval_entry.call(k, temp_val.p(), *rhs_val_ptr)
                } else {
                    self.keep_lhs_only.call(k, temp_val.p())
                };
                if !keep {
                    continue;
                }
                if write_idx == i && KnaMapValueNodeTuple::value_equals(temp_val, *(*leaf).value(i)) {
                    write_idx += 1;
                    continue;
                }
                unshare_fn(leaf);
                unshared = true;
                if write_idx != i {
                    (*leaf).entries_mut().add(write_idx).first.assign((*leaf).key(i));
                }
                *(*leaf)
                    .value({
                        let v = write_idx;
                        write_idx = v.wrapping_add(1);
                        v
                    })
                    .m() = temp_val;
                continue;
            }
            let keep: bool = if has_rhs {
                self.eval_entry.call(k, (*leaf).value(i), *rhs_val_ptr)
            } else {
                self.keep_lhs_only.call(k, (*leaf).value(i))
            };
            if keep {
                if write_idx != i {
                    (*leaf).entries_mut().add(write_idx).assign_move_value_node_tuple((*leaf).entries_mut().add(i));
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
    KnaMapDestructivelyMergeWithClosure_2<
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
        &self,
        leaf: Ptr<Ptr<LeafNode_2<u32, MockAvailableExpression, 4>>>,
        mut unshared: bool,
        unshare_fn: impl Fn(Ptr<Ptr<LeafNode_2<u32, MockAvailableExpression, 4>>>) + Copy,
    ) -> usize
    where
        KnaMapDestructivelyMergeWithClosure<u32, MockAvailableExpression, 4, MergeFunc, NeverKeepLhsOnly>:
            CallWithValueU32,
    {
        let old_count = (*leaf).num_keys as usize;
        let mut write_idx: usize = 0;
        for i in 0..old_count {
            let k = (*leaf).key(i);
            while (*self.rhs_it).ne(self.rhs_end) && self.rhs_it.first < *k {
                self.rhs_it.inc();
            }
            let has_rhs = (*self.rhs_it).ne(self.rhs_end) && self.rhs_it.first == *k;
            let rhs_val_ptr: Ptr<MockAvailableExpression> = if has_rhs { self.rhs_it.second.p() } else { Ptr::null() };
            if has_rhs {
                self.rhs_it.inc();
            }
            if !has_rhs {
                continue;
            }
            if !unshared {
                let mut temp_val = *(*leaf).value(i);
                let keep: bool = if has_rhs {
                    <KnaMapDestructivelyMergeWithClosure<u32, MockAvailableExpression, 4, MergeFunc, NeverKeepLhsOnly> as CallWithValueU32>::call(&self.eval_entry, k, temp_val, *rhs_val_ptr)
                } else {
                    self.keep_lhs_only.call(k, temp_val.p())
                };
                if !keep {
                    continue;
                }
                if write_idx == i
                    && KnaMap_2::<u32, MockAvailableExpression, 4, 5>::value_equals(temp_val, *(*leaf).value(i))
                {
                    write_idx += 1;
                    continue;
                }
                unshare_fn(leaf);
                unshared = true;
                if write_idx != i {
                    (*leaf).entries_mut().add(write_idx).m().first = *(*leaf).key(i);
                }
                *(*leaf).value(write_idx).m() = temp_val;
                write_idx = write_idx.wrapping_add(1);
                continue;
            }
            let keep: bool = if has_rhs {
                <KnaMapDestructivelyMergeWithClosure<u32, MockAvailableExpression, 4, MergeFunc, NeverKeepLhsOnly> as CallWithValueU32>::call(&self.eval_entry, k, *(*leaf).value(i), *rhs_val_ptr)
            } else {
                self.keep_lhs_only.call(k, (*leaf).value(i))
            };
            if keep {
                if write_idx != i {
                    (*leaf).entries_mut().add(write_idx).assign_move((*leaf).entries_mut().add(i));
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
        &self,
        leaf: Ptr<Ptr<LeafNode<u32, AvailableExpression>>>,
        mut unshared: bool,
        unshare_fn: impl Fn(Ptr<Ptr<LeafNode<u32, AvailableExpression>>>) + Copy,
    ) -> usize {
        let old_count = (*leaf).num_keys as usize;
        let mut write_idx: usize = 0;
        for i in 0..old_count {
            let k = (*leaf).key(i);
            while (*self.rhs_it).ne(self.rhs_end) && self.rhs_it.first < *k {
                self.rhs_it.inc();
            }
            let has_rhs = (*self.rhs_it).ne(self.rhs_end) && self.rhs_it.first == *k;
            let rhs_val_ptr: Ptr<AvailableExpression> = if has_rhs { self.rhs_it.second.p() } else { Ptr::null() };
            if has_rhs {
                self.rhs_it.inc();
            }
            if !has_rhs {
                continue;
            }
            if !unshared {
                let mut temp_val = *(*leaf).value(i);
                let keep: bool = if has_rhs {
                    self.eval_entry.call(*k, temp_val, rhs_val_ptr)
                } else {
                    self.keep_lhs_only.call(k, temp_val.p())
                };
                if !keep {
                    continue;
                }
                if write_idx == i && KnaMap::<u32, AvailableExpression, 8, 9>::value_equals(temp_val, *(*leaf).value(i))
                {
                    write_idx += 1;
                    continue;
                }
                unshare_fn(leaf);
                unshared = true;
                if write_idx != i {
                    (*leaf).entries_mut().add(write_idx).m().first = *(*leaf).key(i);
                }
                *(*leaf).value(write_idx).m() = temp_val;
                write_idx = write_idx.wrapping_add(1);
                continue;
            }
            let keep: bool = if has_rhs {
                self.eval_entry.call(*k, *(*leaf).value(i), rhs_val_ptr)
            } else {
                self.keep_lhs_only.call(k, (*leaf).value(i))
            };
            if keep {
                if write_idx != i {
                    (*leaf).entries_mut().add(write_idx).assign_move((*leaf).entries_mut().add(i));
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
    KnaMapDestructivelyMergeWithClosure_2<
        PropertyKey,
        KnaMap<Ptr<ValueNode>, Ptr<ValueNode>, 8, 9>,
        8,
        Ptr<T>,
        NeverKeepLhsOnly,
        LeafNodePropertyKey,
        T,
        NeverKeepLhsOnly,
        9,
    >
{
    #[inline]
    pub unsafe fn call(
        &self,
        leaf: Ptr<Ptr<LeafNodePropertyKey>>,
        mut unshared: bool,
        unshare_fn: impl Fn(Ptr<Ptr<LeafNodePropertyKey>>) + Copy,
    ) -> usize
    where
        KnaMapDestructivelyMergeWithClosure<
            PropertyKey,
            KnaMap<Ptr<ValueNode>, Ptr<ValueNode>, 8, 9>,
            8,
            Ptr<T>,
            NeverKeepLhsOnly,
            T,
        >: CallWithValue,
    {
        let old_count = (*leaf).num_keys as usize;
        let mut write_idx: usize = 0;
        for i in 0..old_count {
            let k = (*leaf).key(i);
            while (*self.rhs_it).ne(self.rhs_end) && self.rhs_it.first.lt(*k) {
                self.rhs_it.inc();
            }
            let has_rhs = (*self.rhs_it).ne(self.rhs_end) && self.rhs_it.first.eq(*k);
            let rhs_val_ptr: Ptr<KnaMap<Ptr<ValueNode>, Ptr<ValueNode>, 8, 9>> =
                if has_rhs { self.rhs_it.second.p() } else { Ptr::null() };
            if has_rhs {
                self.rhs_it.inc();
            }
            if !has_rhs {
                continue;
            }
            if !unshared {
                // `clear_loaded_properties_for_key` clears an inner map in place
                // without erasing the outer entry, while `merge_loaded_properties`
                // returns `!lhs.empty()` to prune empty inner maps during merge.
                if has_rhs && (*leaf).value(i).is_shared_with(rhs_val_ptr) && !(*leaf).value(i).empty() {
                    if write_idx != i {
                        unshare_fn(leaf);
                        unshared = true;
                        (*leaf).entries_mut().add(write_idx).assign_move_property_key((*leaf).entries_mut().add(i));
                    }
                    write_idx = write_idx.wrapping_add(1);
                    continue;
                }
                rt::scoped!(
                    KnaMap<Ptr<ValueNode>, Ptr<ValueNode>, 8, 9>,
                    temp_val = KnaMap::new_copy((*leaf).value(i))
                );
                let keep: bool = if has_rhs {
                    <KnaMapDestructivelyMergeWithClosure<
                        PropertyKey,
                        KnaMap<Ptr<ValueNode>, Ptr<ValueNode>, 8, 9>,
                        8,
                        Ptr<T>,
                        NeverKeepLhsOnly,
                        T,
                    > as CallWithValue>::call(&self.eval_entry, *k, temp_val.p(), rhs_val_ptr)
                } else {
                    self.keep_lhs_only.call(k, temp_val.p())
                };
                if !keep {
                    continue;
                }
                if write_idx == i && KnaMapPropertyKey::value_equals(temp_val.p(), (*leaf).value(i)) {
                    write_idx += 1;
                    continue;
                }
                unshare_fn(leaf);
                unshared = true;
                if write_idx != i {
                    (*leaf).entries_mut().add(write_idx).m().first = *(*leaf).key(i);
                }
                (*leaf).value(write_idx).assign_move(temp_val.p());
                write_idx = write_idx.wrapping_add(1);
                continue;
            }
            let keep: bool = if has_rhs {
                <KnaMapDestructivelyMergeWithClosure<
                    PropertyKey,
                    KnaMap<Ptr<ValueNode>, Ptr<ValueNode>, 8, 9>,
                    8,
                    Ptr<T>,
                    NeverKeepLhsOnly,
                    T,
                > as CallWithValue>::call(&self.eval_entry, *k, (*leaf).value(i), rhs_val_ptr)
            } else {
                self.keep_lhs_only.call(k, (*leaf).value(i))
            };
            if keep {
                if write_idx != i {
                    (*leaf).entries_mut().add(write_idx).assign_move_property_key((*leaf).entries_mut().add(i));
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
        &self,
        leaf: Ptr<Ptr<LeafNodePropertyKey>>,
        mut unshared: bool,
        unshare_fn: impl Fn(Ptr<Ptr<LeafNodePropertyKey>>) + Copy,
    ) -> usize {
        let old_count = (*leaf).num_keys as usize;
        let mut write_idx: usize = 0;
        for i in 0..old_count {
            let k = (*leaf).key(i);
            while (*self.rhs_it).ne(self.rhs_end) && self.rhs_it.first.lt(*k) {
                self.rhs_it.inc();
            }
            let has_rhs = (*self.rhs_it).ne(self.rhs_end) && self.rhs_it.first.eq(*k);
            let rhs_val_ptr: Ptr<KnaMap<Ptr<ValueNode>, Ptr<ValueNode>, 8, 9>> =
                if has_rhs { self.rhs_it.second.p() } else { Ptr::null() };
            if has_rhs {
                self.rhs_it.inc();
            }
            if !unshared {
                rt::scoped!(
                    KnaMap<Ptr<ValueNode>, Ptr<ValueNode>, 8, 9>,
                    temp_val = KnaMap::new_copy((*leaf).value(i))
                );
                let keep: bool = if has_rhs {
                    self.eval_entry.call(*k, temp_val.p(), rhs_val_ptr)
                } else {
                    self.keep_lhs_only.call(*k, temp_val.p())
                };
                if !keep {
                    continue;
                }
                if write_idx == i && KnaMapPropertyKey::value_equals(temp_val.p(), (*leaf).value(i)) {
                    write_idx += 1;
                    continue;
                }
                unshare_fn(leaf);
                unshared = true;
                if write_idx != i {
                    (*leaf).entries_mut().add(write_idx).m().first = *(*leaf).key(i);
                }
                (*leaf).value(write_idx).assign_move(temp_val.p());
                write_idx = write_idx.wrapping_add(1);
                continue;
            }
            let keep: bool = if has_rhs {
                self.eval_entry.call(*k, (*leaf).value(i), rhs_val_ptr)
            } else {
                self.keep_lhs_only.call(*k, (*leaf).value(i))
            };
            if keep {
                if write_idx != i {
                    (*leaf).entries_mut().add(write_idx).assign_move_property_key((*leaf).entries_mut().add(i));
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
        &self,
        leaf: Ptr<Ptr<LeafNode<Ptr<ValueNode>, NodeInfo>>>,
        mut unshared: bool,
        unshare_fn: impl Fn(Ptr<Ptr<LeafNode<Ptr<ValueNode>, NodeInfo>>>) + Copy,
    ) -> usize {
        let old_count = (*leaf).num_keys as usize;
        let mut write_idx: usize = 0;
        for i in 0..old_count {
            let k = (*leaf).key(i);
            while (*self.rhs_it).ne(self.rhs_end) && self.rhs_it.first < *k {
                self.rhs_it.inc();
            }
            let has_rhs = (*self.rhs_it).ne(self.rhs_end) && self.rhs_it.first == *k;
            let rhs_val_ptr: Ptr<NodeInfo> = if has_rhs { self.rhs_it.second.p() } else { Ptr::null() };
            if has_rhs {
                self.rhs_it.inc();
            }
            if !has_rhs {
                continue;
            }
            if !unshared {
                let mut temp_val = *(*leaf).value(i);
                let keep: bool = if has_rhs {
                    self.eval_entry.call(*k, temp_val.p(), rhs_val_ptr)
                } else {
                    self.keep_lhs_only.call(k, temp_val.p())
                };
                if !keep {
                    continue;
                }
                if write_idx == i
                    && KnaMap::<Ptr<ValueNode>, NodeInfo, 8, 9>::value_equals(temp_val.p(), (*leaf).value(i))
                {
                    write_idx += 1;
                    continue;
                }
                unshare_fn(leaf);
                unshared = true;
                if write_idx != i {
                    (*leaf).entries_mut().add(write_idx).m().first = *(*leaf).key(i);
                }
                *(*leaf).value(write_idx).m() = temp_val;
                write_idx = write_idx.wrapping_add(1);
                continue;
            }
            let keep: bool = if has_rhs {
                self.eval_entry.call(*k, (*leaf).value(i), rhs_val_ptr)
            } else {
                self.keep_lhs_only.call(k, (*leaf).value(i))
            };
            if keep {
                if write_idx != i {
                    (*leaf).entries_mut().add(write_idx).assign_move((*leaf).entries_mut().add(i));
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
        &self,
        leaf: Ptr<Ptr<LeafNode<Ptr<ValueNode>, Ptr<ValueNode>>>>,
        mut unshared: bool,
        unshare_fn: impl Fn(Ptr<Ptr<LeafNode<Ptr<ValueNode>, Ptr<ValueNode>>>>) + Copy,
    ) -> usize {
        let old_count = (*leaf).num_keys as usize;
        let mut write_idx: usize = 0;
        for i in 0..old_count {
            let k = (*leaf).key(i);
            while (*self.rhs_it).ne(self.rhs_end) && self.rhs_it.first < *k {
                self.rhs_it.inc();
            }
            let has_rhs = (*self.rhs_it).ne(self.rhs_end) && self.rhs_it.first == *k;
            let rhs_val_ptr: Ptr<Ptr<ValueNode>> = if has_rhs { self.rhs_it.second.p() } else { Ptr::null() };
            if has_rhs {
                self.rhs_it.inc();
            }
            if !has_rhs {
                continue;
            }
            if !unshared {
                let mut temp_val = *(*leaf).value(i);
                let keep: bool = if has_rhs {
                    self.eval_entry.call(k, temp_val.p(), rhs_val_ptr)
                } else {
                    self.keep_lhs_only.call(k, temp_val.p())
                };
                if !keep {
                    continue;
                }
                if write_idx == i
                    && KnaMap::<Ptr<ValueNode>, Ptr<ValueNode>, 8, 9>::value_equals(temp_val, *(*leaf).value(i))
                {
                    write_idx += 1;
                    continue;
                }
                unshare_fn(leaf);
                unshared = true;
                if write_idx != i {
                    (*leaf).entries_mut().add(write_idx).m().first = *(*leaf).key(i);
                }
                *(*leaf)
                    .value({
                        let v = write_idx;
                        write_idx = v.wrapping_add(1);
                        v
                    })
                    .m() = temp_val;
                continue;
            }
            let keep: bool = if has_rhs {
                self.eval_entry.call(k, (*leaf).value(i), rhs_val_ptr)
            } else {
                self.keep_lhs_only.call(k, (*leaf).value(i))
            };
            if keep {
                if write_idx != i {
                    (*leaf).entries_mut().add(write_idx).assign_move((*leaf).entries_mut().add(i));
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
        &self,
        leaf: Ptr<Ptr<LeafNode<Ptr<ValueNode>, Ptr<ValueNode>>>>,
        mut unshared: bool,
        unshare_fn: impl Fn(Ptr<Ptr<LeafNode<Ptr<ValueNode>, Ptr<ValueNode>>>>) + Copy,
    ) -> usize {
        let old_count = (*leaf).num_keys as usize;
        let mut write_idx: usize = 0;
        for i in 0..old_count {
            let k = (*leaf).key(i);
            while (*self.rhs_it).ne(self.rhs_end) && self.rhs_it.first < *k {
                self.rhs_it.inc();
            }
            let has_rhs = (*self.rhs_it).ne(self.rhs_end) && self.rhs_it.first == *k;
            let rhs_val_ptr: Ptr<Ptr<ValueNode>> = if has_rhs { self.rhs_it.second.p() } else { Ptr::null() };
            if has_rhs {
                self.rhs_it.inc();
            }
            if !unshared {
                let mut temp_val = *(*leaf).value(i);
                let keep: bool = if has_rhs {
                    self.eval_entry.call(k, temp_val.p(), rhs_val_ptr)
                } else {
                    self.keep_lhs_only.call(*k, temp_val.p())
                };
                if !keep {
                    continue;
                }
                if write_idx == i
                    && KnaMap::<Ptr<ValueNode>, Ptr<ValueNode>, 8, 9>::value_equals(temp_val, *(*leaf).value(i))
                {
                    write_idx += 1;
                    continue;
                }
                unshare_fn(leaf);
                unshared = true;
                if write_idx != i {
                    (*leaf).entries_mut().add(write_idx).m().first = *(*leaf).key(i);
                }
                *(*leaf)
                    .value({
                        let v = write_idx;
                        write_idx = v.wrapping_add(1);
                        v
                    })
                    .m() = temp_val;
                continue;
            }
            let keep: bool = if has_rhs {
                self.eval_entry.call(k, (*leaf).value(i), rhs_val_ptr)
            } else {
                self.keep_lhs_only.call(*k, (*leaf).value(i))
            };
            if keep {
                if write_idx != i {
                    (*leaf).entries_mut().add(write_idx).assign_move((*leaf).entries_mut().add(i));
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
        &self,
        leaf: Ptr<Ptr<LeafNode<Ptr<ValueNode>, Ptr<ValueNode>>>>,
        mut unshared: bool,
        unshare_fn: impl Fn(Ptr<Ptr<LeafNode<Ptr<ValueNode>, Ptr<ValueNode>>>>) + Copy,
    ) -> usize {
        let old_count = (*leaf).num_keys as usize;
        let mut write_idx: usize = 0;
        for i in 0..old_count {
            let k = (*leaf).key(i);
            while (*self.rhs_it).ne(self.rhs_end) && self.rhs_it.first < *k {
                self.rhs_it.inc();
            }
            let has_rhs = (*self.rhs_it).ne(self.rhs_end) && self.rhs_it.first == *k;
            let rhs_val_ptr: Ptr<Ptr<ValueNode>> = if has_rhs { self.rhs_it.second.p() } else { Ptr::null() };
            if has_rhs {
                self.rhs_it.inc();
            }
            if !has_rhs {
                continue;
            }
            if !unshared {
                let mut temp_val = *(*leaf).value(i);
                let keep: bool = if has_rhs {
                    self.eval_entry.call(k, temp_val.p(), *rhs_val_ptr)
                } else {
                    self.keep_lhs_only.call(k, temp_val.p())
                };
                if !keep {
                    continue;
                }
                if write_idx == i
                    && KnaMap::<Ptr<ValueNode>, Ptr<ValueNode>, 8, 9>::value_equals(temp_val, *(*leaf).value(i))
                {
                    write_idx += 1;
                    continue;
                }
                unshare_fn(leaf);
                unshared = true;
                if write_idx != i {
                    (*leaf).entries_mut().add(write_idx).m().first = *(*leaf).key(i);
                }
                *(*leaf)
                    .value({
                        let v = write_idx;
                        write_idx = v.wrapping_add(1);
                        v
                    })
                    .m() = temp_val;
                continue;
            }
            let keep: bool = if has_rhs {
                self.eval_entry.call(k, (*leaf).value(i), *rhs_val_ptr)
            } else {
                self.keep_lhs_only.call(k, (*leaf).value(i))
            };
            if keep {
                if write_idx != i {
                    (*leaf).entries_mut().add(write_idx).assign_move((*leaf).entries_mut().add(i));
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
impl KnaMap<u32, AvailableExpression, 8, 9> {
    #[inline]
    pub unsafe fn insert_impl<Args0: Copy>(
        &self,
        k: Ptr<u32>,
        args: Ptr<AvailableExpression>,
    ) -> pair<Ptr<pair<u32, AvailableExpression>>, bool>
    where
        Ptr<AvailableExpression>: ForwardAsTuple<Args0>,
    {
        if self.root.is_null() {
            let mut leaf = self.alloc_leaf();
            let res = Self::insert_into_non_full_leaf::<Args0, _>(leaf, 0, k, args);
            self.m().root = leaf.cast();
            self.m().size = 1;
            return pair::with_u1(res, true);
        }
        rt::local!(path, [PathEntry<u32, AvailableExpression, 8, 9>; MAX_DEPTH]);
        let mut depth: usize = 0;
        let mut curr = self.root;
        while !curr.is_leaf {
            let internal = curr.cast::<InternalNode<u32, AvailableExpression, 8, 9>>();
            let idx = KnaMap::<u32, AvailableExpression, 8, 9>::find_child_index(internal, k);
            // DCHECK_LT(depth, MAX_DEPTH);
            *path.cast::<PathEntry<u32, AvailableExpression, 8, 9>>().add(depth).m() =
                PathEntry::<u32, AvailableExpression, 8, 9> {
                    parent: internal,
                    child_idx: idx as u16,
                    _of: PhantomData,
                };
            depth = depth.wrapping_add(1);
            curr = *internal.children.p().cast::<Ptr<TreeNodeBase<u32, AvailableExpression>>>().add(idx);
        }
        let mut leaf = curr.cast::<LeafNode<u32, AvailableExpression>>();
        let pos = KnaMap::<u32, AvailableExpression, 8, 9>::lower_bound(leaf, k);
        leaf = self.unshare_path_to_leaf(path.cast(), depth, leaf);
        if pos < leaf.num_keys as usize && *leaf.key(pos) == *k {
            return pair::with_u1(leaf.entries_mut().add(pos), false);
        }
        self.m().size = self.size.wrapping_add(1);
        if leaf.num_keys < 8 {
            return pair::with_u1(Self::insert_into_non_full_leaf::<Args0, _>(leaf, pos, k, args), true);
        }
        // Split full leaf into `leaf` (left) and `right`.
        let right = self.alloc_leaf();
        let left_entries = leaf.entries_mut();
        let right_entries = right.entries_mut();
        let inserted_ptr: Ptr<pair<u32, AvailableExpression>> = if pos <= MIN_KEYS {
            for i in 0..MIN_KEYS {
                rt::new_at(right_entries.add(i), *left_entries.add(MIN_KEYS.wrapping_add(i)));
            }
            right.m().num_keys = MIN_KEYS as u16;
            leaf.m().num_keys = MIN_KEYS as u16;
            Self::insert_into_non_full_leaf::<Args0, _>(leaf, pos, k, args)
        } else {
            let split = MIN_KEYS + 1;
            let right_initial: usize = 8 - (MIN_KEYS + 1);
            for i in 0..right_initial {
                rt::new_at(right_entries.add(i), *left_entries.add(split.wrapping_add(i)));
            }
            leaf.m().num_keys = split as u16;
            right.m().num_keys = right_initial as u16;
            Self::insert_into_non_full_leaf::<Args0, _>(right, pos.wrapping_sub(split), k, args)
        };
        let mut up_key = *right.key(0);
        let mut up_child = right.cast::<TreeNodeBase<u32, AvailableExpression>>();
        let mut d = (depth as i32).wrapping_sub(1);
        while d >= 0 {
            {
                let parent = path.cast::<PathEntry<u32, AvailableExpression, 8, 9>>().offset(d as isize).parent;
                let idx =
                    path.cast::<PathEntry<u32, AvailableExpression, 8, 9>>().offset(d as isize).child_idx as usize;
                let p_count = parent.num_keys as usize;
                if p_count < 8 {
                    let p_keys = parent.keys_mut();
                    let mut i = p_count;
                    while i > idx {
                        Self::set_key(parent, i, *p_keys.add(i - 1));
                        *parent
                            .children
                            .p()
                            .cast::<Ptr<TreeNodeBase<u32, AvailableExpression>>>()
                            .add(i.wrapping_add(1))
                            .m() = *parent.children.p().cast::<Ptr<TreeNodeBase<u32, AvailableExpression>>>().add(i);
                        i -= 1;
                    }
                    Self::set_key(parent, idx, up_key);
                    *parent.children.p().cast::<Ptr<TreeNodeBase<u32, AvailableExpression>>>().add(idx + 1).m() =
                        up_child;
                    parent.m().num_keys = (p_count + 1) as u16;
                    return pair::with_u1(inserted_ptr, true);
                }
                // Split full InternalNode `parent`.
                rt::local!(tmp_keys_buf, rt::Align4<[i8; 36]>);
                let tmp_keys = launder::<u32>((*tmp_keys_buf).0.p().cast());
                rt::local!(tmp_children, [Ptr<TreeNodeBase<u32, AvailableExpression>>; 10]);
                let p_keys = parent.keys_mut();
                for i in 0..idx {
                    rt::new_at(tmp_keys.add(i), *p_keys.add(i));
                    *tmp_children.cast::<Ptr<TreeNodeBase<u32, AvailableExpression>>>().add(i).m() =
                        *parent.children.p().cast::<Ptr<TreeNodeBase<u32, AvailableExpression>>>().add(i);
                }
                *tmp_children.cast::<Ptr<TreeNodeBase<u32, AvailableExpression>>>().add(idx).m() =
                    *parent.children.p().cast::<Ptr<TreeNodeBase<u32, AvailableExpression>>>().add(idx);
                rt::new_at(tmp_keys.add(idx), up_key);
                *tmp_children.cast::<Ptr<TreeNodeBase<u32, AvailableExpression>>>().add(idx + 1).m() = up_child;
                for i in idx..8 {
                    rt::new_at(tmp_keys.add(i + 1), *p_keys.add(i));
                    *tmp_children.cast::<Ptr<TreeNodeBase<u32, AvailableExpression>>>().add(i.wrapping_add(2)).m() =
                        *parent.children.p().cast::<Ptr<TreeNodeBase<u32, AvailableExpression>>>().add(i + 1);
                }
                parent.m().num_keys = MIN_KEYS as u16;
                for i in 0..MIN_KEYS {
                    Self::set_key(parent, i, *tmp_keys.add(i));
                    *parent.children.p().cast::<Ptr<TreeNodeBase<u32, AvailableExpression>>>().add(i).m() =
                        *tmp_children.cast::<Ptr<TreeNodeBase<u32, AvailableExpression>>>().add(i);
                }
                parent.m().children[MIN_KEYS] = tmp_children[MIN_KEYS];
                let right_internal = self.alloc_internal();
                right_internal.m().num_keys = MIN_KEYS as u16;
                for i in 0..MIN_KEYS {
                    Self::set_key(right_internal, i, *tmp_keys.add((MIN_KEYS + 1).wrapping_add(i)));
                    *right_internal.children.p().cast::<Ptr<TreeNodeBase<u32, AvailableExpression>>>().add(i).m() =
                        *tmp_children
                            .cast::<Ptr<TreeNodeBase<u32, AvailableExpression>>>()
                            .add((MIN_KEYS + 1).wrapping_add(i));
                }
                right_internal.m().children[MIN_KEYS] = tmp_children[8 + 1];
                up_key = *tmp_keys.add(MIN_KEYS);
                up_child = right_internal.cast();
            }
            d -= 1;
        }
        check_lt!(depth.wrapping_add(1));
        let new_root = self.alloc_internal();
        new_root.m().num_keys = 1;
        Self::set_key(new_root, 0, up_key);
        new_root.m().children[0] = self.root;
        new_root.m().children[1] = up_child;
        self.m().root = new_root.cast();
        pair::with_u1(inserted_ptr, true)
    }
}

#[cfg(feature = "v8")]
impl KnaMap<Ptr<ValueNode>, NodeInfo, 8, 9> {
    #[inline]
    pub unsafe fn mutate_values_rec(
        &self,
        curr: Ptr<TreeNodeBase<Ptr<ValueNode>, NodeInfo>>,
        path: Ptr<PathEntry<Ptr<ValueNode>, NodeInfo, 8, 9>>,
        depth: usize,
        mut path_unshared: bool,
        fn_: impl Fn(Ptr<ValueNode>, Ptr<NodeInfo>) + Copy,
    ) {
        if curr.is_leaf {
            let mut leaf = curr.cast::<LeafNode<Ptr<ValueNode>, NodeInfo>>();
            let mut unshared = path_unshared && leaf.ref_count == 1;
            let mut i: usize = 0;
            let n = leaf.num_keys as usize;
            while i < n {
                'next: {
                    if !unshared {
                        let mut temp_val = *leaf.value(i);
                        fn_(*leaf.key(i), temp_val.p());
                        if KnaMap::<Ptr<ValueNode>, NodeInfo, 8, 9>::value_equals(temp_val.p(), leaf.value(i)) {
                            break 'next;
                        }
                        leaf = self.unshare_path_to_leaf(path, depth, leaf);
                        unshared = true;
                        *leaf.value(i).m() = temp_val;
                        break 'next;
                    }
                    fn_(*leaf.key(i), leaf.value(i));
                }
                i += 1;
            }
            return;
        }
        // DCHECK_LT(depth, MAX_DEPTH);
        let mut internal = curr.cast::<InternalNode<Ptr<ValueNode>, NodeInfo, 8, 9>>();
        let count = internal.num_keys as usize;
        let mut i: usize = 0;
        while i <= count {
            *path.add(depth).m() =
                PathEntry::<Ptr<ValueNode>, NodeInfo, 8, 9> { parent: internal, child_idx: i as u16, _of: PhantomData };
            self.mutate_values_rec(
                *internal.children.p().cast::<Ptr<TreeNodeBase<Ptr<ValueNode>, NodeInfo>>>().add(i),
                path,
                depth.wrapping_add(1),
                path_unshared && internal.ref_count == 1,
                fn_,
            );
            // Reload `internal` in case a descendant unshared the path; if so, the
            // path down to `internal` is now exclusively owned (`ref_count == 1`).
            if path.add(depth).parent != internal {
                internal = path.add(depth).parent;
                path_unshared = true;
            }
            i += 1;
        }
    }
}

#[cfg(feature = "unittests")]
impl<Key: Copy, Value: Copy, const MAX_KEYS: usize, const N: usize> rt::Destroy for KnaMap_2<Key, Value, MAX_KEYS, N> {
    #[inline(always)]
    unsafe fn destroy(this: *mut KnaMap_2<Key, Value, MAX_KEYS, N>) {
        KnaMap_2::<Key, Value, MAX_KEYS, N>::destroy(&*this)
    }
}

#[cfg(feature = "v8")]
impl<Key: Copy, Value: Copy, const MAX_KEYS: usize, const N: usize> rt::Destroy for KnaMap<Key, Value, MAX_KEYS, N>
where
    KnaMap<Key, Value, MAX_KEYS, N>: Release<Key, Value, MAX_KEYS>,
{
    #[inline(always)]
    unsafe fn destroy(this: *mut KnaMap<Key, Value, MAX_KEYS, N>) { KnaMap::<Key, Value, MAX_KEYS, N>::destroy(&*this) }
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
    pair<Ptr<ValueNode>, Ptr<ValueNode>>,
    Ptr<ValueNode>,
    8,
    LeafNode<pair<Ptr<ValueNode>, Ptr<ValueNode>>, Ptr<ValueNode>>,
    9,
>;

#[cfg(feature = "v8")]
pub type KnaMapPoolValueNodeTuple =
    KnaMapPool<tuple_3<Ptr<ValueNode>>, Ptr<ValueNode>, 8, LeafNode<tuple_3<Ptr<ValueNode>>, Ptr<ValueNode>>, 9>;

#[cfg(feature = "unittests")]
pub type KnaMapPoolMockAvailableExpression =
    KnaMapPool<u32, MockAvailableExpression, 4, LeafNode_2<u32, MockAvailableExpression, 4>, 5>;

#[cfg(feature = "v8")]
pub type KnaMapPoolAvailableExpression = KnaMapPool<u32, AvailableExpression, 8, LeafNode<u32, AvailableExpression>, 9>;

#[cfg(feature = "v8")]
pub type KnaMapPoolValueNodeKnaMap =
    KnaMapPool<PropertyKey, KnaMap<Ptr<ValueNode>, Ptr<ValueNode>, 8, 9>, 8, LeafNodePropertyKey, 9>;

#[cfg(feature = "v8")]
pub type KnaMapPoolNodeInfo = KnaMapPool<Ptr<ValueNode>, NodeInfo, 8, LeafNode<Ptr<ValueNode>, NodeInfo>, 9>;

#[cfg(feature = "v8")]
pub type KnaMapPoolValueNode =
    KnaMapPool<Ptr<ValueNode>, Ptr<ValueNode>, 8, LeafNode<Ptr<ValueNode>, Ptr<ValueNode>>, 9>;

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
    pair<Ptr<ValueNode>, Ptr<ValueNode>>,
    Ptr<ValueNode>,
    8,
    LeafNode<pair<Ptr<ValueNode>, Ptr<ValueNode>>, Ptr<ValueNode>>,
    9,
>;

#[cfg(feature = "v8")]
pub type KnaMapConstIteratorValueNodeTuple = KnaMapConstIterator<
    tuple_3<Ptr<ValueNode>>,
    Ptr<ValueNode>,
    8,
    LeafNode<tuple_3<Ptr<ValueNode>>, Ptr<ValueNode>>,
    9,
>;

#[cfg(feature = "unittests")]
pub type KnaMapConstIteratorMockAvailableExpression =
    KnaMapConstIterator<u32, MockAvailableExpression, 4, LeafNode_2<u32, MockAvailableExpression, 4>, 5>;

#[cfg(feature = "v8")]
pub type KnaMapConstIteratorAvailableExpression =
    KnaMapConstIterator<u32, AvailableExpression, 8, LeafNode<u32, AvailableExpression>, 9>;

#[cfg(feature = "v8")]
pub type KnaMapConstIteratorValueNodeKnaMap =
    KnaMapConstIterator<PropertyKey, KnaMap<Ptr<ValueNode>, Ptr<ValueNode>, 8, 9>, 8, LeafNodePropertyKey, 9>;

#[cfg(feature = "v8")]
pub type KnaMapConstIteratorNodeInfo =
    KnaMapConstIterator<Ptr<ValueNode>, NodeInfo, 8, LeafNode<Ptr<ValueNode>, NodeInfo>, 9>;

#[cfg(feature = "v8")]
pub type KnaMapConstIteratorValueNode =
    KnaMapConstIterator<Ptr<ValueNode>, Ptr<ValueNode>, 8, LeafNode<Ptr<ValueNode>, Ptr<ValueNode>>, 9>;

#[cfg(feature = "unittests")]
pub type ConstIteratorStackEntryI32 = ConstIteratorStackEntry<i32, KnaMap_2<i32, i32, 4, 5>, 4, 5>;

#[cfg(feature = "v8")]
pub type ConstIteratorStackEntryValueNodePair =
    ConstIteratorStackEntry<pair<Ptr<ValueNode>, Ptr<ValueNode>>, Ptr<ValueNode>, 8, 9>;

#[cfg(feature = "v8")]
pub type ConstIteratorStackEntryValueNodeTuple = ConstIteratorStackEntry<tuple_3<Ptr<ValueNode>>, Ptr<ValueNode>, 8, 9>;

#[cfg(feature = "v8")]
pub type ConstIteratorStackEntryPropertyKey =
    ConstIteratorStackEntry<PropertyKey, KnaMap<Ptr<ValueNode>, Ptr<ValueNode>, 8, 9>, 8, 9>;

#[cfg(feature = "unittests")]
pub type KnaMapIteratorI32 = KnaMapIterator<i32, KnaMap_2<i32, i32, 4, 5>, 4>;

#[cfg(feature = "v8")]
pub type KnaMapIteratorPropertyKey = KnaMapIterator<PropertyKey, KnaMap<Ptr<ValueNode>, Ptr<ValueNode>, 8, 9>>;

#[cfg(feature = "unittests")]
impl<Key: Copy, Value: Copy, const MAX_KEYS: usize, const N: usize>
    NewWithN<Ptr<KnaMapPool<Key, Value, MAX_KEYS, LeafNode_2<Key, Value, MAX_KEYS>, N>>>
    for KnaMap_2<Key, Value, MAX_KEYS, N>
{
    #[inline(always)]
    unsafe fn new(pool: Ptr<KnaMapPool<Key, Value, MAX_KEYS, LeafNode_2<Key, Value, MAX_KEYS>, N>>) -> Self {
        KnaMap_2::<Key, Value, MAX_KEYS, N>::new(pool)
    }
}

#[cfg(feature = "v8")]
impl<Key: Copy, Value: Copy, const MAX_KEYS: usize, const N: usize>
    NewWithN<Ptr<KnaMapPool<Key, Value, MAX_KEYS, LeafNode<Key, Value, MAX_KEYS>, N>>>
    for KnaMap<Key, Value, MAX_KEYS, N>
{
    #[inline(always)]
    unsafe fn new(pool: Ptr<KnaMapPool<Key, Value, MAX_KEYS, LeafNode<Key, Value, MAX_KEYS>, N>>) -> Self {
        KnaMap::<Key, Value, MAX_KEYS, N>::new(pool)
    }
}

#[cfg(feature = "unittests")]
impl<Key: Copy, Value: Copy> NewCopy for KnaMap_2<Key, Value, 4, 5> {
    #[inline(always)]
    unsafe fn new_copy(other: Ptr<KnaMap_2<Key, Value, 4, 5>>) -> Self { KnaMap_2::<Key, Value, 4, 5>::new_copy(other) }
}

#[cfg(feature = "v8")]
impl<Key: Copy, Value: Copy, const MAX_KEYS: usize, const N: usize> NewCopy for KnaMap<Key, Value, MAX_KEYS, N> {
    #[inline(always)]
    unsafe fn new_copy(other: Ptr<KnaMap<Key, Value, MAX_KEYS, N>>) -> Self {
        KnaMap::<Key, Value, MAX_KEYS, N>::new_copy(other)
    }
}

pub trait Release<Key, Value, const MAX_KEYS: usize>: Sized {
    unsafe fn release(&self, node: Ptr<TreeNodeBase<Key, Value, MAX_KEYS>>);
}

#[cfg(feature = "v8")]
pub trait FindConstIterator<Key, Value, const MAX_KEYS: usize, const N: usize>: Sized {
    unsafe fn find_const_iterator(
        &self,
        k: Ptr<Key>,
    ) -> KnaMapConstIterator<Key, Value, MAX_KEYS, LeafNode<Key, Value, MAX_KEYS>, N>;
}

pub trait FindMutableEntry<Key, Value>: Sized {
    unsafe fn find_mutable_entry(&self, k: Ptr<Key>) -> Ptr<pair<Key, Value>>;
}

pub trait InsertImpl<Key, Value, const N: u16, const M: usize, const K: usize, const L: usize>: Sized {
    unsafe fn insert_impl(&self, k: Ptr<Key>) -> pair<Ptr<pair<Key, Value>>, bool>;
}

pub trait InsertImplValueNode<Key, Value>: Sized {
    unsafe fn insert_impl(&self, k: Ptr<Key>) -> pair<Ptr<pair<Key, Value>>, bool>;
}

pub trait InsertImplValueNodeWithArgs<Key, T, Value, Args0>: Sized {
    unsafe fn insert_impl(&self, k: Ptr<Key>, args: Ptr<T>) -> pair<Ptr<pair<Key, Value>>, bool>;
}

pub trait MutateValuesRec_2<const MAX_KEYS: usize, const N: usize, T>: Sized {
    unsafe fn mutate_values_rec(
        &self,
        curr: Ptr<TreeNodeBase<i32, i32, MAX_KEYS>>,
        path: Ptr<PathEntry<i32, i32, MAX_KEYS, N>>,
        depth: usize,
        path_unshared: bool,
        fn_: impl Fn(T, Ptr<i32>) + Copy,
    );
}

pub trait MutateValuesRecRemapPropertyAndContextNodesClosure<Key, Value, MutateFn>: Sized {
    unsafe fn mutate_values_rec(
        &self,
        curr: Ptr<TreeNodeBase<Key, Value>>,
        path: Ptr<PathEntry<Key, Value, 8, 9>>,
        depth: usize,
        path_unshared: bool,
        fn_: Ptr<MutateFn>,
    );
}

pub trait MutateValuesRec<Key, Value, T>: Sized {
    unsafe fn mutate_values_rec(
        &self,
        curr: Ptr<TreeNodeBase<Key, Value>>,
        path: Ptr<PathEntry<Key, Value, 8, 9>>,
        depth: usize,
        path_unshared: bool,
        fn_: impl Fn(T, Ptr<Value>) + Copy,
    );
}

#[cfg(feature = "v8")]
impl RemapKeys<pair<Ptr<ValueNode>, Ptr<ValueNode>>, pair<Ptr<ValueNode>, Ptr<ValueNode>>> for KnaMapValueNodePair {
    #[inline(always)]
    unsafe fn remap_keys(
        &self,
        remap_key: impl Fn(pair<Ptr<ValueNode>, Ptr<ValueNode>>) -> pair<Ptr<ValueNode>, Ptr<ValueNode>> + Copy,
        combine: impl Fn(Ptr<Ptr<ValueNode>>, Ptr<ValueNode>) + Copy,
    ) {
        KnaMapValueNodePair::remap_keys_with_combine(self, remap_key, combine)
    }
}

#[cfg(feature = "v8")]
impl RemapKeys<Ptr<tuple_3<Ptr<ValueNode>>>, tuple_3<Ptr<ValueNode>>> for KnaMapValueNodeTuple {
    #[inline(always)]
    unsafe fn remap_keys(
        &self,
        remap_key: impl Fn(Ptr<tuple_3<Ptr<ValueNode>>>) -> tuple_3<Ptr<ValueNode>> + Copy,
        combine: impl Fn(Ptr<Ptr<ValueNode>>, Ptr<ValueNode>) + Copy,
    ) {
        KnaMapValueNodeTuple::remap_keys_with_combine(self, remap_key, combine)
    }
}

#[cfg(feature = "v8")]
rt::forward!(KnaMap<Ptr<ValueNode>, Ptr<ValueNode>, 8, 9> as RemapKeysUnwrapIdentitiesAndPhisInKeysClosure<UnwrapIdentitiesAndPhisInKeysClosure, Ptr<UnwrapIdentitiesAndPhisInKeysClosure>>: remap_keys(&self, remap_key: Ptr<UnwrapIdentitiesAndPhisInKeysClosure>, combine: impl Fn(Ptr<Ptr<ValueNode>>, Ptr<ValueNode>) + Copy) = Self::remap_keys_with_combine);
#[cfg(feature = "v8")]
rt::forward!(KnaMap<Ptr<ValueNode>, Ptr<ValueNode>, 8, 9> as RemapKeysUnwrapIdentitiesAndPhisInKeysClosure<RemapLoopHeaderPhisClosure, Ptr<RemapLoopHeaderPhisClosure>>: remap_keys(&self, remap_key: Ptr<RemapLoopHeaderPhisClosure>, combine: impl Fn(Ptr<Ptr<ValueNode>>, Ptr<ValueNode>) + Copy) = Self::remap_keys_with_combine_remap_loop_header_phis_closure);

#[cfg(feature = "v8")]
pub trait RemapKeys<T, Key>: Sized {
    unsafe fn remap_keys(
        &self,
        remap_key: impl Fn(T) -> Key + Copy,
        combine: impl Fn(Ptr<Ptr<ValueNode>>, Ptr<ValueNode>) + Copy,
    );
}

#[cfg(feature = "v8")]
pub trait RemapKeysUnwrapIdentitiesAndPhisInKeysClosure<T, RemapKeyFn>: Sized {
    unsafe fn remap_keys(&self, remap_key: RemapKeyFn, combine: impl Fn(Ptr<Ptr<ValueNode>>, Ptr<ValueNode>) + Copy);
}

pub trait Call_2<const MAX_KEYS: usize>: Sized {
    unsafe fn call(
        &self,
        leaf: Ptr<Ptr<LeafNode_2<i32, i32, MAX_KEYS>>>,
        unshared: bool,
        unshare_fn: impl Fn(Ptr<Ptr<LeafNode_2<i32, i32, MAX_KEYS>>>) + Copy,
    ) -> usize;
}

pub trait Call<Key, Value>: Sized {
    unsafe fn call(
        &self,
        leaf: Ptr<Ptr<LeafNode<Key, Value>>>,
        unshared: bool,
        unshare_fn: impl Fn(Ptr<Ptr<LeafNode<Key, Value>>>) + Copy,
    ) -> usize;
}

#[cfg(feature = "v8")]
pub trait Call_3: Sized {
    unsafe fn call(
        &self,
        leaf: Ptr<Ptr<LeafNodePropertyKey>>,
        unshared: bool,
        unshare_fn: impl Fn(Ptr<Ptr<LeafNodePropertyKey>>) + Copy,
    ) -> usize;
}

#[cfg(feature = "v8")]
pub type KnaMapEraseIfClosureRemoveBackedgeNodesIfClosurePropertyKey = KnaMapEraseIfClosure<
    PropertyKey,
    KnaMap<Ptr<ValueNode>, Ptr<ValueNode>, 8, 9>,
    8,
    KnownNodeAspectsRemoveBackedgeNodesIfClosure_5,
>;

#[cfg(feature = "v8")]
pub type KnaMapEraseIfClosureEraseClosureU32 =
    KnaMapEraseIfClosure<u32, AvailableExpression, 8, EraseClosure<u32, AvailableExpression>>;

pub type KnaMapEraseIfClosureEraseClosureI32_8 = KnaMapEraseIfClosure<i32, i32, 8, EraseClosure<i32, i32>>;

#[cfg(feature = "v8")]
pub type KnaMapEraseIfClosureMergeForLoopClosure =
    KnaMapEraseIfClosure<tuple_3<Ptr<ValueNode>>, Ptr<ValueNode>, 8, KnownNodeAspectsMergeForLoopClosure_14>;

pub type KnaMapEraseIfClosureEraseClosureI32_4 = KnaMapEraseIfClosure<i32, i32, 4, EraseClosure<i32, i32, 4>>;

#[cfg(feature = "v8")]
pub type KnaMapEraseIfClosureDestructivelyMergeWithClosure = KnaMapEraseIfClosure<
    PropertyKey,
    KnaMap<Ptr<ValueNode>, Ptr<ValueNode>, 8, 9>,
    8,
    KnaMapDestructivelyMergeWithClosureValueNodeKnaMapMergeForLoopClosureMergeForLoopClosure,
>;

#[cfg(feature = "v8")]
pub type KnaMapEraseIfClosureKnownNodeAspectsClosure =
    KnaMapEraseIfClosure<PropertyKey, KnaMap<Ptr<ValueNode>, Ptr<ValueNode>, 8, 9>, 8, KnownNodeAspectsClosure_3>;

#[cfg(feature = "v8")]
pub type KnaMapEraseIfClosureRemoveBackedgeNodesIfClosureValueNodeTuple =
    KnaMapEraseIfClosure<tuple_3<Ptr<ValueNode>>, Ptr<ValueNode>, 8, KnownNodeAspectsRemoveBackedgeNodesIfClosure_7>;

#[cfg(feature = "v8")]
pub type KnaMapEraseIfClosureEraseClosureValueNode = KnaMapEraseIfClosure<
    tuple_3<Ptr<ValueNode>>,
    Ptr<ValueNode>,
    8,
    EraseClosure<tuple_3<Ptr<ValueNode>>, Ptr<ValueNode>>,
>;

#[cfg(feature = "v8")]
pub type KnaMapEraseIfClosureRemoveBackedgeNodesIfClosureValueNodePair = KnaMapEraseIfClosure<
    pair<Ptr<ValueNode>, Ptr<ValueNode>>,
    Ptr<ValueNode>,
    8,
    KnownNodeAspectsRemoveBackedgeNodesIfClosure_6,
>;

impl<const MAX_KEYS: usize> Call_2<MAX_KEYS>
    for KnaMapEraseIfClosure<i32, i32, MAX_KEYS, EraseClosure<i32, i32, MAX_KEYS>>
{
    #[inline(always)]
    unsafe fn call(
        &self,
        leaf: Ptr<Ptr<LeafNode_2<i32, i32, MAX_KEYS>>>,
        unshared: bool,
        unshare_fn: impl Fn(Ptr<Ptr<LeafNode_2<i32, i32, MAX_KEYS>>>) + Copy,
    ) -> usize {
        KnaMapEraseIfClosure::<i32, i32, MAX_KEYS, EraseClosure<i32, i32, MAX_KEYS>>::call(
            self, leaf, unshared, unshare_fn,
        )
    }
}

#[cfg(feature = "unittests")]
impl<const MAX_KEYS: usize, const N: usize> Call_2<MAX_KEYS>
    for KnaMapEraseIfClosure<
        i32,
        i32,
        MAX_KEYS,
        KnaMapDestructivelyMergeWithClosure_3<
            i32,
            i32,
            MAX_KEYS,
            KnaMapTestRunRandomizedDifferentialAgainstStdMapClosure<KnaMap_2<i32, i32, MAX_KEYS, N>>,
            KnaMapTestRunRandomizedDifferentialAgainstStdMapClosure_2<KnaMap_2<i32, i32, MAX_KEYS, N>>,
        >,
    >
{
    #[inline(always)]
    unsafe fn call(
        &self,
        leaf: Ptr<Ptr<LeafNode_2<i32, i32, MAX_KEYS>>>,
        unshared: bool,
        unshare_fn: impl Fn(Ptr<Ptr<LeafNode_2<i32, i32, MAX_KEYS>>>) + Copy,
    ) -> usize {
        KnaMapEraseIfClosure::<
            i32,
            i32,
            MAX_KEYS,
            KnaMapDestructivelyMergeWithClosure_3<
                i32,
                i32,
                MAX_KEYS,
                KnaMapTestRunRandomizedDifferentialAgainstStdMapClosure<KnaMap_2<i32, i32, MAX_KEYS, N>>,
                KnaMapTestRunRandomizedDifferentialAgainstStdMapClosure_2<KnaMap_2<i32, i32, MAX_KEYS, N>>,
            >,
        >::call(self, leaf, unshared, unshare_fn)
    }
}

#[cfg(feature = "unittests")]
impl<const MAX_KEYS: usize, const N: usize> Call_2<MAX_KEYS>
    for KnaMapEraseIfClosure<
        i32,
        i32,
        MAX_KEYS,
        KnaMapTestRunRandomizedDifferentialAgainstStdMapClosure_4<KnaMap_2<i32, i32, MAX_KEYS, N>>,
    >
{
    #[inline(always)]
    unsafe fn call(
        &self,
        leaf: Ptr<Ptr<LeafNode_2<i32, i32, MAX_KEYS>>>,
        unshared: bool,
        unshare_fn: impl Fn(Ptr<Ptr<LeafNode_2<i32, i32, MAX_KEYS>>>) + Copy,
    ) -> usize {
        KnaMapEraseIfClosure::<
            i32,
            i32,
            MAX_KEYS,
            KnaMapTestRunRandomizedDifferentialAgainstStdMapClosure_4<KnaMap_2<i32, i32, MAX_KEYS, N>>,
        >::call(self, leaf, unshared, unshare_fn)
    }
}

#[cfg(feature = "unittests")]
impl Call_2<4> for KnaMapEraseIfClosure<i32, i32, 4, KnaMapTestCopyOnWriteAndPoolFreelistReuseTestTestBodyClosure> {
    #[inline(always)]
    unsafe fn call(
        &self,
        leaf: Ptr<Ptr<LeafNode_2<i32, i32, 4>>>,
        unshared: bool,
        unshare_fn: impl Fn(Ptr<Ptr<LeafNode_2<i32, i32, 4>>>) + Copy,
    ) -> usize {
        KnaMapEraseIfClosure::<i32, i32, 4, KnaMapTestCopyOnWriteAndPoolFreelistReuseTestTestBodyClosure>::call(
            self, leaf, unshared, unshare_fn,
        )
    }
}

#[cfg(feature = "unittests")]
impl Call_2<4>
    for KnaMapEraseIfClosure<i32, i32, 4, KnaMapTestEraseAllInSharedLeafDoesNotAllocateNewLeafTestTestBodyClosure>
{
    #[inline(always)]
    unsafe fn call(
        &self,
        leaf: Ptr<Ptr<LeafNode_2<i32, i32, 4>>>,
        unshared: bool,
        unshare_fn: impl Fn(Ptr<Ptr<LeafNode_2<i32, i32, 4>>>) + Copy,
    ) -> usize {
        KnaMapEraseIfClosure::<i32, i32, 4, KnaMapTestEraseAllInSharedLeafDoesNotAllocateNewLeafTestTestBodyClosure>::call(self, leaf, unshared, unshare_fn)
    }
}

#[cfg(feature = "v8")]
impl Call<pair<Ptr<ValueNode>, Ptr<ValueNode>>, Ptr<ValueNode>>
    for KnaMapEraseIfClosureRemoveBackedgeNodesIfClosureValueNodePair
{
    #[inline(always)]
    unsafe fn call(
        &self,
        leaf: Ptr<Ptr<LeafNode<pair<Ptr<ValueNode>, Ptr<ValueNode>>, Ptr<ValueNode>>>>,
        unshared: bool,
        unshare_fn: impl Fn(Ptr<Ptr<LeafNode<pair<Ptr<ValueNode>, Ptr<ValueNode>>, Ptr<ValueNode>>>>) + Copy,
    ) -> usize {
        KnaMapEraseIfClosureRemoveBackedgeNodesIfClosureValueNodePair::call(self, leaf, unshared, unshare_fn)
    }
}

#[cfg(feature = "v8")]
impl Call<tuple_3<Ptr<ValueNode>>, Ptr<ValueNode>> for KnaMapEraseIfClosureEraseClosureValueNode {
    #[inline(always)]
    unsafe fn call(
        &self,
        leaf: Ptr<Ptr<LeafNode<tuple_3<Ptr<ValueNode>>, Ptr<ValueNode>>>>,
        unshared: bool,
        unshare_fn: impl Fn(Ptr<Ptr<LeafNode<tuple_3<Ptr<ValueNode>>, Ptr<ValueNode>>>>) + Copy,
    ) -> usize {
        KnaMapEraseIfClosureEraseClosureValueNode::call(self, leaf, unshared, unshare_fn)
    }
}

#[cfg(feature = "v8")]
impl Call<tuple_3<Ptr<ValueNode>>, Ptr<ValueNode>> for KnaMapEraseIfClosureMergeForLoopClosure {
    #[inline(always)]
    unsafe fn call(
        &self,
        leaf: Ptr<Ptr<LeafNode<tuple_3<Ptr<ValueNode>>, Ptr<ValueNode>>>>,
        unshared: bool,
        unshare_fn: impl Fn(Ptr<Ptr<LeafNode<tuple_3<Ptr<ValueNode>>, Ptr<ValueNode>>>>) + Copy,
    ) -> usize {
        KnaMapEraseIfClosureMergeForLoopClosure::call(self, leaf, unshared, unshare_fn)
    }
}

#[cfg(feature = "v8")]
impl Call<tuple_3<Ptr<ValueNode>>, Ptr<ValueNode>> for KnaMapEraseIfClosureRemoveBackedgeNodesIfClosureValueNodeTuple {
    #[inline(always)]
    unsafe fn call(
        &self,
        leaf: Ptr<Ptr<LeafNode<tuple_3<Ptr<ValueNode>>, Ptr<ValueNode>>>>,
        unshared: bool,
        unshare_fn: impl Fn(Ptr<Ptr<LeafNode<tuple_3<Ptr<ValueNode>>, Ptr<ValueNode>>>>) + Copy,
    ) -> usize {
        KnaMapEraseIfClosureRemoveBackedgeNodesIfClosureValueNodeTuple::call(self, leaf, unshared, unshare_fn)
    }
}

#[cfg(feature = "v8")]
impl Call<u32, AvailableExpression> for KnaMapEraseIfClosureEraseClosureU32 {
    #[inline(always)]
    unsafe fn call(
        &self,
        leaf: Ptr<Ptr<LeafNode<u32, AvailableExpression>>>,
        unshared: bool,
        unshare_fn: impl Fn(Ptr<Ptr<LeafNode<u32, AvailableExpression>>>) + Copy,
    ) -> usize {
        KnaMapEraseIfClosureEraseClosureU32::call(self, leaf, unshared, unshare_fn)
    }
}

#[cfg(feature = "v8")]
impl Call<u32, AvailableExpression>
    for KnaMapEraseIfClosure<u32, AvailableExpression, 8, KnownNodeAspectsMergeForLoopClosure_10>
{
    #[inline(always)]
    unsafe fn call(
        &self,
        leaf: Ptr<Ptr<LeafNode<u32, AvailableExpression>>>,
        unshared: bool,
        unshare_fn: impl Fn(Ptr<Ptr<LeafNode<u32, AvailableExpression>>>) + Copy,
    ) -> usize {
        KnaMapEraseIfClosure::<u32, AvailableExpression, 8, KnownNodeAspectsMergeForLoopClosure_10>::call(
            self, leaf, unshared, unshare_fn,
        )
    }
}

#[cfg(feature = "v8")]
impl Call_3 for KnaMapEraseIfClosureDestructivelyMergeWithClosure {
    #[inline(always)]
    unsafe fn call(
        &self,
        leaf: Ptr<Ptr<LeafNodePropertyKey>>,
        unshared: bool,
        unshare_fn: impl Fn(Ptr<Ptr<LeafNodePropertyKey>>) + Copy,
    ) -> usize {
        KnaMapEraseIfClosureDestructivelyMergeWithClosure::call(self, leaf, unshared, unshare_fn)
    }
}

#[cfg(feature = "v8")]
impl Call_3 for KnaMapEraseIfClosureRemoveBackedgeNodesIfClosurePropertyKey {
    #[inline(always)]
    unsafe fn call(
        &self,
        leaf: Ptr<Ptr<LeafNodePropertyKey>>,
        unshared: bool,
        unshare_fn: impl Fn(Ptr<Ptr<LeafNodePropertyKey>>) + Copy,
    ) -> usize {
        KnaMapEraseIfClosureRemoveBackedgeNodesIfClosurePropertyKey::call(self, leaf, unshared, unshare_fn)
    }
}

#[cfg(feature = "v8")]
impl Call_3 for KnaMapEraseIfClosureKnownNodeAspectsClosure {
    #[inline(always)]
    unsafe fn call(
        &self,
        leaf: Ptr<Ptr<LeafNodePropertyKey>>,
        unshared: bool,
        unshare_fn: impl Fn(Ptr<Ptr<LeafNodePropertyKey>>) + Copy,
    ) -> usize {
        KnaMapEraseIfClosureKnownNodeAspectsClosure::call(self, leaf, unshared, unshare_fn)
    }
}

#[cfg(feature = "v8")]
impl Call<Ptr<ValueNode>, Ptr<ValueNode>>
    for KnaMapEraseIfClosure<
        Ptr<ValueNode>,
        Ptr<ValueNode>,
        8,
        KnaMapDestructivelyMergeWithClosureValueNodeMergeForLoopClosureRef,
    >
{
    #[inline(always)]
    unsafe fn call(
        &self,
        leaf: Ptr<Ptr<LeafNode<Ptr<ValueNode>, Ptr<ValueNode>>>>,
        unshared: bool,
        unshare_fn: impl Fn(Ptr<Ptr<LeafNode<Ptr<ValueNode>, Ptr<ValueNode>>>>) + Copy,
    ) -> usize {
        KnaMapEraseIfClosure::<
            Ptr<ValueNode>,
            Ptr<ValueNode>,
            8,
            KnaMapDestructivelyMergeWithClosureValueNodeMergeForLoopClosureRef,
        >::call(self, leaf, unshared, unshare_fn)
    }
}

#[cfg(feature = "v8")]
impl Call<Ptr<ValueNode>, Ptr<ValueNode>>
    for KnaMapEraseIfClosure<Ptr<ValueNode>, Ptr<ValueNode>, 8, KnownNodeAspectsMergeForLoopClosure_12>
{
    #[inline(always)]
    unsafe fn call(
        &self,
        leaf: Ptr<Ptr<LeafNode<Ptr<ValueNode>, Ptr<ValueNode>>>>,
        unshared: bool,
        unshare_fn: impl Fn(Ptr<Ptr<LeafNode<Ptr<ValueNode>, Ptr<ValueNode>>>>) + Copy,
    ) -> usize {
        KnaMapEraseIfClosure::<Ptr<ValueNode>, Ptr<ValueNode>, 8, KnownNodeAspectsMergeForLoopClosure_12>::call(
            self, leaf, unshared, unshare_fn,
        )
    }
}

#[cfg(feature = "v8")]
impl Call<Ptr<ValueNode>, Ptr<ValueNode>>
    for KnaMapEraseIfClosure<Ptr<ValueNode>, Ptr<ValueNode>, 8, KnownNodeAspectsRemoveBackedgeNodesIfClosure_3>
{
    #[inline(always)]
    unsafe fn call(
        &self,
        leaf: Ptr<Ptr<LeafNode<Ptr<ValueNode>, Ptr<ValueNode>>>>,
        unshared: bool,
        unshare_fn: impl Fn(Ptr<Ptr<LeafNode<Ptr<ValueNode>, Ptr<ValueNode>>>>) + Copy,
    ) -> usize {
        KnaMapEraseIfClosure::<Ptr<ValueNode>, Ptr<ValueNode>, 8, KnownNodeAspectsRemoveBackedgeNodesIfClosure_3>::call(
            self, leaf, unshared, unshare_fn,
        )
    }
}

#[cfg(feature = "v8")]
impl Call<Ptr<ValueNode>, Ptr<ValueNode>>
    for KnaMapEraseIfClosure<
        Ptr<ValueNode>,
        Ptr<ValueNode>,
        8,
        KnownNodeAspectsClearUnstableNodeAspectsForElementsTransitionClosure_2,
    >
{
    #[inline(always)]
    unsafe fn call(
        &self,
        leaf: Ptr<Ptr<LeafNode<Ptr<ValueNode>, Ptr<ValueNode>>>>,
        unshared: bool,
        unshare_fn: impl Fn(Ptr<Ptr<LeafNode<Ptr<ValueNode>, Ptr<ValueNode>>>>) + Copy,
    ) -> usize {
        KnaMapEraseIfClosure::<
            Ptr<ValueNode>,
            Ptr<ValueNode>,
            8,
            KnownNodeAspectsClearUnstableNodeAspectsForElementsTransitionClosure_2,
        >::call(self, leaf, unshared, unshare_fn)
    }
}

#[cfg(feature = "v8")]
impl Call<Ptr<ValueNode>, Ptr<ValueNode>>
    for KnaMapEraseIfClosure<Ptr<ValueNode>, Ptr<ValueNode>, 8, KnownNodeAspectsClosure_2>
{
    #[inline(always)]
    unsafe fn call(
        &self,
        leaf: Ptr<Ptr<LeafNode<Ptr<ValueNode>, Ptr<ValueNode>>>>,
        unshared: bool,
        unshare_fn: impl Fn(Ptr<Ptr<LeafNode<Ptr<ValueNode>, Ptr<ValueNode>>>>) + Copy,
    ) -> usize {
        KnaMapEraseIfClosure::<Ptr<ValueNode>, Ptr<ValueNode>, 8, KnownNodeAspectsClosure_2>::call(
            self, leaf, unshared, unshare_fn,
        )
    }
}

pub trait Call_4<Value, const MAX_KEYS: usize>: Sized {
    unsafe fn call(
        &self,
        leaf: Ptr<Ptr<LeafNode_2<i32, Value, MAX_KEYS>>>,
        unshared: bool,
        unshare_fn: impl Fn(Ptr<Ptr<LeafNode_2<i32, Value, MAX_KEYS>>>) + Copy,
    ) -> usize;
}

#[cfg(feature = "v8")]
pub trait Call_5<Value>: Sized {
    unsafe fn call(
        &self,
        leaf: Ptr<Ptr<LeafNode<Ptr<ValueNode>, Value>>>,
        unshared: bool,
        unshare_fn: impl Fn(Ptr<Ptr<LeafNode<Ptr<ValueNode>, Value>>>) + Copy,
    ) -> usize;
}

pub trait CanSkipSharedRange<Iter, T, const NEVER_KEEP_LHS_ONLY: bool, const IS_DEFAULT_MERGE: bool, MergeFunc>:
    Sized
{
    unsafe fn can_skip_shared_range(first: Iter, last: Iter, merge: T) -> bool;
}

pub trait CanSkipSharedRangeValueNode<Iter, T, const NEVER_KEEP_LHS_ONLY: bool, const IS_DEFAULT_MERGE: bool, MergeFunc>:
    Sized
{
    unsafe fn can_skip_shared_range(first: Iter, last: Iter, merge: T) -> bool;
}

#[cfg(feature = "unittests")]
pub trait CanSkipSharedRangeU32<MergeFunc>: Sized {
    unsafe fn can_skip_shared_range(
        first: Ptr<pair<u32, MockAvailableExpression>>,
        last: Ptr<pair<u32, MockAvailableExpression>>,
        merge: Ptr<MergeFunc>,
    ) -> bool;
}

#[cfg(feature = "unittests")]
pub trait CanSkipSharedRangeConstIterator<MergeFunc>: Sized {
    unsafe fn can_skip_shared_range(
        first: KnaMapConstIteratorMockAvailableExpression,
        last: KnaMapConstIteratorMockAvailableExpression,
        merge: Ptr<MergeFunc>,
    ) -> bool;
}

#[cfg(feature = "v8")]
rt::forward!(KnaMapValueNodePair as DestructivelyMergeWith<DefaultMergeFunc, NeverKeepLhsOnly, DefaultMergeFunc, NeverKeepLhsOnly>: destructively_merge_with(&self, rhs: Ptr<KnaMapValueNodePair>, merge: Ptr<DefaultMergeFunc>, keep_lhs_only: Ptr<NeverKeepLhsOnly>) = Self::destructively_merge_with);
#[cfg(feature = "v8")]
rt::forward!(KnaMapValueNodeTuple as DestructivelyMergeWith<KnownNodeAspectsMergeForLoopClosure_6, NeverKeepLhsOnly, KnownNodeAspectsMergeForLoopClosure_6, NeverKeepLhsOnly>: destructively_merge_with(&self, rhs: Ptr<KnaMapValueNodeTuple>, merge: Ptr<KnownNodeAspectsMergeForLoopClosure_6>, keep_lhs_only: Ptr<NeverKeepLhsOnly>) = Self::destructively_merge_with::<KnownNodeAspectsMergeForLoopClosure_6>);
#[cfg(feature = "v8")]
rt::forward!(KnaMapValueNodeTuple as DestructivelyMergeWith<KnownNodeAspectsMergeForLoopClosure_7, NeverKeepLhsOnly, KnownNodeAspectsMergeForLoopClosure_7, NeverKeepLhsOnly>: destructively_merge_with(&self, rhs: Ptr<KnaMapValueNodeTuple>, merge: Ptr<KnownNodeAspectsMergeForLoopClosure_7>, keep_lhs_only: Ptr<NeverKeepLhsOnly>) = Self::destructively_merge_with::<KnownNodeAspectsMergeForLoopClosure_7>);
#[cfg(feature = "v8")]
rt::forward!(KnaMapValueNodeTuple as DestructivelyMergeWith<DefaultMergeFunc, NeverKeepLhsOnly, DefaultMergeFunc, NeverKeepLhsOnly>: destructively_merge_with(&self, rhs: Ptr<KnaMapValueNodeTuple>, merge: Ptr<DefaultMergeFunc>, keep_lhs_only: Ptr<NeverKeepLhsOnly>) = Self::destructively_merge_with_i32);
#[cfg(feature = "v8")]
rt::forward!(KnaMap<u32, AvailableExpression, 8, 9> as DestructivelyMergeWith<KnownNodeAspectsMergeClosure_2, NeverKeepLhsOnly, KnownNodeAspectsMergeClosure_2, NeverKeepLhsOnly>: destructively_merge_with(&self, rhs: Ptr<KnaMap<u32, AvailableExpression, 8, 9>>, merge: Ptr<KnownNodeAspectsMergeClosure_2>, keep_lhs_only: Ptr<NeverKeepLhsOnly>) = Self::destructively_merge_with);

#[cfg(feature = "v8")]
impl<T: Copy> DestructivelyMergeWith<T, NeverKeepLhsOnly, Ptr<T>, NeverKeepLhsOnly> for KnaMapPropertyKey
where
    KnaMapDestructivelyMergeWithClosure<
        PropertyKey,
        KnaMap<Ptr<ValueNode>, Ptr<ValueNode>, 8, 9>,
        8,
        Ptr<T>,
        NeverKeepLhsOnly,
        T,
    >: CallWithValue,
{
    #[inline(always)]
    unsafe fn destructively_merge_with(
        &self,
        rhs: Ptr<KnaMapPropertyKey>,
        merge: Ptr<T>,
        keep_lhs_only: Ptr<NeverKeepLhsOnly>,
    ) {
        KnaMapPropertyKey::destructively_merge_with::<T>(self, rhs, merge, keep_lhs_only)
    }
}

#[cfg(feature = "v8")]
rt::forward!(KnaMapPropertyKey as DestructivelyMergeWith<KnownNodeAspectsMergeForLoopClosure, KnownNodeAspectsMergeForLoopClosure_4, Ptr<KnownNodeAspectsMergeForLoopClosure>, Ptr<KnownNodeAspectsMergeForLoopClosure_4>>: destructively_merge_with(&self, rhs: Ptr<KnaMapPropertyKey>, merge: Ptr<KnownNodeAspectsMergeForLoopClosure>, keep_lhs_only: Ptr<KnownNodeAspectsMergeForLoopClosure_4>) = Self::destructively_merge_with_value_node);
#[cfg(feature = "v8")]
rt::forward!(KnaMap<Ptr<ValueNode>, NodeInfo, 8, 9> as DestructivelyMergeWith<KnownNodeAspectsMergeClosure, NeverKeepLhsOnly, KnownNodeAspectsMergeClosure, NeverKeepLhsOnly>: destructively_merge_with(&self, rhs: Ptr<KnaMap<Ptr<ValueNode>, NodeInfo, 8, 9>>, merge: Ptr<KnownNodeAspectsMergeClosure>, keep_lhs_only: Ptr<NeverKeepLhsOnly>) = Self::destructively_merge_with::<KnownNodeAspectsMergeClosure>);
#[cfg(feature = "v8")]
rt::forward!(KnaMap<Ptr<ValueNode>, Ptr<ValueNode>, 8, 9> as DestructivelyMergeWith<KnownNodeAspectsMergeForLoopClosure_5, NeverKeepLhsOnly, KnownNodeAspectsMergeForLoopClosure_5, NeverKeepLhsOnly>: destructively_merge_with(&self, rhs: Ptr<KnaMap<Ptr<ValueNode>, Ptr<ValueNode>, 8, 9>>, merge: Ptr<KnownNodeAspectsMergeForLoopClosure_5>, keep_lhs_only: Ptr<NeverKeepLhsOnly>) = Self::destructively_merge_with::<KnownNodeAspectsMergeForLoopClosure_5>);
#[cfg(feature = "v8")]
rt::forward!(KnaMap<Ptr<ValueNode>, Ptr<ValueNode>, 8, 9> as DestructivelyMergeWith<KnownNodeAspectsMergeForLoopClosure_3, KnownNodeAspectsMergeForLoopClosure_2, Ptr<KnownNodeAspectsMergeForLoopClosure_3>, Ptr<KnownNodeAspectsMergeForLoopClosure_2>>: destructively_merge_with(&self, rhs: Ptr<KnaMap<Ptr<ValueNode>, Ptr<ValueNode>, 8, 9>>, merge: Ptr<KnownNodeAspectsMergeForLoopClosure_3>, keep_lhs_only: Ptr<KnownNodeAspectsMergeForLoopClosure_2>) = Self::destructively_merge_with_merge_for_loop_closure);
#[cfg(feature = "v8")]
rt::forward!(KnaMap<Ptr<ValueNode>, Ptr<ValueNode>, 8, 9> as DestructivelyMergeWith<DefaultMergeFunc, NeverKeepLhsOnly, DefaultMergeFunc, NeverKeepLhsOnly>: destructively_merge_with(&self, rhs: Ptr<KnaMap<Ptr<ValueNode>, Ptr<ValueNode>, 8, 9>>, merge: Ptr<DefaultMergeFunc>, keep_lhs_only: Ptr<NeverKeepLhsOnly>) = Self::destructively_merge_with_default_merge_func);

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
pub type KnaMapDestructivelyMergeWithClosureValueNodeKnaMapMergeForLoopClosureMergeForLoopClosure =
    KnaMapDestructivelyMergeWithClosure_3<
        PropertyKey,
        KnaMap<Ptr<ValueNode>, Ptr<ValueNode>, 8, 9>,
        8,
        Ptr<KnownNodeAspectsMergeForLoopClosure>,
        Ptr<KnownNodeAspectsMergeForLoopClosure_4>,
        KnownNodeAspectsMergeForLoopClosure_4,
    >;

#[cfg(feature = "v8")]
pub type KnaMapDestructivelyMergeWithClosureValueNodeMergeForLoopClosureRef = KnaMapDestructivelyMergeWithClosure_3<
    Ptr<ValueNode>,
    Ptr<ValueNode>,
    8,
    Ptr<KnownNodeAspectsMergeForLoopClosure_3>,
    Ptr<KnownNodeAspectsMergeForLoopClosure_2>,
    KnownNodeAspectsMergeForLoopClosure_2,
>;

#[cfg(feature = "unittests")]
pub type KnaMapDestructivelyMergeWithClosureMockAvailableExpression = KnaMapDestructivelyMergeWithClosure<
    u32,
    MockAvailableExpression,
    4,
    KnaMapTestDestructivelyMergeWithNodeInfoAndAvailableExpressionFlavorsTestTestBodyClosure_4,
    NeverKeepLhsOnly,
>;

#[cfg(feature = "unittests")]
pub type KnaMapDestructivelyMergeWithClosureMockNodeInfo = KnaMapDestructivelyMergeWithClosure<
    i32,
    MockNodeInfo,
    4,
    KnaMapTestDestructivelyMergeWithNodeInfoAndAvailableExpressionFlavorsTestTestBodyClosure,
    NeverKeepLhsOnly,
>;

#[cfg(feature = "v8")]
pub type KnaMapDestructivelyMergeWithClosureAvailableExpression =
    KnaMapDestructivelyMergeWithClosure<u32, AvailableExpression, 8, KnownNodeAspectsMergeClosure_2, NeverKeepLhsOnly>;

#[cfg(feature = "v8")]
pub type KnaMapDestructivelyMergeWithClosureValueNodeMergeForLoopClosureTuple = KnaMapDestructivelyMergeWithClosure<
    tuple_3<Ptr<ValueNode>>,
    Ptr<ValueNode>,
    8,
    KnownNodeAspectsMergeForLoopClosure_7,
    NeverKeepLhsOnly,
>;

#[cfg(feature = "v8")]
pub type KnaMapDestructivelyMergeWithClosureValueNodeKnaMapMergeForLoopClosureNeverKeepLhsOnly =
    KnaMapDestructivelyMergeWithClosure<
        PropertyKey,
        KnaMap<Ptr<ValueNode>, Ptr<ValueNode>, 8, 9>,
        8,
        Ptr<KnownNodeAspectsMergeForLoopClosure_9>,
        NeverKeepLhsOnly,
        KnownNodeAspectsMergeForLoopClosure_9,
    >;

#[cfg(feature = "unittests")]
pub type KnaMapDestructivelyMergeWithClosureMockNodeInfo_2 = KnaMapDestructivelyMergeWithClosure<
    i32,
    MockNodeInfo,
    4,
    KnaMapTestDestructivelyMergeWithNodeInfoAndAvailableExpressionFlavorsTestTestBodyClosure_2,
    NeverKeepLhsOnly,
>;

#[cfg(feature = "unittests")]
pub type KnaMapDestructivelyMergeWithClosureI32RunRandomizedDifferentialAgainstStdMapClosureNeverKeepLhsOnly_2 =
    KnaMapDestructivelyMergeWithClosure<
        i32,
        i32,
        8,
        KnaMapTestRunRandomizedDifferentialAgainstStdMapClosure8_3,
        NeverKeepLhsOnly,
    >;

#[cfg(feature = "v8")]
pub type KnaMapDestructivelyMergeWithClosureValueNodeMergeForLoopClosureRef_2 = KnaMapDestructivelyMergeWithClosure<
    Ptr<ValueNode>,
    Ptr<ValueNode>,
    8,
    Ptr<KnownNodeAspectsMergeForLoopClosure_3>,
    Ptr<KnownNodeAspectsMergeForLoopClosure_2>,
    KnownNodeAspectsMergeForLoopClosure_3,
>;

#[cfg(feature = "unittests")]
pub type KnaMapDestructivelyMergeWithClosureI32RunRandomizedDifferentialAgainstStdMapClosureRunRandomizedDifferentialAgainstStdMapClosure_3 =
    KnaMapDestructivelyMergeWithClosure<
        i32,
        i32,
        4,
        KnaMapTestRunRandomizedDifferentialAgainstStdMapClosure4_4,
        KnaMapTestRunRandomizedDifferentialAgainstStdMapClosure4_5,
    >;

#[cfg(feature = "v8")]
pub type KnaMapDestructivelyMergeWithClosureValueNodeKnaMapMergeForLoopClosureMergeForLoopClosure_2 =
    KnaMapDestructivelyMergeWithClosure<
        PropertyKey,
        KnaMap<Ptr<ValueNode>, Ptr<ValueNode>, 8, 9>,
        8,
        Ptr<KnownNodeAspectsMergeForLoopClosure>,
        Ptr<KnownNodeAspectsMergeForLoopClosure_4>,
        KnownNodeAspectsMergeForLoopClosure,
    >;

#[cfg(feature = "unittests")]
pub type KnaMapDestructivelyMergeWithClosureI32RunRandomizedDifferentialAgainstStdMapClosureNeverKeepLhsOnly =
    KnaMapDestructivelyMergeWithClosure<
        i32,
        i32,
        4,
        KnaMapTestRunRandomizedDifferentialAgainstStdMapClosure4_3,
        NeverKeepLhsOnly,
    >;

#[cfg(feature = "v8")]
pub type KnaMapDestructivelyMergeWithClosureValueNodeKnaMapMergeClosure = KnaMapDestructivelyMergeWithClosure<
    PropertyKey,
    KnaMap<Ptr<ValueNode>, Ptr<ValueNode>, 8, 9>,
    8,
    Ptr<KnownNodeAspectsMergeClosure_3>,
    NeverKeepLhsOnly,
    KnownNodeAspectsMergeClosure_3,
>;

#[cfg(feature = "unittests")]
pub type KnaMapDestructivelyMergeWithClosureMockAvailableExpression_2 = KnaMapDestructivelyMergeWithClosure<
    u32,
    MockAvailableExpression,
    4,
    KnaMapTestDestructivelyMergeWithNodeInfoAndAvailableExpressionFlavorsTestTestBodyClosure_3,
    NeverKeepLhsOnly,
>;

#[cfg(feature = "v8")]
pub type KnaMapDestructivelyMergeWithClosureValueNodeMergeForLoopClosureTuple_2 = KnaMapDestructivelyMergeWithClosure<
    tuple_3<Ptr<ValueNode>>,
    Ptr<ValueNode>,
    8,
    KnownNodeAspectsMergeForLoopClosure_6,
    NeverKeepLhsOnly,
>;

#[cfg(feature = "unittests")]
pub type KnaMapDestructivelyMergeWithClosureI32RunRandomizedDifferentialAgainstStdMapClosureRunRandomizedDifferentialAgainstStdMapClosure_4 =
    KnaMapDestructivelyMergeWithClosure<
        i32,
        i32,
        8,
        KnaMapTestRunRandomizedDifferentialAgainstStdMapClosure8_4,
        KnaMapTestRunRandomizedDifferentialAgainstStdMapClosure8_5,
    >;

#[cfg(feature = "v8")]
pub type KnaMapDestructivelyMergeWithClosureValueNodeDefaultMergeFunc =
    KnaMapDestructivelyMergeWithClosure<Ptr<ValueNode>, Ptr<ValueNode>, 8, DefaultMergeFunc, NeverKeepLhsOnly>;

pub type KnaMapDestructivelyMergeWithClosureI32DefaultMergeFunc =
    KnaMapDestructivelyMergeWithClosure<i32, i32, 4, DefaultMergeFunc, NeverKeepLhsOnly>;

#[cfg(feature = "v8")]
pub type KnaMapDestructivelyMergeWithClosureValueNodeDefaultMergeFuncTuple =
    KnaMapDestructivelyMergeWithClosure<tuple_3<Ptr<ValueNode>>, Ptr<ValueNode>, 8, DefaultMergeFunc, NeverKeepLhsOnly>;

#[cfg(feature = "v8")]
pub type KnaMapDestructivelyMergeWithClosureValueNodeDefaultMergeFuncPair = KnaMapDestructivelyMergeWithClosure<
    pair<Ptr<ValueNode>, Ptr<ValueNode>>,
    Ptr<ValueNode>,
    8,
    DefaultMergeFunc,
    NeverKeepLhsOnly,
>;

#[cfg(feature = "v8")]
pub type KnaMapDestructivelyMergeWithClosureNodeInfo =
    KnaMapDestructivelyMergeWithClosure<Ptr<ValueNode>, NodeInfo, 8, KnownNodeAspectsMergeClosure, NeverKeepLhsOnly>;

#[cfg(feature = "v8")]
pub type KnaMapDestructivelyMergeWithClosureValueNodeMergeForLoopClosure = KnaMapDestructivelyMergeWithClosure<
    Ptr<ValueNode>,
    Ptr<ValueNode>,
    8,
    KnownNodeAspectsMergeForLoopClosure_5,
    NeverKeepLhsOnly,
>;

#[cfg(feature = "unittests")]
pub type KnaMapDestructivelyMergeWithClosureI32KnaMap = KnaMapDestructivelyMergeWithClosure<
    i32,
    KnaMap_2<i32, i32, 4, 5>,
    4,
    KnaMapTestFindConstVsMutableAndSharedInnerMapDestructiveMergeTestTestBodyClosure,
    NeverKeepLhsOnly,
>;

#[cfg(feature = "v8")]
rt::forward!(KnaMapDestructivelyMergeWithClosureValueNodeMergeForLoopClosureTuple_2 as CallWithValueValueNode: call(&self, k: Ptr<tuple_3<Ptr<ValueNode>>>, lhs_val: Ptr<Ptr<ValueNode>>, rhs_val: Ptr<Ptr<ValueNode>>) -> bool = Self::call);
#[cfg(feature = "v8")]
rt::forward!(KnaMapDestructivelyMergeWithClosureValueNodeMergeForLoopClosureTuple as CallWithValueValueNode: call(&self, k: Ptr<tuple_3<Ptr<ValueNode>>>, lhs_val: Ptr<Ptr<ValueNode>>, rhs_val: Ptr<Ptr<ValueNode>>) -> bool = Self::call);
#[cfg(feature = "unittests")]
rt::forward!(KnaMapDestructivelyMergeWithClosureMockAvailableExpression_2 as CallWithValueU32: call(&self, k: Ptr<u32>, lhs_val: MockAvailableExpression, rhs_val: MockAvailableExpression) -> bool = Self::call);
#[cfg(feature = "unittests")]
rt::forward!(KnaMapDestructivelyMergeWithClosureMockAvailableExpression as CallWithValueU32: call(&self, k: Ptr<u32>, lhs_val: MockAvailableExpression, rhs_val: MockAvailableExpression) -> bool = Self::call);
#[cfg(feature = "v8")]
rt::forward!(KnaMapDestructivelyMergeWithClosureValueNodeKnaMapMergeClosure as CallWithValue: call(&self, k: PropertyKey, lhs_val: Ptr<KnaMap<Ptr<ValueNode>, Ptr<ValueNode>, 8, 9>>, rhs_val: Ptr<KnaMap<Ptr<ValueNode>, Ptr<ValueNode>, 8, 9>>) -> bool = Self::call);
#[cfg(feature = "v8")]
rt::forward!(KnaMapDestructivelyMergeWithClosureValueNodeKnaMapMergeForLoopClosureNeverKeepLhsOnly as CallWithValue: call(&self, k: PropertyKey, lhs_val: Ptr<KnaMap<Ptr<ValueNode>, Ptr<ValueNode>, 8, 9>>, rhs_val: Ptr<KnaMap<Ptr<ValueNode>, Ptr<ValueNode>, 8, 9>>) -> bool = Self::call);

#[cfg(feature = "v8")]
pub trait CallWithValueValueNode: Sized {
    unsafe fn call(
        &self,
        k: Ptr<tuple_3<Ptr<ValueNode>>>,
        lhs_val: Ptr<Ptr<ValueNode>>,
        rhs_val: Ptr<Ptr<ValueNode>>,
    ) -> bool;
}

#[cfg(feature = "unittests")]
pub trait CallWithValueU32: Sized {
    unsafe fn call(&self, k: Ptr<u32>, lhs_val: MockAvailableExpression, rhs_val: MockAvailableExpression) -> bool;
}

#[cfg(feature = "v8")]
pub trait CallWithValue: Sized {
    unsafe fn call(
        &self,
        k: PropertyKey,
        lhs_val: Ptr<KnaMap<Ptr<ValueNode>, Ptr<ValueNode>, 8, 9>>,
        rhs_val: Ptr<KnaMap<Ptr<ValueNode>, Ptr<ValueNode>, 8, 9>>,
    ) -> bool;
}

#[cfg(feature = "unittests")]
pub type KnaMapDestructivelyMergeWithClosureI32KnaMap_2 = KnaMapDestructivelyMergeWithClosure_2<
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
pub type KnaMapDestructivelyMergeWithClosureAvailableExpression_2 = KnaMapDestructivelyMergeWithClosure_2<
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
pub type KnaMapDestructivelyMergeWithClosureMockAvailableExpression_4 = KnaMapDestructivelyMergeWithClosure_2<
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
pub type KnaMapDestructivelyMergeWithClosureMockAvailableExpression_3 = KnaMapDestructivelyMergeWithClosure_2<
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
    KnaMapDestructivelyMergeWithClosure_2<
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
    KnaMapDestructivelyMergeWithClosure_2<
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
pub type KnaMapDestructivelyMergeWithClosureValueNodeDefaultMergeFuncPair_2 = KnaMapDestructivelyMergeWithClosure_2<
    pair<Ptr<ValueNode>, Ptr<ValueNode>>,
    Ptr<ValueNode>,
    8,
    DefaultMergeFunc,
    NeverKeepLhsOnly,
    LeafNode<pair<Ptr<ValueNode>, Ptr<ValueNode>>, Ptr<ValueNode>>,
    DefaultMergeFunc,
    NeverKeepLhsOnly,
    9,
>;

#[cfg(feature = "unittests")]
pub type KnaMapDestructivelyMergeWithClosureI32RunRandomizedDifferentialAgainstStdMapClosureRunRandomizedDifferentialAgainstStdMapClosure_6 =
    KnaMapDestructivelyMergeWithClosure_2<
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
    KnaMapDestructivelyMergeWithClosure_2<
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
pub type KnaMapDestructivelyMergeWithClosureI32DefaultMergeFunc_2 = KnaMapDestructivelyMergeWithClosure_2<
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
pub type KnaMapDestructivelyMergeWithClosureValueNodeDefaultMergeFunc_2 = KnaMapDestructivelyMergeWithClosure_2<
    Ptr<ValueNode>,
    Ptr<ValueNode>,
    8,
    DefaultMergeFunc,
    NeverKeepLhsOnly,
    LeafNode<Ptr<ValueNode>, Ptr<ValueNode>>,
    DefaultMergeFunc,
    NeverKeepLhsOnly,
    9,
>;

#[cfg(feature = "v8")]
pub type KnaMapDestructivelyMergeWithClosureValueNodeMergeForLoopClosureRef_3 = KnaMapDestructivelyMergeWithClosure_2<
    Ptr<ValueNode>,
    Ptr<ValueNode>,
    8,
    Ptr<KnownNodeAspectsMergeForLoopClosure_3>,
    Ptr<KnownNodeAspectsMergeForLoopClosure_2>,
    LeafNode<Ptr<ValueNode>, Ptr<ValueNode>>,
    KnownNodeAspectsMergeForLoopClosure_3,
    KnownNodeAspectsMergeForLoopClosure_2,
    9,
>;

#[cfg(feature = "v8")]
pub type KnaMapDestructivelyMergeWithClosureValueNodeMergeForLoopClosure_2 = KnaMapDestructivelyMergeWithClosure_2<
    Ptr<ValueNode>,
    Ptr<ValueNode>,
    8,
    KnownNodeAspectsMergeForLoopClosure_5,
    NeverKeepLhsOnly,
    LeafNode<Ptr<ValueNode>, Ptr<ValueNode>>,
    KnownNodeAspectsMergeForLoopClosure_5,
    NeverKeepLhsOnly,
    9,
>;

#[cfg(feature = "v8")]
pub type KnaMapDestructivelyMergeWithClosureValueNodeKnaMapMergeForLoopClosureMergeForLoopClosure_3 =
    KnaMapDestructivelyMergeWithClosure_2<
        PropertyKey,
        KnaMap<Ptr<ValueNode>, Ptr<ValueNode>, 8, 9>,
        8,
        Ptr<KnownNodeAspectsMergeForLoopClosure>,
        Ptr<KnownNodeAspectsMergeForLoopClosure_4>,
        LeafNodePropertyKey,
        KnownNodeAspectsMergeForLoopClosure,
        KnownNodeAspectsMergeForLoopClosure_4,
        9,
    >;

#[cfg(feature = "v8")]
pub type KnaMapDestructivelyMergeWithClosureValueNodeKnaMapMergeForLoopClosureNeverKeepLhsOnly_2 =
    KnaMapDestructivelyMergeWithClosure_2<
        PropertyKey,
        KnaMap<Ptr<ValueNode>, Ptr<ValueNode>, 8, 9>,
        8,
        Ptr<KnownNodeAspectsMergeForLoopClosure_9>,
        NeverKeepLhsOnly,
        LeafNodePropertyKey,
        KnownNodeAspectsMergeForLoopClosure_9,
        NeverKeepLhsOnly,
        9,
    >;

#[cfg(feature = "v8")]
pub type KnaMapDestructivelyMergeWithClosureValueNodeKnaMapMergeClosure_2 = KnaMapDestructivelyMergeWithClosure_2<
    PropertyKey,
    KnaMap<Ptr<ValueNode>, Ptr<ValueNode>, 8, 9>,
    8,
    Ptr<KnownNodeAspectsMergeClosure_3>,
    NeverKeepLhsOnly,
    LeafNodePropertyKey,
    KnownNodeAspectsMergeClosure_3,
    NeverKeepLhsOnly,
    9,
>;

#[cfg(feature = "v8")]
pub type KnaMapDestructivelyMergeWithClosureNodeInfo_2 = KnaMapDestructivelyMergeWithClosure_2<
    Ptr<ValueNode>,
    NodeInfo,
    8,
    KnownNodeAspectsMergeClosure,
    NeverKeepLhsOnly,
    LeafNode<Ptr<ValueNode>, NodeInfo>,
    KnownNodeAspectsMergeClosure,
    NeverKeepLhsOnly,
    9,
>;

#[cfg(feature = "v8")]
pub type KnaMapDestructivelyMergeWithClosureValueNodeMergeForLoopClosureTuple_4 = KnaMapDestructivelyMergeWithClosure_2<
    tuple_3<Ptr<ValueNode>>,
    Ptr<ValueNode>,
    8,
    KnownNodeAspectsMergeForLoopClosure_7,
    NeverKeepLhsOnly,
    LeafNode<tuple_3<Ptr<ValueNode>>, Ptr<ValueNode>>,
    KnownNodeAspectsMergeForLoopClosure_7,
    NeverKeepLhsOnly,
    9,
>;

#[cfg(feature = "v8")]
pub type KnaMapDestructivelyMergeWithClosureValueNodeDefaultMergeFuncTuple_2 = KnaMapDestructivelyMergeWithClosure_2<
    tuple_3<Ptr<ValueNode>>,
    Ptr<ValueNode>,
    8,
    DefaultMergeFunc,
    NeverKeepLhsOnly,
    LeafNode<tuple_3<Ptr<ValueNode>>, Ptr<ValueNode>>,
    DefaultMergeFunc,
    NeverKeepLhsOnly,
    9,
>;

#[cfg(feature = "v8")]
pub type KnaMapDestructivelyMergeWithClosureValueNodeMergeForLoopClosureTuple_3 = KnaMapDestructivelyMergeWithClosure_2<
    tuple_3<Ptr<ValueNode>>,
    Ptr<ValueNode>,
    8,
    KnownNodeAspectsMergeForLoopClosure_6,
    NeverKeepLhsOnly,
    LeafNode<tuple_3<Ptr<ValueNode>>, Ptr<ValueNode>>,
    KnownNodeAspectsMergeForLoopClosure_6,
    NeverKeepLhsOnly,
    9,
>;

#[cfg(feature = "unittests")]
pub type KnaMapDestructivelyMergeWithClosureMockNodeInfo_3 = KnaMapDestructivelyMergeWithClosure_2<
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
pub type KnaMapDestructivelyMergeWithClosureMockNodeInfo_4 = KnaMapDestructivelyMergeWithClosure_2<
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
impl<const MAX_KEYS: usize, const N: usize> Call_4<i32, MAX_KEYS>
    for KnaMapDestructivelyMergeWithClosure_2<
        i32,
        i32,
        MAX_KEYS,
        KnaMapTestRunRandomizedDifferentialAgainstStdMapClosure_3<KnaMap_2<i32, i32, MAX_KEYS, N>>,
        NeverKeepLhsOnly,
        LeafNode_2<i32, i32, MAX_KEYS>,
        KnaMapTestRunRandomizedDifferentialAgainstStdMapClosure_3<KnaMap_2<i32, i32, MAX_KEYS, N>>,
        NeverKeepLhsOnly,
        N,
    >
{
    #[inline(always)]
    unsafe fn call(
        &self,
        leaf: Ptr<Ptr<LeafNode_2<i32, i32, MAX_KEYS>>>,
        unshared: bool,
        unshare_fn: impl Fn(Ptr<Ptr<LeafNode_2<i32, i32, MAX_KEYS>>>) + Copy,
    ) -> usize {
        KnaMapDestructivelyMergeWithClosure_2::<
            i32,
            i32,
            MAX_KEYS,
            KnaMapTestRunRandomizedDifferentialAgainstStdMapClosure_3<KnaMap_2<i32, i32, MAX_KEYS, N>>,
            NeverKeepLhsOnly,
            LeafNode_2<i32, i32, MAX_KEYS>,
            KnaMapTestRunRandomizedDifferentialAgainstStdMapClosure_3<KnaMap_2<i32, i32, MAX_KEYS, N>>,
            NeverKeepLhsOnly,
            N,
        >::call(self, leaf, unshared, unshare_fn)
    }
}

#[cfg(feature = "unittests")]
impl Call_4<MockNodeInfo, 4> for KnaMapDestructivelyMergeWithClosureMockNodeInfo_3 {
    #[inline(always)]
    unsafe fn call(
        &self,
        leaf: Ptr<Ptr<LeafNode_2<i32, MockNodeInfo, 4>>>,
        unshared: bool,
        unshare_fn: impl Fn(Ptr<Ptr<LeafNode_2<i32, MockNodeInfo, 4>>>) + Copy,
    ) -> usize {
        KnaMapDestructivelyMergeWithClosureMockNodeInfo_3::call(self, leaf, unshared, unshare_fn)
    }
}

#[cfg(feature = "unittests")]
impl Call_4<MockNodeInfo, 4> for KnaMapDestructivelyMergeWithClosureMockNodeInfo_4 {
    #[inline(always)]
    unsafe fn call(
        &self,
        leaf: Ptr<Ptr<LeafNode_2<i32, MockNodeInfo, 4>>>,
        unshared: bool,
        unshare_fn: impl Fn(Ptr<Ptr<LeafNode_2<i32, MockNodeInfo, 4>>>) + Copy,
    ) -> usize {
        KnaMapDestructivelyMergeWithClosureMockNodeInfo_4::call(self, leaf, unshared, unshare_fn)
    }
}

#[cfg(feature = "v8")]
impl Call_5<NodeInfo> for KnaMapDestructivelyMergeWithClosureNodeInfo_2 {
    #[inline(always)]
    unsafe fn call(
        &self,
        leaf: Ptr<Ptr<LeafNode<Ptr<ValueNode>, NodeInfo>>>,
        unshared: bool,
        unshare_fn: impl Fn(Ptr<Ptr<LeafNode<Ptr<ValueNode>, NodeInfo>>>) + Copy,
    ) -> usize {
        KnaMapDestructivelyMergeWithClosureNodeInfo_2::call(self, leaf, unshared, unshare_fn)
    }
}

#[cfg(feature = "v8")]
impl Call_5<Ptr<ValueNode>> for KnaMapDestructivelyMergeWithClosureValueNodeMergeForLoopClosure_2 {
    #[inline(always)]
    unsafe fn call(
        &self,
        leaf: Ptr<Ptr<LeafNode<Ptr<ValueNode>, Ptr<ValueNode>>>>,
        unshared: bool,
        unshare_fn: impl Fn(Ptr<Ptr<LeafNode<Ptr<ValueNode>, Ptr<ValueNode>>>>) + Copy,
    ) -> usize {
        KnaMapDestructivelyMergeWithClosureValueNodeMergeForLoopClosure_2::call(self, leaf, unshared, unshare_fn)
    }
}

#[cfg(feature = "v8")]
rt::forward!(KnaMapValueNodeTuple as Includes<*mut ValueNode, MaybeNullAspectIncludesClosure>: includes(&self, bs: Ptr<KnaMapValueNodeTuple>, compare: Option<unsafe fn(*mut ValueNode, *mut ValueNode) -> bool>, is_empty: MaybeNullAspectIncludesClosure) -> bool = Self::includes);
#[cfg(feature = "v8")]
rt::forward!(KnaMap<Ptr<ValueNode>, NodeInfo, 8, 9> as Includes<*const NodeInfo, Option<unsafe fn(*const NodeInfo) -> bool>>: includes(&self, bs: Ptr<KnaMap<Ptr<ValueNode>, NodeInfo, 8, 9>>, compare: Option<unsafe fn(*const NodeInfo, *const NodeInfo) -> bool>, is_empty: Option<unsafe fn(*const NodeInfo) -> bool>) -> bool = Self::includes);

#[cfg(feature = "unittests")]
pub type TreeNodeBaseI32 = TreeNodeBase<i32, KnaMap_2<i32, i32, 4, 5>, 4>;

#[cfg(feature = "v8")]
pub type TreeNodeBasePropertyKey = TreeNodeBase<PropertyKey, KnaMap<Ptr<ValueNode>, Ptr<ValueNode>, 8, 9>>;

#[cfg(feature = "unittests")]
pub type LeafNodeI32 = LeafNode<i32, KnaMap_2<i32, i32, 4, 5>, 4>;

#[cfg(feature = "v8")]
pub type LeafNodePropertyKey = LeafNode<PropertyKey, KnaMap<Ptr<ValueNode>, Ptr<ValueNode>, 8, 9>>;

#[cfg(feature = "unittests")]
pub type InternalNodeI32 = InternalNode<i32, KnaMap_2<i32, i32, 4, 5>, 4, 5>;

#[cfg(feature = "v8")]
pub type InternalNodeValueNodePair = InternalNode<pair<Ptr<ValueNode>, Ptr<ValueNode>>, Ptr<ValueNode>, 8, 9>;

#[cfg(feature = "v8")]
pub type InternalNodeValueNodeTuple = InternalNode<tuple_3<Ptr<ValueNode>>, Ptr<ValueNode>, 8, 9>;

#[cfg(feature = "v8")]
pub type InternalNodePropertyKey = InternalNode<PropertyKey, KnaMap<Ptr<ValueNode>, Ptr<ValueNode>, 8, 9>, 8, 9>;

#[cfg(feature = "unittests")]
pub type PathEntryI32 = PathEntry<i32, KnaMap_2<i32, i32, 4, 5>, 4, 5>;

#[cfg(feature = "v8")]
pub type PathEntryValueNodePair = PathEntry<pair<Ptr<ValueNode>, Ptr<ValueNode>>, Ptr<ValueNode>, 8, 9>;

#[cfg(feature = "v8")]
pub type PathEntryValueNodeTuple = PathEntry<tuple_3<Ptr<ValueNode>>, Ptr<ValueNode>, 8, 9>;

#[cfg(feature = "v8")]
pub type PathEntryPropertyKey = PathEntry<PropertyKey, KnaMap<Ptr<ValueNode>, Ptr<ValueNode>, 8, 9>, 8, 9>;

#[cfg(feature = "unittests")]
impl<Iter: Copy, T: Copy, const N: bool, const IS_DEFAULT_MERGE: bool, U: Copy, const MAX_KEYS: usize, const N_2: usize>
    CanSkipSharedRange<Iter, T, N, IS_DEFAULT_MERGE, U> for KnaMap_2<i32, i32, MAX_KEYS, N_2>
{
    #[inline(always)]
    unsafe fn can_skip_shared_range(first: Iter, last: Iter, merge: T) -> bool {
        KnaMap_2::<i32, i32, MAX_KEYS, N_2>::can_skip_shared_range::<IS_DEFAULT_MERGE, Iter, T>(first, last, merge)
    }
}

#[cfg(feature = "unittests")]
rt::forward!(KnaMap_2<i32, MockNodeInfo, 4, 5> as CanSkipSharedRange<Ptr<pair<i32, MockNodeInfo>>, Ptr<KnaMapTestDestructivelyMergeWithNodeInfoAndAvailableExpressionFlavorsTestTestBodyClosure>, true, false, KnaMapTestDestructivelyMergeWithNodeInfoAndAvailableExpressionFlavorsTestTestBodyClosure>: can_skip_shared_range(first: Ptr<pair<i32, MockNodeInfo>>, last: Ptr<pair<i32, MockNodeInfo>>, merge: Ptr<KnaMapTestDestructivelyMergeWithNodeInfoAndAvailableExpressionFlavorsTestTestBodyClosure>) -> bool = Self::can_skip_shared_range);
#[cfg(feature = "unittests")]
rt::forward!(KnaMap_2<i32, MockNodeInfo, 4, 5> as CanSkipSharedRange<Ptr<pair<i32, MockNodeInfo>>, Ptr<KnaMapTestDestructivelyMergeWithNodeInfoAndAvailableExpressionFlavorsTestTestBodyClosure_2>, true, false, KnaMapTestDestructivelyMergeWithNodeInfoAndAvailableExpressionFlavorsTestTestBodyClosure_2>: can_skip_shared_range(first: Ptr<pair<i32, MockNodeInfo>>, last: Ptr<pair<i32, MockNodeInfo>>, merge: Ptr<KnaMapTestDestructivelyMergeWithNodeInfoAndAvailableExpressionFlavorsTestTestBodyClosure_2>) -> bool = Self::can_skip_shared_range_i32);
#[cfg(feature = "unittests")]
rt::forward!(KnaMap_2<i32, MockNodeInfo, 4, 5> as CanSkipSharedRange<KnaMapConstIteratorMockNodeInfo, Ptr<KnaMapTestDestructivelyMergeWithNodeInfoAndAvailableExpressionFlavorsTestTestBodyClosure>, true, false, KnaMapTestDestructivelyMergeWithNodeInfoAndAvailableExpressionFlavorsTestTestBodyClosure>: can_skip_shared_range(first: KnaMapConstIteratorMockNodeInfo, last: KnaMapConstIteratorMockNodeInfo, merge: Ptr<KnaMapTestDestructivelyMergeWithNodeInfoAndAvailableExpressionFlavorsTestTestBodyClosure>) -> bool = Self::can_skip_shared_range_const_iterator_i32);
#[cfg(feature = "unittests")]
rt::forward!(KnaMap_2<i32, MockNodeInfo, 4, 5> as CanSkipSharedRange<KnaMapConstIteratorMockNodeInfo, Ptr<KnaMapTestDestructivelyMergeWithNodeInfoAndAvailableExpressionFlavorsTestTestBodyClosure_2>, true, false, KnaMapTestDestructivelyMergeWithNodeInfoAndAvailableExpressionFlavorsTestTestBodyClosure_2>: can_skip_shared_range(first: KnaMapConstIteratorMockNodeInfo, last: KnaMapConstIteratorMockNodeInfo, merge: Ptr<KnaMapTestDestructivelyMergeWithNodeInfoAndAvailableExpressionFlavorsTestTestBodyClosure_2>) -> bool = Self::can_skip_shared_range_const_iterator_i32_2);

#[cfg(feature = "v8")]
impl<T: Copy, U: Copy, const N: bool, const M: bool, V: Copy, W: Copy> CanSkipSharedRangeValueNode<T, U, N, M, V>
    for KnaMap<W, Ptr<ValueNode>, 8, 9>
{
    #[inline(always)]
    unsafe fn can_skip_shared_range(first: T, last: T, merge: U) -> bool {
        KnaMap::<W, Ptr<ValueNode>, 8, 9>::can_skip_shared_range::<N, T, U>(first, last, merge)
    }
}

#[cfg(feature = "v8")]
impl<T: Copy>
    CanSkipSharedRangeValueNode<
        T,
        Ptr<KnownNodeAspectsMergeForLoopClosure>,
        false,
        false,
        KnownNodeAspectsMergeForLoopClosure,
    > for KnaMapPropertyKey
{
    #[inline(always)]
    unsafe fn can_skip_shared_range(first: T, last: T, merge: Ptr<KnownNodeAspectsMergeForLoopClosure>) -> bool {
        KnaMapPropertyKey::can_skip_shared_range::<false, T, Ptr<KnownNodeAspectsMergeForLoopClosure>>(
            first, last, merge,
        )
    }
}

#[cfg(feature = "unittests")]
rt::forward!(KnaMap_2<u32, MockAvailableExpression, 4, 5> as CanSkipSharedRangeU32<KnaMapTestDestructivelyMergeWithNodeInfoAndAvailableExpressionFlavorsTestTestBodyClosure_3>: can_skip_shared_range(first: Ptr<pair<u32, MockAvailableExpression>>, last: Ptr<pair<u32, MockAvailableExpression>>, merge: Ptr<KnaMapTestDestructivelyMergeWithNodeInfoAndAvailableExpressionFlavorsTestTestBodyClosure_3>) -> bool = Self::can_skip_shared_range);
#[cfg(feature = "unittests")]
rt::forward!(KnaMap_2<u32, MockAvailableExpression, 4, 5> as CanSkipSharedRangeU32<KnaMapTestDestructivelyMergeWithNodeInfoAndAvailableExpressionFlavorsTestTestBodyClosure_4>: can_skip_shared_range(first: Ptr<pair<u32, MockAvailableExpression>>, last: Ptr<pair<u32, MockAvailableExpression>>, merge: Ptr<KnaMapTestDestructivelyMergeWithNodeInfoAndAvailableExpressionFlavorsTestTestBodyClosure_4>) -> bool = Self::can_skip_shared_range_u32);
#[cfg(feature = "unittests")]
rt::forward!(KnaMap_2<u32, MockAvailableExpression, 4, 5> as CanSkipSharedRangeConstIterator<KnaMapTestDestructivelyMergeWithNodeInfoAndAvailableExpressionFlavorsTestTestBodyClosure_3>: can_skip_shared_range(first: KnaMapConstIteratorMockAvailableExpression, last: KnaMapConstIteratorMockAvailableExpression, merge: Ptr<KnaMapTestDestructivelyMergeWithNodeInfoAndAvailableExpressionFlavorsTestTestBodyClosure_3>) -> bool = Self::can_skip_shared_range_const_iterator_u32);
#[cfg(feature = "unittests")]
rt::forward!(KnaMap_2<u32, MockAvailableExpression, 4, 5> as CanSkipSharedRangeConstIterator<KnaMapTestDestructivelyMergeWithNodeInfoAndAvailableExpressionFlavorsTestTestBodyClosure_4>: can_skip_shared_range(first: KnaMapConstIteratorMockAvailableExpression, last: KnaMapConstIteratorMockAvailableExpression, merge: Ptr<KnaMapTestDestructivelyMergeWithNodeInfoAndAvailableExpressionFlavorsTestTestBodyClosure_4>) -> bool = Self::can_skip_shared_range_const_iterator_u32_2);
#[cfg(feature = "v8")]
rt::forward!(KnaMap<Ptr<ValueNode>, NodeInfo, 8, 9> as CanSkipSharedRangeValueNode<Ptr<pair<Ptr<ValueNode>, NodeInfo>>, Ptr<KnownNodeAspectsMergeClosure>, true, false, KnownNodeAspectsMergeClosure>: can_skip_shared_range(first: Ptr<pair<Ptr<ValueNode>, NodeInfo>>, last: Ptr<pair<Ptr<ValueNode>, NodeInfo>>, merge: Ptr<KnownNodeAspectsMergeClosure>) -> bool = Self::can_skip_shared_range_value_node_value_node);
#[cfg(feature = "v8")]
rt::forward!(KnaMap<Ptr<ValueNode>, NodeInfo, 8, 9> as CanSkipSharedRangeValueNode<KnaMapConstIteratorNodeInfo, Ptr<KnownNodeAspectsMergeClosure>, true, false, KnownNodeAspectsMergeClosure>: can_skip_shared_range(first: KnaMapConstIteratorNodeInfo, last: KnaMapConstIteratorNodeInfo, merge: Ptr<KnownNodeAspectsMergeClosure>) -> bool = Self::can_skip_shared_range_value_node_const_iterator);

pub trait Destroy: Sized {
    unsafe fn destroy(&self);
}

#[cfg(feature = "unittests")]
rt::forward!(KnaMapI32 as Release<i32, KnaMap_2<i32, i32, 4, 5>, 4>: release(&self, node: Ptr<TreeNodeBaseI32>) = Self::release_2);
#[cfg(feature = "v8")]
rt::forward!(KnaMapPropertyKey as Release<PropertyKey, KnaMap<Ptr<ValueNode>, Ptr<ValueNode>, 8, 9>, 8>: release(&self, node: Ptr<TreeNodeBasePropertyKey>) = Self::release_2);

#[cfg(feature = "v8")]
impl<T: Copy> Release<T, Ptr<ValueNode>, 8> for KnaMap<T, Ptr<ValueNode>, 8, 9> {
    #[inline(always)]
    unsafe fn release(&self, node: Ptr<TreeNodeBase<T, Ptr<ValueNode>>>) {
        KnaMap::<T, Ptr<ValueNode>, 8, 9>::release(self, node)
    }
}

#[cfg(feature = "v8")]
rt::forward!(KnaMap<u32, AvailableExpression, 8, 9> as Release<u32, AvailableExpression, 8>: release(&self, node: Ptr<TreeNodeBase<u32, AvailableExpression>>) = Self::release);
#[cfg(feature = "v8")]
rt::forward!(KnaMap<Ptr<ValueNode>, NodeInfo, 8, 9> as Release<Ptr<ValueNode>, NodeInfo, 8>: release(&self, node: Ptr<TreeNodeBase<Ptr<ValueNode>, NodeInfo>>) = Self::release);
#[cfg(feature = "unittests")]
rt::forward!(KnaMapI32 as UnshareLeaf<i32, KnaMap_2<i32, i32, 4, 5>, 4>: unshare_leaf(&self, old_leaf: Ptr<LeafNodeI32>) -> Ptr<LeafNodeI32> = Self::unshare_leaf_2);
#[cfg(feature = "v8")]
rt::forward!(KnaMapPropertyKey as UnshareLeaf<PropertyKey, KnaMap<Ptr<ValueNode>, Ptr<ValueNode>, 8, 9>, 8>: unshare_leaf(&self, old_leaf: Ptr<LeafNodePropertyKey>) -> Ptr<LeafNodePropertyKey> = Self::unshare_leaf_2);

#[cfg(feature = "v8")]
impl<T: Copy> UnshareLeaf<T, Ptr<ValueNode>, 8> for KnaMap<T, Ptr<ValueNode>, 8, 9> {
    #[inline(always)]
    unsafe fn unshare_leaf(&self, old_leaf: Ptr<LeafNode<T, Ptr<ValueNode>>>) -> Ptr<LeafNode<T, Ptr<ValueNode>>> {
        KnaMap::<T, Ptr<ValueNode>, 8, 9>::unshare_leaf(self, old_leaf)
    }
}

#[cfg(feature = "v8")]
rt::forward!(KnaMap<u32, AvailableExpression, 8, 9> as UnshareLeaf<u32, AvailableExpression, 8>: unshare_leaf(&self, old_leaf: Ptr<LeafNode<u32, AvailableExpression>>) -> Ptr<LeafNode<u32, AvailableExpression>> = Self::unshare_leaf);
#[cfg(feature = "v8")]
rt::forward!(KnaMap<Ptr<ValueNode>, NodeInfo, 8, 9> as UnshareLeaf<Ptr<ValueNode>, NodeInfo, 8>: unshare_leaf(&self, old_leaf: Ptr<LeafNode<Ptr<ValueNode>, NodeInfo>>) -> Ptr<LeafNode<Ptr<ValueNode>, NodeInfo>> = Self::unshare_leaf);

pub trait UnshareLeaf<Key, Value, const MAX_KEYS: usize>: Sized {
    unsafe fn unshare_leaf(&self, old_leaf: Ptr<LeafNode<Key, Value, MAX_KEYS>>)
    -> Ptr<LeafNode<Key, Value, MAX_KEYS>>;
}

#[cfg(feature = "unittests")]
impl<Value: Copy, const MAX_KEYS: usize, const N: usize> FindConstIteratorI32<i32, Value, MAX_KEYS, N>
    for KnaMap_2<i32, Value, MAX_KEYS, N>
{
    #[inline(always)]
    unsafe fn find_const_iterator(
        &self,
        k: Ptr<i32>,
    ) -> KnaMapConstIterator<i32, Value, MAX_KEYS, LeafNode_2<i32, Value, MAX_KEYS>, N> {
        KnaMap_2::<i32, Value, MAX_KEYS, N>::find_const_iterator(self, k)
    }
}

#[cfg(feature = "unittests")]
rt::forward!(KnaMapI32 as FindConstIterator<i32, KnaMap_2<i32, i32, 4, 5>, 4, 5>: find_const_iterator(&self, k: Ptr<i32>) -> KnaMapConstIteratorI32KnaMap = Self::find_const_iterator);
#[cfg(feature = "v8")]
rt::forward!(KnaMapValueNodePair as FindConstIterator<pair<Ptr<ValueNode>, Ptr<ValueNode>>, Ptr<ValueNode>, 8, 9>: find_const_iterator(&self, k: Ptr<pair<Ptr<ValueNode>, Ptr<ValueNode>>>) -> KnaMapConstIteratorValueNodePair = Self::find_const_iterator);
#[cfg(feature = "v8")]
rt::forward!(KnaMapValueNodeTuple as FindConstIterator<tuple_3<Ptr<ValueNode>>, Ptr<ValueNode>, 8, 9>: find_const_iterator(&self, k: Ptr<tuple_3<Ptr<ValueNode>>>) -> KnaMapConstIteratorValueNodeTuple = Self::find_const_iterator);
#[cfg(feature = "unittests")]
rt::forward!(KnaMap_2<u32, MockAvailableExpression, 4, 5> as FindConstIteratorI32<u32, MockAvailableExpression, 4, 5>: find_const_iterator(&self, k: Ptr<u32>) -> KnaMapConstIteratorMockAvailableExpression = Self::find_const_iterator);
#[cfg(feature = "v8")]
rt::forward!(KnaMap<u32, AvailableExpression, 8, 9> as FindConstIterator<u32, AvailableExpression, 8, 9>: find_const_iterator(&self, k: Ptr<u32>) -> KnaMapConstIteratorAvailableExpression = Self::find_const_iterator);
#[cfg(feature = "v8")]
rt::forward!(KnaMapPropertyKey as FindConstIterator<PropertyKey, KnaMap<Ptr<ValueNode>, Ptr<ValueNode>, 8, 9>, 8, 9>: find_const_iterator(&self, k: Ptr<PropertyKey>) -> KnaMapConstIteratorValueNodeKnaMap = Self::find_const_iterator);

#[cfg(feature = "v8")]
impl<Value: Copy> FindConstIterator<Ptr<ValueNode>, Value, 8, 9> for KnaMap<Ptr<ValueNode>, Value, 8, 9> {
    #[inline(always)]
    unsafe fn find_const_iterator(
        &self,
        k: Ptr<Ptr<ValueNode>>,
    ) -> KnaMapConstIterator<Ptr<ValueNode>, Value, 8, LeafNode<Ptr<ValueNode>, Value>, 9> {
        KnaMap::<Ptr<ValueNode>, Value, 8, 9>::find_const_iterator(self, k)
    }
}

#[cfg(feature = "unittests")]
pub trait FindConstIteratorI32<Key, Value, const MAX_KEYS: usize, const N: usize>: Sized {
    unsafe fn find_const_iterator(
        &self,
        k: Ptr<Key>,
    ) -> KnaMapConstIterator<Key, Value, MAX_KEYS, LeafNode_2<Key, Value, MAX_KEYS>, N>;
}

#[cfg(feature = "unittests")]
rt::forward!(KnaMapI32 as FindMutableEntry<i32, KnaMap_2<i32, i32, 4, 5>>: find_mutable_entry(&self, k: Ptr<i32>) -> Ptr<PairI32> = Self::find_mutable_entry);
#[cfg(feature = "v8")]
rt::forward!(KnaMapValueNodePair as FindMutableEntry<pair<Ptr<ValueNode>, Ptr<ValueNode>>, Ptr<ValueNode>>: find_mutable_entry(&self, k: Ptr<pair<Ptr<ValueNode>, Ptr<ValueNode>>>) -> Ptr<pair<pair<Ptr<ValueNode>, Ptr<ValueNode>>, Ptr<ValueNode>>> = Self::find_mutable_entry);
#[cfg(feature = "v8")]
rt::forward!(KnaMapValueNodeTuple as FindMutableEntry<tuple_3<Ptr<ValueNode>>, Ptr<ValueNode>>: find_mutable_entry(&self, k: Ptr<tuple_3<Ptr<ValueNode>>>) -> Ptr<pair<tuple_3<Ptr<ValueNode>>, Ptr<ValueNode>>> = Self::find_mutable_entry);
#[cfg(feature = "v8")]
rt::forward!(KnaMapPropertyKey as FindMutableEntry<PropertyKey, KnaMap<Ptr<ValueNode>, Ptr<ValueNode>, 8, 9>>: find_mutable_entry(&self, k: Ptr<PropertyKey>) -> Ptr<PairPropertyKey> = Self::find_mutable_entry);
#[cfg(feature = "v8")]
rt::forward!(KnaMap<Ptr<ValueNode>, NodeInfo, 8, 9> as FindMutableEntry<Ptr<ValueNode>, NodeInfo>: find_mutable_entry(&self, k: Ptr<Ptr<ValueNode>>) -> Ptr<pair<Ptr<ValueNode>, NodeInfo>> = Self::find_mutable_entry);

pub trait NewMove: Sized {
    unsafe fn new_move(other: Ptr<Self>) -> Self;
}

pub trait New<T, _Args10>: Sized {
    unsafe fn new(__pc: piecewise_construct_t, __first_args: tuple_1<_Args10>, __second_args: tuple_0) -> Self;
}

pub trait AssignMove: Sized {
    unsafe fn assign_move(&self, __p: Ptr<Self>) -> Ptr<Self>;
}

pub trait AssignMoveI32: Sized {
    unsafe fn assign_move(&self, __p: Ptr<Self>) -> Ptr<Self>;
}

pub trait ForwardAsTuple<_Tp0>: Sized {
    unsafe fn forward_as_tuple(__t: Self) -> tuple_1<Self>;
}

#[cfg(feature = "unittests")]
impl<Value: Copy, const MAX_KEYS: usize, const N: usize, const M: u16, const K: usize, const L: usize, const N2: usize>
    InsertImpl<i32, Value, M, K, L, N2> for KnaMap_2<i32, Value, MAX_KEYS, N>
where
    pair<i32, Value>: New<i32, Ptr<i32>>,
{
    #[inline(always)]
    unsafe fn insert_impl(&self, k: Ptr<i32>) -> pair<Ptr<pair<i32, Value>>, bool> {
        KnaMap_2::<i32, Value, MAX_KEYS, N>::insert_impl_i32::<M, K, L, N2>(self, k)
    }
}

#[cfg(feature = "unittests")]
rt::forward!(KnaMapI32 as InsertImplValueNodeWithArgs<i32, Ptr<KnaMapPoolI32_4>, KnaMap_2<i32, i32, 4, 5>, Ptr<KnaMapPoolI32_4>>: insert_impl(&self, k: Ptr<i32>, args: Ptr<Ptr<KnaMapPoolI32_4>>) -> pair<Ptr<PairI32>, bool> = Self::insert_impl);

#[cfg(feature = "v8")]
impl<T: Copy> InsertImplValueNodeWithArgs<pair<Ptr<ValueNode>, Ptr<ValueNode>>, Ptr<T>, Ptr<ValueNode>, Ptr<Ptr<T>>>
    for KnaMapValueNodePair
where
    pair<pair<Ptr<ValueNode>, Ptr<ValueNode>>, Ptr<ValueNode>>: NewWithPiecewiseConstructT<
            pair<Ptr<ValueNode>, Ptr<ValueNode>>,
            Ptr<T>,
            Ptr<pair<Ptr<ValueNode>, Ptr<ValueNode>>>,
            Ptr<Ptr<T>>,
        >,
{
    #[inline(always)]
    unsafe fn insert_impl(
        &self,
        k: Ptr<pair<Ptr<ValueNode>, Ptr<ValueNode>>>,
        args: Ptr<Ptr<T>>,
    ) -> PairValueNodePairPair {
        KnaMapValueNodePair::insert_impl::<T>(self, k, args)
    }
}

#[cfg(feature = "v8")]
rt::forward!(KnaMapValueNodeTuple as InsertImplValueNode<tuple_3<Ptr<ValueNode>>, Ptr<ValueNode>>: insert_impl(&self, k: Ptr<tuple_3<Ptr<ValueNode>>>) -> PairValueNodeTuple = Self::insert_impl);
#[cfg(feature = "v8")]
rt::forward!(KnaMapValueNodeTuple as InsertImplValueNodeWithArgs<tuple_3<Ptr<ValueNode>>, Ptr<ValueNode>, Ptr<ValueNode>, Ptr<Ptr<ValueNode>>>: insert_impl(&self, k: Ptr<tuple_3<Ptr<ValueNode>>>, args: Ptr<Ptr<ValueNode>>) -> PairValueNodeTuple = Self::insert_impl_tuple);
#[cfg(feature = "unittests")]
rt::forward!(KnaMap_2<u32, MockAvailableExpression, 4, 5> as InsertImpl<u32, MockAvailableExpression, 0, 0, 0, 0>: insert_impl(&self, k: Ptr<u32>) -> pair<Ptr<pair<u32, MockAvailableExpression>>, bool> = Self::insert_impl);

#[cfg(feature = "v8")]
impl<Args0: Copy> InsertImplValueNodeWithArgs<u32, AvailableExpression, AvailableExpression, Args0>
    for KnaMap<u32, AvailableExpression, 8, 9>
where
    Ptr<AvailableExpression>: ForwardAsTuple<Args0>,
{
    #[inline(always)]
    unsafe fn insert_impl(
        &self,
        k: Ptr<u32>,
        args: Ptr<AvailableExpression>,
    ) -> pair<Ptr<pair<u32, AvailableExpression>>, bool> {
        KnaMap::<u32, AvailableExpression, 8, 9>::insert_impl::<Args0>(self, k, args)
    }
}

#[cfg(feature = "v8")]
rt::forward!(KnaMapPropertyKey as InsertImplValueNodeWithArgs<PropertyKey, Ptr<KnaMapPoolValueNode>, KnaMap<Ptr<ValueNode>, Ptr<ValueNode>, 8, 9>, Ptr<KnaMapPoolValueNode>>: insert_impl(&self, k: Ptr<PropertyKey>, args: Ptr<Ptr<KnaMapPoolValueNode>>) -> pair<Ptr<PairPropertyKey>, bool> = Self::insert_impl);

#[cfg(feature = "v8")]
impl<Value: Copy> InsertImplValueNode<Ptr<ValueNode>, Value> for KnaMap<Ptr<ValueNode>, Value, 8, 9>
where
    pair<Ptr<ValueNode>, Value>: New<Ptr<ValueNode>, Ptr<Ptr<ValueNode>>>,
    Self: UnshareLeaf<Ptr<ValueNode>, Value, 8>,
{
    #[inline(always)]
    unsafe fn insert_impl(&self, k: Ptr<Ptr<ValueNode>>) -> pair<Ptr<pair<Ptr<ValueNode>, Value>>, bool> {
        KnaMap::<Ptr<ValueNode>, Value, 8, 9>::insert_impl(self, k)
    }
}

#[cfg(feature = "v8")]
impl<Value: Copy> InsertImplValueNodeWithArgs<Ptr<ValueNode>, Value, Value, Ptr<Value>>
    for KnaMap<Ptr<ValueNode>, Value, 8, 9>
where
    pair<Ptr<ValueNode>, Value>: NewWithPiecewiseConstructT<Ptr<ValueNode>, Value, Ptr<Ptr<ValueNode>>, Ptr<Value>>,
    Ptr<Value>: ForwardAsTuple<Ptr<Value>>,
    Self: UnshareLeaf<Ptr<ValueNode>, Value, 8>,
{
    #[inline(always)]
    unsafe fn insert_impl(
        &self,
        k: Ptr<Ptr<ValueNode>>,
        args: Ptr<Value>,
    ) -> pair<Ptr<pair<Ptr<ValueNode>, Value>>, bool> {
        KnaMap::<Ptr<ValueNode>, Value, 8, 9>::insert_impl_2(self, k, args)
    }
}

#[cfg(feature = "unittests")]
impl<const MAX_KEYS: usize, const N: usize> MutateValuesRec_2<MAX_KEYS, N, i32> for KnaMap_2<i32, i32, MAX_KEYS, N> {
    #[inline(always)]
    unsafe fn mutate_values_rec(
        &self,
        curr: Ptr<TreeNodeBase<i32, i32, MAX_KEYS>>,
        path: Ptr<PathEntry<i32, i32, MAX_KEYS, N>>,
        depth: usize,
        path_unshared: bool,
        fn_: impl Fn(i32, Ptr<i32>) + Copy,
    ) {
        KnaMap_2::<i32, i32, MAX_KEYS, N>::mutate_values_rec(self, curr, path, depth, path_unshared, fn_)
    }
}

#[cfg(feature = "unittests")]
rt::forward!(KnaMap_2<i32, i32, 4, 5> as MutateValuesRec_2<4, 5, Ptr<i32>>: mutate_values_rec(&self, curr: Ptr<TreeNodeBase<i32, i32, 4>>, path: Ptr<PathEntry<i32, i32, 4, 5>>, depth: usize, path_unshared: bool, fn_: impl Fn(Ptr<i32>, Ptr<i32>) + Copy) = Self::mutate_values_rec_i32);

#[cfg(feature = "v8")]
impl<Key: Copy>
    MutateValuesRecRemapPropertyAndContextNodesClosure<Key, Ptr<ValueNode>, RemapPropertyAndContextNodesClosure>
    for KnaMap<Key, Ptr<ValueNode>, 8, 9>
{
    #[inline(always)]
    unsafe fn mutate_values_rec(
        &self,
        curr: Ptr<TreeNodeBase<Key, Ptr<ValueNode>>>,
        path: Ptr<PathEntry<Key, Ptr<ValueNode>, 8, 9>>,
        depth: usize,
        path_unshared: bool,
        fn_: Ptr<RemapPropertyAndContextNodesClosure>,
    ) {
        KnaMap::<Key, Ptr<ValueNode>, 8, 9>::mutate_values_rec(self, curr, path, depth, path_unshared, fn_)
    }
}

#[cfg(feature = "v8")]
rt::forward!(KnaMapValueNodeTuple as MutateValuesRec<tuple_3<Ptr<ValueNode>>, Ptr<ValueNode>, Ptr<tuple_3<Ptr<ValueNode>>>>: mutate_values_rec(&self, curr: Ptr<TreeNodeBase<tuple_3<Ptr<ValueNode>>, Ptr<ValueNode>>>, path: Ptr<PathEntryValueNodeTuple>, depth: usize, path_unshared: bool, fn_: impl Fn(Ptr<tuple_3<Ptr<ValueNode>>>, Ptr<Ptr<ValueNode>>) + Copy) = Self::mutate_values_rec_value_node);

#[cfg(feature = "v8")]
impl MutateValuesRec<PropertyKey, KnaMap<Ptr<ValueNode>, Ptr<ValueNode>, 8, 9>, PropertyKey> for KnaMapPropertyKey {
    #[inline(always)]
    unsafe fn mutate_values_rec(
        &self,
        curr: Ptr<TreeNodeBasePropertyKey>,
        path: Ptr<PathEntryPropertyKey>,
        depth: usize,
        path_unshared: bool,
        fn_: impl Fn(PropertyKey, Ptr<KnaMap<Ptr<ValueNode>, Ptr<ValueNode>, 8, 9>>) + Copy,
    ) {
        KnaMapPropertyKey::mutate_values_rec(self, curr, path, depth, path_unshared, fn_)
    }
}

#[cfg(feature = "v8")]
rt::forward!(KnaMap<Ptr<ValueNode>, NodeInfo, 8, 9> as MutateValuesRecRemapPropertyAndContextNodesClosure<Ptr<ValueNode>, NodeInfo, KnownNodeAspectsClosure>: mutate_values_rec(&self, curr: Ptr<TreeNodeBase<Ptr<ValueNode>, NodeInfo>>, path: Ptr<PathEntry<Ptr<ValueNode>, NodeInfo, 8, 9>>, depth: usize, path_unshared: bool, fn_: Ptr<KnownNodeAspectsClosure>) = Self::mutate_values_rec_known_node_aspects_closure);

#[cfg(feature = "v8")]
impl MutateValuesRec<Ptr<ValueNode>, NodeInfo, Ptr<ValueNode>> for KnaMap<Ptr<ValueNode>, NodeInfo, 8, 9> {
    #[inline(always)]
    unsafe fn mutate_values_rec(
        &self,
        curr: Ptr<TreeNodeBase<Ptr<ValueNode>, NodeInfo>>,
        path: Ptr<PathEntry<Ptr<ValueNode>, NodeInfo, 8, 9>>,
        depth: usize,
        path_unshared: bool,
        fn_: impl Fn(Ptr<ValueNode>, Ptr<NodeInfo>) + Copy,
    ) {
        KnaMap::<Ptr<ValueNode>, NodeInfo, 8, 9>::mutate_values_rec(self, curr, path, depth, path_unshared, fn_)
    }
}
