// Copyright 2026 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/maglev/maglev-kna-map.h

use crate::lib::__compare::ordering::{_CmpUnspecifiedParam, __Cr_op_lt_strong_ordering__CmpUnspecifiedParam_a8185};
use crate::lib::__utility::piecewise_construct::piecewise_construct;
use crate::lib::tuple::forward_as_tuple;
use crate::src::base::logging::{CmpLTImpl_usize_usize, V8_Fatal};
use crate::src::base::small_vector::{
    base_SmallVector_LeafNode_ptr_64_007d7, base_SmallVector_LeafNode_ptr_64_7b5b8,
    base_SmallVector_LeafNode_ptr_64_7c312, base_SmallVector_LeafNode_ptr_64_b908c,
    base_SmallVector_LeafNode_ptr_64_c9620, base_SmallVector_LeafNode_ptr_64_f7774,
    base_SmallVector_TreeNodeBase_ptr_64_02e35, base_SmallVector_TreeNodeBase_ptr_64_24358,
    base_SmallVector_TreeNodeBase_ptr_64_3a761, base_SmallVector_TreeNodeBase_ptr_64_d5c1a,
    base_SmallVector_TreeNodeBase_ptr_64_f7c3b, base_SmallVector_TreeNodeBase_ptr_64_fd2e3,
};
use crate::src::copies::lib::__new::launder::{
    launder_01e1, launder_08ea, launder_1723, launder_3b3a, launder_3cf4, launder_64c0, launder_PropertyKey,
    launder_ValueNode_ptr, launder_a640, launder_const_PropertyKey, launder_const_ValueNode_ptr,
    launder_const_tuple_ValueNode_ptr_i32, launder_const_u32, launder_d40f, launder_ec80,
    launder_pair_ValueNode_ptr_NodeInfo, launder_pair_ValueNode_ptr_ValueNode_ptr,
    launder_pair_u32_AvailableExpression, launder_tuple_ValueNode_ptr_i32, launder_u32,
};
use crate::src::copies::lib::__utility::pair::{
    __Cr_get_0_iterator_bool_pair_iterator_bool_ref_610_37af8,
    __Cr_get_0_iterator_bool_pair_iterator_bool_ref_610_48814,
    __Cr_get_0_iterator_bool_pair_iterator_bool_ref_610_6843c,
    __Cr_get_0_iterator_bool_pair_iterator_bool_ref_610_db14d,
    __Cr_get_1_iterator_bool_pair_iterator_bool_ref_610_3c639,
    __Cr_get_1_iterator_bool_pair_iterator_bool_ref_610_ce043,
    __Cr_get_1_iterator_bool_pair_iterator_bool_ref_610_d039b,
    __Cr_get_1_iterator_bool_pair_iterator_bool_ref_610_d50e9, __Cr_pair_0767_40767, __Cr_pair_iterator_bool_10706,
    __Cr_pair_iterator_bool_5d894, __Cr_pair_iterator_bool_7aaf2, __Cr_pair_iterator_bool_b211a,
    __Cr_pair_iterator_bool_b3e76, __Cr_pair_iterator_bool_b99f2, get_0_0fd1, get_0_691c, get_0_784e, get_0_84f2,
    get_0_ValueNode_ptr_NodeInfo, get_0_ValueNode_ptr_ValueNode_ptr, get_0_cbd8, get_0_df97, get_0_f38a, get_0_f87c,
    get_1_072d, get_1_7d92, get_1_83ed, get_1_ValueNode_ptr_NodeInfo, get_1_ValueNode_ptr_ValueNode_ptr, get_1_a003,
    get_1_a4e3, get_1_a918, get_1_ab15, get_1_f256, op_cmp_ValueNode_ptr_1701, op_eq_ValueNode_ptr_daa7, pair_5aab,
    pair_673a, pair_69e9, pair_7781, pair_7a99, pair_PropertyKey_809d, pair_ValueNode_ptr_NodeInfo,
    pair_ValueNode_ptr_ValueNode_ptr, pair_d4c6, pair_e707, pair_u32_AvailableExpression,
};
use crate::src::copies::lib::tuple::{
    __Cr_forward_as_tuple_ValueNode_ptr_ref_ValueNode_ptr_ref_1154_1ec5b,
    __Cr_forward_as_tuple_ValueNode_ptr_ref_ValueNode_ptr_ref_1154_2f3de, forward_as_tuple_AvailableExpression,
    forward_as_tuple_AvailableExpression_ref, forward_as_tuple_LoadFixedArrayElement_ptr_ref,
    forward_as_tuple_NodeInfo_ref, forward_as_tuple_Pool_ptr, forward_as_tuple_PropertyKey_ref, forward_as_tuple_a645,
    forward_as_tuple_tuple_ValueNode_ptr_i32_ref, forward_as_tuple_u32_ref, op_cmp_ValueNode_ptr_3f89,
    op_eq_ValueNode_ptr_51f4, tuple_ValueNode_ptr_i32,
};
use crate::src::flags::flags::v8_flags;
use crate::src::maglev::maglev_ir::{LoadFixedArrayElement, PropertyKey, ValueNode};
use crate::src::maglev::maglev_known_node_aspects::{
    KnownNodeAspects_AvailableExpression, KnownNodeAspects_ClearAliasedContextSlotsFor_Lambda,
    KnownNodeAspects_ClearUnstableNodeAspectsForElementsTransition_Lambda_700,
    KnownNodeAspects_IsCompatibleWithLoopHeader_Lambda, KnownNodeAspects_MergeForLoop_Lambda_329,
    KnownNodeAspects_MergeForLoop_Lambda_350, KnownNodeAspects_MergeForLoop_Lambda_371,
    KnownNodeAspects_MergeForLoop_Lambda_375, KnownNodeAspects_MergeForLoop_Lambda_381,
    KnownNodeAspects_MergeForLoop_Lambda_387, KnownNodeAspects_MergeForLoop_Lambda_407,
    KnownNodeAspects_MergeForLoop_Lambda_431, KnownNodeAspects_MergeForLoop_Lambda_call_Lambda_353,
    KnownNodeAspects_MergeForLoop_Lambda_call_Lambda_390, KnownNodeAspects_Merge_Lambda_261,
    KnownNodeAspects_Merge_Lambda_274, KnownNodeAspects_Merge_Lambda_289, KnownNodeAspects_OnSideEffect_Lambda,
    KnownNodeAspects_RemapLoopHeaderPhis_Lambda, KnownNodeAspects_RemapPropertyAndContextNodes_0_Lambda_ref_Lambda_452,
    KnownNodeAspects_RemapPropertyAndContextNodes_0_Lambda_ref_Lambda_call_Lambda_443,
    KnownNodeAspects_RemapPropertyAndContextNodes_0_Lambda_ref_Lambda_call_Lambda_460,
    KnownNodeAspects_RemapPropertyAndContextNodes_1_Lambda_ref_Lambda_438,
    KnownNodeAspects_RemapPropertyAndContextNodes_1_Lambda_ref_Lambda_452,
    KnownNodeAspects_RemapPropertyAndContextNodes_1_Lambda_ref_Lambda_call_Lambda_443,
    KnownNodeAspects_RemapPropertyAndContextNodes_1_Lambda_ref_Lambda_call_Lambda_460,
    KnownNodeAspects_RemoveBackedgeNodesIf_Lambda_552, KnownNodeAspects_RemoveBackedgeNodesIf_Lambda_call_Lambda_541,
    KnownNodeAspects_RemoveBackedgeNodesIf_Lambda_call_Lambda_558,
    KnownNodeAspects_RemoveBackedgeNodesIf_Lambda_call_Lambda_call_Lambda,
    KnownNodeAspects_UnwrapIdentitiesAndPhisInKeys_Lambda_470,
    KnownNodeAspects_UnwrapIdentitiesAndPhisInKeys_Lambda_479, KnownNodeAspects_ctor_Lambda_773,
    KnownNodeAspects_ctor_Lambda_790, KnownNodeAspects_ctor_Lambda_call_Lambda, MaybeEmptyAspectIncludes_4200_Lambda,
    MaybeNullAspectIncludes_20ac_Lambda, NodeInfo, maglev_KnownNodeAspects_MarkMapsStaleIfAny_Lambda_Lambda_460_2e7e6,
    maglev_KnownNodeAspects_MarkMapsStaleIfAny_Lambda_Lambda_460_760fc,
};
use crate::src::zone::zone::Zone;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DefaultMergeFunc {
    pub _empty: u8,
}

impl DefaultMergeFunc {
    #[inline]
    pub unsafe fn call_8b20(
        self,
        p1: *const pair_ValueNode_ptr_ValueNode_ptr,
        lhs: *mut ValueNode,
        rhs: *mut ValueNode,
    ) -> bool {
        lhs == rhs
    }

    #[inline]
    pub unsafe fn call_0a27(
        self,
        p1: *const tuple_ValueNode_ptr_i32,
        lhs: *mut ValueNode,
        rhs: *mut ValueNode,
    ) -> bool {
        lhs == rhs
    }

    #[inline]
    pub unsafe fn call_ValueNode_ptr_ValueNode_ptr(
        self,
        p1: *const *mut ValueNode,
        lhs: *mut ValueNode,
        rhs: *mut ValueNode,
    ) -> bool {
        lhs == rhs
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NeverKeepLhsOnly {
    pub _empty: u8,
}

impl NeverKeepLhsOnly {
    #[inline]
    pub unsafe fn call_e953(self, p1: *const pair_ValueNode_ptr_ValueNode_ptr, p2: *mut *mut ValueNode) -> bool {
        false
    }

    #[inline]
    pub unsafe fn call_65b6(self, p1: *const tuple_ValueNode_ptr_i32, p2: *mut *mut ValueNode) -> bool { false }

    #[inline]
    pub unsafe fn call_u32_AvailableExpression(
        self,
        p1: *const u32,
        p2: *mut KnownNodeAspects_AvailableExpression,
    ) -> bool {
        false
    }

    #[inline]
    pub unsafe fn call_PropertyKey_3f9c(
        self,
        p1: *const PropertyKey,
        p2: *mut KnaMap_ValueNode_ptr_ValueNode_ptr,
    ) -> bool {
        false
    }

    #[inline]
    pub unsafe fn call_ValueNode_ptr_NodeInfo(self, p1: *const *mut ValueNode, p2: *mut NodeInfo) -> bool { false }

    #[inline]
    pub unsafe fn call_ValueNode_ptr_ValueNode_ptr(self, p1: *const *mut ValueNode, p2: *mut *mut ValueNode) -> bool {
        false
    }
}

// A Copy-on-Write (CoW) B+Tree map backed by a Zone-allocated freelist pool.
//
// Values live exclusively in LeafNodes (up to kMaxKeys sorted key-value pairs
// per leaf); InternalNodes hold only separator keys and child pointers. Cloning
// a map is O(1) (increments root_->ref_count). Mutations unshare only the
// root-to-leaf path on demand, and nodes whose ref_count drops to 0 are
// recycled via Pool's intrusive freelists.
//
// Pointer / reference invalidation contract:
// - Raw pointers and references to entries (`Value&` from `operator[]`, or
//   `iterator` from `find()`/`try_emplace()`/`emplace()`/`insert()`) are
//   invalidated by any subsequent insertion, erasure, merge, or copy
//   construction/assignment (`Clone`) of the map, which may shift entries
//   within a leaf, split/coalesce leaves, or unshare a leaf into a new node.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct KnaMap_58f6 {
    pub root_: *mut KnaMap_58f6_TreeNodeBase,
    pub pool_: *mut KnaMap_58f6_Pool,
    pub size_: u32,
}

impl rt::Destroy for KnaMap_58f6 {
    #[inline(always)]
    unsafe fn destroy(this: *mut KnaMap_58f6) { KnaMap_58f6::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct KnaMap_0f6e {
    pub root_: *mut KnaMap_0f6e_TreeNodeBase,
    pub pool_: *mut KnaMap_0f6e_Pool,
    pub size_: u32,
}

impl rt::Destroy for KnaMap_0f6e {
    #[inline(always)]
    unsafe fn destroy(this: *mut KnaMap_0f6e) { KnaMap_0f6e::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct KnaMap_u32_AvailableExpression {
    pub root_: *mut KnaMap_u32_AvailableExpression_TreeNodeBase,
    pub pool_: *mut KnaMap_u32_AvailableExpression_Pool,
    pub size_: u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct KnaMap_PropertyKey_959f {
    pub root_: *mut KnaMap_PropertyKey_959f_TreeNodeBase,
    pub pool_: *mut KnaMap_PropertyKey_959f_Pool,
    pub size_: u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct KnaMap_ValueNode_ptr_NodeInfo {
    pub root_: *mut KnaMap_ValueNode_ptr_NodeInfo_TreeNodeBase,
    pub pool_: *mut KnaMap_ValueNode_ptr_NodeInfo_Pool,
    pub size_: u32,
}

impl rt::Destroy for KnaMap_ValueNode_ptr_NodeInfo {
    #[inline(always)]
    unsafe fn destroy(this: *mut KnaMap_ValueNode_ptr_NodeInfo) { KnaMap_ValueNode_ptr_NodeInfo::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct KnaMap_ValueNode_ptr_ValueNode_ptr {
    pub root_: *mut KnaMap_ValueNode_ptr_ValueNode_ptr_TreeNodeBase,
    pub pool_: *mut KnaMap_ValueNode_ptr_ValueNode_ptr_Pool,
    pub size_: u32,
}

impl rt::Destroy for KnaMap_ValueNode_ptr_ValueNode_ptr {
    #[inline(always)]
    unsafe fn destroy(this: *mut KnaMap_ValueNode_ptr_ValueNode_ptr) { KnaMap_ValueNode_ptr_ValueNode_ptr::dtor(this) }
}

impl KnaMap_58f6 {
    pub const kMinKeys: usize = 8 / 2;
}

impl KnaMap_0f6e {
    pub const kMinKeys: usize = 8 / 2;
}

impl KnaMap_u32_AvailableExpression {
    pub const kMinKeys: usize = 8 / 2;
}

impl KnaMap_PropertyKey_959f {
    pub const kMinKeys: usize = 8 / 2;
}

impl KnaMap_ValueNode_ptr_NodeInfo {
    pub const kMinKeys: usize = 8 / 2;
}

impl KnaMap_ValueNode_ptr_ValueNode_ptr {
    pub const kMinKeys: usize = 8 / 2;
}

impl KnaMap_58f6 {
    pub const kMaxChildren: usize = 8 + 1;
}

impl KnaMap_0f6e {
    pub const kMaxChildren: usize = 8 + 1;
}

impl KnaMap_u32_AvailableExpression {
    pub const kMaxChildren: usize = 8 + 1;
}

impl KnaMap_PropertyKey_959f {
    pub const kMaxChildren: usize = 8 + 1;
}

impl KnaMap_ValueNode_ptr_NodeInfo {
    pub const kMaxChildren: usize = 8 + 1;
}

impl KnaMap_ValueNode_ptr_ValueNode_ptr {
    pub const kMaxChildren: usize = 8 + 1;
}

impl KnaMap_58f6 {
    // With kMinKeys >= 2 (minimum internal branching factor >= 3, or 5 for
    // kMaxKeys = 8), depth 12 supports > 4 * 5^12 (> 9e8) entries, far exceeding
    // any Maglev compilation unit.
    pub const kMaxDepth: usize = 12;
}

impl KnaMap_0f6e {
    pub const kMaxDepth: usize = 12;
}

impl KnaMap_u32_AvailableExpression {
    pub const kMaxDepth: usize = 12;
}

impl KnaMap_PropertyKey_959f {
    pub const kMaxDepth: usize = 12;
}

impl KnaMap_ValueNode_ptr_NodeInfo {
    pub const kMaxDepth: usize = 12;
}

impl KnaMap_ValueNode_ptr_ValueNode_ptr {
    pub const kMaxDepth: usize = 12;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct KnaMap_58f6_Pool {
    pub zone: *mut Zone,
    pub free_leaves: *mut KnaMap_58f6_LeafNode,
    pub free_internals: *mut KnaMap_58f6_InternalNode,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct KnaMap_0f6e_Pool {
    pub zone: *mut Zone,
    pub free_leaves: *mut KnaMap_0f6e_LeafNode,
    pub free_internals: *mut KnaMap_0f6e_InternalNode,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct KnaMap_u32_AvailableExpression_Pool {
    pub zone: *mut Zone,
    pub free_leaves: *mut KnaMap_u32_AvailableExpression_LeafNode,
    pub free_internals: *mut KnaMap_u32_AvailableExpression_InternalNode,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct KnaMap_PropertyKey_959f_Pool {
    pub zone: *mut Zone,
    pub free_leaves: *mut KnaMap_PropertyKey_959f_LeafNode,
    pub free_internals: *mut KnaMap_PropertyKey_959f_InternalNode,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct KnaMap_ValueNode_ptr_NodeInfo_Pool {
    pub zone: *mut Zone,
    pub free_leaves: *mut KnaMap_ValueNode_ptr_NodeInfo_LeafNode,
    pub free_internals: *mut KnaMap_ValueNode_ptr_NodeInfo_InternalNode,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct KnaMap_ValueNode_ptr_ValueNode_ptr_Pool {
    pub zone: *mut Zone,
    pub free_leaves: *mut KnaMap_ValueNode_ptr_ValueNode_ptr_LeafNode,
    pub free_internals: *mut KnaMap_ValueNode_ptr_ValueNode_ptr_InternalNode,
}

impl KnaMap_58f6_Pool {
    #[inline]
    pub unsafe fn new(z: *mut Zone) -> Self {
        Self {
            zone: z,
            free_leaves: std::ptr::null_mut::<KnaMap_58f6_LeafNode>(),
            free_internals: std::ptr::null_mut::<KnaMap_58f6_InternalNode>(),
        }
    }
}

impl KnaMap_0f6e_Pool {
    #[inline]
    pub unsafe fn new(z: *mut Zone) -> Self {
        Self {
            zone: z,
            free_leaves: std::ptr::null_mut::<KnaMap_0f6e_LeafNode>(),
            free_internals: std::ptr::null_mut::<KnaMap_0f6e_InternalNode>(),
        }
    }
}

impl KnaMap_u32_AvailableExpression_Pool {
    #[inline]
    pub unsafe fn new(z: *mut Zone) -> Self {
        Self {
            zone: z,
            free_leaves: std::ptr::null_mut::<KnaMap_u32_AvailableExpression_LeafNode>(),
            free_internals: std::ptr::null_mut::<KnaMap_u32_AvailableExpression_InternalNode>(),
        }
    }
}

impl KnaMap_PropertyKey_959f_Pool {
    #[inline]
    pub unsafe fn new(z: *mut Zone) -> Self {
        Self {
            zone: z,
            free_leaves: std::ptr::null_mut::<KnaMap_PropertyKey_959f_LeafNode>(),
            free_internals: std::ptr::null_mut::<KnaMap_PropertyKey_959f_InternalNode>(),
        }
    }
}

impl KnaMap_ValueNode_ptr_NodeInfo_Pool {
    #[inline]
    pub unsafe fn new(z: *mut Zone) -> Self {
        Self {
            zone: z,
            free_leaves: std::ptr::null_mut::<KnaMap_ValueNode_ptr_NodeInfo_LeafNode>(),
            free_internals: std::ptr::null_mut::<KnaMap_ValueNode_ptr_NodeInfo_InternalNode>(),
        }
    }
}

impl KnaMap_ValueNode_ptr_ValueNode_ptr_Pool {
    #[inline]
    pub unsafe fn new(z: *mut Zone) -> Self {
        Self {
            zone: z,
            free_leaves: std::ptr::null_mut::<KnaMap_ValueNode_ptr_ValueNode_ptr_LeafNode>(),
            free_internals: std::ptr::null_mut::<KnaMap_ValueNode_ptr_ValueNode_ptr_InternalNode>(),
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct KnaMap_58f6_const_iterator {
    pub leaf_: *const KnaMap_58f6_LeafNode,
    pub idx_: u16,
    pub depth_: u16,
    pub stack_: [KnaMap_58f6_const_iterator_StackEntry; 12],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct KnaMap_0f6e_const_iterator {
    pub leaf_: *const KnaMap_0f6e_LeafNode,
    pub idx_: u16,
    pub depth_: u16,
    pub stack_: [KnaMap_0f6e_const_iterator_StackEntry; 12],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct KnaMap_u32_AvailableExpression_const_iterator {
    pub leaf_: *const KnaMap_u32_AvailableExpression_LeafNode,
    pub idx_: u16,
    pub depth_: u16,
    pub stack_: [KnaMap_u32_AvailableExpression_const_iterator_StackEntry; 12],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct KnaMap_PropertyKey_959f_const_iterator {
    pub leaf_: *const KnaMap_PropertyKey_959f_LeafNode,
    pub idx_: u16,
    pub depth_: u16,
    pub stack_: [KnaMap_PropertyKey_959f_const_iterator_StackEntry; 12],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct KnaMap_ValueNode_ptr_NodeInfo_const_iterator {
    pub leaf_: *const KnaMap_ValueNode_ptr_NodeInfo_LeafNode,
    pub idx_: u16,
    pub depth_: u16,
    pub stack_: [KnaMap_ValueNode_ptr_NodeInfo_const_iterator_StackEntry; 12],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct KnaMap_ValueNode_ptr_ValueNode_ptr_const_iterator {
    pub leaf_: *const KnaMap_ValueNode_ptr_ValueNode_ptr_LeafNode,
    pub idx_: u16,
    pub depth_: u16,
    pub stack_: [KnaMap_ValueNode_ptr_ValueNode_ptr_const_iterator_StackEntry; 12],
}

impl KnaMap_58f6_const_iterator {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        (*this).leaf_ = std::ptr::null::<KnaMap_58f6_LeafNode>();
        (*this).idx_ = 0;
        (*this).depth_ = 0;
    }
}

impl KnaMap_0f6e_const_iterator {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        (*this).leaf_ = std::ptr::null::<KnaMap_0f6e_LeafNode>();
        (*this).idx_ = 0;
        (*this).depth_ = 0;
    }
}

impl KnaMap_u32_AvailableExpression_const_iterator {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        (*this).leaf_ = std::ptr::null::<KnaMap_u32_AvailableExpression_LeafNode>();
        (*this).idx_ = 0;
        (*this).depth_ = 0;
    }
}

impl KnaMap_PropertyKey_959f_const_iterator {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        (*this).leaf_ = std::ptr::null::<KnaMap_PropertyKey_959f_LeafNode>();
        (*this).idx_ = 0;
        (*this).depth_ = 0;
    }
}

impl KnaMap_ValueNode_ptr_NodeInfo_const_iterator {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        (*this).leaf_ = std::ptr::null::<KnaMap_ValueNode_ptr_NodeInfo_LeafNode>();
        (*this).idx_ = 0;
        (*this).depth_ = 0;
    }
}

impl KnaMap_ValueNode_ptr_ValueNode_ptr_const_iterator {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        (*this).leaf_ = std::ptr::null::<KnaMap_ValueNode_ptr_ValueNode_ptr_LeafNode>();
        (*this).idx_ = 0;
        (*this).depth_ = 0;
    }
}

impl KnaMap_58f6_const_iterator {
    #[inline]
    pub unsafe fn ctor_LeafNode_ptr(this: *mut Self, leaf: *const KnaMap_58f6_LeafNode, idx: u16) {
        (*this).leaf_ = leaf;
        (*this).idx_ = idx;
        (*this).depth_ = 0;
    }
}

impl KnaMap_0f6e_const_iterator {
    #[inline]
    pub unsafe fn ctor_LeafNode_ptr(this: *mut Self, leaf: *const KnaMap_0f6e_LeafNode, idx: u16) {
        (*this).leaf_ = leaf;
        (*this).idx_ = idx;
        (*this).depth_ = 0;
    }
}

impl KnaMap_u32_AvailableExpression_const_iterator {
    #[inline]
    pub unsafe fn ctor_LeafNode_ptr(this: *mut Self, leaf: *const KnaMap_u32_AvailableExpression_LeafNode, idx: u16) {
        (*this).leaf_ = leaf;
        (*this).idx_ = idx;
        (*this).depth_ = 0;
    }
}

impl KnaMap_PropertyKey_959f_const_iterator {
    #[inline]
    pub unsafe fn ctor_LeafNode_ptr(this: *mut Self, leaf: *const KnaMap_PropertyKey_959f_LeafNode, idx: u16) {
        (*this).leaf_ = leaf;
        (*this).idx_ = idx;
        (*this).depth_ = 0;
    }
}

impl KnaMap_ValueNode_ptr_NodeInfo_const_iterator {
    #[inline]
    pub unsafe fn ctor_LeafNode_ptr(this: *mut Self, leaf: *const KnaMap_ValueNode_ptr_NodeInfo_LeafNode, idx: u16) {
        (*this).leaf_ = leaf;
        (*this).idx_ = idx;
        (*this).depth_ = 0;
    }
}

impl KnaMap_ValueNode_ptr_ValueNode_ptr_const_iterator {
    #[inline]
    pub unsafe fn ctor_LeafNode_ptr(
        this: *mut Self,
        leaf: *const KnaMap_ValueNode_ptr_ValueNode_ptr_LeafNode,
        idx: u16,
    ) {
        (*this).leaf_ = leaf;
        (*this).idx_ = idx;
        (*this).depth_ = 0;
    }
}

impl KnaMap_58f6_const_iterator {
    #[inline]
    pub unsafe fn ctor_TreeNodeBase_ptr(this: *mut Self, root: *const KnaMap_58f6_TreeNodeBase) {
        (*this).leaf_ = std::ptr::null::<KnaMap_58f6_LeafNode>();
        (*this).idx_ = 0;
        (*this).depth_ = 0;
        if root.is_null() {
            return;
        }
        Self::DescendToLeftmost(this, root);
    }
}

impl KnaMap_0f6e_const_iterator {
    #[inline]
    pub unsafe fn ctor_TreeNodeBase_ptr(this: *mut Self, root: *const KnaMap_0f6e_TreeNodeBase) {
        (*this).leaf_ = std::ptr::null::<KnaMap_0f6e_LeafNode>();
        (*this).idx_ = 0;
        (*this).depth_ = 0;
        if root.is_null() {
            return;
        }
        Self::DescendToLeftmost(this, root);
    }
}

impl KnaMap_u32_AvailableExpression_const_iterator {
    #[inline]
    pub unsafe fn ctor_TreeNodeBase_ptr(this: *mut Self, root: *const KnaMap_u32_AvailableExpression_TreeNodeBase) {
        (*this).leaf_ = std::ptr::null::<KnaMap_u32_AvailableExpression_LeafNode>();
        (*this).idx_ = 0;
        (*this).depth_ = 0;
        if root.is_null() {
            return;
        }
        Self::DescendToLeftmost(this, root);
    }
}

impl KnaMap_PropertyKey_959f_const_iterator {
    #[inline]
    pub unsafe fn ctor_TreeNodeBase_ptr(this: *mut Self, root: *const KnaMap_PropertyKey_959f_TreeNodeBase) {
        (*this).leaf_ = std::ptr::null::<KnaMap_PropertyKey_959f_LeafNode>();
        (*this).idx_ = 0;
        (*this).depth_ = 0;
        if root.is_null() {
            return;
        }
        Self::DescendToLeftmost(this, root);
    }
}

impl KnaMap_ValueNode_ptr_NodeInfo_const_iterator {
    #[inline]
    pub unsafe fn ctor_TreeNodeBase_ptr(this: *mut Self, root: *const KnaMap_ValueNode_ptr_NodeInfo_TreeNodeBase) {
        (*this).leaf_ = std::ptr::null::<KnaMap_ValueNode_ptr_NodeInfo_LeafNode>();
        (*this).idx_ = 0;
        (*this).depth_ = 0;
        if root.is_null() {
            return;
        }
        Self::DescendToLeftmost(this, root);
    }
}

impl KnaMap_ValueNode_ptr_ValueNode_ptr_const_iterator {
    #[inline]
    pub unsafe fn ctor_TreeNodeBase_ptr(this: *mut Self, root: *const KnaMap_ValueNode_ptr_ValueNode_ptr_TreeNodeBase) {
        (*this).leaf_ = std::ptr::null::<KnaMap_ValueNode_ptr_ValueNode_ptr_LeafNode>();
        (*this).idx_ = 0;
        (*this).depth_ = 0;
        if root.is_null() {
            return;
        }
        Self::DescendToLeftmost(this, root);
    }
}

impl KnaMap_58f6_const_iterator {
    #[inline]
    pub unsafe fn op_deref(this: *const Self) -> *const __Cr_pair_0767_40767 {
        KnaMap_58f6_LeafNode::entries_const((*this).leaf_).offset((*this).idx_ as isize)
    }
}

impl KnaMap_0f6e_const_iterator {
    #[inline]
    pub unsafe fn op_deref(this: *const Self) -> *const pair_5aab {
        KnaMap_0f6e_LeafNode::entries_const((*this).leaf_).offset((*this).idx_ as isize)
    }
}

impl KnaMap_u32_AvailableExpression_const_iterator {
    #[inline]
    pub unsafe fn op_deref(this: *const Self) -> *const pair_u32_AvailableExpression {
        KnaMap_u32_AvailableExpression_LeafNode::entries_const((*this).leaf_).offset((*this).idx_ as isize)
    }
}

impl KnaMap_PropertyKey_959f_const_iterator {
    #[inline]
    pub unsafe fn op_deref(this: *const Self) -> *const pair_PropertyKey_809d {
        KnaMap_PropertyKey_959f_LeafNode::entries_const((*this).leaf_).offset((*this).idx_ as isize)
    }
}

impl KnaMap_ValueNode_ptr_NodeInfo_const_iterator {
    #[inline]
    pub unsafe fn op_deref(this: *const Self) -> *const pair_ValueNode_ptr_NodeInfo {
        KnaMap_ValueNode_ptr_NodeInfo_LeafNode::entries_const((*this).leaf_).offset((*this).idx_ as isize)
    }
}

impl KnaMap_ValueNode_ptr_ValueNode_ptr_const_iterator {
    #[inline]
    pub unsafe fn op_deref(this: *const Self) -> *const pair_ValueNode_ptr_ValueNode_ptr {
        KnaMap_ValueNode_ptr_ValueNode_ptr_LeafNode::entries_const((*this).leaf_).offset((*this).idx_ as isize)
    }
}

impl KnaMap_58f6_const_iterator {
    #[inline]
    pub unsafe fn op_arrow(this: *const Self) -> *const __Cr_pair_0767_40767 {
        KnaMap_58f6_LeafNode::entries_const((*this).leaf_).offset((*this).idx_ as isize)
    }
}

impl KnaMap_0f6e_const_iterator {
    #[inline]
    pub unsafe fn op_arrow(this: *const Self) -> *const pair_5aab {
        KnaMap_0f6e_LeafNode::entries_const((*this).leaf_).offset((*this).idx_ as isize)
    }
}

impl KnaMap_u32_AvailableExpression_const_iterator {
    #[inline]
    pub unsafe fn op_arrow(this: *const Self) -> *const pair_u32_AvailableExpression {
        KnaMap_u32_AvailableExpression_LeafNode::entries_const((*this).leaf_).offset((*this).idx_ as isize)
    }
}

impl KnaMap_PropertyKey_959f_const_iterator {
    #[inline]
    pub unsafe fn op_arrow(this: *const Self) -> *const pair_PropertyKey_809d {
        KnaMap_PropertyKey_959f_LeafNode::entries_const((*this).leaf_).offset((*this).idx_ as isize)
    }
}

impl KnaMap_ValueNode_ptr_NodeInfo_const_iterator {
    #[inline]
    pub unsafe fn op_arrow(this: *const Self) -> *const pair_ValueNode_ptr_NodeInfo {
        KnaMap_ValueNode_ptr_NodeInfo_LeafNode::entries_const((*this).leaf_).offset((*this).idx_ as isize)
    }
}

impl KnaMap_ValueNode_ptr_ValueNode_ptr_const_iterator {
    #[inline]
    pub unsafe fn op_arrow(this: *const Self) -> *const pair_ValueNode_ptr_ValueNode_ptr {
        KnaMap_ValueNode_ptr_ValueNode_ptr_LeafNode::entries_const((*this).leaf_).offset((*this).idx_ as isize)
    }
}

impl KnaMap_58f6_const_iterator {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).idx_ = (*this).idx_.wrapping_add(1);
        if (*this).idx_ < (*(*this).leaf_).base.num_keys {
            return this;
        }
        Self::AdvanceToNextLeaf(this);
        this
    }
}

impl KnaMap_0f6e_const_iterator {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).idx_ = (*this).idx_.wrapping_add(1);
        if (*this).idx_ < (*(*this).leaf_).base.num_keys {
            return this;
        }
        Self::AdvanceToNextLeaf(this);
        this
    }
}

impl KnaMap_u32_AvailableExpression_const_iterator {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).idx_ = (*this).idx_.wrapping_add(1);
        if (*this).idx_ < (*(*this).leaf_).base.num_keys {
            return this;
        }
        Self::AdvanceToNextLeaf(this);
        this
    }
}

impl KnaMap_PropertyKey_959f_const_iterator {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).idx_ = (*this).idx_.wrapping_add(1);
        if (*this).idx_ < (*(*this).leaf_).base.num_keys {
            return this;
        }
        Self::AdvanceToNextLeaf(this);
        this
    }
}

impl KnaMap_ValueNode_ptr_NodeInfo_const_iterator {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).idx_ = (*this).idx_.wrapping_add(1);
        if (*this).idx_ < (*(*this).leaf_).base.num_keys {
            return this;
        }
        Self::AdvanceToNextLeaf(this);
        this
    }
}

impl KnaMap_ValueNode_ptr_ValueNode_ptr_const_iterator {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).idx_ = (*this).idx_.wrapping_add(1);
        if (*this).idx_ < (*(*this).leaf_).base.num_keys {
            return this;
        }
        Self::AdvanceToNextLeaf(this);
        this
    }
}

impl KnaMap_58f6_const_iterator {
    #[inline]
    pub unsafe fn op_eq(this: *const Self, other: *const Self) -> bool {
        (*this).leaf_ == (*other).leaf_ && (*this).idx_ == (*other).idx_
    }
}

impl KnaMap_0f6e_const_iterator {
    #[inline]
    pub unsafe fn op_eq(this: *const Self, other: *const Self) -> bool {
        (*this).leaf_ == (*other).leaf_ && (*this).idx_ == (*other).idx_
    }
}

impl KnaMap_u32_AvailableExpression_const_iterator {
    #[inline]
    pub unsafe fn op_eq(this: *const Self, other: *const Self) -> bool {
        (*this).leaf_ == (*other).leaf_ && (*this).idx_ == (*other).idx_
    }
}

impl KnaMap_PropertyKey_959f_const_iterator {
    #[inline]
    pub unsafe fn op_eq(this: *const Self, other: *const Self) -> bool {
        (*this).leaf_ == (*other).leaf_ && (*this).idx_ == (*other).idx_
    }
}

impl KnaMap_ValueNode_ptr_NodeInfo_const_iterator {
    #[inline]
    pub unsafe fn op_eq(this: *const Self, other: *const Self) -> bool {
        (*this).leaf_ == (*other).leaf_ && (*this).idx_ == (*other).idx_
    }
}

impl KnaMap_ValueNode_ptr_ValueNode_ptr_const_iterator {
    #[inline]
    pub unsafe fn op_eq(this: *const Self, other: *const Self) -> bool {
        (*this).leaf_ == (*other).leaf_ && (*this).idx_ == (*other).idx_
    }
}

impl KnaMap_58f6_const_iterator {
    #[inline]
    pub unsafe fn op_ne(this: *const Self, other: *const Self) -> bool { !Self::op_eq(this, other) }
}

impl KnaMap_0f6e_const_iterator {
    #[inline]
    pub unsafe fn op_ne(this: *const Self, other: *const Self) -> bool { !Self::op_eq(this, other) }
}

impl KnaMap_u32_AvailableExpression_const_iterator {
    #[inline]
    pub unsafe fn op_ne(this: *const Self, other: *const Self) -> bool { !Self::op_eq(this, other) }
}

impl KnaMap_PropertyKey_959f_const_iterator {
    #[inline]
    pub unsafe fn op_ne(this: *const Self, other: *const Self) -> bool { !Self::op_eq(this, other) }
}

impl KnaMap_ValueNode_ptr_NodeInfo_const_iterator {
    #[inline]
    pub unsafe fn op_ne(this: *const Self, other: *const Self) -> bool { !Self::op_eq(this, other) }
}

impl KnaMap_ValueNode_ptr_ValueNode_ptr_const_iterator {
    #[inline]
    pub unsafe fn op_ne(this: *const Self, other: *const Self) -> bool { !Self::op_eq(this, other) }
}

impl KnaMap_58f6_const_iterator {
    #[inline]
    pub unsafe fn SkipCurrentLeaf(this: *mut Self) { Self::AdvanceToNextLeaf(this); }
}

impl KnaMap_0f6e_const_iterator {
    #[inline]
    pub unsafe fn SkipCurrentLeaf(this: *mut Self) { Self::AdvanceToNextLeaf(this); }
}

impl KnaMap_u32_AvailableExpression_const_iterator {
    #[inline]
    pub unsafe fn SkipCurrentLeaf(this: *mut Self) { Self::AdvanceToNextLeaf(this); }
}

impl KnaMap_PropertyKey_959f_const_iterator {
    #[inline]
    pub unsafe fn SkipCurrentLeaf(this: *mut Self) { Self::AdvanceToNextLeaf(this); }
}

impl KnaMap_ValueNode_ptr_NodeInfo_const_iterator {
    #[inline]
    pub unsafe fn SkipCurrentLeaf(this: *mut Self) { Self::AdvanceToNextLeaf(this); }
}

impl KnaMap_ValueNode_ptr_ValueNode_ptr_const_iterator {
    #[inline]
    pub unsafe fn SkipCurrentLeaf(this: *mut Self) { Self::AdvanceToNextLeaf(this); }
}

impl KnaMap_58f6_const_iterator {
    #[inline]
    pub unsafe fn CurrentLeaf(this: *const Self) -> *const KnaMap_58f6_LeafNode { (*this).leaf_ }
}

impl KnaMap_0f6e_const_iterator {
    #[inline]
    pub unsafe fn CurrentLeaf(this: *const Self) -> *const KnaMap_0f6e_LeafNode { (*this).leaf_ }
}

impl KnaMap_u32_AvailableExpression_const_iterator {
    #[inline]
    pub unsafe fn CurrentLeaf(this: *const Self) -> *const KnaMap_u32_AvailableExpression_LeafNode { (*this).leaf_ }
}

impl KnaMap_PropertyKey_959f_const_iterator {
    #[inline]
    pub unsafe fn CurrentLeaf(this: *const Self) -> *const KnaMap_PropertyKey_959f_LeafNode { (*this).leaf_ }
}

impl KnaMap_ValueNode_ptr_NodeInfo_const_iterator {
    #[inline]
    pub unsafe fn CurrentLeaf(this: *const Self) -> *const KnaMap_ValueNode_ptr_NodeInfo_LeafNode { (*this).leaf_ }
}

impl KnaMap_ValueNode_ptr_ValueNode_ptr_const_iterator {
    #[inline]
    pub unsafe fn CurrentLeaf(this: *const Self) -> *const KnaMap_ValueNode_ptr_ValueNode_ptr_LeafNode { (*this).leaf_ }
}

impl KnaMap_0f6e_const_iterator {
    #[inline]
    pub unsafe fn CurrentIndex(this: *const Self) -> u16 { (*this).idx_ }
}

impl KnaMap_PropertyKey_959f_const_iterator {
    #[inline]
    pub unsafe fn CurrentIndex(this: *const Self) -> u16 { (*this).idx_ }
}

impl KnaMap_ValueNode_ptr_NodeInfo_const_iterator {
    #[inline]
    pub unsafe fn CurrentIndex(this: *const Self) -> u16 { (*this).idx_ }
}

impl KnaMap_ValueNode_ptr_ValueNode_ptr_const_iterator {
    #[inline]
    pub unsafe fn CurrentIndex(this: *const Self) -> u16 { (*this).idx_ }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct KnaMap_58f6_const_iterator_StackEntry {
    pub node: *const KnaMap_58f6_InternalNode,
    pub child_idx: u16,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct KnaMap_0f6e_const_iterator_StackEntry {
    pub node: *const KnaMap_0f6e_InternalNode,
    pub child_idx: u16,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct KnaMap_u32_AvailableExpression_const_iterator_StackEntry {
    pub node: *const KnaMap_u32_AvailableExpression_InternalNode,
    pub child_idx: u16,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct KnaMap_PropertyKey_959f_const_iterator_StackEntry {
    pub node: *const KnaMap_PropertyKey_959f_InternalNode,
    pub child_idx: u16,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct KnaMap_ValueNode_ptr_NodeInfo_const_iterator_StackEntry {
    pub node: *const KnaMap_ValueNode_ptr_NodeInfo_InternalNode,
    pub child_idx: u16,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct KnaMap_ValueNode_ptr_ValueNode_ptr_const_iterator_StackEntry {
    pub node: *const KnaMap_ValueNode_ptr_ValueNode_ptr_InternalNode,
    pub child_idx: u16,
}

impl KnaMap_58f6_const_iterator {
    #[inline]
    pub unsafe fn DescendToLeftmost(this: *mut Self, mut curr: *const KnaMap_58f6_TreeNodeBase) {
        while !(*curr).is_leaf {
            let internal = curr as *const KnaMap_58f6_InternalNode;
            *(&raw mut (*this).stack_ as *mut KnaMap_58f6_const_iterator_StackEntry).offset({
                let v_1 = (*this).depth_;
                (*this).depth_ = v_1.wrapping_add(1);
                v_1
            } as isize) = KnaMap_58f6_const_iterator_StackEntry { node: internal, child_idx: 0 };
            curr = (*internal).children[0];
        }
        (*this).leaf_ = curr as *const KnaMap_58f6_LeafNode;
        (*this).idx_ = 0;
    }
}

impl KnaMap_0f6e_const_iterator {
    #[inline]
    pub unsafe fn DescendToLeftmost(this: *mut Self, mut curr: *const KnaMap_0f6e_TreeNodeBase) {
        while !(*curr).is_leaf {
            let internal = curr as *const KnaMap_0f6e_InternalNode;
            *(&raw mut (*this).stack_ as *mut KnaMap_0f6e_const_iterator_StackEntry).offset({
                let v_1 = (*this).depth_;
                (*this).depth_ = v_1.wrapping_add(1);
                v_1
            } as isize) = KnaMap_0f6e_const_iterator_StackEntry { node: internal, child_idx: 0 };
            curr = (*internal).children[0];
        }
        (*this).leaf_ = curr as *const KnaMap_0f6e_LeafNode;
        (*this).idx_ = 0;
    }
}

impl KnaMap_u32_AvailableExpression_const_iterator {
    #[inline]
    pub unsafe fn DescendToLeftmost(this: *mut Self, mut curr: *const KnaMap_u32_AvailableExpression_TreeNodeBase) {
        while !(*curr).is_leaf {
            let internal = curr as *const KnaMap_u32_AvailableExpression_InternalNode;
            *(&raw mut (*this).stack_ as *mut KnaMap_u32_AvailableExpression_const_iterator_StackEntry).offset({
                let v_1 = (*this).depth_;
                (*this).depth_ = v_1.wrapping_add(1);
                v_1
            }
                as isize) = KnaMap_u32_AvailableExpression_const_iterator_StackEntry { node: internal, child_idx: 0 };
            curr = (*internal).children[0];
        }
        (*this).leaf_ = curr as *const KnaMap_u32_AvailableExpression_LeafNode;
        (*this).idx_ = 0;
    }
}

impl KnaMap_PropertyKey_959f_const_iterator {
    #[inline]
    pub unsafe fn DescendToLeftmost(this: *mut Self, mut curr: *const KnaMap_PropertyKey_959f_TreeNodeBase) {
        while !(*curr).is_leaf {
            let internal = curr as *const KnaMap_PropertyKey_959f_InternalNode;
            *(&raw mut (*this).stack_ as *mut KnaMap_PropertyKey_959f_const_iterator_StackEntry).offset({
                let v_1 = (*this).depth_;
                (*this).depth_ = v_1.wrapping_add(1);
                v_1
            }
                as isize) = KnaMap_PropertyKey_959f_const_iterator_StackEntry { node: internal, child_idx: 0 };
            curr = (*internal).children[0];
        }
        (*this).leaf_ = curr as *const KnaMap_PropertyKey_959f_LeafNode;
        (*this).idx_ = 0;
    }
}

impl KnaMap_ValueNode_ptr_NodeInfo_const_iterator {
    #[inline]
    pub unsafe fn DescendToLeftmost(this: *mut Self, mut curr: *const KnaMap_ValueNode_ptr_NodeInfo_TreeNodeBase) {
        while !(*curr).is_leaf {
            let internal = curr as *const KnaMap_ValueNode_ptr_NodeInfo_InternalNode;
            *(&raw mut (*this).stack_ as *mut KnaMap_ValueNode_ptr_NodeInfo_const_iterator_StackEntry).offset({
                let v_1 = (*this).depth_;
                (*this).depth_ = v_1.wrapping_add(1);
                v_1
            }
                as isize) = KnaMap_ValueNode_ptr_NodeInfo_const_iterator_StackEntry { node: internal, child_idx: 0 };
            curr = (*internal).children[0];
        }
        (*this).leaf_ = curr as *const KnaMap_ValueNode_ptr_NodeInfo_LeafNode;
        (*this).idx_ = 0;
    }
}

impl KnaMap_ValueNode_ptr_ValueNode_ptr_const_iterator {
    #[inline]
    pub unsafe fn DescendToLeftmost(this: *mut Self, mut curr: *const KnaMap_ValueNode_ptr_ValueNode_ptr_TreeNodeBase) {
        while !(*curr).is_leaf {
            let internal = curr as *const KnaMap_ValueNode_ptr_ValueNode_ptr_InternalNode;
            *(&raw mut (*this).stack_ as *mut KnaMap_ValueNode_ptr_ValueNode_ptr_const_iterator_StackEntry).offset({
                let v_1 = (*this).depth_;
                (*this).depth_ = v_1.wrapping_add(1);
                v_1
            }
                as isize) =
                KnaMap_ValueNode_ptr_ValueNode_ptr_const_iterator_StackEntry { node: internal, child_idx: 0 };
            curr = (*internal).children[0];
        }
        (*this).leaf_ = curr as *const KnaMap_ValueNode_ptr_ValueNode_ptr_LeafNode;
        (*this).idx_ = 0;
    }
}

impl KnaMap_58f6_const_iterator {
    #[inline]
    pub unsafe fn AdvanceToNextLeaf(this: *mut Self) {
        while (*this).depth_ > 0 {
            let top: *mut KnaMap_58f6_const_iterator_StackEntry = (&raw mut (*this).stack_
                as *mut KnaMap_58f6_const_iterator_StackEntry)
                .offset(((*this).depth_ as i32).wrapping_sub(1) as isize);
            (*top).child_idx = (*top).child_idx.wrapping_add(1);
            if (*top).child_idx <= (*(*top).node).base.num_keys {
                Self::DescendToLeftmost(
                    this,
                    *(&raw const (*(*top).node).children as *const *mut KnaMap_58f6_TreeNodeBase)
                        .offset((*top).child_idx as isize),
                );
                return;
            }
            (*this).depth_ = (*this).depth_.wrapping_sub(1);
        }
        (*this).leaf_ = std::ptr::null::<KnaMap_58f6_LeafNode>();
        (*this).idx_ = 0;
    }
}

impl KnaMap_0f6e_const_iterator {
    #[inline]
    pub unsafe fn AdvanceToNextLeaf(this: *mut Self) {
        while (*this).depth_ > 0 {
            let top: *mut KnaMap_0f6e_const_iterator_StackEntry = (&raw mut (*this).stack_
                as *mut KnaMap_0f6e_const_iterator_StackEntry)
                .offset(((*this).depth_ as i32).wrapping_sub(1) as isize);
            (*top).child_idx = (*top).child_idx.wrapping_add(1);
            if (*top).child_idx <= (*(*top).node).base.num_keys {
                Self::DescendToLeftmost(
                    this,
                    *(&raw const (*(*top).node).children as *const *mut KnaMap_0f6e_TreeNodeBase)
                        .offset((*top).child_idx as isize),
                );
                return;
            }
            (*this).depth_ = (*this).depth_.wrapping_sub(1);
        }
        (*this).leaf_ = std::ptr::null::<KnaMap_0f6e_LeafNode>();
        (*this).idx_ = 0;
    }
}

impl KnaMap_u32_AvailableExpression_const_iterator {
    #[inline]
    pub unsafe fn AdvanceToNextLeaf(this: *mut Self) {
        while (*this).depth_ > 0 {
            let top: *mut KnaMap_u32_AvailableExpression_const_iterator_StackEntry = (&raw mut (*this).stack_
                as *mut KnaMap_u32_AvailableExpression_const_iterator_StackEntry)
                .offset(((*this).depth_ as i32).wrapping_sub(1) as isize);
            (*top).child_idx = (*top).child_idx.wrapping_add(1);
            if (*top).child_idx <= (*(*top).node).base.num_keys {
                Self::DescendToLeftmost(
                    this,
                    *(&raw const (*(*top).node).children as *const *mut KnaMap_u32_AvailableExpression_TreeNodeBase)
                        .offset((*top).child_idx as isize),
                );
                return;
            }
            (*this).depth_ = (*this).depth_.wrapping_sub(1);
        }
        (*this).leaf_ = std::ptr::null::<KnaMap_u32_AvailableExpression_LeafNode>();
        (*this).idx_ = 0;
    }
}

impl KnaMap_PropertyKey_959f_const_iterator {
    #[inline]
    pub unsafe fn AdvanceToNextLeaf(this: *mut Self) {
        while (*this).depth_ > 0 {
            let top: *mut KnaMap_PropertyKey_959f_const_iterator_StackEntry = (&raw mut (*this).stack_
                as *mut KnaMap_PropertyKey_959f_const_iterator_StackEntry)
                .offset(((*this).depth_ as i32).wrapping_sub(1) as isize);
            (*top).child_idx = (*top).child_idx.wrapping_add(1);
            if (*top).child_idx <= (*(*top).node).base.num_keys {
                Self::DescendToLeftmost(
                    this,
                    *(&raw const (*(*top).node).children as *const *mut KnaMap_PropertyKey_959f_TreeNodeBase)
                        .offset((*top).child_idx as isize),
                );
                return;
            }
            (*this).depth_ = (*this).depth_.wrapping_sub(1);
        }
        (*this).leaf_ = std::ptr::null::<KnaMap_PropertyKey_959f_LeafNode>();
        (*this).idx_ = 0;
    }
}

impl KnaMap_ValueNode_ptr_NodeInfo_const_iterator {
    #[inline]
    pub unsafe fn AdvanceToNextLeaf(this: *mut Self) {
        while (*this).depth_ > 0 {
            let top: *mut KnaMap_ValueNode_ptr_NodeInfo_const_iterator_StackEntry = (&raw mut (*this).stack_
                as *mut KnaMap_ValueNode_ptr_NodeInfo_const_iterator_StackEntry)
                .offset(((*this).depth_ as i32).wrapping_sub(1) as isize);
            (*top).child_idx = (*top).child_idx.wrapping_add(1);
            if (*top).child_idx <= (*(*top).node).base.num_keys {
                Self::DescendToLeftmost(
                    this,
                    *(&raw const (*(*top).node).children as *const *mut KnaMap_ValueNode_ptr_NodeInfo_TreeNodeBase)
                        .offset((*top).child_idx as isize),
                );
                return;
            }
            (*this).depth_ = (*this).depth_.wrapping_sub(1);
        }
        (*this).leaf_ = std::ptr::null::<KnaMap_ValueNode_ptr_NodeInfo_LeafNode>();
        (*this).idx_ = 0;
    }
}

impl KnaMap_ValueNode_ptr_ValueNode_ptr_const_iterator {
    #[inline]
    pub unsafe fn AdvanceToNextLeaf(this: *mut Self) {
        while (*this).depth_ > 0 {
            let top: *mut KnaMap_ValueNode_ptr_ValueNode_ptr_const_iterator_StackEntry = (&raw mut (*this).stack_
                as *mut KnaMap_ValueNode_ptr_ValueNode_ptr_const_iterator_StackEntry)
                .offset(((*this).depth_ as i32).wrapping_sub(1) as isize);
            (*top).child_idx = (*top).child_idx.wrapping_add(1);
            if (*top).child_idx <= (*(*top).node).base.num_keys {
                Self::DescendToLeftmost(
                    this,
                    *(&raw const (*(*top).node).children
                        as *const *mut KnaMap_ValueNode_ptr_ValueNode_ptr_TreeNodeBase)
                        .offset((*top).child_idx as isize),
                );
                return;
            }
            (*this).depth_ = (*this).depth_.wrapping_sub(1);
        }
        (*this).leaf_ = std::ptr::null::<KnaMap_ValueNode_ptr_ValueNode_ptr_LeafNode>();
        (*this).idx_ = 0;
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct KnaMap_58f6_iterator {
    pub ptr_: *mut __Cr_pair_0767_40767,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct KnaMap_0f6e_iterator {
    pub ptr_: *mut pair_5aab,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct KnaMap_u32_AvailableExpression_iterator {
    pub ptr_: *mut pair_u32_AvailableExpression,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct KnaMap_PropertyKey_959f_iterator {
    pub ptr_: *mut pair_PropertyKey_809d,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct KnaMap_ValueNode_ptr_NodeInfo_iterator {
    pub ptr_: *mut pair_ValueNode_ptr_NodeInfo,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct KnaMap_ValueNode_ptr_ValueNode_ptr_iterator {
    pub ptr_: *mut pair_ValueNode_ptr_ValueNode_ptr,
}

impl KnaMap_58f6_iterator {
    #[inline]
    pub unsafe fn new(ptr: *mut __Cr_pair_0767_40767) -> Self { Self { ptr_: ptr } }
}

impl KnaMap_0f6e_iterator {
    #[inline]
    pub unsafe fn new(ptr: *mut pair_5aab) -> Self { Self { ptr_: ptr } }
}

impl KnaMap_u32_AvailableExpression_iterator {
    #[inline]
    pub unsafe fn new(ptr: *mut pair_u32_AvailableExpression) -> Self { Self { ptr_: ptr } }
}

impl KnaMap_PropertyKey_959f_iterator {
    #[inline]
    pub unsafe fn new(ptr: *mut pair_PropertyKey_809d) -> Self { Self { ptr_: ptr } }
}

impl KnaMap_ValueNode_ptr_NodeInfo_iterator {
    #[inline]
    pub unsafe fn new(ptr: *mut pair_ValueNode_ptr_NodeInfo) -> Self { Self { ptr_: ptr } }
}

impl KnaMap_ValueNode_ptr_ValueNode_ptr_iterator {
    #[inline]
    pub unsafe fn new(ptr: *mut pair_ValueNode_ptr_ValueNode_ptr) -> Self { Self { ptr_: ptr } }
}

impl KnaMap_58f6_iterator {
    #[inline]
    pub unsafe fn op_arrow(self) -> *mut __Cr_pair_0767_40767 { self.ptr_ }
}

impl KnaMap_0f6e_iterator {
    #[inline]
    pub unsafe fn op_arrow(self) -> *mut pair_5aab { self.ptr_ }
}

impl KnaMap_PropertyKey_959f_iterator {
    #[inline]
    pub unsafe fn op_arrow(self) -> *mut pair_PropertyKey_809d { self.ptr_ }
}

impl KnaMap_ValueNode_ptr_NodeInfo_iterator {
    #[inline]
    pub unsafe fn op_arrow(self) -> *mut pair_ValueNode_ptr_NodeInfo { self.ptr_ }
}

impl KnaMap_ValueNode_ptr_ValueNode_ptr_iterator {
    #[inline]
    pub unsafe fn op_arrow(self) -> *mut pair_ValueNode_ptr_ValueNode_ptr { self.ptr_ }
}

impl KnaMap_58f6_iterator {
    #[inline]
    pub unsafe fn op_eq(self, other: *const KnaMap_58f6_const_iterator) -> bool {
        self.ptr_ as *const __Cr_pair_0767_40767
            == if !KnaMap_58f6_const_iterator::CurrentLeaf(other).is_null() {
                KnaMap_58f6_const_iterator::op_deref(other)
            } else {
                std::ptr::null::<__Cr_pair_0767_40767>()
            }
    }
}

impl KnaMap_ValueNode_ptr_NodeInfo_iterator {
    #[inline]
    pub unsafe fn op_eq(self, other: *const KnaMap_ValueNode_ptr_NodeInfo_const_iterator) -> bool {
        self.ptr_ as *const pair_ValueNode_ptr_NodeInfo
            == if !KnaMap_ValueNode_ptr_NodeInfo_const_iterator::CurrentLeaf(other).is_null() {
                KnaMap_ValueNode_ptr_NodeInfo_const_iterator::op_deref(other)
            } else {
                std::ptr::null::<pair_ValueNode_ptr_NodeInfo>()
            }
    }
}

impl KnaMap_58f6_iterator {
    #[inline]
    pub unsafe fn op_ne(self, other: *const KnaMap_58f6_const_iterator) -> bool { !self.op_eq(other) }
}

impl KnaMap_ValueNode_ptr_NodeInfo_iterator {
    #[inline]
    pub unsafe fn op_ne(self, other: *const KnaMap_ValueNode_ptr_NodeInfo_const_iterator) -> bool { !self.op_eq(other) }
}

impl KnaMap_58f6 {
    #[inline]
    pub unsafe fn new(pool: *mut KnaMap_58f6_Pool) -> Self {
        Self { root_: std::ptr::null_mut::<KnaMap_58f6_TreeNodeBase>(), pool_: pool, size_: 0 }
    }
}

impl KnaMap_0f6e {
    #[inline]
    pub unsafe fn new(pool: *mut KnaMap_0f6e_Pool) -> Self {
        Self { root_: std::ptr::null_mut::<KnaMap_0f6e_TreeNodeBase>(), pool_: pool, size_: 0 }
    }
}

impl KnaMap_u32_AvailableExpression {
    #[inline]
    pub unsafe fn new(pool: *mut KnaMap_u32_AvailableExpression_Pool) -> Self {
        Self { root_: std::ptr::null_mut::<KnaMap_u32_AvailableExpression_TreeNodeBase>(), pool_: pool, size_: 0 }
    }
}

impl KnaMap_PropertyKey_959f {
    #[inline]
    pub unsafe fn new(pool: *mut KnaMap_PropertyKey_959f_Pool) -> Self {
        Self { root_: std::ptr::null_mut::<KnaMap_PropertyKey_959f_TreeNodeBase>(), pool_: pool, size_: 0 }
    }
}

impl KnaMap_ValueNode_ptr_NodeInfo {
    #[inline]
    pub unsafe fn new(pool: *mut KnaMap_ValueNode_ptr_NodeInfo_Pool) -> Self {
        Self { root_: std::ptr::null_mut::<KnaMap_ValueNode_ptr_NodeInfo_TreeNodeBase>(), pool_: pool, size_: 0 }
    }
}

impl KnaMap_ValueNode_ptr_ValueNode_ptr {
    #[inline]
    pub unsafe fn new(pool: *mut KnaMap_ValueNode_ptr_ValueNode_ptr_Pool) -> Self {
        Self { root_: std::ptr::null_mut::<KnaMap_ValueNode_ptr_ValueNode_ptr_TreeNodeBase>(), pool_: pool, size_: 0 }
    }
}

impl KnaMap_58f6 {
    #[inline]
    pub unsafe fn new_KnaMap_58f6_ref(other: *const Self) -> Self {
        let this = Self { root_: (*other).root_, pool_: (*other).pool_, size_: (*other).size_ };
        Self::AddRef(this.root_);
        this
    }
}

impl KnaMap_0f6e {
    #[inline]
    pub unsafe fn new_KnaMap_0f6e_ref(other: *const Self) -> Self {
        let this = Self { root_: (*other).root_, pool_: (*other).pool_, size_: (*other).size_ };
        Self::AddRef(this.root_);
        this
    }
}

impl KnaMap_u32_AvailableExpression {
    #[inline]
    pub unsafe fn new_KnaMap_u32_AvailableExpression_ref(other: *const Self) -> Self {
        let this = Self { root_: (*other).root_, pool_: (*other).pool_, size_: (*other).size_ };
        Self::AddRef(this.root_);
        this
    }
}

impl KnaMap_PropertyKey_959f {
    #[inline]
    pub unsafe fn new_KnaMap_PropertyKey_959f_ref(other: *const Self) -> Self {
        let this = Self { root_: (*other).root_, pool_: (*other).pool_, size_: (*other).size_ };
        Self::AddRef(this.root_);
        this
    }
}

impl KnaMap_ValueNode_ptr_NodeInfo {
    #[inline]
    pub unsafe fn new_KnaMap_ValueNode_ptr_NodeInfo_ref(other: *const Self) -> Self {
        let this = Self { root_: (*other).root_, pool_: (*other).pool_, size_: (*other).size_ };
        Self::AddRef(this.root_);
        this
    }
}

impl KnaMap_ValueNode_ptr_ValueNode_ptr {
    #[inline]
    pub unsafe fn maglev_new_KnaMap_ValueNode_ptr_ValueNode_ptr_ref_69ec0(other: *const Self) -> Self {
        let this = Self { root_: (*other).root_, pool_: (*other).pool_, size_: (*other).size_ };
        Self::AddRef(this.root_);
        this
    }
}

impl KnaMap_ValueNode_ptr_NodeInfo {
    #[inline]
    pub unsafe fn ctor_Lambda(this: *mut Self, other: *const Self, mutate: *mut KnownNodeAspects_ctor_Lambda_773) {
        let made_1 = Self::new_KnaMap_ValueNode_ptr_NodeInfo_ref(other);
        rt::copy_bytes(this as *mut u8, &raw const made_1 as *const u8, 20usize);
        Self::maglev_MutateValues_Lambda_Lambda_ref_340_6ac76(this, mutate);
    }
}

impl KnaMap_ValueNode_ptr_ValueNode_ptr {
    #[inline]
    pub unsafe fn maglev_new_KnaMap_ValueNode_ptr_ValueNode_ptr_ref_087ce(other: *mut Self) -> Self {
        let this = Self { root_: (*other).root_, pool_: (*other).pool_, size_: (*other).size_ };
        (*other).root_ = std::ptr::null_mut::<KnaMap_ValueNode_ptr_ValueNode_ptr_TreeNodeBase>();
        (*other).size_ = 0;
        this
    }
}

impl KnaMap_58f6 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::Release(this, (*this).root_); }
}

impl KnaMap_0f6e {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::Release(this, (*this).root_); }
}

impl KnaMap_u32_AvailableExpression {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::Release(this, (*this).root_); }
}

impl KnaMap_PropertyKey_959f {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::Release(this, (*this).root_); }
}

impl KnaMap_ValueNode_ptr_NodeInfo {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::Release(this, (*this).root_); }
}

impl KnaMap_ValueNode_ptr_ValueNode_ptr {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::Release(this, (*this).root_); }
}

impl KnaMap_0f6e {
    #[inline]
    pub unsafe fn maglev_op_assign_KnaMap_0f6e_ref_62eac(this: *mut Self, other: *const Self) -> *mut Self {
        if this as *const Self != other {
            Self::AddRef((*other).root_);
            Self::Release(this, (*this).root_);
            (*this).root_ = (*other).root_;
            (*this).pool_ = (*other).pool_;
            (*this).size_ = (*other).size_;
        }
        this
    }
}

impl KnaMap_PropertyKey_959f {
    #[inline]
    pub unsafe fn op_assign(this: *mut Self, other: *const Self) -> *mut Self {
        if this as *const Self != other {
            Self::AddRef((*other).root_);
            Self::Release(this, (*this).root_);
            (*this).root_ = (*other).root_;
            (*this).pool_ = (*other).pool_;
            (*this).size_ = (*other).size_;
        }
        this
    }
}

impl KnaMap_ValueNode_ptr_NodeInfo {
    #[inline]
    pub unsafe fn maglev_op_assign_KnaMap_ValueNode_ptr_NodeInfo_ref_b7e87(
        this: *mut Self,
        other: *const Self,
    ) -> *mut Self {
        if this as *const Self != other {
            Self::AddRef((*other).root_);
            Self::Release(this, (*this).root_);
            (*this).root_ = (*other).root_;
            (*this).pool_ = (*other).pool_;
            (*this).size_ = (*other).size_;
        }
        this
    }
}

impl KnaMap_58f6 {
    #[inline]
    pub unsafe fn op_assign(this: *mut Self, other: *mut Self) -> *mut Self {
        if this != other {
            Self::Release(this, (*this).root_);
            (*this).root_ = (*other).root_;
            (*this).pool_ = (*other).pool_;
            (*this).size_ = (*other).size_;
            (*other).root_ = std::ptr::null_mut::<KnaMap_58f6_TreeNodeBase>();
            (*other).size_ = 0;
        }
        this
    }
}

impl KnaMap_0f6e {
    #[inline]
    pub unsafe fn maglev_op_assign_KnaMap_0f6e_ref_567c0(this: *mut Self, other: *mut Self) -> *mut Self {
        if this != other {
            Self::Release(this, (*this).root_);
            (*this).root_ = (*other).root_;
            (*this).pool_ = (*other).pool_;
            (*this).size_ = (*other).size_;
            (*other).root_ = std::ptr::null_mut::<KnaMap_0f6e_TreeNodeBase>();
            (*other).size_ = 0;
        }
        this
    }
}

impl KnaMap_ValueNode_ptr_NodeInfo {
    #[inline]
    pub unsafe fn maglev_op_assign_KnaMap_ValueNode_ptr_NodeInfo_ref_188ad(
        this: *mut Self,
        other: *mut Self,
    ) -> *mut Self {
        if this != other {
            Self::Release(this, (*this).root_);
            (*this).root_ = (*other).root_;
            (*this).pool_ = (*other).pool_;
            (*this).size_ = (*other).size_;
            (*other).root_ = std::ptr::null_mut::<KnaMap_ValueNode_ptr_NodeInfo_TreeNodeBase>();
            (*other).size_ = 0;
        }
        this
    }
}

impl KnaMap_ValueNode_ptr_ValueNode_ptr {
    #[inline]
    pub unsafe fn op_assign(this: *mut Self, other: *mut Self) -> *mut Self {
        if this != other {
            Self::Release(this, (*this).root_);
            (*this).root_ = (*other).root_;
            (*this).pool_ = (*other).pool_;
            (*this).size_ = (*other).size_;
            (*other).root_ = std::ptr::null_mut::<KnaMap_ValueNode_ptr_ValueNode_ptr_TreeNodeBase>();
            (*other).size_ = 0;
        }
        this
    }
}

impl KnaMap_0f6e {
    #[inline]
    pub unsafe fn empty(this: *const Self) -> bool { (*this).size_ == 0 }
}

impl KnaMap_u32_AvailableExpression {
    #[inline]
    pub unsafe fn empty(this: *const Self) -> bool { (*this).size_ == 0 }
}

impl KnaMap_PropertyKey_959f {
    #[inline]
    pub unsafe fn empty(this: *const Self) -> bool { (*this).size_ == 0 }
}

impl KnaMap_ValueNode_ptr_NodeInfo {
    #[inline]
    pub unsafe fn empty(this: *const Self) -> bool { (*this).size_ == 0 }
}

impl KnaMap_ValueNode_ptr_ValueNode_ptr {
    #[inline]
    pub unsafe fn empty(this: *const Self) -> bool { (*this).size_ == 0 }
}

impl KnaMap_58f6 {
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { (*this).size_ as usize }

    #[inline]
    pub unsafe fn clear(this: *mut Self) {
        Self::Release(this, (*this).root_);
        (*this).root_ = std::ptr::null_mut::<KnaMap_58f6_TreeNodeBase>();
        (*this).size_ = 0;
    }
}

impl KnaMap_0f6e {
    #[inline]
    pub unsafe fn clear(this: *mut Self) {
        Self::Release(this, (*this).root_);
        (*this).root_ = std::ptr::null_mut::<KnaMap_0f6e_TreeNodeBase>();
        (*this).size_ = 0;
    }
}

impl KnaMap_u32_AvailableExpression {
    #[inline]
    pub unsafe fn clear(this: *mut Self) {
        Self::Release(this, (*this).root_);
        (*this).root_ = std::ptr::null_mut::<KnaMap_u32_AvailableExpression_TreeNodeBase>();
        (*this).size_ = 0;
    }
}

impl KnaMap_PropertyKey_959f {
    #[inline]
    pub unsafe fn clear(this: *mut Self) {
        Self::Release(this, (*this).root_);
        (*this).root_ = std::ptr::null_mut::<KnaMap_PropertyKey_959f_TreeNodeBase>();
        (*this).size_ = 0;
    }
}

impl KnaMap_ValueNode_ptr_NodeInfo {
    #[inline]
    pub unsafe fn clear(this: *mut Self) {
        Self::Release(this, (*this).root_);
        (*this).root_ = std::ptr::null_mut::<KnaMap_ValueNode_ptr_NodeInfo_TreeNodeBase>();
        (*this).size_ = 0;
    }
}

impl KnaMap_ValueNode_ptr_ValueNode_ptr {
    #[inline]
    pub unsafe fn clear(this: *mut Self) {
        Self::Release(this, (*this).root_);
        (*this).root_ = std::ptr::null_mut::<KnaMap_ValueNode_ptr_ValueNode_ptr_TreeNodeBase>();
        (*this).size_ = 0;
    }
}

impl KnaMap_58f6 {
    #[inline]
    pub unsafe fn begin(this: *const Self) -> KnaMap_58f6_const_iterator {
        rt::local!(v_1, KnaMap_58f6_const_iterator);
        KnaMap_58f6_const_iterator::ctor_TreeNodeBase_ptr(v_1, (*this).root_);
        *v_1
    }
}

impl KnaMap_0f6e {
    #[inline]
    pub unsafe fn begin(this: *const Self) -> KnaMap_0f6e_const_iterator {
        rt::local!(v_1, KnaMap_0f6e_const_iterator);
        KnaMap_0f6e_const_iterator::ctor_TreeNodeBase_ptr(v_1, (*this).root_);
        *v_1
    }
}

impl KnaMap_u32_AvailableExpression {
    #[inline]
    pub unsafe fn begin(this: *const Self) -> KnaMap_u32_AvailableExpression_const_iterator {
        rt::local!(v_1, KnaMap_u32_AvailableExpression_const_iterator);
        KnaMap_u32_AvailableExpression_const_iterator::ctor_TreeNodeBase_ptr(v_1, (*this).root_);
        *v_1
    }
}

impl KnaMap_PropertyKey_959f {
    #[inline]
    pub unsafe fn begin(this: *const Self) -> KnaMap_PropertyKey_959f_const_iterator {
        rt::local!(v_1, KnaMap_PropertyKey_959f_const_iterator);
        KnaMap_PropertyKey_959f_const_iterator::ctor_TreeNodeBase_ptr(v_1, (*this).root_);
        *v_1
    }
}

impl KnaMap_ValueNode_ptr_NodeInfo {
    #[inline]
    pub unsafe fn begin(this: *const Self) -> KnaMap_ValueNode_ptr_NodeInfo_const_iterator {
        rt::local!(v_1, KnaMap_ValueNode_ptr_NodeInfo_const_iterator);
        KnaMap_ValueNode_ptr_NodeInfo_const_iterator::ctor_TreeNodeBase_ptr(v_1, (*this).root_);
        *v_1
    }
}

impl KnaMap_ValueNode_ptr_ValueNode_ptr {
    #[inline]
    pub unsafe fn begin(this: *const Self) -> KnaMap_ValueNode_ptr_ValueNode_ptr_const_iterator {
        rt::local!(v_1, KnaMap_ValueNode_ptr_ValueNode_ptr_const_iterator);
        KnaMap_ValueNode_ptr_ValueNode_ptr_const_iterator::ctor_TreeNodeBase_ptr(v_1, (*this).root_);
        *v_1
    }
}

impl KnaMap_58f6 {
    #[inline]
    pub unsafe fn end(this: *const Self) -> KnaMap_58f6_const_iterator {
        rt::local!(v_1, KnaMap_58f6_const_iterator);
        KnaMap_58f6_const_iterator::ctor(v_1);
        *v_1
    }
}

impl KnaMap_0f6e {
    #[inline]
    pub unsafe fn end(this: *const Self) -> KnaMap_0f6e_const_iterator {
        rt::local!(v_1, KnaMap_0f6e_const_iterator);
        KnaMap_0f6e_const_iterator::ctor(v_1);
        *v_1
    }
}

impl KnaMap_u32_AvailableExpression {
    #[inline]
    pub unsafe fn end(this: *const Self) -> KnaMap_u32_AvailableExpression_const_iterator {
        rt::local!(v_1, KnaMap_u32_AvailableExpression_const_iterator);
        KnaMap_u32_AvailableExpression_const_iterator::ctor(v_1);
        *v_1
    }
}

impl KnaMap_PropertyKey_959f {
    #[inline]
    pub unsafe fn end(this: *const Self) -> KnaMap_PropertyKey_959f_const_iterator {
        rt::local!(v_1, KnaMap_PropertyKey_959f_const_iterator);
        KnaMap_PropertyKey_959f_const_iterator::ctor(v_1);
        *v_1
    }
}

impl KnaMap_ValueNode_ptr_NodeInfo {
    #[inline]
    pub unsafe fn end(this: *const Self) -> KnaMap_ValueNode_ptr_NodeInfo_const_iterator {
        rt::local!(v_1, KnaMap_ValueNode_ptr_NodeInfo_const_iterator);
        KnaMap_ValueNode_ptr_NodeInfo_const_iterator::ctor(v_1);
        *v_1
    }
}

impl KnaMap_ValueNode_ptr_ValueNode_ptr {
    #[inline]
    pub unsafe fn end(this: *const Self) -> KnaMap_ValueNode_ptr_ValueNode_ptr_const_iterator {
        rt::local!(v_1, KnaMap_ValueNode_ptr_ValueNode_ptr_const_iterator);
        KnaMap_ValueNode_ptr_ValueNode_ptr_const_iterator::ctor(v_1);
        *v_1
    }
}

impl KnaMap_58f6 {
    #[inline]
    pub unsafe fn find_const(
        this: *const Self,
        k: *const pair_ValueNode_ptr_ValueNode_ptr,
    ) -> KnaMap_58f6_const_iterator {
        Self::FindConstIterator(this, k)
    }
}

impl KnaMap_0f6e {
    #[inline]
    pub unsafe fn find_const(this: *const Self, k: *const tuple_ValueNode_ptr_i32) -> KnaMap_0f6e_const_iterator {
        Self::FindConstIterator(this, k)
    }
}

impl KnaMap_u32_AvailableExpression {
    #[inline]
    pub unsafe fn find(this: *const Self, k: *const u32) -> KnaMap_u32_AvailableExpression_const_iterator {
        Self::FindConstIterator(this, k)
    }
}

impl KnaMap_PropertyKey_959f {
    #[inline]
    pub unsafe fn find_const(this: *const Self, k: *const PropertyKey) -> KnaMap_PropertyKey_959f_const_iterator {
        Self::FindConstIterator(this, k)
    }
}

impl KnaMap_ValueNode_ptr_NodeInfo {
    #[inline]
    pub unsafe fn find_const(
        this: *const Self,
        k: *const *mut ValueNode,
    ) -> KnaMap_ValueNode_ptr_NodeInfo_const_iterator {
        Self::FindConstIterator(this, k)
    }
}

impl KnaMap_ValueNode_ptr_ValueNode_ptr {
    #[inline]
    pub unsafe fn find(
        this: *const Self,
        k: *const *mut ValueNode,
    ) -> KnaMap_ValueNode_ptr_ValueNode_ptr_const_iterator {
        Self::FindConstIterator(this, k)
    }
}

impl KnaMap_58f6 {
    #[inline]
    pub unsafe fn find(this: *mut Self, k: *const pair_ValueNode_ptr_ValueNode_ptr) -> KnaMap_58f6_iterator {
        KnaMap_58f6_iterator::new(Self::FindMutableEntry(this, k))
    }
}

impl KnaMap_0f6e {
    #[inline]
    pub unsafe fn find(this: *mut Self, k: *const tuple_ValueNode_ptr_i32) -> KnaMap_0f6e_iterator {
        KnaMap_0f6e_iterator::new(Self::FindMutableEntry(this, k))
    }
}

impl KnaMap_PropertyKey_959f {
    #[inline]
    pub unsafe fn find(this: *mut Self, k: *const PropertyKey) -> KnaMap_PropertyKey_959f_iterator {
        KnaMap_PropertyKey_959f_iterator::new(Self::FindMutableEntry(this, k))
    }
}

impl KnaMap_ValueNode_ptr_NodeInfo {
    #[inline]
    pub unsafe fn find(this: *mut Self, k: *const *mut ValueNode) -> KnaMap_ValueNode_ptr_NodeInfo_iterator {
        KnaMap_ValueNode_ptr_NodeInfo_iterator::new(Self::FindMutableEntry(this, k))
    }
}

impl KnaMap_0f6e {
    #[inline]
    pub unsafe fn op_index(this: *mut Self, k: *const tuple_ValueNode_ptr_i32) -> *mut *mut ValueNode {
        &raw mut (*Self::InsertImpl(this, k).first).second
    }
}

impl KnaMap_ValueNode_ptr_ValueNode_ptr {
    #[inline]
    pub unsafe fn op_index(this: *mut Self, k: *const *mut ValueNode) -> *mut *mut ValueNode {
        &raw mut (*Self::InsertImpl(this, k).first).second
    }
}

impl KnaMap_58f6 {
    #[inline]
    pub unsafe fn try_emplace_ValueNode_ptr_ref(
        this: *mut Self,
        k: *const pair_ValueNode_ptr_ValueNode_ptr,
        args: *const *mut ValueNode,
    ) -> __Cr_pair_iterator_bool_b3e76 {
        let mut parts = Self::InsertImpl_ValueNode_ptr_ref(this, k, args);
        let ptr: *mut *mut __Cr_pair_0767_40767 = get_0_84f2(&raw mut parts);
        let inserted: *mut bool = get_1_83ed(&raw mut parts);
        __Cr_pair_iterator_bool_b3e76::new_iterator_bool_ref_0(KnaMap_58f6_iterator::new(*ptr), *inserted)
    }
}

impl KnaMap_0f6e {
    #[inline]
    pub unsafe fn try_emplace_ValueNode_ptr_ref(
        this: *mut Self,
        k: *const tuple_ValueNode_ptr_i32,
        args: *const *mut ValueNode,
    ) -> __Cr_pair_iterator_bool_7aaf2 {
        let mut parts = Self::InsertImpl_ValueNode_ptr_ref(this, k, args);
        let ptr: *mut *mut pair_5aab = get_0_784e(&raw mut parts);
        let inserted: *mut bool = get_1_072d(&raw mut parts);
        __Cr_pair_iterator_bool_7aaf2::new_iterator_bool_ref_0(KnaMap_0f6e_iterator::new(*ptr), *inserted)
    }
}

impl KnaMap_PropertyKey_959f {
    #[inline]
    pub unsafe fn try_emplace_Pool_ptr(
        this: *mut Self,
        k: *const PropertyKey,
        args: *mut *mut KnaMap_ValueNode_ptr_ValueNode_ptr_Pool,
    ) -> __Cr_pair_iterator_bool_b99f2 {
        let mut parts = Self::InsertImpl_Pool_ptr(this, k, args);
        let ptr: *mut *mut pair_PropertyKey_809d = get_0_cbd8(&raw mut parts);
        let inserted: *mut bool = get_1_a003(&raw mut parts);
        __Cr_pair_iterator_bool_b99f2::new_iterator_bool_ref_0(KnaMap_PropertyKey_959f_iterator::new(*ptr), *inserted)
    }
}

impl KnaMap_ValueNode_ptr_NodeInfo {
    #[inline]
    pub unsafe fn try_emplace(this: *mut Self, k: *const *mut ValueNode) -> __Cr_pair_iterator_bool_5d894 {
        let mut parts = Self::InsertImpl(this, k);
        let ptr: *mut *mut pair_ValueNode_ptr_NodeInfo = get_0_0fd1(&raw mut parts);
        let inserted: *mut bool = get_1_a918(&raw mut parts);
        __Cr_pair_iterator_bool_5d894::new_iterator_bool_ref_0(
            KnaMap_ValueNode_ptr_NodeInfo_iterator::new(*ptr),
            *inserted,
        )
    }

    #[inline]
    pub unsafe fn try_emplace_NodeInfo_ref(
        this: *mut Self,
        k: *const *mut ValueNode,
        args: *const NodeInfo,
    ) -> __Cr_pair_iterator_bool_5d894 {
        let mut parts = Self::InsertImpl_NodeInfo_ref(this, k, args);
        let ptr: *mut *mut pair_ValueNode_ptr_NodeInfo = get_0_0fd1(&raw mut parts);
        let inserted: *mut bool = get_1_a918(&raw mut parts);
        __Cr_pair_iterator_bool_5d894::new_iterator_bool_ref_0(
            KnaMap_ValueNode_ptr_NodeInfo_iterator::new(*ptr),
            *inserted,
        )
    }
}

impl KnaMap_ValueNode_ptr_ValueNode_ptr {
    #[inline]
    pub unsafe fn try_emplace_ValueNode_ptr_ref(
        this: *mut Self,
        k: *const *mut ValueNode,
        args: *const *mut ValueNode,
    ) -> __Cr_pair_iterator_bool_b211a {
        let mut parts =
            Self::maglev_InsertImpl_ValueNode_ptr_ref_ValueNode_ptr_ref_ValueNode_ptr_ref_1098_4f83f(this, k, args);
        let ptr: *mut *mut pair_ValueNode_ptr_ValueNode_ptr = get_0_f87c(&raw mut parts);
        let inserted: *mut bool = get_1_a4e3(&raw mut parts);
        __Cr_pair_iterator_bool_b211a::new_iterator_bool_ref_0(
            KnaMap_ValueNode_ptr_ValueNode_ptr_iterator::new(*ptr),
            *inserted,
        )
    }
}

impl KnaMap_58f6 {
    #[inline]
    pub unsafe fn emplace_LoadFixedArrayElement_ptr_ref(
        this: *mut Self,
        k: *const pair_ValueNode_ptr_ValueNode_ptr,
        args: *mut *mut LoadFixedArrayElement,
    ) -> __Cr_pair_iterator_bool_b3e76 {
        let mut parts = Self::InsertImpl_LoadFixedArrayElement_ptr_ref(this, k, args);
        let ptr: *mut *mut __Cr_pair_0767_40767 = get_0_84f2(&raw mut parts);
        let inserted: *mut bool = get_1_83ed(&raw mut parts);
        __Cr_pair_iterator_bool_b3e76::new_iterator_bool_ref_0(KnaMap_58f6_iterator::new(*ptr), *inserted)
    }
}

impl KnaMap_u32_AvailableExpression {
    #[inline]
    pub unsafe fn emplace_AvailableExpression(
        this: *mut Self,
        k: *const u32,
        args: *mut KnownNodeAspects_AvailableExpression,
    ) -> __Cr_pair_iterator_bool_10706 {
        let mut parts = Self::InsertImpl_AvailableExpression(this, k, args);
        let ptr: *mut *mut pair_u32_AvailableExpression = get_0_f38a(&raw mut parts);
        let inserted: *mut bool = get_1_ab15(&raw mut parts);
        __Cr_pair_iterator_bool_10706::new_iterator_bool_ref_0(
            KnaMap_u32_AvailableExpression_iterator::new(*ptr),
            *inserted,
        )
    }
}

impl KnaMap_ValueNode_ptr_ValueNode_ptr {
    #[inline]
    pub unsafe fn emplace_ValueNode_ptr_ref(
        this: *mut Self,
        k: *const *mut ValueNode,
        args: *mut *mut ValueNode,
    ) -> __Cr_pair_iterator_bool_b211a {
        let mut parts =
            Self::maglev_InsertImpl_ValueNode_ptr_ref_ValueNode_ptr_ref_ValueNode_ptr_ref_1098_33ab7(this, k, args);
        let ptr: *mut *mut pair_ValueNode_ptr_ValueNode_ptr = get_0_f87c(&raw mut parts);
        let inserted: *mut bool = get_1_a4e3(&raw mut parts);
        __Cr_pair_iterator_bool_b211a::new_iterator_bool_ref_0(
            KnaMap_ValueNode_ptr_ValueNode_ptr_iterator::new(*ptr),
            *inserted,
        )
    }
}

impl KnaMap_0f6e {
    #[inline]
    pub unsafe fn emplace(this: *mut Self, entry: *const pair_5aab) -> __Cr_pair_iterator_bool_7aaf2 {
        let mut parts = Self::InsertImpl_ValueNode_ptr_ref(this, &raw const (*entry).first, &raw const (*entry).second);
        let ptr: *mut *mut pair_5aab = get_0_784e(&raw mut parts);
        let inserted: *mut bool = get_1_072d(&raw mut parts);
        __Cr_pair_iterator_bool_7aaf2::new_iterator_bool_ref_0(KnaMap_0f6e_iterator::new(*ptr), *inserted)
    }
}

impl KnaMap_u32_AvailableExpression {
    #[inline]
    pub unsafe fn emplace(
        this: *mut Self,
        entry: *const pair_u32_AvailableExpression,
    ) -> __Cr_pair_iterator_bool_10706 {
        let mut parts =
            Self::InsertImpl_AvailableExpression_ref(this, &raw const (*entry).first, &raw const (*entry).second);
        let ptr: *mut *mut pair_u32_AvailableExpression = get_0_f38a(&raw mut parts);
        let inserted: *mut bool = get_1_ab15(&raw mut parts);
        __Cr_pair_iterator_bool_10706::new_iterator_bool_ref_0(
            KnaMap_u32_AvailableExpression_iterator::new(*ptr),
            *inserted,
        )
    }
}

impl KnaMap_0f6e {
    #[inline]
    pub unsafe fn insert(this: *mut Self, entry: *const pair_5aab) -> __Cr_pair_iterator_bool_7aaf2 {
        let mut parts = Self::InsertImpl_ValueNode_ptr_ref(this, &raw const (*entry).first, &raw const (*entry).second);
        let ptr: *mut *mut pair_5aab = get_0_784e(&raw mut parts);
        let inserted: *mut bool = get_1_072d(&raw mut parts);
        __Cr_pair_iterator_bool_7aaf2::new_iterator_bool_ref_0(KnaMap_0f6e_iterator::new(*ptr), *inserted)
    }

    #[inline]
    pub unsafe fn erase(this: *mut Self, k: *const tuple_ValueNode_ptr_i32) -> usize {
        if (*this).root_.is_null() {
            return 0;
        }
        rt::local!(path, [KnaMap_0f6e_PathEntry; 12]);
        let mut depth: usize = 0;
        let mut curr = (*this).root_;
        while !(*curr).is_leaf {
            let internal = curr as *mut KnaMap_0f6e_InternalNode;
            let idx = Self::FindChildIndex(internal, k);
            *(path as *mut KnaMap_0f6e_PathEntry).add(depth) =
                KnaMap_0f6e_PathEntry { parent: internal, child_idx: idx as u16 };
            depth = depth.wrapping_add(1);
            curr = *(&raw mut (*internal).children as *mut *mut KnaMap_0f6e_TreeNodeBase).add(idx);
        }
        let mut leaf = curr as *mut KnaMap_0f6e_LeafNode;
        let pos = Self::LowerBound(leaf, k);
        if pos == (*leaf).base.num_keys as usize || !op_eq_ValueNode_ptr_51f4(KnaMap_0f6e_LeafNode::key(leaf, pos), k) {
            return 0;
        }
        if depth == 0 || (*leaf).base.num_keys as usize > Self::kMinKeys {
            if depth == 0 && (*leaf).base.num_keys == 1 {
                Self::Release(this, (*this).root_);
                (*this).root_ = std::ptr::null_mut::<KnaMap_0f6e_TreeNodeBase>();
                (*this).size_ = 0;
                return 1;
            }
            leaf = Self::UnsharePathToLeaf(this, path as *mut KnaMap_0f6e_PathEntry, depth, leaf);
            let entries = KnaMap_0f6e_LeafNode::entries(leaf);
            let count = (*leaf).base.num_keys as usize;
            let mut i = pos;
            while i.wrapping_add(1) < count {
                pair_5aab::op_assign(entries.add(i), entries.add(i.wrapping_add(1)));
                i = i.wrapping_add(1);
            }
            (*leaf).base.num_keys = count.wrapping_sub(1) as u16;
            (*this).size_ = (*this).size_.wrapping_sub(1);
            return 1;
        }
        Self::maglev_EraseIf_Lambda_Lambda_ref_382_8ffee(this, &mut KnaMap_0f6e_erase_Lambda { k })
    }
}

impl KnaMap_u32_AvailableExpression {
    #[inline]
    pub unsafe fn erase(this: *mut Self, k: *const u32) -> usize {
        if (*this).root_.is_null() {
            return 0;
        }
        rt::local!(path, [KnaMap_u32_AvailableExpression_PathEntry; 12]);
        let mut depth: usize = 0;
        let mut curr = (*this).root_;
        while !(*curr).is_leaf {
            let internal = curr as *mut KnaMap_u32_AvailableExpression_InternalNode;
            let idx = Self::FindChildIndex(internal, k);
            *(path as *mut KnaMap_u32_AvailableExpression_PathEntry).add(depth) =
                KnaMap_u32_AvailableExpression_PathEntry { parent: internal, child_idx: idx as u16 };
            depth = depth.wrapping_add(1);
            curr = *(&raw mut (*internal).children as *mut *mut KnaMap_u32_AvailableExpression_TreeNodeBase).add(idx);
        }
        let mut leaf = curr as *mut KnaMap_u32_AvailableExpression_LeafNode;
        let pos = Self::LowerBound(leaf, k);
        if pos == (*leaf).base.num_keys as usize || *KnaMap_u32_AvailableExpression_LeafNode::key(leaf, pos) != *k {
            return 0;
        }
        if depth == 0 || (*leaf).base.num_keys as usize > Self::kMinKeys {
            if depth == 0 && (*leaf).base.num_keys == 1 {
                Self::Release(this, (*this).root_);
                (*this).root_ = std::ptr::null_mut::<KnaMap_u32_AvailableExpression_TreeNodeBase>();
                (*this).size_ = 0;
                return 1;
            }
            leaf = Self::UnsharePathToLeaf(this, path as *mut KnaMap_u32_AvailableExpression_PathEntry, depth, leaf);
            let entries = KnaMap_u32_AvailableExpression_LeafNode::entries(leaf);
            let count = (*leaf).base.num_keys as usize;
            let mut i = pos;
            while i.wrapping_add(1) < count {
                pair_u32_AvailableExpression::op_assign(entries.add(i), entries.add(i.wrapping_add(1)));
                i = i.wrapping_add(1);
            }
            (*leaf).base.num_keys = count.wrapping_sub(1) as u16;
            (*this).size_ = (*this).size_.wrapping_sub(1);
            return 1;
        }
        Self::maglev_EraseIf_Lambda_Lambda_ref_382_ec9c9(this, &mut KnaMap_u32_AvailableExpression_erase_Lambda { k })
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct KnaMap_0f6e_erase_Lambda {
    pub k: *const tuple_ValueNode_ptr_i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct KnaMap_u32_AvailableExpression_erase_Lambda {
    pub k: *const u32,
}

impl KnaMap_0f6e_erase_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, key: *const tuple_ValueNode_ptr_i32, p2: *const *mut ValueNode) -> bool {
        op_eq_ValueNode_ptr_51f4(key, (*this).k)
    }
}

impl KnaMap_u32_AvailableExpression_erase_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, key: u32, p2: *const KnownNodeAspects_AvailableExpression) -> bool {
        key == *(*this).k
    }
}

impl KnaMap_58f6 {
    // Visits all entries in ascending key order, allowing `fn(const Key&,
    // Value&)` to mutate `Value&` in place without changing keys or erasing
    // entries. Unshares only leaves where `fn` actually modifies `val`.
    #[inline]
    pub unsafe fn MutateValues_Lambda_ref(
        this: *mut Self,
        fn_: *mut KnownNodeAspects_RemapPropertyAndContextNodes_1_Lambda_ref_Lambda_438,
    ) {
        if (*this).root_.is_null() {
            return;
        }
        rt::local!(path, [KnaMap_58f6_PathEntry; 12]);
        Self::MutateValuesRec_Lambda(this, (*this).root_, path as *mut KnaMap_58f6_PathEntry, 0, true, fn_);
    }
}

impl KnaMap_0f6e {
    #[inline]
    pub unsafe fn MutateValues_Lambda_ref(
        this: *mut Self,
        fn_: *mut KnownNodeAspects_RemapPropertyAndContextNodes_1_Lambda_ref_Lambda_438,
    ) {
        if (*this).root_.is_null() {
            return;
        }
        rt::local!(path, [KnaMap_0f6e_PathEntry; 12]);
        Self::maglev_MutateValuesRec_Lambda_TreeNodeBase_ptr_PathEntry_ptr_usize_bool_Lambd_ce2e4(
            this,
            (*this).root_,
            path as *mut KnaMap_0f6e_PathEntry,
            0,
            true,
            fn_,
        );
    }

    #[inline]
    pub unsafe fn MutateValues_Lambda(this: *mut Self, fn_: *mut KnownNodeAspects_ClearAliasedContextSlotsFor_Lambda) {
        if (*this).root_.is_null() {
            return;
        }
        rt::local!(path, [KnaMap_0f6e_PathEntry; 12]);
        Self::maglev_MutateValuesRec_Lambda_TreeNodeBase_ptr_PathEntry_ptr_usize_bool_Lambd_c8d76(
            this,
            (*this).root_,
            path as *mut KnaMap_0f6e_PathEntry,
            0,
            true,
            fn_,
        );
    }
}

impl KnaMap_PropertyKey_959f {
    #[inline]
    pub unsafe fn maglev_MutateValues_Lambda_Lambda_ref_340_16bf1(
        this: *mut Self,
        fn_: *mut KnownNodeAspects_RemapPropertyAndContextNodes_1_Lambda_ref_Lambda_call_Lambda_443,
    ) {
        if (*this).root_.is_null() {
            return;
        }
        rt::local!(path, [KnaMap_PropertyKey_959f_PathEntry; 12]);
        Self::maglev_MutateValuesRec_Lambda_TreeNodeBase_ptr_PathEntry_ptr_usize_bool_Lambd_e0612(
            this,
            (*this).root_,
            path as *mut KnaMap_PropertyKey_959f_PathEntry,
            0,
            true,
            fn_,
        );
    }

    #[inline]
    pub unsafe fn maglev_MutateValues_Lambda_Lambda_ref_340_23dc9(
        this: *mut Self,
        fn_: *mut KnownNodeAspects_RemapPropertyAndContextNodes_0_Lambda_ref_Lambda_call_Lambda_443,
    ) {
        if (*this).root_.is_null() {
            return;
        }
        rt::local!(path, [KnaMap_PropertyKey_959f_PathEntry; 12]);
        Self::maglev_MutateValuesRec_Lambda_TreeNodeBase_ptr_PathEntry_ptr_usize_bool_Lambd_e5073(
            this,
            (*this).root_,
            path as *mut KnaMap_PropertyKey_959f_PathEntry,
            0,
            true,
            fn_,
        );
    }
}

impl KnaMap_ValueNode_ptr_NodeInfo {
    #[inline]
    pub unsafe fn maglev_MutateValues_Lambda_Lambda_ref_340_6ac76(
        this: *mut Self,
        fn_: *mut KnownNodeAspects_ctor_Lambda_773,
    ) {
        if (*this).root_.is_null() {
            return;
        }
        rt::local!(path, [KnaMap_ValueNode_ptr_NodeInfo_PathEntry; 12]);
        Self::maglev_MutateValuesRec_Lambda_TreeNodeBase_ptr_PathEntry_ptr_usize_bool_Lambd_dbe43(
            this,
            (*this).root_,
            path as *mut KnaMap_ValueNode_ptr_NodeInfo_PathEntry,
            0,
            true,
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
        rt::local!(path, [KnaMap_ValueNode_ptr_NodeInfo_PathEntry; 12]);
        Self::maglev_MutateValuesRec_Lambda_TreeNodeBase_ptr_PathEntry_ptr_usize_bool_Lambd_78c5e(
            this,
            (*this).root_,
            path as *mut KnaMap_ValueNode_ptr_NodeInfo_PathEntry,
            0,
            true,
            fn_,
        );
    }

    #[inline]
    pub unsafe fn maglev_MutateValues_Lambda_Lambda_ref_340_d45e6(
        this: *mut Self,
        fn_: *mut maglev_KnownNodeAspects_MarkMapsStaleIfAny_Lambda_Lambda_460_2e7e6,
    ) {
        if (*this).root_.is_null() {
            return;
        }
        rt::local!(path, [KnaMap_ValueNode_ptr_NodeInfo_PathEntry; 12]);
        Self::maglev_MutateValuesRec_Lambda_TreeNodeBase_ptr_PathEntry_ptr_usize_bool_Lambd_d0c9a(
            this,
            (*this).root_,
            path as *mut KnaMap_ValueNode_ptr_NodeInfo_PathEntry,
            0,
            true,
            fn_,
        );
    }

    #[inline]
    pub unsafe fn maglev_MutateValues_Lambda_Lambda_ref_340_f0838(
        this: *mut Self,
        fn_: *mut maglev_KnownNodeAspects_MarkMapsStaleIfAny_Lambda_Lambda_460_760fc,
    ) {
        if (*this).root_.is_null() {
            return;
        }
        rt::local!(path, [KnaMap_ValueNode_ptr_NodeInfo_PathEntry; 12]);
        Self::maglev_MutateValuesRec_Lambda_TreeNodeBase_ptr_PathEntry_ptr_usize_bool_Lambd_19023(
            this,
            (*this).root_,
            path as *mut KnaMap_ValueNode_ptr_NodeInfo_PathEntry,
            0,
            true,
            fn_,
        );
    }
}

impl KnaMap_ValueNode_ptr_ValueNode_ptr {
    #[inline]
    pub unsafe fn MutateValues_Lambda_ref(
        this: *mut Self,
        fn_: *mut KnownNodeAspects_RemapPropertyAndContextNodes_1_Lambda_ref_Lambda_438,
    ) {
        if (*this).root_.is_null() {
            return;
        }
        rt::local!(path, [KnaMap_ValueNode_ptr_ValueNode_ptr_PathEntry; 12]);
        Self::MutateValuesRec_Lambda(
            this,
            (*this).root_,
            path as *mut KnaMap_ValueNode_ptr_ValueNode_ptr_PathEntry,
            0,
            true,
            fn_,
        );
    }
}

impl KnaMap_58f6 {
    // Rebuilds the map by applying `remap_key(const Key&)` to each key. If
    // multiple keys map to the same normalized key, `combine(Value& dst, const
    // Value& src)` merges subsequent colliding values into the first inserted
    // value (visited in ascending original-key order).
    #[inline]
    pub unsafe fn maglev_RemapKeys_Lambda_Lambda_Lambda_ref_Lambda_ref_351_5447e(
        this: *mut Self,
        remap_key: *mut KnownNodeAspects_RemapPropertyAndContextNodes_1_Lambda_ref_Lambda_452,
        combine: *mut maglev_KnaMap_58f6_RemapKeys_Lambda_Lambda_374_53018,
    ) {
        if (*this).root_.is_null() {
            return;
        }
        let mut any_changed: bool = false;
        let range_1: *mut Self = this;
        let mut begin_1 = Self::begin(range_1);
        let end_1 = Self::end(range_1);
        while KnaMap_58f6_const_iterator::op_ne(&raw const begin_1, &raw const end_1) {
            let parts: *const __Cr_pair_0767_40767 = KnaMap_58f6_const_iterator::op_deref(&raw const begin_1);
            let k: *const pair_ValueNode_ptr_ValueNode_ptr = get_0_691c(parts);
            let v: *const *mut ValueNode = get_1_f256(parts);
            if !op_eq_ValueNode_ptr_daa7(
                KnownNodeAspects_RemapPropertyAndContextNodes_1_Lambda_ref_Lambda_452::call(remap_key, *k),
                *k,
            ) {
                any_changed = true;
                break;
            }
            KnaMap_58f6_const_iterator::op_inc(&raw mut begin_1);
        }
        if !any_changed {
            return;
        }
        let mut remapped = Self::new((*this).pool_);
        let _remapped = rt::guard(&raw mut remapped);
        let range_2: *mut Self = this;
        let mut begin_2 = Self::begin(range_2);
        let end_2 = Self::end(range_2);
        while KnaMap_58f6_const_iterator::op_ne(&raw const begin_2, &raw const end_2) {
            let parts_2: *const __Cr_pair_0767_40767 = KnaMap_58f6_const_iterator::op_deref(&raw const begin_2);
            let k: *const pair_ValueNode_ptr_ValueNode_ptr = get_0_691c(parts_2);
            let v: *const *mut ValueNode = get_1_f256(parts_2);
            let mut parts_3 = Self::try_emplace_ValueNode_ptr_ref(
                &raw mut remapped,
                &KnownNodeAspects_RemapPropertyAndContextNodes_1_Lambda_ref_Lambda_452::call(remap_key, *k),
                v,
            );
            let it: *mut KnaMap_58f6_iterator =
                __Cr_get_0_iterator_bool_pair_iterator_bool_ref_610_37af8(&raw mut parts_3);
            let inserted: *mut bool = __Cr_get_1_iterator_bool_pair_iterator_bool_ref_610_3c639(&raw mut parts_3);
            if !*inserted {
                maglev_KnaMap_58f6_RemapKeys_Lambda_Lambda_374_53018::call(
                    combine,
                    &raw mut (*(*it).op_arrow()).second,
                    *v,
                );
            }
            KnaMap_58f6_const_iterator::op_inc(&raw mut begin_2);
        }
        Self::op_assign(this, &raw mut remapped);
    }

    #[inline]
    pub unsafe fn maglev_RemapKeys_Lambda_Lambda_Lambda_ref_Lambda_ref_351_f23ff(
        this: *mut Self,
        remap_key: *mut KnownNodeAspects_RemapPropertyAndContextNodes_0_Lambda_ref_Lambda_452,
        combine: *mut maglev_KnaMap_58f6_RemapKeys_Lambda_Lambda_374_3825f,
    ) {
        if (*this).root_.is_null() {
            return;
        }
        let mut any_changed: bool = false;
        let range_1: *mut Self = this;
        let mut begin_1 = Self::begin(range_1);
        let end_1 = Self::end(range_1);
        while KnaMap_58f6_const_iterator::op_ne(&raw const begin_1, &raw const end_1) {
            let parts: *const __Cr_pair_0767_40767 = KnaMap_58f6_const_iterator::op_deref(&raw const begin_1);
            let k: *const pair_ValueNode_ptr_ValueNode_ptr = get_0_691c(parts);
            let v: *const *mut ValueNode = get_1_f256(parts);
            if !op_eq_ValueNode_ptr_daa7(
                KnownNodeAspects_RemapPropertyAndContextNodes_0_Lambda_ref_Lambda_452::call(remap_key, *k),
                *k,
            ) {
                any_changed = true;
                break;
            }
            KnaMap_58f6_const_iterator::op_inc(&raw mut begin_1);
        }
        if !any_changed {
            return;
        }
        let mut remapped = Self::new((*this).pool_);
        let _remapped = rt::guard(&raw mut remapped);
        let range_2: *mut Self = this;
        let mut begin_2 = Self::begin(range_2);
        let end_2 = Self::end(range_2);
        while KnaMap_58f6_const_iterator::op_ne(&raw const begin_2, &raw const end_2) {
            let parts_2: *const __Cr_pair_0767_40767 = KnaMap_58f6_const_iterator::op_deref(&raw const begin_2);
            let k: *const pair_ValueNode_ptr_ValueNode_ptr = get_0_691c(parts_2);
            let v: *const *mut ValueNode = get_1_f256(parts_2);
            let mut parts_3 = Self::try_emplace_ValueNode_ptr_ref(
                &raw mut remapped,
                &KnownNodeAspects_RemapPropertyAndContextNodes_0_Lambda_ref_Lambda_452::call(remap_key, *k),
                v,
            );
            let it: *mut KnaMap_58f6_iterator =
                __Cr_get_0_iterator_bool_pair_iterator_bool_ref_610_37af8(&raw mut parts_3);
            let inserted: *mut bool = __Cr_get_1_iterator_bool_pair_iterator_bool_ref_610_3c639(&raw mut parts_3);
            if !*inserted {
                maglev_KnaMap_58f6_RemapKeys_Lambda_Lambda_374_3825f::call(
                    combine,
                    &raw mut (*(*it).op_arrow()).second,
                    *v,
                );
            }
            KnaMap_58f6_const_iterator::op_inc(&raw mut begin_2);
        }
        Self::op_assign(this, &raw mut remapped);
    }
}

impl KnaMap_0f6e {
    #[inline]
    pub unsafe fn maglev_RemapKeys_Lambda_Lambda_Lambda_ref_Lambda_ref_351_c5307(
        this: *mut Self,
        remap_key: *mut KnownNodeAspects_RemapPropertyAndContextNodes_1_Lambda_ref_Lambda_call_Lambda_460,
        combine: *mut maglev_KnaMap_0f6e_RemapKeys_Lambda_Lambda_374_189aa,
    ) {
        if (*this).root_.is_null() {
            return;
        }
        let mut any_changed: bool = false;
        let range_1: *mut Self = this;
        let mut begin_1 = Self::begin(range_1);
        let end_1 = Self::end(range_1);
        while KnaMap_0f6e_const_iterator::op_ne(&raw const begin_1, &raw const end_1) {
            let parts: *const pair_5aab = KnaMap_0f6e_const_iterator::op_deref(&raw const begin_1);
            let k: *const tuple_ValueNode_ptr_i32 = get_0_df97(parts);
            let v: *const *mut ValueNode = get_1_7d92(parts);
            if !op_eq_ValueNode_ptr_51f4(
                &KnownNodeAspects_RemapPropertyAndContextNodes_1_Lambda_ref_Lambda_call_Lambda_460::call(remap_key, k),
                k,
            ) {
                any_changed = true;
                break;
            }
            KnaMap_0f6e_const_iterator::op_inc(&raw mut begin_1);
        }
        if !any_changed {
            return;
        }
        let mut remapped = Self::new((*this).pool_);
        let _remapped = rt::guard(&raw mut remapped);
        let range_2: *mut Self = this;
        let mut begin_2 = Self::begin(range_2);
        let end_2 = Self::end(range_2);
        while KnaMap_0f6e_const_iterator::op_ne(&raw const begin_2, &raw const end_2) {
            let parts_2: *const pair_5aab = KnaMap_0f6e_const_iterator::op_deref(&raw const begin_2);
            let k: *const tuple_ValueNode_ptr_i32 = get_0_df97(parts_2);
            let v: *const *mut ValueNode = get_1_7d92(parts_2);
            let mut parts_3 = Self::try_emplace_ValueNode_ptr_ref(
                &raw mut remapped,
                &KnownNodeAspects_RemapPropertyAndContextNodes_1_Lambda_ref_Lambda_call_Lambda_460::call(remap_key, k),
                v,
            );
            let it: *mut KnaMap_0f6e_iterator =
                __Cr_get_0_iterator_bool_pair_iterator_bool_ref_610_6843c(&raw mut parts_3);
            let inserted: *mut bool = __Cr_get_1_iterator_bool_pair_iterator_bool_ref_610_d039b(&raw mut parts_3);
            if !*inserted {
                maglev_KnaMap_0f6e_RemapKeys_Lambda_Lambda_374_189aa::call(
                    combine,
                    &raw mut (*(*it).op_arrow()).second,
                    *v,
                );
            }
            KnaMap_0f6e_const_iterator::op_inc(&raw mut begin_2);
        }
        Self::maglev_op_assign_KnaMap_0f6e_ref_567c0(this, &raw mut remapped);
    }

    #[inline]
    pub unsafe fn maglev_RemapKeys_Lambda_Lambda_Lambda_ref_Lambda_ref_351_38fc8(
        this: *mut Self,
        remap_key: *mut KnownNodeAspects_RemapPropertyAndContextNodes_0_Lambda_ref_Lambda_call_Lambda_460,
        combine: *mut maglev_KnaMap_0f6e_RemapKeys_Lambda_Lambda_374_112c2,
    ) {
        if (*this).root_.is_null() {
            return;
        }
        let mut any_changed: bool = false;
        let range_1: *mut Self = this;
        let mut begin_1 = Self::begin(range_1);
        let end_1 = Self::end(range_1);
        while KnaMap_0f6e_const_iterator::op_ne(&raw const begin_1, &raw const end_1) {
            let parts: *const pair_5aab = KnaMap_0f6e_const_iterator::op_deref(&raw const begin_1);
            let k: *const tuple_ValueNode_ptr_i32 = get_0_df97(parts);
            let v: *const *mut ValueNode = get_1_7d92(parts);
            if !op_eq_ValueNode_ptr_51f4(
                &KnownNodeAspects_RemapPropertyAndContextNodes_0_Lambda_ref_Lambda_call_Lambda_460::call(remap_key, k),
                k,
            ) {
                any_changed = true;
                break;
            }
            KnaMap_0f6e_const_iterator::op_inc(&raw mut begin_1);
        }
        if !any_changed {
            return;
        }
        let mut remapped = Self::new((*this).pool_);
        let _remapped = rt::guard(&raw mut remapped);
        let range_2: *mut Self = this;
        let mut begin_2 = Self::begin(range_2);
        let end_2 = Self::end(range_2);
        while KnaMap_0f6e_const_iterator::op_ne(&raw const begin_2, &raw const end_2) {
            let parts_2: *const pair_5aab = KnaMap_0f6e_const_iterator::op_deref(&raw const begin_2);
            let k: *const tuple_ValueNode_ptr_i32 = get_0_df97(parts_2);
            let v: *const *mut ValueNode = get_1_7d92(parts_2);
            let mut parts_3 = Self::try_emplace_ValueNode_ptr_ref(
                &raw mut remapped,
                &KnownNodeAspects_RemapPropertyAndContextNodes_0_Lambda_ref_Lambda_call_Lambda_460::call(remap_key, k),
                v,
            );
            let it: *mut KnaMap_0f6e_iterator =
                __Cr_get_0_iterator_bool_pair_iterator_bool_ref_610_6843c(&raw mut parts_3);
            let inserted: *mut bool = __Cr_get_1_iterator_bool_pair_iterator_bool_ref_610_d039b(&raw mut parts_3);
            if !*inserted {
                maglev_KnaMap_0f6e_RemapKeys_Lambda_Lambda_374_112c2::call(
                    combine,
                    &raw mut (*(*it).op_arrow()).second,
                    *v,
                );
            }
            KnaMap_0f6e_const_iterator::op_inc(&raw mut begin_2);
        }
        Self::maglev_op_assign_KnaMap_0f6e_ref_567c0(this, &raw mut remapped);
    }
}

impl KnaMap_ValueNode_ptr_NodeInfo {
    #[inline]
    pub unsafe fn RemapKeys_Lambda_ref_Lambda(
        this: *mut Self,
        remap_key: *mut KnownNodeAspects_UnwrapIdentitiesAndPhisInKeys_Lambda_470,
        combine: *mut KnownNodeAspects_UnwrapIdentitiesAndPhisInKeys_Lambda_479,
    ) {
        if (*this).root_.is_null() {
            return;
        }
        let mut any_changed: bool = false;
        let range_1: *mut Self = this;
        let mut begin_1 = Self::begin(range_1);
        let end_1 = Self::end(range_1);
        while KnaMap_ValueNode_ptr_NodeInfo_const_iterator::op_ne(&raw const begin_1, &raw const end_1) {
            let parts: *const pair_ValueNode_ptr_NodeInfo =
                KnaMap_ValueNode_ptr_NodeInfo_const_iterator::op_deref(&raw const begin_1);
            let k: *const *mut ValueNode = get_0_ValueNode_ptr_NodeInfo(parts);
            let v: *const NodeInfo = get_1_ValueNode_ptr_NodeInfo(parts);
            if KnownNodeAspects_UnwrapIdentitiesAndPhisInKeys_Lambda_470::call(remap_key, *k) != *k {
                any_changed = true;
                break;
            }
            KnaMap_ValueNode_ptr_NodeInfo_const_iterator::op_inc(&raw mut begin_1);
        }
        if !any_changed {
            return;
        }
        let mut remapped = Self::new((*this).pool_);
        let _remapped = rt::guard(&raw mut remapped);
        let range_2: *mut Self = this;
        let mut begin_2 = Self::begin(range_2);
        let end_2 = Self::end(range_2);
        while KnaMap_ValueNode_ptr_NodeInfo_const_iterator::op_ne(&raw const begin_2, &raw const end_2) {
            let parts_2: *const pair_ValueNode_ptr_NodeInfo =
                KnaMap_ValueNode_ptr_NodeInfo_const_iterator::op_deref(&raw const begin_2);
            let k: *const *mut ValueNode = get_0_ValueNode_ptr_NodeInfo(parts_2);
            let v: *const NodeInfo = get_1_ValueNode_ptr_NodeInfo(parts_2);
            let mut parts_3 = Self::try_emplace_NodeInfo_ref(
                &raw mut remapped,
                &KnownNodeAspects_UnwrapIdentitiesAndPhisInKeys_Lambda_470::call(remap_key, *k),
                v,
            );
            let it: *mut KnaMap_ValueNode_ptr_NodeInfo_iterator =
                __Cr_get_0_iterator_bool_pair_iterator_bool_ref_610_db14d(&raw mut parts_3);
            let inserted: *mut bool = __Cr_get_1_iterator_bool_pair_iterator_bool_ref_610_ce043(&raw mut parts_3);
            if !*inserted {
                KnownNodeAspects_UnwrapIdentitiesAndPhisInKeys_Lambda_479::call(
                    combine,
                    &raw mut (*(*it).op_arrow()).second,
                    v,
                );
            }
            KnaMap_ValueNode_ptr_NodeInfo_const_iterator::op_inc(&raw mut begin_2);
        }
        Self::maglev_op_assign_KnaMap_ValueNode_ptr_NodeInfo_ref_188ad(this, &raw mut remapped);
    }
}

impl KnaMap_ValueNode_ptr_ValueNode_ptr {
    #[inline]
    pub unsafe fn maglev_RemapKeys_Lambda_ref_Lambda_Lambda_ref_Lambda_ref_351_94a22(
        this: *mut Self,
        remap_key: *mut KnownNodeAspects_UnwrapIdentitiesAndPhisInKeys_Lambda_470,
        combine: *mut maglev_KnaMap_ValueNode_ptr_ValueNode_ptr_RemapKeys_Lambda_ref_Lambda_374_c1ec9,
    ) {
        if (*this).root_.is_null() {
            return;
        }
        let mut any_changed: bool = false;
        let range_1: *mut Self = this;
        let mut begin_1 = Self::begin(range_1);
        let end_1 = Self::end(range_1);
        while KnaMap_ValueNode_ptr_ValueNode_ptr_const_iterator::op_ne(&raw const begin_1, &raw const end_1) {
            let parts: *const pair_ValueNode_ptr_ValueNode_ptr =
                KnaMap_ValueNode_ptr_ValueNode_ptr_const_iterator::op_deref(&raw const begin_1);
            let k: *const *mut ValueNode = get_0_ValueNode_ptr_ValueNode_ptr(parts);
            let v: *const *mut ValueNode = get_1_ValueNode_ptr_ValueNode_ptr(parts);
            if KnownNodeAspects_UnwrapIdentitiesAndPhisInKeys_Lambda_470::call(remap_key, *k) != *k {
                any_changed = true;
                break;
            }
            KnaMap_ValueNode_ptr_ValueNode_ptr_const_iterator::op_inc(&raw mut begin_1);
        }
        if !any_changed {
            return;
        }
        let mut remapped = Self::new((*this).pool_);
        let _remapped = rt::guard(&raw mut remapped);
        let range_2: *mut Self = this;
        let mut begin_2 = Self::begin(range_2);
        let end_2 = Self::end(range_2);
        while KnaMap_ValueNode_ptr_ValueNode_ptr_const_iterator::op_ne(&raw const begin_2, &raw const end_2) {
            let parts_2: *const pair_ValueNode_ptr_ValueNode_ptr =
                KnaMap_ValueNode_ptr_ValueNode_ptr_const_iterator::op_deref(&raw const begin_2);
            let k: *const *mut ValueNode = get_0_ValueNode_ptr_ValueNode_ptr(parts_2);
            let v: *const *mut ValueNode = get_1_ValueNode_ptr_ValueNode_ptr(parts_2);
            let mut parts_3 = Self::try_emplace_ValueNode_ptr_ref(
                &raw mut remapped,
                &KnownNodeAspects_UnwrapIdentitiesAndPhisInKeys_Lambda_470::call(remap_key, *k),
                v,
            );
            let it: *mut KnaMap_ValueNode_ptr_ValueNode_ptr_iterator =
                __Cr_get_0_iterator_bool_pair_iterator_bool_ref_610_48814(&raw mut parts_3);
            let inserted: *mut bool = __Cr_get_1_iterator_bool_pair_iterator_bool_ref_610_d50e9(&raw mut parts_3);
            if !*inserted {
                maglev_KnaMap_ValueNode_ptr_ValueNode_ptr_RemapKeys_Lambda_ref_Lambda_374_c1ec9::call(
                    combine,
                    &raw mut (*(*it).op_arrow()).second,
                    *v,
                );
            }
            KnaMap_ValueNode_ptr_ValueNode_ptr_const_iterator::op_inc(&raw mut begin_2);
        }
        Self::op_assign(this, &raw mut remapped);
    }

    #[inline]
    pub unsafe fn maglev_RemapKeys_Lambda_ref_Lambda_Lambda_ref_Lambda_ref_351_102fd(
        this: *mut Self,
        remap_key: *mut KnownNodeAspects_RemapLoopHeaderPhis_Lambda,
        combine: *mut maglev_KnaMap_ValueNode_ptr_ValueNode_ptr_RemapKeys_Lambda_ref_Lambda_374_4bc15,
    ) {
        if (*this).root_.is_null() {
            return;
        }
        let mut any_changed: bool = false;
        let range_1: *mut Self = this;
        let mut begin_1 = Self::begin(range_1);
        let end_1 = Self::end(range_1);
        while KnaMap_ValueNode_ptr_ValueNode_ptr_const_iterator::op_ne(&raw const begin_1, &raw const end_1) {
            let parts: *const pair_ValueNode_ptr_ValueNode_ptr =
                KnaMap_ValueNode_ptr_ValueNode_ptr_const_iterator::op_deref(&raw const begin_1);
            let k: *const *mut ValueNode = get_0_ValueNode_ptr_ValueNode_ptr(parts);
            let v: *const *mut ValueNode = get_1_ValueNode_ptr_ValueNode_ptr(parts);
            if KnownNodeAspects_RemapLoopHeaderPhis_Lambda::call(remap_key, *k) != *k {
                any_changed = true;
                break;
            }
            KnaMap_ValueNode_ptr_ValueNode_ptr_const_iterator::op_inc(&raw mut begin_1);
        }
        if !any_changed {
            return;
        }
        let mut remapped = Self::new((*this).pool_);
        let _remapped = rt::guard(&raw mut remapped);
        let range_2: *mut Self = this;
        let mut begin_2 = Self::begin(range_2);
        let end_2 = Self::end(range_2);
        while KnaMap_ValueNode_ptr_ValueNode_ptr_const_iterator::op_ne(&raw const begin_2, &raw const end_2) {
            let parts_2: *const pair_ValueNode_ptr_ValueNode_ptr =
                KnaMap_ValueNode_ptr_ValueNode_ptr_const_iterator::op_deref(&raw const begin_2);
            let k: *const *mut ValueNode = get_0_ValueNode_ptr_ValueNode_ptr(parts_2);
            let v: *const *mut ValueNode = get_1_ValueNode_ptr_ValueNode_ptr(parts_2);
            let mut parts_3 = Self::try_emplace_ValueNode_ptr_ref(
                &raw mut remapped,
                &KnownNodeAspects_RemapLoopHeaderPhis_Lambda::call(remap_key, *k),
                v,
            );
            let it: *mut KnaMap_ValueNode_ptr_ValueNode_ptr_iterator =
                __Cr_get_0_iterator_bool_pair_iterator_bool_ref_610_48814(&raw mut parts_3);
            let inserted: *mut bool = __Cr_get_1_iterator_bool_pair_iterator_bool_ref_610_d50e9(&raw mut parts_3);
            if !*inserted {
                maglev_KnaMap_ValueNode_ptr_ValueNode_ptr_RemapKeys_Lambda_ref_Lambda_374_4bc15::call(
                    combine,
                    &raw mut (*(*it).op_arrow()).second,
                    *v,
                );
            }
            KnaMap_ValueNode_ptr_ValueNode_ptr_const_iterator::op_inc(&raw mut begin_2);
        }
        Self::op_assign(this, &raw mut remapped);
    }
}

impl KnaMap_58f6 {
    #[inline]
    pub unsafe fn maglev_RemapKeys_Lambda_Lambda_ref_372_498c6(
        this: *mut Self,
        remap_key: *mut KnownNodeAspects_RemapPropertyAndContextNodes_1_Lambda_ref_Lambda_452,
    ) {
        Self::maglev_RemapKeys_Lambda_Lambda_Lambda_ref_Lambda_ref_351_5447e(
            this,
            remap_key,
            &mut maglev_KnaMap_58f6_RemapKeys_Lambda_Lambda_374_53018 { _empty: 0 },
        );
    }

    #[inline]
    pub unsafe fn maglev_RemapKeys_Lambda_Lambda_ref_372_37bb0(
        this: *mut Self,
        remap_key: *mut KnownNodeAspects_RemapPropertyAndContextNodes_0_Lambda_ref_Lambda_452,
    ) {
        Self::maglev_RemapKeys_Lambda_Lambda_Lambda_ref_Lambda_ref_351_f23ff(
            this,
            remap_key,
            &mut maglev_KnaMap_58f6_RemapKeys_Lambda_Lambda_374_3825f { _empty: 0 },
        );
    }
}

impl KnaMap_0f6e {
    #[inline]
    pub unsafe fn maglev_RemapKeys_Lambda_Lambda_ref_372_7a633(
        this: *mut Self,
        remap_key: *mut KnownNodeAspects_RemapPropertyAndContextNodes_1_Lambda_ref_Lambda_call_Lambda_460,
    ) {
        Self::maglev_RemapKeys_Lambda_Lambda_Lambda_ref_Lambda_ref_351_c5307(
            this,
            remap_key,
            &mut maglev_KnaMap_0f6e_RemapKeys_Lambda_Lambda_374_189aa { _empty: 0 },
        );
    }

    #[inline]
    pub unsafe fn maglev_RemapKeys_Lambda_Lambda_ref_372_aba25(
        this: *mut Self,
        remap_key: *mut KnownNodeAspects_RemapPropertyAndContextNodes_0_Lambda_ref_Lambda_call_Lambda_460,
    ) {
        Self::maglev_RemapKeys_Lambda_Lambda_Lambda_ref_Lambda_ref_351_38fc8(
            this,
            remap_key,
            &mut maglev_KnaMap_0f6e_RemapKeys_Lambda_Lambda_374_112c2 { _empty: 0 },
        );
    }
}

impl KnaMap_ValueNode_ptr_ValueNode_ptr {
    #[inline]
    pub unsafe fn maglev_RemapKeys_Lambda_ref_Lambda_ref_372_904ab(
        this: *mut Self,
        remap_key: *mut KnownNodeAspects_UnwrapIdentitiesAndPhisInKeys_Lambda_470,
    ) {
        Self::maglev_RemapKeys_Lambda_ref_Lambda_Lambda_ref_Lambda_ref_351_94a22(
            this,
            remap_key,
            &mut maglev_KnaMap_ValueNode_ptr_ValueNode_ptr_RemapKeys_Lambda_ref_Lambda_374_c1ec9 { _empty: 0 },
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
            &mut maglev_KnaMap_ValueNode_ptr_ValueNode_ptr_RemapKeys_Lambda_ref_Lambda_374_4bc15 { _empty: 0 },
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct maglev_KnaMap_0f6e_RemapKeys_Lambda_Lambda_374_112c2 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct maglev_KnaMap_0f6e_RemapKeys_Lambda_Lambda_374_189aa {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct maglev_KnaMap_58f6_RemapKeys_Lambda_Lambda_374_53018 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct maglev_KnaMap_ValueNode_ptr_ValueNode_ptr_RemapKeys_Lambda_ref_Lambda_374_4bc15 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct maglev_KnaMap_ValueNode_ptr_ValueNode_ptr_RemapKeys_Lambda_ref_Lambda_374_c1ec9 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct maglev_KnaMap_58f6_RemapKeys_Lambda_Lambda_374_3825f {
    pub _empty: u8,
}

impl maglev_KnaMap_58f6_RemapKeys_Lambda_Lambda_374_53018 {
    #[inline]
    pub unsafe fn call(this: *const Self, dst: *mut *mut ValueNode, src: *mut ValueNode) { *dst = src; }
}

impl maglev_KnaMap_58f6_RemapKeys_Lambda_Lambda_374_3825f {
    #[inline]
    pub unsafe fn call(this: *const Self, dst: *mut *mut ValueNode, src: *mut ValueNode) { *dst = src; }
}

impl maglev_KnaMap_0f6e_RemapKeys_Lambda_Lambda_374_112c2 {
    #[inline]
    pub unsafe fn call(this: *const Self, dst: *mut *mut ValueNode, src: *mut ValueNode) { *dst = src; }
}

impl maglev_KnaMap_0f6e_RemapKeys_Lambda_Lambda_374_189aa {
    #[inline]
    pub unsafe fn call(this: *const Self, dst: *mut *mut ValueNode, src: *mut ValueNode) { *dst = src; }
}

impl maglev_KnaMap_ValueNode_ptr_ValueNode_ptr_RemapKeys_Lambda_ref_Lambda_374_c1ec9 {
    #[inline]
    pub unsafe fn call(this: *const Self, dst: *mut *mut ValueNode, src: *mut ValueNode) { *dst = src; }
}

impl maglev_KnaMap_ValueNode_ptr_ValueNode_ptr_RemapKeys_Lambda_ref_Lambda_374_4bc15 {
    #[inline]
    pub unsafe fn call(this: *const Self, dst: *mut *mut ValueNode, src: *mut ValueNode) { *dst = src; }
}

impl KnaMap_58f6 {
    // Visits entries in ascending key order, erasing those for which
    // `pred(const Key&, Value&)` returns true. `pred` may mutate `Value&` in
    // place for surviving entries. Preserves shared leaves when no entry in a
    // leaf is erased or modified.
    #[inline]
    pub unsafe fn EraseIf_Lambda(
        this: *mut Self,
        pred: *mut KnownNodeAspects_RemoveBackedgeNodesIf_Lambda_552,
    ) -> usize {
        if (*this).root_.is_null() {
            return 0;
        }
        let process_leaf = KnaMap_58f6_EraseIf_Lambda_Lambda_385 { pred };
        if (*(*this).root_).is_leaf {
            let mut leaf = (*this).root_ as *mut KnaMap_58f6_LeafNode;
            let old_count = (*leaf).base.num_keys as usize;
            let write_idx = KnaMap_58f6_EraseIf_Lambda_Lambda_385::maglev_call_Lambda_LeafNode_ptr_ref_bool_Lambda_ref_const_385_7b617(&raw const process_leaf, &raw mut leaf, (*leaf).base.ref_count == 1, &mut KnaMap_58f6_EraseIf_Lambda_Lambda_438 { this_: this });
            let erased: usize = old_count.wrapping_sub(write_idx);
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
        base_SmallVector_LeafNode_ptr_64_7c312::ctor(old_leaves);
        let _old_leaves = rt::guard(old_leaves);
        Self::CollectLeaves((*this).root_, old_leaves);
        rt::local!(out_leaves, base_SmallVector_LeafNode_ptr_64_7c312);
        base_SmallVector_LeafNode_ptr_64_7c312::ctor(out_leaves);
        let _out_leaves = rt::guard(out_leaves);
        let mut tree_detached: bool = false;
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
        };
        let old_total_size = (*this).size_ as usize;
        let mut new_total_size: usize = 0;
        while leaf_idx < base_SmallVector_LeafNode_ptr_64_7c312::size(old_leaves) {
            'next: {
                let mut leaf = *base_SmallVector_LeafNode_ptr_64_7c312::op_index(old_leaves, leaf_idx);
                let old_count = (*leaf).base.num_keys as usize;
                let write_idx = KnaMap_58f6_EraseIf_Lambda_Lambda_385::maglev_call_Lambda_LeafNode_ptr_ref_bool_Lambda_ref_const_385_79015(&raw const process_leaf, &raw mut leaf, tree_detached && (*leaf).base.ref_count == 1, &mut KnaMap_58f6_EraseIf_Lambda_Lambda_485 { ensure_detached: &raw mut ensure_detached, this_: this });
                if write_idx == 0 {
                    KnaMap_58f6_EraseIf_Lambda_Lambda_467::call(&raw const ensure_detached);
                    Self::Release(this, leaf as *mut KnaMap_58f6_TreeNodeBase);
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
}

impl KnaMap_0f6e {
    #[inline]
    pub unsafe fn maglev_EraseIf_Lambda_Lambda_ref_382_8ffee(
        this: *mut Self,
        pred: *mut KnaMap_0f6e_erase_Lambda,
    ) -> usize {
        if (*this).root_.is_null() {
            return 0;
        }
        let process_leaf = maglev_KnaMap_0f6e_EraseIf_Lambda_Lambda_385_1d373 { pred };
        if (*(*this).root_).is_leaf {
            let mut leaf = (*this).root_ as *mut KnaMap_0f6e_LeafNode;
            let old_count = (*leaf).base.num_keys as usize;
            let write_idx = maglev_KnaMap_0f6e_EraseIf_Lambda_Lambda_385_1d373::maglev_call_Lambda_LeafNode_ptr_ref_bool_Lambda_ref_const_385_03b6a(&raw const process_leaf, &raw mut leaf, (*leaf).base.ref_count == 1, &mut maglev_KnaMap_0f6e_EraseIf_Lambda_Lambda_438_157ae { this_: this });
            let erased: usize = old_count.wrapping_sub(write_idx);
            if erased == 0 {
                return 0;
            }
            if write_idx == 0 {
                Self::Release(this, (*this).root_);
                (*this).root_ = std::ptr::null_mut::<KnaMap_0f6e_TreeNodeBase>();
                (*this).size_ = 0;
                return erased;
            }
            (*leaf).base.num_keys = write_idx as u16;
            (*this).size_ = (*this).size_.wrapping_sub(erased as u32);
            return erased;
        }
        rt::local!(old_leaves, base_SmallVector_LeafNode_ptr_64_b908c);
        base_SmallVector_LeafNode_ptr_64_b908c::ctor(old_leaves);
        let _old_leaves = rt::guard(old_leaves);
        Self::CollectLeaves((*this).root_, old_leaves);
        rt::local!(out_leaves, base_SmallVector_LeafNode_ptr_64_b908c);
        base_SmallVector_LeafNode_ptr_64_b908c::ctor(out_leaves);
        let _out_leaves = rt::guard(out_leaves);
        let mut tree_detached: bool = false;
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
        };
        let old_total_size = (*this).size_ as usize;
        let mut new_total_size: usize = 0;
        while leaf_idx < base_SmallVector_LeafNode_ptr_64_b908c::size(old_leaves) {
            'next: {
                let mut leaf = *base_SmallVector_LeafNode_ptr_64_b908c::op_index(old_leaves, leaf_idx);
                let old_count = (*leaf).base.num_keys as usize;
                let write_idx = maglev_KnaMap_0f6e_EraseIf_Lambda_Lambda_385_1d373::maglev_call_Lambda_LeafNode_ptr_ref_bool_Lambda_ref_const_385_66223(&raw const process_leaf, &raw mut leaf, tree_detached && (*leaf).base.ref_count == 1, &mut maglev_KnaMap_0f6e_EraseIf_Lambda_Lambda_485_3f155 { ensure_detached: &raw mut ensure_detached, this_: this });
                if write_idx == 0 {
                    maglev_KnaMap_0f6e_EraseIf_Lambda_Lambda_467_61096::call(&raw const ensure_detached);
                    Self::Release(this, leaf as *mut KnaMap_0f6e_TreeNodeBase);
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
    pub unsafe fn maglev_EraseIf_Lambda_Lambda_ref_382_05eb1(
        this: *mut Self,
        pred: *mut KnownNodeAspects_RemoveBackedgeNodesIf_Lambda_call_Lambda_558,
    ) -> usize {
        if (*this).root_.is_null() {
            return 0;
        }
        let process_leaf = maglev_KnaMap_0f6e_EraseIf_Lambda_Lambda_385_3cce5 { pred };
        if (*(*this).root_).is_leaf {
            let mut leaf = (*this).root_ as *mut KnaMap_0f6e_LeafNode;
            let old_count = (*leaf).base.num_keys as usize;
            let write_idx = maglev_KnaMap_0f6e_EraseIf_Lambda_Lambda_385_3cce5::maglev_call_Lambda_LeafNode_ptr_ref_bool_Lambda_ref_const_385_91cb1(&raw const process_leaf, &raw mut leaf, (*leaf).base.ref_count == 1, &mut maglev_KnaMap_0f6e_EraseIf_Lambda_Lambda_438_64edd { this_: this });
            let erased: usize = old_count.wrapping_sub(write_idx);
            if erased == 0 {
                return 0;
            }
            if write_idx == 0 {
                Self::Release(this, (*this).root_);
                (*this).root_ = std::ptr::null_mut::<KnaMap_0f6e_TreeNodeBase>();
                (*this).size_ = 0;
                return erased;
            }
            (*leaf).base.num_keys = write_idx as u16;
            (*this).size_ = (*this).size_.wrapping_sub(erased as u32);
            return erased;
        }
        rt::local!(old_leaves, base_SmallVector_LeafNode_ptr_64_b908c);
        base_SmallVector_LeafNode_ptr_64_b908c::ctor(old_leaves);
        let _old_leaves = rt::guard(old_leaves);
        Self::CollectLeaves((*this).root_, old_leaves);
        rt::local!(out_leaves, base_SmallVector_LeafNode_ptr_64_b908c);
        base_SmallVector_LeafNode_ptr_64_b908c::ctor(out_leaves);
        let _out_leaves = rt::guard(out_leaves);
        let mut tree_detached: bool = false;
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
        };
        let old_total_size = (*this).size_ as usize;
        let mut new_total_size: usize = 0;
        while leaf_idx < base_SmallVector_LeafNode_ptr_64_b908c::size(old_leaves) {
            'next: {
                let mut leaf = *base_SmallVector_LeafNode_ptr_64_b908c::op_index(old_leaves, leaf_idx);
                let old_count = (*leaf).base.num_keys as usize;
                let write_idx = maglev_KnaMap_0f6e_EraseIf_Lambda_Lambda_385_3cce5::maglev_call_Lambda_LeafNode_ptr_ref_bool_Lambda_ref_const_385_97214(&raw const process_leaf, &raw mut leaf, tree_detached && (*leaf).base.ref_count == 1, &mut maglev_KnaMap_0f6e_EraseIf_Lambda_Lambda_485_0178b { ensure_detached: &raw mut ensure_detached, this_: this });
                if write_idx == 0 {
                    maglev_KnaMap_0f6e_EraseIf_Lambda_Lambda_467_96925::call(&raw const ensure_detached);
                    Self::Release(this, leaf as *mut KnaMap_0f6e_TreeNodeBase);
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
}

impl KnaMap_u32_AvailableExpression {
    #[inline]
    pub unsafe fn maglev_EraseIf_Lambda_Lambda_ref_382_ec9c9(
        this: *mut Self,
        pred: *mut KnaMap_u32_AvailableExpression_erase_Lambda,
    ) -> usize {
        if (*this).root_.is_null() {
            return 0;
        }
        let process_leaf = maglev_KnaMap_u32_AvailableExpression_EraseIf_Lambda_Lambda_385_63719 { pred };
        if (*(*this).root_).is_leaf {
            let mut leaf = (*this).root_ as *mut KnaMap_u32_AvailableExpression_LeafNode;
            let old_count = (*leaf).base.num_keys as usize;
            let write_idx = maglev_KnaMap_u32_AvailableExpression_EraseIf_Lambda_Lambda_385_63719::maglev_call_Lambda_LeafNode_ptr_ref_bool_Lambda_ref_const_385_1f32d(&raw const process_leaf, &raw mut leaf, (*leaf).base.ref_count == 1, &mut maglev_KnaMap_u32_AvailableExpression_EraseIf_Lambda_Lambda_438_df57e { this_: this });
            let erased: usize = old_count.wrapping_sub(write_idx);
            if erased == 0 {
                return 0;
            }
            if write_idx == 0 {
                Self::Release(this, (*this).root_);
                (*this).root_ = std::ptr::null_mut::<KnaMap_u32_AvailableExpression_TreeNodeBase>();
                (*this).size_ = 0;
                return erased;
            }
            (*leaf).base.num_keys = write_idx as u16;
            (*this).size_ = (*this).size_.wrapping_sub(erased as u32);
            return erased;
        }
        rt::local!(old_leaves, base_SmallVector_LeafNode_ptr_64_007d7);
        base_SmallVector_LeafNode_ptr_64_007d7::ctor(old_leaves);
        let _old_leaves = rt::guard(old_leaves);
        Self::CollectLeaves((*this).root_, old_leaves);
        rt::local!(out_leaves, base_SmallVector_LeafNode_ptr_64_007d7);
        base_SmallVector_LeafNode_ptr_64_007d7::ctor(out_leaves);
        let _out_leaves = rt::guard(out_leaves);
        let mut tree_detached: bool = false;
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
        };
        let old_total_size = (*this).size_ as usize;
        let mut new_total_size: usize = 0;
        while leaf_idx < base_SmallVector_LeafNode_ptr_64_007d7::size(old_leaves) {
            'next: {
                let mut leaf = *base_SmallVector_LeafNode_ptr_64_007d7::op_index(old_leaves, leaf_idx);
                let old_count = (*leaf).base.num_keys as usize;
                let write_idx = maglev_KnaMap_u32_AvailableExpression_EraseIf_Lambda_Lambda_385_63719::maglev_call_Lambda_LeafNode_ptr_ref_bool_Lambda_ref_const_385_6bbd8(&raw const process_leaf, &raw mut leaf, tree_detached && (*leaf).base.ref_count == 1, &mut maglev_KnaMap_u32_AvailableExpression_EraseIf_Lambda_Lambda_485_6cb8d { ensure_detached: &raw mut ensure_detached, this_: this });
                if write_idx == 0 {
                    maglev_KnaMap_u32_AvailableExpression_EraseIf_Lambda_Lambda_467_9386a::call(
                        &raw const ensure_detached,
                    );
                    Self::Release(this, leaf as *mut KnaMap_u32_AvailableExpression_TreeNodeBase);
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
        let process_leaf = maglev_KnaMap_u32_AvailableExpression_EraseIf_Lambda_Lambda_385_9539c { pred };
        if (*(*this).root_).is_leaf {
            let mut leaf = (*this).root_ as *mut KnaMap_u32_AvailableExpression_LeafNode;
            let old_count = (*leaf).base.num_keys as usize;
            let write_idx = maglev_KnaMap_u32_AvailableExpression_EraseIf_Lambda_Lambda_385_9539c::maglev_call_Lambda_LeafNode_ptr_ref_bool_Lambda_ref_const_385_d8ee0(&raw const process_leaf, &raw mut leaf, (*leaf).base.ref_count == 1, &mut maglev_KnaMap_u32_AvailableExpression_EraseIf_Lambda_Lambda_438_f247e { this_: this });
            let erased: usize = old_count.wrapping_sub(write_idx);
            if erased == 0 {
                return 0;
            }
            if write_idx == 0 {
                Self::Release(this, (*this).root_);
                (*this).root_ = std::ptr::null_mut::<KnaMap_u32_AvailableExpression_TreeNodeBase>();
                (*this).size_ = 0;
                return erased;
            }
            (*leaf).base.num_keys = write_idx as u16;
            (*this).size_ = (*this).size_.wrapping_sub(erased as u32);
            return erased;
        }
        rt::local!(old_leaves, base_SmallVector_LeafNode_ptr_64_007d7);
        base_SmallVector_LeafNode_ptr_64_007d7::ctor(old_leaves);
        let _old_leaves = rt::guard(old_leaves);
        Self::CollectLeaves((*this).root_, old_leaves);
        rt::local!(out_leaves, base_SmallVector_LeafNode_ptr_64_007d7);
        base_SmallVector_LeafNode_ptr_64_007d7::ctor(out_leaves);
        let _out_leaves = rt::guard(out_leaves);
        let mut tree_detached: bool = false;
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
        };
        let old_total_size = (*this).size_ as usize;
        let mut new_total_size: usize = 0;
        while leaf_idx < base_SmallVector_LeafNode_ptr_64_007d7::size(old_leaves) {
            'next: {
                let mut leaf = *base_SmallVector_LeafNode_ptr_64_007d7::op_index(old_leaves, leaf_idx);
                let old_count = (*leaf).base.num_keys as usize;
                let write_idx = maglev_KnaMap_u32_AvailableExpression_EraseIf_Lambda_Lambda_385_9539c::maglev_call_Lambda_LeafNode_ptr_ref_bool_Lambda_ref_const_385_fbd46(&raw const process_leaf, &raw mut leaf, tree_detached && (*leaf).base.ref_count == 1, &mut maglev_KnaMap_u32_AvailableExpression_EraseIf_Lambda_Lambda_485_8395f { ensure_detached: &raw mut ensure_detached, this_: this });
                if write_idx == 0 {
                    maglev_KnaMap_u32_AvailableExpression_EraseIf_Lambda_Lambda_467_6272b::call(
                        &raw const ensure_detached,
                    );
                    Self::Release(this, leaf as *mut KnaMap_u32_AvailableExpression_TreeNodeBase);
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
}

impl KnaMap_PropertyKey_959f {
    #[inline]
    pub unsafe fn maglev_EraseIf_Lambda_Lambda_ref_382_ad3cf(
        this: *mut Self,
        pred: *mut KnaMap_PropertyKey_959f_DestructivelyMergeWith_Lambda_ref_Lambda_ref_Lambda_537,
    ) -> usize {
        if (*this).root_.is_null() {
            return 0;
        }
        let process_leaf = maglev_KnaMap_PropertyKey_959f_EraseIf_Lambda_Lambda_385_749e7 { pred };
        if (*(*this).root_).is_leaf {
            let mut leaf = (*this).root_ as *mut KnaMap_PropertyKey_959f_LeafNode;
            let old_count = (*leaf).base.num_keys as usize;
            let write_idx = maglev_KnaMap_PropertyKey_959f_EraseIf_Lambda_Lambda_385_749e7::maglev_call_Lambda_LeafNode_ptr_ref_bool_Lambda_ref_const_385_c2e22(&raw const process_leaf, &raw mut leaf, (*leaf).base.ref_count == 1, &mut maglev_KnaMap_PropertyKey_959f_EraseIf_Lambda_Lambda_438_924e4 { this_: this });
            let erased: usize = old_count.wrapping_sub(write_idx);
            if erased == 0 {
                return 0;
            }
            if write_idx == 0 {
                Self::Release(this, (*this).root_);
                (*this).root_ = std::ptr::null_mut::<KnaMap_PropertyKey_959f_TreeNodeBase>();
                (*this).size_ = 0;
                return erased;
            }
            for i in write_idx..old_count {
                pair_PropertyKey_809d::dtor(KnaMap_PropertyKey_959f_LeafNode::entries(leaf).add(i));
            }
            (*leaf).base.num_keys = write_idx as u16;
            (*this).size_ = (*this).size_.wrapping_sub(erased as u32);
            return erased;
        }
        rt::local!(old_leaves, base_SmallVector_LeafNode_ptr_64_7b5b8);
        base_SmallVector_LeafNode_ptr_64_7b5b8::ctor(old_leaves);
        let _old_leaves = rt::guard(old_leaves);
        Self::CollectLeaves((*this).root_, old_leaves);
        rt::local!(out_leaves, base_SmallVector_LeafNode_ptr_64_7b5b8);
        base_SmallVector_LeafNode_ptr_64_7b5b8::ctor(out_leaves);
        let _out_leaves = rt::guard(out_leaves);
        let mut tree_detached: bool = false;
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
        };
        let old_total_size = (*this).size_ as usize;
        let mut new_total_size: usize = 0;
        while leaf_idx < base_SmallVector_LeafNode_ptr_64_7b5b8::size(old_leaves) {
            'next: {
                let mut leaf = *base_SmallVector_LeafNode_ptr_64_7b5b8::op_index(old_leaves, leaf_idx);
                let old_count = (*leaf).base.num_keys as usize;
                let write_idx = maglev_KnaMap_PropertyKey_959f_EraseIf_Lambda_Lambda_385_749e7::maglev_call_Lambda_LeafNode_ptr_ref_bool_Lambda_ref_const_385_bdf65(&raw const process_leaf, &raw mut leaf, tree_detached && (*leaf).base.ref_count == 1, &mut maglev_KnaMap_PropertyKey_959f_EraseIf_Lambda_Lambda_485_d3242 { ensure_detached: &raw mut ensure_detached, this_: this });
                if write_idx == 0 {
                    maglev_KnaMap_PropertyKey_959f_EraseIf_Lambda_Lambda_467_38ced::call(&raw const ensure_detached);
                    Self::Release(this, leaf as *mut KnaMap_PropertyKey_959f_TreeNodeBase);
                    break 'next;
                }
                if write_idx < old_count {
                    for i in write_idx..old_count {
                        pair_PropertyKey_809d::dtor(KnaMap_PropertyKey_959f_LeafNode::entries(leaf).add(i));
                    }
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
    pub unsafe fn maglev_EraseIf_Lambda_Lambda_ref_382_f02d9(
        this: *mut Self,
        pred: *mut KnownNodeAspects_RemoveBackedgeNodesIf_Lambda_call_Lambda_541,
    ) -> usize {
        if (*this).root_.is_null() {
            return 0;
        }
        let process_leaf = maglev_KnaMap_PropertyKey_959f_EraseIf_Lambda_Lambda_385_6a253 { pred };
        if (*(*this).root_).is_leaf {
            let mut leaf = (*this).root_ as *mut KnaMap_PropertyKey_959f_LeafNode;
            let old_count = (*leaf).base.num_keys as usize;
            let write_idx = maglev_KnaMap_PropertyKey_959f_EraseIf_Lambda_Lambda_385_6a253::maglev_call_Lambda_LeafNode_ptr_ref_bool_Lambda_ref_const_385_97e3a(&raw const process_leaf, &raw mut leaf, (*leaf).base.ref_count == 1, &mut maglev_KnaMap_PropertyKey_959f_EraseIf_Lambda_Lambda_438_e5035 { this_: this });
            let erased: usize = old_count.wrapping_sub(write_idx);
            if erased == 0 {
                return 0;
            }
            if write_idx == 0 {
                Self::Release(this, (*this).root_);
                (*this).root_ = std::ptr::null_mut::<KnaMap_PropertyKey_959f_TreeNodeBase>();
                (*this).size_ = 0;
                return erased;
            }
            for i in write_idx..old_count {
                pair_PropertyKey_809d::dtor(KnaMap_PropertyKey_959f_LeafNode::entries(leaf).add(i));
            }
            (*leaf).base.num_keys = write_idx as u16;
            (*this).size_ = (*this).size_.wrapping_sub(erased as u32);
            return erased;
        }
        rt::local!(old_leaves, base_SmallVector_LeafNode_ptr_64_7b5b8);
        base_SmallVector_LeafNode_ptr_64_7b5b8::ctor(old_leaves);
        let _old_leaves = rt::guard(old_leaves);
        Self::CollectLeaves((*this).root_, old_leaves);
        rt::local!(out_leaves, base_SmallVector_LeafNode_ptr_64_7b5b8);
        base_SmallVector_LeafNode_ptr_64_7b5b8::ctor(out_leaves);
        let _out_leaves = rt::guard(out_leaves);
        let mut tree_detached: bool = false;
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
        };
        let old_total_size = (*this).size_ as usize;
        let mut new_total_size: usize = 0;
        while leaf_idx < base_SmallVector_LeafNode_ptr_64_7b5b8::size(old_leaves) {
            'next: {
                let mut leaf = *base_SmallVector_LeafNode_ptr_64_7b5b8::op_index(old_leaves, leaf_idx);
                let old_count = (*leaf).base.num_keys as usize;
                let write_idx = maglev_KnaMap_PropertyKey_959f_EraseIf_Lambda_Lambda_385_6a253::maglev_call_Lambda_LeafNode_ptr_ref_bool_Lambda_ref_const_385_e68fc(&raw const process_leaf, &raw mut leaf, tree_detached && (*leaf).base.ref_count == 1, &mut maglev_KnaMap_PropertyKey_959f_EraseIf_Lambda_Lambda_485_cf381 { ensure_detached: &raw mut ensure_detached, this_: this });
                if write_idx == 0 {
                    maglev_KnaMap_PropertyKey_959f_EraseIf_Lambda_Lambda_467_aa27a::call(&raw const ensure_detached);
                    Self::Release(this, leaf as *mut KnaMap_PropertyKey_959f_TreeNodeBase);
                    break 'next;
                }
                if write_idx < old_count {
                    for i in write_idx..old_count {
                        pair_PropertyKey_809d::dtor(KnaMap_PropertyKey_959f_LeafNode::entries(leaf).add(i));
                    }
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
    pub unsafe fn maglev_EraseIf_Lambda_Lambda_ref_382_e3643(
        this: *mut Self,
        pred: *mut KnownNodeAspects_ctor_Lambda_790,
    ) -> usize {
        if (*this).root_.is_null() {
            return 0;
        }
        let process_leaf = maglev_KnaMap_PropertyKey_959f_EraseIf_Lambda_Lambda_385_5231f { pred };
        if (*(*this).root_).is_leaf {
            let mut leaf = (*this).root_ as *mut KnaMap_PropertyKey_959f_LeafNode;
            let old_count = (*leaf).base.num_keys as usize;
            let write_idx = maglev_KnaMap_PropertyKey_959f_EraseIf_Lambda_Lambda_385_5231f::maglev_call_Lambda_LeafNode_ptr_ref_bool_Lambda_ref_const_385_92e6c(&raw const process_leaf, &raw mut leaf, (*leaf).base.ref_count == 1, &mut maglev_KnaMap_PropertyKey_959f_EraseIf_Lambda_Lambda_438_feb2d { this_: this });
            let erased: usize = old_count.wrapping_sub(write_idx);
            if erased == 0 {
                return 0;
            }
            if write_idx == 0 {
                Self::Release(this, (*this).root_);
                (*this).root_ = std::ptr::null_mut::<KnaMap_PropertyKey_959f_TreeNodeBase>();
                (*this).size_ = 0;
                return erased;
            }
            for i in write_idx..old_count {
                pair_PropertyKey_809d::dtor(KnaMap_PropertyKey_959f_LeafNode::entries(leaf).add(i));
            }
            (*leaf).base.num_keys = write_idx as u16;
            (*this).size_ = (*this).size_.wrapping_sub(erased as u32);
            return erased;
        }
        rt::local!(old_leaves, base_SmallVector_LeafNode_ptr_64_7b5b8);
        base_SmallVector_LeafNode_ptr_64_7b5b8::ctor(old_leaves);
        let _old_leaves = rt::guard(old_leaves);
        Self::CollectLeaves((*this).root_, old_leaves);
        rt::local!(out_leaves, base_SmallVector_LeafNode_ptr_64_7b5b8);
        base_SmallVector_LeafNode_ptr_64_7b5b8::ctor(out_leaves);
        let _out_leaves = rt::guard(out_leaves);
        let mut tree_detached: bool = false;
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
        };
        let old_total_size = (*this).size_ as usize;
        let mut new_total_size: usize = 0;
        while leaf_idx < base_SmallVector_LeafNode_ptr_64_7b5b8::size(old_leaves) {
            'next: {
                let mut leaf = *base_SmallVector_LeafNode_ptr_64_7b5b8::op_index(old_leaves, leaf_idx);
                let old_count = (*leaf).base.num_keys as usize;
                let write_idx = maglev_KnaMap_PropertyKey_959f_EraseIf_Lambda_Lambda_385_5231f::maglev_call_Lambda_LeafNode_ptr_ref_bool_Lambda_ref_const_385_1e72c(&raw const process_leaf, &raw mut leaf, tree_detached && (*leaf).base.ref_count == 1, &mut maglev_KnaMap_PropertyKey_959f_EraseIf_Lambda_Lambda_485_a811d { ensure_detached: &raw mut ensure_detached, this_: this });
                if write_idx == 0 {
                    maglev_KnaMap_PropertyKey_959f_EraseIf_Lambda_Lambda_467_579f9::call(&raw const ensure_detached);
                    Self::Release(this, leaf as *mut KnaMap_PropertyKey_959f_TreeNodeBase);
                    break 'next;
                }
                if write_idx < old_count {
                    for i in write_idx..old_count {
                        pair_PropertyKey_809d::dtor(KnaMap_PropertyKey_959f_LeafNode::entries(leaf).add(i));
                    }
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
}

impl KnaMap_ValueNode_ptr_ValueNode_ptr {
    #[inline]
    pub unsafe fn maglev_EraseIf_Lambda_Lambda_ref_382_30ec2(
        this: *mut Self,
        pred: *mut KnaMap_ValueNode_ptr_ValueNode_ptr_DestructivelyMergeWith_Lambda_ref_Lambda_ref_Lambda_537,
    ) -> usize {
        if (*this).root_.is_null() {
            return 0;
        }
        let process_leaf = maglev_KnaMap_ValueNode_ptr_ValueNode_ptr_EraseIf_Lambda_Lambda_385_cca4a { pred };
        if (*(*this).root_).is_leaf {
            let mut leaf = (*this).root_ as *mut KnaMap_ValueNode_ptr_ValueNode_ptr_LeafNode;
            let old_count = (*leaf).base.num_keys as usize;
            let write_idx = maglev_KnaMap_ValueNode_ptr_ValueNode_ptr_EraseIf_Lambda_Lambda_385_cca4a::maglev_call_Lambda_LeafNode_ptr_ref_bool_Lambda_ref_const_385_ba239(&raw const process_leaf, &raw mut leaf, (*leaf).base.ref_count == 1, &mut maglev_KnaMap_ValueNode_ptr_ValueNode_ptr_EraseIf_Lambda_Lambda_438_cb1b9 { this_: this });
            let erased: usize = old_count.wrapping_sub(write_idx);
            if erased == 0 {
                return 0;
            }
            if write_idx == 0 {
                Self::Release(this, (*this).root_);
                (*this).root_ = std::ptr::null_mut::<KnaMap_ValueNode_ptr_ValueNode_ptr_TreeNodeBase>();
                (*this).size_ = 0;
                return erased;
            }
            (*leaf).base.num_keys = write_idx as u16;
            (*this).size_ = (*this).size_.wrapping_sub(erased as u32);
            return erased;
        }
        rt::local!(old_leaves, base_SmallVector_LeafNode_ptr_64_c9620);
        base_SmallVector_LeafNode_ptr_64_c9620::ctor(old_leaves);
        let _old_leaves = rt::guard(old_leaves);
        Self::CollectLeaves((*this).root_, old_leaves);
        rt::local!(out_leaves, base_SmallVector_LeafNode_ptr_64_c9620);
        base_SmallVector_LeafNode_ptr_64_c9620::ctor(out_leaves);
        let _out_leaves = rt::guard(out_leaves);
        let mut tree_detached: bool = false;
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
        };
        let old_total_size = (*this).size_ as usize;
        let mut new_total_size: usize = 0;
        while leaf_idx < base_SmallVector_LeafNode_ptr_64_c9620::size(old_leaves) {
            'next: {
                let mut leaf = *base_SmallVector_LeafNode_ptr_64_c9620::op_index(old_leaves, leaf_idx);
                let old_count = (*leaf).base.num_keys as usize;
                let write_idx = maglev_KnaMap_ValueNode_ptr_ValueNode_ptr_EraseIf_Lambda_Lambda_385_cca4a::maglev_call_Lambda_LeafNode_ptr_ref_bool_Lambda_ref_const_385_4e8ba(&raw const process_leaf, &raw mut leaf, tree_detached && (*leaf).base.ref_count == 1, &mut maglev_KnaMap_ValueNode_ptr_ValueNode_ptr_EraseIf_Lambda_Lambda_485_a6976 { ensure_detached: &raw mut ensure_detached, this_: this });
                if write_idx == 0 {
                    maglev_KnaMap_ValueNode_ptr_ValueNode_ptr_EraseIf_Lambda_Lambda_467_a8af2::call(
                        &raw const ensure_detached,
                    );
                    Self::Release(this, leaf as *mut KnaMap_ValueNode_ptr_ValueNode_ptr_TreeNodeBase);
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
    pub unsafe fn maglev_EraseIf_Lambda_Lambda_ref_382_ceac1(
        this: *mut Self,
        pred: *mut KnownNodeAspects_MergeForLoop_Lambda_call_Lambda_390,
    ) -> usize {
        if (*this).root_.is_null() {
            return 0;
        }
        let process_leaf = maglev_KnaMap_ValueNode_ptr_ValueNode_ptr_EraseIf_Lambda_Lambda_385_dceb2 { pred };
        if (*(*this).root_).is_leaf {
            let mut leaf = (*this).root_ as *mut KnaMap_ValueNode_ptr_ValueNode_ptr_LeafNode;
            let old_count = (*leaf).base.num_keys as usize;
            let write_idx = maglev_KnaMap_ValueNode_ptr_ValueNode_ptr_EraseIf_Lambda_Lambda_385_dceb2::maglev_call_Lambda_LeafNode_ptr_ref_bool_Lambda_ref_const_385_cda10(&raw const process_leaf, &raw mut leaf, (*leaf).base.ref_count == 1, &mut maglev_KnaMap_ValueNode_ptr_ValueNode_ptr_EraseIf_Lambda_Lambda_438_ee38e { this_: this });
            let erased: usize = old_count.wrapping_sub(write_idx);
            if erased == 0 {
                return 0;
            }
            if write_idx == 0 {
                Self::Release(this, (*this).root_);
                (*this).root_ = std::ptr::null_mut::<KnaMap_ValueNode_ptr_ValueNode_ptr_TreeNodeBase>();
                (*this).size_ = 0;
                return erased;
            }
            (*leaf).base.num_keys = write_idx as u16;
            (*this).size_ = (*this).size_.wrapping_sub(erased as u32);
            return erased;
        }
        rt::local!(old_leaves, base_SmallVector_LeafNode_ptr_64_c9620);
        base_SmallVector_LeafNode_ptr_64_c9620::ctor(old_leaves);
        let _old_leaves = rt::guard(old_leaves);
        Self::CollectLeaves((*this).root_, old_leaves);
        rt::local!(out_leaves, base_SmallVector_LeafNode_ptr_64_c9620);
        base_SmallVector_LeafNode_ptr_64_c9620::ctor(out_leaves);
        let _out_leaves = rt::guard(out_leaves);
        let mut tree_detached: bool = false;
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
        };
        let old_total_size = (*this).size_ as usize;
        let mut new_total_size: usize = 0;
        while leaf_idx < base_SmallVector_LeafNode_ptr_64_c9620::size(old_leaves) {
            'next: {
                let mut leaf = *base_SmallVector_LeafNode_ptr_64_c9620::op_index(old_leaves, leaf_idx);
                let old_count = (*leaf).base.num_keys as usize;
                let write_idx = maglev_KnaMap_ValueNode_ptr_ValueNode_ptr_EraseIf_Lambda_Lambda_385_dceb2::maglev_call_Lambda_LeafNode_ptr_ref_bool_Lambda_ref_const_385_0fd3d(&raw const process_leaf, &raw mut leaf, tree_detached && (*leaf).base.ref_count == 1, &mut maglev_KnaMap_ValueNode_ptr_ValueNode_ptr_EraseIf_Lambda_Lambda_485_9b3d2 { ensure_detached: &raw mut ensure_detached, this_: this });
                if write_idx == 0 {
                    maglev_KnaMap_ValueNode_ptr_ValueNode_ptr_EraseIf_Lambda_Lambda_467_26040::call(
                        &raw const ensure_detached,
                    );
                    Self::Release(this, leaf as *mut KnaMap_ValueNode_ptr_ValueNode_ptr_TreeNodeBase);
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
    pub unsafe fn maglev_EraseIf_Lambda_Lambda_ref_382_8d5af(
        this: *mut Self,
        pred: *mut KnownNodeAspects_RemoveBackedgeNodesIf_Lambda_call_Lambda_call_Lambda,
    ) -> usize {
        if (*this).root_.is_null() {
            return 0;
        }
        let process_leaf = maglev_KnaMap_ValueNode_ptr_ValueNode_ptr_EraseIf_Lambda_Lambda_385_4b086 { pred };
        if (*(*this).root_).is_leaf {
            let mut leaf = (*this).root_ as *mut KnaMap_ValueNode_ptr_ValueNode_ptr_LeafNode;
            let old_count = (*leaf).base.num_keys as usize;
            let write_idx = maglev_KnaMap_ValueNode_ptr_ValueNode_ptr_EraseIf_Lambda_Lambda_385_4b086::maglev_call_Lambda_LeafNode_ptr_ref_bool_Lambda_ref_const_385_30d6f(&raw const process_leaf, &raw mut leaf, (*leaf).base.ref_count == 1, &mut maglev_KnaMap_ValueNode_ptr_ValueNode_ptr_EraseIf_Lambda_Lambda_438_d0d89 { this_: this });
            let erased: usize = old_count.wrapping_sub(write_idx);
            if erased == 0 {
                return 0;
            }
            if write_idx == 0 {
                Self::Release(this, (*this).root_);
                (*this).root_ = std::ptr::null_mut::<KnaMap_ValueNode_ptr_ValueNode_ptr_TreeNodeBase>();
                (*this).size_ = 0;
                return erased;
            }
            (*leaf).base.num_keys = write_idx as u16;
            (*this).size_ = (*this).size_.wrapping_sub(erased as u32);
            return erased;
        }
        rt::local!(old_leaves, base_SmallVector_LeafNode_ptr_64_c9620);
        base_SmallVector_LeafNode_ptr_64_c9620::ctor(old_leaves);
        let _old_leaves = rt::guard(old_leaves);
        Self::CollectLeaves((*this).root_, old_leaves);
        rt::local!(out_leaves, base_SmallVector_LeafNode_ptr_64_c9620);
        base_SmallVector_LeafNode_ptr_64_c9620::ctor(out_leaves);
        let _out_leaves = rt::guard(out_leaves);
        let mut tree_detached: bool = false;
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
        };
        let old_total_size = (*this).size_ as usize;
        let mut new_total_size: usize = 0;
        while leaf_idx < base_SmallVector_LeafNode_ptr_64_c9620::size(old_leaves) {
            'next: {
                let mut leaf = *base_SmallVector_LeafNode_ptr_64_c9620::op_index(old_leaves, leaf_idx);
                let old_count = (*leaf).base.num_keys as usize;
                let write_idx = maglev_KnaMap_ValueNode_ptr_ValueNode_ptr_EraseIf_Lambda_Lambda_385_4b086::maglev_call_Lambda_LeafNode_ptr_ref_bool_Lambda_ref_const_385_57ee7(&raw const process_leaf, &raw mut leaf, tree_detached && (*leaf).base.ref_count == 1, &mut maglev_KnaMap_ValueNode_ptr_ValueNode_ptr_EraseIf_Lambda_Lambda_485_97c58 { ensure_detached: &raw mut ensure_detached, this_: this });
                if write_idx == 0 {
                    maglev_KnaMap_ValueNode_ptr_ValueNode_ptr_EraseIf_Lambda_Lambda_467_643c9::call(
                        &raw const ensure_detached,
                    );
                    Self::Release(this, leaf as *mut KnaMap_ValueNode_ptr_ValueNode_ptr_TreeNodeBase);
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
    pub unsafe fn maglev_EraseIf_Lambda_Lambda_ref_382_df26d(
        this: *mut Self,
        pred: *mut KnownNodeAspects_ClearUnstableNodeAspectsForElementsTransition_Lambda_700,
    ) -> usize {
        if (*this).root_.is_null() {
            return 0;
        }
        let process_leaf = maglev_KnaMap_ValueNode_ptr_ValueNode_ptr_EraseIf_Lambda_Lambda_385_e8aae { pred };
        if (*(*this).root_).is_leaf {
            let mut leaf = (*this).root_ as *mut KnaMap_ValueNode_ptr_ValueNode_ptr_LeafNode;
            let old_count = (*leaf).base.num_keys as usize;
            let write_idx = maglev_KnaMap_ValueNode_ptr_ValueNode_ptr_EraseIf_Lambda_Lambda_385_e8aae::maglev_call_Lambda_LeafNode_ptr_ref_bool_Lambda_ref_const_385_3b2f5(&raw const process_leaf, &raw mut leaf, (*leaf).base.ref_count == 1, &mut maglev_KnaMap_ValueNode_ptr_ValueNode_ptr_EraseIf_Lambda_Lambda_438_bd7ca { this_: this });
            let erased: usize = old_count.wrapping_sub(write_idx);
            if erased == 0 {
                return 0;
            }
            if write_idx == 0 {
                Self::Release(this, (*this).root_);
                (*this).root_ = std::ptr::null_mut::<KnaMap_ValueNode_ptr_ValueNode_ptr_TreeNodeBase>();
                (*this).size_ = 0;
                return erased;
            }
            (*leaf).base.num_keys = write_idx as u16;
            (*this).size_ = (*this).size_.wrapping_sub(erased as u32);
            return erased;
        }
        rt::local!(old_leaves, base_SmallVector_LeafNode_ptr_64_c9620);
        base_SmallVector_LeafNode_ptr_64_c9620::ctor(old_leaves);
        let _old_leaves = rt::guard(old_leaves);
        Self::CollectLeaves((*this).root_, old_leaves);
        rt::local!(out_leaves, base_SmallVector_LeafNode_ptr_64_c9620);
        base_SmallVector_LeafNode_ptr_64_c9620::ctor(out_leaves);
        let _out_leaves = rt::guard(out_leaves);
        let mut tree_detached: bool = false;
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
        };
        let old_total_size = (*this).size_ as usize;
        let mut new_total_size: usize = 0;
        while leaf_idx < base_SmallVector_LeafNode_ptr_64_c9620::size(old_leaves) {
            'next: {
                let mut leaf = *base_SmallVector_LeafNode_ptr_64_c9620::op_index(old_leaves, leaf_idx);
                let old_count = (*leaf).base.num_keys as usize;
                let write_idx = maglev_KnaMap_ValueNode_ptr_ValueNode_ptr_EraseIf_Lambda_Lambda_385_e8aae::maglev_call_Lambda_LeafNode_ptr_ref_bool_Lambda_ref_const_385_d904f(&raw const process_leaf, &raw mut leaf, tree_detached && (*leaf).base.ref_count == 1, &mut maglev_KnaMap_ValueNode_ptr_ValueNode_ptr_EraseIf_Lambda_Lambda_485_ec88a { ensure_detached: &raw mut ensure_detached, this_: this });
                if write_idx == 0 {
                    maglev_KnaMap_ValueNode_ptr_ValueNode_ptr_EraseIf_Lambda_Lambda_467_22fa1::call(
                        &raw const ensure_detached,
                    );
                    Self::Release(this, leaf as *mut KnaMap_ValueNode_ptr_ValueNode_ptr_TreeNodeBase);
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
    pub unsafe fn maglev_EraseIf_Lambda_Lambda_ref_382_9c65f(
        this: *mut Self,
        pred: *mut KnownNodeAspects_ctor_Lambda_call_Lambda,
    ) -> usize {
        if (*this).root_.is_null() {
            return 0;
        }
        let process_leaf = maglev_KnaMap_ValueNode_ptr_ValueNode_ptr_EraseIf_Lambda_Lambda_385_a1f04 { pred };
        if (*(*this).root_).is_leaf {
            let mut leaf = (*this).root_ as *mut KnaMap_ValueNode_ptr_ValueNode_ptr_LeafNode;
            let old_count = (*leaf).base.num_keys as usize;
            let write_idx = maglev_KnaMap_ValueNode_ptr_ValueNode_ptr_EraseIf_Lambda_Lambda_385_a1f04::maglev_call_Lambda_LeafNode_ptr_ref_bool_Lambda_ref_const_385_552bc(&raw const process_leaf, &raw mut leaf, (*leaf).base.ref_count == 1, &mut maglev_KnaMap_ValueNode_ptr_ValueNode_ptr_EraseIf_Lambda_Lambda_438_8705c { this_: this });
            let erased: usize = old_count.wrapping_sub(write_idx);
            if erased == 0 {
                return 0;
            }
            if write_idx == 0 {
                Self::Release(this, (*this).root_);
                (*this).root_ = std::ptr::null_mut::<KnaMap_ValueNode_ptr_ValueNode_ptr_TreeNodeBase>();
                (*this).size_ = 0;
                return erased;
            }
            (*leaf).base.num_keys = write_idx as u16;
            (*this).size_ = (*this).size_.wrapping_sub(erased as u32);
            return erased;
        }
        rt::local!(old_leaves, base_SmallVector_LeafNode_ptr_64_c9620);
        base_SmallVector_LeafNode_ptr_64_c9620::ctor(old_leaves);
        let _old_leaves = rt::guard(old_leaves);
        Self::CollectLeaves((*this).root_, old_leaves);
        rt::local!(out_leaves, base_SmallVector_LeafNode_ptr_64_c9620);
        base_SmallVector_LeafNode_ptr_64_c9620::ctor(out_leaves);
        let _out_leaves = rt::guard(out_leaves);
        let mut tree_detached: bool = false;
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
        };
        let old_total_size = (*this).size_ as usize;
        let mut new_total_size: usize = 0;
        while leaf_idx < base_SmallVector_LeafNode_ptr_64_c9620::size(old_leaves) {
            'next: {
                let mut leaf = *base_SmallVector_LeafNode_ptr_64_c9620::op_index(old_leaves, leaf_idx);
                let old_count = (*leaf).base.num_keys as usize;
                let write_idx = maglev_KnaMap_ValueNode_ptr_ValueNode_ptr_EraseIf_Lambda_Lambda_385_a1f04::maglev_call_Lambda_LeafNode_ptr_ref_bool_Lambda_ref_const_385_e18a3(&raw const process_leaf, &raw mut leaf, tree_detached && (*leaf).base.ref_count == 1, &mut maglev_KnaMap_ValueNode_ptr_ValueNode_ptr_EraseIf_Lambda_Lambda_485_7c3ba { ensure_detached: &raw mut ensure_detached, this_: this });
                if write_idx == 0 {
                    maglev_KnaMap_ValueNode_ptr_ValueNode_ptr_EraseIf_Lambda_Lambda_467_edc2f::call(
                        &raw const ensure_detached,
                    );
                    Self::Release(this, leaf as *mut KnaMap_ValueNode_ptr_ValueNode_ptr_TreeNodeBase);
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
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct maglev_KnaMap_u32_AvailableExpression_EraseIf_Lambda_Lambda_385_63719 {
    pub pred: *mut KnaMap_u32_AvailableExpression_erase_Lambda,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct KnaMap_58f6_EraseIf_Lambda_Lambda_385 {
    pub pred: *mut KnownNodeAspects_RemoveBackedgeNodesIf_Lambda_552,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct maglev_KnaMap_ValueNode_ptr_ValueNode_ptr_EraseIf_Lambda_Lambda_385_a1f04 {
    pub pred: *mut KnownNodeAspects_ctor_Lambda_call_Lambda,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct maglev_KnaMap_ValueNode_ptr_ValueNode_ptr_EraseIf_Lambda_Lambda_385_cca4a {
    pub pred: *mut KnaMap_ValueNode_ptr_ValueNode_ptr_DestructivelyMergeWith_Lambda_ref_Lambda_ref_Lambda_537,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct maglev_KnaMap_PropertyKey_959f_EraseIf_Lambda_Lambda_385_749e7 {
    pub pred: *mut KnaMap_PropertyKey_959f_DestructivelyMergeWith_Lambda_ref_Lambda_ref_Lambda_537,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct maglev_KnaMap_ValueNode_ptr_ValueNode_ptr_EraseIf_Lambda_Lambda_385_e8aae {
    pub pred: *mut KnownNodeAspects_ClearUnstableNodeAspectsForElementsTransition_Lambda_700,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct maglev_KnaMap_ValueNode_ptr_ValueNode_ptr_EraseIf_Lambda_Lambda_385_dceb2 {
    pub pred: *mut KnownNodeAspects_MergeForLoop_Lambda_call_Lambda_390,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct maglev_KnaMap_PropertyKey_959f_EraseIf_Lambda_Lambda_385_5231f {
    pub pred: *mut KnownNodeAspects_ctor_Lambda_790,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct maglev_KnaMap_ValueNode_ptr_ValueNode_ptr_EraseIf_Lambda_Lambda_385_4b086 {
    pub pred: *mut KnownNodeAspects_RemoveBackedgeNodesIf_Lambda_call_Lambda_call_Lambda,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct maglev_KnaMap_u32_AvailableExpression_EraseIf_Lambda_Lambda_385_9539c {
    pub pred: *mut KnownNodeAspects_MergeForLoop_Lambda_329,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct maglev_KnaMap_PropertyKey_959f_EraseIf_Lambda_Lambda_385_6a253 {
    pub pred: *mut KnownNodeAspects_RemoveBackedgeNodesIf_Lambda_call_Lambda_541,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct maglev_KnaMap_0f6e_EraseIf_Lambda_Lambda_385_1d373 {
    pub pred: *mut KnaMap_0f6e_erase_Lambda,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct maglev_KnaMap_0f6e_EraseIf_Lambda_Lambda_385_3cce5 {
    pub pred: *mut KnownNodeAspects_RemoveBackedgeNodesIf_Lambda_call_Lambda_558,
}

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
                KnaMap_58f6_EraseIf_Lambda_Lambda_438::call(unshare_fn, leaf);
                unshared = true;
                __Cr_pair_0767_40767::op_assign(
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
                    __Cr_pair_0767_40767::op_assign(
                        KnaMap_58f6_LeafNode::entries(*leaf).add(write_idx),
                        KnaMap_58f6_LeafNode::entries(*leaf).add(i),
                    );
                }
                write_idx = write_idx.wrapping_add(1);
            }
        }
        if !unshared && write_idx > 0 && write_idx < old_count {
            KnaMap_58f6_EraseIf_Lambda_Lambda_438::call(unshare_fn, leaf);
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
                KnaMap_58f6_EraseIf_Lambda_Lambda_485::call(unshare_fn, leaf);
                unshared = true;
                __Cr_pair_0767_40767::op_assign(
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
                    __Cr_pair_0767_40767::op_assign(
                        KnaMap_58f6_LeafNode::entries(*leaf).add(write_idx),
                        KnaMap_58f6_LeafNode::entries(*leaf).add(i),
                    );
                }
                write_idx = write_idx.wrapping_add(1);
            }
        }
        if !unshared && write_idx > 0 && write_idx < old_count {
            KnaMap_58f6_EraseIf_Lambda_Lambda_485::call(unshare_fn, leaf);
        }
        write_idx
    }
}

impl maglev_KnaMap_0f6e_EraseIf_Lambda_Lambda_385_1d373 {
    #[inline]
    pub unsafe fn maglev_call_Lambda_LeafNode_ptr_ref_bool_Lambda_ref_const_385_03b6a(
        this: *const Self,
        leaf: *mut *mut KnaMap_0f6e_LeafNode,
        mut unshared: bool,
        unshare_fn: *mut maglev_KnaMap_0f6e_EraseIf_Lambda_Lambda_438_157ae,
    ) -> usize {
        let old_count = (**leaf).base.num_keys as usize;
        let mut write_idx: usize = 0;
        for i in 0..old_count {
            if !unshared {
                if KnaMap_0f6e_erase_Lambda::call(
                    (*this).pred,
                    KnaMap_0f6e_LeafNode::key(*leaf, i),
                    KnaMap_0f6e_LeafNode::value(*leaf, i),
                ) {
                    continue;
                }
                if write_idx == i {
                    write_idx = write_idx.wrapping_add(1);
                    continue;
                }
                maglev_KnaMap_0f6e_EraseIf_Lambda_Lambda_438_157ae::call(unshare_fn, leaf);
                unshared = true;
                pair_5aab::op_assign(
                    KnaMap_0f6e_LeafNode::entries(*leaf).add(write_idx),
                    KnaMap_0f6e_LeafNode::entries(*leaf).add(i),
                );
                write_idx = write_idx.wrapping_add(1);
                continue;
            }
            if !KnaMap_0f6e_erase_Lambda::call(
                (*this).pred,
                KnaMap_0f6e_LeafNode::key(*leaf, i),
                KnaMap_0f6e_LeafNode::value(*leaf, i),
            ) {
                if write_idx != i {
                    pair_5aab::op_assign(
                        KnaMap_0f6e_LeafNode::entries(*leaf).add(write_idx),
                        KnaMap_0f6e_LeafNode::entries(*leaf).add(i),
                    );
                }
                write_idx = write_idx.wrapping_add(1);
            }
        }
        if !unshared && write_idx > 0 && write_idx < old_count {
            maglev_KnaMap_0f6e_EraseIf_Lambda_Lambda_438_157ae::call(unshare_fn, leaf);
        }
        write_idx
    }

    #[inline]
    pub unsafe fn maglev_call_Lambda_LeafNode_ptr_ref_bool_Lambda_ref_const_385_66223(
        this: *const Self,
        leaf: *mut *mut KnaMap_0f6e_LeafNode,
        mut unshared: bool,
        unshare_fn: *mut maglev_KnaMap_0f6e_EraseIf_Lambda_Lambda_485_3f155,
    ) -> usize {
        let old_count = (**leaf).base.num_keys as usize;
        let mut write_idx: usize = 0;
        for i in 0..old_count {
            if !unshared {
                if KnaMap_0f6e_erase_Lambda::call(
                    (*this).pred,
                    KnaMap_0f6e_LeafNode::key(*leaf, i),
                    KnaMap_0f6e_LeafNode::value(*leaf, i),
                ) {
                    continue;
                }
                if write_idx == i {
                    write_idx = write_idx.wrapping_add(1);
                    continue;
                }
                maglev_KnaMap_0f6e_EraseIf_Lambda_Lambda_485_3f155::call(unshare_fn, leaf);
                unshared = true;
                pair_5aab::op_assign(
                    KnaMap_0f6e_LeafNode::entries(*leaf).add(write_idx),
                    KnaMap_0f6e_LeafNode::entries(*leaf).add(i),
                );
                write_idx = write_idx.wrapping_add(1);
                continue;
            }
            if !KnaMap_0f6e_erase_Lambda::call(
                (*this).pred,
                KnaMap_0f6e_LeafNode::key(*leaf, i),
                KnaMap_0f6e_LeafNode::value(*leaf, i),
            ) {
                if write_idx != i {
                    pair_5aab::op_assign(
                        KnaMap_0f6e_LeafNode::entries(*leaf).add(write_idx),
                        KnaMap_0f6e_LeafNode::entries(*leaf).add(i),
                    );
                }
                write_idx = write_idx.wrapping_add(1);
            }
        }
        if !unshared && write_idx > 0 && write_idx < old_count {
            maglev_KnaMap_0f6e_EraseIf_Lambda_Lambda_485_3f155::call(unshare_fn, leaf);
        }
        write_idx
    }
}

impl maglev_KnaMap_0f6e_EraseIf_Lambda_Lambda_385_3cce5 {
    #[inline]
    pub unsafe fn maglev_call_Lambda_LeafNode_ptr_ref_bool_Lambda_ref_const_385_91cb1(
        this: *const Self,
        leaf: *mut *mut KnaMap_0f6e_LeafNode,
        mut unshared: bool,
        unshare_fn: *mut maglev_KnaMap_0f6e_EraseIf_Lambda_Lambda_438_64edd,
    ) -> usize {
        let old_count = (**leaf).base.num_keys as usize;
        let mut write_idx: usize = 0;
        for i in 0..old_count {
            if !unshared {
                if KnownNodeAspects_RemoveBackedgeNodesIf_Lambda_call_Lambda_558::call(
                    (*this).pred,
                    KnaMap_0f6e_LeafNode::key(*leaf, i),
                    *KnaMap_0f6e_LeafNode::value(*leaf, i),
                ) {
                    continue;
                }
                if write_idx == i {
                    write_idx = write_idx.wrapping_add(1);
                    continue;
                }
                maglev_KnaMap_0f6e_EraseIf_Lambda_Lambda_438_64edd::call(unshare_fn, leaf);
                unshared = true;
                pair_5aab::op_assign(
                    KnaMap_0f6e_LeafNode::entries(*leaf).add(write_idx),
                    KnaMap_0f6e_LeafNode::entries(*leaf).add(i),
                );
                write_idx = write_idx.wrapping_add(1);
                continue;
            }
            if !KnownNodeAspects_RemoveBackedgeNodesIf_Lambda_call_Lambda_558::call(
                (*this).pred,
                KnaMap_0f6e_LeafNode::key(*leaf, i),
                *KnaMap_0f6e_LeafNode::value(*leaf, i),
            ) {
                if write_idx != i {
                    pair_5aab::op_assign(
                        KnaMap_0f6e_LeafNode::entries(*leaf).add(write_idx),
                        KnaMap_0f6e_LeafNode::entries(*leaf).add(i),
                    );
                }
                write_idx = write_idx.wrapping_add(1);
            }
        }
        if !unshared && write_idx > 0 && write_idx < old_count {
            maglev_KnaMap_0f6e_EraseIf_Lambda_Lambda_438_64edd::call(unshare_fn, leaf);
        }
        write_idx
    }

    #[inline]
    pub unsafe fn maglev_call_Lambda_LeafNode_ptr_ref_bool_Lambda_ref_const_385_97214(
        this: *const Self,
        leaf: *mut *mut KnaMap_0f6e_LeafNode,
        mut unshared: bool,
        unshare_fn: *mut maglev_KnaMap_0f6e_EraseIf_Lambda_Lambda_485_0178b,
    ) -> usize {
        let old_count = (**leaf).base.num_keys as usize;
        let mut write_idx: usize = 0;
        for i in 0..old_count {
            if !unshared {
                if KnownNodeAspects_RemoveBackedgeNodesIf_Lambda_call_Lambda_558::call(
                    (*this).pred,
                    KnaMap_0f6e_LeafNode::key(*leaf, i),
                    *KnaMap_0f6e_LeafNode::value(*leaf, i),
                ) {
                    continue;
                }
                if write_idx == i {
                    write_idx = write_idx.wrapping_add(1);
                    continue;
                }
                maglev_KnaMap_0f6e_EraseIf_Lambda_Lambda_485_0178b::call(unshare_fn, leaf);
                unshared = true;
                pair_5aab::op_assign(
                    KnaMap_0f6e_LeafNode::entries(*leaf).add(write_idx),
                    KnaMap_0f6e_LeafNode::entries(*leaf).add(i),
                );
                write_idx = write_idx.wrapping_add(1);
                continue;
            }
            if !KnownNodeAspects_RemoveBackedgeNodesIf_Lambda_call_Lambda_558::call(
                (*this).pred,
                KnaMap_0f6e_LeafNode::key(*leaf, i),
                *KnaMap_0f6e_LeafNode::value(*leaf, i),
            ) {
                if write_idx != i {
                    pair_5aab::op_assign(
                        KnaMap_0f6e_LeafNode::entries(*leaf).add(write_idx),
                        KnaMap_0f6e_LeafNode::entries(*leaf).add(i),
                    );
                }
                write_idx = write_idx.wrapping_add(1);
            }
        }
        if !unshared && write_idx > 0 && write_idx < old_count {
            maglev_KnaMap_0f6e_EraseIf_Lambda_Lambda_485_0178b::call(unshare_fn, leaf);
        }
        write_idx
    }
}

impl maglev_KnaMap_u32_AvailableExpression_EraseIf_Lambda_Lambda_385_63719 {
    #[inline]
    pub unsafe fn maglev_call_Lambda_LeafNode_ptr_ref_bool_Lambda_ref_const_385_1f32d(
        this: *const Self,
        leaf: *mut *mut KnaMap_u32_AvailableExpression_LeafNode,
        mut unshared: bool,
        unshare_fn: *mut maglev_KnaMap_u32_AvailableExpression_EraseIf_Lambda_Lambda_438_df57e,
    ) -> usize {
        let old_count = (**leaf).base.num_keys as usize;
        let mut write_idx: usize = 0;
        for i in 0..old_count {
            if !unshared {
                if KnaMap_u32_AvailableExpression_erase_Lambda::call(
                    (*this).pred,
                    *KnaMap_u32_AvailableExpression_LeafNode::key(*leaf, i),
                    KnaMap_u32_AvailableExpression_LeafNode::value(*leaf, i),
                ) {
                    continue;
                }
                if write_idx == i {
                    write_idx = write_idx.wrapping_add(1);
                    continue;
                }
                maglev_KnaMap_u32_AvailableExpression_EraseIf_Lambda_Lambda_438_df57e::call(unshare_fn, leaf);
                unshared = true;
                pair_u32_AvailableExpression::op_assign(
                    KnaMap_u32_AvailableExpression_LeafNode::entries(*leaf).add(write_idx),
                    KnaMap_u32_AvailableExpression_LeafNode::entries(*leaf).add(i),
                );
                write_idx = write_idx.wrapping_add(1);
                continue;
            }
            if !KnaMap_u32_AvailableExpression_erase_Lambda::call(
                (*this).pred,
                *KnaMap_u32_AvailableExpression_LeafNode::key(*leaf, i),
                KnaMap_u32_AvailableExpression_LeafNode::value(*leaf, i),
            ) {
                if write_idx != i {
                    pair_u32_AvailableExpression::op_assign(
                        KnaMap_u32_AvailableExpression_LeafNode::entries(*leaf).add(write_idx),
                        KnaMap_u32_AvailableExpression_LeafNode::entries(*leaf).add(i),
                    );
                }
                write_idx = write_idx.wrapping_add(1);
            }
        }
        if !unshared && write_idx > 0 && write_idx < old_count {
            maglev_KnaMap_u32_AvailableExpression_EraseIf_Lambda_Lambda_438_df57e::call(unshare_fn, leaf);
        }
        write_idx
    }

    #[inline]
    pub unsafe fn maglev_call_Lambda_LeafNode_ptr_ref_bool_Lambda_ref_const_385_6bbd8(
        this: *const Self,
        leaf: *mut *mut KnaMap_u32_AvailableExpression_LeafNode,
        mut unshared: bool,
        unshare_fn: *mut maglev_KnaMap_u32_AvailableExpression_EraseIf_Lambda_Lambda_485_6cb8d,
    ) -> usize {
        let old_count = (**leaf).base.num_keys as usize;
        let mut write_idx: usize = 0;
        for i in 0..old_count {
            if !unshared {
                if KnaMap_u32_AvailableExpression_erase_Lambda::call(
                    (*this).pred,
                    *KnaMap_u32_AvailableExpression_LeafNode::key(*leaf, i),
                    KnaMap_u32_AvailableExpression_LeafNode::value(*leaf, i),
                ) {
                    continue;
                }
                if write_idx == i {
                    write_idx = write_idx.wrapping_add(1);
                    continue;
                }
                maglev_KnaMap_u32_AvailableExpression_EraseIf_Lambda_Lambda_485_6cb8d::call(unshare_fn, leaf);
                unshared = true;
                pair_u32_AvailableExpression::op_assign(
                    KnaMap_u32_AvailableExpression_LeafNode::entries(*leaf).add(write_idx),
                    KnaMap_u32_AvailableExpression_LeafNode::entries(*leaf).add(i),
                );
                write_idx = write_idx.wrapping_add(1);
                continue;
            }
            if !KnaMap_u32_AvailableExpression_erase_Lambda::call(
                (*this).pred,
                *KnaMap_u32_AvailableExpression_LeafNode::key(*leaf, i),
                KnaMap_u32_AvailableExpression_LeafNode::value(*leaf, i),
            ) {
                if write_idx != i {
                    pair_u32_AvailableExpression::op_assign(
                        KnaMap_u32_AvailableExpression_LeafNode::entries(*leaf).add(write_idx),
                        KnaMap_u32_AvailableExpression_LeafNode::entries(*leaf).add(i),
                    );
                }
                write_idx = write_idx.wrapping_add(1);
            }
        }
        if !unshared && write_idx > 0 && write_idx < old_count {
            maglev_KnaMap_u32_AvailableExpression_EraseIf_Lambda_Lambda_485_6cb8d::call(unshare_fn, leaf);
        }
        write_idx
    }
}

impl maglev_KnaMap_u32_AvailableExpression_EraseIf_Lambda_Lambda_385_9539c {
    #[inline]
    pub unsafe fn maglev_call_Lambda_LeafNode_ptr_ref_bool_Lambda_ref_const_385_d8ee0(
        this: *const Self,
        leaf: *mut *mut KnaMap_u32_AvailableExpression_LeafNode,
        mut unshared: bool,
        unshare_fn: *mut maglev_KnaMap_u32_AvailableExpression_EraseIf_Lambda_Lambda_438_f247e,
    ) -> usize {
        let old_count = (**leaf).base.num_keys as usize;
        let mut write_idx: usize = 0;
        for i in 0..old_count {
            if !unshared {
                if KnownNodeAspects_MergeForLoop_Lambda_329::call(
                    (*this).pred,
                    *KnaMap_u32_AvailableExpression_LeafNode::key(*leaf, i),
                    *KnaMap_u32_AvailableExpression_LeafNode::value(*leaf, i),
                ) {
                    continue;
                }
                if write_idx == i {
                    write_idx = write_idx.wrapping_add(1);
                    continue;
                }
                maglev_KnaMap_u32_AvailableExpression_EraseIf_Lambda_Lambda_438_f247e::call(unshare_fn, leaf);
                unshared = true;
                pair_u32_AvailableExpression::op_assign(
                    KnaMap_u32_AvailableExpression_LeafNode::entries(*leaf).add(write_idx),
                    KnaMap_u32_AvailableExpression_LeafNode::entries(*leaf).add(i),
                );
                write_idx = write_idx.wrapping_add(1);
                continue;
            }
            if !KnownNodeAspects_MergeForLoop_Lambda_329::call(
                (*this).pred,
                *KnaMap_u32_AvailableExpression_LeafNode::key(*leaf, i),
                *KnaMap_u32_AvailableExpression_LeafNode::value(*leaf, i),
            ) {
                if write_idx != i {
                    pair_u32_AvailableExpression::op_assign(
                        KnaMap_u32_AvailableExpression_LeafNode::entries(*leaf).add(write_idx),
                        KnaMap_u32_AvailableExpression_LeafNode::entries(*leaf).add(i),
                    );
                }
                write_idx = write_idx.wrapping_add(1);
            }
        }
        if !unshared && write_idx > 0 && write_idx < old_count {
            maglev_KnaMap_u32_AvailableExpression_EraseIf_Lambda_Lambda_438_f247e::call(unshare_fn, leaf);
        }
        write_idx
    }

    #[inline]
    pub unsafe fn maglev_call_Lambda_LeafNode_ptr_ref_bool_Lambda_ref_const_385_fbd46(
        this: *const Self,
        leaf: *mut *mut KnaMap_u32_AvailableExpression_LeafNode,
        mut unshared: bool,
        unshare_fn: *mut maglev_KnaMap_u32_AvailableExpression_EraseIf_Lambda_Lambda_485_8395f,
    ) -> usize {
        let old_count = (**leaf).base.num_keys as usize;
        let mut write_idx: usize = 0;
        for i in 0..old_count {
            if !unshared {
                if KnownNodeAspects_MergeForLoop_Lambda_329::call(
                    (*this).pred,
                    *KnaMap_u32_AvailableExpression_LeafNode::key(*leaf, i),
                    *KnaMap_u32_AvailableExpression_LeafNode::value(*leaf, i),
                ) {
                    continue;
                }
                if write_idx == i {
                    write_idx = write_idx.wrapping_add(1);
                    continue;
                }
                maglev_KnaMap_u32_AvailableExpression_EraseIf_Lambda_Lambda_485_8395f::call(unshare_fn, leaf);
                unshared = true;
                pair_u32_AvailableExpression::op_assign(
                    KnaMap_u32_AvailableExpression_LeafNode::entries(*leaf).add(write_idx),
                    KnaMap_u32_AvailableExpression_LeafNode::entries(*leaf).add(i),
                );
                write_idx = write_idx.wrapping_add(1);
                continue;
            }
            if !KnownNodeAspects_MergeForLoop_Lambda_329::call(
                (*this).pred,
                *KnaMap_u32_AvailableExpression_LeafNode::key(*leaf, i),
                *KnaMap_u32_AvailableExpression_LeafNode::value(*leaf, i),
            ) {
                if write_idx != i {
                    pair_u32_AvailableExpression::op_assign(
                        KnaMap_u32_AvailableExpression_LeafNode::entries(*leaf).add(write_idx),
                        KnaMap_u32_AvailableExpression_LeafNode::entries(*leaf).add(i),
                    );
                }
                write_idx = write_idx.wrapping_add(1);
            }
        }
        if !unshared && write_idx > 0 && write_idx < old_count {
            maglev_KnaMap_u32_AvailableExpression_EraseIf_Lambda_Lambda_485_8395f::call(unshare_fn, leaf);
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
                    let mut temp_val =
                        KnaMap_ValueNode_ptr_ValueNode_ptr::maglev_new_KnaMap_ValueNode_ptr_ValueNode_ptr_ref_69ec0(
                            KnaMap_PropertyKey_959f_LeafNode::value(*leaf, i),
                        );
                    let _temp_val = rt::guard(&raw mut temp_val);
                    if KnaMap_PropertyKey_959f_DestructivelyMergeWith_Lambda_ref_Lambda_ref_Lambda_537::call(
                        (*this).pred,
                        *KnaMap_PropertyKey_959f_LeafNode::key(*leaf, i),
                        &raw mut temp_val,
                    ) {
                        continue;
                    }
                    if write_idx == i
                        && KnaMap_PropertyKey_959f::ValueEquals(
                            &raw const temp_val,
                            KnaMap_PropertyKey_959f_LeafNode::value(*leaf, i),
                        )
                    {
                        write_idx = write_idx.wrapping_add(1);
                        continue;
                    }
                    maglev_KnaMap_PropertyKey_959f_EraseIf_Lambda_Lambda_438_924e4::call(unshare_fn, leaf);
                    unshared = true;
                    if write_idx != i {
                        (*KnaMap_PropertyKey_959f_LeafNode::entries(*leaf).add(write_idx)).first =
                            *KnaMap_PropertyKey_959f_LeafNode::key(*leaf, i);
                    }
                    KnaMap_ValueNode_ptr_ValueNode_ptr::op_assign(
                        KnaMap_PropertyKey_959f_LeafNode::value(*leaf, write_idx),
                        &raw mut temp_val,
                    );
                    write_idx = write_idx.wrapping_add(1);
                    continue;
                }
            }
            if !KnaMap_PropertyKey_959f_DestructivelyMergeWith_Lambda_ref_Lambda_ref_Lambda_537::call(
                (*this).pred,
                *KnaMap_PropertyKey_959f_LeafNode::key(*leaf, i),
                KnaMap_PropertyKey_959f_LeafNode::value(*leaf, i),
            ) {
                if write_idx != i {
                    pair_PropertyKey_809d::op_assign(
                        KnaMap_PropertyKey_959f_LeafNode::entries(*leaf).add(write_idx),
                        KnaMap_PropertyKey_959f_LeafNode::entries(*leaf).add(i),
                    );
                }
                write_idx = write_idx.wrapping_add(1);
            }
        }
        if !unshared && write_idx > 0 && write_idx < old_count {
            maglev_KnaMap_PropertyKey_959f_EraseIf_Lambda_Lambda_438_924e4::call(unshare_fn, leaf);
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
                    let mut temp_val =
                        KnaMap_ValueNode_ptr_ValueNode_ptr::maglev_new_KnaMap_ValueNode_ptr_ValueNode_ptr_ref_69ec0(
                            KnaMap_PropertyKey_959f_LeafNode::value(*leaf, i),
                        );
                    let _temp_val = rt::guard(&raw mut temp_val);
                    if KnaMap_PropertyKey_959f_DestructivelyMergeWith_Lambda_ref_Lambda_ref_Lambda_537::call(
                        (*this).pred,
                        *KnaMap_PropertyKey_959f_LeafNode::key(*leaf, i),
                        &raw mut temp_val,
                    ) {
                        continue;
                    }
                    if write_idx == i
                        && KnaMap_PropertyKey_959f::ValueEquals(
                            &raw const temp_val,
                            KnaMap_PropertyKey_959f_LeafNode::value(*leaf, i),
                        )
                    {
                        write_idx = write_idx.wrapping_add(1);
                        continue;
                    }
                    maglev_KnaMap_PropertyKey_959f_EraseIf_Lambda_Lambda_485_d3242::call(unshare_fn, leaf);
                    unshared = true;
                    if write_idx != i {
                        (*KnaMap_PropertyKey_959f_LeafNode::entries(*leaf).add(write_idx)).first =
                            *KnaMap_PropertyKey_959f_LeafNode::key(*leaf, i);
                    }
                    KnaMap_ValueNode_ptr_ValueNode_ptr::op_assign(
                        KnaMap_PropertyKey_959f_LeafNode::value(*leaf, write_idx),
                        &raw mut temp_val,
                    );
                    write_idx = write_idx.wrapping_add(1);
                    continue;
                }
            }
            if !KnaMap_PropertyKey_959f_DestructivelyMergeWith_Lambda_ref_Lambda_ref_Lambda_537::call(
                (*this).pred,
                *KnaMap_PropertyKey_959f_LeafNode::key(*leaf, i),
                KnaMap_PropertyKey_959f_LeafNode::value(*leaf, i),
            ) {
                if write_idx != i {
                    pair_PropertyKey_809d::op_assign(
                        KnaMap_PropertyKey_959f_LeafNode::entries(*leaf).add(write_idx),
                        KnaMap_PropertyKey_959f_LeafNode::entries(*leaf).add(i),
                    );
                }
                write_idx = write_idx.wrapping_add(1);
            }
        }
        if !unshared && write_idx > 0 && write_idx < old_count {
            maglev_KnaMap_PropertyKey_959f_EraseIf_Lambda_Lambda_485_d3242::call(unshare_fn, leaf);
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
                    let mut temp_val =
                        KnaMap_ValueNode_ptr_ValueNode_ptr::maglev_new_KnaMap_ValueNode_ptr_ValueNode_ptr_ref_69ec0(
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
                        && KnaMap_PropertyKey_959f::ValueEquals(
                            &raw const temp_val,
                            KnaMap_PropertyKey_959f_LeafNode::value(*leaf, i),
                        )
                    {
                        write_idx = write_idx.wrapping_add(1);
                        continue;
                    }
                    maglev_KnaMap_PropertyKey_959f_EraseIf_Lambda_Lambda_438_e5035::call(unshare_fn, leaf);
                    unshared = true;
                    if write_idx != i {
                        (*KnaMap_PropertyKey_959f_LeafNode::entries(*leaf).add(write_idx)).first =
                            *KnaMap_PropertyKey_959f_LeafNode::key(*leaf, i);
                    }
                    KnaMap_ValueNode_ptr_ValueNode_ptr::op_assign(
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
                    pair_PropertyKey_809d::op_assign(
                        KnaMap_PropertyKey_959f_LeafNode::entries(*leaf).add(write_idx),
                        KnaMap_PropertyKey_959f_LeafNode::entries(*leaf).add(i),
                    );
                }
                write_idx = write_idx.wrapping_add(1);
            }
        }
        if !unshared && write_idx > 0 && write_idx < old_count {
            maglev_KnaMap_PropertyKey_959f_EraseIf_Lambda_Lambda_438_e5035::call(unshare_fn, leaf);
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
                    let mut temp_val =
                        KnaMap_ValueNode_ptr_ValueNode_ptr::maglev_new_KnaMap_ValueNode_ptr_ValueNode_ptr_ref_69ec0(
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
                        && KnaMap_PropertyKey_959f::ValueEquals(
                            &raw const temp_val,
                            KnaMap_PropertyKey_959f_LeafNode::value(*leaf, i),
                        )
                    {
                        write_idx = write_idx.wrapping_add(1);
                        continue;
                    }
                    maglev_KnaMap_PropertyKey_959f_EraseIf_Lambda_Lambda_485_cf381::call(unshare_fn, leaf);
                    unshared = true;
                    if write_idx != i {
                        (*KnaMap_PropertyKey_959f_LeafNode::entries(*leaf).add(write_idx)).first =
                            *KnaMap_PropertyKey_959f_LeafNode::key(*leaf, i);
                    }
                    KnaMap_ValueNode_ptr_ValueNode_ptr::op_assign(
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
                    pair_PropertyKey_809d::op_assign(
                        KnaMap_PropertyKey_959f_LeafNode::entries(*leaf).add(write_idx),
                        KnaMap_PropertyKey_959f_LeafNode::entries(*leaf).add(i),
                    );
                }
                write_idx = write_idx.wrapping_add(1);
            }
        }
        if !unshared && write_idx > 0 && write_idx < old_count {
            maglev_KnaMap_PropertyKey_959f_EraseIf_Lambda_Lambda_485_cf381::call(unshare_fn, leaf);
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
                    let mut temp_val =
                        KnaMap_ValueNode_ptr_ValueNode_ptr::maglev_new_KnaMap_ValueNode_ptr_ValueNode_ptr_ref_69ec0(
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
                        && KnaMap_PropertyKey_959f::ValueEquals(
                            &raw const temp_val,
                            KnaMap_PropertyKey_959f_LeafNode::value(*leaf, i),
                        )
                    {
                        write_idx = write_idx.wrapping_add(1);
                        continue;
                    }
                    maglev_KnaMap_PropertyKey_959f_EraseIf_Lambda_Lambda_438_feb2d::call(unshare_fn, leaf);
                    unshared = true;
                    if write_idx != i {
                        (*KnaMap_PropertyKey_959f_LeafNode::entries(*leaf).add(write_idx)).first =
                            *KnaMap_PropertyKey_959f_LeafNode::key(*leaf, i);
                    }
                    KnaMap_ValueNode_ptr_ValueNode_ptr::op_assign(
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
                    pair_PropertyKey_809d::op_assign(
                        KnaMap_PropertyKey_959f_LeafNode::entries(*leaf).add(write_idx),
                        KnaMap_PropertyKey_959f_LeafNode::entries(*leaf).add(i),
                    );
                }
                write_idx = write_idx.wrapping_add(1);
            }
        }
        if !unshared && write_idx > 0 && write_idx < old_count {
            maglev_KnaMap_PropertyKey_959f_EraseIf_Lambda_Lambda_438_feb2d::call(unshare_fn, leaf);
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
                    let mut temp_val =
                        KnaMap_ValueNode_ptr_ValueNode_ptr::maglev_new_KnaMap_ValueNode_ptr_ValueNode_ptr_ref_69ec0(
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
                        && KnaMap_PropertyKey_959f::ValueEquals(
                            &raw const temp_val,
                            KnaMap_PropertyKey_959f_LeafNode::value(*leaf, i),
                        )
                    {
                        write_idx = write_idx.wrapping_add(1);
                        continue;
                    }
                    maglev_KnaMap_PropertyKey_959f_EraseIf_Lambda_Lambda_485_a811d::call(unshare_fn, leaf);
                    unshared = true;
                    if write_idx != i {
                        (*KnaMap_PropertyKey_959f_LeafNode::entries(*leaf).add(write_idx)).first =
                            *KnaMap_PropertyKey_959f_LeafNode::key(*leaf, i);
                    }
                    KnaMap_ValueNode_ptr_ValueNode_ptr::op_assign(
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
                    pair_PropertyKey_809d::op_assign(
                        KnaMap_PropertyKey_959f_LeafNode::entries(*leaf).add(write_idx),
                        KnaMap_PropertyKey_959f_LeafNode::entries(*leaf).add(i),
                    );
                }
                write_idx = write_idx.wrapping_add(1);
            }
        }
        if !unshared && write_idx > 0 && write_idx < old_count {
            maglev_KnaMap_PropertyKey_959f_EraseIf_Lambda_Lambda_485_a811d::call(unshare_fn, leaf);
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
                if KnaMap_ValueNode_ptr_ValueNode_ptr_DestructivelyMergeWith_Lambda_ref_Lambda_ref_Lambda_537::call(
                    (*this).pred,
                    *KnaMap_ValueNode_ptr_ValueNode_ptr_LeafNode::key(*leaf, i),
                    &raw mut temp_val,
                ) {
                    continue;
                }
                if write_idx == i
                    && KnaMap_ValueNode_ptr_ValueNode_ptr::ValueEquals(
                        temp_val,
                        *KnaMap_ValueNode_ptr_ValueNode_ptr_LeafNode::value(*leaf, i),
                    )
                {
                    write_idx = write_idx.wrapping_add(1);
                    continue;
                }
                maglev_KnaMap_ValueNode_ptr_ValueNode_ptr_EraseIf_Lambda_Lambda_438_cb1b9::call(unshare_fn, leaf);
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
            if !KnaMap_ValueNode_ptr_ValueNode_ptr_DestructivelyMergeWith_Lambda_ref_Lambda_ref_Lambda_537::call(
                (*this).pred,
                *KnaMap_ValueNode_ptr_ValueNode_ptr_LeafNode::key(*leaf, i),
                KnaMap_ValueNode_ptr_ValueNode_ptr_LeafNode::value(*leaf, i),
            ) {
                if write_idx != i {
                    pair_ValueNode_ptr_ValueNode_ptr::__Cr_op_assign_pair_ValueNode_ptr_ValueNode_ptr_ref_d7d35(
                        KnaMap_ValueNode_ptr_ValueNode_ptr_LeafNode::entries(*leaf).add(write_idx),
                        KnaMap_ValueNode_ptr_ValueNode_ptr_LeafNode::entries(*leaf).add(i),
                    );
                }
                write_idx = write_idx.wrapping_add(1);
            }
        }
        if !unshared && write_idx > 0 && write_idx < old_count {
            maglev_KnaMap_ValueNode_ptr_ValueNode_ptr_EraseIf_Lambda_Lambda_438_cb1b9::call(unshare_fn, leaf);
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
                if KnaMap_ValueNode_ptr_ValueNode_ptr_DestructivelyMergeWith_Lambda_ref_Lambda_ref_Lambda_537::call(
                    (*this).pred,
                    *KnaMap_ValueNode_ptr_ValueNode_ptr_LeafNode::key(*leaf, i),
                    &raw mut temp_val,
                ) {
                    continue;
                }
                if write_idx == i
                    && KnaMap_ValueNode_ptr_ValueNode_ptr::ValueEquals(
                        temp_val,
                        *KnaMap_ValueNode_ptr_ValueNode_ptr_LeafNode::value(*leaf, i),
                    )
                {
                    write_idx = write_idx.wrapping_add(1);
                    continue;
                }
                maglev_KnaMap_ValueNode_ptr_ValueNode_ptr_EraseIf_Lambda_Lambda_485_a6976::call(unshare_fn, leaf);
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
            if !KnaMap_ValueNode_ptr_ValueNode_ptr_DestructivelyMergeWith_Lambda_ref_Lambda_ref_Lambda_537::call(
                (*this).pred,
                *KnaMap_ValueNode_ptr_ValueNode_ptr_LeafNode::key(*leaf, i),
                KnaMap_ValueNode_ptr_ValueNode_ptr_LeafNode::value(*leaf, i),
            ) {
                if write_idx != i {
                    pair_ValueNode_ptr_ValueNode_ptr::__Cr_op_assign_pair_ValueNode_ptr_ValueNode_ptr_ref_d7d35(
                        KnaMap_ValueNode_ptr_ValueNode_ptr_LeafNode::entries(*leaf).add(write_idx),
                        KnaMap_ValueNode_ptr_ValueNode_ptr_LeafNode::entries(*leaf).add(i),
                    );
                }
                write_idx = write_idx.wrapping_add(1);
            }
        }
        if !unshared && write_idx > 0 && write_idx < old_count {
            maglev_KnaMap_ValueNode_ptr_ValueNode_ptr_EraseIf_Lambda_Lambda_485_a6976::call(unshare_fn, leaf);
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
                    && KnaMap_ValueNode_ptr_ValueNode_ptr::ValueEquals(
                        temp_val,
                        *KnaMap_ValueNode_ptr_ValueNode_ptr_LeafNode::value(*leaf, i),
                    )
                {
                    write_idx = write_idx.wrapping_add(1);
                    continue;
                }
                maglev_KnaMap_ValueNode_ptr_ValueNode_ptr_EraseIf_Lambda_Lambda_438_ee38e::call(unshare_fn, leaf);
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
                    pair_ValueNode_ptr_ValueNode_ptr::__Cr_op_assign_pair_ValueNode_ptr_ValueNode_ptr_ref_d7d35(
                        KnaMap_ValueNode_ptr_ValueNode_ptr_LeafNode::entries(*leaf).add(write_idx),
                        KnaMap_ValueNode_ptr_ValueNode_ptr_LeafNode::entries(*leaf).add(i),
                    );
                }
                write_idx = write_idx.wrapping_add(1);
            }
        }
        if !unshared && write_idx > 0 && write_idx < old_count {
            maglev_KnaMap_ValueNode_ptr_ValueNode_ptr_EraseIf_Lambda_Lambda_438_ee38e::call(unshare_fn, leaf);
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
                    && KnaMap_ValueNode_ptr_ValueNode_ptr::ValueEquals(
                        temp_val,
                        *KnaMap_ValueNode_ptr_ValueNode_ptr_LeafNode::value(*leaf, i),
                    )
                {
                    write_idx = write_idx.wrapping_add(1);
                    continue;
                }
                maglev_KnaMap_ValueNode_ptr_ValueNode_ptr_EraseIf_Lambda_Lambda_485_9b3d2::call(unshare_fn, leaf);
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
                    pair_ValueNode_ptr_ValueNode_ptr::__Cr_op_assign_pair_ValueNode_ptr_ValueNode_ptr_ref_d7d35(
                        KnaMap_ValueNode_ptr_ValueNode_ptr_LeafNode::entries(*leaf).add(write_idx),
                        KnaMap_ValueNode_ptr_ValueNode_ptr_LeafNode::entries(*leaf).add(i),
                    );
                }
                write_idx = write_idx.wrapping_add(1);
            }
        }
        if !unshared && write_idx > 0 && write_idx < old_count {
            maglev_KnaMap_ValueNode_ptr_ValueNode_ptr_EraseIf_Lambda_Lambda_485_9b3d2::call(unshare_fn, leaf);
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
                maglev_KnaMap_ValueNode_ptr_ValueNode_ptr_EraseIf_Lambda_Lambda_438_d0d89::call(unshare_fn, leaf);
                unshared = true;
                pair_ValueNode_ptr_ValueNode_ptr::__Cr_op_assign_pair_ValueNode_ptr_ValueNode_ptr_ref_d7d35(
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
                    pair_ValueNode_ptr_ValueNode_ptr::__Cr_op_assign_pair_ValueNode_ptr_ValueNode_ptr_ref_d7d35(
                        KnaMap_ValueNode_ptr_ValueNode_ptr_LeafNode::entries(*leaf).add(write_idx),
                        KnaMap_ValueNode_ptr_ValueNode_ptr_LeafNode::entries(*leaf).add(i),
                    );
                }
                write_idx = write_idx.wrapping_add(1);
            }
        }
        if !unshared && write_idx > 0 && write_idx < old_count {
            maglev_KnaMap_ValueNode_ptr_ValueNode_ptr_EraseIf_Lambda_Lambda_438_d0d89::call(unshare_fn, leaf);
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
                maglev_KnaMap_ValueNode_ptr_ValueNode_ptr_EraseIf_Lambda_Lambda_485_97c58::call(unshare_fn, leaf);
                unshared = true;
                pair_ValueNode_ptr_ValueNode_ptr::__Cr_op_assign_pair_ValueNode_ptr_ValueNode_ptr_ref_d7d35(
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
                    pair_ValueNode_ptr_ValueNode_ptr::__Cr_op_assign_pair_ValueNode_ptr_ValueNode_ptr_ref_d7d35(
                        KnaMap_ValueNode_ptr_ValueNode_ptr_LeafNode::entries(*leaf).add(write_idx),
                        KnaMap_ValueNode_ptr_ValueNode_ptr_LeafNode::entries(*leaf).add(i),
                    );
                }
                write_idx = write_idx.wrapping_add(1);
            }
        }
        if !unshared && write_idx > 0 && write_idx < old_count {
            maglev_KnaMap_ValueNode_ptr_ValueNode_ptr_EraseIf_Lambda_Lambda_485_97c58::call(unshare_fn, leaf);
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
                maglev_KnaMap_ValueNode_ptr_ValueNode_ptr_EraseIf_Lambda_Lambda_438_bd7ca::call(unshare_fn, leaf);
                unshared = true;
                pair_ValueNode_ptr_ValueNode_ptr::__Cr_op_assign_pair_ValueNode_ptr_ValueNode_ptr_ref_d7d35(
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
                    pair_ValueNode_ptr_ValueNode_ptr::__Cr_op_assign_pair_ValueNode_ptr_ValueNode_ptr_ref_d7d35(
                        KnaMap_ValueNode_ptr_ValueNode_ptr_LeafNode::entries(*leaf).add(write_idx),
                        KnaMap_ValueNode_ptr_ValueNode_ptr_LeafNode::entries(*leaf).add(i),
                    );
                }
                write_idx = write_idx.wrapping_add(1);
            }
        }
        if !unshared && write_idx > 0 && write_idx < old_count {
            maglev_KnaMap_ValueNode_ptr_ValueNode_ptr_EraseIf_Lambda_Lambda_438_bd7ca::call(unshare_fn, leaf);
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
                maglev_KnaMap_ValueNode_ptr_ValueNode_ptr_EraseIf_Lambda_Lambda_485_ec88a::call(unshare_fn, leaf);
                unshared = true;
                pair_ValueNode_ptr_ValueNode_ptr::__Cr_op_assign_pair_ValueNode_ptr_ValueNode_ptr_ref_d7d35(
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
                    pair_ValueNode_ptr_ValueNode_ptr::__Cr_op_assign_pair_ValueNode_ptr_ValueNode_ptr_ref_d7d35(
                        KnaMap_ValueNode_ptr_ValueNode_ptr_LeafNode::entries(*leaf).add(write_idx),
                        KnaMap_ValueNode_ptr_ValueNode_ptr_LeafNode::entries(*leaf).add(i),
                    );
                }
                write_idx = write_idx.wrapping_add(1);
            }
        }
        if !unshared && write_idx > 0 && write_idx < old_count {
            maglev_KnaMap_ValueNode_ptr_ValueNode_ptr_EraseIf_Lambda_Lambda_485_ec88a::call(unshare_fn, leaf);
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
                maglev_KnaMap_ValueNode_ptr_ValueNode_ptr_EraseIf_Lambda_Lambda_438_8705c::call(unshare_fn, leaf);
                unshared = true;
                pair_ValueNode_ptr_ValueNode_ptr::__Cr_op_assign_pair_ValueNode_ptr_ValueNode_ptr_ref_d7d35(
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
                    pair_ValueNode_ptr_ValueNode_ptr::__Cr_op_assign_pair_ValueNode_ptr_ValueNode_ptr_ref_d7d35(
                        KnaMap_ValueNode_ptr_ValueNode_ptr_LeafNode::entries(*leaf).add(write_idx),
                        KnaMap_ValueNode_ptr_ValueNode_ptr_LeafNode::entries(*leaf).add(i),
                    );
                }
                write_idx = write_idx.wrapping_add(1);
            }
        }
        if !unshared && write_idx > 0 && write_idx < old_count {
            maglev_KnaMap_ValueNode_ptr_ValueNode_ptr_EraseIf_Lambda_Lambda_438_8705c::call(unshare_fn, leaf);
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
                maglev_KnaMap_ValueNode_ptr_ValueNode_ptr_EraseIf_Lambda_Lambda_485_7c3ba::call(unshare_fn, leaf);
                unshared = true;
                pair_ValueNode_ptr_ValueNode_ptr::__Cr_op_assign_pair_ValueNode_ptr_ValueNode_ptr_ref_d7d35(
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
                    pair_ValueNode_ptr_ValueNode_ptr::__Cr_op_assign_pair_ValueNode_ptr_ValueNode_ptr_ref_d7d35(
                        KnaMap_ValueNode_ptr_ValueNode_ptr_LeafNode::entries(*leaf).add(write_idx),
                        KnaMap_ValueNode_ptr_ValueNode_ptr_LeafNode::entries(*leaf).add(i),
                    );
                }
                write_idx = write_idx.wrapping_add(1);
            }
        }
        if !unshared && write_idx > 0 && write_idx < old_count {
            maglev_KnaMap_ValueNode_ptr_ValueNode_ptr_EraseIf_Lambda_Lambda_485_7c3ba::call(unshare_fn, leaf);
        }
        write_idx
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct maglev_KnaMap_PropertyKey_959f_EraseIf_Lambda_Lambda_438_e5035 {
    pub this_: *mut KnaMap_PropertyKey_959f,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct maglev_KnaMap_PropertyKey_959f_EraseIf_Lambda_Lambda_438_924e4 {
    pub this_: *mut KnaMap_PropertyKey_959f,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct maglev_KnaMap_PropertyKey_959f_EraseIf_Lambda_Lambda_438_feb2d {
    pub this_: *mut KnaMap_PropertyKey_959f,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct maglev_KnaMap_u32_AvailableExpression_EraseIf_Lambda_Lambda_438_df57e {
    pub this_: *mut KnaMap_u32_AvailableExpression,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct maglev_KnaMap_u32_AvailableExpression_EraseIf_Lambda_Lambda_438_f247e {
    pub this_: *mut KnaMap_u32_AvailableExpression,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct KnaMap_58f6_EraseIf_Lambda_Lambda_438 {
    pub this_: *mut KnaMap_58f6,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct maglev_KnaMap_0f6e_EraseIf_Lambda_Lambda_438_157ae {
    pub this_: *mut KnaMap_0f6e,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct maglev_KnaMap_0f6e_EraseIf_Lambda_Lambda_438_64edd {
    pub this_: *mut KnaMap_0f6e,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct maglev_KnaMap_ValueNode_ptr_ValueNode_ptr_EraseIf_Lambda_Lambda_438_d0d89 {
    pub this_: *mut KnaMap_ValueNode_ptr_ValueNode_ptr,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct maglev_KnaMap_ValueNode_ptr_ValueNode_ptr_EraseIf_Lambda_Lambda_438_ee38e {
    pub this_: *mut KnaMap_ValueNode_ptr_ValueNode_ptr,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct maglev_KnaMap_ValueNode_ptr_ValueNode_ptr_EraseIf_Lambda_Lambda_438_cb1b9 {
    pub this_: *mut KnaMap_ValueNode_ptr_ValueNode_ptr,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct maglev_KnaMap_ValueNode_ptr_ValueNode_ptr_EraseIf_Lambda_Lambda_438_bd7ca {
    pub this_: *mut KnaMap_ValueNode_ptr_ValueNode_ptr,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct maglev_KnaMap_ValueNode_ptr_ValueNode_ptr_EraseIf_Lambda_Lambda_438_8705c {
    pub this_: *mut KnaMap_ValueNode_ptr_ValueNode_ptr,
}

impl KnaMap_58f6_EraseIf_Lambda_Lambda_438 {
    #[inline]
    pub unsafe fn call(this: *const Self, l: *mut *mut KnaMap_58f6_LeafNode) {
        *l = KnaMap_58f6::UnshareLeaf((*this).this_, *l);
        (*(*this).this_).root_ = *l as *mut KnaMap_58f6_TreeNodeBase;
    }
}

impl maglev_KnaMap_0f6e_EraseIf_Lambda_Lambda_438_157ae {
    #[inline]
    pub unsafe fn call(this: *const Self, l: *mut *mut KnaMap_0f6e_LeafNode) {
        *l = KnaMap_0f6e::UnshareLeaf((*this).this_, *l);
        (*(*this).this_).root_ = *l as *mut KnaMap_0f6e_TreeNodeBase;
    }
}

impl maglev_KnaMap_0f6e_EraseIf_Lambda_Lambda_438_64edd {
    #[inline]
    pub unsafe fn call(this: *const Self, l: *mut *mut KnaMap_0f6e_LeafNode) {
        *l = KnaMap_0f6e::UnshareLeaf((*this).this_, *l);
        (*(*this).this_).root_ = *l as *mut KnaMap_0f6e_TreeNodeBase;
    }
}

impl maglev_KnaMap_u32_AvailableExpression_EraseIf_Lambda_Lambda_438_df57e {
    #[inline]
    pub unsafe fn call(this: *const Self, l: *mut *mut KnaMap_u32_AvailableExpression_LeafNode) {
        *l = KnaMap_u32_AvailableExpression::UnshareLeaf((*this).this_, *l);
        (*(*this).this_).root_ = *l as *mut KnaMap_u32_AvailableExpression_TreeNodeBase;
    }
}

impl maglev_KnaMap_u32_AvailableExpression_EraseIf_Lambda_Lambda_438_f247e {
    #[inline]
    pub unsafe fn call(this: *const Self, l: *mut *mut KnaMap_u32_AvailableExpression_LeafNode) {
        *l = KnaMap_u32_AvailableExpression::UnshareLeaf((*this).this_, *l);
        (*(*this).this_).root_ = *l as *mut KnaMap_u32_AvailableExpression_TreeNodeBase;
    }
}

impl maglev_KnaMap_PropertyKey_959f_EraseIf_Lambda_Lambda_438_924e4 {
    #[inline]
    pub unsafe fn call(this: *const Self, l: *mut *mut KnaMap_PropertyKey_959f_LeafNode) {
        *l = KnaMap_PropertyKey_959f::UnshareLeaf((*this).this_, *l);
        (*(*this).this_).root_ = *l as *mut KnaMap_PropertyKey_959f_TreeNodeBase;
    }
}

impl maglev_KnaMap_PropertyKey_959f_EraseIf_Lambda_Lambda_438_e5035 {
    #[inline]
    pub unsafe fn call(this: *const Self, l: *mut *mut KnaMap_PropertyKey_959f_LeafNode) {
        *l = KnaMap_PropertyKey_959f::UnshareLeaf((*this).this_, *l);
        (*(*this).this_).root_ = *l as *mut KnaMap_PropertyKey_959f_TreeNodeBase;
    }
}

impl maglev_KnaMap_PropertyKey_959f_EraseIf_Lambda_Lambda_438_feb2d {
    #[inline]
    pub unsafe fn call(this: *const Self, l: *mut *mut KnaMap_PropertyKey_959f_LeafNode) {
        *l = KnaMap_PropertyKey_959f::UnshareLeaf((*this).this_, *l);
        (*(*this).this_).root_ = *l as *mut KnaMap_PropertyKey_959f_TreeNodeBase;
    }
}

impl maglev_KnaMap_ValueNode_ptr_ValueNode_ptr_EraseIf_Lambda_Lambda_438_cb1b9 {
    #[inline]
    pub unsafe fn call(this: *const Self, l: *mut *mut KnaMap_ValueNode_ptr_ValueNode_ptr_LeafNode) {
        *l = KnaMap_ValueNode_ptr_ValueNode_ptr::UnshareLeaf((*this).this_, *l);
        (*(*this).this_).root_ = *l as *mut KnaMap_ValueNode_ptr_ValueNode_ptr_TreeNodeBase;
    }
}

impl maglev_KnaMap_ValueNode_ptr_ValueNode_ptr_EraseIf_Lambda_Lambda_438_ee38e {
    #[inline]
    pub unsafe fn call(this: *const Self, l: *mut *mut KnaMap_ValueNode_ptr_ValueNode_ptr_LeafNode) {
        *l = KnaMap_ValueNode_ptr_ValueNode_ptr::UnshareLeaf((*this).this_, *l);
        (*(*this).this_).root_ = *l as *mut KnaMap_ValueNode_ptr_ValueNode_ptr_TreeNodeBase;
    }
}

impl maglev_KnaMap_ValueNode_ptr_ValueNode_ptr_EraseIf_Lambda_Lambda_438_d0d89 {
    #[inline]
    pub unsafe fn call(this: *const Self, l: *mut *mut KnaMap_ValueNode_ptr_ValueNode_ptr_LeafNode) {
        *l = KnaMap_ValueNode_ptr_ValueNode_ptr::UnshareLeaf((*this).this_, *l);
        (*(*this).this_).root_ = *l as *mut KnaMap_ValueNode_ptr_ValueNode_ptr_TreeNodeBase;
    }
}

impl maglev_KnaMap_ValueNode_ptr_ValueNode_ptr_EraseIf_Lambda_Lambda_438_bd7ca {
    #[inline]
    pub unsafe fn call(this: *const Self, l: *mut *mut KnaMap_ValueNode_ptr_ValueNode_ptr_LeafNode) {
        *l = KnaMap_ValueNode_ptr_ValueNode_ptr::UnshareLeaf((*this).this_, *l);
        (*(*this).this_).root_ = *l as *mut KnaMap_ValueNode_ptr_ValueNode_ptr_TreeNodeBase;
    }
}

impl maglev_KnaMap_ValueNode_ptr_ValueNode_ptr_EraseIf_Lambda_Lambda_438_8705c {
    #[inline]
    pub unsafe fn call(this: *const Self, l: *mut *mut KnaMap_ValueNode_ptr_ValueNode_ptr_LeafNode) {
        *l = KnaMap_ValueNode_ptr_ValueNode_ptr::UnshareLeaf((*this).this_, *l);
        (*(*this).this_).root_ = *l as *mut KnaMap_ValueNode_ptr_ValueNode_ptr_TreeNodeBase;
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct KnaMap_58f6_EraseIf_Lambda_Lambda_467 {
    pub tree_detached: *mut bool,
    pub old_leaves: *mut base_SmallVector_LeafNode_ptr_64_7c312,
    pub this_: *mut KnaMap_58f6,
    pub out_leaves: *mut base_SmallVector_LeafNode_ptr_64_7c312,
    pub leaf_idx: *mut usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct maglev_KnaMap_u32_AvailableExpression_EraseIf_Lambda_Lambda_467_9386a {
    pub tree_detached: *mut bool,
    pub old_leaves: *mut base_SmallVector_LeafNode_ptr_64_007d7,
    pub this_: *mut KnaMap_u32_AvailableExpression,
    pub out_leaves: *mut base_SmallVector_LeafNode_ptr_64_007d7,
    pub leaf_idx: *mut usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct maglev_KnaMap_u32_AvailableExpression_EraseIf_Lambda_Lambda_467_6272b {
    pub tree_detached: *mut bool,
    pub old_leaves: *mut base_SmallVector_LeafNode_ptr_64_007d7,
    pub this_: *mut KnaMap_u32_AvailableExpression,
    pub out_leaves: *mut base_SmallVector_LeafNode_ptr_64_007d7,
    pub leaf_idx: *mut usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct maglev_KnaMap_ValueNode_ptr_ValueNode_ptr_EraseIf_Lambda_Lambda_467_26040 {
    pub tree_detached: *mut bool,
    pub old_leaves: *mut base_SmallVector_LeafNode_ptr_64_c9620,
    pub this_: *mut KnaMap_ValueNode_ptr_ValueNode_ptr,
    pub out_leaves: *mut base_SmallVector_LeafNode_ptr_64_c9620,
    pub leaf_idx: *mut usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct maglev_KnaMap_ValueNode_ptr_ValueNode_ptr_EraseIf_Lambda_Lambda_467_22fa1 {
    pub tree_detached: *mut bool,
    pub old_leaves: *mut base_SmallVector_LeafNode_ptr_64_c9620,
    pub this_: *mut KnaMap_ValueNode_ptr_ValueNode_ptr,
    pub out_leaves: *mut base_SmallVector_LeafNode_ptr_64_c9620,
    pub leaf_idx: *mut usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct maglev_KnaMap_ValueNode_ptr_ValueNode_ptr_EraseIf_Lambda_Lambda_467_edc2f {
    pub tree_detached: *mut bool,
    pub old_leaves: *mut base_SmallVector_LeafNode_ptr_64_c9620,
    pub this_: *mut KnaMap_ValueNode_ptr_ValueNode_ptr,
    pub out_leaves: *mut base_SmallVector_LeafNode_ptr_64_c9620,
    pub leaf_idx: *mut usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct maglev_KnaMap_ValueNode_ptr_ValueNode_ptr_EraseIf_Lambda_Lambda_467_a8af2 {
    pub tree_detached: *mut bool,
    pub old_leaves: *mut base_SmallVector_LeafNode_ptr_64_c9620,
    pub this_: *mut KnaMap_ValueNode_ptr_ValueNode_ptr,
    pub out_leaves: *mut base_SmallVector_LeafNode_ptr_64_c9620,
    pub leaf_idx: *mut usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct maglev_KnaMap_ValueNode_ptr_ValueNode_ptr_EraseIf_Lambda_Lambda_467_643c9 {
    pub tree_detached: *mut bool,
    pub old_leaves: *mut base_SmallVector_LeafNode_ptr_64_c9620,
    pub this_: *mut KnaMap_ValueNode_ptr_ValueNode_ptr,
    pub out_leaves: *mut base_SmallVector_LeafNode_ptr_64_c9620,
    pub leaf_idx: *mut usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct maglev_KnaMap_0f6e_EraseIf_Lambda_Lambda_467_96925 {
    pub tree_detached: *mut bool,
    pub old_leaves: *mut base_SmallVector_LeafNode_ptr_64_b908c,
    pub this_: *mut KnaMap_0f6e,
    pub out_leaves: *mut base_SmallVector_LeafNode_ptr_64_b908c,
    pub leaf_idx: *mut usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct maglev_KnaMap_0f6e_EraseIf_Lambda_Lambda_467_61096 {
    pub tree_detached: *mut bool,
    pub old_leaves: *mut base_SmallVector_LeafNode_ptr_64_b908c,
    pub this_: *mut KnaMap_0f6e,
    pub out_leaves: *mut base_SmallVector_LeafNode_ptr_64_b908c,
    pub leaf_idx: *mut usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct maglev_KnaMap_PropertyKey_959f_EraseIf_Lambda_Lambda_467_38ced {
    pub tree_detached: *mut bool,
    pub old_leaves: *mut base_SmallVector_LeafNode_ptr_64_7b5b8,
    pub this_: *mut KnaMap_PropertyKey_959f,
    pub out_leaves: *mut base_SmallVector_LeafNode_ptr_64_7b5b8,
    pub leaf_idx: *mut usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct maglev_KnaMap_PropertyKey_959f_EraseIf_Lambda_Lambda_467_aa27a {
    pub tree_detached: *mut bool,
    pub old_leaves: *mut base_SmallVector_LeafNode_ptr_64_7b5b8,
    pub this_: *mut KnaMap_PropertyKey_959f,
    pub out_leaves: *mut base_SmallVector_LeafNode_ptr_64_7b5b8,
    pub leaf_idx: *mut usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct maglev_KnaMap_PropertyKey_959f_EraseIf_Lambda_Lambda_467_579f9 {
    pub tree_detached: *mut bool,
    pub old_leaves: *mut base_SmallVector_LeafNode_ptr_64_7b5b8,
    pub this_: *mut KnaMap_PropertyKey_959f,
    pub out_leaves: *mut base_SmallVector_LeafNode_ptr_64_7b5b8,
    pub leaf_idx: *mut usize,
}

impl KnaMap_58f6_EraseIf_Lambda_Lambda_467 {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        if *(*this).tree_detached {
            return;
        }
        *(*this).tree_detached = true;
        for l in rt::values(
            base_SmallVector_LeafNode_ptr_64_7c312::begin((*this).old_leaves),
            base_SmallVector_LeafNode_ptr_64_7c312::end((*this).old_leaves),
        ) {
            KnaMap_58f6::AddRef(l as *mut KnaMap_58f6_TreeNodeBase);
        }
        KnaMap_58f6::Release((*this).this_, (*(*this).this_).root_);
        (*(*this).this_).root_ = std::ptr::null_mut::<KnaMap_58f6_TreeNodeBase>();
        base_SmallVector_LeafNode_ptr_64_7c312::reserve(
            (*this).out_leaves,
            base_SmallVector_LeafNode_ptr_64_7c312::size((*this).old_leaves),
        );
        let mut j: usize = 0;
        while j < *(*this).leaf_idx {
            base_SmallVector_LeafNode_ptr_64_7c312::push_back(
                (*this).out_leaves,
                *base_SmallVector_LeafNode_ptr_64_7c312::op_index((*this).old_leaves, j),
            );
            j = j.wrapping_add(1);
        }
    }
}

impl maglev_KnaMap_0f6e_EraseIf_Lambda_Lambda_467_61096 {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        if *(*this).tree_detached {
            return;
        }
        *(*this).tree_detached = true;
        for l in rt::values(
            base_SmallVector_LeafNode_ptr_64_b908c::begin((*this).old_leaves),
            base_SmallVector_LeafNode_ptr_64_b908c::end((*this).old_leaves),
        ) {
            KnaMap_0f6e::AddRef(l as *mut KnaMap_0f6e_TreeNodeBase);
        }
        KnaMap_0f6e::Release((*this).this_, (*(*this).this_).root_);
        (*(*this).this_).root_ = std::ptr::null_mut::<KnaMap_0f6e_TreeNodeBase>();
        base_SmallVector_LeafNode_ptr_64_b908c::reserve(
            (*this).out_leaves,
            base_SmallVector_LeafNode_ptr_64_b908c::size((*this).old_leaves),
        );
        let mut j: usize = 0;
        while j < *(*this).leaf_idx {
            base_SmallVector_LeafNode_ptr_64_b908c::push_back(
                (*this).out_leaves,
                *base_SmallVector_LeafNode_ptr_64_b908c::op_index((*this).old_leaves, j),
            );
            j = j.wrapping_add(1);
        }
    }
}

impl maglev_KnaMap_0f6e_EraseIf_Lambda_Lambda_467_96925 {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        if *(*this).tree_detached {
            return;
        }
        *(*this).tree_detached = true;
        for l in rt::values(
            base_SmallVector_LeafNode_ptr_64_b908c::begin((*this).old_leaves),
            base_SmallVector_LeafNode_ptr_64_b908c::end((*this).old_leaves),
        ) {
            KnaMap_0f6e::AddRef(l as *mut KnaMap_0f6e_TreeNodeBase);
        }
        KnaMap_0f6e::Release((*this).this_, (*(*this).this_).root_);
        (*(*this).this_).root_ = std::ptr::null_mut::<KnaMap_0f6e_TreeNodeBase>();
        base_SmallVector_LeafNode_ptr_64_b908c::reserve(
            (*this).out_leaves,
            base_SmallVector_LeafNode_ptr_64_b908c::size((*this).old_leaves),
        );
        let mut j: usize = 0;
        while j < *(*this).leaf_idx {
            base_SmallVector_LeafNode_ptr_64_b908c::push_back(
                (*this).out_leaves,
                *base_SmallVector_LeafNode_ptr_64_b908c::op_index((*this).old_leaves, j),
            );
            j = j.wrapping_add(1);
        }
    }
}

impl maglev_KnaMap_u32_AvailableExpression_EraseIf_Lambda_Lambda_467_9386a {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        if *(*this).tree_detached {
            return;
        }
        *(*this).tree_detached = true;
        for l in rt::values(
            base_SmallVector_LeafNode_ptr_64_007d7::begin((*this).old_leaves),
            base_SmallVector_LeafNode_ptr_64_007d7::end((*this).old_leaves),
        ) {
            KnaMap_u32_AvailableExpression::AddRef(l as *mut KnaMap_u32_AvailableExpression_TreeNodeBase);
        }
        KnaMap_u32_AvailableExpression::Release((*this).this_, (*(*this).this_).root_);
        (*(*this).this_).root_ = std::ptr::null_mut::<KnaMap_u32_AvailableExpression_TreeNodeBase>();
        base_SmallVector_LeafNode_ptr_64_007d7::reserve(
            (*this).out_leaves,
            base_SmallVector_LeafNode_ptr_64_007d7::size((*this).old_leaves),
        );
        let mut j: usize = 0;
        while j < *(*this).leaf_idx {
            base_SmallVector_LeafNode_ptr_64_007d7::push_back(
                (*this).out_leaves,
                *base_SmallVector_LeafNode_ptr_64_007d7::op_index((*this).old_leaves, j),
            );
            j = j.wrapping_add(1);
        }
    }
}

impl maglev_KnaMap_u32_AvailableExpression_EraseIf_Lambda_Lambda_467_6272b {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        if *(*this).tree_detached {
            return;
        }
        *(*this).tree_detached = true;
        for l in rt::values(
            base_SmallVector_LeafNode_ptr_64_007d7::begin((*this).old_leaves),
            base_SmallVector_LeafNode_ptr_64_007d7::end((*this).old_leaves),
        ) {
            KnaMap_u32_AvailableExpression::AddRef(l as *mut KnaMap_u32_AvailableExpression_TreeNodeBase);
        }
        KnaMap_u32_AvailableExpression::Release((*this).this_, (*(*this).this_).root_);
        (*(*this).this_).root_ = std::ptr::null_mut::<KnaMap_u32_AvailableExpression_TreeNodeBase>();
        base_SmallVector_LeafNode_ptr_64_007d7::reserve(
            (*this).out_leaves,
            base_SmallVector_LeafNode_ptr_64_007d7::size((*this).old_leaves),
        );
        let mut j: usize = 0;
        while j < *(*this).leaf_idx {
            base_SmallVector_LeafNode_ptr_64_007d7::push_back(
                (*this).out_leaves,
                *base_SmallVector_LeafNode_ptr_64_007d7::op_index((*this).old_leaves, j),
            );
            j = j.wrapping_add(1);
        }
    }
}

impl maglev_KnaMap_PropertyKey_959f_EraseIf_Lambda_Lambda_467_38ced {
    #[inline]
    pub unsafe fn call(this: *const Self) {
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
        KnaMap_PropertyKey_959f::Release((*this).this_, (*(*this).this_).root_);
        (*(*this).this_).root_ = std::ptr::null_mut::<KnaMap_PropertyKey_959f_TreeNodeBase>();
        base_SmallVector_LeafNode_ptr_64_7b5b8::reserve(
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

impl maglev_KnaMap_PropertyKey_959f_EraseIf_Lambda_Lambda_467_aa27a {
    #[inline]
    pub unsafe fn call(this: *const Self) {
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
        KnaMap_PropertyKey_959f::Release((*this).this_, (*(*this).this_).root_);
        (*(*this).this_).root_ = std::ptr::null_mut::<KnaMap_PropertyKey_959f_TreeNodeBase>();
        base_SmallVector_LeafNode_ptr_64_7b5b8::reserve(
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

impl maglev_KnaMap_PropertyKey_959f_EraseIf_Lambda_Lambda_467_579f9 {
    #[inline]
    pub unsafe fn call(this: *const Self) {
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
        KnaMap_PropertyKey_959f::Release((*this).this_, (*(*this).this_).root_);
        (*(*this).this_).root_ = std::ptr::null_mut::<KnaMap_PropertyKey_959f_TreeNodeBase>();
        base_SmallVector_LeafNode_ptr_64_7b5b8::reserve(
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

impl maglev_KnaMap_ValueNode_ptr_ValueNode_ptr_EraseIf_Lambda_Lambda_467_a8af2 {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        if *(*this).tree_detached {
            return;
        }
        *(*this).tree_detached = true;
        for l in rt::values(
            base_SmallVector_LeafNode_ptr_64_c9620::begin((*this).old_leaves),
            base_SmallVector_LeafNode_ptr_64_c9620::end((*this).old_leaves),
        ) {
            KnaMap_ValueNode_ptr_ValueNode_ptr::AddRef(l as *mut KnaMap_ValueNode_ptr_ValueNode_ptr_TreeNodeBase);
        }
        KnaMap_ValueNode_ptr_ValueNode_ptr::Release((*this).this_, (*(*this).this_).root_);
        (*(*this).this_).root_ = std::ptr::null_mut::<KnaMap_ValueNode_ptr_ValueNode_ptr_TreeNodeBase>();
        base_SmallVector_LeafNode_ptr_64_c9620::reserve(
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

impl maglev_KnaMap_ValueNode_ptr_ValueNode_ptr_EraseIf_Lambda_Lambda_467_26040 {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        if *(*this).tree_detached {
            return;
        }
        *(*this).tree_detached = true;
        for l in rt::values(
            base_SmallVector_LeafNode_ptr_64_c9620::begin((*this).old_leaves),
            base_SmallVector_LeafNode_ptr_64_c9620::end((*this).old_leaves),
        ) {
            KnaMap_ValueNode_ptr_ValueNode_ptr::AddRef(l as *mut KnaMap_ValueNode_ptr_ValueNode_ptr_TreeNodeBase);
        }
        KnaMap_ValueNode_ptr_ValueNode_ptr::Release((*this).this_, (*(*this).this_).root_);
        (*(*this).this_).root_ = std::ptr::null_mut::<KnaMap_ValueNode_ptr_ValueNode_ptr_TreeNodeBase>();
        base_SmallVector_LeafNode_ptr_64_c9620::reserve(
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

impl maglev_KnaMap_ValueNode_ptr_ValueNode_ptr_EraseIf_Lambda_Lambda_467_643c9 {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        if *(*this).tree_detached {
            return;
        }
        *(*this).tree_detached = true;
        for l in rt::values(
            base_SmallVector_LeafNode_ptr_64_c9620::begin((*this).old_leaves),
            base_SmallVector_LeafNode_ptr_64_c9620::end((*this).old_leaves),
        ) {
            KnaMap_ValueNode_ptr_ValueNode_ptr::AddRef(l as *mut KnaMap_ValueNode_ptr_ValueNode_ptr_TreeNodeBase);
        }
        KnaMap_ValueNode_ptr_ValueNode_ptr::Release((*this).this_, (*(*this).this_).root_);
        (*(*this).this_).root_ = std::ptr::null_mut::<KnaMap_ValueNode_ptr_ValueNode_ptr_TreeNodeBase>();
        base_SmallVector_LeafNode_ptr_64_c9620::reserve(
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

impl maglev_KnaMap_ValueNode_ptr_ValueNode_ptr_EraseIf_Lambda_Lambda_467_22fa1 {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        if *(*this).tree_detached {
            return;
        }
        *(*this).tree_detached = true;
        for l in rt::values(
            base_SmallVector_LeafNode_ptr_64_c9620::begin((*this).old_leaves),
            base_SmallVector_LeafNode_ptr_64_c9620::end((*this).old_leaves),
        ) {
            KnaMap_ValueNode_ptr_ValueNode_ptr::AddRef(l as *mut KnaMap_ValueNode_ptr_ValueNode_ptr_TreeNodeBase);
        }
        KnaMap_ValueNode_ptr_ValueNode_ptr::Release((*this).this_, (*(*this).this_).root_);
        (*(*this).this_).root_ = std::ptr::null_mut::<KnaMap_ValueNode_ptr_ValueNode_ptr_TreeNodeBase>();
        base_SmallVector_LeafNode_ptr_64_c9620::reserve(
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

impl maglev_KnaMap_ValueNode_ptr_ValueNode_ptr_EraseIf_Lambda_Lambda_467_edc2f {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        if *(*this).tree_detached {
            return;
        }
        *(*this).tree_detached = true;
        for l in rt::values(
            base_SmallVector_LeafNode_ptr_64_c9620::begin((*this).old_leaves),
            base_SmallVector_LeafNode_ptr_64_c9620::end((*this).old_leaves),
        ) {
            KnaMap_ValueNode_ptr_ValueNode_ptr::AddRef(l as *mut KnaMap_ValueNode_ptr_ValueNode_ptr_TreeNodeBase);
        }
        KnaMap_ValueNode_ptr_ValueNode_ptr::Release((*this).this_, (*(*this).this_).root_);
        (*(*this).this_).root_ = std::ptr::null_mut::<KnaMap_ValueNode_ptr_ValueNode_ptr_TreeNodeBase>();
        base_SmallVector_LeafNode_ptr_64_c9620::reserve(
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
pub struct maglev_KnaMap_PropertyKey_959f_EraseIf_Lambda_Lambda_485_d3242 {
    pub ensure_detached: *mut maglev_KnaMap_PropertyKey_959f_EraseIf_Lambda_Lambda_467_38ced,
    pub this_: *mut KnaMap_PropertyKey_959f,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct maglev_KnaMap_u32_AvailableExpression_EraseIf_Lambda_Lambda_485_6cb8d {
    pub ensure_detached: *mut maglev_KnaMap_u32_AvailableExpression_EraseIf_Lambda_Lambda_467_9386a,
    pub this_: *mut KnaMap_u32_AvailableExpression,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct maglev_KnaMap_u32_AvailableExpression_EraseIf_Lambda_Lambda_485_8395f {
    pub ensure_detached: *mut maglev_KnaMap_u32_AvailableExpression_EraseIf_Lambda_Lambda_467_6272b,
    pub this_: *mut KnaMap_u32_AvailableExpression,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct maglev_KnaMap_ValueNode_ptr_ValueNode_ptr_EraseIf_Lambda_Lambda_485_9b3d2 {
    pub ensure_detached: *mut maglev_KnaMap_ValueNode_ptr_ValueNode_ptr_EraseIf_Lambda_Lambda_467_26040,
    pub this_: *mut KnaMap_ValueNode_ptr_ValueNode_ptr,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct maglev_KnaMap_ValueNode_ptr_ValueNode_ptr_EraseIf_Lambda_Lambda_485_ec88a {
    pub ensure_detached: *mut maglev_KnaMap_ValueNode_ptr_ValueNode_ptr_EraseIf_Lambda_Lambda_467_22fa1,
    pub this_: *mut KnaMap_ValueNode_ptr_ValueNode_ptr,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct maglev_KnaMap_0f6e_EraseIf_Lambda_Lambda_485_0178b {
    pub ensure_detached: *mut maglev_KnaMap_0f6e_EraseIf_Lambda_Lambda_467_96925,
    pub this_: *mut KnaMap_0f6e,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct maglev_KnaMap_ValueNode_ptr_ValueNode_ptr_EraseIf_Lambda_Lambda_485_7c3ba {
    pub ensure_detached: *mut maglev_KnaMap_ValueNode_ptr_ValueNode_ptr_EraseIf_Lambda_Lambda_467_edc2f,
    pub this_: *mut KnaMap_ValueNode_ptr_ValueNode_ptr,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct maglev_KnaMap_0f6e_EraseIf_Lambda_Lambda_485_3f155 {
    pub ensure_detached: *mut maglev_KnaMap_0f6e_EraseIf_Lambda_Lambda_467_61096,
    pub this_: *mut KnaMap_0f6e,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct maglev_KnaMap_PropertyKey_959f_EraseIf_Lambda_Lambda_485_cf381 {
    pub ensure_detached: *mut maglev_KnaMap_PropertyKey_959f_EraseIf_Lambda_Lambda_467_aa27a,
    pub this_: *mut KnaMap_PropertyKey_959f,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct maglev_KnaMap_ValueNode_ptr_ValueNode_ptr_EraseIf_Lambda_Lambda_485_a6976 {
    pub ensure_detached: *mut maglev_KnaMap_ValueNode_ptr_ValueNode_ptr_EraseIf_Lambda_Lambda_467_a8af2,
    pub this_: *mut KnaMap_ValueNode_ptr_ValueNode_ptr,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct maglev_KnaMap_ValueNode_ptr_ValueNode_ptr_EraseIf_Lambda_Lambda_485_97c58 {
    pub ensure_detached: *mut maglev_KnaMap_ValueNode_ptr_ValueNode_ptr_EraseIf_Lambda_Lambda_467_643c9,
    pub this_: *mut KnaMap_ValueNode_ptr_ValueNode_ptr,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct KnaMap_58f6_EraseIf_Lambda_Lambda_485 {
    pub ensure_detached: *mut KnaMap_58f6_EraseIf_Lambda_Lambda_467,
    pub this_: *mut KnaMap_58f6,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct maglev_KnaMap_PropertyKey_959f_EraseIf_Lambda_Lambda_485_a811d {
    pub ensure_detached: *mut maglev_KnaMap_PropertyKey_959f_EraseIf_Lambda_Lambda_467_579f9,
    pub this_: *mut KnaMap_PropertyKey_959f,
}

impl KnaMap_58f6_EraseIf_Lambda_Lambda_485 {
    #[inline]
    pub unsafe fn call(this: *const Self, l: *mut *mut KnaMap_58f6_LeafNode) {
        KnaMap_58f6_EraseIf_Lambda_Lambda_467::call((*this).ensure_detached);
        if (**l).base.ref_count > 1 {
            *l = KnaMap_58f6::UnshareLeaf((*this).this_, *l);
        }
    }
}

impl maglev_KnaMap_0f6e_EraseIf_Lambda_Lambda_485_3f155 {
    #[inline]
    pub unsafe fn call(this: *const Self, l: *mut *mut KnaMap_0f6e_LeafNode) {
        maglev_KnaMap_0f6e_EraseIf_Lambda_Lambda_467_61096::call((*this).ensure_detached);
        if (**l).base.ref_count > 1 {
            *l = KnaMap_0f6e::UnshareLeaf((*this).this_, *l);
        }
    }
}

impl maglev_KnaMap_0f6e_EraseIf_Lambda_Lambda_485_0178b {
    #[inline]
    pub unsafe fn call(this: *const Self, l: *mut *mut KnaMap_0f6e_LeafNode) {
        maglev_KnaMap_0f6e_EraseIf_Lambda_Lambda_467_96925::call((*this).ensure_detached);
        if (**l).base.ref_count > 1 {
            *l = KnaMap_0f6e::UnshareLeaf((*this).this_, *l);
        }
    }
}

impl maglev_KnaMap_u32_AvailableExpression_EraseIf_Lambda_Lambda_485_6cb8d {
    #[inline]
    pub unsafe fn call(this: *const Self, l: *mut *mut KnaMap_u32_AvailableExpression_LeafNode) {
        maglev_KnaMap_u32_AvailableExpression_EraseIf_Lambda_Lambda_467_9386a::call((*this).ensure_detached);
        if (**l).base.ref_count > 1 {
            *l = KnaMap_u32_AvailableExpression::UnshareLeaf((*this).this_, *l);
        }
    }
}

impl maglev_KnaMap_u32_AvailableExpression_EraseIf_Lambda_Lambda_485_8395f {
    #[inline]
    pub unsafe fn call(this: *const Self, l: *mut *mut KnaMap_u32_AvailableExpression_LeafNode) {
        maglev_KnaMap_u32_AvailableExpression_EraseIf_Lambda_Lambda_467_6272b::call((*this).ensure_detached);
        if (**l).base.ref_count > 1 {
            *l = KnaMap_u32_AvailableExpression::UnshareLeaf((*this).this_, *l);
        }
    }
}

impl maglev_KnaMap_PropertyKey_959f_EraseIf_Lambda_Lambda_485_d3242 {
    #[inline]
    pub unsafe fn call(this: *const Self, l: *mut *mut KnaMap_PropertyKey_959f_LeafNode) {
        maglev_KnaMap_PropertyKey_959f_EraseIf_Lambda_Lambda_467_38ced::call((*this).ensure_detached);
        if (**l).base.ref_count > 1 {
            *l = KnaMap_PropertyKey_959f::UnshareLeaf((*this).this_, *l);
        }
    }
}

impl maglev_KnaMap_PropertyKey_959f_EraseIf_Lambda_Lambda_485_cf381 {
    #[inline]
    pub unsafe fn call(this: *const Self, l: *mut *mut KnaMap_PropertyKey_959f_LeafNode) {
        maglev_KnaMap_PropertyKey_959f_EraseIf_Lambda_Lambda_467_aa27a::call((*this).ensure_detached);
        if (**l).base.ref_count > 1 {
            *l = KnaMap_PropertyKey_959f::UnshareLeaf((*this).this_, *l);
        }
    }
}

impl maglev_KnaMap_PropertyKey_959f_EraseIf_Lambda_Lambda_485_a811d {
    #[inline]
    pub unsafe fn call(this: *const Self, l: *mut *mut KnaMap_PropertyKey_959f_LeafNode) {
        maglev_KnaMap_PropertyKey_959f_EraseIf_Lambda_Lambda_467_579f9::call((*this).ensure_detached);
        if (**l).base.ref_count > 1 {
            *l = KnaMap_PropertyKey_959f::UnshareLeaf((*this).this_, *l);
        }
    }
}

impl maglev_KnaMap_ValueNode_ptr_ValueNode_ptr_EraseIf_Lambda_Lambda_485_a6976 {
    #[inline]
    pub unsafe fn call(this: *const Self, l: *mut *mut KnaMap_ValueNode_ptr_ValueNode_ptr_LeafNode) {
        maglev_KnaMap_ValueNode_ptr_ValueNode_ptr_EraseIf_Lambda_Lambda_467_a8af2::call((*this).ensure_detached);
        if (**l).base.ref_count > 1 {
            *l = KnaMap_ValueNode_ptr_ValueNode_ptr::UnshareLeaf((*this).this_, *l);
        }
    }
}

impl maglev_KnaMap_ValueNode_ptr_ValueNode_ptr_EraseIf_Lambda_Lambda_485_9b3d2 {
    #[inline]
    pub unsafe fn call(this: *const Self, l: *mut *mut KnaMap_ValueNode_ptr_ValueNode_ptr_LeafNode) {
        maglev_KnaMap_ValueNode_ptr_ValueNode_ptr_EraseIf_Lambda_Lambda_467_26040::call((*this).ensure_detached);
        if (**l).base.ref_count > 1 {
            *l = KnaMap_ValueNode_ptr_ValueNode_ptr::UnshareLeaf((*this).this_, *l);
        }
    }
}

impl maglev_KnaMap_ValueNode_ptr_ValueNode_ptr_EraseIf_Lambda_Lambda_485_97c58 {
    #[inline]
    pub unsafe fn call(this: *const Self, l: *mut *mut KnaMap_ValueNode_ptr_ValueNode_ptr_LeafNode) {
        maglev_KnaMap_ValueNode_ptr_ValueNode_ptr_EraseIf_Lambda_Lambda_467_643c9::call((*this).ensure_detached);
        if (**l).base.ref_count > 1 {
            *l = KnaMap_ValueNode_ptr_ValueNode_ptr::UnshareLeaf((*this).this_, *l);
        }
    }
}

impl maglev_KnaMap_ValueNode_ptr_ValueNode_ptr_EraseIf_Lambda_Lambda_485_ec88a {
    #[inline]
    pub unsafe fn call(this: *const Self, l: *mut *mut KnaMap_ValueNode_ptr_ValueNode_ptr_LeafNode) {
        maglev_KnaMap_ValueNode_ptr_ValueNode_ptr_EraseIf_Lambda_Lambda_467_22fa1::call((*this).ensure_detached);
        if (**l).base.ref_count > 1 {
            *l = KnaMap_ValueNode_ptr_ValueNode_ptr::UnshareLeaf((*this).this_, *l);
        }
    }
}

impl maglev_KnaMap_ValueNode_ptr_ValueNode_ptr_EraseIf_Lambda_Lambda_485_7c3ba {
    #[inline]
    pub unsafe fn call(this: *const Self, l: *mut *mut KnaMap_ValueNode_ptr_ValueNode_ptr_LeafNode) {
        maglev_KnaMap_ValueNode_ptr_ValueNode_ptr_EraseIf_Lambda_Lambda_467_edc2f::call((*this).ensure_detached);
        if (**l).base.ref_count > 1 {
            *l = KnaMap_ValueNode_ptr_ValueNode_ptr::UnshareLeaf((*this).this_, *l);
        }
    }
}

impl KnaMap_58f6 {
    // Destructively merges `rhs` into `*this` in ascending key order (`rhs` must
    // be a distinct `KnaMap` instance):
    // - Keys in both maps: `merge(const Key&, Value& lhs, const Value& rhs)` may
    //   mutate `lhs` and returns true to keep the entry, or false to erase it.
    //   For `Value == ValueNode*`, if `merge` returns false and either value is
    //   an Identity wrapper, `lhs` is updated to `lhs->UnwrapIdentities()` and
    //   `merge` is retried with the unwrapped values. When `KeepLhsOnlyFunc` is
    //   `NeverKeepLhsOnly`, `CanSkipSharedRange` skips shared roots and leaves
    //   once value-type-specific survival and side-effect invariants are met.
    // - Keys only in `*this`: `keep_lhs_only(const Key&, Value& lhs)` may mutate
    //   `lhs` and returns true to keep the entry, or false to erase it.
    // - Keys only in `rhs`: dropped.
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
            && Self::CanSkipSharedRange_1_1_20f8(Self::begin(this), Self::end(this), *merge)
        {
            return;
        }
        let mut rhs_it = Self::begin(rhs);
        let mut rhs_end = Self::end(rhs);
        let mut eval_entry = KnaMap_58f6_DestructivelyMergeWith_DefaultMergeFunc_882d_Lambda_551 { merge };
        let process_leaf = KnaMap_58f6_DestructivelyMergeWith_DefaultMergeFunc_882d_Lambda_567 {
            rhs_it: &raw mut rhs_it,
            rhs_end: &raw mut rhs_end,
            eval_entry: &raw mut eval_entry,
            keep_lhs_only,
        };
        if (*(*this).root_).is_leaf {
            let mut leaf = (*this).root_ as *mut KnaMap_58f6_LeafNode;
            let old_count = (*leaf).base.num_keys as usize;
            let write_idx = KnaMap_58f6_DestructivelyMergeWith_DefaultMergeFunc_882d_Lambda_567::maglev_call_Lambda_LeafNode_ptr_ref_bool_Lambda_ref_const_567_4d3d5(&raw const process_leaf, &raw mut leaf, (*leaf).base.ref_count == 1, &mut KnaMap_58f6_DestructivelyMergeWith_DefaultMergeFunc_882d_Lambda_638 { this_: this });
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
        base_SmallVector_LeafNode_ptr_64_7c312::ctor(old_leaves);
        let _old_leaves = rt::guard(old_leaves);
        Self::CollectLeaves((*this).root_, old_leaves);
        rt::local!(out_leaves, base_SmallVector_LeafNode_ptr_64_7c312);
        base_SmallVector_LeafNode_ptr_64_7c312::ctor(out_leaves);
        let _out_leaves = rt::guard(out_leaves);
        let mut tree_detached: bool = false;
        let mut leaf_idx: usize = 0;
        let mut ensure_detached = KnaMap_58f6_DestructivelyMergeWith_DefaultMergeFunc_882d_Lambda_662 {
            tree_detached: &raw mut tree_detached,
            old_leaves,
            this_: this,
            out_leaves,
            leaf_idx: &raw mut leaf_idx,
        };
        let mut new_total_size: usize = 0;
        while leaf_idx < base_SmallVector_LeafNode_ptr_64_7c312::size(old_leaves) {
            'next: {
                let mut leaf = *base_SmallVector_LeafNode_ptr_64_7c312::op_index(old_leaves, leaf_idx);
                let old_count = (*leaf).base.num_keys as usize;
                let first_k: *const pair_ValueNode_ptr_ValueNode_ptr = KnaMap_58f6_LeafNode::key(leaf, 0);
                while KnaMap_58f6_const_iterator::op_ne(&raw const rhs_it, &raw const rhs_end)
                    && __Cr_op_lt_strong_ordering__CmpUnspecifiedParam_a8185(
                        op_cmp_ValueNode_ptr_1701(
                            (*KnaMap_58f6_const_iterator::op_arrow(&raw const rhs_it)).first,
                            *first_k,
                        ),
                        _CmpUnspecifiedParam { _empty: 0 },
                    )
                {
                    KnaMap_58f6_const_iterator::op_inc(&raw mut rhs_it);
                }
                if KnaMap_58f6_const_iterator::op_ne(&raw const rhs_it, &raw const rhs_end)
                    && KnaMap_58f6_const_iterator::CurrentLeaf(&raw const rhs_it) == leaf as *const KnaMap_58f6_LeafNode
                    && Self::CanSkipSharedRange_1_1_daae(
                        KnaMap_58f6_LeafNode::entries(leaf),
                        KnaMap_58f6_LeafNode::entries(leaf).add(old_count),
                        *merge,
                    )
                {
                    KnaMap_58f6_const_iterator::SkipCurrentLeaf(&raw mut rhs_it);
                    new_total_size = new_total_size.wrapping_add(old_count);
                    if tree_detached {
                        Self::AppendOrCoalesceLeaf(this, out_leaves, leaf);
                    }
                    break 'next;
                }
                let write_idx = KnaMap_58f6_DestructivelyMergeWith_DefaultMergeFunc_882d_Lambda_567::maglev_call_Lambda_LeafNode_ptr_ref_bool_Lambda_ref_const_567_115b6(&raw const process_leaf, &raw mut leaf, tree_detached && (*leaf).base.ref_count == 1, &mut KnaMap_58f6_DestructivelyMergeWith_DefaultMergeFunc_882d_Lambda_694 { ensure_detached: &raw mut ensure_detached, this_: this });
                if write_idx == 0 {
                    KnaMap_58f6_DestructivelyMergeWith_DefaultMergeFunc_882d_Lambda_662::call(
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
}

impl KnaMap_0f6e {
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
        if Self::IsSharedWith(this, rhs) && Self::maglev_CanSkipSharedRange_1_0_const_iterator_Lambda_const_iterator_const_iterator_Lambda_ref_804_2c934(Self::begin(this), Self::end(this), merge) {
            return;
        }
        let mut rhs_it = Self::begin(rhs);
        let mut rhs_end = Self::end(rhs);
        let mut eval_entry =
            maglev_KnaMap_0f6e_DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_Lambda_551_e0f1d { merge };
        let process_leaf = maglev_KnaMap_0f6e_DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_Lambda_567_698cd {
            rhs_it: &raw mut rhs_it,
            rhs_end: &raw mut rhs_end,
            eval_entry: &raw mut eval_entry,
            keep_lhs_only,
        };
        if (*(*this).root_).is_leaf {
            let mut leaf = (*this).root_ as *mut KnaMap_0f6e_LeafNode;
            let old_count = (*leaf).base.num_keys as usize;
            let write_idx = maglev_KnaMap_0f6e_DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_Lambda_567_698cd::maglev_call_Lambda_LeafNode_ptr_ref_bool_Lambda_ref_const_567_55017(&raw const process_leaf, &raw mut leaf, (*leaf).base.ref_count == 1, &mut maglev_KnaMap_0f6e_DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_Lambda_638_fc358 { this_: this });
            if write_idx == old_count {
                return;
            }
            if write_idx == 0 {
                Self::Release(this, (*this).root_);
                (*this).root_ = std::ptr::null_mut::<KnaMap_0f6e_TreeNodeBase>();
                (*this).size_ = 0;
                return;
            }
            (*leaf).base.num_keys = write_idx as u16;
            (*this).size_ = write_idx as u32;
            return;
        }
        rt::local!(old_leaves, base_SmallVector_LeafNode_ptr_64_b908c);
        base_SmallVector_LeafNode_ptr_64_b908c::ctor(old_leaves);
        let _old_leaves = rt::guard(old_leaves);
        Self::CollectLeaves((*this).root_, old_leaves);
        rt::local!(out_leaves, base_SmallVector_LeafNode_ptr_64_b908c);
        base_SmallVector_LeafNode_ptr_64_b908c::ctor(out_leaves);
        let _out_leaves = rt::guard(out_leaves);
        let mut tree_detached: bool = false;
        let mut leaf_idx: usize = 0;
        let mut ensure_detached = maglev_KnaMap_0f6e_DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_Lambda_662_2a2c1 {
            tree_detached: &raw mut tree_detached,
            old_leaves,
            this_: this,
            out_leaves,
            leaf_idx: &raw mut leaf_idx,
        };
        let mut new_total_size: usize = 0;
        while leaf_idx < base_SmallVector_LeafNode_ptr_64_b908c::size(old_leaves) {
            'next: {
                let mut leaf = *base_SmallVector_LeafNode_ptr_64_b908c::op_index(old_leaves, leaf_idx);
                let old_count = (*leaf).base.num_keys as usize;
                let first_k: *const tuple_ValueNode_ptr_i32 = KnaMap_0f6e_LeafNode::key(leaf, 0);
                while KnaMap_0f6e_const_iterator::op_ne(&raw const rhs_it, &raw const rhs_end)
                    && __Cr_op_lt_strong_ordering__CmpUnspecifiedParam_a8185(
                        op_cmp_ValueNode_ptr_3f89(
                            &raw const (*KnaMap_0f6e_const_iterator::op_arrow(&raw const rhs_it)).first,
                            first_k,
                        ),
                        _CmpUnspecifiedParam { _empty: 0 },
                    )
                {
                    KnaMap_0f6e_const_iterator::op_inc(&raw mut rhs_it);
                }
                if KnaMap_0f6e_const_iterator::op_ne(&raw const rhs_it, &raw const rhs_end)
                    && KnaMap_0f6e_const_iterator::CurrentLeaf(&raw const rhs_it) == leaf as *const KnaMap_0f6e_LeafNode
                    && Self::CanSkipSharedRange_1_0_392d(
                        KnaMap_0f6e_LeafNode::entries(leaf),
                        KnaMap_0f6e_LeafNode::entries(leaf).add(old_count),
                        merge,
                    )
                {
                    KnaMap_0f6e_const_iterator::SkipCurrentLeaf(&raw mut rhs_it);
                    new_total_size = new_total_size.wrapping_add(old_count);
                    if tree_detached {
                        Self::AppendOrCoalesceLeaf(this, out_leaves, leaf);
                    }
                    break 'next;
                }
                let write_idx = maglev_KnaMap_0f6e_DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_Lambda_567_698cd::maglev_call_Lambda_LeafNode_ptr_ref_bool_Lambda_ref_const_567_ae55c(&raw const process_leaf, &raw mut leaf, tree_detached && (*leaf).base.ref_count == 1, &mut maglev_KnaMap_0f6e_DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_Lambda_694_f07af { ensure_detached: &raw mut ensure_detached, this_: this });
                if write_idx == 0 {
                    maglev_KnaMap_0f6e_DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_Lambda_662_2a2c1::call(
                        &raw const ensure_detached,
                    );
                    Self::Release(this, leaf as *mut KnaMap_0f6e_TreeNodeBase);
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
        if Self::IsSharedWith(this, rhs) && Self::maglev_CanSkipSharedRange_1_0_const_iterator_Lambda_const_iterator_const_iterator_Lambda_ref_804_8a9df(Self::begin(this), Self::end(this), merge) {
            return;
        }
        let mut rhs_it = Self::begin(rhs);
        let mut rhs_end = Self::end(rhs);
        let mut eval_entry =
            maglev_KnaMap_0f6e_DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_Lambda_551_4839e { merge };
        let process_leaf = maglev_KnaMap_0f6e_DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_Lambda_567_851b4 {
            rhs_it: &raw mut rhs_it,
            rhs_end: &raw mut rhs_end,
            eval_entry: &raw mut eval_entry,
            keep_lhs_only,
        };
        if (*(*this).root_).is_leaf {
            let mut leaf = (*this).root_ as *mut KnaMap_0f6e_LeafNode;
            let old_count = (*leaf).base.num_keys as usize;
            let write_idx = maglev_KnaMap_0f6e_DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_Lambda_567_851b4::maglev_call_Lambda_LeafNode_ptr_ref_bool_Lambda_ref_const_567_58636(&raw const process_leaf, &raw mut leaf, (*leaf).base.ref_count == 1, &mut maglev_KnaMap_0f6e_DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_Lambda_638_32bfe { this_: this });
            if write_idx == old_count {
                return;
            }
            if write_idx == 0 {
                Self::Release(this, (*this).root_);
                (*this).root_ = std::ptr::null_mut::<KnaMap_0f6e_TreeNodeBase>();
                (*this).size_ = 0;
                return;
            }
            (*leaf).base.num_keys = write_idx as u16;
            (*this).size_ = write_idx as u32;
            return;
        }
        rt::local!(old_leaves, base_SmallVector_LeafNode_ptr_64_b908c);
        base_SmallVector_LeafNode_ptr_64_b908c::ctor(old_leaves);
        let _old_leaves = rt::guard(old_leaves);
        Self::CollectLeaves((*this).root_, old_leaves);
        rt::local!(out_leaves, base_SmallVector_LeafNode_ptr_64_b908c);
        base_SmallVector_LeafNode_ptr_64_b908c::ctor(out_leaves);
        let _out_leaves = rt::guard(out_leaves);
        let mut tree_detached: bool = false;
        let mut leaf_idx: usize = 0;
        let mut ensure_detached = maglev_KnaMap_0f6e_DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_Lambda_662_f92ea {
            tree_detached: &raw mut tree_detached,
            old_leaves,
            this_: this,
            out_leaves,
            leaf_idx: &raw mut leaf_idx,
        };
        let mut new_total_size: usize = 0;
        while leaf_idx < base_SmallVector_LeafNode_ptr_64_b908c::size(old_leaves) {
            'next: {
                let mut leaf = *base_SmallVector_LeafNode_ptr_64_b908c::op_index(old_leaves, leaf_idx);
                let old_count = (*leaf).base.num_keys as usize;
                let first_k: *const tuple_ValueNode_ptr_i32 = KnaMap_0f6e_LeafNode::key(leaf, 0);
                while KnaMap_0f6e_const_iterator::op_ne(&raw const rhs_it, &raw const rhs_end)
                    && __Cr_op_lt_strong_ordering__CmpUnspecifiedParam_a8185(
                        op_cmp_ValueNode_ptr_3f89(
                            &raw const (*KnaMap_0f6e_const_iterator::op_arrow(&raw const rhs_it)).first,
                            first_k,
                        ),
                        _CmpUnspecifiedParam { _empty: 0 },
                    )
                {
                    KnaMap_0f6e_const_iterator::op_inc(&raw mut rhs_it);
                }
                if KnaMap_0f6e_const_iterator::op_ne(&raw const rhs_it, &raw const rhs_end)
                    && KnaMap_0f6e_const_iterator::CurrentLeaf(&raw const rhs_it) == leaf as *const KnaMap_0f6e_LeafNode
                    && Self::CanSkipSharedRange_1_0_4f11(
                        KnaMap_0f6e_LeafNode::entries(leaf),
                        KnaMap_0f6e_LeafNode::entries(leaf).add(old_count),
                        merge,
                    )
                {
                    KnaMap_0f6e_const_iterator::SkipCurrentLeaf(&raw mut rhs_it);
                    new_total_size = new_total_size.wrapping_add(old_count);
                    if tree_detached {
                        Self::AppendOrCoalesceLeaf(this, out_leaves, leaf);
                    }
                    break 'next;
                }
                let write_idx = maglev_KnaMap_0f6e_DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_Lambda_567_851b4::maglev_call_Lambda_LeafNode_ptr_ref_bool_Lambda_ref_const_567_154c7(&raw const process_leaf, &raw mut leaf, tree_detached && (*leaf).base.ref_count == 1, &mut maglev_KnaMap_0f6e_DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_Lambda_694_4e87c { ensure_detached: &raw mut ensure_detached, this_: this });
                if write_idx == 0 {
                    maglev_KnaMap_0f6e_DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_Lambda_662_f92ea::call(
                        &raw const ensure_detached,
                    );
                    Self::Release(this, leaf as *mut KnaMap_0f6e_TreeNodeBase);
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
            && Self::CanSkipSharedRange_1_1_66e2(Self::begin(this), Self::end(this), *merge)
        {
            return;
        }
        let mut rhs_it = Self::begin(rhs);
        let mut rhs_end = Self::end(rhs);
        let mut eval_entry = KnaMap_0f6e_DestructivelyMergeWith_DefaultMergeFunc_99da_Lambda_551 { merge };
        let process_leaf = KnaMap_0f6e_DestructivelyMergeWith_DefaultMergeFunc_99da_Lambda_567 {
            rhs_it: &raw mut rhs_it,
            rhs_end: &raw mut rhs_end,
            eval_entry: &raw mut eval_entry,
            keep_lhs_only,
        };
        if (*(*this).root_).is_leaf {
            let mut leaf = (*this).root_ as *mut KnaMap_0f6e_LeafNode;
            let old_count = (*leaf).base.num_keys as usize;
            let write_idx = KnaMap_0f6e_DestructivelyMergeWith_DefaultMergeFunc_99da_Lambda_567::maglev_call_Lambda_LeafNode_ptr_ref_bool_Lambda_ref_const_567_0f0aa(&raw const process_leaf, &raw mut leaf, (*leaf).base.ref_count == 1, &mut KnaMap_0f6e_DestructivelyMergeWith_DefaultMergeFunc_99da_Lambda_638 { this_: this });
            if write_idx == old_count {
                return;
            }
            if write_idx == 0 {
                Self::Release(this, (*this).root_);
                (*this).root_ = std::ptr::null_mut::<KnaMap_0f6e_TreeNodeBase>();
                (*this).size_ = 0;
                return;
            }
            (*leaf).base.num_keys = write_idx as u16;
            (*this).size_ = write_idx as u32;
            return;
        }
        rt::local!(old_leaves, base_SmallVector_LeafNode_ptr_64_b908c);
        base_SmallVector_LeafNode_ptr_64_b908c::ctor(old_leaves);
        let _old_leaves = rt::guard(old_leaves);
        Self::CollectLeaves((*this).root_, old_leaves);
        rt::local!(out_leaves, base_SmallVector_LeafNode_ptr_64_b908c);
        base_SmallVector_LeafNode_ptr_64_b908c::ctor(out_leaves);
        let _out_leaves = rt::guard(out_leaves);
        let mut tree_detached: bool = false;
        let mut leaf_idx: usize = 0;
        let mut ensure_detached = KnaMap_0f6e_DestructivelyMergeWith_DefaultMergeFunc_99da_Lambda_662 {
            tree_detached: &raw mut tree_detached,
            old_leaves,
            this_: this,
            out_leaves,
            leaf_idx: &raw mut leaf_idx,
        };
        let mut new_total_size: usize = 0;
        while leaf_idx < base_SmallVector_LeafNode_ptr_64_b908c::size(old_leaves) {
            'next: {
                let mut leaf = *base_SmallVector_LeafNode_ptr_64_b908c::op_index(old_leaves, leaf_idx);
                let old_count = (*leaf).base.num_keys as usize;
                let first_k: *const tuple_ValueNode_ptr_i32 = KnaMap_0f6e_LeafNode::key(leaf, 0);
                while KnaMap_0f6e_const_iterator::op_ne(&raw const rhs_it, &raw const rhs_end)
                    && __Cr_op_lt_strong_ordering__CmpUnspecifiedParam_a8185(
                        op_cmp_ValueNode_ptr_3f89(
                            &raw const (*KnaMap_0f6e_const_iterator::op_arrow(&raw const rhs_it)).first,
                            first_k,
                        ),
                        _CmpUnspecifiedParam { _empty: 0 },
                    )
                {
                    KnaMap_0f6e_const_iterator::op_inc(&raw mut rhs_it);
                }
                if KnaMap_0f6e_const_iterator::op_ne(&raw const rhs_it, &raw const rhs_end)
                    && KnaMap_0f6e_const_iterator::CurrentLeaf(&raw const rhs_it) == leaf as *const KnaMap_0f6e_LeafNode
                    && Self::CanSkipSharedRange_1_1_e866(
                        KnaMap_0f6e_LeafNode::entries(leaf),
                        KnaMap_0f6e_LeafNode::entries(leaf).add(old_count),
                        *merge,
                    )
                {
                    KnaMap_0f6e_const_iterator::SkipCurrentLeaf(&raw mut rhs_it);
                    new_total_size = new_total_size.wrapping_add(old_count);
                    if tree_detached {
                        Self::AppendOrCoalesceLeaf(this, out_leaves, leaf);
                    }
                    break 'next;
                }
                let write_idx = KnaMap_0f6e_DestructivelyMergeWith_DefaultMergeFunc_99da_Lambda_567::maglev_call_Lambda_LeafNode_ptr_ref_bool_Lambda_ref_const_567_721d7(&raw const process_leaf, &raw mut leaf, tree_detached && (*leaf).base.ref_count == 1, &mut KnaMap_0f6e_DestructivelyMergeWith_DefaultMergeFunc_99da_Lambda_694 { ensure_detached: &raw mut ensure_detached, this_: this });
                if write_idx == 0 {
                    KnaMap_0f6e_DestructivelyMergeWith_DefaultMergeFunc_99da_Lambda_662::call(
                        &raw const ensure_detached,
                    );
                    Self::Release(this, leaf as *mut KnaMap_0f6e_TreeNodeBase);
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
}

impl KnaMap_u32_AvailableExpression {
    #[inline]
    pub unsafe fn DestructivelyMergeWith_Lambda_NeverKeepLhsOnly(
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
        let mut eval_entry =
            KnaMap_u32_AvailableExpression_DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_Lambda_551 { merge };
        let process_leaf = KnaMap_u32_AvailableExpression_DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_Lambda_567 {
            rhs_it: &raw mut rhs_it,
            rhs_end: &raw mut rhs_end,
            eval_entry: &raw mut eval_entry,
            keep_lhs_only,
        };
        if (*(*this).root_).is_leaf {
            let mut leaf = (*this).root_ as *mut KnaMap_u32_AvailableExpression_LeafNode;
            let old_count = (*leaf).base.num_keys as usize;
            let write_idx = KnaMap_u32_AvailableExpression_DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_Lambda_567::maglev_call_Lambda_LeafNode_ptr_ref_bool_Lambda_ref_const_567_02255(&raw const process_leaf, &raw mut leaf, (*leaf).base.ref_count == 1, &mut KnaMap_u32_AvailableExpression_DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_Lambda_638 { this_: this });
            if write_idx == old_count {
                return;
            }
            if write_idx == 0 {
                Self::Release(this, (*this).root_);
                (*this).root_ = std::ptr::null_mut::<KnaMap_u32_AvailableExpression_TreeNodeBase>();
                (*this).size_ = 0;
                return;
            }
            (*leaf).base.num_keys = write_idx as u16;
            (*this).size_ = write_idx as u32;
            return;
        }
        rt::local!(old_leaves, base_SmallVector_LeafNode_ptr_64_007d7);
        base_SmallVector_LeafNode_ptr_64_007d7::ctor(old_leaves);
        let _old_leaves = rt::guard(old_leaves);
        Self::CollectLeaves((*this).root_, old_leaves);
        rt::local!(out_leaves, base_SmallVector_LeafNode_ptr_64_007d7);
        base_SmallVector_LeafNode_ptr_64_007d7::ctor(out_leaves);
        let _out_leaves = rt::guard(out_leaves);
        let mut tree_detached: bool = false;
        let mut leaf_idx: usize = 0;
        let mut ensure_detached =
            KnaMap_u32_AvailableExpression_DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_Lambda_662 {
                tree_detached: &raw mut tree_detached,
                old_leaves,
                this_: this,
                out_leaves,
                leaf_idx: &raw mut leaf_idx,
            };
        let mut new_total_size: usize = 0;
        while leaf_idx < base_SmallVector_LeafNode_ptr_64_007d7::size(old_leaves) {
            'next: {
                let mut leaf = *base_SmallVector_LeafNode_ptr_64_007d7::op_index(old_leaves, leaf_idx);
                let old_count = (*leaf).base.num_keys as usize;
                let first_k: *const u32 = KnaMap_u32_AvailableExpression_LeafNode::key(leaf, 0);
                while KnaMap_u32_AvailableExpression_const_iterator::op_ne(&raw const rhs_it, &raw const rhs_end)
                    && (*KnaMap_u32_AvailableExpression_const_iterator::op_arrow(&raw const rhs_it)).first < *first_k
                {
                    KnaMap_u32_AvailableExpression_const_iterator::op_inc(&raw mut rhs_it);
                }
                if KnaMap_u32_AvailableExpression_const_iterator::op_ne(&raw const rhs_it, &raw const rhs_end)
                    && KnaMap_u32_AvailableExpression_const_iterator::CurrentLeaf(&raw const rhs_it)
                        == leaf as *const KnaMap_u32_AvailableExpression_LeafNode
                    && Self::CanSkipSharedRange_1_0_1faa(
                        KnaMap_u32_AvailableExpression_LeafNode::entries(leaf),
                        KnaMap_u32_AvailableExpression_LeafNode::entries(leaf).add(old_count),
                        merge,
                    )
                {
                    KnaMap_u32_AvailableExpression_const_iterator::SkipCurrentLeaf(&raw mut rhs_it);
                    new_total_size = new_total_size.wrapping_add(old_count);
                    if tree_detached {
                        Self::AppendOrCoalesceLeaf(this, out_leaves, leaf);
                    }
                    break 'next;
                }
                let write_idx = KnaMap_u32_AvailableExpression_DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_Lambda_567::maglev_call_Lambda_LeafNode_ptr_ref_bool_Lambda_ref_const_567_01fb4(&raw const process_leaf, &raw mut leaf, tree_detached && (*leaf).base.ref_count == 1, &mut KnaMap_u32_AvailableExpression_DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_Lambda_694 { ensure_detached: &raw mut ensure_detached, this_: this });
                if write_idx == 0 {
                    KnaMap_u32_AvailableExpression_DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_Lambda_662::call(
                        &raw const ensure_detached,
                    );
                    Self::Release(this, leaf as *mut KnaMap_u32_AvailableExpression_TreeNodeBase);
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
}

impl KnaMap_PropertyKey_959f {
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
            Self::clear(this);
            return;
        }
        if Self::IsSharedWith(this, rhs) && Self::maglev_CanSkipSharedRange_1_0_const_iterator_Lambda_const_iterator_const_iterator_Lambda_ref_804_7c5fa(Self::begin(this), Self::end(this), merge) {
            return;
        }
        let mut rhs_it = Self::begin(rhs);
        let mut rhs_end = Self::end(rhs);
        let mut eval_entry =
            maglev_KnaMap_PropertyKey_959f_DestructivelyMergeWith_Lambda_ref_NeverKeepLhsOnly_Lambda_551_9e007 {
                merge,
            };
        let process_leaf =
            maglev_KnaMap_PropertyKey_959f_DestructivelyMergeWith_Lambda_ref_NeverKeepLhsOnly_Lambda_567_e37d4 {
                rhs_it: &raw mut rhs_it,
                rhs_end: &raw mut rhs_end,
                eval_entry: &raw mut eval_entry,
                keep_lhs_only,
            };
        if (*(*this).root_).is_leaf {
            let mut leaf = (*this).root_ as *mut KnaMap_PropertyKey_959f_LeafNode;
            let old_count = (*leaf).base.num_keys as usize;
            let write_idx = maglev_KnaMap_PropertyKey_959f_DestructivelyMergeWith_Lambda_ref_NeverKeepLhsOnly_Lambda_567_e37d4::maglev_call_Lambda_LeafNode_ptr_ref_bool_Lambda_ref_const_567_ae455(&raw const process_leaf, &raw mut leaf, (*leaf).base.ref_count == 1, &mut maglev_KnaMap_PropertyKey_959f_DestructivelyMergeWith_Lambda_ref_NeverKeepLhsOnly_Lambda_638_ecaa4 { this_: this });
            if write_idx == old_count {
                return;
            }
            if write_idx == 0 {
                Self::Release(this, (*this).root_);
                (*this).root_ = std::ptr::null_mut::<KnaMap_PropertyKey_959f_TreeNodeBase>();
                (*this).size_ = 0;
                return;
            }
            for i in write_idx..old_count {
                pair_PropertyKey_809d::dtor(KnaMap_PropertyKey_959f_LeafNode::entries(leaf).add(i));
            }
            (*leaf).base.num_keys = write_idx as u16;
            (*this).size_ = write_idx as u32;
            return;
        }
        rt::local!(old_leaves, base_SmallVector_LeafNode_ptr_64_7b5b8);
        base_SmallVector_LeafNode_ptr_64_7b5b8::ctor(old_leaves);
        let _old_leaves = rt::guard(old_leaves);
        Self::CollectLeaves((*this).root_, old_leaves);
        rt::local!(out_leaves, base_SmallVector_LeafNode_ptr_64_7b5b8);
        base_SmallVector_LeafNode_ptr_64_7b5b8::ctor(out_leaves);
        let _out_leaves = rt::guard(out_leaves);
        let mut tree_detached: bool = false;
        let mut leaf_idx: usize = 0;
        let mut ensure_detached =
            maglev_KnaMap_PropertyKey_959f_DestructivelyMergeWith_Lambda_ref_NeverKeepLhsOnly_Lambda_662_e8162 {
                tree_detached: &raw mut tree_detached,
                old_leaves,
                this_: this,
                out_leaves,
                leaf_idx: &raw mut leaf_idx,
            };
        let mut new_total_size: usize = 0;
        while leaf_idx < base_SmallVector_LeafNode_ptr_64_7b5b8::size(old_leaves) {
            'next: {
                let mut leaf = *base_SmallVector_LeafNode_ptr_64_7b5b8::op_index(old_leaves, leaf_idx);
                let old_count = (*leaf).base.num_keys as usize;
                let first_k: *const PropertyKey = KnaMap_PropertyKey_959f_LeafNode::key(leaf, 0);
                while KnaMap_PropertyKey_959f_const_iterator::op_ne(&raw const rhs_it, &raw const rhs_end)
                    && (*KnaMap_PropertyKey_959f_const_iterator::op_arrow(&raw const rhs_it)).first.op_lt(*first_k)
                {
                    KnaMap_PropertyKey_959f_const_iterator::op_inc(&raw mut rhs_it);
                }
                if KnaMap_PropertyKey_959f_const_iterator::op_ne(&raw const rhs_it, &raw const rhs_end)
                    && KnaMap_PropertyKey_959f_const_iterator::CurrentLeaf(&raw const rhs_it)
                        == leaf as *const KnaMap_PropertyKey_959f_LeafNode
                    && Self::CanSkipSharedRange_1_0_d2cf(
                        KnaMap_PropertyKey_959f_LeafNode::entries(leaf),
                        KnaMap_PropertyKey_959f_LeafNode::entries(leaf).add(old_count),
                        merge,
                    )
                {
                    KnaMap_PropertyKey_959f_const_iterator::SkipCurrentLeaf(&raw mut rhs_it);
                    new_total_size = new_total_size.wrapping_add(old_count);
                    if tree_detached {
                        Self::AppendOrCoalesceLeaf(this, out_leaves, leaf);
                    }
                    break 'next;
                }
                let write_idx = maglev_KnaMap_PropertyKey_959f_DestructivelyMergeWith_Lambda_ref_NeverKeepLhsOnly_Lambda_567_e37d4::maglev_call_Lambda_LeafNode_ptr_ref_bool_Lambda_ref_const_567_8e5d3(&raw const process_leaf, &raw mut leaf, tree_detached && (*leaf).base.ref_count == 1, &mut maglev_KnaMap_PropertyKey_959f_DestructivelyMergeWith_Lambda_ref_NeverKeepLhsOnly_Lambda_694_0caf7 { ensure_detached: &raw mut ensure_detached, this_: this });
                if write_idx == 0 {
                    maglev_KnaMap_PropertyKey_959f_DestructivelyMergeWith_Lambda_ref_NeverKeepLhsOnly_Lambda_662_e8162::call(&raw const ensure_detached);
                    Self::Release(this, leaf as *mut KnaMap_PropertyKey_959f_TreeNodeBase);
                    break 'next;
                }
                if write_idx < old_count {
                    for i in write_idx..old_count {
                        pair_PropertyKey_809d::dtor(KnaMap_PropertyKey_959f_LeafNode::entries(leaf).add(i));
                    }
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
            Self::clear(this);
            return;
        }
        if Self::IsSharedWith(this, rhs) && Self::maglev_CanSkipSharedRange_1_0_const_iterator_Lambda_const_iterator_const_iterator_Lambda_ref_804_dd15c(Self::begin(this), Self::end(this), merge) {
            return;
        }
        let mut rhs_it = Self::begin(rhs);
        let mut rhs_end = Self::end(rhs);
        let mut eval_entry =
            maglev_KnaMap_PropertyKey_959f_DestructivelyMergeWith_Lambda_ref_NeverKeepLhsOnly_Lambda_551_2f6ed {
                merge,
            };
        let process_leaf =
            maglev_KnaMap_PropertyKey_959f_DestructivelyMergeWith_Lambda_ref_NeverKeepLhsOnly_Lambda_567_01b22 {
                rhs_it: &raw mut rhs_it,
                rhs_end: &raw mut rhs_end,
                eval_entry: &raw mut eval_entry,
                keep_lhs_only,
            };
        if (*(*this).root_).is_leaf {
            let mut leaf = (*this).root_ as *mut KnaMap_PropertyKey_959f_LeafNode;
            let old_count = (*leaf).base.num_keys as usize;
            let write_idx = maglev_KnaMap_PropertyKey_959f_DestructivelyMergeWith_Lambda_ref_NeverKeepLhsOnly_Lambda_567_01b22::maglev_call_Lambda_LeafNode_ptr_ref_bool_Lambda_ref_const_567_d1179(&raw const process_leaf, &raw mut leaf, (*leaf).base.ref_count == 1, &mut maglev_KnaMap_PropertyKey_959f_DestructivelyMergeWith_Lambda_ref_NeverKeepLhsOnly_Lambda_638_85217 { this_: this });
            if write_idx == old_count {
                return;
            }
            if write_idx == 0 {
                Self::Release(this, (*this).root_);
                (*this).root_ = std::ptr::null_mut::<KnaMap_PropertyKey_959f_TreeNodeBase>();
                (*this).size_ = 0;
                return;
            }
            for i in write_idx..old_count {
                pair_PropertyKey_809d::dtor(KnaMap_PropertyKey_959f_LeafNode::entries(leaf).add(i));
            }
            (*leaf).base.num_keys = write_idx as u16;
            (*this).size_ = write_idx as u32;
            return;
        }
        rt::local!(old_leaves, base_SmallVector_LeafNode_ptr_64_7b5b8);
        base_SmallVector_LeafNode_ptr_64_7b5b8::ctor(old_leaves);
        let _old_leaves = rt::guard(old_leaves);
        Self::CollectLeaves((*this).root_, old_leaves);
        rt::local!(out_leaves, base_SmallVector_LeafNode_ptr_64_7b5b8);
        base_SmallVector_LeafNode_ptr_64_7b5b8::ctor(out_leaves);
        let _out_leaves = rt::guard(out_leaves);
        let mut tree_detached: bool = false;
        let mut leaf_idx: usize = 0;
        let mut ensure_detached =
            maglev_KnaMap_PropertyKey_959f_DestructivelyMergeWith_Lambda_ref_NeverKeepLhsOnly_Lambda_662_2b440 {
                tree_detached: &raw mut tree_detached,
                old_leaves,
                this_: this,
                out_leaves,
                leaf_idx: &raw mut leaf_idx,
            };
        let mut new_total_size: usize = 0;
        while leaf_idx < base_SmallVector_LeafNode_ptr_64_7b5b8::size(old_leaves) {
            'next: {
                let mut leaf = *base_SmallVector_LeafNode_ptr_64_7b5b8::op_index(old_leaves, leaf_idx);
                let old_count = (*leaf).base.num_keys as usize;
                let first_k: *const PropertyKey = KnaMap_PropertyKey_959f_LeafNode::key(leaf, 0);
                while KnaMap_PropertyKey_959f_const_iterator::op_ne(&raw const rhs_it, &raw const rhs_end)
                    && (*KnaMap_PropertyKey_959f_const_iterator::op_arrow(&raw const rhs_it)).first.op_lt(*first_k)
                {
                    KnaMap_PropertyKey_959f_const_iterator::op_inc(&raw mut rhs_it);
                }
                if KnaMap_PropertyKey_959f_const_iterator::op_ne(&raw const rhs_it, &raw const rhs_end)
                    && KnaMap_PropertyKey_959f_const_iterator::CurrentLeaf(&raw const rhs_it)
                        == leaf as *const KnaMap_PropertyKey_959f_LeafNode
                    && Self::CanSkipSharedRange_1_0_681c(
                        KnaMap_PropertyKey_959f_LeafNode::entries(leaf),
                        KnaMap_PropertyKey_959f_LeafNode::entries(leaf).add(old_count),
                        merge,
                    )
                {
                    KnaMap_PropertyKey_959f_const_iterator::SkipCurrentLeaf(&raw mut rhs_it);
                    new_total_size = new_total_size.wrapping_add(old_count);
                    if tree_detached {
                        Self::AppendOrCoalesceLeaf(this, out_leaves, leaf);
                    }
                    break 'next;
                }
                let write_idx = maglev_KnaMap_PropertyKey_959f_DestructivelyMergeWith_Lambda_ref_NeverKeepLhsOnly_Lambda_567_01b22::maglev_call_Lambda_LeafNode_ptr_ref_bool_Lambda_ref_const_567_16a73(&raw const process_leaf, &raw mut leaf, tree_detached && (*leaf).base.ref_count == 1, &mut maglev_KnaMap_PropertyKey_959f_DestructivelyMergeWith_Lambda_ref_NeverKeepLhsOnly_Lambda_694_11bf5 { ensure_detached: &raw mut ensure_detached, this_: this });
                if write_idx == 0 {
                    maglev_KnaMap_PropertyKey_959f_DestructivelyMergeWith_Lambda_ref_NeverKeepLhsOnly_Lambda_662_2b440::call(&raw const ensure_detached);
                    Self::Release(this, leaf as *mut KnaMap_PropertyKey_959f_TreeNodeBase);
                    break 'next;
                }
                if write_idx < old_count {
                    for i in write_idx..old_count {
                        pair_PropertyKey_809d::dtor(KnaMap_PropertyKey_959f_LeafNode::entries(leaf).add(i));
                    }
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
                &mut KnaMap_PropertyKey_959f_DestructivelyMergeWith_Lambda_ref_Lambda_ref_Lambda_537 { keep_lhs_only },
            );
            return;
        }
        if Self::IsSharedWith(this, rhs)
            && Self::CanSkipSharedRange_0_0_const_iterator_Lambda(Self::begin(this), Self::end(this), merge)
        {
            return;
        }
        let mut rhs_it = Self::begin(rhs);
        let mut rhs_end = Self::end(rhs);
        let mut eval_entry = KnaMap_PropertyKey_959f_DestructivelyMergeWith_Lambda_ref_Lambda_ref_Lambda_551 { merge };
        let process_leaf = KnaMap_PropertyKey_959f_DestructivelyMergeWith_Lambda_ref_Lambda_ref_Lambda_567 {
            rhs_it: &raw mut rhs_it,
            rhs_end: &raw mut rhs_end,
            eval_entry: &raw mut eval_entry,
            keep_lhs_only,
        };
        if (*(*this).root_).is_leaf {
            let mut leaf = (*this).root_ as *mut KnaMap_PropertyKey_959f_LeafNode;
            let old_count = (*leaf).base.num_keys as usize;
            let write_idx = KnaMap_PropertyKey_959f_DestructivelyMergeWith_Lambda_ref_Lambda_ref_Lambda_567::maglev_call_Lambda_LeafNode_ptr_ref_bool_Lambda_ref_const_567_04295(&raw const process_leaf, &raw mut leaf, (*leaf).base.ref_count == 1, &mut KnaMap_PropertyKey_959f_DestructivelyMergeWith_Lambda_ref_Lambda_ref_Lambda_638 { this_: this });
            if write_idx == old_count {
                return;
            }
            if write_idx == 0 {
                Self::Release(this, (*this).root_);
                (*this).root_ = std::ptr::null_mut::<KnaMap_PropertyKey_959f_TreeNodeBase>();
                (*this).size_ = 0;
                return;
            }
            for i in write_idx..old_count {
                pair_PropertyKey_809d::dtor(KnaMap_PropertyKey_959f_LeafNode::entries(leaf).add(i));
            }
            (*leaf).base.num_keys = write_idx as u16;
            (*this).size_ = write_idx as u32;
            return;
        }
        rt::local!(old_leaves, base_SmallVector_LeafNode_ptr_64_7b5b8);
        base_SmallVector_LeafNode_ptr_64_7b5b8::ctor(old_leaves);
        let _old_leaves = rt::guard(old_leaves);
        Self::CollectLeaves((*this).root_, old_leaves);
        rt::local!(out_leaves, base_SmallVector_LeafNode_ptr_64_7b5b8);
        base_SmallVector_LeafNode_ptr_64_7b5b8::ctor(out_leaves);
        let _out_leaves = rt::guard(out_leaves);
        let mut tree_detached: bool = false;
        let mut leaf_idx: usize = 0;
        let mut ensure_detached = KnaMap_PropertyKey_959f_DestructivelyMergeWith_Lambda_ref_Lambda_ref_Lambda_662 {
            tree_detached: &raw mut tree_detached,
            old_leaves,
            this_: this,
            out_leaves,
            leaf_idx: &raw mut leaf_idx,
        };
        let mut new_total_size: usize = 0;
        while leaf_idx < base_SmallVector_LeafNode_ptr_64_7b5b8::size(old_leaves) {
            'next: {
                let mut leaf = *base_SmallVector_LeafNode_ptr_64_7b5b8::op_index(old_leaves, leaf_idx);
                let old_count = (*leaf).base.num_keys as usize;
                let first_k: *const PropertyKey = KnaMap_PropertyKey_959f_LeafNode::key(leaf, 0);
                while KnaMap_PropertyKey_959f_const_iterator::op_ne(&raw const rhs_it, &raw const rhs_end)
                    && (*KnaMap_PropertyKey_959f_const_iterator::op_arrow(&raw const rhs_it)).first.op_lt(*first_k)
                {
                    KnaMap_PropertyKey_959f_const_iterator::op_inc(&raw mut rhs_it);
                }
                if KnaMap_PropertyKey_959f_const_iterator::op_ne(&raw const rhs_it, &raw const rhs_end)
                    && KnaMap_PropertyKey_959f_const_iterator::CurrentLeaf(&raw const rhs_it)
                        == leaf as *const KnaMap_PropertyKey_959f_LeafNode
                    && Self::CanSkipSharedRange_0_0_7111(
                        KnaMap_PropertyKey_959f_LeafNode::entries(leaf),
                        KnaMap_PropertyKey_959f_LeafNode::entries(leaf).add(old_count),
                        merge,
                    )
                {
                    KnaMap_PropertyKey_959f_const_iterator::SkipCurrentLeaf(&raw mut rhs_it);
                    new_total_size = new_total_size.wrapping_add(old_count);
                    if tree_detached {
                        Self::AppendOrCoalesceLeaf(this, out_leaves, leaf);
                    }
                    break 'next;
                }
                let write_idx = KnaMap_PropertyKey_959f_DestructivelyMergeWith_Lambda_ref_Lambda_ref_Lambda_567::maglev_call_Lambda_LeafNode_ptr_ref_bool_Lambda_ref_const_567_42f54(&raw const process_leaf, &raw mut leaf, tree_detached && (*leaf).base.ref_count == 1, &mut KnaMap_PropertyKey_959f_DestructivelyMergeWith_Lambda_ref_Lambda_ref_Lambda_694 { ensure_detached: &raw mut ensure_detached, this_: this });
                if write_idx == 0 {
                    KnaMap_PropertyKey_959f_DestructivelyMergeWith_Lambda_ref_Lambda_ref_Lambda_662::call(
                        &raw const ensure_detached,
                    );
                    Self::Release(this, leaf as *mut KnaMap_PropertyKey_959f_TreeNodeBase);
                    break 'next;
                }
                if write_idx < old_count {
                    for i in write_idx..old_count {
                        pair_PropertyKey_809d::dtor(KnaMap_PropertyKey_959f_LeafNode::entries(leaf).add(i));
                    }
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
}

impl KnaMap_ValueNode_ptr_NodeInfo {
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
        let mut eval_entry =
            KnaMap_ValueNode_ptr_NodeInfo_DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_Lambda_551 { merge };
        let process_leaf = KnaMap_ValueNode_ptr_NodeInfo_DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_Lambda_567 {
            rhs_it: &raw mut rhs_it,
            rhs_end: &raw mut rhs_end,
            eval_entry: &raw mut eval_entry,
            keep_lhs_only,
        };
        if (*(*this).root_).is_leaf {
            let mut leaf = (*this).root_ as *mut KnaMap_ValueNode_ptr_NodeInfo_LeafNode;
            let old_count = (*leaf).base.num_keys as usize;
            let write_idx = KnaMap_ValueNode_ptr_NodeInfo_DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_Lambda_567::maglev_call_Lambda_LeafNode_ptr_ref_bool_Lambda_ref_const_567_c0d20(&raw const process_leaf, &raw mut leaf, (*leaf).base.ref_count == 1, &mut KnaMap_ValueNode_ptr_NodeInfo_DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_Lambda_638 { this_: this });
            if write_idx == old_count {
                return;
            }
            if write_idx == 0 {
                Self::Release(this, (*this).root_);
                (*this).root_ = std::ptr::null_mut::<KnaMap_ValueNode_ptr_NodeInfo_TreeNodeBase>();
                (*this).size_ = 0;
                return;
            }
            (*leaf).base.num_keys = write_idx as u16;
            (*this).size_ = write_idx as u32;
            return;
        }
        rt::local!(old_leaves, base_SmallVector_LeafNode_ptr_64_f7774);
        base_SmallVector_LeafNode_ptr_64_f7774::ctor(old_leaves);
        let _old_leaves = rt::guard(old_leaves);
        Self::CollectLeaves((*this).root_, old_leaves);
        rt::local!(out_leaves, base_SmallVector_LeafNode_ptr_64_f7774);
        base_SmallVector_LeafNode_ptr_64_f7774::ctor(out_leaves);
        let _out_leaves = rt::guard(out_leaves);
        let mut tree_detached: bool = false;
        let mut leaf_idx: usize = 0;
        let mut ensure_detached =
            KnaMap_ValueNode_ptr_NodeInfo_DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_Lambda_662 {
                tree_detached: &raw mut tree_detached,
                old_leaves,
                this_: this,
                out_leaves,
                leaf_idx: &raw mut leaf_idx,
            };
        let mut new_total_size: usize = 0;
        while leaf_idx < base_SmallVector_LeafNode_ptr_64_f7774::size(old_leaves) {
            'next: {
                let mut leaf = *base_SmallVector_LeafNode_ptr_64_f7774::op_index(old_leaves, leaf_idx);
                let old_count = (*leaf).base.num_keys as usize;
                let first_k: *const *mut ValueNode = KnaMap_ValueNode_ptr_NodeInfo_LeafNode::key(leaf, 0);
                while KnaMap_ValueNode_ptr_NodeInfo_const_iterator::op_ne(&raw const rhs_it, &raw const rhs_end)
                    && (*KnaMap_ValueNode_ptr_NodeInfo_const_iterator::op_arrow(&raw const rhs_it)).first < *first_k
                {
                    KnaMap_ValueNode_ptr_NodeInfo_const_iterator::op_inc(&raw mut rhs_it);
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
                    KnaMap_ValueNode_ptr_NodeInfo_const_iterator::SkipCurrentLeaf(&raw mut rhs_it);
                    new_total_size = new_total_size.wrapping_add(old_count);
                    if tree_detached {
                        Self::AppendOrCoalesceLeaf(this, out_leaves, leaf);
                    }
                    break 'next;
                }
                let write_idx = KnaMap_ValueNode_ptr_NodeInfo_DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_Lambda_567::maglev_call_Lambda_LeafNode_ptr_ref_bool_Lambda_ref_const_567_55db6(&raw const process_leaf, &raw mut leaf, tree_detached && (*leaf).base.ref_count == 1, &mut KnaMap_ValueNode_ptr_NodeInfo_DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_Lambda_694 { ensure_detached: &raw mut ensure_detached, this_: this });
                if write_idx == 0 {
                    KnaMap_ValueNode_ptr_NodeInfo_DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_Lambda_662::call(
                        &raw const ensure_detached,
                    );
                    Self::Release(this, leaf as *mut KnaMap_ValueNode_ptr_NodeInfo_TreeNodeBase);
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
}

impl KnaMap_ValueNode_ptr_ValueNode_ptr {
    #[inline]
    pub unsafe fn DestructivelyMergeWith_Lambda_NeverKeepLhsOnly(
        this: *mut Self,
        rhs: *const Self,
        merge: *mut KnownNodeAspects_MergeForLoop_Lambda_call_Lambda_353,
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
        let mut eval_entry =
            KnaMap_ValueNode_ptr_ValueNode_ptr_DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_Lambda_551 { merge };
        let process_leaf =
            KnaMap_ValueNode_ptr_ValueNode_ptr_DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_Lambda_567 {
                rhs_it: &raw mut rhs_it,
                rhs_end: &raw mut rhs_end,
                eval_entry: &raw mut eval_entry,
                keep_lhs_only,
            };
        if (*(*this).root_).is_leaf {
            let mut leaf = (*this).root_ as *mut KnaMap_ValueNode_ptr_ValueNode_ptr_LeafNode;
            let old_count = (*leaf).base.num_keys as usize;
            let write_idx = KnaMap_ValueNode_ptr_ValueNode_ptr_DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_Lambda_567::maglev_call_Lambda_LeafNode_ptr_ref_bool_Lambda_ref_const_567_dfe7f(&raw const process_leaf, &raw mut leaf, (*leaf).base.ref_count == 1, &mut KnaMap_ValueNode_ptr_ValueNode_ptr_DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_Lambda_638 { this_: this });
            if write_idx == old_count {
                return;
            }
            if write_idx == 0 {
                Self::Release(this, (*this).root_);
                (*this).root_ = std::ptr::null_mut::<KnaMap_ValueNode_ptr_ValueNode_ptr_TreeNodeBase>();
                (*this).size_ = 0;
                return;
            }
            (*leaf).base.num_keys = write_idx as u16;
            (*this).size_ = write_idx as u32;
            return;
        }
        rt::local!(old_leaves, base_SmallVector_LeafNode_ptr_64_c9620);
        base_SmallVector_LeafNode_ptr_64_c9620::ctor(old_leaves);
        let _old_leaves = rt::guard(old_leaves);
        Self::CollectLeaves((*this).root_, old_leaves);
        rt::local!(out_leaves, base_SmallVector_LeafNode_ptr_64_c9620);
        base_SmallVector_LeafNode_ptr_64_c9620::ctor(out_leaves);
        let _out_leaves = rt::guard(out_leaves);
        let mut tree_detached: bool = false;
        let mut leaf_idx: usize = 0;
        let mut ensure_detached =
            KnaMap_ValueNode_ptr_ValueNode_ptr_DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_Lambda_662 {
                tree_detached: &raw mut tree_detached,
                old_leaves,
                this_: this,
                out_leaves,
                leaf_idx: &raw mut leaf_idx,
            };
        let mut new_total_size: usize = 0;
        while leaf_idx < base_SmallVector_LeafNode_ptr_64_c9620::size(old_leaves) {
            'next: {
                let mut leaf = *base_SmallVector_LeafNode_ptr_64_c9620::op_index(old_leaves, leaf_idx);
                let old_count = (*leaf).base.num_keys as usize;
                let first_k: *const *mut ValueNode = KnaMap_ValueNode_ptr_ValueNode_ptr_LeafNode::key(leaf, 0);
                while KnaMap_ValueNode_ptr_ValueNode_ptr_const_iterator::op_ne(&raw const rhs_it, &raw const rhs_end)
                    && (*KnaMap_ValueNode_ptr_ValueNode_ptr_const_iterator::op_arrow(&raw const rhs_it)).first
                        < *first_k
                {
                    KnaMap_ValueNode_ptr_ValueNode_ptr_const_iterator::op_inc(&raw mut rhs_it);
                }
                if KnaMap_ValueNode_ptr_ValueNode_ptr_const_iterator::op_ne(&raw const rhs_it, &raw const rhs_end)
                    && KnaMap_ValueNode_ptr_ValueNode_ptr_const_iterator::CurrentLeaf(&raw const rhs_it)
                        == leaf as *const KnaMap_ValueNode_ptr_ValueNode_ptr_LeafNode
                    && Self::CanSkipSharedRange_1_0_da09(
                        KnaMap_ValueNode_ptr_ValueNode_ptr_LeafNode::entries(leaf),
                        KnaMap_ValueNode_ptr_ValueNode_ptr_LeafNode::entries(leaf).add(old_count),
                        merge,
                    )
                {
                    KnaMap_ValueNode_ptr_ValueNode_ptr_const_iterator::SkipCurrentLeaf(&raw mut rhs_it);
                    new_total_size = new_total_size.wrapping_add(old_count);
                    if tree_detached {
                        Self::AppendOrCoalesceLeaf(this, out_leaves, leaf);
                    }
                    break 'next;
                }
                let write_idx = KnaMap_ValueNode_ptr_ValueNode_ptr_DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_Lambda_567::maglev_call_Lambda_LeafNode_ptr_ref_bool_Lambda_ref_const_567_3f89f(&raw const process_leaf, &raw mut leaf, tree_detached && (*leaf).base.ref_count == 1, &mut KnaMap_ValueNode_ptr_ValueNode_ptr_DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_Lambda_694 { ensure_detached: &raw mut ensure_detached, this_: this });
                if write_idx == 0 {
                    KnaMap_ValueNode_ptr_ValueNode_ptr_DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_Lambda_662::call(
                        &raw const ensure_detached,
                    );
                    Self::Release(this, leaf as *mut KnaMap_ValueNode_ptr_ValueNode_ptr_TreeNodeBase);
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
    pub unsafe fn DestructivelyMergeWith_Lambda_ref_Lambda_ref(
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
                },
            );
            return;
        }
        if Self::IsSharedWith(this, rhs)
            && Self::CanSkipSharedRange_0_0_const_iterator_Lambda(Self::begin(this), Self::end(this), merge)
        {
            return;
        }
        let mut rhs_it = Self::begin(rhs);
        let mut rhs_end = Self::end(rhs);
        let mut eval_entry =
            KnaMap_ValueNode_ptr_ValueNode_ptr_DestructivelyMergeWith_Lambda_ref_Lambda_ref_Lambda_551 { merge };
        let process_leaf = KnaMap_ValueNode_ptr_ValueNode_ptr_DestructivelyMergeWith_Lambda_ref_Lambda_ref_Lambda_567 {
            rhs_it: &raw mut rhs_it,
            rhs_end: &raw mut rhs_end,
            eval_entry: &raw mut eval_entry,
            keep_lhs_only,
        };
        if (*(*this).root_).is_leaf {
            let mut leaf = (*this).root_ as *mut KnaMap_ValueNode_ptr_ValueNode_ptr_LeafNode;
            let old_count = (*leaf).base.num_keys as usize;
            let write_idx = KnaMap_ValueNode_ptr_ValueNode_ptr_DestructivelyMergeWith_Lambda_ref_Lambda_ref_Lambda_567::maglev_call_Lambda_LeafNode_ptr_ref_bool_Lambda_ref_const_567_05664(&raw const process_leaf, &raw mut leaf, (*leaf).base.ref_count == 1, &mut KnaMap_ValueNode_ptr_ValueNode_ptr_DestructivelyMergeWith_Lambda_ref_Lambda_ref_Lambda_638 { this_: this });
            if write_idx == old_count {
                return;
            }
            if write_idx == 0 {
                Self::Release(this, (*this).root_);
                (*this).root_ = std::ptr::null_mut::<KnaMap_ValueNode_ptr_ValueNode_ptr_TreeNodeBase>();
                (*this).size_ = 0;
                return;
            }
            (*leaf).base.num_keys = write_idx as u16;
            (*this).size_ = write_idx as u32;
            return;
        }
        rt::local!(old_leaves, base_SmallVector_LeafNode_ptr_64_c9620);
        base_SmallVector_LeafNode_ptr_64_c9620::ctor(old_leaves);
        let _old_leaves = rt::guard(old_leaves);
        Self::CollectLeaves((*this).root_, old_leaves);
        rt::local!(out_leaves, base_SmallVector_LeafNode_ptr_64_c9620);
        base_SmallVector_LeafNode_ptr_64_c9620::ctor(out_leaves);
        let _out_leaves = rt::guard(out_leaves);
        let mut tree_detached: bool = false;
        let mut leaf_idx: usize = 0;
        let mut ensure_detached =
            KnaMap_ValueNode_ptr_ValueNode_ptr_DestructivelyMergeWith_Lambda_ref_Lambda_ref_Lambda_662 {
                tree_detached: &raw mut tree_detached,
                old_leaves,
                this_: this,
                out_leaves,
                leaf_idx: &raw mut leaf_idx,
            };
        let mut new_total_size: usize = 0;
        while leaf_idx < base_SmallVector_LeafNode_ptr_64_c9620::size(old_leaves) {
            'next: {
                let mut leaf = *base_SmallVector_LeafNode_ptr_64_c9620::op_index(old_leaves, leaf_idx);
                let old_count = (*leaf).base.num_keys as usize;
                let first_k: *const *mut ValueNode = KnaMap_ValueNode_ptr_ValueNode_ptr_LeafNode::key(leaf, 0);
                while KnaMap_ValueNode_ptr_ValueNode_ptr_const_iterator::op_ne(&raw const rhs_it, &raw const rhs_end)
                    && (*KnaMap_ValueNode_ptr_ValueNode_ptr_const_iterator::op_arrow(&raw const rhs_it)).first
                        < *first_k
                {
                    KnaMap_ValueNode_ptr_ValueNode_ptr_const_iterator::op_inc(&raw mut rhs_it);
                }
                if KnaMap_ValueNode_ptr_ValueNode_ptr_const_iterator::op_ne(&raw const rhs_it, &raw const rhs_end)
                    && KnaMap_ValueNode_ptr_ValueNode_ptr_const_iterator::CurrentLeaf(&raw const rhs_it)
                        == leaf as *const KnaMap_ValueNode_ptr_ValueNode_ptr_LeafNode
                    && Self::CanSkipSharedRange_0_0_2127(
                        KnaMap_ValueNode_ptr_ValueNode_ptr_LeafNode::entries(leaf),
                        KnaMap_ValueNode_ptr_ValueNode_ptr_LeafNode::entries(leaf).add(old_count),
                        merge,
                    )
                {
                    KnaMap_ValueNode_ptr_ValueNode_ptr_const_iterator::SkipCurrentLeaf(&raw mut rhs_it);
                    new_total_size = new_total_size.wrapping_add(old_count);
                    if tree_detached {
                        Self::AppendOrCoalesceLeaf(this, out_leaves, leaf);
                    }
                    break 'next;
                }
                let write_idx = KnaMap_ValueNode_ptr_ValueNode_ptr_DestructivelyMergeWith_Lambda_ref_Lambda_ref_Lambda_567::maglev_call_Lambda_LeafNode_ptr_ref_bool_Lambda_ref_const_567_ed067(&raw const process_leaf, &raw mut leaf, tree_detached && (*leaf).base.ref_count == 1, &mut KnaMap_ValueNode_ptr_ValueNode_ptr_DestructivelyMergeWith_Lambda_ref_Lambda_ref_Lambda_694 { ensure_detached: &raw mut ensure_detached, this_: this });
                if write_idx == 0 {
                    KnaMap_ValueNode_ptr_ValueNode_ptr_DestructivelyMergeWith_Lambda_ref_Lambda_ref_Lambda_662::call(
                        &raw const ensure_detached,
                    );
                    Self::Release(this, leaf as *mut KnaMap_ValueNode_ptr_ValueNode_ptr_TreeNodeBase);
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
            Self::clear(this);
            return;
        }
        if Self::IsSharedWith(this, rhs)
            && Self::CanSkipSharedRange_1_1_c002(Self::begin(this), Self::end(this), *merge)
        {
            return;
        }
        let mut rhs_it = Self::begin(rhs);
        let mut rhs_end = Self::end(rhs);
        let mut eval_entry =
            KnaMap_ValueNode_ptr_ValueNode_ptr_DestructivelyMergeWith_DefaultMergeFunc_a509_Lambda_551 { merge };
        let process_leaf = KnaMap_ValueNode_ptr_ValueNode_ptr_DestructivelyMergeWith_DefaultMergeFunc_a509_Lambda_567 {
            rhs_it: &raw mut rhs_it,
            rhs_end: &raw mut rhs_end,
            eval_entry: &raw mut eval_entry,
            keep_lhs_only,
        };
        if (*(*this).root_).is_leaf {
            let mut leaf = (*this).root_ as *mut KnaMap_ValueNode_ptr_ValueNode_ptr_LeafNode;
            let old_count = (*leaf).base.num_keys as usize;
            let write_idx = KnaMap_ValueNode_ptr_ValueNode_ptr_DestructivelyMergeWith_DefaultMergeFunc_a509_Lambda_567::maglev_call_Lambda_LeafNode_ptr_ref_bool_Lambda_ref_const_567_9deff(&raw const process_leaf, &raw mut leaf, (*leaf).base.ref_count == 1, &mut KnaMap_ValueNode_ptr_ValueNode_ptr_DestructivelyMergeWith_DefaultMergeFunc_a509_Lambda_638 { this_: this });
            if write_idx == old_count {
                return;
            }
            if write_idx == 0 {
                Self::Release(this, (*this).root_);
                (*this).root_ = std::ptr::null_mut::<KnaMap_ValueNode_ptr_ValueNode_ptr_TreeNodeBase>();
                (*this).size_ = 0;
                return;
            }
            (*leaf).base.num_keys = write_idx as u16;
            (*this).size_ = write_idx as u32;
            return;
        }
        rt::local!(old_leaves, base_SmallVector_LeafNode_ptr_64_c9620);
        base_SmallVector_LeafNode_ptr_64_c9620::ctor(old_leaves);
        let _old_leaves = rt::guard(old_leaves);
        Self::CollectLeaves((*this).root_, old_leaves);
        rt::local!(out_leaves, base_SmallVector_LeafNode_ptr_64_c9620);
        base_SmallVector_LeafNode_ptr_64_c9620::ctor(out_leaves);
        let _out_leaves = rt::guard(out_leaves);
        let mut tree_detached: bool = false;
        let mut leaf_idx: usize = 0;
        let mut ensure_detached =
            KnaMap_ValueNode_ptr_ValueNode_ptr_DestructivelyMergeWith_DefaultMergeFunc_a509_Lambda_662 {
                tree_detached: &raw mut tree_detached,
                old_leaves,
                this_: this,
                out_leaves,
                leaf_idx: &raw mut leaf_idx,
            };
        let mut new_total_size: usize = 0;
        while leaf_idx < base_SmallVector_LeafNode_ptr_64_c9620::size(old_leaves) {
            'next: {
                let mut leaf = *base_SmallVector_LeafNode_ptr_64_c9620::op_index(old_leaves, leaf_idx);
                let old_count = (*leaf).base.num_keys as usize;
                let first_k: *const *mut ValueNode = KnaMap_ValueNode_ptr_ValueNode_ptr_LeafNode::key(leaf, 0);
                while KnaMap_ValueNode_ptr_ValueNode_ptr_const_iterator::op_ne(&raw const rhs_it, &raw const rhs_end)
                    && (*KnaMap_ValueNode_ptr_ValueNode_ptr_const_iterator::op_arrow(&raw const rhs_it)).first
                        < *first_k
                {
                    KnaMap_ValueNode_ptr_ValueNode_ptr_const_iterator::op_inc(&raw mut rhs_it);
                }
                if KnaMap_ValueNode_ptr_ValueNode_ptr_const_iterator::op_ne(&raw const rhs_it, &raw const rhs_end)
                    && KnaMap_ValueNode_ptr_ValueNode_ptr_const_iterator::CurrentLeaf(&raw const rhs_it)
                        == leaf as *const KnaMap_ValueNode_ptr_ValueNode_ptr_LeafNode
                    && Self::CanSkipSharedRange_1_1_44a9(
                        KnaMap_ValueNode_ptr_ValueNode_ptr_LeafNode::entries(leaf),
                        KnaMap_ValueNode_ptr_ValueNode_ptr_LeafNode::entries(leaf).add(old_count),
                        *merge,
                    )
                {
                    KnaMap_ValueNode_ptr_ValueNode_ptr_const_iterator::SkipCurrentLeaf(&raw mut rhs_it);
                    new_total_size = new_total_size.wrapping_add(old_count);
                    if tree_detached {
                        Self::AppendOrCoalesceLeaf(this, out_leaves, leaf);
                    }
                    break 'next;
                }
                let write_idx = KnaMap_ValueNode_ptr_ValueNode_ptr_DestructivelyMergeWith_DefaultMergeFunc_a509_Lambda_567::maglev_call_Lambda_LeafNode_ptr_ref_bool_Lambda_ref_const_567_f265c(&raw const process_leaf, &raw mut leaf, tree_detached && (*leaf).base.ref_count == 1, &mut KnaMap_ValueNode_ptr_ValueNode_ptr_DestructivelyMergeWith_DefaultMergeFunc_a509_Lambda_694 { ensure_detached: &raw mut ensure_detached, this_: this });
                if write_idx == 0 {
                    KnaMap_ValueNode_ptr_ValueNode_ptr_DestructivelyMergeWith_DefaultMergeFunc_a509_Lambda_662::call(
                        &raw const ensure_detached,
                    );
                    Self::Release(this, leaf as *mut KnaMap_ValueNode_ptr_ValueNode_ptr_TreeNodeBase);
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
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct KnaMap_ValueNode_ptr_ValueNode_ptr_DestructivelyMergeWith_Lambda_ref_Lambda_ref_Lambda_537 {
    pub keep_lhs_only: *mut KnownNodeAspects_MergeForLoop_Lambda_371,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct KnaMap_PropertyKey_959f_DestructivelyMergeWith_Lambda_ref_Lambda_ref_Lambda_537 {
    pub keep_lhs_only: *mut KnownNodeAspects_MergeForLoop_Lambda_387,
}

impl KnaMap_PropertyKey_959f_DestructivelyMergeWith_Lambda_ref_Lambda_ref_Lambda_537 {
    #[inline]
    pub unsafe fn call(this: *const Self, k: PropertyKey, v: *mut KnaMap_ValueNode_ptr_ValueNode_ptr) -> bool {
        !KnownNodeAspects_MergeForLoop_Lambda_387::call((*this).keep_lhs_only, k, v)
    }
}

impl KnaMap_ValueNode_ptr_ValueNode_ptr_DestructivelyMergeWith_Lambda_ref_Lambda_ref_Lambda_537 {
    #[inline]
    pub unsafe fn call(this: *const Self, k: *mut ValueNode, v: *mut *mut ValueNode) -> bool {
        !KnownNodeAspects_MergeForLoop_Lambda_371::call((*this).keep_lhs_only, k, v)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct KnaMap_u32_AvailableExpression_DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_Lambda_551 {
    pub merge: *mut KnownNodeAspects_Merge_Lambda_274,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct KnaMap_ValueNode_ptr_ValueNode_ptr_DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_Lambda_551 {
    pub merge: *mut KnownNodeAspects_MergeForLoop_Lambda_call_Lambda_353,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct KnaMap_PropertyKey_959f_DestructivelyMergeWith_Lambda_ref_Lambda_ref_Lambda_551 {
    pub merge: *mut KnownNodeAspects_MergeForLoop_Lambda_381,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct maglev_KnaMap_0f6e_DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_Lambda_551_4839e {
    pub merge: *mut KnownNodeAspects_MergeForLoop_Lambda_431,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct maglev_KnaMap_PropertyKey_959f_DestructivelyMergeWith_Lambda_ref_NeverKeepLhsOnly_Lambda_551_9e007 {
    pub merge: *mut KnownNodeAspects_Merge_Lambda_289,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct maglev_KnaMap_0f6e_DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_Lambda_551_e0f1d {
    pub merge: *mut KnownNodeAspects_MergeForLoop_Lambda_407,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct KnaMap_ValueNode_ptr_ValueNode_ptr_DestructivelyMergeWith_Lambda_ref_Lambda_ref_Lambda_551 {
    pub merge: *mut KnownNodeAspects_MergeForLoop_Lambda_375,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct KnaMap_ValueNode_ptr_ValueNode_ptr_DestructivelyMergeWith_DefaultMergeFunc_a509_Lambda_551 {
    pub merge: *mut DefaultMergeFunc,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct KnaMap_0f6e_DestructivelyMergeWith_DefaultMergeFunc_99da_Lambda_551 {
    pub merge: *mut DefaultMergeFunc,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct KnaMap_58f6_DestructivelyMergeWith_DefaultMergeFunc_882d_Lambda_551 {
    pub merge: *mut DefaultMergeFunc,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct maglev_KnaMap_PropertyKey_959f_DestructivelyMergeWith_Lambda_ref_NeverKeepLhsOnly_Lambda_551_2f6ed {
    pub merge: *mut KnownNodeAspects_MergeForLoop_Lambda_350,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct KnaMap_ValueNode_ptr_NodeInfo_DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_Lambda_551 {
    pub merge: *mut KnownNodeAspects_Merge_Lambda_261,
}

impl KnaMap_58f6_DestructivelyMergeWith_DefaultMergeFunc_882d_Lambda_551 {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        k: *const pair_ValueNode_ptr_ValueNode_ptr,
        lhs_val: *mut *mut ValueNode,
        rhs_val: *mut ValueNode,
    ) -> bool {
        let mut keep_value: bool = (*(*this).merge).call_8b20(k, *lhs_val, rhs_val);
        if !keep_value && !(*lhs_val).is_null() && !rhs_val.is_null() {
            let l = ValueNode::UnwrapIdentities(*lhs_val);
            let r = ValueNode::UnwrapIdentities(rhs_val);
            if l != *lhs_val || r != rhs_val {
                *lhs_val = l;
                keep_value = (*(*this).merge).call_8b20(k, *lhs_val, r);
            }
        }
        keep_value
    }
}

impl maglev_KnaMap_0f6e_DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_Lambda_551_e0f1d {
    #[inline]
    pub unsafe fn call(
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
    pub unsafe fn call(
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

impl KnaMap_0f6e_DestructivelyMergeWith_DefaultMergeFunc_99da_Lambda_551 {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        k: *const tuple_ValueNode_ptr_i32,
        lhs_val: *mut *mut ValueNode,
        rhs_val: *mut ValueNode,
    ) -> bool {
        let mut keep_value: bool = (*(*this).merge).call_0a27(k, *lhs_val, rhs_val);
        if !keep_value && !(*lhs_val).is_null() && !rhs_val.is_null() {
            let l = ValueNode::UnwrapIdentities(*lhs_val);
            let r = ValueNode::UnwrapIdentities(rhs_val);
            if l != *lhs_val || r != rhs_val {
                *lhs_val = l;
                keep_value = (*(*this).merge).call_0a27(k, *lhs_val, r);
            }
        }
        keep_value
    }
}

impl KnaMap_u32_AvailableExpression_DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_Lambda_551 {
    #[inline]
    pub unsafe fn call(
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
    pub unsafe fn call(
        this: *const Self,
        k: PropertyKey,
        lhs_val: *mut KnaMap_ValueNode_ptr_ValueNode_ptr,
        rhs_val: *const KnaMap_ValueNode_ptr_ValueNode_ptr,
    ) -> bool {
        let keep_value = KnownNodeAspects_Merge_Lambda_289::call((*this).merge, k, lhs_val, rhs_val);
        keep_value
    }
}

impl maglev_KnaMap_PropertyKey_959f_DestructivelyMergeWith_Lambda_ref_NeverKeepLhsOnly_Lambda_551_2f6ed {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        k: PropertyKey,
        lhs_val: *mut KnaMap_ValueNode_ptr_ValueNode_ptr,
        rhs_val: *const KnaMap_ValueNode_ptr_ValueNode_ptr,
    ) -> bool {
        let keep_value = KnownNodeAspects_MergeForLoop_Lambda_350::call((*this).merge, k, lhs_val, rhs_val);
        keep_value
    }
}

impl KnaMap_PropertyKey_959f_DestructivelyMergeWith_Lambda_ref_Lambda_ref_Lambda_551 {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        k: PropertyKey,
        lhs_val: *mut KnaMap_ValueNode_ptr_ValueNode_ptr,
        rhs_val: *const KnaMap_ValueNode_ptr_ValueNode_ptr,
    ) -> bool {
        let keep_value = KnownNodeAspects_MergeForLoop_Lambda_381::call((*this).merge, k, lhs_val, rhs_val);
        keep_value
    }
}

impl KnaMap_ValueNode_ptr_NodeInfo_DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_Lambda_551 {
    #[inline]
    pub unsafe fn call(this: *const Self, k: *mut ValueNode, lhs_val: *mut NodeInfo, rhs_val: *const NodeInfo) -> bool {
        let keep_value = KnownNodeAspects_Merge_Lambda_261::call((*this).merge, k, lhs_val, rhs_val);
        keep_value
    }
}

impl KnaMap_ValueNode_ptr_ValueNode_ptr_DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_Lambda_551 {
    #[inline]
    pub unsafe fn call(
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
    pub unsafe fn call(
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

impl KnaMap_ValueNode_ptr_ValueNode_ptr_DestructivelyMergeWith_DefaultMergeFunc_a509_Lambda_551 {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        k: *const *mut ValueNode,
        lhs_val: *mut *mut ValueNode,
        rhs_val: *mut ValueNode,
    ) -> bool {
        let mut keep_value: bool = (*(*this).merge).call_ValueNode_ptr_ValueNode_ptr(k, *lhs_val, rhs_val);
        if !keep_value && !(*lhs_val).is_null() && !rhs_val.is_null() {
            let l = ValueNode::UnwrapIdentities(*lhs_val);
            let r = ValueNode::UnwrapIdentities(rhs_val);
            if l != *lhs_val || r != rhs_val {
                *lhs_val = l;
                keep_value = (*(*this).merge).call_ValueNode_ptr_ValueNode_ptr(k, *lhs_val, r);
            }
        }
        keep_value
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct KnaMap_u32_AvailableExpression_DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_Lambda_567 {
    pub rhs_it: *mut KnaMap_u32_AvailableExpression_const_iterator,
    pub rhs_end: *mut KnaMap_u32_AvailableExpression_const_iterator,
    pub eval_entry: *mut KnaMap_u32_AvailableExpression_DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_Lambda_551,
    pub keep_lhs_only: *mut NeverKeepLhsOnly,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct KnaMap_58f6_DestructivelyMergeWith_DefaultMergeFunc_882d_Lambda_567 {
    pub rhs_it: *mut KnaMap_58f6_const_iterator,
    pub rhs_end: *mut KnaMap_58f6_const_iterator,
    pub eval_entry: *mut KnaMap_58f6_DestructivelyMergeWith_DefaultMergeFunc_882d_Lambda_551,
    pub keep_lhs_only: *mut NeverKeepLhsOnly,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct KnaMap_ValueNode_ptr_ValueNode_ptr_DestructivelyMergeWith_DefaultMergeFunc_a509_Lambda_567 {
    pub rhs_it: *mut KnaMap_ValueNode_ptr_ValueNode_ptr_const_iterator,
    pub rhs_end: *mut KnaMap_ValueNode_ptr_ValueNode_ptr_const_iterator,
    pub eval_entry: *mut KnaMap_ValueNode_ptr_ValueNode_ptr_DestructivelyMergeWith_DefaultMergeFunc_a509_Lambda_551,
    pub keep_lhs_only: *mut NeverKeepLhsOnly,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct KnaMap_ValueNode_ptr_ValueNode_ptr_DestructivelyMergeWith_Lambda_ref_Lambda_ref_Lambda_567 {
    pub rhs_it: *mut KnaMap_ValueNode_ptr_ValueNode_ptr_const_iterator,
    pub rhs_end: *mut KnaMap_ValueNode_ptr_ValueNode_ptr_const_iterator,
    pub eval_entry: *mut KnaMap_ValueNode_ptr_ValueNode_ptr_DestructivelyMergeWith_Lambda_ref_Lambda_ref_Lambda_551,
    pub keep_lhs_only: *mut KnownNodeAspects_MergeForLoop_Lambda_371,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct KnaMap_ValueNode_ptr_ValueNode_ptr_DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_Lambda_567 {
    pub rhs_it: *mut KnaMap_ValueNode_ptr_ValueNode_ptr_const_iterator,
    pub rhs_end: *mut KnaMap_ValueNode_ptr_ValueNode_ptr_const_iterator,
    pub eval_entry: *mut KnaMap_ValueNode_ptr_ValueNode_ptr_DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_Lambda_551,
    pub keep_lhs_only: *mut NeverKeepLhsOnly,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct maglev_KnaMap_PropertyKey_959f_DestructivelyMergeWith_Lambda_ref_NeverKeepLhsOnly_Lambda_567_01b22 {
    pub rhs_it: *mut KnaMap_PropertyKey_959f_const_iterator,
    pub rhs_end: *mut KnaMap_PropertyKey_959f_const_iterator,
    pub eval_entry:
        *mut maglev_KnaMap_PropertyKey_959f_DestructivelyMergeWith_Lambda_ref_NeverKeepLhsOnly_Lambda_551_2f6ed,
    pub keep_lhs_only: *mut NeverKeepLhsOnly,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct KnaMap_PropertyKey_959f_DestructivelyMergeWith_Lambda_ref_Lambda_ref_Lambda_567 {
    pub rhs_it: *mut KnaMap_PropertyKey_959f_const_iterator,
    pub rhs_end: *mut KnaMap_PropertyKey_959f_const_iterator,
    pub eval_entry: *mut KnaMap_PropertyKey_959f_DestructivelyMergeWith_Lambda_ref_Lambda_ref_Lambda_551,
    pub keep_lhs_only: *mut KnownNodeAspects_MergeForLoop_Lambda_387,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct maglev_KnaMap_PropertyKey_959f_DestructivelyMergeWith_Lambda_ref_NeverKeepLhsOnly_Lambda_567_e37d4 {
    pub rhs_it: *mut KnaMap_PropertyKey_959f_const_iterator,
    pub rhs_end: *mut KnaMap_PropertyKey_959f_const_iterator,
    pub eval_entry:
        *mut maglev_KnaMap_PropertyKey_959f_DestructivelyMergeWith_Lambda_ref_NeverKeepLhsOnly_Lambda_551_9e007,
    pub keep_lhs_only: *mut NeverKeepLhsOnly,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct KnaMap_ValueNode_ptr_NodeInfo_DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_Lambda_567 {
    pub rhs_it: *mut KnaMap_ValueNode_ptr_NodeInfo_const_iterator,
    pub rhs_end: *mut KnaMap_ValueNode_ptr_NodeInfo_const_iterator,
    pub eval_entry: *mut KnaMap_ValueNode_ptr_NodeInfo_DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_Lambda_551,
    pub keep_lhs_only: *mut NeverKeepLhsOnly,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct maglev_KnaMap_0f6e_DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_Lambda_567_851b4 {
    pub rhs_it: *mut KnaMap_0f6e_const_iterator,
    pub rhs_end: *mut KnaMap_0f6e_const_iterator,
    pub eval_entry: *mut maglev_KnaMap_0f6e_DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_Lambda_551_4839e,
    pub keep_lhs_only: *mut NeverKeepLhsOnly,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct KnaMap_0f6e_DestructivelyMergeWith_DefaultMergeFunc_99da_Lambda_567 {
    pub rhs_it: *mut KnaMap_0f6e_const_iterator,
    pub rhs_end: *mut KnaMap_0f6e_const_iterator,
    pub eval_entry: *mut KnaMap_0f6e_DestructivelyMergeWith_DefaultMergeFunc_99da_Lambda_551,
    pub keep_lhs_only: *mut NeverKeepLhsOnly,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct maglev_KnaMap_0f6e_DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_Lambda_567_698cd {
    pub rhs_it: *mut KnaMap_0f6e_const_iterator,
    pub rhs_end: *mut KnaMap_0f6e_const_iterator,
    pub eval_entry: *mut maglev_KnaMap_0f6e_DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_Lambda_551_e0f1d,
    pub keep_lhs_only: *mut NeverKeepLhsOnly,
}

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
            let k: *const pair_ValueNode_ptr_ValueNode_ptr = KnaMap_58f6_LeafNode::key(*leaf, i);
            while KnaMap_58f6_const_iterator::op_ne((*this).rhs_it, (*this).rhs_end)
                && __Cr_op_lt_strong_ordering__CmpUnspecifiedParam_a8185(
                    op_cmp_ValueNode_ptr_1701((*KnaMap_58f6_const_iterator::op_arrow((*this).rhs_it)).first, *k),
                    _CmpUnspecifiedParam { _empty: 0 },
                )
            {
                KnaMap_58f6_const_iterator::op_inc((*this).rhs_it);
            }
            let has_rhs: bool = KnaMap_58f6_const_iterator::op_ne((*this).rhs_it, (*this).rhs_end)
                && op_eq_ValueNode_ptr_daa7((*KnaMap_58f6_const_iterator::op_arrow((*this).rhs_it)).first, *k);
            let rhs_val_ptr: *const *mut ValueNode = if has_rhs {
                &raw const (*KnaMap_58f6_const_iterator::op_arrow((*this).rhs_it)).second
            } else {
                std::ptr::null::<*mut ValueNode>()
            };
            if has_rhs {
                KnaMap_58f6_const_iterator::op_inc((*this).rhs_it);
            }
            if !has_rhs {
                continue;
            }
            if !unshared {
                let mut temp_val = *KnaMap_58f6_LeafNode::value(*leaf, i);
                let keep: bool = if has_rhs {
                    KnaMap_58f6_DestructivelyMergeWith_DefaultMergeFunc_882d_Lambda_551::call(
                        (*this).eval_entry,
                        k,
                        &raw mut temp_val,
                        *rhs_val_ptr,
                    )
                } else {
                    (*(*this).keep_lhs_only).call_e953(k, &raw mut temp_val)
                };
                if !keep {
                    continue;
                }
                if write_idx == i && KnaMap_58f6::ValueEquals(temp_val, *KnaMap_58f6_LeafNode::value(*leaf, i)) {
                    write_idx = write_idx.wrapping_add(1);
                    continue;
                }
                KnaMap_58f6_DestructivelyMergeWith_DefaultMergeFunc_882d_Lambda_638::call(unshare_fn, leaf);
                unshared = true;
                if write_idx != i {
                    pair_ValueNode_ptr_ValueNode_ptr::__Cr_op_assign_pair_ValueNode_ptr_ValueNode_ptr_ref_ac1f1(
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
                KnaMap_58f6_DestructivelyMergeWith_DefaultMergeFunc_882d_Lambda_551::call(
                    (*this).eval_entry,
                    k,
                    KnaMap_58f6_LeafNode::value(*leaf, i),
                    *rhs_val_ptr,
                )
            } else {
                (*(*this).keep_lhs_only).call_e953(k, KnaMap_58f6_LeafNode::value(*leaf, i))
            };
            if keep {
                if write_idx != i {
                    __Cr_pair_0767_40767::op_assign(
                        KnaMap_58f6_LeafNode::entries(*leaf).add(write_idx),
                        KnaMap_58f6_LeafNode::entries(*leaf).add(i),
                    );
                }
                write_idx = write_idx.wrapping_add(1);
            }
        }
        if !unshared && write_idx > 0 && write_idx < old_count {
            KnaMap_58f6_DestructivelyMergeWith_DefaultMergeFunc_882d_Lambda_638::call(unshare_fn, leaf);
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
            let k: *const pair_ValueNode_ptr_ValueNode_ptr = KnaMap_58f6_LeafNode::key(*leaf, i);
            while KnaMap_58f6_const_iterator::op_ne((*this).rhs_it, (*this).rhs_end)
                && __Cr_op_lt_strong_ordering__CmpUnspecifiedParam_a8185(
                    op_cmp_ValueNode_ptr_1701((*KnaMap_58f6_const_iterator::op_arrow((*this).rhs_it)).first, *k),
                    _CmpUnspecifiedParam { _empty: 0 },
                )
            {
                KnaMap_58f6_const_iterator::op_inc((*this).rhs_it);
            }
            let has_rhs: bool = KnaMap_58f6_const_iterator::op_ne((*this).rhs_it, (*this).rhs_end)
                && op_eq_ValueNode_ptr_daa7((*KnaMap_58f6_const_iterator::op_arrow((*this).rhs_it)).first, *k);
            let rhs_val_ptr: *const *mut ValueNode = if has_rhs {
                &raw const (*KnaMap_58f6_const_iterator::op_arrow((*this).rhs_it)).second
            } else {
                std::ptr::null::<*mut ValueNode>()
            };
            if has_rhs {
                KnaMap_58f6_const_iterator::op_inc((*this).rhs_it);
            }
            if !has_rhs {
                continue;
            }
            if !unshared {
                let mut temp_val = *KnaMap_58f6_LeafNode::value(*leaf, i);
                let keep: bool = if has_rhs {
                    KnaMap_58f6_DestructivelyMergeWith_DefaultMergeFunc_882d_Lambda_551::call(
                        (*this).eval_entry,
                        k,
                        &raw mut temp_val,
                        *rhs_val_ptr,
                    )
                } else {
                    (*(*this).keep_lhs_only).call_e953(k, &raw mut temp_val)
                };
                if !keep {
                    continue;
                }
                if write_idx == i && KnaMap_58f6::ValueEquals(temp_val, *KnaMap_58f6_LeafNode::value(*leaf, i)) {
                    write_idx = write_idx.wrapping_add(1);
                    continue;
                }
                KnaMap_58f6_DestructivelyMergeWith_DefaultMergeFunc_882d_Lambda_694::call(unshare_fn, leaf);
                unshared = true;
                if write_idx != i {
                    pair_ValueNode_ptr_ValueNode_ptr::__Cr_op_assign_pair_ValueNode_ptr_ValueNode_ptr_ref_ac1f1(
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
                KnaMap_58f6_DestructivelyMergeWith_DefaultMergeFunc_882d_Lambda_551::call(
                    (*this).eval_entry,
                    k,
                    KnaMap_58f6_LeafNode::value(*leaf, i),
                    *rhs_val_ptr,
                )
            } else {
                (*(*this).keep_lhs_only).call_e953(k, KnaMap_58f6_LeafNode::value(*leaf, i))
            };
            if keep {
                if write_idx != i {
                    __Cr_pair_0767_40767::op_assign(
                        KnaMap_58f6_LeafNode::entries(*leaf).add(write_idx),
                        KnaMap_58f6_LeafNode::entries(*leaf).add(i),
                    );
                }
                write_idx = write_idx.wrapping_add(1);
            }
        }
        if !unshared && write_idx > 0 && write_idx < old_count {
            KnaMap_58f6_DestructivelyMergeWith_DefaultMergeFunc_882d_Lambda_694::call(unshare_fn, leaf);
        }
        write_idx
    }
}

impl maglev_KnaMap_0f6e_DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_Lambda_567_698cd {
    #[inline]
    pub unsafe fn maglev_call_Lambda_LeafNode_ptr_ref_bool_Lambda_ref_const_567_55017(
        this: *const Self,
        leaf: *mut *mut KnaMap_0f6e_LeafNode,
        mut unshared: bool,
        unshare_fn: *mut maglev_KnaMap_0f6e_DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_Lambda_638_fc358,
    ) -> usize {
        let old_count = (**leaf).base.num_keys as usize;
        let mut write_idx: usize = 0;
        for i in 0..old_count {
            let k: *const tuple_ValueNode_ptr_i32 = KnaMap_0f6e_LeafNode::key(*leaf, i);
            while KnaMap_0f6e_const_iterator::op_ne((*this).rhs_it, (*this).rhs_end)
                && __Cr_op_lt_strong_ordering__CmpUnspecifiedParam_a8185(
                    op_cmp_ValueNode_ptr_3f89(
                        &raw const (*KnaMap_0f6e_const_iterator::op_arrow((*this).rhs_it)).first,
                        k,
                    ),
                    _CmpUnspecifiedParam { _empty: 0 },
                )
            {
                KnaMap_0f6e_const_iterator::op_inc((*this).rhs_it);
            }
            let has_rhs: bool = KnaMap_0f6e_const_iterator::op_ne((*this).rhs_it, (*this).rhs_end)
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
                KnaMap_0f6e_const_iterator::op_inc((*this).rhs_it);
            }
            if !has_rhs {
                continue;
            }
            if !unshared {
                let mut temp_val = *KnaMap_0f6e_LeafNode::value(*leaf, i);
                let keep: bool = if has_rhs {
                    maglev_KnaMap_0f6e_DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_Lambda_551_e0f1d::call(
                        (*this).eval_entry,
                        k,
                        &raw mut temp_val,
                        rhs_val_ptr,
                    )
                } else {
                    (*(*this).keep_lhs_only).call_65b6(k, &raw mut temp_val)
                };
                if !keep {
                    continue;
                }
                if write_idx == i && KnaMap_0f6e::ValueEquals(temp_val, *KnaMap_0f6e_LeafNode::value(*leaf, i)) {
                    write_idx = write_idx.wrapping_add(1);
                    continue;
                }
                maglev_KnaMap_0f6e_DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_Lambda_638_fc358::call(
                    unshare_fn, leaf,
                );
                unshared = true;
                if write_idx != i {
                    tuple_ValueNode_ptr_i32::__Cr_op_assign_tuple_ValueNode_ptr_i32_ref_6937f(
                        &raw mut (*KnaMap_0f6e_LeafNode::entries(*leaf).add(write_idx)).first,
                        KnaMap_0f6e_LeafNode::key(*leaf, i),
                    );
                }
                *KnaMap_0f6e_LeafNode::value(*leaf, {
                    let v_1 = write_idx;
                    write_idx = v_1.wrapping_add(1);
                    v_1
                }) = temp_val;
                continue;
            }
            let keep: bool = if has_rhs {
                maglev_KnaMap_0f6e_DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_Lambda_551_e0f1d::call(
                    (*this).eval_entry,
                    k,
                    KnaMap_0f6e_LeafNode::value(*leaf, i),
                    rhs_val_ptr,
                )
            } else {
                (*(*this).keep_lhs_only).call_65b6(k, KnaMap_0f6e_LeafNode::value(*leaf, i))
            };
            if keep {
                if write_idx != i {
                    pair_5aab::op_assign(
                        KnaMap_0f6e_LeafNode::entries(*leaf).add(write_idx),
                        KnaMap_0f6e_LeafNode::entries(*leaf).add(i),
                    );
                }
                write_idx = write_idx.wrapping_add(1);
            }
        }
        if !unshared && write_idx > 0 && write_idx < old_count {
            maglev_KnaMap_0f6e_DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_Lambda_638_fc358::call(unshare_fn, leaf);
        }
        write_idx
    }

    #[inline]
    pub unsafe fn maglev_call_Lambda_LeafNode_ptr_ref_bool_Lambda_ref_const_567_ae55c(
        this: *const Self,
        leaf: *mut *mut KnaMap_0f6e_LeafNode,
        mut unshared: bool,
        unshare_fn: *mut maglev_KnaMap_0f6e_DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_Lambda_694_f07af,
    ) -> usize {
        let old_count = (**leaf).base.num_keys as usize;
        let mut write_idx: usize = 0;
        for i in 0..old_count {
            let k: *const tuple_ValueNode_ptr_i32 = KnaMap_0f6e_LeafNode::key(*leaf, i);
            while KnaMap_0f6e_const_iterator::op_ne((*this).rhs_it, (*this).rhs_end)
                && __Cr_op_lt_strong_ordering__CmpUnspecifiedParam_a8185(
                    op_cmp_ValueNode_ptr_3f89(
                        &raw const (*KnaMap_0f6e_const_iterator::op_arrow((*this).rhs_it)).first,
                        k,
                    ),
                    _CmpUnspecifiedParam { _empty: 0 },
                )
            {
                KnaMap_0f6e_const_iterator::op_inc((*this).rhs_it);
            }
            let has_rhs: bool = KnaMap_0f6e_const_iterator::op_ne((*this).rhs_it, (*this).rhs_end)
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
                KnaMap_0f6e_const_iterator::op_inc((*this).rhs_it);
            }
            if !has_rhs {
                continue;
            }
            if !unshared {
                let mut temp_val = *KnaMap_0f6e_LeafNode::value(*leaf, i);
                let keep: bool = if has_rhs {
                    maglev_KnaMap_0f6e_DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_Lambda_551_e0f1d::call(
                        (*this).eval_entry,
                        k,
                        &raw mut temp_val,
                        rhs_val_ptr,
                    )
                } else {
                    (*(*this).keep_lhs_only).call_65b6(k, &raw mut temp_val)
                };
                if !keep {
                    continue;
                }
                if write_idx == i && KnaMap_0f6e::ValueEquals(temp_val, *KnaMap_0f6e_LeafNode::value(*leaf, i)) {
                    write_idx = write_idx.wrapping_add(1);
                    continue;
                }
                maglev_KnaMap_0f6e_DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_Lambda_694_f07af::call(
                    unshare_fn, leaf,
                );
                unshared = true;
                if write_idx != i {
                    tuple_ValueNode_ptr_i32::__Cr_op_assign_tuple_ValueNode_ptr_i32_ref_6937f(
                        &raw mut (*KnaMap_0f6e_LeafNode::entries(*leaf).add(write_idx)).first,
                        KnaMap_0f6e_LeafNode::key(*leaf, i),
                    );
                }
                *KnaMap_0f6e_LeafNode::value(*leaf, {
                    let v_1 = write_idx;
                    write_idx = v_1.wrapping_add(1);
                    v_1
                }) = temp_val;
                continue;
            }
            let keep: bool = if has_rhs {
                maglev_KnaMap_0f6e_DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_Lambda_551_e0f1d::call(
                    (*this).eval_entry,
                    k,
                    KnaMap_0f6e_LeafNode::value(*leaf, i),
                    rhs_val_ptr,
                )
            } else {
                (*(*this).keep_lhs_only).call_65b6(k, KnaMap_0f6e_LeafNode::value(*leaf, i))
            };
            if keep {
                if write_idx != i {
                    pair_5aab::op_assign(
                        KnaMap_0f6e_LeafNode::entries(*leaf).add(write_idx),
                        KnaMap_0f6e_LeafNode::entries(*leaf).add(i),
                    );
                }
                write_idx = write_idx.wrapping_add(1);
            }
        }
        if !unshared && write_idx > 0 && write_idx < old_count {
            maglev_KnaMap_0f6e_DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_Lambda_694_f07af::call(unshare_fn, leaf);
        }
        write_idx
    }
}

impl maglev_KnaMap_0f6e_DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_Lambda_567_851b4 {
    #[inline]
    pub unsafe fn maglev_call_Lambda_LeafNode_ptr_ref_bool_Lambda_ref_const_567_58636(
        this: *const Self,
        leaf: *mut *mut KnaMap_0f6e_LeafNode,
        mut unshared: bool,
        unshare_fn: *mut maglev_KnaMap_0f6e_DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_Lambda_638_32bfe,
    ) -> usize {
        let old_count = (**leaf).base.num_keys as usize;
        let mut write_idx: usize = 0;
        for i in 0..old_count {
            let k: *const tuple_ValueNode_ptr_i32 = KnaMap_0f6e_LeafNode::key(*leaf, i);
            while KnaMap_0f6e_const_iterator::op_ne((*this).rhs_it, (*this).rhs_end)
                && __Cr_op_lt_strong_ordering__CmpUnspecifiedParam_a8185(
                    op_cmp_ValueNode_ptr_3f89(
                        &raw const (*KnaMap_0f6e_const_iterator::op_arrow((*this).rhs_it)).first,
                        k,
                    ),
                    _CmpUnspecifiedParam { _empty: 0 },
                )
            {
                KnaMap_0f6e_const_iterator::op_inc((*this).rhs_it);
            }
            let has_rhs: bool = KnaMap_0f6e_const_iterator::op_ne((*this).rhs_it, (*this).rhs_end)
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
                KnaMap_0f6e_const_iterator::op_inc((*this).rhs_it);
            }
            if !has_rhs {
                continue;
            }
            if !unshared {
                let mut temp_val = *KnaMap_0f6e_LeafNode::value(*leaf, i);
                let keep: bool = if has_rhs {
                    maglev_KnaMap_0f6e_DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_Lambda_551_4839e::call(
                        (*this).eval_entry,
                        k,
                        &raw mut temp_val,
                        rhs_val_ptr,
                    )
                } else {
                    (*(*this).keep_lhs_only).call_65b6(k, &raw mut temp_val)
                };
                if !keep {
                    continue;
                }
                if write_idx == i && KnaMap_0f6e::ValueEquals(temp_val, *KnaMap_0f6e_LeafNode::value(*leaf, i)) {
                    write_idx = write_idx.wrapping_add(1);
                    continue;
                }
                maglev_KnaMap_0f6e_DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_Lambda_638_32bfe::call(
                    unshare_fn, leaf,
                );
                unshared = true;
                if write_idx != i {
                    tuple_ValueNode_ptr_i32::__Cr_op_assign_tuple_ValueNode_ptr_i32_ref_6937f(
                        &raw mut (*KnaMap_0f6e_LeafNode::entries(*leaf).add(write_idx)).first,
                        KnaMap_0f6e_LeafNode::key(*leaf, i),
                    );
                }
                *KnaMap_0f6e_LeafNode::value(*leaf, {
                    let v_1 = write_idx;
                    write_idx = v_1.wrapping_add(1);
                    v_1
                }) = temp_val;
                continue;
            }
            let keep: bool = if has_rhs {
                maglev_KnaMap_0f6e_DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_Lambda_551_4839e::call(
                    (*this).eval_entry,
                    k,
                    KnaMap_0f6e_LeafNode::value(*leaf, i),
                    rhs_val_ptr,
                )
            } else {
                (*(*this).keep_lhs_only).call_65b6(k, KnaMap_0f6e_LeafNode::value(*leaf, i))
            };
            if keep {
                if write_idx != i {
                    pair_5aab::op_assign(
                        KnaMap_0f6e_LeafNode::entries(*leaf).add(write_idx),
                        KnaMap_0f6e_LeafNode::entries(*leaf).add(i),
                    );
                }
                write_idx = write_idx.wrapping_add(1);
            }
        }
        if !unshared && write_idx > 0 && write_idx < old_count {
            maglev_KnaMap_0f6e_DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_Lambda_638_32bfe::call(unshare_fn, leaf);
        }
        write_idx
    }

    #[inline]
    pub unsafe fn maglev_call_Lambda_LeafNode_ptr_ref_bool_Lambda_ref_const_567_154c7(
        this: *const Self,
        leaf: *mut *mut KnaMap_0f6e_LeafNode,
        mut unshared: bool,
        unshare_fn: *mut maglev_KnaMap_0f6e_DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_Lambda_694_4e87c,
    ) -> usize {
        let old_count = (**leaf).base.num_keys as usize;
        let mut write_idx: usize = 0;
        for i in 0..old_count {
            let k: *const tuple_ValueNode_ptr_i32 = KnaMap_0f6e_LeafNode::key(*leaf, i);
            while KnaMap_0f6e_const_iterator::op_ne((*this).rhs_it, (*this).rhs_end)
                && __Cr_op_lt_strong_ordering__CmpUnspecifiedParam_a8185(
                    op_cmp_ValueNode_ptr_3f89(
                        &raw const (*KnaMap_0f6e_const_iterator::op_arrow((*this).rhs_it)).first,
                        k,
                    ),
                    _CmpUnspecifiedParam { _empty: 0 },
                )
            {
                KnaMap_0f6e_const_iterator::op_inc((*this).rhs_it);
            }
            let has_rhs: bool = KnaMap_0f6e_const_iterator::op_ne((*this).rhs_it, (*this).rhs_end)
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
                KnaMap_0f6e_const_iterator::op_inc((*this).rhs_it);
            }
            if !has_rhs {
                continue;
            }
            if !unshared {
                let mut temp_val = *KnaMap_0f6e_LeafNode::value(*leaf, i);
                let keep: bool = if has_rhs {
                    maglev_KnaMap_0f6e_DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_Lambda_551_4839e::call(
                        (*this).eval_entry,
                        k,
                        &raw mut temp_val,
                        rhs_val_ptr,
                    )
                } else {
                    (*(*this).keep_lhs_only).call_65b6(k, &raw mut temp_val)
                };
                if !keep {
                    continue;
                }
                if write_idx == i && KnaMap_0f6e::ValueEquals(temp_val, *KnaMap_0f6e_LeafNode::value(*leaf, i)) {
                    write_idx = write_idx.wrapping_add(1);
                    continue;
                }
                maglev_KnaMap_0f6e_DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_Lambda_694_4e87c::call(
                    unshare_fn, leaf,
                );
                unshared = true;
                if write_idx != i {
                    tuple_ValueNode_ptr_i32::__Cr_op_assign_tuple_ValueNode_ptr_i32_ref_6937f(
                        &raw mut (*KnaMap_0f6e_LeafNode::entries(*leaf).add(write_idx)).first,
                        KnaMap_0f6e_LeafNode::key(*leaf, i),
                    );
                }
                *KnaMap_0f6e_LeafNode::value(*leaf, {
                    let v_1 = write_idx;
                    write_idx = v_1.wrapping_add(1);
                    v_1
                }) = temp_val;
                continue;
            }
            let keep: bool = if has_rhs {
                maglev_KnaMap_0f6e_DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_Lambda_551_4839e::call(
                    (*this).eval_entry,
                    k,
                    KnaMap_0f6e_LeafNode::value(*leaf, i),
                    rhs_val_ptr,
                )
            } else {
                (*(*this).keep_lhs_only).call_65b6(k, KnaMap_0f6e_LeafNode::value(*leaf, i))
            };
            if keep {
                if write_idx != i {
                    pair_5aab::op_assign(
                        KnaMap_0f6e_LeafNode::entries(*leaf).add(write_idx),
                        KnaMap_0f6e_LeafNode::entries(*leaf).add(i),
                    );
                }
                write_idx = write_idx.wrapping_add(1);
            }
        }
        if !unshared && write_idx > 0 && write_idx < old_count {
            maglev_KnaMap_0f6e_DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_Lambda_694_4e87c::call(unshare_fn, leaf);
        }
        write_idx
    }
}

impl KnaMap_0f6e_DestructivelyMergeWith_DefaultMergeFunc_99da_Lambda_567 {
    #[inline]
    pub unsafe fn maglev_call_Lambda_LeafNode_ptr_ref_bool_Lambda_ref_const_567_0f0aa(
        this: *const Self,
        leaf: *mut *mut KnaMap_0f6e_LeafNode,
        mut unshared: bool,
        unshare_fn: *mut KnaMap_0f6e_DestructivelyMergeWith_DefaultMergeFunc_99da_Lambda_638,
    ) -> usize {
        let old_count = (**leaf).base.num_keys as usize;
        let mut write_idx: usize = 0;
        for i in 0..old_count {
            let k: *const tuple_ValueNode_ptr_i32 = KnaMap_0f6e_LeafNode::key(*leaf, i);
            while KnaMap_0f6e_const_iterator::op_ne((*this).rhs_it, (*this).rhs_end)
                && __Cr_op_lt_strong_ordering__CmpUnspecifiedParam_a8185(
                    op_cmp_ValueNode_ptr_3f89(
                        &raw const (*KnaMap_0f6e_const_iterator::op_arrow((*this).rhs_it)).first,
                        k,
                    ),
                    _CmpUnspecifiedParam { _empty: 0 },
                )
            {
                KnaMap_0f6e_const_iterator::op_inc((*this).rhs_it);
            }
            let has_rhs: bool = KnaMap_0f6e_const_iterator::op_ne((*this).rhs_it, (*this).rhs_end)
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
                KnaMap_0f6e_const_iterator::op_inc((*this).rhs_it);
            }
            if !has_rhs {
                continue;
            }
            if !unshared {
                let mut temp_val = *KnaMap_0f6e_LeafNode::value(*leaf, i);
                let keep: bool = if has_rhs {
                    KnaMap_0f6e_DestructivelyMergeWith_DefaultMergeFunc_99da_Lambda_551::call(
                        (*this).eval_entry,
                        k,
                        &raw mut temp_val,
                        *rhs_val_ptr,
                    )
                } else {
                    (*(*this).keep_lhs_only).call_65b6(k, &raw mut temp_val)
                };
                if !keep {
                    continue;
                }
                if write_idx == i && KnaMap_0f6e::ValueEquals(temp_val, *KnaMap_0f6e_LeafNode::value(*leaf, i)) {
                    write_idx = write_idx.wrapping_add(1);
                    continue;
                }
                KnaMap_0f6e_DestructivelyMergeWith_DefaultMergeFunc_99da_Lambda_638::call(unshare_fn, leaf);
                unshared = true;
                if write_idx != i {
                    tuple_ValueNode_ptr_i32::__Cr_op_assign_tuple_ValueNode_ptr_i32_ref_6937f(
                        &raw mut (*KnaMap_0f6e_LeafNode::entries(*leaf).add(write_idx)).first,
                        KnaMap_0f6e_LeafNode::key(*leaf, i),
                    );
                }
                *KnaMap_0f6e_LeafNode::value(*leaf, {
                    let v_1 = write_idx;
                    write_idx = v_1.wrapping_add(1);
                    v_1
                }) = temp_val;
                continue;
            }
            let keep: bool = if has_rhs {
                KnaMap_0f6e_DestructivelyMergeWith_DefaultMergeFunc_99da_Lambda_551::call(
                    (*this).eval_entry,
                    k,
                    KnaMap_0f6e_LeafNode::value(*leaf, i),
                    *rhs_val_ptr,
                )
            } else {
                (*(*this).keep_lhs_only).call_65b6(k, KnaMap_0f6e_LeafNode::value(*leaf, i))
            };
            if keep {
                if write_idx != i {
                    pair_5aab::op_assign(
                        KnaMap_0f6e_LeafNode::entries(*leaf).add(write_idx),
                        KnaMap_0f6e_LeafNode::entries(*leaf).add(i),
                    );
                }
                write_idx = write_idx.wrapping_add(1);
            }
        }
        if !unshared && write_idx > 0 && write_idx < old_count {
            KnaMap_0f6e_DestructivelyMergeWith_DefaultMergeFunc_99da_Lambda_638::call(unshare_fn, leaf);
        }
        write_idx
    }

    #[inline]
    pub unsafe fn maglev_call_Lambda_LeafNode_ptr_ref_bool_Lambda_ref_const_567_721d7(
        this: *const Self,
        leaf: *mut *mut KnaMap_0f6e_LeafNode,
        mut unshared: bool,
        unshare_fn: *mut KnaMap_0f6e_DestructivelyMergeWith_DefaultMergeFunc_99da_Lambda_694,
    ) -> usize {
        let old_count = (**leaf).base.num_keys as usize;
        let mut write_idx: usize = 0;
        for i in 0..old_count {
            let k: *const tuple_ValueNode_ptr_i32 = KnaMap_0f6e_LeafNode::key(*leaf, i);
            while KnaMap_0f6e_const_iterator::op_ne((*this).rhs_it, (*this).rhs_end)
                && __Cr_op_lt_strong_ordering__CmpUnspecifiedParam_a8185(
                    op_cmp_ValueNode_ptr_3f89(
                        &raw const (*KnaMap_0f6e_const_iterator::op_arrow((*this).rhs_it)).first,
                        k,
                    ),
                    _CmpUnspecifiedParam { _empty: 0 },
                )
            {
                KnaMap_0f6e_const_iterator::op_inc((*this).rhs_it);
            }
            let has_rhs: bool = KnaMap_0f6e_const_iterator::op_ne((*this).rhs_it, (*this).rhs_end)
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
                KnaMap_0f6e_const_iterator::op_inc((*this).rhs_it);
            }
            if !has_rhs {
                continue;
            }
            if !unshared {
                let mut temp_val = *KnaMap_0f6e_LeafNode::value(*leaf, i);
                let keep: bool = if has_rhs {
                    KnaMap_0f6e_DestructivelyMergeWith_DefaultMergeFunc_99da_Lambda_551::call(
                        (*this).eval_entry,
                        k,
                        &raw mut temp_val,
                        *rhs_val_ptr,
                    )
                } else {
                    (*(*this).keep_lhs_only).call_65b6(k, &raw mut temp_val)
                };
                if !keep {
                    continue;
                }
                if write_idx == i && KnaMap_0f6e::ValueEquals(temp_val, *KnaMap_0f6e_LeafNode::value(*leaf, i)) {
                    write_idx = write_idx.wrapping_add(1);
                    continue;
                }
                KnaMap_0f6e_DestructivelyMergeWith_DefaultMergeFunc_99da_Lambda_694::call(unshare_fn, leaf);
                unshared = true;
                if write_idx != i {
                    tuple_ValueNode_ptr_i32::__Cr_op_assign_tuple_ValueNode_ptr_i32_ref_6937f(
                        &raw mut (*KnaMap_0f6e_LeafNode::entries(*leaf).add(write_idx)).first,
                        KnaMap_0f6e_LeafNode::key(*leaf, i),
                    );
                }
                *KnaMap_0f6e_LeafNode::value(*leaf, {
                    let v_1 = write_idx;
                    write_idx = v_1.wrapping_add(1);
                    v_1
                }) = temp_val;
                continue;
            }
            let keep: bool = if has_rhs {
                KnaMap_0f6e_DestructivelyMergeWith_DefaultMergeFunc_99da_Lambda_551::call(
                    (*this).eval_entry,
                    k,
                    KnaMap_0f6e_LeafNode::value(*leaf, i),
                    *rhs_val_ptr,
                )
            } else {
                (*(*this).keep_lhs_only).call_65b6(k, KnaMap_0f6e_LeafNode::value(*leaf, i))
            };
            if keep {
                if write_idx != i {
                    pair_5aab::op_assign(
                        KnaMap_0f6e_LeafNode::entries(*leaf).add(write_idx),
                        KnaMap_0f6e_LeafNode::entries(*leaf).add(i),
                    );
                }
                write_idx = write_idx.wrapping_add(1);
            }
        }
        if !unshared && write_idx > 0 && write_idx < old_count {
            KnaMap_0f6e_DestructivelyMergeWith_DefaultMergeFunc_99da_Lambda_694::call(unshare_fn, leaf);
        }
        write_idx
    }
}

impl KnaMap_u32_AvailableExpression_DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_Lambda_567 {
    #[inline]
    pub unsafe fn maglev_call_Lambda_LeafNode_ptr_ref_bool_Lambda_ref_const_567_02255(
        this: *const Self,
        leaf: *mut *mut KnaMap_u32_AvailableExpression_LeafNode,
        mut unshared: bool,
        unshare_fn: *mut KnaMap_u32_AvailableExpression_DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_Lambda_638,
    ) -> usize {
        let old_count = (**leaf).base.num_keys as usize;
        let mut write_idx: usize = 0;
        for i in 0..old_count {
            let k: *const u32 = KnaMap_u32_AvailableExpression_LeafNode::key(*leaf, i);
            while KnaMap_u32_AvailableExpression_const_iterator::op_ne((*this).rhs_it, (*this).rhs_end)
                && (*KnaMap_u32_AvailableExpression_const_iterator::op_arrow((*this).rhs_it)).first < *k
            {
                KnaMap_u32_AvailableExpression_const_iterator::op_inc((*this).rhs_it);
            }
            let has_rhs: bool = KnaMap_u32_AvailableExpression_const_iterator::op_ne((*this).rhs_it, (*this).rhs_end)
                && (*KnaMap_u32_AvailableExpression_const_iterator::op_arrow((*this).rhs_it)).first == *k;
            let rhs_val_ptr: *const KnownNodeAspects_AvailableExpression = if has_rhs {
                &raw const (*KnaMap_u32_AvailableExpression_const_iterator::op_arrow((*this).rhs_it)).second
            } else {
                std::ptr::null::<KnownNodeAspects_AvailableExpression>()
            };
            if has_rhs {
                KnaMap_u32_AvailableExpression_const_iterator::op_inc((*this).rhs_it);
            }
            if !has_rhs {
                continue;
            }
            if !unshared {
                let mut temp_val = *KnaMap_u32_AvailableExpression_LeafNode::value(*leaf, i);
                let keep: bool = if has_rhs {
                    KnaMap_u32_AvailableExpression_DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_Lambda_551::call(
                        (*this).eval_entry,
                        *k,
                        temp_val,
                        rhs_val_ptr,
                    )
                } else {
                    (*(*this).keep_lhs_only).call_u32_AvailableExpression(k, &raw mut temp_val)
                };
                if !keep {
                    continue;
                }
                if write_idx == i
                    && KnaMap_u32_AvailableExpression::ValueEquals(
                        temp_val,
                        *KnaMap_u32_AvailableExpression_LeafNode::value(*leaf, i),
                    )
                {
                    write_idx = write_idx.wrapping_add(1);
                    continue;
                }
                KnaMap_u32_AvailableExpression_DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_Lambda_638::call(
                    unshare_fn, leaf,
                );
                unshared = true;
                if write_idx != i {
                    (*KnaMap_u32_AvailableExpression_LeafNode::entries(*leaf).add(write_idx)).first =
                        *KnaMap_u32_AvailableExpression_LeafNode::key(*leaf, i);
                }
                *KnaMap_u32_AvailableExpression_LeafNode::value(*leaf, write_idx) = temp_val;
                write_idx = write_idx.wrapping_add(1);
                continue;
            }
            let keep: bool = if has_rhs {
                KnaMap_u32_AvailableExpression_DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_Lambda_551::call(
                    (*this).eval_entry,
                    *k,
                    *KnaMap_u32_AvailableExpression_LeafNode::value(*leaf, i),
                    rhs_val_ptr,
                )
            } else {
                (*(*this).keep_lhs_only)
                    .call_u32_AvailableExpression(k, KnaMap_u32_AvailableExpression_LeafNode::value(*leaf, i))
            };
            if keep {
                if write_idx != i {
                    pair_u32_AvailableExpression::op_assign(
                        KnaMap_u32_AvailableExpression_LeafNode::entries(*leaf).add(write_idx),
                        KnaMap_u32_AvailableExpression_LeafNode::entries(*leaf).add(i),
                    );
                }
                write_idx = write_idx.wrapping_add(1);
            }
        }
        if !unshared && write_idx > 0 && write_idx < old_count {
            KnaMap_u32_AvailableExpression_DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_Lambda_638::call(
                unshare_fn, leaf,
            );
        }
        write_idx
    }

    #[inline]
    pub unsafe fn maglev_call_Lambda_LeafNode_ptr_ref_bool_Lambda_ref_const_567_01fb4(
        this: *const Self,
        leaf: *mut *mut KnaMap_u32_AvailableExpression_LeafNode,
        mut unshared: bool,
        unshare_fn: *mut KnaMap_u32_AvailableExpression_DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_Lambda_694,
    ) -> usize {
        let old_count = (**leaf).base.num_keys as usize;
        let mut write_idx: usize = 0;
        for i in 0..old_count {
            let k: *const u32 = KnaMap_u32_AvailableExpression_LeafNode::key(*leaf, i);
            while KnaMap_u32_AvailableExpression_const_iterator::op_ne((*this).rhs_it, (*this).rhs_end)
                && (*KnaMap_u32_AvailableExpression_const_iterator::op_arrow((*this).rhs_it)).first < *k
            {
                KnaMap_u32_AvailableExpression_const_iterator::op_inc((*this).rhs_it);
            }
            let has_rhs: bool = KnaMap_u32_AvailableExpression_const_iterator::op_ne((*this).rhs_it, (*this).rhs_end)
                && (*KnaMap_u32_AvailableExpression_const_iterator::op_arrow((*this).rhs_it)).first == *k;
            let rhs_val_ptr: *const KnownNodeAspects_AvailableExpression = if has_rhs {
                &raw const (*KnaMap_u32_AvailableExpression_const_iterator::op_arrow((*this).rhs_it)).second
            } else {
                std::ptr::null::<KnownNodeAspects_AvailableExpression>()
            };
            if has_rhs {
                KnaMap_u32_AvailableExpression_const_iterator::op_inc((*this).rhs_it);
            }
            if !has_rhs {
                continue;
            }
            if !unshared {
                let mut temp_val = *KnaMap_u32_AvailableExpression_LeafNode::value(*leaf, i);
                let keep: bool = if has_rhs {
                    KnaMap_u32_AvailableExpression_DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_Lambda_551::call(
                        (*this).eval_entry,
                        *k,
                        temp_val,
                        rhs_val_ptr,
                    )
                } else {
                    (*(*this).keep_lhs_only).call_u32_AvailableExpression(k, &raw mut temp_val)
                };
                if !keep {
                    continue;
                }
                if write_idx == i
                    && KnaMap_u32_AvailableExpression::ValueEquals(
                        temp_val,
                        *KnaMap_u32_AvailableExpression_LeafNode::value(*leaf, i),
                    )
                {
                    write_idx = write_idx.wrapping_add(1);
                    continue;
                }
                KnaMap_u32_AvailableExpression_DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_Lambda_694::call(
                    unshare_fn, leaf,
                );
                unshared = true;
                if write_idx != i {
                    (*KnaMap_u32_AvailableExpression_LeafNode::entries(*leaf).add(write_idx)).first =
                        *KnaMap_u32_AvailableExpression_LeafNode::key(*leaf, i);
                }
                *KnaMap_u32_AvailableExpression_LeafNode::value(*leaf, write_idx) = temp_val;
                write_idx = write_idx.wrapping_add(1);
                continue;
            }
            let keep: bool = if has_rhs {
                KnaMap_u32_AvailableExpression_DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_Lambda_551::call(
                    (*this).eval_entry,
                    *k,
                    *KnaMap_u32_AvailableExpression_LeafNode::value(*leaf, i),
                    rhs_val_ptr,
                )
            } else {
                (*(*this).keep_lhs_only)
                    .call_u32_AvailableExpression(k, KnaMap_u32_AvailableExpression_LeafNode::value(*leaf, i))
            };
            if keep {
                if write_idx != i {
                    pair_u32_AvailableExpression::op_assign(
                        KnaMap_u32_AvailableExpression_LeafNode::entries(*leaf).add(write_idx),
                        KnaMap_u32_AvailableExpression_LeafNode::entries(*leaf).add(i),
                    );
                }
                write_idx = write_idx.wrapping_add(1);
            }
        }
        if !unshared && write_idx > 0 && write_idx < old_count {
            KnaMap_u32_AvailableExpression_DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_Lambda_694::call(
                unshare_fn, leaf,
            );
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
            let k: *const PropertyKey = KnaMap_PropertyKey_959f_LeafNode::key(*leaf, i);
            while KnaMap_PropertyKey_959f_const_iterator::op_ne((*this).rhs_it, (*this).rhs_end)
                && (*KnaMap_PropertyKey_959f_const_iterator::op_arrow((*this).rhs_it)).first.op_lt(*k)
            {
                KnaMap_PropertyKey_959f_const_iterator::op_inc((*this).rhs_it);
            }
            let has_rhs: bool = KnaMap_PropertyKey_959f_const_iterator::op_ne((*this).rhs_it, (*this).rhs_end)
                && (*KnaMap_PropertyKey_959f_const_iterator::op_arrow((*this).rhs_it)).first.op_eq(*k);
            let rhs_val_ptr: *const KnaMap_ValueNode_ptr_ValueNode_ptr = if has_rhs {
                &raw const (*KnaMap_PropertyKey_959f_const_iterator::op_arrow((*this).rhs_it)).second
            } else {
                std::ptr::null::<KnaMap_ValueNode_ptr_ValueNode_ptr>()
            };
            if has_rhs {
                KnaMap_PropertyKey_959f_const_iterator::op_inc((*this).rhs_it);
            }
            if !has_rhs {
                continue;
            }
            if !unshared {
                // `ClearLoadedPropertiesForKey` clears an inner map in place
                // without erasing the outer entry, while `merge_loaded_properties`
                // returns `!lhs.empty()` to prune empty inner maps during merge.
                if has_rhs
                    && KnaMap_ValueNode_ptr_ValueNode_ptr::IsSharedWith(
                        KnaMap_PropertyKey_959f_LeafNode::value(*leaf, i),
                        rhs_val_ptr,
                    )
                    && !KnaMap_ValueNode_ptr_ValueNode_ptr::empty(KnaMap_PropertyKey_959f_LeafNode::value(*leaf, i))
                {
                    if write_idx != i {
                        maglev_KnaMap_PropertyKey_959f_DestructivelyMergeWith_Lambda_ref_NeverKeepLhsOnly_Lambda_638_ecaa4::call(unshare_fn, leaf);
                        unshared = true;
                        pair_PropertyKey_809d::op_assign(
                            KnaMap_PropertyKey_959f_LeafNode::entries(*leaf).add(write_idx),
                            KnaMap_PropertyKey_959f_LeafNode::entries(*leaf).add(i),
                        );
                    }
                    write_idx = write_idx.wrapping_add(1);
                    continue;
                }
                let mut temp_val =
                    KnaMap_ValueNode_ptr_ValueNode_ptr::maglev_new_KnaMap_ValueNode_ptr_ValueNode_ptr_ref_69ec0(
                        KnaMap_PropertyKey_959f_LeafNode::value(*leaf, i),
                    );
                let _temp_val = rt::guard(&raw mut temp_val);
                let keep: bool = if has_rhs {
                    maglev_KnaMap_PropertyKey_959f_DestructivelyMergeWith_Lambda_ref_NeverKeepLhsOnly_Lambda_551_9e007::call((*this).eval_entry, *k, &raw mut temp_val, rhs_val_ptr)
                } else {
                    (*(*this).keep_lhs_only).call_PropertyKey_3f9c(k, &raw mut temp_val)
                };
                if !keep {
                    continue;
                }
                if write_idx == i
                    && KnaMap_PropertyKey_959f::ValueEquals(
                        &raw const temp_val,
                        KnaMap_PropertyKey_959f_LeafNode::value(*leaf, i),
                    )
                {
                    write_idx = write_idx.wrapping_add(1);
                    continue;
                }
                maglev_KnaMap_PropertyKey_959f_DestructivelyMergeWith_Lambda_ref_NeverKeepLhsOnly_Lambda_638_ecaa4::call(unshare_fn, leaf);
                unshared = true;
                if write_idx != i {
                    (*KnaMap_PropertyKey_959f_LeafNode::entries(*leaf).add(write_idx)).first =
                        *KnaMap_PropertyKey_959f_LeafNode::key(*leaf, i);
                }
                KnaMap_ValueNode_ptr_ValueNode_ptr::op_assign(
                    KnaMap_PropertyKey_959f_LeafNode::value(*leaf, write_idx),
                    &raw mut temp_val,
                );
                write_idx = write_idx.wrapping_add(1);
                continue;
            }
            let keep: bool = if has_rhs {
                maglev_KnaMap_PropertyKey_959f_DestructivelyMergeWith_Lambda_ref_NeverKeepLhsOnly_Lambda_551_9e007::call(
                    (*this).eval_entry,
                    *k,
                    KnaMap_PropertyKey_959f_LeafNode::value(*leaf, i),
                    rhs_val_ptr,
                )
            } else {
                (*(*this).keep_lhs_only).call_PropertyKey_3f9c(k, KnaMap_PropertyKey_959f_LeafNode::value(*leaf, i))
            };
            if keep {
                if write_idx != i {
                    pair_PropertyKey_809d::op_assign(
                        KnaMap_PropertyKey_959f_LeafNode::entries(*leaf).add(write_idx),
                        KnaMap_PropertyKey_959f_LeafNode::entries(*leaf).add(i),
                    );
                }
                write_idx = write_idx.wrapping_add(1);
            }
        }
        if !unshared && write_idx > 0 && write_idx < old_count {
            maglev_KnaMap_PropertyKey_959f_DestructivelyMergeWith_Lambda_ref_NeverKeepLhsOnly_Lambda_638_ecaa4::call(
                unshare_fn, leaf,
            );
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
            let k: *const PropertyKey = KnaMap_PropertyKey_959f_LeafNode::key(*leaf, i);
            while KnaMap_PropertyKey_959f_const_iterator::op_ne((*this).rhs_it, (*this).rhs_end)
                && (*KnaMap_PropertyKey_959f_const_iterator::op_arrow((*this).rhs_it)).first.op_lt(*k)
            {
                KnaMap_PropertyKey_959f_const_iterator::op_inc((*this).rhs_it);
            }
            let has_rhs: bool = KnaMap_PropertyKey_959f_const_iterator::op_ne((*this).rhs_it, (*this).rhs_end)
                && (*KnaMap_PropertyKey_959f_const_iterator::op_arrow((*this).rhs_it)).first.op_eq(*k);
            let rhs_val_ptr: *const KnaMap_ValueNode_ptr_ValueNode_ptr = if has_rhs {
                &raw const (*KnaMap_PropertyKey_959f_const_iterator::op_arrow((*this).rhs_it)).second
            } else {
                std::ptr::null::<KnaMap_ValueNode_ptr_ValueNode_ptr>()
            };
            if has_rhs {
                KnaMap_PropertyKey_959f_const_iterator::op_inc((*this).rhs_it);
            }
            if !has_rhs {
                continue;
            }
            if !unshared {
                // `ClearLoadedPropertiesForKey` clears an inner map in place
                // without erasing the outer entry, while `merge_loaded_properties`
                // returns `!lhs.empty()` to prune empty inner maps during merge.
                if has_rhs
                    && KnaMap_ValueNode_ptr_ValueNode_ptr::IsSharedWith(
                        KnaMap_PropertyKey_959f_LeafNode::value(*leaf, i),
                        rhs_val_ptr,
                    )
                    && !KnaMap_ValueNode_ptr_ValueNode_ptr::empty(KnaMap_PropertyKey_959f_LeafNode::value(*leaf, i))
                {
                    if write_idx != i {
                        maglev_KnaMap_PropertyKey_959f_DestructivelyMergeWith_Lambda_ref_NeverKeepLhsOnly_Lambda_694_0caf7::call(unshare_fn, leaf);
                        unshared = true;
                        pair_PropertyKey_809d::op_assign(
                            KnaMap_PropertyKey_959f_LeafNode::entries(*leaf).add(write_idx),
                            KnaMap_PropertyKey_959f_LeafNode::entries(*leaf).add(i),
                        );
                    }
                    write_idx = write_idx.wrapping_add(1);
                    continue;
                }
                let mut temp_val =
                    KnaMap_ValueNode_ptr_ValueNode_ptr::maglev_new_KnaMap_ValueNode_ptr_ValueNode_ptr_ref_69ec0(
                        KnaMap_PropertyKey_959f_LeafNode::value(*leaf, i),
                    );
                let _temp_val = rt::guard(&raw mut temp_val);
                let keep: bool = if has_rhs {
                    maglev_KnaMap_PropertyKey_959f_DestructivelyMergeWith_Lambda_ref_NeverKeepLhsOnly_Lambda_551_9e007::call((*this).eval_entry, *k, &raw mut temp_val, rhs_val_ptr)
                } else {
                    (*(*this).keep_lhs_only).call_PropertyKey_3f9c(k, &raw mut temp_val)
                };
                if !keep {
                    continue;
                }
                if write_idx == i
                    && KnaMap_PropertyKey_959f::ValueEquals(
                        &raw const temp_val,
                        KnaMap_PropertyKey_959f_LeafNode::value(*leaf, i),
                    )
                {
                    write_idx = write_idx.wrapping_add(1);
                    continue;
                }
                maglev_KnaMap_PropertyKey_959f_DestructivelyMergeWith_Lambda_ref_NeverKeepLhsOnly_Lambda_694_0caf7::call(unshare_fn, leaf);
                unshared = true;
                if write_idx != i {
                    (*KnaMap_PropertyKey_959f_LeafNode::entries(*leaf).add(write_idx)).first =
                        *KnaMap_PropertyKey_959f_LeafNode::key(*leaf, i);
                }
                KnaMap_ValueNode_ptr_ValueNode_ptr::op_assign(
                    KnaMap_PropertyKey_959f_LeafNode::value(*leaf, write_idx),
                    &raw mut temp_val,
                );
                write_idx = write_idx.wrapping_add(1);
                continue;
            }
            let keep: bool = if has_rhs {
                maglev_KnaMap_PropertyKey_959f_DestructivelyMergeWith_Lambda_ref_NeverKeepLhsOnly_Lambda_551_9e007::call(
                    (*this).eval_entry,
                    *k,
                    KnaMap_PropertyKey_959f_LeafNode::value(*leaf, i),
                    rhs_val_ptr,
                )
            } else {
                (*(*this).keep_lhs_only).call_PropertyKey_3f9c(k, KnaMap_PropertyKey_959f_LeafNode::value(*leaf, i))
            };
            if keep {
                if write_idx != i {
                    pair_PropertyKey_809d::op_assign(
                        KnaMap_PropertyKey_959f_LeafNode::entries(*leaf).add(write_idx),
                        KnaMap_PropertyKey_959f_LeafNode::entries(*leaf).add(i),
                    );
                }
                write_idx = write_idx.wrapping_add(1);
            }
        }
        if !unshared && write_idx > 0 && write_idx < old_count {
            maglev_KnaMap_PropertyKey_959f_DestructivelyMergeWith_Lambda_ref_NeverKeepLhsOnly_Lambda_694_0caf7::call(
                unshare_fn, leaf,
            );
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
            let k: *const PropertyKey = KnaMap_PropertyKey_959f_LeafNode::key(*leaf, i);
            while KnaMap_PropertyKey_959f_const_iterator::op_ne((*this).rhs_it, (*this).rhs_end)
                && (*KnaMap_PropertyKey_959f_const_iterator::op_arrow((*this).rhs_it)).first.op_lt(*k)
            {
                KnaMap_PropertyKey_959f_const_iterator::op_inc((*this).rhs_it);
            }
            let has_rhs: bool = KnaMap_PropertyKey_959f_const_iterator::op_ne((*this).rhs_it, (*this).rhs_end)
                && (*KnaMap_PropertyKey_959f_const_iterator::op_arrow((*this).rhs_it)).first.op_eq(*k);
            let rhs_val_ptr: *const KnaMap_ValueNode_ptr_ValueNode_ptr = if has_rhs {
                &raw const (*KnaMap_PropertyKey_959f_const_iterator::op_arrow((*this).rhs_it)).second
            } else {
                std::ptr::null::<KnaMap_ValueNode_ptr_ValueNode_ptr>()
            };
            if has_rhs {
                KnaMap_PropertyKey_959f_const_iterator::op_inc((*this).rhs_it);
            }
            if !has_rhs {
                continue;
            }
            if !unshared {
                // `ClearLoadedPropertiesForKey` clears an inner map in place
                // without erasing the outer entry, while `merge_loaded_properties`
                // returns `!lhs.empty()` to prune empty inner maps during merge.
                if has_rhs
                    && KnaMap_ValueNode_ptr_ValueNode_ptr::IsSharedWith(
                        KnaMap_PropertyKey_959f_LeafNode::value(*leaf, i),
                        rhs_val_ptr,
                    )
                    && !KnaMap_ValueNode_ptr_ValueNode_ptr::empty(KnaMap_PropertyKey_959f_LeafNode::value(*leaf, i))
                {
                    if write_idx != i {
                        maglev_KnaMap_PropertyKey_959f_DestructivelyMergeWith_Lambda_ref_NeverKeepLhsOnly_Lambda_638_85217::call(unshare_fn, leaf);
                        unshared = true;
                        pair_PropertyKey_809d::op_assign(
                            KnaMap_PropertyKey_959f_LeafNode::entries(*leaf).add(write_idx),
                            KnaMap_PropertyKey_959f_LeafNode::entries(*leaf).add(i),
                        );
                    }
                    write_idx = write_idx.wrapping_add(1);
                    continue;
                }
                let mut temp_val =
                    KnaMap_ValueNode_ptr_ValueNode_ptr::maglev_new_KnaMap_ValueNode_ptr_ValueNode_ptr_ref_69ec0(
                        KnaMap_PropertyKey_959f_LeafNode::value(*leaf, i),
                    );
                let _temp_val = rt::guard(&raw mut temp_val);
                let keep: bool = if has_rhs {
                    maglev_KnaMap_PropertyKey_959f_DestructivelyMergeWith_Lambda_ref_NeverKeepLhsOnly_Lambda_551_2f6ed::call((*this).eval_entry, *k, &raw mut temp_val, rhs_val_ptr)
                } else {
                    (*(*this).keep_lhs_only).call_PropertyKey_3f9c(k, &raw mut temp_val)
                };
                if !keep {
                    continue;
                }
                if write_idx == i
                    && KnaMap_PropertyKey_959f::ValueEquals(
                        &raw const temp_val,
                        KnaMap_PropertyKey_959f_LeafNode::value(*leaf, i),
                    )
                {
                    write_idx = write_idx.wrapping_add(1);
                    continue;
                }
                maglev_KnaMap_PropertyKey_959f_DestructivelyMergeWith_Lambda_ref_NeverKeepLhsOnly_Lambda_638_85217::call(unshare_fn, leaf);
                unshared = true;
                if write_idx != i {
                    (*KnaMap_PropertyKey_959f_LeafNode::entries(*leaf).add(write_idx)).first =
                        *KnaMap_PropertyKey_959f_LeafNode::key(*leaf, i);
                }
                KnaMap_ValueNode_ptr_ValueNode_ptr::op_assign(
                    KnaMap_PropertyKey_959f_LeafNode::value(*leaf, write_idx),
                    &raw mut temp_val,
                );
                write_idx = write_idx.wrapping_add(1);
                continue;
            }
            let keep: bool = if has_rhs {
                maglev_KnaMap_PropertyKey_959f_DestructivelyMergeWith_Lambda_ref_NeverKeepLhsOnly_Lambda_551_2f6ed::call(
                    (*this).eval_entry,
                    *k,
                    KnaMap_PropertyKey_959f_LeafNode::value(*leaf, i),
                    rhs_val_ptr,
                )
            } else {
                (*(*this).keep_lhs_only).call_PropertyKey_3f9c(k, KnaMap_PropertyKey_959f_LeafNode::value(*leaf, i))
            };
            if keep {
                if write_idx != i {
                    pair_PropertyKey_809d::op_assign(
                        KnaMap_PropertyKey_959f_LeafNode::entries(*leaf).add(write_idx),
                        KnaMap_PropertyKey_959f_LeafNode::entries(*leaf).add(i),
                    );
                }
                write_idx = write_idx.wrapping_add(1);
            }
        }
        if !unshared && write_idx > 0 && write_idx < old_count {
            maglev_KnaMap_PropertyKey_959f_DestructivelyMergeWith_Lambda_ref_NeverKeepLhsOnly_Lambda_638_85217::call(
                unshare_fn, leaf,
            );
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
            let k: *const PropertyKey = KnaMap_PropertyKey_959f_LeafNode::key(*leaf, i);
            while KnaMap_PropertyKey_959f_const_iterator::op_ne((*this).rhs_it, (*this).rhs_end)
                && (*KnaMap_PropertyKey_959f_const_iterator::op_arrow((*this).rhs_it)).first.op_lt(*k)
            {
                KnaMap_PropertyKey_959f_const_iterator::op_inc((*this).rhs_it);
            }
            let has_rhs: bool = KnaMap_PropertyKey_959f_const_iterator::op_ne((*this).rhs_it, (*this).rhs_end)
                && (*KnaMap_PropertyKey_959f_const_iterator::op_arrow((*this).rhs_it)).first.op_eq(*k);
            let rhs_val_ptr: *const KnaMap_ValueNode_ptr_ValueNode_ptr = if has_rhs {
                &raw const (*KnaMap_PropertyKey_959f_const_iterator::op_arrow((*this).rhs_it)).second
            } else {
                std::ptr::null::<KnaMap_ValueNode_ptr_ValueNode_ptr>()
            };
            if has_rhs {
                KnaMap_PropertyKey_959f_const_iterator::op_inc((*this).rhs_it);
            }
            if !has_rhs {
                continue;
            }
            if !unshared {
                // `ClearLoadedPropertiesForKey` clears an inner map in place
                // without erasing the outer entry, while `merge_loaded_properties`
                // returns `!lhs.empty()` to prune empty inner maps during merge.
                if has_rhs
                    && KnaMap_ValueNode_ptr_ValueNode_ptr::IsSharedWith(
                        KnaMap_PropertyKey_959f_LeafNode::value(*leaf, i),
                        rhs_val_ptr,
                    )
                    && !KnaMap_ValueNode_ptr_ValueNode_ptr::empty(KnaMap_PropertyKey_959f_LeafNode::value(*leaf, i))
                {
                    if write_idx != i {
                        maglev_KnaMap_PropertyKey_959f_DestructivelyMergeWith_Lambda_ref_NeverKeepLhsOnly_Lambda_694_11bf5::call(unshare_fn, leaf);
                        unshared = true;
                        pair_PropertyKey_809d::op_assign(
                            KnaMap_PropertyKey_959f_LeafNode::entries(*leaf).add(write_idx),
                            KnaMap_PropertyKey_959f_LeafNode::entries(*leaf).add(i),
                        );
                    }
                    write_idx = write_idx.wrapping_add(1);
                    continue;
                }
                let mut temp_val =
                    KnaMap_ValueNode_ptr_ValueNode_ptr::maglev_new_KnaMap_ValueNode_ptr_ValueNode_ptr_ref_69ec0(
                        KnaMap_PropertyKey_959f_LeafNode::value(*leaf, i),
                    );
                let _temp_val = rt::guard(&raw mut temp_val);
                let keep: bool = if has_rhs {
                    maglev_KnaMap_PropertyKey_959f_DestructivelyMergeWith_Lambda_ref_NeverKeepLhsOnly_Lambda_551_2f6ed::call((*this).eval_entry, *k, &raw mut temp_val, rhs_val_ptr)
                } else {
                    (*(*this).keep_lhs_only).call_PropertyKey_3f9c(k, &raw mut temp_val)
                };
                if !keep {
                    continue;
                }
                if write_idx == i
                    && KnaMap_PropertyKey_959f::ValueEquals(
                        &raw const temp_val,
                        KnaMap_PropertyKey_959f_LeafNode::value(*leaf, i),
                    )
                {
                    write_idx = write_idx.wrapping_add(1);
                    continue;
                }
                maglev_KnaMap_PropertyKey_959f_DestructivelyMergeWith_Lambda_ref_NeverKeepLhsOnly_Lambda_694_11bf5::call(unshare_fn, leaf);
                unshared = true;
                if write_idx != i {
                    (*KnaMap_PropertyKey_959f_LeafNode::entries(*leaf).add(write_idx)).first =
                        *KnaMap_PropertyKey_959f_LeafNode::key(*leaf, i);
                }
                KnaMap_ValueNode_ptr_ValueNode_ptr::op_assign(
                    KnaMap_PropertyKey_959f_LeafNode::value(*leaf, write_idx),
                    &raw mut temp_val,
                );
                write_idx = write_idx.wrapping_add(1);
                continue;
            }
            let keep: bool = if has_rhs {
                maglev_KnaMap_PropertyKey_959f_DestructivelyMergeWith_Lambda_ref_NeverKeepLhsOnly_Lambda_551_2f6ed::call(
                    (*this).eval_entry,
                    *k,
                    KnaMap_PropertyKey_959f_LeafNode::value(*leaf, i),
                    rhs_val_ptr,
                )
            } else {
                (*(*this).keep_lhs_only).call_PropertyKey_3f9c(k, KnaMap_PropertyKey_959f_LeafNode::value(*leaf, i))
            };
            if keep {
                if write_idx != i {
                    pair_PropertyKey_809d::op_assign(
                        KnaMap_PropertyKey_959f_LeafNode::entries(*leaf).add(write_idx),
                        KnaMap_PropertyKey_959f_LeafNode::entries(*leaf).add(i),
                    );
                }
                write_idx = write_idx.wrapping_add(1);
            }
        }
        if !unshared && write_idx > 0 && write_idx < old_count {
            maglev_KnaMap_PropertyKey_959f_DestructivelyMergeWith_Lambda_ref_NeverKeepLhsOnly_Lambda_694_11bf5::call(
                unshare_fn, leaf,
            );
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
            let k: *const PropertyKey = KnaMap_PropertyKey_959f_LeafNode::key(*leaf, i);
            while KnaMap_PropertyKey_959f_const_iterator::op_ne((*this).rhs_it, (*this).rhs_end)
                && (*KnaMap_PropertyKey_959f_const_iterator::op_arrow((*this).rhs_it)).first.op_lt(*k)
            {
                KnaMap_PropertyKey_959f_const_iterator::op_inc((*this).rhs_it);
            }
            let has_rhs: bool = KnaMap_PropertyKey_959f_const_iterator::op_ne((*this).rhs_it, (*this).rhs_end)
                && (*KnaMap_PropertyKey_959f_const_iterator::op_arrow((*this).rhs_it)).first.op_eq(*k);
            let rhs_val_ptr: *const KnaMap_ValueNode_ptr_ValueNode_ptr = if has_rhs {
                &raw const (*KnaMap_PropertyKey_959f_const_iterator::op_arrow((*this).rhs_it)).second
            } else {
                std::ptr::null::<KnaMap_ValueNode_ptr_ValueNode_ptr>()
            };
            if has_rhs {
                KnaMap_PropertyKey_959f_const_iterator::op_inc((*this).rhs_it);
            }
            if !unshared {
                let mut temp_val =
                    KnaMap_ValueNode_ptr_ValueNode_ptr::maglev_new_KnaMap_ValueNode_ptr_ValueNode_ptr_ref_69ec0(
                        KnaMap_PropertyKey_959f_LeafNode::value(*leaf, i),
                    );
                let _temp_val = rt::guard(&raw mut temp_val);
                let keep: bool = if has_rhs {
                    KnaMap_PropertyKey_959f_DestructivelyMergeWith_Lambda_ref_Lambda_ref_Lambda_551::call(
                        (*this).eval_entry,
                        *k,
                        &raw mut temp_val,
                        rhs_val_ptr,
                    )
                } else {
                    KnownNodeAspects_MergeForLoop_Lambda_387::call((*this).keep_lhs_only, *k, &raw mut temp_val)
                };
                if !keep {
                    continue;
                }
                if write_idx == i
                    && KnaMap_PropertyKey_959f::ValueEquals(
                        &raw const temp_val,
                        KnaMap_PropertyKey_959f_LeafNode::value(*leaf, i),
                    )
                {
                    write_idx = write_idx.wrapping_add(1);
                    continue;
                }
                KnaMap_PropertyKey_959f_DestructivelyMergeWith_Lambda_ref_Lambda_ref_Lambda_638::call(unshare_fn, leaf);
                unshared = true;
                if write_idx != i {
                    (*KnaMap_PropertyKey_959f_LeafNode::entries(*leaf).add(write_idx)).first =
                        *KnaMap_PropertyKey_959f_LeafNode::key(*leaf, i);
                }
                KnaMap_ValueNode_ptr_ValueNode_ptr::op_assign(
                    KnaMap_PropertyKey_959f_LeafNode::value(*leaf, write_idx),
                    &raw mut temp_val,
                );
                write_idx = write_idx.wrapping_add(1);
                continue;
            }
            let keep: bool = if has_rhs {
                KnaMap_PropertyKey_959f_DestructivelyMergeWith_Lambda_ref_Lambda_ref_Lambda_551::call(
                    (*this).eval_entry,
                    *k,
                    KnaMap_PropertyKey_959f_LeafNode::value(*leaf, i),
                    rhs_val_ptr,
                )
            } else {
                KnownNodeAspects_MergeForLoop_Lambda_387::call(
                    (*this).keep_lhs_only,
                    *k,
                    KnaMap_PropertyKey_959f_LeafNode::value(*leaf, i),
                )
            };
            if keep {
                if write_idx != i {
                    pair_PropertyKey_809d::op_assign(
                        KnaMap_PropertyKey_959f_LeafNode::entries(*leaf).add(write_idx),
                        KnaMap_PropertyKey_959f_LeafNode::entries(*leaf).add(i),
                    );
                }
                write_idx = write_idx.wrapping_add(1);
            }
        }
        if !unshared && write_idx > 0 && write_idx < old_count {
            KnaMap_PropertyKey_959f_DestructivelyMergeWith_Lambda_ref_Lambda_ref_Lambda_638::call(unshare_fn, leaf);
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
            let k: *const PropertyKey = KnaMap_PropertyKey_959f_LeafNode::key(*leaf, i);
            while KnaMap_PropertyKey_959f_const_iterator::op_ne((*this).rhs_it, (*this).rhs_end)
                && (*KnaMap_PropertyKey_959f_const_iterator::op_arrow((*this).rhs_it)).first.op_lt(*k)
            {
                KnaMap_PropertyKey_959f_const_iterator::op_inc((*this).rhs_it);
            }
            let has_rhs: bool = KnaMap_PropertyKey_959f_const_iterator::op_ne((*this).rhs_it, (*this).rhs_end)
                && (*KnaMap_PropertyKey_959f_const_iterator::op_arrow((*this).rhs_it)).first.op_eq(*k);
            let rhs_val_ptr: *const KnaMap_ValueNode_ptr_ValueNode_ptr = if has_rhs {
                &raw const (*KnaMap_PropertyKey_959f_const_iterator::op_arrow((*this).rhs_it)).second
            } else {
                std::ptr::null::<KnaMap_ValueNode_ptr_ValueNode_ptr>()
            };
            if has_rhs {
                KnaMap_PropertyKey_959f_const_iterator::op_inc((*this).rhs_it);
            }
            if !unshared {
                let mut temp_val =
                    KnaMap_ValueNode_ptr_ValueNode_ptr::maglev_new_KnaMap_ValueNode_ptr_ValueNode_ptr_ref_69ec0(
                        KnaMap_PropertyKey_959f_LeafNode::value(*leaf, i),
                    );
                let _temp_val = rt::guard(&raw mut temp_val);
                let keep: bool = if has_rhs {
                    KnaMap_PropertyKey_959f_DestructivelyMergeWith_Lambda_ref_Lambda_ref_Lambda_551::call(
                        (*this).eval_entry,
                        *k,
                        &raw mut temp_val,
                        rhs_val_ptr,
                    )
                } else {
                    KnownNodeAspects_MergeForLoop_Lambda_387::call((*this).keep_lhs_only, *k, &raw mut temp_val)
                };
                if !keep {
                    continue;
                }
                if write_idx == i
                    && KnaMap_PropertyKey_959f::ValueEquals(
                        &raw const temp_val,
                        KnaMap_PropertyKey_959f_LeafNode::value(*leaf, i),
                    )
                {
                    write_idx = write_idx.wrapping_add(1);
                    continue;
                }
                KnaMap_PropertyKey_959f_DestructivelyMergeWith_Lambda_ref_Lambda_ref_Lambda_694::call(unshare_fn, leaf);
                unshared = true;
                if write_idx != i {
                    (*KnaMap_PropertyKey_959f_LeafNode::entries(*leaf).add(write_idx)).first =
                        *KnaMap_PropertyKey_959f_LeafNode::key(*leaf, i);
                }
                KnaMap_ValueNode_ptr_ValueNode_ptr::op_assign(
                    KnaMap_PropertyKey_959f_LeafNode::value(*leaf, write_idx),
                    &raw mut temp_val,
                );
                write_idx = write_idx.wrapping_add(1);
                continue;
            }
            let keep: bool = if has_rhs {
                KnaMap_PropertyKey_959f_DestructivelyMergeWith_Lambda_ref_Lambda_ref_Lambda_551::call(
                    (*this).eval_entry,
                    *k,
                    KnaMap_PropertyKey_959f_LeafNode::value(*leaf, i),
                    rhs_val_ptr,
                )
            } else {
                KnownNodeAspects_MergeForLoop_Lambda_387::call(
                    (*this).keep_lhs_only,
                    *k,
                    KnaMap_PropertyKey_959f_LeafNode::value(*leaf, i),
                )
            };
            if keep {
                if write_idx != i {
                    pair_PropertyKey_809d::op_assign(
                        KnaMap_PropertyKey_959f_LeafNode::entries(*leaf).add(write_idx),
                        KnaMap_PropertyKey_959f_LeafNode::entries(*leaf).add(i),
                    );
                }
                write_idx = write_idx.wrapping_add(1);
            }
        }
        if !unshared && write_idx > 0 && write_idx < old_count {
            KnaMap_PropertyKey_959f_DestructivelyMergeWith_Lambda_ref_Lambda_ref_Lambda_694::call(unshare_fn, leaf);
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
            let k: *const *mut ValueNode = KnaMap_ValueNode_ptr_NodeInfo_LeafNode::key(*leaf, i);
            while KnaMap_ValueNode_ptr_NodeInfo_const_iterator::op_ne((*this).rhs_it, (*this).rhs_end)
                && (*KnaMap_ValueNode_ptr_NodeInfo_const_iterator::op_arrow((*this).rhs_it)).first < *k
            {
                KnaMap_ValueNode_ptr_NodeInfo_const_iterator::op_inc((*this).rhs_it);
            }
            let has_rhs: bool = KnaMap_ValueNode_ptr_NodeInfo_const_iterator::op_ne((*this).rhs_it, (*this).rhs_end)
                && (*KnaMap_ValueNode_ptr_NodeInfo_const_iterator::op_arrow((*this).rhs_it)).first == *k;
            let rhs_val_ptr: *const NodeInfo = if has_rhs {
                &raw const (*KnaMap_ValueNode_ptr_NodeInfo_const_iterator::op_arrow((*this).rhs_it)).second
            } else {
                std::ptr::null::<NodeInfo>()
            };
            if has_rhs {
                KnaMap_ValueNode_ptr_NodeInfo_const_iterator::op_inc((*this).rhs_it);
            }
            if !has_rhs {
                continue;
            }
            if !unshared {
                let mut temp_val = *KnaMap_ValueNode_ptr_NodeInfo_LeafNode::value(*leaf, i);
                let keep: bool = if has_rhs {
                    KnaMap_ValueNode_ptr_NodeInfo_DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_Lambda_551::call(
                        (*this).eval_entry,
                        *k,
                        &raw mut temp_val,
                        rhs_val_ptr,
                    )
                } else {
                    (*(*this).keep_lhs_only).call_ValueNode_ptr_NodeInfo(k, &raw mut temp_val)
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
                KnaMap_ValueNode_ptr_NodeInfo_DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_Lambda_638::call(
                    unshare_fn, leaf,
                );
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
                KnaMap_ValueNode_ptr_NodeInfo_DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_Lambda_551::call(
                    (*this).eval_entry,
                    *k,
                    KnaMap_ValueNode_ptr_NodeInfo_LeafNode::value(*leaf, i),
                    rhs_val_ptr,
                )
            } else {
                (*(*this).keep_lhs_only)
                    .call_ValueNode_ptr_NodeInfo(k, KnaMap_ValueNode_ptr_NodeInfo_LeafNode::value(*leaf, i))
            };
            if keep {
                if write_idx != i {
                    pair_ValueNode_ptr_NodeInfo::op_assign(
                        KnaMap_ValueNode_ptr_NodeInfo_LeafNode::entries(*leaf).add(write_idx),
                        KnaMap_ValueNode_ptr_NodeInfo_LeafNode::entries(*leaf).add(i),
                    );
                }
                write_idx = write_idx.wrapping_add(1);
            }
        }
        if !unshared && write_idx > 0 && write_idx < old_count {
            KnaMap_ValueNode_ptr_NodeInfo_DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_Lambda_638::call(
                unshare_fn, leaf,
            );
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
            let k: *const *mut ValueNode = KnaMap_ValueNode_ptr_NodeInfo_LeafNode::key(*leaf, i);
            while KnaMap_ValueNode_ptr_NodeInfo_const_iterator::op_ne((*this).rhs_it, (*this).rhs_end)
                && (*KnaMap_ValueNode_ptr_NodeInfo_const_iterator::op_arrow((*this).rhs_it)).first < *k
            {
                KnaMap_ValueNode_ptr_NodeInfo_const_iterator::op_inc((*this).rhs_it);
            }
            let has_rhs: bool = KnaMap_ValueNode_ptr_NodeInfo_const_iterator::op_ne((*this).rhs_it, (*this).rhs_end)
                && (*KnaMap_ValueNode_ptr_NodeInfo_const_iterator::op_arrow((*this).rhs_it)).first == *k;
            let rhs_val_ptr: *const NodeInfo = if has_rhs {
                &raw const (*KnaMap_ValueNode_ptr_NodeInfo_const_iterator::op_arrow((*this).rhs_it)).second
            } else {
                std::ptr::null::<NodeInfo>()
            };
            if has_rhs {
                KnaMap_ValueNode_ptr_NodeInfo_const_iterator::op_inc((*this).rhs_it);
            }
            if !has_rhs {
                continue;
            }
            if !unshared {
                let mut temp_val = *KnaMap_ValueNode_ptr_NodeInfo_LeafNode::value(*leaf, i);
                let keep: bool = if has_rhs {
                    KnaMap_ValueNode_ptr_NodeInfo_DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_Lambda_551::call(
                        (*this).eval_entry,
                        *k,
                        &raw mut temp_val,
                        rhs_val_ptr,
                    )
                } else {
                    (*(*this).keep_lhs_only).call_ValueNode_ptr_NodeInfo(k, &raw mut temp_val)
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
                KnaMap_ValueNode_ptr_NodeInfo_DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_Lambda_694::call(
                    unshare_fn, leaf,
                );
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
                KnaMap_ValueNode_ptr_NodeInfo_DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_Lambda_551::call(
                    (*this).eval_entry,
                    *k,
                    KnaMap_ValueNode_ptr_NodeInfo_LeafNode::value(*leaf, i),
                    rhs_val_ptr,
                )
            } else {
                (*(*this).keep_lhs_only)
                    .call_ValueNode_ptr_NodeInfo(k, KnaMap_ValueNode_ptr_NodeInfo_LeafNode::value(*leaf, i))
            };
            if keep {
                if write_idx != i {
                    pair_ValueNode_ptr_NodeInfo::op_assign(
                        KnaMap_ValueNode_ptr_NodeInfo_LeafNode::entries(*leaf).add(write_idx),
                        KnaMap_ValueNode_ptr_NodeInfo_LeafNode::entries(*leaf).add(i),
                    );
                }
                write_idx = write_idx.wrapping_add(1);
            }
        }
        if !unshared && write_idx > 0 && write_idx < old_count {
            KnaMap_ValueNode_ptr_NodeInfo_DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_Lambda_694::call(
                unshare_fn, leaf,
            );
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
            let k: *const *mut ValueNode = KnaMap_ValueNode_ptr_ValueNode_ptr_LeafNode::key(*leaf, i);
            while KnaMap_ValueNode_ptr_ValueNode_ptr_const_iterator::op_ne((*this).rhs_it, (*this).rhs_end)
                && (*KnaMap_ValueNode_ptr_ValueNode_ptr_const_iterator::op_arrow((*this).rhs_it)).first < *k
            {
                KnaMap_ValueNode_ptr_ValueNode_ptr_const_iterator::op_inc((*this).rhs_it);
            }
            let has_rhs: bool =
                KnaMap_ValueNode_ptr_ValueNode_ptr_const_iterator::op_ne((*this).rhs_it, (*this).rhs_end)
                    && (*KnaMap_ValueNode_ptr_ValueNode_ptr_const_iterator::op_arrow((*this).rhs_it)).first == *k;
            let rhs_val_ptr: *const *mut ValueNode = if has_rhs {
                &raw const (*KnaMap_ValueNode_ptr_ValueNode_ptr_const_iterator::op_arrow((*this).rhs_it)).second
            } else {
                std::ptr::null::<*mut ValueNode>()
            };
            if has_rhs {
                KnaMap_ValueNode_ptr_ValueNode_ptr_const_iterator::op_inc((*this).rhs_it);
            }
            if !has_rhs {
                continue;
            }
            if !unshared {
                let mut temp_val = *KnaMap_ValueNode_ptr_ValueNode_ptr_LeafNode::value(*leaf, i);
                let keep: bool = if has_rhs {
                    KnaMap_ValueNode_ptr_ValueNode_ptr_DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_Lambda_551::call(
                        (*this).eval_entry,
                        k,
                        &raw mut temp_val,
                        rhs_val_ptr,
                    )
                } else {
                    (*(*this).keep_lhs_only).call_ValueNode_ptr_ValueNode_ptr(k, &raw mut temp_val)
                };
                if !keep {
                    continue;
                }
                if write_idx == i
                    && KnaMap_ValueNode_ptr_ValueNode_ptr::ValueEquals(
                        temp_val,
                        *KnaMap_ValueNode_ptr_ValueNode_ptr_LeafNode::value(*leaf, i),
                    )
                {
                    write_idx = write_idx.wrapping_add(1);
                    continue;
                }
                KnaMap_ValueNode_ptr_ValueNode_ptr_DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_Lambda_638::call(
                    unshare_fn, leaf,
                );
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
                KnaMap_ValueNode_ptr_ValueNode_ptr_DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_Lambda_551::call(
                    (*this).eval_entry,
                    k,
                    KnaMap_ValueNode_ptr_ValueNode_ptr_LeafNode::value(*leaf, i),
                    rhs_val_ptr,
                )
            } else {
                (*(*this).keep_lhs_only)
                    .call_ValueNode_ptr_ValueNode_ptr(k, KnaMap_ValueNode_ptr_ValueNode_ptr_LeafNode::value(*leaf, i))
            };
            if keep {
                if write_idx != i {
                    pair_ValueNode_ptr_ValueNode_ptr::__Cr_op_assign_pair_ValueNode_ptr_ValueNode_ptr_ref_d7d35(
                        KnaMap_ValueNode_ptr_ValueNode_ptr_LeafNode::entries(*leaf).add(write_idx),
                        KnaMap_ValueNode_ptr_ValueNode_ptr_LeafNode::entries(*leaf).add(i),
                    );
                }
                write_idx = write_idx.wrapping_add(1);
            }
        }
        if !unshared && write_idx > 0 && write_idx < old_count {
            KnaMap_ValueNode_ptr_ValueNode_ptr_DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_Lambda_638::call(
                unshare_fn, leaf,
            );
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
            let k: *const *mut ValueNode = KnaMap_ValueNode_ptr_ValueNode_ptr_LeafNode::key(*leaf, i);
            while KnaMap_ValueNode_ptr_ValueNode_ptr_const_iterator::op_ne((*this).rhs_it, (*this).rhs_end)
                && (*KnaMap_ValueNode_ptr_ValueNode_ptr_const_iterator::op_arrow((*this).rhs_it)).first < *k
            {
                KnaMap_ValueNode_ptr_ValueNode_ptr_const_iterator::op_inc((*this).rhs_it);
            }
            let has_rhs: bool =
                KnaMap_ValueNode_ptr_ValueNode_ptr_const_iterator::op_ne((*this).rhs_it, (*this).rhs_end)
                    && (*KnaMap_ValueNode_ptr_ValueNode_ptr_const_iterator::op_arrow((*this).rhs_it)).first == *k;
            let rhs_val_ptr: *const *mut ValueNode = if has_rhs {
                &raw const (*KnaMap_ValueNode_ptr_ValueNode_ptr_const_iterator::op_arrow((*this).rhs_it)).second
            } else {
                std::ptr::null::<*mut ValueNode>()
            };
            if has_rhs {
                KnaMap_ValueNode_ptr_ValueNode_ptr_const_iterator::op_inc((*this).rhs_it);
            }
            if !has_rhs {
                continue;
            }
            if !unshared {
                let mut temp_val = *KnaMap_ValueNode_ptr_ValueNode_ptr_LeafNode::value(*leaf, i);
                let keep: bool = if has_rhs {
                    KnaMap_ValueNode_ptr_ValueNode_ptr_DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_Lambda_551::call(
                        (*this).eval_entry,
                        k,
                        &raw mut temp_val,
                        rhs_val_ptr,
                    )
                } else {
                    (*(*this).keep_lhs_only).call_ValueNode_ptr_ValueNode_ptr(k, &raw mut temp_val)
                };
                if !keep {
                    continue;
                }
                if write_idx == i
                    && KnaMap_ValueNode_ptr_ValueNode_ptr::ValueEquals(
                        temp_val,
                        *KnaMap_ValueNode_ptr_ValueNode_ptr_LeafNode::value(*leaf, i),
                    )
                {
                    write_idx = write_idx.wrapping_add(1);
                    continue;
                }
                KnaMap_ValueNode_ptr_ValueNode_ptr_DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_Lambda_694::call(
                    unshare_fn, leaf,
                );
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
                KnaMap_ValueNode_ptr_ValueNode_ptr_DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_Lambda_551::call(
                    (*this).eval_entry,
                    k,
                    KnaMap_ValueNode_ptr_ValueNode_ptr_LeafNode::value(*leaf, i),
                    rhs_val_ptr,
                )
            } else {
                (*(*this).keep_lhs_only)
                    .call_ValueNode_ptr_ValueNode_ptr(k, KnaMap_ValueNode_ptr_ValueNode_ptr_LeafNode::value(*leaf, i))
            };
            if keep {
                if write_idx != i {
                    pair_ValueNode_ptr_ValueNode_ptr::__Cr_op_assign_pair_ValueNode_ptr_ValueNode_ptr_ref_d7d35(
                        KnaMap_ValueNode_ptr_ValueNode_ptr_LeafNode::entries(*leaf).add(write_idx),
                        KnaMap_ValueNode_ptr_ValueNode_ptr_LeafNode::entries(*leaf).add(i),
                    );
                }
                write_idx = write_idx.wrapping_add(1);
            }
        }
        if !unshared && write_idx > 0 && write_idx < old_count {
            KnaMap_ValueNode_ptr_ValueNode_ptr_DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_Lambda_694::call(
                unshare_fn, leaf,
            );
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
            let k: *const *mut ValueNode = KnaMap_ValueNode_ptr_ValueNode_ptr_LeafNode::key(*leaf, i);
            while KnaMap_ValueNode_ptr_ValueNode_ptr_const_iterator::op_ne((*this).rhs_it, (*this).rhs_end)
                && (*KnaMap_ValueNode_ptr_ValueNode_ptr_const_iterator::op_arrow((*this).rhs_it)).first < *k
            {
                KnaMap_ValueNode_ptr_ValueNode_ptr_const_iterator::op_inc((*this).rhs_it);
            }
            let has_rhs: bool =
                KnaMap_ValueNode_ptr_ValueNode_ptr_const_iterator::op_ne((*this).rhs_it, (*this).rhs_end)
                    && (*KnaMap_ValueNode_ptr_ValueNode_ptr_const_iterator::op_arrow((*this).rhs_it)).first == *k;
            let rhs_val_ptr: *const *mut ValueNode = if has_rhs {
                &raw const (*KnaMap_ValueNode_ptr_ValueNode_ptr_const_iterator::op_arrow((*this).rhs_it)).second
            } else {
                std::ptr::null::<*mut ValueNode>()
            };
            if has_rhs {
                KnaMap_ValueNode_ptr_ValueNode_ptr_const_iterator::op_inc((*this).rhs_it);
            }
            if !unshared {
                let mut temp_val = *KnaMap_ValueNode_ptr_ValueNode_ptr_LeafNode::value(*leaf, i);
                let keep: bool = if has_rhs {
                    KnaMap_ValueNode_ptr_ValueNode_ptr_DestructivelyMergeWith_Lambda_ref_Lambda_ref_Lambda_551::call(
                        (*this).eval_entry,
                        k,
                        &raw mut temp_val,
                        rhs_val_ptr,
                    )
                } else {
                    KnownNodeAspects_MergeForLoop_Lambda_371::call((*this).keep_lhs_only, *k, &raw mut temp_val)
                };
                if !keep {
                    continue;
                }
                if write_idx == i
                    && KnaMap_ValueNode_ptr_ValueNode_ptr::ValueEquals(
                        temp_val,
                        *KnaMap_ValueNode_ptr_ValueNode_ptr_LeafNode::value(*leaf, i),
                    )
                {
                    write_idx = write_idx.wrapping_add(1);
                    continue;
                }
                KnaMap_ValueNode_ptr_ValueNode_ptr_DestructivelyMergeWith_Lambda_ref_Lambda_ref_Lambda_638::call(
                    unshare_fn, leaf,
                );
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
                KnaMap_ValueNode_ptr_ValueNode_ptr_DestructivelyMergeWith_Lambda_ref_Lambda_ref_Lambda_551::call(
                    (*this).eval_entry,
                    k,
                    KnaMap_ValueNode_ptr_ValueNode_ptr_LeafNode::value(*leaf, i),
                    rhs_val_ptr,
                )
            } else {
                KnownNodeAspects_MergeForLoop_Lambda_371::call(
                    (*this).keep_lhs_only,
                    *k,
                    KnaMap_ValueNode_ptr_ValueNode_ptr_LeafNode::value(*leaf, i),
                )
            };
            if keep {
                if write_idx != i {
                    pair_ValueNode_ptr_ValueNode_ptr::__Cr_op_assign_pair_ValueNode_ptr_ValueNode_ptr_ref_d7d35(
                        KnaMap_ValueNode_ptr_ValueNode_ptr_LeafNode::entries(*leaf).add(write_idx),
                        KnaMap_ValueNode_ptr_ValueNode_ptr_LeafNode::entries(*leaf).add(i),
                    );
                }
                write_idx = write_idx.wrapping_add(1);
            }
        }
        if !unshared && write_idx > 0 && write_idx < old_count {
            KnaMap_ValueNode_ptr_ValueNode_ptr_DestructivelyMergeWith_Lambda_ref_Lambda_ref_Lambda_638::call(
                unshare_fn, leaf,
            );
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
            let k: *const *mut ValueNode = KnaMap_ValueNode_ptr_ValueNode_ptr_LeafNode::key(*leaf, i);
            while KnaMap_ValueNode_ptr_ValueNode_ptr_const_iterator::op_ne((*this).rhs_it, (*this).rhs_end)
                && (*KnaMap_ValueNode_ptr_ValueNode_ptr_const_iterator::op_arrow((*this).rhs_it)).first < *k
            {
                KnaMap_ValueNode_ptr_ValueNode_ptr_const_iterator::op_inc((*this).rhs_it);
            }
            let has_rhs: bool =
                KnaMap_ValueNode_ptr_ValueNode_ptr_const_iterator::op_ne((*this).rhs_it, (*this).rhs_end)
                    && (*KnaMap_ValueNode_ptr_ValueNode_ptr_const_iterator::op_arrow((*this).rhs_it)).first == *k;
            let rhs_val_ptr: *const *mut ValueNode = if has_rhs {
                &raw const (*KnaMap_ValueNode_ptr_ValueNode_ptr_const_iterator::op_arrow((*this).rhs_it)).second
            } else {
                std::ptr::null::<*mut ValueNode>()
            };
            if has_rhs {
                KnaMap_ValueNode_ptr_ValueNode_ptr_const_iterator::op_inc((*this).rhs_it);
            }
            if !unshared {
                let mut temp_val = *KnaMap_ValueNode_ptr_ValueNode_ptr_LeafNode::value(*leaf, i);
                let keep: bool = if has_rhs {
                    KnaMap_ValueNode_ptr_ValueNode_ptr_DestructivelyMergeWith_Lambda_ref_Lambda_ref_Lambda_551::call(
                        (*this).eval_entry,
                        k,
                        &raw mut temp_val,
                        rhs_val_ptr,
                    )
                } else {
                    KnownNodeAspects_MergeForLoop_Lambda_371::call((*this).keep_lhs_only, *k, &raw mut temp_val)
                };
                if !keep {
                    continue;
                }
                if write_idx == i
                    && KnaMap_ValueNode_ptr_ValueNode_ptr::ValueEquals(
                        temp_val,
                        *KnaMap_ValueNode_ptr_ValueNode_ptr_LeafNode::value(*leaf, i),
                    )
                {
                    write_idx = write_idx.wrapping_add(1);
                    continue;
                }
                KnaMap_ValueNode_ptr_ValueNode_ptr_DestructivelyMergeWith_Lambda_ref_Lambda_ref_Lambda_694::call(
                    unshare_fn, leaf,
                );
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
                KnaMap_ValueNode_ptr_ValueNode_ptr_DestructivelyMergeWith_Lambda_ref_Lambda_ref_Lambda_551::call(
                    (*this).eval_entry,
                    k,
                    KnaMap_ValueNode_ptr_ValueNode_ptr_LeafNode::value(*leaf, i),
                    rhs_val_ptr,
                )
            } else {
                KnownNodeAspects_MergeForLoop_Lambda_371::call(
                    (*this).keep_lhs_only,
                    *k,
                    KnaMap_ValueNode_ptr_ValueNode_ptr_LeafNode::value(*leaf, i),
                )
            };
            if keep {
                if write_idx != i {
                    pair_ValueNode_ptr_ValueNode_ptr::__Cr_op_assign_pair_ValueNode_ptr_ValueNode_ptr_ref_d7d35(
                        KnaMap_ValueNode_ptr_ValueNode_ptr_LeafNode::entries(*leaf).add(write_idx),
                        KnaMap_ValueNode_ptr_ValueNode_ptr_LeafNode::entries(*leaf).add(i),
                    );
                }
                write_idx = write_idx.wrapping_add(1);
            }
        }
        if !unshared && write_idx > 0 && write_idx < old_count {
            KnaMap_ValueNode_ptr_ValueNode_ptr_DestructivelyMergeWith_Lambda_ref_Lambda_ref_Lambda_694::call(
                unshare_fn, leaf,
            );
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
            let k: *const *mut ValueNode = KnaMap_ValueNode_ptr_ValueNode_ptr_LeafNode::key(*leaf, i);
            while KnaMap_ValueNode_ptr_ValueNode_ptr_const_iterator::op_ne((*this).rhs_it, (*this).rhs_end)
                && (*KnaMap_ValueNode_ptr_ValueNode_ptr_const_iterator::op_arrow((*this).rhs_it)).first < *k
            {
                KnaMap_ValueNode_ptr_ValueNode_ptr_const_iterator::op_inc((*this).rhs_it);
            }
            let has_rhs: bool =
                KnaMap_ValueNode_ptr_ValueNode_ptr_const_iterator::op_ne((*this).rhs_it, (*this).rhs_end)
                    && (*KnaMap_ValueNode_ptr_ValueNode_ptr_const_iterator::op_arrow((*this).rhs_it)).first == *k;
            let rhs_val_ptr: *const *mut ValueNode = if has_rhs {
                &raw const (*KnaMap_ValueNode_ptr_ValueNode_ptr_const_iterator::op_arrow((*this).rhs_it)).second
            } else {
                std::ptr::null::<*mut ValueNode>()
            };
            if has_rhs {
                KnaMap_ValueNode_ptr_ValueNode_ptr_const_iterator::op_inc((*this).rhs_it);
            }
            if !has_rhs {
                continue;
            }
            if !unshared {
                let mut temp_val = *KnaMap_ValueNode_ptr_ValueNode_ptr_LeafNode::value(*leaf, i);
                let keep: bool = if has_rhs {
                    KnaMap_ValueNode_ptr_ValueNode_ptr_DestructivelyMergeWith_DefaultMergeFunc_a509_Lambda_551::call(
                        (*this).eval_entry,
                        k,
                        &raw mut temp_val,
                        *rhs_val_ptr,
                    )
                } else {
                    (*(*this).keep_lhs_only).call_ValueNode_ptr_ValueNode_ptr(k, &raw mut temp_val)
                };
                if !keep {
                    continue;
                }
                if write_idx == i
                    && KnaMap_ValueNode_ptr_ValueNode_ptr::ValueEquals(
                        temp_val,
                        *KnaMap_ValueNode_ptr_ValueNode_ptr_LeafNode::value(*leaf, i),
                    )
                {
                    write_idx = write_idx.wrapping_add(1);
                    continue;
                }
                KnaMap_ValueNode_ptr_ValueNode_ptr_DestructivelyMergeWith_DefaultMergeFunc_a509_Lambda_638::call(
                    unshare_fn, leaf,
                );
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
                KnaMap_ValueNode_ptr_ValueNode_ptr_DestructivelyMergeWith_DefaultMergeFunc_a509_Lambda_551::call(
                    (*this).eval_entry,
                    k,
                    KnaMap_ValueNode_ptr_ValueNode_ptr_LeafNode::value(*leaf, i),
                    *rhs_val_ptr,
                )
            } else {
                (*(*this).keep_lhs_only)
                    .call_ValueNode_ptr_ValueNode_ptr(k, KnaMap_ValueNode_ptr_ValueNode_ptr_LeafNode::value(*leaf, i))
            };
            if keep {
                if write_idx != i {
                    pair_ValueNode_ptr_ValueNode_ptr::__Cr_op_assign_pair_ValueNode_ptr_ValueNode_ptr_ref_d7d35(
                        KnaMap_ValueNode_ptr_ValueNode_ptr_LeafNode::entries(*leaf).add(write_idx),
                        KnaMap_ValueNode_ptr_ValueNode_ptr_LeafNode::entries(*leaf).add(i),
                    );
                }
                write_idx = write_idx.wrapping_add(1);
            }
        }
        if !unshared && write_idx > 0 && write_idx < old_count {
            KnaMap_ValueNode_ptr_ValueNode_ptr_DestructivelyMergeWith_DefaultMergeFunc_a509_Lambda_638::call(
                unshare_fn, leaf,
            );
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
            let k: *const *mut ValueNode = KnaMap_ValueNode_ptr_ValueNode_ptr_LeafNode::key(*leaf, i);
            while KnaMap_ValueNode_ptr_ValueNode_ptr_const_iterator::op_ne((*this).rhs_it, (*this).rhs_end)
                && (*KnaMap_ValueNode_ptr_ValueNode_ptr_const_iterator::op_arrow((*this).rhs_it)).first < *k
            {
                KnaMap_ValueNode_ptr_ValueNode_ptr_const_iterator::op_inc((*this).rhs_it);
            }
            let has_rhs: bool =
                KnaMap_ValueNode_ptr_ValueNode_ptr_const_iterator::op_ne((*this).rhs_it, (*this).rhs_end)
                    && (*KnaMap_ValueNode_ptr_ValueNode_ptr_const_iterator::op_arrow((*this).rhs_it)).first == *k;
            let rhs_val_ptr: *const *mut ValueNode = if has_rhs {
                &raw const (*KnaMap_ValueNode_ptr_ValueNode_ptr_const_iterator::op_arrow((*this).rhs_it)).second
            } else {
                std::ptr::null::<*mut ValueNode>()
            };
            if has_rhs {
                KnaMap_ValueNode_ptr_ValueNode_ptr_const_iterator::op_inc((*this).rhs_it);
            }
            if !has_rhs {
                continue;
            }
            if !unshared {
                let mut temp_val = *KnaMap_ValueNode_ptr_ValueNode_ptr_LeafNode::value(*leaf, i);
                let keep: bool = if has_rhs {
                    KnaMap_ValueNode_ptr_ValueNode_ptr_DestructivelyMergeWith_DefaultMergeFunc_a509_Lambda_551::call(
                        (*this).eval_entry,
                        k,
                        &raw mut temp_val,
                        *rhs_val_ptr,
                    )
                } else {
                    (*(*this).keep_lhs_only).call_ValueNode_ptr_ValueNode_ptr(k, &raw mut temp_val)
                };
                if !keep {
                    continue;
                }
                if write_idx == i
                    && KnaMap_ValueNode_ptr_ValueNode_ptr::ValueEquals(
                        temp_val,
                        *KnaMap_ValueNode_ptr_ValueNode_ptr_LeafNode::value(*leaf, i),
                    )
                {
                    write_idx = write_idx.wrapping_add(1);
                    continue;
                }
                KnaMap_ValueNode_ptr_ValueNode_ptr_DestructivelyMergeWith_DefaultMergeFunc_a509_Lambda_694::call(
                    unshare_fn, leaf,
                );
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
                KnaMap_ValueNode_ptr_ValueNode_ptr_DestructivelyMergeWith_DefaultMergeFunc_a509_Lambda_551::call(
                    (*this).eval_entry,
                    k,
                    KnaMap_ValueNode_ptr_ValueNode_ptr_LeafNode::value(*leaf, i),
                    *rhs_val_ptr,
                )
            } else {
                (*(*this).keep_lhs_only)
                    .call_ValueNode_ptr_ValueNode_ptr(k, KnaMap_ValueNode_ptr_ValueNode_ptr_LeafNode::value(*leaf, i))
            };
            if keep {
                if write_idx != i {
                    pair_ValueNode_ptr_ValueNode_ptr::__Cr_op_assign_pair_ValueNode_ptr_ValueNode_ptr_ref_d7d35(
                        KnaMap_ValueNode_ptr_ValueNode_ptr_LeafNode::entries(*leaf).add(write_idx),
                        KnaMap_ValueNode_ptr_ValueNode_ptr_LeafNode::entries(*leaf).add(i),
                    );
                }
                write_idx = write_idx.wrapping_add(1);
            }
        }
        if !unshared && write_idx > 0 && write_idx < old_count {
            KnaMap_ValueNode_ptr_ValueNode_ptr_DestructivelyMergeWith_DefaultMergeFunc_a509_Lambda_694::call(
                unshare_fn, leaf,
            );
        }
        write_idx
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct maglev_KnaMap_PropertyKey_959f_DestructivelyMergeWith_Lambda_ref_NeverKeepLhsOnly_Lambda_638_85217 {
    pub this_: *mut KnaMap_PropertyKey_959f,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct KnaMap_PropertyKey_959f_DestructivelyMergeWith_Lambda_ref_Lambda_ref_Lambda_638 {
    pub this_: *mut KnaMap_PropertyKey_959f,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct maglev_KnaMap_PropertyKey_959f_DestructivelyMergeWith_Lambda_ref_NeverKeepLhsOnly_Lambda_638_ecaa4 {
    pub this_: *mut KnaMap_PropertyKey_959f,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct KnaMap_u32_AvailableExpression_DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_Lambda_638 {
    pub this_: *mut KnaMap_u32_AvailableExpression,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct KnaMap_58f6_DestructivelyMergeWith_DefaultMergeFunc_882d_Lambda_638 {
    pub this_: *mut KnaMap_58f6,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct maglev_KnaMap_0f6e_DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_Lambda_638_fc358 {
    pub this_: *mut KnaMap_0f6e,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct maglev_KnaMap_0f6e_DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_Lambda_638_32bfe {
    pub this_: *mut KnaMap_0f6e,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct KnaMap_0f6e_DestructivelyMergeWith_DefaultMergeFunc_99da_Lambda_638 {
    pub this_: *mut KnaMap_0f6e,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct KnaMap_ValueNode_ptr_ValueNode_ptr_DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_Lambda_638 {
    pub this_: *mut KnaMap_ValueNode_ptr_ValueNode_ptr,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct KnaMap_ValueNode_ptr_ValueNode_ptr_DestructivelyMergeWith_DefaultMergeFunc_a509_Lambda_638 {
    pub this_: *mut KnaMap_ValueNode_ptr_ValueNode_ptr,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct KnaMap_ValueNode_ptr_ValueNode_ptr_DestructivelyMergeWith_Lambda_ref_Lambda_ref_Lambda_638 {
    pub this_: *mut KnaMap_ValueNode_ptr_ValueNode_ptr,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct KnaMap_ValueNode_ptr_NodeInfo_DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_Lambda_638 {
    pub this_: *mut KnaMap_ValueNode_ptr_NodeInfo,
}

impl KnaMap_58f6_DestructivelyMergeWith_DefaultMergeFunc_882d_Lambda_638 {
    #[inline]
    pub unsafe fn call(this: *const Self, l: *mut *mut KnaMap_58f6_LeafNode) {
        *l = KnaMap_58f6::UnshareLeaf((*this).this_, *l);
        (*(*this).this_).root_ = *l as *mut KnaMap_58f6_TreeNodeBase;
    }
}

impl maglev_KnaMap_0f6e_DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_Lambda_638_fc358 {
    #[inline]
    pub unsafe fn call(this: *const Self, l: *mut *mut KnaMap_0f6e_LeafNode) {
        *l = KnaMap_0f6e::UnshareLeaf((*this).this_, *l);
        (*(*this).this_).root_ = *l as *mut KnaMap_0f6e_TreeNodeBase;
    }
}

impl maglev_KnaMap_0f6e_DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_Lambda_638_32bfe {
    #[inline]
    pub unsafe fn call(this: *const Self, l: *mut *mut KnaMap_0f6e_LeafNode) {
        *l = KnaMap_0f6e::UnshareLeaf((*this).this_, *l);
        (*(*this).this_).root_ = *l as *mut KnaMap_0f6e_TreeNodeBase;
    }
}

impl KnaMap_0f6e_DestructivelyMergeWith_DefaultMergeFunc_99da_Lambda_638 {
    #[inline]
    pub unsafe fn call(this: *const Self, l: *mut *mut KnaMap_0f6e_LeafNode) {
        *l = KnaMap_0f6e::UnshareLeaf((*this).this_, *l);
        (*(*this).this_).root_ = *l as *mut KnaMap_0f6e_TreeNodeBase;
    }
}

impl KnaMap_u32_AvailableExpression_DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_Lambda_638 {
    #[inline]
    pub unsafe fn call(this: *const Self, l: *mut *mut KnaMap_u32_AvailableExpression_LeafNode) {
        *l = KnaMap_u32_AvailableExpression::UnshareLeaf((*this).this_, *l);
        (*(*this).this_).root_ = *l as *mut KnaMap_u32_AvailableExpression_TreeNodeBase;
    }
}

impl maglev_KnaMap_PropertyKey_959f_DestructivelyMergeWith_Lambda_ref_NeverKeepLhsOnly_Lambda_638_ecaa4 {
    #[inline]
    pub unsafe fn call(this: *const Self, l: *mut *mut KnaMap_PropertyKey_959f_LeafNode) {
        *l = KnaMap_PropertyKey_959f::UnshareLeaf((*this).this_, *l);
        (*(*this).this_).root_ = *l as *mut KnaMap_PropertyKey_959f_TreeNodeBase;
    }
}

impl maglev_KnaMap_PropertyKey_959f_DestructivelyMergeWith_Lambda_ref_NeverKeepLhsOnly_Lambda_638_85217 {
    #[inline]
    pub unsafe fn call(this: *const Self, l: *mut *mut KnaMap_PropertyKey_959f_LeafNode) {
        *l = KnaMap_PropertyKey_959f::UnshareLeaf((*this).this_, *l);
        (*(*this).this_).root_ = *l as *mut KnaMap_PropertyKey_959f_TreeNodeBase;
    }
}

impl KnaMap_PropertyKey_959f_DestructivelyMergeWith_Lambda_ref_Lambda_ref_Lambda_638 {
    #[inline]
    pub unsafe fn call(this: *const Self, l: *mut *mut KnaMap_PropertyKey_959f_LeafNode) {
        *l = KnaMap_PropertyKey_959f::UnshareLeaf((*this).this_, *l);
        (*(*this).this_).root_ = *l as *mut KnaMap_PropertyKey_959f_TreeNodeBase;
    }
}

impl KnaMap_ValueNode_ptr_NodeInfo_DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_Lambda_638 {
    #[inline]
    pub unsafe fn call(this: *const Self, l: *mut *mut KnaMap_ValueNode_ptr_NodeInfo_LeafNode) {
        *l = KnaMap_ValueNode_ptr_NodeInfo::UnshareLeaf((*this).this_, *l);
        (*(*this).this_).root_ = *l as *mut KnaMap_ValueNode_ptr_NodeInfo_TreeNodeBase;
    }
}

impl KnaMap_ValueNode_ptr_ValueNode_ptr_DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_Lambda_638 {
    #[inline]
    pub unsafe fn call(this: *const Self, l: *mut *mut KnaMap_ValueNode_ptr_ValueNode_ptr_LeafNode) {
        *l = KnaMap_ValueNode_ptr_ValueNode_ptr::UnshareLeaf((*this).this_, *l);
        (*(*this).this_).root_ = *l as *mut KnaMap_ValueNode_ptr_ValueNode_ptr_TreeNodeBase;
    }
}

impl KnaMap_ValueNode_ptr_ValueNode_ptr_DestructivelyMergeWith_Lambda_ref_Lambda_ref_Lambda_638 {
    #[inline]
    pub unsafe fn call(this: *const Self, l: *mut *mut KnaMap_ValueNode_ptr_ValueNode_ptr_LeafNode) {
        *l = KnaMap_ValueNode_ptr_ValueNode_ptr::UnshareLeaf((*this).this_, *l);
        (*(*this).this_).root_ = *l as *mut KnaMap_ValueNode_ptr_ValueNode_ptr_TreeNodeBase;
    }
}

impl KnaMap_ValueNode_ptr_ValueNode_ptr_DestructivelyMergeWith_DefaultMergeFunc_a509_Lambda_638 {
    #[inline]
    pub unsafe fn call(this: *const Self, l: *mut *mut KnaMap_ValueNode_ptr_ValueNode_ptr_LeafNode) {
        *l = KnaMap_ValueNode_ptr_ValueNode_ptr::UnshareLeaf((*this).this_, *l);
        (*(*this).this_).root_ = *l as *mut KnaMap_ValueNode_ptr_ValueNode_ptr_TreeNodeBase;
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct KnaMap_58f6_DestructivelyMergeWith_DefaultMergeFunc_882d_Lambda_662 {
    pub tree_detached: *mut bool,
    pub old_leaves: *mut base_SmallVector_LeafNode_ptr_64_7c312,
    pub this_: *mut KnaMap_58f6,
    pub out_leaves: *mut base_SmallVector_LeafNode_ptr_64_7c312,
    pub leaf_idx: *mut usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct KnaMap_ValueNode_ptr_NodeInfo_DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_Lambda_662 {
    pub tree_detached: *mut bool,
    pub old_leaves: *mut base_SmallVector_LeafNode_ptr_64_f7774,
    pub this_: *mut KnaMap_ValueNode_ptr_NodeInfo,
    pub out_leaves: *mut base_SmallVector_LeafNode_ptr_64_f7774,
    pub leaf_idx: *mut usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct KnaMap_u32_AvailableExpression_DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_Lambda_662 {
    pub tree_detached: *mut bool,
    pub old_leaves: *mut base_SmallVector_LeafNode_ptr_64_007d7,
    pub this_: *mut KnaMap_u32_AvailableExpression,
    pub out_leaves: *mut base_SmallVector_LeafNode_ptr_64_007d7,
    pub leaf_idx: *mut usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct KnaMap_ValueNode_ptr_ValueNode_ptr_DestructivelyMergeWith_Lambda_ref_Lambda_ref_Lambda_662 {
    pub tree_detached: *mut bool,
    pub old_leaves: *mut base_SmallVector_LeafNode_ptr_64_c9620,
    pub this_: *mut KnaMap_ValueNode_ptr_ValueNode_ptr,
    pub out_leaves: *mut base_SmallVector_LeafNode_ptr_64_c9620,
    pub leaf_idx: *mut usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct KnaMap_ValueNode_ptr_ValueNode_ptr_DestructivelyMergeWith_DefaultMergeFunc_a509_Lambda_662 {
    pub tree_detached: *mut bool,
    pub old_leaves: *mut base_SmallVector_LeafNode_ptr_64_c9620,
    pub this_: *mut KnaMap_ValueNode_ptr_ValueNode_ptr,
    pub out_leaves: *mut base_SmallVector_LeafNode_ptr_64_c9620,
    pub leaf_idx: *mut usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct KnaMap_ValueNode_ptr_ValueNode_ptr_DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_Lambda_662 {
    pub tree_detached: *mut bool,
    pub old_leaves: *mut base_SmallVector_LeafNode_ptr_64_c9620,
    pub this_: *mut KnaMap_ValueNode_ptr_ValueNode_ptr,
    pub out_leaves: *mut base_SmallVector_LeafNode_ptr_64_c9620,
    pub leaf_idx: *mut usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct KnaMap_0f6e_DestructivelyMergeWith_DefaultMergeFunc_99da_Lambda_662 {
    pub tree_detached: *mut bool,
    pub old_leaves: *mut base_SmallVector_LeafNode_ptr_64_b908c,
    pub this_: *mut KnaMap_0f6e,
    pub out_leaves: *mut base_SmallVector_LeafNode_ptr_64_b908c,
    pub leaf_idx: *mut usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct maglev_KnaMap_0f6e_DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_Lambda_662_2a2c1 {
    pub tree_detached: *mut bool,
    pub old_leaves: *mut base_SmallVector_LeafNode_ptr_64_b908c,
    pub this_: *mut KnaMap_0f6e,
    pub out_leaves: *mut base_SmallVector_LeafNode_ptr_64_b908c,
    pub leaf_idx: *mut usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct maglev_KnaMap_0f6e_DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_Lambda_662_f92ea {
    pub tree_detached: *mut bool,
    pub old_leaves: *mut base_SmallVector_LeafNode_ptr_64_b908c,
    pub this_: *mut KnaMap_0f6e,
    pub out_leaves: *mut base_SmallVector_LeafNode_ptr_64_b908c,
    pub leaf_idx: *mut usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct maglev_KnaMap_PropertyKey_959f_DestructivelyMergeWith_Lambda_ref_NeverKeepLhsOnly_Lambda_662_2b440 {
    pub tree_detached: *mut bool,
    pub old_leaves: *mut base_SmallVector_LeafNode_ptr_64_7b5b8,
    pub this_: *mut KnaMap_PropertyKey_959f,
    pub out_leaves: *mut base_SmallVector_LeafNode_ptr_64_7b5b8,
    pub leaf_idx: *mut usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct maglev_KnaMap_PropertyKey_959f_DestructivelyMergeWith_Lambda_ref_NeverKeepLhsOnly_Lambda_662_e8162 {
    pub tree_detached: *mut bool,
    pub old_leaves: *mut base_SmallVector_LeafNode_ptr_64_7b5b8,
    pub this_: *mut KnaMap_PropertyKey_959f,
    pub out_leaves: *mut base_SmallVector_LeafNode_ptr_64_7b5b8,
    pub leaf_idx: *mut usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct KnaMap_PropertyKey_959f_DestructivelyMergeWith_Lambda_ref_Lambda_ref_Lambda_662 {
    pub tree_detached: *mut bool,
    pub old_leaves: *mut base_SmallVector_LeafNode_ptr_64_7b5b8,
    pub this_: *mut KnaMap_PropertyKey_959f,
    pub out_leaves: *mut base_SmallVector_LeafNode_ptr_64_7b5b8,
    pub leaf_idx: *mut usize,
}

impl KnaMap_58f6_DestructivelyMergeWith_DefaultMergeFunc_882d_Lambda_662 {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        if *(*this).tree_detached {
            return;
        }
        *(*this).tree_detached = true;
        for l in rt::values(
            base_SmallVector_LeafNode_ptr_64_7c312::begin((*this).old_leaves),
            base_SmallVector_LeafNode_ptr_64_7c312::end((*this).old_leaves),
        ) {
            KnaMap_58f6::AddRef(l as *mut KnaMap_58f6_TreeNodeBase);
        }
        KnaMap_58f6::Release((*this).this_, (*(*this).this_).root_);
        (*(*this).this_).root_ = std::ptr::null_mut::<KnaMap_58f6_TreeNodeBase>();
        base_SmallVector_LeafNode_ptr_64_7c312::reserve(
            (*this).out_leaves,
            base_SmallVector_LeafNode_ptr_64_7c312::size((*this).old_leaves),
        );
        let mut j: usize = 0;
        while j < *(*this).leaf_idx {
            base_SmallVector_LeafNode_ptr_64_7c312::push_back(
                (*this).out_leaves,
                *base_SmallVector_LeafNode_ptr_64_7c312::op_index((*this).old_leaves, j),
            );
            j = j.wrapping_add(1);
        }
    }
}

impl maglev_KnaMap_0f6e_DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_Lambda_662_2a2c1 {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        if *(*this).tree_detached {
            return;
        }
        *(*this).tree_detached = true;
        for l in rt::values(
            base_SmallVector_LeafNode_ptr_64_b908c::begin((*this).old_leaves),
            base_SmallVector_LeafNode_ptr_64_b908c::end((*this).old_leaves),
        ) {
            KnaMap_0f6e::AddRef(l as *mut KnaMap_0f6e_TreeNodeBase);
        }
        KnaMap_0f6e::Release((*this).this_, (*(*this).this_).root_);
        (*(*this).this_).root_ = std::ptr::null_mut::<KnaMap_0f6e_TreeNodeBase>();
        base_SmallVector_LeafNode_ptr_64_b908c::reserve(
            (*this).out_leaves,
            base_SmallVector_LeafNode_ptr_64_b908c::size((*this).old_leaves),
        );
        let mut j: usize = 0;
        while j < *(*this).leaf_idx {
            base_SmallVector_LeafNode_ptr_64_b908c::push_back(
                (*this).out_leaves,
                *base_SmallVector_LeafNode_ptr_64_b908c::op_index((*this).old_leaves, j),
            );
            j = j.wrapping_add(1);
        }
    }
}

impl maglev_KnaMap_0f6e_DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_Lambda_662_f92ea {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        if *(*this).tree_detached {
            return;
        }
        *(*this).tree_detached = true;
        for l in rt::values(
            base_SmallVector_LeafNode_ptr_64_b908c::begin((*this).old_leaves),
            base_SmallVector_LeafNode_ptr_64_b908c::end((*this).old_leaves),
        ) {
            KnaMap_0f6e::AddRef(l as *mut KnaMap_0f6e_TreeNodeBase);
        }
        KnaMap_0f6e::Release((*this).this_, (*(*this).this_).root_);
        (*(*this).this_).root_ = std::ptr::null_mut::<KnaMap_0f6e_TreeNodeBase>();
        base_SmallVector_LeafNode_ptr_64_b908c::reserve(
            (*this).out_leaves,
            base_SmallVector_LeafNode_ptr_64_b908c::size((*this).old_leaves),
        );
        let mut j: usize = 0;
        while j < *(*this).leaf_idx {
            base_SmallVector_LeafNode_ptr_64_b908c::push_back(
                (*this).out_leaves,
                *base_SmallVector_LeafNode_ptr_64_b908c::op_index((*this).old_leaves, j),
            );
            j = j.wrapping_add(1);
        }
    }
}

impl KnaMap_0f6e_DestructivelyMergeWith_DefaultMergeFunc_99da_Lambda_662 {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        if *(*this).tree_detached {
            return;
        }
        *(*this).tree_detached = true;
        for l in rt::values(
            base_SmallVector_LeafNode_ptr_64_b908c::begin((*this).old_leaves),
            base_SmallVector_LeafNode_ptr_64_b908c::end((*this).old_leaves),
        ) {
            KnaMap_0f6e::AddRef(l as *mut KnaMap_0f6e_TreeNodeBase);
        }
        KnaMap_0f6e::Release((*this).this_, (*(*this).this_).root_);
        (*(*this).this_).root_ = std::ptr::null_mut::<KnaMap_0f6e_TreeNodeBase>();
        base_SmallVector_LeafNode_ptr_64_b908c::reserve(
            (*this).out_leaves,
            base_SmallVector_LeafNode_ptr_64_b908c::size((*this).old_leaves),
        );
        let mut j: usize = 0;
        while j < *(*this).leaf_idx {
            base_SmallVector_LeafNode_ptr_64_b908c::push_back(
                (*this).out_leaves,
                *base_SmallVector_LeafNode_ptr_64_b908c::op_index((*this).old_leaves, j),
            );
            j = j.wrapping_add(1);
        }
    }
}

impl KnaMap_u32_AvailableExpression_DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_Lambda_662 {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        if *(*this).tree_detached {
            return;
        }
        *(*this).tree_detached = true;
        for l in rt::values(
            base_SmallVector_LeafNode_ptr_64_007d7::begin((*this).old_leaves),
            base_SmallVector_LeafNode_ptr_64_007d7::end((*this).old_leaves),
        ) {
            KnaMap_u32_AvailableExpression::AddRef(l as *mut KnaMap_u32_AvailableExpression_TreeNodeBase);
        }
        KnaMap_u32_AvailableExpression::Release((*this).this_, (*(*this).this_).root_);
        (*(*this).this_).root_ = std::ptr::null_mut::<KnaMap_u32_AvailableExpression_TreeNodeBase>();
        base_SmallVector_LeafNode_ptr_64_007d7::reserve(
            (*this).out_leaves,
            base_SmallVector_LeafNode_ptr_64_007d7::size((*this).old_leaves),
        );
        let mut j: usize = 0;
        while j < *(*this).leaf_idx {
            base_SmallVector_LeafNode_ptr_64_007d7::push_back(
                (*this).out_leaves,
                *base_SmallVector_LeafNode_ptr_64_007d7::op_index((*this).old_leaves, j),
            );
            j = j.wrapping_add(1);
        }
    }
}

impl maglev_KnaMap_PropertyKey_959f_DestructivelyMergeWith_Lambda_ref_NeverKeepLhsOnly_Lambda_662_e8162 {
    #[inline]
    pub unsafe fn call(this: *const Self) {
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
        KnaMap_PropertyKey_959f::Release((*this).this_, (*(*this).this_).root_);
        (*(*this).this_).root_ = std::ptr::null_mut::<KnaMap_PropertyKey_959f_TreeNodeBase>();
        base_SmallVector_LeafNode_ptr_64_7b5b8::reserve(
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

impl maglev_KnaMap_PropertyKey_959f_DestructivelyMergeWith_Lambda_ref_NeverKeepLhsOnly_Lambda_662_2b440 {
    #[inline]
    pub unsafe fn call(this: *const Self) {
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
        KnaMap_PropertyKey_959f::Release((*this).this_, (*(*this).this_).root_);
        (*(*this).this_).root_ = std::ptr::null_mut::<KnaMap_PropertyKey_959f_TreeNodeBase>();
        base_SmallVector_LeafNode_ptr_64_7b5b8::reserve(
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

impl KnaMap_PropertyKey_959f_DestructivelyMergeWith_Lambda_ref_Lambda_ref_Lambda_662 {
    #[inline]
    pub unsafe fn call(this: *const Self) {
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
        KnaMap_PropertyKey_959f::Release((*this).this_, (*(*this).this_).root_);
        (*(*this).this_).root_ = std::ptr::null_mut::<KnaMap_PropertyKey_959f_TreeNodeBase>();
        base_SmallVector_LeafNode_ptr_64_7b5b8::reserve(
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

impl KnaMap_ValueNode_ptr_NodeInfo_DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_Lambda_662 {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        if *(*this).tree_detached {
            return;
        }
        *(*this).tree_detached = true;
        for l in rt::values(
            base_SmallVector_LeafNode_ptr_64_f7774::begin((*this).old_leaves),
            base_SmallVector_LeafNode_ptr_64_f7774::end((*this).old_leaves),
        ) {
            KnaMap_ValueNode_ptr_NodeInfo::AddRef(l as *mut KnaMap_ValueNode_ptr_NodeInfo_TreeNodeBase);
        }
        KnaMap_ValueNode_ptr_NodeInfo::Release((*this).this_, (*(*this).this_).root_);
        (*(*this).this_).root_ = std::ptr::null_mut::<KnaMap_ValueNode_ptr_NodeInfo_TreeNodeBase>();
        base_SmallVector_LeafNode_ptr_64_f7774::reserve(
            (*this).out_leaves,
            base_SmallVector_LeafNode_ptr_64_f7774::size((*this).old_leaves),
        );
        let mut j: usize = 0;
        while j < *(*this).leaf_idx {
            base_SmallVector_LeafNode_ptr_64_f7774::push_back(
                (*this).out_leaves,
                *base_SmallVector_LeafNode_ptr_64_f7774::op_index((*this).old_leaves, j),
            );
            j = j.wrapping_add(1);
        }
    }
}

impl KnaMap_ValueNode_ptr_ValueNode_ptr_DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_Lambda_662 {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        if *(*this).tree_detached {
            return;
        }
        *(*this).tree_detached = true;
        for l in rt::values(
            base_SmallVector_LeafNode_ptr_64_c9620::begin((*this).old_leaves),
            base_SmallVector_LeafNode_ptr_64_c9620::end((*this).old_leaves),
        ) {
            KnaMap_ValueNode_ptr_ValueNode_ptr::AddRef(l as *mut KnaMap_ValueNode_ptr_ValueNode_ptr_TreeNodeBase);
        }
        KnaMap_ValueNode_ptr_ValueNode_ptr::Release((*this).this_, (*(*this).this_).root_);
        (*(*this).this_).root_ = std::ptr::null_mut::<KnaMap_ValueNode_ptr_ValueNode_ptr_TreeNodeBase>();
        base_SmallVector_LeafNode_ptr_64_c9620::reserve(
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

impl KnaMap_ValueNode_ptr_ValueNode_ptr_DestructivelyMergeWith_Lambda_ref_Lambda_ref_Lambda_662 {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        if *(*this).tree_detached {
            return;
        }
        *(*this).tree_detached = true;
        for l in rt::values(
            base_SmallVector_LeafNode_ptr_64_c9620::begin((*this).old_leaves),
            base_SmallVector_LeafNode_ptr_64_c9620::end((*this).old_leaves),
        ) {
            KnaMap_ValueNode_ptr_ValueNode_ptr::AddRef(l as *mut KnaMap_ValueNode_ptr_ValueNode_ptr_TreeNodeBase);
        }
        KnaMap_ValueNode_ptr_ValueNode_ptr::Release((*this).this_, (*(*this).this_).root_);
        (*(*this).this_).root_ = std::ptr::null_mut::<KnaMap_ValueNode_ptr_ValueNode_ptr_TreeNodeBase>();
        base_SmallVector_LeafNode_ptr_64_c9620::reserve(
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

impl KnaMap_ValueNode_ptr_ValueNode_ptr_DestructivelyMergeWith_DefaultMergeFunc_a509_Lambda_662 {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        if *(*this).tree_detached {
            return;
        }
        *(*this).tree_detached = true;
        for l in rt::values(
            base_SmallVector_LeafNode_ptr_64_c9620::begin((*this).old_leaves),
            base_SmallVector_LeafNode_ptr_64_c9620::end((*this).old_leaves),
        ) {
            KnaMap_ValueNode_ptr_ValueNode_ptr::AddRef(l as *mut KnaMap_ValueNode_ptr_ValueNode_ptr_TreeNodeBase);
        }
        KnaMap_ValueNode_ptr_ValueNode_ptr::Release((*this).this_, (*(*this).this_).root_);
        (*(*this).this_).root_ = std::ptr::null_mut::<KnaMap_ValueNode_ptr_ValueNode_ptr_TreeNodeBase>();
        base_SmallVector_LeafNode_ptr_64_c9620::reserve(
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
pub struct KnaMap_0f6e_DestructivelyMergeWith_DefaultMergeFunc_99da_Lambda_694 {
    pub ensure_detached: *mut KnaMap_0f6e_DestructivelyMergeWith_DefaultMergeFunc_99da_Lambda_662,
    pub this_: *mut KnaMap_0f6e,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct KnaMap_58f6_DestructivelyMergeWith_DefaultMergeFunc_882d_Lambda_694 {
    pub ensure_detached: *mut KnaMap_58f6_DestructivelyMergeWith_DefaultMergeFunc_882d_Lambda_662,
    pub this_: *mut KnaMap_58f6,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct KnaMap_ValueNode_ptr_ValueNode_ptr_DestructivelyMergeWith_Lambda_ref_Lambda_ref_Lambda_694 {
    pub ensure_detached:
        *mut KnaMap_ValueNode_ptr_ValueNode_ptr_DestructivelyMergeWith_Lambda_ref_Lambda_ref_Lambda_662,
    pub this_: *mut KnaMap_ValueNode_ptr_ValueNode_ptr,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct maglev_KnaMap_0f6e_DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_Lambda_694_f07af {
    pub ensure_detached: *mut maglev_KnaMap_0f6e_DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_Lambda_662_2a2c1,
    pub this_: *mut KnaMap_0f6e,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct KnaMap_ValueNode_ptr_ValueNode_ptr_DestructivelyMergeWith_DefaultMergeFunc_a509_Lambda_694 {
    pub ensure_detached:
        *mut KnaMap_ValueNode_ptr_ValueNode_ptr_DestructivelyMergeWith_DefaultMergeFunc_a509_Lambda_662,
    pub this_: *mut KnaMap_ValueNode_ptr_ValueNode_ptr,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct maglev_KnaMap_PropertyKey_959f_DestructivelyMergeWith_Lambda_ref_NeverKeepLhsOnly_Lambda_694_11bf5 {
    pub ensure_detached:
        *mut maglev_KnaMap_PropertyKey_959f_DestructivelyMergeWith_Lambda_ref_NeverKeepLhsOnly_Lambda_662_2b440,
    pub this_: *mut KnaMap_PropertyKey_959f,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct maglev_KnaMap_0f6e_DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_Lambda_694_4e87c {
    pub ensure_detached: *mut maglev_KnaMap_0f6e_DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_Lambda_662_f92ea,
    pub this_: *mut KnaMap_0f6e,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct maglev_KnaMap_PropertyKey_959f_DestructivelyMergeWith_Lambda_ref_NeverKeepLhsOnly_Lambda_694_0caf7 {
    pub ensure_detached:
        *mut maglev_KnaMap_PropertyKey_959f_DestructivelyMergeWith_Lambda_ref_NeverKeepLhsOnly_Lambda_662_e8162,
    pub this_: *mut KnaMap_PropertyKey_959f,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct KnaMap_ValueNode_ptr_ValueNode_ptr_DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_Lambda_694 {
    pub ensure_detached:
        *mut KnaMap_ValueNode_ptr_ValueNode_ptr_DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_Lambda_662,
    pub this_: *mut KnaMap_ValueNode_ptr_ValueNode_ptr,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct KnaMap_ValueNode_ptr_NodeInfo_DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_Lambda_694 {
    pub ensure_detached: *mut KnaMap_ValueNode_ptr_NodeInfo_DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_Lambda_662,
    pub this_: *mut KnaMap_ValueNode_ptr_NodeInfo,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct KnaMap_u32_AvailableExpression_DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_Lambda_694 {
    pub ensure_detached: *mut KnaMap_u32_AvailableExpression_DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_Lambda_662,
    pub this_: *mut KnaMap_u32_AvailableExpression,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct KnaMap_PropertyKey_959f_DestructivelyMergeWith_Lambda_ref_Lambda_ref_Lambda_694 {
    pub ensure_detached: *mut KnaMap_PropertyKey_959f_DestructivelyMergeWith_Lambda_ref_Lambda_ref_Lambda_662,
    pub this_: *mut KnaMap_PropertyKey_959f,
}

impl KnaMap_58f6_DestructivelyMergeWith_DefaultMergeFunc_882d_Lambda_694 {
    #[inline]
    pub unsafe fn call(this: *const Self, l: *mut *mut KnaMap_58f6_LeafNode) {
        KnaMap_58f6_DestructivelyMergeWith_DefaultMergeFunc_882d_Lambda_662::call((*this).ensure_detached);
        if (**l).base.ref_count > 1 {
            *l = KnaMap_58f6::UnshareLeaf((*this).this_, *l);
        }
    }
}

impl maglev_KnaMap_0f6e_DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_Lambda_694_f07af {
    #[inline]
    pub unsafe fn call(this: *const Self, l: *mut *mut KnaMap_0f6e_LeafNode) {
        maglev_KnaMap_0f6e_DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_Lambda_662_2a2c1::call(
            (*this).ensure_detached,
        );
        if (**l).base.ref_count > 1 {
            *l = KnaMap_0f6e::UnshareLeaf((*this).this_, *l);
        }
    }
}

impl maglev_KnaMap_0f6e_DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_Lambda_694_4e87c {
    #[inline]
    pub unsafe fn call(this: *const Self, l: *mut *mut KnaMap_0f6e_LeafNode) {
        maglev_KnaMap_0f6e_DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_Lambda_662_f92ea::call(
            (*this).ensure_detached,
        );
        if (**l).base.ref_count > 1 {
            *l = KnaMap_0f6e::UnshareLeaf((*this).this_, *l);
        }
    }
}

impl KnaMap_0f6e_DestructivelyMergeWith_DefaultMergeFunc_99da_Lambda_694 {
    #[inline]
    pub unsafe fn call(this: *const Self, l: *mut *mut KnaMap_0f6e_LeafNode) {
        KnaMap_0f6e_DestructivelyMergeWith_DefaultMergeFunc_99da_Lambda_662::call((*this).ensure_detached);
        if (**l).base.ref_count > 1 {
            *l = KnaMap_0f6e::UnshareLeaf((*this).this_, *l);
        }
    }
}

impl KnaMap_u32_AvailableExpression_DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_Lambda_694 {
    #[inline]
    pub unsafe fn call(this: *const Self, l: *mut *mut KnaMap_u32_AvailableExpression_LeafNode) {
        KnaMap_u32_AvailableExpression_DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_Lambda_662::call(
            (*this).ensure_detached,
        );
        if (**l).base.ref_count > 1 {
            *l = KnaMap_u32_AvailableExpression::UnshareLeaf((*this).this_, *l);
        }
    }
}

impl maglev_KnaMap_PropertyKey_959f_DestructivelyMergeWith_Lambda_ref_NeverKeepLhsOnly_Lambda_694_0caf7 {
    #[inline]
    pub unsafe fn call(this: *const Self, l: *mut *mut KnaMap_PropertyKey_959f_LeafNode) {
        maglev_KnaMap_PropertyKey_959f_DestructivelyMergeWith_Lambda_ref_NeverKeepLhsOnly_Lambda_662_e8162::call(
            (*this).ensure_detached,
        );
        if (**l).base.ref_count > 1 {
            *l = KnaMap_PropertyKey_959f::UnshareLeaf((*this).this_, *l);
        }
    }
}

impl maglev_KnaMap_PropertyKey_959f_DestructivelyMergeWith_Lambda_ref_NeverKeepLhsOnly_Lambda_694_11bf5 {
    #[inline]
    pub unsafe fn call(this: *const Self, l: *mut *mut KnaMap_PropertyKey_959f_LeafNode) {
        maglev_KnaMap_PropertyKey_959f_DestructivelyMergeWith_Lambda_ref_NeverKeepLhsOnly_Lambda_662_2b440::call(
            (*this).ensure_detached,
        );
        if (**l).base.ref_count > 1 {
            *l = KnaMap_PropertyKey_959f::UnshareLeaf((*this).this_, *l);
        }
    }
}

impl KnaMap_PropertyKey_959f_DestructivelyMergeWith_Lambda_ref_Lambda_ref_Lambda_694 {
    #[inline]
    pub unsafe fn call(this: *const Self, l: *mut *mut KnaMap_PropertyKey_959f_LeafNode) {
        KnaMap_PropertyKey_959f_DestructivelyMergeWith_Lambda_ref_Lambda_ref_Lambda_662::call((*this).ensure_detached);
        if (**l).base.ref_count > 1 {
            *l = KnaMap_PropertyKey_959f::UnshareLeaf((*this).this_, *l);
        }
    }
}

impl KnaMap_ValueNode_ptr_NodeInfo_DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_Lambda_694 {
    #[inline]
    pub unsafe fn call(this: *const Self, l: *mut *mut KnaMap_ValueNode_ptr_NodeInfo_LeafNode) {
        KnaMap_ValueNode_ptr_NodeInfo_DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_Lambda_662::call(
            (*this).ensure_detached,
        );
        if (**l).base.ref_count > 1 {
            *l = KnaMap_ValueNode_ptr_NodeInfo::UnshareLeaf((*this).this_, *l);
        }
    }
}

impl KnaMap_ValueNode_ptr_ValueNode_ptr_DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_Lambda_694 {
    #[inline]
    pub unsafe fn call(this: *const Self, l: *mut *mut KnaMap_ValueNode_ptr_ValueNode_ptr_LeafNode) {
        KnaMap_ValueNode_ptr_ValueNode_ptr_DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_Lambda_662::call(
            (*this).ensure_detached,
        );
        if (**l).base.ref_count > 1 {
            *l = KnaMap_ValueNode_ptr_ValueNode_ptr::UnshareLeaf((*this).this_, *l);
        }
    }
}

impl KnaMap_ValueNode_ptr_ValueNode_ptr_DestructivelyMergeWith_Lambda_ref_Lambda_ref_Lambda_694 {
    #[inline]
    pub unsafe fn call(this: *const Self, l: *mut *mut KnaMap_ValueNode_ptr_ValueNode_ptr_LeafNode) {
        KnaMap_ValueNode_ptr_ValueNode_ptr_DestructivelyMergeWith_Lambda_ref_Lambda_ref_Lambda_662::call(
            (*this).ensure_detached,
        );
        if (**l).base.ref_count > 1 {
            *l = KnaMap_ValueNode_ptr_ValueNode_ptr::UnshareLeaf((*this).this_, *l);
        }
    }
}

impl KnaMap_ValueNode_ptr_ValueNode_ptr_DestructivelyMergeWith_DefaultMergeFunc_a509_Lambda_694 {
    #[inline]
    pub unsafe fn call(this: *const Self, l: *mut *mut KnaMap_ValueNode_ptr_ValueNode_ptr_LeafNode) {
        KnaMap_ValueNode_ptr_ValueNode_ptr_DestructivelyMergeWith_DefaultMergeFunc_a509_Lambda_662::call(
            (*this).ensure_detached,
        );
        if (**l).base.ref_count > 1 {
            *l = KnaMap_ValueNode_ptr_ValueNode_ptr::UnshareLeaf((*this).this_, *l);
        }
    }
}

impl KnaMap_0f6e {
    // Returns true iff every entry `(k, a_val)` in `*this` (excluding entries
    // where `is_empty(a_val)` is true) has a matching key `k` in `bs` with
    // `compare(a_val, b_val)` returning true. Requires `compare(v, v) == true`
    // (reflexivity) so shared subtrees and leaves can be skipped in O(1).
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
                KnaMap_0f6e_const_iterator::SkipCurrentLeaf(&raw mut a);
                KnaMap_0f6e_const_iterator::SkipCurrentLeaf(&raw mut b);
                continue;
            }
            if MaybeNullAspectIncludes_20ac_Lambda::call_ValueNode_ptr(
                &raw const is_empty,
                (*KnaMap_0f6e_const_iterator::op_arrow(&raw const a)).second,
            ) {
                KnaMap_0f6e_const_iterator::op_inc(&raw mut a);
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
                KnaMap_0f6e_const_iterator::op_inc(&raw mut b);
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
            KnaMap_0f6e_const_iterator::op_inc(&raw mut a);
            KnaMap_0f6e_const_iterator::op_inc(&raw mut b);
        }
        true
    }
}

impl KnaMap_PropertyKey_959f {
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
                KnaMap_PropertyKey_959f_const_iterator::SkipCurrentLeaf(&raw mut a);
                KnaMap_PropertyKey_959f_const_iterator::SkipCurrentLeaf(&raw mut b);
                continue;
            }
            if MaybeEmptyAspectIncludes_4200_Lambda::call_17b0(
                &raw const is_empty,
                &raw const (*KnaMap_PropertyKey_959f_const_iterator::op_arrow(&raw const a)).second,
            ) {
                KnaMap_PropertyKey_959f_const_iterator::op_inc(&raw mut a);
                continue;
            }
            if KnaMap_PropertyKey_959f_const_iterator::op_eq(&raw const b, &Self::end(bs)) {
                return false;
            }
            while (*KnaMap_PropertyKey_959f_const_iterator::op_arrow(&raw const b))
                .first
                .op_lt((*KnaMap_PropertyKey_959f_const_iterator::op_arrow(&raw const a)).first)
            {
                KnaMap_PropertyKey_959f_const_iterator::op_inc(&raw mut b);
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
            KnaMap_PropertyKey_959f_const_iterator::op_inc(&raw mut a);
            KnaMap_PropertyKey_959f_const_iterator::op_inc(&raw mut b);
        }
        true
    }
}

impl KnaMap_ValueNode_ptr_NodeInfo {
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
                KnaMap_ValueNode_ptr_NodeInfo_const_iterator::SkipCurrentLeaf(&raw mut a);
                KnaMap_ValueNode_ptr_NodeInfo_const_iterator::SkipCurrentLeaf(&raw mut b);
                continue;
            }
            if rt::known(is_empty)(
                &raw const (*KnaMap_ValueNode_ptr_NodeInfo_const_iterator::op_arrow(&raw const a)).second,
            ) {
                KnaMap_ValueNode_ptr_NodeInfo_const_iterator::op_inc(&raw mut a);
                continue;
            }
            if KnaMap_ValueNode_ptr_NodeInfo_const_iterator::op_eq(&raw const b, &Self::end(bs)) {
                return false;
            }
            while (*KnaMap_ValueNode_ptr_NodeInfo_const_iterator::op_arrow(&raw const b)).first
                < (*KnaMap_ValueNode_ptr_NodeInfo_const_iterator::op_arrow(&raw const a)).first
            {
                KnaMap_ValueNode_ptr_NodeInfo_const_iterator::op_inc(&raw mut b);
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
            KnaMap_ValueNode_ptr_NodeInfo_const_iterator::op_inc(&raw mut a);
            KnaMap_ValueNode_ptr_NodeInfo_const_iterator::op_inc(&raw mut b);
        }
        true
    }
}

impl KnaMap_ValueNode_ptr_ValueNode_ptr {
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
                KnaMap_ValueNode_ptr_ValueNode_ptr_const_iterator::SkipCurrentLeaf(&raw mut a);
                KnaMap_ValueNode_ptr_ValueNode_ptr_const_iterator::SkipCurrentLeaf(&raw mut b);
                continue;
            }
            if KnaMap_ValueNode_ptr_ValueNode_ptr_const_iterator::op_eq(&raw const b, &Self::end(bs)) {
                return false;
            }
            while (*KnaMap_ValueNode_ptr_ValueNode_ptr_const_iterator::op_arrow(&raw const b)).first
                < (*KnaMap_ValueNode_ptr_ValueNode_ptr_const_iterator::op_arrow(&raw const a)).first
            {
                KnaMap_ValueNode_ptr_ValueNode_ptr_const_iterator::op_inc(&raw mut b);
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
            KnaMap_ValueNode_ptr_ValueNode_ptr_const_iterator::op_inc(&raw mut a);
            KnaMap_ValueNode_ptr_ValueNode_ptr_const_iterator::op_inc(&raw mut b);
        }
        true
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct KnaMap_58f6_TreeNodeBase {
    pub ref_count: u32,
    pub num_keys: u16,
    pub is_leaf: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct KnaMap_0f6e_TreeNodeBase {
    pub ref_count: u32,
    pub num_keys: u16,
    pub is_leaf: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct KnaMap_u32_AvailableExpression_TreeNodeBase {
    pub ref_count: u32,
    pub num_keys: u16,
    pub is_leaf: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct KnaMap_PropertyKey_959f_TreeNodeBase {
    pub ref_count: u32,
    pub num_keys: u16,
    pub is_leaf: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct KnaMap_ValueNode_ptr_NodeInfo_TreeNodeBase {
    pub ref_count: u32,
    pub num_keys: u16,
    pub is_leaf: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct KnaMap_ValueNode_ptr_ValueNode_ptr_TreeNodeBase {
    pub ref_count: u32,
    pub num_keys: u16,
    pub is_leaf: bool,
}

#[repr(C, align(8))]
#[derive(Clone, Copy)]
pub struct KnaMap_58f6_LeafNode {
    pub base: KnaMap_58f6_TreeNodeBase,
    pub storage: [i8; 192],
}

impl KnaMap_58f6_LeafNode {
    #[inline(always)]
    pub unsafe fn next_free(&self) -> *mut *mut KnaMap_58f6_LeafNode {
        (&raw const *self as *mut u8).add(8) as *mut *mut KnaMap_58f6_LeafNode
    }
}

#[repr(C, align(8))]
#[derive(Clone, Copy)]
pub struct KnaMap_0f6e_LeafNode {
    pub base: KnaMap_0f6e_TreeNodeBase,
    pub storage: [i8; 192],
}

impl KnaMap_0f6e_LeafNode {
    #[inline(always)]
    pub unsafe fn next_free(&self) -> *mut *mut KnaMap_0f6e_LeafNode {
        (&raw const *self as *mut u8).add(8) as *mut *mut KnaMap_0f6e_LeafNode
    }
}

#[repr(C, align(8))]
#[derive(Clone, Copy)]
pub struct KnaMap_u32_AvailableExpression_LeafNode {
    pub base: KnaMap_u32_AvailableExpression_TreeNodeBase,
    pub storage: [i8; 192],
}

impl KnaMap_u32_AvailableExpression_LeafNode {
    #[inline(always)]
    pub unsafe fn next_free(&self) -> *mut *mut KnaMap_u32_AvailableExpression_LeafNode {
        (&raw const *self as *mut u8).add(8) as *mut *mut KnaMap_u32_AvailableExpression_LeafNode
    }
}

#[repr(C, align(8))]
#[derive(Clone, Copy)]
pub struct KnaMap_PropertyKey_959f_LeafNode {
    pub base: KnaMap_PropertyKey_959f_TreeNodeBase,
    pub storage: [i8; 256],
}

impl KnaMap_PropertyKey_959f_LeafNode {
    #[inline(always)]
    pub unsafe fn next_free(&self) -> *mut *mut KnaMap_PropertyKey_959f_LeafNode {
        (&raw const *self as *mut u8).add(8) as *mut *mut KnaMap_PropertyKey_959f_LeafNode
    }
}

#[repr(C, align(8))]
#[derive(Clone, Copy)]
pub struct KnaMap_ValueNode_ptr_NodeInfo_LeafNode {
    pub base: KnaMap_ValueNode_ptr_NodeInfo_TreeNodeBase,
    pub storage: [i8; 576],
}

impl KnaMap_ValueNode_ptr_NodeInfo_LeafNode {
    #[inline(always)]
    pub unsafe fn next_free(&self) -> *mut *mut KnaMap_ValueNode_ptr_NodeInfo_LeafNode {
        (&raw const *self as *mut u8).add(8) as *mut *mut KnaMap_ValueNode_ptr_NodeInfo_LeafNode
    }
}

#[repr(C, align(8))]
#[derive(Clone, Copy)]
pub struct KnaMap_ValueNode_ptr_ValueNode_ptr_LeafNode {
    pub base: KnaMap_ValueNode_ptr_ValueNode_ptr_TreeNodeBase,
    pub storage: [i8; 128],
}

impl KnaMap_ValueNode_ptr_ValueNode_ptr_LeafNode {
    #[inline(always)]
    pub unsafe fn next_free(&self) -> *mut *mut KnaMap_ValueNode_ptr_ValueNode_ptr_LeafNode {
        (&raw const *self as *mut u8).add(8) as *mut *mut KnaMap_ValueNode_ptr_ValueNode_ptr_LeafNode
    }
}

impl KnaMap_58f6_LeafNode {
    #[inline]
    pub unsafe fn entries(this: *mut Self) -> *mut __Cr_pair_0767_40767 {
        launder_3b3a(&raw mut (*this).storage as *mut __Cr_pair_0767_40767)
    }
}

impl KnaMap_0f6e_LeafNode {
    #[inline]
    pub unsafe fn entries(this: *mut Self) -> *mut pair_5aab {
        launder_1723(&raw mut (*this).storage as *mut pair_5aab)
    }
}

impl KnaMap_u32_AvailableExpression_LeafNode {
    #[inline]
    pub unsafe fn entries(this: *mut Self) -> *mut pair_u32_AvailableExpression {
        launder_pair_u32_AvailableExpression(&raw mut (*this).storage as *mut pair_u32_AvailableExpression)
    }
}

impl KnaMap_PropertyKey_959f_LeafNode {
    #[inline]
    pub unsafe fn entries(this: *mut Self) -> *mut pair_PropertyKey_809d {
        launder_08ea(&raw mut (*this).storage as *mut pair_PropertyKey_809d)
    }
}

impl KnaMap_ValueNode_ptr_NodeInfo_LeafNode {
    #[inline]
    pub unsafe fn entries(this: *mut Self) -> *mut pair_ValueNode_ptr_NodeInfo {
        launder_pair_ValueNode_ptr_NodeInfo(&raw mut (*this).storage as *mut pair_ValueNode_ptr_NodeInfo)
    }
}

impl KnaMap_ValueNode_ptr_ValueNode_ptr_LeafNode {
    #[inline]
    pub unsafe fn entries(this: *mut Self) -> *mut pair_ValueNode_ptr_ValueNode_ptr {
        launder_pair_ValueNode_ptr_ValueNode_ptr(&raw mut (*this).storage as *mut pair_ValueNode_ptr_ValueNode_ptr)
    }
}

impl KnaMap_58f6_LeafNode {
    #[inline]
    pub unsafe fn entries_const(this: *const Self) -> *const __Cr_pair_0767_40767 {
        launder_a640(&raw const (*this).storage as *const __Cr_pair_0767_40767)
    }
}

impl KnaMap_0f6e_LeafNode {
    #[inline]
    pub unsafe fn entries_const(this: *const Self) -> *const pair_5aab {
        launder_ec80(&raw const (*this).storage as *const pair_5aab)
    }
}

impl KnaMap_u32_AvailableExpression_LeafNode {
    #[inline]
    pub unsafe fn entries_const(this: *const Self) -> *const pair_u32_AvailableExpression {
        launder_64c0(&raw const (*this).storage as *const pair_u32_AvailableExpression)
    }
}

impl KnaMap_PropertyKey_959f_LeafNode {
    #[inline]
    pub unsafe fn entries_const(this: *const Self) -> *const pair_PropertyKey_809d {
        launder_d40f(&raw const (*this).storage as *const pair_PropertyKey_809d)
    }
}

impl KnaMap_ValueNode_ptr_NodeInfo_LeafNode {
    #[inline]
    pub unsafe fn entries_const(this: *const Self) -> *const pair_ValueNode_ptr_NodeInfo {
        launder_01e1(&raw const (*this).storage as *const pair_ValueNode_ptr_NodeInfo)
    }
}

impl KnaMap_ValueNode_ptr_ValueNode_ptr_LeafNode {
    #[inline]
    pub unsafe fn entries_const(this: *const Self) -> *const pair_ValueNode_ptr_ValueNode_ptr {
        launder_3cf4(&raw const (*this).storage as *const pair_ValueNode_ptr_ValueNode_ptr)
    }
}

impl KnaMap_58f6_LeafNode {
    #[inline]
    pub unsafe fn key(this: *const Self, i: usize) -> *const pair_ValueNode_ptr_ValueNode_ptr {
        &raw const (*Self::entries_const(this).add(i)).first
    }
}

impl KnaMap_0f6e_LeafNode {
    #[inline]
    pub unsafe fn key(this: *const Self, i: usize) -> *const tuple_ValueNode_ptr_i32 {
        &raw const (*Self::entries_const(this).add(i)).first
    }
}

impl KnaMap_u32_AvailableExpression_LeafNode {
    #[inline]
    pub unsafe fn key(this: *const Self, i: usize) -> *const u32 {
        &raw const (*Self::entries_const(this).add(i)).first
    }
}

impl KnaMap_PropertyKey_959f_LeafNode {
    #[inline]
    pub unsafe fn key(this: *const Self, i: usize) -> *const PropertyKey {
        &raw const (*Self::entries_const(this).add(i)).first
    }
}

impl KnaMap_ValueNode_ptr_NodeInfo_LeafNode {
    #[inline]
    pub unsafe fn key(this: *const Self, i: usize) -> *const *mut ValueNode {
        &raw const (*Self::entries_const(this).add(i)).first
    }
}

impl KnaMap_ValueNode_ptr_ValueNode_ptr_LeafNode {
    #[inline]
    pub unsafe fn key(this: *const Self, i: usize) -> *const *mut ValueNode {
        &raw const (*Self::entries_const(this).add(i)).first
    }
}

impl KnaMap_58f6_LeafNode {
    #[inline]
    pub unsafe fn value(this: *mut Self, i: usize) -> *mut *mut ValueNode {
        &raw mut (*Self::entries(this).add(i)).second
    }
}

impl KnaMap_0f6e_LeafNode {
    #[inline]
    pub unsafe fn value(this: *mut Self, i: usize) -> *mut *mut ValueNode {
        &raw mut (*Self::entries(this).add(i)).second
    }
}

impl KnaMap_u32_AvailableExpression_LeafNode {
    #[inline]
    pub unsafe fn value(this: *mut Self, i: usize) -> *mut KnownNodeAspects_AvailableExpression {
        &raw mut (*Self::entries(this).add(i)).second
    }
}

impl KnaMap_PropertyKey_959f_LeafNode {
    #[inline]
    pub unsafe fn value(this: *mut Self, i: usize) -> *mut KnaMap_ValueNode_ptr_ValueNode_ptr {
        &raw mut (*Self::entries(this).add(i)).second
    }
}

impl KnaMap_ValueNode_ptr_NodeInfo_LeafNode {
    #[inline]
    pub unsafe fn value(this: *mut Self, i: usize) -> *mut NodeInfo { &raw mut (*Self::entries(this).add(i)).second }
}

impl KnaMap_ValueNode_ptr_ValueNode_ptr_LeafNode {
    #[inline]
    pub unsafe fn value(this: *mut Self, i: usize) -> *mut *mut ValueNode {
        &raw mut (*Self::entries(this).add(i)).second
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct KnaMap_58f6_InternalNode {
    pub base: KnaMap_58f6_TreeNodeBase,
    pub key_storage: [i8; 128],
    pub children: [*mut KnaMap_58f6_TreeNodeBase; 9],
}

impl KnaMap_58f6_InternalNode {
    #[inline(always)]
    pub unsafe fn next_free(&self) -> *mut *mut KnaMap_58f6_InternalNode {
        (&raw const *self as *mut u8).add(136) as *mut *mut KnaMap_58f6_InternalNode
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct KnaMap_0f6e_InternalNode {
    pub base: KnaMap_0f6e_TreeNodeBase,
    pub key_storage: [i8; 128],
    pub children: [*mut KnaMap_0f6e_TreeNodeBase; 9],
}

impl KnaMap_0f6e_InternalNode {
    #[inline(always)]
    pub unsafe fn next_free(&self) -> *mut *mut KnaMap_0f6e_InternalNode {
        (&raw const *self as *mut u8).add(136) as *mut *mut KnaMap_0f6e_InternalNode
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct KnaMap_u32_AvailableExpression_InternalNode {
    pub base: KnaMap_u32_AvailableExpression_TreeNodeBase,
    pub key_storage: [i8; 32],
    pub children: [*mut KnaMap_u32_AvailableExpression_TreeNodeBase; 9],
}

impl KnaMap_u32_AvailableExpression_InternalNode {
    #[inline(always)]
    pub unsafe fn next_free(&self) -> *mut *mut KnaMap_u32_AvailableExpression_InternalNode {
        (&raw const *self as *mut u8).add(40) as *mut *mut KnaMap_u32_AvailableExpression_InternalNode
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct KnaMap_PropertyKey_959f_InternalNode {
    pub base: KnaMap_PropertyKey_959f_TreeNodeBase,
    pub key_storage: [i8; 64],
    pub children: [*mut KnaMap_PropertyKey_959f_TreeNodeBase; 9],
}

impl KnaMap_PropertyKey_959f_InternalNode {
    #[inline(always)]
    pub unsafe fn next_free(&self) -> *mut *mut KnaMap_PropertyKey_959f_InternalNode {
        (&raw const *self as *mut u8).add(72) as *mut *mut KnaMap_PropertyKey_959f_InternalNode
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct KnaMap_ValueNode_ptr_NodeInfo_InternalNode {
    pub base: KnaMap_ValueNode_ptr_NodeInfo_TreeNodeBase,
    pub key_storage: [i8; 64],
    pub children: [*mut KnaMap_ValueNode_ptr_NodeInfo_TreeNodeBase; 9],
}

impl KnaMap_ValueNode_ptr_NodeInfo_InternalNode {
    #[inline(always)]
    pub unsafe fn next_free(&self) -> *mut *mut KnaMap_ValueNode_ptr_NodeInfo_InternalNode {
        (&raw const *self as *mut u8).add(72) as *mut *mut KnaMap_ValueNode_ptr_NodeInfo_InternalNode
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct KnaMap_ValueNode_ptr_ValueNode_ptr_InternalNode {
    pub base: KnaMap_ValueNode_ptr_ValueNode_ptr_TreeNodeBase,
    pub key_storage: [i8; 64],
    pub children: [*mut KnaMap_ValueNode_ptr_ValueNode_ptr_TreeNodeBase; 9],
}

impl KnaMap_ValueNode_ptr_ValueNode_ptr_InternalNode {
    #[inline(always)]
    pub unsafe fn next_free(&self) -> *mut *mut KnaMap_ValueNode_ptr_ValueNode_ptr_InternalNode {
        (&raw const *self as *mut u8).add(72) as *mut *mut KnaMap_ValueNode_ptr_ValueNode_ptr_InternalNode
    }
}

impl KnaMap_58f6_InternalNode {
    #[inline]
    pub unsafe fn keys(this: *mut Self) -> *mut pair_ValueNode_ptr_ValueNode_ptr {
        launder_pair_ValueNode_ptr_ValueNode_ptr(&raw mut (*this).key_storage as *mut pair_ValueNode_ptr_ValueNode_ptr)
    }
}

impl KnaMap_0f6e_InternalNode {
    #[inline]
    pub unsafe fn keys(this: *mut Self) -> *mut tuple_ValueNode_ptr_i32 {
        launder_tuple_ValueNode_ptr_i32(&raw mut (*this).key_storage as *mut tuple_ValueNode_ptr_i32)
    }
}

impl KnaMap_u32_AvailableExpression_InternalNode {
    #[inline]
    pub unsafe fn keys(this: *mut Self) -> *mut u32 { launder_u32(&raw mut (*this).key_storage as *mut u32) }
}

impl KnaMap_PropertyKey_959f_InternalNode {
    #[inline]
    pub unsafe fn keys(this: *mut Self) -> *mut PropertyKey {
        launder_PropertyKey(&raw mut (*this).key_storage as *mut PropertyKey)
    }
}

impl KnaMap_ValueNode_ptr_NodeInfo_InternalNode {
    #[inline]
    pub unsafe fn keys(this: *mut Self) -> *mut *mut ValueNode {
        launder_ValueNode_ptr(&raw mut (*this).key_storage as *mut *mut ValueNode)
    }
}

impl KnaMap_ValueNode_ptr_ValueNode_ptr_InternalNode {
    #[inline]
    pub unsafe fn keys(this: *mut Self) -> *mut *mut ValueNode {
        launder_ValueNode_ptr(&raw mut (*this).key_storage as *mut *mut ValueNode)
    }
}

impl KnaMap_58f6_InternalNode {
    #[inline]
    pub unsafe fn keys_const(this: *const Self) -> *const pair_ValueNode_ptr_ValueNode_ptr {
        launder_3cf4(&raw const (*this).key_storage as *const pair_ValueNode_ptr_ValueNode_ptr)
    }
}

impl KnaMap_0f6e_InternalNode {
    #[inline]
    pub unsafe fn keys_const(this: *const Self) -> *const tuple_ValueNode_ptr_i32 {
        launder_const_tuple_ValueNode_ptr_i32(&raw const (*this).key_storage as *const tuple_ValueNode_ptr_i32)
    }
}

impl KnaMap_u32_AvailableExpression_InternalNode {
    #[inline]
    pub unsafe fn keys_const(this: *const Self) -> *const u32 {
        launder_const_u32(&raw const (*this).key_storage as *const u32)
    }
}

impl KnaMap_PropertyKey_959f_InternalNode {
    #[inline]
    pub unsafe fn keys_const(this: *const Self) -> *const PropertyKey {
        launder_const_PropertyKey(&raw const (*this).key_storage as *const PropertyKey)
    }
}

impl KnaMap_ValueNode_ptr_NodeInfo_InternalNode {
    #[inline]
    pub unsafe fn keys_const(this: *const Self) -> *const *mut ValueNode {
        launder_const_ValueNode_ptr(&raw const (*this).key_storage as *const *mut ValueNode)
    }
}

impl KnaMap_ValueNode_ptr_ValueNode_ptr_InternalNode {
    #[inline]
    pub unsafe fn keys_const(this: *const Self) -> *const *mut ValueNode {
        launder_const_ValueNode_ptr(&raw const (*this).key_storage as *const *mut ValueNode)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct KnaMap_58f6_PathEntry {
    pub parent: *mut KnaMap_58f6_InternalNode,
    pub child_idx: u16,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct KnaMap_0f6e_PathEntry {
    pub parent: *mut KnaMap_0f6e_InternalNode,
    pub child_idx: u16,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct KnaMap_u32_AvailableExpression_PathEntry {
    pub parent: *mut KnaMap_u32_AvailableExpression_InternalNode,
    pub child_idx: u16,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct KnaMap_PropertyKey_959f_PathEntry {
    pub parent: *mut KnaMap_PropertyKey_959f_InternalNode,
    pub child_idx: u16,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct KnaMap_ValueNode_ptr_NodeInfo_PathEntry {
    pub parent: *mut KnaMap_ValueNode_ptr_NodeInfo_InternalNode,
    pub child_idx: u16,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct KnaMap_ValueNode_ptr_ValueNode_ptr_PathEntry {
    pub parent: *mut KnaMap_ValueNode_ptr_ValueNode_ptr_InternalNode,
    pub child_idx: u16,
}

impl KnaMap_58f6 {
    #[inline]
    pub unsafe fn IsSharedWith(this: *const Self, other: *const Self) -> bool { (*this).root_ == (*other).root_ }
}

impl KnaMap_0f6e {
    #[inline]
    pub unsafe fn IsSharedWith(this: *const Self, other: *const Self) -> bool { (*this).root_ == (*other).root_ }
}

impl KnaMap_u32_AvailableExpression {
    #[inline]
    pub unsafe fn IsSharedWith(this: *const Self, other: *const Self) -> bool { (*this).root_ == (*other).root_ }
}

impl KnaMap_PropertyKey_959f {
    #[inline]
    pub unsafe fn IsSharedWith(this: *const Self, other: *const Self) -> bool { (*this).root_ == (*other).root_ }
}

impl KnaMap_ValueNode_ptr_NodeInfo {
    #[inline]
    pub unsafe fn IsSharedWith(this: *const Self, other: *const Self) -> bool { (*this).root_ == (*other).root_ }
}

impl KnaMap_ValueNode_ptr_ValueNode_ptr {
    #[inline]
    pub unsafe fn IsSharedWith(this: *const Self, other: *const Self) -> bool { (*this).root_ == (*other).root_ }
}

impl KnaMap_58f6 {
    // LINT.IfChange(KnaMergeSkipShared)
    #[inline]
    pub unsafe fn CanSkipSharedRange_1_1_daae(
        first: *mut __Cr_pair_0767_40767,
        last: *mut __Cr_pair_0767_40767,
        merge: DefaultMergeFunc,
    ) -> bool {
        true
    }

    #[inline]
    pub unsafe fn CanSkipSharedRange_1_1_20f8(
        first: KnaMap_58f6_const_iterator,
        last: KnaMap_58f6_const_iterator,
        merge: DefaultMergeFunc,
    ) -> bool {
        true
    }
}

impl KnaMap_0f6e {
    #[inline]
    pub unsafe fn CanSkipSharedRange_1_0_392d(
        first: *mut pair_5aab,
        last: *mut pair_5aab,
        merge: *mut KnownNodeAspects_MergeForLoop_Lambda_407,
    ) -> bool {
        true
    }

    #[inline]
    pub unsafe fn CanSkipSharedRange_1_0_4f11(
        first: *mut pair_5aab,
        last: *mut pair_5aab,
        merge: *mut KnownNodeAspects_MergeForLoop_Lambda_431,
    ) -> bool {
        true
    }

    #[inline]
    pub unsafe fn maglev_CanSkipSharedRange_1_0_const_iterator_Lambda_const_iterator_const_iterator_Lambda_ref_804_2c934(
        first: KnaMap_0f6e_const_iterator,
        last: KnaMap_0f6e_const_iterator,
        merge: *mut KnownNodeAspects_MergeForLoop_Lambda_407,
    ) -> bool {
        true
    }

    #[inline]
    pub unsafe fn maglev_CanSkipSharedRange_1_0_const_iterator_Lambda_const_iterator_const_iterator_Lambda_ref_804_8a9df(
        first: KnaMap_0f6e_const_iterator,
        last: KnaMap_0f6e_const_iterator,
        merge: *mut KnownNodeAspects_MergeForLoop_Lambda_431,
    ) -> bool {
        true
    }

    #[inline]
    pub unsafe fn CanSkipSharedRange_1_1_e866(
        first: *mut pair_5aab,
        last: *mut pair_5aab,
        merge: DefaultMergeFunc,
    ) -> bool {
        true
    }

    #[inline]
    pub unsafe fn CanSkipSharedRange_1_1_66e2(
        first: KnaMap_0f6e_const_iterator,
        last: KnaMap_0f6e_const_iterator,
        merge: DefaultMergeFunc,
    ) -> bool {
        true
    }
}

impl KnaMap_u32_AvailableExpression {
    #[inline]
    pub unsafe fn CanSkipSharedRange_1_0_1faa(
        first: *mut pair_u32_AvailableExpression,
        last: *mut pair_u32_AvailableExpression,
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
            KnaMap_u32_AvailableExpression_const_iterator::op_inc(&raw mut it);
        }
        true
    }
}

impl KnaMap_PropertyKey_959f {
    #[inline]
    pub unsafe fn CanSkipSharedRange_0_0_7111(
        first: *mut pair_PropertyKey_809d,
        last: *mut pair_PropertyKey_809d,
        merge: *mut KnownNodeAspects_MergeForLoop_Lambda_381,
    ) -> bool {
        false
    }

    #[inline]
    pub unsafe fn CanSkipSharedRange_0_0_const_iterator_Lambda(
        first: KnaMap_PropertyKey_959f_const_iterator,
        last: KnaMap_PropertyKey_959f_const_iterator,
        merge: *mut KnownNodeAspects_MergeForLoop_Lambda_381,
    ) -> bool {
        false
    }

    #[inline]
    pub unsafe fn CanSkipSharedRange_1_0_d2cf(
        first: *mut pair_PropertyKey_809d,
        last: *mut pair_PropertyKey_809d,
        merge: *mut KnownNodeAspects_Merge_Lambda_289,
    ) -> bool {
        // `LoadedPropertyMap` (`KnaMap<PropertyKey, PropertyObjectMap>`) retains
        // an entry only if its merged inner map is non-empty, while
        // `ClearLoadedPropertiesForKey` clears an inner map in place without
        // erasing the outer entry. Only skip the merge if every inner map is
        // non-empty.
        let mut it = first;
        while it != last {
            if KnaMap_ValueNode_ptr_ValueNode_ptr::empty(&raw const (*it).second) {
                return false;
            }
            it = it.add(1);
        }
        true
    }

    #[inline]
    pub unsafe fn CanSkipSharedRange_1_0_681c(
        first: *mut pair_PropertyKey_809d,
        last: *mut pair_PropertyKey_809d,
        merge: *mut KnownNodeAspects_MergeForLoop_Lambda_350,
    ) -> bool {
        // `LoadedPropertyMap` (`KnaMap<PropertyKey, PropertyObjectMap>`) retains
        // an entry only if its merged inner map is non-empty, while
        // `ClearLoadedPropertiesForKey` clears an inner map in place without
        // erasing the outer entry. Only skip the merge if every inner map is
        // non-empty.
        let mut it = first;
        while it != last {
            if KnaMap_ValueNode_ptr_ValueNode_ptr::empty(&raw const (*it).second) {
                return false;
            }
            it = it.add(1);
        }
        true
    }

    #[inline]
    pub unsafe fn maglev_CanSkipSharedRange_1_0_const_iterator_Lambda_const_iterator_const_iterator_Lambda_ref_804_7c5fa(
        first: KnaMap_PropertyKey_959f_const_iterator,
        last: KnaMap_PropertyKey_959f_const_iterator,
        merge: *mut KnownNodeAspects_Merge_Lambda_289,
    ) -> bool {
        // `LoadedPropertyMap` (`KnaMap<PropertyKey, PropertyObjectMap>`) retains
        // an entry only if its merged inner map is non-empty, while
        // `ClearLoadedPropertiesForKey` clears an inner map in place without
        // erasing the outer entry. Only skip the merge if every inner map is
        // non-empty.
        let mut it = first;
        while KnaMap_PropertyKey_959f_const_iterator::op_ne(&raw const it, &raw const last) {
            if KnaMap_ValueNode_ptr_ValueNode_ptr::empty(
                &raw const (*KnaMap_PropertyKey_959f_const_iterator::op_arrow(&raw const it)).second,
            ) {
                return false;
            }
            KnaMap_PropertyKey_959f_const_iterator::op_inc(&raw mut it);
        }
        true
    }

    #[inline]
    pub unsafe fn maglev_CanSkipSharedRange_1_0_const_iterator_Lambda_const_iterator_const_iterator_Lambda_ref_804_dd15c(
        first: KnaMap_PropertyKey_959f_const_iterator,
        last: KnaMap_PropertyKey_959f_const_iterator,
        merge: *mut KnownNodeAspects_MergeForLoop_Lambda_350,
    ) -> bool {
        // `LoadedPropertyMap` (`KnaMap<PropertyKey, PropertyObjectMap>`) retains
        // an entry only if its merged inner map is non-empty, while
        // `ClearLoadedPropertiesForKey` clears an inner map in place without
        // erasing the outer entry. Only skip the merge if every inner map is
        // non-empty.
        let mut it = first;
        while KnaMap_PropertyKey_959f_const_iterator::op_ne(&raw const it, &raw const last) {
            if KnaMap_ValueNode_ptr_ValueNode_ptr::empty(
                &raw const (*KnaMap_PropertyKey_959f_const_iterator::op_arrow(&raw const it)).second,
            ) {
                return false;
            }
            KnaMap_PropertyKey_959f_const_iterator::op_inc(&raw mut it);
        }
        true
    }
}

impl KnaMap_ValueNode_ptr_NodeInfo {
    #[inline]
    pub unsafe fn CanSkipSharedRange_1_0_cff3(
        first: *mut pair_ValueNode_ptr_NodeInfo,
        last: *mut pair_ValueNode_ptr_NodeInfo,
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
        let mut unstable_entry: *const pair_ValueNode_ptr_NodeInfo = std::ptr::null::<pair_ValueNode_ptr_NodeInfo>();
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
        let mut unstable_entry: *const pair_ValueNode_ptr_NodeInfo = std::ptr::null::<pair_ValueNode_ptr_NodeInfo>();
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
            KnaMap_ValueNode_ptr_NodeInfo_const_iterator::op_inc(&raw mut it);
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
}

impl KnaMap_ValueNode_ptr_ValueNode_ptr {
    #[inline]
    pub unsafe fn CanSkipSharedRange_0_0_2127(
        first: *mut pair_ValueNode_ptr_ValueNode_ptr,
        last: *mut pair_ValueNode_ptr_ValueNode_ptr,
        merge: *mut KnownNodeAspects_MergeForLoop_Lambda_375,
    ) -> bool {
        false
    }

    #[inline]
    pub unsafe fn CanSkipSharedRange_0_0_const_iterator_Lambda(
        first: KnaMap_ValueNode_ptr_ValueNode_ptr_const_iterator,
        last: KnaMap_ValueNode_ptr_ValueNode_ptr_const_iterator,
        merge: *mut KnownNodeAspects_MergeForLoop_Lambda_375,
    ) -> bool {
        false
    }

    #[inline]
    pub unsafe fn CanSkipSharedRange_1_0_da09(
        first: *mut pair_ValueNode_ptr_ValueNode_ptr,
        last: *mut pair_ValueNode_ptr_ValueNode_ptr,
        merge: *mut KnownNodeAspects_MergeForLoop_Lambda_call_Lambda_353,
    ) -> bool {
        true
    }

    #[inline]
    pub unsafe fn CanSkipSharedRange_1_0_const_iterator_Lambda(
        first: KnaMap_ValueNode_ptr_ValueNode_ptr_const_iterator,
        last: KnaMap_ValueNode_ptr_ValueNode_ptr_const_iterator,
        merge: *mut KnownNodeAspects_MergeForLoop_Lambda_call_Lambda_353,
    ) -> bool {
        true
    }

    #[inline]
    pub unsafe fn CanSkipSharedRange_1_1_44a9(
        first: *mut pair_ValueNode_ptr_ValueNode_ptr,
        last: *mut pair_ValueNode_ptr_ValueNode_ptr,
        merge: DefaultMergeFunc,
    ) -> bool {
        true
    }

    #[inline]
    pub unsafe fn CanSkipSharedRange_1_1_c002(
        first: KnaMap_ValueNode_ptr_ValueNode_ptr_const_iterator,
        last: KnaMap_ValueNode_ptr_ValueNode_ptr_const_iterator,
        merge: DefaultMergeFunc,
    ) -> bool {
        true
    }
}

impl KnaMap_58f6 {
    // Tests whether a tentatively mutated copy `a` (initialized from `b`) is
    // identical to `b`, allowing `EraseIf`, `MutateValues`, and
    // `DestructivelyMergeWith` to avoid unsharing a leaf when a callback leaves
    // the value unchanged.
    #[inline]
    pub unsafe fn ValueEquals(a: *mut ValueNode, b: *mut ValueNode) -> bool { a == b }
}

impl KnaMap_0f6e {
    #[inline]
    pub unsafe fn ValueEquals(a: *mut ValueNode, b: *mut ValueNode) -> bool { a == b }
}

impl KnaMap_u32_AvailableExpression {
    #[inline]
    pub unsafe fn ValueEquals(
        a: KnownNodeAspects_AvailableExpression,
        b: KnownNodeAspects_AvailableExpression,
    ) -> bool {
        a.op_eq(b)
    }
}

impl KnaMap_PropertyKey_959f {
    #[inline]
    pub unsafe fn ValueEquals(
        a: *const KnaMap_ValueNode_ptr_ValueNode_ptr,
        b: *const KnaMap_ValueNode_ptr_ValueNode_ptr,
    ) -> bool {
        // `a` was copy-constructed from `b` before invoking the callback; if the
        // callback did not mutate `a`, `a.root_ == b.root_`.
        KnaMap_ValueNode_ptr_ValueNode_ptr::IsSharedWith(a, b)
    }
}

impl KnaMap_ValueNode_ptr_NodeInfo {
    #[inline]
    pub unsafe fn ValueEquals(a: *const NodeInfo, b: *const NodeInfo) -> bool { NodeInfo::op_eq(a, b) }
}

impl KnaMap_ValueNode_ptr_ValueNode_ptr {
    #[inline]
    pub unsafe fn ValueEquals(a: *mut ValueNode, b: *mut ValueNode) -> bool { a == b }
}

impl KnaMap_58f6 {
    #[inline]
    pub unsafe fn SetKey(node: *mut KnaMap_58f6_InternalNode, i: usize, k: pair_ValueNode_ptr_ValueNode_ptr) {
        rt::new_at(KnaMap_58f6_InternalNode::keys(node).add(i), k);
    }
}

impl KnaMap_0f6e {
    #[inline]
    pub unsafe fn SetKey(node: *mut KnaMap_0f6e_InternalNode, i: usize, k: tuple_ValueNode_ptr_i32) {
        rt::new_at(KnaMap_0f6e_InternalNode::keys(node).add(i), k);
    }
}

impl KnaMap_u32_AvailableExpression {
    #[inline]
    pub unsafe fn SetKey(node: *mut KnaMap_u32_AvailableExpression_InternalNode, i: usize, k: u32) {
        rt::new_at(KnaMap_u32_AvailableExpression_InternalNode::keys(node).add(i), k);
    }
}

impl KnaMap_PropertyKey_959f {
    #[inline]
    pub unsafe fn SetKey(node: *mut KnaMap_PropertyKey_959f_InternalNode, i: usize, k: PropertyKey) {
        rt::new_at(KnaMap_PropertyKey_959f_InternalNode::keys(node).add(i), k);
    }
}

impl KnaMap_ValueNode_ptr_NodeInfo {
    #[inline]
    pub unsafe fn SetKey(node: *mut KnaMap_ValueNode_ptr_NodeInfo_InternalNode, i: usize, k: *mut ValueNode) {
        rt::new_at(KnaMap_ValueNode_ptr_NodeInfo_InternalNode::keys(node).add(i), k);
    }
}

impl KnaMap_ValueNode_ptr_ValueNode_ptr {
    #[inline]
    pub unsafe fn SetKey(node: *mut KnaMap_ValueNode_ptr_ValueNode_ptr_InternalNode, i: usize, k: *mut ValueNode) {
        rt::new_at(KnaMap_ValueNode_ptr_ValueNode_ptr_InternalNode::keys(node).add(i), k);
    }
}

impl KnaMap_58f6 {
    #[inline]
    pub unsafe fn FindChildIndex(
        node: *const KnaMap_58f6_InternalNode,
        k: *const pair_ValueNode_ptr_ValueNode_ptr,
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
}

impl KnaMap_0f6e {
    #[inline]
    pub unsafe fn FindChildIndex(node: *const KnaMap_0f6e_InternalNode, k: *const tuple_ValueNode_ptr_i32) -> usize {
        let mut i: usize = 0;
        let count = (*node).base.num_keys as usize;
        let keys = KnaMap_0f6e_InternalNode::keys_const(node);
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
}

impl KnaMap_u32_AvailableExpression {
    #[inline]
    pub unsafe fn FindChildIndex(node: *const KnaMap_u32_AvailableExpression_InternalNode, k: *const u32) -> usize {
        let mut i: usize = 0;
        let count = (*node).base.num_keys as usize;
        let keys = KnaMap_u32_AvailableExpression_InternalNode::keys_const(node);
        while i < count && *k >= *keys.add(i) {
            i = i.wrapping_add(1);
        }
        i
    }
}

impl KnaMap_PropertyKey_959f {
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
}

impl KnaMap_ValueNode_ptr_NodeInfo {
    #[inline]
    pub unsafe fn FindChildIndex(
        node: *const KnaMap_ValueNode_ptr_NodeInfo_InternalNode,
        k: *const *mut ValueNode,
    ) -> usize {
        let mut i: usize = 0;
        let count = (*node).base.num_keys as usize;
        let keys = KnaMap_ValueNode_ptr_NodeInfo_InternalNode::keys_const(node);
        while i < count && *k >= *keys.add(i) {
            i = i.wrapping_add(1);
        }
        i
    }
}

impl KnaMap_ValueNode_ptr_ValueNode_ptr {
    #[inline]
    pub unsafe fn FindChildIndex(
        node: *const KnaMap_ValueNode_ptr_ValueNode_ptr_InternalNode,
        k: *const *mut ValueNode,
    ) -> usize {
        let mut i: usize = 0;
        let count = (*node).base.num_keys as usize;
        let keys = KnaMap_ValueNode_ptr_ValueNode_ptr_InternalNode::keys_const(node);
        while i < count && *k >= *keys.add(i) {
            i = i.wrapping_add(1);
        }
        i
    }
}

impl KnaMap_58f6 {
    #[inline]
    pub unsafe fn LowerBound(leaf: *const KnaMap_58f6_LeafNode, k: *const pair_ValueNode_ptr_ValueNode_ptr) -> usize {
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
}

impl KnaMap_0f6e {
    #[inline]
    pub unsafe fn LowerBound(leaf: *const KnaMap_0f6e_LeafNode, k: *const tuple_ValueNode_ptr_i32) -> usize {
        let mut i: usize = 0;
        let count = (*leaf).base.num_keys as usize;
        let entries = KnaMap_0f6e_LeafNode::entries_const(leaf);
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
}

impl KnaMap_u32_AvailableExpression {
    #[inline]
    pub unsafe fn LowerBound(leaf: *const KnaMap_u32_AvailableExpression_LeafNode, k: *const u32) -> usize {
        let mut i: usize = 0;
        let count = (*leaf).base.num_keys as usize;
        let entries = KnaMap_u32_AvailableExpression_LeafNode::entries_const(leaf);
        while i < count && (*entries.add(i)).first < *k {
            i = i.wrapping_add(1);
        }
        i
    }
}

impl KnaMap_PropertyKey_959f {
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
}

impl KnaMap_ValueNode_ptr_NodeInfo {
    #[inline]
    pub unsafe fn LowerBound(leaf: *const KnaMap_ValueNode_ptr_NodeInfo_LeafNode, k: *const *mut ValueNode) -> usize {
        let mut i: usize = 0;
        let count = (*leaf).base.num_keys as usize;
        let entries = KnaMap_ValueNode_ptr_NodeInfo_LeafNode::entries_const(leaf);
        while i < count && (*entries.add(i)).first < *k {
            i = i.wrapping_add(1);
        }
        i
    }
}

impl KnaMap_ValueNode_ptr_ValueNode_ptr {
    #[inline]
    pub unsafe fn LowerBound(
        leaf: *const KnaMap_ValueNode_ptr_ValueNode_ptr_LeafNode,
        k: *const *mut ValueNode,
    ) -> usize {
        let mut i: usize = 0;
        let count = (*leaf).base.num_keys as usize;
        let entries = KnaMap_ValueNode_ptr_ValueNode_ptr_LeafNode::entries_const(leaf);
        while i < count && (*entries.add(i)).first < *k {
            i = i.wrapping_add(1);
        }
        i
    }
}

impl KnaMap_58f6 {
    #[inline]
    pub unsafe fn MinKey(mut node: *const KnaMap_58f6_TreeNodeBase) -> *const pair_ValueNode_ptr_ValueNode_ptr {
        while !(*node).is_leaf {
            node = (*(node as *const KnaMap_58f6_InternalNode)).children[0];
        }
        KnaMap_58f6_LeafNode::key(node as *const KnaMap_58f6_LeafNode, 0)
    }
}

impl KnaMap_0f6e {
    #[inline]
    pub unsafe fn MinKey(mut node: *const KnaMap_0f6e_TreeNodeBase) -> *const tuple_ValueNode_ptr_i32 {
        while !(*node).is_leaf {
            node = (*(node as *const KnaMap_0f6e_InternalNode)).children[0];
        }
        KnaMap_0f6e_LeafNode::key(node as *const KnaMap_0f6e_LeafNode, 0)
    }
}

impl KnaMap_u32_AvailableExpression {
    #[inline]
    pub unsafe fn MinKey(mut node: *const KnaMap_u32_AvailableExpression_TreeNodeBase) -> *const u32 {
        while !(*node).is_leaf {
            node = (*(node as *const KnaMap_u32_AvailableExpression_InternalNode)).children[0];
        }
        KnaMap_u32_AvailableExpression_LeafNode::key(node as *const KnaMap_u32_AvailableExpression_LeafNode, 0)
    }
}

impl KnaMap_PropertyKey_959f {
    #[inline]
    pub unsafe fn MinKey(mut node: *const KnaMap_PropertyKey_959f_TreeNodeBase) -> *const PropertyKey {
        while !(*node).is_leaf {
            node = (*(node as *const KnaMap_PropertyKey_959f_InternalNode)).children[0];
        }
        KnaMap_PropertyKey_959f_LeafNode::key(node as *const KnaMap_PropertyKey_959f_LeafNode, 0)
    }
}

impl KnaMap_ValueNode_ptr_NodeInfo {
    #[inline]
    pub unsafe fn MinKey(mut node: *const KnaMap_ValueNode_ptr_NodeInfo_TreeNodeBase) -> *const *mut ValueNode {
        while !(*node).is_leaf {
            node = (*(node as *const KnaMap_ValueNode_ptr_NodeInfo_InternalNode)).children[0];
        }
        KnaMap_ValueNode_ptr_NodeInfo_LeafNode::key(node as *const KnaMap_ValueNode_ptr_NodeInfo_LeafNode, 0)
    }
}

impl KnaMap_ValueNode_ptr_ValueNode_ptr {
    #[inline]
    pub unsafe fn MinKey(mut node: *const KnaMap_ValueNode_ptr_ValueNode_ptr_TreeNodeBase) -> *const *mut ValueNode {
        while !(*node).is_leaf {
            node = (*(node as *const KnaMap_ValueNode_ptr_ValueNode_ptr_InternalNode)).children[0];
        }
        KnaMap_ValueNode_ptr_ValueNode_ptr_LeafNode::key(node as *const KnaMap_ValueNode_ptr_ValueNode_ptr_LeafNode, 0)
    }
}

impl KnaMap_58f6 {
    #[inline]
    pub unsafe fn AllocLeaf(this: *mut Self) -> *mut KnaMap_58f6_LeafNode {
        let mut node = std::ptr::null_mut::<KnaMap_58f6_LeafNode>();
        if !(*(*this).pool_).free_leaves.is_null() {
            node = (*(*this).pool_).free_leaves;
            (*(*this).pool_).free_leaves = *(*node).next_free();
        } else {
            node = Zone::internal_Allocate_LeafNode_usize_55_b3d7c(
                (*(*this).pool_).zone,
                size_of::<KnaMap_58f6_LeafNode>(),
            ) as *mut KnaMap_58f6_LeafNode;
        }
        (*node).base.ref_count = 1;
        (*node).base.num_keys = 0;
        (*node).base.is_leaf = true;
        node
    }
}

impl KnaMap_0f6e {
    #[inline]
    pub unsafe fn AllocLeaf(this: *mut Self) -> *mut KnaMap_0f6e_LeafNode {
        let mut node = std::ptr::null_mut::<KnaMap_0f6e_LeafNode>();
        if !(*(*this).pool_).free_leaves.is_null() {
            node = (*(*this).pool_).free_leaves;
            (*(*this).pool_).free_leaves = *(*node).next_free();
        } else {
            node = Zone::internal_Allocate_LeafNode_usize_55_7f017(
                (*(*this).pool_).zone,
                size_of::<KnaMap_0f6e_LeafNode>(),
            ) as *mut KnaMap_0f6e_LeafNode;
        }
        (*node).base.ref_count = 1;
        (*node).base.num_keys = 0;
        (*node).base.is_leaf = true;
        node
    }
}

impl KnaMap_u32_AvailableExpression {
    #[inline]
    pub unsafe fn AllocLeaf(this: *mut Self) -> *mut KnaMap_u32_AvailableExpression_LeafNode {
        let mut node = std::ptr::null_mut::<KnaMap_u32_AvailableExpression_LeafNode>();
        if !(*(*this).pool_).free_leaves.is_null() {
            node = (*(*this).pool_).free_leaves;
            (*(*this).pool_).free_leaves = *(*node).next_free();
        } else {
            node = Zone::internal_Allocate_LeafNode_usize_55_746b7(
                (*(*this).pool_).zone,
                size_of::<KnaMap_u32_AvailableExpression_LeafNode>(),
            ) as *mut KnaMap_u32_AvailableExpression_LeafNode;
        }
        (*node).base.ref_count = 1;
        (*node).base.num_keys = 0;
        (*node).base.is_leaf = true;
        node
    }
}

impl KnaMap_PropertyKey_959f {
    #[inline]
    pub unsafe fn AllocLeaf(this: *mut Self) -> *mut KnaMap_PropertyKey_959f_LeafNode {
        let mut node = std::ptr::null_mut::<KnaMap_PropertyKey_959f_LeafNode>();
        if !(*(*this).pool_).free_leaves.is_null() {
            node = (*(*this).pool_).free_leaves;
            (*(*this).pool_).free_leaves = *(*node).next_free();
        } else {
            node = Zone::internal_Allocate_LeafNode_usize_55_79d86(
                (*(*this).pool_).zone,
                size_of::<KnaMap_PropertyKey_959f_LeafNode>(),
            ) as *mut KnaMap_PropertyKey_959f_LeafNode;
        }
        (*node).base.ref_count = 1;
        (*node).base.num_keys = 0;
        (*node).base.is_leaf = true;
        node
    }
}

impl KnaMap_ValueNode_ptr_NodeInfo {
    #[inline]
    pub unsafe fn AllocLeaf(this: *mut Self) -> *mut KnaMap_ValueNode_ptr_NodeInfo_LeafNode {
        let mut node = std::ptr::null_mut::<KnaMap_ValueNode_ptr_NodeInfo_LeafNode>();
        if !(*(*this).pool_).free_leaves.is_null() {
            node = (*(*this).pool_).free_leaves;
            (*(*this).pool_).free_leaves = *(*node).next_free();
        } else {
            node = Zone::internal_Allocate_LeafNode_usize_55_8337c(
                (*(*this).pool_).zone,
                size_of::<KnaMap_ValueNode_ptr_NodeInfo_LeafNode>(),
            ) as *mut KnaMap_ValueNode_ptr_NodeInfo_LeafNode;
        }
        (*node).base.ref_count = 1;
        (*node).base.num_keys = 0;
        (*node).base.is_leaf = true;
        node
    }
}

impl KnaMap_ValueNode_ptr_ValueNode_ptr {
    #[inline]
    pub unsafe fn AllocLeaf(this: *mut Self) -> *mut KnaMap_ValueNode_ptr_ValueNode_ptr_LeafNode {
        let mut node = std::ptr::null_mut::<KnaMap_ValueNode_ptr_ValueNode_ptr_LeafNode>();
        if !(*(*this).pool_).free_leaves.is_null() {
            node = (*(*this).pool_).free_leaves;
            (*(*this).pool_).free_leaves = *(*node).next_free();
        } else {
            node = Zone::internal_Allocate_LeafNode_usize_55_09cf1(
                (*(*this).pool_).zone,
                size_of::<KnaMap_ValueNode_ptr_ValueNode_ptr_LeafNode>(),
            ) as *mut KnaMap_ValueNode_ptr_ValueNode_ptr_LeafNode;
        }
        (*node).base.ref_count = 1;
        (*node).base.num_keys = 0;
        (*node).base.is_leaf = true;
        node
    }
}

impl KnaMap_58f6 {
    #[inline]
    pub unsafe fn AllocInternal(this: *mut Self) -> *mut KnaMap_58f6_InternalNode {
        let mut node = std::ptr::null_mut::<KnaMap_58f6_InternalNode>();
        if !(*(*this).pool_).free_internals.is_null() {
            node = (*(*this).pool_).free_internals;
            (*(*this).pool_).free_internals = *(*node).next_free();
        } else {
            node = Zone::internal_Allocate_InternalNode_usize_55_7cbc5(
                (*(*this).pool_).zone,
                size_of::<KnaMap_58f6_InternalNode>(),
            ) as *mut KnaMap_58f6_InternalNode;
        }
        (*node).base.ref_count = 1;
        (*node).base.num_keys = 0;
        (*node).base.is_leaf = false;
        node
    }
}

impl KnaMap_0f6e {
    #[inline]
    pub unsafe fn AllocInternal(this: *mut Self) -> *mut KnaMap_0f6e_InternalNode {
        let mut node = std::ptr::null_mut::<KnaMap_0f6e_InternalNode>();
        if !(*(*this).pool_).free_internals.is_null() {
            node = (*(*this).pool_).free_internals;
            (*(*this).pool_).free_internals = *(*node).next_free();
        } else {
            node = Zone::internal_Allocate_InternalNode_usize_55_3640f(
                (*(*this).pool_).zone,
                size_of::<KnaMap_0f6e_InternalNode>(),
            ) as *mut KnaMap_0f6e_InternalNode;
        }
        (*node).base.ref_count = 1;
        (*node).base.num_keys = 0;
        (*node).base.is_leaf = false;
        node
    }
}

impl KnaMap_u32_AvailableExpression {
    #[inline]
    pub unsafe fn AllocInternal(this: *mut Self) -> *mut KnaMap_u32_AvailableExpression_InternalNode {
        let mut node = std::ptr::null_mut::<KnaMap_u32_AvailableExpression_InternalNode>();
        if !(*(*this).pool_).free_internals.is_null() {
            node = (*(*this).pool_).free_internals;
            (*(*this).pool_).free_internals = *(*node).next_free();
        } else {
            node = Zone::internal_Allocate_InternalNode_usize_55_b12a9(
                (*(*this).pool_).zone,
                size_of::<KnaMap_u32_AvailableExpression_InternalNode>(),
            ) as *mut KnaMap_u32_AvailableExpression_InternalNode;
        }
        (*node).base.ref_count = 1;
        (*node).base.num_keys = 0;
        (*node).base.is_leaf = false;
        node
    }
}

impl KnaMap_PropertyKey_959f {
    #[inline]
    pub unsafe fn AllocInternal(this: *mut Self) -> *mut KnaMap_PropertyKey_959f_InternalNode {
        let mut node = std::ptr::null_mut::<KnaMap_PropertyKey_959f_InternalNode>();
        if !(*(*this).pool_).free_internals.is_null() {
            node = (*(*this).pool_).free_internals;
            (*(*this).pool_).free_internals = *(*node).next_free();
        } else {
            node = Zone::internal_Allocate_InternalNode_usize_55_29bed(
                (*(*this).pool_).zone,
                size_of::<KnaMap_PropertyKey_959f_InternalNode>(),
            ) as *mut KnaMap_PropertyKey_959f_InternalNode;
        }
        (*node).base.ref_count = 1;
        (*node).base.num_keys = 0;
        (*node).base.is_leaf = false;
        node
    }
}

impl KnaMap_ValueNode_ptr_NodeInfo {
    #[inline]
    pub unsafe fn AllocInternal(this: *mut Self) -> *mut KnaMap_ValueNode_ptr_NodeInfo_InternalNode {
        let mut node = std::ptr::null_mut::<KnaMap_ValueNode_ptr_NodeInfo_InternalNode>();
        if !(*(*this).pool_).free_internals.is_null() {
            node = (*(*this).pool_).free_internals;
            (*(*this).pool_).free_internals = *(*node).next_free();
        } else {
            node = Zone::internal_Allocate_InternalNode_usize_55_265d6(
                (*(*this).pool_).zone,
                size_of::<KnaMap_ValueNode_ptr_NodeInfo_InternalNode>(),
            ) as *mut KnaMap_ValueNode_ptr_NodeInfo_InternalNode;
        }
        (*node).base.ref_count = 1;
        (*node).base.num_keys = 0;
        (*node).base.is_leaf = false;
        node
    }
}

impl KnaMap_ValueNode_ptr_ValueNode_ptr {
    #[inline]
    pub unsafe fn AllocInternal(this: *mut Self) -> *mut KnaMap_ValueNode_ptr_ValueNode_ptr_InternalNode {
        let mut node = std::ptr::null_mut::<KnaMap_ValueNode_ptr_ValueNode_ptr_InternalNode>();
        if !(*(*this).pool_).free_internals.is_null() {
            node = (*(*this).pool_).free_internals;
            (*(*this).pool_).free_internals = *(*node).next_free();
        } else {
            node = Zone::internal_Allocate_InternalNode_usize_55_e0e96(
                (*(*this).pool_).zone,
                size_of::<KnaMap_ValueNode_ptr_ValueNode_ptr_InternalNode>(),
            ) as *mut KnaMap_ValueNode_ptr_ValueNode_ptr_InternalNode;
        }
        (*node).base.ref_count = 1;
        (*node).base.num_keys = 0;
        (*node).base.is_leaf = false;
        node
    }
}

impl KnaMap_58f6 {
    #[inline]
    pub unsafe fn AddRef(node: *mut KnaMap_58f6_TreeNodeBase) {
        if !node.is_null() {
            (*node).ref_count = (*node).ref_count.wrapping_add(1);
        }
    }
}

impl KnaMap_0f6e {
    #[inline]
    pub unsafe fn AddRef(node: *mut KnaMap_0f6e_TreeNodeBase) {
        if !node.is_null() {
            (*node).ref_count = (*node).ref_count.wrapping_add(1);
        }
    }
}

impl KnaMap_u32_AvailableExpression {
    #[inline]
    pub unsafe fn AddRef(node: *mut KnaMap_u32_AvailableExpression_TreeNodeBase) {
        if !node.is_null() {
            (*node).ref_count = (*node).ref_count.wrapping_add(1);
        }
    }
}

impl KnaMap_PropertyKey_959f {
    #[inline]
    pub unsafe fn AddRef(node: *mut KnaMap_PropertyKey_959f_TreeNodeBase) {
        if !node.is_null() {
            (*node).ref_count = (*node).ref_count.wrapping_add(1);
        }
    }
}

impl KnaMap_ValueNode_ptr_NodeInfo {
    #[inline]
    pub unsafe fn AddRef(node: *mut KnaMap_ValueNode_ptr_NodeInfo_TreeNodeBase) {
        if !node.is_null() {
            (*node).ref_count = (*node).ref_count.wrapping_add(1);
        }
    }
}

impl KnaMap_ValueNode_ptr_ValueNode_ptr {
    #[inline]
    pub unsafe fn AddRef(node: *mut KnaMap_ValueNode_ptr_ValueNode_ptr_TreeNodeBase) {
        if !node.is_null() {
            (*node).ref_count = (*node).ref_count.wrapping_add(1);
        }
    }
}

impl KnaMap_58f6 {
    #[inline]
    pub unsafe fn Release(this: *mut Self, node: *mut KnaMap_58f6_TreeNodeBase) {
        if node.is_null() {
            return;
        }
        (*node).ref_count = (*node).ref_count.wrapping_sub(1);
        if (*node).ref_count > 0 {
            return;
        }
        if (*node).is_leaf {
            let leaf = node as *mut KnaMap_58f6_LeafNode;
            let entries = KnaMap_58f6_LeafNode::entries(leaf);
            *(*leaf).next_free() = (*(*this).pool_).free_leaves;
            (*(*this).pool_).free_leaves = leaf;
        } else {
            let internal = node as *mut KnaMap_58f6_InternalNode;
            let mut i: usize = 0;
            let n = (*internal).base.num_keys as usize;
            while i <= n {
                Self::Release(this, *(&raw mut (*internal).children as *mut *mut KnaMap_58f6_TreeNodeBase).add(i));
                i = i.wrapping_add(1);
            }
            *(*internal).next_free() = (*(*this).pool_).free_internals;
            (*(*this).pool_).free_internals = internal;
        }
    }
}

impl KnaMap_0f6e {
    #[inline]
    pub unsafe fn Release(this: *mut Self, node: *mut KnaMap_0f6e_TreeNodeBase) {
        if node.is_null() {
            return;
        }
        (*node).ref_count = (*node).ref_count.wrapping_sub(1);
        if (*node).ref_count > 0 {
            return;
        }
        if (*node).is_leaf {
            let leaf = node as *mut KnaMap_0f6e_LeafNode;
            let entries = KnaMap_0f6e_LeafNode::entries(leaf);
            *(*leaf).next_free() = (*(*this).pool_).free_leaves;
            (*(*this).pool_).free_leaves = leaf;
        } else {
            let internal = node as *mut KnaMap_0f6e_InternalNode;
            let mut i: usize = 0;
            let n = (*internal).base.num_keys as usize;
            while i <= n {
                Self::Release(this, *(&raw mut (*internal).children as *mut *mut KnaMap_0f6e_TreeNodeBase).add(i));
                i = i.wrapping_add(1);
            }
            *(*internal).next_free() = (*(*this).pool_).free_internals;
            (*(*this).pool_).free_internals = internal;
        }
    }
}

impl KnaMap_u32_AvailableExpression {
    #[inline]
    pub unsafe fn Release(this: *mut Self, node: *mut KnaMap_u32_AvailableExpression_TreeNodeBase) {
        if node.is_null() {
            return;
        }
        (*node).ref_count = (*node).ref_count.wrapping_sub(1);
        if (*node).ref_count > 0 {
            return;
        }
        if (*node).is_leaf {
            let leaf = node as *mut KnaMap_u32_AvailableExpression_LeafNode;
            let entries = KnaMap_u32_AvailableExpression_LeafNode::entries(leaf);
            *(*leaf).next_free() = (*(*this).pool_).free_leaves;
            (*(*this).pool_).free_leaves = leaf;
        } else {
            let internal = node as *mut KnaMap_u32_AvailableExpression_InternalNode;
            let mut i: usize = 0;
            let n = (*internal).base.num_keys as usize;
            while i <= n {
                Self::Release(
                    this,
                    *(&raw mut (*internal).children as *mut *mut KnaMap_u32_AvailableExpression_TreeNodeBase).add(i),
                );
                i = i.wrapping_add(1);
            }
            *(*internal).next_free() = (*(*this).pool_).free_internals;
            (*(*this).pool_).free_internals = internal;
        }
    }
}

impl KnaMap_PropertyKey_959f {
    #[inline]
    pub unsafe fn Release(this: *mut Self, node: *mut KnaMap_PropertyKey_959f_TreeNodeBase) {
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
                pair_PropertyKey_809d::dtor(entries.add(i));
                i = i.wrapping_add(1);
            }
            *(*leaf).next_free() = (*(*this).pool_).free_leaves;
            (*(*this).pool_).free_leaves = leaf;
        } else {
            let internal = node as *mut KnaMap_PropertyKey_959f_InternalNode;
            let mut i: usize = 0;
            let n = (*internal).base.num_keys as usize;
            while i <= n {
                Self::Release(
                    this,
                    *(&raw mut (*internal).children as *mut *mut KnaMap_PropertyKey_959f_TreeNodeBase).add(i),
                );
                i = i.wrapping_add(1);
            }
            *(*internal).next_free() = (*(*this).pool_).free_internals;
            (*(*this).pool_).free_internals = internal;
        }
    }
}

impl KnaMap_ValueNode_ptr_NodeInfo {
    #[inline]
    pub unsafe fn Release(this: *mut Self, node: *mut KnaMap_ValueNode_ptr_NodeInfo_TreeNodeBase) {
        if node.is_null() {
            return;
        }
        (*node).ref_count = (*node).ref_count.wrapping_sub(1);
        if (*node).ref_count > 0 {
            return;
        }
        if (*node).is_leaf {
            let leaf = node as *mut KnaMap_ValueNode_ptr_NodeInfo_LeafNode;
            let entries = KnaMap_ValueNode_ptr_NodeInfo_LeafNode::entries(leaf);
            *(*leaf).next_free() = (*(*this).pool_).free_leaves;
            (*(*this).pool_).free_leaves = leaf;
        } else {
            let internal = node as *mut KnaMap_ValueNode_ptr_NodeInfo_InternalNode;
            let mut i: usize = 0;
            let n = (*internal).base.num_keys as usize;
            while i <= n {
                Self::Release(
                    this,
                    *(&raw mut (*internal).children as *mut *mut KnaMap_ValueNode_ptr_NodeInfo_TreeNodeBase).add(i),
                );
                i = i.wrapping_add(1);
            }
            *(*internal).next_free() = (*(*this).pool_).free_internals;
            (*(*this).pool_).free_internals = internal;
        }
    }
}

impl KnaMap_ValueNode_ptr_ValueNode_ptr {
    #[inline]
    pub unsafe fn Release(this: *mut Self, node: *mut KnaMap_ValueNode_ptr_ValueNode_ptr_TreeNodeBase) {
        if node.is_null() {
            return;
        }
        (*node).ref_count = (*node).ref_count.wrapping_sub(1);
        if (*node).ref_count > 0 {
            return;
        }
        if (*node).is_leaf {
            let leaf = node as *mut KnaMap_ValueNode_ptr_ValueNode_ptr_LeafNode;
            let entries = KnaMap_ValueNode_ptr_ValueNode_ptr_LeafNode::entries(leaf);
            *(*leaf).next_free() = (*(*this).pool_).free_leaves;
            (*(*this).pool_).free_leaves = leaf;
        } else {
            let internal = node as *mut KnaMap_ValueNode_ptr_ValueNode_ptr_InternalNode;
            let mut i: usize = 0;
            let n = (*internal).base.num_keys as usize;
            while i <= n {
                Self::Release(
                    this,
                    *(&raw mut (*internal).children as *mut *mut KnaMap_ValueNode_ptr_ValueNode_ptr_TreeNodeBase)
                        .add(i),
                );
                i = i.wrapping_add(1);
            }
            *(*internal).next_free() = (*(*this).pool_).free_internals;
            (*(*this).pool_).free_internals = internal;
        }
    }
}

impl KnaMap_58f6 {
    #[inline]
    pub unsafe fn UnshareLeaf(this: *mut Self, old_leaf: *mut KnaMap_58f6_LeafNode) -> *mut KnaMap_58f6_LeafNode {
        let new_leaf = Self::AllocLeaf(this);
        let count = (*old_leaf).base.num_keys as usize;
        (*new_leaf).base.num_keys = count as u16;
        let src = KnaMap_58f6_LeafNode::entries(old_leaf) as *const __Cr_pair_0767_40767;
        let dst = KnaMap_58f6_LeafNode::entries(new_leaf);
        for i in 0..count {
            rt::new_at(dst.add(i), *src.add(i));
        }
        (*old_leaf).base.ref_count = (*old_leaf).base.ref_count.wrapping_sub(1);
        new_leaf
    }
}

impl KnaMap_0f6e {
    #[inline]
    pub unsafe fn UnshareLeaf(this: *mut Self, old_leaf: *mut KnaMap_0f6e_LeafNode) -> *mut KnaMap_0f6e_LeafNode {
        let new_leaf = Self::AllocLeaf(this);
        let count = (*old_leaf).base.num_keys as usize;
        (*new_leaf).base.num_keys = count as u16;
        let src = KnaMap_0f6e_LeafNode::entries(old_leaf) as *const pair_5aab;
        let dst = KnaMap_0f6e_LeafNode::entries(new_leaf);
        for i in 0..count {
            rt::new_at(dst.add(i), *src.add(i));
        }
        (*old_leaf).base.ref_count = (*old_leaf).base.ref_count.wrapping_sub(1);
        new_leaf
    }
}

impl KnaMap_u32_AvailableExpression {
    #[inline]
    pub unsafe fn UnshareLeaf(
        this: *mut Self,
        old_leaf: *mut KnaMap_u32_AvailableExpression_LeafNode,
    ) -> *mut KnaMap_u32_AvailableExpression_LeafNode {
        let new_leaf = Self::AllocLeaf(this);
        let count = (*old_leaf).base.num_keys as usize;
        (*new_leaf).base.num_keys = count as u16;
        let src = KnaMap_u32_AvailableExpression_LeafNode::entries(old_leaf) as *const pair_u32_AvailableExpression;
        let dst = KnaMap_u32_AvailableExpression_LeafNode::entries(new_leaf);
        for i in 0..count {
            rt::new_at(dst.add(i), *src.add(i));
        }
        (*old_leaf).base.ref_count = (*old_leaf).base.ref_count.wrapping_sub(1);
        new_leaf
    }
}

impl KnaMap_PropertyKey_959f {
    #[inline]
    pub unsafe fn UnshareLeaf(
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
}

impl KnaMap_ValueNode_ptr_NodeInfo {
    #[inline]
    pub unsafe fn UnshareLeaf(
        this: *mut Self,
        old_leaf: *mut KnaMap_ValueNode_ptr_NodeInfo_LeafNode,
    ) -> *mut KnaMap_ValueNode_ptr_NodeInfo_LeafNode {
        let new_leaf = Self::AllocLeaf(this);
        let count = (*old_leaf).base.num_keys as usize;
        (*new_leaf).base.num_keys = count as u16;
        let src = KnaMap_ValueNode_ptr_NodeInfo_LeafNode::entries(old_leaf) as *const pair_ValueNode_ptr_NodeInfo;
        let dst = KnaMap_ValueNode_ptr_NodeInfo_LeafNode::entries(new_leaf);
        for i in 0..count {
            rt::new_at(dst.add(i), *src.add(i));
        }
        (*old_leaf).base.ref_count = (*old_leaf).base.ref_count.wrapping_sub(1);
        new_leaf
    }
}

impl KnaMap_ValueNode_ptr_ValueNode_ptr {
    #[inline]
    pub unsafe fn UnshareLeaf(
        this: *mut Self,
        old_leaf: *mut KnaMap_ValueNode_ptr_ValueNode_ptr_LeafNode,
    ) -> *mut KnaMap_ValueNode_ptr_ValueNode_ptr_LeafNode {
        let new_leaf = Self::AllocLeaf(this);
        let count = (*old_leaf).base.num_keys as usize;
        (*new_leaf).base.num_keys = count as u16;
        let src =
            KnaMap_ValueNode_ptr_ValueNode_ptr_LeafNode::entries(old_leaf) as *const pair_ValueNode_ptr_ValueNode_ptr;
        let dst = KnaMap_ValueNode_ptr_ValueNode_ptr_LeafNode::entries(new_leaf);
        for i in 0..count {
            rt::new_at(dst.add(i), *src.add(i));
        }
        (*old_leaf).base.ref_count = (*old_leaf).base.ref_count.wrapping_sub(1);
        new_leaf
    }
}

impl KnaMap_58f6 {
    #[inline]
    pub unsafe fn UnshareInternal(
        this: *mut Self,
        old_internal: *mut KnaMap_58f6_InternalNode,
    ) -> *mut KnaMap_58f6_InternalNode {
        let new_internal = Self::AllocInternal(this);
        let count = (*old_internal).base.num_keys as usize;
        (*new_internal).base.num_keys = count as u16;
        let src_keys = KnaMap_58f6_InternalNode::keys(old_internal) as *const pair_ValueNode_ptr_ValueNode_ptr;
        for i in 0..count {
            Self::SetKey(new_internal, i, *src_keys.add(i));
        }
        let mut i: usize = 0;
        while i <= count {
            let child = *(&raw mut (*old_internal).children as *mut *mut KnaMap_58f6_TreeNodeBase).add(i);
            Self::AddRef(child);
            *(&raw mut (*new_internal).children as *mut *mut KnaMap_58f6_TreeNodeBase).add(i) = child;
            i = i.wrapping_add(1);
        }
        (*old_internal).base.ref_count = (*old_internal).base.ref_count.wrapping_sub(1);
        new_internal
    }
}

impl KnaMap_0f6e {
    #[inline]
    pub unsafe fn UnshareInternal(
        this: *mut Self,
        old_internal: *mut KnaMap_0f6e_InternalNode,
    ) -> *mut KnaMap_0f6e_InternalNode {
        let new_internal = Self::AllocInternal(this);
        let count = (*old_internal).base.num_keys as usize;
        (*new_internal).base.num_keys = count as u16;
        let src_keys = KnaMap_0f6e_InternalNode::keys(old_internal) as *const tuple_ValueNode_ptr_i32;
        for i in 0..count {
            Self::SetKey(new_internal, i, *src_keys.add(i));
        }
        let mut i: usize = 0;
        while i <= count {
            let child = *(&raw mut (*old_internal).children as *mut *mut KnaMap_0f6e_TreeNodeBase).add(i);
            Self::AddRef(child);
            *(&raw mut (*new_internal).children as *mut *mut KnaMap_0f6e_TreeNodeBase).add(i) = child;
            i = i.wrapping_add(1);
        }
        (*old_internal).base.ref_count = (*old_internal).base.ref_count.wrapping_sub(1);
        new_internal
    }
}

impl KnaMap_u32_AvailableExpression {
    #[inline]
    pub unsafe fn UnshareInternal(
        this: *mut Self,
        old_internal: *mut KnaMap_u32_AvailableExpression_InternalNode,
    ) -> *mut KnaMap_u32_AvailableExpression_InternalNode {
        let new_internal = Self::AllocInternal(this);
        let count = (*old_internal).base.num_keys as usize;
        (*new_internal).base.num_keys = count as u16;
        let src_keys = KnaMap_u32_AvailableExpression_InternalNode::keys(old_internal) as *const u32;
        for i in 0..count {
            Self::SetKey(new_internal, i, *src_keys.add(i));
        }
        let mut i: usize = 0;
        while i <= count {
            let child =
                *(&raw mut (*old_internal).children as *mut *mut KnaMap_u32_AvailableExpression_TreeNodeBase).add(i);
            Self::AddRef(child);
            *(&raw mut (*new_internal).children as *mut *mut KnaMap_u32_AvailableExpression_TreeNodeBase).add(i) =
                child;
            i = i.wrapping_add(1);
        }
        (*old_internal).base.ref_count = (*old_internal).base.ref_count.wrapping_sub(1);
        new_internal
    }
}

impl KnaMap_PropertyKey_959f {
    #[inline]
    pub unsafe fn UnshareInternal(
        this: *mut Self,
        old_internal: *mut KnaMap_PropertyKey_959f_InternalNode,
    ) -> *mut KnaMap_PropertyKey_959f_InternalNode {
        let new_internal = Self::AllocInternal(this);
        let count = (*old_internal).base.num_keys as usize;
        (*new_internal).base.num_keys = count as u16;
        let src_keys = KnaMap_PropertyKey_959f_InternalNode::keys(old_internal) as *const PropertyKey;
        for i in 0..count {
            Self::SetKey(new_internal, i, *src_keys.add(i));
        }
        let mut i: usize = 0;
        while i <= count {
            let child = *(&raw mut (*old_internal).children as *mut *mut KnaMap_PropertyKey_959f_TreeNodeBase).add(i);
            Self::AddRef(child);
            *(&raw mut (*new_internal).children as *mut *mut KnaMap_PropertyKey_959f_TreeNodeBase).add(i) = child;
            i = i.wrapping_add(1);
        }
        (*old_internal).base.ref_count = (*old_internal).base.ref_count.wrapping_sub(1);
        new_internal
    }
}

impl KnaMap_ValueNode_ptr_NodeInfo {
    #[inline]
    pub unsafe fn UnshareInternal(
        this: *mut Self,
        old_internal: *mut KnaMap_ValueNode_ptr_NodeInfo_InternalNode,
    ) -> *mut KnaMap_ValueNode_ptr_NodeInfo_InternalNode {
        let new_internal = Self::AllocInternal(this);
        let count = (*old_internal).base.num_keys as usize;
        (*new_internal).base.num_keys = count as u16;
        let src_keys = KnaMap_ValueNode_ptr_NodeInfo_InternalNode::keys(old_internal) as *const *mut ValueNode;
        for i in 0..count {
            Self::SetKey(new_internal, i, *src_keys.add(i));
        }
        let mut i: usize = 0;
        while i <= count {
            let child =
                *(&raw mut (*old_internal).children as *mut *mut KnaMap_ValueNode_ptr_NodeInfo_TreeNodeBase).add(i);
            Self::AddRef(child);
            *(&raw mut (*new_internal).children as *mut *mut KnaMap_ValueNode_ptr_NodeInfo_TreeNodeBase).add(i) = child;
            i = i.wrapping_add(1);
        }
        (*old_internal).base.ref_count = (*old_internal).base.ref_count.wrapping_sub(1);
        new_internal
    }
}

impl KnaMap_ValueNode_ptr_ValueNode_ptr {
    #[inline]
    pub unsafe fn UnshareInternal(
        this: *mut Self,
        old_internal: *mut KnaMap_ValueNode_ptr_ValueNode_ptr_InternalNode,
    ) -> *mut KnaMap_ValueNode_ptr_ValueNode_ptr_InternalNode {
        let new_internal = Self::AllocInternal(this);
        let count = (*old_internal).base.num_keys as usize;
        (*new_internal).base.num_keys = count as u16;
        let src_keys = KnaMap_ValueNode_ptr_ValueNode_ptr_InternalNode::keys(old_internal) as *const *mut ValueNode;
        for i in 0..count {
            Self::SetKey(new_internal, i, *src_keys.add(i));
        }
        let mut i: usize = 0;
        while i <= count {
            let child = *(&raw mut (*old_internal).children
                as *mut *mut KnaMap_ValueNode_ptr_ValueNode_ptr_TreeNodeBase)
                .add(i);
            Self::AddRef(child);
            *(&raw mut (*new_internal).children as *mut *mut KnaMap_ValueNode_ptr_ValueNode_ptr_TreeNodeBase).add(i) =
                child;
            i = i.wrapping_add(1);
        }
        (*old_internal).base.ref_count = (*old_internal).base.ref_count.wrapping_sub(1);
        new_internal
    }
}

impl KnaMap_58f6 {
    #[inline]
    pub unsafe fn UnsharePathToLeaf(
        this: *mut Self,
        path: *mut KnaMap_58f6_PathEntry,
        depth: usize,
        mut leaf: *mut KnaMap_58f6_LeafNode,
    ) -> *mut KnaMap_58f6_LeafNode {
        if depth == 0 {
            if (*leaf).base.ref_count > 1 {
                leaf = Self::UnshareLeaf(this, leaf);
                (*this).root_ = leaf as *mut KnaMap_58f6_TreeNodeBase;
            }
            return leaf;
        }
        if (*(*path.add(0)).parent).base.ref_count > 1 {
            (*path.add(0)).parent = Self::UnshareInternal(this, (*path.add(0)).parent);
            (*this).root_ = (*path.add(0)).parent as *mut KnaMap_58f6_TreeNodeBase;
        }
        for d in 1..depth {
            if (*(*path.add(d)).parent).base.ref_count > 1 {
                (*path.add(d)).parent = Self::UnshareInternal(this, (*path.add(d)).parent);
                *(&raw mut (*(*path.add(d.wrapping_sub(1))).parent).children as *mut *mut KnaMap_58f6_TreeNodeBase)
                    .offset((*path.add(d.wrapping_sub(1))).child_idx as isize) =
                    (*path.add(d)).parent as *mut KnaMap_58f6_TreeNodeBase;
            }
        }
        if (*leaf).base.ref_count > 1 {
            leaf = Self::UnshareLeaf(this, leaf);
            *(&raw mut (*(*path.add(depth.wrapping_sub(1))).parent).children as *mut *mut KnaMap_58f6_TreeNodeBase)
                .offset((*path.add(depth.wrapping_sub(1))).child_idx as isize) = leaf as *mut KnaMap_58f6_TreeNodeBase;
        }
        leaf
    }
}

impl KnaMap_0f6e {
    #[inline]
    pub unsafe fn UnsharePathToLeaf(
        this: *mut Self,
        path: *mut KnaMap_0f6e_PathEntry,
        depth: usize,
        mut leaf: *mut KnaMap_0f6e_LeafNode,
    ) -> *mut KnaMap_0f6e_LeafNode {
        if depth == 0 {
            if (*leaf).base.ref_count > 1 {
                leaf = Self::UnshareLeaf(this, leaf);
                (*this).root_ = leaf as *mut KnaMap_0f6e_TreeNodeBase;
            }
            return leaf;
        }
        if (*(*path.add(0)).parent).base.ref_count > 1 {
            (*path.add(0)).parent = Self::UnshareInternal(this, (*path.add(0)).parent);
            (*this).root_ = (*path.add(0)).parent as *mut KnaMap_0f6e_TreeNodeBase;
        }
        for d in 1..depth {
            if (*(*path.add(d)).parent).base.ref_count > 1 {
                (*path.add(d)).parent = Self::UnshareInternal(this, (*path.add(d)).parent);
                *(&raw mut (*(*path.add(d.wrapping_sub(1))).parent).children as *mut *mut KnaMap_0f6e_TreeNodeBase)
                    .offset((*path.add(d.wrapping_sub(1))).child_idx as isize) =
                    (*path.add(d)).parent as *mut KnaMap_0f6e_TreeNodeBase;
            }
        }
        if (*leaf).base.ref_count > 1 {
            leaf = Self::UnshareLeaf(this, leaf);
            *(&raw mut (*(*path.add(depth.wrapping_sub(1))).parent).children as *mut *mut KnaMap_0f6e_TreeNodeBase)
                .offset((*path.add(depth.wrapping_sub(1))).child_idx as isize) = leaf as *mut KnaMap_0f6e_TreeNodeBase;
        }
        leaf
    }
}

impl KnaMap_u32_AvailableExpression {
    #[inline]
    pub unsafe fn UnsharePathToLeaf(
        this: *mut Self,
        path: *mut KnaMap_u32_AvailableExpression_PathEntry,
        depth: usize,
        mut leaf: *mut KnaMap_u32_AvailableExpression_LeafNode,
    ) -> *mut KnaMap_u32_AvailableExpression_LeafNode {
        if depth == 0 {
            if (*leaf).base.ref_count > 1 {
                leaf = Self::UnshareLeaf(this, leaf);
                (*this).root_ = leaf as *mut KnaMap_u32_AvailableExpression_TreeNodeBase;
            }
            return leaf;
        }
        if (*(*path.add(0)).parent).base.ref_count > 1 {
            (*path.add(0)).parent = Self::UnshareInternal(this, (*path.add(0)).parent);
            (*this).root_ = (*path.add(0)).parent as *mut KnaMap_u32_AvailableExpression_TreeNodeBase;
        }
        for d in 1..depth {
            if (*(*path.add(d)).parent).base.ref_count > 1 {
                (*path.add(d)).parent = Self::UnshareInternal(this, (*path.add(d)).parent);
                *(&raw mut (*(*path.add(d.wrapping_sub(1))).parent).children
                    as *mut *mut KnaMap_u32_AvailableExpression_TreeNodeBase)
                    .offset((*path.add(d.wrapping_sub(1))).child_idx as isize) =
                    (*path.add(d)).parent as *mut KnaMap_u32_AvailableExpression_TreeNodeBase;
            }
        }
        if (*leaf).base.ref_count > 1 {
            leaf = Self::UnshareLeaf(this, leaf);
            *(&raw mut (*(*path.add(depth.wrapping_sub(1))).parent).children
                as *mut *mut KnaMap_u32_AvailableExpression_TreeNodeBase)
                .offset((*path.add(depth.wrapping_sub(1))).child_idx as isize) =
                leaf as *mut KnaMap_u32_AvailableExpression_TreeNodeBase;
        }
        leaf
    }
}

impl KnaMap_PropertyKey_959f {
    #[inline]
    pub unsafe fn UnsharePathToLeaf(
        this: *mut Self,
        path: *mut KnaMap_PropertyKey_959f_PathEntry,
        depth: usize,
        mut leaf: *mut KnaMap_PropertyKey_959f_LeafNode,
    ) -> *mut KnaMap_PropertyKey_959f_LeafNode {
        if depth == 0 {
            if (*leaf).base.ref_count > 1 {
                leaf = Self::UnshareLeaf(this, leaf);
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
            leaf = Self::UnshareLeaf(this, leaf);
            *(&raw mut (*(*path.add(depth.wrapping_sub(1))).parent).children
                as *mut *mut KnaMap_PropertyKey_959f_TreeNodeBase)
                .offset((*path.add(depth.wrapping_sub(1))).child_idx as isize) =
                leaf as *mut KnaMap_PropertyKey_959f_TreeNodeBase;
        }
        leaf
    }
}

impl KnaMap_ValueNode_ptr_NodeInfo {
    #[inline]
    pub unsafe fn UnsharePathToLeaf(
        this: *mut Self,
        path: *mut KnaMap_ValueNode_ptr_NodeInfo_PathEntry,
        depth: usize,
        mut leaf: *mut KnaMap_ValueNode_ptr_NodeInfo_LeafNode,
    ) -> *mut KnaMap_ValueNode_ptr_NodeInfo_LeafNode {
        if depth == 0 {
            if (*leaf).base.ref_count > 1 {
                leaf = Self::UnshareLeaf(this, leaf);
                (*this).root_ = leaf as *mut KnaMap_ValueNode_ptr_NodeInfo_TreeNodeBase;
            }
            return leaf;
        }
        if (*(*path.add(0)).parent).base.ref_count > 1 {
            (*path.add(0)).parent = Self::UnshareInternal(this, (*path.add(0)).parent);
            (*this).root_ = (*path.add(0)).parent as *mut KnaMap_ValueNode_ptr_NodeInfo_TreeNodeBase;
        }
        for d in 1..depth {
            if (*(*path.add(d)).parent).base.ref_count > 1 {
                (*path.add(d)).parent = Self::UnshareInternal(this, (*path.add(d)).parent);
                *(&raw mut (*(*path.add(d.wrapping_sub(1))).parent).children
                    as *mut *mut KnaMap_ValueNode_ptr_NodeInfo_TreeNodeBase)
                    .offset((*path.add(d.wrapping_sub(1))).child_idx as isize) =
                    (*path.add(d)).parent as *mut KnaMap_ValueNode_ptr_NodeInfo_TreeNodeBase;
            }
        }
        if (*leaf).base.ref_count > 1 {
            leaf = Self::UnshareLeaf(this, leaf);
            *(&raw mut (*(*path.add(depth.wrapping_sub(1))).parent).children
                as *mut *mut KnaMap_ValueNode_ptr_NodeInfo_TreeNodeBase)
                .offset((*path.add(depth.wrapping_sub(1))).child_idx as isize) =
                leaf as *mut KnaMap_ValueNode_ptr_NodeInfo_TreeNodeBase;
        }
        leaf
    }
}

impl KnaMap_ValueNode_ptr_ValueNode_ptr {
    #[inline]
    pub unsafe fn UnsharePathToLeaf(
        this: *mut Self,
        path: *mut KnaMap_ValueNode_ptr_ValueNode_ptr_PathEntry,
        depth: usize,
        mut leaf: *mut KnaMap_ValueNode_ptr_ValueNode_ptr_LeafNode,
    ) -> *mut KnaMap_ValueNode_ptr_ValueNode_ptr_LeafNode {
        if depth == 0 {
            if (*leaf).base.ref_count > 1 {
                leaf = Self::UnshareLeaf(this, leaf);
                (*this).root_ = leaf as *mut KnaMap_ValueNode_ptr_ValueNode_ptr_TreeNodeBase;
            }
            return leaf;
        }
        if (*(*path.add(0)).parent).base.ref_count > 1 {
            (*path.add(0)).parent = Self::UnshareInternal(this, (*path.add(0)).parent);
            (*this).root_ = (*path.add(0)).parent as *mut KnaMap_ValueNode_ptr_ValueNode_ptr_TreeNodeBase;
        }
        for d in 1..depth {
            if (*(*path.add(d)).parent).base.ref_count > 1 {
                (*path.add(d)).parent = Self::UnshareInternal(this, (*path.add(d)).parent);
                *(&raw mut (*(*path.add(d.wrapping_sub(1))).parent).children
                    as *mut *mut KnaMap_ValueNode_ptr_ValueNode_ptr_TreeNodeBase)
                    .offset((*path.add(d.wrapping_sub(1))).child_idx as isize) =
                    (*path.add(d)).parent as *mut KnaMap_ValueNode_ptr_ValueNode_ptr_TreeNodeBase;
            }
        }
        if (*leaf).base.ref_count > 1 {
            leaf = Self::UnshareLeaf(this, leaf);
            *(&raw mut (*(*path.add(depth.wrapping_sub(1))).parent).children
                as *mut *mut KnaMap_ValueNode_ptr_ValueNode_ptr_TreeNodeBase)
                .offset((*path.add(depth.wrapping_sub(1))).child_idx as isize) =
                leaf as *mut KnaMap_ValueNode_ptr_ValueNode_ptr_TreeNodeBase;
        }
        leaf
    }
}

impl KnaMap_58f6 {
    #[inline]
    pub unsafe fn FindConstIterator(
        this: *const Self,
        k: *const pair_ValueNode_ptr_ValueNode_ptr,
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
                .add(Self::FindChildIndex(internal, k));
        }
        let leaf = curr as *const KnaMap_58f6_LeafNode;
        let pos = Self::LowerBound(leaf, k);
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
}

impl KnaMap_0f6e {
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
        let mut curr = (*this).root_ as *const KnaMap_0f6e_TreeNodeBase;
        while !(*curr).is_leaf {
            let internal = curr as *const KnaMap_0f6e_InternalNode;
            curr = *(&raw const (*internal).children as *const *mut KnaMap_0f6e_TreeNodeBase)
                .add(Self::FindChildIndex(internal, k));
        }
        let leaf = curr as *const KnaMap_0f6e_LeafNode;
        let pos = Self::LowerBound(leaf, k);
        if pos < (*leaf).base.num_keys as usize && op_eq_ValueNode_ptr_51f4(KnaMap_0f6e_LeafNode::key(leaf, pos), k) {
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
}

impl KnaMap_u32_AvailableExpression {
    #[inline]
    pub unsafe fn FindConstIterator(this: *const Self, k: *const u32) -> KnaMap_u32_AvailableExpression_const_iterator {
        if (*this).root_.is_null() {
            return {
                rt::local!(v_1, KnaMap_u32_AvailableExpression_const_iterator);
                KnaMap_u32_AvailableExpression_const_iterator::ctor(v_1);
                *v_1
            };
        }
        let mut curr = (*this).root_ as *const KnaMap_u32_AvailableExpression_TreeNodeBase;
        while !(*curr).is_leaf {
            let internal = curr as *const KnaMap_u32_AvailableExpression_InternalNode;
            curr = *(&raw const (*internal).children as *const *mut KnaMap_u32_AvailableExpression_TreeNodeBase)
                .add(Self::FindChildIndex(internal, k));
        }
        let leaf = curr as *const KnaMap_u32_AvailableExpression_LeafNode;
        let pos = Self::LowerBound(leaf, k);
        if pos < (*leaf).base.num_keys as usize && *KnaMap_u32_AvailableExpression_LeafNode::key(leaf, pos) == *k {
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
}

impl KnaMap_PropertyKey_959f {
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
}

impl KnaMap_ValueNode_ptr_NodeInfo {
    #[inline]
    pub unsafe fn FindConstIterator(
        this: *const Self,
        k: *const *mut ValueNode,
    ) -> KnaMap_ValueNode_ptr_NodeInfo_const_iterator {
        if (*this).root_.is_null() {
            return {
                rt::local!(v_1, KnaMap_ValueNode_ptr_NodeInfo_const_iterator);
                KnaMap_ValueNode_ptr_NodeInfo_const_iterator::ctor(v_1);
                *v_1
            };
        }
        let mut curr = (*this).root_ as *const KnaMap_ValueNode_ptr_NodeInfo_TreeNodeBase;
        while !(*curr).is_leaf {
            let internal = curr as *const KnaMap_ValueNode_ptr_NodeInfo_InternalNode;
            curr = *(&raw const (*internal).children as *const *mut KnaMap_ValueNode_ptr_NodeInfo_TreeNodeBase)
                .add(Self::FindChildIndex(internal, k));
        }
        let leaf = curr as *const KnaMap_ValueNode_ptr_NodeInfo_LeafNode;
        let pos = Self::LowerBound(leaf, k);
        if pos < (*leaf).base.num_keys as usize && *KnaMap_ValueNode_ptr_NodeInfo_LeafNode::key(leaf, pos) == *k {
            return {
                rt::local!(v_2, KnaMap_ValueNode_ptr_NodeInfo_const_iterator);
                KnaMap_ValueNode_ptr_NodeInfo_const_iterator::ctor_LeafNode_ptr(v_2, leaf, pos as u16);
                *v_2
            };
        }
        {
            rt::local!(v_3, KnaMap_ValueNode_ptr_NodeInfo_const_iterator);
            KnaMap_ValueNode_ptr_NodeInfo_const_iterator::ctor(v_3);
            *v_3
        }
    }
}

impl KnaMap_ValueNode_ptr_ValueNode_ptr {
    #[inline]
    pub unsafe fn FindConstIterator(
        this: *const Self,
        k: *const *mut ValueNode,
    ) -> KnaMap_ValueNode_ptr_ValueNode_ptr_const_iterator {
        if (*this).root_.is_null() {
            return {
                rt::local!(v_1, KnaMap_ValueNode_ptr_ValueNode_ptr_const_iterator);
                KnaMap_ValueNode_ptr_ValueNode_ptr_const_iterator::ctor(v_1);
                *v_1
            };
        }
        let mut curr = (*this).root_ as *const KnaMap_ValueNode_ptr_ValueNode_ptr_TreeNodeBase;
        while !(*curr).is_leaf {
            let internal = curr as *const KnaMap_ValueNode_ptr_ValueNode_ptr_InternalNode;
            curr = *(&raw const (*internal).children as *const *mut KnaMap_ValueNode_ptr_ValueNode_ptr_TreeNodeBase)
                .add(Self::FindChildIndex(internal, k));
        }
        let leaf = curr as *const KnaMap_ValueNode_ptr_ValueNode_ptr_LeafNode;
        let pos = Self::LowerBound(leaf, k);
        if pos < (*leaf).base.num_keys as usize && *KnaMap_ValueNode_ptr_ValueNode_ptr_LeafNode::key(leaf, pos) == *k {
            return {
                rt::local!(v_2, KnaMap_ValueNode_ptr_ValueNode_ptr_const_iterator);
                KnaMap_ValueNode_ptr_ValueNode_ptr_const_iterator::ctor_LeafNode_ptr(v_2, leaf, pos as u16);
                *v_2
            };
        }
        {
            rt::local!(v_3, KnaMap_ValueNode_ptr_ValueNode_ptr_const_iterator);
            KnaMap_ValueNode_ptr_ValueNode_ptr_const_iterator::ctor(v_3);
            *v_3
        }
    }
}

impl KnaMap_58f6 {
    #[inline]
    pub unsafe fn FindMutableEntry(
        this: *mut Self,
        k: *const pair_ValueNode_ptr_ValueNode_ptr,
    ) -> *mut __Cr_pair_0767_40767 {
        if (*this).root_.is_null() {
            return std::ptr::null_mut::<__Cr_pair_0767_40767>();
        }
        rt::local!(path, [KnaMap_58f6_PathEntry; 12]);
        let mut depth: usize = 0;
        let mut curr = (*this).root_;
        while !(*curr).is_leaf {
            let internal = curr as *mut KnaMap_58f6_InternalNode;
            let idx = Self::FindChildIndex(internal, k);
            *(path as *mut KnaMap_58f6_PathEntry).add(depth) =
                KnaMap_58f6_PathEntry { parent: internal, child_idx: idx as u16 };
            depth = depth.wrapping_add(1);
            curr = *(&raw mut (*internal).children as *mut *mut KnaMap_58f6_TreeNodeBase).add(idx);
        }
        let mut leaf = curr as *mut KnaMap_58f6_LeafNode;
        let pos = Self::LowerBound(leaf, k);
        if pos == (*leaf).base.num_keys as usize || !op_eq_ValueNode_ptr_daa7(*KnaMap_58f6_LeafNode::key(leaf, pos), *k)
        {
            return std::ptr::null_mut::<__Cr_pair_0767_40767>();
        }
        leaf = Self::UnsharePathToLeaf(this, path as *mut KnaMap_58f6_PathEntry, depth, leaf);
        KnaMap_58f6_LeafNode::entries(leaf).add(pos)
    }
}

impl KnaMap_0f6e {
    #[inline]
    pub unsafe fn FindMutableEntry(this: *mut Self, k: *const tuple_ValueNode_ptr_i32) -> *mut pair_5aab {
        if (*this).root_.is_null() {
            return std::ptr::null_mut::<pair_5aab>();
        }
        rt::local!(path, [KnaMap_0f6e_PathEntry; 12]);
        let mut depth: usize = 0;
        let mut curr = (*this).root_;
        while !(*curr).is_leaf {
            let internal = curr as *mut KnaMap_0f6e_InternalNode;
            let idx = Self::FindChildIndex(internal, k);
            *(path as *mut KnaMap_0f6e_PathEntry).add(depth) =
                KnaMap_0f6e_PathEntry { parent: internal, child_idx: idx as u16 };
            depth = depth.wrapping_add(1);
            curr = *(&raw mut (*internal).children as *mut *mut KnaMap_0f6e_TreeNodeBase).add(idx);
        }
        let mut leaf = curr as *mut KnaMap_0f6e_LeafNode;
        let pos = Self::LowerBound(leaf, k);
        if pos == (*leaf).base.num_keys as usize || !op_eq_ValueNode_ptr_51f4(KnaMap_0f6e_LeafNode::key(leaf, pos), k) {
            return std::ptr::null_mut::<pair_5aab>();
        }
        leaf = Self::UnsharePathToLeaf(this, path as *mut KnaMap_0f6e_PathEntry, depth, leaf);
        KnaMap_0f6e_LeafNode::entries(leaf).add(pos)
    }
}

impl KnaMap_PropertyKey_959f {
    #[inline]
    pub unsafe fn FindMutableEntry(this: *mut Self, k: *const PropertyKey) -> *mut pair_PropertyKey_809d {
        if (*this).root_.is_null() {
            return std::ptr::null_mut::<pair_PropertyKey_809d>();
        }
        rt::local!(path, [KnaMap_PropertyKey_959f_PathEntry; 12]);
        let mut depth: usize = 0;
        let mut curr = (*this).root_;
        while !(*curr).is_leaf {
            let internal = curr as *mut KnaMap_PropertyKey_959f_InternalNode;
            let idx = Self::FindChildIndex(internal, k);
            *(path as *mut KnaMap_PropertyKey_959f_PathEntry).add(depth) =
                KnaMap_PropertyKey_959f_PathEntry { parent: internal, child_idx: idx as u16 };
            depth = depth.wrapping_add(1);
            curr = *(&raw mut (*internal).children as *mut *mut KnaMap_PropertyKey_959f_TreeNodeBase).add(idx);
        }
        let mut leaf = curr as *mut KnaMap_PropertyKey_959f_LeafNode;
        let pos = Self::LowerBound(leaf, k);
        if pos == (*leaf).base.num_keys as usize || !(*KnaMap_PropertyKey_959f_LeafNode::key(leaf, pos)).op_eq(*k) {
            return std::ptr::null_mut::<pair_PropertyKey_809d>();
        }
        leaf = Self::UnsharePathToLeaf(this, path as *mut KnaMap_PropertyKey_959f_PathEntry, depth, leaf);
        KnaMap_PropertyKey_959f_LeafNode::entries(leaf).add(pos)
    }
}

impl KnaMap_ValueNode_ptr_NodeInfo {
    #[inline]
    pub unsafe fn FindMutableEntry(this: *mut Self, k: *const *mut ValueNode) -> *mut pair_ValueNode_ptr_NodeInfo {
        if (*this).root_.is_null() {
            return std::ptr::null_mut::<pair_ValueNode_ptr_NodeInfo>();
        }
        rt::local!(path, [KnaMap_ValueNode_ptr_NodeInfo_PathEntry; 12]);
        let mut depth: usize = 0;
        let mut curr = (*this).root_;
        while !(*curr).is_leaf {
            let internal = curr as *mut KnaMap_ValueNode_ptr_NodeInfo_InternalNode;
            let idx = Self::FindChildIndex(internal, k);
            *(path as *mut KnaMap_ValueNode_ptr_NodeInfo_PathEntry).add(depth) =
                KnaMap_ValueNode_ptr_NodeInfo_PathEntry { parent: internal, child_idx: idx as u16 };
            depth = depth.wrapping_add(1);
            curr = *(&raw mut (*internal).children as *mut *mut KnaMap_ValueNode_ptr_NodeInfo_TreeNodeBase).add(idx);
        }
        let mut leaf = curr as *mut KnaMap_ValueNode_ptr_NodeInfo_LeafNode;
        let pos = Self::LowerBound(leaf, k);
        if pos == (*leaf).base.num_keys as usize || *KnaMap_ValueNode_ptr_NodeInfo_LeafNode::key(leaf, pos) != *k {
            return std::ptr::null_mut::<pair_ValueNode_ptr_NodeInfo>();
        }
        leaf = Self::UnsharePathToLeaf(this, path as *mut KnaMap_ValueNode_ptr_NodeInfo_PathEntry, depth, leaf);
        KnaMap_ValueNode_ptr_NodeInfo_LeafNode::entries(leaf).add(pos)
    }
}

impl KnaMap_58f6 {
    #[inline]
    pub unsafe fn InsertIntoNonFullLeaf_LoadFixedArrayElement_ptr_ref(
        leaf: *mut KnaMap_58f6_LeafNode,
        pos: usize,
        k: *const pair_ValueNode_ptr_ValueNode_ptr,
        args: *mut *mut LoadFixedArrayElement,
    ) -> *mut __Cr_pair_0767_40767 {
        let entries = KnaMap_58f6_LeafNode::entries(leaf);
        let count = (*leaf).base.num_keys as usize;
        if pos < count {
            rt::new_at(entries.add(count), *entries.add(count.wrapping_sub(1)));
            let mut i: usize = count.wrapping_sub(1);
            while i > pos {
                __Cr_pair_0767_40767::op_assign(entries.add(i), entries.add(i.wrapping_sub(1)));
                i = i.wrapping_sub(1);
            }
        }
        let res: *mut __Cr_pair_0767_40767 = rt::new_at(
            entries.add(pos),
            __Cr_pair_0767_40767::new_1c01(
                piecewise_construct,
                forward_as_tuple_a645(k),
                forward_as_tuple_LoadFixedArrayElement_ptr_ref(args),
            ),
        );
        (*leaf).base.num_keys = count.wrapping_add(1) as u16;
        res
    }

    #[inline]
    pub unsafe fn InsertIntoNonFullLeaf_ValueNode_ptr_ref(
        leaf: *mut KnaMap_58f6_LeafNode,
        pos: usize,
        k: *const pair_ValueNode_ptr_ValueNode_ptr,
        args: *const *mut ValueNode,
    ) -> *mut __Cr_pair_0767_40767 {
        let entries = KnaMap_58f6_LeafNode::entries(leaf);
        let count = (*leaf).base.num_keys as usize;
        if pos < count {
            rt::new_at(entries.add(count), *entries.add(count.wrapping_sub(1)));
            let mut i: usize = count.wrapping_sub(1);
            while i > pos {
                __Cr_pair_0767_40767::op_assign(entries.add(i), entries.add(i.wrapping_sub(1)));
                i = i.wrapping_sub(1);
            }
        }
        let res: *mut __Cr_pair_0767_40767 = rt::new_at(
            entries.add(pos),
            __Cr_pair_0767_40767::new_fc41(
                piecewise_construct,
                forward_as_tuple_a645(k),
                __Cr_forward_as_tuple_ValueNode_ptr_ref_ValueNode_ptr_ref_1154_2f3de(args),
            ),
        );
        (*leaf).base.num_keys = count.wrapping_add(1) as u16;
        res
    }
}

impl KnaMap_0f6e {
    #[inline]
    pub unsafe fn InsertIntoNonFullLeaf(
        leaf: *mut KnaMap_0f6e_LeafNode,
        pos: usize,
        k: *const tuple_ValueNode_ptr_i32,
    ) -> *mut pair_5aab {
        let entries = KnaMap_0f6e_LeafNode::entries(leaf);
        let count = (*leaf).base.num_keys as usize;
        if pos < count {
            rt::new_at(entries.add(count), *entries.add(count.wrapping_sub(1)));
            let mut i: usize = count.wrapping_sub(1);
            while i > pos {
                pair_5aab::op_assign(entries.add(i), entries.add(i.wrapping_sub(1)));
                i = i.wrapping_sub(1);
            }
        }
        let res: *mut pair_5aab = rt::new_at(
            entries.add(pos),
            pair_5aab::new_tuple_ValueNode_ptr_i32_ref(
                piecewise_construct,
                forward_as_tuple_tuple_ValueNode_ptr_i32_ref(k),
                forward_as_tuple(),
            ),
        );
        (*leaf).base.num_keys = count.wrapping_add(1) as u16;
        res
    }

    #[inline]
    pub unsafe fn InsertIntoNonFullLeaf_ValueNode_ptr_ref(
        leaf: *mut KnaMap_0f6e_LeafNode,
        pos: usize,
        k: *const tuple_ValueNode_ptr_i32,
        args: *const *mut ValueNode,
    ) -> *mut pair_5aab {
        let entries = KnaMap_0f6e_LeafNode::entries(leaf);
        let count = (*leaf).base.num_keys as usize;
        if pos < count {
            rt::new_at(entries.add(count), *entries.add(count.wrapping_sub(1)));
            let mut i: usize = count.wrapping_sub(1);
            while i > pos {
                pair_5aab::op_assign(entries.add(i), entries.add(i.wrapping_sub(1)));
                i = i.wrapping_sub(1);
            }
        }
        let res: *mut pair_5aab = rt::new_at(
            entries.add(pos),
            pair_5aab::new_72a9(
                piecewise_construct,
                forward_as_tuple_tuple_ValueNode_ptr_i32_ref(k),
                __Cr_forward_as_tuple_ValueNode_ptr_ref_ValueNode_ptr_ref_1154_2f3de(args),
            ),
        );
        (*leaf).base.num_keys = count.wrapping_add(1) as u16;
        res
    }
}

impl KnaMap_u32_AvailableExpression {
    #[inline]
    pub unsafe fn InsertIntoNonFullLeaf_AvailableExpression_ref(
        leaf: *mut KnaMap_u32_AvailableExpression_LeafNode,
        pos: usize,
        k: *const u32,
        args: *const KnownNodeAspects_AvailableExpression,
    ) -> *mut pair_u32_AvailableExpression {
        let entries = KnaMap_u32_AvailableExpression_LeafNode::entries(leaf);
        let count = (*leaf).base.num_keys as usize;
        if pos < count {
            rt::new_at(entries.add(count), *entries.add(count.wrapping_sub(1)));
            let mut i: usize = count.wrapping_sub(1);
            while i > pos {
                pair_u32_AvailableExpression::op_assign(entries.add(i), entries.add(i.wrapping_sub(1)));
                i = i.wrapping_sub(1);
            }
        }
        let res: *mut pair_u32_AvailableExpression = rt::new_at(entries.add(pos), pair_u32_AvailableExpression::__Cr_new_u32_ref_AvailableExpression_ref_piecewise_construct_t_tuple_u32_ref_tuple_Avail_083fa(piecewise_construct, forward_as_tuple_u32_ref(k), forward_as_tuple_AvailableExpression_ref(args)));
        (*leaf).base.num_keys = count.wrapping_add(1) as u16;
        res
    }

    #[inline]
    pub unsafe fn InsertIntoNonFullLeaf_AvailableExpression(
        leaf: *mut KnaMap_u32_AvailableExpression_LeafNode,
        pos: usize,
        k: *const u32,
        args: *mut KnownNodeAspects_AvailableExpression,
    ) -> *mut pair_u32_AvailableExpression {
        let entries = KnaMap_u32_AvailableExpression_LeafNode::entries(leaf);
        let count = (*leaf).base.num_keys as usize;
        if pos < count {
            rt::new_at(entries.add(count), *entries.add(count.wrapping_sub(1)));
            let mut i: usize = count.wrapping_sub(1);
            while i > pos {
                pair_u32_AvailableExpression::op_assign(entries.add(i), entries.add(i.wrapping_sub(1)));
                i = i.wrapping_sub(1);
            }
        }
        let res: *mut pair_u32_AvailableExpression = rt::new_at(entries.add(pos), pair_u32_AvailableExpression::__Cr_new_u32_ref_AvailableExpression_ref_piecewise_construct_t_tuple_u32_ref_tuple_Avail_2aa76(piecewise_construct, forward_as_tuple_u32_ref(k), forward_as_tuple_AvailableExpression(args)));
        (*leaf).base.num_keys = count.wrapping_add(1) as u16;
        res
    }
}

impl KnaMap_PropertyKey_959f {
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
            let mut i: usize = count.wrapping_sub(1);
            while i > pos {
                pair_PropertyKey_809d::op_assign(entries.add(i), entries.add(i.wrapping_sub(1)));
                i = i.wrapping_sub(1);
            }
            pair_PropertyKey_809d::dtor(entries.add(pos));
        }
        let res: *mut pair_PropertyKey_809d = rt::new_at(
            entries.add(pos),
            pair_PropertyKey_809d::new_PropertyKey_ref_Pool_ptr_ref(
                piecewise_construct,
                forward_as_tuple_PropertyKey_ref(k),
                forward_as_tuple_Pool_ptr(args),
            ),
        );
        (*leaf).base.num_keys = count.wrapping_add(1) as u16;
        res
    }
}

impl KnaMap_ValueNode_ptr_NodeInfo {
    #[inline]
    pub unsafe fn InsertIntoNonFullLeaf(
        leaf: *mut KnaMap_ValueNode_ptr_NodeInfo_LeafNode,
        pos: usize,
        k: *const *mut ValueNode,
    ) -> *mut pair_ValueNode_ptr_NodeInfo {
        let entries = KnaMap_ValueNode_ptr_NodeInfo_LeafNode::entries(leaf);
        let count = (*leaf).base.num_keys as usize;
        if pos < count {
            rt::new_at(entries.add(count), *entries.add(count.wrapping_sub(1)));
            let mut i: usize = count.wrapping_sub(1);
            while i > pos {
                pair_ValueNode_ptr_NodeInfo::op_assign(entries.add(i), entries.add(i.wrapping_sub(1)));
                i = i.wrapping_sub(1);
            }
        }
        let res: *mut pair_ValueNode_ptr_NodeInfo = entries.add(pos);
        pair_ValueNode_ptr_NodeInfo::ctor_ValueNode_ptr_ref(
            res,
            piecewise_construct,
            __Cr_forward_as_tuple_ValueNode_ptr_ref_ValueNode_ptr_ref_1154_2f3de(k),
            forward_as_tuple(),
        );
        (*leaf).base.num_keys = count.wrapping_add(1) as u16;
        res
    }

    #[inline]
    pub unsafe fn InsertIntoNonFullLeaf_NodeInfo_ref(
        leaf: *mut KnaMap_ValueNode_ptr_NodeInfo_LeafNode,
        pos: usize,
        k: *const *mut ValueNode,
        args: *const NodeInfo,
    ) -> *mut pair_ValueNode_ptr_NodeInfo {
        let entries = KnaMap_ValueNode_ptr_NodeInfo_LeafNode::entries(leaf);
        let count = (*leaf).base.num_keys as usize;
        if pos < count {
            rt::new_at(entries.add(count), *entries.add(count.wrapping_sub(1)));
            let mut i: usize = count.wrapping_sub(1);
            while i > pos {
                pair_ValueNode_ptr_NodeInfo::op_assign(entries.add(i), entries.add(i.wrapping_sub(1)));
                i = i.wrapping_sub(1);
            }
        }
        let res: *mut pair_ValueNode_ptr_NodeInfo = rt::new_at(
            entries.add(pos),
            pair_ValueNode_ptr_NodeInfo::new_ValueNode_ptr_ref_NodeInfo_ref(
                piecewise_construct,
                __Cr_forward_as_tuple_ValueNode_ptr_ref_ValueNode_ptr_ref_1154_2f3de(k),
                forward_as_tuple_NodeInfo_ref(args),
            ),
        );
        (*leaf).base.num_keys = count.wrapping_add(1) as u16;
        res
    }
}

impl KnaMap_ValueNode_ptr_ValueNode_ptr {
    #[inline]
    pub unsafe fn InsertIntoNonFullLeaf(
        leaf: *mut KnaMap_ValueNode_ptr_ValueNode_ptr_LeafNode,
        pos: usize,
        k: *const *mut ValueNode,
    ) -> *mut pair_ValueNode_ptr_ValueNode_ptr {
        let entries = KnaMap_ValueNode_ptr_ValueNode_ptr_LeafNode::entries(leaf);
        let count = (*leaf).base.num_keys as usize;
        if pos < count {
            rt::new_at(entries.add(count), *entries.add(count.wrapping_sub(1)));
            let mut i: usize = count.wrapping_sub(1);
            while i > pos {
                pair_ValueNode_ptr_ValueNode_ptr::__Cr_op_assign_pair_ValueNode_ptr_ValueNode_ptr_ref_d7d35(
                    entries.add(i),
                    entries.add(i.wrapping_sub(1)),
                );
                i = i.wrapping_sub(1);
            }
        }
        let res: *mut pair_ValueNode_ptr_ValueNode_ptr = rt::new_at(entries.add(pos), pair_ValueNode_ptr_ValueNode_ptr::__Cr_new_ValueNode_ptr_ref_piecewise_construct_t_tuple_ValueNode_ptr_ref_t_00ea6(piecewise_construct, __Cr_forward_as_tuple_ValueNode_ptr_ref_ValueNode_ptr_ref_1154_2f3de(k), forward_as_tuple()));
        (*leaf).base.num_keys = count.wrapping_add(1) as u16;
        res
    }

    #[inline]
    pub unsafe fn maglev_InsertIntoNonFullLeaf_ValueNode_ptr_ref_LeafNode_ptr_usize_ValueNode_ptr_ref_ValueNode__02eea(
        leaf: *mut KnaMap_ValueNode_ptr_ValueNode_ptr_LeafNode,
        pos: usize,
        k: *const *mut ValueNode,
        args: *mut *mut ValueNode,
    ) -> *mut pair_ValueNode_ptr_ValueNode_ptr {
        let entries = KnaMap_ValueNode_ptr_ValueNode_ptr_LeafNode::entries(leaf);
        let count = (*leaf).base.num_keys as usize;
        if pos < count {
            rt::new_at(entries.add(count), *entries.add(count.wrapping_sub(1)));
            let mut i: usize = count.wrapping_sub(1);
            while i > pos {
                pair_ValueNode_ptr_ValueNode_ptr::__Cr_op_assign_pair_ValueNode_ptr_ValueNode_ptr_ref_d7d35(
                    entries.add(i),
                    entries.add(i.wrapping_sub(1)),
                );
                i = i.wrapping_sub(1);
            }
        }
        let res: *mut pair_ValueNode_ptr_ValueNode_ptr = rt::new_at(
            entries.add(pos),
            pair_ValueNode_ptr_ValueNode_ptr::new_b249(
                piecewise_construct,
                __Cr_forward_as_tuple_ValueNode_ptr_ref_ValueNode_ptr_ref_1154_2f3de(k),
                __Cr_forward_as_tuple_ValueNode_ptr_ref_ValueNode_ptr_ref_1154_1ec5b(args),
            ),
        );
        (*leaf).base.num_keys = count.wrapping_add(1) as u16;
        res
    }

    #[inline]
    pub unsafe fn maglev_InsertIntoNonFullLeaf_ValueNode_ptr_ref_LeafNode_ptr_usize_ValueNode_ptr_ref_ValueNode__04da9(
        leaf: *mut KnaMap_ValueNode_ptr_ValueNode_ptr_LeafNode,
        pos: usize,
        k: *const *mut ValueNode,
        args: *const *mut ValueNode,
    ) -> *mut pair_ValueNode_ptr_ValueNode_ptr {
        let entries = KnaMap_ValueNode_ptr_ValueNode_ptr_LeafNode::entries(leaf);
        let count = (*leaf).base.num_keys as usize;
        if pos < count {
            rt::new_at(entries.add(count), *entries.add(count.wrapping_sub(1)));
            let mut i: usize = count.wrapping_sub(1);
            while i > pos {
                pair_ValueNode_ptr_ValueNode_ptr::__Cr_op_assign_pair_ValueNode_ptr_ValueNode_ptr_ref_d7d35(
                    entries.add(i),
                    entries.add(i.wrapping_sub(1)),
                );
                i = i.wrapping_sub(1);
            }
        }
        let res: *mut pair_ValueNode_ptr_ValueNode_ptr = rt::new_at(
            entries.add(pos),
            pair_ValueNode_ptr_ValueNode_ptr::new_fe6f(
                piecewise_construct,
                __Cr_forward_as_tuple_ValueNode_ptr_ref_ValueNode_ptr_ref_1154_2f3de(k),
                __Cr_forward_as_tuple_ValueNode_ptr_ref_ValueNode_ptr_ref_1154_2f3de(args),
            ),
        );
        (*leaf).base.num_keys = count.wrapping_add(1) as u16;
        res
    }
}

impl KnaMap_58f6 {
    #[inline]
    pub unsafe fn InsertImpl_LoadFixedArrayElement_ptr_ref(
        this: *mut Self,
        k: *const pair_ValueNode_ptr_ValueNode_ptr,
        args: *mut *mut LoadFixedArrayElement,
    ) -> pair_69e9 {
        if (*this).root_.is_null() {
            let mut leaf = Self::AllocLeaf(this);
            let res = Self::InsertIntoNonFullLeaf_LoadFixedArrayElement_ptr_ref(leaf, 0, k, args);
            (*this).root_ = leaf as *mut KnaMap_58f6_TreeNodeBase;
            (*this).size_ = 1;
            return pair_69e9::new_d869(res, true);
        }
        rt::local!(path, [KnaMap_58f6_PathEntry; 12]);
        let mut depth: usize = 0;
        let mut curr = (*this).root_;
        while !(*curr).is_leaf {
            let internal = curr as *mut KnaMap_58f6_InternalNode;
            let idx = Self::FindChildIndex(internal, k);
            *(path as *mut KnaMap_58f6_PathEntry).add(depth) =
                KnaMap_58f6_PathEntry { parent: internal, child_idx: idx as u16 };
            depth = depth.wrapping_add(1);
            curr = *(&raw mut (*internal).children as *mut *mut KnaMap_58f6_TreeNodeBase).add(idx);
        }
        let mut leaf = curr as *mut KnaMap_58f6_LeafNode;
        let pos = Self::LowerBound(leaf, k);
        leaf = Self::UnsharePathToLeaf(this, path as *mut KnaMap_58f6_PathEntry, depth, leaf);
        if pos < (*leaf).base.num_keys as usize && op_eq_ValueNode_ptr_daa7(*KnaMap_58f6_LeafNode::key(leaf, pos), *k) {
            return pair_69e9::new_ac02(KnaMap_58f6_LeafNode::entries(leaf).add(pos), false);
        }
        (*this).size_ = (*this).size_.wrapping_add(1);
        if (*leaf).base.num_keys < 8 {
            return pair_69e9::new_ac02(
                Self::InsertIntoNonFullLeaf_LoadFixedArrayElement_ptr_ref(leaf, pos, k, args),
                true,
            );
        }
        // Split full leaf into `leaf` (left) and `right`.
        let right = Self::AllocLeaf(this);
        let mut inserted_ptr: *mut __Cr_pair_0767_40767 = std::ptr::null_mut::<__Cr_pair_0767_40767>();
        let left_entries = KnaMap_58f6_LeafNode::entries(leaf);
        let right_entries = KnaMap_58f6_LeafNode::entries(right);
        if pos <= Self::kMinKeys {
            for i in 0..Self::kMinKeys {
                rt::new_at(right_entries.add(i), *left_entries.add(Self::kMinKeys.wrapping_add(i)));
            }
            (*right).base.num_keys = Self::kMinKeys as u16;
            (*leaf).base.num_keys = Self::kMinKeys as u16;
            inserted_ptr = Self::InsertIntoNonFullLeaf_LoadFixedArrayElement_ptr_ref(leaf, pos, k, args);
        } else {
            let kSplit: usize = Self::kMinKeys + 1;
            let kRightInitial: usize = 3;
            for i in 0..kRightInitial {
                rt::new_at(right_entries.add(i), *left_entries.add(kSplit.wrapping_add(i)));
            }
            (*leaf).base.num_keys = kSplit as u16;
            (*right).base.num_keys = kRightInitial as u16;
            inserted_ptr =
                Self::InsertIntoNonFullLeaf_LoadFixedArrayElement_ptr_ref(right, pos.wrapping_sub(kSplit), k, args);
        }
        let mut up_key = *KnaMap_58f6_LeafNode::key(right, 0);
        let mut up_child = right as *mut KnaMap_58f6_TreeNodeBase;
        let mut d: i32 = (depth as i32).wrapping_sub(1);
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
                    return pair_69e9::new_d869(inserted_ptr, true);
                }
                // Split full InternalNode `parent`.
                rt::local!(tmp_keys_buf, rt::Align8<[i8; 144]>);
                let tmp_keys = launder_pair_ValueNode_ptr_ValueNode_ptr(
                    &raw mut (*tmp_keys_buf).0 as *mut pair_ValueNode_ptr_ValueNode_ptr,
                );
                rt::local!(tmp_children, [*mut KnaMap_58f6_TreeNodeBase; 10]);
                let p_keys = KnaMap_58f6_InternalNode::keys(parent) as *const pair_ValueNode_ptr_ValueNode_ptr;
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
                (*parent).base.num_keys = Self::kMinKeys as u16;
                for i in 0..Self::kMinKeys {
                    Self::SetKey(parent, i, *tmp_keys.add(i));
                    *(&raw mut (*parent).children as *mut *mut KnaMap_58f6_TreeNodeBase).add(i) =
                        *(tmp_children as *mut *mut KnaMap_58f6_TreeNodeBase).add(i);
                }
                (*parent).children[4] = (*tmp_children)[4];
                let right_internal = Self::AllocInternal(this);
                (*right_internal).base.num_keys = Self::kMinKeys as u16;
                for i in 0..Self::kMinKeys {
                    Self::SetKey(right_internal, i, *tmp_keys.add((Self::kMinKeys + 1).wrapping_add(i)));
                    *(&raw mut (*right_internal).children as *mut *mut KnaMap_58f6_TreeNodeBase).add(i) =
                        *(tmp_children as *mut *mut KnaMap_58f6_TreeNodeBase).add((Self::kMinKeys + 1).wrapping_add(i));
                }
                (*right_internal).children[4] = (*tmp_children)[9];
                pair_ValueNode_ptr_ValueNode_ptr::__Cr_op_assign_pair_ValueNode_ptr_ValueNode_ptr_ref_ac1f1(
                    &raw mut up_key,
                    tmp_keys.add(Self::kMinKeys),
                );
                up_child = right_internal as *mut KnaMap_58f6_TreeNodeBase;
            }
            d = d.wrapping_sub(1);
        }
        let _cmp = CmpLTImpl_usize_usize(depth.wrapping_add(1), Self::kMaxDepth);
        rt::check!(_cmp, V8_Fatal, c"depth + 1 < kMaxDepth");
        let new_root = Self::AllocInternal(this);
        (*new_root).base.num_keys = 1;
        Self::SetKey(new_root, 0, up_key);
        (*new_root).children[0] = (*this).root_;
        (*new_root).children[1] = up_child;
        (*this).root_ = new_root as *mut KnaMap_58f6_TreeNodeBase;
        pair_69e9::new_d869(inserted_ptr, true)
    }

    #[inline]
    pub unsafe fn InsertImpl_ValueNode_ptr_ref(
        this: *mut Self,
        k: *const pair_ValueNode_ptr_ValueNode_ptr,
        args: *const *mut ValueNode,
    ) -> pair_69e9 {
        if (*this).root_.is_null() {
            let mut leaf = Self::AllocLeaf(this);
            let res = Self::InsertIntoNonFullLeaf_ValueNode_ptr_ref(leaf, 0, k, args);
            (*this).root_ = leaf as *mut KnaMap_58f6_TreeNodeBase;
            (*this).size_ = 1;
            return pair_69e9::new_d869(res, true);
        }
        rt::local!(path, [KnaMap_58f6_PathEntry; 12]);
        let mut depth: usize = 0;
        let mut curr = (*this).root_;
        while !(*curr).is_leaf {
            let internal = curr as *mut KnaMap_58f6_InternalNode;
            let idx = Self::FindChildIndex(internal, k);
            *(path as *mut KnaMap_58f6_PathEntry).add(depth) =
                KnaMap_58f6_PathEntry { parent: internal, child_idx: idx as u16 };
            depth = depth.wrapping_add(1);
            curr = *(&raw mut (*internal).children as *mut *mut KnaMap_58f6_TreeNodeBase).add(idx);
        }
        let mut leaf = curr as *mut KnaMap_58f6_LeafNode;
        let pos = Self::LowerBound(leaf, k);
        leaf = Self::UnsharePathToLeaf(this, path as *mut KnaMap_58f6_PathEntry, depth, leaf);
        if pos < (*leaf).base.num_keys as usize && op_eq_ValueNode_ptr_daa7(*KnaMap_58f6_LeafNode::key(leaf, pos), *k) {
            return pair_69e9::new_ac02(KnaMap_58f6_LeafNode::entries(leaf).add(pos), false);
        }
        (*this).size_ = (*this).size_.wrapping_add(1);
        if (*leaf).base.num_keys < 8 {
            return pair_69e9::new_ac02(Self::InsertIntoNonFullLeaf_ValueNode_ptr_ref(leaf, pos, k, args), true);
        }
        // Split full leaf into `leaf` (left) and `right`.
        let right = Self::AllocLeaf(this);
        let mut inserted_ptr: *mut __Cr_pair_0767_40767 = std::ptr::null_mut::<__Cr_pair_0767_40767>();
        let left_entries = KnaMap_58f6_LeafNode::entries(leaf);
        let right_entries = KnaMap_58f6_LeafNode::entries(right);
        if pos <= Self::kMinKeys {
            for i in 0..Self::kMinKeys {
                rt::new_at(right_entries.add(i), *left_entries.add(Self::kMinKeys.wrapping_add(i)));
            }
            (*right).base.num_keys = Self::kMinKeys as u16;
            (*leaf).base.num_keys = Self::kMinKeys as u16;
            inserted_ptr = Self::InsertIntoNonFullLeaf_ValueNode_ptr_ref(leaf, pos, k, args);
        } else {
            let kSplit: usize = Self::kMinKeys + 1;
            let kRightInitial: usize = 3;
            for i in 0..kRightInitial {
                rt::new_at(right_entries.add(i), *left_entries.add(kSplit.wrapping_add(i)));
            }
            (*leaf).base.num_keys = kSplit as u16;
            (*right).base.num_keys = kRightInitial as u16;
            inserted_ptr = Self::InsertIntoNonFullLeaf_ValueNode_ptr_ref(right, pos.wrapping_sub(kSplit), k, args);
        }
        let mut up_key = *KnaMap_58f6_LeafNode::key(right, 0);
        let mut up_child = right as *mut KnaMap_58f6_TreeNodeBase;
        let mut d: i32 = (depth as i32).wrapping_sub(1);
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
                    return pair_69e9::new_d869(inserted_ptr, true);
                }
                // Split full InternalNode `parent`.
                rt::local!(tmp_keys_buf, rt::Align8<[i8; 144]>);
                let tmp_keys = launder_pair_ValueNode_ptr_ValueNode_ptr(
                    &raw mut (*tmp_keys_buf).0 as *mut pair_ValueNode_ptr_ValueNode_ptr,
                );
                rt::local!(tmp_children, [*mut KnaMap_58f6_TreeNodeBase; 10]);
                let p_keys = KnaMap_58f6_InternalNode::keys(parent) as *const pair_ValueNode_ptr_ValueNode_ptr;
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
                (*parent).base.num_keys = Self::kMinKeys as u16;
                for i in 0..Self::kMinKeys {
                    Self::SetKey(parent, i, *tmp_keys.add(i));
                    *(&raw mut (*parent).children as *mut *mut KnaMap_58f6_TreeNodeBase).add(i) =
                        *(tmp_children as *mut *mut KnaMap_58f6_TreeNodeBase).add(i);
                }
                (*parent).children[4] = (*tmp_children)[4];
                let right_internal = Self::AllocInternal(this);
                (*right_internal).base.num_keys = Self::kMinKeys as u16;
                for i in 0..Self::kMinKeys {
                    Self::SetKey(right_internal, i, *tmp_keys.add((Self::kMinKeys + 1).wrapping_add(i)));
                    *(&raw mut (*right_internal).children as *mut *mut KnaMap_58f6_TreeNodeBase).add(i) =
                        *(tmp_children as *mut *mut KnaMap_58f6_TreeNodeBase).add((Self::kMinKeys + 1).wrapping_add(i));
                }
                (*right_internal).children[4] = (*tmp_children)[9];
                pair_ValueNode_ptr_ValueNode_ptr::__Cr_op_assign_pair_ValueNode_ptr_ValueNode_ptr_ref_ac1f1(
                    &raw mut up_key,
                    tmp_keys.add(Self::kMinKeys),
                );
                up_child = right_internal as *mut KnaMap_58f6_TreeNodeBase;
            }
            d = d.wrapping_sub(1);
        }
        let _cmp = CmpLTImpl_usize_usize(depth.wrapping_add(1), Self::kMaxDepth);
        rt::check!(_cmp, V8_Fatal, c"depth + 1 < kMaxDepth");
        let new_root = Self::AllocInternal(this);
        (*new_root).base.num_keys = 1;
        Self::SetKey(new_root, 0, up_key);
        (*new_root).children[0] = (*this).root_;
        (*new_root).children[1] = up_child;
        (*this).root_ = new_root as *mut KnaMap_58f6_TreeNodeBase;
        pair_69e9::new_d869(inserted_ptr, true)
    }
}

impl KnaMap_0f6e {
    #[inline]
    pub unsafe fn InsertImpl(this: *mut Self, k: *const tuple_ValueNode_ptr_i32) -> pair_7781 {
        if (*this).root_.is_null() {
            let mut leaf = Self::AllocLeaf(this);
            let res = Self::InsertIntoNonFullLeaf(leaf, 0, k);
            (*this).root_ = leaf as *mut KnaMap_0f6e_TreeNodeBase;
            (*this).size_ = 1;
            return pair_7781::new_248a(res, true);
        }
        rt::local!(path, [KnaMap_0f6e_PathEntry; 12]);
        let mut depth: usize = 0;
        let mut curr = (*this).root_;
        while !(*curr).is_leaf {
            let internal = curr as *mut KnaMap_0f6e_InternalNode;
            let idx = Self::FindChildIndex(internal, k);
            *(path as *mut KnaMap_0f6e_PathEntry).add(depth) =
                KnaMap_0f6e_PathEntry { parent: internal, child_idx: idx as u16 };
            depth = depth.wrapping_add(1);
            curr = *(&raw mut (*internal).children as *mut *mut KnaMap_0f6e_TreeNodeBase).add(idx);
        }
        let mut leaf = curr as *mut KnaMap_0f6e_LeafNode;
        let pos = Self::LowerBound(leaf, k);
        leaf = Self::UnsharePathToLeaf(this, path as *mut KnaMap_0f6e_PathEntry, depth, leaf);
        if pos < (*leaf).base.num_keys as usize && op_eq_ValueNode_ptr_51f4(KnaMap_0f6e_LeafNode::key(leaf, pos), k) {
            return pair_7781::new_72b5(KnaMap_0f6e_LeafNode::entries(leaf).add(pos), false);
        }
        (*this).size_ = (*this).size_.wrapping_add(1);
        if (*leaf).base.num_keys < 8 {
            return pair_7781::new_72b5(Self::InsertIntoNonFullLeaf(leaf, pos, k), true);
        }
        // Split full leaf into `leaf` (left) and `right`.
        let right = Self::AllocLeaf(this);
        let mut inserted_ptr: *mut pair_5aab = std::ptr::null_mut::<pair_5aab>();
        let left_entries = KnaMap_0f6e_LeafNode::entries(leaf);
        let right_entries = KnaMap_0f6e_LeafNode::entries(right);
        if pos <= Self::kMinKeys {
            for i in 0..Self::kMinKeys {
                rt::new_at(right_entries.add(i), *left_entries.add(Self::kMinKeys.wrapping_add(i)));
            }
            (*right).base.num_keys = Self::kMinKeys as u16;
            (*leaf).base.num_keys = Self::kMinKeys as u16;
            inserted_ptr = Self::InsertIntoNonFullLeaf(leaf, pos, k);
        } else {
            let kSplit: usize = Self::kMinKeys + 1;
            let kRightInitial: usize = 3;
            for i in 0..kRightInitial {
                rt::new_at(right_entries.add(i), *left_entries.add(kSplit.wrapping_add(i)));
            }
            (*leaf).base.num_keys = kSplit as u16;
            (*right).base.num_keys = kRightInitial as u16;
            inserted_ptr = Self::InsertIntoNonFullLeaf(right, pos.wrapping_sub(kSplit), k);
        }
        let mut up_key = *KnaMap_0f6e_LeafNode::key(right, 0);
        let mut up_child = right as *mut KnaMap_0f6e_TreeNodeBase;
        let mut d: i32 = (depth as i32).wrapping_sub(1);
        while d >= 0 {
            {
                let parent = (*(path as *mut KnaMap_0f6e_PathEntry).offset(d as isize)).parent;
                let idx = (*(path as *mut KnaMap_0f6e_PathEntry).offset(d as isize)).child_idx as usize;
                let p_count = (*parent).base.num_keys as usize;
                if p_count < 8 {
                    let p_keys = KnaMap_0f6e_InternalNode::keys(parent);
                    let mut i = p_count;
                    while i > idx {
                        Self::SetKey(parent, i, *p_keys.add(i.wrapping_sub(1)));
                        *(&raw mut (*parent).children as *mut *mut KnaMap_0f6e_TreeNodeBase).add(i.wrapping_add(1)) =
                            *(&raw mut (*parent).children as *mut *mut KnaMap_0f6e_TreeNodeBase).add(i);
                        i = i.wrapping_sub(1);
                    }
                    Self::SetKey(parent, idx, up_key);
                    *(&raw mut (*parent).children as *mut *mut KnaMap_0f6e_TreeNodeBase).add(idx.wrapping_add(1)) =
                        up_child;
                    (*parent).base.num_keys = p_count.wrapping_add(1) as u16;
                    return pair_7781::new_248a(inserted_ptr, true);
                }
                // Split full InternalNode `parent`.
                rt::local!(tmp_keys_buf, rt::Align8<[i8; 144]>);
                let tmp_keys =
                    launder_tuple_ValueNode_ptr_i32(&raw mut (*tmp_keys_buf).0 as *mut tuple_ValueNode_ptr_i32);
                rt::local!(tmp_children, [*mut KnaMap_0f6e_TreeNodeBase; 10]);
                let p_keys = KnaMap_0f6e_InternalNode::keys(parent) as *const tuple_ValueNode_ptr_i32;
                for i in 0..idx {
                    rt::new_at(tmp_keys.add(i), *p_keys.add(i));
                    *(tmp_children as *mut *mut KnaMap_0f6e_TreeNodeBase).add(i) =
                        *(&raw mut (*parent).children as *mut *mut KnaMap_0f6e_TreeNodeBase).add(i);
                }
                *(tmp_children as *mut *mut KnaMap_0f6e_TreeNodeBase).add(idx) =
                    *(&raw mut (*parent).children as *mut *mut KnaMap_0f6e_TreeNodeBase).add(idx);
                rt::new_at(tmp_keys.add(idx), up_key);
                *(tmp_children as *mut *mut KnaMap_0f6e_TreeNodeBase).add(idx.wrapping_add(1)) = up_child;
                for i in idx..8 {
                    rt::new_at(tmp_keys.add(i.wrapping_add(1)), *p_keys.add(i));
                    *(tmp_children as *mut *mut KnaMap_0f6e_TreeNodeBase).add(i.wrapping_add(2)) =
                        *(&raw mut (*parent).children as *mut *mut KnaMap_0f6e_TreeNodeBase).add(i.wrapping_add(1));
                }
                (*parent).base.num_keys = Self::kMinKeys as u16;
                for i in 0..Self::kMinKeys {
                    Self::SetKey(parent, i, *tmp_keys.add(i));
                    *(&raw mut (*parent).children as *mut *mut KnaMap_0f6e_TreeNodeBase).add(i) =
                        *(tmp_children as *mut *mut KnaMap_0f6e_TreeNodeBase).add(i);
                }
                (*parent).children[4] = (*tmp_children)[4];
                let right_internal = Self::AllocInternal(this);
                (*right_internal).base.num_keys = Self::kMinKeys as u16;
                for i in 0..Self::kMinKeys {
                    Self::SetKey(right_internal, i, *tmp_keys.add((Self::kMinKeys + 1).wrapping_add(i)));
                    *(&raw mut (*right_internal).children as *mut *mut KnaMap_0f6e_TreeNodeBase).add(i) =
                        *(tmp_children as *mut *mut KnaMap_0f6e_TreeNodeBase).add((Self::kMinKeys + 1).wrapping_add(i));
                }
                (*right_internal).children[4] = (*tmp_children)[9];
                tuple_ValueNode_ptr_i32::__Cr_op_assign_tuple_ValueNode_ptr_i32_ref_6937f(
                    &raw mut up_key,
                    tmp_keys.add(Self::kMinKeys),
                );
                up_child = right_internal as *mut KnaMap_0f6e_TreeNodeBase;
            }
            d = d.wrapping_sub(1);
        }
        let _cmp = CmpLTImpl_usize_usize(depth.wrapping_add(1), Self::kMaxDepth);
        rt::check!(_cmp, V8_Fatal, c"depth + 1 < kMaxDepth");
        let new_root = Self::AllocInternal(this);
        (*new_root).base.num_keys = 1;
        Self::SetKey(new_root, 0, up_key);
        (*new_root).children[0] = (*this).root_;
        (*new_root).children[1] = up_child;
        (*this).root_ = new_root as *mut KnaMap_0f6e_TreeNodeBase;
        pair_7781::new_248a(inserted_ptr, true)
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
            (*this).root_ = leaf as *mut KnaMap_0f6e_TreeNodeBase;
            (*this).size_ = 1;
            return pair_7781::new_248a(res, true);
        }
        rt::local!(path, [KnaMap_0f6e_PathEntry; 12]);
        let mut depth: usize = 0;
        let mut curr = (*this).root_;
        while !(*curr).is_leaf {
            let internal = curr as *mut KnaMap_0f6e_InternalNode;
            let idx = Self::FindChildIndex(internal, k);
            *(path as *mut KnaMap_0f6e_PathEntry).add(depth) =
                KnaMap_0f6e_PathEntry { parent: internal, child_idx: idx as u16 };
            depth = depth.wrapping_add(1);
            curr = *(&raw mut (*internal).children as *mut *mut KnaMap_0f6e_TreeNodeBase).add(idx);
        }
        let mut leaf = curr as *mut KnaMap_0f6e_LeafNode;
        let pos = Self::LowerBound(leaf, k);
        leaf = Self::UnsharePathToLeaf(this, path as *mut KnaMap_0f6e_PathEntry, depth, leaf);
        if pos < (*leaf).base.num_keys as usize && op_eq_ValueNode_ptr_51f4(KnaMap_0f6e_LeafNode::key(leaf, pos), k) {
            return pair_7781::new_72b5(KnaMap_0f6e_LeafNode::entries(leaf).add(pos), false);
        }
        (*this).size_ = (*this).size_.wrapping_add(1);
        if (*leaf).base.num_keys < 8 {
            return pair_7781::new_72b5(Self::InsertIntoNonFullLeaf_ValueNode_ptr_ref(leaf, pos, k, args), true);
        }
        // Split full leaf into `leaf` (left) and `right`.
        let right = Self::AllocLeaf(this);
        let mut inserted_ptr: *mut pair_5aab = std::ptr::null_mut::<pair_5aab>();
        let left_entries = KnaMap_0f6e_LeafNode::entries(leaf);
        let right_entries = KnaMap_0f6e_LeafNode::entries(right);
        if pos <= Self::kMinKeys {
            for i in 0..Self::kMinKeys {
                rt::new_at(right_entries.add(i), *left_entries.add(Self::kMinKeys.wrapping_add(i)));
            }
            (*right).base.num_keys = Self::kMinKeys as u16;
            (*leaf).base.num_keys = Self::kMinKeys as u16;
            inserted_ptr = Self::InsertIntoNonFullLeaf_ValueNode_ptr_ref(leaf, pos, k, args);
        } else {
            let kSplit: usize = Self::kMinKeys + 1;
            let kRightInitial: usize = 3;
            for i in 0..kRightInitial {
                rt::new_at(right_entries.add(i), *left_entries.add(kSplit.wrapping_add(i)));
            }
            (*leaf).base.num_keys = kSplit as u16;
            (*right).base.num_keys = kRightInitial as u16;
            inserted_ptr = Self::InsertIntoNonFullLeaf_ValueNode_ptr_ref(right, pos.wrapping_sub(kSplit), k, args);
        }
        let mut up_key = *KnaMap_0f6e_LeafNode::key(right, 0);
        let mut up_child = right as *mut KnaMap_0f6e_TreeNodeBase;
        let mut d: i32 = (depth as i32).wrapping_sub(1);
        while d >= 0 {
            {
                let parent = (*(path as *mut KnaMap_0f6e_PathEntry).offset(d as isize)).parent;
                let idx = (*(path as *mut KnaMap_0f6e_PathEntry).offset(d as isize)).child_idx as usize;
                let p_count = (*parent).base.num_keys as usize;
                if p_count < 8 {
                    let p_keys = KnaMap_0f6e_InternalNode::keys(parent);
                    let mut i = p_count;
                    while i > idx {
                        Self::SetKey(parent, i, *p_keys.add(i.wrapping_sub(1)));
                        *(&raw mut (*parent).children as *mut *mut KnaMap_0f6e_TreeNodeBase).add(i.wrapping_add(1)) =
                            *(&raw mut (*parent).children as *mut *mut KnaMap_0f6e_TreeNodeBase).add(i);
                        i = i.wrapping_sub(1);
                    }
                    Self::SetKey(parent, idx, up_key);
                    *(&raw mut (*parent).children as *mut *mut KnaMap_0f6e_TreeNodeBase).add(idx.wrapping_add(1)) =
                        up_child;
                    (*parent).base.num_keys = p_count.wrapping_add(1) as u16;
                    return pair_7781::new_248a(inserted_ptr, true);
                }
                // Split full InternalNode `parent`.
                rt::local!(tmp_keys_buf, rt::Align8<[i8; 144]>);
                let tmp_keys =
                    launder_tuple_ValueNode_ptr_i32(&raw mut (*tmp_keys_buf).0 as *mut tuple_ValueNode_ptr_i32);
                rt::local!(tmp_children, [*mut KnaMap_0f6e_TreeNodeBase; 10]);
                let p_keys = KnaMap_0f6e_InternalNode::keys(parent) as *const tuple_ValueNode_ptr_i32;
                for i in 0..idx {
                    rt::new_at(tmp_keys.add(i), *p_keys.add(i));
                    *(tmp_children as *mut *mut KnaMap_0f6e_TreeNodeBase).add(i) =
                        *(&raw mut (*parent).children as *mut *mut KnaMap_0f6e_TreeNodeBase).add(i);
                }
                *(tmp_children as *mut *mut KnaMap_0f6e_TreeNodeBase).add(idx) =
                    *(&raw mut (*parent).children as *mut *mut KnaMap_0f6e_TreeNodeBase).add(idx);
                rt::new_at(tmp_keys.add(idx), up_key);
                *(tmp_children as *mut *mut KnaMap_0f6e_TreeNodeBase).add(idx.wrapping_add(1)) = up_child;
                for i in idx..8 {
                    rt::new_at(tmp_keys.add(i.wrapping_add(1)), *p_keys.add(i));
                    *(tmp_children as *mut *mut KnaMap_0f6e_TreeNodeBase).add(i.wrapping_add(2)) =
                        *(&raw mut (*parent).children as *mut *mut KnaMap_0f6e_TreeNodeBase).add(i.wrapping_add(1));
                }
                (*parent).base.num_keys = Self::kMinKeys as u16;
                for i in 0..Self::kMinKeys {
                    Self::SetKey(parent, i, *tmp_keys.add(i));
                    *(&raw mut (*parent).children as *mut *mut KnaMap_0f6e_TreeNodeBase).add(i) =
                        *(tmp_children as *mut *mut KnaMap_0f6e_TreeNodeBase).add(i);
                }
                (*parent).children[4] = (*tmp_children)[4];
                let right_internal = Self::AllocInternal(this);
                (*right_internal).base.num_keys = Self::kMinKeys as u16;
                for i in 0..Self::kMinKeys {
                    Self::SetKey(right_internal, i, *tmp_keys.add((Self::kMinKeys + 1).wrapping_add(i)));
                    *(&raw mut (*right_internal).children as *mut *mut KnaMap_0f6e_TreeNodeBase).add(i) =
                        *(tmp_children as *mut *mut KnaMap_0f6e_TreeNodeBase).add((Self::kMinKeys + 1).wrapping_add(i));
                }
                (*right_internal).children[4] = (*tmp_children)[9];
                tuple_ValueNode_ptr_i32::__Cr_op_assign_tuple_ValueNode_ptr_i32_ref_6937f(
                    &raw mut up_key,
                    tmp_keys.add(Self::kMinKeys),
                );
                up_child = right_internal as *mut KnaMap_0f6e_TreeNodeBase;
            }
            d = d.wrapping_sub(1);
        }
        let _cmp = CmpLTImpl_usize_usize(depth.wrapping_add(1), Self::kMaxDepth);
        rt::check!(_cmp, V8_Fatal, c"depth + 1 < kMaxDepth");
        let new_root = Self::AllocInternal(this);
        (*new_root).base.num_keys = 1;
        Self::SetKey(new_root, 0, up_key);
        (*new_root).children[0] = (*this).root_;
        (*new_root).children[1] = up_child;
        (*this).root_ = new_root as *mut KnaMap_0f6e_TreeNodeBase;
        pair_7781::new_248a(inserted_ptr, true)
    }
}

impl KnaMap_u32_AvailableExpression {
    #[inline]
    pub unsafe fn InsertImpl_AvailableExpression_ref(
        this: *mut Self,
        k: *const u32,
        args: *const KnownNodeAspects_AvailableExpression,
    ) -> pair_7a99 {
        if (*this).root_.is_null() {
            let mut leaf = Self::AllocLeaf(this);
            let res = Self::InsertIntoNonFullLeaf_AvailableExpression_ref(leaf, 0, k, args);
            (*this).root_ = leaf as *mut KnaMap_u32_AvailableExpression_TreeNodeBase;
            (*this).size_ = 1;
            return pair_7a99::new_13c4(res, true);
        }
        rt::local!(path, [KnaMap_u32_AvailableExpression_PathEntry; 12]);
        let mut depth: usize = 0;
        let mut curr = (*this).root_;
        while !(*curr).is_leaf {
            let internal = curr as *mut KnaMap_u32_AvailableExpression_InternalNode;
            let idx = Self::FindChildIndex(internal, k);
            *(path as *mut KnaMap_u32_AvailableExpression_PathEntry).add(depth) =
                KnaMap_u32_AvailableExpression_PathEntry { parent: internal, child_idx: idx as u16 };
            depth = depth.wrapping_add(1);
            curr = *(&raw mut (*internal).children as *mut *mut KnaMap_u32_AvailableExpression_TreeNodeBase).add(idx);
        }
        let mut leaf = curr as *mut KnaMap_u32_AvailableExpression_LeafNode;
        let pos = Self::LowerBound(leaf, k);
        leaf = Self::UnsharePathToLeaf(this, path as *mut KnaMap_u32_AvailableExpression_PathEntry, depth, leaf);
        if pos < (*leaf).base.num_keys as usize && *KnaMap_u32_AvailableExpression_LeafNode::key(leaf, pos) == *k {
            return pair_7a99::new_c52d(KnaMap_u32_AvailableExpression_LeafNode::entries(leaf).add(pos), false);
        }
        (*this).size_ = (*this).size_.wrapping_add(1);
        if (*leaf).base.num_keys < 8 {
            return pair_7a99::new_c52d(Self::InsertIntoNonFullLeaf_AvailableExpression_ref(leaf, pos, k, args), true);
        }
        // Split full leaf into `leaf` (left) and `right`.
        let right = Self::AllocLeaf(this);
        let mut inserted_ptr: *mut pair_u32_AvailableExpression = std::ptr::null_mut::<pair_u32_AvailableExpression>();
        let left_entries = KnaMap_u32_AvailableExpression_LeafNode::entries(leaf);
        let right_entries = KnaMap_u32_AvailableExpression_LeafNode::entries(right);
        if pos <= Self::kMinKeys {
            for i in 0..Self::kMinKeys {
                rt::new_at(right_entries.add(i), *left_entries.add(Self::kMinKeys.wrapping_add(i)));
            }
            (*right).base.num_keys = Self::kMinKeys as u16;
            (*leaf).base.num_keys = Self::kMinKeys as u16;
            inserted_ptr = Self::InsertIntoNonFullLeaf_AvailableExpression_ref(leaf, pos, k, args);
        } else {
            let kSplit: usize = Self::kMinKeys + 1;
            let kRightInitial: usize = 3;
            for i in 0..kRightInitial {
                rt::new_at(right_entries.add(i), *left_entries.add(kSplit.wrapping_add(i)));
            }
            (*leaf).base.num_keys = kSplit as u16;
            (*right).base.num_keys = kRightInitial as u16;
            inserted_ptr =
                Self::InsertIntoNonFullLeaf_AvailableExpression_ref(right, pos.wrapping_sub(kSplit), k, args);
        }
        let mut up_key = *KnaMap_u32_AvailableExpression_LeafNode::key(right, 0);
        let mut up_child = right as *mut KnaMap_u32_AvailableExpression_TreeNodeBase;
        let mut d: i32 = (depth as i32).wrapping_sub(1);
        while d >= 0 {
            {
                let parent = (*(path as *mut KnaMap_u32_AvailableExpression_PathEntry).offset(d as isize)).parent;
                let idx =
                    (*(path as *mut KnaMap_u32_AvailableExpression_PathEntry).offset(d as isize)).child_idx as usize;
                let p_count = (*parent).base.num_keys as usize;
                if p_count < 8 {
                    let p_keys = KnaMap_u32_AvailableExpression_InternalNode::keys(parent);
                    let mut i = p_count;
                    while i > idx {
                        Self::SetKey(parent, i, *p_keys.add(i.wrapping_sub(1)));
                        *(&raw mut (*parent).children as *mut *mut KnaMap_u32_AvailableExpression_TreeNodeBase)
                            .add(i.wrapping_add(1)) = *(&raw mut (*parent).children
                            as *mut *mut KnaMap_u32_AvailableExpression_TreeNodeBase)
                            .add(i);
                        i = i.wrapping_sub(1);
                    }
                    Self::SetKey(parent, idx, up_key);
                    *(&raw mut (*parent).children as *mut *mut KnaMap_u32_AvailableExpression_TreeNodeBase)
                        .add(idx.wrapping_add(1)) = up_child;
                    (*parent).base.num_keys = p_count.wrapping_add(1) as u16;
                    return pair_7a99::new_13c4(inserted_ptr, true);
                }
                // Split full InternalNode `parent`.
                rt::local!(tmp_keys_buf, rt::Align4<[i8; 36]>);
                let tmp_keys = launder_u32(&raw mut (*tmp_keys_buf).0 as *mut u32);
                rt::local!(tmp_children, [*mut KnaMap_u32_AvailableExpression_TreeNodeBase; 10]);
                let p_keys = KnaMap_u32_AvailableExpression_InternalNode::keys(parent) as *const u32;
                for i in 0..idx {
                    rt::new_at(tmp_keys.add(i), *p_keys.add(i));
                    *(tmp_children as *mut *mut KnaMap_u32_AvailableExpression_TreeNodeBase).add(i) =
                        *(&raw mut (*parent).children as *mut *mut KnaMap_u32_AvailableExpression_TreeNodeBase).add(i);
                }
                *(tmp_children as *mut *mut KnaMap_u32_AvailableExpression_TreeNodeBase).add(idx) =
                    *(&raw mut (*parent).children as *mut *mut KnaMap_u32_AvailableExpression_TreeNodeBase).add(idx);
                rt::new_at(tmp_keys.add(idx), up_key);
                *(tmp_children as *mut *mut KnaMap_u32_AvailableExpression_TreeNodeBase).add(idx.wrapping_add(1)) =
                    up_child;
                for i in idx..8 {
                    rt::new_at(tmp_keys.add(i.wrapping_add(1)), *p_keys.add(i));
                    *(tmp_children as *mut *mut KnaMap_u32_AvailableExpression_TreeNodeBase).add(i.wrapping_add(2)) =
                        *(&raw mut (*parent).children as *mut *mut KnaMap_u32_AvailableExpression_TreeNodeBase)
                            .add(i.wrapping_add(1));
                }
                (*parent).base.num_keys = Self::kMinKeys as u16;
                for i in 0..Self::kMinKeys {
                    Self::SetKey(parent, i, *tmp_keys.add(i));
                    *(&raw mut (*parent).children as *mut *mut KnaMap_u32_AvailableExpression_TreeNodeBase).add(i) =
                        *(tmp_children as *mut *mut KnaMap_u32_AvailableExpression_TreeNodeBase).add(i);
                }
                (*parent).children[4] = (*tmp_children)[4];
                let right_internal = Self::AllocInternal(this);
                (*right_internal).base.num_keys = Self::kMinKeys as u16;
                for i in 0..Self::kMinKeys {
                    Self::SetKey(right_internal, i, *tmp_keys.add((Self::kMinKeys + 1).wrapping_add(i)));
                    *(&raw mut (*right_internal).children as *mut *mut KnaMap_u32_AvailableExpression_TreeNodeBase)
                        .add(i) = *(tmp_children as *mut *mut KnaMap_u32_AvailableExpression_TreeNodeBase)
                        .add((Self::kMinKeys + 1).wrapping_add(i));
                }
                (*right_internal).children[4] = (*tmp_children)[9];
                up_key = *tmp_keys.add(Self::kMinKeys);
                up_child = right_internal as *mut KnaMap_u32_AvailableExpression_TreeNodeBase;
            }
            d = d.wrapping_sub(1);
        }
        let _cmp = CmpLTImpl_usize_usize(depth.wrapping_add(1), Self::kMaxDepth);
        rt::check!(_cmp, V8_Fatal, c"depth + 1 < kMaxDepth");
        let new_root = Self::AllocInternal(this);
        (*new_root).base.num_keys = 1;
        Self::SetKey(new_root, 0, up_key);
        (*new_root).children[0] = (*this).root_;
        (*new_root).children[1] = up_child;
        (*this).root_ = new_root as *mut KnaMap_u32_AvailableExpression_TreeNodeBase;
        pair_7a99::new_13c4(inserted_ptr, true)
    }

    #[inline]
    pub unsafe fn InsertImpl_AvailableExpression(
        this: *mut Self,
        k: *const u32,
        args: *mut KnownNodeAspects_AvailableExpression,
    ) -> pair_7a99 {
        if (*this).root_.is_null() {
            let mut leaf = Self::AllocLeaf(this);
            let res = Self::InsertIntoNonFullLeaf_AvailableExpression(leaf, 0, k, args);
            (*this).root_ = leaf as *mut KnaMap_u32_AvailableExpression_TreeNodeBase;
            (*this).size_ = 1;
            return pair_7a99::new_13c4(res, true);
        }
        rt::local!(path, [KnaMap_u32_AvailableExpression_PathEntry; 12]);
        let mut depth: usize = 0;
        let mut curr = (*this).root_;
        while !(*curr).is_leaf {
            let internal = curr as *mut KnaMap_u32_AvailableExpression_InternalNode;
            let idx = Self::FindChildIndex(internal, k);
            *(path as *mut KnaMap_u32_AvailableExpression_PathEntry).add(depth) =
                KnaMap_u32_AvailableExpression_PathEntry { parent: internal, child_idx: idx as u16 };
            depth = depth.wrapping_add(1);
            curr = *(&raw mut (*internal).children as *mut *mut KnaMap_u32_AvailableExpression_TreeNodeBase).add(idx);
        }
        let mut leaf = curr as *mut KnaMap_u32_AvailableExpression_LeafNode;
        let pos = Self::LowerBound(leaf, k);
        leaf = Self::UnsharePathToLeaf(this, path as *mut KnaMap_u32_AvailableExpression_PathEntry, depth, leaf);
        if pos < (*leaf).base.num_keys as usize && *KnaMap_u32_AvailableExpression_LeafNode::key(leaf, pos) == *k {
            return pair_7a99::new_c52d(KnaMap_u32_AvailableExpression_LeafNode::entries(leaf).add(pos), false);
        }
        (*this).size_ = (*this).size_.wrapping_add(1);
        if (*leaf).base.num_keys < 8 {
            return pair_7a99::new_c52d(Self::InsertIntoNonFullLeaf_AvailableExpression(leaf, pos, k, args), true);
        }
        // Split full leaf into `leaf` (left) and `right`.
        let right = Self::AllocLeaf(this);
        let mut inserted_ptr: *mut pair_u32_AvailableExpression = std::ptr::null_mut::<pair_u32_AvailableExpression>();
        let left_entries = KnaMap_u32_AvailableExpression_LeafNode::entries(leaf);
        let right_entries = KnaMap_u32_AvailableExpression_LeafNode::entries(right);
        if pos <= Self::kMinKeys {
            for i in 0..Self::kMinKeys {
                rt::new_at(right_entries.add(i), *left_entries.add(Self::kMinKeys.wrapping_add(i)));
            }
            (*right).base.num_keys = Self::kMinKeys as u16;
            (*leaf).base.num_keys = Self::kMinKeys as u16;
            inserted_ptr = Self::InsertIntoNonFullLeaf_AvailableExpression(leaf, pos, k, args);
        } else {
            let kSplit: usize = Self::kMinKeys + 1;
            let kRightInitial: usize = 3;
            for i in 0..kRightInitial {
                rt::new_at(right_entries.add(i), *left_entries.add(kSplit.wrapping_add(i)));
            }
            (*leaf).base.num_keys = kSplit as u16;
            (*right).base.num_keys = kRightInitial as u16;
            inserted_ptr = Self::InsertIntoNonFullLeaf_AvailableExpression(right, pos.wrapping_sub(kSplit), k, args);
        }
        let mut up_key = *KnaMap_u32_AvailableExpression_LeafNode::key(right, 0);
        let mut up_child = right as *mut KnaMap_u32_AvailableExpression_TreeNodeBase;
        let mut d: i32 = (depth as i32).wrapping_sub(1);
        while d >= 0 {
            {
                let parent = (*(path as *mut KnaMap_u32_AvailableExpression_PathEntry).offset(d as isize)).parent;
                let idx =
                    (*(path as *mut KnaMap_u32_AvailableExpression_PathEntry).offset(d as isize)).child_idx as usize;
                let p_count = (*parent).base.num_keys as usize;
                if p_count < 8 {
                    let p_keys = KnaMap_u32_AvailableExpression_InternalNode::keys(parent);
                    let mut i = p_count;
                    while i > idx {
                        Self::SetKey(parent, i, *p_keys.add(i.wrapping_sub(1)));
                        *(&raw mut (*parent).children as *mut *mut KnaMap_u32_AvailableExpression_TreeNodeBase)
                            .add(i.wrapping_add(1)) = *(&raw mut (*parent).children
                            as *mut *mut KnaMap_u32_AvailableExpression_TreeNodeBase)
                            .add(i);
                        i = i.wrapping_sub(1);
                    }
                    Self::SetKey(parent, idx, up_key);
                    *(&raw mut (*parent).children as *mut *mut KnaMap_u32_AvailableExpression_TreeNodeBase)
                        .add(idx.wrapping_add(1)) = up_child;
                    (*parent).base.num_keys = p_count.wrapping_add(1) as u16;
                    return pair_7a99::new_13c4(inserted_ptr, true);
                }
                // Split full InternalNode `parent`.
                rt::local!(tmp_keys_buf, rt::Align4<[i8; 36]>);
                let tmp_keys = launder_u32(&raw mut (*tmp_keys_buf).0 as *mut u32);
                rt::local!(tmp_children, [*mut KnaMap_u32_AvailableExpression_TreeNodeBase; 10]);
                let p_keys = KnaMap_u32_AvailableExpression_InternalNode::keys(parent) as *const u32;
                for i in 0..idx {
                    rt::new_at(tmp_keys.add(i), *p_keys.add(i));
                    *(tmp_children as *mut *mut KnaMap_u32_AvailableExpression_TreeNodeBase).add(i) =
                        *(&raw mut (*parent).children as *mut *mut KnaMap_u32_AvailableExpression_TreeNodeBase).add(i);
                }
                *(tmp_children as *mut *mut KnaMap_u32_AvailableExpression_TreeNodeBase).add(idx) =
                    *(&raw mut (*parent).children as *mut *mut KnaMap_u32_AvailableExpression_TreeNodeBase).add(idx);
                rt::new_at(tmp_keys.add(idx), up_key);
                *(tmp_children as *mut *mut KnaMap_u32_AvailableExpression_TreeNodeBase).add(idx.wrapping_add(1)) =
                    up_child;
                for i in idx..8 {
                    rt::new_at(tmp_keys.add(i.wrapping_add(1)), *p_keys.add(i));
                    *(tmp_children as *mut *mut KnaMap_u32_AvailableExpression_TreeNodeBase).add(i.wrapping_add(2)) =
                        *(&raw mut (*parent).children as *mut *mut KnaMap_u32_AvailableExpression_TreeNodeBase)
                            .add(i.wrapping_add(1));
                }
                (*parent).base.num_keys = Self::kMinKeys as u16;
                for i in 0..Self::kMinKeys {
                    Self::SetKey(parent, i, *tmp_keys.add(i));
                    *(&raw mut (*parent).children as *mut *mut KnaMap_u32_AvailableExpression_TreeNodeBase).add(i) =
                        *(tmp_children as *mut *mut KnaMap_u32_AvailableExpression_TreeNodeBase).add(i);
                }
                (*parent).children[4] = (*tmp_children)[4];
                let right_internal = Self::AllocInternal(this);
                (*right_internal).base.num_keys = Self::kMinKeys as u16;
                for i in 0..Self::kMinKeys {
                    Self::SetKey(right_internal, i, *tmp_keys.add((Self::kMinKeys + 1).wrapping_add(i)));
                    *(&raw mut (*right_internal).children as *mut *mut KnaMap_u32_AvailableExpression_TreeNodeBase)
                        .add(i) = *(tmp_children as *mut *mut KnaMap_u32_AvailableExpression_TreeNodeBase)
                        .add((Self::kMinKeys + 1).wrapping_add(i));
                }
                (*right_internal).children[4] = (*tmp_children)[9];
                up_key = *tmp_keys.add(Self::kMinKeys);
                up_child = right_internal as *mut KnaMap_u32_AvailableExpression_TreeNodeBase;
            }
            d = d.wrapping_sub(1);
        }
        let _cmp = CmpLTImpl_usize_usize(depth.wrapping_add(1), Self::kMaxDepth);
        rt::check!(_cmp, V8_Fatal, c"depth + 1 < kMaxDepth");
        let new_root = Self::AllocInternal(this);
        (*new_root).base.num_keys = 1;
        Self::SetKey(new_root, 0, up_key);
        (*new_root).children[0] = (*this).root_;
        (*new_root).children[1] = up_child;
        (*this).root_ = new_root as *mut KnaMap_u32_AvailableExpression_TreeNodeBase;
        pair_7a99::new_13c4(inserted_ptr, true)
    }
}

impl KnaMap_PropertyKey_959f {
    #[inline]
    pub unsafe fn InsertImpl_Pool_ptr(
        this: *mut Self,
        k: *const PropertyKey,
        args: *mut *mut KnaMap_ValueNode_ptr_ValueNode_ptr_Pool,
    ) -> pair_d4c6 {
        if (*this).root_.is_null() {
            let mut leaf = Self::AllocLeaf(this);
            let res = Self::InsertIntoNonFullLeaf_Pool_ptr(leaf, 0, k, args);
            (*this).root_ = leaf as *mut KnaMap_PropertyKey_959f_TreeNodeBase;
            (*this).size_ = 1;
            return pair_d4c6::new_2c74(res, true);
        }
        rt::local!(path, [KnaMap_PropertyKey_959f_PathEntry; 12]);
        let mut depth: usize = 0;
        let mut curr = (*this).root_;
        while !(*curr).is_leaf {
            let internal = curr as *mut KnaMap_PropertyKey_959f_InternalNode;
            let idx = Self::FindChildIndex(internal, k);
            *(path as *mut KnaMap_PropertyKey_959f_PathEntry).add(depth) =
                KnaMap_PropertyKey_959f_PathEntry { parent: internal, child_idx: idx as u16 };
            depth = depth.wrapping_add(1);
            curr = *(&raw mut (*internal).children as *mut *mut KnaMap_PropertyKey_959f_TreeNodeBase).add(idx);
        }
        let mut leaf = curr as *mut KnaMap_PropertyKey_959f_LeafNode;
        let pos = Self::LowerBound(leaf, k);
        leaf = Self::UnsharePathToLeaf(this, path as *mut KnaMap_PropertyKey_959f_PathEntry, depth, leaf);
        if pos < (*leaf).base.num_keys as usize && (*KnaMap_PropertyKey_959f_LeafNode::key(leaf, pos)).op_eq(*k) {
            return pair_d4c6::new_3ef0(KnaMap_PropertyKey_959f_LeafNode::entries(leaf).add(pos), false);
        }
        (*this).size_ = (*this).size_.wrapping_add(1);
        if (*leaf).base.num_keys < 8 {
            return pair_d4c6::new_3ef0(Self::InsertIntoNonFullLeaf_Pool_ptr(leaf, pos, k, args), true);
        }
        // Split full leaf into `leaf` (left) and `right`.
        let right = Self::AllocLeaf(this);
        let mut inserted_ptr: *mut pair_PropertyKey_809d = std::ptr::null_mut::<pair_PropertyKey_809d>();
        let left_entries = KnaMap_PropertyKey_959f_LeafNode::entries(leaf);
        let right_entries = KnaMap_PropertyKey_959f_LeafNode::entries(right);
        if pos <= Self::kMinKeys {
            for i in 0..Self::kMinKeys {
                rt::new_at(
                    right_entries.add(i),
                    pair_PropertyKey_809d::__Cr_new_pair_PropertyKey_809d_ref_c3461(
                        left_entries.add(Self::kMinKeys.wrapping_add(i)),
                    ),
                );
                pair_PropertyKey_809d::dtor(left_entries.add(Self::kMinKeys.wrapping_add(i)));
            }
            (*right).base.num_keys = Self::kMinKeys as u16;
            (*leaf).base.num_keys = Self::kMinKeys as u16;
            inserted_ptr = Self::InsertIntoNonFullLeaf_Pool_ptr(leaf, pos, k, args);
        } else {
            let kSplit: usize = Self::kMinKeys + 1;
            let kRightInitial: usize = 3;
            for i in 0..kRightInitial {
                rt::new_at(
                    right_entries.add(i),
                    pair_PropertyKey_809d::__Cr_new_pair_PropertyKey_809d_ref_c3461(
                        left_entries.add(kSplit.wrapping_add(i)),
                    ),
                );
                pair_PropertyKey_809d::dtor(left_entries.add(kSplit.wrapping_add(i)));
            }
            (*leaf).base.num_keys = kSplit as u16;
            (*right).base.num_keys = kRightInitial as u16;
            inserted_ptr = Self::InsertIntoNonFullLeaf_Pool_ptr(right, pos.wrapping_sub(kSplit), k, args);
        }
        let mut up_key = *KnaMap_PropertyKey_959f_LeafNode::key(right, 0);
        let mut up_child = right as *mut KnaMap_PropertyKey_959f_TreeNodeBase;
        let mut d: i32 = (depth as i32).wrapping_sub(1);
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
                    return pair_d4c6::new_2c74(inserted_ptr, true);
                }
                // Split full InternalNode `parent`.
                rt::local!(tmp_keys_buf, rt::Align8<[i8; 72]>);
                let tmp_keys = launder_PropertyKey(&raw mut (*tmp_keys_buf).0 as *mut PropertyKey);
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
                (*parent).base.num_keys = Self::kMinKeys as u16;
                for i in 0..Self::kMinKeys {
                    Self::SetKey(parent, i, *tmp_keys.add(i));
                    *(&raw mut (*parent).children as *mut *mut KnaMap_PropertyKey_959f_TreeNodeBase).add(i) =
                        *(tmp_children as *mut *mut KnaMap_PropertyKey_959f_TreeNodeBase).add(i);
                }
                (*parent).children[4] = (*tmp_children)[4];
                let right_internal = Self::AllocInternal(this);
                (*right_internal).base.num_keys = Self::kMinKeys as u16;
                for i in 0..Self::kMinKeys {
                    Self::SetKey(right_internal, i, *tmp_keys.add((Self::kMinKeys + 1).wrapping_add(i)));
                    *(&raw mut (*right_internal).children as *mut *mut KnaMap_PropertyKey_959f_TreeNodeBase).add(i) =
                        *(tmp_children as *mut *mut KnaMap_PropertyKey_959f_TreeNodeBase)
                            .add((Self::kMinKeys + 1).wrapping_add(i));
                }
                (*right_internal).children[4] = (*tmp_children)[9];
                up_key = *tmp_keys.add(Self::kMinKeys);
                up_child = right_internal as *mut KnaMap_PropertyKey_959f_TreeNodeBase;
            }
            d = d.wrapping_sub(1);
        }
        let _cmp = CmpLTImpl_usize_usize(depth.wrapping_add(1), Self::kMaxDepth);
        rt::check!(_cmp, V8_Fatal, c"depth + 1 < kMaxDepth");
        let new_root = Self::AllocInternal(this);
        (*new_root).base.num_keys = 1;
        Self::SetKey(new_root, 0, up_key);
        (*new_root).children[0] = (*this).root_;
        (*new_root).children[1] = up_child;
        (*this).root_ = new_root as *mut KnaMap_PropertyKey_959f_TreeNodeBase;
        pair_d4c6::new_2c74(inserted_ptr, true)
    }
}

impl KnaMap_ValueNode_ptr_NodeInfo {
    #[inline]
    pub unsafe fn InsertImpl(this: *mut Self, k: *const *mut ValueNode) -> pair_673a {
        if (*this).root_.is_null() {
            let mut leaf = Self::AllocLeaf(this);
            let res = Self::InsertIntoNonFullLeaf(leaf, 0, k);
            (*this).root_ = leaf as *mut KnaMap_ValueNode_ptr_NodeInfo_TreeNodeBase;
            (*this).size_ = 1;
            return pair_673a::new_31a2(res, true);
        }
        rt::local!(path, [KnaMap_ValueNode_ptr_NodeInfo_PathEntry; 12]);
        let mut depth: usize = 0;
        let mut curr = (*this).root_;
        while !(*curr).is_leaf {
            let internal = curr as *mut KnaMap_ValueNode_ptr_NodeInfo_InternalNode;
            let idx = Self::FindChildIndex(internal, k);
            *(path as *mut KnaMap_ValueNode_ptr_NodeInfo_PathEntry).add(depth) =
                KnaMap_ValueNode_ptr_NodeInfo_PathEntry { parent: internal, child_idx: idx as u16 };
            depth = depth.wrapping_add(1);
            curr = *(&raw mut (*internal).children as *mut *mut KnaMap_ValueNode_ptr_NodeInfo_TreeNodeBase).add(idx);
        }
        let mut leaf = curr as *mut KnaMap_ValueNode_ptr_NodeInfo_LeafNode;
        let pos = Self::LowerBound(leaf, k);
        leaf = Self::UnsharePathToLeaf(this, path as *mut KnaMap_ValueNode_ptr_NodeInfo_PathEntry, depth, leaf);
        if pos < (*leaf).base.num_keys as usize && *KnaMap_ValueNode_ptr_NodeInfo_LeafNode::key(leaf, pos) == *k {
            return pair_673a::new_c43c(KnaMap_ValueNode_ptr_NodeInfo_LeafNode::entries(leaf).add(pos), false);
        }
        (*this).size_ = (*this).size_.wrapping_add(1);
        if (*leaf).base.num_keys < 8 {
            return pair_673a::new_c43c(Self::InsertIntoNonFullLeaf(leaf, pos, k), true);
        }
        // Split full leaf into `leaf` (left) and `right`.
        let right = Self::AllocLeaf(this);
        let mut inserted_ptr: *mut pair_ValueNode_ptr_NodeInfo = std::ptr::null_mut::<pair_ValueNode_ptr_NodeInfo>();
        let left_entries = KnaMap_ValueNode_ptr_NodeInfo_LeafNode::entries(leaf);
        let right_entries = KnaMap_ValueNode_ptr_NodeInfo_LeafNode::entries(right);
        if pos <= Self::kMinKeys {
            for i in 0..Self::kMinKeys {
                rt::new_at(right_entries.add(i), *left_entries.add(Self::kMinKeys.wrapping_add(i)));
            }
            (*right).base.num_keys = Self::kMinKeys as u16;
            (*leaf).base.num_keys = Self::kMinKeys as u16;
            inserted_ptr = Self::InsertIntoNonFullLeaf(leaf, pos, k);
        } else {
            let kSplit: usize = Self::kMinKeys + 1;
            let kRightInitial: usize = 3;
            for i in 0..kRightInitial {
                rt::new_at(right_entries.add(i), *left_entries.add(kSplit.wrapping_add(i)));
            }
            (*leaf).base.num_keys = kSplit as u16;
            (*right).base.num_keys = kRightInitial as u16;
            inserted_ptr = Self::InsertIntoNonFullLeaf(right, pos.wrapping_sub(kSplit), k);
        }
        let mut up_key = *KnaMap_ValueNode_ptr_NodeInfo_LeafNode::key(right, 0);
        let mut up_child = right as *mut KnaMap_ValueNode_ptr_NodeInfo_TreeNodeBase;
        let mut d: i32 = (depth as i32).wrapping_sub(1);
        while d >= 0 {
            {
                let parent = (*(path as *mut KnaMap_ValueNode_ptr_NodeInfo_PathEntry).offset(d as isize)).parent;
                let idx =
                    (*(path as *mut KnaMap_ValueNode_ptr_NodeInfo_PathEntry).offset(d as isize)).child_idx as usize;
                let p_count = (*parent).base.num_keys as usize;
                if p_count < 8 {
                    let p_keys = KnaMap_ValueNode_ptr_NodeInfo_InternalNode::keys(parent);
                    let mut i = p_count;
                    while i > idx {
                        Self::SetKey(parent, i, *p_keys.add(i.wrapping_sub(1)));
                        *(&raw mut (*parent).children as *mut *mut KnaMap_ValueNode_ptr_NodeInfo_TreeNodeBase)
                            .add(i.wrapping_add(1)) = *(&raw mut (*parent).children
                            as *mut *mut KnaMap_ValueNode_ptr_NodeInfo_TreeNodeBase)
                            .add(i);
                        i = i.wrapping_sub(1);
                    }
                    Self::SetKey(parent, idx, up_key);
                    *(&raw mut (*parent).children as *mut *mut KnaMap_ValueNode_ptr_NodeInfo_TreeNodeBase)
                        .add(idx.wrapping_add(1)) = up_child;
                    (*parent).base.num_keys = p_count.wrapping_add(1) as u16;
                    return pair_673a::new_31a2(inserted_ptr, true);
                }
                // Split full InternalNode `parent`.
                rt::local!(tmp_keys_buf, rt::Align8<[i8; 72]>);
                let tmp_keys = launder_ValueNode_ptr(&raw mut (*tmp_keys_buf).0 as *mut *mut ValueNode);
                rt::local!(tmp_children, [*mut KnaMap_ValueNode_ptr_NodeInfo_TreeNodeBase; 10]);
                let p_keys = KnaMap_ValueNode_ptr_NodeInfo_InternalNode::keys(parent) as *const *mut ValueNode;
                for i in 0..idx {
                    rt::new_at(tmp_keys.add(i), *p_keys.add(i));
                    *(tmp_children as *mut *mut KnaMap_ValueNode_ptr_NodeInfo_TreeNodeBase).add(i) =
                        *(&raw mut (*parent).children as *mut *mut KnaMap_ValueNode_ptr_NodeInfo_TreeNodeBase).add(i);
                }
                *(tmp_children as *mut *mut KnaMap_ValueNode_ptr_NodeInfo_TreeNodeBase).add(idx) =
                    *(&raw mut (*parent).children as *mut *mut KnaMap_ValueNode_ptr_NodeInfo_TreeNodeBase).add(idx);
                rt::new_at(tmp_keys.add(idx), up_key);
                *(tmp_children as *mut *mut KnaMap_ValueNode_ptr_NodeInfo_TreeNodeBase).add(idx.wrapping_add(1)) =
                    up_child;
                for i in idx..8 {
                    rt::new_at(tmp_keys.add(i.wrapping_add(1)), *p_keys.add(i));
                    *(tmp_children as *mut *mut KnaMap_ValueNode_ptr_NodeInfo_TreeNodeBase).add(i.wrapping_add(2)) =
                        *(&raw mut (*parent).children as *mut *mut KnaMap_ValueNode_ptr_NodeInfo_TreeNodeBase)
                            .add(i.wrapping_add(1));
                }
                (*parent).base.num_keys = Self::kMinKeys as u16;
                for i in 0..Self::kMinKeys {
                    Self::SetKey(parent, i, *tmp_keys.add(i));
                    *(&raw mut (*parent).children as *mut *mut KnaMap_ValueNode_ptr_NodeInfo_TreeNodeBase).add(i) =
                        *(tmp_children as *mut *mut KnaMap_ValueNode_ptr_NodeInfo_TreeNodeBase).add(i);
                }
                (*parent).children[4] = (*tmp_children)[4];
                let right_internal = Self::AllocInternal(this);
                (*right_internal).base.num_keys = Self::kMinKeys as u16;
                for i in 0..Self::kMinKeys {
                    Self::SetKey(right_internal, i, *tmp_keys.add((Self::kMinKeys + 1).wrapping_add(i)));
                    *(&raw mut (*right_internal).children as *mut *mut KnaMap_ValueNode_ptr_NodeInfo_TreeNodeBase)
                        .add(i) = *(tmp_children as *mut *mut KnaMap_ValueNode_ptr_NodeInfo_TreeNodeBase)
                        .add((Self::kMinKeys + 1).wrapping_add(i));
                }
                (*right_internal).children[4] = (*tmp_children)[9];
                up_key = *tmp_keys.add(Self::kMinKeys);
                up_child = right_internal as *mut KnaMap_ValueNode_ptr_NodeInfo_TreeNodeBase;
            }
            d = d.wrapping_sub(1);
        }
        let _cmp = CmpLTImpl_usize_usize(depth.wrapping_add(1), Self::kMaxDepth);
        rt::check!(_cmp, V8_Fatal, c"depth + 1 < kMaxDepth");
        let new_root = Self::AllocInternal(this);
        (*new_root).base.num_keys = 1;
        Self::SetKey(new_root, 0, up_key);
        (*new_root).children[0] = (*this).root_;
        (*new_root).children[1] = up_child;
        (*this).root_ = new_root as *mut KnaMap_ValueNode_ptr_NodeInfo_TreeNodeBase;
        pair_673a::new_31a2(inserted_ptr, true)
    }

    #[inline]
    pub unsafe fn InsertImpl_NodeInfo_ref(
        this: *mut Self,
        k: *const *mut ValueNode,
        args: *const NodeInfo,
    ) -> pair_673a {
        if (*this).root_.is_null() {
            let mut leaf = Self::AllocLeaf(this);
            let res = Self::InsertIntoNonFullLeaf_NodeInfo_ref(leaf, 0, k, args);
            (*this).root_ = leaf as *mut KnaMap_ValueNode_ptr_NodeInfo_TreeNodeBase;
            (*this).size_ = 1;
            return pair_673a::new_31a2(res, true);
        }
        rt::local!(path, [KnaMap_ValueNode_ptr_NodeInfo_PathEntry; 12]);
        let mut depth: usize = 0;
        let mut curr = (*this).root_;
        while !(*curr).is_leaf {
            let internal = curr as *mut KnaMap_ValueNode_ptr_NodeInfo_InternalNode;
            let idx = Self::FindChildIndex(internal, k);
            *(path as *mut KnaMap_ValueNode_ptr_NodeInfo_PathEntry).add(depth) =
                KnaMap_ValueNode_ptr_NodeInfo_PathEntry { parent: internal, child_idx: idx as u16 };
            depth = depth.wrapping_add(1);
            curr = *(&raw mut (*internal).children as *mut *mut KnaMap_ValueNode_ptr_NodeInfo_TreeNodeBase).add(idx);
        }
        let mut leaf = curr as *mut KnaMap_ValueNode_ptr_NodeInfo_LeafNode;
        let pos = Self::LowerBound(leaf, k);
        leaf = Self::UnsharePathToLeaf(this, path as *mut KnaMap_ValueNode_ptr_NodeInfo_PathEntry, depth, leaf);
        if pos < (*leaf).base.num_keys as usize && *KnaMap_ValueNode_ptr_NodeInfo_LeafNode::key(leaf, pos) == *k {
            return pair_673a::new_c43c(KnaMap_ValueNode_ptr_NodeInfo_LeafNode::entries(leaf).add(pos), false);
        }
        (*this).size_ = (*this).size_.wrapping_add(1);
        if (*leaf).base.num_keys < 8 {
            return pair_673a::new_c43c(Self::InsertIntoNonFullLeaf_NodeInfo_ref(leaf, pos, k, args), true);
        }
        // Split full leaf into `leaf` (left) and `right`.
        let right = Self::AllocLeaf(this);
        let mut inserted_ptr: *mut pair_ValueNode_ptr_NodeInfo = std::ptr::null_mut::<pair_ValueNode_ptr_NodeInfo>();
        let left_entries = KnaMap_ValueNode_ptr_NodeInfo_LeafNode::entries(leaf);
        let right_entries = KnaMap_ValueNode_ptr_NodeInfo_LeafNode::entries(right);
        if pos <= Self::kMinKeys {
            for i in 0..Self::kMinKeys {
                rt::new_at(right_entries.add(i), *left_entries.add(Self::kMinKeys.wrapping_add(i)));
            }
            (*right).base.num_keys = Self::kMinKeys as u16;
            (*leaf).base.num_keys = Self::kMinKeys as u16;
            inserted_ptr = Self::InsertIntoNonFullLeaf_NodeInfo_ref(leaf, pos, k, args);
        } else {
            let kSplit: usize = Self::kMinKeys + 1;
            let kRightInitial: usize = 3;
            for i in 0..kRightInitial {
                rt::new_at(right_entries.add(i), *left_entries.add(kSplit.wrapping_add(i)));
            }
            (*leaf).base.num_keys = kSplit as u16;
            (*right).base.num_keys = kRightInitial as u16;
            inserted_ptr = Self::InsertIntoNonFullLeaf_NodeInfo_ref(right, pos.wrapping_sub(kSplit), k, args);
        }
        let mut up_key = *KnaMap_ValueNode_ptr_NodeInfo_LeafNode::key(right, 0);
        let mut up_child = right as *mut KnaMap_ValueNode_ptr_NodeInfo_TreeNodeBase;
        let mut d: i32 = (depth as i32).wrapping_sub(1);
        while d >= 0 {
            {
                let parent = (*(path as *mut KnaMap_ValueNode_ptr_NodeInfo_PathEntry).offset(d as isize)).parent;
                let idx =
                    (*(path as *mut KnaMap_ValueNode_ptr_NodeInfo_PathEntry).offset(d as isize)).child_idx as usize;
                let p_count = (*parent).base.num_keys as usize;
                if p_count < 8 {
                    let p_keys = KnaMap_ValueNode_ptr_NodeInfo_InternalNode::keys(parent);
                    let mut i = p_count;
                    while i > idx {
                        Self::SetKey(parent, i, *p_keys.add(i.wrapping_sub(1)));
                        *(&raw mut (*parent).children as *mut *mut KnaMap_ValueNode_ptr_NodeInfo_TreeNodeBase)
                            .add(i.wrapping_add(1)) = *(&raw mut (*parent).children
                            as *mut *mut KnaMap_ValueNode_ptr_NodeInfo_TreeNodeBase)
                            .add(i);
                        i = i.wrapping_sub(1);
                    }
                    Self::SetKey(parent, idx, up_key);
                    *(&raw mut (*parent).children as *mut *mut KnaMap_ValueNode_ptr_NodeInfo_TreeNodeBase)
                        .add(idx.wrapping_add(1)) = up_child;
                    (*parent).base.num_keys = p_count.wrapping_add(1) as u16;
                    return pair_673a::new_31a2(inserted_ptr, true);
                }
                // Split full InternalNode `parent`.
                rt::local!(tmp_keys_buf, rt::Align8<[i8; 72]>);
                let tmp_keys = launder_ValueNode_ptr(&raw mut (*tmp_keys_buf).0 as *mut *mut ValueNode);
                rt::local!(tmp_children, [*mut KnaMap_ValueNode_ptr_NodeInfo_TreeNodeBase; 10]);
                let p_keys = KnaMap_ValueNode_ptr_NodeInfo_InternalNode::keys(parent) as *const *mut ValueNode;
                for i in 0..idx {
                    rt::new_at(tmp_keys.add(i), *p_keys.add(i));
                    *(tmp_children as *mut *mut KnaMap_ValueNode_ptr_NodeInfo_TreeNodeBase).add(i) =
                        *(&raw mut (*parent).children as *mut *mut KnaMap_ValueNode_ptr_NodeInfo_TreeNodeBase).add(i);
                }
                *(tmp_children as *mut *mut KnaMap_ValueNode_ptr_NodeInfo_TreeNodeBase).add(idx) =
                    *(&raw mut (*parent).children as *mut *mut KnaMap_ValueNode_ptr_NodeInfo_TreeNodeBase).add(idx);
                rt::new_at(tmp_keys.add(idx), up_key);
                *(tmp_children as *mut *mut KnaMap_ValueNode_ptr_NodeInfo_TreeNodeBase).add(idx.wrapping_add(1)) =
                    up_child;
                for i in idx..8 {
                    rt::new_at(tmp_keys.add(i.wrapping_add(1)), *p_keys.add(i));
                    *(tmp_children as *mut *mut KnaMap_ValueNode_ptr_NodeInfo_TreeNodeBase).add(i.wrapping_add(2)) =
                        *(&raw mut (*parent).children as *mut *mut KnaMap_ValueNode_ptr_NodeInfo_TreeNodeBase)
                            .add(i.wrapping_add(1));
                }
                (*parent).base.num_keys = Self::kMinKeys as u16;
                for i in 0..Self::kMinKeys {
                    Self::SetKey(parent, i, *tmp_keys.add(i));
                    *(&raw mut (*parent).children as *mut *mut KnaMap_ValueNode_ptr_NodeInfo_TreeNodeBase).add(i) =
                        *(tmp_children as *mut *mut KnaMap_ValueNode_ptr_NodeInfo_TreeNodeBase).add(i);
                }
                (*parent).children[4] = (*tmp_children)[4];
                let right_internal = Self::AllocInternal(this);
                (*right_internal).base.num_keys = Self::kMinKeys as u16;
                for i in 0..Self::kMinKeys {
                    Self::SetKey(right_internal, i, *tmp_keys.add((Self::kMinKeys + 1).wrapping_add(i)));
                    *(&raw mut (*right_internal).children as *mut *mut KnaMap_ValueNode_ptr_NodeInfo_TreeNodeBase)
                        .add(i) = *(tmp_children as *mut *mut KnaMap_ValueNode_ptr_NodeInfo_TreeNodeBase)
                        .add((Self::kMinKeys + 1).wrapping_add(i));
                }
                (*right_internal).children[4] = (*tmp_children)[9];
                up_key = *tmp_keys.add(Self::kMinKeys);
                up_child = right_internal as *mut KnaMap_ValueNode_ptr_NodeInfo_TreeNodeBase;
            }
            d = d.wrapping_sub(1);
        }
        let _cmp = CmpLTImpl_usize_usize(depth.wrapping_add(1), Self::kMaxDepth);
        rt::check!(_cmp, V8_Fatal, c"depth + 1 < kMaxDepth");
        let new_root = Self::AllocInternal(this);
        (*new_root).base.num_keys = 1;
        Self::SetKey(new_root, 0, up_key);
        (*new_root).children[0] = (*this).root_;
        (*new_root).children[1] = up_child;
        (*this).root_ = new_root as *mut KnaMap_ValueNode_ptr_NodeInfo_TreeNodeBase;
        pair_673a::new_31a2(inserted_ptr, true)
    }
}

impl KnaMap_ValueNode_ptr_ValueNode_ptr {
    #[inline]
    pub unsafe fn InsertImpl(this: *mut Self, k: *const *mut ValueNode) -> pair_e707 {
        if (*this).root_.is_null() {
            let mut leaf = Self::AllocLeaf(this);
            let res = Self::InsertIntoNonFullLeaf(leaf, 0, k);
            (*this).root_ = leaf as *mut KnaMap_ValueNode_ptr_ValueNode_ptr_TreeNodeBase;
            (*this).size_ = 1;
            return pair_e707::new_bd72(res, true);
        }
        rt::local!(path, [KnaMap_ValueNode_ptr_ValueNode_ptr_PathEntry; 12]);
        let mut depth: usize = 0;
        let mut curr = (*this).root_;
        while !(*curr).is_leaf {
            let internal = curr as *mut KnaMap_ValueNode_ptr_ValueNode_ptr_InternalNode;
            let idx = Self::FindChildIndex(internal, k);
            *(path as *mut KnaMap_ValueNode_ptr_ValueNode_ptr_PathEntry).add(depth) =
                KnaMap_ValueNode_ptr_ValueNode_ptr_PathEntry { parent: internal, child_idx: idx as u16 };
            depth = depth.wrapping_add(1);
            curr =
                *(&raw mut (*internal).children as *mut *mut KnaMap_ValueNode_ptr_ValueNode_ptr_TreeNodeBase).add(idx);
        }
        let mut leaf = curr as *mut KnaMap_ValueNode_ptr_ValueNode_ptr_LeafNode;
        let pos = Self::LowerBound(leaf, k);
        leaf = Self::UnsharePathToLeaf(this, path as *mut KnaMap_ValueNode_ptr_ValueNode_ptr_PathEntry, depth, leaf);
        if pos < (*leaf).base.num_keys as usize && *KnaMap_ValueNode_ptr_ValueNode_ptr_LeafNode::key(leaf, pos) == *k {
            return pair_e707::new_0194(KnaMap_ValueNode_ptr_ValueNode_ptr_LeafNode::entries(leaf).add(pos), false);
        }
        (*this).size_ = (*this).size_.wrapping_add(1);
        if (*leaf).base.num_keys < 8 {
            return pair_e707::new_0194(Self::InsertIntoNonFullLeaf(leaf, pos, k), true);
        }
        // Split full leaf into `leaf` (left) and `right`.
        let right = Self::AllocLeaf(this);
        let mut inserted_ptr: *mut pair_ValueNode_ptr_ValueNode_ptr =
            std::ptr::null_mut::<pair_ValueNode_ptr_ValueNode_ptr>();
        let left_entries = KnaMap_ValueNode_ptr_ValueNode_ptr_LeafNode::entries(leaf);
        let right_entries = KnaMap_ValueNode_ptr_ValueNode_ptr_LeafNode::entries(right);
        if pos <= Self::kMinKeys {
            for i in 0..Self::kMinKeys {
                rt::new_at(right_entries.add(i), *left_entries.add(Self::kMinKeys.wrapping_add(i)));
            }
            (*right).base.num_keys = Self::kMinKeys as u16;
            (*leaf).base.num_keys = Self::kMinKeys as u16;
            inserted_ptr = Self::InsertIntoNonFullLeaf(leaf, pos, k);
        } else {
            let kSplit: usize = Self::kMinKeys + 1;
            let kRightInitial: usize = 3;
            for i in 0..kRightInitial {
                rt::new_at(right_entries.add(i), *left_entries.add(kSplit.wrapping_add(i)));
            }
            (*leaf).base.num_keys = kSplit as u16;
            (*right).base.num_keys = kRightInitial as u16;
            inserted_ptr = Self::InsertIntoNonFullLeaf(right, pos.wrapping_sub(kSplit), k);
        }
        let mut up_key = *KnaMap_ValueNode_ptr_ValueNode_ptr_LeafNode::key(right, 0);
        let mut up_child = right as *mut KnaMap_ValueNode_ptr_ValueNode_ptr_TreeNodeBase;
        let mut d: i32 = (depth as i32).wrapping_sub(1);
        while d >= 0 {
            {
                let parent = (*(path as *mut KnaMap_ValueNode_ptr_ValueNode_ptr_PathEntry).offset(d as isize)).parent;
                let idx = (*(path as *mut KnaMap_ValueNode_ptr_ValueNode_ptr_PathEntry).offset(d as isize)).child_idx
                    as usize;
                let p_count = (*parent).base.num_keys as usize;
                if p_count < 8 {
                    let p_keys = KnaMap_ValueNode_ptr_ValueNode_ptr_InternalNode::keys(parent);
                    let mut i = p_count;
                    while i > idx {
                        Self::SetKey(parent, i, *p_keys.add(i.wrapping_sub(1)));
                        *(&raw mut (*parent).children as *mut *mut KnaMap_ValueNode_ptr_ValueNode_ptr_TreeNodeBase)
                            .add(i.wrapping_add(1)) = *(&raw mut (*parent).children
                            as *mut *mut KnaMap_ValueNode_ptr_ValueNode_ptr_TreeNodeBase)
                            .add(i);
                        i = i.wrapping_sub(1);
                    }
                    Self::SetKey(parent, idx, up_key);
                    *(&raw mut (*parent).children as *mut *mut KnaMap_ValueNode_ptr_ValueNode_ptr_TreeNodeBase)
                        .add(idx.wrapping_add(1)) = up_child;
                    (*parent).base.num_keys = p_count.wrapping_add(1) as u16;
                    return pair_e707::new_bd72(inserted_ptr, true);
                }
                // Split full InternalNode `parent`.
                rt::local!(tmp_keys_buf, rt::Align8<[i8; 72]>);
                let tmp_keys = launder_ValueNode_ptr(&raw mut (*tmp_keys_buf).0 as *mut *mut ValueNode);
                rt::local!(tmp_children, [*mut KnaMap_ValueNode_ptr_ValueNode_ptr_TreeNodeBase; 10]);
                let p_keys = KnaMap_ValueNode_ptr_ValueNode_ptr_InternalNode::keys(parent) as *const *mut ValueNode;
                for i in 0..idx {
                    rt::new_at(tmp_keys.add(i), *p_keys.add(i));
                    *(tmp_children as *mut *mut KnaMap_ValueNode_ptr_ValueNode_ptr_TreeNodeBase).add(i) =
                        *(&raw mut (*parent).children as *mut *mut KnaMap_ValueNode_ptr_ValueNode_ptr_TreeNodeBase)
                            .add(i);
                }
                *(tmp_children as *mut *mut KnaMap_ValueNode_ptr_ValueNode_ptr_TreeNodeBase).add(idx) =
                    *(&raw mut (*parent).children as *mut *mut KnaMap_ValueNode_ptr_ValueNode_ptr_TreeNodeBase)
                        .add(idx);
                rt::new_at(tmp_keys.add(idx), up_key);
                *(tmp_children as *mut *mut KnaMap_ValueNode_ptr_ValueNode_ptr_TreeNodeBase).add(idx.wrapping_add(1)) =
                    up_child;
                for i in idx..8 {
                    rt::new_at(tmp_keys.add(i.wrapping_add(1)), *p_keys.add(i));
                    *(tmp_children as *mut *mut KnaMap_ValueNode_ptr_ValueNode_ptr_TreeNodeBase)
                        .add(i.wrapping_add(2)) = *(&raw mut (*parent).children
                        as *mut *mut KnaMap_ValueNode_ptr_ValueNode_ptr_TreeNodeBase)
                        .add(i.wrapping_add(1));
                }
                (*parent).base.num_keys = Self::kMinKeys as u16;
                for i in 0..Self::kMinKeys {
                    Self::SetKey(parent, i, *tmp_keys.add(i));
                    *(&raw mut (*parent).children as *mut *mut KnaMap_ValueNode_ptr_ValueNode_ptr_TreeNodeBase)
                        .add(i) = *(tmp_children as *mut *mut KnaMap_ValueNode_ptr_ValueNode_ptr_TreeNodeBase).add(i);
                }
                (*parent).children[4] = (*tmp_children)[4];
                let right_internal = Self::AllocInternal(this);
                (*right_internal).base.num_keys = Self::kMinKeys as u16;
                for i in 0..Self::kMinKeys {
                    Self::SetKey(right_internal, i, *tmp_keys.add((Self::kMinKeys + 1).wrapping_add(i)));
                    *(&raw mut (*right_internal).children
                        as *mut *mut KnaMap_ValueNode_ptr_ValueNode_ptr_TreeNodeBase)
                        .add(i) = *(tmp_children as *mut *mut KnaMap_ValueNode_ptr_ValueNode_ptr_TreeNodeBase)
                        .add((Self::kMinKeys + 1).wrapping_add(i));
                }
                (*right_internal).children[4] = (*tmp_children)[9];
                up_key = *tmp_keys.add(Self::kMinKeys);
                up_child = right_internal as *mut KnaMap_ValueNode_ptr_ValueNode_ptr_TreeNodeBase;
            }
            d = d.wrapping_sub(1);
        }
        let _cmp = CmpLTImpl_usize_usize(depth.wrapping_add(1), Self::kMaxDepth);
        rt::check!(_cmp, V8_Fatal, c"depth + 1 < kMaxDepth");
        let new_root = Self::AllocInternal(this);
        (*new_root).base.num_keys = 1;
        Self::SetKey(new_root, 0, up_key);
        (*new_root).children[0] = (*this).root_;
        (*new_root).children[1] = up_child;
        (*this).root_ = new_root as *mut KnaMap_ValueNode_ptr_ValueNode_ptr_TreeNodeBase;
        pair_e707::new_bd72(inserted_ptr, true)
    }

    #[inline]
    pub unsafe fn maglev_InsertImpl_ValueNode_ptr_ref_ValueNode_ptr_ref_ValueNode_ptr_ref_1098_33ab7(
        this: *mut Self,
        k: *const *mut ValueNode,
        args: *mut *mut ValueNode,
    ) -> pair_e707 {
        if (*this).root_.is_null() {
            let mut leaf = Self::AllocLeaf(this);
            let res = Self::maglev_InsertIntoNonFullLeaf_ValueNode_ptr_ref_LeafNode_ptr_usize_ValueNode_ptr_ref_ValueNode__02eea(leaf, 0, k, args);
            (*this).root_ = leaf as *mut KnaMap_ValueNode_ptr_ValueNode_ptr_TreeNodeBase;
            (*this).size_ = 1;
            return pair_e707::new_bd72(res, true);
        }
        rt::local!(path, [KnaMap_ValueNode_ptr_ValueNode_ptr_PathEntry; 12]);
        let mut depth: usize = 0;
        let mut curr = (*this).root_;
        while !(*curr).is_leaf {
            let internal = curr as *mut KnaMap_ValueNode_ptr_ValueNode_ptr_InternalNode;
            let idx = Self::FindChildIndex(internal, k);
            *(path as *mut KnaMap_ValueNode_ptr_ValueNode_ptr_PathEntry).add(depth) =
                KnaMap_ValueNode_ptr_ValueNode_ptr_PathEntry { parent: internal, child_idx: idx as u16 };
            depth = depth.wrapping_add(1);
            curr =
                *(&raw mut (*internal).children as *mut *mut KnaMap_ValueNode_ptr_ValueNode_ptr_TreeNodeBase).add(idx);
        }
        let mut leaf = curr as *mut KnaMap_ValueNode_ptr_ValueNode_ptr_LeafNode;
        let pos = Self::LowerBound(leaf, k);
        leaf = Self::UnsharePathToLeaf(this, path as *mut KnaMap_ValueNode_ptr_ValueNode_ptr_PathEntry, depth, leaf);
        if pos < (*leaf).base.num_keys as usize && *KnaMap_ValueNode_ptr_ValueNode_ptr_LeafNode::key(leaf, pos) == *k {
            return pair_e707::new_0194(KnaMap_ValueNode_ptr_ValueNode_ptr_LeafNode::entries(leaf).add(pos), false);
        }
        (*this).size_ = (*this).size_.wrapping_add(1);
        if (*leaf).base.num_keys < 8 {
            return pair_e707::new_0194(Self::maglev_InsertIntoNonFullLeaf_ValueNode_ptr_ref_LeafNode_ptr_usize_ValueNode_ptr_ref_ValueNode__02eea(leaf, pos, k, args), true);
        }
        // Split full leaf into `leaf` (left) and `right`.
        let right = Self::AllocLeaf(this);
        let mut inserted_ptr: *mut pair_ValueNode_ptr_ValueNode_ptr =
            std::ptr::null_mut::<pair_ValueNode_ptr_ValueNode_ptr>();
        let left_entries = KnaMap_ValueNode_ptr_ValueNode_ptr_LeafNode::entries(leaf);
        let right_entries = KnaMap_ValueNode_ptr_ValueNode_ptr_LeafNode::entries(right);
        if pos <= Self::kMinKeys {
            for i in 0..Self::kMinKeys {
                rt::new_at(right_entries.add(i), *left_entries.add(Self::kMinKeys.wrapping_add(i)));
            }
            (*right).base.num_keys = Self::kMinKeys as u16;
            (*leaf).base.num_keys = Self::kMinKeys as u16;
            inserted_ptr = Self::maglev_InsertIntoNonFullLeaf_ValueNode_ptr_ref_LeafNode_ptr_usize_ValueNode_ptr_ref_ValueNode__02eea(leaf, pos, k, args);
        } else {
            let kSplit: usize = Self::kMinKeys + 1;
            let kRightInitial: usize = 3;
            for i in 0..kRightInitial {
                rt::new_at(right_entries.add(i), *left_entries.add(kSplit.wrapping_add(i)));
            }
            (*leaf).base.num_keys = kSplit as u16;
            (*right).base.num_keys = kRightInitial as u16;
            inserted_ptr = Self::maglev_InsertIntoNonFullLeaf_ValueNode_ptr_ref_LeafNode_ptr_usize_ValueNode_ptr_ref_ValueNode__02eea(right, pos.wrapping_sub(kSplit), k, args);
        }
        let mut up_key = *KnaMap_ValueNode_ptr_ValueNode_ptr_LeafNode::key(right, 0);
        let mut up_child = right as *mut KnaMap_ValueNode_ptr_ValueNode_ptr_TreeNodeBase;
        let mut d: i32 = (depth as i32).wrapping_sub(1);
        while d >= 0 {
            {
                let parent = (*(path as *mut KnaMap_ValueNode_ptr_ValueNode_ptr_PathEntry).offset(d as isize)).parent;
                let idx = (*(path as *mut KnaMap_ValueNode_ptr_ValueNode_ptr_PathEntry).offset(d as isize)).child_idx
                    as usize;
                let p_count = (*parent).base.num_keys as usize;
                if p_count < 8 {
                    let p_keys = KnaMap_ValueNode_ptr_ValueNode_ptr_InternalNode::keys(parent);
                    let mut i = p_count;
                    while i > idx {
                        Self::SetKey(parent, i, *p_keys.add(i.wrapping_sub(1)));
                        *(&raw mut (*parent).children as *mut *mut KnaMap_ValueNode_ptr_ValueNode_ptr_TreeNodeBase)
                            .add(i.wrapping_add(1)) = *(&raw mut (*parent).children
                            as *mut *mut KnaMap_ValueNode_ptr_ValueNode_ptr_TreeNodeBase)
                            .add(i);
                        i = i.wrapping_sub(1);
                    }
                    Self::SetKey(parent, idx, up_key);
                    *(&raw mut (*parent).children as *mut *mut KnaMap_ValueNode_ptr_ValueNode_ptr_TreeNodeBase)
                        .add(idx.wrapping_add(1)) = up_child;
                    (*parent).base.num_keys = p_count.wrapping_add(1) as u16;
                    return pair_e707::new_bd72(inserted_ptr, true);
                }
                // Split full InternalNode `parent`.
                rt::local!(tmp_keys_buf, rt::Align8<[i8; 72]>);
                let tmp_keys = launder_ValueNode_ptr(&raw mut (*tmp_keys_buf).0 as *mut *mut ValueNode);
                rt::local!(tmp_children, [*mut KnaMap_ValueNode_ptr_ValueNode_ptr_TreeNodeBase; 10]);
                let p_keys = KnaMap_ValueNode_ptr_ValueNode_ptr_InternalNode::keys(parent) as *const *mut ValueNode;
                for i in 0..idx {
                    rt::new_at(tmp_keys.add(i), *p_keys.add(i));
                    *(tmp_children as *mut *mut KnaMap_ValueNode_ptr_ValueNode_ptr_TreeNodeBase).add(i) =
                        *(&raw mut (*parent).children as *mut *mut KnaMap_ValueNode_ptr_ValueNode_ptr_TreeNodeBase)
                            .add(i);
                }
                *(tmp_children as *mut *mut KnaMap_ValueNode_ptr_ValueNode_ptr_TreeNodeBase).add(idx) =
                    *(&raw mut (*parent).children as *mut *mut KnaMap_ValueNode_ptr_ValueNode_ptr_TreeNodeBase)
                        .add(idx);
                rt::new_at(tmp_keys.add(idx), up_key);
                *(tmp_children as *mut *mut KnaMap_ValueNode_ptr_ValueNode_ptr_TreeNodeBase).add(idx.wrapping_add(1)) =
                    up_child;
                for i in idx..8 {
                    rt::new_at(tmp_keys.add(i.wrapping_add(1)), *p_keys.add(i));
                    *(tmp_children as *mut *mut KnaMap_ValueNode_ptr_ValueNode_ptr_TreeNodeBase)
                        .add(i.wrapping_add(2)) = *(&raw mut (*parent).children
                        as *mut *mut KnaMap_ValueNode_ptr_ValueNode_ptr_TreeNodeBase)
                        .add(i.wrapping_add(1));
                }
                (*parent).base.num_keys = Self::kMinKeys as u16;
                for i in 0..Self::kMinKeys {
                    Self::SetKey(parent, i, *tmp_keys.add(i));
                    *(&raw mut (*parent).children as *mut *mut KnaMap_ValueNode_ptr_ValueNode_ptr_TreeNodeBase)
                        .add(i) = *(tmp_children as *mut *mut KnaMap_ValueNode_ptr_ValueNode_ptr_TreeNodeBase).add(i);
                }
                (*parent).children[4] = (*tmp_children)[4];
                let right_internal = Self::AllocInternal(this);
                (*right_internal).base.num_keys = Self::kMinKeys as u16;
                for i in 0..Self::kMinKeys {
                    Self::SetKey(right_internal, i, *tmp_keys.add((Self::kMinKeys + 1).wrapping_add(i)));
                    *(&raw mut (*right_internal).children
                        as *mut *mut KnaMap_ValueNode_ptr_ValueNode_ptr_TreeNodeBase)
                        .add(i) = *(tmp_children as *mut *mut KnaMap_ValueNode_ptr_ValueNode_ptr_TreeNodeBase)
                        .add((Self::kMinKeys + 1).wrapping_add(i));
                }
                (*right_internal).children[4] = (*tmp_children)[9];
                up_key = *tmp_keys.add(Self::kMinKeys);
                up_child = right_internal as *mut KnaMap_ValueNode_ptr_ValueNode_ptr_TreeNodeBase;
            }
            d = d.wrapping_sub(1);
        }
        let _cmp = CmpLTImpl_usize_usize(depth.wrapping_add(1), Self::kMaxDepth);
        rt::check!(_cmp, V8_Fatal, c"depth + 1 < kMaxDepth");
        let new_root = Self::AllocInternal(this);
        (*new_root).base.num_keys = 1;
        Self::SetKey(new_root, 0, up_key);
        (*new_root).children[0] = (*this).root_;
        (*new_root).children[1] = up_child;
        (*this).root_ = new_root as *mut KnaMap_ValueNode_ptr_ValueNode_ptr_TreeNodeBase;
        pair_e707::new_bd72(inserted_ptr, true)
    }

    #[inline]
    pub unsafe fn maglev_InsertImpl_ValueNode_ptr_ref_ValueNode_ptr_ref_ValueNode_ptr_ref_1098_4f83f(
        this: *mut Self,
        k: *const *mut ValueNode,
        args: *const *mut ValueNode,
    ) -> pair_e707 {
        if (*this).root_.is_null() {
            let mut leaf = Self::AllocLeaf(this);
            let res = Self::maglev_InsertIntoNonFullLeaf_ValueNode_ptr_ref_LeafNode_ptr_usize_ValueNode_ptr_ref_ValueNode__04da9(leaf, 0, k, args);
            (*this).root_ = leaf as *mut KnaMap_ValueNode_ptr_ValueNode_ptr_TreeNodeBase;
            (*this).size_ = 1;
            return pair_e707::new_bd72(res, true);
        }
        rt::local!(path, [KnaMap_ValueNode_ptr_ValueNode_ptr_PathEntry; 12]);
        let mut depth: usize = 0;
        let mut curr = (*this).root_;
        while !(*curr).is_leaf {
            let internal = curr as *mut KnaMap_ValueNode_ptr_ValueNode_ptr_InternalNode;
            let idx = Self::FindChildIndex(internal, k);
            *(path as *mut KnaMap_ValueNode_ptr_ValueNode_ptr_PathEntry).add(depth) =
                KnaMap_ValueNode_ptr_ValueNode_ptr_PathEntry { parent: internal, child_idx: idx as u16 };
            depth = depth.wrapping_add(1);
            curr =
                *(&raw mut (*internal).children as *mut *mut KnaMap_ValueNode_ptr_ValueNode_ptr_TreeNodeBase).add(idx);
        }
        let mut leaf = curr as *mut KnaMap_ValueNode_ptr_ValueNode_ptr_LeafNode;
        let pos = Self::LowerBound(leaf, k);
        leaf = Self::UnsharePathToLeaf(this, path as *mut KnaMap_ValueNode_ptr_ValueNode_ptr_PathEntry, depth, leaf);
        if pos < (*leaf).base.num_keys as usize && *KnaMap_ValueNode_ptr_ValueNode_ptr_LeafNode::key(leaf, pos) == *k {
            return pair_e707::new_0194(KnaMap_ValueNode_ptr_ValueNode_ptr_LeafNode::entries(leaf).add(pos), false);
        }
        (*this).size_ = (*this).size_.wrapping_add(1);
        if (*leaf).base.num_keys < 8 {
            return pair_e707::new_0194(Self::maglev_InsertIntoNonFullLeaf_ValueNode_ptr_ref_LeafNode_ptr_usize_ValueNode_ptr_ref_ValueNode__04da9(leaf, pos, k, args), true);
        }
        // Split full leaf into `leaf` (left) and `right`.
        let right = Self::AllocLeaf(this);
        let mut inserted_ptr: *mut pair_ValueNode_ptr_ValueNode_ptr =
            std::ptr::null_mut::<pair_ValueNode_ptr_ValueNode_ptr>();
        let left_entries = KnaMap_ValueNode_ptr_ValueNode_ptr_LeafNode::entries(leaf);
        let right_entries = KnaMap_ValueNode_ptr_ValueNode_ptr_LeafNode::entries(right);
        if pos <= Self::kMinKeys {
            for i in 0..Self::kMinKeys {
                rt::new_at(right_entries.add(i), *left_entries.add(Self::kMinKeys.wrapping_add(i)));
            }
            (*right).base.num_keys = Self::kMinKeys as u16;
            (*leaf).base.num_keys = Self::kMinKeys as u16;
            inserted_ptr = Self::maglev_InsertIntoNonFullLeaf_ValueNode_ptr_ref_LeafNode_ptr_usize_ValueNode_ptr_ref_ValueNode__04da9(leaf, pos, k, args);
        } else {
            let kSplit: usize = Self::kMinKeys + 1;
            let kRightInitial: usize = 3;
            for i in 0..kRightInitial {
                rt::new_at(right_entries.add(i), *left_entries.add(kSplit.wrapping_add(i)));
            }
            (*leaf).base.num_keys = kSplit as u16;
            (*right).base.num_keys = kRightInitial as u16;
            inserted_ptr = Self::maglev_InsertIntoNonFullLeaf_ValueNode_ptr_ref_LeafNode_ptr_usize_ValueNode_ptr_ref_ValueNode__04da9(right, pos.wrapping_sub(kSplit), k, args);
        }
        let mut up_key = *KnaMap_ValueNode_ptr_ValueNode_ptr_LeafNode::key(right, 0);
        let mut up_child = right as *mut KnaMap_ValueNode_ptr_ValueNode_ptr_TreeNodeBase;
        let mut d: i32 = (depth as i32).wrapping_sub(1);
        while d >= 0 {
            {
                let parent = (*(path as *mut KnaMap_ValueNode_ptr_ValueNode_ptr_PathEntry).offset(d as isize)).parent;
                let idx = (*(path as *mut KnaMap_ValueNode_ptr_ValueNode_ptr_PathEntry).offset(d as isize)).child_idx
                    as usize;
                let p_count = (*parent).base.num_keys as usize;
                if p_count < 8 {
                    let p_keys = KnaMap_ValueNode_ptr_ValueNode_ptr_InternalNode::keys(parent);
                    let mut i = p_count;
                    while i > idx {
                        Self::SetKey(parent, i, *p_keys.add(i.wrapping_sub(1)));
                        *(&raw mut (*parent).children as *mut *mut KnaMap_ValueNode_ptr_ValueNode_ptr_TreeNodeBase)
                            .add(i.wrapping_add(1)) = *(&raw mut (*parent).children
                            as *mut *mut KnaMap_ValueNode_ptr_ValueNode_ptr_TreeNodeBase)
                            .add(i);
                        i = i.wrapping_sub(1);
                    }
                    Self::SetKey(parent, idx, up_key);
                    *(&raw mut (*parent).children as *mut *mut KnaMap_ValueNode_ptr_ValueNode_ptr_TreeNodeBase)
                        .add(idx.wrapping_add(1)) = up_child;
                    (*parent).base.num_keys = p_count.wrapping_add(1) as u16;
                    return pair_e707::new_bd72(inserted_ptr, true);
                }
                // Split full InternalNode `parent`.
                rt::local!(tmp_keys_buf, rt::Align8<[i8; 72]>);
                let tmp_keys = launder_ValueNode_ptr(&raw mut (*tmp_keys_buf).0 as *mut *mut ValueNode);
                rt::local!(tmp_children, [*mut KnaMap_ValueNode_ptr_ValueNode_ptr_TreeNodeBase; 10]);
                let p_keys = KnaMap_ValueNode_ptr_ValueNode_ptr_InternalNode::keys(parent) as *const *mut ValueNode;
                for i in 0..idx {
                    rt::new_at(tmp_keys.add(i), *p_keys.add(i));
                    *(tmp_children as *mut *mut KnaMap_ValueNode_ptr_ValueNode_ptr_TreeNodeBase).add(i) =
                        *(&raw mut (*parent).children as *mut *mut KnaMap_ValueNode_ptr_ValueNode_ptr_TreeNodeBase)
                            .add(i);
                }
                *(tmp_children as *mut *mut KnaMap_ValueNode_ptr_ValueNode_ptr_TreeNodeBase).add(idx) =
                    *(&raw mut (*parent).children as *mut *mut KnaMap_ValueNode_ptr_ValueNode_ptr_TreeNodeBase)
                        .add(idx);
                rt::new_at(tmp_keys.add(idx), up_key);
                *(tmp_children as *mut *mut KnaMap_ValueNode_ptr_ValueNode_ptr_TreeNodeBase).add(idx.wrapping_add(1)) =
                    up_child;
                for i in idx..8 {
                    rt::new_at(tmp_keys.add(i.wrapping_add(1)), *p_keys.add(i));
                    *(tmp_children as *mut *mut KnaMap_ValueNode_ptr_ValueNode_ptr_TreeNodeBase)
                        .add(i.wrapping_add(2)) = *(&raw mut (*parent).children
                        as *mut *mut KnaMap_ValueNode_ptr_ValueNode_ptr_TreeNodeBase)
                        .add(i.wrapping_add(1));
                }
                (*parent).base.num_keys = Self::kMinKeys as u16;
                for i in 0..Self::kMinKeys {
                    Self::SetKey(parent, i, *tmp_keys.add(i));
                    *(&raw mut (*parent).children as *mut *mut KnaMap_ValueNode_ptr_ValueNode_ptr_TreeNodeBase)
                        .add(i) = *(tmp_children as *mut *mut KnaMap_ValueNode_ptr_ValueNode_ptr_TreeNodeBase).add(i);
                }
                (*parent).children[4] = (*tmp_children)[4];
                let right_internal = Self::AllocInternal(this);
                (*right_internal).base.num_keys = Self::kMinKeys as u16;
                for i in 0..Self::kMinKeys {
                    Self::SetKey(right_internal, i, *tmp_keys.add((Self::kMinKeys + 1).wrapping_add(i)));
                    *(&raw mut (*right_internal).children
                        as *mut *mut KnaMap_ValueNode_ptr_ValueNode_ptr_TreeNodeBase)
                        .add(i) = *(tmp_children as *mut *mut KnaMap_ValueNode_ptr_ValueNode_ptr_TreeNodeBase)
                        .add((Self::kMinKeys + 1).wrapping_add(i));
                }
                (*right_internal).children[4] = (*tmp_children)[9];
                up_key = *tmp_keys.add(Self::kMinKeys);
                up_child = right_internal as *mut KnaMap_ValueNode_ptr_ValueNode_ptr_TreeNodeBase;
            }
            d = d.wrapping_sub(1);
        }
        let _cmp = CmpLTImpl_usize_usize(depth.wrapping_add(1), Self::kMaxDepth);
        rt::check!(_cmp, V8_Fatal, c"depth + 1 < kMaxDepth");
        let new_root = Self::AllocInternal(this);
        (*new_root).base.num_keys = 1;
        Self::SetKey(new_root, 0, up_key);
        (*new_root).children[0] = (*this).root_;
        (*new_root).children[1] = up_child;
        (*this).root_ = new_root as *mut KnaMap_ValueNode_ptr_ValueNode_ptr_TreeNodeBase;
        pair_e707::new_bd72(inserted_ptr, true)
    }
}

impl KnaMap_58f6 {
    #[inline]
    pub unsafe fn MutateValuesRec_Lambda(
        this: *mut Self,
        curr: *mut KnaMap_58f6_TreeNodeBase,
        path: *mut KnaMap_58f6_PathEntry,
        depth: usize,
        mut path_unshared: bool,
        fn_: *mut KnownNodeAspects_RemapPropertyAndContextNodes_1_Lambda_ref_Lambda_438,
    ) {
        if (*curr).is_leaf {
            let mut leaf = curr as *mut KnaMap_58f6_LeafNode;
            let mut unshared: bool = path_unshared && (*leaf).base.ref_count == 1;
            let mut i: usize = 0;
            let n = (*leaf).base.num_keys as usize;
            while i < n {
                'next: {
                    if !unshared {
                        let mut temp_val = *KnaMap_58f6_LeafNode::value(leaf, i);
                        KnownNodeAspects_RemapPropertyAndContextNodes_1_Lambda_ref_Lambda_438::call_pair_ValueNode_ptr_ValueNode_ptr(fn_, KnaMap_58f6_LeafNode::key(leaf, i), &raw mut temp_val);
                        if Self::ValueEquals(temp_val, *KnaMap_58f6_LeafNode::value(leaf, i)) {
                            break 'next;
                        }
                        leaf = Self::UnsharePathToLeaf(this, path, depth, leaf);
                        unshared = true;
                        *KnaMap_58f6_LeafNode::value(leaf, i) = temp_val;
                        break 'next;
                    }
                    KnownNodeAspects_RemapPropertyAndContextNodes_1_Lambda_ref_Lambda_438::call_pair_ValueNode_ptr_ValueNode_ptr(fn_, KnaMap_58f6_LeafNode::key(leaf, i), KnaMap_58f6_LeafNode::value(leaf, i));
                }
                i = i.wrapping_add(1);
            }
            return;
        }
        let mut internal = curr as *mut KnaMap_58f6_InternalNode;
        let count = (*internal).base.num_keys as usize;
        let mut i: usize = 0;
        while i <= count {
            *path.add(depth) = KnaMap_58f6_PathEntry { parent: internal, child_idx: i as u16 };
            Self::MutateValuesRec_Lambda(
                this,
                *(&raw mut (*internal).children as *mut *mut KnaMap_58f6_TreeNodeBase).add(i),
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

impl KnaMap_0f6e {
    #[inline]
    pub unsafe fn maglev_MutateValuesRec_Lambda_TreeNodeBase_ptr_PathEntry_ptr_usize_bool_Lambd_ce2e4(
        this: *mut Self,
        curr: *mut KnaMap_0f6e_TreeNodeBase,
        path: *mut KnaMap_0f6e_PathEntry,
        depth: usize,
        mut path_unshared: bool,
        fn_: *mut KnownNodeAspects_RemapPropertyAndContextNodes_1_Lambda_ref_Lambda_438,
    ) {
        if (*curr).is_leaf {
            let mut leaf = curr as *mut KnaMap_0f6e_LeafNode;
            let mut unshared: bool = path_unshared && (*leaf).base.ref_count == 1;
            let mut i: usize = 0;
            let n = (*leaf).base.num_keys as usize;
            while i < n {
                'next: {
                    if !unshared {
                        let mut temp_val = *KnaMap_0f6e_LeafNode::value(leaf, i);
                        KnownNodeAspects_RemapPropertyAndContextNodes_1_Lambda_ref_Lambda_438::call_tuple_ValueNode_ptr_i32(fn_, KnaMap_0f6e_LeafNode::key(leaf, i), &raw mut temp_val);
                        if Self::ValueEquals(temp_val, *KnaMap_0f6e_LeafNode::value(leaf, i)) {
                            break 'next;
                        }
                        leaf = Self::UnsharePathToLeaf(this, path, depth, leaf);
                        unshared = true;
                        *KnaMap_0f6e_LeafNode::value(leaf, i) = temp_val;
                        break 'next;
                    }
                    KnownNodeAspects_RemapPropertyAndContextNodes_1_Lambda_ref_Lambda_438::call_tuple_ValueNode_ptr_i32(
                        fn_,
                        KnaMap_0f6e_LeafNode::key(leaf, i),
                        KnaMap_0f6e_LeafNode::value(leaf, i),
                    );
                }
                i = i.wrapping_add(1);
            }
            return;
        }
        let mut internal = curr as *mut KnaMap_0f6e_InternalNode;
        let count = (*internal).base.num_keys as usize;
        let mut i: usize = 0;
        while i <= count {
            *path.add(depth) = KnaMap_0f6e_PathEntry { parent: internal, child_idx: i as u16 };
            Self::maglev_MutateValuesRec_Lambda_TreeNodeBase_ptr_PathEntry_ptr_usize_bool_Lambd_ce2e4(
                this,
                *(&raw mut (*internal).children as *mut *mut KnaMap_0f6e_TreeNodeBase).add(i),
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
    pub unsafe fn maglev_MutateValuesRec_Lambda_TreeNodeBase_ptr_PathEntry_ptr_usize_bool_Lambd_c8d76(
        this: *mut Self,
        curr: *mut KnaMap_0f6e_TreeNodeBase,
        path: *mut KnaMap_0f6e_PathEntry,
        depth: usize,
        mut path_unshared: bool,
        fn_: *mut KnownNodeAspects_ClearAliasedContextSlotsFor_Lambda,
    ) {
        if (*curr).is_leaf {
            let mut leaf = curr as *mut KnaMap_0f6e_LeafNode;
            let mut unshared: bool = path_unshared && (*leaf).base.ref_count == 1;
            let mut i: usize = 0;
            let n = (*leaf).base.num_keys as usize;
            while i < n {
                'next: {
                    if !unshared {
                        let mut temp_val = *KnaMap_0f6e_LeafNode::value(leaf, i);
                        KnownNodeAspects_ClearAliasedContextSlotsFor_Lambda::call(
                            fn_,
                            KnaMap_0f6e_LeafNode::key(leaf, i),
                            &raw mut temp_val,
                        );
                        if Self::ValueEquals(temp_val, *KnaMap_0f6e_LeafNode::value(leaf, i)) {
                            break 'next;
                        }
                        leaf = Self::UnsharePathToLeaf(this, path, depth, leaf);
                        unshared = true;
                        *KnaMap_0f6e_LeafNode::value(leaf, i) = temp_val;
                        break 'next;
                    }
                    KnownNodeAspects_ClearAliasedContextSlotsFor_Lambda::call(
                        fn_,
                        KnaMap_0f6e_LeafNode::key(leaf, i),
                        KnaMap_0f6e_LeafNode::value(leaf, i),
                    );
                }
                i = i.wrapping_add(1);
            }
            return;
        }
        let mut internal = curr as *mut KnaMap_0f6e_InternalNode;
        let count = (*internal).base.num_keys as usize;
        let mut i: usize = 0;
        while i <= count {
            *path.add(depth) = KnaMap_0f6e_PathEntry { parent: internal, child_idx: i as u16 };
            Self::maglev_MutateValuesRec_Lambda_TreeNodeBase_ptr_PathEntry_ptr_usize_bool_Lambd_c8d76(
                this,
                *(&raw mut (*internal).children as *mut *mut KnaMap_0f6e_TreeNodeBase).add(i),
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
    pub unsafe fn maglev_MutateValuesRec_Lambda_TreeNodeBase_ptr_PathEntry_ptr_usize_bool_Lambd_e0612(
        this: *mut Self,
        curr: *mut KnaMap_PropertyKey_959f_TreeNodeBase,
        path: *mut KnaMap_PropertyKey_959f_PathEntry,
        depth: usize,
        mut path_unshared: bool,
        fn_: *mut KnownNodeAspects_RemapPropertyAndContextNodes_1_Lambda_ref_Lambda_call_Lambda_443,
    ) {
        if (*curr).is_leaf {
            let mut leaf = curr as *mut KnaMap_PropertyKey_959f_LeafNode;
            let mut unshared: bool = path_unshared && (*leaf).base.ref_count == 1;
            let mut i: usize = 0;
            let n = (*leaf).base.num_keys as usize;
            while i < n {
                'next: {
                    if !unshared {
                        let mut temp_val =
                            KnaMap_ValueNode_ptr_ValueNode_ptr::maglev_new_KnaMap_ValueNode_ptr_ValueNode_ptr_ref_69ec0(
                                KnaMap_PropertyKey_959f_LeafNode::value(leaf, i),
                            );
                        let _temp_val = rt::guard(&raw mut temp_val);
                        KnownNodeAspects_RemapPropertyAndContextNodes_1_Lambda_ref_Lambda_call_Lambda_443::call(
                            fn_,
                            *KnaMap_PropertyKey_959f_LeafNode::key(leaf, i),
                            &raw mut temp_val,
                        );
                        if Self::ValueEquals(&raw const temp_val, KnaMap_PropertyKey_959f_LeafNode::value(leaf, i)) {
                            break 'next;
                        }
                        leaf = Self::UnsharePathToLeaf(this, path, depth, leaf);
                        unshared = true;
                        KnaMap_ValueNode_ptr_ValueNode_ptr::op_assign(
                            KnaMap_PropertyKey_959f_LeafNode::value(leaf, i),
                            &raw mut temp_val,
                        );
                        break 'next;
                    }
                    KnownNodeAspects_RemapPropertyAndContextNodes_1_Lambda_ref_Lambda_call_Lambda_443::call(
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
            *path.add(depth) = KnaMap_PropertyKey_959f_PathEntry { parent: internal, child_idx: i as u16 };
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
        fn_: *mut KnownNodeAspects_RemapPropertyAndContextNodes_0_Lambda_ref_Lambda_call_Lambda_443,
    ) {
        if (*curr).is_leaf {
            let mut leaf = curr as *mut KnaMap_PropertyKey_959f_LeafNode;
            let mut unshared: bool = path_unshared && (*leaf).base.ref_count == 1;
            let mut i: usize = 0;
            let n = (*leaf).base.num_keys as usize;
            while i < n {
                'next: {
                    if !unshared {
                        let mut temp_val =
                            KnaMap_ValueNode_ptr_ValueNode_ptr::maglev_new_KnaMap_ValueNode_ptr_ValueNode_ptr_ref_69ec0(
                                KnaMap_PropertyKey_959f_LeafNode::value(leaf, i),
                            );
                        let _temp_val = rt::guard(&raw mut temp_val);
                        KnownNodeAspects_RemapPropertyAndContextNodes_0_Lambda_ref_Lambda_call_Lambda_443::call(
                            fn_,
                            *KnaMap_PropertyKey_959f_LeafNode::key(leaf, i),
                            &raw mut temp_val,
                        );
                        if Self::ValueEquals(&raw const temp_val, KnaMap_PropertyKey_959f_LeafNode::value(leaf, i)) {
                            break 'next;
                        }
                        leaf = Self::UnsharePathToLeaf(this, path, depth, leaf);
                        unshared = true;
                        KnaMap_ValueNode_ptr_ValueNode_ptr::op_assign(
                            KnaMap_PropertyKey_959f_LeafNode::value(leaf, i),
                            &raw mut temp_val,
                        );
                        break 'next;
                    }
                    KnownNodeAspects_RemapPropertyAndContextNodes_0_Lambda_ref_Lambda_call_Lambda_443::call(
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
            *path.add(depth) = KnaMap_PropertyKey_959f_PathEntry { parent: internal, child_idx: i as u16 };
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
}

impl KnaMap_ValueNode_ptr_NodeInfo {
    #[inline]
    pub unsafe fn maglev_MutateValuesRec_Lambda_TreeNodeBase_ptr_PathEntry_ptr_usize_bool_Lambd_dbe43(
        this: *mut Self,
        curr: *mut KnaMap_ValueNode_ptr_NodeInfo_TreeNodeBase,
        path: *mut KnaMap_ValueNode_ptr_NodeInfo_PathEntry,
        depth: usize,
        mut path_unshared: bool,
        fn_: *mut KnownNodeAspects_ctor_Lambda_773,
    ) {
        if (*curr).is_leaf {
            let mut leaf = curr as *mut KnaMap_ValueNode_ptr_NodeInfo_LeafNode;
            let mut unshared: bool = path_unshared && (*leaf).base.ref_count == 1;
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
                        leaf = Self::UnsharePathToLeaf(this, path, depth, leaf);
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
        let mut internal = curr as *mut KnaMap_ValueNode_ptr_NodeInfo_InternalNode;
        let count = (*internal).base.num_keys as usize;
        let mut i: usize = 0;
        while i <= count {
            *path.add(depth) = KnaMap_ValueNode_ptr_NodeInfo_PathEntry { parent: internal, child_idx: i as u16 };
            Self::maglev_MutateValuesRec_Lambda_TreeNodeBase_ptr_PathEntry_ptr_usize_bool_Lambd_dbe43(
                this,
                *(&raw mut (*internal).children as *mut *mut KnaMap_ValueNode_ptr_NodeInfo_TreeNodeBase).add(i),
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
        curr: *mut KnaMap_ValueNode_ptr_NodeInfo_TreeNodeBase,
        path: *mut KnaMap_ValueNode_ptr_NodeInfo_PathEntry,
        depth: usize,
        mut path_unshared: bool,
        fn_: *mut KnownNodeAspects_OnSideEffect_Lambda,
    ) {
        if (*curr).is_leaf {
            let mut leaf = curr as *mut KnaMap_ValueNode_ptr_NodeInfo_LeafNode;
            let mut unshared: bool = path_unshared && (*leaf).base.ref_count == 1;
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
                        leaf = Self::UnsharePathToLeaf(this, path, depth, leaf);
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
        let mut internal = curr as *mut KnaMap_ValueNode_ptr_NodeInfo_InternalNode;
        let count = (*internal).base.num_keys as usize;
        let mut i: usize = 0;
        while i <= count {
            *path.add(depth) = KnaMap_ValueNode_ptr_NodeInfo_PathEntry { parent: internal, child_idx: i as u16 };
            Self::maglev_MutateValuesRec_Lambda_TreeNodeBase_ptr_PathEntry_ptr_usize_bool_Lambd_78c5e(
                this,
                *(&raw mut (*internal).children as *mut *mut KnaMap_ValueNode_ptr_NodeInfo_TreeNodeBase).add(i),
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
        curr: *mut KnaMap_ValueNode_ptr_NodeInfo_TreeNodeBase,
        path: *mut KnaMap_ValueNode_ptr_NodeInfo_PathEntry,
        depth: usize,
        mut path_unshared: bool,
        fn_: *mut maglev_KnownNodeAspects_MarkMapsStaleIfAny_Lambda_Lambda_460_2e7e6,
    ) {
        if (*curr).is_leaf {
            let mut leaf = curr as *mut KnaMap_ValueNode_ptr_NodeInfo_LeafNode;
            let mut unshared: bool = path_unshared && (*leaf).base.ref_count == 1;
            let mut i: usize = 0;
            let n = (*leaf).base.num_keys as usize;
            while i < n {
                'next: {
                    if !unshared {
                        let mut temp_val = *KnaMap_ValueNode_ptr_NodeInfo_LeafNode::value(leaf, i);
                        maglev_KnownNodeAspects_MarkMapsStaleIfAny_Lambda_Lambda_460_2e7e6::call(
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
                        leaf = Self::UnsharePathToLeaf(this, path, depth, leaf);
                        unshared = true;
                        *KnaMap_ValueNode_ptr_NodeInfo_LeafNode::value(leaf, i) = temp_val;
                        break 'next;
                    }
                    maglev_KnownNodeAspects_MarkMapsStaleIfAny_Lambda_Lambda_460_2e7e6::call(
                        fn_,
                        *KnaMap_ValueNode_ptr_NodeInfo_LeafNode::key(leaf, i),
                        KnaMap_ValueNode_ptr_NodeInfo_LeafNode::value(leaf, i),
                    );
                }
                i = i.wrapping_add(1);
            }
            return;
        }
        let mut internal = curr as *mut KnaMap_ValueNode_ptr_NodeInfo_InternalNode;
        let count = (*internal).base.num_keys as usize;
        let mut i: usize = 0;
        while i <= count {
            *path.add(depth) = KnaMap_ValueNode_ptr_NodeInfo_PathEntry { parent: internal, child_idx: i as u16 };
            Self::maglev_MutateValuesRec_Lambda_TreeNodeBase_ptr_PathEntry_ptr_usize_bool_Lambd_d0c9a(
                this,
                *(&raw mut (*internal).children as *mut *mut KnaMap_ValueNode_ptr_NodeInfo_TreeNodeBase).add(i),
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
        curr: *mut KnaMap_ValueNode_ptr_NodeInfo_TreeNodeBase,
        path: *mut KnaMap_ValueNode_ptr_NodeInfo_PathEntry,
        depth: usize,
        mut path_unshared: bool,
        fn_: *mut maglev_KnownNodeAspects_MarkMapsStaleIfAny_Lambda_Lambda_460_760fc,
    ) {
        if (*curr).is_leaf {
            let mut leaf = curr as *mut KnaMap_ValueNode_ptr_NodeInfo_LeafNode;
            let mut unshared: bool = path_unshared && (*leaf).base.ref_count == 1;
            let mut i: usize = 0;
            let n = (*leaf).base.num_keys as usize;
            while i < n {
                'next: {
                    if !unshared {
                        let mut temp_val = *KnaMap_ValueNode_ptr_NodeInfo_LeafNode::value(leaf, i);
                        maglev_KnownNodeAspects_MarkMapsStaleIfAny_Lambda_Lambda_460_760fc::call(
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
                        leaf = Self::UnsharePathToLeaf(this, path, depth, leaf);
                        unshared = true;
                        *KnaMap_ValueNode_ptr_NodeInfo_LeafNode::value(leaf, i) = temp_val;
                        break 'next;
                    }
                    maglev_KnownNodeAspects_MarkMapsStaleIfAny_Lambda_Lambda_460_760fc::call(
                        fn_,
                        *KnaMap_ValueNode_ptr_NodeInfo_LeafNode::key(leaf, i),
                        KnaMap_ValueNode_ptr_NodeInfo_LeafNode::value(leaf, i),
                    );
                }
                i = i.wrapping_add(1);
            }
            return;
        }
        let mut internal = curr as *mut KnaMap_ValueNode_ptr_NodeInfo_InternalNode;
        let count = (*internal).base.num_keys as usize;
        let mut i: usize = 0;
        while i <= count {
            *path.add(depth) = KnaMap_ValueNode_ptr_NodeInfo_PathEntry { parent: internal, child_idx: i as u16 };
            Self::maglev_MutateValuesRec_Lambda_TreeNodeBase_ptr_PathEntry_ptr_usize_bool_Lambd_19023(
                this,
                *(&raw mut (*internal).children as *mut *mut KnaMap_ValueNode_ptr_NodeInfo_TreeNodeBase).add(i),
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

impl KnaMap_ValueNode_ptr_ValueNode_ptr {
    #[inline]
    pub unsafe fn MutateValuesRec_Lambda(
        this: *mut Self,
        curr: *mut KnaMap_ValueNode_ptr_ValueNode_ptr_TreeNodeBase,
        path: *mut KnaMap_ValueNode_ptr_ValueNode_ptr_PathEntry,
        depth: usize,
        mut path_unshared: bool,
        fn_: *mut KnownNodeAspects_RemapPropertyAndContextNodes_1_Lambda_ref_Lambda_438,
    ) {
        if (*curr).is_leaf {
            let mut leaf = curr as *mut KnaMap_ValueNode_ptr_ValueNode_ptr_LeafNode;
            let mut unshared: bool = path_unshared && (*leaf).base.ref_count == 1;
            let mut i: usize = 0;
            let n = (*leaf).base.num_keys as usize;
            while i < n {
                'next: {
                    if !unshared {
                        let mut temp_val = *KnaMap_ValueNode_ptr_ValueNode_ptr_LeafNode::value(leaf, i);
                        KnownNodeAspects_RemapPropertyAndContextNodes_1_Lambda_ref_Lambda_438::call_ValueNode_ptr(
                            fn_,
                            KnaMap_ValueNode_ptr_ValueNode_ptr_LeafNode::key(leaf, i),
                            &raw mut temp_val,
                        );
                        if Self::ValueEquals(temp_val, *KnaMap_ValueNode_ptr_ValueNode_ptr_LeafNode::value(leaf, i)) {
                            break 'next;
                        }
                        leaf = Self::UnsharePathToLeaf(this, path, depth, leaf);
                        unshared = true;
                        *KnaMap_ValueNode_ptr_ValueNode_ptr_LeafNode::value(leaf, i) = temp_val;
                        break 'next;
                    }
                    KnownNodeAspects_RemapPropertyAndContextNodes_1_Lambda_ref_Lambda_438::call_ValueNode_ptr(
                        fn_,
                        KnaMap_ValueNode_ptr_ValueNode_ptr_LeafNode::key(leaf, i),
                        KnaMap_ValueNode_ptr_ValueNode_ptr_LeafNode::value(leaf, i),
                    );
                }
                i = i.wrapping_add(1);
            }
            return;
        }
        let mut internal = curr as *mut KnaMap_ValueNode_ptr_ValueNode_ptr_InternalNode;
        let count = (*internal).base.num_keys as usize;
        let mut i: usize = 0;
        while i <= count {
            *path.add(depth) = KnaMap_ValueNode_ptr_ValueNode_ptr_PathEntry { parent: internal, child_idx: i as u16 };
            Self::MutateValuesRec_Lambda(
                this,
                *(&raw mut (*internal).children as *mut *mut KnaMap_ValueNode_ptr_ValueNode_ptr_TreeNodeBase).add(i),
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

impl KnaMap_58f6 {
    #[inline]
    pub unsafe fn CollectLeaves(node: *mut KnaMap_58f6_TreeNodeBase, out: *mut base_SmallVector_LeafNode_ptr_64_7c312) {
        if (*node).is_leaf {
            base_SmallVector_LeafNode_ptr_64_7c312::push_back(out, node as *mut KnaMap_58f6_LeafNode);
            return;
        }
        let internal = node as *mut KnaMap_58f6_InternalNode;
        let mut i: usize = 0;
        let n = (*internal).base.num_keys as usize;
        while i <= n {
            Self::CollectLeaves(*(&raw mut (*internal).children as *mut *mut KnaMap_58f6_TreeNodeBase).add(i), out);
            i = i.wrapping_add(1);
        }
    }
}

impl KnaMap_0f6e {
    #[inline]
    pub unsafe fn CollectLeaves(node: *mut KnaMap_0f6e_TreeNodeBase, out: *mut base_SmallVector_LeafNode_ptr_64_b908c) {
        if (*node).is_leaf {
            base_SmallVector_LeafNode_ptr_64_b908c::push_back(out, node as *mut KnaMap_0f6e_LeafNode);
            return;
        }
        let internal = node as *mut KnaMap_0f6e_InternalNode;
        let mut i: usize = 0;
        let n = (*internal).base.num_keys as usize;
        while i <= n {
            Self::CollectLeaves(*(&raw mut (*internal).children as *mut *mut KnaMap_0f6e_TreeNodeBase).add(i), out);
            i = i.wrapping_add(1);
        }
    }
}

impl KnaMap_u32_AvailableExpression {
    #[inline]
    pub unsafe fn CollectLeaves(
        node: *mut KnaMap_u32_AvailableExpression_TreeNodeBase,
        out: *mut base_SmallVector_LeafNode_ptr_64_007d7,
    ) {
        if (*node).is_leaf {
            base_SmallVector_LeafNode_ptr_64_007d7::push_back(
                out,
                node as *mut KnaMap_u32_AvailableExpression_LeafNode,
            );
            return;
        }
        let internal = node as *mut KnaMap_u32_AvailableExpression_InternalNode;
        let mut i: usize = 0;
        let n = (*internal).base.num_keys as usize;
        while i <= n {
            Self::CollectLeaves(
                *(&raw mut (*internal).children as *mut *mut KnaMap_u32_AvailableExpression_TreeNodeBase).add(i),
                out,
            );
            i = i.wrapping_add(1);
        }
    }
}

impl KnaMap_PropertyKey_959f {
    #[inline]
    pub unsafe fn CollectLeaves(
        node: *mut KnaMap_PropertyKey_959f_TreeNodeBase,
        out: *mut base_SmallVector_LeafNode_ptr_64_7b5b8,
    ) {
        if (*node).is_leaf {
            base_SmallVector_LeafNode_ptr_64_7b5b8::push_back(out, node as *mut KnaMap_PropertyKey_959f_LeafNode);
            return;
        }
        let internal = node as *mut KnaMap_PropertyKey_959f_InternalNode;
        let mut i: usize = 0;
        let n = (*internal).base.num_keys as usize;
        while i <= n {
            Self::CollectLeaves(
                *(&raw mut (*internal).children as *mut *mut KnaMap_PropertyKey_959f_TreeNodeBase).add(i),
                out,
            );
            i = i.wrapping_add(1);
        }
    }
}

impl KnaMap_ValueNode_ptr_NodeInfo {
    #[inline]
    pub unsafe fn CollectLeaves(
        node: *mut KnaMap_ValueNode_ptr_NodeInfo_TreeNodeBase,
        out: *mut base_SmallVector_LeafNode_ptr_64_f7774,
    ) {
        if (*node).is_leaf {
            base_SmallVector_LeafNode_ptr_64_f7774::push_back(out, node as *mut KnaMap_ValueNode_ptr_NodeInfo_LeafNode);
            return;
        }
        let internal = node as *mut KnaMap_ValueNode_ptr_NodeInfo_InternalNode;
        let mut i: usize = 0;
        let n = (*internal).base.num_keys as usize;
        while i <= n {
            Self::CollectLeaves(
                *(&raw mut (*internal).children as *mut *mut KnaMap_ValueNode_ptr_NodeInfo_TreeNodeBase).add(i),
                out,
            );
            i = i.wrapping_add(1);
        }
    }
}

impl KnaMap_ValueNode_ptr_ValueNode_ptr {
    #[inline]
    pub unsafe fn CollectLeaves(
        node: *mut KnaMap_ValueNode_ptr_ValueNode_ptr_TreeNodeBase,
        out: *mut base_SmallVector_LeafNode_ptr_64_c9620,
    ) {
        if (*node).is_leaf {
            base_SmallVector_LeafNode_ptr_64_c9620::push_back(
                out,
                node as *mut KnaMap_ValueNode_ptr_ValueNode_ptr_LeafNode,
            );
            return;
        }
        let internal = node as *mut KnaMap_ValueNode_ptr_ValueNode_ptr_InternalNode;
        let mut i: usize = 0;
        let n = (*internal).base.num_keys as usize;
        while i <= n {
            Self::CollectLeaves(
                *(&raw mut (*internal).children as *mut *mut KnaMap_ValueNode_ptr_ValueNode_ptr_TreeNodeBase).add(i),
                out,
            );
            i = i.wrapping_add(1);
        }
    }
}

impl KnaMap_58f6 {
    #[inline]
    pub unsafe fn AppendOrCoalesceLeaf(
        this: *mut Self,
        out_leaves: *mut base_SmallVector_LeafNode_ptr_64_7c312,
        mut leaf: *mut KnaMap_58f6_LeafNode,
    ) {
        if base_SmallVector_LeafNode_ptr_64_7c312::empty(out_leaves) {
            base_SmallVector_LeafNode_ptr_64_7c312::push_back(out_leaves, leaf);
            return;
        }
        let mut prev = *base_SmallVector_LeafNode_ptr_64_7c312::back(out_leaves);
        if (*prev).base.num_keys as usize >= Self::kMinKeys && (*leaf).base.num_keys as usize >= Self::kMinKeys {
            base_SmallVector_LeafNode_ptr_64_7c312::push_back(out_leaves, leaf);
            return;
        }
        if (*prev).base.ref_count > 1 {
            prev = Self::UnshareLeaf(this, prev);
            *base_SmallVector_LeafNode_ptr_64_7c312::back(out_leaves) = prev;
        }
        let prev_count = (*prev).base.num_keys as usize;
        let leaf_count = (*leaf).base.num_keys as usize;
        let total: usize = prev_count.wrapping_add(leaf_count);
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
        let target_prev: usize = total / 2;
        if prev_count < target_prev {
            let move_count: usize = target_prev.wrapping_sub(prev_count);
            for i in 0..move_count {
                rt::new_at(prev_entries.add(prev_count.wrapping_add(i)), *leaf_entries.add(i));
            }
            for i in 0..leaf_count.wrapping_sub(move_count) {
                __Cr_pair_0767_40767::op_assign(leaf_entries.add(i), leaf_entries.add(move_count.wrapping_add(i)));
            }
            (*prev).base.num_keys = target_prev as u16;
            (*leaf).base.num_keys = leaf_count.wrapping_sub(move_count) as u16;
        } else if prev_count > target_prev {
            let move_count: usize = prev_count.wrapping_sub(target_prev);
            let mut i: usize = leaf_count.wrapping_add(move_count);
            while i > move_count {
                let dst_idx: usize = i.wrapping_sub(1);
                let src_idx: usize = dst_idx.wrapping_sub(move_count);
                if dst_idx >= leaf_count {
                    rt::new_at(leaf_entries.add(dst_idx), *leaf_entries.add(src_idx));
                } else {
                    __Cr_pair_0767_40767::op_assign(leaf_entries.add(dst_idx), leaf_entries.add(src_idx));
                }
                i = i.wrapping_sub(1);
            }
            for i in 0..move_count {
                if i >= leaf_count {
                    rt::new_at(leaf_entries.add(i), *prev_entries.add(target_prev.wrapping_add(i)));
                } else {
                    __Cr_pair_0767_40767::op_assign(leaf_entries.add(i), prev_entries.add(target_prev.wrapping_add(i)));
                }
            }
            (*prev).base.num_keys = target_prev as u16;
            (*leaf).base.num_keys = leaf_count.wrapping_add(move_count) as u16;
        }
        base_SmallVector_LeafNode_ptr_64_7c312::push_back(out_leaves, leaf);
    }
}

impl KnaMap_0f6e {
    #[inline]
    pub unsafe fn AppendOrCoalesceLeaf(
        this: *mut Self,
        out_leaves: *mut base_SmallVector_LeafNode_ptr_64_b908c,
        mut leaf: *mut KnaMap_0f6e_LeafNode,
    ) {
        if base_SmallVector_LeafNode_ptr_64_b908c::empty(out_leaves) {
            base_SmallVector_LeafNode_ptr_64_b908c::push_back(out_leaves, leaf);
            return;
        }
        let mut prev = *base_SmallVector_LeafNode_ptr_64_b908c::back(out_leaves);
        if (*prev).base.num_keys as usize >= Self::kMinKeys && (*leaf).base.num_keys as usize >= Self::kMinKeys {
            base_SmallVector_LeafNode_ptr_64_b908c::push_back(out_leaves, leaf);
            return;
        }
        if (*prev).base.ref_count > 1 {
            prev = Self::UnshareLeaf(this, prev);
            *base_SmallVector_LeafNode_ptr_64_b908c::back(out_leaves) = prev;
        }
        let prev_count = (*prev).base.num_keys as usize;
        let leaf_count = (*leaf).base.num_keys as usize;
        let total: usize = prev_count.wrapping_add(leaf_count);
        let prev_entries = KnaMap_0f6e_LeafNode::entries(prev);
        if total <= 8 {
            if (*leaf).base.ref_count == 1 {
                let leaf_entries = KnaMap_0f6e_LeafNode::entries(leaf);
                for i in 0..leaf_count {
                    rt::new_at(prev_entries.add(prev_count.wrapping_add(i)), *leaf_entries.add(i));
                }
            } else {
                let leaf_entries = KnaMap_0f6e_LeafNode::entries(leaf) as *const pair_5aab;
                for i in 0..leaf_count {
                    rt::new_at(prev_entries.add(prev_count.wrapping_add(i)), *leaf_entries.add(i));
                }
            }
            (*prev).base.num_keys = total as u16;
            Self::Release(this, leaf as *mut KnaMap_0f6e_TreeNodeBase);
            return;
        }
        if (*leaf).base.ref_count > 1 {
            leaf = Self::UnshareLeaf(this, leaf);
        }
        let leaf_entries = KnaMap_0f6e_LeafNode::entries(leaf);
        let target_prev: usize = total / 2;
        if prev_count < target_prev {
            let move_count: usize = target_prev.wrapping_sub(prev_count);
            for i in 0..move_count {
                rt::new_at(prev_entries.add(prev_count.wrapping_add(i)), *leaf_entries.add(i));
            }
            for i in 0..leaf_count.wrapping_sub(move_count) {
                pair_5aab::op_assign(leaf_entries.add(i), leaf_entries.add(move_count.wrapping_add(i)));
            }
            (*prev).base.num_keys = target_prev as u16;
            (*leaf).base.num_keys = leaf_count.wrapping_sub(move_count) as u16;
        } else if prev_count > target_prev {
            let move_count: usize = prev_count.wrapping_sub(target_prev);
            let mut i: usize = leaf_count.wrapping_add(move_count);
            while i > move_count {
                let dst_idx: usize = i.wrapping_sub(1);
                let src_idx: usize = dst_idx.wrapping_sub(move_count);
                if dst_idx >= leaf_count {
                    rt::new_at(leaf_entries.add(dst_idx), *leaf_entries.add(src_idx));
                } else {
                    pair_5aab::op_assign(leaf_entries.add(dst_idx), leaf_entries.add(src_idx));
                }
                i = i.wrapping_sub(1);
            }
            for i in 0..move_count {
                if i >= leaf_count {
                    rt::new_at(leaf_entries.add(i), *prev_entries.add(target_prev.wrapping_add(i)));
                } else {
                    pair_5aab::op_assign(leaf_entries.add(i), prev_entries.add(target_prev.wrapping_add(i)));
                }
            }
            (*prev).base.num_keys = target_prev as u16;
            (*leaf).base.num_keys = leaf_count.wrapping_add(move_count) as u16;
        }
        base_SmallVector_LeafNode_ptr_64_b908c::push_back(out_leaves, leaf);
    }
}

impl KnaMap_u32_AvailableExpression {
    #[inline]
    pub unsafe fn AppendOrCoalesceLeaf(
        this: *mut Self,
        out_leaves: *mut base_SmallVector_LeafNode_ptr_64_007d7,
        mut leaf: *mut KnaMap_u32_AvailableExpression_LeafNode,
    ) {
        if base_SmallVector_LeafNode_ptr_64_007d7::empty(out_leaves) {
            base_SmallVector_LeafNode_ptr_64_007d7::push_back(out_leaves, leaf);
            return;
        }
        let mut prev = *base_SmallVector_LeafNode_ptr_64_007d7::back(out_leaves);
        if (*prev).base.num_keys as usize >= Self::kMinKeys && (*leaf).base.num_keys as usize >= Self::kMinKeys {
            base_SmallVector_LeafNode_ptr_64_007d7::push_back(out_leaves, leaf);
            return;
        }
        if (*prev).base.ref_count > 1 {
            prev = Self::UnshareLeaf(this, prev);
            *base_SmallVector_LeafNode_ptr_64_007d7::back(out_leaves) = prev;
        }
        let prev_count = (*prev).base.num_keys as usize;
        let leaf_count = (*leaf).base.num_keys as usize;
        let total: usize = prev_count.wrapping_add(leaf_count);
        let prev_entries = KnaMap_u32_AvailableExpression_LeafNode::entries(prev);
        if total <= 8 {
            if (*leaf).base.ref_count == 1 {
                let leaf_entries = KnaMap_u32_AvailableExpression_LeafNode::entries(leaf);
                for i in 0..leaf_count {
                    rt::new_at(prev_entries.add(prev_count.wrapping_add(i)), *leaf_entries.add(i));
                }
            } else {
                let leaf_entries =
                    KnaMap_u32_AvailableExpression_LeafNode::entries(leaf) as *const pair_u32_AvailableExpression;
                for i in 0..leaf_count {
                    rt::new_at(prev_entries.add(prev_count.wrapping_add(i)), *leaf_entries.add(i));
                }
            }
            (*prev).base.num_keys = total as u16;
            Self::Release(this, leaf as *mut KnaMap_u32_AvailableExpression_TreeNodeBase);
            return;
        }
        if (*leaf).base.ref_count > 1 {
            leaf = Self::UnshareLeaf(this, leaf);
        }
        let leaf_entries = KnaMap_u32_AvailableExpression_LeafNode::entries(leaf);
        let target_prev: usize = total / 2;
        if prev_count < target_prev {
            let move_count: usize = target_prev.wrapping_sub(prev_count);
            for i in 0..move_count {
                rt::new_at(prev_entries.add(prev_count.wrapping_add(i)), *leaf_entries.add(i));
            }
            for i in 0..leaf_count.wrapping_sub(move_count) {
                pair_u32_AvailableExpression::op_assign(
                    leaf_entries.add(i),
                    leaf_entries.add(move_count.wrapping_add(i)),
                );
            }
            (*prev).base.num_keys = target_prev as u16;
            (*leaf).base.num_keys = leaf_count.wrapping_sub(move_count) as u16;
        } else if prev_count > target_prev {
            let move_count: usize = prev_count.wrapping_sub(target_prev);
            let mut i: usize = leaf_count.wrapping_add(move_count);
            while i > move_count {
                let dst_idx: usize = i.wrapping_sub(1);
                let src_idx: usize = dst_idx.wrapping_sub(move_count);
                if dst_idx >= leaf_count {
                    rt::new_at(leaf_entries.add(dst_idx), *leaf_entries.add(src_idx));
                } else {
                    pair_u32_AvailableExpression::op_assign(leaf_entries.add(dst_idx), leaf_entries.add(src_idx));
                }
                i = i.wrapping_sub(1);
            }
            for i in 0..move_count {
                if i >= leaf_count {
                    rt::new_at(leaf_entries.add(i), *prev_entries.add(target_prev.wrapping_add(i)));
                } else {
                    pair_u32_AvailableExpression::op_assign(
                        leaf_entries.add(i),
                        prev_entries.add(target_prev.wrapping_add(i)),
                    );
                }
            }
            (*prev).base.num_keys = target_prev as u16;
            (*leaf).base.num_keys = leaf_count.wrapping_add(move_count) as u16;
        }
        base_SmallVector_LeafNode_ptr_64_007d7::push_back(out_leaves, leaf);
    }
}

impl KnaMap_PropertyKey_959f {
    #[inline]
    pub unsafe fn AppendOrCoalesceLeaf(
        this: *mut Self,
        out_leaves: *mut base_SmallVector_LeafNode_ptr_64_7b5b8,
        mut leaf: *mut KnaMap_PropertyKey_959f_LeafNode,
    ) {
        if base_SmallVector_LeafNode_ptr_64_7b5b8::empty(out_leaves) {
            base_SmallVector_LeafNode_ptr_64_7b5b8::push_back(out_leaves, leaf);
            return;
        }
        let mut prev = *base_SmallVector_LeafNode_ptr_64_7b5b8::back(out_leaves);
        if (*prev).base.num_keys as usize >= Self::kMinKeys && (*leaf).base.num_keys as usize >= Self::kMinKeys {
            base_SmallVector_LeafNode_ptr_64_7b5b8::push_back(out_leaves, leaf);
            return;
        }
        if (*prev).base.ref_count > 1 {
            prev = Self::UnshareLeaf(this, prev);
            *base_SmallVector_LeafNode_ptr_64_7b5b8::back(out_leaves) = prev;
        }
        let prev_count = (*prev).base.num_keys as usize;
        let leaf_count = (*leaf).base.num_keys as usize;
        let total: usize = prev_count.wrapping_add(leaf_count);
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
            Self::Release(this, leaf as *mut KnaMap_PropertyKey_959f_TreeNodeBase);
            return;
        }
        if (*leaf).base.ref_count > 1 {
            leaf = Self::UnshareLeaf(this, leaf);
        }
        let leaf_entries = KnaMap_PropertyKey_959f_LeafNode::entries(leaf);
        let target_prev: usize = total / 2;
        if prev_count < target_prev {
            let move_count: usize = target_prev.wrapping_sub(prev_count);
            for i in 0..move_count {
                rt::new_at(
                    prev_entries.add(prev_count.wrapping_add(i)),
                    pair_PropertyKey_809d::__Cr_new_pair_PropertyKey_809d_ref_c3461(leaf_entries.add(i)),
                );
            }
            for i in 0..leaf_count.wrapping_sub(move_count) {
                pair_PropertyKey_809d::op_assign(leaf_entries.add(i), leaf_entries.add(move_count.wrapping_add(i)));
            }
            for i in leaf_count.wrapping_sub(move_count)..leaf_count {
                pair_PropertyKey_809d::dtor(leaf_entries.add(i));
            }
            (*prev).base.num_keys = target_prev as u16;
            (*leaf).base.num_keys = leaf_count.wrapping_sub(move_count) as u16;
        } else if prev_count > target_prev {
            let move_count: usize = prev_count.wrapping_sub(target_prev);
            let mut i: usize = leaf_count.wrapping_add(move_count);
            while i > move_count {
                let dst_idx: usize = i.wrapping_sub(1);
                let src_idx: usize = dst_idx.wrapping_sub(move_count);
                if dst_idx >= leaf_count {
                    rt::new_at(
                        leaf_entries.add(dst_idx),
                        pair_PropertyKey_809d::__Cr_new_pair_PropertyKey_809d_ref_c3461(leaf_entries.add(src_idx)),
                    );
                } else {
                    pair_PropertyKey_809d::op_assign(leaf_entries.add(dst_idx), leaf_entries.add(src_idx));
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
                    pair_PropertyKey_809d::op_assign(
                        leaf_entries.add(i),
                        prev_entries.add(target_prev.wrapping_add(i)),
                    );
                }
                pair_PropertyKey_809d::dtor(prev_entries.add(target_prev.wrapping_add(i)));
            }
            (*prev).base.num_keys = target_prev as u16;
            (*leaf).base.num_keys = leaf_count.wrapping_add(move_count) as u16;
        }
        base_SmallVector_LeafNode_ptr_64_7b5b8::push_back(out_leaves, leaf);
    }
}

impl KnaMap_ValueNode_ptr_NodeInfo {
    #[inline]
    pub unsafe fn AppendOrCoalesceLeaf(
        this: *mut Self,
        out_leaves: *mut base_SmallVector_LeafNode_ptr_64_f7774,
        mut leaf: *mut KnaMap_ValueNode_ptr_NodeInfo_LeafNode,
    ) {
        if base_SmallVector_LeafNode_ptr_64_f7774::empty(out_leaves) {
            base_SmallVector_LeafNode_ptr_64_f7774::push_back(out_leaves, leaf);
            return;
        }
        let mut prev = *base_SmallVector_LeafNode_ptr_64_f7774::back(out_leaves);
        if (*prev).base.num_keys as usize >= Self::kMinKeys && (*leaf).base.num_keys as usize >= Self::kMinKeys {
            base_SmallVector_LeafNode_ptr_64_f7774::push_back(out_leaves, leaf);
            return;
        }
        if (*prev).base.ref_count > 1 {
            prev = Self::UnshareLeaf(this, prev);
            *base_SmallVector_LeafNode_ptr_64_f7774::back(out_leaves) = prev;
        }
        let prev_count = (*prev).base.num_keys as usize;
        let leaf_count = (*leaf).base.num_keys as usize;
        let total: usize = prev_count.wrapping_add(leaf_count);
        let prev_entries = KnaMap_ValueNode_ptr_NodeInfo_LeafNode::entries(prev);
        if total <= 8 {
            if (*leaf).base.ref_count == 1 {
                let leaf_entries = KnaMap_ValueNode_ptr_NodeInfo_LeafNode::entries(leaf);
                for i in 0..leaf_count {
                    rt::new_at(prev_entries.add(prev_count.wrapping_add(i)), *leaf_entries.add(i));
                }
            } else {
                let leaf_entries =
                    KnaMap_ValueNode_ptr_NodeInfo_LeafNode::entries(leaf) as *const pair_ValueNode_ptr_NodeInfo;
                for i in 0..leaf_count {
                    rt::new_at(prev_entries.add(prev_count.wrapping_add(i)), *leaf_entries.add(i));
                }
            }
            (*prev).base.num_keys = total as u16;
            Self::Release(this, leaf as *mut KnaMap_ValueNode_ptr_NodeInfo_TreeNodeBase);
            return;
        }
        if (*leaf).base.ref_count > 1 {
            leaf = Self::UnshareLeaf(this, leaf);
        }
        let leaf_entries = KnaMap_ValueNode_ptr_NodeInfo_LeafNode::entries(leaf);
        let target_prev: usize = total / 2;
        if prev_count < target_prev {
            let move_count: usize = target_prev.wrapping_sub(prev_count);
            for i in 0..move_count {
                rt::new_at(prev_entries.add(prev_count.wrapping_add(i)), *leaf_entries.add(i));
            }
            for i in 0..leaf_count.wrapping_sub(move_count) {
                pair_ValueNode_ptr_NodeInfo::op_assign(
                    leaf_entries.add(i),
                    leaf_entries.add(move_count.wrapping_add(i)),
                );
            }
            (*prev).base.num_keys = target_prev as u16;
            (*leaf).base.num_keys = leaf_count.wrapping_sub(move_count) as u16;
        } else if prev_count > target_prev {
            let move_count: usize = prev_count.wrapping_sub(target_prev);
            let mut i: usize = leaf_count.wrapping_add(move_count);
            while i > move_count {
                let dst_idx: usize = i.wrapping_sub(1);
                let src_idx: usize = dst_idx.wrapping_sub(move_count);
                if dst_idx >= leaf_count {
                    rt::new_at(leaf_entries.add(dst_idx), *leaf_entries.add(src_idx));
                } else {
                    pair_ValueNode_ptr_NodeInfo::op_assign(leaf_entries.add(dst_idx), leaf_entries.add(src_idx));
                }
                i = i.wrapping_sub(1);
            }
            for i in 0..move_count {
                if i >= leaf_count {
                    rt::new_at(leaf_entries.add(i), *prev_entries.add(target_prev.wrapping_add(i)));
                } else {
                    pair_ValueNode_ptr_NodeInfo::op_assign(
                        leaf_entries.add(i),
                        prev_entries.add(target_prev.wrapping_add(i)),
                    );
                }
            }
            (*prev).base.num_keys = target_prev as u16;
            (*leaf).base.num_keys = leaf_count.wrapping_add(move_count) as u16;
        }
        base_SmallVector_LeafNode_ptr_64_f7774::push_back(out_leaves, leaf);
    }
}

impl KnaMap_ValueNode_ptr_ValueNode_ptr {
    #[inline]
    pub unsafe fn AppendOrCoalesceLeaf(
        this: *mut Self,
        out_leaves: *mut base_SmallVector_LeafNode_ptr_64_c9620,
        mut leaf: *mut KnaMap_ValueNode_ptr_ValueNode_ptr_LeafNode,
    ) {
        if base_SmallVector_LeafNode_ptr_64_c9620::empty(out_leaves) {
            base_SmallVector_LeafNode_ptr_64_c9620::push_back(out_leaves, leaf);
            return;
        }
        let mut prev = *base_SmallVector_LeafNode_ptr_64_c9620::back(out_leaves);
        if (*prev).base.num_keys as usize >= Self::kMinKeys && (*leaf).base.num_keys as usize >= Self::kMinKeys {
            base_SmallVector_LeafNode_ptr_64_c9620::push_back(out_leaves, leaf);
            return;
        }
        if (*prev).base.ref_count > 1 {
            prev = Self::UnshareLeaf(this, prev);
            *base_SmallVector_LeafNode_ptr_64_c9620::back(out_leaves) = prev;
        }
        let prev_count = (*prev).base.num_keys as usize;
        let leaf_count = (*leaf).base.num_keys as usize;
        let total: usize = prev_count.wrapping_add(leaf_count);
        let prev_entries = KnaMap_ValueNode_ptr_ValueNode_ptr_LeafNode::entries(prev);
        if total <= 8 {
            if (*leaf).base.ref_count == 1 {
                let leaf_entries = KnaMap_ValueNode_ptr_ValueNode_ptr_LeafNode::entries(leaf);
                for i in 0..leaf_count {
                    rt::new_at(prev_entries.add(prev_count.wrapping_add(i)), *leaf_entries.add(i));
                }
            } else {
                let leaf_entries = KnaMap_ValueNode_ptr_ValueNode_ptr_LeafNode::entries(leaf)
                    as *const pair_ValueNode_ptr_ValueNode_ptr;
                for i in 0..leaf_count {
                    rt::new_at(prev_entries.add(prev_count.wrapping_add(i)), *leaf_entries.add(i));
                }
            }
            (*prev).base.num_keys = total as u16;
            Self::Release(this, leaf as *mut KnaMap_ValueNode_ptr_ValueNode_ptr_TreeNodeBase);
            return;
        }
        if (*leaf).base.ref_count > 1 {
            leaf = Self::UnshareLeaf(this, leaf);
        }
        let leaf_entries = KnaMap_ValueNode_ptr_ValueNode_ptr_LeafNode::entries(leaf);
        let target_prev: usize = total / 2;
        if prev_count < target_prev {
            let move_count: usize = target_prev.wrapping_sub(prev_count);
            for i in 0..move_count {
                rt::new_at(prev_entries.add(prev_count.wrapping_add(i)), *leaf_entries.add(i));
            }
            for i in 0..leaf_count.wrapping_sub(move_count) {
                pair_ValueNode_ptr_ValueNode_ptr::__Cr_op_assign_pair_ValueNode_ptr_ValueNode_ptr_ref_d7d35(
                    leaf_entries.add(i),
                    leaf_entries.add(move_count.wrapping_add(i)),
                );
            }
            (*prev).base.num_keys = target_prev as u16;
            (*leaf).base.num_keys = leaf_count.wrapping_sub(move_count) as u16;
        } else if prev_count > target_prev {
            let move_count: usize = prev_count.wrapping_sub(target_prev);
            let mut i: usize = leaf_count.wrapping_add(move_count);
            while i > move_count {
                let dst_idx: usize = i.wrapping_sub(1);
                let src_idx: usize = dst_idx.wrapping_sub(move_count);
                if dst_idx >= leaf_count {
                    rt::new_at(leaf_entries.add(dst_idx), *leaf_entries.add(src_idx));
                } else {
                    pair_ValueNode_ptr_ValueNode_ptr::__Cr_op_assign_pair_ValueNode_ptr_ValueNode_ptr_ref_d7d35(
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
                    pair_ValueNode_ptr_ValueNode_ptr::__Cr_op_assign_pair_ValueNode_ptr_ValueNode_ptr_ref_d7d35(
                        leaf_entries.add(i),
                        prev_entries.add(target_prev.wrapping_add(i)),
                    );
                }
            }
            (*prev).base.num_keys = target_prev as u16;
            (*leaf).base.num_keys = leaf_count.wrapping_add(move_count) as u16;
        }
        base_SmallVector_LeafNode_ptr_64_c9620::push_back(out_leaves, leaf);
    }
}

impl KnaMap_58f6 {
    #[inline]
    pub unsafe fn BuildTreeFromLeaves(
        this: *mut Self,
        leaves: *mut base_SmallVector_LeafNode_ptr_64_7c312,
        total_size: usize,
    ) {
        if base_SmallVector_LeafNode_ptr_64_7c312::empty(leaves) {
            (*this).root_ = std::ptr::null_mut::<KnaMap_58f6_TreeNodeBase>();
            (*this).size_ = 0;
            return;
        }
        (*this).size_ = total_size as u32;
        if base_SmallVector_LeafNode_ptr_64_7c312::size(leaves) == 1 {
            (*this).root_ =
                *base_SmallVector_LeafNode_ptr_64_7c312::op_index(leaves, 0) as *mut KnaMap_58f6_TreeNodeBase;
            return;
        }
        rt::local!(current_level, base_SmallVector_TreeNodeBase_ptr_64_fd2e3);
        base_SmallVector_TreeNodeBase_ptr_64_fd2e3::ctor(current_level);
        let _current_level = rt::guard(current_level);
        base_SmallVector_TreeNodeBase_ptr_64_fd2e3::reserve(
            current_level,
            base_SmallVector_LeafNode_ptr_64_7c312::size(leaves),
        );
        for l in rt::values(
            base_SmallVector_LeafNode_ptr_64_7c312::begin(leaves),
            base_SmallVector_LeafNode_ptr_64_7c312::end(leaves),
        ) {
            base_SmallVector_TreeNodeBase_ptr_64_fd2e3::push_back(current_level, l as *mut KnaMap_58f6_TreeNodeBase);
        }
        while base_SmallVector_TreeNodeBase_ptr_64_fd2e3::size(current_level) > 1 {
            rt::local!(next_level, base_SmallVector_TreeNodeBase_ptr_64_fd2e3);
            base_SmallVector_TreeNodeBase_ptr_64_fd2e3::ctor(next_level);
            let _next_level = rt::guard(next_level);
            let m = base_SmallVector_TreeNodeBase_ptr_64_fd2e3::size(current_level);
            let mut idx: usize = 0;
            while idx < m {
                let remaining: usize = m.wrapping_sub(idx);
                let mut group_size: usize = 0;
                if remaining <= Self::kMaxChildren {
                    group_size = remaining;
                } else if remaining <= Self::kMaxChildren + Self::kMinKeys + 1 {
                    // Avoid leaving a trailing group with fewer than `kMinKeys + 1`
                    // children by splitting the last two groups evenly.
                    group_size = remaining / 2;
                } else {
                    group_size = Self::kMaxChildren;
                }
                let parent = Self::AllocInternal(this);
                (*parent).base.num_keys = group_size.wrapping_sub(1) as u16;
                (*parent).children[0] = *base_SmallVector_TreeNodeBase_ptr_64_fd2e3::op_index(current_level, idx);
                for j in 1..group_size {
                    let child =
                        *base_SmallVector_TreeNodeBase_ptr_64_fd2e3::op_index(current_level, idx.wrapping_add(j));
                    *(&raw mut (*parent).children as *mut *mut KnaMap_58f6_TreeNodeBase).add(j) = child;
                    Self::SetKey(parent, j.wrapping_sub(1), *Self::MinKey(child));
                }
                base_SmallVector_TreeNodeBase_ptr_64_fd2e3::push_back(
                    next_level,
                    parent as *mut KnaMap_58f6_TreeNodeBase,
                );
                idx = idx.wrapping_add(group_size);
            }
            base_SmallVector_TreeNodeBase_ptr_64_fd2e3::op_assign(current_level, next_level);
        }
        (*this).root_ = *base_SmallVector_TreeNodeBase_ptr_64_fd2e3::op_index(current_level, 0);
    }
}

impl KnaMap_0f6e {
    #[inline]
    pub unsafe fn BuildTreeFromLeaves(
        this: *mut Self,
        leaves: *mut base_SmallVector_LeafNode_ptr_64_b908c,
        total_size: usize,
    ) {
        if base_SmallVector_LeafNode_ptr_64_b908c::empty(leaves) {
            (*this).root_ = std::ptr::null_mut::<KnaMap_0f6e_TreeNodeBase>();
            (*this).size_ = 0;
            return;
        }
        (*this).size_ = total_size as u32;
        if base_SmallVector_LeafNode_ptr_64_b908c::size(leaves) == 1 {
            (*this).root_ =
                *base_SmallVector_LeafNode_ptr_64_b908c::op_index(leaves, 0) as *mut KnaMap_0f6e_TreeNodeBase;
            return;
        }
        rt::local!(current_level, base_SmallVector_TreeNodeBase_ptr_64_24358);
        base_SmallVector_TreeNodeBase_ptr_64_24358::ctor(current_level);
        let _current_level = rt::guard(current_level);
        base_SmallVector_TreeNodeBase_ptr_64_24358::reserve(
            current_level,
            base_SmallVector_LeafNode_ptr_64_b908c::size(leaves),
        );
        for l in rt::values(
            base_SmallVector_LeafNode_ptr_64_b908c::begin(leaves),
            base_SmallVector_LeafNode_ptr_64_b908c::end(leaves),
        ) {
            base_SmallVector_TreeNodeBase_ptr_64_24358::push_back(current_level, l as *mut KnaMap_0f6e_TreeNodeBase);
        }
        while base_SmallVector_TreeNodeBase_ptr_64_24358::size(current_level) > 1 {
            rt::local!(next_level, base_SmallVector_TreeNodeBase_ptr_64_24358);
            base_SmallVector_TreeNodeBase_ptr_64_24358::ctor(next_level);
            let _next_level = rt::guard(next_level);
            let m = base_SmallVector_TreeNodeBase_ptr_64_24358::size(current_level);
            let mut idx: usize = 0;
            while idx < m {
                let remaining: usize = m.wrapping_sub(idx);
                let mut group_size: usize = 0;
                if remaining <= Self::kMaxChildren {
                    group_size = remaining;
                } else if remaining <= Self::kMaxChildren + Self::kMinKeys + 1 {
                    // Avoid leaving a trailing group with fewer than `kMinKeys + 1`
                    // children by splitting the last two groups evenly.
                    group_size = remaining / 2;
                } else {
                    group_size = Self::kMaxChildren;
                }
                let parent = Self::AllocInternal(this);
                (*parent).base.num_keys = group_size.wrapping_sub(1) as u16;
                (*parent).children[0] = *base_SmallVector_TreeNodeBase_ptr_64_24358::op_index(current_level, idx);
                for j in 1..group_size {
                    let child =
                        *base_SmallVector_TreeNodeBase_ptr_64_24358::op_index(current_level, idx.wrapping_add(j));
                    *(&raw mut (*parent).children as *mut *mut KnaMap_0f6e_TreeNodeBase).add(j) = child;
                    Self::SetKey(parent, j.wrapping_sub(1), *Self::MinKey(child));
                }
                base_SmallVector_TreeNodeBase_ptr_64_24358::push_back(
                    next_level,
                    parent as *mut KnaMap_0f6e_TreeNodeBase,
                );
                idx = idx.wrapping_add(group_size);
            }
            base_SmallVector_TreeNodeBase_ptr_64_24358::op_assign(current_level, next_level);
        }
        (*this).root_ = *base_SmallVector_TreeNodeBase_ptr_64_24358::op_index(current_level, 0);
    }
}

impl KnaMap_u32_AvailableExpression {
    #[inline]
    pub unsafe fn BuildTreeFromLeaves(
        this: *mut Self,
        leaves: *mut base_SmallVector_LeafNode_ptr_64_007d7,
        total_size: usize,
    ) {
        if base_SmallVector_LeafNode_ptr_64_007d7::empty(leaves) {
            (*this).root_ = std::ptr::null_mut::<KnaMap_u32_AvailableExpression_TreeNodeBase>();
            (*this).size_ = 0;
            return;
        }
        (*this).size_ = total_size as u32;
        if base_SmallVector_LeafNode_ptr_64_007d7::size(leaves) == 1 {
            (*this).root_ = *base_SmallVector_LeafNode_ptr_64_007d7::op_index(leaves, 0)
                as *mut KnaMap_u32_AvailableExpression_TreeNodeBase;
            return;
        }
        rt::local!(current_level, base_SmallVector_TreeNodeBase_ptr_64_02e35);
        base_SmallVector_TreeNodeBase_ptr_64_02e35::ctor(current_level);
        let _current_level = rt::guard(current_level);
        base_SmallVector_TreeNodeBase_ptr_64_02e35::reserve(
            current_level,
            base_SmallVector_LeafNode_ptr_64_007d7::size(leaves),
        );
        for l in rt::values(
            base_SmallVector_LeafNode_ptr_64_007d7::begin(leaves),
            base_SmallVector_LeafNode_ptr_64_007d7::end(leaves),
        ) {
            base_SmallVector_TreeNodeBase_ptr_64_02e35::push_back(
                current_level,
                l as *mut KnaMap_u32_AvailableExpression_TreeNodeBase,
            );
        }
        while base_SmallVector_TreeNodeBase_ptr_64_02e35::size(current_level) > 1 {
            rt::local!(next_level, base_SmallVector_TreeNodeBase_ptr_64_02e35);
            base_SmallVector_TreeNodeBase_ptr_64_02e35::ctor(next_level);
            let _next_level = rt::guard(next_level);
            let m = base_SmallVector_TreeNodeBase_ptr_64_02e35::size(current_level);
            let mut idx: usize = 0;
            while idx < m {
                let remaining: usize = m.wrapping_sub(idx);
                let mut group_size: usize = 0;
                if remaining <= Self::kMaxChildren {
                    group_size = remaining;
                } else if remaining <= Self::kMaxChildren + Self::kMinKeys + 1 {
                    // Avoid leaving a trailing group with fewer than `kMinKeys + 1`
                    // children by splitting the last two groups evenly.
                    group_size = remaining / 2;
                } else {
                    group_size = Self::kMaxChildren;
                }
                let parent = Self::AllocInternal(this);
                (*parent).base.num_keys = group_size.wrapping_sub(1) as u16;
                (*parent).children[0] = *base_SmallVector_TreeNodeBase_ptr_64_02e35::op_index(current_level, idx);
                for j in 1..group_size {
                    let child =
                        *base_SmallVector_TreeNodeBase_ptr_64_02e35::op_index(current_level, idx.wrapping_add(j));
                    *(&raw mut (*parent).children as *mut *mut KnaMap_u32_AvailableExpression_TreeNodeBase).add(j) =
                        child;
                    Self::SetKey(parent, j.wrapping_sub(1), *Self::MinKey(child));
                }
                base_SmallVector_TreeNodeBase_ptr_64_02e35::push_back(
                    next_level,
                    parent as *mut KnaMap_u32_AvailableExpression_TreeNodeBase,
                );
                idx = idx.wrapping_add(group_size);
            }
            base_SmallVector_TreeNodeBase_ptr_64_02e35::op_assign(current_level, next_level);
        }
        (*this).root_ = *base_SmallVector_TreeNodeBase_ptr_64_02e35::op_index(current_level, 0);
    }
}

impl KnaMap_PropertyKey_959f {
    #[inline]
    pub unsafe fn BuildTreeFromLeaves(
        this: *mut Self,
        leaves: *mut base_SmallVector_LeafNode_ptr_64_7b5b8,
        total_size: usize,
    ) {
        if base_SmallVector_LeafNode_ptr_64_7b5b8::empty(leaves) {
            (*this).root_ = std::ptr::null_mut::<KnaMap_PropertyKey_959f_TreeNodeBase>();
            (*this).size_ = 0;
            return;
        }
        (*this).size_ = total_size as u32;
        if base_SmallVector_LeafNode_ptr_64_7b5b8::size(leaves) == 1 {
            (*this).root_ = *base_SmallVector_LeafNode_ptr_64_7b5b8::op_index(leaves, 0)
                as *mut KnaMap_PropertyKey_959f_TreeNodeBase;
            return;
        }
        rt::local!(current_level, base_SmallVector_TreeNodeBase_ptr_64_3a761);
        base_SmallVector_TreeNodeBase_ptr_64_3a761::ctor(current_level);
        let _current_level = rt::guard(current_level);
        base_SmallVector_TreeNodeBase_ptr_64_3a761::reserve(
            current_level,
            base_SmallVector_LeafNode_ptr_64_7b5b8::size(leaves),
        );
        for l in rt::values(
            base_SmallVector_LeafNode_ptr_64_7b5b8::begin(leaves),
            base_SmallVector_LeafNode_ptr_64_7b5b8::end(leaves),
        ) {
            base_SmallVector_TreeNodeBase_ptr_64_3a761::push_back(
                current_level,
                l as *mut KnaMap_PropertyKey_959f_TreeNodeBase,
            );
        }
        while base_SmallVector_TreeNodeBase_ptr_64_3a761::size(current_level) > 1 {
            rt::local!(next_level, base_SmallVector_TreeNodeBase_ptr_64_3a761);
            base_SmallVector_TreeNodeBase_ptr_64_3a761::ctor(next_level);
            let _next_level = rt::guard(next_level);
            let m = base_SmallVector_TreeNodeBase_ptr_64_3a761::size(current_level);
            let mut idx: usize = 0;
            while idx < m {
                let remaining: usize = m.wrapping_sub(idx);
                let mut group_size: usize = 0;
                if remaining <= Self::kMaxChildren {
                    group_size = remaining;
                } else if remaining <= Self::kMaxChildren + Self::kMinKeys + 1 {
                    // Avoid leaving a trailing group with fewer than `kMinKeys + 1`
                    // children by splitting the last two groups evenly.
                    group_size = remaining / 2;
                } else {
                    group_size = Self::kMaxChildren;
                }
                let parent = Self::AllocInternal(this);
                (*parent).base.num_keys = group_size.wrapping_sub(1) as u16;
                (*parent).children[0] = *base_SmallVector_TreeNodeBase_ptr_64_3a761::op_index(current_level, idx);
                for j in 1..group_size {
                    let child =
                        *base_SmallVector_TreeNodeBase_ptr_64_3a761::op_index(current_level, idx.wrapping_add(j));
                    *(&raw mut (*parent).children as *mut *mut KnaMap_PropertyKey_959f_TreeNodeBase).add(j) = child;
                    Self::SetKey(parent, j.wrapping_sub(1), *Self::MinKey(child));
                }
                base_SmallVector_TreeNodeBase_ptr_64_3a761::push_back(
                    next_level,
                    parent as *mut KnaMap_PropertyKey_959f_TreeNodeBase,
                );
                idx = idx.wrapping_add(group_size);
            }
            base_SmallVector_TreeNodeBase_ptr_64_3a761::op_assign(current_level, next_level);
        }
        (*this).root_ = *base_SmallVector_TreeNodeBase_ptr_64_3a761::op_index(current_level, 0);
    }
}

impl KnaMap_ValueNode_ptr_NodeInfo {
    #[inline]
    pub unsafe fn BuildTreeFromLeaves(
        this: *mut Self,
        leaves: *mut base_SmallVector_LeafNode_ptr_64_f7774,
        total_size: usize,
    ) {
        if base_SmallVector_LeafNode_ptr_64_f7774::empty(leaves) {
            (*this).root_ = std::ptr::null_mut::<KnaMap_ValueNode_ptr_NodeInfo_TreeNodeBase>();
            (*this).size_ = 0;
            return;
        }
        (*this).size_ = total_size as u32;
        if base_SmallVector_LeafNode_ptr_64_f7774::size(leaves) == 1 {
            (*this).root_ = *base_SmallVector_LeafNode_ptr_64_f7774::op_index(leaves, 0)
                as *mut KnaMap_ValueNode_ptr_NodeInfo_TreeNodeBase;
            return;
        }
        rt::local!(current_level, base_SmallVector_TreeNodeBase_ptr_64_d5c1a);
        base_SmallVector_TreeNodeBase_ptr_64_d5c1a::ctor(current_level);
        let _current_level = rt::guard(current_level);
        base_SmallVector_TreeNodeBase_ptr_64_d5c1a::reserve(
            current_level,
            base_SmallVector_LeafNode_ptr_64_f7774::size(leaves),
        );
        for l in rt::values(
            base_SmallVector_LeafNode_ptr_64_f7774::begin(leaves),
            base_SmallVector_LeafNode_ptr_64_f7774::end(leaves),
        ) {
            base_SmallVector_TreeNodeBase_ptr_64_d5c1a::push_back(
                current_level,
                l as *mut KnaMap_ValueNode_ptr_NodeInfo_TreeNodeBase,
            );
        }
        while base_SmallVector_TreeNodeBase_ptr_64_d5c1a::size(current_level) > 1 {
            rt::local!(next_level, base_SmallVector_TreeNodeBase_ptr_64_d5c1a);
            base_SmallVector_TreeNodeBase_ptr_64_d5c1a::ctor(next_level);
            let _next_level = rt::guard(next_level);
            let m = base_SmallVector_TreeNodeBase_ptr_64_d5c1a::size(current_level);
            let mut idx: usize = 0;
            while idx < m {
                let remaining: usize = m.wrapping_sub(idx);
                let mut group_size: usize = 0;
                if remaining <= Self::kMaxChildren {
                    group_size = remaining;
                } else if remaining <= Self::kMaxChildren + Self::kMinKeys + 1 {
                    // Avoid leaving a trailing group with fewer than `kMinKeys + 1`
                    // children by splitting the last two groups evenly.
                    group_size = remaining / 2;
                } else {
                    group_size = Self::kMaxChildren;
                }
                let parent = Self::AllocInternal(this);
                (*parent).base.num_keys = group_size.wrapping_sub(1) as u16;
                (*parent).children[0] = *base_SmallVector_TreeNodeBase_ptr_64_d5c1a::op_index(current_level, idx);
                for j in 1..group_size {
                    let child =
                        *base_SmallVector_TreeNodeBase_ptr_64_d5c1a::op_index(current_level, idx.wrapping_add(j));
                    *(&raw mut (*parent).children as *mut *mut KnaMap_ValueNode_ptr_NodeInfo_TreeNodeBase).add(j) =
                        child;
                    Self::SetKey(parent, j.wrapping_sub(1), *Self::MinKey(child));
                }
                base_SmallVector_TreeNodeBase_ptr_64_d5c1a::push_back(
                    next_level,
                    parent as *mut KnaMap_ValueNode_ptr_NodeInfo_TreeNodeBase,
                );
                idx = idx.wrapping_add(group_size);
            }
            base_SmallVector_TreeNodeBase_ptr_64_d5c1a::op_assign(current_level, next_level);
        }
        (*this).root_ = *base_SmallVector_TreeNodeBase_ptr_64_d5c1a::op_index(current_level, 0);
    }
}

impl KnaMap_ValueNode_ptr_ValueNode_ptr {
    #[inline]
    pub unsafe fn BuildTreeFromLeaves(
        this: *mut Self,
        leaves: *mut base_SmallVector_LeafNode_ptr_64_c9620,
        total_size: usize,
    ) {
        if base_SmallVector_LeafNode_ptr_64_c9620::empty(leaves) {
            (*this).root_ = std::ptr::null_mut::<KnaMap_ValueNode_ptr_ValueNode_ptr_TreeNodeBase>();
            (*this).size_ = 0;
            return;
        }
        (*this).size_ = total_size as u32;
        if base_SmallVector_LeafNode_ptr_64_c9620::size(leaves) == 1 {
            (*this).root_ = *base_SmallVector_LeafNode_ptr_64_c9620::op_index(leaves, 0)
                as *mut KnaMap_ValueNode_ptr_ValueNode_ptr_TreeNodeBase;
            return;
        }
        rt::local!(current_level, base_SmallVector_TreeNodeBase_ptr_64_f7c3b);
        base_SmallVector_TreeNodeBase_ptr_64_f7c3b::ctor(current_level);
        let _current_level = rt::guard(current_level);
        base_SmallVector_TreeNodeBase_ptr_64_f7c3b::reserve(
            current_level,
            base_SmallVector_LeafNode_ptr_64_c9620::size(leaves),
        );
        for l in rt::values(
            base_SmallVector_LeafNode_ptr_64_c9620::begin(leaves),
            base_SmallVector_LeafNode_ptr_64_c9620::end(leaves),
        ) {
            base_SmallVector_TreeNodeBase_ptr_64_f7c3b::push_back(
                current_level,
                l as *mut KnaMap_ValueNode_ptr_ValueNode_ptr_TreeNodeBase,
            );
        }
        while base_SmallVector_TreeNodeBase_ptr_64_f7c3b::size(current_level) > 1 {
            rt::local!(next_level, base_SmallVector_TreeNodeBase_ptr_64_f7c3b);
            base_SmallVector_TreeNodeBase_ptr_64_f7c3b::ctor(next_level);
            let _next_level = rt::guard(next_level);
            let m = base_SmallVector_TreeNodeBase_ptr_64_f7c3b::size(current_level);
            let mut idx: usize = 0;
            while idx < m {
                let remaining: usize = m.wrapping_sub(idx);
                let mut group_size: usize = 0;
                if remaining <= Self::kMaxChildren {
                    group_size = remaining;
                } else if remaining <= Self::kMaxChildren + Self::kMinKeys + 1 {
                    // Avoid leaving a trailing group with fewer than `kMinKeys + 1`
                    // children by splitting the last two groups evenly.
                    group_size = remaining / 2;
                } else {
                    group_size = Self::kMaxChildren;
                }
                let parent = Self::AllocInternal(this);
                (*parent).base.num_keys = group_size.wrapping_sub(1) as u16;
                (*parent).children[0] = *base_SmallVector_TreeNodeBase_ptr_64_f7c3b::op_index(current_level, idx);
                for j in 1..group_size {
                    let child =
                        *base_SmallVector_TreeNodeBase_ptr_64_f7c3b::op_index(current_level, idx.wrapping_add(j));
                    *(&raw mut (*parent).children as *mut *mut KnaMap_ValueNode_ptr_ValueNode_ptr_TreeNodeBase)
                        .add(j) = child;
                    Self::SetKey(parent, j.wrapping_sub(1), *Self::MinKey(child));
                }
                base_SmallVector_TreeNodeBase_ptr_64_f7c3b::push_back(
                    next_level,
                    parent as *mut KnaMap_ValueNode_ptr_ValueNode_ptr_TreeNodeBase,
                );
                idx = idx.wrapping_add(group_size);
            }
            base_SmallVector_TreeNodeBase_ptr_64_f7c3b::op_assign(current_level, next_level);
        }
        (*this).root_ = *base_SmallVector_TreeNodeBase_ptr_64_f7c3b::op_index(current_level, 0);
    }
}
