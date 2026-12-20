// Copyright 2026 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/maglev/maglev-kna-map.h

use crate::lib::__utility::pair::pair_i32_i32;
use crate::lib::__utility::piecewise_construct::piecewise_construct;
use crate::lib::tuple::forward_as_tuple;
use crate::src::base::logging::{CmpLTImpl_usize_usize, V8_Fatal};
use crate::src::copies::lib::__functional::operations::equal_to_i32;
use crate::src::copies::lib::__new::launder::{launder_const_u32, launder_i32, launder_u32};
use crate::src::copies::lib::tuple::{
    __Cr_forward_as_tuple_i32_ref_i32_ref_1154_3ff6e, __Cr_forward_as_tuple_i32_ref_i32_ref_1154_da72c,
    forward_as_tuple_i32, forward_as_tuple_u32_ref,
};
use crate::src::flags::flags::v8_flags;
use crate::src::maglev::maglev_kna_map::{DefaultMergeFunc, NeverKeepLhsOnly};
use crate::src::zone::zone::Zone;
use crate::test_::common::copies::lib::__utility::pair::pair_pair_i32_i32_ptr_bool;
use crate::test_::unittests::copies::lib::__new::launder::{
    launder_25c2, launder_const_i32, launder_const_pair_i32_KnaMap_i32_i32_4, launder_const_pair_i32_MockNodeInfo,
    launder_const_pair_i32_i32, launder_pair_i32_KnaMap_i32_i32_4, launder_pair_i32_MockNodeInfo, launder_pair_i32_i32,
    launder_pair_u32_MockAvailableExpression,
};
use crate::test_::unittests::copies::lib::__utility::pair::{
    __Cr_get_0_iterator_bool_pair_iterator_bool_ref_610_48e62,
    __Cr_get_0_iterator_bool_pair_iterator_bool_ref_610_61a0e,
    __Cr_get_1_iterator_bool_pair_iterator_bool_ref_610_0b9f4,
    __Cr_get_1_iterator_bool_pair_iterator_bool_ref_610_354eb, __Cr_pair_iterator_bool_78ce5,
    __Cr_pair_iterator_bool_8690a, __Cr_pair_iterator_bool_c36cb, get_0_1746, get_0_i32_i32,
    get_0_pair_i32_i32_ptr_bool, get_1_562e, get_1_i32_i32, get_1_pair_i32_i32_ptr_bool, pair_2f46, pair_666a,
    pair_i32_KnaMap_i32_i32_4, pair_i32_MockNodeInfo, pair_pair_i32_MockNodeInfo_ptr_bool,
    pair_u32_MockAvailableExpression,
};
use crate::test_::unittests::copies::lib::tuple::forward_as_tuple_Pool_ptr;
use crate::test_::unittests::copies::src::base::small_vector::{
    base_SmallVector_LeafNode_ptr_64_24642, base_SmallVector_LeafNode_ptr_64_3618c,
    base_SmallVector_LeafNode_ptr_64_b2964, base_SmallVector_LeafNode_ptr_64_b6966,
    base_SmallVector_LeafNode_ptr_64_e3e59, base_SmallVector_TreeNodeBase_ptr_64_05fec,
    base_SmallVector_TreeNodeBase_ptr_64_2ee1f, base_SmallVector_TreeNodeBase_ptr_64_d8f32,
    base_SmallVector_TreeNodeBase_ptr_64_eb64c, base_SmallVector_TreeNodeBase_ptr_64_f4281,
};
use crate::test_::unittests::maglev::maglev_kna_map_unittest::{
    KnaMapTest_CopyOnWriteAndPoolFreelistReuse_Test_TestBody_Lambda_343,
    KnaMapTest_CopyOnWriteAndPoolFreelistReuse_Test_TestBody_Lambda_347,
    KnaMapTest_DestructivelyMergeWithNodeInfoAndAvailableExpressionFlavors_Test_TestBody_Lambda_439,
    KnaMapTest_DestructivelyMergeWithNodeInfoAndAvailableExpressionFlavors_Test_TestBody_Lambda_456,
    KnaMapTest_DestructivelyMergeWithNodeInfoAndAvailableExpressionFlavors_Test_TestBody_Lambda_475,
    KnaMapTest_DestructivelyMergeWithNodeInfoAndAvailableExpressionFlavors_Test_TestBody_Lambda_489,
    KnaMapTest_EraseAllInSharedLeafDoesNotAllocateNewLeaf_Test_TestBody_Lambda,
    KnaMapTest_FindConstVsMutableAndSharedInnerMapDestructiveMerge_Test_TestBody_Lambda,
    KnaMapTest_RunRandomizedDifferentialAgainstStdMap_KnaMap_i32_i32_4_Lambda_207,
    KnaMapTest_RunRandomizedDifferentialAgainstStdMap_KnaMap_i32_i32_4_Lambda_221,
    KnaMapTest_RunRandomizedDifferentialAgainstStdMap_KnaMap_i32_i32_4_Lambda_230,
    KnaMapTest_RunRandomizedDifferentialAgainstStdMap_KnaMap_i32_i32_4_Lambda_231,
    KnaMapTest_RunRandomizedDifferentialAgainstStdMap_KnaMap_i32_i32_4_Lambda_245,
    KnaMapTest_RunRandomizedDifferentialAgainstStdMap_KnaMap_i32_i32_4_Lambda_264,
    KnaMapTest_RunRandomizedDifferentialAgainstStdMap_KnaMap_i32_i32_4_Lambda_268,
    KnaMapTest_RunRandomizedDifferentialAgainstStdMap_KnaMap_i32_i32_4_Lambda_288,
    KnaMapTest_RunRandomizedDifferentialAgainstStdMap_KnaMap_i32_i32_4_Lambda_289,
    KnaMapTest_RunRandomizedDifferentialAgainstStdMap_KnaMap_i32_i32_Lambda_207,
    KnaMapTest_RunRandomizedDifferentialAgainstStdMap_KnaMap_i32_i32_Lambda_221,
    KnaMapTest_RunRandomizedDifferentialAgainstStdMap_KnaMap_i32_i32_Lambda_230,
    KnaMapTest_RunRandomizedDifferentialAgainstStdMap_KnaMap_i32_i32_Lambda_231,
    KnaMapTest_RunRandomizedDifferentialAgainstStdMap_KnaMap_i32_i32_Lambda_245,
    KnaMapTest_RunRandomizedDifferentialAgainstStdMap_KnaMap_i32_i32_Lambda_264,
    KnaMapTest_RunRandomizedDifferentialAgainstStdMap_KnaMap_i32_i32_Lambda_268,
    KnaMapTest_RunRandomizedDifferentialAgainstStdMap_KnaMap_i32_i32_Lambda_288,
    KnaMapTest_RunRandomizedDifferentialAgainstStdMap_KnaMap_i32_i32_Lambda_289, MockAvailableExpression, MockNodeInfo,
};

impl DefaultMergeFunc {
    #[inline]
    pub unsafe fn call_i32_i32(self, p1: *const i32, lhs: i32, rhs: i32) -> bool { lhs == rhs }
}

impl NeverKeepLhsOnly {
    #[inline]
    pub unsafe fn call_i32_i32(self, p1: *const i32, p2: *mut i32) -> bool { false }

    #[inline]
    pub unsafe fn call_i32_MockNodeInfo(self, p1: *const i32, p2: *mut MockNodeInfo) -> bool { false }

    #[inline]
    pub unsafe fn call_i32_KnaMap_i32_i32_4(self, p1: *const i32, p2: *mut KnaMap_i32_i32_4) -> bool { false }

    #[inline]
    pub unsafe fn call_u32_MockAvailableExpression(self, p1: *const u32, p2: *mut MockAvailableExpression) -> bool {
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
pub struct KnaMap_i32_i32_4 {
    pub root_: *mut KnaMap_i32_i32_4_TreeNodeBase,
    pub pool_: *mut KnaMap_i32_i32_4_Pool,
    pub size_: u32,
}

impl rt::Destroy for KnaMap_i32_i32_4 {
    #[inline(always)]
    unsafe fn destroy(this: *mut KnaMap_i32_i32_4) { KnaMap_i32_i32_4::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct KnaMap_i32_i32 {
    pub root_: *mut KnaMap_i32_i32_TreeNodeBase,
    pub pool_: *mut KnaMap_i32_i32_Pool,
    pub size_: u32,
}

impl rt::Destroy for KnaMap_i32_i32 {
    #[inline(always)]
    unsafe fn destroy(this: *mut KnaMap_i32_i32) { KnaMap_i32_i32::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct KnaMap_i32_MockNodeInfo_4 {
    pub root_: *mut KnaMap_i32_MockNodeInfo_4_TreeNodeBase,
    pub pool_: *mut KnaMap_i32_MockNodeInfo_4_Pool,
    pub size_: u32,
}

impl rt::Destroy for KnaMap_i32_MockNodeInfo_4 {
    #[inline(always)]
    unsafe fn destroy(this: *mut KnaMap_i32_MockNodeInfo_4) { KnaMap_i32_MockNodeInfo_4::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct KnaMap_i32_KnaMap_i32_i32_4_4 {
    pub root_: *mut KnaMap_i32_KnaMap_i32_i32_4_4_TreeNodeBase,
    pub pool_: *mut KnaMap_i32_KnaMap_i32_i32_4_4_Pool,
    pub size_: u32,
}

impl rt::Destroy for KnaMap_i32_KnaMap_i32_i32_4_4 {
    #[inline(always)]
    unsafe fn destroy(this: *mut KnaMap_i32_KnaMap_i32_i32_4_4) { KnaMap_i32_KnaMap_i32_i32_4_4::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct KnaMap_u32_MockAvailableExpression_4 {
    pub root_: *mut KnaMap_u32_MockAvailableExpression_4_TreeNodeBase,
    pub pool_: *mut KnaMap_u32_MockAvailableExpression_4_Pool,
    pub size_: u32,
}

impl rt::Destroy for KnaMap_u32_MockAvailableExpression_4 {
    #[inline(always)]
    unsafe fn destroy(this: *mut KnaMap_u32_MockAvailableExpression_4) {
        KnaMap_u32_MockAvailableExpression_4::dtor(this)
    }
}

impl KnaMap_i32_i32_4 {
    pub const kMinKeys: usize = 4 / 2;
}

impl KnaMap_i32_i32 {
    pub const kMinKeys: usize = 8 / 2;
}

impl KnaMap_i32_MockNodeInfo_4 {
    pub const kMinKeys: usize = 4 / 2;
}

impl KnaMap_i32_KnaMap_i32_i32_4_4 {
    pub const kMinKeys: usize = 4 / 2;
}

impl KnaMap_u32_MockAvailableExpression_4 {
    pub const kMinKeys: usize = 4 / 2;
}

impl KnaMap_i32_i32_4 {
    pub const kMaxChildren: usize = 4 + 1;
}

impl KnaMap_i32_i32 {
    pub const kMaxChildren: usize = 8 + 1;
}

impl KnaMap_i32_MockNodeInfo_4 {
    pub const kMaxChildren: usize = 4 + 1;
}

impl KnaMap_i32_KnaMap_i32_i32_4_4 {
    pub const kMaxChildren: usize = 4 + 1;
}

impl KnaMap_u32_MockAvailableExpression_4 {
    pub const kMaxChildren: usize = 4 + 1;
}

impl KnaMap_i32_i32_4 {
    // With kMinKeys >= 2 (minimum internal branching factor >= 3, or 5 for
    // kMaxKeys = 8), depth 12 supports > 4 * 5^12 (> 9e8) entries, far exceeding
    // any Maglev compilation unit.
    pub const kMaxDepth: usize = 12;
}

impl KnaMap_i32_i32 {
    pub const kMaxDepth: usize = 12;
}

impl KnaMap_i32_MockNodeInfo_4 {
    pub const kMaxDepth: usize = 12;
}

impl KnaMap_i32_KnaMap_i32_i32_4_4 {
    pub const kMaxDepth: usize = 12;
}

impl KnaMap_u32_MockAvailableExpression_4 {
    pub const kMaxDepth: usize = 12;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct KnaMap_i32_i32_4_Pool {
    pub zone: *mut Zone,
    pub free_leaves: *mut KnaMap_i32_i32_4_LeafNode,
    pub free_internals: *mut KnaMap_i32_i32_4_InternalNode,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct KnaMap_i32_i32_Pool {
    pub zone: *mut Zone,
    pub free_leaves: *mut KnaMap_i32_i32_LeafNode,
    pub free_internals: *mut KnaMap_i32_i32_InternalNode,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct KnaMap_i32_MockNodeInfo_4_Pool {
    pub zone: *mut Zone,
    pub free_leaves: *mut KnaMap_i32_MockNodeInfo_4_LeafNode,
    pub free_internals: *mut KnaMap_i32_MockNodeInfo_4_InternalNode,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct KnaMap_i32_KnaMap_i32_i32_4_4_Pool {
    pub zone: *mut Zone,
    pub free_leaves: *mut KnaMap_i32_KnaMap_i32_i32_4_4_LeafNode,
    pub free_internals: *mut KnaMap_i32_KnaMap_i32_i32_4_4_InternalNode,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct KnaMap_u32_MockAvailableExpression_4_Pool {
    pub zone: *mut Zone,
    pub free_leaves: *mut KnaMap_u32_MockAvailableExpression_4_LeafNode,
    pub free_internals: *mut KnaMap_u32_MockAvailableExpression_4_InternalNode,
}

impl KnaMap_i32_i32_4_Pool {
    #[inline]
    pub unsafe fn new(z: *mut Zone) -> Self {
        Self {
            zone: z,
            free_leaves: std::ptr::null_mut::<KnaMap_i32_i32_4_LeafNode>(),
            free_internals: std::ptr::null_mut::<KnaMap_i32_i32_4_InternalNode>(),
        }
    }
}

impl KnaMap_i32_i32_Pool {
    #[inline]
    pub unsafe fn new(z: *mut Zone) -> Self {
        Self {
            zone: z,
            free_leaves: std::ptr::null_mut::<KnaMap_i32_i32_LeafNode>(),
            free_internals: std::ptr::null_mut::<KnaMap_i32_i32_InternalNode>(),
        }
    }
}

impl KnaMap_i32_MockNodeInfo_4_Pool {
    #[inline]
    pub unsafe fn new(z: *mut Zone) -> Self {
        Self {
            zone: z,
            free_leaves: std::ptr::null_mut::<KnaMap_i32_MockNodeInfo_4_LeafNode>(),
            free_internals: std::ptr::null_mut::<KnaMap_i32_MockNodeInfo_4_InternalNode>(),
        }
    }
}

impl KnaMap_i32_KnaMap_i32_i32_4_4_Pool {
    #[inline]
    pub unsafe fn new(z: *mut Zone) -> Self {
        Self {
            zone: z,
            free_leaves: std::ptr::null_mut::<KnaMap_i32_KnaMap_i32_i32_4_4_LeafNode>(),
            free_internals: std::ptr::null_mut::<KnaMap_i32_KnaMap_i32_i32_4_4_InternalNode>(),
        }
    }
}

impl KnaMap_u32_MockAvailableExpression_4_Pool {
    #[inline]
    pub unsafe fn new(z: *mut Zone) -> Self {
        Self {
            zone: z,
            free_leaves: std::ptr::null_mut::<KnaMap_u32_MockAvailableExpression_4_LeafNode>(),
            free_internals: std::ptr::null_mut::<KnaMap_u32_MockAvailableExpression_4_InternalNode>(),
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct KnaMap_i32_i32_4_const_iterator {
    pub leaf_: *const KnaMap_i32_i32_4_LeafNode,
    pub idx_: u16,
    pub depth_: u16,
    pub stack_: [KnaMap_i32_i32_4_const_iterator_StackEntry; 12],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct KnaMap_i32_i32_const_iterator {
    pub leaf_: *const KnaMap_i32_i32_LeafNode,
    pub idx_: u16,
    pub depth_: u16,
    pub stack_: [KnaMap_i32_i32_const_iterator_StackEntry; 12],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct KnaMap_i32_MockNodeInfo_4_const_iterator {
    pub leaf_: *const KnaMap_i32_MockNodeInfo_4_LeafNode,
    pub idx_: u16,
    pub depth_: u16,
    pub stack_: [KnaMap_i32_MockNodeInfo_4_const_iterator_StackEntry; 12],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct KnaMap_i32_KnaMap_i32_i32_4_4_const_iterator {
    pub leaf_: *const KnaMap_i32_KnaMap_i32_i32_4_4_LeafNode,
    pub idx_: u16,
    pub depth_: u16,
    pub stack_: [KnaMap_i32_KnaMap_i32_i32_4_4_const_iterator_StackEntry; 12],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct KnaMap_u32_MockAvailableExpression_4_const_iterator {
    pub leaf_: *const KnaMap_u32_MockAvailableExpression_4_LeafNode,
    pub idx_: u16,
    pub depth_: u16,
    pub stack_: [KnaMap_u32_MockAvailableExpression_4_const_iterator_StackEntry; 12],
}

impl KnaMap_i32_i32_4_const_iterator {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        (*this).leaf_ = std::ptr::null::<KnaMap_i32_i32_4_LeafNode>();
        (*this).idx_ = 0;
        (*this).depth_ = 0;
    }
}

impl KnaMap_i32_i32_const_iterator {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        (*this).leaf_ = std::ptr::null::<KnaMap_i32_i32_LeafNode>();
        (*this).idx_ = 0;
        (*this).depth_ = 0;
    }
}

impl KnaMap_i32_MockNodeInfo_4_const_iterator {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        (*this).leaf_ = std::ptr::null::<KnaMap_i32_MockNodeInfo_4_LeafNode>();
        (*this).idx_ = 0;
        (*this).depth_ = 0;
    }
}

impl KnaMap_i32_KnaMap_i32_i32_4_4_const_iterator {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        (*this).leaf_ = std::ptr::null::<KnaMap_i32_KnaMap_i32_i32_4_4_LeafNode>();
        (*this).idx_ = 0;
        (*this).depth_ = 0;
    }
}

impl KnaMap_u32_MockAvailableExpression_4_const_iterator {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        (*this).leaf_ = std::ptr::null::<KnaMap_u32_MockAvailableExpression_4_LeafNode>();
        (*this).idx_ = 0;
        (*this).depth_ = 0;
    }
}

impl KnaMap_i32_i32_4_const_iterator {
    #[inline]
    pub unsafe fn ctor_LeafNode_ptr(this: *mut Self, leaf: *const KnaMap_i32_i32_4_LeafNode, idx: u16) {
        (*this).leaf_ = leaf;
        (*this).idx_ = idx;
        (*this).depth_ = 0;
    }
}

impl KnaMap_i32_i32_const_iterator {
    #[inline]
    pub unsafe fn ctor_LeafNode_ptr(this: *mut Self, leaf: *const KnaMap_i32_i32_LeafNode, idx: u16) {
        (*this).leaf_ = leaf;
        (*this).idx_ = idx;
        (*this).depth_ = 0;
    }
}

impl KnaMap_i32_MockNodeInfo_4_const_iterator {
    #[inline]
    pub unsafe fn ctor_LeafNode_ptr(this: *mut Self, leaf: *const KnaMap_i32_MockNodeInfo_4_LeafNode, idx: u16) {
        (*this).leaf_ = leaf;
        (*this).idx_ = idx;
        (*this).depth_ = 0;
    }
}

impl KnaMap_i32_KnaMap_i32_i32_4_4_const_iterator {
    #[inline]
    pub unsafe fn ctor_LeafNode_ptr(this: *mut Self, leaf: *const KnaMap_i32_KnaMap_i32_i32_4_4_LeafNode, idx: u16) {
        (*this).leaf_ = leaf;
        (*this).idx_ = idx;
        (*this).depth_ = 0;
    }
}

impl KnaMap_u32_MockAvailableExpression_4_const_iterator {
    #[inline]
    pub unsafe fn ctor_LeafNode_ptr(
        this: *mut Self,
        leaf: *const KnaMap_u32_MockAvailableExpression_4_LeafNode,
        idx: u16,
    ) {
        (*this).leaf_ = leaf;
        (*this).idx_ = idx;
        (*this).depth_ = 0;
    }
}

impl KnaMap_i32_i32_4_const_iterator {
    #[inline]
    pub unsafe fn ctor_TreeNodeBase_ptr(this: *mut Self, root: *const KnaMap_i32_i32_4_TreeNodeBase) {
        (*this).leaf_ = std::ptr::null::<KnaMap_i32_i32_4_LeafNode>();
        (*this).idx_ = 0;
        (*this).depth_ = 0;
        if root.is_null() {
            return;
        }
        Self::DescendToLeftmost(this, root);
    }
}

impl KnaMap_i32_i32_const_iterator {
    #[inline]
    pub unsafe fn ctor_TreeNodeBase_ptr(this: *mut Self, root: *const KnaMap_i32_i32_TreeNodeBase) {
        (*this).leaf_ = std::ptr::null::<KnaMap_i32_i32_LeafNode>();
        (*this).idx_ = 0;
        (*this).depth_ = 0;
        if root.is_null() {
            return;
        }
        Self::DescendToLeftmost(this, root);
    }
}

impl KnaMap_i32_MockNodeInfo_4_const_iterator {
    #[inline]
    pub unsafe fn ctor_TreeNodeBase_ptr(this: *mut Self, root: *const KnaMap_i32_MockNodeInfo_4_TreeNodeBase) {
        (*this).leaf_ = std::ptr::null::<KnaMap_i32_MockNodeInfo_4_LeafNode>();
        (*this).idx_ = 0;
        (*this).depth_ = 0;
        if root.is_null() {
            return;
        }
        Self::DescendToLeftmost(this, root);
    }
}

impl KnaMap_i32_KnaMap_i32_i32_4_4_const_iterator {
    #[inline]
    pub unsafe fn ctor_TreeNodeBase_ptr(this: *mut Self, root: *const KnaMap_i32_KnaMap_i32_i32_4_4_TreeNodeBase) {
        (*this).leaf_ = std::ptr::null::<KnaMap_i32_KnaMap_i32_i32_4_4_LeafNode>();
        (*this).idx_ = 0;
        (*this).depth_ = 0;
        if root.is_null() {
            return;
        }
        Self::DescendToLeftmost(this, root);
    }
}

impl KnaMap_u32_MockAvailableExpression_4_const_iterator {
    #[inline]
    pub unsafe fn ctor_TreeNodeBase_ptr(
        this: *mut Self,
        root: *const KnaMap_u32_MockAvailableExpression_4_TreeNodeBase,
    ) {
        (*this).leaf_ = std::ptr::null::<KnaMap_u32_MockAvailableExpression_4_LeafNode>();
        (*this).idx_ = 0;
        (*this).depth_ = 0;
        if root.is_null() {
            return;
        }
        Self::DescendToLeftmost(this, root);
    }
}

impl KnaMap_i32_i32_4_const_iterator {
    #[inline]
    pub unsafe fn op_deref(this: *const Self) -> *const pair_i32_i32 {
        KnaMap_i32_i32_4_LeafNode::entries_const((*this).leaf_).offset((*this).idx_ as isize)
    }
}

impl KnaMap_i32_i32_const_iterator {
    #[inline]
    pub unsafe fn op_deref(this: *const Self) -> *const pair_i32_i32 {
        KnaMap_i32_i32_LeafNode::entries_const((*this).leaf_).offset((*this).idx_ as isize)
    }
}

impl KnaMap_i32_MockNodeInfo_4_const_iterator {
    #[inline]
    pub unsafe fn op_deref(this: *const Self) -> *const pair_i32_MockNodeInfo {
        KnaMap_i32_MockNodeInfo_4_LeafNode::entries_const((*this).leaf_).offset((*this).idx_ as isize)
    }
}

impl KnaMap_i32_KnaMap_i32_i32_4_4_const_iterator {
    #[inline]
    pub unsafe fn op_deref(this: *const Self) -> *const pair_i32_KnaMap_i32_i32_4 {
        KnaMap_i32_KnaMap_i32_i32_4_4_LeafNode::entries_const((*this).leaf_).offset((*this).idx_ as isize)
    }
}

impl KnaMap_u32_MockAvailableExpression_4_const_iterator {
    #[inline]
    pub unsafe fn op_deref(this: *const Self) -> *const pair_u32_MockAvailableExpression {
        KnaMap_u32_MockAvailableExpression_4_LeafNode::entries_const((*this).leaf_).offset((*this).idx_ as isize)
    }
}

impl KnaMap_i32_i32_4_const_iterator {
    #[inline]
    pub unsafe fn op_arrow(this: *const Self) -> *const pair_i32_i32 {
        KnaMap_i32_i32_4_LeafNode::entries_const((*this).leaf_).offset((*this).idx_ as isize)
    }
}

impl KnaMap_i32_i32_const_iterator {
    #[inline]
    pub unsafe fn op_arrow(this: *const Self) -> *const pair_i32_i32 {
        KnaMap_i32_i32_LeafNode::entries_const((*this).leaf_).offset((*this).idx_ as isize)
    }
}

impl KnaMap_i32_MockNodeInfo_4_const_iterator {
    #[inline]
    pub unsafe fn op_arrow(this: *const Self) -> *const pair_i32_MockNodeInfo {
        KnaMap_i32_MockNodeInfo_4_LeafNode::entries_const((*this).leaf_).offset((*this).idx_ as isize)
    }
}

impl KnaMap_i32_KnaMap_i32_i32_4_4_const_iterator {
    #[inline]
    pub unsafe fn op_arrow(this: *const Self) -> *const pair_i32_KnaMap_i32_i32_4 {
        KnaMap_i32_KnaMap_i32_i32_4_4_LeafNode::entries_const((*this).leaf_).offset((*this).idx_ as isize)
    }
}

impl KnaMap_u32_MockAvailableExpression_4_const_iterator {
    #[inline]
    pub unsafe fn op_arrow(this: *const Self) -> *const pair_u32_MockAvailableExpression {
        KnaMap_u32_MockAvailableExpression_4_LeafNode::entries_const((*this).leaf_).offset((*this).idx_ as isize)
    }
}

impl KnaMap_i32_i32_4_const_iterator {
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

impl KnaMap_i32_i32_const_iterator {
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

impl KnaMap_i32_MockNodeInfo_4_const_iterator {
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

impl KnaMap_i32_KnaMap_i32_i32_4_4_const_iterator {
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

impl KnaMap_u32_MockAvailableExpression_4_const_iterator {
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

impl KnaMap_i32_i32_4_const_iterator {
    #[inline]
    pub unsafe fn op_eq(this: *const Self, other: *const Self) -> bool {
        (*this).leaf_ == (*other).leaf_ && (*this).idx_ == (*other).idx_
    }
}

impl KnaMap_i32_i32_const_iterator {
    #[inline]
    pub unsafe fn op_eq(this: *const Self, other: *const Self) -> bool {
        (*this).leaf_ == (*other).leaf_ && (*this).idx_ == (*other).idx_
    }
}

impl KnaMap_i32_MockNodeInfo_4_const_iterator {
    #[inline]
    pub unsafe fn op_eq(this: *const Self, other: *const Self) -> bool {
        (*this).leaf_ == (*other).leaf_ && (*this).idx_ == (*other).idx_
    }
}

impl KnaMap_i32_KnaMap_i32_i32_4_4_const_iterator {
    #[inline]
    pub unsafe fn op_eq(this: *const Self, other: *const Self) -> bool {
        (*this).leaf_ == (*other).leaf_ && (*this).idx_ == (*other).idx_
    }
}

impl KnaMap_u32_MockAvailableExpression_4_const_iterator {
    #[inline]
    pub unsafe fn op_eq(this: *const Self, other: *const Self) -> bool {
        (*this).leaf_ == (*other).leaf_ && (*this).idx_ == (*other).idx_
    }
}

impl KnaMap_i32_i32_4_const_iterator {
    #[inline]
    pub unsafe fn op_ne(this: *const Self, other: *const Self) -> bool { !Self::op_eq(this, other) }
}

impl KnaMap_i32_i32_const_iterator {
    #[inline]
    pub unsafe fn op_ne(this: *const Self, other: *const Self) -> bool { !Self::op_eq(this, other) }
}

impl KnaMap_i32_MockNodeInfo_4_const_iterator {
    #[inline]
    pub unsafe fn op_ne(this: *const Self, other: *const Self) -> bool { !Self::op_eq(this, other) }
}

impl KnaMap_i32_KnaMap_i32_i32_4_4_const_iterator {
    #[inline]
    pub unsafe fn op_ne(this: *const Self, other: *const Self) -> bool { !Self::op_eq(this, other) }
}

impl KnaMap_u32_MockAvailableExpression_4_const_iterator {
    #[inline]
    pub unsafe fn op_ne(this: *const Self, other: *const Self) -> bool { !Self::op_eq(this, other) }
}

impl KnaMap_i32_i32_4_const_iterator {
    #[inline]
    pub unsafe fn SkipCurrentLeaf(this: *mut Self) { Self::AdvanceToNextLeaf(this); }
}

impl KnaMap_i32_i32_const_iterator {
    #[inline]
    pub unsafe fn SkipCurrentLeaf(this: *mut Self) { Self::AdvanceToNextLeaf(this); }
}

impl KnaMap_i32_MockNodeInfo_4_const_iterator {
    #[inline]
    pub unsafe fn SkipCurrentLeaf(this: *mut Self) { Self::AdvanceToNextLeaf(this); }
}

impl KnaMap_i32_KnaMap_i32_i32_4_4_const_iterator {
    #[inline]
    pub unsafe fn SkipCurrentLeaf(this: *mut Self) { Self::AdvanceToNextLeaf(this); }
}

impl KnaMap_u32_MockAvailableExpression_4_const_iterator {
    #[inline]
    pub unsafe fn SkipCurrentLeaf(this: *mut Self) { Self::AdvanceToNextLeaf(this); }
}

impl KnaMap_i32_i32_4_const_iterator {
    #[inline]
    pub unsafe fn CurrentLeaf(this: *const Self) -> *const KnaMap_i32_i32_4_LeafNode { (*this).leaf_ }
}

impl KnaMap_i32_i32_const_iterator {
    #[inline]
    pub unsafe fn CurrentLeaf(this: *const Self) -> *const KnaMap_i32_i32_LeafNode { (*this).leaf_ }
}

impl KnaMap_i32_MockNodeInfo_4_const_iterator {
    #[inline]
    pub unsafe fn CurrentLeaf(this: *const Self) -> *const KnaMap_i32_MockNodeInfo_4_LeafNode { (*this).leaf_ }
}

impl KnaMap_i32_KnaMap_i32_i32_4_4_const_iterator {
    #[inline]
    pub unsafe fn CurrentLeaf(this: *const Self) -> *const KnaMap_i32_KnaMap_i32_i32_4_4_LeafNode { (*this).leaf_ }
}

impl KnaMap_u32_MockAvailableExpression_4_const_iterator {
    #[inline]
    pub unsafe fn CurrentLeaf(this: *const Self) -> *const KnaMap_u32_MockAvailableExpression_4_LeafNode {
        (*this).leaf_
    }
}

impl KnaMap_i32_i32_4_const_iterator {
    #[inline]
    pub unsafe fn CurrentIndex(this: *const Self) -> u16 { (*this).idx_ }
}

impl KnaMap_i32_i32_const_iterator {
    #[inline]
    pub unsafe fn CurrentIndex(this: *const Self) -> u16 { (*this).idx_ }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct KnaMap_i32_i32_4_const_iterator_StackEntry {
    pub node: *const KnaMap_i32_i32_4_InternalNode,
    pub child_idx: u16,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct KnaMap_i32_i32_const_iterator_StackEntry {
    pub node: *const KnaMap_i32_i32_InternalNode,
    pub child_idx: u16,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct KnaMap_i32_MockNodeInfo_4_const_iterator_StackEntry {
    pub node: *const KnaMap_i32_MockNodeInfo_4_InternalNode,
    pub child_idx: u16,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct KnaMap_i32_KnaMap_i32_i32_4_4_const_iterator_StackEntry {
    pub node: *const KnaMap_i32_KnaMap_i32_i32_4_4_InternalNode,
    pub child_idx: u16,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct KnaMap_u32_MockAvailableExpression_4_const_iterator_StackEntry {
    pub node: *const KnaMap_u32_MockAvailableExpression_4_InternalNode,
    pub child_idx: u16,
}

impl KnaMap_i32_i32_4_const_iterator {
    #[inline]
    pub unsafe fn DescendToLeftmost(this: *mut Self, mut curr: *const KnaMap_i32_i32_4_TreeNodeBase) {
        while !(*curr).is_leaf {
            let internal = curr as *const KnaMap_i32_i32_4_InternalNode;
            *(&raw mut (*this).stack_ as *mut KnaMap_i32_i32_4_const_iterator_StackEntry).offset({
                let v_1 = (*this).depth_;
                (*this).depth_ = v_1.wrapping_add(1);
                v_1
            }
                as isize) = KnaMap_i32_i32_4_const_iterator_StackEntry { node: internal, child_idx: 0 };
            curr = (*internal).children[0];
        }
        (*this).leaf_ = curr as *const KnaMap_i32_i32_4_LeafNode;
        (*this).idx_ = 0;
    }
}

impl KnaMap_i32_i32_const_iterator {
    #[inline]
    pub unsafe fn DescendToLeftmost(this: *mut Self, mut curr: *const KnaMap_i32_i32_TreeNodeBase) {
        while !(*curr).is_leaf {
            let internal = curr as *const KnaMap_i32_i32_InternalNode;
            *(&raw mut (*this).stack_ as *mut KnaMap_i32_i32_const_iterator_StackEntry).offset({
                let v_1 = (*this).depth_;
                (*this).depth_ = v_1.wrapping_add(1);
                v_1
            }
                as isize) = KnaMap_i32_i32_const_iterator_StackEntry { node: internal, child_idx: 0 };
            curr = (*internal).children[0];
        }
        (*this).leaf_ = curr as *const KnaMap_i32_i32_LeafNode;
        (*this).idx_ = 0;
    }
}

impl KnaMap_i32_MockNodeInfo_4_const_iterator {
    #[inline]
    pub unsafe fn DescendToLeftmost(this: *mut Self, mut curr: *const KnaMap_i32_MockNodeInfo_4_TreeNodeBase) {
        while !(*curr).is_leaf {
            let internal = curr as *const KnaMap_i32_MockNodeInfo_4_InternalNode;
            *(&raw mut (*this).stack_ as *mut KnaMap_i32_MockNodeInfo_4_const_iterator_StackEntry).offset({
                let v_1 = (*this).depth_;
                (*this).depth_ = v_1.wrapping_add(1);
                v_1
            }
                as isize) = KnaMap_i32_MockNodeInfo_4_const_iterator_StackEntry { node: internal, child_idx: 0 };
            curr = (*internal).children[0];
        }
        (*this).leaf_ = curr as *const KnaMap_i32_MockNodeInfo_4_LeafNode;
        (*this).idx_ = 0;
    }
}

impl KnaMap_i32_KnaMap_i32_i32_4_4_const_iterator {
    #[inline]
    pub unsafe fn DescendToLeftmost(this: *mut Self, mut curr: *const KnaMap_i32_KnaMap_i32_i32_4_4_TreeNodeBase) {
        while !(*curr).is_leaf {
            let internal = curr as *const KnaMap_i32_KnaMap_i32_i32_4_4_InternalNode;
            *(&raw mut (*this).stack_ as *mut KnaMap_i32_KnaMap_i32_i32_4_4_const_iterator_StackEntry).offset({
                let v_1 = (*this).depth_;
                (*this).depth_ = v_1.wrapping_add(1);
                v_1
            }
                as isize) = KnaMap_i32_KnaMap_i32_i32_4_4_const_iterator_StackEntry { node: internal, child_idx: 0 };
            curr = (*internal).children[0];
        }
        (*this).leaf_ = curr as *const KnaMap_i32_KnaMap_i32_i32_4_4_LeafNode;
        (*this).idx_ = 0;
    }
}

impl KnaMap_u32_MockAvailableExpression_4_const_iterator {
    #[inline]
    pub unsafe fn DescendToLeftmost(
        this: *mut Self,
        mut curr: *const KnaMap_u32_MockAvailableExpression_4_TreeNodeBase,
    ) {
        while !(*curr).is_leaf {
            let internal = curr as *const KnaMap_u32_MockAvailableExpression_4_InternalNode;
            *(&raw mut (*this).stack_ as *mut KnaMap_u32_MockAvailableExpression_4_const_iterator_StackEntry).offset(
                {
                    let v_1 = (*this).depth_;
                    (*this).depth_ = v_1.wrapping_add(1);
                    v_1
                } as isize,
            ) = KnaMap_u32_MockAvailableExpression_4_const_iterator_StackEntry { node: internal, child_idx: 0 };
            curr = (*internal).children[0];
        }
        (*this).leaf_ = curr as *const KnaMap_u32_MockAvailableExpression_4_LeafNode;
        (*this).idx_ = 0;
    }
}

impl KnaMap_i32_i32_4_const_iterator {
    #[inline]
    pub unsafe fn AdvanceToNextLeaf(this: *mut Self) {
        while (*this).depth_ > 0 {
            let top: *mut KnaMap_i32_i32_4_const_iterator_StackEntry = (&raw mut (*this).stack_
                as *mut KnaMap_i32_i32_4_const_iterator_StackEntry)
                .offset(((*this).depth_ as i32).wrapping_sub(1) as isize);
            (*top).child_idx = (*top).child_idx.wrapping_add(1);
            if (*top).child_idx <= (*(*top).node).base.num_keys {
                Self::DescendToLeftmost(
                    this,
                    *(&raw const (*(*top).node).children as *const *mut KnaMap_i32_i32_4_TreeNodeBase)
                        .offset((*top).child_idx as isize),
                );
                return;
            }
            (*this).depth_ = (*this).depth_.wrapping_sub(1);
        }
        (*this).leaf_ = std::ptr::null::<KnaMap_i32_i32_4_LeafNode>();
        (*this).idx_ = 0;
    }
}

impl KnaMap_i32_i32_const_iterator {
    #[inline]
    pub unsafe fn AdvanceToNextLeaf(this: *mut Self) {
        while (*this).depth_ > 0 {
            let top: *mut KnaMap_i32_i32_const_iterator_StackEntry = (&raw mut (*this).stack_
                as *mut KnaMap_i32_i32_const_iterator_StackEntry)
                .offset(((*this).depth_ as i32).wrapping_sub(1) as isize);
            (*top).child_idx = (*top).child_idx.wrapping_add(1);
            if (*top).child_idx <= (*(*top).node).base.num_keys {
                Self::DescendToLeftmost(
                    this,
                    *(&raw const (*(*top).node).children as *const *mut KnaMap_i32_i32_TreeNodeBase)
                        .offset((*top).child_idx as isize),
                );
                return;
            }
            (*this).depth_ = (*this).depth_.wrapping_sub(1);
        }
        (*this).leaf_ = std::ptr::null::<KnaMap_i32_i32_LeafNode>();
        (*this).idx_ = 0;
    }
}

impl KnaMap_i32_MockNodeInfo_4_const_iterator {
    #[inline]
    pub unsafe fn AdvanceToNextLeaf(this: *mut Self) {
        while (*this).depth_ > 0 {
            let top: *mut KnaMap_i32_MockNodeInfo_4_const_iterator_StackEntry = (&raw mut (*this).stack_
                as *mut KnaMap_i32_MockNodeInfo_4_const_iterator_StackEntry)
                .offset(((*this).depth_ as i32).wrapping_sub(1) as isize);
            (*top).child_idx = (*top).child_idx.wrapping_add(1);
            if (*top).child_idx <= (*(*top).node).base.num_keys {
                Self::DescendToLeftmost(
                    this,
                    *(&raw const (*(*top).node).children as *const *mut KnaMap_i32_MockNodeInfo_4_TreeNodeBase)
                        .offset((*top).child_idx as isize),
                );
                return;
            }
            (*this).depth_ = (*this).depth_.wrapping_sub(1);
        }
        (*this).leaf_ = std::ptr::null::<KnaMap_i32_MockNodeInfo_4_LeafNode>();
        (*this).idx_ = 0;
    }
}

impl KnaMap_i32_KnaMap_i32_i32_4_4_const_iterator {
    #[inline]
    pub unsafe fn AdvanceToNextLeaf(this: *mut Self) {
        while (*this).depth_ > 0 {
            let top: *mut KnaMap_i32_KnaMap_i32_i32_4_4_const_iterator_StackEntry = (&raw mut (*this).stack_
                as *mut KnaMap_i32_KnaMap_i32_i32_4_4_const_iterator_StackEntry)
                .offset(((*this).depth_ as i32).wrapping_sub(1) as isize);
            (*top).child_idx = (*top).child_idx.wrapping_add(1);
            if (*top).child_idx <= (*(*top).node).base.num_keys {
                Self::DescendToLeftmost(
                    this,
                    *(&raw const (*(*top).node).children as *const *mut KnaMap_i32_KnaMap_i32_i32_4_4_TreeNodeBase)
                        .offset((*top).child_idx as isize),
                );
                return;
            }
            (*this).depth_ = (*this).depth_.wrapping_sub(1);
        }
        (*this).leaf_ = std::ptr::null::<KnaMap_i32_KnaMap_i32_i32_4_4_LeafNode>();
        (*this).idx_ = 0;
    }
}

impl KnaMap_u32_MockAvailableExpression_4_const_iterator {
    #[inline]
    pub unsafe fn AdvanceToNextLeaf(this: *mut Self) {
        while (*this).depth_ > 0 {
            let top: *mut KnaMap_u32_MockAvailableExpression_4_const_iterator_StackEntry = (&raw mut (*this).stack_
                as *mut KnaMap_u32_MockAvailableExpression_4_const_iterator_StackEntry)
                .offset(((*this).depth_ as i32).wrapping_sub(1) as isize);
            (*top).child_idx = (*top).child_idx.wrapping_add(1);
            if (*top).child_idx <= (*(*top).node).base.num_keys {
                Self::DescendToLeftmost(
                    this,
                    *(&raw const (*(*top).node).children
                        as *const *mut KnaMap_u32_MockAvailableExpression_4_TreeNodeBase)
                        .offset((*top).child_idx as isize),
                );
                return;
            }
            (*this).depth_ = (*this).depth_.wrapping_sub(1);
        }
        (*this).leaf_ = std::ptr::null::<KnaMap_u32_MockAvailableExpression_4_LeafNode>();
        (*this).idx_ = 0;
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct KnaMap_i32_i32_4_iterator {
    pub ptr_: *mut pair_i32_i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct KnaMap_i32_i32_iterator {
    pub ptr_: *mut pair_i32_i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct KnaMap_i32_KnaMap_i32_i32_4_4_iterator {
    pub ptr_: *mut pair_i32_KnaMap_i32_i32_4,
}

impl KnaMap_i32_i32_4_iterator {
    #[inline]
    pub unsafe fn new(ptr: *mut pair_i32_i32) -> Self { Self { ptr_: ptr } }
}

impl KnaMap_i32_i32_iterator {
    #[inline]
    pub unsafe fn new(ptr: *mut pair_i32_i32) -> Self { Self { ptr_: ptr } }
}

impl KnaMap_i32_KnaMap_i32_i32_4_4_iterator {
    #[inline]
    pub unsafe fn new(ptr: *mut pair_i32_KnaMap_i32_i32_4) -> Self { Self { ptr_: ptr } }
}

impl KnaMap_i32_i32_4_iterator {
    #[inline]
    pub unsafe fn op_arrow(self) -> *mut pair_i32_i32 { self.ptr_ }
}

impl KnaMap_i32_i32_iterator {
    #[inline]
    pub unsafe fn op_arrow(self) -> *mut pair_i32_i32 { self.ptr_ }
}

impl KnaMap_i32_KnaMap_i32_i32_4_4_iterator {
    #[inline]
    pub unsafe fn op_arrow(self) -> *mut pair_i32_KnaMap_i32_i32_4 { self.ptr_ }

    #[inline]
    pub unsafe fn op_eq(self, other: *const KnaMap_i32_KnaMap_i32_i32_4_4_const_iterator) -> bool {
        self.ptr_ as *const pair_i32_KnaMap_i32_i32_4
            == if !KnaMap_i32_KnaMap_i32_i32_4_4_const_iterator::CurrentLeaf(other).is_null() {
                KnaMap_i32_KnaMap_i32_i32_4_4_const_iterator::op_deref(other)
            } else {
                std::ptr::null::<pair_i32_KnaMap_i32_i32_4>()
            }
    }

    #[inline]
    pub unsafe fn op_ne(self, other: *const KnaMap_i32_KnaMap_i32_i32_4_4_const_iterator) -> bool { !self.op_eq(other) }
}

impl KnaMap_i32_i32_4 {
    #[inline]
    pub unsafe fn new(pool: *mut KnaMap_i32_i32_4_Pool) -> Self {
        Self { root_: std::ptr::null_mut::<KnaMap_i32_i32_4_TreeNodeBase>(), pool_: pool, size_: 0 }
    }
}

impl KnaMap_i32_i32 {
    #[inline]
    pub unsafe fn new(pool: *mut KnaMap_i32_i32_Pool) -> Self {
        Self { root_: std::ptr::null_mut::<KnaMap_i32_i32_TreeNodeBase>(), pool_: pool, size_: 0 }
    }
}

impl KnaMap_i32_MockNodeInfo_4 {
    #[inline]
    pub unsafe fn new(pool: *mut KnaMap_i32_MockNodeInfo_4_Pool) -> Self {
        Self { root_: std::ptr::null_mut::<KnaMap_i32_MockNodeInfo_4_TreeNodeBase>(), pool_: pool, size_: 0 }
    }
}

impl KnaMap_i32_KnaMap_i32_i32_4_4 {
    #[inline]
    pub unsafe fn new(pool: *mut KnaMap_i32_KnaMap_i32_i32_4_4_Pool) -> Self {
        Self { root_: std::ptr::null_mut::<KnaMap_i32_KnaMap_i32_i32_4_4_TreeNodeBase>(), pool_: pool, size_: 0 }
    }
}

impl KnaMap_u32_MockAvailableExpression_4 {
    #[inline]
    pub unsafe fn new(pool: *mut KnaMap_u32_MockAvailableExpression_4_Pool) -> Self {
        Self { root_: std::ptr::null_mut::<KnaMap_u32_MockAvailableExpression_4_TreeNodeBase>(), pool_: pool, size_: 0 }
    }
}

impl KnaMap_i32_i32_4 {
    #[inline]
    pub unsafe fn maglev_new_KnaMap_i32_i32_4_ref_c6b68(other: *const Self) -> Self {
        let this = Self { root_: (*other).root_, pool_: (*other).pool_, size_: (*other).size_ };
        Self::AddRef(this.root_);
        this
    }
}

impl KnaMap_i32_MockNodeInfo_4 {
    #[inline]
    pub unsafe fn new_KnaMap_i32_MockNodeInfo_4_ref(other: *const Self) -> Self {
        let this = Self { root_: (*other).root_, pool_: (*other).pool_, size_: (*other).size_ };
        Self::AddRef(this.root_);
        this
    }
}

impl KnaMap_i32_KnaMap_i32_i32_4_4 {
    #[inline]
    pub unsafe fn new_KnaMap_i32_KnaMap_i32_i32_4_4_ref(other: *const Self) -> Self {
        let this = Self { root_: (*other).root_, pool_: (*other).pool_, size_: (*other).size_ };
        Self::AddRef(this.root_);
        this
    }
}

impl KnaMap_u32_MockAvailableExpression_4 {
    #[inline]
    pub unsafe fn new_KnaMap_u32_MockAvailableExpression_4_ref(other: *const Self) -> Self {
        let this = Self { root_: (*other).root_, pool_: (*other).pool_, size_: (*other).size_ };
        Self::AddRef(this.root_);
        this
    }
}

impl KnaMap_i32_i32_4 {
    #[inline]
    pub unsafe fn maglev_new_KnaMap_i32_i32_4_ref_b6bab(other: *mut Self) -> Self {
        let this = Self { root_: (*other).root_, pool_: (*other).pool_, size_: (*other).size_ };
        (*other).root_ = std::ptr::null_mut::<KnaMap_i32_i32_4_TreeNodeBase>();
        (*other).size_ = 0;
        this
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::Release(this, (*this).root_); }
}

impl KnaMap_i32_i32 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::Release(this, (*this).root_); }
}

impl KnaMap_i32_MockNodeInfo_4 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::Release(this, (*this).root_); }
}

impl KnaMap_i32_KnaMap_i32_i32_4_4 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::Release(this, (*this).root_); }
}

impl KnaMap_u32_MockAvailableExpression_4 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::Release(this, (*this).root_); }
}

impl KnaMap_i32_i32_4 {
    #[inline]
    pub unsafe fn maglev_op_assign_KnaMap_i32_i32_4_ref_94d18(this: *mut Self, other: *const Self) -> *mut Self {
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

impl KnaMap_i32_i32 {
    #[inline]
    pub unsafe fn maglev_op_assign_KnaMap_i32_i32_ref_8c076(this: *mut Self, other: *const Self) -> *mut Self {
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

impl KnaMap_i32_i32_4 {
    #[inline]
    pub unsafe fn maglev_op_assign_KnaMap_i32_i32_4_ref_76c24(this: *mut Self, other: *mut Self) -> *mut Self {
        if this != other {
            Self::Release(this, (*this).root_);
            (*this).root_ = (*other).root_;
            (*this).pool_ = (*other).pool_;
            (*this).size_ = (*other).size_;
            (*other).root_ = std::ptr::null_mut::<KnaMap_i32_i32_4_TreeNodeBase>();
            (*other).size_ = 0;
        }
        this
    }
}

impl KnaMap_i32_i32 {
    #[inline]
    pub unsafe fn maglev_op_assign_KnaMap_i32_i32_ref_c31a9(this: *mut Self, other: *mut Self) -> *mut Self {
        if this != other {
            Self::Release(this, (*this).root_);
            (*this).root_ = (*other).root_;
            (*this).pool_ = (*other).pool_;
            (*this).size_ = (*other).size_;
            (*other).root_ = std::ptr::null_mut::<KnaMap_i32_i32_TreeNodeBase>();
            (*other).size_ = 0;
        }
        this
    }
}

impl KnaMap_i32_i32_4 {
    #[inline]
    pub unsafe fn empty(this: *const Self) -> bool { (*this).size_ == 0 }
}

impl KnaMap_i32_i32 {
    #[inline]
    pub unsafe fn empty(this: *const Self) -> bool { (*this).size_ == 0 }
}

impl KnaMap_i32_i32_4 {
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { (*this).size_ as usize }
}

impl KnaMap_i32_i32 {
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { (*this).size_ as usize }
}

impl KnaMap_i32_MockNodeInfo_4 {
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { (*this).size_ as usize }
}

impl KnaMap_u32_MockAvailableExpression_4 {
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { (*this).size_ as usize }
}

impl KnaMap_i32_i32_4 {
    #[inline]
    pub unsafe fn clear(this: *mut Self) {
        Self::Release(this, (*this).root_);
        (*this).root_ = std::ptr::null_mut::<KnaMap_i32_i32_4_TreeNodeBase>();
        (*this).size_ = 0;
    }
}

impl KnaMap_i32_i32 {
    #[inline]
    pub unsafe fn clear(this: *mut Self) {
        Self::Release(this, (*this).root_);
        (*this).root_ = std::ptr::null_mut::<KnaMap_i32_i32_TreeNodeBase>();
        (*this).size_ = 0;
    }
}

impl KnaMap_i32_MockNodeInfo_4 {
    #[inline]
    pub unsafe fn clear(this: *mut Self) {
        Self::Release(this, (*this).root_);
        (*this).root_ = std::ptr::null_mut::<KnaMap_i32_MockNodeInfo_4_TreeNodeBase>();
        (*this).size_ = 0;
    }
}

impl KnaMap_i32_KnaMap_i32_i32_4_4 {
    #[inline]
    pub unsafe fn clear(this: *mut Self) {
        Self::Release(this, (*this).root_);
        (*this).root_ = std::ptr::null_mut::<KnaMap_i32_KnaMap_i32_i32_4_4_TreeNodeBase>();
        (*this).size_ = 0;
    }
}

impl KnaMap_u32_MockAvailableExpression_4 {
    #[inline]
    pub unsafe fn clear(this: *mut Self) {
        Self::Release(this, (*this).root_);
        (*this).root_ = std::ptr::null_mut::<KnaMap_u32_MockAvailableExpression_4_TreeNodeBase>();
        (*this).size_ = 0;
    }
}

impl KnaMap_i32_i32_4 {
    #[inline]
    pub unsafe fn begin(this: *const Self) -> KnaMap_i32_i32_4_const_iterator {
        rt::local!(v_1, KnaMap_i32_i32_4_const_iterator);
        KnaMap_i32_i32_4_const_iterator::ctor_TreeNodeBase_ptr(v_1, (*this).root_);
        *v_1
    }
}

impl KnaMap_i32_i32 {
    #[inline]
    pub unsafe fn begin(this: *const Self) -> KnaMap_i32_i32_const_iterator {
        rt::local!(v_1, KnaMap_i32_i32_const_iterator);
        KnaMap_i32_i32_const_iterator::ctor_TreeNodeBase_ptr(v_1, (*this).root_);
        *v_1
    }
}

impl KnaMap_i32_MockNodeInfo_4 {
    #[inline]
    pub unsafe fn begin(this: *const Self) -> KnaMap_i32_MockNodeInfo_4_const_iterator {
        rt::local!(v_1, KnaMap_i32_MockNodeInfo_4_const_iterator);
        KnaMap_i32_MockNodeInfo_4_const_iterator::ctor_TreeNodeBase_ptr(v_1, (*this).root_);
        *v_1
    }
}

impl KnaMap_i32_KnaMap_i32_i32_4_4 {
    #[inline]
    pub unsafe fn begin(this: *const Self) -> KnaMap_i32_KnaMap_i32_i32_4_4_const_iterator {
        rt::local!(v_1, KnaMap_i32_KnaMap_i32_i32_4_4_const_iterator);
        KnaMap_i32_KnaMap_i32_i32_4_4_const_iterator::ctor_TreeNodeBase_ptr(v_1, (*this).root_);
        *v_1
    }
}

impl KnaMap_u32_MockAvailableExpression_4 {
    #[inline]
    pub unsafe fn begin(this: *const Self) -> KnaMap_u32_MockAvailableExpression_4_const_iterator {
        rt::local!(v_1, KnaMap_u32_MockAvailableExpression_4_const_iterator);
        KnaMap_u32_MockAvailableExpression_4_const_iterator::ctor_TreeNodeBase_ptr(v_1, (*this).root_);
        *v_1
    }
}

impl KnaMap_i32_i32_4 {
    #[inline]
    pub unsafe fn end(this: *const Self) -> KnaMap_i32_i32_4_const_iterator {
        rt::local!(v_1, KnaMap_i32_i32_4_const_iterator);
        KnaMap_i32_i32_4_const_iterator::ctor(v_1);
        *v_1
    }
}

impl KnaMap_i32_i32 {
    #[inline]
    pub unsafe fn end(this: *const Self) -> KnaMap_i32_i32_const_iterator {
        rt::local!(v_1, KnaMap_i32_i32_const_iterator);
        KnaMap_i32_i32_const_iterator::ctor(v_1);
        *v_1
    }
}

impl KnaMap_i32_MockNodeInfo_4 {
    #[inline]
    pub unsafe fn end(this: *const Self) -> KnaMap_i32_MockNodeInfo_4_const_iterator {
        rt::local!(v_1, KnaMap_i32_MockNodeInfo_4_const_iterator);
        KnaMap_i32_MockNodeInfo_4_const_iterator::ctor(v_1);
        *v_1
    }
}

impl KnaMap_i32_KnaMap_i32_i32_4_4 {
    #[inline]
    pub unsafe fn end(this: *const Self) -> KnaMap_i32_KnaMap_i32_i32_4_4_const_iterator {
        rt::local!(v_1, KnaMap_i32_KnaMap_i32_i32_4_4_const_iterator);
        KnaMap_i32_KnaMap_i32_i32_4_4_const_iterator::ctor(v_1);
        *v_1
    }
}

impl KnaMap_u32_MockAvailableExpression_4 {
    #[inline]
    pub unsafe fn end(this: *const Self) -> KnaMap_u32_MockAvailableExpression_4_const_iterator {
        rt::local!(v_1, KnaMap_u32_MockAvailableExpression_4_const_iterator);
        KnaMap_u32_MockAvailableExpression_4_const_iterator::ctor(v_1);
        *v_1
    }
}

impl KnaMap_i32_i32_4 {
    #[inline]
    pub unsafe fn find(this: *const Self, k: *const i32) -> KnaMap_i32_i32_4_const_iterator {
        Self::FindConstIterator(this, k)
    }
}

impl KnaMap_i32_i32 {
    #[inline]
    pub unsafe fn find(this: *const Self, k: *const i32) -> KnaMap_i32_i32_const_iterator {
        Self::FindConstIterator(this, k)
    }
}

impl KnaMap_i32_KnaMap_i32_i32_4_4 {
    #[inline]
    pub unsafe fn find_const(this: *const Self, k: *const i32) -> KnaMap_i32_KnaMap_i32_i32_4_4_const_iterator {
        Self::FindConstIterator(this, k)
    }

    #[inline]
    pub unsafe fn find(this: *mut Self, k: *const i32) -> KnaMap_i32_KnaMap_i32_i32_4_4_iterator {
        KnaMap_i32_KnaMap_i32_i32_4_4_iterator::new(Self::FindMutableEntry(this, k))
    }
}

impl KnaMap_i32_i32_4 {
    #[inline]
    pub unsafe fn contains(this: *const Self, k: *const i32) -> bool { !Self::FindEntry(this, k).is_null() }
}

impl KnaMap_i32_i32 {
    #[inline]
    pub unsafe fn contains(this: *const Self, k: *const i32) -> bool { !Self::FindEntry(this, k).is_null() }
}

impl KnaMap_i32_MockNodeInfo_4 {
    #[inline]
    pub unsafe fn contains(this: *const Self, k: *const i32) -> bool { !Self::FindEntry(this, k).is_null() }
}

impl KnaMap_i32_KnaMap_i32_i32_4_4 {
    #[inline]
    pub unsafe fn contains(this: *const Self, k: *const i32) -> bool { !Self::FindEntry(this, k).is_null() }
}

impl KnaMap_u32_MockAvailableExpression_4 {
    #[inline]
    pub unsafe fn contains(this: *const Self, k: *const u32) -> bool { !Self::FindEntry(this, k).is_null() }
}

impl KnaMap_i32_i32_4 {
    #[inline]
    pub unsafe fn op_index(this: *mut Self, k: *const i32) -> *mut i32 {
        &raw mut (*Self::InsertImpl(this, k).first).second
    }
}

impl KnaMap_i32_i32 {
    #[inline]
    pub unsafe fn op_index(this: *mut Self, k: *const i32) -> *mut i32 {
        &raw mut (*Self::InsertImpl(this, k).first).second
    }
}

impl KnaMap_i32_MockNodeInfo_4 {
    #[inline]
    pub unsafe fn op_index(this: *mut Self, k: *const i32) -> *mut MockNodeInfo {
        &raw mut (*Self::InsertImpl(this, k).first).second
    }
}

impl KnaMap_u32_MockAvailableExpression_4 {
    #[inline]
    pub unsafe fn op_index(this: *mut Self, k: *const u32) -> *mut MockAvailableExpression {
        &raw mut (*Self::InsertImpl(this, k).first).second
    }
}

impl KnaMap_i32_i32_4 {
    #[inline]
    pub unsafe fn maglev_try_emplace_i32_ref_i32_ref_i32_ref_279_ad7f4(
        this: *mut Self,
        k: *const i32,
        args: *const i32,
    ) -> __Cr_pair_iterator_bool_78ce5 {
        let mut parts = Self::maglev_InsertImpl_i32_ref_i32_ref_i32_ref_1098_07b37(this, k, args);
        let ptr: *mut *mut pair_i32_i32 = get_0_pair_i32_i32_ptr_bool(&raw mut parts);
        let inserted: *mut bool = get_1_pair_i32_i32_ptr_bool(&raw mut parts);
        __Cr_pair_iterator_bool_78ce5::new_iterator_bool_ref_0(KnaMap_i32_i32_4_iterator::new(*ptr), *inserted)
    }

    #[inline]
    pub unsafe fn maglev_try_emplace_i32_ref_i32_ref_i32_ref_279_ec2e0(
        this: *mut Self,
        k: *const i32,
        args: *mut i32,
    ) -> __Cr_pair_iterator_bool_78ce5 {
        let mut parts = Self::maglev_InsertImpl_i32_ref_i32_ref_i32_ref_1098_bb061(this, k, args);
        let ptr: *mut *mut pair_i32_i32 = get_0_pair_i32_i32_ptr_bool(&raw mut parts);
        let inserted: *mut bool = get_1_pair_i32_i32_ptr_bool(&raw mut parts);
        __Cr_pair_iterator_bool_78ce5::new_iterator_bool_ref_0(KnaMap_i32_i32_4_iterator::new(*ptr), *inserted)
    }

    #[inline]
    pub unsafe fn try_emplace_i32(this: *mut Self, k: *const i32, args: *mut i32) -> __Cr_pair_iterator_bool_78ce5 {
        let mut parts = Self::InsertImpl_i32(this, k, args);
        let ptr: *mut *mut pair_i32_i32 = get_0_pair_i32_i32_ptr_bool(&raw mut parts);
        let inserted: *mut bool = get_1_pair_i32_i32_ptr_bool(&raw mut parts);
        __Cr_pair_iterator_bool_78ce5::new_iterator_bool_ref_0(KnaMap_i32_i32_4_iterator::new(*ptr), *inserted)
    }
}

impl KnaMap_i32_i32 {
    #[inline]
    pub unsafe fn maglev_try_emplace_i32_ref_i32_ref_i32_ref_279_42fa5(
        this: *mut Self,
        k: *const i32,
        args: *const i32,
    ) -> __Cr_pair_iterator_bool_c36cb {
        let mut parts = Self::maglev_InsertImpl_i32_ref_i32_ref_i32_ref_1098_6b6a9(this, k, args);
        let ptr: *mut *mut pair_i32_i32 = get_0_pair_i32_i32_ptr_bool(&raw mut parts);
        let inserted: *mut bool = get_1_pair_i32_i32_ptr_bool(&raw mut parts);
        __Cr_pair_iterator_bool_c36cb::new_iterator_bool_ref_0(KnaMap_i32_i32_iterator::new(*ptr), *inserted)
    }

    #[inline]
    pub unsafe fn maglev_try_emplace_i32_ref_i32_ref_i32_ref_279_9fafe(
        this: *mut Self,
        k: *const i32,
        args: *mut i32,
    ) -> __Cr_pair_iterator_bool_c36cb {
        let mut parts = Self::maglev_InsertImpl_i32_ref_i32_ref_i32_ref_1098_c7f32(this, k, args);
        let ptr: *mut *mut pair_i32_i32 = get_0_pair_i32_i32_ptr_bool(&raw mut parts);
        let inserted: *mut bool = get_1_pair_i32_i32_ptr_bool(&raw mut parts);
        __Cr_pair_iterator_bool_c36cb::new_iterator_bool_ref_0(KnaMap_i32_i32_iterator::new(*ptr), *inserted)
    }

    #[inline]
    pub unsafe fn try_emplace_i32(this: *mut Self, k: *const i32, args: *mut i32) -> __Cr_pair_iterator_bool_c36cb {
        let mut parts = Self::InsertImpl_i32(this, k, args);
        let ptr: *mut *mut pair_i32_i32 = get_0_pair_i32_i32_ptr_bool(&raw mut parts);
        let inserted: *mut bool = get_1_pair_i32_i32_ptr_bool(&raw mut parts);
        __Cr_pair_iterator_bool_c36cb::new_iterator_bool_ref_0(KnaMap_i32_i32_iterator::new(*ptr), *inserted)
    }
}

impl KnaMap_i32_KnaMap_i32_i32_4_4 {
    #[inline]
    pub unsafe fn try_emplace_Pool_ptr(
        this: *mut Self,
        k: *const i32,
        args: *mut *mut KnaMap_i32_i32_4_Pool,
    ) -> __Cr_pair_iterator_bool_8690a {
        let mut parts = Self::InsertImpl_Pool_ptr(this, k, args);
        let ptr: *mut *mut pair_i32_KnaMap_i32_i32_4 = get_0_1746(&raw mut parts);
        let inserted: *mut bool = get_1_562e(&raw mut parts);
        __Cr_pair_iterator_bool_8690a::new_iterator_bool_ref_0(
            KnaMap_i32_KnaMap_i32_i32_4_4_iterator::new(*ptr),
            *inserted,
        )
    }
}

impl KnaMap_i32_i32_4 {
    #[inline]
    pub unsafe fn erase(this: *mut Self, k: *const i32) -> usize {
        if (*this).root_.is_null() {
            return 0;
        }
        rt::local!(path, [KnaMap_i32_i32_4_PathEntry; 12]);
        let mut depth: usize = 0;
        let mut curr = (*this).root_;
        while !(*curr).is_leaf {
            let internal = curr as *mut KnaMap_i32_i32_4_InternalNode;
            let idx = Self::FindChildIndex(internal, k);
            *(path as *mut KnaMap_i32_i32_4_PathEntry).add(depth) =
                KnaMap_i32_i32_4_PathEntry { parent: internal, child_idx: idx as u16 };
            depth = depth.wrapping_add(1);
            curr = *(&raw mut (*internal).children as *mut *mut KnaMap_i32_i32_4_TreeNodeBase).add(idx);
        }
        let mut leaf = curr as *mut KnaMap_i32_i32_4_LeafNode;
        let pos = Self::LowerBound(leaf, k);
        if pos == (*leaf).base.num_keys as usize || *KnaMap_i32_i32_4_LeafNode::key(leaf, pos) != *k {
            return 0;
        }
        if depth == 0 || (*leaf).base.num_keys as usize > Self::kMinKeys {
            if depth == 0 && (*leaf).base.num_keys == 1 {
                Self::Release(this, (*this).root_);
                (*this).root_ = std::ptr::null_mut::<KnaMap_i32_i32_4_TreeNodeBase>();
                (*this).size_ = 0;
                return 1;
            }
            leaf = Self::UnsharePathToLeaf(this, path as *mut KnaMap_i32_i32_4_PathEntry, depth, leaf);
            let entries = KnaMap_i32_i32_4_LeafNode::entries(leaf);
            let count = (*leaf).base.num_keys as usize;
            let mut i = pos;
            while i.wrapping_add(1) < count {
                pair_i32_i32::__Cr_op_assign_pair_i32_i32_ref_3dc85(entries.add(i), entries.add(i.wrapping_add(1)));
                i = i.wrapping_add(1);
            }
            (*leaf).base.num_keys = count.wrapping_sub(1) as u16;
            (*this).size_ = (*this).size_.wrapping_sub(1);
            return 1;
        }
        Self::maglev_EraseIf_Lambda_Lambda_ref_382_0c7a5(this, &mut KnaMap_i32_i32_4_erase_Lambda { k })
    }
}

impl KnaMap_i32_i32 {
    #[inline]
    pub unsafe fn erase(this: *mut Self, k: *const i32) -> usize {
        if (*this).root_.is_null() {
            return 0;
        }
        rt::local!(path, [KnaMap_i32_i32_PathEntry; 12]);
        let mut depth: usize = 0;
        let mut curr = (*this).root_;
        while !(*curr).is_leaf {
            let internal = curr as *mut KnaMap_i32_i32_InternalNode;
            let idx = Self::FindChildIndex(internal, k);
            *(path as *mut KnaMap_i32_i32_PathEntry).add(depth) =
                KnaMap_i32_i32_PathEntry { parent: internal, child_idx: idx as u16 };
            depth = depth.wrapping_add(1);
            curr = *(&raw mut (*internal).children as *mut *mut KnaMap_i32_i32_TreeNodeBase).add(idx);
        }
        let mut leaf = curr as *mut KnaMap_i32_i32_LeafNode;
        let pos = Self::LowerBound(leaf, k);
        if pos == (*leaf).base.num_keys as usize || *KnaMap_i32_i32_LeafNode::key(leaf, pos) != *k {
            return 0;
        }
        if depth == 0 || (*leaf).base.num_keys as usize > Self::kMinKeys {
            if depth == 0 && (*leaf).base.num_keys == 1 {
                Self::Release(this, (*this).root_);
                (*this).root_ = std::ptr::null_mut::<KnaMap_i32_i32_TreeNodeBase>();
                (*this).size_ = 0;
                return 1;
            }
            leaf = Self::UnsharePathToLeaf(this, path as *mut KnaMap_i32_i32_PathEntry, depth, leaf);
            let entries = KnaMap_i32_i32_LeafNode::entries(leaf);
            let count = (*leaf).base.num_keys as usize;
            let mut i = pos;
            while i.wrapping_add(1) < count {
                pair_i32_i32::__Cr_op_assign_pair_i32_i32_ref_3dc85(entries.add(i), entries.add(i.wrapping_add(1)));
                i = i.wrapping_add(1);
            }
            (*leaf).base.num_keys = count.wrapping_sub(1) as u16;
            (*this).size_ = (*this).size_.wrapping_sub(1);
            return 1;
        }
        Self::maglev_EraseIf_Lambda_Lambda_ref_382_eef0a(this, &mut KnaMap_i32_i32_erase_Lambda { k })
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct KnaMap_i32_i32_erase_Lambda {
    pub k: *const i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct KnaMap_i32_i32_4_erase_Lambda {
    pub k: *const i32,
}

impl KnaMap_i32_i32_4_erase_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, key: i32, p2: *const i32) -> bool { key == *(*this).k }
}

impl KnaMap_i32_i32_erase_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, key: i32, p2: *const i32) -> bool { key == *(*this).k }
}

impl KnaMap_i32_i32_4 {
    // Visits all entries in ascending key order, allowing `fn(const Key&,
    // Value&)` to mutate `Value&` in place without changing keys or erasing
    // entries. Unshares only leaves where `fn` actually modifies `val`.
    #[inline]
    pub unsafe fn maglev_MutateValues_Lambda_Lambda_ref_340_32c83(
        this: *mut Self,
        fn_: *mut KnaMapTest_RunRandomizedDifferentialAgainstStdMap_KnaMap_i32_i32_4_Lambda_221,
    ) {
        if (*this).root_.is_null() {
            return;
        }
        rt::local!(path, [KnaMap_i32_i32_4_PathEntry; 12]);
        Self::maglev_MutateValuesRec_Lambda_TreeNodeBase_ptr_PathEntry_ptr_usize_bool_Lambd_20c3e(
            this,
            (*this).root_,
            path as *mut KnaMap_i32_i32_4_PathEntry,
            0,
            true,
            fn_,
        );
    }

    #[inline]
    pub unsafe fn maglev_MutateValues_Lambda_Lambda_ref_340_3ad3c(
        this: *mut Self,
        fn_: *mut KnaMapTest_CopyOnWriteAndPoolFreelistReuse_Test_TestBody_Lambda_343,
    ) {
        if (*this).root_.is_null() {
            return;
        }
        rt::local!(path, [KnaMap_i32_i32_4_PathEntry; 12]);
        Self::maglev_MutateValuesRec_Lambda_TreeNodeBase_ptr_PathEntry_ptr_usize_bool_Lambd_44e85(
            this,
            (*this).root_,
            path as *mut KnaMap_i32_i32_4_PathEntry,
            0,
            true,
            fn_,
        );
    }
}

impl KnaMap_i32_i32 {
    #[inline]
    pub unsafe fn MutateValues_Lambda(
        this: *mut Self,
        fn_: *mut KnaMapTest_RunRandomizedDifferentialAgainstStdMap_KnaMap_i32_i32_Lambda_221,
    ) {
        if (*this).root_.is_null() {
            return;
        }
        rt::local!(path, [KnaMap_i32_i32_PathEntry; 12]);
        Self::MutateValuesRec_Lambda(this, (*this).root_, path as *mut KnaMap_i32_i32_PathEntry, 0, true, fn_);
    }
}

impl KnaMap_i32_i32_4 {
    // Rebuilds the map by applying `remap_key(const Key&)` to each key. If
    // multiple keys map to the same normalized key, `combine(Value& dst, const
    // Value& src)` merges subsequent colliding values into the first inserted
    // value (visited in ascending original-key order).
    #[inline]
    pub unsafe fn RemapKeys_Lambda_ref_Lambda_ref(
        this: *mut Self,
        remap_key: *mut KnaMapTest_RunRandomizedDifferentialAgainstStdMap_KnaMap_i32_i32_4_Lambda_230,
        combine: *mut KnaMapTest_RunRandomizedDifferentialAgainstStdMap_KnaMap_i32_i32_4_Lambda_231,
    ) {
        if (*this).root_.is_null() {
            return;
        }
        let mut any_changed: bool = false;
        let range_1: *mut Self = this;
        let mut begin_1 = Self::begin(range_1);
        let end_1 = Self::end(range_1);
        while KnaMap_i32_i32_4_const_iterator::op_ne(&raw const begin_1, &raw const end_1) {
            let parts: *const pair_i32_i32 = KnaMap_i32_i32_4_const_iterator::op_deref(&raw const begin_1);
            let k: *const i32 = get_0_i32_i32(parts);
            let v: *const i32 = get_1_i32_i32(parts);
            if KnaMapTest_RunRandomizedDifferentialAgainstStdMap_KnaMap_i32_i32_4_Lambda_230::call(remap_key, *k) != *k
            {
                any_changed = true;
                break;
            }
            KnaMap_i32_i32_4_const_iterator::op_inc(&raw mut begin_1);
        }
        if !any_changed {
            return;
        }
        let mut remapped = Self::new((*this).pool_);
        let _remapped = rt::guard(&raw mut remapped);
        let range_2: *mut Self = this;
        let mut begin_2 = Self::begin(range_2);
        let end_2 = Self::end(range_2);
        while KnaMap_i32_i32_4_const_iterator::op_ne(&raw const begin_2, &raw const end_2) {
            let parts_2: *const pair_i32_i32 = KnaMap_i32_i32_4_const_iterator::op_deref(&raw const begin_2);
            let k: *const i32 = get_0_i32_i32(parts_2);
            let v: *const i32 = get_1_i32_i32(parts_2);
            let mut parts_3 = Self::maglev_try_emplace_i32_ref_i32_ref_i32_ref_279_ad7f4(
                &raw mut remapped,
                &KnaMapTest_RunRandomizedDifferentialAgainstStdMap_KnaMap_i32_i32_4_Lambda_230::call(remap_key, *k),
                v,
            );
            let it: *mut KnaMap_i32_i32_4_iterator =
                __Cr_get_0_iterator_bool_pair_iterator_bool_ref_610_48e62(&raw mut parts_3);
            let inserted: *mut bool = __Cr_get_1_iterator_bool_pair_iterator_bool_ref_610_354eb(&raw mut parts_3);
            if !*inserted {
                KnaMapTest_RunRandomizedDifferentialAgainstStdMap_KnaMap_i32_i32_4_Lambda_231::call(
                    combine,
                    &raw mut (*(*it).op_arrow()).second,
                    *v,
                );
            }
            KnaMap_i32_i32_4_const_iterator::op_inc(&raw mut begin_2);
        }
        Self::maglev_op_assign_KnaMap_i32_i32_4_ref_76c24(this, &raw mut remapped);
    }
}

impl KnaMap_i32_i32 {
    #[inline]
    pub unsafe fn RemapKeys_Lambda_ref_Lambda_ref(
        this: *mut Self,
        remap_key: *mut KnaMapTest_RunRandomizedDifferentialAgainstStdMap_KnaMap_i32_i32_Lambda_230,
        combine: *mut KnaMapTest_RunRandomizedDifferentialAgainstStdMap_KnaMap_i32_i32_Lambda_231,
    ) {
        if (*this).root_.is_null() {
            return;
        }
        let mut any_changed: bool = false;
        let range_1: *mut Self = this;
        let mut begin_1 = Self::begin(range_1);
        let end_1 = Self::end(range_1);
        while KnaMap_i32_i32_const_iterator::op_ne(&raw const begin_1, &raw const end_1) {
            let parts: *const pair_i32_i32 = KnaMap_i32_i32_const_iterator::op_deref(&raw const begin_1);
            let k: *const i32 = get_0_i32_i32(parts);
            let v: *const i32 = get_1_i32_i32(parts);
            if KnaMapTest_RunRandomizedDifferentialAgainstStdMap_KnaMap_i32_i32_Lambda_230::call(remap_key, *k) != *k {
                any_changed = true;
                break;
            }
            KnaMap_i32_i32_const_iterator::op_inc(&raw mut begin_1);
        }
        if !any_changed {
            return;
        }
        let mut remapped = Self::new((*this).pool_);
        let _remapped = rt::guard(&raw mut remapped);
        let range_2: *mut Self = this;
        let mut begin_2 = Self::begin(range_2);
        let end_2 = Self::end(range_2);
        while KnaMap_i32_i32_const_iterator::op_ne(&raw const begin_2, &raw const end_2) {
            let parts_2: *const pair_i32_i32 = KnaMap_i32_i32_const_iterator::op_deref(&raw const begin_2);
            let k: *const i32 = get_0_i32_i32(parts_2);
            let v: *const i32 = get_1_i32_i32(parts_2);
            let mut parts_3 = Self::maglev_try_emplace_i32_ref_i32_ref_i32_ref_279_42fa5(
                &raw mut remapped,
                &KnaMapTest_RunRandomizedDifferentialAgainstStdMap_KnaMap_i32_i32_Lambda_230::call(remap_key, *k),
                v,
            );
            let it: *mut KnaMap_i32_i32_iterator =
                __Cr_get_0_iterator_bool_pair_iterator_bool_ref_610_61a0e(&raw mut parts_3);
            let inserted: *mut bool = __Cr_get_1_iterator_bool_pair_iterator_bool_ref_610_0b9f4(&raw mut parts_3);
            if !*inserted {
                KnaMapTest_RunRandomizedDifferentialAgainstStdMap_KnaMap_i32_i32_Lambda_231::call(
                    combine,
                    &raw mut (*(*it).op_arrow()).second,
                    *v,
                );
            }
            KnaMap_i32_i32_const_iterator::op_inc(&raw mut begin_2);
        }
        Self::maglev_op_assign_KnaMap_i32_i32_ref_c31a9(this, &raw mut remapped);
    }
}

impl KnaMap_i32_i32_4 {
    // Visits entries in ascending key order, erasing those for which
    // `pred(const Key&, Value&)` returns true. `pred` may mutate `Value&` in
    // place for surviving entries. Preserves shared leaves when no entry in a
    // leaf is erased or modified.
    #[inline]
    pub unsafe fn maglev_EraseIf_Lambda_Lambda_ref_382_0c7a5(
        this: *mut Self,
        pred: *mut KnaMap_i32_i32_4_erase_Lambda,
    ) -> usize {
        if (*this).root_.is_null() {
            return 0;
        }
        let process_leaf = maglev_KnaMap_i32_i32_4_EraseIf_Lambda_Lambda_385_956d0 { pred };
        if (*(*this).root_).is_leaf {
            let mut leaf = (*this).root_ as *mut KnaMap_i32_i32_4_LeafNode;
            let old_count = (*leaf).base.num_keys as usize;
            let write_idx = maglev_KnaMap_i32_i32_4_EraseIf_Lambda_Lambda_385_956d0::maglev_call_Lambda_LeafNode_ptr_ref_bool_Lambda_ref_const_385_bd6a8(&raw const process_leaf, &raw mut leaf, (*leaf).base.ref_count == 1, &mut maglev_KnaMap_i32_i32_4_EraseIf_Lambda_Lambda_438_7becc { this_: this });
            let erased: usize = old_count.wrapping_sub(write_idx);
            if erased == 0 {
                return 0;
            }
            if write_idx == 0 {
                Self::Release(this, (*this).root_);
                (*this).root_ = std::ptr::null_mut::<KnaMap_i32_i32_4_TreeNodeBase>();
                (*this).size_ = 0;
                return erased;
            }
            (*leaf).base.num_keys = write_idx as u16;
            (*this).size_ = (*this).size_.wrapping_sub(erased as u32);
            return erased;
        }
        rt::local!(old_leaves, base_SmallVector_LeafNode_ptr_64_b6966);
        base_SmallVector_LeafNode_ptr_64_b6966::ctor(old_leaves);
        let _old_leaves = rt::guard(old_leaves);
        Self::CollectLeaves((*this).root_, old_leaves);
        rt::local!(out_leaves, base_SmallVector_LeafNode_ptr_64_b6966);
        base_SmallVector_LeafNode_ptr_64_b6966::ctor(out_leaves);
        let _out_leaves = rt::guard(out_leaves);
        let mut tree_detached: bool = false;
        let mut leaf_idx: usize = 0;
        // Transfers ownership of all leaves from the internal tree to `old_leaves`
        // on the first mutation/erasure: increments each leaf's ref_count before
        // releasing `root_` (which drops the internal nodes' references), so leaves
        // exclusively owned by `*this` end up with `ref_count == 1`.
        let mut ensure_detached = maglev_KnaMap_i32_i32_4_EraseIf_Lambda_Lambda_467_ca4d3 {
            tree_detached: &raw mut tree_detached,
            old_leaves,
            this_: this,
            out_leaves,
            leaf_idx: &raw mut leaf_idx,
        };
        let old_total_size = (*this).size_ as usize;
        let mut new_total_size: usize = 0;
        while leaf_idx < base_SmallVector_LeafNode_ptr_64_b6966::size(old_leaves) {
            'next: {
                let mut leaf = *base_SmallVector_LeafNode_ptr_64_b6966::op_index(old_leaves, leaf_idx);
                let old_count = (*leaf).base.num_keys as usize;
                let write_idx = maglev_KnaMap_i32_i32_4_EraseIf_Lambda_Lambda_385_956d0::maglev_call_Lambda_LeafNode_ptr_ref_bool_Lambda_ref_const_385_9454e(&raw const process_leaf, &raw mut leaf, tree_detached && (*leaf).base.ref_count == 1, &mut maglev_KnaMap_i32_i32_4_EraseIf_Lambda_Lambda_485_9b7ae { ensure_detached: &raw mut ensure_detached, this_: this });
                if write_idx == 0 {
                    maglev_KnaMap_i32_i32_4_EraseIf_Lambda_Lambda_467_ca4d3::call(&raw const ensure_detached);
                    Self::Release(this, leaf as *mut KnaMap_i32_i32_4_TreeNodeBase);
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
    pub unsafe fn maglev_EraseIf_Lambda_Lambda_ref_382_5c2a6(
        this: *mut Self,
        pred: *mut KnaMap_i32_i32_4_DestructivelyMergeWith_Lambda_Lambda_Lambda_537,
    ) -> usize {
        if (*this).root_.is_null() {
            return 0;
        }
        let process_leaf = maglev_KnaMap_i32_i32_4_EraseIf_Lambda_Lambda_385_bc2c3 { pred };
        if (*(*this).root_).is_leaf {
            let mut leaf = (*this).root_ as *mut KnaMap_i32_i32_4_LeafNode;
            let old_count = (*leaf).base.num_keys as usize;
            let write_idx = maglev_KnaMap_i32_i32_4_EraseIf_Lambda_Lambda_385_bc2c3::maglev_call_Lambda_LeafNode_ptr_ref_bool_Lambda_ref_const_385_72c18(&raw const process_leaf, &raw mut leaf, (*leaf).base.ref_count == 1, &mut maglev_KnaMap_i32_i32_4_EraseIf_Lambda_Lambda_438_76a32 { this_: this });
            let erased: usize = old_count.wrapping_sub(write_idx);
            if erased == 0 {
                return 0;
            }
            if write_idx == 0 {
                Self::Release(this, (*this).root_);
                (*this).root_ = std::ptr::null_mut::<KnaMap_i32_i32_4_TreeNodeBase>();
                (*this).size_ = 0;
                return erased;
            }
            (*leaf).base.num_keys = write_idx as u16;
            (*this).size_ = (*this).size_.wrapping_sub(erased as u32);
            return erased;
        }
        rt::local!(old_leaves, base_SmallVector_LeafNode_ptr_64_b6966);
        base_SmallVector_LeafNode_ptr_64_b6966::ctor(old_leaves);
        let _old_leaves = rt::guard(old_leaves);
        Self::CollectLeaves((*this).root_, old_leaves);
        rt::local!(out_leaves, base_SmallVector_LeafNode_ptr_64_b6966);
        base_SmallVector_LeafNode_ptr_64_b6966::ctor(out_leaves);
        let _out_leaves = rt::guard(out_leaves);
        let mut tree_detached: bool = false;
        let mut leaf_idx: usize = 0;
        // Transfers ownership of all leaves from the internal tree to `old_leaves`
        // on the first mutation/erasure: increments each leaf's ref_count before
        // releasing `root_` (which drops the internal nodes' references), so leaves
        // exclusively owned by `*this` end up with `ref_count == 1`.
        let mut ensure_detached = maglev_KnaMap_i32_i32_4_EraseIf_Lambda_Lambda_467_c7f08 {
            tree_detached: &raw mut tree_detached,
            old_leaves,
            this_: this,
            out_leaves,
            leaf_idx: &raw mut leaf_idx,
        };
        let old_total_size = (*this).size_ as usize;
        let mut new_total_size: usize = 0;
        while leaf_idx < base_SmallVector_LeafNode_ptr_64_b6966::size(old_leaves) {
            'next: {
                let mut leaf = *base_SmallVector_LeafNode_ptr_64_b6966::op_index(old_leaves, leaf_idx);
                let old_count = (*leaf).base.num_keys as usize;
                let write_idx = maglev_KnaMap_i32_i32_4_EraseIf_Lambda_Lambda_385_bc2c3::maglev_call_Lambda_LeafNode_ptr_ref_bool_Lambda_ref_const_385_560af(&raw const process_leaf, &raw mut leaf, tree_detached && (*leaf).base.ref_count == 1, &mut maglev_KnaMap_i32_i32_4_EraseIf_Lambda_Lambda_485_e335d { ensure_detached: &raw mut ensure_detached, this_: this });
                if write_idx == 0 {
                    maglev_KnaMap_i32_i32_4_EraseIf_Lambda_Lambda_467_c7f08::call(&raw const ensure_detached);
                    Self::Release(this, leaf as *mut KnaMap_i32_i32_4_TreeNodeBase);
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
    pub unsafe fn maglev_EraseIf_Lambda_Lambda_ref_382_c7b3a(
        this: *mut Self,
        pred: *mut KnaMapTest_RunRandomizedDifferentialAgainstStdMap_KnaMap_i32_i32_4_Lambda_207,
    ) -> usize {
        if (*this).root_.is_null() {
            return 0;
        }
        let process_leaf = maglev_KnaMap_i32_i32_4_EraseIf_Lambda_Lambda_385_566ed { pred };
        if (*(*this).root_).is_leaf {
            let mut leaf = (*this).root_ as *mut KnaMap_i32_i32_4_LeafNode;
            let old_count = (*leaf).base.num_keys as usize;
            let write_idx = maglev_KnaMap_i32_i32_4_EraseIf_Lambda_Lambda_385_566ed::maglev_call_Lambda_LeafNode_ptr_ref_bool_Lambda_ref_const_385_ad770(&raw const process_leaf, &raw mut leaf, (*leaf).base.ref_count == 1, &mut maglev_KnaMap_i32_i32_4_EraseIf_Lambda_Lambda_438_73a0b { this_: this });
            let erased: usize = old_count.wrapping_sub(write_idx);
            if erased == 0 {
                return 0;
            }
            if write_idx == 0 {
                Self::Release(this, (*this).root_);
                (*this).root_ = std::ptr::null_mut::<KnaMap_i32_i32_4_TreeNodeBase>();
                (*this).size_ = 0;
                return erased;
            }
            (*leaf).base.num_keys = write_idx as u16;
            (*this).size_ = (*this).size_.wrapping_sub(erased as u32);
            return erased;
        }
        rt::local!(old_leaves, base_SmallVector_LeafNode_ptr_64_b6966);
        base_SmallVector_LeafNode_ptr_64_b6966::ctor(old_leaves);
        let _old_leaves = rt::guard(old_leaves);
        Self::CollectLeaves((*this).root_, old_leaves);
        rt::local!(out_leaves, base_SmallVector_LeafNode_ptr_64_b6966);
        base_SmallVector_LeafNode_ptr_64_b6966::ctor(out_leaves);
        let _out_leaves = rt::guard(out_leaves);
        let mut tree_detached: bool = false;
        let mut leaf_idx: usize = 0;
        // Transfers ownership of all leaves from the internal tree to `old_leaves`
        // on the first mutation/erasure: increments each leaf's ref_count before
        // releasing `root_` (which drops the internal nodes' references), so leaves
        // exclusively owned by `*this` end up with `ref_count == 1`.
        let mut ensure_detached = maglev_KnaMap_i32_i32_4_EraseIf_Lambda_Lambda_467_0419a {
            tree_detached: &raw mut tree_detached,
            old_leaves,
            this_: this,
            out_leaves,
            leaf_idx: &raw mut leaf_idx,
        };
        let old_total_size = (*this).size_ as usize;
        let mut new_total_size: usize = 0;
        while leaf_idx < base_SmallVector_LeafNode_ptr_64_b6966::size(old_leaves) {
            'next: {
                let mut leaf = *base_SmallVector_LeafNode_ptr_64_b6966::op_index(old_leaves, leaf_idx);
                let old_count = (*leaf).base.num_keys as usize;
                let write_idx = maglev_KnaMap_i32_i32_4_EraseIf_Lambda_Lambda_385_566ed::maglev_call_Lambda_LeafNode_ptr_ref_bool_Lambda_ref_const_385_ad854(&raw const process_leaf, &raw mut leaf, tree_detached && (*leaf).base.ref_count == 1, &mut maglev_KnaMap_i32_i32_4_EraseIf_Lambda_Lambda_485_54873 { ensure_detached: &raw mut ensure_detached, this_: this });
                if write_idx == 0 {
                    maglev_KnaMap_i32_i32_4_EraseIf_Lambda_Lambda_467_0419a::call(&raw const ensure_detached);
                    Self::Release(this, leaf as *mut KnaMap_i32_i32_4_TreeNodeBase);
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
    pub unsafe fn maglev_EraseIf_Lambda_Lambda_ref_382_5051a(
        this: *mut Self,
        pred: *mut KnaMapTest_CopyOnWriteAndPoolFreelistReuse_Test_TestBody_Lambda_347,
    ) -> usize {
        if (*this).root_.is_null() {
            return 0;
        }
        let process_leaf = maglev_KnaMap_i32_i32_4_EraseIf_Lambda_Lambda_385_07b64 { pred };
        if (*(*this).root_).is_leaf {
            let mut leaf = (*this).root_ as *mut KnaMap_i32_i32_4_LeafNode;
            let old_count = (*leaf).base.num_keys as usize;
            let write_idx = maglev_KnaMap_i32_i32_4_EraseIf_Lambda_Lambda_385_07b64::maglev_call_Lambda_LeafNode_ptr_ref_bool_Lambda_ref_const_385_3eaaf(&raw const process_leaf, &raw mut leaf, (*leaf).base.ref_count == 1, &mut maglev_KnaMap_i32_i32_4_EraseIf_Lambda_Lambda_438_7f943 { this_: this });
            let erased: usize = old_count.wrapping_sub(write_idx);
            if erased == 0 {
                return 0;
            }
            if write_idx == 0 {
                Self::Release(this, (*this).root_);
                (*this).root_ = std::ptr::null_mut::<KnaMap_i32_i32_4_TreeNodeBase>();
                (*this).size_ = 0;
                return erased;
            }
            (*leaf).base.num_keys = write_idx as u16;
            (*this).size_ = (*this).size_.wrapping_sub(erased as u32);
            return erased;
        }
        rt::local!(old_leaves, base_SmallVector_LeafNode_ptr_64_b6966);
        base_SmallVector_LeafNode_ptr_64_b6966::ctor(old_leaves);
        let _old_leaves = rt::guard(old_leaves);
        Self::CollectLeaves((*this).root_, old_leaves);
        rt::local!(out_leaves, base_SmallVector_LeafNode_ptr_64_b6966);
        base_SmallVector_LeafNode_ptr_64_b6966::ctor(out_leaves);
        let _out_leaves = rt::guard(out_leaves);
        let mut tree_detached: bool = false;
        let mut leaf_idx: usize = 0;
        // Transfers ownership of all leaves from the internal tree to `old_leaves`
        // on the first mutation/erasure: increments each leaf's ref_count before
        // releasing `root_` (which drops the internal nodes' references), so leaves
        // exclusively owned by `*this` end up with `ref_count == 1`.
        let mut ensure_detached = maglev_KnaMap_i32_i32_4_EraseIf_Lambda_Lambda_467_add7a {
            tree_detached: &raw mut tree_detached,
            old_leaves,
            this_: this,
            out_leaves,
            leaf_idx: &raw mut leaf_idx,
        };
        let old_total_size = (*this).size_ as usize;
        let mut new_total_size: usize = 0;
        while leaf_idx < base_SmallVector_LeafNode_ptr_64_b6966::size(old_leaves) {
            'next: {
                let mut leaf = *base_SmallVector_LeafNode_ptr_64_b6966::op_index(old_leaves, leaf_idx);
                let old_count = (*leaf).base.num_keys as usize;
                let write_idx = maglev_KnaMap_i32_i32_4_EraseIf_Lambda_Lambda_385_07b64::maglev_call_Lambda_LeafNode_ptr_ref_bool_Lambda_ref_const_385_593db(&raw const process_leaf, &raw mut leaf, tree_detached && (*leaf).base.ref_count == 1, &mut maglev_KnaMap_i32_i32_4_EraseIf_Lambda_Lambda_485_cbf96 { ensure_detached: &raw mut ensure_detached, this_: this });
                if write_idx == 0 {
                    maglev_KnaMap_i32_i32_4_EraseIf_Lambda_Lambda_467_add7a::call(&raw const ensure_detached);
                    Self::Release(this, leaf as *mut KnaMap_i32_i32_4_TreeNodeBase);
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
    pub unsafe fn maglev_EraseIf_Lambda_Lambda_ref_382_17b1c(
        this: *mut Self,
        pred: *mut KnaMapTest_EraseAllInSharedLeafDoesNotAllocateNewLeaf_Test_TestBody_Lambda,
    ) -> usize {
        if (*this).root_.is_null() {
            return 0;
        }
        let process_leaf = maglev_KnaMap_i32_i32_4_EraseIf_Lambda_Lambda_385_57a78 { pred };
        if (*(*this).root_).is_leaf {
            let mut leaf = (*this).root_ as *mut KnaMap_i32_i32_4_LeafNode;
            let old_count = (*leaf).base.num_keys as usize;
            let write_idx = maglev_KnaMap_i32_i32_4_EraseIf_Lambda_Lambda_385_57a78::maglev_call_Lambda_LeafNode_ptr_ref_bool_Lambda_ref_const_385_3a91c(&raw const process_leaf, &raw mut leaf, (*leaf).base.ref_count == 1, &mut maglev_KnaMap_i32_i32_4_EraseIf_Lambda_Lambda_438_7473d { this_: this });
            let erased: usize = old_count.wrapping_sub(write_idx);
            if erased == 0 {
                return 0;
            }
            if write_idx == 0 {
                Self::Release(this, (*this).root_);
                (*this).root_ = std::ptr::null_mut::<KnaMap_i32_i32_4_TreeNodeBase>();
                (*this).size_ = 0;
                return erased;
            }
            (*leaf).base.num_keys = write_idx as u16;
            (*this).size_ = (*this).size_.wrapping_sub(erased as u32);
            return erased;
        }
        rt::local!(old_leaves, base_SmallVector_LeafNode_ptr_64_b6966);
        base_SmallVector_LeafNode_ptr_64_b6966::ctor(old_leaves);
        let _old_leaves = rt::guard(old_leaves);
        Self::CollectLeaves((*this).root_, old_leaves);
        rt::local!(out_leaves, base_SmallVector_LeafNode_ptr_64_b6966);
        base_SmallVector_LeafNode_ptr_64_b6966::ctor(out_leaves);
        let _out_leaves = rt::guard(out_leaves);
        let mut tree_detached: bool = false;
        let mut leaf_idx: usize = 0;
        // Transfers ownership of all leaves from the internal tree to `old_leaves`
        // on the first mutation/erasure: increments each leaf's ref_count before
        // releasing `root_` (which drops the internal nodes' references), so leaves
        // exclusively owned by `*this` end up with `ref_count == 1`.
        let mut ensure_detached = maglev_KnaMap_i32_i32_4_EraseIf_Lambda_Lambda_467_cc6fc {
            tree_detached: &raw mut tree_detached,
            old_leaves,
            this_: this,
            out_leaves,
            leaf_idx: &raw mut leaf_idx,
        };
        let old_total_size = (*this).size_ as usize;
        let mut new_total_size: usize = 0;
        while leaf_idx < base_SmallVector_LeafNode_ptr_64_b6966::size(old_leaves) {
            'next: {
                let mut leaf = *base_SmallVector_LeafNode_ptr_64_b6966::op_index(old_leaves, leaf_idx);
                let old_count = (*leaf).base.num_keys as usize;
                let write_idx = maglev_KnaMap_i32_i32_4_EraseIf_Lambda_Lambda_385_57a78::maglev_call_Lambda_LeafNode_ptr_ref_bool_Lambda_ref_const_385_95a0a(&raw const process_leaf, &raw mut leaf, tree_detached && (*leaf).base.ref_count == 1, &mut maglev_KnaMap_i32_i32_4_EraseIf_Lambda_Lambda_485_9cc28 { ensure_detached: &raw mut ensure_detached, this_: this });
                if write_idx == 0 {
                    maglev_KnaMap_i32_i32_4_EraseIf_Lambda_Lambda_467_cc6fc::call(&raw const ensure_detached);
                    Self::Release(this, leaf as *mut KnaMap_i32_i32_4_TreeNodeBase);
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

impl KnaMap_i32_i32 {
    #[inline]
    pub unsafe fn maglev_EraseIf_Lambda_Lambda_ref_382_eef0a(
        this: *mut Self,
        pred: *mut KnaMap_i32_i32_erase_Lambda,
    ) -> usize {
        if (*this).root_.is_null() {
            return 0;
        }
        let process_leaf = maglev_KnaMap_i32_i32_EraseIf_Lambda_Lambda_385_a0feb { pred };
        if (*(*this).root_).is_leaf {
            let mut leaf = (*this).root_ as *mut KnaMap_i32_i32_LeafNode;
            let old_count = (*leaf).base.num_keys as usize;
            let write_idx = maglev_KnaMap_i32_i32_EraseIf_Lambda_Lambda_385_a0feb::maglev_call_Lambda_LeafNode_ptr_ref_bool_Lambda_ref_const_385_292c8(&raw const process_leaf, &raw mut leaf, (*leaf).base.ref_count == 1, &mut maglev_KnaMap_i32_i32_EraseIf_Lambda_Lambda_438_076a1 { this_: this });
            let erased: usize = old_count.wrapping_sub(write_idx);
            if erased == 0 {
                return 0;
            }
            if write_idx == 0 {
                Self::Release(this, (*this).root_);
                (*this).root_ = std::ptr::null_mut::<KnaMap_i32_i32_TreeNodeBase>();
                (*this).size_ = 0;
                return erased;
            }
            (*leaf).base.num_keys = write_idx as u16;
            (*this).size_ = (*this).size_.wrapping_sub(erased as u32);
            return erased;
        }
        rt::local!(old_leaves, base_SmallVector_LeafNode_ptr_64_24642);
        base_SmallVector_LeafNode_ptr_64_24642::ctor(old_leaves);
        let _old_leaves = rt::guard(old_leaves);
        Self::CollectLeaves((*this).root_, old_leaves);
        rt::local!(out_leaves, base_SmallVector_LeafNode_ptr_64_24642);
        base_SmallVector_LeafNode_ptr_64_24642::ctor(out_leaves);
        let _out_leaves = rt::guard(out_leaves);
        let mut tree_detached: bool = false;
        let mut leaf_idx: usize = 0;
        // Transfers ownership of all leaves from the internal tree to `old_leaves`
        // on the first mutation/erasure: increments each leaf's ref_count before
        // releasing `root_` (which drops the internal nodes' references), so leaves
        // exclusively owned by `*this` end up with `ref_count == 1`.
        let mut ensure_detached = maglev_KnaMap_i32_i32_EraseIf_Lambda_Lambda_467_23221 {
            tree_detached: &raw mut tree_detached,
            old_leaves,
            this_: this,
            out_leaves,
            leaf_idx: &raw mut leaf_idx,
        };
        let old_total_size = (*this).size_ as usize;
        let mut new_total_size: usize = 0;
        while leaf_idx < base_SmallVector_LeafNode_ptr_64_24642::size(old_leaves) {
            'next: {
                let mut leaf = *base_SmallVector_LeafNode_ptr_64_24642::op_index(old_leaves, leaf_idx);
                let old_count = (*leaf).base.num_keys as usize;
                let write_idx = maglev_KnaMap_i32_i32_EraseIf_Lambda_Lambda_385_a0feb::maglev_call_Lambda_LeafNode_ptr_ref_bool_Lambda_ref_const_385_d399b(&raw const process_leaf, &raw mut leaf, tree_detached && (*leaf).base.ref_count == 1, &mut maglev_KnaMap_i32_i32_EraseIf_Lambda_Lambda_485_6a7a3 { ensure_detached: &raw mut ensure_detached, this_: this });
                if write_idx == 0 {
                    maglev_KnaMap_i32_i32_EraseIf_Lambda_Lambda_467_23221::call(&raw const ensure_detached);
                    Self::Release(this, leaf as *mut KnaMap_i32_i32_TreeNodeBase);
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
    pub unsafe fn maglev_EraseIf_Lambda_Lambda_ref_382_f79ad(
        this: *mut Self,
        pred: *mut KnaMap_i32_i32_DestructivelyMergeWith_Lambda_Lambda_Lambda_537,
    ) -> usize {
        if (*this).root_.is_null() {
            return 0;
        }
        let process_leaf = maglev_KnaMap_i32_i32_EraseIf_Lambda_Lambda_385_9794b { pred };
        if (*(*this).root_).is_leaf {
            let mut leaf = (*this).root_ as *mut KnaMap_i32_i32_LeafNode;
            let old_count = (*leaf).base.num_keys as usize;
            let write_idx = maglev_KnaMap_i32_i32_EraseIf_Lambda_Lambda_385_9794b::maglev_call_Lambda_LeafNode_ptr_ref_bool_Lambda_ref_const_385_ec7ee(&raw const process_leaf, &raw mut leaf, (*leaf).base.ref_count == 1, &mut maglev_KnaMap_i32_i32_EraseIf_Lambda_Lambda_438_ac2cf { this_: this });
            let erased: usize = old_count.wrapping_sub(write_idx);
            if erased == 0 {
                return 0;
            }
            if write_idx == 0 {
                Self::Release(this, (*this).root_);
                (*this).root_ = std::ptr::null_mut::<KnaMap_i32_i32_TreeNodeBase>();
                (*this).size_ = 0;
                return erased;
            }
            (*leaf).base.num_keys = write_idx as u16;
            (*this).size_ = (*this).size_.wrapping_sub(erased as u32);
            return erased;
        }
        rt::local!(old_leaves, base_SmallVector_LeafNode_ptr_64_24642);
        base_SmallVector_LeafNode_ptr_64_24642::ctor(old_leaves);
        let _old_leaves = rt::guard(old_leaves);
        Self::CollectLeaves((*this).root_, old_leaves);
        rt::local!(out_leaves, base_SmallVector_LeafNode_ptr_64_24642);
        base_SmallVector_LeafNode_ptr_64_24642::ctor(out_leaves);
        let _out_leaves = rt::guard(out_leaves);
        let mut tree_detached: bool = false;
        let mut leaf_idx: usize = 0;
        // Transfers ownership of all leaves from the internal tree to `old_leaves`
        // on the first mutation/erasure: increments each leaf's ref_count before
        // releasing `root_` (which drops the internal nodes' references), so leaves
        // exclusively owned by `*this` end up with `ref_count == 1`.
        let mut ensure_detached = maglev_KnaMap_i32_i32_EraseIf_Lambda_Lambda_467_2141d {
            tree_detached: &raw mut tree_detached,
            old_leaves,
            this_: this,
            out_leaves,
            leaf_idx: &raw mut leaf_idx,
        };
        let old_total_size = (*this).size_ as usize;
        let mut new_total_size: usize = 0;
        while leaf_idx < base_SmallVector_LeafNode_ptr_64_24642::size(old_leaves) {
            'next: {
                let mut leaf = *base_SmallVector_LeafNode_ptr_64_24642::op_index(old_leaves, leaf_idx);
                let old_count = (*leaf).base.num_keys as usize;
                let write_idx = maglev_KnaMap_i32_i32_EraseIf_Lambda_Lambda_385_9794b::maglev_call_Lambda_LeafNode_ptr_ref_bool_Lambda_ref_const_385_2304b(&raw const process_leaf, &raw mut leaf, tree_detached && (*leaf).base.ref_count == 1, &mut maglev_KnaMap_i32_i32_EraseIf_Lambda_Lambda_485_1ff45 { ensure_detached: &raw mut ensure_detached, this_: this });
                if write_idx == 0 {
                    maglev_KnaMap_i32_i32_EraseIf_Lambda_Lambda_467_2141d::call(&raw const ensure_detached);
                    Self::Release(this, leaf as *mut KnaMap_i32_i32_TreeNodeBase);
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
    pub unsafe fn maglev_EraseIf_Lambda_Lambda_ref_382_a123a(
        this: *mut Self,
        pred: *mut KnaMapTest_RunRandomizedDifferentialAgainstStdMap_KnaMap_i32_i32_Lambda_207,
    ) -> usize {
        if (*this).root_.is_null() {
            return 0;
        }
        let process_leaf = maglev_KnaMap_i32_i32_EraseIf_Lambda_Lambda_385_ea74c { pred };
        if (*(*this).root_).is_leaf {
            let mut leaf = (*this).root_ as *mut KnaMap_i32_i32_LeafNode;
            let old_count = (*leaf).base.num_keys as usize;
            let write_idx = maglev_KnaMap_i32_i32_EraseIf_Lambda_Lambda_385_ea74c::maglev_call_Lambda_LeafNode_ptr_ref_bool_Lambda_ref_const_385_2a503(&raw const process_leaf, &raw mut leaf, (*leaf).base.ref_count == 1, &mut maglev_KnaMap_i32_i32_EraseIf_Lambda_Lambda_438_3d6a7 { this_: this });
            let erased: usize = old_count.wrapping_sub(write_idx);
            if erased == 0 {
                return 0;
            }
            if write_idx == 0 {
                Self::Release(this, (*this).root_);
                (*this).root_ = std::ptr::null_mut::<KnaMap_i32_i32_TreeNodeBase>();
                (*this).size_ = 0;
                return erased;
            }
            (*leaf).base.num_keys = write_idx as u16;
            (*this).size_ = (*this).size_.wrapping_sub(erased as u32);
            return erased;
        }
        rt::local!(old_leaves, base_SmallVector_LeafNode_ptr_64_24642);
        base_SmallVector_LeafNode_ptr_64_24642::ctor(old_leaves);
        let _old_leaves = rt::guard(old_leaves);
        Self::CollectLeaves((*this).root_, old_leaves);
        rt::local!(out_leaves, base_SmallVector_LeafNode_ptr_64_24642);
        base_SmallVector_LeafNode_ptr_64_24642::ctor(out_leaves);
        let _out_leaves = rt::guard(out_leaves);
        let mut tree_detached: bool = false;
        let mut leaf_idx: usize = 0;
        // Transfers ownership of all leaves from the internal tree to `old_leaves`
        // on the first mutation/erasure: increments each leaf's ref_count before
        // releasing `root_` (which drops the internal nodes' references), so leaves
        // exclusively owned by `*this` end up with `ref_count == 1`.
        let mut ensure_detached = maglev_KnaMap_i32_i32_EraseIf_Lambda_Lambda_467_43617 {
            tree_detached: &raw mut tree_detached,
            old_leaves,
            this_: this,
            out_leaves,
            leaf_idx: &raw mut leaf_idx,
        };
        let old_total_size = (*this).size_ as usize;
        let mut new_total_size: usize = 0;
        while leaf_idx < base_SmallVector_LeafNode_ptr_64_24642::size(old_leaves) {
            'next: {
                let mut leaf = *base_SmallVector_LeafNode_ptr_64_24642::op_index(old_leaves, leaf_idx);
                let old_count = (*leaf).base.num_keys as usize;
                let write_idx = maglev_KnaMap_i32_i32_EraseIf_Lambda_Lambda_385_ea74c::maglev_call_Lambda_LeafNode_ptr_ref_bool_Lambda_ref_const_385_08bc6(&raw const process_leaf, &raw mut leaf, tree_detached && (*leaf).base.ref_count == 1, &mut maglev_KnaMap_i32_i32_EraseIf_Lambda_Lambda_485_5006b { ensure_detached: &raw mut ensure_detached, this_: this });
                if write_idx == 0 {
                    maglev_KnaMap_i32_i32_EraseIf_Lambda_Lambda_467_43617::call(&raw const ensure_detached);
                    Self::Release(this, leaf as *mut KnaMap_i32_i32_TreeNodeBase);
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
pub struct maglev_KnaMap_i32_i32_EraseIf_Lambda_Lambda_385_a0feb {
    pub pred: *mut KnaMap_i32_i32_erase_Lambda,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct maglev_KnaMap_i32_i32_4_EraseIf_Lambda_Lambda_385_956d0 {
    pub pred: *mut KnaMap_i32_i32_4_erase_Lambda,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct maglev_KnaMap_i32_i32_4_EraseIf_Lambda_Lambda_385_07b64 {
    pub pred: *mut KnaMapTest_CopyOnWriteAndPoolFreelistReuse_Test_TestBody_Lambda_347,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct maglev_KnaMap_i32_i32_4_EraseIf_Lambda_Lambda_385_566ed {
    pub pred: *mut KnaMapTest_RunRandomizedDifferentialAgainstStdMap_KnaMap_i32_i32_4_Lambda_207,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct maglev_KnaMap_i32_i32_4_EraseIf_Lambda_Lambda_385_bc2c3 {
    pub pred: *mut KnaMap_i32_i32_4_DestructivelyMergeWith_Lambda_Lambda_Lambda_537,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct maglev_KnaMap_i32_i32_4_EraseIf_Lambda_Lambda_385_57a78 {
    pub pred: *mut KnaMapTest_EraseAllInSharedLeafDoesNotAllocateNewLeaf_Test_TestBody_Lambda,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct maglev_KnaMap_i32_i32_EraseIf_Lambda_Lambda_385_ea74c {
    pub pred: *mut KnaMapTest_RunRandomizedDifferentialAgainstStdMap_KnaMap_i32_i32_Lambda_207,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct maglev_KnaMap_i32_i32_EraseIf_Lambda_Lambda_385_9794b {
    pub pred: *mut KnaMap_i32_i32_DestructivelyMergeWith_Lambda_Lambda_Lambda_537,
}

impl maglev_KnaMap_i32_i32_4_EraseIf_Lambda_Lambda_385_956d0 {
    #[inline]
    pub unsafe fn maglev_call_Lambda_LeafNode_ptr_ref_bool_Lambda_ref_const_385_bd6a8(
        this: *const Self,
        leaf: *mut *mut KnaMap_i32_i32_4_LeafNode,
        mut unshared: bool,
        unshare_fn: *mut maglev_KnaMap_i32_i32_4_EraseIf_Lambda_Lambda_438_7becc,
    ) -> usize {
        let old_count = (**leaf).base.num_keys as usize;
        let mut write_idx: usize = 0;
        for i in 0..old_count {
            if !unshared {
                if KnaMap_i32_i32_4_erase_Lambda::call(
                    (*this).pred,
                    *KnaMap_i32_i32_4_LeafNode::key(*leaf, i),
                    KnaMap_i32_i32_4_LeafNode::value(*leaf, i),
                ) {
                    continue;
                }
                if write_idx == i {
                    write_idx = write_idx.wrapping_add(1);
                    continue;
                }
                maglev_KnaMap_i32_i32_4_EraseIf_Lambda_Lambda_438_7becc::call(unshare_fn, leaf);
                unshared = true;
                pair_i32_i32::__Cr_op_assign_pair_i32_i32_ref_3dc85(
                    KnaMap_i32_i32_4_LeafNode::entries(*leaf).add(write_idx),
                    KnaMap_i32_i32_4_LeafNode::entries(*leaf).add(i),
                );
                write_idx = write_idx.wrapping_add(1);
                continue;
            }
            if !KnaMap_i32_i32_4_erase_Lambda::call(
                (*this).pred,
                *KnaMap_i32_i32_4_LeafNode::key(*leaf, i),
                KnaMap_i32_i32_4_LeafNode::value(*leaf, i),
            ) {
                if write_idx != i {
                    pair_i32_i32::__Cr_op_assign_pair_i32_i32_ref_3dc85(
                        KnaMap_i32_i32_4_LeafNode::entries(*leaf).add(write_idx),
                        KnaMap_i32_i32_4_LeafNode::entries(*leaf).add(i),
                    );
                }
                write_idx = write_idx.wrapping_add(1);
            }
        }
        if !unshared && write_idx > 0 && write_idx < old_count {
            maglev_KnaMap_i32_i32_4_EraseIf_Lambda_Lambda_438_7becc::call(unshare_fn, leaf);
        }
        write_idx
    }

    #[inline]
    pub unsafe fn maglev_call_Lambda_LeafNode_ptr_ref_bool_Lambda_ref_const_385_9454e(
        this: *const Self,
        leaf: *mut *mut KnaMap_i32_i32_4_LeafNode,
        mut unshared: bool,
        unshare_fn: *mut maglev_KnaMap_i32_i32_4_EraseIf_Lambda_Lambda_485_9b7ae,
    ) -> usize {
        let old_count = (**leaf).base.num_keys as usize;
        let mut write_idx: usize = 0;
        for i in 0..old_count {
            if !unshared {
                if KnaMap_i32_i32_4_erase_Lambda::call(
                    (*this).pred,
                    *KnaMap_i32_i32_4_LeafNode::key(*leaf, i),
                    KnaMap_i32_i32_4_LeafNode::value(*leaf, i),
                ) {
                    continue;
                }
                if write_idx == i {
                    write_idx = write_idx.wrapping_add(1);
                    continue;
                }
                maglev_KnaMap_i32_i32_4_EraseIf_Lambda_Lambda_485_9b7ae::call(unshare_fn, leaf);
                unshared = true;
                pair_i32_i32::__Cr_op_assign_pair_i32_i32_ref_3dc85(
                    KnaMap_i32_i32_4_LeafNode::entries(*leaf).add(write_idx),
                    KnaMap_i32_i32_4_LeafNode::entries(*leaf).add(i),
                );
                write_idx = write_idx.wrapping_add(1);
                continue;
            }
            if !KnaMap_i32_i32_4_erase_Lambda::call(
                (*this).pred,
                *KnaMap_i32_i32_4_LeafNode::key(*leaf, i),
                KnaMap_i32_i32_4_LeafNode::value(*leaf, i),
            ) {
                if write_idx != i {
                    pair_i32_i32::__Cr_op_assign_pair_i32_i32_ref_3dc85(
                        KnaMap_i32_i32_4_LeafNode::entries(*leaf).add(write_idx),
                        KnaMap_i32_i32_4_LeafNode::entries(*leaf).add(i),
                    );
                }
                write_idx = write_idx.wrapping_add(1);
            }
        }
        if !unshared && write_idx > 0 && write_idx < old_count {
            maglev_KnaMap_i32_i32_4_EraseIf_Lambda_Lambda_485_9b7ae::call(unshare_fn, leaf);
        }
        write_idx
    }
}

impl maglev_KnaMap_i32_i32_4_EraseIf_Lambda_Lambda_385_bc2c3 {
    #[inline]
    pub unsafe fn maglev_call_Lambda_LeafNode_ptr_ref_bool_Lambda_ref_const_385_72c18(
        this: *const Self,
        leaf: *mut *mut KnaMap_i32_i32_4_LeafNode,
        mut unshared: bool,
        unshare_fn: *mut maglev_KnaMap_i32_i32_4_EraseIf_Lambda_Lambda_438_76a32,
    ) -> usize {
        let old_count = (**leaf).base.num_keys as usize;
        let mut write_idx: usize = 0;
        for i in 0..old_count {
            if !unshared {
                let mut temp_val = *KnaMap_i32_i32_4_LeafNode::value(*leaf, i);
                if KnaMap_i32_i32_4_DestructivelyMergeWith_Lambda_Lambda_Lambda_537::call(
                    (*this).pred,
                    KnaMap_i32_i32_4_LeafNode::key(*leaf, i),
                    &raw mut temp_val,
                ) {
                    continue;
                }
                if write_idx == i
                    && KnaMap_i32_i32_4::ValueEquals(temp_val, *KnaMap_i32_i32_4_LeafNode::value(*leaf, i))
                {
                    write_idx = write_idx.wrapping_add(1);
                    continue;
                }
                maglev_KnaMap_i32_i32_4_EraseIf_Lambda_Lambda_438_76a32::call(unshare_fn, leaf);
                unshared = true;
                if write_idx != i {
                    (*KnaMap_i32_i32_4_LeafNode::entries(*leaf).add(write_idx)).first =
                        *KnaMap_i32_i32_4_LeafNode::key(*leaf, i);
                }
                *KnaMap_i32_i32_4_LeafNode::value(*leaf, {
                    let v_1 = write_idx;
                    write_idx = v_1.wrapping_add(1);
                    v_1
                }) = temp_val;
                continue;
            }
            if !KnaMap_i32_i32_4_DestructivelyMergeWith_Lambda_Lambda_Lambda_537::call(
                (*this).pred,
                KnaMap_i32_i32_4_LeafNode::key(*leaf, i),
                KnaMap_i32_i32_4_LeafNode::value(*leaf, i),
            ) {
                if write_idx != i {
                    pair_i32_i32::__Cr_op_assign_pair_i32_i32_ref_3dc85(
                        KnaMap_i32_i32_4_LeafNode::entries(*leaf).add(write_idx),
                        KnaMap_i32_i32_4_LeafNode::entries(*leaf).add(i),
                    );
                }
                write_idx = write_idx.wrapping_add(1);
            }
        }
        if !unshared && write_idx > 0 && write_idx < old_count {
            maglev_KnaMap_i32_i32_4_EraseIf_Lambda_Lambda_438_76a32::call(unshare_fn, leaf);
        }
        write_idx
    }

    #[inline]
    pub unsafe fn maglev_call_Lambda_LeafNode_ptr_ref_bool_Lambda_ref_const_385_560af(
        this: *const Self,
        leaf: *mut *mut KnaMap_i32_i32_4_LeafNode,
        mut unshared: bool,
        unshare_fn: *mut maglev_KnaMap_i32_i32_4_EraseIf_Lambda_Lambda_485_e335d,
    ) -> usize {
        let old_count = (**leaf).base.num_keys as usize;
        let mut write_idx: usize = 0;
        for i in 0..old_count {
            if !unshared {
                let mut temp_val = *KnaMap_i32_i32_4_LeafNode::value(*leaf, i);
                if KnaMap_i32_i32_4_DestructivelyMergeWith_Lambda_Lambda_Lambda_537::call(
                    (*this).pred,
                    KnaMap_i32_i32_4_LeafNode::key(*leaf, i),
                    &raw mut temp_val,
                ) {
                    continue;
                }
                if write_idx == i
                    && KnaMap_i32_i32_4::ValueEquals(temp_val, *KnaMap_i32_i32_4_LeafNode::value(*leaf, i))
                {
                    write_idx = write_idx.wrapping_add(1);
                    continue;
                }
                maglev_KnaMap_i32_i32_4_EraseIf_Lambda_Lambda_485_e335d::call(unshare_fn, leaf);
                unshared = true;
                if write_idx != i {
                    (*KnaMap_i32_i32_4_LeafNode::entries(*leaf).add(write_idx)).first =
                        *KnaMap_i32_i32_4_LeafNode::key(*leaf, i);
                }
                *KnaMap_i32_i32_4_LeafNode::value(*leaf, {
                    let v_1 = write_idx;
                    write_idx = v_1.wrapping_add(1);
                    v_1
                }) = temp_val;
                continue;
            }
            if !KnaMap_i32_i32_4_DestructivelyMergeWith_Lambda_Lambda_Lambda_537::call(
                (*this).pred,
                KnaMap_i32_i32_4_LeafNode::key(*leaf, i),
                KnaMap_i32_i32_4_LeafNode::value(*leaf, i),
            ) {
                if write_idx != i {
                    pair_i32_i32::__Cr_op_assign_pair_i32_i32_ref_3dc85(
                        KnaMap_i32_i32_4_LeafNode::entries(*leaf).add(write_idx),
                        KnaMap_i32_i32_4_LeafNode::entries(*leaf).add(i),
                    );
                }
                write_idx = write_idx.wrapping_add(1);
            }
        }
        if !unshared && write_idx > 0 && write_idx < old_count {
            maglev_KnaMap_i32_i32_4_EraseIf_Lambda_Lambda_485_e335d::call(unshare_fn, leaf);
        }
        write_idx
    }
}

impl maglev_KnaMap_i32_i32_4_EraseIf_Lambda_Lambda_385_566ed {
    #[inline]
    pub unsafe fn maglev_call_Lambda_LeafNode_ptr_ref_bool_Lambda_ref_const_385_ad770(
        this: *const Self,
        leaf: *mut *mut KnaMap_i32_i32_4_LeafNode,
        mut unshared: bool,
        unshare_fn: *mut maglev_KnaMap_i32_i32_4_EraseIf_Lambda_Lambda_438_73a0b,
    ) -> usize {
        let old_count = (**leaf).base.num_keys as usize;
        let mut write_idx: usize = 0;
        for i in 0..old_count {
            if !unshared {
                let mut temp_val = *KnaMap_i32_i32_4_LeafNode::value(*leaf, i);
                if KnaMapTest_RunRandomizedDifferentialAgainstStdMap_KnaMap_i32_i32_4_Lambda_207::call(
                    (*this).pred,
                    *KnaMap_i32_i32_4_LeafNode::key(*leaf, i),
                    &raw mut temp_val,
                ) {
                    continue;
                }
                if write_idx == i
                    && KnaMap_i32_i32_4::ValueEquals(temp_val, *KnaMap_i32_i32_4_LeafNode::value(*leaf, i))
                {
                    write_idx = write_idx.wrapping_add(1);
                    continue;
                }
                maglev_KnaMap_i32_i32_4_EraseIf_Lambda_Lambda_438_73a0b::call(unshare_fn, leaf);
                unshared = true;
                if write_idx != i {
                    (*KnaMap_i32_i32_4_LeafNode::entries(*leaf).add(write_idx)).first =
                        *KnaMap_i32_i32_4_LeafNode::key(*leaf, i);
                }
                *KnaMap_i32_i32_4_LeafNode::value(*leaf, {
                    let v_1 = write_idx;
                    write_idx = v_1.wrapping_add(1);
                    v_1
                }) = temp_val;
                continue;
            }
            if !KnaMapTest_RunRandomizedDifferentialAgainstStdMap_KnaMap_i32_i32_4_Lambda_207::call(
                (*this).pred,
                *KnaMap_i32_i32_4_LeafNode::key(*leaf, i),
                KnaMap_i32_i32_4_LeafNode::value(*leaf, i),
            ) {
                if write_idx != i {
                    pair_i32_i32::__Cr_op_assign_pair_i32_i32_ref_3dc85(
                        KnaMap_i32_i32_4_LeafNode::entries(*leaf).add(write_idx),
                        KnaMap_i32_i32_4_LeafNode::entries(*leaf).add(i),
                    );
                }
                write_idx = write_idx.wrapping_add(1);
            }
        }
        if !unshared && write_idx > 0 && write_idx < old_count {
            maglev_KnaMap_i32_i32_4_EraseIf_Lambda_Lambda_438_73a0b::call(unshare_fn, leaf);
        }
        write_idx
    }

    #[inline]
    pub unsafe fn maglev_call_Lambda_LeafNode_ptr_ref_bool_Lambda_ref_const_385_ad854(
        this: *const Self,
        leaf: *mut *mut KnaMap_i32_i32_4_LeafNode,
        mut unshared: bool,
        unshare_fn: *mut maglev_KnaMap_i32_i32_4_EraseIf_Lambda_Lambda_485_54873,
    ) -> usize {
        let old_count = (**leaf).base.num_keys as usize;
        let mut write_idx: usize = 0;
        for i in 0..old_count {
            if !unshared {
                let mut temp_val = *KnaMap_i32_i32_4_LeafNode::value(*leaf, i);
                if KnaMapTest_RunRandomizedDifferentialAgainstStdMap_KnaMap_i32_i32_4_Lambda_207::call(
                    (*this).pred,
                    *KnaMap_i32_i32_4_LeafNode::key(*leaf, i),
                    &raw mut temp_val,
                ) {
                    continue;
                }
                if write_idx == i
                    && KnaMap_i32_i32_4::ValueEquals(temp_val, *KnaMap_i32_i32_4_LeafNode::value(*leaf, i))
                {
                    write_idx = write_idx.wrapping_add(1);
                    continue;
                }
                maglev_KnaMap_i32_i32_4_EraseIf_Lambda_Lambda_485_54873::call(unshare_fn, leaf);
                unshared = true;
                if write_idx != i {
                    (*KnaMap_i32_i32_4_LeafNode::entries(*leaf).add(write_idx)).first =
                        *KnaMap_i32_i32_4_LeafNode::key(*leaf, i);
                }
                *KnaMap_i32_i32_4_LeafNode::value(*leaf, {
                    let v_1 = write_idx;
                    write_idx = v_1.wrapping_add(1);
                    v_1
                }) = temp_val;
                continue;
            }
            if !KnaMapTest_RunRandomizedDifferentialAgainstStdMap_KnaMap_i32_i32_4_Lambda_207::call(
                (*this).pred,
                *KnaMap_i32_i32_4_LeafNode::key(*leaf, i),
                KnaMap_i32_i32_4_LeafNode::value(*leaf, i),
            ) {
                if write_idx != i {
                    pair_i32_i32::__Cr_op_assign_pair_i32_i32_ref_3dc85(
                        KnaMap_i32_i32_4_LeafNode::entries(*leaf).add(write_idx),
                        KnaMap_i32_i32_4_LeafNode::entries(*leaf).add(i),
                    );
                }
                write_idx = write_idx.wrapping_add(1);
            }
        }
        if !unshared && write_idx > 0 && write_idx < old_count {
            maglev_KnaMap_i32_i32_4_EraseIf_Lambda_Lambda_485_54873::call(unshare_fn, leaf);
        }
        write_idx
    }
}

impl maglev_KnaMap_i32_i32_4_EraseIf_Lambda_Lambda_385_07b64 {
    #[inline]
    pub unsafe fn maglev_call_Lambda_LeafNode_ptr_ref_bool_Lambda_ref_const_385_3eaaf(
        this: *const Self,
        leaf: *mut *mut KnaMap_i32_i32_4_LeafNode,
        mut unshared: bool,
        unshare_fn: *mut maglev_KnaMap_i32_i32_4_EraseIf_Lambda_Lambda_438_7f943,
    ) -> usize {
        let old_count = (**leaf).base.num_keys as usize;
        let mut write_idx: usize = 0;
        for i in 0..old_count {
            if !unshared {
                if KnaMapTest_CopyOnWriteAndPoolFreelistReuse_Test_TestBody_Lambda_347::call(
                    (*this).pred,
                    KnaMap_i32_i32_4_LeafNode::key(*leaf, i),
                    KnaMap_i32_i32_4_LeafNode::value(*leaf, i),
                ) {
                    continue;
                }
                if write_idx == i {
                    write_idx = write_idx.wrapping_add(1);
                    continue;
                }
                maglev_KnaMap_i32_i32_4_EraseIf_Lambda_Lambda_438_7f943::call(unshare_fn, leaf);
                unshared = true;
                pair_i32_i32::__Cr_op_assign_pair_i32_i32_ref_3dc85(
                    KnaMap_i32_i32_4_LeafNode::entries(*leaf).add(write_idx),
                    KnaMap_i32_i32_4_LeafNode::entries(*leaf).add(i),
                );
                write_idx = write_idx.wrapping_add(1);
                continue;
            }
            if !KnaMapTest_CopyOnWriteAndPoolFreelistReuse_Test_TestBody_Lambda_347::call(
                (*this).pred,
                KnaMap_i32_i32_4_LeafNode::key(*leaf, i),
                KnaMap_i32_i32_4_LeafNode::value(*leaf, i),
            ) {
                if write_idx != i {
                    pair_i32_i32::__Cr_op_assign_pair_i32_i32_ref_3dc85(
                        KnaMap_i32_i32_4_LeafNode::entries(*leaf).add(write_idx),
                        KnaMap_i32_i32_4_LeafNode::entries(*leaf).add(i),
                    );
                }
                write_idx = write_idx.wrapping_add(1);
            }
        }
        if !unshared && write_idx > 0 && write_idx < old_count {
            maglev_KnaMap_i32_i32_4_EraseIf_Lambda_Lambda_438_7f943::call(unshare_fn, leaf);
        }
        write_idx
    }

    #[inline]
    pub unsafe fn maglev_call_Lambda_LeafNode_ptr_ref_bool_Lambda_ref_const_385_593db(
        this: *const Self,
        leaf: *mut *mut KnaMap_i32_i32_4_LeafNode,
        mut unshared: bool,
        unshare_fn: *mut maglev_KnaMap_i32_i32_4_EraseIf_Lambda_Lambda_485_cbf96,
    ) -> usize {
        let old_count = (**leaf).base.num_keys as usize;
        let mut write_idx: usize = 0;
        for i in 0..old_count {
            if !unshared {
                if KnaMapTest_CopyOnWriteAndPoolFreelistReuse_Test_TestBody_Lambda_347::call(
                    (*this).pred,
                    KnaMap_i32_i32_4_LeafNode::key(*leaf, i),
                    KnaMap_i32_i32_4_LeafNode::value(*leaf, i),
                ) {
                    continue;
                }
                if write_idx == i {
                    write_idx = write_idx.wrapping_add(1);
                    continue;
                }
                maglev_KnaMap_i32_i32_4_EraseIf_Lambda_Lambda_485_cbf96::call(unshare_fn, leaf);
                unshared = true;
                pair_i32_i32::__Cr_op_assign_pair_i32_i32_ref_3dc85(
                    KnaMap_i32_i32_4_LeafNode::entries(*leaf).add(write_idx),
                    KnaMap_i32_i32_4_LeafNode::entries(*leaf).add(i),
                );
                write_idx = write_idx.wrapping_add(1);
                continue;
            }
            if !KnaMapTest_CopyOnWriteAndPoolFreelistReuse_Test_TestBody_Lambda_347::call(
                (*this).pred,
                KnaMap_i32_i32_4_LeafNode::key(*leaf, i),
                KnaMap_i32_i32_4_LeafNode::value(*leaf, i),
            ) {
                if write_idx != i {
                    pair_i32_i32::__Cr_op_assign_pair_i32_i32_ref_3dc85(
                        KnaMap_i32_i32_4_LeafNode::entries(*leaf).add(write_idx),
                        KnaMap_i32_i32_4_LeafNode::entries(*leaf).add(i),
                    );
                }
                write_idx = write_idx.wrapping_add(1);
            }
        }
        if !unshared && write_idx > 0 && write_idx < old_count {
            maglev_KnaMap_i32_i32_4_EraseIf_Lambda_Lambda_485_cbf96::call(unshare_fn, leaf);
        }
        write_idx
    }
}

impl maglev_KnaMap_i32_i32_4_EraseIf_Lambda_Lambda_385_57a78 {
    #[inline]
    pub unsafe fn maglev_call_Lambda_LeafNode_ptr_ref_bool_Lambda_ref_const_385_3a91c(
        this: *const Self,
        leaf: *mut *mut KnaMap_i32_i32_4_LeafNode,
        mut unshared: bool,
        unshare_fn: *mut maglev_KnaMap_i32_i32_4_EraseIf_Lambda_Lambda_438_7473d,
    ) -> usize {
        let old_count = (**leaf).base.num_keys as usize;
        let mut write_idx: usize = 0;
        for i in 0..old_count {
            if !unshared {
                let mut temp_val = *KnaMap_i32_i32_4_LeafNode::value(*leaf, i);
                if KnaMapTest_EraseAllInSharedLeafDoesNotAllocateNewLeaf_Test_TestBody_Lambda::call(
                    (*this).pred,
                    KnaMap_i32_i32_4_LeafNode::key(*leaf, i),
                    &raw mut temp_val,
                ) {
                    continue;
                }
                if write_idx == i
                    && KnaMap_i32_i32_4::ValueEquals(temp_val, *KnaMap_i32_i32_4_LeafNode::value(*leaf, i))
                {
                    write_idx = write_idx.wrapping_add(1);
                    continue;
                }
                maglev_KnaMap_i32_i32_4_EraseIf_Lambda_Lambda_438_7473d::call(unshare_fn, leaf);
                unshared = true;
                if write_idx != i {
                    (*KnaMap_i32_i32_4_LeafNode::entries(*leaf).add(write_idx)).first =
                        *KnaMap_i32_i32_4_LeafNode::key(*leaf, i);
                }
                *KnaMap_i32_i32_4_LeafNode::value(*leaf, {
                    let v_1 = write_idx;
                    write_idx = v_1.wrapping_add(1);
                    v_1
                }) = temp_val;
                continue;
            }
            if !KnaMapTest_EraseAllInSharedLeafDoesNotAllocateNewLeaf_Test_TestBody_Lambda::call(
                (*this).pred,
                KnaMap_i32_i32_4_LeafNode::key(*leaf, i),
                KnaMap_i32_i32_4_LeafNode::value(*leaf, i),
            ) {
                if write_idx != i {
                    pair_i32_i32::__Cr_op_assign_pair_i32_i32_ref_3dc85(
                        KnaMap_i32_i32_4_LeafNode::entries(*leaf).add(write_idx),
                        KnaMap_i32_i32_4_LeafNode::entries(*leaf).add(i),
                    );
                }
                write_idx = write_idx.wrapping_add(1);
            }
        }
        if !unshared && write_idx > 0 && write_idx < old_count {
            maglev_KnaMap_i32_i32_4_EraseIf_Lambda_Lambda_438_7473d::call(unshare_fn, leaf);
        }
        write_idx
    }

    #[inline]
    pub unsafe fn maglev_call_Lambda_LeafNode_ptr_ref_bool_Lambda_ref_const_385_95a0a(
        this: *const Self,
        leaf: *mut *mut KnaMap_i32_i32_4_LeafNode,
        mut unshared: bool,
        unshare_fn: *mut maglev_KnaMap_i32_i32_4_EraseIf_Lambda_Lambda_485_9cc28,
    ) -> usize {
        let old_count = (**leaf).base.num_keys as usize;
        let mut write_idx: usize = 0;
        for i in 0..old_count {
            if !unshared {
                let mut temp_val = *KnaMap_i32_i32_4_LeafNode::value(*leaf, i);
                if KnaMapTest_EraseAllInSharedLeafDoesNotAllocateNewLeaf_Test_TestBody_Lambda::call(
                    (*this).pred,
                    KnaMap_i32_i32_4_LeafNode::key(*leaf, i),
                    &raw mut temp_val,
                ) {
                    continue;
                }
                if write_idx == i
                    && KnaMap_i32_i32_4::ValueEquals(temp_val, *KnaMap_i32_i32_4_LeafNode::value(*leaf, i))
                {
                    write_idx = write_idx.wrapping_add(1);
                    continue;
                }
                maglev_KnaMap_i32_i32_4_EraseIf_Lambda_Lambda_485_9cc28::call(unshare_fn, leaf);
                unshared = true;
                if write_idx != i {
                    (*KnaMap_i32_i32_4_LeafNode::entries(*leaf).add(write_idx)).first =
                        *KnaMap_i32_i32_4_LeafNode::key(*leaf, i);
                }
                *KnaMap_i32_i32_4_LeafNode::value(*leaf, {
                    let v_1 = write_idx;
                    write_idx = v_1.wrapping_add(1);
                    v_1
                }) = temp_val;
                continue;
            }
            if !KnaMapTest_EraseAllInSharedLeafDoesNotAllocateNewLeaf_Test_TestBody_Lambda::call(
                (*this).pred,
                KnaMap_i32_i32_4_LeafNode::key(*leaf, i),
                KnaMap_i32_i32_4_LeafNode::value(*leaf, i),
            ) {
                if write_idx != i {
                    pair_i32_i32::__Cr_op_assign_pair_i32_i32_ref_3dc85(
                        KnaMap_i32_i32_4_LeafNode::entries(*leaf).add(write_idx),
                        KnaMap_i32_i32_4_LeafNode::entries(*leaf).add(i),
                    );
                }
                write_idx = write_idx.wrapping_add(1);
            }
        }
        if !unshared && write_idx > 0 && write_idx < old_count {
            maglev_KnaMap_i32_i32_4_EraseIf_Lambda_Lambda_485_9cc28::call(unshare_fn, leaf);
        }
        write_idx
    }
}

impl maglev_KnaMap_i32_i32_EraseIf_Lambda_Lambda_385_a0feb {
    #[inline]
    pub unsafe fn maglev_call_Lambda_LeafNode_ptr_ref_bool_Lambda_ref_const_385_292c8(
        this: *const Self,
        leaf: *mut *mut KnaMap_i32_i32_LeafNode,
        mut unshared: bool,
        unshare_fn: *mut maglev_KnaMap_i32_i32_EraseIf_Lambda_Lambda_438_076a1,
    ) -> usize {
        let old_count = (**leaf).base.num_keys as usize;
        let mut write_idx: usize = 0;
        for i in 0..old_count {
            if !unshared {
                if KnaMap_i32_i32_erase_Lambda::call(
                    (*this).pred,
                    *KnaMap_i32_i32_LeafNode::key(*leaf, i),
                    KnaMap_i32_i32_LeafNode::value(*leaf, i),
                ) {
                    continue;
                }
                if write_idx == i {
                    write_idx = write_idx.wrapping_add(1);
                    continue;
                }
                maglev_KnaMap_i32_i32_EraseIf_Lambda_Lambda_438_076a1::call(unshare_fn, leaf);
                unshared = true;
                pair_i32_i32::__Cr_op_assign_pair_i32_i32_ref_3dc85(
                    KnaMap_i32_i32_LeafNode::entries(*leaf).add(write_idx),
                    KnaMap_i32_i32_LeafNode::entries(*leaf).add(i),
                );
                write_idx = write_idx.wrapping_add(1);
                continue;
            }
            if !KnaMap_i32_i32_erase_Lambda::call(
                (*this).pred,
                *KnaMap_i32_i32_LeafNode::key(*leaf, i),
                KnaMap_i32_i32_LeafNode::value(*leaf, i),
            ) {
                if write_idx != i {
                    pair_i32_i32::__Cr_op_assign_pair_i32_i32_ref_3dc85(
                        KnaMap_i32_i32_LeafNode::entries(*leaf).add(write_idx),
                        KnaMap_i32_i32_LeafNode::entries(*leaf).add(i),
                    );
                }
                write_idx = write_idx.wrapping_add(1);
            }
        }
        if !unshared && write_idx > 0 && write_idx < old_count {
            maglev_KnaMap_i32_i32_EraseIf_Lambda_Lambda_438_076a1::call(unshare_fn, leaf);
        }
        write_idx
    }

    #[inline]
    pub unsafe fn maglev_call_Lambda_LeafNode_ptr_ref_bool_Lambda_ref_const_385_d399b(
        this: *const Self,
        leaf: *mut *mut KnaMap_i32_i32_LeafNode,
        mut unshared: bool,
        unshare_fn: *mut maglev_KnaMap_i32_i32_EraseIf_Lambda_Lambda_485_6a7a3,
    ) -> usize {
        let old_count = (**leaf).base.num_keys as usize;
        let mut write_idx: usize = 0;
        for i in 0..old_count {
            if !unshared {
                if KnaMap_i32_i32_erase_Lambda::call(
                    (*this).pred,
                    *KnaMap_i32_i32_LeafNode::key(*leaf, i),
                    KnaMap_i32_i32_LeafNode::value(*leaf, i),
                ) {
                    continue;
                }
                if write_idx == i {
                    write_idx = write_idx.wrapping_add(1);
                    continue;
                }
                maglev_KnaMap_i32_i32_EraseIf_Lambda_Lambda_485_6a7a3::call(unshare_fn, leaf);
                unshared = true;
                pair_i32_i32::__Cr_op_assign_pair_i32_i32_ref_3dc85(
                    KnaMap_i32_i32_LeafNode::entries(*leaf).add(write_idx),
                    KnaMap_i32_i32_LeafNode::entries(*leaf).add(i),
                );
                write_idx = write_idx.wrapping_add(1);
                continue;
            }
            if !KnaMap_i32_i32_erase_Lambda::call(
                (*this).pred,
                *KnaMap_i32_i32_LeafNode::key(*leaf, i),
                KnaMap_i32_i32_LeafNode::value(*leaf, i),
            ) {
                if write_idx != i {
                    pair_i32_i32::__Cr_op_assign_pair_i32_i32_ref_3dc85(
                        KnaMap_i32_i32_LeafNode::entries(*leaf).add(write_idx),
                        KnaMap_i32_i32_LeafNode::entries(*leaf).add(i),
                    );
                }
                write_idx = write_idx.wrapping_add(1);
            }
        }
        if !unshared && write_idx > 0 && write_idx < old_count {
            maglev_KnaMap_i32_i32_EraseIf_Lambda_Lambda_485_6a7a3::call(unshare_fn, leaf);
        }
        write_idx
    }
}

impl maglev_KnaMap_i32_i32_EraseIf_Lambda_Lambda_385_9794b {
    #[inline]
    pub unsafe fn maglev_call_Lambda_LeafNode_ptr_ref_bool_Lambda_ref_const_385_ec7ee(
        this: *const Self,
        leaf: *mut *mut KnaMap_i32_i32_LeafNode,
        mut unshared: bool,
        unshare_fn: *mut maglev_KnaMap_i32_i32_EraseIf_Lambda_Lambda_438_ac2cf,
    ) -> usize {
        let old_count = (**leaf).base.num_keys as usize;
        let mut write_idx: usize = 0;
        for i in 0..old_count {
            if !unshared {
                let mut temp_val = *KnaMap_i32_i32_LeafNode::value(*leaf, i);
                if KnaMap_i32_i32_DestructivelyMergeWith_Lambda_Lambda_Lambda_537::call(
                    (*this).pred,
                    KnaMap_i32_i32_LeafNode::key(*leaf, i),
                    &raw mut temp_val,
                ) {
                    continue;
                }
                if write_idx == i && KnaMap_i32_i32::ValueEquals(temp_val, *KnaMap_i32_i32_LeafNode::value(*leaf, i)) {
                    write_idx = write_idx.wrapping_add(1);
                    continue;
                }
                maglev_KnaMap_i32_i32_EraseIf_Lambda_Lambda_438_ac2cf::call(unshare_fn, leaf);
                unshared = true;
                if write_idx != i {
                    (*KnaMap_i32_i32_LeafNode::entries(*leaf).add(write_idx)).first =
                        *KnaMap_i32_i32_LeafNode::key(*leaf, i);
                }
                *KnaMap_i32_i32_LeafNode::value(*leaf, {
                    let v_1 = write_idx;
                    write_idx = v_1.wrapping_add(1);
                    v_1
                }) = temp_val;
                continue;
            }
            if !KnaMap_i32_i32_DestructivelyMergeWith_Lambda_Lambda_Lambda_537::call(
                (*this).pred,
                KnaMap_i32_i32_LeafNode::key(*leaf, i),
                KnaMap_i32_i32_LeafNode::value(*leaf, i),
            ) {
                if write_idx != i {
                    pair_i32_i32::__Cr_op_assign_pair_i32_i32_ref_3dc85(
                        KnaMap_i32_i32_LeafNode::entries(*leaf).add(write_idx),
                        KnaMap_i32_i32_LeafNode::entries(*leaf).add(i),
                    );
                }
                write_idx = write_idx.wrapping_add(1);
            }
        }
        if !unshared && write_idx > 0 && write_idx < old_count {
            maglev_KnaMap_i32_i32_EraseIf_Lambda_Lambda_438_ac2cf::call(unshare_fn, leaf);
        }
        write_idx
    }

    #[inline]
    pub unsafe fn maglev_call_Lambda_LeafNode_ptr_ref_bool_Lambda_ref_const_385_2304b(
        this: *const Self,
        leaf: *mut *mut KnaMap_i32_i32_LeafNode,
        mut unshared: bool,
        unshare_fn: *mut maglev_KnaMap_i32_i32_EraseIf_Lambda_Lambda_485_1ff45,
    ) -> usize {
        let old_count = (**leaf).base.num_keys as usize;
        let mut write_idx: usize = 0;
        for i in 0..old_count {
            if !unshared {
                let mut temp_val = *KnaMap_i32_i32_LeafNode::value(*leaf, i);
                if KnaMap_i32_i32_DestructivelyMergeWith_Lambda_Lambda_Lambda_537::call(
                    (*this).pred,
                    KnaMap_i32_i32_LeafNode::key(*leaf, i),
                    &raw mut temp_val,
                ) {
                    continue;
                }
                if write_idx == i && KnaMap_i32_i32::ValueEquals(temp_val, *KnaMap_i32_i32_LeafNode::value(*leaf, i)) {
                    write_idx = write_idx.wrapping_add(1);
                    continue;
                }
                maglev_KnaMap_i32_i32_EraseIf_Lambda_Lambda_485_1ff45::call(unshare_fn, leaf);
                unshared = true;
                if write_idx != i {
                    (*KnaMap_i32_i32_LeafNode::entries(*leaf).add(write_idx)).first =
                        *KnaMap_i32_i32_LeafNode::key(*leaf, i);
                }
                *KnaMap_i32_i32_LeafNode::value(*leaf, {
                    let v_1 = write_idx;
                    write_idx = v_1.wrapping_add(1);
                    v_1
                }) = temp_val;
                continue;
            }
            if !KnaMap_i32_i32_DestructivelyMergeWith_Lambda_Lambda_Lambda_537::call(
                (*this).pred,
                KnaMap_i32_i32_LeafNode::key(*leaf, i),
                KnaMap_i32_i32_LeafNode::value(*leaf, i),
            ) {
                if write_idx != i {
                    pair_i32_i32::__Cr_op_assign_pair_i32_i32_ref_3dc85(
                        KnaMap_i32_i32_LeafNode::entries(*leaf).add(write_idx),
                        KnaMap_i32_i32_LeafNode::entries(*leaf).add(i),
                    );
                }
                write_idx = write_idx.wrapping_add(1);
            }
        }
        if !unshared && write_idx > 0 && write_idx < old_count {
            maglev_KnaMap_i32_i32_EraseIf_Lambda_Lambda_485_1ff45::call(unshare_fn, leaf);
        }
        write_idx
    }
}

impl maglev_KnaMap_i32_i32_EraseIf_Lambda_Lambda_385_ea74c {
    #[inline]
    pub unsafe fn maglev_call_Lambda_LeafNode_ptr_ref_bool_Lambda_ref_const_385_2a503(
        this: *const Self,
        leaf: *mut *mut KnaMap_i32_i32_LeafNode,
        mut unshared: bool,
        unshare_fn: *mut maglev_KnaMap_i32_i32_EraseIf_Lambda_Lambda_438_3d6a7,
    ) -> usize {
        let old_count = (**leaf).base.num_keys as usize;
        let mut write_idx: usize = 0;
        for i in 0..old_count {
            if !unshared {
                let mut temp_val = *KnaMap_i32_i32_LeafNode::value(*leaf, i);
                if KnaMapTest_RunRandomizedDifferentialAgainstStdMap_KnaMap_i32_i32_Lambda_207::call(
                    (*this).pred,
                    *KnaMap_i32_i32_LeafNode::key(*leaf, i),
                    &raw mut temp_val,
                ) {
                    continue;
                }
                if write_idx == i && KnaMap_i32_i32::ValueEquals(temp_val, *KnaMap_i32_i32_LeafNode::value(*leaf, i)) {
                    write_idx = write_idx.wrapping_add(1);
                    continue;
                }
                maglev_KnaMap_i32_i32_EraseIf_Lambda_Lambda_438_3d6a7::call(unshare_fn, leaf);
                unshared = true;
                if write_idx != i {
                    (*KnaMap_i32_i32_LeafNode::entries(*leaf).add(write_idx)).first =
                        *KnaMap_i32_i32_LeafNode::key(*leaf, i);
                }
                *KnaMap_i32_i32_LeafNode::value(*leaf, {
                    let v_1 = write_idx;
                    write_idx = v_1.wrapping_add(1);
                    v_1
                }) = temp_val;
                continue;
            }
            if !KnaMapTest_RunRandomizedDifferentialAgainstStdMap_KnaMap_i32_i32_Lambda_207::call(
                (*this).pred,
                *KnaMap_i32_i32_LeafNode::key(*leaf, i),
                KnaMap_i32_i32_LeafNode::value(*leaf, i),
            ) {
                if write_idx != i {
                    pair_i32_i32::__Cr_op_assign_pair_i32_i32_ref_3dc85(
                        KnaMap_i32_i32_LeafNode::entries(*leaf).add(write_idx),
                        KnaMap_i32_i32_LeafNode::entries(*leaf).add(i),
                    );
                }
                write_idx = write_idx.wrapping_add(1);
            }
        }
        if !unshared && write_idx > 0 && write_idx < old_count {
            maglev_KnaMap_i32_i32_EraseIf_Lambda_Lambda_438_3d6a7::call(unshare_fn, leaf);
        }
        write_idx
    }

    #[inline]
    pub unsafe fn maglev_call_Lambda_LeafNode_ptr_ref_bool_Lambda_ref_const_385_08bc6(
        this: *const Self,
        leaf: *mut *mut KnaMap_i32_i32_LeafNode,
        mut unshared: bool,
        unshare_fn: *mut maglev_KnaMap_i32_i32_EraseIf_Lambda_Lambda_485_5006b,
    ) -> usize {
        let old_count = (**leaf).base.num_keys as usize;
        let mut write_idx: usize = 0;
        for i in 0..old_count {
            if !unshared {
                let mut temp_val = *KnaMap_i32_i32_LeafNode::value(*leaf, i);
                if KnaMapTest_RunRandomizedDifferentialAgainstStdMap_KnaMap_i32_i32_Lambda_207::call(
                    (*this).pred,
                    *KnaMap_i32_i32_LeafNode::key(*leaf, i),
                    &raw mut temp_val,
                ) {
                    continue;
                }
                if write_idx == i && KnaMap_i32_i32::ValueEquals(temp_val, *KnaMap_i32_i32_LeafNode::value(*leaf, i)) {
                    write_idx = write_idx.wrapping_add(1);
                    continue;
                }
                maglev_KnaMap_i32_i32_EraseIf_Lambda_Lambda_485_5006b::call(unshare_fn, leaf);
                unshared = true;
                if write_idx != i {
                    (*KnaMap_i32_i32_LeafNode::entries(*leaf).add(write_idx)).first =
                        *KnaMap_i32_i32_LeafNode::key(*leaf, i);
                }
                *KnaMap_i32_i32_LeafNode::value(*leaf, {
                    let v_1 = write_idx;
                    write_idx = v_1.wrapping_add(1);
                    v_1
                }) = temp_val;
                continue;
            }
            if !KnaMapTest_RunRandomizedDifferentialAgainstStdMap_KnaMap_i32_i32_Lambda_207::call(
                (*this).pred,
                *KnaMap_i32_i32_LeafNode::key(*leaf, i),
                KnaMap_i32_i32_LeafNode::value(*leaf, i),
            ) {
                if write_idx != i {
                    pair_i32_i32::__Cr_op_assign_pair_i32_i32_ref_3dc85(
                        KnaMap_i32_i32_LeafNode::entries(*leaf).add(write_idx),
                        KnaMap_i32_i32_LeafNode::entries(*leaf).add(i),
                    );
                }
                write_idx = write_idx.wrapping_add(1);
            }
        }
        if !unshared && write_idx > 0 && write_idx < old_count {
            maglev_KnaMap_i32_i32_EraseIf_Lambda_Lambda_485_5006b::call(unshare_fn, leaf);
        }
        write_idx
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct maglev_KnaMap_i32_i32_4_EraseIf_Lambda_Lambda_438_7f943 {
    pub this_: *mut KnaMap_i32_i32_4,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct maglev_KnaMap_i32_i32_4_EraseIf_Lambda_Lambda_438_7473d {
    pub this_: *mut KnaMap_i32_i32_4,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct maglev_KnaMap_i32_i32_4_EraseIf_Lambda_Lambda_438_73a0b {
    pub this_: *mut KnaMap_i32_i32_4,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct maglev_KnaMap_i32_i32_4_EraseIf_Lambda_Lambda_438_7becc {
    pub this_: *mut KnaMap_i32_i32_4,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct maglev_KnaMap_i32_i32_4_EraseIf_Lambda_Lambda_438_76a32 {
    pub this_: *mut KnaMap_i32_i32_4,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct maglev_KnaMap_i32_i32_EraseIf_Lambda_Lambda_438_ac2cf {
    pub this_: *mut KnaMap_i32_i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct maglev_KnaMap_i32_i32_EraseIf_Lambda_Lambda_438_3d6a7 {
    pub this_: *mut KnaMap_i32_i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct maglev_KnaMap_i32_i32_EraseIf_Lambda_Lambda_438_076a1 {
    pub this_: *mut KnaMap_i32_i32,
}

impl maglev_KnaMap_i32_i32_4_EraseIf_Lambda_Lambda_438_7becc {
    #[inline]
    pub unsafe fn call(this: *const Self, l: *mut *mut KnaMap_i32_i32_4_LeafNode) {
        *l = KnaMap_i32_i32_4::UnshareLeaf((*this).this_, *l);
        (*(*this).this_).root_ = *l as *mut KnaMap_i32_i32_4_TreeNodeBase;
    }
}

impl maglev_KnaMap_i32_i32_4_EraseIf_Lambda_Lambda_438_76a32 {
    #[inline]
    pub unsafe fn call(this: *const Self, l: *mut *mut KnaMap_i32_i32_4_LeafNode) {
        *l = KnaMap_i32_i32_4::UnshareLeaf((*this).this_, *l);
        (*(*this).this_).root_ = *l as *mut KnaMap_i32_i32_4_TreeNodeBase;
    }
}

impl maglev_KnaMap_i32_i32_4_EraseIf_Lambda_Lambda_438_73a0b {
    #[inline]
    pub unsafe fn call(this: *const Self, l: *mut *mut KnaMap_i32_i32_4_LeafNode) {
        *l = KnaMap_i32_i32_4::UnshareLeaf((*this).this_, *l);
        (*(*this).this_).root_ = *l as *mut KnaMap_i32_i32_4_TreeNodeBase;
    }
}

impl maglev_KnaMap_i32_i32_4_EraseIf_Lambda_Lambda_438_7f943 {
    #[inline]
    pub unsafe fn call(this: *const Self, l: *mut *mut KnaMap_i32_i32_4_LeafNode) {
        *l = KnaMap_i32_i32_4::UnshareLeaf((*this).this_, *l);
        (*(*this).this_).root_ = *l as *mut KnaMap_i32_i32_4_TreeNodeBase;
    }
}

impl maglev_KnaMap_i32_i32_4_EraseIf_Lambda_Lambda_438_7473d {
    #[inline]
    pub unsafe fn call(this: *const Self, l: *mut *mut KnaMap_i32_i32_4_LeafNode) {
        *l = KnaMap_i32_i32_4::UnshareLeaf((*this).this_, *l);
        (*(*this).this_).root_ = *l as *mut KnaMap_i32_i32_4_TreeNodeBase;
    }
}

impl maglev_KnaMap_i32_i32_EraseIf_Lambda_Lambda_438_076a1 {
    #[inline]
    pub unsafe fn call(this: *const Self, l: *mut *mut KnaMap_i32_i32_LeafNode) {
        *l = KnaMap_i32_i32::UnshareLeaf((*this).this_, *l);
        (*(*this).this_).root_ = *l as *mut KnaMap_i32_i32_TreeNodeBase;
    }
}

impl maglev_KnaMap_i32_i32_EraseIf_Lambda_Lambda_438_ac2cf {
    #[inline]
    pub unsafe fn call(this: *const Self, l: *mut *mut KnaMap_i32_i32_LeafNode) {
        *l = KnaMap_i32_i32::UnshareLeaf((*this).this_, *l);
        (*(*this).this_).root_ = *l as *mut KnaMap_i32_i32_TreeNodeBase;
    }
}

impl maglev_KnaMap_i32_i32_EraseIf_Lambda_Lambda_438_3d6a7 {
    #[inline]
    pub unsafe fn call(this: *const Self, l: *mut *mut KnaMap_i32_i32_LeafNode) {
        *l = KnaMap_i32_i32::UnshareLeaf((*this).this_, *l);
        (*(*this).this_).root_ = *l as *mut KnaMap_i32_i32_TreeNodeBase;
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct maglev_KnaMap_i32_i32_EraseIf_Lambda_Lambda_467_43617 {
    pub tree_detached: *mut bool,
    pub old_leaves: *mut base_SmallVector_LeafNode_ptr_64_24642,
    pub this_: *mut KnaMap_i32_i32,
    pub out_leaves: *mut base_SmallVector_LeafNode_ptr_64_24642,
    pub leaf_idx: *mut usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct maglev_KnaMap_i32_i32_EraseIf_Lambda_Lambda_467_2141d {
    pub tree_detached: *mut bool,
    pub old_leaves: *mut base_SmallVector_LeafNode_ptr_64_24642,
    pub this_: *mut KnaMap_i32_i32,
    pub out_leaves: *mut base_SmallVector_LeafNode_ptr_64_24642,
    pub leaf_idx: *mut usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct maglev_KnaMap_i32_i32_EraseIf_Lambda_Lambda_467_23221 {
    pub tree_detached: *mut bool,
    pub old_leaves: *mut base_SmallVector_LeafNode_ptr_64_24642,
    pub this_: *mut KnaMap_i32_i32,
    pub out_leaves: *mut base_SmallVector_LeafNode_ptr_64_24642,
    pub leaf_idx: *mut usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct maglev_KnaMap_i32_i32_4_EraseIf_Lambda_Lambda_467_ca4d3 {
    pub tree_detached: *mut bool,
    pub old_leaves: *mut base_SmallVector_LeafNode_ptr_64_b6966,
    pub this_: *mut KnaMap_i32_i32_4,
    pub out_leaves: *mut base_SmallVector_LeafNode_ptr_64_b6966,
    pub leaf_idx: *mut usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct maglev_KnaMap_i32_i32_4_EraseIf_Lambda_Lambda_467_cc6fc {
    pub tree_detached: *mut bool,
    pub old_leaves: *mut base_SmallVector_LeafNode_ptr_64_b6966,
    pub this_: *mut KnaMap_i32_i32_4,
    pub out_leaves: *mut base_SmallVector_LeafNode_ptr_64_b6966,
    pub leaf_idx: *mut usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct maglev_KnaMap_i32_i32_4_EraseIf_Lambda_Lambda_467_c7f08 {
    pub tree_detached: *mut bool,
    pub old_leaves: *mut base_SmallVector_LeafNode_ptr_64_b6966,
    pub this_: *mut KnaMap_i32_i32_4,
    pub out_leaves: *mut base_SmallVector_LeafNode_ptr_64_b6966,
    pub leaf_idx: *mut usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct maglev_KnaMap_i32_i32_4_EraseIf_Lambda_Lambda_467_0419a {
    pub tree_detached: *mut bool,
    pub old_leaves: *mut base_SmallVector_LeafNode_ptr_64_b6966,
    pub this_: *mut KnaMap_i32_i32_4,
    pub out_leaves: *mut base_SmallVector_LeafNode_ptr_64_b6966,
    pub leaf_idx: *mut usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct maglev_KnaMap_i32_i32_4_EraseIf_Lambda_Lambda_467_add7a {
    pub tree_detached: *mut bool,
    pub old_leaves: *mut base_SmallVector_LeafNode_ptr_64_b6966,
    pub this_: *mut KnaMap_i32_i32_4,
    pub out_leaves: *mut base_SmallVector_LeafNode_ptr_64_b6966,
    pub leaf_idx: *mut usize,
}

impl maglev_KnaMap_i32_i32_4_EraseIf_Lambda_Lambda_467_ca4d3 {
    #[inline]
    pub unsafe fn call(this: *const Self) {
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
        KnaMap_i32_i32_4::Release((*this).this_, (*(*this).this_).root_);
        (*(*this).this_).root_ = std::ptr::null_mut::<KnaMap_i32_i32_4_TreeNodeBase>();
        base_SmallVector_LeafNode_ptr_64_b6966::reserve(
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

impl maglev_KnaMap_i32_i32_4_EraseIf_Lambda_Lambda_467_c7f08 {
    #[inline]
    pub unsafe fn call(this: *const Self) {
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
        KnaMap_i32_i32_4::Release((*this).this_, (*(*this).this_).root_);
        (*(*this).this_).root_ = std::ptr::null_mut::<KnaMap_i32_i32_4_TreeNodeBase>();
        base_SmallVector_LeafNode_ptr_64_b6966::reserve(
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

impl maglev_KnaMap_i32_i32_4_EraseIf_Lambda_Lambda_467_0419a {
    #[inline]
    pub unsafe fn call(this: *const Self) {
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
        KnaMap_i32_i32_4::Release((*this).this_, (*(*this).this_).root_);
        (*(*this).this_).root_ = std::ptr::null_mut::<KnaMap_i32_i32_4_TreeNodeBase>();
        base_SmallVector_LeafNode_ptr_64_b6966::reserve(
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

impl maglev_KnaMap_i32_i32_4_EraseIf_Lambda_Lambda_467_add7a {
    #[inline]
    pub unsafe fn call(this: *const Self) {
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
        KnaMap_i32_i32_4::Release((*this).this_, (*(*this).this_).root_);
        (*(*this).this_).root_ = std::ptr::null_mut::<KnaMap_i32_i32_4_TreeNodeBase>();
        base_SmallVector_LeafNode_ptr_64_b6966::reserve(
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

impl maglev_KnaMap_i32_i32_4_EraseIf_Lambda_Lambda_467_cc6fc {
    #[inline]
    pub unsafe fn call(this: *const Self) {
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
        KnaMap_i32_i32_4::Release((*this).this_, (*(*this).this_).root_);
        (*(*this).this_).root_ = std::ptr::null_mut::<KnaMap_i32_i32_4_TreeNodeBase>();
        base_SmallVector_LeafNode_ptr_64_b6966::reserve(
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

impl maglev_KnaMap_i32_i32_EraseIf_Lambda_Lambda_467_23221 {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        if *(*this).tree_detached {
            return;
        }
        *(*this).tree_detached = true;
        for l in rt::values(
            base_SmallVector_LeafNode_ptr_64_24642::begin((*this).old_leaves),
            base_SmallVector_LeafNode_ptr_64_24642::end((*this).old_leaves),
        ) {
            KnaMap_i32_i32::AddRef(l as *mut KnaMap_i32_i32_TreeNodeBase);
        }
        KnaMap_i32_i32::Release((*this).this_, (*(*this).this_).root_);
        (*(*this).this_).root_ = std::ptr::null_mut::<KnaMap_i32_i32_TreeNodeBase>();
        base_SmallVector_LeafNode_ptr_64_24642::reserve(
            (*this).out_leaves,
            base_SmallVector_LeafNode_ptr_64_24642::size((*this).old_leaves),
        );
        let mut j: usize = 0;
        while j < *(*this).leaf_idx {
            base_SmallVector_LeafNode_ptr_64_24642::push_back(
                (*this).out_leaves,
                *base_SmallVector_LeafNode_ptr_64_24642::op_index((*this).old_leaves, j),
            );
            j = j.wrapping_add(1);
        }
    }
}

impl maglev_KnaMap_i32_i32_EraseIf_Lambda_Lambda_467_2141d {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        if *(*this).tree_detached {
            return;
        }
        *(*this).tree_detached = true;
        for l in rt::values(
            base_SmallVector_LeafNode_ptr_64_24642::begin((*this).old_leaves),
            base_SmallVector_LeafNode_ptr_64_24642::end((*this).old_leaves),
        ) {
            KnaMap_i32_i32::AddRef(l as *mut KnaMap_i32_i32_TreeNodeBase);
        }
        KnaMap_i32_i32::Release((*this).this_, (*(*this).this_).root_);
        (*(*this).this_).root_ = std::ptr::null_mut::<KnaMap_i32_i32_TreeNodeBase>();
        base_SmallVector_LeafNode_ptr_64_24642::reserve(
            (*this).out_leaves,
            base_SmallVector_LeafNode_ptr_64_24642::size((*this).old_leaves),
        );
        let mut j: usize = 0;
        while j < *(*this).leaf_idx {
            base_SmallVector_LeafNode_ptr_64_24642::push_back(
                (*this).out_leaves,
                *base_SmallVector_LeafNode_ptr_64_24642::op_index((*this).old_leaves, j),
            );
            j = j.wrapping_add(1);
        }
    }
}

impl maglev_KnaMap_i32_i32_EraseIf_Lambda_Lambda_467_43617 {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        if *(*this).tree_detached {
            return;
        }
        *(*this).tree_detached = true;
        for l in rt::values(
            base_SmallVector_LeafNode_ptr_64_24642::begin((*this).old_leaves),
            base_SmallVector_LeafNode_ptr_64_24642::end((*this).old_leaves),
        ) {
            KnaMap_i32_i32::AddRef(l as *mut KnaMap_i32_i32_TreeNodeBase);
        }
        KnaMap_i32_i32::Release((*this).this_, (*(*this).this_).root_);
        (*(*this).this_).root_ = std::ptr::null_mut::<KnaMap_i32_i32_TreeNodeBase>();
        base_SmallVector_LeafNode_ptr_64_24642::reserve(
            (*this).out_leaves,
            base_SmallVector_LeafNode_ptr_64_24642::size((*this).old_leaves),
        );
        let mut j: usize = 0;
        while j < *(*this).leaf_idx {
            base_SmallVector_LeafNode_ptr_64_24642::push_back(
                (*this).out_leaves,
                *base_SmallVector_LeafNode_ptr_64_24642::op_index((*this).old_leaves, j),
            );
            j = j.wrapping_add(1);
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct maglev_KnaMap_i32_i32_4_EraseIf_Lambda_Lambda_485_9b7ae {
    pub ensure_detached: *mut maglev_KnaMap_i32_i32_4_EraseIf_Lambda_Lambda_467_ca4d3,
    pub this_: *mut KnaMap_i32_i32_4,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct maglev_KnaMap_i32_i32_4_EraseIf_Lambda_Lambda_485_9cc28 {
    pub ensure_detached: *mut maglev_KnaMap_i32_i32_4_EraseIf_Lambda_Lambda_467_cc6fc,
    pub this_: *mut KnaMap_i32_i32_4,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct maglev_KnaMap_i32_i32_4_EraseIf_Lambda_Lambda_485_e335d {
    pub ensure_detached: *mut maglev_KnaMap_i32_i32_4_EraseIf_Lambda_Lambda_467_c7f08,
    pub this_: *mut KnaMap_i32_i32_4,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct maglev_KnaMap_i32_i32_EraseIf_Lambda_Lambda_485_5006b {
    pub ensure_detached: *mut maglev_KnaMap_i32_i32_EraseIf_Lambda_Lambda_467_43617,
    pub this_: *mut KnaMap_i32_i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct maglev_KnaMap_i32_i32_4_EraseIf_Lambda_Lambda_485_54873 {
    pub ensure_detached: *mut maglev_KnaMap_i32_i32_4_EraseIf_Lambda_Lambda_467_0419a,
    pub this_: *mut KnaMap_i32_i32_4,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct maglev_KnaMap_i32_i32_EraseIf_Lambda_Lambda_485_1ff45 {
    pub ensure_detached: *mut maglev_KnaMap_i32_i32_EraseIf_Lambda_Lambda_467_2141d,
    pub this_: *mut KnaMap_i32_i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct maglev_KnaMap_i32_i32_EraseIf_Lambda_Lambda_485_6a7a3 {
    pub ensure_detached: *mut maglev_KnaMap_i32_i32_EraseIf_Lambda_Lambda_467_23221,
    pub this_: *mut KnaMap_i32_i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct maglev_KnaMap_i32_i32_4_EraseIf_Lambda_Lambda_485_cbf96 {
    pub ensure_detached: *mut maglev_KnaMap_i32_i32_4_EraseIf_Lambda_Lambda_467_add7a,
    pub this_: *mut KnaMap_i32_i32_4,
}

impl maglev_KnaMap_i32_i32_4_EraseIf_Lambda_Lambda_485_9b7ae {
    #[inline]
    pub unsafe fn call(this: *const Self, l: *mut *mut KnaMap_i32_i32_4_LeafNode) {
        maglev_KnaMap_i32_i32_4_EraseIf_Lambda_Lambda_467_ca4d3::call((*this).ensure_detached);
        if (**l).base.ref_count > 1 {
            *l = KnaMap_i32_i32_4::UnshareLeaf((*this).this_, *l);
        }
    }
}

impl maglev_KnaMap_i32_i32_4_EraseIf_Lambda_Lambda_485_e335d {
    #[inline]
    pub unsafe fn call(this: *const Self, l: *mut *mut KnaMap_i32_i32_4_LeafNode) {
        maglev_KnaMap_i32_i32_4_EraseIf_Lambda_Lambda_467_c7f08::call((*this).ensure_detached);
        if (**l).base.ref_count > 1 {
            *l = KnaMap_i32_i32_4::UnshareLeaf((*this).this_, *l);
        }
    }
}

impl maglev_KnaMap_i32_i32_4_EraseIf_Lambda_Lambda_485_54873 {
    #[inline]
    pub unsafe fn call(this: *const Self, l: *mut *mut KnaMap_i32_i32_4_LeafNode) {
        maglev_KnaMap_i32_i32_4_EraseIf_Lambda_Lambda_467_0419a::call((*this).ensure_detached);
        if (**l).base.ref_count > 1 {
            *l = KnaMap_i32_i32_4::UnshareLeaf((*this).this_, *l);
        }
    }
}

impl maglev_KnaMap_i32_i32_4_EraseIf_Lambda_Lambda_485_cbf96 {
    #[inline]
    pub unsafe fn call(this: *const Self, l: *mut *mut KnaMap_i32_i32_4_LeafNode) {
        maglev_KnaMap_i32_i32_4_EraseIf_Lambda_Lambda_467_add7a::call((*this).ensure_detached);
        if (**l).base.ref_count > 1 {
            *l = KnaMap_i32_i32_4::UnshareLeaf((*this).this_, *l);
        }
    }
}

impl maglev_KnaMap_i32_i32_4_EraseIf_Lambda_Lambda_485_9cc28 {
    #[inline]
    pub unsafe fn call(this: *const Self, l: *mut *mut KnaMap_i32_i32_4_LeafNode) {
        maglev_KnaMap_i32_i32_4_EraseIf_Lambda_Lambda_467_cc6fc::call((*this).ensure_detached);
        if (**l).base.ref_count > 1 {
            *l = KnaMap_i32_i32_4::UnshareLeaf((*this).this_, *l);
        }
    }
}

impl maglev_KnaMap_i32_i32_EraseIf_Lambda_Lambda_485_6a7a3 {
    #[inline]
    pub unsafe fn call(this: *const Self, l: *mut *mut KnaMap_i32_i32_LeafNode) {
        maglev_KnaMap_i32_i32_EraseIf_Lambda_Lambda_467_23221::call((*this).ensure_detached);
        if (**l).base.ref_count > 1 {
            *l = KnaMap_i32_i32::UnshareLeaf((*this).this_, *l);
        }
    }
}

impl maglev_KnaMap_i32_i32_EraseIf_Lambda_Lambda_485_1ff45 {
    #[inline]
    pub unsafe fn call(this: *const Self, l: *mut *mut KnaMap_i32_i32_LeafNode) {
        maglev_KnaMap_i32_i32_EraseIf_Lambda_Lambda_467_2141d::call((*this).ensure_detached);
        if (**l).base.ref_count > 1 {
            *l = KnaMap_i32_i32::UnshareLeaf((*this).this_, *l);
        }
    }
}

impl maglev_KnaMap_i32_i32_EraseIf_Lambda_Lambda_485_5006b {
    #[inline]
    pub unsafe fn call(this: *const Self, l: *mut *mut KnaMap_i32_i32_LeafNode) {
        maglev_KnaMap_i32_i32_EraseIf_Lambda_Lambda_467_43617::call((*this).ensure_detached);
        if (**l).base.ref_count > 1 {
            *l = KnaMap_i32_i32::UnshareLeaf((*this).this_, *l);
        }
    }
}

impl KnaMap_i32_i32_4 {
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
    pub unsafe fn DestructivelyMergeWith_Lambda_NeverKeepLhsOnly(
        this: *mut Self,
        rhs: *const Self,
        merge: *mut KnaMapTest_RunRandomizedDifferentialAgainstStdMap_KnaMap_i32_i32_4_Lambda_245,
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
        let mut eval_entry = KnaMap_i32_i32_4_DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_Lambda_551 { merge };
        let process_leaf = KnaMap_i32_i32_4_DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_Lambda_567 {
            rhs_it: &raw mut rhs_it,
            rhs_end: &raw mut rhs_end,
            eval_entry: &raw mut eval_entry,
            keep_lhs_only,
        };
        if (*(*this).root_).is_leaf {
            let mut leaf = (*this).root_ as *mut KnaMap_i32_i32_4_LeafNode;
            let old_count = (*leaf).base.num_keys as usize;
            let write_idx = KnaMap_i32_i32_4_DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_Lambda_567::maglev_call_Lambda_LeafNode_ptr_ref_bool_Lambda_ref_const_567_fe2f2(&raw const process_leaf, &raw mut leaf, (*leaf).base.ref_count == 1, &mut KnaMap_i32_i32_4_DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_Lambda_638 { this_: this });
            if write_idx == old_count {
                return;
            }
            if write_idx == 0 {
                Self::Release(this, (*this).root_);
                (*this).root_ = std::ptr::null_mut::<KnaMap_i32_i32_4_TreeNodeBase>();
                (*this).size_ = 0;
                return;
            }
            (*leaf).base.num_keys = write_idx as u16;
            (*this).size_ = write_idx as u32;
            return;
        }
        rt::local!(old_leaves, base_SmallVector_LeafNode_ptr_64_b6966);
        base_SmallVector_LeafNode_ptr_64_b6966::ctor(old_leaves);
        let _old_leaves = rt::guard(old_leaves);
        Self::CollectLeaves((*this).root_, old_leaves);
        rt::local!(out_leaves, base_SmallVector_LeafNode_ptr_64_b6966);
        base_SmallVector_LeafNode_ptr_64_b6966::ctor(out_leaves);
        let _out_leaves = rt::guard(out_leaves);
        let mut tree_detached: bool = false;
        let mut leaf_idx: usize = 0;
        let mut ensure_detached = KnaMap_i32_i32_4_DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_Lambda_662 {
            tree_detached: &raw mut tree_detached,
            old_leaves,
            this_: this,
            out_leaves,
            leaf_idx: &raw mut leaf_idx,
        };
        let mut new_total_size: usize = 0;
        while leaf_idx < base_SmallVector_LeafNode_ptr_64_b6966::size(old_leaves) {
            'next: {
                let mut leaf = *base_SmallVector_LeafNode_ptr_64_b6966::op_index(old_leaves, leaf_idx);
                let old_count = (*leaf).base.num_keys as usize;
                let first_k: *const i32 = KnaMap_i32_i32_4_LeafNode::key(leaf, 0);
                while KnaMap_i32_i32_4_const_iterator::op_ne(&raw const rhs_it, &raw const rhs_end)
                    && (*KnaMap_i32_i32_4_const_iterator::op_arrow(&raw const rhs_it)).first < *first_k
                {
                    KnaMap_i32_i32_4_const_iterator::op_inc(&raw mut rhs_it);
                }
                if KnaMap_i32_i32_4_const_iterator::op_ne(&raw const rhs_it, &raw const rhs_end)
                    && KnaMap_i32_i32_4_const_iterator::CurrentLeaf(&raw const rhs_it)
                        == leaf as *const KnaMap_i32_i32_4_LeafNode
                    && Self::CanSkipSharedRange_1_0_pair_i32_i32_ptr_Lambda(
                        KnaMap_i32_i32_4_LeafNode::entries(leaf),
                        KnaMap_i32_i32_4_LeafNode::entries(leaf).add(old_count),
                        merge,
                    )
                {
                    KnaMap_i32_i32_4_const_iterator::SkipCurrentLeaf(&raw mut rhs_it);
                    new_total_size = new_total_size.wrapping_add(old_count);
                    if tree_detached {
                        Self::AppendOrCoalesceLeaf(this, out_leaves, leaf);
                    }
                    break 'next;
                }
                let write_idx = KnaMap_i32_i32_4_DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_Lambda_567::maglev_call_Lambda_LeafNode_ptr_ref_bool_Lambda_ref_const_567_20766(&raw const process_leaf, &raw mut leaf, tree_detached && (*leaf).base.ref_count == 1, &mut KnaMap_i32_i32_4_DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_Lambda_694 { ensure_detached: &raw mut ensure_detached, this_: this });
                if write_idx == 0 {
                    KnaMap_i32_i32_4_DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_Lambda_662::call(
                        &raw const ensure_detached,
                    );
                    Self::Release(this, leaf as *mut KnaMap_i32_i32_4_TreeNodeBase);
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
    pub unsafe fn DestructivelyMergeWith_Lambda_Lambda(
        this: *mut Self,
        rhs: *const Self,
        merge: *mut KnaMapTest_RunRandomizedDifferentialAgainstStdMap_KnaMap_i32_i32_4_Lambda_264,
        keep_lhs_only: *mut KnaMapTest_RunRandomizedDifferentialAgainstStdMap_KnaMap_i32_i32_4_Lambda_268,
    ) {
        if (*this).root_.is_null() {
            return;
        }
        if (*rhs).root_.is_null() {
            Self::maglev_EraseIf_Lambda_Lambda_ref_382_5c2a6(
                this,
                &mut KnaMap_i32_i32_4_DestructivelyMergeWith_Lambda_Lambda_Lambda_537 { keep_lhs_only },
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
        let mut eval_entry = KnaMap_i32_i32_4_DestructivelyMergeWith_Lambda_Lambda_Lambda_551 { merge };
        let process_leaf = KnaMap_i32_i32_4_DestructivelyMergeWith_Lambda_Lambda_Lambda_567 {
            rhs_it: &raw mut rhs_it,
            rhs_end: &raw mut rhs_end,
            eval_entry: &raw mut eval_entry,
            keep_lhs_only,
        };
        if (*(*this).root_).is_leaf {
            let mut leaf = (*this).root_ as *mut KnaMap_i32_i32_4_LeafNode;
            let old_count = (*leaf).base.num_keys as usize;
            let write_idx = KnaMap_i32_i32_4_DestructivelyMergeWith_Lambda_Lambda_Lambda_567::maglev_call_Lambda_LeafNode_ptr_ref_bool_Lambda_ref_const_567_f93ee(&raw const process_leaf, &raw mut leaf, (*leaf).base.ref_count == 1, &mut KnaMap_i32_i32_4_DestructivelyMergeWith_Lambda_Lambda_Lambda_638 { this_: this });
            if write_idx == old_count {
                return;
            }
            if write_idx == 0 {
                Self::Release(this, (*this).root_);
                (*this).root_ = std::ptr::null_mut::<KnaMap_i32_i32_4_TreeNodeBase>();
                (*this).size_ = 0;
                return;
            }
            (*leaf).base.num_keys = write_idx as u16;
            (*this).size_ = write_idx as u32;
            return;
        }
        rt::local!(old_leaves, base_SmallVector_LeafNode_ptr_64_b6966);
        base_SmallVector_LeafNode_ptr_64_b6966::ctor(old_leaves);
        let _old_leaves = rt::guard(old_leaves);
        Self::CollectLeaves((*this).root_, old_leaves);
        rt::local!(out_leaves, base_SmallVector_LeafNode_ptr_64_b6966);
        base_SmallVector_LeafNode_ptr_64_b6966::ctor(out_leaves);
        let _out_leaves = rt::guard(out_leaves);
        let mut tree_detached: bool = false;
        let mut leaf_idx: usize = 0;
        let mut ensure_detached = KnaMap_i32_i32_4_DestructivelyMergeWith_Lambda_Lambda_Lambda_662 {
            tree_detached: &raw mut tree_detached,
            old_leaves,
            this_: this,
            out_leaves,
            leaf_idx: &raw mut leaf_idx,
        };
        let mut new_total_size: usize = 0;
        while leaf_idx < base_SmallVector_LeafNode_ptr_64_b6966::size(old_leaves) {
            'next: {
                let mut leaf = *base_SmallVector_LeafNode_ptr_64_b6966::op_index(old_leaves, leaf_idx);
                let old_count = (*leaf).base.num_keys as usize;
                let first_k: *const i32 = KnaMap_i32_i32_4_LeafNode::key(leaf, 0);
                while KnaMap_i32_i32_4_const_iterator::op_ne(&raw const rhs_it, &raw const rhs_end)
                    && (*KnaMap_i32_i32_4_const_iterator::op_arrow(&raw const rhs_it)).first < *first_k
                {
                    KnaMap_i32_i32_4_const_iterator::op_inc(&raw mut rhs_it);
                }
                if KnaMap_i32_i32_4_const_iterator::op_ne(&raw const rhs_it, &raw const rhs_end)
                    && KnaMap_i32_i32_4_const_iterator::CurrentLeaf(&raw const rhs_it)
                        == leaf as *const KnaMap_i32_i32_4_LeafNode
                    && Self::CanSkipSharedRange_0_0_pair_i32_i32_ptr_Lambda(
                        KnaMap_i32_i32_4_LeafNode::entries(leaf),
                        KnaMap_i32_i32_4_LeafNode::entries(leaf).add(old_count),
                        merge,
                    )
                {
                    KnaMap_i32_i32_4_const_iterator::SkipCurrentLeaf(&raw mut rhs_it);
                    new_total_size = new_total_size.wrapping_add(old_count);
                    if tree_detached {
                        Self::AppendOrCoalesceLeaf(this, out_leaves, leaf);
                    }
                    break 'next;
                }
                let write_idx = KnaMap_i32_i32_4_DestructivelyMergeWith_Lambda_Lambda_Lambda_567::maglev_call_Lambda_LeafNode_ptr_ref_bool_Lambda_ref_const_567_d0d3b(&raw const process_leaf, &raw mut leaf, tree_detached && (*leaf).base.ref_count == 1, &mut KnaMap_i32_i32_4_DestructivelyMergeWith_Lambda_Lambda_Lambda_694 { ensure_detached: &raw mut ensure_detached, this_: this });
                if write_idx == 0 {
                    KnaMap_i32_i32_4_DestructivelyMergeWith_Lambda_Lambda_Lambda_662::call(&raw const ensure_detached);
                    Self::Release(this, leaf as *mut KnaMap_i32_i32_4_TreeNodeBase);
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
    pub unsafe fn DestructivelyMergeWith_DefaultMergeFunc_0d9b(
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
            && Self::CanSkipSharedRange_1_1_2a13(Self::begin(this), Self::end(this), *merge)
        {
            return;
        }
        let mut rhs_it = Self::begin(rhs);
        let mut rhs_end = Self::end(rhs);
        let mut eval_entry = KnaMap_i32_i32_4_DestructivelyMergeWith_DefaultMergeFunc_0d9b_Lambda_551 { merge };
        let process_leaf = KnaMap_i32_i32_4_DestructivelyMergeWith_DefaultMergeFunc_0d9b_Lambda_567 {
            rhs_it: &raw mut rhs_it,
            rhs_end: &raw mut rhs_end,
            eval_entry: &raw mut eval_entry,
            keep_lhs_only,
        };
        if (*(*this).root_).is_leaf {
            let mut leaf = (*this).root_ as *mut KnaMap_i32_i32_4_LeafNode;
            let old_count = (*leaf).base.num_keys as usize;
            let write_idx = KnaMap_i32_i32_4_DestructivelyMergeWith_DefaultMergeFunc_0d9b_Lambda_567::maglev_call_Lambda_LeafNode_ptr_ref_bool_Lambda_ref_const_567_04477(&raw const process_leaf, &raw mut leaf, (*leaf).base.ref_count == 1, &mut KnaMap_i32_i32_4_DestructivelyMergeWith_DefaultMergeFunc_0d9b_Lambda_638 { this_: this });
            if write_idx == old_count {
                return;
            }
            if write_idx == 0 {
                Self::Release(this, (*this).root_);
                (*this).root_ = std::ptr::null_mut::<KnaMap_i32_i32_4_TreeNodeBase>();
                (*this).size_ = 0;
                return;
            }
            (*leaf).base.num_keys = write_idx as u16;
            (*this).size_ = write_idx as u32;
            return;
        }
        rt::local!(old_leaves, base_SmallVector_LeafNode_ptr_64_b6966);
        base_SmallVector_LeafNode_ptr_64_b6966::ctor(old_leaves);
        let _old_leaves = rt::guard(old_leaves);
        Self::CollectLeaves((*this).root_, old_leaves);
        rt::local!(out_leaves, base_SmallVector_LeafNode_ptr_64_b6966);
        base_SmallVector_LeafNode_ptr_64_b6966::ctor(out_leaves);
        let _out_leaves = rt::guard(out_leaves);
        let mut tree_detached: bool = false;
        let mut leaf_idx: usize = 0;
        let mut ensure_detached = KnaMap_i32_i32_4_DestructivelyMergeWith_DefaultMergeFunc_0d9b_Lambda_662 {
            tree_detached: &raw mut tree_detached,
            old_leaves,
            this_: this,
            out_leaves,
            leaf_idx: &raw mut leaf_idx,
        };
        let mut new_total_size: usize = 0;
        while leaf_idx < base_SmallVector_LeafNode_ptr_64_b6966::size(old_leaves) {
            'next: {
                let mut leaf = *base_SmallVector_LeafNode_ptr_64_b6966::op_index(old_leaves, leaf_idx);
                let old_count = (*leaf).base.num_keys as usize;
                let first_k: *const i32 = KnaMap_i32_i32_4_LeafNode::key(leaf, 0);
                while KnaMap_i32_i32_4_const_iterator::op_ne(&raw const rhs_it, &raw const rhs_end)
                    && (*KnaMap_i32_i32_4_const_iterator::op_arrow(&raw const rhs_it)).first < *first_k
                {
                    KnaMap_i32_i32_4_const_iterator::op_inc(&raw mut rhs_it);
                }
                if KnaMap_i32_i32_4_const_iterator::op_ne(&raw const rhs_it, &raw const rhs_end)
                    && KnaMap_i32_i32_4_const_iterator::CurrentLeaf(&raw const rhs_it)
                        == leaf as *const KnaMap_i32_i32_4_LeafNode
                    && Self::CanSkipSharedRange_1_1_2ba2(
                        KnaMap_i32_i32_4_LeafNode::entries(leaf),
                        KnaMap_i32_i32_4_LeafNode::entries(leaf).add(old_count),
                        *merge,
                    )
                {
                    KnaMap_i32_i32_4_const_iterator::SkipCurrentLeaf(&raw mut rhs_it);
                    new_total_size = new_total_size.wrapping_add(old_count);
                    if tree_detached {
                        Self::AppendOrCoalesceLeaf(this, out_leaves, leaf);
                    }
                    break 'next;
                }
                let write_idx = KnaMap_i32_i32_4_DestructivelyMergeWith_DefaultMergeFunc_0d9b_Lambda_567::maglev_call_Lambda_LeafNode_ptr_ref_bool_Lambda_ref_const_567_28695(&raw const process_leaf, &raw mut leaf, tree_detached && (*leaf).base.ref_count == 1, &mut KnaMap_i32_i32_4_DestructivelyMergeWith_DefaultMergeFunc_0d9b_Lambda_694 { ensure_detached: &raw mut ensure_detached, this_: this });
                if write_idx == 0 {
                    KnaMap_i32_i32_4_DestructivelyMergeWith_DefaultMergeFunc_0d9b_Lambda_662::call(
                        &raw const ensure_detached,
                    );
                    Self::Release(this, leaf as *mut KnaMap_i32_i32_4_TreeNodeBase);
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

impl KnaMap_i32_i32 {
    #[inline]
    pub unsafe fn DestructivelyMergeWith_Lambda_NeverKeepLhsOnly(
        this: *mut Self,
        rhs: *const Self,
        merge: *mut KnaMapTest_RunRandomizedDifferentialAgainstStdMap_KnaMap_i32_i32_Lambda_245,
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
        let mut eval_entry = KnaMap_i32_i32_DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_Lambda_551 { merge };
        let process_leaf = KnaMap_i32_i32_DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_Lambda_567 {
            rhs_it: &raw mut rhs_it,
            rhs_end: &raw mut rhs_end,
            eval_entry: &raw mut eval_entry,
            keep_lhs_only,
        };
        if (*(*this).root_).is_leaf {
            let mut leaf = (*this).root_ as *mut KnaMap_i32_i32_LeafNode;
            let old_count = (*leaf).base.num_keys as usize;
            let write_idx = KnaMap_i32_i32_DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_Lambda_567::maglev_call_Lambda_LeafNode_ptr_ref_bool_Lambda_ref_const_567_3cc9b(&raw const process_leaf, &raw mut leaf, (*leaf).base.ref_count == 1, &mut KnaMap_i32_i32_DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_Lambda_638 { this_: this });
            if write_idx == old_count {
                return;
            }
            if write_idx == 0 {
                Self::Release(this, (*this).root_);
                (*this).root_ = std::ptr::null_mut::<KnaMap_i32_i32_TreeNodeBase>();
                (*this).size_ = 0;
                return;
            }
            (*leaf).base.num_keys = write_idx as u16;
            (*this).size_ = write_idx as u32;
            return;
        }
        rt::local!(old_leaves, base_SmallVector_LeafNode_ptr_64_24642);
        base_SmallVector_LeafNode_ptr_64_24642::ctor(old_leaves);
        let _old_leaves = rt::guard(old_leaves);
        Self::CollectLeaves((*this).root_, old_leaves);
        rt::local!(out_leaves, base_SmallVector_LeafNode_ptr_64_24642);
        base_SmallVector_LeafNode_ptr_64_24642::ctor(out_leaves);
        let _out_leaves = rt::guard(out_leaves);
        let mut tree_detached: bool = false;
        let mut leaf_idx: usize = 0;
        let mut ensure_detached = KnaMap_i32_i32_DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_Lambda_662 {
            tree_detached: &raw mut tree_detached,
            old_leaves,
            this_: this,
            out_leaves,
            leaf_idx: &raw mut leaf_idx,
        };
        let mut new_total_size: usize = 0;
        while leaf_idx < base_SmallVector_LeafNode_ptr_64_24642::size(old_leaves) {
            'next: {
                let mut leaf = *base_SmallVector_LeafNode_ptr_64_24642::op_index(old_leaves, leaf_idx);
                let old_count = (*leaf).base.num_keys as usize;
                let first_k: *const i32 = KnaMap_i32_i32_LeafNode::key(leaf, 0);
                while KnaMap_i32_i32_const_iterator::op_ne(&raw const rhs_it, &raw const rhs_end)
                    && (*KnaMap_i32_i32_const_iterator::op_arrow(&raw const rhs_it)).first < *first_k
                {
                    KnaMap_i32_i32_const_iterator::op_inc(&raw mut rhs_it);
                }
                if KnaMap_i32_i32_const_iterator::op_ne(&raw const rhs_it, &raw const rhs_end)
                    && KnaMap_i32_i32_const_iterator::CurrentLeaf(&raw const rhs_it)
                        == leaf as *const KnaMap_i32_i32_LeafNode
                    && Self::CanSkipSharedRange_1_0_pair_i32_i32_ptr_Lambda(
                        KnaMap_i32_i32_LeafNode::entries(leaf),
                        KnaMap_i32_i32_LeafNode::entries(leaf).add(old_count),
                        merge,
                    )
                {
                    KnaMap_i32_i32_const_iterator::SkipCurrentLeaf(&raw mut rhs_it);
                    new_total_size = new_total_size.wrapping_add(old_count);
                    if tree_detached {
                        Self::AppendOrCoalesceLeaf(this, out_leaves, leaf);
                    }
                    break 'next;
                }
                let write_idx = KnaMap_i32_i32_DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_Lambda_567::maglev_call_Lambda_LeafNode_ptr_ref_bool_Lambda_ref_const_567_9bbe7(&raw const process_leaf, &raw mut leaf, tree_detached && (*leaf).base.ref_count == 1, &mut KnaMap_i32_i32_DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_Lambda_694 { ensure_detached: &raw mut ensure_detached, this_: this });
                if write_idx == 0 {
                    KnaMap_i32_i32_DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_Lambda_662::call(
                        &raw const ensure_detached,
                    );
                    Self::Release(this, leaf as *mut KnaMap_i32_i32_TreeNodeBase);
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
    pub unsafe fn DestructivelyMergeWith_Lambda_Lambda(
        this: *mut Self,
        rhs: *const Self,
        merge: *mut KnaMapTest_RunRandomizedDifferentialAgainstStdMap_KnaMap_i32_i32_Lambda_264,
        keep_lhs_only: *mut KnaMapTest_RunRandomizedDifferentialAgainstStdMap_KnaMap_i32_i32_Lambda_268,
    ) {
        if (*this).root_.is_null() {
            return;
        }
        if (*rhs).root_.is_null() {
            Self::maglev_EraseIf_Lambda_Lambda_ref_382_f79ad(
                this,
                &mut KnaMap_i32_i32_DestructivelyMergeWith_Lambda_Lambda_Lambda_537 { keep_lhs_only },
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
        let mut eval_entry = KnaMap_i32_i32_DestructivelyMergeWith_Lambda_Lambda_Lambda_551 { merge };
        let process_leaf = KnaMap_i32_i32_DestructivelyMergeWith_Lambda_Lambda_Lambda_567 {
            rhs_it: &raw mut rhs_it,
            rhs_end: &raw mut rhs_end,
            eval_entry: &raw mut eval_entry,
            keep_lhs_only,
        };
        if (*(*this).root_).is_leaf {
            let mut leaf = (*this).root_ as *mut KnaMap_i32_i32_LeafNode;
            let old_count = (*leaf).base.num_keys as usize;
            let write_idx = KnaMap_i32_i32_DestructivelyMergeWith_Lambda_Lambda_Lambda_567::maglev_call_Lambda_LeafNode_ptr_ref_bool_Lambda_ref_const_567_39fa1(&raw const process_leaf, &raw mut leaf, (*leaf).base.ref_count == 1, &mut KnaMap_i32_i32_DestructivelyMergeWith_Lambda_Lambda_Lambda_638 { this_: this });
            if write_idx == old_count {
                return;
            }
            if write_idx == 0 {
                Self::Release(this, (*this).root_);
                (*this).root_ = std::ptr::null_mut::<KnaMap_i32_i32_TreeNodeBase>();
                (*this).size_ = 0;
                return;
            }
            (*leaf).base.num_keys = write_idx as u16;
            (*this).size_ = write_idx as u32;
            return;
        }
        rt::local!(old_leaves, base_SmallVector_LeafNode_ptr_64_24642);
        base_SmallVector_LeafNode_ptr_64_24642::ctor(old_leaves);
        let _old_leaves = rt::guard(old_leaves);
        Self::CollectLeaves((*this).root_, old_leaves);
        rt::local!(out_leaves, base_SmallVector_LeafNode_ptr_64_24642);
        base_SmallVector_LeafNode_ptr_64_24642::ctor(out_leaves);
        let _out_leaves = rt::guard(out_leaves);
        let mut tree_detached: bool = false;
        let mut leaf_idx: usize = 0;
        let mut ensure_detached = KnaMap_i32_i32_DestructivelyMergeWith_Lambda_Lambda_Lambda_662 {
            tree_detached: &raw mut tree_detached,
            old_leaves,
            this_: this,
            out_leaves,
            leaf_idx: &raw mut leaf_idx,
        };
        let mut new_total_size: usize = 0;
        while leaf_idx < base_SmallVector_LeafNode_ptr_64_24642::size(old_leaves) {
            'next: {
                let mut leaf = *base_SmallVector_LeafNode_ptr_64_24642::op_index(old_leaves, leaf_idx);
                let old_count = (*leaf).base.num_keys as usize;
                let first_k: *const i32 = KnaMap_i32_i32_LeafNode::key(leaf, 0);
                while KnaMap_i32_i32_const_iterator::op_ne(&raw const rhs_it, &raw const rhs_end)
                    && (*KnaMap_i32_i32_const_iterator::op_arrow(&raw const rhs_it)).first < *first_k
                {
                    KnaMap_i32_i32_const_iterator::op_inc(&raw mut rhs_it);
                }
                if KnaMap_i32_i32_const_iterator::op_ne(&raw const rhs_it, &raw const rhs_end)
                    && KnaMap_i32_i32_const_iterator::CurrentLeaf(&raw const rhs_it)
                        == leaf as *const KnaMap_i32_i32_LeafNode
                    && Self::CanSkipSharedRange_0_0_pair_i32_i32_ptr_Lambda(
                        KnaMap_i32_i32_LeafNode::entries(leaf),
                        KnaMap_i32_i32_LeafNode::entries(leaf).add(old_count),
                        merge,
                    )
                {
                    KnaMap_i32_i32_const_iterator::SkipCurrentLeaf(&raw mut rhs_it);
                    new_total_size = new_total_size.wrapping_add(old_count);
                    if tree_detached {
                        Self::AppendOrCoalesceLeaf(this, out_leaves, leaf);
                    }
                    break 'next;
                }
                let write_idx = KnaMap_i32_i32_DestructivelyMergeWith_Lambda_Lambda_Lambda_567::maglev_call_Lambda_LeafNode_ptr_ref_bool_Lambda_ref_const_567_a26a1(&raw const process_leaf, &raw mut leaf, tree_detached && (*leaf).base.ref_count == 1, &mut KnaMap_i32_i32_DestructivelyMergeWith_Lambda_Lambda_Lambda_694 { ensure_detached: &raw mut ensure_detached, this_: this });
                if write_idx == 0 {
                    KnaMap_i32_i32_DestructivelyMergeWith_Lambda_Lambda_Lambda_662::call(&raw const ensure_detached);
                    Self::Release(this, leaf as *mut KnaMap_i32_i32_TreeNodeBase);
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

impl KnaMap_i32_MockNodeInfo_4 {
    #[inline]
    pub unsafe fn maglev_DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_KnaMap_i32_MockNodeInfo_4_ref_Lambda_ref_NeverK_ea028(
        this: *mut Self,
        rhs: *const Self,
        merge: *mut KnaMapTest_DestructivelyMergeWithNodeInfoAndAvailableExpressionFlavors_Test_TestBody_Lambda_439,
        keep_lhs_only: *mut NeverKeepLhsOnly,
    ) {
        if (*this).root_.is_null() {
            return;
        }
        if (*rhs).root_.is_null() {
            Self::clear(this);
            return;
        }
        if Self::IsSharedWith(this, rhs) && Self::maglev_CanSkipSharedRange_1_0_const_iterator_Lambda_const_iterator_const_iterator_Lambda_ref_804_a3a79(Self::begin(this), Self::end(this), merge) {
            return;
        }
        let mut rhs_it = Self::begin(rhs);
        let mut rhs_end = Self::end(rhs);
        let mut eval_entry =
            maglev_KnaMap_i32_MockNodeInfo_4_DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_Lambda_551_5b643 { merge };
        let process_leaf =
            maglev_KnaMap_i32_MockNodeInfo_4_DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_Lambda_567_668fc {
                rhs_it: &raw mut rhs_it,
                rhs_end: &raw mut rhs_end,
                eval_entry: &raw mut eval_entry,
                keep_lhs_only,
            };
        if (*(*this).root_).is_leaf {
            let mut leaf = (*this).root_ as *mut KnaMap_i32_MockNodeInfo_4_LeafNode;
            let old_count = (*leaf).base.num_keys as usize;
            let write_idx = maglev_KnaMap_i32_MockNodeInfo_4_DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_Lambda_567_668fc::maglev_call_Lambda_LeafNode_ptr_ref_bool_Lambda_ref_const_567_41824(&raw const process_leaf, &raw mut leaf, (*leaf).base.ref_count == 1, &mut maglev_KnaMap_i32_MockNodeInfo_4_DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_Lambda_638_9abc1 { this_: this });
            if write_idx == old_count {
                return;
            }
            if write_idx == 0 {
                Self::Release(this, (*this).root_);
                (*this).root_ = std::ptr::null_mut::<KnaMap_i32_MockNodeInfo_4_TreeNodeBase>();
                (*this).size_ = 0;
                return;
            }
            (*leaf).base.num_keys = write_idx as u16;
            (*this).size_ = write_idx as u32;
            return;
        }
        rt::local!(old_leaves, base_SmallVector_LeafNode_ptr_64_3618c);
        base_SmallVector_LeafNode_ptr_64_3618c::ctor(old_leaves);
        let _old_leaves = rt::guard(old_leaves);
        Self::CollectLeaves((*this).root_, old_leaves);
        rt::local!(out_leaves, base_SmallVector_LeafNode_ptr_64_3618c);
        base_SmallVector_LeafNode_ptr_64_3618c::ctor(out_leaves);
        let _out_leaves = rt::guard(out_leaves);
        let mut tree_detached: bool = false;
        let mut leaf_idx: usize = 0;
        let mut ensure_detached =
            maglev_KnaMap_i32_MockNodeInfo_4_DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_Lambda_662_3b70f {
                tree_detached: &raw mut tree_detached,
                old_leaves,
                this_: this,
                out_leaves,
                leaf_idx: &raw mut leaf_idx,
            };
        let mut new_total_size: usize = 0;
        while leaf_idx < base_SmallVector_LeafNode_ptr_64_3618c::size(old_leaves) {
            'next: {
                let mut leaf = *base_SmallVector_LeafNode_ptr_64_3618c::op_index(old_leaves, leaf_idx);
                let old_count = (*leaf).base.num_keys as usize;
                let first_k: *const i32 = KnaMap_i32_MockNodeInfo_4_LeafNode::key(leaf, 0);
                while KnaMap_i32_MockNodeInfo_4_const_iterator::op_ne(&raw const rhs_it, &raw const rhs_end)
                    && (*KnaMap_i32_MockNodeInfo_4_const_iterator::op_arrow(&raw const rhs_it)).first < *first_k
                {
                    KnaMap_i32_MockNodeInfo_4_const_iterator::op_inc(&raw mut rhs_it);
                }
                if KnaMap_i32_MockNodeInfo_4_const_iterator::op_ne(&raw const rhs_it, &raw const rhs_end)
                    && KnaMap_i32_MockNodeInfo_4_const_iterator::CurrentLeaf(&raw const rhs_it)
                        == leaf as *const KnaMap_i32_MockNodeInfo_4_LeafNode
                    && Self::CanSkipSharedRange_1_0_1251(
                        KnaMap_i32_MockNodeInfo_4_LeafNode::entries(leaf),
                        KnaMap_i32_MockNodeInfo_4_LeafNode::entries(leaf).add(old_count),
                        merge,
                    )
                {
                    KnaMap_i32_MockNodeInfo_4_const_iterator::SkipCurrentLeaf(&raw mut rhs_it);
                    new_total_size = new_total_size.wrapping_add(old_count);
                    if tree_detached {
                        Self::AppendOrCoalesceLeaf(this, out_leaves, leaf);
                    }
                    break 'next;
                }
                let write_idx = maglev_KnaMap_i32_MockNodeInfo_4_DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_Lambda_567_668fc::maglev_call_Lambda_LeafNode_ptr_ref_bool_Lambda_ref_const_567_75547(&raw const process_leaf, &raw mut leaf, tree_detached && (*leaf).base.ref_count == 1, &mut maglev_KnaMap_i32_MockNodeInfo_4_DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_Lambda_694_6f5e3 { ensure_detached: &raw mut ensure_detached, this_: this });
                if write_idx == 0 {
                    maglev_KnaMap_i32_MockNodeInfo_4_DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_Lambda_662_3b70f::call(&raw const ensure_detached);
                    Self::Release(this, leaf as *mut KnaMap_i32_MockNodeInfo_4_TreeNodeBase);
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
    pub unsafe fn maglev_DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_KnaMap_i32_MockNodeInfo_4_ref_Lambda_ref_NeverK_f194f(
        this: *mut Self,
        rhs: *const Self,
        merge: *mut KnaMapTest_DestructivelyMergeWithNodeInfoAndAvailableExpressionFlavors_Test_TestBody_Lambda_456,
        keep_lhs_only: *mut NeverKeepLhsOnly,
    ) {
        if (*this).root_.is_null() {
            return;
        }
        if (*rhs).root_.is_null() {
            Self::clear(this);
            return;
        }
        if Self::IsSharedWith(this, rhs) && Self::maglev_CanSkipSharedRange_1_0_const_iterator_Lambda_const_iterator_const_iterator_Lambda_ref_804_c8f5a(Self::begin(this), Self::end(this), merge) {
            return;
        }
        let mut rhs_it = Self::begin(rhs);
        let mut rhs_end = Self::end(rhs);
        let mut eval_entry =
            maglev_KnaMap_i32_MockNodeInfo_4_DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_Lambda_551_7ab15 { merge };
        let process_leaf =
            maglev_KnaMap_i32_MockNodeInfo_4_DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_Lambda_567_4ff5e {
                rhs_it: &raw mut rhs_it,
                rhs_end: &raw mut rhs_end,
                eval_entry: &raw mut eval_entry,
                keep_lhs_only,
            };
        if (*(*this).root_).is_leaf {
            let mut leaf = (*this).root_ as *mut KnaMap_i32_MockNodeInfo_4_LeafNode;
            let old_count = (*leaf).base.num_keys as usize;
            let write_idx = maglev_KnaMap_i32_MockNodeInfo_4_DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_Lambda_567_4ff5e::maglev_call_Lambda_LeafNode_ptr_ref_bool_Lambda_ref_const_567_74854(&raw const process_leaf, &raw mut leaf, (*leaf).base.ref_count == 1, &mut maglev_KnaMap_i32_MockNodeInfo_4_DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_Lambda_638_9bc11 { this_: this });
            if write_idx == old_count {
                return;
            }
            if write_idx == 0 {
                Self::Release(this, (*this).root_);
                (*this).root_ = std::ptr::null_mut::<KnaMap_i32_MockNodeInfo_4_TreeNodeBase>();
                (*this).size_ = 0;
                return;
            }
            (*leaf).base.num_keys = write_idx as u16;
            (*this).size_ = write_idx as u32;
            return;
        }
        rt::local!(old_leaves, base_SmallVector_LeafNode_ptr_64_3618c);
        base_SmallVector_LeafNode_ptr_64_3618c::ctor(old_leaves);
        let _old_leaves = rt::guard(old_leaves);
        Self::CollectLeaves((*this).root_, old_leaves);
        rt::local!(out_leaves, base_SmallVector_LeafNode_ptr_64_3618c);
        base_SmallVector_LeafNode_ptr_64_3618c::ctor(out_leaves);
        let _out_leaves = rt::guard(out_leaves);
        let mut tree_detached: bool = false;
        let mut leaf_idx: usize = 0;
        let mut ensure_detached =
            maglev_KnaMap_i32_MockNodeInfo_4_DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_Lambda_662_17013 {
                tree_detached: &raw mut tree_detached,
                old_leaves,
                this_: this,
                out_leaves,
                leaf_idx: &raw mut leaf_idx,
            };
        let mut new_total_size: usize = 0;
        while leaf_idx < base_SmallVector_LeafNode_ptr_64_3618c::size(old_leaves) {
            'next: {
                let mut leaf = *base_SmallVector_LeafNode_ptr_64_3618c::op_index(old_leaves, leaf_idx);
                let old_count = (*leaf).base.num_keys as usize;
                let first_k: *const i32 = KnaMap_i32_MockNodeInfo_4_LeafNode::key(leaf, 0);
                while KnaMap_i32_MockNodeInfo_4_const_iterator::op_ne(&raw const rhs_it, &raw const rhs_end)
                    && (*KnaMap_i32_MockNodeInfo_4_const_iterator::op_arrow(&raw const rhs_it)).first < *first_k
                {
                    KnaMap_i32_MockNodeInfo_4_const_iterator::op_inc(&raw mut rhs_it);
                }
                if KnaMap_i32_MockNodeInfo_4_const_iterator::op_ne(&raw const rhs_it, &raw const rhs_end)
                    && KnaMap_i32_MockNodeInfo_4_const_iterator::CurrentLeaf(&raw const rhs_it)
                        == leaf as *const KnaMap_i32_MockNodeInfo_4_LeafNode
                    && Self::CanSkipSharedRange_1_0_2610(
                        KnaMap_i32_MockNodeInfo_4_LeafNode::entries(leaf),
                        KnaMap_i32_MockNodeInfo_4_LeafNode::entries(leaf).add(old_count),
                        merge,
                    )
                {
                    KnaMap_i32_MockNodeInfo_4_const_iterator::SkipCurrentLeaf(&raw mut rhs_it);
                    new_total_size = new_total_size.wrapping_add(old_count);
                    if tree_detached {
                        Self::AppendOrCoalesceLeaf(this, out_leaves, leaf);
                    }
                    break 'next;
                }
                let write_idx = maglev_KnaMap_i32_MockNodeInfo_4_DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_Lambda_567_4ff5e::maglev_call_Lambda_LeafNode_ptr_ref_bool_Lambda_ref_const_567_ba519(&raw const process_leaf, &raw mut leaf, tree_detached && (*leaf).base.ref_count == 1, &mut maglev_KnaMap_i32_MockNodeInfo_4_DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_Lambda_694_8b0a1 { ensure_detached: &raw mut ensure_detached, this_: this });
                if write_idx == 0 {
                    maglev_KnaMap_i32_MockNodeInfo_4_DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_Lambda_662_17013::call(&raw const ensure_detached);
                    Self::Release(this, leaf as *mut KnaMap_i32_MockNodeInfo_4_TreeNodeBase);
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

impl KnaMap_i32_KnaMap_i32_i32_4_4 {
    #[inline]
    pub unsafe fn DestructivelyMergeWith_Lambda_NeverKeepLhsOnly(
        this: *mut Self,
        rhs: *const Self,
        merge: *mut KnaMapTest_FindConstVsMutableAndSharedInnerMapDestructiveMerge_Test_TestBody_Lambda,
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
            KnaMap_i32_KnaMap_i32_i32_4_4_DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_Lambda_551 { merge };
        let process_leaf = KnaMap_i32_KnaMap_i32_i32_4_4_DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_Lambda_567 {
            rhs_it: &raw mut rhs_it,
            rhs_end: &raw mut rhs_end,
            eval_entry: &raw mut eval_entry,
            keep_lhs_only,
        };
        if (*(*this).root_).is_leaf {
            let mut leaf = (*this).root_ as *mut KnaMap_i32_KnaMap_i32_i32_4_4_LeafNode;
            let old_count = (*leaf).base.num_keys as usize;
            let write_idx = KnaMap_i32_KnaMap_i32_i32_4_4_DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_Lambda_567::maglev_call_Lambda_LeafNode_ptr_ref_bool_Lambda_ref_const_567_9c458(&raw const process_leaf, &raw mut leaf, (*leaf).base.ref_count == 1, &mut KnaMap_i32_KnaMap_i32_i32_4_4_DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_Lambda_638 { this_: this });
            if write_idx == old_count {
                return;
            }
            if write_idx == 0 {
                Self::Release(this, (*this).root_);
                (*this).root_ = std::ptr::null_mut::<KnaMap_i32_KnaMap_i32_i32_4_4_TreeNodeBase>();
                (*this).size_ = 0;
                return;
            }
            for i in write_idx..old_count {
                pair_i32_KnaMap_i32_i32_4::dtor(KnaMap_i32_KnaMap_i32_i32_4_4_LeafNode::entries(leaf).add(i));
            }
            (*leaf).base.num_keys = write_idx as u16;
            (*this).size_ = write_idx as u32;
            return;
        }
        rt::local!(old_leaves, base_SmallVector_LeafNode_ptr_64_b2964);
        base_SmallVector_LeafNode_ptr_64_b2964::ctor(old_leaves);
        let _old_leaves = rt::guard(old_leaves);
        Self::CollectLeaves((*this).root_, old_leaves);
        rt::local!(out_leaves, base_SmallVector_LeafNode_ptr_64_b2964);
        base_SmallVector_LeafNode_ptr_64_b2964::ctor(out_leaves);
        let _out_leaves = rt::guard(out_leaves);
        let mut tree_detached: bool = false;
        let mut leaf_idx: usize = 0;
        let mut ensure_detached =
            KnaMap_i32_KnaMap_i32_i32_4_4_DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_Lambda_662 {
                tree_detached: &raw mut tree_detached,
                old_leaves,
                this_: this,
                out_leaves,
                leaf_idx: &raw mut leaf_idx,
            };
        let mut new_total_size: usize = 0;
        while leaf_idx < base_SmallVector_LeafNode_ptr_64_b2964::size(old_leaves) {
            'next: {
                let mut leaf = *base_SmallVector_LeafNode_ptr_64_b2964::op_index(old_leaves, leaf_idx);
                let old_count = (*leaf).base.num_keys as usize;
                let first_k: *const i32 = KnaMap_i32_KnaMap_i32_i32_4_4_LeafNode::key(leaf, 0);
                while KnaMap_i32_KnaMap_i32_i32_4_4_const_iterator::op_ne(&raw const rhs_it, &raw const rhs_end)
                    && (*KnaMap_i32_KnaMap_i32_i32_4_4_const_iterator::op_arrow(&raw const rhs_it)).first < *first_k
                {
                    KnaMap_i32_KnaMap_i32_i32_4_4_const_iterator::op_inc(&raw mut rhs_it);
                }
                if KnaMap_i32_KnaMap_i32_i32_4_4_const_iterator::op_ne(&raw const rhs_it, &raw const rhs_end)
                    && KnaMap_i32_KnaMap_i32_i32_4_4_const_iterator::CurrentLeaf(&raw const rhs_it)
                        == leaf as *const KnaMap_i32_KnaMap_i32_i32_4_4_LeafNode
                    && Self::CanSkipSharedRange_1_0_0202(
                        KnaMap_i32_KnaMap_i32_i32_4_4_LeafNode::entries(leaf),
                        KnaMap_i32_KnaMap_i32_i32_4_4_LeafNode::entries(leaf).add(old_count),
                        merge,
                    )
                {
                    KnaMap_i32_KnaMap_i32_i32_4_4_const_iterator::SkipCurrentLeaf(&raw mut rhs_it);
                    new_total_size = new_total_size.wrapping_add(old_count);
                    if tree_detached {
                        Self::AppendOrCoalesceLeaf(this, out_leaves, leaf);
                    }
                    break 'next;
                }
                let write_idx = KnaMap_i32_KnaMap_i32_i32_4_4_DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_Lambda_567::maglev_call_Lambda_LeafNode_ptr_ref_bool_Lambda_ref_const_567_9c9df(&raw const process_leaf, &raw mut leaf, tree_detached && (*leaf).base.ref_count == 1, &mut KnaMap_i32_KnaMap_i32_i32_4_4_DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_Lambda_694 { ensure_detached: &raw mut ensure_detached, this_: this });
                if write_idx == 0 {
                    KnaMap_i32_KnaMap_i32_i32_4_4_DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_Lambda_662::call(
                        &raw const ensure_detached,
                    );
                    Self::Release(this, leaf as *mut KnaMap_i32_KnaMap_i32_i32_4_4_TreeNodeBase);
                    break 'next;
                }
                if write_idx < old_count {
                    for i in write_idx..old_count {
                        pair_i32_KnaMap_i32_i32_4::dtor(KnaMap_i32_KnaMap_i32_i32_4_4_LeafNode::entries(leaf).add(i));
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

impl KnaMap_u32_MockAvailableExpression_4 {
    #[inline]
    pub unsafe fn maglev_DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_KnaMap_u32_MockAvailableExpression_4_ref_Lambda_65022(
        this: *mut Self,
        rhs: *const Self,
        merge: *mut KnaMapTest_DestructivelyMergeWithNodeInfoAndAvailableExpressionFlavors_Test_TestBody_Lambda_475,
        keep_lhs_only: *mut NeverKeepLhsOnly,
    ) {
        if (*this).root_.is_null() {
            return;
        }
        if (*rhs).root_.is_null() {
            Self::clear(this);
            return;
        }
        if Self::IsSharedWith(this, rhs) && Self::maglev_CanSkipSharedRange_1_0_const_iterator_Lambda_const_iterator_const_iterator_Lambda_ref_804_0cac1(Self::begin(this), Self::end(this), merge) {
            return;
        }
        let mut rhs_it = Self::begin(rhs);
        let mut rhs_end = Self::end(rhs);
        let mut eval_entry = maglev_KnaMap_u32_MockAvailableExpression_4_DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_Lambda_551_722f1 { merge };
        let process_leaf = maglev_KnaMap_u32_MockAvailableExpression_4_DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_Lambda_567_ed913 { rhs_it: &raw mut rhs_it, rhs_end: &raw mut rhs_end, eval_entry: &raw mut eval_entry, keep_lhs_only };
        if (*(*this).root_).is_leaf {
            let mut leaf = (*this).root_ as *mut KnaMap_u32_MockAvailableExpression_4_LeafNode;
            let old_count = (*leaf).base.num_keys as usize;
            let write_idx = maglev_KnaMap_u32_MockAvailableExpression_4_DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_Lambda_567_ed913::maglev_call_Lambda_LeafNode_ptr_ref_bool_Lambda_ref_const_567_72bf5(&raw const process_leaf, &raw mut leaf, (*leaf).base.ref_count == 1, &mut maglev_KnaMap_u32_MockAvailableExpression_4_DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_Lambda_638_79bd2 { this_: this });
            if write_idx == old_count {
                return;
            }
            if write_idx == 0 {
                Self::Release(this, (*this).root_);
                (*this).root_ = std::ptr::null_mut::<KnaMap_u32_MockAvailableExpression_4_TreeNodeBase>();
                (*this).size_ = 0;
                return;
            }
            (*leaf).base.num_keys = write_idx as u16;
            (*this).size_ = write_idx as u32;
            return;
        }
        rt::local!(old_leaves, base_SmallVector_LeafNode_ptr_64_e3e59);
        base_SmallVector_LeafNode_ptr_64_e3e59::ctor(old_leaves);
        let _old_leaves = rt::guard(old_leaves);
        Self::CollectLeaves((*this).root_, old_leaves);
        rt::local!(out_leaves, base_SmallVector_LeafNode_ptr_64_e3e59);
        base_SmallVector_LeafNode_ptr_64_e3e59::ctor(out_leaves);
        let _out_leaves = rt::guard(out_leaves);
        let mut tree_detached: bool = false;
        let mut leaf_idx: usize = 0;
        let mut ensure_detached = maglev_KnaMap_u32_MockAvailableExpression_4_DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_Lambda_662_50684 { tree_detached: &raw mut tree_detached, old_leaves, this_: this, out_leaves, leaf_idx: &raw mut leaf_idx };
        let mut new_total_size: usize = 0;
        while leaf_idx < base_SmallVector_LeafNode_ptr_64_e3e59::size(old_leaves) {
            'next: {
                let mut leaf = *base_SmallVector_LeafNode_ptr_64_e3e59::op_index(old_leaves, leaf_idx);
                let old_count = (*leaf).base.num_keys as usize;
                let first_k: *const u32 = KnaMap_u32_MockAvailableExpression_4_LeafNode::key(leaf, 0);
                while KnaMap_u32_MockAvailableExpression_4_const_iterator::op_ne(&raw const rhs_it, &raw const rhs_end)
                    && (*KnaMap_u32_MockAvailableExpression_4_const_iterator::op_arrow(&raw const rhs_it)).first
                        < *first_k
                {
                    KnaMap_u32_MockAvailableExpression_4_const_iterator::op_inc(&raw mut rhs_it);
                }
                if KnaMap_u32_MockAvailableExpression_4_const_iterator::op_ne(&raw const rhs_it, &raw const rhs_end)
                    && KnaMap_u32_MockAvailableExpression_4_const_iterator::CurrentLeaf(&raw const rhs_it)
                        == leaf as *const KnaMap_u32_MockAvailableExpression_4_LeafNode
                    && Self::CanSkipSharedRange_1_0_fc71(
                        KnaMap_u32_MockAvailableExpression_4_LeafNode::entries(leaf),
                        KnaMap_u32_MockAvailableExpression_4_LeafNode::entries(leaf).add(old_count),
                        merge,
                    )
                {
                    KnaMap_u32_MockAvailableExpression_4_const_iterator::SkipCurrentLeaf(&raw mut rhs_it);
                    new_total_size = new_total_size.wrapping_add(old_count);
                    if tree_detached {
                        Self::AppendOrCoalesceLeaf(this, out_leaves, leaf);
                    }
                    break 'next;
                }
                let write_idx = maglev_KnaMap_u32_MockAvailableExpression_4_DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_Lambda_567_ed913::maglev_call_Lambda_LeafNode_ptr_ref_bool_Lambda_ref_const_567_40c96(&raw const process_leaf, &raw mut leaf, tree_detached && (*leaf).base.ref_count == 1, &mut maglev_KnaMap_u32_MockAvailableExpression_4_DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_Lambda_694_7a864 { ensure_detached: &raw mut ensure_detached, this_: this });
                if write_idx == 0 {
                    maglev_KnaMap_u32_MockAvailableExpression_4_DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_Lambda_662_50684::call(&raw const ensure_detached);
                    Self::Release(this, leaf as *mut KnaMap_u32_MockAvailableExpression_4_TreeNodeBase);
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
    pub unsafe fn maglev_DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_KnaMap_u32_MockAvailableExpression_4_ref_Lambda_a3f3f(
        this: *mut Self,
        rhs: *const Self,
        merge: *mut KnaMapTest_DestructivelyMergeWithNodeInfoAndAvailableExpressionFlavors_Test_TestBody_Lambda_489,
        keep_lhs_only: *mut NeverKeepLhsOnly,
    ) {
        if (*this).root_.is_null() {
            return;
        }
        if (*rhs).root_.is_null() {
            Self::clear(this);
            return;
        }
        if Self::IsSharedWith(this, rhs) && Self::maglev_CanSkipSharedRange_1_0_const_iterator_Lambda_const_iterator_const_iterator_Lambda_ref_804_28d00(Self::begin(this), Self::end(this), merge) {
            return;
        }
        let mut rhs_it = Self::begin(rhs);
        let mut rhs_end = Self::end(rhs);
        let mut eval_entry = maglev_KnaMap_u32_MockAvailableExpression_4_DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_Lambda_551_8f02b { merge };
        let process_leaf = maglev_KnaMap_u32_MockAvailableExpression_4_DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_Lambda_567_65a43 { rhs_it: &raw mut rhs_it, rhs_end: &raw mut rhs_end, eval_entry: &raw mut eval_entry, keep_lhs_only };
        if (*(*this).root_).is_leaf {
            let mut leaf = (*this).root_ as *mut KnaMap_u32_MockAvailableExpression_4_LeafNode;
            let old_count = (*leaf).base.num_keys as usize;
            let write_idx = maglev_KnaMap_u32_MockAvailableExpression_4_DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_Lambda_567_65a43::maglev_call_Lambda_LeafNode_ptr_ref_bool_Lambda_ref_const_567_cdd6e(&raw const process_leaf, &raw mut leaf, (*leaf).base.ref_count == 1, &mut maglev_KnaMap_u32_MockAvailableExpression_4_DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_Lambda_638_75f22 { this_: this });
            if write_idx == old_count {
                return;
            }
            if write_idx == 0 {
                Self::Release(this, (*this).root_);
                (*this).root_ = std::ptr::null_mut::<KnaMap_u32_MockAvailableExpression_4_TreeNodeBase>();
                (*this).size_ = 0;
                return;
            }
            (*leaf).base.num_keys = write_idx as u16;
            (*this).size_ = write_idx as u32;
            return;
        }
        rt::local!(old_leaves, base_SmallVector_LeafNode_ptr_64_e3e59);
        base_SmallVector_LeafNode_ptr_64_e3e59::ctor(old_leaves);
        let _old_leaves = rt::guard(old_leaves);
        Self::CollectLeaves((*this).root_, old_leaves);
        rt::local!(out_leaves, base_SmallVector_LeafNode_ptr_64_e3e59);
        base_SmallVector_LeafNode_ptr_64_e3e59::ctor(out_leaves);
        let _out_leaves = rt::guard(out_leaves);
        let mut tree_detached: bool = false;
        let mut leaf_idx: usize = 0;
        let mut ensure_detached = maglev_KnaMap_u32_MockAvailableExpression_4_DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_Lambda_662_7c208 { tree_detached: &raw mut tree_detached, old_leaves, this_: this, out_leaves, leaf_idx: &raw mut leaf_idx };
        let mut new_total_size: usize = 0;
        while leaf_idx < base_SmallVector_LeafNode_ptr_64_e3e59::size(old_leaves) {
            'next: {
                let mut leaf = *base_SmallVector_LeafNode_ptr_64_e3e59::op_index(old_leaves, leaf_idx);
                let old_count = (*leaf).base.num_keys as usize;
                let first_k: *const u32 = KnaMap_u32_MockAvailableExpression_4_LeafNode::key(leaf, 0);
                while KnaMap_u32_MockAvailableExpression_4_const_iterator::op_ne(&raw const rhs_it, &raw const rhs_end)
                    && (*KnaMap_u32_MockAvailableExpression_4_const_iterator::op_arrow(&raw const rhs_it)).first
                        < *first_k
                {
                    KnaMap_u32_MockAvailableExpression_4_const_iterator::op_inc(&raw mut rhs_it);
                }
                if KnaMap_u32_MockAvailableExpression_4_const_iterator::op_ne(&raw const rhs_it, &raw const rhs_end)
                    && KnaMap_u32_MockAvailableExpression_4_const_iterator::CurrentLeaf(&raw const rhs_it)
                        == leaf as *const KnaMap_u32_MockAvailableExpression_4_LeafNode
                    && Self::CanSkipSharedRange_1_0_9aba(
                        KnaMap_u32_MockAvailableExpression_4_LeafNode::entries(leaf),
                        KnaMap_u32_MockAvailableExpression_4_LeafNode::entries(leaf).add(old_count),
                        merge,
                    )
                {
                    KnaMap_u32_MockAvailableExpression_4_const_iterator::SkipCurrentLeaf(&raw mut rhs_it);
                    new_total_size = new_total_size.wrapping_add(old_count);
                    if tree_detached {
                        Self::AppendOrCoalesceLeaf(this, out_leaves, leaf);
                    }
                    break 'next;
                }
                let write_idx = maglev_KnaMap_u32_MockAvailableExpression_4_DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_Lambda_567_65a43::maglev_call_Lambda_LeafNode_ptr_ref_bool_Lambda_ref_const_567_be646(&raw const process_leaf, &raw mut leaf, tree_detached && (*leaf).base.ref_count == 1, &mut maglev_KnaMap_u32_MockAvailableExpression_4_DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_Lambda_694_4e682 { ensure_detached: &raw mut ensure_detached, this_: this });
                if write_idx == 0 {
                    maglev_KnaMap_u32_MockAvailableExpression_4_DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_Lambda_662_7c208::call(&raw const ensure_detached);
                    Self::Release(this, leaf as *mut KnaMap_u32_MockAvailableExpression_4_TreeNodeBase);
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
pub struct KnaMap_i32_i32_DestructivelyMergeWith_Lambda_Lambda_Lambda_537 {
    pub keep_lhs_only: *mut KnaMapTest_RunRandomizedDifferentialAgainstStdMap_KnaMap_i32_i32_Lambda_268,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct KnaMap_i32_i32_4_DestructivelyMergeWith_Lambda_Lambda_Lambda_537 {
    pub keep_lhs_only: *mut KnaMapTest_RunRandomizedDifferentialAgainstStdMap_KnaMap_i32_i32_4_Lambda_268,
}

impl KnaMap_i32_i32_4_DestructivelyMergeWith_Lambda_Lambda_Lambda_537 {
    #[inline]
    pub unsafe fn call(this: *const Self, k: *const i32, v: *mut i32) -> bool {
        !KnaMapTest_RunRandomizedDifferentialAgainstStdMap_KnaMap_i32_i32_4_Lambda_268::call(
            (*this).keep_lhs_only,
            k,
            v,
        )
    }
}

impl KnaMap_i32_i32_DestructivelyMergeWith_Lambda_Lambda_Lambda_537 {
    #[inline]
    pub unsafe fn call(this: *const Self, k: *const i32, v: *mut i32) -> bool {
        !KnaMapTest_RunRandomizedDifferentialAgainstStdMap_KnaMap_i32_i32_Lambda_268::call((*this).keep_lhs_only, k, v)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct maglev_KnaMap_u32_MockAvailableExpression_4_DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_Lambda_551_8f02b {
    pub merge: *mut KnaMapTest_DestructivelyMergeWithNodeInfoAndAvailableExpressionFlavors_Test_TestBody_Lambda_489,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct maglev_KnaMap_i32_MockNodeInfo_4_DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_Lambda_551_5b643 {
    pub merge: *mut KnaMapTest_DestructivelyMergeWithNodeInfoAndAvailableExpressionFlavors_Test_TestBody_Lambda_439,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct maglev_KnaMap_i32_MockNodeInfo_4_DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_Lambda_551_7ab15 {
    pub merge: *mut KnaMapTest_DestructivelyMergeWithNodeInfoAndAvailableExpressionFlavors_Test_TestBody_Lambda_456,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct KnaMap_i32_i32_DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_Lambda_551 {
    pub merge: *mut KnaMapTest_RunRandomizedDifferentialAgainstStdMap_KnaMap_i32_i32_Lambda_245,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct KnaMap_i32_i32_4_DestructivelyMergeWith_Lambda_Lambda_Lambda_551 {
    pub merge: *mut KnaMapTest_RunRandomizedDifferentialAgainstStdMap_KnaMap_i32_i32_4_Lambda_264,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct KnaMap_i32_i32_4_DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_Lambda_551 {
    pub merge: *mut KnaMapTest_RunRandomizedDifferentialAgainstStdMap_KnaMap_i32_i32_4_Lambda_245,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct maglev_KnaMap_u32_MockAvailableExpression_4_DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_Lambda_551_722f1 {
    pub merge: *mut KnaMapTest_DestructivelyMergeWithNodeInfoAndAvailableExpressionFlavors_Test_TestBody_Lambda_475,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct KnaMap_i32_i32_DestructivelyMergeWith_Lambda_Lambda_Lambda_551 {
    pub merge: *mut KnaMapTest_RunRandomizedDifferentialAgainstStdMap_KnaMap_i32_i32_Lambda_264,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct KnaMap_i32_i32_4_DestructivelyMergeWith_DefaultMergeFunc_0d9b_Lambda_551 {
    pub merge: *mut DefaultMergeFunc,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct KnaMap_i32_KnaMap_i32_i32_4_4_DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_Lambda_551 {
    pub merge: *mut KnaMapTest_FindConstVsMutableAndSharedInnerMapDestructiveMerge_Test_TestBody_Lambda,
}

impl KnaMap_i32_i32_4_DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_Lambda_551 {
    #[inline]
    pub unsafe fn call(this: *const Self, k: *const i32, lhs_val: *mut i32, rhs_val: *const i32) -> bool {
        let keep_value = KnaMapTest_RunRandomizedDifferentialAgainstStdMap_KnaMap_i32_i32_4_Lambda_245::call(
            (*this).merge,
            k,
            lhs_val,
            rhs_val,
        );
        keep_value
    }
}

impl KnaMap_i32_i32_4_DestructivelyMergeWith_Lambda_Lambda_Lambda_551 {
    #[inline]
    pub unsafe fn call(this: *const Self, k: *const i32, lhs_val: *mut i32, rhs_val: i32) -> bool {
        let keep_value = KnaMapTest_RunRandomizedDifferentialAgainstStdMap_KnaMap_i32_i32_4_Lambda_264::call(
            (*this).merge,
            k,
            lhs_val,
            rhs_val,
        );
        keep_value
    }
}

impl KnaMap_i32_i32_4_DestructivelyMergeWith_DefaultMergeFunc_0d9b_Lambda_551 {
    #[inline]
    pub unsafe fn call(this: *const Self, k: *const i32, lhs_val: i32, rhs_val: i32) -> bool {
        let keep_value: bool = (*(*this).merge).call_i32_i32(k, lhs_val, rhs_val);
        keep_value
    }
}

impl KnaMap_i32_i32_DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_Lambda_551 {
    #[inline]
    pub unsafe fn call(this: *const Self, k: *const i32, lhs_val: *mut i32, rhs_val: *const i32) -> bool {
        let keep_value = KnaMapTest_RunRandomizedDifferentialAgainstStdMap_KnaMap_i32_i32_Lambda_245::call(
            (*this).merge,
            k,
            lhs_val,
            rhs_val,
        );
        keep_value
    }
}

impl KnaMap_i32_i32_DestructivelyMergeWith_Lambda_Lambda_Lambda_551 {
    #[inline]
    pub unsafe fn call(this: *const Self, k: *const i32, lhs_val: *mut i32, rhs_val: i32) -> bool {
        let keep_value = KnaMapTest_RunRandomizedDifferentialAgainstStdMap_KnaMap_i32_i32_Lambda_264::call(
            (*this).merge,
            k,
            lhs_val,
            rhs_val,
        );
        keep_value
    }
}

impl maglev_KnaMap_i32_MockNodeInfo_4_DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_Lambda_551_5b643 {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        k: *const i32,
        lhs_val: *mut MockNodeInfo,
        rhs_val: *const MockNodeInfo,
    ) -> bool {
        let keep_value =
            KnaMapTest_DestructivelyMergeWithNodeInfoAndAvailableExpressionFlavors_Test_TestBody_Lambda_439::call(
                (*this).merge,
                k,
                lhs_val,
                rhs_val,
            );
        keep_value
    }
}

impl maglev_KnaMap_i32_MockNodeInfo_4_DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_Lambda_551_7ab15 {
    #[inline]
    pub unsafe fn call(this: *const Self, k: *const i32, lhs_val: MockNodeInfo, rhs_val: *const MockNodeInfo) -> bool {
        let keep_value =
            KnaMapTest_DestructivelyMergeWithNodeInfoAndAvailableExpressionFlavors_Test_TestBody_Lambda_456::call(
                (*this).merge,
                k,
                lhs_val,
                rhs_val,
            );
        keep_value
    }
}

impl KnaMap_i32_KnaMap_i32_i32_4_4_DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_Lambda_551 {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        k: *const i32,
        lhs_val: *mut KnaMap_i32_i32_4,
        rhs_val: *const KnaMap_i32_i32_4,
    ) -> bool {
        let keep_value = KnaMapTest_FindConstVsMutableAndSharedInnerMapDestructiveMerge_Test_TestBody_Lambda::call(
            (*this).merge,
            k,
            lhs_val,
            rhs_val,
        );
        keep_value
    }
}

impl maglev_KnaMap_u32_MockAvailableExpression_4_DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_Lambda_551_722f1 {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        k: *const u32,
        lhs_val: MockAvailableExpression,
        rhs_val: MockAvailableExpression,
    ) -> bool {
        let keep_value =
            KnaMapTest_DestructivelyMergeWithNodeInfoAndAvailableExpressionFlavors_Test_TestBody_Lambda_475::call(
                (*this).merge,
                k,
                lhs_val,
                rhs_val,
            );
        keep_value
    }
}

impl maglev_KnaMap_u32_MockAvailableExpression_4_DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_Lambda_551_8f02b {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        k: *const u32,
        lhs_val: MockAvailableExpression,
        rhs_val: MockAvailableExpression,
    ) -> bool {
        let keep_value =
            KnaMapTest_DestructivelyMergeWithNodeInfoAndAvailableExpressionFlavors_Test_TestBody_Lambda_489::call(
                (*this).merge,
                k,
                lhs_val,
                rhs_val,
            );
        keep_value
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct KnaMap_i32_KnaMap_i32_i32_4_4_DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_Lambda_567 {
    pub rhs_it: *mut KnaMap_i32_KnaMap_i32_i32_4_4_const_iterator,
    pub rhs_end: *mut KnaMap_i32_KnaMap_i32_i32_4_4_const_iterator,
    pub eval_entry: *mut KnaMap_i32_KnaMap_i32_i32_4_4_DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_Lambda_551,
    pub keep_lhs_only: *mut NeverKeepLhsOnly,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct maglev_KnaMap_u32_MockAvailableExpression_4_DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_Lambda_567_65a43 {
    pub rhs_it: *mut KnaMap_u32_MockAvailableExpression_4_const_iterator,
    pub rhs_end: *mut KnaMap_u32_MockAvailableExpression_4_const_iterator,
    pub eval_entry: *mut maglev_KnaMap_u32_MockAvailableExpression_4_DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_Lambda_551_8f02b,
    pub keep_lhs_only: *mut NeverKeepLhsOnly,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct maglev_KnaMap_u32_MockAvailableExpression_4_DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_Lambda_567_ed913 {
    pub rhs_it: *mut KnaMap_u32_MockAvailableExpression_4_const_iterator,
    pub rhs_end: *mut KnaMap_u32_MockAvailableExpression_4_const_iterator,
    pub eval_entry: *mut maglev_KnaMap_u32_MockAvailableExpression_4_DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_Lambda_551_722f1,
    pub keep_lhs_only: *mut NeverKeepLhsOnly,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct KnaMap_i32_i32_DestructivelyMergeWith_Lambda_Lambda_Lambda_567 {
    pub rhs_it: *mut KnaMap_i32_i32_const_iterator,
    pub rhs_end: *mut KnaMap_i32_i32_const_iterator,
    pub eval_entry: *mut KnaMap_i32_i32_DestructivelyMergeWith_Lambda_Lambda_Lambda_551,
    pub keep_lhs_only: *mut KnaMapTest_RunRandomizedDifferentialAgainstStdMap_KnaMap_i32_i32_Lambda_268,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct KnaMap_i32_i32_DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_Lambda_567 {
    pub rhs_it: *mut KnaMap_i32_i32_const_iterator,
    pub rhs_end: *mut KnaMap_i32_i32_const_iterator,
    pub eval_entry: *mut KnaMap_i32_i32_DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_Lambda_551,
    pub keep_lhs_only: *mut NeverKeepLhsOnly,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct KnaMap_i32_i32_4_DestructivelyMergeWith_Lambda_Lambda_Lambda_567 {
    pub rhs_it: *mut KnaMap_i32_i32_4_const_iterator,
    pub rhs_end: *mut KnaMap_i32_i32_4_const_iterator,
    pub eval_entry: *mut KnaMap_i32_i32_4_DestructivelyMergeWith_Lambda_Lambda_Lambda_551,
    pub keep_lhs_only: *mut KnaMapTest_RunRandomizedDifferentialAgainstStdMap_KnaMap_i32_i32_4_Lambda_268,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct KnaMap_i32_i32_4_DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_Lambda_567 {
    pub rhs_it: *mut KnaMap_i32_i32_4_const_iterator,
    pub rhs_end: *mut KnaMap_i32_i32_4_const_iterator,
    pub eval_entry: *mut KnaMap_i32_i32_4_DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_Lambda_551,
    pub keep_lhs_only: *mut NeverKeepLhsOnly,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct KnaMap_i32_i32_4_DestructivelyMergeWith_DefaultMergeFunc_0d9b_Lambda_567 {
    pub rhs_it: *mut KnaMap_i32_i32_4_const_iterator,
    pub rhs_end: *mut KnaMap_i32_i32_4_const_iterator,
    pub eval_entry: *mut KnaMap_i32_i32_4_DestructivelyMergeWith_DefaultMergeFunc_0d9b_Lambda_551,
    pub keep_lhs_only: *mut NeverKeepLhsOnly,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct maglev_KnaMap_i32_MockNodeInfo_4_DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_Lambda_567_668fc {
    pub rhs_it: *mut KnaMap_i32_MockNodeInfo_4_const_iterator,
    pub rhs_end: *mut KnaMap_i32_MockNodeInfo_4_const_iterator,
    pub eval_entry:
        *mut maglev_KnaMap_i32_MockNodeInfo_4_DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_Lambda_551_5b643,
    pub keep_lhs_only: *mut NeverKeepLhsOnly,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct maglev_KnaMap_i32_MockNodeInfo_4_DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_Lambda_567_4ff5e {
    pub rhs_it: *mut KnaMap_i32_MockNodeInfo_4_const_iterator,
    pub rhs_end: *mut KnaMap_i32_MockNodeInfo_4_const_iterator,
    pub eval_entry:
        *mut maglev_KnaMap_i32_MockNodeInfo_4_DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_Lambda_551_7ab15,
    pub keep_lhs_only: *mut NeverKeepLhsOnly,
}

impl KnaMap_i32_i32_4_DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_Lambda_567 {
    #[inline]
    pub unsafe fn maglev_call_Lambda_LeafNode_ptr_ref_bool_Lambda_ref_const_567_fe2f2(
        this: *const Self,
        leaf: *mut *mut KnaMap_i32_i32_4_LeafNode,
        mut unshared: bool,
        unshare_fn: *mut KnaMap_i32_i32_4_DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_Lambda_638,
    ) -> usize {
        let old_count = (**leaf).base.num_keys as usize;
        let mut write_idx: usize = 0;
        for i in 0..old_count {
            let k: *const i32 = KnaMap_i32_i32_4_LeafNode::key(*leaf, i);
            while KnaMap_i32_i32_4_const_iterator::op_ne((*this).rhs_it, (*this).rhs_end)
                && (*KnaMap_i32_i32_4_const_iterator::op_arrow((*this).rhs_it)).first < *k
            {
                KnaMap_i32_i32_4_const_iterator::op_inc((*this).rhs_it);
            }
            let has_rhs: bool = KnaMap_i32_i32_4_const_iterator::op_ne((*this).rhs_it, (*this).rhs_end)
                && (*KnaMap_i32_i32_4_const_iterator::op_arrow((*this).rhs_it)).first == *k;
            let rhs_val_ptr: *const i32 = if has_rhs {
                &raw const (*KnaMap_i32_i32_4_const_iterator::op_arrow((*this).rhs_it)).second
            } else {
                std::ptr::null::<i32>()
            };
            if has_rhs {
                KnaMap_i32_i32_4_const_iterator::op_inc((*this).rhs_it);
            }
            if !has_rhs {
                continue;
            }
            if !unshared {
                let mut temp_val = *KnaMap_i32_i32_4_LeafNode::value(*leaf, i);
                let keep: bool = if has_rhs {
                    KnaMap_i32_i32_4_DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_Lambda_551::call(
                        (*this).eval_entry,
                        k,
                        &raw mut temp_val,
                        rhs_val_ptr,
                    )
                } else {
                    (*(*this).keep_lhs_only).call_i32_i32(k, &raw mut temp_val)
                };
                if !keep {
                    continue;
                }
                if write_idx == i
                    && KnaMap_i32_i32_4::ValueEquals(temp_val, *KnaMap_i32_i32_4_LeafNode::value(*leaf, i))
                {
                    write_idx = write_idx.wrapping_add(1);
                    continue;
                }
                KnaMap_i32_i32_4_DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_Lambda_638::call(unshare_fn, leaf);
                unshared = true;
                if write_idx != i {
                    (*KnaMap_i32_i32_4_LeafNode::entries(*leaf).add(write_idx)).first =
                        *KnaMap_i32_i32_4_LeafNode::key(*leaf, i);
                }
                *KnaMap_i32_i32_4_LeafNode::value(*leaf, {
                    let v_1 = write_idx;
                    write_idx = v_1.wrapping_add(1);
                    v_1
                }) = temp_val;
                continue;
            }
            let keep: bool = if has_rhs {
                KnaMap_i32_i32_4_DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_Lambda_551::call(
                    (*this).eval_entry,
                    k,
                    KnaMap_i32_i32_4_LeafNode::value(*leaf, i),
                    rhs_val_ptr,
                )
            } else {
                (*(*this).keep_lhs_only).call_i32_i32(k, KnaMap_i32_i32_4_LeafNode::value(*leaf, i))
            };
            if keep {
                if write_idx != i {
                    pair_i32_i32::__Cr_op_assign_pair_i32_i32_ref_3dc85(
                        KnaMap_i32_i32_4_LeafNode::entries(*leaf).add(write_idx),
                        KnaMap_i32_i32_4_LeafNode::entries(*leaf).add(i),
                    );
                }
                write_idx = write_idx.wrapping_add(1);
            }
        }
        if !unshared && write_idx > 0 && write_idx < old_count {
            KnaMap_i32_i32_4_DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_Lambda_638::call(unshare_fn, leaf);
        }
        write_idx
    }

    #[inline]
    pub unsafe fn maglev_call_Lambda_LeafNode_ptr_ref_bool_Lambda_ref_const_567_20766(
        this: *const Self,
        leaf: *mut *mut KnaMap_i32_i32_4_LeafNode,
        mut unshared: bool,
        unshare_fn: *mut KnaMap_i32_i32_4_DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_Lambda_694,
    ) -> usize {
        let old_count = (**leaf).base.num_keys as usize;
        let mut write_idx: usize = 0;
        for i in 0..old_count {
            let k: *const i32 = KnaMap_i32_i32_4_LeafNode::key(*leaf, i);
            while KnaMap_i32_i32_4_const_iterator::op_ne((*this).rhs_it, (*this).rhs_end)
                && (*KnaMap_i32_i32_4_const_iterator::op_arrow((*this).rhs_it)).first < *k
            {
                KnaMap_i32_i32_4_const_iterator::op_inc((*this).rhs_it);
            }
            let has_rhs: bool = KnaMap_i32_i32_4_const_iterator::op_ne((*this).rhs_it, (*this).rhs_end)
                && (*KnaMap_i32_i32_4_const_iterator::op_arrow((*this).rhs_it)).first == *k;
            let rhs_val_ptr: *const i32 = if has_rhs {
                &raw const (*KnaMap_i32_i32_4_const_iterator::op_arrow((*this).rhs_it)).second
            } else {
                std::ptr::null::<i32>()
            };
            if has_rhs {
                KnaMap_i32_i32_4_const_iterator::op_inc((*this).rhs_it);
            }
            if !has_rhs {
                continue;
            }
            if !unshared {
                let mut temp_val = *KnaMap_i32_i32_4_LeafNode::value(*leaf, i);
                let keep: bool = if has_rhs {
                    KnaMap_i32_i32_4_DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_Lambda_551::call(
                        (*this).eval_entry,
                        k,
                        &raw mut temp_val,
                        rhs_val_ptr,
                    )
                } else {
                    (*(*this).keep_lhs_only).call_i32_i32(k, &raw mut temp_val)
                };
                if !keep {
                    continue;
                }
                if write_idx == i
                    && KnaMap_i32_i32_4::ValueEquals(temp_val, *KnaMap_i32_i32_4_LeafNode::value(*leaf, i))
                {
                    write_idx = write_idx.wrapping_add(1);
                    continue;
                }
                KnaMap_i32_i32_4_DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_Lambda_694::call(unshare_fn, leaf);
                unshared = true;
                if write_idx != i {
                    (*KnaMap_i32_i32_4_LeafNode::entries(*leaf).add(write_idx)).first =
                        *KnaMap_i32_i32_4_LeafNode::key(*leaf, i);
                }
                *KnaMap_i32_i32_4_LeafNode::value(*leaf, {
                    let v_1 = write_idx;
                    write_idx = v_1.wrapping_add(1);
                    v_1
                }) = temp_val;
                continue;
            }
            let keep: bool = if has_rhs {
                KnaMap_i32_i32_4_DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_Lambda_551::call(
                    (*this).eval_entry,
                    k,
                    KnaMap_i32_i32_4_LeafNode::value(*leaf, i),
                    rhs_val_ptr,
                )
            } else {
                (*(*this).keep_lhs_only).call_i32_i32(k, KnaMap_i32_i32_4_LeafNode::value(*leaf, i))
            };
            if keep {
                if write_idx != i {
                    pair_i32_i32::__Cr_op_assign_pair_i32_i32_ref_3dc85(
                        KnaMap_i32_i32_4_LeafNode::entries(*leaf).add(write_idx),
                        KnaMap_i32_i32_4_LeafNode::entries(*leaf).add(i),
                    );
                }
                write_idx = write_idx.wrapping_add(1);
            }
        }
        if !unshared && write_idx > 0 && write_idx < old_count {
            KnaMap_i32_i32_4_DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_Lambda_694::call(unshare_fn, leaf);
        }
        write_idx
    }
}

impl KnaMap_i32_i32_4_DestructivelyMergeWith_Lambda_Lambda_Lambda_567 {
    #[inline]
    pub unsafe fn maglev_call_Lambda_LeafNode_ptr_ref_bool_Lambda_ref_const_567_f93ee(
        this: *const Self,
        leaf: *mut *mut KnaMap_i32_i32_4_LeafNode,
        mut unshared: bool,
        unshare_fn: *mut KnaMap_i32_i32_4_DestructivelyMergeWith_Lambda_Lambda_Lambda_638,
    ) -> usize {
        let old_count = (**leaf).base.num_keys as usize;
        let mut write_idx: usize = 0;
        for i in 0..old_count {
            let k: *const i32 = KnaMap_i32_i32_4_LeafNode::key(*leaf, i);
            while KnaMap_i32_i32_4_const_iterator::op_ne((*this).rhs_it, (*this).rhs_end)
                && (*KnaMap_i32_i32_4_const_iterator::op_arrow((*this).rhs_it)).first < *k
            {
                KnaMap_i32_i32_4_const_iterator::op_inc((*this).rhs_it);
            }
            let has_rhs: bool = KnaMap_i32_i32_4_const_iterator::op_ne((*this).rhs_it, (*this).rhs_end)
                && (*KnaMap_i32_i32_4_const_iterator::op_arrow((*this).rhs_it)).first == *k;
            let rhs_val_ptr: *const i32 = if has_rhs {
                &raw const (*KnaMap_i32_i32_4_const_iterator::op_arrow((*this).rhs_it)).second
            } else {
                std::ptr::null::<i32>()
            };
            if has_rhs {
                KnaMap_i32_i32_4_const_iterator::op_inc((*this).rhs_it);
            }
            if !unshared {
                let mut temp_val = *KnaMap_i32_i32_4_LeafNode::value(*leaf, i);
                let keep: bool = if has_rhs {
                    KnaMap_i32_i32_4_DestructivelyMergeWith_Lambda_Lambda_Lambda_551::call(
                        (*this).eval_entry,
                        k,
                        &raw mut temp_val,
                        *rhs_val_ptr,
                    )
                } else {
                    KnaMapTest_RunRandomizedDifferentialAgainstStdMap_KnaMap_i32_i32_4_Lambda_268::call(
                        (*this).keep_lhs_only,
                        k,
                        &raw mut temp_val,
                    )
                };
                if !keep {
                    continue;
                }
                if write_idx == i
                    && KnaMap_i32_i32_4::ValueEquals(temp_val, *KnaMap_i32_i32_4_LeafNode::value(*leaf, i))
                {
                    write_idx = write_idx.wrapping_add(1);
                    continue;
                }
                KnaMap_i32_i32_4_DestructivelyMergeWith_Lambda_Lambda_Lambda_638::call(unshare_fn, leaf);
                unshared = true;
                if write_idx != i {
                    (*KnaMap_i32_i32_4_LeafNode::entries(*leaf).add(write_idx)).first =
                        *KnaMap_i32_i32_4_LeafNode::key(*leaf, i);
                }
                *KnaMap_i32_i32_4_LeafNode::value(*leaf, {
                    let v_1 = write_idx;
                    write_idx = v_1.wrapping_add(1);
                    v_1
                }) = temp_val;
                continue;
            }
            let keep: bool = if has_rhs {
                KnaMap_i32_i32_4_DestructivelyMergeWith_Lambda_Lambda_Lambda_551::call(
                    (*this).eval_entry,
                    k,
                    KnaMap_i32_i32_4_LeafNode::value(*leaf, i),
                    *rhs_val_ptr,
                )
            } else {
                KnaMapTest_RunRandomizedDifferentialAgainstStdMap_KnaMap_i32_i32_4_Lambda_268::call(
                    (*this).keep_lhs_only,
                    k,
                    KnaMap_i32_i32_4_LeafNode::value(*leaf, i),
                )
            };
            if keep {
                if write_idx != i {
                    pair_i32_i32::__Cr_op_assign_pair_i32_i32_ref_3dc85(
                        KnaMap_i32_i32_4_LeafNode::entries(*leaf).add(write_idx),
                        KnaMap_i32_i32_4_LeafNode::entries(*leaf).add(i),
                    );
                }
                write_idx = write_idx.wrapping_add(1);
            }
        }
        if !unshared && write_idx > 0 && write_idx < old_count {
            KnaMap_i32_i32_4_DestructivelyMergeWith_Lambda_Lambda_Lambda_638::call(unshare_fn, leaf);
        }
        write_idx
    }

    #[inline]
    pub unsafe fn maglev_call_Lambda_LeafNode_ptr_ref_bool_Lambda_ref_const_567_d0d3b(
        this: *const Self,
        leaf: *mut *mut KnaMap_i32_i32_4_LeafNode,
        mut unshared: bool,
        unshare_fn: *mut KnaMap_i32_i32_4_DestructivelyMergeWith_Lambda_Lambda_Lambda_694,
    ) -> usize {
        let old_count = (**leaf).base.num_keys as usize;
        let mut write_idx: usize = 0;
        for i in 0..old_count {
            let k: *const i32 = KnaMap_i32_i32_4_LeafNode::key(*leaf, i);
            while KnaMap_i32_i32_4_const_iterator::op_ne((*this).rhs_it, (*this).rhs_end)
                && (*KnaMap_i32_i32_4_const_iterator::op_arrow((*this).rhs_it)).first < *k
            {
                KnaMap_i32_i32_4_const_iterator::op_inc((*this).rhs_it);
            }
            let has_rhs: bool = KnaMap_i32_i32_4_const_iterator::op_ne((*this).rhs_it, (*this).rhs_end)
                && (*KnaMap_i32_i32_4_const_iterator::op_arrow((*this).rhs_it)).first == *k;
            let rhs_val_ptr: *const i32 = if has_rhs {
                &raw const (*KnaMap_i32_i32_4_const_iterator::op_arrow((*this).rhs_it)).second
            } else {
                std::ptr::null::<i32>()
            };
            if has_rhs {
                KnaMap_i32_i32_4_const_iterator::op_inc((*this).rhs_it);
            }
            if !unshared {
                let mut temp_val = *KnaMap_i32_i32_4_LeafNode::value(*leaf, i);
                let keep: bool = if has_rhs {
                    KnaMap_i32_i32_4_DestructivelyMergeWith_Lambda_Lambda_Lambda_551::call(
                        (*this).eval_entry,
                        k,
                        &raw mut temp_val,
                        *rhs_val_ptr,
                    )
                } else {
                    KnaMapTest_RunRandomizedDifferentialAgainstStdMap_KnaMap_i32_i32_4_Lambda_268::call(
                        (*this).keep_lhs_only,
                        k,
                        &raw mut temp_val,
                    )
                };
                if !keep {
                    continue;
                }
                if write_idx == i
                    && KnaMap_i32_i32_4::ValueEquals(temp_val, *KnaMap_i32_i32_4_LeafNode::value(*leaf, i))
                {
                    write_idx = write_idx.wrapping_add(1);
                    continue;
                }
                KnaMap_i32_i32_4_DestructivelyMergeWith_Lambda_Lambda_Lambda_694::call(unshare_fn, leaf);
                unshared = true;
                if write_idx != i {
                    (*KnaMap_i32_i32_4_LeafNode::entries(*leaf).add(write_idx)).first =
                        *KnaMap_i32_i32_4_LeafNode::key(*leaf, i);
                }
                *KnaMap_i32_i32_4_LeafNode::value(*leaf, {
                    let v_1 = write_idx;
                    write_idx = v_1.wrapping_add(1);
                    v_1
                }) = temp_val;
                continue;
            }
            let keep: bool = if has_rhs {
                KnaMap_i32_i32_4_DestructivelyMergeWith_Lambda_Lambda_Lambda_551::call(
                    (*this).eval_entry,
                    k,
                    KnaMap_i32_i32_4_LeafNode::value(*leaf, i),
                    *rhs_val_ptr,
                )
            } else {
                KnaMapTest_RunRandomizedDifferentialAgainstStdMap_KnaMap_i32_i32_4_Lambda_268::call(
                    (*this).keep_lhs_only,
                    k,
                    KnaMap_i32_i32_4_LeafNode::value(*leaf, i),
                )
            };
            if keep {
                if write_idx != i {
                    pair_i32_i32::__Cr_op_assign_pair_i32_i32_ref_3dc85(
                        KnaMap_i32_i32_4_LeafNode::entries(*leaf).add(write_idx),
                        KnaMap_i32_i32_4_LeafNode::entries(*leaf).add(i),
                    );
                }
                write_idx = write_idx.wrapping_add(1);
            }
        }
        if !unshared && write_idx > 0 && write_idx < old_count {
            KnaMap_i32_i32_4_DestructivelyMergeWith_Lambda_Lambda_Lambda_694::call(unshare_fn, leaf);
        }
        write_idx
    }
}

impl KnaMap_i32_i32_4_DestructivelyMergeWith_DefaultMergeFunc_0d9b_Lambda_567 {
    #[inline]
    pub unsafe fn maglev_call_Lambda_LeafNode_ptr_ref_bool_Lambda_ref_const_567_04477(
        this: *const Self,
        leaf: *mut *mut KnaMap_i32_i32_4_LeafNode,
        mut unshared: bool,
        unshare_fn: *mut KnaMap_i32_i32_4_DestructivelyMergeWith_DefaultMergeFunc_0d9b_Lambda_638,
    ) -> usize {
        let old_count = (**leaf).base.num_keys as usize;
        let mut write_idx: usize = 0;
        for i in 0..old_count {
            let k: *const i32 = KnaMap_i32_i32_4_LeafNode::key(*leaf, i);
            while KnaMap_i32_i32_4_const_iterator::op_ne((*this).rhs_it, (*this).rhs_end)
                && (*KnaMap_i32_i32_4_const_iterator::op_arrow((*this).rhs_it)).first < *k
            {
                KnaMap_i32_i32_4_const_iterator::op_inc((*this).rhs_it);
            }
            let has_rhs: bool = KnaMap_i32_i32_4_const_iterator::op_ne((*this).rhs_it, (*this).rhs_end)
                && (*KnaMap_i32_i32_4_const_iterator::op_arrow((*this).rhs_it)).first == *k;
            let rhs_val_ptr: *const i32 = if has_rhs {
                &raw const (*KnaMap_i32_i32_4_const_iterator::op_arrow((*this).rhs_it)).second
            } else {
                std::ptr::null::<i32>()
            };
            if has_rhs {
                KnaMap_i32_i32_4_const_iterator::op_inc((*this).rhs_it);
            }
            if !has_rhs {
                continue;
            }
            if !unshared {
                let mut temp_val = *KnaMap_i32_i32_4_LeafNode::value(*leaf, i);
                let keep: bool = if has_rhs {
                    KnaMap_i32_i32_4_DestructivelyMergeWith_DefaultMergeFunc_0d9b_Lambda_551::call(
                        (*this).eval_entry,
                        k,
                        temp_val,
                        *rhs_val_ptr,
                    )
                } else {
                    (*(*this).keep_lhs_only).call_i32_i32(k, &raw mut temp_val)
                };
                if !keep {
                    continue;
                }
                if write_idx == i
                    && KnaMap_i32_i32_4::ValueEquals(temp_val, *KnaMap_i32_i32_4_LeafNode::value(*leaf, i))
                {
                    write_idx = write_idx.wrapping_add(1);
                    continue;
                }
                KnaMap_i32_i32_4_DestructivelyMergeWith_DefaultMergeFunc_0d9b_Lambda_638::call(unshare_fn, leaf);
                unshared = true;
                if write_idx != i {
                    (*KnaMap_i32_i32_4_LeafNode::entries(*leaf).add(write_idx)).first =
                        *KnaMap_i32_i32_4_LeafNode::key(*leaf, i);
                }
                *KnaMap_i32_i32_4_LeafNode::value(*leaf, {
                    let v_1 = write_idx;
                    write_idx = v_1.wrapping_add(1);
                    v_1
                }) = temp_val;
                continue;
            }
            let keep: bool = if has_rhs {
                KnaMap_i32_i32_4_DestructivelyMergeWith_DefaultMergeFunc_0d9b_Lambda_551::call(
                    (*this).eval_entry,
                    k,
                    *KnaMap_i32_i32_4_LeafNode::value(*leaf, i),
                    *rhs_val_ptr,
                )
            } else {
                (*(*this).keep_lhs_only).call_i32_i32(k, KnaMap_i32_i32_4_LeafNode::value(*leaf, i))
            };
            if keep {
                if write_idx != i {
                    pair_i32_i32::__Cr_op_assign_pair_i32_i32_ref_3dc85(
                        KnaMap_i32_i32_4_LeafNode::entries(*leaf).add(write_idx),
                        KnaMap_i32_i32_4_LeafNode::entries(*leaf).add(i),
                    );
                }
                write_idx = write_idx.wrapping_add(1);
            }
        }
        if !unshared && write_idx > 0 && write_idx < old_count {
            KnaMap_i32_i32_4_DestructivelyMergeWith_DefaultMergeFunc_0d9b_Lambda_638::call(unshare_fn, leaf);
        }
        write_idx
    }

    #[inline]
    pub unsafe fn maglev_call_Lambda_LeafNode_ptr_ref_bool_Lambda_ref_const_567_28695(
        this: *const Self,
        leaf: *mut *mut KnaMap_i32_i32_4_LeafNode,
        mut unshared: bool,
        unshare_fn: *mut KnaMap_i32_i32_4_DestructivelyMergeWith_DefaultMergeFunc_0d9b_Lambda_694,
    ) -> usize {
        let old_count = (**leaf).base.num_keys as usize;
        let mut write_idx: usize = 0;
        for i in 0..old_count {
            let k: *const i32 = KnaMap_i32_i32_4_LeafNode::key(*leaf, i);
            while KnaMap_i32_i32_4_const_iterator::op_ne((*this).rhs_it, (*this).rhs_end)
                && (*KnaMap_i32_i32_4_const_iterator::op_arrow((*this).rhs_it)).first < *k
            {
                KnaMap_i32_i32_4_const_iterator::op_inc((*this).rhs_it);
            }
            let has_rhs: bool = KnaMap_i32_i32_4_const_iterator::op_ne((*this).rhs_it, (*this).rhs_end)
                && (*KnaMap_i32_i32_4_const_iterator::op_arrow((*this).rhs_it)).first == *k;
            let rhs_val_ptr: *const i32 = if has_rhs {
                &raw const (*KnaMap_i32_i32_4_const_iterator::op_arrow((*this).rhs_it)).second
            } else {
                std::ptr::null::<i32>()
            };
            if has_rhs {
                KnaMap_i32_i32_4_const_iterator::op_inc((*this).rhs_it);
            }
            if !has_rhs {
                continue;
            }
            if !unshared {
                let mut temp_val = *KnaMap_i32_i32_4_LeafNode::value(*leaf, i);
                let keep: bool = if has_rhs {
                    KnaMap_i32_i32_4_DestructivelyMergeWith_DefaultMergeFunc_0d9b_Lambda_551::call(
                        (*this).eval_entry,
                        k,
                        temp_val,
                        *rhs_val_ptr,
                    )
                } else {
                    (*(*this).keep_lhs_only).call_i32_i32(k, &raw mut temp_val)
                };
                if !keep {
                    continue;
                }
                if write_idx == i
                    && KnaMap_i32_i32_4::ValueEquals(temp_val, *KnaMap_i32_i32_4_LeafNode::value(*leaf, i))
                {
                    write_idx = write_idx.wrapping_add(1);
                    continue;
                }
                KnaMap_i32_i32_4_DestructivelyMergeWith_DefaultMergeFunc_0d9b_Lambda_694::call(unshare_fn, leaf);
                unshared = true;
                if write_idx != i {
                    (*KnaMap_i32_i32_4_LeafNode::entries(*leaf).add(write_idx)).first =
                        *KnaMap_i32_i32_4_LeafNode::key(*leaf, i);
                }
                *KnaMap_i32_i32_4_LeafNode::value(*leaf, {
                    let v_1 = write_idx;
                    write_idx = v_1.wrapping_add(1);
                    v_1
                }) = temp_val;
                continue;
            }
            let keep: bool = if has_rhs {
                KnaMap_i32_i32_4_DestructivelyMergeWith_DefaultMergeFunc_0d9b_Lambda_551::call(
                    (*this).eval_entry,
                    k,
                    *KnaMap_i32_i32_4_LeafNode::value(*leaf, i),
                    *rhs_val_ptr,
                )
            } else {
                (*(*this).keep_lhs_only).call_i32_i32(k, KnaMap_i32_i32_4_LeafNode::value(*leaf, i))
            };
            if keep {
                if write_idx != i {
                    pair_i32_i32::__Cr_op_assign_pair_i32_i32_ref_3dc85(
                        KnaMap_i32_i32_4_LeafNode::entries(*leaf).add(write_idx),
                        KnaMap_i32_i32_4_LeafNode::entries(*leaf).add(i),
                    );
                }
                write_idx = write_idx.wrapping_add(1);
            }
        }
        if !unshared && write_idx > 0 && write_idx < old_count {
            KnaMap_i32_i32_4_DestructivelyMergeWith_DefaultMergeFunc_0d9b_Lambda_694::call(unshare_fn, leaf);
        }
        write_idx
    }
}

impl KnaMap_i32_i32_DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_Lambda_567 {
    #[inline]
    pub unsafe fn maglev_call_Lambda_LeafNode_ptr_ref_bool_Lambda_ref_const_567_3cc9b(
        this: *const Self,
        leaf: *mut *mut KnaMap_i32_i32_LeafNode,
        mut unshared: bool,
        unshare_fn: *mut KnaMap_i32_i32_DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_Lambda_638,
    ) -> usize {
        let old_count = (**leaf).base.num_keys as usize;
        let mut write_idx: usize = 0;
        for i in 0..old_count {
            let k: *const i32 = KnaMap_i32_i32_LeafNode::key(*leaf, i);
            while KnaMap_i32_i32_const_iterator::op_ne((*this).rhs_it, (*this).rhs_end)
                && (*KnaMap_i32_i32_const_iterator::op_arrow((*this).rhs_it)).first < *k
            {
                KnaMap_i32_i32_const_iterator::op_inc((*this).rhs_it);
            }
            let has_rhs: bool = KnaMap_i32_i32_const_iterator::op_ne((*this).rhs_it, (*this).rhs_end)
                && (*KnaMap_i32_i32_const_iterator::op_arrow((*this).rhs_it)).first == *k;
            let rhs_val_ptr: *const i32 = if has_rhs {
                &raw const (*KnaMap_i32_i32_const_iterator::op_arrow((*this).rhs_it)).second
            } else {
                std::ptr::null::<i32>()
            };
            if has_rhs {
                KnaMap_i32_i32_const_iterator::op_inc((*this).rhs_it);
            }
            if !has_rhs {
                continue;
            }
            if !unshared {
                let mut temp_val = *KnaMap_i32_i32_LeafNode::value(*leaf, i);
                let keep: bool = if has_rhs {
                    KnaMap_i32_i32_DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_Lambda_551::call(
                        (*this).eval_entry,
                        k,
                        &raw mut temp_val,
                        rhs_val_ptr,
                    )
                } else {
                    (*(*this).keep_lhs_only).call_i32_i32(k, &raw mut temp_val)
                };
                if !keep {
                    continue;
                }
                if write_idx == i && KnaMap_i32_i32::ValueEquals(temp_val, *KnaMap_i32_i32_LeafNode::value(*leaf, i)) {
                    write_idx = write_idx.wrapping_add(1);
                    continue;
                }
                KnaMap_i32_i32_DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_Lambda_638::call(unshare_fn, leaf);
                unshared = true;
                if write_idx != i {
                    (*KnaMap_i32_i32_LeafNode::entries(*leaf).add(write_idx)).first =
                        *KnaMap_i32_i32_LeafNode::key(*leaf, i);
                }
                *KnaMap_i32_i32_LeafNode::value(*leaf, {
                    let v_1 = write_idx;
                    write_idx = v_1.wrapping_add(1);
                    v_1
                }) = temp_val;
                continue;
            }
            let keep: bool = if has_rhs {
                KnaMap_i32_i32_DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_Lambda_551::call(
                    (*this).eval_entry,
                    k,
                    KnaMap_i32_i32_LeafNode::value(*leaf, i),
                    rhs_val_ptr,
                )
            } else {
                (*(*this).keep_lhs_only).call_i32_i32(k, KnaMap_i32_i32_LeafNode::value(*leaf, i))
            };
            if keep {
                if write_idx != i {
                    pair_i32_i32::__Cr_op_assign_pair_i32_i32_ref_3dc85(
                        KnaMap_i32_i32_LeafNode::entries(*leaf).add(write_idx),
                        KnaMap_i32_i32_LeafNode::entries(*leaf).add(i),
                    );
                }
                write_idx = write_idx.wrapping_add(1);
            }
        }
        if !unshared && write_idx > 0 && write_idx < old_count {
            KnaMap_i32_i32_DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_Lambda_638::call(unshare_fn, leaf);
        }
        write_idx
    }

    #[inline]
    pub unsafe fn maglev_call_Lambda_LeafNode_ptr_ref_bool_Lambda_ref_const_567_9bbe7(
        this: *const Self,
        leaf: *mut *mut KnaMap_i32_i32_LeafNode,
        mut unshared: bool,
        unshare_fn: *mut KnaMap_i32_i32_DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_Lambda_694,
    ) -> usize {
        let old_count = (**leaf).base.num_keys as usize;
        let mut write_idx: usize = 0;
        for i in 0..old_count {
            let k: *const i32 = KnaMap_i32_i32_LeafNode::key(*leaf, i);
            while KnaMap_i32_i32_const_iterator::op_ne((*this).rhs_it, (*this).rhs_end)
                && (*KnaMap_i32_i32_const_iterator::op_arrow((*this).rhs_it)).first < *k
            {
                KnaMap_i32_i32_const_iterator::op_inc((*this).rhs_it);
            }
            let has_rhs: bool = KnaMap_i32_i32_const_iterator::op_ne((*this).rhs_it, (*this).rhs_end)
                && (*KnaMap_i32_i32_const_iterator::op_arrow((*this).rhs_it)).first == *k;
            let rhs_val_ptr: *const i32 = if has_rhs {
                &raw const (*KnaMap_i32_i32_const_iterator::op_arrow((*this).rhs_it)).second
            } else {
                std::ptr::null::<i32>()
            };
            if has_rhs {
                KnaMap_i32_i32_const_iterator::op_inc((*this).rhs_it);
            }
            if !has_rhs {
                continue;
            }
            if !unshared {
                let mut temp_val = *KnaMap_i32_i32_LeafNode::value(*leaf, i);
                let keep: bool = if has_rhs {
                    KnaMap_i32_i32_DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_Lambda_551::call(
                        (*this).eval_entry,
                        k,
                        &raw mut temp_val,
                        rhs_val_ptr,
                    )
                } else {
                    (*(*this).keep_lhs_only).call_i32_i32(k, &raw mut temp_val)
                };
                if !keep {
                    continue;
                }
                if write_idx == i && KnaMap_i32_i32::ValueEquals(temp_val, *KnaMap_i32_i32_LeafNode::value(*leaf, i)) {
                    write_idx = write_idx.wrapping_add(1);
                    continue;
                }
                KnaMap_i32_i32_DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_Lambda_694::call(unshare_fn, leaf);
                unshared = true;
                if write_idx != i {
                    (*KnaMap_i32_i32_LeafNode::entries(*leaf).add(write_idx)).first =
                        *KnaMap_i32_i32_LeafNode::key(*leaf, i);
                }
                *KnaMap_i32_i32_LeafNode::value(*leaf, {
                    let v_1 = write_idx;
                    write_idx = v_1.wrapping_add(1);
                    v_1
                }) = temp_val;
                continue;
            }
            let keep: bool = if has_rhs {
                KnaMap_i32_i32_DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_Lambda_551::call(
                    (*this).eval_entry,
                    k,
                    KnaMap_i32_i32_LeafNode::value(*leaf, i),
                    rhs_val_ptr,
                )
            } else {
                (*(*this).keep_lhs_only).call_i32_i32(k, KnaMap_i32_i32_LeafNode::value(*leaf, i))
            };
            if keep {
                if write_idx != i {
                    pair_i32_i32::__Cr_op_assign_pair_i32_i32_ref_3dc85(
                        KnaMap_i32_i32_LeafNode::entries(*leaf).add(write_idx),
                        KnaMap_i32_i32_LeafNode::entries(*leaf).add(i),
                    );
                }
                write_idx = write_idx.wrapping_add(1);
            }
        }
        if !unshared && write_idx > 0 && write_idx < old_count {
            KnaMap_i32_i32_DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_Lambda_694::call(unshare_fn, leaf);
        }
        write_idx
    }
}

impl KnaMap_i32_i32_DestructivelyMergeWith_Lambda_Lambda_Lambda_567 {
    #[inline]
    pub unsafe fn maglev_call_Lambda_LeafNode_ptr_ref_bool_Lambda_ref_const_567_39fa1(
        this: *const Self,
        leaf: *mut *mut KnaMap_i32_i32_LeafNode,
        mut unshared: bool,
        unshare_fn: *mut KnaMap_i32_i32_DestructivelyMergeWith_Lambda_Lambda_Lambda_638,
    ) -> usize {
        let old_count = (**leaf).base.num_keys as usize;
        let mut write_idx: usize = 0;
        for i in 0..old_count {
            let k: *const i32 = KnaMap_i32_i32_LeafNode::key(*leaf, i);
            while KnaMap_i32_i32_const_iterator::op_ne((*this).rhs_it, (*this).rhs_end)
                && (*KnaMap_i32_i32_const_iterator::op_arrow((*this).rhs_it)).first < *k
            {
                KnaMap_i32_i32_const_iterator::op_inc((*this).rhs_it);
            }
            let has_rhs: bool = KnaMap_i32_i32_const_iterator::op_ne((*this).rhs_it, (*this).rhs_end)
                && (*KnaMap_i32_i32_const_iterator::op_arrow((*this).rhs_it)).first == *k;
            let rhs_val_ptr: *const i32 = if has_rhs {
                &raw const (*KnaMap_i32_i32_const_iterator::op_arrow((*this).rhs_it)).second
            } else {
                std::ptr::null::<i32>()
            };
            if has_rhs {
                KnaMap_i32_i32_const_iterator::op_inc((*this).rhs_it);
            }
            if !unshared {
                let mut temp_val = *KnaMap_i32_i32_LeafNode::value(*leaf, i);
                let keep: bool = if has_rhs {
                    KnaMap_i32_i32_DestructivelyMergeWith_Lambda_Lambda_Lambda_551::call(
                        (*this).eval_entry,
                        k,
                        &raw mut temp_val,
                        *rhs_val_ptr,
                    )
                } else {
                    KnaMapTest_RunRandomizedDifferentialAgainstStdMap_KnaMap_i32_i32_Lambda_268::call(
                        (*this).keep_lhs_only,
                        k,
                        &raw mut temp_val,
                    )
                };
                if !keep {
                    continue;
                }
                if write_idx == i && KnaMap_i32_i32::ValueEquals(temp_val, *KnaMap_i32_i32_LeafNode::value(*leaf, i)) {
                    write_idx = write_idx.wrapping_add(1);
                    continue;
                }
                KnaMap_i32_i32_DestructivelyMergeWith_Lambda_Lambda_Lambda_638::call(unshare_fn, leaf);
                unshared = true;
                if write_idx != i {
                    (*KnaMap_i32_i32_LeafNode::entries(*leaf).add(write_idx)).first =
                        *KnaMap_i32_i32_LeafNode::key(*leaf, i);
                }
                *KnaMap_i32_i32_LeafNode::value(*leaf, {
                    let v_1 = write_idx;
                    write_idx = v_1.wrapping_add(1);
                    v_1
                }) = temp_val;
                continue;
            }
            let keep: bool = if has_rhs {
                KnaMap_i32_i32_DestructivelyMergeWith_Lambda_Lambda_Lambda_551::call(
                    (*this).eval_entry,
                    k,
                    KnaMap_i32_i32_LeafNode::value(*leaf, i),
                    *rhs_val_ptr,
                )
            } else {
                KnaMapTest_RunRandomizedDifferentialAgainstStdMap_KnaMap_i32_i32_Lambda_268::call(
                    (*this).keep_lhs_only,
                    k,
                    KnaMap_i32_i32_LeafNode::value(*leaf, i),
                )
            };
            if keep {
                if write_idx != i {
                    pair_i32_i32::__Cr_op_assign_pair_i32_i32_ref_3dc85(
                        KnaMap_i32_i32_LeafNode::entries(*leaf).add(write_idx),
                        KnaMap_i32_i32_LeafNode::entries(*leaf).add(i),
                    );
                }
                write_idx = write_idx.wrapping_add(1);
            }
        }
        if !unshared && write_idx > 0 && write_idx < old_count {
            KnaMap_i32_i32_DestructivelyMergeWith_Lambda_Lambda_Lambda_638::call(unshare_fn, leaf);
        }
        write_idx
    }

    #[inline]
    pub unsafe fn maglev_call_Lambda_LeafNode_ptr_ref_bool_Lambda_ref_const_567_a26a1(
        this: *const Self,
        leaf: *mut *mut KnaMap_i32_i32_LeafNode,
        mut unshared: bool,
        unshare_fn: *mut KnaMap_i32_i32_DestructivelyMergeWith_Lambda_Lambda_Lambda_694,
    ) -> usize {
        let old_count = (**leaf).base.num_keys as usize;
        let mut write_idx: usize = 0;
        for i in 0..old_count {
            let k: *const i32 = KnaMap_i32_i32_LeafNode::key(*leaf, i);
            while KnaMap_i32_i32_const_iterator::op_ne((*this).rhs_it, (*this).rhs_end)
                && (*KnaMap_i32_i32_const_iterator::op_arrow((*this).rhs_it)).first < *k
            {
                KnaMap_i32_i32_const_iterator::op_inc((*this).rhs_it);
            }
            let has_rhs: bool = KnaMap_i32_i32_const_iterator::op_ne((*this).rhs_it, (*this).rhs_end)
                && (*KnaMap_i32_i32_const_iterator::op_arrow((*this).rhs_it)).first == *k;
            let rhs_val_ptr: *const i32 = if has_rhs {
                &raw const (*KnaMap_i32_i32_const_iterator::op_arrow((*this).rhs_it)).second
            } else {
                std::ptr::null::<i32>()
            };
            if has_rhs {
                KnaMap_i32_i32_const_iterator::op_inc((*this).rhs_it);
            }
            if !unshared {
                let mut temp_val = *KnaMap_i32_i32_LeafNode::value(*leaf, i);
                let keep: bool = if has_rhs {
                    KnaMap_i32_i32_DestructivelyMergeWith_Lambda_Lambda_Lambda_551::call(
                        (*this).eval_entry,
                        k,
                        &raw mut temp_val,
                        *rhs_val_ptr,
                    )
                } else {
                    KnaMapTest_RunRandomizedDifferentialAgainstStdMap_KnaMap_i32_i32_Lambda_268::call(
                        (*this).keep_lhs_only,
                        k,
                        &raw mut temp_val,
                    )
                };
                if !keep {
                    continue;
                }
                if write_idx == i && KnaMap_i32_i32::ValueEquals(temp_val, *KnaMap_i32_i32_LeafNode::value(*leaf, i)) {
                    write_idx = write_idx.wrapping_add(1);
                    continue;
                }
                KnaMap_i32_i32_DestructivelyMergeWith_Lambda_Lambda_Lambda_694::call(unshare_fn, leaf);
                unshared = true;
                if write_idx != i {
                    (*KnaMap_i32_i32_LeafNode::entries(*leaf).add(write_idx)).first =
                        *KnaMap_i32_i32_LeafNode::key(*leaf, i);
                }
                *KnaMap_i32_i32_LeafNode::value(*leaf, {
                    let v_1 = write_idx;
                    write_idx = v_1.wrapping_add(1);
                    v_1
                }) = temp_val;
                continue;
            }
            let keep: bool = if has_rhs {
                KnaMap_i32_i32_DestructivelyMergeWith_Lambda_Lambda_Lambda_551::call(
                    (*this).eval_entry,
                    k,
                    KnaMap_i32_i32_LeafNode::value(*leaf, i),
                    *rhs_val_ptr,
                )
            } else {
                KnaMapTest_RunRandomizedDifferentialAgainstStdMap_KnaMap_i32_i32_Lambda_268::call(
                    (*this).keep_lhs_only,
                    k,
                    KnaMap_i32_i32_LeafNode::value(*leaf, i),
                )
            };
            if keep {
                if write_idx != i {
                    pair_i32_i32::__Cr_op_assign_pair_i32_i32_ref_3dc85(
                        KnaMap_i32_i32_LeafNode::entries(*leaf).add(write_idx),
                        KnaMap_i32_i32_LeafNode::entries(*leaf).add(i),
                    );
                }
                write_idx = write_idx.wrapping_add(1);
            }
        }
        if !unshared && write_idx > 0 && write_idx < old_count {
            KnaMap_i32_i32_DestructivelyMergeWith_Lambda_Lambda_Lambda_694::call(unshare_fn, leaf);
        }
        write_idx
    }
}

impl maglev_KnaMap_i32_MockNodeInfo_4_DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_Lambda_567_668fc {
    #[inline]
    pub unsafe fn maglev_call_Lambda_LeafNode_ptr_ref_bool_Lambda_ref_const_567_41824(
        this: *const Self,
        leaf: *mut *mut KnaMap_i32_MockNodeInfo_4_LeafNode,
        mut unshared: bool,
        unshare_fn: *mut maglev_KnaMap_i32_MockNodeInfo_4_DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_Lambda_638_9abc1,
    ) -> usize {
        let old_count = (**leaf).base.num_keys as usize;
        let mut write_idx: usize = 0;
        for i in 0..old_count {
            let k: *const i32 = KnaMap_i32_MockNodeInfo_4_LeafNode::key(*leaf, i);
            while KnaMap_i32_MockNodeInfo_4_const_iterator::op_ne((*this).rhs_it, (*this).rhs_end)
                && (*KnaMap_i32_MockNodeInfo_4_const_iterator::op_arrow((*this).rhs_it)).first < *k
            {
                KnaMap_i32_MockNodeInfo_4_const_iterator::op_inc((*this).rhs_it);
            }
            let has_rhs: bool = KnaMap_i32_MockNodeInfo_4_const_iterator::op_ne((*this).rhs_it, (*this).rhs_end)
                && (*KnaMap_i32_MockNodeInfo_4_const_iterator::op_arrow((*this).rhs_it)).first == *k;
            let rhs_val_ptr: *const MockNodeInfo = if has_rhs {
                &raw const (*KnaMap_i32_MockNodeInfo_4_const_iterator::op_arrow((*this).rhs_it)).second
            } else {
                std::ptr::null::<MockNodeInfo>()
            };
            if has_rhs {
                KnaMap_i32_MockNodeInfo_4_const_iterator::op_inc((*this).rhs_it);
            }
            if !has_rhs {
                continue;
            }
            if !unshared {
                let mut temp_val = *KnaMap_i32_MockNodeInfo_4_LeafNode::value(*leaf, i);
                let keep: bool = if has_rhs {
                    maglev_KnaMap_i32_MockNodeInfo_4_DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_Lambda_551_5b643::call((*this).eval_entry, k, &raw mut temp_val, rhs_val_ptr)
                } else {
                    (*(*this).keep_lhs_only).call_i32_MockNodeInfo(k, &raw mut temp_val)
                };
                if !keep {
                    continue;
                }
                if write_idx == i
                    && KnaMap_i32_MockNodeInfo_4::ValueEquals(
                        temp_val,
                        *KnaMap_i32_MockNodeInfo_4_LeafNode::value(*leaf, i),
                    )
                {
                    write_idx = write_idx.wrapping_add(1);
                    continue;
                }
                maglev_KnaMap_i32_MockNodeInfo_4_DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_Lambda_638_9abc1::call(
                    unshare_fn, leaf,
                );
                unshared = true;
                if write_idx != i {
                    (*KnaMap_i32_MockNodeInfo_4_LeafNode::entries(*leaf).add(write_idx)).first =
                        *KnaMap_i32_MockNodeInfo_4_LeafNode::key(*leaf, i);
                }
                MockNodeInfo::op_assign(KnaMap_i32_MockNodeInfo_4_LeafNode::value(*leaf, write_idx), &raw mut temp_val);
                write_idx = write_idx.wrapping_add(1);
                continue;
            }
            let keep: bool = if has_rhs {
                maglev_KnaMap_i32_MockNodeInfo_4_DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_Lambda_551_5b643::call(
                    (*this).eval_entry,
                    k,
                    KnaMap_i32_MockNodeInfo_4_LeafNode::value(*leaf, i),
                    rhs_val_ptr,
                )
            } else {
                (*(*this).keep_lhs_only).call_i32_MockNodeInfo(k, KnaMap_i32_MockNodeInfo_4_LeafNode::value(*leaf, i))
            };
            if keep {
                if write_idx != i {
                    pair_i32_MockNodeInfo::op_assign(
                        KnaMap_i32_MockNodeInfo_4_LeafNode::entries(*leaf).add(write_idx),
                        KnaMap_i32_MockNodeInfo_4_LeafNode::entries(*leaf).add(i),
                    );
                }
                write_idx = write_idx.wrapping_add(1);
            }
        }
        if !unshared && write_idx > 0 && write_idx < old_count {
            maglev_KnaMap_i32_MockNodeInfo_4_DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_Lambda_638_9abc1::call(
                unshare_fn, leaf,
            );
        }
        write_idx
    }

    #[inline]
    pub unsafe fn maglev_call_Lambda_LeafNode_ptr_ref_bool_Lambda_ref_const_567_75547(
        this: *const Self,
        leaf: *mut *mut KnaMap_i32_MockNodeInfo_4_LeafNode,
        mut unshared: bool,
        unshare_fn: *mut maglev_KnaMap_i32_MockNodeInfo_4_DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_Lambda_694_6f5e3,
    ) -> usize {
        let old_count = (**leaf).base.num_keys as usize;
        let mut write_idx: usize = 0;
        for i in 0..old_count {
            let k: *const i32 = KnaMap_i32_MockNodeInfo_4_LeafNode::key(*leaf, i);
            while KnaMap_i32_MockNodeInfo_4_const_iterator::op_ne((*this).rhs_it, (*this).rhs_end)
                && (*KnaMap_i32_MockNodeInfo_4_const_iterator::op_arrow((*this).rhs_it)).first < *k
            {
                KnaMap_i32_MockNodeInfo_4_const_iterator::op_inc((*this).rhs_it);
            }
            let has_rhs: bool = KnaMap_i32_MockNodeInfo_4_const_iterator::op_ne((*this).rhs_it, (*this).rhs_end)
                && (*KnaMap_i32_MockNodeInfo_4_const_iterator::op_arrow((*this).rhs_it)).first == *k;
            let rhs_val_ptr: *const MockNodeInfo = if has_rhs {
                &raw const (*KnaMap_i32_MockNodeInfo_4_const_iterator::op_arrow((*this).rhs_it)).second
            } else {
                std::ptr::null::<MockNodeInfo>()
            };
            if has_rhs {
                KnaMap_i32_MockNodeInfo_4_const_iterator::op_inc((*this).rhs_it);
            }
            if !has_rhs {
                continue;
            }
            if !unshared {
                let mut temp_val = *KnaMap_i32_MockNodeInfo_4_LeafNode::value(*leaf, i);
                let keep: bool = if has_rhs {
                    maglev_KnaMap_i32_MockNodeInfo_4_DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_Lambda_551_5b643::call((*this).eval_entry, k, &raw mut temp_val, rhs_val_ptr)
                } else {
                    (*(*this).keep_lhs_only).call_i32_MockNodeInfo(k, &raw mut temp_val)
                };
                if !keep {
                    continue;
                }
                if write_idx == i
                    && KnaMap_i32_MockNodeInfo_4::ValueEquals(
                        temp_val,
                        *KnaMap_i32_MockNodeInfo_4_LeafNode::value(*leaf, i),
                    )
                {
                    write_idx = write_idx.wrapping_add(1);
                    continue;
                }
                maglev_KnaMap_i32_MockNodeInfo_4_DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_Lambda_694_6f5e3::call(
                    unshare_fn, leaf,
                );
                unshared = true;
                if write_idx != i {
                    (*KnaMap_i32_MockNodeInfo_4_LeafNode::entries(*leaf).add(write_idx)).first =
                        *KnaMap_i32_MockNodeInfo_4_LeafNode::key(*leaf, i);
                }
                MockNodeInfo::op_assign(KnaMap_i32_MockNodeInfo_4_LeafNode::value(*leaf, write_idx), &raw mut temp_val);
                write_idx = write_idx.wrapping_add(1);
                continue;
            }
            let keep: bool = if has_rhs {
                maglev_KnaMap_i32_MockNodeInfo_4_DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_Lambda_551_5b643::call(
                    (*this).eval_entry,
                    k,
                    KnaMap_i32_MockNodeInfo_4_LeafNode::value(*leaf, i),
                    rhs_val_ptr,
                )
            } else {
                (*(*this).keep_lhs_only).call_i32_MockNodeInfo(k, KnaMap_i32_MockNodeInfo_4_LeafNode::value(*leaf, i))
            };
            if keep {
                if write_idx != i {
                    pair_i32_MockNodeInfo::op_assign(
                        KnaMap_i32_MockNodeInfo_4_LeafNode::entries(*leaf).add(write_idx),
                        KnaMap_i32_MockNodeInfo_4_LeafNode::entries(*leaf).add(i),
                    );
                }
                write_idx = write_idx.wrapping_add(1);
            }
        }
        if !unshared && write_idx > 0 && write_idx < old_count {
            maglev_KnaMap_i32_MockNodeInfo_4_DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_Lambda_694_6f5e3::call(
                unshare_fn, leaf,
            );
        }
        write_idx
    }
}

impl maglev_KnaMap_i32_MockNodeInfo_4_DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_Lambda_567_4ff5e {
    #[inline]
    pub unsafe fn maglev_call_Lambda_LeafNode_ptr_ref_bool_Lambda_ref_const_567_74854(
        this: *const Self,
        leaf: *mut *mut KnaMap_i32_MockNodeInfo_4_LeafNode,
        mut unshared: bool,
        unshare_fn: *mut maglev_KnaMap_i32_MockNodeInfo_4_DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_Lambda_638_9bc11,
    ) -> usize {
        let old_count = (**leaf).base.num_keys as usize;
        let mut write_idx: usize = 0;
        for i in 0..old_count {
            let k: *const i32 = KnaMap_i32_MockNodeInfo_4_LeafNode::key(*leaf, i);
            while KnaMap_i32_MockNodeInfo_4_const_iterator::op_ne((*this).rhs_it, (*this).rhs_end)
                && (*KnaMap_i32_MockNodeInfo_4_const_iterator::op_arrow((*this).rhs_it)).first < *k
            {
                KnaMap_i32_MockNodeInfo_4_const_iterator::op_inc((*this).rhs_it);
            }
            let has_rhs: bool = KnaMap_i32_MockNodeInfo_4_const_iterator::op_ne((*this).rhs_it, (*this).rhs_end)
                && (*KnaMap_i32_MockNodeInfo_4_const_iterator::op_arrow((*this).rhs_it)).first == *k;
            let rhs_val_ptr: *const MockNodeInfo = if has_rhs {
                &raw const (*KnaMap_i32_MockNodeInfo_4_const_iterator::op_arrow((*this).rhs_it)).second
            } else {
                std::ptr::null::<MockNodeInfo>()
            };
            if has_rhs {
                KnaMap_i32_MockNodeInfo_4_const_iterator::op_inc((*this).rhs_it);
            }
            if !has_rhs {
                continue;
            }
            if !unshared {
                let mut temp_val = *KnaMap_i32_MockNodeInfo_4_LeafNode::value(*leaf, i);
                let keep: bool = if has_rhs {
                    maglev_KnaMap_i32_MockNodeInfo_4_DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_Lambda_551_7ab15::call((*this).eval_entry, k, temp_val, rhs_val_ptr)
                } else {
                    (*(*this).keep_lhs_only).call_i32_MockNodeInfo(k, &raw mut temp_val)
                };
                if !keep {
                    continue;
                }
                if write_idx == i
                    && KnaMap_i32_MockNodeInfo_4::ValueEquals(
                        temp_val,
                        *KnaMap_i32_MockNodeInfo_4_LeafNode::value(*leaf, i),
                    )
                {
                    write_idx = write_idx.wrapping_add(1);
                    continue;
                }
                maglev_KnaMap_i32_MockNodeInfo_4_DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_Lambda_638_9bc11::call(
                    unshare_fn, leaf,
                );
                unshared = true;
                if write_idx != i {
                    (*KnaMap_i32_MockNodeInfo_4_LeafNode::entries(*leaf).add(write_idx)).first =
                        *KnaMap_i32_MockNodeInfo_4_LeafNode::key(*leaf, i);
                }
                MockNodeInfo::op_assign(KnaMap_i32_MockNodeInfo_4_LeafNode::value(*leaf, write_idx), &raw mut temp_val);
                write_idx = write_idx.wrapping_add(1);
                continue;
            }
            let keep: bool = if has_rhs {
                maglev_KnaMap_i32_MockNodeInfo_4_DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_Lambda_551_7ab15::call(
                    (*this).eval_entry,
                    k,
                    *KnaMap_i32_MockNodeInfo_4_LeafNode::value(*leaf, i),
                    rhs_val_ptr,
                )
            } else {
                (*(*this).keep_lhs_only).call_i32_MockNodeInfo(k, KnaMap_i32_MockNodeInfo_4_LeafNode::value(*leaf, i))
            };
            if keep {
                if write_idx != i {
                    pair_i32_MockNodeInfo::op_assign(
                        KnaMap_i32_MockNodeInfo_4_LeafNode::entries(*leaf).add(write_idx),
                        KnaMap_i32_MockNodeInfo_4_LeafNode::entries(*leaf).add(i),
                    );
                }
                write_idx = write_idx.wrapping_add(1);
            }
        }
        if !unshared && write_idx > 0 && write_idx < old_count {
            maglev_KnaMap_i32_MockNodeInfo_4_DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_Lambda_638_9bc11::call(
                unshare_fn, leaf,
            );
        }
        write_idx
    }

    #[inline]
    pub unsafe fn maglev_call_Lambda_LeafNode_ptr_ref_bool_Lambda_ref_const_567_ba519(
        this: *const Self,
        leaf: *mut *mut KnaMap_i32_MockNodeInfo_4_LeafNode,
        mut unshared: bool,
        unshare_fn: *mut maglev_KnaMap_i32_MockNodeInfo_4_DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_Lambda_694_8b0a1,
    ) -> usize {
        let old_count = (**leaf).base.num_keys as usize;
        let mut write_idx: usize = 0;
        for i in 0..old_count {
            let k: *const i32 = KnaMap_i32_MockNodeInfo_4_LeafNode::key(*leaf, i);
            while KnaMap_i32_MockNodeInfo_4_const_iterator::op_ne((*this).rhs_it, (*this).rhs_end)
                && (*KnaMap_i32_MockNodeInfo_4_const_iterator::op_arrow((*this).rhs_it)).first < *k
            {
                KnaMap_i32_MockNodeInfo_4_const_iterator::op_inc((*this).rhs_it);
            }
            let has_rhs: bool = KnaMap_i32_MockNodeInfo_4_const_iterator::op_ne((*this).rhs_it, (*this).rhs_end)
                && (*KnaMap_i32_MockNodeInfo_4_const_iterator::op_arrow((*this).rhs_it)).first == *k;
            let rhs_val_ptr: *const MockNodeInfo = if has_rhs {
                &raw const (*KnaMap_i32_MockNodeInfo_4_const_iterator::op_arrow((*this).rhs_it)).second
            } else {
                std::ptr::null::<MockNodeInfo>()
            };
            if has_rhs {
                KnaMap_i32_MockNodeInfo_4_const_iterator::op_inc((*this).rhs_it);
            }
            if !has_rhs {
                continue;
            }
            if !unshared {
                let mut temp_val = *KnaMap_i32_MockNodeInfo_4_LeafNode::value(*leaf, i);
                let keep: bool = if has_rhs {
                    maglev_KnaMap_i32_MockNodeInfo_4_DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_Lambda_551_7ab15::call((*this).eval_entry, k, temp_val, rhs_val_ptr)
                } else {
                    (*(*this).keep_lhs_only).call_i32_MockNodeInfo(k, &raw mut temp_val)
                };
                if !keep {
                    continue;
                }
                if write_idx == i
                    && KnaMap_i32_MockNodeInfo_4::ValueEquals(
                        temp_val,
                        *KnaMap_i32_MockNodeInfo_4_LeafNode::value(*leaf, i),
                    )
                {
                    write_idx = write_idx.wrapping_add(1);
                    continue;
                }
                maglev_KnaMap_i32_MockNodeInfo_4_DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_Lambda_694_8b0a1::call(
                    unshare_fn, leaf,
                );
                unshared = true;
                if write_idx != i {
                    (*KnaMap_i32_MockNodeInfo_4_LeafNode::entries(*leaf).add(write_idx)).first =
                        *KnaMap_i32_MockNodeInfo_4_LeafNode::key(*leaf, i);
                }
                MockNodeInfo::op_assign(KnaMap_i32_MockNodeInfo_4_LeafNode::value(*leaf, write_idx), &raw mut temp_val);
                write_idx = write_idx.wrapping_add(1);
                continue;
            }
            let keep: bool = if has_rhs {
                maglev_KnaMap_i32_MockNodeInfo_4_DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_Lambda_551_7ab15::call(
                    (*this).eval_entry,
                    k,
                    *KnaMap_i32_MockNodeInfo_4_LeafNode::value(*leaf, i),
                    rhs_val_ptr,
                )
            } else {
                (*(*this).keep_lhs_only).call_i32_MockNodeInfo(k, KnaMap_i32_MockNodeInfo_4_LeafNode::value(*leaf, i))
            };
            if keep {
                if write_idx != i {
                    pair_i32_MockNodeInfo::op_assign(
                        KnaMap_i32_MockNodeInfo_4_LeafNode::entries(*leaf).add(write_idx),
                        KnaMap_i32_MockNodeInfo_4_LeafNode::entries(*leaf).add(i),
                    );
                }
                write_idx = write_idx.wrapping_add(1);
            }
        }
        if !unshared && write_idx > 0 && write_idx < old_count {
            maglev_KnaMap_i32_MockNodeInfo_4_DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_Lambda_694_8b0a1::call(
                unshare_fn, leaf,
            );
        }
        write_idx
    }
}

impl KnaMap_i32_KnaMap_i32_i32_4_4_DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_Lambda_567 {
    #[inline]
    pub unsafe fn maglev_call_Lambda_LeafNode_ptr_ref_bool_Lambda_ref_const_567_9c458(
        this: *const Self,
        leaf: *mut *mut KnaMap_i32_KnaMap_i32_i32_4_4_LeafNode,
        mut unshared: bool,
        unshare_fn: *mut KnaMap_i32_KnaMap_i32_i32_4_4_DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_Lambda_638,
    ) -> usize {
        let old_count = (**leaf).base.num_keys as usize;
        let mut write_idx: usize = 0;
        for i in 0..old_count {
            let k: *const i32 = KnaMap_i32_KnaMap_i32_i32_4_4_LeafNode::key(*leaf, i);
            while KnaMap_i32_KnaMap_i32_i32_4_4_const_iterator::op_ne((*this).rhs_it, (*this).rhs_end)
                && (*KnaMap_i32_KnaMap_i32_i32_4_4_const_iterator::op_arrow((*this).rhs_it)).first < *k
            {
                KnaMap_i32_KnaMap_i32_i32_4_4_const_iterator::op_inc((*this).rhs_it);
            }
            let has_rhs: bool = KnaMap_i32_KnaMap_i32_i32_4_4_const_iterator::op_ne((*this).rhs_it, (*this).rhs_end)
                && (*KnaMap_i32_KnaMap_i32_i32_4_4_const_iterator::op_arrow((*this).rhs_it)).first == *k;
            let rhs_val_ptr: *const KnaMap_i32_i32_4 = if has_rhs {
                &raw const (*KnaMap_i32_KnaMap_i32_i32_4_4_const_iterator::op_arrow((*this).rhs_it)).second
            } else {
                std::ptr::null::<KnaMap_i32_i32_4>()
            };
            if has_rhs {
                KnaMap_i32_KnaMap_i32_i32_4_4_const_iterator::op_inc((*this).rhs_it);
            }
            if !has_rhs {
                continue;
            }
            if !unshared {
                // `ClearLoadedPropertiesForKey` clears an inner map in place
                // without erasing the outer entry, while `merge_loaded_properties`
                // returns `!lhs.empty()` to prune empty inner maps during merge.
                if has_rhs
                    && KnaMap_i32_i32_4::IsSharedWith(
                        KnaMap_i32_KnaMap_i32_i32_4_4_LeafNode::value(*leaf, i),
                        rhs_val_ptr,
                    )
                    && !KnaMap_i32_i32_4::empty(KnaMap_i32_KnaMap_i32_i32_4_4_LeafNode::value(*leaf, i))
                {
                    if write_idx != i {
                        KnaMap_i32_KnaMap_i32_i32_4_4_DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_Lambda_638::call(
                            unshare_fn, leaf,
                        );
                        unshared = true;
                        pair_i32_KnaMap_i32_i32_4::op_assign(
                            KnaMap_i32_KnaMap_i32_i32_4_4_LeafNode::entries(*leaf).add(write_idx),
                            KnaMap_i32_KnaMap_i32_i32_4_4_LeafNode::entries(*leaf).add(i),
                        );
                    }
                    write_idx = write_idx.wrapping_add(1);
                    continue;
                }
                let mut temp_val = KnaMap_i32_i32_4::maglev_new_KnaMap_i32_i32_4_ref_c6b68(
                    KnaMap_i32_KnaMap_i32_i32_4_4_LeafNode::value(*leaf, i),
                );
                let _temp_val = rt::guard(&raw mut temp_val);
                let keep: bool = if has_rhs {
                    KnaMap_i32_KnaMap_i32_i32_4_4_DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_Lambda_551::call(
                        (*this).eval_entry,
                        k,
                        &raw mut temp_val,
                        rhs_val_ptr,
                    )
                } else {
                    (*(*this).keep_lhs_only).call_i32_KnaMap_i32_i32_4(k, &raw mut temp_val)
                };
                if !keep {
                    continue;
                }
                if write_idx == i
                    && KnaMap_i32_KnaMap_i32_i32_4_4::ValueEquals(
                        &raw const temp_val,
                        KnaMap_i32_KnaMap_i32_i32_4_4_LeafNode::value(*leaf, i),
                    )
                {
                    write_idx = write_idx.wrapping_add(1);
                    continue;
                }
                KnaMap_i32_KnaMap_i32_i32_4_4_DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_Lambda_638::call(
                    unshare_fn, leaf,
                );
                unshared = true;
                if write_idx != i {
                    (*KnaMap_i32_KnaMap_i32_i32_4_4_LeafNode::entries(*leaf).add(write_idx)).first =
                        *KnaMap_i32_KnaMap_i32_i32_4_4_LeafNode::key(*leaf, i);
                }
                KnaMap_i32_i32_4::maglev_op_assign_KnaMap_i32_i32_4_ref_76c24(
                    KnaMap_i32_KnaMap_i32_i32_4_4_LeafNode::value(*leaf, write_idx),
                    &raw mut temp_val,
                );
                write_idx = write_idx.wrapping_add(1);
                continue;
            }
            let keep: bool = if has_rhs {
                KnaMap_i32_KnaMap_i32_i32_4_4_DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_Lambda_551::call(
                    (*this).eval_entry,
                    k,
                    KnaMap_i32_KnaMap_i32_i32_4_4_LeafNode::value(*leaf, i),
                    rhs_val_ptr,
                )
            } else {
                (*(*this).keep_lhs_only)
                    .call_i32_KnaMap_i32_i32_4(k, KnaMap_i32_KnaMap_i32_i32_4_4_LeafNode::value(*leaf, i))
            };
            if keep {
                if write_idx != i {
                    pair_i32_KnaMap_i32_i32_4::op_assign(
                        KnaMap_i32_KnaMap_i32_i32_4_4_LeafNode::entries(*leaf).add(write_idx),
                        KnaMap_i32_KnaMap_i32_i32_4_4_LeafNode::entries(*leaf).add(i),
                    );
                }
                write_idx = write_idx.wrapping_add(1);
            }
        }
        if !unshared && write_idx > 0 && write_idx < old_count {
            KnaMap_i32_KnaMap_i32_i32_4_4_DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_Lambda_638::call(
                unshare_fn, leaf,
            );
        }
        write_idx
    }

    #[inline]
    pub unsafe fn maglev_call_Lambda_LeafNode_ptr_ref_bool_Lambda_ref_const_567_9c9df(
        this: *const Self,
        leaf: *mut *mut KnaMap_i32_KnaMap_i32_i32_4_4_LeafNode,
        mut unshared: bool,
        unshare_fn: *mut KnaMap_i32_KnaMap_i32_i32_4_4_DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_Lambda_694,
    ) -> usize {
        let old_count = (**leaf).base.num_keys as usize;
        let mut write_idx: usize = 0;
        for i in 0..old_count {
            let k: *const i32 = KnaMap_i32_KnaMap_i32_i32_4_4_LeafNode::key(*leaf, i);
            while KnaMap_i32_KnaMap_i32_i32_4_4_const_iterator::op_ne((*this).rhs_it, (*this).rhs_end)
                && (*KnaMap_i32_KnaMap_i32_i32_4_4_const_iterator::op_arrow((*this).rhs_it)).first < *k
            {
                KnaMap_i32_KnaMap_i32_i32_4_4_const_iterator::op_inc((*this).rhs_it);
            }
            let has_rhs: bool = KnaMap_i32_KnaMap_i32_i32_4_4_const_iterator::op_ne((*this).rhs_it, (*this).rhs_end)
                && (*KnaMap_i32_KnaMap_i32_i32_4_4_const_iterator::op_arrow((*this).rhs_it)).first == *k;
            let rhs_val_ptr: *const KnaMap_i32_i32_4 = if has_rhs {
                &raw const (*KnaMap_i32_KnaMap_i32_i32_4_4_const_iterator::op_arrow((*this).rhs_it)).second
            } else {
                std::ptr::null::<KnaMap_i32_i32_4>()
            };
            if has_rhs {
                KnaMap_i32_KnaMap_i32_i32_4_4_const_iterator::op_inc((*this).rhs_it);
            }
            if !has_rhs {
                continue;
            }
            if !unshared {
                // `ClearLoadedPropertiesForKey` clears an inner map in place
                // without erasing the outer entry, while `merge_loaded_properties`
                // returns `!lhs.empty()` to prune empty inner maps during merge.
                if has_rhs
                    && KnaMap_i32_i32_4::IsSharedWith(
                        KnaMap_i32_KnaMap_i32_i32_4_4_LeafNode::value(*leaf, i),
                        rhs_val_ptr,
                    )
                    && !KnaMap_i32_i32_4::empty(KnaMap_i32_KnaMap_i32_i32_4_4_LeafNode::value(*leaf, i))
                {
                    if write_idx != i {
                        KnaMap_i32_KnaMap_i32_i32_4_4_DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_Lambda_694::call(
                            unshare_fn, leaf,
                        );
                        unshared = true;
                        pair_i32_KnaMap_i32_i32_4::op_assign(
                            KnaMap_i32_KnaMap_i32_i32_4_4_LeafNode::entries(*leaf).add(write_idx),
                            KnaMap_i32_KnaMap_i32_i32_4_4_LeafNode::entries(*leaf).add(i),
                        );
                    }
                    write_idx = write_idx.wrapping_add(1);
                    continue;
                }
                let mut temp_val = KnaMap_i32_i32_4::maglev_new_KnaMap_i32_i32_4_ref_c6b68(
                    KnaMap_i32_KnaMap_i32_i32_4_4_LeafNode::value(*leaf, i),
                );
                let _temp_val = rt::guard(&raw mut temp_val);
                let keep: bool = if has_rhs {
                    KnaMap_i32_KnaMap_i32_i32_4_4_DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_Lambda_551::call(
                        (*this).eval_entry,
                        k,
                        &raw mut temp_val,
                        rhs_val_ptr,
                    )
                } else {
                    (*(*this).keep_lhs_only).call_i32_KnaMap_i32_i32_4(k, &raw mut temp_val)
                };
                if !keep {
                    continue;
                }
                if write_idx == i
                    && KnaMap_i32_KnaMap_i32_i32_4_4::ValueEquals(
                        &raw const temp_val,
                        KnaMap_i32_KnaMap_i32_i32_4_4_LeafNode::value(*leaf, i),
                    )
                {
                    write_idx = write_idx.wrapping_add(1);
                    continue;
                }
                KnaMap_i32_KnaMap_i32_i32_4_4_DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_Lambda_694::call(
                    unshare_fn, leaf,
                );
                unshared = true;
                if write_idx != i {
                    (*KnaMap_i32_KnaMap_i32_i32_4_4_LeafNode::entries(*leaf).add(write_idx)).first =
                        *KnaMap_i32_KnaMap_i32_i32_4_4_LeafNode::key(*leaf, i);
                }
                KnaMap_i32_i32_4::maglev_op_assign_KnaMap_i32_i32_4_ref_76c24(
                    KnaMap_i32_KnaMap_i32_i32_4_4_LeafNode::value(*leaf, write_idx),
                    &raw mut temp_val,
                );
                write_idx = write_idx.wrapping_add(1);
                continue;
            }
            let keep: bool = if has_rhs {
                KnaMap_i32_KnaMap_i32_i32_4_4_DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_Lambda_551::call(
                    (*this).eval_entry,
                    k,
                    KnaMap_i32_KnaMap_i32_i32_4_4_LeafNode::value(*leaf, i),
                    rhs_val_ptr,
                )
            } else {
                (*(*this).keep_lhs_only)
                    .call_i32_KnaMap_i32_i32_4(k, KnaMap_i32_KnaMap_i32_i32_4_4_LeafNode::value(*leaf, i))
            };
            if keep {
                if write_idx != i {
                    pair_i32_KnaMap_i32_i32_4::op_assign(
                        KnaMap_i32_KnaMap_i32_i32_4_4_LeafNode::entries(*leaf).add(write_idx),
                        KnaMap_i32_KnaMap_i32_i32_4_4_LeafNode::entries(*leaf).add(i),
                    );
                }
                write_idx = write_idx.wrapping_add(1);
            }
        }
        if !unshared && write_idx > 0 && write_idx < old_count {
            KnaMap_i32_KnaMap_i32_i32_4_4_DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_Lambda_694::call(
                unshare_fn, leaf,
            );
        }
        write_idx
    }
}

impl maglev_KnaMap_u32_MockAvailableExpression_4_DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_Lambda_567_ed913 {
    #[inline]
    pub unsafe fn maglev_call_Lambda_LeafNode_ptr_ref_bool_Lambda_ref_const_567_72bf5(
        this: *const Self,
        leaf: *mut *mut KnaMap_u32_MockAvailableExpression_4_LeafNode,
        mut unshared: bool,
        unshare_fn: *mut maglev_KnaMap_u32_MockAvailableExpression_4_DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_Lambda_638_79bd2,
    ) -> usize {
        let old_count = (**leaf).base.num_keys as usize;
        let mut write_idx: usize = 0;
        for i in 0..old_count {
            let k: *const u32 = KnaMap_u32_MockAvailableExpression_4_LeafNode::key(*leaf, i);
            while KnaMap_u32_MockAvailableExpression_4_const_iterator::op_ne((*this).rhs_it, (*this).rhs_end)
                && (*KnaMap_u32_MockAvailableExpression_4_const_iterator::op_arrow((*this).rhs_it)).first < *k
            {
                KnaMap_u32_MockAvailableExpression_4_const_iterator::op_inc((*this).rhs_it);
            }
            let has_rhs: bool =
                KnaMap_u32_MockAvailableExpression_4_const_iterator::op_ne((*this).rhs_it, (*this).rhs_end)
                    && (*KnaMap_u32_MockAvailableExpression_4_const_iterator::op_arrow((*this).rhs_it)).first == *k;
            let rhs_val_ptr: *const MockAvailableExpression = if has_rhs {
                &raw const (*KnaMap_u32_MockAvailableExpression_4_const_iterator::op_arrow((*this).rhs_it)).second
            } else {
                std::ptr::null::<MockAvailableExpression>()
            };
            if has_rhs {
                KnaMap_u32_MockAvailableExpression_4_const_iterator::op_inc((*this).rhs_it);
            }
            if !has_rhs {
                continue;
            }
            if !unshared {
                let mut temp_val = *KnaMap_u32_MockAvailableExpression_4_LeafNode::value(*leaf, i);
                let keep: bool = if has_rhs {
                    maglev_KnaMap_u32_MockAvailableExpression_4_DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_Lambda_551_722f1::call((*this).eval_entry, k, temp_val, *rhs_val_ptr)
                } else {
                    (*(*this).keep_lhs_only).call_u32_MockAvailableExpression(k, &raw mut temp_val)
                };
                if !keep {
                    continue;
                }
                if write_idx == i
                    && KnaMap_u32_MockAvailableExpression_4::ValueEquals(
                        temp_val,
                        *KnaMap_u32_MockAvailableExpression_4_LeafNode::value(*leaf, i),
                    )
                {
                    write_idx = write_idx.wrapping_add(1);
                    continue;
                }
                maglev_KnaMap_u32_MockAvailableExpression_4_DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_Lambda_638_79bd2::call(unshare_fn, leaf);
                unshared = true;
                if write_idx != i {
                    (*KnaMap_u32_MockAvailableExpression_4_LeafNode::entries(*leaf).add(write_idx)).first =
                        *KnaMap_u32_MockAvailableExpression_4_LeafNode::key(*leaf, i);
                }
                *KnaMap_u32_MockAvailableExpression_4_LeafNode::value(*leaf, write_idx) = temp_val;
                write_idx = write_idx.wrapping_add(1);
                continue;
            }
            let keep: bool = if has_rhs {
                maglev_KnaMap_u32_MockAvailableExpression_4_DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_Lambda_551_722f1::call((*this).eval_entry, k, *KnaMap_u32_MockAvailableExpression_4_LeafNode::value(*leaf, i), *rhs_val_ptr)
            } else {
                (*(*this).keep_lhs_only)
                    .call_u32_MockAvailableExpression(k, KnaMap_u32_MockAvailableExpression_4_LeafNode::value(*leaf, i))
            };
            if keep {
                if write_idx != i {
                    pair_u32_MockAvailableExpression::op_assign(
                        KnaMap_u32_MockAvailableExpression_4_LeafNode::entries(*leaf).add(write_idx),
                        KnaMap_u32_MockAvailableExpression_4_LeafNode::entries(*leaf).add(i),
                    );
                }
                write_idx = write_idx.wrapping_add(1);
            }
        }
        if !unshared && write_idx > 0 && write_idx < old_count {
            maglev_KnaMap_u32_MockAvailableExpression_4_DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_Lambda_638_79bd2::call(unshare_fn, leaf);
        }
        write_idx
    }

    #[inline]
    pub unsafe fn maglev_call_Lambda_LeafNode_ptr_ref_bool_Lambda_ref_const_567_40c96(
        this: *const Self,
        leaf: *mut *mut KnaMap_u32_MockAvailableExpression_4_LeafNode,
        mut unshared: bool,
        unshare_fn: *mut maglev_KnaMap_u32_MockAvailableExpression_4_DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_Lambda_694_7a864,
    ) -> usize {
        let old_count = (**leaf).base.num_keys as usize;
        let mut write_idx: usize = 0;
        for i in 0..old_count {
            let k: *const u32 = KnaMap_u32_MockAvailableExpression_4_LeafNode::key(*leaf, i);
            while KnaMap_u32_MockAvailableExpression_4_const_iterator::op_ne((*this).rhs_it, (*this).rhs_end)
                && (*KnaMap_u32_MockAvailableExpression_4_const_iterator::op_arrow((*this).rhs_it)).first < *k
            {
                KnaMap_u32_MockAvailableExpression_4_const_iterator::op_inc((*this).rhs_it);
            }
            let has_rhs: bool =
                KnaMap_u32_MockAvailableExpression_4_const_iterator::op_ne((*this).rhs_it, (*this).rhs_end)
                    && (*KnaMap_u32_MockAvailableExpression_4_const_iterator::op_arrow((*this).rhs_it)).first == *k;
            let rhs_val_ptr: *const MockAvailableExpression = if has_rhs {
                &raw const (*KnaMap_u32_MockAvailableExpression_4_const_iterator::op_arrow((*this).rhs_it)).second
            } else {
                std::ptr::null::<MockAvailableExpression>()
            };
            if has_rhs {
                KnaMap_u32_MockAvailableExpression_4_const_iterator::op_inc((*this).rhs_it);
            }
            if !has_rhs {
                continue;
            }
            if !unshared {
                let mut temp_val = *KnaMap_u32_MockAvailableExpression_4_LeafNode::value(*leaf, i);
                let keep: bool = if has_rhs {
                    maglev_KnaMap_u32_MockAvailableExpression_4_DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_Lambda_551_722f1::call((*this).eval_entry, k, temp_val, *rhs_val_ptr)
                } else {
                    (*(*this).keep_lhs_only).call_u32_MockAvailableExpression(k, &raw mut temp_val)
                };
                if !keep {
                    continue;
                }
                if write_idx == i
                    && KnaMap_u32_MockAvailableExpression_4::ValueEquals(
                        temp_val,
                        *KnaMap_u32_MockAvailableExpression_4_LeafNode::value(*leaf, i),
                    )
                {
                    write_idx = write_idx.wrapping_add(1);
                    continue;
                }
                maglev_KnaMap_u32_MockAvailableExpression_4_DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_Lambda_694_7a864::call(unshare_fn, leaf);
                unshared = true;
                if write_idx != i {
                    (*KnaMap_u32_MockAvailableExpression_4_LeafNode::entries(*leaf).add(write_idx)).first =
                        *KnaMap_u32_MockAvailableExpression_4_LeafNode::key(*leaf, i);
                }
                *KnaMap_u32_MockAvailableExpression_4_LeafNode::value(*leaf, write_idx) = temp_val;
                write_idx = write_idx.wrapping_add(1);
                continue;
            }
            let keep: bool = if has_rhs {
                maglev_KnaMap_u32_MockAvailableExpression_4_DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_Lambda_551_722f1::call((*this).eval_entry, k, *KnaMap_u32_MockAvailableExpression_4_LeafNode::value(*leaf, i), *rhs_val_ptr)
            } else {
                (*(*this).keep_lhs_only)
                    .call_u32_MockAvailableExpression(k, KnaMap_u32_MockAvailableExpression_4_LeafNode::value(*leaf, i))
            };
            if keep {
                if write_idx != i {
                    pair_u32_MockAvailableExpression::op_assign(
                        KnaMap_u32_MockAvailableExpression_4_LeafNode::entries(*leaf).add(write_idx),
                        KnaMap_u32_MockAvailableExpression_4_LeafNode::entries(*leaf).add(i),
                    );
                }
                write_idx = write_idx.wrapping_add(1);
            }
        }
        if !unshared && write_idx > 0 && write_idx < old_count {
            maglev_KnaMap_u32_MockAvailableExpression_4_DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_Lambda_694_7a864::call(unshare_fn, leaf);
        }
        write_idx
    }
}

impl maglev_KnaMap_u32_MockAvailableExpression_4_DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_Lambda_567_65a43 {
    #[inline]
    pub unsafe fn maglev_call_Lambda_LeafNode_ptr_ref_bool_Lambda_ref_const_567_cdd6e(
        this: *const Self,
        leaf: *mut *mut KnaMap_u32_MockAvailableExpression_4_LeafNode,
        mut unshared: bool,
        unshare_fn: *mut maglev_KnaMap_u32_MockAvailableExpression_4_DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_Lambda_638_75f22,
    ) -> usize {
        let old_count = (**leaf).base.num_keys as usize;
        let mut write_idx: usize = 0;
        for i in 0..old_count {
            let k: *const u32 = KnaMap_u32_MockAvailableExpression_4_LeafNode::key(*leaf, i);
            while KnaMap_u32_MockAvailableExpression_4_const_iterator::op_ne((*this).rhs_it, (*this).rhs_end)
                && (*KnaMap_u32_MockAvailableExpression_4_const_iterator::op_arrow((*this).rhs_it)).first < *k
            {
                KnaMap_u32_MockAvailableExpression_4_const_iterator::op_inc((*this).rhs_it);
            }
            let has_rhs: bool =
                KnaMap_u32_MockAvailableExpression_4_const_iterator::op_ne((*this).rhs_it, (*this).rhs_end)
                    && (*KnaMap_u32_MockAvailableExpression_4_const_iterator::op_arrow((*this).rhs_it)).first == *k;
            let rhs_val_ptr: *const MockAvailableExpression = if has_rhs {
                &raw const (*KnaMap_u32_MockAvailableExpression_4_const_iterator::op_arrow((*this).rhs_it)).second
            } else {
                std::ptr::null::<MockAvailableExpression>()
            };
            if has_rhs {
                KnaMap_u32_MockAvailableExpression_4_const_iterator::op_inc((*this).rhs_it);
            }
            if !has_rhs {
                continue;
            }
            if !unshared {
                let mut temp_val = *KnaMap_u32_MockAvailableExpression_4_LeafNode::value(*leaf, i);
                let keep: bool = if has_rhs {
                    maglev_KnaMap_u32_MockAvailableExpression_4_DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_Lambda_551_8f02b::call((*this).eval_entry, k, temp_val, *rhs_val_ptr)
                } else {
                    (*(*this).keep_lhs_only).call_u32_MockAvailableExpression(k, &raw mut temp_val)
                };
                if !keep {
                    continue;
                }
                if write_idx == i
                    && KnaMap_u32_MockAvailableExpression_4::ValueEquals(
                        temp_val,
                        *KnaMap_u32_MockAvailableExpression_4_LeafNode::value(*leaf, i),
                    )
                {
                    write_idx = write_idx.wrapping_add(1);
                    continue;
                }
                maglev_KnaMap_u32_MockAvailableExpression_4_DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_Lambda_638_75f22::call(unshare_fn, leaf);
                unshared = true;
                if write_idx != i {
                    (*KnaMap_u32_MockAvailableExpression_4_LeafNode::entries(*leaf).add(write_idx)).first =
                        *KnaMap_u32_MockAvailableExpression_4_LeafNode::key(*leaf, i);
                }
                *KnaMap_u32_MockAvailableExpression_4_LeafNode::value(*leaf, write_idx) = temp_val;
                write_idx = write_idx.wrapping_add(1);
                continue;
            }
            let keep: bool = if has_rhs {
                maglev_KnaMap_u32_MockAvailableExpression_4_DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_Lambda_551_8f02b::call((*this).eval_entry, k, *KnaMap_u32_MockAvailableExpression_4_LeafNode::value(*leaf, i), *rhs_val_ptr)
            } else {
                (*(*this).keep_lhs_only)
                    .call_u32_MockAvailableExpression(k, KnaMap_u32_MockAvailableExpression_4_LeafNode::value(*leaf, i))
            };
            if keep {
                if write_idx != i {
                    pair_u32_MockAvailableExpression::op_assign(
                        KnaMap_u32_MockAvailableExpression_4_LeafNode::entries(*leaf).add(write_idx),
                        KnaMap_u32_MockAvailableExpression_4_LeafNode::entries(*leaf).add(i),
                    );
                }
                write_idx = write_idx.wrapping_add(1);
            }
        }
        if !unshared && write_idx > 0 && write_idx < old_count {
            maglev_KnaMap_u32_MockAvailableExpression_4_DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_Lambda_638_75f22::call(unshare_fn, leaf);
        }
        write_idx
    }

    #[inline]
    pub unsafe fn maglev_call_Lambda_LeafNode_ptr_ref_bool_Lambda_ref_const_567_be646(
        this: *const Self,
        leaf: *mut *mut KnaMap_u32_MockAvailableExpression_4_LeafNode,
        mut unshared: bool,
        unshare_fn: *mut maglev_KnaMap_u32_MockAvailableExpression_4_DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_Lambda_694_4e682,
    ) -> usize {
        let old_count = (**leaf).base.num_keys as usize;
        let mut write_idx: usize = 0;
        for i in 0..old_count {
            let k: *const u32 = KnaMap_u32_MockAvailableExpression_4_LeafNode::key(*leaf, i);
            while KnaMap_u32_MockAvailableExpression_4_const_iterator::op_ne((*this).rhs_it, (*this).rhs_end)
                && (*KnaMap_u32_MockAvailableExpression_4_const_iterator::op_arrow((*this).rhs_it)).first < *k
            {
                KnaMap_u32_MockAvailableExpression_4_const_iterator::op_inc((*this).rhs_it);
            }
            let has_rhs: bool =
                KnaMap_u32_MockAvailableExpression_4_const_iterator::op_ne((*this).rhs_it, (*this).rhs_end)
                    && (*KnaMap_u32_MockAvailableExpression_4_const_iterator::op_arrow((*this).rhs_it)).first == *k;
            let rhs_val_ptr: *const MockAvailableExpression = if has_rhs {
                &raw const (*KnaMap_u32_MockAvailableExpression_4_const_iterator::op_arrow((*this).rhs_it)).second
            } else {
                std::ptr::null::<MockAvailableExpression>()
            };
            if has_rhs {
                KnaMap_u32_MockAvailableExpression_4_const_iterator::op_inc((*this).rhs_it);
            }
            if !has_rhs {
                continue;
            }
            if !unshared {
                let mut temp_val = *KnaMap_u32_MockAvailableExpression_4_LeafNode::value(*leaf, i);
                let keep: bool = if has_rhs {
                    maglev_KnaMap_u32_MockAvailableExpression_4_DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_Lambda_551_8f02b::call((*this).eval_entry, k, temp_val, *rhs_val_ptr)
                } else {
                    (*(*this).keep_lhs_only).call_u32_MockAvailableExpression(k, &raw mut temp_val)
                };
                if !keep {
                    continue;
                }
                if write_idx == i
                    && KnaMap_u32_MockAvailableExpression_4::ValueEquals(
                        temp_val,
                        *KnaMap_u32_MockAvailableExpression_4_LeafNode::value(*leaf, i),
                    )
                {
                    write_idx = write_idx.wrapping_add(1);
                    continue;
                }
                maglev_KnaMap_u32_MockAvailableExpression_4_DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_Lambda_694_4e682::call(unshare_fn, leaf);
                unshared = true;
                if write_idx != i {
                    (*KnaMap_u32_MockAvailableExpression_4_LeafNode::entries(*leaf).add(write_idx)).first =
                        *KnaMap_u32_MockAvailableExpression_4_LeafNode::key(*leaf, i);
                }
                *KnaMap_u32_MockAvailableExpression_4_LeafNode::value(*leaf, write_idx) = temp_val;
                write_idx = write_idx.wrapping_add(1);
                continue;
            }
            let keep: bool = if has_rhs {
                maglev_KnaMap_u32_MockAvailableExpression_4_DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_Lambda_551_8f02b::call((*this).eval_entry, k, *KnaMap_u32_MockAvailableExpression_4_LeafNode::value(*leaf, i), *rhs_val_ptr)
            } else {
                (*(*this).keep_lhs_only)
                    .call_u32_MockAvailableExpression(k, KnaMap_u32_MockAvailableExpression_4_LeafNode::value(*leaf, i))
            };
            if keep {
                if write_idx != i {
                    pair_u32_MockAvailableExpression::op_assign(
                        KnaMap_u32_MockAvailableExpression_4_LeafNode::entries(*leaf).add(write_idx),
                        KnaMap_u32_MockAvailableExpression_4_LeafNode::entries(*leaf).add(i),
                    );
                }
                write_idx = write_idx.wrapping_add(1);
            }
        }
        if !unshared && write_idx > 0 && write_idx < old_count {
            maglev_KnaMap_u32_MockAvailableExpression_4_DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_Lambda_694_4e682::call(unshare_fn, leaf);
        }
        write_idx
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct maglev_KnaMap_u32_MockAvailableExpression_4_DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_Lambda_638_79bd2 {
    pub this_: *mut KnaMap_u32_MockAvailableExpression_4,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct maglev_KnaMap_u32_MockAvailableExpression_4_DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_Lambda_638_75f22 {
    pub this_: *mut KnaMap_u32_MockAvailableExpression_4,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct KnaMap_i32_KnaMap_i32_i32_4_4_DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_Lambda_638 {
    pub this_: *mut KnaMap_i32_KnaMap_i32_i32_4_4,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct maglev_KnaMap_i32_MockNodeInfo_4_DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_Lambda_638_9bc11 {
    pub this_: *mut KnaMap_i32_MockNodeInfo_4,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct maglev_KnaMap_i32_MockNodeInfo_4_DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_Lambda_638_9abc1 {
    pub this_: *mut KnaMap_i32_MockNodeInfo_4,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct KnaMap_i32_i32_4_DestructivelyMergeWith_DefaultMergeFunc_0d9b_Lambda_638 {
    pub this_: *mut KnaMap_i32_i32_4,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct KnaMap_i32_i32_4_DestructivelyMergeWith_Lambda_Lambda_Lambda_638 {
    pub this_: *mut KnaMap_i32_i32_4,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct KnaMap_i32_i32_4_DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_Lambda_638 {
    pub this_: *mut KnaMap_i32_i32_4,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct KnaMap_i32_i32_DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_Lambda_638 {
    pub this_: *mut KnaMap_i32_i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct KnaMap_i32_i32_DestructivelyMergeWith_Lambda_Lambda_Lambda_638 {
    pub this_: *mut KnaMap_i32_i32,
}

impl KnaMap_i32_i32_4_DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_Lambda_638 {
    #[inline]
    pub unsafe fn call(this: *const Self, l: *mut *mut KnaMap_i32_i32_4_LeafNode) {
        *l = KnaMap_i32_i32_4::UnshareLeaf((*this).this_, *l);
        (*(*this).this_).root_ = *l as *mut KnaMap_i32_i32_4_TreeNodeBase;
    }
}

impl KnaMap_i32_i32_4_DestructivelyMergeWith_Lambda_Lambda_Lambda_638 {
    #[inline]
    pub unsafe fn call(this: *const Self, l: *mut *mut KnaMap_i32_i32_4_LeafNode) {
        *l = KnaMap_i32_i32_4::UnshareLeaf((*this).this_, *l);
        (*(*this).this_).root_ = *l as *mut KnaMap_i32_i32_4_TreeNodeBase;
    }
}

impl KnaMap_i32_i32_4_DestructivelyMergeWith_DefaultMergeFunc_0d9b_Lambda_638 {
    #[inline]
    pub unsafe fn call(this: *const Self, l: *mut *mut KnaMap_i32_i32_4_LeafNode) {
        *l = KnaMap_i32_i32_4::UnshareLeaf((*this).this_, *l);
        (*(*this).this_).root_ = *l as *mut KnaMap_i32_i32_4_TreeNodeBase;
    }
}

impl KnaMap_i32_i32_DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_Lambda_638 {
    #[inline]
    pub unsafe fn call(this: *const Self, l: *mut *mut KnaMap_i32_i32_LeafNode) {
        *l = KnaMap_i32_i32::UnshareLeaf((*this).this_, *l);
        (*(*this).this_).root_ = *l as *mut KnaMap_i32_i32_TreeNodeBase;
    }
}

impl KnaMap_i32_i32_DestructivelyMergeWith_Lambda_Lambda_Lambda_638 {
    #[inline]
    pub unsafe fn call(this: *const Self, l: *mut *mut KnaMap_i32_i32_LeafNode) {
        *l = KnaMap_i32_i32::UnshareLeaf((*this).this_, *l);
        (*(*this).this_).root_ = *l as *mut KnaMap_i32_i32_TreeNodeBase;
    }
}

impl maglev_KnaMap_i32_MockNodeInfo_4_DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_Lambda_638_9abc1 {
    #[inline]
    pub unsafe fn call(this: *const Self, l: *mut *mut KnaMap_i32_MockNodeInfo_4_LeafNode) {
        *l = KnaMap_i32_MockNodeInfo_4::UnshareLeaf((*this).this_, *l);
        (*(*this).this_).root_ = *l as *mut KnaMap_i32_MockNodeInfo_4_TreeNodeBase;
    }
}

impl maglev_KnaMap_i32_MockNodeInfo_4_DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_Lambda_638_9bc11 {
    #[inline]
    pub unsafe fn call(this: *const Self, l: *mut *mut KnaMap_i32_MockNodeInfo_4_LeafNode) {
        *l = KnaMap_i32_MockNodeInfo_4::UnshareLeaf((*this).this_, *l);
        (*(*this).this_).root_ = *l as *mut KnaMap_i32_MockNodeInfo_4_TreeNodeBase;
    }
}

impl KnaMap_i32_KnaMap_i32_i32_4_4_DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_Lambda_638 {
    #[inline]
    pub unsafe fn call(this: *const Self, l: *mut *mut KnaMap_i32_KnaMap_i32_i32_4_4_LeafNode) {
        *l = KnaMap_i32_KnaMap_i32_i32_4_4::UnshareLeaf((*this).this_, *l);
        (*(*this).this_).root_ = *l as *mut KnaMap_i32_KnaMap_i32_i32_4_4_TreeNodeBase;
    }
}

impl maglev_KnaMap_u32_MockAvailableExpression_4_DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_Lambda_638_79bd2 {
    #[inline]
    pub unsafe fn call(this: *const Self, l: *mut *mut KnaMap_u32_MockAvailableExpression_4_LeafNode) {
        *l = KnaMap_u32_MockAvailableExpression_4::UnshareLeaf((*this).this_, *l);
        (*(*this).this_).root_ = *l as *mut KnaMap_u32_MockAvailableExpression_4_TreeNodeBase;
    }
}

impl maglev_KnaMap_u32_MockAvailableExpression_4_DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_Lambda_638_75f22 {
    #[inline]
    pub unsafe fn call(this: *const Self, l: *mut *mut KnaMap_u32_MockAvailableExpression_4_LeafNode) {
        *l = KnaMap_u32_MockAvailableExpression_4::UnshareLeaf((*this).this_, *l);
        (*(*this).this_).root_ = *l as *mut KnaMap_u32_MockAvailableExpression_4_TreeNodeBase;
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct KnaMap_i32_i32_DestructivelyMergeWith_Lambda_Lambda_Lambda_662 {
    pub tree_detached: *mut bool,
    pub old_leaves: *mut base_SmallVector_LeafNode_ptr_64_24642,
    pub this_: *mut KnaMap_i32_i32,
    pub out_leaves: *mut base_SmallVector_LeafNode_ptr_64_24642,
    pub leaf_idx: *mut usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct KnaMap_i32_i32_DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_Lambda_662 {
    pub tree_detached: *mut bool,
    pub old_leaves: *mut base_SmallVector_LeafNode_ptr_64_24642,
    pub this_: *mut KnaMap_i32_i32,
    pub out_leaves: *mut base_SmallVector_LeafNode_ptr_64_24642,
    pub leaf_idx: *mut usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct maglev_KnaMap_u32_MockAvailableExpression_4_DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_Lambda_662_7c208 {
    pub tree_detached: *mut bool,
    pub old_leaves: *mut base_SmallVector_LeafNode_ptr_64_e3e59,
    pub this_: *mut KnaMap_u32_MockAvailableExpression_4,
    pub out_leaves: *mut base_SmallVector_LeafNode_ptr_64_e3e59,
    pub leaf_idx: *mut usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct maglev_KnaMap_u32_MockAvailableExpression_4_DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_Lambda_662_50684 {
    pub tree_detached: *mut bool,
    pub old_leaves: *mut base_SmallVector_LeafNode_ptr_64_e3e59,
    pub this_: *mut KnaMap_u32_MockAvailableExpression_4,
    pub out_leaves: *mut base_SmallVector_LeafNode_ptr_64_e3e59,
    pub leaf_idx: *mut usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct KnaMap_i32_KnaMap_i32_i32_4_4_DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_Lambda_662 {
    pub tree_detached: *mut bool,
    pub old_leaves: *mut base_SmallVector_LeafNode_ptr_64_b2964,
    pub this_: *mut KnaMap_i32_KnaMap_i32_i32_4_4,
    pub out_leaves: *mut base_SmallVector_LeafNode_ptr_64_b2964,
    pub leaf_idx: *mut usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct maglev_KnaMap_i32_MockNodeInfo_4_DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_Lambda_662_3b70f {
    pub tree_detached: *mut bool,
    pub old_leaves: *mut base_SmallVector_LeafNode_ptr_64_3618c,
    pub this_: *mut KnaMap_i32_MockNodeInfo_4,
    pub out_leaves: *mut base_SmallVector_LeafNode_ptr_64_3618c,
    pub leaf_idx: *mut usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct maglev_KnaMap_i32_MockNodeInfo_4_DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_Lambda_662_17013 {
    pub tree_detached: *mut bool,
    pub old_leaves: *mut base_SmallVector_LeafNode_ptr_64_3618c,
    pub this_: *mut KnaMap_i32_MockNodeInfo_4,
    pub out_leaves: *mut base_SmallVector_LeafNode_ptr_64_3618c,
    pub leaf_idx: *mut usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct KnaMap_i32_i32_4_DestructivelyMergeWith_Lambda_Lambda_Lambda_662 {
    pub tree_detached: *mut bool,
    pub old_leaves: *mut base_SmallVector_LeafNode_ptr_64_b6966,
    pub this_: *mut KnaMap_i32_i32_4,
    pub out_leaves: *mut base_SmallVector_LeafNode_ptr_64_b6966,
    pub leaf_idx: *mut usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct KnaMap_i32_i32_4_DestructivelyMergeWith_DefaultMergeFunc_0d9b_Lambda_662 {
    pub tree_detached: *mut bool,
    pub old_leaves: *mut base_SmallVector_LeafNode_ptr_64_b6966,
    pub this_: *mut KnaMap_i32_i32_4,
    pub out_leaves: *mut base_SmallVector_LeafNode_ptr_64_b6966,
    pub leaf_idx: *mut usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct KnaMap_i32_i32_4_DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_Lambda_662 {
    pub tree_detached: *mut bool,
    pub old_leaves: *mut base_SmallVector_LeafNode_ptr_64_b6966,
    pub this_: *mut KnaMap_i32_i32_4,
    pub out_leaves: *mut base_SmallVector_LeafNode_ptr_64_b6966,
    pub leaf_idx: *mut usize,
}

impl KnaMap_i32_i32_4_DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_Lambda_662 {
    #[inline]
    pub unsafe fn call(this: *const Self) {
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
        KnaMap_i32_i32_4::Release((*this).this_, (*(*this).this_).root_);
        (*(*this).this_).root_ = std::ptr::null_mut::<KnaMap_i32_i32_4_TreeNodeBase>();
        base_SmallVector_LeafNode_ptr_64_b6966::reserve(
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

impl KnaMap_i32_i32_4_DestructivelyMergeWith_Lambda_Lambda_Lambda_662 {
    #[inline]
    pub unsafe fn call(this: *const Self) {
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
        KnaMap_i32_i32_4::Release((*this).this_, (*(*this).this_).root_);
        (*(*this).this_).root_ = std::ptr::null_mut::<KnaMap_i32_i32_4_TreeNodeBase>();
        base_SmallVector_LeafNode_ptr_64_b6966::reserve(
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

impl KnaMap_i32_i32_4_DestructivelyMergeWith_DefaultMergeFunc_0d9b_Lambda_662 {
    #[inline]
    pub unsafe fn call(this: *const Self) {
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
        KnaMap_i32_i32_4::Release((*this).this_, (*(*this).this_).root_);
        (*(*this).this_).root_ = std::ptr::null_mut::<KnaMap_i32_i32_4_TreeNodeBase>();
        base_SmallVector_LeafNode_ptr_64_b6966::reserve(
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

impl KnaMap_i32_i32_DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_Lambda_662 {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        if *(*this).tree_detached {
            return;
        }
        *(*this).tree_detached = true;
        for l in rt::values(
            base_SmallVector_LeafNode_ptr_64_24642::begin((*this).old_leaves),
            base_SmallVector_LeafNode_ptr_64_24642::end((*this).old_leaves),
        ) {
            KnaMap_i32_i32::AddRef(l as *mut KnaMap_i32_i32_TreeNodeBase);
        }
        KnaMap_i32_i32::Release((*this).this_, (*(*this).this_).root_);
        (*(*this).this_).root_ = std::ptr::null_mut::<KnaMap_i32_i32_TreeNodeBase>();
        base_SmallVector_LeafNode_ptr_64_24642::reserve(
            (*this).out_leaves,
            base_SmallVector_LeafNode_ptr_64_24642::size((*this).old_leaves),
        );
        let mut j: usize = 0;
        while j < *(*this).leaf_idx {
            base_SmallVector_LeafNode_ptr_64_24642::push_back(
                (*this).out_leaves,
                *base_SmallVector_LeafNode_ptr_64_24642::op_index((*this).old_leaves, j),
            );
            j = j.wrapping_add(1);
        }
    }
}

impl KnaMap_i32_i32_DestructivelyMergeWith_Lambda_Lambda_Lambda_662 {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        if *(*this).tree_detached {
            return;
        }
        *(*this).tree_detached = true;
        for l in rt::values(
            base_SmallVector_LeafNode_ptr_64_24642::begin((*this).old_leaves),
            base_SmallVector_LeafNode_ptr_64_24642::end((*this).old_leaves),
        ) {
            KnaMap_i32_i32::AddRef(l as *mut KnaMap_i32_i32_TreeNodeBase);
        }
        KnaMap_i32_i32::Release((*this).this_, (*(*this).this_).root_);
        (*(*this).this_).root_ = std::ptr::null_mut::<KnaMap_i32_i32_TreeNodeBase>();
        base_SmallVector_LeafNode_ptr_64_24642::reserve(
            (*this).out_leaves,
            base_SmallVector_LeafNode_ptr_64_24642::size((*this).old_leaves),
        );
        let mut j: usize = 0;
        while j < *(*this).leaf_idx {
            base_SmallVector_LeafNode_ptr_64_24642::push_back(
                (*this).out_leaves,
                *base_SmallVector_LeafNode_ptr_64_24642::op_index((*this).old_leaves, j),
            );
            j = j.wrapping_add(1);
        }
    }
}

impl maglev_KnaMap_i32_MockNodeInfo_4_DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_Lambda_662_3b70f {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        if *(*this).tree_detached {
            return;
        }
        *(*this).tree_detached = true;
        for l in rt::values(
            base_SmallVector_LeafNode_ptr_64_3618c::begin((*this).old_leaves),
            base_SmallVector_LeafNode_ptr_64_3618c::end((*this).old_leaves),
        ) {
            KnaMap_i32_MockNodeInfo_4::AddRef(l as *mut KnaMap_i32_MockNodeInfo_4_TreeNodeBase);
        }
        KnaMap_i32_MockNodeInfo_4::Release((*this).this_, (*(*this).this_).root_);
        (*(*this).this_).root_ = std::ptr::null_mut::<KnaMap_i32_MockNodeInfo_4_TreeNodeBase>();
        base_SmallVector_LeafNode_ptr_64_3618c::reserve(
            (*this).out_leaves,
            base_SmallVector_LeafNode_ptr_64_3618c::size((*this).old_leaves),
        );
        let mut j: usize = 0;
        while j < *(*this).leaf_idx {
            base_SmallVector_LeafNode_ptr_64_3618c::push_back(
                (*this).out_leaves,
                *base_SmallVector_LeafNode_ptr_64_3618c::op_index((*this).old_leaves, j),
            );
            j = j.wrapping_add(1);
        }
    }
}

impl maglev_KnaMap_i32_MockNodeInfo_4_DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_Lambda_662_17013 {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        if *(*this).tree_detached {
            return;
        }
        *(*this).tree_detached = true;
        for l in rt::values(
            base_SmallVector_LeafNode_ptr_64_3618c::begin((*this).old_leaves),
            base_SmallVector_LeafNode_ptr_64_3618c::end((*this).old_leaves),
        ) {
            KnaMap_i32_MockNodeInfo_4::AddRef(l as *mut KnaMap_i32_MockNodeInfo_4_TreeNodeBase);
        }
        KnaMap_i32_MockNodeInfo_4::Release((*this).this_, (*(*this).this_).root_);
        (*(*this).this_).root_ = std::ptr::null_mut::<KnaMap_i32_MockNodeInfo_4_TreeNodeBase>();
        base_SmallVector_LeafNode_ptr_64_3618c::reserve(
            (*this).out_leaves,
            base_SmallVector_LeafNode_ptr_64_3618c::size((*this).old_leaves),
        );
        let mut j: usize = 0;
        while j < *(*this).leaf_idx {
            base_SmallVector_LeafNode_ptr_64_3618c::push_back(
                (*this).out_leaves,
                *base_SmallVector_LeafNode_ptr_64_3618c::op_index((*this).old_leaves, j),
            );
            j = j.wrapping_add(1);
        }
    }
}

impl KnaMap_i32_KnaMap_i32_i32_4_4_DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_Lambda_662 {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        if *(*this).tree_detached {
            return;
        }
        *(*this).tree_detached = true;
        for l in rt::values(
            base_SmallVector_LeafNode_ptr_64_b2964::begin((*this).old_leaves),
            base_SmallVector_LeafNode_ptr_64_b2964::end((*this).old_leaves),
        ) {
            KnaMap_i32_KnaMap_i32_i32_4_4::AddRef(l as *mut KnaMap_i32_KnaMap_i32_i32_4_4_TreeNodeBase);
        }
        KnaMap_i32_KnaMap_i32_i32_4_4::Release((*this).this_, (*(*this).this_).root_);
        (*(*this).this_).root_ = std::ptr::null_mut::<KnaMap_i32_KnaMap_i32_i32_4_4_TreeNodeBase>();
        base_SmallVector_LeafNode_ptr_64_b2964::reserve(
            (*this).out_leaves,
            base_SmallVector_LeafNode_ptr_64_b2964::size((*this).old_leaves),
        );
        let mut j: usize = 0;
        while j < *(*this).leaf_idx {
            base_SmallVector_LeafNode_ptr_64_b2964::push_back(
                (*this).out_leaves,
                *base_SmallVector_LeafNode_ptr_64_b2964::op_index((*this).old_leaves, j),
            );
            j = j.wrapping_add(1);
        }
    }
}

impl maglev_KnaMap_u32_MockAvailableExpression_4_DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_Lambda_662_50684 {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        if *(*this).tree_detached {
            return;
        }
        *(*this).tree_detached = true;
        for l in rt::values(
            base_SmallVector_LeafNode_ptr_64_e3e59::begin((*this).old_leaves),
            base_SmallVector_LeafNode_ptr_64_e3e59::end((*this).old_leaves),
        ) {
            KnaMap_u32_MockAvailableExpression_4::AddRef(l as *mut KnaMap_u32_MockAvailableExpression_4_TreeNodeBase);
        }
        KnaMap_u32_MockAvailableExpression_4::Release((*this).this_, (*(*this).this_).root_);
        (*(*this).this_).root_ = std::ptr::null_mut::<KnaMap_u32_MockAvailableExpression_4_TreeNodeBase>();
        base_SmallVector_LeafNode_ptr_64_e3e59::reserve(
            (*this).out_leaves,
            base_SmallVector_LeafNode_ptr_64_e3e59::size((*this).old_leaves),
        );
        let mut j: usize = 0;
        while j < *(*this).leaf_idx {
            base_SmallVector_LeafNode_ptr_64_e3e59::push_back(
                (*this).out_leaves,
                *base_SmallVector_LeafNode_ptr_64_e3e59::op_index((*this).old_leaves, j),
            );
            j = j.wrapping_add(1);
        }
    }
}

impl maglev_KnaMap_u32_MockAvailableExpression_4_DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_Lambda_662_7c208 {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        if *(*this).tree_detached {
            return;
        }
        *(*this).tree_detached = true;
        for l in rt::values(
            base_SmallVector_LeafNode_ptr_64_e3e59::begin((*this).old_leaves),
            base_SmallVector_LeafNode_ptr_64_e3e59::end((*this).old_leaves),
        ) {
            KnaMap_u32_MockAvailableExpression_4::AddRef(l as *mut KnaMap_u32_MockAvailableExpression_4_TreeNodeBase);
        }
        KnaMap_u32_MockAvailableExpression_4::Release((*this).this_, (*(*this).this_).root_);
        (*(*this).this_).root_ = std::ptr::null_mut::<KnaMap_u32_MockAvailableExpression_4_TreeNodeBase>();
        base_SmallVector_LeafNode_ptr_64_e3e59::reserve(
            (*this).out_leaves,
            base_SmallVector_LeafNode_ptr_64_e3e59::size((*this).old_leaves),
        );
        let mut j: usize = 0;
        while j < *(*this).leaf_idx {
            base_SmallVector_LeafNode_ptr_64_e3e59::push_back(
                (*this).out_leaves,
                *base_SmallVector_LeafNode_ptr_64_e3e59::op_index((*this).old_leaves, j),
            );
            j = j.wrapping_add(1);
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct KnaMap_i32_i32_DestructivelyMergeWith_Lambda_Lambda_Lambda_694 {
    pub ensure_detached: *mut KnaMap_i32_i32_DestructivelyMergeWith_Lambda_Lambda_Lambda_662,
    pub this_: *mut KnaMap_i32_i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct maglev_KnaMap_u32_MockAvailableExpression_4_DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_Lambda_694_4e682 {
    pub ensure_detached: *mut maglev_KnaMap_u32_MockAvailableExpression_4_DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_Lambda_662_7c208,
    pub this_: *mut KnaMap_u32_MockAvailableExpression_4,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct maglev_KnaMap_i32_MockNodeInfo_4_DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_Lambda_694_6f5e3 {
    pub ensure_detached:
        *mut maglev_KnaMap_i32_MockNodeInfo_4_DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_Lambda_662_3b70f,
    pub this_: *mut KnaMap_i32_MockNodeInfo_4,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct KnaMap_i32_i32_4_DestructivelyMergeWith_Lambda_Lambda_Lambda_694 {
    pub ensure_detached: *mut KnaMap_i32_i32_4_DestructivelyMergeWith_Lambda_Lambda_Lambda_662,
    pub this_: *mut KnaMap_i32_i32_4,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct KnaMap_i32_i32_DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_Lambda_694 {
    pub ensure_detached: *mut KnaMap_i32_i32_DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_Lambda_662,
    pub this_: *mut KnaMap_i32_i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct KnaMap_i32_i32_4_DestructivelyMergeWith_DefaultMergeFunc_0d9b_Lambda_694 {
    pub ensure_detached: *mut KnaMap_i32_i32_4_DestructivelyMergeWith_DefaultMergeFunc_0d9b_Lambda_662,
    pub this_: *mut KnaMap_i32_i32_4,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct KnaMap_i32_KnaMap_i32_i32_4_4_DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_Lambda_694 {
    pub ensure_detached: *mut KnaMap_i32_KnaMap_i32_i32_4_4_DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_Lambda_662,
    pub this_: *mut KnaMap_i32_KnaMap_i32_i32_4_4,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct maglev_KnaMap_u32_MockAvailableExpression_4_DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_Lambda_694_7a864 {
    pub ensure_detached: *mut maglev_KnaMap_u32_MockAvailableExpression_4_DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_Lambda_662_50684,
    pub this_: *mut KnaMap_u32_MockAvailableExpression_4,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct KnaMap_i32_i32_4_DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_Lambda_694 {
    pub ensure_detached: *mut KnaMap_i32_i32_4_DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_Lambda_662,
    pub this_: *mut KnaMap_i32_i32_4,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct maglev_KnaMap_i32_MockNodeInfo_4_DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_Lambda_694_8b0a1 {
    pub ensure_detached:
        *mut maglev_KnaMap_i32_MockNodeInfo_4_DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_Lambda_662_17013,
    pub this_: *mut KnaMap_i32_MockNodeInfo_4,
}

impl KnaMap_i32_i32_4_DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_Lambda_694 {
    #[inline]
    pub unsafe fn call(this: *const Self, l: *mut *mut KnaMap_i32_i32_4_LeafNode) {
        KnaMap_i32_i32_4_DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_Lambda_662::call((*this).ensure_detached);
        if (**l).base.ref_count > 1 {
            *l = KnaMap_i32_i32_4::UnshareLeaf((*this).this_, *l);
        }
    }
}

impl KnaMap_i32_i32_4_DestructivelyMergeWith_Lambda_Lambda_Lambda_694 {
    #[inline]
    pub unsafe fn call(this: *const Self, l: *mut *mut KnaMap_i32_i32_4_LeafNode) {
        KnaMap_i32_i32_4_DestructivelyMergeWith_Lambda_Lambda_Lambda_662::call((*this).ensure_detached);
        if (**l).base.ref_count > 1 {
            *l = KnaMap_i32_i32_4::UnshareLeaf((*this).this_, *l);
        }
    }
}

impl KnaMap_i32_i32_4_DestructivelyMergeWith_DefaultMergeFunc_0d9b_Lambda_694 {
    #[inline]
    pub unsafe fn call(this: *const Self, l: *mut *mut KnaMap_i32_i32_4_LeafNode) {
        KnaMap_i32_i32_4_DestructivelyMergeWith_DefaultMergeFunc_0d9b_Lambda_662::call((*this).ensure_detached);
        if (**l).base.ref_count > 1 {
            *l = KnaMap_i32_i32_4::UnshareLeaf((*this).this_, *l);
        }
    }
}

impl KnaMap_i32_i32_DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_Lambda_694 {
    #[inline]
    pub unsafe fn call(this: *const Self, l: *mut *mut KnaMap_i32_i32_LeafNode) {
        KnaMap_i32_i32_DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_Lambda_662::call((*this).ensure_detached);
        if (**l).base.ref_count > 1 {
            *l = KnaMap_i32_i32::UnshareLeaf((*this).this_, *l);
        }
    }
}

impl KnaMap_i32_i32_DestructivelyMergeWith_Lambda_Lambda_Lambda_694 {
    #[inline]
    pub unsafe fn call(this: *const Self, l: *mut *mut KnaMap_i32_i32_LeafNode) {
        KnaMap_i32_i32_DestructivelyMergeWith_Lambda_Lambda_Lambda_662::call((*this).ensure_detached);
        if (**l).base.ref_count > 1 {
            *l = KnaMap_i32_i32::UnshareLeaf((*this).this_, *l);
        }
    }
}

impl maglev_KnaMap_i32_MockNodeInfo_4_DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_Lambda_694_6f5e3 {
    #[inline]
    pub unsafe fn call(this: *const Self, l: *mut *mut KnaMap_i32_MockNodeInfo_4_LeafNode) {
        maglev_KnaMap_i32_MockNodeInfo_4_DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_Lambda_662_3b70f::call(
            (*this).ensure_detached,
        );
        if (**l).base.ref_count > 1 {
            *l = KnaMap_i32_MockNodeInfo_4::UnshareLeaf((*this).this_, *l);
        }
    }
}

impl maglev_KnaMap_i32_MockNodeInfo_4_DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_Lambda_694_8b0a1 {
    #[inline]
    pub unsafe fn call(this: *const Self, l: *mut *mut KnaMap_i32_MockNodeInfo_4_LeafNode) {
        maglev_KnaMap_i32_MockNodeInfo_4_DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_Lambda_662_17013::call(
            (*this).ensure_detached,
        );
        if (**l).base.ref_count > 1 {
            *l = KnaMap_i32_MockNodeInfo_4::UnshareLeaf((*this).this_, *l);
        }
    }
}

impl KnaMap_i32_KnaMap_i32_i32_4_4_DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_Lambda_694 {
    #[inline]
    pub unsafe fn call(this: *const Self, l: *mut *mut KnaMap_i32_KnaMap_i32_i32_4_4_LeafNode) {
        KnaMap_i32_KnaMap_i32_i32_4_4_DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_Lambda_662::call(
            (*this).ensure_detached,
        );
        if (**l).base.ref_count > 1 {
            *l = KnaMap_i32_KnaMap_i32_i32_4_4::UnshareLeaf((*this).this_, *l);
        }
    }
}

impl maglev_KnaMap_u32_MockAvailableExpression_4_DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_Lambda_694_7a864 {
    #[inline]
    pub unsafe fn call(this: *const Self, l: *mut *mut KnaMap_u32_MockAvailableExpression_4_LeafNode) {
        maglev_KnaMap_u32_MockAvailableExpression_4_DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_Lambda_662_50684::call((*this).ensure_detached);
        if (**l).base.ref_count > 1 {
            *l = KnaMap_u32_MockAvailableExpression_4::UnshareLeaf((*this).this_, *l);
        }
    }
}

impl maglev_KnaMap_u32_MockAvailableExpression_4_DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_Lambda_694_4e682 {
    #[inline]
    pub unsafe fn call(this: *const Self, l: *mut *mut KnaMap_u32_MockAvailableExpression_4_LeafNode) {
        maglev_KnaMap_u32_MockAvailableExpression_4_DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_Lambda_662_7c208::call((*this).ensure_detached);
        if (**l).base.ref_count > 1 {
            *l = KnaMap_u32_MockAvailableExpression_4::UnshareLeaf((*this).this_, *l);
        }
    }
}

impl KnaMap_i32_i32_4 {
    // Returns true iff every entry `(k, a_val)` in `*this` (excluding entries
    // where `is_empty(a_val)` is true) has a matching key `k` in `bs` with
    // `compare(a_val, b_val)` returning true. Requires `compare(v, v) == true`
    // (reflexivity) so shared subtrees and leaves can be skipped in O(1).
    #[inline]
    pub unsafe fn Includes_Lambda_Lambda(
        this: *const Self,
        bs: *const Self,
        compare: *const KnaMapTest_RunRandomizedDifferentialAgainstStdMap_KnaMap_i32_i32_4_Lambda_288,
        is_empty: KnaMapTest_RunRandomizedDifferentialAgainstStdMap_KnaMap_i32_i32_4_Lambda_289,
    ) -> bool {
        if Self::IsSharedWith(this, bs) {
            return true;
        }
        let mut a = Self::begin(this);
        let mut b = Self::begin(bs);
        while KnaMap_i32_i32_4_const_iterator::op_ne(&raw const a, &Self::end(this)) {
            if KnaMap_i32_i32_4_const_iterator::op_ne(&raw const b, &Self::end(bs))
                && KnaMap_i32_i32_4_const_iterator::CurrentLeaf(&raw const a)
                    == KnaMap_i32_i32_4_const_iterator::CurrentLeaf(&raw const b)
                && KnaMap_i32_i32_4_const_iterator::CurrentIndex(&raw const a)
                    == KnaMap_i32_i32_4_const_iterator::CurrentIndex(&raw const b)
            {
                KnaMap_i32_i32_4_const_iterator::SkipCurrentLeaf(&raw mut a);
                KnaMap_i32_i32_4_const_iterator::SkipCurrentLeaf(&raw mut b);
                continue;
            }
            if KnaMapTest_RunRandomizedDifferentialAgainstStdMap_KnaMap_i32_i32_4_Lambda_289::call(
                &raw const is_empty,
                (*KnaMap_i32_i32_4_const_iterator::op_arrow(&raw const a)).second,
            ) {
                KnaMap_i32_i32_4_const_iterator::op_inc(&raw mut a);
                continue;
            }
            if KnaMap_i32_i32_4_const_iterator::op_eq(&raw const b, &Self::end(bs)) {
                return false;
            }
            while (*KnaMap_i32_i32_4_const_iterator::op_arrow(&raw const b)).first
                < (*KnaMap_i32_i32_4_const_iterator::op_arrow(&raw const a)).first
            {
                KnaMap_i32_i32_4_const_iterator::op_inc(&raw mut b);
                if KnaMap_i32_i32_4_const_iterator::op_eq(&raw const b, &Self::end(bs)) {
                    return false;
                }
            }
            if (*KnaMap_i32_i32_4_const_iterator::op_arrow(&raw const a)).first
                != (*KnaMap_i32_i32_4_const_iterator::op_arrow(&raw const b)).first
            {
                return false;
            }
            if !KnaMapTest_RunRandomizedDifferentialAgainstStdMap_KnaMap_i32_i32_4_Lambda_288::call(
                compare,
                (*KnaMap_i32_i32_4_const_iterator::op_arrow(&raw const a)).second,
                (*KnaMap_i32_i32_4_const_iterator::op_arrow(&raw const b)).second,
            ) {
                return false;
            }
            KnaMap_i32_i32_4_const_iterator::op_inc(&raw mut a);
            KnaMap_i32_i32_4_const_iterator::op_inc(&raw mut b);
        }
        true
    }

    #[inline]
    pub unsafe fn Includes_equal_to_i32_mutrtcvoid(
        this: *const Self,
        bs: *const Self,
        compare: *const equal_to_i32,
        is_empty: *mut rt::c_void,
    ) -> bool {
        if Self::IsSharedWith(this, bs) {
            return true;
        }
        let mut a = Self::begin(this);
        let mut b = Self::begin(bs);
        while KnaMap_i32_i32_4_const_iterator::op_ne(&raw const a, &Self::end(this)) {
            if KnaMap_i32_i32_4_const_iterator::op_ne(&raw const b, &Self::end(bs))
                && KnaMap_i32_i32_4_const_iterator::CurrentLeaf(&raw const a)
                    == KnaMap_i32_i32_4_const_iterator::CurrentLeaf(&raw const b)
                && KnaMap_i32_i32_4_const_iterator::CurrentIndex(&raw const a)
                    == KnaMap_i32_i32_4_const_iterator::CurrentIndex(&raw const b)
            {
                KnaMap_i32_i32_4_const_iterator::SkipCurrentLeaf(&raw mut a);
                KnaMap_i32_i32_4_const_iterator::SkipCurrentLeaf(&raw mut b);
                continue;
            }
            if KnaMap_i32_i32_4_const_iterator::op_eq(&raw const b, &Self::end(bs)) {
                return false;
            }
            while (*KnaMap_i32_i32_4_const_iterator::op_arrow(&raw const b)).first
                < (*KnaMap_i32_i32_4_const_iterator::op_arrow(&raw const a)).first
            {
                KnaMap_i32_i32_4_const_iterator::op_inc(&raw mut b);
                if KnaMap_i32_i32_4_const_iterator::op_eq(&raw const b, &Self::end(bs)) {
                    return false;
                }
            }
            if (*KnaMap_i32_i32_4_const_iterator::op_arrow(&raw const a)).first
                != (*KnaMap_i32_i32_4_const_iterator::op_arrow(&raw const b)).first
            {
                return false;
            }
            if !(*compare).call(
                (*KnaMap_i32_i32_4_const_iterator::op_arrow(&raw const a)).second,
                (*KnaMap_i32_i32_4_const_iterator::op_arrow(&raw const b)).second,
            ) {
                return false;
            }
            KnaMap_i32_i32_4_const_iterator::op_inc(&raw mut a);
            KnaMap_i32_i32_4_const_iterator::op_inc(&raw mut b);
        }
        true
    }
}

impl KnaMap_i32_i32 {
    #[inline]
    pub unsafe fn Includes_Lambda_Lambda(
        this: *const Self,
        bs: *const Self,
        compare: *const KnaMapTest_RunRandomizedDifferentialAgainstStdMap_KnaMap_i32_i32_Lambda_288,
        is_empty: KnaMapTest_RunRandomizedDifferentialAgainstStdMap_KnaMap_i32_i32_Lambda_289,
    ) -> bool {
        if Self::IsSharedWith(this, bs) {
            return true;
        }
        let mut a = Self::begin(this);
        let mut b = Self::begin(bs);
        while KnaMap_i32_i32_const_iterator::op_ne(&raw const a, &Self::end(this)) {
            if KnaMap_i32_i32_const_iterator::op_ne(&raw const b, &Self::end(bs))
                && KnaMap_i32_i32_const_iterator::CurrentLeaf(&raw const a)
                    == KnaMap_i32_i32_const_iterator::CurrentLeaf(&raw const b)
                && KnaMap_i32_i32_const_iterator::CurrentIndex(&raw const a)
                    == KnaMap_i32_i32_const_iterator::CurrentIndex(&raw const b)
            {
                KnaMap_i32_i32_const_iterator::SkipCurrentLeaf(&raw mut a);
                KnaMap_i32_i32_const_iterator::SkipCurrentLeaf(&raw mut b);
                continue;
            }
            if KnaMapTest_RunRandomizedDifferentialAgainstStdMap_KnaMap_i32_i32_Lambda_289::call(
                &raw const is_empty,
                (*KnaMap_i32_i32_const_iterator::op_arrow(&raw const a)).second,
            ) {
                KnaMap_i32_i32_const_iterator::op_inc(&raw mut a);
                continue;
            }
            if KnaMap_i32_i32_const_iterator::op_eq(&raw const b, &Self::end(bs)) {
                return false;
            }
            while (*KnaMap_i32_i32_const_iterator::op_arrow(&raw const b)).first
                < (*KnaMap_i32_i32_const_iterator::op_arrow(&raw const a)).first
            {
                KnaMap_i32_i32_const_iterator::op_inc(&raw mut b);
                if KnaMap_i32_i32_const_iterator::op_eq(&raw const b, &Self::end(bs)) {
                    return false;
                }
            }
            if (*KnaMap_i32_i32_const_iterator::op_arrow(&raw const a)).first
                != (*KnaMap_i32_i32_const_iterator::op_arrow(&raw const b)).first
            {
                return false;
            }
            if !KnaMapTest_RunRandomizedDifferentialAgainstStdMap_KnaMap_i32_i32_Lambda_288::call(
                compare,
                (*KnaMap_i32_i32_const_iterator::op_arrow(&raw const a)).second,
                (*KnaMap_i32_i32_const_iterator::op_arrow(&raw const b)).second,
            ) {
                return false;
            }
            KnaMap_i32_i32_const_iterator::op_inc(&raw mut a);
            KnaMap_i32_i32_const_iterator::op_inc(&raw mut b);
        }
        true
    }

    #[inline]
    pub unsafe fn Includes_equal_to_i32_mutrtcvoid(
        this: *const Self,
        bs: *const Self,
        compare: *const equal_to_i32,
        is_empty: *mut rt::c_void,
    ) -> bool {
        if Self::IsSharedWith(this, bs) {
            return true;
        }
        let mut a = Self::begin(this);
        let mut b = Self::begin(bs);
        while KnaMap_i32_i32_const_iterator::op_ne(&raw const a, &Self::end(this)) {
            if KnaMap_i32_i32_const_iterator::op_ne(&raw const b, &Self::end(bs))
                && KnaMap_i32_i32_const_iterator::CurrentLeaf(&raw const a)
                    == KnaMap_i32_i32_const_iterator::CurrentLeaf(&raw const b)
                && KnaMap_i32_i32_const_iterator::CurrentIndex(&raw const a)
                    == KnaMap_i32_i32_const_iterator::CurrentIndex(&raw const b)
            {
                KnaMap_i32_i32_const_iterator::SkipCurrentLeaf(&raw mut a);
                KnaMap_i32_i32_const_iterator::SkipCurrentLeaf(&raw mut b);
                continue;
            }
            if KnaMap_i32_i32_const_iterator::op_eq(&raw const b, &Self::end(bs)) {
                return false;
            }
            while (*KnaMap_i32_i32_const_iterator::op_arrow(&raw const b)).first
                < (*KnaMap_i32_i32_const_iterator::op_arrow(&raw const a)).first
            {
                KnaMap_i32_i32_const_iterator::op_inc(&raw mut b);
                if KnaMap_i32_i32_const_iterator::op_eq(&raw const b, &Self::end(bs)) {
                    return false;
                }
            }
            if (*KnaMap_i32_i32_const_iterator::op_arrow(&raw const a)).first
                != (*KnaMap_i32_i32_const_iterator::op_arrow(&raw const b)).first
            {
                return false;
            }
            if !(*compare).call(
                (*KnaMap_i32_i32_const_iterator::op_arrow(&raw const a)).second,
                (*KnaMap_i32_i32_const_iterator::op_arrow(&raw const b)).second,
            ) {
                return false;
            }
            KnaMap_i32_i32_const_iterator::op_inc(&raw mut a);
            KnaMap_i32_i32_const_iterator::op_inc(&raw mut b);
        }
        true
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct KnaMap_i32_i32_4_TreeNodeBase {
    pub ref_count: u32,
    pub num_keys: u16,
    pub is_leaf: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct KnaMap_i32_i32_TreeNodeBase {
    pub ref_count: u32,
    pub num_keys: u16,
    pub is_leaf: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct KnaMap_i32_MockNodeInfo_4_TreeNodeBase {
    pub ref_count: u32,
    pub num_keys: u16,
    pub is_leaf: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct KnaMap_i32_KnaMap_i32_i32_4_4_TreeNodeBase {
    pub ref_count: u32,
    pub num_keys: u16,
    pub is_leaf: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct KnaMap_u32_MockAvailableExpression_4_TreeNodeBase {
    pub ref_count: u32,
    pub num_keys: u16,
    pub is_leaf: bool,
}

#[repr(C, align(8))]
#[derive(Clone, Copy)]
pub struct KnaMap_i32_i32_4_LeafNode {
    pub base: KnaMap_i32_i32_4_TreeNodeBase,
    pub storage: [i8; 32],
}

impl KnaMap_i32_i32_4_LeafNode {
    #[inline(always)]
    pub unsafe fn next_free(&self) -> *mut *mut KnaMap_i32_i32_4_LeafNode {
        (&raw const *self as *mut u8).add(8) as *mut *mut KnaMap_i32_i32_4_LeafNode
    }
}

#[repr(C, align(8))]
#[derive(Clone, Copy)]
pub struct KnaMap_i32_i32_LeafNode {
    pub base: KnaMap_i32_i32_TreeNodeBase,
    pub storage: [i8; 64],
}

impl KnaMap_i32_i32_LeafNode {
    #[inline(always)]
    pub unsafe fn next_free(&self) -> *mut *mut KnaMap_i32_i32_LeafNode {
        (&raw const *self as *mut u8).add(8) as *mut *mut KnaMap_i32_i32_LeafNode
    }
}

#[repr(C, align(8))]
#[derive(Clone, Copy)]
pub struct KnaMap_i32_MockNodeInfo_4_LeafNode {
    pub base: KnaMap_i32_MockNodeInfo_4_TreeNodeBase,
    pub storage: [i8; 48],
}

impl KnaMap_i32_MockNodeInfo_4_LeafNode {
    #[inline(always)]
    pub unsafe fn next_free(&self) -> *mut *mut KnaMap_i32_MockNodeInfo_4_LeafNode {
        (&raw const *self as *mut u8).add(8) as *mut *mut KnaMap_i32_MockNodeInfo_4_LeafNode
    }
}

#[repr(C, align(8))]
#[derive(Clone, Copy)]
pub struct KnaMap_i32_KnaMap_i32_i32_4_4_LeafNode {
    pub base: KnaMap_i32_KnaMap_i32_i32_4_4_TreeNodeBase,
    pub storage: [i8; 128],
}

impl KnaMap_i32_KnaMap_i32_i32_4_4_LeafNode {
    #[inline(always)]
    pub unsafe fn next_free(&self) -> *mut *mut KnaMap_i32_KnaMap_i32_i32_4_4_LeafNode {
        (&raw const *self as *mut u8).add(8) as *mut *mut KnaMap_i32_KnaMap_i32_i32_4_4_LeafNode
    }
}

#[repr(C, align(8))]
#[derive(Clone, Copy)]
pub struct KnaMap_u32_MockAvailableExpression_4_LeafNode {
    pub base: KnaMap_u32_MockAvailableExpression_4_TreeNodeBase,
    pub storage: [i8; 48],
}

impl KnaMap_u32_MockAvailableExpression_4_LeafNode {
    #[inline(always)]
    pub unsafe fn next_free(&self) -> *mut *mut KnaMap_u32_MockAvailableExpression_4_LeafNode {
        (&raw const *self as *mut u8).add(8) as *mut *mut KnaMap_u32_MockAvailableExpression_4_LeafNode
    }
}

impl KnaMap_i32_i32_4_LeafNode {
    #[inline]
    pub unsafe fn entries(this: *mut Self) -> *mut pair_i32_i32 {
        launder_pair_i32_i32(&raw mut (*this).storage as *mut pair_i32_i32)
    }
}

impl KnaMap_i32_i32_LeafNode {
    #[inline]
    pub unsafe fn entries(this: *mut Self) -> *mut pair_i32_i32 {
        launder_pair_i32_i32(&raw mut (*this).storage as *mut pair_i32_i32)
    }
}

impl KnaMap_i32_MockNodeInfo_4_LeafNode {
    #[inline]
    pub unsafe fn entries(this: *mut Self) -> *mut pair_i32_MockNodeInfo {
        launder_pair_i32_MockNodeInfo(&raw mut (*this).storage as *mut pair_i32_MockNodeInfo)
    }
}

impl KnaMap_i32_KnaMap_i32_i32_4_4_LeafNode {
    #[inline]
    pub unsafe fn entries(this: *mut Self) -> *mut pair_i32_KnaMap_i32_i32_4 {
        launder_pair_i32_KnaMap_i32_i32_4(&raw mut (*this).storage as *mut pair_i32_KnaMap_i32_i32_4)
    }
}

impl KnaMap_u32_MockAvailableExpression_4_LeafNode {
    #[inline]
    pub unsafe fn entries(this: *mut Self) -> *mut pair_u32_MockAvailableExpression {
        launder_pair_u32_MockAvailableExpression(&raw mut (*this).storage as *mut pair_u32_MockAvailableExpression)
    }
}

impl KnaMap_i32_i32_4_LeafNode {
    #[inline]
    pub unsafe fn entries_const(this: *const Self) -> *const pair_i32_i32 {
        launder_const_pair_i32_i32(&raw const (*this).storage as *const pair_i32_i32)
    }
}

impl KnaMap_i32_i32_LeafNode {
    #[inline]
    pub unsafe fn entries_const(this: *const Self) -> *const pair_i32_i32 {
        launder_const_pair_i32_i32(&raw const (*this).storage as *const pair_i32_i32)
    }
}

impl KnaMap_i32_MockNodeInfo_4_LeafNode {
    #[inline]
    pub unsafe fn entries_const(this: *const Self) -> *const pair_i32_MockNodeInfo {
        launder_const_pair_i32_MockNodeInfo(&raw const (*this).storage as *const pair_i32_MockNodeInfo)
    }
}

impl KnaMap_i32_KnaMap_i32_i32_4_4_LeafNode {
    #[inline]
    pub unsafe fn entries_const(this: *const Self) -> *const pair_i32_KnaMap_i32_i32_4 {
        launder_const_pair_i32_KnaMap_i32_i32_4(&raw const (*this).storage as *const pair_i32_KnaMap_i32_i32_4)
    }
}

impl KnaMap_u32_MockAvailableExpression_4_LeafNode {
    #[inline]
    pub unsafe fn entries_const(this: *const Self) -> *const pair_u32_MockAvailableExpression {
        launder_25c2(&raw const (*this).storage as *const pair_u32_MockAvailableExpression)
    }
}

impl KnaMap_i32_i32_4_LeafNode {
    #[inline]
    pub unsafe fn key(this: *const Self, i: usize) -> *const i32 {
        &raw const (*Self::entries_const(this).add(i)).first
    }
}

impl KnaMap_i32_i32_LeafNode {
    #[inline]
    pub unsafe fn key(this: *const Self, i: usize) -> *const i32 {
        &raw const (*Self::entries_const(this).add(i)).first
    }
}

impl KnaMap_i32_MockNodeInfo_4_LeafNode {
    #[inline]
    pub unsafe fn key(this: *const Self, i: usize) -> *const i32 {
        &raw const (*Self::entries_const(this).add(i)).first
    }
}

impl KnaMap_i32_KnaMap_i32_i32_4_4_LeafNode {
    #[inline]
    pub unsafe fn key(this: *const Self, i: usize) -> *const i32 {
        &raw const (*Self::entries_const(this).add(i)).first
    }
}

impl KnaMap_u32_MockAvailableExpression_4_LeafNode {
    #[inline]
    pub unsafe fn key(this: *const Self, i: usize) -> *const u32 {
        &raw const (*Self::entries_const(this).add(i)).first
    }
}

impl KnaMap_i32_i32_4_LeafNode {
    #[inline]
    pub unsafe fn value(this: *mut Self, i: usize) -> *mut i32 { &raw mut (*Self::entries(this).add(i)).second }
}

impl KnaMap_i32_i32_LeafNode {
    #[inline]
    pub unsafe fn value(this: *mut Self, i: usize) -> *mut i32 { &raw mut (*Self::entries(this).add(i)).second }
}

impl KnaMap_i32_MockNodeInfo_4_LeafNode {
    #[inline]
    pub unsafe fn value(this: *mut Self, i: usize) -> *mut MockNodeInfo {
        &raw mut (*Self::entries(this).add(i)).second
    }
}

impl KnaMap_i32_KnaMap_i32_i32_4_4_LeafNode {
    #[inline]
    pub unsafe fn value(this: *mut Self, i: usize) -> *mut KnaMap_i32_i32_4 {
        &raw mut (*Self::entries(this).add(i)).second
    }
}

impl KnaMap_u32_MockAvailableExpression_4_LeafNode {
    #[inline]
    pub unsafe fn value(this: *mut Self, i: usize) -> *mut MockAvailableExpression {
        &raw mut (*Self::entries(this).add(i)).second
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct KnaMap_i32_i32_4_InternalNode {
    pub base: KnaMap_i32_i32_4_TreeNodeBase,
    pub key_storage: [i8; 16],
    pub children: [*mut KnaMap_i32_i32_4_TreeNodeBase; 5],
}

impl KnaMap_i32_i32_4_InternalNode {
    #[inline(always)]
    pub unsafe fn next_free(&self) -> *mut *mut KnaMap_i32_i32_4_InternalNode {
        (&raw const *self as *mut u8).add(24) as *mut *mut KnaMap_i32_i32_4_InternalNode
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct KnaMap_i32_i32_InternalNode {
    pub base: KnaMap_i32_i32_TreeNodeBase,
    pub key_storage: [i8; 32],
    pub children: [*mut KnaMap_i32_i32_TreeNodeBase; 9],
}

impl KnaMap_i32_i32_InternalNode {
    #[inline(always)]
    pub unsafe fn next_free(&self) -> *mut *mut KnaMap_i32_i32_InternalNode {
        (&raw const *self as *mut u8).add(40) as *mut *mut KnaMap_i32_i32_InternalNode
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct KnaMap_i32_MockNodeInfo_4_InternalNode {
    pub base: KnaMap_i32_MockNodeInfo_4_TreeNodeBase,
    pub key_storage: [i8; 16],
    pub children: [*mut KnaMap_i32_MockNodeInfo_4_TreeNodeBase; 5],
}

impl KnaMap_i32_MockNodeInfo_4_InternalNode {
    #[inline(always)]
    pub unsafe fn next_free(&self) -> *mut *mut KnaMap_i32_MockNodeInfo_4_InternalNode {
        (&raw const *self as *mut u8).add(24) as *mut *mut KnaMap_i32_MockNodeInfo_4_InternalNode
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct KnaMap_i32_KnaMap_i32_i32_4_4_InternalNode {
    pub base: KnaMap_i32_KnaMap_i32_i32_4_4_TreeNodeBase,
    pub key_storage: [i8; 16],
    pub children: [*mut KnaMap_i32_KnaMap_i32_i32_4_4_TreeNodeBase; 5],
}

impl KnaMap_i32_KnaMap_i32_i32_4_4_InternalNode {
    #[inline(always)]
    pub unsafe fn next_free(&self) -> *mut *mut KnaMap_i32_KnaMap_i32_i32_4_4_InternalNode {
        (&raw const *self as *mut u8).add(24) as *mut *mut KnaMap_i32_KnaMap_i32_i32_4_4_InternalNode
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct KnaMap_u32_MockAvailableExpression_4_InternalNode {
    pub base: KnaMap_u32_MockAvailableExpression_4_TreeNodeBase,
    pub key_storage: [i8; 16],
    pub children: [*mut KnaMap_u32_MockAvailableExpression_4_TreeNodeBase; 5],
}

impl KnaMap_u32_MockAvailableExpression_4_InternalNode {
    #[inline(always)]
    pub unsafe fn next_free(&self) -> *mut *mut KnaMap_u32_MockAvailableExpression_4_InternalNode {
        (&raw const *self as *mut u8).add(24) as *mut *mut KnaMap_u32_MockAvailableExpression_4_InternalNode
    }
}

impl KnaMap_i32_i32_4_InternalNode {
    #[inline]
    pub unsafe fn keys(this: *mut Self) -> *mut i32 { launder_i32(&raw mut (*this).key_storage as *mut i32) }
}

impl KnaMap_i32_i32_InternalNode {
    #[inline]
    pub unsafe fn keys(this: *mut Self) -> *mut i32 { launder_i32(&raw mut (*this).key_storage as *mut i32) }
}

impl KnaMap_i32_MockNodeInfo_4_InternalNode {
    #[inline]
    pub unsafe fn keys(this: *mut Self) -> *mut i32 { launder_i32(&raw mut (*this).key_storage as *mut i32) }
}

impl KnaMap_i32_KnaMap_i32_i32_4_4_InternalNode {
    #[inline]
    pub unsafe fn keys(this: *mut Self) -> *mut i32 { launder_i32(&raw mut (*this).key_storage as *mut i32) }
}

impl KnaMap_u32_MockAvailableExpression_4_InternalNode {
    #[inline]
    pub unsafe fn keys(this: *mut Self) -> *mut u32 { launder_u32(&raw mut (*this).key_storage as *mut u32) }
}

impl KnaMap_i32_i32_4_InternalNode {
    #[inline]
    pub unsafe fn keys_const(this: *const Self) -> *const i32 {
        launder_const_i32(&raw const (*this).key_storage as *const i32)
    }
}

impl KnaMap_i32_i32_InternalNode {
    #[inline]
    pub unsafe fn keys_const(this: *const Self) -> *const i32 {
        launder_const_i32(&raw const (*this).key_storage as *const i32)
    }
}

impl KnaMap_i32_MockNodeInfo_4_InternalNode {
    #[inline]
    pub unsafe fn keys_const(this: *const Self) -> *const i32 {
        launder_const_i32(&raw const (*this).key_storage as *const i32)
    }
}

impl KnaMap_i32_KnaMap_i32_i32_4_4_InternalNode {
    #[inline]
    pub unsafe fn keys_const(this: *const Self) -> *const i32 {
        launder_const_i32(&raw const (*this).key_storage as *const i32)
    }
}

impl KnaMap_u32_MockAvailableExpression_4_InternalNode {
    #[inline]
    pub unsafe fn keys_const(this: *const Self) -> *const u32 {
        launder_const_u32(&raw const (*this).key_storage as *const u32)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct KnaMap_i32_i32_4_PathEntry {
    pub parent: *mut KnaMap_i32_i32_4_InternalNode,
    pub child_idx: u16,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct KnaMap_i32_i32_PathEntry {
    pub parent: *mut KnaMap_i32_i32_InternalNode,
    pub child_idx: u16,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct KnaMap_i32_MockNodeInfo_4_PathEntry {
    pub parent: *mut KnaMap_i32_MockNodeInfo_4_InternalNode,
    pub child_idx: u16,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct KnaMap_i32_KnaMap_i32_i32_4_4_PathEntry {
    pub parent: *mut KnaMap_i32_KnaMap_i32_i32_4_4_InternalNode,
    pub child_idx: u16,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct KnaMap_u32_MockAvailableExpression_4_PathEntry {
    pub parent: *mut KnaMap_u32_MockAvailableExpression_4_InternalNode,
    pub child_idx: u16,
}

impl KnaMap_i32_i32_4 {
    #[inline]
    pub unsafe fn IsSharedWith(this: *const Self, other: *const Self) -> bool { (*this).root_ == (*other).root_ }
}

impl KnaMap_i32_i32 {
    #[inline]
    pub unsafe fn IsSharedWith(this: *const Self, other: *const Self) -> bool { (*this).root_ == (*other).root_ }
}

impl KnaMap_i32_MockNodeInfo_4 {
    #[inline]
    pub unsafe fn IsSharedWith(this: *const Self, other: *const Self) -> bool { (*this).root_ == (*other).root_ }
}

impl KnaMap_i32_KnaMap_i32_i32_4_4 {
    #[inline]
    pub unsafe fn IsSharedWith(this: *const Self, other: *const Self) -> bool { (*this).root_ == (*other).root_ }
}

impl KnaMap_u32_MockAvailableExpression_4 {
    #[inline]
    pub unsafe fn IsSharedWith(this: *const Self, other: *const Self) -> bool { (*this).root_ == (*other).root_ }
}

impl KnaMap_i32_i32_4 {
    // LINT.IfChange(KnaMergeSkipShared)
    #[inline]
    pub unsafe fn CanSkipSharedRange_0_0_pair_i32_i32_ptr_Lambda(
        first: *mut pair_i32_i32,
        last: *mut pair_i32_i32,
        merge: *mut KnaMapTest_RunRandomizedDifferentialAgainstStdMap_KnaMap_i32_i32_4_Lambda_264,
    ) -> bool {
        false
    }

    #[inline]
    pub unsafe fn CanSkipSharedRange_0_0_const_iterator_Lambda(
        first: KnaMap_i32_i32_4_const_iterator,
        last: KnaMap_i32_i32_4_const_iterator,
        merge: *mut KnaMapTest_RunRandomizedDifferentialAgainstStdMap_KnaMap_i32_i32_4_Lambda_264,
    ) -> bool {
        false
    }

    #[inline]
    pub unsafe fn CanSkipSharedRange_1_0_pair_i32_i32_ptr_Lambda(
        first: *mut pair_i32_i32,
        last: *mut pair_i32_i32,
        merge: *mut KnaMapTest_RunRandomizedDifferentialAgainstStdMap_KnaMap_i32_i32_4_Lambda_245,
    ) -> bool {
        false
    }

    #[inline]
    pub unsafe fn CanSkipSharedRange_1_0_const_iterator_Lambda(
        first: KnaMap_i32_i32_4_const_iterator,
        last: KnaMap_i32_i32_4_const_iterator,
        merge: *mut KnaMapTest_RunRandomizedDifferentialAgainstStdMap_KnaMap_i32_i32_4_Lambda_245,
    ) -> bool {
        false
    }

    #[inline]
    pub unsafe fn CanSkipSharedRange_1_1_2ba2(
        first: *mut pair_i32_i32,
        last: *mut pair_i32_i32,
        merge: DefaultMergeFunc,
    ) -> bool {
        true
    }

    #[inline]
    pub unsafe fn CanSkipSharedRange_1_1_2a13(
        first: KnaMap_i32_i32_4_const_iterator,
        last: KnaMap_i32_i32_4_const_iterator,
        merge: DefaultMergeFunc,
    ) -> bool {
        true
    }
}

impl KnaMap_i32_i32 {
    #[inline]
    pub unsafe fn CanSkipSharedRange_0_0_pair_i32_i32_ptr_Lambda(
        first: *mut pair_i32_i32,
        last: *mut pair_i32_i32,
        merge: *mut KnaMapTest_RunRandomizedDifferentialAgainstStdMap_KnaMap_i32_i32_Lambda_264,
    ) -> bool {
        false
    }

    #[inline]
    pub unsafe fn CanSkipSharedRange_0_0_const_iterator_Lambda(
        first: KnaMap_i32_i32_const_iterator,
        last: KnaMap_i32_i32_const_iterator,
        merge: *mut KnaMapTest_RunRandomizedDifferentialAgainstStdMap_KnaMap_i32_i32_Lambda_264,
    ) -> bool {
        false
    }

    #[inline]
    pub unsafe fn CanSkipSharedRange_1_0_pair_i32_i32_ptr_Lambda(
        first: *mut pair_i32_i32,
        last: *mut pair_i32_i32,
        merge: *mut KnaMapTest_RunRandomizedDifferentialAgainstStdMap_KnaMap_i32_i32_Lambda_245,
    ) -> bool {
        false
    }

    #[inline]
    pub unsafe fn CanSkipSharedRange_1_0_const_iterator_Lambda(
        first: KnaMap_i32_i32_const_iterator,
        last: KnaMap_i32_i32_const_iterator,
        merge: *mut KnaMapTest_RunRandomizedDifferentialAgainstStdMap_KnaMap_i32_i32_Lambda_245,
    ) -> bool {
        false
    }
}

impl KnaMap_i32_MockNodeInfo_4 {
    #[inline]
    pub unsafe fn CanSkipSharedRange_1_0_1251(
        first: *mut pair_i32_MockNodeInfo,
        last: *mut pair_i32_MockNodeInfo,
        merge: *mut KnaMapTest_DestructivelyMergeWithNodeInfoAndAvailableExpressionFlavors_Test_TestBody_Lambda_439,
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
        let mut unstable_entry: *const pair_i32_MockNodeInfo = std::ptr::null::<pair_i32_MockNodeInfo>();
        let mut it = first;
        while it != last {
            if (*it).second.no_info_available() {
                return false;
            }
            if unstable_entry.is_null() && (*it).second.any_map_is_unstable() && !(*it).second.maps_are_stale() {
                unstable_entry = it;
            }
            it = it.add(1);
        }
        if !unstable_entry.is_null() {
            let mut temp_val = (*unstable_entry).second;
            KnaMapTest_DestructivelyMergeWithNodeInfoAndAvailableExpressionFlavors_Test_TestBody_Lambda_439::call(
                merge,
                &raw const (*unstable_entry).first,
                &raw mut temp_val,
                &raw const (*unstable_entry).second,
            );
        }
        true
    }

    #[inline]
    pub unsafe fn CanSkipSharedRange_1_0_2610(
        first: *mut pair_i32_MockNodeInfo,
        last: *mut pair_i32_MockNodeInfo,
        merge: *mut KnaMapTest_DestructivelyMergeWithNodeInfoAndAvailableExpressionFlavors_Test_TestBody_Lambda_456,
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
        let mut unstable_entry: *const pair_i32_MockNodeInfo = std::ptr::null::<pair_i32_MockNodeInfo>();
        let mut it = first;
        while it != last {
            if (*it).second.no_info_available() {
                return false;
            }
            if unstable_entry.is_null() && (*it).second.any_map_is_unstable() && !(*it).second.maps_are_stale() {
                unstable_entry = it;
            }
            it = it.add(1);
        }
        if !unstable_entry.is_null() {}
        true
    }

    #[inline]
    pub unsafe fn maglev_CanSkipSharedRange_1_0_const_iterator_Lambda_const_iterator_const_iterator_Lambda_ref_804_a3a79(
        first: KnaMap_i32_MockNodeInfo_4_const_iterator,
        last: KnaMap_i32_MockNodeInfo_4_const_iterator,
        merge: *mut KnaMapTest_DestructivelyMergeWithNodeInfoAndAvailableExpressionFlavors_Test_TestBody_Lambda_439,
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
        let mut unstable_entry: *const pair_i32_MockNodeInfo = std::ptr::null::<pair_i32_MockNodeInfo>();
        let mut it = first;
        while KnaMap_i32_MockNodeInfo_4_const_iterator::op_ne(&raw const it, &raw const last) {
            if (*KnaMap_i32_MockNodeInfo_4_const_iterator::op_arrow(&raw const it)).second.no_info_available() {
                return false;
            }
            if unstable_entry.is_null()
                && (*KnaMap_i32_MockNodeInfo_4_const_iterator::op_arrow(&raw const it)).second.any_map_is_unstable()
                && !(*KnaMap_i32_MockNodeInfo_4_const_iterator::op_arrow(&raw const it)).second.maps_are_stale()
            {
                unstable_entry = KnaMap_i32_MockNodeInfo_4_const_iterator::op_deref(&raw const it);
            }
            KnaMap_i32_MockNodeInfo_4_const_iterator::op_inc(&raw mut it);
        }
        if !unstable_entry.is_null() {
            let mut temp_val = (*unstable_entry).second;
            KnaMapTest_DestructivelyMergeWithNodeInfoAndAvailableExpressionFlavors_Test_TestBody_Lambda_439::call(
                merge,
                &raw const (*unstable_entry).first,
                &raw mut temp_val,
                &raw const (*unstable_entry).second,
            );
        }
        true
    }

    #[inline]
    pub unsafe fn maglev_CanSkipSharedRange_1_0_const_iterator_Lambda_const_iterator_const_iterator_Lambda_ref_804_c8f5a(
        first: KnaMap_i32_MockNodeInfo_4_const_iterator,
        last: KnaMap_i32_MockNodeInfo_4_const_iterator,
        merge: *mut KnaMapTest_DestructivelyMergeWithNodeInfoAndAvailableExpressionFlavors_Test_TestBody_Lambda_456,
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
        let mut unstable_entry: *const pair_i32_MockNodeInfo = std::ptr::null::<pair_i32_MockNodeInfo>();
        let mut it = first;
        while KnaMap_i32_MockNodeInfo_4_const_iterator::op_ne(&raw const it, &raw const last) {
            if (*KnaMap_i32_MockNodeInfo_4_const_iterator::op_arrow(&raw const it)).second.no_info_available() {
                return false;
            }
            if unstable_entry.is_null()
                && (*KnaMap_i32_MockNodeInfo_4_const_iterator::op_arrow(&raw const it)).second.any_map_is_unstable()
                && !(*KnaMap_i32_MockNodeInfo_4_const_iterator::op_arrow(&raw const it)).second.maps_are_stale()
            {
                unstable_entry = KnaMap_i32_MockNodeInfo_4_const_iterator::op_deref(&raw const it);
            }
            KnaMap_i32_MockNodeInfo_4_const_iterator::op_inc(&raw mut it);
        }
        if !unstable_entry.is_null() {}
        true
    }
}

impl KnaMap_i32_KnaMap_i32_i32_4_4 {
    #[inline]
    pub unsafe fn CanSkipSharedRange_1_0_0202(
        first: *mut pair_i32_KnaMap_i32_i32_4,
        last: *mut pair_i32_KnaMap_i32_i32_4,
        merge: *mut KnaMapTest_FindConstVsMutableAndSharedInnerMapDestructiveMerge_Test_TestBody_Lambda,
    ) -> bool {
        // `LoadedPropertyMap` (`KnaMap<PropertyKey, PropertyObjectMap>`) retains
        // an entry only if its merged inner map is non-empty, while
        // `ClearLoadedPropertiesForKey` clears an inner map in place without
        // erasing the outer entry. Only skip the merge if every inner map is
        // non-empty.
        let mut it = first;
        while it != last {
            if KnaMap_i32_i32_4::empty(&raw const (*it).second) {
                return false;
            }
            it = it.add(1);
        }
        true
    }

    #[inline]
    pub unsafe fn CanSkipSharedRange_1_0_const_iterator_Lambda(
        first: KnaMap_i32_KnaMap_i32_i32_4_4_const_iterator,
        last: KnaMap_i32_KnaMap_i32_i32_4_4_const_iterator,
        merge: *mut KnaMapTest_FindConstVsMutableAndSharedInnerMapDestructiveMerge_Test_TestBody_Lambda,
    ) -> bool {
        // `LoadedPropertyMap` (`KnaMap<PropertyKey, PropertyObjectMap>`) retains
        // an entry only if its merged inner map is non-empty, while
        // `ClearLoadedPropertiesForKey` clears an inner map in place without
        // erasing the outer entry. Only skip the merge if every inner map is
        // non-empty.
        let mut it = first;
        while KnaMap_i32_KnaMap_i32_i32_4_4_const_iterator::op_ne(&raw const it, &raw const last) {
            if KnaMap_i32_i32_4::empty(
                &raw const (*KnaMap_i32_KnaMap_i32_i32_4_4_const_iterator::op_arrow(&raw const it)).second,
            ) {
                return false;
            }
            KnaMap_i32_KnaMap_i32_i32_4_4_const_iterator::op_inc(&raw mut it);
        }
        true
    }
}

impl KnaMap_u32_MockAvailableExpression_4 {
    #[inline]
    pub unsafe fn CanSkipSharedRange_1_0_fc71(
        first: *mut pair_u32_MockAvailableExpression,
        last: *mut pair_u32_MockAvailableExpression,
        merge: *mut KnaMapTest_DestructivelyMergeWithNodeInfoAndAvailableExpressionFlavors_Test_TestBody_Lambda_475,
    ) -> bool {
        let mut it = first;
        while it != last {
            let temp_val = (*it).second;
            if !KnaMapTest_DestructivelyMergeWithNodeInfoAndAvailableExpressionFlavors_Test_TestBody_Lambda_475::call(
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
    pub unsafe fn CanSkipSharedRange_1_0_9aba(
        first: *mut pair_u32_MockAvailableExpression,
        last: *mut pair_u32_MockAvailableExpression,
        merge: *mut KnaMapTest_DestructivelyMergeWithNodeInfoAndAvailableExpressionFlavors_Test_TestBody_Lambda_489,
    ) -> bool {
        let mut it = first;
        while it != last {
            let temp_val = (*it).second;
            if !KnaMapTest_DestructivelyMergeWithNodeInfoAndAvailableExpressionFlavors_Test_TestBody_Lambda_489::call(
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
    pub unsafe fn maglev_CanSkipSharedRange_1_0_const_iterator_Lambda_const_iterator_const_iterator_Lambda_ref_804_0cac1(
        first: KnaMap_u32_MockAvailableExpression_4_const_iterator,
        last: KnaMap_u32_MockAvailableExpression_4_const_iterator,
        merge: *mut KnaMapTest_DestructivelyMergeWithNodeInfoAndAvailableExpressionFlavors_Test_TestBody_Lambda_475,
    ) -> bool {
        let mut it = first;
        while KnaMap_u32_MockAvailableExpression_4_const_iterator::op_ne(&raw const it, &raw const last) {
            let temp_val = (*KnaMap_u32_MockAvailableExpression_4_const_iterator::op_arrow(&raw const it)).second;
            if !KnaMapTest_DestructivelyMergeWithNodeInfoAndAvailableExpressionFlavors_Test_TestBody_Lambda_475::call(
                merge,
                &raw const (*KnaMap_u32_MockAvailableExpression_4_const_iterator::op_arrow(&raw const it)).first,
                temp_val,
                (*KnaMap_u32_MockAvailableExpression_4_const_iterator::op_arrow(&raw const it)).second,
            ) {
                return false;
            }
            KnaMap_u32_MockAvailableExpression_4_const_iterator::op_inc(&raw mut it);
        }
        true
    }

    #[inline]
    pub unsafe fn maglev_CanSkipSharedRange_1_0_const_iterator_Lambda_const_iterator_const_iterator_Lambda_ref_804_28d00(
        first: KnaMap_u32_MockAvailableExpression_4_const_iterator,
        last: KnaMap_u32_MockAvailableExpression_4_const_iterator,
        merge: *mut KnaMapTest_DestructivelyMergeWithNodeInfoAndAvailableExpressionFlavors_Test_TestBody_Lambda_489,
    ) -> bool {
        let mut it = first;
        while KnaMap_u32_MockAvailableExpression_4_const_iterator::op_ne(&raw const it, &raw const last) {
            let temp_val = (*KnaMap_u32_MockAvailableExpression_4_const_iterator::op_arrow(&raw const it)).second;
            if !KnaMapTest_DestructivelyMergeWithNodeInfoAndAvailableExpressionFlavors_Test_TestBody_Lambda_489::call(
                merge,
                &raw const (*KnaMap_u32_MockAvailableExpression_4_const_iterator::op_arrow(&raw const it)).first,
                temp_val,
                (*KnaMap_u32_MockAvailableExpression_4_const_iterator::op_arrow(&raw const it)).second,
            ) {
                return false;
            }
            KnaMap_u32_MockAvailableExpression_4_const_iterator::op_inc(&raw mut it);
        }
        true
    }
}

impl KnaMap_i32_i32_4 {
    // Tests whether a tentatively mutated copy `a` (initialized from `b`) is
    // identical to `b`, allowing `EraseIf`, `MutateValues`, and
    // `DestructivelyMergeWith` to avoid unsharing a leaf when a callback leaves
    // the value unchanged.
    #[inline]
    pub unsafe fn ValueEquals(a: i32, b: i32) -> bool { a == b }
}

impl KnaMap_i32_i32 {
    #[inline]
    pub unsafe fn ValueEquals(a: i32, b: i32) -> bool { a == b }
}

impl KnaMap_i32_MockNodeInfo_4 {
    #[inline]
    pub unsafe fn ValueEquals(a: MockNodeInfo, b: MockNodeInfo) -> bool { a.op_eq(b) }
}

impl KnaMap_i32_KnaMap_i32_i32_4_4 {
    #[inline]
    pub unsafe fn ValueEquals(a: *const KnaMap_i32_i32_4, b: *const KnaMap_i32_i32_4) -> bool {
        // `a` was copy-constructed from `b` before invoking the callback; if the
        // callback did not mutate `a`, `a.root_ == b.root_`.
        KnaMap_i32_i32_4::IsSharedWith(a, b)
    }
}

impl KnaMap_u32_MockAvailableExpression_4 {
    #[inline]
    pub unsafe fn ValueEquals(a: MockAvailableExpression, b: MockAvailableExpression) -> bool { a.op_eq(b) }
}

impl KnaMap_i32_i32_4 {
    #[inline]
    pub unsafe fn SetKey(node: *mut KnaMap_i32_i32_4_InternalNode, i: usize, k: i32) {
        rt::new_at(KnaMap_i32_i32_4_InternalNode::keys(node).add(i), k);
    }
}

impl KnaMap_i32_i32 {
    #[inline]
    pub unsafe fn SetKey(node: *mut KnaMap_i32_i32_InternalNode, i: usize, k: i32) {
        rt::new_at(KnaMap_i32_i32_InternalNode::keys(node).add(i), k);
    }
}

impl KnaMap_i32_MockNodeInfo_4 {
    #[inline]
    pub unsafe fn SetKey(node: *mut KnaMap_i32_MockNodeInfo_4_InternalNode, i: usize, k: i32) {
        rt::new_at(KnaMap_i32_MockNodeInfo_4_InternalNode::keys(node).add(i), k);
    }
}

impl KnaMap_i32_KnaMap_i32_i32_4_4 {
    #[inline]
    pub unsafe fn SetKey(node: *mut KnaMap_i32_KnaMap_i32_i32_4_4_InternalNode, i: usize, k: i32) {
        rt::new_at(KnaMap_i32_KnaMap_i32_i32_4_4_InternalNode::keys(node).add(i), k);
    }
}

impl KnaMap_u32_MockAvailableExpression_4 {
    #[inline]
    pub unsafe fn SetKey(node: *mut KnaMap_u32_MockAvailableExpression_4_InternalNode, i: usize, k: u32) {
        rt::new_at(KnaMap_u32_MockAvailableExpression_4_InternalNode::keys(node).add(i), k);
    }
}

impl KnaMap_i32_i32_4 {
    #[inline]
    pub unsafe fn FindChildIndex(node: *const KnaMap_i32_i32_4_InternalNode, k: *const i32) -> usize {
        let mut i: usize = 0;
        let count = (*node).base.num_keys as usize;
        let keys = KnaMap_i32_i32_4_InternalNode::keys_const(node);
        while i < count && *k >= *keys.add(i) {
            i = i.wrapping_add(1);
        }
        i
    }
}

impl KnaMap_i32_i32 {
    #[inline]
    pub unsafe fn FindChildIndex(node: *const KnaMap_i32_i32_InternalNode, k: *const i32) -> usize {
        let mut i: usize = 0;
        let count = (*node).base.num_keys as usize;
        let keys = KnaMap_i32_i32_InternalNode::keys_const(node);
        while i < count && *k >= *keys.add(i) {
            i = i.wrapping_add(1);
        }
        i
    }
}

impl KnaMap_i32_MockNodeInfo_4 {
    #[inline]
    pub unsafe fn FindChildIndex(node: *const KnaMap_i32_MockNodeInfo_4_InternalNode, k: *const i32) -> usize {
        let mut i: usize = 0;
        let count = (*node).base.num_keys as usize;
        let keys = KnaMap_i32_MockNodeInfo_4_InternalNode::keys_const(node);
        while i < count && *k >= *keys.add(i) {
            i = i.wrapping_add(1);
        }
        i
    }
}

impl KnaMap_i32_KnaMap_i32_i32_4_4 {
    #[inline]
    pub unsafe fn FindChildIndex(node: *const KnaMap_i32_KnaMap_i32_i32_4_4_InternalNode, k: *const i32) -> usize {
        let mut i: usize = 0;
        let count = (*node).base.num_keys as usize;
        let keys = KnaMap_i32_KnaMap_i32_i32_4_4_InternalNode::keys_const(node);
        while i < count && *k >= *keys.add(i) {
            i = i.wrapping_add(1);
        }
        i
    }
}

impl KnaMap_u32_MockAvailableExpression_4 {
    #[inline]
    pub unsafe fn FindChildIndex(
        node: *const KnaMap_u32_MockAvailableExpression_4_InternalNode,
        k: *const u32,
    ) -> usize {
        let mut i: usize = 0;
        let count = (*node).base.num_keys as usize;
        let keys = KnaMap_u32_MockAvailableExpression_4_InternalNode::keys_const(node);
        while i < count && *k >= *keys.add(i) {
            i = i.wrapping_add(1);
        }
        i
    }
}

impl KnaMap_i32_i32_4 {
    #[inline]
    pub unsafe fn LowerBound(leaf: *const KnaMap_i32_i32_4_LeafNode, k: *const i32) -> usize {
        let mut i: usize = 0;
        let count = (*leaf).base.num_keys as usize;
        let entries = KnaMap_i32_i32_4_LeafNode::entries_const(leaf);
        while i < count && (*entries.add(i)).first < *k {
            i = i.wrapping_add(1);
        }
        i
    }
}

impl KnaMap_i32_i32 {
    #[inline]
    pub unsafe fn LowerBound(leaf: *const KnaMap_i32_i32_LeafNode, k: *const i32) -> usize {
        let mut i: usize = 0;
        let count = (*leaf).base.num_keys as usize;
        let entries = KnaMap_i32_i32_LeafNode::entries_const(leaf);
        while i < count && (*entries.add(i)).first < *k {
            i = i.wrapping_add(1);
        }
        i
    }
}

impl KnaMap_i32_MockNodeInfo_4 {
    #[inline]
    pub unsafe fn LowerBound(leaf: *const KnaMap_i32_MockNodeInfo_4_LeafNode, k: *const i32) -> usize {
        let mut i: usize = 0;
        let count = (*leaf).base.num_keys as usize;
        let entries = KnaMap_i32_MockNodeInfo_4_LeafNode::entries_const(leaf);
        while i < count && (*entries.add(i)).first < *k {
            i = i.wrapping_add(1);
        }
        i
    }
}

impl KnaMap_i32_KnaMap_i32_i32_4_4 {
    #[inline]
    pub unsafe fn LowerBound(leaf: *const KnaMap_i32_KnaMap_i32_i32_4_4_LeafNode, k: *const i32) -> usize {
        let mut i: usize = 0;
        let count = (*leaf).base.num_keys as usize;
        let entries = KnaMap_i32_KnaMap_i32_i32_4_4_LeafNode::entries_const(leaf);
        while i < count && (*entries.add(i)).first < *k {
            i = i.wrapping_add(1);
        }
        i
    }
}

impl KnaMap_u32_MockAvailableExpression_4 {
    #[inline]
    pub unsafe fn LowerBound(leaf: *const KnaMap_u32_MockAvailableExpression_4_LeafNode, k: *const u32) -> usize {
        let mut i: usize = 0;
        let count = (*leaf).base.num_keys as usize;
        let entries = KnaMap_u32_MockAvailableExpression_4_LeafNode::entries_const(leaf);
        while i < count && (*entries.add(i)).first < *k {
            i = i.wrapping_add(1);
        }
        i
    }
}

impl KnaMap_i32_i32_4 {
    #[inline]
    pub unsafe fn MinKey(mut node: *const KnaMap_i32_i32_4_TreeNodeBase) -> *const i32 {
        while !(*node).is_leaf {
            node = (*(node as *const KnaMap_i32_i32_4_InternalNode)).children[0];
        }
        KnaMap_i32_i32_4_LeafNode::key(node as *const KnaMap_i32_i32_4_LeafNode, 0)
    }
}

impl KnaMap_i32_i32 {
    #[inline]
    pub unsafe fn MinKey(mut node: *const KnaMap_i32_i32_TreeNodeBase) -> *const i32 {
        while !(*node).is_leaf {
            node = (*(node as *const KnaMap_i32_i32_InternalNode)).children[0];
        }
        KnaMap_i32_i32_LeafNode::key(node as *const KnaMap_i32_i32_LeafNode, 0)
    }
}

impl KnaMap_i32_MockNodeInfo_4 {
    #[inline]
    pub unsafe fn MinKey(mut node: *const KnaMap_i32_MockNodeInfo_4_TreeNodeBase) -> *const i32 {
        while !(*node).is_leaf {
            node = (*(node as *const KnaMap_i32_MockNodeInfo_4_InternalNode)).children[0];
        }
        KnaMap_i32_MockNodeInfo_4_LeafNode::key(node as *const KnaMap_i32_MockNodeInfo_4_LeafNode, 0)
    }
}

impl KnaMap_i32_KnaMap_i32_i32_4_4 {
    #[inline]
    pub unsafe fn MinKey(mut node: *const KnaMap_i32_KnaMap_i32_i32_4_4_TreeNodeBase) -> *const i32 {
        while !(*node).is_leaf {
            node = (*(node as *const KnaMap_i32_KnaMap_i32_i32_4_4_InternalNode)).children[0];
        }
        KnaMap_i32_KnaMap_i32_i32_4_4_LeafNode::key(node as *const KnaMap_i32_KnaMap_i32_i32_4_4_LeafNode, 0)
    }
}

impl KnaMap_u32_MockAvailableExpression_4 {
    #[inline]
    pub unsafe fn MinKey(mut node: *const KnaMap_u32_MockAvailableExpression_4_TreeNodeBase) -> *const u32 {
        while !(*node).is_leaf {
            node = (*(node as *const KnaMap_u32_MockAvailableExpression_4_InternalNode)).children[0];
        }
        KnaMap_u32_MockAvailableExpression_4_LeafNode::key(
            node as *const KnaMap_u32_MockAvailableExpression_4_LeafNode,
            0,
        )
    }
}

impl KnaMap_i32_i32_4 {
    #[inline]
    pub unsafe fn AllocLeaf(this: *mut Self) -> *mut KnaMap_i32_i32_4_LeafNode {
        let mut node = std::ptr::null_mut::<KnaMap_i32_i32_4_LeafNode>();
        if !(*(*this).pool_).free_leaves.is_null() {
            node = (*(*this).pool_).free_leaves;
            (*(*this).pool_).free_leaves = *(*node).next_free();
        } else {
            node = Zone::internal_Allocate_LeafNode_usize_55_be527(
                (*(*this).pool_).zone,
                size_of::<KnaMap_i32_i32_4_LeafNode>(),
            ) as *mut KnaMap_i32_i32_4_LeafNode;
        }
        (*node).base.ref_count = 1;
        (*node).base.num_keys = 0;
        (*node).base.is_leaf = true;
        node
    }
}

impl KnaMap_i32_i32 {
    #[inline]
    pub unsafe fn AllocLeaf(this: *mut Self) -> *mut KnaMap_i32_i32_LeafNode {
        let mut node = std::ptr::null_mut::<KnaMap_i32_i32_LeafNode>();
        if !(*(*this).pool_).free_leaves.is_null() {
            node = (*(*this).pool_).free_leaves;
            (*(*this).pool_).free_leaves = *(*node).next_free();
        } else {
            node = Zone::internal_Allocate_LeafNode_usize_55_11119(
                (*(*this).pool_).zone,
                size_of::<KnaMap_i32_i32_LeafNode>(),
            ) as *mut KnaMap_i32_i32_LeafNode;
        }
        (*node).base.ref_count = 1;
        (*node).base.num_keys = 0;
        (*node).base.is_leaf = true;
        node
    }
}

impl KnaMap_i32_MockNodeInfo_4 {
    #[inline]
    pub unsafe fn AllocLeaf(this: *mut Self) -> *mut KnaMap_i32_MockNodeInfo_4_LeafNode {
        let mut node = std::ptr::null_mut::<KnaMap_i32_MockNodeInfo_4_LeafNode>();
        if !(*(*this).pool_).free_leaves.is_null() {
            node = (*(*this).pool_).free_leaves;
            (*(*this).pool_).free_leaves = *(*node).next_free();
        } else {
            node = Zone::internal_Allocate_LeafNode_usize_55_2474e(
                (*(*this).pool_).zone,
                size_of::<KnaMap_i32_MockNodeInfo_4_LeafNode>(),
            ) as *mut KnaMap_i32_MockNodeInfo_4_LeafNode;
        }
        (*node).base.ref_count = 1;
        (*node).base.num_keys = 0;
        (*node).base.is_leaf = true;
        node
    }
}

impl KnaMap_i32_KnaMap_i32_i32_4_4 {
    #[inline]
    pub unsafe fn AllocLeaf(this: *mut Self) -> *mut KnaMap_i32_KnaMap_i32_i32_4_4_LeafNode {
        let mut node = std::ptr::null_mut::<KnaMap_i32_KnaMap_i32_i32_4_4_LeafNode>();
        if !(*(*this).pool_).free_leaves.is_null() {
            node = (*(*this).pool_).free_leaves;
            (*(*this).pool_).free_leaves = *(*node).next_free();
        } else {
            node = Zone::internal_Allocate_LeafNode_usize_55_6a0f5(
                (*(*this).pool_).zone,
                size_of::<KnaMap_i32_KnaMap_i32_i32_4_4_LeafNode>(),
            ) as *mut KnaMap_i32_KnaMap_i32_i32_4_4_LeafNode;
        }
        (*node).base.ref_count = 1;
        (*node).base.num_keys = 0;
        (*node).base.is_leaf = true;
        node
    }
}

impl KnaMap_u32_MockAvailableExpression_4 {
    #[inline]
    pub unsafe fn AllocLeaf(this: *mut Self) -> *mut KnaMap_u32_MockAvailableExpression_4_LeafNode {
        let mut node = std::ptr::null_mut::<KnaMap_u32_MockAvailableExpression_4_LeafNode>();
        if !(*(*this).pool_).free_leaves.is_null() {
            node = (*(*this).pool_).free_leaves;
            (*(*this).pool_).free_leaves = *(*node).next_free();
        } else {
            node = Zone::internal_Allocate_LeafNode_usize_55_5aa8a(
                (*(*this).pool_).zone,
                size_of::<KnaMap_u32_MockAvailableExpression_4_LeafNode>(),
            ) as *mut KnaMap_u32_MockAvailableExpression_4_LeafNode;
        }
        (*node).base.ref_count = 1;
        (*node).base.num_keys = 0;
        (*node).base.is_leaf = true;
        node
    }
}

impl KnaMap_i32_i32_4 {
    #[inline]
    pub unsafe fn AllocInternal(this: *mut Self) -> *mut KnaMap_i32_i32_4_InternalNode {
        let mut node = std::ptr::null_mut::<KnaMap_i32_i32_4_InternalNode>();
        if !(*(*this).pool_).free_internals.is_null() {
            node = (*(*this).pool_).free_internals;
            (*(*this).pool_).free_internals = *(*node).next_free();
        } else {
            node = Zone::internal_Allocate_InternalNode_usize_55_61352(
                (*(*this).pool_).zone,
                size_of::<KnaMap_i32_i32_4_InternalNode>(),
            ) as *mut KnaMap_i32_i32_4_InternalNode;
        }
        (*node).base.ref_count = 1;
        (*node).base.num_keys = 0;
        (*node).base.is_leaf = false;
        node
    }
}

impl KnaMap_i32_i32 {
    #[inline]
    pub unsafe fn AllocInternal(this: *mut Self) -> *mut KnaMap_i32_i32_InternalNode {
        let mut node = std::ptr::null_mut::<KnaMap_i32_i32_InternalNode>();
        if !(*(*this).pool_).free_internals.is_null() {
            node = (*(*this).pool_).free_internals;
            (*(*this).pool_).free_internals = *(*node).next_free();
        } else {
            node = Zone::internal_Allocate_InternalNode_usize_55_f7282(
                (*(*this).pool_).zone,
                size_of::<KnaMap_i32_i32_InternalNode>(),
            ) as *mut KnaMap_i32_i32_InternalNode;
        }
        (*node).base.ref_count = 1;
        (*node).base.num_keys = 0;
        (*node).base.is_leaf = false;
        node
    }
}

impl KnaMap_i32_MockNodeInfo_4 {
    #[inline]
    pub unsafe fn AllocInternal(this: *mut Self) -> *mut KnaMap_i32_MockNodeInfo_4_InternalNode {
        let mut node = std::ptr::null_mut::<KnaMap_i32_MockNodeInfo_4_InternalNode>();
        if !(*(*this).pool_).free_internals.is_null() {
            node = (*(*this).pool_).free_internals;
            (*(*this).pool_).free_internals = *(*node).next_free();
        } else {
            node = Zone::internal_Allocate_InternalNode_usize_55_90ad5(
                (*(*this).pool_).zone,
                size_of::<KnaMap_i32_MockNodeInfo_4_InternalNode>(),
            ) as *mut KnaMap_i32_MockNodeInfo_4_InternalNode;
        }
        (*node).base.ref_count = 1;
        (*node).base.num_keys = 0;
        (*node).base.is_leaf = false;
        node
    }
}

impl KnaMap_i32_KnaMap_i32_i32_4_4 {
    #[inline]
    pub unsafe fn AllocInternal(this: *mut Self) -> *mut KnaMap_i32_KnaMap_i32_i32_4_4_InternalNode {
        let mut node = std::ptr::null_mut::<KnaMap_i32_KnaMap_i32_i32_4_4_InternalNode>();
        if !(*(*this).pool_).free_internals.is_null() {
            node = (*(*this).pool_).free_internals;
            (*(*this).pool_).free_internals = *(*node).next_free();
        } else {
            node = Zone::internal_Allocate_InternalNode_usize_55_656ac(
                (*(*this).pool_).zone,
                size_of::<KnaMap_i32_KnaMap_i32_i32_4_4_InternalNode>(),
            ) as *mut KnaMap_i32_KnaMap_i32_i32_4_4_InternalNode;
        }
        (*node).base.ref_count = 1;
        (*node).base.num_keys = 0;
        (*node).base.is_leaf = false;
        node
    }
}

impl KnaMap_u32_MockAvailableExpression_4 {
    #[inline]
    pub unsafe fn AllocInternal(this: *mut Self) -> *mut KnaMap_u32_MockAvailableExpression_4_InternalNode {
        let mut node = std::ptr::null_mut::<KnaMap_u32_MockAvailableExpression_4_InternalNode>();
        if !(*(*this).pool_).free_internals.is_null() {
            node = (*(*this).pool_).free_internals;
            (*(*this).pool_).free_internals = *(*node).next_free();
        } else {
            node = Zone::internal_Allocate_InternalNode_usize_55_50907(
                (*(*this).pool_).zone,
                size_of::<KnaMap_u32_MockAvailableExpression_4_InternalNode>(),
            ) as *mut KnaMap_u32_MockAvailableExpression_4_InternalNode;
        }
        (*node).base.ref_count = 1;
        (*node).base.num_keys = 0;
        (*node).base.is_leaf = false;
        node
    }
}

impl KnaMap_i32_i32_4 {
    #[inline]
    pub unsafe fn AddRef(node: *mut KnaMap_i32_i32_4_TreeNodeBase) {
        if !node.is_null() {
            (*node).ref_count = (*node).ref_count.wrapping_add(1);
        }
    }
}

impl KnaMap_i32_i32 {
    #[inline]
    pub unsafe fn AddRef(node: *mut KnaMap_i32_i32_TreeNodeBase) {
        if !node.is_null() {
            (*node).ref_count = (*node).ref_count.wrapping_add(1);
        }
    }
}

impl KnaMap_i32_MockNodeInfo_4 {
    #[inline]
    pub unsafe fn AddRef(node: *mut KnaMap_i32_MockNodeInfo_4_TreeNodeBase) {
        if !node.is_null() {
            (*node).ref_count = (*node).ref_count.wrapping_add(1);
        }
    }
}

impl KnaMap_i32_KnaMap_i32_i32_4_4 {
    #[inline]
    pub unsafe fn AddRef(node: *mut KnaMap_i32_KnaMap_i32_i32_4_4_TreeNodeBase) {
        if !node.is_null() {
            (*node).ref_count = (*node).ref_count.wrapping_add(1);
        }
    }
}

impl KnaMap_u32_MockAvailableExpression_4 {
    #[inline]
    pub unsafe fn AddRef(node: *mut KnaMap_u32_MockAvailableExpression_4_TreeNodeBase) {
        if !node.is_null() {
            (*node).ref_count = (*node).ref_count.wrapping_add(1);
        }
    }
}

impl KnaMap_i32_i32_4 {
    #[inline]
    pub unsafe fn Release(this: *mut Self, node: *mut KnaMap_i32_i32_4_TreeNodeBase) {
        if node.is_null() {
            return;
        }
        (*node).ref_count = (*node).ref_count.wrapping_sub(1);
        if (*node).ref_count > 0 {
            return;
        }
        if (*node).is_leaf {
            let leaf = node as *mut KnaMap_i32_i32_4_LeafNode;
            let entries = KnaMap_i32_i32_4_LeafNode::entries(leaf);
            *(*leaf).next_free() = (*(*this).pool_).free_leaves;
            (*(*this).pool_).free_leaves = leaf;
        } else {
            let internal = node as *mut KnaMap_i32_i32_4_InternalNode;
            let mut i: usize = 0;
            let n = (*internal).base.num_keys as usize;
            while i <= n {
                Self::Release(this, *(&raw mut (*internal).children as *mut *mut KnaMap_i32_i32_4_TreeNodeBase).add(i));
                i = i.wrapping_add(1);
            }
            *(*internal).next_free() = (*(*this).pool_).free_internals;
            (*(*this).pool_).free_internals = internal;
        }
    }
}

impl KnaMap_i32_i32 {
    #[inline]
    pub unsafe fn Release(this: *mut Self, node: *mut KnaMap_i32_i32_TreeNodeBase) {
        if node.is_null() {
            return;
        }
        (*node).ref_count = (*node).ref_count.wrapping_sub(1);
        if (*node).ref_count > 0 {
            return;
        }
        if (*node).is_leaf {
            let leaf = node as *mut KnaMap_i32_i32_LeafNode;
            let entries = KnaMap_i32_i32_LeafNode::entries(leaf);
            *(*leaf).next_free() = (*(*this).pool_).free_leaves;
            (*(*this).pool_).free_leaves = leaf;
        } else {
            let internal = node as *mut KnaMap_i32_i32_InternalNode;
            let mut i: usize = 0;
            let n = (*internal).base.num_keys as usize;
            while i <= n {
                Self::Release(this, *(&raw mut (*internal).children as *mut *mut KnaMap_i32_i32_TreeNodeBase).add(i));
                i = i.wrapping_add(1);
            }
            *(*internal).next_free() = (*(*this).pool_).free_internals;
            (*(*this).pool_).free_internals = internal;
        }
    }
}

impl KnaMap_i32_MockNodeInfo_4 {
    #[inline]
    pub unsafe fn Release(this: *mut Self, node: *mut KnaMap_i32_MockNodeInfo_4_TreeNodeBase) {
        if node.is_null() {
            return;
        }
        (*node).ref_count = (*node).ref_count.wrapping_sub(1);
        if (*node).ref_count > 0 {
            return;
        }
        if (*node).is_leaf {
            let leaf = node as *mut KnaMap_i32_MockNodeInfo_4_LeafNode;
            let entries = KnaMap_i32_MockNodeInfo_4_LeafNode::entries(leaf);
            *(*leaf).next_free() = (*(*this).pool_).free_leaves;
            (*(*this).pool_).free_leaves = leaf;
        } else {
            let internal = node as *mut KnaMap_i32_MockNodeInfo_4_InternalNode;
            let mut i: usize = 0;
            let n = (*internal).base.num_keys as usize;
            while i <= n {
                Self::Release(
                    this,
                    *(&raw mut (*internal).children as *mut *mut KnaMap_i32_MockNodeInfo_4_TreeNodeBase).add(i),
                );
                i = i.wrapping_add(1);
            }
            *(*internal).next_free() = (*(*this).pool_).free_internals;
            (*(*this).pool_).free_internals = internal;
        }
    }
}

impl KnaMap_i32_KnaMap_i32_i32_4_4 {
    #[inline]
    pub unsafe fn Release(this: *mut Self, node: *mut KnaMap_i32_KnaMap_i32_i32_4_4_TreeNodeBase) {
        if node.is_null() {
            return;
        }
        (*node).ref_count = (*node).ref_count.wrapping_sub(1);
        if (*node).ref_count > 0 {
            return;
        }
        if (*node).is_leaf {
            let leaf = node as *mut KnaMap_i32_KnaMap_i32_i32_4_4_LeafNode;
            let entries = KnaMap_i32_KnaMap_i32_i32_4_4_LeafNode::entries(leaf);
            let mut i: usize = 0;
            let n = (*leaf).base.num_keys as usize;
            while i < n {
                pair_i32_KnaMap_i32_i32_4::dtor(entries.add(i));
                i = i.wrapping_add(1);
            }
            *(*leaf).next_free() = (*(*this).pool_).free_leaves;
            (*(*this).pool_).free_leaves = leaf;
        } else {
            let internal = node as *mut KnaMap_i32_KnaMap_i32_i32_4_4_InternalNode;
            let mut i: usize = 0;
            let n = (*internal).base.num_keys as usize;
            while i <= n {
                Self::Release(
                    this,
                    *(&raw mut (*internal).children as *mut *mut KnaMap_i32_KnaMap_i32_i32_4_4_TreeNodeBase).add(i),
                );
                i = i.wrapping_add(1);
            }
            *(*internal).next_free() = (*(*this).pool_).free_internals;
            (*(*this).pool_).free_internals = internal;
        }
    }
}

impl KnaMap_u32_MockAvailableExpression_4 {
    #[inline]
    pub unsafe fn Release(this: *mut Self, node: *mut KnaMap_u32_MockAvailableExpression_4_TreeNodeBase) {
        if node.is_null() {
            return;
        }
        (*node).ref_count = (*node).ref_count.wrapping_sub(1);
        if (*node).ref_count > 0 {
            return;
        }
        if (*node).is_leaf {
            let leaf = node as *mut KnaMap_u32_MockAvailableExpression_4_LeafNode;
            let entries = KnaMap_u32_MockAvailableExpression_4_LeafNode::entries(leaf);
            *(*leaf).next_free() = (*(*this).pool_).free_leaves;
            (*(*this).pool_).free_leaves = leaf;
        } else {
            let internal = node as *mut KnaMap_u32_MockAvailableExpression_4_InternalNode;
            let mut i: usize = 0;
            let n = (*internal).base.num_keys as usize;
            while i <= n {
                Self::Release(
                    this,
                    *(&raw mut (*internal).children as *mut *mut KnaMap_u32_MockAvailableExpression_4_TreeNodeBase)
                        .add(i),
                );
                i = i.wrapping_add(1);
            }
            *(*internal).next_free() = (*(*this).pool_).free_internals;
            (*(*this).pool_).free_internals = internal;
        }
    }
}

impl KnaMap_i32_i32_4 {
    #[inline]
    pub unsafe fn UnshareLeaf(
        this: *mut Self,
        old_leaf: *mut KnaMap_i32_i32_4_LeafNode,
    ) -> *mut KnaMap_i32_i32_4_LeafNode {
        let new_leaf = Self::AllocLeaf(this);
        let count = (*old_leaf).base.num_keys as usize;
        (*new_leaf).base.num_keys = count as u16;
        let src = KnaMap_i32_i32_4_LeafNode::entries(old_leaf) as *const pair_i32_i32;
        let dst = KnaMap_i32_i32_4_LeafNode::entries(new_leaf);
        for i in 0..count {
            rt::new_at(dst.add(i), *src.add(i));
        }
        (*old_leaf).base.ref_count = (*old_leaf).base.ref_count.wrapping_sub(1);
        new_leaf
    }
}

impl KnaMap_i32_i32 {
    #[inline]
    pub unsafe fn UnshareLeaf(this: *mut Self, old_leaf: *mut KnaMap_i32_i32_LeafNode) -> *mut KnaMap_i32_i32_LeafNode {
        let new_leaf = Self::AllocLeaf(this);
        let count = (*old_leaf).base.num_keys as usize;
        (*new_leaf).base.num_keys = count as u16;
        let src = KnaMap_i32_i32_LeafNode::entries(old_leaf) as *const pair_i32_i32;
        let dst = KnaMap_i32_i32_LeafNode::entries(new_leaf);
        for i in 0..count {
            rt::new_at(dst.add(i), *src.add(i));
        }
        (*old_leaf).base.ref_count = (*old_leaf).base.ref_count.wrapping_sub(1);
        new_leaf
    }
}

impl KnaMap_i32_MockNodeInfo_4 {
    #[inline]
    pub unsafe fn UnshareLeaf(
        this: *mut Self,
        old_leaf: *mut KnaMap_i32_MockNodeInfo_4_LeafNode,
    ) -> *mut KnaMap_i32_MockNodeInfo_4_LeafNode {
        let new_leaf = Self::AllocLeaf(this);
        let count = (*old_leaf).base.num_keys as usize;
        (*new_leaf).base.num_keys = count as u16;
        let src = KnaMap_i32_MockNodeInfo_4_LeafNode::entries(old_leaf) as *const pair_i32_MockNodeInfo;
        let dst = KnaMap_i32_MockNodeInfo_4_LeafNode::entries(new_leaf);
        for i in 0..count {
            rt::new_at(dst.add(i), *src.add(i));
        }
        (*old_leaf).base.ref_count = (*old_leaf).base.ref_count.wrapping_sub(1);
        new_leaf
    }
}

impl KnaMap_i32_KnaMap_i32_i32_4_4 {
    #[inline]
    pub unsafe fn UnshareLeaf(
        this: *mut Self,
        old_leaf: *mut KnaMap_i32_KnaMap_i32_i32_4_4_LeafNode,
    ) -> *mut KnaMap_i32_KnaMap_i32_i32_4_4_LeafNode {
        let new_leaf = Self::AllocLeaf(this);
        let count = (*old_leaf).base.num_keys as usize;
        (*new_leaf).base.num_keys = count as u16;
        let src = KnaMap_i32_KnaMap_i32_i32_4_4_LeafNode::entries(old_leaf) as *const pair_i32_KnaMap_i32_i32_4;
        let dst = KnaMap_i32_KnaMap_i32_i32_4_4_LeafNode::entries(new_leaf);
        for i in 0..count {
            rt::new_at(dst.add(i), pair_i32_KnaMap_i32_i32_4::__Cr_new_pair_i32_KnaMap_i32_i32_4_ref_fcef8(src.add(i)));
        }
        (*old_leaf).base.ref_count = (*old_leaf).base.ref_count.wrapping_sub(1);
        new_leaf
    }
}

impl KnaMap_u32_MockAvailableExpression_4 {
    #[inline]
    pub unsafe fn UnshareLeaf(
        this: *mut Self,
        old_leaf: *mut KnaMap_u32_MockAvailableExpression_4_LeafNode,
    ) -> *mut KnaMap_u32_MockAvailableExpression_4_LeafNode {
        let new_leaf = Self::AllocLeaf(this);
        let count = (*old_leaf).base.num_keys as usize;
        (*new_leaf).base.num_keys = count as u16;
        let src =
            KnaMap_u32_MockAvailableExpression_4_LeafNode::entries(old_leaf) as *const pair_u32_MockAvailableExpression;
        let dst = KnaMap_u32_MockAvailableExpression_4_LeafNode::entries(new_leaf);
        for i in 0..count {
            rt::new_at(dst.add(i), *src.add(i));
        }
        (*old_leaf).base.ref_count = (*old_leaf).base.ref_count.wrapping_sub(1);
        new_leaf
    }
}

impl KnaMap_i32_i32_4 {
    #[inline]
    pub unsafe fn UnshareInternal(
        this: *mut Self,
        old_internal: *mut KnaMap_i32_i32_4_InternalNode,
    ) -> *mut KnaMap_i32_i32_4_InternalNode {
        let new_internal = Self::AllocInternal(this);
        let count = (*old_internal).base.num_keys as usize;
        (*new_internal).base.num_keys = count as u16;
        let src_keys = KnaMap_i32_i32_4_InternalNode::keys(old_internal) as *const i32;
        for i in 0..count {
            Self::SetKey(new_internal, i, *src_keys.add(i));
        }
        let mut i: usize = 0;
        while i <= count {
            let child = *(&raw mut (*old_internal).children as *mut *mut KnaMap_i32_i32_4_TreeNodeBase).add(i);
            Self::AddRef(child);
            *(&raw mut (*new_internal).children as *mut *mut KnaMap_i32_i32_4_TreeNodeBase).add(i) = child;
            i = i.wrapping_add(1);
        }
        (*old_internal).base.ref_count = (*old_internal).base.ref_count.wrapping_sub(1);
        new_internal
    }
}

impl KnaMap_i32_i32 {
    #[inline]
    pub unsafe fn UnshareInternal(
        this: *mut Self,
        old_internal: *mut KnaMap_i32_i32_InternalNode,
    ) -> *mut KnaMap_i32_i32_InternalNode {
        let new_internal = Self::AllocInternal(this);
        let count = (*old_internal).base.num_keys as usize;
        (*new_internal).base.num_keys = count as u16;
        let src_keys = KnaMap_i32_i32_InternalNode::keys(old_internal) as *const i32;
        for i in 0..count {
            Self::SetKey(new_internal, i, *src_keys.add(i));
        }
        let mut i: usize = 0;
        while i <= count {
            let child = *(&raw mut (*old_internal).children as *mut *mut KnaMap_i32_i32_TreeNodeBase).add(i);
            Self::AddRef(child);
            *(&raw mut (*new_internal).children as *mut *mut KnaMap_i32_i32_TreeNodeBase).add(i) = child;
            i = i.wrapping_add(1);
        }
        (*old_internal).base.ref_count = (*old_internal).base.ref_count.wrapping_sub(1);
        new_internal
    }
}

impl KnaMap_i32_MockNodeInfo_4 {
    #[inline]
    pub unsafe fn UnshareInternal(
        this: *mut Self,
        old_internal: *mut KnaMap_i32_MockNodeInfo_4_InternalNode,
    ) -> *mut KnaMap_i32_MockNodeInfo_4_InternalNode {
        let new_internal = Self::AllocInternal(this);
        let count = (*old_internal).base.num_keys as usize;
        (*new_internal).base.num_keys = count as u16;
        let src_keys = KnaMap_i32_MockNodeInfo_4_InternalNode::keys(old_internal) as *const i32;
        for i in 0..count {
            Self::SetKey(new_internal, i, *src_keys.add(i));
        }
        let mut i: usize = 0;
        while i <= count {
            let child = *(&raw mut (*old_internal).children as *mut *mut KnaMap_i32_MockNodeInfo_4_TreeNodeBase).add(i);
            Self::AddRef(child);
            *(&raw mut (*new_internal).children as *mut *mut KnaMap_i32_MockNodeInfo_4_TreeNodeBase).add(i) = child;
            i = i.wrapping_add(1);
        }
        (*old_internal).base.ref_count = (*old_internal).base.ref_count.wrapping_sub(1);
        new_internal
    }
}

impl KnaMap_i32_KnaMap_i32_i32_4_4 {
    #[inline]
    pub unsafe fn UnshareInternal(
        this: *mut Self,
        old_internal: *mut KnaMap_i32_KnaMap_i32_i32_4_4_InternalNode,
    ) -> *mut KnaMap_i32_KnaMap_i32_i32_4_4_InternalNode {
        let new_internal = Self::AllocInternal(this);
        let count = (*old_internal).base.num_keys as usize;
        (*new_internal).base.num_keys = count as u16;
        let src_keys = KnaMap_i32_KnaMap_i32_i32_4_4_InternalNode::keys(old_internal) as *const i32;
        for i in 0..count {
            Self::SetKey(new_internal, i, *src_keys.add(i));
        }
        let mut i: usize = 0;
        while i <= count {
            let child =
                *(&raw mut (*old_internal).children as *mut *mut KnaMap_i32_KnaMap_i32_i32_4_4_TreeNodeBase).add(i);
            Self::AddRef(child);
            *(&raw mut (*new_internal).children as *mut *mut KnaMap_i32_KnaMap_i32_i32_4_4_TreeNodeBase).add(i) = child;
            i = i.wrapping_add(1);
        }
        (*old_internal).base.ref_count = (*old_internal).base.ref_count.wrapping_sub(1);
        new_internal
    }
}

impl KnaMap_u32_MockAvailableExpression_4 {
    #[inline]
    pub unsafe fn UnshareInternal(
        this: *mut Self,
        old_internal: *mut KnaMap_u32_MockAvailableExpression_4_InternalNode,
    ) -> *mut KnaMap_u32_MockAvailableExpression_4_InternalNode {
        let new_internal = Self::AllocInternal(this);
        let count = (*old_internal).base.num_keys as usize;
        (*new_internal).base.num_keys = count as u16;
        let src_keys = KnaMap_u32_MockAvailableExpression_4_InternalNode::keys(old_internal) as *const u32;
        for i in 0..count {
            Self::SetKey(new_internal, i, *src_keys.add(i));
        }
        let mut i: usize = 0;
        while i <= count {
            let child = *(&raw mut (*old_internal).children
                as *mut *mut KnaMap_u32_MockAvailableExpression_4_TreeNodeBase)
                .add(i);
            Self::AddRef(child);
            *(&raw mut (*new_internal).children as *mut *mut KnaMap_u32_MockAvailableExpression_4_TreeNodeBase)
                .add(i) = child;
            i = i.wrapping_add(1);
        }
        (*old_internal).base.ref_count = (*old_internal).base.ref_count.wrapping_sub(1);
        new_internal
    }
}

impl KnaMap_i32_i32_4 {
    #[inline]
    pub unsafe fn UnsharePathToLeaf(
        this: *mut Self,
        path: *mut KnaMap_i32_i32_4_PathEntry,
        depth: usize,
        mut leaf: *mut KnaMap_i32_i32_4_LeafNode,
    ) -> *mut KnaMap_i32_i32_4_LeafNode {
        if depth == 0 {
            if (*leaf).base.ref_count > 1 {
                leaf = Self::UnshareLeaf(this, leaf);
                (*this).root_ = leaf as *mut KnaMap_i32_i32_4_TreeNodeBase;
            }
            return leaf;
        }
        if (*(*path.add(0)).parent).base.ref_count > 1 {
            (*path.add(0)).parent = Self::UnshareInternal(this, (*path.add(0)).parent);
            (*this).root_ = (*path.add(0)).parent as *mut KnaMap_i32_i32_4_TreeNodeBase;
        }
        for d in 1..depth {
            if (*(*path.add(d)).parent).base.ref_count > 1 {
                (*path.add(d)).parent = Self::UnshareInternal(this, (*path.add(d)).parent);
                *(&raw mut (*(*path.add(d.wrapping_sub(1))).parent).children
                    as *mut *mut KnaMap_i32_i32_4_TreeNodeBase)
                    .offset((*path.add(d.wrapping_sub(1))).child_idx as isize) =
                    (*path.add(d)).parent as *mut KnaMap_i32_i32_4_TreeNodeBase;
            }
        }
        if (*leaf).base.ref_count > 1 {
            leaf = Self::UnshareLeaf(this, leaf);
            *(&raw mut (*(*path.add(depth.wrapping_sub(1))).parent).children
                as *mut *mut KnaMap_i32_i32_4_TreeNodeBase)
                .offset((*path.add(depth.wrapping_sub(1))).child_idx as isize) =
                leaf as *mut KnaMap_i32_i32_4_TreeNodeBase;
        }
        leaf
    }
}

impl KnaMap_i32_i32 {
    #[inline]
    pub unsafe fn UnsharePathToLeaf(
        this: *mut Self,
        path: *mut KnaMap_i32_i32_PathEntry,
        depth: usize,
        mut leaf: *mut KnaMap_i32_i32_LeafNode,
    ) -> *mut KnaMap_i32_i32_LeafNode {
        if depth == 0 {
            if (*leaf).base.ref_count > 1 {
                leaf = Self::UnshareLeaf(this, leaf);
                (*this).root_ = leaf as *mut KnaMap_i32_i32_TreeNodeBase;
            }
            return leaf;
        }
        if (*(*path.add(0)).parent).base.ref_count > 1 {
            (*path.add(0)).parent = Self::UnshareInternal(this, (*path.add(0)).parent);
            (*this).root_ = (*path.add(0)).parent as *mut KnaMap_i32_i32_TreeNodeBase;
        }
        for d in 1..depth {
            if (*(*path.add(d)).parent).base.ref_count > 1 {
                (*path.add(d)).parent = Self::UnshareInternal(this, (*path.add(d)).parent);
                *(&raw mut (*(*path.add(d.wrapping_sub(1))).parent).children
                    as *mut *mut KnaMap_i32_i32_TreeNodeBase)
                    .offset((*path.add(d.wrapping_sub(1))).child_idx as isize) =
                    (*path.add(d)).parent as *mut KnaMap_i32_i32_TreeNodeBase;
            }
        }
        if (*leaf).base.ref_count > 1 {
            leaf = Self::UnshareLeaf(this, leaf);
            *(&raw mut (*(*path.add(depth.wrapping_sub(1))).parent).children
                as *mut *mut KnaMap_i32_i32_TreeNodeBase)
                .offset((*path.add(depth.wrapping_sub(1))).child_idx as isize) =
                leaf as *mut KnaMap_i32_i32_TreeNodeBase;
        }
        leaf
    }
}

impl KnaMap_i32_MockNodeInfo_4 {
    #[inline]
    pub unsafe fn UnsharePathToLeaf(
        this: *mut Self,
        path: *mut KnaMap_i32_MockNodeInfo_4_PathEntry,
        depth: usize,
        mut leaf: *mut KnaMap_i32_MockNodeInfo_4_LeafNode,
    ) -> *mut KnaMap_i32_MockNodeInfo_4_LeafNode {
        if depth == 0 {
            if (*leaf).base.ref_count > 1 {
                leaf = Self::UnshareLeaf(this, leaf);
                (*this).root_ = leaf as *mut KnaMap_i32_MockNodeInfo_4_TreeNodeBase;
            }
            return leaf;
        }
        if (*(*path.add(0)).parent).base.ref_count > 1 {
            (*path.add(0)).parent = Self::UnshareInternal(this, (*path.add(0)).parent);
            (*this).root_ = (*path.add(0)).parent as *mut KnaMap_i32_MockNodeInfo_4_TreeNodeBase;
        }
        for d in 1..depth {
            if (*(*path.add(d)).parent).base.ref_count > 1 {
                (*path.add(d)).parent = Self::UnshareInternal(this, (*path.add(d)).parent);
                *(&raw mut (*(*path.add(d.wrapping_sub(1))).parent).children
                    as *mut *mut KnaMap_i32_MockNodeInfo_4_TreeNodeBase)
                    .offset((*path.add(d.wrapping_sub(1))).child_idx as isize) =
                    (*path.add(d)).parent as *mut KnaMap_i32_MockNodeInfo_4_TreeNodeBase;
            }
        }
        if (*leaf).base.ref_count > 1 {
            leaf = Self::UnshareLeaf(this, leaf);
            *(&raw mut (*(*path.add(depth.wrapping_sub(1))).parent).children
                as *mut *mut KnaMap_i32_MockNodeInfo_4_TreeNodeBase)
                .offset((*path.add(depth.wrapping_sub(1))).child_idx as isize) =
                leaf as *mut KnaMap_i32_MockNodeInfo_4_TreeNodeBase;
        }
        leaf
    }
}

impl KnaMap_i32_KnaMap_i32_i32_4_4 {
    #[inline]
    pub unsafe fn UnsharePathToLeaf(
        this: *mut Self,
        path: *mut KnaMap_i32_KnaMap_i32_i32_4_4_PathEntry,
        depth: usize,
        mut leaf: *mut KnaMap_i32_KnaMap_i32_i32_4_4_LeafNode,
    ) -> *mut KnaMap_i32_KnaMap_i32_i32_4_4_LeafNode {
        if depth == 0 {
            if (*leaf).base.ref_count > 1 {
                leaf = Self::UnshareLeaf(this, leaf);
                (*this).root_ = leaf as *mut KnaMap_i32_KnaMap_i32_i32_4_4_TreeNodeBase;
            }
            return leaf;
        }
        if (*(*path.add(0)).parent).base.ref_count > 1 {
            (*path.add(0)).parent = Self::UnshareInternal(this, (*path.add(0)).parent);
            (*this).root_ = (*path.add(0)).parent as *mut KnaMap_i32_KnaMap_i32_i32_4_4_TreeNodeBase;
        }
        for d in 1..depth {
            if (*(*path.add(d)).parent).base.ref_count > 1 {
                (*path.add(d)).parent = Self::UnshareInternal(this, (*path.add(d)).parent);
                *(&raw mut (*(*path.add(d.wrapping_sub(1))).parent).children
                    as *mut *mut KnaMap_i32_KnaMap_i32_i32_4_4_TreeNodeBase)
                    .offset((*path.add(d.wrapping_sub(1))).child_idx as isize) =
                    (*path.add(d)).parent as *mut KnaMap_i32_KnaMap_i32_i32_4_4_TreeNodeBase;
            }
        }
        if (*leaf).base.ref_count > 1 {
            leaf = Self::UnshareLeaf(this, leaf);
            *(&raw mut (*(*path.add(depth.wrapping_sub(1))).parent).children
                as *mut *mut KnaMap_i32_KnaMap_i32_i32_4_4_TreeNodeBase)
                .offset((*path.add(depth.wrapping_sub(1))).child_idx as isize) =
                leaf as *mut KnaMap_i32_KnaMap_i32_i32_4_4_TreeNodeBase;
        }
        leaf
    }
}

impl KnaMap_u32_MockAvailableExpression_4 {
    #[inline]
    pub unsafe fn UnsharePathToLeaf(
        this: *mut Self,
        path: *mut KnaMap_u32_MockAvailableExpression_4_PathEntry,
        depth: usize,
        mut leaf: *mut KnaMap_u32_MockAvailableExpression_4_LeafNode,
    ) -> *mut KnaMap_u32_MockAvailableExpression_4_LeafNode {
        if depth == 0 {
            if (*leaf).base.ref_count > 1 {
                leaf = Self::UnshareLeaf(this, leaf);
                (*this).root_ = leaf as *mut KnaMap_u32_MockAvailableExpression_4_TreeNodeBase;
            }
            return leaf;
        }
        if (*(*path.add(0)).parent).base.ref_count > 1 {
            (*path.add(0)).parent = Self::UnshareInternal(this, (*path.add(0)).parent);
            (*this).root_ = (*path.add(0)).parent as *mut KnaMap_u32_MockAvailableExpression_4_TreeNodeBase;
        }
        for d in 1..depth {
            if (*(*path.add(d)).parent).base.ref_count > 1 {
                (*path.add(d)).parent = Self::UnshareInternal(this, (*path.add(d)).parent);
                *(&raw mut (*(*path.add(d.wrapping_sub(1))).parent).children
                    as *mut *mut KnaMap_u32_MockAvailableExpression_4_TreeNodeBase)
                    .offset((*path.add(d.wrapping_sub(1))).child_idx as isize) =
                    (*path.add(d)).parent as *mut KnaMap_u32_MockAvailableExpression_4_TreeNodeBase;
            }
        }
        if (*leaf).base.ref_count > 1 {
            leaf = Self::UnshareLeaf(this, leaf);
            *(&raw mut (*(*path.add(depth.wrapping_sub(1))).parent).children
                as *mut *mut KnaMap_u32_MockAvailableExpression_4_TreeNodeBase)
                .offset((*path.add(depth.wrapping_sub(1))).child_idx as isize) =
                leaf as *mut KnaMap_u32_MockAvailableExpression_4_TreeNodeBase;
        }
        leaf
    }
}

impl KnaMap_i32_i32_4 {
    #[inline]
    pub unsafe fn FindConstIterator(this: *const Self, k: *const i32) -> KnaMap_i32_i32_4_const_iterator {
        if (*this).root_.is_null() {
            return {
                rt::local!(v_1, KnaMap_i32_i32_4_const_iterator);
                KnaMap_i32_i32_4_const_iterator::ctor(v_1);
                *v_1
            };
        }
        let mut curr = (*this).root_ as *const KnaMap_i32_i32_4_TreeNodeBase;
        while !(*curr).is_leaf {
            let internal = curr as *const KnaMap_i32_i32_4_InternalNode;
            curr = *(&raw const (*internal).children as *const *mut KnaMap_i32_i32_4_TreeNodeBase)
                .add(Self::FindChildIndex(internal, k));
        }
        let leaf = curr as *const KnaMap_i32_i32_4_LeafNode;
        let pos = Self::LowerBound(leaf, k);
        if pos < (*leaf).base.num_keys as usize && *KnaMap_i32_i32_4_LeafNode::key(leaf, pos) == *k {
            return {
                rt::local!(v_2, KnaMap_i32_i32_4_const_iterator);
                KnaMap_i32_i32_4_const_iterator::ctor_LeafNode_ptr(v_2, leaf, pos as u16);
                *v_2
            };
        }
        {
            rt::local!(v_3, KnaMap_i32_i32_4_const_iterator);
            KnaMap_i32_i32_4_const_iterator::ctor(v_3);
            *v_3
        }
    }
}

impl KnaMap_i32_i32 {
    #[inline]
    pub unsafe fn FindConstIterator(this: *const Self, k: *const i32) -> KnaMap_i32_i32_const_iterator {
        if (*this).root_.is_null() {
            return {
                rt::local!(v_1, KnaMap_i32_i32_const_iterator);
                KnaMap_i32_i32_const_iterator::ctor(v_1);
                *v_1
            };
        }
        let mut curr = (*this).root_ as *const KnaMap_i32_i32_TreeNodeBase;
        while !(*curr).is_leaf {
            let internal = curr as *const KnaMap_i32_i32_InternalNode;
            curr = *(&raw const (*internal).children as *const *mut KnaMap_i32_i32_TreeNodeBase)
                .add(Self::FindChildIndex(internal, k));
        }
        let leaf = curr as *const KnaMap_i32_i32_LeafNode;
        let pos = Self::LowerBound(leaf, k);
        if pos < (*leaf).base.num_keys as usize && *KnaMap_i32_i32_LeafNode::key(leaf, pos) == *k {
            return {
                rt::local!(v_2, KnaMap_i32_i32_const_iterator);
                KnaMap_i32_i32_const_iterator::ctor_LeafNode_ptr(v_2, leaf, pos as u16);
                *v_2
            };
        }
        {
            rt::local!(v_3, KnaMap_i32_i32_const_iterator);
            KnaMap_i32_i32_const_iterator::ctor(v_3);
            *v_3
        }
    }
}

impl KnaMap_i32_MockNodeInfo_4 {
    #[inline]
    pub unsafe fn FindConstIterator(this: *const Self, k: *const i32) -> KnaMap_i32_MockNodeInfo_4_const_iterator {
        if (*this).root_.is_null() {
            return {
                rt::local!(v_1, KnaMap_i32_MockNodeInfo_4_const_iterator);
                KnaMap_i32_MockNodeInfo_4_const_iterator::ctor(v_1);
                *v_1
            };
        }
        let mut curr = (*this).root_ as *const KnaMap_i32_MockNodeInfo_4_TreeNodeBase;
        while !(*curr).is_leaf {
            let internal = curr as *const KnaMap_i32_MockNodeInfo_4_InternalNode;
            curr = *(&raw const (*internal).children as *const *mut KnaMap_i32_MockNodeInfo_4_TreeNodeBase)
                .add(Self::FindChildIndex(internal, k));
        }
        let leaf = curr as *const KnaMap_i32_MockNodeInfo_4_LeafNode;
        let pos = Self::LowerBound(leaf, k);
        if pos < (*leaf).base.num_keys as usize && *KnaMap_i32_MockNodeInfo_4_LeafNode::key(leaf, pos) == *k {
            return {
                rt::local!(v_2, KnaMap_i32_MockNodeInfo_4_const_iterator);
                KnaMap_i32_MockNodeInfo_4_const_iterator::ctor_LeafNode_ptr(v_2, leaf, pos as u16);
                *v_2
            };
        }
        {
            rt::local!(v_3, KnaMap_i32_MockNodeInfo_4_const_iterator);
            KnaMap_i32_MockNodeInfo_4_const_iterator::ctor(v_3);
            *v_3
        }
    }
}

impl KnaMap_i32_KnaMap_i32_i32_4_4 {
    #[inline]
    pub unsafe fn FindConstIterator(this: *const Self, k: *const i32) -> KnaMap_i32_KnaMap_i32_i32_4_4_const_iterator {
        if (*this).root_.is_null() {
            return {
                rt::local!(v_1, KnaMap_i32_KnaMap_i32_i32_4_4_const_iterator);
                KnaMap_i32_KnaMap_i32_i32_4_4_const_iterator::ctor(v_1);
                *v_1
            };
        }
        let mut curr = (*this).root_ as *const KnaMap_i32_KnaMap_i32_i32_4_4_TreeNodeBase;
        while !(*curr).is_leaf {
            let internal = curr as *const KnaMap_i32_KnaMap_i32_i32_4_4_InternalNode;
            curr = *(&raw const (*internal).children as *const *mut KnaMap_i32_KnaMap_i32_i32_4_4_TreeNodeBase)
                .add(Self::FindChildIndex(internal, k));
        }
        let leaf = curr as *const KnaMap_i32_KnaMap_i32_i32_4_4_LeafNode;
        let pos = Self::LowerBound(leaf, k);
        if pos < (*leaf).base.num_keys as usize && *KnaMap_i32_KnaMap_i32_i32_4_4_LeafNode::key(leaf, pos) == *k {
            return {
                rt::local!(v_2, KnaMap_i32_KnaMap_i32_i32_4_4_const_iterator);
                KnaMap_i32_KnaMap_i32_i32_4_4_const_iterator::ctor_LeafNode_ptr(v_2, leaf, pos as u16);
                *v_2
            };
        }
        {
            rt::local!(v_3, KnaMap_i32_KnaMap_i32_i32_4_4_const_iterator);
            KnaMap_i32_KnaMap_i32_i32_4_4_const_iterator::ctor(v_3);
            *v_3
        }
    }
}

impl KnaMap_u32_MockAvailableExpression_4 {
    #[inline]
    pub unsafe fn FindConstIterator(
        this: *const Self,
        k: *const u32,
    ) -> KnaMap_u32_MockAvailableExpression_4_const_iterator {
        if (*this).root_.is_null() {
            return {
                rt::local!(v_1, KnaMap_u32_MockAvailableExpression_4_const_iterator);
                KnaMap_u32_MockAvailableExpression_4_const_iterator::ctor(v_1);
                *v_1
            };
        }
        let mut curr = (*this).root_ as *const KnaMap_u32_MockAvailableExpression_4_TreeNodeBase;
        while !(*curr).is_leaf {
            let internal = curr as *const KnaMap_u32_MockAvailableExpression_4_InternalNode;
            curr = *(&raw const (*internal).children as *const *mut KnaMap_u32_MockAvailableExpression_4_TreeNodeBase)
                .add(Self::FindChildIndex(internal, k));
        }
        let leaf = curr as *const KnaMap_u32_MockAvailableExpression_4_LeafNode;
        let pos = Self::LowerBound(leaf, k);
        if pos < (*leaf).base.num_keys as usize && *KnaMap_u32_MockAvailableExpression_4_LeafNode::key(leaf, pos) == *k
        {
            return {
                rt::local!(v_2, KnaMap_u32_MockAvailableExpression_4_const_iterator);
                KnaMap_u32_MockAvailableExpression_4_const_iterator::ctor_LeafNode_ptr(v_2, leaf, pos as u16);
                *v_2
            };
        }
        {
            rt::local!(v_3, KnaMap_u32_MockAvailableExpression_4_const_iterator);
            KnaMap_u32_MockAvailableExpression_4_const_iterator::ctor(v_3);
            *v_3
        }
    }
}

impl KnaMap_i32_i32_4 {
    #[inline]
    pub unsafe fn FindEntry(this: *const Self, k: *const i32) -> *const pair_i32_i32 {
        let it = Self::FindConstIterator(this, k);
        if KnaMap_i32_i32_4_const_iterator::op_ne(&raw const it, &Self::end(this)) {
            KnaMap_i32_i32_4_const_iterator::op_deref(&raw const it)
        } else {
            std::ptr::null::<pair_i32_i32>()
        }
    }
}

impl KnaMap_i32_i32 {
    #[inline]
    pub unsafe fn FindEntry(this: *const Self, k: *const i32) -> *const pair_i32_i32 {
        let it = Self::FindConstIterator(this, k);
        if KnaMap_i32_i32_const_iterator::op_ne(&raw const it, &Self::end(this)) {
            KnaMap_i32_i32_const_iterator::op_deref(&raw const it)
        } else {
            std::ptr::null::<pair_i32_i32>()
        }
    }
}

impl KnaMap_i32_MockNodeInfo_4 {
    #[inline]
    pub unsafe fn FindEntry(this: *const Self, k: *const i32) -> *const pair_i32_MockNodeInfo {
        let it = Self::FindConstIterator(this, k);
        if KnaMap_i32_MockNodeInfo_4_const_iterator::op_ne(&raw const it, &Self::end(this)) {
            KnaMap_i32_MockNodeInfo_4_const_iterator::op_deref(&raw const it)
        } else {
            std::ptr::null::<pair_i32_MockNodeInfo>()
        }
    }
}

impl KnaMap_i32_KnaMap_i32_i32_4_4 {
    #[inline]
    pub unsafe fn FindEntry(this: *const Self, k: *const i32) -> *const pair_i32_KnaMap_i32_i32_4 {
        let it = Self::FindConstIterator(this, k);
        if KnaMap_i32_KnaMap_i32_i32_4_4_const_iterator::op_ne(&raw const it, &Self::end(this)) {
            KnaMap_i32_KnaMap_i32_i32_4_4_const_iterator::op_deref(&raw const it)
        } else {
            std::ptr::null::<pair_i32_KnaMap_i32_i32_4>()
        }
    }
}

impl KnaMap_u32_MockAvailableExpression_4 {
    #[inline]
    pub unsafe fn FindEntry(this: *const Self, k: *const u32) -> *const pair_u32_MockAvailableExpression {
        let it = Self::FindConstIterator(this, k);
        if KnaMap_u32_MockAvailableExpression_4_const_iterator::op_ne(&raw const it, &Self::end(this)) {
            KnaMap_u32_MockAvailableExpression_4_const_iterator::op_deref(&raw const it)
        } else {
            std::ptr::null::<pair_u32_MockAvailableExpression>()
        }
    }
}

impl KnaMap_i32_KnaMap_i32_i32_4_4 {
    #[inline]
    pub unsafe fn FindMutableEntry(this: *mut Self, k: *const i32) -> *mut pair_i32_KnaMap_i32_i32_4 {
        if (*this).root_.is_null() {
            return std::ptr::null_mut::<pair_i32_KnaMap_i32_i32_4>();
        }
        rt::local!(path, [KnaMap_i32_KnaMap_i32_i32_4_4_PathEntry; 12]);
        let mut depth: usize = 0;
        let mut curr = (*this).root_;
        while !(*curr).is_leaf {
            let internal = curr as *mut KnaMap_i32_KnaMap_i32_i32_4_4_InternalNode;
            let idx = Self::FindChildIndex(internal, k);
            *(path as *mut KnaMap_i32_KnaMap_i32_i32_4_4_PathEntry).add(depth) =
                KnaMap_i32_KnaMap_i32_i32_4_4_PathEntry { parent: internal, child_idx: idx as u16 };
            depth = depth.wrapping_add(1);
            curr = *(&raw mut (*internal).children as *mut *mut KnaMap_i32_KnaMap_i32_i32_4_4_TreeNodeBase).add(idx);
        }
        let mut leaf = curr as *mut KnaMap_i32_KnaMap_i32_i32_4_4_LeafNode;
        let pos = Self::LowerBound(leaf, k);
        if pos == (*leaf).base.num_keys as usize || *KnaMap_i32_KnaMap_i32_i32_4_4_LeafNode::key(leaf, pos) != *k {
            return std::ptr::null_mut::<pair_i32_KnaMap_i32_i32_4>();
        }
        leaf = Self::UnsharePathToLeaf(this, path as *mut KnaMap_i32_KnaMap_i32_i32_4_4_PathEntry, depth, leaf);
        KnaMap_i32_KnaMap_i32_i32_4_4_LeafNode::entries(leaf).add(pos)
    }
}

impl KnaMap_i32_i32_4 {
    #[inline]
    pub unsafe fn InsertIntoNonFullLeaf(
        leaf: *mut KnaMap_i32_i32_4_LeafNode,
        pos: usize,
        k: *const i32,
    ) -> *mut pair_i32_i32 {
        let entries = KnaMap_i32_i32_4_LeafNode::entries(leaf);
        let count = (*leaf).base.num_keys as usize;
        if pos < count {
            rt::new_at(entries.add(count), *entries.add(count.wrapping_sub(1)));
            let mut i: usize = count.wrapping_sub(1);
            while i > pos {
                pair_i32_i32::__Cr_op_assign_pair_i32_i32_ref_3dc85(entries.add(i), entries.add(i.wrapping_sub(1)));
                i = i.wrapping_sub(1);
            }
        }
        let res: *mut pair_i32_i32 = rt::new_at(
            entries.add(pos),
            pair_i32_i32::new_i32_ref(
                piecewise_construct,
                __Cr_forward_as_tuple_i32_ref_i32_ref_1154_3ff6e(k),
                forward_as_tuple(),
            ),
        );
        (*leaf).base.num_keys = count.wrapping_add(1) as u16;
        res
    }

    #[inline]
    pub unsafe fn maglev_InsertIntoNonFullLeaf_i32_ref_LeafNode_ptr_usize_i32_ref_i32_ref_1078_903bd(
        leaf: *mut KnaMap_i32_i32_4_LeafNode,
        pos: usize,
        k: *const i32,
        args: *const i32,
    ) -> *mut pair_i32_i32 {
        let entries = KnaMap_i32_i32_4_LeafNode::entries(leaf);
        let count = (*leaf).base.num_keys as usize;
        if pos < count {
            rt::new_at(entries.add(count), *entries.add(count.wrapping_sub(1)));
            let mut i: usize = count.wrapping_sub(1);
            while i > pos {
                pair_i32_i32::__Cr_op_assign_pair_i32_i32_ref_3dc85(entries.add(i), entries.add(i.wrapping_sub(1)));
                i = i.wrapping_sub(1);
            }
        }
        let res: *mut pair_i32_i32 = rt::new_at(
            entries.add(pos),
            pair_i32_i32::__Cr_new_i32_ref_i32_ref_piecewise_construct_t_tuple_i32_ref_tuple_i32_r_1182d(
                piecewise_construct,
                __Cr_forward_as_tuple_i32_ref_i32_ref_1154_3ff6e(k),
                __Cr_forward_as_tuple_i32_ref_i32_ref_1154_3ff6e(args),
            ),
        );
        (*leaf).base.num_keys = count.wrapping_add(1) as u16;
        res
    }

    #[inline]
    pub unsafe fn maglev_InsertIntoNonFullLeaf_i32_ref_LeafNode_ptr_usize_i32_ref_i32_ref_1078_f1e3a(
        leaf: *mut KnaMap_i32_i32_4_LeafNode,
        pos: usize,
        k: *const i32,
        args: *mut i32,
    ) -> *mut pair_i32_i32 {
        let entries = KnaMap_i32_i32_4_LeafNode::entries(leaf);
        let count = (*leaf).base.num_keys as usize;
        if pos < count {
            rt::new_at(entries.add(count), *entries.add(count.wrapping_sub(1)));
            let mut i: usize = count.wrapping_sub(1);
            while i > pos {
                pair_i32_i32::__Cr_op_assign_pair_i32_i32_ref_3dc85(entries.add(i), entries.add(i.wrapping_sub(1)));
                i = i.wrapping_sub(1);
            }
        }
        let res: *mut pair_i32_i32 = rt::new_at(
            entries.add(pos),
            pair_i32_i32::__Cr_new_i32_ref_i32_ref_piecewise_construct_t_tuple_i32_ref_tuple_i32_r_9e741(
                piecewise_construct,
                __Cr_forward_as_tuple_i32_ref_i32_ref_1154_3ff6e(k),
                __Cr_forward_as_tuple_i32_ref_i32_ref_1154_da72c(args),
            ),
        );
        (*leaf).base.num_keys = count.wrapping_add(1) as u16;
        res
    }

    #[inline]
    pub unsafe fn InsertIntoNonFullLeaf_i32(
        leaf: *mut KnaMap_i32_i32_4_LeafNode,
        pos: usize,
        k: *const i32,
        args: *mut i32,
    ) -> *mut pair_i32_i32 {
        let entries = KnaMap_i32_i32_4_LeafNode::entries(leaf);
        let count = (*leaf).base.num_keys as usize;
        if pos < count {
            rt::new_at(entries.add(count), *entries.add(count.wrapping_sub(1)));
            let mut i: usize = count.wrapping_sub(1);
            while i > pos {
                pair_i32_i32::__Cr_op_assign_pair_i32_i32_ref_3dc85(entries.add(i), entries.add(i.wrapping_sub(1)));
                i = i.wrapping_sub(1);
            }
        }
        let res: *mut pair_i32_i32 = rt::new_at(
            entries.add(pos),
            pair_i32_i32::__Cr_new_i32_ref_i32_ref_piecewise_construct_t_tuple_i32_ref_tuple_i32_r_31011(
                piecewise_construct,
                __Cr_forward_as_tuple_i32_ref_i32_ref_1154_3ff6e(k),
                forward_as_tuple_i32(args),
            ),
        );
        (*leaf).base.num_keys = count.wrapping_add(1) as u16;
        res
    }
}

impl KnaMap_i32_i32 {
    #[inline]
    pub unsafe fn InsertIntoNonFullLeaf(
        leaf: *mut KnaMap_i32_i32_LeafNode,
        pos: usize,
        k: *const i32,
    ) -> *mut pair_i32_i32 {
        let entries = KnaMap_i32_i32_LeafNode::entries(leaf);
        let count = (*leaf).base.num_keys as usize;
        if pos < count {
            rt::new_at(entries.add(count), *entries.add(count.wrapping_sub(1)));
            let mut i: usize = count.wrapping_sub(1);
            while i > pos {
                pair_i32_i32::__Cr_op_assign_pair_i32_i32_ref_3dc85(entries.add(i), entries.add(i.wrapping_sub(1)));
                i = i.wrapping_sub(1);
            }
        }
        let res: *mut pair_i32_i32 = rt::new_at(
            entries.add(pos),
            pair_i32_i32::new_i32_ref(
                piecewise_construct,
                __Cr_forward_as_tuple_i32_ref_i32_ref_1154_3ff6e(k),
                forward_as_tuple(),
            ),
        );
        (*leaf).base.num_keys = count.wrapping_add(1) as u16;
        res
    }

    #[inline]
    pub unsafe fn maglev_InsertIntoNonFullLeaf_i32_ref_LeafNode_ptr_usize_i32_ref_i32_ref_1078_42e2e(
        leaf: *mut KnaMap_i32_i32_LeafNode,
        pos: usize,
        k: *const i32,
        args: *const i32,
    ) -> *mut pair_i32_i32 {
        let entries = KnaMap_i32_i32_LeafNode::entries(leaf);
        let count = (*leaf).base.num_keys as usize;
        if pos < count {
            rt::new_at(entries.add(count), *entries.add(count.wrapping_sub(1)));
            let mut i: usize = count.wrapping_sub(1);
            while i > pos {
                pair_i32_i32::__Cr_op_assign_pair_i32_i32_ref_3dc85(entries.add(i), entries.add(i.wrapping_sub(1)));
                i = i.wrapping_sub(1);
            }
        }
        let res: *mut pair_i32_i32 = rt::new_at(
            entries.add(pos),
            pair_i32_i32::__Cr_new_i32_ref_i32_ref_piecewise_construct_t_tuple_i32_ref_tuple_i32_r_1182d(
                piecewise_construct,
                __Cr_forward_as_tuple_i32_ref_i32_ref_1154_3ff6e(k),
                __Cr_forward_as_tuple_i32_ref_i32_ref_1154_3ff6e(args),
            ),
        );
        (*leaf).base.num_keys = count.wrapping_add(1) as u16;
        res
    }

    #[inline]
    pub unsafe fn maglev_InsertIntoNonFullLeaf_i32_ref_LeafNode_ptr_usize_i32_ref_i32_ref_1078_0c1bd(
        leaf: *mut KnaMap_i32_i32_LeafNode,
        pos: usize,
        k: *const i32,
        args: *mut i32,
    ) -> *mut pair_i32_i32 {
        let entries = KnaMap_i32_i32_LeafNode::entries(leaf);
        let count = (*leaf).base.num_keys as usize;
        if pos < count {
            rt::new_at(entries.add(count), *entries.add(count.wrapping_sub(1)));
            let mut i: usize = count.wrapping_sub(1);
            while i > pos {
                pair_i32_i32::__Cr_op_assign_pair_i32_i32_ref_3dc85(entries.add(i), entries.add(i.wrapping_sub(1)));
                i = i.wrapping_sub(1);
            }
        }
        let res: *mut pair_i32_i32 = rt::new_at(
            entries.add(pos),
            pair_i32_i32::__Cr_new_i32_ref_i32_ref_piecewise_construct_t_tuple_i32_ref_tuple_i32_r_9e741(
                piecewise_construct,
                __Cr_forward_as_tuple_i32_ref_i32_ref_1154_3ff6e(k),
                __Cr_forward_as_tuple_i32_ref_i32_ref_1154_da72c(args),
            ),
        );
        (*leaf).base.num_keys = count.wrapping_add(1) as u16;
        res
    }

    #[inline]
    pub unsafe fn InsertIntoNonFullLeaf_i32(
        leaf: *mut KnaMap_i32_i32_LeafNode,
        pos: usize,
        k: *const i32,
        args: *mut i32,
    ) -> *mut pair_i32_i32 {
        let entries = KnaMap_i32_i32_LeafNode::entries(leaf);
        let count = (*leaf).base.num_keys as usize;
        if pos < count {
            rt::new_at(entries.add(count), *entries.add(count.wrapping_sub(1)));
            let mut i: usize = count.wrapping_sub(1);
            while i > pos {
                pair_i32_i32::__Cr_op_assign_pair_i32_i32_ref_3dc85(entries.add(i), entries.add(i.wrapping_sub(1)));
                i = i.wrapping_sub(1);
            }
        }
        let res: *mut pair_i32_i32 = rt::new_at(
            entries.add(pos),
            pair_i32_i32::__Cr_new_i32_ref_i32_ref_piecewise_construct_t_tuple_i32_ref_tuple_i32_r_31011(
                piecewise_construct,
                __Cr_forward_as_tuple_i32_ref_i32_ref_1154_3ff6e(k),
                forward_as_tuple_i32(args),
            ),
        );
        (*leaf).base.num_keys = count.wrapping_add(1) as u16;
        res
    }
}

impl KnaMap_i32_MockNodeInfo_4 {
    #[inline]
    pub unsafe fn InsertIntoNonFullLeaf(
        leaf: *mut KnaMap_i32_MockNodeInfo_4_LeafNode,
        pos: usize,
        k: *const i32,
    ) -> *mut pair_i32_MockNodeInfo {
        let entries = KnaMap_i32_MockNodeInfo_4_LeafNode::entries(leaf);
        let count = (*leaf).base.num_keys as usize;
        if pos < count {
            rt::new_at(entries.add(count), *entries.add(count.wrapping_sub(1)));
            let mut i: usize = count.wrapping_sub(1);
            while i > pos {
                pair_i32_MockNodeInfo::op_assign(entries.add(i), entries.add(i.wrapping_sub(1)));
                i = i.wrapping_sub(1);
            }
        }
        let res: *mut pair_i32_MockNodeInfo = rt::new_at(
            entries.add(pos),
            pair_i32_MockNodeInfo::new_i32_ref(
                piecewise_construct,
                __Cr_forward_as_tuple_i32_ref_i32_ref_1154_3ff6e(k),
                forward_as_tuple(),
            ),
        );
        (*leaf).base.num_keys = count.wrapping_add(1) as u16;
        res
    }
}

impl KnaMap_i32_KnaMap_i32_i32_4_4 {
    #[inline]
    pub unsafe fn InsertIntoNonFullLeaf_Pool_ptr(
        leaf: *mut KnaMap_i32_KnaMap_i32_i32_4_4_LeafNode,
        pos: usize,
        k: *const i32,
        args: *mut *mut KnaMap_i32_i32_4_Pool,
    ) -> *mut pair_i32_KnaMap_i32_i32_4 {
        let entries = KnaMap_i32_KnaMap_i32_i32_4_4_LeafNode::entries(leaf);
        let count = (*leaf).base.num_keys as usize;
        if pos < count {
            rt::new_at(
                entries.add(count),
                pair_i32_KnaMap_i32_i32_4::__Cr_new_pair_i32_KnaMap_i32_i32_4_ref_d51ce(
                    entries.add(count.wrapping_sub(1)),
                ),
            );
            let mut i: usize = count.wrapping_sub(1);
            while i > pos {
                pair_i32_KnaMap_i32_i32_4::op_assign(entries.add(i), entries.add(i.wrapping_sub(1)));
                i = i.wrapping_sub(1);
            }
            pair_i32_KnaMap_i32_i32_4::dtor(entries.add(pos));
        }
        let res: *mut pair_i32_KnaMap_i32_i32_4 = rt::new_at(
            entries.add(pos),
            pair_i32_KnaMap_i32_i32_4::new_i32_ref_Pool_ptr_ref(
                piecewise_construct,
                __Cr_forward_as_tuple_i32_ref_i32_ref_1154_3ff6e(k),
                forward_as_tuple_Pool_ptr(args),
            ),
        );
        (*leaf).base.num_keys = count.wrapping_add(1) as u16;
        res
    }
}

impl KnaMap_u32_MockAvailableExpression_4 {
    #[inline]
    pub unsafe fn InsertIntoNonFullLeaf(
        leaf: *mut KnaMap_u32_MockAvailableExpression_4_LeafNode,
        pos: usize,
        k: *const u32,
    ) -> *mut pair_u32_MockAvailableExpression {
        let entries = KnaMap_u32_MockAvailableExpression_4_LeafNode::entries(leaf);
        let count = (*leaf).base.num_keys as usize;
        if pos < count {
            rt::new_at(entries.add(count), *entries.add(count.wrapping_sub(1)));
            let mut i: usize = count.wrapping_sub(1);
            while i > pos {
                pair_u32_MockAvailableExpression::op_assign(entries.add(i), entries.add(i.wrapping_sub(1)));
                i = i.wrapping_sub(1);
            }
        }
        let res: *mut pair_u32_MockAvailableExpression = rt::new_at(
            entries.add(pos),
            pair_u32_MockAvailableExpression::new_u32_ref(
                piecewise_construct,
                forward_as_tuple_u32_ref(k),
                forward_as_tuple(),
            ),
        );
        (*leaf).base.num_keys = count.wrapping_add(1) as u16;
        res
    }
}

impl KnaMap_i32_i32_4 {
    #[inline]
    pub unsafe fn InsertImpl(this: *mut Self, k: *const i32) -> pair_pair_i32_i32_ptr_bool {
        if (*this).root_.is_null() {
            let mut leaf = Self::AllocLeaf(this);
            let res = Self::InsertIntoNonFullLeaf(leaf, 0, k);
            (*this).root_ = leaf as *mut KnaMap_i32_i32_4_TreeNodeBase;
            (*this).size_ = 1;
            return pair_pair_i32_i32_ptr_bool::new_pair_i32_i32_ptr_ref_bool_0(res, true);
        }
        rt::local!(path, [KnaMap_i32_i32_4_PathEntry; 12]);
        let mut depth: usize = 0;
        let mut curr = (*this).root_;
        while !(*curr).is_leaf {
            let internal = curr as *mut KnaMap_i32_i32_4_InternalNode;
            let idx = Self::FindChildIndex(internal, k);
            *(path as *mut KnaMap_i32_i32_4_PathEntry).add(depth) =
                KnaMap_i32_i32_4_PathEntry { parent: internal, child_idx: idx as u16 };
            depth = depth.wrapping_add(1);
            curr = *(&raw mut (*internal).children as *mut *mut KnaMap_i32_i32_4_TreeNodeBase).add(idx);
        }
        let mut leaf = curr as *mut KnaMap_i32_i32_4_LeafNode;
        let pos = Self::LowerBound(leaf, k);
        leaf = Self::UnsharePathToLeaf(this, path as *mut KnaMap_i32_i32_4_PathEntry, depth, leaf);
        if pos < (*leaf).base.num_keys as usize && *KnaMap_i32_i32_4_LeafNode::key(leaf, pos) == *k {
            return pair_pair_i32_i32_ptr_bool::new_pair_i32_i32_ptr_bool_0(
                KnaMap_i32_i32_4_LeafNode::entries(leaf).add(pos),
                false,
            );
        }
        (*this).size_ = (*this).size_.wrapping_add(1);
        if (*leaf).base.num_keys < 4 {
            return pair_pair_i32_i32_ptr_bool::new_pair_i32_i32_ptr_bool_0(
                Self::InsertIntoNonFullLeaf(leaf, pos, k),
                true,
            );
        }
        // Split full leaf into `leaf` (left) and `right`.
        let right = Self::AllocLeaf(this);
        let mut inserted_ptr: *mut pair_i32_i32 = std::ptr::null_mut::<pair_i32_i32>();
        let left_entries = KnaMap_i32_i32_4_LeafNode::entries(leaf);
        let right_entries = KnaMap_i32_i32_4_LeafNode::entries(right);
        if pos <= Self::kMinKeys {
            for i in 0..Self::kMinKeys {
                rt::new_at(right_entries.add(i), *left_entries.add(Self::kMinKeys.wrapping_add(i)));
            }
            (*right).base.num_keys = Self::kMinKeys as u16;
            (*leaf).base.num_keys = Self::kMinKeys as u16;
            inserted_ptr = Self::InsertIntoNonFullLeaf(leaf, pos, k);
        } else {
            let kSplit: usize = Self::kMinKeys + 1;
            let kRightInitial: usize = 1;
            for i in 0..kRightInitial {
                rt::new_at(right_entries.add(i), *left_entries.add(kSplit.wrapping_add(i)));
            }
            (*leaf).base.num_keys = kSplit as u16;
            (*right).base.num_keys = kRightInitial as u16;
            inserted_ptr = Self::InsertIntoNonFullLeaf(right, pos.wrapping_sub(kSplit), k);
        }
        let mut up_key = *KnaMap_i32_i32_4_LeafNode::key(right, 0);
        let mut up_child = right as *mut KnaMap_i32_i32_4_TreeNodeBase;
        let mut d: i32 = (depth as i32).wrapping_sub(1);
        while d >= 0 {
            {
                let parent = (*(path as *mut KnaMap_i32_i32_4_PathEntry).offset(d as isize)).parent;
                let idx = (*(path as *mut KnaMap_i32_i32_4_PathEntry).offset(d as isize)).child_idx as usize;
                let p_count = (*parent).base.num_keys as usize;
                if p_count < 4 {
                    let p_keys = KnaMap_i32_i32_4_InternalNode::keys(parent);
                    let mut i = p_count;
                    while i > idx {
                        Self::SetKey(parent, i, *p_keys.add(i.wrapping_sub(1)));
                        *(&raw mut (*parent).children as *mut *mut KnaMap_i32_i32_4_TreeNodeBase)
                            .add(i.wrapping_add(1)) =
                            *(&raw mut (*parent).children as *mut *mut KnaMap_i32_i32_4_TreeNodeBase).add(i);
                        i = i.wrapping_sub(1);
                    }
                    Self::SetKey(parent, idx, up_key);
                    *(&raw mut (*parent).children as *mut *mut KnaMap_i32_i32_4_TreeNodeBase)
                        .add(idx.wrapping_add(1)) = up_child;
                    (*parent).base.num_keys = p_count.wrapping_add(1) as u16;
                    return pair_pair_i32_i32_ptr_bool::new_pair_i32_i32_ptr_ref_bool_0(inserted_ptr, true);
                }
                // Split full InternalNode `parent`.
                rt::local!(tmp_keys_buf, rt::Align4<[i8; 20]>);
                let tmp_keys = launder_i32(&raw mut (*tmp_keys_buf).0 as *mut i32);
                rt::local!(tmp_children, [*mut KnaMap_i32_i32_4_TreeNodeBase; 6]);
                let p_keys = KnaMap_i32_i32_4_InternalNode::keys(parent) as *const i32;
                for i in 0..idx {
                    rt::new_at(tmp_keys.add(i), *p_keys.add(i));
                    *(tmp_children as *mut *mut KnaMap_i32_i32_4_TreeNodeBase).add(i) =
                        *(&raw mut (*parent).children as *mut *mut KnaMap_i32_i32_4_TreeNodeBase).add(i);
                }
                *(tmp_children as *mut *mut KnaMap_i32_i32_4_TreeNodeBase).add(idx) =
                    *(&raw mut (*parent).children as *mut *mut KnaMap_i32_i32_4_TreeNodeBase).add(idx);
                rt::new_at(tmp_keys.add(idx), up_key);
                *(tmp_children as *mut *mut KnaMap_i32_i32_4_TreeNodeBase).add(idx.wrapping_add(1)) = up_child;
                for i in idx..4 {
                    rt::new_at(tmp_keys.add(i.wrapping_add(1)), *p_keys.add(i));
                    *(tmp_children as *mut *mut KnaMap_i32_i32_4_TreeNodeBase).add(i.wrapping_add(2)) =
                        *(&raw mut (*parent).children as *mut *mut KnaMap_i32_i32_4_TreeNodeBase)
                            .add(i.wrapping_add(1));
                }
                (*parent).base.num_keys = Self::kMinKeys as u16;
                for i in 0..Self::kMinKeys {
                    Self::SetKey(parent, i, *tmp_keys.add(i));
                    *(&raw mut (*parent).children as *mut *mut KnaMap_i32_i32_4_TreeNodeBase).add(i) =
                        *(tmp_children as *mut *mut KnaMap_i32_i32_4_TreeNodeBase).add(i);
                }
                (*parent).children[2] = (*tmp_children)[2];
                let right_internal = Self::AllocInternal(this);
                (*right_internal).base.num_keys = Self::kMinKeys as u16;
                for i in 0..Self::kMinKeys {
                    Self::SetKey(right_internal, i, *tmp_keys.add((Self::kMinKeys + 1).wrapping_add(i)));
                    *(&raw mut (*right_internal).children as *mut *mut KnaMap_i32_i32_4_TreeNodeBase).add(i) =
                        *(tmp_children as *mut *mut KnaMap_i32_i32_4_TreeNodeBase)
                            .add((Self::kMinKeys + 1).wrapping_add(i));
                }
                (*right_internal).children[2] = (*tmp_children)[5];
                up_key = *tmp_keys.add(Self::kMinKeys);
                up_child = right_internal as *mut KnaMap_i32_i32_4_TreeNodeBase;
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
        (*this).root_ = new_root as *mut KnaMap_i32_i32_4_TreeNodeBase;
        pair_pair_i32_i32_ptr_bool::new_pair_i32_i32_ptr_ref_bool_0(inserted_ptr, true)
    }

    #[inline]
    pub unsafe fn maglev_InsertImpl_i32_ref_i32_ref_i32_ref_1098_07b37(
        this: *mut Self,
        k: *const i32,
        args: *const i32,
    ) -> pair_pair_i32_i32_ptr_bool {
        if (*this).root_.is_null() {
            let mut leaf = Self::AllocLeaf(this);
            let res = Self::maglev_InsertIntoNonFullLeaf_i32_ref_LeafNode_ptr_usize_i32_ref_i32_ref_1078_903bd(
                leaf, 0, k, args,
            );
            (*this).root_ = leaf as *mut KnaMap_i32_i32_4_TreeNodeBase;
            (*this).size_ = 1;
            return pair_pair_i32_i32_ptr_bool::new_pair_i32_i32_ptr_ref_bool_0(res, true);
        }
        rt::local!(path, [KnaMap_i32_i32_4_PathEntry; 12]);
        let mut depth: usize = 0;
        let mut curr = (*this).root_;
        while !(*curr).is_leaf {
            let internal = curr as *mut KnaMap_i32_i32_4_InternalNode;
            let idx = Self::FindChildIndex(internal, k);
            *(path as *mut KnaMap_i32_i32_4_PathEntry).add(depth) =
                KnaMap_i32_i32_4_PathEntry { parent: internal, child_idx: idx as u16 };
            depth = depth.wrapping_add(1);
            curr = *(&raw mut (*internal).children as *mut *mut KnaMap_i32_i32_4_TreeNodeBase).add(idx);
        }
        let mut leaf = curr as *mut KnaMap_i32_i32_4_LeafNode;
        let pos = Self::LowerBound(leaf, k);
        leaf = Self::UnsharePathToLeaf(this, path as *mut KnaMap_i32_i32_4_PathEntry, depth, leaf);
        if pos < (*leaf).base.num_keys as usize && *KnaMap_i32_i32_4_LeafNode::key(leaf, pos) == *k {
            return pair_pair_i32_i32_ptr_bool::new_pair_i32_i32_ptr_bool_0(
                KnaMap_i32_i32_4_LeafNode::entries(leaf).add(pos),
                false,
            );
        }
        (*this).size_ = (*this).size_.wrapping_add(1);
        if (*leaf).base.num_keys < 4 {
            return pair_pair_i32_i32_ptr_bool::new_pair_i32_i32_ptr_bool_0(
                Self::maglev_InsertIntoNonFullLeaf_i32_ref_LeafNode_ptr_usize_i32_ref_i32_ref_1078_903bd(
                    leaf, pos, k, args,
                ),
                true,
            );
        }
        // Split full leaf into `leaf` (left) and `right`.
        let right = Self::AllocLeaf(this);
        let mut inserted_ptr: *mut pair_i32_i32 = std::ptr::null_mut::<pair_i32_i32>();
        let left_entries = KnaMap_i32_i32_4_LeafNode::entries(leaf);
        let right_entries = KnaMap_i32_i32_4_LeafNode::entries(right);
        if pos <= Self::kMinKeys {
            for i in 0..Self::kMinKeys {
                rt::new_at(right_entries.add(i), *left_entries.add(Self::kMinKeys.wrapping_add(i)));
            }
            (*right).base.num_keys = Self::kMinKeys as u16;
            (*leaf).base.num_keys = Self::kMinKeys as u16;
            inserted_ptr = Self::maglev_InsertIntoNonFullLeaf_i32_ref_LeafNode_ptr_usize_i32_ref_i32_ref_1078_903bd(
                leaf, pos, k, args,
            );
        } else {
            let kSplit: usize = Self::kMinKeys + 1;
            let kRightInitial: usize = 1;
            for i in 0..kRightInitial {
                rt::new_at(right_entries.add(i), *left_entries.add(kSplit.wrapping_add(i)));
            }
            (*leaf).base.num_keys = kSplit as u16;
            (*right).base.num_keys = kRightInitial as u16;
            inserted_ptr = Self::maglev_InsertIntoNonFullLeaf_i32_ref_LeafNode_ptr_usize_i32_ref_i32_ref_1078_903bd(
                right,
                pos.wrapping_sub(kSplit),
                k,
                args,
            );
        }
        let mut up_key = *KnaMap_i32_i32_4_LeafNode::key(right, 0);
        let mut up_child = right as *mut KnaMap_i32_i32_4_TreeNodeBase;
        let mut d: i32 = (depth as i32).wrapping_sub(1);
        while d >= 0 {
            {
                let parent = (*(path as *mut KnaMap_i32_i32_4_PathEntry).offset(d as isize)).parent;
                let idx = (*(path as *mut KnaMap_i32_i32_4_PathEntry).offset(d as isize)).child_idx as usize;
                let p_count = (*parent).base.num_keys as usize;
                if p_count < 4 {
                    let p_keys = KnaMap_i32_i32_4_InternalNode::keys(parent);
                    let mut i = p_count;
                    while i > idx {
                        Self::SetKey(parent, i, *p_keys.add(i.wrapping_sub(1)));
                        *(&raw mut (*parent).children as *mut *mut KnaMap_i32_i32_4_TreeNodeBase)
                            .add(i.wrapping_add(1)) =
                            *(&raw mut (*parent).children as *mut *mut KnaMap_i32_i32_4_TreeNodeBase).add(i);
                        i = i.wrapping_sub(1);
                    }
                    Self::SetKey(parent, idx, up_key);
                    *(&raw mut (*parent).children as *mut *mut KnaMap_i32_i32_4_TreeNodeBase)
                        .add(idx.wrapping_add(1)) = up_child;
                    (*parent).base.num_keys = p_count.wrapping_add(1) as u16;
                    return pair_pair_i32_i32_ptr_bool::new_pair_i32_i32_ptr_ref_bool_0(inserted_ptr, true);
                }
                // Split full InternalNode `parent`.
                rt::local!(tmp_keys_buf, rt::Align4<[i8; 20]>);
                let tmp_keys = launder_i32(&raw mut (*tmp_keys_buf).0 as *mut i32);
                rt::local!(tmp_children, [*mut KnaMap_i32_i32_4_TreeNodeBase; 6]);
                let p_keys = KnaMap_i32_i32_4_InternalNode::keys(parent) as *const i32;
                for i in 0..idx {
                    rt::new_at(tmp_keys.add(i), *p_keys.add(i));
                    *(tmp_children as *mut *mut KnaMap_i32_i32_4_TreeNodeBase).add(i) =
                        *(&raw mut (*parent).children as *mut *mut KnaMap_i32_i32_4_TreeNodeBase).add(i);
                }
                *(tmp_children as *mut *mut KnaMap_i32_i32_4_TreeNodeBase).add(idx) =
                    *(&raw mut (*parent).children as *mut *mut KnaMap_i32_i32_4_TreeNodeBase).add(idx);
                rt::new_at(tmp_keys.add(idx), up_key);
                *(tmp_children as *mut *mut KnaMap_i32_i32_4_TreeNodeBase).add(idx.wrapping_add(1)) = up_child;
                for i in idx..4 {
                    rt::new_at(tmp_keys.add(i.wrapping_add(1)), *p_keys.add(i));
                    *(tmp_children as *mut *mut KnaMap_i32_i32_4_TreeNodeBase).add(i.wrapping_add(2)) =
                        *(&raw mut (*parent).children as *mut *mut KnaMap_i32_i32_4_TreeNodeBase)
                            .add(i.wrapping_add(1));
                }
                (*parent).base.num_keys = Self::kMinKeys as u16;
                for i in 0..Self::kMinKeys {
                    Self::SetKey(parent, i, *tmp_keys.add(i));
                    *(&raw mut (*parent).children as *mut *mut KnaMap_i32_i32_4_TreeNodeBase).add(i) =
                        *(tmp_children as *mut *mut KnaMap_i32_i32_4_TreeNodeBase).add(i);
                }
                (*parent).children[2] = (*tmp_children)[2];
                let right_internal = Self::AllocInternal(this);
                (*right_internal).base.num_keys = Self::kMinKeys as u16;
                for i in 0..Self::kMinKeys {
                    Self::SetKey(right_internal, i, *tmp_keys.add((Self::kMinKeys + 1).wrapping_add(i)));
                    *(&raw mut (*right_internal).children as *mut *mut KnaMap_i32_i32_4_TreeNodeBase).add(i) =
                        *(tmp_children as *mut *mut KnaMap_i32_i32_4_TreeNodeBase)
                            .add((Self::kMinKeys + 1).wrapping_add(i));
                }
                (*right_internal).children[2] = (*tmp_children)[5];
                up_key = *tmp_keys.add(Self::kMinKeys);
                up_child = right_internal as *mut KnaMap_i32_i32_4_TreeNodeBase;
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
        (*this).root_ = new_root as *mut KnaMap_i32_i32_4_TreeNodeBase;
        pair_pair_i32_i32_ptr_bool::new_pair_i32_i32_ptr_ref_bool_0(inserted_ptr, true)
    }

    #[inline]
    pub unsafe fn maglev_InsertImpl_i32_ref_i32_ref_i32_ref_1098_bb061(
        this: *mut Self,
        k: *const i32,
        args: *mut i32,
    ) -> pair_pair_i32_i32_ptr_bool {
        if (*this).root_.is_null() {
            let mut leaf = Self::AllocLeaf(this);
            let res = Self::maglev_InsertIntoNonFullLeaf_i32_ref_LeafNode_ptr_usize_i32_ref_i32_ref_1078_f1e3a(
                leaf, 0, k, args,
            );
            (*this).root_ = leaf as *mut KnaMap_i32_i32_4_TreeNodeBase;
            (*this).size_ = 1;
            return pair_pair_i32_i32_ptr_bool::new_pair_i32_i32_ptr_ref_bool_0(res, true);
        }
        rt::local!(path, [KnaMap_i32_i32_4_PathEntry; 12]);
        let mut depth: usize = 0;
        let mut curr = (*this).root_;
        while !(*curr).is_leaf {
            let internal = curr as *mut KnaMap_i32_i32_4_InternalNode;
            let idx = Self::FindChildIndex(internal, k);
            *(path as *mut KnaMap_i32_i32_4_PathEntry).add(depth) =
                KnaMap_i32_i32_4_PathEntry { parent: internal, child_idx: idx as u16 };
            depth = depth.wrapping_add(1);
            curr = *(&raw mut (*internal).children as *mut *mut KnaMap_i32_i32_4_TreeNodeBase).add(idx);
        }
        let mut leaf = curr as *mut KnaMap_i32_i32_4_LeafNode;
        let pos = Self::LowerBound(leaf, k);
        leaf = Self::UnsharePathToLeaf(this, path as *mut KnaMap_i32_i32_4_PathEntry, depth, leaf);
        if pos < (*leaf).base.num_keys as usize && *KnaMap_i32_i32_4_LeafNode::key(leaf, pos) == *k {
            return pair_pair_i32_i32_ptr_bool::new_pair_i32_i32_ptr_bool_0(
                KnaMap_i32_i32_4_LeafNode::entries(leaf).add(pos),
                false,
            );
        }
        (*this).size_ = (*this).size_.wrapping_add(1);
        if (*leaf).base.num_keys < 4 {
            return pair_pair_i32_i32_ptr_bool::new_pair_i32_i32_ptr_bool_0(
                Self::maglev_InsertIntoNonFullLeaf_i32_ref_LeafNode_ptr_usize_i32_ref_i32_ref_1078_f1e3a(
                    leaf, pos, k, args,
                ),
                true,
            );
        }
        // Split full leaf into `leaf` (left) and `right`.
        let right = Self::AllocLeaf(this);
        let mut inserted_ptr: *mut pair_i32_i32 = std::ptr::null_mut::<pair_i32_i32>();
        let left_entries = KnaMap_i32_i32_4_LeafNode::entries(leaf);
        let right_entries = KnaMap_i32_i32_4_LeafNode::entries(right);
        if pos <= Self::kMinKeys {
            for i in 0..Self::kMinKeys {
                rt::new_at(right_entries.add(i), *left_entries.add(Self::kMinKeys.wrapping_add(i)));
            }
            (*right).base.num_keys = Self::kMinKeys as u16;
            (*leaf).base.num_keys = Self::kMinKeys as u16;
            inserted_ptr = Self::maglev_InsertIntoNonFullLeaf_i32_ref_LeafNode_ptr_usize_i32_ref_i32_ref_1078_f1e3a(
                leaf, pos, k, args,
            );
        } else {
            let kSplit: usize = Self::kMinKeys + 1;
            let kRightInitial: usize = 1;
            for i in 0..kRightInitial {
                rt::new_at(right_entries.add(i), *left_entries.add(kSplit.wrapping_add(i)));
            }
            (*leaf).base.num_keys = kSplit as u16;
            (*right).base.num_keys = kRightInitial as u16;
            inserted_ptr = Self::maglev_InsertIntoNonFullLeaf_i32_ref_LeafNode_ptr_usize_i32_ref_i32_ref_1078_f1e3a(
                right,
                pos.wrapping_sub(kSplit),
                k,
                args,
            );
        }
        let mut up_key = *KnaMap_i32_i32_4_LeafNode::key(right, 0);
        let mut up_child = right as *mut KnaMap_i32_i32_4_TreeNodeBase;
        let mut d: i32 = (depth as i32).wrapping_sub(1);
        while d >= 0 {
            {
                let parent = (*(path as *mut KnaMap_i32_i32_4_PathEntry).offset(d as isize)).parent;
                let idx = (*(path as *mut KnaMap_i32_i32_4_PathEntry).offset(d as isize)).child_idx as usize;
                let p_count = (*parent).base.num_keys as usize;
                if p_count < 4 {
                    let p_keys = KnaMap_i32_i32_4_InternalNode::keys(parent);
                    let mut i = p_count;
                    while i > idx {
                        Self::SetKey(parent, i, *p_keys.add(i.wrapping_sub(1)));
                        *(&raw mut (*parent).children as *mut *mut KnaMap_i32_i32_4_TreeNodeBase)
                            .add(i.wrapping_add(1)) =
                            *(&raw mut (*parent).children as *mut *mut KnaMap_i32_i32_4_TreeNodeBase).add(i);
                        i = i.wrapping_sub(1);
                    }
                    Self::SetKey(parent, idx, up_key);
                    *(&raw mut (*parent).children as *mut *mut KnaMap_i32_i32_4_TreeNodeBase)
                        .add(idx.wrapping_add(1)) = up_child;
                    (*parent).base.num_keys = p_count.wrapping_add(1) as u16;
                    return pair_pair_i32_i32_ptr_bool::new_pair_i32_i32_ptr_ref_bool_0(inserted_ptr, true);
                }
                // Split full InternalNode `parent`.
                rt::local!(tmp_keys_buf, rt::Align4<[i8; 20]>);
                let tmp_keys = launder_i32(&raw mut (*tmp_keys_buf).0 as *mut i32);
                rt::local!(tmp_children, [*mut KnaMap_i32_i32_4_TreeNodeBase; 6]);
                let p_keys = KnaMap_i32_i32_4_InternalNode::keys(parent) as *const i32;
                for i in 0..idx {
                    rt::new_at(tmp_keys.add(i), *p_keys.add(i));
                    *(tmp_children as *mut *mut KnaMap_i32_i32_4_TreeNodeBase).add(i) =
                        *(&raw mut (*parent).children as *mut *mut KnaMap_i32_i32_4_TreeNodeBase).add(i);
                }
                *(tmp_children as *mut *mut KnaMap_i32_i32_4_TreeNodeBase).add(idx) =
                    *(&raw mut (*parent).children as *mut *mut KnaMap_i32_i32_4_TreeNodeBase).add(idx);
                rt::new_at(tmp_keys.add(idx), up_key);
                *(tmp_children as *mut *mut KnaMap_i32_i32_4_TreeNodeBase).add(idx.wrapping_add(1)) = up_child;
                for i in idx..4 {
                    rt::new_at(tmp_keys.add(i.wrapping_add(1)), *p_keys.add(i));
                    *(tmp_children as *mut *mut KnaMap_i32_i32_4_TreeNodeBase).add(i.wrapping_add(2)) =
                        *(&raw mut (*parent).children as *mut *mut KnaMap_i32_i32_4_TreeNodeBase)
                            .add(i.wrapping_add(1));
                }
                (*parent).base.num_keys = Self::kMinKeys as u16;
                for i in 0..Self::kMinKeys {
                    Self::SetKey(parent, i, *tmp_keys.add(i));
                    *(&raw mut (*parent).children as *mut *mut KnaMap_i32_i32_4_TreeNodeBase).add(i) =
                        *(tmp_children as *mut *mut KnaMap_i32_i32_4_TreeNodeBase).add(i);
                }
                (*parent).children[2] = (*tmp_children)[2];
                let right_internal = Self::AllocInternal(this);
                (*right_internal).base.num_keys = Self::kMinKeys as u16;
                for i in 0..Self::kMinKeys {
                    Self::SetKey(right_internal, i, *tmp_keys.add((Self::kMinKeys + 1).wrapping_add(i)));
                    *(&raw mut (*right_internal).children as *mut *mut KnaMap_i32_i32_4_TreeNodeBase).add(i) =
                        *(tmp_children as *mut *mut KnaMap_i32_i32_4_TreeNodeBase)
                            .add((Self::kMinKeys + 1).wrapping_add(i));
                }
                (*right_internal).children[2] = (*tmp_children)[5];
                up_key = *tmp_keys.add(Self::kMinKeys);
                up_child = right_internal as *mut KnaMap_i32_i32_4_TreeNodeBase;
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
        (*this).root_ = new_root as *mut KnaMap_i32_i32_4_TreeNodeBase;
        pair_pair_i32_i32_ptr_bool::new_pair_i32_i32_ptr_ref_bool_0(inserted_ptr, true)
    }

    #[inline]
    pub unsafe fn InsertImpl_i32(this: *mut Self, k: *const i32, args: *mut i32) -> pair_pair_i32_i32_ptr_bool {
        if (*this).root_.is_null() {
            let mut leaf = Self::AllocLeaf(this);
            let res = Self::InsertIntoNonFullLeaf_i32(leaf, 0, k, args);
            (*this).root_ = leaf as *mut KnaMap_i32_i32_4_TreeNodeBase;
            (*this).size_ = 1;
            return pair_pair_i32_i32_ptr_bool::new_pair_i32_i32_ptr_ref_bool_0(res, true);
        }
        rt::local!(path, [KnaMap_i32_i32_4_PathEntry; 12]);
        let mut depth: usize = 0;
        let mut curr = (*this).root_;
        while !(*curr).is_leaf {
            let internal = curr as *mut KnaMap_i32_i32_4_InternalNode;
            let idx = Self::FindChildIndex(internal, k);
            *(path as *mut KnaMap_i32_i32_4_PathEntry).add(depth) =
                KnaMap_i32_i32_4_PathEntry { parent: internal, child_idx: idx as u16 };
            depth = depth.wrapping_add(1);
            curr = *(&raw mut (*internal).children as *mut *mut KnaMap_i32_i32_4_TreeNodeBase).add(idx);
        }
        let mut leaf = curr as *mut KnaMap_i32_i32_4_LeafNode;
        let pos = Self::LowerBound(leaf, k);
        leaf = Self::UnsharePathToLeaf(this, path as *mut KnaMap_i32_i32_4_PathEntry, depth, leaf);
        if pos < (*leaf).base.num_keys as usize && *KnaMap_i32_i32_4_LeafNode::key(leaf, pos) == *k {
            return pair_pair_i32_i32_ptr_bool::new_pair_i32_i32_ptr_bool_0(
                KnaMap_i32_i32_4_LeafNode::entries(leaf).add(pos),
                false,
            );
        }
        (*this).size_ = (*this).size_.wrapping_add(1);
        if (*leaf).base.num_keys < 4 {
            return pair_pair_i32_i32_ptr_bool::new_pair_i32_i32_ptr_bool_0(
                Self::InsertIntoNonFullLeaf_i32(leaf, pos, k, args),
                true,
            );
        }
        // Split full leaf into `leaf` (left) and `right`.
        let right = Self::AllocLeaf(this);
        let mut inserted_ptr: *mut pair_i32_i32 = std::ptr::null_mut::<pair_i32_i32>();
        let left_entries = KnaMap_i32_i32_4_LeafNode::entries(leaf);
        let right_entries = KnaMap_i32_i32_4_LeafNode::entries(right);
        if pos <= Self::kMinKeys {
            for i in 0..Self::kMinKeys {
                rt::new_at(right_entries.add(i), *left_entries.add(Self::kMinKeys.wrapping_add(i)));
            }
            (*right).base.num_keys = Self::kMinKeys as u16;
            (*leaf).base.num_keys = Self::kMinKeys as u16;
            inserted_ptr = Self::InsertIntoNonFullLeaf_i32(leaf, pos, k, args);
        } else {
            let kSplit: usize = Self::kMinKeys + 1;
            let kRightInitial: usize = 1;
            for i in 0..kRightInitial {
                rt::new_at(right_entries.add(i), *left_entries.add(kSplit.wrapping_add(i)));
            }
            (*leaf).base.num_keys = kSplit as u16;
            (*right).base.num_keys = kRightInitial as u16;
            inserted_ptr = Self::InsertIntoNonFullLeaf_i32(right, pos.wrapping_sub(kSplit), k, args);
        }
        let mut up_key = *KnaMap_i32_i32_4_LeafNode::key(right, 0);
        let mut up_child = right as *mut KnaMap_i32_i32_4_TreeNodeBase;
        let mut d: i32 = (depth as i32).wrapping_sub(1);
        while d >= 0 {
            {
                let parent = (*(path as *mut KnaMap_i32_i32_4_PathEntry).offset(d as isize)).parent;
                let idx = (*(path as *mut KnaMap_i32_i32_4_PathEntry).offset(d as isize)).child_idx as usize;
                let p_count = (*parent).base.num_keys as usize;
                if p_count < 4 {
                    let p_keys = KnaMap_i32_i32_4_InternalNode::keys(parent);
                    let mut i = p_count;
                    while i > idx {
                        Self::SetKey(parent, i, *p_keys.add(i.wrapping_sub(1)));
                        *(&raw mut (*parent).children as *mut *mut KnaMap_i32_i32_4_TreeNodeBase)
                            .add(i.wrapping_add(1)) =
                            *(&raw mut (*parent).children as *mut *mut KnaMap_i32_i32_4_TreeNodeBase).add(i);
                        i = i.wrapping_sub(1);
                    }
                    Self::SetKey(parent, idx, up_key);
                    *(&raw mut (*parent).children as *mut *mut KnaMap_i32_i32_4_TreeNodeBase)
                        .add(idx.wrapping_add(1)) = up_child;
                    (*parent).base.num_keys = p_count.wrapping_add(1) as u16;
                    return pair_pair_i32_i32_ptr_bool::new_pair_i32_i32_ptr_ref_bool_0(inserted_ptr, true);
                }
                // Split full InternalNode `parent`.
                rt::local!(tmp_keys_buf, rt::Align4<[i8; 20]>);
                let tmp_keys = launder_i32(&raw mut (*tmp_keys_buf).0 as *mut i32);
                rt::local!(tmp_children, [*mut KnaMap_i32_i32_4_TreeNodeBase; 6]);
                let p_keys = KnaMap_i32_i32_4_InternalNode::keys(parent) as *const i32;
                for i in 0..idx {
                    rt::new_at(tmp_keys.add(i), *p_keys.add(i));
                    *(tmp_children as *mut *mut KnaMap_i32_i32_4_TreeNodeBase).add(i) =
                        *(&raw mut (*parent).children as *mut *mut KnaMap_i32_i32_4_TreeNodeBase).add(i);
                }
                *(tmp_children as *mut *mut KnaMap_i32_i32_4_TreeNodeBase).add(idx) =
                    *(&raw mut (*parent).children as *mut *mut KnaMap_i32_i32_4_TreeNodeBase).add(idx);
                rt::new_at(tmp_keys.add(idx), up_key);
                *(tmp_children as *mut *mut KnaMap_i32_i32_4_TreeNodeBase).add(idx.wrapping_add(1)) = up_child;
                for i in idx..4 {
                    rt::new_at(tmp_keys.add(i.wrapping_add(1)), *p_keys.add(i));
                    *(tmp_children as *mut *mut KnaMap_i32_i32_4_TreeNodeBase).add(i.wrapping_add(2)) =
                        *(&raw mut (*parent).children as *mut *mut KnaMap_i32_i32_4_TreeNodeBase)
                            .add(i.wrapping_add(1));
                }
                (*parent).base.num_keys = Self::kMinKeys as u16;
                for i in 0..Self::kMinKeys {
                    Self::SetKey(parent, i, *tmp_keys.add(i));
                    *(&raw mut (*parent).children as *mut *mut KnaMap_i32_i32_4_TreeNodeBase).add(i) =
                        *(tmp_children as *mut *mut KnaMap_i32_i32_4_TreeNodeBase).add(i);
                }
                (*parent).children[2] = (*tmp_children)[2];
                let right_internal = Self::AllocInternal(this);
                (*right_internal).base.num_keys = Self::kMinKeys as u16;
                for i in 0..Self::kMinKeys {
                    Self::SetKey(right_internal, i, *tmp_keys.add((Self::kMinKeys + 1).wrapping_add(i)));
                    *(&raw mut (*right_internal).children as *mut *mut KnaMap_i32_i32_4_TreeNodeBase).add(i) =
                        *(tmp_children as *mut *mut KnaMap_i32_i32_4_TreeNodeBase)
                            .add((Self::kMinKeys + 1).wrapping_add(i));
                }
                (*right_internal).children[2] = (*tmp_children)[5];
                up_key = *tmp_keys.add(Self::kMinKeys);
                up_child = right_internal as *mut KnaMap_i32_i32_4_TreeNodeBase;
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
        (*this).root_ = new_root as *mut KnaMap_i32_i32_4_TreeNodeBase;
        pair_pair_i32_i32_ptr_bool::new_pair_i32_i32_ptr_ref_bool_0(inserted_ptr, true)
    }
}

impl KnaMap_i32_i32 {
    #[inline]
    pub unsafe fn InsertImpl(this: *mut Self, k: *const i32) -> pair_pair_i32_i32_ptr_bool {
        if (*this).root_.is_null() {
            let mut leaf = Self::AllocLeaf(this);
            let res = Self::InsertIntoNonFullLeaf(leaf, 0, k);
            (*this).root_ = leaf as *mut KnaMap_i32_i32_TreeNodeBase;
            (*this).size_ = 1;
            return pair_pair_i32_i32_ptr_bool::new_pair_i32_i32_ptr_ref_bool_0(res, true);
        }
        rt::local!(path, [KnaMap_i32_i32_PathEntry; 12]);
        let mut depth: usize = 0;
        let mut curr = (*this).root_;
        while !(*curr).is_leaf {
            let internal = curr as *mut KnaMap_i32_i32_InternalNode;
            let idx = Self::FindChildIndex(internal, k);
            *(path as *mut KnaMap_i32_i32_PathEntry).add(depth) =
                KnaMap_i32_i32_PathEntry { parent: internal, child_idx: idx as u16 };
            depth = depth.wrapping_add(1);
            curr = *(&raw mut (*internal).children as *mut *mut KnaMap_i32_i32_TreeNodeBase).add(idx);
        }
        let mut leaf = curr as *mut KnaMap_i32_i32_LeafNode;
        let pos = Self::LowerBound(leaf, k);
        leaf = Self::UnsharePathToLeaf(this, path as *mut KnaMap_i32_i32_PathEntry, depth, leaf);
        if pos < (*leaf).base.num_keys as usize && *KnaMap_i32_i32_LeafNode::key(leaf, pos) == *k {
            return pair_pair_i32_i32_ptr_bool::new_pair_i32_i32_ptr_bool_0(
                KnaMap_i32_i32_LeafNode::entries(leaf).add(pos),
                false,
            );
        }
        (*this).size_ = (*this).size_.wrapping_add(1);
        if (*leaf).base.num_keys < 8 {
            return pair_pair_i32_i32_ptr_bool::new_pair_i32_i32_ptr_bool_0(
                Self::InsertIntoNonFullLeaf(leaf, pos, k),
                true,
            );
        }
        // Split full leaf into `leaf` (left) and `right`.
        let right = Self::AllocLeaf(this);
        let mut inserted_ptr: *mut pair_i32_i32 = std::ptr::null_mut::<pair_i32_i32>();
        let left_entries = KnaMap_i32_i32_LeafNode::entries(leaf);
        let right_entries = KnaMap_i32_i32_LeafNode::entries(right);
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
        let mut up_key = *KnaMap_i32_i32_LeafNode::key(right, 0);
        let mut up_child = right as *mut KnaMap_i32_i32_TreeNodeBase;
        let mut d: i32 = (depth as i32).wrapping_sub(1);
        while d >= 0 {
            {
                let parent = (*(path as *mut KnaMap_i32_i32_PathEntry).offset(d as isize)).parent;
                let idx = (*(path as *mut KnaMap_i32_i32_PathEntry).offset(d as isize)).child_idx as usize;
                let p_count = (*parent).base.num_keys as usize;
                if p_count < 8 {
                    let p_keys = KnaMap_i32_i32_InternalNode::keys(parent);
                    let mut i = p_count;
                    while i > idx {
                        Self::SetKey(parent, i, *p_keys.add(i.wrapping_sub(1)));
                        *(&raw mut (*parent).children as *mut *mut KnaMap_i32_i32_TreeNodeBase)
                            .add(i.wrapping_add(1)) =
                            *(&raw mut (*parent).children as *mut *mut KnaMap_i32_i32_TreeNodeBase).add(i);
                        i = i.wrapping_sub(1);
                    }
                    Self::SetKey(parent, idx, up_key);
                    *(&raw mut (*parent).children as *mut *mut KnaMap_i32_i32_TreeNodeBase).add(idx.wrapping_add(1)) =
                        up_child;
                    (*parent).base.num_keys = p_count.wrapping_add(1) as u16;
                    return pair_pair_i32_i32_ptr_bool::new_pair_i32_i32_ptr_ref_bool_0(inserted_ptr, true);
                }
                // Split full InternalNode `parent`.
                rt::local!(tmp_keys_buf, rt::Align4<[i8; 36]>);
                let tmp_keys = launder_i32(&raw mut (*tmp_keys_buf).0 as *mut i32);
                rt::local!(tmp_children, [*mut KnaMap_i32_i32_TreeNodeBase; 10]);
                let p_keys = KnaMap_i32_i32_InternalNode::keys(parent) as *const i32;
                for i in 0..idx {
                    rt::new_at(tmp_keys.add(i), *p_keys.add(i));
                    *(tmp_children as *mut *mut KnaMap_i32_i32_TreeNodeBase).add(i) =
                        *(&raw mut (*parent).children as *mut *mut KnaMap_i32_i32_TreeNodeBase).add(i);
                }
                *(tmp_children as *mut *mut KnaMap_i32_i32_TreeNodeBase).add(idx) =
                    *(&raw mut (*parent).children as *mut *mut KnaMap_i32_i32_TreeNodeBase).add(idx);
                rt::new_at(tmp_keys.add(idx), up_key);
                *(tmp_children as *mut *mut KnaMap_i32_i32_TreeNodeBase).add(idx.wrapping_add(1)) = up_child;
                for i in idx..8 {
                    rt::new_at(tmp_keys.add(i.wrapping_add(1)), *p_keys.add(i));
                    *(tmp_children as *mut *mut KnaMap_i32_i32_TreeNodeBase).add(i.wrapping_add(2)) =
                        *(&raw mut (*parent).children as *mut *mut KnaMap_i32_i32_TreeNodeBase).add(i.wrapping_add(1));
                }
                (*parent).base.num_keys = Self::kMinKeys as u16;
                for i in 0..Self::kMinKeys {
                    Self::SetKey(parent, i, *tmp_keys.add(i));
                    *(&raw mut (*parent).children as *mut *mut KnaMap_i32_i32_TreeNodeBase).add(i) =
                        *(tmp_children as *mut *mut KnaMap_i32_i32_TreeNodeBase).add(i);
                }
                (*parent).children[4] = (*tmp_children)[4];
                let right_internal = Self::AllocInternal(this);
                (*right_internal).base.num_keys = Self::kMinKeys as u16;
                for i in 0..Self::kMinKeys {
                    Self::SetKey(right_internal, i, *tmp_keys.add((Self::kMinKeys + 1).wrapping_add(i)));
                    *(&raw mut (*right_internal).children as *mut *mut KnaMap_i32_i32_TreeNodeBase).add(i) =
                        *(tmp_children as *mut *mut KnaMap_i32_i32_TreeNodeBase)
                            .add((Self::kMinKeys + 1).wrapping_add(i));
                }
                (*right_internal).children[4] = (*tmp_children)[9];
                up_key = *tmp_keys.add(Self::kMinKeys);
                up_child = right_internal as *mut KnaMap_i32_i32_TreeNodeBase;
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
        (*this).root_ = new_root as *mut KnaMap_i32_i32_TreeNodeBase;
        pair_pair_i32_i32_ptr_bool::new_pair_i32_i32_ptr_ref_bool_0(inserted_ptr, true)
    }

    #[inline]
    pub unsafe fn maglev_InsertImpl_i32_ref_i32_ref_i32_ref_1098_6b6a9(
        this: *mut Self,
        k: *const i32,
        args: *const i32,
    ) -> pair_pair_i32_i32_ptr_bool {
        if (*this).root_.is_null() {
            let mut leaf = Self::AllocLeaf(this);
            let res = Self::maglev_InsertIntoNonFullLeaf_i32_ref_LeafNode_ptr_usize_i32_ref_i32_ref_1078_42e2e(
                leaf, 0, k, args,
            );
            (*this).root_ = leaf as *mut KnaMap_i32_i32_TreeNodeBase;
            (*this).size_ = 1;
            return pair_pair_i32_i32_ptr_bool::new_pair_i32_i32_ptr_ref_bool_0(res, true);
        }
        rt::local!(path, [KnaMap_i32_i32_PathEntry; 12]);
        let mut depth: usize = 0;
        let mut curr = (*this).root_;
        while !(*curr).is_leaf {
            let internal = curr as *mut KnaMap_i32_i32_InternalNode;
            let idx = Self::FindChildIndex(internal, k);
            *(path as *mut KnaMap_i32_i32_PathEntry).add(depth) =
                KnaMap_i32_i32_PathEntry { parent: internal, child_idx: idx as u16 };
            depth = depth.wrapping_add(1);
            curr = *(&raw mut (*internal).children as *mut *mut KnaMap_i32_i32_TreeNodeBase).add(idx);
        }
        let mut leaf = curr as *mut KnaMap_i32_i32_LeafNode;
        let pos = Self::LowerBound(leaf, k);
        leaf = Self::UnsharePathToLeaf(this, path as *mut KnaMap_i32_i32_PathEntry, depth, leaf);
        if pos < (*leaf).base.num_keys as usize && *KnaMap_i32_i32_LeafNode::key(leaf, pos) == *k {
            return pair_pair_i32_i32_ptr_bool::new_pair_i32_i32_ptr_bool_0(
                KnaMap_i32_i32_LeafNode::entries(leaf).add(pos),
                false,
            );
        }
        (*this).size_ = (*this).size_.wrapping_add(1);
        if (*leaf).base.num_keys < 8 {
            return pair_pair_i32_i32_ptr_bool::new_pair_i32_i32_ptr_bool_0(
                Self::maglev_InsertIntoNonFullLeaf_i32_ref_LeafNode_ptr_usize_i32_ref_i32_ref_1078_42e2e(
                    leaf, pos, k, args,
                ),
                true,
            );
        }
        // Split full leaf into `leaf` (left) and `right`.
        let right = Self::AllocLeaf(this);
        let mut inserted_ptr: *mut pair_i32_i32 = std::ptr::null_mut::<pair_i32_i32>();
        let left_entries = KnaMap_i32_i32_LeafNode::entries(leaf);
        let right_entries = KnaMap_i32_i32_LeafNode::entries(right);
        if pos <= Self::kMinKeys {
            for i in 0..Self::kMinKeys {
                rt::new_at(right_entries.add(i), *left_entries.add(Self::kMinKeys.wrapping_add(i)));
            }
            (*right).base.num_keys = Self::kMinKeys as u16;
            (*leaf).base.num_keys = Self::kMinKeys as u16;
            inserted_ptr = Self::maglev_InsertIntoNonFullLeaf_i32_ref_LeafNode_ptr_usize_i32_ref_i32_ref_1078_42e2e(
                leaf, pos, k, args,
            );
        } else {
            let kSplit: usize = Self::kMinKeys + 1;
            let kRightInitial: usize = 3;
            for i in 0..kRightInitial {
                rt::new_at(right_entries.add(i), *left_entries.add(kSplit.wrapping_add(i)));
            }
            (*leaf).base.num_keys = kSplit as u16;
            (*right).base.num_keys = kRightInitial as u16;
            inserted_ptr = Self::maglev_InsertIntoNonFullLeaf_i32_ref_LeafNode_ptr_usize_i32_ref_i32_ref_1078_42e2e(
                right,
                pos.wrapping_sub(kSplit),
                k,
                args,
            );
        }
        let mut up_key = *KnaMap_i32_i32_LeafNode::key(right, 0);
        let mut up_child = right as *mut KnaMap_i32_i32_TreeNodeBase;
        let mut d: i32 = (depth as i32).wrapping_sub(1);
        while d >= 0 {
            {
                let parent = (*(path as *mut KnaMap_i32_i32_PathEntry).offset(d as isize)).parent;
                let idx = (*(path as *mut KnaMap_i32_i32_PathEntry).offset(d as isize)).child_idx as usize;
                let p_count = (*parent).base.num_keys as usize;
                if p_count < 8 {
                    let p_keys = KnaMap_i32_i32_InternalNode::keys(parent);
                    let mut i = p_count;
                    while i > idx {
                        Self::SetKey(parent, i, *p_keys.add(i.wrapping_sub(1)));
                        *(&raw mut (*parent).children as *mut *mut KnaMap_i32_i32_TreeNodeBase)
                            .add(i.wrapping_add(1)) =
                            *(&raw mut (*parent).children as *mut *mut KnaMap_i32_i32_TreeNodeBase).add(i);
                        i = i.wrapping_sub(1);
                    }
                    Self::SetKey(parent, idx, up_key);
                    *(&raw mut (*parent).children as *mut *mut KnaMap_i32_i32_TreeNodeBase).add(idx.wrapping_add(1)) =
                        up_child;
                    (*parent).base.num_keys = p_count.wrapping_add(1) as u16;
                    return pair_pair_i32_i32_ptr_bool::new_pair_i32_i32_ptr_ref_bool_0(inserted_ptr, true);
                }
                // Split full InternalNode `parent`.
                rt::local!(tmp_keys_buf, rt::Align4<[i8; 36]>);
                let tmp_keys = launder_i32(&raw mut (*tmp_keys_buf).0 as *mut i32);
                rt::local!(tmp_children, [*mut KnaMap_i32_i32_TreeNodeBase; 10]);
                let p_keys = KnaMap_i32_i32_InternalNode::keys(parent) as *const i32;
                for i in 0..idx {
                    rt::new_at(tmp_keys.add(i), *p_keys.add(i));
                    *(tmp_children as *mut *mut KnaMap_i32_i32_TreeNodeBase).add(i) =
                        *(&raw mut (*parent).children as *mut *mut KnaMap_i32_i32_TreeNodeBase).add(i);
                }
                *(tmp_children as *mut *mut KnaMap_i32_i32_TreeNodeBase).add(idx) =
                    *(&raw mut (*parent).children as *mut *mut KnaMap_i32_i32_TreeNodeBase).add(idx);
                rt::new_at(tmp_keys.add(idx), up_key);
                *(tmp_children as *mut *mut KnaMap_i32_i32_TreeNodeBase).add(idx.wrapping_add(1)) = up_child;
                for i in idx..8 {
                    rt::new_at(tmp_keys.add(i.wrapping_add(1)), *p_keys.add(i));
                    *(tmp_children as *mut *mut KnaMap_i32_i32_TreeNodeBase).add(i.wrapping_add(2)) =
                        *(&raw mut (*parent).children as *mut *mut KnaMap_i32_i32_TreeNodeBase).add(i.wrapping_add(1));
                }
                (*parent).base.num_keys = Self::kMinKeys as u16;
                for i in 0..Self::kMinKeys {
                    Self::SetKey(parent, i, *tmp_keys.add(i));
                    *(&raw mut (*parent).children as *mut *mut KnaMap_i32_i32_TreeNodeBase).add(i) =
                        *(tmp_children as *mut *mut KnaMap_i32_i32_TreeNodeBase).add(i);
                }
                (*parent).children[4] = (*tmp_children)[4];
                let right_internal = Self::AllocInternal(this);
                (*right_internal).base.num_keys = Self::kMinKeys as u16;
                for i in 0..Self::kMinKeys {
                    Self::SetKey(right_internal, i, *tmp_keys.add((Self::kMinKeys + 1).wrapping_add(i)));
                    *(&raw mut (*right_internal).children as *mut *mut KnaMap_i32_i32_TreeNodeBase).add(i) =
                        *(tmp_children as *mut *mut KnaMap_i32_i32_TreeNodeBase)
                            .add((Self::kMinKeys + 1).wrapping_add(i));
                }
                (*right_internal).children[4] = (*tmp_children)[9];
                up_key = *tmp_keys.add(Self::kMinKeys);
                up_child = right_internal as *mut KnaMap_i32_i32_TreeNodeBase;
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
        (*this).root_ = new_root as *mut KnaMap_i32_i32_TreeNodeBase;
        pair_pair_i32_i32_ptr_bool::new_pair_i32_i32_ptr_ref_bool_0(inserted_ptr, true)
    }

    #[inline]
    pub unsafe fn maglev_InsertImpl_i32_ref_i32_ref_i32_ref_1098_c7f32(
        this: *mut Self,
        k: *const i32,
        args: *mut i32,
    ) -> pair_pair_i32_i32_ptr_bool {
        if (*this).root_.is_null() {
            let mut leaf = Self::AllocLeaf(this);
            let res = Self::maglev_InsertIntoNonFullLeaf_i32_ref_LeafNode_ptr_usize_i32_ref_i32_ref_1078_0c1bd(
                leaf, 0, k, args,
            );
            (*this).root_ = leaf as *mut KnaMap_i32_i32_TreeNodeBase;
            (*this).size_ = 1;
            return pair_pair_i32_i32_ptr_bool::new_pair_i32_i32_ptr_ref_bool_0(res, true);
        }
        rt::local!(path, [KnaMap_i32_i32_PathEntry; 12]);
        let mut depth: usize = 0;
        let mut curr = (*this).root_;
        while !(*curr).is_leaf {
            let internal = curr as *mut KnaMap_i32_i32_InternalNode;
            let idx = Self::FindChildIndex(internal, k);
            *(path as *mut KnaMap_i32_i32_PathEntry).add(depth) =
                KnaMap_i32_i32_PathEntry { parent: internal, child_idx: idx as u16 };
            depth = depth.wrapping_add(1);
            curr = *(&raw mut (*internal).children as *mut *mut KnaMap_i32_i32_TreeNodeBase).add(idx);
        }
        let mut leaf = curr as *mut KnaMap_i32_i32_LeafNode;
        let pos = Self::LowerBound(leaf, k);
        leaf = Self::UnsharePathToLeaf(this, path as *mut KnaMap_i32_i32_PathEntry, depth, leaf);
        if pos < (*leaf).base.num_keys as usize && *KnaMap_i32_i32_LeafNode::key(leaf, pos) == *k {
            return pair_pair_i32_i32_ptr_bool::new_pair_i32_i32_ptr_bool_0(
                KnaMap_i32_i32_LeafNode::entries(leaf).add(pos),
                false,
            );
        }
        (*this).size_ = (*this).size_.wrapping_add(1);
        if (*leaf).base.num_keys < 8 {
            return pair_pair_i32_i32_ptr_bool::new_pair_i32_i32_ptr_bool_0(
                Self::maglev_InsertIntoNonFullLeaf_i32_ref_LeafNode_ptr_usize_i32_ref_i32_ref_1078_0c1bd(
                    leaf, pos, k, args,
                ),
                true,
            );
        }
        // Split full leaf into `leaf` (left) and `right`.
        let right = Self::AllocLeaf(this);
        let mut inserted_ptr: *mut pair_i32_i32 = std::ptr::null_mut::<pair_i32_i32>();
        let left_entries = KnaMap_i32_i32_LeafNode::entries(leaf);
        let right_entries = KnaMap_i32_i32_LeafNode::entries(right);
        if pos <= Self::kMinKeys {
            for i in 0..Self::kMinKeys {
                rt::new_at(right_entries.add(i), *left_entries.add(Self::kMinKeys.wrapping_add(i)));
            }
            (*right).base.num_keys = Self::kMinKeys as u16;
            (*leaf).base.num_keys = Self::kMinKeys as u16;
            inserted_ptr = Self::maglev_InsertIntoNonFullLeaf_i32_ref_LeafNode_ptr_usize_i32_ref_i32_ref_1078_0c1bd(
                leaf, pos, k, args,
            );
        } else {
            let kSplit: usize = Self::kMinKeys + 1;
            let kRightInitial: usize = 3;
            for i in 0..kRightInitial {
                rt::new_at(right_entries.add(i), *left_entries.add(kSplit.wrapping_add(i)));
            }
            (*leaf).base.num_keys = kSplit as u16;
            (*right).base.num_keys = kRightInitial as u16;
            inserted_ptr = Self::maglev_InsertIntoNonFullLeaf_i32_ref_LeafNode_ptr_usize_i32_ref_i32_ref_1078_0c1bd(
                right,
                pos.wrapping_sub(kSplit),
                k,
                args,
            );
        }
        let mut up_key = *KnaMap_i32_i32_LeafNode::key(right, 0);
        let mut up_child = right as *mut KnaMap_i32_i32_TreeNodeBase;
        let mut d: i32 = (depth as i32).wrapping_sub(1);
        while d >= 0 {
            {
                let parent = (*(path as *mut KnaMap_i32_i32_PathEntry).offset(d as isize)).parent;
                let idx = (*(path as *mut KnaMap_i32_i32_PathEntry).offset(d as isize)).child_idx as usize;
                let p_count = (*parent).base.num_keys as usize;
                if p_count < 8 {
                    let p_keys = KnaMap_i32_i32_InternalNode::keys(parent);
                    let mut i = p_count;
                    while i > idx {
                        Self::SetKey(parent, i, *p_keys.add(i.wrapping_sub(1)));
                        *(&raw mut (*parent).children as *mut *mut KnaMap_i32_i32_TreeNodeBase)
                            .add(i.wrapping_add(1)) =
                            *(&raw mut (*parent).children as *mut *mut KnaMap_i32_i32_TreeNodeBase).add(i);
                        i = i.wrapping_sub(1);
                    }
                    Self::SetKey(parent, idx, up_key);
                    *(&raw mut (*parent).children as *mut *mut KnaMap_i32_i32_TreeNodeBase).add(idx.wrapping_add(1)) =
                        up_child;
                    (*parent).base.num_keys = p_count.wrapping_add(1) as u16;
                    return pair_pair_i32_i32_ptr_bool::new_pair_i32_i32_ptr_ref_bool_0(inserted_ptr, true);
                }
                // Split full InternalNode `parent`.
                rt::local!(tmp_keys_buf, rt::Align4<[i8; 36]>);
                let tmp_keys = launder_i32(&raw mut (*tmp_keys_buf).0 as *mut i32);
                rt::local!(tmp_children, [*mut KnaMap_i32_i32_TreeNodeBase; 10]);
                let p_keys = KnaMap_i32_i32_InternalNode::keys(parent) as *const i32;
                for i in 0..idx {
                    rt::new_at(tmp_keys.add(i), *p_keys.add(i));
                    *(tmp_children as *mut *mut KnaMap_i32_i32_TreeNodeBase).add(i) =
                        *(&raw mut (*parent).children as *mut *mut KnaMap_i32_i32_TreeNodeBase).add(i);
                }
                *(tmp_children as *mut *mut KnaMap_i32_i32_TreeNodeBase).add(idx) =
                    *(&raw mut (*parent).children as *mut *mut KnaMap_i32_i32_TreeNodeBase).add(idx);
                rt::new_at(tmp_keys.add(idx), up_key);
                *(tmp_children as *mut *mut KnaMap_i32_i32_TreeNodeBase).add(idx.wrapping_add(1)) = up_child;
                for i in idx..8 {
                    rt::new_at(tmp_keys.add(i.wrapping_add(1)), *p_keys.add(i));
                    *(tmp_children as *mut *mut KnaMap_i32_i32_TreeNodeBase).add(i.wrapping_add(2)) =
                        *(&raw mut (*parent).children as *mut *mut KnaMap_i32_i32_TreeNodeBase).add(i.wrapping_add(1));
                }
                (*parent).base.num_keys = Self::kMinKeys as u16;
                for i in 0..Self::kMinKeys {
                    Self::SetKey(parent, i, *tmp_keys.add(i));
                    *(&raw mut (*parent).children as *mut *mut KnaMap_i32_i32_TreeNodeBase).add(i) =
                        *(tmp_children as *mut *mut KnaMap_i32_i32_TreeNodeBase).add(i);
                }
                (*parent).children[4] = (*tmp_children)[4];
                let right_internal = Self::AllocInternal(this);
                (*right_internal).base.num_keys = Self::kMinKeys as u16;
                for i in 0..Self::kMinKeys {
                    Self::SetKey(right_internal, i, *tmp_keys.add((Self::kMinKeys + 1).wrapping_add(i)));
                    *(&raw mut (*right_internal).children as *mut *mut KnaMap_i32_i32_TreeNodeBase).add(i) =
                        *(tmp_children as *mut *mut KnaMap_i32_i32_TreeNodeBase)
                            .add((Self::kMinKeys + 1).wrapping_add(i));
                }
                (*right_internal).children[4] = (*tmp_children)[9];
                up_key = *tmp_keys.add(Self::kMinKeys);
                up_child = right_internal as *mut KnaMap_i32_i32_TreeNodeBase;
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
        (*this).root_ = new_root as *mut KnaMap_i32_i32_TreeNodeBase;
        pair_pair_i32_i32_ptr_bool::new_pair_i32_i32_ptr_ref_bool_0(inserted_ptr, true)
    }

    #[inline]
    pub unsafe fn InsertImpl_i32(this: *mut Self, k: *const i32, args: *mut i32) -> pair_pair_i32_i32_ptr_bool {
        if (*this).root_.is_null() {
            let mut leaf = Self::AllocLeaf(this);
            let res = Self::InsertIntoNonFullLeaf_i32(leaf, 0, k, args);
            (*this).root_ = leaf as *mut KnaMap_i32_i32_TreeNodeBase;
            (*this).size_ = 1;
            return pair_pair_i32_i32_ptr_bool::new_pair_i32_i32_ptr_ref_bool_0(res, true);
        }
        rt::local!(path, [KnaMap_i32_i32_PathEntry; 12]);
        let mut depth: usize = 0;
        let mut curr = (*this).root_;
        while !(*curr).is_leaf {
            let internal = curr as *mut KnaMap_i32_i32_InternalNode;
            let idx = Self::FindChildIndex(internal, k);
            *(path as *mut KnaMap_i32_i32_PathEntry).add(depth) =
                KnaMap_i32_i32_PathEntry { parent: internal, child_idx: idx as u16 };
            depth = depth.wrapping_add(1);
            curr = *(&raw mut (*internal).children as *mut *mut KnaMap_i32_i32_TreeNodeBase).add(idx);
        }
        let mut leaf = curr as *mut KnaMap_i32_i32_LeafNode;
        let pos = Self::LowerBound(leaf, k);
        leaf = Self::UnsharePathToLeaf(this, path as *mut KnaMap_i32_i32_PathEntry, depth, leaf);
        if pos < (*leaf).base.num_keys as usize && *KnaMap_i32_i32_LeafNode::key(leaf, pos) == *k {
            return pair_pair_i32_i32_ptr_bool::new_pair_i32_i32_ptr_bool_0(
                KnaMap_i32_i32_LeafNode::entries(leaf).add(pos),
                false,
            );
        }
        (*this).size_ = (*this).size_.wrapping_add(1);
        if (*leaf).base.num_keys < 8 {
            return pair_pair_i32_i32_ptr_bool::new_pair_i32_i32_ptr_bool_0(
                Self::InsertIntoNonFullLeaf_i32(leaf, pos, k, args),
                true,
            );
        }
        // Split full leaf into `leaf` (left) and `right`.
        let right = Self::AllocLeaf(this);
        let mut inserted_ptr: *mut pair_i32_i32 = std::ptr::null_mut::<pair_i32_i32>();
        let left_entries = KnaMap_i32_i32_LeafNode::entries(leaf);
        let right_entries = KnaMap_i32_i32_LeafNode::entries(right);
        if pos <= Self::kMinKeys {
            for i in 0..Self::kMinKeys {
                rt::new_at(right_entries.add(i), *left_entries.add(Self::kMinKeys.wrapping_add(i)));
            }
            (*right).base.num_keys = Self::kMinKeys as u16;
            (*leaf).base.num_keys = Self::kMinKeys as u16;
            inserted_ptr = Self::InsertIntoNonFullLeaf_i32(leaf, pos, k, args);
        } else {
            let kSplit: usize = Self::kMinKeys + 1;
            let kRightInitial: usize = 3;
            for i in 0..kRightInitial {
                rt::new_at(right_entries.add(i), *left_entries.add(kSplit.wrapping_add(i)));
            }
            (*leaf).base.num_keys = kSplit as u16;
            (*right).base.num_keys = kRightInitial as u16;
            inserted_ptr = Self::InsertIntoNonFullLeaf_i32(right, pos.wrapping_sub(kSplit), k, args);
        }
        let mut up_key = *KnaMap_i32_i32_LeafNode::key(right, 0);
        let mut up_child = right as *mut KnaMap_i32_i32_TreeNodeBase;
        let mut d: i32 = (depth as i32).wrapping_sub(1);
        while d >= 0 {
            {
                let parent = (*(path as *mut KnaMap_i32_i32_PathEntry).offset(d as isize)).parent;
                let idx = (*(path as *mut KnaMap_i32_i32_PathEntry).offset(d as isize)).child_idx as usize;
                let p_count = (*parent).base.num_keys as usize;
                if p_count < 8 {
                    let p_keys = KnaMap_i32_i32_InternalNode::keys(parent);
                    let mut i = p_count;
                    while i > idx {
                        Self::SetKey(parent, i, *p_keys.add(i.wrapping_sub(1)));
                        *(&raw mut (*parent).children as *mut *mut KnaMap_i32_i32_TreeNodeBase)
                            .add(i.wrapping_add(1)) =
                            *(&raw mut (*parent).children as *mut *mut KnaMap_i32_i32_TreeNodeBase).add(i);
                        i = i.wrapping_sub(1);
                    }
                    Self::SetKey(parent, idx, up_key);
                    *(&raw mut (*parent).children as *mut *mut KnaMap_i32_i32_TreeNodeBase).add(idx.wrapping_add(1)) =
                        up_child;
                    (*parent).base.num_keys = p_count.wrapping_add(1) as u16;
                    return pair_pair_i32_i32_ptr_bool::new_pair_i32_i32_ptr_ref_bool_0(inserted_ptr, true);
                }
                // Split full InternalNode `parent`.
                rt::local!(tmp_keys_buf, rt::Align4<[i8; 36]>);
                let tmp_keys = launder_i32(&raw mut (*tmp_keys_buf).0 as *mut i32);
                rt::local!(tmp_children, [*mut KnaMap_i32_i32_TreeNodeBase; 10]);
                let p_keys = KnaMap_i32_i32_InternalNode::keys(parent) as *const i32;
                for i in 0..idx {
                    rt::new_at(tmp_keys.add(i), *p_keys.add(i));
                    *(tmp_children as *mut *mut KnaMap_i32_i32_TreeNodeBase).add(i) =
                        *(&raw mut (*parent).children as *mut *mut KnaMap_i32_i32_TreeNodeBase).add(i);
                }
                *(tmp_children as *mut *mut KnaMap_i32_i32_TreeNodeBase).add(idx) =
                    *(&raw mut (*parent).children as *mut *mut KnaMap_i32_i32_TreeNodeBase).add(idx);
                rt::new_at(tmp_keys.add(idx), up_key);
                *(tmp_children as *mut *mut KnaMap_i32_i32_TreeNodeBase).add(idx.wrapping_add(1)) = up_child;
                for i in idx..8 {
                    rt::new_at(tmp_keys.add(i.wrapping_add(1)), *p_keys.add(i));
                    *(tmp_children as *mut *mut KnaMap_i32_i32_TreeNodeBase).add(i.wrapping_add(2)) =
                        *(&raw mut (*parent).children as *mut *mut KnaMap_i32_i32_TreeNodeBase).add(i.wrapping_add(1));
                }
                (*parent).base.num_keys = Self::kMinKeys as u16;
                for i in 0..Self::kMinKeys {
                    Self::SetKey(parent, i, *tmp_keys.add(i));
                    *(&raw mut (*parent).children as *mut *mut KnaMap_i32_i32_TreeNodeBase).add(i) =
                        *(tmp_children as *mut *mut KnaMap_i32_i32_TreeNodeBase).add(i);
                }
                (*parent).children[4] = (*tmp_children)[4];
                let right_internal = Self::AllocInternal(this);
                (*right_internal).base.num_keys = Self::kMinKeys as u16;
                for i in 0..Self::kMinKeys {
                    Self::SetKey(right_internal, i, *tmp_keys.add((Self::kMinKeys + 1).wrapping_add(i)));
                    *(&raw mut (*right_internal).children as *mut *mut KnaMap_i32_i32_TreeNodeBase).add(i) =
                        *(tmp_children as *mut *mut KnaMap_i32_i32_TreeNodeBase)
                            .add((Self::kMinKeys + 1).wrapping_add(i));
                }
                (*right_internal).children[4] = (*tmp_children)[9];
                up_key = *tmp_keys.add(Self::kMinKeys);
                up_child = right_internal as *mut KnaMap_i32_i32_TreeNodeBase;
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
        (*this).root_ = new_root as *mut KnaMap_i32_i32_TreeNodeBase;
        pair_pair_i32_i32_ptr_bool::new_pair_i32_i32_ptr_ref_bool_0(inserted_ptr, true)
    }
}

impl KnaMap_i32_MockNodeInfo_4 {
    #[inline]
    pub unsafe fn InsertImpl(this: *mut Self, k: *const i32) -> pair_pair_i32_MockNodeInfo_ptr_bool {
        if (*this).root_.is_null() {
            let mut leaf = Self::AllocLeaf(this);
            let res = Self::InsertIntoNonFullLeaf(leaf, 0, k);
            (*this).root_ = leaf as *mut KnaMap_i32_MockNodeInfo_4_TreeNodeBase;
            (*this).size_ = 1;
            return pair_pair_i32_MockNodeInfo_ptr_bool::new_9190(res, true);
        }
        rt::local!(path, [KnaMap_i32_MockNodeInfo_4_PathEntry; 12]);
        let mut depth: usize = 0;
        let mut curr = (*this).root_;
        while !(*curr).is_leaf {
            let internal = curr as *mut KnaMap_i32_MockNodeInfo_4_InternalNode;
            let idx = Self::FindChildIndex(internal, k);
            *(path as *mut KnaMap_i32_MockNodeInfo_4_PathEntry).add(depth) =
                KnaMap_i32_MockNodeInfo_4_PathEntry { parent: internal, child_idx: idx as u16 };
            depth = depth.wrapping_add(1);
            curr = *(&raw mut (*internal).children as *mut *mut KnaMap_i32_MockNodeInfo_4_TreeNodeBase).add(idx);
        }
        let mut leaf = curr as *mut KnaMap_i32_MockNodeInfo_4_LeafNode;
        let pos = Self::LowerBound(leaf, k);
        leaf = Self::UnsharePathToLeaf(this, path as *mut KnaMap_i32_MockNodeInfo_4_PathEntry, depth, leaf);
        if pos < (*leaf).base.num_keys as usize && *KnaMap_i32_MockNodeInfo_4_LeafNode::key(leaf, pos) == *k {
            return pair_pair_i32_MockNodeInfo_ptr_bool::new_pair_i32_MockNodeInfo_ptr_bool_0(
                KnaMap_i32_MockNodeInfo_4_LeafNode::entries(leaf).add(pos),
                false,
            );
        }
        (*this).size_ = (*this).size_.wrapping_add(1);
        if (*leaf).base.num_keys < 4 {
            return pair_pair_i32_MockNodeInfo_ptr_bool::new_pair_i32_MockNodeInfo_ptr_bool_0(
                Self::InsertIntoNonFullLeaf(leaf, pos, k),
                true,
            );
        }
        // Split full leaf into `leaf` (left) and `right`.
        let right = Self::AllocLeaf(this);
        let mut inserted_ptr: *mut pair_i32_MockNodeInfo = std::ptr::null_mut::<pair_i32_MockNodeInfo>();
        let left_entries = KnaMap_i32_MockNodeInfo_4_LeafNode::entries(leaf);
        let right_entries = KnaMap_i32_MockNodeInfo_4_LeafNode::entries(right);
        if pos <= Self::kMinKeys {
            for i in 0..Self::kMinKeys {
                rt::new_at(right_entries.add(i), *left_entries.add(Self::kMinKeys.wrapping_add(i)));
            }
            (*right).base.num_keys = Self::kMinKeys as u16;
            (*leaf).base.num_keys = Self::kMinKeys as u16;
            inserted_ptr = Self::InsertIntoNonFullLeaf(leaf, pos, k);
        } else {
            let kSplit: usize = Self::kMinKeys + 1;
            let kRightInitial: usize = 1;
            for i in 0..kRightInitial {
                rt::new_at(right_entries.add(i), *left_entries.add(kSplit.wrapping_add(i)));
            }
            (*leaf).base.num_keys = kSplit as u16;
            (*right).base.num_keys = kRightInitial as u16;
            inserted_ptr = Self::InsertIntoNonFullLeaf(right, pos.wrapping_sub(kSplit), k);
        }
        let mut up_key = *KnaMap_i32_MockNodeInfo_4_LeafNode::key(right, 0);
        let mut up_child = right as *mut KnaMap_i32_MockNodeInfo_4_TreeNodeBase;
        let mut d: i32 = (depth as i32).wrapping_sub(1);
        while d >= 0 {
            {
                let parent = (*(path as *mut KnaMap_i32_MockNodeInfo_4_PathEntry).offset(d as isize)).parent;
                let idx = (*(path as *mut KnaMap_i32_MockNodeInfo_4_PathEntry).offset(d as isize)).child_idx as usize;
                let p_count = (*parent).base.num_keys as usize;
                if p_count < 4 {
                    let p_keys = KnaMap_i32_MockNodeInfo_4_InternalNode::keys(parent);
                    let mut i = p_count;
                    while i > idx {
                        Self::SetKey(parent, i, *p_keys.add(i.wrapping_sub(1)));
                        *(&raw mut (*parent).children as *mut *mut KnaMap_i32_MockNodeInfo_4_TreeNodeBase)
                            .add(i.wrapping_add(1)) =
                            *(&raw mut (*parent).children as *mut *mut KnaMap_i32_MockNodeInfo_4_TreeNodeBase).add(i);
                        i = i.wrapping_sub(1);
                    }
                    Self::SetKey(parent, idx, up_key);
                    *(&raw mut (*parent).children as *mut *mut KnaMap_i32_MockNodeInfo_4_TreeNodeBase)
                        .add(idx.wrapping_add(1)) = up_child;
                    (*parent).base.num_keys = p_count.wrapping_add(1) as u16;
                    return pair_pair_i32_MockNodeInfo_ptr_bool::new_9190(inserted_ptr, true);
                }
                // Split full InternalNode `parent`.
                rt::local!(tmp_keys_buf, rt::Align4<[i8; 20]>);
                let tmp_keys = launder_i32(&raw mut (*tmp_keys_buf).0 as *mut i32);
                rt::local!(tmp_children, [*mut KnaMap_i32_MockNodeInfo_4_TreeNodeBase; 6]);
                let p_keys = KnaMap_i32_MockNodeInfo_4_InternalNode::keys(parent) as *const i32;
                for i in 0..idx {
                    rt::new_at(tmp_keys.add(i), *p_keys.add(i));
                    *(tmp_children as *mut *mut KnaMap_i32_MockNodeInfo_4_TreeNodeBase).add(i) =
                        *(&raw mut (*parent).children as *mut *mut KnaMap_i32_MockNodeInfo_4_TreeNodeBase).add(i);
                }
                *(tmp_children as *mut *mut KnaMap_i32_MockNodeInfo_4_TreeNodeBase).add(idx) =
                    *(&raw mut (*parent).children as *mut *mut KnaMap_i32_MockNodeInfo_4_TreeNodeBase).add(idx);
                rt::new_at(tmp_keys.add(idx), up_key);
                *(tmp_children as *mut *mut KnaMap_i32_MockNodeInfo_4_TreeNodeBase).add(idx.wrapping_add(1)) = up_child;
                for i in idx..4 {
                    rt::new_at(tmp_keys.add(i.wrapping_add(1)), *p_keys.add(i));
                    *(tmp_children as *mut *mut KnaMap_i32_MockNodeInfo_4_TreeNodeBase).add(i.wrapping_add(2)) =
                        *(&raw mut (*parent).children as *mut *mut KnaMap_i32_MockNodeInfo_4_TreeNodeBase)
                            .add(i.wrapping_add(1));
                }
                (*parent).base.num_keys = Self::kMinKeys as u16;
                for i in 0..Self::kMinKeys {
                    Self::SetKey(parent, i, *tmp_keys.add(i));
                    *(&raw mut (*parent).children as *mut *mut KnaMap_i32_MockNodeInfo_4_TreeNodeBase).add(i) =
                        *(tmp_children as *mut *mut KnaMap_i32_MockNodeInfo_4_TreeNodeBase).add(i);
                }
                (*parent).children[2] = (*tmp_children)[2];
                let right_internal = Self::AllocInternal(this);
                (*right_internal).base.num_keys = Self::kMinKeys as u16;
                for i in 0..Self::kMinKeys {
                    Self::SetKey(right_internal, i, *tmp_keys.add((Self::kMinKeys + 1).wrapping_add(i)));
                    *(&raw mut (*right_internal).children as *mut *mut KnaMap_i32_MockNodeInfo_4_TreeNodeBase).add(i) =
                        *(tmp_children as *mut *mut KnaMap_i32_MockNodeInfo_4_TreeNodeBase)
                            .add((Self::kMinKeys + 1).wrapping_add(i));
                }
                (*right_internal).children[2] = (*tmp_children)[5];
                up_key = *tmp_keys.add(Self::kMinKeys);
                up_child = right_internal as *mut KnaMap_i32_MockNodeInfo_4_TreeNodeBase;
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
        (*this).root_ = new_root as *mut KnaMap_i32_MockNodeInfo_4_TreeNodeBase;
        pair_pair_i32_MockNodeInfo_ptr_bool::new_9190(inserted_ptr, true)
    }
}

impl KnaMap_i32_KnaMap_i32_i32_4_4 {
    #[inline]
    pub unsafe fn InsertImpl_Pool_ptr(
        this: *mut Self,
        k: *const i32,
        args: *mut *mut KnaMap_i32_i32_4_Pool,
    ) -> pair_2f46 {
        if (*this).root_.is_null() {
            let mut leaf = Self::AllocLeaf(this);
            let res = Self::InsertIntoNonFullLeaf_Pool_ptr(leaf, 0, k, args);
            (*this).root_ = leaf as *mut KnaMap_i32_KnaMap_i32_i32_4_4_TreeNodeBase;
            (*this).size_ = 1;
            return pair_2f46::new_ff3e(res, true);
        }
        rt::local!(path, [KnaMap_i32_KnaMap_i32_i32_4_4_PathEntry; 12]);
        let mut depth: usize = 0;
        let mut curr = (*this).root_;
        while !(*curr).is_leaf {
            let internal = curr as *mut KnaMap_i32_KnaMap_i32_i32_4_4_InternalNode;
            let idx = Self::FindChildIndex(internal, k);
            *(path as *mut KnaMap_i32_KnaMap_i32_i32_4_4_PathEntry).add(depth) =
                KnaMap_i32_KnaMap_i32_i32_4_4_PathEntry { parent: internal, child_idx: idx as u16 };
            depth = depth.wrapping_add(1);
            curr = *(&raw mut (*internal).children as *mut *mut KnaMap_i32_KnaMap_i32_i32_4_4_TreeNodeBase).add(idx);
        }
        let mut leaf = curr as *mut KnaMap_i32_KnaMap_i32_i32_4_4_LeafNode;
        let pos = Self::LowerBound(leaf, k);
        leaf = Self::UnsharePathToLeaf(this, path as *mut KnaMap_i32_KnaMap_i32_i32_4_4_PathEntry, depth, leaf);
        if pos < (*leaf).base.num_keys as usize && *KnaMap_i32_KnaMap_i32_i32_4_4_LeafNode::key(leaf, pos) == *k {
            return pair_2f46::new_1925(KnaMap_i32_KnaMap_i32_i32_4_4_LeafNode::entries(leaf).add(pos), false);
        }
        (*this).size_ = (*this).size_.wrapping_add(1);
        if (*leaf).base.num_keys < 4 {
            return pair_2f46::new_1925(Self::InsertIntoNonFullLeaf_Pool_ptr(leaf, pos, k, args), true);
        }
        // Split full leaf into `leaf` (left) and `right`.
        let right = Self::AllocLeaf(this);
        let mut inserted_ptr: *mut pair_i32_KnaMap_i32_i32_4 = std::ptr::null_mut::<pair_i32_KnaMap_i32_i32_4>();
        let left_entries = KnaMap_i32_KnaMap_i32_i32_4_4_LeafNode::entries(leaf);
        let right_entries = KnaMap_i32_KnaMap_i32_i32_4_4_LeafNode::entries(right);
        if pos <= Self::kMinKeys {
            for i in 0..Self::kMinKeys {
                rt::new_at(
                    right_entries.add(i),
                    pair_i32_KnaMap_i32_i32_4::__Cr_new_pair_i32_KnaMap_i32_i32_4_ref_d51ce(
                        left_entries.add(Self::kMinKeys.wrapping_add(i)),
                    ),
                );
                pair_i32_KnaMap_i32_i32_4::dtor(left_entries.add(Self::kMinKeys.wrapping_add(i)));
            }
            (*right).base.num_keys = Self::kMinKeys as u16;
            (*leaf).base.num_keys = Self::kMinKeys as u16;
            inserted_ptr = Self::InsertIntoNonFullLeaf_Pool_ptr(leaf, pos, k, args);
        } else {
            let kSplit: usize = Self::kMinKeys + 1;
            let kRightInitial: usize = 1;
            for i in 0..kRightInitial {
                rt::new_at(
                    right_entries.add(i),
                    pair_i32_KnaMap_i32_i32_4::__Cr_new_pair_i32_KnaMap_i32_i32_4_ref_d51ce(
                        left_entries.add(kSplit.wrapping_add(i)),
                    ),
                );
                pair_i32_KnaMap_i32_i32_4::dtor(left_entries.add(kSplit.wrapping_add(i)));
            }
            (*leaf).base.num_keys = kSplit as u16;
            (*right).base.num_keys = kRightInitial as u16;
            inserted_ptr = Self::InsertIntoNonFullLeaf_Pool_ptr(right, pos.wrapping_sub(kSplit), k, args);
        }
        let mut up_key = *KnaMap_i32_KnaMap_i32_i32_4_4_LeafNode::key(right, 0);
        let mut up_child = right as *mut KnaMap_i32_KnaMap_i32_i32_4_4_TreeNodeBase;
        let mut d: i32 = (depth as i32).wrapping_sub(1);
        while d >= 0 {
            {
                let parent = (*(path as *mut KnaMap_i32_KnaMap_i32_i32_4_4_PathEntry).offset(d as isize)).parent;
                let idx =
                    (*(path as *mut KnaMap_i32_KnaMap_i32_i32_4_4_PathEntry).offset(d as isize)).child_idx as usize;
                let p_count = (*parent).base.num_keys as usize;
                if p_count < 4 {
                    let p_keys = KnaMap_i32_KnaMap_i32_i32_4_4_InternalNode::keys(parent);
                    let mut i = p_count;
                    while i > idx {
                        Self::SetKey(parent, i, *p_keys.add(i.wrapping_sub(1)));
                        *(&raw mut (*parent).children as *mut *mut KnaMap_i32_KnaMap_i32_i32_4_4_TreeNodeBase)
                            .add(i.wrapping_add(1)) = *(&raw mut (*parent).children
                            as *mut *mut KnaMap_i32_KnaMap_i32_i32_4_4_TreeNodeBase)
                            .add(i);
                        i = i.wrapping_sub(1);
                    }
                    Self::SetKey(parent, idx, up_key);
                    *(&raw mut (*parent).children as *mut *mut KnaMap_i32_KnaMap_i32_i32_4_4_TreeNodeBase)
                        .add(idx.wrapping_add(1)) = up_child;
                    (*parent).base.num_keys = p_count.wrapping_add(1) as u16;
                    return pair_2f46::new_ff3e(inserted_ptr, true);
                }
                // Split full InternalNode `parent`.
                rt::local!(tmp_keys_buf, rt::Align4<[i8; 20]>);
                let tmp_keys = launder_i32(&raw mut (*tmp_keys_buf).0 as *mut i32);
                rt::local!(tmp_children, [*mut KnaMap_i32_KnaMap_i32_i32_4_4_TreeNodeBase; 6]);
                let p_keys = KnaMap_i32_KnaMap_i32_i32_4_4_InternalNode::keys(parent) as *const i32;
                for i in 0..idx {
                    rt::new_at(tmp_keys.add(i), *p_keys.add(i));
                    *(tmp_children as *mut *mut KnaMap_i32_KnaMap_i32_i32_4_4_TreeNodeBase).add(i) =
                        *(&raw mut (*parent).children as *mut *mut KnaMap_i32_KnaMap_i32_i32_4_4_TreeNodeBase).add(i);
                }
                *(tmp_children as *mut *mut KnaMap_i32_KnaMap_i32_i32_4_4_TreeNodeBase).add(idx) =
                    *(&raw mut (*parent).children as *mut *mut KnaMap_i32_KnaMap_i32_i32_4_4_TreeNodeBase).add(idx);
                rt::new_at(tmp_keys.add(idx), up_key);
                *(tmp_children as *mut *mut KnaMap_i32_KnaMap_i32_i32_4_4_TreeNodeBase).add(idx.wrapping_add(1)) =
                    up_child;
                for i in idx..4 {
                    rt::new_at(tmp_keys.add(i.wrapping_add(1)), *p_keys.add(i));
                    *(tmp_children as *mut *mut KnaMap_i32_KnaMap_i32_i32_4_4_TreeNodeBase).add(i.wrapping_add(2)) =
                        *(&raw mut (*parent).children as *mut *mut KnaMap_i32_KnaMap_i32_i32_4_4_TreeNodeBase)
                            .add(i.wrapping_add(1));
                }
                (*parent).base.num_keys = Self::kMinKeys as u16;
                for i in 0..Self::kMinKeys {
                    Self::SetKey(parent, i, *tmp_keys.add(i));
                    *(&raw mut (*parent).children as *mut *mut KnaMap_i32_KnaMap_i32_i32_4_4_TreeNodeBase).add(i) =
                        *(tmp_children as *mut *mut KnaMap_i32_KnaMap_i32_i32_4_4_TreeNodeBase).add(i);
                }
                (*parent).children[2] = (*tmp_children)[2];
                let right_internal = Self::AllocInternal(this);
                (*right_internal).base.num_keys = Self::kMinKeys as u16;
                for i in 0..Self::kMinKeys {
                    Self::SetKey(right_internal, i, *tmp_keys.add((Self::kMinKeys + 1).wrapping_add(i)));
                    *(&raw mut (*right_internal).children as *mut *mut KnaMap_i32_KnaMap_i32_i32_4_4_TreeNodeBase)
                        .add(i) = *(tmp_children as *mut *mut KnaMap_i32_KnaMap_i32_i32_4_4_TreeNodeBase)
                        .add((Self::kMinKeys + 1).wrapping_add(i));
                }
                (*right_internal).children[2] = (*tmp_children)[5];
                up_key = *tmp_keys.add(Self::kMinKeys);
                up_child = right_internal as *mut KnaMap_i32_KnaMap_i32_i32_4_4_TreeNodeBase;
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
        (*this).root_ = new_root as *mut KnaMap_i32_KnaMap_i32_i32_4_4_TreeNodeBase;
        pair_2f46::new_ff3e(inserted_ptr, true)
    }
}

impl KnaMap_u32_MockAvailableExpression_4 {
    #[inline]
    pub unsafe fn InsertImpl(this: *mut Self, k: *const u32) -> pair_666a {
        if (*this).root_.is_null() {
            let mut leaf = Self::AllocLeaf(this);
            let res = Self::InsertIntoNonFullLeaf(leaf, 0, k);
            (*this).root_ = leaf as *mut KnaMap_u32_MockAvailableExpression_4_TreeNodeBase;
            (*this).size_ = 1;
            return pair_666a::new_8311(res, true);
        }
        rt::local!(path, [KnaMap_u32_MockAvailableExpression_4_PathEntry; 12]);
        let mut depth: usize = 0;
        let mut curr = (*this).root_;
        while !(*curr).is_leaf {
            let internal = curr as *mut KnaMap_u32_MockAvailableExpression_4_InternalNode;
            let idx = Self::FindChildIndex(internal, k);
            *(path as *mut KnaMap_u32_MockAvailableExpression_4_PathEntry).add(depth) =
                KnaMap_u32_MockAvailableExpression_4_PathEntry { parent: internal, child_idx: idx as u16 };
            depth = depth.wrapping_add(1);
            curr = *(&raw mut (*internal).children as *mut *mut KnaMap_u32_MockAvailableExpression_4_TreeNodeBase)
                .add(idx);
        }
        let mut leaf = curr as *mut KnaMap_u32_MockAvailableExpression_4_LeafNode;
        let pos = Self::LowerBound(leaf, k);
        leaf = Self::UnsharePathToLeaf(this, path as *mut KnaMap_u32_MockAvailableExpression_4_PathEntry, depth, leaf);
        if pos < (*leaf).base.num_keys as usize && *KnaMap_u32_MockAvailableExpression_4_LeafNode::key(leaf, pos) == *k
        {
            return pair_666a::new_370b(KnaMap_u32_MockAvailableExpression_4_LeafNode::entries(leaf).add(pos), false);
        }
        (*this).size_ = (*this).size_.wrapping_add(1);
        if (*leaf).base.num_keys < 4 {
            return pair_666a::new_370b(Self::InsertIntoNonFullLeaf(leaf, pos, k), true);
        }
        // Split full leaf into `leaf` (left) and `right`.
        let right = Self::AllocLeaf(this);
        let mut inserted_ptr: *mut pair_u32_MockAvailableExpression =
            std::ptr::null_mut::<pair_u32_MockAvailableExpression>();
        let left_entries = KnaMap_u32_MockAvailableExpression_4_LeafNode::entries(leaf);
        let right_entries = KnaMap_u32_MockAvailableExpression_4_LeafNode::entries(right);
        if pos <= Self::kMinKeys {
            for i in 0..Self::kMinKeys {
                rt::new_at(right_entries.add(i), *left_entries.add(Self::kMinKeys.wrapping_add(i)));
            }
            (*right).base.num_keys = Self::kMinKeys as u16;
            (*leaf).base.num_keys = Self::kMinKeys as u16;
            inserted_ptr = Self::InsertIntoNonFullLeaf(leaf, pos, k);
        } else {
            let kSplit: usize = Self::kMinKeys + 1;
            let kRightInitial: usize = 1;
            for i in 0..kRightInitial {
                rt::new_at(right_entries.add(i), *left_entries.add(kSplit.wrapping_add(i)));
            }
            (*leaf).base.num_keys = kSplit as u16;
            (*right).base.num_keys = kRightInitial as u16;
            inserted_ptr = Self::InsertIntoNonFullLeaf(right, pos.wrapping_sub(kSplit), k);
        }
        let mut up_key = *KnaMap_u32_MockAvailableExpression_4_LeafNode::key(right, 0);
        let mut up_child = right as *mut KnaMap_u32_MockAvailableExpression_4_TreeNodeBase;
        let mut d: i32 = (depth as i32).wrapping_sub(1);
        while d >= 0 {
            {
                let parent = (*(path as *mut KnaMap_u32_MockAvailableExpression_4_PathEntry).offset(d as isize)).parent;
                let idx = (*(path as *mut KnaMap_u32_MockAvailableExpression_4_PathEntry).offset(d as isize)).child_idx
                    as usize;
                let p_count = (*parent).base.num_keys as usize;
                if p_count < 4 {
                    let p_keys = KnaMap_u32_MockAvailableExpression_4_InternalNode::keys(parent);
                    let mut i = p_count;
                    while i > idx {
                        Self::SetKey(parent, i, *p_keys.add(i.wrapping_sub(1)));
                        *(&raw mut (*parent).children as *mut *mut KnaMap_u32_MockAvailableExpression_4_TreeNodeBase)
                            .add(i.wrapping_add(1)) = *(&raw mut (*parent).children
                            as *mut *mut KnaMap_u32_MockAvailableExpression_4_TreeNodeBase)
                            .add(i);
                        i = i.wrapping_sub(1);
                    }
                    Self::SetKey(parent, idx, up_key);
                    *(&raw mut (*parent).children as *mut *mut KnaMap_u32_MockAvailableExpression_4_TreeNodeBase)
                        .add(idx.wrapping_add(1)) = up_child;
                    (*parent).base.num_keys = p_count.wrapping_add(1) as u16;
                    return pair_666a::new_8311(inserted_ptr, true);
                }
                // Split full InternalNode `parent`.
                rt::local!(tmp_keys_buf, rt::Align4<[i8; 20]>);
                let tmp_keys = launder_u32(&raw mut (*tmp_keys_buf).0 as *mut u32);
                rt::local!(tmp_children, [*mut KnaMap_u32_MockAvailableExpression_4_TreeNodeBase; 6]);
                let p_keys = KnaMap_u32_MockAvailableExpression_4_InternalNode::keys(parent) as *const u32;
                for i in 0..idx {
                    rt::new_at(tmp_keys.add(i), *p_keys.add(i));
                    *(tmp_children as *mut *mut KnaMap_u32_MockAvailableExpression_4_TreeNodeBase).add(i) =
                        *(&raw mut (*parent).children as *mut *mut KnaMap_u32_MockAvailableExpression_4_TreeNodeBase)
                            .add(i);
                }
                *(tmp_children as *mut *mut KnaMap_u32_MockAvailableExpression_4_TreeNodeBase).add(idx) =
                    *(&raw mut (*parent).children as *mut *mut KnaMap_u32_MockAvailableExpression_4_TreeNodeBase)
                        .add(idx);
                rt::new_at(tmp_keys.add(idx), up_key);
                *(tmp_children as *mut *mut KnaMap_u32_MockAvailableExpression_4_TreeNodeBase)
                    .add(idx.wrapping_add(1)) = up_child;
                for i in idx..4 {
                    rt::new_at(tmp_keys.add(i.wrapping_add(1)), *p_keys.add(i));
                    *(tmp_children as *mut *mut KnaMap_u32_MockAvailableExpression_4_TreeNodeBase)
                        .add(i.wrapping_add(2)) = *(&raw mut (*parent).children
                        as *mut *mut KnaMap_u32_MockAvailableExpression_4_TreeNodeBase)
                        .add(i.wrapping_add(1));
                }
                (*parent).base.num_keys = Self::kMinKeys as u16;
                for i in 0..Self::kMinKeys {
                    Self::SetKey(parent, i, *tmp_keys.add(i));
                    *(&raw mut (*parent).children as *mut *mut KnaMap_u32_MockAvailableExpression_4_TreeNodeBase)
                        .add(i) = *(tmp_children as *mut *mut KnaMap_u32_MockAvailableExpression_4_TreeNodeBase).add(i);
                }
                (*parent).children[2] = (*tmp_children)[2];
                let right_internal = Self::AllocInternal(this);
                (*right_internal).base.num_keys = Self::kMinKeys as u16;
                for i in 0..Self::kMinKeys {
                    Self::SetKey(right_internal, i, *tmp_keys.add((Self::kMinKeys + 1).wrapping_add(i)));
                    *(&raw mut (*right_internal).children
                        as *mut *mut KnaMap_u32_MockAvailableExpression_4_TreeNodeBase)
                        .add(i) = *(tmp_children as *mut *mut KnaMap_u32_MockAvailableExpression_4_TreeNodeBase)
                        .add((Self::kMinKeys + 1).wrapping_add(i));
                }
                (*right_internal).children[2] = (*tmp_children)[5];
                up_key = *tmp_keys.add(Self::kMinKeys);
                up_child = right_internal as *mut KnaMap_u32_MockAvailableExpression_4_TreeNodeBase;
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
        (*this).root_ = new_root as *mut KnaMap_u32_MockAvailableExpression_4_TreeNodeBase;
        pair_666a::new_8311(inserted_ptr, true)
    }
}

impl KnaMap_i32_i32_4 {
    #[inline]
    pub unsafe fn maglev_MutateValuesRec_Lambda_TreeNodeBase_ptr_PathEntry_ptr_usize_bool_Lambd_20c3e(
        this: *mut Self,
        curr: *mut KnaMap_i32_i32_4_TreeNodeBase,
        path: *mut KnaMap_i32_i32_4_PathEntry,
        depth: usize,
        mut path_unshared: bool,
        fn_: *mut KnaMapTest_RunRandomizedDifferentialAgainstStdMap_KnaMap_i32_i32_4_Lambda_221,
    ) {
        if (*curr).is_leaf {
            let mut leaf = curr as *mut KnaMap_i32_i32_4_LeafNode;
            let mut unshared: bool = path_unshared && (*leaf).base.ref_count == 1;
            let mut i: usize = 0;
            let n = (*leaf).base.num_keys as usize;
            while i < n {
                'next: {
                    if !unshared {
                        let mut temp_val = *KnaMap_i32_i32_4_LeafNode::value(leaf, i);
                        KnaMapTest_RunRandomizedDifferentialAgainstStdMap_KnaMap_i32_i32_4_Lambda_221::call(
                            fn_,
                            *KnaMap_i32_i32_4_LeafNode::key(leaf, i),
                            &raw mut temp_val,
                        );
                        if Self::ValueEquals(temp_val, *KnaMap_i32_i32_4_LeafNode::value(leaf, i)) {
                            break 'next;
                        }
                        leaf = Self::UnsharePathToLeaf(this, path, depth, leaf);
                        unshared = true;
                        *KnaMap_i32_i32_4_LeafNode::value(leaf, i) = temp_val;
                        break 'next;
                    }
                    KnaMapTest_RunRandomizedDifferentialAgainstStdMap_KnaMap_i32_i32_4_Lambda_221::call(
                        fn_,
                        *KnaMap_i32_i32_4_LeafNode::key(leaf, i),
                        KnaMap_i32_i32_4_LeafNode::value(leaf, i),
                    );
                }
                i = i.wrapping_add(1);
            }
            return;
        }
        let mut internal = curr as *mut KnaMap_i32_i32_4_InternalNode;
        let count = (*internal).base.num_keys as usize;
        let mut i: usize = 0;
        while i <= count {
            *path.add(depth) = KnaMap_i32_i32_4_PathEntry { parent: internal, child_idx: i as u16 };
            Self::maglev_MutateValuesRec_Lambda_TreeNodeBase_ptr_PathEntry_ptr_usize_bool_Lambd_20c3e(
                this,
                *(&raw mut (*internal).children as *mut *mut KnaMap_i32_i32_4_TreeNodeBase).add(i),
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
    pub unsafe fn maglev_MutateValuesRec_Lambda_TreeNodeBase_ptr_PathEntry_ptr_usize_bool_Lambd_44e85(
        this: *mut Self,
        curr: *mut KnaMap_i32_i32_4_TreeNodeBase,
        path: *mut KnaMap_i32_i32_4_PathEntry,
        depth: usize,
        mut path_unshared: bool,
        fn_: *mut KnaMapTest_CopyOnWriteAndPoolFreelistReuse_Test_TestBody_Lambda_343,
    ) {
        if (*curr).is_leaf {
            let mut leaf = curr as *mut KnaMap_i32_i32_4_LeafNode;
            let mut unshared: bool = path_unshared && (*leaf).base.ref_count == 1;
            let mut i: usize = 0;
            let n = (*leaf).base.num_keys as usize;
            while i < n {
                'next: {
                    if !unshared {
                        let temp_val = *KnaMap_i32_i32_4_LeafNode::value(leaf, i);
                        if Self::ValueEquals(temp_val, *KnaMap_i32_i32_4_LeafNode::value(leaf, i)) {
                            break 'next;
                        }
                        leaf = Self::UnsharePathToLeaf(this, path, depth, leaf);
                        unshared = true;
                        *KnaMap_i32_i32_4_LeafNode::value(leaf, i) = temp_val;
                    }
                }
                i = i.wrapping_add(1);
            }
            return;
        }
        let mut internal = curr as *mut KnaMap_i32_i32_4_InternalNode;
        let count = (*internal).base.num_keys as usize;
        let mut i: usize = 0;
        while i <= count {
            *path.add(depth) = KnaMap_i32_i32_4_PathEntry { parent: internal, child_idx: i as u16 };
            Self::maglev_MutateValuesRec_Lambda_TreeNodeBase_ptr_PathEntry_ptr_usize_bool_Lambd_44e85(
                this,
                *(&raw mut (*internal).children as *mut *mut KnaMap_i32_i32_4_TreeNodeBase).add(i),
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

impl KnaMap_i32_i32 {
    #[inline]
    pub unsafe fn MutateValuesRec_Lambda(
        this: *mut Self,
        curr: *mut KnaMap_i32_i32_TreeNodeBase,
        path: *mut KnaMap_i32_i32_PathEntry,
        depth: usize,
        mut path_unshared: bool,
        fn_: *mut KnaMapTest_RunRandomizedDifferentialAgainstStdMap_KnaMap_i32_i32_Lambda_221,
    ) {
        if (*curr).is_leaf {
            let mut leaf = curr as *mut KnaMap_i32_i32_LeafNode;
            let mut unshared: bool = path_unshared && (*leaf).base.ref_count == 1;
            let mut i: usize = 0;
            let n = (*leaf).base.num_keys as usize;
            while i < n {
                'next: {
                    if !unshared {
                        let mut temp_val = *KnaMap_i32_i32_LeafNode::value(leaf, i);
                        KnaMapTest_RunRandomizedDifferentialAgainstStdMap_KnaMap_i32_i32_Lambda_221::call(
                            fn_,
                            *KnaMap_i32_i32_LeafNode::key(leaf, i),
                            &raw mut temp_val,
                        );
                        if Self::ValueEquals(temp_val, *KnaMap_i32_i32_LeafNode::value(leaf, i)) {
                            break 'next;
                        }
                        leaf = Self::UnsharePathToLeaf(this, path, depth, leaf);
                        unshared = true;
                        *KnaMap_i32_i32_LeafNode::value(leaf, i) = temp_val;
                        break 'next;
                    }
                    KnaMapTest_RunRandomizedDifferentialAgainstStdMap_KnaMap_i32_i32_Lambda_221::call(
                        fn_,
                        *KnaMap_i32_i32_LeafNode::key(leaf, i),
                        KnaMap_i32_i32_LeafNode::value(leaf, i),
                    );
                }
                i = i.wrapping_add(1);
            }
            return;
        }
        let mut internal = curr as *mut KnaMap_i32_i32_InternalNode;
        let count = (*internal).base.num_keys as usize;
        let mut i: usize = 0;
        while i <= count {
            *path.add(depth) = KnaMap_i32_i32_PathEntry { parent: internal, child_idx: i as u16 };
            Self::MutateValuesRec_Lambda(
                this,
                *(&raw mut (*internal).children as *mut *mut KnaMap_i32_i32_TreeNodeBase).add(i),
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

impl KnaMap_i32_i32_4 {
    #[inline]
    pub unsafe fn CollectLeaves(
        node: *mut KnaMap_i32_i32_4_TreeNodeBase,
        out: *mut base_SmallVector_LeafNode_ptr_64_b6966,
    ) {
        if (*node).is_leaf {
            base_SmallVector_LeafNode_ptr_64_b6966::push_back(out, node as *mut KnaMap_i32_i32_4_LeafNode);
            return;
        }
        let internal = node as *mut KnaMap_i32_i32_4_InternalNode;
        let mut i: usize = 0;
        let n = (*internal).base.num_keys as usize;
        while i <= n {
            Self::CollectLeaves(
                *(&raw mut (*internal).children as *mut *mut KnaMap_i32_i32_4_TreeNodeBase).add(i),
                out,
            );
            i = i.wrapping_add(1);
        }
    }
}

impl KnaMap_i32_i32 {
    #[inline]
    pub unsafe fn CollectLeaves(
        node: *mut KnaMap_i32_i32_TreeNodeBase,
        out: *mut base_SmallVector_LeafNode_ptr_64_24642,
    ) {
        if (*node).is_leaf {
            base_SmallVector_LeafNode_ptr_64_24642::push_back(out, node as *mut KnaMap_i32_i32_LeafNode);
            return;
        }
        let internal = node as *mut KnaMap_i32_i32_InternalNode;
        let mut i: usize = 0;
        let n = (*internal).base.num_keys as usize;
        while i <= n {
            Self::CollectLeaves(*(&raw mut (*internal).children as *mut *mut KnaMap_i32_i32_TreeNodeBase).add(i), out);
            i = i.wrapping_add(1);
        }
    }
}

impl KnaMap_i32_MockNodeInfo_4 {
    #[inline]
    pub unsafe fn CollectLeaves(
        node: *mut KnaMap_i32_MockNodeInfo_4_TreeNodeBase,
        out: *mut base_SmallVector_LeafNode_ptr_64_3618c,
    ) {
        if (*node).is_leaf {
            base_SmallVector_LeafNode_ptr_64_3618c::push_back(out, node as *mut KnaMap_i32_MockNodeInfo_4_LeafNode);
            return;
        }
        let internal = node as *mut KnaMap_i32_MockNodeInfo_4_InternalNode;
        let mut i: usize = 0;
        let n = (*internal).base.num_keys as usize;
        while i <= n {
            Self::CollectLeaves(
                *(&raw mut (*internal).children as *mut *mut KnaMap_i32_MockNodeInfo_4_TreeNodeBase).add(i),
                out,
            );
            i = i.wrapping_add(1);
        }
    }
}

impl KnaMap_i32_KnaMap_i32_i32_4_4 {
    #[inline]
    pub unsafe fn CollectLeaves(
        node: *mut KnaMap_i32_KnaMap_i32_i32_4_4_TreeNodeBase,
        out: *mut base_SmallVector_LeafNode_ptr_64_b2964,
    ) {
        if (*node).is_leaf {
            base_SmallVector_LeafNode_ptr_64_b2964::push_back(out, node as *mut KnaMap_i32_KnaMap_i32_i32_4_4_LeafNode);
            return;
        }
        let internal = node as *mut KnaMap_i32_KnaMap_i32_i32_4_4_InternalNode;
        let mut i: usize = 0;
        let n = (*internal).base.num_keys as usize;
        while i <= n {
            Self::CollectLeaves(
                *(&raw mut (*internal).children as *mut *mut KnaMap_i32_KnaMap_i32_i32_4_4_TreeNodeBase).add(i),
                out,
            );
            i = i.wrapping_add(1);
        }
    }
}

impl KnaMap_u32_MockAvailableExpression_4 {
    #[inline]
    pub unsafe fn CollectLeaves(
        node: *mut KnaMap_u32_MockAvailableExpression_4_TreeNodeBase,
        out: *mut base_SmallVector_LeafNode_ptr_64_e3e59,
    ) {
        if (*node).is_leaf {
            base_SmallVector_LeafNode_ptr_64_e3e59::push_back(
                out,
                node as *mut KnaMap_u32_MockAvailableExpression_4_LeafNode,
            );
            return;
        }
        let internal = node as *mut KnaMap_u32_MockAvailableExpression_4_InternalNode;
        let mut i: usize = 0;
        let n = (*internal).base.num_keys as usize;
        while i <= n {
            Self::CollectLeaves(
                *(&raw mut (*internal).children as *mut *mut KnaMap_u32_MockAvailableExpression_4_TreeNodeBase).add(i),
                out,
            );
            i = i.wrapping_add(1);
        }
    }
}

impl KnaMap_i32_i32_4 {
    #[inline]
    pub unsafe fn AppendOrCoalesceLeaf(
        this: *mut Self,
        out_leaves: *mut base_SmallVector_LeafNode_ptr_64_b6966,
        mut leaf: *mut KnaMap_i32_i32_4_LeafNode,
    ) {
        if base_SmallVector_LeafNode_ptr_64_b6966::empty(out_leaves) {
            base_SmallVector_LeafNode_ptr_64_b6966::push_back(out_leaves, leaf);
            return;
        }
        let mut prev = *base_SmallVector_LeafNode_ptr_64_b6966::back(out_leaves);
        if (*prev).base.num_keys as usize >= Self::kMinKeys && (*leaf).base.num_keys as usize >= Self::kMinKeys {
            base_SmallVector_LeafNode_ptr_64_b6966::push_back(out_leaves, leaf);
            return;
        }
        if (*prev).base.ref_count > 1 {
            prev = Self::UnshareLeaf(this, prev);
            *base_SmallVector_LeafNode_ptr_64_b6966::back(out_leaves) = prev;
        }
        let prev_count = (*prev).base.num_keys as usize;
        let leaf_count = (*leaf).base.num_keys as usize;
        let total: usize = prev_count.wrapping_add(leaf_count);
        let prev_entries = KnaMap_i32_i32_4_LeafNode::entries(prev);
        if total <= 4 {
            if (*leaf).base.ref_count == 1 {
                let leaf_entries = KnaMap_i32_i32_4_LeafNode::entries(leaf);
                for i in 0..leaf_count {
                    rt::new_at(prev_entries.add(prev_count.wrapping_add(i)), *leaf_entries.add(i));
                }
            } else {
                let leaf_entries = KnaMap_i32_i32_4_LeafNode::entries(leaf) as *const pair_i32_i32;
                for i in 0..leaf_count {
                    rt::new_at(prev_entries.add(prev_count.wrapping_add(i)), *leaf_entries.add(i));
                }
            }
            (*prev).base.num_keys = total as u16;
            Self::Release(this, leaf as *mut KnaMap_i32_i32_4_TreeNodeBase);
            return;
        }
        if (*leaf).base.ref_count > 1 {
            leaf = Self::UnshareLeaf(this, leaf);
        }
        let leaf_entries = KnaMap_i32_i32_4_LeafNode::entries(leaf);
        let target_prev: usize = total / 2;
        if prev_count < target_prev {
            let move_count: usize = target_prev.wrapping_sub(prev_count);
            for i in 0..move_count {
                rt::new_at(prev_entries.add(prev_count.wrapping_add(i)), *leaf_entries.add(i));
            }
            for i in 0..leaf_count.wrapping_sub(move_count) {
                pair_i32_i32::__Cr_op_assign_pair_i32_i32_ref_3dc85(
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
                    pair_i32_i32::__Cr_op_assign_pair_i32_i32_ref_3dc85(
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
                    pair_i32_i32::__Cr_op_assign_pair_i32_i32_ref_3dc85(
                        leaf_entries.add(i),
                        prev_entries.add(target_prev.wrapping_add(i)),
                    );
                }
            }
            (*prev).base.num_keys = target_prev as u16;
            (*leaf).base.num_keys = leaf_count.wrapping_add(move_count) as u16;
        }
        base_SmallVector_LeafNode_ptr_64_b6966::push_back(out_leaves, leaf);
    }
}

impl KnaMap_i32_i32 {
    #[inline]
    pub unsafe fn AppendOrCoalesceLeaf(
        this: *mut Self,
        out_leaves: *mut base_SmallVector_LeafNode_ptr_64_24642,
        mut leaf: *mut KnaMap_i32_i32_LeafNode,
    ) {
        if base_SmallVector_LeafNode_ptr_64_24642::empty(out_leaves) {
            base_SmallVector_LeafNode_ptr_64_24642::push_back(out_leaves, leaf);
            return;
        }
        let mut prev = *base_SmallVector_LeafNode_ptr_64_24642::back(out_leaves);
        if (*prev).base.num_keys as usize >= Self::kMinKeys && (*leaf).base.num_keys as usize >= Self::kMinKeys {
            base_SmallVector_LeafNode_ptr_64_24642::push_back(out_leaves, leaf);
            return;
        }
        if (*prev).base.ref_count > 1 {
            prev = Self::UnshareLeaf(this, prev);
            *base_SmallVector_LeafNode_ptr_64_24642::back(out_leaves) = prev;
        }
        let prev_count = (*prev).base.num_keys as usize;
        let leaf_count = (*leaf).base.num_keys as usize;
        let total: usize = prev_count.wrapping_add(leaf_count);
        let prev_entries = KnaMap_i32_i32_LeafNode::entries(prev);
        if total <= 8 {
            if (*leaf).base.ref_count == 1 {
                let leaf_entries = KnaMap_i32_i32_LeafNode::entries(leaf);
                for i in 0..leaf_count {
                    rt::new_at(prev_entries.add(prev_count.wrapping_add(i)), *leaf_entries.add(i));
                }
            } else {
                let leaf_entries = KnaMap_i32_i32_LeafNode::entries(leaf) as *const pair_i32_i32;
                for i in 0..leaf_count {
                    rt::new_at(prev_entries.add(prev_count.wrapping_add(i)), *leaf_entries.add(i));
                }
            }
            (*prev).base.num_keys = total as u16;
            Self::Release(this, leaf as *mut KnaMap_i32_i32_TreeNodeBase);
            return;
        }
        if (*leaf).base.ref_count > 1 {
            leaf = Self::UnshareLeaf(this, leaf);
        }
        let leaf_entries = KnaMap_i32_i32_LeafNode::entries(leaf);
        let target_prev: usize = total / 2;
        if prev_count < target_prev {
            let move_count: usize = target_prev.wrapping_sub(prev_count);
            for i in 0..move_count {
                rt::new_at(prev_entries.add(prev_count.wrapping_add(i)), *leaf_entries.add(i));
            }
            for i in 0..leaf_count.wrapping_sub(move_count) {
                pair_i32_i32::__Cr_op_assign_pair_i32_i32_ref_3dc85(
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
                    pair_i32_i32::__Cr_op_assign_pair_i32_i32_ref_3dc85(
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
                    pair_i32_i32::__Cr_op_assign_pair_i32_i32_ref_3dc85(
                        leaf_entries.add(i),
                        prev_entries.add(target_prev.wrapping_add(i)),
                    );
                }
            }
            (*prev).base.num_keys = target_prev as u16;
            (*leaf).base.num_keys = leaf_count.wrapping_add(move_count) as u16;
        }
        base_SmallVector_LeafNode_ptr_64_24642::push_back(out_leaves, leaf);
    }
}

impl KnaMap_i32_MockNodeInfo_4 {
    #[inline]
    pub unsafe fn AppendOrCoalesceLeaf(
        this: *mut Self,
        out_leaves: *mut base_SmallVector_LeafNode_ptr_64_3618c,
        mut leaf: *mut KnaMap_i32_MockNodeInfo_4_LeafNode,
    ) {
        if base_SmallVector_LeafNode_ptr_64_3618c::empty(out_leaves) {
            base_SmallVector_LeafNode_ptr_64_3618c::push_back(out_leaves, leaf);
            return;
        }
        let mut prev = *base_SmallVector_LeafNode_ptr_64_3618c::back(out_leaves);
        if (*prev).base.num_keys as usize >= Self::kMinKeys && (*leaf).base.num_keys as usize >= Self::kMinKeys {
            base_SmallVector_LeafNode_ptr_64_3618c::push_back(out_leaves, leaf);
            return;
        }
        if (*prev).base.ref_count > 1 {
            prev = Self::UnshareLeaf(this, prev);
            *base_SmallVector_LeafNode_ptr_64_3618c::back(out_leaves) = prev;
        }
        let prev_count = (*prev).base.num_keys as usize;
        let leaf_count = (*leaf).base.num_keys as usize;
        let total: usize = prev_count.wrapping_add(leaf_count);
        let prev_entries = KnaMap_i32_MockNodeInfo_4_LeafNode::entries(prev);
        if total <= 4 {
            if (*leaf).base.ref_count == 1 {
                let leaf_entries = KnaMap_i32_MockNodeInfo_4_LeafNode::entries(leaf);
                for i in 0..leaf_count {
                    rt::new_at(prev_entries.add(prev_count.wrapping_add(i)), *leaf_entries.add(i));
                }
            } else {
                let leaf_entries = KnaMap_i32_MockNodeInfo_4_LeafNode::entries(leaf) as *const pair_i32_MockNodeInfo;
                for i in 0..leaf_count {
                    rt::new_at(prev_entries.add(prev_count.wrapping_add(i)), *leaf_entries.add(i));
                }
            }
            (*prev).base.num_keys = total as u16;
            Self::Release(this, leaf as *mut KnaMap_i32_MockNodeInfo_4_TreeNodeBase);
            return;
        }
        if (*leaf).base.ref_count > 1 {
            leaf = Self::UnshareLeaf(this, leaf);
        }
        let leaf_entries = KnaMap_i32_MockNodeInfo_4_LeafNode::entries(leaf);
        let target_prev: usize = total / 2;
        if prev_count < target_prev {
            let move_count: usize = target_prev.wrapping_sub(prev_count);
            for i in 0..move_count {
                rt::new_at(prev_entries.add(prev_count.wrapping_add(i)), *leaf_entries.add(i));
            }
            for i in 0..leaf_count.wrapping_sub(move_count) {
                pair_i32_MockNodeInfo::op_assign(leaf_entries.add(i), leaf_entries.add(move_count.wrapping_add(i)));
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
                    pair_i32_MockNodeInfo::op_assign(leaf_entries.add(dst_idx), leaf_entries.add(src_idx));
                }
                i = i.wrapping_sub(1);
            }
            for i in 0..move_count {
                if i >= leaf_count {
                    rt::new_at(leaf_entries.add(i), *prev_entries.add(target_prev.wrapping_add(i)));
                } else {
                    pair_i32_MockNodeInfo::op_assign(
                        leaf_entries.add(i),
                        prev_entries.add(target_prev.wrapping_add(i)),
                    );
                }
            }
            (*prev).base.num_keys = target_prev as u16;
            (*leaf).base.num_keys = leaf_count.wrapping_add(move_count) as u16;
        }
        base_SmallVector_LeafNode_ptr_64_3618c::push_back(out_leaves, leaf);
    }
}

impl KnaMap_i32_KnaMap_i32_i32_4_4 {
    #[inline]
    pub unsafe fn AppendOrCoalesceLeaf(
        this: *mut Self,
        out_leaves: *mut base_SmallVector_LeafNode_ptr_64_b2964,
        mut leaf: *mut KnaMap_i32_KnaMap_i32_i32_4_4_LeafNode,
    ) {
        if base_SmallVector_LeafNode_ptr_64_b2964::empty(out_leaves) {
            base_SmallVector_LeafNode_ptr_64_b2964::push_back(out_leaves, leaf);
            return;
        }
        let mut prev = *base_SmallVector_LeafNode_ptr_64_b2964::back(out_leaves);
        if (*prev).base.num_keys as usize >= Self::kMinKeys && (*leaf).base.num_keys as usize >= Self::kMinKeys {
            base_SmallVector_LeafNode_ptr_64_b2964::push_back(out_leaves, leaf);
            return;
        }
        if (*prev).base.ref_count > 1 {
            prev = Self::UnshareLeaf(this, prev);
            *base_SmallVector_LeafNode_ptr_64_b2964::back(out_leaves) = prev;
        }
        let prev_count = (*prev).base.num_keys as usize;
        let leaf_count = (*leaf).base.num_keys as usize;
        let total: usize = prev_count.wrapping_add(leaf_count);
        let prev_entries = KnaMap_i32_KnaMap_i32_i32_4_4_LeafNode::entries(prev);
        if total <= 4 {
            if (*leaf).base.ref_count == 1 {
                let leaf_entries = KnaMap_i32_KnaMap_i32_i32_4_4_LeafNode::entries(leaf);
                for i in 0..leaf_count {
                    rt::new_at(
                        prev_entries.add(prev_count.wrapping_add(i)),
                        pair_i32_KnaMap_i32_i32_4::__Cr_new_pair_i32_KnaMap_i32_i32_4_ref_d51ce(leaf_entries.add(i)),
                    );
                }
            } else {
                let leaf_entries =
                    KnaMap_i32_KnaMap_i32_i32_4_4_LeafNode::entries(leaf) as *const pair_i32_KnaMap_i32_i32_4;
                for i in 0..leaf_count {
                    rt::new_at(
                        prev_entries.add(prev_count.wrapping_add(i)),
                        pair_i32_KnaMap_i32_i32_4::__Cr_new_pair_i32_KnaMap_i32_i32_4_ref_fcef8(leaf_entries.add(i)),
                    );
                }
            }
            (*prev).base.num_keys = total as u16;
            Self::Release(this, leaf as *mut KnaMap_i32_KnaMap_i32_i32_4_4_TreeNodeBase);
            return;
        }
        if (*leaf).base.ref_count > 1 {
            leaf = Self::UnshareLeaf(this, leaf);
        }
        let leaf_entries = KnaMap_i32_KnaMap_i32_i32_4_4_LeafNode::entries(leaf);
        let target_prev: usize = total / 2;
        if prev_count < target_prev {
            let move_count: usize = target_prev.wrapping_sub(prev_count);
            for i in 0..move_count {
                rt::new_at(
                    prev_entries.add(prev_count.wrapping_add(i)),
                    pair_i32_KnaMap_i32_i32_4::__Cr_new_pair_i32_KnaMap_i32_i32_4_ref_d51ce(leaf_entries.add(i)),
                );
            }
            for i in 0..leaf_count.wrapping_sub(move_count) {
                pair_i32_KnaMap_i32_i32_4::op_assign(leaf_entries.add(i), leaf_entries.add(move_count.wrapping_add(i)));
            }
            for i in leaf_count.wrapping_sub(move_count)..leaf_count {
                pair_i32_KnaMap_i32_i32_4::dtor(leaf_entries.add(i));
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
                        pair_i32_KnaMap_i32_i32_4::__Cr_new_pair_i32_KnaMap_i32_i32_4_ref_d51ce(
                            leaf_entries.add(src_idx),
                        ),
                    );
                } else {
                    pair_i32_KnaMap_i32_i32_4::op_assign(leaf_entries.add(dst_idx), leaf_entries.add(src_idx));
                }
                i = i.wrapping_sub(1);
            }
            for i in 0..move_count {
                if i >= leaf_count {
                    rt::new_at(
                        leaf_entries.add(i),
                        pair_i32_KnaMap_i32_i32_4::__Cr_new_pair_i32_KnaMap_i32_i32_4_ref_d51ce(
                            prev_entries.add(target_prev.wrapping_add(i)),
                        ),
                    );
                } else {
                    pair_i32_KnaMap_i32_i32_4::op_assign(
                        leaf_entries.add(i),
                        prev_entries.add(target_prev.wrapping_add(i)),
                    );
                }
                pair_i32_KnaMap_i32_i32_4::dtor(prev_entries.add(target_prev.wrapping_add(i)));
            }
            (*prev).base.num_keys = target_prev as u16;
            (*leaf).base.num_keys = leaf_count.wrapping_add(move_count) as u16;
        }
        base_SmallVector_LeafNode_ptr_64_b2964::push_back(out_leaves, leaf);
    }
}

impl KnaMap_u32_MockAvailableExpression_4 {
    #[inline]
    pub unsafe fn AppendOrCoalesceLeaf(
        this: *mut Self,
        out_leaves: *mut base_SmallVector_LeafNode_ptr_64_e3e59,
        mut leaf: *mut KnaMap_u32_MockAvailableExpression_4_LeafNode,
    ) {
        if base_SmallVector_LeafNode_ptr_64_e3e59::empty(out_leaves) {
            base_SmallVector_LeafNode_ptr_64_e3e59::push_back(out_leaves, leaf);
            return;
        }
        let mut prev = *base_SmallVector_LeafNode_ptr_64_e3e59::back(out_leaves);
        if (*prev).base.num_keys as usize >= Self::kMinKeys && (*leaf).base.num_keys as usize >= Self::kMinKeys {
            base_SmallVector_LeafNode_ptr_64_e3e59::push_back(out_leaves, leaf);
            return;
        }
        if (*prev).base.ref_count > 1 {
            prev = Self::UnshareLeaf(this, prev);
            *base_SmallVector_LeafNode_ptr_64_e3e59::back(out_leaves) = prev;
        }
        let prev_count = (*prev).base.num_keys as usize;
        let leaf_count = (*leaf).base.num_keys as usize;
        let total: usize = prev_count.wrapping_add(leaf_count);
        let prev_entries = KnaMap_u32_MockAvailableExpression_4_LeafNode::entries(prev);
        if total <= 4 {
            if (*leaf).base.ref_count == 1 {
                let leaf_entries = KnaMap_u32_MockAvailableExpression_4_LeafNode::entries(leaf);
                for i in 0..leaf_count {
                    rt::new_at(prev_entries.add(prev_count.wrapping_add(i)), *leaf_entries.add(i));
                }
            } else {
                let leaf_entries = KnaMap_u32_MockAvailableExpression_4_LeafNode::entries(leaf)
                    as *const pair_u32_MockAvailableExpression;
                for i in 0..leaf_count {
                    rt::new_at(prev_entries.add(prev_count.wrapping_add(i)), *leaf_entries.add(i));
                }
            }
            (*prev).base.num_keys = total as u16;
            Self::Release(this, leaf as *mut KnaMap_u32_MockAvailableExpression_4_TreeNodeBase);
            return;
        }
        if (*leaf).base.ref_count > 1 {
            leaf = Self::UnshareLeaf(this, leaf);
        }
        let leaf_entries = KnaMap_u32_MockAvailableExpression_4_LeafNode::entries(leaf);
        let target_prev: usize = total / 2;
        if prev_count < target_prev {
            let move_count: usize = target_prev.wrapping_sub(prev_count);
            for i in 0..move_count {
                rt::new_at(prev_entries.add(prev_count.wrapping_add(i)), *leaf_entries.add(i));
            }
            for i in 0..leaf_count.wrapping_sub(move_count) {
                pair_u32_MockAvailableExpression::op_assign(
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
                    pair_u32_MockAvailableExpression::op_assign(leaf_entries.add(dst_idx), leaf_entries.add(src_idx));
                }
                i = i.wrapping_sub(1);
            }
            for i in 0..move_count {
                if i >= leaf_count {
                    rt::new_at(leaf_entries.add(i), *prev_entries.add(target_prev.wrapping_add(i)));
                } else {
                    pair_u32_MockAvailableExpression::op_assign(
                        leaf_entries.add(i),
                        prev_entries.add(target_prev.wrapping_add(i)),
                    );
                }
            }
            (*prev).base.num_keys = target_prev as u16;
            (*leaf).base.num_keys = leaf_count.wrapping_add(move_count) as u16;
        }
        base_SmallVector_LeafNode_ptr_64_e3e59::push_back(out_leaves, leaf);
    }
}

impl KnaMap_i32_i32_4 {
    #[inline]
    pub unsafe fn BuildTreeFromLeaves(
        this: *mut Self,
        leaves: *mut base_SmallVector_LeafNode_ptr_64_b6966,
        total_size: usize,
    ) {
        if base_SmallVector_LeafNode_ptr_64_b6966::empty(leaves) {
            (*this).root_ = std::ptr::null_mut::<KnaMap_i32_i32_4_TreeNodeBase>();
            (*this).size_ = 0;
            return;
        }
        (*this).size_ = total_size as u32;
        if base_SmallVector_LeafNode_ptr_64_b6966::size(leaves) == 1 {
            (*this).root_ =
                *base_SmallVector_LeafNode_ptr_64_b6966::op_index(leaves, 0) as *mut KnaMap_i32_i32_4_TreeNodeBase;
            return;
        }
        rt::local!(current_level, base_SmallVector_TreeNodeBase_ptr_64_d8f32);
        base_SmallVector_TreeNodeBase_ptr_64_d8f32::ctor(current_level);
        let _current_level = rt::guard(current_level);
        base_SmallVector_TreeNodeBase_ptr_64_d8f32::reserve(
            current_level,
            base_SmallVector_LeafNode_ptr_64_b6966::size(leaves),
        );
        for l in rt::values(
            base_SmallVector_LeafNode_ptr_64_b6966::begin(leaves),
            base_SmallVector_LeafNode_ptr_64_b6966::end(leaves),
        ) {
            base_SmallVector_TreeNodeBase_ptr_64_d8f32::push_back(
                current_level,
                l as *mut KnaMap_i32_i32_4_TreeNodeBase,
            );
        }
        while base_SmallVector_TreeNodeBase_ptr_64_d8f32::size(current_level) > 1 {
            rt::local!(next_level, base_SmallVector_TreeNodeBase_ptr_64_d8f32);
            base_SmallVector_TreeNodeBase_ptr_64_d8f32::ctor(next_level);
            let _next_level = rt::guard(next_level);
            let m = base_SmallVector_TreeNodeBase_ptr_64_d8f32::size(current_level);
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
                (*parent).children[0] = *base_SmallVector_TreeNodeBase_ptr_64_d8f32::op_index(current_level, idx);
                for j in 1..group_size {
                    let child =
                        *base_SmallVector_TreeNodeBase_ptr_64_d8f32::op_index(current_level, idx.wrapping_add(j));
                    *(&raw mut (*parent).children as *mut *mut KnaMap_i32_i32_4_TreeNodeBase).add(j) = child;
                    Self::SetKey(parent, j.wrapping_sub(1), *Self::MinKey(child));
                }
                base_SmallVector_TreeNodeBase_ptr_64_d8f32::push_back(
                    next_level,
                    parent as *mut KnaMap_i32_i32_4_TreeNodeBase,
                );
                idx = idx.wrapping_add(group_size);
            }
            base_SmallVector_TreeNodeBase_ptr_64_d8f32::op_assign(current_level, next_level);
        }
        (*this).root_ = *base_SmallVector_TreeNodeBase_ptr_64_d8f32::op_index(current_level, 0);
    }
}

impl KnaMap_i32_i32 {
    #[inline]
    pub unsafe fn BuildTreeFromLeaves(
        this: *mut Self,
        leaves: *mut base_SmallVector_LeafNode_ptr_64_24642,
        total_size: usize,
    ) {
        if base_SmallVector_LeafNode_ptr_64_24642::empty(leaves) {
            (*this).root_ = std::ptr::null_mut::<KnaMap_i32_i32_TreeNodeBase>();
            (*this).size_ = 0;
            return;
        }
        (*this).size_ = total_size as u32;
        if base_SmallVector_LeafNode_ptr_64_24642::size(leaves) == 1 {
            (*this).root_ =
                *base_SmallVector_LeafNode_ptr_64_24642::op_index(leaves, 0) as *mut KnaMap_i32_i32_TreeNodeBase;
            return;
        }
        rt::local!(current_level, base_SmallVector_TreeNodeBase_ptr_64_eb64c);
        base_SmallVector_TreeNodeBase_ptr_64_eb64c::ctor(current_level);
        let _current_level = rt::guard(current_level);
        base_SmallVector_TreeNodeBase_ptr_64_eb64c::reserve(
            current_level,
            base_SmallVector_LeafNode_ptr_64_24642::size(leaves),
        );
        for l in rt::values(
            base_SmallVector_LeafNode_ptr_64_24642::begin(leaves),
            base_SmallVector_LeafNode_ptr_64_24642::end(leaves),
        ) {
            base_SmallVector_TreeNodeBase_ptr_64_eb64c::push_back(current_level, l as *mut KnaMap_i32_i32_TreeNodeBase);
        }
        while base_SmallVector_TreeNodeBase_ptr_64_eb64c::size(current_level) > 1 {
            rt::local!(next_level, base_SmallVector_TreeNodeBase_ptr_64_eb64c);
            base_SmallVector_TreeNodeBase_ptr_64_eb64c::ctor(next_level);
            let _next_level = rt::guard(next_level);
            let m = base_SmallVector_TreeNodeBase_ptr_64_eb64c::size(current_level);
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
                (*parent).children[0] = *base_SmallVector_TreeNodeBase_ptr_64_eb64c::op_index(current_level, idx);
                for j in 1..group_size {
                    let child =
                        *base_SmallVector_TreeNodeBase_ptr_64_eb64c::op_index(current_level, idx.wrapping_add(j));
                    *(&raw mut (*parent).children as *mut *mut KnaMap_i32_i32_TreeNodeBase).add(j) = child;
                    Self::SetKey(parent, j.wrapping_sub(1), *Self::MinKey(child));
                }
                base_SmallVector_TreeNodeBase_ptr_64_eb64c::push_back(
                    next_level,
                    parent as *mut KnaMap_i32_i32_TreeNodeBase,
                );
                idx = idx.wrapping_add(group_size);
            }
            base_SmallVector_TreeNodeBase_ptr_64_eb64c::op_assign(current_level, next_level);
        }
        (*this).root_ = *base_SmallVector_TreeNodeBase_ptr_64_eb64c::op_index(current_level, 0);
    }
}

impl KnaMap_i32_MockNodeInfo_4 {
    #[inline]
    pub unsafe fn BuildTreeFromLeaves(
        this: *mut Self,
        leaves: *mut base_SmallVector_LeafNode_ptr_64_3618c,
        total_size: usize,
    ) {
        if base_SmallVector_LeafNode_ptr_64_3618c::empty(leaves) {
            (*this).root_ = std::ptr::null_mut::<KnaMap_i32_MockNodeInfo_4_TreeNodeBase>();
            (*this).size_ = 0;
            return;
        }
        (*this).size_ = total_size as u32;
        if base_SmallVector_LeafNode_ptr_64_3618c::size(leaves) == 1 {
            (*this).root_ = *base_SmallVector_LeafNode_ptr_64_3618c::op_index(leaves, 0)
                as *mut KnaMap_i32_MockNodeInfo_4_TreeNodeBase;
            return;
        }
        rt::local!(current_level, base_SmallVector_TreeNodeBase_ptr_64_05fec);
        base_SmallVector_TreeNodeBase_ptr_64_05fec::ctor(current_level);
        let _current_level = rt::guard(current_level);
        base_SmallVector_TreeNodeBase_ptr_64_05fec::reserve(
            current_level,
            base_SmallVector_LeafNode_ptr_64_3618c::size(leaves),
        );
        for l in rt::values(
            base_SmallVector_LeafNode_ptr_64_3618c::begin(leaves),
            base_SmallVector_LeafNode_ptr_64_3618c::end(leaves),
        ) {
            base_SmallVector_TreeNodeBase_ptr_64_05fec::push_back(
                current_level,
                l as *mut KnaMap_i32_MockNodeInfo_4_TreeNodeBase,
            );
        }
        while base_SmallVector_TreeNodeBase_ptr_64_05fec::size(current_level) > 1 {
            rt::local!(next_level, base_SmallVector_TreeNodeBase_ptr_64_05fec);
            base_SmallVector_TreeNodeBase_ptr_64_05fec::ctor(next_level);
            let _next_level = rt::guard(next_level);
            let m = base_SmallVector_TreeNodeBase_ptr_64_05fec::size(current_level);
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
                (*parent).children[0] = *base_SmallVector_TreeNodeBase_ptr_64_05fec::op_index(current_level, idx);
                for j in 1..group_size {
                    let child =
                        *base_SmallVector_TreeNodeBase_ptr_64_05fec::op_index(current_level, idx.wrapping_add(j));
                    *(&raw mut (*parent).children as *mut *mut KnaMap_i32_MockNodeInfo_4_TreeNodeBase).add(j) = child;
                    Self::SetKey(parent, j.wrapping_sub(1), *Self::MinKey(child));
                }
                base_SmallVector_TreeNodeBase_ptr_64_05fec::push_back(
                    next_level,
                    parent as *mut KnaMap_i32_MockNodeInfo_4_TreeNodeBase,
                );
                idx = idx.wrapping_add(group_size);
            }
            base_SmallVector_TreeNodeBase_ptr_64_05fec::op_assign(current_level, next_level);
        }
        (*this).root_ = *base_SmallVector_TreeNodeBase_ptr_64_05fec::op_index(current_level, 0);
    }
}

impl KnaMap_i32_KnaMap_i32_i32_4_4 {
    #[inline]
    pub unsafe fn BuildTreeFromLeaves(
        this: *mut Self,
        leaves: *mut base_SmallVector_LeafNode_ptr_64_b2964,
        total_size: usize,
    ) {
        if base_SmallVector_LeafNode_ptr_64_b2964::empty(leaves) {
            (*this).root_ = std::ptr::null_mut::<KnaMap_i32_KnaMap_i32_i32_4_4_TreeNodeBase>();
            (*this).size_ = 0;
            return;
        }
        (*this).size_ = total_size as u32;
        if base_SmallVector_LeafNode_ptr_64_b2964::size(leaves) == 1 {
            (*this).root_ = *base_SmallVector_LeafNode_ptr_64_b2964::op_index(leaves, 0)
                as *mut KnaMap_i32_KnaMap_i32_i32_4_4_TreeNodeBase;
            return;
        }
        rt::local!(current_level, base_SmallVector_TreeNodeBase_ptr_64_2ee1f);
        base_SmallVector_TreeNodeBase_ptr_64_2ee1f::ctor(current_level);
        let _current_level = rt::guard(current_level);
        base_SmallVector_TreeNodeBase_ptr_64_2ee1f::reserve(
            current_level,
            base_SmallVector_LeafNode_ptr_64_b2964::size(leaves),
        );
        for l in rt::values(
            base_SmallVector_LeafNode_ptr_64_b2964::begin(leaves),
            base_SmallVector_LeafNode_ptr_64_b2964::end(leaves),
        ) {
            base_SmallVector_TreeNodeBase_ptr_64_2ee1f::push_back(
                current_level,
                l as *mut KnaMap_i32_KnaMap_i32_i32_4_4_TreeNodeBase,
            );
        }
        while base_SmallVector_TreeNodeBase_ptr_64_2ee1f::size(current_level) > 1 {
            rt::local!(next_level, base_SmallVector_TreeNodeBase_ptr_64_2ee1f);
            base_SmallVector_TreeNodeBase_ptr_64_2ee1f::ctor(next_level);
            let _next_level = rt::guard(next_level);
            let m = base_SmallVector_TreeNodeBase_ptr_64_2ee1f::size(current_level);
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
                (*parent).children[0] = *base_SmallVector_TreeNodeBase_ptr_64_2ee1f::op_index(current_level, idx);
                for j in 1..group_size {
                    let child =
                        *base_SmallVector_TreeNodeBase_ptr_64_2ee1f::op_index(current_level, idx.wrapping_add(j));
                    *(&raw mut (*parent).children as *mut *mut KnaMap_i32_KnaMap_i32_i32_4_4_TreeNodeBase).add(j) =
                        child;
                    Self::SetKey(parent, j.wrapping_sub(1), *Self::MinKey(child));
                }
                base_SmallVector_TreeNodeBase_ptr_64_2ee1f::push_back(
                    next_level,
                    parent as *mut KnaMap_i32_KnaMap_i32_i32_4_4_TreeNodeBase,
                );
                idx = idx.wrapping_add(group_size);
            }
            base_SmallVector_TreeNodeBase_ptr_64_2ee1f::op_assign(current_level, next_level);
        }
        (*this).root_ = *base_SmallVector_TreeNodeBase_ptr_64_2ee1f::op_index(current_level, 0);
    }
}

impl KnaMap_u32_MockAvailableExpression_4 {
    #[inline]
    pub unsafe fn BuildTreeFromLeaves(
        this: *mut Self,
        leaves: *mut base_SmallVector_LeafNode_ptr_64_e3e59,
        total_size: usize,
    ) {
        if base_SmallVector_LeafNode_ptr_64_e3e59::empty(leaves) {
            (*this).root_ = std::ptr::null_mut::<KnaMap_u32_MockAvailableExpression_4_TreeNodeBase>();
            (*this).size_ = 0;
            return;
        }
        (*this).size_ = total_size as u32;
        if base_SmallVector_LeafNode_ptr_64_e3e59::size(leaves) == 1 {
            (*this).root_ = *base_SmallVector_LeafNode_ptr_64_e3e59::op_index(leaves, 0)
                as *mut KnaMap_u32_MockAvailableExpression_4_TreeNodeBase;
            return;
        }
        rt::local!(current_level, base_SmallVector_TreeNodeBase_ptr_64_f4281);
        base_SmallVector_TreeNodeBase_ptr_64_f4281::ctor(current_level);
        let _current_level = rt::guard(current_level);
        base_SmallVector_TreeNodeBase_ptr_64_f4281::reserve(
            current_level,
            base_SmallVector_LeafNode_ptr_64_e3e59::size(leaves),
        );
        for l in rt::values(
            base_SmallVector_LeafNode_ptr_64_e3e59::begin(leaves),
            base_SmallVector_LeafNode_ptr_64_e3e59::end(leaves),
        ) {
            base_SmallVector_TreeNodeBase_ptr_64_f4281::push_back(
                current_level,
                l as *mut KnaMap_u32_MockAvailableExpression_4_TreeNodeBase,
            );
        }
        while base_SmallVector_TreeNodeBase_ptr_64_f4281::size(current_level) > 1 {
            rt::local!(next_level, base_SmallVector_TreeNodeBase_ptr_64_f4281);
            base_SmallVector_TreeNodeBase_ptr_64_f4281::ctor(next_level);
            let _next_level = rt::guard(next_level);
            let m = base_SmallVector_TreeNodeBase_ptr_64_f4281::size(current_level);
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
                (*parent).children[0] = *base_SmallVector_TreeNodeBase_ptr_64_f4281::op_index(current_level, idx);
                for j in 1..group_size {
                    let child =
                        *base_SmallVector_TreeNodeBase_ptr_64_f4281::op_index(current_level, idx.wrapping_add(j));
                    *(&raw mut (*parent).children as *mut *mut KnaMap_u32_MockAvailableExpression_4_TreeNodeBase)
                        .add(j) = child;
                    Self::SetKey(parent, j.wrapping_sub(1), *Self::MinKey(child));
                }
                base_SmallVector_TreeNodeBase_ptr_64_f4281::push_back(
                    next_level,
                    parent as *mut KnaMap_u32_MockAvailableExpression_4_TreeNodeBase,
                );
                idx = idx.wrapping_add(group_size);
            }
            base_SmallVector_TreeNodeBase_ptr_64_f4281::op_assign(current_level, next_level);
        }
        (*this).root_ = *base_SmallVector_TreeNodeBase_ptr_64_f4281::op_index(current_level, 0);
    }
}
