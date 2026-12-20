// Copyright 2026 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/maglev/maglev-kna-map.h

use crate::lib::__compare::ordering::{_CmpUnspecifiedParam, __Cr_op_lt_strong_ordering__CmpUnspecifiedParam_a8185};
use crate::lib::__new::launder::launder;
use crate::lib::__utility::pair::{
    __Cr_get_T_604_94f2d, __Cr_get_T_604_b0417, __Cr_get_T_610_04e97, __Cr_get_T_610_8d36b, __Cr_pair_0767_40767,
    __Cr_pair_e707_ce707, __Cr_pair_iterator_bool_10706, __Cr_pair_iterator_bool_5d894, __Cr_pair_iterator_bool_7aaf2,
    __Cr_pair_iterator_bool_b211a, pair, pair_673a, pair_7781, pair_7a99, pair_PropertyKey_809d,
};
use crate::lib::__utility::piecewise_construct::piecewise_construct;
use crate::lib::tuple::{
    __Cr_forward_as_tuple_T_1154_3845f, __Cr_forward_as_tuple_T_1154_70407, forward_as_tuple, tuple_ValueNode_ptr_i32,
};
use crate::src::base::logging::{CmpLTImpl_usize_usize, V8_Fatal};
use crate::src::base::small_vector::{
    base_SmallVector_LeafNode_ptr_64_007d7, base_SmallVector_LeafNode_ptr_64_7b5b8,
    base_SmallVector_LeafNode_ptr_64_7c312, base_SmallVector_LeafNode_ptr_64_b6966,
    base_SmallVector_LeafNode_ptr_64_b908c, base_SmallVector_LeafNode_ptr_64_c9620,
    base_SmallVector_LeafNode_ptr_64_f7774, base_SmallVector_fb147, base_kInlineSize_092cb,
};
use crate::src::copies::lib::__utility::pair::{op_cmp_ValueNode_ptr_1701, op_eq_ValueNode_ptr_daa7};
use crate::src::copies::lib::tuple::{op_cmp_ValueNode_ptr_3f89, op_eq_ValueNode_ptr_51f4};
use crate::src::flags::flags::v8_flags;
use crate::src::maglev::maglev_ir::{LoadFixedArrayElement, PropertyKey, ValueNode};
use crate::src::maglev::maglev_known_node_aspects::{
    KnownNodeAspects_AvailableExpression, KnownNodeAspects_ClearAliasedContextSlotsFor_Lambda,
    KnownNodeAspects_ClearUnstableNodeAspectsForElementsTransition_Lambda_680,
    KnownNodeAspects_ClearUnstableNodeAspectsForElementsTransition_Lambda_700,
    KnownNodeAspects_IsCompatibleWithLoopHeader_Lambda, KnownNodeAspects_MarkMapsStaleIfAny_Lambda,
    KnownNodeAspects_MarkSingleMapAsStale_Lambda, KnownNodeAspects_MergeForLoop_Lambda_329,
    KnownNodeAspects_MergeForLoop_Lambda_350, KnownNodeAspects_MergeForLoop_Lambda_371,
    KnownNodeAspects_MergeForLoop_Lambda_375, KnownNodeAspects_MergeForLoop_Lambda_381,
    KnownNodeAspects_MergeForLoop_Lambda_387, KnownNodeAspects_MergeForLoop_Lambda_407,
    KnownNodeAspects_MergeForLoop_Lambda_431, KnownNodeAspects_MergeForLoop_Lambda_call_Lambda_353,
    KnownNodeAspects_MergeForLoop_Lambda_call_Lambda_390, KnownNodeAspects_Merge_Lambda_261,
    KnownNodeAspects_Merge_Lambda_274, KnownNodeAspects_Merge_Lambda_289, KnownNodeAspects_OnSideEffect_Lambda,
    KnownNodeAspects_RemapLoopHeaderPhis_Lambda,
    KnownNodeAspects_RemapPropertyAndContextNodes_0_Lambda_ref_Lambda_call_Lambda,
    KnownNodeAspects_RemapPropertyAndContextNodes_1_Lambda_ref_Lambda_438,
    KnownNodeAspects_RemapPropertyAndContextNodes_1_Lambda_ref_Lambda_call_Lambda,
    KnownNodeAspects_RemapPropertyAndContextNodes_Lambda,
    KnownNodeAspects_RemapPropertyAndContextNodes_Lambda_call_Lambda,
    KnownNodeAspects_RemoveBackedgeNodesIf_Lambda_552, KnownNodeAspects_RemoveBackedgeNodesIf_Lambda_call_Lambda_541,
    KnownNodeAspects_RemoveBackedgeNodesIf_Lambda_call_Lambda_558,
    KnownNodeAspects_RemoveBackedgeNodesIf_Lambda_call_Lambda_call_Lambda,
    KnownNodeAspects_UnwrapIdentitiesAndPhisInKeys_Lambda_470,
    KnownNodeAspects_UnwrapIdentitiesAndPhisInKeys_Lambda_479, KnownNodeAspects_ctor_Lambda_773,
    KnownNodeAspects_ctor_Lambda_790, KnownNodeAspects_ctor_Lambda_call_Lambda, MaybeEmptyAspectIncludes_4200_Lambda,
    MaybeNullAspectIncludes_20ac_Lambda, NodeInfo,
};
use crate::src::zone::zone::Zone;
#[cfg(feature = "unittests")]
use crate::test_::unittests::maglev::maglev_kna_map_unittest::{
    KnaMapTest_CopyOnWriteAndPoolFreelistReuse_Test_TestBody_Lambda_347,
    KnaMapTest_DestructivelyMergeWithNodeInfoAndAvailableExpressionFlavors_Test_TestBody_Lambda_439,
    KnaMapTest_DestructivelyMergeWithNodeInfoAndAvailableExpressionFlavors_Test_TestBody_Lambda_456,
    KnaMapTest_DestructivelyMergeWithNodeInfoAndAvailableExpressionFlavors_Test_TestBody_Lambda_475,
    KnaMapTest_DestructivelyMergeWithNodeInfoAndAvailableExpressionFlavors_Test_TestBody_Lambda_489,
    KnaMapTest_EraseAllInSharedLeafDoesNotAllocateNewLeaf_Test_TestBody_Lambda,
    KnaMapTest_FindConstVsMutableAndSharedInnerMapDestructiveMerge_Test_TestBody_Lambda,
    KnaMapTest_RunRandomizedDifferentialAgainstStdMap_Lambda_207,
    KnaMapTest_RunRandomizedDifferentialAgainstStdMap_Lambda_245,
    KnaMapTest_RunRandomizedDifferentialAgainstStdMap_Lambda_264,
    KnaMapTest_RunRandomizedDifferentialAgainstStdMap_Lambda_268, MockAvailableExpression, MockNodeInfo,
};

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
/// Values live exclusively in LeafNodes (up to kMaxKeys sorted key-value pairs
/// per leaf); InternalNodes hold only separator keys and child pointers. Cloning
/// a map is O(1) (increments root_->ref_count). Mutations unshare only the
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
pub struct maglev_KnaMap_a6f8b<Key, Value, const N: usize = 48> {
    pub root_: *mut KnaMap_TreeNodeBase<Key, Value, 4>,
    pub pool_: *mut KnaMap_Pool<Key, Value, 4, maglev_KnaMap_InternalNode_a30cf<Key, Value>, N>,
    pub size_: u32,
    pub _of: std::marker::PhantomData<(Key, Value)>,
}

pub type KnaMap_i32_i32_4 = maglev_KnaMap_a6f8b<i32, i32, 32>;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct maglev_KnaMap_4b547<Key, Value, const N: usize = 192> {
    pub root_: *mut KnaMap_TreeNodeBase<Key, Value>,
    pub pool_: *mut KnaMap_Pool<Key, Value, 8, maglev_KnaMap_InternalNode_aa5d7<Key, Value>, N>,
    pub size_: u32,
    pub _of: std::marker::PhantomData<(Key, Value)>,
}

pub type KnaMap_i32_i32 = maglev_KnaMap_4b547<i32, i32, 64>;

pub type KnaMap_i32_KnaMap_i32_i32_4_4 = maglev_KnaMap_a6f8b<i32, KnaMap_i32_i32_4, 128>;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct maglev_KnaMap_49a03<Key> {
    pub root_: *mut KnaMap_TreeNodeBase<Key, *mut ValueNode>,
    pub pool_: *mut KnaMap_Pool<Key, *mut ValueNode, 8, maglev_KnaMap_InternalNode_b717b<Key>>,
    pub size_: u32,
    pub _of: std::marker::PhantomData<Key>,
}

pub type KnaMap_58f6 = maglev_KnaMap_49a03<pair<*mut ValueNode, *mut ValueNode>>;

impl<Key: Copy> rt::Destroy for maglev_KnaMap_49a03<Key> {
    #[inline(always)]
    unsafe fn destroy(this: *mut maglev_KnaMap_49a03<Key>) { maglev_KnaMap_49a03::<Key>::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct maglev_KnaMap_0a1cf<Key, Value, const N: usize = 128> {
    pub root_: *mut KnaMap_TreeNodeBase<Key, Value>,
    pub pool_: *mut KnaMap_Pool<Key, Value, 8, maglev_KnaMap_InternalNode_12389<Key, Value>, N>,
    pub size_: u32,
    pub _of: std::marker::PhantomData<(Key, Value)>,
}

pub type KnaMap_PropertyKey_959f =
    maglev_KnaMap_0a1cf<PropertyKey, maglev_KnaMap_0a1cf<*mut ValueNode, *mut ValueNode>, 256>;

pub type KnaMap_ValueNode_ptr_NodeInfo = maglev_KnaMap_0a1cf<*mut ValueNode, NodeInfo, 576>;

impl<Value: Copy, const N: usize> rt::Destroy for maglev_KnaMap_0a1cf<*mut ValueNode, Value, N> {
    #[inline(always)]
    unsafe fn destroy(this: *mut maglev_KnaMap_0a1cf<*mut ValueNode, Value, N>) {
        maglev_KnaMap_0a1cf::<*mut ValueNode, Value, N>::maglev_dtor_ca7bf(this)
    }
}

pub const kMinKeys: usize = 8 / 2;

pub const kMaxChildren: usize = 8 + 1;

/// With kMinKeys >= 2 (minimum internal branching factor >= 3, or 5 for
/// kMaxKeys = 8), depth 12 supports > 4 * 5^12 (> 9e8) entries, far exceeding
/// any Maglev compilation unit.
pub const kMaxDepth: usize = 12;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct KnaMap_Pool<Key, Value, const kMaxKeys: usize, T, const N: usize = 192> {
    pub zone: *mut Zone,
    pub free_leaves: *mut KnaMap_LeafNode<Key, Value, kMaxKeys, N>,
    pub free_internals: *mut T,
    pub _of: std::marker::PhantomData<(Key, Value)>,
}

pub type KnaMap_i32_i32_4_Pool = KnaMap_Pool<i32, i32, 4, maglev_KnaMap_InternalNode_a30cf<i32, i32>, 32>;

pub type KnaMap_i32_i32_Pool = KnaMap_Pool<i32, i32, 8, maglev_KnaMap_InternalNode_aa5d7<i32, i32>, 64>;

#[cfg(feature = "unittests")]
pub type KnaMap_i32_MockNodeInfo_4_Pool =
    KnaMap_Pool<i32, MockNodeInfo, 4, maglev_KnaMap_InternalNode_a30cf<i32, MockNodeInfo>, 48>;

pub type KnaMap_i32_KnaMap_i32_i32_4_4_Pool =
    KnaMap_Pool<i32, KnaMap_i32_i32_4, 4, maglev_KnaMap_InternalNode_a30cf<i32, KnaMap_i32_i32_4>, 128>;

pub type KnaMap_58f6_Pool =
    KnaMap_Pool<pair<*mut ValueNode, *mut ValueNode>, *mut ValueNode, 8, KnaMap_58f6_InternalNode>;

pub type KnaMap_0f6e_Pool =
    KnaMap_Pool<tuple_ValueNode_ptr_i32, *mut ValueNode, 8, maglev_KnaMap_InternalNode_b717b<tuple_ValueNode_ptr_i32>>;

#[cfg(feature = "unittests")]
pub type KnaMap_u32_MockAvailableExpression_4_Pool =
    KnaMap_Pool<u32, MockAvailableExpression, 4, maglev_KnaMap_InternalNode_a30cf<u32, MockAvailableExpression>, 48>;

pub type KnaMap_u32_AvailableExpression_Pool = KnaMap_Pool<
    u32,
    KnownNodeAspects_AvailableExpression,
    8,
    maglev_KnaMap_InternalNode_aa5d7<u32, KnownNodeAspects_AvailableExpression>,
>;

pub type KnaMap_PropertyKey_959f_Pool = KnaMap_Pool<
    PropertyKey,
    maglev_KnaMap_0a1cf<*mut ValueNode, *mut ValueNode>,
    8,
    KnaMap_PropertyKey_959f_InternalNode,
    256,
>;

pub type KnaMap_ValueNode_ptr_NodeInfo_Pool =
    KnaMap_Pool<*mut ValueNode, NodeInfo, 8, maglev_KnaMap_InternalNode_12389<*mut ValueNode, NodeInfo>, 576>;

pub type KnaMap_ValueNode_ptr_ValueNode_ptr_Pool = KnaMap_Pool<
    *mut ValueNode,
    *mut ValueNode,
    8,
    maglev_KnaMap_InternalNode_12389<*mut ValueNode, *mut ValueNode>,
    128,
>;

impl<Key: Copy, Value: Copy, const kMaxKeys: usize, T: Copy, const N: usize> KnaMap_Pool<Key, Value, kMaxKeys, T, N> {
    #[inline]
    pub unsafe fn new(z: *mut Zone) -> Self {
        Self {
            zone: z,
            free_leaves: std::ptr::null_mut::<KnaMap_LeafNode<Key, Value, kMaxKeys, N>>(),
            free_internals: std::ptr::null_mut::<T>(),
            _of: std::marker::PhantomData,
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct KnaMap_const_iterator<Key, Value, const kMaxKeys: usize, const N: usize, T> {
    pub leaf_: *const KnaMap_LeafNode<Key, Value, kMaxKeys, N>,
    pub idx_: u16,
    pub depth_: u16,
    pub stack_: [KnaMap_const_iterator_StackEntry<Key, Value, kMaxKeys, T>; kMaxDepth],
    pub _of: std::marker::PhantomData<(Key, Value)>,
}

pub type KnaMap_i32_i32_4_const_iterator =
    KnaMap_const_iterator<i32, i32, 4, 32, maglev_KnaMap_InternalNode_a30cf<i32, i32>>;

pub type KnaMap_i32_i32_const_iterator =
    KnaMap_const_iterator<i32, i32, 8, 64, maglev_KnaMap_InternalNode_aa5d7<i32, i32>>;

#[cfg(feature = "unittests")]
pub type KnaMap_i32_MockNodeInfo_4_const_iterator =
    KnaMap_const_iterator<i32, MockNodeInfo, 4, 48, maglev_KnaMap_InternalNode_a30cf<i32, MockNodeInfo>>;

pub type KnaMap_i32_KnaMap_i32_i32_4_4_const_iterator =
    KnaMap_const_iterator<i32, KnaMap_i32_i32_4, 4, 128, maglev_KnaMap_InternalNode_a30cf<i32, KnaMap_i32_i32_4>>;

pub type KnaMap_58f6_const_iterator =
    KnaMap_const_iterator<pair<*mut ValueNode, *mut ValueNode>, *mut ValueNode, 8, 192, KnaMap_58f6_InternalNode>;

pub type KnaMap_0f6e_const_iterator = KnaMap_const_iterator<
    tuple_ValueNode_ptr_i32,
    *mut ValueNode,
    8,
    192,
    maglev_KnaMap_InternalNode_b717b<tuple_ValueNode_ptr_i32>,
>;

#[cfg(feature = "unittests")]
pub type KnaMap_u32_MockAvailableExpression_4_const_iterator = KnaMap_const_iterator<
    u32,
    MockAvailableExpression,
    4,
    48,
    maglev_KnaMap_InternalNode_a30cf<u32, MockAvailableExpression>,
>;

pub type KnaMap_u32_AvailableExpression_const_iterator = KnaMap_const_iterator<
    u32,
    KnownNodeAspects_AvailableExpression,
    8,
    192,
    maglev_KnaMap_InternalNode_aa5d7<u32, KnownNodeAspects_AvailableExpression>,
>;

pub type KnaMap_PropertyKey_959f_const_iterator = KnaMap_const_iterator<
    PropertyKey,
    maglev_KnaMap_0a1cf<*mut ValueNode, *mut ValueNode>,
    8,
    256,
    KnaMap_PropertyKey_959f_InternalNode,
>;

pub type KnaMap_ValueNode_ptr_NodeInfo_const_iterator =
    KnaMap_const_iterator<*mut ValueNode, NodeInfo, 8, 576, maglev_KnaMap_InternalNode_12389<*mut ValueNode, NodeInfo>>;

pub type KnaMap_ValueNode_ptr_ValueNode_ptr_const_iterator = KnaMap_const_iterator<
    *mut ValueNode,
    *mut ValueNode,
    8,
    128,
    maglev_KnaMap_InternalNode_12389<*mut ValueNode, *mut ValueNode>,
>;

impl<Key: Copy, Value: Copy, const kMaxKeys: usize, const N: usize, T: Copy>
    KnaMap_const_iterator<Key, Value, kMaxKeys, N, T>
{
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        (*this).leaf_ = std::ptr::null::<KnaMap_LeafNode<Key, Value, kMaxKeys, N>>();
        (*this).idx_ = 0;
        (*this).depth_ = 0;
    }

    #[inline]
    pub unsafe fn ctor_LeafNode_ptr(this: *mut Self, leaf: *const KnaMap_LeafNode<Key, Value, kMaxKeys, N>, idx: u16) {
        (*this).leaf_ = leaf;
        (*this).idx_ = idx;
        (*this).depth_ = 0;
    }

    #[inline]
    pub unsafe fn op_deref(this: *const Self) -> *const pair<Key, Value> {
        KnaMap_LeafNode::<Key, Value, kMaxKeys, N>::entries_const((*this).leaf_).offset((*this).idx_ as isize)
    }

    #[inline]
    pub unsafe fn op_arrow(this: *const Self) -> *const pair<Key, Value> {
        KnaMap_LeafNode::<Key, Value, kMaxKeys, N>::entries_const((*this).leaf_).offset((*this).idx_ as isize)
    }

    #[inline]
    pub unsafe fn op_eq(this: *const Self, other: *const Self) -> bool {
        (*this).leaf_ == (*other).leaf_ && (*this).idx_ == (*other).idx_
    }

    #[inline]
    pub unsafe fn op_ne(this: *const Self, other: *const Self) -> bool { !Self::op_eq(this, other) }

    #[inline]
    pub unsafe fn CurrentLeaf(this: *const Self) -> *const KnaMap_LeafNode<Key, Value, kMaxKeys, N> { (*this).leaf_ }

    #[inline]
    pub unsafe fn CurrentIndex(this: *const Self) -> u16 { (*this).idx_ }
}

impl<Key: Copy, Value: Copy, const N: usize>
    KnaMap_const_iterator<Key, Value, 4, N, maglev_KnaMap_InternalNode_a30cf<Key, Value>>
{
    #[inline]
    pub unsafe fn maglev_ctor_TreeNodeBase_ptr_5f409(this: *mut Self, root: *const KnaMap_TreeNodeBase<Key, Value, 4>) {
        (*this).leaf_ = std::ptr::null::<KnaMap_LeafNode<Key, Value, 4, N>>();
        (*this).idx_ = 0;
        (*this).depth_ = 0;
        if root.is_null() {
            return;
        }
        Self::maglev_DescendToLeftmost_TreeNodeBase_ptr_65a33(this, root);
    }

    #[inline]
    pub unsafe fn maglev_op_inc_12c3b(this: *mut Self) -> *mut Self {
        (*this).idx_ = (*this).idx_.wrapping_add(1);
        if (*this).idx_ < (*(*this).leaf_).base.num_keys {
            return this;
        }
        Self::maglev_AdvanceToNextLeaf_8ba05(this);
        this
    }

    #[inline]
    pub unsafe fn maglev_SkipCurrentLeaf_a061f(this: *mut Self) { Self::maglev_AdvanceToNextLeaf_8ba05(this); }

    #[inline]
    pub unsafe fn maglev_DescendToLeftmost_TreeNodeBase_ptr_65a33(
        this: *mut Self,
        mut curr: *const KnaMap_TreeNodeBase<Key, Value, 4>,
    ) {
        while !(*curr).is_leaf {
            let internal = curr as *const maglev_KnaMap_InternalNode_a30cf<Key, Value>;
            *(&raw mut (*this).stack_
                as *mut KnaMap_const_iterator_StackEntry<
                    Key,
                    Value,
                    4,
                    maglev_KnaMap_InternalNode_a30cf<Key, Value>,
                >)
                .offset({
                    let v_1 = (*this).depth_;
                    (*this).depth_ = v_1.wrapping_add(1);
                    v_1
                } as isize) =
                KnaMap_const_iterator_StackEntry::<Key, Value, 4, maglev_KnaMap_InternalNode_a30cf<Key, Value>> {
                    node: internal,
                    child_idx: 0,
                    _of: std::marker::PhantomData,
                };
            curr = (*internal).children[0];
        }
        (*this).leaf_ = curr as *const KnaMap_LeafNode<Key, Value, 4, N>;
        (*this).idx_ = 0;
    }

    #[inline]
    pub unsafe fn maglev_AdvanceToNextLeaf_8ba05(this: *mut Self) {
        while (*this).depth_ > 0 {
            let top = (&raw mut (*this).stack_
                as *mut KnaMap_const_iterator_StackEntry<Key, Value, 4, maglev_KnaMap_InternalNode_a30cf<Key, Value>>)
                .offset(((*this).depth_ as i32).wrapping_sub(1) as isize);
            (*top).child_idx = (*top).child_idx.wrapping_add(1);
            if (*top).child_idx <= (*(*top).node).base.num_keys {
                Self::maglev_DescendToLeftmost_TreeNodeBase_ptr_65a33(
                    this,
                    *(&raw const (*(*top).node).children as *const *mut KnaMap_TreeNodeBase<Key, Value, 4>)
                        .offset((*top).child_idx as isize),
                );
                return;
            }
            (*this).depth_ = (*this).depth_.wrapping_sub(1);
        }
        (*this).leaf_ = std::ptr::null::<KnaMap_LeafNode<Key, Value, 4, N>>();
        (*this).idx_ = 0;
    }
}

impl<Key: Copy, Value: Copy, const N: usize>
    KnaMap_const_iterator<Key, Value, 8, N, maglev_KnaMap_InternalNode_aa5d7<Key, Value>>
{
    #[inline]
    pub unsafe fn maglev_ctor_TreeNodeBase_ptr_b85ed(this: *mut Self, root: *const KnaMap_TreeNodeBase<Key, Value>) {
        (*this).leaf_ = std::ptr::null::<KnaMap_LeafNode<Key, Value, 8, N>>();
        (*this).idx_ = 0;
        (*this).depth_ = 0;
        if root.is_null() {
            return;
        }
        Self::maglev_DescendToLeftmost_TreeNodeBase_ptr_3e575(this, root);
    }

    #[inline]
    pub unsafe fn maglev_op_inc_d4afb(this: *mut Self) -> *mut Self {
        (*this).idx_ = (*this).idx_.wrapping_add(1);
        if (*this).idx_ < (*(*this).leaf_).base.num_keys {
            return this;
        }
        Self::maglev_AdvanceToNextLeaf_94bd3(this);
        this
    }

    #[inline]
    pub unsafe fn maglev_SkipCurrentLeaf_d4d0f(this: *mut Self) { Self::maglev_AdvanceToNextLeaf_94bd3(this); }

    #[inline]
    pub unsafe fn maglev_DescendToLeftmost_TreeNodeBase_ptr_3e575(
        this: *mut Self,
        mut curr: *const KnaMap_TreeNodeBase<Key, Value>,
    ) {
        while !(*curr).is_leaf {
            let internal = curr as *const maglev_KnaMap_InternalNode_aa5d7<Key, Value>;
            *(&raw mut (*this).stack_
                as *mut KnaMap_const_iterator_StackEntry<
                    Key,
                    Value,
                    8,
                    maglev_KnaMap_InternalNode_aa5d7<Key, Value>,
                >)
                .offset({
                    let v_1 = (*this).depth_;
                    (*this).depth_ = v_1.wrapping_add(1);
                    v_1
                } as isize) =
                KnaMap_const_iterator_StackEntry::<Key, Value, 8, maglev_KnaMap_InternalNode_aa5d7<Key, Value>> {
                    node: internal,
                    child_idx: 0,
                    _of: std::marker::PhantomData,
                };
            curr = (*internal).children[0];
        }
        (*this).leaf_ = curr as *const KnaMap_LeafNode<Key, Value, 8, N>;
        (*this).idx_ = 0;
    }

    #[inline]
    pub unsafe fn maglev_AdvanceToNextLeaf_94bd3(this: *mut Self) {
        while (*this).depth_ > 0 {
            let top = (&raw mut (*this).stack_
                as *mut KnaMap_const_iterator_StackEntry<Key, Value, 8, maglev_KnaMap_InternalNode_aa5d7<Key, Value>>)
                .offset(((*this).depth_ as i32).wrapping_sub(1) as isize);
            (*top).child_idx = (*top).child_idx.wrapping_add(1);
            if (*top).child_idx <= (*(*top).node).base.num_keys {
                Self::maglev_DescendToLeftmost_TreeNodeBase_ptr_3e575(
                    this,
                    *(&raw const (*(*top).node).children as *const *mut KnaMap_TreeNodeBase<Key, Value>)
                        .offset((*top).child_idx as isize),
                );
                return;
            }
            (*this).depth_ = (*this).depth_.wrapping_sub(1);
        }
        (*this).leaf_ = std::ptr::null::<KnaMap_LeafNode<Key, Value, 8, N>>();
        (*this).idx_ = 0;
    }
}

impl<Key: Copy> KnaMap_const_iterator<Key, *mut ValueNode, 8, 192, maglev_KnaMap_InternalNode_b717b<Key>> {
    #[inline]
    pub unsafe fn maglev_ctor_TreeNodeBase_ptr_a5fd1(
        this: *mut Self,
        root: *const KnaMap_TreeNodeBase<Key, *mut ValueNode>,
    ) {
        (*this).leaf_ = std::ptr::null::<KnaMap_LeafNode<Key, *mut ValueNode>>();
        (*this).idx_ = 0;
        (*this).depth_ = 0;
        if root.is_null() {
            return;
        }
        Self::maglev_DescendToLeftmost_TreeNodeBase_ptr_073f3(this, root);
    }

    #[inline]
    pub unsafe fn maglev_op_inc_3243d(this: *mut Self) -> *mut Self {
        (*this).idx_ = (*this).idx_.wrapping_add(1);
        if (*this).idx_ < (*(*this).leaf_).base.num_keys {
            return this;
        }
        Self::maglev_AdvanceToNextLeaf_a1d09(this);
        this
    }

    #[inline]
    pub unsafe fn maglev_SkipCurrentLeaf_88027(this: *mut Self) { Self::maglev_AdvanceToNextLeaf_a1d09(this); }

    #[inline]
    pub unsafe fn maglev_DescendToLeftmost_TreeNodeBase_ptr_073f3(
        this: *mut Self,
        mut curr: *const KnaMap_TreeNodeBase<Key, *mut ValueNode>,
    ) {
        while !(*curr).is_leaf {
            let internal = curr as *const maglev_KnaMap_InternalNode_b717b<Key>;
            *(&raw mut (*this).stack_
                as *mut KnaMap_const_iterator_StackEntry<
                    Key,
                    *mut ValueNode,
                    8,
                    maglev_KnaMap_InternalNode_b717b<Key>,
                >)
                .offset({
                    let v_1 = (*this).depth_;
                    (*this).depth_ = v_1.wrapping_add(1);
                    v_1
                } as isize) =
                KnaMap_const_iterator_StackEntry::<Key, *mut ValueNode, 8, maglev_KnaMap_InternalNode_b717b<Key>> {
                    node: internal,
                    child_idx: 0,
                    _of: std::marker::PhantomData,
                };
            curr = (*internal).children[0];
        }
        (*this).leaf_ = curr as *const KnaMap_LeafNode<Key, *mut ValueNode>;
        (*this).idx_ = 0;
    }

    #[inline]
    pub unsafe fn maglev_AdvanceToNextLeaf_a1d09(this: *mut Self) {
        while (*this).depth_ > 0 {
            let top = (&raw mut (*this).stack_
                as *mut KnaMap_const_iterator_StackEntry<
                    Key,
                    *mut ValueNode,
                    8,
                    maglev_KnaMap_InternalNode_b717b<Key>,
                >)
                .offset(((*this).depth_ as i32).wrapping_sub(1) as isize);
            (*top).child_idx = (*top).child_idx.wrapping_add(1);
            if (*top).child_idx <= (*(*top).node).base.num_keys {
                Self::maglev_DescendToLeftmost_TreeNodeBase_ptr_073f3(
                    this,
                    *(&raw const (*(*top).node).children as *const *mut KnaMap_TreeNodeBase<Key, *mut ValueNode>)
                        .offset((*top).child_idx as isize),
                );
                return;
            }
            (*this).depth_ = (*this).depth_.wrapping_sub(1);
        }
        (*this).leaf_ = std::ptr::null::<KnaMap_LeafNode<Key, *mut ValueNode>>();
        (*this).idx_ = 0;
    }
}

impl<Key: Copy, Value: Copy, const N: usize>
    KnaMap_const_iterator<Key, Value, 8, N, maglev_KnaMap_InternalNode_12389<Key, Value>>
{
    #[inline]
    pub unsafe fn maglev_ctor_TreeNodeBase_ptr_c5d3b(this: *mut Self, root: *const KnaMap_TreeNodeBase<Key, Value>) {
        (*this).leaf_ = std::ptr::null::<KnaMap_LeafNode<Key, Value, 8, N>>();
        (*this).idx_ = 0;
        (*this).depth_ = 0;
        if root.is_null() {
            return;
        }
        Self::maglev_DescendToLeftmost_TreeNodeBase_ptr_87059(this, root);
    }

    #[inline]
    pub unsafe fn maglev_op_inc_c8a69(this: *mut Self) -> *mut Self {
        (*this).idx_ = (*this).idx_.wrapping_add(1);
        if (*this).idx_ < (*(*this).leaf_).base.num_keys {
            return this;
        }
        Self::maglev_AdvanceToNextLeaf_58509(this);
        this
    }

    #[inline]
    pub unsafe fn maglev_SkipCurrentLeaf_5b805(this: *mut Self) { Self::maglev_AdvanceToNextLeaf_58509(this); }

    #[inline]
    pub unsafe fn maglev_DescendToLeftmost_TreeNodeBase_ptr_87059(
        this: *mut Self,
        mut curr: *const KnaMap_TreeNodeBase<Key, Value>,
    ) {
        while !(*curr).is_leaf {
            let internal = curr as *const maglev_KnaMap_InternalNode_12389<Key, Value>;
            *(&raw mut (*this).stack_
                as *mut KnaMap_const_iterator_StackEntry<
                    Key,
                    Value,
                    8,
                    maglev_KnaMap_InternalNode_12389<Key, Value>,
                >)
                .offset({
                    let v_1 = (*this).depth_;
                    (*this).depth_ = v_1.wrapping_add(1);
                    v_1
                } as isize) =
                KnaMap_const_iterator_StackEntry::<Key, Value, 8, maglev_KnaMap_InternalNode_12389<Key, Value>> {
                    node: internal,
                    child_idx: 0,
                    _of: std::marker::PhantomData,
                };
            curr = (*internal).children[0];
        }
        (*this).leaf_ = curr as *const KnaMap_LeafNode<Key, Value, 8, N>;
        (*this).idx_ = 0;
    }

    #[inline]
    pub unsafe fn maglev_AdvanceToNextLeaf_58509(this: *mut Self) {
        while (*this).depth_ > 0 {
            let top = (&raw mut (*this).stack_
                as *mut KnaMap_const_iterator_StackEntry<Key, Value, 8, maglev_KnaMap_InternalNode_12389<Key, Value>>)
                .offset(((*this).depth_ as i32).wrapping_sub(1) as isize);
            (*top).child_idx = (*top).child_idx.wrapping_add(1);
            if (*top).child_idx <= (*(*top).node).base.num_keys {
                Self::maglev_DescendToLeftmost_TreeNodeBase_ptr_87059(
                    this,
                    *(&raw const (*(*top).node).children as *const *mut KnaMap_TreeNodeBase<Key, Value>)
                        .offset((*top).child_idx as isize),
                );
                return;
            }
            (*this).depth_ = (*this).depth_.wrapping_sub(1);
        }
        (*this).leaf_ = std::ptr::null::<KnaMap_LeafNode<Key, Value, 8, N>>();
        (*this).idx_ = 0;
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct KnaMap_const_iterator_StackEntry<Key, Value, const kMaxKeys: usize, T> {
    pub node: *const T,
    pub child_idx: u16,
    pub _of: std::marker::PhantomData<(Key, Value)>,
}

pub type KnaMap_i32_i32_4_const_iterator_StackEntry =
    KnaMap_const_iterator_StackEntry<i32, i32, 4, maglev_KnaMap_InternalNode_a30cf<i32, i32>>;

pub type KnaMap_i32_i32_const_iterator_StackEntry =
    KnaMap_const_iterator_StackEntry<i32, i32, 8, maglev_KnaMap_InternalNode_aa5d7<i32, i32>>;

#[cfg(feature = "unittests")]
pub type KnaMap_i32_MockNodeInfo_4_const_iterator_StackEntry =
    KnaMap_const_iterator_StackEntry<i32, MockNodeInfo, 4, maglev_KnaMap_InternalNode_a30cf<i32, MockNodeInfo>>;

pub type KnaMap_i32_KnaMap_i32_i32_4_4_const_iterator_StackEntry =
    KnaMap_const_iterator_StackEntry<i32, KnaMap_i32_i32_4, 4, maglev_KnaMap_InternalNode_a30cf<i32, KnaMap_i32_i32_4>>;

pub type KnaMap_58f6_const_iterator_StackEntry =
    KnaMap_const_iterator_StackEntry<pair<*mut ValueNode, *mut ValueNode>, *mut ValueNode, 8, KnaMap_58f6_InternalNode>;

pub type KnaMap_0f6e_const_iterator_StackEntry = KnaMap_const_iterator_StackEntry<
    tuple_ValueNode_ptr_i32,
    *mut ValueNode,
    8,
    maglev_KnaMap_InternalNode_b717b<tuple_ValueNode_ptr_i32>,
>;

#[cfg(feature = "unittests")]
pub type KnaMap_u32_MockAvailableExpression_4_const_iterator_StackEntry = KnaMap_const_iterator_StackEntry<
    u32,
    MockAvailableExpression,
    4,
    maglev_KnaMap_InternalNode_a30cf<u32, MockAvailableExpression>,
>;

pub type KnaMap_u32_AvailableExpression_const_iterator_StackEntry = KnaMap_const_iterator_StackEntry<
    u32,
    KnownNodeAspects_AvailableExpression,
    8,
    maglev_KnaMap_InternalNode_aa5d7<u32, KnownNodeAspects_AvailableExpression>,
>;

pub type KnaMap_PropertyKey_959f_const_iterator_StackEntry = KnaMap_const_iterator_StackEntry<
    PropertyKey,
    maglev_KnaMap_0a1cf<*mut ValueNode, *mut ValueNode>,
    8,
    KnaMap_PropertyKey_959f_InternalNode,
>;

pub type KnaMap_ValueNode_ptr_NodeInfo_const_iterator_StackEntry = KnaMap_const_iterator_StackEntry<
    *mut ValueNode,
    NodeInfo,
    8,
    maglev_KnaMap_InternalNode_12389<*mut ValueNode, NodeInfo>,
>;

pub type KnaMap_ValueNode_ptr_ValueNode_ptr_const_iterator_StackEntry = KnaMap_const_iterator_StackEntry<
    *mut ValueNode,
    *mut ValueNode,
    8,
    maglev_KnaMap_InternalNode_12389<*mut ValueNode, *mut ValueNode>,
>;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct KnaMap_iterator<Key, Value, const kMaxKeys: usize = 8> {
    pub ptr_: *mut pair<Key, Value>,
}

pub type KnaMap_i32_i32_4_iterator = KnaMap_iterator<i32, i32, 4>;

pub type KnaMap_i32_KnaMap_i32_i32_4_4_iterator = KnaMap_iterator<i32, KnaMap_i32_i32_4, 4>;

pub type KnaMap_58f6_iterator = KnaMap_iterator<pair<*mut ValueNode, *mut ValueNode>, *mut ValueNode>;

pub type KnaMap_PropertyKey_959f_iterator =
    KnaMap_iterator<PropertyKey, maglev_KnaMap_0a1cf<*mut ValueNode, *mut ValueNode>>;

impl<Key: Copy, Value: Copy, const kMaxKeys: usize> KnaMap_iterator<Key, Value, kMaxKeys> {
    #[inline]
    pub unsafe fn new(ptr: *mut pair<Key, Value>) -> Self { Self { ptr_: ptr } }

    #[inline]
    pub unsafe fn op_arrow(self) -> *mut pair<Key, Value> { self.ptr_ }

    #[inline]
    pub unsafe fn op_eq<const N: usize, T: Copy>(
        self,
        other: *const KnaMap_const_iterator<Key, Value, kMaxKeys, N, T>,
    ) -> bool {
        self.ptr_ as *const pair<Key, Value>
            == if !KnaMap_const_iterator::<Key, Value, kMaxKeys, N, T>::CurrentLeaf(other).is_null() {
                KnaMap_const_iterator::<Key, Value, kMaxKeys, N, T>::op_deref(other)
            } else {
                std::ptr::null::<pair<Key, Value>>()
            }
    }

    #[inline]
    pub unsafe fn op_ne<const N: usize, T: Copy>(
        self,
        other: *const KnaMap_const_iterator<Key, Value, kMaxKeys, N, T>,
    ) -> bool {
        !self.op_eq::<N, T>(other)
    }
}

impl<Key: Copy, Value: Copy, const N: usize> maglev_KnaMap_a6f8b<Key, Value, N> {
    #[inline]
    pub unsafe fn new_Pool_ptr(
        pool: *mut KnaMap_Pool<Key, Value, 4, maglev_KnaMap_InternalNode_a30cf<Key, Value>, N>,
    ) -> Self {
        Self {
            root_: std::ptr::null_mut::<KnaMap_TreeNodeBase<Key, Value, 4>>(),
            pool_: pool,
            size_: 0,
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn new(other: *const Self) -> Self {
        let this =
            Self { root_: (*other).root_, pool_: (*other).pool_, size_: (*other).size_, _of: std::marker::PhantomData };
        Self::AddRef(this.root_);
        this
    }

    #[inline]
    pub unsafe fn maglev_dtor_0c18b(this: *mut Self) {
        Self::maglev_Release_TreeNodeBase_ptr_0c62f(this, (*this).root_);
    }

    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { (*this).size_ as usize }

    #[inline]
    pub unsafe fn maglev_clear_a8609(this: *mut Self) {
        Self::maglev_Release_TreeNodeBase_ptr_0c62f(this, (*this).root_);
        (*this).root_ = std::ptr::null_mut::<KnaMap_TreeNodeBase<Key, Value, 4>>();
        (*this).size_ = 0;
    }

    #[inline]
    pub unsafe fn begin(
        this: *const Self,
    ) -> KnaMap_const_iterator<Key, Value, 4, N, maglev_KnaMap_InternalNode_a30cf<Key, Value>> {
        rt::local!(v_1, KnaMap_const_iterator<Key, Value, 4, N, maglev_KnaMap_InternalNode_a30cf<Key, Value>>);
        KnaMap_const_iterator::<Key, Value, 4, N, maglev_KnaMap_InternalNode_a30cf<Key, Value>>::maglev_ctor_TreeNodeBase_ptr_5f409(v_1, (*this).root_);
        *v_1
    }

    #[inline]
    pub unsafe fn end(
        this: *const Self,
    ) -> KnaMap_const_iterator<Key, Value, 4, N, maglev_KnaMap_InternalNode_a30cf<Key, Value>> {
        rt::local!(v_1, KnaMap_const_iterator<Key, Value, 4, N, maglev_KnaMap_InternalNode_a30cf<Key, Value>>);
        KnaMap_const_iterator::<Key, Value, 4, N, maglev_KnaMap_InternalNode_a30cf<Key, Value>>::ctor(v_1);
        *v_1
    }

    #[inline]
    pub unsafe fn IsSharedWith(this: *const Self, other: *const Self) -> bool { (*this).root_ == (*other).root_ }

    #[inline]
    pub unsafe fn SetKey(node: *mut maglev_KnaMap_InternalNode_a30cf<Key, Value>, i: usize, k: Key) {
        rt::new_at(maglev_KnaMap_InternalNode_a30cf::<Key, Value>::keys(node).add(i), k);
    }

    #[inline]
    pub unsafe fn MinKey(mut node: *const KnaMap_TreeNodeBase<Key, Value, 4>) -> *const Key {
        while !(*node).is_leaf {
            node = (*(node as *const maglev_KnaMap_InternalNode_a30cf<Key, Value>)).children[0];
        }
        KnaMap_LeafNode::<Key, Value, 4, N>::key(node as *const KnaMap_LeafNode<Key, Value, 4, N>, 0)
    }

    #[inline]
    pub unsafe fn AllocLeaf(this: *mut Self) -> *mut KnaMap_LeafNode<Key, Value, 4, N> {
        let node: *mut KnaMap_LeafNode<Key, Value, 4, N>;
        if !(*(*this).pool_).free_leaves.is_null() {
            node = (*(*this).pool_).free_leaves;
            (*(*this).pool_).free_leaves = *(*node).next_free();
        } else {
            node = Zone::Allocate((*(*this).pool_).zone, size_of::<KnaMap_LeafNode<Key, Value, 4, N>>())
                as *mut KnaMap_LeafNode<Key, Value, 4, N>;
        }
        (*node).base.ref_count = 1;
        (*node).base.num_keys = 0;
        (*node).base.is_leaf = true;
        node
    }

    #[inline]
    pub unsafe fn AllocInternal(this: *mut Self) -> *mut maglev_KnaMap_InternalNode_a30cf<Key, Value> {
        let node: *mut maglev_KnaMap_InternalNode_a30cf<Key, Value>;
        if !(*(*this).pool_).free_internals.is_null() {
            node = (*(*this).pool_).free_internals;
            (*(*this).pool_).free_internals = *(*node).next_free();
        } else {
            node = Zone::Allocate((*(*this).pool_).zone, size_of::<maglev_KnaMap_InternalNode_a30cf<Key, Value>>())
                as *mut maglev_KnaMap_InternalNode_a30cf<Key, Value>;
        }
        (*node).base.ref_count = 1;
        (*node).base.num_keys = 0;
        (*node).base.is_leaf = false;
        node
    }

    #[inline]
    pub unsafe fn AddRef(node: *mut KnaMap_TreeNodeBase<Key, Value, 4>) {
        if !node.is_null() {
            (*node).ref_count = (*node).ref_count.wrapping_add(1);
        }
    }

    #[inline]
    pub unsafe fn maglev_Release_TreeNodeBase_ptr_0c62f(
        this: *mut Self,
        node: *mut KnaMap_TreeNodeBase<Key, Value, 4>,
    ) {
        if node.is_null() {
            return;
        }
        (*node).ref_count = (*node).ref_count.wrapping_sub(1);
        if (*node).ref_count > 0 {
            return;
        }
        if (*node).is_leaf {
            let leaf = node as *mut KnaMap_LeafNode<Key, Value, 4, N>;
            *(*leaf).next_free() = (*(*this).pool_).free_leaves;
            (*(*this).pool_).free_leaves = leaf;
        } else {
            let internal = node as *mut maglev_KnaMap_InternalNode_a30cf<Key, Value>;
            let mut i: usize = 0;
            let n = (*internal).base.num_keys as usize;
            while i <= n {
                Self::maglev_Release_TreeNodeBase_ptr_0c62f(
                    this,
                    *(&raw mut (*internal).children as *mut *mut KnaMap_TreeNodeBase<Key, Value, 4>).add(i),
                );
                i = i.wrapping_add(1);
            }
            *(*internal).next_free() = (*(*this).pool_).free_internals;
            (*(*this).pool_).free_internals = internal;
        }
    }

    #[inline]
    pub unsafe fn maglev_UnshareLeaf_LeafNode_ptr_63c31(
        this: *mut Self,
        old_leaf: *mut KnaMap_LeafNode<Key, Value, 4, N>,
    ) -> *mut KnaMap_LeafNode<Key, Value, 4, N> {
        let new_leaf = Self::AllocLeaf(this);
        let count = (*old_leaf).base.num_keys as usize;
        (*new_leaf).base.num_keys = count as u16;
        let src = KnaMap_LeafNode::<Key, Value, 4, N>::entries(old_leaf) as *const pair<Key, Value>;
        let dst = KnaMap_LeafNode::<Key, Value, 4, N>::entries(new_leaf);
        for i in 0..count {
            rt::new_at(dst.add(i), *src.add(i));
        }
        (*old_leaf).base.ref_count = (*old_leaf).base.ref_count.wrapping_sub(1);
        new_leaf
    }

    #[inline]
    pub unsafe fn UnshareInternal(
        this: *mut Self,
        old_internal: *mut maglev_KnaMap_InternalNode_a30cf<Key, Value>,
    ) -> *mut maglev_KnaMap_InternalNode_a30cf<Key, Value> {
        let new_internal = Self::AllocInternal(this);
        let count = (*old_internal).base.num_keys as usize;
        (*new_internal).base.num_keys = count as u16;
        let src_keys = maglev_KnaMap_InternalNode_a30cf::<Key, Value>::keys(old_internal) as *const Key;
        for i in 0..count {
            Self::SetKey(new_internal, i, *src_keys.add(i));
        }
        let mut i: usize = 0;
        while i <= count {
            let child = *(&raw mut (*old_internal).children as *mut *mut KnaMap_TreeNodeBase<Key, Value, 4>).add(i);
            Self::AddRef(child);
            *(&raw mut (*new_internal).children as *mut *mut KnaMap_TreeNodeBase<Key, Value, 4>).add(i) = child;
            i = i.wrapping_add(1);
        }
        (*old_internal).base.ref_count = (*old_internal).base.ref_count.wrapping_sub(1);
        new_internal
    }

    #[inline]
    pub unsafe fn maglev_UnsharePathToLeaf_PathEntry_ptr_usize_LeafNode_ptr_bced5(
        this: *mut Self,
        path: *mut KnaMap_PathEntry<Key, Value, 4, maglev_KnaMap_InternalNode_a30cf<Key, Value>>,
        depth: usize,
        mut leaf: *mut KnaMap_LeafNode<Key, Value, 4, N>,
    ) -> *mut KnaMap_LeafNode<Key, Value, 4, N> {
        if depth == 0 {
            if (*leaf).base.ref_count > 1 {
                leaf = Self::maglev_UnshareLeaf_LeafNode_ptr_63c31(this, leaf);
                (*this).root_ = leaf as *mut KnaMap_TreeNodeBase<Key, Value, 4>;
            }
            return leaf;
        }
        if (*(*path.add(0)).parent).base.ref_count > 1 {
            (*path.add(0)).parent = Self::UnshareInternal(this, (*path.add(0)).parent);
            (*this).root_ = (*path.add(0)).parent as *mut KnaMap_TreeNodeBase<Key, Value, 4>;
        }
        for d in 1..depth {
            if (*(*path.add(d)).parent).base.ref_count > 1 {
                (*path.add(d)).parent = Self::UnshareInternal(this, (*path.add(d)).parent);
                *(&raw mut (*(*path.add(d.wrapping_sub(1))).parent).children
                    as *mut *mut KnaMap_TreeNodeBase<Key, Value, 4>)
                    .offset((*path.add(d.wrapping_sub(1))).child_idx as isize) =
                    (*path.add(d)).parent as *mut KnaMap_TreeNodeBase<Key, Value, 4>;
            }
        }
        if (*leaf).base.ref_count > 1 {
            leaf = Self::maglev_UnshareLeaf_LeafNode_ptr_63c31(this, leaf);
            *(&raw mut (*(*path.add(depth.wrapping_sub(1))).parent).children
                as *mut *mut KnaMap_TreeNodeBase<Key, Value, 4>)
                .offset((*path.add(depth.wrapping_sub(1))).child_idx as isize) =
                leaf as *mut KnaMap_TreeNodeBase<Key, Value, 4>;
        }
        leaf
    }

    #[inline]
    pub unsafe fn CollectLeaves(
        node: *mut KnaMap_TreeNodeBase<Key, Value, 4>,
        out: *mut base_SmallVector_fb147<*mut KnaMap_LeafNode<Key, Value, 4, N>, 64, 512>,
    ) {
        if (*node).is_leaf {
            base_SmallVector_fb147::<*mut KnaMap_LeafNode<Key, Value, 4, N>, 64, 512>::push_back(
                out,
                node as *mut KnaMap_LeafNode<Key, Value, 4, N>,
            );
            return;
        }
        let internal = node as *mut maglev_KnaMap_InternalNode_a30cf<Key, Value>;
        let mut i: usize = 0;
        let n = (*internal).base.num_keys as usize;
        while i <= n {
            Self::CollectLeaves(
                *(&raw mut (*internal).children as *mut *mut KnaMap_TreeNodeBase<Key, Value, 4>).add(i),
                out,
            );
            i = i.wrapping_add(1);
        }
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn maglev_AppendOrCoalesceLeaf_SmallVector_LeafNode_ptr_64_ref_LeafNode_ptr_65e15(
        this: *mut Self,
        out_leaves: *mut base_SmallVector_fb147<*mut KnaMap_LeafNode<Key, Value, 4, N>, 64, 512>,
        mut leaf: *mut KnaMap_LeafNode<Key, Value, 4, N>,
    ) {
        if base_SmallVector_fb147::<*mut KnaMap_LeafNode<Key, Value, 4, N>, 64, 512>::empty(out_leaves) {
            base_SmallVector_fb147::<*mut KnaMap_LeafNode<Key, Value, 4, N>, 64, 512>::push_back(out_leaves, leaf);
            return;
        }
        let mut prev = *base_SmallVector_fb147::<*mut KnaMap_LeafNode<Key, Value, 4, N>, 64, 512>::back(out_leaves);
        if (*prev).base.num_keys as usize >= crate::test_::unittests::copies::src::maglev::maglev_kna_map::kMinKeys
            && (*leaf).base.num_keys as usize >= crate::test_::unittests::copies::src::maglev::maglev_kna_map::kMinKeys
        {
            base_SmallVector_fb147::<*mut KnaMap_LeafNode<Key, Value, 4, N>, 64, 512>::push_back(out_leaves, leaf);
            return;
        }
        if (*prev).base.ref_count > 1 {
            prev = Self::maglev_UnshareLeaf_LeafNode_ptr_63c31(this, prev);
            *base_SmallVector_fb147::<*mut KnaMap_LeafNode<Key, Value, 4, N>, 64, 512>::back(out_leaves) = prev;
        }
        let prev_count = (*prev).base.num_keys as usize;
        let leaf_count = (*leaf).base.num_keys as usize;
        let total = prev_count.wrapping_add(leaf_count);
        let prev_entries = KnaMap_LeafNode::<Key, Value, 4, N>::entries(prev);
        if total <= 4 {
            if (*leaf).base.ref_count == 1 {
                let leaf_entries = KnaMap_LeafNode::<Key, Value, 4, N>::entries(leaf);
                for i in 0..leaf_count {
                    rt::new_at(prev_entries.add(prev_count.wrapping_add(i)), *leaf_entries.add(i));
                }
            } else {
                let leaf_entries = KnaMap_LeafNode::<Key, Value, 4, N>::entries(leaf) as *const pair<Key, Value>;
                for i in 0..leaf_count {
                    rt::new_at(prev_entries.add(prev_count.wrapping_add(i)), *leaf_entries.add(i));
                }
            }
            (*prev).base.num_keys = total as u16;
            Self::maglev_Release_TreeNodeBase_ptr_0c62f(this, leaf as *mut KnaMap_TreeNodeBase<Key, Value, 4>);
            return;
        }
        if (*leaf).base.ref_count > 1 {
            leaf = Self::maglev_UnshareLeaf_LeafNode_ptr_63c31(this, leaf);
        }
        let leaf_entries = KnaMap_LeafNode::<Key, Value, 4, N>::entries(leaf);
        let target_prev = total / 2;
        if prev_count < target_prev {
            let move_count = target_prev.wrapping_sub(prev_count);
            for i in 0..move_count {
                rt::new_at(prev_entries.add(prev_count.wrapping_add(i)), *leaf_entries.add(i));
            }
            for i in 0..leaf_count.wrapping_sub(move_count) {
                pair::<Key, Value>::__Cr_op_assign_T_a1b69(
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
                let dst_idx = i.wrapping_sub(1);
                let src_idx = dst_idx.wrapping_sub(move_count);
                if dst_idx >= leaf_count {
                    rt::new_at(leaf_entries.add(dst_idx), *leaf_entries.add(src_idx));
                } else {
                    pair::<Key, Value>::__Cr_op_assign_T_a1b69(leaf_entries.add(dst_idx), leaf_entries.add(src_idx));
                }
                i = i.wrapping_sub(1);
            }
            for i in 0..move_count {
                if i >= leaf_count {
                    rt::new_at(leaf_entries.add(i), *prev_entries.add(target_prev.wrapping_add(i)));
                } else {
                    pair::<Key, Value>::__Cr_op_assign_T_a1b69(
                        leaf_entries.add(i),
                        prev_entries.add(target_prev.wrapping_add(i)),
                    );
                }
            }
            (*prev).base.num_keys = target_prev as u16;
            (*leaf).base.num_keys = leaf_count.wrapping_add(move_count) as u16;
        }
        base_SmallVector_fb147::<*mut KnaMap_LeafNode<Key, Value, 4, N>, 64, 512>::push_back(out_leaves, leaf);
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn BuildTreeFromLeaves(
        this: *mut Self,
        leaves: *mut base_SmallVector_fb147<*mut KnaMap_LeafNode<Key, Value, 4, N>, 64, 512>,
        total_size: usize,
    ) where
        base_SmallVector_fb147<*mut KnaMap_TreeNodeBase<Key, Value, 4>, 64, 512>: rt::Destroy,
    {
        if base_SmallVector_fb147::<*mut KnaMap_LeafNode<Key, Value, 4, N>, 64, 512>::empty(leaves) {
            (*this).root_ = std::ptr::null_mut::<KnaMap_TreeNodeBase<Key, Value, 4>>();
            (*this).size_ = 0;
            return;
        }
        (*this).size_ = total_size as u32;
        if base_SmallVector_fb147::<*mut KnaMap_LeafNode<Key, Value, 4, N>, 64, 512>::size(leaves) == 1 {
            (*this).root_ =
                *base_SmallVector_fb147::<*mut KnaMap_LeafNode<Key, Value, 4, N>, 64, 512>::op_index(leaves, 0)
                    as *mut KnaMap_TreeNodeBase<Key, Value, 4>;
            return;
        }
        rt::local!(current_level, base_SmallVector_fb147<*mut KnaMap_TreeNodeBase<Key, Value, 4>, 64, 512>);
        base_SmallVector_fb147::<*mut KnaMap_TreeNodeBase<Key, Value, 4>, 64, 512>::ctor::<{ base_kInlineSize_092cb }>(
            current_level,
        );
        let _current_level = rt::guard(current_level);
        base_SmallVector_fb147::<*mut KnaMap_TreeNodeBase<Key, Value, 4>, 64, 512>::base_reserve_usize_1a041(
            current_level,
            base_SmallVector_fb147::<*mut KnaMap_LeafNode<Key, Value, 4, N>, 64, 512>::size(leaves),
        );
        for l in rt::values(
            base_SmallVector_fb147::<*mut KnaMap_LeafNode<Key, Value, 4, N>, 64, 512>::begin(leaves),
            base_SmallVector_fb147::<*mut KnaMap_LeafNode<Key, Value, 4, N>, 64, 512>::end(leaves),
        ) {
            base_SmallVector_fb147::<*mut KnaMap_TreeNodeBase<Key, Value, 4>, 64, 512>::push_back(
                current_level,
                l as *mut KnaMap_TreeNodeBase<Key, Value, 4>,
            );
        }
        while base_SmallVector_fb147::<*mut KnaMap_TreeNodeBase<Key, Value, 4>, 64, 512>::size(current_level) > 1 {
            rt::local!(next_level, base_SmallVector_fb147<*mut KnaMap_TreeNodeBase<Key, Value, 4>, 64, 512>);
            base_SmallVector_fb147::<*mut KnaMap_TreeNodeBase<Key, Value, 4>, 64, 512>::ctor::<
                { base_kInlineSize_092cb },
            >(next_level);
            let _next_level = rt::guard(next_level);
            let m = base_SmallVector_fb147::<*mut KnaMap_TreeNodeBase<Key, Value, 4>, 64, 512>::size(current_level);
            let mut idx: usize = 0;
            while idx < m {
                let remaining = m.wrapping_sub(idx);
                let group_size: usize =
                    if remaining <= crate::test_::unittests::copies::src::maglev::maglev_kna_map::kMaxChildren {
                        remaining
                    } else if remaining
                        <= crate::test_::unittests::copies::src::maglev::maglev_kna_map::kMaxChildren
                            + crate::test_::unittests::copies::src::maglev::maglev_kna_map::kMinKeys
                            + 1
                    {
                        // Avoid leaving a trailing group with fewer than `kMinKeys + 1`
                        // children by splitting the last two groups evenly.
                        remaining / 2
                    } else {
                        crate::test_::unittests::copies::src::maglev::maglev_kna_map::kMaxChildren
                    };
                let parent = Self::AllocInternal(this);
                (*parent).base.num_keys = group_size.wrapping_sub(1) as u16;
                (*parent).children[0] =
                    *base_SmallVector_fb147::<*mut KnaMap_TreeNodeBase<Key, Value, 4>, 64, 512>::op_index(
                        current_level,
                        idx,
                    );
                for j in 1..group_size {
                    let child = *base_SmallVector_fb147::<*mut KnaMap_TreeNodeBase<Key, Value, 4>, 64, 512>::op_index(
                        current_level,
                        idx.wrapping_add(j),
                    );
                    *(&raw mut (*parent).children as *mut *mut KnaMap_TreeNodeBase<Key, Value, 4>).add(j) = child;
                    Self::SetKey(parent, j.wrapping_sub(1), *Self::MinKey(child));
                }
                base_SmallVector_fb147::<*mut KnaMap_TreeNodeBase<Key, Value, 4>, 64, 512>::push_back(
                    next_level,
                    parent as *mut KnaMap_TreeNodeBase<Key, Value, 4>,
                );
                idx = idx.wrapping_add(group_size);
            }
            base_SmallVector_fb147::<*mut KnaMap_TreeNodeBase<Key, Value, 4>, 64, 512>::base_op_assign_T_50da1::<
                { base_kInlineSize_092cb },
            >(current_level, next_level);
        }
        (*this).root_ =
            *base_SmallVector_fb147::<*mut KnaMap_TreeNodeBase<Key, Value, 4>, 64, 512>::op_index(current_level, 0);
    }
}

impl<Key: Copy, Value: Copy, const N: usize> maglev_KnaMap_4b547<Key, Value, N> {
    #[inline]
    pub unsafe fn new(pool: *mut KnaMap_Pool<Key, Value, 8, maglev_KnaMap_InternalNode_aa5d7<Key, Value>, N>) -> Self {
        Self {
            root_: std::ptr::null_mut::<KnaMap_TreeNodeBase<Key, Value>>(),
            pool_: pool,
            size_: 0,
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::Release(this, (*this).root_); }

    #[inline]
    pub unsafe fn empty(this: *const Self) -> bool { (*this).size_ == 0 }

    #[inline]
    pub unsafe fn clear(this: *mut Self) {
        Self::Release(this, (*this).root_);
        (*this).root_ = std::ptr::null_mut::<KnaMap_TreeNodeBase<Key, Value>>();
        (*this).size_ = 0;
    }

    #[inline]
    pub unsafe fn begin(
        this: *const Self,
    ) -> KnaMap_const_iterator<Key, Value, 8, N, maglev_KnaMap_InternalNode_aa5d7<Key, Value>> {
        rt::local!(v_1, KnaMap_const_iterator<Key, Value, 8, N, maglev_KnaMap_InternalNode_aa5d7<Key, Value>>);
        KnaMap_const_iterator::<Key, Value, 8, N, maglev_KnaMap_InternalNode_aa5d7<Key, Value>>::maglev_ctor_TreeNodeBase_ptr_b85ed(v_1, (*this).root_);
        *v_1
    }

    #[inline]
    pub unsafe fn end(
        this: *const Self,
    ) -> KnaMap_const_iterator<Key, Value, 8, N, maglev_KnaMap_InternalNode_aa5d7<Key, Value>> {
        rt::local!(v_1, KnaMap_const_iterator<Key, Value, 8, N, maglev_KnaMap_InternalNode_aa5d7<Key, Value>>);
        KnaMap_const_iterator::<Key, Value, 8, N, maglev_KnaMap_InternalNode_aa5d7<Key, Value>>::ctor(v_1);
        *v_1
    }

    #[inline]
    pub unsafe fn IsSharedWith(this: *const Self, other: *const Self) -> bool { (*this).root_ == (*other).root_ }

    #[inline]
    pub unsafe fn SetKey(node: *mut maglev_KnaMap_InternalNode_aa5d7<Key, Value>, i: usize, k: Key) {
        rt::new_at(maglev_KnaMap_InternalNode_aa5d7::<Key, Value>::keys(node).add(i), k);
    }

    #[inline]
    pub unsafe fn MinKey(mut node: *const KnaMap_TreeNodeBase<Key, Value>) -> *const Key {
        while !(*node).is_leaf {
            node = (*(node as *const maglev_KnaMap_InternalNode_aa5d7<Key, Value>)).children[0];
        }
        KnaMap_LeafNode::<Key, Value, 8, N>::key(node as *const KnaMap_LeafNode<Key, Value, 8, N>, 0)
    }

    #[inline]
    pub unsafe fn AllocLeaf(this: *mut Self) -> *mut KnaMap_LeafNode<Key, Value, 8, N> {
        let node: *mut KnaMap_LeafNode<Key, Value, 8, N>;
        if !(*(*this).pool_).free_leaves.is_null() {
            node = (*(*this).pool_).free_leaves;
            (*(*this).pool_).free_leaves = *(*node).next_free();
        } else {
            node = Zone::Allocate((*(*this).pool_).zone, size_of::<KnaMap_LeafNode<Key, Value, 8, N>>())
                as *mut KnaMap_LeafNode<Key, Value, 8, N>;
        }
        (*node).base.ref_count = 1;
        (*node).base.num_keys = 0;
        (*node).base.is_leaf = true;
        node
    }

    #[inline]
    pub unsafe fn AllocInternal(this: *mut Self) -> *mut maglev_KnaMap_InternalNode_aa5d7<Key, Value> {
        let node: *mut maglev_KnaMap_InternalNode_aa5d7<Key, Value>;
        if !(*(*this).pool_).free_internals.is_null() {
            node = (*(*this).pool_).free_internals;
            (*(*this).pool_).free_internals = *(*node).next_free();
        } else {
            node = Zone::Allocate((*(*this).pool_).zone, size_of::<maglev_KnaMap_InternalNode_aa5d7<Key, Value>>())
                as *mut maglev_KnaMap_InternalNode_aa5d7<Key, Value>;
        }
        (*node).base.ref_count = 1;
        (*node).base.num_keys = 0;
        (*node).base.is_leaf = false;
        node
    }

    #[inline]
    pub unsafe fn AddRef(node: *mut KnaMap_TreeNodeBase<Key, Value>) {
        if !node.is_null() {
            (*node).ref_count = (*node).ref_count.wrapping_add(1);
        }
    }

    #[inline]
    pub unsafe fn Release(this: *mut Self, node: *mut KnaMap_TreeNodeBase<Key, Value>) {
        if node.is_null() {
            return;
        }
        (*node).ref_count = (*node).ref_count.wrapping_sub(1);
        if (*node).ref_count > 0 {
            return;
        }
        if (*node).is_leaf {
            let leaf = node as *mut KnaMap_LeafNode<Key, Value, 8, N>;
            *(*leaf).next_free() = (*(*this).pool_).free_leaves;
            (*(*this).pool_).free_leaves = leaf;
        } else {
            let internal = node as *mut maglev_KnaMap_InternalNode_aa5d7<Key, Value>;
            let mut i: usize = 0;
            let n = (*internal).base.num_keys as usize;
            while i <= n {
                Self::Release(
                    this,
                    *(&raw mut (*internal).children as *mut *mut KnaMap_TreeNodeBase<Key, Value>).add(i),
                );
                i = i.wrapping_add(1);
            }
            *(*internal).next_free() = (*(*this).pool_).free_internals;
            (*(*this).pool_).free_internals = internal;
        }
    }

    #[inline]
    pub unsafe fn UnshareLeaf(
        this: *mut Self,
        old_leaf: *mut KnaMap_LeafNode<Key, Value, 8, N>,
    ) -> *mut KnaMap_LeafNode<Key, Value, 8, N> {
        let new_leaf = Self::AllocLeaf(this);
        let count = (*old_leaf).base.num_keys as usize;
        (*new_leaf).base.num_keys = count as u16;
        let src = KnaMap_LeafNode::<Key, Value, 8, N>::entries(old_leaf) as *const pair<Key, Value>;
        let dst = KnaMap_LeafNode::<Key, Value, 8, N>::entries(new_leaf);
        for i in 0..count {
            rt::new_at(dst.add(i), *src.add(i));
        }
        (*old_leaf).base.ref_count = (*old_leaf).base.ref_count.wrapping_sub(1);
        new_leaf
    }

    #[inline]
    pub unsafe fn UnshareInternal(
        this: *mut Self,
        old_internal: *mut maglev_KnaMap_InternalNode_aa5d7<Key, Value>,
    ) -> *mut maglev_KnaMap_InternalNode_aa5d7<Key, Value> {
        let new_internal = Self::AllocInternal(this);
        let count = (*old_internal).base.num_keys as usize;
        (*new_internal).base.num_keys = count as u16;
        let src_keys = maglev_KnaMap_InternalNode_aa5d7::<Key, Value>::keys(old_internal) as *const Key;
        for i in 0..count {
            Self::SetKey(new_internal, i, *src_keys.add(i));
        }
        let mut i: usize = 0;
        while i <= count {
            let child = *(&raw mut (*old_internal).children as *mut *mut KnaMap_TreeNodeBase<Key, Value>).add(i);
            Self::AddRef(child);
            *(&raw mut (*new_internal).children as *mut *mut KnaMap_TreeNodeBase<Key, Value>).add(i) = child;
            i = i.wrapping_add(1);
        }
        (*old_internal).base.ref_count = (*old_internal).base.ref_count.wrapping_sub(1);
        new_internal
    }

    #[inline]
    pub unsafe fn UnsharePathToLeaf(
        this: *mut Self,
        path: *mut KnaMap_PathEntry<Key, Value, 8, maglev_KnaMap_InternalNode_aa5d7<Key, Value>>,
        depth: usize,
        mut leaf: *mut KnaMap_LeafNode<Key, Value, 8, N>,
    ) -> *mut KnaMap_LeafNode<Key, Value, 8, N> {
        if depth == 0 {
            if (*leaf).base.ref_count > 1 {
                leaf = Self::UnshareLeaf(this, leaf);
                (*this).root_ = leaf as *mut KnaMap_TreeNodeBase<Key, Value>;
            }
            return leaf;
        }
        if (*(*path.add(0)).parent).base.ref_count > 1 {
            (*path.add(0)).parent = Self::UnshareInternal(this, (*path.add(0)).parent);
            (*this).root_ = (*path.add(0)).parent as *mut KnaMap_TreeNodeBase<Key, Value>;
        }
        for d in 1..depth {
            if (*(*path.add(d)).parent).base.ref_count > 1 {
                (*path.add(d)).parent = Self::UnshareInternal(this, (*path.add(d)).parent);
                *(&raw mut (*(*path.add(d.wrapping_sub(1))).parent).children
                    as *mut *mut KnaMap_TreeNodeBase<Key, Value>)
                    .offset((*path.add(d.wrapping_sub(1))).child_idx as isize) =
                    (*path.add(d)).parent as *mut KnaMap_TreeNodeBase<Key, Value>;
            }
        }
        if (*leaf).base.ref_count > 1 {
            leaf = Self::UnshareLeaf(this, leaf);
            *(&raw mut (*(*path.add(depth.wrapping_sub(1))).parent).children
                as *mut *mut KnaMap_TreeNodeBase<Key, Value>)
                .offset((*path.add(depth.wrapping_sub(1))).child_idx as isize) =
                leaf as *mut KnaMap_TreeNodeBase<Key, Value>;
        }
        leaf
    }

    #[inline]
    pub unsafe fn maglev_InsertIntoNonFullLeaf_LeafNode_ptr_usize_T_T_1078_a4f2d(
        leaf: *mut KnaMap_LeafNode<Key, Value, 8, N>,
        pos: usize,
        k: *const Key,
        args: *const Value,
    ) -> *mut pair<Key, Value> {
        let entries = KnaMap_LeafNode::<Key, Value, 8, N>::entries(leaf);
        let count = (*leaf).base.num_keys as usize;
        if pos < count {
            rt::new_at(entries.add(count), *entries.add(count.wrapping_sub(1)));
            let mut i = count.wrapping_sub(1);
            while i > pos {
                pair::<Key, Value>::__Cr_op_assign_T_a1b69(entries.add(i), entries.add(i.wrapping_sub(1)));
                i = i.wrapping_sub(1);
            }
        }
        let res = rt::new_at(
            entries.add(pos),
            pair::<Key, Value>::__Cr_new_piecewise_construct_t_T_T_213_e139f(
                piecewise_construct,
                __Cr_forward_as_tuple_T_1154_3845f::<*const Key>(k),
                __Cr_forward_as_tuple_T_1154_3845f::<*const Value>(args),
            ),
        );
        (*leaf).base.num_keys = count.wrapping_add(1) as u16;
        res
    }

    #[inline]
    pub unsafe fn maglev_InsertIntoNonFullLeaf_LeafNode_ptr_usize_T_T_1078_85991(
        leaf: *mut KnaMap_LeafNode<Key, Value, 8, N>,
        pos: usize,
        k: *const Key,
        args: *mut Value,
    ) -> *mut pair<Key, Value> {
        let entries = KnaMap_LeafNode::<Key, Value, 8, N>::entries(leaf);
        let count = (*leaf).base.num_keys as usize;
        if pos < count {
            rt::new_at(entries.add(count), *entries.add(count.wrapping_sub(1)));
            let mut i = count.wrapping_sub(1);
            while i > pos {
                pair::<Key, Value>::__Cr_op_assign_T_a1b69(entries.add(i), entries.add(i.wrapping_sub(1)));
                i = i.wrapping_sub(1);
            }
        }
        let res = rt::new_at(
            entries.add(pos),
            pair::<Key, Value>::__Cr_new_piecewise_construct_t_T_T_213_099e1(
                piecewise_construct,
                __Cr_forward_as_tuple_T_1154_3845f::<*const Key>(k),
                __Cr_forward_as_tuple_T_1154_70407::<*mut Value>(args),
            ),
        );
        (*leaf).base.num_keys = count.wrapping_add(1) as u16;
        res
    }

    #[inline]
    pub unsafe fn CollectLeaves(
        node: *mut KnaMap_TreeNodeBase<Key, Value>,
        out: *mut base_SmallVector_fb147<*mut KnaMap_LeafNode<Key, Value, 8, N>, 64, 512>,
    ) {
        if (*node).is_leaf {
            base_SmallVector_fb147::<*mut KnaMap_LeafNode<Key, Value, 8, N>, 64, 512>::push_back(
                out,
                node as *mut KnaMap_LeafNode<Key, Value, 8, N>,
            );
            return;
        }
        let internal = node as *mut maglev_KnaMap_InternalNode_aa5d7<Key, Value>;
        let mut i: usize = 0;
        let n = (*internal).base.num_keys as usize;
        while i <= n {
            Self::CollectLeaves(
                *(&raw mut (*internal).children as *mut *mut KnaMap_TreeNodeBase<Key, Value>).add(i),
                out,
            );
            i = i.wrapping_add(1);
        }
    }

    #[inline]
    pub unsafe fn AppendOrCoalesceLeaf(
        this: *mut Self,
        out_leaves: *mut base_SmallVector_fb147<*mut KnaMap_LeafNode<Key, Value, 8, N>, 64, 512>,
        mut leaf: *mut KnaMap_LeafNode<Key, Value, 8, N>,
    ) {
        if base_SmallVector_fb147::<*mut KnaMap_LeafNode<Key, Value, 8, N>, 64, 512>::empty(out_leaves) {
            base_SmallVector_fb147::<*mut KnaMap_LeafNode<Key, Value, 8, N>, 64, 512>::push_back(out_leaves, leaf);
            return;
        }
        let mut prev = *base_SmallVector_fb147::<*mut KnaMap_LeafNode<Key, Value, 8, N>, 64, 512>::back(out_leaves);
        if (*prev).base.num_keys as usize >= kMinKeys && (*leaf).base.num_keys as usize >= kMinKeys {
            base_SmallVector_fb147::<*mut KnaMap_LeafNode<Key, Value, 8, N>, 64, 512>::push_back(out_leaves, leaf);
            return;
        }
        if (*prev).base.ref_count > 1 {
            prev = Self::UnshareLeaf(this, prev);
            *base_SmallVector_fb147::<*mut KnaMap_LeafNode<Key, Value, 8, N>, 64, 512>::back(out_leaves) = prev;
        }
        let prev_count = (*prev).base.num_keys as usize;
        let leaf_count = (*leaf).base.num_keys as usize;
        let total = prev_count.wrapping_add(leaf_count);
        let prev_entries = KnaMap_LeafNode::<Key, Value, 8, N>::entries(prev);
        if total <= 8 {
            if (*leaf).base.ref_count == 1 {
                let leaf_entries = KnaMap_LeafNode::<Key, Value, 8, N>::entries(leaf);
                for i in 0..leaf_count {
                    rt::new_at(prev_entries.add(prev_count.wrapping_add(i)), *leaf_entries.add(i));
                }
            } else {
                let leaf_entries = KnaMap_LeafNode::<Key, Value, 8, N>::entries(leaf) as *const pair<Key, Value>;
                for i in 0..leaf_count {
                    rt::new_at(prev_entries.add(prev_count.wrapping_add(i)), *leaf_entries.add(i));
                }
            }
            (*prev).base.num_keys = total as u16;
            Self::Release(this, leaf as *mut KnaMap_TreeNodeBase<Key, Value>);
            return;
        }
        if (*leaf).base.ref_count > 1 {
            leaf = Self::UnshareLeaf(this, leaf);
        }
        let leaf_entries = KnaMap_LeafNode::<Key, Value, 8, N>::entries(leaf);
        let target_prev = total / 2;
        if prev_count < target_prev {
            let move_count = target_prev.wrapping_sub(prev_count);
            for i in 0..move_count {
                rt::new_at(prev_entries.add(prev_count.wrapping_add(i)), *leaf_entries.add(i));
            }
            for i in 0..leaf_count.wrapping_sub(move_count) {
                pair::<Key, Value>::__Cr_op_assign_T_a1b69(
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
                let dst_idx = i.wrapping_sub(1);
                let src_idx = dst_idx.wrapping_sub(move_count);
                if dst_idx >= leaf_count {
                    rt::new_at(leaf_entries.add(dst_idx), *leaf_entries.add(src_idx));
                } else {
                    pair::<Key, Value>::__Cr_op_assign_T_a1b69(leaf_entries.add(dst_idx), leaf_entries.add(src_idx));
                }
                i = i.wrapping_sub(1);
            }
            for i in 0..move_count {
                if i >= leaf_count {
                    rt::new_at(leaf_entries.add(i), *prev_entries.add(target_prev.wrapping_add(i)));
                } else {
                    pair::<Key, Value>::__Cr_op_assign_T_a1b69(
                        leaf_entries.add(i),
                        prev_entries.add(target_prev.wrapping_add(i)),
                    );
                }
            }
            (*prev).base.num_keys = target_prev as u16;
            (*leaf).base.num_keys = leaf_count.wrapping_add(move_count) as u16;
        }
        base_SmallVector_fb147::<*mut KnaMap_LeafNode<Key, Value, 8, N>, 64, 512>::push_back(out_leaves, leaf);
    }

    #[inline]
    pub unsafe fn BuildTreeFromLeaves(
        this: *mut Self,
        leaves: *mut base_SmallVector_fb147<*mut KnaMap_LeafNode<Key, Value, 8, N>, 64, 512>,
        total_size: usize,
    ) where
        base_SmallVector_fb147<*mut KnaMap_TreeNodeBase<Key, Value>, 64, 512>: rt::Destroy,
    {
        if base_SmallVector_fb147::<*mut KnaMap_LeafNode<Key, Value, 8, N>, 64, 512>::empty(leaves) {
            (*this).root_ = std::ptr::null_mut::<KnaMap_TreeNodeBase<Key, Value>>();
            (*this).size_ = 0;
            return;
        }
        (*this).size_ = total_size as u32;
        if base_SmallVector_fb147::<*mut KnaMap_LeafNode<Key, Value, 8, N>, 64, 512>::size(leaves) == 1 {
            (*this).root_ =
                *base_SmallVector_fb147::<*mut KnaMap_LeafNode<Key, Value, 8, N>, 64, 512>::op_index(leaves, 0)
                    as *mut KnaMap_TreeNodeBase<Key, Value>;
            return;
        }
        rt::local!(current_level, base_SmallVector_fb147<*mut KnaMap_TreeNodeBase<Key, Value>, 64, 512>);
        base_SmallVector_fb147::<*mut KnaMap_TreeNodeBase<Key, Value>, 64, 512>::ctor::<{ base_kInlineSize_092cb }>(
            current_level,
        );
        let _current_level = rt::guard(current_level);
        base_SmallVector_fb147::<*mut KnaMap_TreeNodeBase<Key, Value>, 64, 512>::base_reserve_usize_1a041(
            current_level,
            base_SmallVector_fb147::<*mut KnaMap_LeafNode<Key, Value, 8, N>, 64, 512>::size(leaves),
        );
        for l in rt::values(
            base_SmallVector_fb147::<*mut KnaMap_LeafNode<Key, Value, 8, N>, 64, 512>::begin(leaves),
            base_SmallVector_fb147::<*mut KnaMap_LeafNode<Key, Value, 8, N>, 64, 512>::end(leaves),
        ) {
            base_SmallVector_fb147::<*mut KnaMap_TreeNodeBase<Key, Value>, 64, 512>::push_back(
                current_level,
                l as *mut KnaMap_TreeNodeBase<Key, Value>,
            );
        }
        while base_SmallVector_fb147::<*mut KnaMap_TreeNodeBase<Key, Value>, 64, 512>::size(current_level) > 1 {
            rt::local!(next_level, base_SmallVector_fb147<*mut KnaMap_TreeNodeBase<Key, Value>, 64, 512>);
            base_SmallVector_fb147::<*mut KnaMap_TreeNodeBase<Key, Value>, 64, 512>::ctor::<{ base_kInlineSize_092cb }>(
                next_level,
            );
            let _next_level = rt::guard(next_level);
            let m = base_SmallVector_fb147::<*mut KnaMap_TreeNodeBase<Key, Value>, 64, 512>::size(current_level);
            let mut idx: usize = 0;
            while idx < m {
                let remaining = m.wrapping_sub(idx);
                let group_size: usize = if remaining <= kMaxChildren {
                    remaining
                } else if remaining <= kMaxChildren + kMinKeys + 1 {
                    // Avoid leaving a trailing group with fewer than `kMinKeys + 1`
                    // children by splitting the last two groups evenly.
                    remaining / 2
                } else {
                    kMaxChildren
                };
                let parent = Self::AllocInternal(this);
                (*parent).base.num_keys = group_size.wrapping_sub(1) as u16;
                (*parent).children[0] =
                    *base_SmallVector_fb147::<*mut KnaMap_TreeNodeBase<Key, Value>, 64, 512>::op_index(
                        current_level,
                        idx,
                    );
                for j in 1..group_size {
                    let child = *base_SmallVector_fb147::<*mut KnaMap_TreeNodeBase<Key, Value>, 64, 512>::op_index(
                        current_level,
                        idx.wrapping_add(j),
                    );
                    *(&raw mut (*parent).children as *mut *mut KnaMap_TreeNodeBase<Key, Value>).add(j) = child;
                    Self::SetKey(parent, j.wrapping_sub(1), *Self::MinKey(child));
                }
                base_SmallVector_fb147::<*mut KnaMap_TreeNodeBase<Key, Value>, 64, 512>::push_back(
                    next_level,
                    parent as *mut KnaMap_TreeNodeBase<Key, Value>,
                );
                idx = idx.wrapping_add(group_size);
            }
            base_SmallVector_fb147::<*mut KnaMap_TreeNodeBase<Key, Value>, 64, 512>::base_op_assign_T_50da1::<
                { base_kInlineSize_092cb },
            >(current_level, next_level);
        }
        (*this).root_ =
            *base_SmallVector_fb147::<*mut KnaMap_TreeNodeBase<Key, Value>, 64, 512>::op_index(current_level, 0);
    }
}

impl<Key: Copy> maglev_KnaMap_49a03<Key> {
    #[inline]
    pub unsafe fn new_Pool_ptr(
        pool: *mut KnaMap_Pool<Key, *mut ValueNode, 8, maglev_KnaMap_InternalNode_b717b<Key>>,
    ) -> Self {
        Self {
            root_: std::ptr::null_mut::<KnaMap_TreeNodeBase<Key, *mut ValueNode>>(),
            pool_: pool,
            size_: 0,
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn new(other: *const Self) -> Self {
        let this =
            Self { root_: (*other).root_, pool_: (*other).pool_, size_: (*other).size_, _of: std::marker::PhantomData };
        Self::AddRef(this.root_);
        this
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::Release(this, (*this).root_); }

    #[inline]
    pub unsafe fn op_assign(this: *mut Self, other: *mut Self) -> *mut Self {
        if this != other {
            Self::Release(this, (*this).root_);
            (*this).root_ = (*other).root_;
            (*this).pool_ = (*other).pool_;
            (*this).size_ = (*other).size_;
            (*other).root_ = std::ptr::null_mut::<KnaMap_TreeNodeBase<Key, *mut ValueNode>>();
            (*other).size_ = 0;
        }
        this
    }

    #[inline]
    pub unsafe fn clear(this: *mut Self) {
        Self::Release(this, (*this).root_);
        (*this).root_ = std::ptr::null_mut::<KnaMap_TreeNodeBase<Key, *mut ValueNode>>();
        (*this).size_ = 0;
    }

    #[inline]
    pub unsafe fn begin(
        this: *const Self,
    ) -> KnaMap_const_iterator<Key, *mut ValueNode, 8, 192, maglev_KnaMap_InternalNode_b717b<Key>> {
        rt::local!(v_1, KnaMap_const_iterator<Key, *mut ValueNode, 8, 192, maglev_KnaMap_InternalNode_b717b<Key>>);
        KnaMap_const_iterator::<Key, *mut ValueNode, 8, 192, maglev_KnaMap_InternalNode_b717b<Key>>::maglev_ctor_TreeNodeBase_ptr_a5fd1(v_1, (*this).root_);
        *v_1
    }

    #[inline]
    pub unsafe fn end(
        this: *const Self,
    ) -> KnaMap_const_iterator<Key, *mut ValueNode, 8, 192, maglev_KnaMap_InternalNode_b717b<Key>> {
        rt::local!(v_1, KnaMap_const_iterator<Key, *mut ValueNode, 8, 192, maglev_KnaMap_InternalNode_b717b<Key>>);
        KnaMap_const_iterator::<Key, *mut ValueNode, 8, 192, maglev_KnaMap_InternalNode_b717b<Key>>::ctor(v_1);
        *v_1
    }

    /// Visits all entries in ascending key order, allowing `fn(const Key&,
    /// Value&)` to mutate `Value&` in place without changing keys or erasing
    /// entries. Unshares only leaves where `fn` actually modifies `val`.
    #[inline]
    pub unsafe fn MutateValues(
        this: *mut Self,
        fn_: *mut KnownNodeAspects_RemapPropertyAndContextNodes_1_Lambda_ref_Lambda_438,
    ) {
        if (*this).root_.is_null() {
            return;
        }
        rt::local!(path, [KnaMap_PathEntry<Key, *mut ValueNode, 8, maglev_KnaMap_InternalNode_b717b<Key>>; kMaxDepth]);
        Self::MutateValuesRec(
            this,
            (*this).root_,
            path as *mut KnaMap_PathEntry<Key, *mut ValueNode, 8, maglev_KnaMap_InternalNode_b717b<Key>>,
            0,
            /* path_unshared= */ true,
            fn_,
        );
    }

    #[inline]
    pub unsafe fn IsSharedWith(this: *const Self, other: *const Self) -> bool { (*this).root_ == (*other).root_ }

    /// LINT.IfChange(KnaMergeSkipShared)
    #[inline]
    pub unsafe fn CanSkipSharedRange<Iter: Copy, T: Copy>(first: Iter, last: Iter, merge: T) -> bool { true }

    // LINT.ThenChange(maglev-known-node-aspects.cc:KnaMergeSkipShared)

    /// Tests whether a tentatively mutated copy `a` (initialized from `b`) is
    /// identical to `b`, allowing `EraseIf`, `MutateValues`, and
    /// `DestructivelyMergeWith` to avoid unsharing a leaf when a callback leaves
    /// the value unchanged.
    #[inline]
    pub unsafe fn ValueEquals(a: *mut ValueNode, b: *mut ValueNode) -> bool { a == b }

    #[inline]
    pub unsafe fn SetKey(node: *mut maglev_KnaMap_InternalNode_b717b<Key>, i: usize, k: Key) {
        rt::new_at(maglev_KnaMap_InternalNode_b717b::<Key>::keys(node).add(i), k);
    }

    #[inline]
    pub unsafe fn MinKey(mut node: *const KnaMap_TreeNodeBase<Key, *mut ValueNode>) -> *const Key {
        while !(*node).is_leaf {
            node = (*(node as *const maglev_KnaMap_InternalNode_b717b<Key>)).children[0];
        }
        <KnaMap_LeafNode<Key, *mut ValueNode>>::key(node as *const KnaMap_LeafNode<Key, *mut ValueNode>, 0)
    }

    #[inline]
    pub unsafe fn AllocLeaf(this: *mut Self) -> *mut KnaMap_LeafNode<Key, *mut ValueNode> {
        let node: *mut KnaMap_LeafNode<Key, *mut ValueNode>;
        if !(*(*this).pool_).free_leaves.is_null() {
            node = (*(*this).pool_).free_leaves;
            (*(*this).pool_).free_leaves = *(*node).next_free();
        } else {
            node = Zone::Allocate((*(*this).pool_).zone, size_of::<KnaMap_LeafNode<Key, *mut ValueNode>>())
                as *mut KnaMap_LeafNode<Key, *mut ValueNode>;
        }
        (*node).base.ref_count = 1;
        (*node).base.num_keys = 0;
        (*node).base.is_leaf = true;
        node
    }

    #[inline]
    pub unsafe fn AllocInternal(this: *mut Self) -> *mut maglev_KnaMap_InternalNode_b717b<Key> {
        let node: *mut maglev_KnaMap_InternalNode_b717b<Key>;
        if !(*(*this).pool_).free_internals.is_null() {
            node = (*(*this).pool_).free_internals;
            (*(*this).pool_).free_internals = *(*node).next_free();
        } else {
            node = Zone::Allocate((*(*this).pool_).zone, size_of::<maglev_KnaMap_InternalNode_b717b<Key>>())
                as *mut maglev_KnaMap_InternalNode_b717b<Key>;
        }
        (*node).base.ref_count = 1;
        (*node).base.num_keys = 0;
        (*node).base.is_leaf = false;
        node
    }

    #[inline]
    pub unsafe fn AddRef(node: *mut KnaMap_TreeNodeBase<Key, *mut ValueNode>) {
        if !node.is_null() {
            (*node).ref_count = (*node).ref_count.wrapping_add(1);
        }
    }

    #[inline]
    pub unsafe fn Release(this: *mut Self, node: *mut KnaMap_TreeNodeBase<Key, *mut ValueNode>) {
        if node.is_null() {
            return;
        }
        (*node).ref_count = (*node).ref_count.wrapping_sub(1);
        if (*node).ref_count > 0 {
            return;
        }
        if (*node).is_leaf {
            let leaf = node as *mut KnaMap_LeafNode<Key, *mut ValueNode>;
            *(*leaf).next_free() = (*(*this).pool_).free_leaves;
            (*(*this).pool_).free_leaves = leaf;
        } else {
            let internal = node as *mut maglev_KnaMap_InternalNode_b717b<Key>;
            let mut i: usize = 0;
            let n = (*internal).base.num_keys as usize;
            while i <= n {
                Self::Release(
                    this,
                    *(&raw mut (*internal).children as *mut *mut KnaMap_TreeNodeBase<Key, *mut ValueNode>).add(i),
                );
                i = i.wrapping_add(1);
            }
            *(*internal).next_free() = (*(*this).pool_).free_internals;
            (*(*this).pool_).free_internals = internal;
        }
    }

    #[inline]
    pub unsafe fn UnshareLeaf(
        this: *mut Self,
        old_leaf: *mut KnaMap_LeafNode<Key, *mut ValueNode>,
    ) -> *mut KnaMap_LeafNode<Key, *mut ValueNode> {
        let new_leaf = Self::AllocLeaf(this);
        let count = (*old_leaf).base.num_keys as usize;
        (*new_leaf).base.num_keys = count as u16;
        let src = <KnaMap_LeafNode<Key, *mut ValueNode>>::entries(old_leaf) as *const pair<Key, *mut ValueNode>;
        let dst = <KnaMap_LeafNode<Key, *mut ValueNode>>::entries(new_leaf);
        for i in 0..count {
            rt::new_at(dst.add(i), *src.add(i));
        }
        (*old_leaf).base.ref_count = (*old_leaf).base.ref_count.wrapping_sub(1);
        new_leaf
    }

    #[inline]
    pub unsafe fn UnshareInternal(
        this: *mut Self,
        old_internal: *mut maglev_KnaMap_InternalNode_b717b<Key>,
    ) -> *mut maglev_KnaMap_InternalNode_b717b<Key> {
        let new_internal = Self::AllocInternal(this);
        let count = (*old_internal).base.num_keys as usize;
        (*new_internal).base.num_keys = count as u16;
        let src_keys = maglev_KnaMap_InternalNode_b717b::<Key>::keys(old_internal) as *const Key;
        for i in 0..count {
            Self::SetKey(new_internal, i, *src_keys.add(i));
        }
        let mut i: usize = 0;
        while i <= count {
            let child =
                *(&raw mut (*old_internal).children as *mut *mut KnaMap_TreeNodeBase<Key, *mut ValueNode>).add(i);
            Self::AddRef(child);
            *(&raw mut (*new_internal).children as *mut *mut KnaMap_TreeNodeBase<Key, *mut ValueNode>).add(i) = child;
            i = i.wrapping_add(1);
        }
        (*old_internal).base.ref_count = (*old_internal).base.ref_count.wrapping_sub(1);
        new_internal
    }

    #[inline]
    pub unsafe fn UnsharePathToLeaf(
        this: *mut Self,
        path: *mut KnaMap_PathEntry<Key, *mut ValueNode, 8, maglev_KnaMap_InternalNode_b717b<Key>>,
        depth: usize,
        mut leaf: *mut KnaMap_LeafNode<Key, *mut ValueNode>,
    ) -> *mut KnaMap_LeafNode<Key, *mut ValueNode> {
        if depth == 0 {
            if (*leaf).base.ref_count > 1 {
                leaf = Self::UnshareLeaf(this, leaf);
                (*this).root_ = leaf as *mut KnaMap_TreeNodeBase<Key, *mut ValueNode>;
            }
            return leaf;
        }
        if (*(*path.add(0)).parent).base.ref_count > 1 {
            (*path.add(0)).parent = Self::UnshareInternal(this, (*path.add(0)).parent);
            (*this).root_ = (*path.add(0)).parent as *mut KnaMap_TreeNodeBase<Key, *mut ValueNode>;
        }
        for d in 1..depth {
            if (*(*path.add(d)).parent).base.ref_count > 1 {
                (*path.add(d)).parent = Self::UnshareInternal(this, (*path.add(d)).parent);
                *(&raw mut (*(*path.add(d.wrapping_sub(1))).parent).children
                    as *mut *mut KnaMap_TreeNodeBase<Key, *mut ValueNode>)
                    .offset((*path.add(d.wrapping_sub(1))).child_idx as isize) =
                    (*path.add(d)).parent as *mut KnaMap_TreeNodeBase<Key, *mut ValueNode>;
            }
        }
        if (*leaf).base.ref_count > 1 {
            leaf = Self::UnshareLeaf(this, leaf);
            *(&raw mut (*(*path.add(depth.wrapping_sub(1))).parent).children
                as *mut *mut KnaMap_TreeNodeBase<Key, *mut ValueNode>)
                .offset((*path.add(depth.wrapping_sub(1))).child_idx as isize) =
                leaf as *mut KnaMap_TreeNodeBase<Key, *mut ValueNode>;
        }
        leaf
    }

    #[inline]
    pub unsafe fn MutateValuesRec(
        this: *mut Self,
        curr: *mut KnaMap_TreeNodeBase<Key, *mut ValueNode>,
        path: *mut KnaMap_PathEntry<Key, *mut ValueNode, 8, maglev_KnaMap_InternalNode_b717b<Key>>,
        depth: usize,
        mut path_unshared: bool,
        fn_: *mut KnownNodeAspects_RemapPropertyAndContextNodes_1_Lambda_ref_Lambda_438,
    ) {
        if (*curr).is_leaf {
            let mut leaf = curr as *mut KnaMap_LeafNode<Key, *mut ValueNode>;
            let mut unshared = path_unshared && (*leaf).base.ref_count == 1;
            let mut i: usize = 0;
            let n = (*leaf).base.num_keys as usize;
            while i < n {
                'next: {
                    if !unshared {
                        let mut temp_val = *<KnaMap_LeafNode<Key, *mut ValueNode>>::value(leaf, i);
                        KnownNodeAspects_RemapPropertyAndContextNodes_1_Lambda_ref_Lambda_438::call::<Key>(
                            fn_,
                            <KnaMap_LeafNode<Key, *mut ValueNode>>::key(leaf, i),
                            &raw mut temp_val,
                        );
                        if Self::ValueEquals(temp_val, *<KnaMap_LeafNode<Key, *mut ValueNode>>::value(leaf, i)) {
                            break 'next;
                        }
                        leaf = Self::UnsharePathToLeaf(this, path, depth, leaf);
                        unshared = true;
                        *<KnaMap_LeafNode<Key, *mut ValueNode>>::value(leaf, i) = temp_val;
                        break 'next;
                    }
                    KnownNodeAspects_RemapPropertyAndContextNodes_1_Lambda_ref_Lambda_438::call::<Key>(
                        fn_,
                        <KnaMap_LeafNode<Key, *mut ValueNode>>::key(leaf, i),
                        <KnaMap_LeafNode<Key, *mut ValueNode>>::value(leaf, i),
                    );
                }
                i = i.wrapping_add(1);
            }
            return;
        }
        let mut internal = curr as *mut maglev_KnaMap_InternalNode_b717b<Key>;
        let count = (*internal).base.num_keys as usize;
        let mut i: usize = 0;
        while i <= count {
            *path.add(depth) = KnaMap_PathEntry::<Key, *mut ValueNode, 8, maglev_KnaMap_InternalNode_b717b<Key>> {
                parent: internal,
                child_idx: i as u16,
                _of: std::marker::PhantomData,
            };
            Self::MutateValuesRec(
                this,
                *(&raw mut (*internal).children as *mut *mut KnaMap_TreeNodeBase<Key, *mut ValueNode>).add(i),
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
            i = i.wrapping_add(1);
        }
    }

    #[inline]
    pub unsafe fn CollectLeaves(
        node: *mut KnaMap_TreeNodeBase<Key, *mut ValueNode>,
        out: *mut base_SmallVector_fb147<*mut KnaMap_LeafNode<Key, *mut ValueNode>, 64, 512>,
    ) {
        if (*node).is_leaf {
            base_SmallVector_fb147::<*mut KnaMap_LeafNode<Key, *mut ValueNode>, 64, 512>::push_back(
                out,
                node as *mut KnaMap_LeafNode<Key, *mut ValueNode>,
            );
            return;
        }
        let internal = node as *mut maglev_KnaMap_InternalNode_b717b<Key>;
        let mut i: usize = 0;
        let n = (*internal).base.num_keys as usize;
        while i <= n {
            Self::CollectLeaves(
                *(&raw mut (*internal).children as *mut *mut KnaMap_TreeNodeBase<Key, *mut ValueNode>).add(i),
                out,
            );
            i = i.wrapping_add(1);
        }
    }

    #[inline]
    pub unsafe fn BuildTreeFromLeaves(
        this: *mut Self,
        leaves: *mut base_SmallVector_fb147<*mut KnaMap_LeafNode<Key, *mut ValueNode>, 64, 512>,
        total_size: usize,
    ) where
        base_SmallVector_fb147<*mut KnaMap_TreeNodeBase<Key, *mut ValueNode>, 64, 512>: rt::Destroy,
    {
        if base_SmallVector_fb147::<*mut KnaMap_LeafNode<Key, *mut ValueNode>, 64, 512>::empty(leaves) {
            (*this).root_ = std::ptr::null_mut::<KnaMap_TreeNodeBase<Key, *mut ValueNode>>();
            (*this).size_ = 0;
            return;
        }
        (*this).size_ = total_size as u32;
        if base_SmallVector_fb147::<*mut KnaMap_LeafNode<Key, *mut ValueNode>, 64, 512>::size(leaves) == 1 {
            (*this).root_ =
                *base_SmallVector_fb147::<*mut KnaMap_LeafNode<Key, *mut ValueNode>, 64, 512>::op_index(leaves, 0)
                    as *mut KnaMap_TreeNodeBase<Key, *mut ValueNode>;
            return;
        }
        rt::local!(current_level, base_SmallVector_fb147<*mut KnaMap_TreeNodeBase<Key, *mut ValueNode>, 64, 512>);
        base_SmallVector_fb147::<*mut KnaMap_TreeNodeBase<Key, *mut ValueNode>, 64, 512>::ctor::<
            { base_kInlineSize_092cb },
        >(current_level);
        let _current_level = rt::guard(current_level);
        base_SmallVector_fb147::<*mut KnaMap_TreeNodeBase<Key, *mut ValueNode>, 64, 512>::base_reserve_usize_1a041(
            current_level,
            base_SmallVector_fb147::<*mut KnaMap_LeafNode<Key, *mut ValueNode>, 64, 512>::size(leaves),
        );
        for l in rt::values(
            base_SmallVector_fb147::<*mut KnaMap_LeafNode<Key, *mut ValueNode>, 64, 512>::begin(leaves),
            base_SmallVector_fb147::<*mut KnaMap_LeafNode<Key, *mut ValueNode>, 64, 512>::end(leaves),
        ) {
            base_SmallVector_fb147::<*mut KnaMap_TreeNodeBase<Key, *mut ValueNode>, 64, 512>::push_back(
                current_level,
                l as *mut KnaMap_TreeNodeBase<Key, *mut ValueNode>,
            );
        }
        while base_SmallVector_fb147::<*mut KnaMap_TreeNodeBase<Key, *mut ValueNode>, 64, 512>::size(current_level) > 1
        {
            rt::local!(next_level, base_SmallVector_fb147<*mut KnaMap_TreeNodeBase<Key, *mut ValueNode>, 64, 512>);
            base_SmallVector_fb147::<*mut KnaMap_TreeNodeBase<Key, *mut ValueNode>, 64, 512>::ctor::<
                { base_kInlineSize_092cb },
            >(next_level);
            let _next_level = rt::guard(next_level);
            let m =
                base_SmallVector_fb147::<*mut KnaMap_TreeNodeBase<Key, *mut ValueNode>, 64, 512>::size(current_level);
            let mut idx: usize = 0;
            while idx < m {
                let remaining = m.wrapping_sub(idx);
                let group_size: usize = if remaining <= kMaxChildren {
                    remaining
                } else if remaining <= kMaxChildren + kMinKeys + 1 {
                    // Avoid leaving a trailing group with fewer than `kMinKeys + 1`
                    // children by splitting the last two groups evenly.
                    remaining / 2
                } else {
                    kMaxChildren
                };
                let parent = Self::AllocInternal(this);
                (*parent).base.num_keys = group_size.wrapping_sub(1) as u16;
                (*parent).children[0] =
                    *base_SmallVector_fb147::<*mut KnaMap_TreeNodeBase<Key, *mut ValueNode>, 64, 512>::op_index(
                        current_level,
                        idx,
                    );
                for j in 1..group_size {
                    let child =
                        *base_SmallVector_fb147::<*mut KnaMap_TreeNodeBase<Key, *mut ValueNode>, 64, 512>::op_index(
                            current_level,
                            idx.wrapping_add(j),
                        );
                    *(&raw mut (*parent).children as *mut *mut KnaMap_TreeNodeBase<Key, *mut ValueNode>).add(j) = child;
                    Self::SetKey(parent, j.wrapping_sub(1), *Self::MinKey(child));
                }
                base_SmallVector_fb147::<*mut KnaMap_TreeNodeBase<Key, *mut ValueNode>, 64, 512>::push_back(
                    next_level,
                    parent as *mut KnaMap_TreeNodeBase<Key, *mut ValueNode>,
                );
                idx = idx.wrapping_add(group_size);
            }
            base_SmallVector_fb147::<*mut KnaMap_TreeNodeBase<Key, *mut ValueNode>, 64, 512>::base_op_assign_T_50da1::<
                { base_kInlineSize_092cb },
            >(current_level, next_level);
        }
        (*this).root_ = *base_SmallVector_fb147::<*mut KnaMap_TreeNodeBase<Key, *mut ValueNode>, 64, 512>::op_index(
            current_level,
            0,
        );
    }
}

impl<Key: Copy, Value: Copy, const N: usize> maglev_KnaMap_0a1cf<Key, Value, N> {
    #[inline]
    pub unsafe fn new_Pool_ptr(
        pool: *mut KnaMap_Pool<Key, Value, 8, maglev_KnaMap_InternalNode_12389<Key, Value>, N>,
    ) -> Self {
        Self {
            root_: std::ptr::null_mut::<KnaMap_TreeNodeBase<Key, Value>>(),
            pool_: pool,
            size_: 0,
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn new(other: *const Self) -> Self {
        let this =
            Self { root_: (*other).root_, pool_: (*other).pool_, size_: (*other).size_, _of: std::marker::PhantomData };
        Self::AddRef(this.root_);
        this
    }

    #[inline]
    pub unsafe fn empty(this: *const Self) -> bool { (*this).size_ == 0 }

    #[inline]
    pub unsafe fn begin(
        this: *const Self,
    ) -> KnaMap_const_iterator<Key, Value, 8, N, maglev_KnaMap_InternalNode_12389<Key, Value>> {
        rt::local!(v_1, KnaMap_const_iterator<Key, Value, 8, N, maglev_KnaMap_InternalNode_12389<Key, Value>>);
        KnaMap_const_iterator::<Key, Value, 8, N, maglev_KnaMap_InternalNode_12389<Key, Value>>::maglev_ctor_TreeNodeBase_ptr_c5d3b(v_1, (*this).root_);
        *v_1
    }

    #[inline]
    pub unsafe fn end(
        this: *const Self,
    ) -> KnaMap_const_iterator<Key, Value, 8, N, maglev_KnaMap_InternalNode_12389<Key, Value>> {
        rt::local!(v_1, KnaMap_const_iterator<Key, Value, 8, N, maglev_KnaMap_InternalNode_12389<Key, Value>>);
        KnaMap_const_iterator::<Key, Value, 8, N, maglev_KnaMap_InternalNode_12389<Key, Value>>::ctor(v_1);
        *v_1
    }

    #[inline]
    pub unsafe fn IsSharedWith(this: *const Self, other: *const Self) -> bool { (*this).root_ == (*other).root_ }

    #[inline]
    pub unsafe fn CanSkipSharedRange<Iter: Copy, T: Copy, const kNeverKeepLhsOnly: bool>(
        first: Iter,
        last: Iter,
        merge: T,
    ) -> bool {
        kNeverKeepLhsOnly
    }

    #[inline]
    pub unsafe fn SetKey(node: *mut maglev_KnaMap_InternalNode_12389<Key, Value>, i: usize, k: Key) {
        rt::new_at(maglev_KnaMap_InternalNode_12389::<Key, Value>::keys(node).add(i), k);
    }

    #[inline]
    pub unsafe fn MinKey(mut node: *const KnaMap_TreeNodeBase<Key, Value>) -> *const Key {
        while !(*node).is_leaf {
            node = (*(node as *const maglev_KnaMap_InternalNode_12389<Key, Value>)).children[0];
        }
        KnaMap_LeafNode::<Key, Value, 8, N>::key(node as *const KnaMap_LeafNode<Key, Value, 8, N>, 0)
    }

    #[inline]
    pub unsafe fn AllocLeaf(this: *mut Self) -> *mut KnaMap_LeafNode<Key, Value, 8, N> {
        let node: *mut KnaMap_LeafNode<Key, Value, 8, N>;
        if !(*(*this).pool_).free_leaves.is_null() {
            node = (*(*this).pool_).free_leaves;
            (*(*this).pool_).free_leaves = *(*node).next_free();
        } else {
            node = Zone::Allocate((*(*this).pool_).zone, size_of::<KnaMap_LeafNode<Key, Value, 8, N>>())
                as *mut KnaMap_LeafNode<Key, Value, 8, N>;
        }
        (*node).base.ref_count = 1;
        (*node).base.num_keys = 0;
        (*node).base.is_leaf = true;
        node
    }

    #[inline]
    pub unsafe fn AllocInternal(this: *mut Self) -> *mut maglev_KnaMap_InternalNode_12389<Key, Value> {
        let node: *mut maglev_KnaMap_InternalNode_12389<Key, Value>;
        if !(*(*this).pool_).free_internals.is_null() {
            node = (*(*this).pool_).free_internals;
            (*(*this).pool_).free_internals = *(*node).next_free();
        } else {
            node = Zone::Allocate((*(*this).pool_).zone, size_of::<maglev_KnaMap_InternalNode_12389<Key, Value>>())
                as *mut maglev_KnaMap_InternalNode_12389<Key, Value>;
        }
        (*node).base.ref_count = 1;
        (*node).base.num_keys = 0;
        (*node).base.is_leaf = false;
        node
    }

    #[inline]
    pub unsafe fn AddRef(node: *mut KnaMap_TreeNodeBase<Key, Value>) {
        if !node.is_null() {
            (*node).ref_count = (*node).ref_count.wrapping_add(1);
        }
    }

    #[inline]
    pub unsafe fn UnshareInternal(
        this: *mut Self,
        old_internal: *mut maglev_KnaMap_InternalNode_12389<Key, Value>,
    ) -> *mut maglev_KnaMap_InternalNode_12389<Key, Value> {
        let new_internal = Self::AllocInternal(this);
        let count = (*old_internal).base.num_keys as usize;
        (*new_internal).base.num_keys = count as u16;
        let src_keys = maglev_KnaMap_InternalNode_12389::<Key, Value>::keys(old_internal) as *const Key;
        for i in 0..count {
            Self::SetKey(new_internal, i, *src_keys.add(i));
        }
        let mut i: usize = 0;
        while i <= count {
            let child = *(&raw mut (*old_internal).children as *mut *mut KnaMap_TreeNodeBase<Key, Value>).add(i);
            Self::AddRef(child);
            *(&raw mut (*new_internal).children as *mut *mut KnaMap_TreeNodeBase<Key, Value>).add(i) = child;
            i = i.wrapping_add(1);
        }
        (*old_internal).base.ref_count = (*old_internal).base.ref_count.wrapping_sub(1);
        new_internal
    }

    #[inline]
    pub unsafe fn CollectLeaves(
        node: *mut KnaMap_TreeNodeBase<Key, Value>,
        out: *mut base_SmallVector_fb147<*mut KnaMap_LeafNode<Key, Value, 8, N>, 64, 512>,
    ) {
        if (*node).is_leaf {
            base_SmallVector_fb147::<*mut KnaMap_LeafNode<Key, Value, 8, N>, 64, 512>::push_back(
                out,
                node as *mut KnaMap_LeafNode<Key, Value, 8, N>,
            );
            return;
        }
        let internal = node as *mut maglev_KnaMap_InternalNode_12389<Key, Value>;
        let mut i: usize = 0;
        let n = (*internal).base.num_keys as usize;
        while i <= n {
            Self::CollectLeaves(
                *(&raw mut (*internal).children as *mut *mut KnaMap_TreeNodeBase<Key, Value>).add(i),
                out,
            );
            i = i.wrapping_add(1);
        }
    }

    #[inline]
    pub unsafe fn BuildTreeFromLeaves(
        this: *mut Self,
        leaves: *mut base_SmallVector_fb147<*mut KnaMap_LeafNode<Key, Value, 8, N>, 64, 512>,
        total_size: usize,
    ) where
        base_SmallVector_fb147<*mut KnaMap_TreeNodeBase<Key, Value>, 64, 512>: rt::Destroy,
    {
        if base_SmallVector_fb147::<*mut KnaMap_LeafNode<Key, Value, 8, N>, 64, 512>::empty(leaves) {
            (*this).root_ = std::ptr::null_mut::<KnaMap_TreeNodeBase<Key, Value>>();
            (*this).size_ = 0;
            return;
        }
        (*this).size_ = total_size as u32;
        if base_SmallVector_fb147::<*mut KnaMap_LeafNode<Key, Value, 8, N>, 64, 512>::size(leaves) == 1 {
            (*this).root_ =
                *base_SmallVector_fb147::<*mut KnaMap_LeafNode<Key, Value, 8, N>, 64, 512>::op_index(leaves, 0)
                    as *mut KnaMap_TreeNodeBase<Key, Value>;
            return;
        }
        rt::local!(current_level, base_SmallVector_fb147<*mut KnaMap_TreeNodeBase<Key, Value>, 64, 512>);
        base_SmallVector_fb147::<*mut KnaMap_TreeNodeBase<Key, Value>, 64, 512>::ctor::<{ base_kInlineSize_092cb }>(
            current_level,
        );
        let _current_level = rt::guard(current_level);
        base_SmallVector_fb147::<*mut KnaMap_TreeNodeBase<Key, Value>, 64, 512>::base_reserve_usize_1a041(
            current_level,
            base_SmallVector_fb147::<*mut KnaMap_LeafNode<Key, Value, 8, N>, 64, 512>::size(leaves),
        );
        for l in rt::values(
            base_SmallVector_fb147::<*mut KnaMap_LeafNode<Key, Value, 8, N>, 64, 512>::begin(leaves),
            base_SmallVector_fb147::<*mut KnaMap_LeafNode<Key, Value, 8, N>, 64, 512>::end(leaves),
        ) {
            base_SmallVector_fb147::<*mut KnaMap_TreeNodeBase<Key, Value>, 64, 512>::push_back(
                current_level,
                l as *mut KnaMap_TreeNodeBase<Key, Value>,
            );
        }
        while base_SmallVector_fb147::<*mut KnaMap_TreeNodeBase<Key, Value>, 64, 512>::size(current_level) > 1 {
            rt::local!(next_level, base_SmallVector_fb147<*mut KnaMap_TreeNodeBase<Key, Value>, 64, 512>);
            base_SmallVector_fb147::<*mut KnaMap_TreeNodeBase<Key, Value>, 64, 512>::ctor::<{ base_kInlineSize_092cb }>(
                next_level,
            );
            let _next_level = rt::guard(next_level);
            let m = base_SmallVector_fb147::<*mut KnaMap_TreeNodeBase<Key, Value>, 64, 512>::size(current_level);
            let mut idx: usize = 0;
            while idx < m {
                let remaining = m.wrapping_sub(idx);
                let group_size: usize = if remaining <= kMaxChildren {
                    remaining
                } else if remaining <= kMaxChildren + kMinKeys + 1 {
                    // Avoid leaving a trailing group with fewer than `kMinKeys + 1`
                    // children by splitting the last two groups evenly.
                    remaining / 2
                } else {
                    kMaxChildren
                };
                let parent = Self::AllocInternal(this);
                (*parent).base.num_keys = group_size.wrapping_sub(1) as u16;
                (*parent).children[0] =
                    *base_SmallVector_fb147::<*mut KnaMap_TreeNodeBase<Key, Value>, 64, 512>::op_index(
                        current_level,
                        idx,
                    );
                for j in 1..group_size {
                    let child = *base_SmallVector_fb147::<*mut KnaMap_TreeNodeBase<Key, Value>, 64, 512>::op_index(
                        current_level,
                        idx.wrapping_add(j),
                    );
                    *(&raw mut (*parent).children as *mut *mut KnaMap_TreeNodeBase<Key, Value>).add(j) = child;
                    Self::SetKey(parent, j.wrapping_sub(1), *Self::MinKey(child));
                }
                base_SmallVector_fb147::<*mut KnaMap_TreeNodeBase<Key, Value>, 64, 512>::push_back(
                    next_level,
                    parent as *mut KnaMap_TreeNodeBase<Key, Value>,
                );
                idx = idx.wrapping_add(group_size);
            }
            base_SmallVector_fb147::<*mut KnaMap_TreeNodeBase<Key, Value>, 64, 512>::base_op_assign_T_50da1::<
                { base_kInlineSize_092cb },
            >(current_level, next_level);
        }
        (*this).root_ =
            *base_SmallVector_fb147::<*mut KnaMap_TreeNodeBase<Key, Value>, 64, 512>::op_index(current_level, 0);
    }
}

impl maglev_KnaMap_4b547<u32, KnownNodeAspects_AvailableExpression> {
    #[inline]
    pub unsafe fn new_KnaMap_u32_AvailableExpression_ref(other: *const Self) -> Self {
        let this =
            Self { root_: (*other).root_, pool_: (*other).pool_, size_: (*other).size_, _of: std::marker::PhantomData };
        Self::AddRef(this.root_);
        this
    }

    #[inline]
    pub unsafe fn find_u32_ref(this: *const Self, k: *const u32) -> KnaMap_u32_AvailableExpression_const_iterator {
        Self::FindConstIterator_u32_ref(this, k)
    }

    #[inline]
    pub unsafe fn emplace_AvailableExpression(
        this: *mut Self,
        k: *const u32,
        args: *mut KnownNodeAspects_AvailableExpression,
    ) -> __Cr_pair_iterator_bool_10706 {
        let mut parts = Self::InsertImpl_AvailableExpression(this, k, args);
        let ptr = __Cr_get_T_610_8d36b::<*mut pair<u32, KnownNodeAspects_AvailableExpression>, bool>(&raw mut parts);
        let inserted =
            __Cr_get_T_610_04e97::<*mut pair<u32, KnownNodeAspects_AvailableExpression>, bool>(&raw mut parts);
        __Cr_pair_iterator_bool_10706::__Cr_new_T_T_155_a811d(
            <KnaMap_iterator<u32, KnownNodeAspects_AvailableExpression>>::new(*ptr),
            *inserted,
        )
    }

    #[inline]
    pub unsafe fn emplace(
        this: *mut Self,
        entry: *const pair<u32, KnownNodeAspects_AvailableExpression>,
    ) -> __Cr_pair_iterator_bool_10706 {
        let mut parts =
            Self::InsertImpl_AvailableExpression_ref(this, &raw const (*entry).first, &raw const (*entry).second);
        let ptr = __Cr_get_T_610_8d36b::<*mut pair<u32, KnownNodeAspects_AvailableExpression>, bool>(&raw mut parts);
        let inserted =
            __Cr_get_T_610_04e97::<*mut pair<u32, KnownNodeAspects_AvailableExpression>, bool>(&raw mut parts);
        __Cr_pair_iterator_bool_10706::__Cr_new_T_T_155_a811d(
            <KnaMap_iterator<u32, KnownNodeAspects_AvailableExpression>>::new(*ptr),
            *inserted,
        )
    }

    #[inline]
    pub unsafe fn erase_u32_ref(this: *mut Self, k: *const u32) -> usize {
        if (*this).root_.is_null() {
            return 0;
        }
        rt::local!(path, [KnaMap_u32_AvailableExpression_PathEntry; kMaxDepth]);
        let mut depth: usize = 0;
        let mut curr = (*this).root_;
        while !(*curr).is_leaf {
            let internal = curr as *mut maglev_KnaMap_InternalNode_aa5d7<u32, KnownNodeAspects_AvailableExpression>;
            let idx = Self::FindChildIndex_u32_ref(internal, k);
            *(path as *mut KnaMap_u32_AvailableExpression_PathEntry).add(depth) =
                KnaMap_u32_AvailableExpression_PathEntry {
                    parent: internal,
                    child_idx: idx as u16,
                    _of: std::marker::PhantomData,
                };
            depth = depth.wrapping_add(1);
            curr = *(&raw mut (*internal).children
                as *mut *mut KnaMap_TreeNodeBase<u32, KnownNodeAspects_AvailableExpression>)
                .add(idx);
        }
        let mut leaf = curr as *mut KnaMap_LeafNode<u32, KnownNodeAspects_AvailableExpression>;
        let pos = Self::LowerBound_u32_ref(leaf, k);
        if pos == (*leaf).base.num_keys as usize
            || *<KnaMap_LeafNode<u32, KnownNodeAspects_AvailableExpression>>::key(leaf, pos) != *k
        {
            return 0;
        }
        if depth == 0 || (*leaf).base.num_keys as usize > kMinKeys {
            if depth == 0 && (*leaf).base.num_keys == 1 {
                Self::Release(this, (*this).root_);
                (*this).root_ = std::ptr::null_mut::<KnaMap_TreeNodeBase<u32, KnownNodeAspects_AvailableExpression>>();
                (*this).size_ = 0;
                return 1;
            }
            leaf = Self::UnsharePathToLeaf(this, path as *mut KnaMap_u32_AvailableExpression_PathEntry, depth, leaf);
            let entries = <KnaMap_LeafNode<u32, KnownNodeAspects_AvailableExpression>>::entries(leaf);
            let count = (*leaf).base.num_keys as usize;
            let mut i = pos;
            while i.wrapping_add(1) < count {
                pair::<u32, KnownNodeAspects_AvailableExpression>::__Cr_op_assign_T_a1b69(
                    entries.add(i),
                    entries.add(i.wrapping_add(1)),
                );
                i = i.wrapping_add(1);
            }
            (*leaf).base.num_keys = count.wrapping_sub(1) as u16;
            (*this).size_ = (*this).size_.wrapping_sub(1);
            return 1;
        }
        Self::maglev_EraseIf_Lambda_Lambda_ref_382_ec9c9(
            this,
            &mut KnaMap_erase_Lambda::<u32, KnownNodeAspects_AvailableExpression, 8> {
                k,
                _of: std::marker::PhantomData,
            },
        )
    }

    /// Visits entries in ascending key order, erasing those for which
    /// `pred(const Key&, Value&)` returns true. `pred` may mutate `Value&` in
    /// place for surviving entries. Preserves shared leaves when no entry in a
    /// leaf is erased or modified.
    #[inline]
    pub unsafe fn maglev_EraseIf_Lambda_Lambda_ref_382_ec9c9(
        this: *mut Self,
        pred: *mut KnaMap_erase_Lambda<u32, KnownNodeAspects_AvailableExpression>,
    ) -> usize {
        if (*this).root_.is_null() {
            return 0;
        }
        let process_leaf = maglev_KnaMap_u32_AvailableExpression_EraseIf_Lambda_Lambda_385_63719 {
            pred,
            _of: std::marker::PhantomData,
        };
        if (*(*this).root_).is_leaf {
            let mut leaf = (*this).root_ as *mut KnaMap_LeafNode<u32, KnownNodeAspects_AvailableExpression>;
            let old_count = (*leaf).base.num_keys as usize;
            let write_idx = maglev_KnaMap_u32_AvailableExpression_EraseIf_Lambda_Lambda_385_63719::maglev_call_Lambda_LeafNode_ptr_ref_bool_Lambda_ref_const_385_1f32d(&raw const process_leaf, &raw mut leaf, (*leaf).base.ref_count == 1, &mut maglev_KnaMap_u32_AvailableExpression_EraseIf_Lambda_Lambda_438_df57e { this_: this, _of: std::marker::PhantomData });
            let erased = old_count.wrapping_sub(write_idx);
            if erased == 0 {
                return 0;
            }
            if write_idx == 0 {
                Self::Release(this, (*this).root_);
                (*this).root_ = std::ptr::null_mut::<KnaMap_TreeNodeBase<u32, KnownNodeAspects_AvailableExpression>>();
                (*this).size_ = 0;
                return erased;
            }
            (*leaf).base.num_keys = write_idx as u16;
            (*this).size_ = (*this).size_.wrapping_sub(erased as u32);
            return erased;
        }
        rt::local!(old_leaves, base_SmallVector_LeafNode_ptr_64_007d7);
        base_SmallVector_LeafNode_ptr_64_007d7::ctor::<{ base_kInlineSize_092cb }>(old_leaves);
        let _old_leaves = rt::guard(old_leaves);
        Self::CollectLeaves((*this).root_, old_leaves);
        rt::local!(out_leaves, base_SmallVector_LeafNode_ptr_64_007d7);
        base_SmallVector_LeafNode_ptr_64_007d7::ctor::<{ base_kInlineSize_092cb }>(out_leaves);
        let _out_leaves = rt::guard(out_leaves);
        let mut tree_detached = false;
        let mut leaf_idx: usize = 0;
        // Transfers ownership of all leaves from the internal tree to `old_leaves`
        // on the first mutation/erasure: increments each leaf's ref_count before
        // releasing `root_` (which drops the internal nodes' references), so leaves
        // exclusively owned by `*this` end up with `ref_count == 1`.
        let mut ensure_detached = maglev_KnaMap_u32_AvailableExpression_EraseIf_Lambda_Lambda_467_9386a {
            tree_detached: &raw mut tree_detached,
            old_leaves,
            this_: this,
            out_leaves,
            leaf_idx: &raw mut leaf_idx,
            _of: std::marker::PhantomData,
        };
        let old_total_size = (*this).size_ as usize;
        let mut new_total_size: usize = 0;
        while leaf_idx < base_SmallVector_LeafNode_ptr_64_007d7::size(old_leaves) {
            'next: {
                let mut leaf = *base_SmallVector_LeafNode_ptr_64_007d7::op_index(old_leaves, leaf_idx);
                let old_count = (*leaf).base.num_keys as usize;
                let write_idx = maglev_KnaMap_u32_AvailableExpression_EraseIf_Lambda_Lambda_385_63719::maglev_call_Lambda_LeafNode_ptr_ref_bool_Lambda_ref_const_385_6bbd8(&raw const process_leaf, &raw mut leaf, tree_detached && (*leaf).base.ref_count == 1, &mut maglev_KnaMap_u32_AvailableExpression_EraseIf_Lambda_Lambda_485_6cb8d { ensure_detached: &raw mut ensure_detached, this_: this, _of: std::marker::PhantomData });
                if write_idx == 0 {
                    maglev_KnaMap_u32_AvailableExpression_EraseIf_Lambda_Lambda_467_9386a::maglev_call_const_6a89b(
                        &raw const ensure_detached,
                    );
                    Self::Release(this, leaf as *mut KnaMap_TreeNodeBase<u32, KnownNodeAspects_AvailableExpression>);
                    break 'next;
                }
                if write_idx < old_count {
                    (*leaf).base.num_keys = write_idx as u16;
                }
                new_total_size = new_total_size.wrapping_add(write_idx);
                if tree_detached {
                    Self::AppendOrCoalesceLeaf(this, out_leaves, leaf);
                }
            }
            leaf_idx = leaf_idx.wrapping_add(1);
        }
        if !tree_detached {
            return 0;
        }
        Self::BuildTreeFromLeaves(this, out_leaves, new_total_size);
        old_total_size.wrapping_sub(new_total_size)
    }

    #[inline]
    pub unsafe fn maglev_EraseIf_Lambda_Lambda_ref_382_0561e(
        this: *mut Self,
        pred: *mut KnownNodeAspects_MergeForLoop_Lambda_329,
    ) -> usize {
        if (*this).root_.is_null() {
            return 0;
        }
        let process_leaf = maglev_KnaMap_u32_AvailableExpression_EraseIf_Lambda_Lambda_385_9539c {
            pred,
            _of: std::marker::PhantomData,
        };
        if (*(*this).root_).is_leaf {
            let mut leaf = (*this).root_ as *mut KnaMap_LeafNode<u32, KnownNodeAspects_AvailableExpression>;
            let old_count = (*leaf).base.num_keys as usize;
            let write_idx = maglev_KnaMap_u32_AvailableExpression_EraseIf_Lambda_Lambda_385_9539c::maglev_call_Lambda_LeafNode_ptr_ref_bool_Lambda_ref_const_385_d8ee0(&raw const process_leaf, &raw mut leaf, (*leaf).base.ref_count == 1, &mut maglev_KnaMap_u32_AvailableExpression_EraseIf_Lambda_Lambda_438_f247e { this_: this, _of: std::marker::PhantomData });
            let erased = old_count.wrapping_sub(write_idx);
            if erased == 0 {
                return 0;
            }
            if write_idx == 0 {
                Self::Release(this, (*this).root_);
                (*this).root_ = std::ptr::null_mut::<KnaMap_TreeNodeBase<u32, KnownNodeAspects_AvailableExpression>>();
                (*this).size_ = 0;
                return erased;
            }
            (*leaf).base.num_keys = write_idx as u16;
            (*this).size_ = (*this).size_.wrapping_sub(erased as u32);
            return erased;
        }
        rt::local!(old_leaves, base_SmallVector_LeafNode_ptr_64_007d7);
        base_SmallVector_LeafNode_ptr_64_007d7::ctor::<{ base_kInlineSize_092cb }>(old_leaves);
        let _old_leaves = rt::guard(old_leaves);
        Self::CollectLeaves((*this).root_, old_leaves);
        rt::local!(out_leaves, base_SmallVector_LeafNode_ptr_64_007d7);
        base_SmallVector_LeafNode_ptr_64_007d7::ctor::<{ base_kInlineSize_092cb }>(out_leaves);
        let _out_leaves = rt::guard(out_leaves);
        let mut tree_detached = false;
        let mut leaf_idx: usize = 0;
        // Transfers ownership of all leaves from the internal tree to `old_leaves`
        // on the first mutation/erasure: increments each leaf's ref_count before
        // releasing `root_` (which drops the internal nodes' references), so leaves
        // exclusively owned by `*this` end up with `ref_count == 1`.
        let mut ensure_detached = maglev_KnaMap_u32_AvailableExpression_EraseIf_Lambda_Lambda_467_6272b {
            tree_detached: &raw mut tree_detached,
            old_leaves,
            this_: this,
            out_leaves,
            leaf_idx: &raw mut leaf_idx,
            _of: std::marker::PhantomData,
        };
        let old_total_size = (*this).size_ as usize;
        let mut new_total_size: usize = 0;
        while leaf_idx < base_SmallVector_LeafNode_ptr_64_007d7::size(old_leaves) {
            'next: {
                let mut leaf = *base_SmallVector_LeafNode_ptr_64_007d7::op_index(old_leaves, leaf_idx);
                let old_count = (*leaf).base.num_keys as usize;
                let write_idx = maglev_KnaMap_u32_AvailableExpression_EraseIf_Lambda_Lambda_385_9539c::maglev_call_Lambda_LeafNode_ptr_ref_bool_Lambda_ref_const_385_fbd46(&raw const process_leaf, &raw mut leaf, tree_detached && (*leaf).base.ref_count == 1, &mut maglev_KnaMap_u32_AvailableExpression_EraseIf_Lambda_Lambda_485_8395f { ensure_detached: &raw mut ensure_detached, this_: this, _of: std::marker::PhantomData });
                if write_idx == 0 {
                    maglev_KnaMap_u32_AvailableExpression_EraseIf_Lambda_Lambda_467_6272b::maglev_call_const_6a89b(
                        &raw const ensure_detached,
                    );
                    Self::Release(this, leaf as *mut KnaMap_TreeNodeBase<u32, KnownNodeAspects_AvailableExpression>);
                    break 'next;
                }
                if write_idx < old_count {
                    (*leaf).base.num_keys = write_idx as u16;
                }
                new_total_size = new_total_size.wrapping_add(write_idx);
                if tree_detached {
                    Self::AppendOrCoalesceLeaf(this, out_leaves, leaf);
                }
            }
            leaf_idx = leaf_idx.wrapping_add(1);
        }
        if !tree_detached {
            return 0;
        }
        Self::BuildTreeFromLeaves(this, out_leaves, new_total_size);
        old_total_size.wrapping_sub(new_total_size)
    }

    /// Destructively merges `rhs` into `*this` in ascending key order (`rhs` must
    /// be a distinct `KnaMap` instance):
    /// - Keys in both maps: `merge(const Key&, Value& lhs, const Value& rhs)` may
    ///   mutate `lhs` and returns true to keep the entry, or false to erase it.
    ///   For `Value == ValueNode*`, if `merge` returns false and either value is
    ///   an Identity wrapper, `lhs` is updated to `lhs->UnwrapIdentities()` and
    ///   `merge` is retried with the unwrapped values. When `KeepLhsOnlyFunc` is
    ///   `NeverKeepLhsOnly`, `CanSkipSharedRange` skips shared roots and leaves
    ///   once value-type-specific survival and side-effect invariants are met.
    /// - Keys only in `*this`: `keep_lhs_only(const Key&, Value& lhs)` may mutate
    ///   `lhs` and returns true to keep the entry, or false to erase it.
    /// - Keys only in `rhs`: dropped.
    #[inline]
    pub unsafe fn DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_KnaMap_u32_AvailableExpression_ref(
        this: *mut Self,
        rhs: *const Self,
        merge: *mut KnownNodeAspects_Merge_Lambda_274,
        keep_lhs_only: *mut NeverKeepLhsOnly,
    ) {
        if (*this).root_.is_null() {
            return;
        }
        if (*rhs).root_.is_null() {
            Self::clear(this);
            return;
        }
        if Self::IsSharedWith(this, rhs)
            && Self::CanSkipSharedRange_1_0_const_iterator_Lambda(Self::begin(this), Self::end(this), merge)
        {
            return;
        }
        let mut rhs_it = Self::begin(rhs);
        let mut rhs_end = Self::end(rhs);
        let mut eval_entry = KnaMap_u32_AvailableExpression_DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_Lambda_551 {
            merge,
            _of: std::marker::PhantomData,
        };
        let process_leaf = KnaMap_u32_AvailableExpression_DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_Lambda_567 {
            rhs_it: &raw mut rhs_it,
            rhs_end: &raw mut rhs_end,
            eval_entry: &raw mut eval_entry,
            keep_lhs_only,
            _of: std::marker::PhantomData,
        };
        if (*(*this).root_).is_leaf {
            let mut leaf = (*this).root_ as *mut KnaMap_LeafNode<u32, KnownNodeAspects_AvailableExpression>;
            let old_count = (*leaf).base.num_keys as usize;
            let write_idx = KnaMap_u32_AvailableExpression_DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_Lambda_567::maglev_call_Lambda_LeafNode_ptr_ref_bool_Lambda_ref_const_567_02255(&raw const process_leaf, &raw mut leaf, (*leaf).base.ref_count == 1, &mut KnaMap_u32_AvailableExpression_DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_Lambda_638 { this_: this, _of: std::marker::PhantomData });
            if write_idx == old_count {
                return;
            }
            if write_idx == 0 {
                Self::Release(this, (*this).root_);
                (*this).root_ = std::ptr::null_mut::<KnaMap_TreeNodeBase<u32, KnownNodeAspects_AvailableExpression>>();
                (*this).size_ = 0;
                return;
            }
            (*leaf).base.num_keys = write_idx as u16;
            (*this).size_ = write_idx as u32;
            return;
        }
        rt::local!(old_leaves, base_SmallVector_LeafNode_ptr_64_007d7);
        base_SmallVector_LeafNode_ptr_64_007d7::ctor::<{ base_kInlineSize_092cb }>(old_leaves);
        let _old_leaves = rt::guard(old_leaves);
        Self::CollectLeaves((*this).root_, old_leaves);
        rt::local!(out_leaves, base_SmallVector_LeafNode_ptr_64_007d7);
        base_SmallVector_LeafNode_ptr_64_007d7::ctor::<{ base_kInlineSize_092cb }>(out_leaves);
        let _out_leaves = rt::guard(out_leaves);
        let mut tree_detached = false;
        let mut leaf_idx: usize = 0;
        let mut ensure_detached =
            KnaMap_u32_AvailableExpression_DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_Lambda_662 {
                tree_detached: &raw mut tree_detached,
                old_leaves,
                this_: this,
                out_leaves,
                leaf_idx: &raw mut leaf_idx,
                _of: std::marker::PhantomData,
            };
        let mut new_total_size: usize = 0;
        while leaf_idx < base_SmallVector_LeafNode_ptr_64_007d7::size(old_leaves) {
            'next: {
                let mut leaf = *base_SmallVector_LeafNode_ptr_64_007d7::op_index(old_leaves, leaf_idx);
                let old_count = (*leaf).base.num_keys as usize;
                let first_k = <KnaMap_LeafNode<u32, KnownNodeAspects_AvailableExpression>>::key(leaf, 0);
                while KnaMap_u32_AvailableExpression_const_iterator::op_ne(&raw const rhs_it, &raw const rhs_end)
                    && (*KnaMap_u32_AvailableExpression_const_iterator::op_arrow(&raw const rhs_it)).first < *first_k
                {
                    KnaMap_u32_AvailableExpression_const_iterator::maglev_op_inc_d4afb(&raw mut rhs_it);
                }
                if KnaMap_u32_AvailableExpression_const_iterator::op_ne(&raw const rhs_it, &raw const rhs_end)
                    && KnaMap_u32_AvailableExpression_const_iterator::CurrentLeaf(&raw const rhs_it)
                        == leaf as *const KnaMap_LeafNode<u32, KnownNodeAspects_AvailableExpression>
                    && Self::CanSkipSharedRange_1_0_1faa(
                        <KnaMap_LeafNode<u32, KnownNodeAspects_AvailableExpression>>::entries(leaf),
                        <KnaMap_LeafNode<u32, KnownNodeAspects_AvailableExpression>>::entries(leaf).add(old_count),
                        merge,
                    )
                {
                    KnaMap_u32_AvailableExpression_const_iterator::maglev_SkipCurrentLeaf_d4d0f(&raw mut rhs_it);
                    new_total_size = new_total_size.wrapping_add(old_count);
                    if tree_detached {
                        Self::AppendOrCoalesceLeaf(this, out_leaves, leaf);
                    }
                    break 'next;
                }
                let write_idx = KnaMap_u32_AvailableExpression_DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_Lambda_567::maglev_call_Lambda_LeafNode_ptr_ref_bool_Lambda_ref_const_567_01fb4(&raw const process_leaf, &raw mut leaf, tree_detached && (*leaf).base.ref_count == 1, &mut KnaMap_u32_AvailableExpression_DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_Lambda_694 { ensure_detached: &raw mut ensure_detached, this_: this, _of: std::marker::PhantomData });
                if write_idx == 0 {
                    KnaMap_u32_AvailableExpression_DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_Lambda_662::maglev_call_const_92365(&raw const ensure_detached);
                    Self::Release(this, leaf as *mut KnaMap_TreeNodeBase<u32, KnownNodeAspects_AvailableExpression>);
                    break 'next;
                }
                if write_idx < old_count {
                    (*leaf).base.num_keys = write_idx as u16;
                }
                new_total_size = new_total_size.wrapping_add(write_idx);
                if tree_detached {
                    Self::AppendOrCoalesceLeaf(this, out_leaves, leaf);
                }
            }
            leaf_idx = leaf_idx.wrapping_add(1);
        }
        if !tree_detached {
            return;
        }
        Self::BuildTreeFromLeaves(this, out_leaves, new_total_size);
    }

    #[inline]
    pub unsafe fn CanSkipSharedRange_1_0_1faa(
        first: *mut pair<u32, KnownNodeAspects_AvailableExpression>,
        last: *mut pair<u32, KnownNodeAspects_AvailableExpression>,
        merge: *mut KnownNodeAspects_Merge_Lambda_274,
    ) -> bool {
        let mut it = first;
        while it != last {
            let temp_val = (*it).second;
            if !KnownNodeAspects_Merge_Lambda_274::call(merge, (*it).first, temp_val, &raw const (*it).second) {
                return false;
            }
            it = it.add(1);
        }
        true
    }

    #[inline]
    pub unsafe fn CanSkipSharedRange_1_0_const_iterator_Lambda(
        first: KnaMap_u32_AvailableExpression_const_iterator,
        last: KnaMap_u32_AvailableExpression_const_iterator,
        merge: *mut KnownNodeAspects_Merge_Lambda_274,
    ) -> bool {
        let mut it = first;
        while KnaMap_u32_AvailableExpression_const_iterator::op_ne(&raw const it, &raw const last) {
            let temp_val = (*KnaMap_u32_AvailableExpression_const_iterator::op_arrow(&raw const it)).second;
            if !KnownNodeAspects_Merge_Lambda_274::call(
                merge,
                (*KnaMap_u32_AvailableExpression_const_iterator::op_arrow(&raw const it)).first,
                temp_val,
                &raw const (*KnaMap_u32_AvailableExpression_const_iterator::op_arrow(&raw const it)).second,
            ) {
                return false;
            }
            KnaMap_u32_AvailableExpression_const_iterator::maglev_op_inc_d4afb(&raw mut it);
        }
        true
    }

    #[inline]
    pub unsafe fn ValueEquals_AvailableExpression_ref(
        a: KnownNodeAspects_AvailableExpression,
        b: KnownNodeAspects_AvailableExpression,
    ) -> bool {
        a.op_eq(b)
    }

    #[inline]
    pub unsafe fn FindChildIndex_u32_ref(
        node: *const maglev_KnaMap_InternalNode_aa5d7<u32, KnownNodeAspects_AvailableExpression>,
        k: *const u32,
    ) -> usize {
        let mut i: usize = 0;
        let count = (*node).base.num_keys as usize;
        let keys = maglev_KnaMap_InternalNode_aa5d7::<u32, KnownNodeAspects_AvailableExpression>::keys_const(node);
        while i < count && *k >= *keys.add(i) {
            i = i.wrapping_add(1);
        }
        i
    }

    #[inline]
    pub unsafe fn LowerBound_u32_ref(
        leaf: *const KnaMap_LeafNode<u32, KnownNodeAspects_AvailableExpression>,
        k: *const u32,
    ) -> usize {
        let mut i: usize = 0;
        let count = (*leaf).base.num_keys as usize;
        let entries = <KnaMap_LeafNode<u32, KnownNodeAspects_AvailableExpression>>::entries_const(leaf);
        while i < count && (*entries.add(i)).first < *k {
            i = i.wrapping_add(1);
        }
        i
    }

    #[inline]
    pub unsafe fn FindConstIterator_u32_ref(
        this: *const Self,
        k: *const u32,
    ) -> KnaMap_u32_AvailableExpression_const_iterator {
        if (*this).root_.is_null() {
            return {
                rt::local!(v_1, KnaMap_u32_AvailableExpression_const_iterator);
                KnaMap_u32_AvailableExpression_const_iterator::ctor(v_1);
                *v_1
            };
        }
        let mut curr = (*this).root_ as *const KnaMap_TreeNodeBase<u32, KnownNodeAspects_AvailableExpression>;
        while !(*curr).is_leaf {
            let internal = curr as *const maglev_KnaMap_InternalNode_aa5d7<u32, KnownNodeAspects_AvailableExpression>;
            curr = *(&raw const (*internal).children
                as *const *mut KnaMap_TreeNodeBase<u32, KnownNodeAspects_AvailableExpression>)
                .add(Self::FindChildIndex_u32_ref(internal, k));
        }
        let leaf = curr as *const KnaMap_LeafNode<u32, KnownNodeAspects_AvailableExpression>;
        let pos = Self::LowerBound_u32_ref(leaf, k);
        if pos < (*leaf).base.num_keys as usize
            && *<KnaMap_LeafNode<u32, KnownNodeAspects_AvailableExpression>>::key(leaf, pos) == *k
        {
            return {
                rt::local!(v_2, KnaMap_u32_AvailableExpression_const_iterator);
                KnaMap_u32_AvailableExpression_const_iterator::ctor_LeafNode_ptr(v_2, leaf, pos as u16);
                *v_2
            };
        }
        {
            rt::local!(v_3, KnaMap_u32_AvailableExpression_const_iterator);
            KnaMap_u32_AvailableExpression_const_iterator::ctor(v_3);
            *v_3
        }
    }

    #[inline]
    pub unsafe fn InsertImpl_AvailableExpression_ref(
        this: *mut Self,
        k: *const u32,
        args: *const KnownNodeAspects_AvailableExpression,
    ) -> pair_7a99 {
        if (*this).root_.is_null() {
            let mut leaf = Self::AllocLeaf(this);
            let res = Self::maglev_InsertIntoNonFullLeaf_LeafNode_ptr_usize_T_T_1078_a4f2d(leaf, 0, k, args);
            (*this).root_ = leaf as *mut KnaMap_TreeNodeBase<u32, KnownNodeAspects_AvailableExpression>;
            (*this).size_ = 1;
            return pair_7a99::__Cr_new_T_T_155_a811d(res, true);
        }
        rt::local!(path, [KnaMap_u32_AvailableExpression_PathEntry; kMaxDepth]);
        let mut depth: usize = 0;
        let mut curr = (*this).root_;
        while !(*curr).is_leaf {
            let internal = curr as *mut maglev_KnaMap_InternalNode_aa5d7<u32, KnownNodeAspects_AvailableExpression>;
            let idx = Self::FindChildIndex_u32_ref(internal, k);
            *(path as *mut KnaMap_u32_AvailableExpression_PathEntry).add(depth) =
                KnaMap_u32_AvailableExpression_PathEntry {
                    parent: internal,
                    child_idx: idx as u16,
                    _of: std::marker::PhantomData,
                };
            depth = depth.wrapping_add(1);
            curr = *(&raw mut (*internal).children
                as *mut *mut KnaMap_TreeNodeBase<u32, KnownNodeAspects_AvailableExpression>)
                .add(idx);
        }
        let mut leaf = curr as *mut KnaMap_LeafNode<u32, KnownNodeAspects_AvailableExpression>;
        let pos = Self::LowerBound_u32_ref(leaf, k);
        leaf = Self::UnsharePathToLeaf(this, path as *mut KnaMap_u32_AvailableExpression_PathEntry, depth, leaf);
        if pos < (*leaf).base.num_keys as usize
            && *<KnaMap_LeafNode<u32, KnownNodeAspects_AvailableExpression>>::key(leaf, pos) == *k
        {
            return pair_7a99::__Cr_new_T_T_155_a811d(
                <KnaMap_LeafNode<u32, KnownNodeAspects_AvailableExpression>>::entries(leaf).add(pos),
                false,
            );
        }
        (*this).size_ = (*this).size_.wrapping_add(1);
        if (*leaf).base.num_keys < 8 {
            return pair_7a99::__Cr_new_T_T_155_a811d(
                Self::maglev_InsertIntoNonFullLeaf_LeafNode_ptr_usize_T_T_1078_a4f2d(leaf, pos, k, args),
                true,
            );
        }
        // Split full leaf into `leaf` (left) and `right`.
        let right = Self::AllocLeaf(this);
        let left_entries = <KnaMap_LeafNode<u32, KnownNodeAspects_AvailableExpression>>::entries(leaf);
        let right_entries = <KnaMap_LeafNode<u32, KnownNodeAspects_AvailableExpression>>::entries(right);
        let inserted_ptr: *mut pair<u32, KnownNodeAspects_AvailableExpression> = if pos <= kMinKeys {
            for i in 0..kMinKeys {
                rt::new_at(right_entries.add(i), *left_entries.add(kMinKeys.wrapping_add(i)));
            }
            (*right).base.num_keys = kMinKeys as u16;
            (*leaf).base.num_keys = kMinKeys as u16;
            Self::maglev_InsertIntoNonFullLeaf_LeafNode_ptr_usize_T_T_1078_a4f2d(leaf, pos, k, args)
        } else {
            let kSplit = kMinKeys + 1;
            let kRightInitial: usize = 8 - (kMinKeys + 1);
            for i in 0..kRightInitial {
                rt::new_at(right_entries.add(i), *left_entries.add(kSplit.wrapping_add(i)));
            }
            (*leaf).base.num_keys = kSplit as u16;
            (*right).base.num_keys = kRightInitial as u16;
            Self::maglev_InsertIntoNonFullLeaf_LeafNode_ptr_usize_T_T_1078_a4f2d(
                right,
                pos.wrapping_sub(kSplit),
                k,
                args,
            )
        };
        let mut up_key = *<KnaMap_LeafNode<u32, KnownNodeAspects_AvailableExpression>>::key(right, 0);
        let mut up_child = right as *mut KnaMap_TreeNodeBase<u32, KnownNodeAspects_AvailableExpression>;
        let mut d = (depth as i32).wrapping_sub(1);
        while d >= 0 {
            {
                let parent = (*(path as *mut KnaMap_u32_AvailableExpression_PathEntry).offset(d as isize)).parent;
                let idx =
                    (*(path as *mut KnaMap_u32_AvailableExpression_PathEntry).offset(d as isize)).child_idx as usize;
                let p_count = (*parent).base.num_keys as usize;
                if p_count < 8 {
                    let p_keys =
                        maglev_KnaMap_InternalNode_aa5d7::<u32, KnownNodeAspects_AvailableExpression>::keys(parent);
                    let mut i = p_count;
                    while i > idx {
                        Self::SetKey(parent, i, *p_keys.add(i.wrapping_sub(1)));
                        *(&raw mut (*parent).children
                            as *mut *mut KnaMap_TreeNodeBase<u32, KnownNodeAspects_AvailableExpression>)
                            .add(i.wrapping_add(1)) = *(&raw mut (*parent).children
                            as *mut *mut KnaMap_TreeNodeBase<u32, KnownNodeAspects_AvailableExpression>)
                            .add(i);
                        i = i.wrapping_sub(1);
                    }
                    Self::SetKey(parent, idx, up_key);
                    *(&raw mut (*parent).children
                        as *mut *mut KnaMap_TreeNodeBase<u32, KnownNodeAspects_AvailableExpression>)
                        .add(idx.wrapping_add(1)) = up_child;
                    (*parent).base.num_keys = p_count.wrapping_add(1) as u16;
                    return pair_7a99::__Cr_new_T_T_155_a811d(inserted_ptr, true);
                }
                // Split full InternalNode `parent`.
                rt::local!(tmp_keys_buf, rt::Align4<[i8; 36]>);
                let tmp_keys = launder::<*mut u32>(&raw mut (*tmp_keys_buf).0 as *mut u32);
                rt::local!(tmp_children, [*mut KnaMap_TreeNodeBase<u32, KnownNodeAspects_AvailableExpression>; 10]);
                let p_keys = maglev_KnaMap_InternalNode_aa5d7::<u32, KnownNodeAspects_AvailableExpression>::keys(parent)
                    as *const u32;
                for i in 0..idx {
                    rt::new_at(tmp_keys.add(i), *p_keys.add(i));
                    *(tmp_children as *mut *mut KnaMap_TreeNodeBase<u32, KnownNodeAspects_AvailableExpression>)
                        .add(i) = *(&raw mut (*parent).children
                        as *mut *mut KnaMap_TreeNodeBase<u32, KnownNodeAspects_AvailableExpression>)
                        .add(i);
                }
                *(tmp_children as *mut *mut KnaMap_TreeNodeBase<u32, KnownNodeAspects_AvailableExpression>).add(idx) =
                    *(&raw mut (*parent).children
                        as *mut *mut KnaMap_TreeNodeBase<u32, KnownNodeAspects_AvailableExpression>)
                        .add(idx);
                rt::new_at(tmp_keys.add(idx), up_key);
                *(tmp_children as *mut *mut KnaMap_TreeNodeBase<u32, KnownNodeAspects_AvailableExpression>)
                    .add(idx.wrapping_add(1)) = up_child;
                for i in idx..8 {
                    rt::new_at(tmp_keys.add(i.wrapping_add(1)), *p_keys.add(i));
                    *(tmp_children as *mut *mut KnaMap_TreeNodeBase<u32, KnownNodeAspects_AvailableExpression>)
                        .add(i.wrapping_add(2)) = *(&raw mut (*parent).children
                        as *mut *mut KnaMap_TreeNodeBase<u32, KnownNodeAspects_AvailableExpression>)
                        .add(i.wrapping_add(1));
                }
                (*parent).base.num_keys = kMinKeys as u16;
                for i in 0..kMinKeys {
                    Self::SetKey(parent, i, *tmp_keys.add(i));
                    *(&raw mut (*parent).children
                        as *mut *mut KnaMap_TreeNodeBase<u32, KnownNodeAspects_AvailableExpression>)
                        .add(i) = *(tmp_children
                        as *mut *mut KnaMap_TreeNodeBase<u32, KnownNodeAspects_AvailableExpression>)
                        .add(i);
                }
                (*parent).children[4] = (*tmp_children)[4];
                let right_internal = Self::AllocInternal(this);
                (*right_internal).base.num_keys = kMinKeys as u16;
                for i in 0..kMinKeys {
                    Self::SetKey(right_internal, i, *tmp_keys.add((kMinKeys + 1).wrapping_add(i)));
                    *(&raw mut (*right_internal).children
                        as *mut *mut KnaMap_TreeNodeBase<u32, KnownNodeAspects_AvailableExpression>)
                        .add(i) = *(tmp_children
                        as *mut *mut KnaMap_TreeNodeBase<u32, KnownNodeAspects_AvailableExpression>)
                        .add((kMinKeys + 1).wrapping_add(i));
                }
                (*right_internal).children[4] = (*tmp_children)[9];
                up_key = *tmp_keys.add(kMinKeys);
                up_child = right_internal as *mut KnaMap_TreeNodeBase<u32, KnownNodeAspects_AvailableExpression>;
            }
            d = d.wrapping_sub(1);
        }
        let _cmp = CmpLTImpl_usize_usize(depth.wrapping_add(1), kMaxDepth);
        rt::check!(_cmp, V8_Fatal, c"depth + 1 < kMaxDepth");
        let new_root = Self::AllocInternal(this);
        (*new_root).base.num_keys = 1;
        Self::SetKey(new_root, 0, up_key);
        (*new_root).children[0] = (*this).root_;
        (*new_root).children[1] = up_child;
        (*this).root_ = new_root as *mut KnaMap_TreeNodeBase<u32, KnownNodeAspects_AvailableExpression>;
        pair_7a99::__Cr_new_T_T_155_a811d(inserted_ptr, true)
    }

    #[inline]
    pub unsafe fn InsertImpl_AvailableExpression(
        this: *mut Self,
        k: *const u32,
        args: *mut KnownNodeAspects_AvailableExpression,
    ) -> pair_7a99 {
        if (*this).root_.is_null() {
            let mut leaf = Self::AllocLeaf(this);
            let res = Self::maglev_InsertIntoNonFullLeaf_LeafNode_ptr_usize_T_T_1078_85991(leaf, 0, k, args);
            (*this).root_ = leaf as *mut KnaMap_TreeNodeBase<u32, KnownNodeAspects_AvailableExpression>;
            (*this).size_ = 1;
            return pair_7a99::__Cr_new_T_T_155_a811d(res, true);
        }
        rt::local!(path, [KnaMap_u32_AvailableExpression_PathEntry; kMaxDepth]);
        let mut depth: usize = 0;
        let mut curr = (*this).root_;
        while !(*curr).is_leaf {
            let internal = curr as *mut maglev_KnaMap_InternalNode_aa5d7<u32, KnownNodeAspects_AvailableExpression>;
            let idx = Self::FindChildIndex_u32_ref(internal, k);
            *(path as *mut KnaMap_u32_AvailableExpression_PathEntry).add(depth) =
                KnaMap_u32_AvailableExpression_PathEntry {
                    parent: internal,
                    child_idx: idx as u16,
                    _of: std::marker::PhantomData,
                };
            depth = depth.wrapping_add(1);
            curr = *(&raw mut (*internal).children
                as *mut *mut KnaMap_TreeNodeBase<u32, KnownNodeAspects_AvailableExpression>)
                .add(idx);
        }
        let mut leaf = curr as *mut KnaMap_LeafNode<u32, KnownNodeAspects_AvailableExpression>;
        let pos = Self::LowerBound_u32_ref(leaf, k);
        leaf = Self::UnsharePathToLeaf(this, path as *mut KnaMap_u32_AvailableExpression_PathEntry, depth, leaf);
        if pos < (*leaf).base.num_keys as usize
            && *<KnaMap_LeafNode<u32, KnownNodeAspects_AvailableExpression>>::key(leaf, pos) == *k
        {
            return pair_7a99::__Cr_new_T_T_155_a811d(
                <KnaMap_LeafNode<u32, KnownNodeAspects_AvailableExpression>>::entries(leaf).add(pos),
                false,
            );
        }
        (*this).size_ = (*this).size_.wrapping_add(1);
        if (*leaf).base.num_keys < 8 {
            return pair_7a99::__Cr_new_T_T_155_a811d(
                Self::maglev_InsertIntoNonFullLeaf_LeafNode_ptr_usize_T_T_1078_85991(leaf, pos, k, args),
                true,
            );
        }
        // Split full leaf into `leaf` (left) and `right`.
        let right = Self::AllocLeaf(this);
        let left_entries = <KnaMap_LeafNode<u32, KnownNodeAspects_AvailableExpression>>::entries(leaf);
        let right_entries = <KnaMap_LeafNode<u32, KnownNodeAspects_AvailableExpression>>::entries(right);
        let inserted_ptr: *mut pair<u32, KnownNodeAspects_AvailableExpression> = if pos <= kMinKeys {
            for i in 0..kMinKeys {
                rt::new_at(right_entries.add(i), *left_entries.add(kMinKeys.wrapping_add(i)));
            }
            (*right).base.num_keys = kMinKeys as u16;
            (*leaf).base.num_keys = kMinKeys as u16;
            Self::maglev_InsertIntoNonFullLeaf_LeafNode_ptr_usize_T_T_1078_85991(leaf, pos, k, args)
        } else {
            let kSplit = kMinKeys + 1;
            let kRightInitial: usize = 8 - (kMinKeys + 1);
            for i in 0..kRightInitial {
                rt::new_at(right_entries.add(i), *left_entries.add(kSplit.wrapping_add(i)));
            }
            (*leaf).base.num_keys = kSplit as u16;
            (*right).base.num_keys = kRightInitial as u16;
            Self::maglev_InsertIntoNonFullLeaf_LeafNode_ptr_usize_T_T_1078_85991(
                right,
                pos.wrapping_sub(kSplit),
                k,
                args,
            )
        };
        let mut up_key = *<KnaMap_LeafNode<u32, KnownNodeAspects_AvailableExpression>>::key(right, 0);
        let mut up_child = right as *mut KnaMap_TreeNodeBase<u32, KnownNodeAspects_AvailableExpression>;
        let mut d = (depth as i32).wrapping_sub(1);
        while d >= 0 {
            {
                let parent = (*(path as *mut KnaMap_u32_AvailableExpression_PathEntry).offset(d as isize)).parent;
                let idx =
                    (*(path as *mut KnaMap_u32_AvailableExpression_PathEntry).offset(d as isize)).child_idx as usize;
                let p_count = (*parent).base.num_keys as usize;
                if p_count < 8 {
                    let p_keys =
                        maglev_KnaMap_InternalNode_aa5d7::<u32, KnownNodeAspects_AvailableExpression>::keys(parent);
                    let mut i = p_count;
                    while i > idx {
                        Self::SetKey(parent, i, *p_keys.add(i.wrapping_sub(1)));
                        *(&raw mut (*parent).children
                            as *mut *mut KnaMap_TreeNodeBase<u32, KnownNodeAspects_AvailableExpression>)
                            .add(i.wrapping_add(1)) = *(&raw mut (*parent).children
                            as *mut *mut KnaMap_TreeNodeBase<u32, KnownNodeAspects_AvailableExpression>)
                            .add(i);
                        i = i.wrapping_sub(1);
                    }
                    Self::SetKey(parent, idx, up_key);
                    *(&raw mut (*parent).children
                        as *mut *mut KnaMap_TreeNodeBase<u32, KnownNodeAspects_AvailableExpression>)
                        .add(idx.wrapping_add(1)) = up_child;
                    (*parent).base.num_keys = p_count.wrapping_add(1) as u16;
                    return pair_7a99::__Cr_new_T_T_155_a811d(inserted_ptr, true);
                }
                // Split full InternalNode `parent`.
                rt::local!(tmp_keys_buf, rt::Align4<[i8; 36]>);
                let tmp_keys = launder::<*mut u32>(&raw mut (*tmp_keys_buf).0 as *mut u32);
                rt::local!(tmp_children, [*mut KnaMap_TreeNodeBase<u32, KnownNodeAspects_AvailableExpression>; 10]);
                let p_keys = maglev_KnaMap_InternalNode_aa5d7::<u32, KnownNodeAspects_AvailableExpression>::keys(parent)
                    as *const u32;
                for i in 0..idx {
                    rt::new_at(tmp_keys.add(i), *p_keys.add(i));
                    *(tmp_children as *mut *mut KnaMap_TreeNodeBase<u32, KnownNodeAspects_AvailableExpression>)
                        .add(i) = *(&raw mut (*parent).children
                        as *mut *mut KnaMap_TreeNodeBase<u32, KnownNodeAspects_AvailableExpression>)
                        .add(i);
                }
                *(tmp_children as *mut *mut KnaMap_TreeNodeBase<u32, KnownNodeAspects_AvailableExpression>).add(idx) =
                    *(&raw mut (*parent).children
                        as *mut *mut KnaMap_TreeNodeBase<u32, KnownNodeAspects_AvailableExpression>)
                        .add(idx);
                rt::new_at(tmp_keys.add(idx), up_key);
                *(tmp_children as *mut *mut KnaMap_TreeNodeBase<u32, KnownNodeAspects_AvailableExpression>)
                    .add(idx.wrapping_add(1)) = up_child;
                for i in idx..8 {
                    rt::new_at(tmp_keys.add(i.wrapping_add(1)), *p_keys.add(i));
                    *(tmp_children as *mut *mut KnaMap_TreeNodeBase<u32, KnownNodeAspects_AvailableExpression>)
                        .add(i.wrapping_add(2)) = *(&raw mut (*parent).children
                        as *mut *mut KnaMap_TreeNodeBase<u32, KnownNodeAspects_AvailableExpression>)
                        .add(i.wrapping_add(1));
                }
                (*parent).base.num_keys = kMinKeys as u16;
                for i in 0..kMinKeys {
                    Self::SetKey(parent, i, *tmp_keys.add(i));
                    *(&raw mut (*parent).children
                        as *mut *mut KnaMap_TreeNodeBase<u32, KnownNodeAspects_AvailableExpression>)
                        .add(i) = *(tmp_children
                        as *mut *mut KnaMap_TreeNodeBase<u32, KnownNodeAspects_AvailableExpression>)
                        .add(i);
                }
                (*parent).children[4] = (*tmp_children)[4];
                let right_internal = Self::AllocInternal(this);
                (*right_internal).base.num_keys = kMinKeys as u16;
                for i in 0..kMinKeys {
                    Self::SetKey(right_internal, i, *tmp_keys.add((kMinKeys + 1).wrapping_add(i)));
                    *(&raw mut (*right_internal).children
                        as *mut *mut KnaMap_TreeNodeBase<u32, KnownNodeAspects_AvailableExpression>)
                        .add(i) = *(tmp_children
                        as *mut *mut KnaMap_TreeNodeBase<u32, KnownNodeAspects_AvailableExpression>)
                        .add((kMinKeys + 1).wrapping_add(i));
                }
                (*right_internal).children[4] = (*tmp_children)[9];
                up_key = *tmp_keys.add(kMinKeys);
                up_child = right_internal as *mut KnaMap_TreeNodeBase<u32, KnownNodeAspects_AvailableExpression>;
            }
            d = d.wrapping_sub(1);
        }
        let _cmp = CmpLTImpl_usize_usize(depth.wrapping_add(1), kMaxDepth);
        rt::check!(_cmp, V8_Fatal, c"depth + 1 < kMaxDepth");
        let new_root = Self::AllocInternal(this);
        (*new_root).base.num_keys = 1;
        Self::SetKey(new_root, 0, up_key);
        (*new_root).children[0] = (*this).root_;
        (*new_root).children[1] = up_child;
        (*this).root_ = new_root as *mut KnaMap_TreeNodeBase<u32, KnownNodeAspects_AvailableExpression>;
        pair_7a99::__Cr_new_T_T_155_a811d(inserted_ptr, true)
    }
}

impl KnaMap_ValueNode_ptr_NodeInfo {
    #[inline]
    pub unsafe fn ctor_Lambda(this: *mut Self, other: *const Self, mutate: *mut KnownNodeAspects_ctor_Lambda_773) {
        let made_1 = Self::new(other);
        rt::copy_bytes(this as *mut u8, &raw const made_1 as *const u8, 20usize);
        Self::maglev_MutateValues_Lambda_Lambda_ref_340_6ac76(this, mutate);
    }

    #[inline]
    pub unsafe fn op_assign_KnaMap_ValueNode_ptr_NodeInfo_ref(this: *mut Self, other: *const Self) -> *mut Self {
        if this as *const Self != other {
            Self::AddRef((*other).root_);
            Self::maglev_Release_TreeNodeBase_ptr_9e417(this, (*this).root_);
            (*this).root_ = (*other).root_;
            (*this).pool_ = (*other).pool_;
            (*this).size_ = (*other).size_;
        }
        this
    }

    #[inline]
    pub unsafe fn find_ValueNode_ptr_ref(
        this: *mut Self,
        k: *const *mut ValueNode,
    ) -> KnaMap_iterator<*mut ValueNode, NodeInfo> {
        <KnaMap_iterator<*mut ValueNode, NodeInfo>>::new(Self::FindMutableEntry_ValueNode_ptr_ref(this, k))
    }

    #[inline]
    pub unsafe fn try_emplace(this: *mut Self, k: *const *mut ValueNode) -> __Cr_pair_iterator_bool_5d894 {
        let mut parts = Self::maglev_InsertImpl_ValueNode_ptr_ref_1098_0abcf(this, k);
        let ptr = __Cr_get_T_610_8d36b::<*mut pair<*mut ValueNode, NodeInfo>, bool>(&raw mut parts);
        let inserted = __Cr_get_T_610_04e97::<*mut pair<*mut ValueNode, NodeInfo>, bool>(&raw mut parts);
        __Cr_pair_iterator_bool_5d894::__Cr_new_T_T_155_a811d(
            <KnaMap_iterator<*mut ValueNode, NodeInfo>>::new(*ptr),
            *inserted,
        )
    }

    #[inline]
    pub unsafe fn maglev_MutateValues_Lambda_Lambda_ref_340_6ac76(
        this: *mut Self,
        fn_: *mut KnownNodeAspects_ctor_Lambda_773,
    ) {
        if (*this).root_.is_null() {
            return;
        }
        rt::local!(path, [KnaMap_ValueNode_ptr_NodeInfo_PathEntry; kMaxDepth]);
        Self::maglev_MutateValuesRec_Lambda_TreeNodeBase_ptr_PathEntry_ptr_usize_bool_Lambd_dbe43(
            this,
            (*this).root_,
            path as *mut KnaMap_ValueNode_ptr_NodeInfo_PathEntry,
            0,
            /* path_unshared= */ true,
            fn_,
        );
    }

    #[inline]
    pub unsafe fn maglev_MutateValues_Lambda_Lambda_ref_340_7d9fb(
        this: *mut Self,
        fn_: *mut KnownNodeAspects_OnSideEffect_Lambda,
    ) {
        if (*this).root_.is_null() {
            return;
        }
        rt::local!(path, [KnaMap_ValueNode_ptr_NodeInfo_PathEntry; kMaxDepth]);
        Self::maglev_MutateValuesRec_Lambda_TreeNodeBase_ptr_PathEntry_ptr_usize_bool_Lambd_78c5e(
            this,
            (*this).root_,
            path as *mut KnaMap_ValueNode_ptr_NodeInfo_PathEntry,
            0,
            /* path_unshared= */ true,
            fn_,
        );
    }

    #[inline]
    pub unsafe fn maglev_MutateValues_Lambda_Lambda_ref_340_d45e6(
        this: *mut Self,
        fn_: *mut KnownNodeAspects_MarkMapsStaleIfAny_Lambda<
            KnownNodeAspects_ClearUnstableNodeAspectsForElementsTransition_Lambda_680,
        >,
    ) {
        if (*this).root_.is_null() {
            return;
        }
        rt::local!(path, [KnaMap_ValueNode_ptr_NodeInfo_PathEntry; kMaxDepth]);
        Self::maglev_MutateValuesRec_Lambda_TreeNodeBase_ptr_PathEntry_ptr_usize_bool_Lambd_d0c9a(
            this,
            (*this).root_,
            path as *mut KnaMap_ValueNode_ptr_NodeInfo_PathEntry,
            0,
            /* path_unshared= */ true,
            fn_,
        );
    }

    #[inline]
    pub unsafe fn maglev_MutateValues_Lambda_Lambda_ref_340_f0838(
        this: *mut Self,
        fn_: *mut KnownNodeAspects_MarkMapsStaleIfAny_Lambda<KnownNodeAspects_MarkSingleMapAsStale_Lambda>,
    ) {
        if (*this).root_.is_null() {
            return;
        }
        rt::local!(path, [KnaMap_ValueNode_ptr_NodeInfo_PathEntry; kMaxDepth]);
        Self::maglev_MutateValuesRec_Lambda_TreeNodeBase_ptr_PathEntry_ptr_usize_bool_Lambd_19023(
            this,
            (*this).root_,
            path as *mut KnaMap_ValueNode_ptr_NodeInfo_PathEntry,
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
    pub unsafe fn maglev_RemapKeys_Lambda_ref_Lambda_Lambda_ref_Lambda_ref_351_13298(
        this: *mut Self,
        remap_key: *mut KnownNodeAspects_UnwrapIdentitiesAndPhisInKeys_Lambda_470,
        combine: *mut KnownNodeAspects_UnwrapIdentitiesAndPhisInKeys_Lambda_479,
    ) {
        if (*this).root_.is_null() {
            return;
        }
        let mut any_changed = false;
        let mut begin_1 = Self::begin(this);
        let end_1 = Self::end(this);
        while KnaMap_ValueNode_ptr_NodeInfo_const_iterator::op_ne(&raw const begin_1, &raw const end_1) {
            let parts = KnaMap_ValueNode_ptr_NodeInfo_const_iterator::op_deref(&raw const begin_1);
            let k = __Cr_get_T_604_b0417::<*mut ValueNode, NodeInfo>(parts);
            if KnownNodeAspects_UnwrapIdentitiesAndPhisInKeys_Lambda_470::call(remap_key, *k) != *k {
                any_changed = true;
                break;
            }
            KnaMap_ValueNode_ptr_NodeInfo_const_iterator::maglev_op_inc_c8a69(&raw mut begin_1);
        }
        if !any_changed {
            return;
        }
        let mut remapped = Self::new_Pool_ptr((*this).pool_);
        let _remapped = rt::guard(&raw mut remapped);
        let mut begin_2 = Self::begin(this);
        let end_2 = Self::end(this);
        while KnaMap_ValueNode_ptr_NodeInfo_const_iterator::op_ne(&raw const begin_2, &raw const end_2) {
            let parts_2 = KnaMap_ValueNode_ptr_NodeInfo_const_iterator::op_deref(&raw const begin_2);
            let k = __Cr_get_T_604_b0417::<*mut ValueNode, NodeInfo>(parts_2);
            let v = __Cr_get_T_604_94f2d::<*mut ValueNode, NodeInfo>(parts_2);
            let mut parts_3 = Self::try_emplace_T(
                &raw mut remapped,
                &KnownNodeAspects_UnwrapIdentitiesAndPhisInKeys_Lambda_470::call(remap_key, *k),
                v,
            );
            let it = __Cr_get_T_610_8d36b::<KnaMap_iterator<*mut ValueNode, NodeInfo>, bool>(&raw mut parts_3);
            let inserted = __Cr_get_T_610_04e97::<KnaMap_iterator<*mut ValueNode, NodeInfo>, bool>(&raw mut parts_3);
            if !*inserted {
                KnownNodeAspects_UnwrapIdentitiesAndPhisInKeys_Lambda_479::call(
                    combine,
                    &raw mut (*(*it).op_arrow()).second,
                    v,
                );
            }
            KnaMap_ValueNode_ptr_NodeInfo_const_iterator::maglev_op_inc_c8a69(&raw mut begin_2);
        }
        Self::op_assign(this, &raw mut remapped);
    }

    #[inline]
    pub unsafe fn DestructivelyMergeWith_Lambda_NeverKeepLhsOnly(
        this: *mut Self,
        rhs: *const Self,
        merge: *mut KnownNodeAspects_Merge_Lambda_261,
        keep_lhs_only: *mut NeverKeepLhsOnly,
    ) {
        if (*this).root_.is_null() {
            return;
        }
        if (*rhs).root_.is_null() {
            Self::maglev_clear_7782b(this);
            return;
        }
        if Self::IsSharedWith(this, rhs)
            && Self::CanSkipSharedRange_1_0_const_iterator_Lambda(Self::begin(this), Self::end(this), merge)
        {
            return;
        }
        let mut rhs_it = Self::begin(rhs);
        let mut rhs_end = Self::end(rhs);
        let mut eval_entry = KnaMap_ValueNode_ptr_NodeInfo_DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_Lambda_551 {
            merge,
            _of: std::marker::PhantomData,
        };
        let process_leaf = KnaMap_ValueNode_ptr_NodeInfo_DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_Lambda_567 {
            rhs_it: &raw mut rhs_it,
            rhs_end: &raw mut rhs_end,
            eval_entry: &raw mut eval_entry,
            keep_lhs_only,
            _of: std::marker::PhantomData,
        };
        if (*(*this).root_).is_leaf {
            let mut leaf = (*this).root_ as *mut KnaMap_ValueNode_ptr_NodeInfo_LeafNode;
            let old_count = (*leaf).base.num_keys as usize;
            let write_idx = KnaMap_ValueNode_ptr_NodeInfo_DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_Lambda_567::maglev_call_Lambda_LeafNode_ptr_ref_bool_Lambda_ref_const_567_c0d20(&raw const process_leaf, &raw mut leaf, (*leaf).base.ref_count == 1, &mut KnaMap_ValueNode_ptr_NodeInfo_DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_Lambda_638 { this_: this, _of: std::marker::PhantomData });
            if write_idx == old_count {
                return;
            }
            if write_idx == 0 {
                Self::maglev_Release_TreeNodeBase_ptr_9e417(this, (*this).root_);
                (*this).root_ = std::ptr::null_mut::<KnaMap_TreeNodeBase<*mut ValueNode, NodeInfo>>();
                (*this).size_ = 0;
                return;
            }
            (*leaf).base.num_keys = write_idx as u16;
            (*this).size_ = write_idx as u32;
            return;
        }
        rt::local!(old_leaves, base_SmallVector_LeafNode_ptr_64_f7774);
        base_SmallVector_LeafNode_ptr_64_f7774::ctor::<{ base_kInlineSize_092cb }>(old_leaves);
        let _old_leaves = rt::guard(old_leaves);
        Self::CollectLeaves((*this).root_, old_leaves);
        rt::local!(out_leaves, base_SmallVector_LeafNode_ptr_64_f7774);
        base_SmallVector_LeafNode_ptr_64_f7774::ctor::<{ base_kInlineSize_092cb }>(out_leaves);
        let _out_leaves = rt::guard(out_leaves);
        let mut tree_detached = false;
        let mut leaf_idx: usize = 0;
        let mut ensure_detached =
            KnaMap_ValueNode_ptr_NodeInfo_DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_Lambda_662 {
                tree_detached: &raw mut tree_detached,
                old_leaves,
                this_: this,
                out_leaves,
                leaf_idx: &raw mut leaf_idx,
                _of: std::marker::PhantomData,
            };
        let mut new_total_size: usize = 0;
        while leaf_idx < base_SmallVector_LeafNode_ptr_64_f7774::size(old_leaves) {
            'next: {
                let mut leaf = *base_SmallVector_LeafNode_ptr_64_f7774::op_index(old_leaves, leaf_idx);
                let old_count = (*leaf).base.num_keys as usize;
                let first_k = KnaMap_ValueNode_ptr_NodeInfo_LeafNode::key(leaf, 0);
                while KnaMap_ValueNode_ptr_NodeInfo_const_iterator::op_ne(&raw const rhs_it, &raw const rhs_end)
                    && (*KnaMap_ValueNode_ptr_NodeInfo_const_iterator::op_arrow(&raw const rhs_it)).first < *first_k
                {
                    KnaMap_ValueNode_ptr_NodeInfo_const_iterator::maglev_op_inc_c8a69(&raw mut rhs_it);
                }
                if KnaMap_ValueNode_ptr_NodeInfo_const_iterator::op_ne(&raw const rhs_it, &raw const rhs_end)
                    && KnaMap_ValueNode_ptr_NodeInfo_const_iterator::CurrentLeaf(&raw const rhs_it)
                        == leaf as *const KnaMap_ValueNode_ptr_NodeInfo_LeafNode
                    && Self::CanSkipSharedRange_1_0_cff3(
                        KnaMap_ValueNode_ptr_NodeInfo_LeafNode::entries(leaf),
                        KnaMap_ValueNode_ptr_NodeInfo_LeafNode::entries(leaf).add(old_count),
                        merge,
                    )
                {
                    KnaMap_ValueNode_ptr_NodeInfo_const_iterator::maglev_SkipCurrentLeaf_5b805(&raw mut rhs_it);
                    new_total_size = new_total_size.wrapping_add(old_count);
                    if tree_detached {
                        Self::maglev_AppendOrCoalesceLeaf_SmallVector_LeafNode_ptr_64_ref_LeafNode_ptr_b39fb(
                            this, out_leaves, leaf,
                        );
                    }
                    break 'next;
                }
                let write_idx = KnaMap_ValueNode_ptr_NodeInfo_DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_Lambda_567::maglev_call_Lambda_LeafNode_ptr_ref_bool_Lambda_ref_const_567_55db6(&raw const process_leaf, &raw mut leaf, tree_detached && (*leaf).base.ref_count == 1, &mut KnaMap_ValueNode_ptr_NodeInfo_DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_Lambda_694 { ensure_detached: &raw mut ensure_detached, this_: this, _of: std::marker::PhantomData });
                if write_idx == 0 {
                    KnaMap_ValueNode_ptr_NodeInfo_DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_Lambda_662::maglev_call_const_3a3d9(&raw const ensure_detached);
                    Self::maglev_Release_TreeNodeBase_ptr_9e417(
                        this,
                        leaf as *mut KnaMap_TreeNodeBase<*mut ValueNode, NodeInfo>,
                    );
                    break 'next;
                }
                if write_idx < old_count {
                    (*leaf).base.num_keys = write_idx as u16;
                }
                new_total_size = new_total_size.wrapping_add(write_idx);
                if tree_detached {
                    Self::maglev_AppendOrCoalesceLeaf_SmallVector_LeafNode_ptr_64_ref_LeafNode_ptr_b39fb(
                        this, out_leaves, leaf,
                    );
                }
            }
            leaf_idx = leaf_idx.wrapping_add(1);
        }
        if !tree_detached {
            return;
        }
        Self::BuildTreeFromLeaves(this, out_leaves, new_total_size);
    }

    /// Returns true iff every entry `(k, a_val)` in `*this` (excluding entries
    /// where `is_empty(a_val)` is true) has a matching key `k` in `bs` with
    /// `compare(a_val, b_val)` returning true. Requires `compare(v, v) == true`
    /// (reflexivity) so shared subtrees and leaves can be skipped in O(1).
    #[inline]
    pub unsafe fn Includes_fn_fn(
        this: *const Self,
        bs: *const Self,
        compare: Option<unsafe fn(*const NodeInfo, *const NodeInfo) -> bool>,
        is_empty: Option<unsafe fn(*const NodeInfo) -> bool>,
    ) -> bool {
        if Self::IsSharedWith(this, bs) {
            return true;
        }
        let mut a = Self::begin(this);
        let mut b = Self::begin(bs);
        while KnaMap_ValueNode_ptr_NodeInfo_const_iterator::op_ne(&raw const a, &Self::end(this)) {
            if KnaMap_ValueNode_ptr_NodeInfo_const_iterator::op_ne(&raw const b, &Self::end(bs))
                && KnaMap_ValueNode_ptr_NodeInfo_const_iterator::CurrentLeaf(&raw const a)
                    == KnaMap_ValueNode_ptr_NodeInfo_const_iterator::CurrentLeaf(&raw const b)
                && KnaMap_ValueNode_ptr_NodeInfo_const_iterator::CurrentIndex(&raw const a)
                    == KnaMap_ValueNode_ptr_NodeInfo_const_iterator::CurrentIndex(&raw const b)
            {
                KnaMap_ValueNode_ptr_NodeInfo_const_iterator::maglev_SkipCurrentLeaf_5b805(&raw mut a);
                KnaMap_ValueNode_ptr_NodeInfo_const_iterator::maglev_SkipCurrentLeaf_5b805(&raw mut b);
                continue;
            }
            if rt::known(is_empty)(
                &raw const (*KnaMap_ValueNode_ptr_NodeInfo_const_iterator::op_arrow(&raw const a)).second,
            ) {
                KnaMap_ValueNode_ptr_NodeInfo_const_iterator::maglev_op_inc_c8a69(&raw mut a);
                continue;
            }
            if KnaMap_ValueNode_ptr_NodeInfo_const_iterator::op_eq(&raw const b, &Self::end(bs)) {
                return false;
            }
            while (*KnaMap_ValueNode_ptr_NodeInfo_const_iterator::op_arrow(&raw const b)).first
                < (*KnaMap_ValueNode_ptr_NodeInfo_const_iterator::op_arrow(&raw const a)).first
            {
                KnaMap_ValueNode_ptr_NodeInfo_const_iterator::maglev_op_inc_c8a69(&raw mut b);
                if KnaMap_ValueNode_ptr_NodeInfo_const_iterator::op_eq(&raw const b, &Self::end(bs)) {
                    return false;
                }
            }
            if (*KnaMap_ValueNode_ptr_NodeInfo_const_iterator::op_arrow(&raw const a)).first
                != (*KnaMap_ValueNode_ptr_NodeInfo_const_iterator::op_arrow(&raw const b)).first
            {
                return false;
            }
            if !rt::known(compare)(
                &raw const (*KnaMap_ValueNode_ptr_NodeInfo_const_iterator::op_arrow(&raw const a)).second,
                &raw const (*KnaMap_ValueNode_ptr_NodeInfo_const_iterator::op_arrow(&raw const b)).second,
            ) {
                return false;
            }
            KnaMap_ValueNode_ptr_NodeInfo_const_iterator::maglev_op_inc_c8a69(&raw mut a);
            KnaMap_ValueNode_ptr_NodeInfo_const_iterator::maglev_op_inc_c8a69(&raw mut b);
        }
        true
    }

    #[inline]
    pub unsafe fn CanSkipSharedRange_1_0_cff3(
        first: *mut pair<*mut ValueNode, NodeInfo>,
        last: *mut pair<*mut ValueNode, NodeInfo>,
        merge: *mut KnownNodeAspects_Merge_Lambda_261,
    ) -> bool {
        // When two control-flow paths share the exact same `node_infos_` tree or
        // leaf, merging any entry `(k, v)` with itself is idempotent and retains
        // the entry unless `v.no_info_available()` is true. However,
        // `KnownNodeAspects::Merge` has a side-effecting callback on the merge
        // lambda (`side_effects_require_invalidation_ |= ...`) whenever an entry
        // has unstable non-stale maps, so we must invoke `merge` on at least one
        // such entry to preserve that flag.
        if (*v8_flags.p()).trace_maglev_kna.to_bool() {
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
            KnownNodeAspects_Merge_Lambda_261::call(
                merge,
                (*unstable_entry).first,
                &raw mut temp_val,
                &raw const (*unstable_entry).second,
            );
        }
        true
    }

    #[inline]
    pub unsafe fn CanSkipSharedRange_1_0_const_iterator_Lambda(
        first: KnaMap_ValueNode_ptr_NodeInfo_const_iterator,
        last: KnaMap_ValueNode_ptr_NodeInfo_const_iterator,
        merge: *mut KnownNodeAspects_Merge_Lambda_261,
    ) -> bool {
        // When two control-flow paths share the exact same `node_infos_` tree or
        // leaf, merging any entry `(k, v)` with itself is idempotent and retains
        // the entry unless `v.no_info_available()` is true. However,
        // `KnownNodeAspects::Merge` has a side-effecting callback on the merge
        // lambda (`side_effects_require_invalidation_ |= ...`) whenever an entry
        // has unstable non-stale maps, so we must invoke `merge` on at least one
        // such entry to preserve that flag.
        if (*v8_flags.p()).trace_maglev_kna.to_bool() {
            return false;
        }
        let mut unstable_entry: *const pair<*mut ValueNode, NodeInfo> =
            std::ptr::null::<pair<*mut ValueNode, NodeInfo>>();
        let mut it = first;
        while KnaMap_ValueNode_ptr_NodeInfo_const_iterator::op_ne(&raw const it, &raw const last) {
            if NodeInfo::no_info_available(
                &raw const (*KnaMap_ValueNode_ptr_NodeInfo_const_iterator::op_arrow(&raw const it)).second,
            ) {
                return false;
            }
            if unstable_entry.is_null()
                && NodeInfo::any_map_is_unstable(
                    &raw const (*KnaMap_ValueNode_ptr_NodeInfo_const_iterator::op_arrow(&raw const it)).second,
                )
                && !NodeInfo::maps_are_stale(
                    &raw const (*KnaMap_ValueNode_ptr_NodeInfo_const_iterator::op_arrow(&raw const it)).second,
                )
            {
                unstable_entry = KnaMap_ValueNode_ptr_NodeInfo_const_iterator::op_deref(&raw const it);
            }
            KnaMap_ValueNode_ptr_NodeInfo_const_iterator::maglev_op_inc_c8a69(&raw mut it);
        }
        if !unstable_entry.is_null() {
            let mut temp_val = (*unstable_entry).second;
            KnownNodeAspects_Merge_Lambda_261::call(
                merge,
                (*unstable_entry).first,
                &raw mut temp_val,
                &raw const (*unstable_entry).second,
            );
        }
        true
    }

    #[inline]
    pub unsafe fn ValueEquals(a: *const NodeInfo, b: *const NodeInfo) -> bool { NodeInfo::op_eq(a, b) }

    #[inline]
    pub unsafe fn FindMutableEntry_ValueNode_ptr_ref(
        this: *mut Self,
        k: *const *mut ValueNode,
    ) -> *mut pair<*mut ValueNode, NodeInfo> {
        if (*this).root_.is_null() {
            return std::ptr::null_mut::<pair<*mut ValueNode, NodeInfo>>();
        }
        rt::local!(path, [KnaMap_ValueNode_ptr_NodeInfo_PathEntry; kMaxDepth]);
        let mut depth: usize = 0;
        let mut curr = (*this).root_;
        while !(*curr).is_leaf {
            let internal = curr as *mut maglev_KnaMap_InternalNode_12389<*mut ValueNode, NodeInfo>;
            let idx = Self::FindChildIndex_ValueNode_ptr_ref(internal, k);
            *(path as *mut KnaMap_ValueNode_ptr_NodeInfo_PathEntry).add(depth) =
                KnaMap_ValueNode_ptr_NodeInfo_PathEntry {
                    parent: internal,
                    child_idx: idx as u16,
                    _of: std::marker::PhantomData,
                };
            depth = depth.wrapping_add(1);
            curr = *(&raw mut (*internal).children as *mut *mut KnaMap_TreeNodeBase<*mut ValueNode, NodeInfo>).add(idx);
        }
        let mut leaf = curr as *mut KnaMap_ValueNode_ptr_NodeInfo_LeafNode;
        let pos = Self::LowerBound_ValueNode_ptr_ref(leaf, k);
        if pos == (*leaf).base.num_keys as usize || *KnaMap_ValueNode_ptr_NodeInfo_LeafNode::key(leaf, pos) != *k {
            return std::ptr::null_mut::<pair<*mut ValueNode, NodeInfo>>();
        }
        leaf = Self::maglev_UnsharePathToLeaf_PathEntry_ptr_usize_LeafNode_ptr_d71c1(
            this,
            path as *mut KnaMap_ValueNode_ptr_NodeInfo_PathEntry,
            depth,
            leaf,
        );
        KnaMap_ValueNode_ptr_NodeInfo_LeafNode::entries(leaf).add(pos)
    }

    #[inline]
    pub unsafe fn maglev_InsertIntoNonFullLeaf_LeafNode_ptr_usize_ValueNode_ptr_ref_1078_3ca40(
        leaf: *mut KnaMap_ValueNode_ptr_NodeInfo_LeafNode,
        pos: usize,
        k: *const *mut ValueNode,
    ) -> *mut pair<*mut ValueNode, NodeInfo> {
        let entries = KnaMap_ValueNode_ptr_NodeInfo_LeafNode::entries(leaf);
        let count = (*leaf).base.num_keys as usize;
        if pos < count {
            rt::new_at(entries.add(count), *entries.add(count.wrapping_sub(1)));
            let mut i = count.wrapping_sub(1);
            while i > pos {
                pair::<*mut ValueNode, NodeInfo>::__Cr_op_assign_T_a1b69(
                    entries.add(i),
                    entries.add(i.wrapping_sub(1)),
                );
                i = i.wrapping_sub(1);
            }
        }
        let res = entries.add(pos);
        pair::<*mut ValueNode, NodeInfo>::ctor_ValueNode_ptr_ref(
            res,
            piecewise_construct,
            __Cr_forward_as_tuple_T_1154_3845f::<*const *mut ValueNode>(k),
            forward_as_tuple(),
        );
        (*leaf).base.num_keys = count.wrapping_add(1) as u16;
        res
    }

    #[inline]
    pub unsafe fn maglev_InsertImpl_ValueNode_ptr_ref_1098_0abcf(
        this: *mut Self,
        k: *const *mut ValueNode,
    ) -> pair_673a {
        if (*this).root_.is_null() {
            let mut leaf = Self::AllocLeaf(this);
            let res = Self::maglev_InsertIntoNonFullLeaf_LeafNode_ptr_usize_ValueNode_ptr_ref_1078_3ca40(leaf, 0, k);
            (*this).root_ = leaf as *mut KnaMap_TreeNodeBase<*mut ValueNode, NodeInfo>;
            (*this).size_ = 1;
            return pair_673a::__Cr_new_T_T_155_a811d(res, true);
        }
        rt::local!(path, [KnaMap_ValueNode_ptr_NodeInfo_PathEntry; kMaxDepth]);
        let mut depth: usize = 0;
        let mut curr = (*this).root_;
        while !(*curr).is_leaf {
            let internal = curr as *mut maglev_KnaMap_InternalNode_12389<*mut ValueNode, NodeInfo>;
            let idx = Self::FindChildIndex_ValueNode_ptr_ref(internal, k);
            *(path as *mut KnaMap_ValueNode_ptr_NodeInfo_PathEntry).add(depth) =
                KnaMap_ValueNode_ptr_NodeInfo_PathEntry {
                    parent: internal,
                    child_idx: idx as u16,
                    _of: std::marker::PhantomData,
                };
            depth = depth.wrapping_add(1);
            curr = *(&raw mut (*internal).children as *mut *mut KnaMap_TreeNodeBase<*mut ValueNode, NodeInfo>).add(idx);
        }
        let mut leaf = curr as *mut KnaMap_ValueNode_ptr_NodeInfo_LeafNode;
        let pos = Self::LowerBound_ValueNode_ptr_ref(leaf, k);
        leaf = Self::maglev_UnsharePathToLeaf_PathEntry_ptr_usize_LeafNode_ptr_d71c1(
            this,
            path as *mut KnaMap_ValueNode_ptr_NodeInfo_PathEntry,
            depth,
            leaf,
        );
        if pos < (*leaf).base.num_keys as usize && *KnaMap_ValueNode_ptr_NodeInfo_LeafNode::key(leaf, pos) == *k {
            return pair_673a::__Cr_new_T_T_155_a811d(
                KnaMap_ValueNode_ptr_NodeInfo_LeafNode::entries(leaf).add(pos),
                false,
            );
        }
        (*this).size_ = (*this).size_.wrapping_add(1);
        if (*leaf).base.num_keys < 8 {
            return pair_673a::__Cr_new_T_T_155_a811d(
                Self::maglev_InsertIntoNonFullLeaf_LeafNode_ptr_usize_ValueNode_ptr_ref_1078_3ca40(leaf, pos, k),
                true,
            );
        }
        // Split full leaf into `leaf` (left) and `right`.
        let right = Self::AllocLeaf(this);
        let left_entries = KnaMap_ValueNode_ptr_NodeInfo_LeafNode::entries(leaf);
        let right_entries = KnaMap_ValueNode_ptr_NodeInfo_LeafNode::entries(right);
        let inserted_ptr: *mut pair<*mut ValueNode, NodeInfo> = if pos <= kMinKeys {
            for i in 0..kMinKeys {
                rt::new_at(right_entries.add(i), *left_entries.add(kMinKeys.wrapping_add(i)));
            }
            (*right).base.num_keys = kMinKeys as u16;
            (*leaf).base.num_keys = kMinKeys as u16;
            Self::maglev_InsertIntoNonFullLeaf_LeafNode_ptr_usize_ValueNode_ptr_ref_1078_3ca40(leaf, pos, k)
        } else {
            let kSplit = kMinKeys + 1;
            let kRightInitial: usize = 8 - (kMinKeys + 1);
            for i in 0..kRightInitial {
                rt::new_at(right_entries.add(i), *left_entries.add(kSplit.wrapping_add(i)));
            }
            (*leaf).base.num_keys = kSplit as u16;
            (*right).base.num_keys = kRightInitial as u16;
            Self::maglev_InsertIntoNonFullLeaf_LeafNode_ptr_usize_ValueNode_ptr_ref_1078_3ca40(
                right,
                pos.wrapping_sub(kSplit),
                k,
            )
        };
        let mut up_key = *KnaMap_ValueNode_ptr_NodeInfo_LeafNode::key(right, 0);
        let mut up_child = right as *mut KnaMap_TreeNodeBase<*mut ValueNode, NodeInfo>;
        let mut d = (depth as i32).wrapping_sub(1);
        while d >= 0 {
            {
                let parent = (*(path as *mut KnaMap_ValueNode_ptr_NodeInfo_PathEntry).offset(d as isize)).parent;
                let idx =
                    (*(path as *mut KnaMap_ValueNode_ptr_NodeInfo_PathEntry).offset(d as isize)).child_idx as usize;
                let p_count = (*parent).base.num_keys as usize;
                if p_count < 8 {
                    let p_keys = maglev_KnaMap_InternalNode_12389::<*mut ValueNode, NodeInfo>::keys(parent);
                    let mut i = p_count;
                    while i > idx {
                        Self::SetKey(parent, i, *p_keys.add(i.wrapping_sub(1)));
                        *(&raw mut (*parent).children as *mut *mut KnaMap_TreeNodeBase<*mut ValueNode, NodeInfo>)
                            .add(i.wrapping_add(1)) = *(&raw mut (*parent).children
                            as *mut *mut KnaMap_TreeNodeBase<*mut ValueNode, NodeInfo>)
                            .add(i);
                        i = i.wrapping_sub(1);
                    }
                    Self::SetKey(parent, idx, up_key);
                    *(&raw mut (*parent).children as *mut *mut KnaMap_TreeNodeBase<*mut ValueNode, NodeInfo>)
                        .add(idx.wrapping_add(1)) = up_child;
                    (*parent).base.num_keys = p_count.wrapping_add(1) as u16;
                    return pair_673a::__Cr_new_T_T_155_a811d(inserted_ptr, true);
                }
                // Split full InternalNode `parent`.
                rt::local!(tmp_keys_buf, rt::Align8<[i8; 72]>);
                let tmp_keys = launder::<*mut *mut ValueNode>(&raw mut (*tmp_keys_buf).0 as *mut *mut ValueNode);
                rt::local!(tmp_children, [*mut KnaMap_TreeNodeBase<*mut ValueNode, NodeInfo>; 10]);
                let p_keys =
                    maglev_KnaMap_InternalNode_12389::<*mut ValueNode, NodeInfo>::keys(parent) as *const *mut ValueNode;
                for i in 0..idx {
                    rt::new_at(tmp_keys.add(i), *p_keys.add(i));
                    *(tmp_children as *mut *mut KnaMap_TreeNodeBase<*mut ValueNode, NodeInfo>).add(i) =
                        *(&raw mut (*parent).children as *mut *mut KnaMap_TreeNodeBase<*mut ValueNode, NodeInfo>)
                            .add(i);
                }
                *(tmp_children as *mut *mut KnaMap_TreeNodeBase<*mut ValueNode, NodeInfo>).add(idx) =
                    *(&raw mut (*parent).children as *mut *mut KnaMap_TreeNodeBase<*mut ValueNode, NodeInfo>).add(idx);
                rt::new_at(tmp_keys.add(idx), up_key);
                *(tmp_children as *mut *mut KnaMap_TreeNodeBase<*mut ValueNode, NodeInfo>).add(idx.wrapping_add(1)) =
                    up_child;
                for i in idx..8 {
                    rt::new_at(tmp_keys.add(i.wrapping_add(1)), *p_keys.add(i));
                    *(tmp_children as *mut *mut KnaMap_TreeNodeBase<*mut ValueNode, NodeInfo>).add(i.wrapping_add(2)) =
                        *(&raw mut (*parent).children as *mut *mut KnaMap_TreeNodeBase<*mut ValueNode, NodeInfo>)
                            .add(i.wrapping_add(1));
                }
                (*parent).base.num_keys = kMinKeys as u16;
                for i in 0..kMinKeys {
                    Self::SetKey(parent, i, *tmp_keys.add(i));
                    *(&raw mut (*parent).children as *mut *mut KnaMap_TreeNodeBase<*mut ValueNode, NodeInfo>).add(i) =
                        *(tmp_children as *mut *mut KnaMap_TreeNodeBase<*mut ValueNode, NodeInfo>).add(i);
                }
                (*parent).children[4] = (*tmp_children)[4];
                let right_internal = Self::AllocInternal(this);
                (*right_internal).base.num_keys = kMinKeys as u16;
                for i in 0..kMinKeys {
                    Self::SetKey(right_internal, i, *tmp_keys.add((kMinKeys + 1).wrapping_add(i)));
                    *(&raw mut (*right_internal).children as *mut *mut KnaMap_TreeNodeBase<*mut ValueNode, NodeInfo>)
                        .add(i) = *(tmp_children as *mut *mut KnaMap_TreeNodeBase<*mut ValueNode, NodeInfo>)
                        .add((kMinKeys + 1).wrapping_add(i));
                }
                (*right_internal).children[4] = (*tmp_children)[9];
                up_key = *tmp_keys.add(kMinKeys);
                up_child = right_internal as *mut KnaMap_TreeNodeBase<*mut ValueNode, NodeInfo>;
            }
            d = d.wrapping_sub(1);
        }
        let _cmp = CmpLTImpl_usize_usize(depth.wrapping_add(1), kMaxDepth);
        rt::check!(_cmp, V8_Fatal, c"depth + 1 < kMaxDepth");
        let new_root = Self::AllocInternal(this);
        (*new_root).base.num_keys = 1;
        Self::SetKey(new_root, 0, up_key);
        (*new_root).children[0] = (*this).root_;
        (*new_root).children[1] = up_child;
        (*this).root_ = new_root as *mut KnaMap_TreeNodeBase<*mut ValueNode, NodeInfo>;
        pair_673a::__Cr_new_T_T_155_a811d(inserted_ptr, true)
    }

    #[inline]
    pub unsafe fn maglev_MutateValuesRec_Lambda_TreeNodeBase_ptr_PathEntry_ptr_usize_bool_Lambd_dbe43(
        this: *mut Self,
        curr: *mut KnaMap_TreeNodeBase<*mut ValueNode, NodeInfo>,
        path: *mut KnaMap_ValueNode_ptr_NodeInfo_PathEntry,
        depth: usize,
        mut path_unshared: bool,
        fn_: *mut KnownNodeAspects_ctor_Lambda_773,
    ) {
        if (*curr).is_leaf {
            let mut leaf = curr as *mut KnaMap_ValueNode_ptr_NodeInfo_LeafNode;
            let mut unshared = path_unshared && (*leaf).base.ref_count == 1;
            let mut i: usize = 0;
            let n = (*leaf).base.num_keys as usize;
            while i < n {
                'next: {
                    if !unshared {
                        let mut temp_val = *KnaMap_ValueNode_ptr_NodeInfo_LeafNode::value(leaf, i);
                        KnownNodeAspects_ctor_Lambda_773::call(
                            fn_,
                            *KnaMap_ValueNode_ptr_NodeInfo_LeafNode::key(leaf, i),
                            &raw mut temp_val,
                        );
                        if Self::ValueEquals(
                            &raw const temp_val,
                            KnaMap_ValueNode_ptr_NodeInfo_LeafNode::value(leaf, i),
                        ) {
                            break 'next;
                        }
                        leaf = Self::maglev_UnsharePathToLeaf_PathEntry_ptr_usize_LeafNode_ptr_d71c1(
                            this, path, depth, leaf,
                        );
                        unshared = true;
                        *KnaMap_ValueNode_ptr_NodeInfo_LeafNode::value(leaf, i) = temp_val;
                        break 'next;
                    }
                    KnownNodeAspects_ctor_Lambda_773::call(
                        fn_,
                        *KnaMap_ValueNode_ptr_NodeInfo_LeafNode::key(leaf, i),
                        KnaMap_ValueNode_ptr_NodeInfo_LeafNode::value(leaf, i),
                    );
                }
                i = i.wrapping_add(1);
            }
            return;
        }
        let mut internal = curr as *mut maglev_KnaMap_InternalNode_12389<*mut ValueNode, NodeInfo>;
        let count = (*internal).base.num_keys as usize;
        let mut i: usize = 0;
        while i <= count {
            *path.add(depth) = KnaMap_ValueNode_ptr_NodeInfo_PathEntry {
                parent: internal,
                child_idx: i as u16,
                _of: std::marker::PhantomData,
            };
            Self::maglev_MutateValuesRec_Lambda_TreeNodeBase_ptr_PathEntry_ptr_usize_bool_Lambd_dbe43(
                this,
                *(&raw mut (*internal).children as *mut *mut KnaMap_TreeNodeBase<*mut ValueNode, NodeInfo>).add(i),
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
            i = i.wrapping_add(1);
        }
    }

    #[inline]
    pub unsafe fn maglev_MutateValuesRec_Lambda_TreeNodeBase_ptr_PathEntry_ptr_usize_bool_Lambd_78c5e(
        this: *mut Self,
        curr: *mut KnaMap_TreeNodeBase<*mut ValueNode, NodeInfo>,
        path: *mut KnaMap_ValueNode_ptr_NodeInfo_PathEntry,
        depth: usize,
        mut path_unshared: bool,
        fn_: *mut KnownNodeAspects_OnSideEffect_Lambda,
    ) {
        if (*curr).is_leaf {
            let mut leaf = curr as *mut KnaMap_ValueNode_ptr_NodeInfo_LeafNode;
            let mut unshared = path_unshared && (*leaf).base.ref_count == 1;
            let mut i: usize = 0;
            let n = (*leaf).base.num_keys as usize;
            while i < n {
                'next: {
                    if !unshared {
                        let mut temp_val = *KnaMap_ValueNode_ptr_NodeInfo_LeafNode::value(leaf, i);
                        KnownNodeAspects_OnSideEffect_Lambda::call(
                            fn_,
                            *KnaMap_ValueNode_ptr_NodeInfo_LeafNode::key(leaf, i),
                            &raw mut temp_val,
                        );
                        if Self::ValueEquals(
                            &raw const temp_val,
                            KnaMap_ValueNode_ptr_NodeInfo_LeafNode::value(leaf, i),
                        ) {
                            break 'next;
                        }
                        leaf = Self::maglev_UnsharePathToLeaf_PathEntry_ptr_usize_LeafNode_ptr_d71c1(
                            this, path, depth, leaf,
                        );
                        unshared = true;
                        *KnaMap_ValueNode_ptr_NodeInfo_LeafNode::value(leaf, i) = temp_val;
                        break 'next;
                    }
                    KnownNodeAspects_OnSideEffect_Lambda::call(
                        fn_,
                        *KnaMap_ValueNode_ptr_NodeInfo_LeafNode::key(leaf, i),
                        KnaMap_ValueNode_ptr_NodeInfo_LeafNode::value(leaf, i),
                    );
                }
                i = i.wrapping_add(1);
            }
            return;
        }
        let mut internal = curr as *mut maglev_KnaMap_InternalNode_12389<*mut ValueNode, NodeInfo>;
        let count = (*internal).base.num_keys as usize;
        let mut i: usize = 0;
        while i <= count {
            *path.add(depth) = KnaMap_ValueNode_ptr_NodeInfo_PathEntry {
                parent: internal,
                child_idx: i as u16,
                _of: std::marker::PhantomData,
            };
            Self::maglev_MutateValuesRec_Lambda_TreeNodeBase_ptr_PathEntry_ptr_usize_bool_Lambd_78c5e(
                this,
                *(&raw mut (*internal).children as *mut *mut KnaMap_TreeNodeBase<*mut ValueNode, NodeInfo>).add(i),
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
            i = i.wrapping_add(1);
        }
    }

    #[inline]
    pub unsafe fn maglev_MutateValuesRec_Lambda_TreeNodeBase_ptr_PathEntry_ptr_usize_bool_Lambd_d0c9a(
        this: *mut Self,
        curr: *mut KnaMap_TreeNodeBase<*mut ValueNode, NodeInfo>,
        path: *mut KnaMap_ValueNode_ptr_NodeInfo_PathEntry,
        depth: usize,
        mut path_unshared: bool,
        fn_: *mut KnownNodeAspects_MarkMapsStaleIfAny_Lambda<
            KnownNodeAspects_ClearUnstableNodeAspectsForElementsTransition_Lambda_680,
        >,
    ) {
        if (*curr).is_leaf {
            let mut leaf = curr as *mut KnaMap_ValueNode_ptr_NodeInfo_LeafNode;
            let mut unshared = path_unshared && (*leaf).base.ref_count == 1;
            let mut i: usize = 0;
            let n = (*leaf).base.num_keys as usize;
            while i < n {
                'next: {
                    if !unshared {
                        let mut temp_val = *KnaMap_ValueNode_ptr_NodeInfo_LeafNode::value(leaf, i);
                        KnownNodeAspects_MarkMapsStaleIfAny_Lambda::<
                            KnownNodeAspects_ClearUnstableNodeAspectsForElementsTransition_Lambda_680,
                        >::maglev_call_ValueNode_ptr_NodeInfo_ref_const_05d2d(
                            fn_,
                            *KnaMap_ValueNode_ptr_NodeInfo_LeafNode::key(leaf, i),
                            &raw mut temp_val,
                        );
                        if Self::ValueEquals(
                            &raw const temp_val,
                            KnaMap_ValueNode_ptr_NodeInfo_LeafNode::value(leaf, i),
                        ) {
                            break 'next;
                        }
                        leaf = Self::maglev_UnsharePathToLeaf_PathEntry_ptr_usize_LeafNode_ptr_d71c1(
                            this, path, depth, leaf,
                        );
                        unshared = true;
                        *KnaMap_ValueNode_ptr_NodeInfo_LeafNode::value(leaf, i) = temp_val;
                        break 'next;
                    }
                    KnownNodeAspects_MarkMapsStaleIfAny_Lambda::<
                        KnownNodeAspects_ClearUnstableNodeAspectsForElementsTransition_Lambda_680,
                    >::maglev_call_ValueNode_ptr_NodeInfo_ref_const_05d2d(
                        fn_,
                        *KnaMap_ValueNode_ptr_NodeInfo_LeafNode::key(leaf, i),
                        KnaMap_ValueNode_ptr_NodeInfo_LeafNode::value(leaf, i),
                    );
                }
                i = i.wrapping_add(1);
            }
            return;
        }
        let mut internal = curr as *mut maglev_KnaMap_InternalNode_12389<*mut ValueNode, NodeInfo>;
        let count = (*internal).base.num_keys as usize;
        let mut i: usize = 0;
        while i <= count {
            *path.add(depth) = KnaMap_ValueNode_ptr_NodeInfo_PathEntry {
                parent: internal,
                child_idx: i as u16,
                _of: std::marker::PhantomData,
            };
            Self::maglev_MutateValuesRec_Lambda_TreeNodeBase_ptr_PathEntry_ptr_usize_bool_Lambd_d0c9a(
                this,
                *(&raw mut (*internal).children as *mut *mut KnaMap_TreeNodeBase<*mut ValueNode, NodeInfo>).add(i),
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
            i = i.wrapping_add(1);
        }
    }

    #[inline]
    pub unsafe fn maglev_MutateValuesRec_Lambda_TreeNodeBase_ptr_PathEntry_ptr_usize_bool_Lambd_19023(
        this: *mut Self,
        curr: *mut KnaMap_TreeNodeBase<*mut ValueNode, NodeInfo>,
        path: *mut KnaMap_ValueNode_ptr_NodeInfo_PathEntry,
        depth: usize,
        mut path_unshared: bool,
        fn_: *mut KnownNodeAspects_MarkMapsStaleIfAny_Lambda<KnownNodeAspects_MarkSingleMapAsStale_Lambda>,
    ) {
        if (*curr).is_leaf {
            let mut leaf = curr as *mut KnaMap_ValueNode_ptr_NodeInfo_LeafNode;
            let mut unshared = path_unshared && (*leaf).base.ref_count == 1;
            let mut i: usize = 0;
            let n = (*leaf).base.num_keys as usize;
            while i < n {
                'next: {
                    if !unshared {
                        let mut temp_val = *KnaMap_ValueNode_ptr_NodeInfo_LeafNode::value(leaf, i);
                        KnownNodeAspects_MarkMapsStaleIfAny_Lambda::<KnownNodeAspects_MarkSingleMapAsStale_Lambda>::maglev_call_ValueNode_ptr_NodeInfo_ref_const_cd109(fn_, *KnaMap_ValueNode_ptr_NodeInfo_LeafNode::key(leaf, i), &raw mut temp_val);
                        if Self::ValueEquals(
                            &raw const temp_val,
                            KnaMap_ValueNode_ptr_NodeInfo_LeafNode::value(leaf, i),
                        ) {
                            break 'next;
                        }
                        leaf = Self::maglev_UnsharePathToLeaf_PathEntry_ptr_usize_LeafNode_ptr_d71c1(
                            this, path, depth, leaf,
                        );
                        unshared = true;
                        *KnaMap_ValueNode_ptr_NodeInfo_LeafNode::value(leaf, i) = temp_val;
                        break 'next;
                    }
                    KnownNodeAspects_MarkMapsStaleIfAny_Lambda::<KnownNodeAspects_MarkSingleMapAsStale_Lambda>::maglev_call_ValueNode_ptr_NodeInfo_ref_const_cd109(fn_, *KnaMap_ValueNode_ptr_NodeInfo_LeafNode::key(leaf, i), KnaMap_ValueNode_ptr_NodeInfo_LeafNode::value(leaf, i));
                }
                i = i.wrapping_add(1);
            }
            return;
        }
        let mut internal = curr as *mut maglev_KnaMap_InternalNode_12389<*mut ValueNode, NodeInfo>;
        let count = (*internal).base.num_keys as usize;
        let mut i: usize = 0;
        while i <= count {
            *path.add(depth) = KnaMap_ValueNode_ptr_NodeInfo_PathEntry {
                parent: internal,
                child_idx: i as u16,
                _of: std::marker::PhantomData,
            };
            Self::maglev_MutateValuesRec_Lambda_TreeNodeBase_ptr_PathEntry_ptr_usize_bool_Lambd_19023(
                this,
                *(&raw mut (*internal).children as *mut *mut KnaMap_TreeNodeBase<*mut ValueNode, NodeInfo>).add(i),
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
            i = i.wrapping_add(1);
        }
    }
}

impl maglev_KnaMap_0a1cf<*mut ValueNode, *mut ValueNode> {
    #[inline]
    pub unsafe fn new_KnaMap_ValueNode_ptr_ValueNode_ptr_ref(other: *mut Self) -> Self {
        let this =
            Self { root_: (*other).root_, pool_: (*other).pool_, size_: (*other).size_, _of: std::marker::PhantomData };
        (*other).root_ = std::ptr::null_mut::<KnaMap_TreeNodeBase<*mut ValueNode, *mut ValueNode>>();
        (*other).size_ = 0;
        this
    }

    #[inline]
    pub unsafe fn op_index(this: *mut Self, k: *const *mut ValueNode) -> *mut *mut ValueNode {
        &raw mut (*Self::maglev_InsertImpl_ValueNode_ptr_ref_1098_98456(this, k).first).second
    }

    #[inline]
    pub unsafe fn emplace_ValueNode_ptr_ref(
        this: *mut Self,
        k: *const *mut ValueNode,
        args: *mut *mut ValueNode,
    ) -> __Cr_pair_iterator_bool_b211a {
        let mut parts = Self::InsertImpl_ValueNode_ptr_ref(this, k, args);
        let ptr = __Cr_get_T_610_8d36b::<*mut pair<*mut ValueNode, *mut ValueNode>, bool>(&raw mut parts);
        let inserted = __Cr_get_T_610_04e97::<*mut pair<*mut ValueNode, *mut ValueNode>, bool>(&raw mut parts);
        __Cr_pair_iterator_bool_b211a::__Cr_new_T_T_155_a811d(
            <KnaMap_iterator<*mut ValueNode, *mut ValueNode>>::new(*ptr),
            *inserted,
        )
    }

    #[inline]
    pub unsafe fn MutateValues_Lambda_ref(
        this: *mut Self,
        fn_: *mut KnownNodeAspects_RemapPropertyAndContextNodes_1_Lambda_ref_Lambda_438,
    ) {
        if (*this).root_.is_null() {
            return;
        }
        rt::local!(path, [KnaMap_ValueNode_ptr_ValueNode_ptr_PathEntry; kMaxDepth]);
        Self::maglev_MutateValuesRec_Lambda_TreeNodeBase_ptr_PathEntry_ptr_usize_bool_Lambd_af386(
            this,
            (*this).root_,
            path as *mut KnaMap_ValueNode_ptr_ValueNode_ptr_PathEntry,
            0,
            /* path_unshared= */ true,
            fn_,
        );
    }

    #[inline]
    pub unsafe fn maglev_RemapKeys_Lambda_ref_Lambda_Lambda_ref_Lambda_ref_351_94a22(
        this: *mut Self,
        remap_key: *mut KnownNodeAspects_UnwrapIdentitiesAndPhisInKeys_Lambda_470,
        combine: *mut KnaMap_RemapKeys_Lambda<
            *mut ValueNode,
            *mut KnownNodeAspects_UnwrapIdentitiesAndPhisInKeys_Lambda_470,
        >,
    ) {
        if (*this).root_.is_null() {
            return;
        }
        let mut any_changed = false;
        let mut begin_1 = Self::begin(this);
        let end_1 = Self::end(this);
        while KnaMap_ValueNode_ptr_ValueNode_ptr_const_iterator::op_ne(&raw const begin_1, &raw const end_1) {
            let parts = KnaMap_ValueNode_ptr_ValueNode_ptr_const_iterator::op_deref(&raw const begin_1);
            let k = __Cr_get_T_604_b0417::<*mut ValueNode, *mut ValueNode>(parts);
            if KnownNodeAspects_UnwrapIdentitiesAndPhisInKeys_Lambda_470::call(remap_key, *k) != *k {
                any_changed = true;
                break;
            }
            KnaMap_ValueNode_ptr_ValueNode_ptr_const_iterator::maglev_op_inc_c8a69(&raw mut begin_1);
        }
        if !any_changed {
            return;
        }
        let mut remapped = Self::new_Pool_ptr((*this).pool_);
        let _remapped = rt::guard(&raw mut remapped);
        let mut begin_2 = Self::begin(this);
        let end_2 = Self::end(this);
        while KnaMap_ValueNode_ptr_ValueNode_ptr_const_iterator::op_ne(&raw const begin_2, &raw const end_2) {
            let parts_2 = KnaMap_ValueNode_ptr_ValueNode_ptr_const_iterator::op_deref(&raw const begin_2);
            let k = __Cr_get_T_604_b0417::<*mut ValueNode, *mut ValueNode>(parts_2);
            let v = __Cr_get_T_604_94f2d::<*mut ValueNode, *mut ValueNode>(parts_2);
            let mut parts_3 = Self::try_emplace_T(
                &raw mut remapped,
                &KnownNodeAspects_UnwrapIdentitiesAndPhisInKeys_Lambda_470::call(remap_key, *k),
                v,
            );
            let it = __Cr_get_T_610_8d36b::<KnaMap_iterator<*mut ValueNode, *mut ValueNode>, bool>(&raw mut parts_3);
            let inserted =
                __Cr_get_T_610_04e97::<KnaMap_iterator<*mut ValueNode, *mut ValueNode>, bool>(&raw mut parts_3);
            if !*inserted {
                KnaMap_RemapKeys_Lambda::<*mut ValueNode, *mut KnownNodeAspects_UnwrapIdentitiesAndPhisInKeys_Lambda_470>::call(combine, &raw mut (*(*it).op_arrow()).second, *v);
            }
            KnaMap_ValueNode_ptr_ValueNode_ptr_const_iterator::maglev_op_inc_c8a69(&raw mut begin_2);
        }
        Self::op_assign(this, &raw mut remapped);
    }

    #[inline]
    pub unsafe fn maglev_RemapKeys_Lambda_ref_Lambda_Lambda_ref_Lambda_ref_351_102fd(
        this: *mut Self,
        remap_key: *mut KnownNodeAspects_RemapLoopHeaderPhis_Lambda,
        combine: *mut KnaMap_RemapKeys_Lambda<*mut ValueNode, *mut KnownNodeAspects_RemapLoopHeaderPhis_Lambda>,
    ) {
        if (*this).root_.is_null() {
            return;
        }
        let mut any_changed = false;
        let mut begin_1 = Self::begin(this);
        let end_1 = Self::end(this);
        while KnaMap_ValueNode_ptr_ValueNode_ptr_const_iterator::op_ne(&raw const begin_1, &raw const end_1) {
            let parts = KnaMap_ValueNode_ptr_ValueNode_ptr_const_iterator::op_deref(&raw const begin_1);
            let k = __Cr_get_T_604_b0417::<*mut ValueNode, *mut ValueNode>(parts);
            if KnownNodeAspects_RemapLoopHeaderPhis_Lambda::call(remap_key, *k) != *k {
                any_changed = true;
                break;
            }
            KnaMap_ValueNode_ptr_ValueNode_ptr_const_iterator::maglev_op_inc_c8a69(&raw mut begin_1);
        }
        if !any_changed {
            return;
        }
        let mut remapped = Self::new_Pool_ptr((*this).pool_);
        let _remapped = rt::guard(&raw mut remapped);
        let mut begin_2 = Self::begin(this);
        let end_2 = Self::end(this);
        while KnaMap_ValueNode_ptr_ValueNode_ptr_const_iterator::op_ne(&raw const begin_2, &raw const end_2) {
            let parts_2 = KnaMap_ValueNode_ptr_ValueNode_ptr_const_iterator::op_deref(&raw const begin_2);
            let k = __Cr_get_T_604_b0417::<*mut ValueNode, *mut ValueNode>(parts_2);
            let v = __Cr_get_T_604_94f2d::<*mut ValueNode, *mut ValueNode>(parts_2);
            let mut parts_3 = Self::try_emplace_T(
                &raw mut remapped,
                &KnownNodeAspects_RemapLoopHeaderPhis_Lambda::call(remap_key, *k),
                v,
            );
            let it = __Cr_get_T_610_8d36b::<KnaMap_iterator<*mut ValueNode, *mut ValueNode>, bool>(&raw mut parts_3);
            let inserted =
                __Cr_get_T_610_04e97::<KnaMap_iterator<*mut ValueNode, *mut ValueNode>, bool>(&raw mut parts_3);
            if !*inserted {
                KnaMap_RemapKeys_Lambda::<*mut ValueNode, *mut KnownNodeAspects_RemapLoopHeaderPhis_Lambda>::call(
                    combine,
                    &raw mut (*(*it).op_arrow()).second,
                    *v,
                );
            }
            KnaMap_ValueNode_ptr_ValueNode_ptr_const_iterator::maglev_op_inc_c8a69(&raw mut begin_2);
        }
        Self::op_assign(this, &raw mut remapped);
    }

    #[inline]
    pub unsafe fn maglev_RemapKeys_Lambda_ref_Lambda_ref_372_904ab(
        this: *mut Self,
        remap_key: *mut KnownNodeAspects_UnwrapIdentitiesAndPhisInKeys_Lambda_470,
    ) {
        Self::maglev_RemapKeys_Lambda_ref_Lambda_Lambda_ref_Lambda_ref_351_94a22(
            this,
            remap_key,
            &mut KnaMap_RemapKeys_Lambda::<
                *mut ValueNode,
                *mut KnownNodeAspects_UnwrapIdentitiesAndPhisInKeys_Lambda_470,
            > {
                _empty: 0,
                _of: std::marker::PhantomData,
            },
        );
    }

    #[inline]
    pub unsafe fn maglev_RemapKeys_Lambda_ref_Lambda_ref_372_d2d46(
        this: *mut Self,
        remap_key: *mut KnownNodeAspects_RemapLoopHeaderPhis_Lambda,
    ) {
        Self::maglev_RemapKeys_Lambda_ref_Lambda_Lambda_ref_Lambda_ref_351_102fd(
            this,
            remap_key,
            &mut KnaMap_RemapKeys_Lambda::<*mut ValueNode, *mut KnownNodeAspects_RemapLoopHeaderPhis_Lambda> {
                _empty: 0,
                _of: std::marker::PhantomData,
            },
        );
    }

    #[inline]
    pub unsafe fn maglev_EraseIf_Lambda_Lambda_ref_382_30ec2(
        this: *mut Self,
        pred: *mut KnaMap_ValueNode_ptr_ValueNode_ptr_DestructivelyMergeWith_Lambda_ref_Lambda_ref_Lambda_537,
    ) -> usize {
        if (*this).root_.is_null() {
            return 0;
        }
        let process_leaf = maglev_KnaMap_ValueNode_ptr_ValueNode_ptr_EraseIf_Lambda_Lambda_385_cca4a {
            pred,
            _of: std::marker::PhantomData,
        };
        if (*(*this).root_).is_leaf {
            let mut leaf = (*this).root_ as *mut KnaMap_ValueNode_ptr_ValueNode_ptr_LeafNode;
            let old_count = (*leaf).base.num_keys as usize;
            let write_idx = maglev_KnaMap_ValueNode_ptr_ValueNode_ptr_EraseIf_Lambda_Lambda_385_cca4a::maglev_call_Lambda_LeafNode_ptr_ref_bool_Lambda_ref_const_385_ba239(&raw const process_leaf, &raw mut leaf, (*leaf).base.ref_count == 1, &mut maglev_KnaMap_ValueNode_ptr_ValueNode_ptr_EraseIf_Lambda_Lambda_438_cb1b9 { this_: this, _of: std::marker::PhantomData });
            let erased = old_count.wrapping_sub(write_idx);
            if erased == 0 {
                return 0;
            }
            if write_idx == 0 {
                Self::maglev_Release_TreeNodeBase_ptr_9e417(this, (*this).root_);
                (*this).root_ = std::ptr::null_mut::<KnaMap_TreeNodeBase<*mut ValueNode, *mut ValueNode>>();
                (*this).size_ = 0;
                return erased;
            }
            (*leaf).base.num_keys = write_idx as u16;
            (*this).size_ = (*this).size_.wrapping_sub(erased as u32);
            return erased;
        }
        rt::local!(old_leaves, base_SmallVector_LeafNode_ptr_64_c9620);
        base_SmallVector_LeafNode_ptr_64_c9620::ctor::<{ base_kInlineSize_092cb }>(old_leaves);
        let _old_leaves = rt::guard(old_leaves);
        Self::CollectLeaves((*this).root_, old_leaves);
        rt::local!(out_leaves, base_SmallVector_LeafNode_ptr_64_c9620);
        base_SmallVector_LeafNode_ptr_64_c9620::ctor::<{ base_kInlineSize_092cb }>(out_leaves);
        let _out_leaves = rt::guard(out_leaves);
        let mut tree_detached = false;
        let mut leaf_idx: usize = 0;
        // Transfers ownership of all leaves from the internal tree to `old_leaves`
        // on the first mutation/erasure: increments each leaf's ref_count before
        // releasing `root_` (which drops the internal nodes' references), so leaves
        // exclusively owned by `*this` end up with `ref_count == 1`.
        let mut ensure_detached = maglev_KnaMap_ValueNode_ptr_ValueNode_ptr_EraseIf_Lambda_Lambda_467_a8af2 {
            tree_detached: &raw mut tree_detached,
            old_leaves,
            this_: this,
            out_leaves,
            leaf_idx: &raw mut leaf_idx,
            _of: std::marker::PhantomData,
        };
        let old_total_size = (*this).size_ as usize;
        let mut new_total_size: usize = 0;
        while leaf_idx < base_SmallVector_LeafNode_ptr_64_c9620::size(old_leaves) {
            'next: {
                let mut leaf = *base_SmallVector_LeafNode_ptr_64_c9620::op_index(old_leaves, leaf_idx);
                let old_count = (*leaf).base.num_keys as usize;
                let write_idx = maglev_KnaMap_ValueNode_ptr_ValueNode_ptr_EraseIf_Lambda_Lambda_385_cca4a::maglev_call_Lambda_LeafNode_ptr_ref_bool_Lambda_ref_const_385_4e8ba(&raw const process_leaf, &raw mut leaf, tree_detached && (*leaf).base.ref_count == 1, &mut maglev_KnaMap_ValueNode_ptr_ValueNode_ptr_EraseIf_Lambda_Lambda_485_a6976 { ensure_detached: &raw mut ensure_detached, this_: this, _of: std::marker::PhantomData });
                if write_idx == 0 {
                    maglev_KnaMap_ValueNode_ptr_ValueNode_ptr_EraseIf_Lambda_Lambda_467_a8af2::maglev_call_const_2f8d1(
                        &raw const ensure_detached,
                    );
                    Self::maglev_Release_TreeNodeBase_ptr_9e417(
                        this,
                        leaf as *mut KnaMap_TreeNodeBase<*mut ValueNode, *mut ValueNode>,
                    );
                    break 'next;
                }
                if write_idx < old_count {
                    (*leaf).base.num_keys = write_idx as u16;
                }
                new_total_size = new_total_size.wrapping_add(write_idx);
                if tree_detached {
                    Self::maglev_AppendOrCoalesceLeaf_SmallVector_LeafNode_ptr_64_ref_LeafNode_ptr_b39fb(
                        this, out_leaves, leaf,
                    );
                }
            }
            leaf_idx = leaf_idx.wrapping_add(1);
        }
        if !tree_detached {
            return 0;
        }
        Self::BuildTreeFromLeaves(this, out_leaves, new_total_size);
        old_total_size.wrapping_sub(new_total_size)
    }

    #[inline]
    pub unsafe fn maglev_EraseIf_Lambda_Lambda_ref_382_ceac1(
        this: *mut Self,
        pred: *mut KnownNodeAspects_MergeForLoop_Lambda_call_Lambda_390,
    ) -> usize {
        if (*this).root_.is_null() {
            return 0;
        }
        let process_leaf = maglev_KnaMap_ValueNode_ptr_ValueNode_ptr_EraseIf_Lambda_Lambda_385_dceb2 {
            pred,
            _of: std::marker::PhantomData,
        };
        if (*(*this).root_).is_leaf {
            let mut leaf = (*this).root_ as *mut KnaMap_ValueNode_ptr_ValueNode_ptr_LeafNode;
            let old_count = (*leaf).base.num_keys as usize;
            let write_idx = maglev_KnaMap_ValueNode_ptr_ValueNode_ptr_EraseIf_Lambda_Lambda_385_dceb2::maglev_call_Lambda_LeafNode_ptr_ref_bool_Lambda_ref_const_385_cda10(&raw const process_leaf, &raw mut leaf, (*leaf).base.ref_count == 1, &mut maglev_KnaMap_ValueNode_ptr_ValueNode_ptr_EraseIf_Lambda_Lambda_438_ee38e { this_: this, _of: std::marker::PhantomData });
            let erased = old_count.wrapping_sub(write_idx);
            if erased == 0 {
                return 0;
            }
            if write_idx == 0 {
                Self::maglev_Release_TreeNodeBase_ptr_9e417(this, (*this).root_);
                (*this).root_ = std::ptr::null_mut::<KnaMap_TreeNodeBase<*mut ValueNode, *mut ValueNode>>();
                (*this).size_ = 0;
                return erased;
            }
            (*leaf).base.num_keys = write_idx as u16;
            (*this).size_ = (*this).size_.wrapping_sub(erased as u32);
            return erased;
        }
        rt::local!(old_leaves, base_SmallVector_LeafNode_ptr_64_c9620);
        base_SmallVector_LeafNode_ptr_64_c9620::ctor::<{ base_kInlineSize_092cb }>(old_leaves);
        let _old_leaves = rt::guard(old_leaves);
        Self::CollectLeaves((*this).root_, old_leaves);
        rt::local!(out_leaves, base_SmallVector_LeafNode_ptr_64_c9620);
        base_SmallVector_LeafNode_ptr_64_c9620::ctor::<{ base_kInlineSize_092cb }>(out_leaves);
        let _out_leaves = rt::guard(out_leaves);
        let mut tree_detached = false;
        let mut leaf_idx: usize = 0;
        // Transfers ownership of all leaves from the internal tree to `old_leaves`
        // on the first mutation/erasure: increments each leaf's ref_count before
        // releasing `root_` (which drops the internal nodes' references), so leaves
        // exclusively owned by `*this` end up with `ref_count == 1`.
        let mut ensure_detached = maglev_KnaMap_ValueNode_ptr_ValueNode_ptr_EraseIf_Lambda_Lambda_467_26040 {
            tree_detached: &raw mut tree_detached,
            old_leaves,
            this_: this,
            out_leaves,
            leaf_idx: &raw mut leaf_idx,
            _of: std::marker::PhantomData,
        };
        let old_total_size = (*this).size_ as usize;
        let mut new_total_size: usize = 0;
        while leaf_idx < base_SmallVector_LeafNode_ptr_64_c9620::size(old_leaves) {
            'next: {
                let mut leaf = *base_SmallVector_LeafNode_ptr_64_c9620::op_index(old_leaves, leaf_idx);
                let old_count = (*leaf).base.num_keys as usize;
                let write_idx = maglev_KnaMap_ValueNode_ptr_ValueNode_ptr_EraseIf_Lambda_Lambda_385_dceb2::maglev_call_Lambda_LeafNode_ptr_ref_bool_Lambda_ref_const_385_0fd3d(&raw const process_leaf, &raw mut leaf, tree_detached && (*leaf).base.ref_count == 1, &mut maglev_KnaMap_ValueNode_ptr_ValueNode_ptr_EraseIf_Lambda_Lambda_485_9b3d2 { ensure_detached: &raw mut ensure_detached, this_: this, _of: std::marker::PhantomData });
                if write_idx == 0 {
                    maglev_KnaMap_ValueNode_ptr_ValueNode_ptr_EraseIf_Lambda_Lambda_467_26040::maglev_call_const_2f8d1(
                        &raw const ensure_detached,
                    );
                    Self::maglev_Release_TreeNodeBase_ptr_9e417(
                        this,
                        leaf as *mut KnaMap_TreeNodeBase<*mut ValueNode, *mut ValueNode>,
                    );
                    break 'next;
                }
                if write_idx < old_count {
                    (*leaf).base.num_keys = write_idx as u16;
                }
                new_total_size = new_total_size.wrapping_add(write_idx);
                if tree_detached {
                    Self::maglev_AppendOrCoalesceLeaf_SmallVector_LeafNode_ptr_64_ref_LeafNode_ptr_b39fb(
                        this, out_leaves, leaf,
                    );
                }
            }
            leaf_idx = leaf_idx.wrapping_add(1);
        }
        if !tree_detached {
            return 0;
        }
        Self::BuildTreeFromLeaves(this, out_leaves, new_total_size);
        old_total_size.wrapping_sub(new_total_size)
    }

    #[inline]
    pub unsafe fn maglev_EraseIf_Lambda_Lambda_ref_382_8d5af(
        this: *mut Self,
        pred: *mut KnownNodeAspects_RemoveBackedgeNodesIf_Lambda_call_Lambda_call_Lambda,
    ) -> usize {
        if (*this).root_.is_null() {
            return 0;
        }
        let process_leaf = maglev_KnaMap_ValueNode_ptr_ValueNode_ptr_EraseIf_Lambda_Lambda_385_4b086 {
            pred,
            _of: std::marker::PhantomData,
        };
        if (*(*this).root_).is_leaf {
            let mut leaf = (*this).root_ as *mut KnaMap_ValueNode_ptr_ValueNode_ptr_LeafNode;
            let old_count = (*leaf).base.num_keys as usize;
            let write_idx = maglev_KnaMap_ValueNode_ptr_ValueNode_ptr_EraseIf_Lambda_Lambda_385_4b086::maglev_call_Lambda_LeafNode_ptr_ref_bool_Lambda_ref_const_385_30d6f(&raw const process_leaf, &raw mut leaf, (*leaf).base.ref_count == 1, &mut maglev_KnaMap_ValueNode_ptr_ValueNode_ptr_EraseIf_Lambda_Lambda_438_d0d89 { this_: this, _of: std::marker::PhantomData });
            let erased = old_count.wrapping_sub(write_idx);
            if erased == 0 {
                return 0;
            }
            if write_idx == 0 {
                Self::maglev_Release_TreeNodeBase_ptr_9e417(this, (*this).root_);
                (*this).root_ = std::ptr::null_mut::<KnaMap_TreeNodeBase<*mut ValueNode, *mut ValueNode>>();
                (*this).size_ = 0;
                return erased;
            }
            (*leaf).base.num_keys = write_idx as u16;
            (*this).size_ = (*this).size_.wrapping_sub(erased as u32);
            return erased;
        }
        rt::local!(old_leaves, base_SmallVector_LeafNode_ptr_64_c9620);
        base_SmallVector_LeafNode_ptr_64_c9620::ctor::<{ base_kInlineSize_092cb }>(old_leaves);
        let _old_leaves = rt::guard(old_leaves);
        Self::CollectLeaves((*this).root_, old_leaves);
        rt::local!(out_leaves, base_SmallVector_LeafNode_ptr_64_c9620);
        base_SmallVector_LeafNode_ptr_64_c9620::ctor::<{ base_kInlineSize_092cb }>(out_leaves);
        let _out_leaves = rt::guard(out_leaves);
        let mut tree_detached = false;
        let mut leaf_idx: usize = 0;
        // Transfers ownership of all leaves from the internal tree to `old_leaves`
        // on the first mutation/erasure: increments each leaf's ref_count before
        // releasing `root_` (which drops the internal nodes' references), so leaves
        // exclusively owned by `*this` end up with `ref_count == 1`.
        let mut ensure_detached = maglev_KnaMap_ValueNode_ptr_ValueNode_ptr_EraseIf_Lambda_Lambda_467_643c9 {
            tree_detached: &raw mut tree_detached,
            old_leaves,
            this_: this,
            out_leaves,
            leaf_idx: &raw mut leaf_idx,
            _of: std::marker::PhantomData,
        };
        let old_total_size = (*this).size_ as usize;
        let mut new_total_size: usize = 0;
        while leaf_idx < base_SmallVector_LeafNode_ptr_64_c9620::size(old_leaves) {
            'next: {
                let mut leaf = *base_SmallVector_LeafNode_ptr_64_c9620::op_index(old_leaves, leaf_idx);
                let old_count = (*leaf).base.num_keys as usize;
                let write_idx = maglev_KnaMap_ValueNode_ptr_ValueNode_ptr_EraseIf_Lambda_Lambda_385_4b086::maglev_call_Lambda_LeafNode_ptr_ref_bool_Lambda_ref_const_385_57ee7(&raw const process_leaf, &raw mut leaf, tree_detached && (*leaf).base.ref_count == 1, &mut maglev_KnaMap_ValueNode_ptr_ValueNode_ptr_EraseIf_Lambda_Lambda_485_97c58 { ensure_detached: &raw mut ensure_detached, this_: this, _of: std::marker::PhantomData });
                if write_idx == 0 {
                    maglev_KnaMap_ValueNode_ptr_ValueNode_ptr_EraseIf_Lambda_Lambda_467_643c9::maglev_call_const_2f8d1(
                        &raw const ensure_detached,
                    );
                    Self::maglev_Release_TreeNodeBase_ptr_9e417(
                        this,
                        leaf as *mut KnaMap_TreeNodeBase<*mut ValueNode, *mut ValueNode>,
                    );
                    break 'next;
                }
                if write_idx < old_count {
                    (*leaf).base.num_keys = write_idx as u16;
                }
                new_total_size = new_total_size.wrapping_add(write_idx);
                if tree_detached {
                    Self::maglev_AppendOrCoalesceLeaf_SmallVector_LeafNode_ptr_64_ref_LeafNode_ptr_b39fb(
                        this, out_leaves, leaf,
                    );
                }
            }
            leaf_idx = leaf_idx.wrapping_add(1);
        }
        if !tree_detached {
            return 0;
        }
        Self::BuildTreeFromLeaves(this, out_leaves, new_total_size);
        old_total_size.wrapping_sub(new_total_size)
    }

    #[inline]
    pub unsafe fn maglev_EraseIf_Lambda_Lambda_ref_382_df26d(
        this: *mut Self,
        pred: *mut KnownNodeAspects_ClearUnstableNodeAspectsForElementsTransition_Lambda_700,
    ) -> usize {
        if (*this).root_.is_null() {
            return 0;
        }
        let process_leaf = maglev_KnaMap_ValueNode_ptr_ValueNode_ptr_EraseIf_Lambda_Lambda_385_e8aae {
            pred,
            _of: std::marker::PhantomData,
        };
        if (*(*this).root_).is_leaf {
            let mut leaf = (*this).root_ as *mut KnaMap_ValueNode_ptr_ValueNode_ptr_LeafNode;
            let old_count = (*leaf).base.num_keys as usize;
            let write_idx = maglev_KnaMap_ValueNode_ptr_ValueNode_ptr_EraseIf_Lambda_Lambda_385_e8aae::maglev_call_Lambda_LeafNode_ptr_ref_bool_Lambda_ref_const_385_3b2f5(&raw const process_leaf, &raw mut leaf, (*leaf).base.ref_count == 1, &mut maglev_KnaMap_ValueNode_ptr_ValueNode_ptr_EraseIf_Lambda_Lambda_438_bd7ca { this_: this, _of: std::marker::PhantomData });
            let erased = old_count.wrapping_sub(write_idx);
            if erased == 0 {
                return 0;
            }
            if write_idx == 0 {
                Self::maglev_Release_TreeNodeBase_ptr_9e417(this, (*this).root_);
                (*this).root_ = std::ptr::null_mut::<KnaMap_TreeNodeBase<*mut ValueNode, *mut ValueNode>>();
                (*this).size_ = 0;
                return erased;
            }
            (*leaf).base.num_keys = write_idx as u16;
            (*this).size_ = (*this).size_.wrapping_sub(erased as u32);
            return erased;
        }
        rt::local!(old_leaves, base_SmallVector_LeafNode_ptr_64_c9620);
        base_SmallVector_LeafNode_ptr_64_c9620::ctor::<{ base_kInlineSize_092cb }>(old_leaves);
        let _old_leaves = rt::guard(old_leaves);
        Self::CollectLeaves((*this).root_, old_leaves);
        rt::local!(out_leaves, base_SmallVector_LeafNode_ptr_64_c9620);
        base_SmallVector_LeafNode_ptr_64_c9620::ctor::<{ base_kInlineSize_092cb }>(out_leaves);
        let _out_leaves = rt::guard(out_leaves);
        let mut tree_detached = false;
        let mut leaf_idx: usize = 0;
        // Transfers ownership of all leaves from the internal tree to `old_leaves`
        // on the first mutation/erasure: increments each leaf's ref_count before
        // releasing `root_` (which drops the internal nodes' references), so leaves
        // exclusively owned by `*this` end up with `ref_count == 1`.
        let mut ensure_detached = maglev_KnaMap_ValueNode_ptr_ValueNode_ptr_EraseIf_Lambda_Lambda_467_22fa1 {
            tree_detached: &raw mut tree_detached,
            old_leaves,
            this_: this,
            out_leaves,
            leaf_idx: &raw mut leaf_idx,
            _of: std::marker::PhantomData,
        };
        let old_total_size = (*this).size_ as usize;
        let mut new_total_size: usize = 0;
        while leaf_idx < base_SmallVector_LeafNode_ptr_64_c9620::size(old_leaves) {
            'next: {
                let mut leaf = *base_SmallVector_LeafNode_ptr_64_c9620::op_index(old_leaves, leaf_idx);
                let old_count = (*leaf).base.num_keys as usize;
                let write_idx = maglev_KnaMap_ValueNode_ptr_ValueNode_ptr_EraseIf_Lambda_Lambda_385_e8aae::maglev_call_Lambda_LeafNode_ptr_ref_bool_Lambda_ref_const_385_d904f(&raw const process_leaf, &raw mut leaf, tree_detached && (*leaf).base.ref_count == 1, &mut maglev_KnaMap_ValueNode_ptr_ValueNode_ptr_EraseIf_Lambda_Lambda_485_ec88a { ensure_detached: &raw mut ensure_detached, this_: this, _of: std::marker::PhantomData });
                if write_idx == 0 {
                    maglev_KnaMap_ValueNode_ptr_ValueNode_ptr_EraseIf_Lambda_Lambda_467_22fa1::maglev_call_const_2f8d1(
                        &raw const ensure_detached,
                    );
                    Self::maglev_Release_TreeNodeBase_ptr_9e417(
                        this,
                        leaf as *mut KnaMap_TreeNodeBase<*mut ValueNode, *mut ValueNode>,
                    );
                    break 'next;
                }
                if write_idx < old_count {
                    (*leaf).base.num_keys = write_idx as u16;
                }
                new_total_size = new_total_size.wrapping_add(write_idx);
                if tree_detached {
                    Self::maglev_AppendOrCoalesceLeaf_SmallVector_LeafNode_ptr_64_ref_LeafNode_ptr_b39fb(
                        this, out_leaves, leaf,
                    );
                }
            }
            leaf_idx = leaf_idx.wrapping_add(1);
        }
        if !tree_detached {
            return 0;
        }
        Self::BuildTreeFromLeaves(this, out_leaves, new_total_size);
        old_total_size.wrapping_sub(new_total_size)
    }

    #[inline]
    pub unsafe fn maglev_EraseIf_Lambda_Lambda_ref_382_9c65f(
        this: *mut Self,
        pred: *mut KnownNodeAspects_ctor_Lambda_call_Lambda,
    ) -> usize {
        if (*this).root_.is_null() {
            return 0;
        }
        let process_leaf = maglev_KnaMap_ValueNode_ptr_ValueNode_ptr_EraseIf_Lambda_Lambda_385_a1f04 {
            pred,
            _of: std::marker::PhantomData,
        };
        if (*(*this).root_).is_leaf {
            let mut leaf = (*this).root_ as *mut KnaMap_ValueNode_ptr_ValueNode_ptr_LeafNode;
            let old_count = (*leaf).base.num_keys as usize;
            let write_idx = maglev_KnaMap_ValueNode_ptr_ValueNode_ptr_EraseIf_Lambda_Lambda_385_a1f04::maglev_call_Lambda_LeafNode_ptr_ref_bool_Lambda_ref_const_385_552bc(&raw const process_leaf, &raw mut leaf, (*leaf).base.ref_count == 1, &mut maglev_KnaMap_ValueNode_ptr_ValueNode_ptr_EraseIf_Lambda_Lambda_438_8705c { this_: this, _of: std::marker::PhantomData });
            let erased = old_count.wrapping_sub(write_idx);
            if erased == 0 {
                return 0;
            }
            if write_idx == 0 {
                Self::maglev_Release_TreeNodeBase_ptr_9e417(this, (*this).root_);
                (*this).root_ = std::ptr::null_mut::<KnaMap_TreeNodeBase<*mut ValueNode, *mut ValueNode>>();
                (*this).size_ = 0;
                return erased;
            }
            (*leaf).base.num_keys = write_idx as u16;
            (*this).size_ = (*this).size_.wrapping_sub(erased as u32);
            return erased;
        }
        rt::local!(old_leaves, base_SmallVector_LeafNode_ptr_64_c9620);
        base_SmallVector_LeafNode_ptr_64_c9620::ctor::<{ base_kInlineSize_092cb }>(old_leaves);
        let _old_leaves = rt::guard(old_leaves);
        Self::CollectLeaves((*this).root_, old_leaves);
        rt::local!(out_leaves, base_SmallVector_LeafNode_ptr_64_c9620);
        base_SmallVector_LeafNode_ptr_64_c9620::ctor::<{ base_kInlineSize_092cb }>(out_leaves);
        let _out_leaves = rt::guard(out_leaves);
        let mut tree_detached = false;
        let mut leaf_idx: usize = 0;
        // Transfers ownership of all leaves from the internal tree to `old_leaves`
        // on the first mutation/erasure: increments each leaf's ref_count before
        // releasing `root_` (which drops the internal nodes' references), so leaves
        // exclusively owned by `*this` end up with `ref_count == 1`.
        let mut ensure_detached = maglev_KnaMap_ValueNode_ptr_ValueNode_ptr_EraseIf_Lambda_Lambda_467_edc2f {
            tree_detached: &raw mut tree_detached,
            old_leaves,
            this_: this,
            out_leaves,
            leaf_idx: &raw mut leaf_idx,
            _of: std::marker::PhantomData,
        };
        let old_total_size = (*this).size_ as usize;
        let mut new_total_size: usize = 0;
        while leaf_idx < base_SmallVector_LeafNode_ptr_64_c9620::size(old_leaves) {
            'next: {
                let mut leaf = *base_SmallVector_LeafNode_ptr_64_c9620::op_index(old_leaves, leaf_idx);
                let old_count = (*leaf).base.num_keys as usize;
                let write_idx = maglev_KnaMap_ValueNode_ptr_ValueNode_ptr_EraseIf_Lambda_Lambda_385_a1f04::maglev_call_Lambda_LeafNode_ptr_ref_bool_Lambda_ref_const_385_e18a3(&raw const process_leaf, &raw mut leaf, tree_detached && (*leaf).base.ref_count == 1, &mut maglev_KnaMap_ValueNode_ptr_ValueNode_ptr_EraseIf_Lambda_Lambda_485_7c3ba { ensure_detached: &raw mut ensure_detached, this_: this, _of: std::marker::PhantomData });
                if write_idx == 0 {
                    maglev_KnaMap_ValueNode_ptr_ValueNode_ptr_EraseIf_Lambda_Lambda_467_edc2f::maglev_call_const_2f8d1(
                        &raw const ensure_detached,
                    );
                    Self::maglev_Release_TreeNodeBase_ptr_9e417(
                        this,
                        leaf as *mut KnaMap_TreeNodeBase<*mut ValueNode, *mut ValueNode>,
                    );
                    break 'next;
                }
                if write_idx < old_count {
                    (*leaf).base.num_keys = write_idx as u16;
                }
                new_total_size = new_total_size.wrapping_add(write_idx);
                if tree_detached {
                    Self::maglev_AppendOrCoalesceLeaf_SmallVector_LeafNode_ptr_64_ref_LeafNode_ptr_b39fb(
                        this, out_leaves, leaf,
                    );
                }
            }
            leaf_idx = leaf_idx.wrapping_add(1);
        }
        if !tree_detached {
            return 0;
        }
        Self::BuildTreeFromLeaves(this, out_leaves, new_total_size);
        old_total_size.wrapping_sub(new_total_size)
    }

    #[inline]
    pub unsafe fn DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_KnaMap_ValueNode_ptr_ValueNode_ptr_ref(
        this: *mut Self,
        rhs: *const Self,
        merge: *mut KnownNodeAspects_MergeForLoop_Lambda_call_Lambda_353,
        keep_lhs_only: *mut NeverKeepLhsOnly,
    ) {
        if (*this).root_.is_null() {
            return;
        }
        if (*rhs).root_.is_null() {
            Self::maglev_clear_7782b(this);
            return;
        }
        if Self::IsSharedWith(this, rhs)
            && Self::CanSkipSharedRange::<
                KnaMap_ValueNode_ptr_ValueNode_ptr_const_iterator,
                *mut KnownNodeAspects_MergeForLoop_Lambda_call_Lambda_353,
                true,
            >(Self::begin(this), Self::end(this), merge)
        {
            return;
        }
        let mut rhs_it = Self::begin(rhs);
        let mut rhs_end = Self::end(rhs);
        let mut eval_entry =
            KnaMap_ValueNode_ptr_ValueNode_ptr_DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_Lambda_551 {
                merge,
                _of: std::marker::PhantomData,
            };
        let process_leaf =
            KnaMap_ValueNode_ptr_ValueNode_ptr_DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_Lambda_567 {
                rhs_it: &raw mut rhs_it,
                rhs_end: &raw mut rhs_end,
                eval_entry: &raw mut eval_entry,
                keep_lhs_only,
                _of: std::marker::PhantomData,
            };
        if (*(*this).root_).is_leaf {
            let mut leaf = (*this).root_ as *mut KnaMap_ValueNode_ptr_ValueNode_ptr_LeafNode;
            let old_count = (*leaf).base.num_keys as usize;
            let write_idx = KnaMap_ValueNode_ptr_ValueNode_ptr_DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_Lambda_567::maglev_call_Lambda_LeafNode_ptr_ref_bool_Lambda_ref_const_567_dfe7f(&raw const process_leaf, &raw mut leaf, (*leaf).base.ref_count == 1, &mut KnaMap_ValueNode_ptr_ValueNode_ptr_DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_Lambda_638 { this_: this, _of: std::marker::PhantomData });
            if write_idx == old_count {
                return;
            }
            if write_idx == 0 {
                Self::maglev_Release_TreeNodeBase_ptr_9e417(this, (*this).root_);
                (*this).root_ = std::ptr::null_mut::<KnaMap_TreeNodeBase<*mut ValueNode, *mut ValueNode>>();
                (*this).size_ = 0;
                return;
            }
            (*leaf).base.num_keys = write_idx as u16;
            (*this).size_ = write_idx as u32;
            return;
        }
        rt::local!(old_leaves, base_SmallVector_LeafNode_ptr_64_c9620);
        base_SmallVector_LeafNode_ptr_64_c9620::ctor::<{ base_kInlineSize_092cb }>(old_leaves);
        let _old_leaves = rt::guard(old_leaves);
        Self::CollectLeaves((*this).root_, old_leaves);
        rt::local!(out_leaves, base_SmallVector_LeafNode_ptr_64_c9620);
        base_SmallVector_LeafNode_ptr_64_c9620::ctor::<{ base_kInlineSize_092cb }>(out_leaves);
        let _out_leaves = rt::guard(out_leaves);
        let mut tree_detached = false;
        let mut leaf_idx: usize = 0;
        let mut ensure_detached =
            KnaMap_ValueNode_ptr_ValueNode_ptr_DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_Lambda_662 {
                tree_detached: &raw mut tree_detached,
                old_leaves,
                this_: this,
                out_leaves,
                leaf_idx: &raw mut leaf_idx,
                _of: std::marker::PhantomData,
            };
        let mut new_total_size: usize = 0;
        while leaf_idx < base_SmallVector_LeafNode_ptr_64_c9620::size(old_leaves) {
            'next: {
                let mut leaf = *base_SmallVector_LeafNode_ptr_64_c9620::op_index(old_leaves, leaf_idx);
                let old_count = (*leaf).base.num_keys as usize;
                let first_k = KnaMap_ValueNode_ptr_ValueNode_ptr_LeafNode::key(leaf, 0);
                while KnaMap_ValueNode_ptr_ValueNode_ptr_const_iterator::op_ne(&raw const rhs_it, &raw const rhs_end)
                    && (*KnaMap_ValueNode_ptr_ValueNode_ptr_const_iterator::op_arrow(&raw const rhs_it)).first
                        < *first_k
                {
                    KnaMap_ValueNode_ptr_ValueNode_ptr_const_iterator::maglev_op_inc_c8a69(&raw mut rhs_it);
                }
                if KnaMap_ValueNode_ptr_ValueNode_ptr_const_iterator::op_ne(&raw const rhs_it, &raw const rhs_end)
                    && KnaMap_ValueNode_ptr_ValueNode_ptr_const_iterator::CurrentLeaf(&raw const rhs_it)
                        == leaf as *const KnaMap_ValueNode_ptr_ValueNode_ptr_LeafNode
                    && Self::CanSkipSharedRange::<
                        *mut pair<*mut ValueNode, *mut ValueNode>,
                        *mut KnownNodeAspects_MergeForLoop_Lambda_call_Lambda_353,
                        true,
                    >(
                        KnaMap_ValueNode_ptr_ValueNode_ptr_LeafNode::entries(leaf),
                        KnaMap_ValueNode_ptr_ValueNode_ptr_LeafNode::entries(leaf).add(old_count),
                        merge,
                    )
                {
                    KnaMap_ValueNode_ptr_ValueNode_ptr_const_iterator::maglev_SkipCurrentLeaf_5b805(&raw mut rhs_it);
                    new_total_size = new_total_size.wrapping_add(old_count);
                    if tree_detached {
                        Self::maglev_AppendOrCoalesceLeaf_SmallVector_LeafNode_ptr_64_ref_LeafNode_ptr_b39fb(
                            this, out_leaves, leaf,
                        );
                    }
                    break 'next;
                }
                let write_idx = KnaMap_ValueNode_ptr_ValueNode_ptr_DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_Lambda_567::maglev_call_Lambda_LeafNode_ptr_ref_bool_Lambda_ref_const_567_3f89f(&raw const process_leaf, &raw mut leaf, tree_detached && (*leaf).base.ref_count == 1, &mut KnaMap_ValueNode_ptr_ValueNode_ptr_DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_Lambda_694 { ensure_detached: &raw mut ensure_detached, this_: this, _of: std::marker::PhantomData });
                if write_idx == 0 {
                    KnaMap_ValueNode_ptr_ValueNode_ptr_DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_Lambda_662::maglev_call_const_3a3d9(&raw const ensure_detached);
                    Self::maglev_Release_TreeNodeBase_ptr_9e417(
                        this,
                        leaf as *mut KnaMap_TreeNodeBase<*mut ValueNode, *mut ValueNode>,
                    );
                    break 'next;
                }
                if write_idx < old_count {
                    (*leaf).base.num_keys = write_idx as u16;
                }
                new_total_size = new_total_size.wrapping_add(write_idx);
                if tree_detached {
                    Self::maglev_AppendOrCoalesceLeaf_SmallVector_LeafNode_ptr_64_ref_LeafNode_ptr_b39fb(
                        this, out_leaves, leaf,
                    );
                }
            }
            leaf_idx = leaf_idx.wrapping_add(1);
        }
        if !tree_detached {
            return;
        }
        Self::BuildTreeFromLeaves(this, out_leaves, new_total_size);
    }

    #[inline]
    pub unsafe fn DestructivelyMergeWith_Lambda_ref_Lambda_ref_KnaMap_ValueNode_ptr_ValueNode_ptr_ref(
        this: *mut Self,
        rhs: *const Self,
        merge: *mut KnownNodeAspects_MergeForLoop_Lambda_375,
        keep_lhs_only: *mut KnownNodeAspects_MergeForLoop_Lambda_371,
    ) {
        if (*this).root_.is_null() {
            return;
        }
        if (*rhs).root_.is_null() {
            Self::maglev_EraseIf_Lambda_Lambda_ref_382_30ec2(
                this,
                &mut KnaMap_ValueNode_ptr_ValueNode_ptr_DestructivelyMergeWith_Lambda_ref_Lambda_ref_Lambda_537 {
                    keep_lhs_only,
                    _of: std::marker::PhantomData,
                },
            );
            return;
        }
        if Self::IsSharedWith(this, rhs)
            && Self::CanSkipSharedRange::<
                KnaMap_ValueNode_ptr_ValueNode_ptr_const_iterator,
                *mut KnownNodeAspects_MergeForLoop_Lambda_375,
                false,
            >(Self::begin(this), Self::end(this), merge)
        {
            return;
        }
        let mut rhs_it = Self::begin(rhs);
        let mut rhs_end = Self::end(rhs);
        let mut eval_entry =
            KnaMap_ValueNode_ptr_ValueNode_ptr_DestructivelyMergeWith_Lambda_ref_Lambda_ref_Lambda_551 {
                merge,
                _of: std::marker::PhantomData,
            };
        let process_leaf = KnaMap_ValueNode_ptr_ValueNode_ptr_DestructivelyMergeWith_Lambda_ref_Lambda_ref_Lambda_567 {
            rhs_it: &raw mut rhs_it,
            rhs_end: &raw mut rhs_end,
            eval_entry: &raw mut eval_entry,
            keep_lhs_only,
            _of: std::marker::PhantomData,
        };
        if (*(*this).root_).is_leaf {
            let mut leaf = (*this).root_ as *mut KnaMap_ValueNode_ptr_ValueNode_ptr_LeafNode;
            let old_count = (*leaf).base.num_keys as usize;
            let write_idx = KnaMap_ValueNode_ptr_ValueNode_ptr_DestructivelyMergeWith_Lambda_ref_Lambda_ref_Lambda_567::maglev_call_Lambda_LeafNode_ptr_ref_bool_Lambda_ref_const_567_05664(&raw const process_leaf, &raw mut leaf, (*leaf).base.ref_count == 1, &mut KnaMap_ValueNode_ptr_ValueNode_ptr_DestructivelyMergeWith_Lambda_ref_Lambda_ref_Lambda_638 { this_: this, _of: std::marker::PhantomData });
            if write_idx == old_count {
                return;
            }
            if write_idx == 0 {
                Self::maglev_Release_TreeNodeBase_ptr_9e417(this, (*this).root_);
                (*this).root_ = std::ptr::null_mut::<KnaMap_TreeNodeBase<*mut ValueNode, *mut ValueNode>>();
                (*this).size_ = 0;
                return;
            }
            (*leaf).base.num_keys = write_idx as u16;
            (*this).size_ = write_idx as u32;
            return;
        }
        rt::local!(old_leaves, base_SmallVector_LeafNode_ptr_64_c9620);
        base_SmallVector_LeafNode_ptr_64_c9620::ctor::<{ base_kInlineSize_092cb }>(old_leaves);
        let _old_leaves = rt::guard(old_leaves);
        Self::CollectLeaves((*this).root_, old_leaves);
        rt::local!(out_leaves, base_SmallVector_LeafNode_ptr_64_c9620);
        base_SmallVector_LeafNode_ptr_64_c9620::ctor::<{ base_kInlineSize_092cb }>(out_leaves);
        let _out_leaves = rt::guard(out_leaves);
        let mut tree_detached = false;
        let mut leaf_idx: usize = 0;
        let mut ensure_detached =
            KnaMap_ValueNode_ptr_ValueNode_ptr_DestructivelyMergeWith_Lambda_ref_Lambda_ref_Lambda_662 {
                tree_detached: &raw mut tree_detached,
                old_leaves,
                this_: this,
                out_leaves,
                leaf_idx: &raw mut leaf_idx,
                _of: std::marker::PhantomData,
            };
        let mut new_total_size: usize = 0;
        while leaf_idx < base_SmallVector_LeafNode_ptr_64_c9620::size(old_leaves) {
            'next: {
                let mut leaf = *base_SmallVector_LeafNode_ptr_64_c9620::op_index(old_leaves, leaf_idx);
                let old_count = (*leaf).base.num_keys as usize;
                let first_k = KnaMap_ValueNode_ptr_ValueNode_ptr_LeafNode::key(leaf, 0);
                while KnaMap_ValueNode_ptr_ValueNode_ptr_const_iterator::op_ne(&raw const rhs_it, &raw const rhs_end)
                    && (*KnaMap_ValueNode_ptr_ValueNode_ptr_const_iterator::op_arrow(&raw const rhs_it)).first
                        < *first_k
                {
                    KnaMap_ValueNode_ptr_ValueNode_ptr_const_iterator::maglev_op_inc_c8a69(&raw mut rhs_it);
                }
                if KnaMap_ValueNode_ptr_ValueNode_ptr_const_iterator::op_ne(&raw const rhs_it, &raw const rhs_end)
                    && KnaMap_ValueNode_ptr_ValueNode_ptr_const_iterator::CurrentLeaf(&raw const rhs_it)
                        == leaf as *const KnaMap_ValueNode_ptr_ValueNode_ptr_LeafNode
                    && Self::CanSkipSharedRange::<
                        *mut pair<*mut ValueNode, *mut ValueNode>,
                        *mut KnownNodeAspects_MergeForLoop_Lambda_375,
                        false,
                    >(
                        KnaMap_ValueNode_ptr_ValueNode_ptr_LeafNode::entries(leaf),
                        KnaMap_ValueNode_ptr_ValueNode_ptr_LeafNode::entries(leaf).add(old_count),
                        merge,
                    )
                {
                    KnaMap_ValueNode_ptr_ValueNode_ptr_const_iterator::maglev_SkipCurrentLeaf_5b805(&raw mut rhs_it);
                    new_total_size = new_total_size.wrapping_add(old_count);
                    if tree_detached {
                        Self::maglev_AppendOrCoalesceLeaf_SmallVector_LeafNode_ptr_64_ref_LeafNode_ptr_b39fb(
                            this, out_leaves, leaf,
                        );
                    }
                    break 'next;
                }
                let write_idx = KnaMap_ValueNode_ptr_ValueNode_ptr_DestructivelyMergeWith_Lambda_ref_Lambda_ref_Lambda_567::maglev_call_Lambda_LeafNode_ptr_ref_bool_Lambda_ref_const_567_ed067(&raw const process_leaf, &raw mut leaf, tree_detached && (*leaf).base.ref_count == 1, &mut KnaMap_ValueNode_ptr_ValueNode_ptr_DestructivelyMergeWith_Lambda_ref_Lambda_ref_Lambda_694 { ensure_detached: &raw mut ensure_detached, this_: this, _of: std::marker::PhantomData });
                if write_idx == 0 {
                    KnaMap_ValueNode_ptr_ValueNode_ptr_DestructivelyMergeWith_Lambda_ref_Lambda_ref_Lambda_662::maglev_call_const_3a3d9(&raw const ensure_detached);
                    Self::maglev_Release_TreeNodeBase_ptr_9e417(
                        this,
                        leaf as *mut KnaMap_TreeNodeBase<*mut ValueNode, *mut ValueNode>,
                    );
                    break 'next;
                }
                if write_idx < old_count {
                    (*leaf).base.num_keys = write_idx as u16;
                }
                new_total_size = new_total_size.wrapping_add(write_idx);
                if tree_detached {
                    Self::maglev_AppendOrCoalesceLeaf_SmallVector_LeafNode_ptr_64_ref_LeafNode_ptr_b39fb(
                        this, out_leaves, leaf,
                    );
                }
            }
            leaf_idx = leaf_idx.wrapping_add(1);
        }
        if !tree_detached {
            return;
        }
        Self::BuildTreeFromLeaves(this, out_leaves, new_total_size);
    }

    #[inline]
    pub unsafe fn DestructivelyMergeWith_DefaultMergeFunc_a509(
        this: *mut Self,
        rhs: *const Self,
        merge: *mut DefaultMergeFunc,
        keep_lhs_only: *mut NeverKeepLhsOnly,
    ) {
        if (*this).root_.is_null() {
            return;
        }
        if (*rhs).root_.is_null() {
            Self::maglev_clear_7782b(this);
            return;
        }
        if Self::IsSharedWith(this, rhs)
            && Self::CanSkipSharedRange::<KnaMap_ValueNode_ptr_ValueNode_ptr_const_iterator, DefaultMergeFunc, true>(
                Self::begin(this),
                Self::end(this),
                *merge,
            )
        {
            return;
        }
        let mut rhs_it = Self::begin(rhs);
        let mut rhs_end = Self::end(rhs);
        let mut eval_entry =
            KnaMap_ValueNode_ptr_ValueNode_ptr_DestructivelyMergeWith_DefaultMergeFunc_a509_Lambda_551 {
                merge,
                _of: std::marker::PhantomData,
            };
        let process_leaf = KnaMap_ValueNode_ptr_ValueNode_ptr_DestructivelyMergeWith_DefaultMergeFunc_a509_Lambda_567 {
            rhs_it: &raw mut rhs_it,
            rhs_end: &raw mut rhs_end,
            eval_entry: &raw mut eval_entry,
            keep_lhs_only,
            _of: std::marker::PhantomData,
        };
        if (*(*this).root_).is_leaf {
            let mut leaf = (*this).root_ as *mut KnaMap_ValueNode_ptr_ValueNode_ptr_LeafNode;
            let old_count = (*leaf).base.num_keys as usize;
            let write_idx = KnaMap_ValueNode_ptr_ValueNode_ptr_DestructivelyMergeWith_DefaultMergeFunc_a509_Lambda_567::maglev_call_Lambda_LeafNode_ptr_ref_bool_Lambda_ref_const_567_9deff(&raw const process_leaf, &raw mut leaf, (*leaf).base.ref_count == 1, &mut KnaMap_ValueNode_ptr_ValueNode_ptr_DestructivelyMergeWith_DefaultMergeFunc_a509_Lambda_638 { this_: this, _of: std::marker::PhantomData });
            if write_idx == old_count {
                return;
            }
            if write_idx == 0 {
                Self::maglev_Release_TreeNodeBase_ptr_9e417(this, (*this).root_);
                (*this).root_ = std::ptr::null_mut::<KnaMap_TreeNodeBase<*mut ValueNode, *mut ValueNode>>();
                (*this).size_ = 0;
                return;
            }
            (*leaf).base.num_keys = write_idx as u16;
            (*this).size_ = write_idx as u32;
            return;
        }
        rt::local!(old_leaves, base_SmallVector_LeafNode_ptr_64_c9620);
        base_SmallVector_LeafNode_ptr_64_c9620::ctor::<{ base_kInlineSize_092cb }>(old_leaves);
        let _old_leaves = rt::guard(old_leaves);
        Self::CollectLeaves((*this).root_, old_leaves);
        rt::local!(out_leaves, base_SmallVector_LeafNode_ptr_64_c9620);
        base_SmallVector_LeafNode_ptr_64_c9620::ctor::<{ base_kInlineSize_092cb }>(out_leaves);
        let _out_leaves = rt::guard(out_leaves);
        let mut tree_detached = false;
        let mut leaf_idx: usize = 0;
        let mut ensure_detached =
            KnaMap_ValueNode_ptr_ValueNode_ptr_DestructivelyMergeWith_DefaultMergeFunc_a509_Lambda_662 {
                tree_detached: &raw mut tree_detached,
                old_leaves,
                this_: this,
                out_leaves,
                leaf_idx: &raw mut leaf_idx,
                _of: std::marker::PhantomData,
            };
        let mut new_total_size: usize = 0;
        while leaf_idx < base_SmallVector_LeafNode_ptr_64_c9620::size(old_leaves) {
            'next: {
                let mut leaf = *base_SmallVector_LeafNode_ptr_64_c9620::op_index(old_leaves, leaf_idx);
                let old_count = (*leaf).base.num_keys as usize;
                let first_k = KnaMap_ValueNode_ptr_ValueNode_ptr_LeafNode::key(leaf, 0);
                while KnaMap_ValueNode_ptr_ValueNode_ptr_const_iterator::op_ne(&raw const rhs_it, &raw const rhs_end)
                    && (*KnaMap_ValueNode_ptr_ValueNode_ptr_const_iterator::op_arrow(&raw const rhs_it)).first
                        < *first_k
                {
                    KnaMap_ValueNode_ptr_ValueNode_ptr_const_iterator::maglev_op_inc_c8a69(&raw mut rhs_it);
                }
                if KnaMap_ValueNode_ptr_ValueNode_ptr_const_iterator::op_ne(&raw const rhs_it, &raw const rhs_end)
                    && KnaMap_ValueNode_ptr_ValueNode_ptr_const_iterator::CurrentLeaf(&raw const rhs_it)
                        == leaf as *const KnaMap_ValueNode_ptr_ValueNode_ptr_LeafNode
                    && Self::CanSkipSharedRange::<*mut pair<*mut ValueNode, *mut ValueNode>, DefaultMergeFunc, true>(
                        KnaMap_ValueNode_ptr_ValueNode_ptr_LeafNode::entries(leaf),
                        KnaMap_ValueNode_ptr_ValueNode_ptr_LeafNode::entries(leaf).add(old_count),
                        *merge,
                    )
                {
                    KnaMap_ValueNode_ptr_ValueNode_ptr_const_iterator::maglev_SkipCurrentLeaf_5b805(&raw mut rhs_it);
                    new_total_size = new_total_size.wrapping_add(old_count);
                    if tree_detached {
                        Self::maglev_AppendOrCoalesceLeaf_SmallVector_LeafNode_ptr_64_ref_LeafNode_ptr_b39fb(
                            this, out_leaves, leaf,
                        );
                    }
                    break 'next;
                }
                let write_idx = KnaMap_ValueNode_ptr_ValueNode_ptr_DestructivelyMergeWith_DefaultMergeFunc_a509_Lambda_567::maglev_call_Lambda_LeafNode_ptr_ref_bool_Lambda_ref_const_567_f265c(&raw const process_leaf, &raw mut leaf, tree_detached && (*leaf).base.ref_count == 1, &mut KnaMap_ValueNode_ptr_ValueNode_ptr_DestructivelyMergeWith_DefaultMergeFunc_a509_Lambda_694 { ensure_detached: &raw mut ensure_detached, this_: this, _of: std::marker::PhantomData });
                if write_idx == 0 {
                    KnaMap_ValueNode_ptr_ValueNode_ptr_DestructivelyMergeWith_DefaultMergeFunc_a509_Lambda_662::maglev_call_const_3a3d9(&raw const ensure_detached);
                    Self::maglev_Release_TreeNodeBase_ptr_9e417(
                        this,
                        leaf as *mut KnaMap_TreeNodeBase<*mut ValueNode, *mut ValueNode>,
                    );
                    break 'next;
                }
                if write_idx < old_count {
                    (*leaf).base.num_keys = write_idx as u16;
                }
                new_total_size = new_total_size.wrapping_add(write_idx);
                if tree_detached {
                    Self::maglev_AppendOrCoalesceLeaf_SmallVector_LeafNode_ptr_64_ref_LeafNode_ptr_b39fb(
                        this, out_leaves, leaf,
                    );
                }
            }
            leaf_idx = leaf_idx.wrapping_add(1);
        }
        if !tree_detached {
            return;
        }
        Self::BuildTreeFromLeaves(this, out_leaves, new_total_size);
    }

    #[inline]
    pub unsafe fn Includes_fn_mutrtcvoid(
        this: *const Self,
        bs: *const Self,
        compare: Option<unsafe fn(*mut ValueNode, *mut ValueNode) -> bool>,
        is_empty: *mut rt::c_void,
    ) -> bool {
        if Self::IsSharedWith(this, bs) {
            return true;
        }
        let mut a = Self::begin(this);
        let mut b = Self::begin(bs);
        while KnaMap_ValueNode_ptr_ValueNode_ptr_const_iterator::op_ne(&raw const a, &Self::end(this)) {
            if KnaMap_ValueNode_ptr_ValueNode_ptr_const_iterator::op_ne(&raw const b, &Self::end(bs))
                && KnaMap_ValueNode_ptr_ValueNode_ptr_const_iterator::CurrentLeaf(&raw const a)
                    == KnaMap_ValueNode_ptr_ValueNode_ptr_const_iterator::CurrentLeaf(&raw const b)
                && KnaMap_ValueNode_ptr_ValueNode_ptr_const_iterator::CurrentIndex(&raw const a)
                    == KnaMap_ValueNode_ptr_ValueNode_ptr_const_iterator::CurrentIndex(&raw const b)
            {
                KnaMap_ValueNode_ptr_ValueNode_ptr_const_iterator::maglev_SkipCurrentLeaf_5b805(&raw mut a);
                KnaMap_ValueNode_ptr_ValueNode_ptr_const_iterator::maglev_SkipCurrentLeaf_5b805(&raw mut b);
                continue;
            }
            if KnaMap_ValueNode_ptr_ValueNode_ptr_const_iterator::op_eq(&raw const b, &Self::end(bs)) {
                return false;
            }
            while (*KnaMap_ValueNode_ptr_ValueNode_ptr_const_iterator::op_arrow(&raw const b)).first
                < (*KnaMap_ValueNode_ptr_ValueNode_ptr_const_iterator::op_arrow(&raw const a)).first
            {
                KnaMap_ValueNode_ptr_ValueNode_ptr_const_iterator::maglev_op_inc_c8a69(&raw mut b);
                if KnaMap_ValueNode_ptr_ValueNode_ptr_const_iterator::op_eq(&raw const b, &Self::end(bs)) {
                    return false;
                }
            }
            if (*KnaMap_ValueNode_ptr_ValueNode_ptr_const_iterator::op_arrow(&raw const a)).first
                != (*KnaMap_ValueNode_ptr_ValueNode_ptr_const_iterator::op_arrow(&raw const b)).first
            {
                return false;
            }
            if !rt::known(compare)(
                (*KnaMap_ValueNode_ptr_ValueNode_ptr_const_iterator::op_arrow(&raw const a)).second,
                (*KnaMap_ValueNode_ptr_ValueNode_ptr_const_iterator::op_arrow(&raw const b)).second,
            ) {
                return false;
            }
            KnaMap_ValueNode_ptr_ValueNode_ptr_const_iterator::maglev_op_inc_c8a69(&raw mut a);
            KnaMap_ValueNode_ptr_ValueNode_ptr_const_iterator::maglev_op_inc_c8a69(&raw mut b);
        }
        true
    }

    #[inline]
    pub unsafe fn ValueEquals_ValueNode_ptr_ref(a: *mut ValueNode, b: *mut ValueNode) -> bool { a == b }

    #[inline]
    pub unsafe fn maglev_InsertIntoNonFullLeaf_LeafNode_ptr_usize_ValueNode_ptr_ref_1078_d0978(
        leaf: *mut KnaMap_ValueNode_ptr_ValueNode_ptr_LeafNode,
        pos: usize,
        k: *const *mut ValueNode,
    ) -> *mut pair<*mut ValueNode, *mut ValueNode> {
        let entries = KnaMap_ValueNode_ptr_ValueNode_ptr_LeafNode::entries(leaf);
        let count = (*leaf).base.num_keys as usize;
        if pos < count {
            rt::new_at(entries.add(count), *entries.add(count.wrapping_sub(1)));
            let mut i = count.wrapping_sub(1);
            while i > pos {
                pair::<*mut ValueNode, *mut ValueNode>::__Cr_op_assign_T_a1b69(
                    entries.add(i),
                    entries.add(i.wrapping_sub(1)),
                );
                i = i.wrapping_sub(1);
            }
        }
        let res = rt::new_at(
            entries.add(pos),
            pair::<*mut ValueNode, *mut ValueNode>::__Cr_new_piecewise_construct_t_T_tuple_213_159f7(
                piecewise_construct,
                __Cr_forward_as_tuple_T_1154_3845f::<*const *mut ValueNode>(k),
                forward_as_tuple(),
            ),
        );
        (*leaf).base.num_keys = count.wrapping_add(1) as u16;
        res
    }

    #[inline]
    pub unsafe fn InsertIntoNonFullLeaf_ValueNode_ptr_ref(
        leaf: *mut KnaMap_ValueNode_ptr_ValueNode_ptr_LeafNode,
        pos: usize,
        k: *const *mut ValueNode,
        args: *mut *mut ValueNode,
    ) -> *mut pair<*mut ValueNode, *mut ValueNode> {
        let entries = KnaMap_ValueNode_ptr_ValueNode_ptr_LeafNode::entries(leaf);
        let count = (*leaf).base.num_keys as usize;
        if pos < count {
            rt::new_at(entries.add(count), *entries.add(count.wrapping_sub(1)));
            let mut i = count.wrapping_sub(1);
            while i > pos {
                pair::<*mut ValueNode, *mut ValueNode>::__Cr_op_assign_T_a1b69(
                    entries.add(i),
                    entries.add(i.wrapping_sub(1)),
                );
                i = i.wrapping_sub(1);
            }
        }
        let res = rt::new_at(
            entries.add(pos),
            pair::<*mut ValueNode, *mut ValueNode>::__Cr_new_piecewise_construct_t_T_T_213_099e1(
                piecewise_construct,
                __Cr_forward_as_tuple_T_1154_3845f::<*const *mut ValueNode>(k),
                __Cr_forward_as_tuple_T_1154_3845f::<*mut *mut ValueNode>(args),
            ),
        );
        (*leaf).base.num_keys = count.wrapping_add(1) as u16;
        res
    }

    #[inline]
    pub unsafe fn maglev_InsertImpl_ValueNode_ptr_ref_1098_98456(
        this: *mut Self,
        k: *const *mut ValueNode,
    ) -> __Cr_pair_e707_ce707 {
        if (*this).root_.is_null() {
            let mut leaf = Self::AllocLeaf(this);
            let res = Self::maglev_InsertIntoNonFullLeaf_LeafNode_ptr_usize_ValueNode_ptr_ref_1078_d0978(leaf, 0, k);
            (*this).root_ = leaf as *mut KnaMap_TreeNodeBase<*mut ValueNode, *mut ValueNode>;
            (*this).size_ = 1;
            return __Cr_pair_e707_ce707::__Cr_new_T_T_155_a811d(res, true);
        }
        rt::local!(path, [KnaMap_ValueNode_ptr_ValueNode_ptr_PathEntry; kMaxDepth]);
        let mut depth: usize = 0;
        let mut curr = (*this).root_;
        while !(*curr).is_leaf {
            let internal = curr as *mut maglev_KnaMap_InternalNode_12389<*mut ValueNode, *mut ValueNode>;
            let idx = Self::FindChildIndex_ValueNode_ptr_ref(internal, k);
            *(path as *mut KnaMap_ValueNode_ptr_ValueNode_ptr_PathEntry).add(depth) =
                KnaMap_ValueNode_ptr_ValueNode_ptr_PathEntry {
                    parent: internal,
                    child_idx: idx as u16,
                    _of: std::marker::PhantomData,
                };
            depth = depth.wrapping_add(1);
            curr = *(&raw mut (*internal).children as *mut *mut KnaMap_TreeNodeBase<*mut ValueNode, *mut ValueNode>)
                .add(idx);
        }
        let mut leaf = curr as *mut KnaMap_ValueNode_ptr_ValueNode_ptr_LeafNode;
        let pos = Self::LowerBound_ValueNode_ptr_ref(leaf, k);
        leaf = Self::maglev_UnsharePathToLeaf_PathEntry_ptr_usize_LeafNode_ptr_d71c1(
            this,
            path as *mut KnaMap_ValueNode_ptr_ValueNode_ptr_PathEntry,
            depth,
            leaf,
        );
        if pos < (*leaf).base.num_keys as usize && *KnaMap_ValueNode_ptr_ValueNode_ptr_LeafNode::key(leaf, pos) == *k {
            return __Cr_pair_e707_ce707::__Cr_new_T_T_155_a811d(
                KnaMap_ValueNode_ptr_ValueNode_ptr_LeafNode::entries(leaf).add(pos),
                false,
            );
        }
        (*this).size_ = (*this).size_.wrapping_add(1);
        if (*leaf).base.num_keys < 8 {
            return __Cr_pair_e707_ce707::__Cr_new_T_T_155_a811d(
                Self::maglev_InsertIntoNonFullLeaf_LeafNode_ptr_usize_ValueNode_ptr_ref_1078_d0978(leaf, pos, k),
                true,
            );
        }
        // Split full leaf into `leaf` (left) and `right`.
        let right = Self::AllocLeaf(this);
        let left_entries = KnaMap_ValueNode_ptr_ValueNode_ptr_LeafNode::entries(leaf);
        let right_entries = KnaMap_ValueNode_ptr_ValueNode_ptr_LeafNode::entries(right);
        let inserted_ptr: *mut pair<*mut ValueNode, *mut ValueNode> = if pos <= kMinKeys {
            for i in 0..kMinKeys {
                rt::new_at(right_entries.add(i), *left_entries.add(kMinKeys.wrapping_add(i)));
            }
            (*right).base.num_keys = kMinKeys as u16;
            (*leaf).base.num_keys = kMinKeys as u16;
            Self::maglev_InsertIntoNonFullLeaf_LeafNode_ptr_usize_ValueNode_ptr_ref_1078_d0978(leaf, pos, k)
        } else {
            let kSplit = kMinKeys + 1;
            let kRightInitial: usize = 8 - (kMinKeys + 1);
            for i in 0..kRightInitial {
                rt::new_at(right_entries.add(i), *left_entries.add(kSplit.wrapping_add(i)));
            }
            (*leaf).base.num_keys = kSplit as u16;
            (*right).base.num_keys = kRightInitial as u16;
            Self::maglev_InsertIntoNonFullLeaf_LeafNode_ptr_usize_ValueNode_ptr_ref_1078_d0978(
                right,
                pos.wrapping_sub(kSplit),
                k,
            )
        };
        let mut up_key = *KnaMap_ValueNode_ptr_ValueNode_ptr_LeafNode::key(right, 0);
        let mut up_child = right as *mut KnaMap_TreeNodeBase<*mut ValueNode, *mut ValueNode>;
        let mut d = (depth as i32).wrapping_sub(1);
        while d >= 0 {
            {
                let parent = (*(path as *mut KnaMap_ValueNode_ptr_ValueNode_ptr_PathEntry).offset(d as isize)).parent;
                let idx = (*(path as *mut KnaMap_ValueNode_ptr_ValueNode_ptr_PathEntry).offset(d as isize)).child_idx
                    as usize;
                let p_count = (*parent).base.num_keys as usize;
                if p_count < 8 {
                    let p_keys = maglev_KnaMap_InternalNode_12389::<*mut ValueNode, *mut ValueNode>::keys(parent);
                    let mut i = p_count;
                    while i > idx {
                        Self::SetKey(parent, i, *p_keys.add(i.wrapping_sub(1)));
                        *(&raw mut (*parent).children
                            as *mut *mut KnaMap_TreeNodeBase<*mut ValueNode, *mut ValueNode>)
                            .add(i.wrapping_add(1)) = *(&raw mut (*parent).children
                            as *mut *mut KnaMap_TreeNodeBase<*mut ValueNode, *mut ValueNode>)
                            .add(i);
                        i = i.wrapping_sub(1);
                    }
                    Self::SetKey(parent, idx, up_key);
                    *(&raw mut (*parent).children as *mut *mut KnaMap_TreeNodeBase<*mut ValueNode, *mut ValueNode>)
                        .add(idx.wrapping_add(1)) = up_child;
                    (*parent).base.num_keys = p_count.wrapping_add(1) as u16;
                    return __Cr_pair_e707_ce707::__Cr_new_T_T_155_a811d(inserted_ptr, true);
                }
                // Split full InternalNode `parent`.
                rt::local!(tmp_keys_buf, rt::Align8<[i8; 72]>);
                let tmp_keys = launder::<*mut *mut ValueNode>(&raw mut (*tmp_keys_buf).0 as *mut *mut ValueNode);
                rt::local!(tmp_children, [*mut KnaMap_TreeNodeBase<*mut ValueNode, *mut ValueNode>; 10]);
                let p_keys = maglev_KnaMap_InternalNode_12389::<*mut ValueNode, *mut ValueNode>::keys(parent)
                    as *const *mut ValueNode;
                for i in 0..idx {
                    rt::new_at(tmp_keys.add(i), *p_keys.add(i));
                    *(tmp_children as *mut *mut KnaMap_TreeNodeBase<*mut ValueNode, *mut ValueNode>).add(i) =
                        *(&raw mut (*parent).children as *mut *mut KnaMap_TreeNodeBase<*mut ValueNode, *mut ValueNode>)
                            .add(i);
                }
                *(tmp_children as *mut *mut KnaMap_TreeNodeBase<*mut ValueNode, *mut ValueNode>).add(idx) =
                    *(&raw mut (*parent).children as *mut *mut KnaMap_TreeNodeBase<*mut ValueNode, *mut ValueNode>)
                        .add(idx);
                rt::new_at(tmp_keys.add(idx), up_key);
                *(tmp_children as *mut *mut KnaMap_TreeNodeBase<*mut ValueNode, *mut ValueNode>)
                    .add(idx.wrapping_add(1)) = up_child;
                for i in idx..8 {
                    rt::new_at(tmp_keys.add(i.wrapping_add(1)), *p_keys.add(i));
                    *(tmp_children as *mut *mut KnaMap_TreeNodeBase<*mut ValueNode, *mut ValueNode>)
                        .add(i.wrapping_add(2)) = *(&raw mut (*parent).children
                        as *mut *mut KnaMap_TreeNodeBase<*mut ValueNode, *mut ValueNode>)
                        .add(i.wrapping_add(1));
                }
                (*parent).base.num_keys = kMinKeys as u16;
                for i in 0..kMinKeys {
                    Self::SetKey(parent, i, *tmp_keys.add(i));
                    *(&raw mut (*parent).children as *mut *mut KnaMap_TreeNodeBase<*mut ValueNode, *mut ValueNode>)
                        .add(i) =
                        *(tmp_children as *mut *mut KnaMap_TreeNodeBase<*mut ValueNode, *mut ValueNode>).add(i);
                }
                (*parent).children[4] = (*tmp_children)[4];
                let right_internal = Self::AllocInternal(this);
                (*right_internal).base.num_keys = kMinKeys as u16;
                for i in 0..kMinKeys {
                    Self::SetKey(right_internal, i, *tmp_keys.add((kMinKeys + 1).wrapping_add(i)));
                    *(&raw mut (*right_internal).children
                        as *mut *mut KnaMap_TreeNodeBase<*mut ValueNode, *mut ValueNode>)
                        .add(i) = *(tmp_children as *mut *mut KnaMap_TreeNodeBase<*mut ValueNode, *mut ValueNode>)
                        .add((kMinKeys + 1).wrapping_add(i));
                }
                (*right_internal).children[4] = (*tmp_children)[9];
                up_key = *tmp_keys.add(kMinKeys);
                up_child = right_internal as *mut KnaMap_TreeNodeBase<*mut ValueNode, *mut ValueNode>;
            }
            d = d.wrapping_sub(1);
        }
        let _cmp = CmpLTImpl_usize_usize(depth.wrapping_add(1), kMaxDepth);
        rt::check!(_cmp, V8_Fatal, c"depth + 1 < kMaxDepth");
        let new_root = Self::AllocInternal(this);
        (*new_root).base.num_keys = 1;
        Self::SetKey(new_root, 0, up_key);
        (*new_root).children[0] = (*this).root_;
        (*new_root).children[1] = up_child;
        (*this).root_ = new_root as *mut KnaMap_TreeNodeBase<*mut ValueNode, *mut ValueNode>;
        __Cr_pair_e707_ce707::__Cr_new_T_T_155_a811d(inserted_ptr, true)
    }

    #[inline]
    pub unsafe fn InsertImpl_ValueNode_ptr_ref(
        this: *mut Self,
        k: *const *mut ValueNode,
        args: *mut *mut ValueNode,
    ) -> __Cr_pair_e707_ce707 {
        if (*this).root_.is_null() {
            let mut leaf = Self::AllocLeaf(this);
            let res = Self::InsertIntoNonFullLeaf_ValueNode_ptr_ref(leaf, 0, k, args);
            (*this).root_ = leaf as *mut KnaMap_TreeNodeBase<*mut ValueNode, *mut ValueNode>;
            (*this).size_ = 1;
            return __Cr_pair_e707_ce707::__Cr_new_T_T_155_a811d(res, true);
        }
        rt::local!(path, [KnaMap_ValueNode_ptr_ValueNode_ptr_PathEntry; kMaxDepth]);
        let mut depth: usize = 0;
        let mut curr = (*this).root_;
        while !(*curr).is_leaf {
            let internal = curr as *mut maglev_KnaMap_InternalNode_12389<*mut ValueNode, *mut ValueNode>;
            let idx = Self::FindChildIndex_ValueNode_ptr_ref(internal, k);
            *(path as *mut KnaMap_ValueNode_ptr_ValueNode_ptr_PathEntry).add(depth) =
                KnaMap_ValueNode_ptr_ValueNode_ptr_PathEntry {
                    parent: internal,
                    child_idx: idx as u16,
                    _of: std::marker::PhantomData,
                };
            depth = depth.wrapping_add(1);
            curr = *(&raw mut (*internal).children as *mut *mut KnaMap_TreeNodeBase<*mut ValueNode, *mut ValueNode>)
                .add(idx);
        }
        let mut leaf = curr as *mut KnaMap_ValueNode_ptr_ValueNode_ptr_LeafNode;
        let pos = Self::LowerBound_ValueNode_ptr_ref(leaf, k);
        leaf = Self::maglev_UnsharePathToLeaf_PathEntry_ptr_usize_LeafNode_ptr_d71c1(
            this,
            path as *mut KnaMap_ValueNode_ptr_ValueNode_ptr_PathEntry,
            depth,
            leaf,
        );
        if pos < (*leaf).base.num_keys as usize && *KnaMap_ValueNode_ptr_ValueNode_ptr_LeafNode::key(leaf, pos) == *k {
            return __Cr_pair_e707_ce707::__Cr_new_T_T_155_a811d(
                KnaMap_ValueNode_ptr_ValueNode_ptr_LeafNode::entries(leaf).add(pos),
                false,
            );
        }
        (*this).size_ = (*this).size_.wrapping_add(1);
        if (*leaf).base.num_keys < 8 {
            return __Cr_pair_e707_ce707::__Cr_new_T_T_155_a811d(
                Self::InsertIntoNonFullLeaf_ValueNode_ptr_ref(leaf, pos, k, args),
                true,
            );
        }
        // Split full leaf into `leaf` (left) and `right`.
        let right = Self::AllocLeaf(this);
        let left_entries = KnaMap_ValueNode_ptr_ValueNode_ptr_LeafNode::entries(leaf);
        let right_entries = KnaMap_ValueNode_ptr_ValueNode_ptr_LeafNode::entries(right);
        let inserted_ptr: *mut pair<*mut ValueNode, *mut ValueNode> = if pos <= kMinKeys {
            for i in 0..kMinKeys {
                rt::new_at(right_entries.add(i), *left_entries.add(kMinKeys.wrapping_add(i)));
            }
            (*right).base.num_keys = kMinKeys as u16;
            (*leaf).base.num_keys = kMinKeys as u16;
            Self::InsertIntoNonFullLeaf_ValueNode_ptr_ref(leaf, pos, k, args)
        } else {
            let kSplit = kMinKeys + 1;
            let kRightInitial: usize = 8 - (kMinKeys + 1);
            for i in 0..kRightInitial {
                rt::new_at(right_entries.add(i), *left_entries.add(kSplit.wrapping_add(i)));
            }
            (*leaf).base.num_keys = kSplit as u16;
            (*right).base.num_keys = kRightInitial as u16;
            Self::InsertIntoNonFullLeaf_ValueNode_ptr_ref(right, pos.wrapping_sub(kSplit), k, args)
        };
        let mut up_key = *KnaMap_ValueNode_ptr_ValueNode_ptr_LeafNode::key(right, 0);
        let mut up_child = right as *mut KnaMap_TreeNodeBase<*mut ValueNode, *mut ValueNode>;
        let mut d = (depth as i32).wrapping_sub(1);
        while d >= 0 {
            {
                let parent = (*(path as *mut KnaMap_ValueNode_ptr_ValueNode_ptr_PathEntry).offset(d as isize)).parent;
                let idx = (*(path as *mut KnaMap_ValueNode_ptr_ValueNode_ptr_PathEntry).offset(d as isize)).child_idx
                    as usize;
                let p_count = (*parent).base.num_keys as usize;
                if p_count < 8 {
                    let p_keys = maglev_KnaMap_InternalNode_12389::<*mut ValueNode, *mut ValueNode>::keys(parent);
                    let mut i = p_count;
                    while i > idx {
                        Self::SetKey(parent, i, *p_keys.add(i.wrapping_sub(1)));
                        *(&raw mut (*parent).children
                            as *mut *mut KnaMap_TreeNodeBase<*mut ValueNode, *mut ValueNode>)
                            .add(i.wrapping_add(1)) = *(&raw mut (*parent).children
                            as *mut *mut KnaMap_TreeNodeBase<*mut ValueNode, *mut ValueNode>)
                            .add(i);
                        i = i.wrapping_sub(1);
                    }
                    Self::SetKey(parent, idx, up_key);
                    *(&raw mut (*parent).children as *mut *mut KnaMap_TreeNodeBase<*mut ValueNode, *mut ValueNode>)
                        .add(idx.wrapping_add(1)) = up_child;
                    (*parent).base.num_keys = p_count.wrapping_add(1) as u16;
                    return __Cr_pair_e707_ce707::__Cr_new_T_T_155_a811d(inserted_ptr, true);
                }
                // Split full InternalNode `parent`.
                rt::local!(tmp_keys_buf, rt::Align8<[i8; 72]>);
                let tmp_keys = launder::<*mut *mut ValueNode>(&raw mut (*tmp_keys_buf).0 as *mut *mut ValueNode);
                rt::local!(tmp_children, [*mut KnaMap_TreeNodeBase<*mut ValueNode, *mut ValueNode>; 10]);
                let p_keys = maglev_KnaMap_InternalNode_12389::<*mut ValueNode, *mut ValueNode>::keys(parent)
                    as *const *mut ValueNode;
                for i in 0..idx {
                    rt::new_at(tmp_keys.add(i), *p_keys.add(i));
                    *(tmp_children as *mut *mut KnaMap_TreeNodeBase<*mut ValueNode, *mut ValueNode>).add(i) =
                        *(&raw mut (*parent).children as *mut *mut KnaMap_TreeNodeBase<*mut ValueNode, *mut ValueNode>)
                            .add(i);
                }
                *(tmp_children as *mut *mut KnaMap_TreeNodeBase<*mut ValueNode, *mut ValueNode>).add(idx) =
                    *(&raw mut (*parent).children as *mut *mut KnaMap_TreeNodeBase<*mut ValueNode, *mut ValueNode>)
                        .add(idx);
                rt::new_at(tmp_keys.add(idx), up_key);
                *(tmp_children as *mut *mut KnaMap_TreeNodeBase<*mut ValueNode, *mut ValueNode>)
                    .add(idx.wrapping_add(1)) = up_child;
                for i in idx..8 {
                    rt::new_at(tmp_keys.add(i.wrapping_add(1)), *p_keys.add(i));
                    *(tmp_children as *mut *mut KnaMap_TreeNodeBase<*mut ValueNode, *mut ValueNode>)
                        .add(i.wrapping_add(2)) = *(&raw mut (*parent).children
                        as *mut *mut KnaMap_TreeNodeBase<*mut ValueNode, *mut ValueNode>)
                        .add(i.wrapping_add(1));
                }
                (*parent).base.num_keys = kMinKeys as u16;
                for i in 0..kMinKeys {
                    Self::SetKey(parent, i, *tmp_keys.add(i));
                    *(&raw mut (*parent).children as *mut *mut KnaMap_TreeNodeBase<*mut ValueNode, *mut ValueNode>)
                        .add(i) =
                        *(tmp_children as *mut *mut KnaMap_TreeNodeBase<*mut ValueNode, *mut ValueNode>).add(i);
                }
                (*parent).children[4] = (*tmp_children)[4];
                let right_internal = Self::AllocInternal(this);
                (*right_internal).base.num_keys = kMinKeys as u16;
                for i in 0..kMinKeys {
                    Self::SetKey(right_internal, i, *tmp_keys.add((kMinKeys + 1).wrapping_add(i)));
                    *(&raw mut (*right_internal).children
                        as *mut *mut KnaMap_TreeNodeBase<*mut ValueNode, *mut ValueNode>)
                        .add(i) = *(tmp_children as *mut *mut KnaMap_TreeNodeBase<*mut ValueNode, *mut ValueNode>)
                        .add((kMinKeys + 1).wrapping_add(i));
                }
                (*right_internal).children[4] = (*tmp_children)[9];
                up_key = *tmp_keys.add(kMinKeys);
                up_child = right_internal as *mut KnaMap_TreeNodeBase<*mut ValueNode, *mut ValueNode>;
            }
            d = d.wrapping_sub(1);
        }
        let _cmp = CmpLTImpl_usize_usize(depth.wrapping_add(1), kMaxDepth);
        rt::check!(_cmp, V8_Fatal, c"depth + 1 < kMaxDepth");
        let new_root = Self::AllocInternal(this);
        (*new_root).base.num_keys = 1;
        Self::SetKey(new_root, 0, up_key);
        (*new_root).children[0] = (*this).root_;
        (*new_root).children[1] = up_child;
        (*this).root_ = new_root as *mut KnaMap_TreeNodeBase<*mut ValueNode, *mut ValueNode>;
        __Cr_pair_e707_ce707::__Cr_new_T_T_155_a811d(inserted_ptr, true)
    }

    #[inline]
    pub unsafe fn maglev_MutateValuesRec_Lambda_TreeNodeBase_ptr_PathEntry_ptr_usize_bool_Lambd_af386(
        this: *mut Self,
        curr: *mut KnaMap_TreeNodeBase<*mut ValueNode, *mut ValueNode>,
        path: *mut KnaMap_ValueNode_ptr_ValueNode_ptr_PathEntry,
        depth: usize,
        mut path_unshared: bool,
        fn_: *mut KnownNodeAspects_RemapPropertyAndContextNodes_1_Lambda_ref_Lambda_438,
    ) {
        if (*curr).is_leaf {
            let mut leaf = curr as *mut KnaMap_ValueNode_ptr_ValueNode_ptr_LeafNode;
            let mut unshared = path_unshared && (*leaf).base.ref_count == 1;
            let mut i: usize = 0;
            let n = (*leaf).base.num_keys as usize;
            while i < n {
                'next: {
                    if !unshared {
                        let mut temp_val = *KnaMap_ValueNode_ptr_ValueNode_ptr_LeafNode::value(leaf, i);
                        KnownNodeAspects_RemapPropertyAndContextNodes_1_Lambda_ref_Lambda_438::call::<*mut ValueNode>(
                            fn_,
                            KnaMap_ValueNode_ptr_ValueNode_ptr_LeafNode::key(leaf, i),
                            &raw mut temp_val,
                        );
                        if Self::ValueEquals_ValueNode_ptr_ref(
                            temp_val,
                            *KnaMap_ValueNode_ptr_ValueNode_ptr_LeafNode::value(leaf, i),
                        ) {
                            break 'next;
                        }
                        leaf = Self::maglev_UnsharePathToLeaf_PathEntry_ptr_usize_LeafNode_ptr_d71c1(
                            this, path, depth, leaf,
                        );
                        unshared = true;
                        *KnaMap_ValueNode_ptr_ValueNode_ptr_LeafNode::value(leaf, i) = temp_val;
                        break 'next;
                    }
                    KnownNodeAspects_RemapPropertyAndContextNodes_1_Lambda_ref_Lambda_438::call::<*mut ValueNode>(
                        fn_,
                        KnaMap_ValueNode_ptr_ValueNode_ptr_LeafNode::key(leaf, i),
                        KnaMap_ValueNode_ptr_ValueNode_ptr_LeafNode::value(leaf, i),
                    );
                }
                i = i.wrapping_add(1);
            }
            return;
        }
        let mut internal = curr as *mut maglev_KnaMap_InternalNode_12389<*mut ValueNode, *mut ValueNode>;
        let count = (*internal).base.num_keys as usize;
        let mut i: usize = 0;
        while i <= count {
            *path.add(depth) = KnaMap_ValueNode_ptr_ValueNode_ptr_PathEntry {
                parent: internal,
                child_idx: i as u16,
                _of: std::marker::PhantomData,
            };
            Self::maglev_MutateValuesRec_Lambda_TreeNodeBase_ptr_PathEntry_ptr_usize_bool_Lambd_af386(
                this,
                *(&raw mut (*internal).children as *mut *mut KnaMap_TreeNodeBase<*mut ValueNode, *mut ValueNode>)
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
            i = i.wrapping_add(1);
        }
    }
}

impl KnaMap_PropertyKey_959f {
    #[inline]
    pub unsafe fn maglev_dtor_b0c79(this: *mut Self) {
        Self::maglev_Release_TreeNodeBase_ptr_bbae1(this, (*this).root_);
    }

    #[inline]
    pub unsafe fn op_assign_KnaMap_PropertyKey_959f_ref(this: *mut Self, other: *const Self) -> *mut Self {
        if this as *const Self != other {
            Self::AddRef((*other).root_);
            Self::maglev_Release_TreeNodeBase_ptr_bbae1(this, (*this).root_);
            (*this).root_ = (*other).root_;
            (*this).pool_ = (*other).pool_;
            (*this).size_ = (*other).size_;
        }
        this
    }

    #[inline]
    pub unsafe fn maglev_clear_2ddf5(this: *mut Self) {
        Self::maglev_Release_TreeNodeBase_ptr_bbae1(this, (*this).root_);
        (*this).root_ = std::ptr::null_mut::<KnaMap_PropertyKey_959f_TreeNodeBase>();
        (*this).size_ = 0;
    }

    #[inline]
    pub unsafe fn find_const(this: *const Self, k: *const PropertyKey) -> KnaMap_PropertyKey_959f_const_iterator {
        Self::FindConstIterator(this, k)
    }

    #[inline]
    pub unsafe fn find(this: *mut Self, k: *const PropertyKey) -> KnaMap_PropertyKey_959f_iterator {
        KnaMap_PropertyKey_959f_iterator::new(Self::FindMutableEntry(this, k))
    }

    #[inline]
    pub unsafe fn try_emplace_Pool_ptr(
        this: *mut Self,
        k: *const PropertyKey,
        args: *mut *mut KnaMap_ValueNode_ptr_ValueNode_ptr_Pool,
    ) -> pair<KnaMap_PropertyKey_959f_iterator, bool> {
        let mut parts = Self::InsertImpl_Pool_ptr(this, k, args);
        let ptr = __Cr_get_T_610_8d36b::<*mut pair_PropertyKey_809d, bool>(&raw mut parts);
        let inserted = __Cr_get_T_610_04e97::<*mut pair_PropertyKey_809d, bool>(&raw mut parts);
        pair::<KnaMap_PropertyKey_959f_iterator, bool>::__Cr_new_T_T_155_a811d(
            KnaMap_PropertyKey_959f_iterator::new(*ptr),
            *inserted,
        )
    }

    #[inline]
    pub unsafe fn maglev_MutateValues_Lambda_Lambda_ref_340_16bf1(
        this: *mut Self,
        fn_: *mut KnownNodeAspects_RemapPropertyAndContextNodes_1_Lambda_ref_Lambda_call_Lambda,
    ) {
        if (*this).root_.is_null() {
            return;
        }
        rt::local!(path, [KnaMap_PropertyKey_959f_PathEntry; kMaxDepth]);
        Self::maglev_MutateValuesRec_Lambda_TreeNodeBase_ptr_PathEntry_ptr_usize_bool_Lambd_e0612(
            this,
            (*this).root_,
            path as *mut KnaMap_PropertyKey_959f_PathEntry,
            0,
            /* path_unshared= */ true,
            fn_,
        );
    }

    #[inline]
    pub unsafe fn maglev_MutateValues_Lambda_Lambda_ref_340_23dc9(
        this: *mut Self,
        fn_: *mut KnownNodeAspects_RemapPropertyAndContextNodes_0_Lambda_ref_Lambda_call_Lambda,
    ) {
        if (*this).root_.is_null() {
            return;
        }
        rt::local!(path, [KnaMap_PropertyKey_959f_PathEntry; kMaxDepth]);
        Self::maglev_MutateValuesRec_Lambda_TreeNodeBase_ptr_PathEntry_ptr_usize_bool_Lambd_e5073(
            this,
            (*this).root_,
            path as *mut KnaMap_PropertyKey_959f_PathEntry,
            0,
            /* path_unshared= */ true,
            fn_,
        );
    }

    #[inline]
    pub unsafe fn maglev_EraseIf_Lambda_Lambda_ref_382_ad3cf(
        this: *mut Self,
        pred: *mut KnaMap_PropertyKey_959f_DestructivelyMergeWith_Lambda_ref_Lambda_ref_Lambda_537,
    ) -> usize {
        if (*this).root_.is_null() {
            return 0;
        }
        let process_leaf =
            maglev_KnaMap_PropertyKey_959f_EraseIf_Lambda_Lambda_385_749e7 { pred, _of: std::marker::PhantomData };
        if (*(*this).root_).is_leaf {
            let mut leaf = (*this).root_ as *mut KnaMap_PropertyKey_959f_LeafNode;
            let old_count = (*leaf).base.num_keys as usize;
            let write_idx = maglev_KnaMap_PropertyKey_959f_EraseIf_Lambda_Lambda_385_749e7::maglev_call_Lambda_LeafNode_ptr_ref_bool_Lambda_ref_const_385_c2e22(&raw const process_leaf, &raw mut leaf, (*leaf).base.ref_count == 1, &mut maglev_KnaMap_PropertyKey_959f_EraseIf_Lambda_Lambda_438_924e4 { this_: this, _of: std::marker::PhantomData });
            let erased = old_count.wrapping_sub(write_idx);
            if erased == 0 {
                return 0;
            }
            if write_idx == 0 {
                Self::maglev_Release_TreeNodeBase_ptr_bbae1(this, (*this).root_);
                (*this).root_ = std::ptr::null_mut::<KnaMap_PropertyKey_959f_TreeNodeBase>();
                (*this).size_ = 0;
                return erased;
            }
            for i in write_idx..old_count {
                pair_PropertyKey_809d::__Cr_dtor_4d451(KnaMap_PropertyKey_959f_LeafNode::entries(leaf).add(i));
            }
            (*leaf).base.num_keys = write_idx as u16;
            (*this).size_ = (*this).size_.wrapping_sub(erased as u32);
            return erased;
        }
        rt::local!(old_leaves, base_SmallVector_LeafNode_ptr_64_7b5b8);
        base_SmallVector_LeafNode_ptr_64_7b5b8::ctor::<{ base_kInlineSize_092cb }>(old_leaves);
        let _old_leaves = rt::guard(old_leaves);
        Self::CollectLeaves((*this).root_, old_leaves);
        rt::local!(out_leaves, base_SmallVector_LeafNode_ptr_64_7b5b8);
        base_SmallVector_LeafNode_ptr_64_7b5b8::ctor::<{ base_kInlineSize_092cb }>(out_leaves);
        let _out_leaves = rt::guard(out_leaves);
        let mut tree_detached = false;
        let mut leaf_idx: usize = 0;
        // Transfers ownership of all leaves from the internal tree to `old_leaves`
        // on the first mutation/erasure: increments each leaf's ref_count before
        // releasing `root_` (which drops the internal nodes' references), so leaves
        // exclusively owned by `*this` end up with `ref_count == 1`.
        let mut ensure_detached = maglev_KnaMap_PropertyKey_959f_EraseIf_Lambda_Lambda_467_38ced {
            tree_detached: &raw mut tree_detached,
            old_leaves,
            this_: this,
            out_leaves,
            leaf_idx: &raw mut leaf_idx,
            _of: std::marker::PhantomData,
        };
        let old_total_size = (*this).size_ as usize;
        let mut new_total_size: usize = 0;
        while leaf_idx < base_SmallVector_LeafNode_ptr_64_7b5b8::size(old_leaves) {
            'next: {
                let mut leaf = *base_SmallVector_LeafNode_ptr_64_7b5b8::op_index(old_leaves, leaf_idx);
                let old_count = (*leaf).base.num_keys as usize;
                let write_idx = maglev_KnaMap_PropertyKey_959f_EraseIf_Lambda_Lambda_385_749e7::maglev_call_Lambda_LeafNode_ptr_ref_bool_Lambda_ref_const_385_bdf65(&raw const process_leaf, &raw mut leaf, tree_detached && (*leaf).base.ref_count == 1, &mut maglev_KnaMap_PropertyKey_959f_EraseIf_Lambda_Lambda_485_d3242 { ensure_detached: &raw mut ensure_detached, this_: this, _of: std::marker::PhantomData });
                if write_idx == 0 {
                    maglev_KnaMap_PropertyKey_959f_EraseIf_Lambda_Lambda_467_38ced::maglev_call_const_00f3f(
                        &raw const ensure_detached,
                    );
                    Self::maglev_Release_TreeNodeBase_ptr_bbae1(
                        this,
                        leaf as *mut KnaMap_PropertyKey_959f_TreeNodeBase,
                    );
                    break 'next;
                }
                if write_idx < old_count {
                    for i in write_idx..old_count {
                        pair_PropertyKey_809d::__Cr_dtor_4d451(KnaMap_PropertyKey_959f_LeafNode::entries(leaf).add(i));
                    }
                    (*leaf).base.num_keys = write_idx as u16;
                }
                new_total_size = new_total_size.wrapping_add(write_idx);
                if tree_detached {
                    Self::maglev_AppendOrCoalesceLeaf_SmallVector_LeafNode_ptr_64_ref_LeafNode_ptr_7f53c(
                        this, out_leaves, leaf,
                    );
                }
            }
            leaf_idx = leaf_idx.wrapping_add(1);
        }
        if !tree_detached {
            return 0;
        }
        Self::BuildTreeFromLeaves(this, out_leaves, new_total_size);
        old_total_size.wrapping_sub(new_total_size)
    }

    #[inline]
    pub unsafe fn maglev_EraseIf_Lambda_Lambda_ref_382_f02d9(
        this: *mut Self,
        pred: *mut KnownNodeAspects_RemoveBackedgeNodesIf_Lambda_call_Lambda_541,
    ) -> usize {
        if (*this).root_.is_null() {
            return 0;
        }
        let process_leaf =
            maglev_KnaMap_PropertyKey_959f_EraseIf_Lambda_Lambda_385_6a253 { pred, _of: std::marker::PhantomData };
        if (*(*this).root_).is_leaf {
            let mut leaf = (*this).root_ as *mut KnaMap_PropertyKey_959f_LeafNode;
            let old_count = (*leaf).base.num_keys as usize;
            let write_idx = maglev_KnaMap_PropertyKey_959f_EraseIf_Lambda_Lambda_385_6a253::maglev_call_Lambda_LeafNode_ptr_ref_bool_Lambda_ref_const_385_97e3a(&raw const process_leaf, &raw mut leaf, (*leaf).base.ref_count == 1, &mut maglev_KnaMap_PropertyKey_959f_EraseIf_Lambda_Lambda_438_e5035 { this_: this, _of: std::marker::PhantomData });
            let erased = old_count.wrapping_sub(write_idx);
            if erased == 0 {
                return 0;
            }
            if write_idx == 0 {
                Self::maglev_Release_TreeNodeBase_ptr_bbae1(this, (*this).root_);
                (*this).root_ = std::ptr::null_mut::<KnaMap_PropertyKey_959f_TreeNodeBase>();
                (*this).size_ = 0;
                return erased;
            }
            for i in write_idx..old_count {
                pair_PropertyKey_809d::__Cr_dtor_4d451(KnaMap_PropertyKey_959f_LeafNode::entries(leaf).add(i));
            }
            (*leaf).base.num_keys = write_idx as u16;
            (*this).size_ = (*this).size_.wrapping_sub(erased as u32);
            return erased;
        }
        rt::local!(old_leaves, base_SmallVector_LeafNode_ptr_64_7b5b8);
        base_SmallVector_LeafNode_ptr_64_7b5b8::ctor::<{ base_kInlineSize_092cb }>(old_leaves);
        let _old_leaves = rt::guard(old_leaves);
        Self::CollectLeaves((*this).root_, old_leaves);
        rt::local!(out_leaves, base_SmallVector_LeafNode_ptr_64_7b5b8);
        base_SmallVector_LeafNode_ptr_64_7b5b8::ctor::<{ base_kInlineSize_092cb }>(out_leaves);
        let _out_leaves = rt::guard(out_leaves);
        let mut tree_detached = false;
        let mut leaf_idx: usize = 0;
        // Transfers ownership of all leaves from the internal tree to `old_leaves`
        // on the first mutation/erasure: increments each leaf's ref_count before
        // releasing `root_` (which drops the internal nodes' references), so leaves
        // exclusively owned by `*this` end up with `ref_count == 1`.
        let mut ensure_detached = maglev_KnaMap_PropertyKey_959f_EraseIf_Lambda_Lambda_467_aa27a {
            tree_detached: &raw mut tree_detached,
            old_leaves,
            this_: this,
            out_leaves,
            leaf_idx: &raw mut leaf_idx,
            _of: std::marker::PhantomData,
        };
        let old_total_size = (*this).size_ as usize;
        let mut new_total_size: usize = 0;
        while leaf_idx < base_SmallVector_LeafNode_ptr_64_7b5b8::size(old_leaves) {
            'next: {
                let mut leaf = *base_SmallVector_LeafNode_ptr_64_7b5b8::op_index(old_leaves, leaf_idx);
                let old_count = (*leaf).base.num_keys as usize;
                let write_idx = maglev_KnaMap_PropertyKey_959f_EraseIf_Lambda_Lambda_385_6a253::maglev_call_Lambda_LeafNode_ptr_ref_bool_Lambda_ref_const_385_e68fc(&raw const process_leaf, &raw mut leaf, tree_detached && (*leaf).base.ref_count == 1, &mut maglev_KnaMap_PropertyKey_959f_EraseIf_Lambda_Lambda_485_cf381 { ensure_detached: &raw mut ensure_detached, this_: this, _of: std::marker::PhantomData });
                if write_idx == 0 {
                    maglev_KnaMap_PropertyKey_959f_EraseIf_Lambda_Lambda_467_aa27a::maglev_call_const_00f3f(
                        &raw const ensure_detached,
                    );
                    Self::maglev_Release_TreeNodeBase_ptr_bbae1(
                        this,
                        leaf as *mut KnaMap_PropertyKey_959f_TreeNodeBase,
                    );
                    break 'next;
                }
                if write_idx < old_count {
                    for i in write_idx..old_count {
                        pair_PropertyKey_809d::__Cr_dtor_4d451(KnaMap_PropertyKey_959f_LeafNode::entries(leaf).add(i));
                    }
                    (*leaf).base.num_keys = write_idx as u16;
                }
                new_total_size = new_total_size.wrapping_add(write_idx);
                if tree_detached {
                    Self::maglev_AppendOrCoalesceLeaf_SmallVector_LeafNode_ptr_64_ref_LeafNode_ptr_7f53c(
                        this, out_leaves, leaf,
                    );
                }
            }
            leaf_idx = leaf_idx.wrapping_add(1);
        }
        if !tree_detached {
            return 0;
        }
        Self::BuildTreeFromLeaves(this, out_leaves, new_total_size);
        old_total_size.wrapping_sub(new_total_size)
    }

    #[inline]
    pub unsafe fn maglev_EraseIf_Lambda_Lambda_ref_382_e3643(
        this: *mut Self,
        pred: *mut KnownNodeAspects_ctor_Lambda_790,
    ) -> usize {
        if (*this).root_.is_null() {
            return 0;
        }
        let process_leaf =
            maglev_KnaMap_PropertyKey_959f_EraseIf_Lambda_Lambda_385_5231f { pred, _of: std::marker::PhantomData };
        if (*(*this).root_).is_leaf {
            let mut leaf = (*this).root_ as *mut KnaMap_PropertyKey_959f_LeafNode;
            let old_count = (*leaf).base.num_keys as usize;
            let write_idx = maglev_KnaMap_PropertyKey_959f_EraseIf_Lambda_Lambda_385_5231f::maglev_call_Lambda_LeafNode_ptr_ref_bool_Lambda_ref_const_385_92e6c(&raw const process_leaf, &raw mut leaf, (*leaf).base.ref_count == 1, &mut maglev_KnaMap_PropertyKey_959f_EraseIf_Lambda_Lambda_438_feb2d { this_: this, _of: std::marker::PhantomData });
            let erased = old_count.wrapping_sub(write_idx);
            if erased == 0 {
                return 0;
            }
            if write_idx == 0 {
                Self::maglev_Release_TreeNodeBase_ptr_bbae1(this, (*this).root_);
                (*this).root_ = std::ptr::null_mut::<KnaMap_PropertyKey_959f_TreeNodeBase>();
                (*this).size_ = 0;
                return erased;
            }
            for i in write_idx..old_count {
                pair_PropertyKey_809d::__Cr_dtor_4d451(KnaMap_PropertyKey_959f_LeafNode::entries(leaf).add(i));
            }
            (*leaf).base.num_keys = write_idx as u16;
            (*this).size_ = (*this).size_.wrapping_sub(erased as u32);
            return erased;
        }
        rt::local!(old_leaves, base_SmallVector_LeafNode_ptr_64_7b5b8);
        base_SmallVector_LeafNode_ptr_64_7b5b8::ctor::<{ base_kInlineSize_092cb }>(old_leaves);
        let _old_leaves = rt::guard(old_leaves);
        Self::CollectLeaves((*this).root_, old_leaves);
        rt::local!(out_leaves, base_SmallVector_LeafNode_ptr_64_7b5b8);
        base_SmallVector_LeafNode_ptr_64_7b5b8::ctor::<{ base_kInlineSize_092cb }>(out_leaves);
        let _out_leaves = rt::guard(out_leaves);
        let mut tree_detached = false;
        let mut leaf_idx: usize = 0;
        // Transfers ownership of all leaves from the internal tree to `old_leaves`
        // on the first mutation/erasure: increments each leaf's ref_count before
        // releasing `root_` (which drops the internal nodes' references), so leaves
        // exclusively owned by `*this` end up with `ref_count == 1`.
        let mut ensure_detached = maglev_KnaMap_PropertyKey_959f_EraseIf_Lambda_Lambda_467_579f9 {
            tree_detached: &raw mut tree_detached,
            old_leaves,
            this_: this,
            out_leaves,
            leaf_idx: &raw mut leaf_idx,
            _of: std::marker::PhantomData,
        };
        let old_total_size = (*this).size_ as usize;
        let mut new_total_size: usize = 0;
        while leaf_idx < base_SmallVector_LeafNode_ptr_64_7b5b8::size(old_leaves) {
            'next: {
                let mut leaf = *base_SmallVector_LeafNode_ptr_64_7b5b8::op_index(old_leaves, leaf_idx);
                let old_count = (*leaf).base.num_keys as usize;
                let write_idx = maglev_KnaMap_PropertyKey_959f_EraseIf_Lambda_Lambda_385_5231f::maglev_call_Lambda_LeafNode_ptr_ref_bool_Lambda_ref_const_385_1e72c(&raw const process_leaf, &raw mut leaf, tree_detached && (*leaf).base.ref_count == 1, &mut maglev_KnaMap_PropertyKey_959f_EraseIf_Lambda_Lambda_485_a811d { ensure_detached: &raw mut ensure_detached, this_: this, _of: std::marker::PhantomData });
                if write_idx == 0 {
                    maglev_KnaMap_PropertyKey_959f_EraseIf_Lambda_Lambda_467_579f9::maglev_call_const_00f3f(
                        &raw const ensure_detached,
                    );
                    Self::maglev_Release_TreeNodeBase_ptr_bbae1(
                        this,
                        leaf as *mut KnaMap_PropertyKey_959f_TreeNodeBase,
                    );
                    break 'next;
                }
                if write_idx < old_count {
                    for i in write_idx..old_count {
                        pair_PropertyKey_809d::__Cr_dtor_4d451(KnaMap_PropertyKey_959f_LeafNode::entries(leaf).add(i));
                    }
                    (*leaf).base.num_keys = write_idx as u16;
                }
                new_total_size = new_total_size.wrapping_add(write_idx);
                if tree_detached {
                    Self::maglev_AppendOrCoalesceLeaf_SmallVector_LeafNode_ptr_64_ref_LeafNode_ptr_7f53c(
                        this, out_leaves, leaf,
                    );
                }
            }
            leaf_idx = leaf_idx.wrapping_add(1);
        }
        if !tree_detached {
            return 0;
        }
        Self::BuildTreeFromLeaves(this, out_leaves, new_total_size);
        old_total_size.wrapping_sub(new_total_size)
    }

    #[inline]
    pub unsafe fn maglev_DestructivelyMergeWith_Lambda_ref_NeverKeepLhsOnly_KnaMap_PropertyKey_959f_ref_Lambda_ref_NeverKee_5653c(
        this: *mut Self,
        rhs: *const Self,
        merge: *mut KnownNodeAspects_Merge_Lambda_289,
        keep_lhs_only: *mut NeverKeepLhsOnly,
    ) {
        if (*this).root_.is_null() {
            return;
        }
        if (*rhs).root_.is_null() {
            Self::maglev_clear_2ddf5(this);
            return;
        }
        if Self::IsSharedWith(this, rhs)
            && Self::CanSkipSharedRange_const_iterator::<KnownNodeAspects_Merge_Lambda_289>(
                Self::begin(this),
                Self::end(this),
                merge,
            )
        {
            return;
        }
        let mut rhs_it = Self::begin(rhs);
        let mut rhs_end = Self::end(rhs);
        let mut eval_entry =
            maglev_KnaMap_PropertyKey_959f_DestructivelyMergeWith_Lambda_ref_NeverKeepLhsOnly_Lambda_551_9e007 {
                merge,
                _of: std::marker::PhantomData,
            };
        let process_leaf =
            maglev_KnaMap_PropertyKey_959f_DestructivelyMergeWith_Lambda_ref_NeverKeepLhsOnly_Lambda_567_e37d4 {
                rhs_it: &raw mut rhs_it,
                rhs_end: &raw mut rhs_end,
                eval_entry: &raw mut eval_entry,
                keep_lhs_only,
                _of: std::marker::PhantomData,
            };
        if (*(*this).root_).is_leaf {
            let mut leaf = (*this).root_ as *mut KnaMap_PropertyKey_959f_LeafNode;
            let old_count = (*leaf).base.num_keys as usize;
            let write_idx = maglev_KnaMap_PropertyKey_959f_DestructivelyMergeWith_Lambda_ref_NeverKeepLhsOnly_Lambda_567_e37d4::maglev_call_Lambda_LeafNode_ptr_ref_bool_Lambda_ref_const_567_ae455(&raw const process_leaf, &raw mut leaf, (*leaf).base.ref_count == 1, &mut maglev_KnaMap_PropertyKey_959f_DestructivelyMergeWith_Lambda_ref_NeverKeepLhsOnly_Lambda_638_ecaa4 { this_: this, _of: std::marker::PhantomData });
            if write_idx == old_count {
                return;
            }
            if write_idx == 0 {
                Self::maglev_Release_TreeNodeBase_ptr_bbae1(this, (*this).root_);
                (*this).root_ = std::ptr::null_mut::<KnaMap_PropertyKey_959f_TreeNodeBase>();
                (*this).size_ = 0;
                return;
            }
            for i in write_idx..old_count {
                pair_PropertyKey_809d::__Cr_dtor_4d451(KnaMap_PropertyKey_959f_LeafNode::entries(leaf).add(i));
            }
            (*leaf).base.num_keys = write_idx as u16;
            (*this).size_ = write_idx as u32;
            return;
        }
        rt::local!(old_leaves, base_SmallVector_LeafNode_ptr_64_7b5b8);
        base_SmallVector_LeafNode_ptr_64_7b5b8::ctor::<{ base_kInlineSize_092cb }>(old_leaves);
        let _old_leaves = rt::guard(old_leaves);
        Self::CollectLeaves((*this).root_, old_leaves);
        rt::local!(out_leaves, base_SmallVector_LeafNode_ptr_64_7b5b8);
        base_SmallVector_LeafNode_ptr_64_7b5b8::ctor::<{ base_kInlineSize_092cb }>(out_leaves);
        let _out_leaves = rt::guard(out_leaves);
        let mut tree_detached = false;
        let mut leaf_idx: usize = 0;
        let mut ensure_detached =
            maglev_KnaMap_PropertyKey_959f_DestructivelyMergeWith_Lambda_ref_NeverKeepLhsOnly_Lambda_662_e8162 {
                tree_detached: &raw mut tree_detached,
                old_leaves,
                this_: this,
                out_leaves,
                leaf_idx: &raw mut leaf_idx,
                _of: std::marker::PhantomData,
            };
        let mut new_total_size: usize = 0;
        while leaf_idx < base_SmallVector_LeafNode_ptr_64_7b5b8::size(old_leaves) {
            'next: {
                let mut leaf = *base_SmallVector_LeafNode_ptr_64_7b5b8::op_index(old_leaves, leaf_idx);
                let old_count = (*leaf).base.num_keys as usize;
                let first_k = KnaMap_PropertyKey_959f_LeafNode::key(leaf, 0);
                while KnaMap_PropertyKey_959f_const_iterator::op_ne(&raw const rhs_it, &raw const rhs_end)
                    && (*KnaMap_PropertyKey_959f_const_iterator::op_arrow(&raw const rhs_it)).first.op_lt(*first_k)
                {
                    KnaMap_PropertyKey_959f_const_iterator::maglev_op_inc_c8a69(&raw mut rhs_it);
                }
                if KnaMap_PropertyKey_959f_const_iterator::op_ne(&raw const rhs_it, &raw const rhs_end)
                    && KnaMap_PropertyKey_959f_const_iterator::CurrentLeaf(&raw const rhs_it)
                        == leaf as *const KnaMap_PropertyKey_959f_LeafNode
                    && Self::CanSkipSharedRange_pair_PropertyKey_809d_ptr::<KnownNodeAspects_Merge_Lambda_289>(
                        KnaMap_PropertyKey_959f_LeafNode::entries(leaf),
                        KnaMap_PropertyKey_959f_LeafNode::entries(leaf).add(old_count),
                        merge,
                    )
                {
                    KnaMap_PropertyKey_959f_const_iterator::maglev_SkipCurrentLeaf_5b805(&raw mut rhs_it);
                    new_total_size = new_total_size.wrapping_add(old_count);
                    if tree_detached {
                        Self::maglev_AppendOrCoalesceLeaf_SmallVector_LeafNode_ptr_64_ref_LeafNode_ptr_7f53c(
                            this, out_leaves, leaf,
                        );
                    }
                    break 'next;
                }
                let write_idx = maglev_KnaMap_PropertyKey_959f_DestructivelyMergeWith_Lambda_ref_NeverKeepLhsOnly_Lambda_567_e37d4::maglev_call_Lambda_LeafNode_ptr_ref_bool_Lambda_ref_const_567_8e5d3(&raw const process_leaf, &raw mut leaf, tree_detached && (*leaf).base.ref_count == 1, &mut maglev_KnaMap_PropertyKey_959f_DestructivelyMergeWith_Lambda_ref_NeverKeepLhsOnly_Lambda_694_0caf7 { ensure_detached: &raw mut ensure_detached, this_: this, _of: std::marker::PhantomData });
                if write_idx == 0 {
                    maglev_KnaMap_PropertyKey_959f_DestructivelyMergeWith_Lambda_ref_NeverKeepLhsOnly_Lambda_662_e8162::maglev_call_const_e6959(&raw const ensure_detached);
                    Self::maglev_Release_TreeNodeBase_ptr_bbae1(
                        this,
                        leaf as *mut KnaMap_PropertyKey_959f_TreeNodeBase,
                    );
                    break 'next;
                }
                if write_idx < old_count {
                    for i in write_idx..old_count {
                        pair_PropertyKey_809d::__Cr_dtor_4d451(KnaMap_PropertyKey_959f_LeafNode::entries(leaf).add(i));
                    }
                    (*leaf).base.num_keys = write_idx as u16;
                }
                new_total_size = new_total_size.wrapping_add(write_idx);
                if tree_detached {
                    Self::maglev_AppendOrCoalesceLeaf_SmallVector_LeafNode_ptr_64_ref_LeafNode_ptr_7f53c(
                        this, out_leaves, leaf,
                    );
                }
            }
            leaf_idx = leaf_idx.wrapping_add(1);
        }
        if !tree_detached {
            return;
        }
        Self::BuildTreeFromLeaves(this, out_leaves, new_total_size);
    }

    #[inline]
    pub unsafe fn maglev_DestructivelyMergeWith_Lambda_ref_NeverKeepLhsOnly_KnaMap_PropertyKey_959f_ref_Lambda_ref_NeverKee_30c0e(
        this: *mut Self,
        rhs: *const Self,
        merge: *mut KnownNodeAspects_MergeForLoop_Lambda_350,
        keep_lhs_only: *mut NeverKeepLhsOnly,
    ) {
        if (*this).root_.is_null() {
            return;
        }
        if (*rhs).root_.is_null() {
            Self::maglev_clear_2ddf5(this);
            return;
        }
        if Self::IsSharedWith(this, rhs)
            && Self::CanSkipSharedRange_const_iterator::<KnownNodeAspects_MergeForLoop_Lambda_350>(
                Self::begin(this),
                Self::end(this),
                merge,
            )
        {
            return;
        }
        let mut rhs_it = Self::begin(rhs);
        let mut rhs_end = Self::end(rhs);
        let mut eval_entry =
            maglev_KnaMap_PropertyKey_959f_DestructivelyMergeWith_Lambda_ref_NeverKeepLhsOnly_Lambda_551_2f6ed {
                merge,
                _of: std::marker::PhantomData,
            };
        let process_leaf =
            maglev_KnaMap_PropertyKey_959f_DestructivelyMergeWith_Lambda_ref_NeverKeepLhsOnly_Lambda_567_01b22 {
                rhs_it: &raw mut rhs_it,
                rhs_end: &raw mut rhs_end,
                eval_entry: &raw mut eval_entry,
                keep_lhs_only,
                _of: std::marker::PhantomData,
            };
        if (*(*this).root_).is_leaf {
            let mut leaf = (*this).root_ as *mut KnaMap_PropertyKey_959f_LeafNode;
            let old_count = (*leaf).base.num_keys as usize;
            let write_idx = maglev_KnaMap_PropertyKey_959f_DestructivelyMergeWith_Lambda_ref_NeverKeepLhsOnly_Lambda_567_01b22::maglev_call_Lambda_LeafNode_ptr_ref_bool_Lambda_ref_const_567_d1179(&raw const process_leaf, &raw mut leaf, (*leaf).base.ref_count == 1, &mut maglev_KnaMap_PropertyKey_959f_DestructivelyMergeWith_Lambda_ref_NeverKeepLhsOnly_Lambda_638_85217 { this_: this, _of: std::marker::PhantomData });
            if write_idx == old_count {
                return;
            }
            if write_idx == 0 {
                Self::maglev_Release_TreeNodeBase_ptr_bbae1(this, (*this).root_);
                (*this).root_ = std::ptr::null_mut::<KnaMap_PropertyKey_959f_TreeNodeBase>();
                (*this).size_ = 0;
                return;
            }
            for i in write_idx..old_count {
                pair_PropertyKey_809d::__Cr_dtor_4d451(KnaMap_PropertyKey_959f_LeafNode::entries(leaf).add(i));
            }
            (*leaf).base.num_keys = write_idx as u16;
            (*this).size_ = write_idx as u32;
            return;
        }
        rt::local!(old_leaves, base_SmallVector_LeafNode_ptr_64_7b5b8);
        base_SmallVector_LeafNode_ptr_64_7b5b8::ctor::<{ base_kInlineSize_092cb }>(old_leaves);
        let _old_leaves = rt::guard(old_leaves);
        Self::CollectLeaves((*this).root_, old_leaves);
        rt::local!(out_leaves, base_SmallVector_LeafNode_ptr_64_7b5b8);
        base_SmallVector_LeafNode_ptr_64_7b5b8::ctor::<{ base_kInlineSize_092cb }>(out_leaves);
        let _out_leaves = rt::guard(out_leaves);
        let mut tree_detached = false;
        let mut leaf_idx: usize = 0;
        let mut ensure_detached =
            maglev_KnaMap_PropertyKey_959f_DestructivelyMergeWith_Lambda_ref_NeverKeepLhsOnly_Lambda_662_2b440 {
                tree_detached: &raw mut tree_detached,
                old_leaves,
                this_: this,
                out_leaves,
                leaf_idx: &raw mut leaf_idx,
                _of: std::marker::PhantomData,
            };
        let mut new_total_size: usize = 0;
        while leaf_idx < base_SmallVector_LeafNode_ptr_64_7b5b8::size(old_leaves) {
            'next: {
                let mut leaf = *base_SmallVector_LeafNode_ptr_64_7b5b8::op_index(old_leaves, leaf_idx);
                let old_count = (*leaf).base.num_keys as usize;
                let first_k = KnaMap_PropertyKey_959f_LeafNode::key(leaf, 0);
                while KnaMap_PropertyKey_959f_const_iterator::op_ne(&raw const rhs_it, &raw const rhs_end)
                    && (*KnaMap_PropertyKey_959f_const_iterator::op_arrow(&raw const rhs_it)).first.op_lt(*first_k)
                {
                    KnaMap_PropertyKey_959f_const_iterator::maglev_op_inc_c8a69(&raw mut rhs_it);
                }
                if KnaMap_PropertyKey_959f_const_iterator::op_ne(&raw const rhs_it, &raw const rhs_end)
                    && KnaMap_PropertyKey_959f_const_iterator::CurrentLeaf(&raw const rhs_it)
                        == leaf as *const KnaMap_PropertyKey_959f_LeafNode
                    && Self::CanSkipSharedRange_pair_PropertyKey_809d_ptr::<KnownNodeAspects_MergeForLoop_Lambda_350>(
                        KnaMap_PropertyKey_959f_LeafNode::entries(leaf),
                        KnaMap_PropertyKey_959f_LeafNode::entries(leaf).add(old_count),
                        merge,
                    )
                {
                    KnaMap_PropertyKey_959f_const_iterator::maglev_SkipCurrentLeaf_5b805(&raw mut rhs_it);
                    new_total_size = new_total_size.wrapping_add(old_count);
                    if tree_detached {
                        Self::maglev_AppendOrCoalesceLeaf_SmallVector_LeafNode_ptr_64_ref_LeafNode_ptr_7f53c(
                            this, out_leaves, leaf,
                        );
                    }
                    break 'next;
                }
                let write_idx = maglev_KnaMap_PropertyKey_959f_DestructivelyMergeWith_Lambda_ref_NeverKeepLhsOnly_Lambda_567_01b22::maglev_call_Lambda_LeafNode_ptr_ref_bool_Lambda_ref_const_567_16a73(&raw const process_leaf, &raw mut leaf, tree_detached && (*leaf).base.ref_count == 1, &mut maglev_KnaMap_PropertyKey_959f_DestructivelyMergeWith_Lambda_ref_NeverKeepLhsOnly_Lambda_694_11bf5 { ensure_detached: &raw mut ensure_detached, this_: this, _of: std::marker::PhantomData });
                if write_idx == 0 {
                    maglev_KnaMap_PropertyKey_959f_DestructivelyMergeWith_Lambda_ref_NeverKeepLhsOnly_Lambda_662_2b440::maglev_call_const_e6959(&raw const ensure_detached);
                    Self::maglev_Release_TreeNodeBase_ptr_bbae1(
                        this,
                        leaf as *mut KnaMap_PropertyKey_959f_TreeNodeBase,
                    );
                    break 'next;
                }
                if write_idx < old_count {
                    for i in write_idx..old_count {
                        pair_PropertyKey_809d::__Cr_dtor_4d451(KnaMap_PropertyKey_959f_LeafNode::entries(leaf).add(i));
                    }
                    (*leaf).base.num_keys = write_idx as u16;
                }
                new_total_size = new_total_size.wrapping_add(write_idx);
                if tree_detached {
                    Self::maglev_AppendOrCoalesceLeaf_SmallVector_LeafNode_ptr_64_ref_LeafNode_ptr_7f53c(
                        this, out_leaves, leaf,
                    );
                }
            }
            leaf_idx = leaf_idx.wrapping_add(1);
        }
        if !tree_detached {
            return;
        }
        Self::BuildTreeFromLeaves(this, out_leaves, new_total_size);
    }

    #[inline]
    pub unsafe fn DestructivelyMergeWith_Lambda_ref_Lambda_ref(
        this: *mut Self,
        rhs: *const Self,
        merge: *mut KnownNodeAspects_MergeForLoop_Lambda_381,
        keep_lhs_only: *mut KnownNodeAspects_MergeForLoop_Lambda_387,
    ) {
        if (*this).root_.is_null() {
            return;
        }
        if (*rhs).root_.is_null() {
            Self::maglev_EraseIf_Lambda_Lambda_ref_382_ad3cf(
                this,
                &mut KnaMap_PropertyKey_959f_DestructivelyMergeWith_Lambda_ref_Lambda_ref_Lambda_537 {
                    keep_lhs_only,
                    _of: std::marker::PhantomData,
                },
            );
            return;
        }
        if Self::IsSharedWith(this, rhs)
            && Self::CanSkipSharedRange::<
                KnaMap_PropertyKey_959f_const_iterator,
                *mut KnownNodeAspects_MergeForLoop_Lambda_381,
                false,
            >(Self::begin(this), Self::end(this), merge)
        {
            return;
        }
        let mut rhs_it = Self::begin(rhs);
        let mut rhs_end = Self::end(rhs);
        let mut eval_entry = KnaMap_PropertyKey_959f_DestructivelyMergeWith_Lambda_ref_Lambda_ref_Lambda_551 {
            merge,
            _of: std::marker::PhantomData,
        };
        let process_leaf = KnaMap_PropertyKey_959f_DestructivelyMergeWith_Lambda_ref_Lambda_ref_Lambda_567 {
            rhs_it: &raw mut rhs_it,
            rhs_end: &raw mut rhs_end,
            eval_entry: &raw mut eval_entry,
            keep_lhs_only,
            _of: std::marker::PhantomData,
        };
        if (*(*this).root_).is_leaf {
            let mut leaf = (*this).root_ as *mut KnaMap_PropertyKey_959f_LeafNode;
            let old_count = (*leaf).base.num_keys as usize;
            let write_idx = KnaMap_PropertyKey_959f_DestructivelyMergeWith_Lambda_ref_Lambda_ref_Lambda_567::maglev_call_Lambda_LeafNode_ptr_ref_bool_Lambda_ref_const_567_04295(&raw const process_leaf, &raw mut leaf, (*leaf).base.ref_count == 1, &mut KnaMap_PropertyKey_959f_DestructivelyMergeWith_Lambda_ref_Lambda_ref_Lambda_638 { this_: this, _of: std::marker::PhantomData });
            if write_idx == old_count {
                return;
            }
            if write_idx == 0 {
                Self::maglev_Release_TreeNodeBase_ptr_bbae1(this, (*this).root_);
                (*this).root_ = std::ptr::null_mut::<KnaMap_PropertyKey_959f_TreeNodeBase>();
                (*this).size_ = 0;
                return;
            }
            for i in write_idx..old_count {
                pair_PropertyKey_809d::__Cr_dtor_4d451(KnaMap_PropertyKey_959f_LeafNode::entries(leaf).add(i));
            }
            (*leaf).base.num_keys = write_idx as u16;
            (*this).size_ = write_idx as u32;
            return;
        }
        rt::local!(old_leaves, base_SmallVector_LeafNode_ptr_64_7b5b8);
        base_SmallVector_LeafNode_ptr_64_7b5b8::ctor::<{ base_kInlineSize_092cb }>(old_leaves);
        let _old_leaves = rt::guard(old_leaves);
        Self::CollectLeaves((*this).root_, old_leaves);
        rt::local!(out_leaves, base_SmallVector_LeafNode_ptr_64_7b5b8);
        base_SmallVector_LeafNode_ptr_64_7b5b8::ctor::<{ base_kInlineSize_092cb }>(out_leaves);
        let _out_leaves = rt::guard(out_leaves);
        let mut tree_detached = false;
        let mut leaf_idx: usize = 0;
        let mut ensure_detached = KnaMap_PropertyKey_959f_DestructivelyMergeWith_Lambda_ref_Lambda_ref_Lambda_662 {
            tree_detached: &raw mut tree_detached,
            old_leaves,
            this_: this,
            out_leaves,
            leaf_idx: &raw mut leaf_idx,
            _of: std::marker::PhantomData,
        };
        let mut new_total_size: usize = 0;
        while leaf_idx < base_SmallVector_LeafNode_ptr_64_7b5b8::size(old_leaves) {
            'next: {
                let mut leaf = *base_SmallVector_LeafNode_ptr_64_7b5b8::op_index(old_leaves, leaf_idx);
                let old_count = (*leaf).base.num_keys as usize;
                let first_k = KnaMap_PropertyKey_959f_LeafNode::key(leaf, 0);
                while KnaMap_PropertyKey_959f_const_iterator::op_ne(&raw const rhs_it, &raw const rhs_end)
                    && (*KnaMap_PropertyKey_959f_const_iterator::op_arrow(&raw const rhs_it)).first.op_lt(*first_k)
                {
                    KnaMap_PropertyKey_959f_const_iterator::maglev_op_inc_c8a69(&raw mut rhs_it);
                }
                if KnaMap_PropertyKey_959f_const_iterator::op_ne(&raw const rhs_it, &raw const rhs_end)
                    && KnaMap_PropertyKey_959f_const_iterator::CurrentLeaf(&raw const rhs_it)
                        == leaf as *const KnaMap_PropertyKey_959f_LeafNode
                    && Self::CanSkipSharedRange::<
                        *mut pair_PropertyKey_809d,
                        *mut KnownNodeAspects_MergeForLoop_Lambda_381,
                        false,
                    >(
                        KnaMap_PropertyKey_959f_LeafNode::entries(leaf),
                        KnaMap_PropertyKey_959f_LeafNode::entries(leaf).add(old_count),
                        merge,
                    )
                {
                    KnaMap_PropertyKey_959f_const_iterator::maglev_SkipCurrentLeaf_5b805(&raw mut rhs_it);
                    new_total_size = new_total_size.wrapping_add(old_count);
                    if tree_detached {
                        Self::maglev_AppendOrCoalesceLeaf_SmallVector_LeafNode_ptr_64_ref_LeafNode_ptr_7f53c(
                            this, out_leaves, leaf,
                        );
                    }
                    break 'next;
                }
                let write_idx = KnaMap_PropertyKey_959f_DestructivelyMergeWith_Lambda_ref_Lambda_ref_Lambda_567::maglev_call_Lambda_LeafNode_ptr_ref_bool_Lambda_ref_const_567_42f54(&raw const process_leaf, &raw mut leaf, tree_detached && (*leaf).base.ref_count == 1, &mut KnaMap_PropertyKey_959f_DestructivelyMergeWith_Lambda_ref_Lambda_ref_Lambda_694 { ensure_detached: &raw mut ensure_detached, this_: this, _of: std::marker::PhantomData });
                if write_idx == 0 {
                    KnaMap_PropertyKey_959f_DestructivelyMergeWith_Lambda_ref_Lambda_ref_Lambda_662::maglev_call_const_e6959(&raw const ensure_detached);
                    Self::maglev_Release_TreeNodeBase_ptr_bbae1(
                        this,
                        leaf as *mut KnaMap_PropertyKey_959f_TreeNodeBase,
                    );
                    break 'next;
                }
                if write_idx < old_count {
                    for i in write_idx..old_count {
                        pair_PropertyKey_809d::__Cr_dtor_4d451(KnaMap_PropertyKey_959f_LeafNode::entries(leaf).add(i));
                    }
                    (*leaf).base.num_keys = write_idx as u16;
                }
                new_total_size = new_total_size.wrapping_add(write_idx);
                if tree_detached {
                    Self::maglev_AppendOrCoalesceLeaf_SmallVector_LeafNode_ptr_64_ref_LeafNode_ptr_7f53c(
                        this, out_leaves, leaf,
                    );
                }
            }
            leaf_idx = leaf_idx.wrapping_add(1);
        }
        if !tree_detached {
            return;
        }
        Self::BuildTreeFromLeaves(this, out_leaves, new_total_size);
    }

    #[inline]
    pub unsafe fn Includes_Lambda_Lambda(
        this: *const Self,
        bs: *const Self,
        compare: *const KnownNodeAspects_IsCompatibleWithLoopHeader_Lambda,
        is_empty: MaybeEmptyAspectIncludes_4200_Lambda,
    ) -> bool {
        if Self::IsSharedWith(this, bs) {
            return true;
        }
        let mut a = Self::begin(this);
        let mut b = Self::begin(bs);
        while KnaMap_PropertyKey_959f_const_iterator::op_ne(&raw const a, &Self::end(this)) {
            if KnaMap_PropertyKey_959f_const_iterator::op_ne(&raw const b, &Self::end(bs))
                && KnaMap_PropertyKey_959f_const_iterator::CurrentLeaf(&raw const a)
                    == KnaMap_PropertyKey_959f_const_iterator::CurrentLeaf(&raw const b)
                && KnaMap_PropertyKey_959f_const_iterator::CurrentIndex(&raw const a)
                    == KnaMap_PropertyKey_959f_const_iterator::CurrentIndex(&raw const b)
            {
                KnaMap_PropertyKey_959f_const_iterator::maglev_SkipCurrentLeaf_5b805(&raw mut a);
                KnaMap_PropertyKey_959f_const_iterator::maglev_SkipCurrentLeaf_5b805(&raw mut b);
                continue;
            }
            if MaybeEmptyAspectIncludes_4200_Lambda::call_17b0(
                &raw const is_empty,
                &raw const (*KnaMap_PropertyKey_959f_const_iterator::op_arrow(&raw const a)).second,
            ) {
                KnaMap_PropertyKey_959f_const_iterator::maglev_op_inc_c8a69(&raw mut a);
                continue;
            }
            if KnaMap_PropertyKey_959f_const_iterator::op_eq(&raw const b, &Self::end(bs)) {
                return false;
            }
            while (*KnaMap_PropertyKey_959f_const_iterator::op_arrow(&raw const b))
                .first
                .op_lt((*KnaMap_PropertyKey_959f_const_iterator::op_arrow(&raw const a)).first)
            {
                KnaMap_PropertyKey_959f_const_iterator::maglev_op_inc_c8a69(&raw mut b);
                if KnaMap_PropertyKey_959f_const_iterator::op_eq(&raw const b, &Self::end(bs)) {
                    return false;
                }
            }
            if !(*KnaMap_PropertyKey_959f_const_iterator::op_arrow(&raw const a))
                .first
                .op_eq((*KnaMap_PropertyKey_959f_const_iterator::op_arrow(&raw const b)).first)
            {
                return false;
            }
            if !KnownNodeAspects_IsCompatibleWithLoopHeader_Lambda::call_051c(
                compare,
                &raw const (*KnaMap_PropertyKey_959f_const_iterator::op_arrow(&raw const a)).second,
                &raw const (*KnaMap_PropertyKey_959f_const_iterator::op_arrow(&raw const b)).second,
            ) {
                return false;
            }
            KnaMap_PropertyKey_959f_const_iterator::maglev_op_inc_c8a69(&raw mut a);
            KnaMap_PropertyKey_959f_const_iterator::maglev_op_inc_c8a69(&raw mut b);
        }
        true
    }

    #[inline]
    pub unsafe fn ValueEquals_KnaMap_ValueNode_ptr_ValueNode_ptr_ref(
        a: *const maglev_KnaMap_0a1cf<*mut ValueNode, *mut ValueNode>,
        b: *const maglev_KnaMap_0a1cf<*mut ValueNode, *mut ValueNode>,
    ) -> bool {
        // `a` was copy-constructed from `b` before invoking the callback; if the
        // callback did not mutate `a`, `a.root_ == b.root_`.
        <maglev_KnaMap_0a1cf<*mut ValueNode, *mut ValueNode>>::IsSharedWith(a, b)
    }

    #[inline]
    pub unsafe fn FindChildIndex(node: *const KnaMap_PropertyKey_959f_InternalNode, k: *const PropertyKey) -> usize {
        let mut i: usize = 0;
        let count = (*node).base.num_keys as usize;
        let keys = KnaMap_PropertyKey_959f_InternalNode::keys_const(node);
        while i < count && !(*k).op_lt(*keys.add(i)) {
            i = i.wrapping_add(1);
        }
        i
    }

    #[inline]
    pub unsafe fn LowerBound(leaf: *const KnaMap_PropertyKey_959f_LeafNode, k: *const PropertyKey) -> usize {
        let mut i: usize = 0;
        let count = (*leaf).base.num_keys as usize;
        let entries = KnaMap_PropertyKey_959f_LeafNode::entries_const(leaf);
        while i < count && (*entries.add(i)).first.op_lt(*k) {
            i = i.wrapping_add(1);
        }
        i
    }

    #[inline]
    pub unsafe fn maglev_Release_TreeNodeBase_ptr_bbae1(
        this: *mut Self,
        node: *mut KnaMap_PropertyKey_959f_TreeNodeBase,
    ) {
        if node.is_null() {
            return;
        }
        (*node).ref_count = (*node).ref_count.wrapping_sub(1);
        if (*node).ref_count > 0 {
            return;
        }
        if (*node).is_leaf {
            let leaf = node as *mut KnaMap_PropertyKey_959f_LeafNode;
            let entries = KnaMap_PropertyKey_959f_LeafNode::entries(leaf);
            let mut i: usize = 0;
            let n = (*leaf).base.num_keys as usize;
            while i < n {
                pair_PropertyKey_809d::__Cr_dtor_4d451(entries.add(i));
                i = i.wrapping_add(1);
            }
            *(*leaf).next_free() = (*(*this).pool_).free_leaves;
            (*(*this).pool_).free_leaves = leaf;
        } else {
            let internal = node as *mut KnaMap_PropertyKey_959f_InternalNode;
            let mut i: usize = 0;
            let n = (*internal).base.num_keys as usize;
            while i <= n {
                Self::maglev_Release_TreeNodeBase_ptr_bbae1(
                    this,
                    *(&raw mut (*internal).children as *mut *mut KnaMap_PropertyKey_959f_TreeNodeBase).add(i),
                );
                i = i.wrapping_add(1);
            }
            *(*internal).next_free() = (*(*this).pool_).free_internals;
            (*(*this).pool_).free_internals = internal;
        }
    }

    #[inline]
    pub unsafe fn maglev_UnshareLeaf_LeafNode_ptr_ff59a(
        this: *mut Self,
        old_leaf: *mut KnaMap_PropertyKey_959f_LeafNode,
    ) -> *mut KnaMap_PropertyKey_959f_LeafNode {
        let new_leaf = Self::AllocLeaf(this);
        let count = (*old_leaf).base.num_keys as usize;
        (*new_leaf).base.num_keys = count as u16;
        let src = KnaMap_PropertyKey_959f_LeafNode::entries(old_leaf) as *const pair_PropertyKey_809d;
        let dst = KnaMap_PropertyKey_959f_LeafNode::entries(new_leaf);
        for i in 0..count {
            rt::new_at(dst.add(i), pair_PropertyKey_809d::__Cr_new_pair_PropertyKey_809d_ref_b1d5a(src.add(i)));
        }
        (*old_leaf).base.ref_count = (*old_leaf).base.ref_count.wrapping_sub(1);
        new_leaf
    }

    #[inline]
    pub unsafe fn maglev_UnsharePathToLeaf_PathEntry_ptr_usize_LeafNode_ptr_d525b(
        this: *mut Self,
        path: *mut KnaMap_PropertyKey_959f_PathEntry,
        depth: usize,
        mut leaf: *mut KnaMap_PropertyKey_959f_LeafNode,
    ) -> *mut KnaMap_PropertyKey_959f_LeafNode {
        if depth == 0 {
            if (*leaf).base.ref_count > 1 {
                leaf = Self::maglev_UnshareLeaf_LeafNode_ptr_ff59a(this, leaf);
                (*this).root_ = leaf as *mut KnaMap_PropertyKey_959f_TreeNodeBase;
            }
            return leaf;
        }
        if (*(*path.add(0)).parent).base.ref_count > 1 {
            (*path.add(0)).parent = Self::UnshareInternal(this, (*path.add(0)).parent);
            (*this).root_ = (*path.add(0)).parent as *mut KnaMap_PropertyKey_959f_TreeNodeBase;
        }
        for d in 1..depth {
            if (*(*path.add(d)).parent).base.ref_count > 1 {
                (*path.add(d)).parent = Self::UnshareInternal(this, (*path.add(d)).parent);
                *(&raw mut (*(*path.add(d.wrapping_sub(1))).parent).children
                    as *mut *mut KnaMap_PropertyKey_959f_TreeNodeBase)
                    .offset((*path.add(d.wrapping_sub(1))).child_idx as isize) =
                    (*path.add(d)).parent as *mut KnaMap_PropertyKey_959f_TreeNodeBase;
            }
        }
        if (*leaf).base.ref_count > 1 {
            leaf = Self::maglev_UnshareLeaf_LeafNode_ptr_ff59a(this, leaf);
            *(&raw mut (*(*path.add(depth.wrapping_sub(1))).parent).children
                as *mut *mut KnaMap_PropertyKey_959f_TreeNodeBase)
                .offset((*path.add(depth.wrapping_sub(1))).child_idx as isize) =
                leaf as *mut KnaMap_PropertyKey_959f_TreeNodeBase;
        }
        leaf
    }

    #[inline]
    pub unsafe fn FindConstIterator(
        this: *const Self,
        k: *const PropertyKey,
    ) -> KnaMap_PropertyKey_959f_const_iterator {
        if (*this).root_.is_null() {
            return {
                rt::local!(v_1, KnaMap_PropertyKey_959f_const_iterator);
                KnaMap_PropertyKey_959f_const_iterator::ctor(v_1);
                *v_1
            };
        }
        let mut curr = (*this).root_ as *const KnaMap_PropertyKey_959f_TreeNodeBase;
        while !(*curr).is_leaf {
            let internal = curr as *const KnaMap_PropertyKey_959f_InternalNode;
            curr = *(&raw const (*internal).children as *const *mut KnaMap_PropertyKey_959f_TreeNodeBase)
                .add(Self::FindChildIndex(internal, k));
        }
        let leaf = curr as *const KnaMap_PropertyKey_959f_LeafNode;
        let pos = Self::LowerBound(leaf, k);
        if pos < (*leaf).base.num_keys as usize && (*KnaMap_PropertyKey_959f_LeafNode::key(leaf, pos)).op_eq(*k) {
            return {
                rt::local!(v_2, KnaMap_PropertyKey_959f_const_iterator);
                KnaMap_PropertyKey_959f_const_iterator::ctor_LeafNode_ptr(v_2, leaf, pos as u16);
                *v_2
            };
        }
        {
            rt::local!(v_3, KnaMap_PropertyKey_959f_const_iterator);
            KnaMap_PropertyKey_959f_const_iterator::ctor(v_3);
            *v_3
        }
    }

    #[inline]
    pub unsafe fn FindMutableEntry(this: *mut Self, k: *const PropertyKey) -> *mut pair_PropertyKey_809d {
        if (*this).root_.is_null() {
            return std::ptr::null_mut::<pair_PropertyKey_809d>();
        }
        rt::local!(path, [KnaMap_PropertyKey_959f_PathEntry; kMaxDepth]);
        let mut depth: usize = 0;
        let mut curr = (*this).root_;
        while !(*curr).is_leaf {
            let internal = curr as *mut KnaMap_PropertyKey_959f_InternalNode;
            let idx = Self::FindChildIndex(internal, k);
            *(path as *mut KnaMap_PropertyKey_959f_PathEntry).add(depth) = KnaMap_PropertyKey_959f_PathEntry {
                parent: internal,
                child_idx: idx as u16,
                _of: std::marker::PhantomData,
            };
            depth = depth.wrapping_add(1);
            curr = *(&raw mut (*internal).children as *mut *mut KnaMap_PropertyKey_959f_TreeNodeBase).add(idx);
        }
        let mut leaf = curr as *mut KnaMap_PropertyKey_959f_LeafNode;
        let pos = Self::LowerBound(leaf, k);
        if pos == (*leaf).base.num_keys as usize || !(*KnaMap_PropertyKey_959f_LeafNode::key(leaf, pos)).op_eq(*k) {
            return std::ptr::null_mut::<pair_PropertyKey_809d>();
        }
        leaf = Self::maglev_UnsharePathToLeaf_PathEntry_ptr_usize_LeafNode_ptr_d525b(
            this,
            path as *mut KnaMap_PropertyKey_959f_PathEntry,
            depth,
            leaf,
        );
        KnaMap_PropertyKey_959f_LeafNode::entries(leaf).add(pos)
    }

    #[inline]
    pub unsafe fn InsertIntoNonFullLeaf_Pool_ptr(
        leaf: *mut KnaMap_PropertyKey_959f_LeafNode,
        pos: usize,
        k: *const PropertyKey,
        args: *mut *mut KnaMap_ValueNode_ptr_ValueNode_ptr_Pool,
    ) -> *mut pair_PropertyKey_809d {
        let entries = KnaMap_PropertyKey_959f_LeafNode::entries(leaf);
        let count = (*leaf).base.num_keys as usize;
        if pos < count {
            rt::new_at(
                entries.add(count),
                pair_PropertyKey_809d::__Cr_new_pair_PropertyKey_809d_ref_c3461(entries.add(count.wrapping_sub(1))),
            );
            let mut i = count.wrapping_sub(1);
            while i > pos {
                pair_PropertyKey_809d::op_assign_pair_PropertyKey_809d_ref(
                    entries.add(i),
                    entries.add(i.wrapping_sub(1)),
                );
                i = i.wrapping_sub(1);
            }
            pair_PropertyKey_809d::__Cr_dtor_4d451(entries.add(pos));
        }
        let res = rt::new_at(
            entries.add(pos),
            pair_PropertyKey_809d::new_PropertyKey_ref_Pool_ptr_ref(
                piecewise_construct,
                __Cr_forward_as_tuple_T_1154_3845f::<*const PropertyKey>(k),
                __Cr_forward_as_tuple_T_1154_70407::<*mut *mut KnaMap_ValueNode_ptr_ValueNode_ptr_Pool>(args),
            ),
        );
        (*leaf).base.num_keys = count.wrapping_add(1) as u16;
        res
    }

    #[inline]
    pub unsafe fn InsertImpl_Pool_ptr(
        this: *mut Self,
        k: *const PropertyKey,
        args: *mut *mut KnaMap_ValueNode_ptr_ValueNode_ptr_Pool,
    ) -> pair<*mut pair_PropertyKey_809d, bool> {
        if (*this).root_.is_null() {
            let mut leaf = Self::AllocLeaf(this);
            let res = Self::InsertIntoNonFullLeaf_Pool_ptr(leaf, 0, k, args);
            (*this).root_ = leaf as *mut KnaMap_PropertyKey_959f_TreeNodeBase;
            (*this).size_ = 1;
            return pair::<*mut pair_PropertyKey_809d, bool>::__Cr_new_T_T_155_a811d(res, true);
        }
        rt::local!(path, [KnaMap_PropertyKey_959f_PathEntry; kMaxDepth]);
        let mut depth: usize = 0;
        let mut curr = (*this).root_;
        while !(*curr).is_leaf {
            let internal = curr as *mut KnaMap_PropertyKey_959f_InternalNode;
            let idx = Self::FindChildIndex(internal, k);
            *(path as *mut KnaMap_PropertyKey_959f_PathEntry).add(depth) = KnaMap_PropertyKey_959f_PathEntry {
                parent: internal,
                child_idx: idx as u16,
                _of: std::marker::PhantomData,
            };
            depth = depth.wrapping_add(1);
            curr = *(&raw mut (*internal).children as *mut *mut KnaMap_PropertyKey_959f_TreeNodeBase).add(idx);
        }
        let mut leaf = curr as *mut KnaMap_PropertyKey_959f_LeafNode;
        let pos = Self::LowerBound(leaf, k);
        leaf = Self::maglev_UnsharePathToLeaf_PathEntry_ptr_usize_LeafNode_ptr_d525b(
            this,
            path as *mut KnaMap_PropertyKey_959f_PathEntry,
            depth,
            leaf,
        );
        if pos < (*leaf).base.num_keys as usize && (*KnaMap_PropertyKey_959f_LeafNode::key(leaf, pos)).op_eq(*k) {
            return pair::<*mut pair_PropertyKey_809d, bool>::__Cr_new_T_T_155_a811d(
                KnaMap_PropertyKey_959f_LeafNode::entries(leaf).add(pos),
                false,
            );
        }
        (*this).size_ = (*this).size_.wrapping_add(1);
        if (*leaf).base.num_keys < 8 {
            return pair::<*mut pair_PropertyKey_809d, bool>::__Cr_new_T_T_155_a811d(
                Self::InsertIntoNonFullLeaf_Pool_ptr(leaf, pos, k, args),
                true,
            );
        }
        // Split full leaf into `leaf` (left) and `right`.
        let right = Self::AllocLeaf(this);
        let left_entries = KnaMap_PropertyKey_959f_LeafNode::entries(leaf);
        let right_entries = KnaMap_PropertyKey_959f_LeafNode::entries(right);
        let inserted_ptr: *mut pair_PropertyKey_809d = if pos <= kMinKeys {
            for i in 0..kMinKeys {
                rt::new_at(
                    right_entries.add(i),
                    pair_PropertyKey_809d::__Cr_new_pair_PropertyKey_809d_ref_c3461(
                        left_entries.add(kMinKeys.wrapping_add(i)),
                    ),
                );
                pair_PropertyKey_809d::__Cr_dtor_4d451(left_entries.add(kMinKeys.wrapping_add(i)));
            }
            (*right).base.num_keys = kMinKeys as u16;
            (*leaf).base.num_keys = kMinKeys as u16;
            Self::InsertIntoNonFullLeaf_Pool_ptr(leaf, pos, k, args)
        } else {
            let kSplit = kMinKeys + 1;
            let kRightInitial: usize = 8 - (kMinKeys + 1);
            for i in 0..kRightInitial {
                rt::new_at(
                    right_entries.add(i),
                    pair_PropertyKey_809d::__Cr_new_pair_PropertyKey_809d_ref_c3461(
                        left_entries.add(kSplit.wrapping_add(i)),
                    ),
                );
                pair_PropertyKey_809d::__Cr_dtor_4d451(left_entries.add(kSplit.wrapping_add(i)));
            }
            (*leaf).base.num_keys = kSplit as u16;
            (*right).base.num_keys = kRightInitial as u16;
            Self::InsertIntoNonFullLeaf_Pool_ptr(right, pos.wrapping_sub(kSplit), k, args)
        };
        let mut up_key = *KnaMap_PropertyKey_959f_LeafNode::key(right, 0);
        let mut up_child = right as *mut KnaMap_PropertyKey_959f_TreeNodeBase;
        let mut d = (depth as i32).wrapping_sub(1);
        while d >= 0 {
            {
                let parent = (*(path as *mut KnaMap_PropertyKey_959f_PathEntry).offset(d as isize)).parent;
                let idx = (*(path as *mut KnaMap_PropertyKey_959f_PathEntry).offset(d as isize)).child_idx as usize;
                let p_count = (*parent).base.num_keys as usize;
                if p_count < 8 {
                    let p_keys = KnaMap_PropertyKey_959f_InternalNode::keys(parent);
                    let mut i = p_count;
                    while i > idx {
                        Self::SetKey(parent, i, *p_keys.add(i.wrapping_sub(1)));
                        *(&raw mut (*parent).children as *mut *mut KnaMap_PropertyKey_959f_TreeNodeBase)
                            .add(i.wrapping_add(1)) =
                            *(&raw mut (*parent).children as *mut *mut KnaMap_PropertyKey_959f_TreeNodeBase).add(i);
                        i = i.wrapping_sub(1);
                    }
                    Self::SetKey(parent, idx, up_key);
                    *(&raw mut (*parent).children as *mut *mut KnaMap_PropertyKey_959f_TreeNodeBase)
                        .add(idx.wrapping_add(1)) = up_child;
                    (*parent).base.num_keys = p_count.wrapping_add(1) as u16;
                    return pair::<*mut pair_PropertyKey_809d, bool>::__Cr_new_T_T_155_a811d(inserted_ptr, true);
                }
                // Split full InternalNode `parent`.
                rt::local!(tmp_keys_buf, rt::Align8<[i8; 72]>);
                let tmp_keys = launder::<*mut PropertyKey>(&raw mut (*tmp_keys_buf).0 as *mut PropertyKey);
                rt::local!(tmp_children, [*mut KnaMap_PropertyKey_959f_TreeNodeBase; 10]);
                let p_keys = KnaMap_PropertyKey_959f_InternalNode::keys(parent) as *const PropertyKey;
                for i in 0..idx {
                    rt::new_at(tmp_keys.add(i), *p_keys.add(i));
                    *(tmp_children as *mut *mut KnaMap_PropertyKey_959f_TreeNodeBase).add(i) =
                        *(&raw mut (*parent).children as *mut *mut KnaMap_PropertyKey_959f_TreeNodeBase).add(i);
                }
                *(tmp_children as *mut *mut KnaMap_PropertyKey_959f_TreeNodeBase).add(idx) =
                    *(&raw mut (*parent).children as *mut *mut KnaMap_PropertyKey_959f_TreeNodeBase).add(idx);
                rt::new_at(tmp_keys.add(idx), up_key);
                *(tmp_children as *mut *mut KnaMap_PropertyKey_959f_TreeNodeBase).add(idx.wrapping_add(1)) = up_child;
                for i in idx..8 {
                    rt::new_at(tmp_keys.add(i.wrapping_add(1)), *p_keys.add(i));
                    *(tmp_children as *mut *mut KnaMap_PropertyKey_959f_TreeNodeBase).add(i.wrapping_add(2)) =
                        *(&raw mut (*parent).children as *mut *mut KnaMap_PropertyKey_959f_TreeNodeBase)
                            .add(i.wrapping_add(1));
                }
                (*parent).base.num_keys = kMinKeys as u16;
                for i in 0..kMinKeys {
                    Self::SetKey(parent, i, *tmp_keys.add(i));
                    *(&raw mut (*parent).children as *mut *mut KnaMap_PropertyKey_959f_TreeNodeBase).add(i) =
                        *(tmp_children as *mut *mut KnaMap_PropertyKey_959f_TreeNodeBase).add(i);
                }
                (*parent).children[4] = (*tmp_children)[4];
                let right_internal = Self::AllocInternal(this);
                (*right_internal).base.num_keys = kMinKeys as u16;
                for i in 0..kMinKeys {
                    Self::SetKey(right_internal, i, *tmp_keys.add((kMinKeys + 1).wrapping_add(i)));
                    *(&raw mut (*right_internal).children as *mut *mut KnaMap_PropertyKey_959f_TreeNodeBase).add(i) =
                        *(tmp_children as *mut *mut KnaMap_PropertyKey_959f_TreeNodeBase)
                            .add((kMinKeys + 1).wrapping_add(i));
                }
                (*right_internal).children[4] = (*tmp_children)[9];
                up_key = *tmp_keys.add(kMinKeys);
                up_child = right_internal as *mut KnaMap_PropertyKey_959f_TreeNodeBase;
            }
            d = d.wrapping_sub(1);
        }
        let _cmp = CmpLTImpl_usize_usize(depth.wrapping_add(1), kMaxDepth);
        rt::check!(_cmp, V8_Fatal, c"depth + 1 < kMaxDepth");
        let new_root = Self::AllocInternal(this);
        (*new_root).base.num_keys = 1;
        Self::SetKey(new_root, 0, up_key);
        (*new_root).children[0] = (*this).root_;
        (*new_root).children[1] = up_child;
        (*this).root_ = new_root as *mut KnaMap_PropertyKey_959f_TreeNodeBase;
        pair::<*mut pair_PropertyKey_809d, bool>::__Cr_new_T_T_155_a811d(inserted_ptr, true)
    }

    #[inline]
    pub unsafe fn maglev_MutateValuesRec_Lambda_TreeNodeBase_ptr_PathEntry_ptr_usize_bool_Lambd_e0612(
        this: *mut Self,
        curr: *mut KnaMap_PropertyKey_959f_TreeNodeBase,
        path: *mut KnaMap_PropertyKey_959f_PathEntry,
        depth: usize,
        mut path_unshared: bool,
        fn_: *mut KnownNodeAspects_RemapPropertyAndContextNodes_1_Lambda_ref_Lambda_call_Lambda,
    ) {
        if (*curr).is_leaf {
            let mut leaf = curr as *mut KnaMap_PropertyKey_959f_LeafNode;
            let mut unshared = path_unshared && (*leaf).base.ref_count == 1;
            let mut i: usize = 0;
            let n = (*leaf).base.num_keys as usize;
            while i < n {
                'next: {
                    if !unshared {
                        let mut temp_val = <maglev_KnaMap_0a1cf<*mut ValueNode, *mut ValueNode>>::new(
                            KnaMap_PropertyKey_959f_LeafNode::value(leaf, i),
                        );
                        let _temp_val = rt::guard(&raw mut temp_val);
                        KnownNodeAspects_RemapPropertyAndContextNodes_1_Lambda_ref_Lambda_call_Lambda::call(
                            fn_,
                            *KnaMap_PropertyKey_959f_LeafNode::key(leaf, i),
                            &raw mut temp_val,
                        );
                        if Self::ValueEquals_KnaMap_ValueNode_ptr_ValueNode_ptr_ref(
                            &raw const temp_val,
                            KnaMap_PropertyKey_959f_LeafNode::value(leaf, i),
                        ) {
                            break 'next;
                        }
                        leaf = Self::maglev_UnsharePathToLeaf_PathEntry_ptr_usize_LeafNode_ptr_d525b(
                            this, path, depth, leaf,
                        );
                        unshared = true;
                        <maglev_KnaMap_0a1cf<*mut ValueNode, *mut ValueNode>>::op_assign(
                            KnaMap_PropertyKey_959f_LeafNode::value(leaf, i),
                            &raw mut temp_val,
                        );
                        break 'next;
                    }
                    KnownNodeAspects_RemapPropertyAndContextNodes_1_Lambda_ref_Lambda_call_Lambda::call(
                        fn_,
                        *KnaMap_PropertyKey_959f_LeafNode::key(leaf, i),
                        KnaMap_PropertyKey_959f_LeafNode::value(leaf, i),
                    );
                }
                i = i.wrapping_add(1);
            }
            return;
        }
        let mut internal = curr as *mut KnaMap_PropertyKey_959f_InternalNode;
        let count = (*internal).base.num_keys as usize;
        let mut i: usize = 0;
        while i <= count {
            *path.add(depth) = KnaMap_PropertyKey_959f_PathEntry {
                parent: internal,
                child_idx: i as u16,
                _of: std::marker::PhantomData,
            };
            Self::maglev_MutateValuesRec_Lambda_TreeNodeBase_ptr_PathEntry_ptr_usize_bool_Lambd_e0612(
                this,
                *(&raw mut (*internal).children as *mut *mut KnaMap_PropertyKey_959f_TreeNodeBase).add(i),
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
            i = i.wrapping_add(1);
        }
    }

    #[inline]
    pub unsafe fn maglev_MutateValuesRec_Lambda_TreeNodeBase_ptr_PathEntry_ptr_usize_bool_Lambd_e5073(
        this: *mut Self,
        curr: *mut KnaMap_PropertyKey_959f_TreeNodeBase,
        path: *mut KnaMap_PropertyKey_959f_PathEntry,
        depth: usize,
        mut path_unshared: bool,
        fn_: *mut KnownNodeAspects_RemapPropertyAndContextNodes_0_Lambda_ref_Lambda_call_Lambda,
    ) {
        if (*curr).is_leaf {
            let mut leaf = curr as *mut KnaMap_PropertyKey_959f_LeafNode;
            let mut unshared = path_unshared && (*leaf).base.ref_count == 1;
            let mut i: usize = 0;
            let n = (*leaf).base.num_keys as usize;
            while i < n {
                'next: {
                    if !unshared {
                        let mut temp_val = <maglev_KnaMap_0a1cf<*mut ValueNode, *mut ValueNode>>::new(
                            KnaMap_PropertyKey_959f_LeafNode::value(leaf, i),
                        );
                        let _temp_val = rt::guard(&raw mut temp_val);
                        KnownNodeAspects_RemapPropertyAndContextNodes_0_Lambda_ref_Lambda_call_Lambda::call(
                            fn_,
                            *KnaMap_PropertyKey_959f_LeafNode::key(leaf, i),
                            &raw mut temp_val,
                        );
                        if Self::ValueEquals_KnaMap_ValueNode_ptr_ValueNode_ptr_ref(
                            &raw const temp_val,
                            KnaMap_PropertyKey_959f_LeafNode::value(leaf, i),
                        ) {
                            break 'next;
                        }
                        leaf = Self::maglev_UnsharePathToLeaf_PathEntry_ptr_usize_LeafNode_ptr_d525b(
                            this, path, depth, leaf,
                        );
                        unshared = true;
                        <maglev_KnaMap_0a1cf<*mut ValueNode, *mut ValueNode>>::op_assign(
                            KnaMap_PropertyKey_959f_LeafNode::value(leaf, i),
                            &raw mut temp_val,
                        );
                        break 'next;
                    }
                    KnownNodeAspects_RemapPropertyAndContextNodes_0_Lambda_ref_Lambda_call_Lambda::call(
                        fn_,
                        *KnaMap_PropertyKey_959f_LeafNode::key(leaf, i),
                        KnaMap_PropertyKey_959f_LeafNode::value(leaf, i),
                    );
                }
                i = i.wrapping_add(1);
            }
            return;
        }
        let mut internal = curr as *mut KnaMap_PropertyKey_959f_InternalNode;
        let count = (*internal).base.num_keys as usize;
        let mut i: usize = 0;
        while i <= count {
            *path.add(depth) = KnaMap_PropertyKey_959f_PathEntry {
                parent: internal,
                child_idx: i as u16,
                _of: std::marker::PhantomData,
            };
            Self::maglev_MutateValuesRec_Lambda_TreeNodeBase_ptr_PathEntry_ptr_usize_bool_Lambd_e5073(
                this,
                *(&raw mut (*internal).children as *mut *mut KnaMap_PropertyKey_959f_TreeNodeBase).add(i),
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
            i = i.wrapping_add(1);
        }
    }

    #[inline]
    pub unsafe fn maglev_AppendOrCoalesceLeaf_SmallVector_LeafNode_ptr_64_ref_LeafNode_ptr_7f53c(
        this: *mut Self,
        out_leaves: *mut base_SmallVector_LeafNode_ptr_64_7b5b8,
        mut leaf: *mut KnaMap_PropertyKey_959f_LeafNode,
    ) {
        if base_SmallVector_LeafNode_ptr_64_7b5b8::empty(out_leaves) {
            base_SmallVector_LeafNode_ptr_64_7b5b8::push_back(out_leaves, leaf);
            return;
        }
        let mut prev = *base_SmallVector_LeafNode_ptr_64_7b5b8::back(out_leaves);
        if (*prev).base.num_keys as usize >= kMinKeys && (*leaf).base.num_keys as usize >= kMinKeys {
            base_SmallVector_LeafNode_ptr_64_7b5b8::push_back(out_leaves, leaf);
            return;
        }
        if (*prev).base.ref_count > 1 {
            prev = Self::maglev_UnshareLeaf_LeafNode_ptr_ff59a(this, prev);
            *base_SmallVector_LeafNode_ptr_64_7b5b8::back(out_leaves) = prev;
        }
        let prev_count = (*prev).base.num_keys as usize;
        let leaf_count = (*leaf).base.num_keys as usize;
        let total = prev_count.wrapping_add(leaf_count);
        let prev_entries = KnaMap_PropertyKey_959f_LeafNode::entries(prev);
        if total <= 8 {
            if (*leaf).base.ref_count == 1 {
                let leaf_entries = KnaMap_PropertyKey_959f_LeafNode::entries(leaf);
                for i in 0..leaf_count {
                    rt::new_at(
                        prev_entries.add(prev_count.wrapping_add(i)),
                        pair_PropertyKey_809d::__Cr_new_pair_PropertyKey_809d_ref_c3461(leaf_entries.add(i)),
                    );
                }
            } else {
                let leaf_entries = KnaMap_PropertyKey_959f_LeafNode::entries(leaf) as *const pair_PropertyKey_809d;
                for i in 0..leaf_count {
                    rt::new_at(
                        prev_entries.add(prev_count.wrapping_add(i)),
                        pair_PropertyKey_809d::__Cr_new_pair_PropertyKey_809d_ref_b1d5a(leaf_entries.add(i)),
                    );
                }
            }
            (*prev).base.num_keys = total as u16;
            Self::maglev_Release_TreeNodeBase_ptr_bbae1(this, leaf as *mut KnaMap_PropertyKey_959f_TreeNodeBase);
            return;
        }
        if (*leaf).base.ref_count > 1 {
            leaf = Self::maglev_UnshareLeaf_LeafNode_ptr_ff59a(this, leaf);
        }
        let leaf_entries = KnaMap_PropertyKey_959f_LeafNode::entries(leaf);
        let target_prev = total / 2;
        if prev_count < target_prev {
            let move_count = target_prev.wrapping_sub(prev_count);
            for i in 0..move_count {
                rt::new_at(
                    prev_entries.add(prev_count.wrapping_add(i)),
                    pair_PropertyKey_809d::__Cr_new_pair_PropertyKey_809d_ref_c3461(leaf_entries.add(i)),
                );
            }
            for i in 0..leaf_count.wrapping_sub(move_count) {
                pair_PropertyKey_809d::op_assign_pair_PropertyKey_809d_ref(
                    leaf_entries.add(i),
                    leaf_entries.add(move_count.wrapping_add(i)),
                );
            }
            for i in leaf_count.wrapping_sub(move_count)..leaf_count {
                pair_PropertyKey_809d::__Cr_dtor_4d451(leaf_entries.add(i));
            }
            (*prev).base.num_keys = target_prev as u16;
            (*leaf).base.num_keys = leaf_count.wrapping_sub(move_count) as u16;
        } else if prev_count > target_prev {
            let move_count = prev_count.wrapping_sub(target_prev);
            let mut i = leaf_count.wrapping_add(move_count);
            while i > move_count {
                let dst_idx = i.wrapping_sub(1);
                let src_idx = dst_idx.wrapping_sub(move_count);
                if dst_idx >= leaf_count {
                    rt::new_at(
                        leaf_entries.add(dst_idx),
                        pair_PropertyKey_809d::__Cr_new_pair_PropertyKey_809d_ref_c3461(leaf_entries.add(src_idx)),
                    );
                } else {
                    pair_PropertyKey_809d::op_assign_pair_PropertyKey_809d_ref(
                        leaf_entries.add(dst_idx),
                        leaf_entries.add(src_idx),
                    );
                }
                i = i.wrapping_sub(1);
            }
            for i in 0..move_count {
                if i >= leaf_count {
                    rt::new_at(
                        leaf_entries.add(i),
                        pair_PropertyKey_809d::__Cr_new_pair_PropertyKey_809d_ref_c3461(
                            prev_entries.add(target_prev.wrapping_add(i)),
                        ),
                    );
                } else {
                    pair_PropertyKey_809d::op_assign_pair_PropertyKey_809d_ref(
                        leaf_entries.add(i),
                        prev_entries.add(target_prev.wrapping_add(i)),
                    );
                }
                pair_PropertyKey_809d::__Cr_dtor_4d451(prev_entries.add(target_prev.wrapping_add(i)));
            }
            (*prev).base.num_keys = target_prev as u16;
            (*leaf).base.num_keys = leaf_count.wrapping_add(move_count) as u16;
        }
        base_SmallVector_LeafNode_ptr_64_7b5b8::push_back(out_leaves, leaf);
    }
}

impl<Value: Copy, const N: usize> maglev_KnaMap_0a1cf<*mut ValueNode, Value, N> {
    #[inline]
    pub unsafe fn maglev_dtor_ca7bf(this: *mut Self) {
        Self::maglev_Release_TreeNodeBase_ptr_9e417(this, (*this).root_);
    }

    #[inline]
    pub unsafe fn op_assign(this: *mut Self, other: *mut Self) -> *mut Self {
        if this != other {
            Self::maglev_Release_TreeNodeBase_ptr_9e417(this, (*this).root_);
            (*this).root_ = (*other).root_;
            (*this).pool_ = (*other).pool_;
            (*this).size_ = (*other).size_;
            (*other).root_ = std::ptr::null_mut::<KnaMap_TreeNodeBase<*mut ValueNode, Value>>();
            (*other).size_ = 0;
        }
        this
    }

    #[inline]
    pub unsafe fn maglev_clear_7782b(this: *mut Self) {
        Self::maglev_Release_TreeNodeBase_ptr_9e417(this, (*this).root_);
        (*this).root_ = std::ptr::null_mut::<KnaMap_TreeNodeBase<*mut ValueNode, Value>>();
        (*this).size_ = 0;
    }

    #[inline]
    pub unsafe fn find_ValueNode_ptr_ref_const(
        this: *const Self,
        k: *const *mut ValueNode,
    ) -> KnaMap_const_iterator<*mut ValueNode, Value, 8, N, maglev_KnaMap_InternalNode_12389<*mut ValueNode, Value>>
    {
        Self::FindConstIterator_ValueNode_ptr_ref(this, k)
    }

    #[inline]
    pub unsafe fn try_emplace_T(
        this: *mut Self,
        k: *const *mut ValueNode,
        args: *const Value,
    ) -> pair<KnaMap_iterator<*mut ValueNode, Value>, bool> {
        let mut parts = Self::InsertImpl_T(this, k, args);
        let ptr = __Cr_get_T_610_8d36b::<*mut pair<*mut ValueNode, Value>, bool>(&raw mut parts);
        let inserted = __Cr_get_T_610_04e97::<*mut pair<*mut ValueNode, Value>, bool>(&raw mut parts);
        pair::<KnaMap_iterator<*mut ValueNode, Value>, bool>::__Cr_new_T_T_155_a811d(
            <KnaMap_iterator<*mut ValueNode, Value>>::new(*ptr),
            *inserted,
        )
    }

    #[inline]
    pub unsafe fn FindChildIndex_ValueNode_ptr_ref(
        node: *const maglev_KnaMap_InternalNode_12389<*mut ValueNode, Value>,
        k: *const *mut ValueNode,
    ) -> usize {
        let mut i: usize = 0;
        let count = (*node).base.num_keys as usize;
        let keys = maglev_KnaMap_InternalNode_12389::<*mut ValueNode, Value>::keys_const(node);
        while i < count && *k >= *keys.add(i) {
            i = i.wrapping_add(1);
        }
        i
    }

    #[inline]
    pub unsafe fn LowerBound_ValueNode_ptr_ref(
        leaf: *const KnaMap_LeafNode<*mut ValueNode, Value, 8, N>,
        k: *const *mut ValueNode,
    ) -> usize {
        let mut i: usize = 0;
        let count = (*leaf).base.num_keys as usize;
        let entries = KnaMap_LeafNode::<*mut ValueNode, Value, 8, N>::entries_const(leaf);
        while i < count && (*entries.add(i)).first < *k {
            i = i.wrapping_add(1);
        }
        i
    }

    #[inline]
    pub unsafe fn maglev_Release_TreeNodeBase_ptr_9e417(
        this: *mut Self,
        node: *mut KnaMap_TreeNodeBase<*mut ValueNode, Value>,
    ) {
        if node.is_null() {
            return;
        }
        (*node).ref_count = (*node).ref_count.wrapping_sub(1);
        if (*node).ref_count > 0 {
            return;
        }
        if (*node).is_leaf {
            let leaf = node as *mut KnaMap_LeafNode<*mut ValueNode, Value, 8, N>;
            *(*leaf).next_free() = (*(*this).pool_).free_leaves;
            (*(*this).pool_).free_leaves = leaf;
        } else {
            let internal = node as *mut maglev_KnaMap_InternalNode_12389<*mut ValueNode, Value>;
            let mut i: usize = 0;
            let n = (*internal).base.num_keys as usize;
            while i <= n {
                Self::maglev_Release_TreeNodeBase_ptr_9e417(
                    this,
                    *(&raw mut (*internal).children as *mut *mut KnaMap_TreeNodeBase<*mut ValueNode, Value>).add(i),
                );
                i = i.wrapping_add(1);
            }
            *(*internal).next_free() = (*(*this).pool_).free_internals;
            (*(*this).pool_).free_internals = internal;
        }
    }

    #[inline]
    pub unsafe fn maglev_UnshareLeaf_LeafNode_ptr_d10bd(
        this: *mut Self,
        old_leaf: *mut KnaMap_LeafNode<*mut ValueNode, Value, 8, N>,
    ) -> *mut KnaMap_LeafNode<*mut ValueNode, Value, 8, N> {
        let new_leaf = Self::AllocLeaf(this);
        let count = (*old_leaf).base.num_keys as usize;
        (*new_leaf).base.num_keys = count as u16;
        let src =
            KnaMap_LeafNode::<*mut ValueNode, Value, 8, N>::entries(old_leaf) as *const pair<*mut ValueNode, Value>;
        let dst = KnaMap_LeafNode::<*mut ValueNode, Value, 8, N>::entries(new_leaf);
        for i in 0..count {
            rt::new_at(dst.add(i), *src.add(i));
        }
        (*old_leaf).base.ref_count = (*old_leaf).base.ref_count.wrapping_sub(1);
        new_leaf
    }

    #[inline]
    pub unsafe fn maglev_UnsharePathToLeaf_PathEntry_ptr_usize_LeafNode_ptr_d71c1(
        this: *mut Self,
        path: *mut KnaMap_PathEntry<*mut ValueNode, Value, 8, maglev_KnaMap_InternalNode_12389<*mut ValueNode, Value>>,
        depth: usize,
        mut leaf: *mut KnaMap_LeafNode<*mut ValueNode, Value, 8, N>,
    ) -> *mut KnaMap_LeafNode<*mut ValueNode, Value, 8, N> {
        if depth == 0 {
            if (*leaf).base.ref_count > 1 {
                leaf = Self::maglev_UnshareLeaf_LeafNode_ptr_d10bd(this, leaf);
                (*this).root_ = leaf as *mut KnaMap_TreeNodeBase<*mut ValueNode, Value>;
            }
            return leaf;
        }
        if (*(*path.add(0)).parent).base.ref_count > 1 {
            (*path.add(0)).parent = Self::UnshareInternal(this, (*path.add(0)).parent);
            (*this).root_ = (*path.add(0)).parent as *mut KnaMap_TreeNodeBase<*mut ValueNode, Value>;
        }
        for d in 1..depth {
            if (*(*path.add(d)).parent).base.ref_count > 1 {
                (*path.add(d)).parent = Self::UnshareInternal(this, (*path.add(d)).parent);
                *(&raw mut (*(*path.add(d.wrapping_sub(1))).parent).children
                    as *mut *mut KnaMap_TreeNodeBase<*mut ValueNode, Value>)
                    .offset((*path.add(d.wrapping_sub(1))).child_idx as isize) =
                    (*path.add(d)).parent as *mut KnaMap_TreeNodeBase<*mut ValueNode, Value>;
            }
        }
        if (*leaf).base.ref_count > 1 {
            leaf = Self::maglev_UnshareLeaf_LeafNode_ptr_d10bd(this, leaf);
            *(&raw mut (*(*path.add(depth.wrapping_sub(1))).parent).children
                as *mut *mut KnaMap_TreeNodeBase<*mut ValueNode, Value>)
                .offset((*path.add(depth.wrapping_sub(1))).child_idx as isize) =
                leaf as *mut KnaMap_TreeNodeBase<*mut ValueNode, Value>;
        }
        leaf
    }

    #[inline]
    pub unsafe fn FindConstIterator_ValueNode_ptr_ref(
        this: *const Self,
        k: *const *mut ValueNode,
    ) -> KnaMap_const_iterator<*mut ValueNode, Value, 8, N, maglev_KnaMap_InternalNode_12389<*mut ValueNode, Value>>
    {
        if (*this).root_.is_null() {
            return {
                rt::local!(
                    v_1,
                    KnaMap_const_iterator<
                        *mut ValueNode,
                        Value,
                        8,
                        N,
                        maglev_KnaMap_InternalNode_12389<*mut ValueNode, Value>,
                    >
                );
                KnaMap_const_iterator::<
                    *mut ValueNode,
                    Value,
                    8,
                    N,
                    maglev_KnaMap_InternalNode_12389<*mut ValueNode, Value>,
                >::ctor(v_1);
                *v_1
            };
        }
        let mut curr = (*this).root_ as *const KnaMap_TreeNodeBase<*mut ValueNode, Value>;
        while !(*curr).is_leaf {
            let internal = curr as *const maglev_KnaMap_InternalNode_12389<*mut ValueNode, Value>;
            curr = *(&raw const (*internal).children as *const *mut KnaMap_TreeNodeBase<*mut ValueNode, Value>)
                .add(Self::FindChildIndex_ValueNode_ptr_ref(internal, k));
        }
        let leaf = curr as *const KnaMap_LeafNode<*mut ValueNode, Value, 8, N>;
        let pos = Self::LowerBound_ValueNode_ptr_ref(leaf, k);
        if pos < (*leaf).base.num_keys as usize && *KnaMap_LeafNode::<*mut ValueNode, Value, 8, N>::key(leaf, pos) == *k
        {
            return {
                rt::local!(
                    v_2,
                    KnaMap_const_iterator<
                        *mut ValueNode,
                        Value,
                        8,
                        N,
                        maglev_KnaMap_InternalNode_12389<*mut ValueNode, Value>,
                    >
                );
                KnaMap_const_iterator::<
                    *mut ValueNode,
                    Value,
                    8,
                    N,
                    maglev_KnaMap_InternalNode_12389<*mut ValueNode, Value>,
                >::ctor_LeafNode_ptr(v_2, leaf, pos as u16);
                *v_2
            };
        }
        {
            rt::local!(
                v_3,
                KnaMap_const_iterator<
                    *mut ValueNode,
                    Value,
                    8,
                    N,
                    maglev_KnaMap_InternalNode_12389<*mut ValueNode, Value>,
                >
            );
            KnaMap_const_iterator::<*mut ValueNode, Value, 8, N, maglev_KnaMap_InternalNode_12389<*mut ValueNode, Value>>::ctor(v_3);
            *v_3
        }
    }

    #[inline]
    pub unsafe fn InsertIntoNonFullLeaf_T(
        leaf: *mut KnaMap_LeafNode<*mut ValueNode, Value, 8, N>,
        pos: usize,
        k: *const *mut ValueNode,
        args: *const Value,
    ) -> *mut pair<*mut ValueNode, Value> {
        let entries = KnaMap_LeafNode::<*mut ValueNode, Value, 8, N>::entries(leaf);
        let count = (*leaf).base.num_keys as usize;
        if pos < count {
            rt::new_at(entries.add(count), *entries.add(count.wrapping_sub(1)));
            let mut i = count.wrapping_sub(1);
            while i > pos {
                pair::<*mut ValueNode, Value>::__Cr_op_assign_T_a1b69(entries.add(i), entries.add(i.wrapping_sub(1)));
                i = i.wrapping_sub(1);
            }
        }
        let res = rt::new_at(
            entries.add(pos),
            pair::<*mut ValueNode, Value>::__Cr_new_piecewise_construct_t_T_T_213_e139f(
                piecewise_construct,
                __Cr_forward_as_tuple_T_1154_3845f::<*const *mut ValueNode>(k),
                __Cr_forward_as_tuple_T_1154_3845f::<*const Value>(args),
            ),
        );
        (*leaf).base.num_keys = count.wrapping_add(1) as u16;
        res
    }

    #[inline]
    pub unsafe fn InsertImpl_T(
        this: *mut Self,
        k: *const *mut ValueNode,
        args: *const Value,
    ) -> pair<*mut pair<*mut ValueNode, Value>, bool> {
        if (*this).root_.is_null() {
            let mut leaf = Self::AllocLeaf(this);
            let res = Self::InsertIntoNonFullLeaf_T(leaf, 0, k, args);
            (*this).root_ = leaf as *mut KnaMap_TreeNodeBase<*mut ValueNode, Value>;
            (*this).size_ = 1;
            return pair::<*mut pair<*mut ValueNode, Value>, bool>::__Cr_new_T_T_155_a811d(res, true);
        }
        rt::local!(
            path,
            [KnaMap_PathEntry<*mut ValueNode, Value, 8, maglev_KnaMap_InternalNode_12389<*mut ValueNode, Value>>;
                kMaxDepth]
        );
        let mut depth: usize = 0;
        let mut curr = (*this).root_;
        while !(*curr).is_leaf {
            let internal = curr as *mut maglev_KnaMap_InternalNode_12389<*mut ValueNode, Value>;
            let idx = Self::FindChildIndex_ValueNode_ptr_ref(internal, k);
            *(path as *mut KnaMap_PathEntry<
                *mut ValueNode,
                Value,
                8,
                maglev_KnaMap_InternalNode_12389<*mut ValueNode, Value>,
            >)
                .add(depth) =
                KnaMap_PathEntry::<*mut ValueNode, Value, 8, maglev_KnaMap_InternalNode_12389<*mut ValueNode, Value>> {
                    parent: internal,
                    child_idx: idx as u16,
                    _of: std::marker::PhantomData,
                };
            depth = depth.wrapping_add(1);
            curr = *(&raw mut (*internal).children as *mut *mut KnaMap_TreeNodeBase<*mut ValueNode, Value>).add(idx);
        }
        let mut leaf = curr as *mut KnaMap_LeafNode<*mut ValueNode, Value, 8, N>;
        let pos = Self::LowerBound_ValueNode_ptr_ref(leaf, k);
        leaf = Self::maglev_UnsharePathToLeaf_PathEntry_ptr_usize_LeafNode_ptr_d71c1(
            this,
            path as *mut KnaMap_PathEntry<
                *mut ValueNode,
                Value,
                8,
                maglev_KnaMap_InternalNode_12389<*mut ValueNode, Value>,
            >,
            depth,
            leaf,
        );
        if pos < (*leaf).base.num_keys as usize && *KnaMap_LeafNode::<*mut ValueNode, Value, 8, N>::key(leaf, pos) == *k
        {
            return pair::<*mut pair<*mut ValueNode, Value>, bool>::__Cr_new_T_T_155_a811d(
                KnaMap_LeafNode::<*mut ValueNode, Value, 8, N>::entries(leaf).add(pos),
                false,
            );
        }
        (*this).size_ = (*this).size_.wrapping_add(1);
        if (*leaf).base.num_keys < 8 {
            return pair::<*mut pair<*mut ValueNode, Value>, bool>::__Cr_new_T_T_155_a811d(
                Self::InsertIntoNonFullLeaf_T(leaf, pos, k, args),
                true,
            );
        }
        // Split full leaf into `leaf` (left) and `right`.
        let right = Self::AllocLeaf(this);
        let left_entries = KnaMap_LeafNode::<*mut ValueNode, Value, 8, N>::entries(leaf);
        let right_entries = KnaMap_LeafNode::<*mut ValueNode, Value, 8, N>::entries(right);
        let inserted_ptr: *mut pair<*mut ValueNode, Value> = if pos <= kMinKeys {
            for i in 0..kMinKeys {
                rt::new_at(right_entries.add(i), *left_entries.add(kMinKeys.wrapping_add(i)));
            }
            (*right).base.num_keys = kMinKeys as u16;
            (*leaf).base.num_keys = kMinKeys as u16;
            Self::InsertIntoNonFullLeaf_T(leaf, pos, k, args)
        } else {
            let kSplit = kMinKeys + 1;
            let kRightInitial: usize = 8 - (kMinKeys + 1);
            for i in 0..kRightInitial {
                rt::new_at(right_entries.add(i), *left_entries.add(kSplit.wrapping_add(i)));
            }
            (*leaf).base.num_keys = kSplit as u16;
            (*right).base.num_keys = kRightInitial as u16;
            Self::InsertIntoNonFullLeaf_T(right, pos.wrapping_sub(kSplit), k, args)
        };
        let mut up_key = *KnaMap_LeafNode::<*mut ValueNode, Value, 8, N>::key(right, 0);
        let mut up_child = right as *mut KnaMap_TreeNodeBase<*mut ValueNode, Value>;
        let mut d = (depth as i32).wrapping_sub(1);
        while d >= 0 {
            {
                let parent = (*(path as *mut KnaMap_PathEntry<
                    *mut ValueNode,
                    Value,
                    8,
                    maglev_KnaMap_InternalNode_12389<*mut ValueNode, Value>,
                >)
                    .offset(d as isize))
                .parent;
                let idx = (*(path as *mut KnaMap_PathEntry<
                    *mut ValueNode,
                    Value,
                    8,
                    maglev_KnaMap_InternalNode_12389<*mut ValueNode, Value>,
                >)
                    .offset(d as isize))
                .child_idx as usize;
                let p_count = (*parent).base.num_keys as usize;
                if p_count < 8 {
                    let p_keys = maglev_KnaMap_InternalNode_12389::<*mut ValueNode, Value>::keys(parent);
                    let mut i = p_count;
                    while i > idx {
                        Self::SetKey(parent, i, *p_keys.add(i.wrapping_sub(1)));
                        *(&raw mut (*parent).children as *mut *mut KnaMap_TreeNodeBase<*mut ValueNode, Value>)
                            .add(i.wrapping_add(1)) = *(&raw mut (*parent).children
                            as *mut *mut KnaMap_TreeNodeBase<*mut ValueNode, Value>)
                            .add(i);
                        i = i.wrapping_sub(1);
                    }
                    Self::SetKey(parent, idx, up_key);
                    *(&raw mut (*parent).children as *mut *mut KnaMap_TreeNodeBase<*mut ValueNode, Value>)
                        .add(idx.wrapping_add(1)) = up_child;
                    (*parent).base.num_keys = p_count.wrapping_add(1) as u16;
                    return pair::<*mut pair<*mut ValueNode, Value>, bool>::__Cr_new_T_T_155_a811d(inserted_ptr, true);
                }
                // Split full InternalNode `parent`.
                rt::local!(tmp_keys_buf, rt::Align8<[i8; 72]>);
                let tmp_keys = launder::<*mut *mut ValueNode>(&raw mut (*tmp_keys_buf).0 as *mut *mut ValueNode);
                rt::local!(tmp_children, [*mut KnaMap_TreeNodeBase<*mut ValueNode, Value>; 10]);
                let p_keys =
                    maglev_KnaMap_InternalNode_12389::<*mut ValueNode, Value>::keys(parent) as *const *mut ValueNode;
                for i in 0..idx {
                    rt::new_at(tmp_keys.add(i), *p_keys.add(i));
                    *(tmp_children as *mut *mut KnaMap_TreeNodeBase<*mut ValueNode, Value>).add(i) =
                        *(&raw mut (*parent).children as *mut *mut KnaMap_TreeNodeBase<*mut ValueNode, Value>).add(i);
                }
                *(tmp_children as *mut *mut KnaMap_TreeNodeBase<*mut ValueNode, Value>).add(idx) =
                    *(&raw mut (*parent).children as *mut *mut KnaMap_TreeNodeBase<*mut ValueNode, Value>).add(idx);
                rt::new_at(tmp_keys.add(idx), up_key);
                *(tmp_children as *mut *mut KnaMap_TreeNodeBase<*mut ValueNode, Value>).add(idx.wrapping_add(1)) =
                    up_child;
                for i in idx..8 {
                    rt::new_at(tmp_keys.add(i.wrapping_add(1)), *p_keys.add(i));
                    *(tmp_children as *mut *mut KnaMap_TreeNodeBase<*mut ValueNode, Value>).add(i.wrapping_add(2)) =
                        *(&raw mut (*parent).children as *mut *mut KnaMap_TreeNodeBase<*mut ValueNode, Value>)
                            .add(i.wrapping_add(1));
                }
                (*parent).base.num_keys = kMinKeys as u16;
                for i in 0..kMinKeys {
                    Self::SetKey(parent, i, *tmp_keys.add(i));
                    *(&raw mut (*parent).children as *mut *mut KnaMap_TreeNodeBase<*mut ValueNode, Value>).add(i) =
                        *(tmp_children as *mut *mut KnaMap_TreeNodeBase<*mut ValueNode, Value>).add(i);
                }
                (*parent).children[4] = (*tmp_children)[4];
                let right_internal = Self::AllocInternal(this);
                (*right_internal).base.num_keys = kMinKeys as u16;
                for i in 0..kMinKeys {
                    Self::SetKey(right_internal, i, *tmp_keys.add((kMinKeys + 1).wrapping_add(i)));
                    *(&raw mut (*right_internal).children as *mut *mut KnaMap_TreeNodeBase<*mut ValueNode, Value>)
                        .add(i) = *(tmp_children as *mut *mut KnaMap_TreeNodeBase<*mut ValueNode, Value>)
                        .add((kMinKeys + 1).wrapping_add(i));
                }
                (*right_internal).children[4] = (*tmp_children)[9];
                up_key = *tmp_keys.add(kMinKeys);
                up_child = right_internal as *mut KnaMap_TreeNodeBase<*mut ValueNode, Value>;
            }
            d = d.wrapping_sub(1);
        }
        let _cmp = CmpLTImpl_usize_usize(depth.wrapping_add(1), kMaxDepth);
        rt::check!(_cmp, V8_Fatal, c"depth + 1 < kMaxDepth");
        let new_root = Self::AllocInternal(this);
        (*new_root).base.num_keys = 1;
        Self::SetKey(new_root, 0, up_key);
        (*new_root).children[0] = (*this).root_;
        (*new_root).children[1] = up_child;
        (*this).root_ = new_root as *mut KnaMap_TreeNodeBase<*mut ValueNode, Value>;
        pair::<*mut pair<*mut ValueNode, Value>, bool>::__Cr_new_T_T_155_a811d(inserted_ptr, true)
    }

    #[inline]
    pub unsafe fn maglev_AppendOrCoalesceLeaf_SmallVector_LeafNode_ptr_64_ref_LeafNode_ptr_b39fb(
        this: *mut Self,
        out_leaves: *mut base_SmallVector_fb147<*mut KnaMap_LeafNode<*mut ValueNode, Value, 8, N>, 64, 512>,
        mut leaf: *mut KnaMap_LeafNode<*mut ValueNode, Value, 8, N>,
    ) {
        if base_SmallVector_fb147::<*mut KnaMap_LeafNode<*mut ValueNode, Value, 8, N>, 64, 512>::empty(out_leaves) {
            base_SmallVector_fb147::<*mut KnaMap_LeafNode<*mut ValueNode, Value, 8, N>, 64, 512>::push_back(
                out_leaves, leaf,
            );
            return;
        }
        let mut prev =
            *base_SmallVector_fb147::<*mut KnaMap_LeafNode<*mut ValueNode, Value, 8, N>, 64, 512>::back(out_leaves);
        if (*prev).base.num_keys as usize >= kMinKeys && (*leaf).base.num_keys as usize >= kMinKeys {
            base_SmallVector_fb147::<*mut KnaMap_LeafNode<*mut ValueNode, Value, 8, N>, 64, 512>::push_back(
                out_leaves, leaf,
            );
            return;
        }
        if (*prev).base.ref_count > 1 {
            prev = Self::maglev_UnshareLeaf_LeafNode_ptr_d10bd(this, prev);
            *base_SmallVector_fb147::<*mut KnaMap_LeafNode<*mut ValueNode, Value, 8, N>, 64, 512>::back(out_leaves) =
                prev;
        }
        let prev_count = (*prev).base.num_keys as usize;
        let leaf_count = (*leaf).base.num_keys as usize;
        let total = prev_count.wrapping_add(leaf_count);
        let prev_entries = KnaMap_LeafNode::<*mut ValueNode, Value, 8, N>::entries(prev);
        if total <= 8 {
            if (*leaf).base.ref_count == 1 {
                let leaf_entries = KnaMap_LeafNode::<*mut ValueNode, Value, 8, N>::entries(leaf);
                for i in 0..leaf_count {
                    rt::new_at(prev_entries.add(prev_count.wrapping_add(i)), *leaf_entries.add(i));
                }
            } else {
                let leaf_entries =
                    KnaMap_LeafNode::<*mut ValueNode, Value, 8, N>::entries(leaf) as *const pair<*mut ValueNode, Value>;
                for i in 0..leaf_count {
                    rt::new_at(prev_entries.add(prev_count.wrapping_add(i)), *leaf_entries.add(i));
                }
            }
            (*prev).base.num_keys = total as u16;
            Self::maglev_Release_TreeNodeBase_ptr_9e417(this, leaf as *mut KnaMap_TreeNodeBase<*mut ValueNode, Value>);
            return;
        }
        if (*leaf).base.ref_count > 1 {
            leaf = Self::maglev_UnshareLeaf_LeafNode_ptr_d10bd(this, leaf);
        }
        let leaf_entries = KnaMap_LeafNode::<*mut ValueNode, Value, 8, N>::entries(leaf);
        let target_prev = total / 2;
        if prev_count < target_prev {
            let move_count = target_prev.wrapping_sub(prev_count);
            for i in 0..move_count {
                rt::new_at(prev_entries.add(prev_count.wrapping_add(i)), *leaf_entries.add(i));
            }
            for i in 0..leaf_count.wrapping_sub(move_count) {
                pair::<*mut ValueNode, Value>::__Cr_op_assign_T_a1b69(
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
                let dst_idx = i.wrapping_sub(1);
                let src_idx = dst_idx.wrapping_sub(move_count);
                if dst_idx >= leaf_count {
                    rt::new_at(leaf_entries.add(dst_idx), *leaf_entries.add(src_idx));
                } else {
                    pair::<*mut ValueNode, Value>::__Cr_op_assign_T_a1b69(
                        leaf_entries.add(dst_idx),
                        leaf_entries.add(src_idx),
                    );
                }
                i = i.wrapping_sub(1);
            }
            for i in 0..move_count {
                if i >= leaf_count {
                    rt::new_at(leaf_entries.add(i), *prev_entries.add(target_prev.wrapping_add(i)));
                } else {
                    pair::<*mut ValueNode, Value>::__Cr_op_assign_T_a1b69(
                        leaf_entries.add(i),
                        prev_entries.add(target_prev.wrapping_add(i)),
                    );
                }
            }
            (*prev).base.num_keys = target_prev as u16;
            (*leaf).base.num_keys = leaf_count.wrapping_add(move_count) as u16;
        }
        base_SmallVector_fb147::<*mut KnaMap_LeafNode<*mut ValueNode, Value, 8, N>, 64, 512>::push_back(
            out_leaves, leaf,
        );
    }
}

impl maglev_KnaMap_49a03<tuple_ValueNode_ptr_i32> {
    #[inline]
    pub unsafe fn op_assign_KnaMap_0f6e_ref(this: *mut Self, other: *const Self) -> *mut Self {
        if this as *const Self != other {
            Self::AddRef((*other).root_);
            Self::Release(this, (*this).root_);
            (*this).root_ = (*other).root_;
            (*this).pool_ = (*other).pool_;
            (*this).size_ = (*other).size_;
        }
        this
    }

    #[inline]
    pub unsafe fn empty(this: *const Self) -> bool { (*this).size_ == 0 }

    #[inline]
    pub unsafe fn find_const(this: *const Self, k: *const tuple_ValueNode_ptr_i32) -> KnaMap_0f6e_const_iterator {
        Self::FindConstIterator(this, k)
    }

    #[inline]
    pub unsafe fn find(
        this: *mut Self,
        k: *const tuple_ValueNode_ptr_i32,
    ) -> KnaMap_iterator<tuple_ValueNode_ptr_i32, *mut ValueNode> {
        <KnaMap_iterator<tuple_ValueNode_ptr_i32, *mut ValueNode>>::new(Self::FindMutableEntry(this, k))
    }

    #[inline]
    pub unsafe fn op_index(this: *mut Self, k: *const tuple_ValueNode_ptr_i32) -> *mut *mut ValueNode {
        &raw mut (*Self::InsertImpl(this, k).first).second
    }

    #[inline]
    pub unsafe fn try_emplace_ValueNode_ptr_ref(
        this: *mut Self,
        k: *const tuple_ValueNode_ptr_i32,
        args: *const *mut ValueNode,
    ) -> __Cr_pair_iterator_bool_7aaf2 {
        let mut parts = Self::InsertImpl_ValueNode_ptr_ref(this, k, args);
        let ptr = __Cr_get_T_610_8d36b::<*mut pair<tuple_ValueNode_ptr_i32, *mut ValueNode>, bool>(&raw mut parts);
        let inserted = __Cr_get_T_610_04e97::<*mut pair<tuple_ValueNode_ptr_i32, *mut ValueNode>, bool>(&raw mut parts);
        __Cr_pair_iterator_bool_7aaf2::__Cr_new_T_T_155_a811d(
            <KnaMap_iterator<tuple_ValueNode_ptr_i32, *mut ValueNode>>::new(*ptr),
            *inserted,
        )
    }

    #[inline]
    pub unsafe fn emplace(
        this: *mut Self,
        entry: *const pair<tuple_ValueNode_ptr_i32, *mut ValueNode>,
    ) -> __Cr_pair_iterator_bool_7aaf2 {
        let mut parts = Self::InsertImpl_ValueNode_ptr_ref(this, &raw const (*entry).first, &raw const (*entry).second);
        let ptr = __Cr_get_T_610_8d36b::<*mut pair<tuple_ValueNode_ptr_i32, *mut ValueNode>, bool>(&raw mut parts);
        let inserted = __Cr_get_T_610_04e97::<*mut pair<tuple_ValueNode_ptr_i32, *mut ValueNode>, bool>(&raw mut parts);
        __Cr_pair_iterator_bool_7aaf2::__Cr_new_T_T_155_a811d(
            <KnaMap_iterator<tuple_ValueNode_ptr_i32, *mut ValueNode>>::new(*ptr),
            *inserted,
        )
    }

    #[inline]
    pub unsafe fn insert(
        this: *mut Self,
        entry: *const pair<tuple_ValueNode_ptr_i32, *mut ValueNode>,
    ) -> __Cr_pair_iterator_bool_7aaf2 {
        let mut parts = Self::InsertImpl_ValueNode_ptr_ref(this, &raw const (*entry).first, &raw const (*entry).second);
        let ptr = __Cr_get_T_610_8d36b::<*mut pair<tuple_ValueNode_ptr_i32, *mut ValueNode>, bool>(&raw mut parts);
        let inserted = __Cr_get_T_610_04e97::<*mut pair<tuple_ValueNode_ptr_i32, *mut ValueNode>, bool>(&raw mut parts);
        __Cr_pair_iterator_bool_7aaf2::__Cr_new_T_T_155_a811d(
            <KnaMap_iterator<tuple_ValueNode_ptr_i32, *mut ValueNode>>::new(*ptr),
            *inserted,
        )
    }

    #[inline]
    pub unsafe fn erase(this: *mut Self, k: *const tuple_ValueNode_ptr_i32) -> usize {
        if (*this).root_.is_null() {
            return 0;
        }
        rt::local!(path, [KnaMap_0f6e_PathEntry; kMaxDepth]);
        let mut depth: usize = 0;
        let mut curr = (*this).root_;
        while !(*curr).is_leaf {
            let internal = curr as *mut maglev_KnaMap_InternalNode_b717b<tuple_ValueNode_ptr_i32>;
            let idx = Self::FindChildIndex(internal, k);
            *(path as *mut KnaMap_0f6e_PathEntry).add(depth) =
                KnaMap_0f6e_PathEntry { parent: internal, child_idx: idx as u16, _of: std::marker::PhantomData };
            depth = depth.wrapping_add(1);
            curr = *(&raw mut (*internal).children
                as *mut *mut KnaMap_TreeNodeBase<tuple_ValueNode_ptr_i32, *mut ValueNode>)
                .add(idx);
        }
        let mut leaf = curr as *mut KnaMap_LeafNode<tuple_ValueNode_ptr_i32, *mut ValueNode>;
        let pos = Self::LowerBound(leaf, k);
        if pos == (*leaf).base.num_keys as usize
            || !op_eq_ValueNode_ptr_51f4(<KnaMap_LeafNode<tuple_ValueNode_ptr_i32, *mut ValueNode>>::key(leaf, pos), k)
        {
            return 0;
        }
        if depth == 0 || (*leaf).base.num_keys as usize > kMinKeys {
            if depth == 0 && (*leaf).base.num_keys == 1 {
                Self::Release(this, (*this).root_);
                (*this).root_ = std::ptr::null_mut::<KnaMap_TreeNodeBase<tuple_ValueNode_ptr_i32, *mut ValueNode>>();
                (*this).size_ = 0;
                return 1;
            }
            leaf = Self::UnsharePathToLeaf(this, path as *mut KnaMap_0f6e_PathEntry, depth, leaf);
            let entries = <KnaMap_LeafNode<tuple_ValueNode_ptr_i32, *mut ValueNode>>::entries(leaf);
            let count = (*leaf).base.num_keys as usize;
            let mut i = pos;
            while i.wrapping_add(1) < count {
                pair::<tuple_ValueNode_ptr_i32, *mut ValueNode>::op_assign_pair_5aab_ref(
                    entries.add(i),
                    entries.add(i.wrapping_add(1)),
                );
                i = i.wrapping_add(1);
            }
            (*leaf).base.num_keys = count.wrapping_sub(1) as u16;
            (*this).size_ = (*this).size_.wrapping_sub(1);
            return 1;
        }
        Self::maglev_EraseIf_Lambda_Lambda_ref_382_8ffee(
            this,
            &mut KnaMap_erase_Lambda::<tuple_ValueNode_ptr_i32, *mut ValueNode, 8> { k, _of: std::marker::PhantomData },
        )
    }

    #[inline]
    pub unsafe fn MutateValues_Lambda(this: *mut Self, fn_: *mut KnownNodeAspects_ClearAliasedContextSlotsFor_Lambda) {
        if (*this).root_.is_null() {
            return;
        }
        rt::local!(path, [KnaMap_0f6e_PathEntry; kMaxDepth]);
        Self::MutateValuesRec_Lambda(
            this,
            (*this).root_,
            path as *mut KnaMap_0f6e_PathEntry,
            0,
            /* path_unshared= */ true,
            fn_,
        );
    }

    #[inline]
    pub unsafe fn maglev_RemapKeys_Lambda_Lambda_Lambda_ref_Lambda_ref_351_c5307(
        this: *mut Self,
        remap_key: *mut KnownNodeAspects_RemapPropertyAndContextNodes_Lambda_call_Lambda<
            true,
            *mut KnownNodeAspects_RemapLoopHeaderPhis_Lambda,
        >,
        combine: *mut maglev_KnaMap_0f6e_RemapKeys_Lambda_Lambda_374_189aa,
    ) {
        if (*this).root_.is_null() {
            return;
        }
        let mut any_changed = false;
        let mut begin_1 = Self::begin(this);
        let end_1 = Self::end(this);
        while KnaMap_0f6e_const_iterator::op_ne(&raw const begin_1, &raw const end_1) {
            let parts = KnaMap_0f6e_const_iterator::op_deref(&raw const begin_1);
            let k = __Cr_get_T_604_b0417::<tuple_ValueNode_ptr_i32, *mut ValueNode>(parts);
            if !op_eq_ValueNode_ptr_51f4(
                &KnownNodeAspects_RemapPropertyAndContextNodes_Lambda_call_Lambda::<
                    true,
                    *mut KnownNodeAspects_RemapLoopHeaderPhis_Lambda,
                >::maglev_call_tuple_ValueNode_ptr_i32_ref_const_02170(remap_key, k),
                k,
            ) {
                any_changed = true;
                break;
            }
            KnaMap_0f6e_const_iterator::maglev_op_inc_3243d(&raw mut begin_1);
        }
        if !any_changed {
            return;
        }
        let mut remapped = Self::new_Pool_ptr((*this).pool_);
        let _remapped = rt::guard(&raw mut remapped);
        let mut begin_2 = Self::begin(this);
        let end_2 = Self::end(this);
        while KnaMap_0f6e_const_iterator::op_ne(&raw const begin_2, &raw const end_2) {
            let parts_2 = KnaMap_0f6e_const_iterator::op_deref(&raw const begin_2);
            let k = __Cr_get_T_604_b0417::<tuple_ValueNode_ptr_i32, *mut ValueNode>(parts_2);
            let v = __Cr_get_T_604_94f2d::<tuple_ValueNode_ptr_i32, *mut ValueNode>(parts_2);
            let mut parts_3 = Self::try_emplace_ValueNode_ptr_ref(
                &raw mut remapped,
                &KnownNodeAspects_RemapPropertyAndContextNodes_Lambda_call_Lambda::<
                    true,
                    *mut KnownNodeAspects_RemapLoopHeaderPhis_Lambda,
                >::maglev_call_tuple_ValueNode_ptr_i32_ref_const_02170(remap_key, k),
                v,
            );
            let it = __Cr_get_T_610_8d36b::<KnaMap_iterator<tuple_ValueNode_ptr_i32, *mut ValueNode>, bool>(
                &raw mut parts_3,
            );
            let inserted = __Cr_get_T_610_04e97::<KnaMap_iterator<tuple_ValueNode_ptr_i32, *mut ValueNode>, bool>(
                &raw mut parts_3,
            );
            if !*inserted {
                maglev_KnaMap_0f6e_RemapKeys_Lambda_Lambda_374_189aa::call(
                    combine,
                    &raw mut (*(*it).op_arrow()).second,
                    *v,
                );
            }
            KnaMap_0f6e_const_iterator::maglev_op_inc_3243d(&raw mut begin_2);
        }
        Self::op_assign(this, &raw mut remapped);
    }

    #[inline]
    pub unsafe fn maglev_RemapKeys_Lambda_Lambda_Lambda_ref_Lambda_ref_351_38fc8(
        this: *mut Self,
        remap_key: *mut KnownNodeAspects_RemapPropertyAndContextNodes_Lambda_call_Lambda<
            false,
            *mut KnownNodeAspects_UnwrapIdentitiesAndPhisInKeys_Lambda_470,
        >,
        combine: *mut maglev_KnaMap_0f6e_RemapKeys_Lambda_Lambda_374_112c2,
    ) {
        if (*this).root_.is_null() {
            return;
        }
        let mut any_changed = false;
        let mut begin_1 = Self::begin(this);
        let end_1 = Self::end(this);
        while KnaMap_0f6e_const_iterator::op_ne(&raw const begin_1, &raw const end_1) {
            let parts = KnaMap_0f6e_const_iterator::op_deref(&raw const begin_1);
            let k = __Cr_get_T_604_b0417::<tuple_ValueNode_ptr_i32, *mut ValueNode>(parts);
            if !op_eq_ValueNode_ptr_51f4(
                &KnownNodeAspects_RemapPropertyAndContextNodes_Lambda_call_Lambda::<
                    false,
                    *mut KnownNodeAspects_UnwrapIdentitiesAndPhisInKeys_Lambda_470,
                >::maglev_call_tuple_ValueNode_ptr_i32_ref_const_55323(remap_key, k),
                k,
            ) {
                any_changed = true;
                break;
            }
            KnaMap_0f6e_const_iterator::maglev_op_inc_3243d(&raw mut begin_1);
        }
        if !any_changed {
            return;
        }
        let mut remapped = Self::new_Pool_ptr((*this).pool_);
        let _remapped = rt::guard(&raw mut remapped);
        let mut begin_2 = Self::begin(this);
        let end_2 = Self::end(this);
        while KnaMap_0f6e_const_iterator::op_ne(&raw const begin_2, &raw const end_2) {
            let parts_2 = KnaMap_0f6e_const_iterator::op_deref(&raw const begin_2);
            let k = __Cr_get_T_604_b0417::<tuple_ValueNode_ptr_i32, *mut ValueNode>(parts_2);
            let v = __Cr_get_T_604_94f2d::<tuple_ValueNode_ptr_i32, *mut ValueNode>(parts_2);
            let mut parts_3 = Self::try_emplace_ValueNode_ptr_ref(
                &raw mut remapped,
                &KnownNodeAspects_RemapPropertyAndContextNodes_Lambda_call_Lambda::<
                    false,
                    *mut KnownNodeAspects_UnwrapIdentitiesAndPhisInKeys_Lambda_470,
                >::maglev_call_tuple_ValueNode_ptr_i32_ref_const_55323(remap_key, k),
                v,
            );
            let it = __Cr_get_T_610_8d36b::<KnaMap_iterator<tuple_ValueNode_ptr_i32, *mut ValueNode>, bool>(
                &raw mut parts_3,
            );
            let inserted = __Cr_get_T_610_04e97::<KnaMap_iterator<tuple_ValueNode_ptr_i32, *mut ValueNode>, bool>(
                &raw mut parts_3,
            );
            if !*inserted {
                maglev_KnaMap_0f6e_RemapKeys_Lambda_Lambda_374_112c2::call(
                    combine,
                    &raw mut (*(*it).op_arrow()).second,
                    *v,
                );
            }
            KnaMap_0f6e_const_iterator::maglev_op_inc_3243d(&raw mut begin_2);
        }
        Self::op_assign(this, &raw mut remapped);
    }

    #[inline]
    pub unsafe fn maglev_RemapKeys_Lambda_Lambda_ref_372_7a633(
        this: *mut Self,
        remap_key: *mut KnownNodeAspects_RemapPropertyAndContextNodes_Lambda_call_Lambda<
            true,
            *mut KnownNodeAspects_RemapLoopHeaderPhis_Lambda,
        >,
    ) {
        Self::maglev_RemapKeys_Lambda_Lambda_Lambda_ref_Lambda_ref_351_c5307(
            this,
            remap_key,
            &mut maglev_KnaMap_0f6e_RemapKeys_Lambda_Lambda_374_189aa { _empty: 0, _of: std::marker::PhantomData },
        );
    }

    #[inline]
    pub unsafe fn maglev_RemapKeys_Lambda_Lambda_ref_372_aba25(
        this: *mut Self,
        remap_key: *mut KnownNodeAspects_RemapPropertyAndContextNodes_Lambda_call_Lambda<
            false,
            *mut KnownNodeAspects_UnwrapIdentitiesAndPhisInKeys_Lambda_470,
        >,
    ) {
        Self::maglev_RemapKeys_Lambda_Lambda_Lambda_ref_Lambda_ref_351_38fc8(
            this,
            remap_key,
            &mut maglev_KnaMap_0f6e_RemapKeys_Lambda_Lambda_374_112c2 { _empty: 0, _of: std::marker::PhantomData },
        );
    }

    #[inline]
    pub unsafe fn maglev_EraseIf_Lambda_Lambda_ref_382_8ffee(
        this: *mut Self,
        pred: *mut KnaMap_erase_Lambda<tuple_ValueNode_ptr_i32, *mut ValueNode>,
    ) -> usize {
        if (*this).root_.is_null() {
            return 0;
        }
        let process_leaf = maglev_KnaMap_0f6e_EraseIf_Lambda_Lambda_385_1d373 { pred, _of: std::marker::PhantomData };
        if (*(*this).root_).is_leaf {
            let mut leaf = (*this).root_ as *mut KnaMap_LeafNode<tuple_ValueNode_ptr_i32, *mut ValueNode>;
            let old_count = (*leaf).base.num_keys as usize;
            let write_idx = maglev_KnaMap_0f6e_EraseIf_Lambda_Lambda_385_1d373::maglev_call_Lambda_LeafNode_ptr_ref_bool_Lambda_ref_const_385_03b6a(&raw const process_leaf, &raw mut leaf, (*leaf).base.ref_count == 1, &mut maglev_KnaMap_0f6e_EraseIf_Lambda_Lambda_438_157ae { this_: this, _of: std::marker::PhantomData });
            let erased = old_count.wrapping_sub(write_idx);
            if erased == 0 {
                return 0;
            }
            if write_idx == 0 {
                Self::Release(this, (*this).root_);
                (*this).root_ = std::ptr::null_mut::<KnaMap_TreeNodeBase<tuple_ValueNode_ptr_i32, *mut ValueNode>>();
                (*this).size_ = 0;
                return erased;
            }
            (*leaf).base.num_keys = write_idx as u16;
            (*this).size_ = (*this).size_.wrapping_sub(erased as u32);
            return erased;
        }
        rt::local!(old_leaves, base_SmallVector_LeafNode_ptr_64_b908c);
        base_SmallVector_LeafNode_ptr_64_b908c::ctor::<{ base_kInlineSize_092cb }>(old_leaves);
        let _old_leaves = rt::guard(old_leaves);
        Self::CollectLeaves((*this).root_, old_leaves);
        rt::local!(out_leaves, base_SmallVector_LeafNode_ptr_64_b908c);
        base_SmallVector_LeafNode_ptr_64_b908c::ctor::<{ base_kInlineSize_092cb }>(out_leaves);
        let _out_leaves = rt::guard(out_leaves);
        let mut tree_detached = false;
        let mut leaf_idx: usize = 0;
        // Transfers ownership of all leaves from the internal tree to `old_leaves`
        // on the first mutation/erasure: increments each leaf's ref_count before
        // releasing `root_` (which drops the internal nodes' references), so leaves
        // exclusively owned by `*this` end up with `ref_count == 1`.
        let mut ensure_detached = maglev_KnaMap_0f6e_EraseIf_Lambda_Lambda_467_61096 {
            tree_detached: &raw mut tree_detached,
            old_leaves,
            this_: this,
            out_leaves,
            leaf_idx: &raw mut leaf_idx,
            _of: std::marker::PhantomData,
        };
        let old_total_size = (*this).size_ as usize;
        let mut new_total_size: usize = 0;
        while leaf_idx < base_SmallVector_LeafNode_ptr_64_b908c::size(old_leaves) {
            'next: {
                let mut leaf = *base_SmallVector_LeafNode_ptr_64_b908c::op_index(old_leaves, leaf_idx);
                let old_count = (*leaf).base.num_keys as usize;
                let write_idx = maglev_KnaMap_0f6e_EraseIf_Lambda_Lambda_385_1d373::maglev_call_Lambda_LeafNode_ptr_ref_bool_Lambda_ref_const_385_66223(&raw const process_leaf, &raw mut leaf, tree_detached && (*leaf).base.ref_count == 1, &mut maglev_KnaMap_0f6e_EraseIf_Lambda_Lambda_485_3f155 { ensure_detached: &raw mut ensure_detached, this_: this, _of: std::marker::PhantomData });
                if write_idx == 0 {
                    maglev_KnaMap_0f6e_EraseIf_Lambda_Lambda_467_61096::maglev_call_const_25bc1(
                        &raw const ensure_detached,
                    );
                    Self::Release(this, leaf as *mut KnaMap_TreeNodeBase<tuple_ValueNode_ptr_i32, *mut ValueNode>);
                    break 'next;
                }
                if write_idx < old_count {
                    (*leaf).base.num_keys = write_idx as u16;
                }
                new_total_size = new_total_size.wrapping_add(write_idx);
                if tree_detached {
                    Self::maglev_AppendOrCoalesceLeaf_SmallVector_LeafNode_ptr_64_ref_LeafNode_ptr_3321a(
                        this, out_leaves, leaf,
                    );
                }
            }
            leaf_idx = leaf_idx.wrapping_add(1);
        }
        if !tree_detached {
            return 0;
        }
        Self::BuildTreeFromLeaves(this, out_leaves, new_total_size);
        old_total_size.wrapping_sub(new_total_size)
    }

    #[inline]
    pub unsafe fn maglev_EraseIf_Lambda_Lambda_ref_382_05eb1(
        this: *mut Self,
        pred: *mut KnownNodeAspects_RemoveBackedgeNodesIf_Lambda_call_Lambda_558,
    ) -> usize {
        if (*this).root_.is_null() {
            return 0;
        }
        let process_leaf = maglev_KnaMap_0f6e_EraseIf_Lambda_Lambda_385_3cce5 { pred, _of: std::marker::PhantomData };
        if (*(*this).root_).is_leaf {
            let mut leaf = (*this).root_ as *mut KnaMap_LeafNode<tuple_ValueNode_ptr_i32, *mut ValueNode>;
            let old_count = (*leaf).base.num_keys as usize;
            let write_idx = maglev_KnaMap_0f6e_EraseIf_Lambda_Lambda_385_3cce5::maglev_call_Lambda_LeafNode_ptr_ref_bool_Lambda_ref_const_385_91cb1(&raw const process_leaf, &raw mut leaf, (*leaf).base.ref_count == 1, &mut maglev_KnaMap_0f6e_EraseIf_Lambda_Lambda_438_64edd { this_: this, _of: std::marker::PhantomData });
            let erased = old_count.wrapping_sub(write_idx);
            if erased == 0 {
                return 0;
            }
            if write_idx == 0 {
                Self::Release(this, (*this).root_);
                (*this).root_ = std::ptr::null_mut::<KnaMap_TreeNodeBase<tuple_ValueNode_ptr_i32, *mut ValueNode>>();
                (*this).size_ = 0;
                return erased;
            }
            (*leaf).base.num_keys = write_idx as u16;
            (*this).size_ = (*this).size_.wrapping_sub(erased as u32);
            return erased;
        }
        rt::local!(old_leaves, base_SmallVector_LeafNode_ptr_64_b908c);
        base_SmallVector_LeafNode_ptr_64_b908c::ctor::<{ base_kInlineSize_092cb }>(old_leaves);
        let _old_leaves = rt::guard(old_leaves);
        Self::CollectLeaves((*this).root_, old_leaves);
        rt::local!(out_leaves, base_SmallVector_LeafNode_ptr_64_b908c);
        base_SmallVector_LeafNode_ptr_64_b908c::ctor::<{ base_kInlineSize_092cb }>(out_leaves);
        let _out_leaves = rt::guard(out_leaves);
        let mut tree_detached = false;
        let mut leaf_idx: usize = 0;
        // Transfers ownership of all leaves from the internal tree to `old_leaves`
        // on the first mutation/erasure: increments each leaf's ref_count before
        // releasing `root_` (which drops the internal nodes' references), so leaves
        // exclusively owned by `*this` end up with `ref_count == 1`.
        let mut ensure_detached = maglev_KnaMap_0f6e_EraseIf_Lambda_Lambda_467_96925 {
            tree_detached: &raw mut tree_detached,
            old_leaves,
            this_: this,
            out_leaves,
            leaf_idx: &raw mut leaf_idx,
            _of: std::marker::PhantomData,
        };
        let old_total_size = (*this).size_ as usize;
        let mut new_total_size: usize = 0;
        while leaf_idx < base_SmallVector_LeafNode_ptr_64_b908c::size(old_leaves) {
            'next: {
                let mut leaf = *base_SmallVector_LeafNode_ptr_64_b908c::op_index(old_leaves, leaf_idx);
                let old_count = (*leaf).base.num_keys as usize;
                let write_idx = maglev_KnaMap_0f6e_EraseIf_Lambda_Lambda_385_3cce5::maglev_call_Lambda_LeafNode_ptr_ref_bool_Lambda_ref_const_385_97214(&raw const process_leaf, &raw mut leaf, tree_detached && (*leaf).base.ref_count == 1, &mut maglev_KnaMap_0f6e_EraseIf_Lambda_Lambda_485_0178b { ensure_detached: &raw mut ensure_detached, this_: this, _of: std::marker::PhantomData });
                if write_idx == 0 {
                    maglev_KnaMap_0f6e_EraseIf_Lambda_Lambda_467_96925::maglev_call_const_25bc1(
                        &raw const ensure_detached,
                    );
                    Self::Release(this, leaf as *mut KnaMap_TreeNodeBase<tuple_ValueNode_ptr_i32, *mut ValueNode>);
                    break 'next;
                }
                if write_idx < old_count {
                    (*leaf).base.num_keys = write_idx as u16;
                }
                new_total_size = new_total_size.wrapping_add(write_idx);
                if tree_detached {
                    Self::maglev_AppendOrCoalesceLeaf_SmallVector_LeafNode_ptr_64_ref_LeafNode_ptr_3321a(
                        this, out_leaves, leaf,
                    );
                }
            }
            leaf_idx = leaf_idx.wrapping_add(1);
        }
        if !tree_detached {
            return 0;
        }
        Self::BuildTreeFromLeaves(this, out_leaves, new_total_size);
        old_total_size.wrapping_sub(new_total_size)
    }

    #[inline]
    pub unsafe fn maglev_DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_KnaMap_0f6e_ref_Lambda_ref_NeverKeepLhsOnly_ref_4b5e9(
        this: *mut Self,
        rhs: *const Self,
        merge: *mut KnownNodeAspects_MergeForLoop_Lambda_407,
        keep_lhs_only: *mut NeverKeepLhsOnly,
    ) {
        if (*this).root_.is_null() {
            return;
        }
        if (*rhs).root_.is_null() {
            Self::clear(this);
            return;
        }
        if Self::IsSharedWith(this, rhs)
            && Self::CanSkipSharedRange::<KnaMap_0f6e_const_iterator, *mut KnownNodeAspects_MergeForLoop_Lambda_407>(
                Self::begin(this),
                Self::end(this),
                merge,
            )
        {
            return;
        }
        let mut rhs_it = Self::begin(rhs);
        let mut rhs_end = Self::end(rhs);
        let mut eval_entry = maglev_KnaMap_0f6e_DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_Lambda_551_e0f1d {
            merge,
            _of: std::marker::PhantomData,
        };
        let process_leaf = maglev_KnaMap_0f6e_DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_Lambda_567_698cd {
            rhs_it: &raw mut rhs_it,
            rhs_end: &raw mut rhs_end,
            eval_entry: &raw mut eval_entry,
            keep_lhs_only,
            _of: std::marker::PhantomData,
        };
        if (*(*this).root_).is_leaf {
            let mut leaf = (*this).root_ as *mut KnaMap_LeafNode<tuple_ValueNode_ptr_i32, *mut ValueNode>;
            let old_count = (*leaf).base.num_keys as usize;
            let write_idx = maglev_KnaMap_0f6e_DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_Lambda_567_698cd::maglev_call_Lambda_LeafNode_ptr_ref_bool_Lambda_ref_const_567_55017(&raw const process_leaf, &raw mut leaf, (*leaf).base.ref_count == 1, &mut maglev_KnaMap_0f6e_DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_Lambda_638_fc358 { this_: this, _of: std::marker::PhantomData });
            if write_idx == old_count {
                return;
            }
            if write_idx == 0 {
                Self::Release(this, (*this).root_);
                (*this).root_ = std::ptr::null_mut::<KnaMap_TreeNodeBase<tuple_ValueNode_ptr_i32, *mut ValueNode>>();
                (*this).size_ = 0;
                return;
            }
            (*leaf).base.num_keys = write_idx as u16;
            (*this).size_ = write_idx as u32;
            return;
        }
        rt::local!(old_leaves, base_SmallVector_LeafNode_ptr_64_b908c);
        base_SmallVector_LeafNode_ptr_64_b908c::ctor::<{ base_kInlineSize_092cb }>(old_leaves);
        let _old_leaves = rt::guard(old_leaves);
        Self::CollectLeaves((*this).root_, old_leaves);
        rt::local!(out_leaves, base_SmallVector_LeafNode_ptr_64_b908c);
        base_SmallVector_LeafNode_ptr_64_b908c::ctor::<{ base_kInlineSize_092cb }>(out_leaves);
        let _out_leaves = rt::guard(out_leaves);
        let mut tree_detached = false;
        let mut leaf_idx: usize = 0;
        let mut ensure_detached = maglev_KnaMap_0f6e_DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_Lambda_662_2a2c1 {
            tree_detached: &raw mut tree_detached,
            old_leaves,
            this_: this,
            out_leaves,
            leaf_idx: &raw mut leaf_idx,
            _of: std::marker::PhantomData,
        };
        let mut new_total_size: usize = 0;
        while leaf_idx < base_SmallVector_LeafNode_ptr_64_b908c::size(old_leaves) {
            'next: {
                let mut leaf = *base_SmallVector_LeafNode_ptr_64_b908c::op_index(old_leaves, leaf_idx);
                let old_count = (*leaf).base.num_keys as usize;
                let first_k = <KnaMap_LeafNode<tuple_ValueNode_ptr_i32, *mut ValueNode>>::key(leaf, 0);
                while KnaMap_0f6e_const_iterator::op_ne(&raw const rhs_it, &raw const rhs_end)
                    && __Cr_op_lt_strong_ordering__CmpUnspecifiedParam_a8185(
                        op_cmp_ValueNode_ptr_3f89(
                            &raw const (*KnaMap_0f6e_const_iterator::op_arrow(&raw const rhs_it)).first,
                            first_k,
                        ),
                        _CmpUnspecifiedParam { _empty: 0 },
                    )
                {
                    KnaMap_0f6e_const_iterator::maglev_op_inc_3243d(&raw mut rhs_it);
                }
                if KnaMap_0f6e_const_iterator::op_ne(&raw const rhs_it, &raw const rhs_end)
                    && KnaMap_0f6e_const_iterator::CurrentLeaf(&raw const rhs_it)
                        == leaf as *const KnaMap_LeafNode<tuple_ValueNode_ptr_i32, *mut ValueNode>
                    && Self::CanSkipSharedRange::<
                        *mut pair<tuple_ValueNode_ptr_i32, *mut ValueNode>,
                        *mut KnownNodeAspects_MergeForLoop_Lambda_407,
                    >(
                        <KnaMap_LeafNode<tuple_ValueNode_ptr_i32, *mut ValueNode>>::entries(leaf),
                        <KnaMap_LeafNode<tuple_ValueNode_ptr_i32, *mut ValueNode>>::entries(leaf).add(old_count),
                        merge,
                    )
                {
                    KnaMap_0f6e_const_iterator::maglev_SkipCurrentLeaf_88027(&raw mut rhs_it);
                    new_total_size = new_total_size.wrapping_add(old_count);
                    if tree_detached {
                        Self::maglev_AppendOrCoalesceLeaf_SmallVector_LeafNode_ptr_64_ref_LeafNode_ptr_3321a(
                            this, out_leaves, leaf,
                        );
                    }
                    break 'next;
                }
                let write_idx = maglev_KnaMap_0f6e_DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_Lambda_567_698cd::maglev_call_Lambda_LeafNode_ptr_ref_bool_Lambda_ref_const_567_ae55c(&raw const process_leaf, &raw mut leaf, tree_detached && (*leaf).base.ref_count == 1, &mut maglev_KnaMap_0f6e_DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_Lambda_694_f07af { ensure_detached: &raw mut ensure_detached, this_: this, _of: std::marker::PhantomData });
                if write_idx == 0 {
                    maglev_KnaMap_0f6e_DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_Lambda_662_2a2c1::maglev_call_const_96335(&raw const ensure_detached);
                    Self::Release(this, leaf as *mut KnaMap_TreeNodeBase<tuple_ValueNode_ptr_i32, *mut ValueNode>);
                    break 'next;
                }
                if write_idx < old_count {
                    (*leaf).base.num_keys = write_idx as u16;
                }
                new_total_size = new_total_size.wrapping_add(write_idx);
                if tree_detached {
                    Self::maglev_AppendOrCoalesceLeaf_SmallVector_LeafNode_ptr_64_ref_LeafNode_ptr_3321a(
                        this, out_leaves, leaf,
                    );
                }
            }
            leaf_idx = leaf_idx.wrapping_add(1);
        }
        if !tree_detached {
            return;
        }
        Self::BuildTreeFromLeaves(this, out_leaves, new_total_size);
    }

    #[inline]
    pub unsafe fn maglev_DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_KnaMap_0f6e_ref_Lambda_ref_NeverKeepLhsOnly_ref_b91e0(
        this: *mut Self,
        rhs: *const Self,
        merge: *mut KnownNodeAspects_MergeForLoop_Lambda_431,
        keep_lhs_only: *mut NeverKeepLhsOnly,
    ) {
        if (*this).root_.is_null() {
            return;
        }
        if (*rhs).root_.is_null() {
            Self::clear(this);
            return;
        }
        if Self::IsSharedWith(this, rhs)
            && Self::CanSkipSharedRange::<KnaMap_0f6e_const_iterator, *mut KnownNodeAspects_MergeForLoop_Lambda_431>(
                Self::begin(this),
                Self::end(this),
                merge,
            )
        {
            return;
        }
        let mut rhs_it = Self::begin(rhs);
        let mut rhs_end = Self::end(rhs);
        let mut eval_entry = maglev_KnaMap_0f6e_DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_Lambda_551_4839e {
            merge,
            _of: std::marker::PhantomData,
        };
        let process_leaf = maglev_KnaMap_0f6e_DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_Lambda_567_851b4 {
            rhs_it: &raw mut rhs_it,
            rhs_end: &raw mut rhs_end,
            eval_entry: &raw mut eval_entry,
            keep_lhs_only,
            _of: std::marker::PhantomData,
        };
        if (*(*this).root_).is_leaf {
            let mut leaf = (*this).root_ as *mut KnaMap_LeafNode<tuple_ValueNode_ptr_i32, *mut ValueNode>;
            let old_count = (*leaf).base.num_keys as usize;
            let write_idx = maglev_KnaMap_0f6e_DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_Lambda_567_851b4::maglev_call_Lambda_LeafNode_ptr_ref_bool_Lambda_ref_const_567_58636(&raw const process_leaf, &raw mut leaf, (*leaf).base.ref_count == 1, &mut maglev_KnaMap_0f6e_DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_Lambda_638_32bfe { this_: this, _of: std::marker::PhantomData });
            if write_idx == old_count {
                return;
            }
            if write_idx == 0 {
                Self::Release(this, (*this).root_);
                (*this).root_ = std::ptr::null_mut::<KnaMap_TreeNodeBase<tuple_ValueNode_ptr_i32, *mut ValueNode>>();
                (*this).size_ = 0;
                return;
            }
            (*leaf).base.num_keys = write_idx as u16;
            (*this).size_ = write_idx as u32;
            return;
        }
        rt::local!(old_leaves, base_SmallVector_LeafNode_ptr_64_b908c);
        base_SmallVector_LeafNode_ptr_64_b908c::ctor::<{ base_kInlineSize_092cb }>(old_leaves);
        let _old_leaves = rt::guard(old_leaves);
        Self::CollectLeaves((*this).root_, old_leaves);
        rt::local!(out_leaves, base_SmallVector_LeafNode_ptr_64_b908c);
        base_SmallVector_LeafNode_ptr_64_b908c::ctor::<{ base_kInlineSize_092cb }>(out_leaves);
        let _out_leaves = rt::guard(out_leaves);
        let mut tree_detached = false;
        let mut leaf_idx: usize = 0;
        let mut ensure_detached = maglev_KnaMap_0f6e_DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_Lambda_662_f92ea {
            tree_detached: &raw mut tree_detached,
            old_leaves,
            this_: this,
            out_leaves,
            leaf_idx: &raw mut leaf_idx,
            _of: std::marker::PhantomData,
        };
        let mut new_total_size: usize = 0;
        while leaf_idx < base_SmallVector_LeafNode_ptr_64_b908c::size(old_leaves) {
            'next: {
                let mut leaf = *base_SmallVector_LeafNode_ptr_64_b908c::op_index(old_leaves, leaf_idx);
                let old_count = (*leaf).base.num_keys as usize;
                let first_k = <KnaMap_LeafNode<tuple_ValueNode_ptr_i32, *mut ValueNode>>::key(leaf, 0);
                while KnaMap_0f6e_const_iterator::op_ne(&raw const rhs_it, &raw const rhs_end)
                    && __Cr_op_lt_strong_ordering__CmpUnspecifiedParam_a8185(
                        op_cmp_ValueNode_ptr_3f89(
                            &raw const (*KnaMap_0f6e_const_iterator::op_arrow(&raw const rhs_it)).first,
                            first_k,
                        ),
                        _CmpUnspecifiedParam { _empty: 0 },
                    )
                {
                    KnaMap_0f6e_const_iterator::maglev_op_inc_3243d(&raw mut rhs_it);
                }
                if KnaMap_0f6e_const_iterator::op_ne(&raw const rhs_it, &raw const rhs_end)
                    && KnaMap_0f6e_const_iterator::CurrentLeaf(&raw const rhs_it)
                        == leaf as *const KnaMap_LeafNode<tuple_ValueNode_ptr_i32, *mut ValueNode>
                    && Self::CanSkipSharedRange::<
                        *mut pair<tuple_ValueNode_ptr_i32, *mut ValueNode>,
                        *mut KnownNodeAspects_MergeForLoop_Lambda_431,
                    >(
                        <KnaMap_LeafNode<tuple_ValueNode_ptr_i32, *mut ValueNode>>::entries(leaf),
                        <KnaMap_LeafNode<tuple_ValueNode_ptr_i32, *mut ValueNode>>::entries(leaf).add(old_count),
                        merge,
                    )
                {
                    KnaMap_0f6e_const_iterator::maglev_SkipCurrentLeaf_88027(&raw mut rhs_it);
                    new_total_size = new_total_size.wrapping_add(old_count);
                    if tree_detached {
                        Self::maglev_AppendOrCoalesceLeaf_SmallVector_LeafNode_ptr_64_ref_LeafNode_ptr_3321a(
                            this, out_leaves, leaf,
                        );
                    }
                    break 'next;
                }
                let write_idx = maglev_KnaMap_0f6e_DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_Lambda_567_851b4::maglev_call_Lambda_LeafNode_ptr_ref_bool_Lambda_ref_const_567_154c7(&raw const process_leaf, &raw mut leaf, tree_detached && (*leaf).base.ref_count == 1, &mut maglev_KnaMap_0f6e_DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_Lambda_694_4e87c { ensure_detached: &raw mut ensure_detached, this_: this, _of: std::marker::PhantomData });
                if write_idx == 0 {
                    maglev_KnaMap_0f6e_DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_Lambda_662_f92ea::maglev_call_const_96335(&raw const ensure_detached);
                    Self::Release(this, leaf as *mut KnaMap_TreeNodeBase<tuple_ValueNode_ptr_i32, *mut ValueNode>);
                    break 'next;
                }
                if write_idx < old_count {
                    (*leaf).base.num_keys = write_idx as u16;
                }
                new_total_size = new_total_size.wrapping_add(write_idx);
                if tree_detached {
                    Self::maglev_AppendOrCoalesceLeaf_SmallVector_LeafNode_ptr_64_ref_LeafNode_ptr_3321a(
                        this, out_leaves, leaf,
                    );
                }
            }
            leaf_idx = leaf_idx.wrapping_add(1);
        }
        if !tree_detached {
            return;
        }
        Self::BuildTreeFromLeaves(this, out_leaves, new_total_size);
    }

    #[inline]
    pub unsafe fn DestructivelyMergeWith_DefaultMergeFunc_99da(
        this: *mut Self,
        rhs: *const Self,
        merge: *mut DefaultMergeFunc,
        keep_lhs_only: *mut NeverKeepLhsOnly,
    ) {
        if (*this).root_.is_null() {
            return;
        }
        if (*rhs).root_.is_null() {
            Self::clear(this);
            return;
        }
        if Self::IsSharedWith(this, rhs)
            && Self::CanSkipSharedRange::<KnaMap_0f6e_const_iterator, DefaultMergeFunc>(
                Self::begin(this),
                Self::end(this),
                *merge,
            )
        {
            return;
        }
        let mut rhs_it = Self::begin(rhs);
        let mut rhs_end = Self::end(rhs);
        let mut eval_entry = KnaMap_0f6e_DestructivelyMergeWith_DefaultMergeFunc_99da_Lambda_551 {
            merge,
            _of: std::marker::PhantomData,
        };
        let process_leaf = KnaMap_0f6e_DestructivelyMergeWith_DefaultMergeFunc_99da_Lambda_567 {
            rhs_it: &raw mut rhs_it,
            rhs_end: &raw mut rhs_end,
            eval_entry: &raw mut eval_entry,
            keep_lhs_only,
            _of: std::marker::PhantomData,
        };
        if (*(*this).root_).is_leaf {
            let mut leaf = (*this).root_ as *mut KnaMap_LeafNode<tuple_ValueNode_ptr_i32, *mut ValueNode>;
            let old_count = (*leaf).base.num_keys as usize;
            let write_idx = KnaMap_0f6e_DestructivelyMergeWith_DefaultMergeFunc_99da_Lambda_567::maglev_call_Lambda_LeafNode_ptr_ref_bool_Lambda_ref_const_567_0f0aa(&raw const process_leaf, &raw mut leaf, (*leaf).base.ref_count == 1, &mut KnaMap_0f6e_DestructivelyMergeWith_DefaultMergeFunc_99da_Lambda_638 { this_: this, _of: std::marker::PhantomData });
            if write_idx == old_count {
                return;
            }
            if write_idx == 0 {
                Self::Release(this, (*this).root_);
                (*this).root_ = std::ptr::null_mut::<KnaMap_TreeNodeBase<tuple_ValueNode_ptr_i32, *mut ValueNode>>();
                (*this).size_ = 0;
                return;
            }
            (*leaf).base.num_keys = write_idx as u16;
            (*this).size_ = write_idx as u32;
            return;
        }
        rt::local!(old_leaves, base_SmallVector_LeafNode_ptr_64_b908c);
        base_SmallVector_LeafNode_ptr_64_b908c::ctor::<{ base_kInlineSize_092cb }>(old_leaves);
        let _old_leaves = rt::guard(old_leaves);
        Self::CollectLeaves((*this).root_, old_leaves);
        rt::local!(out_leaves, base_SmallVector_LeafNode_ptr_64_b908c);
        base_SmallVector_LeafNode_ptr_64_b908c::ctor::<{ base_kInlineSize_092cb }>(out_leaves);
        let _out_leaves = rt::guard(out_leaves);
        let mut tree_detached = false;
        let mut leaf_idx: usize = 0;
        let mut ensure_detached = KnaMap_0f6e_DestructivelyMergeWith_DefaultMergeFunc_99da_Lambda_662 {
            tree_detached: &raw mut tree_detached,
            old_leaves,
            this_: this,
            out_leaves,
            leaf_idx: &raw mut leaf_idx,
            _of: std::marker::PhantomData,
        };
        let mut new_total_size: usize = 0;
        while leaf_idx < base_SmallVector_LeafNode_ptr_64_b908c::size(old_leaves) {
            'next: {
                let mut leaf = *base_SmallVector_LeafNode_ptr_64_b908c::op_index(old_leaves, leaf_idx);
                let old_count = (*leaf).base.num_keys as usize;
                let first_k = <KnaMap_LeafNode<tuple_ValueNode_ptr_i32, *mut ValueNode>>::key(leaf, 0);
                while KnaMap_0f6e_const_iterator::op_ne(&raw const rhs_it, &raw const rhs_end)
                    && __Cr_op_lt_strong_ordering__CmpUnspecifiedParam_a8185(
                        op_cmp_ValueNode_ptr_3f89(
                            &raw const (*KnaMap_0f6e_const_iterator::op_arrow(&raw const rhs_it)).first,
                            first_k,
                        ),
                        _CmpUnspecifiedParam { _empty: 0 },
                    )
                {
                    KnaMap_0f6e_const_iterator::maglev_op_inc_3243d(&raw mut rhs_it);
                }
                if KnaMap_0f6e_const_iterator::op_ne(&raw const rhs_it, &raw const rhs_end)
                    && KnaMap_0f6e_const_iterator::CurrentLeaf(&raw const rhs_it)
                        == leaf as *const KnaMap_LeafNode<tuple_ValueNode_ptr_i32, *mut ValueNode>
                    && Self::CanSkipSharedRange::<*mut pair<tuple_ValueNode_ptr_i32, *mut ValueNode>, DefaultMergeFunc>(
                        <KnaMap_LeafNode<tuple_ValueNode_ptr_i32, *mut ValueNode>>::entries(leaf),
                        <KnaMap_LeafNode<tuple_ValueNode_ptr_i32, *mut ValueNode>>::entries(leaf).add(old_count),
                        *merge,
                    )
                {
                    KnaMap_0f6e_const_iterator::maglev_SkipCurrentLeaf_88027(&raw mut rhs_it);
                    new_total_size = new_total_size.wrapping_add(old_count);
                    if tree_detached {
                        Self::maglev_AppendOrCoalesceLeaf_SmallVector_LeafNode_ptr_64_ref_LeafNode_ptr_3321a(
                            this, out_leaves, leaf,
                        );
                    }
                    break 'next;
                }
                let write_idx = KnaMap_0f6e_DestructivelyMergeWith_DefaultMergeFunc_99da_Lambda_567::maglev_call_Lambda_LeafNode_ptr_ref_bool_Lambda_ref_const_567_721d7(&raw const process_leaf, &raw mut leaf, tree_detached && (*leaf).base.ref_count == 1, &mut KnaMap_0f6e_DestructivelyMergeWith_DefaultMergeFunc_99da_Lambda_694 { ensure_detached: &raw mut ensure_detached, this_: this, _of: std::marker::PhantomData });
                if write_idx == 0 {
                    KnaMap_0f6e_DestructivelyMergeWith_DefaultMergeFunc_99da_Lambda_662::maglev_call_const_96335(
                        &raw const ensure_detached,
                    );
                    Self::Release(this, leaf as *mut KnaMap_TreeNodeBase<tuple_ValueNode_ptr_i32, *mut ValueNode>);
                    break 'next;
                }
                if write_idx < old_count {
                    (*leaf).base.num_keys = write_idx as u16;
                }
                new_total_size = new_total_size.wrapping_add(write_idx);
                if tree_detached {
                    Self::maglev_AppendOrCoalesceLeaf_SmallVector_LeafNode_ptr_64_ref_LeafNode_ptr_3321a(
                        this, out_leaves, leaf,
                    );
                }
            }
            leaf_idx = leaf_idx.wrapping_add(1);
        }
        if !tree_detached {
            return;
        }
        Self::BuildTreeFromLeaves(this, out_leaves, new_total_size);
    }

    #[inline]
    pub unsafe fn Includes_fn_Lambda(
        this: *const Self,
        bs: *const Self,
        compare: Option<unsafe fn(*mut ValueNode, *mut ValueNode) -> bool>,
        is_empty: MaybeNullAspectIncludes_20ac_Lambda,
    ) -> bool {
        if Self::IsSharedWith(this, bs) {
            return true;
        }
        let mut a = Self::begin(this);
        let mut b = Self::begin(bs);
        while KnaMap_0f6e_const_iterator::op_ne(&raw const a, &Self::end(this)) {
            if KnaMap_0f6e_const_iterator::op_ne(&raw const b, &Self::end(bs))
                && KnaMap_0f6e_const_iterator::CurrentLeaf(&raw const a)
                    == KnaMap_0f6e_const_iterator::CurrentLeaf(&raw const b)
                && KnaMap_0f6e_const_iterator::CurrentIndex(&raw const a)
                    == KnaMap_0f6e_const_iterator::CurrentIndex(&raw const b)
            {
                KnaMap_0f6e_const_iterator::maglev_SkipCurrentLeaf_88027(&raw mut a);
                KnaMap_0f6e_const_iterator::maglev_SkipCurrentLeaf_88027(&raw mut b);
                continue;
            }
            if MaybeNullAspectIncludes_20ac_Lambda::call_ValueNode_ptr(
                &raw const is_empty,
                (*KnaMap_0f6e_const_iterator::op_arrow(&raw const a)).second,
            ) {
                KnaMap_0f6e_const_iterator::maglev_op_inc_3243d(&raw mut a);
                continue;
            }
            if KnaMap_0f6e_const_iterator::op_eq(&raw const b, &Self::end(bs)) {
                return false;
            }
            while __Cr_op_lt_strong_ordering__CmpUnspecifiedParam_a8185(
                op_cmp_ValueNode_ptr_3f89(
                    &raw const (*KnaMap_0f6e_const_iterator::op_arrow(&raw const b)).first,
                    &raw const (*KnaMap_0f6e_const_iterator::op_arrow(&raw const a)).first,
                ),
                _CmpUnspecifiedParam { _empty: 0 },
            ) {
                KnaMap_0f6e_const_iterator::maglev_op_inc_3243d(&raw mut b);
                if KnaMap_0f6e_const_iterator::op_eq(&raw const b, &Self::end(bs)) {
                    return false;
                }
            }
            if !op_eq_ValueNode_ptr_51f4(
                &raw const (*KnaMap_0f6e_const_iterator::op_arrow(&raw const a)).first,
                &raw const (*KnaMap_0f6e_const_iterator::op_arrow(&raw const b)).first,
            ) {
                return false;
            }
            if !rt::known(compare)(
                (*KnaMap_0f6e_const_iterator::op_arrow(&raw const a)).second,
                (*KnaMap_0f6e_const_iterator::op_arrow(&raw const b)).second,
            ) {
                return false;
            }
            KnaMap_0f6e_const_iterator::maglev_op_inc_3243d(&raw mut a);
            KnaMap_0f6e_const_iterator::maglev_op_inc_3243d(&raw mut b);
        }
        true
    }

    #[inline]
    pub unsafe fn FindChildIndex(
        node: *const maglev_KnaMap_InternalNode_b717b<tuple_ValueNode_ptr_i32>,
        k: *const tuple_ValueNode_ptr_i32,
    ) -> usize {
        let mut i: usize = 0;
        let count = (*node).base.num_keys as usize;
        let keys = maglev_KnaMap_InternalNode_b717b::<tuple_ValueNode_ptr_i32>::keys_const(node);
        while i < count
            && !__Cr_op_lt_strong_ordering__CmpUnspecifiedParam_a8185(
                op_cmp_ValueNode_ptr_3f89(k, keys.add(i)),
                _CmpUnspecifiedParam { _empty: 0 },
            )
        {
            i = i.wrapping_add(1);
        }
        i
    }

    #[inline]
    pub unsafe fn LowerBound(
        leaf: *const KnaMap_LeafNode<tuple_ValueNode_ptr_i32, *mut ValueNode>,
        k: *const tuple_ValueNode_ptr_i32,
    ) -> usize {
        let mut i: usize = 0;
        let count = (*leaf).base.num_keys as usize;
        let entries = <KnaMap_LeafNode<tuple_ValueNode_ptr_i32, *mut ValueNode>>::entries_const(leaf);
        while i < count
            && __Cr_op_lt_strong_ordering__CmpUnspecifiedParam_a8185(
                op_cmp_ValueNode_ptr_3f89(&raw const (*entries.add(i)).first, k),
                _CmpUnspecifiedParam { _empty: 0 },
            )
        {
            i = i.wrapping_add(1);
        }
        i
    }

    #[inline]
    pub unsafe fn FindConstIterator(
        this: *const Self,
        k: *const tuple_ValueNode_ptr_i32,
    ) -> KnaMap_0f6e_const_iterator {
        if (*this).root_.is_null() {
            return {
                rt::local!(v_1, KnaMap_0f6e_const_iterator);
                KnaMap_0f6e_const_iterator::ctor(v_1);
                *v_1
            };
        }
        let mut curr = (*this).root_ as *const KnaMap_TreeNodeBase<tuple_ValueNode_ptr_i32, *mut ValueNode>;
        while !(*curr).is_leaf {
            let internal = curr as *const maglev_KnaMap_InternalNode_b717b<tuple_ValueNode_ptr_i32>;
            curr = *(&raw const (*internal).children
                as *const *mut KnaMap_TreeNodeBase<tuple_ValueNode_ptr_i32, *mut ValueNode>)
                .add(Self::FindChildIndex(internal, k));
        }
        let leaf = curr as *const KnaMap_LeafNode<tuple_ValueNode_ptr_i32, *mut ValueNode>;
        let pos = Self::LowerBound(leaf, k);
        if pos < (*leaf).base.num_keys as usize
            && op_eq_ValueNode_ptr_51f4(<KnaMap_LeafNode<tuple_ValueNode_ptr_i32, *mut ValueNode>>::key(leaf, pos), k)
        {
            return {
                rt::local!(v_2, KnaMap_0f6e_const_iterator);
                KnaMap_0f6e_const_iterator::ctor_LeafNode_ptr(v_2, leaf, pos as u16);
                *v_2
            };
        }
        {
            rt::local!(v_3, KnaMap_0f6e_const_iterator);
            KnaMap_0f6e_const_iterator::ctor(v_3);
            *v_3
        }
    }

    #[inline]
    pub unsafe fn FindMutableEntry(
        this: *mut Self,
        k: *const tuple_ValueNode_ptr_i32,
    ) -> *mut pair<tuple_ValueNode_ptr_i32, *mut ValueNode> {
        if (*this).root_.is_null() {
            return std::ptr::null_mut::<pair<tuple_ValueNode_ptr_i32, *mut ValueNode>>();
        }
        rt::local!(path, [KnaMap_0f6e_PathEntry; kMaxDepth]);
        let mut depth: usize = 0;
        let mut curr = (*this).root_;
        while !(*curr).is_leaf {
            let internal = curr as *mut maglev_KnaMap_InternalNode_b717b<tuple_ValueNode_ptr_i32>;
            let idx = Self::FindChildIndex(internal, k);
            *(path as *mut KnaMap_0f6e_PathEntry).add(depth) =
                KnaMap_0f6e_PathEntry { parent: internal, child_idx: idx as u16, _of: std::marker::PhantomData };
            depth = depth.wrapping_add(1);
            curr = *(&raw mut (*internal).children
                as *mut *mut KnaMap_TreeNodeBase<tuple_ValueNode_ptr_i32, *mut ValueNode>)
                .add(idx);
        }
        let mut leaf = curr as *mut KnaMap_LeafNode<tuple_ValueNode_ptr_i32, *mut ValueNode>;
        let pos = Self::LowerBound(leaf, k);
        if pos == (*leaf).base.num_keys as usize
            || !op_eq_ValueNode_ptr_51f4(<KnaMap_LeafNode<tuple_ValueNode_ptr_i32, *mut ValueNode>>::key(leaf, pos), k)
        {
            return std::ptr::null_mut::<pair<tuple_ValueNode_ptr_i32, *mut ValueNode>>();
        }
        leaf = Self::UnsharePathToLeaf(this, path as *mut KnaMap_0f6e_PathEntry, depth, leaf);
        <KnaMap_LeafNode<tuple_ValueNode_ptr_i32, *mut ValueNode>>::entries(leaf).add(pos)
    }

    #[inline]
    pub unsafe fn InsertIntoNonFullLeaf(
        leaf: *mut KnaMap_LeafNode<tuple_ValueNode_ptr_i32, *mut ValueNode>,
        pos: usize,
        k: *const tuple_ValueNode_ptr_i32,
    ) -> *mut pair<tuple_ValueNode_ptr_i32, *mut ValueNode> {
        let entries = <KnaMap_LeafNode<tuple_ValueNode_ptr_i32, *mut ValueNode>>::entries(leaf);
        let count = (*leaf).base.num_keys as usize;
        if pos < count {
            rt::new_at(entries.add(count), *entries.add(count.wrapping_sub(1)));
            let mut i = count.wrapping_sub(1);
            while i > pos {
                pair::<tuple_ValueNode_ptr_i32, *mut ValueNode>::op_assign_pair_5aab_ref(
                    entries.add(i),
                    entries.add(i.wrapping_sub(1)),
                );
                i = i.wrapping_sub(1);
            }
        }
        let res = rt::new_at(
            entries.add(pos),
            pair::<tuple_ValueNode_ptr_i32, *mut ValueNode>::__Cr_new_piecewise_construct_t_T_tuple_213_159f7(
                piecewise_construct,
                __Cr_forward_as_tuple_T_1154_3845f::<*const tuple_ValueNode_ptr_i32>(k),
                forward_as_tuple(),
            ),
        );
        (*leaf).base.num_keys = count.wrapping_add(1) as u16;
        res
    }

    #[inline]
    pub unsafe fn InsertIntoNonFullLeaf_ValueNode_ptr_ref(
        leaf: *mut KnaMap_LeafNode<tuple_ValueNode_ptr_i32, *mut ValueNode>,
        pos: usize,
        k: *const tuple_ValueNode_ptr_i32,
        args: *const *mut ValueNode,
    ) -> *mut pair<tuple_ValueNode_ptr_i32, *mut ValueNode> {
        let entries = <KnaMap_LeafNode<tuple_ValueNode_ptr_i32, *mut ValueNode>>::entries(leaf);
        let count = (*leaf).base.num_keys as usize;
        if pos < count {
            rt::new_at(entries.add(count), *entries.add(count.wrapping_sub(1)));
            let mut i = count.wrapping_sub(1);
            while i > pos {
                pair::<tuple_ValueNode_ptr_i32, *mut ValueNode>::op_assign_pair_5aab_ref(
                    entries.add(i),
                    entries.add(i.wrapping_sub(1)),
                );
                i = i.wrapping_sub(1);
            }
        }
        let res = rt::new_at(
            entries.add(pos),
            pair::<tuple_ValueNode_ptr_i32, *mut ValueNode>::__Cr_new_piecewise_construct_t_T_T_213_e139f(
                piecewise_construct,
                __Cr_forward_as_tuple_T_1154_3845f::<*const tuple_ValueNode_ptr_i32>(k),
                __Cr_forward_as_tuple_T_1154_3845f::<*const *mut ValueNode>(args),
            ),
        );
        (*leaf).base.num_keys = count.wrapping_add(1) as u16;
        res
    }

    #[inline]
    pub unsafe fn InsertImpl(this: *mut Self, k: *const tuple_ValueNode_ptr_i32) -> pair_7781 {
        if (*this).root_.is_null() {
            let mut leaf = Self::AllocLeaf(this);
            let res = Self::InsertIntoNonFullLeaf(leaf, 0, k);
            (*this).root_ = leaf as *mut KnaMap_TreeNodeBase<tuple_ValueNode_ptr_i32, *mut ValueNode>;
            (*this).size_ = 1;
            return pair_7781::__Cr_new_T_T_155_a811d(res, true);
        }
        rt::local!(path, [KnaMap_0f6e_PathEntry; kMaxDepth]);
        let mut depth: usize = 0;
        let mut curr = (*this).root_;
        while !(*curr).is_leaf {
            let internal = curr as *mut maglev_KnaMap_InternalNode_b717b<tuple_ValueNode_ptr_i32>;
            let idx = Self::FindChildIndex(internal, k);
            *(path as *mut KnaMap_0f6e_PathEntry).add(depth) =
                KnaMap_0f6e_PathEntry { parent: internal, child_idx: idx as u16, _of: std::marker::PhantomData };
            depth = depth.wrapping_add(1);
            curr = *(&raw mut (*internal).children
                as *mut *mut KnaMap_TreeNodeBase<tuple_ValueNode_ptr_i32, *mut ValueNode>)
                .add(idx);
        }
        let mut leaf = curr as *mut KnaMap_LeafNode<tuple_ValueNode_ptr_i32, *mut ValueNode>;
        let pos = Self::LowerBound(leaf, k);
        leaf = Self::UnsharePathToLeaf(this, path as *mut KnaMap_0f6e_PathEntry, depth, leaf);
        if pos < (*leaf).base.num_keys as usize
            && op_eq_ValueNode_ptr_51f4(<KnaMap_LeafNode<tuple_ValueNode_ptr_i32, *mut ValueNode>>::key(leaf, pos), k)
        {
            return pair_7781::__Cr_new_T_T_155_a811d(
                <KnaMap_LeafNode<tuple_ValueNode_ptr_i32, *mut ValueNode>>::entries(leaf).add(pos),
                false,
            );
        }
        (*this).size_ = (*this).size_.wrapping_add(1);
        if (*leaf).base.num_keys < 8 {
            return pair_7781::__Cr_new_T_T_155_a811d(Self::InsertIntoNonFullLeaf(leaf, pos, k), true);
        }
        // Split full leaf into `leaf` (left) and `right`.
        let right = Self::AllocLeaf(this);
        let left_entries = <KnaMap_LeafNode<tuple_ValueNode_ptr_i32, *mut ValueNode>>::entries(leaf);
        let right_entries = <KnaMap_LeafNode<tuple_ValueNode_ptr_i32, *mut ValueNode>>::entries(right);
        let inserted_ptr: *mut pair<tuple_ValueNode_ptr_i32, *mut ValueNode> = if pos <= kMinKeys {
            for i in 0..kMinKeys {
                rt::new_at(right_entries.add(i), *left_entries.add(kMinKeys.wrapping_add(i)));
            }
            (*right).base.num_keys = kMinKeys as u16;
            (*leaf).base.num_keys = kMinKeys as u16;
            Self::InsertIntoNonFullLeaf(leaf, pos, k)
        } else {
            let kSplit = kMinKeys + 1;
            let kRightInitial: usize = 8 - (kMinKeys + 1);
            for i in 0..kRightInitial {
                rt::new_at(right_entries.add(i), *left_entries.add(kSplit.wrapping_add(i)));
            }
            (*leaf).base.num_keys = kSplit as u16;
            (*right).base.num_keys = kRightInitial as u16;
            Self::InsertIntoNonFullLeaf(right, pos.wrapping_sub(kSplit), k)
        };
        let mut up_key = *<KnaMap_LeafNode<tuple_ValueNode_ptr_i32, *mut ValueNode>>::key(right, 0);
        let mut up_child = right as *mut KnaMap_TreeNodeBase<tuple_ValueNode_ptr_i32, *mut ValueNode>;
        let mut d = (depth as i32).wrapping_sub(1);
        while d >= 0 {
            {
                let parent = (*(path as *mut KnaMap_0f6e_PathEntry).offset(d as isize)).parent;
                let idx = (*(path as *mut KnaMap_0f6e_PathEntry).offset(d as isize)).child_idx as usize;
                let p_count = (*parent).base.num_keys as usize;
                if p_count < 8 {
                    let p_keys = maglev_KnaMap_InternalNode_b717b::<tuple_ValueNode_ptr_i32>::keys(parent);
                    let mut i = p_count;
                    while i > idx {
                        Self::SetKey(parent, i, *p_keys.add(i.wrapping_sub(1)));
                        *(&raw mut (*parent).children
                            as *mut *mut KnaMap_TreeNodeBase<tuple_ValueNode_ptr_i32, *mut ValueNode>)
                            .add(i.wrapping_add(1)) = *(&raw mut (*parent).children
                            as *mut *mut KnaMap_TreeNodeBase<tuple_ValueNode_ptr_i32, *mut ValueNode>)
                            .add(i);
                        i = i.wrapping_sub(1);
                    }
                    Self::SetKey(parent, idx, up_key);
                    *(&raw mut (*parent).children
                        as *mut *mut KnaMap_TreeNodeBase<tuple_ValueNode_ptr_i32, *mut ValueNode>)
                        .add(idx.wrapping_add(1)) = up_child;
                    (*parent).base.num_keys = p_count.wrapping_add(1) as u16;
                    return pair_7781::__Cr_new_T_T_155_a811d(inserted_ptr, true);
                }
                // Split full InternalNode `parent`.
                rt::local!(tmp_keys_buf, rt::Align8<[i8; 144]>);
                let tmp_keys =
                    launder::<*mut tuple_ValueNode_ptr_i32>(&raw mut (*tmp_keys_buf).0 as *mut tuple_ValueNode_ptr_i32);
                rt::local!(tmp_children, [*mut KnaMap_TreeNodeBase<tuple_ValueNode_ptr_i32, *mut ValueNode>; 10]);
                let p_keys = maglev_KnaMap_InternalNode_b717b::<tuple_ValueNode_ptr_i32>::keys(parent)
                    as *const tuple_ValueNode_ptr_i32;
                for i in 0..idx {
                    rt::new_at(tmp_keys.add(i), *p_keys.add(i));
                    *(tmp_children as *mut *mut KnaMap_TreeNodeBase<tuple_ValueNode_ptr_i32, *mut ValueNode>).add(i) =
                        *(&raw mut (*parent).children
                            as *mut *mut KnaMap_TreeNodeBase<tuple_ValueNode_ptr_i32, *mut ValueNode>)
                            .add(i);
                }
                *(tmp_children as *mut *mut KnaMap_TreeNodeBase<tuple_ValueNode_ptr_i32, *mut ValueNode>).add(idx) =
                    *(&raw mut (*parent).children
                        as *mut *mut KnaMap_TreeNodeBase<tuple_ValueNode_ptr_i32, *mut ValueNode>)
                        .add(idx);
                rt::new_at(tmp_keys.add(idx), up_key);
                *(tmp_children as *mut *mut KnaMap_TreeNodeBase<tuple_ValueNode_ptr_i32, *mut ValueNode>)
                    .add(idx.wrapping_add(1)) = up_child;
                for i in idx..8 {
                    rt::new_at(tmp_keys.add(i.wrapping_add(1)), *p_keys.add(i));
                    *(tmp_children as *mut *mut KnaMap_TreeNodeBase<tuple_ValueNode_ptr_i32, *mut ValueNode>)
                        .add(i.wrapping_add(2)) = *(&raw mut (*parent).children
                        as *mut *mut KnaMap_TreeNodeBase<tuple_ValueNode_ptr_i32, *mut ValueNode>)
                        .add(i.wrapping_add(1));
                }
                (*parent).base.num_keys = kMinKeys as u16;
                for i in 0..kMinKeys {
                    Self::SetKey(parent, i, *tmp_keys.add(i));
                    *(&raw mut (*parent).children
                        as *mut *mut KnaMap_TreeNodeBase<tuple_ValueNode_ptr_i32, *mut ValueNode>)
                        .add(i) = *(tmp_children
                        as *mut *mut KnaMap_TreeNodeBase<tuple_ValueNode_ptr_i32, *mut ValueNode>)
                        .add(i);
                }
                (*parent).children[4] = (*tmp_children)[4];
                let right_internal = Self::AllocInternal(this);
                (*right_internal).base.num_keys = kMinKeys as u16;
                for i in 0..kMinKeys {
                    Self::SetKey(right_internal, i, *tmp_keys.add((kMinKeys + 1).wrapping_add(i)));
                    *(&raw mut (*right_internal).children
                        as *mut *mut KnaMap_TreeNodeBase<tuple_ValueNode_ptr_i32, *mut ValueNode>)
                        .add(i) = *(tmp_children
                        as *mut *mut KnaMap_TreeNodeBase<tuple_ValueNode_ptr_i32, *mut ValueNode>)
                        .add((kMinKeys + 1).wrapping_add(i));
                }
                (*right_internal).children[4] = (*tmp_children)[9];
                tuple_ValueNode_ptr_i32::__Cr_op_assign_tuple_ValueNode_ptr_i32_ref_6937f(
                    &raw mut up_key,
                    tmp_keys.add(kMinKeys),
                );
                up_child = right_internal as *mut KnaMap_TreeNodeBase<tuple_ValueNode_ptr_i32, *mut ValueNode>;
            }
            d = d.wrapping_sub(1);
        }
        let _cmp = CmpLTImpl_usize_usize(depth.wrapping_add(1), kMaxDepth);
        rt::check!(_cmp, V8_Fatal, c"depth + 1 < kMaxDepth");
        let new_root = Self::AllocInternal(this);
        (*new_root).base.num_keys = 1;
        Self::SetKey(new_root, 0, up_key);
        (*new_root).children[0] = (*this).root_;
        (*new_root).children[1] = up_child;
        (*this).root_ = new_root as *mut KnaMap_TreeNodeBase<tuple_ValueNode_ptr_i32, *mut ValueNode>;
        pair_7781::__Cr_new_T_T_155_a811d(inserted_ptr, true)
    }

    #[inline]
    pub unsafe fn InsertImpl_ValueNode_ptr_ref(
        this: *mut Self,
        k: *const tuple_ValueNode_ptr_i32,
        args: *const *mut ValueNode,
    ) -> pair_7781 {
        if (*this).root_.is_null() {
            let mut leaf = Self::AllocLeaf(this);
            let res = Self::InsertIntoNonFullLeaf_ValueNode_ptr_ref(leaf, 0, k, args);
            (*this).root_ = leaf as *mut KnaMap_TreeNodeBase<tuple_ValueNode_ptr_i32, *mut ValueNode>;
            (*this).size_ = 1;
            return pair_7781::__Cr_new_T_T_155_a811d(res, true);
        }
        rt::local!(path, [KnaMap_0f6e_PathEntry; kMaxDepth]);
        let mut depth: usize = 0;
        let mut curr = (*this).root_;
        while !(*curr).is_leaf {
            let internal = curr as *mut maglev_KnaMap_InternalNode_b717b<tuple_ValueNode_ptr_i32>;
            let idx = Self::FindChildIndex(internal, k);
            *(path as *mut KnaMap_0f6e_PathEntry).add(depth) =
                KnaMap_0f6e_PathEntry { parent: internal, child_idx: idx as u16, _of: std::marker::PhantomData };
            depth = depth.wrapping_add(1);
            curr = *(&raw mut (*internal).children
                as *mut *mut KnaMap_TreeNodeBase<tuple_ValueNode_ptr_i32, *mut ValueNode>)
                .add(idx);
        }
        let mut leaf = curr as *mut KnaMap_LeafNode<tuple_ValueNode_ptr_i32, *mut ValueNode>;
        let pos = Self::LowerBound(leaf, k);
        leaf = Self::UnsharePathToLeaf(this, path as *mut KnaMap_0f6e_PathEntry, depth, leaf);
        if pos < (*leaf).base.num_keys as usize
            && op_eq_ValueNode_ptr_51f4(<KnaMap_LeafNode<tuple_ValueNode_ptr_i32, *mut ValueNode>>::key(leaf, pos), k)
        {
            return pair_7781::__Cr_new_T_T_155_a811d(
                <KnaMap_LeafNode<tuple_ValueNode_ptr_i32, *mut ValueNode>>::entries(leaf).add(pos),
                false,
            );
        }
        (*this).size_ = (*this).size_.wrapping_add(1);
        if (*leaf).base.num_keys < 8 {
            return pair_7781::__Cr_new_T_T_155_a811d(
                Self::InsertIntoNonFullLeaf_ValueNode_ptr_ref(leaf, pos, k, args),
                true,
            );
        }
        // Split full leaf into `leaf` (left) and `right`.
        let right = Self::AllocLeaf(this);
        let left_entries = <KnaMap_LeafNode<tuple_ValueNode_ptr_i32, *mut ValueNode>>::entries(leaf);
        let right_entries = <KnaMap_LeafNode<tuple_ValueNode_ptr_i32, *mut ValueNode>>::entries(right);
        let inserted_ptr: *mut pair<tuple_ValueNode_ptr_i32, *mut ValueNode> = if pos <= kMinKeys {
            for i in 0..kMinKeys {
                rt::new_at(right_entries.add(i), *left_entries.add(kMinKeys.wrapping_add(i)));
            }
            (*right).base.num_keys = kMinKeys as u16;
            (*leaf).base.num_keys = kMinKeys as u16;
            Self::InsertIntoNonFullLeaf_ValueNode_ptr_ref(leaf, pos, k, args)
        } else {
            let kSplit = kMinKeys + 1;
            let kRightInitial: usize = 8 - (kMinKeys + 1);
            for i in 0..kRightInitial {
                rt::new_at(right_entries.add(i), *left_entries.add(kSplit.wrapping_add(i)));
            }
            (*leaf).base.num_keys = kSplit as u16;
            (*right).base.num_keys = kRightInitial as u16;
            Self::InsertIntoNonFullLeaf_ValueNode_ptr_ref(right, pos.wrapping_sub(kSplit), k, args)
        };
        let mut up_key = *<KnaMap_LeafNode<tuple_ValueNode_ptr_i32, *mut ValueNode>>::key(right, 0);
        let mut up_child = right as *mut KnaMap_TreeNodeBase<tuple_ValueNode_ptr_i32, *mut ValueNode>;
        let mut d = (depth as i32).wrapping_sub(1);
        while d >= 0 {
            {
                let parent = (*(path as *mut KnaMap_0f6e_PathEntry).offset(d as isize)).parent;
                let idx = (*(path as *mut KnaMap_0f6e_PathEntry).offset(d as isize)).child_idx as usize;
                let p_count = (*parent).base.num_keys as usize;
                if p_count < 8 {
                    let p_keys = maglev_KnaMap_InternalNode_b717b::<tuple_ValueNode_ptr_i32>::keys(parent);
                    let mut i = p_count;
                    while i > idx {
                        Self::SetKey(parent, i, *p_keys.add(i.wrapping_sub(1)));
                        *(&raw mut (*parent).children
                            as *mut *mut KnaMap_TreeNodeBase<tuple_ValueNode_ptr_i32, *mut ValueNode>)
                            .add(i.wrapping_add(1)) = *(&raw mut (*parent).children
                            as *mut *mut KnaMap_TreeNodeBase<tuple_ValueNode_ptr_i32, *mut ValueNode>)
                            .add(i);
                        i = i.wrapping_sub(1);
                    }
                    Self::SetKey(parent, idx, up_key);
                    *(&raw mut (*parent).children
                        as *mut *mut KnaMap_TreeNodeBase<tuple_ValueNode_ptr_i32, *mut ValueNode>)
                        .add(idx.wrapping_add(1)) = up_child;
                    (*parent).base.num_keys = p_count.wrapping_add(1) as u16;
                    return pair_7781::__Cr_new_T_T_155_a811d(inserted_ptr, true);
                }
                // Split full InternalNode `parent`.
                rt::local!(tmp_keys_buf, rt::Align8<[i8; 144]>);
                let tmp_keys =
                    launder::<*mut tuple_ValueNode_ptr_i32>(&raw mut (*tmp_keys_buf).0 as *mut tuple_ValueNode_ptr_i32);
                rt::local!(tmp_children, [*mut KnaMap_TreeNodeBase<tuple_ValueNode_ptr_i32, *mut ValueNode>; 10]);
                let p_keys = maglev_KnaMap_InternalNode_b717b::<tuple_ValueNode_ptr_i32>::keys(parent)
                    as *const tuple_ValueNode_ptr_i32;
                for i in 0..idx {
                    rt::new_at(tmp_keys.add(i), *p_keys.add(i));
                    *(tmp_children as *mut *mut KnaMap_TreeNodeBase<tuple_ValueNode_ptr_i32, *mut ValueNode>).add(i) =
                        *(&raw mut (*parent).children
                            as *mut *mut KnaMap_TreeNodeBase<tuple_ValueNode_ptr_i32, *mut ValueNode>)
                            .add(i);
                }
                *(tmp_children as *mut *mut KnaMap_TreeNodeBase<tuple_ValueNode_ptr_i32, *mut ValueNode>).add(idx) =
                    *(&raw mut (*parent).children
                        as *mut *mut KnaMap_TreeNodeBase<tuple_ValueNode_ptr_i32, *mut ValueNode>)
                        .add(idx);
                rt::new_at(tmp_keys.add(idx), up_key);
                *(tmp_children as *mut *mut KnaMap_TreeNodeBase<tuple_ValueNode_ptr_i32, *mut ValueNode>)
                    .add(idx.wrapping_add(1)) = up_child;
                for i in idx..8 {
                    rt::new_at(tmp_keys.add(i.wrapping_add(1)), *p_keys.add(i));
                    *(tmp_children as *mut *mut KnaMap_TreeNodeBase<tuple_ValueNode_ptr_i32, *mut ValueNode>)
                        .add(i.wrapping_add(2)) = *(&raw mut (*parent).children
                        as *mut *mut KnaMap_TreeNodeBase<tuple_ValueNode_ptr_i32, *mut ValueNode>)
                        .add(i.wrapping_add(1));
                }
                (*parent).base.num_keys = kMinKeys as u16;
                for i in 0..kMinKeys {
                    Self::SetKey(parent, i, *tmp_keys.add(i));
                    *(&raw mut (*parent).children
                        as *mut *mut KnaMap_TreeNodeBase<tuple_ValueNode_ptr_i32, *mut ValueNode>)
                        .add(i) = *(tmp_children
                        as *mut *mut KnaMap_TreeNodeBase<tuple_ValueNode_ptr_i32, *mut ValueNode>)
                        .add(i);
                }
                (*parent).children[4] = (*tmp_children)[4];
                let right_internal = Self::AllocInternal(this);
                (*right_internal).base.num_keys = kMinKeys as u16;
                for i in 0..kMinKeys {
                    Self::SetKey(right_internal, i, *tmp_keys.add((kMinKeys + 1).wrapping_add(i)));
                    *(&raw mut (*right_internal).children
                        as *mut *mut KnaMap_TreeNodeBase<tuple_ValueNode_ptr_i32, *mut ValueNode>)
                        .add(i) = *(tmp_children
                        as *mut *mut KnaMap_TreeNodeBase<tuple_ValueNode_ptr_i32, *mut ValueNode>)
                        .add((kMinKeys + 1).wrapping_add(i));
                }
                (*right_internal).children[4] = (*tmp_children)[9];
                tuple_ValueNode_ptr_i32::__Cr_op_assign_tuple_ValueNode_ptr_i32_ref_6937f(
                    &raw mut up_key,
                    tmp_keys.add(kMinKeys),
                );
                up_child = right_internal as *mut KnaMap_TreeNodeBase<tuple_ValueNode_ptr_i32, *mut ValueNode>;
            }
            d = d.wrapping_sub(1);
        }
        let _cmp = CmpLTImpl_usize_usize(depth.wrapping_add(1), kMaxDepth);
        rt::check!(_cmp, V8_Fatal, c"depth + 1 < kMaxDepth");
        let new_root = Self::AllocInternal(this);
        (*new_root).base.num_keys = 1;
        Self::SetKey(new_root, 0, up_key);
        (*new_root).children[0] = (*this).root_;
        (*new_root).children[1] = up_child;
        (*this).root_ = new_root as *mut KnaMap_TreeNodeBase<tuple_ValueNode_ptr_i32, *mut ValueNode>;
        pair_7781::__Cr_new_T_T_155_a811d(inserted_ptr, true)
    }

    #[inline]
    pub unsafe fn MutateValuesRec_Lambda(
        this: *mut Self,
        curr: *mut KnaMap_TreeNodeBase<tuple_ValueNode_ptr_i32, *mut ValueNode>,
        path: *mut KnaMap_0f6e_PathEntry,
        depth: usize,
        mut path_unshared: bool,
        fn_: *mut KnownNodeAspects_ClearAliasedContextSlotsFor_Lambda,
    ) {
        if (*curr).is_leaf {
            let mut leaf = curr as *mut KnaMap_LeafNode<tuple_ValueNode_ptr_i32, *mut ValueNode>;
            let mut unshared = path_unshared && (*leaf).base.ref_count == 1;
            let mut i: usize = 0;
            let n = (*leaf).base.num_keys as usize;
            while i < n {
                'next: {
                    if !unshared {
                        let mut temp_val = *<KnaMap_LeafNode<tuple_ValueNode_ptr_i32, *mut ValueNode>>::value(leaf, i);
                        KnownNodeAspects_ClearAliasedContextSlotsFor_Lambda::call(
                            fn_,
                            <KnaMap_LeafNode<tuple_ValueNode_ptr_i32, *mut ValueNode>>::key(leaf, i),
                            &raw mut temp_val,
                        );
                        if Self::ValueEquals(
                            temp_val,
                            *<KnaMap_LeafNode<tuple_ValueNode_ptr_i32, *mut ValueNode>>::value(leaf, i),
                        ) {
                            break 'next;
                        }
                        leaf = Self::UnsharePathToLeaf(this, path, depth, leaf);
                        unshared = true;
                        *<KnaMap_LeafNode<tuple_ValueNode_ptr_i32, *mut ValueNode>>::value(leaf, i) = temp_val;
                        break 'next;
                    }
                    KnownNodeAspects_ClearAliasedContextSlotsFor_Lambda::call(
                        fn_,
                        <KnaMap_LeafNode<tuple_ValueNode_ptr_i32, *mut ValueNode>>::key(leaf, i),
                        <KnaMap_LeafNode<tuple_ValueNode_ptr_i32, *mut ValueNode>>::value(leaf, i),
                    );
                }
                i = i.wrapping_add(1);
            }
            return;
        }
        let mut internal = curr as *mut maglev_KnaMap_InternalNode_b717b<tuple_ValueNode_ptr_i32>;
        let count = (*internal).base.num_keys as usize;
        let mut i: usize = 0;
        while i <= count {
            *path.add(depth) =
                KnaMap_0f6e_PathEntry { parent: internal, child_idx: i as u16, _of: std::marker::PhantomData };
            Self::MutateValuesRec_Lambda(
                this,
                *(&raw mut (*internal).children
                    as *mut *mut KnaMap_TreeNodeBase<tuple_ValueNode_ptr_i32, *mut ValueNode>)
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
            i = i.wrapping_add(1);
        }
    }

    #[inline]
    pub unsafe fn maglev_AppendOrCoalesceLeaf_SmallVector_LeafNode_ptr_64_ref_LeafNode_ptr_3321a(
        this: *mut Self,
        out_leaves: *mut base_SmallVector_LeafNode_ptr_64_b908c,
        mut leaf: *mut KnaMap_LeafNode<tuple_ValueNode_ptr_i32, *mut ValueNode>,
    ) {
        if base_SmallVector_LeafNode_ptr_64_b908c::empty(out_leaves) {
            base_SmallVector_LeafNode_ptr_64_b908c::push_back(out_leaves, leaf);
            return;
        }
        let mut prev = *base_SmallVector_LeafNode_ptr_64_b908c::back(out_leaves);
        if (*prev).base.num_keys as usize >= kMinKeys && (*leaf).base.num_keys as usize >= kMinKeys {
            base_SmallVector_LeafNode_ptr_64_b908c::push_back(out_leaves, leaf);
            return;
        }
        if (*prev).base.ref_count > 1 {
            prev = Self::UnshareLeaf(this, prev);
            *base_SmallVector_LeafNode_ptr_64_b908c::back(out_leaves) = prev;
        }
        let prev_count = (*prev).base.num_keys as usize;
        let leaf_count = (*leaf).base.num_keys as usize;
        let total = prev_count.wrapping_add(leaf_count);
        let prev_entries = <KnaMap_LeafNode<tuple_ValueNode_ptr_i32, *mut ValueNode>>::entries(prev);
        if total <= 8 {
            if (*leaf).base.ref_count == 1 {
                let leaf_entries = <KnaMap_LeafNode<tuple_ValueNode_ptr_i32, *mut ValueNode>>::entries(leaf);
                for i in 0..leaf_count {
                    rt::new_at(prev_entries.add(prev_count.wrapping_add(i)), *leaf_entries.add(i));
                }
            } else {
                let leaf_entries = <KnaMap_LeafNode<tuple_ValueNode_ptr_i32, *mut ValueNode>>::entries(leaf)
                    as *const pair<tuple_ValueNode_ptr_i32, *mut ValueNode>;
                for i in 0..leaf_count {
                    rt::new_at(prev_entries.add(prev_count.wrapping_add(i)), *leaf_entries.add(i));
                }
            }
            (*prev).base.num_keys = total as u16;
            Self::Release(this, leaf as *mut KnaMap_TreeNodeBase<tuple_ValueNode_ptr_i32, *mut ValueNode>);
            return;
        }
        if (*leaf).base.ref_count > 1 {
            leaf = Self::UnshareLeaf(this, leaf);
        }
        let leaf_entries = <KnaMap_LeafNode<tuple_ValueNode_ptr_i32, *mut ValueNode>>::entries(leaf);
        let target_prev = total / 2;
        if prev_count < target_prev {
            let move_count = target_prev.wrapping_sub(prev_count);
            for i in 0..move_count {
                rt::new_at(prev_entries.add(prev_count.wrapping_add(i)), *leaf_entries.add(i));
            }
            for i in 0..leaf_count.wrapping_sub(move_count) {
                pair::<tuple_ValueNode_ptr_i32, *mut ValueNode>::op_assign_pair_5aab_ref(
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
                let dst_idx = i.wrapping_sub(1);
                let src_idx = dst_idx.wrapping_sub(move_count);
                if dst_idx >= leaf_count {
                    rt::new_at(leaf_entries.add(dst_idx), *leaf_entries.add(src_idx));
                } else {
                    pair::<tuple_ValueNode_ptr_i32, *mut ValueNode>::op_assign_pair_5aab_ref(
                        leaf_entries.add(dst_idx),
                        leaf_entries.add(src_idx),
                    );
                }
                i = i.wrapping_sub(1);
            }
            for i in 0..move_count {
                if i >= leaf_count {
                    rt::new_at(leaf_entries.add(i), *prev_entries.add(target_prev.wrapping_add(i)));
                } else {
                    pair::<tuple_ValueNode_ptr_i32, *mut ValueNode>::op_assign_pair_5aab_ref(
                        leaf_entries.add(i),
                        prev_entries.add(target_prev.wrapping_add(i)),
                    );
                }
            }
            (*prev).base.num_keys = target_prev as u16;
            (*leaf).base.num_keys = leaf_count.wrapping_add(move_count) as u16;
        }
        base_SmallVector_LeafNode_ptr_64_b908c::push_back(out_leaves, leaf);
    }
}

impl KnaMap_58f6 {
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { (*this).size_ as usize }

    #[inline]
    pub unsafe fn find_pair_ValueNode_ptr_ValueNode_ptr_ref_const(
        this: *const Self,
        k: *const pair<*mut ValueNode, *mut ValueNode>,
    ) -> KnaMap_58f6_const_iterator {
        Self::FindConstIterator_pair_ValueNode_ptr_ValueNode_ptr_ref(this, k)
    }

    #[inline]
    pub unsafe fn find_pair_ValueNode_ptr_ValueNode_ptr_ref(
        this: *mut Self,
        k: *const pair<*mut ValueNode, *mut ValueNode>,
    ) -> KnaMap_58f6_iterator {
        KnaMap_58f6_iterator::new(Self::FindMutableEntry_pair_ValueNode_ptr_ValueNode_ptr_ref(this, k))
    }

    #[inline]
    pub unsafe fn try_emplace_ValueNode_ptr_ref_pair_ValueNode_ptr_ValueNode_ptr_ref(
        this: *mut Self,
        k: *const pair<*mut ValueNode, *mut ValueNode>,
        args: *const *mut ValueNode,
    ) -> pair<KnaMap_58f6_iterator, bool> {
        let mut parts = Self::InsertImpl_ValueNode_ptr_ref_pair_ValueNode_ptr_ValueNode_ptr_ref(this, k, args);
        let ptr = __Cr_get_T_610_8d36b::<*mut __Cr_pair_0767_40767, bool>(&raw mut parts);
        let inserted = __Cr_get_T_610_04e97::<*mut __Cr_pair_0767_40767, bool>(&raw mut parts);
        pair::<KnaMap_58f6_iterator, bool>::__Cr_new_T_T_155_a811d(KnaMap_58f6_iterator::new(*ptr), *inserted)
    }

    #[inline]
    pub unsafe fn emplace_LoadFixedArrayElement_ptr_ref(
        this: *mut Self,
        k: *const pair<*mut ValueNode, *mut ValueNode>,
        args: *mut *mut LoadFixedArrayElement,
    ) -> pair<KnaMap_58f6_iterator, bool> {
        let mut parts = Self::InsertImpl_LoadFixedArrayElement_ptr_ref(this, k, args);
        let ptr = __Cr_get_T_610_8d36b::<*mut __Cr_pair_0767_40767, bool>(&raw mut parts);
        let inserted = __Cr_get_T_610_04e97::<*mut __Cr_pair_0767_40767, bool>(&raw mut parts);
        pair::<KnaMap_58f6_iterator, bool>::__Cr_new_T_T_155_a811d(KnaMap_58f6_iterator::new(*ptr), *inserted)
    }

    #[inline]
    pub unsafe fn maglev_RemapKeys_Lambda_Lambda_Lambda_ref_Lambda_ref_351_5447e(
        this: *mut Self,
        remap_key: *mut KnownNodeAspects_RemapPropertyAndContextNodes_Lambda<
            true,
            *mut KnownNodeAspects_RemapLoopHeaderPhis_Lambda,
        >,
        combine: *mut maglev_KnaMap_58f6_RemapKeys_Lambda_Lambda_374_53018,
    ) {
        if (*this).root_.is_null() {
            return;
        }
        let mut any_changed = false;
        let mut begin_1 = Self::begin(this);
        let end_1 = Self::end(this);
        while KnaMap_58f6_const_iterator::op_ne(&raw const begin_1, &raw const end_1) {
            let parts = KnaMap_58f6_const_iterator::op_deref(&raw const begin_1);
            let k = __Cr_get_T_604_b0417::<pair<*mut ValueNode, *mut ValueNode>, *mut ValueNode>(parts);
            if !op_eq_ValueNode_ptr_daa7(
                KnownNodeAspects_RemapPropertyAndContextNodes_Lambda::<
                    true,
                    *mut KnownNodeAspects_RemapLoopHeaderPhis_Lambda,
                >::maglev_call_pair_ValueNode_ptr_ValueNode_ptr_const_a6e81(remap_key, *k),
                *k,
            ) {
                any_changed = true;
                break;
            }
            KnaMap_58f6_const_iterator::maglev_op_inc_3243d(&raw mut begin_1);
        }
        if !any_changed {
            return;
        }
        let mut remapped = Self::new_Pool_ptr((*this).pool_);
        let _remapped = rt::guard(&raw mut remapped);
        let mut begin_2 = Self::begin(this);
        let end_2 = Self::end(this);
        while KnaMap_58f6_const_iterator::op_ne(&raw const begin_2, &raw const end_2) {
            let parts_2 = KnaMap_58f6_const_iterator::op_deref(&raw const begin_2);
            let k = __Cr_get_T_604_b0417::<pair<*mut ValueNode, *mut ValueNode>, *mut ValueNode>(parts_2);
            let v = __Cr_get_T_604_94f2d::<pair<*mut ValueNode, *mut ValueNode>, *mut ValueNode>(parts_2);
            let mut parts_3 = Self::try_emplace_ValueNode_ptr_ref_pair_ValueNode_ptr_ValueNode_ptr_ref(
                &raw mut remapped,
                &KnownNodeAspects_RemapPropertyAndContextNodes_Lambda::<
                    true,
                    *mut KnownNodeAspects_RemapLoopHeaderPhis_Lambda,
                >::maglev_call_pair_ValueNode_ptr_ValueNode_ptr_const_a6e81(remap_key, *k),
                v,
            );
            let it = __Cr_get_T_610_8d36b::<KnaMap_58f6_iterator, bool>(&raw mut parts_3);
            let inserted = __Cr_get_T_610_04e97::<KnaMap_58f6_iterator, bool>(&raw mut parts_3);
            if !*inserted {
                maglev_KnaMap_58f6_RemapKeys_Lambda_Lambda_374_53018::call(
                    combine,
                    &raw mut (*(*it).op_arrow()).second,
                    *v,
                );
            }
            KnaMap_58f6_const_iterator::maglev_op_inc_3243d(&raw mut begin_2);
        }
        Self::op_assign(this, &raw mut remapped);
    }

    #[inline]
    pub unsafe fn maglev_RemapKeys_Lambda_Lambda_Lambda_ref_Lambda_ref_351_f23ff(
        this: *mut Self,
        remap_key: *mut KnownNodeAspects_RemapPropertyAndContextNodes_Lambda<
            false,
            *mut KnownNodeAspects_UnwrapIdentitiesAndPhisInKeys_Lambda_470,
        >,
        combine: *mut maglev_KnaMap_58f6_RemapKeys_Lambda_Lambda_374_3825f,
    ) {
        if (*this).root_.is_null() {
            return;
        }
        let mut any_changed = false;
        let mut begin_1 = Self::begin(this);
        let end_1 = Self::end(this);
        while KnaMap_58f6_const_iterator::op_ne(&raw const begin_1, &raw const end_1) {
            let parts = KnaMap_58f6_const_iterator::op_deref(&raw const begin_1);
            let k = __Cr_get_T_604_b0417::<pair<*mut ValueNode, *mut ValueNode>, *mut ValueNode>(parts);
            if !op_eq_ValueNode_ptr_daa7(
                KnownNodeAspects_RemapPropertyAndContextNodes_Lambda::<
                    false,
                    *mut KnownNodeAspects_UnwrapIdentitiesAndPhisInKeys_Lambda_470,
                >::maglev_call_pair_ValueNode_ptr_ValueNode_ptr_const_06934(remap_key, *k),
                *k,
            ) {
                any_changed = true;
                break;
            }
            KnaMap_58f6_const_iterator::maglev_op_inc_3243d(&raw mut begin_1);
        }
        if !any_changed {
            return;
        }
        let mut remapped = Self::new_Pool_ptr((*this).pool_);
        let _remapped = rt::guard(&raw mut remapped);
        let mut begin_2 = Self::begin(this);
        let end_2 = Self::end(this);
        while KnaMap_58f6_const_iterator::op_ne(&raw const begin_2, &raw const end_2) {
            let parts_2 = KnaMap_58f6_const_iterator::op_deref(&raw const begin_2);
            let k = __Cr_get_T_604_b0417::<pair<*mut ValueNode, *mut ValueNode>, *mut ValueNode>(parts_2);
            let v = __Cr_get_T_604_94f2d::<pair<*mut ValueNode, *mut ValueNode>, *mut ValueNode>(parts_2);
            let mut parts_3 = Self::try_emplace_ValueNode_ptr_ref_pair_ValueNode_ptr_ValueNode_ptr_ref(
                &raw mut remapped,
                &KnownNodeAspects_RemapPropertyAndContextNodes_Lambda::<
                    false,
                    *mut KnownNodeAspects_UnwrapIdentitiesAndPhisInKeys_Lambda_470,
                >::maglev_call_pair_ValueNode_ptr_ValueNode_ptr_const_06934(remap_key, *k),
                v,
            );
            let it = __Cr_get_T_610_8d36b::<KnaMap_58f6_iterator, bool>(&raw mut parts_3);
            let inserted = __Cr_get_T_610_04e97::<KnaMap_58f6_iterator, bool>(&raw mut parts_3);
            if !*inserted {
                maglev_KnaMap_58f6_RemapKeys_Lambda_Lambda_374_3825f::call(
                    combine,
                    &raw mut (*(*it).op_arrow()).second,
                    *v,
                );
            }
            KnaMap_58f6_const_iterator::maglev_op_inc_3243d(&raw mut begin_2);
        }
        Self::op_assign(this, &raw mut remapped);
    }

    #[inline]
    pub unsafe fn maglev_RemapKeys_Lambda_Lambda_ref_372_498c6(
        this: *mut Self,
        remap_key: *mut KnownNodeAspects_RemapPropertyAndContextNodes_Lambda<
            true,
            *mut KnownNodeAspects_RemapLoopHeaderPhis_Lambda,
        >,
    ) {
        Self::maglev_RemapKeys_Lambda_Lambda_Lambda_ref_Lambda_ref_351_5447e(
            this,
            remap_key,
            &mut maglev_KnaMap_58f6_RemapKeys_Lambda_Lambda_374_53018 { _empty: 0, _of: std::marker::PhantomData },
        );
    }

    #[inline]
    pub unsafe fn maglev_RemapKeys_Lambda_Lambda_ref_372_37bb0(
        this: *mut Self,
        remap_key: *mut KnownNodeAspects_RemapPropertyAndContextNodes_Lambda<
            false,
            *mut KnownNodeAspects_UnwrapIdentitiesAndPhisInKeys_Lambda_470,
        >,
    ) {
        Self::maglev_RemapKeys_Lambda_Lambda_Lambda_ref_Lambda_ref_351_f23ff(
            this,
            remap_key,
            &mut maglev_KnaMap_58f6_RemapKeys_Lambda_Lambda_374_3825f { _empty: 0, _of: std::marker::PhantomData },
        );
    }

    #[inline]
    pub unsafe fn maglev_EraseIf_Lambda_Lambda_ref_382_a8077(
        this: *mut Self,
        pred: *mut KnownNodeAspects_RemoveBackedgeNodesIf_Lambda_552,
    ) -> usize {
        if (*this).root_.is_null() {
            return 0;
        }
        let process_leaf = KnaMap_58f6_EraseIf_Lambda_Lambda_385 { pred, _of: std::marker::PhantomData };
        if (*(*this).root_).is_leaf {
            let mut leaf = (*this).root_ as *mut KnaMap_58f6_LeafNode;
            let old_count = (*leaf).base.num_keys as usize;
            let write_idx = KnaMap_58f6_EraseIf_Lambda_Lambda_385::maglev_call_Lambda_LeafNode_ptr_ref_bool_Lambda_ref_const_385_7b617(&raw const process_leaf, &raw mut leaf, (*leaf).base.ref_count == 1, &mut KnaMap_58f6_EraseIf_Lambda_Lambda_438 { this_: this, _of: std::marker::PhantomData });
            let erased = old_count.wrapping_sub(write_idx);
            if erased == 0 {
                return 0;
            }
            if write_idx == 0 {
                Self::Release(this, (*this).root_);
                (*this).root_ = std::ptr::null_mut::<KnaMap_58f6_TreeNodeBase>();
                (*this).size_ = 0;
                return erased;
            }
            (*leaf).base.num_keys = write_idx as u16;
            (*this).size_ = (*this).size_.wrapping_sub(erased as u32);
            return erased;
        }
        rt::local!(old_leaves, base_SmallVector_LeafNode_ptr_64_7c312);
        base_SmallVector_LeafNode_ptr_64_7c312::ctor::<{ base_kInlineSize_092cb }>(old_leaves);
        let _old_leaves = rt::guard(old_leaves);
        Self::CollectLeaves((*this).root_, old_leaves);
        rt::local!(out_leaves, base_SmallVector_LeafNode_ptr_64_7c312);
        base_SmallVector_LeafNode_ptr_64_7c312::ctor::<{ base_kInlineSize_092cb }>(out_leaves);
        let _out_leaves = rt::guard(out_leaves);
        let mut tree_detached = false;
        let mut leaf_idx: usize = 0;
        // Transfers ownership of all leaves from the internal tree to `old_leaves`
        // on the first mutation/erasure: increments each leaf's ref_count before
        // releasing `root_` (which drops the internal nodes' references), so leaves
        // exclusively owned by `*this` end up with `ref_count == 1`.
        let mut ensure_detached = KnaMap_58f6_EraseIf_Lambda_Lambda_467 {
            tree_detached: &raw mut tree_detached,
            old_leaves,
            this_: this,
            out_leaves,
            leaf_idx: &raw mut leaf_idx,
            _of: std::marker::PhantomData,
        };
        let old_total_size = (*this).size_ as usize;
        let mut new_total_size: usize = 0;
        while leaf_idx < base_SmallVector_LeafNode_ptr_64_7c312::size(old_leaves) {
            'next: {
                let mut leaf = *base_SmallVector_LeafNode_ptr_64_7c312::op_index(old_leaves, leaf_idx);
                let old_count = (*leaf).base.num_keys as usize;
                let write_idx = KnaMap_58f6_EraseIf_Lambda_Lambda_385::maglev_call_Lambda_LeafNode_ptr_ref_bool_Lambda_ref_const_385_79015(&raw const process_leaf, &raw mut leaf, tree_detached && (*leaf).base.ref_count == 1, &mut KnaMap_58f6_EraseIf_Lambda_Lambda_485 { ensure_detached: &raw mut ensure_detached, this_: this, _of: std::marker::PhantomData });
                if write_idx == 0 {
                    KnaMap_58f6_EraseIf_Lambda_Lambda_467::maglev_call_const_25bc1(&raw const ensure_detached);
                    Self::Release(this, leaf as *mut KnaMap_58f6_TreeNodeBase);
                    break 'next;
                }
                if write_idx < old_count {
                    (*leaf).base.num_keys = write_idx as u16;
                }
                new_total_size = new_total_size.wrapping_add(write_idx);
                if tree_detached {
                    Self::maglev_AppendOrCoalesceLeaf_SmallVector_LeafNode_ptr_64_ref_LeafNode_ptr_9f6b3(
                        this, out_leaves, leaf,
                    );
                }
            }
            leaf_idx = leaf_idx.wrapping_add(1);
        }
        if !tree_detached {
            return 0;
        }
        Self::BuildTreeFromLeaves(this, out_leaves, new_total_size);
        old_total_size.wrapping_sub(new_total_size)
    }

    #[inline]
    pub unsafe fn DestructivelyMergeWith_DefaultMergeFunc_882d(
        this: *mut Self,
        rhs: *const Self,
        merge: *mut DefaultMergeFunc,
        keep_lhs_only: *mut NeverKeepLhsOnly,
    ) {
        if (*this).root_.is_null() {
            return;
        }
        if (*rhs).root_.is_null() {
            Self::clear(this);
            return;
        }
        if Self::IsSharedWith(this, rhs)
            && Self::CanSkipSharedRange::<KnaMap_58f6_const_iterator, DefaultMergeFunc>(
                Self::begin(this),
                Self::end(this),
                *merge,
            )
        {
            return;
        }
        let mut rhs_it = Self::begin(rhs);
        let mut rhs_end = Self::end(rhs);
        let mut eval_entry = KnaMap_58f6_DestructivelyMergeWith_DefaultMergeFunc_882d_Lambda_551 {
            merge,
            _of: std::marker::PhantomData,
        };
        let process_leaf = KnaMap_58f6_DestructivelyMergeWith_DefaultMergeFunc_882d_Lambda_567 {
            rhs_it: &raw mut rhs_it,
            rhs_end: &raw mut rhs_end,
            eval_entry: &raw mut eval_entry,
            keep_lhs_only,
            _of: std::marker::PhantomData,
        };
        if (*(*this).root_).is_leaf {
            let mut leaf = (*this).root_ as *mut KnaMap_58f6_LeafNode;
            let old_count = (*leaf).base.num_keys as usize;
            let write_idx = KnaMap_58f6_DestructivelyMergeWith_DefaultMergeFunc_882d_Lambda_567::maglev_call_Lambda_LeafNode_ptr_ref_bool_Lambda_ref_const_567_4d3d5(&raw const process_leaf, &raw mut leaf, (*leaf).base.ref_count == 1, &mut KnaMap_58f6_DestructivelyMergeWith_DefaultMergeFunc_882d_Lambda_638 { this_: this, _of: std::marker::PhantomData });
            if write_idx == old_count {
                return;
            }
            if write_idx == 0 {
                Self::Release(this, (*this).root_);
                (*this).root_ = std::ptr::null_mut::<KnaMap_58f6_TreeNodeBase>();
                (*this).size_ = 0;
                return;
            }
            (*leaf).base.num_keys = write_idx as u16;
            (*this).size_ = write_idx as u32;
            return;
        }
        rt::local!(old_leaves, base_SmallVector_LeafNode_ptr_64_7c312);
        base_SmallVector_LeafNode_ptr_64_7c312::ctor::<{ base_kInlineSize_092cb }>(old_leaves);
        let _old_leaves = rt::guard(old_leaves);
        Self::CollectLeaves((*this).root_, old_leaves);
        rt::local!(out_leaves, base_SmallVector_LeafNode_ptr_64_7c312);
        base_SmallVector_LeafNode_ptr_64_7c312::ctor::<{ base_kInlineSize_092cb }>(out_leaves);
        let _out_leaves = rt::guard(out_leaves);
        let mut tree_detached = false;
        let mut leaf_idx: usize = 0;
        let mut ensure_detached = KnaMap_58f6_DestructivelyMergeWith_DefaultMergeFunc_882d_Lambda_662 {
            tree_detached: &raw mut tree_detached,
            old_leaves,
            this_: this,
            out_leaves,
            leaf_idx: &raw mut leaf_idx,
            _of: std::marker::PhantomData,
        };
        let mut new_total_size: usize = 0;
        while leaf_idx < base_SmallVector_LeafNode_ptr_64_7c312::size(old_leaves) {
            'next: {
                let mut leaf = *base_SmallVector_LeafNode_ptr_64_7c312::op_index(old_leaves, leaf_idx);
                let old_count = (*leaf).base.num_keys as usize;
                let first_k = KnaMap_58f6_LeafNode::key(leaf, 0);
                while KnaMap_58f6_const_iterator::op_ne(&raw const rhs_it, &raw const rhs_end)
                    && __Cr_op_lt_strong_ordering__CmpUnspecifiedParam_a8185(
                        op_cmp_ValueNode_ptr_1701(
                            (*KnaMap_58f6_const_iterator::op_arrow(&raw const rhs_it)).first,
                            *first_k,
                        ),
                        _CmpUnspecifiedParam { _empty: 0 },
                    )
                {
                    KnaMap_58f6_const_iterator::maglev_op_inc_3243d(&raw mut rhs_it);
                }
                if KnaMap_58f6_const_iterator::op_ne(&raw const rhs_it, &raw const rhs_end)
                    && KnaMap_58f6_const_iterator::CurrentLeaf(&raw const rhs_it) == leaf as *const KnaMap_58f6_LeafNode
                    && Self::CanSkipSharedRange::<*mut __Cr_pair_0767_40767, DefaultMergeFunc>(
                        KnaMap_58f6_LeafNode::entries(leaf),
                        KnaMap_58f6_LeafNode::entries(leaf).add(old_count),
                        *merge,
                    )
                {
                    KnaMap_58f6_const_iterator::maglev_SkipCurrentLeaf_88027(&raw mut rhs_it);
                    new_total_size = new_total_size.wrapping_add(old_count);
                    if tree_detached {
                        Self::maglev_AppendOrCoalesceLeaf_SmallVector_LeafNode_ptr_64_ref_LeafNode_ptr_9f6b3(
                            this, out_leaves, leaf,
                        );
                    }
                    break 'next;
                }
                let write_idx = KnaMap_58f6_DestructivelyMergeWith_DefaultMergeFunc_882d_Lambda_567::maglev_call_Lambda_LeafNode_ptr_ref_bool_Lambda_ref_const_567_115b6(&raw const process_leaf, &raw mut leaf, tree_detached && (*leaf).base.ref_count == 1, &mut KnaMap_58f6_DestructivelyMergeWith_DefaultMergeFunc_882d_Lambda_694 { ensure_detached: &raw mut ensure_detached, this_: this, _of: std::marker::PhantomData });
                if write_idx == 0 {
                    KnaMap_58f6_DestructivelyMergeWith_DefaultMergeFunc_882d_Lambda_662::maglev_call_const_96335(
                        &raw const ensure_detached,
                    );
                    Self::Release(this, leaf as *mut KnaMap_58f6_TreeNodeBase);
                    break 'next;
                }
                if write_idx < old_count {
                    (*leaf).base.num_keys = write_idx as u16;
                }
                new_total_size = new_total_size.wrapping_add(write_idx);
                if tree_detached {
                    Self::maglev_AppendOrCoalesceLeaf_SmallVector_LeafNode_ptr_64_ref_LeafNode_ptr_9f6b3(
                        this, out_leaves, leaf,
                    );
                }
            }
            leaf_idx = leaf_idx.wrapping_add(1);
        }
        if !tree_detached {
            return;
        }
        Self::BuildTreeFromLeaves(this, out_leaves, new_total_size);
    }

    #[inline]
    pub unsafe fn FindChildIndex_pair_ValueNode_ptr_ValueNode_ptr_ref(
        node: *const KnaMap_58f6_InternalNode,
        k: *const pair<*mut ValueNode, *mut ValueNode>,
    ) -> usize {
        let mut i: usize = 0;
        let count = (*node).base.num_keys as usize;
        let keys = KnaMap_58f6_InternalNode::keys_const(node);
        while i < count
            && !__Cr_op_lt_strong_ordering__CmpUnspecifiedParam_a8185(
                op_cmp_ValueNode_ptr_1701(*k, *keys.add(i)),
                _CmpUnspecifiedParam { _empty: 0 },
            )
        {
            i = i.wrapping_add(1);
        }
        i
    }

    #[inline]
    pub unsafe fn LowerBound_pair_ValueNode_ptr_ValueNode_ptr_ref(
        leaf: *const KnaMap_58f6_LeafNode,
        k: *const pair<*mut ValueNode, *mut ValueNode>,
    ) -> usize {
        let mut i: usize = 0;
        let count = (*leaf).base.num_keys as usize;
        let entries = KnaMap_58f6_LeafNode::entries_const(leaf);
        while i < count
            && __Cr_op_lt_strong_ordering__CmpUnspecifiedParam_a8185(
                op_cmp_ValueNode_ptr_1701((*entries.add(i)).first, *k),
                _CmpUnspecifiedParam { _empty: 0 },
            )
        {
            i = i.wrapping_add(1);
        }
        i
    }

    #[inline]
    pub unsafe fn FindConstIterator_pair_ValueNode_ptr_ValueNode_ptr_ref(
        this: *const Self,
        k: *const pair<*mut ValueNode, *mut ValueNode>,
    ) -> KnaMap_58f6_const_iterator {
        if (*this).root_.is_null() {
            return {
                rt::local!(v_1, KnaMap_58f6_const_iterator);
                KnaMap_58f6_const_iterator::ctor(v_1);
                *v_1
            };
        }
        let mut curr = (*this).root_ as *const KnaMap_58f6_TreeNodeBase;
        while !(*curr).is_leaf {
            let internal = curr as *const KnaMap_58f6_InternalNode;
            curr = *(&raw const (*internal).children as *const *mut KnaMap_58f6_TreeNodeBase)
                .add(Self::FindChildIndex_pair_ValueNode_ptr_ValueNode_ptr_ref(internal, k));
        }
        let leaf = curr as *const KnaMap_58f6_LeafNode;
        let pos = Self::LowerBound_pair_ValueNode_ptr_ValueNode_ptr_ref(leaf, k);
        if pos < (*leaf).base.num_keys as usize && op_eq_ValueNode_ptr_daa7(*KnaMap_58f6_LeafNode::key(leaf, pos), *k) {
            return {
                rt::local!(v_2, KnaMap_58f6_const_iterator);
                KnaMap_58f6_const_iterator::ctor_LeafNode_ptr(v_2, leaf, pos as u16);
                *v_2
            };
        }
        {
            rt::local!(v_3, KnaMap_58f6_const_iterator);
            KnaMap_58f6_const_iterator::ctor(v_3);
            *v_3
        }
    }

    #[inline]
    pub unsafe fn FindMutableEntry_pair_ValueNode_ptr_ValueNode_ptr_ref(
        this: *mut Self,
        k: *const pair<*mut ValueNode, *mut ValueNode>,
    ) -> *mut __Cr_pair_0767_40767 {
        if (*this).root_.is_null() {
            return std::ptr::null_mut::<__Cr_pair_0767_40767>();
        }
        rt::local!(path, [KnaMap_58f6_PathEntry; kMaxDepth]);
        let mut depth: usize = 0;
        let mut curr = (*this).root_;
        while !(*curr).is_leaf {
            let internal = curr as *mut KnaMap_58f6_InternalNode;
            let idx = Self::FindChildIndex_pair_ValueNode_ptr_ValueNode_ptr_ref(internal, k);
            *(path as *mut KnaMap_58f6_PathEntry).add(depth) =
                KnaMap_58f6_PathEntry { parent: internal, child_idx: idx as u16, _of: std::marker::PhantomData };
            depth = depth.wrapping_add(1);
            curr = *(&raw mut (*internal).children as *mut *mut KnaMap_58f6_TreeNodeBase).add(idx);
        }
        let mut leaf = curr as *mut KnaMap_58f6_LeafNode;
        let pos = Self::LowerBound_pair_ValueNode_ptr_ValueNode_ptr_ref(leaf, k);
        if pos == (*leaf).base.num_keys as usize || !op_eq_ValueNode_ptr_daa7(*KnaMap_58f6_LeafNode::key(leaf, pos), *k)
        {
            return std::ptr::null_mut::<__Cr_pair_0767_40767>();
        }
        leaf = Self::UnsharePathToLeaf(this, path as *mut KnaMap_58f6_PathEntry, depth, leaf);
        KnaMap_58f6_LeafNode::entries(leaf).add(pos)
    }

    #[inline]
    pub unsafe fn InsertIntoNonFullLeaf_LoadFixedArrayElement_ptr_ref(
        leaf: *mut KnaMap_58f6_LeafNode,
        pos: usize,
        k: *const pair<*mut ValueNode, *mut ValueNode>,
        args: *mut *mut LoadFixedArrayElement,
    ) -> *mut __Cr_pair_0767_40767 {
        let entries = KnaMap_58f6_LeafNode::entries(leaf);
        let count = (*leaf).base.num_keys as usize;
        if pos < count {
            rt::new_at(entries.add(count), *entries.add(count.wrapping_sub(1)));
            let mut i = count.wrapping_sub(1);
            while i > pos {
                __Cr_pair_0767_40767::op_assign_pair_0767_ref(entries.add(i), entries.add(i.wrapping_sub(1)));
                i = i.wrapping_sub(1);
            }
        }
        let res = rt::new_at(
            entries.add(pos),
            __Cr_pair_0767_40767::new_1c01(
                piecewise_construct,
                __Cr_forward_as_tuple_T_1154_3845f::<*const pair<*mut ValueNode, *mut ValueNode>>(k),
                __Cr_forward_as_tuple_T_1154_3845f::<*mut *mut LoadFixedArrayElement>(args),
            ),
        );
        (*leaf).base.num_keys = count.wrapping_add(1) as u16;
        res
    }

    #[inline]
    pub unsafe fn InsertIntoNonFullLeaf_ValueNode_ptr_ref_pair_ValueNode_ptr_ValueNode_ptr_ref(
        leaf: *mut KnaMap_58f6_LeafNode,
        pos: usize,
        k: *const pair<*mut ValueNode, *mut ValueNode>,
        args: *const *mut ValueNode,
    ) -> *mut __Cr_pair_0767_40767 {
        let entries = KnaMap_58f6_LeafNode::entries(leaf);
        let count = (*leaf).base.num_keys as usize;
        if pos < count {
            rt::new_at(entries.add(count), *entries.add(count.wrapping_sub(1)));
            let mut i = count.wrapping_sub(1);
            while i > pos {
                __Cr_pair_0767_40767::op_assign_pair_0767_ref(entries.add(i), entries.add(i.wrapping_sub(1)));
                i = i.wrapping_sub(1);
            }
        }
        let res = rt::new_at(
            entries.add(pos),
            __Cr_pair_0767_40767::__Cr_new_piecewise_construct_t_T_T_213_e139f(
                piecewise_construct,
                __Cr_forward_as_tuple_T_1154_3845f::<*const pair<*mut ValueNode, *mut ValueNode>>(k),
                __Cr_forward_as_tuple_T_1154_3845f::<*const *mut ValueNode>(args),
            ),
        );
        (*leaf).base.num_keys = count.wrapping_add(1) as u16;
        res
    }

    #[inline]
    pub unsafe fn InsertImpl_LoadFixedArrayElement_ptr_ref(
        this: *mut Self,
        k: *const pair<*mut ValueNode, *mut ValueNode>,
        args: *mut *mut LoadFixedArrayElement,
    ) -> pair<*mut __Cr_pair_0767_40767, bool> {
        if (*this).root_.is_null() {
            let mut leaf = Self::AllocLeaf(this);
            let res = Self::InsertIntoNonFullLeaf_LoadFixedArrayElement_ptr_ref(leaf, 0, k, args);
            (*this).root_ = leaf as *mut KnaMap_58f6_TreeNodeBase;
            (*this).size_ = 1;
            return pair::<*mut __Cr_pair_0767_40767, bool>::__Cr_new_T_T_155_a811d(res, true);
        }
        rt::local!(path, [KnaMap_58f6_PathEntry; kMaxDepth]);
        let mut depth: usize = 0;
        let mut curr = (*this).root_;
        while !(*curr).is_leaf {
            let internal = curr as *mut KnaMap_58f6_InternalNode;
            let idx = Self::FindChildIndex_pair_ValueNode_ptr_ValueNode_ptr_ref(internal, k);
            *(path as *mut KnaMap_58f6_PathEntry).add(depth) =
                KnaMap_58f6_PathEntry { parent: internal, child_idx: idx as u16, _of: std::marker::PhantomData };
            depth = depth.wrapping_add(1);
            curr = *(&raw mut (*internal).children as *mut *mut KnaMap_58f6_TreeNodeBase).add(idx);
        }
        let mut leaf = curr as *mut KnaMap_58f6_LeafNode;
        let pos = Self::LowerBound_pair_ValueNode_ptr_ValueNode_ptr_ref(leaf, k);
        leaf = Self::UnsharePathToLeaf(this, path as *mut KnaMap_58f6_PathEntry, depth, leaf);
        if pos < (*leaf).base.num_keys as usize && op_eq_ValueNode_ptr_daa7(*KnaMap_58f6_LeafNode::key(leaf, pos), *k) {
            return pair::<*mut __Cr_pair_0767_40767, bool>::__Cr_new_T_T_155_a811d(
                KnaMap_58f6_LeafNode::entries(leaf).add(pos),
                false,
            );
        }
        (*this).size_ = (*this).size_.wrapping_add(1);
        if (*leaf).base.num_keys < 8 {
            return pair::<*mut __Cr_pair_0767_40767, bool>::__Cr_new_T_T_155_a811d(
                Self::InsertIntoNonFullLeaf_LoadFixedArrayElement_ptr_ref(leaf, pos, k, args),
                true,
            );
        }
        // Split full leaf into `leaf` (left) and `right`.
        let right = Self::AllocLeaf(this);
        let left_entries = KnaMap_58f6_LeafNode::entries(leaf);
        let right_entries = KnaMap_58f6_LeafNode::entries(right);
        let inserted_ptr: *mut __Cr_pair_0767_40767 = if pos <= kMinKeys {
            for i in 0..kMinKeys {
                rt::new_at(right_entries.add(i), *left_entries.add(kMinKeys.wrapping_add(i)));
            }
            (*right).base.num_keys = kMinKeys as u16;
            (*leaf).base.num_keys = kMinKeys as u16;
            Self::InsertIntoNonFullLeaf_LoadFixedArrayElement_ptr_ref(leaf, pos, k, args)
        } else {
            let kSplit = kMinKeys + 1;
            let kRightInitial: usize = 8 - (kMinKeys + 1);
            for i in 0..kRightInitial {
                rt::new_at(right_entries.add(i), *left_entries.add(kSplit.wrapping_add(i)));
            }
            (*leaf).base.num_keys = kSplit as u16;
            (*right).base.num_keys = kRightInitial as u16;
            Self::InsertIntoNonFullLeaf_LoadFixedArrayElement_ptr_ref(right, pos.wrapping_sub(kSplit), k, args)
        };
        let mut up_key = *KnaMap_58f6_LeafNode::key(right, 0);
        let mut up_child = right as *mut KnaMap_58f6_TreeNodeBase;
        let mut d = (depth as i32).wrapping_sub(1);
        while d >= 0 {
            {
                let parent = (*(path as *mut KnaMap_58f6_PathEntry).offset(d as isize)).parent;
                let idx = (*(path as *mut KnaMap_58f6_PathEntry).offset(d as isize)).child_idx as usize;
                let p_count = (*parent).base.num_keys as usize;
                if p_count < 8 {
                    let p_keys = KnaMap_58f6_InternalNode::keys(parent);
                    let mut i = p_count;
                    while i > idx {
                        Self::SetKey(parent, i, *p_keys.add(i.wrapping_sub(1)));
                        *(&raw mut (*parent).children as *mut *mut KnaMap_58f6_TreeNodeBase).add(i.wrapping_add(1)) =
                            *(&raw mut (*parent).children as *mut *mut KnaMap_58f6_TreeNodeBase).add(i);
                        i = i.wrapping_sub(1);
                    }
                    Self::SetKey(parent, idx, up_key);
                    *(&raw mut (*parent).children as *mut *mut KnaMap_58f6_TreeNodeBase).add(idx.wrapping_add(1)) =
                        up_child;
                    (*parent).base.num_keys = p_count.wrapping_add(1) as u16;
                    return pair::<*mut __Cr_pair_0767_40767, bool>::__Cr_new_T_T_155_a811d(inserted_ptr, true);
                }
                // Split full InternalNode `parent`.
                rt::local!(tmp_keys_buf, rt::Align8<[i8; 144]>);
                let tmp_keys = launder::<*mut pair<*mut ValueNode, *mut ValueNode>>(
                    &raw mut (*tmp_keys_buf).0 as *mut pair<*mut ValueNode, *mut ValueNode>,
                );
                rt::local!(tmp_children, [*mut KnaMap_58f6_TreeNodeBase; 10]);
                let p_keys = KnaMap_58f6_InternalNode::keys(parent) as *const pair<*mut ValueNode, *mut ValueNode>;
                for i in 0..idx {
                    rt::new_at(tmp_keys.add(i), *p_keys.add(i));
                    *(tmp_children as *mut *mut KnaMap_58f6_TreeNodeBase).add(i) =
                        *(&raw mut (*parent).children as *mut *mut KnaMap_58f6_TreeNodeBase).add(i);
                }
                *(tmp_children as *mut *mut KnaMap_58f6_TreeNodeBase).add(idx) =
                    *(&raw mut (*parent).children as *mut *mut KnaMap_58f6_TreeNodeBase).add(idx);
                rt::new_at(tmp_keys.add(idx), up_key);
                *(tmp_children as *mut *mut KnaMap_58f6_TreeNodeBase).add(idx.wrapping_add(1)) = up_child;
                for i in idx..8 {
                    rt::new_at(tmp_keys.add(i.wrapping_add(1)), *p_keys.add(i));
                    *(tmp_children as *mut *mut KnaMap_58f6_TreeNodeBase).add(i.wrapping_add(2)) =
                        *(&raw mut (*parent).children as *mut *mut KnaMap_58f6_TreeNodeBase).add(i.wrapping_add(1));
                }
                (*parent).base.num_keys = kMinKeys as u16;
                for i in 0..kMinKeys {
                    Self::SetKey(parent, i, *tmp_keys.add(i));
                    *(&raw mut (*parent).children as *mut *mut KnaMap_58f6_TreeNodeBase).add(i) =
                        *(tmp_children as *mut *mut KnaMap_58f6_TreeNodeBase).add(i);
                }
                (*parent).children[4] = (*tmp_children)[4];
                let right_internal = Self::AllocInternal(this);
                (*right_internal).base.num_keys = kMinKeys as u16;
                for i in 0..kMinKeys {
                    Self::SetKey(right_internal, i, *tmp_keys.add((kMinKeys + 1).wrapping_add(i)));
                    *(&raw mut (*right_internal).children as *mut *mut KnaMap_58f6_TreeNodeBase).add(i) =
                        *(tmp_children as *mut *mut KnaMap_58f6_TreeNodeBase).add((kMinKeys + 1).wrapping_add(i));
                }
                (*right_internal).children[4] = (*tmp_children)[9];
                pair::<*mut ValueNode, *mut ValueNode>::__Cr_op_assign_T_137b1(&raw mut up_key, tmp_keys.add(kMinKeys));
                up_child = right_internal as *mut KnaMap_58f6_TreeNodeBase;
            }
            d = d.wrapping_sub(1);
        }
        let _cmp = CmpLTImpl_usize_usize(depth.wrapping_add(1), kMaxDepth);
        rt::check!(_cmp, V8_Fatal, c"depth + 1 < kMaxDepth");
        let new_root = Self::AllocInternal(this);
        (*new_root).base.num_keys = 1;
        Self::SetKey(new_root, 0, up_key);
        (*new_root).children[0] = (*this).root_;
        (*new_root).children[1] = up_child;
        (*this).root_ = new_root as *mut KnaMap_58f6_TreeNodeBase;
        pair::<*mut __Cr_pair_0767_40767, bool>::__Cr_new_T_T_155_a811d(inserted_ptr, true)
    }

    #[inline]
    pub unsafe fn InsertImpl_ValueNode_ptr_ref_pair_ValueNode_ptr_ValueNode_ptr_ref(
        this: *mut Self,
        k: *const pair<*mut ValueNode, *mut ValueNode>,
        args: *const *mut ValueNode,
    ) -> pair<*mut __Cr_pair_0767_40767, bool> {
        if (*this).root_.is_null() {
            let mut leaf = Self::AllocLeaf(this);
            let res =
                Self::InsertIntoNonFullLeaf_ValueNode_ptr_ref_pair_ValueNode_ptr_ValueNode_ptr_ref(leaf, 0, k, args);
            (*this).root_ = leaf as *mut KnaMap_58f6_TreeNodeBase;
            (*this).size_ = 1;
            return pair::<*mut __Cr_pair_0767_40767, bool>::__Cr_new_T_T_155_a811d(res, true);
        }
        rt::local!(path, [KnaMap_58f6_PathEntry; kMaxDepth]);
        let mut depth: usize = 0;
        let mut curr = (*this).root_;
        while !(*curr).is_leaf {
            let internal = curr as *mut KnaMap_58f6_InternalNode;
            let idx = Self::FindChildIndex_pair_ValueNode_ptr_ValueNode_ptr_ref(internal, k);
            *(path as *mut KnaMap_58f6_PathEntry).add(depth) =
                KnaMap_58f6_PathEntry { parent: internal, child_idx: idx as u16, _of: std::marker::PhantomData };
            depth = depth.wrapping_add(1);
            curr = *(&raw mut (*internal).children as *mut *mut KnaMap_58f6_TreeNodeBase).add(idx);
        }
        let mut leaf = curr as *mut KnaMap_58f6_LeafNode;
        let pos = Self::LowerBound_pair_ValueNode_ptr_ValueNode_ptr_ref(leaf, k);
        leaf = Self::UnsharePathToLeaf(this, path as *mut KnaMap_58f6_PathEntry, depth, leaf);
        if pos < (*leaf).base.num_keys as usize && op_eq_ValueNode_ptr_daa7(*KnaMap_58f6_LeafNode::key(leaf, pos), *k) {
            return pair::<*mut __Cr_pair_0767_40767, bool>::__Cr_new_T_T_155_a811d(
                KnaMap_58f6_LeafNode::entries(leaf).add(pos),
                false,
            );
        }
        (*this).size_ = (*this).size_.wrapping_add(1);
        if (*leaf).base.num_keys < 8 {
            return pair::<*mut __Cr_pair_0767_40767, bool>::__Cr_new_T_T_155_a811d(
                Self::InsertIntoNonFullLeaf_ValueNode_ptr_ref_pair_ValueNode_ptr_ValueNode_ptr_ref(leaf, pos, k, args),
                true,
            );
        }
        // Split full leaf into `leaf` (left) and `right`.
        let right = Self::AllocLeaf(this);
        let left_entries = KnaMap_58f6_LeafNode::entries(leaf);
        let right_entries = KnaMap_58f6_LeafNode::entries(right);
        let inserted_ptr: *mut __Cr_pair_0767_40767 = if pos <= kMinKeys {
            for i in 0..kMinKeys {
                rt::new_at(right_entries.add(i), *left_entries.add(kMinKeys.wrapping_add(i)));
            }
            (*right).base.num_keys = kMinKeys as u16;
            (*leaf).base.num_keys = kMinKeys as u16;
            Self::InsertIntoNonFullLeaf_ValueNode_ptr_ref_pair_ValueNode_ptr_ValueNode_ptr_ref(leaf, pos, k, args)
        } else {
            let kSplit = kMinKeys + 1;
            let kRightInitial: usize = 8 - (kMinKeys + 1);
            for i in 0..kRightInitial {
                rt::new_at(right_entries.add(i), *left_entries.add(kSplit.wrapping_add(i)));
            }
            (*leaf).base.num_keys = kSplit as u16;
            (*right).base.num_keys = kRightInitial as u16;
            Self::InsertIntoNonFullLeaf_ValueNode_ptr_ref_pair_ValueNode_ptr_ValueNode_ptr_ref(
                right,
                pos.wrapping_sub(kSplit),
                k,
                args,
            )
        };
        let mut up_key = *KnaMap_58f6_LeafNode::key(right, 0);
        let mut up_child = right as *mut KnaMap_58f6_TreeNodeBase;
        let mut d = (depth as i32).wrapping_sub(1);
        while d >= 0 {
            {
                let parent = (*(path as *mut KnaMap_58f6_PathEntry).offset(d as isize)).parent;
                let idx = (*(path as *mut KnaMap_58f6_PathEntry).offset(d as isize)).child_idx as usize;
                let p_count = (*parent).base.num_keys as usize;
                if p_count < 8 {
                    let p_keys = KnaMap_58f6_InternalNode::keys(parent);
                    let mut i = p_count;
                    while i > idx {
                        Self::SetKey(parent, i, *p_keys.add(i.wrapping_sub(1)));
                        *(&raw mut (*parent).children as *mut *mut KnaMap_58f6_TreeNodeBase).add(i.wrapping_add(1)) =
                            *(&raw mut (*parent).children as *mut *mut KnaMap_58f6_TreeNodeBase).add(i);
                        i = i.wrapping_sub(1);
                    }
                    Self::SetKey(parent, idx, up_key);
                    *(&raw mut (*parent).children as *mut *mut KnaMap_58f6_TreeNodeBase).add(idx.wrapping_add(1)) =
                        up_child;
                    (*parent).base.num_keys = p_count.wrapping_add(1) as u16;
                    return pair::<*mut __Cr_pair_0767_40767, bool>::__Cr_new_T_T_155_a811d(inserted_ptr, true);
                }
                // Split full InternalNode `parent`.
                rt::local!(tmp_keys_buf, rt::Align8<[i8; 144]>);
                let tmp_keys = launder::<*mut pair<*mut ValueNode, *mut ValueNode>>(
                    &raw mut (*tmp_keys_buf).0 as *mut pair<*mut ValueNode, *mut ValueNode>,
                );
                rt::local!(tmp_children, [*mut KnaMap_58f6_TreeNodeBase; 10]);
                let p_keys = KnaMap_58f6_InternalNode::keys(parent) as *const pair<*mut ValueNode, *mut ValueNode>;
                for i in 0..idx {
                    rt::new_at(tmp_keys.add(i), *p_keys.add(i));
                    *(tmp_children as *mut *mut KnaMap_58f6_TreeNodeBase).add(i) =
                        *(&raw mut (*parent).children as *mut *mut KnaMap_58f6_TreeNodeBase).add(i);
                }
                *(tmp_children as *mut *mut KnaMap_58f6_TreeNodeBase).add(idx) =
                    *(&raw mut (*parent).children as *mut *mut KnaMap_58f6_TreeNodeBase).add(idx);
                rt::new_at(tmp_keys.add(idx), up_key);
                *(tmp_children as *mut *mut KnaMap_58f6_TreeNodeBase).add(idx.wrapping_add(1)) = up_child;
                for i in idx..8 {
                    rt::new_at(tmp_keys.add(i.wrapping_add(1)), *p_keys.add(i));
                    *(tmp_children as *mut *mut KnaMap_58f6_TreeNodeBase).add(i.wrapping_add(2)) =
                        *(&raw mut (*parent).children as *mut *mut KnaMap_58f6_TreeNodeBase).add(i.wrapping_add(1));
                }
                (*parent).base.num_keys = kMinKeys as u16;
                for i in 0..kMinKeys {
                    Self::SetKey(parent, i, *tmp_keys.add(i));
                    *(&raw mut (*parent).children as *mut *mut KnaMap_58f6_TreeNodeBase).add(i) =
                        *(tmp_children as *mut *mut KnaMap_58f6_TreeNodeBase).add(i);
                }
                (*parent).children[4] = (*tmp_children)[4];
                let right_internal = Self::AllocInternal(this);
                (*right_internal).base.num_keys = kMinKeys as u16;
                for i in 0..kMinKeys {
                    Self::SetKey(right_internal, i, *tmp_keys.add((kMinKeys + 1).wrapping_add(i)));
                    *(&raw mut (*right_internal).children as *mut *mut KnaMap_58f6_TreeNodeBase).add(i) =
                        *(tmp_children as *mut *mut KnaMap_58f6_TreeNodeBase).add((kMinKeys + 1).wrapping_add(i));
                }
                (*right_internal).children[4] = (*tmp_children)[9];
                pair::<*mut ValueNode, *mut ValueNode>::__Cr_op_assign_T_137b1(&raw mut up_key, tmp_keys.add(kMinKeys));
                up_child = right_internal as *mut KnaMap_58f6_TreeNodeBase;
            }
            d = d.wrapping_sub(1);
        }
        let _cmp = CmpLTImpl_usize_usize(depth.wrapping_add(1), kMaxDepth);
        rt::check!(_cmp, V8_Fatal, c"depth + 1 < kMaxDepth");
        let new_root = Self::AllocInternal(this);
        (*new_root).base.num_keys = 1;
        Self::SetKey(new_root, 0, up_key);
        (*new_root).children[0] = (*this).root_;
        (*new_root).children[1] = up_child;
        (*this).root_ = new_root as *mut KnaMap_58f6_TreeNodeBase;
        pair::<*mut __Cr_pair_0767_40767, bool>::__Cr_new_T_T_155_a811d(inserted_ptr, true)
    }

    #[inline]
    pub unsafe fn maglev_AppendOrCoalesceLeaf_SmallVector_LeafNode_ptr_64_ref_LeafNode_ptr_9f6b3(
        this: *mut Self,
        out_leaves: *mut base_SmallVector_LeafNode_ptr_64_7c312,
        mut leaf: *mut KnaMap_58f6_LeafNode,
    ) {
        if base_SmallVector_LeafNode_ptr_64_7c312::empty(out_leaves) {
            base_SmallVector_LeafNode_ptr_64_7c312::push_back(out_leaves, leaf);
            return;
        }
        let mut prev = *base_SmallVector_LeafNode_ptr_64_7c312::back(out_leaves);
        if (*prev).base.num_keys as usize >= kMinKeys && (*leaf).base.num_keys as usize >= kMinKeys {
            base_SmallVector_LeafNode_ptr_64_7c312::push_back(out_leaves, leaf);
            return;
        }
        if (*prev).base.ref_count > 1 {
            prev = Self::UnshareLeaf(this, prev);
            *base_SmallVector_LeafNode_ptr_64_7c312::back(out_leaves) = prev;
        }
        let prev_count = (*prev).base.num_keys as usize;
        let leaf_count = (*leaf).base.num_keys as usize;
        let total = prev_count.wrapping_add(leaf_count);
        let prev_entries = KnaMap_58f6_LeafNode::entries(prev);
        if total <= 8 {
            if (*leaf).base.ref_count == 1 {
                let leaf_entries = KnaMap_58f6_LeafNode::entries(leaf);
                for i in 0..leaf_count {
                    rt::new_at(prev_entries.add(prev_count.wrapping_add(i)), *leaf_entries.add(i));
                }
            } else {
                let leaf_entries = KnaMap_58f6_LeafNode::entries(leaf) as *const __Cr_pair_0767_40767;
                for i in 0..leaf_count {
                    rt::new_at(prev_entries.add(prev_count.wrapping_add(i)), *leaf_entries.add(i));
                }
            }
            (*prev).base.num_keys = total as u16;
            Self::Release(this, leaf as *mut KnaMap_58f6_TreeNodeBase);
            return;
        }
        if (*leaf).base.ref_count > 1 {
            leaf = Self::UnshareLeaf(this, leaf);
        }
        let leaf_entries = KnaMap_58f6_LeafNode::entries(leaf);
        let target_prev = total / 2;
        if prev_count < target_prev {
            let move_count = target_prev.wrapping_sub(prev_count);
            for i in 0..move_count {
                rt::new_at(prev_entries.add(prev_count.wrapping_add(i)), *leaf_entries.add(i));
            }
            for i in 0..leaf_count.wrapping_sub(move_count) {
                __Cr_pair_0767_40767::op_assign_pair_0767_ref(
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
                let dst_idx = i.wrapping_sub(1);
                let src_idx = dst_idx.wrapping_sub(move_count);
                if dst_idx >= leaf_count {
                    rt::new_at(leaf_entries.add(dst_idx), *leaf_entries.add(src_idx));
                } else {
                    __Cr_pair_0767_40767::op_assign_pair_0767_ref(leaf_entries.add(dst_idx), leaf_entries.add(src_idx));
                }
                i = i.wrapping_sub(1);
            }
            for i in 0..move_count {
                if i >= leaf_count {
                    rt::new_at(leaf_entries.add(i), *prev_entries.add(target_prev.wrapping_add(i)));
                } else {
                    __Cr_pair_0767_40767::op_assign_pair_0767_ref(
                        leaf_entries.add(i),
                        prev_entries.add(target_prev.wrapping_add(i)),
                    );
                }
            }
            (*prev).base.num_keys = target_prev as u16;
            (*leaf).base.num_keys = leaf_count.wrapping_add(move_count) as u16;
        }
        base_SmallVector_LeafNode_ptr_64_7c312::push_back(out_leaves, leaf);
    }
}

impl<Value: Copy, const N: usize> maglev_KnaMap_a6f8b<i32, Value, N> {
    #[inline]
    pub unsafe fn find_const(
        this: *const Self,
        k: *const i32,
    ) -> KnaMap_const_iterator<i32, Value, 4, N, maglev_KnaMap_InternalNode_a30cf<i32, Value>> {
        Self::FindConstIterator(this, k)
    }

    #[inline]
    pub unsafe fn contains(this: *const Self, k: *const i32) -> bool { !Self::FindEntry(this, k).is_null() }

    #[inline]
    pub unsafe fn FindChildIndex(node: *const maglev_KnaMap_InternalNode_a30cf<i32, Value>, k: *const i32) -> usize {
        let mut i: usize = 0;
        let count = (*node).base.num_keys as usize;
        let keys = maglev_KnaMap_InternalNode_a30cf::<i32, Value>::keys_const(node);
        while i < count && *k >= *keys.add(i) {
            i = i.wrapping_add(1);
        }
        i
    }

    #[inline]
    pub unsafe fn LowerBound(leaf: *const KnaMap_LeafNode<i32, Value, 4, N>, k: *const i32) -> usize {
        let mut i: usize = 0;
        let count = (*leaf).base.num_keys as usize;
        let entries = KnaMap_LeafNode::<i32, Value, 4, N>::entries_const(leaf);
        while i < count && (*entries.add(i)).first < *k {
            i = i.wrapping_add(1);
        }
        i
    }

    #[inline]
    pub unsafe fn FindConstIterator(
        this: *const Self,
        k: *const i32,
    ) -> KnaMap_const_iterator<i32, Value, 4, N, maglev_KnaMap_InternalNode_a30cf<i32, Value>> {
        if (*this).root_.is_null() {
            return {
                rt::local!(v_1, KnaMap_const_iterator<i32, Value, 4, N, maglev_KnaMap_InternalNode_a30cf<i32, Value>>);
                KnaMap_const_iterator::<i32, Value, 4, N, maglev_KnaMap_InternalNode_a30cf<i32, Value>>::ctor(v_1);
                *v_1
            };
        }
        let mut curr = (*this).root_ as *const KnaMap_TreeNodeBase<i32, Value, 4>;
        while !(*curr).is_leaf {
            let internal = curr as *const maglev_KnaMap_InternalNode_a30cf<i32, Value>;
            curr = *(&raw const (*internal).children as *const *mut KnaMap_TreeNodeBase<i32, Value, 4>)
                .add(Self::FindChildIndex(internal, k));
        }
        let leaf = curr as *const KnaMap_LeafNode<i32, Value, 4, N>;
        let pos = Self::LowerBound(leaf, k);
        if pos < (*leaf).base.num_keys as usize && *KnaMap_LeafNode::<i32, Value, 4, N>::key(leaf, pos) == *k {
            return {
                rt::local!(v_2, KnaMap_const_iterator<i32, Value, 4, N, maglev_KnaMap_InternalNode_a30cf<i32, Value>>);
                KnaMap_const_iterator::<i32, Value, 4, N, maglev_KnaMap_InternalNode_a30cf<i32, Value>>::ctor_LeafNode_ptr(v_2, leaf, pos as u16);
                *v_2
            };
        }
        {
            rt::local!(v_3, KnaMap_const_iterator<i32, Value, 4, N, maglev_KnaMap_InternalNode_a30cf<i32, Value>>);
            KnaMap_const_iterator::<i32, Value, 4, N, maglev_KnaMap_InternalNode_a30cf<i32, Value>>::ctor(v_3);
            *v_3
        }
    }

    #[inline]
    pub unsafe fn FindEntry(this: *const Self, k: *const i32) -> *const pair<i32, Value> {
        let it = Self::FindConstIterator(this, k);
        if KnaMap_const_iterator::<i32, Value, 4, N, maglev_KnaMap_InternalNode_a30cf<i32, Value>>::op_ne(
            &raw const it,
            &Self::end(this),
        ) {
            KnaMap_const_iterator::<i32, Value, 4, N, maglev_KnaMap_InternalNode_a30cf<i32, Value>>::op_deref(
                &raw const it,
            )
        } else {
            std::ptr::null::<pair<i32, Value>>()
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct KnaMap_erase_Lambda<Key, Value, const kMaxKeys: usize = 8> {
    pub k: *const Key,
    pub _of: std::marker::PhantomData<Value>,
}

pub type KnaMap_i32_i32_4_erase_Lambda = KnaMap_erase_Lambda<i32, i32, 4>;

impl<const kMaxKeys: usize> KnaMap_erase_Lambda<i32, i32, kMaxKeys> {
    #[inline]
    pub unsafe fn call(this: *const Self, key: i32, p2: *const i32) -> bool { key == *(*this).k }
}

impl KnaMap_erase_Lambda<tuple_ValueNode_ptr_i32, *mut ValueNode> {
    #[inline]
    pub unsafe fn call_tuple_ValueNode_ptr_i32_ref(
        this: *const Self,
        key: *const tuple_ValueNode_ptr_i32,
        p2: *const *mut ValueNode,
    ) -> bool {
        op_eq_ValueNode_ptr_51f4(key, (*this).k)
    }
}

impl KnaMap_erase_Lambda<u32, KnownNodeAspects_AvailableExpression> {
    #[inline]
    pub unsafe fn call_u32_ref(this: *const Self, key: u32, p2: *const KnownNodeAspects_AvailableExpression) -> bool {
        key == *(*this).k
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct KnaMap_RemapKeys_Lambda<Key, RemapKeyFn> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<(Key, RemapKeyFn)>,
}

pub type maglev_KnaMap_0f6e_RemapKeys_Lambda_Lambda_374_112c2 = KnaMap_RemapKeys_Lambda<
    tuple_ValueNode_ptr_i32,
    KnownNodeAspects_RemapPropertyAndContextNodes_Lambda_call_Lambda<
        false,
        *mut KnownNodeAspects_UnwrapIdentitiesAndPhisInKeys_Lambda_470,
    >,
>;

pub type maglev_KnaMap_0f6e_RemapKeys_Lambda_Lambda_374_189aa = KnaMap_RemapKeys_Lambda<
    tuple_ValueNode_ptr_i32,
    KnownNodeAspects_RemapPropertyAndContextNodes_Lambda_call_Lambda<
        true,
        *mut KnownNodeAspects_RemapLoopHeaderPhis_Lambda,
    >,
>;

pub type maglev_KnaMap_58f6_RemapKeys_Lambda_Lambda_374_53018 = KnaMap_RemapKeys_Lambda<
    pair<*mut ValueNode, *mut ValueNode>,
    KnownNodeAspects_RemapPropertyAndContextNodes_Lambda<true, *mut KnownNodeAspects_RemapLoopHeaderPhis_Lambda>,
>;

pub type maglev_KnaMap_58f6_RemapKeys_Lambda_Lambda_374_3825f = KnaMap_RemapKeys_Lambda<
    pair<*mut ValueNode, *mut ValueNode>,
    KnownNodeAspects_RemapPropertyAndContextNodes_Lambda<
        false,
        *mut KnownNodeAspects_UnwrapIdentitiesAndPhisInKeys_Lambda_470,
    >,
>;

impl<Key: Copy, RemapKeyFn: Copy> KnaMap_RemapKeys_Lambda<Key, RemapKeyFn> {
    #[inline]
    pub unsafe fn call(this: *const Self, dst: *mut *mut ValueNode, src: *mut ValueNode) { *dst = src; }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct KnaMap_EraseIf_Lambda_385<Key, Value, const kMaxKeys: usize, Pred> {
    pub pred: *mut Pred,
    pub _of: std::marker::PhantomData<(Key, Value)>,
}

pub type maglev_KnaMap_u32_AvailableExpression_EraseIf_Lambda_Lambda_385_63719 = KnaMap_EraseIf_Lambda_385<
    u32,
    KnownNodeAspects_AvailableExpression,
    8,
    KnaMap_erase_Lambda<u32, KnownNodeAspects_AvailableExpression>,
>;

pub type maglev_KnaMap_i32_i32_EraseIf_Lambda_Lambda_385_a0feb =
    KnaMap_EraseIf_Lambda_385<i32, i32, 8, KnaMap_erase_Lambda<i32, i32>>;

pub type KnaMap_58f6_EraseIf_Lambda_Lambda_385 = KnaMap_EraseIf_Lambda_385<
    pair<*mut ValueNode, *mut ValueNode>,
    *mut ValueNode,
    8,
    KnownNodeAspects_RemoveBackedgeNodesIf_Lambda_552,
>;

pub type maglev_KnaMap_ValueNode_ptr_ValueNode_ptr_EraseIf_Lambda_Lambda_385_a1f04 =
    KnaMap_EraseIf_Lambda_385<*mut ValueNode, *mut ValueNode, 8, KnownNodeAspects_ctor_Lambda_call_Lambda>;

pub type maglev_KnaMap_ValueNode_ptr_ValueNode_ptr_EraseIf_Lambda_Lambda_385_cca4a = KnaMap_EraseIf_Lambda_385<
    *mut ValueNode,
    *mut ValueNode,
    8,
    KnaMap_ValueNode_ptr_ValueNode_ptr_DestructivelyMergeWith_Lambda_ref_Lambda_ref_Lambda_537,
>;

pub type maglev_KnaMap_PropertyKey_959f_EraseIf_Lambda_Lambda_385_749e7 = KnaMap_EraseIf_Lambda_385<
    PropertyKey,
    maglev_KnaMap_0a1cf<*mut ValueNode, *mut ValueNode>,
    8,
    KnaMap_PropertyKey_959f_DestructivelyMergeWith_Lambda_ref_Lambda_ref_Lambda_537,
>;

pub type maglev_KnaMap_i32_i32_4_EraseIf_Lambda_Lambda_385_956d0 =
    KnaMap_EraseIf_Lambda_385<i32, i32, 4, KnaMap_i32_i32_4_erase_Lambda>;

pub type maglev_KnaMap_ValueNode_ptr_ValueNode_ptr_EraseIf_Lambda_Lambda_385_e8aae = KnaMap_EraseIf_Lambda_385<
    *mut ValueNode,
    *mut ValueNode,
    8,
    KnownNodeAspects_ClearUnstableNodeAspectsForElementsTransition_Lambda_700,
>;

pub type maglev_KnaMap_ValueNode_ptr_ValueNode_ptr_EraseIf_Lambda_Lambda_385_dceb2 =
    KnaMap_EraseIf_Lambda_385<*mut ValueNode, *mut ValueNode, 8, KnownNodeAspects_MergeForLoop_Lambda_call_Lambda_390>;

#[cfg(feature = "unittests")]
pub type maglev_KnaMap_i32_i32_4_EraseIf_Lambda_Lambda_385_07b64 =
    KnaMap_EraseIf_Lambda_385<i32, i32, 4, KnaMapTest_CopyOnWriteAndPoolFreelistReuse_Test_TestBody_Lambda_347>;

#[cfg(feature = "unittests")]
pub type maglev_KnaMap_i32_i32_4_EraseIf_Lambda_Lambda_385_566ed = KnaMap_EraseIf_Lambda_385<
    i32,
    i32,
    4,
    KnaMapTest_RunRandomizedDifferentialAgainstStdMap_Lambda_207<KnaMap_i32_i32_4>,
>;

pub type maglev_KnaMap_PropertyKey_959f_EraseIf_Lambda_Lambda_385_5231f = KnaMap_EraseIf_Lambda_385<
    PropertyKey,
    maglev_KnaMap_0a1cf<*mut ValueNode, *mut ValueNode>,
    8,
    KnownNodeAspects_ctor_Lambda_790,
>;

#[cfg(feature = "unittests")]
pub type maglev_KnaMap_i32_i32_4_EraseIf_Lambda_Lambda_385_bc2c3 =
    KnaMap_EraseIf_Lambda_385<i32, i32, 4, KnaMap_i32_i32_4_DestructivelyMergeWith_Lambda_Lambda_Lambda_537>;

pub type maglev_KnaMap_ValueNode_ptr_ValueNode_ptr_EraseIf_Lambda_Lambda_385_4b086 = KnaMap_EraseIf_Lambda_385<
    *mut ValueNode,
    *mut ValueNode,
    8,
    KnownNodeAspects_RemoveBackedgeNodesIf_Lambda_call_Lambda_call_Lambda,
>;

pub type maglev_KnaMap_u32_AvailableExpression_EraseIf_Lambda_Lambda_385_9539c =
    KnaMap_EraseIf_Lambda_385<u32, KnownNodeAspects_AvailableExpression, 8, KnownNodeAspects_MergeForLoop_Lambda_329>;

pub type maglev_KnaMap_PropertyKey_959f_EraseIf_Lambda_Lambda_385_6a253 = KnaMap_EraseIf_Lambda_385<
    PropertyKey,
    maglev_KnaMap_0a1cf<*mut ValueNode, *mut ValueNode>,
    8,
    KnownNodeAspects_RemoveBackedgeNodesIf_Lambda_call_Lambda_541,
>;

pub type maglev_KnaMap_0f6e_EraseIf_Lambda_Lambda_385_1d373 = KnaMap_EraseIf_Lambda_385<
    tuple_ValueNode_ptr_i32,
    *mut ValueNode,
    8,
    KnaMap_erase_Lambda<tuple_ValueNode_ptr_i32, *mut ValueNode>,
>;

#[cfg(feature = "unittests")]
pub type maglev_KnaMap_i32_i32_4_EraseIf_Lambda_Lambda_385_57a78 =
    KnaMap_EraseIf_Lambda_385<i32, i32, 4, KnaMapTest_EraseAllInSharedLeafDoesNotAllocateNewLeaf_Test_TestBody_Lambda>;

#[cfg(feature = "unittests")]
pub type maglev_KnaMap_i32_i32_EraseIf_Lambda_Lambda_385_ea74c = KnaMap_EraseIf_Lambda_385<
    i32,
    i32,
    8,
    KnaMapTest_RunRandomizedDifferentialAgainstStdMap_Lambda_207<KnaMap_i32_i32>,
>;

pub type maglev_KnaMap_0f6e_EraseIf_Lambda_Lambda_385_3cce5 = KnaMap_EraseIf_Lambda_385<
    tuple_ValueNode_ptr_i32,
    *mut ValueNode,
    8,
    KnownNodeAspects_RemoveBackedgeNodesIf_Lambda_call_Lambda_558,
>;

#[cfg(feature = "unittests")]
pub type maglev_KnaMap_i32_i32_EraseIf_Lambda_Lambda_385_9794b =
    KnaMap_EraseIf_Lambda_385<i32, i32, 8, KnaMap_i32_i32_DestructivelyMergeWith_Lambda_Lambda_Lambda_537>;

impl KnaMap_58f6_EraseIf_Lambda_Lambda_385 {
    #[inline]
    pub unsafe fn maglev_call_Lambda_LeafNode_ptr_ref_bool_Lambda_ref_const_385_7b617(
        this: *const Self,
        leaf: *mut *mut KnaMap_58f6_LeafNode,
        mut unshared: bool,
        unshare_fn: *mut KnaMap_58f6_EraseIf_Lambda_Lambda_438,
    ) -> usize {
        let old_count = (**leaf).base.num_keys as usize;
        let mut write_idx: usize = 0;
        for i in 0..old_count {
            if !unshared {
                if KnownNodeAspects_RemoveBackedgeNodesIf_Lambda_552::call(
                    (*this).pred,
                    KnaMap_58f6_LeafNode::key(*leaf, i),
                    *KnaMap_58f6_LeafNode::value(*leaf, i),
                ) {
                    continue;
                }
                if write_idx == i {
                    write_idx = write_idx.wrapping_add(1);
                    continue;
                }
                KnaMap_58f6_EraseIf_Lambda_Lambda_438::maglev_call_LeafNode_ptr_ref_const_a3329(unshare_fn, leaf);
                unshared = true;
                __Cr_pair_0767_40767::op_assign_pair_0767_ref(
                    KnaMap_58f6_LeafNode::entries(*leaf).add(write_idx),
                    KnaMap_58f6_LeafNode::entries(*leaf).add(i),
                );
                write_idx = write_idx.wrapping_add(1);
                continue;
            }
            if !KnownNodeAspects_RemoveBackedgeNodesIf_Lambda_552::call(
                (*this).pred,
                KnaMap_58f6_LeafNode::key(*leaf, i),
                *KnaMap_58f6_LeafNode::value(*leaf, i),
            ) {
                if write_idx != i {
                    __Cr_pair_0767_40767::op_assign_pair_0767_ref(
                        KnaMap_58f6_LeafNode::entries(*leaf).add(write_idx),
                        KnaMap_58f6_LeafNode::entries(*leaf).add(i),
                    );
                }
                write_idx = write_idx.wrapping_add(1);
            }
        }
        if !unshared && write_idx > 0 && write_idx < old_count {
            KnaMap_58f6_EraseIf_Lambda_Lambda_438::maglev_call_LeafNode_ptr_ref_const_a3329(unshare_fn, leaf);
        }
        write_idx
    }

    #[inline]
    pub unsafe fn maglev_call_Lambda_LeafNode_ptr_ref_bool_Lambda_ref_const_385_79015(
        this: *const Self,
        leaf: *mut *mut KnaMap_58f6_LeafNode,
        mut unshared: bool,
        unshare_fn: *mut KnaMap_58f6_EraseIf_Lambda_Lambda_485,
    ) -> usize {
        let old_count = (**leaf).base.num_keys as usize;
        let mut write_idx: usize = 0;
        for i in 0..old_count {
            if !unshared {
                if KnownNodeAspects_RemoveBackedgeNodesIf_Lambda_552::call(
                    (*this).pred,
                    KnaMap_58f6_LeafNode::key(*leaf, i),
                    *KnaMap_58f6_LeafNode::value(*leaf, i),
                ) {
                    continue;
                }
                if write_idx == i {
                    write_idx = write_idx.wrapping_add(1);
                    continue;
                }
                KnaMap_58f6_EraseIf_Lambda_Lambda_485::maglev_call_LeafNode_ptr_ref_const_239ed(unshare_fn, leaf);
                unshared = true;
                __Cr_pair_0767_40767::op_assign_pair_0767_ref(
                    KnaMap_58f6_LeafNode::entries(*leaf).add(write_idx),
                    KnaMap_58f6_LeafNode::entries(*leaf).add(i),
                );
                write_idx = write_idx.wrapping_add(1);
                continue;
            }
            if !KnownNodeAspects_RemoveBackedgeNodesIf_Lambda_552::call(
                (*this).pred,
                KnaMap_58f6_LeafNode::key(*leaf, i),
                *KnaMap_58f6_LeafNode::value(*leaf, i),
            ) {
                if write_idx != i {
                    __Cr_pair_0767_40767::op_assign_pair_0767_ref(
                        KnaMap_58f6_LeafNode::entries(*leaf).add(write_idx),
                        KnaMap_58f6_LeafNode::entries(*leaf).add(i),
                    );
                }
                write_idx = write_idx.wrapping_add(1);
            }
        }
        if !unshared && write_idx > 0 && write_idx < old_count {
            KnaMap_58f6_EraseIf_Lambda_Lambda_485::maglev_call_LeafNode_ptr_ref_const_239ed(unshare_fn, leaf);
        }
        write_idx
    }
}

impl maglev_KnaMap_0f6e_EraseIf_Lambda_Lambda_385_1d373 {
    #[inline]
    pub unsafe fn maglev_call_Lambda_LeafNode_ptr_ref_bool_Lambda_ref_const_385_03b6a(
        this: *const Self,
        leaf: *mut *mut KnaMap_LeafNode<tuple_ValueNode_ptr_i32, *mut ValueNode>,
        mut unshared: bool,
        unshare_fn: *mut maglev_KnaMap_0f6e_EraseIf_Lambda_Lambda_438_157ae,
    ) -> usize {
        let old_count = (**leaf).base.num_keys as usize;
        let mut write_idx: usize = 0;
        for i in 0..old_count {
            if !unshared {
                if <KnaMap_erase_Lambda<tuple_ValueNode_ptr_i32, *mut ValueNode>>::call_tuple_ValueNode_ptr_i32_ref(
                    (*this).pred,
                    <KnaMap_LeafNode<tuple_ValueNode_ptr_i32, *mut ValueNode>>::key(*leaf, i),
                    <KnaMap_LeafNode<tuple_ValueNode_ptr_i32, *mut ValueNode>>::value(*leaf, i),
                ) {
                    continue;
                }
                if write_idx == i {
                    write_idx = write_idx.wrapping_add(1);
                    continue;
                }
                maglev_KnaMap_0f6e_EraseIf_Lambda_Lambda_438_157ae::maglev_call_LeafNode_ptr_ref_const_a3329(
                    unshare_fn, leaf,
                );
                unshared = true;
                pair::<tuple_ValueNode_ptr_i32, *mut ValueNode>::op_assign_pair_5aab_ref(
                    <KnaMap_LeafNode<tuple_ValueNode_ptr_i32, *mut ValueNode>>::entries(*leaf).add(write_idx),
                    <KnaMap_LeafNode<tuple_ValueNode_ptr_i32, *mut ValueNode>>::entries(*leaf).add(i),
                );
                write_idx = write_idx.wrapping_add(1);
                continue;
            }
            if !<KnaMap_erase_Lambda<tuple_ValueNode_ptr_i32, *mut ValueNode>>::call_tuple_ValueNode_ptr_i32_ref(
                (*this).pred,
                <KnaMap_LeafNode<tuple_ValueNode_ptr_i32, *mut ValueNode>>::key(*leaf, i),
                <KnaMap_LeafNode<tuple_ValueNode_ptr_i32, *mut ValueNode>>::value(*leaf, i),
            ) {
                if write_idx != i {
                    pair::<tuple_ValueNode_ptr_i32, *mut ValueNode>::op_assign_pair_5aab_ref(
                        <KnaMap_LeafNode<tuple_ValueNode_ptr_i32, *mut ValueNode>>::entries(*leaf).add(write_idx),
                        <KnaMap_LeafNode<tuple_ValueNode_ptr_i32, *mut ValueNode>>::entries(*leaf).add(i),
                    );
                }
                write_idx = write_idx.wrapping_add(1);
            }
        }
        if !unshared && write_idx > 0 && write_idx < old_count {
            maglev_KnaMap_0f6e_EraseIf_Lambda_Lambda_438_157ae::maglev_call_LeafNode_ptr_ref_const_a3329(
                unshare_fn, leaf,
            );
        }
        write_idx
    }

    #[inline]
    pub unsafe fn maglev_call_Lambda_LeafNode_ptr_ref_bool_Lambda_ref_const_385_66223(
        this: *const Self,
        leaf: *mut *mut KnaMap_LeafNode<tuple_ValueNode_ptr_i32, *mut ValueNode>,
        mut unshared: bool,
        unshare_fn: *mut maglev_KnaMap_0f6e_EraseIf_Lambda_Lambda_485_3f155,
    ) -> usize {
        let old_count = (**leaf).base.num_keys as usize;
        let mut write_idx: usize = 0;
        for i in 0..old_count {
            if !unshared {
                if <KnaMap_erase_Lambda<tuple_ValueNode_ptr_i32, *mut ValueNode>>::call_tuple_ValueNode_ptr_i32_ref(
                    (*this).pred,
                    <KnaMap_LeafNode<tuple_ValueNode_ptr_i32, *mut ValueNode>>::key(*leaf, i),
                    <KnaMap_LeafNode<tuple_ValueNode_ptr_i32, *mut ValueNode>>::value(*leaf, i),
                ) {
                    continue;
                }
                if write_idx == i {
                    write_idx = write_idx.wrapping_add(1);
                    continue;
                }
                maglev_KnaMap_0f6e_EraseIf_Lambda_Lambda_485_3f155::maglev_call_LeafNode_ptr_ref_const_239ed(
                    unshare_fn, leaf,
                );
                unshared = true;
                pair::<tuple_ValueNode_ptr_i32, *mut ValueNode>::op_assign_pair_5aab_ref(
                    <KnaMap_LeafNode<tuple_ValueNode_ptr_i32, *mut ValueNode>>::entries(*leaf).add(write_idx),
                    <KnaMap_LeafNode<tuple_ValueNode_ptr_i32, *mut ValueNode>>::entries(*leaf).add(i),
                );
                write_idx = write_idx.wrapping_add(1);
                continue;
            }
            if !<KnaMap_erase_Lambda<tuple_ValueNode_ptr_i32, *mut ValueNode>>::call_tuple_ValueNode_ptr_i32_ref(
                (*this).pred,
                <KnaMap_LeafNode<tuple_ValueNode_ptr_i32, *mut ValueNode>>::key(*leaf, i),
                <KnaMap_LeafNode<tuple_ValueNode_ptr_i32, *mut ValueNode>>::value(*leaf, i),
            ) {
                if write_idx != i {
                    pair::<tuple_ValueNode_ptr_i32, *mut ValueNode>::op_assign_pair_5aab_ref(
                        <KnaMap_LeafNode<tuple_ValueNode_ptr_i32, *mut ValueNode>>::entries(*leaf).add(write_idx),
                        <KnaMap_LeafNode<tuple_ValueNode_ptr_i32, *mut ValueNode>>::entries(*leaf).add(i),
                    );
                }
                write_idx = write_idx.wrapping_add(1);
            }
        }
        if !unshared && write_idx > 0 && write_idx < old_count {
            maglev_KnaMap_0f6e_EraseIf_Lambda_Lambda_485_3f155::maglev_call_LeafNode_ptr_ref_const_239ed(
                unshare_fn, leaf,
            );
        }
        write_idx
    }
}

impl maglev_KnaMap_0f6e_EraseIf_Lambda_Lambda_385_3cce5 {
    #[inline]
    pub unsafe fn maglev_call_Lambda_LeafNode_ptr_ref_bool_Lambda_ref_const_385_91cb1(
        this: *const Self,
        leaf: *mut *mut KnaMap_LeafNode<tuple_ValueNode_ptr_i32, *mut ValueNode>,
        mut unshared: bool,
        unshare_fn: *mut maglev_KnaMap_0f6e_EraseIf_Lambda_Lambda_438_64edd,
    ) -> usize {
        let old_count = (**leaf).base.num_keys as usize;
        let mut write_idx: usize = 0;
        for i in 0..old_count {
            if !unshared {
                if KnownNodeAspects_RemoveBackedgeNodesIf_Lambda_call_Lambda_558::call(
                    (*this).pred,
                    <KnaMap_LeafNode<tuple_ValueNode_ptr_i32, *mut ValueNode>>::key(*leaf, i),
                    *<KnaMap_LeafNode<tuple_ValueNode_ptr_i32, *mut ValueNode>>::value(*leaf, i),
                ) {
                    continue;
                }
                if write_idx == i {
                    write_idx = write_idx.wrapping_add(1);
                    continue;
                }
                maglev_KnaMap_0f6e_EraseIf_Lambda_Lambda_438_64edd::maglev_call_LeafNode_ptr_ref_const_a3329(
                    unshare_fn, leaf,
                );
                unshared = true;
                pair::<tuple_ValueNode_ptr_i32, *mut ValueNode>::op_assign_pair_5aab_ref(
                    <KnaMap_LeafNode<tuple_ValueNode_ptr_i32, *mut ValueNode>>::entries(*leaf).add(write_idx),
                    <KnaMap_LeafNode<tuple_ValueNode_ptr_i32, *mut ValueNode>>::entries(*leaf).add(i),
                );
                write_idx = write_idx.wrapping_add(1);
                continue;
            }
            if !KnownNodeAspects_RemoveBackedgeNodesIf_Lambda_call_Lambda_558::call(
                (*this).pred,
                <KnaMap_LeafNode<tuple_ValueNode_ptr_i32, *mut ValueNode>>::key(*leaf, i),
                *<KnaMap_LeafNode<tuple_ValueNode_ptr_i32, *mut ValueNode>>::value(*leaf, i),
            ) {
                if write_idx != i {
                    pair::<tuple_ValueNode_ptr_i32, *mut ValueNode>::op_assign_pair_5aab_ref(
                        <KnaMap_LeafNode<tuple_ValueNode_ptr_i32, *mut ValueNode>>::entries(*leaf).add(write_idx),
                        <KnaMap_LeafNode<tuple_ValueNode_ptr_i32, *mut ValueNode>>::entries(*leaf).add(i),
                    );
                }
                write_idx = write_idx.wrapping_add(1);
            }
        }
        if !unshared && write_idx > 0 && write_idx < old_count {
            maglev_KnaMap_0f6e_EraseIf_Lambda_Lambda_438_64edd::maglev_call_LeafNode_ptr_ref_const_a3329(
                unshare_fn, leaf,
            );
        }
        write_idx
    }

    #[inline]
    pub unsafe fn maglev_call_Lambda_LeafNode_ptr_ref_bool_Lambda_ref_const_385_97214(
        this: *const Self,
        leaf: *mut *mut KnaMap_LeafNode<tuple_ValueNode_ptr_i32, *mut ValueNode>,
        mut unshared: bool,
        unshare_fn: *mut maglev_KnaMap_0f6e_EraseIf_Lambda_Lambda_485_0178b,
    ) -> usize {
        let old_count = (**leaf).base.num_keys as usize;
        let mut write_idx: usize = 0;
        for i in 0..old_count {
            if !unshared {
                if KnownNodeAspects_RemoveBackedgeNodesIf_Lambda_call_Lambda_558::call(
                    (*this).pred,
                    <KnaMap_LeafNode<tuple_ValueNode_ptr_i32, *mut ValueNode>>::key(*leaf, i),
                    *<KnaMap_LeafNode<tuple_ValueNode_ptr_i32, *mut ValueNode>>::value(*leaf, i),
                ) {
                    continue;
                }
                if write_idx == i {
                    write_idx = write_idx.wrapping_add(1);
                    continue;
                }
                maglev_KnaMap_0f6e_EraseIf_Lambda_Lambda_485_0178b::maglev_call_LeafNode_ptr_ref_const_239ed(
                    unshare_fn, leaf,
                );
                unshared = true;
                pair::<tuple_ValueNode_ptr_i32, *mut ValueNode>::op_assign_pair_5aab_ref(
                    <KnaMap_LeafNode<tuple_ValueNode_ptr_i32, *mut ValueNode>>::entries(*leaf).add(write_idx),
                    <KnaMap_LeafNode<tuple_ValueNode_ptr_i32, *mut ValueNode>>::entries(*leaf).add(i),
                );
                write_idx = write_idx.wrapping_add(1);
                continue;
            }
            if !KnownNodeAspects_RemoveBackedgeNodesIf_Lambda_call_Lambda_558::call(
                (*this).pred,
                <KnaMap_LeafNode<tuple_ValueNode_ptr_i32, *mut ValueNode>>::key(*leaf, i),
                *<KnaMap_LeafNode<tuple_ValueNode_ptr_i32, *mut ValueNode>>::value(*leaf, i),
            ) {
                if write_idx != i {
                    pair::<tuple_ValueNode_ptr_i32, *mut ValueNode>::op_assign_pair_5aab_ref(
                        <KnaMap_LeafNode<tuple_ValueNode_ptr_i32, *mut ValueNode>>::entries(*leaf).add(write_idx),
                        <KnaMap_LeafNode<tuple_ValueNode_ptr_i32, *mut ValueNode>>::entries(*leaf).add(i),
                    );
                }
                write_idx = write_idx.wrapping_add(1);
            }
        }
        if !unshared && write_idx > 0 && write_idx < old_count {
            maglev_KnaMap_0f6e_EraseIf_Lambda_Lambda_485_0178b::maglev_call_LeafNode_ptr_ref_const_239ed(
                unshare_fn, leaf,
            );
        }
        write_idx
    }
}

impl maglev_KnaMap_u32_AvailableExpression_EraseIf_Lambda_Lambda_385_63719 {
    #[inline]
    pub unsafe fn maglev_call_Lambda_LeafNode_ptr_ref_bool_Lambda_ref_const_385_1f32d(
        this: *const Self,
        leaf: *mut *mut KnaMap_LeafNode<u32, KnownNodeAspects_AvailableExpression>,
        mut unshared: bool,
        unshare_fn: *mut maglev_KnaMap_u32_AvailableExpression_EraseIf_Lambda_Lambda_438_df57e,
    ) -> usize {
        let old_count = (**leaf).base.num_keys as usize;
        let mut write_idx: usize = 0;
        for i in 0..old_count {
            if !unshared {
                if <KnaMap_erase_Lambda<u32, KnownNodeAspects_AvailableExpression>>::call_u32_ref(
                    (*this).pred,
                    *<KnaMap_LeafNode<u32, KnownNodeAspects_AvailableExpression>>::key(*leaf, i),
                    <KnaMap_LeafNode<u32, KnownNodeAspects_AvailableExpression>>::value(*leaf, i),
                ) {
                    continue;
                }
                if write_idx == i {
                    write_idx = write_idx.wrapping_add(1);
                    continue;
                }
                maglev_KnaMap_u32_AvailableExpression_EraseIf_Lambda_Lambda_438_df57e::maglev_call_LeafNode_ptr_ref_const_500b7(unshare_fn, leaf);
                unshared = true;
                pair::<u32, KnownNodeAspects_AvailableExpression>::__Cr_op_assign_T_a1b69(
                    <KnaMap_LeafNode<u32, KnownNodeAspects_AvailableExpression>>::entries(*leaf).add(write_idx),
                    <KnaMap_LeafNode<u32, KnownNodeAspects_AvailableExpression>>::entries(*leaf).add(i),
                );
                write_idx = write_idx.wrapping_add(1);
                continue;
            }
            if !<KnaMap_erase_Lambda<u32, KnownNodeAspects_AvailableExpression>>::call_u32_ref(
                (*this).pred,
                *<KnaMap_LeafNode<u32, KnownNodeAspects_AvailableExpression>>::key(*leaf, i),
                <KnaMap_LeafNode<u32, KnownNodeAspects_AvailableExpression>>::value(*leaf, i),
            ) {
                if write_idx != i {
                    pair::<u32, KnownNodeAspects_AvailableExpression>::__Cr_op_assign_T_a1b69(
                        <KnaMap_LeafNode<u32, KnownNodeAspects_AvailableExpression>>::entries(*leaf).add(write_idx),
                        <KnaMap_LeafNode<u32, KnownNodeAspects_AvailableExpression>>::entries(*leaf).add(i),
                    );
                }
                write_idx = write_idx.wrapping_add(1);
            }
        }
        if !unshared && write_idx > 0 && write_idx < old_count {
            maglev_KnaMap_u32_AvailableExpression_EraseIf_Lambda_Lambda_438_df57e::maglev_call_LeafNode_ptr_ref_const_500b7(unshare_fn, leaf);
        }
        write_idx
    }

    #[inline]
    pub unsafe fn maglev_call_Lambda_LeafNode_ptr_ref_bool_Lambda_ref_const_385_6bbd8(
        this: *const Self,
        leaf: *mut *mut KnaMap_LeafNode<u32, KnownNodeAspects_AvailableExpression>,
        mut unshared: bool,
        unshare_fn: *mut maglev_KnaMap_u32_AvailableExpression_EraseIf_Lambda_Lambda_485_6cb8d,
    ) -> usize {
        let old_count = (**leaf).base.num_keys as usize;
        let mut write_idx: usize = 0;
        for i in 0..old_count {
            if !unshared {
                if <KnaMap_erase_Lambda<u32, KnownNodeAspects_AvailableExpression>>::call_u32_ref(
                    (*this).pred,
                    *<KnaMap_LeafNode<u32, KnownNodeAspects_AvailableExpression>>::key(*leaf, i),
                    <KnaMap_LeafNode<u32, KnownNodeAspects_AvailableExpression>>::value(*leaf, i),
                ) {
                    continue;
                }
                if write_idx == i {
                    write_idx = write_idx.wrapping_add(1);
                    continue;
                }
                maglev_KnaMap_u32_AvailableExpression_EraseIf_Lambda_Lambda_485_6cb8d::maglev_call_LeafNode_ptr_ref_const_51c29(unshare_fn, leaf);
                unshared = true;
                pair::<u32, KnownNodeAspects_AvailableExpression>::__Cr_op_assign_T_a1b69(
                    <KnaMap_LeafNode<u32, KnownNodeAspects_AvailableExpression>>::entries(*leaf).add(write_idx),
                    <KnaMap_LeafNode<u32, KnownNodeAspects_AvailableExpression>>::entries(*leaf).add(i),
                );
                write_idx = write_idx.wrapping_add(1);
                continue;
            }
            if !<KnaMap_erase_Lambda<u32, KnownNodeAspects_AvailableExpression>>::call_u32_ref(
                (*this).pred,
                *<KnaMap_LeafNode<u32, KnownNodeAspects_AvailableExpression>>::key(*leaf, i),
                <KnaMap_LeafNode<u32, KnownNodeAspects_AvailableExpression>>::value(*leaf, i),
            ) {
                if write_idx != i {
                    pair::<u32, KnownNodeAspects_AvailableExpression>::__Cr_op_assign_T_a1b69(
                        <KnaMap_LeafNode<u32, KnownNodeAspects_AvailableExpression>>::entries(*leaf).add(write_idx),
                        <KnaMap_LeafNode<u32, KnownNodeAspects_AvailableExpression>>::entries(*leaf).add(i),
                    );
                }
                write_idx = write_idx.wrapping_add(1);
            }
        }
        if !unshared && write_idx > 0 && write_idx < old_count {
            maglev_KnaMap_u32_AvailableExpression_EraseIf_Lambda_Lambda_485_6cb8d::maglev_call_LeafNode_ptr_ref_const_51c29(unshare_fn, leaf);
        }
        write_idx
    }
}

impl maglev_KnaMap_u32_AvailableExpression_EraseIf_Lambda_Lambda_385_9539c {
    #[inline]
    pub unsafe fn maglev_call_Lambda_LeafNode_ptr_ref_bool_Lambda_ref_const_385_d8ee0(
        this: *const Self,
        leaf: *mut *mut KnaMap_LeafNode<u32, KnownNodeAspects_AvailableExpression>,
        mut unshared: bool,
        unshare_fn: *mut maglev_KnaMap_u32_AvailableExpression_EraseIf_Lambda_Lambda_438_f247e,
    ) -> usize {
        let old_count = (**leaf).base.num_keys as usize;
        let mut write_idx: usize = 0;
        for i in 0..old_count {
            if !unshared {
                if KnownNodeAspects_MergeForLoop_Lambda_329::call(
                    (*this).pred,
                    *<KnaMap_LeafNode<u32, KnownNodeAspects_AvailableExpression>>::key(*leaf, i),
                    *<KnaMap_LeafNode<u32, KnownNodeAspects_AvailableExpression>>::value(*leaf, i),
                ) {
                    continue;
                }
                if write_idx == i {
                    write_idx = write_idx.wrapping_add(1);
                    continue;
                }
                maglev_KnaMap_u32_AvailableExpression_EraseIf_Lambda_Lambda_438_f247e::maglev_call_LeafNode_ptr_ref_const_500b7(unshare_fn, leaf);
                unshared = true;
                pair::<u32, KnownNodeAspects_AvailableExpression>::__Cr_op_assign_T_a1b69(
                    <KnaMap_LeafNode<u32, KnownNodeAspects_AvailableExpression>>::entries(*leaf).add(write_idx),
                    <KnaMap_LeafNode<u32, KnownNodeAspects_AvailableExpression>>::entries(*leaf).add(i),
                );
                write_idx = write_idx.wrapping_add(1);
                continue;
            }
            if !KnownNodeAspects_MergeForLoop_Lambda_329::call(
                (*this).pred,
                *<KnaMap_LeafNode<u32, KnownNodeAspects_AvailableExpression>>::key(*leaf, i),
                *<KnaMap_LeafNode<u32, KnownNodeAspects_AvailableExpression>>::value(*leaf, i),
            ) {
                if write_idx != i {
                    pair::<u32, KnownNodeAspects_AvailableExpression>::__Cr_op_assign_T_a1b69(
                        <KnaMap_LeafNode<u32, KnownNodeAspects_AvailableExpression>>::entries(*leaf).add(write_idx),
                        <KnaMap_LeafNode<u32, KnownNodeAspects_AvailableExpression>>::entries(*leaf).add(i),
                    );
                }
                write_idx = write_idx.wrapping_add(1);
            }
        }
        if !unshared && write_idx > 0 && write_idx < old_count {
            maglev_KnaMap_u32_AvailableExpression_EraseIf_Lambda_Lambda_438_f247e::maglev_call_LeafNode_ptr_ref_const_500b7(unshare_fn, leaf);
        }
        write_idx
    }

    #[inline]
    pub unsafe fn maglev_call_Lambda_LeafNode_ptr_ref_bool_Lambda_ref_const_385_fbd46(
        this: *const Self,
        leaf: *mut *mut KnaMap_LeafNode<u32, KnownNodeAspects_AvailableExpression>,
        mut unshared: bool,
        unshare_fn: *mut maglev_KnaMap_u32_AvailableExpression_EraseIf_Lambda_Lambda_485_8395f,
    ) -> usize {
        let old_count = (**leaf).base.num_keys as usize;
        let mut write_idx: usize = 0;
        for i in 0..old_count {
            if !unshared {
                if KnownNodeAspects_MergeForLoop_Lambda_329::call(
                    (*this).pred,
                    *<KnaMap_LeafNode<u32, KnownNodeAspects_AvailableExpression>>::key(*leaf, i),
                    *<KnaMap_LeafNode<u32, KnownNodeAspects_AvailableExpression>>::value(*leaf, i),
                ) {
                    continue;
                }
                if write_idx == i {
                    write_idx = write_idx.wrapping_add(1);
                    continue;
                }
                maglev_KnaMap_u32_AvailableExpression_EraseIf_Lambda_Lambda_485_8395f::maglev_call_LeafNode_ptr_ref_const_51c29(unshare_fn, leaf);
                unshared = true;
                pair::<u32, KnownNodeAspects_AvailableExpression>::__Cr_op_assign_T_a1b69(
                    <KnaMap_LeafNode<u32, KnownNodeAspects_AvailableExpression>>::entries(*leaf).add(write_idx),
                    <KnaMap_LeafNode<u32, KnownNodeAspects_AvailableExpression>>::entries(*leaf).add(i),
                );
                write_idx = write_idx.wrapping_add(1);
                continue;
            }
            if !KnownNodeAspects_MergeForLoop_Lambda_329::call(
                (*this).pred,
                *<KnaMap_LeafNode<u32, KnownNodeAspects_AvailableExpression>>::key(*leaf, i),
                *<KnaMap_LeafNode<u32, KnownNodeAspects_AvailableExpression>>::value(*leaf, i),
            ) {
                if write_idx != i {
                    pair::<u32, KnownNodeAspects_AvailableExpression>::__Cr_op_assign_T_a1b69(
                        <KnaMap_LeafNode<u32, KnownNodeAspects_AvailableExpression>>::entries(*leaf).add(write_idx),
                        <KnaMap_LeafNode<u32, KnownNodeAspects_AvailableExpression>>::entries(*leaf).add(i),
                    );
                }
                write_idx = write_idx.wrapping_add(1);
            }
        }
        if !unshared && write_idx > 0 && write_idx < old_count {
            maglev_KnaMap_u32_AvailableExpression_EraseIf_Lambda_Lambda_485_8395f::maglev_call_LeafNode_ptr_ref_const_51c29(unshare_fn, leaf);
        }
        write_idx
    }
}

impl maglev_KnaMap_PropertyKey_959f_EraseIf_Lambda_Lambda_385_749e7 {
    #[inline]
    pub unsafe fn maglev_call_Lambda_LeafNode_ptr_ref_bool_Lambda_ref_const_385_c2e22(
        this: *const Self,
        leaf: *mut *mut KnaMap_PropertyKey_959f_LeafNode,
        mut unshared: bool,
        unshare_fn: *mut maglev_KnaMap_PropertyKey_959f_EraseIf_Lambda_Lambda_438_924e4,
    ) -> usize {
        let old_count = (**leaf).base.num_keys as usize;
        let mut write_idx: usize = 0;
        for i in 0..old_count {
            if !unshared {
                {
                    let mut temp_val = <maglev_KnaMap_0a1cf<*mut ValueNode, *mut ValueNode>>::new(
                        KnaMap_PropertyKey_959f_LeafNode::value(*leaf, i),
                    );
                    let _temp_val = rt::guard(&raw mut temp_val);
                    if KnaMap_PropertyKey_959f_DestructivelyMergeWith_Lambda_ref_Lambda_ref_Lambda_537::call_PropertyKey_ref((*this).pred, *KnaMap_PropertyKey_959f_LeafNode::key(*leaf, i), &raw mut temp_val) {
                        continue;
                    }
                    if write_idx == i
                        && KnaMap_PropertyKey_959f::ValueEquals_KnaMap_ValueNode_ptr_ValueNode_ptr_ref(
                            &raw const temp_val,
                            KnaMap_PropertyKey_959f_LeafNode::value(*leaf, i),
                        )
                    {
                        write_idx = write_idx.wrapping_add(1);
                        continue;
                    }
                    maglev_KnaMap_PropertyKey_959f_EraseIf_Lambda_Lambda_438_924e4::maglev_call_LeafNode_ptr_ref_const_7ef67(unshare_fn, leaf);
                    unshared = true;
                    if write_idx != i {
                        (*KnaMap_PropertyKey_959f_LeafNode::entries(*leaf).add(write_idx)).first =
                            *KnaMap_PropertyKey_959f_LeafNode::key(*leaf, i);
                    }
                    <maglev_KnaMap_0a1cf<*mut ValueNode, *mut ValueNode>>::op_assign(
                        KnaMap_PropertyKey_959f_LeafNode::value(*leaf, write_idx),
                        &raw mut temp_val,
                    );
                    write_idx = write_idx.wrapping_add(1);
                    continue;
                }
            }
            if !KnaMap_PropertyKey_959f_DestructivelyMergeWith_Lambda_ref_Lambda_ref_Lambda_537::call_PropertyKey_ref(
                (*this).pred,
                *KnaMap_PropertyKey_959f_LeafNode::key(*leaf, i),
                KnaMap_PropertyKey_959f_LeafNode::value(*leaf, i),
            ) {
                if write_idx != i {
                    pair_PropertyKey_809d::op_assign_pair_PropertyKey_809d_ref(
                        KnaMap_PropertyKey_959f_LeafNode::entries(*leaf).add(write_idx),
                        KnaMap_PropertyKey_959f_LeafNode::entries(*leaf).add(i),
                    );
                }
                write_idx = write_idx.wrapping_add(1);
            }
        }
        if !unshared && write_idx > 0 && write_idx < old_count {
            maglev_KnaMap_PropertyKey_959f_EraseIf_Lambda_Lambda_438_924e4::maglev_call_LeafNode_ptr_ref_const_7ef67(
                unshare_fn, leaf,
            );
        }
        write_idx
    }

    #[inline]
    pub unsafe fn maglev_call_Lambda_LeafNode_ptr_ref_bool_Lambda_ref_const_385_bdf65(
        this: *const Self,
        leaf: *mut *mut KnaMap_PropertyKey_959f_LeafNode,
        mut unshared: bool,
        unshare_fn: *mut maglev_KnaMap_PropertyKey_959f_EraseIf_Lambda_Lambda_485_d3242,
    ) -> usize {
        let old_count = (**leaf).base.num_keys as usize;
        let mut write_idx: usize = 0;
        for i in 0..old_count {
            if !unshared {
                {
                    let mut temp_val = <maglev_KnaMap_0a1cf<*mut ValueNode, *mut ValueNode>>::new(
                        KnaMap_PropertyKey_959f_LeafNode::value(*leaf, i),
                    );
                    let _temp_val = rt::guard(&raw mut temp_val);
                    if KnaMap_PropertyKey_959f_DestructivelyMergeWith_Lambda_ref_Lambda_ref_Lambda_537::call_PropertyKey_ref((*this).pred, *KnaMap_PropertyKey_959f_LeafNode::key(*leaf, i), &raw mut temp_val) {
                        continue;
                    }
                    if write_idx == i
                        && KnaMap_PropertyKey_959f::ValueEquals_KnaMap_ValueNode_ptr_ValueNode_ptr_ref(
                            &raw const temp_val,
                            KnaMap_PropertyKey_959f_LeafNode::value(*leaf, i),
                        )
                    {
                        write_idx = write_idx.wrapping_add(1);
                        continue;
                    }
                    maglev_KnaMap_PropertyKey_959f_EraseIf_Lambda_Lambda_485_d3242::maglev_call_LeafNode_ptr_ref_const_8243f(unshare_fn, leaf);
                    unshared = true;
                    if write_idx != i {
                        (*KnaMap_PropertyKey_959f_LeafNode::entries(*leaf).add(write_idx)).first =
                            *KnaMap_PropertyKey_959f_LeafNode::key(*leaf, i);
                    }
                    <maglev_KnaMap_0a1cf<*mut ValueNode, *mut ValueNode>>::op_assign(
                        KnaMap_PropertyKey_959f_LeafNode::value(*leaf, write_idx),
                        &raw mut temp_val,
                    );
                    write_idx = write_idx.wrapping_add(1);
                    continue;
                }
            }
            if !KnaMap_PropertyKey_959f_DestructivelyMergeWith_Lambda_ref_Lambda_ref_Lambda_537::call_PropertyKey_ref(
                (*this).pred,
                *KnaMap_PropertyKey_959f_LeafNode::key(*leaf, i),
                KnaMap_PropertyKey_959f_LeafNode::value(*leaf, i),
            ) {
                if write_idx != i {
                    pair_PropertyKey_809d::op_assign_pair_PropertyKey_809d_ref(
                        KnaMap_PropertyKey_959f_LeafNode::entries(*leaf).add(write_idx),
                        KnaMap_PropertyKey_959f_LeafNode::entries(*leaf).add(i),
                    );
                }
                write_idx = write_idx.wrapping_add(1);
            }
        }
        if !unshared && write_idx > 0 && write_idx < old_count {
            maglev_KnaMap_PropertyKey_959f_EraseIf_Lambda_Lambda_485_d3242::maglev_call_LeafNode_ptr_ref_const_8243f(
                unshare_fn, leaf,
            );
        }
        write_idx
    }
}

impl maglev_KnaMap_PropertyKey_959f_EraseIf_Lambda_Lambda_385_6a253 {
    #[inline]
    pub unsafe fn maglev_call_Lambda_LeafNode_ptr_ref_bool_Lambda_ref_const_385_97e3a(
        this: *const Self,
        leaf: *mut *mut KnaMap_PropertyKey_959f_LeafNode,
        mut unshared: bool,
        unshare_fn: *mut maglev_KnaMap_PropertyKey_959f_EraseIf_Lambda_Lambda_438_e5035,
    ) -> usize {
        let old_count = (**leaf).base.num_keys as usize;
        let mut write_idx: usize = 0;
        for i in 0..old_count {
            if !unshared {
                {
                    let mut temp_val = <maglev_KnaMap_0a1cf<*mut ValueNode, *mut ValueNode>>::new(
                        KnaMap_PropertyKey_959f_LeafNode::value(*leaf, i),
                    );
                    let _temp_val = rt::guard(&raw mut temp_val);
                    if KnownNodeAspects_RemoveBackedgeNodesIf_Lambda_call_Lambda_541::call(
                        (*this).pred,
                        *KnaMap_PropertyKey_959f_LeafNode::key(*leaf, i),
                        &raw mut temp_val,
                    ) {
                        continue;
                    }
                    if write_idx == i
                        && KnaMap_PropertyKey_959f::ValueEquals_KnaMap_ValueNode_ptr_ValueNode_ptr_ref(
                            &raw const temp_val,
                            KnaMap_PropertyKey_959f_LeafNode::value(*leaf, i),
                        )
                    {
                        write_idx = write_idx.wrapping_add(1);
                        continue;
                    }
                    maglev_KnaMap_PropertyKey_959f_EraseIf_Lambda_Lambda_438_e5035::maglev_call_LeafNode_ptr_ref_const_7ef67(unshare_fn, leaf);
                    unshared = true;
                    if write_idx != i {
                        (*KnaMap_PropertyKey_959f_LeafNode::entries(*leaf).add(write_idx)).first =
                            *KnaMap_PropertyKey_959f_LeafNode::key(*leaf, i);
                    }
                    <maglev_KnaMap_0a1cf<*mut ValueNode, *mut ValueNode>>::op_assign(
                        KnaMap_PropertyKey_959f_LeafNode::value(*leaf, write_idx),
                        &raw mut temp_val,
                    );
                    write_idx = write_idx.wrapping_add(1);
                    continue;
                }
            }
            if !KnownNodeAspects_RemoveBackedgeNodesIf_Lambda_call_Lambda_541::call(
                (*this).pred,
                *KnaMap_PropertyKey_959f_LeafNode::key(*leaf, i),
                KnaMap_PropertyKey_959f_LeafNode::value(*leaf, i),
            ) {
                if write_idx != i {
                    pair_PropertyKey_809d::op_assign_pair_PropertyKey_809d_ref(
                        KnaMap_PropertyKey_959f_LeafNode::entries(*leaf).add(write_idx),
                        KnaMap_PropertyKey_959f_LeafNode::entries(*leaf).add(i),
                    );
                }
                write_idx = write_idx.wrapping_add(1);
            }
        }
        if !unshared && write_idx > 0 && write_idx < old_count {
            maglev_KnaMap_PropertyKey_959f_EraseIf_Lambda_Lambda_438_e5035::maglev_call_LeafNode_ptr_ref_const_7ef67(
                unshare_fn, leaf,
            );
        }
        write_idx
    }

    #[inline]
    pub unsafe fn maglev_call_Lambda_LeafNode_ptr_ref_bool_Lambda_ref_const_385_e68fc(
        this: *const Self,
        leaf: *mut *mut KnaMap_PropertyKey_959f_LeafNode,
        mut unshared: bool,
        unshare_fn: *mut maglev_KnaMap_PropertyKey_959f_EraseIf_Lambda_Lambda_485_cf381,
    ) -> usize {
        let old_count = (**leaf).base.num_keys as usize;
        let mut write_idx: usize = 0;
        for i in 0..old_count {
            if !unshared {
                {
                    let mut temp_val = <maglev_KnaMap_0a1cf<*mut ValueNode, *mut ValueNode>>::new(
                        KnaMap_PropertyKey_959f_LeafNode::value(*leaf, i),
                    );
                    let _temp_val = rt::guard(&raw mut temp_val);
                    if KnownNodeAspects_RemoveBackedgeNodesIf_Lambda_call_Lambda_541::call(
                        (*this).pred,
                        *KnaMap_PropertyKey_959f_LeafNode::key(*leaf, i),
                        &raw mut temp_val,
                    ) {
                        continue;
                    }
                    if write_idx == i
                        && KnaMap_PropertyKey_959f::ValueEquals_KnaMap_ValueNode_ptr_ValueNode_ptr_ref(
                            &raw const temp_val,
                            KnaMap_PropertyKey_959f_LeafNode::value(*leaf, i),
                        )
                    {
                        write_idx = write_idx.wrapping_add(1);
                        continue;
                    }
                    maglev_KnaMap_PropertyKey_959f_EraseIf_Lambda_Lambda_485_cf381::maglev_call_LeafNode_ptr_ref_const_8243f(unshare_fn, leaf);
                    unshared = true;
                    if write_idx != i {
                        (*KnaMap_PropertyKey_959f_LeafNode::entries(*leaf).add(write_idx)).first =
                            *KnaMap_PropertyKey_959f_LeafNode::key(*leaf, i);
                    }
                    <maglev_KnaMap_0a1cf<*mut ValueNode, *mut ValueNode>>::op_assign(
                        KnaMap_PropertyKey_959f_LeafNode::value(*leaf, write_idx),
                        &raw mut temp_val,
                    );
                    write_idx = write_idx.wrapping_add(1);
                    continue;
                }
            }
            if !KnownNodeAspects_RemoveBackedgeNodesIf_Lambda_call_Lambda_541::call(
                (*this).pred,
                *KnaMap_PropertyKey_959f_LeafNode::key(*leaf, i),
                KnaMap_PropertyKey_959f_LeafNode::value(*leaf, i),
            ) {
                if write_idx != i {
                    pair_PropertyKey_809d::op_assign_pair_PropertyKey_809d_ref(
                        KnaMap_PropertyKey_959f_LeafNode::entries(*leaf).add(write_idx),
                        KnaMap_PropertyKey_959f_LeafNode::entries(*leaf).add(i),
                    );
                }
                write_idx = write_idx.wrapping_add(1);
            }
        }
        if !unshared && write_idx > 0 && write_idx < old_count {
            maglev_KnaMap_PropertyKey_959f_EraseIf_Lambda_Lambda_485_cf381::maglev_call_LeafNode_ptr_ref_const_8243f(
                unshare_fn, leaf,
            );
        }
        write_idx
    }
}

impl maglev_KnaMap_PropertyKey_959f_EraseIf_Lambda_Lambda_385_5231f {
    #[inline]
    pub unsafe fn maglev_call_Lambda_LeafNode_ptr_ref_bool_Lambda_ref_const_385_92e6c(
        this: *const Self,
        leaf: *mut *mut KnaMap_PropertyKey_959f_LeafNode,
        mut unshared: bool,
        unshare_fn: *mut maglev_KnaMap_PropertyKey_959f_EraseIf_Lambda_Lambda_438_feb2d,
    ) -> usize {
        let old_count = (**leaf).base.num_keys as usize;
        let mut write_idx: usize = 0;
        for i in 0..old_count {
            if !unshared {
                {
                    let mut temp_val = <maglev_KnaMap_0a1cf<*mut ValueNode, *mut ValueNode>>::new(
                        KnaMap_PropertyKey_959f_LeafNode::value(*leaf, i),
                    );
                    let _temp_val = rt::guard(&raw mut temp_val);
                    if KnownNodeAspects_ctor_Lambda_790::call(
                        (*this).pred,
                        *KnaMap_PropertyKey_959f_LeafNode::key(*leaf, i),
                        &raw mut temp_val,
                    ) {
                        continue;
                    }
                    if write_idx == i
                        && KnaMap_PropertyKey_959f::ValueEquals_KnaMap_ValueNode_ptr_ValueNode_ptr_ref(
                            &raw const temp_val,
                            KnaMap_PropertyKey_959f_LeafNode::value(*leaf, i),
                        )
                    {
                        write_idx = write_idx.wrapping_add(1);
                        continue;
                    }
                    maglev_KnaMap_PropertyKey_959f_EraseIf_Lambda_Lambda_438_feb2d::maglev_call_LeafNode_ptr_ref_const_7ef67(unshare_fn, leaf);
                    unshared = true;
                    if write_idx != i {
                        (*KnaMap_PropertyKey_959f_LeafNode::entries(*leaf).add(write_idx)).first =
                            *KnaMap_PropertyKey_959f_LeafNode::key(*leaf, i);
                    }
                    <maglev_KnaMap_0a1cf<*mut ValueNode, *mut ValueNode>>::op_assign(
                        KnaMap_PropertyKey_959f_LeafNode::value(*leaf, write_idx),
                        &raw mut temp_val,
                    );
                    write_idx = write_idx.wrapping_add(1);
                    continue;
                }
            }
            if !KnownNodeAspects_ctor_Lambda_790::call(
                (*this).pred,
                *KnaMap_PropertyKey_959f_LeafNode::key(*leaf, i),
                KnaMap_PropertyKey_959f_LeafNode::value(*leaf, i),
            ) {
                if write_idx != i {
                    pair_PropertyKey_809d::op_assign_pair_PropertyKey_809d_ref(
                        KnaMap_PropertyKey_959f_LeafNode::entries(*leaf).add(write_idx),
                        KnaMap_PropertyKey_959f_LeafNode::entries(*leaf).add(i),
                    );
                }
                write_idx = write_idx.wrapping_add(1);
            }
        }
        if !unshared && write_idx > 0 && write_idx < old_count {
            maglev_KnaMap_PropertyKey_959f_EraseIf_Lambda_Lambda_438_feb2d::maglev_call_LeafNode_ptr_ref_const_7ef67(
                unshare_fn, leaf,
            );
        }
        write_idx
    }

    #[inline]
    pub unsafe fn maglev_call_Lambda_LeafNode_ptr_ref_bool_Lambda_ref_const_385_1e72c(
        this: *const Self,
        leaf: *mut *mut KnaMap_PropertyKey_959f_LeafNode,
        mut unshared: bool,
        unshare_fn: *mut maglev_KnaMap_PropertyKey_959f_EraseIf_Lambda_Lambda_485_a811d,
    ) -> usize {
        let old_count = (**leaf).base.num_keys as usize;
        let mut write_idx: usize = 0;
        for i in 0..old_count {
            if !unshared {
                {
                    let mut temp_val = <maglev_KnaMap_0a1cf<*mut ValueNode, *mut ValueNode>>::new(
                        KnaMap_PropertyKey_959f_LeafNode::value(*leaf, i),
                    );
                    let _temp_val = rt::guard(&raw mut temp_val);
                    if KnownNodeAspects_ctor_Lambda_790::call(
                        (*this).pred,
                        *KnaMap_PropertyKey_959f_LeafNode::key(*leaf, i),
                        &raw mut temp_val,
                    ) {
                        continue;
                    }
                    if write_idx == i
                        && KnaMap_PropertyKey_959f::ValueEquals_KnaMap_ValueNode_ptr_ValueNode_ptr_ref(
                            &raw const temp_val,
                            KnaMap_PropertyKey_959f_LeafNode::value(*leaf, i),
                        )
                    {
                        write_idx = write_idx.wrapping_add(1);
                        continue;
                    }
                    maglev_KnaMap_PropertyKey_959f_EraseIf_Lambda_Lambda_485_a811d::maglev_call_LeafNode_ptr_ref_const_8243f(unshare_fn, leaf);
                    unshared = true;
                    if write_idx != i {
                        (*KnaMap_PropertyKey_959f_LeafNode::entries(*leaf).add(write_idx)).first =
                            *KnaMap_PropertyKey_959f_LeafNode::key(*leaf, i);
                    }
                    <maglev_KnaMap_0a1cf<*mut ValueNode, *mut ValueNode>>::op_assign(
                        KnaMap_PropertyKey_959f_LeafNode::value(*leaf, write_idx),
                        &raw mut temp_val,
                    );
                    write_idx = write_idx.wrapping_add(1);
                    continue;
                }
            }
            if !KnownNodeAspects_ctor_Lambda_790::call(
                (*this).pred,
                *KnaMap_PropertyKey_959f_LeafNode::key(*leaf, i),
                KnaMap_PropertyKey_959f_LeafNode::value(*leaf, i),
            ) {
                if write_idx != i {
                    pair_PropertyKey_809d::op_assign_pair_PropertyKey_809d_ref(
                        KnaMap_PropertyKey_959f_LeafNode::entries(*leaf).add(write_idx),
                        KnaMap_PropertyKey_959f_LeafNode::entries(*leaf).add(i),
                    );
                }
                write_idx = write_idx.wrapping_add(1);
            }
        }
        if !unshared && write_idx > 0 && write_idx < old_count {
            maglev_KnaMap_PropertyKey_959f_EraseIf_Lambda_Lambda_485_a811d::maglev_call_LeafNode_ptr_ref_const_8243f(
                unshare_fn, leaf,
            );
        }
        write_idx
    }
}

impl maglev_KnaMap_ValueNode_ptr_ValueNode_ptr_EraseIf_Lambda_Lambda_385_cca4a {
    #[inline]
    pub unsafe fn maglev_call_Lambda_LeafNode_ptr_ref_bool_Lambda_ref_const_385_ba239(
        this: *const Self,
        leaf: *mut *mut KnaMap_ValueNode_ptr_ValueNode_ptr_LeafNode,
        mut unshared: bool,
        unshare_fn: *mut maglev_KnaMap_ValueNode_ptr_ValueNode_ptr_EraseIf_Lambda_Lambda_438_cb1b9,
    ) -> usize {
        let old_count = (**leaf).base.num_keys as usize;
        let mut write_idx: usize = 0;
        for i in 0..old_count {
            if !unshared {
                let mut temp_val = *KnaMap_ValueNode_ptr_ValueNode_ptr_LeafNode::value(*leaf, i);
                if KnaMap_ValueNode_ptr_ValueNode_ptr_DestructivelyMergeWith_Lambda_ref_Lambda_ref_Lambda_537::call_ValueNode_ptr_ref((*this).pred, *KnaMap_ValueNode_ptr_ValueNode_ptr_LeafNode::key(*leaf, i), &raw mut temp_val) {
                    continue;
                }
                if write_idx == i
                    && <maglev_KnaMap_0a1cf<*mut ValueNode, *mut ValueNode>>::ValueEquals_ValueNode_ptr_ref(
                        temp_val,
                        *KnaMap_ValueNode_ptr_ValueNode_ptr_LeafNode::value(*leaf, i),
                    )
                {
                    write_idx = write_idx.wrapping_add(1);
                    continue;
                }
                maglev_KnaMap_ValueNode_ptr_ValueNode_ptr_EraseIf_Lambda_Lambda_438_cb1b9::maglev_call_LeafNode_ptr_ref_const_6ad9b(unshare_fn, leaf);
                unshared = true;
                if write_idx != i {
                    (*KnaMap_ValueNode_ptr_ValueNode_ptr_LeafNode::entries(*leaf).add(write_idx)).first =
                        *KnaMap_ValueNode_ptr_ValueNode_ptr_LeafNode::key(*leaf, i);
                }
                *KnaMap_ValueNode_ptr_ValueNode_ptr_LeafNode::value(*leaf, {
                    let v_1 = write_idx;
                    write_idx = v_1.wrapping_add(1);
                    v_1
                }) = temp_val;
                continue;
            }
            if !KnaMap_ValueNode_ptr_ValueNode_ptr_DestructivelyMergeWith_Lambda_ref_Lambda_ref_Lambda_537::call_ValueNode_ptr_ref((*this).pred, *KnaMap_ValueNode_ptr_ValueNode_ptr_LeafNode::key(*leaf, i), KnaMap_ValueNode_ptr_ValueNode_ptr_LeafNode::value(*leaf, i)) {
                if write_idx != i {
                    pair::<*mut ValueNode, *mut ValueNode>::__Cr_op_assign_T_a1b69(KnaMap_ValueNode_ptr_ValueNode_ptr_LeafNode::entries(*leaf).add(write_idx), KnaMap_ValueNode_ptr_ValueNode_ptr_LeafNode::entries(*leaf).add(i));
                }
                write_idx = write_idx.wrapping_add(1);
            }
        }
        if !unshared && write_idx > 0 && write_idx < old_count {
            maglev_KnaMap_ValueNode_ptr_ValueNode_ptr_EraseIf_Lambda_Lambda_438_cb1b9::maglev_call_LeafNode_ptr_ref_const_6ad9b(unshare_fn, leaf);
        }
        write_idx
    }

    #[inline]
    pub unsafe fn maglev_call_Lambda_LeafNode_ptr_ref_bool_Lambda_ref_const_385_4e8ba(
        this: *const Self,
        leaf: *mut *mut KnaMap_ValueNode_ptr_ValueNode_ptr_LeafNode,
        mut unshared: bool,
        unshare_fn: *mut maglev_KnaMap_ValueNode_ptr_ValueNode_ptr_EraseIf_Lambda_Lambda_485_a6976,
    ) -> usize {
        let old_count = (**leaf).base.num_keys as usize;
        let mut write_idx: usize = 0;
        for i in 0..old_count {
            if !unshared {
                let mut temp_val = *KnaMap_ValueNode_ptr_ValueNode_ptr_LeafNode::value(*leaf, i);
                if KnaMap_ValueNode_ptr_ValueNode_ptr_DestructivelyMergeWith_Lambda_ref_Lambda_ref_Lambda_537::call_ValueNode_ptr_ref((*this).pred, *KnaMap_ValueNode_ptr_ValueNode_ptr_LeafNode::key(*leaf, i), &raw mut temp_val) {
                    continue;
                }
                if write_idx == i
                    && <maglev_KnaMap_0a1cf<*mut ValueNode, *mut ValueNode>>::ValueEquals_ValueNode_ptr_ref(
                        temp_val,
                        *KnaMap_ValueNode_ptr_ValueNode_ptr_LeafNode::value(*leaf, i),
                    )
                {
                    write_idx = write_idx.wrapping_add(1);
                    continue;
                }
                maglev_KnaMap_ValueNode_ptr_ValueNode_ptr_EraseIf_Lambda_Lambda_485_a6976::maglev_call_LeafNode_ptr_ref_const_3bf75(unshare_fn, leaf);
                unshared = true;
                if write_idx != i {
                    (*KnaMap_ValueNode_ptr_ValueNode_ptr_LeafNode::entries(*leaf).add(write_idx)).first =
                        *KnaMap_ValueNode_ptr_ValueNode_ptr_LeafNode::key(*leaf, i);
                }
                *KnaMap_ValueNode_ptr_ValueNode_ptr_LeafNode::value(*leaf, {
                    let v_1 = write_idx;
                    write_idx = v_1.wrapping_add(1);
                    v_1
                }) = temp_val;
                continue;
            }
            if !KnaMap_ValueNode_ptr_ValueNode_ptr_DestructivelyMergeWith_Lambda_ref_Lambda_ref_Lambda_537::call_ValueNode_ptr_ref((*this).pred, *KnaMap_ValueNode_ptr_ValueNode_ptr_LeafNode::key(*leaf, i), KnaMap_ValueNode_ptr_ValueNode_ptr_LeafNode::value(*leaf, i)) {
                if write_idx != i {
                    pair::<*mut ValueNode, *mut ValueNode>::__Cr_op_assign_T_a1b69(KnaMap_ValueNode_ptr_ValueNode_ptr_LeafNode::entries(*leaf).add(write_idx), KnaMap_ValueNode_ptr_ValueNode_ptr_LeafNode::entries(*leaf).add(i));
                }
                write_idx = write_idx.wrapping_add(1);
            }
        }
        if !unshared && write_idx > 0 && write_idx < old_count {
            maglev_KnaMap_ValueNode_ptr_ValueNode_ptr_EraseIf_Lambda_Lambda_485_a6976::maglev_call_LeafNode_ptr_ref_const_3bf75(unshare_fn, leaf);
        }
        write_idx
    }
}

impl maglev_KnaMap_ValueNode_ptr_ValueNode_ptr_EraseIf_Lambda_Lambda_385_dceb2 {
    #[inline]
    pub unsafe fn maglev_call_Lambda_LeafNode_ptr_ref_bool_Lambda_ref_const_385_cda10(
        this: *const Self,
        leaf: *mut *mut KnaMap_ValueNode_ptr_ValueNode_ptr_LeafNode,
        mut unshared: bool,
        unshare_fn: *mut maglev_KnaMap_ValueNode_ptr_ValueNode_ptr_EraseIf_Lambda_Lambda_438_ee38e,
    ) -> usize {
        let old_count = (**leaf).base.num_keys as usize;
        let mut write_idx: usize = 0;
        for i in 0..old_count {
            if !unshared {
                let mut temp_val = *KnaMap_ValueNode_ptr_ValueNode_ptr_LeafNode::value(*leaf, i);
                if KnownNodeAspects_MergeForLoop_Lambda_call_Lambda_390::call(
                    (*this).pred,
                    *KnaMap_ValueNode_ptr_ValueNode_ptr_LeafNode::key(*leaf, i),
                    &raw mut temp_val,
                ) {
                    continue;
                }
                if write_idx == i
                    && <maglev_KnaMap_0a1cf<*mut ValueNode, *mut ValueNode>>::ValueEquals_ValueNode_ptr_ref(
                        temp_val,
                        *KnaMap_ValueNode_ptr_ValueNode_ptr_LeafNode::value(*leaf, i),
                    )
                {
                    write_idx = write_idx.wrapping_add(1);
                    continue;
                }
                maglev_KnaMap_ValueNode_ptr_ValueNode_ptr_EraseIf_Lambda_Lambda_438_ee38e::maglev_call_LeafNode_ptr_ref_const_6ad9b(unshare_fn, leaf);
                unshared = true;
                if write_idx != i {
                    (*KnaMap_ValueNode_ptr_ValueNode_ptr_LeafNode::entries(*leaf).add(write_idx)).first =
                        *KnaMap_ValueNode_ptr_ValueNode_ptr_LeafNode::key(*leaf, i);
                }
                *KnaMap_ValueNode_ptr_ValueNode_ptr_LeafNode::value(*leaf, {
                    let v_1 = write_idx;
                    write_idx = v_1.wrapping_add(1);
                    v_1
                }) = temp_val;
                continue;
            }
            if !KnownNodeAspects_MergeForLoop_Lambda_call_Lambda_390::call(
                (*this).pred,
                *KnaMap_ValueNode_ptr_ValueNode_ptr_LeafNode::key(*leaf, i),
                KnaMap_ValueNode_ptr_ValueNode_ptr_LeafNode::value(*leaf, i),
            ) {
                if write_idx != i {
                    pair::<*mut ValueNode, *mut ValueNode>::__Cr_op_assign_T_a1b69(
                        KnaMap_ValueNode_ptr_ValueNode_ptr_LeafNode::entries(*leaf).add(write_idx),
                        KnaMap_ValueNode_ptr_ValueNode_ptr_LeafNode::entries(*leaf).add(i),
                    );
                }
                write_idx = write_idx.wrapping_add(1);
            }
        }
        if !unshared && write_idx > 0 && write_idx < old_count {
            maglev_KnaMap_ValueNode_ptr_ValueNode_ptr_EraseIf_Lambda_Lambda_438_ee38e::maglev_call_LeafNode_ptr_ref_const_6ad9b(unshare_fn, leaf);
        }
        write_idx
    }

    #[inline]
    pub unsafe fn maglev_call_Lambda_LeafNode_ptr_ref_bool_Lambda_ref_const_385_0fd3d(
        this: *const Self,
        leaf: *mut *mut KnaMap_ValueNode_ptr_ValueNode_ptr_LeafNode,
        mut unshared: bool,
        unshare_fn: *mut maglev_KnaMap_ValueNode_ptr_ValueNode_ptr_EraseIf_Lambda_Lambda_485_9b3d2,
    ) -> usize {
        let old_count = (**leaf).base.num_keys as usize;
        let mut write_idx: usize = 0;
        for i in 0..old_count {
            if !unshared {
                let mut temp_val = *KnaMap_ValueNode_ptr_ValueNode_ptr_LeafNode::value(*leaf, i);
                if KnownNodeAspects_MergeForLoop_Lambda_call_Lambda_390::call(
                    (*this).pred,
                    *KnaMap_ValueNode_ptr_ValueNode_ptr_LeafNode::key(*leaf, i),
                    &raw mut temp_val,
                ) {
                    continue;
                }
                if write_idx == i
                    && <maglev_KnaMap_0a1cf<*mut ValueNode, *mut ValueNode>>::ValueEquals_ValueNode_ptr_ref(
                        temp_val,
                        *KnaMap_ValueNode_ptr_ValueNode_ptr_LeafNode::value(*leaf, i),
                    )
                {
                    write_idx = write_idx.wrapping_add(1);
                    continue;
                }
                maglev_KnaMap_ValueNode_ptr_ValueNode_ptr_EraseIf_Lambda_Lambda_485_9b3d2::maglev_call_LeafNode_ptr_ref_const_3bf75(unshare_fn, leaf);
                unshared = true;
                if write_idx != i {
                    (*KnaMap_ValueNode_ptr_ValueNode_ptr_LeafNode::entries(*leaf).add(write_idx)).first =
                        *KnaMap_ValueNode_ptr_ValueNode_ptr_LeafNode::key(*leaf, i);
                }
                *KnaMap_ValueNode_ptr_ValueNode_ptr_LeafNode::value(*leaf, {
                    let v_1 = write_idx;
                    write_idx = v_1.wrapping_add(1);
                    v_1
                }) = temp_val;
                continue;
            }
            if !KnownNodeAspects_MergeForLoop_Lambda_call_Lambda_390::call(
                (*this).pred,
                *KnaMap_ValueNode_ptr_ValueNode_ptr_LeafNode::key(*leaf, i),
                KnaMap_ValueNode_ptr_ValueNode_ptr_LeafNode::value(*leaf, i),
            ) {
                if write_idx != i {
                    pair::<*mut ValueNode, *mut ValueNode>::__Cr_op_assign_T_a1b69(
                        KnaMap_ValueNode_ptr_ValueNode_ptr_LeafNode::entries(*leaf).add(write_idx),
                        KnaMap_ValueNode_ptr_ValueNode_ptr_LeafNode::entries(*leaf).add(i),
                    );
                }
                write_idx = write_idx.wrapping_add(1);
            }
        }
        if !unshared && write_idx > 0 && write_idx < old_count {
            maglev_KnaMap_ValueNode_ptr_ValueNode_ptr_EraseIf_Lambda_Lambda_485_9b3d2::maglev_call_LeafNode_ptr_ref_const_3bf75(unshare_fn, leaf);
        }
        write_idx
    }
}

impl maglev_KnaMap_ValueNode_ptr_ValueNode_ptr_EraseIf_Lambda_Lambda_385_4b086 {
    #[inline]
    pub unsafe fn maglev_call_Lambda_LeafNode_ptr_ref_bool_Lambda_ref_const_385_30d6f(
        this: *const Self,
        leaf: *mut *mut KnaMap_ValueNode_ptr_ValueNode_ptr_LeafNode,
        mut unshared: bool,
        unshare_fn: *mut maglev_KnaMap_ValueNode_ptr_ValueNode_ptr_EraseIf_Lambda_Lambda_438_d0d89,
    ) -> usize {
        let old_count = (**leaf).base.num_keys as usize;
        let mut write_idx: usize = 0;
        for i in 0..old_count {
            if !unshared {
                if KnownNodeAspects_RemoveBackedgeNodesIf_Lambda_call_Lambda_call_Lambda::call(
                    (*this).pred,
                    *KnaMap_ValueNode_ptr_ValueNode_ptr_LeafNode::key(*leaf, i),
                    *KnaMap_ValueNode_ptr_ValueNode_ptr_LeafNode::value(*leaf, i),
                ) {
                    continue;
                }
                if write_idx == i {
                    write_idx = write_idx.wrapping_add(1);
                    continue;
                }
                maglev_KnaMap_ValueNode_ptr_ValueNode_ptr_EraseIf_Lambda_Lambda_438_d0d89::maglev_call_LeafNode_ptr_ref_const_6ad9b(unshare_fn, leaf);
                unshared = true;
                pair::<*mut ValueNode, *mut ValueNode>::__Cr_op_assign_T_a1b69(
                    KnaMap_ValueNode_ptr_ValueNode_ptr_LeafNode::entries(*leaf).add(write_idx),
                    KnaMap_ValueNode_ptr_ValueNode_ptr_LeafNode::entries(*leaf).add(i),
                );
                write_idx = write_idx.wrapping_add(1);
                continue;
            }
            if !KnownNodeAspects_RemoveBackedgeNodesIf_Lambda_call_Lambda_call_Lambda::call(
                (*this).pred,
                *KnaMap_ValueNode_ptr_ValueNode_ptr_LeafNode::key(*leaf, i),
                *KnaMap_ValueNode_ptr_ValueNode_ptr_LeafNode::value(*leaf, i),
            ) {
                if write_idx != i {
                    pair::<*mut ValueNode, *mut ValueNode>::__Cr_op_assign_T_a1b69(
                        KnaMap_ValueNode_ptr_ValueNode_ptr_LeafNode::entries(*leaf).add(write_idx),
                        KnaMap_ValueNode_ptr_ValueNode_ptr_LeafNode::entries(*leaf).add(i),
                    );
                }
                write_idx = write_idx.wrapping_add(1);
            }
        }
        if !unshared && write_idx > 0 && write_idx < old_count {
            maglev_KnaMap_ValueNode_ptr_ValueNode_ptr_EraseIf_Lambda_Lambda_438_d0d89::maglev_call_LeafNode_ptr_ref_const_6ad9b(unshare_fn, leaf);
        }
        write_idx
    }

    #[inline]
    pub unsafe fn maglev_call_Lambda_LeafNode_ptr_ref_bool_Lambda_ref_const_385_57ee7(
        this: *const Self,
        leaf: *mut *mut KnaMap_ValueNode_ptr_ValueNode_ptr_LeafNode,
        mut unshared: bool,
        unshare_fn: *mut maglev_KnaMap_ValueNode_ptr_ValueNode_ptr_EraseIf_Lambda_Lambda_485_97c58,
    ) -> usize {
        let old_count = (**leaf).base.num_keys as usize;
        let mut write_idx: usize = 0;
        for i in 0..old_count {
            if !unshared {
                if KnownNodeAspects_RemoveBackedgeNodesIf_Lambda_call_Lambda_call_Lambda::call(
                    (*this).pred,
                    *KnaMap_ValueNode_ptr_ValueNode_ptr_LeafNode::key(*leaf, i),
                    *KnaMap_ValueNode_ptr_ValueNode_ptr_LeafNode::value(*leaf, i),
                ) {
                    continue;
                }
                if write_idx == i {
                    write_idx = write_idx.wrapping_add(1);
                    continue;
                }
                maglev_KnaMap_ValueNode_ptr_ValueNode_ptr_EraseIf_Lambda_Lambda_485_97c58::maglev_call_LeafNode_ptr_ref_const_3bf75(unshare_fn, leaf);
                unshared = true;
                pair::<*mut ValueNode, *mut ValueNode>::__Cr_op_assign_T_a1b69(
                    KnaMap_ValueNode_ptr_ValueNode_ptr_LeafNode::entries(*leaf).add(write_idx),
                    KnaMap_ValueNode_ptr_ValueNode_ptr_LeafNode::entries(*leaf).add(i),
                );
                write_idx = write_idx.wrapping_add(1);
                continue;
            }
            if !KnownNodeAspects_RemoveBackedgeNodesIf_Lambda_call_Lambda_call_Lambda::call(
                (*this).pred,
                *KnaMap_ValueNode_ptr_ValueNode_ptr_LeafNode::key(*leaf, i),
                *KnaMap_ValueNode_ptr_ValueNode_ptr_LeafNode::value(*leaf, i),
            ) {
                if write_idx != i {
                    pair::<*mut ValueNode, *mut ValueNode>::__Cr_op_assign_T_a1b69(
                        KnaMap_ValueNode_ptr_ValueNode_ptr_LeafNode::entries(*leaf).add(write_idx),
                        KnaMap_ValueNode_ptr_ValueNode_ptr_LeafNode::entries(*leaf).add(i),
                    );
                }
                write_idx = write_idx.wrapping_add(1);
            }
        }
        if !unshared && write_idx > 0 && write_idx < old_count {
            maglev_KnaMap_ValueNode_ptr_ValueNode_ptr_EraseIf_Lambda_Lambda_485_97c58::maglev_call_LeafNode_ptr_ref_const_3bf75(unshare_fn, leaf);
        }
        write_idx
    }
}

impl maglev_KnaMap_ValueNode_ptr_ValueNode_ptr_EraseIf_Lambda_Lambda_385_e8aae {
    #[inline]
    pub unsafe fn maglev_call_Lambda_LeafNode_ptr_ref_bool_Lambda_ref_const_385_3b2f5(
        this: *const Self,
        leaf: *mut *mut KnaMap_ValueNode_ptr_ValueNode_ptr_LeafNode,
        mut unshared: bool,
        unshare_fn: *mut maglev_KnaMap_ValueNode_ptr_ValueNode_ptr_EraseIf_Lambda_Lambda_438_bd7ca,
    ) -> usize {
        let old_count = (**leaf).base.num_keys as usize;
        let mut write_idx: usize = 0;
        for i in 0..old_count {
            if !unshared {
                if KnownNodeAspects_ClearUnstableNodeAspectsForElementsTransition_Lambda_700::call(
                    (*this).pred,
                    *KnaMap_ValueNode_ptr_ValueNode_ptr_LeafNode::key(*leaf, i),
                    KnaMap_ValueNode_ptr_ValueNode_ptr_LeafNode::value(*leaf, i),
                ) {
                    continue;
                }
                if write_idx == i {
                    write_idx = write_idx.wrapping_add(1);
                    continue;
                }
                maglev_KnaMap_ValueNode_ptr_ValueNode_ptr_EraseIf_Lambda_Lambda_438_bd7ca::maglev_call_LeafNode_ptr_ref_const_6ad9b(unshare_fn, leaf);
                unshared = true;
                pair::<*mut ValueNode, *mut ValueNode>::__Cr_op_assign_T_a1b69(
                    KnaMap_ValueNode_ptr_ValueNode_ptr_LeafNode::entries(*leaf).add(write_idx),
                    KnaMap_ValueNode_ptr_ValueNode_ptr_LeafNode::entries(*leaf).add(i),
                );
                write_idx = write_idx.wrapping_add(1);
                continue;
            }
            if !KnownNodeAspects_ClearUnstableNodeAspectsForElementsTransition_Lambda_700::call(
                (*this).pred,
                *KnaMap_ValueNode_ptr_ValueNode_ptr_LeafNode::key(*leaf, i),
                KnaMap_ValueNode_ptr_ValueNode_ptr_LeafNode::value(*leaf, i),
            ) {
                if write_idx != i {
                    pair::<*mut ValueNode, *mut ValueNode>::__Cr_op_assign_T_a1b69(
                        KnaMap_ValueNode_ptr_ValueNode_ptr_LeafNode::entries(*leaf).add(write_idx),
                        KnaMap_ValueNode_ptr_ValueNode_ptr_LeafNode::entries(*leaf).add(i),
                    );
                }
                write_idx = write_idx.wrapping_add(1);
            }
        }
        if !unshared && write_idx > 0 && write_idx < old_count {
            maglev_KnaMap_ValueNode_ptr_ValueNode_ptr_EraseIf_Lambda_Lambda_438_bd7ca::maglev_call_LeafNode_ptr_ref_const_6ad9b(unshare_fn, leaf);
        }
        write_idx
    }

    #[inline]
    pub unsafe fn maglev_call_Lambda_LeafNode_ptr_ref_bool_Lambda_ref_const_385_d904f(
        this: *const Self,
        leaf: *mut *mut KnaMap_ValueNode_ptr_ValueNode_ptr_LeafNode,
        mut unshared: bool,
        unshare_fn: *mut maglev_KnaMap_ValueNode_ptr_ValueNode_ptr_EraseIf_Lambda_Lambda_485_ec88a,
    ) -> usize {
        let old_count = (**leaf).base.num_keys as usize;
        let mut write_idx: usize = 0;
        for i in 0..old_count {
            if !unshared {
                if KnownNodeAspects_ClearUnstableNodeAspectsForElementsTransition_Lambda_700::call(
                    (*this).pred,
                    *KnaMap_ValueNode_ptr_ValueNode_ptr_LeafNode::key(*leaf, i),
                    KnaMap_ValueNode_ptr_ValueNode_ptr_LeafNode::value(*leaf, i),
                ) {
                    continue;
                }
                if write_idx == i {
                    write_idx = write_idx.wrapping_add(1);
                    continue;
                }
                maglev_KnaMap_ValueNode_ptr_ValueNode_ptr_EraseIf_Lambda_Lambda_485_ec88a::maglev_call_LeafNode_ptr_ref_const_3bf75(unshare_fn, leaf);
                unshared = true;
                pair::<*mut ValueNode, *mut ValueNode>::__Cr_op_assign_T_a1b69(
                    KnaMap_ValueNode_ptr_ValueNode_ptr_LeafNode::entries(*leaf).add(write_idx),
                    KnaMap_ValueNode_ptr_ValueNode_ptr_LeafNode::entries(*leaf).add(i),
                );
                write_idx = write_idx.wrapping_add(1);
                continue;
            }
            if !KnownNodeAspects_ClearUnstableNodeAspectsForElementsTransition_Lambda_700::call(
                (*this).pred,
                *KnaMap_ValueNode_ptr_ValueNode_ptr_LeafNode::key(*leaf, i),
                KnaMap_ValueNode_ptr_ValueNode_ptr_LeafNode::value(*leaf, i),
            ) {
                if write_idx != i {
                    pair::<*mut ValueNode, *mut ValueNode>::__Cr_op_assign_T_a1b69(
                        KnaMap_ValueNode_ptr_ValueNode_ptr_LeafNode::entries(*leaf).add(write_idx),
                        KnaMap_ValueNode_ptr_ValueNode_ptr_LeafNode::entries(*leaf).add(i),
                    );
                }
                write_idx = write_idx.wrapping_add(1);
            }
        }
        if !unshared && write_idx > 0 && write_idx < old_count {
            maglev_KnaMap_ValueNode_ptr_ValueNode_ptr_EraseIf_Lambda_Lambda_485_ec88a::maglev_call_LeafNode_ptr_ref_const_3bf75(unshare_fn, leaf);
        }
        write_idx
    }
}

impl maglev_KnaMap_ValueNode_ptr_ValueNode_ptr_EraseIf_Lambda_Lambda_385_a1f04 {
    #[inline]
    pub unsafe fn maglev_call_Lambda_LeafNode_ptr_ref_bool_Lambda_ref_const_385_552bc(
        this: *const Self,
        leaf: *mut *mut KnaMap_ValueNode_ptr_ValueNode_ptr_LeafNode,
        mut unshared: bool,
        unshare_fn: *mut maglev_KnaMap_ValueNode_ptr_ValueNode_ptr_EraseIf_Lambda_Lambda_438_8705c,
    ) -> usize {
        let old_count = (**leaf).base.num_keys as usize;
        let mut write_idx: usize = 0;
        for i in 0..old_count {
            if !unshared {
                if KnownNodeAspects_ctor_Lambda_call_Lambda::call(
                    (*this).pred,
                    *KnaMap_ValueNode_ptr_ValueNode_ptr_LeafNode::key(*leaf, i),
                    *KnaMap_ValueNode_ptr_ValueNode_ptr_LeafNode::value(*leaf, i),
                ) {
                    continue;
                }
                if write_idx == i {
                    write_idx = write_idx.wrapping_add(1);
                    continue;
                }
                maglev_KnaMap_ValueNode_ptr_ValueNode_ptr_EraseIf_Lambda_Lambda_438_8705c::maglev_call_LeafNode_ptr_ref_const_6ad9b(unshare_fn, leaf);
                unshared = true;
                pair::<*mut ValueNode, *mut ValueNode>::__Cr_op_assign_T_a1b69(
                    KnaMap_ValueNode_ptr_ValueNode_ptr_LeafNode::entries(*leaf).add(write_idx),
                    KnaMap_ValueNode_ptr_ValueNode_ptr_LeafNode::entries(*leaf).add(i),
                );
                write_idx = write_idx.wrapping_add(1);
                continue;
            }
            if !KnownNodeAspects_ctor_Lambda_call_Lambda::call(
                (*this).pred,
                *KnaMap_ValueNode_ptr_ValueNode_ptr_LeafNode::key(*leaf, i),
                *KnaMap_ValueNode_ptr_ValueNode_ptr_LeafNode::value(*leaf, i),
            ) {
                if write_idx != i {
                    pair::<*mut ValueNode, *mut ValueNode>::__Cr_op_assign_T_a1b69(
                        KnaMap_ValueNode_ptr_ValueNode_ptr_LeafNode::entries(*leaf).add(write_idx),
                        KnaMap_ValueNode_ptr_ValueNode_ptr_LeafNode::entries(*leaf).add(i),
                    );
                }
                write_idx = write_idx.wrapping_add(1);
            }
        }
        if !unshared && write_idx > 0 && write_idx < old_count {
            maglev_KnaMap_ValueNode_ptr_ValueNode_ptr_EraseIf_Lambda_Lambda_438_8705c::maglev_call_LeafNode_ptr_ref_const_6ad9b(unshare_fn, leaf);
        }
        write_idx
    }

    #[inline]
    pub unsafe fn maglev_call_Lambda_LeafNode_ptr_ref_bool_Lambda_ref_const_385_e18a3(
        this: *const Self,
        leaf: *mut *mut KnaMap_ValueNode_ptr_ValueNode_ptr_LeafNode,
        mut unshared: bool,
        unshare_fn: *mut maglev_KnaMap_ValueNode_ptr_ValueNode_ptr_EraseIf_Lambda_Lambda_485_7c3ba,
    ) -> usize {
        let old_count = (**leaf).base.num_keys as usize;
        let mut write_idx: usize = 0;
        for i in 0..old_count {
            if !unshared {
                if KnownNodeAspects_ctor_Lambda_call_Lambda::call(
                    (*this).pred,
                    *KnaMap_ValueNode_ptr_ValueNode_ptr_LeafNode::key(*leaf, i),
                    *KnaMap_ValueNode_ptr_ValueNode_ptr_LeafNode::value(*leaf, i),
                ) {
                    continue;
                }
                if write_idx == i {
                    write_idx = write_idx.wrapping_add(1);
                    continue;
                }
                maglev_KnaMap_ValueNode_ptr_ValueNode_ptr_EraseIf_Lambda_Lambda_485_7c3ba::maglev_call_LeafNode_ptr_ref_const_3bf75(unshare_fn, leaf);
                unshared = true;
                pair::<*mut ValueNode, *mut ValueNode>::__Cr_op_assign_T_a1b69(
                    KnaMap_ValueNode_ptr_ValueNode_ptr_LeafNode::entries(*leaf).add(write_idx),
                    KnaMap_ValueNode_ptr_ValueNode_ptr_LeafNode::entries(*leaf).add(i),
                );
                write_idx = write_idx.wrapping_add(1);
                continue;
            }
            if !KnownNodeAspects_ctor_Lambda_call_Lambda::call(
                (*this).pred,
                *KnaMap_ValueNode_ptr_ValueNode_ptr_LeafNode::key(*leaf, i),
                *KnaMap_ValueNode_ptr_ValueNode_ptr_LeafNode::value(*leaf, i),
            ) {
                if write_idx != i {
                    pair::<*mut ValueNode, *mut ValueNode>::__Cr_op_assign_T_a1b69(
                        KnaMap_ValueNode_ptr_ValueNode_ptr_LeafNode::entries(*leaf).add(write_idx),
                        KnaMap_ValueNode_ptr_ValueNode_ptr_LeafNode::entries(*leaf).add(i),
                    );
                }
                write_idx = write_idx.wrapping_add(1);
            }
        }
        if !unshared && write_idx > 0 && write_idx < old_count {
            maglev_KnaMap_ValueNode_ptr_ValueNode_ptr_EraseIf_Lambda_Lambda_485_7c3ba::maglev_call_LeafNode_ptr_ref_const_3bf75(unshare_fn, leaf);
        }
        write_idx
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct KnaMap_EraseIf_Lambda_438<Key, Value, const kMaxKeys: usize, Pred, T> {
    pub this_: *mut T,
    pub _of: std::marker::PhantomData<(Key, Value, Pred)>,
}

pub type maglev_KnaMap_PropertyKey_959f_EraseIf_Lambda_Lambda_438_e5035 = KnaMap_EraseIf_Lambda_438<
    PropertyKey,
    maglev_KnaMap_0a1cf<*mut ValueNode, *mut ValueNode>,
    8,
    KnownNodeAspects_RemoveBackedgeNodesIf_Lambda_call_Lambda_541,
    KnaMap_PropertyKey_959f,
>;

pub type maglev_KnaMap_PropertyKey_959f_EraseIf_Lambda_Lambda_438_924e4 = KnaMap_EraseIf_Lambda_438<
    PropertyKey,
    maglev_KnaMap_0a1cf<*mut ValueNode, *mut ValueNode>,
    8,
    KnaMap_PropertyKey_959f_DestructivelyMergeWith_Lambda_ref_Lambda_ref_Lambda_537,
    KnaMap_PropertyKey_959f,
>;

pub type maglev_KnaMap_PropertyKey_959f_EraseIf_Lambda_Lambda_438_feb2d = KnaMap_EraseIf_Lambda_438<
    PropertyKey,
    maglev_KnaMap_0a1cf<*mut ValueNode, *mut ValueNode>,
    8,
    KnownNodeAspects_ctor_Lambda_790,
    KnaMap_PropertyKey_959f,
>;

pub type maglev_KnaMap_u32_AvailableExpression_EraseIf_Lambda_Lambda_438_df57e = KnaMap_EraseIf_Lambda_438<
    u32,
    KnownNodeAspects_AvailableExpression,
    8,
    KnaMap_erase_Lambda<u32, KnownNodeAspects_AvailableExpression>,
    maglev_KnaMap_4b547<u32, KnownNodeAspects_AvailableExpression>,
>;

pub type maglev_KnaMap_u32_AvailableExpression_EraseIf_Lambda_Lambda_438_f247e = KnaMap_EraseIf_Lambda_438<
    u32,
    KnownNodeAspects_AvailableExpression,
    8,
    KnownNodeAspects_MergeForLoop_Lambda_329,
    maglev_KnaMap_4b547<u32, KnownNodeAspects_AvailableExpression>,
>;

pub type KnaMap_58f6_EraseIf_Lambda_Lambda_438 = KnaMap_EraseIf_Lambda_438<
    pair<*mut ValueNode, *mut ValueNode>,
    *mut ValueNode,
    8,
    KnownNodeAspects_RemoveBackedgeNodesIf_Lambda_552,
    KnaMap_58f6,
>;

pub type maglev_KnaMap_0f6e_EraseIf_Lambda_Lambda_438_157ae = KnaMap_EraseIf_Lambda_438<
    tuple_ValueNode_ptr_i32,
    *mut ValueNode,
    8,
    KnaMap_erase_Lambda<tuple_ValueNode_ptr_i32, *mut ValueNode>,
    maglev_KnaMap_49a03<tuple_ValueNode_ptr_i32>,
>;

pub type maglev_KnaMap_0f6e_EraseIf_Lambda_Lambda_438_64edd = KnaMap_EraseIf_Lambda_438<
    tuple_ValueNode_ptr_i32,
    *mut ValueNode,
    8,
    KnownNodeAspects_RemoveBackedgeNodesIf_Lambda_call_Lambda_558,
    maglev_KnaMap_49a03<tuple_ValueNode_ptr_i32>,
>;

pub type maglev_KnaMap_ValueNode_ptr_ValueNode_ptr_EraseIf_Lambda_Lambda_438_d0d89 = KnaMap_EraseIf_Lambda_438<
    *mut ValueNode,
    *mut ValueNode,
    8,
    KnownNodeAspects_RemoveBackedgeNodesIf_Lambda_call_Lambda_call_Lambda,
    maglev_KnaMap_0a1cf<*mut ValueNode, *mut ValueNode>,
>;

pub type maglev_KnaMap_ValueNode_ptr_ValueNode_ptr_EraseIf_Lambda_Lambda_438_ee38e = KnaMap_EraseIf_Lambda_438<
    *mut ValueNode,
    *mut ValueNode,
    8,
    KnownNodeAspects_MergeForLoop_Lambda_call_Lambda_390,
    maglev_KnaMap_0a1cf<*mut ValueNode, *mut ValueNode>,
>;

pub type maglev_KnaMap_ValueNode_ptr_ValueNode_ptr_EraseIf_Lambda_Lambda_438_cb1b9 = KnaMap_EraseIf_Lambda_438<
    *mut ValueNode,
    *mut ValueNode,
    8,
    KnaMap_ValueNode_ptr_ValueNode_ptr_DestructivelyMergeWith_Lambda_ref_Lambda_ref_Lambda_537,
    maglev_KnaMap_0a1cf<*mut ValueNode, *mut ValueNode>,
>;

pub type maglev_KnaMap_ValueNode_ptr_ValueNode_ptr_EraseIf_Lambda_Lambda_438_bd7ca = KnaMap_EraseIf_Lambda_438<
    *mut ValueNode,
    *mut ValueNode,
    8,
    KnownNodeAspects_ClearUnstableNodeAspectsForElementsTransition_Lambda_700,
    maglev_KnaMap_0a1cf<*mut ValueNode, *mut ValueNode>,
>;

pub type maglev_KnaMap_ValueNode_ptr_ValueNode_ptr_EraseIf_Lambda_Lambda_438_8705c = KnaMap_EraseIf_Lambda_438<
    *mut ValueNode,
    *mut ValueNode,
    8,
    KnownNodeAspects_ctor_Lambda_call_Lambda,
    maglev_KnaMap_0a1cf<*mut ValueNode, *mut ValueNode>,
>;

#[cfg(feature = "unittests")]
pub type maglev_KnaMap_i32_i32_4_EraseIf_Lambda_Lambda_438_7f943 = KnaMap_EraseIf_Lambda_438<
    i32,
    i32,
    4,
    KnaMapTest_CopyOnWriteAndPoolFreelistReuse_Test_TestBody_Lambda_347,
    KnaMap_i32_i32_4,
>;

#[cfg(feature = "unittests")]
pub type maglev_KnaMap_i32_i32_4_EraseIf_Lambda_Lambda_438_7473d = KnaMap_EraseIf_Lambda_438<
    i32,
    i32,
    4,
    KnaMapTest_EraseAllInSharedLeafDoesNotAllocateNewLeaf_Test_TestBody_Lambda,
    KnaMap_i32_i32_4,
>;

#[cfg(feature = "unittests")]
pub type maglev_KnaMap_i32_i32_4_EraseIf_Lambda_Lambda_438_73a0b = KnaMap_EraseIf_Lambda_438<
    i32,
    i32,
    4,
    KnaMapTest_RunRandomizedDifferentialAgainstStdMap_Lambda_207<KnaMap_i32_i32_4>,
    KnaMap_i32_i32_4,
>;

pub type maglev_KnaMap_i32_i32_4_EraseIf_Lambda_Lambda_438_7becc =
    KnaMap_EraseIf_Lambda_438<i32, i32, 4, KnaMap_i32_i32_4_erase_Lambda, KnaMap_i32_i32_4>;

#[cfg(feature = "unittests")]
pub type maglev_KnaMap_i32_i32_4_EraseIf_Lambda_Lambda_438_76a32 = KnaMap_EraseIf_Lambda_438<
    i32,
    i32,
    4,
    KnaMap_i32_i32_4_DestructivelyMergeWith_Lambda_Lambda_Lambda_537,
    KnaMap_i32_i32_4,
>;

#[cfg(feature = "unittests")]
pub type maglev_KnaMap_i32_i32_EraseIf_Lambda_Lambda_438_ac2cf = KnaMap_EraseIf_Lambda_438<
    i32,
    i32,
    8,
    KnaMap_i32_i32_DestructivelyMergeWith_Lambda_Lambda_Lambda_537,
    KnaMap_i32_i32,
>;

#[cfg(feature = "unittests")]
pub type maglev_KnaMap_i32_i32_EraseIf_Lambda_Lambda_438_3d6a7 = KnaMap_EraseIf_Lambda_438<
    i32,
    i32,
    8,
    KnaMapTest_RunRandomizedDifferentialAgainstStdMap_Lambda_207<KnaMap_i32_i32>,
    KnaMap_i32_i32,
>;

pub type maglev_KnaMap_i32_i32_EraseIf_Lambda_Lambda_438_076a1 =
    KnaMap_EraseIf_Lambda_438<i32, i32, 8, KnaMap_erase_Lambda<i32, i32>, KnaMap_i32_i32>;

impl<Pred: Copy> KnaMap_EraseIf_Lambda_438<i32, i32, 4, Pred, KnaMap_i32_i32_4> {
    #[inline]
    pub unsafe fn maglev_call_LeafNode_ptr_ref_const_9f641(this: *const Self, l: *mut *mut KnaMap_i32_i32_4_LeafNode) {
        *l = KnaMap_i32_i32_4::maglev_UnshareLeaf_LeafNode_ptr_63c31((*this).this_, *l);
        (*(*this).this_).root_ = *l as *mut KnaMap_i32_i32_4_TreeNodeBase;
    }
}

impl<Key: Copy, Value: Copy, Pred: Copy, const N: usize>
    KnaMap_EraseIf_Lambda_438<Key, Value, 8, Pred, maglev_KnaMap_4b547<Key, Value, N>>
{
    #[inline]
    pub unsafe fn maglev_call_LeafNode_ptr_ref_const_500b7(
        this: *const Self,
        l: *mut *mut KnaMap_LeafNode<Key, Value, 8, N>,
    ) {
        *l = maglev_KnaMap_4b547::<Key, Value, N>::UnshareLeaf((*this).this_, *l);
        (*(*this).this_).root_ = *l as *mut KnaMap_TreeNodeBase<Key, Value>;
    }
}

impl<Key: Copy, Pred: Copy> KnaMap_EraseIf_Lambda_438<Key, *mut ValueNode, 8, Pred, maglev_KnaMap_49a03<Key>> {
    #[inline]
    pub unsafe fn maglev_call_LeafNode_ptr_ref_const_a3329(
        this: *const Self,
        l: *mut *mut KnaMap_LeafNode<Key, *mut ValueNode>,
    ) {
        *l = maglev_KnaMap_49a03::<Key>::UnshareLeaf((*this).this_, *l);
        (*(*this).this_).root_ = *l as *mut KnaMap_TreeNodeBase<Key, *mut ValueNode>;
    }
}

impl<Pred: Copy>
    KnaMap_EraseIf_Lambda_438<
        PropertyKey,
        maglev_KnaMap_0a1cf<*mut ValueNode, *mut ValueNode>,
        8,
        Pred,
        KnaMap_PropertyKey_959f,
    >
{
    #[inline]
    pub unsafe fn maglev_call_LeafNode_ptr_ref_const_7ef67(
        this: *const Self,
        l: *mut *mut KnaMap_PropertyKey_959f_LeafNode,
    ) {
        *l = KnaMap_PropertyKey_959f::maglev_UnshareLeaf_LeafNode_ptr_ff59a((*this).this_, *l);
        (*(*this).this_).root_ = *l as *mut KnaMap_PropertyKey_959f_TreeNodeBase;
    }
}

impl<Pred: Copy>
    KnaMap_EraseIf_Lambda_438<
        *mut ValueNode,
        *mut ValueNode,
        8,
        Pred,
        maglev_KnaMap_0a1cf<*mut ValueNode, *mut ValueNode>,
    >
{
    #[inline]
    pub unsafe fn maglev_call_LeafNode_ptr_ref_const_6ad9b(
        this: *const Self,
        l: *mut *mut KnaMap_ValueNode_ptr_ValueNode_ptr_LeafNode,
    ) {
        *l = <maglev_KnaMap_0a1cf<*mut ValueNode, *mut ValueNode>>::maglev_UnshareLeaf_LeafNode_ptr_d10bd(
            (*this).this_,
            *l,
        );
        (*(*this).this_).root_ = *l as *mut KnaMap_TreeNodeBase<*mut ValueNode, *mut ValueNode>;
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct KnaMap_EraseIf_Lambda_467<Key, Value, const kMaxKeys: usize, Pred, T, const N: usize> {
    pub tree_detached: *mut bool,
    pub old_leaves: *mut base_SmallVector_fb147<*mut KnaMap_LeafNode<Key, Value, kMaxKeys, N>, 64, 512>,
    pub this_: *mut T,
    pub out_leaves: *mut base_SmallVector_fb147<*mut KnaMap_LeafNode<Key, Value, kMaxKeys, N>, 64, 512>,
    pub leaf_idx: *mut usize,
    pub _of: std::marker::PhantomData<(Key, Value, Pred)>,
}

pub type KnaMap_58f6_EraseIf_Lambda_Lambda_467 = KnaMap_EraseIf_Lambda_467<
    pair<*mut ValueNode, *mut ValueNode>,
    *mut ValueNode,
    8,
    KnownNodeAspects_RemoveBackedgeNodesIf_Lambda_552,
    KnaMap_58f6,
    192,
>;

#[cfg(feature = "unittests")]
pub type maglev_KnaMap_i32_i32_EraseIf_Lambda_Lambda_467_43617 = KnaMap_EraseIf_Lambda_467<
    i32,
    i32,
    8,
    KnaMapTest_RunRandomizedDifferentialAgainstStdMap_Lambda_207<KnaMap_i32_i32>,
    KnaMap_i32_i32,
    64,
>;

#[cfg(feature = "unittests")]
pub type maglev_KnaMap_i32_i32_EraseIf_Lambda_Lambda_467_2141d = KnaMap_EraseIf_Lambda_467<
    i32,
    i32,
    8,
    KnaMap_i32_i32_DestructivelyMergeWith_Lambda_Lambda_Lambda_537,
    KnaMap_i32_i32,
    64,
>;

pub type maglev_KnaMap_i32_i32_EraseIf_Lambda_Lambda_467_23221 =
    KnaMap_EraseIf_Lambda_467<i32, i32, 8, KnaMap_erase_Lambda<i32, i32>, KnaMap_i32_i32, 64>;

pub type maglev_KnaMap_u32_AvailableExpression_EraseIf_Lambda_Lambda_467_9386a = KnaMap_EraseIf_Lambda_467<
    u32,
    KnownNodeAspects_AvailableExpression,
    8,
    KnaMap_erase_Lambda<u32, KnownNodeAspects_AvailableExpression>,
    maglev_KnaMap_4b547<u32, KnownNodeAspects_AvailableExpression>,
    192,
>;

pub type maglev_KnaMap_u32_AvailableExpression_EraseIf_Lambda_Lambda_467_6272b = KnaMap_EraseIf_Lambda_467<
    u32,
    KnownNodeAspects_AvailableExpression,
    8,
    KnownNodeAspects_MergeForLoop_Lambda_329,
    maglev_KnaMap_4b547<u32, KnownNodeAspects_AvailableExpression>,
    192,
>;

pub type maglev_KnaMap_ValueNode_ptr_ValueNode_ptr_EraseIf_Lambda_Lambda_467_26040 = KnaMap_EraseIf_Lambda_467<
    *mut ValueNode,
    *mut ValueNode,
    8,
    KnownNodeAspects_MergeForLoop_Lambda_call_Lambda_390,
    maglev_KnaMap_0a1cf<*mut ValueNode, *mut ValueNode>,
    128,
>;

pub type maglev_KnaMap_ValueNode_ptr_ValueNode_ptr_EraseIf_Lambda_Lambda_467_22fa1 = KnaMap_EraseIf_Lambda_467<
    *mut ValueNode,
    *mut ValueNode,
    8,
    KnownNodeAspects_ClearUnstableNodeAspectsForElementsTransition_Lambda_700,
    maglev_KnaMap_0a1cf<*mut ValueNode, *mut ValueNode>,
    128,
>;

pub type maglev_KnaMap_ValueNode_ptr_ValueNode_ptr_EraseIf_Lambda_Lambda_467_edc2f = KnaMap_EraseIf_Lambda_467<
    *mut ValueNode,
    *mut ValueNode,
    8,
    KnownNodeAspects_ctor_Lambda_call_Lambda,
    maglev_KnaMap_0a1cf<*mut ValueNode, *mut ValueNode>,
    128,
>;

pub type maglev_KnaMap_ValueNode_ptr_ValueNode_ptr_EraseIf_Lambda_Lambda_467_a8af2 = KnaMap_EraseIf_Lambda_467<
    *mut ValueNode,
    *mut ValueNode,
    8,
    KnaMap_ValueNode_ptr_ValueNode_ptr_DestructivelyMergeWith_Lambda_ref_Lambda_ref_Lambda_537,
    maglev_KnaMap_0a1cf<*mut ValueNode, *mut ValueNode>,
    128,
>;

pub type maglev_KnaMap_ValueNode_ptr_ValueNode_ptr_EraseIf_Lambda_Lambda_467_643c9 = KnaMap_EraseIf_Lambda_467<
    *mut ValueNode,
    *mut ValueNode,
    8,
    KnownNodeAspects_RemoveBackedgeNodesIf_Lambda_call_Lambda_call_Lambda,
    maglev_KnaMap_0a1cf<*mut ValueNode, *mut ValueNode>,
    128,
>;

pub type maglev_KnaMap_i32_i32_4_EraseIf_Lambda_Lambda_467_ca4d3 =
    KnaMap_EraseIf_Lambda_467<i32, i32, 4, KnaMap_i32_i32_4_erase_Lambda, KnaMap_i32_i32_4, 32>;

#[cfg(feature = "unittests")]
pub type maglev_KnaMap_i32_i32_4_EraseIf_Lambda_Lambda_467_cc6fc = KnaMap_EraseIf_Lambda_467<
    i32,
    i32,
    4,
    KnaMapTest_EraseAllInSharedLeafDoesNotAllocateNewLeaf_Test_TestBody_Lambda,
    KnaMap_i32_i32_4,
    32,
>;

#[cfg(feature = "unittests")]
pub type maglev_KnaMap_i32_i32_4_EraseIf_Lambda_Lambda_467_c7f08 = KnaMap_EraseIf_Lambda_467<
    i32,
    i32,
    4,
    KnaMap_i32_i32_4_DestructivelyMergeWith_Lambda_Lambda_Lambda_537,
    KnaMap_i32_i32_4,
    32,
>;

#[cfg(feature = "unittests")]
pub type maglev_KnaMap_i32_i32_4_EraseIf_Lambda_Lambda_467_0419a = KnaMap_EraseIf_Lambda_467<
    i32,
    i32,
    4,
    KnaMapTest_RunRandomizedDifferentialAgainstStdMap_Lambda_207<KnaMap_i32_i32_4>,
    KnaMap_i32_i32_4,
    32,
>;

#[cfg(feature = "unittests")]
pub type maglev_KnaMap_i32_i32_4_EraseIf_Lambda_Lambda_467_add7a = KnaMap_EraseIf_Lambda_467<
    i32,
    i32,
    4,
    KnaMapTest_CopyOnWriteAndPoolFreelistReuse_Test_TestBody_Lambda_347,
    KnaMap_i32_i32_4,
    32,
>;

pub type maglev_KnaMap_0f6e_EraseIf_Lambda_Lambda_467_96925 = KnaMap_EraseIf_Lambda_467<
    tuple_ValueNode_ptr_i32,
    *mut ValueNode,
    8,
    KnownNodeAspects_RemoveBackedgeNodesIf_Lambda_call_Lambda_558,
    maglev_KnaMap_49a03<tuple_ValueNode_ptr_i32>,
    192,
>;

pub type maglev_KnaMap_0f6e_EraseIf_Lambda_Lambda_467_61096 = KnaMap_EraseIf_Lambda_467<
    tuple_ValueNode_ptr_i32,
    *mut ValueNode,
    8,
    KnaMap_erase_Lambda<tuple_ValueNode_ptr_i32, *mut ValueNode>,
    maglev_KnaMap_49a03<tuple_ValueNode_ptr_i32>,
    192,
>;

pub type maglev_KnaMap_PropertyKey_959f_EraseIf_Lambda_Lambda_467_38ced = KnaMap_EraseIf_Lambda_467<
    PropertyKey,
    maglev_KnaMap_0a1cf<*mut ValueNode, *mut ValueNode>,
    8,
    KnaMap_PropertyKey_959f_DestructivelyMergeWith_Lambda_ref_Lambda_ref_Lambda_537,
    KnaMap_PropertyKey_959f,
    256,
>;

pub type maglev_KnaMap_PropertyKey_959f_EraseIf_Lambda_Lambda_467_aa27a = KnaMap_EraseIf_Lambda_467<
    PropertyKey,
    maglev_KnaMap_0a1cf<*mut ValueNode, *mut ValueNode>,
    8,
    KnownNodeAspects_RemoveBackedgeNodesIf_Lambda_call_Lambda_541,
    KnaMap_PropertyKey_959f,
    256,
>;

pub type maglev_KnaMap_PropertyKey_959f_EraseIf_Lambda_Lambda_467_579f9 = KnaMap_EraseIf_Lambda_467<
    PropertyKey,
    maglev_KnaMap_0a1cf<*mut ValueNode, *mut ValueNode>,
    8,
    KnownNodeAspects_ctor_Lambda_790,
    KnaMap_PropertyKey_959f,
    256,
>;

impl<Pred: Copy> KnaMap_EraseIf_Lambda_467<i32, i32, 4, Pred, KnaMap_i32_i32_4, 32> {
    #[inline]
    pub unsafe fn maglev_call_const_369f9(this: *const Self) {
        if *(*this).tree_detached {
            return;
        }
        *(*this).tree_detached = true;
        for l in rt::values(
            base_SmallVector_LeafNode_ptr_64_b6966::begin((*this).old_leaves),
            base_SmallVector_LeafNode_ptr_64_b6966::end((*this).old_leaves),
        ) {
            KnaMap_i32_i32_4::AddRef(l as *mut KnaMap_i32_i32_4_TreeNodeBase);
        }
        KnaMap_i32_i32_4::maglev_Release_TreeNodeBase_ptr_0c62f((*this).this_, (*(*this).this_).root_);
        (*(*this).this_).root_ = std::ptr::null_mut::<KnaMap_i32_i32_4_TreeNodeBase>();
        base_SmallVector_LeafNode_ptr_64_b6966::base_reserve_usize_1a041(
            (*this).out_leaves,
            base_SmallVector_LeafNode_ptr_64_b6966::size((*this).old_leaves),
        );
        let mut j: usize = 0;
        while j < *(*this).leaf_idx {
            base_SmallVector_LeafNode_ptr_64_b6966::push_back(
                (*this).out_leaves,
                *base_SmallVector_LeafNode_ptr_64_b6966::op_index((*this).old_leaves, j),
            );
            j = j.wrapping_add(1);
        }
    }
}

impl<Key: Copy, Value: Copy, Pred: Copy, const N: usize>
    KnaMap_EraseIf_Lambda_467<Key, Value, 8, Pred, maglev_KnaMap_4b547<Key, Value, N>, N>
{
    #[inline]
    pub unsafe fn maglev_call_const_6a89b(this: *const Self) {
        if *(*this).tree_detached {
            return;
        }
        *(*this).tree_detached = true;
        for l in rt::values(
            base_SmallVector_fb147::<*mut KnaMap_LeafNode<Key, Value, 8, N>, 64, 512>::begin((*this).old_leaves),
            base_SmallVector_fb147::<*mut KnaMap_LeafNode<Key, Value, 8, N>, 64, 512>::end((*this).old_leaves),
        ) {
            maglev_KnaMap_4b547::<Key, Value, N>::AddRef(l as *mut KnaMap_TreeNodeBase<Key, Value>);
        }
        maglev_KnaMap_4b547::<Key, Value, N>::Release((*this).this_, (*(*this).this_).root_);
        (*(*this).this_).root_ = std::ptr::null_mut::<KnaMap_TreeNodeBase<Key, Value>>();
        base_SmallVector_fb147::<*mut KnaMap_LeafNode<Key, Value, 8, N>, 64, 512>::base_reserve_usize_1a041(
            (*this).out_leaves,
            base_SmallVector_fb147::<*mut KnaMap_LeafNode<Key, Value, 8, N>, 64, 512>::size((*this).old_leaves),
        );
        let mut j: usize = 0;
        while j < *(*this).leaf_idx {
            base_SmallVector_fb147::<*mut KnaMap_LeafNode<Key, Value, 8, N>, 64, 512>::push_back(
                (*this).out_leaves,
                *base_SmallVector_fb147::<*mut KnaMap_LeafNode<Key, Value, 8, N>, 64, 512>::op_index(
                    (*this).old_leaves,
                    j,
                ),
            );
            j = j.wrapping_add(1);
        }
    }
}

impl<Key: Copy, Pred: Copy> KnaMap_EraseIf_Lambda_467<Key, *mut ValueNode, 8, Pred, maglev_KnaMap_49a03<Key>, 192> {
    #[inline]
    pub unsafe fn maglev_call_const_25bc1(this: *const Self) {
        if *(*this).tree_detached {
            return;
        }
        *(*this).tree_detached = true;
        for l in rt::values(
            base_SmallVector_fb147::<*mut KnaMap_LeafNode<Key, *mut ValueNode>, 64, 512>::begin((*this).old_leaves),
            base_SmallVector_fb147::<*mut KnaMap_LeafNode<Key, *mut ValueNode>, 64, 512>::end((*this).old_leaves),
        ) {
            maglev_KnaMap_49a03::<Key>::AddRef(l as *mut KnaMap_TreeNodeBase<Key, *mut ValueNode>);
        }
        maglev_KnaMap_49a03::<Key>::Release((*this).this_, (*(*this).this_).root_);
        (*(*this).this_).root_ = std::ptr::null_mut::<KnaMap_TreeNodeBase<Key, *mut ValueNode>>();
        base_SmallVector_fb147::<*mut KnaMap_LeafNode<Key, *mut ValueNode>, 64, 512>::base_reserve_usize_1a041(
            (*this).out_leaves,
            base_SmallVector_fb147::<*mut KnaMap_LeafNode<Key, *mut ValueNode>, 64, 512>::size((*this).old_leaves),
        );
        let mut j: usize = 0;
        while j < *(*this).leaf_idx {
            base_SmallVector_fb147::<*mut KnaMap_LeafNode<Key, *mut ValueNode>, 64, 512>::push_back(
                (*this).out_leaves,
                *base_SmallVector_fb147::<*mut KnaMap_LeafNode<Key, *mut ValueNode>, 64, 512>::op_index(
                    (*this).old_leaves,
                    j,
                ),
            );
            j = j.wrapping_add(1);
        }
    }
}

impl<Pred: Copy>
    KnaMap_EraseIf_Lambda_467<
        PropertyKey,
        maglev_KnaMap_0a1cf<*mut ValueNode, *mut ValueNode>,
        8,
        Pred,
        KnaMap_PropertyKey_959f,
        256,
    >
{
    #[inline]
    pub unsafe fn maglev_call_const_00f3f(this: *const Self) {
        if *(*this).tree_detached {
            return;
        }
        *(*this).tree_detached = true;
        for l in rt::values(
            base_SmallVector_LeafNode_ptr_64_7b5b8::begin((*this).old_leaves),
            base_SmallVector_LeafNode_ptr_64_7b5b8::end((*this).old_leaves),
        ) {
            KnaMap_PropertyKey_959f::AddRef(l as *mut KnaMap_PropertyKey_959f_TreeNodeBase);
        }
        KnaMap_PropertyKey_959f::maglev_Release_TreeNodeBase_ptr_bbae1((*this).this_, (*(*this).this_).root_);
        (*(*this).this_).root_ = std::ptr::null_mut::<KnaMap_PropertyKey_959f_TreeNodeBase>();
        base_SmallVector_LeafNode_ptr_64_7b5b8::base_reserve_usize_1a041(
            (*this).out_leaves,
            base_SmallVector_LeafNode_ptr_64_7b5b8::size((*this).old_leaves),
        );
        let mut j: usize = 0;
        while j < *(*this).leaf_idx {
            base_SmallVector_LeafNode_ptr_64_7b5b8::push_back(
                (*this).out_leaves,
                *base_SmallVector_LeafNode_ptr_64_7b5b8::op_index((*this).old_leaves, j),
            );
            j = j.wrapping_add(1);
        }
    }
}

impl<Pred: Copy>
    KnaMap_EraseIf_Lambda_467<
        *mut ValueNode,
        *mut ValueNode,
        8,
        Pred,
        maglev_KnaMap_0a1cf<*mut ValueNode, *mut ValueNode>,
        128,
    >
{
    #[inline]
    pub unsafe fn maglev_call_const_2f8d1(this: *const Self) {
        if *(*this).tree_detached {
            return;
        }
        *(*this).tree_detached = true;
        for l in rt::values(
            base_SmallVector_LeafNode_ptr_64_c9620::begin((*this).old_leaves),
            base_SmallVector_LeafNode_ptr_64_c9620::end((*this).old_leaves),
        ) {
            <maglev_KnaMap_0a1cf<*mut ValueNode, *mut ValueNode>>::AddRef(
                l as *mut KnaMap_TreeNodeBase<*mut ValueNode, *mut ValueNode>,
            );
        }
        <maglev_KnaMap_0a1cf<*mut ValueNode, *mut ValueNode>>::maglev_Release_TreeNodeBase_ptr_9e417(
            (*this).this_,
            (*(*this).this_).root_,
        );
        (*(*this).this_).root_ = std::ptr::null_mut::<KnaMap_TreeNodeBase<*mut ValueNode, *mut ValueNode>>();
        base_SmallVector_LeafNode_ptr_64_c9620::base_reserve_usize_1a041(
            (*this).out_leaves,
            base_SmallVector_LeafNode_ptr_64_c9620::size((*this).old_leaves),
        );
        let mut j: usize = 0;
        while j < *(*this).leaf_idx {
            base_SmallVector_LeafNode_ptr_64_c9620::push_back(
                (*this).out_leaves,
                *base_SmallVector_LeafNode_ptr_64_c9620::op_index((*this).old_leaves, j),
            );
            j = j.wrapping_add(1);
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct KnaMap_EraseIf_Lambda_485<Key, Value, const kMaxKeys: usize, Pred, T, const N: usize> {
    pub ensure_detached: *mut KnaMap_EraseIf_Lambda_467<Key, Value, kMaxKeys, Pred, T, N>,
    pub this_: *mut T,
    pub _of: std::marker::PhantomData<(Key, Value, Pred)>,
}

pub type maglev_KnaMap_i32_i32_4_EraseIf_Lambda_Lambda_485_9b7ae =
    KnaMap_EraseIf_Lambda_485<i32, i32, 4, KnaMap_i32_i32_4_erase_Lambda, KnaMap_i32_i32_4, 32>;

pub type maglev_KnaMap_PropertyKey_959f_EraseIf_Lambda_Lambda_485_d3242 = KnaMap_EraseIf_Lambda_485<
    PropertyKey,
    maglev_KnaMap_0a1cf<*mut ValueNode, *mut ValueNode>,
    8,
    KnaMap_PropertyKey_959f_DestructivelyMergeWith_Lambda_ref_Lambda_ref_Lambda_537,
    KnaMap_PropertyKey_959f,
    256,
>;

pub type maglev_KnaMap_u32_AvailableExpression_EraseIf_Lambda_Lambda_485_6cb8d = KnaMap_EraseIf_Lambda_485<
    u32,
    KnownNodeAspects_AvailableExpression,
    8,
    KnaMap_erase_Lambda<u32, KnownNodeAspects_AvailableExpression>,
    maglev_KnaMap_4b547<u32, KnownNodeAspects_AvailableExpression>,
    192,
>;

pub type maglev_KnaMap_u32_AvailableExpression_EraseIf_Lambda_Lambda_485_8395f = KnaMap_EraseIf_Lambda_485<
    u32,
    KnownNodeAspects_AvailableExpression,
    8,
    KnownNodeAspects_MergeForLoop_Lambda_329,
    maglev_KnaMap_4b547<u32, KnownNodeAspects_AvailableExpression>,
    192,
>;

#[cfg(feature = "unittests")]
pub type maglev_KnaMap_i32_i32_4_EraseIf_Lambda_Lambda_485_9cc28 = KnaMap_EraseIf_Lambda_485<
    i32,
    i32,
    4,
    KnaMapTest_EraseAllInSharedLeafDoesNotAllocateNewLeaf_Test_TestBody_Lambda,
    KnaMap_i32_i32_4,
    32,
>;

pub type maglev_KnaMap_ValueNode_ptr_ValueNode_ptr_EraseIf_Lambda_Lambda_485_9b3d2 = KnaMap_EraseIf_Lambda_485<
    *mut ValueNode,
    *mut ValueNode,
    8,
    KnownNodeAspects_MergeForLoop_Lambda_call_Lambda_390,
    maglev_KnaMap_0a1cf<*mut ValueNode, *mut ValueNode>,
    128,
>;

pub type maglev_KnaMap_ValueNode_ptr_ValueNode_ptr_EraseIf_Lambda_Lambda_485_ec88a = KnaMap_EraseIf_Lambda_485<
    *mut ValueNode,
    *mut ValueNode,
    8,
    KnownNodeAspects_ClearUnstableNodeAspectsForElementsTransition_Lambda_700,
    maglev_KnaMap_0a1cf<*mut ValueNode, *mut ValueNode>,
    128,
>;

#[cfg(feature = "unittests")]
pub type maglev_KnaMap_i32_i32_4_EraseIf_Lambda_Lambda_485_e335d = KnaMap_EraseIf_Lambda_485<
    i32,
    i32,
    4,
    KnaMap_i32_i32_4_DestructivelyMergeWith_Lambda_Lambda_Lambda_537,
    KnaMap_i32_i32_4,
    32,
>;

pub type maglev_KnaMap_0f6e_EraseIf_Lambda_Lambda_485_0178b = KnaMap_EraseIf_Lambda_485<
    tuple_ValueNode_ptr_i32,
    *mut ValueNode,
    8,
    KnownNodeAspects_RemoveBackedgeNodesIf_Lambda_call_Lambda_558,
    maglev_KnaMap_49a03<tuple_ValueNode_ptr_i32>,
    192,
>;

pub type maglev_KnaMap_ValueNode_ptr_ValueNode_ptr_EraseIf_Lambda_Lambda_485_7c3ba = KnaMap_EraseIf_Lambda_485<
    *mut ValueNode,
    *mut ValueNode,
    8,
    KnownNodeAspects_ctor_Lambda_call_Lambda,
    maglev_KnaMap_0a1cf<*mut ValueNode, *mut ValueNode>,
    128,
>;

pub type maglev_KnaMap_0f6e_EraseIf_Lambda_Lambda_485_3f155 = KnaMap_EraseIf_Lambda_485<
    tuple_ValueNode_ptr_i32,
    *mut ValueNode,
    8,
    KnaMap_erase_Lambda<tuple_ValueNode_ptr_i32, *mut ValueNode>,
    maglev_KnaMap_49a03<tuple_ValueNode_ptr_i32>,
    192,
>;

#[cfg(feature = "unittests")]
pub type maglev_KnaMap_i32_i32_EraseIf_Lambda_Lambda_485_5006b = KnaMap_EraseIf_Lambda_485<
    i32,
    i32,
    8,
    KnaMapTest_RunRandomizedDifferentialAgainstStdMap_Lambda_207<KnaMap_i32_i32>,
    KnaMap_i32_i32,
    64,
>;

pub type maglev_KnaMap_PropertyKey_959f_EraseIf_Lambda_Lambda_485_cf381 = KnaMap_EraseIf_Lambda_485<
    PropertyKey,
    maglev_KnaMap_0a1cf<*mut ValueNode, *mut ValueNode>,
    8,
    KnownNodeAspects_RemoveBackedgeNodesIf_Lambda_call_Lambda_541,
    KnaMap_PropertyKey_959f,
    256,
>;

#[cfg(feature = "unittests")]
pub type maglev_KnaMap_i32_i32_4_EraseIf_Lambda_Lambda_485_54873 = KnaMap_EraseIf_Lambda_485<
    i32,
    i32,
    4,
    KnaMapTest_RunRandomizedDifferentialAgainstStdMap_Lambda_207<KnaMap_i32_i32_4>,
    KnaMap_i32_i32_4,
    32,
>;

#[cfg(feature = "unittests")]
pub type maglev_KnaMap_i32_i32_EraseIf_Lambda_Lambda_485_1ff45 = KnaMap_EraseIf_Lambda_485<
    i32,
    i32,
    8,
    KnaMap_i32_i32_DestructivelyMergeWith_Lambda_Lambda_Lambda_537,
    KnaMap_i32_i32,
    64,
>;

pub type maglev_KnaMap_ValueNode_ptr_ValueNode_ptr_EraseIf_Lambda_Lambda_485_a6976 = KnaMap_EraseIf_Lambda_485<
    *mut ValueNode,
    *mut ValueNode,
    8,
    KnaMap_ValueNode_ptr_ValueNode_ptr_DestructivelyMergeWith_Lambda_ref_Lambda_ref_Lambda_537,
    maglev_KnaMap_0a1cf<*mut ValueNode, *mut ValueNode>,
    128,
>;

pub type maglev_KnaMap_i32_i32_EraseIf_Lambda_Lambda_485_6a7a3 =
    KnaMap_EraseIf_Lambda_485<i32, i32, 8, KnaMap_erase_Lambda<i32, i32>, KnaMap_i32_i32, 64>;

#[cfg(feature = "unittests")]
pub type maglev_KnaMap_i32_i32_4_EraseIf_Lambda_Lambda_485_cbf96 = KnaMap_EraseIf_Lambda_485<
    i32,
    i32,
    4,
    KnaMapTest_CopyOnWriteAndPoolFreelistReuse_Test_TestBody_Lambda_347,
    KnaMap_i32_i32_4,
    32,
>;

pub type maglev_KnaMap_ValueNode_ptr_ValueNode_ptr_EraseIf_Lambda_Lambda_485_97c58 = KnaMap_EraseIf_Lambda_485<
    *mut ValueNode,
    *mut ValueNode,
    8,
    KnownNodeAspects_RemoveBackedgeNodesIf_Lambda_call_Lambda_call_Lambda,
    maglev_KnaMap_0a1cf<*mut ValueNode, *mut ValueNode>,
    128,
>;

pub type KnaMap_58f6_EraseIf_Lambda_Lambda_485 = KnaMap_EraseIf_Lambda_485<
    pair<*mut ValueNode, *mut ValueNode>,
    *mut ValueNode,
    8,
    KnownNodeAspects_RemoveBackedgeNodesIf_Lambda_552,
    KnaMap_58f6,
    192,
>;

pub type maglev_KnaMap_PropertyKey_959f_EraseIf_Lambda_Lambda_485_a811d = KnaMap_EraseIf_Lambda_485<
    PropertyKey,
    maglev_KnaMap_0a1cf<*mut ValueNode, *mut ValueNode>,
    8,
    KnownNodeAspects_ctor_Lambda_790,
    KnaMap_PropertyKey_959f,
    256,
>;

impl<Pred: Copy> KnaMap_EraseIf_Lambda_485<i32, i32, 4, Pred, KnaMap_i32_i32_4, 32> {
    #[inline]
    pub unsafe fn maglev_call_LeafNode_ptr_ref_const_48f41(this: *const Self, l: *mut *mut KnaMap_i32_i32_4_LeafNode) {
        KnaMap_EraseIf_Lambda_467::<i32, i32, 4, Pred, KnaMap_i32_i32_4, 32>::maglev_call_const_369f9(
            (*this).ensure_detached,
        );
        if (**l).base.ref_count > 1 {
            *l = KnaMap_i32_i32_4::maglev_UnshareLeaf_LeafNode_ptr_63c31((*this).this_, *l);
        }
    }
}

impl<Key: Copy, Value: Copy, Pred: Copy, const N: usize>
    KnaMap_EraseIf_Lambda_485<Key, Value, 8, Pred, maglev_KnaMap_4b547<Key, Value, N>, N>
{
    #[inline]
    pub unsafe fn maglev_call_LeafNode_ptr_ref_const_51c29(
        this: *const Self,
        l: *mut *mut KnaMap_LeafNode<Key, Value, 8, N>,
    ) {
        KnaMap_EraseIf_Lambda_467::<Key, Value, 8, Pred, maglev_KnaMap_4b547<Key, Value, N>, N>::maglev_call_const_6a89b((*this).ensure_detached);
        if (**l).base.ref_count > 1 {
            *l = maglev_KnaMap_4b547::<Key, Value, N>::UnshareLeaf((*this).this_, *l);
        }
    }
}

impl<Key: Copy, Pred: Copy> KnaMap_EraseIf_Lambda_485<Key, *mut ValueNode, 8, Pred, maglev_KnaMap_49a03<Key>, 192> {
    #[inline]
    pub unsafe fn maglev_call_LeafNode_ptr_ref_const_239ed(
        this: *const Self,
        l: *mut *mut KnaMap_LeafNode<Key, *mut ValueNode>,
    ) {
        KnaMap_EraseIf_Lambda_467::<Key, *mut ValueNode, 8, Pred, maglev_KnaMap_49a03<Key>, 192>::maglev_call_const_25bc1((*this).ensure_detached);
        if (**l).base.ref_count > 1 {
            *l = maglev_KnaMap_49a03::<Key>::UnshareLeaf((*this).this_, *l);
        }
    }
}

impl<Pred: Copy>
    KnaMap_EraseIf_Lambda_485<
        PropertyKey,
        maglev_KnaMap_0a1cf<*mut ValueNode, *mut ValueNode>,
        8,
        Pred,
        KnaMap_PropertyKey_959f,
        256,
    >
{
    #[inline]
    pub unsafe fn maglev_call_LeafNode_ptr_ref_const_8243f(
        this: *const Self,
        l: *mut *mut KnaMap_PropertyKey_959f_LeafNode,
    ) {
        KnaMap_EraseIf_Lambda_467::<
            PropertyKey,
            maglev_KnaMap_0a1cf<*mut ValueNode, *mut ValueNode>,
            8,
            Pred,
            KnaMap_PropertyKey_959f,
            256,
        >::maglev_call_const_00f3f((*this).ensure_detached);
        if (**l).base.ref_count > 1 {
            *l = KnaMap_PropertyKey_959f::maglev_UnshareLeaf_LeafNode_ptr_ff59a((*this).this_, *l);
        }
    }
}

impl<Pred: Copy>
    KnaMap_EraseIf_Lambda_485<
        *mut ValueNode,
        *mut ValueNode,
        8,
        Pred,
        maglev_KnaMap_0a1cf<*mut ValueNode, *mut ValueNode>,
        128,
    >
{
    #[inline]
    pub unsafe fn maglev_call_LeafNode_ptr_ref_const_3bf75(
        this: *const Self,
        l: *mut *mut KnaMap_ValueNode_ptr_ValueNode_ptr_LeafNode,
    ) {
        KnaMap_EraseIf_Lambda_467::<
            *mut ValueNode,
            *mut ValueNode,
            8,
            Pred,
            maglev_KnaMap_0a1cf<*mut ValueNode, *mut ValueNode>,
            128,
        >::maglev_call_const_2f8d1((*this).ensure_detached);
        if (**l).base.ref_count > 1 {
            *l = <maglev_KnaMap_0a1cf<*mut ValueNode, *mut ValueNode>>::maglev_UnshareLeaf_LeafNode_ptr_d10bd(
                (*this).this_,
                *l,
            );
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct KnaMap_DestructivelyMergeWith_Lambda_537<
    Key,
    Value,
    const kMaxKeys: usize,
    MergeFunc,
    KeepLhsOnlyFunc,
    T = KeepLhsOnlyFunc,
> {
    pub keep_lhs_only: *mut T,
    pub _of: std::marker::PhantomData<(Key, Value, MergeFunc, KeepLhsOnlyFunc)>,
}

#[cfg(feature = "unittests")]
pub type KnaMap_i32_i32_DestructivelyMergeWith_Lambda_Lambda_Lambda_537 = KnaMap_DestructivelyMergeWith_Lambda_537<
    i32,
    i32,
    8,
    KnaMapTest_RunRandomizedDifferentialAgainstStdMap_Lambda_264<KnaMap_i32_i32>,
    KnaMapTest_RunRandomizedDifferentialAgainstStdMap_Lambda_268<KnaMap_i32_i32>,
>;

#[cfg(feature = "unittests")]
pub type KnaMap_i32_i32_4_DestructivelyMergeWith_Lambda_Lambda_Lambda_537 = KnaMap_DestructivelyMergeWith_Lambda_537<
    i32,
    i32,
    4,
    KnaMapTest_RunRandomizedDifferentialAgainstStdMap_Lambda_264<KnaMap_i32_i32_4>,
    KnaMapTest_RunRandomizedDifferentialAgainstStdMap_Lambda_268<KnaMap_i32_i32_4>,
>;

pub type KnaMap_ValueNode_ptr_ValueNode_ptr_DestructivelyMergeWith_Lambda_ref_Lambda_ref_Lambda_537 =
    KnaMap_DestructivelyMergeWith_Lambda_537<
        *mut ValueNode,
        *mut ValueNode,
        8,
        *mut KnownNodeAspects_MergeForLoop_Lambda_375,
        *mut KnownNodeAspects_MergeForLoop_Lambda_371,
        KnownNodeAspects_MergeForLoop_Lambda_371,
    >;

pub type KnaMap_PropertyKey_959f_DestructivelyMergeWith_Lambda_ref_Lambda_ref_Lambda_537 =
    KnaMap_DestructivelyMergeWith_Lambda_537<
        PropertyKey,
        maglev_KnaMap_0a1cf<*mut ValueNode, *mut ValueNode>,
        8,
        *mut KnownNodeAspects_MergeForLoop_Lambda_381,
        *mut KnownNodeAspects_MergeForLoop_Lambda_387,
        KnownNodeAspects_MergeForLoop_Lambda_387,
    >;

#[cfg(feature = "unittests")]
impl<const kMaxKeys: usize, T: Copy>
    KnaMap_DestructivelyMergeWith_Lambda_537<
        i32,
        i32,
        kMaxKeys,
        KnaMapTest_RunRandomizedDifferentialAgainstStdMap_Lambda_264<T>,
        KnaMapTest_RunRandomizedDifferentialAgainstStdMap_Lambda_268<T>,
    >
{
    #[inline]
    pub unsafe fn call(this: *const Self, k: *const i32, v: *mut i32) -> bool {
        !KnaMapTest_RunRandomizedDifferentialAgainstStdMap_Lambda_268::<T>::call((*this).keep_lhs_only, k, v)
    }
}

impl KnaMap_PropertyKey_959f_DestructivelyMergeWith_Lambda_ref_Lambda_ref_Lambda_537 {
    #[inline]
    pub unsafe fn call_PropertyKey_ref(
        this: *const Self,
        k: PropertyKey,
        v: *mut maglev_KnaMap_0a1cf<*mut ValueNode, *mut ValueNode>,
    ) -> bool {
        !KnownNodeAspects_MergeForLoop_Lambda_387::call((*this).keep_lhs_only, k, v)
    }
}

impl KnaMap_ValueNode_ptr_ValueNode_ptr_DestructivelyMergeWith_Lambda_ref_Lambda_ref_Lambda_537 {
    #[inline]
    pub unsafe fn call_ValueNode_ptr_ref(this: *const Self, k: *mut ValueNode, v: *mut *mut ValueNode) -> bool {
        !KnownNodeAspects_MergeForLoop_Lambda_371::call((*this).keep_lhs_only, k, v)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct KnaMap_DestructivelyMergeWith_Lambda_551<
    Key,
    Value,
    const kMaxKeys: usize,
    MergeFunc,
    KeepLhsOnlyFunc,
    T = MergeFunc,
> {
    pub merge: *mut T,
    pub _of: std::marker::PhantomData<(Key, Value, MergeFunc, KeepLhsOnlyFunc)>,
}

#[cfg(feature = "unittests")]
pub type maglev_KnaMap_u32_MockAvailableExpression_4_DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_Lambda_551_8f02b =
    KnaMap_DestructivelyMergeWith_Lambda_551<
        u32,
        MockAvailableExpression,
        4,
        KnaMapTest_DestructivelyMergeWithNodeInfoAndAvailableExpressionFlavors_Test_TestBody_Lambda_489,
        NeverKeepLhsOnly,
    >;

#[cfg(feature = "unittests")]
pub type maglev_KnaMap_i32_MockNodeInfo_4_DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_Lambda_551_5b643 =
    KnaMap_DestructivelyMergeWith_Lambda_551<
        i32,
        MockNodeInfo,
        4,
        KnaMapTest_DestructivelyMergeWithNodeInfoAndAvailableExpressionFlavors_Test_TestBody_Lambda_439,
        NeverKeepLhsOnly,
    >;

pub type KnaMap_u32_AvailableExpression_DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_Lambda_551 =
    KnaMap_DestructivelyMergeWith_Lambda_551<
        u32,
        KnownNodeAspects_AvailableExpression,
        8,
        KnownNodeAspects_Merge_Lambda_274,
        NeverKeepLhsOnly,
    >;

#[cfg(feature = "unittests")]
pub type maglev_KnaMap_i32_MockNodeInfo_4_DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_Lambda_551_7ab15 =
    KnaMap_DestructivelyMergeWith_Lambda_551<
        i32,
        MockNodeInfo,
        4,
        KnaMapTest_DestructivelyMergeWithNodeInfoAndAvailableExpressionFlavors_Test_TestBody_Lambda_456,
        NeverKeepLhsOnly,
    >;

pub type KnaMap_ValueNode_ptr_ValueNode_ptr_DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_Lambda_551 =
    KnaMap_DestructivelyMergeWith_Lambda_551<
        *mut ValueNode,
        *mut ValueNode,
        8,
        KnownNodeAspects_MergeForLoop_Lambda_call_Lambda_353,
        NeverKeepLhsOnly,
    >;

#[cfg(feature = "unittests")]
pub type KnaMap_i32_i32_DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_Lambda_551 =
    KnaMap_DestructivelyMergeWith_Lambda_551<
        i32,
        i32,
        8,
        KnaMapTest_RunRandomizedDifferentialAgainstStdMap_Lambda_245<KnaMap_i32_i32>,
        NeverKeepLhsOnly,
    >;

#[cfg(feature = "unittests")]
pub type KnaMap_i32_i32_4_DestructivelyMergeWith_Lambda_Lambda_Lambda_551 = KnaMap_DestructivelyMergeWith_Lambda_551<
    i32,
    i32,
    4,
    KnaMapTest_RunRandomizedDifferentialAgainstStdMap_Lambda_264<KnaMap_i32_i32_4>,
    KnaMapTest_RunRandomizedDifferentialAgainstStdMap_Lambda_268<KnaMap_i32_i32_4>,
>;

#[cfg(feature = "unittests")]
pub type KnaMap_i32_i32_4_DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_Lambda_551 =
    KnaMap_DestructivelyMergeWith_Lambda_551<
        i32,
        i32,
        4,
        KnaMapTest_RunRandomizedDifferentialAgainstStdMap_Lambda_245<KnaMap_i32_i32_4>,
        NeverKeepLhsOnly,
    >;

pub type KnaMap_PropertyKey_959f_DestructivelyMergeWith_Lambda_ref_Lambda_ref_Lambda_551 =
    KnaMap_DestructivelyMergeWith_Lambda_551<
        PropertyKey,
        maglev_KnaMap_0a1cf<*mut ValueNode, *mut ValueNode>,
        8,
        *mut KnownNodeAspects_MergeForLoop_Lambda_381,
        *mut KnownNodeAspects_MergeForLoop_Lambda_387,
        KnownNodeAspects_MergeForLoop_Lambda_381,
    >;

pub type maglev_KnaMap_0f6e_DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_Lambda_551_4839e =
    KnaMap_DestructivelyMergeWith_Lambda_551<
        tuple_ValueNode_ptr_i32,
        *mut ValueNode,
        8,
        KnownNodeAspects_MergeForLoop_Lambda_431,
        NeverKeepLhsOnly,
    >;

pub type maglev_KnaMap_PropertyKey_959f_DestructivelyMergeWith_Lambda_ref_NeverKeepLhsOnly_Lambda_551_9e007 =
    KnaMap_DestructivelyMergeWith_Lambda_551<
        PropertyKey,
        maglev_KnaMap_0a1cf<*mut ValueNode, *mut ValueNode>,
        8,
        *mut KnownNodeAspects_Merge_Lambda_289,
        NeverKeepLhsOnly,
        KnownNodeAspects_Merge_Lambda_289,
    >;

pub type maglev_KnaMap_0f6e_DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_Lambda_551_e0f1d =
    KnaMap_DestructivelyMergeWith_Lambda_551<
        tuple_ValueNode_ptr_i32,
        *mut ValueNode,
        8,
        KnownNodeAspects_MergeForLoop_Lambda_407,
        NeverKeepLhsOnly,
    >;

#[cfg(feature = "unittests")]
pub type maglev_KnaMap_u32_MockAvailableExpression_4_DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_Lambda_551_722f1 =
    KnaMap_DestructivelyMergeWith_Lambda_551<
        u32,
        MockAvailableExpression,
        4,
        KnaMapTest_DestructivelyMergeWithNodeInfoAndAvailableExpressionFlavors_Test_TestBody_Lambda_475,
        NeverKeepLhsOnly,
    >;

#[cfg(feature = "unittests")]
pub type KnaMap_i32_i32_DestructivelyMergeWith_Lambda_Lambda_Lambda_551 = KnaMap_DestructivelyMergeWith_Lambda_551<
    i32,
    i32,
    8,
    KnaMapTest_RunRandomizedDifferentialAgainstStdMap_Lambda_264<KnaMap_i32_i32>,
    KnaMapTest_RunRandomizedDifferentialAgainstStdMap_Lambda_268<KnaMap_i32_i32>,
>;

pub type KnaMap_ValueNode_ptr_ValueNode_ptr_DestructivelyMergeWith_Lambda_ref_Lambda_ref_Lambda_551 =
    KnaMap_DestructivelyMergeWith_Lambda_551<
        *mut ValueNode,
        *mut ValueNode,
        8,
        *mut KnownNodeAspects_MergeForLoop_Lambda_375,
        *mut KnownNodeAspects_MergeForLoop_Lambda_371,
        KnownNodeAspects_MergeForLoop_Lambda_375,
    >;

pub type KnaMap_ValueNode_ptr_ValueNode_ptr_DestructivelyMergeWith_DefaultMergeFunc_a509_Lambda_551 =
    KnaMap_DestructivelyMergeWith_Lambda_551<*mut ValueNode, *mut ValueNode, 8, DefaultMergeFunc, NeverKeepLhsOnly>;

pub type KnaMap_i32_i32_4_DestructivelyMergeWith_DefaultMergeFunc_0d9b_Lambda_551 =
    KnaMap_DestructivelyMergeWith_Lambda_551<i32, i32, 4, DefaultMergeFunc, NeverKeepLhsOnly>;

pub type KnaMap_0f6e_DestructivelyMergeWith_DefaultMergeFunc_99da_Lambda_551 = KnaMap_DestructivelyMergeWith_Lambda_551<
    tuple_ValueNode_ptr_i32,
    *mut ValueNode,
    8,
    DefaultMergeFunc,
    NeverKeepLhsOnly,
>;

pub type KnaMap_58f6_DestructivelyMergeWith_DefaultMergeFunc_882d_Lambda_551 = KnaMap_DestructivelyMergeWith_Lambda_551<
    pair<*mut ValueNode, *mut ValueNode>,
    *mut ValueNode,
    8,
    DefaultMergeFunc,
    NeverKeepLhsOnly,
>;

pub type maglev_KnaMap_PropertyKey_959f_DestructivelyMergeWith_Lambda_ref_NeverKeepLhsOnly_Lambda_551_2f6ed =
    KnaMap_DestructivelyMergeWith_Lambda_551<
        PropertyKey,
        maglev_KnaMap_0a1cf<*mut ValueNode, *mut ValueNode>,
        8,
        *mut KnownNodeAspects_MergeForLoop_Lambda_350,
        NeverKeepLhsOnly,
        KnownNodeAspects_MergeForLoop_Lambda_350,
    >;

pub type KnaMap_ValueNode_ptr_NodeInfo_DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_Lambda_551 =
    KnaMap_DestructivelyMergeWith_Lambda_551<
        *mut ValueNode,
        NodeInfo,
        8,
        KnownNodeAspects_Merge_Lambda_261,
        NeverKeepLhsOnly,
    >;

#[cfg(feature = "unittests")]
pub type KnaMap_i32_KnaMap_i32_i32_4_4_DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_Lambda_551 =
    KnaMap_DestructivelyMergeWith_Lambda_551<
        i32,
        KnaMap_i32_i32_4,
        4,
        KnaMapTest_FindConstVsMutableAndSharedInnerMapDestructiveMerge_Test_TestBody_Lambda,
        NeverKeepLhsOnly,
    >;

#[cfg(feature = "unittests")]
impl<const kMaxKeys: usize, T: Copy>
    KnaMap_DestructivelyMergeWith_Lambda_551<
        i32,
        i32,
        kMaxKeys,
        KnaMapTest_RunRandomizedDifferentialAgainstStdMap_Lambda_245<T>,
        NeverKeepLhsOnly,
    >
{
    #[inline]
    pub unsafe fn maglev_call_i32_ref_i32_ref_i32_ref_const_59f45(
        this: *const Self,
        k: *const i32,
        lhs_val: *mut i32,
        rhs_val: *const i32,
    ) -> bool {
        let keep_value =
            KnaMapTest_RunRandomizedDifferentialAgainstStdMap_Lambda_245::<T>::call((*this).merge, k, lhs_val, rhs_val);
        keep_value
    }
}

#[cfg(feature = "unittests")]
impl<const kMaxKeys: usize, T: Copy>
    KnaMap_DestructivelyMergeWith_Lambda_551<
        i32,
        i32,
        kMaxKeys,
        KnaMapTest_RunRandomizedDifferentialAgainstStdMap_Lambda_264<T>,
        KnaMapTest_RunRandomizedDifferentialAgainstStdMap_Lambda_268<T>,
    >
{
    #[inline]
    pub unsafe fn maglev_call_i32_ref_i32_ref_i32_ref_const_1cb21(
        this: *const Self,
        k: *const i32,
        lhs_val: *mut i32,
        rhs_val: i32,
    ) -> bool {
        let keep_value =
            KnaMapTest_RunRandomizedDifferentialAgainstStdMap_Lambda_264::<T>::call((*this).merge, k, lhs_val, rhs_val);
        keep_value
    }
}

impl<Key: Copy> KnaMap_DestructivelyMergeWith_Lambda_551<Key, *mut ValueNode, 8, DefaultMergeFunc, NeverKeepLhsOnly> {
    #[inline]
    pub unsafe fn call_T(
        this: *const Self,
        k: *const Key,
        lhs_val: *mut *mut ValueNode,
        rhs_val: *mut ValueNode,
    ) -> bool {
        let mut keep_value = (*(*this).merge).call::<Key>(k, *lhs_val, rhs_val);
        if !keep_value && !(*lhs_val).is_null() && !rhs_val.is_null() {
            let l = ValueNode::UnwrapIdentities(*lhs_val);
            let r = ValueNode::UnwrapIdentities(rhs_val);
            if l != *lhs_val || r != rhs_val {
                *lhs_val = l;
                keep_value = (*(*this).merge).call::<Key>(k, *lhs_val, r);
            }
        }
        keep_value
    }
}

impl maglev_KnaMap_0f6e_DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_Lambda_551_e0f1d {
    #[inline]
    pub unsafe fn maglev_call_tuple_ValueNode_ptr_i32_ref_ValueNode_ptr_ref_V_3315a(
        this: *const Self,
        k: *const tuple_ValueNode_ptr_i32,
        lhs_val: *mut *mut ValueNode,
        rhs_val: *const *mut ValueNode,
    ) -> bool {
        let mut keep_value = KnownNodeAspects_MergeForLoop_Lambda_407::call_tuple_ValueNode_ptr_i32(
            (*this).merge,
            *k,
            *lhs_val,
            *rhs_val,
        );
        if !keep_value && !(*lhs_val).is_null() && !(*rhs_val).is_null() {
            let l = ValueNode::UnwrapIdentities(*lhs_val);
            let r = ValueNode::UnwrapIdentities(*rhs_val);
            if l != *lhs_val || r != *rhs_val {
                *lhs_val = l;
                keep_value = KnownNodeAspects_MergeForLoop_Lambda_407::call_tuple_ValueNode_ptr_i32(
                    (*this).merge,
                    *k,
                    *lhs_val,
                    r,
                );
            }
        }
        keep_value
    }
}

impl maglev_KnaMap_0f6e_DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_Lambda_551_4839e {
    #[inline]
    pub unsafe fn maglev_call_tuple_ValueNode_ptr_i32_ref_ValueNode_ptr_ref_V_a50ab(
        this: *const Self,
        k: *const tuple_ValueNode_ptr_i32,
        lhs_val: *mut *mut ValueNode,
        rhs_val: *const *mut ValueNode,
    ) -> bool {
        let mut keep_value = KnownNodeAspects_MergeForLoop_Lambda_431::call_tuple_ValueNode_ptr_i32(
            (*this).merge,
            *k,
            *lhs_val,
            *rhs_val,
        );
        if !keep_value && !(*lhs_val).is_null() && !(*rhs_val).is_null() {
            let l = ValueNode::UnwrapIdentities(*lhs_val);
            let r = ValueNode::UnwrapIdentities(*rhs_val);
            if l != *lhs_val || r != *rhs_val {
                *lhs_val = l;
                keep_value = KnownNodeAspects_MergeForLoop_Lambda_431::call_tuple_ValueNode_ptr_i32(
                    (*this).merge,
                    *k,
                    *lhs_val,
                    r,
                );
            }
        }
        keep_value
    }
}

impl KnaMap_u32_AvailableExpression_DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_Lambda_551 {
    #[inline]
    pub unsafe fn call_u32_ref_AvailableExpression_ref_AvailableExpres(
        this: *const Self,
        k: u32,
        lhs_val: KnownNodeAspects_AvailableExpression,
        rhs_val: *const KnownNodeAspects_AvailableExpression,
    ) -> bool {
        let keep_value = KnownNodeAspects_Merge_Lambda_274::call((*this).merge, k, lhs_val, rhs_val);
        keep_value
    }
}

impl maglev_KnaMap_PropertyKey_959f_DestructivelyMergeWith_Lambda_ref_NeverKeepLhsOnly_Lambda_551_9e007 {
    #[inline]
    pub unsafe fn maglev_call_PropertyKey_ref_KnaMap_ValueNode_ptr_ValueNode__0b34a(
        this: *const Self,
        k: PropertyKey,
        lhs_val: *mut maglev_KnaMap_0a1cf<*mut ValueNode, *mut ValueNode>,
        rhs_val: *const maglev_KnaMap_0a1cf<*mut ValueNode, *mut ValueNode>,
    ) -> bool {
        let keep_value = KnownNodeAspects_Merge_Lambda_289::call((*this).merge, k, lhs_val, rhs_val);
        keep_value
    }
}

impl maglev_KnaMap_PropertyKey_959f_DestructivelyMergeWith_Lambda_ref_NeverKeepLhsOnly_Lambda_551_2f6ed {
    #[inline]
    pub unsafe fn maglev_call_PropertyKey_ref_KnaMap_ValueNode_ptr_ValueNode__a7611(
        this: *const Self,
        k: PropertyKey,
        lhs_val: *mut maglev_KnaMap_0a1cf<*mut ValueNode, *mut ValueNode>,
        rhs_val: *const maglev_KnaMap_0a1cf<*mut ValueNode, *mut ValueNode>,
    ) -> bool {
        let keep_value = KnownNodeAspects_MergeForLoop_Lambda_350::call((*this).merge, k, lhs_val, rhs_val);
        keep_value
    }
}

impl KnaMap_PropertyKey_959f_DestructivelyMergeWith_Lambda_ref_Lambda_ref_Lambda_551 {
    #[inline]
    pub unsafe fn maglev_call_PropertyKey_ref_KnaMap_ValueNode_ptr_ValueNode__bfc35(
        this: *const Self,
        k: PropertyKey,
        lhs_val: *mut maglev_KnaMap_0a1cf<*mut ValueNode, *mut ValueNode>,
        rhs_val: *const maglev_KnaMap_0a1cf<*mut ValueNode, *mut ValueNode>,
    ) -> bool {
        let keep_value = KnownNodeAspects_MergeForLoop_Lambda_381::call((*this).merge, k, lhs_val, rhs_val);
        keep_value
    }
}

impl KnaMap_ValueNode_ptr_NodeInfo_DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_Lambda_551 {
    #[inline]
    pub unsafe fn call_ValueNode_ptr_ref_NodeInfo_ref_NodeInfo_ref_con(
        this: *const Self,
        k: *mut ValueNode,
        lhs_val: *mut NodeInfo,
        rhs_val: *const NodeInfo,
    ) -> bool {
        let keep_value = KnownNodeAspects_Merge_Lambda_261::call((*this).merge, k, lhs_val, rhs_val);
        keep_value
    }
}

impl KnaMap_ValueNode_ptr_ValueNode_ptr_DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_Lambda_551 {
    #[inline]
    pub unsafe fn maglev_call_ValueNode_ptr_ref_ValueNode_ptr_ref_ValueNode_p_12b85(
        this: *const Self,
        k: *const *mut ValueNode,
        lhs_val: *mut *mut ValueNode,
        rhs_val: *const *mut ValueNode,
    ) -> bool {
        let mut keep_value =
            KnownNodeAspects_MergeForLoop_Lambda_call_Lambda_353::call((*this).merge, *k, *lhs_val, *rhs_val);
        if !keep_value && !(*lhs_val).is_null() && !(*rhs_val).is_null() {
            let l = ValueNode::UnwrapIdentities(*lhs_val);
            let r = ValueNode::UnwrapIdentities(*rhs_val);
            if l != *lhs_val || r != *rhs_val {
                *lhs_val = l;
                keep_value = KnownNodeAspects_MergeForLoop_Lambda_call_Lambda_353::call((*this).merge, *k, *lhs_val, r);
            }
        }
        keep_value
    }
}

impl KnaMap_ValueNode_ptr_ValueNode_ptr_DestructivelyMergeWith_Lambda_ref_Lambda_ref_Lambda_551 {
    #[inline]
    pub unsafe fn maglev_call_ValueNode_ptr_ref_ValueNode_ptr_ref_ValueNode_p_cbad2(
        this: *const Self,
        k: *const *mut ValueNode,
        lhs_val: *mut *mut ValueNode,
        rhs_val: *const *mut ValueNode,
    ) -> bool {
        let mut keep_value = KnownNodeAspects_MergeForLoop_Lambda_375::call((*this).merge, *k, lhs_val, *rhs_val);
        if !keep_value && !(*lhs_val).is_null() && !(*rhs_val).is_null() {
            let l = ValueNode::UnwrapIdentities(*lhs_val);
            let r = ValueNode::UnwrapIdentities(*rhs_val);
            if l != *lhs_val || r != *rhs_val {
                *lhs_val = l;
                keep_value = KnownNodeAspects_MergeForLoop_Lambda_375::call((*this).merge, *k, lhs_val, r);
            }
        }
        keep_value
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct KnaMap_DestructivelyMergeWith_Lambda_567<
    Key,
    Value,
    const kMaxKeys: usize,
    MergeFunc,
    KeepLhsOnlyFunc,
    T,
    U,
    const N: usize,
    V,
> {
    pub rhs_it: *mut KnaMap_const_iterator<Key, Value, kMaxKeys, N, V>,
    pub rhs_end: *mut KnaMap_const_iterator<Key, Value, kMaxKeys, N, V>,
    pub eval_entry: *mut KnaMap_DestructivelyMergeWith_Lambda_551<Key, Value, kMaxKeys, MergeFunc, KeepLhsOnlyFunc, T>,
    pub keep_lhs_only: *mut U,
    pub _of: std::marker::PhantomData<(Key, Value, MergeFunc, KeepLhsOnlyFunc)>,
}

#[cfg(feature = "unittests")]
pub type KnaMap_i32_KnaMap_i32_i32_4_4_DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_Lambda_567 =
    KnaMap_DestructivelyMergeWith_Lambda_567<
        i32,
        KnaMap_i32_i32_4,
        4,
        KnaMapTest_FindConstVsMutableAndSharedInnerMapDestructiveMerge_Test_TestBody_Lambda,
        NeverKeepLhsOnly,
        KnaMapTest_FindConstVsMutableAndSharedInnerMapDestructiveMerge_Test_TestBody_Lambda,
        NeverKeepLhsOnly,
        128,
        maglev_KnaMap_InternalNode_a30cf<i32, KnaMap_i32_i32_4>,
    >;

pub type KnaMap_u32_AvailableExpression_DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_Lambda_567 =
    KnaMap_DestructivelyMergeWith_Lambda_567<
        u32,
        KnownNodeAspects_AvailableExpression,
        8,
        KnownNodeAspects_Merge_Lambda_274,
        NeverKeepLhsOnly,
        KnownNodeAspects_Merge_Lambda_274,
        NeverKeepLhsOnly,
        192,
        maglev_KnaMap_InternalNode_aa5d7<u32, KnownNodeAspects_AvailableExpression>,
    >;

#[cfg(feature = "unittests")]
pub type maglev_KnaMap_u32_MockAvailableExpression_4_DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_Lambda_567_65a43 =
    KnaMap_DestructivelyMergeWith_Lambda_567<
        u32,
        MockAvailableExpression,
        4,
        KnaMapTest_DestructivelyMergeWithNodeInfoAndAvailableExpressionFlavors_Test_TestBody_Lambda_489,
        NeverKeepLhsOnly,
        KnaMapTest_DestructivelyMergeWithNodeInfoAndAvailableExpressionFlavors_Test_TestBody_Lambda_489,
        NeverKeepLhsOnly,
        48,
        maglev_KnaMap_InternalNode_a30cf<u32, MockAvailableExpression>,
    >;

#[cfg(feature = "unittests")]
pub type maglev_KnaMap_u32_MockAvailableExpression_4_DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_Lambda_567_ed913 =
    KnaMap_DestructivelyMergeWith_Lambda_567<
        u32,
        MockAvailableExpression,
        4,
        KnaMapTest_DestructivelyMergeWithNodeInfoAndAvailableExpressionFlavors_Test_TestBody_Lambda_475,
        NeverKeepLhsOnly,
        KnaMapTest_DestructivelyMergeWithNodeInfoAndAvailableExpressionFlavors_Test_TestBody_Lambda_475,
        NeverKeepLhsOnly,
        48,
        maglev_KnaMap_InternalNode_a30cf<u32, MockAvailableExpression>,
    >;

#[cfg(feature = "unittests")]
pub type KnaMap_i32_i32_DestructivelyMergeWith_Lambda_Lambda_Lambda_567 = KnaMap_DestructivelyMergeWith_Lambda_567<
    i32,
    i32,
    8,
    KnaMapTest_RunRandomizedDifferentialAgainstStdMap_Lambda_264<KnaMap_i32_i32>,
    KnaMapTest_RunRandomizedDifferentialAgainstStdMap_Lambda_268<KnaMap_i32_i32>,
    KnaMapTest_RunRandomizedDifferentialAgainstStdMap_Lambda_264<KnaMap_i32_i32>,
    KnaMapTest_RunRandomizedDifferentialAgainstStdMap_Lambda_268<KnaMap_i32_i32>,
    64,
    maglev_KnaMap_InternalNode_aa5d7<i32, i32>,
>;

#[cfg(feature = "unittests")]
pub type KnaMap_i32_i32_DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_Lambda_567 =
    KnaMap_DestructivelyMergeWith_Lambda_567<
        i32,
        i32,
        8,
        KnaMapTest_RunRandomizedDifferentialAgainstStdMap_Lambda_245<KnaMap_i32_i32>,
        NeverKeepLhsOnly,
        KnaMapTest_RunRandomizedDifferentialAgainstStdMap_Lambda_245<KnaMap_i32_i32>,
        NeverKeepLhsOnly,
        64,
        maglev_KnaMap_InternalNode_aa5d7<i32, i32>,
    >;

pub type KnaMap_58f6_DestructivelyMergeWith_DefaultMergeFunc_882d_Lambda_567 = KnaMap_DestructivelyMergeWith_Lambda_567<
    pair<*mut ValueNode, *mut ValueNode>,
    *mut ValueNode,
    8,
    DefaultMergeFunc,
    NeverKeepLhsOnly,
    DefaultMergeFunc,
    NeverKeepLhsOnly,
    192,
    KnaMap_58f6_InternalNode,
>;

#[cfg(feature = "unittests")]
pub type KnaMap_i32_i32_4_DestructivelyMergeWith_Lambda_Lambda_Lambda_567 = KnaMap_DestructivelyMergeWith_Lambda_567<
    i32,
    i32,
    4,
    KnaMapTest_RunRandomizedDifferentialAgainstStdMap_Lambda_264<KnaMap_i32_i32_4>,
    KnaMapTest_RunRandomizedDifferentialAgainstStdMap_Lambda_268<KnaMap_i32_i32_4>,
    KnaMapTest_RunRandomizedDifferentialAgainstStdMap_Lambda_264<KnaMap_i32_i32_4>,
    KnaMapTest_RunRandomizedDifferentialAgainstStdMap_Lambda_268<KnaMap_i32_i32_4>,
    32,
    maglev_KnaMap_InternalNode_a30cf<i32, i32>,
>;

#[cfg(feature = "unittests")]
pub type KnaMap_i32_i32_4_DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_Lambda_567 =
    KnaMap_DestructivelyMergeWith_Lambda_567<
        i32,
        i32,
        4,
        KnaMapTest_RunRandomizedDifferentialAgainstStdMap_Lambda_245<KnaMap_i32_i32_4>,
        NeverKeepLhsOnly,
        KnaMapTest_RunRandomizedDifferentialAgainstStdMap_Lambda_245<KnaMap_i32_i32_4>,
        NeverKeepLhsOnly,
        32,
        maglev_KnaMap_InternalNode_a30cf<i32, i32>,
    >;

pub type KnaMap_i32_i32_4_DestructivelyMergeWith_DefaultMergeFunc_0d9b_Lambda_567 =
    KnaMap_DestructivelyMergeWith_Lambda_567<
        i32,
        i32,
        4,
        DefaultMergeFunc,
        NeverKeepLhsOnly,
        DefaultMergeFunc,
        NeverKeepLhsOnly,
        32,
        maglev_KnaMap_InternalNode_a30cf<i32, i32>,
    >;

pub type KnaMap_ValueNode_ptr_ValueNode_ptr_DestructivelyMergeWith_DefaultMergeFunc_a509_Lambda_567 =
    KnaMap_DestructivelyMergeWith_Lambda_567<
        *mut ValueNode,
        *mut ValueNode,
        8,
        DefaultMergeFunc,
        NeverKeepLhsOnly,
        DefaultMergeFunc,
        NeverKeepLhsOnly,
        128,
        maglev_KnaMap_InternalNode_12389<*mut ValueNode, *mut ValueNode>,
    >;

pub type KnaMap_ValueNode_ptr_ValueNode_ptr_DestructivelyMergeWith_Lambda_ref_Lambda_ref_Lambda_567 =
    KnaMap_DestructivelyMergeWith_Lambda_567<
        *mut ValueNode,
        *mut ValueNode,
        8,
        *mut KnownNodeAspects_MergeForLoop_Lambda_375,
        *mut KnownNodeAspects_MergeForLoop_Lambda_371,
        KnownNodeAspects_MergeForLoop_Lambda_375,
        KnownNodeAspects_MergeForLoop_Lambda_371,
        128,
        maglev_KnaMap_InternalNode_12389<*mut ValueNode, *mut ValueNode>,
    >;

pub type KnaMap_ValueNode_ptr_ValueNode_ptr_DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_Lambda_567 =
    KnaMap_DestructivelyMergeWith_Lambda_567<
        *mut ValueNode,
        *mut ValueNode,
        8,
        KnownNodeAspects_MergeForLoop_Lambda_call_Lambda_353,
        NeverKeepLhsOnly,
        KnownNodeAspects_MergeForLoop_Lambda_call_Lambda_353,
        NeverKeepLhsOnly,
        128,
        maglev_KnaMap_InternalNode_12389<*mut ValueNode, *mut ValueNode>,
    >;

pub type maglev_KnaMap_PropertyKey_959f_DestructivelyMergeWith_Lambda_ref_NeverKeepLhsOnly_Lambda_567_01b22 =
    KnaMap_DestructivelyMergeWith_Lambda_567<
        PropertyKey,
        maglev_KnaMap_0a1cf<*mut ValueNode, *mut ValueNode>,
        8,
        *mut KnownNodeAspects_MergeForLoop_Lambda_350,
        NeverKeepLhsOnly,
        KnownNodeAspects_MergeForLoop_Lambda_350,
        NeverKeepLhsOnly,
        256,
        KnaMap_PropertyKey_959f_InternalNode,
    >;

pub type KnaMap_PropertyKey_959f_DestructivelyMergeWith_Lambda_ref_Lambda_ref_Lambda_567 =
    KnaMap_DestructivelyMergeWith_Lambda_567<
        PropertyKey,
        maglev_KnaMap_0a1cf<*mut ValueNode, *mut ValueNode>,
        8,
        *mut KnownNodeAspects_MergeForLoop_Lambda_381,
        *mut KnownNodeAspects_MergeForLoop_Lambda_387,
        KnownNodeAspects_MergeForLoop_Lambda_381,
        KnownNodeAspects_MergeForLoop_Lambda_387,
        256,
        KnaMap_PropertyKey_959f_InternalNode,
    >;

pub type maglev_KnaMap_PropertyKey_959f_DestructivelyMergeWith_Lambda_ref_NeverKeepLhsOnly_Lambda_567_e37d4 =
    KnaMap_DestructivelyMergeWith_Lambda_567<
        PropertyKey,
        maglev_KnaMap_0a1cf<*mut ValueNode, *mut ValueNode>,
        8,
        *mut KnownNodeAspects_Merge_Lambda_289,
        NeverKeepLhsOnly,
        KnownNodeAspects_Merge_Lambda_289,
        NeverKeepLhsOnly,
        256,
        KnaMap_PropertyKey_959f_InternalNode,
    >;

pub type KnaMap_ValueNode_ptr_NodeInfo_DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_Lambda_567 =
    KnaMap_DestructivelyMergeWith_Lambda_567<
        *mut ValueNode,
        NodeInfo,
        8,
        KnownNodeAspects_Merge_Lambda_261,
        NeverKeepLhsOnly,
        KnownNodeAspects_Merge_Lambda_261,
        NeverKeepLhsOnly,
        576,
        maglev_KnaMap_InternalNode_12389<*mut ValueNode, NodeInfo>,
    >;

pub type maglev_KnaMap_0f6e_DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_Lambda_567_851b4 =
    KnaMap_DestructivelyMergeWith_Lambda_567<
        tuple_ValueNode_ptr_i32,
        *mut ValueNode,
        8,
        KnownNodeAspects_MergeForLoop_Lambda_431,
        NeverKeepLhsOnly,
        KnownNodeAspects_MergeForLoop_Lambda_431,
        NeverKeepLhsOnly,
        192,
        maglev_KnaMap_InternalNode_b717b<tuple_ValueNode_ptr_i32>,
    >;

pub type KnaMap_0f6e_DestructivelyMergeWith_DefaultMergeFunc_99da_Lambda_567 = KnaMap_DestructivelyMergeWith_Lambda_567<
    tuple_ValueNode_ptr_i32,
    *mut ValueNode,
    8,
    DefaultMergeFunc,
    NeverKeepLhsOnly,
    DefaultMergeFunc,
    NeverKeepLhsOnly,
    192,
    maglev_KnaMap_InternalNode_b717b<tuple_ValueNode_ptr_i32>,
>;

pub type maglev_KnaMap_0f6e_DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_Lambda_567_698cd =
    KnaMap_DestructivelyMergeWith_Lambda_567<
        tuple_ValueNode_ptr_i32,
        *mut ValueNode,
        8,
        KnownNodeAspects_MergeForLoop_Lambda_407,
        NeverKeepLhsOnly,
        KnownNodeAspects_MergeForLoop_Lambda_407,
        NeverKeepLhsOnly,
        192,
        maglev_KnaMap_InternalNode_b717b<tuple_ValueNode_ptr_i32>,
    >;

#[cfg(feature = "unittests")]
pub type maglev_KnaMap_i32_MockNodeInfo_4_DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_Lambda_567_668fc =
    KnaMap_DestructivelyMergeWith_Lambda_567<
        i32,
        MockNodeInfo,
        4,
        KnaMapTest_DestructivelyMergeWithNodeInfoAndAvailableExpressionFlavors_Test_TestBody_Lambda_439,
        NeverKeepLhsOnly,
        KnaMapTest_DestructivelyMergeWithNodeInfoAndAvailableExpressionFlavors_Test_TestBody_Lambda_439,
        NeverKeepLhsOnly,
        48,
        maglev_KnaMap_InternalNode_a30cf<i32, MockNodeInfo>,
    >;

#[cfg(feature = "unittests")]
pub type maglev_KnaMap_i32_MockNodeInfo_4_DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_Lambda_567_4ff5e =
    KnaMap_DestructivelyMergeWith_Lambda_567<
        i32,
        MockNodeInfo,
        4,
        KnaMapTest_DestructivelyMergeWithNodeInfoAndAvailableExpressionFlavors_Test_TestBody_Lambda_456,
        NeverKeepLhsOnly,
        KnaMapTest_DestructivelyMergeWithNodeInfoAndAvailableExpressionFlavors_Test_TestBody_Lambda_456,
        NeverKeepLhsOnly,
        48,
        maglev_KnaMap_InternalNode_a30cf<i32, MockNodeInfo>,
    >;

impl KnaMap_58f6_DestructivelyMergeWith_DefaultMergeFunc_882d_Lambda_567 {
    #[inline]
    pub unsafe fn maglev_call_Lambda_LeafNode_ptr_ref_bool_Lambda_ref_const_567_4d3d5(
        this: *const Self,
        leaf: *mut *mut KnaMap_58f6_LeafNode,
        mut unshared: bool,
        unshare_fn: *mut KnaMap_58f6_DestructivelyMergeWith_DefaultMergeFunc_882d_Lambda_638,
    ) -> usize {
        let old_count = (**leaf).base.num_keys as usize;
        let mut write_idx: usize = 0;
        for i in 0..old_count {
            let k = KnaMap_58f6_LeafNode::key(*leaf, i);
            while KnaMap_58f6_const_iterator::op_ne((*this).rhs_it, (*this).rhs_end)
                && __Cr_op_lt_strong_ordering__CmpUnspecifiedParam_a8185(
                    op_cmp_ValueNode_ptr_1701((*KnaMap_58f6_const_iterator::op_arrow((*this).rhs_it)).first, *k),
                    _CmpUnspecifiedParam { _empty: 0 },
                )
            {
                KnaMap_58f6_const_iterator::maglev_op_inc_3243d((*this).rhs_it);
            }
            let has_rhs = KnaMap_58f6_const_iterator::op_ne((*this).rhs_it, (*this).rhs_end)
                && op_eq_ValueNode_ptr_daa7((*KnaMap_58f6_const_iterator::op_arrow((*this).rhs_it)).first, *k);
            let rhs_val_ptr: *const *mut ValueNode = if has_rhs {
                &raw const (*KnaMap_58f6_const_iterator::op_arrow((*this).rhs_it)).second
            } else {
                std::ptr::null::<*mut ValueNode>()
            };
            if has_rhs {
                KnaMap_58f6_const_iterator::maglev_op_inc_3243d((*this).rhs_it);
            }
            if !has_rhs {
                continue;
            }
            if !unshared {
                let mut temp_val = *KnaMap_58f6_LeafNode::value(*leaf, i);
                let keep: bool = if has_rhs {
                    KnaMap_58f6_DestructivelyMergeWith_DefaultMergeFunc_882d_Lambda_551::call_T(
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
                if write_idx == i && KnaMap_58f6::ValueEquals(temp_val, *KnaMap_58f6_LeafNode::value(*leaf, i)) {
                    write_idx = write_idx.wrapping_add(1);
                    continue;
                }
                KnaMap_58f6_DestructivelyMergeWith_DefaultMergeFunc_882d_Lambda_638::maglev_call_LeafNode_ptr_ref_const_04331(unshare_fn, leaf);
                unshared = true;
                if write_idx != i {
                    pair::<*mut ValueNode, *mut ValueNode>::__Cr_op_assign_T_137b1(
                        &raw mut (*KnaMap_58f6_LeafNode::entries(*leaf).add(write_idx)).first,
                        KnaMap_58f6_LeafNode::key(*leaf, i),
                    );
                }
                *KnaMap_58f6_LeafNode::value(*leaf, {
                    let v_1 = write_idx;
                    write_idx = v_1.wrapping_add(1);
                    v_1
                }) = temp_val;
                continue;
            }
            let keep: bool = if has_rhs {
                KnaMap_58f6_DestructivelyMergeWith_DefaultMergeFunc_882d_Lambda_551::call_T(
                    (*this).eval_entry,
                    k,
                    KnaMap_58f6_LeafNode::value(*leaf, i),
                    *rhs_val_ptr,
                )
            } else {
                (*(*this).keep_lhs_only).call::<pair<*mut ValueNode, *mut ValueNode>, *mut ValueNode>(
                    k,
                    KnaMap_58f6_LeafNode::value(*leaf, i),
                )
            };
            if keep {
                if write_idx != i {
                    __Cr_pair_0767_40767::op_assign_pair_0767_ref(
                        KnaMap_58f6_LeafNode::entries(*leaf).add(write_idx),
                        KnaMap_58f6_LeafNode::entries(*leaf).add(i),
                    );
                }
                write_idx = write_idx.wrapping_add(1);
            }
        }
        if !unshared && write_idx > 0 && write_idx < old_count {
            KnaMap_58f6_DestructivelyMergeWith_DefaultMergeFunc_882d_Lambda_638::maglev_call_LeafNode_ptr_ref_const_04331(unshare_fn, leaf);
        }
        write_idx
    }

    #[inline]
    pub unsafe fn maglev_call_Lambda_LeafNode_ptr_ref_bool_Lambda_ref_const_567_115b6(
        this: *const Self,
        leaf: *mut *mut KnaMap_58f6_LeafNode,
        mut unshared: bool,
        unshare_fn: *mut KnaMap_58f6_DestructivelyMergeWith_DefaultMergeFunc_882d_Lambda_694,
    ) -> usize {
        let old_count = (**leaf).base.num_keys as usize;
        let mut write_idx: usize = 0;
        for i in 0..old_count {
            let k = KnaMap_58f6_LeafNode::key(*leaf, i);
            while KnaMap_58f6_const_iterator::op_ne((*this).rhs_it, (*this).rhs_end)
                && __Cr_op_lt_strong_ordering__CmpUnspecifiedParam_a8185(
                    op_cmp_ValueNode_ptr_1701((*KnaMap_58f6_const_iterator::op_arrow((*this).rhs_it)).first, *k),
                    _CmpUnspecifiedParam { _empty: 0 },
                )
            {
                KnaMap_58f6_const_iterator::maglev_op_inc_3243d((*this).rhs_it);
            }
            let has_rhs = KnaMap_58f6_const_iterator::op_ne((*this).rhs_it, (*this).rhs_end)
                && op_eq_ValueNode_ptr_daa7((*KnaMap_58f6_const_iterator::op_arrow((*this).rhs_it)).first, *k);
            let rhs_val_ptr: *const *mut ValueNode = if has_rhs {
                &raw const (*KnaMap_58f6_const_iterator::op_arrow((*this).rhs_it)).second
            } else {
                std::ptr::null::<*mut ValueNode>()
            };
            if has_rhs {
                KnaMap_58f6_const_iterator::maglev_op_inc_3243d((*this).rhs_it);
            }
            if !has_rhs {
                continue;
            }
            if !unshared {
                let mut temp_val = *KnaMap_58f6_LeafNode::value(*leaf, i);
                let keep: bool = if has_rhs {
                    KnaMap_58f6_DestructivelyMergeWith_DefaultMergeFunc_882d_Lambda_551::call_T(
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
                if write_idx == i && KnaMap_58f6::ValueEquals(temp_val, *KnaMap_58f6_LeafNode::value(*leaf, i)) {
                    write_idx = write_idx.wrapping_add(1);
                    continue;
                }
                KnaMap_58f6_DestructivelyMergeWith_DefaultMergeFunc_882d_Lambda_694::maglev_call_LeafNode_ptr_ref_const_5ebe7(unshare_fn, leaf);
                unshared = true;
                if write_idx != i {
                    pair::<*mut ValueNode, *mut ValueNode>::__Cr_op_assign_T_137b1(
                        &raw mut (*KnaMap_58f6_LeafNode::entries(*leaf).add(write_idx)).first,
                        KnaMap_58f6_LeafNode::key(*leaf, i),
                    );
                }
                *KnaMap_58f6_LeafNode::value(*leaf, {
                    let v_1 = write_idx;
                    write_idx = v_1.wrapping_add(1);
                    v_1
                }) = temp_val;
                continue;
            }
            let keep: bool = if has_rhs {
                KnaMap_58f6_DestructivelyMergeWith_DefaultMergeFunc_882d_Lambda_551::call_T(
                    (*this).eval_entry,
                    k,
                    KnaMap_58f6_LeafNode::value(*leaf, i),
                    *rhs_val_ptr,
                )
            } else {
                (*(*this).keep_lhs_only).call::<pair<*mut ValueNode, *mut ValueNode>, *mut ValueNode>(
                    k,
                    KnaMap_58f6_LeafNode::value(*leaf, i),
                )
            };
            if keep {
                if write_idx != i {
                    __Cr_pair_0767_40767::op_assign_pair_0767_ref(
                        KnaMap_58f6_LeafNode::entries(*leaf).add(write_idx),
                        KnaMap_58f6_LeafNode::entries(*leaf).add(i),
                    );
                }
                write_idx = write_idx.wrapping_add(1);
            }
        }
        if !unshared && write_idx > 0 && write_idx < old_count {
            KnaMap_58f6_DestructivelyMergeWith_DefaultMergeFunc_882d_Lambda_694::maglev_call_LeafNode_ptr_ref_const_5ebe7(unshare_fn, leaf);
        }
        write_idx
    }
}

impl maglev_KnaMap_0f6e_DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_Lambda_567_698cd {
    #[inline]
    pub unsafe fn maglev_call_Lambda_LeafNode_ptr_ref_bool_Lambda_ref_const_567_55017(
        this: *const Self,
        leaf: *mut *mut KnaMap_LeafNode<tuple_ValueNode_ptr_i32, *mut ValueNode>,
        mut unshared: bool,
        unshare_fn: *mut maglev_KnaMap_0f6e_DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_Lambda_638_fc358,
    ) -> usize {
        let old_count = (**leaf).base.num_keys as usize;
        let mut write_idx: usize = 0;
        for i in 0..old_count {
            let k = <KnaMap_LeafNode<tuple_ValueNode_ptr_i32, *mut ValueNode>>::key(*leaf, i);
            while KnaMap_0f6e_const_iterator::op_ne((*this).rhs_it, (*this).rhs_end)
                && __Cr_op_lt_strong_ordering__CmpUnspecifiedParam_a8185(
                    op_cmp_ValueNode_ptr_3f89(
                        &raw const (*KnaMap_0f6e_const_iterator::op_arrow((*this).rhs_it)).first,
                        k,
                    ),
                    _CmpUnspecifiedParam { _empty: 0 },
                )
            {
                KnaMap_0f6e_const_iterator::maglev_op_inc_3243d((*this).rhs_it);
            }
            let has_rhs = KnaMap_0f6e_const_iterator::op_ne((*this).rhs_it, (*this).rhs_end)
                && op_eq_ValueNode_ptr_51f4(
                    &raw const (*KnaMap_0f6e_const_iterator::op_arrow((*this).rhs_it)).first,
                    k,
                );
            let rhs_val_ptr: *const *mut ValueNode = if has_rhs {
                &raw const (*KnaMap_0f6e_const_iterator::op_arrow((*this).rhs_it)).second
            } else {
                std::ptr::null::<*mut ValueNode>()
            };
            if has_rhs {
                KnaMap_0f6e_const_iterator::maglev_op_inc_3243d((*this).rhs_it);
            }
            if !has_rhs {
                continue;
            }
            if !unshared {
                let mut temp_val = *<KnaMap_LeafNode<tuple_ValueNode_ptr_i32, *mut ValueNode>>::value(*leaf, i);
                let keep: bool = if has_rhs {
                    maglev_KnaMap_0f6e_DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_Lambda_551_e0f1d::maglev_call_tuple_ValueNode_ptr_i32_ref_ValueNode_ptr_ref_V_3315a((*this).eval_entry, k, &raw mut temp_val, rhs_val_ptr)
                } else {
                    (*(*this).keep_lhs_only).call::<tuple_ValueNode_ptr_i32, *mut ValueNode>(k, &raw mut temp_val)
                };
                if !keep {
                    continue;
                }
                if write_idx == i
                    && maglev_KnaMap_49a03::<tuple_ValueNode_ptr_i32>::ValueEquals(
                        temp_val,
                        *<KnaMap_LeafNode<tuple_ValueNode_ptr_i32, *mut ValueNode>>::value(*leaf, i),
                    )
                {
                    write_idx = write_idx.wrapping_add(1);
                    continue;
                }
                maglev_KnaMap_0f6e_DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_Lambda_638_fc358::maglev_call_LeafNode_ptr_ref_const_04331(unshare_fn, leaf);
                unshared = true;
                if write_idx != i {
                    tuple_ValueNode_ptr_i32::__Cr_op_assign_tuple_ValueNode_ptr_i32_ref_6937f(
                        &raw mut (*<KnaMap_LeafNode<tuple_ValueNode_ptr_i32, *mut ValueNode>>::entries(*leaf)
                            .add(write_idx))
                        .first,
                        <KnaMap_LeafNode<tuple_ValueNode_ptr_i32, *mut ValueNode>>::key(*leaf, i),
                    );
                }
                *<KnaMap_LeafNode<tuple_ValueNode_ptr_i32, *mut ValueNode>>::value(*leaf, {
                    let v_1 = write_idx;
                    write_idx = v_1.wrapping_add(1);
                    v_1
                }) = temp_val;
                continue;
            }
            let keep: bool = if has_rhs {
                maglev_KnaMap_0f6e_DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_Lambda_551_e0f1d::maglev_call_tuple_ValueNode_ptr_i32_ref_ValueNode_ptr_ref_V_3315a((*this).eval_entry, k, <KnaMap_LeafNode<tuple_ValueNode_ptr_i32, *mut ValueNode>>::value(*leaf, i), rhs_val_ptr)
            } else {
                (*(*this).keep_lhs_only).call::<tuple_ValueNode_ptr_i32, *mut ValueNode>(
                    k,
                    <KnaMap_LeafNode<tuple_ValueNode_ptr_i32, *mut ValueNode>>::value(*leaf, i),
                )
            };
            if keep {
                if write_idx != i {
                    pair::<tuple_ValueNode_ptr_i32, *mut ValueNode>::op_assign_pair_5aab_ref(
                        <KnaMap_LeafNode<tuple_ValueNode_ptr_i32, *mut ValueNode>>::entries(*leaf).add(write_idx),
                        <KnaMap_LeafNode<tuple_ValueNode_ptr_i32, *mut ValueNode>>::entries(*leaf).add(i),
                    );
                }
                write_idx = write_idx.wrapping_add(1);
            }
        }
        if !unshared && write_idx > 0 && write_idx < old_count {
            maglev_KnaMap_0f6e_DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_Lambda_638_fc358::maglev_call_LeafNode_ptr_ref_const_04331(unshare_fn, leaf);
        }
        write_idx
    }

    #[inline]
    pub unsafe fn maglev_call_Lambda_LeafNode_ptr_ref_bool_Lambda_ref_const_567_ae55c(
        this: *const Self,
        leaf: *mut *mut KnaMap_LeafNode<tuple_ValueNode_ptr_i32, *mut ValueNode>,
        mut unshared: bool,
        unshare_fn: *mut maglev_KnaMap_0f6e_DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_Lambda_694_f07af,
    ) -> usize {
        let old_count = (**leaf).base.num_keys as usize;
        let mut write_idx: usize = 0;
        for i in 0..old_count {
            let k = <KnaMap_LeafNode<tuple_ValueNode_ptr_i32, *mut ValueNode>>::key(*leaf, i);
            while KnaMap_0f6e_const_iterator::op_ne((*this).rhs_it, (*this).rhs_end)
                && __Cr_op_lt_strong_ordering__CmpUnspecifiedParam_a8185(
                    op_cmp_ValueNode_ptr_3f89(
                        &raw const (*KnaMap_0f6e_const_iterator::op_arrow((*this).rhs_it)).first,
                        k,
                    ),
                    _CmpUnspecifiedParam { _empty: 0 },
                )
            {
                KnaMap_0f6e_const_iterator::maglev_op_inc_3243d((*this).rhs_it);
            }
            let has_rhs = KnaMap_0f6e_const_iterator::op_ne((*this).rhs_it, (*this).rhs_end)
                && op_eq_ValueNode_ptr_51f4(
                    &raw const (*KnaMap_0f6e_const_iterator::op_arrow((*this).rhs_it)).first,
                    k,
                );
            let rhs_val_ptr: *const *mut ValueNode = if has_rhs {
                &raw const (*KnaMap_0f6e_const_iterator::op_arrow((*this).rhs_it)).second
            } else {
                std::ptr::null::<*mut ValueNode>()
            };
            if has_rhs {
                KnaMap_0f6e_const_iterator::maglev_op_inc_3243d((*this).rhs_it);
            }
            if !has_rhs {
                continue;
            }
            if !unshared {
                let mut temp_val = *<KnaMap_LeafNode<tuple_ValueNode_ptr_i32, *mut ValueNode>>::value(*leaf, i);
                let keep: bool = if has_rhs {
                    maglev_KnaMap_0f6e_DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_Lambda_551_e0f1d::maglev_call_tuple_ValueNode_ptr_i32_ref_ValueNode_ptr_ref_V_3315a((*this).eval_entry, k, &raw mut temp_val, rhs_val_ptr)
                } else {
                    (*(*this).keep_lhs_only).call::<tuple_ValueNode_ptr_i32, *mut ValueNode>(k, &raw mut temp_val)
                };
                if !keep {
                    continue;
                }
                if write_idx == i
                    && maglev_KnaMap_49a03::<tuple_ValueNode_ptr_i32>::ValueEquals(
                        temp_val,
                        *<KnaMap_LeafNode<tuple_ValueNode_ptr_i32, *mut ValueNode>>::value(*leaf, i),
                    )
                {
                    write_idx = write_idx.wrapping_add(1);
                    continue;
                }
                maglev_KnaMap_0f6e_DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_Lambda_694_f07af::maglev_call_LeafNode_ptr_ref_const_5ebe7(unshare_fn, leaf);
                unshared = true;
                if write_idx != i {
                    tuple_ValueNode_ptr_i32::__Cr_op_assign_tuple_ValueNode_ptr_i32_ref_6937f(
                        &raw mut (*<KnaMap_LeafNode<tuple_ValueNode_ptr_i32, *mut ValueNode>>::entries(*leaf)
                            .add(write_idx))
                        .first,
                        <KnaMap_LeafNode<tuple_ValueNode_ptr_i32, *mut ValueNode>>::key(*leaf, i),
                    );
                }
                *<KnaMap_LeafNode<tuple_ValueNode_ptr_i32, *mut ValueNode>>::value(*leaf, {
                    let v_1 = write_idx;
                    write_idx = v_1.wrapping_add(1);
                    v_1
                }) = temp_val;
                continue;
            }
            let keep: bool = if has_rhs {
                maglev_KnaMap_0f6e_DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_Lambda_551_e0f1d::maglev_call_tuple_ValueNode_ptr_i32_ref_ValueNode_ptr_ref_V_3315a((*this).eval_entry, k, <KnaMap_LeafNode<tuple_ValueNode_ptr_i32, *mut ValueNode>>::value(*leaf, i), rhs_val_ptr)
            } else {
                (*(*this).keep_lhs_only).call::<tuple_ValueNode_ptr_i32, *mut ValueNode>(
                    k,
                    <KnaMap_LeafNode<tuple_ValueNode_ptr_i32, *mut ValueNode>>::value(*leaf, i),
                )
            };
            if keep {
                if write_idx != i {
                    pair::<tuple_ValueNode_ptr_i32, *mut ValueNode>::op_assign_pair_5aab_ref(
                        <KnaMap_LeafNode<tuple_ValueNode_ptr_i32, *mut ValueNode>>::entries(*leaf).add(write_idx),
                        <KnaMap_LeafNode<tuple_ValueNode_ptr_i32, *mut ValueNode>>::entries(*leaf).add(i),
                    );
                }
                write_idx = write_idx.wrapping_add(1);
            }
        }
        if !unshared && write_idx > 0 && write_idx < old_count {
            maglev_KnaMap_0f6e_DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_Lambda_694_f07af::maglev_call_LeafNode_ptr_ref_const_5ebe7(unshare_fn, leaf);
        }
        write_idx
    }
}

impl maglev_KnaMap_0f6e_DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_Lambda_567_851b4 {
    #[inline]
    pub unsafe fn maglev_call_Lambda_LeafNode_ptr_ref_bool_Lambda_ref_const_567_58636(
        this: *const Self,
        leaf: *mut *mut KnaMap_LeafNode<tuple_ValueNode_ptr_i32, *mut ValueNode>,
        mut unshared: bool,
        unshare_fn: *mut maglev_KnaMap_0f6e_DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_Lambda_638_32bfe,
    ) -> usize {
        let old_count = (**leaf).base.num_keys as usize;
        let mut write_idx: usize = 0;
        for i in 0..old_count {
            let k = <KnaMap_LeafNode<tuple_ValueNode_ptr_i32, *mut ValueNode>>::key(*leaf, i);
            while KnaMap_0f6e_const_iterator::op_ne((*this).rhs_it, (*this).rhs_end)
                && __Cr_op_lt_strong_ordering__CmpUnspecifiedParam_a8185(
                    op_cmp_ValueNode_ptr_3f89(
                        &raw const (*KnaMap_0f6e_const_iterator::op_arrow((*this).rhs_it)).first,
                        k,
                    ),
                    _CmpUnspecifiedParam { _empty: 0 },
                )
            {
                KnaMap_0f6e_const_iterator::maglev_op_inc_3243d((*this).rhs_it);
            }
            let has_rhs = KnaMap_0f6e_const_iterator::op_ne((*this).rhs_it, (*this).rhs_end)
                && op_eq_ValueNode_ptr_51f4(
                    &raw const (*KnaMap_0f6e_const_iterator::op_arrow((*this).rhs_it)).first,
                    k,
                );
            let rhs_val_ptr: *const *mut ValueNode = if has_rhs {
                &raw const (*KnaMap_0f6e_const_iterator::op_arrow((*this).rhs_it)).second
            } else {
                std::ptr::null::<*mut ValueNode>()
            };
            if has_rhs {
                KnaMap_0f6e_const_iterator::maglev_op_inc_3243d((*this).rhs_it);
            }
            if !has_rhs {
                continue;
            }
            if !unshared {
                let mut temp_val = *<KnaMap_LeafNode<tuple_ValueNode_ptr_i32, *mut ValueNode>>::value(*leaf, i);
                let keep: bool = if has_rhs {
                    maglev_KnaMap_0f6e_DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_Lambda_551_4839e::maglev_call_tuple_ValueNode_ptr_i32_ref_ValueNode_ptr_ref_V_a50ab((*this).eval_entry, k, &raw mut temp_val, rhs_val_ptr)
                } else {
                    (*(*this).keep_lhs_only).call::<tuple_ValueNode_ptr_i32, *mut ValueNode>(k, &raw mut temp_val)
                };
                if !keep {
                    continue;
                }
                if write_idx == i
                    && maglev_KnaMap_49a03::<tuple_ValueNode_ptr_i32>::ValueEquals(
                        temp_val,
                        *<KnaMap_LeafNode<tuple_ValueNode_ptr_i32, *mut ValueNode>>::value(*leaf, i),
                    )
                {
                    write_idx = write_idx.wrapping_add(1);
                    continue;
                }
                maglev_KnaMap_0f6e_DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_Lambda_638_32bfe::maglev_call_LeafNode_ptr_ref_const_04331(unshare_fn, leaf);
                unshared = true;
                if write_idx != i {
                    tuple_ValueNode_ptr_i32::__Cr_op_assign_tuple_ValueNode_ptr_i32_ref_6937f(
                        &raw mut (*<KnaMap_LeafNode<tuple_ValueNode_ptr_i32, *mut ValueNode>>::entries(*leaf)
                            .add(write_idx))
                        .first,
                        <KnaMap_LeafNode<tuple_ValueNode_ptr_i32, *mut ValueNode>>::key(*leaf, i),
                    );
                }
                *<KnaMap_LeafNode<tuple_ValueNode_ptr_i32, *mut ValueNode>>::value(*leaf, {
                    let v_1 = write_idx;
                    write_idx = v_1.wrapping_add(1);
                    v_1
                }) = temp_val;
                continue;
            }
            let keep: bool = if has_rhs {
                maglev_KnaMap_0f6e_DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_Lambda_551_4839e::maglev_call_tuple_ValueNode_ptr_i32_ref_ValueNode_ptr_ref_V_a50ab((*this).eval_entry, k, <KnaMap_LeafNode<tuple_ValueNode_ptr_i32, *mut ValueNode>>::value(*leaf, i), rhs_val_ptr)
            } else {
                (*(*this).keep_lhs_only).call::<tuple_ValueNode_ptr_i32, *mut ValueNode>(
                    k,
                    <KnaMap_LeafNode<tuple_ValueNode_ptr_i32, *mut ValueNode>>::value(*leaf, i),
                )
            };
            if keep {
                if write_idx != i {
                    pair::<tuple_ValueNode_ptr_i32, *mut ValueNode>::op_assign_pair_5aab_ref(
                        <KnaMap_LeafNode<tuple_ValueNode_ptr_i32, *mut ValueNode>>::entries(*leaf).add(write_idx),
                        <KnaMap_LeafNode<tuple_ValueNode_ptr_i32, *mut ValueNode>>::entries(*leaf).add(i),
                    );
                }
                write_idx = write_idx.wrapping_add(1);
            }
        }
        if !unshared && write_idx > 0 && write_idx < old_count {
            maglev_KnaMap_0f6e_DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_Lambda_638_32bfe::maglev_call_LeafNode_ptr_ref_const_04331(unshare_fn, leaf);
        }
        write_idx
    }

    #[inline]
    pub unsafe fn maglev_call_Lambda_LeafNode_ptr_ref_bool_Lambda_ref_const_567_154c7(
        this: *const Self,
        leaf: *mut *mut KnaMap_LeafNode<tuple_ValueNode_ptr_i32, *mut ValueNode>,
        mut unshared: bool,
        unshare_fn: *mut maglev_KnaMap_0f6e_DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_Lambda_694_4e87c,
    ) -> usize {
        let old_count = (**leaf).base.num_keys as usize;
        let mut write_idx: usize = 0;
        for i in 0..old_count {
            let k = <KnaMap_LeafNode<tuple_ValueNode_ptr_i32, *mut ValueNode>>::key(*leaf, i);
            while KnaMap_0f6e_const_iterator::op_ne((*this).rhs_it, (*this).rhs_end)
                && __Cr_op_lt_strong_ordering__CmpUnspecifiedParam_a8185(
                    op_cmp_ValueNode_ptr_3f89(
                        &raw const (*KnaMap_0f6e_const_iterator::op_arrow((*this).rhs_it)).first,
                        k,
                    ),
                    _CmpUnspecifiedParam { _empty: 0 },
                )
            {
                KnaMap_0f6e_const_iterator::maglev_op_inc_3243d((*this).rhs_it);
            }
            let has_rhs = KnaMap_0f6e_const_iterator::op_ne((*this).rhs_it, (*this).rhs_end)
                && op_eq_ValueNode_ptr_51f4(
                    &raw const (*KnaMap_0f6e_const_iterator::op_arrow((*this).rhs_it)).first,
                    k,
                );
            let rhs_val_ptr: *const *mut ValueNode = if has_rhs {
                &raw const (*KnaMap_0f6e_const_iterator::op_arrow((*this).rhs_it)).second
            } else {
                std::ptr::null::<*mut ValueNode>()
            };
            if has_rhs {
                KnaMap_0f6e_const_iterator::maglev_op_inc_3243d((*this).rhs_it);
            }
            if !has_rhs {
                continue;
            }
            if !unshared {
                let mut temp_val = *<KnaMap_LeafNode<tuple_ValueNode_ptr_i32, *mut ValueNode>>::value(*leaf, i);
                let keep: bool = if has_rhs {
                    maglev_KnaMap_0f6e_DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_Lambda_551_4839e::maglev_call_tuple_ValueNode_ptr_i32_ref_ValueNode_ptr_ref_V_a50ab((*this).eval_entry, k, &raw mut temp_val, rhs_val_ptr)
                } else {
                    (*(*this).keep_lhs_only).call::<tuple_ValueNode_ptr_i32, *mut ValueNode>(k, &raw mut temp_val)
                };
                if !keep {
                    continue;
                }
                if write_idx == i
                    && maglev_KnaMap_49a03::<tuple_ValueNode_ptr_i32>::ValueEquals(
                        temp_val,
                        *<KnaMap_LeafNode<tuple_ValueNode_ptr_i32, *mut ValueNode>>::value(*leaf, i),
                    )
                {
                    write_idx = write_idx.wrapping_add(1);
                    continue;
                }
                maglev_KnaMap_0f6e_DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_Lambda_694_4e87c::maglev_call_LeafNode_ptr_ref_const_5ebe7(unshare_fn, leaf);
                unshared = true;
                if write_idx != i {
                    tuple_ValueNode_ptr_i32::__Cr_op_assign_tuple_ValueNode_ptr_i32_ref_6937f(
                        &raw mut (*<KnaMap_LeafNode<tuple_ValueNode_ptr_i32, *mut ValueNode>>::entries(*leaf)
                            .add(write_idx))
                        .first,
                        <KnaMap_LeafNode<tuple_ValueNode_ptr_i32, *mut ValueNode>>::key(*leaf, i),
                    );
                }
                *<KnaMap_LeafNode<tuple_ValueNode_ptr_i32, *mut ValueNode>>::value(*leaf, {
                    let v_1 = write_idx;
                    write_idx = v_1.wrapping_add(1);
                    v_1
                }) = temp_val;
                continue;
            }
            let keep: bool = if has_rhs {
                maglev_KnaMap_0f6e_DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_Lambda_551_4839e::maglev_call_tuple_ValueNode_ptr_i32_ref_ValueNode_ptr_ref_V_a50ab((*this).eval_entry, k, <KnaMap_LeafNode<tuple_ValueNode_ptr_i32, *mut ValueNode>>::value(*leaf, i), rhs_val_ptr)
            } else {
                (*(*this).keep_lhs_only).call::<tuple_ValueNode_ptr_i32, *mut ValueNode>(
                    k,
                    <KnaMap_LeafNode<tuple_ValueNode_ptr_i32, *mut ValueNode>>::value(*leaf, i),
                )
            };
            if keep {
                if write_idx != i {
                    pair::<tuple_ValueNode_ptr_i32, *mut ValueNode>::op_assign_pair_5aab_ref(
                        <KnaMap_LeafNode<tuple_ValueNode_ptr_i32, *mut ValueNode>>::entries(*leaf).add(write_idx),
                        <KnaMap_LeafNode<tuple_ValueNode_ptr_i32, *mut ValueNode>>::entries(*leaf).add(i),
                    );
                }
                write_idx = write_idx.wrapping_add(1);
            }
        }
        if !unshared && write_idx > 0 && write_idx < old_count {
            maglev_KnaMap_0f6e_DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_Lambda_694_4e87c::maglev_call_LeafNode_ptr_ref_const_5ebe7(unshare_fn, leaf);
        }
        write_idx
    }
}

impl KnaMap_0f6e_DestructivelyMergeWith_DefaultMergeFunc_99da_Lambda_567 {
    #[inline]
    pub unsafe fn maglev_call_Lambda_LeafNode_ptr_ref_bool_Lambda_ref_const_567_0f0aa(
        this: *const Self,
        leaf: *mut *mut KnaMap_LeafNode<tuple_ValueNode_ptr_i32, *mut ValueNode>,
        mut unshared: bool,
        unshare_fn: *mut KnaMap_0f6e_DestructivelyMergeWith_DefaultMergeFunc_99da_Lambda_638,
    ) -> usize {
        let old_count = (**leaf).base.num_keys as usize;
        let mut write_idx: usize = 0;
        for i in 0..old_count {
            let k = <KnaMap_LeafNode<tuple_ValueNode_ptr_i32, *mut ValueNode>>::key(*leaf, i);
            while KnaMap_0f6e_const_iterator::op_ne((*this).rhs_it, (*this).rhs_end)
                && __Cr_op_lt_strong_ordering__CmpUnspecifiedParam_a8185(
                    op_cmp_ValueNode_ptr_3f89(
                        &raw const (*KnaMap_0f6e_const_iterator::op_arrow((*this).rhs_it)).first,
                        k,
                    ),
                    _CmpUnspecifiedParam { _empty: 0 },
                )
            {
                KnaMap_0f6e_const_iterator::maglev_op_inc_3243d((*this).rhs_it);
            }
            let has_rhs = KnaMap_0f6e_const_iterator::op_ne((*this).rhs_it, (*this).rhs_end)
                && op_eq_ValueNode_ptr_51f4(
                    &raw const (*KnaMap_0f6e_const_iterator::op_arrow((*this).rhs_it)).first,
                    k,
                );
            let rhs_val_ptr: *const *mut ValueNode = if has_rhs {
                &raw const (*KnaMap_0f6e_const_iterator::op_arrow((*this).rhs_it)).second
            } else {
                std::ptr::null::<*mut ValueNode>()
            };
            if has_rhs {
                KnaMap_0f6e_const_iterator::maglev_op_inc_3243d((*this).rhs_it);
            }
            if !has_rhs {
                continue;
            }
            if !unshared {
                let mut temp_val = *<KnaMap_LeafNode<tuple_ValueNode_ptr_i32, *mut ValueNode>>::value(*leaf, i);
                let keep: bool = if has_rhs {
                    KnaMap_0f6e_DestructivelyMergeWith_DefaultMergeFunc_99da_Lambda_551::call_T(
                        (*this).eval_entry,
                        k,
                        &raw mut temp_val,
                        *rhs_val_ptr,
                    )
                } else {
                    (*(*this).keep_lhs_only).call::<tuple_ValueNode_ptr_i32, *mut ValueNode>(k, &raw mut temp_val)
                };
                if !keep {
                    continue;
                }
                if write_idx == i
                    && maglev_KnaMap_49a03::<tuple_ValueNode_ptr_i32>::ValueEquals(
                        temp_val,
                        *<KnaMap_LeafNode<tuple_ValueNode_ptr_i32, *mut ValueNode>>::value(*leaf, i),
                    )
                {
                    write_idx = write_idx.wrapping_add(1);
                    continue;
                }
                KnaMap_0f6e_DestructivelyMergeWith_DefaultMergeFunc_99da_Lambda_638::maglev_call_LeafNode_ptr_ref_const_04331(unshare_fn, leaf);
                unshared = true;
                if write_idx != i {
                    tuple_ValueNode_ptr_i32::__Cr_op_assign_tuple_ValueNode_ptr_i32_ref_6937f(
                        &raw mut (*<KnaMap_LeafNode<tuple_ValueNode_ptr_i32, *mut ValueNode>>::entries(*leaf)
                            .add(write_idx))
                        .first,
                        <KnaMap_LeafNode<tuple_ValueNode_ptr_i32, *mut ValueNode>>::key(*leaf, i),
                    );
                }
                *<KnaMap_LeafNode<tuple_ValueNode_ptr_i32, *mut ValueNode>>::value(*leaf, {
                    let v_1 = write_idx;
                    write_idx = v_1.wrapping_add(1);
                    v_1
                }) = temp_val;
                continue;
            }
            let keep: bool = if has_rhs {
                KnaMap_0f6e_DestructivelyMergeWith_DefaultMergeFunc_99da_Lambda_551::call_T(
                    (*this).eval_entry,
                    k,
                    <KnaMap_LeafNode<tuple_ValueNode_ptr_i32, *mut ValueNode>>::value(*leaf, i),
                    *rhs_val_ptr,
                )
            } else {
                (*(*this).keep_lhs_only).call::<tuple_ValueNode_ptr_i32, *mut ValueNode>(
                    k,
                    <KnaMap_LeafNode<tuple_ValueNode_ptr_i32, *mut ValueNode>>::value(*leaf, i),
                )
            };
            if keep {
                if write_idx != i {
                    pair::<tuple_ValueNode_ptr_i32, *mut ValueNode>::op_assign_pair_5aab_ref(
                        <KnaMap_LeafNode<tuple_ValueNode_ptr_i32, *mut ValueNode>>::entries(*leaf).add(write_idx),
                        <KnaMap_LeafNode<tuple_ValueNode_ptr_i32, *mut ValueNode>>::entries(*leaf).add(i),
                    );
                }
                write_idx = write_idx.wrapping_add(1);
            }
        }
        if !unshared && write_idx > 0 && write_idx < old_count {
            KnaMap_0f6e_DestructivelyMergeWith_DefaultMergeFunc_99da_Lambda_638::maglev_call_LeafNode_ptr_ref_const_04331(unshare_fn, leaf);
        }
        write_idx
    }

    #[inline]
    pub unsafe fn maglev_call_Lambda_LeafNode_ptr_ref_bool_Lambda_ref_const_567_721d7(
        this: *const Self,
        leaf: *mut *mut KnaMap_LeafNode<tuple_ValueNode_ptr_i32, *mut ValueNode>,
        mut unshared: bool,
        unshare_fn: *mut KnaMap_0f6e_DestructivelyMergeWith_DefaultMergeFunc_99da_Lambda_694,
    ) -> usize {
        let old_count = (**leaf).base.num_keys as usize;
        let mut write_idx: usize = 0;
        for i in 0..old_count {
            let k = <KnaMap_LeafNode<tuple_ValueNode_ptr_i32, *mut ValueNode>>::key(*leaf, i);
            while KnaMap_0f6e_const_iterator::op_ne((*this).rhs_it, (*this).rhs_end)
                && __Cr_op_lt_strong_ordering__CmpUnspecifiedParam_a8185(
                    op_cmp_ValueNode_ptr_3f89(
                        &raw const (*KnaMap_0f6e_const_iterator::op_arrow((*this).rhs_it)).first,
                        k,
                    ),
                    _CmpUnspecifiedParam { _empty: 0 },
                )
            {
                KnaMap_0f6e_const_iterator::maglev_op_inc_3243d((*this).rhs_it);
            }
            let has_rhs = KnaMap_0f6e_const_iterator::op_ne((*this).rhs_it, (*this).rhs_end)
                && op_eq_ValueNode_ptr_51f4(
                    &raw const (*KnaMap_0f6e_const_iterator::op_arrow((*this).rhs_it)).first,
                    k,
                );
            let rhs_val_ptr: *const *mut ValueNode = if has_rhs {
                &raw const (*KnaMap_0f6e_const_iterator::op_arrow((*this).rhs_it)).second
            } else {
                std::ptr::null::<*mut ValueNode>()
            };
            if has_rhs {
                KnaMap_0f6e_const_iterator::maglev_op_inc_3243d((*this).rhs_it);
            }
            if !has_rhs {
                continue;
            }
            if !unshared {
                let mut temp_val = *<KnaMap_LeafNode<tuple_ValueNode_ptr_i32, *mut ValueNode>>::value(*leaf, i);
                let keep: bool = if has_rhs {
                    KnaMap_0f6e_DestructivelyMergeWith_DefaultMergeFunc_99da_Lambda_551::call_T(
                        (*this).eval_entry,
                        k,
                        &raw mut temp_val,
                        *rhs_val_ptr,
                    )
                } else {
                    (*(*this).keep_lhs_only).call::<tuple_ValueNode_ptr_i32, *mut ValueNode>(k, &raw mut temp_val)
                };
                if !keep {
                    continue;
                }
                if write_idx == i
                    && maglev_KnaMap_49a03::<tuple_ValueNode_ptr_i32>::ValueEquals(
                        temp_val,
                        *<KnaMap_LeafNode<tuple_ValueNode_ptr_i32, *mut ValueNode>>::value(*leaf, i),
                    )
                {
                    write_idx = write_idx.wrapping_add(1);
                    continue;
                }
                KnaMap_0f6e_DestructivelyMergeWith_DefaultMergeFunc_99da_Lambda_694::maglev_call_LeafNode_ptr_ref_const_5ebe7(unshare_fn, leaf);
                unshared = true;
                if write_idx != i {
                    tuple_ValueNode_ptr_i32::__Cr_op_assign_tuple_ValueNode_ptr_i32_ref_6937f(
                        &raw mut (*<KnaMap_LeafNode<tuple_ValueNode_ptr_i32, *mut ValueNode>>::entries(*leaf)
                            .add(write_idx))
                        .first,
                        <KnaMap_LeafNode<tuple_ValueNode_ptr_i32, *mut ValueNode>>::key(*leaf, i),
                    );
                }
                *<KnaMap_LeafNode<tuple_ValueNode_ptr_i32, *mut ValueNode>>::value(*leaf, {
                    let v_1 = write_idx;
                    write_idx = v_1.wrapping_add(1);
                    v_1
                }) = temp_val;
                continue;
            }
            let keep: bool = if has_rhs {
                KnaMap_0f6e_DestructivelyMergeWith_DefaultMergeFunc_99da_Lambda_551::call_T(
                    (*this).eval_entry,
                    k,
                    <KnaMap_LeafNode<tuple_ValueNode_ptr_i32, *mut ValueNode>>::value(*leaf, i),
                    *rhs_val_ptr,
                )
            } else {
                (*(*this).keep_lhs_only).call::<tuple_ValueNode_ptr_i32, *mut ValueNode>(
                    k,
                    <KnaMap_LeafNode<tuple_ValueNode_ptr_i32, *mut ValueNode>>::value(*leaf, i),
                )
            };
            if keep {
                if write_idx != i {
                    pair::<tuple_ValueNode_ptr_i32, *mut ValueNode>::op_assign_pair_5aab_ref(
                        <KnaMap_LeafNode<tuple_ValueNode_ptr_i32, *mut ValueNode>>::entries(*leaf).add(write_idx),
                        <KnaMap_LeafNode<tuple_ValueNode_ptr_i32, *mut ValueNode>>::entries(*leaf).add(i),
                    );
                }
                write_idx = write_idx.wrapping_add(1);
            }
        }
        if !unshared && write_idx > 0 && write_idx < old_count {
            KnaMap_0f6e_DestructivelyMergeWith_DefaultMergeFunc_99da_Lambda_694::maglev_call_LeafNode_ptr_ref_const_5ebe7(unshare_fn, leaf);
        }
        write_idx
    }
}

impl KnaMap_u32_AvailableExpression_DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_Lambda_567 {
    #[inline]
    pub unsafe fn maglev_call_Lambda_LeafNode_ptr_ref_bool_Lambda_ref_const_567_02255(
        this: *const Self,
        leaf: *mut *mut KnaMap_LeafNode<u32, KnownNodeAspects_AvailableExpression>,
        mut unshared: bool,
        unshare_fn: *mut KnaMap_u32_AvailableExpression_DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_Lambda_638,
    ) -> usize {
        let old_count = (**leaf).base.num_keys as usize;
        let mut write_idx: usize = 0;
        for i in 0..old_count {
            let k = <KnaMap_LeafNode<u32, KnownNodeAspects_AvailableExpression>>::key(*leaf, i);
            while KnaMap_u32_AvailableExpression_const_iterator::op_ne((*this).rhs_it, (*this).rhs_end)
                && (*KnaMap_u32_AvailableExpression_const_iterator::op_arrow((*this).rhs_it)).first < *k
            {
                KnaMap_u32_AvailableExpression_const_iterator::maglev_op_inc_d4afb((*this).rhs_it);
            }
            let has_rhs = KnaMap_u32_AvailableExpression_const_iterator::op_ne((*this).rhs_it, (*this).rhs_end)
                && (*KnaMap_u32_AvailableExpression_const_iterator::op_arrow((*this).rhs_it)).first == *k;
            let rhs_val_ptr: *const KnownNodeAspects_AvailableExpression = if has_rhs {
                &raw const (*KnaMap_u32_AvailableExpression_const_iterator::op_arrow((*this).rhs_it)).second
            } else {
                std::ptr::null::<KnownNodeAspects_AvailableExpression>()
            };
            if has_rhs {
                KnaMap_u32_AvailableExpression_const_iterator::maglev_op_inc_d4afb((*this).rhs_it);
            }
            if !has_rhs {
                continue;
            }
            if !unshared {
                let mut temp_val = *<KnaMap_LeafNode<u32, KnownNodeAspects_AvailableExpression>>::value(*leaf, i);
                let keep: bool = if has_rhs {
                    KnaMap_u32_AvailableExpression_DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_Lambda_551::call_u32_ref_AvailableExpression_ref_AvailableExpres((*this).eval_entry, *k, temp_val, rhs_val_ptr)
                } else {
                    (*(*this).keep_lhs_only).call::<u32, KnownNodeAspects_AvailableExpression>(k, &raw mut temp_val)
                };
                if !keep {
                    continue;
                }
                if write_idx == i && <maglev_KnaMap_4b547<u32, KnownNodeAspects_AvailableExpression>>::ValueEquals_AvailableExpression_ref(temp_val, *<KnaMap_LeafNode<u32, KnownNodeAspects_AvailableExpression>>::value(*leaf, i)) {
                    write_idx = write_idx.wrapping_add(1);
                    continue;
                }
                KnaMap_u32_AvailableExpression_DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_Lambda_638::maglev_call_LeafNode_ptr_ref_const_f8325(unshare_fn, leaf);
                unshared = true;
                if write_idx != i {
                    (*<KnaMap_LeafNode<u32, KnownNodeAspects_AvailableExpression>>::entries(*leaf).add(write_idx))
                        .first = *<KnaMap_LeafNode<u32, KnownNodeAspects_AvailableExpression>>::key(*leaf, i);
                }
                *<KnaMap_LeafNode<u32, KnownNodeAspects_AvailableExpression>>::value(*leaf, write_idx) = temp_val;
                write_idx = write_idx.wrapping_add(1);
                continue;
            }
            let keep: bool = if has_rhs {
                KnaMap_u32_AvailableExpression_DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_Lambda_551::call_u32_ref_AvailableExpression_ref_AvailableExpres((*this).eval_entry, *k, *<KnaMap_LeafNode<u32, KnownNodeAspects_AvailableExpression>>::value(*leaf, i), rhs_val_ptr)
            } else {
                (*(*this).keep_lhs_only).call::<u32, KnownNodeAspects_AvailableExpression>(
                    k,
                    <KnaMap_LeafNode<u32, KnownNodeAspects_AvailableExpression>>::value(*leaf, i),
                )
            };
            if keep {
                if write_idx != i {
                    pair::<u32, KnownNodeAspects_AvailableExpression>::__Cr_op_assign_T_a1b69(
                        <KnaMap_LeafNode<u32, KnownNodeAspects_AvailableExpression>>::entries(*leaf).add(write_idx),
                        <KnaMap_LeafNode<u32, KnownNodeAspects_AvailableExpression>>::entries(*leaf).add(i),
                    );
                }
                write_idx = write_idx.wrapping_add(1);
            }
        }
        if !unshared && write_idx > 0 && write_idx < old_count {
            KnaMap_u32_AvailableExpression_DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_Lambda_638::maglev_call_LeafNode_ptr_ref_const_f8325(unshare_fn, leaf);
        }
        write_idx
    }

    #[inline]
    pub unsafe fn maglev_call_Lambda_LeafNode_ptr_ref_bool_Lambda_ref_const_567_01fb4(
        this: *const Self,
        leaf: *mut *mut KnaMap_LeafNode<u32, KnownNodeAspects_AvailableExpression>,
        mut unshared: bool,
        unshare_fn: *mut KnaMap_u32_AvailableExpression_DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_Lambda_694,
    ) -> usize {
        let old_count = (**leaf).base.num_keys as usize;
        let mut write_idx: usize = 0;
        for i in 0..old_count {
            let k = <KnaMap_LeafNode<u32, KnownNodeAspects_AvailableExpression>>::key(*leaf, i);
            while KnaMap_u32_AvailableExpression_const_iterator::op_ne((*this).rhs_it, (*this).rhs_end)
                && (*KnaMap_u32_AvailableExpression_const_iterator::op_arrow((*this).rhs_it)).first < *k
            {
                KnaMap_u32_AvailableExpression_const_iterator::maglev_op_inc_d4afb((*this).rhs_it);
            }
            let has_rhs = KnaMap_u32_AvailableExpression_const_iterator::op_ne((*this).rhs_it, (*this).rhs_end)
                && (*KnaMap_u32_AvailableExpression_const_iterator::op_arrow((*this).rhs_it)).first == *k;
            let rhs_val_ptr: *const KnownNodeAspects_AvailableExpression = if has_rhs {
                &raw const (*KnaMap_u32_AvailableExpression_const_iterator::op_arrow((*this).rhs_it)).second
            } else {
                std::ptr::null::<KnownNodeAspects_AvailableExpression>()
            };
            if has_rhs {
                KnaMap_u32_AvailableExpression_const_iterator::maglev_op_inc_d4afb((*this).rhs_it);
            }
            if !has_rhs {
                continue;
            }
            if !unshared {
                let mut temp_val = *<KnaMap_LeafNode<u32, KnownNodeAspects_AvailableExpression>>::value(*leaf, i);
                let keep: bool = if has_rhs {
                    KnaMap_u32_AvailableExpression_DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_Lambda_551::call_u32_ref_AvailableExpression_ref_AvailableExpres((*this).eval_entry, *k, temp_val, rhs_val_ptr)
                } else {
                    (*(*this).keep_lhs_only).call::<u32, KnownNodeAspects_AvailableExpression>(k, &raw mut temp_val)
                };
                if !keep {
                    continue;
                }
                if write_idx == i && <maglev_KnaMap_4b547<u32, KnownNodeAspects_AvailableExpression>>::ValueEquals_AvailableExpression_ref(temp_val, *<KnaMap_LeafNode<u32, KnownNodeAspects_AvailableExpression>>::value(*leaf, i)) {
                    write_idx = write_idx.wrapping_add(1);
                    continue;
                }
                KnaMap_u32_AvailableExpression_DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_Lambda_694::maglev_call_LeafNode_ptr_ref_const_25ce1(unshare_fn, leaf);
                unshared = true;
                if write_idx != i {
                    (*<KnaMap_LeafNode<u32, KnownNodeAspects_AvailableExpression>>::entries(*leaf).add(write_idx))
                        .first = *<KnaMap_LeafNode<u32, KnownNodeAspects_AvailableExpression>>::key(*leaf, i);
                }
                *<KnaMap_LeafNode<u32, KnownNodeAspects_AvailableExpression>>::value(*leaf, write_idx) = temp_val;
                write_idx = write_idx.wrapping_add(1);
                continue;
            }
            let keep: bool = if has_rhs {
                KnaMap_u32_AvailableExpression_DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_Lambda_551::call_u32_ref_AvailableExpression_ref_AvailableExpres((*this).eval_entry, *k, *<KnaMap_LeafNode<u32, KnownNodeAspects_AvailableExpression>>::value(*leaf, i), rhs_val_ptr)
            } else {
                (*(*this).keep_lhs_only).call::<u32, KnownNodeAspects_AvailableExpression>(
                    k,
                    <KnaMap_LeafNode<u32, KnownNodeAspects_AvailableExpression>>::value(*leaf, i),
                )
            };
            if keep {
                if write_idx != i {
                    pair::<u32, KnownNodeAspects_AvailableExpression>::__Cr_op_assign_T_a1b69(
                        <KnaMap_LeafNode<u32, KnownNodeAspects_AvailableExpression>>::entries(*leaf).add(write_idx),
                        <KnaMap_LeafNode<u32, KnownNodeAspects_AvailableExpression>>::entries(*leaf).add(i),
                    );
                }
                write_idx = write_idx.wrapping_add(1);
            }
        }
        if !unshared && write_idx > 0 && write_idx < old_count {
            KnaMap_u32_AvailableExpression_DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_Lambda_694::maglev_call_LeafNode_ptr_ref_const_25ce1(unshare_fn, leaf);
        }
        write_idx
    }
}

impl maglev_KnaMap_PropertyKey_959f_DestructivelyMergeWith_Lambda_ref_NeverKeepLhsOnly_Lambda_567_e37d4 {
    #[inline]
    pub unsafe fn maglev_call_Lambda_LeafNode_ptr_ref_bool_Lambda_ref_const_567_ae455(
        this: *const Self,
        leaf: *mut *mut KnaMap_PropertyKey_959f_LeafNode,
        mut unshared: bool,
        unshare_fn: *mut maglev_KnaMap_PropertyKey_959f_DestructivelyMergeWith_Lambda_ref_NeverKeepLhsOnly_Lambda_638_ecaa4,
    ) -> usize {
        let old_count = (**leaf).base.num_keys as usize;
        let mut write_idx: usize = 0;
        for i in 0..old_count {
            let k = KnaMap_PropertyKey_959f_LeafNode::key(*leaf, i);
            while KnaMap_PropertyKey_959f_const_iterator::op_ne((*this).rhs_it, (*this).rhs_end)
                && (*KnaMap_PropertyKey_959f_const_iterator::op_arrow((*this).rhs_it)).first.op_lt(*k)
            {
                KnaMap_PropertyKey_959f_const_iterator::maglev_op_inc_c8a69((*this).rhs_it);
            }
            let has_rhs = KnaMap_PropertyKey_959f_const_iterator::op_ne((*this).rhs_it, (*this).rhs_end)
                && (*KnaMap_PropertyKey_959f_const_iterator::op_arrow((*this).rhs_it)).first.op_eq(*k);
            let rhs_val_ptr: *const maglev_KnaMap_0a1cf<*mut ValueNode, *mut ValueNode> = if has_rhs {
                &raw const (*KnaMap_PropertyKey_959f_const_iterator::op_arrow((*this).rhs_it)).second
            } else {
                std::ptr::null::<maglev_KnaMap_0a1cf<*mut ValueNode, *mut ValueNode>>()
            };
            if has_rhs {
                KnaMap_PropertyKey_959f_const_iterator::maglev_op_inc_c8a69((*this).rhs_it);
            }
            if !has_rhs {
                continue;
            }
            if !unshared {
                // `ClearLoadedPropertiesForKey` clears an inner map in place
                // without erasing the outer entry, while `merge_loaded_properties`
                // returns `!lhs.empty()` to prune empty inner maps during merge.
                if has_rhs
                    && <maglev_KnaMap_0a1cf<*mut ValueNode, *mut ValueNode>>::IsSharedWith(
                        KnaMap_PropertyKey_959f_LeafNode::value(*leaf, i),
                        rhs_val_ptr,
                    )
                    && !<maglev_KnaMap_0a1cf<*mut ValueNode, *mut ValueNode>>::empty(
                        KnaMap_PropertyKey_959f_LeafNode::value(*leaf, i),
                    )
                {
                    if write_idx != i {
                        maglev_KnaMap_PropertyKey_959f_DestructivelyMergeWith_Lambda_ref_NeverKeepLhsOnly_Lambda_638_ecaa4::maglev_call_LeafNode_ptr_ref_const_5abab(unshare_fn, leaf);
                        unshared = true;
                        pair_PropertyKey_809d::op_assign_pair_PropertyKey_809d_ref(
                            KnaMap_PropertyKey_959f_LeafNode::entries(*leaf).add(write_idx),
                            KnaMap_PropertyKey_959f_LeafNode::entries(*leaf).add(i),
                        );
                    }
                    write_idx = write_idx.wrapping_add(1);
                    continue;
                }
                let mut temp_val = <maglev_KnaMap_0a1cf<*mut ValueNode, *mut ValueNode>>::new(
                    KnaMap_PropertyKey_959f_LeafNode::value(*leaf, i),
                );
                let _temp_val = rt::guard(&raw mut temp_val);
                let keep: bool = if has_rhs {
                    maglev_KnaMap_PropertyKey_959f_DestructivelyMergeWith_Lambda_ref_NeverKeepLhsOnly_Lambda_551_9e007::maglev_call_PropertyKey_ref_KnaMap_ValueNode_ptr_ValueNode__0b34a((*this).eval_entry, *k, &raw mut temp_val, rhs_val_ptr)
                } else {
                    (*(*this).keep_lhs_only)
                        .call::<PropertyKey, maglev_KnaMap_0a1cf<*mut ValueNode, *mut ValueNode>>(k, &raw mut temp_val)
                };
                if !keep {
                    continue;
                }
                if write_idx == i
                    && KnaMap_PropertyKey_959f::ValueEquals_KnaMap_ValueNode_ptr_ValueNode_ptr_ref(
                        &raw const temp_val,
                        KnaMap_PropertyKey_959f_LeafNode::value(*leaf, i),
                    )
                {
                    write_idx = write_idx.wrapping_add(1);
                    continue;
                }
                maglev_KnaMap_PropertyKey_959f_DestructivelyMergeWith_Lambda_ref_NeverKeepLhsOnly_Lambda_638_ecaa4::maglev_call_LeafNode_ptr_ref_const_5abab(unshare_fn, leaf);
                unshared = true;
                if write_idx != i {
                    (*KnaMap_PropertyKey_959f_LeafNode::entries(*leaf).add(write_idx)).first =
                        *KnaMap_PropertyKey_959f_LeafNode::key(*leaf, i);
                }
                <maglev_KnaMap_0a1cf<*mut ValueNode, *mut ValueNode>>::op_assign(
                    KnaMap_PropertyKey_959f_LeafNode::value(*leaf, write_idx),
                    &raw mut temp_val,
                );
                write_idx = write_idx.wrapping_add(1);
                continue;
            }
            let keep: bool = if has_rhs {
                maglev_KnaMap_PropertyKey_959f_DestructivelyMergeWith_Lambda_ref_NeverKeepLhsOnly_Lambda_551_9e007::maglev_call_PropertyKey_ref_KnaMap_ValueNode_ptr_ValueNode__0b34a((*this).eval_entry, *k, KnaMap_PropertyKey_959f_LeafNode::value(*leaf, i), rhs_val_ptr)
            } else {
                (*(*this).keep_lhs_only).call::<PropertyKey, maglev_KnaMap_0a1cf<*mut ValueNode, *mut ValueNode>>(
                    k,
                    KnaMap_PropertyKey_959f_LeafNode::value(*leaf, i),
                )
            };
            if keep {
                if write_idx != i {
                    pair_PropertyKey_809d::op_assign_pair_PropertyKey_809d_ref(
                        KnaMap_PropertyKey_959f_LeafNode::entries(*leaf).add(write_idx),
                        KnaMap_PropertyKey_959f_LeafNode::entries(*leaf).add(i),
                    );
                }
                write_idx = write_idx.wrapping_add(1);
            }
        }
        if !unshared && write_idx > 0 && write_idx < old_count {
            maglev_KnaMap_PropertyKey_959f_DestructivelyMergeWith_Lambda_ref_NeverKeepLhsOnly_Lambda_638_ecaa4::maglev_call_LeafNode_ptr_ref_const_5abab(unshare_fn, leaf);
        }
        write_idx
    }

    #[inline]
    pub unsafe fn maglev_call_Lambda_LeafNode_ptr_ref_bool_Lambda_ref_const_567_8e5d3(
        this: *const Self,
        leaf: *mut *mut KnaMap_PropertyKey_959f_LeafNode,
        mut unshared: bool,
        unshare_fn: *mut maglev_KnaMap_PropertyKey_959f_DestructivelyMergeWith_Lambda_ref_NeverKeepLhsOnly_Lambda_694_0caf7,
    ) -> usize {
        let old_count = (**leaf).base.num_keys as usize;
        let mut write_idx: usize = 0;
        for i in 0..old_count {
            let k = KnaMap_PropertyKey_959f_LeafNode::key(*leaf, i);
            while KnaMap_PropertyKey_959f_const_iterator::op_ne((*this).rhs_it, (*this).rhs_end)
                && (*KnaMap_PropertyKey_959f_const_iterator::op_arrow((*this).rhs_it)).first.op_lt(*k)
            {
                KnaMap_PropertyKey_959f_const_iterator::maglev_op_inc_c8a69((*this).rhs_it);
            }
            let has_rhs = KnaMap_PropertyKey_959f_const_iterator::op_ne((*this).rhs_it, (*this).rhs_end)
                && (*KnaMap_PropertyKey_959f_const_iterator::op_arrow((*this).rhs_it)).first.op_eq(*k);
            let rhs_val_ptr: *const maglev_KnaMap_0a1cf<*mut ValueNode, *mut ValueNode> = if has_rhs {
                &raw const (*KnaMap_PropertyKey_959f_const_iterator::op_arrow((*this).rhs_it)).second
            } else {
                std::ptr::null::<maglev_KnaMap_0a1cf<*mut ValueNode, *mut ValueNode>>()
            };
            if has_rhs {
                KnaMap_PropertyKey_959f_const_iterator::maglev_op_inc_c8a69((*this).rhs_it);
            }
            if !has_rhs {
                continue;
            }
            if !unshared {
                // `ClearLoadedPropertiesForKey` clears an inner map in place
                // without erasing the outer entry, while `merge_loaded_properties`
                // returns `!lhs.empty()` to prune empty inner maps during merge.
                if has_rhs
                    && <maglev_KnaMap_0a1cf<*mut ValueNode, *mut ValueNode>>::IsSharedWith(
                        KnaMap_PropertyKey_959f_LeafNode::value(*leaf, i),
                        rhs_val_ptr,
                    )
                    && !<maglev_KnaMap_0a1cf<*mut ValueNode, *mut ValueNode>>::empty(
                        KnaMap_PropertyKey_959f_LeafNode::value(*leaf, i),
                    )
                {
                    if write_idx != i {
                        maglev_KnaMap_PropertyKey_959f_DestructivelyMergeWith_Lambda_ref_NeverKeepLhsOnly_Lambda_694_0caf7::maglev_call_LeafNode_ptr_ref_const_6ca07(unshare_fn, leaf);
                        unshared = true;
                        pair_PropertyKey_809d::op_assign_pair_PropertyKey_809d_ref(
                            KnaMap_PropertyKey_959f_LeafNode::entries(*leaf).add(write_idx),
                            KnaMap_PropertyKey_959f_LeafNode::entries(*leaf).add(i),
                        );
                    }
                    write_idx = write_idx.wrapping_add(1);
                    continue;
                }
                let mut temp_val = <maglev_KnaMap_0a1cf<*mut ValueNode, *mut ValueNode>>::new(
                    KnaMap_PropertyKey_959f_LeafNode::value(*leaf, i),
                );
                let _temp_val = rt::guard(&raw mut temp_val);
                let keep: bool = if has_rhs {
                    maglev_KnaMap_PropertyKey_959f_DestructivelyMergeWith_Lambda_ref_NeverKeepLhsOnly_Lambda_551_9e007::maglev_call_PropertyKey_ref_KnaMap_ValueNode_ptr_ValueNode__0b34a((*this).eval_entry, *k, &raw mut temp_val, rhs_val_ptr)
                } else {
                    (*(*this).keep_lhs_only)
                        .call::<PropertyKey, maglev_KnaMap_0a1cf<*mut ValueNode, *mut ValueNode>>(k, &raw mut temp_val)
                };
                if !keep {
                    continue;
                }
                if write_idx == i
                    && KnaMap_PropertyKey_959f::ValueEquals_KnaMap_ValueNode_ptr_ValueNode_ptr_ref(
                        &raw const temp_val,
                        KnaMap_PropertyKey_959f_LeafNode::value(*leaf, i),
                    )
                {
                    write_idx = write_idx.wrapping_add(1);
                    continue;
                }
                maglev_KnaMap_PropertyKey_959f_DestructivelyMergeWith_Lambda_ref_NeverKeepLhsOnly_Lambda_694_0caf7::maglev_call_LeafNode_ptr_ref_const_6ca07(unshare_fn, leaf);
                unshared = true;
                if write_idx != i {
                    (*KnaMap_PropertyKey_959f_LeafNode::entries(*leaf).add(write_idx)).first =
                        *KnaMap_PropertyKey_959f_LeafNode::key(*leaf, i);
                }
                <maglev_KnaMap_0a1cf<*mut ValueNode, *mut ValueNode>>::op_assign(
                    KnaMap_PropertyKey_959f_LeafNode::value(*leaf, write_idx),
                    &raw mut temp_val,
                );
                write_idx = write_idx.wrapping_add(1);
                continue;
            }
            let keep: bool = if has_rhs {
                maglev_KnaMap_PropertyKey_959f_DestructivelyMergeWith_Lambda_ref_NeverKeepLhsOnly_Lambda_551_9e007::maglev_call_PropertyKey_ref_KnaMap_ValueNode_ptr_ValueNode__0b34a((*this).eval_entry, *k, KnaMap_PropertyKey_959f_LeafNode::value(*leaf, i), rhs_val_ptr)
            } else {
                (*(*this).keep_lhs_only).call::<PropertyKey, maglev_KnaMap_0a1cf<*mut ValueNode, *mut ValueNode>>(
                    k,
                    KnaMap_PropertyKey_959f_LeafNode::value(*leaf, i),
                )
            };
            if keep {
                if write_idx != i {
                    pair_PropertyKey_809d::op_assign_pair_PropertyKey_809d_ref(
                        KnaMap_PropertyKey_959f_LeafNode::entries(*leaf).add(write_idx),
                        KnaMap_PropertyKey_959f_LeafNode::entries(*leaf).add(i),
                    );
                }
                write_idx = write_idx.wrapping_add(1);
            }
        }
        if !unshared && write_idx > 0 && write_idx < old_count {
            maglev_KnaMap_PropertyKey_959f_DestructivelyMergeWith_Lambda_ref_NeverKeepLhsOnly_Lambda_694_0caf7::maglev_call_LeafNode_ptr_ref_const_6ca07(unshare_fn, leaf);
        }
        write_idx
    }
}

impl maglev_KnaMap_PropertyKey_959f_DestructivelyMergeWith_Lambda_ref_NeverKeepLhsOnly_Lambda_567_01b22 {
    #[inline]
    pub unsafe fn maglev_call_Lambda_LeafNode_ptr_ref_bool_Lambda_ref_const_567_d1179(
        this: *const Self,
        leaf: *mut *mut KnaMap_PropertyKey_959f_LeafNode,
        mut unshared: bool,
        unshare_fn: *mut maglev_KnaMap_PropertyKey_959f_DestructivelyMergeWith_Lambda_ref_NeverKeepLhsOnly_Lambda_638_85217,
    ) -> usize {
        let old_count = (**leaf).base.num_keys as usize;
        let mut write_idx: usize = 0;
        for i in 0..old_count {
            let k = KnaMap_PropertyKey_959f_LeafNode::key(*leaf, i);
            while KnaMap_PropertyKey_959f_const_iterator::op_ne((*this).rhs_it, (*this).rhs_end)
                && (*KnaMap_PropertyKey_959f_const_iterator::op_arrow((*this).rhs_it)).first.op_lt(*k)
            {
                KnaMap_PropertyKey_959f_const_iterator::maglev_op_inc_c8a69((*this).rhs_it);
            }
            let has_rhs = KnaMap_PropertyKey_959f_const_iterator::op_ne((*this).rhs_it, (*this).rhs_end)
                && (*KnaMap_PropertyKey_959f_const_iterator::op_arrow((*this).rhs_it)).first.op_eq(*k);
            let rhs_val_ptr: *const maglev_KnaMap_0a1cf<*mut ValueNode, *mut ValueNode> = if has_rhs {
                &raw const (*KnaMap_PropertyKey_959f_const_iterator::op_arrow((*this).rhs_it)).second
            } else {
                std::ptr::null::<maglev_KnaMap_0a1cf<*mut ValueNode, *mut ValueNode>>()
            };
            if has_rhs {
                KnaMap_PropertyKey_959f_const_iterator::maglev_op_inc_c8a69((*this).rhs_it);
            }
            if !has_rhs {
                continue;
            }
            if !unshared {
                // `ClearLoadedPropertiesForKey` clears an inner map in place
                // without erasing the outer entry, while `merge_loaded_properties`
                // returns `!lhs.empty()` to prune empty inner maps during merge.
                if has_rhs
                    && <maglev_KnaMap_0a1cf<*mut ValueNode, *mut ValueNode>>::IsSharedWith(
                        KnaMap_PropertyKey_959f_LeafNode::value(*leaf, i),
                        rhs_val_ptr,
                    )
                    && !<maglev_KnaMap_0a1cf<*mut ValueNode, *mut ValueNode>>::empty(
                        KnaMap_PropertyKey_959f_LeafNode::value(*leaf, i),
                    )
                {
                    if write_idx != i {
                        maglev_KnaMap_PropertyKey_959f_DestructivelyMergeWith_Lambda_ref_NeverKeepLhsOnly_Lambda_638_85217::maglev_call_LeafNode_ptr_ref_const_5abab(unshare_fn, leaf);
                        unshared = true;
                        pair_PropertyKey_809d::op_assign_pair_PropertyKey_809d_ref(
                            KnaMap_PropertyKey_959f_LeafNode::entries(*leaf).add(write_idx),
                            KnaMap_PropertyKey_959f_LeafNode::entries(*leaf).add(i),
                        );
                    }
                    write_idx = write_idx.wrapping_add(1);
                    continue;
                }
                let mut temp_val = <maglev_KnaMap_0a1cf<*mut ValueNode, *mut ValueNode>>::new(
                    KnaMap_PropertyKey_959f_LeafNode::value(*leaf, i),
                );
                let _temp_val = rt::guard(&raw mut temp_val);
                let keep: bool = if has_rhs {
                    maglev_KnaMap_PropertyKey_959f_DestructivelyMergeWith_Lambda_ref_NeverKeepLhsOnly_Lambda_551_2f6ed::maglev_call_PropertyKey_ref_KnaMap_ValueNode_ptr_ValueNode__a7611((*this).eval_entry, *k, &raw mut temp_val, rhs_val_ptr)
                } else {
                    (*(*this).keep_lhs_only)
                        .call::<PropertyKey, maglev_KnaMap_0a1cf<*mut ValueNode, *mut ValueNode>>(k, &raw mut temp_val)
                };
                if !keep {
                    continue;
                }
                if write_idx == i
                    && KnaMap_PropertyKey_959f::ValueEquals_KnaMap_ValueNode_ptr_ValueNode_ptr_ref(
                        &raw const temp_val,
                        KnaMap_PropertyKey_959f_LeafNode::value(*leaf, i),
                    )
                {
                    write_idx = write_idx.wrapping_add(1);
                    continue;
                }
                maglev_KnaMap_PropertyKey_959f_DestructivelyMergeWith_Lambda_ref_NeverKeepLhsOnly_Lambda_638_85217::maglev_call_LeafNode_ptr_ref_const_5abab(unshare_fn, leaf);
                unshared = true;
                if write_idx != i {
                    (*KnaMap_PropertyKey_959f_LeafNode::entries(*leaf).add(write_idx)).first =
                        *KnaMap_PropertyKey_959f_LeafNode::key(*leaf, i);
                }
                <maglev_KnaMap_0a1cf<*mut ValueNode, *mut ValueNode>>::op_assign(
                    KnaMap_PropertyKey_959f_LeafNode::value(*leaf, write_idx),
                    &raw mut temp_val,
                );
                write_idx = write_idx.wrapping_add(1);
                continue;
            }
            let keep: bool = if has_rhs {
                maglev_KnaMap_PropertyKey_959f_DestructivelyMergeWith_Lambda_ref_NeverKeepLhsOnly_Lambda_551_2f6ed::maglev_call_PropertyKey_ref_KnaMap_ValueNode_ptr_ValueNode__a7611((*this).eval_entry, *k, KnaMap_PropertyKey_959f_LeafNode::value(*leaf, i), rhs_val_ptr)
            } else {
                (*(*this).keep_lhs_only).call::<PropertyKey, maglev_KnaMap_0a1cf<*mut ValueNode, *mut ValueNode>>(
                    k,
                    KnaMap_PropertyKey_959f_LeafNode::value(*leaf, i),
                )
            };
            if keep {
                if write_idx != i {
                    pair_PropertyKey_809d::op_assign_pair_PropertyKey_809d_ref(
                        KnaMap_PropertyKey_959f_LeafNode::entries(*leaf).add(write_idx),
                        KnaMap_PropertyKey_959f_LeafNode::entries(*leaf).add(i),
                    );
                }
                write_idx = write_idx.wrapping_add(1);
            }
        }
        if !unshared && write_idx > 0 && write_idx < old_count {
            maglev_KnaMap_PropertyKey_959f_DestructivelyMergeWith_Lambda_ref_NeverKeepLhsOnly_Lambda_638_85217::maglev_call_LeafNode_ptr_ref_const_5abab(unshare_fn, leaf);
        }
        write_idx
    }

    #[inline]
    pub unsafe fn maglev_call_Lambda_LeafNode_ptr_ref_bool_Lambda_ref_const_567_16a73(
        this: *const Self,
        leaf: *mut *mut KnaMap_PropertyKey_959f_LeafNode,
        mut unshared: bool,
        unshare_fn: *mut maglev_KnaMap_PropertyKey_959f_DestructivelyMergeWith_Lambda_ref_NeverKeepLhsOnly_Lambda_694_11bf5,
    ) -> usize {
        let old_count = (**leaf).base.num_keys as usize;
        let mut write_idx: usize = 0;
        for i in 0..old_count {
            let k = KnaMap_PropertyKey_959f_LeafNode::key(*leaf, i);
            while KnaMap_PropertyKey_959f_const_iterator::op_ne((*this).rhs_it, (*this).rhs_end)
                && (*KnaMap_PropertyKey_959f_const_iterator::op_arrow((*this).rhs_it)).first.op_lt(*k)
            {
                KnaMap_PropertyKey_959f_const_iterator::maglev_op_inc_c8a69((*this).rhs_it);
            }
            let has_rhs = KnaMap_PropertyKey_959f_const_iterator::op_ne((*this).rhs_it, (*this).rhs_end)
                && (*KnaMap_PropertyKey_959f_const_iterator::op_arrow((*this).rhs_it)).first.op_eq(*k);
            let rhs_val_ptr: *const maglev_KnaMap_0a1cf<*mut ValueNode, *mut ValueNode> = if has_rhs {
                &raw const (*KnaMap_PropertyKey_959f_const_iterator::op_arrow((*this).rhs_it)).second
            } else {
                std::ptr::null::<maglev_KnaMap_0a1cf<*mut ValueNode, *mut ValueNode>>()
            };
            if has_rhs {
                KnaMap_PropertyKey_959f_const_iterator::maglev_op_inc_c8a69((*this).rhs_it);
            }
            if !has_rhs {
                continue;
            }
            if !unshared {
                // `ClearLoadedPropertiesForKey` clears an inner map in place
                // without erasing the outer entry, while `merge_loaded_properties`
                // returns `!lhs.empty()` to prune empty inner maps during merge.
                if has_rhs
                    && <maglev_KnaMap_0a1cf<*mut ValueNode, *mut ValueNode>>::IsSharedWith(
                        KnaMap_PropertyKey_959f_LeafNode::value(*leaf, i),
                        rhs_val_ptr,
                    )
                    && !<maglev_KnaMap_0a1cf<*mut ValueNode, *mut ValueNode>>::empty(
                        KnaMap_PropertyKey_959f_LeafNode::value(*leaf, i),
                    )
                {
                    if write_idx != i {
                        maglev_KnaMap_PropertyKey_959f_DestructivelyMergeWith_Lambda_ref_NeverKeepLhsOnly_Lambda_694_11bf5::maglev_call_LeafNode_ptr_ref_const_6ca07(unshare_fn, leaf);
                        unshared = true;
                        pair_PropertyKey_809d::op_assign_pair_PropertyKey_809d_ref(
                            KnaMap_PropertyKey_959f_LeafNode::entries(*leaf).add(write_idx),
                            KnaMap_PropertyKey_959f_LeafNode::entries(*leaf).add(i),
                        );
                    }
                    write_idx = write_idx.wrapping_add(1);
                    continue;
                }
                let mut temp_val = <maglev_KnaMap_0a1cf<*mut ValueNode, *mut ValueNode>>::new(
                    KnaMap_PropertyKey_959f_LeafNode::value(*leaf, i),
                );
                let _temp_val = rt::guard(&raw mut temp_val);
                let keep: bool = if has_rhs {
                    maglev_KnaMap_PropertyKey_959f_DestructivelyMergeWith_Lambda_ref_NeverKeepLhsOnly_Lambda_551_2f6ed::maglev_call_PropertyKey_ref_KnaMap_ValueNode_ptr_ValueNode__a7611((*this).eval_entry, *k, &raw mut temp_val, rhs_val_ptr)
                } else {
                    (*(*this).keep_lhs_only)
                        .call::<PropertyKey, maglev_KnaMap_0a1cf<*mut ValueNode, *mut ValueNode>>(k, &raw mut temp_val)
                };
                if !keep {
                    continue;
                }
                if write_idx == i
                    && KnaMap_PropertyKey_959f::ValueEquals_KnaMap_ValueNode_ptr_ValueNode_ptr_ref(
                        &raw const temp_val,
                        KnaMap_PropertyKey_959f_LeafNode::value(*leaf, i),
                    )
                {
                    write_idx = write_idx.wrapping_add(1);
                    continue;
                }
                maglev_KnaMap_PropertyKey_959f_DestructivelyMergeWith_Lambda_ref_NeverKeepLhsOnly_Lambda_694_11bf5::maglev_call_LeafNode_ptr_ref_const_6ca07(unshare_fn, leaf);
                unshared = true;
                if write_idx != i {
                    (*KnaMap_PropertyKey_959f_LeafNode::entries(*leaf).add(write_idx)).first =
                        *KnaMap_PropertyKey_959f_LeafNode::key(*leaf, i);
                }
                <maglev_KnaMap_0a1cf<*mut ValueNode, *mut ValueNode>>::op_assign(
                    KnaMap_PropertyKey_959f_LeafNode::value(*leaf, write_idx),
                    &raw mut temp_val,
                );
                write_idx = write_idx.wrapping_add(1);
                continue;
            }
            let keep: bool = if has_rhs {
                maglev_KnaMap_PropertyKey_959f_DestructivelyMergeWith_Lambda_ref_NeverKeepLhsOnly_Lambda_551_2f6ed::maglev_call_PropertyKey_ref_KnaMap_ValueNode_ptr_ValueNode__a7611((*this).eval_entry, *k, KnaMap_PropertyKey_959f_LeafNode::value(*leaf, i), rhs_val_ptr)
            } else {
                (*(*this).keep_lhs_only).call::<PropertyKey, maglev_KnaMap_0a1cf<*mut ValueNode, *mut ValueNode>>(
                    k,
                    KnaMap_PropertyKey_959f_LeafNode::value(*leaf, i),
                )
            };
            if keep {
                if write_idx != i {
                    pair_PropertyKey_809d::op_assign_pair_PropertyKey_809d_ref(
                        KnaMap_PropertyKey_959f_LeafNode::entries(*leaf).add(write_idx),
                        KnaMap_PropertyKey_959f_LeafNode::entries(*leaf).add(i),
                    );
                }
                write_idx = write_idx.wrapping_add(1);
            }
        }
        if !unshared && write_idx > 0 && write_idx < old_count {
            maglev_KnaMap_PropertyKey_959f_DestructivelyMergeWith_Lambda_ref_NeverKeepLhsOnly_Lambda_694_11bf5::maglev_call_LeafNode_ptr_ref_const_6ca07(unshare_fn, leaf);
        }
        write_idx
    }
}

impl KnaMap_PropertyKey_959f_DestructivelyMergeWith_Lambda_ref_Lambda_ref_Lambda_567 {
    #[inline]
    pub unsafe fn maglev_call_Lambda_LeafNode_ptr_ref_bool_Lambda_ref_const_567_04295(
        this: *const Self,
        leaf: *mut *mut KnaMap_PropertyKey_959f_LeafNode,
        mut unshared: bool,
        unshare_fn: *mut KnaMap_PropertyKey_959f_DestructivelyMergeWith_Lambda_ref_Lambda_ref_Lambda_638,
    ) -> usize {
        let old_count = (**leaf).base.num_keys as usize;
        let mut write_idx: usize = 0;
        for i in 0..old_count {
            let k = KnaMap_PropertyKey_959f_LeafNode::key(*leaf, i);
            while KnaMap_PropertyKey_959f_const_iterator::op_ne((*this).rhs_it, (*this).rhs_end)
                && (*KnaMap_PropertyKey_959f_const_iterator::op_arrow((*this).rhs_it)).first.op_lt(*k)
            {
                KnaMap_PropertyKey_959f_const_iterator::maglev_op_inc_c8a69((*this).rhs_it);
            }
            let has_rhs = KnaMap_PropertyKey_959f_const_iterator::op_ne((*this).rhs_it, (*this).rhs_end)
                && (*KnaMap_PropertyKey_959f_const_iterator::op_arrow((*this).rhs_it)).first.op_eq(*k);
            let rhs_val_ptr: *const maglev_KnaMap_0a1cf<*mut ValueNode, *mut ValueNode> = if has_rhs {
                &raw const (*KnaMap_PropertyKey_959f_const_iterator::op_arrow((*this).rhs_it)).second
            } else {
                std::ptr::null::<maglev_KnaMap_0a1cf<*mut ValueNode, *mut ValueNode>>()
            };
            if has_rhs {
                KnaMap_PropertyKey_959f_const_iterator::maglev_op_inc_c8a69((*this).rhs_it);
            }
            if !unshared {
                let mut temp_val = <maglev_KnaMap_0a1cf<*mut ValueNode, *mut ValueNode>>::new(
                    KnaMap_PropertyKey_959f_LeafNode::value(*leaf, i),
                );
                let _temp_val = rt::guard(&raw mut temp_val);
                let keep: bool = if has_rhs {
                    KnaMap_PropertyKey_959f_DestructivelyMergeWith_Lambda_ref_Lambda_ref_Lambda_551::maglev_call_PropertyKey_ref_KnaMap_ValueNode_ptr_ValueNode__bfc35((*this).eval_entry, *k, &raw mut temp_val, rhs_val_ptr)
                } else {
                    KnownNodeAspects_MergeForLoop_Lambda_387::call((*this).keep_lhs_only, *k, &raw mut temp_val)
                };
                if !keep {
                    continue;
                }
                if write_idx == i
                    && KnaMap_PropertyKey_959f::ValueEquals_KnaMap_ValueNode_ptr_ValueNode_ptr_ref(
                        &raw const temp_val,
                        KnaMap_PropertyKey_959f_LeafNode::value(*leaf, i),
                    )
                {
                    write_idx = write_idx.wrapping_add(1);
                    continue;
                }
                KnaMap_PropertyKey_959f_DestructivelyMergeWith_Lambda_ref_Lambda_ref_Lambda_638::maglev_call_LeafNode_ptr_ref_const_5abab(unshare_fn, leaf);
                unshared = true;
                if write_idx != i {
                    (*KnaMap_PropertyKey_959f_LeafNode::entries(*leaf).add(write_idx)).first =
                        *KnaMap_PropertyKey_959f_LeafNode::key(*leaf, i);
                }
                <maglev_KnaMap_0a1cf<*mut ValueNode, *mut ValueNode>>::op_assign(
                    KnaMap_PropertyKey_959f_LeafNode::value(*leaf, write_idx),
                    &raw mut temp_val,
                );
                write_idx = write_idx.wrapping_add(1);
                continue;
            }
            let keep: bool = if has_rhs {
                KnaMap_PropertyKey_959f_DestructivelyMergeWith_Lambda_ref_Lambda_ref_Lambda_551::maglev_call_PropertyKey_ref_KnaMap_ValueNode_ptr_ValueNode__bfc35((*this).eval_entry, *k, KnaMap_PropertyKey_959f_LeafNode::value(*leaf, i), rhs_val_ptr)
            } else {
                KnownNodeAspects_MergeForLoop_Lambda_387::call(
                    (*this).keep_lhs_only,
                    *k,
                    KnaMap_PropertyKey_959f_LeafNode::value(*leaf, i),
                )
            };
            if keep {
                if write_idx != i {
                    pair_PropertyKey_809d::op_assign_pair_PropertyKey_809d_ref(
                        KnaMap_PropertyKey_959f_LeafNode::entries(*leaf).add(write_idx),
                        KnaMap_PropertyKey_959f_LeafNode::entries(*leaf).add(i),
                    );
                }
                write_idx = write_idx.wrapping_add(1);
            }
        }
        if !unshared && write_idx > 0 && write_idx < old_count {
            KnaMap_PropertyKey_959f_DestructivelyMergeWith_Lambda_ref_Lambda_ref_Lambda_638::maglev_call_LeafNode_ptr_ref_const_5abab(unshare_fn, leaf);
        }
        write_idx
    }

    #[inline]
    pub unsafe fn maglev_call_Lambda_LeafNode_ptr_ref_bool_Lambda_ref_const_567_42f54(
        this: *const Self,
        leaf: *mut *mut KnaMap_PropertyKey_959f_LeafNode,
        mut unshared: bool,
        unshare_fn: *mut KnaMap_PropertyKey_959f_DestructivelyMergeWith_Lambda_ref_Lambda_ref_Lambda_694,
    ) -> usize {
        let old_count = (**leaf).base.num_keys as usize;
        let mut write_idx: usize = 0;
        for i in 0..old_count {
            let k = KnaMap_PropertyKey_959f_LeafNode::key(*leaf, i);
            while KnaMap_PropertyKey_959f_const_iterator::op_ne((*this).rhs_it, (*this).rhs_end)
                && (*KnaMap_PropertyKey_959f_const_iterator::op_arrow((*this).rhs_it)).first.op_lt(*k)
            {
                KnaMap_PropertyKey_959f_const_iterator::maglev_op_inc_c8a69((*this).rhs_it);
            }
            let has_rhs = KnaMap_PropertyKey_959f_const_iterator::op_ne((*this).rhs_it, (*this).rhs_end)
                && (*KnaMap_PropertyKey_959f_const_iterator::op_arrow((*this).rhs_it)).first.op_eq(*k);
            let rhs_val_ptr: *const maglev_KnaMap_0a1cf<*mut ValueNode, *mut ValueNode> = if has_rhs {
                &raw const (*KnaMap_PropertyKey_959f_const_iterator::op_arrow((*this).rhs_it)).second
            } else {
                std::ptr::null::<maglev_KnaMap_0a1cf<*mut ValueNode, *mut ValueNode>>()
            };
            if has_rhs {
                KnaMap_PropertyKey_959f_const_iterator::maglev_op_inc_c8a69((*this).rhs_it);
            }
            if !unshared {
                let mut temp_val = <maglev_KnaMap_0a1cf<*mut ValueNode, *mut ValueNode>>::new(
                    KnaMap_PropertyKey_959f_LeafNode::value(*leaf, i),
                );
                let _temp_val = rt::guard(&raw mut temp_val);
                let keep: bool = if has_rhs {
                    KnaMap_PropertyKey_959f_DestructivelyMergeWith_Lambda_ref_Lambda_ref_Lambda_551::maglev_call_PropertyKey_ref_KnaMap_ValueNode_ptr_ValueNode__bfc35((*this).eval_entry, *k, &raw mut temp_val, rhs_val_ptr)
                } else {
                    KnownNodeAspects_MergeForLoop_Lambda_387::call((*this).keep_lhs_only, *k, &raw mut temp_val)
                };
                if !keep {
                    continue;
                }
                if write_idx == i
                    && KnaMap_PropertyKey_959f::ValueEquals_KnaMap_ValueNode_ptr_ValueNode_ptr_ref(
                        &raw const temp_val,
                        KnaMap_PropertyKey_959f_LeafNode::value(*leaf, i),
                    )
                {
                    write_idx = write_idx.wrapping_add(1);
                    continue;
                }
                KnaMap_PropertyKey_959f_DestructivelyMergeWith_Lambda_ref_Lambda_ref_Lambda_694::maglev_call_LeafNode_ptr_ref_const_6ca07(unshare_fn, leaf);
                unshared = true;
                if write_idx != i {
                    (*KnaMap_PropertyKey_959f_LeafNode::entries(*leaf).add(write_idx)).first =
                        *KnaMap_PropertyKey_959f_LeafNode::key(*leaf, i);
                }
                <maglev_KnaMap_0a1cf<*mut ValueNode, *mut ValueNode>>::op_assign(
                    KnaMap_PropertyKey_959f_LeafNode::value(*leaf, write_idx),
                    &raw mut temp_val,
                );
                write_idx = write_idx.wrapping_add(1);
                continue;
            }
            let keep: bool = if has_rhs {
                KnaMap_PropertyKey_959f_DestructivelyMergeWith_Lambda_ref_Lambda_ref_Lambda_551::maglev_call_PropertyKey_ref_KnaMap_ValueNode_ptr_ValueNode__bfc35((*this).eval_entry, *k, KnaMap_PropertyKey_959f_LeafNode::value(*leaf, i), rhs_val_ptr)
            } else {
                KnownNodeAspects_MergeForLoop_Lambda_387::call(
                    (*this).keep_lhs_only,
                    *k,
                    KnaMap_PropertyKey_959f_LeafNode::value(*leaf, i),
                )
            };
            if keep {
                if write_idx != i {
                    pair_PropertyKey_809d::op_assign_pair_PropertyKey_809d_ref(
                        KnaMap_PropertyKey_959f_LeafNode::entries(*leaf).add(write_idx),
                        KnaMap_PropertyKey_959f_LeafNode::entries(*leaf).add(i),
                    );
                }
                write_idx = write_idx.wrapping_add(1);
            }
        }
        if !unshared && write_idx > 0 && write_idx < old_count {
            KnaMap_PropertyKey_959f_DestructivelyMergeWith_Lambda_ref_Lambda_ref_Lambda_694::maglev_call_LeafNode_ptr_ref_const_6ca07(unshare_fn, leaf);
        }
        write_idx
    }
}

impl KnaMap_ValueNode_ptr_NodeInfo_DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_Lambda_567 {
    #[inline]
    pub unsafe fn maglev_call_Lambda_LeafNode_ptr_ref_bool_Lambda_ref_const_567_c0d20(
        this: *const Self,
        leaf: *mut *mut KnaMap_ValueNode_ptr_NodeInfo_LeafNode,
        mut unshared: bool,
        unshare_fn: *mut KnaMap_ValueNode_ptr_NodeInfo_DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_Lambda_638,
    ) -> usize {
        let old_count = (**leaf).base.num_keys as usize;
        let mut write_idx: usize = 0;
        for i in 0..old_count {
            let k = KnaMap_ValueNode_ptr_NodeInfo_LeafNode::key(*leaf, i);
            while KnaMap_ValueNode_ptr_NodeInfo_const_iterator::op_ne((*this).rhs_it, (*this).rhs_end)
                && (*KnaMap_ValueNode_ptr_NodeInfo_const_iterator::op_arrow((*this).rhs_it)).first < *k
            {
                KnaMap_ValueNode_ptr_NodeInfo_const_iterator::maglev_op_inc_c8a69((*this).rhs_it);
            }
            let has_rhs = KnaMap_ValueNode_ptr_NodeInfo_const_iterator::op_ne((*this).rhs_it, (*this).rhs_end)
                && (*KnaMap_ValueNode_ptr_NodeInfo_const_iterator::op_arrow((*this).rhs_it)).first == *k;
            let rhs_val_ptr: *const NodeInfo = if has_rhs {
                &raw const (*KnaMap_ValueNode_ptr_NodeInfo_const_iterator::op_arrow((*this).rhs_it)).second
            } else {
                std::ptr::null::<NodeInfo>()
            };
            if has_rhs {
                KnaMap_ValueNode_ptr_NodeInfo_const_iterator::maglev_op_inc_c8a69((*this).rhs_it);
            }
            if !has_rhs {
                continue;
            }
            if !unshared {
                let mut temp_val = *KnaMap_ValueNode_ptr_NodeInfo_LeafNode::value(*leaf, i);
                let keep: bool = if has_rhs {
                    KnaMap_ValueNode_ptr_NodeInfo_DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_Lambda_551::call_ValueNode_ptr_ref_NodeInfo_ref_NodeInfo_ref_con((*this).eval_entry, *k, &raw mut temp_val, rhs_val_ptr)
                } else {
                    (*(*this).keep_lhs_only).call::<*mut ValueNode, NodeInfo>(k, &raw mut temp_val)
                };
                if !keep {
                    continue;
                }
                if write_idx == i
                    && KnaMap_ValueNode_ptr_NodeInfo::ValueEquals(
                        &raw const temp_val,
                        KnaMap_ValueNode_ptr_NodeInfo_LeafNode::value(*leaf, i),
                    )
                {
                    write_idx = write_idx.wrapping_add(1);
                    continue;
                }
                KnaMap_ValueNode_ptr_NodeInfo_DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_Lambda_638::maglev_call_LeafNode_ptr_ref_const_78df9(unshare_fn, leaf);
                unshared = true;
                if write_idx != i {
                    (*KnaMap_ValueNode_ptr_NodeInfo_LeafNode::entries(*leaf).add(write_idx)).first =
                        *KnaMap_ValueNode_ptr_NodeInfo_LeafNode::key(*leaf, i);
                }
                *KnaMap_ValueNode_ptr_NodeInfo_LeafNode::value(*leaf, write_idx) = temp_val;
                write_idx = write_idx.wrapping_add(1);
                continue;
            }
            let keep: bool = if has_rhs {
                KnaMap_ValueNode_ptr_NodeInfo_DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_Lambda_551::call_ValueNode_ptr_ref_NodeInfo_ref_NodeInfo_ref_con((*this).eval_entry, *k, KnaMap_ValueNode_ptr_NodeInfo_LeafNode::value(*leaf, i), rhs_val_ptr)
            } else {
                (*(*this).keep_lhs_only)
                    .call::<*mut ValueNode, NodeInfo>(k, KnaMap_ValueNode_ptr_NodeInfo_LeafNode::value(*leaf, i))
            };
            if keep {
                if write_idx != i {
                    pair::<*mut ValueNode, NodeInfo>::__Cr_op_assign_T_a1b69(
                        KnaMap_ValueNode_ptr_NodeInfo_LeafNode::entries(*leaf).add(write_idx),
                        KnaMap_ValueNode_ptr_NodeInfo_LeafNode::entries(*leaf).add(i),
                    );
                }
                write_idx = write_idx.wrapping_add(1);
            }
        }
        if !unshared && write_idx > 0 && write_idx < old_count {
            KnaMap_ValueNode_ptr_NodeInfo_DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_Lambda_638::maglev_call_LeafNode_ptr_ref_const_78df9(unshare_fn, leaf);
        }
        write_idx
    }

    #[inline]
    pub unsafe fn maglev_call_Lambda_LeafNode_ptr_ref_bool_Lambda_ref_const_567_55db6(
        this: *const Self,
        leaf: *mut *mut KnaMap_ValueNode_ptr_NodeInfo_LeafNode,
        mut unshared: bool,
        unshare_fn: *mut KnaMap_ValueNode_ptr_NodeInfo_DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_Lambda_694,
    ) -> usize {
        let old_count = (**leaf).base.num_keys as usize;
        let mut write_idx: usize = 0;
        for i in 0..old_count {
            let k = KnaMap_ValueNode_ptr_NodeInfo_LeafNode::key(*leaf, i);
            while KnaMap_ValueNode_ptr_NodeInfo_const_iterator::op_ne((*this).rhs_it, (*this).rhs_end)
                && (*KnaMap_ValueNode_ptr_NodeInfo_const_iterator::op_arrow((*this).rhs_it)).first < *k
            {
                KnaMap_ValueNode_ptr_NodeInfo_const_iterator::maglev_op_inc_c8a69((*this).rhs_it);
            }
            let has_rhs = KnaMap_ValueNode_ptr_NodeInfo_const_iterator::op_ne((*this).rhs_it, (*this).rhs_end)
                && (*KnaMap_ValueNode_ptr_NodeInfo_const_iterator::op_arrow((*this).rhs_it)).first == *k;
            let rhs_val_ptr: *const NodeInfo = if has_rhs {
                &raw const (*KnaMap_ValueNode_ptr_NodeInfo_const_iterator::op_arrow((*this).rhs_it)).second
            } else {
                std::ptr::null::<NodeInfo>()
            };
            if has_rhs {
                KnaMap_ValueNode_ptr_NodeInfo_const_iterator::maglev_op_inc_c8a69((*this).rhs_it);
            }
            if !has_rhs {
                continue;
            }
            if !unshared {
                let mut temp_val = *KnaMap_ValueNode_ptr_NodeInfo_LeafNode::value(*leaf, i);
                let keep: bool = if has_rhs {
                    KnaMap_ValueNode_ptr_NodeInfo_DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_Lambda_551::call_ValueNode_ptr_ref_NodeInfo_ref_NodeInfo_ref_con((*this).eval_entry, *k, &raw mut temp_val, rhs_val_ptr)
                } else {
                    (*(*this).keep_lhs_only).call::<*mut ValueNode, NodeInfo>(k, &raw mut temp_val)
                };
                if !keep {
                    continue;
                }
                if write_idx == i
                    && KnaMap_ValueNode_ptr_NodeInfo::ValueEquals(
                        &raw const temp_val,
                        KnaMap_ValueNode_ptr_NodeInfo_LeafNode::value(*leaf, i),
                    )
                {
                    write_idx = write_idx.wrapping_add(1);
                    continue;
                }
                KnaMap_ValueNode_ptr_NodeInfo_DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_Lambda_694::maglev_call_LeafNode_ptr_ref_const_8bcef(unshare_fn, leaf);
                unshared = true;
                if write_idx != i {
                    (*KnaMap_ValueNode_ptr_NodeInfo_LeafNode::entries(*leaf).add(write_idx)).first =
                        *KnaMap_ValueNode_ptr_NodeInfo_LeafNode::key(*leaf, i);
                }
                *KnaMap_ValueNode_ptr_NodeInfo_LeafNode::value(*leaf, write_idx) = temp_val;
                write_idx = write_idx.wrapping_add(1);
                continue;
            }
            let keep: bool = if has_rhs {
                KnaMap_ValueNode_ptr_NodeInfo_DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_Lambda_551::call_ValueNode_ptr_ref_NodeInfo_ref_NodeInfo_ref_con((*this).eval_entry, *k, KnaMap_ValueNode_ptr_NodeInfo_LeafNode::value(*leaf, i), rhs_val_ptr)
            } else {
                (*(*this).keep_lhs_only)
                    .call::<*mut ValueNode, NodeInfo>(k, KnaMap_ValueNode_ptr_NodeInfo_LeafNode::value(*leaf, i))
            };
            if keep {
                if write_idx != i {
                    pair::<*mut ValueNode, NodeInfo>::__Cr_op_assign_T_a1b69(
                        KnaMap_ValueNode_ptr_NodeInfo_LeafNode::entries(*leaf).add(write_idx),
                        KnaMap_ValueNode_ptr_NodeInfo_LeafNode::entries(*leaf).add(i),
                    );
                }
                write_idx = write_idx.wrapping_add(1);
            }
        }
        if !unshared && write_idx > 0 && write_idx < old_count {
            KnaMap_ValueNode_ptr_NodeInfo_DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_Lambda_694::maglev_call_LeafNode_ptr_ref_const_8bcef(unshare_fn, leaf);
        }
        write_idx
    }
}

impl KnaMap_ValueNode_ptr_ValueNode_ptr_DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_Lambda_567 {
    #[inline]
    pub unsafe fn maglev_call_Lambda_LeafNode_ptr_ref_bool_Lambda_ref_const_567_dfe7f(
        this: *const Self,
        leaf: *mut *mut KnaMap_ValueNode_ptr_ValueNode_ptr_LeafNode,
        mut unshared: bool,
        unshare_fn: *mut KnaMap_ValueNode_ptr_ValueNode_ptr_DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_Lambda_638,
    ) -> usize {
        let old_count = (**leaf).base.num_keys as usize;
        let mut write_idx: usize = 0;
        for i in 0..old_count {
            let k = KnaMap_ValueNode_ptr_ValueNode_ptr_LeafNode::key(*leaf, i);
            while KnaMap_ValueNode_ptr_ValueNode_ptr_const_iterator::op_ne((*this).rhs_it, (*this).rhs_end)
                && (*KnaMap_ValueNode_ptr_ValueNode_ptr_const_iterator::op_arrow((*this).rhs_it)).first < *k
            {
                KnaMap_ValueNode_ptr_ValueNode_ptr_const_iterator::maglev_op_inc_c8a69((*this).rhs_it);
            }
            let has_rhs = KnaMap_ValueNode_ptr_ValueNode_ptr_const_iterator::op_ne((*this).rhs_it, (*this).rhs_end)
                && (*KnaMap_ValueNode_ptr_ValueNode_ptr_const_iterator::op_arrow((*this).rhs_it)).first == *k;
            let rhs_val_ptr: *const *mut ValueNode = if has_rhs {
                &raw const (*KnaMap_ValueNode_ptr_ValueNode_ptr_const_iterator::op_arrow((*this).rhs_it)).second
            } else {
                std::ptr::null::<*mut ValueNode>()
            };
            if has_rhs {
                KnaMap_ValueNode_ptr_ValueNode_ptr_const_iterator::maglev_op_inc_c8a69((*this).rhs_it);
            }
            if !has_rhs {
                continue;
            }
            if !unshared {
                let mut temp_val = *KnaMap_ValueNode_ptr_ValueNode_ptr_LeafNode::value(*leaf, i);
                let keep: bool = if has_rhs {
                    KnaMap_ValueNode_ptr_ValueNode_ptr_DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_Lambda_551::maglev_call_ValueNode_ptr_ref_ValueNode_ptr_ref_ValueNode_p_12b85((*this).eval_entry, k, &raw mut temp_val, rhs_val_ptr)
                } else {
                    (*(*this).keep_lhs_only).call::<*mut ValueNode, *mut ValueNode>(k, &raw mut temp_val)
                };
                if !keep {
                    continue;
                }
                if write_idx == i
                    && <maglev_KnaMap_0a1cf<*mut ValueNode, *mut ValueNode>>::ValueEquals_ValueNode_ptr_ref(
                        temp_val,
                        *KnaMap_ValueNode_ptr_ValueNode_ptr_LeafNode::value(*leaf, i),
                    )
                {
                    write_idx = write_idx.wrapping_add(1);
                    continue;
                }
                KnaMap_ValueNode_ptr_ValueNode_ptr_DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_Lambda_638::maglev_call_LeafNode_ptr_ref_const_78df9(unshare_fn, leaf);
                unshared = true;
                if write_idx != i {
                    (*KnaMap_ValueNode_ptr_ValueNode_ptr_LeafNode::entries(*leaf).add(write_idx)).first =
                        *KnaMap_ValueNode_ptr_ValueNode_ptr_LeafNode::key(*leaf, i);
                }
                *KnaMap_ValueNode_ptr_ValueNode_ptr_LeafNode::value(*leaf, {
                    let v_1 = write_idx;
                    write_idx = v_1.wrapping_add(1);
                    v_1
                }) = temp_val;
                continue;
            }
            let keep: bool = if has_rhs {
                KnaMap_ValueNode_ptr_ValueNode_ptr_DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_Lambda_551::maglev_call_ValueNode_ptr_ref_ValueNode_ptr_ref_ValueNode_p_12b85((*this).eval_entry, k, KnaMap_ValueNode_ptr_ValueNode_ptr_LeafNode::value(*leaf, i), rhs_val_ptr)
            } else {
                (*(*this).keep_lhs_only).call::<*mut ValueNode, *mut ValueNode>(
                    k,
                    KnaMap_ValueNode_ptr_ValueNode_ptr_LeafNode::value(*leaf, i),
                )
            };
            if keep {
                if write_idx != i {
                    pair::<*mut ValueNode, *mut ValueNode>::__Cr_op_assign_T_a1b69(
                        KnaMap_ValueNode_ptr_ValueNode_ptr_LeafNode::entries(*leaf).add(write_idx),
                        KnaMap_ValueNode_ptr_ValueNode_ptr_LeafNode::entries(*leaf).add(i),
                    );
                }
                write_idx = write_idx.wrapping_add(1);
            }
        }
        if !unshared && write_idx > 0 && write_idx < old_count {
            KnaMap_ValueNode_ptr_ValueNode_ptr_DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_Lambda_638::maglev_call_LeafNode_ptr_ref_const_78df9(unshare_fn, leaf);
        }
        write_idx
    }

    #[inline]
    pub unsafe fn maglev_call_Lambda_LeafNode_ptr_ref_bool_Lambda_ref_const_567_3f89f(
        this: *const Self,
        leaf: *mut *mut KnaMap_ValueNode_ptr_ValueNode_ptr_LeafNode,
        mut unshared: bool,
        unshare_fn: *mut KnaMap_ValueNode_ptr_ValueNode_ptr_DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_Lambda_694,
    ) -> usize {
        let old_count = (**leaf).base.num_keys as usize;
        let mut write_idx: usize = 0;
        for i in 0..old_count {
            let k = KnaMap_ValueNode_ptr_ValueNode_ptr_LeafNode::key(*leaf, i);
            while KnaMap_ValueNode_ptr_ValueNode_ptr_const_iterator::op_ne((*this).rhs_it, (*this).rhs_end)
                && (*KnaMap_ValueNode_ptr_ValueNode_ptr_const_iterator::op_arrow((*this).rhs_it)).first < *k
            {
                KnaMap_ValueNode_ptr_ValueNode_ptr_const_iterator::maglev_op_inc_c8a69((*this).rhs_it);
            }
            let has_rhs = KnaMap_ValueNode_ptr_ValueNode_ptr_const_iterator::op_ne((*this).rhs_it, (*this).rhs_end)
                && (*KnaMap_ValueNode_ptr_ValueNode_ptr_const_iterator::op_arrow((*this).rhs_it)).first == *k;
            let rhs_val_ptr: *const *mut ValueNode = if has_rhs {
                &raw const (*KnaMap_ValueNode_ptr_ValueNode_ptr_const_iterator::op_arrow((*this).rhs_it)).second
            } else {
                std::ptr::null::<*mut ValueNode>()
            };
            if has_rhs {
                KnaMap_ValueNode_ptr_ValueNode_ptr_const_iterator::maglev_op_inc_c8a69((*this).rhs_it);
            }
            if !has_rhs {
                continue;
            }
            if !unshared {
                let mut temp_val = *KnaMap_ValueNode_ptr_ValueNode_ptr_LeafNode::value(*leaf, i);
                let keep: bool = if has_rhs {
                    KnaMap_ValueNode_ptr_ValueNode_ptr_DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_Lambda_551::maglev_call_ValueNode_ptr_ref_ValueNode_ptr_ref_ValueNode_p_12b85((*this).eval_entry, k, &raw mut temp_val, rhs_val_ptr)
                } else {
                    (*(*this).keep_lhs_only).call::<*mut ValueNode, *mut ValueNode>(k, &raw mut temp_val)
                };
                if !keep {
                    continue;
                }
                if write_idx == i
                    && <maglev_KnaMap_0a1cf<*mut ValueNode, *mut ValueNode>>::ValueEquals_ValueNode_ptr_ref(
                        temp_val,
                        *KnaMap_ValueNode_ptr_ValueNode_ptr_LeafNode::value(*leaf, i),
                    )
                {
                    write_idx = write_idx.wrapping_add(1);
                    continue;
                }
                KnaMap_ValueNode_ptr_ValueNode_ptr_DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_Lambda_694::maglev_call_LeafNode_ptr_ref_const_8bcef(unshare_fn, leaf);
                unshared = true;
                if write_idx != i {
                    (*KnaMap_ValueNode_ptr_ValueNode_ptr_LeafNode::entries(*leaf).add(write_idx)).first =
                        *KnaMap_ValueNode_ptr_ValueNode_ptr_LeafNode::key(*leaf, i);
                }
                *KnaMap_ValueNode_ptr_ValueNode_ptr_LeafNode::value(*leaf, {
                    let v_1 = write_idx;
                    write_idx = v_1.wrapping_add(1);
                    v_1
                }) = temp_val;
                continue;
            }
            let keep: bool = if has_rhs {
                KnaMap_ValueNode_ptr_ValueNode_ptr_DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_Lambda_551::maglev_call_ValueNode_ptr_ref_ValueNode_ptr_ref_ValueNode_p_12b85((*this).eval_entry, k, KnaMap_ValueNode_ptr_ValueNode_ptr_LeafNode::value(*leaf, i), rhs_val_ptr)
            } else {
                (*(*this).keep_lhs_only).call::<*mut ValueNode, *mut ValueNode>(
                    k,
                    KnaMap_ValueNode_ptr_ValueNode_ptr_LeafNode::value(*leaf, i),
                )
            };
            if keep {
                if write_idx != i {
                    pair::<*mut ValueNode, *mut ValueNode>::__Cr_op_assign_T_a1b69(
                        KnaMap_ValueNode_ptr_ValueNode_ptr_LeafNode::entries(*leaf).add(write_idx),
                        KnaMap_ValueNode_ptr_ValueNode_ptr_LeafNode::entries(*leaf).add(i),
                    );
                }
                write_idx = write_idx.wrapping_add(1);
            }
        }
        if !unshared && write_idx > 0 && write_idx < old_count {
            KnaMap_ValueNode_ptr_ValueNode_ptr_DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_Lambda_694::maglev_call_LeafNode_ptr_ref_const_8bcef(unshare_fn, leaf);
        }
        write_idx
    }
}

impl KnaMap_ValueNode_ptr_ValueNode_ptr_DestructivelyMergeWith_Lambda_ref_Lambda_ref_Lambda_567 {
    #[inline]
    pub unsafe fn maglev_call_Lambda_LeafNode_ptr_ref_bool_Lambda_ref_const_567_05664(
        this: *const Self,
        leaf: *mut *mut KnaMap_ValueNode_ptr_ValueNode_ptr_LeafNode,
        mut unshared: bool,
        unshare_fn: *mut KnaMap_ValueNode_ptr_ValueNode_ptr_DestructivelyMergeWith_Lambda_ref_Lambda_ref_Lambda_638,
    ) -> usize {
        let old_count = (**leaf).base.num_keys as usize;
        let mut write_idx: usize = 0;
        for i in 0..old_count {
            let k = KnaMap_ValueNode_ptr_ValueNode_ptr_LeafNode::key(*leaf, i);
            while KnaMap_ValueNode_ptr_ValueNode_ptr_const_iterator::op_ne((*this).rhs_it, (*this).rhs_end)
                && (*KnaMap_ValueNode_ptr_ValueNode_ptr_const_iterator::op_arrow((*this).rhs_it)).first < *k
            {
                KnaMap_ValueNode_ptr_ValueNode_ptr_const_iterator::maglev_op_inc_c8a69((*this).rhs_it);
            }
            let has_rhs = KnaMap_ValueNode_ptr_ValueNode_ptr_const_iterator::op_ne((*this).rhs_it, (*this).rhs_end)
                && (*KnaMap_ValueNode_ptr_ValueNode_ptr_const_iterator::op_arrow((*this).rhs_it)).first == *k;
            let rhs_val_ptr: *const *mut ValueNode = if has_rhs {
                &raw const (*KnaMap_ValueNode_ptr_ValueNode_ptr_const_iterator::op_arrow((*this).rhs_it)).second
            } else {
                std::ptr::null::<*mut ValueNode>()
            };
            if has_rhs {
                KnaMap_ValueNode_ptr_ValueNode_ptr_const_iterator::maglev_op_inc_c8a69((*this).rhs_it);
            }
            if !unshared {
                let mut temp_val = *KnaMap_ValueNode_ptr_ValueNode_ptr_LeafNode::value(*leaf, i);
                let keep: bool = if has_rhs {
                    KnaMap_ValueNode_ptr_ValueNode_ptr_DestructivelyMergeWith_Lambda_ref_Lambda_ref_Lambda_551::maglev_call_ValueNode_ptr_ref_ValueNode_ptr_ref_ValueNode_p_cbad2((*this).eval_entry, k, &raw mut temp_val, rhs_val_ptr)
                } else {
                    KnownNodeAspects_MergeForLoop_Lambda_371::call((*this).keep_lhs_only, *k, &raw mut temp_val)
                };
                if !keep {
                    continue;
                }
                if write_idx == i
                    && <maglev_KnaMap_0a1cf<*mut ValueNode, *mut ValueNode>>::ValueEquals_ValueNode_ptr_ref(
                        temp_val,
                        *KnaMap_ValueNode_ptr_ValueNode_ptr_LeafNode::value(*leaf, i),
                    )
                {
                    write_idx = write_idx.wrapping_add(1);
                    continue;
                }
                KnaMap_ValueNode_ptr_ValueNode_ptr_DestructivelyMergeWith_Lambda_ref_Lambda_ref_Lambda_638::maglev_call_LeafNode_ptr_ref_const_78df9(unshare_fn, leaf);
                unshared = true;
                if write_idx != i {
                    (*KnaMap_ValueNode_ptr_ValueNode_ptr_LeafNode::entries(*leaf).add(write_idx)).first =
                        *KnaMap_ValueNode_ptr_ValueNode_ptr_LeafNode::key(*leaf, i);
                }
                *KnaMap_ValueNode_ptr_ValueNode_ptr_LeafNode::value(*leaf, {
                    let v_1 = write_idx;
                    write_idx = v_1.wrapping_add(1);
                    v_1
                }) = temp_val;
                continue;
            }
            let keep: bool = if has_rhs {
                KnaMap_ValueNode_ptr_ValueNode_ptr_DestructivelyMergeWith_Lambda_ref_Lambda_ref_Lambda_551::maglev_call_ValueNode_ptr_ref_ValueNode_ptr_ref_ValueNode_p_cbad2((*this).eval_entry, k, KnaMap_ValueNode_ptr_ValueNode_ptr_LeafNode::value(*leaf, i), rhs_val_ptr)
            } else {
                KnownNodeAspects_MergeForLoop_Lambda_371::call(
                    (*this).keep_lhs_only,
                    *k,
                    KnaMap_ValueNode_ptr_ValueNode_ptr_LeafNode::value(*leaf, i),
                )
            };
            if keep {
                if write_idx != i {
                    pair::<*mut ValueNode, *mut ValueNode>::__Cr_op_assign_T_a1b69(
                        KnaMap_ValueNode_ptr_ValueNode_ptr_LeafNode::entries(*leaf).add(write_idx),
                        KnaMap_ValueNode_ptr_ValueNode_ptr_LeafNode::entries(*leaf).add(i),
                    );
                }
                write_idx = write_idx.wrapping_add(1);
            }
        }
        if !unshared && write_idx > 0 && write_idx < old_count {
            KnaMap_ValueNode_ptr_ValueNode_ptr_DestructivelyMergeWith_Lambda_ref_Lambda_ref_Lambda_638::maglev_call_LeafNode_ptr_ref_const_78df9(unshare_fn, leaf);
        }
        write_idx
    }

    #[inline]
    pub unsafe fn maglev_call_Lambda_LeafNode_ptr_ref_bool_Lambda_ref_const_567_ed067(
        this: *const Self,
        leaf: *mut *mut KnaMap_ValueNode_ptr_ValueNode_ptr_LeafNode,
        mut unshared: bool,
        unshare_fn: *mut KnaMap_ValueNode_ptr_ValueNode_ptr_DestructivelyMergeWith_Lambda_ref_Lambda_ref_Lambda_694,
    ) -> usize {
        let old_count = (**leaf).base.num_keys as usize;
        let mut write_idx: usize = 0;
        for i in 0..old_count {
            let k = KnaMap_ValueNode_ptr_ValueNode_ptr_LeafNode::key(*leaf, i);
            while KnaMap_ValueNode_ptr_ValueNode_ptr_const_iterator::op_ne((*this).rhs_it, (*this).rhs_end)
                && (*KnaMap_ValueNode_ptr_ValueNode_ptr_const_iterator::op_arrow((*this).rhs_it)).first < *k
            {
                KnaMap_ValueNode_ptr_ValueNode_ptr_const_iterator::maglev_op_inc_c8a69((*this).rhs_it);
            }
            let has_rhs = KnaMap_ValueNode_ptr_ValueNode_ptr_const_iterator::op_ne((*this).rhs_it, (*this).rhs_end)
                && (*KnaMap_ValueNode_ptr_ValueNode_ptr_const_iterator::op_arrow((*this).rhs_it)).first == *k;
            let rhs_val_ptr: *const *mut ValueNode = if has_rhs {
                &raw const (*KnaMap_ValueNode_ptr_ValueNode_ptr_const_iterator::op_arrow((*this).rhs_it)).second
            } else {
                std::ptr::null::<*mut ValueNode>()
            };
            if has_rhs {
                KnaMap_ValueNode_ptr_ValueNode_ptr_const_iterator::maglev_op_inc_c8a69((*this).rhs_it);
            }
            if !unshared {
                let mut temp_val = *KnaMap_ValueNode_ptr_ValueNode_ptr_LeafNode::value(*leaf, i);
                let keep: bool = if has_rhs {
                    KnaMap_ValueNode_ptr_ValueNode_ptr_DestructivelyMergeWith_Lambda_ref_Lambda_ref_Lambda_551::maglev_call_ValueNode_ptr_ref_ValueNode_ptr_ref_ValueNode_p_cbad2((*this).eval_entry, k, &raw mut temp_val, rhs_val_ptr)
                } else {
                    KnownNodeAspects_MergeForLoop_Lambda_371::call((*this).keep_lhs_only, *k, &raw mut temp_val)
                };
                if !keep {
                    continue;
                }
                if write_idx == i
                    && <maglev_KnaMap_0a1cf<*mut ValueNode, *mut ValueNode>>::ValueEquals_ValueNode_ptr_ref(
                        temp_val,
                        *KnaMap_ValueNode_ptr_ValueNode_ptr_LeafNode::value(*leaf, i),
                    )
                {
                    write_idx = write_idx.wrapping_add(1);
                    continue;
                }
                KnaMap_ValueNode_ptr_ValueNode_ptr_DestructivelyMergeWith_Lambda_ref_Lambda_ref_Lambda_694::maglev_call_LeafNode_ptr_ref_const_8bcef(unshare_fn, leaf);
                unshared = true;
                if write_idx != i {
                    (*KnaMap_ValueNode_ptr_ValueNode_ptr_LeafNode::entries(*leaf).add(write_idx)).first =
                        *KnaMap_ValueNode_ptr_ValueNode_ptr_LeafNode::key(*leaf, i);
                }
                *KnaMap_ValueNode_ptr_ValueNode_ptr_LeafNode::value(*leaf, {
                    let v_1 = write_idx;
                    write_idx = v_1.wrapping_add(1);
                    v_1
                }) = temp_val;
                continue;
            }
            let keep: bool = if has_rhs {
                KnaMap_ValueNode_ptr_ValueNode_ptr_DestructivelyMergeWith_Lambda_ref_Lambda_ref_Lambda_551::maglev_call_ValueNode_ptr_ref_ValueNode_ptr_ref_ValueNode_p_cbad2((*this).eval_entry, k, KnaMap_ValueNode_ptr_ValueNode_ptr_LeafNode::value(*leaf, i), rhs_val_ptr)
            } else {
                KnownNodeAspects_MergeForLoop_Lambda_371::call(
                    (*this).keep_lhs_only,
                    *k,
                    KnaMap_ValueNode_ptr_ValueNode_ptr_LeafNode::value(*leaf, i),
                )
            };
            if keep {
                if write_idx != i {
                    pair::<*mut ValueNode, *mut ValueNode>::__Cr_op_assign_T_a1b69(
                        KnaMap_ValueNode_ptr_ValueNode_ptr_LeafNode::entries(*leaf).add(write_idx),
                        KnaMap_ValueNode_ptr_ValueNode_ptr_LeafNode::entries(*leaf).add(i),
                    );
                }
                write_idx = write_idx.wrapping_add(1);
            }
        }
        if !unshared && write_idx > 0 && write_idx < old_count {
            KnaMap_ValueNode_ptr_ValueNode_ptr_DestructivelyMergeWith_Lambda_ref_Lambda_ref_Lambda_694::maglev_call_LeafNode_ptr_ref_const_8bcef(unshare_fn, leaf);
        }
        write_idx
    }
}

impl KnaMap_ValueNode_ptr_ValueNode_ptr_DestructivelyMergeWith_DefaultMergeFunc_a509_Lambda_567 {
    #[inline]
    pub unsafe fn maglev_call_Lambda_LeafNode_ptr_ref_bool_Lambda_ref_const_567_9deff(
        this: *const Self,
        leaf: *mut *mut KnaMap_ValueNode_ptr_ValueNode_ptr_LeafNode,
        mut unshared: bool,
        unshare_fn: *mut KnaMap_ValueNode_ptr_ValueNode_ptr_DestructivelyMergeWith_DefaultMergeFunc_a509_Lambda_638,
    ) -> usize {
        let old_count = (**leaf).base.num_keys as usize;
        let mut write_idx: usize = 0;
        for i in 0..old_count {
            let k = KnaMap_ValueNode_ptr_ValueNode_ptr_LeafNode::key(*leaf, i);
            while KnaMap_ValueNode_ptr_ValueNode_ptr_const_iterator::op_ne((*this).rhs_it, (*this).rhs_end)
                && (*KnaMap_ValueNode_ptr_ValueNode_ptr_const_iterator::op_arrow((*this).rhs_it)).first < *k
            {
                KnaMap_ValueNode_ptr_ValueNode_ptr_const_iterator::maglev_op_inc_c8a69((*this).rhs_it);
            }
            let has_rhs = KnaMap_ValueNode_ptr_ValueNode_ptr_const_iterator::op_ne((*this).rhs_it, (*this).rhs_end)
                && (*KnaMap_ValueNode_ptr_ValueNode_ptr_const_iterator::op_arrow((*this).rhs_it)).first == *k;
            let rhs_val_ptr: *const *mut ValueNode = if has_rhs {
                &raw const (*KnaMap_ValueNode_ptr_ValueNode_ptr_const_iterator::op_arrow((*this).rhs_it)).second
            } else {
                std::ptr::null::<*mut ValueNode>()
            };
            if has_rhs {
                KnaMap_ValueNode_ptr_ValueNode_ptr_const_iterator::maglev_op_inc_c8a69((*this).rhs_it);
            }
            if !has_rhs {
                continue;
            }
            if !unshared {
                let mut temp_val = *KnaMap_ValueNode_ptr_ValueNode_ptr_LeafNode::value(*leaf, i);
                let keep: bool = if has_rhs {
                    KnaMap_ValueNode_ptr_ValueNode_ptr_DestructivelyMergeWith_DefaultMergeFunc_a509_Lambda_551::call_T(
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
                    && <maglev_KnaMap_0a1cf<*mut ValueNode, *mut ValueNode>>::ValueEquals_ValueNode_ptr_ref(
                        temp_val,
                        *KnaMap_ValueNode_ptr_ValueNode_ptr_LeafNode::value(*leaf, i),
                    )
                {
                    write_idx = write_idx.wrapping_add(1);
                    continue;
                }
                KnaMap_ValueNode_ptr_ValueNode_ptr_DestructivelyMergeWith_DefaultMergeFunc_a509_Lambda_638::maglev_call_LeafNode_ptr_ref_const_78df9(unshare_fn, leaf);
                unshared = true;
                if write_idx != i {
                    (*KnaMap_ValueNode_ptr_ValueNode_ptr_LeafNode::entries(*leaf).add(write_idx)).first =
                        *KnaMap_ValueNode_ptr_ValueNode_ptr_LeafNode::key(*leaf, i);
                }
                *KnaMap_ValueNode_ptr_ValueNode_ptr_LeafNode::value(*leaf, {
                    let v_1 = write_idx;
                    write_idx = v_1.wrapping_add(1);
                    v_1
                }) = temp_val;
                continue;
            }
            let keep: bool = if has_rhs {
                KnaMap_ValueNode_ptr_ValueNode_ptr_DestructivelyMergeWith_DefaultMergeFunc_a509_Lambda_551::call_T(
                    (*this).eval_entry,
                    k,
                    KnaMap_ValueNode_ptr_ValueNode_ptr_LeafNode::value(*leaf, i),
                    *rhs_val_ptr,
                )
            } else {
                (*(*this).keep_lhs_only).call::<*mut ValueNode, *mut ValueNode>(
                    k,
                    KnaMap_ValueNode_ptr_ValueNode_ptr_LeafNode::value(*leaf, i),
                )
            };
            if keep {
                if write_idx != i {
                    pair::<*mut ValueNode, *mut ValueNode>::__Cr_op_assign_T_a1b69(
                        KnaMap_ValueNode_ptr_ValueNode_ptr_LeafNode::entries(*leaf).add(write_idx),
                        KnaMap_ValueNode_ptr_ValueNode_ptr_LeafNode::entries(*leaf).add(i),
                    );
                }
                write_idx = write_idx.wrapping_add(1);
            }
        }
        if !unshared && write_idx > 0 && write_idx < old_count {
            KnaMap_ValueNode_ptr_ValueNode_ptr_DestructivelyMergeWith_DefaultMergeFunc_a509_Lambda_638::maglev_call_LeafNode_ptr_ref_const_78df9(unshare_fn, leaf);
        }
        write_idx
    }

    #[inline]
    pub unsafe fn maglev_call_Lambda_LeafNode_ptr_ref_bool_Lambda_ref_const_567_f265c(
        this: *const Self,
        leaf: *mut *mut KnaMap_ValueNode_ptr_ValueNode_ptr_LeafNode,
        mut unshared: bool,
        unshare_fn: *mut KnaMap_ValueNode_ptr_ValueNode_ptr_DestructivelyMergeWith_DefaultMergeFunc_a509_Lambda_694,
    ) -> usize {
        let old_count = (**leaf).base.num_keys as usize;
        let mut write_idx: usize = 0;
        for i in 0..old_count {
            let k = KnaMap_ValueNode_ptr_ValueNode_ptr_LeafNode::key(*leaf, i);
            while KnaMap_ValueNode_ptr_ValueNode_ptr_const_iterator::op_ne((*this).rhs_it, (*this).rhs_end)
                && (*KnaMap_ValueNode_ptr_ValueNode_ptr_const_iterator::op_arrow((*this).rhs_it)).first < *k
            {
                KnaMap_ValueNode_ptr_ValueNode_ptr_const_iterator::maglev_op_inc_c8a69((*this).rhs_it);
            }
            let has_rhs = KnaMap_ValueNode_ptr_ValueNode_ptr_const_iterator::op_ne((*this).rhs_it, (*this).rhs_end)
                && (*KnaMap_ValueNode_ptr_ValueNode_ptr_const_iterator::op_arrow((*this).rhs_it)).first == *k;
            let rhs_val_ptr: *const *mut ValueNode = if has_rhs {
                &raw const (*KnaMap_ValueNode_ptr_ValueNode_ptr_const_iterator::op_arrow((*this).rhs_it)).second
            } else {
                std::ptr::null::<*mut ValueNode>()
            };
            if has_rhs {
                KnaMap_ValueNode_ptr_ValueNode_ptr_const_iterator::maglev_op_inc_c8a69((*this).rhs_it);
            }
            if !has_rhs {
                continue;
            }
            if !unshared {
                let mut temp_val = *KnaMap_ValueNode_ptr_ValueNode_ptr_LeafNode::value(*leaf, i);
                let keep: bool = if has_rhs {
                    KnaMap_ValueNode_ptr_ValueNode_ptr_DestructivelyMergeWith_DefaultMergeFunc_a509_Lambda_551::call_T(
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
                    && <maglev_KnaMap_0a1cf<*mut ValueNode, *mut ValueNode>>::ValueEquals_ValueNode_ptr_ref(
                        temp_val,
                        *KnaMap_ValueNode_ptr_ValueNode_ptr_LeafNode::value(*leaf, i),
                    )
                {
                    write_idx = write_idx.wrapping_add(1);
                    continue;
                }
                KnaMap_ValueNode_ptr_ValueNode_ptr_DestructivelyMergeWith_DefaultMergeFunc_a509_Lambda_694::maglev_call_LeafNode_ptr_ref_const_8bcef(unshare_fn, leaf);
                unshared = true;
                if write_idx != i {
                    (*KnaMap_ValueNode_ptr_ValueNode_ptr_LeafNode::entries(*leaf).add(write_idx)).first =
                        *KnaMap_ValueNode_ptr_ValueNode_ptr_LeafNode::key(*leaf, i);
                }
                *KnaMap_ValueNode_ptr_ValueNode_ptr_LeafNode::value(*leaf, {
                    let v_1 = write_idx;
                    write_idx = v_1.wrapping_add(1);
                    v_1
                }) = temp_val;
                continue;
            }
            let keep: bool = if has_rhs {
                KnaMap_ValueNode_ptr_ValueNode_ptr_DestructivelyMergeWith_DefaultMergeFunc_a509_Lambda_551::call_T(
                    (*this).eval_entry,
                    k,
                    KnaMap_ValueNode_ptr_ValueNode_ptr_LeafNode::value(*leaf, i),
                    *rhs_val_ptr,
                )
            } else {
                (*(*this).keep_lhs_only).call::<*mut ValueNode, *mut ValueNode>(
                    k,
                    KnaMap_ValueNode_ptr_ValueNode_ptr_LeafNode::value(*leaf, i),
                )
            };
            if keep {
                if write_idx != i {
                    pair::<*mut ValueNode, *mut ValueNode>::__Cr_op_assign_T_a1b69(
                        KnaMap_ValueNode_ptr_ValueNode_ptr_LeafNode::entries(*leaf).add(write_idx),
                        KnaMap_ValueNode_ptr_ValueNode_ptr_LeafNode::entries(*leaf).add(i),
                    );
                }
                write_idx = write_idx.wrapping_add(1);
            }
        }
        if !unshared && write_idx > 0 && write_idx < old_count {
            KnaMap_ValueNode_ptr_ValueNode_ptr_DestructivelyMergeWith_DefaultMergeFunc_a509_Lambda_694::maglev_call_LeafNode_ptr_ref_const_8bcef(unshare_fn, leaf);
        }
        write_idx
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct KnaMap_DestructivelyMergeWith_Lambda_638<Key, Value, const kMaxKeys: usize, MergeFunc, KeepLhsOnlyFunc, T> {
    pub this_: *mut T,
    pub _of: std::marker::PhantomData<(Key, Value, MergeFunc, KeepLhsOnlyFunc)>,
}

#[cfg(feature = "unittests")]
pub type maglev_KnaMap_u32_MockAvailableExpression_4_DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_Lambda_638_79bd2 =
    KnaMap_DestructivelyMergeWith_Lambda_638<
        u32,
        MockAvailableExpression,
        4,
        KnaMapTest_DestructivelyMergeWithNodeInfoAndAvailableExpressionFlavors_Test_TestBody_Lambda_475,
        NeverKeepLhsOnly,
        maglev_KnaMap_a6f8b<u32, MockAvailableExpression>,
    >;

#[cfg(feature = "unittests")]
pub type maglev_KnaMap_u32_MockAvailableExpression_4_DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_Lambda_638_75f22 =
    KnaMap_DestructivelyMergeWith_Lambda_638<
        u32,
        MockAvailableExpression,
        4,
        KnaMapTest_DestructivelyMergeWithNodeInfoAndAvailableExpressionFlavors_Test_TestBody_Lambda_489,
        NeverKeepLhsOnly,
        maglev_KnaMap_a6f8b<u32, MockAvailableExpression>,
    >;

pub type maglev_KnaMap_PropertyKey_959f_DestructivelyMergeWith_Lambda_ref_NeverKeepLhsOnly_Lambda_638_85217 =
    KnaMap_DestructivelyMergeWith_Lambda_638<
        PropertyKey,
        maglev_KnaMap_0a1cf<*mut ValueNode, *mut ValueNode>,
        8,
        *mut KnownNodeAspects_MergeForLoop_Lambda_350,
        NeverKeepLhsOnly,
        KnaMap_PropertyKey_959f,
    >;

pub type KnaMap_PropertyKey_959f_DestructivelyMergeWith_Lambda_ref_Lambda_ref_Lambda_638 =
    KnaMap_DestructivelyMergeWith_Lambda_638<
        PropertyKey,
        maglev_KnaMap_0a1cf<*mut ValueNode, *mut ValueNode>,
        8,
        *mut KnownNodeAspects_MergeForLoop_Lambda_381,
        *mut KnownNodeAspects_MergeForLoop_Lambda_387,
        KnaMap_PropertyKey_959f,
    >;

pub type maglev_KnaMap_PropertyKey_959f_DestructivelyMergeWith_Lambda_ref_NeverKeepLhsOnly_Lambda_638_ecaa4 =
    KnaMap_DestructivelyMergeWith_Lambda_638<
        PropertyKey,
        maglev_KnaMap_0a1cf<*mut ValueNode, *mut ValueNode>,
        8,
        *mut KnownNodeAspects_Merge_Lambda_289,
        NeverKeepLhsOnly,
        KnaMap_PropertyKey_959f,
    >;

#[cfg(feature = "unittests")]
pub type KnaMap_i32_KnaMap_i32_i32_4_4_DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_Lambda_638 =
    KnaMap_DestructivelyMergeWith_Lambda_638<
        i32,
        KnaMap_i32_i32_4,
        4,
        KnaMapTest_FindConstVsMutableAndSharedInnerMapDestructiveMerge_Test_TestBody_Lambda,
        NeverKeepLhsOnly,
        KnaMap_i32_KnaMap_i32_i32_4_4,
    >;

pub type KnaMap_u32_AvailableExpression_DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_Lambda_638 =
    KnaMap_DestructivelyMergeWith_Lambda_638<
        u32,
        KnownNodeAspects_AvailableExpression,
        8,
        KnownNodeAspects_Merge_Lambda_274,
        NeverKeepLhsOnly,
        maglev_KnaMap_4b547<u32, KnownNodeAspects_AvailableExpression>,
    >;

pub type KnaMap_58f6_DestructivelyMergeWith_DefaultMergeFunc_882d_Lambda_638 = KnaMap_DestructivelyMergeWith_Lambda_638<
    pair<*mut ValueNode, *mut ValueNode>,
    *mut ValueNode,
    8,
    DefaultMergeFunc,
    NeverKeepLhsOnly,
    KnaMap_58f6,
>;

pub type maglev_KnaMap_0f6e_DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_Lambda_638_fc358 =
    KnaMap_DestructivelyMergeWith_Lambda_638<
        tuple_ValueNode_ptr_i32,
        *mut ValueNode,
        8,
        KnownNodeAspects_MergeForLoop_Lambda_407,
        NeverKeepLhsOnly,
        maglev_KnaMap_49a03<tuple_ValueNode_ptr_i32>,
    >;

pub type maglev_KnaMap_0f6e_DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_Lambda_638_32bfe =
    KnaMap_DestructivelyMergeWith_Lambda_638<
        tuple_ValueNode_ptr_i32,
        *mut ValueNode,
        8,
        KnownNodeAspects_MergeForLoop_Lambda_431,
        NeverKeepLhsOnly,
        maglev_KnaMap_49a03<tuple_ValueNode_ptr_i32>,
    >;

pub type KnaMap_0f6e_DestructivelyMergeWith_DefaultMergeFunc_99da_Lambda_638 = KnaMap_DestructivelyMergeWith_Lambda_638<
    tuple_ValueNode_ptr_i32,
    *mut ValueNode,
    8,
    DefaultMergeFunc,
    NeverKeepLhsOnly,
    maglev_KnaMap_49a03<tuple_ValueNode_ptr_i32>,
>;

pub type KnaMap_ValueNode_ptr_ValueNode_ptr_DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_Lambda_638 =
    KnaMap_DestructivelyMergeWith_Lambda_638<
        *mut ValueNode,
        *mut ValueNode,
        8,
        KnownNodeAspects_MergeForLoop_Lambda_call_Lambda_353,
        NeverKeepLhsOnly,
        maglev_KnaMap_0a1cf<*mut ValueNode, *mut ValueNode>,
    >;

pub type KnaMap_ValueNode_ptr_ValueNode_ptr_DestructivelyMergeWith_DefaultMergeFunc_a509_Lambda_638 =
    KnaMap_DestructivelyMergeWith_Lambda_638<
        *mut ValueNode,
        *mut ValueNode,
        8,
        DefaultMergeFunc,
        NeverKeepLhsOnly,
        maglev_KnaMap_0a1cf<*mut ValueNode, *mut ValueNode>,
    >;

pub type KnaMap_ValueNode_ptr_ValueNode_ptr_DestructivelyMergeWith_Lambda_ref_Lambda_ref_Lambda_638 =
    KnaMap_DestructivelyMergeWith_Lambda_638<
        *mut ValueNode,
        *mut ValueNode,
        8,
        *mut KnownNodeAspects_MergeForLoop_Lambda_375,
        *mut KnownNodeAspects_MergeForLoop_Lambda_371,
        maglev_KnaMap_0a1cf<*mut ValueNode, *mut ValueNode>,
    >;

#[cfg(feature = "unittests")]
pub type maglev_KnaMap_i32_MockNodeInfo_4_DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_Lambda_638_9bc11 =
    KnaMap_DestructivelyMergeWith_Lambda_638<
        i32,
        MockNodeInfo,
        4,
        KnaMapTest_DestructivelyMergeWithNodeInfoAndAvailableExpressionFlavors_Test_TestBody_Lambda_456,
        NeverKeepLhsOnly,
        maglev_KnaMap_a6f8b<i32, MockNodeInfo>,
    >;

#[cfg(feature = "unittests")]
pub type maglev_KnaMap_i32_MockNodeInfo_4_DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_Lambda_638_9abc1 =
    KnaMap_DestructivelyMergeWith_Lambda_638<
        i32,
        MockNodeInfo,
        4,
        KnaMapTest_DestructivelyMergeWithNodeInfoAndAvailableExpressionFlavors_Test_TestBody_Lambda_439,
        NeverKeepLhsOnly,
        maglev_KnaMap_a6f8b<i32, MockNodeInfo>,
    >;

pub type KnaMap_i32_i32_4_DestructivelyMergeWith_DefaultMergeFunc_0d9b_Lambda_638 =
    KnaMap_DestructivelyMergeWith_Lambda_638<i32, i32, 4, DefaultMergeFunc, NeverKeepLhsOnly, KnaMap_i32_i32_4>;

#[cfg(feature = "unittests")]
pub type KnaMap_i32_i32_4_DestructivelyMergeWith_Lambda_Lambda_Lambda_638 = KnaMap_DestructivelyMergeWith_Lambda_638<
    i32,
    i32,
    4,
    KnaMapTest_RunRandomizedDifferentialAgainstStdMap_Lambda_264<KnaMap_i32_i32_4>,
    KnaMapTest_RunRandomizedDifferentialAgainstStdMap_Lambda_268<KnaMap_i32_i32_4>,
    KnaMap_i32_i32_4,
>;

#[cfg(feature = "unittests")]
pub type KnaMap_i32_i32_4_DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_Lambda_638 =
    KnaMap_DestructivelyMergeWith_Lambda_638<
        i32,
        i32,
        4,
        KnaMapTest_RunRandomizedDifferentialAgainstStdMap_Lambda_245<KnaMap_i32_i32_4>,
        NeverKeepLhsOnly,
        KnaMap_i32_i32_4,
    >;

#[cfg(feature = "unittests")]
pub type KnaMap_i32_i32_DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_Lambda_638 =
    KnaMap_DestructivelyMergeWith_Lambda_638<
        i32,
        i32,
        8,
        KnaMapTest_RunRandomizedDifferentialAgainstStdMap_Lambda_245<KnaMap_i32_i32>,
        NeverKeepLhsOnly,
        KnaMap_i32_i32,
    >;

#[cfg(feature = "unittests")]
pub type KnaMap_i32_i32_DestructivelyMergeWith_Lambda_Lambda_Lambda_638 = KnaMap_DestructivelyMergeWith_Lambda_638<
    i32,
    i32,
    8,
    KnaMapTest_RunRandomizedDifferentialAgainstStdMap_Lambda_264<KnaMap_i32_i32>,
    KnaMapTest_RunRandomizedDifferentialAgainstStdMap_Lambda_268<KnaMap_i32_i32>,
    KnaMap_i32_i32,
>;

pub type KnaMap_ValueNode_ptr_NodeInfo_DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_Lambda_638 =
    KnaMap_DestructivelyMergeWith_Lambda_638<
        *mut ValueNode,
        NodeInfo,
        8,
        KnownNodeAspects_Merge_Lambda_261,
        NeverKeepLhsOnly,
        KnaMap_ValueNode_ptr_NodeInfo,
    >;

impl<Key: Copy, Value: Copy, MergeFunc: Copy, KeepLhsOnlyFunc: Copy, const N: usize>
    KnaMap_DestructivelyMergeWith_Lambda_638<
        Key,
        Value,
        4,
        MergeFunc,
        KeepLhsOnlyFunc,
        maglev_KnaMap_a6f8b<Key, Value, N>,
    >
{
    #[inline]
    pub unsafe fn maglev_call_LeafNode_ptr_ref_const_e5159(
        this: *const Self,
        l: *mut *mut KnaMap_LeafNode<Key, Value, 4, N>,
    ) {
        *l = maglev_KnaMap_a6f8b::<Key, Value, N>::maglev_UnshareLeaf_LeafNode_ptr_63c31((*this).this_, *l);
        (*(*this).this_).root_ = *l as *mut KnaMap_TreeNodeBase<Key, Value, 4>;
    }
}

impl<Key: Copy, Value: Copy, MergeFunc: Copy, KeepLhsOnlyFunc: Copy, const N: usize>
    KnaMap_DestructivelyMergeWith_Lambda_638<
        Key,
        Value,
        8,
        MergeFunc,
        KeepLhsOnlyFunc,
        maglev_KnaMap_4b547<Key, Value, N>,
    >
{
    #[inline]
    pub unsafe fn maglev_call_LeafNode_ptr_ref_const_f8325(
        this: *const Self,
        l: *mut *mut KnaMap_LeafNode<Key, Value, 8, N>,
    ) {
        *l = maglev_KnaMap_4b547::<Key, Value, N>::UnshareLeaf((*this).this_, *l);
        (*(*this).this_).root_ = *l as *mut KnaMap_TreeNodeBase<Key, Value>;
    }
}

impl<Key: Copy, MergeFunc: Copy>
    KnaMap_DestructivelyMergeWith_Lambda_638<
        Key,
        *mut ValueNode,
        8,
        MergeFunc,
        NeverKeepLhsOnly,
        maglev_KnaMap_49a03<Key>,
    >
{
    #[inline]
    pub unsafe fn maglev_call_LeafNode_ptr_ref_const_04331(
        this: *const Self,
        l: *mut *mut KnaMap_LeafNode<Key, *mut ValueNode>,
    ) {
        *l = maglev_KnaMap_49a03::<Key>::UnshareLeaf((*this).this_, *l);
        (*(*this).this_).root_ = *l as *mut KnaMap_TreeNodeBase<Key, *mut ValueNode>;
    }
}

impl<T: Copy, KeepLhsOnlyFunc: Copy>
    KnaMap_DestructivelyMergeWith_Lambda_638<
        PropertyKey,
        maglev_KnaMap_0a1cf<*mut ValueNode, *mut ValueNode>,
        8,
        *mut T,
        KeepLhsOnlyFunc,
        KnaMap_PropertyKey_959f,
    >
{
    #[inline]
    pub unsafe fn maglev_call_LeafNode_ptr_ref_const_5abab(
        this: *const Self,
        l: *mut *mut KnaMap_PropertyKey_959f_LeafNode,
    ) {
        *l = KnaMap_PropertyKey_959f::maglev_UnshareLeaf_LeafNode_ptr_ff59a((*this).this_, *l);
        (*(*this).this_).root_ = *l as *mut KnaMap_PropertyKey_959f_TreeNodeBase;
    }
}

impl<Value: Copy, MergeFunc: Copy, KeepLhsOnlyFunc: Copy, const N: usize>
    KnaMap_DestructivelyMergeWith_Lambda_638<
        *mut ValueNode,
        Value,
        8,
        MergeFunc,
        KeepLhsOnlyFunc,
        maglev_KnaMap_0a1cf<*mut ValueNode, Value, N>,
    >
{
    #[inline]
    pub unsafe fn maglev_call_LeafNode_ptr_ref_const_78df9(
        this: *const Self,
        l: *mut *mut KnaMap_LeafNode<*mut ValueNode, Value, 8, N>,
    ) {
        *l = maglev_KnaMap_0a1cf::<*mut ValueNode, Value, N>::maglev_UnshareLeaf_LeafNode_ptr_d10bd((*this).this_, *l);
        (*(*this).this_).root_ = *l as *mut KnaMap_TreeNodeBase<*mut ValueNode, Value>;
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct KnaMap_DestructivelyMergeWith_Lambda_662<
    Key,
    Value,
    const kMaxKeys: usize,
    MergeFunc,
    KeepLhsOnlyFunc,
    T,
    const N: usize,
> {
    pub tree_detached: *mut bool,
    pub old_leaves: *mut base_SmallVector_fb147<*mut KnaMap_LeafNode<Key, Value, kMaxKeys, N>, 64, 512>,
    pub this_: *mut T,
    pub out_leaves: *mut base_SmallVector_fb147<*mut KnaMap_LeafNode<Key, Value, kMaxKeys, N>, 64, 512>,
    pub leaf_idx: *mut usize,
    pub _of: std::marker::PhantomData<(Key, Value, MergeFunc, KeepLhsOnlyFunc)>,
}

pub type KnaMap_58f6_DestructivelyMergeWith_DefaultMergeFunc_882d_Lambda_662 = KnaMap_DestructivelyMergeWith_Lambda_662<
    pair<*mut ValueNode, *mut ValueNode>,
    *mut ValueNode,
    8,
    DefaultMergeFunc,
    NeverKeepLhsOnly,
    KnaMap_58f6,
    192,
>;

pub type KnaMap_ValueNode_ptr_NodeInfo_DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_Lambda_662 =
    KnaMap_DestructivelyMergeWith_Lambda_662<
        *mut ValueNode,
        NodeInfo,
        8,
        KnownNodeAspects_Merge_Lambda_261,
        NeverKeepLhsOnly,
        KnaMap_ValueNode_ptr_NodeInfo,
        576,
    >;

#[cfg(feature = "unittests")]
pub type KnaMap_i32_i32_DestructivelyMergeWith_Lambda_Lambda_Lambda_662 = KnaMap_DestructivelyMergeWith_Lambda_662<
    i32,
    i32,
    8,
    KnaMapTest_RunRandomizedDifferentialAgainstStdMap_Lambda_264<KnaMap_i32_i32>,
    KnaMapTest_RunRandomizedDifferentialAgainstStdMap_Lambda_268<KnaMap_i32_i32>,
    KnaMap_i32_i32,
    64,
>;

#[cfg(feature = "unittests")]
pub type KnaMap_i32_i32_DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_Lambda_662 =
    KnaMap_DestructivelyMergeWith_Lambda_662<
        i32,
        i32,
        8,
        KnaMapTest_RunRandomizedDifferentialAgainstStdMap_Lambda_245<KnaMap_i32_i32>,
        NeverKeepLhsOnly,
        KnaMap_i32_i32,
        64,
    >;

#[cfg(feature = "unittests")]
pub type maglev_KnaMap_u32_MockAvailableExpression_4_DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_Lambda_662_7c208 =
    KnaMap_DestructivelyMergeWith_Lambda_662<
        u32,
        MockAvailableExpression,
        4,
        KnaMapTest_DestructivelyMergeWithNodeInfoAndAvailableExpressionFlavors_Test_TestBody_Lambda_489,
        NeverKeepLhsOnly,
        maglev_KnaMap_a6f8b<u32, MockAvailableExpression>,
        48,
    >;

#[cfg(feature = "unittests")]
pub type maglev_KnaMap_u32_MockAvailableExpression_4_DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_Lambda_662_50684 =
    KnaMap_DestructivelyMergeWith_Lambda_662<
        u32,
        MockAvailableExpression,
        4,
        KnaMapTest_DestructivelyMergeWithNodeInfoAndAvailableExpressionFlavors_Test_TestBody_Lambda_475,
        NeverKeepLhsOnly,
        maglev_KnaMap_a6f8b<u32, MockAvailableExpression>,
        48,
    >;

pub type KnaMap_u32_AvailableExpression_DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_Lambda_662 =
    KnaMap_DestructivelyMergeWith_Lambda_662<
        u32,
        KnownNodeAspects_AvailableExpression,
        8,
        KnownNodeAspects_Merge_Lambda_274,
        NeverKeepLhsOnly,
        maglev_KnaMap_4b547<u32, KnownNodeAspects_AvailableExpression>,
        192,
    >;

#[cfg(feature = "unittests")]
pub type KnaMap_i32_KnaMap_i32_i32_4_4_DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_Lambda_662 =
    KnaMap_DestructivelyMergeWith_Lambda_662<
        i32,
        KnaMap_i32_i32_4,
        4,
        KnaMapTest_FindConstVsMutableAndSharedInnerMapDestructiveMerge_Test_TestBody_Lambda,
        NeverKeepLhsOnly,
        KnaMap_i32_KnaMap_i32_i32_4_4,
        128,
    >;

#[cfg(feature = "unittests")]
pub type maglev_KnaMap_i32_MockNodeInfo_4_DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_Lambda_662_3b70f =
    KnaMap_DestructivelyMergeWith_Lambda_662<
        i32,
        MockNodeInfo,
        4,
        KnaMapTest_DestructivelyMergeWithNodeInfoAndAvailableExpressionFlavors_Test_TestBody_Lambda_439,
        NeverKeepLhsOnly,
        maglev_KnaMap_a6f8b<i32, MockNodeInfo>,
        48,
    >;

#[cfg(feature = "unittests")]
pub type maglev_KnaMap_i32_MockNodeInfo_4_DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_Lambda_662_17013 =
    KnaMap_DestructivelyMergeWith_Lambda_662<
        i32,
        MockNodeInfo,
        4,
        KnaMapTest_DestructivelyMergeWithNodeInfoAndAvailableExpressionFlavors_Test_TestBody_Lambda_456,
        NeverKeepLhsOnly,
        maglev_KnaMap_a6f8b<i32, MockNodeInfo>,
        48,
    >;

pub type KnaMap_ValueNode_ptr_ValueNode_ptr_DestructivelyMergeWith_Lambda_ref_Lambda_ref_Lambda_662 =
    KnaMap_DestructivelyMergeWith_Lambda_662<
        *mut ValueNode,
        *mut ValueNode,
        8,
        *mut KnownNodeAspects_MergeForLoop_Lambda_375,
        *mut KnownNodeAspects_MergeForLoop_Lambda_371,
        maglev_KnaMap_0a1cf<*mut ValueNode, *mut ValueNode>,
        128,
    >;

pub type KnaMap_ValueNode_ptr_ValueNode_ptr_DestructivelyMergeWith_DefaultMergeFunc_a509_Lambda_662 =
    KnaMap_DestructivelyMergeWith_Lambda_662<
        *mut ValueNode,
        *mut ValueNode,
        8,
        DefaultMergeFunc,
        NeverKeepLhsOnly,
        maglev_KnaMap_0a1cf<*mut ValueNode, *mut ValueNode>,
        128,
    >;

pub type KnaMap_ValueNode_ptr_ValueNode_ptr_DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_Lambda_662 =
    KnaMap_DestructivelyMergeWith_Lambda_662<
        *mut ValueNode,
        *mut ValueNode,
        8,
        KnownNodeAspects_MergeForLoop_Lambda_call_Lambda_353,
        NeverKeepLhsOnly,
        maglev_KnaMap_0a1cf<*mut ValueNode, *mut ValueNode>,
        128,
    >;

#[cfg(feature = "unittests")]
pub type KnaMap_i32_i32_4_DestructivelyMergeWith_Lambda_Lambda_Lambda_662 = KnaMap_DestructivelyMergeWith_Lambda_662<
    i32,
    i32,
    4,
    KnaMapTest_RunRandomizedDifferentialAgainstStdMap_Lambda_264<KnaMap_i32_i32_4>,
    KnaMapTest_RunRandomizedDifferentialAgainstStdMap_Lambda_268<KnaMap_i32_i32_4>,
    KnaMap_i32_i32_4,
    32,
>;

pub type KnaMap_i32_i32_4_DestructivelyMergeWith_DefaultMergeFunc_0d9b_Lambda_662 =
    KnaMap_DestructivelyMergeWith_Lambda_662<i32, i32, 4, DefaultMergeFunc, NeverKeepLhsOnly, KnaMap_i32_i32_4, 32>;

#[cfg(feature = "unittests")]
pub type KnaMap_i32_i32_4_DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_Lambda_662 =
    KnaMap_DestructivelyMergeWith_Lambda_662<
        i32,
        i32,
        4,
        KnaMapTest_RunRandomizedDifferentialAgainstStdMap_Lambda_245<KnaMap_i32_i32_4>,
        NeverKeepLhsOnly,
        KnaMap_i32_i32_4,
        32,
    >;

pub type KnaMap_0f6e_DestructivelyMergeWith_DefaultMergeFunc_99da_Lambda_662 = KnaMap_DestructivelyMergeWith_Lambda_662<
    tuple_ValueNode_ptr_i32,
    *mut ValueNode,
    8,
    DefaultMergeFunc,
    NeverKeepLhsOnly,
    maglev_KnaMap_49a03<tuple_ValueNode_ptr_i32>,
    192,
>;

pub type maglev_KnaMap_0f6e_DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_Lambda_662_2a2c1 =
    KnaMap_DestructivelyMergeWith_Lambda_662<
        tuple_ValueNode_ptr_i32,
        *mut ValueNode,
        8,
        KnownNodeAspects_MergeForLoop_Lambda_407,
        NeverKeepLhsOnly,
        maglev_KnaMap_49a03<tuple_ValueNode_ptr_i32>,
        192,
    >;

pub type maglev_KnaMap_0f6e_DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_Lambda_662_f92ea =
    KnaMap_DestructivelyMergeWith_Lambda_662<
        tuple_ValueNode_ptr_i32,
        *mut ValueNode,
        8,
        KnownNodeAspects_MergeForLoop_Lambda_431,
        NeverKeepLhsOnly,
        maglev_KnaMap_49a03<tuple_ValueNode_ptr_i32>,
        192,
    >;

pub type maglev_KnaMap_PropertyKey_959f_DestructivelyMergeWith_Lambda_ref_NeverKeepLhsOnly_Lambda_662_2b440 =
    KnaMap_DestructivelyMergeWith_Lambda_662<
        PropertyKey,
        maglev_KnaMap_0a1cf<*mut ValueNode, *mut ValueNode>,
        8,
        *mut KnownNodeAspects_MergeForLoop_Lambda_350,
        NeverKeepLhsOnly,
        KnaMap_PropertyKey_959f,
        256,
    >;

pub type maglev_KnaMap_PropertyKey_959f_DestructivelyMergeWith_Lambda_ref_NeverKeepLhsOnly_Lambda_662_e8162 =
    KnaMap_DestructivelyMergeWith_Lambda_662<
        PropertyKey,
        maglev_KnaMap_0a1cf<*mut ValueNode, *mut ValueNode>,
        8,
        *mut KnownNodeAspects_Merge_Lambda_289,
        NeverKeepLhsOnly,
        KnaMap_PropertyKey_959f,
        256,
    >;

pub type KnaMap_PropertyKey_959f_DestructivelyMergeWith_Lambda_ref_Lambda_ref_Lambda_662 =
    KnaMap_DestructivelyMergeWith_Lambda_662<
        PropertyKey,
        maglev_KnaMap_0a1cf<*mut ValueNode, *mut ValueNode>,
        8,
        *mut KnownNodeAspects_MergeForLoop_Lambda_381,
        *mut KnownNodeAspects_MergeForLoop_Lambda_387,
        KnaMap_PropertyKey_959f,
        256,
    >;

impl<Key: Copy, Value: Copy, MergeFunc: Copy, KeepLhsOnlyFunc: Copy, const N: usize>
    KnaMap_DestructivelyMergeWith_Lambda_662<
        Key,
        Value,
        4,
        MergeFunc,
        KeepLhsOnlyFunc,
        maglev_KnaMap_a6f8b<Key, Value, N>,
        N,
    >
{
    #[inline]
    pub unsafe fn maglev_call_const_4c80d(this: *const Self) {
        if *(*this).tree_detached {
            return;
        }
        *(*this).tree_detached = true;
        for l in rt::values(
            base_SmallVector_fb147::<*mut KnaMap_LeafNode<Key, Value, 4, N>, 64, 512>::begin((*this).old_leaves),
            base_SmallVector_fb147::<*mut KnaMap_LeafNode<Key, Value, 4, N>, 64, 512>::end((*this).old_leaves),
        ) {
            maglev_KnaMap_a6f8b::<Key, Value, N>::AddRef(l as *mut KnaMap_TreeNodeBase<Key, Value, 4>);
        }
        maglev_KnaMap_a6f8b::<Key, Value, N>::maglev_Release_TreeNodeBase_ptr_0c62f(
            (*this).this_,
            (*(*this).this_).root_,
        );
        (*(*this).this_).root_ = std::ptr::null_mut::<KnaMap_TreeNodeBase<Key, Value, 4>>();
        base_SmallVector_fb147::<*mut KnaMap_LeafNode<Key, Value, 4, N>, 64, 512>::base_reserve_usize_1a041(
            (*this).out_leaves,
            base_SmallVector_fb147::<*mut KnaMap_LeafNode<Key, Value, 4, N>, 64, 512>::size((*this).old_leaves),
        );
        let mut j: usize = 0;
        while j < *(*this).leaf_idx {
            base_SmallVector_fb147::<*mut KnaMap_LeafNode<Key, Value, 4, N>, 64, 512>::push_back(
                (*this).out_leaves,
                *base_SmallVector_fb147::<*mut KnaMap_LeafNode<Key, Value, 4, N>, 64, 512>::op_index(
                    (*this).old_leaves,
                    j,
                ),
            );
            j = j.wrapping_add(1);
        }
    }
}

impl<Key: Copy, Value: Copy, MergeFunc: Copy, KeepLhsOnlyFunc: Copy, const N: usize>
    KnaMap_DestructivelyMergeWith_Lambda_662<
        Key,
        Value,
        8,
        MergeFunc,
        KeepLhsOnlyFunc,
        maglev_KnaMap_4b547<Key, Value, N>,
        N,
    >
{
    #[inline]
    pub unsafe fn maglev_call_const_92365(this: *const Self) {
        if *(*this).tree_detached {
            return;
        }
        *(*this).tree_detached = true;
        for l in rt::values(
            base_SmallVector_fb147::<*mut KnaMap_LeafNode<Key, Value, 8, N>, 64, 512>::begin((*this).old_leaves),
            base_SmallVector_fb147::<*mut KnaMap_LeafNode<Key, Value, 8, N>, 64, 512>::end((*this).old_leaves),
        ) {
            maglev_KnaMap_4b547::<Key, Value, N>::AddRef(l as *mut KnaMap_TreeNodeBase<Key, Value>);
        }
        maglev_KnaMap_4b547::<Key, Value, N>::Release((*this).this_, (*(*this).this_).root_);
        (*(*this).this_).root_ = std::ptr::null_mut::<KnaMap_TreeNodeBase<Key, Value>>();
        base_SmallVector_fb147::<*mut KnaMap_LeafNode<Key, Value, 8, N>, 64, 512>::base_reserve_usize_1a041(
            (*this).out_leaves,
            base_SmallVector_fb147::<*mut KnaMap_LeafNode<Key, Value, 8, N>, 64, 512>::size((*this).old_leaves),
        );
        let mut j: usize = 0;
        while j < *(*this).leaf_idx {
            base_SmallVector_fb147::<*mut KnaMap_LeafNode<Key, Value, 8, N>, 64, 512>::push_back(
                (*this).out_leaves,
                *base_SmallVector_fb147::<*mut KnaMap_LeafNode<Key, Value, 8, N>, 64, 512>::op_index(
                    (*this).old_leaves,
                    j,
                ),
            );
            j = j.wrapping_add(1);
        }
    }
}

impl<Key: Copy, MergeFunc: Copy>
    KnaMap_DestructivelyMergeWith_Lambda_662<
        Key,
        *mut ValueNode,
        8,
        MergeFunc,
        NeverKeepLhsOnly,
        maglev_KnaMap_49a03<Key>,
        192,
    >
{
    #[inline]
    pub unsafe fn maglev_call_const_96335(this: *const Self) {
        if *(*this).tree_detached {
            return;
        }
        *(*this).tree_detached = true;
        for l in rt::values(
            base_SmallVector_fb147::<*mut KnaMap_LeafNode<Key, *mut ValueNode>, 64, 512>::begin((*this).old_leaves),
            base_SmallVector_fb147::<*mut KnaMap_LeafNode<Key, *mut ValueNode>, 64, 512>::end((*this).old_leaves),
        ) {
            maglev_KnaMap_49a03::<Key>::AddRef(l as *mut KnaMap_TreeNodeBase<Key, *mut ValueNode>);
        }
        maglev_KnaMap_49a03::<Key>::Release((*this).this_, (*(*this).this_).root_);
        (*(*this).this_).root_ = std::ptr::null_mut::<KnaMap_TreeNodeBase<Key, *mut ValueNode>>();
        base_SmallVector_fb147::<*mut KnaMap_LeafNode<Key, *mut ValueNode>, 64, 512>::base_reserve_usize_1a041(
            (*this).out_leaves,
            base_SmallVector_fb147::<*mut KnaMap_LeafNode<Key, *mut ValueNode>, 64, 512>::size((*this).old_leaves),
        );
        let mut j: usize = 0;
        while j < *(*this).leaf_idx {
            base_SmallVector_fb147::<*mut KnaMap_LeafNode<Key, *mut ValueNode>, 64, 512>::push_back(
                (*this).out_leaves,
                *base_SmallVector_fb147::<*mut KnaMap_LeafNode<Key, *mut ValueNode>, 64, 512>::op_index(
                    (*this).old_leaves,
                    j,
                ),
            );
            j = j.wrapping_add(1);
        }
    }
}

impl<T: Copy, KeepLhsOnlyFunc: Copy>
    KnaMap_DestructivelyMergeWith_Lambda_662<
        PropertyKey,
        maglev_KnaMap_0a1cf<*mut ValueNode, *mut ValueNode>,
        8,
        *mut T,
        KeepLhsOnlyFunc,
        KnaMap_PropertyKey_959f,
        256,
    >
{
    #[inline]
    pub unsafe fn maglev_call_const_e6959(this: *const Self) {
        if *(*this).tree_detached {
            return;
        }
        *(*this).tree_detached = true;
        for l in rt::values(
            base_SmallVector_LeafNode_ptr_64_7b5b8::begin((*this).old_leaves),
            base_SmallVector_LeafNode_ptr_64_7b5b8::end((*this).old_leaves),
        ) {
            KnaMap_PropertyKey_959f::AddRef(l as *mut KnaMap_PropertyKey_959f_TreeNodeBase);
        }
        KnaMap_PropertyKey_959f::maglev_Release_TreeNodeBase_ptr_bbae1((*this).this_, (*(*this).this_).root_);
        (*(*this).this_).root_ = std::ptr::null_mut::<KnaMap_PropertyKey_959f_TreeNodeBase>();
        base_SmallVector_LeafNode_ptr_64_7b5b8::base_reserve_usize_1a041(
            (*this).out_leaves,
            base_SmallVector_LeafNode_ptr_64_7b5b8::size((*this).old_leaves),
        );
        let mut j: usize = 0;
        while j < *(*this).leaf_idx {
            base_SmallVector_LeafNode_ptr_64_7b5b8::push_back(
                (*this).out_leaves,
                *base_SmallVector_LeafNode_ptr_64_7b5b8::op_index((*this).old_leaves, j),
            );
            j = j.wrapping_add(1);
        }
    }
}

impl<Value: Copy, MergeFunc: Copy, KeepLhsOnlyFunc: Copy, const N: usize>
    KnaMap_DestructivelyMergeWith_Lambda_662<
        *mut ValueNode,
        Value,
        8,
        MergeFunc,
        KeepLhsOnlyFunc,
        maglev_KnaMap_0a1cf<*mut ValueNode, Value, N>,
        N,
    >
{
    #[inline]
    pub unsafe fn maglev_call_const_3a3d9(this: *const Self) {
        if *(*this).tree_detached {
            return;
        }
        *(*this).tree_detached = true;
        for l in rt::values(
            base_SmallVector_fb147::<*mut KnaMap_LeafNode<*mut ValueNode, Value, 8, N>, 64, 512>::begin(
                (*this).old_leaves,
            ),
            base_SmallVector_fb147::<*mut KnaMap_LeafNode<*mut ValueNode, Value, 8, N>, 64, 512>::end(
                (*this).old_leaves,
            ),
        ) {
            maglev_KnaMap_0a1cf::<*mut ValueNode, Value, N>::AddRef(
                l as *mut KnaMap_TreeNodeBase<*mut ValueNode, Value>,
            );
        }
        maglev_KnaMap_0a1cf::<*mut ValueNode, Value, N>::maglev_Release_TreeNodeBase_ptr_9e417(
            (*this).this_,
            (*(*this).this_).root_,
        );
        (*(*this).this_).root_ = std::ptr::null_mut::<KnaMap_TreeNodeBase<*mut ValueNode, Value>>();
        base_SmallVector_fb147::<*mut KnaMap_LeafNode<*mut ValueNode, Value, 8, N>, 64, 512>::base_reserve_usize_1a041(
            (*this).out_leaves,
            base_SmallVector_fb147::<*mut KnaMap_LeafNode<*mut ValueNode, Value, 8, N>, 64, 512>::size(
                (*this).old_leaves,
            ),
        );
        let mut j: usize = 0;
        while j < *(*this).leaf_idx {
            base_SmallVector_fb147::<*mut KnaMap_LeafNode<*mut ValueNode, Value, 8, N>, 64, 512>::push_back(
                (*this).out_leaves,
                *base_SmallVector_fb147::<*mut KnaMap_LeafNode<*mut ValueNode, Value, 8, N>, 64, 512>::op_index(
                    (*this).old_leaves,
                    j,
                ),
            );
            j = j.wrapping_add(1);
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct KnaMap_DestructivelyMergeWith_Lambda_694<
    Key,
    Value,
    const kMaxKeys: usize,
    MergeFunc,
    KeepLhsOnlyFunc,
    T,
    const N: usize,
> {
    pub ensure_detached:
        *mut KnaMap_DestructivelyMergeWith_Lambda_662<Key, Value, kMaxKeys, MergeFunc, KeepLhsOnlyFunc, T, N>,
    pub this_: *mut T,
    pub _of: std::marker::PhantomData<(Key, Value, MergeFunc, KeepLhsOnlyFunc)>,
}

pub type KnaMap_0f6e_DestructivelyMergeWith_DefaultMergeFunc_99da_Lambda_694 = KnaMap_DestructivelyMergeWith_Lambda_694<
    tuple_ValueNode_ptr_i32,
    *mut ValueNode,
    8,
    DefaultMergeFunc,
    NeverKeepLhsOnly,
    maglev_KnaMap_49a03<tuple_ValueNode_ptr_i32>,
    192,
>;

#[cfg(feature = "unittests")]
pub type KnaMap_i32_i32_DestructivelyMergeWith_Lambda_Lambda_Lambda_694 = KnaMap_DestructivelyMergeWith_Lambda_694<
    i32,
    i32,
    8,
    KnaMapTest_RunRandomizedDifferentialAgainstStdMap_Lambda_264<KnaMap_i32_i32>,
    KnaMapTest_RunRandomizedDifferentialAgainstStdMap_Lambda_268<KnaMap_i32_i32>,
    KnaMap_i32_i32,
    64,
>;

pub type KnaMap_58f6_DestructivelyMergeWith_DefaultMergeFunc_882d_Lambda_694 = KnaMap_DestructivelyMergeWith_Lambda_694<
    pair<*mut ValueNode, *mut ValueNode>,
    *mut ValueNode,
    8,
    DefaultMergeFunc,
    NeverKeepLhsOnly,
    KnaMap_58f6,
    192,
>;

#[cfg(feature = "unittests")]
pub type maglev_KnaMap_u32_MockAvailableExpression_4_DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_Lambda_694_4e682 =
    KnaMap_DestructivelyMergeWith_Lambda_694<
        u32,
        MockAvailableExpression,
        4,
        KnaMapTest_DestructivelyMergeWithNodeInfoAndAvailableExpressionFlavors_Test_TestBody_Lambda_489,
        NeverKeepLhsOnly,
        maglev_KnaMap_a6f8b<u32, MockAvailableExpression>,
        48,
    >;

pub type KnaMap_ValueNode_ptr_ValueNode_ptr_DestructivelyMergeWith_Lambda_ref_Lambda_ref_Lambda_694 =
    KnaMap_DestructivelyMergeWith_Lambda_694<
        *mut ValueNode,
        *mut ValueNode,
        8,
        *mut KnownNodeAspects_MergeForLoop_Lambda_375,
        *mut KnownNodeAspects_MergeForLoop_Lambda_371,
        maglev_KnaMap_0a1cf<*mut ValueNode, *mut ValueNode>,
        128,
    >;

#[cfg(feature = "unittests")]
pub type maglev_KnaMap_i32_MockNodeInfo_4_DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_Lambda_694_6f5e3 =
    KnaMap_DestructivelyMergeWith_Lambda_694<
        i32,
        MockNodeInfo,
        4,
        KnaMapTest_DestructivelyMergeWithNodeInfoAndAvailableExpressionFlavors_Test_TestBody_Lambda_439,
        NeverKeepLhsOnly,
        maglev_KnaMap_a6f8b<i32, MockNodeInfo>,
        48,
    >;

pub type maglev_KnaMap_0f6e_DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_Lambda_694_f07af =
    KnaMap_DestructivelyMergeWith_Lambda_694<
        tuple_ValueNode_ptr_i32,
        *mut ValueNode,
        8,
        KnownNodeAspects_MergeForLoop_Lambda_407,
        NeverKeepLhsOnly,
        maglev_KnaMap_49a03<tuple_ValueNode_ptr_i32>,
        192,
    >;

pub type KnaMap_ValueNode_ptr_ValueNode_ptr_DestructivelyMergeWith_DefaultMergeFunc_a509_Lambda_694 =
    KnaMap_DestructivelyMergeWith_Lambda_694<
        *mut ValueNode,
        *mut ValueNode,
        8,
        DefaultMergeFunc,
        NeverKeepLhsOnly,
        maglev_KnaMap_0a1cf<*mut ValueNode, *mut ValueNode>,
        128,
    >;

pub type maglev_KnaMap_PropertyKey_959f_DestructivelyMergeWith_Lambda_ref_NeverKeepLhsOnly_Lambda_694_11bf5 =
    KnaMap_DestructivelyMergeWith_Lambda_694<
        PropertyKey,
        maglev_KnaMap_0a1cf<*mut ValueNode, *mut ValueNode>,
        8,
        *mut KnownNodeAspects_MergeForLoop_Lambda_350,
        NeverKeepLhsOnly,
        KnaMap_PropertyKey_959f,
        256,
    >;

pub type maglev_KnaMap_0f6e_DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_Lambda_694_4e87c =
    KnaMap_DestructivelyMergeWith_Lambda_694<
        tuple_ValueNode_ptr_i32,
        *mut ValueNode,
        8,
        KnownNodeAspects_MergeForLoop_Lambda_431,
        NeverKeepLhsOnly,
        maglev_KnaMap_49a03<tuple_ValueNode_ptr_i32>,
        192,
    >;

pub type maglev_KnaMap_PropertyKey_959f_DestructivelyMergeWith_Lambda_ref_NeverKeepLhsOnly_Lambda_694_0caf7 =
    KnaMap_DestructivelyMergeWith_Lambda_694<
        PropertyKey,
        maglev_KnaMap_0a1cf<*mut ValueNode, *mut ValueNode>,
        8,
        *mut KnownNodeAspects_Merge_Lambda_289,
        NeverKeepLhsOnly,
        KnaMap_PropertyKey_959f,
        256,
    >;

pub type KnaMap_ValueNode_ptr_ValueNode_ptr_DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_Lambda_694 =
    KnaMap_DestructivelyMergeWith_Lambda_694<
        *mut ValueNode,
        *mut ValueNode,
        8,
        KnownNodeAspects_MergeForLoop_Lambda_call_Lambda_353,
        NeverKeepLhsOnly,
        maglev_KnaMap_0a1cf<*mut ValueNode, *mut ValueNode>,
        128,
    >;

pub type KnaMap_ValueNode_ptr_NodeInfo_DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_Lambda_694 =
    KnaMap_DestructivelyMergeWith_Lambda_694<
        *mut ValueNode,
        NodeInfo,
        8,
        KnownNodeAspects_Merge_Lambda_261,
        NeverKeepLhsOnly,
        KnaMap_ValueNode_ptr_NodeInfo,
        576,
    >;

#[cfg(feature = "unittests")]
pub type KnaMap_i32_i32_4_DestructivelyMergeWith_Lambda_Lambda_Lambda_694 = KnaMap_DestructivelyMergeWith_Lambda_694<
    i32,
    i32,
    4,
    KnaMapTest_RunRandomizedDifferentialAgainstStdMap_Lambda_264<KnaMap_i32_i32_4>,
    KnaMapTest_RunRandomizedDifferentialAgainstStdMap_Lambda_268<KnaMap_i32_i32_4>,
    KnaMap_i32_i32_4,
    32,
>;

pub type KnaMap_u32_AvailableExpression_DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_Lambda_694 =
    KnaMap_DestructivelyMergeWith_Lambda_694<
        u32,
        KnownNodeAspects_AvailableExpression,
        8,
        KnownNodeAspects_Merge_Lambda_274,
        NeverKeepLhsOnly,
        maglev_KnaMap_4b547<u32, KnownNodeAspects_AvailableExpression>,
        192,
    >;

pub type KnaMap_PropertyKey_959f_DestructivelyMergeWith_Lambda_ref_Lambda_ref_Lambda_694 =
    KnaMap_DestructivelyMergeWith_Lambda_694<
        PropertyKey,
        maglev_KnaMap_0a1cf<*mut ValueNode, *mut ValueNode>,
        8,
        *mut KnownNodeAspects_MergeForLoop_Lambda_381,
        *mut KnownNodeAspects_MergeForLoop_Lambda_387,
        KnaMap_PropertyKey_959f,
        256,
    >;

#[cfg(feature = "unittests")]
pub type KnaMap_i32_i32_DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_Lambda_694 =
    KnaMap_DestructivelyMergeWith_Lambda_694<
        i32,
        i32,
        8,
        KnaMapTest_RunRandomizedDifferentialAgainstStdMap_Lambda_245<KnaMap_i32_i32>,
        NeverKeepLhsOnly,
        KnaMap_i32_i32,
        64,
    >;

pub type KnaMap_i32_i32_4_DestructivelyMergeWith_DefaultMergeFunc_0d9b_Lambda_694 =
    KnaMap_DestructivelyMergeWith_Lambda_694<i32, i32, 4, DefaultMergeFunc, NeverKeepLhsOnly, KnaMap_i32_i32_4, 32>;

#[cfg(feature = "unittests")]
pub type KnaMap_i32_KnaMap_i32_i32_4_4_DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_Lambda_694 =
    KnaMap_DestructivelyMergeWith_Lambda_694<
        i32,
        KnaMap_i32_i32_4,
        4,
        KnaMapTest_FindConstVsMutableAndSharedInnerMapDestructiveMerge_Test_TestBody_Lambda,
        NeverKeepLhsOnly,
        KnaMap_i32_KnaMap_i32_i32_4_4,
        128,
    >;

#[cfg(feature = "unittests")]
pub type maglev_KnaMap_u32_MockAvailableExpression_4_DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_Lambda_694_7a864 =
    KnaMap_DestructivelyMergeWith_Lambda_694<
        u32,
        MockAvailableExpression,
        4,
        KnaMapTest_DestructivelyMergeWithNodeInfoAndAvailableExpressionFlavors_Test_TestBody_Lambda_475,
        NeverKeepLhsOnly,
        maglev_KnaMap_a6f8b<u32, MockAvailableExpression>,
        48,
    >;

#[cfg(feature = "unittests")]
pub type KnaMap_i32_i32_4_DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_Lambda_694 =
    KnaMap_DestructivelyMergeWith_Lambda_694<
        i32,
        i32,
        4,
        KnaMapTest_RunRandomizedDifferentialAgainstStdMap_Lambda_245<KnaMap_i32_i32_4>,
        NeverKeepLhsOnly,
        KnaMap_i32_i32_4,
        32,
    >;

#[cfg(feature = "unittests")]
pub type maglev_KnaMap_i32_MockNodeInfo_4_DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_Lambda_694_8b0a1 =
    KnaMap_DestructivelyMergeWith_Lambda_694<
        i32,
        MockNodeInfo,
        4,
        KnaMapTest_DestructivelyMergeWithNodeInfoAndAvailableExpressionFlavors_Test_TestBody_Lambda_456,
        NeverKeepLhsOnly,
        maglev_KnaMap_a6f8b<i32, MockNodeInfo>,
        48,
    >;

impl<Key: Copy, Value: Copy, MergeFunc: Copy, KeepLhsOnlyFunc: Copy, const N: usize>
    KnaMap_DestructivelyMergeWith_Lambda_694<
        Key,
        Value,
        4,
        MergeFunc,
        KeepLhsOnlyFunc,
        maglev_KnaMap_a6f8b<Key, Value, N>,
        N,
    >
{
    #[inline]
    pub unsafe fn maglev_call_LeafNode_ptr_ref_const_37529(
        this: *const Self,
        l: *mut *mut KnaMap_LeafNode<Key, Value, 4, N>,
    ) {
        KnaMap_DestructivelyMergeWith_Lambda_662::<
            Key,
            Value,
            4,
            MergeFunc,
            KeepLhsOnlyFunc,
            maglev_KnaMap_a6f8b<Key, Value, N>,
            N,
        >::maglev_call_const_4c80d((*this).ensure_detached);
        if (**l).base.ref_count > 1 {
            *l = maglev_KnaMap_a6f8b::<Key, Value, N>::maglev_UnshareLeaf_LeafNode_ptr_63c31((*this).this_, *l);
        }
    }
}

impl<Key: Copy, Value: Copy, MergeFunc: Copy, KeepLhsOnlyFunc: Copy, const N: usize>
    KnaMap_DestructivelyMergeWith_Lambda_694<
        Key,
        Value,
        8,
        MergeFunc,
        KeepLhsOnlyFunc,
        maglev_KnaMap_4b547<Key, Value, N>,
        N,
    >
{
    #[inline]
    pub unsafe fn maglev_call_LeafNode_ptr_ref_const_25ce1(
        this: *const Self,
        l: *mut *mut KnaMap_LeafNode<Key, Value, 8, N>,
    ) {
        KnaMap_DestructivelyMergeWith_Lambda_662::<
            Key,
            Value,
            8,
            MergeFunc,
            KeepLhsOnlyFunc,
            maglev_KnaMap_4b547<Key, Value, N>,
            N,
        >::maglev_call_const_92365((*this).ensure_detached);
        if (**l).base.ref_count > 1 {
            *l = maglev_KnaMap_4b547::<Key, Value, N>::UnshareLeaf((*this).this_, *l);
        }
    }
}

impl<Key: Copy, MergeFunc: Copy>
    KnaMap_DestructivelyMergeWith_Lambda_694<
        Key,
        *mut ValueNode,
        8,
        MergeFunc,
        NeverKeepLhsOnly,
        maglev_KnaMap_49a03<Key>,
        192,
    >
{
    #[inline]
    pub unsafe fn maglev_call_LeafNode_ptr_ref_const_5ebe7(
        this: *const Self,
        l: *mut *mut KnaMap_LeafNode<Key, *mut ValueNode>,
    ) {
        KnaMap_DestructivelyMergeWith_Lambda_662::<
            Key,
            *mut ValueNode,
            8,
            MergeFunc,
            NeverKeepLhsOnly,
            maglev_KnaMap_49a03<Key>,
            192,
        >::maglev_call_const_96335((*this).ensure_detached);
        if (**l).base.ref_count > 1 {
            *l = maglev_KnaMap_49a03::<Key>::UnshareLeaf((*this).this_, *l);
        }
    }
}

impl<T: Copy, KeepLhsOnlyFunc: Copy>
    KnaMap_DestructivelyMergeWith_Lambda_694<
        PropertyKey,
        maglev_KnaMap_0a1cf<*mut ValueNode, *mut ValueNode>,
        8,
        *mut T,
        KeepLhsOnlyFunc,
        KnaMap_PropertyKey_959f,
        256,
    >
{
    #[inline]
    pub unsafe fn maglev_call_LeafNode_ptr_ref_const_6ca07(
        this: *const Self,
        l: *mut *mut KnaMap_PropertyKey_959f_LeafNode,
    ) {
        KnaMap_DestructivelyMergeWith_Lambda_662::<
            PropertyKey,
            maglev_KnaMap_0a1cf<*mut ValueNode, *mut ValueNode>,
            8,
            *mut T,
            KeepLhsOnlyFunc,
            KnaMap_PropertyKey_959f,
            256,
        >::maglev_call_const_e6959((*this).ensure_detached);
        if (**l).base.ref_count > 1 {
            *l = KnaMap_PropertyKey_959f::maglev_UnshareLeaf_LeafNode_ptr_ff59a((*this).this_, *l);
        }
    }
}

impl<Value: Copy, MergeFunc: Copy, KeepLhsOnlyFunc: Copy, const N: usize>
    KnaMap_DestructivelyMergeWith_Lambda_694<
        *mut ValueNode,
        Value,
        8,
        MergeFunc,
        KeepLhsOnlyFunc,
        maglev_KnaMap_0a1cf<*mut ValueNode, Value, N>,
        N,
    >
{
    #[inline]
    pub unsafe fn maglev_call_LeafNode_ptr_ref_const_8bcef(
        this: *const Self,
        l: *mut *mut KnaMap_LeafNode<*mut ValueNode, Value, 8, N>,
    ) {
        KnaMap_DestructivelyMergeWith_Lambda_662::<
            *mut ValueNode,
            Value,
            8,
            MergeFunc,
            KeepLhsOnlyFunc,
            maglev_KnaMap_0a1cf<*mut ValueNode, Value, N>,
            N,
        >::maglev_call_const_3a3d9((*this).ensure_detached);
        if (**l).base.ref_count > 1 {
            *l = maglev_KnaMap_0a1cf::<*mut ValueNode, Value, N>::maglev_UnshareLeaf_LeafNode_ptr_d10bd(
                (*this).this_,
                *l,
            );
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct KnaMap_TreeNodeBase<Key, Value, const kMaxKeys: usize = 8> {
    pub ref_count: u32,
    pub num_keys: u16,
    pub is_leaf: bool,
    pub _of: std::marker::PhantomData<(Key, Value)>,
}

pub type KnaMap_i32_i32_4_TreeNodeBase = KnaMap_TreeNodeBase<i32, i32, 4>;

#[cfg(feature = "unittests")]
pub type KnaMap_i32_MockNodeInfo_4_TreeNodeBase = KnaMap_TreeNodeBase<i32, MockNodeInfo, 4>;

pub type KnaMap_i32_KnaMap_i32_i32_4_4_TreeNodeBase = KnaMap_TreeNodeBase<i32, KnaMap_i32_i32_4, 4>;

pub type KnaMap_58f6_TreeNodeBase = KnaMap_TreeNodeBase<pair<*mut ValueNode, *mut ValueNode>, *mut ValueNode>;

#[cfg(feature = "unittests")]
pub type KnaMap_u32_MockAvailableExpression_4_TreeNodeBase = KnaMap_TreeNodeBase<u32, MockAvailableExpression, 4>;

pub type KnaMap_PropertyKey_959f_TreeNodeBase =
    KnaMap_TreeNodeBase<PropertyKey, maglev_KnaMap_0a1cf<*mut ValueNode, *mut ValueNode>>;

#[repr(C, align(8))]
#[derive(Clone, Copy)]
pub struct KnaMap_LeafNode<Key, Value, const kMaxKeys: usize = 8, const N: usize = 192> {
    pub base: KnaMap_TreeNodeBase<Key, Value, kMaxKeys>,
    pub storage: [i8; N],
    pub _of: std::marker::PhantomData<(Key, Value)>,
}

impl<Key: Copy, Value: Copy, const kMaxKeys: usize, const N: usize> KnaMap_LeafNode<Key, Value, kMaxKeys, N> {
    #[inline(always)]
    pub unsafe fn next_free(&self) -> *mut *mut KnaMap_LeafNode<Key, Value, kMaxKeys, N> {
        (&raw const *self as *mut u8).add(8) as *mut *mut KnaMap_LeafNode<Key, Value, kMaxKeys, N>
    }
}

pub type KnaMap_i32_i32_4_LeafNode = KnaMap_LeafNode<i32, i32, 4, 32>;

pub type KnaMap_i32_i32_LeafNode = KnaMap_LeafNode<i32, i32, 8, 64>;

#[cfg(feature = "unittests")]
pub type KnaMap_i32_MockNodeInfo_4_LeafNode = KnaMap_LeafNode<i32, MockNodeInfo, 4, 48>;

pub type KnaMap_i32_KnaMap_i32_i32_4_4_LeafNode = KnaMap_LeafNode<i32, KnaMap_i32_i32_4, 4, 128>;

pub type KnaMap_58f6_LeafNode = KnaMap_LeafNode<pair<*mut ValueNode, *mut ValueNode>, *mut ValueNode>;

#[cfg(feature = "unittests")]
pub type KnaMap_u32_MockAvailableExpression_4_LeafNode = KnaMap_LeafNode<u32, MockAvailableExpression, 4, 48>;

pub type KnaMap_PropertyKey_959f_LeafNode =
    KnaMap_LeafNode<PropertyKey, maglev_KnaMap_0a1cf<*mut ValueNode, *mut ValueNode>, 8, 256>;

pub type KnaMap_ValueNode_ptr_NodeInfo_LeafNode = KnaMap_LeafNode<*mut ValueNode, NodeInfo, 8, 576>;

pub type KnaMap_ValueNode_ptr_ValueNode_ptr_LeafNode = KnaMap_LeafNode<*mut ValueNode, *mut ValueNode, 8, 128>;

impl<Key: Copy, Value: Copy, const kMaxKeys: usize, const N: usize> KnaMap_LeafNode<Key, Value, kMaxKeys, N> {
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
pub struct maglev_KnaMap_InternalNode_a30cf<Key, Value> {
    pub base: KnaMap_TreeNodeBase<Key, Value, 4>,
    pub key_storage: [i8; 16],
    pub children: [*mut KnaMap_TreeNodeBase<Key, Value, 4>; 5],
    pub _of: std::marker::PhantomData<(Key, Value)>,
}

impl<Key: Copy, Value: Copy> maglev_KnaMap_InternalNode_a30cf<Key, Value> {
    #[inline(always)]
    pub unsafe fn next_free(&self) -> *mut *mut maglev_KnaMap_InternalNode_a30cf<Key, Value> {
        (&raw const *self as *mut u8).add(24) as *mut *mut maglev_KnaMap_InternalNode_a30cf<Key, Value>
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct maglev_KnaMap_InternalNode_aa5d7<Key, Value> {
    pub base: KnaMap_TreeNodeBase<Key, Value>,
    pub key_storage: [i8; 32],
    pub children: [*mut KnaMap_TreeNodeBase<Key, Value>; 9],
    pub _of: std::marker::PhantomData<(Key, Value)>,
}

impl<Key: Copy, Value: Copy> maglev_KnaMap_InternalNode_aa5d7<Key, Value> {
    #[inline(always)]
    pub unsafe fn next_free(&self) -> *mut *mut maglev_KnaMap_InternalNode_aa5d7<Key, Value> {
        (&raw const *self as *mut u8).add(40) as *mut *mut maglev_KnaMap_InternalNode_aa5d7<Key, Value>
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct maglev_KnaMap_InternalNode_b717b<Key> {
    pub base: KnaMap_TreeNodeBase<Key, *mut ValueNode>,
    pub key_storage: [i8; 128],
    pub children: [*mut KnaMap_TreeNodeBase<Key, *mut ValueNode>; 9],
    pub _of: std::marker::PhantomData<Key>,
}

impl<Key: Copy> maglev_KnaMap_InternalNode_b717b<Key> {
    #[inline(always)]
    pub unsafe fn next_free(&self) -> *mut *mut maglev_KnaMap_InternalNode_b717b<Key> {
        (&raw const *self as *mut u8).add(136) as *mut *mut maglev_KnaMap_InternalNode_b717b<Key>
    }
}

pub type KnaMap_58f6_InternalNode = maglev_KnaMap_InternalNode_b717b<pair<*mut ValueNode, *mut ValueNode>>;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct maglev_KnaMap_InternalNode_12389<Key, Value> {
    pub base: KnaMap_TreeNodeBase<Key, Value>,
    pub key_storage: [i8; 64],
    pub children: [*mut KnaMap_TreeNodeBase<Key, Value>; 9],
    pub _of: std::marker::PhantomData<(Key, Value)>,
}

impl<Key: Copy, Value: Copy> maglev_KnaMap_InternalNode_12389<Key, Value> {
    #[inline(always)]
    pub unsafe fn next_free(&self) -> *mut *mut maglev_KnaMap_InternalNode_12389<Key, Value> {
        (&raw const *self as *mut u8).add(72) as *mut *mut maglev_KnaMap_InternalNode_12389<Key, Value>
    }
}

pub type KnaMap_PropertyKey_959f_InternalNode =
    maglev_KnaMap_InternalNode_12389<PropertyKey, maglev_KnaMap_0a1cf<*mut ValueNode, *mut ValueNode>>;

impl<Key: Copy, Value: Copy> maglev_KnaMap_InternalNode_a30cf<Key, Value> {
    #[inline]
    pub unsafe fn keys(this: *mut Self) -> *mut Key { launder::<*mut Key>(&raw mut (*this).key_storage as *mut Key) }

    #[inline]
    pub unsafe fn keys_const(this: *const Self) -> *const Key {
        launder::<*const Key>(&raw const (*this).key_storage as *const Key)
    }
}

impl<Key: Copy, Value: Copy> maglev_KnaMap_InternalNode_aa5d7<Key, Value> {
    #[inline]
    pub unsafe fn keys(this: *mut Self) -> *mut Key { launder::<*mut Key>(&raw mut (*this).key_storage as *mut Key) }

    #[inline]
    pub unsafe fn keys_const(this: *const Self) -> *const Key {
        launder::<*const Key>(&raw const (*this).key_storage as *const Key)
    }
}

impl<Key: Copy> maglev_KnaMap_InternalNode_b717b<Key> {
    #[inline]
    pub unsafe fn keys(this: *mut Self) -> *mut Key { launder::<*mut Key>(&raw mut (*this).key_storage as *mut Key) }

    #[inline]
    pub unsafe fn keys_const(this: *const Self) -> *const Key {
        launder::<*const Key>(&raw const (*this).key_storage as *const Key)
    }
}

impl<Key: Copy, Value: Copy> maglev_KnaMap_InternalNode_12389<Key, Value> {
    #[inline]
    pub unsafe fn keys(this: *mut Self) -> *mut Key { launder::<*mut Key>(&raw mut (*this).key_storage as *mut Key) }

    #[inline]
    pub unsafe fn keys_const(this: *const Self) -> *const Key {
        launder::<*const Key>(&raw const (*this).key_storage as *const Key)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct KnaMap_PathEntry<Key, Value, const kMaxKeys: usize, T> {
    pub parent: *mut T,
    pub child_idx: u16,
    pub _of: std::marker::PhantomData<(Key, Value)>,
}

pub type KnaMap_i32_i32_4_PathEntry = KnaMap_PathEntry<i32, i32, 4, maglev_KnaMap_InternalNode_a30cf<i32, i32>>;

pub type KnaMap_i32_i32_PathEntry = KnaMap_PathEntry<i32, i32, 8, maglev_KnaMap_InternalNode_aa5d7<i32, i32>>;

#[cfg(feature = "unittests")]
pub type KnaMap_i32_MockNodeInfo_4_PathEntry =
    KnaMap_PathEntry<i32, MockNodeInfo, 4, maglev_KnaMap_InternalNode_a30cf<i32, MockNodeInfo>>;

pub type KnaMap_i32_KnaMap_i32_i32_4_4_PathEntry =
    KnaMap_PathEntry<i32, KnaMap_i32_i32_4, 4, maglev_KnaMap_InternalNode_a30cf<i32, KnaMap_i32_i32_4>>;

pub type KnaMap_58f6_PathEntry =
    KnaMap_PathEntry<pair<*mut ValueNode, *mut ValueNode>, *mut ValueNode, 8, KnaMap_58f6_InternalNode>;

pub type KnaMap_0f6e_PathEntry = KnaMap_PathEntry<
    tuple_ValueNode_ptr_i32,
    *mut ValueNode,
    8,
    maglev_KnaMap_InternalNode_b717b<tuple_ValueNode_ptr_i32>,
>;

#[cfg(feature = "unittests")]
pub type KnaMap_u32_MockAvailableExpression_4_PathEntry =
    KnaMap_PathEntry<u32, MockAvailableExpression, 4, maglev_KnaMap_InternalNode_a30cf<u32, MockAvailableExpression>>;

pub type KnaMap_u32_AvailableExpression_PathEntry = KnaMap_PathEntry<
    u32,
    KnownNodeAspects_AvailableExpression,
    8,
    maglev_KnaMap_InternalNode_aa5d7<u32, KnownNodeAspects_AvailableExpression>,
>;

pub type KnaMap_PropertyKey_959f_PathEntry = KnaMap_PathEntry<
    PropertyKey,
    maglev_KnaMap_0a1cf<*mut ValueNode, *mut ValueNode>,
    8,
    KnaMap_PropertyKey_959f_InternalNode,
>;

pub type KnaMap_ValueNode_ptr_NodeInfo_PathEntry =
    KnaMap_PathEntry<*mut ValueNode, NodeInfo, 8, maglev_KnaMap_InternalNode_12389<*mut ValueNode, NodeInfo>>;

pub type KnaMap_ValueNode_ptr_ValueNode_ptr_PathEntry = KnaMap_PathEntry<
    *mut ValueNode,
    *mut ValueNode,
    8,
    maglev_KnaMap_InternalNode_12389<*mut ValueNode, *mut ValueNode>,
>;

impl KnaMap_i32_i32_4 {
    #[inline]
    pub unsafe fn CanSkipSharedRange<Iter: Copy, T: Copy, const kIsDefaultMerge: bool>(
        first: Iter,
        last: Iter,
        merge: T,
    ) -> bool {
        kIsDefaultMerge
    }
}

impl KnaMap_i32_i32 {
    #[inline]
    pub unsafe fn CanSkipSharedRange<Iter: Copy, MergeFunc: Copy>(
        first: Iter,
        last: Iter,
        merge: *mut MergeFunc,
    ) -> bool {
        false
    }
}

impl KnaMap_PropertyKey_959f {
    #[inline]
    pub unsafe fn CanSkipSharedRange_pair_PropertyKey_809d_ptr<MergeFunc: Copy>(
        first: *mut pair_PropertyKey_809d,
        last: *mut pair_PropertyKey_809d,
        merge: *mut MergeFunc,
    ) -> bool {
        // `LoadedPropertyMap` (`KnaMap<PropertyKey, PropertyObjectMap>`) retains
        // an entry only if its merged inner map is non-empty, while
        // `ClearLoadedPropertiesForKey` clears an inner map in place without
        // erasing the outer entry. Only skip the merge if every inner map is
        // non-empty.
        let mut it = first;
        while it != last {
            if <maglev_KnaMap_0a1cf<*mut ValueNode, *mut ValueNode>>::empty(&raw const (*it).second) {
                return false;
            }
            it = it.add(1);
        }
        true
    }

    #[inline]
    pub unsafe fn CanSkipSharedRange_const_iterator<MergeFunc: Copy>(
        first: KnaMap_PropertyKey_959f_const_iterator,
        last: KnaMap_PropertyKey_959f_const_iterator,
        merge: *mut MergeFunc,
    ) -> bool {
        // `LoadedPropertyMap` (`KnaMap<PropertyKey, PropertyObjectMap>`) retains
        // an entry only if its merged inner map is non-empty, while
        // `ClearLoadedPropertiesForKey` clears an inner map in place without
        // erasing the outer entry. Only skip the merge if every inner map is
        // non-empty.
        let mut it = first;
        while KnaMap_PropertyKey_959f_const_iterator::op_ne(&raw const it, &raw const last) {
            if <maglev_KnaMap_0a1cf<*mut ValueNode, *mut ValueNode>>::empty(
                &raw const (*KnaMap_PropertyKey_959f_const_iterator::op_arrow(&raw const it)).second,
            ) {
                return false;
            }
            KnaMap_PropertyKey_959f_const_iterator::maglev_op_inc_c8a69(&raw mut it);
        }
        true
    }
}
