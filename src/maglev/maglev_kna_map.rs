// Copyright 2026 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/maglev/maglev-kna-map.h

use crate::experimental::fuzztests::modules_fuzztest;
use crate::experimental::fuzztests::modules_fuzztest::{AssignMove, Destroy};
use crate::experimental::redline::fast::scope;
use crate::include::v8_maybe::Eq_2;
use crate::lib::compare::{CmpUnspecifiedParam, lt_strong_ordering_2};
use crate::lib::functional::equal_to;
use crate::lib::new::launder;
use crate::lib::tuple::{ForwardAsTuple, forward_as_tuple, forward_as_tuple_10, forward_as_tuple_2, tuple_2};
use crate::lib::utility::{
    New_3, PIECEWISE_CONSTRUCT, PairI32PairPtrBool, PairKnaMapIterator_4, PairKnaMapIterator_5, PairPropertyKey,
    PairU32PairPtrBool_3, PairValueNodePtrPair, PairValueNodePtrPairPtr, PairValueNodePtrTuple, cmp, pair,
};
use crate::src::base::logging::check_lt;
use crate::src::base::small_vector::{SmallVector, SmallVectorLeafNode_2, SmallVectorLeafNode_3, SmallVectorLeafNode_5};
use crate::src::copies::base::small_vector::INLINE_SIZE_64;
use crate::src::copies::lib::tuple::{cmp_value_node, eq_i32};
use crate::src::copies::lib::utility::eq_value_node;
use crate::src::flags::flags::V8_FLAGS;
use crate::src::maglev::maglev_known_node_aspects;
use crate::src::maglev::maglev_ir::{LoadFixedArrayElement, PropertyKey, ValueNode};
use crate::src::maglev::maglev_known_node_aspects::{
    AvailableExpression, ClearAliasedContextSlotsForClosure, IsCompatibleWithLoopHeaderClosure,
    KnownNodeAspectsClearUnstableNodeAspectsForElementsTransitionClosure, KnownNodeAspectsClosure,
    KnownNodeAspectsClosure_2, KnownNodeAspectsClosure_3, KnownNodeAspectsMergeClosure, KnownNodeAspectsMergeClosure_2,
    KnownNodeAspectsMergeClosure_3, KnownNodeAspectsMergeForLoopClosure, KnownNodeAspectsMergeForLoopClosure_10,
    KnownNodeAspectsMergeForLoopClosure_2, KnownNodeAspectsMergeForLoopClosure_3,
    KnownNodeAspectsMergeForLoopClosure_4, KnownNodeAspectsMergeForLoopClosure_5,
    KnownNodeAspectsMergeForLoopClosure_6, KnownNodeAspectsMergeForLoopClosure_7,
    KnownNodeAspectsMergeForLoopClosure_8, KnownNodeAspectsMergeForLoopClosure_9,
    KnownNodeAspectsRemapPropertyAndContextNodesClosure, KnownNodeAspectsRemapPropertyAndContextNodesClosureRef,
    KnownNodeAspectsRemapPropertyAndContextNodesClosureRemapLoopHeaderPhisClosure,
    KnownNodeAspectsRemoveBackedgeNodesIfClosure, KnownNodeAspectsRemoveBackedgeNodesIfClosure_3,
    KnownNodeAspectsRemoveBackedgeNodesIfClosure_4, KnownNodeAspectsRemoveBackedgeNodesIfClosure_5,
    KnownNodeAspectsUnwrapIdentitiesAndPhisInKeysClosure, KnownNodeAspectsUnwrapIdentitiesAndPhisInKeysClosure_2,
    MaybeEmptyAspectIncludesClosure, MaybeNullAspectIncludesClosure, NodeInfo, RemapLoopHeaderPhisClosure,
};
use crate::src::zone::zone::Zone;
#[cfg(feature = "unittests")]
use crate::lib::utility::{PairI32PairPtrBool_3, PairU32PairPtrBool_2};
#[cfg(feature = "unittests")]
use crate::test_::unittests::copies::src::maglev::maglev_kna_map;
#[cfg(feature = "unittests")]
use crate::test_::unittests::maglev::maglev_kna_map_unittest::{
    KnaMapTestCopyOnWriteAndPoolFreelistReuseTestTestBodyClosure,
    KnaMapTestCopyOnWriteAndPoolFreelistReuseTestTestBodyClosure_2,
    KnaMapTestDestructivelyMergeWithNodeInfoAndAvailableExpressionFlavorsTestTestBodyClosure,
    KnaMapTestDestructivelyMergeWithNodeInfoAndAvailableExpressionFlavorsTestTestBodyClosure_2,
    KnaMapTestDestructivelyMergeWithNodeInfoAndAvailableExpressionFlavorsTestTestBodyClosure_3,
    KnaMapTestDestructivelyMergeWithNodeInfoAndAvailableExpressionFlavorsTestTestBodyClosure_4,
    KnaMapTestEraseAllInSharedLeafDoesNotAllocateNewLeafTestTestBodyClosure,
    KnaMapTestFindConstVsMutableAndSharedInnerMapDestructiveMergeTestTestBodyClosure,
    KnaMapTestRunRandomizedDifferentialAgainstStdMapClosure,
    KnaMapTestRunRandomizedDifferentialAgainstStdMapClosure_10,
    KnaMapTestRunRandomizedDifferentialAgainstStdMapClosure_2,
    KnaMapTestRunRandomizedDifferentialAgainstStdMapClosure_3,
    KnaMapTestRunRandomizedDifferentialAgainstStdMapClosure_4,
    KnaMapTestRunRandomizedDifferentialAgainstStdMapClosure_5,
    KnaMapTestRunRandomizedDifferentialAgainstStdMapClosure_6,
    KnaMapTestRunRandomizedDifferentialAgainstStdMapClosure_8,
    KnaMapTestRunRandomizedDifferentialAgainstStdMapClosure_9, MockAvailableExpression, MockNodeInfo,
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
    pub root: *mut KnaMapTreeNodeBase<Key, Value, MAX_KEYS>,
    pub pool: *mut KnaMapPool<Key, Value, MAX_KEYS, KnaMapLeafNode_2<Key, Value, MAX_KEYS>, N>,
    pub size: u32,
}

pub type KnaMapI32_4 = KnaMap_2<i32, i32, 4, 5>;

pub type KnaMapI32_8 = KnaMap_2<i32, i32, 8, 9>;

#[cfg(feature = "unittests")]
pub type KnaMapMockNodeInfo = KnaMap_2<i32, MockNodeInfo, 4, 5>;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct KnaMap<Key, Value, const MAX_KEYS: usize, const N: usize> {
    pub root: *mut KnaMapTreeNodeBase<Key, Value, MAX_KEYS>,
    pub pool: *mut KnaMapPool<Key, Value, MAX_KEYS, KnaMapLeafNode<Key, Value, MAX_KEYS>, N>,
    pub size: u32,
}

pub type KnaMapI32KnaMap = KnaMap<i32, KnaMapI32_4, 4, 5>;

pub type KnaMapValueNodePtrValueNodePtrPair = KnaMap<pair<*mut ValueNode, *mut ValueNode>, *mut ValueNode, 8, 9>;

pub type KnaMapValueNodePtrValueNodePtrTuple = KnaMap<tuple_2<*mut ValueNode, i32>, *mut ValueNode, 8, 9>;

#[cfg(feature = "unittests")]
pub type KnaMapMockAvailableExpression = KnaMap_2<u32, MockAvailableExpression, 4, 5>;

pub type KnaMapAvailableExpression = KnaMap<u32, AvailableExpression, 8, 9>;

pub type KnaMapValueNodePtrKnaMap = KnaMap<PropertyKey, KnaMapValueNodePtrValueNodePtr, 8, 9>;

pub type KnaMapNodeInfo = KnaMap<*mut ValueNode, NodeInfo, 8, 9>;

pub type KnaMapValueNodePtrValueNodePtr = KnaMap<*mut ValueNode, *mut ValueNode, 8, 9>;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct KnaMapPool<Key, Value, const MAX_KEYS: usize, T, const N: usize> {
    pub zone: *mut Zone,
    pub free_leaves: *mut T,
    pub free_internals: *mut KnaMapInternalNode<Key, Value, MAX_KEYS, N>,
    pub _of: std::marker::PhantomData<Value>,
}

impl<Key: Copy, Value: Copy, const MAX_KEYS: usize, T: Copy, const N: usize> KnaMapPool<Key, Value, MAX_KEYS, T, N> {
    #[inline]
    pub unsafe fn new(z: *mut Zone) -> Self {
        Self {
            zone: z,
            free_leaves: std::ptr::null_mut::<T>(),
            free_internals: std::ptr::null_mut::<KnaMapInternalNode<Key, Value, MAX_KEYS, N>>(),
            _of: std::marker::PhantomData,
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct KnaMapConstIterator<Key, Value, const MAX_KEYS: usize, T, const N: usize> {
    pub leaf: *const T,
    pub idx: u16,
    pub depth: u16,
    pub stack: [KnaMapConstIteratorStackEntry<Key, Value, MAX_KEYS, N>; MAX_DEPTH],
    pub _of: std::marker::PhantomData<Value>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct KnaMapConstIteratorStackEntry<Key, Value, const MAX_KEYS: usize, const N: usize> {
    pub node: *const KnaMapInternalNode<Key, Value, MAX_KEYS, N>,
    pub child_idx: u16,
    pub _of: std::marker::PhantomData<Value>,
}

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
    pub unsafe fn construct_with_root(this: *mut Self, root: *const KnaMapTreeNodeBase<Key, Value, MAX_KEYS>) {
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
    pub unsafe fn descend_to_leftmost(this: *mut Self, mut curr: *const KnaMapTreeNodeBase<Key, Value, MAX_KEYS>) {
        while !(*curr).is_leaf {
            let internal = curr as *const KnaMapInternalNode<Key, Value, MAX_KEYS, N>;
            *(&raw mut (*this).stack as *mut KnaMapConstIteratorStackEntry<Key, Value, MAX_KEYS, N>).offset({
                let v = (*this).depth;
                (*this).depth = v.wrapping_add(1);
                v
            }
                as isize) = KnaMapConstIteratorStackEntry::<Key, Value, MAX_KEYS, N> {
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
            let top = (&raw mut (*this).stack as *mut KnaMapConstIteratorStackEntry<Key, Value, MAX_KEYS, N>)
                .offset(((*this).depth as i32 - 1) as isize);
            (*top).child_idx = (*top).child_idx.wrapping_add(1);
            if (*top).child_idx <= (*(*top).node).base.num_keys {
                Self::descend_to_leftmost(
                    this,
                    *(&raw const (*(*top).node).children as *const *mut KnaMapTreeNodeBase<Key, Value, MAX_KEYS>)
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

impl<Key: Copy, Value: Copy, const MAX_KEYS: usize, const N: usize>
    KnaMapConstIterator<Key, Value, MAX_KEYS, KnaMapLeafNode_2<Key, Value, MAX_KEYS>, N>
{
    #[inline]
    pub unsafe fn inc_2(this: *mut Self) -> *mut Self {
        (*this).idx = (*this).idx.wrapping_add(1);
        if (*this).idx < (*(*this).leaf).base.num_keys {
            return this;
        }
        Self::advance_to_next_leaf(this);
        this
    }
}

impl<Key: Copy, Value: Copy, const MAX_KEYS: usize, const N: usize>
    KnaMapConstIterator<Key, Value, MAX_KEYS, KnaMapLeafNode<Key, Value, MAX_KEYS>, N>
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

    #[inline]
    pub unsafe fn eq<const N: usize>(
        self,
        other: *const KnaMapConstIterator<Key, Value, MAX_KEYS, KnaMapLeafNode<Key, Value, MAX_KEYS>, N>,
    ) -> bool {
        self.ptr as *const pair<Key, Value>
            == if !KnaMapConstIterator::<Key, Value, MAX_KEYS, KnaMapLeafNode<Key, Value, MAX_KEYS>, N>::current_leaf(
                other,
            )
            .is_null()
            {
                KnaMapConstIterator::<Key, Value, MAX_KEYS, KnaMapLeafNode<Key, Value, MAX_KEYS>, N>::deref(other)
            } else {
                std::ptr::null::<pair<Key, Value>>()
            }
    }

    #[inline]
    pub unsafe fn ne<const N: usize>(
        self,
        other: *const KnaMapConstIterator<Key, Value, MAX_KEYS, KnaMapLeafNode<Key, Value, MAX_KEYS>, N>,
    ) -> bool {
        !self.eq::<N>(other)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct KnaMapTreeNodeBase<Key, Value, const MAX_KEYS: usize = 8> {
    pub ref_count: u32,
    pub num_keys: u16,
    pub is_leaf: bool,
    pub _of: std::marker::PhantomData<(Key, Value)>,
}

#[repr(C, align(8))]
#[derive(Clone, Copy)]
pub struct KnaMapLeafNode_2<Key, Value, const MAX_KEYS: usize = 8> {
    pub base: KnaMapTreeNodeBase<Key, Value, MAX_KEYS>,
    pub storage: [rt::Room<pair<Key, Value>>; MAX_KEYS],
}

impl<Key: Copy, Value: Copy, const MAX_KEYS: usize> KnaMapLeafNode_2<Key, Value, MAX_KEYS> {
    #[inline(always)]
    pub unsafe fn next_free(&self) -> *mut *mut KnaMapLeafNode_2<Key, Value, MAX_KEYS> {
        &raw const self.storage as *mut *mut KnaMapLeafNode_2<Key, Value, MAX_KEYS>
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct KnaMapLeafNode<Key, Value, const MAX_KEYS: usize = 8> {
    pub base: KnaMapTreeNodeBase<Key, Value, MAX_KEYS>,
    pub storage: [rt::Room<pair<Key, Value>>; MAX_KEYS],
}

impl<Key: Copy, Value: Copy, const MAX_KEYS: usize> KnaMapLeafNode<Key, Value, MAX_KEYS> {
    #[inline(always)]
    pub unsafe fn next_free(&self) -> *mut *mut KnaMapLeafNode<Key, Value, MAX_KEYS> {
        &raw const self.storage as *mut *mut KnaMapLeafNode<Key, Value, MAX_KEYS>
    }
}

impl<Key: Copy, Value: Copy, const MAX_KEYS: usize> KnaMapLeafNode_2<Key, Value, MAX_KEYS> {
    #[inline]
    pub unsafe fn entries(this: *mut Self) -> *mut pair<Key, Value> {
        launder::<*mut pair<Key, Value>>(&raw mut (*this).storage as *mut pair<Key, Value>)
    }

    #[inline]
    pub unsafe fn entries_const(this: *const Self) -> *const pair<Key, Value> {
        launder::<*const pair<Key, Value>>(&raw const (*this).storage as *const pair<Key, Value>)
    }

    #[inline]
    pub unsafe fn key(this: *const Self, i: usize) -> *const Key {
        &raw const (*Self::entries_const(this).add(i)).first
    }

    #[inline]
    pub unsafe fn value(this: *mut Self, i: usize) -> *mut Value { &raw mut (*Self::entries(this).add(i)).second }
}

impl<Key: Copy, Value: Copy, const MAX_KEYS: usize> KnaMapLeafNode<Key, Value, MAX_KEYS> {
    #[inline]
    pub unsafe fn entries(this: *mut Self) -> *mut pair<Key, Value> {
        launder::<*mut pair<Key, Value>>(&raw mut (*this).storage as *mut pair<Key, Value>)
    }

    #[inline]
    pub unsafe fn entries_const(this: *const Self) -> *const pair<Key, Value> {
        launder::<*const pair<Key, Value>>(&raw const (*this).storage as *const pair<Key, Value>)
    }

    #[inline]
    pub unsafe fn key(this: *const Self, i: usize) -> *const Key {
        &raw const (*Self::entries_const(this).add(i)).first
    }

    #[inline]
    pub unsafe fn value(this: *mut Self, i: usize) -> *mut Value { &raw mut (*Self::entries(this).add(i)).second }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct KnaMapInternalNode<Key, Value, const MAX_KEYS: usize, const N: usize> {
    pub base: KnaMapTreeNodeBase<Key, Value, MAX_KEYS>,
    pub key_storage: [rt::Room<Key>; MAX_KEYS],
    pub children: [*mut KnaMapTreeNodeBase<Key, Value, MAX_KEYS>; N],
    pub _of: std::marker::PhantomData<Value>,
}

impl<Key: Copy, Value: Copy, const MAX_KEYS: usize, const N: usize> KnaMapInternalNode<Key, Value, MAX_KEYS, N> {
    #[inline(always)]
    pub unsafe fn next_free(&self) -> *mut *mut KnaMapInternalNode<Key, Value, MAX_KEYS, N> {
        &raw const self.children as *mut *mut KnaMapInternalNode<Key, Value, MAX_KEYS, N>
    }
}

impl<Key: Copy, Value: Copy, const MAX_KEYS: usize, const N: usize> KnaMapInternalNode<Key, Value, MAX_KEYS, N> {
    #[inline]
    pub unsafe fn keys(this: *mut Self) -> *mut Key { launder::<*mut Key>(&raw mut (*this).key_storage as *mut Key) }

    #[inline]
    pub unsafe fn keys_const(this: *const Self) -> *const Key {
        launder::<*const Key>(&raw const (*this).key_storage as *const Key)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct KnaMapPathEntry<Key, Value, const MAX_KEYS: usize, const N: usize> {
    pub parent: *mut KnaMapInternalNode<Key, Value, MAX_KEYS, N>,
    pub child_idx: u16,
    pub _of: std::marker::PhantomData<Value>,
}

pub const MIN_KEYS: usize = 8 / 2;

pub const MAX_CHILDREN: usize = 8 + 1;

/// With MIN_KEYS >= 2 (minimum internal branching factor >= 3, or 5 for
/// MAX_KEYS = 8), depth 12 supports > 4 * 5^12 (> 9e8) entries, far exceeding
/// any Maglev compilation unit.
pub const MAX_DEPTH: usize = 12;

impl<Key: Copy, Value: Copy, const MAX_KEYS: usize, const N: usize> KnaMap_2<Key, Value, MAX_KEYS, N> {
    #[inline]
    pub unsafe fn new(pool: *mut KnaMapPool<Key, Value, MAX_KEYS, KnaMapLeafNode_2<Key, Value, MAX_KEYS>, N>) -> Self {
        Self { root: std::ptr::null_mut::<KnaMapTreeNodeBase<Key, Value, MAX_KEYS>>(), pool, size: 0 }
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Self::release(this, (*this).root); }

    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { (*this).size as usize }

    #[inline]
    pub unsafe fn clear(this: *mut Self) {
        Self::release(this, (*this).root);
        (*this).root = std::ptr::null_mut::<KnaMapTreeNodeBase<Key, Value, MAX_KEYS>>();
        (*this).size = 0;
    }

    #[inline]
    pub unsafe fn begin(
        this: *const Self,
    ) -> KnaMapConstIterator<Key, Value, MAX_KEYS, KnaMapLeafNode_2<Key, Value, MAX_KEYS>, N> {
        rt::local!(v = KnaMapConstIterator::<Key, Value, MAX_KEYS, KnaMapLeafNode_2<Key, Value, MAX_KEYS>, N>::construct_with_root((*this).root));
        *v
    }

    #[inline]
    pub unsafe fn end(
        this: *const Self,
    ) -> KnaMapConstIterator<Key, Value, MAX_KEYS, KnaMapLeafNode_2<Key, Value, MAX_KEYS>, N> {
        rt::local!(
            v = KnaMapConstIterator::<Key, Value, MAX_KEYS, KnaMapLeafNode_2<Key, Value, MAX_KEYS>, N>::construct()
        );
        *v
    }

    #[inline]
    pub unsafe fn contains(this: *const Self, k: *const Key) -> bool
    where
        Self: FindConstIterator_2<Key, Value, MAX_KEYS, N>,
    {
        !Self::find_entry(this, k).is_null()
    }

    #[inline]
    pub unsafe fn index<const M: u16, const K: usize, const L: usize, const N2: usize, const N2_2: usize>(
        this: *mut Self,
        k: *const Key,
    ) -> *mut Value
    where
        Self: InsertImpl_2<Key, Value, M, K, L, N2, N2_2>,
    {
        &raw mut (*<Self as InsertImpl_2<Key, Value, M, K, L, N2, N2_2>>::insert_impl(this, k).first).second
    }

    #[inline]
    pub unsafe fn is_shared_with(this: *const Self, other: *const Self) -> bool { (*this).root == (*other).root }

    #[inline]
    pub unsafe fn set_key(node: *mut KnaMapInternalNode<Key, Value, MAX_KEYS, N>, i: usize, k: Key) {
        rt::new_at(KnaMapInternalNode::<Key, Value, MAX_KEYS, N>::keys(node).add(i), k);
    }

    #[inline]
    pub unsafe fn min_key(mut node: *const KnaMapTreeNodeBase<Key, Value, MAX_KEYS>) -> *const Key {
        while !(*node).is_leaf {
            node = (*(node as *const KnaMapInternalNode<Key, Value, MAX_KEYS, N>)).children[0];
        }
        KnaMapLeafNode_2::<Key, Value, MAX_KEYS>::key(node as *const KnaMapLeafNode_2<Key, Value, MAX_KEYS>, 0)
    }

    #[inline]
    pub unsafe fn alloc_leaf(this: *mut Self) -> *mut KnaMapLeafNode_2<Key, Value, MAX_KEYS> {
        let node: *mut KnaMapLeafNode_2<Key, Value, MAX_KEYS>;
        if !(*(*this).pool).free_leaves.is_null() {
            node = (*(*this).pool).free_leaves;
            (*(*this).pool).free_leaves = *(*node).next_free();
        } else {
            node = Zone::allocate((*(*this).pool).zone, size_of::<KnaMapLeafNode_2<Key, Value, MAX_KEYS>>())
                as *mut KnaMapLeafNode_2<Key, Value, MAX_KEYS>;
        }
        (*node).base.ref_count = 1;
        (*node).base.num_keys = 0;
        (*node).base.is_leaf = true;
        node
    }

    #[inline]
    pub unsafe fn alloc_internal(this: *mut Self) -> *mut KnaMapInternalNode<Key, Value, MAX_KEYS, N> {
        let node: *mut KnaMapInternalNode<Key, Value, MAX_KEYS, N>;
        if !(*(*this).pool).free_internals.is_null() {
            node = (*(*this).pool).free_internals;
            (*(*this).pool).free_internals = *(*node).next_free();
        } else {
            node = Zone::allocate((*(*this).pool).zone, size_of::<KnaMapInternalNode<Key, Value, MAX_KEYS, N>>())
                as *mut KnaMapInternalNode<Key, Value, MAX_KEYS, N>;
        }
        (*node).base.ref_count = 1;
        (*node).base.num_keys = 0;
        (*node).base.is_leaf = false;
        node
    }

    #[inline]
    pub unsafe fn add_ref(node: *mut KnaMapTreeNodeBase<Key, Value, MAX_KEYS>) {
        if !node.is_null() {
            (*node).ref_count = (*node).ref_count.wrapping_add(1);
        }
    }

    #[inline]
    pub unsafe fn release(this: *mut Self, node: *mut KnaMapTreeNodeBase<Key, Value, MAX_KEYS>) {
        if node.is_null() {
            return;
        }
        (*node).ref_count = (*node).ref_count.wrapping_sub(1);
        if (*node).ref_count > 0 {
            return;
        }
        if (*node).is_leaf {
            let leaf = node as *mut KnaMapLeafNode_2<Key, Value, MAX_KEYS>;
            *(*leaf).next_free() = (*(*this).pool).free_leaves;
            (*(*this).pool).free_leaves = leaf;
        } else {
            let internal = node as *mut KnaMapInternalNode<Key, Value, MAX_KEYS, N>;
            let mut i: usize = 0;
            let n = (*internal).base.num_keys as usize;
            while i <= n {
                Self::release(
                    this,
                    *(&raw mut (*internal).children as *mut *mut KnaMapTreeNodeBase<Key, Value, MAX_KEYS>).add(i),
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
        old_leaf: *mut KnaMapLeafNode_2<Key, Value, MAX_KEYS>,
    ) -> *mut KnaMapLeafNode_2<Key, Value, MAX_KEYS> {
        let new_leaf = Self::alloc_leaf(this);
        let count = (*old_leaf).base.num_keys as usize;
        (*new_leaf).base.num_keys = count as u16;
        let src = KnaMapLeafNode_2::<Key, Value, MAX_KEYS>::entries(old_leaf) as *const pair<Key, Value>;
        let dst = KnaMapLeafNode_2::<Key, Value, MAX_KEYS>::entries(new_leaf);
        for i in 0..count {
            rt::new_at(dst.add(i), *src.add(i));
        }
        (*old_leaf).base.ref_count = (*old_leaf).base.ref_count.wrapping_sub(1);
        new_leaf
    }

    #[inline]
    pub unsafe fn unshare_internal(
        this: *mut Self,
        old_internal: *mut KnaMapInternalNode<Key, Value, MAX_KEYS, N>,
    ) -> *mut KnaMapInternalNode<Key, Value, MAX_KEYS, N> {
        let new_internal = Self::alloc_internal(this);
        let count = (*old_internal).base.num_keys as usize;
        (*new_internal).base.num_keys = count as u16;
        let src_keys = KnaMapInternalNode::<Key, Value, MAX_KEYS, N>::keys(old_internal) as *const Key;
        for i in 0..count {
            Self::set_key(new_internal, i, *src_keys.add(i));
        }
        let mut i: usize = 0;
        while i <= count {
            let child =
                *(&raw mut (*old_internal).children as *mut *mut KnaMapTreeNodeBase<Key, Value, MAX_KEYS>).add(i);
            Self::add_ref(child);
            *(&raw mut (*new_internal).children as *mut *mut KnaMapTreeNodeBase<Key, Value, MAX_KEYS>).add(i) = child;
            i += 1;
        }
        (*old_internal).base.ref_count = (*old_internal).base.ref_count.wrapping_sub(1);
        new_internal
    }

    #[inline]
    pub unsafe fn unshare_path_to_leaf(
        this: *mut Self,
        path: *mut KnaMapPathEntry<Key, Value, MAX_KEYS, N>,
        depth: usize,
        mut leaf: *mut KnaMapLeafNode_2<Key, Value, MAX_KEYS>,
    ) -> *mut KnaMapLeafNode_2<Key, Value, MAX_KEYS> {
        if depth == 0 {
            if (*leaf).base.ref_count > 1 {
                leaf = Self::unshare_leaf(this, leaf);
                (*this).root = leaf as *mut KnaMapTreeNodeBase<Key, Value, MAX_KEYS>;
            }
            return leaf;
        }
        if (*(*path.add(0)).parent).base.ref_count > 1 {
            (*path.add(0)).parent = Self::unshare_internal(this, (*path.add(0)).parent);
            (*this).root = (*path.add(0)).parent as *mut KnaMapTreeNodeBase<Key, Value, MAX_KEYS>;
        }
        for d in 1..depth {
            if (*(*path.add(d)).parent).base.ref_count > 1 {
                (*path.add(d)).parent = Self::unshare_internal(this, (*path.add(d)).parent);
                *(&raw mut (*(*path.add(d - 1)).parent).children
                    as *mut *mut KnaMapTreeNodeBase<Key, Value, MAX_KEYS>)
                    .offset((*path.add(d - 1)).child_idx as isize) =
                    (*path.add(d)).parent as *mut KnaMapTreeNodeBase<Key, Value, MAX_KEYS>;
            }
        }
        if (*leaf).base.ref_count > 1 {
            leaf = Self::unshare_leaf(this, leaf);
            *(&raw mut (*(*path.add(depth - 1)).parent).children
                as *mut *mut KnaMapTreeNodeBase<Key, Value, MAX_KEYS>)
                .offset((*path.add(depth - 1)).child_idx as isize) =
                leaf as *mut KnaMapTreeNodeBase<Key, Value, MAX_KEYS>;
        }
        leaf
    }

    #[inline]
    pub unsafe fn find_entry(this: *const Self, k: *const Key) -> *const pair<Key, Value>
    where
        Self: FindConstIterator_2<Key, Value, MAX_KEYS, N>,
    {
        let it = <Self as FindConstIterator_2<Key, Value, MAX_KEYS, N>>::find_const_iterator(this, k);
        if KnaMapConstIterator::<Key, Value, MAX_KEYS, KnaMapLeafNode_2<Key, Value, MAX_KEYS>, N>::ne(
            &raw const it,
            &Self::end(this),
        ) {
            KnaMapConstIterator::<Key, Value, MAX_KEYS, KnaMapLeafNode_2<Key, Value, MAX_KEYS>, N>::deref(&raw const it)
        } else {
            std::ptr::null::<pair<Key, Value>>()
        }
    }

    #[inline]
    pub unsafe fn collect_leaves(
        node: *mut KnaMapTreeNodeBase<Key, Value, MAX_KEYS>,
        out: *mut SmallVector<*mut KnaMapLeafNode_2<Key, Value, MAX_KEYS>, 64>,
    ) {
        if (*node).is_leaf {
            <SmallVector<*mut KnaMapLeafNode_2<Key, Value, MAX_KEYS>, 64>>::push_back(
                out,
                node as *mut KnaMapLeafNode_2<Key, Value, MAX_KEYS>,
            );
            return;
        }
        let internal = node as *mut KnaMapInternalNode<Key, Value, MAX_KEYS, N>;
        let mut i: usize = 0;
        let n = (*internal).base.num_keys as usize;
        while i <= n {
            Self::collect_leaves(
                *(&raw mut (*internal).children as *mut *mut KnaMapTreeNodeBase<Key, Value, MAX_KEYS>).add(i),
                out,
            );
            i += 1;
        }
    }

    #[inline]
    pub unsafe fn append_or_coalesce_leaf<const M: usize>(
        this: *mut Self,
        out_leaves: *mut SmallVector<*mut KnaMapLeafNode_2<Key, Value, MAX_KEYS>, 64>,
        mut leaf: *mut KnaMapLeafNode_2<Key, Value, MAX_KEYS>,
    ) {
        if <SmallVector<*mut KnaMapLeafNode_2<Key, Value, MAX_KEYS>, 64>>::empty(out_leaves) {
            <SmallVector<*mut KnaMapLeafNode_2<Key, Value, MAX_KEYS>, 64>>::push_back(out_leaves, leaf);
            return;
        }
        let mut prev = *<SmallVector<*mut KnaMapLeafNode_2<Key, Value, MAX_KEYS>, 64>>::back(out_leaves);
        if (*prev).base.num_keys as usize >= M && (*leaf).base.num_keys as usize >= M {
            <SmallVector<*mut KnaMapLeafNode_2<Key, Value, MAX_KEYS>, 64>>::push_back(out_leaves, leaf);
            return;
        }
        if (*prev).base.ref_count > 1 {
            prev = Self::unshare_leaf(this, prev);
            *<SmallVector<*mut KnaMapLeafNode_2<Key, Value, MAX_KEYS>, 64>>::back(out_leaves) = prev;
        }
        let prev_count = (*prev).base.num_keys as usize;
        let leaf_count = (*leaf).base.num_keys as usize;
        let total = prev_count + leaf_count;
        let prev_entries = KnaMapLeafNode_2::<Key, Value, MAX_KEYS>::entries(prev);
        if total <= MAX_KEYS {
            if (*leaf).base.ref_count == 1 {
                let leaf_entries = KnaMapLeafNode_2::<Key, Value, MAX_KEYS>::entries(leaf);
                for i in 0..leaf_count {
                    rt::new_at(prev_entries.add(prev_count + i), *leaf_entries.add(i));
                }
            } else {
                let leaf_entries = KnaMapLeafNode_2::<Key, Value, MAX_KEYS>::entries(leaf) as *const pair<Key, Value>;
                for i in 0..leaf_count {
                    rt::new_at(prev_entries.add(prev_count + i), *leaf_entries.add(i));
                }
            }
            (*prev).base.num_keys = total as u16;
            Self::release(this, leaf as *mut KnaMapTreeNodeBase<Key, Value, MAX_KEYS>);
            return;
        }
        if (*leaf).base.ref_count > 1 {
            leaf = Self::unshare_leaf(this, leaf);
        }
        let leaf_entries = KnaMapLeafNode_2::<Key, Value, MAX_KEYS>::entries(leaf);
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
        <SmallVector<*mut KnaMapLeafNode_2<Key, Value, MAX_KEYS>, 64>>::push_back(out_leaves, leaf);
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn build_tree_from_leaves<const M: usize, const K: usize>(
        this: *mut Self,
        leaves: *mut SmallVector<*mut KnaMapLeafNode_2<Key, Value, MAX_KEYS>, 64>,
        total_size: usize,
    ) where
        SmallVector<*mut KnaMapTreeNodeBase<Key, Value, MAX_KEYS>, 64>: rt::Destroy,
    {
        if <SmallVector<*mut KnaMapLeafNode_2<Key, Value, MAX_KEYS>, 64>>::empty(leaves) {
            (*this).root = std::ptr::null_mut::<KnaMapTreeNodeBase<Key, Value, MAX_KEYS>>();
            (*this).size = 0;
            return;
        }
        (*this).size = total_size as u32;
        if <SmallVector<*mut KnaMapLeafNode_2<Key, Value, MAX_KEYS>, 64>>::size(leaves) == 1 {
            (*this).root = *<SmallVector<*mut KnaMapLeafNode_2<Key, Value, MAX_KEYS>, 64>>::index(leaves, 0)
                as *mut KnaMapTreeNodeBase<Key, Value, MAX_KEYS>;
            return;
        }
        rt::object!(
            SmallVector<*mut KnaMapTreeNodeBase<Key, Value, MAX_KEYS>, 64>,
            current_level = <SmallVector<*mut KnaMapTreeNodeBase<Key, Value, MAX_KEYS>, 64>>::construct_7()
        );
        <SmallVector<*mut KnaMapTreeNodeBase<Key, Value, MAX_KEYS>, 64>>::reserve(
            current_level,
            <SmallVector<*mut KnaMapLeafNode_2<Key, Value, MAX_KEYS>, 64>>::size(leaves),
        );
        for l in rt::values(
            <SmallVector<*mut KnaMapLeafNode_2<Key, Value, MAX_KEYS>, 64>>::begin(leaves),
            <SmallVector<*mut KnaMapLeafNode_2<Key, Value, MAX_KEYS>, 64>>::end(leaves),
        ) {
            <SmallVector<*mut KnaMapTreeNodeBase<Key, Value, MAX_KEYS>, 64>>::push_back(
                current_level,
                l as *mut KnaMapTreeNodeBase<Key, Value, MAX_KEYS>,
            );
        }
        while <SmallVector<*mut KnaMapTreeNodeBase<Key, Value, MAX_KEYS>, 64>>::size(current_level) > 1 {
            rt::object!(
                SmallVector<*mut KnaMapTreeNodeBase<Key, Value, MAX_KEYS>, 64>,
                next_level = <SmallVector<*mut KnaMapTreeNodeBase<Key, Value, MAX_KEYS>, 64>>::construct_7()
            );
            let m = <SmallVector<*mut KnaMapTreeNodeBase<Key, Value, MAX_KEYS>, 64>>::size(current_level);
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
                    *<SmallVector<*mut KnaMapTreeNodeBase<Key, Value, MAX_KEYS>, 64>>::index(current_level, idx);
                for j in 1..group_size {
                    let child = *<SmallVector<*mut KnaMapTreeNodeBase<Key, Value, MAX_KEYS>, 64>>::index(
                        current_level,
                        idx.wrapping_add(j),
                    );
                    *(&raw mut (*parent).children as *mut *mut KnaMapTreeNodeBase<Key, Value, MAX_KEYS>).add(j) = child;
                    Self::set_key(parent, j - 1, *Self::min_key(child));
                }
                <SmallVector<*mut KnaMapTreeNodeBase<Key, Value, MAX_KEYS>, 64>>::push_back(
                    next_level,
                    parent as *mut KnaMapTreeNodeBase<Key, Value, MAX_KEYS>,
                );
                idx = idx.wrapping_add(group_size);
            }
            <SmallVector<*mut KnaMapTreeNodeBase<Key, Value, MAX_KEYS>, 64>>::assign_move_small_vector_move::<
                { INLINE_SIZE_64 },
            >(current_level, next_level);
        }
        (*this).root = *<SmallVector<*mut KnaMapTreeNodeBase<Key, Value, MAX_KEYS>, 64>>::index(current_level, 0);
    }
}

impl<Key: Copy, Value: Copy, const MAX_KEYS: usize, const N: usize> KnaMap<Key, Value, MAX_KEYS, N> {
    #[inline]
    pub unsafe fn new(pool: *mut KnaMapPool<Key, Value, MAX_KEYS, KnaMapLeafNode<Key, Value, MAX_KEYS>, N>) -> Self {
        Self { root: std::ptr::null_mut::<KnaMapTreeNodeBase<Key, Value, MAX_KEYS>>(), pool, size: 0 }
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
        (*this).root = std::ptr::null_mut::<KnaMapTreeNodeBase<Key, Value, MAX_KEYS>>();
        (*this).size = 0;
    }

    #[inline]
    pub unsafe fn begin(
        this: *const Self,
    ) -> KnaMapConstIterator<Key, Value, MAX_KEYS, KnaMapLeafNode<Key, Value, MAX_KEYS>, N> {
        rt::local!(v = KnaMapConstIterator::<Key, Value, MAX_KEYS, KnaMapLeafNode<Key, Value, MAX_KEYS>, N>::construct_with_root((*this).root));
        *v
    }

    #[inline]
    pub unsafe fn end(
        this: *const Self,
    ) -> KnaMapConstIterator<Key, Value, MAX_KEYS, KnaMapLeafNode<Key, Value, MAX_KEYS>, N> {
        rt::local!(
            v = KnaMapConstIterator::<Key, Value, MAX_KEYS, KnaMapLeafNode<Key, Value, MAX_KEYS>, N>::construct()
        );
        *v
    }

    #[inline]
    pub unsafe fn find(
        this: *const Self,
        k: *const Key,
    ) -> KnaMapConstIterator<Key, Value, MAX_KEYS, KnaMapLeafNode<Key, Value, MAX_KEYS>, N>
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
    pub unsafe fn try_emplace<T: Copy, Args0: Copy>(
        this: *mut Self,
        k: *const Key,
        args: T,
    ) -> pair<KnaMapIterator<Key, Value, MAX_KEYS>, bool>
    where
        Self: InsertImpl<Key, T, Value, Args0>,
    {
        let pair { first: ptr, second: inserted } =
            <Self as InsertImpl<Key, T, Value, Args0>>::insert_impl(this, k, args);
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
        first: KnaMapConstIterator<Key, Value, MAX_KEYS, KnaMapLeafNode<Key, Value, MAX_KEYS>, N>,
        last: KnaMapConstIterator<Key, Value, MAX_KEYS, KnaMapLeafNode<Key, Value, MAX_KEYS>, N>,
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
        while KnaMapConstIterator::<Key, Value, MAX_KEYS, KnaMapLeafNode<Key, Value, MAX_KEYS>, N>::ne(
            &raw const it,
            &raw const last,
        ) {
            if <Value as Empty>::empty(&raw const (*KnaMapConstIterator::<Key, Value, MAX_KEYS, KnaMapLeafNode<Key, Value, MAX_KEYS>, N>::arrow(&raw const it)).second) {
                return false;
            }
            KnaMapConstIterator::<Key, Value, MAX_KEYS, KnaMapLeafNode<Key, Value, MAX_KEYS>, N>::inc(&raw mut it);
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
    pub unsafe fn set_key(node: *mut KnaMapInternalNode<Key, Value, MAX_KEYS, N>, i: usize, k: Key) {
        rt::new_at(KnaMapInternalNode::<Key, Value, MAX_KEYS, N>::keys(node).add(i), k);
    }

    #[inline]
    pub unsafe fn min_key(mut node: *const KnaMapTreeNodeBase<Key, Value, MAX_KEYS>) -> *const Key {
        while !(*node).is_leaf {
            node = (*(node as *const KnaMapInternalNode<Key, Value, MAX_KEYS, N>)).children[0];
        }
        KnaMapLeafNode::<Key, Value, MAX_KEYS>::key(node as *const KnaMapLeafNode<Key, Value, MAX_KEYS>, 0)
    }

    #[inline]
    pub unsafe fn alloc_leaf(this: *mut Self) -> *mut KnaMapLeafNode<Key, Value, MAX_KEYS> {
        let node: *mut KnaMapLeafNode<Key, Value, MAX_KEYS>;
        if !(*(*this).pool).free_leaves.is_null() {
            node = (*(*this).pool).free_leaves;
            (*(*this).pool).free_leaves = *(*node).next_free();
        } else {
            node = Zone::allocate((*(*this).pool).zone, size_of::<KnaMapLeafNode<Key, Value, MAX_KEYS>>())
                as *mut KnaMapLeafNode<Key, Value, MAX_KEYS>;
        }
        (*node).base.ref_count = 1;
        (*node).base.num_keys = 0;
        (*node).base.is_leaf = true;
        node
    }

    #[inline]
    pub unsafe fn alloc_internal(this: *mut Self) -> *mut KnaMapInternalNode<Key, Value, MAX_KEYS, N> {
        let node: *mut KnaMapInternalNode<Key, Value, MAX_KEYS, N>;
        if !(*(*this).pool).free_internals.is_null() {
            node = (*(*this).pool).free_internals;
            (*(*this).pool).free_internals = *(*node).next_free();
        } else {
            node = Zone::allocate((*(*this).pool).zone, size_of::<KnaMapInternalNode<Key, Value, MAX_KEYS, N>>())
                as *mut KnaMapInternalNode<Key, Value, MAX_KEYS, N>;
        }
        (*node).base.ref_count = 1;
        (*node).base.num_keys = 0;
        (*node).base.is_leaf = false;
        node
    }

    #[inline]
    pub unsafe fn add_ref(node: *mut KnaMapTreeNodeBase<Key, Value, MAX_KEYS>) {
        if !node.is_null() {
            (*node).ref_count = (*node).ref_count.wrapping_add(1);
        }
    }

    #[inline]
    pub unsafe fn release_2(this: *mut Self, node: *mut KnaMapTreeNodeBase<Key, Value, MAX_KEYS>)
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
            let leaf = node as *mut KnaMapLeafNode<Key, Value, MAX_KEYS>;
            let entries = KnaMapLeafNode::<Key, Value, MAX_KEYS>::entries(leaf);
            let mut i: usize = 0;
            let n = (*leaf).base.num_keys as usize;
            while i < n {
                pair::<Key, Value>::destroy::<(), 0>(entries.add(i));
                i += 1;
            }
            *(*leaf).next_free() = (*(*this).pool).free_leaves;
            (*(*this).pool).free_leaves = leaf;
        } else {
            let internal = node as *mut KnaMapInternalNode<Key, Value, MAX_KEYS, N>;
            let mut i: usize = 0;
            let n = (*internal).base.num_keys as usize;
            while i <= n {
                Self::release_2(
                    this,
                    *(&raw mut (*internal).children as *mut *mut KnaMapTreeNodeBase<Key, Value, MAX_KEYS>).add(i),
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
        old_leaf: *mut KnaMapLeafNode<Key, Value, MAX_KEYS>,
    ) -> *mut KnaMapLeafNode<Key, Value, MAX_KEYS>
    where
        Value: NewCopy,
    {
        let new_leaf = Self::alloc_leaf(this);
        let count = (*old_leaf).base.num_keys as usize;
        (*new_leaf).base.num_keys = count as u16;
        let src = KnaMapLeafNode::<Key, Value, MAX_KEYS>::entries(old_leaf) as *const pair<Key, Value>;
        let dst = KnaMapLeafNode::<Key, Value, MAX_KEYS>::entries(new_leaf);
        for i in 0..count {
            rt::new_at(dst.add(i), pair::<Key, Value>::new_copy(src.add(i)));
        }
        (*old_leaf).base.ref_count = (*old_leaf).base.ref_count.wrapping_sub(1);
        new_leaf
    }

    #[inline]
    pub unsafe fn unshare_internal(
        this: *mut Self,
        old_internal: *mut KnaMapInternalNode<Key, Value, MAX_KEYS, N>,
    ) -> *mut KnaMapInternalNode<Key, Value, MAX_KEYS, N> {
        let new_internal = Self::alloc_internal(this);
        let count = (*old_internal).base.num_keys as usize;
        (*new_internal).base.num_keys = count as u16;
        let src_keys = KnaMapInternalNode::<Key, Value, MAX_KEYS, N>::keys(old_internal) as *const Key;
        for i in 0..count {
            Self::set_key(new_internal, i, *src_keys.add(i));
        }
        let mut i: usize = 0;
        while i <= count {
            let child =
                *(&raw mut (*old_internal).children as *mut *mut KnaMapTreeNodeBase<Key, Value, MAX_KEYS>).add(i);
            Self::add_ref(child);
            *(&raw mut (*new_internal).children as *mut *mut KnaMapTreeNodeBase<Key, Value, MAX_KEYS>).add(i) = child;
            i += 1;
        }
        (*old_internal).base.ref_count = (*old_internal).base.ref_count.wrapping_sub(1);
        new_internal
    }

    #[inline]
    pub unsafe fn unshare_path_to_leaf(
        this: *mut Self,
        path: *mut KnaMapPathEntry<Key, Value, MAX_KEYS, N>,
        depth: usize,
        mut leaf: *mut KnaMapLeafNode<Key, Value, MAX_KEYS>,
    ) -> *mut KnaMapLeafNode<Key, Value, MAX_KEYS>
    where
        Self: UnshareLeaf<Key, Value, MAX_KEYS>,
    {
        if depth == 0 {
            if (*leaf).base.ref_count > 1 {
                leaf = <Self as UnshareLeaf<Key, Value, MAX_KEYS>>::unshare_leaf(this, leaf);
                (*this).root = leaf as *mut KnaMapTreeNodeBase<Key, Value, MAX_KEYS>;
            }
            return leaf;
        }
        if (*(*path.add(0)).parent).base.ref_count > 1 {
            (*path.add(0)).parent = Self::unshare_internal(this, (*path.add(0)).parent);
            (*this).root = (*path.add(0)).parent as *mut KnaMapTreeNodeBase<Key, Value, MAX_KEYS>;
        }
        for d in 1..depth {
            if (*(*path.add(d)).parent).base.ref_count > 1 {
                (*path.add(d)).parent = Self::unshare_internal(this, (*path.add(d)).parent);
                *(&raw mut (*(*path.add(d - 1)).parent).children
                    as *mut *mut KnaMapTreeNodeBase<Key, Value, MAX_KEYS>)
                    .offset((*path.add(d - 1)).child_idx as isize) =
                    (*path.add(d)).parent as *mut KnaMapTreeNodeBase<Key, Value, MAX_KEYS>;
            }
        }
        if (*leaf).base.ref_count > 1 {
            leaf = <Self as UnshareLeaf<Key, Value, MAX_KEYS>>::unshare_leaf(this, leaf);
            *(&raw mut (*(*path.add(depth - 1)).parent).children
                as *mut *mut KnaMapTreeNodeBase<Key, Value, MAX_KEYS>)
                .offset((*path.add(depth - 1)).child_idx as isize) =
                leaf as *mut KnaMapTreeNodeBase<Key, Value, MAX_KEYS>;
        }
        leaf
    }

    #[inline]
    pub unsafe fn insert_into_non_full_leaf_kna_map_pool<T: Copy, U: Copy>(
        leaf: *mut KnaMapLeafNode<Key, Value, MAX_KEYS>,
        pos: usize,
        k: *const Key,
        args: *mut *mut KnaMapPool<T, T, MAX_KEYS, U, N>,
    ) -> *mut pair<Key, Value>
    where
        Value: modules_fuzztest::New<*mut Value, false, (), (), (), false>
            + AssignMove<*mut Value, (), ()>
            + Destroy<(), (), (), 0, 0, 0>
            + New<T, T, MAX_KEYS, U, N>,
    {
        let entries = KnaMapLeafNode::<Key, Value, MAX_KEYS>::entries(leaf);
        let count = (*leaf).base.num_keys as usize;
        if pos < count {
            rt::new_at(
                entries.add(count),
                pair::<Key, Value>::new_move::<false, (), (), (), false>(entries.add(count - 1)),
            );
            let mut i = count - 1;
            while i > pos {
                pair::<Key, Value>::assign_move_pair_move(entries.add(i), entries.add(i - 1));
                i -= 1;
            }
            pair::<Key, Value>::destroy::<(), 0>(entries.add(pos));
        }
        let res = rt::new_at(
            entries.add(pos),
            pair::<Key, Value>::with_pc_kna_map_pool::<T, MAX_KEYS, U, N>(
                PIECEWISE_CONSTRUCT,
                forward_as_tuple_10::<*const Key>(k),
                forward_as_tuple::<*mut *mut KnaMapPool<T, T, MAX_KEYS, U, N>>(args),
            ),
        );
        (*leaf).base.num_keys = (count + 1) as u16;
        res
    }

    #[inline]
    pub unsafe fn collect_leaves(
        node: *mut KnaMapTreeNodeBase<Key, Value, MAX_KEYS>,
        out: *mut SmallVector<*mut KnaMapLeafNode<Key, Value, MAX_KEYS>, 64>,
    ) {
        if (*node).is_leaf {
            <SmallVector<*mut KnaMapLeafNode<Key, Value, MAX_KEYS>, 64>>::push_back(
                out,
                node as *mut KnaMapLeafNode<Key, Value, MAX_KEYS>,
            );
            return;
        }
        let internal = node as *mut KnaMapInternalNode<Key, Value, MAX_KEYS, N>;
        let mut i: usize = 0;
        let n = (*internal).base.num_keys as usize;
        while i <= n {
            Self::collect_leaves(
                *(&raw mut (*internal).children as *mut *mut KnaMapTreeNodeBase<Key, Value, MAX_KEYS>).add(i),
                out,
            );
            i += 1;
        }
    }

    #[inline]
    pub unsafe fn append_or_coalesce_leaf_2<const M: usize>(
        this: *mut Self,
        out_leaves: *mut SmallVector<*mut KnaMapLeafNode<Key, Value, MAX_KEYS>, 64>,
        mut leaf: *mut KnaMapLeafNode<Key, Value, MAX_KEYS>,
    ) where
        Value: NewCopy
            + modules_fuzztest::New<*mut Value, false, (), (), (), false>
            + Destroy<(), (), (), 0, 0, 0>
            + AssignMove<*mut Value, (), ()>,
    {
        if <SmallVector<*mut KnaMapLeafNode<Key, Value, MAX_KEYS>, 64>>::empty(out_leaves) {
            <SmallVector<*mut KnaMapLeafNode<Key, Value, MAX_KEYS>, 64>>::push_back(out_leaves, leaf);
            return;
        }
        let mut prev = *<SmallVector<*mut KnaMapLeafNode<Key, Value, MAX_KEYS>, 64>>::back(out_leaves);
        if (*prev).base.num_keys as usize >= M && (*leaf).base.num_keys as usize >= M {
            <SmallVector<*mut KnaMapLeafNode<Key, Value, MAX_KEYS>, 64>>::push_back(out_leaves, leaf);
            return;
        }
        if (*prev).base.ref_count > 1 {
            prev = Self::unshare_leaf_2(this, prev);
            *<SmallVector<*mut KnaMapLeafNode<Key, Value, MAX_KEYS>, 64>>::back(out_leaves) = prev;
        }
        let prev_count = (*prev).base.num_keys as usize;
        let leaf_count = (*leaf).base.num_keys as usize;
        let total = prev_count + leaf_count;
        let prev_entries = KnaMapLeafNode::<Key, Value, MAX_KEYS>::entries(prev);
        if total <= MAX_KEYS {
            if (*leaf).base.ref_count == 1 {
                let leaf_entries = KnaMapLeafNode::<Key, Value, MAX_KEYS>::entries(leaf);
                for i in 0..leaf_count {
                    rt::new_at(
                        prev_entries.add(prev_count + i),
                        pair::<Key, Value>::new_move::<false, (), (), (), false>(leaf_entries.add(i)),
                    );
                }
            } else {
                let leaf_entries = KnaMapLeafNode::<Key, Value, MAX_KEYS>::entries(leaf) as *const pair<Key, Value>;
                for i in 0..leaf_count {
                    rt::new_at(prev_entries.add(prev_count + i), pair::<Key, Value>::new_copy(leaf_entries.add(i)));
                }
            }
            (*prev).base.num_keys = total as u16;
            Self::release_2(this, leaf as *mut KnaMapTreeNodeBase<Key, Value, MAX_KEYS>);
            return;
        }
        if (*leaf).base.ref_count > 1 {
            leaf = Self::unshare_leaf_2(this, leaf);
        }
        let leaf_entries = KnaMapLeafNode::<Key, Value, MAX_KEYS>::entries(leaf);
        let target_prev = total / 2;
        if prev_count < target_prev {
            let move_count = target_prev.wrapping_sub(prev_count);
            for i in 0..move_count {
                rt::new_at(
                    prev_entries.add(prev_count.wrapping_add(i)),
                    pair::<Key, Value>::new_move::<false, (), (), (), false>(leaf_entries.add(i)),
                );
            }
            for i in 0..leaf_count.wrapping_sub(move_count) {
                pair::<Key, Value>::assign_move_pair_move(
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
                        pair::<Key, Value>::new_move::<false, (), (), (), false>(leaf_entries.add(src_idx)),
                    );
                } else {
                    pair::<Key, Value>::assign_move_pair_move(leaf_entries.add(dst_idx), leaf_entries.add(src_idx));
                }
                i -= 1;
            }
            for i in 0..move_count {
                if i >= leaf_count {
                    rt::new_at(
                        leaf_entries.add(i),
                        pair::<Key, Value>::new_move::<false, (), (), (), false>(
                            prev_entries.add(target_prev.wrapping_add(i)),
                        ),
                    );
                } else {
                    pair::<Key, Value>::assign_move_pair_move(leaf_entries.add(i), prev_entries.add(target_prev + i));
                }
                pair::<Key, Value>::destroy::<(), 0>(prev_entries.add(target_prev.wrapping_add(i)));
            }
            (*prev).base.num_keys = target_prev as u16;
            (*leaf).base.num_keys = leaf_count.wrapping_add(move_count) as u16;
        }
        <SmallVector<*mut KnaMapLeafNode<Key, Value, MAX_KEYS>, 64>>::push_back(out_leaves, leaf);
    }

    #[inline]
    pub unsafe fn build_tree_from_leaves<const M: usize, const K: usize>(
        this: *mut Self,
        leaves: *mut SmallVector<*mut KnaMapLeafNode<Key, Value, MAX_KEYS>, 64>,
        total_size: usize,
    ) where
        SmallVector<*mut KnaMapTreeNodeBase<Key, Value, MAX_KEYS>, 64>: rt::Destroy,
    {
        if <SmallVector<*mut KnaMapLeafNode<Key, Value, MAX_KEYS>, 64>>::empty(leaves) {
            (*this).root = std::ptr::null_mut::<KnaMapTreeNodeBase<Key, Value, MAX_KEYS>>();
            (*this).size = 0;
            return;
        }
        (*this).size = total_size as u32;
        if <SmallVector<*mut KnaMapLeafNode<Key, Value, MAX_KEYS>, 64>>::size(leaves) == 1 {
            (*this).root = *<SmallVector<*mut KnaMapLeafNode<Key, Value, MAX_KEYS>, 64>>::index(leaves, 0)
                as *mut KnaMapTreeNodeBase<Key, Value, MAX_KEYS>;
            return;
        }
        rt::object!(
            SmallVector<*mut KnaMapTreeNodeBase<Key, Value, MAX_KEYS>, 64>,
            current_level = <SmallVector<*mut KnaMapTreeNodeBase<Key, Value, MAX_KEYS>, 64>>::construct_7()
        );
        <SmallVector<*mut KnaMapTreeNodeBase<Key, Value, MAX_KEYS>, 64>>::reserve(
            current_level,
            <SmallVector<*mut KnaMapLeafNode<Key, Value, MAX_KEYS>, 64>>::size(leaves),
        );
        for l in rt::values(
            <SmallVector<*mut KnaMapLeafNode<Key, Value, MAX_KEYS>, 64>>::begin(leaves),
            <SmallVector<*mut KnaMapLeafNode<Key, Value, MAX_KEYS>, 64>>::end(leaves),
        ) {
            <SmallVector<*mut KnaMapTreeNodeBase<Key, Value, MAX_KEYS>, 64>>::push_back(
                current_level,
                l as *mut KnaMapTreeNodeBase<Key, Value, MAX_KEYS>,
            );
        }
        while <SmallVector<*mut KnaMapTreeNodeBase<Key, Value, MAX_KEYS>, 64>>::size(current_level) > 1 {
            rt::object!(
                SmallVector<*mut KnaMapTreeNodeBase<Key, Value, MAX_KEYS>, 64>,
                next_level = <SmallVector<*mut KnaMapTreeNodeBase<Key, Value, MAX_KEYS>, 64>>::construct_7()
            );
            let m = <SmallVector<*mut KnaMapTreeNodeBase<Key, Value, MAX_KEYS>, 64>>::size(current_level);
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
                    *<SmallVector<*mut KnaMapTreeNodeBase<Key, Value, MAX_KEYS>, 64>>::index(current_level, idx);
                for j in 1..group_size {
                    let child = *<SmallVector<*mut KnaMapTreeNodeBase<Key, Value, MAX_KEYS>, 64>>::index(
                        current_level,
                        idx.wrapping_add(j),
                    );
                    *(&raw mut (*parent).children as *mut *mut KnaMapTreeNodeBase<Key, Value, MAX_KEYS>).add(j) = child;
                    Self::set_key(parent, j - 1, *Self::min_key(child));
                }
                <SmallVector<*mut KnaMapTreeNodeBase<Key, Value, MAX_KEYS>, 64>>::push_back(
                    next_level,
                    parent as *mut KnaMapTreeNodeBase<Key, Value, MAX_KEYS>,
                );
                idx = idx.wrapping_add(group_size);
            }
            <SmallVector<*mut KnaMapTreeNodeBase<Key, Value, MAX_KEYS>, 64>>::assign_move_small_vector_move::<
                { INLINE_SIZE_64 },
            >(current_level, next_level);
        }
        (*this).root = *<SmallVector<*mut KnaMapTreeNodeBase<Key, Value, MAX_KEYS>, 64>>::index(current_level, 0);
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
    pub unsafe fn insert_into_non_full_leaf(
        leaf: *mut KnaMapLeafNode_2<Key, Value, 4>,
        pos: usize,
        k: *const Key,
    ) -> *mut pair<Key, Value>
    where
        Value: scope::New,
    {
        let entries = KnaMapLeafNode_2::<Key, Value, 4>::entries(leaf);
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
            pair::<Key, Value>::with_pc_piecewise_construct_t::<*const Key>(
                PIECEWISE_CONSTRUCT,
                forward_as_tuple_10::<*const Key>(k),
                forward_as_tuple_2(),
            ),
        );
        (*leaf).base.num_keys = (count + 1) as u16;
        res
    }
}

impl KnaMapNodeInfo {
    #[inline]
    pub unsafe fn construct(this: *mut Self, other: *const Self, mutate: *mut KnownNodeAspectsClosure_3) {
        let made = Self::new_copy(other);
        rt::copy_bytes(this as *mut u8, &raw const made as *const u8, offset_of!(Self, size) + size_of::<u32>());
        Self::mutate_values::<KnownNodeAspectsClosure_3>(this, mutate);
    }

    #[inline]
    pub unsafe fn try_emplace_value_node(this: *mut Self, k: *const *mut ValueNode) -> PairKnaMapIterator_4 {
        let PairValueNodePtrPairPtr { first: ptr, second: inserted } = Self::insert_impl(this, k);
        PairKnaMapIterator_4::with_u1(<KnaMapIterator<*mut ValueNode, NodeInfo>>::new(ptr), inserted)
    }

    /// Rebuilds the map by applying `remap_key(const Key&)` to each key. If
    /// multiple keys map to the same normalized key, `combine(Value& dst, const
    /// Value& src)` merges subsequent colliding values into the first inserted
    /// value (visited in ascending original-key order).
    #[inline]
    pub unsafe fn remap_keys_with_combine(
        this: *mut Self,
        remap_key: *mut KnownNodeAspectsUnwrapIdentitiesAndPhisInKeysClosure,
        combine: *mut KnownNodeAspectsUnwrapIdentitiesAndPhisInKeysClosure_2,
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
            if KnownNodeAspectsUnwrapIdentitiesAndPhisInKeysClosure::call(remap_key, *k) != *k {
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
            let PairKnaMapIterator_4 { first: it, second: inserted } =
                Self::try_emplace::<*const NodeInfo, *const NodeInfo>(
                    &raw mut remapped,
                    &KnownNodeAspectsUnwrapIdentitiesAndPhisInKeysClosure::call(remap_key, *k),
                    v,
                );
            if !inserted {
                KnownNodeAspectsUnwrapIdentitiesAndPhisInKeysClosure_2::call(combine, &raw mut (*it.arrow()).second, v);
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
        if (*V8_FLAGS.p()).trace_maglev_kna.to_bool() {
            return false;
        }
        let mut unstable_entry: *const pair<*mut ValueNode, NodeInfo> =
            std::ptr::null::<pair<*mut ValueNode, NodeInfo>>();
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
        if (*V8_FLAGS.p()).trace_maglev_kna.to_bool() {
            return false;
        }
        let mut unstable_entry: *const pair<*mut ValueNode, NodeInfo> =
            std::ptr::null::<pair<*mut ValueNode, NodeInfo>>();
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
    pub unsafe fn value_equals_node_info(a: *const NodeInfo, b: *const NodeInfo) -> bool { NodeInfo::eq(a, b) }

    #[inline]
    pub unsafe fn find_mutable_entry(this: *mut Self, k: *const *mut ValueNode) -> *mut pair<*mut ValueNode, NodeInfo> {
        if (*this).root.is_null() {
            return std::ptr::null_mut::<pair<*mut ValueNode, NodeInfo>>();
        }
        rt::local!(path, [KnaMapPathEntryNodeInfo; MAX_DEPTH]);
        let mut depth: usize = 0;
        let mut curr = (*this).root;
        while !(*curr).is_leaf {
            let internal = curr as *mut KnaMapInternalNodeNodeInfo;
            let idx = Self::find_child_index(internal, k);
            *(path as *mut KnaMapPathEntryNodeInfo).add(depth) =
                KnaMapPathEntryNodeInfo { parent: internal, child_idx: idx as u16, _of: std::marker::PhantomData };
            depth = depth.wrapping_add(1);
            curr = *(&raw mut (*internal).children as *mut *mut KnaMapTreeNodeBase<*mut ValueNode, NodeInfo>).add(idx);
        }
        let mut leaf = curr as *mut KnaMapLeafNode<*mut ValueNode, NodeInfo>;
        let pos = Self::lower_bound(leaf, k);
        if pos == (*leaf).base.num_keys as usize || *<KnaMapLeafNode<*mut ValueNode, NodeInfo>>::key(leaf, pos) != *k {
            return std::ptr::null_mut::<pair<*mut ValueNode, NodeInfo>>();
        }
        leaf = Self::unshare_path_to_leaf(this, path as *mut KnaMapPathEntryNodeInfo, depth, leaf);
        <KnaMapLeafNode<*mut ValueNode, NodeInfo>>::entries(leaf).add(pos)
    }

    #[inline]
    pub unsafe fn insert_into_non_full_leaf_value_node_ptr_node_info(
        leaf: *mut KnaMapLeafNode<*mut ValueNode, NodeInfo>,
        pos: usize,
        k: *const *mut ValueNode,
    ) -> *mut pair<*mut ValueNode, NodeInfo> {
        let entries = <KnaMapLeafNode<*mut ValueNode, NodeInfo>>::entries(leaf);
        let count = (*leaf).base.num_keys as usize;
        if pos < count {
            rt::new_at(entries.add(count), *entries.add(count - 1));
            let mut i = count - 1;
            while i > pos {
                pair::<*mut ValueNode, NodeInfo>::assign_move(entries.add(i), entries.add(i - 1));
                i -= 1;
            }
        }
        let res = entries.add(pos);
        pair::<*mut ValueNode, NodeInfo>::construct_with_pc_tuple(
            res,
            PIECEWISE_CONSTRUCT,
            forward_as_tuple_10::<*const *mut ValueNode>(k),
            forward_as_tuple_2(),
        );
        (*leaf).base.num_keys = (count + 1) as u16;
        res
    }
}

impl KnaMapValueNodePtrValueNodePtr {
    #[inline]
    pub unsafe fn new_move(other: *mut Self) -> Self {
        let this = Self { root: (*other).root, pool: (*other).pool, size: (*other).size };
        (*other).root = std::ptr::null_mut::<KnaMapTreeNodeBase<*mut ValueNode, *mut ValueNode>>();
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
    pub unsafe fn destructively_merge_with_value_node_ptr_merge_for_loop_closure(
        this: *mut Self,
        rhs: *const Self,
        merge: *mut KnownNodeAspectsMergeForLoopClosure_3,
        keep_lhs_only: *mut KnownNodeAspectsMergeForLoopClosure_2,
    ) {
        if (*this).root.is_null() {
            return;
        }
        if (*rhs).root.is_null() {
            Self::erase_if::<KnaMapDestructivelyMergeWithClosureValueNodePtrMergeForLoopClosureRef>(
                this,
                &mut KnaMapDestructivelyMergeWithClosureValueNodePtrMergeForLoopClosureRef {
                    keep_lhs_only,
                    _of: std::marker::PhantomData,
                },
            );
            return;
        }
        if Self::is_shared_with(this, rhs)
            && Self::can_skip_shared_range::<
                KnaMapConstIteratorValueNodePtrValueNodePtr,
                *mut KnownNodeAspectsMergeForLoopClosure_3,
                false,
            >(Self::begin(this), Self::end(this), merge)
        {
            return;
        }
        let mut rhs_it = Self::begin(rhs);
        let mut rhs_end = Self::end(rhs);
        let mut eval_entry = KnaMapDestructivelyMergeWithClosureValueNodePtrMergeForLoopClosureRef_2 {
            merge,
            _of: std::marker::PhantomData,
        };
        let process_leaf = KnaMapDestructivelyMergeWithClosureValueNodePtrMergeForLoopClosureRef_3 {
            rhs_it: &raw mut rhs_it,
            rhs_end: &raw mut rhs_end,
            eval_entry: &raw mut eval_entry,
            keep_lhs_only,
            _of: std::marker::PhantomData,
        };
        if (*(*this).root).is_leaf {
            let mut leaf = (*this).root as *mut KnaMapLeafNode<*mut ValueNode, *mut ValueNode>;
            let old_count = (*leaf).base.num_keys as usize;
            let write_idx = KnaMapDestructivelyMergeWithClosureValueNodePtrMergeForLoopClosureRef_3::call_3::<
                KnaMapDestructivelyMergeWithClosureValueNodePtrMergeForLoopClosureRef_4,
            >(
                &raw const process_leaf,
                &raw mut leaf,
                (*leaf).base.ref_count == 1,
                &mut KnaMapDestructivelyMergeWithClosureValueNodePtrMergeForLoopClosureRef_4 {
                    this_: this,
                    _of: std::marker::PhantomData,
                },
            );
            if write_idx == old_count {
                return;
            }
            if write_idx == 0 {
                Self::release(this, (*this).root);
                (*this).root = std::ptr::null_mut::<KnaMapTreeNodeBase<*mut ValueNode, *mut ValueNode>>();
                (*this).size = 0;
                return;
            }
            (*leaf).base.num_keys = write_idx as u16;
            (*this).size = write_idx as u32;
            return;
        }
        rt::object!(old_leaves = SmallVectorLeafNode_5::construct_7());
        Self::collect_leaves((*this).root, old_leaves);
        rt::object!(out_leaves = SmallVectorLeafNode_5::construct_7());
        let mut tree_detached = false;
        let mut leaf_idx: usize = 0;
        let mut ensure_detached = KnaMapDestructivelyMergeWithClosureValueNodePtrMergeForLoopClosureRef_5 {
            tree_detached: &raw mut tree_detached,
            old_leaves,
            this_: this,
            out_leaves,
            leaf_idx: &raw mut leaf_idx,
            _of: std::marker::PhantomData,
        };
        let mut new_total_size: usize = 0;
        while leaf_idx < SmallVectorLeafNode_5::size(old_leaves) {
            'next: {
                let mut leaf = *SmallVectorLeafNode_5::index(old_leaves, leaf_idx);
                let old_count = (*leaf).base.num_keys as usize;
                let first_k = <KnaMapLeafNode<*mut ValueNode, *mut ValueNode>>::key(leaf, 0);
                while KnaMapConstIteratorValueNodePtrValueNodePtr::ne(&raw const rhs_it, &raw const rhs_end)
                    && (*KnaMapConstIteratorValueNodePtrValueNodePtr::arrow(&raw const rhs_it)).first < *first_k
                {
                    KnaMapConstIteratorValueNodePtrValueNodePtr::inc(&raw mut rhs_it);
                }
                if KnaMapConstIteratorValueNodePtrValueNodePtr::ne(&raw const rhs_it, &raw const rhs_end)
                    && KnaMapConstIteratorValueNodePtrValueNodePtr::current_leaf(&raw const rhs_it)
                        == leaf as *const KnaMapLeafNode<*mut ValueNode, *mut ValueNode>
                    && Self::can_skip_shared_range::<
                        *mut pair<*mut ValueNode, *mut ValueNode>,
                        *mut KnownNodeAspectsMergeForLoopClosure_3,
                        false,
                    >(
                        <KnaMapLeafNode<*mut ValueNode, *mut ValueNode>>::entries(leaf),
                        <KnaMapLeafNode<*mut ValueNode, *mut ValueNode>>::entries(leaf).add(old_count),
                        merge,
                    )
                {
                    KnaMapConstIteratorValueNodePtrValueNodePtr::skip_current_leaf(&raw mut rhs_it);
                    new_total_size = new_total_size.wrapping_add(old_count);
                    if tree_detached {
                        Self::append_or_coalesce_leaf(this, out_leaves, leaf);
                    }
                    break 'next;
                }
                let write_idx = KnaMapDestructivelyMergeWithClosureValueNodePtrMergeForLoopClosureRef_3::call_3::<
                    KnaMapDestructivelyMergeWithClosureValueNodePtrMergeForLoopClosureRef_6,
                >(
                    &raw const process_leaf,
                    &raw mut leaf,
                    tree_detached && (*leaf).base.ref_count == 1,
                    &mut KnaMapDestructivelyMergeWithClosureValueNodePtrMergeForLoopClosureRef_6 {
                        ensure_detached: &raw mut ensure_detached,
                        this_: this,
                        _of: std::marker::PhantomData,
                    },
                );
                if write_idx == 0 {
                    KnaMapDestructivelyMergeWithClosureValueNodePtrMergeForLoopClosureRef_5::call(
                        &raw const ensure_detached,
                    );
                    Self::release(this, leaf as *mut KnaMapTreeNodeBase<*mut ValueNode, *mut ValueNode>);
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
    pub unsafe fn destructively_merge_with_value_node_ptr_default_merge_func(
        this: *mut Self,
        rhs: *const Self,
        merge: *mut DefaultMergeFunc,
        keep_lhs_only: *mut NeverKeepLhsOnly,
    ) {
        if (*this).root.is_null() {
            return;
        }
        if (*rhs).root.is_null() {
            Self::clear(this);
            return;
        }
        if Self::is_shared_with(this, rhs)
            && Self::can_skip_shared_range::<KnaMapConstIteratorValueNodePtrValueNodePtr, DefaultMergeFunc, true>(
                Self::begin(this),
                Self::end(this),
                *merge,
            )
        {
            return;
        }
        let mut rhs_it = Self::begin(rhs);
        let mut rhs_end = Self::end(rhs);
        let mut eval_entry = KnaMapDestructivelyMergeWithClosureValueNodePtrDefaultMergeFuncValueNodePtr {
            merge,
            _of: std::marker::PhantomData,
        };
        let process_leaf = KnaMapDestructivelyMergeWithClosureValueNodePtrDefaultMergeFuncValueNodePtr_2 {
            rhs_it: &raw mut rhs_it,
            rhs_end: &raw mut rhs_end,
            eval_entry: &raw mut eval_entry,
            keep_lhs_only,
            _of: std::marker::PhantomData,
        };
        if (*(*this).root).is_leaf {
            let mut leaf = (*this).root as *mut KnaMapLeafNode<*mut ValueNode, *mut ValueNode>;
            let old_count = (*leaf).base.num_keys as usize;
            let write_idx = KnaMapDestructivelyMergeWithClosureValueNodePtrDefaultMergeFuncValueNodePtr_2::call_3::<
                KnaMapDestructivelyMergeWithClosureValueNodePtrDefaultMergeFuncValueNodePtr_3,
            >(
                &raw const process_leaf,
                &raw mut leaf,
                (*leaf).base.ref_count == 1,
                &mut KnaMapDestructivelyMergeWithClosureValueNodePtrDefaultMergeFuncValueNodePtr_3 {
                    this_: this,
                    _of: std::marker::PhantomData,
                },
            );
            if write_idx == old_count {
                return;
            }
            if write_idx == 0 {
                Self::release(this, (*this).root);
                (*this).root = std::ptr::null_mut::<KnaMapTreeNodeBase<*mut ValueNode, *mut ValueNode>>();
                (*this).size = 0;
                return;
            }
            (*leaf).base.num_keys = write_idx as u16;
            (*this).size = write_idx as u32;
            return;
        }
        rt::object!(old_leaves = SmallVectorLeafNode_5::construct_7());
        Self::collect_leaves((*this).root, old_leaves);
        rt::object!(out_leaves = SmallVectorLeafNode_5::construct_7());
        let mut tree_detached = false;
        let mut leaf_idx: usize = 0;
        let mut ensure_detached = KnaMapDestructivelyMergeWithClosureValueNodePtrDefaultMergeFuncValueNodePtr_4 {
            tree_detached: &raw mut tree_detached,
            old_leaves,
            this_: this,
            out_leaves,
            leaf_idx: &raw mut leaf_idx,
            _of: std::marker::PhantomData,
        };
        let mut new_total_size: usize = 0;
        while leaf_idx < SmallVectorLeafNode_5::size(old_leaves) {
            'next: {
                let mut leaf = *SmallVectorLeafNode_5::index(old_leaves, leaf_idx);
                let old_count = (*leaf).base.num_keys as usize;
                let first_k = <KnaMapLeafNode<*mut ValueNode, *mut ValueNode>>::key(leaf, 0);
                while KnaMapConstIteratorValueNodePtrValueNodePtr::ne(&raw const rhs_it, &raw const rhs_end)
                    && (*KnaMapConstIteratorValueNodePtrValueNodePtr::arrow(&raw const rhs_it)).first < *first_k
                {
                    KnaMapConstIteratorValueNodePtrValueNodePtr::inc(&raw mut rhs_it);
                }
                if KnaMapConstIteratorValueNodePtrValueNodePtr::ne(&raw const rhs_it, &raw const rhs_end)
                    && KnaMapConstIteratorValueNodePtrValueNodePtr::current_leaf(&raw const rhs_it)
                        == leaf as *const KnaMapLeafNode<*mut ValueNode, *mut ValueNode>
                    && Self::can_skip_shared_range::<*mut pair<*mut ValueNode, *mut ValueNode>, DefaultMergeFunc, true>(
                        <KnaMapLeafNode<*mut ValueNode, *mut ValueNode>>::entries(leaf),
                        <KnaMapLeafNode<*mut ValueNode, *mut ValueNode>>::entries(leaf).add(old_count),
                        *merge,
                    )
                {
                    KnaMapConstIteratorValueNodePtrValueNodePtr::skip_current_leaf(&raw mut rhs_it);
                    new_total_size = new_total_size.wrapping_add(old_count);
                    if tree_detached {
                        Self::append_or_coalesce_leaf(this, out_leaves, leaf);
                    }
                    break 'next;
                }
                let write_idx = KnaMapDestructivelyMergeWithClosureValueNodePtrDefaultMergeFuncValueNodePtr_2::call_3::<
                    KnaMapDestructivelyMergeWithClosureValueNodePtrDefaultMergeFuncValueNodePtr_5,
                >(
                    &raw const process_leaf,
                    &raw mut leaf,
                    tree_detached && (*leaf).base.ref_count == 1,
                    &mut KnaMapDestructivelyMergeWithClosureValueNodePtrDefaultMergeFuncValueNodePtr_5 {
                        ensure_detached: &raw mut ensure_detached,
                        this_: this,
                        _of: std::marker::PhantomData,
                    },
                );
                if write_idx == 0 {
                    KnaMapDestructivelyMergeWithClosureValueNodePtrDefaultMergeFuncValueNodePtr_4::call(
                        &raw const ensure_detached,
                    );
                    Self::release(this, leaf as *mut KnaMapTreeNodeBase<*mut ValueNode, *mut ValueNode>);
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
        while KnaMapConstIteratorValueNodePtrValueNodePtr::ne(&raw const a, &Self::end(this)) {
            if KnaMapConstIteratorValueNodePtrValueNodePtr::ne(&raw const b, &Self::end(bs))
                && KnaMapConstIteratorValueNodePtrValueNodePtr::current_leaf(&raw const a)
                    == KnaMapConstIteratorValueNodePtrValueNodePtr::current_leaf(&raw const b)
                && KnaMapConstIteratorValueNodePtrValueNodePtr::current_index(&raw const a)
                    == KnaMapConstIteratorValueNodePtrValueNodePtr::current_index(&raw const b)
            {
                KnaMapConstIteratorValueNodePtrValueNodePtr::skip_current_leaf(&raw mut a);
                KnaMapConstIteratorValueNodePtrValueNodePtr::skip_current_leaf(&raw mut b);
                continue;
            }
            if KnaMapConstIteratorValueNodePtrValueNodePtr::eq(&raw const b, &Self::end(bs)) {
                return false;
            }
            while (*KnaMapConstIteratorValueNodePtrValueNodePtr::arrow(&raw const b)).first
                < (*KnaMapConstIteratorValueNodePtrValueNodePtr::arrow(&raw const a)).first
            {
                KnaMapConstIteratorValueNodePtrValueNodePtr::inc(&raw mut b);
                if KnaMapConstIteratorValueNodePtrValueNodePtr::eq(&raw const b, &Self::end(bs)) {
                    return false;
                }
            }
            if (*KnaMapConstIteratorValueNodePtrValueNodePtr::arrow(&raw const a)).first
                != (*KnaMapConstIteratorValueNodePtrValueNodePtr::arrow(&raw const b)).first
            {
                return false;
            }
            if !rt::known(compare)(
                (*KnaMapConstIteratorValueNodePtrValueNodePtr::arrow(&raw const a)).second,
                (*KnaMapConstIteratorValueNodePtrValueNodePtr::arrow(&raw const b)).second,
            ) {
                return false;
            }
            KnaMapConstIteratorValueNodePtrValueNodePtr::inc(&raw mut a);
            KnaMapConstIteratorValueNodePtrValueNodePtr::inc(&raw mut b);
        }
        true
    }

    #[inline]
    pub unsafe fn insert_into_non_full_leaf_value_node_ptr_value_node(
        leaf: *mut KnaMapLeafNode<*mut ValueNode, *mut ValueNode>,
        pos: usize,
        k: *const *mut ValueNode,
    ) -> *mut pair<*mut ValueNode, *mut ValueNode> {
        let entries = <KnaMapLeafNode<*mut ValueNode, *mut ValueNode>>::entries(leaf);
        let count = (*leaf).base.num_keys as usize;
        if pos < count {
            rt::new_at(entries.add(count), *entries.add(count - 1));
            let mut i = count - 1;
            while i > pos {
                pair::<*mut ValueNode, *mut ValueNode>::assign_move(entries.add(i), entries.add(i - 1));
                i -= 1;
            }
        }
        let res = rt::new_at(
            entries.add(pos),
            pair::<*mut ValueNode, *mut ValueNode>::with_pc(
                PIECEWISE_CONSTRUCT,
                forward_as_tuple_10::<*const *mut ValueNode>(k),
                forward_as_tuple_2(),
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
            (*other).root = std::ptr::null_mut::<KnaMapTreeNodeBase<i32, i32, MAX_KEYS>>();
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
    ) -> KnaMapConstIterator<i32, i32, MAX_KEYS, KnaMapLeafNode_2<i32, i32, MAX_KEYS>, N> {
        Self::find_const_iterator(this, k)
    }

    #[inline]
    pub unsafe fn try_emplace<
        T: Copy,
        Args0: Copy,
        const M: u16,
        const K: usize,
        const L: usize,
        const N2: usize,
        const N2_2: usize,
    >(
        this: *mut Self,
        k: *const i32,
        args: T,
    ) -> pair<KnaMapIterator<i32, i32, MAX_KEYS>, bool>
    where
        pair<i32, i32>: New_3<*const i32, T>,
        T: ForwardAsTuple<Args0>,
    {
        let PairI32PairPtrBool { first: ptr, second: inserted } =
            Self::insert_impl::<T, Args0, M, K, L, N2, N2_2>(this, k, args);
        pair::with_u1(KnaMapIterator::<i32, i32, MAX_KEYS>::new(ptr), inserted)
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn erase<const M: usize, const K: usize>(this: *mut Self, k: *const i32) -> usize
    where
        SmallVector<*mut KnaMapTreeNodeBase<i32, i32, MAX_KEYS>, 64>: rt::Destroy,
        SmallVector<*mut KnaMapLeafNode_2<i32, i32, MAX_KEYS>, 64>: rt::Destroy,
    {
        if (*this).root.is_null() {
            return 0;
        }
        rt::local!(path, [KnaMapPathEntry<i32, i32, MAX_KEYS, N>; MAX_DEPTH]);
        let mut depth: usize = 0;
        let mut curr = (*this).root;
        while !(*curr).is_leaf {
            let internal = curr as *mut KnaMapInternalNode<i32, i32, MAX_KEYS, N>;
            let idx = Self::find_child_index(internal, k);
            *(path as *mut KnaMapPathEntry<i32, i32, MAX_KEYS, N>).add(depth) =
                KnaMapPathEntry::<i32, i32, MAX_KEYS, N> {
                    parent: internal,
                    child_idx: idx as u16,
                    _of: std::marker::PhantomData,
                };
            depth = depth.wrapping_add(1);
            curr = *(&raw mut (*internal).children as *mut *mut KnaMapTreeNodeBase<i32, i32, MAX_KEYS>).add(idx);
        }
        let mut leaf = curr as *mut KnaMapLeafNode_2<i32, i32, MAX_KEYS>;
        let pos = Self::lower_bound(leaf, k);
        if pos == (*leaf).base.num_keys as usize || *KnaMapLeafNode_2::<i32, i32, MAX_KEYS>::key(leaf, pos) != *k {
            return 0;
        }
        if depth == 0 || (*leaf).base.num_keys as usize > M {
            if depth == 0 && (*leaf).base.num_keys == 1 {
                Self::release(this, (*this).root);
                (*this).root = std::ptr::null_mut::<KnaMapTreeNodeBase<i32, i32, MAX_KEYS>>();
                (*this).size = 0;
                return 1;
            }
            leaf = Self::unshare_path_to_leaf(this, path as *mut KnaMapPathEntry<i32, i32, MAX_KEYS, N>, depth, leaf);
            let entries = KnaMapLeafNode_2::<i32, i32, MAX_KEYS>::entries(leaf);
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
        Self::erase_if::<KnaMapEraseClosure<i32, i32, MAX_KEYS>, M, K>(
            this,
            &mut KnaMapEraseClosure::<i32, i32, MAX_KEYS> { k, _of: std::marker::PhantomData },
        )
    }

    /// Visits all entries in ascending key order, allowing `fn(const Key&,
    /// Value&)` to mutate `Value&` in place without changing keys or erasing
    /// entries. Unshares only leaves where `fn` actually modifies `val`.
    #[inline]
    pub unsafe fn mutate_values<MutateFn: Copy>(this: *mut Self, fn_: *mut MutateFn)
    where
        Self: MutateValuesRec_2<MAX_KEYS, N, MutateFn>,
    {
        if (*this).root.is_null() {
            return;
        }
        rt::local!(path, [KnaMapPathEntry<i32, i32, MAX_KEYS, N>; MAX_DEPTH]);
        <Self as MutateValuesRec_2<MAX_KEYS, N, MutateFn>>::mutate_values_rec(
            this,
            (*this).root,
            path as *mut KnaMapPathEntry<i32, i32, MAX_KEYS, N>,
            0,
            /* path_unshared= */ true,
            fn_,
        );
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn remap_keys<const M: u16, const K: usize, const L: usize, const N2: usize, const N2_2: usize>(
        this: *mut Self,
        remap_key: *mut KnaMapTestRunRandomizedDifferentialAgainstStdMapClosure_6<Self>,
        combine: *mut KnaMapTestRunRandomizedDifferentialAgainstStdMapClosure_8<Self>,
    ) {
        if (*this).root.is_null() {
            return;
        }
        let mut any_changed = false;
        let mut begin = Self::begin(this);
        let end = Self::end(this);
        while KnaMapConstIterator::<i32, i32, MAX_KEYS, KnaMapLeafNode_2<i32, i32, MAX_KEYS>, N>::ne(
            &raw const begin,
            &raw const end,
        ) {
            let parts = KnaMapConstIterator::<i32, i32, MAX_KEYS, KnaMapLeafNode_2<i32, i32, MAX_KEYS>, N>::deref(
                &raw const begin,
            );
            let k = &raw const (*parts).first;
            if KnaMapTestRunRandomizedDifferentialAgainstStdMapClosure_6::<KnaMap_2<i32, i32, MAX_KEYS, N>>::call(
                remap_key, *k,
            ) != *k
            {
                any_changed = true;
                break;
            }
            KnaMapConstIterator::<i32, i32, MAX_KEYS, KnaMapLeafNode_2<i32, i32, MAX_KEYS>, N>::inc_2(&raw mut begin);
        }
        if !any_changed {
            return;
        }
        rt::scoped!(Self, remapped = Self::new((*this).pool));
        let mut begin_2 = Self::begin(this);
        let end_2 = Self::end(this);
        while KnaMapConstIterator::<i32, i32, MAX_KEYS, KnaMapLeafNode_2<i32, i32, MAX_KEYS>, N>::ne(
            &raw const begin_2,
            &raw const end_2,
        ) {
            let parts = KnaMapConstIterator::<i32, i32, MAX_KEYS, KnaMapLeafNode_2<i32, i32, MAX_KEYS>, N>::deref(
                &raw const begin_2,
            );
            let k = &raw const (*parts).first;
            let v = &raw const (*parts).second;
            let pair { first: it, second: inserted } = Self::try_emplace::<*const i32, *const i32, M, K, L, N2, N2_2>(
                &raw mut remapped,
                &KnaMapTestRunRandomizedDifferentialAgainstStdMapClosure_6::<KnaMap_2<i32, i32, MAX_KEYS, N>>::call(
                    remap_key, *k,
                ),
                v,
            );
            if !inserted {
                KnaMapTestRunRandomizedDifferentialAgainstStdMapClosure_8::<KnaMap_2<i32, i32, MAX_KEYS, N>>::call(
                    combine,
                    &raw mut (*it.arrow()).second,
                    *v,
                );
            }
            KnaMapConstIterator::<i32, i32, MAX_KEYS, KnaMapLeafNode_2<i32, i32, MAX_KEYS>, N>::inc_2(&raw mut begin_2);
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
        SmallVector<*mut KnaMapTreeNodeBase<i32, i32, MAX_KEYS>, 64>: rt::Destroy,
        SmallVector<*mut KnaMapLeafNode_2<i32, i32, MAX_KEYS>, 64>: rt::Destroy,
        KnaMapEraseIfClosure<i32, i32, MAX_KEYS, Pred>: Call_7<MAX_KEYS, KnaMapEraseIfClosure_2<i32, i32, MAX_KEYS, Pred, Self>>
            + Call_7<
                MAX_KEYS,
                KnaMapEraseIfClosure_3<i32, i32, MAX_KEYS, Pred, KnaMapLeafNode_2<i32, i32, MAX_KEYS>, Self>,
            >,
    {
        if (*this).root.is_null() {
            return 0;
        }
        let process_leaf = KnaMapEraseIfClosure::<i32, i32, MAX_KEYS, Pred> { pred, _of: std::marker::PhantomData };
        if (*(*this).root).is_leaf {
            let mut leaf = (*this).root as *mut KnaMapLeafNode_2<i32, i32, MAX_KEYS>;
            let old_count = (*leaf).base.num_keys as usize;
            let write_idx = <KnaMapEraseIfClosure<i32, i32, MAX_KEYS, Pred> as Call_7<
                MAX_KEYS,
                KnaMapEraseIfClosure_2<i32, i32, MAX_KEYS, Pred, Self>,
            >>::call(
                &raw const process_leaf,
                &raw mut leaf,
                (*leaf).base.ref_count == 1,
                &mut KnaMapEraseIfClosure_2::<i32, i32, MAX_KEYS, Pred, KnaMap_2<i32, i32, MAX_KEYS, N>> {
                    this_: this,
                    _of: std::marker::PhantomData,
                },
            );
            let erased = old_count.wrapping_sub(write_idx);
            if erased == 0 {
                return 0;
            }
            if write_idx == 0 {
                Self::release(this, (*this).root);
                (*this).root = std::ptr::null_mut::<KnaMapTreeNodeBase<i32, i32, MAX_KEYS>>();
                (*this).size = 0;
                return erased;
            }
            (*leaf).base.num_keys = write_idx as u16;
            (*this).size = (*this).size.wrapping_sub(erased as u32);
            return erased;
        }
        rt::object!(
            SmallVector<*mut KnaMapLeafNode_2<i32, i32, MAX_KEYS>, 64>,
            old_leaves = <SmallVector<*mut KnaMapLeafNode_2<i32, i32, MAX_KEYS>, 64>>::construct_7()
        );
        Self::collect_leaves((*this).root, old_leaves);
        rt::object!(
            SmallVector<*mut KnaMapLeafNode_2<i32, i32, MAX_KEYS>, 64>,
            out_leaves = <SmallVector<*mut KnaMapLeafNode_2<i32, i32, MAX_KEYS>, 64>>::construct_7()
        );
        let mut tree_detached = false;
        let mut leaf_idx: usize = 0;
        // Transfers ownership of all leaves from the internal tree to `old_leaves`
        // on the first mutation/erasure: increments each leaf's ref_count before
        // releasing `root` (which drops the internal nodes' references), so leaves
        // exclusively owned by `*this` end up with `ref_count == 1`.
        let mut ensure_detached = KnaMapEraseIfClosure_4::<
            i32,
            i32,
            MAX_KEYS,
            Pred,
            KnaMapLeafNode_2<i32, i32, MAX_KEYS>,
            KnaMap_2<i32, i32, MAX_KEYS, N>,
        > {
            tree_detached: &raw mut tree_detached,
            old_leaves,
            this_: this,
            out_leaves,
            leaf_idx: &raw mut leaf_idx,
            _of: std::marker::PhantomData,
        };
        let old_total_size = (*this).size as usize;
        let mut new_total_size: usize = 0;
        while leaf_idx < <SmallVector<*mut KnaMapLeafNode_2<i32, i32, MAX_KEYS>, 64>>::size(old_leaves) {
            'next: {
                let mut leaf =
                    *<SmallVector<*mut KnaMapLeafNode_2<i32, i32, MAX_KEYS>, 64>>::index(old_leaves, leaf_idx);
                let old_count = (*leaf).base.num_keys as usize;
                let write_idx = <KnaMapEraseIfClosure<i32, i32, MAX_KEYS, Pred> as Call_7<
                    MAX_KEYS,
                    KnaMapEraseIfClosure_3<i32, i32, MAX_KEYS, Pred, KnaMapLeafNode_2<i32, i32, MAX_KEYS>, Self>,
                >>::call(
                    &raw const process_leaf,
                    &raw mut leaf,
                    tree_detached && (*leaf).base.ref_count == 1,
                    &mut KnaMapEraseIfClosure_3::<
                        i32,
                        i32,
                        MAX_KEYS,
                        Pred,
                        KnaMapLeafNode_2<i32, i32, MAX_KEYS>,
                        KnaMap_2<i32, i32, MAX_KEYS, N>,
                    > {
                        ensure_detached: &raw mut ensure_detached,
                        this_: this,
                        _of: std::marker::PhantomData,
                    },
                );
                if write_idx == 0 {
                    KnaMapEraseIfClosure_4::<
                        i32,
                        i32,
                        MAX_KEYS,
                        Pred,
                        KnaMapLeafNode_2<i32, i32, MAX_KEYS>,
                        KnaMap_2<i32, i32, MAX_KEYS, N>,
                    >::call_2(&raw const ensure_detached);
                    Self::release(this, leaf as *mut KnaMapTreeNodeBase<i32, i32, MAX_KEYS>);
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
        merge: *mut KnaMapTestRunRandomizedDifferentialAgainstStdMapClosure<Self>,
        keep_lhs_only: *mut KnaMapTestRunRandomizedDifferentialAgainstStdMapClosure_2<Self>,
    ) where
        SmallVector<*mut KnaMapTreeNodeBase<i32, i32, MAX_KEYS>, 64>: rt::Destroy,
        SmallVector<*mut KnaMapLeafNode_2<i32, i32, MAX_KEYS>, 64>: rt::Destroy,
    {
        if (*this).root.is_null() {
            return;
        }
        if (*rhs).root.is_null() {
            Self::erase_if::<
                KnaMapDestructivelyMergeWithClosure_6<
                    i32,
                    i32,
                    MAX_KEYS,
                    KnaMapTestRunRandomizedDifferentialAgainstStdMapClosure<KnaMap_2<i32, i32, MAX_KEYS, N>>,
                    KnaMapTestRunRandomizedDifferentialAgainstStdMapClosure_2<KnaMap_2<i32, i32, MAX_KEYS, N>>,
                >,
                M,
                K,
            >(
                this,
                &mut KnaMapDestructivelyMergeWithClosure_6::<
                    i32,
                    i32,
                    MAX_KEYS,
                    KnaMapTestRunRandomizedDifferentialAgainstStdMapClosure<KnaMap_2<i32, i32, MAX_KEYS, N>>,
                    KnaMapTestRunRandomizedDifferentialAgainstStdMapClosure_2<KnaMap_2<i32, i32, MAX_KEYS, N>>,
                    KnaMapTestRunRandomizedDifferentialAgainstStdMapClosure_2<KnaMap_2<i32, i32, MAX_KEYS, N>>,
                > {
                    keep_lhs_only,
                    _of: std::marker::PhantomData,
                },
            );
            return;
        }
        if Self::is_shared_with(this, rhs)
            && Self::can_skip_shared_range::<
                KnaMapConstIterator<i32, i32, MAX_KEYS, KnaMapLeafNode_2<i32, i32, MAX_KEYS>, N>,
                *mut KnaMapTestRunRandomizedDifferentialAgainstStdMapClosure<KnaMap_2<i32, i32, MAX_KEYS, N>>,
                false,
            >(Self::begin(this), Self::end(this), merge)
        {
            return;
        }
        let mut rhs_it = Self::begin(rhs);
        let mut rhs_end = Self::end(rhs);
        let mut eval_entry = KnaMapDestructivelyMergeWithClosure_2::<
            i32,
            i32,
            MAX_KEYS,
            KnaMapTestRunRandomizedDifferentialAgainstStdMapClosure<KnaMap_2<i32, i32, MAX_KEYS, N>>,
            KnaMapTestRunRandomizedDifferentialAgainstStdMapClosure_2<KnaMap_2<i32, i32, MAX_KEYS, N>>,
            KnaMapTestRunRandomizedDifferentialAgainstStdMapClosure<KnaMap_2<i32, i32, MAX_KEYS, N>>,
        > {
            merge,
            _of: std::marker::PhantomData,
        };
        let process_leaf = KnaMapDestructivelyMergeWithClosure::<
            i32,
            i32,
            MAX_KEYS,
            KnaMapTestRunRandomizedDifferentialAgainstStdMapClosure<KnaMap_2<i32, i32, MAX_KEYS, N>>,
            KnaMapTestRunRandomizedDifferentialAgainstStdMapClosure_2<KnaMap_2<i32, i32, MAX_KEYS, N>>,
            KnaMapLeafNode_2<i32, i32, MAX_KEYS>,
            KnaMapTestRunRandomizedDifferentialAgainstStdMapClosure<KnaMap_2<i32, i32, MAX_KEYS, N>>,
            KnaMapTestRunRandomizedDifferentialAgainstStdMapClosure_2<KnaMap_2<i32, i32, MAX_KEYS, N>>,
            N,
        > {
            rhs_it: &raw mut rhs_it,
            rhs_end: &raw mut rhs_end,
            eval_entry: &raw mut eval_entry,
            keep_lhs_only,
            _of: std::marker::PhantomData,
        };
        if (*(*this).root).is_leaf {
            let mut leaf = (*this).root as *mut KnaMapLeafNode_2<i32, i32, MAX_KEYS>;
            let old_count = (*leaf).base.num_keys as usize;
            let write_idx = KnaMapDestructivelyMergeWithClosure::<
                i32,
                i32,
                MAX_KEYS,
                KnaMapTestRunRandomizedDifferentialAgainstStdMapClosure<KnaMap_2<i32, i32, MAX_KEYS, N>>,
                KnaMapTestRunRandomizedDifferentialAgainstStdMapClosure_2<KnaMap_2<i32, i32, MAX_KEYS, N>>,
                KnaMapLeafNode_2<i32, i32, MAX_KEYS>,
                KnaMapTestRunRandomizedDifferentialAgainstStdMapClosure<KnaMap_2<i32, i32, MAX_KEYS, N>>,
                KnaMapTestRunRandomizedDifferentialAgainstStdMapClosure_2<KnaMap_2<i32, i32, MAX_KEYS, N>>,
                N,
            >::call::<
                KnaMapDestructivelyMergeWithClosure_3<
                    i32,
                    i32,
                    MAX_KEYS,
                    KnaMapTestRunRandomizedDifferentialAgainstStdMapClosure<KnaMap_2<i32, i32, MAX_KEYS, N>>,
                    KnaMapTestRunRandomizedDifferentialAgainstStdMapClosure_2<KnaMap_2<i32, i32, MAX_KEYS, N>>,
                    KnaMap_2<i32, i32, MAX_KEYS, N>,
                >,
            >(
                &raw const process_leaf,
                &raw mut leaf,
                (*leaf).base.ref_count == 1,
                &mut KnaMapDestructivelyMergeWithClosure_3::<
                    i32,
                    i32,
                    MAX_KEYS,
                    KnaMapTestRunRandomizedDifferentialAgainstStdMapClosure<KnaMap_2<i32, i32, MAX_KEYS, N>>,
                    KnaMapTestRunRandomizedDifferentialAgainstStdMapClosure_2<KnaMap_2<i32, i32, MAX_KEYS, N>>,
                    KnaMap_2<i32, i32, MAX_KEYS, N>,
                > {
                    this_: this,
                    _of: std::marker::PhantomData,
                },
            );
            if write_idx == old_count {
                return;
            }
            if write_idx == 0 {
                Self::release(this, (*this).root);
                (*this).root = std::ptr::null_mut::<KnaMapTreeNodeBase<i32, i32, MAX_KEYS>>();
                (*this).size = 0;
                return;
            }
            (*leaf).base.num_keys = write_idx as u16;
            (*this).size = write_idx as u32;
            return;
        }
        rt::object!(
            SmallVector<*mut KnaMapLeafNode_2<i32, i32, MAX_KEYS>, 64>,
            old_leaves = <SmallVector<*mut KnaMapLeafNode_2<i32, i32, MAX_KEYS>, 64>>::construct_7()
        );
        Self::collect_leaves((*this).root, old_leaves);
        rt::object!(
            SmallVector<*mut KnaMapLeafNode_2<i32, i32, MAX_KEYS>, 64>,
            out_leaves = <SmallVector<*mut KnaMapLeafNode_2<i32, i32, MAX_KEYS>, 64>>::construct_7()
        );
        let mut tree_detached = false;
        let mut leaf_idx: usize = 0;
        let mut ensure_detached = KnaMapDestructivelyMergeWithClosure_5::<
            i32,
            i32,
            MAX_KEYS,
            KnaMapTestRunRandomizedDifferentialAgainstStdMapClosure<KnaMap_2<i32, i32, MAX_KEYS, N>>,
            KnaMapTestRunRandomizedDifferentialAgainstStdMapClosure_2<KnaMap_2<i32, i32, MAX_KEYS, N>>,
            KnaMapLeafNode_2<i32, i32, MAX_KEYS>,
            KnaMap_2<i32, i32, MAX_KEYS, N>,
        > {
            tree_detached: &raw mut tree_detached,
            old_leaves,
            this_: this,
            out_leaves,
            leaf_idx: &raw mut leaf_idx,
            _of: std::marker::PhantomData,
        };
        let mut new_total_size: usize = 0;
        while leaf_idx < <SmallVector<*mut KnaMapLeafNode_2<i32, i32, MAX_KEYS>, 64>>::size(old_leaves) {
            'next: {
                let mut leaf =
                    *<SmallVector<*mut KnaMapLeafNode_2<i32, i32, MAX_KEYS>, 64>>::index(old_leaves, leaf_idx);
                let old_count = (*leaf).base.num_keys as usize;
                let first_k = KnaMapLeafNode_2::<i32, i32, MAX_KEYS>::key(leaf, 0);
                while KnaMapConstIterator::<i32, i32, MAX_KEYS, KnaMapLeafNode_2<i32, i32, MAX_KEYS>, N>::ne(
                    &raw const rhs_it,
                    &raw const rhs_end,
                ) && (*KnaMapConstIterator::<i32, i32, MAX_KEYS, KnaMapLeafNode_2<i32, i32, MAX_KEYS>, N>::arrow(
                    &raw const rhs_it,
                ))
                .first
                    < *first_k
                {
                    KnaMapConstIterator::<i32, i32, MAX_KEYS, KnaMapLeafNode_2<i32, i32, MAX_KEYS>, N>::inc_2(
                        &raw mut rhs_it,
                    );
                }
                if KnaMapConstIterator::<i32, i32, MAX_KEYS, KnaMapLeafNode_2<i32, i32, MAX_KEYS>, N>::ne(
                    &raw const rhs_it,
                    &raw const rhs_end,
                ) && KnaMapConstIterator::<i32, i32, MAX_KEYS, KnaMapLeafNode_2<i32, i32, MAX_KEYS>, N>::current_leaf(
                    &raw const rhs_it,
                ) == leaf as *const KnaMapLeafNode_2<i32, i32, MAX_KEYS>
                    && Self::can_skip_shared_range::<
                        *mut pair<i32, i32>,
                        *mut KnaMapTestRunRandomizedDifferentialAgainstStdMapClosure<KnaMap_2<i32, i32, MAX_KEYS, N>>,
                        false,
                    >(
                        KnaMapLeafNode_2::<i32, i32, MAX_KEYS>::entries(leaf),
                        KnaMapLeafNode_2::<i32, i32, MAX_KEYS>::entries(leaf).add(old_count),
                        merge,
                    )
                {
                    KnaMapConstIterator::<i32, i32, MAX_KEYS, KnaMapLeafNode_2<i32, i32, MAX_KEYS>, N>::skip_current_leaf(&raw mut rhs_it);
                    new_total_size = new_total_size.wrapping_add(old_count);
                    if tree_detached {
                        Self::append_or_coalesce_leaf::<M>(this, out_leaves, leaf);
                    }
                    break 'next;
                }
                let write_idx = KnaMapDestructivelyMergeWithClosure::<
                    i32,
                    i32,
                    MAX_KEYS,
                    KnaMapTestRunRandomizedDifferentialAgainstStdMapClosure<KnaMap_2<i32, i32, MAX_KEYS, N>>,
                    KnaMapTestRunRandomizedDifferentialAgainstStdMapClosure_2<KnaMap_2<i32, i32, MAX_KEYS, N>>,
                    KnaMapLeafNode_2<i32, i32, MAX_KEYS>,
                    KnaMapTestRunRandomizedDifferentialAgainstStdMapClosure<KnaMap_2<i32, i32, MAX_KEYS, N>>,
                    KnaMapTestRunRandomizedDifferentialAgainstStdMapClosure_2<KnaMap_2<i32, i32, MAX_KEYS, N>>,
                    N,
                >::call::<
                    KnaMapDestructivelyMergeWithClosure_4<
                        i32,
                        i32,
                        MAX_KEYS,
                        KnaMapTestRunRandomizedDifferentialAgainstStdMapClosure<KnaMap_2<i32, i32, MAX_KEYS, N>>,
                        KnaMapTestRunRandomizedDifferentialAgainstStdMapClosure_2<KnaMap_2<i32, i32, MAX_KEYS, N>>,
                        KnaMapLeafNode_2<i32, i32, MAX_KEYS>,
                        KnaMap_2<i32, i32, MAX_KEYS, N>,
                    >,
                >(
                    &raw const process_leaf,
                    &raw mut leaf,
                    tree_detached && (*leaf).base.ref_count == 1,
                    &mut KnaMapDestructivelyMergeWithClosure_4::<
                        i32,
                        i32,
                        MAX_KEYS,
                        KnaMapTestRunRandomizedDifferentialAgainstStdMapClosure<KnaMap_2<i32, i32, MAX_KEYS, N>>,
                        KnaMapTestRunRandomizedDifferentialAgainstStdMapClosure_2<KnaMap_2<i32, i32, MAX_KEYS, N>>,
                        KnaMapLeafNode_2<i32, i32, MAX_KEYS>,
                        KnaMap_2<i32, i32, MAX_KEYS, N>,
                    > {
                        ensure_detached: &raw mut ensure_detached,
                        this_: this,
                        _of: std::marker::PhantomData,
                    },
                );
                if write_idx == 0 {
                    KnaMapDestructivelyMergeWithClosure_5::<
                        i32,
                        i32,
                        MAX_KEYS,
                        KnaMapTestRunRandomizedDifferentialAgainstStdMapClosure<KnaMap_2<i32, i32, MAX_KEYS, N>>,
                        KnaMapTestRunRandomizedDifferentialAgainstStdMapClosure_2<KnaMap_2<i32, i32, MAX_KEYS, N>>,
                        KnaMapLeafNode_2<i32, i32, MAX_KEYS>,
                        KnaMap_2<i32, i32, MAX_KEYS, N>,
                    >::call_2(&raw const ensure_detached);
                    Self::release(this, leaf as *mut KnaMapTreeNodeBase<i32, i32, MAX_KEYS>);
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

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn includes(
        this: *const Self,
        bs: *const Self,
        compare: *const KnaMapTestRunRandomizedDifferentialAgainstStdMapClosure_9<Self>,
        is_empty: KnaMapTestRunRandomizedDifferentialAgainstStdMapClosure_10<Self>,
    ) -> bool {
        if Self::is_shared_with(this, bs) {
            return true;
        }
        let mut a = Self::begin(this);
        let mut b = Self::begin(bs);
        while KnaMapConstIterator::<i32, i32, MAX_KEYS, KnaMapLeafNode_2<i32, i32, MAX_KEYS>, N>::ne(
            &raw const a,
            &Self::end(this),
        ) {
            if KnaMapConstIterator::<i32, i32, MAX_KEYS, KnaMapLeafNode_2<i32, i32, MAX_KEYS>, N>::ne(
                &raw const b,
                &Self::end(bs),
            ) && KnaMapConstIterator::<i32, i32, MAX_KEYS, KnaMapLeafNode_2<i32, i32, MAX_KEYS>, N>::current_leaf(
                &raw const a,
            )
                == KnaMapConstIterator::<i32, i32, MAX_KEYS, KnaMapLeafNode_2<i32, i32, MAX_KEYS>, N>::current_leaf(
                    &raw const b,
                )
                && KnaMapConstIterator::<i32, i32, MAX_KEYS, KnaMapLeafNode_2<i32, i32, MAX_KEYS>, N>::current_index(
                    &raw const a,
                )
                    == KnaMapConstIterator::<i32, i32, MAX_KEYS, KnaMapLeafNode_2<i32, i32, MAX_KEYS>, N>::current_index(
                        &raw const b,
                    )
            {
                KnaMapConstIterator::<i32, i32, MAX_KEYS, KnaMapLeafNode_2<i32, i32, MAX_KEYS>, N>::skip_current_leaf(
                    &raw mut a,
                );
                KnaMapConstIterator::<i32, i32, MAX_KEYS, KnaMapLeafNode_2<i32, i32, MAX_KEYS>, N>::skip_current_leaf(
                    &raw mut b,
                );
                continue;
            }
            if KnaMapTestRunRandomizedDifferentialAgainstStdMapClosure_10::<KnaMap_2<i32, i32, MAX_KEYS, N>>::call(
                &raw const is_empty,
                (*KnaMapConstIterator::<i32, i32, MAX_KEYS, KnaMapLeafNode_2<i32, i32, MAX_KEYS>, N>::arrow(
                    &raw const a,
                ))
                .second,
            ) {
                KnaMapConstIterator::<i32, i32, MAX_KEYS, KnaMapLeafNode_2<i32, i32, MAX_KEYS>, N>::inc_2(&raw mut a);
                continue;
            }
            if KnaMapConstIterator::<i32, i32, MAX_KEYS, KnaMapLeafNode_2<i32, i32, MAX_KEYS>, N>::eq(
                &raw const b,
                &Self::end(bs),
            ) {
                return false;
            }
            while (*KnaMapConstIterator::<i32, i32, MAX_KEYS, KnaMapLeafNode_2<i32, i32, MAX_KEYS>, N>::arrow(
                &raw const b,
            ))
            .first
                < (*KnaMapConstIterator::<i32, i32, MAX_KEYS, KnaMapLeafNode_2<i32, i32, MAX_KEYS>, N>::arrow(
                    &raw const a,
                ))
                .first
            {
                KnaMapConstIterator::<i32, i32, MAX_KEYS, KnaMapLeafNode_2<i32, i32, MAX_KEYS>, N>::inc_2(&raw mut b);
                if KnaMapConstIterator::<i32, i32, MAX_KEYS, KnaMapLeafNode_2<i32, i32, MAX_KEYS>, N>::eq(
                    &raw const b,
                    &Self::end(bs),
                ) {
                    return false;
                }
            }
            if (*KnaMapConstIterator::<i32, i32, MAX_KEYS, KnaMapLeafNode_2<i32, i32, MAX_KEYS>, N>::arrow(
                &raw const a,
            ))
            .first
                != (*KnaMapConstIterator::<i32, i32, MAX_KEYS, KnaMapLeafNode_2<i32, i32, MAX_KEYS>, N>::arrow(
                    &raw const b,
                ))
                .first
            {
                return false;
            }
            if !KnaMapTestRunRandomizedDifferentialAgainstStdMapClosure_9::<KnaMap_2<i32, i32, MAX_KEYS, N>>::call(
                compare,
                (*KnaMapConstIterator::<i32, i32, MAX_KEYS, KnaMapLeafNode_2<i32, i32, MAX_KEYS>, N>::arrow(
                    &raw const a,
                ))
                .second,
                (*KnaMapConstIterator::<i32, i32, MAX_KEYS, KnaMapLeafNode_2<i32, i32, MAX_KEYS>, N>::arrow(
                    &raw const b,
                ))
                .second,
            ) {
                return false;
            }
            KnaMapConstIterator::<i32, i32, MAX_KEYS, KnaMapLeafNode_2<i32, i32, MAX_KEYS>, N>::inc_2(&raw mut a);
            KnaMapConstIterator::<i32, i32, MAX_KEYS, KnaMapLeafNode_2<i32, i32, MAX_KEYS>, N>::inc_2(&raw mut b);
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
        while KnaMapConstIterator::<i32, i32, MAX_KEYS, KnaMapLeafNode_2<i32, i32, MAX_KEYS>, N>::ne(
            &raw const a,
            &Self::end(this),
        ) {
            if KnaMapConstIterator::<i32, i32, MAX_KEYS, KnaMapLeafNode_2<i32, i32, MAX_KEYS>, N>::ne(
                &raw const b,
                &Self::end(bs),
            ) && KnaMapConstIterator::<i32, i32, MAX_KEYS, KnaMapLeafNode_2<i32, i32, MAX_KEYS>, N>::current_leaf(
                &raw const a,
            )
                == KnaMapConstIterator::<i32, i32, MAX_KEYS, KnaMapLeafNode_2<i32, i32, MAX_KEYS>, N>::current_leaf(
                    &raw const b,
                )
                && KnaMapConstIterator::<i32, i32, MAX_KEYS, KnaMapLeafNode_2<i32, i32, MAX_KEYS>, N>::current_index(
                    &raw const a,
                )
                    == KnaMapConstIterator::<i32, i32, MAX_KEYS, KnaMapLeafNode_2<i32, i32, MAX_KEYS>, N>::current_index(
                        &raw const b,
                    )
            {
                KnaMapConstIterator::<i32, i32, MAX_KEYS, KnaMapLeafNode_2<i32, i32, MAX_KEYS>, N>::skip_current_leaf(
                    &raw mut a,
                );
                KnaMapConstIterator::<i32, i32, MAX_KEYS, KnaMapLeafNode_2<i32, i32, MAX_KEYS>, N>::skip_current_leaf(
                    &raw mut b,
                );
                continue;
            }
            if KnaMapConstIterator::<i32, i32, MAX_KEYS, KnaMapLeafNode_2<i32, i32, MAX_KEYS>, N>::eq(
                &raw const b,
                &Self::end(bs),
            ) {
                return false;
            }
            while (*KnaMapConstIterator::<i32, i32, MAX_KEYS, KnaMapLeafNode_2<i32, i32, MAX_KEYS>, N>::arrow(
                &raw const b,
            ))
            .first
                < (*KnaMapConstIterator::<i32, i32, MAX_KEYS, KnaMapLeafNode_2<i32, i32, MAX_KEYS>, N>::arrow(
                    &raw const a,
                ))
                .first
            {
                KnaMapConstIterator::<i32, i32, MAX_KEYS, KnaMapLeafNode_2<i32, i32, MAX_KEYS>, N>::inc_2(&raw mut b);
                if KnaMapConstIterator::<i32, i32, MAX_KEYS, KnaMapLeafNode_2<i32, i32, MAX_KEYS>, N>::eq(
                    &raw const b,
                    &Self::end(bs),
                ) {
                    return false;
                }
            }
            if (*KnaMapConstIterator::<i32, i32, MAX_KEYS, KnaMapLeafNode_2<i32, i32, MAX_KEYS>, N>::arrow(
                &raw const a,
            ))
            .first
                != (*KnaMapConstIterator::<i32, i32, MAX_KEYS, KnaMapLeafNode_2<i32, i32, MAX_KEYS>, N>::arrow(
                    &raw const b,
                ))
                .first
            {
                return false;
            }
            if !(*compare).call_5(
                (*KnaMapConstIterator::<i32, i32, MAX_KEYS, KnaMapLeafNode_2<i32, i32, MAX_KEYS>, N>::arrow(
                    &raw const a,
                ))
                .second,
                (*KnaMapConstIterator::<i32, i32, MAX_KEYS, KnaMapLeafNode_2<i32, i32, MAX_KEYS>, N>::arrow(
                    &raw const b,
                ))
                .second,
            ) {
                return false;
            }
            KnaMapConstIterator::<i32, i32, MAX_KEYS, KnaMapLeafNode_2<i32, i32, MAX_KEYS>, N>::inc_2(&raw mut a);
            KnaMapConstIterator::<i32, i32, MAX_KEYS, KnaMapLeafNode_2<i32, i32, MAX_KEYS>, N>::inc_2(&raw mut b);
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
        leaf: *mut KnaMapLeafNode_2<i32, i32, MAX_KEYS>,
        pos: usize,
        k: *const i32,
    ) -> *mut pair<i32, i32> {
        let entries = KnaMapLeafNode_2::<i32, i32, MAX_KEYS>::entries(leaf);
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
            pair::<i32, i32>::with_pc_piecewise_construct_t_3(
                PIECEWISE_CONSTRUCT,
                forward_as_tuple_10::<*const i32>(k),
                forward_as_tuple_2(),
            ),
        );
        (*leaf).base.num_keys = (count + 1) as u16;
        res
    }

    #[inline]
    pub unsafe fn insert_into_non_full_leaf_usize<T: Copy, Args0: Copy>(
        leaf: *mut KnaMapLeafNode_2<i32, i32, MAX_KEYS>,
        pos: usize,
        k: *const i32,
        args: T,
    ) -> *mut pair<i32, i32>
    where
        pair<i32, i32>: New_3<*const i32, T>,
        T: ForwardAsTuple<Args0>,
    {
        let entries = KnaMapLeafNode_2::<i32, i32, MAX_KEYS>::entries(leaf);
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
            pair::<i32, i32>::with_pc_2::<*const i32, T>(
                PIECEWISE_CONSTRUCT,
                forward_as_tuple_10::<*const i32>(k),
                <T as ForwardAsTuple<Args0>>::forward_as_tuple(args),
            ),
        );
        (*leaf).base.num_keys = (count + 1) as u16;
        res
    }

    #[inline]
    pub unsafe fn insert_impl<
        T: Copy,
        Args0: Copy,
        const M: u16,
        const K: usize,
        const L: usize,
        const N2: usize,
        const N2_2: usize,
    >(
        this: *mut Self,
        k: *const i32,
        args: T,
    ) -> PairI32PairPtrBool
    where
        pair<i32, i32>: New_3<*const i32, T>,
        T: ForwardAsTuple<Args0>,
    {
        if (*this).root.is_null() {
            let mut leaf = Self::alloc_leaf(this);
            let res = Self::insert_into_non_full_leaf_usize::<T, Args0>(leaf, 0, k, args);
            (*this).root = leaf as *mut KnaMapTreeNodeBase<i32, i32, MAX_KEYS>;
            (*this).size = 1;
            return PairI32PairPtrBool::with_u1(res, true);
        }
        rt::local!(path, [KnaMapPathEntry<i32, i32, MAX_KEYS, N>; MAX_DEPTH]);
        let mut depth: usize = 0;
        let mut curr = (*this).root;
        while !(*curr).is_leaf {
            let internal = curr as *mut KnaMapInternalNode<i32, i32, MAX_KEYS, N>;
            let idx = Self::find_child_index(internal, k);
            *(path as *mut KnaMapPathEntry<i32, i32, MAX_KEYS, N>).add(depth) =
                KnaMapPathEntry::<i32, i32, MAX_KEYS, N> {
                    parent: internal,
                    child_idx: idx as u16,
                    _of: std::marker::PhantomData,
                };
            depth = depth.wrapping_add(1);
            curr = *(&raw mut (*internal).children as *mut *mut KnaMapTreeNodeBase<i32, i32, MAX_KEYS>).add(idx);
        }
        let mut leaf = curr as *mut KnaMapLeafNode_2<i32, i32, MAX_KEYS>;
        let pos = Self::lower_bound(leaf, k);
        leaf = Self::unshare_path_to_leaf(this, path as *mut KnaMapPathEntry<i32, i32, MAX_KEYS, N>, depth, leaf);
        if pos < (*leaf).base.num_keys as usize && *KnaMapLeafNode_2::<i32, i32, MAX_KEYS>::key(leaf, pos) == *k {
            return PairI32PairPtrBool::with_u1(KnaMapLeafNode_2::<i32, i32, MAX_KEYS>::entries(leaf).add(pos), false);
        }
        (*this).size = (*this).size.wrapping_add(1);
        if (*leaf).base.num_keys < M {
            return PairI32PairPtrBool::with_u1(
                Self::insert_into_non_full_leaf_usize::<T, Args0>(leaf, pos, k, args),
                true,
            );
        }
        // Split full leaf into `leaf` (left) and `right`.
        let right = Self::alloc_leaf(this);
        let left_entries = KnaMapLeafNode_2::<i32, i32, MAX_KEYS>::entries(leaf);
        let right_entries = KnaMapLeafNode_2::<i32, i32, MAX_KEYS>::entries(right);
        let inserted_ptr: *mut pair<i32, i32> = if pos <= K {
            for i in 0..K {
                rt::new_at(right_entries.add(i), *left_entries.add(K + i));
            }
            (*right).base.num_keys = K as u16;
            (*leaf).base.num_keys = K as u16;
            Self::insert_into_non_full_leaf_usize::<T, Args0>(leaf, pos, k, args)
        } else {
            let split = K + 1;
            let right_initial: usize = MAX_KEYS - (K + 1);
            for i in 0..right_initial {
                rt::new_at(right_entries.add(i), *left_entries.add(split + i));
            }
            (*leaf).base.num_keys = split as u16;
            (*right).base.num_keys = right_initial as u16;
            Self::insert_into_non_full_leaf_usize::<T, Args0>(right, pos - split, k, args)
        };
        let mut up_key = *KnaMapLeafNode_2::<i32, i32, MAX_KEYS>::key(right, 0);
        let mut up_child = right as *mut KnaMapTreeNodeBase<i32, i32, MAX_KEYS>;
        let mut d = (depth as i32).wrapping_sub(1);
        while d >= 0 {
            {
                let parent = (*(path as *mut KnaMapPathEntry<i32, i32, MAX_KEYS, N>).offset(d as isize)).parent;
                let idx =
                    (*(path as *mut KnaMapPathEntry<i32, i32, MAX_KEYS, N>).offset(d as isize)).child_idx as usize;
                let p_count = (*parent).base.num_keys as usize;
                if p_count < MAX_KEYS {
                    let p_keys = KnaMapInternalNode::<i32, i32, MAX_KEYS, N>::keys(parent);
                    let mut i = p_count;
                    while i > idx {
                        Self::set_key(parent, i, *p_keys.add(i - 1));
                        *(&raw mut (*parent).children as *mut *mut KnaMapTreeNodeBase<i32, i32, MAX_KEYS>)
                            .add(i.wrapping_add(1)) =
                            *(&raw mut (*parent).children as *mut *mut KnaMapTreeNodeBase<i32, i32, MAX_KEYS>).add(i);
                        i -= 1;
                    }
                    Self::set_key(parent, idx, up_key);
                    *(&raw mut (*parent).children as *mut *mut KnaMapTreeNodeBase<i32, i32, MAX_KEYS>).add(idx + 1) =
                        up_child;
                    (*parent).base.num_keys = (p_count + 1) as u16;
                    return PairI32PairPtrBool::with_u1(inserted_ptr, true);
                }
                // Split full InternalNode `parent`.
                rt::local!(tmp_keys_buf, rt::Align4<[i8; L]>);
                let tmp_keys = launder::<*mut i32>(&raw mut (*tmp_keys_buf).0 as *mut i32);
                rt::local!(tmp_children, [*mut KnaMapTreeNodeBase<i32, i32, MAX_KEYS>; N2]);
                let p_keys = KnaMapInternalNode::<i32, i32, MAX_KEYS, N>::keys(parent) as *const i32;
                for i in 0..idx {
                    rt::new_at(tmp_keys.add(i), *p_keys.add(i));
                    *(tmp_children as *mut *mut KnaMapTreeNodeBase<i32, i32, MAX_KEYS>).add(i) =
                        *(&raw mut (*parent).children as *mut *mut KnaMapTreeNodeBase<i32, i32, MAX_KEYS>).add(i);
                }
                *(tmp_children as *mut *mut KnaMapTreeNodeBase<i32, i32, MAX_KEYS>).add(idx) =
                    *(&raw mut (*parent).children as *mut *mut KnaMapTreeNodeBase<i32, i32, MAX_KEYS>).add(idx);
                rt::new_at(tmp_keys.add(idx), up_key);
                *(tmp_children as *mut *mut KnaMapTreeNodeBase<i32, i32, MAX_KEYS>).add(idx + 1) = up_child;
                for i in idx..MAX_KEYS {
                    rt::new_at(tmp_keys.add(i + 1), *p_keys.add(i));
                    *(tmp_children as *mut *mut KnaMapTreeNodeBase<i32, i32, MAX_KEYS>).add(i + 2) =
                        *(&raw mut (*parent).children as *mut *mut KnaMapTreeNodeBase<i32, i32, MAX_KEYS>).add(i + 1);
                }
                (*parent).base.num_keys = K as u16;
                for i in 0..K {
                    Self::set_key(parent, i, *tmp_keys.add(i));
                    *(&raw mut (*parent).children as *mut *mut KnaMapTreeNodeBase<i32, i32, MAX_KEYS>).add(i) =
                        *(tmp_children as *mut *mut KnaMapTreeNodeBase<i32, i32, MAX_KEYS>).add(i);
                }
                (*parent).children[N2_2] = (*tmp_children)[N2_2];
                let right_internal = Self::alloc_internal(this);
                (*right_internal).base.num_keys = K as u16;
                for i in 0..K {
                    Self::set_key(right_internal, i, *tmp_keys.add(K + 1 + i));
                    *(&raw mut (*right_internal).children as *mut *mut KnaMapTreeNodeBase<i32, i32, MAX_KEYS>).add(i) =
                        *(tmp_children as *mut *mut KnaMapTreeNodeBase<i32, i32, MAX_KEYS>).add(K + 1 + i);
                }
                (*right_internal).children[N2_2] = (*tmp_children)[N];
                up_key = *tmp_keys.add(K);
                up_child = right_internal as *mut KnaMapTreeNodeBase<i32, i32, MAX_KEYS>;
            }
            d -= 1;
        }
        check_lt!(depth.wrapping_add(1));
        let new_root = Self::alloc_internal(this);
        (*new_root).base.num_keys = 1;
        Self::set_key(new_root, 0, up_key);
        (*new_root).children[0] = (*this).root;
        (*new_root).children[1] = up_child;
        (*this).root = new_root as *mut KnaMapTreeNodeBase<i32, i32, MAX_KEYS>;
        PairI32PairPtrBool::with_u1(inserted_ptr, true)
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn mutate_values_rec(
        this: *mut Self,
        curr: *mut KnaMapTreeNodeBase<i32, i32, MAX_KEYS>,
        path: *mut KnaMapPathEntry<i32, i32, MAX_KEYS, N>,
        depth: usize,
        mut path_unshared: bool,
        fn_: *mut KnaMapTestRunRandomizedDifferentialAgainstStdMapClosure_5<Self>,
    ) {
        if (*curr).is_leaf {
            let mut leaf = curr as *mut KnaMapLeafNode_2<i32, i32, MAX_KEYS>;
            let mut unshared = path_unshared && (*leaf).base.ref_count == 1;
            let mut i: usize = 0;
            let n = (*leaf).base.num_keys as usize;
            while i < n {
                'next: {
                    if !unshared {
                        let mut temp_val = *KnaMapLeafNode_2::<i32, i32, MAX_KEYS>::value(leaf, i);
                        KnaMapTestRunRandomizedDifferentialAgainstStdMapClosure_5::<KnaMap_2<i32, i32, MAX_KEYS, N>>::call(fn_, *KnaMapLeafNode_2::<i32, i32, MAX_KEYS>::key(leaf, i), &raw mut temp_val);
                        if Self::value_equals(temp_val, *KnaMapLeafNode_2::<i32, i32, MAX_KEYS>::value(leaf, i)) {
                            break 'next;
                        }
                        leaf = Self::unshare_path_to_leaf(this, path, depth, leaf);
                        unshared = true;
                        *KnaMapLeafNode_2::<i32, i32, MAX_KEYS>::value(leaf, i) = temp_val;
                        break 'next;
                    }
                    KnaMapTestRunRandomizedDifferentialAgainstStdMapClosure_5::<KnaMap_2<i32, i32, MAX_KEYS, N>>::call(
                        fn_,
                        *KnaMapLeafNode_2::<i32, i32, MAX_KEYS>::key(leaf, i),
                        KnaMapLeafNode_2::<i32, i32, MAX_KEYS>::value(leaf, i),
                    );
                }
                i += 1;
            }
            return;
        }
        let mut internal = curr as *mut KnaMapInternalNode<i32, i32, MAX_KEYS, N>;
        let count = (*internal).base.num_keys as usize;
        let mut i: usize = 0;
        while i <= count {
            *path.add(depth) = KnaMapPathEntry::<i32, i32, MAX_KEYS, N> {
                parent: internal,
                child_idx: i as u16,
                _of: std::marker::PhantomData,
            };
            Self::mutate_values_rec(
                this,
                *(&raw mut (*internal).children as *mut *mut KnaMapTreeNodeBase<i32, i32, MAX_KEYS>).add(i),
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
            (*other).root = std::ptr::null_mut::<KnaMapTreeNodeBase<Key, Value>>();
            (*other).size = 0;
        }
        this
    }

    #[inline]
    pub unsafe fn empty(this: *const Self) -> bool { (*this).size == 0 }

    #[inline]
    pub unsafe fn emplace_k<T: Copy, Args0: Copy>(
        this: *mut Self,
        k: *const Key,
        args: *mut T,
    ) -> pair<KnaMapIterator<Key, Value>, bool>
    where
        Self: InsertImpl<Key, *mut T, Value, Args0>,
    {
        let pair { first: ptr, second: inserted } =
            <Self as InsertImpl<Key, *mut T, Value, Args0>>::insert_impl(this, k, args);
        pair::with_u1(<KnaMapIterator<Key, Value>>::new(ptr), inserted)
    }

    #[inline]
    pub unsafe fn emplace(this: *mut Self, entry: *const pair<Key, Value>) -> pair<KnaMapIterator<Key, Value>, bool>
    where
        Self: InsertImpl<Key, *const Value, Value, *const Value>,
    {
        let pair { first: ptr, second: inserted } =
            <Self as InsertImpl<Key, *const Value, Value, *const Value>>::insert_impl(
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
        rt::local!(path, [KnaMapPathEntry<Key, Value, 8, 9>; MAX_DEPTH]);
        <Self as MutateValuesRec<Key, Value, T>>::mutate_values_rec(
            this,
            (*this).root,
            path as *mut KnaMapPathEntry<Key, Value, 8, 9>,
            0,
            /* path_unshared= */ true,
            fn_,
        );
    }

    #[inline]
    pub unsafe fn erase_if<Pred: Copy>(this: *mut Self, pred: *mut Pred) -> usize
    where
        SmallVector<*mut KnaMapTreeNodeBase<Key, Value>, 64>: rt::Destroy,
        SmallVector<*mut KnaMapLeafNode<Key, Value>, 64>: rt::Destroy,
        KnaMapEraseIfClosure<Key, Value, 8, Pred>: Call_6<Key, Value, KnaMapEraseIfClosure_2<Key, Value, 8, Pred, Self>>
            + Call_6<Key, Value, KnaMapEraseIfClosure_3<Key, Value, 8, Pred, KnaMapLeafNode<Key, Value>, Self>>,
        Self: Release<Key, Value, 8> + AppendOrCoalesceLeaf<Key, Value>,
    {
        if (*this).root.is_null() {
            return 0;
        }
        let process_leaf = KnaMapEraseIfClosure::<Key, Value, 8, Pred> { pred, _of: std::marker::PhantomData };
        if (*(*this).root).is_leaf {
            let mut leaf = (*this).root as *mut KnaMapLeafNode<Key, Value>;
            let old_count = (*leaf).base.num_keys as usize;
            let write_idx = <KnaMapEraseIfClosure<Key, Value, 8, Pred> as Call_6<
                Key,
                Value,
                KnaMapEraseIfClosure_2<Key, Value, 8, Pred, Self>,
            >>::call(
                &raw const process_leaf,
                &raw mut leaf,
                (*leaf).base.ref_count == 1,
                &mut KnaMapEraseIfClosure_2::<Key, Value, 8, Pred, KnaMap<Key, Value, 8, 9>> {
                    this_: this,
                    _of: std::marker::PhantomData,
                },
            );
            let erased = old_count.wrapping_sub(write_idx);
            if erased == 0 {
                return 0;
            }
            if write_idx == 0 {
                Self::release(this, (*this).root);
                (*this).root = std::ptr::null_mut::<KnaMapTreeNodeBase<Key, Value>>();
                (*this).size = 0;
                return erased;
            }
            (*leaf).base.num_keys = write_idx as u16;
            (*this).size = (*this).size.wrapping_sub(erased as u32);
            return erased;
        }
        rt::object!(
            SmallVector<*mut KnaMapLeafNode<Key, Value>, 64>,
            old_leaves = <SmallVector<*mut KnaMapLeafNode<Key, Value>, 64>>::construct_7()
        );
        Self::collect_leaves((*this).root, old_leaves);
        rt::object!(
            SmallVector<*mut KnaMapLeafNode<Key, Value>, 64>,
            out_leaves = <SmallVector<*mut KnaMapLeafNode<Key, Value>, 64>>::construct_7()
        );
        let mut tree_detached = false;
        let mut leaf_idx: usize = 0;
        // Transfers ownership of all leaves from the internal tree to `old_leaves`
        // on the first mutation/erasure: increments each leaf's ref_count before
        // releasing `root` (which drops the internal nodes' references), so leaves
        // exclusively owned by `*this` end up with `ref_count == 1`.
        let mut ensure_detached =
            KnaMapEraseIfClosure_4::<Key, Value, 8, Pred, KnaMapLeafNode<Key, Value>, KnaMap<Key, Value, 8, 9>> {
                tree_detached: &raw mut tree_detached,
                old_leaves,
                this_: this,
                out_leaves,
                leaf_idx: &raw mut leaf_idx,
                _of: std::marker::PhantomData,
            };
        let old_total_size = (*this).size as usize;
        let mut new_total_size: usize = 0;
        while leaf_idx < <SmallVector<*mut KnaMapLeafNode<Key, Value>, 64>>::size(old_leaves) {
            'next: {
                let mut leaf = *<SmallVector<*mut KnaMapLeafNode<Key, Value>, 64>>::index(old_leaves, leaf_idx);
                let old_count = (*leaf).base.num_keys as usize;
                let write_idx = <KnaMapEraseIfClosure<Key, Value, 8, Pred> as Call_6<
                    Key,
                    Value,
                    KnaMapEraseIfClosure_3<Key, Value, 8, Pred, KnaMapLeafNode<Key, Value>, Self>,
                >>::call(
                    &raw const process_leaf,
                    &raw mut leaf,
                    tree_detached && (*leaf).base.ref_count == 1,
                    &mut KnaMapEraseIfClosure_3::<
                        Key,
                        Value,
                        8,
                        Pred,
                        KnaMapLeafNode<Key, Value>,
                        KnaMap<Key, Value, 8, 9>,
                    > {
                        ensure_detached: &raw mut ensure_detached,
                        this_: this,
                        _of: std::marker::PhantomData,
                    },
                );
                if write_idx == 0 {
                    KnaMapEraseIfClosure_4::<Key, Value, 8, Pred, KnaMapLeafNode<Key, Value>, KnaMap<Key, Value, 8, 9>>::call(&raw const ensure_detached);
                    Self::release(this, leaf as *mut KnaMapTreeNodeBase<Key, Value>);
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
    pub unsafe fn can_skip_shared_range<Iter: Copy, T: Copy, const NEVER_KEEP_LHS_ONLY: bool>(
        first: Iter,
        last: Iter,
        merge: T,
    ) -> bool {
        NEVER_KEEP_LHS_ONLY
    }

    #[inline]
    pub unsafe fn release(this: *mut Self, node: *mut KnaMapTreeNodeBase<Key, Value>) {
        if node.is_null() {
            return;
        }
        (*node).ref_count = (*node).ref_count.wrapping_sub(1);
        if (*node).ref_count > 0 {
            return;
        }
        if (*node).is_leaf {
            let leaf = node as *mut KnaMapLeafNode<Key, Value>;
            *(*leaf).next_free() = (*(*this).pool).free_leaves;
            (*(*this).pool).free_leaves = leaf;
        } else {
            let internal = node as *mut KnaMapInternalNode<Key, Value, 8, 9>;
            let mut i: usize = 0;
            let n = (*internal).base.num_keys as usize;
            while i <= n {
                Self::release(
                    this,
                    *(&raw mut (*internal).children as *mut *mut KnaMapTreeNodeBase<Key, Value>).add(i),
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
        old_leaf: *mut KnaMapLeafNode<Key, Value>,
    ) -> *mut KnaMapLeafNode<Key, Value> {
        let new_leaf = Self::alloc_leaf(this);
        let count = (*old_leaf).base.num_keys as usize;
        (*new_leaf).base.num_keys = count as u16;
        let src = <KnaMapLeafNode<Key, Value>>::entries(old_leaf) as *const pair<Key, Value>;
        let dst = <KnaMapLeafNode<Key, Value>>::entries(new_leaf);
        for i in 0..count {
            rt::new_at(dst.add(i), *src.add(i));
        }
        (*old_leaf).base.ref_count = (*old_leaf).base.ref_count.wrapping_sub(1);
        new_leaf
    }

    #[inline]
    pub unsafe fn insert_into_non_full_leaf<T: Copy, Args0: Copy>(
        leaf: *mut KnaMapLeafNode<Key, Value>,
        pos: usize,
        k: *const Key,
        args: T,
    ) -> *mut pair<Key, Value>
    where
        pair<Key, Value>: New_3<*const Key, T>,
        T: ForwardAsTuple<Args0>,
    {
        let entries = <KnaMapLeafNode<Key, Value>>::entries(leaf);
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
            pair::<Key, Value>::with_pc_2::<*const Key, T>(
                PIECEWISE_CONSTRUCT,
                forward_as_tuple_10::<*const Key>(k),
                <T as ForwardAsTuple<Args0>>::forward_as_tuple(args),
            ),
        );
        (*leaf).base.num_keys = (count + 1) as u16;
        res
    }

    #[inline]
    pub unsafe fn append_or_coalesce_leaf(
        this: *mut Self,
        out_leaves: *mut SmallVector<*mut KnaMapLeafNode<Key, Value>, 64>,
        mut leaf: *mut KnaMapLeafNode<Key, Value>,
    ) {
        if <SmallVector<*mut KnaMapLeafNode<Key, Value>, 64>>::empty(out_leaves) {
            <SmallVector<*mut KnaMapLeafNode<Key, Value>, 64>>::push_back(out_leaves, leaf);
            return;
        }
        let mut prev = *<SmallVector<*mut KnaMapLeafNode<Key, Value>, 64>>::back(out_leaves);
        if (*prev).base.num_keys as usize >= MIN_KEYS && (*leaf).base.num_keys as usize >= MIN_KEYS {
            <SmallVector<*mut KnaMapLeafNode<Key, Value>, 64>>::push_back(out_leaves, leaf);
            return;
        }
        if (*prev).base.ref_count > 1 {
            prev = Self::unshare_leaf(this, prev);
            *<SmallVector<*mut KnaMapLeafNode<Key, Value>, 64>>::back(out_leaves) = prev;
        }
        let prev_count = (*prev).base.num_keys as usize;
        let leaf_count = (*leaf).base.num_keys as usize;
        let total = prev_count + leaf_count;
        let prev_entries = <KnaMapLeafNode<Key, Value>>::entries(prev);
        if total <= 8 {
            if (*leaf).base.ref_count == 1 {
                let leaf_entries = <KnaMapLeafNode<Key, Value>>::entries(leaf);
                for i in 0..leaf_count {
                    rt::new_at(prev_entries.add(prev_count + i), *leaf_entries.add(i));
                }
            } else {
                let leaf_entries = <KnaMapLeafNode<Key, Value>>::entries(leaf) as *const pair<Key, Value>;
                for i in 0..leaf_count {
                    rt::new_at(prev_entries.add(prev_count + i), *leaf_entries.add(i));
                }
            }
            (*prev).base.num_keys = total as u16;
            Self::release(this, leaf as *mut KnaMapTreeNodeBase<Key, Value>);
            return;
        }
        if (*leaf).base.ref_count > 1 {
            leaf = Self::unshare_leaf(this, leaf);
        }
        let leaf_entries = <KnaMapLeafNode<Key, Value>>::entries(leaf);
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
        <SmallVector<*mut KnaMapLeafNode<Key, Value>, 64>>::push_back(out_leaves, leaf);
    }
}

impl KnaMapValueNodePtrValueNodePtrPair {
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { (*this).size as usize }

    #[inline]
    pub unsafe fn destructively_merge_with_value_node_ptr_pair(
        this: *mut Self,
        rhs: *const Self,
        merge: *mut DefaultMergeFunc,
        keep_lhs_only: *mut NeverKeepLhsOnly,
    ) {
        if (*this).root.is_null() {
            return;
        }
        if (*rhs).root.is_null() {
            Self::clear(this);
            return;
        }
        if Self::is_shared_with(this, rhs)
            && Self::can_skip_shared_range::<KnaMapConstIteratorValueNodePtrValueNodePtrPair, DefaultMergeFunc, true>(
                Self::begin(this),
                Self::end(this),
                *merge,
            )
        {
            return;
        }
        let mut rhs_it = Self::begin(rhs);
        let mut rhs_end = Self::end(rhs);
        let mut eval_entry = KnaMapDestructivelyMergeWithClosureValueNodePtrDefaultMergeFuncValueNodePtrPair {
            merge,
            _of: std::marker::PhantomData,
        };
        let process_leaf = KnaMapDestructivelyMergeWithClosureValueNodePtrDefaultMergeFuncValueNodePtrPair_2 {
            rhs_it: &raw mut rhs_it,
            rhs_end: &raw mut rhs_end,
            eval_entry: &raw mut eval_entry,
            keep_lhs_only,
            _of: std::marker::PhantomData,
        };
        if (*(*this).root).is_leaf {
            let mut leaf = (*this).root as *mut KnaMapLeafNodeValueNodeValueNodePtrPair;
            let old_count = (*leaf).base.num_keys as usize;
            let write_idx = KnaMapDestructivelyMergeWithClosureValueNodePtrDefaultMergeFuncValueNodePtrPair_2::call_3::<
                KnaMapDestructivelyMergeWithClosureValueNodePtrDefaultMergeFuncValueNodePtrPair_3,
            >(
                &raw const process_leaf,
                &raw mut leaf,
                (*leaf).base.ref_count == 1,
                &mut KnaMapDestructivelyMergeWithClosureValueNodePtrDefaultMergeFuncValueNodePtrPair_3 {
                    this_: this,
                    _of: std::marker::PhantomData,
                },
            );
            if write_idx == old_count {
                return;
            }
            if write_idx == 0 {
                Self::release(this, (*this).root);
                (*this).root = std::ptr::null_mut::<KnaMapTreeNodeBaseValueNodeValueNodePtrPair>();
                (*this).size = 0;
                return;
            }
            (*leaf).base.num_keys = write_idx as u16;
            (*this).size = write_idx as u32;
            return;
        }
        rt::object!(
            SmallVector<*mut KnaMapLeafNodeValueNodeValueNodePtrPair, 64>,
            old_leaves = <SmallVector<*mut KnaMapLeafNodeValueNodeValueNodePtrPair, 64>>::construct_7()
        );
        Self::collect_leaves((*this).root, old_leaves);
        rt::object!(
            SmallVector<*mut KnaMapLeafNodeValueNodeValueNodePtrPair, 64>,
            out_leaves = <SmallVector<*mut KnaMapLeafNodeValueNodeValueNodePtrPair, 64>>::construct_7()
        );
        let mut tree_detached = false;
        let mut leaf_idx: usize = 0;
        let mut ensure_detached = KnaMapDestructivelyMergeWithClosureValueNodePtrDefaultMergeFuncValueNodePtrPair_4 {
            tree_detached: &raw mut tree_detached,
            old_leaves,
            this_: this,
            out_leaves,
            leaf_idx: &raw mut leaf_idx,
            _of: std::marker::PhantomData,
        };
        let mut new_total_size: usize = 0;
        while leaf_idx < <SmallVector<*mut KnaMapLeafNodeValueNodeValueNodePtrPair, 64>>::size(old_leaves) {
            'next: {
                let mut leaf =
                    *<SmallVector<*mut KnaMapLeafNodeValueNodeValueNodePtrPair, 64>>::index(old_leaves, leaf_idx);
                let old_count = (*leaf).base.num_keys as usize;
                let first_k = KnaMapLeafNodeValueNodeValueNodePtrPair::key(leaf, 0);
                while KnaMapConstIteratorValueNodePtrValueNodePtrPair::ne(&raw const rhs_it, &raw const rhs_end)
                    && lt_strong_ordering_2(
                        cmp::<*mut ValueNode, *mut ValueNode>(
                            (*KnaMapConstIteratorValueNodePtrValueNodePtrPair::arrow(&raw const rhs_it)).first,
                            *first_k,
                        ),
                        CmpUnspecifiedParam { _empty: 0 },
                    )
                {
                    KnaMapConstIteratorValueNodePtrValueNodePtrPair::inc(&raw mut rhs_it);
                }
                if KnaMapConstIteratorValueNodePtrValueNodePtrPair::ne(&raw const rhs_it, &raw const rhs_end)
                    && KnaMapConstIteratorValueNodePtrValueNodePtrPair::current_leaf(&raw const rhs_it)
                        == leaf as *const KnaMapLeafNodeValueNodeValueNodePtrPair
                    && Self::can_skip_shared_range::<*mut PairValueNodePtrPair, DefaultMergeFunc, true>(
                        KnaMapLeafNodeValueNodeValueNodePtrPair::entries(leaf),
                        KnaMapLeafNodeValueNodeValueNodePtrPair::entries(leaf).add(old_count),
                        *merge,
                    )
                {
                    KnaMapConstIteratorValueNodePtrValueNodePtrPair::skip_current_leaf(&raw mut rhs_it);
                    new_total_size = new_total_size.wrapping_add(old_count);
                    if tree_detached {
                        Self::append_or_coalesce_leaf_3(this, out_leaves, leaf);
                    }
                    break 'next;
                }
                let write_idx =
                    KnaMapDestructivelyMergeWithClosureValueNodePtrDefaultMergeFuncValueNodePtrPair_2::call_3::<
                        KnaMapDestructivelyMergeWithClosureValueNodePtrDefaultMergeFuncValueNodePtrPair_5,
                    >(
                        &raw const process_leaf,
                        &raw mut leaf,
                        tree_detached && (*leaf).base.ref_count == 1,
                        &mut KnaMapDestructivelyMergeWithClosureValueNodePtrDefaultMergeFuncValueNodePtrPair_5 {
                            ensure_detached: &raw mut ensure_detached,
                            this_: this,
                            _of: std::marker::PhantomData,
                        },
                    );
                if write_idx == 0 {
                    KnaMapDestructivelyMergeWithClosureValueNodePtrDefaultMergeFuncValueNodePtrPair_4::call(
                        &raw const ensure_detached,
                    );
                    Self::release(this, leaf as *mut KnaMapTreeNodeBaseValueNodeValueNodePtrPair);
                    break 'next;
                }
                if write_idx < old_count {
                    (*leaf).base.num_keys = write_idx as u16;
                }
                new_total_size = new_total_size.wrapping_add(write_idx);
                if tree_detached {
                    Self::append_or_coalesce_leaf_3(this, out_leaves, leaf);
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
    pub unsafe fn find_child_index_value_node_ptr_pair(
        node: *const KnaMapInternalNodeValueNodePtrValueNodePtrPair,
        k: *const pair<*mut ValueNode, *mut ValueNode>,
    ) -> usize {
        let mut i: usize = 0;
        let count = (*node).base.num_keys as usize;
        let keys = KnaMapInternalNodeValueNodePtrValueNodePtrPair::keys_const(node);
        while i < count
            && !lt_strong_ordering_2(
                cmp::<*mut ValueNode, *mut ValueNode>(*k, *keys.add(i)),
                CmpUnspecifiedParam { _empty: 0 },
            )
        {
            i += 1;
        }
        i
    }

    #[inline]
    pub unsafe fn lower_bound_value_node_ptr_pair(
        leaf: *const KnaMapLeafNodeValueNodeValueNodePtrPair,
        k: *const pair<*mut ValueNode, *mut ValueNode>,
    ) -> usize {
        let mut i: usize = 0;
        let count = (*leaf).base.num_keys as usize;
        let entries = KnaMapLeafNodeValueNodeValueNodePtrPair::entries_const(leaf);
        while i < count
            && lt_strong_ordering_2(
                cmp::<*mut ValueNode, *mut ValueNode>((*entries.add(i)).first, *k),
                CmpUnspecifiedParam { _empty: 0 },
            )
        {
            i += 1;
        }
        i
    }

    #[inline]
    pub unsafe fn find_const_iterator_value_node_ptr_pair(
        this: *const Self,
        k: *const pair<*mut ValueNode, *mut ValueNode>,
    ) -> KnaMapConstIteratorValueNodePtrValueNodePtrPair {
        if (*this).root.is_null() {
            return {
                rt::local!(v = KnaMapConstIteratorValueNodePtrValueNodePtrPair::construct());
                *v
            };
        }
        let mut curr = (*this).root as *const KnaMapTreeNodeBaseValueNodeValueNodePtrPair;
        while !(*curr).is_leaf {
            let internal = curr as *const KnaMapInternalNodeValueNodePtrValueNodePtrPair;
            curr = *(&raw const (*internal).children as *const *mut KnaMapTreeNodeBaseValueNodeValueNodePtrPair)
                .add(Self::find_child_index_value_node_ptr_pair(internal, k));
        }
        let leaf = curr as *const KnaMapLeafNodeValueNodeValueNodePtrPair;
        let pos = Self::lower_bound_value_node_ptr_pair(leaf, k);
        if pos < (*leaf).base.num_keys as usize
            && eq_value_node(*KnaMapLeafNodeValueNodeValueNodePtrPair::key(leaf, pos), *k)
        {
            return {
                rt::local!(v = KnaMapConstIteratorValueNodePtrValueNodePtrPair::construct_with_leaf(leaf, pos as u16));
                *v
            };
        }
        {
            rt::local!(v = KnaMapConstIteratorValueNodePtrValueNodePtrPair::construct());
            *v
        }
    }

    #[inline]
    pub unsafe fn find_mutable_entry(
        this: *mut Self,
        k: *const pair<*mut ValueNode, *mut ValueNode>,
    ) -> *mut PairValueNodePtrPair {
        if (*this).root.is_null() {
            return std::ptr::null_mut::<PairValueNodePtrPair>();
        }
        rt::local!(path, [KnaMapPathEntryValueNodePtrValueNodePtrPair; MAX_DEPTH]);
        let mut depth: usize = 0;
        let mut curr = (*this).root;
        while !(*curr).is_leaf {
            let internal = curr as *mut KnaMapInternalNodeValueNodePtrValueNodePtrPair;
            let idx = Self::find_child_index_value_node_ptr_pair(internal, k);
            *(path as *mut KnaMapPathEntryValueNodePtrValueNodePtrPair).add(depth) =
                KnaMapPathEntryValueNodePtrValueNodePtrPair {
                    parent: internal,
                    child_idx: idx as u16,
                    _of: std::marker::PhantomData,
                };
            depth = depth.wrapping_add(1);
            curr = *(&raw mut (*internal).children as *mut *mut KnaMapTreeNodeBaseValueNodeValueNodePtrPair).add(idx);
        }
        let mut leaf = curr as *mut KnaMapLeafNodeValueNodeValueNodePtrPair;
        let pos = Self::lower_bound_value_node_ptr_pair(leaf, k);
        if pos == (*leaf).base.num_keys as usize
            || !eq_value_node(*KnaMapLeafNodeValueNodeValueNodePtrPair::key(leaf, pos), *k)
        {
            return std::ptr::null_mut::<PairValueNodePtrPair>();
        }
        leaf = Self::unshare_path_to_leaf(this, path as *mut KnaMapPathEntryValueNodePtrValueNodePtrPair, depth, leaf);
        KnaMapLeafNodeValueNodeValueNodePtrPair::entries(leaf).add(pos)
    }

    #[inline]
    pub unsafe fn insert_into_non_full_leaf_load_fixed_array_element(
        leaf: *mut KnaMapLeafNodeValueNodeValueNodePtrPair,
        pos: usize,
        k: *const pair<*mut ValueNode, *mut ValueNode>,
        args: *mut *mut LoadFixedArrayElement,
    ) -> *mut PairValueNodePtrPair {
        let entries = KnaMapLeafNodeValueNodeValueNodePtrPair::entries(leaf);
        let count = (*leaf).base.num_keys as usize;
        if pos < count {
            rt::new_at(entries.add(count), *entries.add(count - 1));
            let mut i = count - 1;
            while i > pos {
                PairValueNodePtrPair::assign_move_pair_move_2(entries.add(i), entries.add(i - 1));
                i -= 1;
            }
        }
        let res = rt::new_at(
            entries.add(pos),
            PairValueNodePtrPair::with_pc_value_node(
                PIECEWISE_CONSTRUCT,
                forward_as_tuple_10::<*const pair<*mut ValueNode, *mut ValueNode>>(k),
                forward_as_tuple_10::<*mut *mut LoadFixedArrayElement>(args),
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
        Self: InsertImpl_3<Key, *mut ValueNode>,
    {
        &raw mut (*<Self as InsertImpl_3<Key, *mut ValueNode>>::insert_impl(this, k).first).second
    }

    #[inline]
    pub unsafe fn remap_keys<T: Copy, RemapKeyFn: Copy>(this: *mut Self, remap_key: *mut T)
    where
        Self: RemapKeys<T, Key, RemapKeyFn, KnaMapRemapKeysClosure<Key, RemapKeyFn>>,
    {
        <Self as RemapKeys<T, Key, RemapKeyFn, KnaMapRemapKeysClosure<Key, RemapKeyFn>>>::remap_keys(
            this,
            remap_key,
            &mut KnaMapRemapKeysClosure::<Key, RemapKeyFn> { _empty: 0, _of: std::marker::PhantomData },
        );
    }

    #[inline]
    pub unsafe fn value_equals(a: *mut ValueNode, b: *mut ValueNode) -> bool { a == b }

    #[inline]
    pub unsafe fn insert_into_non_full_leaf_value_node_ptr_leaf_node(
        leaf: *mut KnaMapLeafNode<Key, *mut ValueNode>,
        pos: usize,
        k: *const Key,
        args: *const *mut ValueNode,
    ) -> *mut pair<Key, *mut ValueNode>
    where
        Key: AssignMove<*mut Key, (), ()>,
    {
        let entries = <KnaMapLeafNode<Key, *mut ValueNode>>::entries(leaf);
        let count = (*leaf).base.num_keys as usize;
        if pos < count {
            rt::new_at(entries.add(count), *entries.add(count - 1));
            let mut i = count - 1;
            while i > pos {
                pair::<Key, *mut ValueNode>::assign_move_pair_move_2(entries.add(i), entries.add(i - 1));
                i -= 1;
            }
        }
        let res = rt::new_at(
            entries.add(pos),
            pair::<Key, *mut ValueNode>::with_pc_2::<*const Key, *const *mut ValueNode>(
                PIECEWISE_CONSTRUCT,
                forward_as_tuple_10::<*const Key>(k),
                forward_as_tuple_10::<*const *mut ValueNode>(args),
            ),
        );
        (*leaf).base.num_keys = (count + 1) as u16;
        res
    }

    #[inline]
    pub unsafe fn mutate_values_rec_remap_property_and_context_nodes_closure(
        this: *mut Self,
        curr: *mut KnaMapTreeNodeBase<Key, *mut ValueNode>,
        path: *mut KnaMapPathEntry<Key, *mut ValueNode, 8, 9>,
        depth: usize,
        mut path_unshared: bool,
        fn_: *mut KnownNodeAspectsRemapPropertyAndContextNodesClosureRemapLoopHeaderPhisClosure,
    ) {
        if (*curr).is_leaf {
            let mut leaf = curr as *mut KnaMapLeafNode<Key, *mut ValueNode>;
            let mut unshared = path_unshared && (*leaf).base.ref_count == 1;
            let mut i: usize = 0;
            let n = (*leaf).base.num_keys as usize;
            while i < n {
                'next: {
                    if !unshared {
                        let mut temp_val = *<KnaMapLeafNode<Key, *mut ValueNode>>::value(leaf, i);
                        KnownNodeAspectsRemapPropertyAndContextNodesClosureRemapLoopHeaderPhisClosure::call::<Key>(
                            fn_,
                            <KnaMapLeafNode<Key, *mut ValueNode>>::key(leaf, i),
                            &raw mut temp_val,
                        );
                        if Self::value_equals(temp_val, *<KnaMapLeafNode<Key, *mut ValueNode>>::value(leaf, i)) {
                            break 'next;
                        }
                        leaf = Self::unshare_path_to_leaf(this, path, depth, leaf);
                        unshared = true;
                        *<KnaMapLeafNode<Key, *mut ValueNode>>::value(leaf, i) = temp_val;
                        break 'next;
                    }
                    KnownNodeAspectsRemapPropertyAndContextNodesClosureRemapLoopHeaderPhisClosure::call::<Key>(
                        fn_,
                        <KnaMapLeafNode<Key, *mut ValueNode>>::key(leaf, i),
                        <KnaMapLeafNode<Key, *mut ValueNode>>::value(leaf, i),
                    );
                }
                i += 1;
            }
            return;
        }
        let mut internal = curr as *mut KnaMapInternalNode<Key, *mut ValueNode, 8, 9>;
        let count = (*internal).base.num_keys as usize;
        let mut i: usize = 0;
        while i <= count {
            *path.add(depth) = KnaMapPathEntry::<Key, *mut ValueNode, 8, 9> {
                parent: internal,
                child_idx: i as u16,
                _of: std::marker::PhantomData,
            };
            Self::mutate_values_rec_remap_property_and_context_nodes_closure(
                this,
                *(&raw mut (*internal).children as *mut *mut KnaMapTreeNodeBase<Key, *mut ValueNode>).add(i),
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
    pub unsafe fn append_or_coalesce_leaf_3(
        this: *mut Self,
        out_leaves: *mut SmallVector<*mut KnaMapLeafNode<Key, *mut ValueNode>, 64>,
        mut leaf: *mut KnaMapLeafNode<Key, *mut ValueNode>,
    ) where
        Key: AssignMove<*mut Key, (), ()>,
    {
        if <SmallVector<*mut KnaMapLeafNode<Key, *mut ValueNode>, 64>>::empty(out_leaves) {
            <SmallVector<*mut KnaMapLeafNode<Key, *mut ValueNode>, 64>>::push_back(out_leaves, leaf);
            return;
        }
        let mut prev = *<SmallVector<*mut KnaMapLeafNode<Key, *mut ValueNode>, 64>>::back(out_leaves);
        if (*prev).base.num_keys as usize >= MIN_KEYS && (*leaf).base.num_keys as usize >= MIN_KEYS {
            <SmallVector<*mut KnaMapLeafNode<Key, *mut ValueNode>, 64>>::push_back(out_leaves, leaf);
            return;
        }
        if (*prev).base.ref_count > 1 {
            prev = Self::unshare_leaf(this, prev);
            *<SmallVector<*mut KnaMapLeafNode<Key, *mut ValueNode>, 64>>::back(out_leaves) = prev;
        }
        let prev_count = (*prev).base.num_keys as usize;
        let leaf_count = (*leaf).base.num_keys as usize;
        let total = prev_count + leaf_count;
        let prev_entries = <KnaMapLeafNode<Key, *mut ValueNode>>::entries(prev);
        if total <= 8 {
            if (*leaf).base.ref_count == 1 {
                let leaf_entries = <KnaMapLeafNode<Key, *mut ValueNode>>::entries(leaf);
                for i in 0..leaf_count {
                    rt::new_at(prev_entries.add(prev_count + i), *leaf_entries.add(i));
                }
            } else {
                let leaf_entries =
                    <KnaMapLeafNode<Key, *mut ValueNode>>::entries(leaf) as *const pair<Key, *mut ValueNode>;
                for i in 0..leaf_count {
                    rt::new_at(prev_entries.add(prev_count + i), *leaf_entries.add(i));
                }
            }
            (*prev).base.num_keys = total as u16;
            Self::release(this, leaf as *mut KnaMapTreeNodeBase<Key, *mut ValueNode>);
            return;
        }
        if (*leaf).base.ref_count > 1 {
            leaf = Self::unshare_leaf(this, leaf);
        }
        let leaf_entries = <KnaMapLeafNode<Key, *mut ValueNode>>::entries(leaf);
        let target_prev = total / 2;
        if prev_count < target_prev {
            let move_count = target_prev.wrapping_sub(prev_count);
            for i in 0..move_count {
                rt::new_at(prev_entries.add(prev_count.wrapping_add(i)), *leaf_entries.add(i));
            }
            for i in 0..leaf_count.wrapping_sub(move_count) {
                pair::<Key, *mut ValueNode>::assign_move_pair_move_2(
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
                    pair::<Key, *mut ValueNode>::assign_move_pair_move_2(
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
                    pair::<Key, *mut ValueNode>::assign_move_pair_move_2(
                        leaf_entries.add(i),
                        prev_entries.add(target_prev + i),
                    );
                }
            }
            (*prev).base.num_keys = target_prev as u16;
            (*leaf).base.num_keys = leaf_count.wrapping_add(move_count) as u16;
        }
        <SmallVector<*mut KnaMapLeafNode<Key, *mut ValueNode>, 64>>::push_back(out_leaves, leaf);
    }
}

impl KnaMapValueNodePtrValueNodePtrTuple {
    #[inline]
    pub unsafe fn insert(
        this: *mut Self,
        entry: *const PairValueNodePtrTuple,
    ) -> pair<KnaMapIteratorValueNodePtrTuple, bool> {
        let pair { first: ptr, second: inserted } =
            Self::insert_impl_value_node_ptr_tuple(this, &raw const (*entry).first, &raw const (*entry).second);
        pair::with_u1(KnaMapIteratorValueNodePtrTuple::new(ptr), inserted)
    }

    #[inline]
    pub unsafe fn erase(this: *mut Self, k: *const tuple_2<*mut ValueNode, i32>) -> usize {
        if (*this).root.is_null() {
            return 0;
        }
        rt::local!(path, [KnaMapPathEntryValueNodePtrValueNodePtrTuple; MAX_DEPTH]);
        let mut depth: usize = 0;
        let mut curr = (*this).root;
        while !(*curr).is_leaf {
            let internal = curr as *mut KnaMapInternalNodeValueNodePtrValueNodePtrTuple;
            let idx = Self::find_child_index_value_node_ptr_tuple(internal, k);
            *(path as *mut KnaMapPathEntryValueNodePtrValueNodePtrTuple).add(depth) =
                KnaMapPathEntryValueNodePtrValueNodePtrTuple {
                    parent: internal,
                    child_idx: idx as u16,
                    _of: std::marker::PhantomData,
                };
            depth = depth.wrapping_add(1);
            curr = *(&raw mut (*internal).children as *mut *mut KnaMapTreeNodeBaseValueNodeValueNodePtrTuple).add(idx);
        }
        let mut leaf = curr as *mut KnaMapLeafNodeValueNodeValueNodePtrTuple;
        let pos = Self::lower_bound_value_node_ptr_tuple(leaf, k);
        if pos == (*leaf).base.num_keys as usize || !eq_i32(KnaMapLeafNodeValueNodeValueNodePtrTuple::key(leaf, pos), k)
        {
            return 0;
        }
        if depth == 0 || (*leaf).base.num_keys as usize > MIN_KEYS {
            if depth == 0 && (*leaf).base.num_keys == 1 {
                Self::release(this, (*this).root);
                (*this).root = std::ptr::null_mut::<KnaMapTreeNodeBaseValueNodeValueNodePtrTuple>();
                (*this).size = 0;
                return 1;
            }
            leaf = Self::unshare_path_to_leaf(
                this,
                path as *mut KnaMapPathEntryValueNodePtrValueNodePtrTuple,
                depth,
                leaf,
            );
            let entries = KnaMapLeafNodeValueNodeValueNodePtrTuple::entries(leaf);
            let count = (*leaf).base.num_keys as usize;
            let mut i = pos;
            while i.wrapping_add(1) < count {
                PairValueNodePtrTuple::assign_move_pair_move_2(entries.add(i), entries.add(i.wrapping_add(1)));
                i = i.wrapping_add(1);
            }
            (*leaf).base.num_keys = count.wrapping_sub(1) as u16;
            (*this).size = (*this).size.wrapping_sub(1);
            return 1;
        }
        Self::erase_if::<KnaMapEraseClosureValueNode>(
            this,
            &mut KnaMapEraseClosureValueNode { k, _of: std::marker::PhantomData },
        )
    }

    #[inline]
    pub unsafe fn destructively_merge_with_value_node_ptr_tuple(
        this: *mut Self,
        rhs: *const Self,
        merge: *mut DefaultMergeFunc,
        keep_lhs_only: *mut NeverKeepLhsOnly,
    ) {
        if (*this).root.is_null() {
            return;
        }
        if (*rhs).root.is_null() {
            Self::clear(this);
            return;
        }
        if Self::is_shared_with(this, rhs)
            && Self::can_skip_shared_range::<KnaMapConstIteratorValueNodePtrValueNodePtrTuple, DefaultMergeFunc, true>(
                Self::begin(this),
                Self::end(this),
                *merge,
            )
        {
            return;
        }
        let mut rhs_it = Self::begin(rhs);
        let mut rhs_end = Self::end(rhs);
        let mut eval_entry = KnaMapDestructivelyMergeWithClosureValueNodePtrDefaultMergeFuncValueNodePtrTuple {
            merge,
            _of: std::marker::PhantomData,
        };
        let process_leaf = KnaMapDestructivelyMergeWithClosureValueNodePtrDefaultMergeFuncValueNodePtrTuple_2 {
            rhs_it: &raw mut rhs_it,
            rhs_end: &raw mut rhs_end,
            eval_entry: &raw mut eval_entry,
            keep_lhs_only,
            _of: std::marker::PhantomData,
        };
        if (*(*this).root).is_leaf {
            let mut leaf = (*this).root as *mut KnaMapLeafNodeValueNodeValueNodePtrTuple;
            let old_count = (*leaf).base.num_keys as usize;
            let write_idx = KnaMapDestructivelyMergeWithClosureValueNodePtrDefaultMergeFuncValueNodePtrTuple_2::call_3::<
                KnaMapDestructivelyMergeWithClosureValueNodePtrDefaultMergeFuncValueNodePtrTuple_3,
            >(
                &raw const process_leaf,
                &raw mut leaf,
                (*leaf).base.ref_count == 1,
                &mut KnaMapDestructivelyMergeWithClosureValueNodePtrDefaultMergeFuncValueNodePtrTuple_3 {
                    this_: this,
                    _of: std::marker::PhantomData,
                },
            );
            if write_idx == old_count {
                return;
            }
            if write_idx == 0 {
                Self::release(this, (*this).root);
                (*this).root = std::ptr::null_mut::<KnaMapTreeNodeBaseValueNodeValueNodePtrTuple>();
                (*this).size = 0;
                return;
            }
            (*leaf).base.num_keys = write_idx as u16;
            (*this).size = write_idx as u32;
            return;
        }
        rt::object!(
            SmallVector<*mut KnaMapLeafNodeValueNodeValueNodePtrTuple, 64>,
            old_leaves = <SmallVector<*mut KnaMapLeafNodeValueNodeValueNodePtrTuple, 64>>::construct_7()
        );
        Self::collect_leaves((*this).root, old_leaves);
        rt::object!(
            SmallVector<*mut KnaMapLeafNodeValueNodeValueNodePtrTuple, 64>,
            out_leaves = <SmallVector<*mut KnaMapLeafNodeValueNodeValueNodePtrTuple, 64>>::construct_7()
        );
        let mut tree_detached = false;
        let mut leaf_idx: usize = 0;
        let mut ensure_detached = KnaMapDestructivelyMergeWithClosureValueNodePtrDefaultMergeFuncValueNodePtrTuple_4 {
            tree_detached: &raw mut tree_detached,
            old_leaves,
            this_: this,
            out_leaves,
            leaf_idx: &raw mut leaf_idx,
            _of: std::marker::PhantomData,
        };
        let mut new_total_size: usize = 0;
        while leaf_idx < <SmallVector<*mut KnaMapLeafNodeValueNodeValueNodePtrTuple, 64>>::size(old_leaves) {
            'next: {
                let mut leaf =
                    *<SmallVector<*mut KnaMapLeafNodeValueNodeValueNodePtrTuple, 64>>::index(old_leaves, leaf_idx);
                let old_count = (*leaf).base.num_keys as usize;
                let first_k = KnaMapLeafNodeValueNodeValueNodePtrTuple::key(leaf, 0);
                while KnaMapConstIteratorValueNodePtrValueNodePtrTuple::ne(&raw const rhs_it, &raw const rhs_end)
                    && lt_strong_ordering_2(
                        cmp_value_node(
                            &raw const (*KnaMapConstIteratorValueNodePtrValueNodePtrTuple::arrow(&raw const rhs_it))
                                .first,
                            first_k,
                        ),
                        CmpUnspecifiedParam { _empty: 0 },
                    )
                {
                    KnaMapConstIteratorValueNodePtrValueNodePtrTuple::inc(&raw mut rhs_it);
                }
                if KnaMapConstIteratorValueNodePtrValueNodePtrTuple::ne(&raw const rhs_it, &raw const rhs_end)
                    && KnaMapConstIteratorValueNodePtrValueNodePtrTuple::current_leaf(&raw const rhs_it)
                        == leaf as *const KnaMapLeafNodeValueNodeValueNodePtrTuple
                    && Self::can_skip_shared_range::<*mut PairValueNodePtrTuple, DefaultMergeFunc, true>(
                        KnaMapLeafNodeValueNodeValueNodePtrTuple::entries(leaf),
                        KnaMapLeafNodeValueNodeValueNodePtrTuple::entries(leaf).add(old_count),
                        *merge,
                    )
                {
                    KnaMapConstIteratorValueNodePtrValueNodePtrTuple::skip_current_leaf(&raw mut rhs_it);
                    new_total_size = new_total_size.wrapping_add(old_count);
                    if tree_detached {
                        Self::append_or_coalesce_leaf_3(this, out_leaves, leaf);
                    }
                    break 'next;
                }
                let write_idx =
                    KnaMapDestructivelyMergeWithClosureValueNodePtrDefaultMergeFuncValueNodePtrTuple_2::call_3::<
                        KnaMapDestructivelyMergeWithClosureValueNodePtrDefaultMergeFuncValueNodePtrTuple_5,
                    >(
                        &raw const process_leaf,
                        &raw mut leaf,
                        tree_detached && (*leaf).base.ref_count == 1,
                        &mut KnaMapDestructivelyMergeWithClosureValueNodePtrDefaultMergeFuncValueNodePtrTuple_5 {
                            ensure_detached: &raw mut ensure_detached,
                            this_: this,
                            _of: std::marker::PhantomData,
                        },
                    );
                if write_idx == 0 {
                    KnaMapDestructivelyMergeWithClosureValueNodePtrDefaultMergeFuncValueNodePtrTuple_4::call(
                        &raw const ensure_detached,
                    );
                    Self::release(this, leaf as *mut KnaMapTreeNodeBaseValueNodeValueNodePtrTuple);
                    break 'next;
                }
                if write_idx < old_count {
                    (*leaf).base.num_keys = write_idx as u16;
                }
                new_total_size = new_total_size.wrapping_add(write_idx);
                if tree_detached {
                    Self::append_or_coalesce_leaf_3(this, out_leaves, leaf);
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
        while KnaMapConstIteratorValueNodePtrValueNodePtrTuple::ne(&raw const a, &Self::end(this)) {
            if KnaMapConstIteratorValueNodePtrValueNodePtrTuple::ne(&raw const b, &Self::end(bs))
                && KnaMapConstIteratorValueNodePtrValueNodePtrTuple::current_leaf(&raw const a)
                    == KnaMapConstIteratorValueNodePtrValueNodePtrTuple::current_leaf(&raw const b)
                && KnaMapConstIteratorValueNodePtrValueNodePtrTuple::current_index(&raw const a)
                    == KnaMapConstIteratorValueNodePtrValueNodePtrTuple::current_index(&raw const b)
            {
                KnaMapConstIteratorValueNodePtrValueNodePtrTuple::skip_current_leaf(&raw mut a);
                KnaMapConstIteratorValueNodePtrValueNodePtrTuple::skip_current_leaf(&raw mut b);
                continue;
            }
            if MaybeNullAspectIncludesClosure::call(
                &raw const is_empty,
                (*KnaMapConstIteratorValueNodePtrValueNodePtrTuple::arrow(&raw const a)).second,
            ) {
                KnaMapConstIteratorValueNodePtrValueNodePtrTuple::inc(&raw mut a);
                continue;
            }
            if KnaMapConstIteratorValueNodePtrValueNodePtrTuple::eq(&raw const b, &Self::end(bs)) {
                return false;
            }
            while lt_strong_ordering_2(
                cmp_value_node(
                    &raw const (*KnaMapConstIteratorValueNodePtrValueNodePtrTuple::arrow(&raw const b)).first,
                    &raw const (*KnaMapConstIteratorValueNodePtrValueNodePtrTuple::arrow(&raw const a)).first,
                ),
                CmpUnspecifiedParam { _empty: 0 },
            ) {
                KnaMapConstIteratorValueNodePtrValueNodePtrTuple::inc(&raw mut b);
                if KnaMapConstIteratorValueNodePtrValueNodePtrTuple::eq(&raw const b, &Self::end(bs)) {
                    return false;
                }
            }
            if !eq_i32(
                &raw const (*KnaMapConstIteratorValueNodePtrValueNodePtrTuple::arrow(&raw const a)).first,
                &raw const (*KnaMapConstIteratorValueNodePtrValueNodePtrTuple::arrow(&raw const b)).first,
            ) {
                return false;
            }
            if !rt::known(compare)(
                (*KnaMapConstIteratorValueNodePtrValueNodePtrTuple::arrow(&raw const a)).second,
                (*KnaMapConstIteratorValueNodePtrValueNodePtrTuple::arrow(&raw const b)).second,
            ) {
                return false;
            }
            KnaMapConstIteratorValueNodePtrValueNodePtrTuple::inc(&raw mut a);
            KnaMapConstIteratorValueNodePtrValueNodePtrTuple::inc(&raw mut b);
        }
        true
    }

    #[inline]
    pub unsafe fn find_child_index_value_node_ptr_tuple(
        node: *const KnaMapInternalNodeValueNodePtrValueNodePtrTuple,
        k: *const tuple_2<*mut ValueNode, i32>,
    ) -> usize {
        let mut i: usize = 0;
        let count = (*node).base.num_keys as usize;
        let keys = KnaMapInternalNodeValueNodePtrValueNodePtrTuple::keys_const(node);
        while i < count && !lt_strong_ordering_2(cmp_value_node(k, keys.add(i)), CmpUnspecifiedParam { _empty: 0 }) {
            i += 1;
        }
        i
    }

    #[inline]
    pub unsafe fn lower_bound_value_node_ptr_tuple(
        leaf: *const KnaMapLeafNodeValueNodeValueNodePtrTuple,
        k: *const tuple_2<*mut ValueNode, i32>,
    ) -> usize {
        let mut i: usize = 0;
        let count = (*leaf).base.num_keys as usize;
        let entries = KnaMapLeafNodeValueNodeValueNodePtrTuple::entries_const(leaf);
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
    pub unsafe fn find_const_iterator_value_node_ptr_tuple(
        this: *const Self,
        k: *const tuple_2<*mut ValueNode, i32>,
    ) -> KnaMapConstIteratorValueNodePtrValueNodePtrTuple {
        if (*this).root.is_null() {
            return {
                rt::local!(v = KnaMapConstIteratorValueNodePtrValueNodePtrTuple::construct());
                *v
            };
        }
        let mut curr = (*this).root as *const KnaMapTreeNodeBaseValueNodeValueNodePtrTuple;
        while !(*curr).is_leaf {
            let internal = curr as *const KnaMapInternalNodeValueNodePtrValueNodePtrTuple;
            curr = *(&raw const (*internal).children as *const *mut KnaMapTreeNodeBaseValueNodeValueNodePtrTuple)
                .add(Self::find_child_index_value_node_ptr_tuple(internal, k));
        }
        let leaf = curr as *const KnaMapLeafNodeValueNodeValueNodePtrTuple;
        let pos = Self::lower_bound_value_node_ptr_tuple(leaf, k);
        if pos < (*leaf).base.num_keys as usize && eq_i32(KnaMapLeafNodeValueNodeValueNodePtrTuple::key(leaf, pos), k) {
            return {
                rt::local!(v = KnaMapConstIteratorValueNodePtrValueNodePtrTuple::construct_with_leaf(leaf, pos as u16));
                *v
            };
        }
        {
            rt::local!(v = KnaMapConstIteratorValueNodePtrValueNodePtrTuple::construct());
            *v
        }
    }

    #[inline]
    pub unsafe fn find_mutable_entry(
        this: *mut Self,
        k: *const tuple_2<*mut ValueNode, i32>,
    ) -> *mut PairValueNodePtrTuple {
        if (*this).root.is_null() {
            return std::ptr::null_mut::<PairValueNodePtrTuple>();
        }
        rt::local!(path, [KnaMapPathEntryValueNodePtrValueNodePtrTuple; MAX_DEPTH]);
        let mut depth: usize = 0;
        let mut curr = (*this).root;
        while !(*curr).is_leaf {
            let internal = curr as *mut KnaMapInternalNodeValueNodePtrValueNodePtrTuple;
            let idx = Self::find_child_index_value_node_ptr_tuple(internal, k);
            *(path as *mut KnaMapPathEntryValueNodePtrValueNodePtrTuple).add(depth) =
                KnaMapPathEntryValueNodePtrValueNodePtrTuple {
                    parent: internal,
                    child_idx: idx as u16,
                    _of: std::marker::PhantomData,
                };
            depth = depth.wrapping_add(1);
            curr = *(&raw mut (*internal).children as *mut *mut KnaMapTreeNodeBaseValueNodeValueNodePtrTuple).add(idx);
        }
        let mut leaf = curr as *mut KnaMapLeafNodeValueNodeValueNodePtrTuple;
        let pos = Self::lower_bound_value_node_ptr_tuple(leaf, k);
        if pos == (*leaf).base.num_keys as usize || !eq_i32(KnaMapLeafNodeValueNodeValueNodePtrTuple::key(leaf, pos), k)
        {
            return std::ptr::null_mut::<PairValueNodePtrTuple>();
        }
        leaf = Self::unshare_path_to_leaf(this, path as *mut KnaMapPathEntryValueNodePtrValueNodePtrTuple, depth, leaf);
        KnaMapLeafNodeValueNodeValueNodePtrTuple::entries(leaf).add(pos)
    }

    #[inline]
    pub unsafe fn insert_into_non_full_leaf_value_node_ptr_tuple(
        leaf: *mut KnaMapLeafNodeValueNodeValueNodePtrTuple,
        pos: usize,
        k: *const tuple_2<*mut ValueNode, i32>,
    ) -> *mut PairValueNodePtrTuple {
        let entries = KnaMapLeafNodeValueNodeValueNodePtrTuple::entries(leaf);
        let count = (*leaf).base.num_keys as usize;
        if pos < count {
            rt::new_at(entries.add(count), *entries.add(count - 1));
            let mut i = count - 1;
            while i > pos {
                PairValueNodePtrTuple::assign_move_pair_move_2(entries.add(i), entries.add(i - 1));
                i -= 1;
            }
        }
        let res = rt::new_at(
            entries.add(pos),
            PairValueNodePtrTuple::with_pc(
                PIECEWISE_CONSTRUCT,
                forward_as_tuple_10::<*const tuple_2<*mut ValueNode, i32>>(k),
                forward_as_tuple_2(),
            ),
        );
        (*leaf).base.num_keys = (count + 1) as u16;
        res
    }

    #[inline]
    pub unsafe fn insert_impl_value_node_ptr_value_node(
        this: *mut Self,
        k: *const tuple_2<*mut ValueNode, i32>,
    ) -> pair<*mut PairValueNodePtrTuple, bool> {
        if (*this).root.is_null() {
            let mut leaf = Self::alloc_leaf(this);
            let res = Self::insert_into_non_full_leaf_value_node_ptr_tuple(leaf, 0, k);
            (*this).root = leaf as *mut KnaMapTreeNodeBaseValueNodeValueNodePtrTuple;
            (*this).size = 1;
            return pair::with_u1(res, true);
        }
        rt::local!(path, [KnaMapPathEntryValueNodePtrValueNodePtrTuple; MAX_DEPTH]);
        let mut depth: usize = 0;
        let mut curr = (*this).root;
        while !(*curr).is_leaf {
            let internal = curr as *mut KnaMapInternalNodeValueNodePtrValueNodePtrTuple;
            let idx = Self::find_child_index_value_node_ptr_tuple(internal, k);
            *(path as *mut KnaMapPathEntryValueNodePtrValueNodePtrTuple).add(depth) =
                KnaMapPathEntryValueNodePtrValueNodePtrTuple {
                    parent: internal,
                    child_idx: idx as u16,
                    _of: std::marker::PhantomData,
                };
            depth = depth.wrapping_add(1);
            curr = *(&raw mut (*internal).children as *mut *mut KnaMapTreeNodeBaseValueNodeValueNodePtrTuple).add(idx);
        }
        let mut leaf = curr as *mut KnaMapLeafNodeValueNodeValueNodePtrTuple;
        let pos = Self::lower_bound_value_node_ptr_tuple(leaf, k);
        leaf = Self::unshare_path_to_leaf(this, path as *mut KnaMapPathEntryValueNodePtrValueNodePtrTuple, depth, leaf);
        if pos < (*leaf).base.num_keys as usize && eq_i32(KnaMapLeafNodeValueNodeValueNodePtrTuple::key(leaf, pos), k) {
            return pair::with_u1(KnaMapLeafNodeValueNodeValueNodePtrTuple::entries(leaf).add(pos), false);
        }
        (*this).size = (*this).size.wrapping_add(1);
        if (*leaf).base.num_keys < 8 {
            return pair::with_u1(Self::insert_into_non_full_leaf_value_node_ptr_tuple(leaf, pos, k), true);
        }
        // Split full leaf into `leaf` (left) and `right`.
        let right = Self::alloc_leaf(this);
        let left_entries = KnaMapLeafNodeValueNodeValueNodePtrTuple::entries(leaf);
        let right_entries = KnaMapLeafNodeValueNodeValueNodePtrTuple::entries(right);
        let inserted_ptr: *mut PairValueNodePtrTuple = if pos <= MIN_KEYS {
            for i in 0..MIN_KEYS {
                rt::new_at(right_entries.add(i), *left_entries.add(MIN_KEYS + i));
            }
            (*right).base.num_keys = MIN_KEYS as u16;
            (*leaf).base.num_keys = MIN_KEYS as u16;
            Self::insert_into_non_full_leaf_value_node_ptr_tuple(leaf, pos, k)
        } else {
            let split = MIN_KEYS + 1;
            let right_initial: usize = 8 - (MIN_KEYS + 1);
            for i in 0..right_initial {
                rt::new_at(right_entries.add(i), *left_entries.add(split + i));
            }
            (*leaf).base.num_keys = split as u16;
            (*right).base.num_keys = right_initial as u16;
            Self::insert_into_non_full_leaf_value_node_ptr_tuple(right, pos - split, k)
        };
        let mut up_key = *KnaMapLeafNodeValueNodeValueNodePtrTuple::key(right, 0);
        let mut up_child = right as *mut KnaMapTreeNodeBaseValueNodeValueNodePtrTuple;
        let mut d = (depth as i32).wrapping_sub(1);
        while d >= 0 {
            {
                let parent = (*(path as *mut KnaMapPathEntryValueNodePtrValueNodePtrTuple).offset(d as isize)).parent;
                let idx = (*(path as *mut KnaMapPathEntryValueNodePtrValueNodePtrTuple).offset(d as isize)).child_idx
                    as usize;
                let p_count = (*parent).base.num_keys as usize;
                if p_count < 8 {
                    let p_keys = KnaMapInternalNodeValueNodePtrValueNodePtrTuple::keys(parent);
                    let mut i = p_count;
                    while i > idx {
                        Self::set_key(parent, i, *p_keys.add(i - 1));
                        *(&raw mut (*parent).children as *mut *mut KnaMapTreeNodeBaseValueNodeValueNodePtrTuple)
                            .add(i.wrapping_add(1)) = *(&raw mut (*parent).children
                            as *mut *mut KnaMapTreeNodeBaseValueNodeValueNodePtrTuple)
                            .add(i);
                        i -= 1;
                    }
                    Self::set_key(parent, idx, up_key);
                    *(&raw mut (*parent).children as *mut *mut KnaMapTreeNodeBaseValueNodeValueNodePtrTuple)
                        .add(idx + 1) = up_child;
                    (*parent).base.num_keys = (p_count + 1) as u16;
                    return pair::with_u1(inserted_ptr, true);
                }
                // Split full InternalNode `parent`.
                rt::local!(tmp_keys_buf, rt::Align8<[i8; 144]>);
                let tmp_keys = launder::<*mut tuple_2<*mut ValueNode, i32>>(
                    &raw mut (*tmp_keys_buf).0 as *mut tuple_2<*mut ValueNode, i32>,
                );
                rt::local!(tmp_children, [*mut KnaMapTreeNodeBaseValueNodeValueNodePtrTuple; 10]);
                let p_keys = KnaMapInternalNodeValueNodePtrValueNodePtrTuple::keys(parent)
                    as *const tuple_2<*mut ValueNode, i32>;
                for i in 0..idx {
                    rt::new_at(tmp_keys.add(i), *p_keys.add(i));
                    *(tmp_children as *mut *mut KnaMapTreeNodeBaseValueNodeValueNodePtrTuple).add(i) =
                        *(&raw mut (*parent).children as *mut *mut KnaMapTreeNodeBaseValueNodeValueNodePtrTuple).add(i);
                }
                *(tmp_children as *mut *mut KnaMapTreeNodeBaseValueNodeValueNodePtrTuple).add(idx) =
                    *(&raw mut (*parent).children as *mut *mut KnaMapTreeNodeBaseValueNodeValueNodePtrTuple).add(idx);
                rt::new_at(tmp_keys.add(idx), up_key);
                *(tmp_children as *mut *mut KnaMapTreeNodeBaseValueNodeValueNodePtrTuple).add(idx + 1) = up_child;
                for i in idx..8 {
                    rt::new_at(tmp_keys.add(i + 1), *p_keys.add(i));
                    *(tmp_children as *mut *mut KnaMapTreeNodeBaseValueNodeValueNodePtrTuple).add(i + 2) =
                        *(&raw mut (*parent).children as *mut *mut KnaMapTreeNodeBaseValueNodeValueNodePtrTuple)
                            .add(i + 1);
                }
                (*parent).base.num_keys = MIN_KEYS as u16;
                for i in 0..MIN_KEYS {
                    Self::set_key(parent, i, *tmp_keys.add(i));
                    *(&raw mut (*parent).children as *mut *mut KnaMapTreeNodeBaseValueNodeValueNodePtrTuple).add(i) =
                        *(tmp_children as *mut *mut KnaMapTreeNodeBaseValueNodeValueNodePtrTuple).add(i);
                }
                (*parent).children[4] = (*tmp_children)[4];
                let right_internal = Self::alloc_internal(this);
                (*right_internal).base.num_keys = MIN_KEYS as u16;
                for i in 0..MIN_KEYS {
                    Self::set_key(right_internal, i, *tmp_keys.add(MIN_KEYS + 1 + i));
                    *(&raw mut (*right_internal).children as *mut *mut KnaMapTreeNodeBaseValueNodeValueNodePtrTuple)
                        .add(i) =
                        *(tmp_children as *mut *mut KnaMapTreeNodeBaseValueNodeValueNodePtrTuple).add(MIN_KEYS + 1 + i);
                }
                (*right_internal).children[4] = (*tmp_children)[9];
                tuple_2::<*mut ValueNode, i32>::assign(&raw mut up_key, tmp_keys.add(MIN_KEYS));
                up_child = right_internal as *mut KnaMapTreeNodeBaseValueNodeValueNodePtrTuple;
            }
            d -= 1;
        }
        check_lt!(depth.wrapping_add(1));
        let new_root = Self::alloc_internal(this);
        (*new_root).base.num_keys = 1;
        Self::set_key(new_root, 0, up_key);
        (*new_root).children[0] = (*this).root;
        (*new_root).children[1] = up_child;
        (*this).root = new_root as *mut KnaMapTreeNodeBaseValueNodeValueNodePtrTuple;
        pair::with_u1(inserted_ptr, true)
    }

    #[inline]
    pub unsafe fn insert_impl_value_node_ptr_tuple(
        this: *mut Self,
        k: *const tuple_2<*mut ValueNode, i32>,
        args: *const *mut ValueNode,
    ) -> pair<*mut PairValueNodePtrTuple, bool> {
        if (*this).root.is_null() {
            let mut leaf = Self::alloc_leaf(this);
            let res = Self::insert_into_non_full_leaf_value_node_ptr_leaf_node(leaf, 0, k, args);
            (*this).root = leaf as *mut KnaMapTreeNodeBaseValueNodeValueNodePtrTuple;
            (*this).size = 1;
            return pair::with_u1(res, true);
        }
        rt::local!(path, [KnaMapPathEntryValueNodePtrValueNodePtrTuple; MAX_DEPTH]);
        let mut depth: usize = 0;
        let mut curr = (*this).root;
        while !(*curr).is_leaf {
            let internal = curr as *mut KnaMapInternalNodeValueNodePtrValueNodePtrTuple;
            let idx = Self::find_child_index_value_node_ptr_tuple(internal, k);
            *(path as *mut KnaMapPathEntryValueNodePtrValueNodePtrTuple).add(depth) =
                KnaMapPathEntryValueNodePtrValueNodePtrTuple {
                    parent: internal,
                    child_idx: idx as u16,
                    _of: std::marker::PhantomData,
                };
            depth = depth.wrapping_add(1);
            curr = *(&raw mut (*internal).children as *mut *mut KnaMapTreeNodeBaseValueNodeValueNodePtrTuple).add(idx);
        }
        let mut leaf = curr as *mut KnaMapLeafNodeValueNodeValueNodePtrTuple;
        let pos = Self::lower_bound_value_node_ptr_tuple(leaf, k);
        leaf = Self::unshare_path_to_leaf(this, path as *mut KnaMapPathEntryValueNodePtrValueNodePtrTuple, depth, leaf);
        if pos < (*leaf).base.num_keys as usize && eq_i32(KnaMapLeafNodeValueNodeValueNodePtrTuple::key(leaf, pos), k) {
            return pair::with_u1(KnaMapLeafNodeValueNodeValueNodePtrTuple::entries(leaf).add(pos), false);
        }
        (*this).size = (*this).size.wrapping_add(1);
        if (*leaf).base.num_keys < 8 {
            return pair::with_u1(Self::insert_into_non_full_leaf_value_node_ptr_leaf_node(leaf, pos, k, args), true);
        }
        // Split full leaf into `leaf` (left) and `right`.
        let right = Self::alloc_leaf(this);
        let left_entries = KnaMapLeafNodeValueNodeValueNodePtrTuple::entries(leaf);
        let right_entries = KnaMapLeafNodeValueNodeValueNodePtrTuple::entries(right);
        let inserted_ptr: *mut PairValueNodePtrTuple = if pos <= MIN_KEYS {
            for i in 0..MIN_KEYS {
                rt::new_at(right_entries.add(i), *left_entries.add(MIN_KEYS + i));
            }
            (*right).base.num_keys = MIN_KEYS as u16;
            (*leaf).base.num_keys = MIN_KEYS as u16;
            Self::insert_into_non_full_leaf_value_node_ptr_leaf_node(leaf, pos, k, args)
        } else {
            let split = MIN_KEYS + 1;
            let right_initial: usize = 8 - (MIN_KEYS + 1);
            for i in 0..right_initial {
                rt::new_at(right_entries.add(i), *left_entries.add(split + i));
            }
            (*leaf).base.num_keys = split as u16;
            (*right).base.num_keys = right_initial as u16;
            Self::insert_into_non_full_leaf_value_node_ptr_leaf_node(right, pos - split, k, args)
        };
        let mut up_key = *KnaMapLeafNodeValueNodeValueNodePtrTuple::key(right, 0);
        let mut up_child = right as *mut KnaMapTreeNodeBaseValueNodeValueNodePtrTuple;
        let mut d = (depth as i32).wrapping_sub(1);
        while d >= 0 {
            {
                let parent = (*(path as *mut KnaMapPathEntryValueNodePtrValueNodePtrTuple).offset(d as isize)).parent;
                let idx = (*(path as *mut KnaMapPathEntryValueNodePtrValueNodePtrTuple).offset(d as isize)).child_idx
                    as usize;
                let p_count = (*parent).base.num_keys as usize;
                if p_count < 8 {
                    let p_keys = KnaMapInternalNodeValueNodePtrValueNodePtrTuple::keys(parent);
                    let mut i = p_count;
                    while i > idx {
                        Self::set_key(parent, i, *p_keys.add(i - 1));
                        *(&raw mut (*parent).children as *mut *mut KnaMapTreeNodeBaseValueNodeValueNodePtrTuple)
                            .add(i.wrapping_add(1)) = *(&raw mut (*parent).children
                            as *mut *mut KnaMapTreeNodeBaseValueNodeValueNodePtrTuple)
                            .add(i);
                        i -= 1;
                    }
                    Self::set_key(parent, idx, up_key);
                    *(&raw mut (*parent).children as *mut *mut KnaMapTreeNodeBaseValueNodeValueNodePtrTuple)
                        .add(idx + 1) = up_child;
                    (*parent).base.num_keys = (p_count + 1) as u16;
                    return pair::with_u1(inserted_ptr, true);
                }
                // Split full InternalNode `parent`.
                rt::local!(tmp_keys_buf, rt::Align8<[i8; 144]>);
                let tmp_keys = launder::<*mut tuple_2<*mut ValueNode, i32>>(
                    &raw mut (*tmp_keys_buf).0 as *mut tuple_2<*mut ValueNode, i32>,
                );
                rt::local!(tmp_children, [*mut KnaMapTreeNodeBaseValueNodeValueNodePtrTuple; 10]);
                let p_keys = KnaMapInternalNodeValueNodePtrValueNodePtrTuple::keys(parent)
                    as *const tuple_2<*mut ValueNode, i32>;
                for i in 0..idx {
                    rt::new_at(tmp_keys.add(i), *p_keys.add(i));
                    *(tmp_children as *mut *mut KnaMapTreeNodeBaseValueNodeValueNodePtrTuple).add(i) =
                        *(&raw mut (*parent).children as *mut *mut KnaMapTreeNodeBaseValueNodeValueNodePtrTuple).add(i);
                }
                *(tmp_children as *mut *mut KnaMapTreeNodeBaseValueNodeValueNodePtrTuple).add(idx) =
                    *(&raw mut (*parent).children as *mut *mut KnaMapTreeNodeBaseValueNodeValueNodePtrTuple).add(idx);
                rt::new_at(tmp_keys.add(idx), up_key);
                *(tmp_children as *mut *mut KnaMapTreeNodeBaseValueNodeValueNodePtrTuple).add(idx + 1) = up_child;
                for i in idx..8 {
                    rt::new_at(tmp_keys.add(i + 1), *p_keys.add(i));
                    *(tmp_children as *mut *mut KnaMapTreeNodeBaseValueNodeValueNodePtrTuple).add(i + 2) =
                        *(&raw mut (*parent).children as *mut *mut KnaMapTreeNodeBaseValueNodeValueNodePtrTuple)
                            .add(i + 1);
                }
                (*parent).base.num_keys = MIN_KEYS as u16;
                for i in 0..MIN_KEYS {
                    Self::set_key(parent, i, *tmp_keys.add(i));
                    *(&raw mut (*parent).children as *mut *mut KnaMapTreeNodeBaseValueNodeValueNodePtrTuple).add(i) =
                        *(tmp_children as *mut *mut KnaMapTreeNodeBaseValueNodeValueNodePtrTuple).add(i);
                }
                (*parent).children[4] = (*tmp_children)[4];
                let right_internal = Self::alloc_internal(this);
                (*right_internal).base.num_keys = MIN_KEYS as u16;
                for i in 0..MIN_KEYS {
                    Self::set_key(right_internal, i, *tmp_keys.add(MIN_KEYS + 1 + i));
                    *(&raw mut (*right_internal).children as *mut *mut KnaMapTreeNodeBaseValueNodeValueNodePtrTuple)
                        .add(i) =
                        *(tmp_children as *mut *mut KnaMapTreeNodeBaseValueNodeValueNodePtrTuple).add(MIN_KEYS + 1 + i);
                }
                (*right_internal).children[4] = (*tmp_children)[9];
                tuple_2::<*mut ValueNode, i32>::assign(&raw mut up_key, tmp_keys.add(MIN_KEYS));
                up_child = right_internal as *mut KnaMapTreeNodeBaseValueNodeValueNodePtrTuple;
            }
            d -= 1;
        }
        check_lt!(depth.wrapping_add(1));
        let new_root = Self::alloc_internal(this);
        (*new_root).base.num_keys = 1;
        Self::set_key(new_root, 0, up_key);
        (*new_root).children[0] = (*this).root;
        (*new_root).children[1] = up_child;
        (*this).root = new_root as *mut KnaMapTreeNodeBaseValueNodeValueNodePtrTuple;
        pair::with_u1(inserted_ptr, true)
    }

    #[inline]
    pub unsafe fn mutate_values_rec_clear_aliased_context_slots_for_closure(
        this: *mut Self,
        curr: *mut KnaMapTreeNodeBaseValueNodeValueNodePtrTuple,
        path: *mut KnaMapPathEntryValueNodePtrValueNodePtrTuple,
        depth: usize,
        mut path_unshared: bool,
        fn_: *mut ClearAliasedContextSlotsForClosure,
    ) {
        if (*curr).is_leaf {
            let mut leaf = curr as *mut KnaMapLeafNodeValueNodeValueNodePtrTuple;
            let mut unshared = path_unshared && (*leaf).base.ref_count == 1;
            let mut i: usize = 0;
            let n = (*leaf).base.num_keys as usize;
            while i < n {
                'next: {
                    if !unshared {
                        let mut temp_val = *KnaMapLeafNodeValueNodeValueNodePtrTuple::value(leaf, i);
                        ClearAliasedContextSlotsForClosure::call(
                            fn_,
                            KnaMapLeafNodeValueNodeValueNodePtrTuple::key(leaf, i),
                            &raw mut temp_val,
                        );
                        if Self::value_equals(temp_val, *KnaMapLeafNodeValueNodeValueNodePtrTuple::value(leaf, i)) {
                            break 'next;
                        }
                        leaf = Self::unshare_path_to_leaf(this, path, depth, leaf);
                        unshared = true;
                        *KnaMapLeafNodeValueNodeValueNodePtrTuple::value(leaf, i) = temp_val;
                        break 'next;
                    }
                    ClearAliasedContextSlotsForClosure::call(
                        fn_,
                        KnaMapLeafNodeValueNodeValueNodePtrTuple::key(leaf, i),
                        KnaMapLeafNodeValueNodeValueNodePtrTuple::value(leaf, i),
                    );
                }
                i += 1;
            }
            return;
        }
        let mut internal = curr as *mut KnaMapInternalNodeValueNodePtrValueNodePtrTuple;
        let count = (*internal).base.num_keys as usize;
        let mut i: usize = 0;
        while i <= count {
            *path.add(depth) = KnaMapPathEntryValueNodePtrValueNodePtrTuple {
                parent: internal,
                child_idx: i as u16,
                _of: std::marker::PhantomData,
            };
            Self::mutate_values_rec_clear_aliased_context_slots_for_closure(
                this,
                *(&raw mut (*internal).children as *mut *mut KnaMapTreeNodeBaseValueNodeValueNodePtrTuple).add(i),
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

impl KnaMapAvailableExpression {
    #[inline]
    pub unsafe fn erase(this: *mut Self, k: *const u32) -> usize {
        if (*this).root.is_null() {
            return 0;
        }
        rt::local!(path, [KnaMapPathEntryAvailableExpression; MAX_DEPTH]);
        let mut depth: usize = 0;
        let mut curr = (*this).root;
        while !(*curr).is_leaf {
            let internal = curr as *mut KnaMapInternalNodeAvailableExpression;
            let idx = Self::find_child_index_u32(internal, k);
            *(path as *mut KnaMapPathEntryAvailableExpression).add(depth) = KnaMapPathEntryAvailableExpression {
                parent: internal,
                child_idx: idx as u16,
                _of: std::marker::PhantomData,
            };
            depth = depth.wrapping_add(1);
            curr = *(&raw mut (*internal).children as *mut *mut KnaMapTreeNodeBase<u32, AvailableExpression>).add(idx);
        }
        let mut leaf = curr as *mut KnaMapLeafNode<u32, AvailableExpression>;
        let pos = Self::lower_bound_u32(leaf, k);
        if pos == (*leaf).base.num_keys as usize || *<KnaMapLeafNode<u32, AvailableExpression>>::key(leaf, pos) != *k {
            return 0;
        }
        if depth == 0 || (*leaf).base.num_keys as usize > MIN_KEYS {
            if depth == 0 && (*leaf).base.num_keys == 1 {
                Self::release(this, (*this).root);
                (*this).root = std::ptr::null_mut::<KnaMapTreeNodeBase<u32, AvailableExpression>>();
                (*this).size = 0;
                return 1;
            }
            leaf = Self::unshare_path_to_leaf(this, path as *mut KnaMapPathEntryAvailableExpression, depth, leaf);
            let entries = <KnaMapLeafNode<u32, AvailableExpression>>::entries(leaf);
            let count = (*leaf).base.num_keys as usize;
            let mut i = pos;
            while i.wrapping_add(1) < count {
                pair::<u32, AvailableExpression>::assign_move(entries.add(i), entries.add(i.wrapping_add(1)));
                i = i.wrapping_add(1);
            }
            (*leaf).base.num_keys = count.wrapping_sub(1) as u16;
            (*this).size = (*this).size.wrapping_sub(1);
            return 1;
        }
        Self::erase_if::<KnaMapEraseClosure<u32, AvailableExpression>>(
            this,
            &mut KnaMapEraseClosure::<u32, AvailableExpression, 8> { k, _of: std::marker::PhantomData },
        )
    }

    #[inline]
    pub unsafe fn destructively_merge_with_u32(
        this: *mut Self,
        rhs: *const Self,
        merge: *mut KnownNodeAspectsMergeClosure_2,
        keep_lhs_only: *mut NeverKeepLhsOnly,
    ) {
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
        let mut eval_entry =
            KnaMapDestructivelyMergeWithClosureAvailableExpression { merge, _of: std::marker::PhantomData };
        let process_leaf = KnaMapDestructivelyMergeWithClosureAvailableExpression_2 {
            rhs_it: &raw mut rhs_it,
            rhs_end: &raw mut rhs_end,
            eval_entry: &raw mut eval_entry,
            keep_lhs_only,
            _of: std::marker::PhantomData,
        };
        if (*(*this).root).is_leaf {
            let mut leaf = (*this).root as *mut KnaMapLeafNode<u32, AvailableExpression>;
            let old_count = (*leaf).base.num_keys as usize;
            let write_idx = KnaMapDestructivelyMergeWithClosureAvailableExpression_2::call_3::<
                KnaMapDestructivelyMergeWithClosureAvailableExpression_3,
            >(
                &raw const process_leaf,
                &raw mut leaf,
                (*leaf).base.ref_count == 1,
                &mut KnaMapDestructivelyMergeWithClosureAvailableExpression_3 {
                    this_: this,
                    _of: std::marker::PhantomData,
                },
            );
            if write_idx == old_count {
                return;
            }
            if write_idx == 0 {
                Self::release(this, (*this).root);
                (*this).root = std::ptr::null_mut::<KnaMapTreeNodeBase<u32, AvailableExpression>>();
                (*this).size = 0;
                return;
            }
            (*leaf).base.num_keys = write_idx as u16;
            (*this).size = write_idx as u32;
            return;
        }
        rt::object!(old_leaves = SmallVectorLeafNode_2::construct_7());
        Self::collect_leaves((*this).root, old_leaves);
        rt::object!(out_leaves = SmallVectorLeafNode_2::construct_7());
        let mut tree_detached = false;
        let mut leaf_idx: usize = 0;
        let mut ensure_detached = KnaMapDestructivelyMergeWithClosureAvailableExpression_4 {
            tree_detached: &raw mut tree_detached,
            old_leaves,
            this_: this,
            out_leaves,
            leaf_idx: &raw mut leaf_idx,
            _of: std::marker::PhantomData,
        };
        let mut new_total_size: usize = 0;
        while leaf_idx < SmallVectorLeafNode_2::size(old_leaves) {
            'next: {
                let mut leaf = *SmallVectorLeafNode_2::index(old_leaves, leaf_idx);
                let old_count = (*leaf).base.num_keys as usize;
                let first_k = <KnaMapLeafNode<u32, AvailableExpression>>::key(leaf, 0);
                while KnaMapConstIteratorAvailableExpression::ne(&raw const rhs_it, &raw const rhs_end)
                    && (*KnaMapConstIteratorAvailableExpression::arrow(&raw const rhs_it)).first < *first_k
                {
                    KnaMapConstIteratorAvailableExpression::inc(&raw mut rhs_it);
                }
                if KnaMapConstIteratorAvailableExpression::ne(&raw const rhs_it, &raw const rhs_end)
                    && KnaMapConstIteratorAvailableExpression::current_leaf(&raw const rhs_it)
                        == leaf as *const KnaMapLeafNode<u32, AvailableExpression>
                    && Self::can_skip_shared_range_u32(
                        <KnaMapLeafNode<u32, AvailableExpression>>::entries(leaf),
                        <KnaMapLeafNode<u32, AvailableExpression>>::entries(leaf).add(old_count),
                        merge,
                    )
                {
                    KnaMapConstIteratorAvailableExpression::skip_current_leaf(&raw mut rhs_it);
                    new_total_size = new_total_size.wrapping_add(old_count);
                    if tree_detached {
                        Self::append_or_coalesce_leaf(this, out_leaves, leaf);
                    }
                    break 'next;
                }
                let write_idx = KnaMapDestructivelyMergeWithClosureAvailableExpression_2::call_3::<
                    KnaMapDestructivelyMergeWithClosureAvailableExpression_5,
                >(
                    &raw const process_leaf,
                    &raw mut leaf,
                    tree_detached && (*leaf).base.ref_count == 1,
                    &mut KnaMapDestructivelyMergeWithClosureAvailableExpression_5 {
                        ensure_detached: &raw mut ensure_detached,
                        this_: this,
                        _of: std::marker::PhantomData,
                    },
                );
                if write_idx == 0 {
                    KnaMapDestructivelyMergeWithClosureAvailableExpression_4::call(&raw const ensure_detached);
                    Self::release(this, leaf as *mut KnaMapTreeNodeBase<u32, AvailableExpression>);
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
    pub unsafe fn value_equals_available_expression(a: AvailableExpression, b: AvailableExpression) -> bool { a.eq(b) }

    #[inline]
    pub unsafe fn find_child_index_u32(node: *const KnaMapInternalNodeAvailableExpression, k: *const u32) -> usize {
        let mut i: usize = 0;
        let count = (*node).base.num_keys as usize;
        let keys = KnaMapInternalNodeAvailableExpression::keys_const(node);
        while i < count && *k >= *keys.add(i) {
            i += 1;
        }
        i
    }

    #[inline]
    pub unsafe fn lower_bound_u32(leaf: *const KnaMapLeafNode<u32, AvailableExpression>, k: *const u32) -> usize {
        let mut i: usize = 0;
        let count = (*leaf).base.num_keys as usize;
        let entries = <KnaMapLeafNode<u32, AvailableExpression>>::entries_const(leaf);
        while i < count && (*entries.add(i)).first < *k {
            i += 1;
        }
        i
    }

    #[inline]
    pub unsafe fn find_const_iterator_u32(this: *const Self, k: *const u32) -> KnaMapConstIteratorAvailableExpression {
        if (*this).root.is_null() {
            return {
                rt::local!(v = KnaMapConstIteratorAvailableExpression::construct());
                *v
            };
        }
        let mut curr = (*this).root as *const KnaMapTreeNodeBase<u32, AvailableExpression>;
        while !(*curr).is_leaf {
            let internal = curr as *const KnaMapInternalNodeAvailableExpression;
            curr = *(&raw const (*internal).children as *const *mut KnaMapTreeNodeBase<u32, AvailableExpression>)
                .add(Self::find_child_index_u32(internal, k));
        }
        let leaf = curr as *const KnaMapLeafNode<u32, AvailableExpression>;
        let pos = Self::lower_bound_u32(leaf, k);
        if pos < (*leaf).base.num_keys as usize && *<KnaMapLeafNode<u32, AvailableExpression>>::key(leaf, pos) == *k {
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
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct KnaMapEraseClosure<Key, Value, const MAX_KEYS: usize = 8> {
    pub k: *const Key,
    pub _of: std::marker::PhantomData<Value>,
}

impl<const MAX_KEYS: usize> KnaMapEraseClosure<i32, i32, MAX_KEYS> {
    #[inline]
    pub unsafe fn call(this: *const Self, key: i32, p2: *const i32) -> bool { key == *(*this).k }
}

impl KnaMapEraseClosureValueNode {
    #[inline]
    pub unsafe fn call_value_node(
        this: *const Self,
        key: *const tuple_2<*mut ValueNode, i32>,
        p2: *const *mut ValueNode,
    ) -> bool {
        eq_i32(key, (*this).k)
    }
}

impl KnaMapEraseClosure<u32, AvailableExpression> {
    #[inline]
    pub unsafe fn call_u32(this: *const Self, key: u32, p2: *const AvailableExpression) -> bool { key == *(*this).k }
}

impl KnaMapValueNodePtrValueNodePtrPair {
    #[inline]
    pub unsafe fn remap_keys_with_combine<const N: bool, T: Copy>(
        this: *mut Self,
        remap_key: *mut KnownNodeAspectsRemapPropertyAndContextNodesClosure<N, *mut T>,
        combine: *mut KnaMapRemapKeysClosure<
            pair<*mut ValueNode, *mut ValueNode>,
            KnownNodeAspectsRemapPropertyAndContextNodesClosure<N, *mut T>,
        >,
    ) where
        T: maglev_known_node_aspects::Call_2,
    {
        if (*this).root.is_null() {
            return;
        }
        let mut any_changed = false;
        let mut begin = Self::begin(this);
        let end = Self::end(this);
        while KnaMapConstIteratorValueNodePtrValueNodePtrPair::ne(&raw const begin, &raw const end) {
            let parts = KnaMapConstIteratorValueNodePtrValueNodePtrPair::deref(&raw const begin);
            let k = &raw const (*parts).first;
            if !eq_value_node(KnownNodeAspectsRemapPropertyAndContextNodesClosure::<N, *mut T>::call(remap_key, *k), *k)
            {
                any_changed = true;
                break;
            }
            KnaMapConstIteratorValueNodePtrValueNodePtrPair::inc(&raw mut begin);
        }
        if !any_changed {
            return;
        }
        rt::scoped!(Self, remapped = Self::new((*this).pool));
        let mut begin_2 = Self::begin(this);
        let end_2 = Self::end(this);
        while KnaMapConstIteratorValueNodePtrValueNodePtrPair::ne(&raw const begin_2, &raw const end_2) {
            let parts = KnaMapConstIteratorValueNodePtrValueNodePtrPair::deref(&raw const begin_2);
            let k = &raw const (*parts).first;
            let v = &raw const (*parts).second;
            let pair { first: it, second: inserted } = Self::try_emplace::<*const *mut ValueNode, *const *mut ValueNode>(
                &raw mut remapped,
                &KnownNodeAspectsRemapPropertyAndContextNodesClosure::<N, *mut T>::call(remap_key, *k),
                v,
            );
            if !inserted {
                KnaMapRemapKeysClosure::<
                    pair<*mut ValueNode, *mut ValueNode>,
                    KnownNodeAspectsRemapPropertyAndContextNodesClosure<N, *mut T>,
                >::call(combine, &raw mut (*it.arrow()).second, *v);
            }
            KnaMapConstIteratorValueNodePtrValueNodePtrPair::inc(&raw mut begin_2);
        }
        Self::assign_move(this, &raw mut remapped);
    }

    #[inline]
    pub unsafe fn insert_impl_value_node_ptr_pair<Args0: Copy>(
        this: *mut Self,
        k: *const pair<*mut ValueNode, *mut ValueNode>,
        args: Args0,
    ) -> pair<*mut PairValueNodePtrPair, bool>
    where
        Self: InsertIntoNonFullLeaf_2<pair<*mut ValueNode, *mut ValueNode>, Args0>,
    {
        if (*this).root.is_null() {
            let mut leaf = Self::alloc_leaf(this);
            let res = <Self as InsertIntoNonFullLeaf_2<pair<*mut ValueNode, *mut ValueNode>, Args0>>::insert_into_non_full_leaf(leaf, 0, k, args);
            (*this).root = leaf as *mut KnaMapTreeNodeBaseValueNodeValueNodePtrPair;
            (*this).size = 1;
            return pair::with_u1(res, true);
        }
        rt::local!(path, [KnaMapPathEntryValueNodePtrValueNodePtrPair; MAX_DEPTH]);
        let mut depth: usize = 0;
        let mut curr = (*this).root;
        while !(*curr).is_leaf {
            let internal = curr as *mut KnaMapInternalNodeValueNodePtrValueNodePtrPair;
            let idx = KnaMapValueNodePtrValueNodePtrPair::find_child_index_value_node_ptr_pair(internal, k);
            *(path as *mut KnaMapPathEntryValueNodePtrValueNodePtrPair).add(depth) =
                KnaMapPathEntryValueNodePtrValueNodePtrPair {
                    parent: internal,
                    child_idx: idx as u16,
                    _of: std::marker::PhantomData,
                };
            depth = depth.wrapping_add(1);
            curr = *(&raw mut (*internal).children as *mut *mut KnaMapTreeNodeBaseValueNodeValueNodePtrPair).add(idx);
        }
        let mut leaf = curr as *mut KnaMapLeafNodeValueNodeValueNodePtrPair;
        let pos = KnaMapValueNodePtrValueNodePtrPair::lower_bound_value_node_ptr_pair(leaf, k);
        leaf = Self::unshare_path_to_leaf(this, path as *mut KnaMapPathEntryValueNodePtrValueNodePtrPair, depth, leaf);
        if pos < (*leaf).base.num_keys as usize
            && eq_value_node(*KnaMapLeafNodeValueNodeValueNodePtrPair::key(leaf, pos), *k)
        {
            return pair::with_u1(KnaMapLeafNodeValueNodeValueNodePtrPair::entries(leaf).add(pos), false);
        }
        (*this).size = (*this).size.wrapping_add(1);
        if (*leaf).base.num_keys < 8 {
            return pair::with_u1(<Self as InsertIntoNonFullLeaf_2<pair<*mut ValueNode, *mut ValueNode>, Args0>>::insert_into_non_full_leaf(leaf, pos, k, args), true);
        }
        // Split full leaf into `leaf` (left) and `right`.
        let right = Self::alloc_leaf(this);
        let left_entries = KnaMapLeafNodeValueNodeValueNodePtrPair::entries(leaf);
        let right_entries = KnaMapLeafNodeValueNodeValueNodePtrPair::entries(right);
        let inserted_ptr: *mut PairValueNodePtrPair = if pos <= MIN_KEYS {
            for i in 0..MIN_KEYS {
                rt::new_at(right_entries.add(i), *left_entries.add(MIN_KEYS + i));
            }
            (*right).base.num_keys = MIN_KEYS as u16;
            (*leaf).base.num_keys = MIN_KEYS as u16;
            <Self as InsertIntoNonFullLeaf_2<pair<*mut ValueNode, *mut ValueNode>, Args0>>::insert_into_non_full_leaf(
                leaf, pos, k, args,
            )
        } else {
            let split = MIN_KEYS + 1;
            let right_initial: usize = 8 - (MIN_KEYS + 1);
            for i in 0..right_initial {
                rt::new_at(right_entries.add(i), *left_entries.add(split + i));
            }
            (*leaf).base.num_keys = split as u16;
            (*right).base.num_keys = right_initial as u16;
            <Self as InsertIntoNonFullLeaf_2<pair<*mut ValueNode, *mut ValueNode>, Args0>>::insert_into_non_full_leaf(
                right,
                pos - split,
                k,
                args,
            )
        };
        let mut up_key = *KnaMapLeafNodeValueNodeValueNodePtrPair::key(right, 0);
        let mut up_child = right as *mut KnaMapTreeNodeBaseValueNodeValueNodePtrPair;
        let mut d = (depth as i32).wrapping_sub(1);
        while d >= 0 {
            {
                let parent = (*(path as *mut KnaMapPathEntryValueNodePtrValueNodePtrPair).offset(d as isize)).parent;
                let idx =
                    (*(path as *mut KnaMapPathEntryValueNodePtrValueNodePtrPair).offset(d as isize)).child_idx as usize;
                let p_count = (*parent).base.num_keys as usize;
                if p_count < 8 {
                    let p_keys = KnaMapInternalNodeValueNodePtrValueNodePtrPair::keys(parent);
                    let mut i = p_count;
                    while i > idx {
                        Self::set_key(parent, i, *p_keys.add(i - 1));
                        *(&raw mut (*parent).children as *mut *mut KnaMapTreeNodeBaseValueNodeValueNodePtrPair)
                            .add(i.wrapping_add(1)) = *(&raw mut (*parent).children
                            as *mut *mut KnaMapTreeNodeBaseValueNodeValueNodePtrPair)
                            .add(i);
                        i -= 1;
                    }
                    Self::set_key(parent, idx, up_key);
                    *(&raw mut (*parent).children as *mut *mut KnaMapTreeNodeBaseValueNodeValueNodePtrPair)
                        .add(idx + 1) = up_child;
                    (*parent).base.num_keys = (p_count + 1) as u16;
                    return pair::with_u1(inserted_ptr, true);
                }
                // Split full InternalNode `parent`.
                rt::local!(tmp_keys_buf, rt::Align8<[i8; 144]>);
                let tmp_keys = launder::<*mut pair<*mut ValueNode, *mut ValueNode>>(
                    &raw mut (*tmp_keys_buf).0 as *mut pair<*mut ValueNode, *mut ValueNode>,
                );
                rt::local!(tmp_children, [*mut KnaMapTreeNodeBaseValueNodeValueNodePtrPair; 10]);
                let p_keys = KnaMapInternalNodeValueNodePtrValueNodePtrPair::keys(parent)
                    as *const pair<*mut ValueNode, *mut ValueNode>;
                for i in 0..idx {
                    rt::new_at(tmp_keys.add(i), *p_keys.add(i));
                    *(tmp_children as *mut *mut KnaMapTreeNodeBaseValueNodeValueNodePtrPair).add(i) =
                        *(&raw mut (*parent).children as *mut *mut KnaMapTreeNodeBaseValueNodeValueNodePtrPair).add(i);
                }
                *(tmp_children as *mut *mut KnaMapTreeNodeBaseValueNodeValueNodePtrPair).add(idx) =
                    *(&raw mut (*parent).children as *mut *mut KnaMapTreeNodeBaseValueNodeValueNodePtrPair).add(idx);
                rt::new_at(tmp_keys.add(idx), up_key);
                *(tmp_children as *mut *mut KnaMapTreeNodeBaseValueNodeValueNodePtrPair).add(idx + 1) = up_child;
                for i in idx..8 {
                    rt::new_at(tmp_keys.add(i + 1), *p_keys.add(i));
                    *(tmp_children as *mut *mut KnaMapTreeNodeBaseValueNodeValueNodePtrPair).add(i + 2) =
                        *(&raw mut (*parent).children as *mut *mut KnaMapTreeNodeBaseValueNodeValueNodePtrPair)
                            .add(i + 1);
                }
                (*parent).base.num_keys = MIN_KEYS as u16;
                for i in 0..MIN_KEYS {
                    Self::set_key(parent, i, *tmp_keys.add(i));
                    *(&raw mut (*parent).children as *mut *mut KnaMapTreeNodeBaseValueNodeValueNodePtrPair).add(i) =
                        *(tmp_children as *mut *mut KnaMapTreeNodeBaseValueNodeValueNodePtrPair).add(i);
                }
                (*parent).children[4] = (*tmp_children)[4];
                let right_internal = Self::alloc_internal(this);
                (*right_internal).base.num_keys = MIN_KEYS as u16;
                for i in 0..MIN_KEYS {
                    Self::set_key(right_internal, i, *tmp_keys.add(MIN_KEYS + 1 + i));
                    *(&raw mut (*right_internal).children as *mut *mut KnaMapTreeNodeBaseValueNodeValueNodePtrPair)
                        .add(i) =
                        *(tmp_children as *mut *mut KnaMapTreeNodeBaseValueNodeValueNodePtrPair).add(MIN_KEYS + 1 + i);
                }
                (*right_internal).children[4] = (*tmp_children)[9];
                pair::<*mut ValueNode, *mut ValueNode>::assign(&raw mut up_key, tmp_keys.add(MIN_KEYS));
                up_child = right_internal as *mut KnaMapTreeNodeBaseValueNodeValueNodePtrPair;
            }
            d -= 1;
        }
        check_lt!(depth.wrapping_add(1));
        let new_root = Self::alloc_internal(this);
        (*new_root).base.num_keys = 1;
        Self::set_key(new_root, 0, up_key);
        (*new_root).children[0] = (*this).root;
        (*new_root).children[1] = up_child;
        (*this).root = new_root as *mut KnaMapTreeNodeBaseValueNodeValueNodePtrPair;
        pair::with_u1(inserted_ptr, true)
    }
}

impl KnaMapValueNodePtrValueNodePtrTuple {
    #[inline]
    pub unsafe fn remap_keys_with_combine<const N: bool, T: Copy>(
        this: *mut Self,
        remap_key: *mut KnownNodeAspectsRemapPropertyAndContextNodesClosureRef<N, *mut T>,
        combine: *mut KnaMapRemapKeysClosure<
            tuple_2<*mut ValueNode, i32>,
            KnownNodeAspectsRemapPropertyAndContextNodesClosureRef<N, *mut T>,
        >,
    ) where
        T: maglev_known_node_aspects::Call_2,
    {
        if (*this).root.is_null() {
            return;
        }
        let mut any_changed = false;
        let mut begin = Self::begin(this);
        let end = Self::end(this);
        while KnaMapConstIteratorValueNodePtrValueNodePtrTuple::ne(&raw const begin, &raw const end) {
            let parts = KnaMapConstIteratorValueNodePtrValueNodePtrTuple::deref(&raw const begin);
            let k = &raw const (*parts).first;
            if !eq_i32(&KnownNodeAspectsRemapPropertyAndContextNodesClosureRef::<N, *mut T>::call(remap_key, k), k) {
                any_changed = true;
                break;
            }
            KnaMapConstIteratorValueNodePtrValueNodePtrTuple::inc(&raw mut begin);
        }
        if !any_changed {
            return;
        }
        rt::scoped!(Self, remapped = Self::new((*this).pool));
        let mut begin_2 = Self::begin(this);
        let end_2 = Self::end(this);
        while KnaMapConstIteratorValueNodePtrValueNodePtrTuple::ne(&raw const begin_2, &raw const end_2) {
            let parts = KnaMapConstIteratorValueNodePtrValueNodePtrTuple::deref(&raw const begin_2);
            let k = &raw const (*parts).first;
            let v = &raw const (*parts).second;
            let pair { first: it, second: inserted } = Self::try_emplace::<*const *mut ValueNode, *const *mut ValueNode>(
                &raw mut remapped,
                &KnownNodeAspectsRemapPropertyAndContextNodesClosureRef::<N, *mut T>::call(remap_key, k),
                v,
            );
            if !inserted {
                KnaMapRemapKeysClosure::<
                    tuple_2<*mut ValueNode, i32>,
                    KnownNodeAspectsRemapPropertyAndContextNodesClosureRef<N, *mut T>,
                >::call(combine, &raw mut (*it.arrow()).second, *v);
            }
            KnaMapConstIteratorValueNodePtrValueNodePtrTuple::inc(&raw mut begin_2);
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
        MergeFunc: maglev_known_node_aspects::Call_3,
    {
        if (*this).root.is_null() {
            return;
        }
        if (*rhs).root.is_null() {
            Self::clear(this);
            return;
        }
        if Self::is_shared_with(this, rhs)
            && Self::can_skip_shared_range::<KnaMapConstIteratorValueNodePtrValueNodePtrTuple, *mut MergeFunc, true>(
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
            tuple_2<*mut ValueNode, i32>,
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
            tuple_2<*mut ValueNode, i32>,
            *mut ValueNode,
            8,
            MergeFunc,
            NeverKeepLhsOnly,
            KnaMapLeafNodeValueNodeValueNodePtrTuple,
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
            let mut leaf = (*this).root as *mut KnaMapLeafNodeValueNodeValueNodePtrTuple;
            let old_count = (*leaf).base.num_keys as usize;
            let write_idx = KnaMapDestructivelyMergeWithClosure::<
                tuple_2<*mut ValueNode, i32>,
                *mut ValueNode,
                8,
                MergeFunc,
                NeverKeepLhsOnly,
                KnaMapLeafNodeValueNodeValueNodePtrTuple,
                MergeFunc,
                NeverKeepLhsOnly,
                9,
            >::call_4::<
                KnaMapDestructivelyMergeWithClosure_3<
                    tuple_2<*mut ValueNode, i32>,
                    *mut ValueNode,
                    8,
                    MergeFunc,
                    NeverKeepLhsOnly,
                >,
            >(
                &raw const process_leaf,
                &raw mut leaf,
                (*leaf).base.ref_count == 1,
                &mut KnaMapDestructivelyMergeWithClosure_3::<
                    tuple_2<*mut ValueNode, i32>,
                    *mut ValueNode,
                    8,
                    MergeFunc,
                    NeverKeepLhsOnly,
                    Self,
                > {
                    this_: this,
                    _of: std::marker::PhantomData,
                },
            );
            if write_idx == old_count {
                return;
            }
            if write_idx == 0 {
                Self::release(this, (*this).root);
                (*this).root = std::ptr::null_mut::<KnaMapTreeNodeBaseValueNodeValueNodePtrTuple>();
                (*this).size = 0;
                return;
            }
            (*leaf).base.num_keys = write_idx as u16;
            (*this).size = write_idx as u32;
            return;
        }
        rt::object!(
            SmallVector<*mut KnaMapLeafNodeValueNodeValueNodePtrTuple, 64>,
            old_leaves = <SmallVector<*mut KnaMapLeafNodeValueNodeValueNodePtrTuple, 64>>::construct_7()
        );
        Self::collect_leaves((*this).root, old_leaves);
        rt::object!(
            SmallVector<*mut KnaMapLeafNodeValueNodeValueNodePtrTuple, 64>,
            out_leaves = <SmallVector<*mut KnaMapLeafNodeValueNodeValueNodePtrTuple, 64>>::construct_7()
        );
        let mut tree_detached = false;
        let mut leaf_idx: usize = 0;
        let mut ensure_detached = KnaMapDestructivelyMergeWithClosure_5::<
            tuple_2<*mut ValueNode, i32>,
            *mut ValueNode,
            8,
            MergeFunc,
            NeverKeepLhsOnly,
            KnaMapLeafNodeValueNodeValueNodePtrTuple,
            Self,
        > {
            tree_detached: &raw mut tree_detached,
            old_leaves,
            this_: this,
            out_leaves,
            leaf_idx: &raw mut leaf_idx,
            _of: std::marker::PhantomData,
        };
        let mut new_total_size: usize = 0;
        while leaf_idx < <SmallVector<*mut KnaMapLeafNodeValueNodeValueNodePtrTuple, 64>>::size(old_leaves) {
            'next: {
                let mut leaf =
                    *<SmallVector<*mut KnaMapLeafNodeValueNodeValueNodePtrTuple, 64>>::index(old_leaves, leaf_idx);
                let old_count = (*leaf).base.num_keys as usize;
                let first_k = KnaMapLeafNodeValueNodeValueNodePtrTuple::key(leaf, 0);
                while KnaMapConstIteratorValueNodePtrValueNodePtrTuple::ne(&raw const rhs_it, &raw const rhs_end)
                    && lt_strong_ordering_2(
                        cmp_value_node(
                            &raw const (*KnaMapConstIteratorValueNodePtrValueNodePtrTuple::arrow(&raw const rhs_it))
                                .first,
                            first_k,
                        ),
                        CmpUnspecifiedParam { _empty: 0 },
                    )
                {
                    KnaMapConstIteratorValueNodePtrValueNodePtrTuple::inc(&raw mut rhs_it);
                }
                if KnaMapConstIteratorValueNodePtrValueNodePtrTuple::ne(&raw const rhs_it, &raw const rhs_end)
                    && KnaMapConstIteratorValueNodePtrValueNodePtrTuple::current_leaf(&raw const rhs_it)
                        == leaf as *const KnaMapLeafNodeValueNodeValueNodePtrTuple
                    && Self::can_skip_shared_range::<*mut PairValueNodePtrTuple, *mut MergeFunc, true>(
                        KnaMapLeafNodeValueNodeValueNodePtrTuple::entries(leaf),
                        KnaMapLeafNodeValueNodeValueNodePtrTuple::entries(leaf).add(old_count),
                        merge,
                    )
                {
                    KnaMapConstIteratorValueNodePtrValueNodePtrTuple::skip_current_leaf(&raw mut rhs_it);
                    new_total_size = new_total_size.wrapping_add(old_count);
                    if tree_detached {
                        Self::append_or_coalesce_leaf_3(this, out_leaves, leaf);
                    }
                    break 'next;
                }
                let write_idx = KnaMapDestructivelyMergeWithClosure::<
                    tuple_2<*mut ValueNode, i32>,
                    *mut ValueNode,
                    8,
                    MergeFunc,
                    NeverKeepLhsOnly,
                    KnaMapLeafNodeValueNodeValueNodePtrTuple,
                    MergeFunc,
                    NeverKeepLhsOnly,
                    9,
                >::call_4::<
                    KnaMapDestructivelyMergeWithClosure_4<
                        tuple_2<*mut ValueNode, i32>,
                        *mut ValueNode,
                        8,
                        MergeFunc,
                        NeverKeepLhsOnly,
                    >,
                >(
                    &raw const process_leaf,
                    &raw mut leaf,
                    tree_detached && (*leaf).base.ref_count == 1,
                    &mut KnaMapDestructivelyMergeWithClosure_4::<
                        tuple_2<*mut ValueNode, i32>,
                        *mut ValueNode,
                        8,
                        MergeFunc,
                        NeverKeepLhsOnly,
                        KnaMapLeafNodeValueNodeValueNodePtrTuple,
                        Self,
                    > {
                        ensure_detached: &raw mut ensure_detached,
                        this_: this,
                        _of: std::marker::PhantomData,
                    },
                );
                if write_idx == 0 {
                    <KnaMapDestructivelyMergeWithClosure_5<
                        tuple_2<*mut ValueNode, i32>,
                        *mut ValueNode,
                        8,
                        MergeFunc,
                        NeverKeepLhsOnly,
                    >>::call(&raw const ensure_detached);
                    Self::release(this, leaf as *mut KnaMapTreeNodeBaseValueNodeValueNodePtrTuple);
                    break 'next;
                }
                if write_idx < old_count {
                    (*leaf).base.num_keys = write_idx as u16;
                }
                new_total_size = new_total_size.wrapping_add(write_idx);
                if tree_detached {
                    Self::append_or_coalesce_leaf_3(this, out_leaves, leaf);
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

impl KnaMapValueNodePtrValueNodePtr {
    #[inline]
    pub unsafe fn remap_keys_with_combine<T: Copy>(
        this: *mut Self,
        remap_key: *mut T,
        combine: *mut KnaMapRemapKeysClosure<*mut ValueNode, *mut T>,
    ) where
        T: maglev_known_node_aspects::Call_2,
    {
        if (*this).root.is_null() {
            return;
        }
        let mut any_changed = false;
        let mut begin = Self::begin(this);
        let end = Self::end(this);
        while KnaMapConstIteratorValueNodePtrValueNodePtr::ne(&raw const begin, &raw const end) {
            let parts = KnaMapConstIteratorValueNodePtrValueNodePtr::deref(&raw const begin);
            let k = &raw const (*parts).first;
            if <T as maglev_known_node_aspects::Call_2>::call(remap_key, *k) != *k {
                any_changed = true;
                break;
            }
            KnaMapConstIteratorValueNodePtrValueNodePtr::inc(&raw mut begin);
        }
        if !any_changed {
            return;
        }
        rt::scoped!(Self, remapped = Self::new((*this).pool));
        let mut begin_2 = Self::begin(this);
        let end_2 = Self::end(this);
        while KnaMapConstIteratorValueNodePtrValueNodePtr::ne(&raw const begin_2, &raw const end_2) {
            let parts = KnaMapConstIteratorValueNodePtrValueNodePtr::deref(&raw const begin_2);
            let k = &raw const (*parts).first;
            let v = &raw const (*parts).second;
            let PairKnaMapIterator_5 { first: it, second: inserted } =
                Self::try_emplace::<*const *mut ValueNode, *const *mut ValueNode>(
                    &raw mut remapped,
                    &<T as maglev_known_node_aspects::Call_2>::call(remap_key, *k),
                    v,
                );
            if !inserted {
                KnaMapRemapKeysClosure::<*mut ValueNode, *mut T>::call(combine, &raw mut (*it.arrow()).second, *v);
            }
            KnaMapConstIteratorValueNodePtrValueNodePtr::inc(&raw mut begin_2);
        }
        Self::assign_move(this, &raw mut remapped);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct KnaMapRemapKeysClosure<Key, RemapKeyFn> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<(Key, RemapKeyFn)>,
}

impl<Key: Copy, RemapKeyFn: Copy> KnaMapRemapKeysClosure<Key, RemapKeyFn> {
    #[inline]
    pub unsafe fn call(this: *const Self, dst: *mut *mut ValueNode, src: *mut ValueNode) { *dst = src; }
}

impl KnaMapValueNodePtrKnaMap {
    #[inline]
    pub unsafe fn erase_if_2<Pred: Copy>(this: *mut Self, pred: *mut Pred) -> usize
    where
        Pred: Call_5<PropertyKey, KnaMapValueNodePtrValueNodePtr>,
    {
        if (*this).root.is_null() {
            return 0;
        }
        let process_leaf = KnaMapEraseIfClosure::<PropertyKey, KnaMapValueNodePtrValueNodePtr, 8, Pred> {
            pred,
            _of: std::marker::PhantomData,
        };
        if (*(*this).root).is_leaf {
            let mut leaf = (*this).root as *mut KnaMapLeafNode<PropertyKey, KnaMapValueNodePtrValueNodePtr>;
            let old_count = (*leaf).base.num_keys as usize;
            let write_idx = KnaMapEraseIfClosure::<PropertyKey, KnaMapValueNodePtrValueNodePtr, 8, Pred>::call_8::<
                KnaMapEraseIfClosure_2<PropertyKey, KnaMapValueNodePtrValueNodePtr, 8, Pred>,
            >(
                &raw const process_leaf,
                &raw mut leaf,
                (*leaf).base.ref_count == 1,
                &mut KnaMapEraseIfClosure_2::<PropertyKey, KnaMapValueNodePtrValueNodePtr, 8, Pred, Self> {
                    this_: this,
                    _of: std::marker::PhantomData,
                },
            );
            let erased = old_count.wrapping_sub(write_idx);
            if erased == 0 {
                return 0;
            }
            if write_idx == 0 {
                Self::release_2(this, (*this).root);
                (*this).root = std::ptr::null_mut::<KnaMapTreeNodeBase<PropertyKey, KnaMapValueNodePtrValueNodePtr>>();
                (*this).size = 0;
                return erased;
            }
            for i in write_idx..old_count {
                pair::<PropertyKey, KnaMapValueNodePtrValueNodePtr>::destroy::<(), 0>(
                    <KnaMapLeafNode<PropertyKey, KnaMapValueNodePtrValueNodePtr>>::entries(leaf).add(i),
                );
            }
            (*leaf).base.num_keys = write_idx as u16;
            (*this).size = (*this).size.wrapping_sub(erased as u32);
            return erased;
        }
        rt::object!(old_leaves = SmallVectorLeafNode_3::construct_7());
        Self::collect_leaves((*this).root, old_leaves);
        rt::object!(out_leaves = SmallVectorLeafNode_3::construct_7());
        let mut tree_detached = false;
        let mut leaf_idx: usize = 0;
        // Transfers ownership of all leaves from the internal tree to `old_leaves`
        // on the first mutation/erasure: increments each leaf's ref_count before
        // releasing `root` (which drops the internal nodes' references), so leaves
        // exclusively owned by `*this` end up with `ref_count == 1`.
        let mut ensure_detached = KnaMapEraseIfClosure_4::<
            PropertyKey,
            KnaMapValueNodePtrValueNodePtr,
            8,
            Pred,
            KnaMapLeafNode<PropertyKey, KnaMapValueNodePtrValueNodePtr>,
            Self,
        > {
            tree_detached: &raw mut tree_detached,
            old_leaves,
            this_: this,
            out_leaves,
            leaf_idx: &raw mut leaf_idx,
            _of: std::marker::PhantomData,
        };
        let old_total_size = (*this).size as usize;
        let mut new_total_size: usize = 0;
        while leaf_idx < SmallVectorLeafNode_3::size(old_leaves) {
            'next: {
                let mut leaf = *SmallVectorLeafNode_3::index(old_leaves, leaf_idx);
                let old_count = (*leaf).base.num_keys as usize;
                let write_idx = KnaMapEraseIfClosure::<PropertyKey, KnaMapValueNodePtrValueNodePtr, 8, Pred>::call_8::<
                    KnaMapEraseIfClosure_3<PropertyKey, KnaMapValueNodePtrValueNodePtr, 8, Pred>,
                >(
                    &raw const process_leaf,
                    &raw mut leaf,
                    tree_detached && (*leaf).base.ref_count == 1,
                    &mut KnaMapEraseIfClosure_3::<
                        PropertyKey,
                        KnaMapValueNodePtrValueNodePtr,
                        8,
                        Pred,
                        KnaMapLeafNode<PropertyKey, KnaMapValueNodePtrValueNodePtr>,
                        Self,
                    > {
                        ensure_detached: &raw mut ensure_detached,
                        this_: this,
                        _of: std::marker::PhantomData,
                    },
                );
                if write_idx == 0 {
                    <KnaMapEraseIfClosure_4<PropertyKey, KnaMapValueNodePtrValueNodePtr, 8, Pred>>::call(
                        &raw const ensure_detached,
                    );
                    Self::release_2(this, leaf as *mut KnaMapTreeNodeBase<PropertyKey, KnaMapValueNodePtrValueNodePtr>);
                    break 'next;
                }
                if write_idx < old_count {
                    for i in write_idx..old_count {
                        pair::<PropertyKey, KnaMapValueNodePtrValueNodePtr>::destroy::<(), 0>(
                            <KnaMapLeafNode<PropertyKey, KnaMapValueNodePtrValueNodePtr>>::entries(leaf).add(i),
                        );
                    }
                    (*leaf).base.num_keys = write_idx as u16;
                }
                new_total_size = new_total_size.wrapping_add(write_idx);
                if tree_detached {
                    Self::append_or_coalesce_leaf_2::<{ MIN_KEYS }>(this, out_leaves, leaf);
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
    pub unsafe fn destructively_merge_with_property_key_kna_map<T: Copy>(
        this: *mut Self,
        rhs: *const Self,
        merge: *mut T,
        keep_lhs_only: *mut NeverKeepLhsOnly,
    ) where
        T: maglev_known_node_aspects::Call<
                PropertyKey,
                *mut KnaMapValueNodePtrValueNodePtr,
                *const KnaMapValueNodePtrValueNodePtr,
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
            KnaMapValueNodePtrValueNodePtr,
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
            KnaMapValueNodePtrValueNodePtr,
            8,
            *mut T,
            NeverKeepLhsOnly,
            KnaMapLeafNode<PropertyKey, KnaMapValueNodePtrValueNodePtr>,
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
            let mut leaf = (*this).root as *mut KnaMapLeafNode<PropertyKey, KnaMapValueNodePtrValueNodePtr>;
            let old_count = (*leaf).base.num_keys as usize;
            let write_idx = KnaMapDestructivelyMergeWithClosure::<
                PropertyKey,
                KnaMapValueNodePtrValueNodePtr,
                8,
                *mut T,
                NeverKeepLhsOnly,
                KnaMapLeafNode<PropertyKey, KnaMapValueNodePtrValueNodePtr>,
                T,
                NeverKeepLhsOnly,
                9,
            >::call_6::<
                KnaMapDestructivelyMergeWithClosure_3<
                    PropertyKey,
                    KnaMapValueNodePtrValueNodePtr,
                    8,
                    *mut T,
                    NeverKeepLhsOnly,
                >,
            >(
                &raw const process_leaf,
                &raw mut leaf,
                (*leaf).base.ref_count == 1,
                &mut KnaMapDestructivelyMergeWithClosure_3::<
                    PropertyKey,
                    KnaMapValueNodePtrValueNodePtr,
                    8,
                    *mut T,
                    NeverKeepLhsOnly,
                    Self,
                > {
                    this_: this,
                    _of: std::marker::PhantomData,
                },
            );
            if write_idx == old_count {
                return;
            }
            if write_idx == 0 {
                Self::release_2(this, (*this).root);
                (*this).root = std::ptr::null_mut::<KnaMapTreeNodeBase<PropertyKey, KnaMapValueNodePtrValueNodePtr>>();
                (*this).size = 0;
                return;
            }
            for i in write_idx..old_count {
                pair::<PropertyKey, KnaMapValueNodePtrValueNodePtr>::destroy::<(), 0>(
                    <KnaMapLeafNode<PropertyKey, KnaMapValueNodePtrValueNodePtr>>::entries(leaf).add(i),
                );
            }
            (*leaf).base.num_keys = write_idx as u16;
            (*this).size = write_idx as u32;
            return;
        }
        rt::object!(old_leaves = SmallVectorLeafNode_3::construct_7());
        Self::collect_leaves((*this).root, old_leaves);
        rt::object!(out_leaves = SmallVectorLeafNode_3::construct_7());
        let mut tree_detached = false;
        let mut leaf_idx: usize = 0;
        let mut ensure_detached = KnaMapDestructivelyMergeWithClosure_5::<
            PropertyKey,
            KnaMapValueNodePtrValueNodePtr,
            8,
            *mut T,
            NeverKeepLhsOnly,
            KnaMapLeafNode<PropertyKey, KnaMapValueNodePtrValueNodePtr>,
            Self,
        > {
            tree_detached: &raw mut tree_detached,
            old_leaves,
            this_: this,
            out_leaves,
            leaf_idx: &raw mut leaf_idx,
            _of: std::marker::PhantomData,
        };
        let mut new_total_size: usize = 0;
        while leaf_idx < SmallVectorLeafNode_3::size(old_leaves) {
            'next: {
                let mut leaf = *SmallVectorLeafNode_3::index(old_leaves, leaf_idx);
                let old_count = (*leaf).base.num_keys as usize;
                let first_k = <KnaMapLeafNode<PropertyKey, KnaMapValueNodePtrValueNodePtr>>::key(leaf, 0);
                while KnaMapConstIteratorValueNodePtrKnaMap::ne(&raw const rhs_it, &raw const rhs_end)
                    && (*KnaMapConstIteratorValueNodePtrKnaMap::arrow(&raw const rhs_it)).first.lt(*first_k)
                {
                    KnaMapConstIteratorValueNodePtrKnaMap::inc(&raw mut rhs_it);
                }
                if KnaMapConstIteratorValueNodePtrKnaMap::ne(&raw const rhs_it, &raw const rhs_end)
                    && KnaMapConstIteratorValueNodePtrKnaMap::current_leaf(&raw const rhs_it)
                        == leaf as *const KnaMapLeafNode<PropertyKey, KnaMapValueNodePtrValueNodePtr>
                    && Self::can_skip_shared_range_pair_ptr::<T>(
                        <KnaMapLeafNode<PropertyKey, KnaMapValueNodePtrValueNodePtr>>::entries(leaf),
                        <KnaMapLeafNode<PropertyKey, KnaMapValueNodePtrValueNodePtr>>::entries(leaf).add(old_count),
                        merge,
                    )
                {
                    KnaMapConstIteratorValueNodePtrKnaMap::skip_current_leaf(&raw mut rhs_it);
                    new_total_size = new_total_size.wrapping_add(old_count);
                    if tree_detached {
                        Self::append_or_coalesce_leaf_2::<{ MIN_KEYS }>(this, out_leaves, leaf);
                    }
                    break 'next;
                }
                let write_idx = KnaMapDestructivelyMergeWithClosure::<
                    PropertyKey,
                    KnaMapValueNodePtrValueNodePtr,
                    8,
                    *mut T,
                    NeverKeepLhsOnly,
                    KnaMapLeafNode<PropertyKey, KnaMapValueNodePtrValueNodePtr>,
                    T,
                    NeverKeepLhsOnly,
                    9,
                >::call_6::<
                    KnaMapDestructivelyMergeWithClosure_4<
                        PropertyKey,
                        KnaMapValueNodePtrValueNodePtr,
                        8,
                        *mut T,
                        NeverKeepLhsOnly,
                    >,
                >(
                    &raw const process_leaf,
                    &raw mut leaf,
                    tree_detached && (*leaf).base.ref_count == 1,
                    &mut KnaMapDestructivelyMergeWithClosure_4::<
                        PropertyKey,
                        KnaMapValueNodePtrValueNodePtr,
                        8,
                        *mut T,
                        NeverKeepLhsOnly,
                        KnaMapLeafNode<PropertyKey, KnaMapValueNodePtrValueNodePtr>,
                        Self,
                    > {
                        ensure_detached: &raw mut ensure_detached,
                        this_: this,
                        _of: std::marker::PhantomData,
                    },
                );
                if write_idx == 0 {
                    <KnaMapDestructivelyMergeWithClosure_5<
                        PropertyKey,
                        KnaMapValueNodePtrValueNodePtr,
                        8,
                        *mut T,
                        NeverKeepLhsOnly,
                    >>::call(&raw const ensure_detached);
                    Self::release_2(this, leaf as *mut KnaMapTreeNodeBase<PropertyKey, KnaMapValueNodePtrValueNodePtr>);
                    break 'next;
                }
                if write_idx < old_count {
                    for i in write_idx..old_count {
                        pair::<PropertyKey, KnaMapValueNodePtrValueNodePtr>::destroy::<(), 0>(
                            <KnaMapLeafNode<PropertyKey, KnaMapValueNodePtrValueNodePtr>>::entries(leaf).add(i),
                        );
                    }
                    (*leaf).base.num_keys = write_idx as u16;
                }
                new_total_size = new_total_size.wrapping_add(write_idx);
                if tree_detached {
                    Self::append_or_coalesce_leaf_2::<{ MIN_KEYS }>(this, out_leaves, leaf);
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
    pub unsafe fn mutate_values_rec_remap_property_and_context_nodes_closure_2<MutateFn: Copy>(
        this: *mut Self,
        curr: *mut KnaMapTreeNodeBase<PropertyKey, KnaMapValueNodePtrValueNodePtr>,
        path: *mut KnaMapPathEntryValueNodePtrKnaMap,
        depth: usize,
        mut path_unshared: bool,
        fn_: *mut MutateFn,
    ) where
        MutateFn: maglev_known_node_aspects::Call_7,
    {
        if (*curr).is_leaf {
            let mut leaf = curr as *mut KnaMapLeafNode<PropertyKey, KnaMapValueNodePtrValueNodePtr>;
            let mut unshared = path_unshared && (*leaf).base.ref_count == 1;
            let mut i: usize = 0;
            let n = (*leaf).base.num_keys as usize;
            while i < n {
                'next: {
                    if !unshared {
                        rt::scoped!(
                            KnaMapValueNodePtrValueNodePtr,
                            temp_val = KnaMapValueNodePtrValueNodePtr::new_copy(<KnaMapLeafNode<
                                PropertyKey,
                                KnaMapValueNodePtrValueNodePtr,
                            >>::value(
                                leaf, i
                            ))
                        );
                        <MutateFn as maglev_known_node_aspects::Call_7>::call(
                            fn_,
                            *<KnaMapLeafNode<PropertyKey, KnaMapValueNodePtrValueNodePtr>>::key(leaf, i),
                            &raw mut temp_val,
                        );
                        if Self::value_equals_kna_map(
                            &raw const temp_val,
                            <KnaMapLeafNode<PropertyKey, KnaMapValueNodePtrValueNodePtr>>::value(leaf, i),
                        ) {
                            break 'next;
                        }
                        leaf = Self::unshare_path_to_leaf(this, path, depth, leaf);
                        unshared = true;
                        KnaMapValueNodePtrValueNodePtr::assign_move(
                            <KnaMapLeafNode<PropertyKey, KnaMapValueNodePtrValueNodePtr>>::value(leaf, i),
                            &raw mut temp_val,
                        );
                        break 'next;
                    }
                    <MutateFn as maglev_known_node_aspects::Call_7>::call(
                        fn_,
                        *<KnaMapLeafNode<PropertyKey, KnaMapValueNodePtrValueNodePtr>>::key(leaf, i),
                        <KnaMapLeafNode<PropertyKey, KnaMapValueNodePtrValueNodePtr>>::value(leaf, i),
                    );
                }
                i += 1;
            }
            return;
        }
        let mut internal = curr as *mut KnaMapInternalNodeValueNodePtrKnaMap;
        let count = (*internal).base.num_keys as usize;
        let mut i: usize = 0;
        while i <= count {
            *path.add(depth) = KnaMapPathEntryValueNodePtrKnaMap {
                parent: internal,
                child_idx: i as u16,
                _of: std::marker::PhantomData,
            };
            Self::mutate_values_rec_remap_property_and_context_nodes_closure_2::<MutateFn>(
                this,
                *(&raw mut (*internal).children
                    as *mut *mut KnaMapTreeNodeBase<PropertyKey, KnaMapValueNodePtrValueNodePtr>)
                    .add(i),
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
    pub _of: std::marker::PhantomData<(Key, Value)>,
}

impl<const MAX_KEYS: usize> KnaMapEraseIfClosure<i32, i32, MAX_KEYS, KnaMapEraseClosure<i32, i32, MAX_KEYS>> {
    #[inline]
    pub unsafe fn call_2<unshare_fn_auto: Copy>(
        this: *const Self,
        leaf: *mut *mut KnaMapLeafNode_2<i32, i32, MAX_KEYS>,
        mut unshared: bool,
        unshare_fn: *mut unshare_fn_auto,
    ) -> usize
    where
        unshare_fn_auto: Call_4<MAX_KEYS>,
    {
        let old_count = (**leaf).base.num_keys as usize;
        let mut write_idx: usize = 0;
        for i in 0..old_count {
            if !unshared {
                if KnaMapEraseClosure::<i32, i32, MAX_KEYS>::call(
                    (*this).pred,
                    *KnaMapLeafNode_2::<i32, i32, MAX_KEYS>::key(*leaf, i),
                    KnaMapLeafNode_2::<i32, i32, MAX_KEYS>::value(*leaf, i),
                ) {
                    continue;
                }
                if write_idx == i {
                    write_idx += 1;
                    continue;
                }
                <unshare_fn_auto as Call_4<MAX_KEYS>>::call(unshare_fn, leaf);
                unshared = true;
                pair::<i32, i32>::assign_move(
                    KnaMapLeafNode_2::<i32, i32, MAX_KEYS>::entries(*leaf).add(write_idx),
                    KnaMapLeafNode_2::<i32, i32, MAX_KEYS>::entries(*leaf).add(i),
                );
                write_idx = write_idx.wrapping_add(1);
                continue;
            }
            if !KnaMapEraseClosure::<i32, i32, MAX_KEYS>::call(
                (*this).pred,
                *KnaMapLeafNode_2::<i32, i32, MAX_KEYS>::key(*leaf, i),
                KnaMapLeafNode_2::<i32, i32, MAX_KEYS>::value(*leaf, i),
            ) {
                if write_idx != i {
                    pair::<i32, i32>::assign_move(
                        KnaMapLeafNode_2::<i32, i32, MAX_KEYS>::entries(*leaf).add(write_idx),
                        KnaMapLeafNode_2::<i32, i32, MAX_KEYS>::entries(*leaf).add(i),
                    );
                }
                write_idx = write_idx.wrapping_add(1);
            }
        }
        if !unshared && write_idx > 0 && write_idx < old_count {
            <unshare_fn_auto as Call_4<MAX_KEYS>>::call(unshare_fn, leaf);
        }
        write_idx
    }
}

impl<const MAX_KEYS: usize, Pred: Copy> KnaMapEraseIfClosure<i32, i32, MAX_KEYS, Pred> {
    #[inline]
    pub unsafe fn call_3<unshare_fn_auto: Copy, const N: usize>(
        this: *const Self,
        leaf: *mut *mut KnaMapLeafNode_2<i32, i32, MAX_KEYS>,
        mut unshared: bool,
        unshare_fn: *mut unshare_fn_auto,
    ) -> usize
    where
        Pred: Call_5<*const i32, i32>,
        unshare_fn_auto: Call_4<MAX_KEYS>,
    {
        let old_count = (**leaf).base.num_keys as usize;
        let mut write_idx: usize = 0;
        for i in 0..old_count {
            if !unshared {
                let mut temp_val = *KnaMapLeafNode_2::<i32, i32, MAX_KEYS>::value(*leaf, i);
                if <Pred as Call_5<*const i32, i32>>::call(
                    (*this).pred,
                    KnaMapLeafNode_2::<i32, i32, MAX_KEYS>::key(*leaf, i),
                    &raw mut temp_val,
                ) {
                    continue;
                }
                if write_idx == i
                    && KnaMap_2::<i32, i32, MAX_KEYS, N>::value_equals(
                        temp_val,
                        *KnaMapLeafNode_2::<i32, i32, MAX_KEYS>::value(*leaf, i),
                    )
                {
                    write_idx += 1;
                    continue;
                }
                <unshare_fn_auto as Call_4<MAX_KEYS>>::call(unshare_fn, leaf);
                unshared = true;
                if write_idx != i {
                    (*KnaMapLeafNode_2::<i32, i32, MAX_KEYS>::entries(*leaf).add(write_idx)).first =
                        *KnaMapLeafNode_2::<i32, i32, MAX_KEYS>::key(*leaf, i);
                }
                *KnaMapLeafNode_2::<i32, i32, MAX_KEYS>::value(*leaf, {
                    let v = write_idx;
                    write_idx = v.wrapping_add(1);
                    v
                }) = temp_val;
                continue;
            }
            if !<Pred as Call_5<*const i32, i32>>::call(
                (*this).pred,
                KnaMapLeafNode_2::<i32, i32, MAX_KEYS>::key(*leaf, i),
                KnaMapLeafNode_2::<i32, i32, MAX_KEYS>::value(*leaf, i),
            ) {
                if write_idx != i {
                    pair::<i32, i32>::assign_move(
                        KnaMapLeafNode_2::<i32, i32, MAX_KEYS>::entries(*leaf).add(write_idx),
                        KnaMapLeafNode_2::<i32, i32, MAX_KEYS>::entries(*leaf).add(i),
                    );
                }
                write_idx = write_idx.wrapping_add(1);
            }
        }
        if !unshared && write_idx > 0 && write_idx < old_count {
            <unshare_fn_auto as Call_4<MAX_KEYS>>::call(unshare_fn, leaf);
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
    pub unsafe fn call_4<unshare_fn_auto: Copy>(
        this: *const Self,
        leaf: *mut *mut KnaMapLeafNode_2<i32, i32, MAX_KEYS>,
        mut unshared: bool,
        unshare_fn: *mut unshare_fn_auto,
    ) -> usize
    where
        unshare_fn_auto: Call_4<MAX_KEYS>,
    {
        let old_count = (**leaf).base.num_keys as usize;
        let mut write_idx: usize = 0;
        for i in 0..old_count {
            if !unshared {
                let mut temp_val = *KnaMapLeafNode_2::<i32, i32, MAX_KEYS>::value(*leaf, i);
                if KnaMapTestRunRandomizedDifferentialAgainstStdMapClosure_4::<KnaMap_2<i32, i32, MAX_KEYS, N>>::call(
                    (*this).pred,
                    *KnaMapLeafNode_2::<i32, i32, MAX_KEYS>::key(*leaf, i),
                    &raw mut temp_val,
                ) {
                    continue;
                }
                if write_idx == i
                    && KnaMap_2::<i32, i32, MAX_KEYS, N>::value_equals(
                        temp_val,
                        *KnaMapLeafNode_2::<i32, i32, MAX_KEYS>::value(*leaf, i),
                    )
                {
                    write_idx += 1;
                    continue;
                }
                <unshare_fn_auto as Call_4<MAX_KEYS>>::call(unshare_fn, leaf);
                unshared = true;
                if write_idx != i {
                    (*KnaMapLeafNode_2::<i32, i32, MAX_KEYS>::entries(*leaf).add(write_idx)).first =
                        *KnaMapLeafNode_2::<i32, i32, MAX_KEYS>::key(*leaf, i);
                }
                *KnaMapLeafNode_2::<i32, i32, MAX_KEYS>::value(*leaf, {
                    let v = write_idx;
                    write_idx = v.wrapping_add(1);
                    v
                }) = temp_val;
                continue;
            }
            if !KnaMapTestRunRandomizedDifferentialAgainstStdMapClosure_4::<KnaMap_2<i32, i32, MAX_KEYS, N>>::call(
                (*this).pred,
                *KnaMapLeafNode_2::<i32, i32, MAX_KEYS>::key(*leaf, i),
                KnaMapLeafNode_2::<i32, i32, MAX_KEYS>::value(*leaf, i),
            ) {
                if write_idx != i {
                    pair::<i32, i32>::assign_move(
                        KnaMapLeafNode_2::<i32, i32, MAX_KEYS>::entries(*leaf).add(write_idx),
                        KnaMapLeafNode_2::<i32, i32, MAX_KEYS>::entries(*leaf).add(i),
                    );
                }
                write_idx = write_idx.wrapping_add(1);
            }
        }
        if !unshared && write_idx > 0 && write_idx < old_count {
            <unshare_fn_auto as Call_4<MAX_KEYS>>::call(unshare_fn, leaf);
        }
        write_idx
    }
}

#[cfg(feature = "unittests")]
impl KnaMapEraseIfClosureTestBodyClosure {
    #[inline]
    pub unsafe fn call_5<unshare_fn_auto: Copy>(
        this: *const Self,
        leaf: *mut *mut KnaMapLeafNodeI32,
        mut unshared: bool,
        unshare_fn: *mut unshare_fn_auto,
    ) -> usize
    where
        unshare_fn_auto: Call_4<4>,
    {
        let old_count = (**leaf).base.num_keys as usize;
        let mut write_idx: usize = 0;
        for i in 0..old_count {
            if !unshared {
                if KnaMapTestCopyOnWriteAndPoolFreelistReuseTestTestBodyClosure::call(
                    (*this).pred,
                    KnaMapLeafNodeI32::key(*leaf, i),
                    KnaMapLeafNodeI32::value(*leaf, i),
                ) {
                    continue;
                }
                if write_idx == i {
                    write_idx += 1;
                    continue;
                }
                <unshare_fn_auto as Call_4<4>>::call(unshare_fn, leaf);
                unshared = true;
                pair::<i32, i32>::assign_move(
                    KnaMapLeafNodeI32::entries(*leaf).add(write_idx),
                    KnaMapLeafNodeI32::entries(*leaf).add(i),
                );
                write_idx = write_idx.wrapping_add(1);
                continue;
            }
            if !KnaMapTestCopyOnWriteAndPoolFreelistReuseTestTestBodyClosure::call(
                (*this).pred,
                KnaMapLeafNodeI32::key(*leaf, i),
                KnaMapLeafNodeI32::value(*leaf, i),
            ) {
                if write_idx != i {
                    pair::<i32, i32>::assign_move(
                        KnaMapLeafNodeI32::entries(*leaf).add(write_idx),
                        KnaMapLeafNodeI32::entries(*leaf).add(i),
                    );
                }
                write_idx = write_idx.wrapping_add(1);
            }
        }
        if !unshared && write_idx > 0 && write_idx < old_count {
            <unshare_fn_auto as Call_4<4>>::call(unshare_fn, leaf);
        }
        write_idx
    }
}

impl<Key: Copy, Pred: Copy> KnaMapEraseIfClosure<Key, *mut ValueNode, 8, Pred> {
    #[inline]
    pub unsafe fn call_6<unshare_fn_auto: Copy>(
        this: *const Self,
        leaf: *mut *mut KnaMapLeafNode<Key, *mut ValueNode>,
        mut unshared: bool,
        unshare_fn: *mut unshare_fn_auto,
    ) -> usize
    where
        Pred: maglev_known_node_aspects::Call_8<Key>,
        unshare_fn_auto: Call_2<Key, *mut ValueNode>,
        Key: AssignMove<*mut Key, (), ()>,
    {
        let old_count = (**leaf).base.num_keys as usize;
        let mut write_idx: usize = 0;
        for i in 0..old_count {
            if !unshared {
                if <Pred as maglev_known_node_aspects::Call_8<Key>>::call(
                    (*this).pred,
                    <KnaMapLeafNode<Key, *mut ValueNode>>::key(*leaf, i),
                    *<KnaMapLeafNode<Key, *mut ValueNode>>::value(*leaf, i),
                ) {
                    continue;
                }
                if write_idx == i {
                    write_idx += 1;
                    continue;
                }
                <unshare_fn_auto as Call_2<Key, *mut ValueNode>>::call(unshare_fn, leaf);
                unshared = true;
                pair::<Key, *mut ValueNode>::assign_move_pair_move_2(
                    <KnaMapLeafNode<Key, *mut ValueNode>>::entries(*leaf).add(write_idx),
                    <KnaMapLeafNode<Key, *mut ValueNode>>::entries(*leaf).add(i),
                );
                write_idx = write_idx.wrapping_add(1);
                continue;
            }
            if !<Pred as maglev_known_node_aspects::Call_8<Key>>::call(
                (*this).pred,
                <KnaMapLeafNode<Key, *mut ValueNode>>::key(*leaf, i),
                *<KnaMapLeafNode<Key, *mut ValueNode>>::value(*leaf, i),
            ) {
                if write_idx != i {
                    pair::<Key, *mut ValueNode>::assign_move_pair_move_2(
                        <KnaMapLeafNode<Key, *mut ValueNode>>::entries(*leaf).add(write_idx),
                        <KnaMapLeafNode<Key, *mut ValueNode>>::entries(*leaf).add(i),
                    );
                }
                write_idx = write_idx.wrapping_add(1);
            }
        }
        if !unshared && write_idx > 0 && write_idx < old_count {
            <unshare_fn_auto as Call_2<Key, *mut ValueNode>>::call(unshare_fn, leaf);
        }
        write_idx
    }
}

impl KnaMapEraseIfClosureEraseClosureValueNode {
    #[inline]
    pub unsafe fn call_5<unshare_fn_auto: Copy>(
        this: *const Self,
        leaf: *mut *mut KnaMapLeafNodeValueNodeValueNodePtrTuple,
        mut unshared: bool,
        unshare_fn: *mut unshare_fn_auto,
    ) -> usize
    where
        unshare_fn_auto: Call_2<tuple_2<*mut ValueNode, i32>, *mut ValueNode>,
    {
        let old_count = (**leaf).base.num_keys as usize;
        let mut write_idx: usize = 0;
        for i in 0..old_count {
            if !unshared {
                if KnaMapEraseClosureValueNode::call_value_node(
                    (*this).pred,
                    KnaMapLeafNodeValueNodeValueNodePtrTuple::key(*leaf, i),
                    KnaMapLeafNodeValueNodeValueNodePtrTuple::value(*leaf, i),
                ) {
                    continue;
                }
                if write_idx == i {
                    write_idx += 1;
                    continue;
                }
                <unshare_fn_auto as Call_2<tuple_2<*mut ValueNode, i32>, *mut ValueNode>>::call(unshare_fn, leaf);
                unshared = true;
                PairValueNodePtrTuple::assign_move_pair_move_2(
                    KnaMapLeafNodeValueNodeValueNodePtrTuple::entries(*leaf).add(write_idx),
                    KnaMapLeafNodeValueNodeValueNodePtrTuple::entries(*leaf).add(i),
                );
                write_idx = write_idx.wrapping_add(1);
                continue;
            }
            if !KnaMapEraseClosureValueNode::call_value_node(
                (*this).pred,
                KnaMapLeafNodeValueNodeValueNodePtrTuple::key(*leaf, i),
                KnaMapLeafNodeValueNodeValueNodePtrTuple::value(*leaf, i),
            ) {
                if write_idx != i {
                    PairValueNodePtrTuple::assign_move_pair_move_2(
                        KnaMapLeafNodeValueNodeValueNodePtrTuple::entries(*leaf).add(write_idx),
                        KnaMapLeafNodeValueNodeValueNodePtrTuple::entries(*leaf).add(i),
                    );
                }
                write_idx = write_idx.wrapping_add(1);
            }
        }
        if !unshared && write_idx > 0 && write_idx < old_count {
            <unshare_fn_auto as Call_2<tuple_2<*mut ValueNode, i32>, *mut ValueNode>>::call(unshare_fn, leaf);
        }
        write_idx
    }
}

impl<Key: Copy, Value: Copy, Pred: Copy> KnaMapEraseIfClosure<Key, Value, 8, Pred> {
    #[inline]
    pub unsafe fn call_7<unshare_fn_auto: Copy>(
        this: *const Self,
        leaf: *mut *mut KnaMapLeafNode<Key, Value>,
        mut unshared: bool,
        unshare_fn: *mut unshare_fn_auto,
    ) -> usize
    where
        Pred: Call_10<Key, Value>,
        unshare_fn_auto: Call_2<Key, Value>,
    {
        let old_count = (**leaf).base.num_keys as usize;
        let mut write_idx: usize = 0;
        for i in 0..old_count {
            if !unshared {
                if <Pred as Call_10<Key, Value>>::call(
                    (*this).pred,
                    *<KnaMapLeafNode<Key, Value>>::key(*leaf, i),
                    <KnaMapLeafNode<Key, Value>>::value(*leaf, i),
                ) {
                    continue;
                }
                if write_idx == i {
                    write_idx += 1;
                    continue;
                }
                <unshare_fn_auto as Call_2<Key, Value>>::call(unshare_fn, leaf);
                unshared = true;
                pair::<Key, Value>::assign_move(
                    <KnaMapLeafNode<Key, Value>>::entries(*leaf).add(write_idx),
                    <KnaMapLeafNode<Key, Value>>::entries(*leaf).add(i),
                );
                write_idx = write_idx.wrapping_add(1);
                continue;
            }
            if !<Pred as Call_10<Key, Value>>::call(
                (*this).pred,
                *<KnaMapLeafNode<Key, Value>>::key(*leaf, i),
                <KnaMapLeafNode<Key, Value>>::value(*leaf, i),
            ) {
                if write_idx != i {
                    pair::<Key, Value>::assign_move(
                        <KnaMapLeafNode<Key, Value>>::entries(*leaf).add(write_idx),
                        <KnaMapLeafNode<Key, Value>>::entries(*leaf).add(i),
                    );
                }
                write_idx = write_idx.wrapping_add(1);
            }
        }
        if !unshared && write_idx > 0 && write_idx < old_count {
            <unshare_fn_auto as Call_2<Key, Value>>::call(unshare_fn, leaf);
        }
        write_idx
    }

    #[inline]
    pub unsafe fn call<unshare_fn_auto: Copy>(
        this: *const Self,
        leaf: *mut *mut KnaMapLeafNode<Key, Value>,
        mut unshared: bool,
        unshare_fn: *mut unshare_fn_auto,
    ) -> usize
    where
        Pred: maglev_known_node_aspects::Call_5<Key, Value>,
        unshare_fn_auto: Call_2<Key, Value>,
    {
        let old_count = (**leaf).base.num_keys as usize;
        let mut write_idx: usize = 0;
        for i in 0..old_count {
            if !unshared {
                if <Pred as maglev_known_node_aspects::Call_5<Key, Value>>::call(
                    (*this).pred,
                    *<KnaMapLeafNode<Key, Value>>::key(*leaf, i),
                    *<KnaMapLeafNode<Key, Value>>::value(*leaf, i),
                ) {
                    continue;
                }
                if write_idx == i {
                    write_idx += 1;
                    continue;
                }
                <unshare_fn_auto as Call_2<Key, Value>>::call(unshare_fn, leaf);
                unshared = true;
                pair::<Key, Value>::assign_move(
                    <KnaMapLeafNode<Key, Value>>::entries(*leaf).add(write_idx),
                    <KnaMapLeafNode<Key, Value>>::entries(*leaf).add(i),
                );
                write_idx = write_idx.wrapping_add(1);
                continue;
            }
            if !<Pred as maglev_known_node_aspects::Call_5<Key, Value>>::call(
                (*this).pred,
                *<KnaMapLeafNode<Key, Value>>::key(*leaf, i),
                *<KnaMapLeafNode<Key, Value>>::value(*leaf, i),
            ) {
                if write_idx != i {
                    pair::<Key, Value>::assign_move(
                        <KnaMapLeafNode<Key, Value>>::entries(*leaf).add(write_idx),
                        <KnaMapLeafNode<Key, Value>>::entries(*leaf).add(i),
                    );
                }
                write_idx = write_idx.wrapping_add(1);
            }
        }
        if !unshared && write_idx > 0 && write_idx < old_count {
            <unshare_fn_auto as Call_2<Key, Value>>::call(unshare_fn, leaf);
        }
        write_idx
    }
}

impl<Pred: Copy> KnaMapEraseIfClosure<PropertyKey, KnaMapValueNodePtrValueNodePtr, 8, Pred> {
    #[inline]
    pub unsafe fn call_8<unshare_fn_auto: Copy>(
        this: *const Self,
        leaf: *mut *mut KnaMapLeafNode<PropertyKey, KnaMapValueNodePtrValueNodePtr>,
        mut unshared: bool,
        unshare_fn: *mut unshare_fn_auto,
    ) -> usize
    where
        Pred: Call_5<PropertyKey, KnaMapValueNodePtrValueNodePtr>,
        unshare_fn_auto: Call_2<PropertyKey, KnaMapValueNodePtrValueNodePtr>,
    {
        let old_count = (**leaf).base.num_keys as usize;
        let mut write_idx: usize = 0;
        for i in 0..old_count {
            if !unshared {
                {
                    rt::scoped!(
                        KnaMapValueNodePtrValueNodePtr,
                        temp_val = KnaMapValueNodePtrValueNodePtr::new_copy(<KnaMapLeafNode<
                            PropertyKey,
                            KnaMapValueNodePtrValueNodePtr,
                        >>::value(*leaf, i))
                    );
                    if <Pred as Call_5<PropertyKey, KnaMapValueNodePtrValueNodePtr>>::call(
                        (*this).pred,
                        *<KnaMapLeafNode<PropertyKey, KnaMapValueNodePtrValueNodePtr>>::key(*leaf, i),
                        &raw mut temp_val,
                    ) {
                        continue;
                    }
                    if write_idx == i
                        && KnaMapValueNodePtrKnaMap::value_equals_kna_map(
                            &raw const temp_val,
                            <KnaMapLeafNode<PropertyKey, KnaMapValueNodePtrValueNodePtr>>::value(*leaf, i),
                        )
                    {
                        write_idx += 1;
                        continue;
                    }
                    <unshare_fn_auto as Call_2<PropertyKey, KnaMapValueNodePtrValueNodePtr>>::call(unshare_fn, leaf);
                    unshared = true;
                    if write_idx != i {
                        (*<KnaMapLeafNode<PropertyKey, KnaMapValueNodePtrValueNodePtr>>::entries(*leaf)
                            .add(write_idx))
                        .first = *<KnaMapLeafNode<PropertyKey, KnaMapValueNodePtrValueNodePtr>>::key(*leaf, i);
                    }
                    KnaMapValueNodePtrValueNodePtr::assign_move(
                        <KnaMapLeafNode<PropertyKey, KnaMapValueNodePtrValueNodePtr>>::value(*leaf, write_idx),
                        &raw mut temp_val,
                    );
                    write_idx = write_idx.wrapping_add(1);
                    continue;
                }
            }
            if !<Pred as Call_5<PropertyKey, KnaMapValueNodePtrValueNodePtr>>::call(
                (*this).pred,
                *<KnaMapLeafNode<PropertyKey, KnaMapValueNodePtrValueNodePtr>>::key(*leaf, i),
                <KnaMapLeafNode<PropertyKey, KnaMapValueNodePtrValueNodePtr>>::value(*leaf, i),
            ) {
                if write_idx != i {
                    pair::<PropertyKey, KnaMapValueNodePtrValueNodePtr>::assign_move_pair_move(
                        <KnaMapLeafNode<PropertyKey, KnaMapValueNodePtrValueNodePtr>>::entries(*leaf).add(write_idx),
                        <KnaMapLeafNode<PropertyKey, KnaMapValueNodePtrValueNodePtr>>::entries(*leaf).add(i),
                    );
                }
                write_idx = write_idx.wrapping_add(1);
            }
        }
        if !unshared && write_idx > 0 && write_idx < old_count {
            <unshare_fn_auto as Call_2<PropertyKey, KnaMapValueNodePtrValueNodePtr>>::call(unshare_fn, leaf);
        }
        write_idx
    }
}

impl<Pred: Copy> KnaMapEraseIfClosure<*mut ValueNode, *mut ValueNode, 8, Pred> {
    #[inline]
    pub unsafe fn call_9<unshare_fn_auto: Copy>(
        this: *const Self,
        leaf: *mut *mut KnaMapLeafNode<*mut ValueNode, *mut ValueNode>,
        mut unshared: bool,
        unshare_fn: *mut unshare_fn_auto,
    ) -> usize
    where
        Pred: Call_5<*mut ValueNode, *mut ValueNode>,
        unshare_fn_auto: Call_2<*mut ValueNode, *mut ValueNode>,
    {
        let old_count = (**leaf).base.num_keys as usize;
        let mut write_idx: usize = 0;
        for i in 0..old_count {
            if !unshared {
                let mut temp_val = *<KnaMapLeafNode<*mut ValueNode, *mut ValueNode>>::value(*leaf, i);
                if <Pred as Call_5<*mut ValueNode, *mut ValueNode>>::call(
                    (*this).pred,
                    *<KnaMapLeafNode<*mut ValueNode, *mut ValueNode>>::key(*leaf, i),
                    &raw mut temp_val,
                ) {
                    continue;
                }
                if write_idx == i
                    && KnaMapValueNodePtrValueNodePtr::value_equals(
                        temp_val,
                        *<KnaMapLeafNode<*mut ValueNode, *mut ValueNode>>::value(*leaf, i),
                    )
                {
                    write_idx += 1;
                    continue;
                }
                <unshare_fn_auto as Call_2<*mut ValueNode, *mut ValueNode>>::call(unshare_fn, leaf);
                unshared = true;
                if write_idx != i {
                    (*<KnaMapLeafNode<*mut ValueNode, *mut ValueNode>>::entries(*leaf).add(write_idx)).first =
                        *<KnaMapLeafNode<*mut ValueNode, *mut ValueNode>>::key(*leaf, i);
                }
                *<KnaMapLeafNode<*mut ValueNode, *mut ValueNode>>::value(*leaf, {
                    let v = write_idx;
                    write_idx = v.wrapping_add(1);
                    v
                }) = temp_val;
                continue;
            }
            if !<Pred as Call_5<*mut ValueNode, *mut ValueNode>>::call(
                (*this).pred,
                *<KnaMapLeafNode<*mut ValueNode, *mut ValueNode>>::key(*leaf, i),
                <KnaMapLeafNode<*mut ValueNode, *mut ValueNode>>::value(*leaf, i),
            ) {
                if write_idx != i {
                    pair::<*mut ValueNode, *mut ValueNode>::assign_move(
                        <KnaMapLeafNode<*mut ValueNode, *mut ValueNode>>::entries(*leaf).add(write_idx),
                        <KnaMapLeafNode<*mut ValueNode, *mut ValueNode>>::entries(*leaf).add(i),
                    );
                }
                write_idx = write_idx.wrapping_add(1);
            }
        }
        if !unshared && write_idx > 0 && write_idx < old_count {
            <unshare_fn_auto as Call_2<*mut ValueNode, *mut ValueNode>>::call(unshare_fn, leaf);
        }
        write_idx
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct KnaMapEraseIfClosure_2<Key, Value, const MAX_KEYS: usize, Pred, T = KnaMap<Key, Value, MAX_KEYS, 9>> {
    pub this_: *mut T,
    pub _of: std::marker::PhantomData<(Key, Value, Pred)>,
}

impl<const MAX_KEYS: usize, Pred: Copy, const N: usize>
    KnaMapEraseIfClosure_2<i32, i32, MAX_KEYS, Pred, KnaMap_2<i32, i32, MAX_KEYS, N>>
{
    #[inline]
    pub unsafe fn call_2(this: *const Self, l: *mut *mut KnaMapLeafNode_2<i32, i32, MAX_KEYS>) {
        *l = KnaMap_2::<i32, i32, MAX_KEYS, N>::unshare_leaf((*this).this_, *l);
        (*(*this).this_).root = *l as *mut KnaMapTreeNodeBase<i32, i32, MAX_KEYS>;
    }
}

impl<Key: Copy, Value: Copy, Pred: Copy> KnaMapEraseIfClosure_2<Key, Value, 8, Pred, KnaMap<Key, Value, 8, 9>> {
    #[inline]
    pub unsafe fn call(this: *const Self, l: *mut *mut KnaMapLeafNode<Key, Value>)
    where
        KnaMap<Key, Value, 8, 9>: UnshareLeaf<Key, Value, 8>,
    {
        *l = <KnaMap<Key, Value, 8, 9> as UnshareLeaf<Key, Value, 8>>::unshare_leaf((*this).this_, *l);
        (*(*this).this_).root = *l as *mut KnaMapTreeNodeBase<Key, Value>;
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct KnaMapEraseIfClosure_4<
    Key,
    Value,
    const MAX_KEYS: usize,
    Pred,
    T = KnaMapLeafNode<Key, Value, MAX_KEYS>,
    U = KnaMap<Key, Value, MAX_KEYS, 9>,
> {
    pub tree_detached: *mut bool,
    pub old_leaves: *mut SmallVector<*mut T, 64>,
    pub this_: *mut U,
    pub out_leaves: *mut SmallVector<*mut T, 64>,
    pub leaf_idx: *mut usize,
    pub _of: std::marker::PhantomData<(Key, Value, Pred)>,
}

impl<const MAX_KEYS: usize, Pred: Copy, const N: usize>
    KnaMapEraseIfClosure_4<
        i32,
        i32,
        MAX_KEYS,
        Pred,
        KnaMapLeafNode_2<i32, i32, MAX_KEYS>,
        KnaMap_2<i32, i32, MAX_KEYS, N>,
    >
{
    #[inline]
    pub unsafe fn call_2(this: *const Self) {
        if *(*this).tree_detached {
            return;
        }
        *(*this).tree_detached = true;
        for l in rt::values(
            <SmallVector<*mut KnaMapLeafNode_2<i32, i32, MAX_KEYS>, 64>>::begin((*this).old_leaves),
            <SmallVector<*mut KnaMapLeafNode_2<i32, i32, MAX_KEYS>, 64>>::end((*this).old_leaves),
        ) {
            KnaMap_2::<i32, i32, MAX_KEYS, N>::add_ref(l as *mut KnaMapTreeNodeBase<i32, i32, MAX_KEYS>);
        }
        KnaMap_2::<i32, i32, MAX_KEYS, N>::release((*this).this_, (*(*this).this_).root);
        (*(*this).this_).root = std::ptr::null_mut::<KnaMapTreeNodeBase<i32, i32, MAX_KEYS>>();
        <SmallVector<*mut KnaMapLeafNode_2<i32, i32, MAX_KEYS>, 64>>::reserve(
            (*this).out_leaves,
            <SmallVector<*mut KnaMapLeafNode_2<i32, i32, MAX_KEYS>, 64>>::size((*this).old_leaves),
        );
        let mut j: usize = 0;
        while j < *(*this).leaf_idx {
            <SmallVector<*mut KnaMapLeafNode_2<i32, i32, MAX_KEYS>, 64>>::push_back(
                (*this).out_leaves,
                *<SmallVector<*mut KnaMapLeafNode_2<i32, i32, MAX_KEYS>, 64>>::index((*this).old_leaves, j),
            );
            j += 1;
        }
    }
}

impl<Key: Copy, Value: Copy, Pred: Copy>
    KnaMapEraseIfClosure_4<Key, Value, 8, Pred, KnaMapLeafNode<Key, Value>, KnaMap<Key, Value, 8, 9>>
{
    #[inline]
    pub unsafe fn call(this: *const Self)
    where
        KnaMap<Key, Value, 8, 9>: Release<Key, Value, 8>,
    {
        if *(*this).tree_detached {
            return;
        }
        *(*this).tree_detached = true;
        for l in rt::values(
            <SmallVector<*mut KnaMapLeafNode<Key, Value>, 64>>::begin((*this).old_leaves),
            <SmallVector<*mut KnaMapLeafNode<Key, Value>, 64>>::end((*this).old_leaves),
        ) {
            KnaMap::<Key, Value, 8, 9>::add_ref(l as *mut KnaMapTreeNodeBase<Key, Value>);
        }
        <KnaMap<Key, Value, 8, 9> as Release<Key, Value, 8>>::release((*this).this_, (*(*this).this_).root);
        (*(*this).this_).root = std::ptr::null_mut::<KnaMapTreeNodeBase<Key, Value>>();
        <SmallVector<*mut KnaMapLeafNode<Key, Value>, 64>>::reserve(
            (*this).out_leaves,
            <SmallVector<*mut KnaMapLeafNode<Key, Value>, 64>>::size((*this).old_leaves),
        );
        let mut j: usize = 0;
        while j < *(*this).leaf_idx {
            <SmallVector<*mut KnaMapLeafNode<Key, Value>, 64>>::push_back(
                (*this).out_leaves,
                *<SmallVector<*mut KnaMapLeafNode<Key, Value>, 64>>::index((*this).old_leaves, j),
            );
            j += 1;
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct KnaMapEraseIfClosure_3<
    Key,
    Value,
    const MAX_KEYS: usize,
    Pred,
    T = KnaMapLeafNode<Key, Value, MAX_KEYS>,
    U = KnaMap<Key, Value, MAX_KEYS, 9>,
> {
    pub ensure_detached: *mut KnaMapEraseIfClosure_4<Key, Value, MAX_KEYS, Pred, T, U>,
    pub this_: *mut U,
    pub _of: std::marker::PhantomData<(Key, Value, Pred)>,
}

impl<const MAX_KEYS: usize, Pred: Copy, const N: usize>
    KnaMapEraseIfClosure_3<
        i32,
        i32,
        MAX_KEYS,
        Pred,
        KnaMapLeafNode_2<i32, i32, MAX_KEYS>,
        KnaMap_2<i32, i32, MAX_KEYS, N>,
    >
{
    #[inline]
    pub unsafe fn call_2(this: *const Self, l: *mut *mut KnaMapLeafNode_2<i32, i32, MAX_KEYS>) {
        KnaMapEraseIfClosure_4::<
            i32,
            i32,
            MAX_KEYS,
            Pred,
            KnaMapLeafNode_2<i32, i32, MAX_KEYS>,
            KnaMap_2<i32, i32, MAX_KEYS, N>,
        >::call_2((*this).ensure_detached);
        if (**l).base.ref_count > 1 {
            *l = KnaMap_2::<i32, i32, MAX_KEYS, N>::unshare_leaf((*this).this_, *l);
        }
    }
}

impl<Key: Copy, Value: Copy, Pred: Copy>
    KnaMapEraseIfClosure_3<Key, Value, 8, Pred, KnaMapLeafNode<Key, Value>, KnaMap<Key, Value, 8, 9>>
{
    #[inline]
    pub unsafe fn call(this: *const Self, l: *mut *mut KnaMapLeafNode<Key, Value>)
    where
        KnaMap<Key, Value, 8, 9>: Release<Key, Value, 8> + UnshareLeaf<Key, Value, 8>,
    {
        KnaMapEraseIfClosure_4::<Key, Value, 8, Pred, KnaMapLeafNode<Key, Value>, KnaMap<Key, Value, 8, 9>>::call(
            (*this).ensure_detached,
        );
        if (**l).base.ref_count > 1 {
            *l = <KnaMap<Key, Value, 8, 9> as UnshareLeaf<Key, Value, 8>>::unshare_leaf((*this).this_, *l);
        }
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
        SmallVector<*mut KnaMapTreeNodeBase<i32, Value, MAX_KEYS>, 64>: rt::Destroy,
        SmallVector<*mut KnaMapLeafNode_2<i32, Value, MAX_KEYS>, 64>: rt::Destroy,
        Self: CanSkipSharedRange_2<
                KnaMapConstIterator<i32, Value, MAX_KEYS, KnaMapLeafNode_2<i32, Value, MAX_KEYS>, N>,
                *mut MergeFunc,
                true,
                false,
                MergeFunc,
            > + CanSkipSharedRange_2<*mut pair<i32, Value>, *mut MergeFunc, true, false, MergeFunc>,
        KnaMapDestructivelyMergeWithClosure<
            i32,
            Value,
            MAX_KEYS,
            MergeFunc,
            NeverKeepLhsOnly,
            KnaMapLeafNode_2<i32, Value, MAX_KEYS>,
            MergeFunc,
            NeverKeepLhsOnly,
            N,
        >: Call_9<
                Value,
                MAX_KEYS,
                KnaMapDestructivelyMergeWithClosure_3<i32, Value, MAX_KEYS, MergeFunc, NeverKeepLhsOnly, Self>,
            > + Call_9<
                Value,
                MAX_KEYS,
                KnaMapDestructivelyMergeWithClosure_4<
                    i32,
                    Value,
                    MAX_KEYS,
                    MergeFunc,
                    NeverKeepLhsOnly,
                    KnaMapLeafNode_2<i32, Value, MAX_KEYS>,
                    Self,
                >,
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
            && <Self as CanSkipSharedRange_2<
                KnaMapConstIterator<i32, Value, MAX_KEYS, KnaMapLeafNode_2<i32, Value, MAX_KEYS>, N>,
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
                _of: std::marker::PhantomData,
            };
        let process_leaf = KnaMapDestructivelyMergeWithClosure::<
            i32,
            Value,
            MAX_KEYS,
            MergeFunc,
            NeverKeepLhsOnly,
            KnaMapLeafNode_2<i32, Value, MAX_KEYS>,
            MergeFunc,
            NeverKeepLhsOnly,
            N,
        > {
            rhs_it: &raw mut rhs_it,
            rhs_end: &raw mut rhs_end,
            eval_entry: &raw mut eval_entry,
            keep_lhs_only,
            _of: std::marker::PhantomData,
        };
        if (*(*this).root).is_leaf {
            let mut leaf = (*this).root as *mut KnaMapLeafNode_2<i32, Value, MAX_KEYS>;
            let old_count = (*leaf).base.num_keys as usize;
            let write_idx = <KnaMapDestructivelyMergeWithClosure<
                i32,
                Value,
                MAX_KEYS,
                MergeFunc,
                NeverKeepLhsOnly,
                KnaMapLeafNode_2<i32, Value, MAX_KEYS>,
                MergeFunc,
                NeverKeepLhsOnly,
                N,
            > as Call_9<
                Value,
                MAX_KEYS,
                KnaMapDestructivelyMergeWithClosure_3<i32, Value, MAX_KEYS, MergeFunc, NeverKeepLhsOnly, Self>,
            >>::call(
                &raw const process_leaf,
                &raw mut leaf,
                (*leaf).base.ref_count == 1,
                &mut KnaMapDestructivelyMergeWithClosure_3::<
                    i32,
                    Value,
                    MAX_KEYS,
                    MergeFunc,
                    NeverKeepLhsOnly,
                    KnaMap_2<i32, Value, MAX_KEYS, N>,
                > {
                    this_: this,
                    _of: std::marker::PhantomData,
                },
            );
            if write_idx == old_count {
                return;
            }
            if write_idx == 0 {
                Self::release(this, (*this).root);
                (*this).root = std::ptr::null_mut::<KnaMapTreeNodeBase<i32, Value, MAX_KEYS>>();
                (*this).size = 0;
                return;
            }
            (*leaf).base.num_keys = write_idx as u16;
            (*this).size = write_idx as u32;
            return;
        }
        rt::object!(
            SmallVector<*mut KnaMapLeafNode_2<i32, Value, MAX_KEYS>, 64>,
            old_leaves = <SmallVector<*mut KnaMapLeafNode_2<i32, Value, MAX_KEYS>, 64>>::construct_7()
        );
        Self::collect_leaves((*this).root, old_leaves);
        rt::object!(
            SmallVector<*mut KnaMapLeafNode_2<i32, Value, MAX_KEYS>, 64>,
            out_leaves = <SmallVector<*mut KnaMapLeafNode_2<i32, Value, MAX_KEYS>, 64>>::construct_7()
        );
        let mut tree_detached = false;
        let mut leaf_idx: usize = 0;
        let mut ensure_detached = KnaMapDestructivelyMergeWithClosure_5::<
            i32,
            Value,
            MAX_KEYS,
            MergeFunc,
            NeverKeepLhsOnly,
            KnaMapLeafNode_2<i32, Value, MAX_KEYS>,
            KnaMap_2<i32, Value, MAX_KEYS, N>,
        > {
            tree_detached: &raw mut tree_detached,
            old_leaves,
            this_: this,
            out_leaves,
            leaf_idx: &raw mut leaf_idx,
            _of: std::marker::PhantomData,
        };
        let mut new_total_size: usize = 0;
        while leaf_idx < <SmallVector<*mut KnaMapLeafNode_2<i32, Value, MAX_KEYS>, 64>>::size(old_leaves) {
            'next: {
                let mut leaf =
                    *<SmallVector<*mut KnaMapLeafNode_2<i32, Value, MAX_KEYS>, 64>>::index(old_leaves, leaf_idx);
                let old_count = (*leaf).base.num_keys as usize;
                let first_k = KnaMapLeafNode_2::<i32, Value, MAX_KEYS>::key(leaf, 0);
                while KnaMapConstIterator::<i32, Value, MAX_KEYS, KnaMapLeafNode_2<i32, Value, MAX_KEYS>, N>::ne(
                    &raw const rhs_it,
                    &raw const rhs_end,
                )
                    && (*KnaMapConstIterator::<i32, Value, MAX_KEYS, KnaMapLeafNode_2<i32, Value, MAX_KEYS>, N>::arrow(
                        &raw const rhs_it,
                    ))
                    .first
                        < *first_k
                {
                    KnaMapConstIterator::<i32, Value, MAX_KEYS, KnaMapLeafNode_2<i32, Value, MAX_KEYS>, N>::inc_2(
                        &raw mut rhs_it,
                    );
                }
                if KnaMapConstIterator::<i32, Value, MAX_KEYS, KnaMapLeafNode_2<i32, Value, MAX_KEYS>, N>::ne(&raw const rhs_it, &raw const rhs_end) && KnaMapConstIterator::<i32, Value, MAX_KEYS, KnaMapLeafNode_2<i32, Value, MAX_KEYS>, N>::current_leaf(&raw const rhs_it) == leaf as *const KnaMapLeafNode_2<i32, Value, MAX_KEYS> && <Self as CanSkipSharedRange_2<*mut pair<i32, Value>, *mut MergeFunc, true, false, MergeFunc>>::can_skip_shared_range(KnaMapLeafNode_2::<i32, Value, MAX_KEYS>::entries(leaf), KnaMapLeafNode_2::<i32, Value, MAX_KEYS>::entries(leaf).add(old_count), merge) {
                    KnaMapConstIterator::<i32, Value, MAX_KEYS, KnaMapLeafNode_2<i32, Value, MAX_KEYS>, N>::skip_current_leaf(&raw mut rhs_it);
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
                    KnaMapLeafNode_2<i32, Value, MAX_KEYS>,
                    MergeFunc,
                    NeverKeepLhsOnly,
                    N,
                > as Call_9<
                    Value,
                    MAX_KEYS,
                    KnaMapDestructivelyMergeWithClosure_4<
                        i32,
                        Value,
                        MAX_KEYS,
                        MergeFunc,
                        NeverKeepLhsOnly,
                        KnaMapLeafNode_2<i32, Value, MAX_KEYS>,
                        Self,
                    >,
                >>::call(
                    &raw const process_leaf,
                    &raw mut leaf,
                    tree_detached && (*leaf).base.ref_count == 1,
                    &mut KnaMapDestructivelyMergeWithClosure_4::<
                        i32,
                        Value,
                        MAX_KEYS,
                        MergeFunc,
                        NeverKeepLhsOnly,
                        KnaMapLeafNode_2<i32, Value, MAX_KEYS>,
                        KnaMap_2<i32, Value, MAX_KEYS, N>,
                    > {
                        ensure_detached: &raw mut ensure_detached,
                        this_: this,
                        _of: std::marker::PhantomData,
                    },
                );
                if write_idx == 0 {
                    KnaMapDestructivelyMergeWithClosure_5::<
                        i32,
                        Value,
                        MAX_KEYS,
                        MergeFunc,
                        NeverKeepLhsOnly,
                        KnaMapLeafNode_2<i32, Value, MAX_KEYS>,
                        KnaMap_2<i32, Value, MAX_KEYS, N>,
                    >::call_2(&raw const ensure_detached);
                    Self::release(this, leaf as *mut KnaMapTreeNodeBase<i32, Value, MAX_KEYS>);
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
    pub unsafe fn find_child_index(node: *const KnaMapInternalNode<i32, Value, MAX_KEYS, N>, k: *const i32) -> usize {
        let mut i: usize = 0;
        let count = (*node).base.num_keys as usize;
        let keys = KnaMapInternalNode::<i32, Value, MAX_KEYS, N>::keys_const(node);
        while i < count && *k >= *keys.add(i) {
            i += 1;
        }
        i
    }

    #[inline]
    pub unsafe fn lower_bound(leaf: *const KnaMapLeafNode_2<i32, Value, MAX_KEYS>, k: *const i32) -> usize {
        let mut i: usize = 0;
        let count = (*leaf).base.num_keys as usize;
        let entries = KnaMapLeafNode_2::<i32, Value, MAX_KEYS>::entries_const(leaf);
        while i < count && (*entries.add(i)).first < *k {
            i += 1;
        }
        i
    }

    #[inline]
    pub unsafe fn find_const_iterator(
        this: *const Self,
        k: *const i32,
    ) -> KnaMapConstIterator<i32, Value, MAX_KEYS, KnaMapLeafNode_2<i32, Value, MAX_KEYS>, N> {
        if (*this).root.is_null() {
            return {
                rt::local!(v = KnaMapConstIterator::<i32, Value, MAX_KEYS, KnaMapLeafNode_2<i32, Value, MAX_KEYS>, N>::construct());
                *v
            };
        }
        let mut curr = (*this).root as *const KnaMapTreeNodeBase<i32, Value, MAX_KEYS>;
        while !(*curr).is_leaf {
            let internal = curr as *const KnaMapInternalNode<i32, Value, MAX_KEYS, N>;
            curr = *(&raw const (*internal).children as *const *mut KnaMapTreeNodeBase<i32, Value, MAX_KEYS>)
                .add(Self::find_child_index(internal, k));
        }
        let leaf = curr as *const KnaMapLeafNode_2<i32, Value, MAX_KEYS>;
        let pos = Self::lower_bound(leaf, k);
        if pos < (*leaf).base.num_keys as usize && *KnaMapLeafNode_2::<i32, Value, MAX_KEYS>::key(leaf, pos) == *k {
            return {
                rt::local!(v = KnaMapConstIterator::<i32, Value, MAX_KEYS, KnaMapLeafNode_2<i32, Value, MAX_KEYS>, N>::construct_with_leaf(leaf, pos as u16));
                *v
            };
        }
        {
            rt::local!(
                v = KnaMapConstIterator::<i32, Value, MAX_KEYS, KnaMapLeafNode_2<i32, Value, MAX_KEYS>, N>::construct()
            );
            *v
        }
    }

    #[inline]
    pub unsafe fn insert_impl_i32<const M: u16, const K: usize, const L: usize, const N2: usize, const N2_2: usize>(
        this: *mut Self,
        k: *const i32,
    ) -> pair<*mut pair<i32, Value>, bool>
    where
        Self: InsertIntoNonFullLeaf<i32, Value, MAX_KEYS>,
    {
        if (*this).root.is_null() {
            let mut leaf = Self::alloc_leaf(this);
            let res = <Self as InsertIntoNonFullLeaf<i32, Value, MAX_KEYS>>::insert_into_non_full_leaf(leaf, 0, k);
            (*this).root = leaf as *mut KnaMapTreeNodeBase<i32, Value, MAX_KEYS>;
            (*this).size = 1;
            return pair::with_u1(res, true);
        }
        rt::local!(path, [KnaMapPathEntry<i32, Value, MAX_KEYS, N>; MAX_DEPTH]);
        let mut depth: usize = 0;
        let mut curr = (*this).root;
        while !(*curr).is_leaf {
            let internal = curr as *mut KnaMapInternalNode<i32, Value, MAX_KEYS, N>;
            let idx = Self::find_child_index(internal, k);
            *(path as *mut KnaMapPathEntry<i32, Value, MAX_KEYS, N>).add(depth) =
                KnaMapPathEntry::<i32, Value, MAX_KEYS, N> {
                    parent: internal,
                    child_idx: idx as u16,
                    _of: std::marker::PhantomData,
                };
            depth = depth.wrapping_add(1);
            curr = *(&raw mut (*internal).children as *mut *mut KnaMapTreeNodeBase<i32, Value, MAX_KEYS>).add(idx);
        }
        let mut leaf = curr as *mut KnaMapLeafNode_2<i32, Value, MAX_KEYS>;
        let pos = Self::lower_bound(leaf, k);
        leaf = Self::unshare_path_to_leaf(this, path as *mut KnaMapPathEntry<i32, Value, MAX_KEYS, N>, depth, leaf);
        if pos < (*leaf).base.num_keys as usize && *KnaMapLeafNode_2::<i32, Value, MAX_KEYS>::key(leaf, pos) == *k {
            return pair::with_u1(KnaMapLeafNode_2::<i32, Value, MAX_KEYS>::entries(leaf).add(pos), false);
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
        let left_entries = KnaMapLeafNode_2::<i32, Value, MAX_KEYS>::entries(leaf);
        let right_entries = KnaMapLeafNode_2::<i32, Value, MAX_KEYS>::entries(right);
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
        let mut up_key = *KnaMapLeafNode_2::<i32, Value, MAX_KEYS>::key(right, 0);
        let mut up_child = right as *mut KnaMapTreeNodeBase<i32, Value, MAX_KEYS>;
        let mut d = (depth as i32).wrapping_sub(1);
        while d >= 0 {
            {
                let parent = (*(path as *mut KnaMapPathEntry<i32, Value, MAX_KEYS, N>).offset(d as isize)).parent;
                let idx =
                    (*(path as *mut KnaMapPathEntry<i32, Value, MAX_KEYS, N>).offset(d as isize)).child_idx as usize;
                let p_count = (*parent).base.num_keys as usize;
                if p_count < MAX_KEYS {
                    let p_keys = KnaMapInternalNode::<i32, Value, MAX_KEYS, N>::keys(parent);
                    let mut i = p_count;
                    while i > idx {
                        Self::set_key(parent, i, *p_keys.add(i - 1));
                        *(&raw mut (*parent).children as *mut *mut KnaMapTreeNodeBase<i32, Value, MAX_KEYS>)
                            .add(i.wrapping_add(1)) =
                            *(&raw mut (*parent).children as *mut *mut KnaMapTreeNodeBase<i32, Value, MAX_KEYS>).add(i);
                        i -= 1;
                    }
                    Self::set_key(parent, idx, up_key);
                    *(&raw mut (*parent).children as *mut *mut KnaMapTreeNodeBase<i32, Value, MAX_KEYS>).add(idx + 1) =
                        up_child;
                    (*parent).base.num_keys = (p_count + 1) as u16;
                    return pair::with_u1(inserted_ptr, true);
                }
                // Split full InternalNode `parent`.
                rt::local!(tmp_keys_buf, rt::Align4<[i8; L]>);
                let tmp_keys = launder::<*mut i32>(&raw mut (*tmp_keys_buf).0 as *mut i32);
                rt::local!(tmp_children, [*mut KnaMapTreeNodeBase<i32, Value, MAX_KEYS>; N2]);
                let p_keys = KnaMapInternalNode::<i32, Value, MAX_KEYS, N>::keys(parent) as *const i32;
                for i in 0..idx {
                    rt::new_at(tmp_keys.add(i), *p_keys.add(i));
                    *(tmp_children as *mut *mut KnaMapTreeNodeBase<i32, Value, MAX_KEYS>).add(i) =
                        *(&raw mut (*parent).children as *mut *mut KnaMapTreeNodeBase<i32, Value, MAX_KEYS>).add(i);
                }
                *(tmp_children as *mut *mut KnaMapTreeNodeBase<i32, Value, MAX_KEYS>).add(idx) =
                    *(&raw mut (*parent).children as *mut *mut KnaMapTreeNodeBase<i32, Value, MAX_KEYS>).add(idx);
                rt::new_at(tmp_keys.add(idx), up_key);
                *(tmp_children as *mut *mut KnaMapTreeNodeBase<i32, Value, MAX_KEYS>).add(idx + 1) = up_child;
                for i in idx..MAX_KEYS {
                    rt::new_at(tmp_keys.add(i + 1), *p_keys.add(i));
                    *(tmp_children as *mut *mut KnaMapTreeNodeBase<i32, Value, MAX_KEYS>).add(i + 2) =
                        *(&raw mut (*parent).children as *mut *mut KnaMapTreeNodeBase<i32, Value, MAX_KEYS>).add(i + 1);
                }
                (*parent).base.num_keys = K as u16;
                for i in 0..K {
                    Self::set_key(parent, i, *tmp_keys.add(i));
                    *(&raw mut (*parent).children as *mut *mut KnaMapTreeNodeBase<i32, Value, MAX_KEYS>).add(i) =
                        *(tmp_children as *mut *mut KnaMapTreeNodeBase<i32, Value, MAX_KEYS>).add(i);
                }
                (*parent).children[N2_2] = (*tmp_children)[N2_2];
                let right_internal = Self::alloc_internal(this);
                (*right_internal).base.num_keys = K as u16;
                for i in 0..K {
                    Self::set_key(right_internal, i, *tmp_keys.add(K + 1 + i));
                    *(&raw mut (*right_internal).children as *mut *mut KnaMapTreeNodeBase<i32, Value, MAX_KEYS>)
                        .add(i) = *(tmp_children as *mut *mut KnaMapTreeNodeBase<i32, Value, MAX_KEYS>).add(K + 1 + i);
                }
                (*right_internal).children[N2_2] = (*tmp_children)[N];
                up_key = *tmp_keys.add(K);
                up_child = right_internal as *mut KnaMapTreeNodeBase<i32, Value, MAX_KEYS>;
            }
            d -= 1;
        }
        check_lt!(depth.wrapping_add(1));
        let new_root = Self::alloc_internal(this);
        (*new_root).base.num_keys = 1;
        Self::set_key(new_root, 0, up_key);
        (*new_root).children[0] = (*this).root;
        (*new_root).children[1] = up_child;
        (*this).root = new_root as *mut KnaMapTreeNodeBase<i32, Value, MAX_KEYS>;
        pair::with_u1(inserted_ptr, true)
    }
}

#[cfg(feature = "unittests")]
impl KnaMapMockAvailableExpression {
    #[inline]
    pub unsafe fn destructively_merge_with_test_body_closure<MergeFunc: Copy>(
        this: *mut Self,
        rhs: *const Self,
        merge: *mut MergeFunc,
        keep_lhs_only: *mut NeverKeepLhsOnly,
    ) where
        MergeFunc: maglev_known_node_aspects::Call<*const u32, MockAvailableExpression, MockAvailableExpression>,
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
            KnaMapLeafNodeMockAvailableExpression,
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
            let mut leaf = (*this).root as *mut KnaMapLeafNodeMockAvailableExpression;
            let old_count = (*leaf).base.num_keys as usize;
            let write_idx = KnaMapDestructivelyMergeWithClosure::<
                u32,
                MockAvailableExpression,
                4,
                MergeFunc,
                NeverKeepLhsOnly,
                KnaMapLeafNodeMockAvailableExpression,
                MergeFunc,
                NeverKeepLhsOnly,
                5,
            >::call_5::<
                KnaMapDestructivelyMergeWithClosure_3<
                    u32,
                    MockAvailableExpression,
                    4,
                    MergeFunc,
                    NeverKeepLhsOnly,
                    KnaMapMockAvailableExpression,
                >,
            >(
                &raw const process_leaf,
                &raw mut leaf,
                (*leaf).base.ref_count == 1,
                &mut KnaMapDestructivelyMergeWithClosure_3::<
                    u32,
                    MockAvailableExpression,
                    4,
                    MergeFunc,
                    NeverKeepLhsOnly,
                    Self,
                > {
                    this_: this,
                    _of: std::marker::PhantomData,
                },
            );
            if write_idx == old_count {
                return;
            }
            if write_idx == 0 {
                Self::release(this, (*this).root);
                (*this).root = std::ptr::null_mut::<KnaMapTreeNodeBaseMockAvailableExpression>();
                (*this).size = 0;
                return;
            }
            (*leaf).base.num_keys = write_idx as u16;
            (*this).size = write_idx as u32;
            return;
        }
        rt::object!(
            SmallVector<*mut KnaMapLeafNodeMockAvailableExpression, 64>,
            old_leaves = <SmallVector<*mut KnaMapLeafNodeMockAvailableExpression, 64>>::construct_7()
        );
        Self::collect_leaves((*this).root, old_leaves);
        rt::object!(
            SmallVector<*mut KnaMapLeafNodeMockAvailableExpression, 64>,
            out_leaves = <SmallVector<*mut KnaMapLeafNodeMockAvailableExpression, 64>>::construct_7()
        );
        let mut tree_detached = false;
        let mut leaf_idx: usize = 0;
        let mut ensure_detached = KnaMapDestructivelyMergeWithClosure_5::<
            u32,
            MockAvailableExpression,
            4,
            MergeFunc,
            NeverKeepLhsOnly,
            KnaMapLeafNodeMockAvailableExpression,
            Self,
        > {
            tree_detached: &raw mut tree_detached,
            old_leaves,
            this_: this,
            out_leaves,
            leaf_idx: &raw mut leaf_idx,
            _of: std::marker::PhantomData,
        };
        let mut new_total_size: usize = 0;
        while leaf_idx < <SmallVector<*mut KnaMapLeafNodeMockAvailableExpression, 64>>::size(old_leaves) {
            'next: {
                let mut leaf =
                    *<SmallVector<*mut KnaMapLeafNodeMockAvailableExpression, 64>>::index(old_leaves, leaf_idx);
                let old_count = (*leaf).base.num_keys as usize;
                let first_k = KnaMapLeafNodeMockAvailableExpression::key(leaf, 0);
                while KnaMapConstIteratorMockAvailableExpression::ne(&raw const rhs_it, &raw const rhs_end)
                    && (*KnaMapConstIteratorMockAvailableExpression::arrow(&raw const rhs_it)).first < *first_k
                {
                    KnaMapConstIteratorMockAvailableExpression::inc_2(&raw mut rhs_it);
                }
                if KnaMapConstIteratorMockAvailableExpression::ne(&raw const rhs_it, &raw const rhs_end)
                    && KnaMapConstIteratorMockAvailableExpression::current_leaf(&raw const rhs_it)
                        == leaf as *const KnaMapLeafNodeMockAvailableExpression
                    && Self::can_skip_shared_range_u32::<MergeFunc>(
                        KnaMapLeafNodeMockAvailableExpression::entries(leaf),
                        KnaMapLeafNodeMockAvailableExpression::entries(leaf).add(old_count),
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
                    KnaMapLeafNodeMockAvailableExpression,
                    MergeFunc,
                    NeverKeepLhsOnly,
                    5,
                >::call_5::<
                    KnaMapDestructivelyMergeWithClosure_4<
                        u32,
                        MockAvailableExpression,
                        4,
                        MergeFunc,
                        NeverKeepLhsOnly,
                        KnaMapLeafNodeMockAvailableExpression,
                        KnaMapMockAvailableExpression,
                    >,
                >(
                    &raw const process_leaf,
                    &raw mut leaf,
                    tree_detached && (*leaf).base.ref_count == 1,
                    &mut KnaMapDestructivelyMergeWithClosure_4::<
                        u32,
                        MockAvailableExpression,
                        4,
                        MergeFunc,
                        NeverKeepLhsOnly,
                        KnaMapLeafNodeMockAvailableExpression,
                        Self,
                    > {
                        ensure_detached: &raw mut ensure_detached,
                        this_: this,
                        _of: std::marker::PhantomData,
                    },
                );
                if write_idx == 0 {
                    KnaMapDestructivelyMergeWithClosure_5::<
                        u32,
                        MockAvailableExpression,
                        4,
                        MergeFunc,
                        NeverKeepLhsOnly,
                        KnaMapLeafNodeMockAvailableExpression,
                        KnaMapMockAvailableExpression,
                    >::call_2(&raw const ensure_detached);
                    Self::release(this, leaf as *mut KnaMapTreeNodeBaseMockAvailableExpression);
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
    pub unsafe fn can_skip_shared_range_u32<MergeFunc: Copy>(
        first: *mut pair<u32, MockAvailableExpression>,
        last: *mut pair<u32, MockAvailableExpression>,
        merge: *mut MergeFunc,
    ) -> bool
    where
        MergeFunc: maglev_known_node_aspects::Call<*const u32, MockAvailableExpression, MockAvailableExpression>,
    {
        let mut it = first;
        while it != last {
            let temp_val = (*it).second;
            if !<MergeFunc as maglev_known_node_aspects::Call<
                *const u32,
                MockAvailableExpression,
                MockAvailableExpression,
            >>::call(merge, &raw const (*it).first, temp_val, (*it).second)
            {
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
        MergeFunc: maglev_known_node_aspects::Call<*const u32, MockAvailableExpression, MockAvailableExpression>,
    {
        let mut it = first;
        while KnaMapConstIteratorMockAvailableExpression::ne(&raw const it, &raw const last) {
            let temp_val = (*KnaMapConstIteratorMockAvailableExpression::arrow(&raw const it)).second;
            if !<MergeFunc as maglev_known_node_aspects::Call<
                *const u32,
                MockAvailableExpression,
                MockAvailableExpression,
            >>::call(
                merge,
                &raw const (*KnaMapConstIteratorMockAvailableExpression::arrow(&raw const it)).first,
                temp_val,
                (*KnaMapConstIteratorMockAvailableExpression::arrow(&raw const it)).second,
            ) {
                return false;
            }
            KnaMapConstIteratorMockAvailableExpression::inc_2(&raw mut it);
        }
        true
    }
}

impl KnaMapValueNodePtrKnaMap {
    #[inline]
    pub unsafe fn destructively_merge_with_property_key(
        this: *mut Self,
        rhs: *const Self,
        merge: *mut KnownNodeAspectsMergeForLoopClosure,
        keep_lhs_only: *mut KnownNodeAspectsMergeForLoopClosure_4,
    ) {
        if (*this).root.is_null() {
            return;
        }
        if (*rhs).root.is_null() {
            Self::erase_if_2::<
                KnaMapDestructivelyMergeWithClosureValueNodePtrKnaMapMergeForLoopClosureMergeForLoopClosure,
            >(
                this,
                &mut KnaMapDestructivelyMergeWithClosureValueNodePtrKnaMapMergeForLoopClosureMergeForLoopClosure {
                    keep_lhs_only,
                    _of: std::marker::PhantomData,
                },
            );
            return;
        }
        if Self::is_shared_with(this, rhs)
            && Self::can_skip_shared_range::<
                KnaMapConstIteratorValueNodePtrKnaMap,
                *mut KnownNodeAspectsMergeForLoopClosure,
                false,
            >(Self::begin(this), Self::end(this), merge)
        {
            return;
        }
        let mut rhs_it = Self::begin(rhs);
        let mut rhs_end = Self::end(rhs);
        let mut eval_entry =
            KnaMapDestructivelyMergeWithClosureValueNodePtrKnaMapMergeForLoopClosureMergeForLoopClosure_2 {
                merge,
                _of: std::marker::PhantomData,
            };
        let process_leaf =
            KnaMapDestructivelyMergeWithClosureValueNodePtrKnaMapMergeForLoopClosureMergeForLoopClosure_3 {
                rhs_it: &raw mut rhs_it,
                rhs_end: &raw mut rhs_end,
                eval_entry: &raw mut eval_entry,
                keep_lhs_only,
                _of: std::marker::PhantomData,
            };
        if (*(*this).root).is_leaf {
            let mut leaf = (*this).root as *mut KnaMapLeafNode<PropertyKey, KnaMapValueNodePtrValueNodePtr>;
            let old_count = (*leaf).base.num_keys as usize;
            let write_idx = KnaMapDestructivelyMergeWithClosureValueNodePtrKnaMapMergeForLoopClosureMergeForLoopClosure_3::call_3::<KnaMapDestructivelyMergeWithClosureValueNodePtrKnaMapMergeForLoopClosureMergeForLoopClosure_4>(&raw const process_leaf, &raw mut leaf, (*leaf).base.ref_count == 1, &mut KnaMapDestructivelyMergeWithClosureValueNodePtrKnaMapMergeForLoopClosureMergeForLoopClosure_4 { this_: this, _of: std::marker::PhantomData });
            if write_idx == old_count {
                return;
            }
            if write_idx == 0 {
                Self::release_2(this, (*this).root);
                (*this).root = std::ptr::null_mut::<KnaMapTreeNodeBase<PropertyKey, KnaMapValueNodePtrValueNodePtr>>();
                (*this).size = 0;
                return;
            }
            for i in write_idx..old_count {
                pair::<PropertyKey, KnaMapValueNodePtrValueNodePtr>::destroy::<(), 0>(
                    <KnaMapLeafNode<PropertyKey, KnaMapValueNodePtrValueNodePtr>>::entries(leaf).add(i),
                );
            }
            (*leaf).base.num_keys = write_idx as u16;
            (*this).size = write_idx as u32;
            return;
        }
        rt::object!(old_leaves = SmallVectorLeafNode_3::construct_7());
        Self::collect_leaves((*this).root, old_leaves);
        rt::object!(out_leaves = SmallVectorLeafNode_3::construct_7());
        let mut tree_detached = false;
        let mut leaf_idx: usize = 0;
        let mut ensure_detached =
            KnaMapDestructivelyMergeWithClosureValueNodePtrKnaMapMergeForLoopClosureMergeForLoopClosure_5 {
                tree_detached: &raw mut tree_detached,
                old_leaves,
                this_: this,
                out_leaves,
                leaf_idx: &raw mut leaf_idx,
                _of: std::marker::PhantomData,
            };
        let mut new_total_size: usize = 0;
        while leaf_idx < SmallVectorLeafNode_3::size(old_leaves) {
            'next: {
                let mut leaf = *SmallVectorLeafNode_3::index(old_leaves, leaf_idx);
                let old_count = (*leaf).base.num_keys as usize;
                let first_k = <KnaMapLeafNode<PropertyKey, KnaMapValueNodePtrValueNodePtr>>::key(leaf, 0);
                while KnaMapConstIteratorValueNodePtrKnaMap::ne(&raw const rhs_it, &raw const rhs_end)
                    && (*KnaMapConstIteratorValueNodePtrKnaMap::arrow(&raw const rhs_it)).first.lt(*first_k)
                {
                    KnaMapConstIteratorValueNodePtrKnaMap::inc(&raw mut rhs_it);
                }
                if KnaMapConstIteratorValueNodePtrKnaMap::ne(&raw const rhs_it, &raw const rhs_end)
                    && KnaMapConstIteratorValueNodePtrKnaMap::current_leaf(&raw const rhs_it)
                        == leaf as *const KnaMapLeafNode<PropertyKey, KnaMapValueNodePtrValueNodePtr>
                    && Self::can_skip_shared_range::<
                        *mut pair<PropertyKey, KnaMapValueNodePtrValueNodePtr>,
                        *mut KnownNodeAspectsMergeForLoopClosure,
                        false,
                    >(
                        <KnaMapLeafNode<PropertyKey, KnaMapValueNodePtrValueNodePtr>>::entries(leaf),
                        <KnaMapLeafNode<PropertyKey, KnaMapValueNodePtrValueNodePtr>>::entries(leaf).add(old_count),
                        merge,
                    )
                {
                    KnaMapConstIteratorValueNodePtrKnaMap::skip_current_leaf(&raw mut rhs_it);
                    new_total_size = new_total_size.wrapping_add(old_count);
                    if tree_detached {
                        Self::append_or_coalesce_leaf_2::<{ MIN_KEYS }>(this, out_leaves, leaf);
                    }
                    break 'next;
                }
                let write_idx = KnaMapDestructivelyMergeWithClosureValueNodePtrKnaMapMergeForLoopClosureMergeForLoopClosure_3::call_3::<KnaMapDestructivelyMergeWithClosureValueNodePtrKnaMapMergeForLoopClosureMergeForLoopClosure_6>(&raw const process_leaf, &raw mut leaf, tree_detached && (*leaf).base.ref_count == 1, &mut KnaMapDestructivelyMergeWithClosureValueNodePtrKnaMapMergeForLoopClosureMergeForLoopClosure_6 { ensure_detached: &raw mut ensure_detached, this_: this, _of: std::marker::PhantomData });
                if write_idx == 0 {
                    KnaMapDestructivelyMergeWithClosureValueNodePtrKnaMapMergeForLoopClosureMergeForLoopClosure_5::call(
                        &raw const ensure_detached,
                    );
                    Self::release_2(this, leaf as *mut KnaMapTreeNodeBase<PropertyKey, KnaMapValueNodePtrValueNodePtr>);
                    break 'next;
                }
                if write_idx < old_count {
                    for i in write_idx..old_count {
                        pair::<PropertyKey, KnaMapValueNodePtrValueNodePtr>::destroy::<(), 0>(
                            <KnaMapLeafNode<PropertyKey, KnaMapValueNodePtrValueNodePtr>>::entries(leaf).add(i),
                        );
                    }
                    (*leaf).base.num_keys = write_idx as u16;
                }
                new_total_size = new_total_size.wrapping_add(write_idx);
                if tree_detached {
                    Self::append_or_coalesce_leaf_2::<{ MIN_KEYS }>(this, out_leaves, leaf);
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
        while KnaMapConstIteratorValueNodePtrKnaMap::ne(&raw const a, &Self::end(this)) {
            if KnaMapConstIteratorValueNodePtrKnaMap::ne(&raw const b, &Self::end(bs))
                && KnaMapConstIteratorValueNodePtrKnaMap::current_leaf(&raw const a)
                    == KnaMapConstIteratorValueNodePtrKnaMap::current_leaf(&raw const b)
                && KnaMapConstIteratorValueNodePtrKnaMap::current_index(&raw const a)
                    == KnaMapConstIteratorValueNodePtrKnaMap::current_index(&raw const b)
            {
                KnaMapConstIteratorValueNodePtrKnaMap::skip_current_leaf(&raw mut a);
                KnaMapConstIteratorValueNodePtrKnaMap::skip_current_leaf(&raw mut b);
                continue;
            }
            if MaybeEmptyAspectIncludesClosure::call(
                &raw const is_empty,
                &raw const (*KnaMapConstIteratorValueNodePtrKnaMap::arrow(&raw const a)).second,
            ) {
                KnaMapConstIteratorValueNodePtrKnaMap::inc(&raw mut a);
                continue;
            }
            if KnaMapConstIteratorValueNodePtrKnaMap::eq(&raw const b, &Self::end(bs)) {
                return false;
            }
            while (*KnaMapConstIteratorValueNodePtrKnaMap::arrow(&raw const b))
                .first
                .lt((*KnaMapConstIteratorValueNodePtrKnaMap::arrow(&raw const a)).first)
            {
                KnaMapConstIteratorValueNodePtrKnaMap::inc(&raw mut b);
                if KnaMapConstIteratorValueNodePtrKnaMap::eq(&raw const b, &Self::end(bs)) {
                    return false;
                }
            }
            if !(*KnaMapConstIteratorValueNodePtrKnaMap::arrow(&raw const a))
                .first
                .eq((*KnaMapConstIteratorValueNodePtrKnaMap::arrow(&raw const b)).first)
            {
                return false;
            }
            if !IsCompatibleWithLoopHeaderClosure::call(
                compare,
                &raw const (*KnaMapConstIteratorValueNodePtrKnaMap::arrow(&raw const a)).second,
                &raw const (*KnaMapConstIteratorValueNodePtrKnaMap::arrow(&raw const b)).second,
            ) {
                return false;
            }
            KnaMapConstIteratorValueNodePtrKnaMap::inc(&raw mut a);
            KnaMapConstIteratorValueNodePtrKnaMap::inc(&raw mut b);
        }
        true
    }

    #[inline]
    pub unsafe fn find_child_index_property_key(
        node: *const KnaMapInternalNodeValueNodePtrKnaMap,
        k: *const PropertyKey,
    ) -> usize {
        let mut i: usize = 0;
        let count = (*node).base.num_keys as usize;
        let keys = KnaMapInternalNodeValueNodePtrKnaMap::keys_const(node);
        while i < count && !(*k).lt(*keys.add(i)) {
            i += 1;
        }
        i
    }

    #[inline]
    pub unsafe fn lower_bound_property_key(
        leaf: *const KnaMapLeafNode<PropertyKey, KnaMapValueNodePtrValueNodePtr>,
        k: *const PropertyKey,
    ) -> usize {
        let mut i: usize = 0;
        let count = (*leaf).base.num_keys as usize;
        let entries = <KnaMapLeafNode<PropertyKey, KnaMapValueNodePtrValueNodePtr>>::entries_const(leaf);
        while i < count && (*entries.add(i)).first.lt(*k) {
            i += 1;
        }
        i
    }

    #[inline]
    pub unsafe fn find_const_iterator_property_key(
        this: *const Self,
        k: *const PropertyKey,
    ) -> KnaMapConstIteratorValueNodePtrKnaMap {
        if (*this).root.is_null() {
            return {
                rt::local!(v = KnaMapConstIteratorValueNodePtrKnaMap::construct());
                *v
            };
        }
        let mut curr = (*this).root as *const KnaMapTreeNodeBase<PropertyKey, KnaMapValueNodePtrValueNodePtr>;
        while !(*curr).is_leaf {
            let internal = curr as *const KnaMapInternalNodeValueNodePtrKnaMap;
            curr = *(&raw const (*internal).children
                as *const *mut KnaMapTreeNodeBase<PropertyKey, KnaMapValueNodePtrValueNodePtr>)
                .add(Self::find_child_index_property_key(internal, k));
        }
        let leaf = curr as *const KnaMapLeafNode<PropertyKey, KnaMapValueNodePtrValueNodePtr>;
        let pos = Self::lower_bound_property_key(leaf, k);
        if pos < (*leaf).base.num_keys as usize
            && (*<KnaMapLeafNode<PropertyKey, KnaMapValueNodePtrValueNodePtr>>::key(leaf, pos)).eq(*k)
        {
            return {
                rt::local!(v = KnaMapConstIteratorValueNodePtrKnaMap::construct_with_leaf(leaf, pos as u16));
                *v
            };
        }
        {
            rt::local!(v = KnaMapConstIteratorValueNodePtrKnaMap::construct());
            *v
        }
    }

    #[inline]
    pub unsafe fn find_mutable_entry(
        this: *mut Self,
        k: *const PropertyKey,
    ) -> *mut pair<PropertyKey, KnaMapValueNodePtrValueNodePtr> {
        if (*this).root.is_null() {
            return std::ptr::null_mut::<pair<PropertyKey, KnaMapValueNodePtrValueNodePtr>>();
        }
        rt::local!(path, [KnaMapPathEntryValueNodePtrKnaMap; MAX_DEPTH]);
        let mut depth: usize = 0;
        let mut curr = (*this).root;
        while !(*curr).is_leaf {
            let internal = curr as *mut KnaMapInternalNodeValueNodePtrKnaMap;
            let idx = Self::find_child_index_property_key(internal, k);
            *(path as *mut KnaMapPathEntryValueNodePtrKnaMap).add(depth) = KnaMapPathEntryValueNodePtrKnaMap {
                parent: internal,
                child_idx: idx as u16,
                _of: std::marker::PhantomData,
            };
            depth = depth.wrapping_add(1);
            curr = *(&raw mut (*internal).children
                as *mut *mut KnaMapTreeNodeBase<PropertyKey, KnaMapValueNodePtrValueNodePtr>)
                .add(idx);
        }
        let mut leaf = curr as *mut KnaMapLeafNode<PropertyKey, KnaMapValueNodePtrValueNodePtr>;
        let pos = Self::lower_bound_property_key(leaf, k);
        if pos == (*leaf).base.num_keys as usize
            || !(*<KnaMapLeafNode<PropertyKey, KnaMapValueNodePtrValueNodePtr>>::key(leaf, pos)).eq(*k)
        {
            return std::ptr::null_mut::<pair<PropertyKey, KnaMapValueNodePtrValueNodePtr>>();
        }
        leaf = Self::unshare_path_to_leaf(this, path as *mut KnaMapPathEntryValueNodePtrKnaMap, depth, leaf);
        <KnaMapLeafNode<PropertyKey, KnaMapValueNodePtrValueNodePtr>>::entries(leaf).add(pos)
    }

    #[inline]
    pub unsafe fn insert_impl_property_key(
        this: *mut Self,
        k: *const PropertyKey,
        args: *mut *mut KnaMapPoolValueNodePtrValueNodePtr,
    ) -> PairPropertyKey {
        if (*this).root.is_null() {
            let mut leaf = Self::alloc_leaf(this);
            let res = Self::insert_into_non_full_leaf_kna_map_pool::<
                *mut ValueNode,
                KnaMapLeafNode<*mut ValueNode, *mut ValueNode>,
            >(leaf, 0, k, args);
            (*this).root = leaf as *mut KnaMapTreeNodeBase<PropertyKey, KnaMapValueNodePtrValueNodePtr>;
            (*this).size = 1;
            return PairPropertyKey::with_u1(res, true);
        }
        rt::local!(path, [KnaMapPathEntryValueNodePtrKnaMap; MAX_DEPTH]);
        let mut depth: usize = 0;
        let mut curr = (*this).root;
        while !(*curr).is_leaf {
            let internal = curr as *mut KnaMapInternalNodeValueNodePtrKnaMap;
            let idx = Self::find_child_index_property_key(internal, k);
            *(path as *mut KnaMapPathEntryValueNodePtrKnaMap).add(depth) = KnaMapPathEntryValueNodePtrKnaMap {
                parent: internal,
                child_idx: idx as u16,
                _of: std::marker::PhantomData,
            };
            depth = depth.wrapping_add(1);
            curr = *(&raw mut (*internal).children
                as *mut *mut KnaMapTreeNodeBase<PropertyKey, KnaMapValueNodePtrValueNodePtr>)
                .add(idx);
        }
        let mut leaf = curr as *mut KnaMapLeafNode<PropertyKey, KnaMapValueNodePtrValueNodePtr>;
        let pos = Self::lower_bound_property_key(leaf, k);
        leaf = Self::unshare_path_to_leaf(this, path as *mut KnaMapPathEntryValueNodePtrKnaMap, depth, leaf);
        if pos < (*leaf).base.num_keys as usize
            && (*<KnaMapLeafNode<PropertyKey, KnaMapValueNodePtrValueNodePtr>>::key(leaf, pos)).eq(*k)
        {
            return PairPropertyKey::with_u1(
                <KnaMapLeafNode<PropertyKey, KnaMapValueNodePtrValueNodePtr>>::entries(leaf).add(pos),
                false,
            );
        }
        (*this).size = (*this).size.wrapping_add(1);
        if (*leaf).base.num_keys < 8 {
            return PairPropertyKey::with_u1(
                Self::insert_into_non_full_leaf_kna_map_pool::<
                    *mut ValueNode,
                    KnaMapLeafNode<*mut ValueNode, *mut ValueNode>,
                >(leaf, pos, k, args),
                true,
            );
        }
        // Split full leaf into `leaf` (left) and `right`.
        let right = Self::alloc_leaf(this);
        let left_entries = <KnaMapLeafNode<PropertyKey, KnaMapValueNodePtrValueNodePtr>>::entries(leaf);
        let right_entries = <KnaMapLeafNode<PropertyKey, KnaMapValueNodePtrValueNodePtr>>::entries(right);
        let inserted_ptr: *mut pair<PropertyKey, KnaMapValueNodePtrValueNodePtr> = if pos <= MIN_KEYS {
            for i in 0..MIN_KEYS {
                rt::new_at(
                    right_entries.add(i),
                    pair::<PropertyKey, KnaMapValueNodePtrValueNodePtr>::new_move::<false, (), (), (), false>(
                        left_entries.add(MIN_KEYS + i),
                    ),
                );
                pair::<PropertyKey, KnaMapValueNodePtrValueNodePtr>::destroy::<(), 0>(left_entries.add(MIN_KEYS + i));
            }
            (*right).base.num_keys = MIN_KEYS as u16;
            (*leaf).base.num_keys = MIN_KEYS as u16;
            Self::insert_into_non_full_leaf_kna_map_pool::<*mut ValueNode, KnaMapLeafNode<*mut ValueNode, *mut ValueNode>>(
                leaf, pos, k, args,
            )
        } else {
            let split = MIN_KEYS + 1;
            let right_initial: usize = 8 - (MIN_KEYS + 1);
            for i in 0..right_initial {
                rt::new_at(
                    right_entries.add(i),
                    pair::<PropertyKey, KnaMapValueNodePtrValueNodePtr>::new_move::<false, (), (), (), false>(
                        left_entries.add(split + i),
                    ),
                );
                pair::<PropertyKey, KnaMapValueNodePtrValueNodePtr>::destroy::<(), 0>(left_entries.add(split + i));
            }
            (*leaf).base.num_keys = split as u16;
            (*right).base.num_keys = right_initial as u16;
            Self::insert_into_non_full_leaf_kna_map_pool::<*mut ValueNode, KnaMapLeafNode<*mut ValueNode, *mut ValueNode>>(
                right,
                pos - split,
                k,
                args,
            )
        };
        let mut up_key = *<KnaMapLeafNode<PropertyKey, KnaMapValueNodePtrValueNodePtr>>::key(right, 0);
        let mut up_child = right as *mut KnaMapTreeNodeBase<PropertyKey, KnaMapValueNodePtrValueNodePtr>;
        let mut d = (depth as i32).wrapping_sub(1);
        while d >= 0 {
            {
                let parent = (*(path as *mut KnaMapPathEntryValueNodePtrKnaMap).offset(d as isize)).parent;
                let idx = (*(path as *mut KnaMapPathEntryValueNodePtrKnaMap).offset(d as isize)).child_idx as usize;
                let p_count = (*parent).base.num_keys as usize;
                if p_count < 8 {
                    let p_keys = KnaMapInternalNodeValueNodePtrKnaMap::keys(parent);
                    let mut i = p_count;
                    while i > idx {
                        Self::set_key(parent, i, *p_keys.add(i - 1));
                        *(&raw mut (*parent).children
                            as *mut *mut KnaMapTreeNodeBase<PropertyKey, KnaMapValueNodePtrValueNodePtr>)
                            .add(i.wrapping_add(1)) = *(&raw mut (*parent).children
                            as *mut *mut KnaMapTreeNodeBase<PropertyKey, KnaMapValueNodePtrValueNodePtr>)
                            .add(i);
                        i -= 1;
                    }
                    Self::set_key(parent, idx, up_key);
                    *(&raw mut (*parent).children
                        as *mut *mut KnaMapTreeNodeBase<PropertyKey, KnaMapValueNodePtrValueNodePtr>)
                        .add(idx + 1) = up_child;
                    (*parent).base.num_keys = (p_count + 1) as u16;
                    return PairPropertyKey::with_u1(inserted_ptr, true);
                }
                // Split full InternalNode `parent`.
                rt::local!(tmp_keys_buf, rt::Align8<[i8; 72]>);
                let tmp_keys = launder::<*mut PropertyKey>(&raw mut (*tmp_keys_buf).0 as *mut PropertyKey);
                rt::local!(tmp_children, [*mut KnaMapTreeNodeBase<PropertyKey, KnaMapValueNodePtrValueNodePtr>; 10]);
                let p_keys = KnaMapInternalNodeValueNodePtrKnaMap::keys(parent) as *const PropertyKey;
                for i in 0..idx {
                    rt::new_at(tmp_keys.add(i), *p_keys.add(i));
                    *(tmp_children as *mut *mut KnaMapTreeNodeBase<PropertyKey, KnaMapValueNodePtrValueNodePtr>)
                        .add(i) = *(&raw mut (*parent).children
                        as *mut *mut KnaMapTreeNodeBase<PropertyKey, KnaMapValueNodePtrValueNodePtr>)
                        .add(i);
                }
                *(tmp_children as *mut *mut KnaMapTreeNodeBase<PropertyKey, KnaMapValueNodePtrValueNodePtr>).add(idx) =
                    *(&raw mut (*parent).children
                        as *mut *mut KnaMapTreeNodeBase<PropertyKey, KnaMapValueNodePtrValueNodePtr>)
                        .add(idx);
                rt::new_at(tmp_keys.add(idx), up_key);
                *(tmp_children as *mut *mut KnaMapTreeNodeBase<PropertyKey, KnaMapValueNodePtrValueNodePtr>)
                    .add(idx + 1) = up_child;
                for i in idx..8 {
                    rt::new_at(tmp_keys.add(i + 1), *p_keys.add(i));
                    *(tmp_children as *mut *mut KnaMapTreeNodeBase<PropertyKey, KnaMapValueNodePtrValueNodePtr>)
                        .add(i + 2) = *(&raw mut (*parent).children
                        as *mut *mut KnaMapTreeNodeBase<PropertyKey, KnaMapValueNodePtrValueNodePtr>)
                        .add(i + 1);
                }
                (*parent).base.num_keys = MIN_KEYS as u16;
                for i in 0..MIN_KEYS {
                    Self::set_key(parent, i, *tmp_keys.add(i));
                    *(&raw mut (*parent).children
                        as *mut *mut KnaMapTreeNodeBase<PropertyKey, KnaMapValueNodePtrValueNodePtr>)
                        .add(i) = *(tmp_children
                        as *mut *mut KnaMapTreeNodeBase<PropertyKey, KnaMapValueNodePtrValueNodePtr>)
                        .add(i);
                }
                (*parent).children[4] = (*tmp_children)[4];
                let right_internal = Self::alloc_internal(this);
                (*right_internal).base.num_keys = MIN_KEYS as u16;
                for i in 0..MIN_KEYS {
                    Self::set_key(right_internal, i, *tmp_keys.add(MIN_KEYS + 1 + i));
                    *(&raw mut (*right_internal).children
                        as *mut *mut KnaMapTreeNodeBase<PropertyKey, KnaMapValueNodePtrValueNodePtr>)
                        .add(i) = *(tmp_children
                        as *mut *mut KnaMapTreeNodeBase<PropertyKey, KnaMapValueNodePtrValueNodePtr>)
                        .add(MIN_KEYS + 1 + i);
                }
                (*right_internal).children[4] = (*tmp_children)[9];
                up_key = *tmp_keys.add(MIN_KEYS);
                up_child = right_internal as *mut KnaMapTreeNodeBase<PropertyKey, KnaMapValueNodePtrValueNodePtr>;
            }
            d -= 1;
        }
        check_lt!(depth.wrapping_add(1));
        let new_root = Self::alloc_internal(this);
        (*new_root).base.num_keys = 1;
        Self::set_key(new_root, 0, up_key);
        (*new_root).children[0] = (*this).root;
        (*new_root).children[1] = up_child;
        (*this).root = new_root as *mut KnaMapTreeNodeBase<PropertyKey, KnaMapValueNodePtrValueNodePtr>;
        PairPropertyKey::with_u1(inserted_ptr, true)
    }
}

impl<Value: Copy> KnaMap<*mut ValueNode, Value, 8, 9> {
    #[inline]
    pub unsafe fn destructively_merge_with_value_node_ptr_kna_map<MergeFunc: Copy>(
        this: *mut Self,
        rhs: *const Self,
        merge: *mut MergeFunc,
        keep_lhs_only: *mut NeverKeepLhsOnly,
    ) where
        SmallVector<*mut KnaMapTreeNodeBase<*mut ValueNode, Value>, 64>: rt::Destroy,
        SmallVector<*mut KnaMapLeafNode<*mut ValueNode, Value>, 64>: rt::Destroy,
        Self: Release<*mut ValueNode, Value, 8>
            + CanSkipSharedRange<
                KnaMapConstIterator<*mut ValueNode, Value, 8, KnaMapLeafNode<*mut ValueNode, Value>, 9>,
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
            KnaMapLeafNode<*mut ValueNode, Value>,
            MergeFunc,
            NeverKeepLhsOnly,
            9,
        >: Call_8<
                Value,
                KnaMapDestructivelyMergeWithClosure_3<*mut ValueNode, Value, 8, MergeFunc, NeverKeepLhsOnly, Self>,
            > + Call_8<
                Value,
                KnaMapDestructivelyMergeWithClosure_4<
                    *mut ValueNode,
                    Value,
                    8,
                    MergeFunc,
                    NeverKeepLhsOnly,
                    KnaMapLeafNode<*mut ValueNode, Value>,
                    Self,
                >,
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
            && <Self as CanSkipSharedRange<
                KnaMapConstIterator<*mut ValueNode, Value, 8, KnaMapLeafNode<*mut ValueNode, Value>, 9>,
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
                _of: std::marker::PhantomData,
            };
        let process_leaf = KnaMapDestructivelyMergeWithClosure::<
            *mut ValueNode,
            Value,
            8,
            MergeFunc,
            NeverKeepLhsOnly,
            KnaMapLeafNode<*mut ValueNode, Value>,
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
            let mut leaf = (*this).root as *mut KnaMapLeafNode<*mut ValueNode, Value>;
            let old_count = (*leaf).base.num_keys as usize;
            let write_idx = <KnaMapDestructivelyMergeWithClosure<
                *mut ValueNode,
                Value,
                8,
                MergeFunc,
                NeverKeepLhsOnly,
                KnaMapLeafNode<*mut ValueNode, Value>,
                MergeFunc,
                NeverKeepLhsOnly,
                9,
            > as Call_8<
                Value,
                KnaMapDestructivelyMergeWithClosure_3<*mut ValueNode, Value, 8, MergeFunc, NeverKeepLhsOnly, Self>,
            >>::call(
                &raw const process_leaf,
                &raw mut leaf,
                (*leaf).base.ref_count == 1,
                &mut KnaMapDestructivelyMergeWithClosure_3::<
                    *mut ValueNode,
                    Value,
                    8,
                    MergeFunc,
                    NeverKeepLhsOnly,
                    KnaMap<*mut ValueNode, Value, 8, 9>,
                > {
                    this_: this,
                    _of: std::marker::PhantomData,
                },
            );
            if write_idx == old_count {
                return;
            }
            if write_idx == 0 {
                Self::release(this, (*this).root);
                (*this).root = std::ptr::null_mut::<KnaMapTreeNodeBase<*mut ValueNode, Value>>();
                (*this).size = 0;
                return;
            }
            (*leaf).base.num_keys = write_idx as u16;
            (*this).size = write_idx as u32;
            return;
        }
        rt::object!(
            SmallVector<*mut KnaMapLeafNode<*mut ValueNode, Value>, 64>,
            old_leaves = <SmallVector<*mut KnaMapLeafNode<*mut ValueNode, Value>, 64>>::construct_7()
        );
        Self::collect_leaves((*this).root, old_leaves);
        rt::object!(
            SmallVector<*mut KnaMapLeafNode<*mut ValueNode, Value>, 64>,
            out_leaves = <SmallVector<*mut KnaMapLeafNode<*mut ValueNode, Value>, 64>>::construct_7()
        );
        let mut tree_detached = false;
        let mut leaf_idx: usize = 0;
        let mut ensure_detached = KnaMapDestructivelyMergeWithClosure_5::<
            *mut ValueNode,
            Value,
            8,
            MergeFunc,
            NeverKeepLhsOnly,
            KnaMapLeafNode<*mut ValueNode, Value>,
            KnaMap<*mut ValueNode, Value, 8, 9>,
        > {
            tree_detached: &raw mut tree_detached,
            old_leaves,
            this_: this,
            out_leaves,
            leaf_idx: &raw mut leaf_idx,
            _of: std::marker::PhantomData,
        };
        let mut new_total_size: usize = 0;
        while leaf_idx < <SmallVector<*mut KnaMapLeafNode<*mut ValueNode, Value>, 64>>::size(old_leaves) {
            'next: {
                let mut leaf =
                    *<SmallVector<*mut KnaMapLeafNode<*mut ValueNode, Value>, 64>>::index(old_leaves, leaf_idx);
                let old_count = (*leaf).base.num_keys as usize;
                let first_k = <KnaMapLeafNode<*mut ValueNode, Value>>::key(leaf, 0);
                while KnaMapConstIterator::<*mut ValueNode, Value, 8, KnaMapLeafNode<*mut ValueNode, Value>, 9>::ne(&raw const rhs_it, &raw const rhs_end) && (*KnaMapConstIterator::<*mut ValueNode, Value, 8, KnaMapLeafNode<*mut ValueNode, Value>, 9>::arrow(&raw const rhs_it)).first < *first_k {
                    KnaMapConstIterator::<*mut ValueNode, Value, 8, KnaMapLeafNode<*mut ValueNode, Value>, 9>::inc(&raw mut rhs_it);
                }
                if KnaMapConstIterator::<*mut ValueNode, Value, 8, KnaMapLeafNode<*mut ValueNode, Value>, 9>::ne(&raw const rhs_it, &raw const rhs_end) && KnaMapConstIterator::<*mut ValueNode, Value, 8, KnaMapLeafNode<*mut ValueNode, Value>, 9>::current_leaf(&raw const rhs_it) == leaf as *const KnaMapLeafNode<*mut ValueNode, Value> && <Self as CanSkipSharedRange<*mut pair<*mut ValueNode, Value>, *mut MergeFunc, true, false, MergeFunc>>::can_skip_shared_range(<KnaMapLeafNode<*mut ValueNode, Value>>::entries(leaf), <KnaMapLeafNode<*mut ValueNode, Value>>::entries(leaf).add(old_count), merge) {
                    KnaMapConstIterator::<*mut ValueNode, Value, 8, KnaMapLeafNode<*mut ValueNode, Value>, 9>::skip_current_leaf(&raw mut rhs_it);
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
                    KnaMapLeafNode<*mut ValueNode, Value>,
                    MergeFunc,
                    NeverKeepLhsOnly,
                    9,
                > as Call_8<
                    Value,
                    KnaMapDestructivelyMergeWithClosure_4<
                        *mut ValueNode,
                        Value,
                        8,
                        MergeFunc,
                        NeverKeepLhsOnly,
                        KnaMapLeafNode<*mut ValueNode, Value>,
                        Self,
                    >,
                >>::call(
                    &raw const process_leaf,
                    &raw mut leaf,
                    tree_detached && (*leaf).base.ref_count == 1,
                    &mut KnaMapDestructivelyMergeWithClosure_4::<
                        *mut ValueNode,
                        Value,
                        8,
                        MergeFunc,
                        NeverKeepLhsOnly,
                        KnaMapLeafNode<*mut ValueNode, Value>,
                        KnaMap<*mut ValueNode, Value, 8, 9>,
                    > {
                        ensure_detached: &raw mut ensure_detached,
                        this_: this,
                        _of: std::marker::PhantomData,
                    },
                );
                if write_idx == 0 {
                    KnaMapDestructivelyMergeWithClosure_5::<
                        *mut ValueNode,
                        Value,
                        8,
                        MergeFunc,
                        NeverKeepLhsOnly,
                        KnaMapLeafNode<*mut ValueNode, Value>,
                        KnaMap<*mut ValueNode, Value, 8, 9>,
                    >::call(&raw const ensure_detached);
                    Self::release(this, leaf as *mut KnaMapTreeNodeBase<*mut ValueNode, Value>);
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
        node: *const KnaMapInternalNode<*mut ValueNode, Value, 8, 9>,
        k: *const *mut ValueNode,
    ) -> usize {
        let mut i: usize = 0;
        let count = (*node).base.num_keys as usize;
        let keys = KnaMapInternalNode::<*mut ValueNode, Value, 8, 9>::keys_const(node);
        while i < count && *k >= *keys.add(i) {
            i += 1;
        }
        i
    }

    #[inline]
    pub unsafe fn lower_bound(leaf: *const KnaMapLeafNode<*mut ValueNode, Value>, k: *const *mut ValueNode) -> usize {
        let mut i: usize = 0;
        let count = (*leaf).base.num_keys as usize;
        let entries = <KnaMapLeafNode<*mut ValueNode, Value>>::entries_const(leaf);
        while i < count && (*entries.add(i)).first < *k {
            i += 1;
        }
        i
    }

    #[inline]
    pub unsafe fn find_const_iterator(
        this: *const Self,
        k: *const *mut ValueNode,
    ) -> KnaMapConstIterator<*mut ValueNode, Value, 8, KnaMapLeafNode<*mut ValueNode, Value>, 9> {
        if (*this).root.is_null() {
            return {
                rt::local!(v = KnaMapConstIterator::<*mut ValueNode, Value, 8, KnaMapLeafNode<*mut ValueNode, Value>, 9>::construct());
                *v
            };
        }
        let mut curr = (*this).root as *const KnaMapTreeNodeBase<*mut ValueNode, Value>;
        while !(*curr).is_leaf {
            let internal = curr as *const KnaMapInternalNode<*mut ValueNode, Value, 8, 9>;
            curr = *(&raw const (*internal).children as *const *mut KnaMapTreeNodeBase<*mut ValueNode, Value>)
                .add(Self::find_child_index(internal, k));
        }
        let leaf = curr as *const KnaMapLeafNode<*mut ValueNode, Value>;
        let pos = Self::lower_bound(leaf, k);
        if pos < (*leaf).base.num_keys as usize && *<KnaMapLeafNode<*mut ValueNode, Value>>::key(leaf, pos) == *k {
            return {
                rt::local!(v = KnaMapConstIterator::<*mut ValueNode, Value, 8, KnaMapLeafNode<*mut ValueNode, Value>, 9>::construct_with_leaf(leaf, pos as u16));
                *v
            };
        }
        {
            rt::local!(v = KnaMapConstIterator::<*mut ValueNode, Value, 8, KnaMapLeafNode<*mut ValueNode, Value>, 9>::construct());
            *v
        }
    }

    #[inline]
    pub unsafe fn insert_impl(this: *mut Self, k: *const *mut ValueNode) -> pair<*mut pair<*mut ValueNode, Value>, bool>
    where
        Self: InsertIntoNonFullLeaf_3<Value> + UnshareLeaf<*mut ValueNode, Value, 8>,
    {
        if (*this).root.is_null() {
            let mut leaf = Self::alloc_leaf(this);
            let res = <Self as InsertIntoNonFullLeaf_3<Value>>::insert_into_non_full_leaf(leaf, 0, k);
            (*this).root = leaf as *mut KnaMapTreeNodeBase<*mut ValueNode, Value>;
            (*this).size = 1;
            return pair::with_u1(res, true);
        }
        rt::local!(path, [KnaMapPathEntry<*mut ValueNode, Value, 8, 9>; MAX_DEPTH]);
        let mut depth: usize = 0;
        let mut curr = (*this).root;
        while !(*curr).is_leaf {
            let internal = curr as *mut KnaMapInternalNode<*mut ValueNode, Value, 8, 9>;
            let idx = Self::find_child_index(internal, k);
            *(path as *mut KnaMapPathEntry<*mut ValueNode, Value, 8, 9>).add(depth) =
                KnaMapPathEntry::<*mut ValueNode, Value, 8, 9> {
                    parent: internal,
                    child_idx: idx as u16,
                    _of: std::marker::PhantomData,
                };
            depth = depth.wrapping_add(1);
            curr = *(&raw mut (*internal).children as *mut *mut KnaMapTreeNodeBase<*mut ValueNode, Value>).add(idx);
        }
        let mut leaf = curr as *mut KnaMapLeafNode<*mut ValueNode, Value>;
        let pos = Self::lower_bound(leaf, k);
        leaf = Self::unshare_path_to_leaf(this, path as *mut KnaMapPathEntry<*mut ValueNode, Value, 8, 9>, depth, leaf);
        if pos < (*leaf).base.num_keys as usize && *<KnaMapLeafNode<*mut ValueNode, Value>>::key(leaf, pos) == *k {
            return pair::with_u1(<KnaMapLeafNode<*mut ValueNode, Value>>::entries(leaf).add(pos), false);
        }
        (*this).size = (*this).size.wrapping_add(1);
        if (*leaf).base.num_keys < 8 {
            return pair::with_u1(
                <Self as InsertIntoNonFullLeaf_3<Value>>::insert_into_non_full_leaf(leaf, pos, k),
                true,
            );
        }
        // Split full leaf into `leaf` (left) and `right`.
        let right = Self::alloc_leaf(this);
        let left_entries = <KnaMapLeafNode<*mut ValueNode, Value>>::entries(leaf);
        let right_entries = <KnaMapLeafNode<*mut ValueNode, Value>>::entries(right);
        let inserted_ptr: *mut pair<*mut ValueNode, Value> = if pos <= MIN_KEYS {
            for i in 0..MIN_KEYS {
                rt::new_at(right_entries.add(i), *left_entries.add(MIN_KEYS + i));
            }
            (*right).base.num_keys = MIN_KEYS as u16;
            (*leaf).base.num_keys = MIN_KEYS as u16;
            <Self as InsertIntoNonFullLeaf_3<Value>>::insert_into_non_full_leaf(leaf, pos, k)
        } else {
            let split = MIN_KEYS + 1;
            let right_initial: usize = 8 - (MIN_KEYS + 1);
            for i in 0..right_initial {
                rt::new_at(right_entries.add(i), *left_entries.add(split + i));
            }
            (*leaf).base.num_keys = split as u16;
            (*right).base.num_keys = right_initial as u16;
            <Self as InsertIntoNonFullLeaf_3<Value>>::insert_into_non_full_leaf(right, pos - split, k)
        };
        let mut up_key = *<KnaMapLeafNode<*mut ValueNode, Value>>::key(right, 0);
        let mut up_child = right as *mut KnaMapTreeNodeBase<*mut ValueNode, Value>;
        let mut d = (depth as i32).wrapping_sub(1);
        while d >= 0 {
            {
                let parent = (*(path as *mut KnaMapPathEntry<*mut ValueNode, Value, 8, 9>).offset(d as isize)).parent;
                let idx = (*(path as *mut KnaMapPathEntry<*mut ValueNode, Value, 8, 9>).offset(d as isize)).child_idx
                    as usize;
                let p_count = (*parent).base.num_keys as usize;
                if p_count < 8 {
                    let p_keys = KnaMapInternalNode::<*mut ValueNode, Value, 8, 9>::keys(parent);
                    let mut i = p_count;
                    while i > idx {
                        Self::set_key(parent, i, *p_keys.add(i - 1));
                        *(&raw mut (*parent).children as *mut *mut KnaMapTreeNodeBase<*mut ValueNode, Value>)
                            .add(i.wrapping_add(1)) = *(&raw mut (*parent).children
                            as *mut *mut KnaMapTreeNodeBase<*mut ValueNode, Value>)
                            .add(i);
                        i -= 1;
                    }
                    Self::set_key(parent, idx, up_key);
                    *(&raw mut (*parent).children as *mut *mut KnaMapTreeNodeBase<*mut ValueNode, Value>)
                        .add(idx + 1) = up_child;
                    (*parent).base.num_keys = (p_count + 1) as u16;
                    return pair::with_u1(inserted_ptr, true);
                }
                // Split full InternalNode `parent`.
                rt::local!(tmp_keys_buf, rt::Align8<[i8; 72]>);
                let tmp_keys = launder::<*mut *mut ValueNode>(&raw mut (*tmp_keys_buf).0 as *mut *mut ValueNode);
                rt::local!(tmp_children, [*mut KnaMapTreeNodeBase<*mut ValueNode, Value>; 10]);
                let p_keys = KnaMapInternalNode::<*mut ValueNode, Value, 8, 9>::keys(parent) as *const *mut ValueNode;
                for i in 0..idx {
                    rt::new_at(tmp_keys.add(i), *p_keys.add(i));
                    *(tmp_children as *mut *mut KnaMapTreeNodeBase<*mut ValueNode, Value>).add(i) =
                        *(&raw mut (*parent).children as *mut *mut KnaMapTreeNodeBase<*mut ValueNode, Value>).add(i);
                }
                *(tmp_children as *mut *mut KnaMapTreeNodeBase<*mut ValueNode, Value>).add(idx) =
                    *(&raw mut (*parent).children as *mut *mut KnaMapTreeNodeBase<*mut ValueNode, Value>).add(idx);
                rt::new_at(tmp_keys.add(idx), up_key);
                *(tmp_children as *mut *mut KnaMapTreeNodeBase<*mut ValueNode, Value>).add(idx + 1) = up_child;
                for i in idx..8 {
                    rt::new_at(tmp_keys.add(i + 1), *p_keys.add(i));
                    *(tmp_children as *mut *mut KnaMapTreeNodeBase<*mut ValueNode, Value>).add(i + 2) =
                        *(&raw mut (*parent).children as *mut *mut KnaMapTreeNodeBase<*mut ValueNode, Value>)
                            .add(i + 1);
                }
                (*parent).base.num_keys = MIN_KEYS as u16;
                for i in 0..MIN_KEYS {
                    Self::set_key(parent, i, *tmp_keys.add(i));
                    *(&raw mut (*parent).children as *mut *mut KnaMapTreeNodeBase<*mut ValueNode, Value>).add(i) =
                        *(tmp_children as *mut *mut KnaMapTreeNodeBase<*mut ValueNode, Value>).add(i);
                }
                (*parent).children[4] = (*tmp_children)[4];
                let right_internal = Self::alloc_internal(this);
                (*right_internal).base.num_keys = MIN_KEYS as u16;
                for i in 0..MIN_KEYS {
                    Self::set_key(right_internal, i, *tmp_keys.add(MIN_KEYS + 1 + i));
                    *(&raw mut (*right_internal).children as *mut *mut KnaMapTreeNodeBase<*mut ValueNode, Value>)
                        .add(i) =
                        *(tmp_children as *mut *mut KnaMapTreeNodeBase<*mut ValueNode, Value>).add(MIN_KEYS + 1 + i);
                }
                (*right_internal).children[4] = (*tmp_children)[9];
                up_key = *tmp_keys.add(MIN_KEYS);
                up_child = right_internal as *mut KnaMapTreeNodeBase<*mut ValueNode, Value>;
            }
            d -= 1;
        }
        check_lt!(depth.wrapping_add(1));
        let new_root = Self::alloc_internal(this);
        (*new_root).base.num_keys = 1;
        Self::set_key(new_root, 0, up_key);
        (*new_root).children[0] = (*this).root;
        (*new_root).children[1] = up_child;
        (*this).root = new_root as *mut KnaMapTreeNodeBase<*mut ValueNode, Value>;
        pair::with_u1(inserted_ptr, true)
    }

    #[inline]
    pub unsafe fn insert_impl_value_node_ptr<Args0: Copy>(
        this: *mut Self,
        k: *const *mut ValueNode,
        args: Args0,
    ) -> pair<*mut pair<*mut ValueNode, Value>, bool>
    where
        pair<*mut ValueNode, Value>: New_3<*const *mut ValueNode, Args0>,
        Args0: ForwardAsTuple<Args0>,
        Self: UnshareLeaf<*mut ValueNode, Value, 8>,
    {
        if (*this).root.is_null() {
            let mut leaf = Self::alloc_leaf(this);
            let res = Self::insert_into_non_full_leaf::<Args0, Args0>(leaf, 0, k, args);
            (*this).root = leaf as *mut KnaMapTreeNodeBase<*mut ValueNode, Value>;
            (*this).size = 1;
            return pair::with_u1(res, true);
        }
        rt::local!(path, [KnaMapPathEntry<*mut ValueNode, Value, 8, 9>; MAX_DEPTH]);
        let mut depth: usize = 0;
        let mut curr = (*this).root;
        while !(*curr).is_leaf {
            let internal = curr as *mut KnaMapInternalNode<*mut ValueNode, Value, 8, 9>;
            let idx = Self::find_child_index(internal, k);
            *(path as *mut KnaMapPathEntry<*mut ValueNode, Value, 8, 9>).add(depth) =
                KnaMapPathEntry::<*mut ValueNode, Value, 8, 9> {
                    parent: internal,
                    child_idx: idx as u16,
                    _of: std::marker::PhantomData,
                };
            depth = depth.wrapping_add(1);
            curr = *(&raw mut (*internal).children as *mut *mut KnaMapTreeNodeBase<*mut ValueNode, Value>).add(idx);
        }
        let mut leaf = curr as *mut KnaMapLeafNode<*mut ValueNode, Value>;
        let pos = Self::lower_bound(leaf, k);
        leaf = Self::unshare_path_to_leaf(this, path as *mut KnaMapPathEntry<*mut ValueNode, Value, 8, 9>, depth, leaf);
        if pos < (*leaf).base.num_keys as usize && *<KnaMapLeafNode<*mut ValueNode, Value>>::key(leaf, pos) == *k {
            return pair::with_u1(<KnaMapLeafNode<*mut ValueNode, Value>>::entries(leaf).add(pos), false);
        }
        (*this).size = (*this).size.wrapping_add(1);
        if (*leaf).base.num_keys < 8 {
            return pair::with_u1(Self::insert_into_non_full_leaf::<Args0, Args0>(leaf, pos, k, args), true);
        }
        // Split full leaf into `leaf` (left) and `right`.
        let right = Self::alloc_leaf(this);
        let left_entries = <KnaMapLeafNode<*mut ValueNode, Value>>::entries(leaf);
        let right_entries = <KnaMapLeafNode<*mut ValueNode, Value>>::entries(right);
        let inserted_ptr: *mut pair<*mut ValueNode, Value> = if pos <= MIN_KEYS {
            for i in 0..MIN_KEYS {
                rt::new_at(right_entries.add(i), *left_entries.add(MIN_KEYS + i));
            }
            (*right).base.num_keys = MIN_KEYS as u16;
            (*leaf).base.num_keys = MIN_KEYS as u16;
            Self::insert_into_non_full_leaf::<Args0, Args0>(leaf, pos, k, args)
        } else {
            let split = MIN_KEYS + 1;
            let right_initial: usize = 8 - (MIN_KEYS + 1);
            for i in 0..right_initial {
                rt::new_at(right_entries.add(i), *left_entries.add(split + i));
            }
            (*leaf).base.num_keys = split as u16;
            (*right).base.num_keys = right_initial as u16;
            Self::insert_into_non_full_leaf::<Args0, Args0>(right, pos - split, k, args)
        };
        let mut up_key = *<KnaMapLeafNode<*mut ValueNode, Value>>::key(right, 0);
        let mut up_child = right as *mut KnaMapTreeNodeBase<*mut ValueNode, Value>;
        let mut d = (depth as i32).wrapping_sub(1);
        while d >= 0 {
            {
                let parent = (*(path as *mut KnaMapPathEntry<*mut ValueNode, Value, 8, 9>).offset(d as isize)).parent;
                let idx = (*(path as *mut KnaMapPathEntry<*mut ValueNode, Value, 8, 9>).offset(d as isize)).child_idx
                    as usize;
                let p_count = (*parent).base.num_keys as usize;
                if p_count < 8 {
                    let p_keys = KnaMapInternalNode::<*mut ValueNode, Value, 8, 9>::keys(parent);
                    let mut i = p_count;
                    while i > idx {
                        Self::set_key(parent, i, *p_keys.add(i - 1));
                        *(&raw mut (*parent).children as *mut *mut KnaMapTreeNodeBase<*mut ValueNode, Value>)
                            .add(i.wrapping_add(1)) = *(&raw mut (*parent).children
                            as *mut *mut KnaMapTreeNodeBase<*mut ValueNode, Value>)
                            .add(i);
                        i -= 1;
                    }
                    Self::set_key(parent, idx, up_key);
                    *(&raw mut (*parent).children as *mut *mut KnaMapTreeNodeBase<*mut ValueNode, Value>)
                        .add(idx + 1) = up_child;
                    (*parent).base.num_keys = (p_count + 1) as u16;
                    return pair::with_u1(inserted_ptr, true);
                }
                // Split full InternalNode `parent`.
                rt::local!(tmp_keys_buf, rt::Align8<[i8; 72]>);
                let tmp_keys = launder::<*mut *mut ValueNode>(&raw mut (*tmp_keys_buf).0 as *mut *mut ValueNode);
                rt::local!(tmp_children, [*mut KnaMapTreeNodeBase<*mut ValueNode, Value>; 10]);
                let p_keys = KnaMapInternalNode::<*mut ValueNode, Value, 8, 9>::keys(parent) as *const *mut ValueNode;
                for i in 0..idx {
                    rt::new_at(tmp_keys.add(i), *p_keys.add(i));
                    *(tmp_children as *mut *mut KnaMapTreeNodeBase<*mut ValueNode, Value>).add(i) =
                        *(&raw mut (*parent).children as *mut *mut KnaMapTreeNodeBase<*mut ValueNode, Value>).add(i);
                }
                *(tmp_children as *mut *mut KnaMapTreeNodeBase<*mut ValueNode, Value>).add(idx) =
                    *(&raw mut (*parent).children as *mut *mut KnaMapTreeNodeBase<*mut ValueNode, Value>).add(idx);
                rt::new_at(tmp_keys.add(idx), up_key);
                *(tmp_children as *mut *mut KnaMapTreeNodeBase<*mut ValueNode, Value>).add(idx + 1) = up_child;
                for i in idx..8 {
                    rt::new_at(tmp_keys.add(i + 1), *p_keys.add(i));
                    *(tmp_children as *mut *mut KnaMapTreeNodeBase<*mut ValueNode, Value>).add(i + 2) =
                        *(&raw mut (*parent).children as *mut *mut KnaMapTreeNodeBase<*mut ValueNode, Value>)
                            .add(i + 1);
                }
                (*parent).base.num_keys = MIN_KEYS as u16;
                for i in 0..MIN_KEYS {
                    Self::set_key(parent, i, *tmp_keys.add(i));
                    *(&raw mut (*parent).children as *mut *mut KnaMapTreeNodeBase<*mut ValueNode, Value>).add(i) =
                        *(tmp_children as *mut *mut KnaMapTreeNodeBase<*mut ValueNode, Value>).add(i);
                }
                (*parent).children[4] = (*tmp_children)[4];
                let right_internal = Self::alloc_internal(this);
                (*right_internal).base.num_keys = MIN_KEYS as u16;
                for i in 0..MIN_KEYS {
                    Self::set_key(right_internal, i, *tmp_keys.add(MIN_KEYS + 1 + i));
                    *(&raw mut (*right_internal).children as *mut *mut KnaMapTreeNodeBase<*mut ValueNode, Value>)
                        .add(i) =
                        *(tmp_children as *mut *mut KnaMapTreeNodeBase<*mut ValueNode, Value>).add(MIN_KEYS + 1 + i);
                }
                (*right_internal).children[4] = (*tmp_children)[9];
                up_key = *tmp_keys.add(MIN_KEYS);
                up_child = right_internal as *mut KnaMapTreeNodeBase<*mut ValueNode, Value>;
            }
            d -= 1;
        }
        check_lt!(depth.wrapping_add(1));
        let new_root = Self::alloc_internal(this);
        (*new_root).base.num_keys = 1;
        Self::set_key(new_root, 0, up_key);
        (*new_root).children[0] = (*this).root;
        (*new_root).children[1] = up_child;
        (*this).root = new_root as *mut KnaMapTreeNodeBase<*mut ValueNode, Value>;
        pair::with_u1(inserted_ptr, true)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct KnaMapDestructivelyMergeWithClosure_6<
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
    KnaMapDestructivelyMergeWithClosure_6<Key, Value, MAX_KEYS, MergeFunc, KeepLhsOnlyFunc, T>
{
    #[inline]
    pub unsafe fn call<U: Copy>(this: *const Self, k: U, v: *mut Value) -> bool
    where
        T: maglev_known_node_aspects::Call_6<U, Value>,
    {
        !<T as maglev_known_node_aspects::Call_6<U, Value>>::call((*this).keep_lhs_only, k, v)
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
        T: maglev_known_node_aspects::Call<U, V, W>,
    {
        let keep_value = <T as maglev_known_node_aspects::Call<U, V, W>>::call((*this).merge, k, lhs_val, rhs_val);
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
        let mut keep_value = (*(*this).merge).call::<Key>(k, *lhs_val, rhs_val);
        if !keep_value && !(*lhs_val).is_null() && !rhs_val.is_null() {
            let l = ValueNode::unwrap_identities(*lhs_val);
            let r = ValueNode::unwrap_identities(rhs_val);
            if l != *lhs_val || r != rhs_val {
                *lhs_val = l;
                keep_value = (*(*this).merge).call::<Key>(k, *lhs_val, r);
            }
        }
        keep_value
    }
}

impl<MergeFunc: Copy>
    KnaMapDestructivelyMergeWithClosure_2<tuple_2<*mut ValueNode, i32>, *mut ValueNode, 8, MergeFunc, NeverKeepLhsOnly>
{
    #[inline]
    pub unsafe fn call_value_node_2(
        this: *const Self,
        k: *const tuple_2<*mut ValueNode, i32>,
        lhs_val: *mut *mut ValueNode,
        rhs_val: *const *mut ValueNode,
    ) -> bool
    where
        MergeFunc: maglev_known_node_aspects::Call_3,
    {
        let mut keep_value =
            <MergeFunc as maglev_known_node_aspects::Call_3>::call((*this).merge, *k, *lhs_val, *rhs_val);
        if !keep_value && !(*lhs_val).is_null() && !(*rhs_val).is_null() {
            let l = ValueNode::unwrap_identities(*lhs_val);
            let r = ValueNode::unwrap_identities(*rhs_val);
            if l != *lhs_val || r != *rhs_val {
                *lhs_val = l;
                keep_value = <MergeFunc as maglev_known_node_aspects::Call_3>::call((*this).merge, *k, *lhs_val, r);
            }
        }
        keep_value
    }
}

impl KnaMapDestructivelyMergeWithClosureValueNodePtrMergeForLoopClosureValueNodePtr {
    #[inline]
    pub unsafe fn call_merge_for_loop_closure(
        this: *const Self,
        k: *const *mut ValueNode,
        lhs_val: *mut *mut ValueNode,
        rhs_val: *const *mut ValueNode,
    ) -> bool {
        let mut keep_value = KnownNodeAspectsMergeForLoopClosure_6::call((*this).merge, *k, *lhs_val, *rhs_val);
        if !keep_value && !(*lhs_val).is_null() && !(*rhs_val).is_null() {
            let l = ValueNode::unwrap_identities(*lhs_val);
            let r = ValueNode::unwrap_identities(*rhs_val);
            if l != *lhs_val || r != *rhs_val {
                *lhs_val = l;
                keep_value = KnownNodeAspectsMergeForLoopClosure_6::call((*this).merge, *k, *lhs_val, r);
            }
        }
        keep_value
    }
}

impl KnaMapDestructivelyMergeWithClosureValueNodePtrMergeForLoopClosureRef_2 {
    #[inline]
    pub unsafe fn call_merge_for_loop_closure_ref(
        this: *const Self,
        k: *const *mut ValueNode,
        lhs_val: *mut *mut ValueNode,
        rhs_val: *const *mut ValueNode,
    ) -> bool {
        let mut keep_value = KnownNodeAspectsMergeForLoopClosure_3::call((*this).merge, *k, lhs_val, *rhs_val);
        if !keep_value && !(*lhs_val).is_null() && !(*rhs_val).is_null() {
            let l = ValueNode::unwrap_identities(*lhs_val);
            let r = ValueNode::unwrap_identities(*rhs_val);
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
    pub _of: std::marker::PhantomData<(Value, MergeFunc, KeepLhsOnlyFunc)>,
}

#[cfg(feature = "unittests")]
impl<const MAX_KEYS: usize, const N: usize>
    KnaMapDestructivelyMergeWithClosure<
        i32,
        i32,
        MAX_KEYS,
        KnaMapTestRunRandomizedDifferentialAgainstStdMapClosure_3<KnaMap_2<i32, i32, MAX_KEYS, N>>,
        NeverKeepLhsOnly,
        KnaMapLeafNode_2<i32, i32, MAX_KEYS>,
        KnaMapTestRunRandomizedDifferentialAgainstStdMapClosure_3<KnaMap_2<i32, i32, MAX_KEYS, N>>,
        NeverKeepLhsOnly,
        N,
    >
{
    #[inline]
    pub unsafe fn call_2<unshare_fn_auto: Copy>(
        this: *const Self,
        leaf: *mut *mut KnaMapLeafNode_2<i32, i32, MAX_KEYS>,
        mut unshared: bool,
        unshare_fn: *mut unshare_fn_auto,
    ) -> usize
    where
        unshare_fn_auto: Call_3<i32, i32, MAX_KEYS>,
    {
        let old_count = (**leaf).base.num_keys as usize;
        let mut write_idx: usize = 0;
        for i in 0..old_count {
            let k = KnaMapLeafNode_2::<i32, i32, MAX_KEYS>::key(*leaf, i);
            while KnaMapConstIterator::<i32, i32, MAX_KEYS, KnaMapLeafNode_2<i32, i32, MAX_KEYS>, N>::ne(
                (*this).rhs_it,
                (*this).rhs_end,
            ) && (*KnaMapConstIterator::<i32, i32, MAX_KEYS, KnaMapLeafNode_2<i32, i32, MAX_KEYS>, N>::arrow(
                (*this).rhs_it,
            ))
            .first
                < *k
            {
                KnaMapConstIterator::<i32, i32, MAX_KEYS, KnaMapLeafNode_2<i32, i32, MAX_KEYS>, N>::inc_2(
                    (*this).rhs_it,
                );
            }
            let has_rhs = KnaMapConstIterator::<i32, i32, MAX_KEYS, KnaMapLeafNode_2<i32, i32, MAX_KEYS>, N>::ne(
                (*this).rhs_it,
                (*this).rhs_end,
            )
                && (*KnaMapConstIterator::<i32, i32, MAX_KEYS, KnaMapLeafNode_2<i32, i32, MAX_KEYS>, N>::arrow(
                    (*this).rhs_it,
                ))
                .first
                    == *k;
            let rhs_val_ptr: *const i32 = if has_rhs {
                &raw const (*KnaMapConstIterator::<i32, i32, MAX_KEYS, KnaMapLeafNode_2<i32, i32, MAX_KEYS>, N>::arrow(
                    (*this).rhs_it,
                ))
                .second
            } else {
                std::ptr::null::<i32>()
            };
            if has_rhs {
                KnaMapConstIterator::<i32, i32, MAX_KEYS, KnaMapLeafNode_2<i32, i32, MAX_KEYS>, N>::inc_2(
                    (*this).rhs_it,
                );
            }
            if !has_rhs {
                continue;
            }
            if !unshared {
                let mut temp_val = *KnaMapLeafNode_2::<i32, i32, MAX_KEYS>::value(*leaf, i);
                let keep: bool = if has_rhs {
                    <KnaMapDestructivelyMergeWithClosure_2<
                        i32,
                        i32,
                        MAX_KEYS,
                        KnaMapTestRunRandomizedDifferentialAgainstStdMapClosure_3<KnaMap_2<i32, i32, MAX_KEYS, N>>,
                        NeverKeepLhsOnly,
                    >>::call::<*const i32, *mut i32, *const i32>(
                        (*this).eval_entry, k, &raw mut temp_val, rhs_val_ptr
                    )
                } else {
                    (*(*this).keep_lhs_only).call::<i32, i32>(k, &raw mut temp_val)
                };
                if !keep {
                    continue;
                }
                if write_idx == i
                    && KnaMap_2::<i32, i32, MAX_KEYS, N>::value_equals(
                        temp_val,
                        *KnaMapLeafNode_2::<i32, i32, MAX_KEYS>::value(*leaf, i),
                    )
                {
                    write_idx += 1;
                    continue;
                }
                <unshare_fn_auto as Call_3<i32, i32, MAX_KEYS>>::call(unshare_fn, leaf);
                unshared = true;
                if write_idx != i {
                    (*KnaMapLeafNode_2::<i32, i32, MAX_KEYS>::entries(*leaf).add(write_idx)).first =
                        *KnaMapLeafNode_2::<i32, i32, MAX_KEYS>::key(*leaf, i);
                }
                *KnaMapLeafNode_2::<i32, i32, MAX_KEYS>::value(*leaf, {
                    let v = write_idx;
                    write_idx = v.wrapping_add(1);
                    v
                }) = temp_val;
                continue;
            }
            let keep: bool = if has_rhs {
                <KnaMapDestructivelyMergeWithClosure_2<
                    i32,
                    i32,
                    MAX_KEYS,
                    KnaMapTestRunRandomizedDifferentialAgainstStdMapClosure_3<KnaMap_2<i32, i32, MAX_KEYS, N>>,
                    NeverKeepLhsOnly,
                >>::call::<*const i32, *mut i32, *const i32>(
                    (*this).eval_entry,
                    k,
                    KnaMapLeafNode_2::<i32, i32, MAX_KEYS>::value(*leaf, i),
                    rhs_val_ptr,
                )
            } else {
                (*(*this).keep_lhs_only).call::<i32, i32>(k, KnaMapLeafNode_2::<i32, i32, MAX_KEYS>::value(*leaf, i))
            };
            if keep {
                if write_idx != i {
                    pair::<i32, i32>::assign_move(
                        KnaMapLeafNode_2::<i32, i32, MAX_KEYS>::entries(*leaf).add(write_idx),
                        KnaMapLeafNode_2::<i32, i32, MAX_KEYS>::entries(*leaf).add(i),
                    );
                }
                write_idx = write_idx.wrapping_add(1);
            }
        }
        if !unshared && write_idx > 0 && write_idx < old_count {
            <unshare_fn_auto as Call_3<i32, i32, MAX_KEYS>>::call(unshare_fn, leaf);
        }
        write_idx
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
        KnaMapLeafNode_2<i32, i32, MAX_KEYS>,
        KnaMapTestRunRandomizedDifferentialAgainstStdMapClosure<KnaMap_2<i32, i32, MAX_KEYS, N>>,
        KnaMapTestRunRandomizedDifferentialAgainstStdMapClosure_2<KnaMap_2<i32, i32, MAX_KEYS, N>>,
        N,
    >
{
    #[inline]
    pub unsafe fn call<unshare_fn_auto: Copy>(
        this: *const Self,
        leaf: *mut *mut KnaMapLeafNode_2<i32, i32, MAX_KEYS>,
        mut unshared: bool,
        unshare_fn: *mut unshare_fn_auto,
    ) -> usize
    where
        unshare_fn_auto: Call_3<i32, i32, MAX_KEYS>,
    {
        let old_count = (**leaf).base.num_keys as usize;
        let mut write_idx: usize = 0;
        for i in 0..old_count {
            let k = KnaMapLeafNode_2::<i32, i32, MAX_KEYS>::key(*leaf, i);
            while KnaMapConstIterator::<i32, i32, MAX_KEYS, KnaMapLeafNode_2<i32, i32, MAX_KEYS>, N>::ne(
                (*this).rhs_it,
                (*this).rhs_end,
            ) && (*KnaMapConstIterator::<i32, i32, MAX_KEYS, KnaMapLeafNode_2<i32, i32, MAX_KEYS>, N>::arrow(
                (*this).rhs_it,
            ))
            .first
                < *k
            {
                KnaMapConstIterator::<i32, i32, MAX_KEYS, KnaMapLeafNode_2<i32, i32, MAX_KEYS>, N>::inc_2(
                    (*this).rhs_it,
                );
            }
            let has_rhs = KnaMapConstIterator::<i32, i32, MAX_KEYS, KnaMapLeafNode_2<i32, i32, MAX_KEYS>, N>::ne(
                (*this).rhs_it,
                (*this).rhs_end,
            )
                && (*KnaMapConstIterator::<i32, i32, MAX_KEYS, KnaMapLeafNode_2<i32, i32, MAX_KEYS>, N>::arrow(
                    (*this).rhs_it,
                ))
                .first
                    == *k;
            let rhs_val_ptr: *const i32 = if has_rhs {
                &raw const (*KnaMapConstIterator::<i32, i32, MAX_KEYS, KnaMapLeafNode_2<i32, i32, MAX_KEYS>, N>::arrow(
                    (*this).rhs_it,
                ))
                .second
            } else {
                std::ptr::null::<i32>()
            };
            if has_rhs {
                KnaMapConstIterator::<i32, i32, MAX_KEYS, KnaMapLeafNode_2<i32, i32, MAX_KEYS>, N>::inc_2(
                    (*this).rhs_it,
                );
            }
            if !unshared {
                let mut temp_val = *KnaMapLeafNode_2::<i32, i32, MAX_KEYS>::value(*leaf, i);
                let keep: bool = if has_rhs {
                    <KnaMapDestructivelyMergeWithClosure_2<
                        i32,
                        i32,
                        MAX_KEYS,
                        KnaMapTestRunRandomizedDifferentialAgainstStdMapClosure<KnaMap_2<i32, i32, MAX_KEYS, N>>,
                        KnaMapTestRunRandomizedDifferentialAgainstStdMapClosure_2<KnaMap_2<i32, i32, MAX_KEYS, N>>,
                    >>::call::<*const i32, *mut i32, i32>(
                        (*this).eval_entry, k, &raw mut temp_val, *rhs_val_ptr
                    )
                } else {
                    KnaMapTestRunRandomizedDifferentialAgainstStdMapClosure_2::<KnaMap_2<i32, i32, MAX_KEYS, N>>::call(
                        (*this).keep_lhs_only,
                        k,
                        &raw mut temp_val,
                    )
                };
                if !keep {
                    continue;
                }
                if write_idx == i
                    && KnaMap_2::<i32, i32, MAX_KEYS, N>::value_equals(
                        temp_val,
                        *KnaMapLeafNode_2::<i32, i32, MAX_KEYS>::value(*leaf, i),
                    )
                {
                    write_idx += 1;
                    continue;
                }
                <unshare_fn_auto as Call_3<i32, i32, MAX_KEYS>>::call(unshare_fn, leaf);
                unshared = true;
                if write_idx != i {
                    (*KnaMapLeafNode_2::<i32, i32, MAX_KEYS>::entries(*leaf).add(write_idx)).first =
                        *KnaMapLeafNode_2::<i32, i32, MAX_KEYS>::key(*leaf, i);
                }
                *KnaMapLeafNode_2::<i32, i32, MAX_KEYS>::value(*leaf, {
                    let v = write_idx;
                    write_idx = v.wrapping_add(1);
                    v
                }) = temp_val;
                continue;
            }
            let keep: bool = if has_rhs {
                <KnaMapDestructivelyMergeWithClosure_2<
                    i32,
                    i32,
                    MAX_KEYS,
                    KnaMapTestRunRandomizedDifferentialAgainstStdMapClosure<KnaMap_2<i32, i32, MAX_KEYS, N>>,
                    KnaMapTestRunRandomizedDifferentialAgainstStdMapClosure_2<KnaMap_2<i32, i32, MAX_KEYS, N>>,
                >>::call::<*const i32, *mut i32, i32>(
                    (*this).eval_entry,
                    k,
                    KnaMapLeafNode_2::<i32, i32, MAX_KEYS>::value(*leaf, i),
                    *rhs_val_ptr,
                )
            } else {
                KnaMapTestRunRandomizedDifferentialAgainstStdMapClosure_2::<KnaMap_2<i32, i32, MAX_KEYS, N>>::call(
                    (*this).keep_lhs_only,
                    k,
                    KnaMapLeafNode_2::<i32, i32, MAX_KEYS>::value(*leaf, i),
                )
            };
            if keep {
                if write_idx != i {
                    pair::<i32, i32>::assign_move(
                        KnaMapLeafNode_2::<i32, i32, MAX_KEYS>::entries(*leaf).add(write_idx),
                        KnaMapLeafNode_2::<i32, i32, MAX_KEYS>::entries(*leaf).add(i),
                    );
                }
                write_idx = write_idx.wrapping_add(1);
            }
        }
        if !unshared && write_idx > 0 && write_idx < old_count {
            <unshare_fn_auto as Call_3<i32, i32, MAX_KEYS>>::call(unshare_fn, leaf);
        }
        write_idx
    }
}

impl KnaMapDestructivelyMergeWithClosureI32DefaultMergeFunc_2 {
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn call_3<unshare_fn_auto: Copy>(
        this: *const Self,
        leaf: *mut *mut KnaMapLeafNodeI32,
        mut unshared: bool,
        unshare_fn: *mut unshare_fn_auto,
    ) -> usize
    where
        unshare_fn_auto: Call_3<i32, i32, 4>,
    {
        let old_count = (**leaf).base.num_keys as usize;
        let mut write_idx: usize = 0;
        for i in 0..old_count {
            let k = KnaMapLeafNodeI32::key(*leaf, i);
            while KnaMapConstIteratorI32_4::ne((*this).rhs_it, (*this).rhs_end)
                && (*KnaMapConstIteratorI32_4::arrow((*this).rhs_it)).first < *k
            {
                KnaMapConstIteratorI32_4::inc_2((*this).rhs_it);
            }
            let has_rhs = KnaMapConstIteratorI32_4::ne((*this).rhs_it, (*this).rhs_end)
                && (*KnaMapConstIteratorI32_4::arrow((*this).rhs_it)).first == *k;
            let rhs_val_ptr: *const i32 = if has_rhs {
                &raw const (*KnaMapConstIteratorI32_4::arrow((*this).rhs_it)).second
            } else {
                std::ptr::null::<i32>()
            };
            if has_rhs {
                KnaMapConstIteratorI32_4::inc_2((*this).rhs_it);
            }
            if !has_rhs {
                continue;
            }
            if !unshared {
                let mut temp_val = *KnaMapLeafNodeI32::value(*leaf, i);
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
                if write_idx == i && KnaMapI32_4::value_equals(temp_val, *KnaMapLeafNodeI32::value(*leaf, i)) {
                    write_idx += 1;
                    continue;
                }
                <unshare_fn_auto as Call_3<i32, i32, 4>>::call(unshare_fn, leaf);
                unshared = true;
                if write_idx != i {
                    (*KnaMapLeafNodeI32::entries(*leaf).add(write_idx)).first = *KnaMapLeafNodeI32::key(*leaf, i);
                }
                *KnaMapLeafNodeI32::value(*leaf, {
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
                    *KnaMapLeafNodeI32::value(*leaf, i),
                    *rhs_val_ptr,
                )
            } else {
                (*(*this).keep_lhs_only).call::<i32, i32>(k, KnaMapLeafNodeI32::value(*leaf, i))
            };
            if keep {
                if write_idx != i {
                    pair::<i32, i32>::assign_move(
                        KnaMapLeafNodeI32::entries(*leaf).add(write_idx),
                        KnaMapLeafNodeI32::entries(*leaf).add(i),
                    );
                }
                write_idx = write_idx.wrapping_add(1);
            }
        }
        if !unshared && write_idx > 0 && write_idx < old_count {
            <unshare_fn_auto as Call_3<i32, i32, 4>>::call(unshare_fn, leaf);
        }
        write_idx
    }
}

#[cfg(feature = "unittests")]
impl KnaMapDestructivelyMergeWithClosureMockNodeInfo_3 {
    #[inline]
    pub unsafe fn call_3<unshare_fn_auto: Copy>(
        this: *const Self,
        leaf: *mut *mut KnaMapLeafNodeMockNodeInfo,
        mut unshared: bool,
        unshare_fn: *mut unshare_fn_auto,
    ) -> usize
    where
        unshare_fn_auto: Call_3<i32, MockNodeInfo, 4>,
    {
        let old_count = (**leaf).base.num_keys as usize;
        let mut write_idx: usize = 0;
        for i in 0..old_count {
            let k = KnaMapLeafNodeMockNodeInfo::key(*leaf, i);
            while KnaMapConstIteratorMockNodeInfo::ne((*this).rhs_it, (*this).rhs_end)
                && (*KnaMapConstIteratorMockNodeInfo::arrow((*this).rhs_it)).first < *k
            {
                KnaMapConstIteratorMockNodeInfo::inc_2((*this).rhs_it);
            }
            let has_rhs = KnaMapConstIteratorMockNodeInfo::ne((*this).rhs_it, (*this).rhs_end)
                && (*KnaMapConstIteratorMockNodeInfo::arrow((*this).rhs_it)).first == *k;
            let rhs_val_ptr: *const MockNodeInfo = if has_rhs {
                &raw const (*KnaMapConstIteratorMockNodeInfo::arrow((*this).rhs_it)).second
            } else {
                std::ptr::null::<MockNodeInfo>()
            };
            if has_rhs {
                KnaMapConstIteratorMockNodeInfo::inc_2((*this).rhs_it);
            }
            if !has_rhs {
                continue;
            }
            if !unshared {
                let mut temp_val = *KnaMapLeafNodeMockNodeInfo::value(*leaf, i);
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
                    && KnaMapMockNodeInfo::value_equals_mock_node_info(
                        temp_val,
                        *KnaMapLeafNodeMockNodeInfo::value(*leaf, i),
                    )
                {
                    write_idx += 1;
                    continue;
                }
                <unshare_fn_auto as Call_3<i32, MockNodeInfo, 4>>::call(unshare_fn, leaf);
                unshared = true;
                if write_idx != i {
                    (*KnaMapLeafNodeMockNodeInfo::entries(*leaf).add(write_idx)).first =
                        *KnaMapLeafNodeMockNodeInfo::key(*leaf, i);
                }
                MockNodeInfo::assign_move(KnaMapLeafNodeMockNodeInfo::value(*leaf, write_idx), &raw mut temp_val);
                write_idx = write_idx.wrapping_add(1);
                continue;
            }
            let keep: bool = if has_rhs {
                KnaMapDestructivelyMergeWithClosureMockNodeInfo::call::<
                    *const i32,
                    *mut MockNodeInfo,
                    *const MockNodeInfo,
                >((*this).eval_entry, k, KnaMapLeafNodeMockNodeInfo::value(*leaf, i), rhs_val_ptr)
            } else {
                (*(*this).keep_lhs_only).call::<i32, MockNodeInfo>(k, KnaMapLeafNodeMockNodeInfo::value(*leaf, i))
            };
            if keep {
                if write_idx != i {
                    pair::<i32, MockNodeInfo>::assign_move(
                        KnaMapLeafNodeMockNodeInfo::entries(*leaf).add(write_idx),
                        KnaMapLeafNodeMockNodeInfo::entries(*leaf).add(i),
                    );
                }
                write_idx = write_idx.wrapping_add(1);
            }
        }
        if !unshared && write_idx > 0 && write_idx < old_count {
            <unshare_fn_auto as Call_3<i32, MockNodeInfo, 4>>::call(unshare_fn, leaf);
        }
        write_idx
    }
}

#[cfg(feature = "unittests")]
impl KnaMapDestructivelyMergeWithClosureMockNodeInfo_4 {
    #[inline]
    pub unsafe fn call_3<unshare_fn_auto: Copy>(
        this: *const Self,
        leaf: *mut *mut KnaMapLeafNodeMockNodeInfo,
        mut unshared: bool,
        unshare_fn: *mut unshare_fn_auto,
    ) -> usize
    where
        unshare_fn_auto: Call_3<i32, MockNodeInfo, 4>,
    {
        let old_count = (**leaf).base.num_keys as usize;
        let mut write_idx: usize = 0;
        for i in 0..old_count {
            let k = KnaMapLeafNodeMockNodeInfo::key(*leaf, i);
            while KnaMapConstIteratorMockNodeInfo::ne((*this).rhs_it, (*this).rhs_end)
                && (*KnaMapConstIteratorMockNodeInfo::arrow((*this).rhs_it)).first < *k
            {
                KnaMapConstIteratorMockNodeInfo::inc_2((*this).rhs_it);
            }
            let has_rhs = KnaMapConstIteratorMockNodeInfo::ne((*this).rhs_it, (*this).rhs_end)
                && (*KnaMapConstIteratorMockNodeInfo::arrow((*this).rhs_it)).first == *k;
            let rhs_val_ptr: *const MockNodeInfo = if has_rhs {
                &raw const (*KnaMapConstIteratorMockNodeInfo::arrow((*this).rhs_it)).second
            } else {
                std::ptr::null::<MockNodeInfo>()
            };
            if has_rhs {
                KnaMapConstIteratorMockNodeInfo::inc_2((*this).rhs_it);
            }
            if !has_rhs {
                continue;
            }
            if !unshared {
                let mut temp_val = *KnaMapLeafNodeMockNodeInfo::value(*leaf, i);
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
                    && KnaMapMockNodeInfo::value_equals_mock_node_info(
                        temp_val,
                        *KnaMapLeafNodeMockNodeInfo::value(*leaf, i),
                    )
                {
                    write_idx += 1;
                    continue;
                }
                <unshare_fn_auto as Call_3<i32, MockNodeInfo, 4>>::call(unshare_fn, leaf);
                unshared = true;
                if write_idx != i {
                    (*KnaMapLeafNodeMockNodeInfo::entries(*leaf).add(write_idx)).first =
                        *KnaMapLeafNodeMockNodeInfo::key(*leaf, i);
                }
                MockNodeInfo::assign_move(KnaMapLeafNodeMockNodeInfo::value(*leaf, write_idx), &raw mut temp_val);
                write_idx = write_idx.wrapping_add(1);
                continue;
            }
            let keep: bool = if has_rhs {
                KnaMapDestructivelyMergeWithClosureMockNodeInfo_2::call::<*const i32, MockNodeInfo, *const MockNodeInfo>(
                    (*this).eval_entry,
                    k,
                    *KnaMapLeafNodeMockNodeInfo::value(*leaf, i),
                    rhs_val_ptr,
                )
            } else {
                (*(*this).keep_lhs_only).call::<i32, MockNodeInfo>(k, KnaMapLeafNodeMockNodeInfo::value(*leaf, i))
            };
            if keep {
                if write_idx != i {
                    pair::<i32, MockNodeInfo>::assign_move(
                        KnaMapLeafNodeMockNodeInfo::entries(*leaf).add(write_idx),
                        KnaMapLeafNodeMockNodeInfo::entries(*leaf).add(i),
                    );
                }
                write_idx = write_idx.wrapping_add(1);
            }
        }
        if !unshared && write_idx > 0 && write_idx < old_count {
            <unshare_fn_auto as Call_3<i32, MockNodeInfo, 4>>::call(unshare_fn, leaf);
        }
        write_idx
    }
}

#[cfg(feature = "unittests")]
impl KnaMapDestructivelyMergeWithClosureI32KnaMap_2 {
    #[inline]
    pub unsafe fn call_3<unshare_fn_auto: Copy>(
        this: *const Self,
        leaf: *mut *mut KnaMapLeafNodeI32KnaMap,
        mut unshared: bool,
        unshare_fn: *mut unshare_fn_auto,
    ) -> usize
    where
        unshare_fn_auto: Call<i32, KnaMapI32_4, 4>,
    {
        let old_count = (**leaf).base.num_keys as usize;
        let mut write_idx: usize = 0;
        for i in 0..old_count {
            let k = KnaMapLeafNodeI32KnaMap::key(*leaf, i);
            while KnaMapConstIteratorI32KnaMap::ne((*this).rhs_it, (*this).rhs_end)
                && (*KnaMapConstIteratorI32KnaMap::arrow((*this).rhs_it)).first < *k
            {
                KnaMapConstIteratorI32KnaMap::inc((*this).rhs_it);
            }
            let has_rhs = KnaMapConstIteratorI32KnaMap::ne((*this).rhs_it, (*this).rhs_end)
                && (*KnaMapConstIteratorI32KnaMap::arrow((*this).rhs_it)).first == *k;
            let rhs_val_ptr: *const KnaMapI32_4 = if has_rhs {
                &raw const (*KnaMapConstIteratorI32KnaMap::arrow((*this).rhs_it)).second
            } else {
                std::ptr::null::<KnaMapI32_4>()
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
                    && KnaMapI32_4::is_shared_with(KnaMapLeafNodeI32KnaMap::value(*leaf, i), rhs_val_ptr)
                    && !KnaMapI32_4::empty(KnaMapLeafNodeI32KnaMap::value(*leaf, i))
                {
                    if write_idx != i {
                        <unshare_fn_auto as Call<i32, KnaMapI32_4, 4>>::call(unshare_fn, leaf);
                        unshared = true;
                        pair::<i32, KnaMapI32_4>::assign_move_pair_move(
                            KnaMapLeafNodeI32KnaMap::entries(*leaf).add(write_idx),
                            KnaMapLeafNodeI32KnaMap::entries(*leaf).add(i),
                        );
                    }
                    write_idx = write_idx.wrapping_add(1);
                    continue;
                }
                rt::scoped!(KnaMapI32_4, temp_val = KnaMapI32_4::new_copy(KnaMapLeafNodeI32KnaMap::value(*leaf, i)));
                let keep: bool = if has_rhs {
                    KnaMapDestructivelyMergeWithClosureI32KnaMap::call::<*const i32, *mut KnaMapI32_4, *const KnaMapI32_4>(
                        (*this).eval_entry,
                        k,
                        &raw mut temp_val,
                        rhs_val_ptr,
                    )
                } else {
                    (*(*this).keep_lhs_only).call::<i32, KnaMapI32_4>(k, &raw mut temp_val)
                };
                if !keep {
                    continue;
                }
                if write_idx == i
                    && KnaMapI32KnaMap::value_equals_kna_map(
                        &raw const temp_val,
                        KnaMapLeafNodeI32KnaMap::value(*leaf, i),
                    )
                {
                    write_idx += 1;
                    continue;
                }
                <unshare_fn_auto as Call<i32, KnaMapI32_4, 4>>::call(unshare_fn, leaf);
                unshared = true;
                if write_idx != i {
                    (*KnaMapLeafNodeI32KnaMap::entries(*leaf).add(write_idx)).first =
                        *KnaMapLeafNodeI32KnaMap::key(*leaf, i);
                }
                KnaMapI32_4::assign_move(KnaMapLeafNodeI32KnaMap::value(*leaf, write_idx), &raw mut temp_val);
                write_idx = write_idx.wrapping_add(1);
                continue;
            }
            let keep: bool = if has_rhs {
                KnaMapDestructivelyMergeWithClosureI32KnaMap::call::<*const i32, *mut KnaMapI32_4, *const KnaMapI32_4>(
                    (*this).eval_entry,
                    k,
                    KnaMapLeafNodeI32KnaMap::value(*leaf, i),
                    rhs_val_ptr,
                )
            } else {
                (*(*this).keep_lhs_only).call::<i32, KnaMapI32_4>(k, KnaMapLeafNodeI32KnaMap::value(*leaf, i))
            };
            if keep {
                if write_idx != i {
                    pair::<i32, KnaMapI32_4>::assign_move_pair_move(
                        KnaMapLeafNodeI32KnaMap::entries(*leaf).add(write_idx),
                        KnaMapLeafNodeI32KnaMap::entries(*leaf).add(i),
                    );
                }
                write_idx = write_idx.wrapping_add(1);
            }
        }
        if !unshared && write_idx > 0 && write_idx < old_count {
            <unshare_fn_auto as Call<i32, KnaMapI32_4, 4>>::call(unshare_fn, leaf);
        }
        write_idx
    }
}

impl KnaMapDestructivelyMergeWithClosureValueNodePtrDefaultMergeFuncValueNodePtrPair_2 {
    #[inline]
    pub unsafe fn call_3<unshare_fn_auto: Copy>(
        this: *const Self,
        leaf: *mut *mut KnaMapLeafNodeValueNodeValueNodePtrPair,
        mut unshared: bool,
        unshare_fn: *mut unshare_fn_auto,
    ) -> usize
    where
        unshare_fn_auto: Call<pair<*mut ValueNode, *mut ValueNode>, *mut ValueNode, 8>,
    {
        let old_count = (**leaf).base.num_keys as usize;
        let mut write_idx: usize = 0;
        for i in 0..old_count {
            let k = KnaMapLeafNodeValueNodeValueNodePtrPair::key(*leaf, i);
            while KnaMapConstIteratorValueNodePtrValueNodePtrPair::ne((*this).rhs_it, (*this).rhs_end)
                && lt_strong_ordering_2(
                    cmp::<*mut ValueNode, *mut ValueNode>(
                        (*KnaMapConstIteratorValueNodePtrValueNodePtrPair::arrow((*this).rhs_it)).first,
                        *k,
                    ),
                    CmpUnspecifiedParam { _empty: 0 },
                )
            {
                KnaMapConstIteratorValueNodePtrValueNodePtrPair::inc((*this).rhs_it);
            }
            let has_rhs = KnaMapConstIteratorValueNodePtrValueNodePtrPair::ne((*this).rhs_it, (*this).rhs_end)
                && eq_value_node((*KnaMapConstIteratorValueNodePtrValueNodePtrPair::arrow((*this).rhs_it)).first, *k);
            let rhs_val_ptr: *const *mut ValueNode = if has_rhs {
                &raw const (*KnaMapConstIteratorValueNodePtrValueNodePtrPair::arrow((*this).rhs_it)).second
            } else {
                std::ptr::null::<*mut ValueNode>()
            };
            if has_rhs {
                KnaMapConstIteratorValueNodePtrValueNodePtrPair::inc((*this).rhs_it);
            }
            if !has_rhs {
                continue;
            }
            if !unshared {
                let mut temp_val = *KnaMapLeafNodeValueNodeValueNodePtrPair::value(*leaf, i);
                let keep: bool = if has_rhs {
                    KnaMapDestructivelyMergeWithClosureValueNodePtrDefaultMergeFuncValueNodePtrPair::call_value_node(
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
                    && KnaMapValueNodePtrValueNodePtrPair::value_equals(
                        temp_val,
                        *KnaMapLeafNodeValueNodeValueNodePtrPair::value(*leaf, i),
                    )
                {
                    write_idx += 1;
                    continue;
                }
                <unshare_fn_auto as Call<pair<*mut ValueNode, *mut ValueNode>, *mut ValueNode, 8>>::call(
                    unshare_fn, leaf,
                );
                unshared = true;
                if write_idx != i {
                    pair::<*mut ValueNode, *mut ValueNode>::assign(
                        &raw mut (*KnaMapLeafNodeValueNodeValueNodePtrPair::entries(*leaf).add(write_idx)).first,
                        KnaMapLeafNodeValueNodeValueNodePtrPair::key(*leaf, i),
                    );
                }
                *KnaMapLeafNodeValueNodeValueNodePtrPair::value(*leaf, {
                    let v = write_idx;
                    write_idx = v.wrapping_add(1);
                    v
                }) = temp_val;
                continue;
            }
            let keep: bool = if has_rhs {
                KnaMapDestructivelyMergeWithClosureValueNodePtrDefaultMergeFuncValueNodePtrPair::call_value_node(
                    (*this).eval_entry,
                    k,
                    KnaMapLeafNodeValueNodeValueNodePtrPair::value(*leaf, i),
                    *rhs_val_ptr,
                )
            } else {
                (*(*this).keep_lhs_only).call::<pair<*mut ValueNode, *mut ValueNode>, *mut ValueNode>(
                    k,
                    KnaMapLeafNodeValueNodeValueNodePtrPair::value(*leaf, i),
                )
            };
            if keep {
                if write_idx != i {
                    PairValueNodePtrPair::assign_move_pair_move_2(
                        KnaMapLeafNodeValueNodeValueNodePtrPair::entries(*leaf).add(write_idx),
                        KnaMapLeafNodeValueNodeValueNodePtrPair::entries(*leaf).add(i),
                    );
                }
                write_idx = write_idx.wrapping_add(1);
            }
        }
        if !unshared && write_idx > 0 && write_idx < old_count {
            <unshare_fn_auto as Call<pair<*mut ValueNode, *mut ValueNode>, *mut ValueNode, 8>>::call(unshare_fn, leaf);
        }
        write_idx
    }
}

impl<MergeFunc: Copy>
    KnaMapDestructivelyMergeWithClosure<
        tuple_2<*mut ValueNode, i32>,
        *mut ValueNode,
        8,
        MergeFunc,
        NeverKeepLhsOnly,
        KnaMapLeafNodeValueNodeValueNodePtrTuple,
        MergeFunc,
        NeverKeepLhsOnly,
        9,
    >
{
    #[inline]
    pub unsafe fn call_4<unshare_fn_auto: Copy>(
        this: *const Self,
        leaf: *mut *mut KnaMapLeafNodeValueNodeValueNodePtrTuple,
        mut unshared: bool,
        unshare_fn: *mut unshare_fn_auto,
    ) -> usize
    where
        MergeFunc: maglev_known_node_aspects::Call_3,
        unshare_fn_auto: Call<tuple_2<*mut ValueNode, i32>, *mut ValueNode, 8>,
    {
        let old_count = (**leaf).base.num_keys as usize;
        let mut write_idx: usize = 0;
        for i in 0..old_count {
            let k = KnaMapLeafNodeValueNodeValueNodePtrTuple::key(*leaf, i);
            while KnaMapConstIteratorValueNodePtrValueNodePtrTuple::ne((*this).rhs_it, (*this).rhs_end)
                && lt_strong_ordering_2(
                    cmp_value_node(
                        &raw const (*KnaMapConstIteratorValueNodePtrValueNodePtrTuple::arrow((*this).rhs_it)).first,
                        k,
                    ),
                    CmpUnspecifiedParam { _empty: 0 },
                )
            {
                KnaMapConstIteratorValueNodePtrValueNodePtrTuple::inc((*this).rhs_it);
            }
            let has_rhs = KnaMapConstIteratorValueNodePtrValueNodePtrTuple::ne((*this).rhs_it, (*this).rhs_end)
                && eq_i32(
                    &raw const (*KnaMapConstIteratorValueNodePtrValueNodePtrTuple::arrow((*this).rhs_it)).first,
                    k,
                );
            let rhs_val_ptr: *const *mut ValueNode = if has_rhs {
                &raw const (*KnaMapConstIteratorValueNodePtrValueNodePtrTuple::arrow((*this).rhs_it)).second
            } else {
                std::ptr::null::<*mut ValueNode>()
            };
            if has_rhs {
                KnaMapConstIteratorValueNodePtrValueNodePtrTuple::inc((*this).rhs_it);
            }
            if !has_rhs {
                continue;
            }
            if !unshared {
                let mut temp_val = *KnaMapLeafNodeValueNodeValueNodePtrTuple::value(*leaf, i);
                let keep: bool = if has_rhs {
                    <KnaMapDestructivelyMergeWithClosure_2<
                        tuple_2<*mut ValueNode, i32>,
                        *mut ValueNode,
                        8,
                        MergeFunc,
                        NeverKeepLhsOnly,
                    >>::call_value_node_2((*this).eval_entry, k, &raw mut temp_val, rhs_val_ptr)
                } else {
                    (*(*this).keep_lhs_only).call::<tuple_2<*mut ValueNode, i32>, *mut ValueNode>(k, &raw mut temp_val)
                };
                if !keep {
                    continue;
                }
                if write_idx == i
                    && KnaMapValueNodePtrValueNodePtrTuple::value_equals(
                        temp_val,
                        *KnaMapLeafNodeValueNodeValueNodePtrTuple::value(*leaf, i),
                    )
                {
                    write_idx += 1;
                    continue;
                }
                <unshare_fn_auto as Call<tuple_2<*mut ValueNode, i32>, *mut ValueNode, 8>>::call(unshare_fn, leaf);
                unshared = true;
                if write_idx != i {
                    tuple_2::<*mut ValueNode, i32>::assign(
                        &raw mut (*KnaMapLeafNodeValueNodeValueNodePtrTuple::entries(*leaf).add(write_idx)).first,
                        KnaMapLeafNodeValueNodeValueNodePtrTuple::key(*leaf, i),
                    );
                }
                *KnaMapLeafNodeValueNodeValueNodePtrTuple::value(*leaf, {
                    let v = write_idx;
                    write_idx = v.wrapping_add(1);
                    v
                }) = temp_val;
                continue;
            }
            let keep: bool = if has_rhs {
                <KnaMapDestructivelyMergeWithClosure_2<
                    tuple_2<*mut ValueNode, i32>,
                    *mut ValueNode,
                    8,
                    MergeFunc,
                    NeverKeepLhsOnly,
                >>::call_value_node_2(
                    (*this).eval_entry,
                    k,
                    KnaMapLeafNodeValueNodeValueNodePtrTuple::value(*leaf, i),
                    rhs_val_ptr,
                )
            } else {
                (*(*this).keep_lhs_only).call::<tuple_2<*mut ValueNode, i32>, *mut ValueNode>(
                    k,
                    KnaMapLeafNodeValueNodeValueNodePtrTuple::value(*leaf, i),
                )
            };
            if keep {
                if write_idx != i {
                    PairValueNodePtrTuple::assign_move_pair_move_2(
                        KnaMapLeafNodeValueNodeValueNodePtrTuple::entries(*leaf).add(write_idx),
                        KnaMapLeafNodeValueNodeValueNodePtrTuple::entries(*leaf).add(i),
                    );
                }
                write_idx = write_idx.wrapping_add(1);
            }
        }
        if !unshared && write_idx > 0 && write_idx < old_count {
            <unshare_fn_auto as Call<tuple_2<*mut ValueNode, i32>, *mut ValueNode, 8>>::call(unshare_fn, leaf);
        }
        write_idx
    }
}

impl KnaMapDestructivelyMergeWithClosureValueNodePtrDefaultMergeFuncValueNodePtrTuple_2 {
    #[inline]
    pub unsafe fn call_3<unshare_fn_auto: Copy>(
        this: *const Self,
        leaf: *mut *mut KnaMapLeafNodeValueNodeValueNodePtrTuple,
        mut unshared: bool,
        unshare_fn: *mut unshare_fn_auto,
    ) -> usize
    where
        unshare_fn_auto: Call<tuple_2<*mut ValueNode, i32>, *mut ValueNode, 8>,
    {
        let old_count = (**leaf).base.num_keys as usize;
        let mut write_idx: usize = 0;
        for i in 0..old_count {
            let k = KnaMapLeafNodeValueNodeValueNodePtrTuple::key(*leaf, i);
            while KnaMapConstIteratorValueNodePtrValueNodePtrTuple::ne((*this).rhs_it, (*this).rhs_end)
                && lt_strong_ordering_2(
                    cmp_value_node(
                        &raw const (*KnaMapConstIteratorValueNodePtrValueNodePtrTuple::arrow((*this).rhs_it)).first,
                        k,
                    ),
                    CmpUnspecifiedParam { _empty: 0 },
                )
            {
                KnaMapConstIteratorValueNodePtrValueNodePtrTuple::inc((*this).rhs_it);
            }
            let has_rhs = KnaMapConstIteratorValueNodePtrValueNodePtrTuple::ne((*this).rhs_it, (*this).rhs_end)
                && eq_i32(
                    &raw const (*KnaMapConstIteratorValueNodePtrValueNodePtrTuple::arrow((*this).rhs_it)).first,
                    k,
                );
            let rhs_val_ptr: *const *mut ValueNode = if has_rhs {
                &raw const (*KnaMapConstIteratorValueNodePtrValueNodePtrTuple::arrow((*this).rhs_it)).second
            } else {
                std::ptr::null::<*mut ValueNode>()
            };
            if has_rhs {
                KnaMapConstIteratorValueNodePtrValueNodePtrTuple::inc((*this).rhs_it);
            }
            if !has_rhs {
                continue;
            }
            if !unshared {
                let mut temp_val = *KnaMapLeafNodeValueNodeValueNodePtrTuple::value(*leaf, i);
                let keep: bool = if has_rhs {
                    KnaMapDestructivelyMergeWithClosureValueNodePtrDefaultMergeFuncValueNodePtrTuple::call_value_node(
                        (*this).eval_entry,
                        k,
                        &raw mut temp_val,
                        *rhs_val_ptr,
                    )
                } else {
                    (*(*this).keep_lhs_only).call::<tuple_2<*mut ValueNode, i32>, *mut ValueNode>(k, &raw mut temp_val)
                };
                if !keep {
                    continue;
                }
                if write_idx == i
                    && KnaMapValueNodePtrValueNodePtrTuple::value_equals(
                        temp_val,
                        *KnaMapLeafNodeValueNodeValueNodePtrTuple::value(*leaf, i),
                    )
                {
                    write_idx += 1;
                    continue;
                }
                <unshare_fn_auto as Call<tuple_2<*mut ValueNode, i32>, *mut ValueNode, 8>>::call(unshare_fn, leaf);
                unshared = true;
                if write_idx != i {
                    tuple_2::<*mut ValueNode, i32>::assign(
                        &raw mut (*KnaMapLeafNodeValueNodeValueNodePtrTuple::entries(*leaf).add(write_idx)).first,
                        KnaMapLeafNodeValueNodeValueNodePtrTuple::key(*leaf, i),
                    );
                }
                *KnaMapLeafNodeValueNodeValueNodePtrTuple::value(*leaf, {
                    let v = write_idx;
                    write_idx = v.wrapping_add(1);
                    v
                }) = temp_val;
                continue;
            }
            let keep: bool = if has_rhs {
                KnaMapDestructivelyMergeWithClosureValueNodePtrDefaultMergeFuncValueNodePtrTuple::call_value_node(
                    (*this).eval_entry,
                    k,
                    KnaMapLeafNodeValueNodeValueNodePtrTuple::value(*leaf, i),
                    *rhs_val_ptr,
                )
            } else {
                (*(*this).keep_lhs_only).call::<tuple_2<*mut ValueNode, i32>, *mut ValueNode>(
                    k,
                    KnaMapLeafNodeValueNodeValueNodePtrTuple::value(*leaf, i),
                )
            };
            if keep {
                if write_idx != i {
                    PairValueNodePtrTuple::assign_move_pair_move_2(
                        KnaMapLeafNodeValueNodeValueNodePtrTuple::entries(*leaf).add(write_idx),
                        KnaMapLeafNodeValueNodeValueNodePtrTuple::entries(*leaf).add(i),
                    );
                }
                write_idx = write_idx.wrapping_add(1);
            }
        }
        if !unshared && write_idx > 0 && write_idx < old_count {
            <unshare_fn_auto as Call<tuple_2<*mut ValueNode, i32>, *mut ValueNode, 8>>::call(unshare_fn, leaf);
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
        KnaMapLeafNodeMockAvailableExpression,
        MergeFunc,
        NeverKeepLhsOnly,
        5,
    >
{
    #[inline]
    pub unsafe fn call_5<unshare_fn_auto: Copy>(
        this: *const Self,
        leaf: *mut *mut KnaMapLeafNodeMockAvailableExpression,
        mut unshared: bool,
        unshare_fn: *mut unshare_fn_auto,
    ) -> usize
    where
        MergeFunc: maglev_known_node_aspects::Call<*const u32, MockAvailableExpression, MockAvailableExpression>,
        unshare_fn_auto: Call_3<u32, MockAvailableExpression, 4>,
    {
        let old_count = (**leaf).base.num_keys as usize;
        let mut write_idx: usize = 0;
        for i in 0..old_count {
            let k = KnaMapLeafNodeMockAvailableExpression::key(*leaf, i);
            while KnaMapConstIteratorMockAvailableExpression::ne((*this).rhs_it, (*this).rhs_end)
                && (*KnaMapConstIteratorMockAvailableExpression::arrow((*this).rhs_it)).first < *k
            {
                KnaMapConstIteratorMockAvailableExpression::inc_2((*this).rhs_it);
            }
            let has_rhs = KnaMapConstIteratorMockAvailableExpression::ne((*this).rhs_it, (*this).rhs_end)
                && (*KnaMapConstIteratorMockAvailableExpression::arrow((*this).rhs_it)).first == *k;
            let rhs_val_ptr: *const MockAvailableExpression = if has_rhs {
                &raw const (*KnaMapConstIteratorMockAvailableExpression::arrow((*this).rhs_it)).second
            } else {
                std::ptr::null::<MockAvailableExpression>()
            };
            if has_rhs {
                KnaMapConstIteratorMockAvailableExpression::inc_2((*this).rhs_it);
            }
            if !has_rhs {
                continue;
            }
            if !unshared {
                let mut temp_val = *KnaMapLeafNodeMockAvailableExpression::value(*leaf, i);
                let keep: bool = if has_rhs {
                    <KnaMapDestructivelyMergeWithClosure_2<u32, MockAvailableExpression, 4, MergeFunc, NeverKeepLhsOnly>>::call::<*const u32, MockAvailableExpression, MockAvailableExpression>((*this).eval_entry, k, temp_val, *rhs_val_ptr)
                } else {
                    (*(*this).keep_lhs_only).call::<u32, MockAvailableExpression>(k, &raw mut temp_val)
                };
                if !keep {
                    continue;
                }
                if write_idx == i
                    && KnaMapMockAvailableExpression::value_equals_mock_available_expression(
                        temp_val,
                        *KnaMapLeafNodeMockAvailableExpression::value(*leaf, i),
                    )
                {
                    write_idx += 1;
                    continue;
                }
                <unshare_fn_auto as Call_3<u32, MockAvailableExpression, 4>>::call(unshare_fn, leaf);
                unshared = true;
                if write_idx != i {
                    (*KnaMapLeafNodeMockAvailableExpression::entries(*leaf).add(write_idx)).first =
                        *KnaMapLeafNodeMockAvailableExpression::key(*leaf, i);
                }
                *KnaMapLeafNodeMockAvailableExpression::value(*leaf, write_idx) = temp_val;
                write_idx = write_idx.wrapping_add(1);
                continue;
            }
            let keep: bool = if has_rhs {
                <KnaMapDestructivelyMergeWithClosure_2<u32, MockAvailableExpression, 4, MergeFunc, NeverKeepLhsOnly>>::call::<*const u32, MockAvailableExpression, MockAvailableExpression>((*this).eval_entry, k, *KnaMapLeafNodeMockAvailableExpression::value(*leaf, i), *rhs_val_ptr)
            } else {
                (*(*this).keep_lhs_only)
                    .call::<u32, MockAvailableExpression>(k, KnaMapLeafNodeMockAvailableExpression::value(*leaf, i))
            };
            if keep {
                if write_idx != i {
                    pair::<u32, MockAvailableExpression>::assign_move(
                        KnaMapLeafNodeMockAvailableExpression::entries(*leaf).add(write_idx),
                        KnaMapLeafNodeMockAvailableExpression::entries(*leaf).add(i),
                    );
                }
                write_idx = write_idx.wrapping_add(1);
            }
        }
        if !unshared && write_idx > 0 && write_idx < old_count {
            <unshare_fn_auto as Call_3<u32, MockAvailableExpression, 4>>::call(unshare_fn, leaf);
        }
        write_idx
    }
}

impl KnaMapDestructivelyMergeWithClosureAvailableExpression_2 {
    #[inline]
    pub unsafe fn call_3<unshare_fn_auto: Copy>(
        this: *const Self,
        leaf: *mut *mut KnaMapLeafNode<u32, AvailableExpression>,
        mut unshared: bool,
        unshare_fn: *mut unshare_fn_auto,
    ) -> usize
    where
        unshare_fn_auto: Call<u32, AvailableExpression, 8>,
    {
        let old_count = (**leaf).base.num_keys as usize;
        let mut write_idx: usize = 0;
        for i in 0..old_count {
            let k = <KnaMapLeafNode<u32, AvailableExpression>>::key(*leaf, i);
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
                let mut temp_val = *<KnaMapLeafNode<u32, AvailableExpression>>::value(*leaf, i);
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
                    && KnaMapAvailableExpression::value_equals_available_expression(
                        temp_val,
                        *<KnaMapLeafNode<u32, AvailableExpression>>::value(*leaf, i),
                    )
                {
                    write_idx += 1;
                    continue;
                }
                <unshare_fn_auto as Call<u32, AvailableExpression, 8>>::call(unshare_fn, leaf);
                unshared = true;
                if write_idx != i {
                    (*<KnaMapLeafNode<u32, AvailableExpression>>::entries(*leaf).add(write_idx)).first =
                        *<KnaMapLeafNode<u32, AvailableExpression>>::key(*leaf, i);
                }
                *<KnaMapLeafNode<u32, AvailableExpression>>::value(*leaf, write_idx) = temp_val;
                write_idx = write_idx.wrapping_add(1);
                continue;
            }
            let keep: bool = if has_rhs {
                KnaMapDestructivelyMergeWithClosureAvailableExpression::call::<
                    u32,
                    AvailableExpression,
                    *const AvailableExpression,
                >(
                    (*this).eval_entry, *k, *<KnaMapLeafNode<u32, AvailableExpression>>::value(*leaf, i), rhs_val_ptr
                )
            } else {
                (*(*this).keep_lhs_only)
                    .call::<u32, AvailableExpression>(k, <KnaMapLeafNode<u32, AvailableExpression>>::value(*leaf, i))
            };
            if keep {
                if write_idx != i {
                    pair::<u32, AvailableExpression>::assign_move(
                        <KnaMapLeafNode<u32, AvailableExpression>>::entries(*leaf).add(write_idx),
                        <KnaMapLeafNode<u32, AvailableExpression>>::entries(*leaf).add(i),
                    );
                }
                write_idx = write_idx.wrapping_add(1);
            }
        }
        if !unshared && write_idx > 0 && write_idx < old_count {
            <unshare_fn_auto as Call<u32, AvailableExpression, 8>>::call(unshare_fn, leaf);
        }
        write_idx
    }
}

impl<T: Copy>
    KnaMapDestructivelyMergeWithClosure<
        PropertyKey,
        KnaMapValueNodePtrValueNodePtr,
        8,
        *mut T,
        NeverKeepLhsOnly,
        KnaMapLeafNode<PropertyKey, KnaMapValueNodePtrValueNodePtr>,
        T,
        NeverKeepLhsOnly,
        9,
    >
{
    #[inline]
    pub unsafe fn call_6<unshare_fn_auto: Copy>(
        this: *const Self,
        leaf: *mut *mut KnaMapLeafNode<PropertyKey, KnaMapValueNodePtrValueNodePtr>,
        mut unshared: bool,
        unshare_fn: *mut unshare_fn_auto,
    ) -> usize
    where
        unshare_fn_auto: Call<PropertyKey, KnaMapValueNodePtrValueNodePtr, 8>,
        T: maglev_known_node_aspects::Call<
                PropertyKey,
                *mut KnaMapValueNodePtrValueNodePtr,
                *const KnaMapValueNodePtrValueNodePtr,
            >,
    {
        let old_count = (**leaf).base.num_keys as usize;
        let mut write_idx: usize = 0;
        for i in 0..old_count {
            let k = <KnaMapLeafNode<PropertyKey, KnaMapValueNodePtrValueNodePtr>>::key(*leaf, i);
            while KnaMapConstIteratorValueNodePtrKnaMap::ne((*this).rhs_it, (*this).rhs_end)
                && (*KnaMapConstIteratorValueNodePtrKnaMap::arrow((*this).rhs_it)).first.lt(*k)
            {
                KnaMapConstIteratorValueNodePtrKnaMap::inc((*this).rhs_it);
            }
            let has_rhs = KnaMapConstIteratorValueNodePtrKnaMap::ne((*this).rhs_it, (*this).rhs_end)
                && (*KnaMapConstIteratorValueNodePtrKnaMap::arrow((*this).rhs_it)).first.eq(*k);
            let rhs_val_ptr: *const KnaMapValueNodePtrValueNodePtr = if has_rhs {
                &raw const (*KnaMapConstIteratorValueNodePtrKnaMap::arrow((*this).rhs_it)).second
            } else {
                std::ptr::null::<KnaMapValueNodePtrValueNodePtr>()
            };
            if has_rhs {
                KnaMapConstIteratorValueNodePtrKnaMap::inc((*this).rhs_it);
            }
            if !has_rhs {
                continue;
            }
            if !unshared {
                // `clear_loaded_properties_for_key` clears an inner map in place
                // without erasing the outer entry, while `merge_loaded_properties`
                // returns `!lhs.empty()` to prune empty inner maps during merge.
                if has_rhs
                    && KnaMapValueNodePtrValueNodePtr::is_shared_with(
                        <KnaMapLeafNode<PropertyKey, KnaMapValueNodePtrValueNodePtr>>::value(*leaf, i),
                        rhs_val_ptr,
                    )
                    && !KnaMapValueNodePtrValueNodePtr::empty(<KnaMapLeafNode<
                        PropertyKey,
                        KnaMapValueNodePtrValueNodePtr,
                    >>::value(*leaf, i))
                {
                    if write_idx != i {
                        <unshare_fn_auto as Call<PropertyKey, KnaMapValueNodePtrValueNodePtr, 8>>::call(
                            unshare_fn, leaf,
                        );
                        unshared = true;
                        pair::<PropertyKey, KnaMapValueNodePtrValueNodePtr>::assign_move_pair_move(
                            <KnaMapLeafNode<PropertyKey, KnaMapValueNodePtrValueNodePtr>>::entries(*leaf)
                                .add(write_idx),
                            <KnaMapLeafNode<PropertyKey, KnaMapValueNodePtrValueNodePtr>>::entries(*leaf).add(i),
                        );
                    }
                    write_idx = write_idx.wrapping_add(1);
                    continue;
                }
                rt::scoped!(
                    KnaMapValueNodePtrValueNodePtr,
                    temp_val = KnaMapValueNodePtrValueNodePtr::new_copy(<KnaMapLeafNode<
                        PropertyKey,
                        KnaMapValueNodePtrValueNodePtr,
                    >>::value(*leaf, i))
                );
                let keep: bool = if has_rhs {
                    KnaMapDestructivelyMergeWithClosure_2::<
                        PropertyKey,
                        KnaMapValueNodePtrValueNodePtr,
                        8,
                        *mut T,
                        NeverKeepLhsOnly,
                        T,
                    >::call::<PropertyKey, *mut KnaMapValueNodePtrValueNodePtr, *const KnaMapValueNodePtrValueNodePtr>(
                        (*this).eval_entry,
                        *k,
                        &raw mut temp_val,
                        rhs_val_ptr,
                    )
                } else {
                    (*(*this).keep_lhs_only).call::<PropertyKey, KnaMapValueNodePtrValueNodePtr>(k, &raw mut temp_val)
                };
                if !keep {
                    continue;
                }
                if write_idx == i
                    && KnaMapValueNodePtrKnaMap::value_equals_kna_map(
                        &raw const temp_val,
                        <KnaMapLeafNode<PropertyKey, KnaMapValueNodePtrValueNodePtr>>::value(*leaf, i),
                    )
                {
                    write_idx += 1;
                    continue;
                }
                <unshare_fn_auto as Call<PropertyKey, KnaMapValueNodePtrValueNodePtr, 8>>::call(unshare_fn, leaf);
                unshared = true;
                if write_idx != i {
                    (*<KnaMapLeafNode<PropertyKey, KnaMapValueNodePtrValueNodePtr>>::entries(*leaf).add(write_idx))
                        .first = *<KnaMapLeafNode<PropertyKey, KnaMapValueNodePtrValueNodePtr>>::key(*leaf, i);
                }
                KnaMapValueNodePtrValueNodePtr::assign_move(
                    <KnaMapLeafNode<PropertyKey, KnaMapValueNodePtrValueNodePtr>>::value(*leaf, write_idx),
                    &raw mut temp_val,
                );
                write_idx = write_idx.wrapping_add(1);
                continue;
            }
            let keep: bool = if has_rhs {
                KnaMapDestructivelyMergeWithClosure_2::<
                    PropertyKey,
                    KnaMapValueNodePtrValueNodePtr,
                    8,
                    *mut T,
                    NeverKeepLhsOnly,
                    T,
                >::call::<PropertyKey, *mut KnaMapValueNodePtrValueNodePtr, *const KnaMapValueNodePtrValueNodePtr>(
                    (*this).eval_entry,
                    *k,
                    <KnaMapLeafNode<PropertyKey, KnaMapValueNodePtrValueNodePtr>>::value(*leaf, i),
                    rhs_val_ptr,
                )
            } else {
                (*(*this).keep_lhs_only).call::<PropertyKey, KnaMapValueNodePtrValueNodePtr>(
                    k,
                    <KnaMapLeafNode<PropertyKey, KnaMapValueNodePtrValueNodePtr>>::value(*leaf, i),
                )
            };
            if keep {
                if write_idx != i {
                    pair::<PropertyKey, KnaMapValueNodePtrValueNodePtr>::assign_move_pair_move(
                        <KnaMapLeafNode<PropertyKey, KnaMapValueNodePtrValueNodePtr>>::entries(*leaf).add(write_idx),
                        <KnaMapLeafNode<PropertyKey, KnaMapValueNodePtrValueNodePtr>>::entries(*leaf).add(i),
                    );
                }
                write_idx = write_idx.wrapping_add(1);
            }
        }
        if !unshared && write_idx > 0 && write_idx < old_count {
            <unshare_fn_auto as Call<PropertyKey, KnaMapValueNodePtrValueNodePtr, 8>>::call(unshare_fn, leaf);
        }
        write_idx
    }
}

impl KnaMapDestructivelyMergeWithClosureValueNodePtrKnaMapMergeForLoopClosureMergeForLoopClosure_3 {
    #[inline]
    pub unsafe fn call_3<unshare_fn_auto: Copy>(
        this: *const Self,
        leaf: *mut *mut KnaMapLeafNode<PropertyKey, KnaMapValueNodePtrValueNodePtr>,
        mut unshared: bool,
        unshare_fn: *mut unshare_fn_auto,
    ) -> usize
    where
        unshare_fn_auto: Call<PropertyKey, KnaMapValueNodePtrValueNodePtr, 8>,
    {
        let old_count = (**leaf).base.num_keys as usize;
        let mut write_idx: usize = 0;
        for i in 0..old_count {
            let k = <KnaMapLeafNode<PropertyKey, KnaMapValueNodePtrValueNodePtr>>::key(*leaf, i);
            while KnaMapConstIteratorValueNodePtrKnaMap::ne((*this).rhs_it, (*this).rhs_end)
                && (*KnaMapConstIteratorValueNodePtrKnaMap::arrow((*this).rhs_it)).first.lt(*k)
            {
                KnaMapConstIteratorValueNodePtrKnaMap::inc((*this).rhs_it);
            }
            let has_rhs = KnaMapConstIteratorValueNodePtrKnaMap::ne((*this).rhs_it, (*this).rhs_end)
                && (*KnaMapConstIteratorValueNodePtrKnaMap::arrow((*this).rhs_it)).first.eq(*k);
            let rhs_val_ptr: *const KnaMapValueNodePtrValueNodePtr = if has_rhs {
                &raw const (*KnaMapConstIteratorValueNodePtrKnaMap::arrow((*this).rhs_it)).second
            } else {
                std::ptr::null::<KnaMapValueNodePtrValueNodePtr>()
            };
            if has_rhs {
                KnaMapConstIteratorValueNodePtrKnaMap::inc((*this).rhs_it);
            }
            if !unshared {
                rt::scoped!(
                    KnaMapValueNodePtrValueNodePtr,
                    temp_val = KnaMapValueNodePtrValueNodePtr::new_copy(<KnaMapLeafNode<
                        PropertyKey,
                        KnaMapValueNodePtrValueNodePtr,
                    >>::value(*leaf, i))
                );
                let keep: bool = if has_rhs {
                    KnaMapDestructivelyMergeWithClosureValueNodePtrKnaMapMergeForLoopClosureMergeForLoopClosure_2::call::<
                        PropertyKey,
                        *mut KnaMapValueNodePtrValueNodePtr,
                        *const KnaMapValueNodePtrValueNodePtr,
                    >((*this).eval_entry, *k, &raw mut temp_val, rhs_val_ptr)
                } else {
                    KnownNodeAspectsMergeForLoopClosure_4::call((*this).keep_lhs_only, *k, &raw mut temp_val)
                };
                if !keep {
                    continue;
                }
                if write_idx == i
                    && KnaMapValueNodePtrKnaMap::value_equals_kna_map(
                        &raw const temp_val,
                        <KnaMapLeafNode<PropertyKey, KnaMapValueNodePtrValueNodePtr>>::value(*leaf, i),
                    )
                {
                    write_idx += 1;
                    continue;
                }
                <unshare_fn_auto as Call<PropertyKey, KnaMapValueNodePtrValueNodePtr, 8>>::call(unshare_fn, leaf);
                unshared = true;
                if write_idx != i {
                    (*<KnaMapLeafNode<PropertyKey, KnaMapValueNodePtrValueNodePtr>>::entries(*leaf).add(write_idx))
                        .first = *<KnaMapLeafNode<PropertyKey, KnaMapValueNodePtrValueNodePtr>>::key(*leaf, i);
                }
                KnaMapValueNodePtrValueNodePtr::assign_move(
                    <KnaMapLeafNode<PropertyKey, KnaMapValueNodePtrValueNodePtr>>::value(*leaf, write_idx),
                    &raw mut temp_val,
                );
                write_idx = write_idx.wrapping_add(1);
                continue;
            }
            let keep: bool = if has_rhs {
                KnaMapDestructivelyMergeWithClosureValueNodePtrKnaMapMergeForLoopClosureMergeForLoopClosure_2::call::<
                    PropertyKey,
                    *mut KnaMapValueNodePtrValueNodePtr,
                    *const KnaMapValueNodePtrValueNodePtr,
                >(
                    (*this).eval_entry,
                    *k,
                    <KnaMapLeafNode<PropertyKey, KnaMapValueNodePtrValueNodePtr>>::value(*leaf, i),
                    rhs_val_ptr,
                )
            } else {
                KnownNodeAspectsMergeForLoopClosure_4::call(
                    (*this).keep_lhs_only,
                    *k,
                    <KnaMapLeafNode<PropertyKey, KnaMapValueNodePtrValueNodePtr>>::value(*leaf, i),
                )
            };
            if keep {
                if write_idx != i {
                    pair::<PropertyKey, KnaMapValueNodePtrValueNodePtr>::assign_move_pair_move(
                        <KnaMapLeafNode<PropertyKey, KnaMapValueNodePtrValueNodePtr>>::entries(*leaf).add(write_idx),
                        <KnaMapLeafNode<PropertyKey, KnaMapValueNodePtrValueNodePtr>>::entries(*leaf).add(i),
                    );
                }
                write_idx = write_idx.wrapping_add(1);
            }
        }
        if !unshared && write_idx > 0 && write_idx < old_count {
            <unshare_fn_auto as Call<PropertyKey, KnaMapValueNodePtrValueNodePtr, 8>>::call(unshare_fn, leaf);
        }
        write_idx
    }
}

impl KnaMapDestructivelyMergeWithClosureNodeInfo_2 {
    #[inline]
    pub unsafe fn call_3<unshare_fn_auto: Copy>(
        this: *const Self,
        leaf: *mut *mut KnaMapLeafNode<*mut ValueNode, NodeInfo>,
        mut unshared: bool,
        unshare_fn: *mut unshare_fn_auto,
    ) -> usize
    where
        unshare_fn_auto: Call<*mut ValueNode, NodeInfo, 8>,
    {
        let old_count = (**leaf).base.num_keys as usize;
        let mut write_idx: usize = 0;
        for i in 0..old_count {
            let k = <KnaMapLeafNode<*mut ValueNode, NodeInfo>>::key(*leaf, i);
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
                let mut temp_val = *<KnaMapLeafNode<*mut ValueNode, NodeInfo>>::value(*leaf, i);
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
                    && KnaMapNodeInfo::value_equals_node_info(
                        &raw const temp_val,
                        <KnaMapLeafNode<*mut ValueNode, NodeInfo>>::value(*leaf, i),
                    )
                {
                    write_idx += 1;
                    continue;
                }
                <unshare_fn_auto as Call<*mut ValueNode, NodeInfo, 8>>::call(unshare_fn, leaf);
                unshared = true;
                if write_idx != i {
                    (*<KnaMapLeafNode<*mut ValueNode, NodeInfo>>::entries(*leaf).add(write_idx)).first =
                        *<KnaMapLeafNode<*mut ValueNode, NodeInfo>>::key(*leaf, i);
                }
                *<KnaMapLeafNode<*mut ValueNode, NodeInfo>>::value(*leaf, write_idx) = temp_val;
                write_idx = write_idx.wrapping_add(1);
                continue;
            }
            let keep: bool = if has_rhs {
                KnaMapDestructivelyMergeWithClosureNodeInfo::call::<*mut ValueNode, *mut NodeInfo, *const NodeInfo>(
                    (*this).eval_entry,
                    *k,
                    <KnaMapLeafNode<*mut ValueNode, NodeInfo>>::value(*leaf, i),
                    rhs_val_ptr,
                )
            } else {
                (*(*this).keep_lhs_only)
                    .call::<*mut ValueNode, NodeInfo>(k, <KnaMapLeafNode<*mut ValueNode, NodeInfo>>::value(*leaf, i))
            };
            if keep {
                if write_idx != i {
                    pair::<*mut ValueNode, NodeInfo>::assign_move(
                        <KnaMapLeafNode<*mut ValueNode, NodeInfo>>::entries(*leaf).add(write_idx),
                        <KnaMapLeafNode<*mut ValueNode, NodeInfo>>::entries(*leaf).add(i),
                    );
                }
                write_idx = write_idx.wrapping_add(1);
            }
        }
        if !unshared && write_idx > 0 && write_idx < old_count {
            <unshare_fn_auto as Call<*mut ValueNode, NodeInfo, 8>>::call(unshare_fn, leaf);
        }
        write_idx
    }
}

impl KnaMapDestructivelyMergeWithClosureValueNodePtrMergeForLoopClosureValueNodePtr_2 {
    #[inline]
    pub unsafe fn call_3<unshare_fn_auto: Copy>(
        this: *const Self,
        leaf: *mut *mut KnaMapLeafNode<*mut ValueNode, *mut ValueNode>,
        mut unshared: bool,
        unshare_fn: *mut unshare_fn_auto,
    ) -> usize
    where
        unshare_fn_auto: Call<*mut ValueNode, *mut ValueNode, 8>,
    {
        let old_count = (**leaf).base.num_keys as usize;
        let mut write_idx: usize = 0;
        for i in 0..old_count {
            let k = <KnaMapLeafNode<*mut ValueNode, *mut ValueNode>>::key(*leaf, i);
            while KnaMapConstIteratorValueNodePtrValueNodePtr::ne((*this).rhs_it, (*this).rhs_end)
                && (*KnaMapConstIteratorValueNodePtrValueNodePtr::arrow((*this).rhs_it)).first < *k
            {
                KnaMapConstIteratorValueNodePtrValueNodePtr::inc((*this).rhs_it);
            }
            let has_rhs = KnaMapConstIteratorValueNodePtrValueNodePtr::ne((*this).rhs_it, (*this).rhs_end)
                && (*KnaMapConstIteratorValueNodePtrValueNodePtr::arrow((*this).rhs_it)).first == *k;
            let rhs_val_ptr: *const *mut ValueNode = if has_rhs {
                &raw const (*KnaMapConstIteratorValueNodePtrValueNodePtr::arrow((*this).rhs_it)).second
            } else {
                std::ptr::null::<*mut ValueNode>()
            };
            if has_rhs {
                KnaMapConstIteratorValueNodePtrValueNodePtr::inc((*this).rhs_it);
            }
            if !has_rhs {
                continue;
            }
            if !unshared {
                let mut temp_val = *<KnaMapLeafNode<*mut ValueNode, *mut ValueNode>>::value(*leaf, i);
                let keep: bool = if has_rhs {
                    KnaMapDestructivelyMergeWithClosureValueNodePtrMergeForLoopClosureValueNodePtr::call_merge_for_loop_closure((*this).eval_entry, k, &raw mut temp_val, rhs_val_ptr)
                } else {
                    (*(*this).keep_lhs_only).call::<*mut ValueNode, *mut ValueNode>(k, &raw mut temp_val)
                };
                if !keep {
                    continue;
                }
                if write_idx == i
                    && KnaMapValueNodePtrValueNodePtr::value_equals(
                        temp_val,
                        *<KnaMapLeafNode<*mut ValueNode, *mut ValueNode>>::value(*leaf, i),
                    )
                {
                    write_idx += 1;
                    continue;
                }
                <unshare_fn_auto as Call<*mut ValueNode, *mut ValueNode, 8>>::call(unshare_fn, leaf);
                unshared = true;
                if write_idx != i {
                    (*<KnaMapLeafNode<*mut ValueNode, *mut ValueNode>>::entries(*leaf).add(write_idx)).first =
                        *<KnaMapLeafNode<*mut ValueNode, *mut ValueNode>>::key(*leaf, i);
                }
                *<KnaMapLeafNode<*mut ValueNode, *mut ValueNode>>::value(*leaf, {
                    let v = write_idx;
                    write_idx = v.wrapping_add(1);
                    v
                }) = temp_val;
                continue;
            }
            let keep: bool = if has_rhs {
                KnaMapDestructivelyMergeWithClosureValueNodePtrMergeForLoopClosureValueNodePtr::call_merge_for_loop_closure((*this).eval_entry, k, <KnaMapLeafNode<*mut ValueNode, *mut ValueNode>>::value(*leaf, i), rhs_val_ptr)
            } else {
                (*(*this).keep_lhs_only).call::<*mut ValueNode, *mut ValueNode>(
                    k,
                    <KnaMapLeafNode<*mut ValueNode, *mut ValueNode>>::value(*leaf, i),
                )
            };
            if keep {
                if write_idx != i {
                    pair::<*mut ValueNode, *mut ValueNode>::assign_move(
                        <KnaMapLeafNode<*mut ValueNode, *mut ValueNode>>::entries(*leaf).add(write_idx),
                        <KnaMapLeafNode<*mut ValueNode, *mut ValueNode>>::entries(*leaf).add(i),
                    );
                }
                write_idx = write_idx.wrapping_add(1);
            }
        }
        if !unshared && write_idx > 0 && write_idx < old_count {
            <unshare_fn_auto as Call<*mut ValueNode, *mut ValueNode, 8>>::call(unshare_fn, leaf);
        }
        write_idx
    }
}

impl KnaMapDestructivelyMergeWithClosureValueNodePtrMergeForLoopClosureRef_3 {
    #[inline]
    pub unsafe fn call_3<unshare_fn_auto: Copy>(
        this: *const Self,
        leaf: *mut *mut KnaMapLeafNode<*mut ValueNode, *mut ValueNode>,
        mut unshared: bool,
        unshare_fn: *mut unshare_fn_auto,
    ) -> usize
    where
        unshare_fn_auto: Call<*mut ValueNode, *mut ValueNode, 8>,
    {
        let old_count = (**leaf).base.num_keys as usize;
        let mut write_idx: usize = 0;
        for i in 0..old_count {
            let k = <KnaMapLeafNode<*mut ValueNode, *mut ValueNode>>::key(*leaf, i);
            while KnaMapConstIteratorValueNodePtrValueNodePtr::ne((*this).rhs_it, (*this).rhs_end)
                && (*KnaMapConstIteratorValueNodePtrValueNodePtr::arrow((*this).rhs_it)).first < *k
            {
                KnaMapConstIteratorValueNodePtrValueNodePtr::inc((*this).rhs_it);
            }
            let has_rhs = KnaMapConstIteratorValueNodePtrValueNodePtr::ne((*this).rhs_it, (*this).rhs_end)
                && (*KnaMapConstIteratorValueNodePtrValueNodePtr::arrow((*this).rhs_it)).first == *k;
            let rhs_val_ptr: *const *mut ValueNode = if has_rhs {
                &raw const (*KnaMapConstIteratorValueNodePtrValueNodePtr::arrow((*this).rhs_it)).second
            } else {
                std::ptr::null::<*mut ValueNode>()
            };
            if has_rhs {
                KnaMapConstIteratorValueNodePtrValueNodePtr::inc((*this).rhs_it);
            }
            if !unshared {
                let mut temp_val = *<KnaMapLeafNode<*mut ValueNode, *mut ValueNode>>::value(*leaf, i);
                let keep: bool = if has_rhs {
                    KnaMapDestructivelyMergeWithClosureValueNodePtrMergeForLoopClosureRef_2::call_merge_for_loop_closure_ref((*this).eval_entry, k, &raw mut temp_val, rhs_val_ptr)
                } else {
                    KnownNodeAspectsMergeForLoopClosure_2::call((*this).keep_lhs_only, *k, &raw mut temp_val)
                };
                if !keep {
                    continue;
                }
                if write_idx == i
                    && KnaMapValueNodePtrValueNodePtr::value_equals(
                        temp_val,
                        *<KnaMapLeafNode<*mut ValueNode, *mut ValueNode>>::value(*leaf, i),
                    )
                {
                    write_idx += 1;
                    continue;
                }
                <unshare_fn_auto as Call<*mut ValueNode, *mut ValueNode, 8>>::call(unshare_fn, leaf);
                unshared = true;
                if write_idx != i {
                    (*<KnaMapLeafNode<*mut ValueNode, *mut ValueNode>>::entries(*leaf).add(write_idx)).first =
                        *<KnaMapLeafNode<*mut ValueNode, *mut ValueNode>>::key(*leaf, i);
                }
                *<KnaMapLeafNode<*mut ValueNode, *mut ValueNode>>::value(*leaf, {
                    let v = write_idx;
                    write_idx = v.wrapping_add(1);
                    v
                }) = temp_val;
                continue;
            }
            let keep: bool = if has_rhs {
                KnaMapDestructivelyMergeWithClosureValueNodePtrMergeForLoopClosureRef_2::call_merge_for_loop_closure_ref(
                    (*this).eval_entry,
                    k,
                    <KnaMapLeafNode<*mut ValueNode, *mut ValueNode>>::value(*leaf, i),
                    rhs_val_ptr,
                )
            } else {
                KnownNodeAspectsMergeForLoopClosure_2::call(
                    (*this).keep_lhs_only,
                    *k,
                    <KnaMapLeafNode<*mut ValueNode, *mut ValueNode>>::value(*leaf, i),
                )
            };
            if keep {
                if write_idx != i {
                    pair::<*mut ValueNode, *mut ValueNode>::assign_move(
                        <KnaMapLeafNode<*mut ValueNode, *mut ValueNode>>::entries(*leaf).add(write_idx),
                        <KnaMapLeafNode<*mut ValueNode, *mut ValueNode>>::entries(*leaf).add(i),
                    );
                }
                write_idx = write_idx.wrapping_add(1);
            }
        }
        if !unshared && write_idx > 0 && write_idx < old_count {
            <unshare_fn_auto as Call<*mut ValueNode, *mut ValueNode, 8>>::call(unshare_fn, leaf);
        }
        write_idx
    }
}

impl KnaMapDestructivelyMergeWithClosureValueNodePtrDefaultMergeFuncValueNodePtr_2 {
    #[inline]
    pub unsafe fn call_3<unshare_fn_auto: Copy>(
        this: *const Self,
        leaf: *mut *mut KnaMapLeafNode<*mut ValueNode, *mut ValueNode>,
        mut unshared: bool,
        unshare_fn: *mut unshare_fn_auto,
    ) -> usize
    where
        unshare_fn_auto: Call<*mut ValueNode, *mut ValueNode, 8>,
    {
        let old_count = (**leaf).base.num_keys as usize;
        let mut write_idx: usize = 0;
        for i in 0..old_count {
            let k = <KnaMapLeafNode<*mut ValueNode, *mut ValueNode>>::key(*leaf, i);
            while KnaMapConstIteratorValueNodePtrValueNodePtr::ne((*this).rhs_it, (*this).rhs_end)
                && (*KnaMapConstIteratorValueNodePtrValueNodePtr::arrow((*this).rhs_it)).first < *k
            {
                KnaMapConstIteratorValueNodePtrValueNodePtr::inc((*this).rhs_it);
            }
            let has_rhs = KnaMapConstIteratorValueNodePtrValueNodePtr::ne((*this).rhs_it, (*this).rhs_end)
                && (*KnaMapConstIteratorValueNodePtrValueNodePtr::arrow((*this).rhs_it)).first == *k;
            let rhs_val_ptr: *const *mut ValueNode = if has_rhs {
                &raw const (*KnaMapConstIteratorValueNodePtrValueNodePtr::arrow((*this).rhs_it)).second
            } else {
                std::ptr::null::<*mut ValueNode>()
            };
            if has_rhs {
                KnaMapConstIteratorValueNodePtrValueNodePtr::inc((*this).rhs_it);
            }
            if !has_rhs {
                continue;
            }
            if !unshared {
                let mut temp_val = *<KnaMapLeafNode<*mut ValueNode, *mut ValueNode>>::value(*leaf, i);
                let keep: bool = if has_rhs {
                    KnaMapDestructivelyMergeWithClosureValueNodePtrDefaultMergeFuncValueNodePtr::call_value_node(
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
                    && KnaMapValueNodePtrValueNodePtr::value_equals(
                        temp_val,
                        *<KnaMapLeafNode<*mut ValueNode, *mut ValueNode>>::value(*leaf, i),
                    )
                {
                    write_idx += 1;
                    continue;
                }
                <unshare_fn_auto as Call<*mut ValueNode, *mut ValueNode, 8>>::call(unshare_fn, leaf);
                unshared = true;
                if write_idx != i {
                    (*<KnaMapLeafNode<*mut ValueNode, *mut ValueNode>>::entries(*leaf).add(write_idx)).first =
                        *<KnaMapLeafNode<*mut ValueNode, *mut ValueNode>>::key(*leaf, i);
                }
                *<KnaMapLeafNode<*mut ValueNode, *mut ValueNode>>::value(*leaf, {
                    let v = write_idx;
                    write_idx = v.wrapping_add(1);
                    v
                }) = temp_val;
                continue;
            }
            let keep: bool = if has_rhs {
                KnaMapDestructivelyMergeWithClosureValueNodePtrDefaultMergeFuncValueNodePtr::call_value_node(
                    (*this).eval_entry,
                    k,
                    <KnaMapLeafNode<*mut ValueNode, *mut ValueNode>>::value(*leaf, i),
                    *rhs_val_ptr,
                )
            } else {
                (*(*this).keep_lhs_only).call::<*mut ValueNode, *mut ValueNode>(
                    k,
                    <KnaMapLeafNode<*mut ValueNode, *mut ValueNode>>::value(*leaf, i),
                )
            };
            if keep {
                if write_idx != i {
                    pair::<*mut ValueNode, *mut ValueNode>::assign_move(
                        <KnaMapLeafNode<*mut ValueNode, *mut ValueNode>>::entries(*leaf).add(write_idx),
                        <KnaMapLeafNode<*mut ValueNode, *mut ValueNode>>::entries(*leaf).add(i),
                    );
                }
                write_idx = write_idx.wrapping_add(1);
            }
        }
        if !unshared && write_idx > 0 && write_idx < old_count {
            <unshare_fn_auto as Call<*mut ValueNode, *mut ValueNode, 8>>::call(unshare_fn, leaf);
        }
        write_idx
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
    T = KnaMap<Key, Value, MAX_KEYS, 9>,
> {
    pub this_: *mut T,
    pub _of: std::marker::PhantomData<(Key, Value, MergeFunc, KeepLhsOnlyFunc)>,
}

impl<Key: Copy, Value: Copy, const MAX_KEYS: usize, MergeFunc: Copy, KeepLhsOnlyFunc: Copy, const N: usize>
    KnaMapDestructivelyMergeWithClosure_3<
        Key,
        Value,
        MAX_KEYS,
        MergeFunc,
        KeepLhsOnlyFunc,
        KnaMap_2<Key, Value, MAX_KEYS, N>,
    >
{
    #[inline]
    pub unsafe fn call_2(this: *const Self, l: *mut *mut KnaMapLeafNode_2<Key, Value, MAX_KEYS>) {
        *l = KnaMap_2::<Key, Value, MAX_KEYS, N>::unshare_leaf((*this).this_, *l);
        (*(*this).this_).root = *l as *mut KnaMapTreeNodeBase<Key, Value, MAX_KEYS>;
    }
}

impl<Key: Copy, Value: Copy, const MAX_KEYS: usize, MergeFunc: Copy, KeepLhsOnlyFunc: Copy, const N: usize>
    KnaMapDestructivelyMergeWithClosure_3<
        Key,
        Value,
        MAX_KEYS,
        MergeFunc,
        KeepLhsOnlyFunc,
        KnaMap<Key, Value, MAX_KEYS, N>,
    >
{
    #[inline]
    pub unsafe fn call(this: *const Self, l: *mut *mut KnaMapLeafNode<Key, Value, MAX_KEYS>)
    where
        KnaMap<Key, Value, MAX_KEYS, N>: UnshareLeaf<Key, Value, MAX_KEYS>,
    {
        *l = <KnaMap<Key, Value, MAX_KEYS, N> as UnshareLeaf<Key, Value, MAX_KEYS>>::unshare_leaf((*this).this_, *l);
        (*(*this).this_).root = *l as *mut KnaMapTreeNodeBase<Key, Value, MAX_KEYS>;
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct KnaMapDestructivelyMergeWithClosure_5<
    Key,
    Value,
    const MAX_KEYS: usize,
    MergeFunc,
    KeepLhsOnlyFunc,
    T = KnaMapLeafNode<Key, Value, MAX_KEYS>,
    U = KnaMap<Key, Value, MAX_KEYS, 9>,
> {
    pub tree_detached: *mut bool,
    pub old_leaves: *mut SmallVector<*mut T, 64>,
    pub this_: *mut U,
    pub out_leaves: *mut SmallVector<*mut T, 64>,
    pub leaf_idx: *mut usize,
    pub _of: std::marker::PhantomData<(Key, Value, MergeFunc, KeepLhsOnlyFunc)>,
}

impl<Key: Copy, Value: Copy, const MAX_KEYS: usize, MergeFunc: Copy, KeepLhsOnlyFunc: Copy, const N: usize>
    KnaMapDestructivelyMergeWithClosure_5<
        Key,
        Value,
        MAX_KEYS,
        MergeFunc,
        KeepLhsOnlyFunc,
        KnaMapLeafNode_2<Key, Value, MAX_KEYS>,
        KnaMap_2<Key, Value, MAX_KEYS, N>,
    >
{
    #[inline]
    pub unsafe fn call_2(this: *const Self) {
        if *(*this).tree_detached {
            return;
        }
        *(*this).tree_detached = true;
        for l in rt::values(
            <SmallVector<*mut KnaMapLeafNode_2<Key, Value, MAX_KEYS>, 64>>::begin((*this).old_leaves),
            <SmallVector<*mut KnaMapLeafNode_2<Key, Value, MAX_KEYS>, 64>>::end((*this).old_leaves),
        ) {
            KnaMap_2::<Key, Value, MAX_KEYS, N>::add_ref(l as *mut KnaMapTreeNodeBase<Key, Value, MAX_KEYS>);
        }
        KnaMap_2::<Key, Value, MAX_KEYS, N>::release((*this).this_, (*(*this).this_).root);
        (*(*this).this_).root = std::ptr::null_mut::<KnaMapTreeNodeBase<Key, Value, MAX_KEYS>>();
        <SmallVector<*mut KnaMapLeafNode_2<Key, Value, MAX_KEYS>, 64>>::reserve(
            (*this).out_leaves,
            <SmallVector<*mut KnaMapLeafNode_2<Key, Value, MAX_KEYS>, 64>>::size((*this).old_leaves),
        );
        let mut j: usize = 0;
        while j < *(*this).leaf_idx {
            <SmallVector<*mut KnaMapLeafNode_2<Key, Value, MAX_KEYS>, 64>>::push_back(
                (*this).out_leaves,
                *<SmallVector<*mut KnaMapLeafNode_2<Key, Value, MAX_KEYS>, 64>>::index((*this).old_leaves, j),
            );
            j += 1;
        }
    }
}

impl<Key: Copy, Value: Copy, const MAX_KEYS: usize, MergeFunc: Copy, KeepLhsOnlyFunc: Copy, const N: usize>
    KnaMapDestructivelyMergeWithClosure_5<
        Key,
        Value,
        MAX_KEYS,
        MergeFunc,
        KeepLhsOnlyFunc,
        KnaMapLeafNode<Key, Value, MAX_KEYS>,
        KnaMap<Key, Value, MAX_KEYS, N>,
    >
{
    #[inline]
    pub unsafe fn call(this: *const Self)
    where
        KnaMap<Key, Value, MAX_KEYS, N>: Release<Key, Value, MAX_KEYS>,
    {
        if *(*this).tree_detached {
            return;
        }
        *(*this).tree_detached = true;
        for l in rt::values(
            <SmallVector<*mut KnaMapLeafNode<Key, Value, MAX_KEYS>, 64>>::begin((*this).old_leaves),
            <SmallVector<*mut KnaMapLeafNode<Key, Value, MAX_KEYS>, 64>>::end((*this).old_leaves),
        ) {
            KnaMap::<Key, Value, MAX_KEYS, N>::add_ref(l as *mut KnaMapTreeNodeBase<Key, Value, MAX_KEYS>);
        }
        <KnaMap<Key, Value, MAX_KEYS, N> as Release<Key, Value, MAX_KEYS>>::release(
            (*this).this_,
            (*(*this).this_).root,
        );
        (*(*this).this_).root = std::ptr::null_mut::<KnaMapTreeNodeBase<Key, Value, MAX_KEYS>>();
        <SmallVector<*mut KnaMapLeafNode<Key, Value, MAX_KEYS>, 64>>::reserve(
            (*this).out_leaves,
            <SmallVector<*mut KnaMapLeafNode<Key, Value, MAX_KEYS>, 64>>::size((*this).old_leaves),
        );
        let mut j: usize = 0;
        while j < *(*this).leaf_idx {
            <SmallVector<*mut KnaMapLeafNode<Key, Value, MAX_KEYS>, 64>>::push_back(
                (*this).out_leaves,
                *<SmallVector<*mut KnaMapLeafNode<Key, Value, MAX_KEYS>, 64>>::index((*this).old_leaves, j),
            );
            j += 1;
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct KnaMapDestructivelyMergeWithClosure_4<
    Key,
    Value,
    const MAX_KEYS: usize,
    MergeFunc,
    KeepLhsOnlyFunc,
    T = KnaMapLeafNode<Key, Value, MAX_KEYS>,
    U = KnaMap<Key, Value, MAX_KEYS, 9>,
> {
    pub ensure_detached:
        *mut KnaMapDestructivelyMergeWithClosure_5<Key, Value, MAX_KEYS, MergeFunc, KeepLhsOnlyFunc, T, U>,
    pub this_: *mut U,
    pub _of: std::marker::PhantomData<(Key, Value, MergeFunc, KeepLhsOnlyFunc)>,
}

impl<Key: Copy, Value: Copy, const MAX_KEYS: usize, MergeFunc: Copy, KeepLhsOnlyFunc: Copy, const N: usize>
    KnaMapDestructivelyMergeWithClosure_4<
        Key,
        Value,
        MAX_KEYS,
        MergeFunc,
        KeepLhsOnlyFunc,
        KnaMapLeafNode_2<Key, Value, MAX_KEYS>,
        KnaMap_2<Key, Value, MAX_KEYS, N>,
    >
{
    #[inline]
    pub unsafe fn call_2(this: *const Self, l: *mut *mut KnaMapLeafNode_2<Key, Value, MAX_KEYS>) {
        KnaMapDestructivelyMergeWithClosure_5::<
            Key,
            Value,
            MAX_KEYS,
            MergeFunc,
            KeepLhsOnlyFunc,
            KnaMapLeafNode_2<Key, Value, MAX_KEYS>,
            KnaMap_2<Key, Value, MAX_KEYS, N>,
        >::call_2((*this).ensure_detached);
        if (**l).base.ref_count > 1 {
            *l = KnaMap_2::<Key, Value, MAX_KEYS, N>::unshare_leaf((*this).this_, *l);
        }
    }
}

impl<Key: Copy, Value: Copy, const MAX_KEYS: usize, MergeFunc: Copy, KeepLhsOnlyFunc: Copy, const N: usize>
    KnaMapDestructivelyMergeWithClosure_4<
        Key,
        Value,
        MAX_KEYS,
        MergeFunc,
        KeepLhsOnlyFunc,
        KnaMapLeafNode<Key, Value, MAX_KEYS>,
        KnaMap<Key, Value, MAX_KEYS, N>,
    >
{
    #[inline]
    pub unsafe fn call(this: *const Self, l: *mut *mut KnaMapLeafNode<Key, Value, MAX_KEYS>)
    where
        KnaMap<Key, Value, MAX_KEYS, N>: Release<Key, Value, MAX_KEYS> + UnshareLeaf<Key, Value, MAX_KEYS>,
    {
        KnaMapDestructivelyMergeWithClosure_5::<
            Key,
            Value,
            MAX_KEYS,
            MergeFunc,
            KeepLhsOnlyFunc,
            KnaMapLeafNode<Key, Value, MAX_KEYS>,
            KnaMap<Key, Value, MAX_KEYS, N>,
        >::call((*this).ensure_detached);
        if (**l).base.ref_count > 1 {
            *l =
                <KnaMap<Key, Value, MAX_KEYS, N> as UnshareLeaf<Key, Value, MAX_KEYS>>::unshare_leaf((*this).this_, *l);
        }
    }
}

impl KnaMapAvailableExpression {
    #[inline]
    pub unsafe fn insert_impl_u32<T: Copy, Args0: Copy>(this: *mut Self, k: *const u32, args: T) -> PairU32PairPtrBool_3
    where
        pair<u32, AvailableExpression>: New_3<*const u32, T>,
        T: ForwardAsTuple<Args0>,
    {
        if (*this).root.is_null() {
            let mut leaf = Self::alloc_leaf(this);
            let res = Self::insert_into_non_full_leaf::<T, Args0>(leaf, 0, k, args);
            (*this).root = leaf as *mut KnaMapTreeNodeBase<u32, AvailableExpression>;
            (*this).size = 1;
            return PairU32PairPtrBool_3::with_u1(res, true);
        }
        rt::local!(path, [KnaMapPathEntryAvailableExpression; MAX_DEPTH]);
        let mut depth: usize = 0;
        let mut curr = (*this).root;
        while !(*curr).is_leaf {
            let internal = curr as *mut KnaMapInternalNodeAvailableExpression;
            let idx = KnaMapAvailableExpression::find_child_index_u32(internal, k);
            *(path as *mut KnaMapPathEntryAvailableExpression).add(depth) = KnaMapPathEntryAvailableExpression {
                parent: internal,
                child_idx: idx as u16,
                _of: std::marker::PhantomData,
            };
            depth = depth.wrapping_add(1);
            curr = *(&raw mut (*internal).children as *mut *mut KnaMapTreeNodeBase<u32, AvailableExpression>).add(idx);
        }
        let mut leaf = curr as *mut KnaMapLeafNode<u32, AvailableExpression>;
        let pos = KnaMapAvailableExpression::lower_bound_u32(leaf, k);
        leaf = Self::unshare_path_to_leaf(this, path as *mut KnaMapPathEntryAvailableExpression, depth, leaf);
        if pos < (*leaf).base.num_keys as usize && *<KnaMapLeafNode<u32, AvailableExpression>>::key(leaf, pos) == *k {
            return PairU32PairPtrBool_3::with_u1(
                <KnaMapLeafNode<u32, AvailableExpression>>::entries(leaf).add(pos),
                false,
            );
        }
        (*this).size = (*this).size.wrapping_add(1);
        if (*leaf).base.num_keys < 8 {
            return PairU32PairPtrBool_3::with_u1(
                Self::insert_into_non_full_leaf::<T, Args0>(leaf, pos, k, args),
                true,
            );
        }
        // Split full leaf into `leaf` (left) and `right`.
        let right = Self::alloc_leaf(this);
        let left_entries = <KnaMapLeafNode<u32, AvailableExpression>>::entries(leaf);
        let right_entries = <KnaMapLeafNode<u32, AvailableExpression>>::entries(right);
        let inserted_ptr: *mut pair<u32, AvailableExpression> = if pos <= MIN_KEYS {
            for i in 0..MIN_KEYS {
                rt::new_at(right_entries.add(i), *left_entries.add(MIN_KEYS + i));
            }
            (*right).base.num_keys = MIN_KEYS as u16;
            (*leaf).base.num_keys = MIN_KEYS as u16;
            Self::insert_into_non_full_leaf::<T, Args0>(leaf, pos, k, args)
        } else {
            let split = MIN_KEYS + 1;
            let right_initial: usize = 8 - (MIN_KEYS + 1);
            for i in 0..right_initial {
                rt::new_at(right_entries.add(i), *left_entries.add(split + i));
            }
            (*leaf).base.num_keys = split as u16;
            (*right).base.num_keys = right_initial as u16;
            Self::insert_into_non_full_leaf::<T, Args0>(right, pos - split, k, args)
        };
        let mut up_key = *<KnaMapLeafNode<u32, AvailableExpression>>::key(right, 0);
        let mut up_child = right as *mut KnaMapTreeNodeBase<u32, AvailableExpression>;
        let mut d = (depth as i32).wrapping_sub(1);
        while d >= 0 {
            {
                let parent = (*(path as *mut KnaMapPathEntryAvailableExpression).offset(d as isize)).parent;
                let idx = (*(path as *mut KnaMapPathEntryAvailableExpression).offset(d as isize)).child_idx as usize;
                let p_count = (*parent).base.num_keys as usize;
                if p_count < 8 {
                    let p_keys = KnaMapInternalNodeAvailableExpression::keys(parent);
                    let mut i = p_count;
                    while i > idx {
                        Self::set_key(parent, i, *p_keys.add(i - 1));
                        *(&raw mut (*parent).children as *mut *mut KnaMapTreeNodeBase<u32, AvailableExpression>)
                            .add(i.wrapping_add(1)) = *(&raw mut (*parent).children
                            as *mut *mut KnaMapTreeNodeBase<u32, AvailableExpression>)
                            .add(i);
                        i -= 1;
                    }
                    Self::set_key(parent, idx, up_key);
                    *(&raw mut (*parent).children as *mut *mut KnaMapTreeNodeBase<u32, AvailableExpression>)
                        .add(idx + 1) = up_child;
                    (*parent).base.num_keys = (p_count + 1) as u16;
                    return PairU32PairPtrBool_3::with_u1(inserted_ptr, true);
                }
                // Split full InternalNode `parent`.
                rt::local!(tmp_keys_buf, rt::Align4<[i8; 36]>);
                let tmp_keys = launder::<*mut u32>(&raw mut (*tmp_keys_buf).0 as *mut u32);
                rt::local!(tmp_children, [*mut KnaMapTreeNodeBase<u32, AvailableExpression>; 10]);
                let p_keys = KnaMapInternalNodeAvailableExpression::keys(parent) as *const u32;
                for i in 0..idx {
                    rt::new_at(tmp_keys.add(i), *p_keys.add(i));
                    *(tmp_children as *mut *mut KnaMapTreeNodeBase<u32, AvailableExpression>).add(i) =
                        *(&raw mut (*parent).children as *mut *mut KnaMapTreeNodeBase<u32, AvailableExpression>).add(i);
                }
                *(tmp_children as *mut *mut KnaMapTreeNodeBase<u32, AvailableExpression>).add(idx) =
                    *(&raw mut (*parent).children as *mut *mut KnaMapTreeNodeBase<u32, AvailableExpression>).add(idx);
                rt::new_at(tmp_keys.add(idx), up_key);
                *(tmp_children as *mut *mut KnaMapTreeNodeBase<u32, AvailableExpression>).add(idx + 1) = up_child;
                for i in idx..8 {
                    rt::new_at(tmp_keys.add(i + 1), *p_keys.add(i));
                    *(tmp_children as *mut *mut KnaMapTreeNodeBase<u32, AvailableExpression>).add(i + 2) =
                        *(&raw mut (*parent).children as *mut *mut KnaMapTreeNodeBase<u32, AvailableExpression>)
                            .add(i + 1);
                }
                (*parent).base.num_keys = MIN_KEYS as u16;
                for i in 0..MIN_KEYS {
                    Self::set_key(parent, i, *tmp_keys.add(i));
                    *(&raw mut (*parent).children as *mut *mut KnaMapTreeNodeBase<u32, AvailableExpression>).add(i) =
                        *(tmp_children as *mut *mut KnaMapTreeNodeBase<u32, AvailableExpression>).add(i);
                }
                (*parent).children[4] = (*tmp_children)[4];
                let right_internal = Self::alloc_internal(this);
                (*right_internal).base.num_keys = MIN_KEYS as u16;
                for i in 0..MIN_KEYS {
                    Self::set_key(right_internal, i, *tmp_keys.add(MIN_KEYS + 1 + i));
                    *(&raw mut (*right_internal).children as *mut *mut KnaMapTreeNodeBase<u32, AvailableExpression>)
                        .add(i) =
                        *(tmp_children as *mut *mut KnaMapTreeNodeBase<u32, AvailableExpression>).add(MIN_KEYS + 1 + i);
                }
                (*right_internal).children[4] = (*tmp_children)[9];
                up_key = *tmp_keys.add(MIN_KEYS);
                up_child = right_internal as *mut KnaMapTreeNodeBase<u32, AvailableExpression>;
            }
            d -= 1;
        }
        check_lt!(depth.wrapping_add(1));
        let new_root = Self::alloc_internal(this);
        (*new_root).base.num_keys = 1;
        Self::set_key(new_root, 0, up_key);
        (*new_root).children[0] = (*this).root;
        (*new_root).children[1] = up_child;
        (*this).root = new_root as *mut KnaMapTreeNodeBase<u32, AvailableExpression>;
        PairU32PairPtrBool_3::with_u1(inserted_ptr, true)
    }
}

impl KnaMapNodeInfo {
    #[inline]
    pub unsafe fn mutate_values_rec<MutateFn: Copy>(
        this: *mut Self,
        curr: *mut KnaMapTreeNodeBase<*mut ValueNode, NodeInfo>,
        path: *mut KnaMapPathEntryNodeInfo,
        depth: usize,
        mut path_unshared: bool,
        fn_: *mut MutateFn,
    ) where
        MutateFn: maglev_known_node_aspects::Call_4,
    {
        if (*curr).is_leaf {
            let mut leaf = curr as *mut KnaMapLeafNode<*mut ValueNode, NodeInfo>;
            let mut unshared = path_unshared && (*leaf).base.ref_count == 1;
            let mut i: usize = 0;
            let n = (*leaf).base.num_keys as usize;
            while i < n {
                'next: {
                    if !unshared {
                        let mut temp_val = *<KnaMapLeafNode<*mut ValueNode, NodeInfo>>::value(leaf, i);
                        <MutateFn as maglev_known_node_aspects::Call_4>::call(
                            fn_,
                            *<KnaMapLeafNode<*mut ValueNode, NodeInfo>>::key(leaf, i),
                            &raw mut temp_val,
                        );
                        if KnaMapNodeInfo::value_equals_node_info(
                            &raw const temp_val,
                            <KnaMapLeafNode<*mut ValueNode, NodeInfo>>::value(leaf, i),
                        ) {
                            break 'next;
                        }
                        leaf = Self::unshare_path_to_leaf(this, path, depth, leaf);
                        unshared = true;
                        *<KnaMapLeafNode<*mut ValueNode, NodeInfo>>::value(leaf, i) = temp_val;
                        break 'next;
                    }
                    <MutateFn as maglev_known_node_aspects::Call_4>::call(
                        fn_,
                        *<KnaMapLeafNode<*mut ValueNode, NodeInfo>>::key(leaf, i),
                        <KnaMapLeafNode<*mut ValueNode, NodeInfo>>::value(leaf, i),
                    );
                }
                i += 1;
            }
            return;
        }
        let mut internal = curr as *mut KnaMapInternalNodeNodeInfo;
        let count = (*internal).base.num_keys as usize;
        let mut i: usize = 0;
        while i <= count {
            *path.add(depth) =
                KnaMapPathEntryNodeInfo { parent: internal, child_idx: i as u16, _of: std::marker::PhantomData };
            Self::mutate_values_rec::<MutateFn>(
                this,
                *(&raw mut (*internal).children as *mut *mut KnaMapTreeNodeBase<*mut ValueNode, NodeInfo>).add(i),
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
    unsafe fn destroy(this: *mut KnaMap_2<Key, Value, MAX_KEYS, N>) {
        KnaMap_2::<Key, Value, MAX_KEYS, N>::destroy(this)
    }
}

impl<Key: Copy, Value: Copy, const MAX_KEYS: usize, const N: usize> rt::Destroy for KnaMap<Key, Value, MAX_KEYS, N>
where
    KnaMap<Key, Value, MAX_KEYS, N>: Release<Key, Value, MAX_KEYS>,
{
    #[inline(always)]
    unsafe fn destroy(this: *mut KnaMap<Key, Value, MAX_KEYS, N>) { KnaMap::<Key, Value, MAX_KEYS, N>::destroy(this) }
}

pub type KnaMapPoolI32_4 = KnaMapPool<i32, i32, 4, KnaMapLeafNodeI32, 5>;

pub type KnaMapPoolI32_8 = KnaMapPool<i32, i32, 8, KnaMapLeafNode_2<i32, i32>, 9>;

#[cfg(feature = "unittests")]
pub type KnaMapPoolMockNodeInfo = KnaMapPool<i32, MockNodeInfo, 4, KnaMapLeafNodeMockNodeInfo, 5>;

pub type KnaMapPoolI32KnaMap = KnaMapPool<i32, KnaMapI32_4, 4, KnaMapLeafNodeI32KnaMap, 5>;

pub type KnaMapPoolValueNodePtrValueNodePtrPair =
    KnaMapPool<pair<*mut ValueNode, *mut ValueNode>, *mut ValueNode, 8, KnaMapLeafNodeValueNodeValueNodePtrPair, 9>;

pub type KnaMapPoolValueNodePtrValueNodePtrTuple =
    KnaMapPool<tuple_2<*mut ValueNode, i32>, *mut ValueNode, 8, KnaMapLeafNodeValueNodeValueNodePtrTuple, 9>;

#[cfg(feature = "unittests")]
pub type KnaMapPoolMockAvailableExpression =
    KnaMapPool<u32, MockAvailableExpression, 4, KnaMapLeafNodeMockAvailableExpression, 5>;

pub type KnaMapPoolAvailableExpression =
    KnaMapPool<u32, AvailableExpression, 8, KnaMapLeafNode<u32, AvailableExpression>, 9>;

pub type KnaMapPoolValueNodePtrKnaMap = KnaMapPool<
    PropertyKey,
    KnaMapValueNodePtrValueNodePtr,
    8,
    KnaMapLeafNode<PropertyKey, KnaMapValueNodePtrValueNodePtr>,
    9,
>;

pub type KnaMapPoolNodeInfo = KnaMapPool<*mut ValueNode, NodeInfo, 8, KnaMapLeafNode<*mut ValueNode, NodeInfo>, 9>;

pub type KnaMapPoolValueNodePtrValueNodePtr =
    KnaMapPool<*mut ValueNode, *mut ValueNode, 8, KnaMapLeafNode<*mut ValueNode, *mut ValueNode>, 9>;

pub type KnaMapConstIteratorI32_4 = KnaMapConstIterator<i32, i32, 4, KnaMapLeafNodeI32, 5>;

pub type KnaMapConstIteratorI32_8 = KnaMapConstIterator<i32, i32, 8, KnaMapLeafNode_2<i32, i32>, 9>;

#[cfg(feature = "unittests")]
pub type KnaMapConstIteratorMockNodeInfo = KnaMapConstIterator<i32, MockNodeInfo, 4, KnaMapLeafNodeMockNodeInfo, 5>;

pub type KnaMapConstIteratorI32KnaMap = KnaMapConstIterator<i32, KnaMapI32_4, 4, KnaMapLeafNodeI32KnaMap, 5>;

pub type KnaMapConstIteratorValueNodePtrValueNodePtrPair = KnaMapConstIterator<
    pair<*mut ValueNode, *mut ValueNode>,
    *mut ValueNode,
    8,
    KnaMapLeafNodeValueNodeValueNodePtrPair,
    9,
>;

pub type KnaMapConstIteratorValueNodePtrValueNodePtrTuple =
    KnaMapConstIterator<tuple_2<*mut ValueNode, i32>, *mut ValueNode, 8, KnaMapLeafNodeValueNodeValueNodePtrTuple, 9>;

#[cfg(feature = "unittests")]
pub type KnaMapConstIteratorMockAvailableExpression =
    KnaMapConstIterator<u32, MockAvailableExpression, 4, KnaMapLeafNodeMockAvailableExpression, 5>;

pub type KnaMapConstIteratorAvailableExpression =
    KnaMapConstIterator<u32, AvailableExpression, 8, KnaMapLeafNode<u32, AvailableExpression>, 9>;

pub type KnaMapConstIteratorValueNodePtrKnaMap = KnaMapConstIterator<
    PropertyKey,
    KnaMapValueNodePtrValueNodePtr,
    8,
    KnaMapLeafNode<PropertyKey, KnaMapValueNodePtrValueNodePtr>,
    9,
>;

pub type KnaMapConstIteratorNodeInfo =
    KnaMapConstIterator<*mut ValueNode, NodeInfo, 8, KnaMapLeafNode<*mut ValueNode, NodeInfo>, 9>;

pub type KnaMapConstIteratorValueNodePtrValueNodePtr =
    KnaMapConstIterator<*mut ValueNode, *mut ValueNode, 8, KnaMapLeafNode<*mut ValueNode, *mut ValueNode>, 9>;

impl<Key: Copy, Value: Copy, const MAX_KEYS: usize, T: Copy, const N: usize> Eq_2
    for KnaMapConstIterator<Key, Value, MAX_KEYS, T, N>
{
    #[inline(always)]
    unsafe fn eq(this: *const Self, other: *const Self) -> bool {
        KnaMapConstIterator::<Key, Value, MAX_KEYS, T, N>::eq(this, other)
    }
}

pub type KnaMapConstIteratorStackEntryI32_4 = KnaMapConstIteratorStackEntry<i32, i32, 4, 5>;

pub type KnaMapConstIteratorStackEntryI32_8 = KnaMapConstIteratorStackEntry<i32, i32, 8, 9>;

#[cfg(feature = "unittests")]
pub type KnaMapConstIteratorStackEntryMockNodeInfo = KnaMapConstIteratorStackEntry<i32, MockNodeInfo, 4, 5>;

pub type KnaMapConstIteratorStackEntryI32KnaMap = KnaMapConstIteratorStackEntry<i32, KnaMapI32_4, 4, 5>;

pub type KnaMapConstIteratorStackEntryValueNodePtrValueNodePtrPair =
    KnaMapConstIteratorStackEntry<pair<*mut ValueNode, *mut ValueNode>, *mut ValueNode, 8, 9>;

pub type KnaMapConstIteratorStackEntryValueNodePtrValueNodePtrTuple =
    KnaMapConstIteratorStackEntry<tuple_2<*mut ValueNode, i32>, *mut ValueNode, 8, 9>;

#[cfg(feature = "unittests")]
pub type KnaMapConstIteratorStackEntryMockAvailableExpression =
    KnaMapConstIteratorStackEntry<u32, MockAvailableExpression, 4, 5>;

pub type KnaMapConstIteratorStackEntryAvailableExpression =
    KnaMapConstIteratorStackEntry<u32, AvailableExpression, 8, 9>;

pub type KnaMapConstIteratorStackEntryValueNodePtrKnaMap =
    KnaMapConstIteratorStackEntry<PropertyKey, KnaMapValueNodePtrValueNodePtr, 8, 9>;

pub type KnaMapConstIteratorStackEntryNodeInfo = KnaMapConstIteratorStackEntry<*mut ValueNode, NodeInfo, 8, 9>;

pub type KnaMapConstIteratorStackEntryValueNodePtrValueNodePtr =
    KnaMapConstIteratorStackEntry<*mut ValueNode, *mut ValueNode, 8, 9>;

pub type KnaMapIteratorI32I32 = KnaMapIterator<i32, i32, 4>;

pub type KnaMapIteratorI32I32KnaMap = KnaMapIterator<i32, KnaMapI32_4, 4>;

pub type KnaMapIteratorValueNodePtrPair = KnaMapIterator<pair<*mut ValueNode, *mut ValueNode>, *mut ValueNode>;

pub type KnaMapIteratorValueNodePtrTuple = KnaMapIterator<tuple_2<*mut ValueNode, i32>, *mut ValueNode>;

pub trait New<Key, Value, const MAX_KEYS: usize, T, const N: usize>: Sized {
    unsafe fn new(pool: *mut KnaMapPool<Key, Value, MAX_KEYS, T, N>) -> Self;
}

impl<Key: Copy, Value: Copy, const MAX_KEYS: usize, const N: usize>
    New<Key, Value, MAX_KEYS, KnaMapLeafNode_2<Key, Value, MAX_KEYS>, N> for KnaMap_2<Key, Value, MAX_KEYS, N>
{
    #[inline(always)]
    unsafe fn new(pool: *mut KnaMapPool<Key, Value, MAX_KEYS, KnaMapLeafNode_2<Key, Value, MAX_KEYS>, N>) -> Self {
        KnaMap_2::<Key, Value, MAX_KEYS, N>::new(pool)
    }
}

impl<Key: Copy, Value: Copy, const MAX_KEYS: usize, const N: usize>
    New<Key, Value, MAX_KEYS, KnaMapLeafNode<Key, Value, MAX_KEYS>, N> for KnaMap<Key, Value, MAX_KEYS, N>
{
    #[inline(always)]
    unsafe fn new(pool: *mut KnaMapPool<Key, Value, MAX_KEYS, KnaMapLeafNode<Key, Value, MAX_KEYS>, N>) -> Self {
        KnaMap::<Key, Value, MAX_KEYS, N>::new(pool)
    }
}

pub trait NewCopy: Sized {
    unsafe fn new_copy(other: *const Self) -> Self;
}

impl<Key: Copy, Value: Copy> NewCopy for KnaMap_2<Key, Value, 4, 5> {
    #[inline(always)]
    unsafe fn new_copy(other: *const Self) -> Self { KnaMap_2::<Key, Value, 4, 5>::new_copy(other) }
}

impl<Key: Copy, Value: Copy, const MAX_KEYS: usize, const N: usize> NewCopy for KnaMap<Key, Value, MAX_KEYS, N> {
    #[inline(always)]
    unsafe fn new_copy(other: *const Self) -> Self { KnaMap::<Key, Value, MAX_KEYS, N>::new_copy(other) }
}

#[cfg(feature = "unittests")]
impl modules_fuzztest::New<*mut KnaMapI32_4, false, (), (), (), false> for KnaMapI32_4 {
    #[inline(always)]
    unsafe fn new(other: *mut Self) -> Self { KnaMapI32_4::new_move(other) }
}

impl modules_fuzztest::New<*mut KnaMapValueNodePtrValueNodePtr, false, (), (), (), false>
    for KnaMapValueNodePtrValueNodePtr
{
    #[inline(always)]
    unsafe fn new(other: *mut Self) -> Self { KnaMapValueNodePtrValueNodePtr::new_move(other) }
}

impl<Key: Copy, Value: Copy, const MAX_KEYS: usize, const N: usize> Destroy<(), (), (), 0, 0, 0>
    for KnaMap_2<Key, Value, MAX_KEYS, N>
{
    #[inline(always)]
    unsafe fn destroy(this: *mut Self) { KnaMap_2::<Key, Value, MAX_KEYS, N>::destroy(this) }
}

impl<Key: Copy, Value: Copy, const MAX_KEYS: usize, const N: usize> Destroy<(), (), (), 0, 0, 0>
    for KnaMap<Key, Value, MAX_KEYS, N>
where
    Self: Release<Key, Value, MAX_KEYS>,
{
    #[inline(always)]
    unsafe fn destroy(this: *mut Self) { KnaMap::<Key, Value, MAX_KEYS, N>::destroy(this) }
}

impl<const MAX_KEYS: usize, const N: usize> AssignMove<*mut KnaMap_2<i32, i32, MAX_KEYS, N>, (), ()>
    for KnaMap_2<i32, i32, MAX_KEYS, N>
{
    #[inline(always)]
    unsafe fn assign_move(this: *mut Self, other: *mut Self) -> *mut Self {
        KnaMap_2::<i32, i32, MAX_KEYS, N>::assign_move(this, other)
    }
}

impl<Key: Copy, Value: Copy> AssignMove<*mut KnaMap<Key, Value, 8, 9>, (), ()> for KnaMap<Key, Value, 8, 9> {
    #[inline(always)]
    unsafe fn assign_move(this: *mut Self, other: *mut Self) -> *mut Self {
        KnaMap::<Key, Value, 8, 9>::assign_move(this, other)
    }
}

pub trait Empty: Sized {
    unsafe fn empty(this: *const Self) -> bool;
}

impl<const MAX_KEYS: usize, const N: usize> Empty for KnaMap_2<i32, i32, MAX_KEYS, N> {
    #[inline(always)]
    unsafe fn empty(this: *const Self) -> bool { KnaMap_2::<i32, i32, MAX_KEYS, N>::empty(this) }
}

impl<Key: Copy, Value: Copy> Empty for KnaMap<Key, Value, 8, 9> {
    #[inline(always)]
    unsafe fn empty(this: *const Self) -> bool { KnaMap::<Key, Value, 8, 9>::empty(this) }
}

pub type KnaMapEraseClosureValueNode = KnaMapEraseClosure<tuple_2<*mut ValueNode, i32>, *mut ValueNode>;

pub type KnaMapEraseClosureI32 = KnaMapEraseClosure<i32, i32, 4>;

pub trait Call_10<T, U>: Sized {
    unsafe fn call(this: *const Self, key: T, p2: *const U) -> bool;
}

impl Call_10<u32, AvailableExpression> for KnaMapEraseClosure<u32, AvailableExpression> {
    #[inline(always)]
    unsafe fn call(this: *const Self, key: u32, p2: *const AvailableExpression) -> bool {
        <KnaMapEraseClosure<u32, AvailableExpression>>::call_u32(this, key, p2)
    }
}

pub trait RemapKeys<T, Key, RemapKeyFn, CombineFn>: Sized {
    unsafe fn remap_keys(this: *mut Self, remap_key: *mut T, combine: *mut CombineFn);
}

impl<const N: bool, T: Copy>
    RemapKeys<
        KnownNodeAspectsRemapPropertyAndContextNodesClosure<N, *mut T>,
        pair<*mut ValueNode, *mut ValueNode>,
        KnownNodeAspectsRemapPropertyAndContextNodesClosure<N, *mut T>,
        KnaMapRemapKeysClosure<
            pair<*mut ValueNode, *mut ValueNode>,
            KnownNodeAspectsRemapPropertyAndContextNodesClosure<N, *mut T>,
        >,
    > for KnaMapValueNodePtrValueNodePtrPair
where
    T: maglev_known_node_aspects::Call_2,
{
    #[inline(always)]
    unsafe fn remap_keys(
        this: *mut Self,
        remap_key: *mut KnownNodeAspectsRemapPropertyAndContextNodesClosure<N, *mut T>,
        combine: *mut KnaMapRemapKeysClosure<
            pair<*mut ValueNode, *mut ValueNode>,
            KnownNodeAspectsRemapPropertyAndContextNodesClosure<N, *mut T>,
        >,
    ) {
        KnaMapValueNodePtrValueNodePtrPair::remap_keys_with_combine::<N, T>(this, remap_key, combine)
    }
}

impl<const N: bool, T: Copy>
    RemapKeys<
        KnownNodeAspectsRemapPropertyAndContextNodesClosureRef<N, *mut T>,
        tuple_2<*mut ValueNode, i32>,
        KnownNodeAspectsRemapPropertyAndContextNodesClosureRef<N, *mut T>,
        KnaMapRemapKeysClosure<
            tuple_2<*mut ValueNode, i32>,
            KnownNodeAspectsRemapPropertyAndContextNodesClosureRef<N, *mut T>,
        >,
    > for KnaMapValueNodePtrValueNodePtrTuple
where
    T: maglev_known_node_aspects::Call_2,
{
    #[inline(always)]
    unsafe fn remap_keys(
        this: *mut Self,
        remap_key: *mut KnownNodeAspectsRemapPropertyAndContextNodesClosureRef<N, *mut T>,
        combine: *mut KnaMapRemapKeysClosure<
            tuple_2<*mut ValueNode, i32>,
            KnownNodeAspectsRemapPropertyAndContextNodesClosureRef<N, *mut T>,
        >,
    ) {
        KnaMapValueNodePtrValueNodePtrTuple::remap_keys_with_combine::<N, T>(this, remap_key, combine)
    }
}

impl<T: Copy> RemapKeys<T, *mut ValueNode, *mut T, KnaMapRemapKeysClosure<*mut ValueNode, *mut T>>
    for KnaMapValueNodePtrValueNodePtr
where
    T: maglev_known_node_aspects::Call_2,
{
    #[inline(always)]
    unsafe fn remap_keys(
        this: *mut Self,
        remap_key: *mut T,
        combine: *mut KnaMapRemapKeysClosure<*mut ValueNode, *mut T>,
    ) {
        KnaMapValueNodePtrValueNodePtr::remap_keys_with_combine::<T>(this, remap_key, combine)
    }
}

pub type KnaMapRemapKeysClosureValueNodePtrTuple = KnaMapRemapKeysClosure<
    tuple_2<*mut ValueNode, i32>,
    KnownNodeAspectsRemapPropertyAndContextNodesClosureRef<
        false,
        *mut KnownNodeAspectsUnwrapIdentitiesAndPhisInKeysClosure,
    >,
>;

pub type KnaMapRemapKeysClosureValueNodePtrTuple_2 = KnaMapRemapKeysClosure<
    tuple_2<*mut ValueNode, i32>,
    KnownNodeAspectsRemapPropertyAndContextNodesClosureRef<true, *mut RemapLoopHeaderPhisClosure>,
>;

pub type KnaMapRemapKeysClosureValueNodePtrPair = KnaMapRemapKeysClosure<
    pair<*mut ValueNode, *mut ValueNode>,
    KnownNodeAspectsRemapPropertyAndContextNodesClosure<true, *mut RemapLoopHeaderPhisClosure>,
>;

pub type KnaMapRemapKeysClosureValueNodePtrPair_2 = KnaMapRemapKeysClosure<
    pair<*mut ValueNode, *mut ValueNode>,
    KnownNodeAspectsRemapPropertyAndContextNodesClosure<
        false,
        *mut KnownNodeAspectsUnwrapIdentitiesAndPhisInKeysClosure,
    >,
>;

pub type KnaMapEraseIfClosureEraseClosureU32 =
    KnaMapEraseIfClosure<u32, AvailableExpression, 8, KnaMapEraseClosure<u32, AvailableExpression>>;

pub type KnaMapEraseIfClosureEraseClosureI32_8 = KnaMapEraseIfClosure<i32, i32, 8, KnaMapEraseClosure<i32, i32>>;

pub type KnaMapEraseIfClosureRemoveBackedgeNodesIfClosureValueNodePtrPair = KnaMapEraseIfClosure<
    pair<*mut ValueNode, *mut ValueNode>,
    *mut ValueNode,
    8,
    KnownNodeAspectsRemoveBackedgeNodesIfClosure_4,
>;

pub type KnaMapEraseIfClosureKnownNodeAspectsClosureValueNode =
    KnaMapEraseIfClosure<*mut ValueNode, *mut ValueNode, 8, KnownNodeAspectsClosure>;

pub type KnaMapEraseIfClosureDestructivelyMergeWithClosureValueNode = KnaMapEraseIfClosure<
    *mut ValueNode,
    *mut ValueNode,
    8,
    KnaMapDestructivelyMergeWithClosureValueNodePtrMergeForLoopClosureRef,
>;

pub type KnaMapEraseIfClosureDestructivelyMergeWithClosurePropertyKey = KnaMapEraseIfClosure<
    PropertyKey,
    KnaMapValueNodePtrValueNodePtr,
    8,
    KnaMapDestructivelyMergeWithClosureValueNodePtrKnaMapMergeForLoopClosureMergeForLoopClosure,
>;

pub type KnaMapEraseIfClosureEraseClosureI32_4 = KnaMapEraseIfClosure<i32, i32, 4, KnaMapEraseClosureI32>;

pub type KnaMapEraseIfClosureClearUnstableNodeAspectsForElementsTransitionClosure = KnaMapEraseIfClosure<
    *mut ValueNode,
    *mut ValueNode,
    8,
    KnownNodeAspectsClearUnstableNodeAspectsForElementsTransitionClosure,
>;

pub type KnaMapEraseIfClosureMergeForLoopClosureValueNode =
    KnaMapEraseIfClosure<*mut ValueNode, *mut ValueNode, 8, KnownNodeAspectsMergeForLoopClosure_9>;

#[cfg(feature = "unittests")]
pub type KnaMapEraseIfClosureTestBodyClosure =
    KnaMapEraseIfClosure<i32, i32, 4, KnaMapTestCopyOnWriteAndPoolFreelistReuseTestTestBodyClosure>;

#[cfg(feature = "unittests")]
pub type KnaMapEraseIfClosureRunRandomizedDifferentialAgainstStdMapClosure4 =
    KnaMapEraseIfClosure<i32, i32, 4, KnaMapTestRunRandomizedDifferentialAgainstStdMapClosure_4<KnaMapI32_4>>;

pub type KnaMapEraseIfClosureKnownNodeAspectsClosurePropertyKey =
    KnaMapEraseIfClosure<PropertyKey, KnaMapValueNodePtrValueNodePtr, 8, KnownNodeAspectsClosure_2>;

#[cfg(feature = "unittests")]
pub type KnaMapEraseIfClosureDestructivelyMergeWithClosureI32_4 = KnaMapEraseIfClosure<i32, i32, 4, KnaMapDestructivelyMergeWithClosureI32RunRandomizedDifferentialAgainstStdMapClosureRunRandomizedDifferentialAgainstStdMapClosure>;

pub type KnaMapEraseIfClosureRemoveBackedgeNodesIfClosureValueNodePtr =
    KnaMapEraseIfClosure<*mut ValueNode, *mut ValueNode, 8, KnownNodeAspectsRemoveBackedgeNodesIfClosure>;

pub type KnaMapEraseIfClosureMergeForLoopClosureU32 =
    KnaMapEraseIfClosure<u32, AvailableExpression, 8, KnownNodeAspectsMergeForLoopClosure_10>;

pub type KnaMapEraseIfClosureRemoveBackedgeNodesIfClosurePropertyKey = KnaMapEraseIfClosure<
    PropertyKey,
    KnaMapValueNodePtrValueNodePtr,
    8,
    KnownNodeAspectsRemoveBackedgeNodesIfClosure_3,
>;

pub type KnaMapEraseIfClosureEraseClosureValueNode =
    KnaMapEraseIfClosure<tuple_2<*mut ValueNode, i32>, *mut ValueNode, 8, KnaMapEraseClosureValueNode>;

#[cfg(feature = "unittests")]
pub type KnaMapEraseIfClosureTestBodyClosure_2 =
    KnaMapEraseIfClosure<i32, i32, 4, KnaMapTestEraseAllInSharedLeafDoesNotAllocateNewLeafTestTestBodyClosure>;

#[cfg(feature = "unittests")]
pub type KnaMapEraseIfClosureRunRandomizedDifferentialAgainstStdMapClosure8 =
    KnaMapEraseIfClosure<i32, i32, 8, KnaMapTestRunRandomizedDifferentialAgainstStdMapClosure_4<KnaMapI32_8>>;

pub type KnaMapEraseIfClosureRemoveBackedgeNodesIfClosureValueNodePtrTuple = KnaMapEraseIfClosure<
    tuple_2<*mut ValueNode, i32>,
    *mut ValueNode,
    8,
    KnownNodeAspectsRemoveBackedgeNodesIfClosure_5,
>;

#[cfg(feature = "unittests")]
pub type KnaMapEraseIfClosureDestructivelyMergeWithClosureI32_8 = KnaMapEraseIfClosure<i32, i32, 8, KnaMapDestructivelyMergeWithClosureI32RunRandomizedDifferentialAgainstStdMapClosureRunRandomizedDifferentialAgainstStdMapClosure_2>;

pub trait Call_7<const MAX_KEYS: usize, unshare_fn_auto>: Sized {
    unsafe fn call(
        this: *const Self,
        leaf: *mut *mut KnaMapLeafNode_2<i32, i32, MAX_KEYS>,
        unshared: bool,
        unshare_fn: *mut unshare_fn_auto,
    ) -> usize;
}

pub trait Call_6<Key, Value, unshare_fn_auto>: Sized {
    unsafe fn call(
        this: *const Self,
        leaf: *mut *mut KnaMapLeafNode<Key, Value>,
        unshared: bool,
        unshare_fn: *mut unshare_fn_auto,
    ) -> usize;
}

impl<const MAX_KEYS: usize, unshare_fn_auto: Copy> Call_7<MAX_KEYS, unshare_fn_auto>
    for KnaMapEraseIfClosure<i32, i32, MAX_KEYS, KnaMapEraseClosure<i32, i32, MAX_KEYS>>
where
    unshare_fn_auto: Call_4<MAX_KEYS>,
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        leaf: *mut *mut KnaMapLeafNode_2<i32, i32, MAX_KEYS>,
        unshared: bool,
        unshare_fn: *mut unshare_fn_auto,
    ) -> usize {
        KnaMapEraseIfClosure::<i32, i32, MAX_KEYS, KnaMapEraseClosure<i32, i32, MAX_KEYS>>::call_2::<unshare_fn_auto>(
            this, leaf, unshared, unshare_fn,
        )
    }
}

#[cfg(feature = "unittests")]
impl<const N: usize, T: Copy, const M: usize> Call_7<N, T>
    for KnaMapEraseIfClosure<
        i32,
        i32,
        N,
        KnaMapDestructivelyMergeWithClosure_6<
            i32,
            i32,
            N,
            KnaMapTestRunRandomizedDifferentialAgainstStdMapClosure<KnaMap_2<i32, i32, N, M>>,
            KnaMapTestRunRandomizedDifferentialAgainstStdMapClosure_2<KnaMap_2<i32, i32, N, M>>,
        >,
    >
where
    T: Call_4<N>,
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        leaf: *mut *mut KnaMapLeafNode_2<i32, i32, N>,
        unshared: bool,
        unshare_fn: *mut T,
    ) -> usize {
        KnaMapEraseIfClosure::<
            i32,
            i32,
            N,
            KnaMapDestructivelyMergeWithClosure_6<
                i32,
                i32,
                N,
                KnaMapTestRunRandomizedDifferentialAgainstStdMapClosure<KnaMap_2<i32, i32, N, M>>,
                KnaMapTestRunRandomizedDifferentialAgainstStdMapClosure_2<KnaMap_2<i32, i32, N, M>>,
            >,
        >::call_3::<T, M>(this, leaf, unshared, unshare_fn)
    }
}

#[cfg(feature = "unittests")]
impl<T: Copy> Call_7<4, T> for KnaMapEraseIfClosureTestBodyClosure_2
where
    T: Call_4<4>,
{
    #[inline(always)]
    unsafe fn call(this: *const Self, leaf: *mut *mut KnaMapLeafNodeI32, unshared: bool, unshare_fn: *mut T) -> usize {
        KnaMapEraseIfClosureTestBodyClosure_2::call_3::<T, 5>(this, leaf, unshared, unshare_fn)
    }
}

#[cfg(feature = "unittests")]
impl<const MAX_KEYS: usize, unshare_fn_auto: Copy, const N: usize> Call_7<MAX_KEYS, unshare_fn_auto>
    for KnaMapEraseIfClosure<
        i32,
        i32,
        MAX_KEYS,
        KnaMapTestRunRandomizedDifferentialAgainstStdMapClosure_4<KnaMap_2<i32, i32, MAX_KEYS, N>>,
    >
where
    unshare_fn_auto: Call_4<MAX_KEYS>,
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        leaf: *mut *mut KnaMapLeafNode_2<i32, i32, MAX_KEYS>,
        unshared: bool,
        unshare_fn: *mut unshare_fn_auto,
    ) -> usize {
        KnaMapEraseIfClosure::<
            i32,
            i32,
            MAX_KEYS,
            KnaMapTestRunRandomizedDifferentialAgainstStdMapClosure_4<KnaMap_2<i32, i32, MAX_KEYS, N>>,
        >::call_4::<unshare_fn_auto>(this, leaf, unshared, unshare_fn)
    }
}

#[cfg(feature = "unittests")]
impl<unshare_fn_auto: Copy> Call_7<4, unshare_fn_auto> for KnaMapEraseIfClosureTestBodyClosure
where
    unshare_fn_auto: Call_4<4>,
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        leaf: *mut *mut KnaMapLeafNodeI32,
        unshared: bool,
        unshare_fn: *mut unshare_fn_auto,
    ) -> usize {
        KnaMapEraseIfClosureTestBodyClosure::call_5::<unshare_fn_auto>(this, leaf, unshared, unshare_fn)
    }
}

impl<T: Copy> Call_6<pair<*mut ValueNode, *mut ValueNode>, *mut ValueNode, T>
    for KnaMapEraseIfClosureRemoveBackedgeNodesIfClosureValueNodePtrPair
where
    T: Call_2<pair<*mut ValueNode, *mut ValueNode>, *mut ValueNode>,
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        leaf: *mut *mut KnaMapLeafNodeValueNodeValueNodePtrPair,
        unshared: bool,
        unshare_fn: *mut T,
    ) -> usize {
        KnaMapEraseIfClosureRemoveBackedgeNodesIfClosureValueNodePtrPair::call_6::<T>(this, leaf, unshared, unshare_fn)
    }
}

impl<T: Copy> Call_6<tuple_2<*mut ValueNode, i32>, *mut ValueNode, T>
    for KnaMapEraseIfClosureRemoveBackedgeNodesIfClosureValueNodePtrTuple
where
    T: Call_2<tuple_2<*mut ValueNode, i32>, *mut ValueNode>,
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        leaf: *mut *mut KnaMapLeafNodeValueNodeValueNodePtrTuple,
        unshared: bool,
        unshare_fn: *mut T,
    ) -> usize {
        KnaMapEraseIfClosureRemoveBackedgeNodesIfClosureValueNodePtrTuple::call_6::<T>(this, leaf, unshared, unshare_fn)
    }
}

impl<unshare_fn_auto: Copy> Call_6<tuple_2<*mut ValueNode, i32>, *mut ValueNode, unshare_fn_auto>
    for KnaMapEraseIfClosureEraseClosureValueNode
where
    unshare_fn_auto: Call_2<tuple_2<*mut ValueNode, i32>, *mut ValueNode>,
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        leaf: *mut *mut KnaMapLeafNodeValueNodeValueNodePtrTuple,
        unshared: bool,
        unshare_fn: *mut unshare_fn_auto,
    ) -> usize {
        KnaMapEraseIfClosureEraseClosureValueNode::call_5::<unshare_fn_auto>(this, leaf, unshared, unshare_fn)
    }
}

impl<T: Copy> Call_6<u32, AvailableExpression, T> for KnaMapEraseIfClosureEraseClosureU32
where
    T: Call_2<u32, AvailableExpression>,
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        leaf: *mut *mut KnaMapLeafNode<u32, AvailableExpression>,
        unshared: bool,
        unshare_fn: *mut T,
    ) -> usize {
        KnaMapEraseIfClosureEraseClosureU32::call_7::<T>(this, leaf, unshared, unshare_fn)
    }
}

impl<T: Copy> Call_6<*mut ValueNode, *mut ValueNode, T>
    for KnaMapEraseIfClosureClearUnstableNodeAspectsForElementsTransitionClosure
where
    T: Call_2<*mut ValueNode, *mut ValueNode>,
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        leaf: *mut *mut KnaMapLeafNode<*mut ValueNode, *mut ValueNode>,
        unshared: bool,
        unshare_fn: *mut T,
    ) -> usize {
        KnaMapEraseIfClosureClearUnstableNodeAspectsForElementsTransitionClosure::call_7::<T>(
            this, leaf, unshared, unshare_fn,
        )
    }
}

impl<T: Copy> Call_6<u32, AvailableExpression, T> for KnaMapEraseIfClosureMergeForLoopClosureU32
where
    T: Call_2<u32, AvailableExpression>,
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        leaf: *mut *mut KnaMapLeafNode<u32, AvailableExpression>,
        unshared: bool,
        unshare_fn: *mut T,
    ) -> usize {
        KnaMapEraseIfClosureMergeForLoopClosureU32::call::<T>(this, leaf, unshared, unshare_fn)
    }
}

impl<T: Copy> Call_6<*mut ValueNode, *mut ValueNode, T> for KnaMapEraseIfClosureRemoveBackedgeNodesIfClosureValueNodePtr
where
    T: Call_2<*mut ValueNode, *mut ValueNode>,
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        leaf: *mut *mut KnaMapLeafNode<*mut ValueNode, *mut ValueNode>,
        unshared: bool,
        unshare_fn: *mut T,
    ) -> usize {
        KnaMapEraseIfClosureRemoveBackedgeNodesIfClosureValueNodePtr::call::<T>(this, leaf, unshared, unshare_fn)
    }
}

impl<T: Copy> Call_6<*mut ValueNode, *mut ValueNode, T> for KnaMapEraseIfClosureKnownNodeAspectsClosureValueNode
where
    T: Call_2<*mut ValueNode, *mut ValueNode>,
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        leaf: *mut *mut KnaMapLeafNode<*mut ValueNode, *mut ValueNode>,
        unshared: bool,
        unshare_fn: *mut T,
    ) -> usize {
        KnaMapEraseIfClosureKnownNodeAspectsClosureValueNode::call::<T>(this, leaf, unshared, unshare_fn)
    }
}

impl<T: Copy> Call_6<*mut ValueNode, *mut ValueNode, T> for KnaMapEraseIfClosureDestructivelyMergeWithClosureValueNode
where
    T: Call_2<*mut ValueNode, *mut ValueNode>,
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        leaf: *mut *mut KnaMapLeafNode<*mut ValueNode, *mut ValueNode>,
        unshared: bool,
        unshare_fn: *mut T,
    ) -> usize {
        KnaMapEraseIfClosureDestructivelyMergeWithClosureValueNode::call_9::<T>(this, leaf, unshared, unshare_fn)
    }
}

impl<T: Copy> Call_6<*mut ValueNode, *mut ValueNode, T> for KnaMapEraseIfClosureMergeForLoopClosureValueNode
where
    T: Call_2<*mut ValueNode, *mut ValueNode>,
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        leaf: *mut *mut KnaMapLeafNode<*mut ValueNode, *mut ValueNode>,
        unshared: bool,
        unshare_fn: *mut T,
    ) -> usize {
        KnaMapEraseIfClosureMergeForLoopClosureValueNode::call_9::<T>(this, leaf, unshared, unshare_fn)
    }
}

pub type KnaMapEraseIfClosureRemoveBackedgeNodesIfClosurePropertyKey_2 = KnaMapEraseIfClosure_2<
    PropertyKey,
    KnaMapValueNodePtrValueNodePtr,
    8,
    KnownNodeAspectsRemoveBackedgeNodesIfClosure_3,
>;

pub type KnaMapEraseIfClosureDestructivelyMergeWithClosurePropertyKey_2 = KnaMapEraseIfClosure_2<
    PropertyKey,
    KnaMapValueNodePtrValueNodePtr,
    8,
    KnaMapDestructivelyMergeWithClosureValueNodePtrKnaMapMergeForLoopClosureMergeForLoopClosure,
>;

pub type KnaMapEraseIfClosureKnownNodeAspectsClosurePropertyKey_2 =
    KnaMapEraseIfClosure_2<PropertyKey, KnaMapValueNodePtrValueNodePtr, 8, KnownNodeAspectsClosure_2>;

pub type KnaMapEraseIfClosureEraseClosureU32_2 =
    KnaMapEraseIfClosure_2<u32, AvailableExpression, 8, KnaMapEraseClosure<u32, AvailableExpression>>;

pub type KnaMapEraseIfClosureMergeForLoopClosureU32_2 =
    KnaMapEraseIfClosure_2<u32, AvailableExpression, 8, KnownNodeAspectsMergeForLoopClosure_10>;

pub type KnaMapEraseIfClosureRemoveBackedgeNodesIfClosureValueNodePtrPair_2 = KnaMapEraseIfClosure_2<
    pair<*mut ValueNode, *mut ValueNode>,
    *mut ValueNode,
    8,
    KnownNodeAspectsRemoveBackedgeNodesIfClosure_4,
>;

pub type KnaMapEraseIfClosureEraseClosureValueNode_2 =
    KnaMapEraseIfClosure_2<tuple_2<*mut ValueNode, i32>, *mut ValueNode, 8, KnaMapEraseClosureValueNode>;

pub type KnaMapEraseIfClosureRemoveBackedgeNodesIfClosureValueNodePtrTuple_2 = KnaMapEraseIfClosure_2<
    tuple_2<*mut ValueNode, i32>,
    *mut ValueNode,
    8,
    KnownNodeAspectsRemoveBackedgeNodesIfClosure_5,
>;

pub type KnaMapEraseIfClosureRemoveBackedgeNodesIfClosureValueNodePtr_2 = KnaMapEraseIfClosure_2<
    *mut ValueNode,
    *mut ValueNode,
    8,
    KnownNodeAspectsRemoveBackedgeNodesIfClosure,
    KnaMapValueNodePtrValueNodePtr,
>;

pub type KnaMapEraseIfClosureMergeForLoopClosureValueNode_2 = KnaMapEraseIfClosure_2<
    *mut ValueNode,
    *mut ValueNode,
    8,
    KnownNodeAspectsMergeForLoopClosure_9,
    KnaMapValueNodePtrValueNodePtr,
>;

pub type KnaMapEraseIfClosureDestructivelyMergeWithClosureValueNode_2 = KnaMapEraseIfClosure_2<
    *mut ValueNode,
    *mut ValueNode,
    8,
    KnaMapDestructivelyMergeWithClosureValueNodePtrMergeForLoopClosureRef,
    KnaMapValueNodePtrValueNodePtr,
>;

pub type KnaMapEraseIfClosureClearUnstableNodeAspectsForElementsTransitionClosure_2 = KnaMapEraseIfClosure_2<
    *mut ValueNode,
    *mut ValueNode,
    8,
    KnownNodeAspectsClearUnstableNodeAspectsForElementsTransitionClosure,
    KnaMapValueNodePtrValueNodePtr,
>;

pub type KnaMapEraseIfClosureKnownNodeAspectsClosureValueNode_2 =
    KnaMapEraseIfClosure_2<*mut ValueNode, *mut ValueNode, 8, KnownNodeAspectsClosure, KnaMapValueNodePtrValueNodePtr>;

#[cfg(feature = "unittests")]
pub type KnaMapEraseIfClosureTestBodyClosure_3 =
    KnaMapEraseIfClosure_2<i32, i32, 4, KnaMapTestCopyOnWriteAndPoolFreelistReuseTestTestBodyClosure, KnaMapI32_4>;

#[cfg(feature = "unittests")]
pub type KnaMapEraseIfClosureTestBodyClosure_4 = KnaMapEraseIfClosure_2<
    i32,
    i32,
    4,
    KnaMapTestEraseAllInSharedLeafDoesNotAllocateNewLeafTestTestBodyClosure,
    KnaMapI32_4,
>;

#[cfg(feature = "unittests")]
pub type KnaMapEraseIfClosureRunRandomizedDifferentialAgainstStdMapClosure4_2 = KnaMapEraseIfClosure_2<
    i32,
    i32,
    4,
    KnaMapTestRunRandomizedDifferentialAgainstStdMapClosure_4<KnaMapI32_4>,
    KnaMapI32_4,
>;

pub type KnaMapEraseIfClosureEraseClosureI32_4_2 =
    KnaMapEraseIfClosure_2<i32, i32, 4, KnaMapEraseClosureI32, KnaMapI32_4>;

#[cfg(feature = "unittests")]
pub type KnaMapEraseIfClosureDestructivelyMergeWithClosureI32_4_2 = KnaMapEraseIfClosure_2<i32, i32, 4, KnaMapDestructivelyMergeWithClosureI32RunRandomizedDifferentialAgainstStdMapClosureRunRandomizedDifferentialAgainstStdMapClosure, KnaMapI32_4>;

#[cfg(feature = "unittests")]
pub type KnaMapEraseIfClosureDestructivelyMergeWithClosureI32_8_2 = KnaMapEraseIfClosure_2<i32, i32, 8, KnaMapDestructivelyMergeWithClosureI32RunRandomizedDifferentialAgainstStdMapClosureRunRandomizedDifferentialAgainstStdMapClosure_2, KnaMapI32_8>;

#[cfg(feature = "unittests")]
pub type KnaMapEraseIfClosureRunRandomizedDifferentialAgainstStdMapClosure8_2 = KnaMapEraseIfClosure_2<
    i32,
    i32,
    8,
    KnaMapTestRunRandomizedDifferentialAgainstStdMapClosure_4<KnaMapI32_8>,
    KnaMapI32_8,
>;

pub type KnaMapEraseIfClosureEraseClosureI32_8_2 =
    KnaMapEraseIfClosure_2<i32, i32, 8, KnaMapEraseClosure<i32, i32>, KnaMapI32_8>;

pub trait Call_4<const MAX_KEYS: usize>: Sized {
    unsafe fn call(this: *const Self, l: *mut *mut KnaMapLeafNode_2<i32, i32, MAX_KEYS>);
}

pub trait Call_2<Key, Value>: Sized {
    unsafe fn call(this: *const Self, l: *mut *mut KnaMapLeafNode<Key, Value>);
}

impl<const MAX_KEYS: usize, Pred: Copy, const N: usize> Call_4<MAX_KEYS>
    for KnaMapEraseIfClosure_2<i32, i32, MAX_KEYS, Pred, KnaMap_2<i32, i32, MAX_KEYS, N>>
{
    #[inline(always)]
    unsafe fn call(this: *const Self, l: *mut *mut KnaMapLeafNode_2<i32, i32, MAX_KEYS>) {
        KnaMapEraseIfClosure_2::<i32, i32, MAX_KEYS, Pred, KnaMap_2<i32, i32, MAX_KEYS, N>>::call_2(this, l)
    }
}

impl<Key: Copy, Value: Copy, Pred: Copy> Call_2<Key, Value>
    for KnaMapEraseIfClosure_2<Key, Value, 8, Pred, KnaMap<Key, Value, 8, 9>>
where
    KnaMap<Key, Value, 8, 9>: UnshareLeaf<Key, Value, 8>,
{
    #[inline(always)]
    unsafe fn call(this: *const Self, l: *mut *mut KnaMapLeafNode<Key, Value>) {
        KnaMapEraseIfClosure_2::<Key, Value, 8, Pred, KnaMap<Key, Value, 8, 9>>::call(this, l)
    }
}

pub type KnaMapEraseIfClosureRemoveBackedgeNodesIfClosureValueNodePtrPair_3 = KnaMapEraseIfClosure_4<
    pair<*mut ValueNode, *mut ValueNode>,
    *mut ValueNode,
    8,
    KnownNodeAspectsRemoveBackedgeNodesIfClosure_4,
>;

#[cfg(feature = "unittests")]
pub type KnaMapEraseIfClosureRunRandomizedDifferentialAgainstStdMapClosure8_3 = KnaMapEraseIfClosure_4<
    i32,
    i32,
    8,
    KnaMapTestRunRandomizedDifferentialAgainstStdMapClosure_4<KnaMapI32_8>,
    KnaMapLeafNode_2<i32, i32>,
    KnaMapI32_8,
>;

#[cfg(feature = "unittests")]
pub type KnaMapEraseIfClosureDestructivelyMergeWithClosureI32_8_3 = KnaMapEraseIfClosure_4<i32, i32, 8, KnaMapDestructivelyMergeWithClosureI32RunRandomizedDifferentialAgainstStdMapClosureRunRandomizedDifferentialAgainstStdMapClosure_2, KnaMapLeafNode_2<i32, i32>, KnaMapI32_8>;

pub type KnaMapEraseIfClosureEraseClosureI32_8_3 =
    KnaMapEraseIfClosure_4<i32, i32, 8, KnaMapEraseClosure<i32, i32>, KnaMapLeafNode_2<i32, i32>, KnaMapI32_8>;

pub type KnaMapEraseIfClosureEraseClosureU32_3 =
    KnaMapEraseIfClosure_4<u32, AvailableExpression, 8, KnaMapEraseClosure<u32, AvailableExpression>>;

pub type KnaMapEraseIfClosureMergeForLoopClosureU32_3 =
    KnaMapEraseIfClosure_4<u32, AvailableExpression, 8, KnownNodeAspectsMergeForLoopClosure_10>;

pub type KnaMapEraseIfClosureMergeForLoopClosureValueNode_3 = KnaMapEraseIfClosure_4<
    *mut ValueNode,
    *mut ValueNode,
    8,
    KnownNodeAspectsMergeForLoopClosure_9,
    KnaMapLeafNode<*mut ValueNode, *mut ValueNode>,
    KnaMapValueNodePtrValueNodePtr,
>;

pub type KnaMapEraseIfClosureClearUnstableNodeAspectsForElementsTransitionClosure_3 = KnaMapEraseIfClosure_4<
    *mut ValueNode,
    *mut ValueNode,
    8,
    KnownNodeAspectsClearUnstableNodeAspectsForElementsTransitionClosure,
    KnaMapLeafNode<*mut ValueNode, *mut ValueNode>,
    KnaMapValueNodePtrValueNodePtr,
>;

pub type KnaMapEraseIfClosureKnownNodeAspectsClosureValueNode_3 = KnaMapEraseIfClosure_4<
    *mut ValueNode,
    *mut ValueNode,
    8,
    KnownNodeAspectsClosure,
    KnaMapLeafNode<*mut ValueNode, *mut ValueNode>,
    KnaMapValueNodePtrValueNodePtr,
>;

pub type KnaMapEraseIfClosureDestructivelyMergeWithClosureValueNode_3 = KnaMapEraseIfClosure_4<
    *mut ValueNode,
    *mut ValueNode,
    8,
    KnaMapDestructivelyMergeWithClosureValueNodePtrMergeForLoopClosureRef,
    KnaMapLeafNode<*mut ValueNode, *mut ValueNode>,
    KnaMapValueNodePtrValueNodePtr,
>;

pub type KnaMapEraseIfClosureRemoveBackedgeNodesIfClosureValueNodePtr_3 = KnaMapEraseIfClosure_4<
    *mut ValueNode,
    *mut ValueNode,
    8,
    KnownNodeAspectsRemoveBackedgeNodesIfClosure,
    KnaMapLeafNode<*mut ValueNode, *mut ValueNode>,
    KnaMapValueNodePtrValueNodePtr,
>;

pub type KnaMapEraseIfClosureEraseClosureI32_4_3 =
    KnaMapEraseIfClosure_4<i32, i32, 4, KnaMapEraseClosureI32, KnaMapLeafNodeI32, KnaMapI32_4>;

#[cfg(feature = "unittests")]
pub type KnaMapEraseIfClosureTestBodyClosure_5 = KnaMapEraseIfClosure_4<
    i32,
    i32,
    4,
    KnaMapTestEraseAllInSharedLeafDoesNotAllocateNewLeafTestTestBodyClosure,
    KnaMapLeafNodeI32,
    KnaMapI32_4,
>;

#[cfg(feature = "unittests")]
pub type KnaMapEraseIfClosureDestructivelyMergeWithClosureI32_4_3 = KnaMapEraseIfClosure_4<i32, i32, 4, KnaMapDestructivelyMergeWithClosureI32RunRandomizedDifferentialAgainstStdMapClosureRunRandomizedDifferentialAgainstStdMapClosure, KnaMapLeafNodeI32, KnaMapI32_4>;

#[cfg(feature = "unittests")]
pub type KnaMapEraseIfClosureRunRandomizedDifferentialAgainstStdMapClosure4_3 = KnaMapEraseIfClosure_4<
    i32,
    i32,
    4,
    KnaMapTestRunRandomizedDifferentialAgainstStdMapClosure_4<KnaMapI32_4>,
    KnaMapLeafNodeI32,
    KnaMapI32_4,
>;

#[cfg(feature = "unittests")]
pub type KnaMapEraseIfClosureTestBodyClosure_6 = KnaMapEraseIfClosure_4<
    i32,
    i32,
    4,
    KnaMapTestCopyOnWriteAndPoolFreelistReuseTestTestBodyClosure,
    KnaMapLeafNodeI32,
    KnaMapI32_4,
>;

pub type KnaMapEraseIfClosureRemoveBackedgeNodesIfClosureValueNodePtrTuple_3 = KnaMapEraseIfClosure_4<
    tuple_2<*mut ValueNode, i32>,
    *mut ValueNode,
    8,
    KnownNodeAspectsRemoveBackedgeNodesIfClosure_5,
>;

pub type KnaMapEraseIfClosureEraseClosureValueNode_3 =
    KnaMapEraseIfClosure_4<tuple_2<*mut ValueNode, i32>, *mut ValueNode, 8, KnaMapEraseClosureValueNode>;

pub type KnaMapEraseIfClosureDestructivelyMergeWithClosurePropertyKey_3 = KnaMapEraseIfClosure_4<
    PropertyKey,
    KnaMapValueNodePtrValueNodePtr,
    8,
    KnaMapDestructivelyMergeWithClosureValueNodePtrKnaMapMergeForLoopClosureMergeForLoopClosure,
>;

pub type KnaMapEraseIfClosureRemoveBackedgeNodesIfClosurePropertyKey_3 = KnaMapEraseIfClosure_4<
    PropertyKey,
    KnaMapValueNodePtrValueNodePtr,
    8,
    KnownNodeAspectsRemoveBackedgeNodesIfClosure_3,
>;

pub type KnaMapEraseIfClosureKnownNodeAspectsClosurePropertyKey_3 =
    KnaMapEraseIfClosure_4<PropertyKey, KnaMapValueNodePtrValueNodePtr, 8, KnownNodeAspectsClosure_2>;

pub type KnaMapEraseIfClosureEraseClosureI32_4_4 =
    KnaMapEraseIfClosure_3<i32, i32, 4, KnaMapEraseClosureI32, KnaMapLeafNodeI32, KnaMapI32_4>;

pub type KnaMapEraseIfClosureDestructivelyMergeWithClosurePropertyKey_4 = KnaMapEraseIfClosure_3<
    PropertyKey,
    KnaMapValueNodePtrValueNodePtr,
    8,
    KnaMapDestructivelyMergeWithClosureValueNodePtrKnaMapMergeForLoopClosureMergeForLoopClosure,
>;

pub type KnaMapEraseIfClosureEraseClosureU32_4 =
    KnaMapEraseIfClosure_3<u32, AvailableExpression, 8, KnaMapEraseClosure<u32, AvailableExpression>>;

pub type KnaMapEraseIfClosureMergeForLoopClosureU32_4 =
    KnaMapEraseIfClosure_3<u32, AvailableExpression, 8, KnownNodeAspectsMergeForLoopClosure_10>;

#[cfg(feature = "unittests")]
pub type KnaMapEraseIfClosureTestBodyClosure_8 = KnaMapEraseIfClosure_3<
    i32,
    i32,
    4,
    KnaMapTestEraseAllInSharedLeafDoesNotAllocateNewLeafTestTestBodyClosure,
    KnaMapLeafNodeI32,
    KnaMapI32_4,
>;

pub type KnaMapEraseIfClosureMergeForLoopClosureValueNode_4 = KnaMapEraseIfClosure_3<
    *mut ValueNode,
    *mut ValueNode,
    8,
    KnownNodeAspectsMergeForLoopClosure_9,
    KnaMapLeafNode<*mut ValueNode, *mut ValueNode>,
    KnaMapValueNodePtrValueNodePtr,
>;

pub type KnaMapEraseIfClosureClearUnstableNodeAspectsForElementsTransitionClosure_4 = KnaMapEraseIfClosure_3<
    *mut ValueNode,
    *mut ValueNode,
    8,
    KnownNodeAspectsClearUnstableNodeAspectsForElementsTransitionClosure,
    KnaMapLeafNode<*mut ValueNode, *mut ValueNode>,
    KnaMapValueNodePtrValueNodePtr,
>;

#[cfg(feature = "unittests")]
pub type KnaMapEraseIfClosureDestructivelyMergeWithClosureI32_4_4 = KnaMapEraseIfClosure_3<i32, i32, 4, KnaMapDestructivelyMergeWithClosureI32RunRandomizedDifferentialAgainstStdMapClosureRunRandomizedDifferentialAgainstStdMapClosure, KnaMapLeafNodeI32, KnaMapI32_4>;

pub type KnaMapEraseIfClosureRemoveBackedgeNodesIfClosureValueNodePtrTuple_4 = KnaMapEraseIfClosure_3<
    tuple_2<*mut ValueNode, i32>,
    *mut ValueNode,
    8,
    KnownNodeAspectsRemoveBackedgeNodesIfClosure_5,
>;

pub type KnaMapEraseIfClosureKnownNodeAspectsClosureValueNode_4 = KnaMapEraseIfClosure_3<
    *mut ValueNode,
    *mut ValueNode,
    8,
    KnownNodeAspectsClosure,
    KnaMapLeafNode<*mut ValueNode, *mut ValueNode>,
    KnaMapValueNodePtrValueNodePtr,
>;

pub type KnaMapEraseIfClosureEraseClosureValueNode_4 =
    KnaMapEraseIfClosure_3<tuple_2<*mut ValueNode, i32>, *mut ValueNode, 8, KnaMapEraseClosureValueNode>;

#[cfg(feature = "unittests")]
pub type KnaMapEraseIfClosureRunRandomizedDifferentialAgainstStdMapClosure8_4 = KnaMapEraseIfClosure_3<
    i32,
    i32,
    8,
    KnaMapTestRunRandomizedDifferentialAgainstStdMapClosure_4<KnaMapI32_8>,
    KnaMapLeafNode_2<i32, i32>,
    KnaMapI32_8,
>;

pub type KnaMapEraseIfClosureRemoveBackedgeNodesIfClosurePropertyKey_4 = KnaMapEraseIfClosure_3<
    PropertyKey,
    KnaMapValueNodePtrValueNodePtr,
    8,
    KnownNodeAspectsRemoveBackedgeNodesIfClosure_3,
>;

#[cfg(feature = "unittests")]
pub type KnaMapEraseIfClosureRunRandomizedDifferentialAgainstStdMapClosure4_4 = KnaMapEraseIfClosure_3<
    i32,
    i32,
    4,
    KnaMapTestRunRandomizedDifferentialAgainstStdMapClosure_4<KnaMapI32_4>,
    KnaMapLeafNodeI32,
    KnaMapI32_4,
>;

#[cfg(feature = "unittests")]
pub type KnaMapEraseIfClosureDestructivelyMergeWithClosureI32_8_4 = KnaMapEraseIfClosure_3<i32, i32, 8, KnaMapDestructivelyMergeWithClosureI32RunRandomizedDifferentialAgainstStdMapClosureRunRandomizedDifferentialAgainstStdMapClosure_2, KnaMapLeafNode_2<i32, i32>, KnaMapI32_8>;

pub type KnaMapEraseIfClosureDestructivelyMergeWithClosureValueNode_4 = KnaMapEraseIfClosure_3<
    *mut ValueNode,
    *mut ValueNode,
    8,
    KnaMapDestructivelyMergeWithClosureValueNodePtrMergeForLoopClosureRef,
    KnaMapLeafNode<*mut ValueNode, *mut ValueNode>,
    KnaMapValueNodePtrValueNodePtr,
>;

pub type KnaMapEraseIfClosureEraseClosureI32_8_4 =
    KnaMapEraseIfClosure_3<i32, i32, 8, KnaMapEraseClosure<i32, i32>, KnaMapLeafNode_2<i32, i32>, KnaMapI32_8>;

#[cfg(feature = "unittests")]
pub type KnaMapEraseIfClosureTestBodyClosure_7 = KnaMapEraseIfClosure_3<
    i32,
    i32,
    4,
    KnaMapTestCopyOnWriteAndPoolFreelistReuseTestTestBodyClosure,
    KnaMapLeafNodeI32,
    KnaMapI32_4,
>;

pub type KnaMapEraseIfClosureRemoveBackedgeNodesIfClosureValueNodePtr_4 = KnaMapEraseIfClosure_3<
    *mut ValueNode,
    *mut ValueNode,
    8,
    KnownNodeAspectsRemoveBackedgeNodesIfClosure,
    KnaMapLeafNode<*mut ValueNode, *mut ValueNode>,
    KnaMapValueNodePtrValueNodePtr,
>;

pub type KnaMapEraseIfClosureRemoveBackedgeNodesIfClosureValueNodePtrPair_4 = KnaMapEraseIfClosure_3<
    pair<*mut ValueNode, *mut ValueNode>,
    *mut ValueNode,
    8,
    KnownNodeAspectsRemoveBackedgeNodesIfClosure_4,
>;

pub type KnaMapEraseIfClosureKnownNodeAspectsClosurePropertyKey_4 =
    KnaMapEraseIfClosure_3<PropertyKey, KnaMapValueNodePtrValueNodePtr, 8, KnownNodeAspectsClosure_2>;

impl<const MAX_KEYS: usize, Pred: Copy, const N: usize> Call_4<MAX_KEYS>
    for KnaMapEraseIfClosure_3<
        i32,
        i32,
        MAX_KEYS,
        Pred,
        KnaMapLeafNode_2<i32, i32, MAX_KEYS>,
        KnaMap_2<i32, i32, MAX_KEYS, N>,
    >
{
    #[inline(always)]
    unsafe fn call(this: *const Self, l: *mut *mut KnaMapLeafNode_2<i32, i32, MAX_KEYS>) {
        KnaMapEraseIfClosure_3::<
            i32,
            i32,
            MAX_KEYS,
            Pred,
            KnaMapLeafNode_2<i32, i32, MAX_KEYS>,
            KnaMap_2<i32, i32, MAX_KEYS, N>,
        >::call_2(this, l)
    }
}

impl<Key: Copy, Value: Copy, Pred: Copy> Call_2<Key, Value>
    for KnaMapEraseIfClosure_3<Key, Value, 8, Pred, KnaMapLeafNode<Key, Value>, KnaMap<Key, Value, 8, 9>>
where
    KnaMap<Key, Value, 8, 9>: Release<Key, Value, 8> + UnshareLeaf<Key, Value, 8>,
{
    #[inline(always)]
    unsafe fn call(this: *const Self, l: *mut *mut KnaMapLeafNode<Key, Value>) {
        KnaMapEraseIfClosure_3::<Key, Value, 8, Pred, KnaMapLeafNode<Key, Value>, KnaMap<Key, Value, 8, 9>>::call(
            this, l,
        )
    }
}

pub trait DestructivelyMergeWith<T, U, MergeFunc, KeepLhsOnlyFunc>: Sized {
    unsafe fn destructively_merge_with(this: *mut Self, rhs: *const Self, merge: *mut T, keep_lhs_only: *mut U);
}

impl DestructivelyMergeWith<DefaultMergeFunc, NeverKeepLhsOnly, DefaultMergeFunc, NeverKeepLhsOnly>
    for KnaMapValueNodePtrValueNodePtrPair
{
    #[inline(always)]
    unsafe fn destructively_merge_with(
        this: *mut Self,
        rhs: *const Self,
        merge: *mut DefaultMergeFunc,
        keep_lhs_only: *mut NeverKeepLhsOnly,
    ) {
        KnaMapValueNodePtrValueNodePtrPair::destructively_merge_with_value_node_ptr_pair(
            this,
            rhs,
            merge,
            keep_lhs_only,
        )
    }
}

impl<MergeFunc: Copy> DestructivelyMergeWith<MergeFunc, NeverKeepLhsOnly, MergeFunc, NeverKeepLhsOnly>
    for KnaMapValueNodePtrValueNodePtrTuple
where
    MergeFunc: maglev_known_node_aspects::Call_3,
{
    #[inline(always)]
    unsafe fn destructively_merge_with(
        this: *mut Self,
        rhs: *const Self,
        merge: *mut MergeFunc,
        keep_lhs_only: *mut NeverKeepLhsOnly,
    ) {
        KnaMapValueNodePtrValueNodePtrTuple::destructively_merge_with::<MergeFunc>(this, rhs, merge, keep_lhs_only)
    }
}

impl
    DestructivelyMergeWith<
        KnownNodeAspectsMergeClosure_2,
        NeverKeepLhsOnly,
        KnownNodeAspectsMergeClosure_2,
        NeverKeepLhsOnly,
    > for KnaMapAvailableExpression
{
    #[inline(always)]
    unsafe fn destructively_merge_with(
        this: *mut Self,
        rhs: *const Self,
        merge: *mut KnownNodeAspectsMergeClosure_2,
        keep_lhs_only: *mut NeverKeepLhsOnly,
    ) {
        KnaMapAvailableExpression::destructively_merge_with_u32(this, rhs, merge, keep_lhs_only)
    }
}

impl<T: Copy> DestructivelyMergeWith<T, NeverKeepLhsOnly, *mut T, NeverKeepLhsOnly> for KnaMapValueNodePtrKnaMap
where
    T: maglev_known_node_aspects::Call<
            PropertyKey,
            *mut KnaMapValueNodePtrValueNodePtr,
            *const KnaMapValueNodePtrValueNodePtr,
        >,
{
    #[inline(always)]
    unsafe fn destructively_merge_with(
        this: *mut Self,
        rhs: *const Self,
        merge: *mut T,
        keep_lhs_only: *mut NeverKeepLhsOnly,
    ) {
        KnaMapValueNodePtrKnaMap::destructively_merge_with_property_key_kna_map::<T>(this, rhs, merge, keep_lhs_only)
    }
}

impl
    DestructivelyMergeWith<
        KnownNodeAspectsMergeForLoopClosure,
        KnownNodeAspectsMergeForLoopClosure_4,
        *mut KnownNodeAspectsMergeForLoopClosure,
        *mut KnownNodeAspectsMergeForLoopClosure_4,
    > for KnaMapValueNodePtrKnaMap
{
    #[inline(always)]
    unsafe fn destructively_merge_with(
        this: *mut Self,
        rhs: *const Self,
        merge: *mut KnownNodeAspectsMergeForLoopClosure,
        keep_lhs_only: *mut KnownNodeAspectsMergeForLoopClosure_4,
    ) {
        KnaMapValueNodePtrKnaMap::destructively_merge_with_property_key(this, rhs, merge, keep_lhs_only)
    }
}

impl<MergeFunc: Copy, Value: Copy> DestructivelyMergeWith<MergeFunc, NeverKeepLhsOnly, MergeFunc, NeverKeepLhsOnly>
    for KnaMap<*mut ValueNode, Value, 8, 9>
where
    SmallVector<*mut KnaMapTreeNodeBase<*mut ValueNode, Value>, 64>: rt::Destroy,
    SmallVector<*mut KnaMapLeafNode<*mut ValueNode, Value>, 64>: rt::Destroy,
    Self: Release<*mut ValueNode, Value, 8>
        + CanSkipSharedRange<
            KnaMapConstIterator<*mut ValueNode, Value, 8, KnaMapLeafNode<*mut ValueNode, Value>, 9>,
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
        KnaMapLeafNode<*mut ValueNode, Value>,
        MergeFunc,
        NeverKeepLhsOnly,
        9,
    >: Call_8<
            Value,
            KnaMapDestructivelyMergeWithClosure_3<*mut ValueNode, Value, 8, MergeFunc, NeverKeepLhsOnly, Self>,
        > + Call_8<
            Value,
            KnaMapDestructivelyMergeWithClosure_4<
                *mut ValueNode,
                Value,
                8,
                MergeFunc,
                NeverKeepLhsOnly,
                KnaMapLeafNode<*mut ValueNode, Value>,
                Self,
            >,
        >,
{
    #[inline(always)]
    unsafe fn destructively_merge_with(
        this: *mut Self,
        rhs: *const Self,
        merge: *mut MergeFunc,
        keep_lhs_only: *mut NeverKeepLhsOnly,
    ) {
        KnaMap::<*mut ValueNode, Value, 8, 9>::destructively_merge_with_value_node_ptr_kna_map::<MergeFunc>(
            this,
            rhs,
            merge,
            keep_lhs_only,
        )
    }
}

impl
    DestructivelyMergeWith<
        KnownNodeAspectsMergeForLoopClosure_3,
        KnownNodeAspectsMergeForLoopClosure_2,
        *mut KnownNodeAspectsMergeForLoopClosure_3,
        *mut KnownNodeAspectsMergeForLoopClosure_2,
    > for KnaMapValueNodePtrValueNodePtr
{
    #[inline(always)]
    unsafe fn destructively_merge_with(
        this: *mut Self,
        rhs: *const Self,
        merge: *mut KnownNodeAspectsMergeForLoopClosure_3,
        keep_lhs_only: *mut KnownNodeAspectsMergeForLoopClosure_2,
    ) {
        KnaMapValueNodePtrValueNodePtr::destructively_merge_with_value_node_ptr_merge_for_loop_closure(
            this,
            rhs,
            merge,
            keep_lhs_only,
        )
    }
}

#[cfg(feature = "unittests")]
pub type KnaMapDestructivelyMergeWithClosureI32RunRandomizedDifferentialAgainstStdMapClosureRunRandomizedDifferentialAgainstStdMapClosure_2 =
    KnaMapDestructivelyMergeWithClosure_6<
        i32,
        i32,
        8,
        KnaMapTestRunRandomizedDifferentialAgainstStdMapClosure<KnaMapI32_8>,
        KnaMapTestRunRandomizedDifferentialAgainstStdMapClosure_2<KnaMapI32_8>,
    >;

#[cfg(feature = "unittests")]
pub type KnaMapDestructivelyMergeWithClosureI32RunRandomizedDifferentialAgainstStdMapClosureRunRandomizedDifferentialAgainstStdMapClosure =
    KnaMapDestructivelyMergeWithClosure_6<
        i32,
        i32,
        4,
        KnaMapTestRunRandomizedDifferentialAgainstStdMapClosure<KnaMapI32_4>,
        KnaMapTestRunRandomizedDifferentialAgainstStdMapClosure_2<KnaMapI32_4>,
    >;

pub type KnaMapDestructivelyMergeWithClosureValueNodePtrMergeForLoopClosureRef = KnaMapDestructivelyMergeWithClosure_6<
    *mut ValueNode,
    *mut ValueNode,
    8,
    *mut KnownNodeAspectsMergeForLoopClosure_3,
    *mut KnownNodeAspectsMergeForLoopClosure_2,
    KnownNodeAspectsMergeForLoopClosure_2,
>;

pub type KnaMapDestructivelyMergeWithClosureValueNodePtrKnaMapMergeForLoopClosureMergeForLoopClosure =
    KnaMapDestructivelyMergeWithClosure_6<
        PropertyKey,
        KnaMapValueNodePtrValueNodePtr,
        8,
        *mut KnownNodeAspectsMergeForLoopClosure,
        *mut KnownNodeAspectsMergeForLoopClosure_4,
        KnownNodeAspectsMergeForLoopClosure_4,
    >;

pub trait Call_5<T, U>: Sized {
    unsafe fn call(this: *const Self, k: T, v: *mut U) -> bool;
}

impl<U: Copy, Value: Copy, Key: Copy, const MAX_KEYS: usize, MergeFunc: Copy, KeepLhsOnlyFunc: Copy, T: Copy>
    Call_5<U, Value> for KnaMapDestructivelyMergeWithClosure_6<Key, Value, MAX_KEYS, MergeFunc, KeepLhsOnlyFunc, T>
where
    T: maglev_known_node_aspects::Call_6<U, Value>,
{
    #[inline(always)]
    unsafe fn call(this: *const Self, k: U, v: *mut Value) -> bool {
        KnaMapDestructivelyMergeWithClosure_6::<Key, Value, MAX_KEYS, MergeFunc, KeepLhsOnlyFunc, T>::call::<U>(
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

pub type KnaMapDestructivelyMergeWithClosureValueNodePtrMergeForLoopClosureValueNodePtr =
    KnaMapDestructivelyMergeWithClosure_2<
        *mut ValueNode,
        *mut ValueNode,
        8,
        KnownNodeAspectsMergeForLoopClosure_6,
        NeverKeepLhsOnly,
    >;

#[cfg(feature = "unittests")]
pub type KnaMapDestructivelyMergeWithClosureI32RunRandomizedDifferentialAgainstStdMapClosureNeverKeepLhsOnly_2 =
    KnaMapDestructivelyMergeWithClosure_2<
        i32,
        i32,
        8,
        KnaMapTestRunRandomizedDifferentialAgainstStdMapClosure_3<KnaMapI32_8>,
        NeverKeepLhsOnly,
    >;

#[cfg(feature = "unittests")]
pub type KnaMapDestructivelyMergeWithClosureI32RunRandomizedDifferentialAgainstStdMapClosureRunRandomizedDifferentialAgainstStdMapClosure_3 =
    KnaMapDestructivelyMergeWithClosure_2<
        i32,
        i32,
        4,
        KnaMapTestRunRandomizedDifferentialAgainstStdMapClosure<KnaMapI32_4>,
        KnaMapTestRunRandomizedDifferentialAgainstStdMapClosure_2<KnaMapI32_4>,
    >;

#[cfg(feature = "unittests")]
pub type KnaMapDestructivelyMergeWithClosureI32RunRandomizedDifferentialAgainstStdMapClosureNeverKeepLhsOnly =
    KnaMapDestructivelyMergeWithClosure_2<
        i32,
        i32,
        4,
        KnaMapTestRunRandomizedDifferentialAgainstStdMapClosure_3<KnaMapI32_4>,
        NeverKeepLhsOnly,
    >;

pub type KnaMapDestructivelyMergeWithClosureValueNodePtrKnaMapMergeForLoopClosureMergeForLoopClosure_2 =
    KnaMapDestructivelyMergeWithClosure_2<
        PropertyKey,
        KnaMapValueNodePtrValueNodePtr,
        8,
        *mut KnownNodeAspectsMergeForLoopClosure,
        *mut KnownNodeAspectsMergeForLoopClosure_4,
        KnownNodeAspectsMergeForLoopClosure,
    >;

pub type KnaMapDestructivelyMergeWithClosureValueNodePtrMergeForLoopClosureValueNodePtrTuple =
    KnaMapDestructivelyMergeWithClosure_2<
        tuple_2<*mut ValueNode, i32>,
        *mut ValueNode,
        8,
        KnownNodeAspectsMergeForLoopClosure_8,
        NeverKeepLhsOnly,
    >;

pub type KnaMapDestructivelyMergeWithClosureValueNodePtrKnaMapMergeClosure = KnaMapDestructivelyMergeWithClosure_2<
    PropertyKey,
    KnaMapValueNodePtrValueNodePtr,
    8,
    *mut KnownNodeAspectsMergeClosure_3,
    NeverKeepLhsOnly,
    KnownNodeAspectsMergeClosure_3,
>;

pub type KnaMapDestructivelyMergeWithClosureValueNodePtrMergeForLoopClosureValueNodePtrTuple_2 =
    KnaMapDestructivelyMergeWithClosure_2<
        tuple_2<*mut ValueNode, i32>,
        *mut ValueNode,
        8,
        KnownNodeAspectsMergeForLoopClosure_7,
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
        KnaMapTestRunRandomizedDifferentialAgainstStdMapClosure<KnaMapI32_8>,
        KnaMapTestRunRandomizedDifferentialAgainstStdMapClosure_2<KnaMapI32_8>,
    >;

pub type KnaMapDestructivelyMergeWithClosureValueNodePtrMergeForLoopClosureRef_2 =
    KnaMapDestructivelyMergeWithClosure_2<
        *mut ValueNode,
        *mut ValueNode,
        8,
        *mut KnownNodeAspectsMergeForLoopClosure_3,
        *mut KnownNodeAspectsMergeForLoopClosure_2,
        KnownNodeAspectsMergeForLoopClosure_3,
    >;

pub type KnaMapDestructivelyMergeWithClosureValueNodePtrDefaultMergeFuncValueNodePtr =
    KnaMapDestructivelyMergeWithClosure_2<*mut ValueNode, *mut ValueNode, 8, DefaultMergeFunc, NeverKeepLhsOnly>;

pub type KnaMapDestructivelyMergeWithClosureI32DefaultMergeFunc =
    KnaMapDestructivelyMergeWithClosure_2<i32, i32, 4, DefaultMergeFunc, NeverKeepLhsOnly>;

pub type KnaMapDestructivelyMergeWithClosureValueNodePtrDefaultMergeFuncValueNodePtrTuple =
    KnaMapDestructivelyMergeWithClosure_2<
        tuple_2<*mut ValueNode, i32>,
        *mut ValueNode,
        8,
        DefaultMergeFunc,
        NeverKeepLhsOnly,
    >;

pub type KnaMapDestructivelyMergeWithClosureValueNodePtrDefaultMergeFuncValueNodePtrPair =
    KnaMapDestructivelyMergeWithClosure_2<
        pair<*mut ValueNode, *mut ValueNode>,
        *mut ValueNode,
        8,
        DefaultMergeFunc,
        NeverKeepLhsOnly,
    >;

pub type KnaMapDestructivelyMergeWithClosureValueNodePtrKnaMapMergeForLoopClosureNeverKeepLhsOnly =
    KnaMapDestructivelyMergeWithClosure_2<
        PropertyKey,
        KnaMapValueNodePtrValueNodePtr,
        8,
        *mut KnownNodeAspectsMergeForLoopClosure_5,
        NeverKeepLhsOnly,
        KnownNodeAspectsMergeForLoopClosure_5,
    >;

pub type KnaMapDestructivelyMergeWithClosureNodeInfo =
    KnaMapDestructivelyMergeWithClosure_2<*mut ValueNode, NodeInfo, 8, KnownNodeAspectsMergeClosure, NeverKeepLhsOnly>;

#[cfg(feature = "unittests")]
pub type KnaMapDestructivelyMergeWithClosureI32KnaMap = KnaMapDestructivelyMergeWithClosure_2<
    i32,
    KnaMapI32_4,
    4,
    KnaMapTestFindConstVsMutableAndSharedInnerMapDestructiveMergeTestTestBodyClosure,
    NeverKeepLhsOnly,
>;

#[cfg(feature = "unittests")]
pub type KnaMapDestructivelyMergeWithClosureI32KnaMap_2 = KnaMapDestructivelyMergeWithClosure<
    i32,
    KnaMapI32_4,
    4,
    KnaMapTestFindConstVsMutableAndSharedInnerMapDestructiveMergeTestTestBodyClosure,
    NeverKeepLhsOnly,
    KnaMapLeafNodeI32KnaMap,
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
    KnaMapLeafNode<u32, AvailableExpression>,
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
    KnaMapLeafNodeMockAvailableExpression,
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
    KnaMapLeafNodeMockAvailableExpression,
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
        KnaMapTestRunRandomizedDifferentialAgainstStdMapClosure<KnaMapI32_8>,
        KnaMapTestRunRandomizedDifferentialAgainstStdMapClosure_2<KnaMapI32_8>,
        KnaMapLeafNode_2<i32, i32>,
        KnaMapTestRunRandomizedDifferentialAgainstStdMapClosure<KnaMapI32_8>,
        KnaMapTestRunRandomizedDifferentialAgainstStdMapClosure_2<KnaMapI32_8>,
        9,
    >;

#[cfg(feature = "unittests")]
pub type KnaMapDestructivelyMergeWithClosureI32RunRandomizedDifferentialAgainstStdMapClosureNeverKeepLhsOnly_3 =
    KnaMapDestructivelyMergeWithClosure<
        i32,
        i32,
        8,
        KnaMapTestRunRandomizedDifferentialAgainstStdMapClosure_3<KnaMapI32_8>,
        NeverKeepLhsOnly,
        KnaMapLeafNode_2<i32, i32>,
        KnaMapTestRunRandomizedDifferentialAgainstStdMapClosure_3<KnaMapI32_8>,
        NeverKeepLhsOnly,
        9,
    >;

pub type KnaMapDestructivelyMergeWithClosureValueNodePtrDefaultMergeFuncValueNodePtrPair_2 =
    KnaMapDestructivelyMergeWithClosure<
        pair<*mut ValueNode, *mut ValueNode>,
        *mut ValueNode,
        8,
        DefaultMergeFunc,
        NeverKeepLhsOnly,
        KnaMapLeafNodeValueNodeValueNodePtrPair,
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
        KnaMapTestRunRandomizedDifferentialAgainstStdMapClosure<KnaMapI32_4>,
        KnaMapTestRunRandomizedDifferentialAgainstStdMapClosure_2<KnaMapI32_4>,
        KnaMapLeafNodeI32,
        KnaMapTestRunRandomizedDifferentialAgainstStdMapClosure<KnaMapI32_4>,
        KnaMapTestRunRandomizedDifferentialAgainstStdMapClosure_2<KnaMapI32_4>,
        5,
    >;

#[cfg(feature = "unittests")]
pub type KnaMapDestructivelyMergeWithClosureI32RunRandomizedDifferentialAgainstStdMapClosureNeverKeepLhsOnly_4 =
    KnaMapDestructivelyMergeWithClosure<
        i32,
        i32,
        4,
        KnaMapTestRunRandomizedDifferentialAgainstStdMapClosure_3<KnaMapI32_4>,
        NeverKeepLhsOnly,
        KnaMapLeafNodeI32,
        KnaMapTestRunRandomizedDifferentialAgainstStdMapClosure_3<KnaMapI32_4>,
        NeverKeepLhsOnly,
        5,
    >;

pub type KnaMapDestructivelyMergeWithClosureI32DefaultMergeFunc_2 = KnaMapDestructivelyMergeWithClosure<
    i32,
    i32,
    4,
    DefaultMergeFunc,
    NeverKeepLhsOnly,
    KnaMapLeafNodeI32,
    DefaultMergeFunc,
    NeverKeepLhsOnly,
    5,
>;

pub type KnaMapDestructivelyMergeWithClosureValueNodePtrDefaultMergeFuncValueNodePtr_2 =
    KnaMapDestructivelyMergeWithClosure<
        *mut ValueNode,
        *mut ValueNode,
        8,
        DefaultMergeFunc,
        NeverKeepLhsOnly,
        KnaMapLeafNode<*mut ValueNode, *mut ValueNode>,
        DefaultMergeFunc,
        NeverKeepLhsOnly,
        9,
    >;

pub type KnaMapDestructivelyMergeWithClosureValueNodePtrMergeForLoopClosureRef_3 = KnaMapDestructivelyMergeWithClosure<
    *mut ValueNode,
    *mut ValueNode,
    8,
    *mut KnownNodeAspectsMergeForLoopClosure_3,
    *mut KnownNodeAspectsMergeForLoopClosure_2,
    KnaMapLeafNode<*mut ValueNode, *mut ValueNode>,
    KnownNodeAspectsMergeForLoopClosure_3,
    KnownNodeAspectsMergeForLoopClosure_2,
    9,
>;

pub type KnaMapDestructivelyMergeWithClosureValueNodePtrMergeForLoopClosureValueNodePtr_2 =
    KnaMapDestructivelyMergeWithClosure<
        *mut ValueNode,
        *mut ValueNode,
        8,
        KnownNodeAspectsMergeForLoopClosure_6,
        NeverKeepLhsOnly,
        KnaMapLeafNode<*mut ValueNode, *mut ValueNode>,
        KnownNodeAspectsMergeForLoopClosure_6,
        NeverKeepLhsOnly,
        9,
    >;

pub type KnaMapDestructivelyMergeWithClosureValueNodePtrKnaMapMergeForLoopClosureNeverKeepLhsOnly_2 =
    KnaMapDestructivelyMergeWithClosure<
        PropertyKey,
        KnaMapValueNodePtrValueNodePtr,
        8,
        *mut KnownNodeAspectsMergeForLoopClosure_5,
        NeverKeepLhsOnly,
        KnaMapLeafNode<PropertyKey, KnaMapValueNodePtrValueNodePtr>,
        KnownNodeAspectsMergeForLoopClosure_5,
        NeverKeepLhsOnly,
        9,
    >;

pub type KnaMapDestructivelyMergeWithClosureValueNodePtrKnaMapMergeForLoopClosureMergeForLoopClosure_3 =
    KnaMapDestructivelyMergeWithClosure<
        PropertyKey,
        KnaMapValueNodePtrValueNodePtr,
        8,
        *mut KnownNodeAspectsMergeForLoopClosure,
        *mut KnownNodeAspectsMergeForLoopClosure_4,
        KnaMapLeafNode<PropertyKey, KnaMapValueNodePtrValueNodePtr>,
        KnownNodeAspectsMergeForLoopClosure,
        KnownNodeAspectsMergeForLoopClosure_4,
        9,
    >;

pub type KnaMapDestructivelyMergeWithClosureValueNodePtrKnaMapMergeClosure_2 = KnaMapDestructivelyMergeWithClosure<
    PropertyKey,
    KnaMapValueNodePtrValueNodePtr,
    8,
    *mut KnownNodeAspectsMergeClosure_3,
    NeverKeepLhsOnly,
    KnaMapLeafNode<PropertyKey, KnaMapValueNodePtrValueNodePtr>,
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
    KnaMapLeafNode<*mut ValueNode, NodeInfo>,
    KnownNodeAspectsMergeClosure,
    NeverKeepLhsOnly,
    9,
>;

pub type KnaMapDestructivelyMergeWithClosureValueNodePtrMergeForLoopClosureValueNodePtrTuple_4 =
    KnaMapDestructivelyMergeWithClosure<
        tuple_2<*mut ValueNode, i32>,
        *mut ValueNode,
        8,
        KnownNodeAspectsMergeForLoopClosure_8,
        NeverKeepLhsOnly,
        KnaMapLeafNodeValueNodeValueNodePtrTuple,
        KnownNodeAspectsMergeForLoopClosure_8,
        NeverKeepLhsOnly,
        9,
    >;

pub type KnaMapDestructivelyMergeWithClosureValueNodePtrDefaultMergeFuncValueNodePtrTuple_2 =
    KnaMapDestructivelyMergeWithClosure<
        tuple_2<*mut ValueNode, i32>,
        *mut ValueNode,
        8,
        DefaultMergeFunc,
        NeverKeepLhsOnly,
        KnaMapLeafNodeValueNodeValueNodePtrTuple,
        DefaultMergeFunc,
        NeverKeepLhsOnly,
        9,
    >;

pub type KnaMapDestructivelyMergeWithClosureValueNodePtrMergeForLoopClosureValueNodePtrTuple_3 =
    KnaMapDestructivelyMergeWithClosure<
        tuple_2<*mut ValueNode, i32>,
        *mut ValueNode,
        8,
        KnownNodeAspectsMergeForLoopClosure_7,
        NeverKeepLhsOnly,
        KnaMapLeafNodeValueNodeValueNodePtrTuple,
        KnownNodeAspectsMergeForLoopClosure_7,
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
    KnaMapLeafNodeMockNodeInfo,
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
    KnaMapLeafNodeMockNodeInfo,
    KnaMapTestDestructivelyMergeWithNodeInfoAndAvailableExpressionFlavorsTestTestBodyClosure_2,
    NeverKeepLhsOnly,
    5,
>;

pub trait Call_9<Value, const MAX_KEYS: usize, unshare_fn_auto>: Sized {
    unsafe fn call(
        this: *const Self,
        leaf: *mut *mut KnaMapLeafNode_2<i32, Value, MAX_KEYS>,
        unshared: bool,
        unshare_fn: *mut unshare_fn_auto,
    ) -> usize;
}

pub trait Call_8<Value, unshare_fn_auto>: Sized {
    unsafe fn call(
        this: *const Self,
        leaf: *mut *mut KnaMapLeafNode<*mut ValueNode, Value>,
        unshared: bool,
        unshare_fn: *mut unshare_fn_auto,
    ) -> usize;
}

#[cfg(feature = "unittests")]
impl<const MAX_KEYS: usize, unshare_fn_auto: Copy, const N: usize> Call_9<i32, MAX_KEYS, unshare_fn_auto>
    for KnaMapDestructivelyMergeWithClosure<
        i32,
        i32,
        MAX_KEYS,
        KnaMapTestRunRandomizedDifferentialAgainstStdMapClosure_3<KnaMap_2<i32, i32, MAX_KEYS, N>>,
        NeverKeepLhsOnly,
        KnaMapLeafNode_2<i32, i32, MAX_KEYS>,
        KnaMapTestRunRandomizedDifferentialAgainstStdMapClosure_3<KnaMap_2<i32, i32, MAX_KEYS, N>>,
        NeverKeepLhsOnly,
        N,
    >
where
    unshare_fn_auto: Call_3<i32, i32, MAX_KEYS>,
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        leaf: *mut *mut KnaMapLeafNode_2<i32, i32, MAX_KEYS>,
        unshared: bool,
        unshare_fn: *mut unshare_fn_auto,
    ) -> usize {
        KnaMapDestructivelyMergeWithClosure::<
            i32,
            i32,
            MAX_KEYS,
            KnaMapTestRunRandomizedDifferentialAgainstStdMapClosure_3<KnaMap_2<i32, i32, MAX_KEYS, N>>,
            NeverKeepLhsOnly,
            KnaMapLeafNode_2<i32, i32, MAX_KEYS>,
            KnaMapTestRunRandomizedDifferentialAgainstStdMapClosure_3<KnaMap_2<i32, i32, MAX_KEYS, N>>,
            NeverKeepLhsOnly,
            N,
        >::call_2::<unshare_fn_auto>(this, leaf, unshared, unshare_fn)
    }
}

#[cfg(feature = "unittests")]
impl<unshare_fn_auto: Copy> Call_9<MockNodeInfo, 4, unshare_fn_auto>
    for KnaMapDestructivelyMergeWithClosureMockNodeInfo_3
where
    unshare_fn_auto: Call_3<i32, MockNodeInfo, 4>,
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        leaf: *mut *mut KnaMapLeafNodeMockNodeInfo,
        unshared: bool,
        unshare_fn: *mut unshare_fn_auto,
    ) -> usize {
        KnaMapDestructivelyMergeWithClosureMockNodeInfo_3::call_3::<unshare_fn_auto>(this, leaf, unshared, unshare_fn)
    }
}

#[cfg(feature = "unittests")]
impl<unshare_fn_auto: Copy> Call_9<MockNodeInfo, 4, unshare_fn_auto>
    for KnaMapDestructivelyMergeWithClosureMockNodeInfo_4
where
    unshare_fn_auto: Call_3<i32, MockNodeInfo, 4>,
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        leaf: *mut *mut KnaMapLeafNodeMockNodeInfo,
        unshared: bool,
        unshare_fn: *mut unshare_fn_auto,
    ) -> usize {
        KnaMapDestructivelyMergeWithClosureMockNodeInfo_4::call_3::<unshare_fn_auto>(this, leaf, unshared, unshare_fn)
    }
}

impl<unshare_fn_auto: Copy> Call_8<NodeInfo, unshare_fn_auto> for KnaMapDestructivelyMergeWithClosureNodeInfo_2
where
    unshare_fn_auto: Call<*mut ValueNode, NodeInfo, 8>,
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        leaf: *mut *mut KnaMapLeafNode<*mut ValueNode, NodeInfo>,
        unshared: bool,
        unshare_fn: *mut unshare_fn_auto,
    ) -> usize {
        KnaMapDestructivelyMergeWithClosureNodeInfo_2::call_3::<unshare_fn_auto>(this, leaf, unshared, unshare_fn)
    }
}

impl<unshare_fn_auto: Copy> Call_8<*mut ValueNode, unshare_fn_auto>
    for KnaMapDestructivelyMergeWithClosureValueNodePtrMergeForLoopClosureValueNodePtr_2
where
    unshare_fn_auto: Call<*mut ValueNode, *mut ValueNode, 8>,
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        leaf: *mut *mut KnaMapLeafNode<*mut ValueNode, *mut ValueNode>,
        unshared: bool,
        unshare_fn: *mut unshare_fn_auto,
    ) -> usize {
        KnaMapDestructivelyMergeWithClosureValueNodePtrMergeForLoopClosureValueNodePtr_2::call_3::<unshare_fn_auto>(
            this, leaf, unshared, unshare_fn,
        )
    }
}

#[cfg(feature = "unittests")]
pub type KnaMapDestructivelyMergeWithClosureMockAvailableExpression_5 = KnaMapDestructivelyMergeWithClosure_3<
    u32,
    MockAvailableExpression,
    4,
    KnaMapTestDestructivelyMergeWithNodeInfoAndAvailableExpressionFlavorsTestTestBodyClosure_3,
    NeverKeepLhsOnly,
    KnaMapMockAvailableExpression,
>;

#[cfg(feature = "unittests")]
pub type KnaMapDestructivelyMergeWithClosureMockAvailableExpression_6 = KnaMapDestructivelyMergeWithClosure_3<
    u32,
    MockAvailableExpression,
    4,
    KnaMapTestDestructivelyMergeWithNodeInfoAndAvailableExpressionFlavorsTestTestBodyClosure_4,
    NeverKeepLhsOnly,
    KnaMapMockAvailableExpression,
>;

pub type KnaMapDestructivelyMergeWithClosureValueNodePtrKnaMapMergeForLoopClosureNeverKeepLhsOnly_3 =
    KnaMapDestructivelyMergeWithClosure_3<
        PropertyKey,
        KnaMapValueNodePtrValueNodePtr,
        8,
        *mut KnownNodeAspectsMergeForLoopClosure_5,
        NeverKeepLhsOnly,
    >;

pub type KnaMapDestructivelyMergeWithClosureValueNodePtrKnaMapMergeForLoopClosureMergeForLoopClosure_4 =
    KnaMapDestructivelyMergeWithClosure_3<
        PropertyKey,
        KnaMapValueNodePtrValueNodePtr,
        8,
        *mut KnownNodeAspectsMergeForLoopClosure,
        *mut KnownNodeAspectsMergeForLoopClosure_4,
    >;

pub type KnaMapDestructivelyMergeWithClosureValueNodePtrKnaMapMergeClosure_3 = KnaMapDestructivelyMergeWithClosure_3<
    PropertyKey,
    KnaMapValueNodePtrValueNodePtr,
    8,
    *mut KnownNodeAspectsMergeClosure_3,
    NeverKeepLhsOnly,
>;

#[cfg(feature = "unittests")]
pub type KnaMapDestructivelyMergeWithClosureI32KnaMap_3 = KnaMapDestructivelyMergeWithClosure_3<
    i32,
    KnaMapI32_4,
    4,
    KnaMapTestFindConstVsMutableAndSharedInnerMapDestructiveMergeTestTestBodyClosure,
    NeverKeepLhsOnly,
    KnaMapI32KnaMap,
>;

pub type KnaMapDestructivelyMergeWithClosureAvailableExpression_3 = KnaMapDestructivelyMergeWithClosure_3<
    u32,
    AvailableExpression,
    8,
    KnownNodeAspectsMergeClosure_2,
    NeverKeepLhsOnly,
>;

pub type KnaMapDestructivelyMergeWithClosureValueNodePtrDefaultMergeFuncValueNodePtrPair_3 =
    KnaMapDestructivelyMergeWithClosure_3<
        pair<*mut ValueNode, *mut ValueNode>,
        *mut ValueNode,
        8,
        DefaultMergeFunc,
        NeverKeepLhsOnly,
    >;

pub type KnaMapDestructivelyMergeWithClosureValueNodePtrMergeForLoopClosureValueNodePtrTuple_5 =
    KnaMapDestructivelyMergeWithClosure_3<
        tuple_2<*mut ValueNode, i32>,
        *mut ValueNode,
        8,
        KnownNodeAspectsMergeForLoopClosure_7,
        NeverKeepLhsOnly,
    >;

pub type KnaMapDestructivelyMergeWithClosureValueNodePtrMergeForLoopClosureValueNodePtrTuple_6 =
    KnaMapDestructivelyMergeWithClosure_3<
        tuple_2<*mut ValueNode, i32>,
        *mut ValueNode,
        8,
        KnownNodeAspectsMergeForLoopClosure_8,
        NeverKeepLhsOnly,
    >;

pub type KnaMapDestructivelyMergeWithClosureValueNodePtrDefaultMergeFuncValueNodePtrTuple_3 =
    KnaMapDestructivelyMergeWithClosure_3<
        tuple_2<*mut ValueNode, i32>,
        *mut ValueNode,
        8,
        DefaultMergeFunc,
        NeverKeepLhsOnly,
    >;

pub type KnaMapDestructivelyMergeWithClosureValueNodePtrMergeForLoopClosureValueNodePtr_3 =
    KnaMapDestructivelyMergeWithClosure_3<
        *mut ValueNode,
        *mut ValueNode,
        8,
        KnownNodeAspectsMergeForLoopClosure_6,
        NeverKeepLhsOnly,
        KnaMapValueNodePtrValueNodePtr,
    >;

pub type KnaMapDestructivelyMergeWithClosureValueNodePtrDefaultMergeFuncValueNodePtr_3 =
    KnaMapDestructivelyMergeWithClosure_3<
        *mut ValueNode,
        *mut ValueNode,
        8,
        DefaultMergeFunc,
        NeverKeepLhsOnly,
        KnaMapValueNodePtrValueNodePtr,
    >;

pub type KnaMapDestructivelyMergeWithClosureValueNodePtrMergeForLoopClosureRef_4 =
    KnaMapDestructivelyMergeWithClosure_3<
        *mut ValueNode,
        *mut ValueNode,
        8,
        *mut KnownNodeAspectsMergeForLoopClosure_3,
        *mut KnownNodeAspectsMergeForLoopClosure_2,
        KnaMapValueNodePtrValueNodePtr,
    >;

#[cfg(feature = "unittests")]
pub type KnaMapDestructivelyMergeWithClosureMockNodeInfo_5 = KnaMapDestructivelyMergeWithClosure_3<
    i32,
    MockNodeInfo,
    4,
    KnaMapTestDestructivelyMergeWithNodeInfoAndAvailableExpressionFlavorsTestTestBodyClosure_2,
    NeverKeepLhsOnly,
    KnaMapMockNodeInfo,
>;

#[cfg(feature = "unittests")]
pub type KnaMapDestructivelyMergeWithClosureMockNodeInfo_6 = KnaMapDestructivelyMergeWithClosure_3<
    i32,
    MockNodeInfo,
    4,
    KnaMapTestDestructivelyMergeWithNodeInfoAndAvailableExpressionFlavorsTestTestBodyClosure,
    NeverKeepLhsOnly,
    KnaMapMockNodeInfo,
>;

pub type KnaMapDestructivelyMergeWithClosureI32DefaultMergeFunc_3 =
    KnaMapDestructivelyMergeWithClosure_3<i32, i32, 4, DefaultMergeFunc, NeverKeepLhsOnly, KnaMapI32_4>;

#[cfg(feature = "unittests")]
pub type KnaMapDestructivelyMergeWithClosureI32RunRandomizedDifferentialAgainstStdMapClosureRunRandomizedDifferentialAgainstStdMapClosure_7 =
    KnaMapDestructivelyMergeWithClosure_3<
        i32,
        i32,
        4,
        KnaMapTestRunRandomizedDifferentialAgainstStdMapClosure<KnaMapI32_4>,
        KnaMapTestRunRandomizedDifferentialAgainstStdMapClosure_2<KnaMapI32_4>,
        KnaMapI32_4,
    >;

#[cfg(feature = "unittests")]
pub type KnaMapDestructivelyMergeWithClosureI32RunRandomizedDifferentialAgainstStdMapClosureNeverKeepLhsOnly_6 =
    KnaMapDestructivelyMergeWithClosure_3<
        i32,
        i32,
        4,
        KnaMapTestRunRandomizedDifferentialAgainstStdMapClosure_3<KnaMapI32_4>,
        NeverKeepLhsOnly,
        KnaMapI32_4,
    >;

#[cfg(feature = "unittests")]
pub type KnaMapDestructivelyMergeWithClosureI32RunRandomizedDifferentialAgainstStdMapClosureNeverKeepLhsOnly_5 =
    KnaMapDestructivelyMergeWithClosure_3<
        i32,
        i32,
        8,
        KnaMapTestRunRandomizedDifferentialAgainstStdMapClosure_3<KnaMapI32_8>,
        NeverKeepLhsOnly,
        KnaMapI32_8,
    >;

#[cfg(feature = "unittests")]
pub type KnaMapDestructivelyMergeWithClosureI32RunRandomizedDifferentialAgainstStdMapClosureRunRandomizedDifferentialAgainstStdMapClosure_8 =
    KnaMapDestructivelyMergeWithClosure_3<
        i32,
        i32,
        8,
        KnaMapTestRunRandomizedDifferentialAgainstStdMapClosure<KnaMapI32_8>,
        KnaMapTestRunRandomizedDifferentialAgainstStdMapClosure_2<KnaMapI32_8>,
        KnaMapI32_8,
    >;

pub type KnaMapDestructivelyMergeWithClosureNodeInfo_3 =
    KnaMapDestructivelyMergeWithClosure_3<*mut ValueNode, NodeInfo, 8, KnownNodeAspectsMergeClosure, NeverKeepLhsOnly>;

pub trait Call_3<Key, Value, const MAX_KEYS: usize>: Sized {
    unsafe fn call(this: *const Self, l: *mut *mut KnaMapLeafNode_2<Key, Value, MAX_KEYS>);
}

pub trait Call<Key, Value, const MAX_KEYS: usize>: Sized {
    unsafe fn call(this: *const Self, l: *mut *mut KnaMapLeafNode<Key, Value, MAX_KEYS>);
}

impl<Key: Copy, Value: Copy, const MAX_KEYS: usize, MergeFunc: Copy, KeepLhsOnlyFunc: Copy, const N: usize>
    Call_3<Key, Value, MAX_KEYS>
    for KnaMapDestructivelyMergeWithClosure_3<
        Key,
        Value,
        MAX_KEYS,
        MergeFunc,
        KeepLhsOnlyFunc,
        KnaMap_2<Key, Value, MAX_KEYS, N>,
    >
{
    #[inline(always)]
    unsafe fn call(this: *const Self, l: *mut *mut KnaMapLeafNode_2<Key, Value, MAX_KEYS>) {
        KnaMapDestructivelyMergeWithClosure_3::<
            Key,
            Value,
            MAX_KEYS,
            MergeFunc,
            KeepLhsOnlyFunc,
            KnaMap_2<Key, Value, MAX_KEYS, N>,
        >::call_2(this, l)
    }
}

impl<Key: Copy, Value: Copy, const MAX_KEYS: usize, MergeFunc: Copy, KeepLhsOnlyFunc: Copy, const N: usize>
    Call<Key, Value, MAX_KEYS>
    for KnaMapDestructivelyMergeWithClosure_3<
        Key,
        Value,
        MAX_KEYS,
        MergeFunc,
        KeepLhsOnlyFunc,
        KnaMap<Key, Value, MAX_KEYS, N>,
    >
where
    KnaMap<Key, Value, MAX_KEYS, N>: UnshareLeaf<Key, Value, MAX_KEYS>,
{
    #[inline(always)]
    unsafe fn call(this: *const Self, l: *mut *mut KnaMapLeafNode<Key, Value, MAX_KEYS>) {
        KnaMapDestructivelyMergeWithClosure_3::<
            Key,
            Value,
            MAX_KEYS,
            MergeFunc,
            KeepLhsOnlyFunc,
            KnaMap<Key, Value, MAX_KEYS, N>,
        >::call(this, l)
    }
}

pub type KnaMapDestructivelyMergeWithClosureValueNodePtrDefaultMergeFuncValueNodePtrPair_4 =
    KnaMapDestructivelyMergeWithClosure_5<
        pair<*mut ValueNode, *mut ValueNode>,
        *mut ValueNode,
        8,
        DefaultMergeFunc,
        NeverKeepLhsOnly,
    >;

pub type KnaMapDestructivelyMergeWithClosureNodeInfo_4 =
    KnaMapDestructivelyMergeWithClosure_5<*mut ValueNode, NodeInfo, 8, KnownNodeAspectsMergeClosure, NeverKeepLhsOnly>;

#[cfg(feature = "unittests")]
pub type KnaMapDestructivelyMergeWithClosureI32RunRandomizedDifferentialAgainstStdMapClosureRunRandomizedDifferentialAgainstStdMapClosure_9 =
    KnaMapDestructivelyMergeWithClosure_5<
        i32,
        i32,
        8,
        KnaMapTestRunRandomizedDifferentialAgainstStdMapClosure<KnaMapI32_8>,
        KnaMapTestRunRandomizedDifferentialAgainstStdMapClosure_2<KnaMapI32_8>,
        KnaMapLeafNode_2<i32, i32>,
        KnaMapI32_8,
    >;

#[cfg(feature = "unittests")]
pub type KnaMapDestructivelyMergeWithClosureI32RunRandomizedDifferentialAgainstStdMapClosureNeverKeepLhsOnly_7 =
    KnaMapDestructivelyMergeWithClosure_5<
        i32,
        i32,
        8,
        KnaMapTestRunRandomizedDifferentialAgainstStdMapClosure_3<KnaMapI32_8>,
        NeverKeepLhsOnly,
        KnaMapLeafNode_2<i32, i32>,
        KnaMapI32_8,
    >;

#[cfg(feature = "unittests")]
pub type KnaMapDestructivelyMergeWithClosureMockAvailableExpression_7 = KnaMapDestructivelyMergeWithClosure_5<
    u32,
    MockAvailableExpression,
    4,
    KnaMapTestDestructivelyMergeWithNodeInfoAndAvailableExpressionFlavorsTestTestBodyClosure_4,
    NeverKeepLhsOnly,
    KnaMapLeafNodeMockAvailableExpression,
    KnaMapMockAvailableExpression,
>;

#[cfg(feature = "unittests")]
pub type KnaMapDestructivelyMergeWithClosureMockAvailableExpression_8 = KnaMapDestructivelyMergeWithClosure_5<
    u32,
    MockAvailableExpression,
    4,
    KnaMapTestDestructivelyMergeWithNodeInfoAndAvailableExpressionFlavorsTestTestBodyClosure_3,
    NeverKeepLhsOnly,
    KnaMapLeafNodeMockAvailableExpression,
    KnaMapMockAvailableExpression,
>;

pub type KnaMapDestructivelyMergeWithClosureAvailableExpression_4 = KnaMapDestructivelyMergeWithClosure_5<
    u32,
    AvailableExpression,
    8,
    KnownNodeAspectsMergeClosure_2,
    NeverKeepLhsOnly,
>;

#[cfg(feature = "unittests")]
pub type KnaMapDestructivelyMergeWithClosureI32KnaMap_4 = KnaMapDestructivelyMergeWithClosure_5<
    i32,
    KnaMapI32_4,
    4,
    KnaMapTestFindConstVsMutableAndSharedInnerMapDestructiveMergeTestTestBodyClosure,
    NeverKeepLhsOnly,
    KnaMapLeafNodeI32KnaMap,
    KnaMapI32KnaMap,
>;

#[cfg(feature = "unittests")]
pub type KnaMapDestructivelyMergeWithClosureMockNodeInfo_7 = KnaMapDestructivelyMergeWithClosure_5<
    i32,
    MockNodeInfo,
    4,
    KnaMapTestDestructivelyMergeWithNodeInfoAndAvailableExpressionFlavorsTestTestBodyClosure,
    NeverKeepLhsOnly,
    KnaMapLeafNodeMockNodeInfo,
    KnaMapMockNodeInfo,
>;

#[cfg(feature = "unittests")]
pub type KnaMapDestructivelyMergeWithClosureMockNodeInfo_8 = KnaMapDestructivelyMergeWithClosure_5<
    i32,
    MockNodeInfo,
    4,
    KnaMapTestDestructivelyMergeWithNodeInfoAndAvailableExpressionFlavorsTestTestBodyClosure_2,
    NeverKeepLhsOnly,
    KnaMapLeafNodeMockNodeInfo,
    KnaMapMockNodeInfo,
>;

pub type KnaMapDestructivelyMergeWithClosureValueNodePtrMergeForLoopClosureRef_5 =
    KnaMapDestructivelyMergeWithClosure_5<
        *mut ValueNode,
        *mut ValueNode,
        8,
        *mut KnownNodeAspectsMergeForLoopClosure_3,
        *mut KnownNodeAspectsMergeForLoopClosure_2,
        KnaMapLeafNode<*mut ValueNode, *mut ValueNode>,
        KnaMapValueNodePtrValueNodePtr,
    >;

pub type KnaMapDestructivelyMergeWithClosureValueNodePtrDefaultMergeFuncValueNodePtr_4 =
    KnaMapDestructivelyMergeWithClosure_5<
        *mut ValueNode,
        *mut ValueNode,
        8,
        DefaultMergeFunc,
        NeverKeepLhsOnly,
        KnaMapLeafNode<*mut ValueNode, *mut ValueNode>,
        KnaMapValueNodePtrValueNodePtr,
    >;

pub type KnaMapDestructivelyMergeWithClosureValueNodePtrMergeForLoopClosureValueNodePtr_4 =
    KnaMapDestructivelyMergeWithClosure_5<
        *mut ValueNode,
        *mut ValueNode,
        8,
        KnownNodeAspectsMergeForLoopClosure_6,
        NeverKeepLhsOnly,
        KnaMapLeafNode<*mut ValueNode, *mut ValueNode>,
        KnaMapValueNodePtrValueNodePtr,
    >;

#[cfg(feature = "unittests")]
pub type KnaMapDestructivelyMergeWithClosureI32RunRandomizedDifferentialAgainstStdMapClosureRunRandomizedDifferentialAgainstStdMapClosure_10 =
    KnaMapDestructivelyMergeWithClosure_5<
        i32,
        i32,
        4,
        KnaMapTestRunRandomizedDifferentialAgainstStdMapClosure<KnaMapI32_4>,
        KnaMapTestRunRandomizedDifferentialAgainstStdMapClosure_2<KnaMapI32_4>,
        KnaMapLeafNodeI32,
        KnaMapI32_4,
    >;

pub type KnaMapDestructivelyMergeWithClosureI32DefaultMergeFunc_4 = KnaMapDestructivelyMergeWithClosure_5<
    i32,
    i32,
    4,
    DefaultMergeFunc,
    NeverKeepLhsOnly,
    KnaMapLeafNodeI32,
    KnaMapI32_4,
>;

#[cfg(feature = "unittests")]
pub type KnaMapDestructivelyMergeWithClosureI32RunRandomizedDifferentialAgainstStdMapClosureNeverKeepLhsOnly_8 =
    KnaMapDestructivelyMergeWithClosure_5<
        i32,
        i32,
        4,
        KnaMapTestRunRandomizedDifferentialAgainstStdMapClosure_3<KnaMapI32_4>,
        NeverKeepLhsOnly,
        KnaMapLeafNodeI32,
        KnaMapI32_4,
    >;

pub type KnaMapDestructivelyMergeWithClosureValueNodePtrDefaultMergeFuncValueNodePtrTuple_4 =
    KnaMapDestructivelyMergeWithClosure_5<
        tuple_2<*mut ValueNode, i32>,
        *mut ValueNode,
        8,
        DefaultMergeFunc,
        NeverKeepLhsOnly,
    >;

pub type KnaMapDestructivelyMergeWithClosureValueNodePtrMergeForLoopClosureValueNodePtrTuple_7 =
    KnaMapDestructivelyMergeWithClosure_5<
        tuple_2<*mut ValueNode, i32>,
        *mut ValueNode,
        8,
        KnownNodeAspectsMergeForLoopClosure_7,
        NeverKeepLhsOnly,
    >;

pub type KnaMapDestructivelyMergeWithClosureValueNodePtrMergeForLoopClosureValueNodePtrTuple_8 =
    KnaMapDestructivelyMergeWithClosure_5<
        tuple_2<*mut ValueNode, i32>,
        *mut ValueNode,
        8,
        KnownNodeAspectsMergeForLoopClosure_8,
        NeverKeepLhsOnly,
    >;

pub type KnaMapDestructivelyMergeWithClosureValueNodePtrKnaMapMergeForLoopClosureNeverKeepLhsOnly_4 =
    KnaMapDestructivelyMergeWithClosure_5<
        PropertyKey,
        KnaMapValueNodePtrValueNodePtr,
        8,
        *mut KnownNodeAspectsMergeForLoopClosure_5,
        NeverKeepLhsOnly,
    >;

pub type KnaMapDestructivelyMergeWithClosureValueNodePtrKnaMapMergeClosure_4 = KnaMapDestructivelyMergeWithClosure_5<
    PropertyKey,
    KnaMapValueNodePtrValueNodePtr,
    8,
    *mut KnownNodeAspectsMergeClosure_3,
    NeverKeepLhsOnly,
>;

pub type KnaMapDestructivelyMergeWithClosureValueNodePtrKnaMapMergeForLoopClosureMergeForLoopClosure_5 =
    KnaMapDestructivelyMergeWithClosure_5<
        PropertyKey,
        KnaMapValueNodePtrValueNodePtr,
        8,
        *mut KnownNodeAspectsMergeForLoopClosure,
        *mut KnownNodeAspectsMergeForLoopClosure_4,
    >;

pub type KnaMapDestructivelyMergeWithClosureValueNodePtrDefaultMergeFuncValueNodePtrTuple_5 =
    KnaMapDestructivelyMergeWithClosure_4<
        tuple_2<*mut ValueNode, i32>,
        *mut ValueNode,
        8,
        DefaultMergeFunc,
        NeverKeepLhsOnly,
    >;

#[cfg(feature = "unittests")]
pub type KnaMapDestructivelyMergeWithClosureI32RunRandomizedDifferentialAgainstStdMapClosureRunRandomizedDifferentialAgainstStdMapClosure_12 =
    KnaMapDestructivelyMergeWithClosure_4<
        i32,
        i32,
        8,
        KnaMapTestRunRandomizedDifferentialAgainstStdMapClosure<KnaMapI32_8>,
        KnaMapTestRunRandomizedDifferentialAgainstStdMapClosure_2<KnaMapI32_8>,
        KnaMapLeafNode_2<i32, i32>,
        KnaMapI32_8,
    >;

pub type KnaMapDestructivelyMergeWithClosureValueNodePtrDefaultMergeFuncValueNodePtrPair_5 =
    KnaMapDestructivelyMergeWithClosure_4<
        pair<*mut ValueNode, *mut ValueNode>,
        *mut ValueNode,
        8,
        DefaultMergeFunc,
        NeverKeepLhsOnly,
    >;

#[cfg(feature = "unittests")]
pub type KnaMapDestructivelyMergeWithClosureMockAvailableExpression_9 = KnaMapDestructivelyMergeWithClosure_4<
    u32,
    MockAvailableExpression,
    4,
    KnaMapTestDestructivelyMergeWithNodeInfoAndAvailableExpressionFlavorsTestTestBodyClosure_4,
    NeverKeepLhsOnly,
    KnaMapLeafNodeMockAvailableExpression,
    KnaMapMockAvailableExpression,
>;

pub type KnaMapDestructivelyMergeWithClosureValueNodePtrMergeForLoopClosureRef_6 =
    KnaMapDestructivelyMergeWithClosure_4<
        *mut ValueNode,
        *mut ValueNode,
        8,
        *mut KnownNodeAspectsMergeForLoopClosure_3,
        *mut KnownNodeAspectsMergeForLoopClosure_2,
        KnaMapLeafNode<*mut ValueNode, *mut ValueNode>,
        KnaMapValueNodePtrValueNodePtr,
    >;

#[cfg(feature = "unittests")]
pub type KnaMapDestructivelyMergeWithClosureMockNodeInfo_10 = KnaMapDestructivelyMergeWithClosure_4<
    i32,
    MockNodeInfo,
    4,
    KnaMapTestDestructivelyMergeWithNodeInfoAndAvailableExpressionFlavorsTestTestBodyClosure,
    NeverKeepLhsOnly,
    KnaMapLeafNodeMockNodeInfo,
    KnaMapMockNodeInfo,
>;

pub type KnaMapDestructivelyMergeWithClosureValueNodePtrMergeForLoopClosureValueNodePtrTuple_10 =
    KnaMapDestructivelyMergeWithClosure_4<
        tuple_2<*mut ValueNode, i32>,
        *mut ValueNode,
        8,
        KnownNodeAspectsMergeForLoopClosure_7,
        NeverKeepLhsOnly,
    >;

pub type KnaMapDestructivelyMergeWithClosureValueNodePtrDefaultMergeFuncValueNodePtr_5 =
    KnaMapDestructivelyMergeWithClosure_4<
        *mut ValueNode,
        *mut ValueNode,
        8,
        DefaultMergeFunc,
        NeverKeepLhsOnly,
        KnaMapLeafNode<*mut ValueNode, *mut ValueNode>,
        KnaMapValueNodePtrValueNodePtr,
    >;

pub type KnaMapDestructivelyMergeWithClosureValueNodePtrKnaMapMergeForLoopClosureNeverKeepLhsOnly_5 =
    KnaMapDestructivelyMergeWithClosure_4<
        PropertyKey,
        KnaMapValueNodePtrValueNodePtr,
        8,
        *mut KnownNodeAspectsMergeForLoopClosure_5,
        NeverKeepLhsOnly,
    >;

pub type KnaMapDestructivelyMergeWithClosureValueNodePtrMergeForLoopClosureValueNodePtrTuple_9 =
    KnaMapDestructivelyMergeWithClosure_4<
        tuple_2<*mut ValueNode, i32>,
        *mut ValueNode,
        8,
        KnownNodeAspectsMergeForLoopClosure_8,
        NeverKeepLhsOnly,
    >;

pub type KnaMapDestructivelyMergeWithClosureValueNodePtrKnaMapMergeClosure_5 = KnaMapDestructivelyMergeWithClosure_4<
    PropertyKey,
    KnaMapValueNodePtrValueNodePtr,
    8,
    *mut KnownNodeAspectsMergeClosure_3,
    NeverKeepLhsOnly,
>;

pub type KnaMapDestructivelyMergeWithClosureValueNodePtrMergeForLoopClosureValueNodePtr_5 =
    KnaMapDestructivelyMergeWithClosure_4<
        *mut ValueNode,
        *mut ValueNode,
        8,
        KnownNodeAspectsMergeForLoopClosure_6,
        NeverKeepLhsOnly,
        KnaMapLeafNode<*mut ValueNode, *mut ValueNode>,
        KnaMapValueNodePtrValueNodePtr,
    >;

pub type KnaMapDestructivelyMergeWithClosureNodeInfo_5 =
    KnaMapDestructivelyMergeWithClosure_4<*mut ValueNode, NodeInfo, 8, KnownNodeAspectsMergeClosure, NeverKeepLhsOnly>;

#[cfg(feature = "unittests")]
pub type KnaMapDestructivelyMergeWithClosureI32RunRandomizedDifferentialAgainstStdMapClosureRunRandomizedDifferentialAgainstStdMapClosure_11 =
    KnaMapDestructivelyMergeWithClosure_4<
        i32,
        i32,
        4,
        KnaMapTestRunRandomizedDifferentialAgainstStdMapClosure<KnaMapI32_4>,
        KnaMapTestRunRandomizedDifferentialAgainstStdMapClosure_2<KnaMapI32_4>,
        KnaMapLeafNodeI32,
        KnaMapI32_4,
    >;

pub type KnaMapDestructivelyMergeWithClosureAvailableExpression_5 = KnaMapDestructivelyMergeWithClosure_4<
    u32,
    AvailableExpression,
    8,
    KnownNodeAspectsMergeClosure_2,
    NeverKeepLhsOnly,
>;

pub type KnaMapDestructivelyMergeWithClosureValueNodePtrKnaMapMergeForLoopClosureMergeForLoopClosure_6 =
    KnaMapDestructivelyMergeWithClosure_4<
        PropertyKey,
        KnaMapValueNodePtrValueNodePtr,
        8,
        *mut KnownNodeAspectsMergeForLoopClosure,
        *mut KnownNodeAspectsMergeForLoopClosure_4,
    >;

#[cfg(feature = "unittests")]
pub type KnaMapDestructivelyMergeWithClosureI32RunRandomizedDifferentialAgainstStdMapClosureNeverKeepLhsOnly_9 =
    KnaMapDestructivelyMergeWithClosure_4<
        i32,
        i32,
        8,
        KnaMapTestRunRandomizedDifferentialAgainstStdMapClosure_3<KnaMapI32_8>,
        NeverKeepLhsOnly,
        KnaMapLeafNode_2<i32, i32>,
        KnaMapI32_8,
    >;

pub type KnaMapDestructivelyMergeWithClosureI32DefaultMergeFunc_5 = KnaMapDestructivelyMergeWithClosure_4<
    i32,
    i32,
    4,
    DefaultMergeFunc,
    NeverKeepLhsOnly,
    KnaMapLeafNodeI32,
    KnaMapI32_4,
>;

#[cfg(feature = "unittests")]
pub type KnaMapDestructivelyMergeWithClosureI32KnaMap_5 = KnaMapDestructivelyMergeWithClosure_4<
    i32,
    KnaMapI32_4,
    4,
    KnaMapTestFindConstVsMutableAndSharedInnerMapDestructiveMergeTestTestBodyClosure,
    NeverKeepLhsOnly,
    KnaMapLeafNodeI32KnaMap,
    KnaMapI32KnaMap,
>;

#[cfg(feature = "unittests")]
pub type KnaMapDestructivelyMergeWithClosureMockAvailableExpression_10 = KnaMapDestructivelyMergeWithClosure_4<
    u32,
    MockAvailableExpression,
    4,
    KnaMapTestDestructivelyMergeWithNodeInfoAndAvailableExpressionFlavorsTestTestBodyClosure_3,
    NeverKeepLhsOnly,
    KnaMapLeafNodeMockAvailableExpression,
    KnaMapMockAvailableExpression,
>;

#[cfg(feature = "unittests")]
pub type KnaMapDestructivelyMergeWithClosureI32RunRandomizedDifferentialAgainstStdMapClosureNeverKeepLhsOnly_10 =
    KnaMapDestructivelyMergeWithClosure_4<
        i32,
        i32,
        4,
        KnaMapTestRunRandomizedDifferentialAgainstStdMapClosure_3<KnaMapI32_4>,
        NeverKeepLhsOnly,
        KnaMapLeafNodeI32,
        KnaMapI32_4,
    >;

#[cfg(feature = "unittests")]
pub type KnaMapDestructivelyMergeWithClosureMockNodeInfo_9 = KnaMapDestructivelyMergeWithClosure_4<
    i32,
    MockNodeInfo,
    4,
    KnaMapTestDestructivelyMergeWithNodeInfoAndAvailableExpressionFlavorsTestTestBodyClosure_2,
    NeverKeepLhsOnly,
    KnaMapLeafNodeMockNodeInfo,
    KnaMapMockNodeInfo,
>;

impl<Key: Copy, Value: Copy, const MAX_KEYS: usize, MergeFunc: Copy, KeepLhsOnlyFunc: Copy, const N: usize>
    Call_3<Key, Value, MAX_KEYS>
    for KnaMapDestructivelyMergeWithClosure_4<
        Key,
        Value,
        MAX_KEYS,
        MergeFunc,
        KeepLhsOnlyFunc,
        KnaMapLeafNode_2<Key, Value, MAX_KEYS>,
        KnaMap_2<Key, Value, MAX_KEYS, N>,
    >
{
    #[inline(always)]
    unsafe fn call(this: *const Self, l: *mut *mut KnaMapLeafNode_2<Key, Value, MAX_KEYS>) {
        KnaMapDestructivelyMergeWithClosure_4::<
            Key,
            Value,
            MAX_KEYS,
            MergeFunc,
            KeepLhsOnlyFunc,
            KnaMapLeafNode_2<Key, Value, MAX_KEYS>,
            KnaMap_2<Key, Value, MAX_KEYS, N>,
        >::call_2(this, l)
    }
}

impl<Key: Copy, Value: Copy, const MAX_KEYS: usize, MergeFunc: Copy, KeepLhsOnlyFunc: Copy, const N: usize>
    Call<Key, Value, MAX_KEYS>
    for KnaMapDestructivelyMergeWithClosure_4<
        Key,
        Value,
        MAX_KEYS,
        MergeFunc,
        KeepLhsOnlyFunc,
        KnaMapLeafNode<Key, Value, MAX_KEYS>,
        KnaMap<Key, Value, MAX_KEYS, N>,
    >
where
    KnaMap<Key, Value, MAX_KEYS, N>: Release<Key, Value, MAX_KEYS> + UnshareLeaf<Key, Value, MAX_KEYS>,
{
    #[inline(always)]
    unsafe fn call(this: *const Self, l: *mut *mut KnaMapLeafNode<Key, Value, MAX_KEYS>) {
        KnaMapDestructivelyMergeWithClosure_4::<
            Key,
            Value,
            MAX_KEYS,
            MergeFunc,
            KeepLhsOnlyFunc,
            KnaMapLeafNode<Key, Value, MAX_KEYS>,
            KnaMap<Key, Value, MAX_KEYS, N>,
        >::call(this, l)
    }
}

pub trait Includes<T, IsEmptyFunction>: Sized {
    unsafe fn includes(
        this: *const Self,
        bs: *const Self,
        compare: Option<unsafe fn(T, T) -> bool>,
        is_empty: IsEmptyFunction,
    ) -> bool;
}

impl Includes<*mut ValueNode, MaybeNullAspectIncludesClosure> for KnaMapValueNodePtrValueNodePtrTuple {
    #[inline(always)]
    unsafe fn includes(
        this: *const Self,
        bs: *const Self,
        compare: Option<unsafe fn(*mut ValueNode, *mut ValueNode) -> bool>,
        is_empty: MaybeNullAspectIncludesClosure,
    ) -> bool {
        KnaMapValueNodePtrValueNodePtrTuple::includes(this, bs, compare, is_empty)
    }
}

impl Includes<*const NodeInfo, Option<unsafe fn(*const NodeInfo) -> bool>> for KnaMapNodeInfo {
    #[inline(always)]
    unsafe fn includes(
        this: *const Self,
        bs: *const Self,
        compare: Option<unsafe fn(*const NodeInfo, *const NodeInfo) -> bool>,
        is_empty: Option<unsafe fn(*const NodeInfo) -> bool>,
    ) -> bool {
        KnaMapNodeInfo::includes(this, bs, compare, is_empty)
    }
}

pub type KnaMapTreeNodeBaseI32 = KnaMapTreeNodeBase<i32, i32, 4>;

#[cfg(feature = "unittests")]
pub type KnaMapTreeNodeBaseMockNodeInfo = KnaMapTreeNodeBase<i32, MockNodeInfo, 4>;

pub type KnaMapTreeNodeBaseI32KnaMap = KnaMapTreeNodeBase<i32, KnaMapI32_4, 4>;

pub type KnaMapTreeNodeBaseValueNodeValueNodePtrPair =
    KnaMapTreeNodeBase<pair<*mut ValueNode, *mut ValueNode>, *mut ValueNode>;

pub type KnaMapTreeNodeBaseValueNodeValueNodePtrTuple =
    KnaMapTreeNodeBase<tuple_2<*mut ValueNode, i32>, *mut ValueNode>;

#[cfg(feature = "unittests")]
pub type KnaMapTreeNodeBaseMockAvailableExpression = KnaMapTreeNodeBase<u32, MockAvailableExpression, 4>;

pub type KnaMapLeafNodeI32 = KnaMapLeafNode_2<i32, i32, 4>;

#[cfg(feature = "unittests")]
pub type KnaMapLeafNodeMockNodeInfo = KnaMapLeafNode_2<i32, MockNodeInfo, 4>;

pub type KnaMapLeafNodeI32KnaMap = KnaMapLeafNode<i32, KnaMapI32_4, 4>;

pub type KnaMapLeafNodeValueNodeValueNodePtrPair = KnaMapLeafNode<pair<*mut ValueNode, *mut ValueNode>, *mut ValueNode>;

pub type KnaMapLeafNodeValueNodeValueNodePtrTuple = KnaMapLeafNode<tuple_2<*mut ValueNode, i32>, *mut ValueNode>;

#[cfg(feature = "unittests")]
pub type KnaMapLeafNodeMockAvailableExpression = KnaMapLeafNode_2<u32, MockAvailableExpression, 4>;

pub trait Entries<Key, Value>: Sized {
    unsafe fn entries(this: *const Self) -> *const pair<Key, Value>;
}

impl<Key: Copy, Value: Copy, const MAX_KEYS: usize> Entries<Key, Value> for KnaMapLeafNode_2<Key, Value, MAX_KEYS> {
    #[inline(always)]
    unsafe fn entries(this: *const Self) -> *const pair<Key, Value> {
        KnaMapLeafNode_2::<Key, Value, MAX_KEYS>::entries_const(this)
    }
}

impl<Key: Copy, Value: Copy, const MAX_KEYS: usize> Entries<Key, Value> for KnaMapLeafNode<Key, Value, MAX_KEYS> {
    #[inline(always)]
    unsafe fn entries(this: *const Self) -> *const pair<Key, Value> {
        KnaMapLeafNode::<Key, Value, MAX_KEYS>::entries_const(this)
    }
}

pub type KnaMapInternalNodeI32_4 = KnaMapInternalNode<i32, i32, 4, 5>;

pub type KnaMapInternalNodeI32_8 = KnaMapInternalNode<i32, i32, 8, 9>;

#[cfg(feature = "unittests")]
pub type KnaMapInternalNodeMockNodeInfo = KnaMapInternalNode<i32, MockNodeInfo, 4, 5>;

pub type KnaMapInternalNodeI32KnaMap = KnaMapInternalNode<i32, KnaMapI32_4, 4, 5>;

pub type KnaMapInternalNodeValueNodePtrValueNodePtrPair =
    KnaMapInternalNode<pair<*mut ValueNode, *mut ValueNode>, *mut ValueNode, 8, 9>;

pub type KnaMapInternalNodeValueNodePtrValueNodePtrTuple =
    KnaMapInternalNode<tuple_2<*mut ValueNode, i32>, *mut ValueNode, 8, 9>;

#[cfg(feature = "unittests")]
pub type KnaMapInternalNodeMockAvailableExpression = KnaMapInternalNode<u32, MockAvailableExpression, 4, 5>;

pub type KnaMapInternalNodeAvailableExpression = KnaMapInternalNode<u32, AvailableExpression, 8, 9>;

pub type KnaMapInternalNodeValueNodePtrKnaMap = KnaMapInternalNode<PropertyKey, KnaMapValueNodePtrValueNodePtr, 8, 9>;

pub type KnaMapInternalNodeNodeInfo = KnaMapInternalNode<*mut ValueNode, NodeInfo, 8, 9>;

pub type KnaMapInternalNodeValueNodePtrValueNodePtr = KnaMapInternalNode<*mut ValueNode, *mut ValueNode, 8, 9>;

pub type KnaMapPathEntryI32_4 = KnaMapPathEntry<i32, i32, 4, 5>;

pub type KnaMapPathEntryI32_8 = KnaMapPathEntry<i32, i32, 8, 9>;

#[cfg(feature = "unittests")]
pub type KnaMapPathEntryMockNodeInfo = KnaMapPathEntry<i32, MockNodeInfo, 4, 5>;

pub type KnaMapPathEntryI32KnaMap = KnaMapPathEntry<i32, KnaMapI32_4, 4, 5>;

pub type KnaMapPathEntryValueNodePtrValueNodePtrPair =
    KnaMapPathEntry<pair<*mut ValueNode, *mut ValueNode>, *mut ValueNode, 8, 9>;

pub type KnaMapPathEntryValueNodePtrValueNodePtrTuple =
    KnaMapPathEntry<tuple_2<*mut ValueNode, i32>, *mut ValueNode, 8, 9>;

#[cfg(feature = "unittests")]
pub type KnaMapPathEntryMockAvailableExpression = KnaMapPathEntry<u32, MockAvailableExpression, 4, 5>;

pub type KnaMapPathEntryAvailableExpression = KnaMapPathEntry<u32, AvailableExpression, 8, 9>;

pub type KnaMapPathEntryValueNodePtrKnaMap = KnaMapPathEntry<PropertyKey, KnaMapValueNodePtrValueNodePtr, 8, 9>;

pub type KnaMapPathEntryNodeInfo = KnaMapPathEntry<*mut ValueNode, NodeInfo, 8, 9>;

pub type KnaMapPathEntryValueNodePtrValueNodePtr = KnaMapPathEntry<*mut ValueNode, *mut ValueNode, 8, 9>;

pub trait IsSharedWith: Sized {
    unsafe fn is_shared_with(this: *const Self, other: *const Self) -> bool;
}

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

pub trait CanSkipSharedRange_2<Iter, T, const NEVER_KEEP_LHS_ONLY: bool, const IS_DEFAULT_MERGE: bool, MergeFunc>:
    Sized
{
    unsafe fn can_skip_shared_range(first: Iter, last: Iter, merge: T) -> bool;
}

pub trait CanSkipSharedRange<Iter, T, const NEVER_KEEP_LHS_ONLY: bool, const IS_DEFAULT_MERGE: bool, MergeFunc>:
    Sized
{
    unsafe fn can_skip_shared_range(first: Iter, last: Iter, merge: T) -> bool;
}

impl<Iter: Copy, T: Copy, const N: bool, const IS_DEFAULT_MERGE: bool, U: Copy, const MAX_KEYS: usize, const N_2: usize>
    CanSkipSharedRange_2<Iter, T, N, IS_DEFAULT_MERGE, U> for KnaMap_2<i32, i32, MAX_KEYS, N_2>
{
    #[inline(always)]
    unsafe fn can_skip_shared_range(first: Iter, last: Iter, merge: T) -> bool {
        KnaMap_2::<i32, i32, MAX_KEYS, N_2>::can_skip_shared_range::<Iter, T, IS_DEFAULT_MERGE>(first, last, merge)
    }
}

#[cfg(feature = "unittests")]
impl
    CanSkipSharedRange_2<
        *mut pair<i32, MockNodeInfo>,
        *mut KnaMapTestDestructivelyMergeWithNodeInfoAndAvailableExpressionFlavorsTestTestBodyClosure,
        true,
        false,
        KnaMapTestDestructivelyMergeWithNodeInfoAndAvailableExpressionFlavorsTestTestBodyClosure,
    > for KnaMapMockNodeInfo
{
    #[inline(always)]
    unsafe fn can_skip_shared_range(
        first: *mut pair<i32, MockNodeInfo>,
        last: *mut pair<i32, MockNodeInfo>,
        merge: *mut KnaMapTestDestructivelyMergeWithNodeInfoAndAvailableExpressionFlavorsTestTestBodyClosure,
    ) -> bool {
        KnaMapMockNodeInfo::can_skip_shared_range_i32(first, last, merge)
    }
}

#[cfg(feature = "unittests")]
impl
    CanSkipSharedRange_2<
        *mut pair<i32, MockNodeInfo>,
        *mut KnaMapTestDestructivelyMergeWithNodeInfoAndAvailableExpressionFlavorsTestTestBodyClosure_2,
        true,
        false,
        KnaMapTestDestructivelyMergeWithNodeInfoAndAvailableExpressionFlavorsTestTestBodyClosure_2,
    > for KnaMapMockNodeInfo
{
    #[inline(always)]
    unsafe fn can_skip_shared_range(
        first: *mut pair<i32, MockNodeInfo>,
        last: *mut pair<i32, MockNodeInfo>,
        merge: *mut KnaMapTestDestructivelyMergeWithNodeInfoAndAvailableExpressionFlavorsTestTestBodyClosure_2,
    ) -> bool {
        KnaMapMockNodeInfo::can_skip_shared_range_i32_2(first, last, merge)
    }
}

#[cfg(feature = "unittests")]
impl
    CanSkipSharedRange_2<
        KnaMapConstIteratorMockNodeInfo,
        *mut KnaMapTestDestructivelyMergeWithNodeInfoAndAvailableExpressionFlavorsTestTestBodyClosure,
        true,
        false,
        KnaMapTestDestructivelyMergeWithNodeInfoAndAvailableExpressionFlavorsTestTestBodyClosure,
    > for KnaMapMockNodeInfo
{
    #[inline(always)]
    unsafe fn can_skip_shared_range(
        first: KnaMapConstIteratorMockNodeInfo,
        last: KnaMapConstIteratorMockNodeInfo,
        merge: *mut KnaMapTestDestructivelyMergeWithNodeInfoAndAvailableExpressionFlavorsTestTestBodyClosure,
    ) -> bool {
        KnaMapMockNodeInfo::can_skip_shared_range_const_iterator_i32(first, last, merge)
    }
}

#[cfg(feature = "unittests")]
impl
    CanSkipSharedRange_2<
        KnaMapConstIteratorMockNodeInfo,
        *mut KnaMapTestDestructivelyMergeWithNodeInfoAndAvailableExpressionFlavorsTestTestBodyClosure_2,
        true,
        false,
        KnaMapTestDestructivelyMergeWithNodeInfoAndAvailableExpressionFlavorsTestTestBodyClosure_2,
    > for KnaMapMockNodeInfo
{
    #[inline(always)]
    unsafe fn can_skip_shared_range(
        first: KnaMapConstIteratorMockNodeInfo,
        last: KnaMapConstIteratorMockNodeInfo,
        merge: *mut KnaMapTestDestructivelyMergeWithNodeInfoAndAvailableExpressionFlavorsTestTestBodyClosure_2,
    ) -> bool {
        KnaMapMockNodeInfo::can_skip_shared_range_const_iterator_i32_2(first, last, merge)
    }
}

impl<T: Copy, U: Copy, const N: bool, const M: bool, V: Copy, W: Copy> CanSkipSharedRange<T, U, N, M, V>
    for KnaMap<W, *mut ValueNode, 8, 9>
{
    #[inline(always)]
    unsafe fn can_skip_shared_range(first: T, last: T, merge: U) -> bool {
        KnaMap::<W, *mut ValueNode, 8, 9>::can_skip_shared_range::<T, U, N>(first, last, merge)
    }
}

impl<T: Copy>
    CanSkipSharedRange<T, *mut KnownNodeAspectsMergeForLoopClosure, false, false, KnownNodeAspectsMergeForLoopClosure>
    for KnaMapValueNodePtrKnaMap
{
    #[inline(always)]
    unsafe fn can_skip_shared_range(first: T, last: T, merge: *mut KnownNodeAspectsMergeForLoopClosure) -> bool {
        KnaMapValueNodePtrKnaMap::can_skip_shared_range::<T, *mut KnownNodeAspectsMergeForLoopClosure, false>(
            first, last, merge,
        )
    }
}

impl
    CanSkipSharedRange<
        *mut pair<*mut ValueNode, NodeInfo>,
        *mut KnownNodeAspectsMergeClosure,
        true,
        false,
        KnownNodeAspectsMergeClosure,
    > for KnaMapNodeInfo
{
    #[inline(always)]
    unsafe fn can_skip_shared_range(
        first: *mut pair<*mut ValueNode, NodeInfo>,
        last: *mut pair<*mut ValueNode, NodeInfo>,
        merge: *mut KnownNodeAspectsMergeClosure,
    ) -> bool {
        KnaMapNodeInfo::can_skip_shared_range_value_node(first, last, merge)
    }
}

impl
    CanSkipSharedRange<
        KnaMapConstIteratorNodeInfo,
        *mut KnownNodeAspectsMergeClosure,
        true,
        false,
        KnownNodeAspectsMergeClosure,
    > for KnaMapNodeInfo
{
    #[inline(always)]
    unsafe fn can_skip_shared_range(
        first: KnaMapConstIteratorNodeInfo,
        last: KnaMapConstIteratorNodeInfo,
        merge: *mut KnownNodeAspectsMergeClosure,
    ) -> bool {
        KnaMapNodeInfo::can_skip_shared_range_const_iterator_value_node(first, last, merge)
    }
}

pub trait Release<Key, Value, const MAX_KEYS: usize>: Sized {
    unsafe fn release(this: *mut Self, node: *mut KnaMapTreeNodeBase<Key, Value, MAX_KEYS>);
}

impl Release<i32, KnaMapI32_4, 4> for KnaMapI32KnaMap {
    #[inline(always)]
    unsafe fn release(this: *mut Self, node: *mut KnaMapTreeNodeBaseI32KnaMap) {
        KnaMapI32KnaMap::release_2(this, node)
    }
}

impl Release<PropertyKey, KnaMapValueNodePtrValueNodePtr, 8> for KnaMapValueNodePtrKnaMap {
    #[inline(always)]
    unsafe fn release(this: *mut Self, node: *mut KnaMapTreeNodeBase<PropertyKey, KnaMapValueNodePtrValueNodePtr>) {
        KnaMapValueNodePtrKnaMap::release_2(this, node)
    }
}

impl<T: Copy> Release<T, *mut ValueNode, 8> for KnaMap<T, *mut ValueNode, 8, 9> {
    #[inline(always)]
    unsafe fn release(this: *mut Self, node: *mut KnaMapTreeNodeBase<T, *mut ValueNode>) {
        KnaMap::<T, *mut ValueNode, 8, 9>::release(this, node)
    }
}

impl Release<u32, AvailableExpression, 8> for KnaMapAvailableExpression {
    #[inline(always)]
    unsafe fn release(this: *mut Self, node: *mut KnaMapTreeNodeBase<u32, AvailableExpression>) {
        KnaMapAvailableExpression::release(this, node)
    }
}

impl Release<*mut ValueNode, NodeInfo, 8> for KnaMapNodeInfo {
    #[inline(always)]
    unsafe fn release(this: *mut Self, node: *mut KnaMapTreeNodeBase<*mut ValueNode, NodeInfo>) {
        KnaMapNodeInfo::release(this, node)
    }
}

pub trait UnshareLeaf<Key, Value, const MAX_KEYS: usize>: Sized {
    unsafe fn unshare_leaf(
        this: *mut Self,
        old_leaf: *mut KnaMapLeafNode<Key, Value, MAX_KEYS>,
    ) -> *mut KnaMapLeafNode<Key, Value, MAX_KEYS>;
}

impl UnshareLeaf<i32, KnaMapI32_4, 4> for KnaMapI32KnaMap {
    #[inline(always)]
    unsafe fn unshare_leaf(this: *mut Self, old_leaf: *mut KnaMapLeafNodeI32KnaMap) -> *mut KnaMapLeafNodeI32KnaMap {
        KnaMapI32KnaMap::unshare_leaf_2(this, old_leaf)
    }
}

impl UnshareLeaf<PropertyKey, KnaMapValueNodePtrValueNodePtr, 8> for KnaMapValueNodePtrKnaMap {
    #[inline(always)]
    unsafe fn unshare_leaf(
        this: *mut Self,
        old_leaf: *mut KnaMapLeafNode<PropertyKey, KnaMapValueNodePtrValueNodePtr>,
    ) -> *mut KnaMapLeafNode<PropertyKey, KnaMapValueNodePtrValueNodePtr> {
        KnaMapValueNodePtrKnaMap::unshare_leaf_2(this, old_leaf)
    }
}

impl<T: Copy> UnshareLeaf<T, *mut ValueNode, 8> for KnaMap<T, *mut ValueNode, 8, 9> {
    #[inline(always)]
    unsafe fn unshare_leaf(
        this: *mut Self,
        old_leaf: *mut KnaMapLeafNode<T, *mut ValueNode>,
    ) -> *mut KnaMapLeafNode<T, *mut ValueNode> {
        KnaMap::<T, *mut ValueNode, 8, 9>::unshare_leaf(this, old_leaf)
    }
}

impl UnshareLeaf<u32, AvailableExpression, 8> for KnaMapAvailableExpression {
    #[inline(always)]
    unsafe fn unshare_leaf(
        this: *mut Self,
        old_leaf: *mut KnaMapLeafNode<u32, AvailableExpression>,
    ) -> *mut KnaMapLeafNode<u32, AvailableExpression> {
        KnaMapAvailableExpression::unshare_leaf(this, old_leaf)
    }
}

impl UnshareLeaf<*mut ValueNode, NodeInfo, 8> for KnaMapNodeInfo {
    #[inline(always)]
    unsafe fn unshare_leaf(
        this: *mut Self,
        old_leaf: *mut KnaMapLeafNode<*mut ValueNode, NodeInfo>,
    ) -> *mut KnaMapLeafNode<*mut ValueNode, NodeInfo> {
        KnaMapNodeInfo::unshare_leaf(this, old_leaf)
    }
}

pub trait FindConstIterator_2<Key, Value, const MAX_KEYS: usize, const N: usize>: Sized {
    unsafe fn find_const_iterator(
        this: *const Self,
        k: *const Key,
    ) -> KnaMapConstIterator<Key, Value, MAX_KEYS, KnaMapLeafNode_2<Key, Value, MAX_KEYS>, N>;
}

pub trait FindConstIterator<Key, Value, const MAX_KEYS: usize, const N: usize>: Sized {
    unsafe fn find_const_iterator(
        this: *const Self,
        k: *const Key,
    ) -> KnaMapConstIterator<Key, Value, MAX_KEYS, KnaMapLeafNode<Key, Value, MAX_KEYS>, N>;
}

impl<Value: Copy, const MAX_KEYS: usize, const N: usize> FindConstIterator_2<i32, Value, MAX_KEYS, N>
    for KnaMap_2<i32, Value, MAX_KEYS, N>
{
    #[inline(always)]
    unsafe fn find_const_iterator(
        this: *const Self,
        k: *const i32,
    ) -> KnaMapConstIterator<i32, Value, MAX_KEYS, KnaMapLeafNode_2<i32, Value, MAX_KEYS>, N> {
        KnaMap_2::<i32, Value, MAX_KEYS, N>::find_const_iterator(this, k)
    }
}

#[cfg(feature = "unittests")]
impl FindConstIterator<i32, KnaMapI32_4, 4, 5> for KnaMapI32KnaMap {
    #[inline(always)]
    unsafe fn find_const_iterator(this: *const Self, k: *const i32) -> KnaMapConstIteratorI32KnaMap {
        KnaMapI32KnaMap::find_const_iterator_i32(this, k)
    }
}

impl FindConstIterator<pair<*mut ValueNode, *mut ValueNode>, *mut ValueNode, 8, 9>
    for KnaMapValueNodePtrValueNodePtrPair
{
    #[inline(always)]
    unsafe fn find_const_iterator(
        this: *const Self,
        k: *const pair<*mut ValueNode, *mut ValueNode>,
    ) -> KnaMapConstIteratorValueNodePtrValueNodePtrPair {
        KnaMapValueNodePtrValueNodePtrPair::find_const_iterator_value_node_ptr_pair(this, k)
    }
}

impl FindConstIterator<tuple_2<*mut ValueNode, i32>, *mut ValueNode, 8, 9> for KnaMapValueNodePtrValueNodePtrTuple {
    #[inline(always)]
    unsafe fn find_const_iterator(
        this: *const Self,
        k: *const tuple_2<*mut ValueNode, i32>,
    ) -> KnaMapConstIteratorValueNodePtrValueNodePtrTuple {
        KnaMapValueNodePtrValueNodePtrTuple::find_const_iterator_value_node_ptr_tuple(this, k)
    }
}

#[cfg(feature = "unittests")]
impl FindConstIterator_2<u32, MockAvailableExpression, 4, 5> for KnaMapMockAvailableExpression {
    #[inline(always)]
    unsafe fn find_const_iterator(this: *const Self, k: *const u32) -> KnaMapConstIteratorMockAvailableExpression {
        KnaMapMockAvailableExpression::find_const_iterator_u32(this, k)
    }
}

impl FindConstIterator<u32, AvailableExpression, 8, 9> for KnaMapAvailableExpression {
    #[inline(always)]
    unsafe fn find_const_iterator(this: *const Self, k: *const u32) -> KnaMapConstIteratorAvailableExpression {
        KnaMapAvailableExpression::find_const_iterator_u32(this, k)
    }
}

impl FindConstIterator<PropertyKey, KnaMapValueNodePtrValueNodePtr, 8, 9> for KnaMapValueNodePtrKnaMap {
    #[inline(always)]
    unsafe fn find_const_iterator(this: *const Self, k: *const PropertyKey) -> KnaMapConstIteratorValueNodePtrKnaMap {
        KnaMapValueNodePtrKnaMap::find_const_iterator_property_key(this, k)
    }
}

impl<Value: Copy> FindConstIterator<*mut ValueNode, Value, 8, 9> for KnaMap<*mut ValueNode, Value, 8, 9> {
    #[inline(always)]
    unsafe fn find_const_iterator(
        this: *const Self,
        k: *const *mut ValueNode,
    ) -> KnaMapConstIterator<*mut ValueNode, Value, 8, KnaMapLeafNode<*mut ValueNode, Value>, 9> {
        KnaMap::<*mut ValueNode, Value, 8, 9>::find_const_iterator(this, k)
    }
}

pub trait FindMutableEntry<Key, Value>: Sized {
    unsafe fn find_mutable_entry(this: *mut Self, k: *const Key) -> *mut pair<Key, Value>;
}

#[cfg(feature = "unittests")]
impl FindMutableEntry<i32, KnaMapI32_4> for KnaMapI32KnaMap {
    #[inline(always)]
    unsafe fn find_mutable_entry(this: *mut Self, k: *const i32) -> *mut pair<i32, KnaMapI32_4> {
        KnaMapI32KnaMap::find_mutable_entry(this, k)
    }
}

impl FindMutableEntry<pair<*mut ValueNode, *mut ValueNode>, *mut ValueNode> for KnaMapValueNodePtrValueNodePtrPair {
    #[inline(always)]
    unsafe fn find_mutable_entry(
        this: *mut Self,
        k: *const pair<*mut ValueNode, *mut ValueNode>,
    ) -> *mut PairValueNodePtrPair {
        KnaMapValueNodePtrValueNodePtrPair::find_mutable_entry(this, k)
    }
}

impl FindMutableEntry<tuple_2<*mut ValueNode, i32>, *mut ValueNode> for KnaMapValueNodePtrValueNodePtrTuple {
    #[inline(always)]
    unsafe fn find_mutable_entry(
        this: *mut Self,
        k: *const tuple_2<*mut ValueNode, i32>,
    ) -> *mut PairValueNodePtrTuple {
        KnaMapValueNodePtrValueNodePtrTuple::find_mutable_entry(this, k)
    }
}

impl FindMutableEntry<PropertyKey, KnaMapValueNodePtrValueNodePtr> for KnaMapValueNodePtrKnaMap {
    #[inline(always)]
    unsafe fn find_mutable_entry(
        this: *mut Self,
        k: *const PropertyKey,
    ) -> *mut pair<PropertyKey, KnaMapValueNodePtrValueNodePtr> {
        KnaMapValueNodePtrKnaMap::find_mutable_entry(this, k)
    }
}

impl FindMutableEntry<*mut ValueNode, NodeInfo> for KnaMapNodeInfo {
    #[inline(always)]
    unsafe fn find_mutable_entry(this: *mut Self, k: *const *mut ValueNode) -> *mut pair<*mut ValueNode, NodeInfo> {
        KnaMapNodeInfo::find_mutable_entry(this, k)
    }
}

pub trait InsertIntoNonFullLeaf<Key, Value, const MAX_KEYS: usize>: Sized {
    unsafe fn insert_into_non_full_leaf(
        leaf: *mut KnaMapLeafNode_2<Key, Value, MAX_KEYS>,
        pos: usize,
        k: *const Key,
    ) -> *mut pair<Key, Value>;
}

pub trait InsertIntoNonFullLeaf_2<Key, Args0>: Sized {
    unsafe fn insert_into_non_full_leaf(
        leaf: *mut KnaMapLeafNode<Key, *mut ValueNode>,
        pos: usize,
        k: *const Key,
        args: Args0,
    ) -> *mut pair<Key, *mut ValueNode>;
}

pub trait InsertIntoNonFullLeaf_3<Value>: Sized {
    unsafe fn insert_into_non_full_leaf(
        leaf: *mut KnaMapLeafNode<*mut ValueNode, Value>,
        pos: usize,
        k: *const *mut ValueNode,
    ) -> *mut pair<*mut ValueNode, Value>;
}

impl<const MAX_KEYS: usize, const N: usize> InsertIntoNonFullLeaf<i32, i32, MAX_KEYS>
    for KnaMap_2<i32, i32, MAX_KEYS, N>
{
    #[inline(always)]
    unsafe fn insert_into_non_full_leaf(
        leaf: *mut KnaMapLeafNode_2<i32, i32, MAX_KEYS>,
        pos: usize,
        k: *const i32,
    ) -> *mut pair<i32, i32> {
        KnaMap_2::<i32, i32, MAX_KEYS, N>::insert_into_non_full_leaf_i32(leaf, pos, k)
    }
}

#[cfg(feature = "unittests")]
impl InsertIntoNonFullLeaf<i32, MockNodeInfo, 4> for KnaMapMockNodeInfo {
    #[inline(always)]
    unsafe fn insert_into_non_full_leaf(
        leaf: *mut KnaMapLeafNodeMockNodeInfo,
        pos: usize,
        k: *const i32,
    ) -> *mut pair<i32, MockNodeInfo> {
        KnaMapMockNodeInfo::insert_into_non_full_leaf(leaf, pos, k)
    }
}

#[cfg(feature = "unittests")]
impl InsertIntoNonFullLeaf<u32, MockAvailableExpression, 4> for KnaMapMockAvailableExpression {
    #[inline(always)]
    unsafe fn insert_into_non_full_leaf(
        leaf: *mut KnaMapLeafNodeMockAvailableExpression,
        pos: usize,
        k: *const u32,
    ) -> *mut pair<u32, MockAvailableExpression> {
        KnaMapMockAvailableExpression::insert_into_non_full_leaf(leaf, pos, k)
    }
}

impl InsertIntoNonFullLeaf_2<pair<*mut ValueNode, *mut ValueNode>, *mut *mut LoadFixedArrayElement>
    for KnaMapValueNodePtrValueNodePtrPair
{
    #[inline(always)]
    unsafe fn insert_into_non_full_leaf(
        leaf: *mut KnaMapLeafNodeValueNodeValueNodePtrPair,
        pos: usize,
        k: *const pair<*mut ValueNode, *mut ValueNode>,
        args: *mut *mut LoadFixedArrayElement,
    ) -> *mut PairValueNodePtrPair {
        KnaMapValueNodePtrValueNodePtrPair::insert_into_non_full_leaf_load_fixed_array_element(leaf, pos, k, args)
    }
}

impl<Key: Copy> InsertIntoNonFullLeaf_2<Key, *const *mut ValueNode> for KnaMap<Key, *mut ValueNode, 8, 9>
where
    Key: AssignMove<*mut Key, (), ()>,
{
    #[inline(always)]
    unsafe fn insert_into_non_full_leaf(
        leaf: *mut KnaMapLeafNode<Key, *mut ValueNode>,
        pos: usize,
        k: *const Key,
        args: *const *mut ValueNode,
    ) -> *mut pair<Key, *mut ValueNode> {
        KnaMap::<Key, *mut ValueNode, 8, 9>::insert_into_non_full_leaf_value_node_ptr_leaf_node(leaf, pos, k, args)
    }
}

impl InsertIntoNonFullLeaf_3<NodeInfo> for KnaMapNodeInfo {
    #[inline(always)]
    unsafe fn insert_into_non_full_leaf(
        leaf: *mut KnaMapLeafNode<*mut ValueNode, NodeInfo>,
        pos: usize,
        k: *const *mut ValueNode,
    ) -> *mut pair<*mut ValueNode, NodeInfo> {
        KnaMapNodeInfo::insert_into_non_full_leaf_value_node_ptr_node_info(leaf, pos, k)
    }
}

impl InsertIntoNonFullLeaf_3<*mut ValueNode> for KnaMapValueNodePtrValueNodePtr {
    #[inline(always)]
    unsafe fn insert_into_non_full_leaf(
        leaf: *mut KnaMapLeafNode<*mut ValueNode, *mut ValueNode>,
        pos: usize,
        k: *const *mut ValueNode,
    ) -> *mut pair<*mut ValueNode, *mut ValueNode> {
        KnaMapValueNodePtrValueNodePtr::insert_into_non_full_leaf_value_node_ptr_value_node(leaf, pos, k)
    }
}

pub trait InsertImpl_2<Key, Value, const N: u16, const M: usize, const K: usize, const L: usize, const N2: usize>:
    Sized
{
    unsafe fn insert_impl(this: *mut Self, k: *const Key) -> pair<*mut pair<Key, Value>, bool>;
}

pub trait InsertImpl<Key, T, Value, Args0>: Sized {
    unsafe fn insert_impl(this: *mut Self, k: *const Key, args: T) -> pair<*mut pair<Key, Value>, bool>;
}

pub trait InsertImpl_3<Key, Value>: Sized {
    unsafe fn insert_impl(this: *mut Self, k: *const Key) -> pair<*mut pair<Key, Value>, bool>;
}

impl<
    Value: Copy,
    const MAX_KEYS: usize,
    const N: usize,
    const M: u16,
    const K: usize,
    const L: usize,
    const N2: usize,
    const N2_2: usize,
> InsertImpl_2<i32, Value, M, K, L, N2, N2_2> for KnaMap_2<i32, Value, MAX_KEYS, N>
where
    Self: InsertIntoNonFullLeaf<i32, Value, MAX_KEYS>,
{
    #[inline(always)]
    unsafe fn insert_impl(this: *mut Self, k: *const i32) -> pair<*mut pair<i32, Value>, bool> {
        KnaMap_2::<i32, Value, MAX_KEYS, N>::insert_impl_i32::<M, K, L, N2, N2_2>(this, k)
    }
}

#[cfg(feature = "unittests")]
impl InsertImpl<i32, *mut *mut KnaMapPoolI32_4, KnaMapI32_4, *mut KnaMapPoolI32_4> for KnaMapI32KnaMap {
    #[inline(always)]
    unsafe fn insert_impl(this: *mut Self, k: *const i32, args: *mut *mut KnaMapPoolI32_4) -> PairI32PairPtrBool_3 {
        KnaMapI32KnaMap::insert_impl_i32(this, k, args)
    }
}

impl<Args0: Copy> InsertImpl<pair<*mut ValueNode, *mut ValueNode>, Args0, *mut ValueNode, Args0>
    for KnaMapValueNodePtrValueNodePtrPair
where
    Self: InsertIntoNonFullLeaf_2<pair<*mut ValueNode, *mut ValueNode>, Args0>,
{
    #[inline(always)]
    unsafe fn insert_impl(
        this: *mut Self,
        k: *const pair<*mut ValueNode, *mut ValueNode>,
        args: Args0,
    ) -> pair<*mut PairValueNodePtrPair, bool> {
        KnaMapValueNodePtrValueNodePtrPair::insert_impl_value_node_ptr_pair::<Args0>(this, k, args)
    }
}

impl InsertImpl_3<tuple_2<*mut ValueNode, i32>, *mut ValueNode> for KnaMapValueNodePtrValueNodePtrTuple {
    #[inline(always)]
    unsafe fn insert_impl(
        this: *mut Self,
        k: *const tuple_2<*mut ValueNode, i32>,
    ) -> pair<*mut PairValueNodePtrTuple, bool> {
        KnaMapValueNodePtrValueNodePtrTuple::insert_impl_value_node_ptr_value_node(this, k)
    }
}

impl InsertImpl<tuple_2<*mut ValueNode, i32>, *const *mut ValueNode, *mut ValueNode, *const *mut ValueNode>
    for KnaMapValueNodePtrValueNodePtrTuple
{
    #[inline(always)]
    unsafe fn insert_impl(
        this: *mut Self,
        k: *const tuple_2<*mut ValueNode, i32>,
        args: *const *mut ValueNode,
    ) -> pair<*mut PairValueNodePtrTuple, bool> {
        KnaMapValueNodePtrValueNodePtrTuple::insert_impl_value_node_ptr_tuple(this, k, args)
    }
}

#[cfg(feature = "unittests")]
impl InsertImpl_2<u32, MockAvailableExpression, 0, 0, 0, 0, 0> for KnaMapMockAvailableExpression {
    #[inline(always)]
    unsafe fn insert_impl(this: *mut Self, k: *const u32) -> PairU32PairPtrBool_2 {
        KnaMapMockAvailableExpression::insert_impl_u32(this, k)
    }
}

impl<T: Copy, Args0: Copy> InsertImpl<u32, T, AvailableExpression, Args0> for KnaMapAvailableExpression
where
    pair<u32, AvailableExpression>: New_3<*const u32, T>,
    T: ForwardAsTuple<Args0>,
{
    #[inline(always)]
    unsafe fn insert_impl(this: *mut Self, k: *const u32, args: T) -> PairU32PairPtrBool_3 {
        KnaMapAvailableExpression::insert_impl_u32::<T, Args0>(this, k, args)
    }
}

impl
    InsertImpl<
        PropertyKey,
        *mut *mut KnaMapPoolValueNodePtrValueNodePtr,
        KnaMapValueNodePtrValueNodePtr,
        *mut KnaMapPoolValueNodePtrValueNodePtr,
    > for KnaMapValueNodePtrKnaMap
{
    #[inline(always)]
    unsafe fn insert_impl(
        this: *mut Self,
        k: *const PropertyKey,
        args: *mut *mut KnaMapPoolValueNodePtrValueNodePtr,
    ) -> PairPropertyKey {
        KnaMapValueNodePtrKnaMap::insert_impl_property_key(this, k, args)
    }
}

impl<Value: Copy> InsertImpl_3<*mut ValueNode, Value> for KnaMap<*mut ValueNode, Value, 8, 9>
where
    Self: InsertIntoNonFullLeaf_3<Value> + UnshareLeaf<*mut ValueNode, Value, 8>,
{
    #[inline(always)]
    unsafe fn insert_impl(this: *mut Self, k: *const *mut ValueNode) -> pair<*mut pair<*mut ValueNode, Value>, bool> {
        KnaMap::<*mut ValueNode, Value, 8, 9>::insert_impl(this, k)
    }
}

impl<Args0: Copy, Value: Copy> InsertImpl<*mut ValueNode, Args0, Value, Args0> for KnaMap<*mut ValueNode, Value, 8, 9>
where
    pair<*mut ValueNode, Value>: New_3<*const *mut ValueNode, Args0>,
    Args0: ForwardAsTuple<Args0>,
    Self: UnshareLeaf<*mut ValueNode, Value, 8>,
{
    #[inline(always)]
    unsafe fn insert_impl(
        this: *mut Self,
        k: *const *mut ValueNode,
        args: Args0,
    ) -> pair<*mut pair<*mut ValueNode, Value>, bool> {
        KnaMap::<*mut ValueNode, Value, 8, 9>::insert_impl_value_node_ptr::<Args0>(this, k, args)
    }
}

pub trait MutateValuesRec_2<const MAX_KEYS: usize, const N: usize, MutateFn>: Sized {
    unsafe fn mutate_values_rec(
        this: *mut Self,
        curr: *mut KnaMapTreeNodeBase<i32, i32, MAX_KEYS>,
        path: *mut KnaMapPathEntry<i32, i32, MAX_KEYS, N>,
        depth: usize,
        path_unshared: bool,
        fn_: *mut MutateFn,
    );
}

pub trait MutateValuesRec<Key, Value, MutateFn>: Sized {
    unsafe fn mutate_values_rec(
        this: *mut Self,
        curr: *mut KnaMapTreeNodeBase<Key, Value>,
        path: *mut KnaMapPathEntry<Key, Value, 8, 9>,
        depth: usize,
        path_unshared: bool,
        fn_: *mut MutateFn,
    );
}

#[cfg(feature = "unittests")]
impl<const MAX_KEYS: usize, const N: usize>
    MutateValuesRec_2<
        MAX_KEYS,
        N,
        KnaMapTestRunRandomizedDifferentialAgainstStdMapClosure_5<KnaMap_2<i32, i32, MAX_KEYS, N>>,
    > for KnaMap_2<i32, i32, MAX_KEYS, N>
{
    #[inline(always)]
    unsafe fn mutate_values_rec(
        this: *mut Self,
        curr: *mut KnaMapTreeNodeBase<i32, i32, MAX_KEYS>,
        path: *mut KnaMapPathEntry<i32, i32, MAX_KEYS, N>,
        depth: usize,
        path_unshared: bool,
        fn_: *mut KnaMapTestRunRandomizedDifferentialAgainstStdMapClosure_5<KnaMap_2<i32, i32, MAX_KEYS, N>>,
    ) {
        KnaMap_2::<i32, i32, MAX_KEYS, N>::mutate_values_rec(this, curr, path, depth, path_unshared, fn_)
    }
}

#[cfg(feature = "unittests")]
impl MutateValuesRec_2<4, 5, KnaMapTestCopyOnWriteAndPoolFreelistReuseTestTestBodyClosure_2> for KnaMapI32_4 {
    #[inline(always)]
    unsafe fn mutate_values_rec(
        this: *mut Self,
        curr: *mut KnaMapTreeNodeBaseI32,
        path: *mut KnaMapPathEntryI32_4,
        depth: usize,
        path_unshared: bool,
        fn_: *mut KnaMapTestCopyOnWriteAndPoolFreelistReuseTestTestBodyClosure_2,
    ) {
        KnaMapI32_4::mutate_values_rec_test_body_closure(this, curr, path, depth, path_unshared, fn_)
    }
}

impl<Key: Copy>
    MutateValuesRec<Key, *mut ValueNode, KnownNodeAspectsRemapPropertyAndContextNodesClosureRemapLoopHeaderPhisClosure>
    for KnaMap<Key, *mut ValueNode, 8, 9>
{
    #[inline(always)]
    unsafe fn mutate_values_rec(
        this: *mut Self,
        curr: *mut KnaMapTreeNodeBase<Key, *mut ValueNode>,
        path: *mut KnaMapPathEntry<Key, *mut ValueNode, 8, 9>,
        depth: usize,
        path_unshared: bool,
        fn_: *mut KnownNodeAspectsRemapPropertyAndContextNodesClosureRemapLoopHeaderPhisClosure,
    ) {
        KnaMap::<Key, *mut ValueNode, 8, 9>::mutate_values_rec_remap_property_and_context_nodes_closure(
            this,
            curr,
            path,
            depth,
            path_unshared,
            fn_,
        )
    }
}

impl MutateValuesRec<tuple_2<*mut ValueNode, i32>, *mut ValueNode, ClearAliasedContextSlotsForClosure>
    for KnaMapValueNodePtrValueNodePtrTuple
{
    #[inline(always)]
    unsafe fn mutate_values_rec(
        this: *mut Self,
        curr: *mut KnaMapTreeNodeBaseValueNodeValueNodePtrTuple,
        path: *mut KnaMapPathEntryValueNodePtrValueNodePtrTuple,
        depth: usize,
        path_unshared: bool,
        fn_: *mut ClearAliasedContextSlotsForClosure,
    ) {
        KnaMapValueNodePtrValueNodePtrTuple::mutate_values_rec_clear_aliased_context_slots_for_closure(
            this,
            curr,
            path,
            depth,
            path_unshared,
            fn_,
        )
    }
}

impl<MutateFn: Copy> MutateValuesRec<PropertyKey, KnaMapValueNodePtrValueNodePtr, MutateFn> for KnaMapValueNodePtrKnaMap
where
    MutateFn: maglev_known_node_aspects::Call_7,
{
    #[inline(always)]
    unsafe fn mutate_values_rec(
        this: *mut Self,
        curr: *mut KnaMapTreeNodeBase<PropertyKey, KnaMapValueNodePtrValueNodePtr>,
        path: *mut KnaMapPathEntryValueNodePtrKnaMap,
        depth: usize,
        path_unshared: bool,
        fn_: *mut MutateFn,
    ) {
        KnaMapValueNodePtrKnaMap::mutate_values_rec_remap_property_and_context_nodes_closure_2::<MutateFn>(
            this,
            curr,
            path,
            depth,
            path_unshared,
            fn_,
        )
    }
}

impl<MutateFn: Copy> MutateValuesRec<*mut ValueNode, NodeInfo, MutateFn> for KnaMapNodeInfo
where
    MutateFn: maglev_known_node_aspects::Call_4,
{
    #[inline(always)]
    unsafe fn mutate_values_rec(
        this: *mut Self,
        curr: *mut KnaMapTreeNodeBase<*mut ValueNode, NodeInfo>,
        path: *mut KnaMapPathEntryNodeInfo,
        depth: usize,
        path_unshared: bool,
        fn_: *mut MutateFn,
    ) {
        KnaMapNodeInfo::mutate_values_rec::<MutateFn>(this, curr, path, depth, path_unshared, fn_)
    }
}

pub trait AppendOrCoalesceLeaf<Key, Value>: Sized {
    unsafe fn append_or_coalesce_leaf(
        this: *mut Self,
        out_leaves: *mut SmallVector<*mut KnaMapLeafNode<Key, Value>, 64>,
        leaf: *mut KnaMapLeafNode<Key, Value>,
    );
}

impl AppendOrCoalesceLeaf<pair<*mut ValueNode, *mut ValueNode>, *mut ValueNode> for KnaMapValueNodePtrValueNodePtrPair {
    #[inline(always)]
    unsafe fn append_or_coalesce_leaf(
        this: *mut Self,
        out_leaves: *mut SmallVector<*mut KnaMapLeafNodeValueNodeValueNodePtrPair, 64>,
        leaf: *mut KnaMapLeafNodeValueNodeValueNodePtrPair,
    ) {
        KnaMapValueNodePtrValueNodePtrPair::append_or_coalesce_leaf_3(this, out_leaves, leaf)
    }
}

impl AppendOrCoalesceLeaf<tuple_2<*mut ValueNode, i32>, *mut ValueNode> for KnaMapValueNodePtrValueNodePtrTuple {
    #[inline(always)]
    unsafe fn append_or_coalesce_leaf(
        this: *mut Self,
        out_leaves: *mut SmallVector<*mut KnaMapLeafNodeValueNodeValueNodePtrTuple, 64>,
        leaf: *mut KnaMapLeafNodeValueNodeValueNodePtrTuple,
    ) {
        KnaMapValueNodePtrValueNodePtrTuple::append_or_coalesce_leaf_3(this, out_leaves, leaf)
    }
}

impl AppendOrCoalesceLeaf<u32, AvailableExpression> for KnaMapAvailableExpression {
    #[inline(always)]
    unsafe fn append_or_coalesce_leaf(
        this: *mut Self,
        out_leaves: *mut SmallVectorLeafNode_2,
        leaf: *mut KnaMapLeafNode<u32, AvailableExpression>,
    ) {
        KnaMapAvailableExpression::append_or_coalesce_leaf(this, out_leaves, leaf)
    }
}

impl<T: Copy> AppendOrCoalesceLeaf<*mut ValueNode, T> for KnaMap<*mut ValueNode, T, 8, 9> {
    #[inline(always)]
    unsafe fn append_or_coalesce_leaf(
        this: *mut Self,
        out_leaves: *mut SmallVector<*mut KnaMapLeafNode<*mut ValueNode, T>, 64>,
        leaf: *mut KnaMapLeafNode<*mut ValueNode, T>,
    ) {
        KnaMap::<*mut ValueNode, T, 8, 9>::append_or_coalesce_leaf(this, out_leaves, leaf)
    }
}
