// Copyright 2026 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/maglev/maglev-kna-map.h

use crate::lib::__functional::operations::__Cr_equal_to_7c429;
use crate::lib::__new::launder::launder;
use crate::lib::__utility::pair::{
    __Cr_get_T_604_94f2d, __Cr_get_T_604_b0417, __Cr_get_T_610_04e97, __Cr_get_T_610_8d36b,
    __Cr_pair_iterator_bool_c36cb, pair, pair_2f46, pair_666a, pair_pair_i32_MockNodeInfo_ptr_bool,
    pair_pair_i32_i32_ptr_bool,
};
use crate::lib::__utility::piecewise_construct::piecewise_construct;
use crate::lib::tuple::{__Cr_forward_as_tuple_T_1154_3845f, __Cr_forward_as_tuple_T_1154_70407, forward_as_tuple};
use crate::src::base::logging::{CmpLTImpl_usize_usize, V8_Fatal};
use crate::src::base::small_vector::{
    base_SmallVector_LeafNode_ptr_64_24642, base_SmallVector_LeafNode_ptr_64_3618c,
    base_SmallVector_LeafNode_ptr_64_b2964, base_SmallVector_LeafNode_ptr_64_b6966,
    base_SmallVector_LeafNode_ptr_64_e3e59, base_kInlineSize_092cb,
};
use crate::src::flags::flags::v8_flags;
use crate::src::maglev::maglev_kna_map::{
    DefaultMergeFunc, KnaMap_TreeNodeBase, KnaMap_erase_Lambda, KnaMap_i32_KnaMap_i32_i32_4_4,
    KnaMap_i32_KnaMap_i32_i32_4_4_DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_Lambda_551,
    KnaMap_i32_KnaMap_i32_i32_4_4_DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_Lambda_567,
    KnaMap_i32_KnaMap_i32_i32_4_4_DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_Lambda_638,
    KnaMap_i32_KnaMap_i32_i32_4_4_DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_Lambda_662,
    KnaMap_i32_KnaMap_i32_i32_4_4_DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_Lambda_694,
    KnaMap_i32_KnaMap_i32_i32_4_4_LeafNode, KnaMap_i32_KnaMap_i32_i32_4_4_PathEntry,
    KnaMap_i32_KnaMap_i32_i32_4_4_TreeNodeBase, KnaMap_i32_KnaMap_i32_i32_4_4_const_iterator,
    KnaMap_i32_KnaMap_i32_i32_4_4_iterator, KnaMap_i32_MockNodeInfo_4_LeafNode, KnaMap_i32_MockNodeInfo_4_PathEntry,
    KnaMap_i32_MockNodeInfo_4_TreeNodeBase, KnaMap_i32_MockNodeInfo_4_const_iterator, KnaMap_i32_i32, KnaMap_i32_i32_4,
    KnaMap_i32_i32_4_DestructivelyMergeWith_DefaultMergeFunc_0d9b_Lambda_551,
    KnaMap_i32_i32_4_DestructivelyMergeWith_DefaultMergeFunc_0d9b_Lambda_567,
    KnaMap_i32_i32_4_DestructivelyMergeWith_DefaultMergeFunc_0d9b_Lambda_638,
    KnaMap_i32_i32_4_DestructivelyMergeWith_DefaultMergeFunc_0d9b_Lambda_662,
    KnaMap_i32_i32_4_DestructivelyMergeWith_DefaultMergeFunc_0d9b_Lambda_694,
    KnaMap_i32_i32_4_DestructivelyMergeWith_Lambda_Lambda_Lambda_537,
    KnaMap_i32_i32_4_DestructivelyMergeWith_Lambda_Lambda_Lambda_551,
    KnaMap_i32_i32_4_DestructivelyMergeWith_Lambda_Lambda_Lambda_567,
    KnaMap_i32_i32_4_DestructivelyMergeWith_Lambda_Lambda_Lambda_638,
    KnaMap_i32_i32_4_DestructivelyMergeWith_Lambda_Lambda_Lambda_662,
    KnaMap_i32_i32_4_DestructivelyMergeWith_Lambda_Lambda_Lambda_694,
    KnaMap_i32_i32_4_DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_Lambda_551,
    KnaMap_i32_i32_4_DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_Lambda_567,
    KnaMap_i32_i32_4_DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_Lambda_638,
    KnaMap_i32_i32_4_DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_Lambda_662,
    KnaMap_i32_i32_4_DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_Lambda_694, KnaMap_i32_i32_4_LeafNode,
    KnaMap_i32_i32_4_PathEntry, KnaMap_i32_i32_4_Pool, KnaMap_i32_i32_4_TreeNodeBase, KnaMap_i32_i32_4_const_iterator,
    KnaMap_i32_i32_4_erase_Lambda, KnaMap_i32_i32_4_iterator,
    KnaMap_i32_i32_DestructivelyMergeWith_Lambda_Lambda_Lambda_537,
    KnaMap_i32_i32_DestructivelyMergeWith_Lambda_Lambda_Lambda_551,
    KnaMap_i32_i32_DestructivelyMergeWith_Lambda_Lambda_Lambda_567,
    KnaMap_i32_i32_DestructivelyMergeWith_Lambda_Lambda_Lambda_638,
    KnaMap_i32_i32_DestructivelyMergeWith_Lambda_Lambda_Lambda_662,
    KnaMap_i32_i32_DestructivelyMergeWith_Lambda_Lambda_Lambda_694,
    KnaMap_i32_i32_DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_Lambda_551,
    KnaMap_i32_i32_DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_Lambda_567,
    KnaMap_i32_i32_DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_Lambda_638,
    KnaMap_i32_i32_DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_Lambda_662,
    KnaMap_i32_i32_DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_Lambda_694, KnaMap_i32_i32_LeafNode,
    KnaMap_i32_i32_PathEntry, KnaMap_i32_i32_const_iterator, KnaMap_iterator,
    KnaMap_u32_MockAvailableExpression_4_LeafNode, KnaMap_u32_MockAvailableExpression_4_PathEntry,
    KnaMap_u32_MockAvailableExpression_4_TreeNodeBase, KnaMap_u32_MockAvailableExpression_4_const_iterator,
    NeverKeepLhsOnly, kMaxDepth, maglev_KnaMap_InternalNode_a30cf, maglev_KnaMap_InternalNode_aa5d7,
    maglev_KnaMap_a6f8b,
    maglev_KnaMap_i32_MockNodeInfo_4_DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_Lambda_551_5b643,
    maglev_KnaMap_i32_MockNodeInfo_4_DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_Lambda_551_7ab15,
    maglev_KnaMap_i32_MockNodeInfo_4_DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_Lambda_567_4ff5e,
    maglev_KnaMap_i32_MockNodeInfo_4_DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_Lambda_567_668fc,
    maglev_KnaMap_i32_MockNodeInfo_4_DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_Lambda_638_9abc1,
    maglev_KnaMap_i32_MockNodeInfo_4_DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_Lambda_638_9bc11,
    maglev_KnaMap_i32_MockNodeInfo_4_DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_Lambda_662_17013,
    maglev_KnaMap_i32_MockNodeInfo_4_DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_Lambda_662_3b70f,
    maglev_KnaMap_i32_MockNodeInfo_4_DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_Lambda_694_6f5e3,
    maglev_KnaMap_i32_MockNodeInfo_4_DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_Lambda_694_8b0a1,
    maglev_KnaMap_i32_i32_4_EraseIf_Lambda_Lambda_385_07b64, maglev_KnaMap_i32_i32_4_EraseIf_Lambda_Lambda_385_566ed,
    maglev_KnaMap_i32_i32_4_EraseIf_Lambda_Lambda_385_57a78, maglev_KnaMap_i32_i32_4_EraseIf_Lambda_Lambda_385_956d0,
    maglev_KnaMap_i32_i32_4_EraseIf_Lambda_Lambda_385_bc2c3, maglev_KnaMap_i32_i32_4_EraseIf_Lambda_Lambda_438_73a0b,
    maglev_KnaMap_i32_i32_4_EraseIf_Lambda_Lambda_438_7473d, maglev_KnaMap_i32_i32_4_EraseIf_Lambda_Lambda_438_76a32,
    maglev_KnaMap_i32_i32_4_EraseIf_Lambda_Lambda_438_7becc, maglev_KnaMap_i32_i32_4_EraseIf_Lambda_Lambda_438_7f943,
    maglev_KnaMap_i32_i32_4_EraseIf_Lambda_Lambda_467_0419a, maglev_KnaMap_i32_i32_4_EraseIf_Lambda_Lambda_467_add7a,
    maglev_KnaMap_i32_i32_4_EraseIf_Lambda_Lambda_467_c7f08, maglev_KnaMap_i32_i32_4_EraseIf_Lambda_Lambda_467_ca4d3,
    maglev_KnaMap_i32_i32_4_EraseIf_Lambda_Lambda_467_cc6fc, maglev_KnaMap_i32_i32_4_EraseIf_Lambda_Lambda_485_54873,
    maglev_KnaMap_i32_i32_4_EraseIf_Lambda_Lambda_485_9b7ae, maglev_KnaMap_i32_i32_4_EraseIf_Lambda_Lambda_485_9cc28,
    maglev_KnaMap_i32_i32_4_EraseIf_Lambda_Lambda_485_cbf96, maglev_KnaMap_i32_i32_4_EraseIf_Lambda_Lambda_485_e335d,
    maglev_KnaMap_i32_i32_EraseIf_Lambda_Lambda_385_9794b, maglev_KnaMap_i32_i32_EraseIf_Lambda_Lambda_385_a0feb,
    maglev_KnaMap_i32_i32_EraseIf_Lambda_Lambda_385_ea74c, maglev_KnaMap_i32_i32_EraseIf_Lambda_Lambda_438_076a1,
    maglev_KnaMap_i32_i32_EraseIf_Lambda_Lambda_438_3d6a7, maglev_KnaMap_i32_i32_EraseIf_Lambda_Lambda_438_ac2cf,
    maglev_KnaMap_i32_i32_EraseIf_Lambda_Lambda_467_2141d, maglev_KnaMap_i32_i32_EraseIf_Lambda_Lambda_467_23221,
    maglev_KnaMap_i32_i32_EraseIf_Lambda_Lambda_467_43617, maglev_KnaMap_i32_i32_EraseIf_Lambda_Lambda_485_1ff45,
    maglev_KnaMap_i32_i32_EraseIf_Lambda_Lambda_485_5006b, maglev_KnaMap_i32_i32_EraseIf_Lambda_Lambda_485_6a7a3,
    maglev_KnaMap_u32_MockAvailableExpression_4_DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_Lambda_551_722f1,
    maglev_KnaMap_u32_MockAvailableExpression_4_DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_Lambda_551_8f02b,
    maglev_KnaMap_u32_MockAvailableExpression_4_DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_Lambda_567_65a43,
    maglev_KnaMap_u32_MockAvailableExpression_4_DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_Lambda_567_ed913,
    maglev_KnaMap_u32_MockAvailableExpression_4_DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_Lambda_638_75f22,
    maglev_KnaMap_u32_MockAvailableExpression_4_DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_Lambda_638_79bd2,
    maglev_KnaMap_u32_MockAvailableExpression_4_DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_Lambda_662_50684,
    maglev_KnaMap_u32_MockAvailableExpression_4_DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_Lambda_662_7c208,
    maglev_KnaMap_u32_MockAvailableExpression_4_DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_Lambda_694_4e682,
    maglev_KnaMap_u32_MockAvailableExpression_4_DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_Lambda_694_7a864,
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
    KnaMapTest_RunRandomizedDifferentialAgainstStdMap_Lambda_207,
    KnaMapTest_RunRandomizedDifferentialAgainstStdMap_Lambda_221,
    KnaMapTest_RunRandomizedDifferentialAgainstStdMap_Lambda_230,
    KnaMapTest_RunRandomizedDifferentialAgainstStdMap_Lambda_231,
    KnaMapTest_RunRandomizedDifferentialAgainstStdMap_Lambda_245,
    KnaMapTest_RunRandomizedDifferentialAgainstStdMap_Lambda_264,
    KnaMapTest_RunRandomizedDifferentialAgainstStdMap_Lambda_268,
    KnaMapTest_RunRandomizedDifferentialAgainstStdMap_Lambda_288,
    KnaMapTest_RunRandomizedDifferentialAgainstStdMap_Lambda_289, MockAvailableExpression, MockNodeInfo,
};

impl DefaultMergeFunc {
    #[inline]
    pub unsafe fn call_i32_i32(self, p1: *const i32, lhs: i32, rhs: i32) -> bool { lhs == rhs }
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
impl rt::Destroy for KnaMap_i32_i32_4 {
    #[inline(always)]
    unsafe fn destroy(this: *mut KnaMap_i32_i32_4) { KnaMap_i32_i32_4::maglev_dtor_0c18b(this) }
}

impl rt::Destroy for KnaMap_i32_i32 {
    #[inline(always)]
    unsafe fn destroy(this: *mut KnaMap_i32_i32) { KnaMap_i32_i32::dtor(this) }
}

impl rt::Destroy for maglev_KnaMap_a6f8b<i32, MockNodeInfo> {
    #[inline(always)]
    unsafe fn destroy(this: *mut maglev_KnaMap_a6f8b<i32, MockNodeInfo>) {
        <maglev_KnaMap_a6f8b<i32, MockNodeInfo>>::maglev_dtor_0c18b(this)
    }
}

impl rt::Destroy for KnaMap_i32_KnaMap_i32_i32_4_4 {
    #[inline(always)]
    unsafe fn destroy(this: *mut KnaMap_i32_KnaMap_i32_i32_4_4) {
        KnaMap_i32_KnaMap_i32_i32_4_4::maglev_dtor_13aa1(this)
    }
}

impl rt::Destroy for maglev_KnaMap_a6f8b<u32, MockAvailableExpression> {
    #[inline(always)]
    unsafe fn destroy(this: *mut maglev_KnaMap_a6f8b<u32, MockAvailableExpression>) {
        <maglev_KnaMap_a6f8b<u32, MockAvailableExpression>>::maglev_dtor_0c18b(this)
    }
}

pub const kMinKeys: usize = 4 / 2;

pub const kMaxChildren: usize = 4 + 1;

impl KnaMap_i32_i32_4 {
    #[inline]
    pub unsafe fn new_KnaMap_i32_i32_4_ref(other: *mut Self) -> Self {
        let this =
            Self { root_: (*other).root_, pool_: (*other).pool_, size_: (*other).size_, _of: std::marker::PhantomData };
        (*other).root_ = std::ptr::null_mut::<KnaMap_i32_i32_4_TreeNodeBase>();
        (*other).size_ = 0;
        this
    }

    #[inline]
    pub unsafe fn maglev_op_assign_KnaMap_i32_i32_4_ref_94d18(this: *mut Self, other: *const Self) -> *mut Self {
        if this as *const Self != other {
            Self::AddRef((*other).root_);
            Self::maglev_Release_TreeNodeBase_ptr_0c62f(this, (*this).root_);
            (*this).root_ = (*other).root_;
            (*this).pool_ = (*other).pool_;
            (*this).size_ = (*other).size_;
        }
        this
    }

    #[inline]
    pub unsafe fn maglev_op_assign_KnaMap_i32_i32_4_ref_76c24(this: *mut Self, other: *mut Self) -> *mut Self {
        if this != other {
            Self::maglev_Release_TreeNodeBase_ptr_0c62f(this, (*this).root_);
            (*this).root_ = (*other).root_;
            (*this).pool_ = (*other).pool_;
            (*this).size_ = (*other).size_;
            (*other).root_ = std::ptr::null_mut::<KnaMap_i32_i32_4_TreeNodeBase>();
            (*other).size_ = 0;
        }
        this
    }

    #[inline]
    pub unsafe fn empty(this: *const Self) -> bool { (*this).size_ == 0 }

    #[inline]
    pub unsafe fn maglev_op_index_i32_ref_5cc83(this: *mut Self, k: *const i32) -> *mut i32 {
        &raw mut (*Self::maglev_InsertImpl_i32_ref_1098_2068f(this, k).first).second
    }

    #[inline]
    pub unsafe fn maglev_try_emplace_i32_ref_i32_ref_i32_ref_279_ad7f4(
        this: *mut Self,
        k: *const i32,
        args: *const i32,
    ) -> pair<KnaMap_i32_i32_4_iterator, bool> {
        let mut parts = Self::maglev_InsertImpl_i32_ref_i32_ref_i32_ref_1098_07b37(this, k, args);
        let ptr = __Cr_get_T_610_8d36b::<*mut pair<i32, i32>, bool>(&raw mut parts);
        let inserted = __Cr_get_T_610_04e97::<*mut pair<i32, i32>, bool>(&raw mut parts);
        pair::<KnaMap_i32_i32_4_iterator, bool>::__Cr_new_T_T_155_a811d(KnaMap_i32_i32_4_iterator::new(*ptr), *inserted)
    }

    #[inline]
    pub unsafe fn maglev_try_emplace_i32_ref_i32_ref_i32_ref_279_ec2e0(
        this: *mut Self,
        k: *const i32,
        args: *mut i32,
    ) -> pair<KnaMap_i32_i32_4_iterator, bool> {
        let mut parts = Self::maglev_InsertImpl_i32_ref_i32_ref_i32_ref_1098_bb061(this, k, args);
        let ptr = __Cr_get_T_610_8d36b::<*mut pair<i32, i32>, bool>(&raw mut parts);
        let inserted = __Cr_get_T_610_04e97::<*mut pair<i32, i32>, bool>(&raw mut parts);
        pair::<KnaMap_i32_i32_4_iterator, bool>::__Cr_new_T_T_155_a811d(KnaMap_i32_i32_4_iterator::new(*ptr), *inserted)
    }

    #[inline]
    pub unsafe fn try_emplace_i32(
        this: *mut Self,
        k: *const i32,
        args: *mut i32,
    ) -> pair<KnaMap_i32_i32_4_iterator, bool> {
        let mut parts = Self::InsertImpl_i32(this, k, args);
        let ptr = __Cr_get_T_610_8d36b::<*mut pair<i32, i32>, bool>(&raw mut parts);
        let inserted = __Cr_get_T_610_04e97::<*mut pair<i32, i32>, bool>(&raw mut parts);
        pair::<KnaMap_i32_i32_4_iterator, bool>::__Cr_new_T_T_155_a811d(KnaMap_i32_i32_4_iterator::new(*ptr), *inserted)
    }

    #[inline]
    pub unsafe fn erase(this: *mut Self, k: *const i32) -> usize {
        if (*this).root_.is_null() {
            return 0;
        }
        rt::local!(path, [KnaMap_i32_i32_4_PathEntry; kMaxDepth]);
        let mut depth: usize = 0;
        let mut curr = (*this).root_;
        while !(*curr).is_leaf {
            let internal = curr as *mut maglev_KnaMap_InternalNode_a30cf<i32, i32>;
            let idx = Self::FindChildIndex(internal, k);
            *(path as *mut KnaMap_i32_i32_4_PathEntry).add(depth) =
                KnaMap_i32_i32_4_PathEntry { parent: internal, child_idx: idx as u16, _of: std::marker::PhantomData };
            depth = depth.wrapping_add(1);
            curr = *(&raw mut (*internal).children as *mut *mut KnaMap_i32_i32_4_TreeNodeBase).add(idx);
        }
        let mut leaf = curr as *mut KnaMap_i32_i32_4_LeafNode;
        let pos = Self::LowerBound(leaf, k);
        if pos == (*leaf).base.num_keys as usize || *KnaMap_i32_i32_4_LeafNode::key(leaf, pos) != *k {
            return 0;
        }
        if depth == 0 || (*leaf).base.num_keys as usize > kMinKeys {
            if depth == 0 && (*leaf).base.num_keys == 1 {
                Self::maglev_Release_TreeNodeBase_ptr_0c62f(this, (*this).root_);
                (*this).root_ = std::ptr::null_mut::<KnaMap_i32_i32_4_TreeNodeBase>();
                (*this).size_ = 0;
                return 1;
            }
            leaf = Self::maglev_UnsharePathToLeaf_PathEntry_ptr_usize_LeafNode_ptr_bced5(
                this,
                path as *mut KnaMap_i32_i32_4_PathEntry,
                depth,
                leaf,
            );
            let entries = KnaMap_i32_i32_4_LeafNode::entries(leaf);
            let count = (*leaf).base.num_keys as usize;
            let mut i = pos;
            while i.wrapping_add(1) < count {
                pair::<i32, i32>::__Cr_op_assign_T_a1b69(entries.add(i), entries.add(i.wrapping_add(1)));
                i = i.wrapping_add(1);
            }
            (*leaf).base.num_keys = count.wrapping_sub(1) as u16;
            (*this).size_ = (*this).size_.wrapping_sub(1);
            return 1;
        }
        Self::maglev_EraseIf_Lambda_Lambda_ref_382_0c7a5(
            this,
            &mut KnaMap_i32_i32_4_erase_Lambda { k, _of: std::marker::PhantomData },
        )
    }

    /// Visits all entries in ascending key order, allowing `fn(const Key&,
    /// Value&)` to mutate `Value&` in place without changing keys or erasing
    /// entries. Unshares only leaves where `fn` actually modifies `val`.
    #[inline]
    pub unsafe fn maglev_MutateValues_Lambda_Lambda_ref_340_32c83(
        this: *mut Self,
        fn_: *mut KnaMapTest_RunRandomizedDifferentialAgainstStdMap_Lambda_221<Self>,
    ) {
        if (*this).root_.is_null() {
            return;
        }
        rt::local!(path, [KnaMap_i32_i32_4_PathEntry; kMaxDepth]);
        Self::maglev_MutateValuesRec_Lambda_TreeNodeBase_ptr_PathEntry_ptr_usize_bool_Lambd_20c3e(
            this,
            (*this).root_,
            path as *mut KnaMap_i32_i32_4_PathEntry,
            0,
            /* path_unshared= */ true,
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
        rt::local!(path, [KnaMap_i32_i32_4_PathEntry; kMaxDepth]);
        Self::maglev_MutateValuesRec_Lambda_TreeNodeBase_ptr_PathEntry_ptr_usize_bool_Lambd_44e85(
            this,
            (*this).root_,
            path as *mut KnaMap_i32_i32_4_PathEntry,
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
    pub unsafe fn RemapKeys_Lambda_ref_Lambda_ref(
        this: *mut Self,
        remap_key: *mut KnaMapTest_RunRandomizedDifferentialAgainstStdMap_Lambda_230<Self>,
        combine: *mut KnaMapTest_RunRandomizedDifferentialAgainstStdMap_Lambda_231<Self>,
    ) {
        if (*this).root_.is_null() {
            return;
        }
        let mut any_changed = false;
        let mut begin_1 = Self::begin(this);
        let end_1 = Self::end(this);
        while KnaMap_i32_i32_4_const_iterator::op_ne(&raw const begin_1, &raw const end_1) {
            let parts = KnaMap_i32_i32_4_const_iterator::op_deref(&raw const begin_1);
            let k = __Cr_get_T_604_b0417::<i32, i32>(parts);
            if KnaMapTest_RunRandomizedDifferentialAgainstStdMap_Lambda_230::<Self>::call(remap_key, *k) != *k {
                any_changed = true;
                break;
            }
            KnaMap_i32_i32_4_const_iterator::maglev_op_inc_12c3b(&raw mut begin_1);
        }
        if !any_changed {
            return;
        }
        let mut remapped = Self::new_Pool_ptr((*this).pool_);
        let _remapped = rt::guard(&raw mut remapped);
        let mut begin_2 = Self::begin(this);
        let end_2 = Self::end(this);
        while KnaMap_i32_i32_4_const_iterator::op_ne(&raw const begin_2, &raw const end_2) {
            let parts_2 = KnaMap_i32_i32_4_const_iterator::op_deref(&raw const begin_2);
            let k = __Cr_get_T_604_b0417::<i32, i32>(parts_2);
            let v = __Cr_get_T_604_94f2d::<i32, i32>(parts_2);
            let mut parts_3 = Self::maglev_try_emplace_i32_ref_i32_ref_i32_ref_279_ad7f4(
                &raw mut remapped,
                &KnaMapTest_RunRandomizedDifferentialAgainstStdMap_Lambda_230::<Self>::call(remap_key, *k),
                v,
            );
            let it = __Cr_get_T_610_8d36b::<KnaMap_i32_i32_4_iterator, bool>(&raw mut parts_3);
            let inserted = __Cr_get_T_610_04e97::<KnaMap_i32_i32_4_iterator, bool>(&raw mut parts_3);
            if !*inserted {
                KnaMapTest_RunRandomizedDifferentialAgainstStdMap_Lambda_231::<Self>::call(
                    combine,
                    &raw mut (*(*it).op_arrow()).second,
                    *v,
                );
            }
            KnaMap_i32_i32_4_const_iterator::maglev_op_inc_12c3b(&raw mut begin_2);
        }
        Self::maglev_op_assign_KnaMap_i32_i32_4_ref_76c24(this, &raw mut remapped);
    }

    /// Visits entries in ascending key order, erasing those for which
    /// `pred(const Key&, Value&)` returns true. `pred` may mutate `Value&` in
    /// place for surviving entries. Preserves shared leaves when no entry in a
    /// leaf is erased or modified.
    #[inline]
    pub unsafe fn maglev_EraseIf_Lambda_Lambda_ref_382_0c7a5(
        this: *mut Self,
        pred: *mut KnaMap_i32_i32_4_erase_Lambda,
    ) -> usize {
        if (*this).root_.is_null() {
            return 0;
        }
        let process_leaf =
            maglev_KnaMap_i32_i32_4_EraseIf_Lambda_Lambda_385_956d0 { pred, _of: std::marker::PhantomData };
        if (*(*this).root_).is_leaf {
            let mut leaf = (*this).root_ as *mut KnaMap_i32_i32_4_LeafNode;
            let old_count = (*leaf).base.num_keys as usize;
            let write_idx = maglev_KnaMap_i32_i32_4_EraseIf_Lambda_Lambda_385_956d0::maglev_call_Lambda_LeafNode_ptr_ref_bool_Lambda_ref_const_385_bd6a8(&raw const process_leaf, &raw mut leaf, (*leaf).base.ref_count == 1, &mut maglev_KnaMap_i32_i32_4_EraseIf_Lambda_Lambda_438_7becc { this_: this, _of: std::marker::PhantomData });
            let erased = old_count.wrapping_sub(write_idx);
            if erased == 0 {
                return 0;
            }
            if write_idx == 0 {
                Self::maglev_Release_TreeNodeBase_ptr_0c62f(this, (*this).root_);
                (*this).root_ = std::ptr::null_mut::<KnaMap_i32_i32_4_TreeNodeBase>();
                (*this).size_ = 0;
                return erased;
            }
            (*leaf).base.num_keys = write_idx as u16;
            (*this).size_ = (*this).size_.wrapping_sub(erased as u32);
            return erased;
        }
        rt::local!(old_leaves, base_SmallVector_LeafNode_ptr_64_b6966);
        base_SmallVector_LeafNode_ptr_64_b6966::ctor::<{ base_kInlineSize_092cb }>(old_leaves);
        let _old_leaves = rt::guard(old_leaves);
        Self::CollectLeaves((*this).root_, old_leaves);
        rt::local!(out_leaves, base_SmallVector_LeafNode_ptr_64_b6966);
        base_SmallVector_LeafNode_ptr_64_b6966::ctor::<{ base_kInlineSize_092cb }>(out_leaves);
        let _out_leaves = rt::guard(out_leaves);
        let mut tree_detached = false;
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
            _of: std::marker::PhantomData,
        };
        let old_total_size = (*this).size_ as usize;
        let mut new_total_size: usize = 0;
        while leaf_idx < base_SmallVector_LeafNode_ptr_64_b6966::size(old_leaves) {
            'next: {
                let mut leaf = *base_SmallVector_LeafNode_ptr_64_b6966::op_index(old_leaves, leaf_idx);
                let old_count = (*leaf).base.num_keys as usize;
                let write_idx = maglev_KnaMap_i32_i32_4_EraseIf_Lambda_Lambda_385_956d0::maglev_call_Lambda_LeafNode_ptr_ref_bool_Lambda_ref_const_385_9454e(&raw const process_leaf, &raw mut leaf, tree_detached && (*leaf).base.ref_count == 1, &mut maglev_KnaMap_i32_i32_4_EraseIf_Lambda_Lambda_485_9b7ae { ensure_detached: &raw mut ensure_detached, this_: this, _of: std::marker::PhantomData });
                if write_idx == 0 {
                    maglev_KnaMap_i32_i32_4_EraseIf_Lambda_Lambda_467_ca4d3::maglev_call_const_369f9(
                        &raw const ensure_detached,
                    );
                    Self::maglev_Release_TreeNodeBase_ptr_0c62f(this, leaf as *mut KnaMap_i32_i32_4_TreeNodeBase);
                    break 'next;
                }
                if write_idx < old_count {
                    (*leaf).base.num_keys = write_idx as u16;
                }
                new_total_size = new_total_size.wrapping_add(write_idx);
                if tree_detached {
                    Self::maglev_AppendOrCoalesceLeaf_SmallVector_LeafNode_ptr_64_ref_LeafNode_ptr_65e15(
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
    pub unsafe fn maglev_EraseIf_Lambda_Lambda_ref_382_5c2a6(
        this: *mut Self,
        pred: *mut KnaMap_i32_i32_4_DestructivelyMergeWith_Lambda_Lambda_Lambda_537,
    ) -> usize {
        if (*this).root_.is_null() {
            return 0;
        }
        let process_leaf =
            maglev_KnaMap_i32_i32_4_EraseIf_Lambda_Lambda_385_bc2c3 { pred, _of: std::marker::PhantomData };
        if (*(*this).root_).is_leaf {
            let mut leaf = (*this).root_ as *mut KnaMap_i32_i32_4_LeafNode;
            let old_count = (*leaf).base.num_keys as usize;
            let write_idx = maglev_KnaMap_i32_i32_4_EraseIf_Lambda_Lambda_385_bc2c3::maglev_call_Lambda_LeafNode_ptr_ref_bool_Lambda_ref_const_385_72c18(&raw const process_leaf, &raw mut leaf, (*leaf).base.ref_count == 1, &mut maglev_KnaMap_i32_i32_4_EraseIf_Lambda_Lambda_438_76a32 { this_: this, _of: std::marker::PhantomData });
            let erased = old_count.wrapping_sub(write_idx);
            if erased == 0 {
                return 0;
            }
            if write_idx == 0 {
                Self::maglev_Release_TreeNodeBase_ptr_0c62f(this, (*this).root_);
                (*this).root_ = std::ptr::null_mut::<KnaMap_i32_i32_4_TreeNodeBase>();
                (*this).size_ = 0;
                return erased;
            }
            (*leaf).base.num_keys = write_idx as u16;
            (*this).size_ = (*this).size_.wrapping_sub(erased as u32);
            return erased;
        }
        rt::local!(old_leaves, base_SmallVector_LeafNode_ptr_64_b6966);
        base_SmallVector_LeafNode_ptr_64_b6966::ctor::<{ base_kInlineSize_092cb }>(old_leaves);
        let _old_leaves = rt::guard(old_leaves);
        Self::CollectLeaves((*this).root_, old_leaves);
        rt::local!(out_leaves, base_SmallVector_LeafNode_ptr_64_b6966);
        base_SmallVector_LeafNode_ptr_64_b6966::ctor::<{ base_kInlineSize_092cb }>(out_leaves);
        let _out_leaves = rt::guard(out_leaves);
        let mut tree_detached = false;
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
            _of: std::marker::PhantomData,
        };
        let old_total_size = (*this).size_ as usize;
        let mut new_total_size: usize = 0;
        while leaf_idx < base_SmallVector_LeafNode_ptr_64_b6966::size(old_leaves) {
            'next: {
                let mut leaf = *base_SmallVector_LeafNode_ptr_64_b6966::op_index(old_leaves, leaf_idx);
                let old_count = (*leaf).base.num_keys as usize;
                let write_idx = maglev_KnaMap_i32_i32_4_EraseIf_Lambda_Lambda_385_bc2c3::maglev_call_Lambda_LeafNode_ptr_ref_bool_Lambda_ref_const_385_560af(&raw const process_leaf, &raw mut leaf, tree_detached && (*leaf).base.ref_count == 1, &mut maglev_KnaMap_i32_i32_4_EraseIf_Lambda_Lambda_485_e335d { ensure_detached: &raw mut ensure_detached, this_: this, _of: std::marker::PhantomData });
                if write_idx == 0 {
                    maglev_KnaMap_i32_i32_4_EraseIf_Lambda_Lambda_467_c7f08::maglev_call_const_369f9(
                        &raw const ensure_detached,
                    );
                    Self::maglev_Release_TreeNodeBase_ptr_0c62f(this, leaf as *mut KnaMap_i32_i32_4_TreeNodeBase);
                    break 'next;
                }
                if write_idx < old_count {
                    (*leaf).base.num_keys = write_idx as u16;
                }
                new_total_size = new_total_size.wrapping_add(write_idx);
                if tree_detached {
                    Self::maglev_AppendOrCoalesceLeaf_SmallVector_LeafNode_ptr_64_ref_LeafNode_ptr_65e15(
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
    pub unsafe fn maglev_EraseIf_Lambda_Lambda_ref_382_c7b3a(
        this: *mut Self,
        pred: *mut KnaMapTest_RunRandomizedDifferentialAgainstStdMap_Lambda_207<Self>,
    ) -> usize {
        if (*this).root_.is_null() {
            return 0;
        }
        let process_leaf =
            maglev_KnaMap_i32_i32_4_EraseIf_Lambda_Lambda_385_566ed { pred, _of: std::marker::PhantomData };
        if (*(*this).root_).is_leaf {
            let mut leaf = (*this).root_ as *mut KnaMap_i32_i32_4_LeafNode;
            let old_count = (*leaf).base.num_keys as usize;
            let write_idx = maglev_KnaMap_i32_i32_4_EraseIf_Lambda_Lambda_385_566ed::maglev_call_Lambda_LeafNode_ptr_ref_bool_Lambda_ref_const_385_ad770(&raw const process_leaf, &raw mut leaf, (*leaf).base.ref_count == 1, &mut maglev_KnaMap_i32_i32_4_EraseIf_Lambda_Lambda_438_73a0b { this_: this, _of: std::marker::PhantomData });
            let erased = old_count.wrapping_sub(write_idx);
            if erased == 0 {
                return 0;
            }
            if write_idx == 0 {
                Self::maglev_Release_TreeNodeBase_ptr_0c62f(this, (*this).root_);
                (*this).root_ = std::ptr::null_mut::<KnaMap_i32_i32_4_TreeNodeBase>();
                (*this).size_ = 0;
                return erased;
            }
            (*leaf).base.num_keys = write_idx as u16;
            (*this).size_ = (*this).size_.wrapping_sub(erased as u32);
            return erased;
        }
        rt::local!(old_leaves, base_SmallVector_LeafNode_ptr_64_b6966);
        base_SmallVector_LeafNode_ptr_64_b6966::ctor::<{ base_kInlineSize_092cb }>(old_leaves);
        let _old_leaves = rt::guard(old_leaves);
        Self::CollectLeaves((*this).root_, old_leaves);
        rt::local!(out_leaves, base_SmallVector_LeafNode_ptr_64_b6966);
        base_SmallVector_LeafNode_ptr_64_b6966::ctor::<{ base_kInlineSize_092cb }>(out_leaves);
        let _out_leaves = rt::guard(out_leaves);
        let mut tree_detached = false;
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
            _of: std::marker::PhantomData,
        };
        let old_total_size = (*this).size_ as usize;
        let mut new_total_size: usize = 0;
        while leaf_idx < base_SmallVector_LeafNode_ptr_64_b6966::size(old_leaves) {
            'next: {
                let mut leaf = *base_SmallVector_LeafNode_ptr_64_b6966::op_index(old_leaves, leaf_idx);
                let old_count = (*leaf).base.num_keys as usize;
                let write_idx = maglev_KnaMap_i32_i32_4_EraseIf_Lambda_Lambda_385_566ed::maglev_call_Lambda_LeafNode_ptr_ref_bool_Lambda_ref_const_385_ad854(&raw const process_leaf, &raw mut leaf, tree_detached && (*leaf).base.ref_count == 1, &mut maglev_KnaMap_i32_i32_4_EraseIf_Lambda_Lambda_485_54873 { ensure_detached: &raw mut ensure_detached, this_: this, _of: std::marker::PhantomData });
                if write_idx == 0 {
                    maglev_KnaMap_i32_i32_4_EraseIf_Lambda_Lambda_467_0419a::maglev_call_const_369f9(
                        &raw const ensure_detached,
                    );
                    Self::maglev_Release_TreeNodeBase_ptr_0c62f(this, leaf as *mut KnaMap_i32_i32_4_TreeNodeBase);
                    break 'next;
                }
                if write_idx < old_count {
                    (*leaf).base.num_keys = write_idx as u16;
                }
                new_total_size = new_total_size.wrapping_add(write_idx);
                if tree_detached {
                    Self::maglev_AppendOrCoalesceLeaf_SmallVector_LeafNode_ptr_64_ref_LeafNode_ptr_65e15(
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
    pub unsafe fn maglev_EraseIf_Lambda_Lambda_ref_382_5051a(
        this: *mut Self,
        pred: *mut KnaMapTest_CopyOnWriteAndPoolFreelistReuse_Test_TestBody_Lambda_347,
    ) -> usize {
        if (*this).root_.is_null() {
            return 0;
        }
        let process_leaf =
            maglev_KnaMap_i32_i32_4_EraseIf_Lambda_Lambda_385_07b64 { pred, _of: std::marker::PhantomData };
        if (*(*this).root_).is_leaf {
            let mut leaf = (*this).root_ as *mut KnaMap_i32_i32_4_LeafNode;
            let old_count = (*leaf).base.num_keys as usize;
            let write_idx = maglev_KnaMap_i32_i32_4_EraseIf_Lambda_Lambda_385_07b64::maglev_call_Lambda_LeafNode_ptr_ref_bool_Lambda_ref_const_385_3eaaf(&raw const process_leaf, &raw mut leaf, (*leaf).base.ref_count == 1, &mut maglev_KnaMap_i32_i32_4_EraseIf_Lambda_Lambda_438_7f943 { this_: this, _of: std::marker::PhantomData });
            let erased = old_count.wrapping_sub(write_idx);
            if erased == 0 {
                return 0;
            }
            if write_idx == 0 {
                Self::maglev_Release_TreeNodeBase_ptr_0c62f(this, (*this).root_);
                (*this).root_ = std::ptr::null_mut::<KnaMap_i32_i32_4_TreeNodeBase>();
                (*this).size_ = 0;
                return erased;
            }
            (*leaf).base.num_keys = write_idx as u16;
            (*this).size_ = (*this).size_.wrapping_sub(erased as u32);
            return erased;
        }
        rt::local!(old_leaves, base_SmallVector_LeafNode_ptr_64_b6966);
        base_SmallVector_LeafNode_ptr_64_b6966::ctor::<{ base_kInlineSize_092cb }>(old_leaves);
        let _old_leaves = rt::guard(old_leaves);
        Self::CollectLeaves((*this).root_, old_leaves);
        rt::local!(out_leaves, base_SmallVector_LeafNode_ptr_64_b6966);
        base_SmallVector_LeafNode_ptr_64_b6966::ctor::<{ base_kInlineSize_092cb }>(out_leaves);
        let _out_leaves = rt::guard(out_leaves);
        let mut tree_detached = false;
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
            _of: std::marker::PhantomData,
        };
        let old_total_size = (*this).size_ as usize;
        let mut new_total_size: usize = 0;
        while leaf_idx < base_SmallVector_LeafNode_ptr_64_b6966::size(old_leaves) {
            'next: {
                let mut leaf = *base_SmallVector_LeafNode_ptr_64_b6966::op_index(old_leaves, leaf_idx);
                let old_count = (*leaf).base.num_keys as usize;
                let write_idx = maglev_KnaMap_i32_i32_4_EraseIf_Lambda_Lambda_385_07b64::maglev_call_Lambda_LeafNode_ptr_ref_bool_Lambda_ref_const_385_593db(&raw const process_leaf, &raw mut leaf, tree_detached && (*leaf).base.ref_count == 1, &mut maglev_KnaMap_i32_i32_4_EraseIf_Lambda_Lambda_485_cbf96 { ensure_detached: &raw mut ensure_detached, this_: this, _of: std::marker::PhantomData });
                if write_idx == 0 {
                    maglev_KnaMap_i32_i32_4_EraseIf_Lambda_Lambda_467_add7a::maglev_call_const_369f9(
                        &raw const ensure_detached,
                    );
                    Self::maglev_Release_TreeNodeBase_ptr_0c62f(this, leaf as *mut KnaMap_i32_i32_4_TreeNodeBase);
                    break 'next;
                }
                if write_idx < old_count {
                    (*leaf).base.num_keys = write_idx as u16;
                }
                new_total_size = new_total_size.wrapping_add(write_idx);
                if tree_detached {
                    Self::maglev_AppendOrCoalesceLeaf_SmallVector_LeafNode_ptr_64_ref_LeafNode_ptr_65e15(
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
    pub unsafe fn maglev_EraseIf_Lambda_Lambda_ref_382_17b1c(
        this: *mut Self,
        pred: *mut KnaMapTest_EraseAllInSharedLeafDoesNotAllocateNewLeaf_Test_TestBody_Lambda,
    ) -> usize {
        if (*this).root_.is_null() {
            return 0;
        }
        let process_leaf =
            maglev_KnaMap_i32_i32_4_EraseIf_Lambda_Lambda_385_57a78 { pred, _of: std::marker::PhantomData };
        if (*(*this).root_).is_leaf {
            let mut leaf = (*this).root_ as *mut KnaMap_i32_i32_4_LeafNode;
            let old_count = (*leaf).base.num_keys as usize;
            let write_idx = maglev_KnaMap_i32_i32_4_EraseIf_Lambda_Lambda_385_57a78::maglev_call_Lambda_LeafNode_ptr_ref_bool_Lambda_ref_const_385_3a91c(&raw const process_leaf, &raw mut leaf, (*leaf).base.ref_count == 1, &mut maglev_KnaMap_i32_i32_4_EraseIf_Lambda_Lambda_438_7473d { this_: this, _of: std::marker::PhantomData });
            let erased = old_count.wrapping_sub(write_idx);
            if erased == 0 {
                return 0;
            }
            if write_idx == 0 {
                Self::maglev_Release_TreeNodeBase_ptr_0c62f(this, (*this).root_);
                (*this).root_ = std::ptr::null_mut::<KnaMap_i32_i32_4_TreeNodeBase>();
                (*this).size_ = 0;
                return erased;
            }
            (*leaf).base.num_keys = write_idx as u16;
            (*this).size_ = (*this).size_.wrapping_sub(erased as u32);
            return erased;
        }
        rt::local!(old_leaves, base_SmallVector_LeafNode_ptr_64_b6966);
        base_SmallVector_LeafNode_ptr_64_b6966::ctor::<{ base_kInlineSize_092cb }>(old_leaves);
        let _old_leaves = rt::guard(old_leaves);
        Self::CollectLeaves((*this).root_, old_leaves);
        rt::local!(out_leaves, base_SmallVector_LeafNode_ptr_64_b6966);
        base_SmallVector_LeafNode_ptr_64_b6966::ctor::<{ base_kInlineSize_092cb }>(out_leaves);
        let _out_leaves = rt::guard(out_leaves);
        let mut tree_detached = false;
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
            _of: std::marker::PhantomData,
        };
        let old_total_size = (*this).size_ as usize;
        let mut new_total_size: usize = 0;
        while leaf_idx < base_SmallVector_LeafNode_ptr_64_b6966::size(old_leaves) {
            'next: {
                let mut leaf = *base_SmallVector_LeafNode_ptr_64_b6966::op_index(old_leaves, leaf_idx);
                let old_count = (*leaf).base.num_keys as usize;
                let write_idx = maglev_KnaMap_i32_i32_4_EraseIf_Lambda_Lambda_385_57a78::maglev_call_Lambda_LeafNode_ptr_ref_bool_Lambda_ref_const_385_95a0a(&raw const process_leaf, &raw mut leaf, tree_detached && (*leaf).base.ref_count == 1, &mut maglev_KnaMap_i32_i32_4_EraseIf_Lambda_Lambda_485_9cc28 { ensure_detached: &raw mut ensure_detached, this_: this, _of: std::marker::PhantomData });
                if write_idx == 0 {
                    maglev_KnaMap_i32_i32_4_EraseIf_Lambda_Lambda_467_cc6fc::maglev_call_const_369f9(
                        &raw const ensure_detached,
                    );
                    Self::maglev_Release_TreeNodeBase_ptr_0c62f(this, leaf as *mut KnaMap_i32_i32_4_TreeNodeBase);
                    break 'next;
                }
                if write_idx < old_count {
                    (*leaf).base.num_keys = write_idx as u16;
                }
                new_total_size = new_total_size.wrapping_add(write_idx);
                if tree_detached {
                    Self::maglev_AppendOrCoalesceLeaf_SmallVector_LeafNode_ptr_64_ref_LeafNode_ptr_65e15(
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
    pub unsafe fn DestructivelyMergeWith_Lambda_NeverKeepLhsOnly(
        this: *mut Self,
        rhs: *const Self,
        merge: *mut KnaMapTest_RunRandomizedDifferentialAgainstStdMap_Lambda_245<Self>,
        keep_lhs_only: *mut NeverKeepLhsOnly,
    ) {
        if (*this).root_.is_null() {
            return;
        }
        if (*rhs).root_.is_null() {
            Self::maglev_clear_a8609(this);
            return;
        }
        if Self::IsSharedWith(this, rhs)
            && Self::CanSkipSharedRange::<
                KnaMap_i32_i32_4_const_iterator,
                *mut KnaMapTest_RunRandomizedDifferentialAgainstStdMap_Lambda_245<Self>,
                false,
            >(Self::begin(this), Self::end(this), merge)
        {
            return;
        }
        let mut rhs_it = Self::begin(rhs);
        let mut rhs_end = Self::end(rhs);
        let mut eval_entry = KnaMap_i32_i32_4_DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_Lambda_551 {
            merge,
            _of: std::marker::PhantomData,
        };
        let process_leaf = KnaMap_i32_i32_4_DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_Lambda_567 {
            rhs_it: &raw mut rhs_it,
            rhs_end: &raw mut rhs_end,
            eval_entry: &raw mut eval_entry,
            keep_lhs_only,
            _of: std::marker::PhantomData,
        };
        if (*(*this).root_).is_leaf {
            let mut leaf = (*this).root_ as *mut KnaMap_i32_i32_4_LeafNode;
            let old_count = (*leaf).base.num_keys as usize;
            let write_idx = KnaMap_i32_i32_4_DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_Lambda_567::maglev_call_Lambda_LeafNode_ptr_ref_bool_Lambda_ref_const_567_fe2f2(&raw const process_leaf, &raw mut leaf, (*leaf).base.ref_count == 1, &mut KnaMap_i32_i32_4_DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_Lambda_638 { this_: this, _of: std::marker::PhantomData });
            if write_idx == old_count {
                return;
            }
            if write_idx == 0 {
                Self::maglev_Release_TreeNodeBase_ptr_0c62f(this, (*this).root_);
                (*this).root_ = std::ptr::null_mut::<KnaMap_i32_i32_4_TreeNodeBase>();
                (*this).size_ = 0;
                return;
            }
            (*leaf).base.num_keys = write_idx as u16;
            (*this).size_ = write_idx as u32;
            return;
        }
        rt::local!(old_leaves, base_SmallVector_LeafNode_ptr_64_b6966);
        base_SmallVector_LeafNode_ptr_64_b6966::ctor::<{ base_kInlineSize_092cb }>(old_leaves);
        let _old_leaves = rt::guard(old_leaves);
        Self::CollectLeaves((*this).root_, old_leaves);
        rt::local!(out_leaves, base_SmallVector_LeafNode_ptr_64_b6966);
        base_SmallVector_LeafNode_ptr_64_b6966::ctor::<{ base_kInlineSize_092cb }>(out_leaves);
        let _out_leaves = rt::guard(out_leaves);
        let mut tree_detached = false;
        let mut leaf_idx: usize = 0;
        let mut ensure_detached = KnaMap_i32_i32_4_DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_Lambda_662 {
            tree_detached: &raw mut tree_detached,
            old_leaves,
            this_: this,
            out_leaves,
            leaf_idx: &raw mut leaf_idx,
            _of: std::marker::PhantomData,
        };
        let mut new_total_size: usize = 0;
        while leaf_idx < base_SmallVector_LeafNode_ptr_64_b6966::size(old_leaves) {
            'next: {
                let mut leaf = *base_SmallVector_LeafNode_ptr_64_b6966::op_index(old_leaves, leaf_idx);
                let old_count = (*leaf).base.num_keys as usize;
                let first_k = KnaMap_i32_i32_4_LeafNode::key(leaf, 0);
                while KnaMap_i32_i32_4_const_iterator::op_ne(&raw const rhs_it, &raw const rhs_end)
                    && (*KnaMap_i32_i32_4_const_iterator::op_arrow(&raw const rhs_it)).first < *first_k
                {
                    KnaMap_i32_i32_4_const_iterator::maglev_op_inc_12c3b(&raw mut rhs_it);
                }
                if KnaMap_i32_i32_4_const_iterator::op_ne(&raw const rhs_it, &raw const rhs_end)
                    && KnaMap_i32_i32_4_const_iterator::CurrentLeaf(&raw const rhs_it)
                        == leaf as *const KnaMap_i32_i32_4_LeafNode
                    && Self::CanSkipSharedRange::<
                        *mut pair<i32, i32>,
                        *mut KnaMapTest_RunRandomizedDifferentialAgainstStdMap_Lambda_245<Self>,
                        false,
                    >(
                        KnaMap_i32_i32_4_LeafNode::entries(leaf),
                        KnaMap_i32_i32_4_LeafNode::entries(leaf).add(old_count),
                        merge,
                    )
                {
                    KnaMap_i32_i32_4_const_iterator::maglev_SkipCurrentLeaf_a061f(&raw mut rhs_it);
                    new_total_size = new_total_size.wrapping_add(old_count);
                    if tree_detached {
                        Self::maglev_AppendOrCoalesceLeaf_SmallVector_LeafNode_ptr_64_ref_LeafNode_ptr_65e15(
                            this, out_leaves, leaf,
                        );
                    }
                    break 'next;
                }
                let write_idx = KnaMap_i32_i32_4_DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_Lambda_567::maglev_call_Lambda_LeafNode_ptr_ref_bool_Lambda_ref_const_567_20766(&raw const process_leaf, &raw mut leaf, tree_detached && (*leaf).base.ref_count == 1, &mut KnaMap_i32_i32_4_DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_Lambda_694 { ensure_detached: &raw mut ensure_detached, this_: this, _of: std::marker::PhantomData });
                if write_idx == 0 {
                    KnaMap_i32_i32_4_DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_Lambda_662::maglev_call_const_4c80d(
                        &raw const ensure_detached,
                    );
                    Self::maglev_Release_TreeNodeBase_ptr_0c62f(this, leaf as *mut KnaMap_i32_i32_4_TreeNodeBase);
                    break 'next;
                }
                if write_idx < old_count {
                    (*leaf).base.num_keys = write_idx as u16;
                }
                new_total_size = new_total_size.wrapping_add(write_idx);
                if tree_detached {
                    Self::maglev_AppendOrCoalesceLeaf_SmallVector_LeafNode_ptr_64_ref_LeafNode_ptr_65e15(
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
    pub unsafe fn DestructivelyMergeWith_Lambda_Lambda(
        this: *mut Self,
        rhs: *const Self,
        merge: *mut KnaMapTest_RunRandomizedDifferentialAgainstStdMap_Lambda_264<Self>,
        keep_lhs_only: *mut KnaMapTest_RunRandomizedDifferentialAgainstStdMap_Lambda_268<Self>,
    ) {
        if (*this).root_.is_null() {
            return;
        }
        if (*rhs).root_.is_null() {
            Self::maglev_EraseIf_Lambda_Lambda_ref_382_5c2a6(
                this,
                &mut KnaMap_i32_i32_4_DestructivelyMergeWith_Lambda_Lambda_Lambda_537 {
                    keep_lhs_only,
                    _of: std::marker::PhantomData,
                },
            );
            return;
        }
        if Self::IsSharedWith(this, rhs)
            && Self::CanSkipSharedRange::<
                KnaMap_i32_i32_4_const_iterator,
                *mut KnaMapTest_RunRandomizedDifferentialAgainstStdMap_Lambda_264<Self>,
                false,
            >(Self::begin(this), Self::end(this), merge)
        {
            return;
        }
        let mut rhs_it = Self::begin(rhs);
        let mut rhs_end = Self::end(rhs);
        let mut eval_entry =
            KnaMap_i32_i32_4_DestructivelyMergeWith_Lambda_Lambda_Lambda_551 { merge, _of: std::marker::PhantomData };
        let process_leaf = KnaMap_i32_i32_4_DestructivelyMergeWith_Lambda_Lambda_Lambda_567 {
            rhs_it: &raw mut rhs_it,
            rhs_end: &raw mut rhs_end,
            eval_entry: &raw mut eval_entry,
            keep_lhs_only,
            _of: std::marker::PhantomData,
        };
        if (*(*this).root_).is_leaf {
            let mut leaf = (*this).root_ as *mut KnaMap_i32_i32_4_LeafNode;
            let old_count = (*leaf).base.num_keys as usize;
            let write_idx = KnaMap_i32_i32_4_DestructivelyMergeWith_Lambda_Lambda_Lambda_567::maglev_call_Lambda_LeafNode_ptr_ref_bool_Lambda_ref_const_567_f93ee(&raw const process_leaf, &raw mut leaf, (*leaf).base.ref_count == 1, &mut KnaMap_i32_i32_4_DestructivelyMergeWith_Lambda_Lambda_Lambda_638 { this_: this, _of: std::marker::PhantomData });
            if write_idx == old_count {
                return;
            }
            if write_idx == 0 {
                Self::maglev_Release_TreeNodeBase_ptr_0c62f(this, (*this).root_);
                (*this).root_ = std::ptr::null_mut::<KnaMap_i32_i32_4_TreeNodeBase>();
                (*this).size_ = 0;
                return;
            }
            (*leaf).base.num_keys = write_idx as u16;
            (*this).size_ = write_idx as u32;
            return;
        }
        rt::local!(old_leaves, base_SmallVector_LeafNode_ptr_64_b6966);
        base_SmallVector_LeafNode_ptr_64_b6966::ctor::<{ base_kInlineSize_092cb }>(old_leaves);
        let _old_leaves = rt::guard(old_leaves);
        Self::CollectLeaves((*this).root_, old_leaves);
        rt::local!(out_leaves, base_SmallVector_LeafNode_ptr_64_b6966);
        base_SmallVector_LeafNode_ptr_64_b6966::ctor::<{ base_kInlineSize_092cb }>(out_leaves);
        let _out_leaves = rt::guard(out_leaves);
        let mut tree_detached = false;
        let mut leaf_idx: usize = 0;
        let mut ensure_detached = KnaMap_i32_i32_4_DestructivelyMergeWith_Lambda_Lambda_Lambda_662 {
            tree_detached: &raw mut tree_detached,
            old_leaves,
            this_: this,
            out_leaves,
            leaf_idx: &raw mut leaf_idx,
            _of: std::marker::PhantomData,
        };
        let mut new_total_size: usize = 0;
        while leaf_idx < base_SmallVector_LeafNode_ptr_64_b6966::size(old_leaves) {
            'next: {
                let mut leaf = *base_SmallVector_LeafNode_ptr_64_b6966::op_index(old_leaves, leaf_idx);
                let old_count = (*leaf).base.num_keys as usize;
                let first_k = KnaMap_i32_i32_4_LeafNode::key(leaf, 0);
                while KnaMap_i32_i32_4_const_iterator::op_ne(&raw const rhs_it, &raw const rhs_end)
                    && (*KnaMap_i32_i32_4_const_iterator::op_arrow(&raw const rhs_it)).first < *first_k
                {
                    KnaMap_i32_i32_4_const_iterator::maglev_op_inc_12c3b(&raw mut rhs_it);
                }
                if KnaMap_i32_i32_4_const_iterator::op_ne(&raw const rhs_it, &raw const rhs_end)
                    && KnaMap_i32_i32_4_const_iterator::CurrentLeaf(&raw const rhs_it)
                        == leaf as *const KnaMap_i32_i32_4_LeafNode
                    && Self::CanSkipSharedRange::<
                        *mut pair<i32, i32>,
                        *mut KnaMapTest_RunRandomizedDifferentialAgainstStdMap_Lambda_264<Self>,
                        false,
                    >(
                        KnaMap_i32_i32_4_LeafNode::entries(leaf),
                        KnaMap_i32_i32_4_LeafNode::entries(leaf).add(old_count),
                        merge,
                    )
                {
                    KnaMap_i32_i32_4_const_iterator::maglev_SkipCurrentLeaf_a061f(&raw mut rhs_it);
                    new_total_size = new_total_size.wrapping_add(old_count);
                    if tree_detached {
                        Self::maglev_AppendOrCoalesceLeaf_SmallVector_LeafNode_ptr_64_ref_LeafNode_ptr_65e15(
                            this, out_leaves, leaf,
                        );
                    }
                    break 'next;
                }
                let write_idx = KnaMap_i32_i32_4_DestructivelyMergeWith_Lambda_Lambda_Lambda_567::maglev_call_Lambda_LeafNode_ptr_ref_bool_Lambda_ref_const_567_d0d3b(&raw const process_leaf, &raw mut leaf, tree_detached && (*leaf).base.ref_count == 1, &mut KnaMap_i32_i32_4_DestructivelyMergeWith_Lambda_Lambda_Lambda_694 { ensure_detached: &raw mut ensure_detached, this_: this, _of: std::marker::PhantomData });
                if write_idx == 0 {
                    KnaMap_i32_i32_4_DestructivelyMergeWith_Lambda_Lambda_Lambda_662::maglev_call_const_4c80d(
                        &raw const ensure_detached,
                    );
                    Self::maglev_Release_TreeNodeBase_ptr_0c62f(this, leaf as *mut KnaMap_i32_i32_4_TreeNodeBase);
                    break 'next;
                }
                if write_idx < old_count {
                    (*leaf).base.num_keys = write_idx as u16;
                }
                new_total_size = new_total_size.wrapping_add(write_idx);
                if tree_detached {
                    Self::maglev_AppendOrCoalesceLeaf_SmallVector_LeafNode_ptr_64_ref_LeafNode_ptr_65e15(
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
            Self::maglev_clear_a8609(this);
            return;
        }
        if Self::IsSharedWith(this, rhs)
            && Self::CanSkipSharedRange::<KnaMap_i32_i32_4_const_iterator, DefaultMergeFunc, true>(
                Self::begin(this),
                Self::end(this),
                *merge,
            )
        {
            return;
        }
        let mut rhs_it = Self::begin(rhs);
        let mut rhs_end = Self::end(rhs);
        let mut eval_entry = KnaMap_i32_i32_4_DestructivelyMergeWith_DefaultMergeFunc_0d9b_Lambda_551 {
            merge,
            _of: std::marker::PhantomData,
        };
        let process_leaf = KnaMap_i32_i32_4_DestructivelyMergeWith_DefaultMergeFunc_0d9b_Lambda_567 {
            rhs_it: &raw mut rhs_it,
            rhs_end: &raw mut rhs_end,
            eval_entry: &raw mut eval_entry,
            keep_lhs_only,
            _of: std::marker::PhantomData,
        };
        if (*(*this).root_).is_leaf {
            let mut leaf = (*this).root_ as *mut KnaMap_i32_i32_4_LeafNode;
            let old_count = (*leaf).base.num_keys as usize;
            let write_idx = KnaMap_i32_i32_4_DestructivelyMergeWith_DefaultMergeFunc_0d9b_Lambda_567::maglev_call_Lambda_LeafNode_ptr_ref_bool_Lambda_ref_const_567_04477(&raw const process_leaf, &raw mut leaf, (*leaf).base.ref_count == 1, &mut KnaMap_i32_i32_4_DestructivelyMergeWith_DefaultMergeFunc_0d9b_Lambda_638 { this_: this, _of: std::marker::PhantomData });
            if write_idx == old_count {
                return;
            }
            if write_idx == 0 {
                Self::maglev_Release_TreeNodeBase_ptr_0c62f(this, (*this).root_);
                (*this).root_ = std::ptr::null_mut::<KnaMap_i32_i32_4_TreeNodeBase>();
                (*this).size_ = 0;
                return;
            }
            (*leaf).base.num_keys = write_idx as u16;
            (*this).size_ = write_idx as u32;
            return;
        }
        rt::local!(old_leaves, base_SmallVector_LeafNode_ptr_64_b6966);
        base_SmallVector_LeafNode_ptr_64_b6966::ctor::<{ base_kInlineSize_092cb }>(old_leaves);
        let _old_leaves = rt::guard(old_leaves);
        Self::CollectLeaves((*this).root_, old_leaves);
        rt::local!(out_leaves, base_SmallVector_LeafNode_ptr_64_b6966);
        base_SmallVector_LeafNode_ptr_64_b6966::ctor::<{ base_kInlineSize_092cb }>(out_leaves);
        let _out_leaves = rt::guard(out_leaves);
        let mut tree_detached = false;
        let mut leaf_idx: usize = 0;
        let mut ensure_detached = KnaMap_i32_i32_4_DestructivelyMergeWith_DefaultMergeFunc_0d9b_Lambda_662 {
            tree_detached: &raw mut tree_detached,
            old_leaves,
            this_: this,
            out_leaves,
            leaf_idx: &raw mut leaf_idx,
            _of: std::marker::PhantomData,
        };
        let mut new_total_size: usize = 0;
        while leaf_idx < base_SmallVector_LeafNode_ptr_64_b6966::size(old_leaves) {
            'next: {
                let mut leaf = *base_SmallVector_LeafNode_ptr_64_b6966::op_index(old_leaves, leaf_idx);
                let old_count = (*leaf).base.num_keys as usize;
                let first_k = KnaMap_i32_i32_4_LeafNode::key(leaf, 0);
                while KnaMap_i32_i32_4_const_iterator::op_ne(&raw const rhs_it, &raw const rhs_end)
                    && (*KnaMap_i32_i32_4_const_iterator::op_arrow(&raw const rhs_it)).first < *first_k
                {
                    KnaMap_i32_i32_4_const_iterator::maglev_op_inc_12c3b(&raw mut rhs_it);
                }
                if KnaMap_i32_i32_4_const_iterator::op_ne(&raw const rhs_it, &raw const rhs_end)
                    && KnaMap_i32_i32_4_const_iterator::CurrentLeaf(&raw const rhs_it)
                        == leaf as *const KnaMap_i32_i32_4_LeafNode
                    && Self::CanSkipSharedRange::<*mut pair<i32, i32>, DefaultMergeFunc, true>(
                        KnaMap_i32_i32_4_LeafNode::entries(leaf),
                        KnaMap_i32_i32_4_LeafNode::entries(leaf).add(old_count),
                        *merge,
                    )
                {
                    KnaMap_i32_i32_4_const_iterator::maglev_SkipCurrentLeaf_a061f(&raw mut rhs_it);
                    new_total_size = new_total_size.wrapping_add(old_count);
                    if tree_detached {
                        Self::maglev_AppendOrCoalesceLeaf_SmallVector_LeafNode_ptr_64_ref_LeafNode_ptr_65e15(
                            this, out_leaves, leaf,
                        );
                    }
                    break 'next;
                }
                let write_idx = KnaMap_i32_i32_4_DestructivelyMergeWith_DefaultMergeFunc_0d9b_Lambda_567::maglev_call_Lambda_LeafNode_ptr_ref_bool_Lambda_ref_const_567_28695(&raw const process_leaf, &raw mut leaf, tree_detached && (*leaf).base.ref_count == 1, &mut KnaMap_i32_i32_4_DestructivelyMergeWith_DefaultMergeFunc_0d9b_Lambda_694 { ensure_detached: &raw mut ensure_detached, this_: this, _of: std::marker::PhantomData });
                if write_idx == 0 {
                    KnaMap_i32_i32_4_DestructivelyMergeWith_DefaultMergeFunc_0d9b_Lambda_662::maglev_call_const_4c80d(
                        &raw const ensure_detached,
                    );
                    Self::maglev_Release_TreeNodeBase_ptr_0c62f(this, leaf as *mut KnaMap_i32_i32_4_TreeNodeBase);
                    break 'next;
                }
                if write_idx < old_count {
                    (*leaf).base.num_keys = write_idx as u16;
                }
                new_total_size = new_total_size.wrapping_add(write_idx);
                if tree_detached {
                    Self::maglev_AppendOrCoalesceLeaf_SmallVector_LeafNode_ptr_64_ref_LeafNode_ptr_65e15(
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
    pub unsafe fn Includes_Lambda_Lambda(
        this: *const Self,
        bs: *const Self,
        compare: *const KnaMapTest_RunRandomizedDifferentialAgainstStdMap_Lambda_288<Self>,
        is_empty: KnaMapTest_RunRandomizedDifferentialAgainstStdMap_Lambda_289<Self>,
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
                KnaMap_i32_i32_4_const_iterator::maglev_SkipCurrentLeaf_a061f(&raw mut a);
                KnaMap_i32_i32_4_const_iterator::maglev_SkipCurrentLeaf_a061f(&raw mut b);
                continue;
            }
            if KnaMapTest_RunRandomizedDifferentialAgainstStdMap_Lambda_289::<Self>::call(
                &raw const is_empty,
                (*KnaMap_i32_i32_4_const_iterator::op_arrow(&raw const a)).second,
            ) {
                KnaMap_i32_i32_4_const_iterator::maglev_op_inc_12c3b(&raw mut a);
                continue;
            }
            if KnaMap_i32_i32_4_const_iterator::op_eq(&raw const b, &Self::end(bs)) {
                return false;
            }
            while (*KnaMap_i32_i32_4_const_iterator::op_arrow(&raw const b)).first
                < (*KnaMap_i32_i32_4_const_iterator::op_arrow(&raw const a)).first
            {
                KnaMap_i32_i32_4_const_iterator::maglev_op_inc_12c3b(&raw mut b);
                if KnaMap_i32_i32_4_const_iterator::op_eq(&raw const b, &Self::end(bs)) {
                    return false;
                }
            }
            if (*KnaMap_i32_i32_4_const_iterator::op_arrow(&raw const a)).first
                != (*KnaMap_i32_i32_4_const_iterator::op_arrow(&raw const b)).first
            {
                return false;
            }
            if !KnaMapTest_RunRandomizedDifferentialAgainstStdMap_Lambda_288::<Self>::call(
                compare,
                (*KnaMap_i32_i32_4_const_iterator::op_arrow(&raw const a)).second,
                (*KnaMap_i32_i32_4_const_iterator::op_arrow(&raw const b)).second,
            ) {
                return false;
            }
            KnaMap_i32_i32_4_const_iterator::maglev_op_inc_12c3b(&raw mut a);
            KnaMap_i32_i32_4_const_iterator::maglev_op_inc_12c3b(&raw mut b);
        }
        true
    }

    #[inline]
    pub unsafe fn Includes_equal_to_i32_mutrtcvoid(
        this: *const Self,
        bs: *const Self,
        compare: *const __Cr_equal_to_7c429<i32>,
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
                KnaMap_i32_i32_4_const_iterator::maglev_SkipCurrentLeaf_a061f(&raw mut a);
                KnaMap_i32_i32_4_const_iterator::maglev_SkipCurrentLeaf_a061f(&raw mut b);
                continue;
            }
            if KnaMap_i32_i32_4_const_iterator::op_eq(&raw const b, &Self::end(bs)) {
                return false;
            }
            while (*KnaMap_i32_i32_4_const_iterator::op_arrow(&raw const b)).first
                < (*KnaMap_i32_i32_4_const_iterator::op_arrow(&raw const a)).first
            {
                KnaMap_i32_i32_4_const_iterator::maglev_op_inc_12c3b(&raw mut b);
                if KnaMap_i32_i32_4_const_iterator::op_eq(&raw const b, &Self::end(bs)) {
                    return false;
                }
            }
            if (*KnaMap_i32_i32_4_const_iterator::op_arrow(&raw const a)).first
                != (*KnaMap_i32_i32_4_const_iterator::op_arrow(&raw const b)).first
            {
                return false;
            }
            if !(*compare).__Cr_call_T_T_const_d51b9(
                (*KnaMap_i32_i32_4_const_iterator::op_arrow(&raw const a)).second,
                (*KnaMap_i32_i32_4_const_iterator::op_arrow(&raw const b)).second,
            ) {
                return false;
            }
            KnaMap_i32_i32_4_const_iterator::maglev_op_inc_12c3b(&raw mut a);
            KnaMap_i32_i32_4_const_iterator::maglev_op_inc_12c3b(&raw mut b);
        }
        true
    }

    // LINT.ThenChange(maglev-known-node-aspects.cc:KnaMergeSkipShared)

    /// Tests whether a tentatively mutated copy `a` (initialized from `b`) is
    /// identical to `b`, allowing `EraseIf`, `MutateValues`, and
    /// `DestructivelyMergeWith` to avoid unsharing a leaf when a callback leaves
    /// the value unchanged.
    #[inline]
    pub unsafe fn ValueEquals(a: i32, b: i32) -> bool { a == b }

    #[inline]
    pub unsafe fn maglev_InsertIntoNonFullLeaf_LeafNode_ptr_usize_i32_ref_1078_edf4e(
        leaf: *mut KnaMap_i32_i32_4_LeafNode,
        pos: usize,
        k: *const i32,
    ) -> *mut pair<i32, i32> {
        let entries = KnaMap_i32_i32_4_LeafNode::entries(leaf);
        let count = (*leaf).base.num_keys as usize;
        if pos < count {
            rt::new_at(entries.add(count), *entries.add(count.wrapping_sub(1)));
            let mut i = count.wrapping_sub(1);
            while i > pos {
                pair::<i32, i32>::__Cr_op_assign_T_a1b69(entries.add(i), entries.add(i.wrapping_sub(1)));
                i = i.wrapping_sub(1);
            }
        }
        let res = rt::new_at(
            entries.add(pos),
            pair::<i32, i32>::__Cr_new_piecewise_construct_t_T_tuple_213_38b11(
                piecewise_construct,
                __Cr_forward_as_tuple_T_1154_3845f::<*const i32>(k),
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
    ) -> *mut pair<i32, i32> {
        let entries = KnaMap_i32_i32_4_LeafNode::entries(leaf);
        let count = (*leaf).base.num_keys as usize;
        if pos < count {
            rt::new_at(entries.add(count), *entries.add(count.wrapping_sub(1)));
            let mut i = count.wrapping_sub(1);
            while i > pos {
                pair::<i32, i32>::__Cr_op_assign_T_a1b69(entries.add(i), entries.add(i.wrapping_sub(1)));
                i = i.wrapping_sub(1);
            }
        }
        let res = rt::new_at(
            entries.add(pos),
            pair::<i32, i32>::__Cr_new_piecewise_construct_t_T_T_213_e139f(
                piecewise_construct,
                __Cr_forward_as_tuple_T_1154_3845f::<*const i32>(k),
                __Cr_forward_as_tuple_T_1154_3845f::<*const i32>(args),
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
    ) -> *mut pair<i32, i32> {
        let entries = KnaMap_i32_i32_4_LeafNode::entries(leaf);
        let count = (*leaf).base.num_keys as usize;
        if pos < count {
            rt::new_at(entries.add(count), *entries.add(count.wrapping_sub(1)));
            let mut i = count.wrapping_sub(1);
            while i > pos {
                pair::<i32, i32>::__Cr_op_assign_T_a1b69(entries.add(i), entries.add(i.wrapping_sub(1)));
                i = i.wrapping_sub(1);
            }
        }
        let res = rt::new_at(
            entries.add(pos),
            pair::<i32, i32>::__Cr_new_piecewise_construct_t_T_T_213_099e1(
                piecewise_construct,
                __Cr_forward_as_tuple_T_1154_3845f::<*const i32>(k),
                __Cr_forward_as_tuple_T_1154_3845f::<*mut i32>(args),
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
    ) -> *mut pair<i32, i32> {
        let entries = KnaMap_i32_i32_4_LeafNode::entries(leaf);
        let count = (*leaf).base.num_keys as usize;
        if pos < count {
            rt::new_at(entries.add(count), *entries.add(count.wrapping_sub(1)));
            let mut i = count.wrapping_sub(1);
            while i > pos {
                pair::<i32, i32>::__Cr_op_assign_T_a1b69(entries.add(i), entries.add(i.wrapping_sub(1)));
                i = i.wrapping_sub(1);
            }
        }
        let res = rt::new_at(
            entries.add(pos),
            pair::<i32, i32>::__Cr_new_piecewise_construct_t_T_T_213_099e1(
                piecewise_construct,
                __Cr_forward_as_tuple_T_1154_3845f::<*const i32>(k),
                __Cr_forward_as_tuple_T_1154_70407::<*mut i32>(args),
            ),
        );
        (*leaf).base.num_keys = count.wrapping_add(1) as u16;
        res
    }

    #[inline]
    pub unsafe fn maglev_InsertImpl_i32_ref_1098_2068f(this: *mut Self, k: *const i32) -> pair_pair_i32_i32_ptr_bool {
        if (*this).root_.is_null() {
            let mut leaf = Self::AllocLeaf(this);
            let res = Self::maglev_InsertIntoNonFullLeaf_LeafNode_ptr_usize_i32_ref_1078_edf4e(leaf, 0, k);
            (*this).root_ = leaf as *mut KnaMap_i32_i32_4_TreeNodeBase;
            (*this).size_ = 1;
            return pair_pair_i32_i32_ptr_bool::__Cr_new_T_T_155_a811d(res, true);
        }
        rt::local!(path, [KnaMap_i32_i32_4_PathEntry; kMaxDepth]);
        let mut depth: usize = 0;
        let mut curr = (*this).root_;
        while !(*curr).is_leaf {
            let internal = curr as *mut maglev_KnaMap_InternalNode_a30cf<i32, i32>;
            let idx = Self::FindChildIndex(internal, k);
            *(path as *mut KnaMap_i32_i32_4_PathEntry).add(depth) =
                KnaMap_i32_i32_4_PathEntry { parent: internal, child_idx: idx as u16, _of: std::marker::PhantomData };
            depth = depth.wrapping_add(1);
            curr = *(&raw mut (*internal).children as *mut *mut KnaMap_i32_i32_4_TreeNodeBase).add(idx);
        }
        let mut leaf = curr as *mut KnaMap_i32_i32_4_LeafNode;
        let pos = Self::LowerBound(leaf, k);
        leaf = Self::maglev_UnsharePathToLeaf_PathEntry_ptr_usize_LeafNode_ptr_bced5(
            this,
            path as *mut KnaMap_i32_i32_4_PathEntry,
            depth,
            leaf,
        );
        if pos < (*leaf).base.num_keys as usize && *KnaMap_i32_i32_4_LeafNode::key(leaf, pos) == *k {
            return pair_pair_i32_i32_ptr_bool::__Cr_new_T_T_155_a811d(
                KnaMap_i32_i32_4_LeafNode::entries(leaf).add(pos),
                false,
            );
        }
        (*this).size_ = (*this).size_.wrapping_add(1);
        if (*leaf).base.num_keys < 4 {
            return pair_pair_i32_i32_ptr_bool::__Cr_new_T_T_155_a811d(
                Self::maglev_InsertIntoNonFullLeaf_LeafNode_ptr_usize_i32_ref_1078_edf4e(leaf, pos, k),
                true,
            );
        }
        // Split full leaf into `leaf` (left) and `right`.
        let right = Self::AllocLeaf(this);
        let left_entries = KnaMap_i32_i32_4_LeafNode::entries(leaf);
        let right_entries = KnaMap_i32_i32_4_LeafNode::entries(right);
        let inserted_ptr: *mut pair<i32, i32> = if pos <= kMinKeys {
            for i in 0..kMinKeys {
                rt::new_at(right_entries.add(i), *left_entries.add(kMinKeys.wrapping_add(i)));
            }
            (*right).base.num_keys = kMinKeys as u16;
            (*leaf).base.num_keys = kMinKeys as u16;
            Self::maglev_InsertIntoNonFullLeaf_LeafNode_ptr_usize_i32_ref_1078_edf4e(leaf, pos, k)
        } else {
            let kSplit = kMinKeys + 1;
            let kRightInitial: usize = 4 - (kMinKeys + 1);
            for i in 0..kRightInitial {
                rt::new_at(right_entries.add(i), *left_entries.add(kSplit.wrapping_add(i)));
            }
            (*leaf).base.num_keys = kSplit as u16;
            (*right).base.num_keys = kRightInitial as u16;
            Self::maglev_InsertIntoNonFullLeaf_LeafNode_ptr_usize_i32_ref_1078_edf4e(right, pos.wrapping_sub(kSplit), k)
        };
        let mut up_key = *KnaMap_i32_i32_4_LeafNode::key(right, 0);
        let mut up_child = right as *mut KnaMap_i32_i32_4_TreeNodeBase;
        let mut d = (depth as i32).wrapping_sub(1);
        while d >= 0 {
            {
                let parent = (*(path as *mut KnaMap_i32_i32_4_PathEntry).offset(d as isize)).parent;
                let idx = (*(path as *mut KnaMap_i32_i32_4_PathEntry).offset(d as isize)).child_idx as usize;
                let p_count = (*parent).base.num_keys as usize;
                if p_count < 4 {
                    let p_keys = maglev_KnaMap_InternalNode_a30cf::<i32, i32>::keys(parent);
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
                    return pair_pair_i32_i32_ptr_bool::__Cr_new_T_T_155_a811d(inserted_ptr, true);
                }
                // Split full InternalNode `parent`.
                rt::local!(tmp_keys_buf, rt::Align4<[i8; 20]>);
                let tmp_keys = launder::<*mut i32>(&raw mut (*tmp_keys_buf).0 as *mut i32);
                rt::local!(tmp_children, [*mut KnaMap_i32_i32_4_TreeNodeBase; 6]);
                let p_keys = maglev_KnaMap_InternalNode_a30cf::<i32, i32>::keys(parent) as *const i32;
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
                (*parent).base.num_keys = kMinKeys as u16;
                for i in 0..kMinKeys {
                    Self::SetKey(parent, i, *tmp_keys.add(i));
                    *(&raw mut (*parent).children as *mut *mut KnaMap_i32_i32_4_TreeNodeBase).add(i) =
                        *(tmp_children as *mut *mut KnaMap_i32_i32_4_TreeNodeBase).add(i);
                }
                (*parent).children[2] = (*tmp_children)[2];
                let right_internal = Self::AllocInternal(this);
                (*right_internal).base.num_keys = kMinKeys as u16;
                for i in 0..kMinKeys {
                    Self::SetKey(right_internal, i, *tmp_keys.add((kMinKeys + 1).wrapping_add(i)));
                    *(&raw mut (*right_internal).children as *mut *mut KnaMap_i32_i32_4_TreeNodeBase).add(i) =
                        *(tmp_children as *mut *mut KnaMap_i32_i32_4_TreeNodeBase).add((kMinKeys + 1).wrapping_add(i));
                }
                (*right_internal).children[2] = (*tmp_children)[5];
                up_key = *tmp_keys.add(kMinKeys);
                up_child = right_internal as *mut KnaMap_i32_i32_4_TreeNodeBase;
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
        (*this).root_ = new_root as *mut KnaMap_i32_i32_4_TreeNodeBase;
        pair_pair_i32_i32_ptr_bool::__Cr_new_T_T_155_a811d(inserted_ptr, true)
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
            return pair_pair_i32_i32_ptr_bool::__Cr_new_T_T_155_a811d(res, true);
        }
        rt::local!(path, [KnaMap_i32_i32_4_PathEntry; kMaxDepth]);
        let mut depth: usize = 0;
        let mut curr = (*this).root_;
        while !(*curr).is_leaf {
            let internal = curr as *mut maglev_KnaMap_InternalNode_a30cf<i32, i32>;
            let idx = Self::FindChildIndex(internal, k);
            *(path as *mut KnaMap_i32_i32_4_PathEntry).add(depth) =
                KnaMap_i32_i32_4_PathEntry { parent: internal, child_idx: idx as u16, _of: std::marker::PhantomData };
            depth = depth.wrapping_add(1);
            curr = *(&raw mut (*internal).children as *mut *mut KnaMap_i32_i32_4_TreeNodeBase).add(idx);
        }
        let mut leaf = curr as *mut KnaMap_i32_i32_4_LeafNode;
        let pos = Self::LowerBound(leaf, k);
        leaf = Self::maglev_UnsharePathToLeaf_PathEntry_ptr_usize_LeafNode_ptr_bced5(
            this,
            path as *mut KnaMap_i32_i32_4_PathEntry,
            depth,
            leaf,
        );
        if pos < (*leaf).base.num_keys as usize && *KnaMap_i32_i32_4_LeafNode::key(leaf, pos) == *k {
            return pair_pair_i32_i32_ptr_bool::__Cr_new_T_T_155_a811d(
                KnaMap_i32_i32_4_LeafNode::entries(leaf).add(pos),
                false,
            );
        }
        (*this).size_ = (*this).size_.wrapping_add(1);
        if (*leaf).base.num_keys < 4 {
            return pair_pair_i32_i32_ptr_bool::__Cr_new_T_T_155_a811d(
                Self::maglev_InsertIntoNonFullLeaf_i32_ref_LeafNode_ptr_usize_i32_ref_i32_ref_1078_903bd(
                    leaf, pos, k, args,
                ),
                true,
            );
        }
        // Split full leaf into `leaf` (left) and `right`.
        let right = Self::AllocLeaf(this);
        let left_entries = KnaMap_i32_i32_4_LeafNode::entries(leaf);
        let right_entries = KnaMap_i32_i32_4_LeafNode::entries(right);
        let inserted_ptr: *mut pair<i32, i32> = if pos <= kMinKeys {
            for i in 0..kMinKeys {
                rt::new_at(right_entries.add(i), *left_entries.add(kMinKeys.wrapping_add(i)));
            }
            (*right).base.num_keys = kMinKeys as u16;
            (*leaf).base.num_keys = kMinKeys as u16;
            Self::maglev_InsertIntoNonFullLeaf_i32_ref_LeafNode_ptr_usize_i32_ref_i32_ref_1078_903bd(leaf, pos, k, args)
        } else {
            let kSplit = kMinKeys + 1;
            let kRightInitial: usize = 4 - (kMinKeys + 1);
            for i in 0..kRightInitial {
                rt::new_at(right_entries.add(i), *left_entries.add(kSplit.wrapping_add(i)));
            }
            (*leaf).base.num_keys = kSplit as u16;
            (*right).base.num_keys = kRightInitial as u16;
            Self::maglev_InsertIntoNonFullLeaf_i32_ref_LeafNode_ptr_usize_i32_ref_i32_ref_1078_903bd(
                right,
                pos.wrapping_sub(kSplit),
                k,
                args,
            )
        };
        let mut up_key = *KnaMap_i32_i32_4_LeafNode::key(right, 0);
        let mut up_child = right as *mut KnaMap_i32_i32_4_TreeNodeBase;
        let mut d = (depth as i32).wrapping_sub(1);
        while d >= 0 {
            {
                let parent = (*(path as *mut KnaMap_i32_i32_4_PathEntry).offset(d as isize)).parent;
                let idx = (*(path as *mut KnaMap_i32_i32_4_PathEntry).offset(d as isize)).child_idx as usize;
                let p_count = (*parent).base.num_keys as usize;
                if p_count < 4 {
                    let p_keys = maglev_KnaMap_InternalNode_a30cf::<i32, i32>::keys(parent);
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
                    return pair_pair_i32_i32_ptr_bool::__Cr_new_T_T_155_a811d(inserted_ptr, true);
                }
                // Split full InternalNode `parent`.
                rt::local!(tmp_keys_buf, rt::Align4<[i8; 20]>);
                let tmp_keys = launder::<*mut i32>(&raw mut (*tmp_keys_buf).0 as *mut i32);
                rt::local!(tmp_children, [*mut KnaMap_i32_i32_4_TreeNodeBase; 6]);
                let p_keys = maglev_KnaMap_InternalNode_a30cf::<i32, i32>::keys(parent) as *const i32;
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
                (*parent).base.num_keys = kMinKeys as u16;
                for i in 0..kMinKeys {
                    Self::SetKey(parent, i, *tmp_keys.add(i));
                    *(&raw mut (*parent).children as *mut *mut KnaMap_i32_i32_4_TreeNodeBase).add(i) =
                        *(tmp_children as *mut *mut KnaMap_i32_i32_4_TreeNodeBase).add(i);
                }
                (*parent).children[2] = (*tmp_children)[2];
                let right_internal = Self::AllocInternal(this);
                (*right_internal).base.num_keys = kMinKeys as u16;
                for i in 0..kMinKeys {
                    Self::SetKey(right_internal, i, *tmp_keys.add((kMinKeys + 1).wrapping_add(i)));
                    *(&raw mut (*right_internal).children as *mut *mut KnaMap_i32_i32_4_TreeNodeBase).add(i) =
                        *(tmp_children as *mut *mut KnaMap_i32_i32_4_TreeNodeBase).add((kMinKeys + 1).wrapping_add(i));
                }
                (*right_internal).children[2] = (*tmp_children)[5];
                up_key = *tmp_keys.add(kMinKeys);
                up_child = right_internal as *mut KnaMap_i32_i32_4_TreeNodeBase;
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
        (*this).root_ = new_root as *mut KnaMap_i32_i32_4_TreeNodeBase;
        pair_pair_i32_i32_ptr_bool::__Cr_new_T_T_155_a811d(inserted_ptr, true)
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
            return pair_pair_i32_i32_ptr_bool::__Cr_new_T_T_155_a811d(res, true);
        }
        rt::local!(path, [KnaMap_i32_i32_4_PathEntry; kMaxDepth]);
        let mut depth: usize = 0;
        let mut curr = (*this).root_;
        while !(*curr).is_leaf {
            let internal = curr as *mut maglev_KnaMap_InternalNode_a30cf<i32, i32>;
            let idx = Self::FindChildIndex(internal, k);
            *(path as *mut KnaMap_i32_i32_4_PathEntry).add(depth) =
                KnaMap_i32_i32_4_PathEntry { parent: internal, child_idx: idx as u16, _of: std::marker::PhantomData };
            depth = depth.wrapping_add(1);
            curr = *(&raw mut (*internal).children as *mut *mut KnaMap_i32_i32_4_TreeNodeBase).add(idx);
        }
        let mut leaf = curr as *mut KnaMap_i32_i32_4_LeafNode;
        let pos = Self::LowerBound(leaf, k);
        leaf = Self::maglev_UnsharePathToLeaf_PathEntry_ptr_usize_LeafNode_ptr_bced5(
            this,
            path as *mut KnaMap_i32_i32_4_PathEntry,
            depth,
            leaf,
        );
        if pos < (*leaf).base.num_keys as usize && *KnaMap_i32_i32_4_LeafNode::key(leaf, pos) == *k {
            return pair_pair_i32_i32_ptr_bool::__Cr_new_T_T_155_a811d(
                KnaMap_i32_i32_4_LeafNode::entries(leaf).add(pos),
                false,
            );
        }
        (*this).size_ = (*this).size_.wrapping_add(1);
        if (*leaf).base.num_keys < 4 {
            return pair_pair_i32_i32_ptr_bool::__Cr_new_T_T_155_a811d(
                Self::maglev_InsertIntoNonFullLeaf_i32_ref_LeafNode_ptr_usize_i32_ref_i32_ref_1078_f1e3a(
                    leaf, pos, k, args,
                ),
                true,
            );
        }
        // Split full leaf into `leaf` (left) and `right`.
        let right = Self::AllocLeaf(this);
        let left_entries = KnaMap_i32_i32_4_LeafNode::entries(leaf);
        let right_entries = KnaMap_i32_i32_4_LeafNode::entries(right);
        let inserted_ptr: *mut pair<i32, i32> = if pos <= kMinKeys {
            for i in 0..kMinKeys {
                rt::new_at(right_entries.add(i), *left_entries.add(kMinKeys.wrapping_add(i)));
            }
            (*right).base.num_keys = kMinKeys as u16;
            (*leaf).base.num_keys = kMinKeys as u16;
            Self::maglev_InsertIntoNonFullLeaf_i32_ref_LeafNode_ptr_usize_i32_ref_i32_ref_1078_f1e3a(leaf, pos, k, args)
        } else {
            let kSplit = kMinKeys + 1;
            let kRightInitial: usize = 4 - (kMinKeys + 1);
            for i in 0..kRightInitial {
                rt::new_at(right_entries.add(i), *left_entries.add(kSplit.wrapping_add(i)));
            }
            (*leaf).base.num_keys = kSplit as u16;
            (*right).base.num_keys = kRightInitial as u16;
            Self::maglev_InsertIntoNonFullLeaf_i32_ref_LeafNode_ptr_usize_i32_ref_i32_ref_1078_f1e3a(
                right,
                pos.wrapping_sub(kSplit),
                k,
                args,
            )
        };
        let mut up_key = *KnaMap_i32_i32_4_LeafNode::key(right, 0);
        let mut up_child = right as *mut KnaMap_i32_i32_4_TreeNodeBase;
        let mut d = (depth as i32).wrapping_sub(1);
        while d >= 0 {
            {
                let parent = (*(path as *mut KnaMap_i32_i32_4_PathEntry).offset(d as isize)).parent;
                let idx = (*(path as *mut KnaMap_i32_i32_4_PathEntry).offset(d as isize)).child_idx as usize;
                let p_count = (*parent).base.num_keys as usize;
                if p_count < 4 {
                    let p_keys = maglev_KnaMap_InternalNode_a30cf::<i32, i32>::keys(parent);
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
                    return pair_pair_i32_i32_ptr_bool::__Cr_new_T_T_155_a811d(inserted_ptr, true);
                }
                // Split full InternalNode `parent`.
                rt::local!(tmp_keys_buf, rt::Align4<[i8; 20]>);
                let tmp_keys = launder::<*mut i32>(&raw mut (*tmp_keys_buf).0 as *mut i32);
                rt::local!(tmp_children, [*mut KnaMap_i32_i32_4_TreeNodeBase; 6]);
                let p_keys = maglev_KnaMap_InternalNode_a30cf::<i32, i32>::keys(parent) as *const i32;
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
                (*parent).base.num_keys = kMinKeys as u16;
                for i in 0..kMinKeys {
                    Self::SetKey(parent, i, *tmp_keys.add(i));
                    *(&raw mut (*parent).children as *mut *mut KnaMap_i32_i32_4_TreeNodeBase).add(i) =
                        *(tmp_children as *mut *mut KnaMap_i32_i32_4_TreeNodeBase).add(i);
                }
                (*parent).children[2] = (*tmp_children)[2];
                let right_internal = Self::AllocInternal(this);
                (*right_internal).base.num_keys = kMinKeys as u16;
                for i in 0..kMinKeys {
                    Self::SetKey(right_internal, i, *tmp_keys.add((kMinKeys + 1).wrapping_add(i)));
                    *(&raw mut (*right_internal).children as *mut *mut KnaMap_i32_i32_4_TreeNodeBase).add(i) =
                        *(tmp_children as *mut *mut KnaMap_i32_i32_4_TreeNodeBase).add((kMinKeys + 1).wrapping_add(i));
                }
                (*right_internal).children[2] = (*tmp_children)[5];
                up_key = *tmp_keys.add(kMinKeys);
                up_child = right_internal as *mut KnaMap_i32_i32_4_TreeNodeBase;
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
        (*this).root_ = new_root as *mut KnaMap_i32_i32_4_TreeNodeBase;
        pair_pair_i32_i32_ptr_bool::__Cr_new_T_T_155_a811d(inserted_ptr, true)
    }

    #[inline]
    pub unsafe fn InsertImpl_i32(this: *mut Self, k: *const i32, args: *mut i32) -> pair_pair_i32_i32_ptr_bool {
        if (*this).root_.is_null() {
            let mut leaf = Self::AllocLeaf(this);
            let res = Self::InsertIntoNonFullLeaf_i32(leaf, 0, k, args);
            (*this).root_ = leaf as *mut KnaMap_i32_i32_4_TreeNodeBase;
            (*this).size_ = 1;
            return pair_pair_i32_i32_ptr_bool::__Cr_new_T_T_155_a811d(res, true);
        }
        rt::local!(path, [KnaMap_i32_i32_4_PathEntry; kMaxDepth]);
        let mut depth: usize = 0;
        let mut curr = (*this).root_;
        while !(*curr).is_leaf {
            let internal = curr as *mut maglev_KnaMap_InternalNode_a30cf<i32, i32>;
            let idx = Self::FindChildIndex(internal, k);
            *(path as *mut KnaMap_i32_i32_4_PathEntry).add(depth) =
                KnaMap_i32_i32_4_PathEntry { parent: internal, child_idx: idx as u16, _of: std::marker::PhantomData };
            depth = depth.wrapping_add(1);
            curr = *(&raw mut (*internal).children as *mut *mut KnaMap_i32_i32_4_TreeNodeBase).add(idx);
        }
        let mut leaf = curr as *mut KnaMap_i32_i32_4_LeafNode;
        let pos = Self::LowerBound(leaf, k);
        leaf = Self::maglev_UnsharePathToLeaf_PathEntry_ptr_usize_LeafNode_ptr_bced5(
            this,
            path as *mut KnaMap_i32_i32_4_PathEntry,
            depth,
            leaf,
        );
        if pos < (*leaf).base.num_keys as usize && *KnaMap_i32_i32_4_LeafNode::key(leaf, pos) == *k {
            return pair_pair_i32_i32_ptr_bool::__Cr_new_T_T_155_a811d(
                KnaMap_i32_i32_4_LeafNode::entries(leaf).add(pos),
                false,
            );
        }
        (*this).size_ = (*this).size_.wrapping_add(1);
        if (*leaf).base.num_keys < 4 {
            return pair_pair_i32_i32_ptr_bool::__Cr_new_T_T_155_a811d(
                Self::InsertIntoNonFullLeaf_i32(leaf, pos, k, args),
                true,
            );
        }
        // Split full leaf into `leaf` (left) and `right`.
        let right = Self::AllocLeaf(this);
        let left_entries = KnaMap_i32_i32_4_LeafNode::entries(leaf);
        let right_entries = KnaMap_i32_i32_4_LeafNode::entries(right);
        let inserted_ptr: *mut pair<i32, i32> = if pos <= kMinKeys {
            for i in 0..kMinKeys {
                rt::new_at(right_entries.add(i), *left_entries.add(kMinKeys.wrapping_add(i)));
            }
            (*right).base.num_keys = kMinKeys as u16;
            (*leaf).base.num_keys = kMinKeys as u16;
            Self::InsertIntoNonFullLeaf_i32(leaf, pos, k, args)
        } else {
            let kSplit = kMinKeys + 1;
            let kRightInitial: usize = 4 - (kMinKeys + 1);
            for i in 0..kRightInitial {
                rt::new_at(right_entries.add(i), *left_entries.add(kSplit.wrapping_add(i)));
            }
            (*leaf).base.num_keys = kSplit as u16;
            (*right).base.num_keys = kRightInitial as u16;
            Self::InsertIntoNonFullLeaf_i32(right, pos.wrapping_sub(kSplit), k, args)
        };
        let mut up_key = *KnaMap_i32_i32_4_LeafNode::key(right, 0);
        let mut up_child = right as *mut KnaMap_i32_i32_4_TreeNodeBase;
        let mut d = (depth as i32).wrapping_sub(1);
        while d >= 0 {
            {
                let parent = (*(path as *mut KnaMap_i32_i32_4_PathEntry).offset(d as isize)).parent;
                let idx = (*(path as *mut KnaMap_i32_i32_4_PathEntry).offset(d as isize)).child_idx as usize;
                let p_count = (*parent).base.num_keys as usize;
                if p_count < 4 {
                    let p_keys = maglev_KnaMap_InternalNode_a30cf::<i32, i32>::keys(parent);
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
                    return pair_pair_i32_i32_ptr_bool::__Cr_new_T_T_155_a811d(inserted_ptr, true);
                }
                // Split full InternalNode `parent`.
                rt::local!(tmp_keys_buf, rt::Align4<[i8; 20]>);
                let tmp_keys = launder::<*mut i32>(&raw mut (*tmp_keys_buf).0 as *mut i32);
                rt::local!(tmp_children, [*mut KnaMap_i32_i32_4_TreeNodeBase; 6]);
                let p_keys = maglev_KnaMap_InternalNode_a30cf::<i32, i32>::keys(parent) as *const i32;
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
                (*parent).base.num_keys = kMinKeys as u16;
                for i in 0..kMinKeys {
                    Self::SetKey(parent, i, *tmp_keys.add(i));
                    *(&raw mut (*parent).children as *mut *mut KnaMap_i32_i32_4_TreeNodeBase).add(i) =
                        *(tmp_children as *mut *mut KnaMap_i32_i32_4_TreeNodeBase).add(i);
                }
                (*parent).children[2] = (*tmp_children)[2];
                let right_internal = Self::AllocInternal(this);
                (*right_internal).base.num_keys = kMinKeys as u16;
                for i in 0..kMinKeys {
                    Self::SetKey(right_internal, i, *tmp_keys.add((kMinKeys + 1).wrapping_add(i)));
                    *(&raw mut (*right_internal).children as *mut *mut KnaMap_i32_i32_4_TreeNodeBase).add(i) =
                        *(tmp_children as *mut *mut KnaMap_i32_i32_4_TreeNodeBase).add((kMinKeys + 1).wrapping_add(i));
                }
                (*right_internal).children[2] = (*tmp_children)[5];
                up_key = *tmp_keys.add(kMinKeys);
                up_child = right_internal as *mut KnaMap_i32_i32_4_TreeNodeBase;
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
        (*this).root_ = new_root as *mut KnaMap_i32_i32_4_TreeNodeBase;
        pair_pair_i32_i32_ptr_bool::__Cr_new_T_T_155_a811d(inserted_ptr, true)
    }

    #[inline]
    pub unsafe fn maglev_MutateValuesRec_Lambda_TreeNodeBase_ptr_PathEntry_ptr_usize_bool_Lambd_20c3e(
        this: *mut Self,
        curr: *mut KnaMap_i32_i32_4_TreeNodeBase,
        path: *mut KnaMap_i32_i32_4_PathEntry,
        depth: usize,
        mut path_unshared: bool,
        fn_: *mut KnaMapTest_RunRandomizedDifferentialAgainstStdMap_Lambda_221<Self>,
    ) {
        if (*curr).is_leaf {
            let mut leaf = curr as *mut KnaMap_i32_i32_4_LeafNode;
            let mut unshared = path_unshared && (*leaf).base.ref_count == 1;
            let mut i: usize = 0;
            let n = (*leaf).base.num_keys as usize;
            while i < n {
                'next: {
                    if !unshared {
                        let mut temp_val = *KnaMap_i32_i32_4_LeafNode::value(leaf, i);
                        KnaMapTest_RunRandomizedDifferentialAgainstStdMap_Lambda_221::<Self>::call(
                            fn_,
                            *KnaMap_i32_i32_4_LeafNode::key(leaf, i),
                            &raw mut temp_val,
                        );
                        if Self::ValueEquals(temp_val, *KnaMap_i32_i32_4_LeafNode::value(leaf, i)) {
                            break 'next;
                        }
                        leaf = Self::maglev_UnsharePathToLeaf_PathEntry_ptr_usize_LeafNode_ptr_bced5(
                            this, path, depth, leaf,
                        );
                        unshared = true;
                        *KnaMap_i32_i32_4_LeafNode::value(leaf, i) = temp_val;
                        break 'next;
                    }
                    KnaMapTest_RunRandomizedDifferentialAgainstStdMap_Lambda_221::<Self>::call(
                        fn_,
                        *KnaMap_i32_i32_4_LeafNode::key(leaf, i),
                        KnaMap_i32_i32_4_LeafNode::value(leaf, i),
                    );
                }
                i = i.wrapping_add(1);
            }
            return;
        }
        let mut internal = curr as *mut maglev_KnaMap_InternalNode_a30cf<i32, i32>;
        let count = (*internal).base.num_keys as usize;
        let mut i: usize = 0;
        while i <= count {
            *path.add(depth) =
                KnaMap_i32_i32_4_PathEntry { parent: internal, child_idx: i as u16, _of: std::marker::PhantomData };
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
            let mut unshared = path_unshared && (*leaf).base.ref_count == 1;
            let mut i: usize = 0;
            let n = (*leaf).base.num_keys as usize;
            while i < n {
                'next: {
                    if !unshared {
                        let temp_val = *KnaMap_i32_i32_4_LeafNode::value(leaf, i);
                        if Self::ValueEquals(temp_val, *KnaMap_i32_i32_4_LeafNode::value(leaf, i)) {
                            break 'next;
                        }
                        leaf = Self::maglev_UnsharePathToLeaf_PathEntry_ptr_usize_LeafNode_ptr_bced5(
                            this, path, depth, leaf,
                        );
                        unshared = true;
                        *KnaMap_i32_i32_4_LeafNode::value(leaf, i) = temp_val;
                    }
                }
                i = i.wrapping_add(1);
            }
            return;
        }
        let mut internal = curr as *mut maglev_KnaMap_InternalNode_a30cf<i32, i32>;
        let count = (*internal).base.num_keys as usize;
        let mut i: usize = 0;
        while i <= count {
            *path.add(depth) =
                KnaMap_i32_i32_4_PathEntry { parent: internal, child_idx: i as u16, _of: std::marker::PhantomData };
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

impl KnaMap_i32_KnaMap_i32_i32_4_4 {
    #[inline]
    pub unsafe fn maglev_dtor_13aa1(this: *mut Self) {
        Self::maglev_Release_TreeNodeBase_ptr_3e755(this, (*this).root_);
    }

    #[inline]
    pub unsafe fn maglev_clear_24818(this: *mut Self) {
        Self::maglev_Release_TreeNodeBase_ptr_3e755(this, (*this).root_);
        (*this).root_ = std::ptr::null_mut::<KnaMap_i32_KnaMap_i32_i32_4_4_TreeNodeBase>();
        (*this).size_ = 0;
    }

    #[inline]
    pub unsafe fn find(this: *mut Self, k: *const i32) -> KnaMap_i32_KnaMap_i32_i32_4_4_iterator {
        KnaMap_i32_KnaMap_i32_i32_4_4_iterator::new(Self::FindMutableEntry(this, k))
    }

    #[inline]
    pub unsafe fn try_emplace_Pool_ptr(
        this: *mut Self,
        k: *const i32,
        args: *mut *mut KnaMap_i32_i32_4_Pool,
    ) -> pair<KnaMap_i32_KnaMap_i32_i32_4_4_iterator, bool> {
        let mut parts = Self::InsertImpl_Pool_ptr(this, k, args);
        let ptr = __Cr_get_T_610_8d36b::<*mut pair<i32, KnaMap_i32_i32_4>, bool>(&raw mut parts);
        let inserted = __Cr_get_T_610_04e97::<*mut pair<i32, KnaMap_i32_i32_4>, bool>(&raw mut parts);
        pair::<KnaMap_i32_KnaMap_i32_i32_4_4_iterator, bool>::__Cr_new_T_T_155_a811d(
            KnaMap_i32_KnaMap_i32_i32_4_4_iterator::new(*ptr),
            *inserted,
        )
    }

    #[inline]
    pub unsafe fn DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_KnaMap_i32_KnaMap_i32_i32_4_4_ref(
        this: *mut Self,
        rhs: *const Self,
        merge: *mut KnaMapTest_FindConstVsMutableAndSharedInnerMapDestructiveMerge_Test_TestBody_Lambda,
        keep_lhs_only: *mut NeverKeepLhsOnly,
    ) {
        if (*this).root_.is_null() {
            return;
        }
        if (*rhs).root_.is_null() {
            Self::maglev_clear_24818(this);
            return;
        }
        if Self::IsSharedWith(this, rhs) && Self::maglev_CanSkipSharedRange_1_0_const_iterator_Lambda_const_iterator_const_iterator_Lambda_ref_804_7ab20(Self::begin(this), Self::end(this), merge) {
            return;
        }
        let mut rhs_it = Self::begin(rhs);
        let mut rhs_end = Self::end(rhs);
        let mut eval_entry = KnaMap_i32_KnaMap_i32_i32_4_4_DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_Lambda_551 {
            merge,
            _of: std::marker::PhantomData,
        };
        let process_leaf = KnaMap_i32_KnaMap_i32_i32_4_4_DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_Lambda_567 {
            rhs_it: &raw mut rhs_it,
            rhs_end: &raw mut rhs_end,
            eval_entry: &raw mut eval_entry,
            keep_lhs_only,
            _of: std::marker::PhantomData,
        };
        if (*(*this).root_).is_leaf {
            let mut leaf = (*this).root_ as *mut KnaMap_i32_KnaMap_i32_i32_4_4_LeafNode;
            let old_count = (*leaf).base.num_keys as usize;
            let write_idx = KnaMap_i32_KnaMap_i32_i32_4_4_DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_Lambda_567::maglev_call_Lambda_LeafNode_ptr_ref_bool_Lambda_ref_const_567_9c458(&raw const process_leaf, &raw mut leaf, (*leaf).base.ref_count == 1, &mut KnaMap_i32_KnaMap_i32_i32_4_4_DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_Lambda_638 { this_: this, _of: std::marker::PhantomData });
            if write_idx == old_count {
                return;
            }
            if write_idx == 0 {
                Self::maglev_Release_TreeNodeBase_ptr_3e755(this, (*this).root_);
                (*this).root_ = std::ptr::null_mut::<KnaMap_i32_KnaMap_i32_i32_4_4_TreeNodeBase>();
                (*this).size_ = 0;
                return;
            }
            for i in write_idx..old_count {
                pair::<i32, KnaMap_i32_i32_4>::__Cr_dtor_0c6e9(
                    KnaMap_i32_KnaMap_i32_i32_4_4_LeafNode::entries(leaf).add(i),
                );
            }
            (*leaf).base.num_keys = write_idx as u16;
            (*this).size_ = write_idx as u32;
            return;
        }
        rt::local!(old_leaves, base_SmallVector_LeafNode_ptr_64_b2964);
        base_SmallVector_LeafNode_ptr_64_b2964::ctor::<{ base_kInlineSize_092cb }>(old_leaves);
        let _old_leaves = rt::guard(old_leaves);
        Self::CollectLeaves((*this).root_, old_leaves);
        rt::local!(out_leaves, base_SmallVector_LeafNode_ptr_64_b2964);
        base_SmallVector_LeafNode_ptr_64_b2964::ctor::<{ base_kInlineSize_092cb }>(out_leaves);
        let _out_leaves = rt::guard(out_leaves);
        let mut tree_detached = false;
        let mut leaf_idx: usize = 0;
        let mut ensure_detached =
            KnaMap_i32_KnaMap_i32_i32_4_4_DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_Lambda_662 {
                tree_detached: &raw mut tree_detached,
                old_leaves,
                this_: this,
                out_leaves,
                leaf_idx: &raw mut leaf_idx,
                _of: std::marker::PhantomData,
            };
        let mut new_total_size: usize = 0;
        while leaf_idx < base_SmallVector_LeafNode_ptr_64_b2964::size(old_leaves) {
            'next: {
                let mut leaf = *base_SmallVector_LeafNode_ptr_64_b2964::op_index(old_leaves, leaf_idx);
                let old_count = (*leaf).base.num_keys as usize;
                let first_k = KnaMap_i32_KnaMap_i32_i32_4_4_LeafNode::key(leaf, 0);
                while KnaMap_i32_KnaMap_i32_i32_4_4_const_iterator::op_ne(&raw const rhs_it, &raw const rhs_end)
                    && (*KnaMap_i32_KnaMap_i32_i32_4_4_const_iterator::op_arrow(&raw const rhs_it)).first < *first_k
                {
                    KnaMap_i32_KnaMap_i32_i32_4_4_const_iterator::maglev_op_inc_12c3b(&raw mut rhs_it);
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
                    KnaMap_i32_KnaMap_i32_i32_4_4_const_iterator::maglev_SkipCurrentLeaf_a061f(&raw mut rhs_it);
                    new_total_size = new_total_size.wrapping_add(old_count);
                    if tree_detached {
                        Self::maglev_AppendOrCoalesceLeaf_SmallVector_LeafNode_ptr_64_ref_LeafNode_ptr_618c5(
                            this, out_leaves, leaf,
                        );
                    }
                    break 'next;
                }
                let write_idx = KnaMap_i32_KnaMap_i32_i32_4_4_DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_Lambda_567::maglev_call_Lambda_LeafNode_ptr_ref_bool_Lambda_ref_const_567_9c9df(&raw const process_leaf, &raw mut leaf, tree_detached && (*leaf).base.ref_count == 1, &mut KnaMap_i32_KnaMap_i32_i32_4_4_DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_Lambda_694 { ensure_detached: &raw mut ensure_detached, this_: this, _of: std::marker::PhantomData });
                if write_idx == 0 {
                    KnaMap_i32_KnaMap_i32_i32_4_4_DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_Lambda_662::maglev_call_const_43b73(&raw const ensure_detached);
                    Self::maglev_Release_TreeNodeBase_ptr_3e755(
                        this,
                        leaf as *mut KnaMap_i32_KnaMap_i32_i32_4_4_TreeNodeBase,
                    );
                    break 'next;
                }
                if write_idx < old_count {
                    for i in write_idx..old_count {
                        pair::<i32, KnaMap_i32_i32_4>::__Cr_dtor_0c6e9(
                            KnaMap_i32_KnaMap_i32_i32_4_4_LeafNode::entries(leaf).add(i),
                        );
                    }
                    (*leaf).base.num_keys = write_idx as u16;
                }
                new_total_size = new_total_size.wrapping_add(write_idx);
                if tree_detached {
                    Self::maglev_AppendOrCoalesceLeaf_SmallVector_LeafNode_ptr_64_ref_LeafNode_ptr_618c5(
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

    /// LINT.IfChange(KnaMergeSkipShared)
    #[inline]
    pub unsafe fn CanSkipSharedRange_1_0_0202(
        first: *mut pair<i32, KnaMap_i32_i32_4>,
        last: *mut pair<i32, KnaMap_i32_i32_4>,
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
    pub unsafe fn maglev_CanSkipSharedRange_1_0_const_iterator_Lambda_const_iterator_const_iterator_Lambda_ref_804_7ab20(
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
            KnaMap_i32_KnaMap_i32_i32_4_4_const_iterator::maglev_op_inc_12c3b(&raw mut it);
        }
        true
    }

    #[inline]
    pub unsafe fn ValueEquals_KnaMap_i32_i32_4_ref(a: *const KnaMap_i32_i32_4, b: *const KnaMap_i32_i32_4) -> bool {
        // `a` was copy-constructed from `b` before invoking the callback; if the
        // callback did not mutate `a`, `a.root_ == b.root_`.
        KnaMap_i32_i32_4::IsSharedWith(a, b)
    }

    #[inline]
    pub unsafe fn maglev_Release_TreeNodeBase_ptr_3e755(
        this: *mut Self,
        node: *mut KnaMap_i32_KnaMap_i32_i32_4_4_TreeNodeBase,
    ) {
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
                pair::<i32, KnaMap_i32_i32_4>::__Cr_dtor_0c6e9(entries.add(i));
                i = i.wrapping_add(1);
            }
            *(*leaf).next_free() = (*(*this).pool_).free_leaves;
            (*(*this).pool_).free_leaves = leaf;
        } else {
            let internal = node as *mut maglev_KnaMap_InternalNode_a30cf<i32, KnaMap_i32_i32_4>;
            let mut i: usize = 0;
            let n = (*internal).base.num_keys as usize;
            while i <= n {
                Self::maglev_Release_TreeNodeBase_ptr_3e755(
                    this,
                    *(&raw mut (*internal).children as *mut *mut KnaMap_i32_KnaMap_i32_i32_4_4_TreeNodeBase).add(i),
                );
                i = i.wrapping_add(1);
            }
            *(*internal).next_free() = (*(*this).pool_).free_internals;
            (*(*this).pool_).free_internals = internal;
        }
    }

    #[inline]
    pub unsafe fn maglev_UnshareLeaf_LeafNode_ptr_eb52a(
        this: *mut Self,
        old_leaf: *mut KnaMap_i32_KnaMap_i32_i32_4_4_LeafNode,
    ) -> *mut KnaMap_i32_KnaMap_i32_i32_4_4_LeafNode {
        let new_leaf = Self::AllocLeaf(this);
        let count = (*old_leaf).base.num_keys as usize;
        (*new_leaf).base.num_keys = count as u16;
        let src = KnaMap_i32_KnaMap_i32_i32_4_4_LeafNode::entries(old_leaf) as *const pair<i32, KnaMap_i32_i32_4>;
        let dst = KnaMap_i32_KnaMap_i32_i32_4_4_LeafNode::entries(new_leaf);
        for i in 0..count {
            rt::new_at(
                dst.add(i),
                pair::<i32, KnaMap_i32_i32_4>::__Cr_new_pair_i32_KnaMap_i32_i32_4_ref_fcef8(src.add(i)),
            );
        }
        (*old_leaf).base.ref_count = (*old_leaf).base.ref_count.wrapping_sub(1);
        new_leaf
    }

    #[inline]
    pub unsafe fn maglev_UnsharePathToLeaf_PathEntry_ptr_usize_LeafNode_ptr_346ce(
        this: *mut Self,
        path: *mut KnaMap_i32_KnaMap_i32_i32_4_4_PathEntry,
        depth: usize,
        mut leaf: *mut KnaMap_i32_KnaMap_i32_i32_4_4_LeafNode,
    ) -> *mut KnaMap_i32_KnaMap_i32_i32_4_4_LeafNode {
        if depth == 0 {
            if (*leaf).base.ref_count > 1 {
                leaf = Self::maglev_UnshareLeaf_LeafNode_ptr_eb52a(this, leaf);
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
            leaf = Self::maglev_UnshareLeaf_LeafNode_ptr_eb52a(this, leaf);
            *(&raw mut (*(*path.add(depth.wrapping_sub(1))).parent).children
                as *mut *mut KnaMap_i32_KnaMap_i32_i32_4_4_TreeNodeBase)
                .offset((*path.add(depth.wrapping_sub(1))).child_idx as isize) =
                leaf as *mut KnaMap_i32_KnaMap_i32_i32_4_4_TreeNodeBase;
        }
        leaf
    }

    #[inline]
    pub unsafe fn FindMutableEntry(this: *mut Self, k: *const i32) -> *mut pair<i32, KnaMap_i32_i32_4> {
        if (*this).root_.is_null() {
            return std::ptr::null_mut::<pair<i32, KnaMap_i32_i32_4>>();
        }
        rt::local!(path, [KnaMap_i32_KnaMap_i32_i32_4_4_PathEntry; kMaxDepth]);
        let mut depth: usize = 0;
        let mut curr = (*this).root_;
        while !(*curr).is_leaf {
            let internal = curr as *mut maglev_KnaMap_InternalNode_a30cf<i32, KnaMap_i32_i32_4>;
            let idx = Self::FindChildIndex(internal, k);
            *(path as *mut KnaMap_i32_KnaMap_i32_i32_4_4_PathEntry).add(depth) =
                KnaMap_i32_KnaMap_i32_i32_4_4_PathEntry {
                    parent: internal,
                    child_idx: idx as u16,
                    _of: std::marker::PhantomData,
                };
            depth = depth.wrapping_add(1);
            curr = *(&raw mut (*internal).children as *mut *mut KnaMap_i32_KnaMap_i32_i32_4_4_TreeNodeBase).add(idx);
        }
        let mut leaf = curr as *mut KnaMap_i32_KnaMap_i32_i32_4_4_LeafNode;
        let pos = Self::LowerBound(leaf, k);
        if pos == (*leaf).base.num_keys as usize || *KnaMap_i32_KnaMap_i32_i32_4_4_LeafNode::key(leaf, pos) != *k {
            return std::ptr::null_mut::<pair<i32, KnaMap_i32_i32_4>>();
        }
        leaf = Self::maglev_UnsharePathToLeaf_PathEntry_ptr_usize_LeafNode_ptr_346ce(
            this,
            path as *mut KnaMap_i32_KnaMap_i32_i32_4_4_PathEntry,
            depth,
            leaf,
        );
        KnaMap_i32_KnaMap_i32_i32_4_4_LeafNode::entries(leaf).add(pos)
    }

    #[inline]
    pub unsafe fn InsertIntoNonFullLeaf_Pool_ptr(
        leaf: *mut KnaMap_i32_KnaMap_i32_i32_4_4_LeafNode,
        pos: usize,
        k: *const i32,
        args: *mut *mut KnaMap_i32_i32_4_Pool,
    ) -> *mut pair<i32, KnaMap_i32_i32_4> {
        let entries = KnaMap_i32_KnaMap_i32_i32_4_4_LeafNode::entries(leaf);
        let count = (*leaf).base.num_keys as usize;
        if pos < count {
            rt::new_at(
                entries.add(count),
                pair::<i32, KnaMap_i32_i32_4>::__Cr_new_pair_i32_KnaMap_i32_i32_4_ref_d51ce(
                    entries.add(count.wrapping_sub(1)),
                ),
            );
            let mut i = count.wrapping_sub(1);
            while i > pos {
                pair::<i32, KnaMap_i32_i32_4>::op_assign_pair_i32_KnaMap_i32_i32_4_ref(
                    entries.add(i),
                    entries.add(i.wrapping_sub(1)),
                );
                i = i.wrapping_sub(1);
            }
            pair::<i32, KnaMap_i32_i32_4>::__Cr_dtor_0c6e9(entries.add(pos));
        }
        let res = rt::new_at(
            entries.add(pos),
            pair::<i32, KnaMap_i32_i32_4>::new_i32_ref_Pool_ptr_ref(
                piecewise_construct,
                __Cr_forward_as_tuple_T_1154_3845f::<*const i32>(k),
                __Cr_forward_as_tuple_T_1154_70407::<*mut *mut KnaMap_i32_i32_4_Pool>(args),
            ),
        );
        (*leaf).base.num_keys = count.wrapping_add(1) as u16;
        res
    }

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
            return pair_2f46::__Cr_new_T_T_155_a811d(res, true);
        }
        rt::local!(path, [KnaMap_i32_KnaMap_i32_i32_4_4_PathEntry; kMaxDepth]);
        let mut depth: usize = 0;
        let mut curr = (*this).root_;
        while !(*curr).is_leaf {
            let internal = curr as *mut maglev_KnaMap_InternalNode_a30cf<i32, KnaMap_i32_i32_4>;
            let idx = Self::FindChildIndex(internal, k);
            *(path as *mut KnaMap_i32_KnaMap_i32_i32_4_4_PathEntry).add(depth) =
                KnaMap_i32_KnaMap_i32_i32_4_4_PathEntry {
                    parent: internal,
                    child_idx: idx as u16,
                    _of: std::marker::PhantomData,
                };
            depth = depth.wrapping_add(1);
            curr = *(&raw mut (*internal).children as *mut *mut KnaMap_i32_KnaMap_i32_i32_4_4_TreeNodeBase).add(idx);
        }
        let mut leaf = curr as *mut KnaMap_i32_KnaMap_i32_i32_4_4_LeafNode;
        let pos = Self::LowerBound(leaf, k);
        leaf = Self::maglev_UnsharePathToLeaf_PathEntry_ptr_usize_LeafNode_ptr_346ce(
            this,
            path as *mut KnaMap_i32_KnaMap_i32_i32_4_4_PathEntry,
            depth,
            leaf,
        );
        if pos < (*leaf).base.num_keys as usize && *KnaMap_i32_KnaMap_i32_i32_4_4_LeafNode::key(leaf, pos) == *k {
            return pair_2f46::__Cr_new_T_T_155_a811d(
                KnaMap_i32_KnaMap_i32_i32_4_4_LeafNode::entries(leaf).add(pos),
                false,
            );
        }
        (*this).size_ = (*this).size_.wrapping_add(1);
        if (*leaf).base.num_keys < 4 {
            return pair_2f46::__Cr_new_T_T_155_a811d(Self::InsertIntoNonFullLeaf_Pool_ptr(leaf, pos, k, args), true);
        }
        // Split full leaf into `leaf` (left) and `right`.
        let right = Self::AllocLeaf(this);
        let left_entries = KnaMap_i32_KnaMap_i32_i32_4_4_LeafNode::entries(leaf);
        let right_entries = KnaMap_i32_KnaMap_i32_i32_4_4_LeafNode::entries(right);
        let inserted_ptr: *mut pair<i32, KnaMap_i32_i32_4> = if pos <= kMinKeys {
            for i in 0..kMinKeys {
                rt::new_at(
                    right_entries.add(i),
                    pair::<i32, KnaMap_i32_i32_4>::__Cr_new_pair_i32_KnaMap_i32_i32_4_ref_d51ce(
                        left_entries.add(kMinKeys.wrapping_add(i)),
                    ),
                );
                pair::<i32, KnaMap_i32_i32_4>::__Cr_dtor_0c6e9(left_entries.add(kMinKeys.wrapping_add(i)));
            }
            (*right).base.num_keys = kMinKeys as u16;
            (*leaf).base.num_keys = kMinKeys as u16;
            Self::InsertIntoNonFullLeaf_Pool_ptr(leaf, pos, k, args)
        } else {
            let kSplit = kMinKeys + 1;
            let kRightInitial: usize = 4 - (kMinKeys + 1);
            for i in 0..kRightInitial {
                rt::new_at(
                    right_entries.add(i),
                    pair::<i32, KnaMap_i32_i32_4>::__Cr_new_pair_i32_KnaMap_i32_i32_4_ref_d51ce(
                        left_entries.add(kSplit.wrapping_add(i)),
                    ),
                );
                pair::<i32, KnaMap_i32_i32_4>::__Cr_dtor_0c6e9(left_entries.add(kSplit.wrapping_add(i)));
            }
            (*leaf).base.num_keys = kSplit as u16;
            (*right).base.num_keys = kRightInitial as u16;
            Self::InsertIntoNonFullLeaf_Pool_ptr(right, pos.wrapping_sub(kSplit), k, args)
        };
        let mut up_key = *KnaMap_i32_KnaMap_i32_i32_4_4_LeafNode::key(right, 0);
        let mut up_child = right as *mut KnaMap_i32_KnaMap_i32_i32_4_4_TreeNodeBase;
        let mut d = (depth as i32).wrapping_sub(1);
        while d >= 0 {
            {
                let parent = (*(path as *mut KnaMap_i32_KnaMap_i32_i32_4_4_PathEntry).offset(d as isize)).parent;
                let idx =
                    (*(path as *mut KnaMap_i32_KnaMap_i32_i32_4_4_PathEntry).offset(d as isize)).child_idx as usize;
                let p_count = (*parent).base.num_keys as usize;
                if p_count < 4 {
                    let p_keys = maglev_KnaMap_InternalNode_a30cf::<i32, KnaMap_i32_i32_4>::keys(parent);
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
                    return pair_2f46::__Cr_new_T_T_155_a811d(inserted_ptr, true);
                }
                // Split full InternalNode `parent`.
                rt::local!(tmp_keys_buf, rt::Align4<[i8; 20]>);
                let tmp_keys = launder::<*mut i32>(&raw mut (*tmp_keys_buf).0 as *mut i32);
                rt::local!(tmp_children, [*mut KnaMap_i32_KnaMap_i32_i32_4_4_TreeNodeBase; 6]);
                let p_keys = maglev_KnaMap_InternalNode_a30cf::<i32, KnaMap_i32_i32_4>::keys(parent) as *const i32;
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
                (*parent).base.num_keys = kMinKeys as u16;
                for i in 0..kMinKeys {
                    Self::SetKey(parent, i, *tmp_keys.add(i));
                    *(&raw mut (*parent).children as *mut *mut KnaMap_i32_KnaMap_i32_i32_4_4_TreeNodeBase).add(i) =
                        *(tmp_children as *mut *mut KnaMap_i32_KnaMap_i32_i32_4_4_TreeNodeBase).add(i);
                }
                (*parent).children[2] = (*tmp_children)[2];
                let right_internal = Self::AllocInternal(this);
                (*right_internal).base.num_keys = kMinKeys as u16;
                for i in 0..kMinKeys {
                    Self::SetKey(right_internal, i, *tmp_keys.add((kMinKeys + 1).wrapping_add(i)));
                    *(&raw mut (*right_internal).children as *mut *mut KnaMap_i32_KnaMap_i32_i32_4_4_TreeNodeBase)
                        .add(i) = *(tmp_children as *mut *mut KnaMap_i32_KnaMap_i32_i32_4_4_TreeNodeBase)
                        .add((kMinKeys + 1).wrapping_add(i));
                }
                (*right_internal).children[2] = (*tmp_children)[5];
                up_key = *tmp_keys.add(kMinKeys);
                up_child = right_internal as *mut KnaMap_i32_KnaMap_i32_i32_4_4_TreeNodeBase;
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
        (*this).root_ = new_root as *mut KnaMap_i32_KnaMap_i32_i32_4_4_TreeNodeBase;
        pair_2f46::__Cr_new_T_T_155_a811d(inserted_ptr, true)
    }

    #[inline]
    pub unsafe fn maglev_AppendOrCoalesceLeaf_SmallVector_LeafNode_ptr_64_ref_LeafNode_ptr_618c5(
        this: *mut Self,
        out_leaves: *mut base_SmallVector_LeafNode_ptr_64_b2964,
        mut leaf: *mut KnaMap_i32_KnaMap_i32_i32_4_4_LeafNode,
    ) {
        if base_SmallVector_LeafNode_ptr_64_b2964::empty(out_leaves) {
            base_SmallVector_LeafNode_ptr_64_b2964::push_back(out_leaves, leaf);
            return;
        }
        let mut prev = *base_SmallVector_LeafNode_ptr_64_b2964::back(out_leaves);
        if (*prev).base.num_keys as usize >= kMinKeys && (*leaf).base.num_keys as usize >= kMinKeys {
            base_SmallVector_LeafNode_ptr_64_b2964::push_back(out_leaves, leaf);
            return;
        }
        if (*prev).base.ref_count > 1 {
            prev = Self::maglev_UnshareLeaf_LeafNode_ptr_eb52a(this, prev);
            *base_SmallVector_LeafNode_ptr_64_b2964::back(out_leaves) = prev;
        }
        let prev_count = (*prev).base.num_keys as usize;
        let leaf_count = (*leaf).base.num_keys as usize;
        let total = prev_count.wrapping_add(leaf_count);
        let prev_entries = KnaMap_i32_KnaMap_i32_i32_4_4_LeafNode::entries(prev);
        if total <= 4 {
            if (*leaf).base.ref_count == 1 {
                let leaf_entries = KnaMap_i32_KnaMap_i32_i32_4_4_LeafNode::entries(leaf);
                for i in 0..leaf_count {
                    rt::new_at(
                        prev_entries.add(prev_count.wrapping_add(i)),
                        pair::<i32, KnaMap_i32_i32_4>::__Cr_new_pair_i32_KnaMap_i32_i32_4_ref_d51ce(
                            leaf_entries.add(i),
                        ),
                    );
                }
            } else {
                let leaf_entries =
                    KnaMap_i32_KnaMap_i32_i32_4_4_LeafNode::entries(leaf) as *const pair<i32, KnaMap_i32_i32_4>;
                for i in 0..leaf_count {
                    rt::new_at(
                        prev_entries.add(prev_count.wrapping_add(i)),
                        pair::<i32, KnaMap_i32_i32_4>::__Cr_new_pair_i32_KnaMap_i32_i32_4_ref_fcef8(
                            leaf_entries.add(i),
                        ),
                    );
                }
            }
            (*prev).base.num_keys = total as u16;
            Self::maglev_Release_TreeNodeBase_ptr_3e755(this, leaf as *mut KnaMap_i32_KnaMap_i32_i32_4_4_TreeNodeBase);
            return;
        }
        if (*leaf).base.ref_count > 1 {
            leaf = Self::maglev_UnshareLeaf_LeafNode_ptr_eb52a(this, leaf);
        }
        let leaf_entries = KnaMap_i32_KnaMap_i32_i32_4_4_LeafNode::entries(leaf);
        let target_prev = total / 2;
        if prev_count < target_prev {
            let move_count = target_prev.wrapping_sub(prev_count);
            for i in 0..move_count {
                rt::new_at(
                    prev_entries.add(prev_count.wrapping_add(i)),
                    pair::<i32, KnaMap_i32_i32_4>::__Cr_new_pair_i32_KnaMap_i32_i32_4_ref_d51ce(leaf_entries.add(i)),
                );
            }
            for i in 0..leaf_count.wrapping_sub(move_count) {
                pair::<i32, KnaMap_i32_i32_4>::op_assign_pair_i32_KnaMap_i32_i32_4_ref(
                    leaf_entries.add(i),
                    leaf_entries.add(move_count.wrapping_add(i)),
                );
            }
            for i in leaf_count.wrapping_sub(move_count)..leaf_count {
                pair::<i32, KnaMap_i32_i32_4>::__Cr_dtor_0c6e9(leaf_entries.add(i));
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
                        pair::<i32, KnaMap_i32_i32_4>::__Cr_new_pair_i32_KnaMap_i32_i32_4_ref_d51ce(
                            leaf_entries.add(src_idx),
                        ),
                    );
                } else {
                    pair::<i32, KnaMap_i32_i32_4>::op_assign_pair_i32_KnaMap_i32_i32_4_ref(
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
                        pair::<i32, KnaMap_i32_i32_4>::__Cr_new_pair_i32_KnaMap_i32_i32_4_ref_d51ce(
                            prev_entries.add(target_prev.wrapping_add(i)),
                        ),
                    );
                } else {
                    pair::<i32, KnaMap_i32_i32_4>::op_assign_pair_i32_KnaMap_i32_i32_4_ref(
                        leaf_entries.add(i),
                        prev_entries.add(target_prev.wrapping_add(i)),
                    );
                }
                pair::<i32, KnaMap_i32_i32_4>::__Cr_dtor_0c6e9(prev_entries.add(target_prev.wrapping_add(i)));
            }
            (*prev).base.num_keys = target_prev as u16;
            (*leaf).base.num_keys = leaf_count.wrapping_add(move_count) as u16;
        }
        base_SmallVector_LeafNode_ptr_64_b2964::push_back(out_leaves, leaf);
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

    #[inline]
    pub unsafe fn maglev_op_assign_KnaMap_i32_i32_ref_c31a9(this: *mut Self, other: *mut Self) -> *mut Self {
        if this != other {
            Self::Release(this, (*this).root_);
            (*this).root_ = (*other).root_;
            (*this).pool_ = (*other).pool_;
            (*this).size_ = (*other).size_;
            (*other).root_ = std::ptr::null_mut::<KnaMap_TreeNodeBase<i32, i32>>();
            (*other).size_ = 0;
        }
        this
    }

    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { (*this).size_ as usize }

    #[inline]
    pub unsafe fn find(this: *const Self, k: *const i32) -> KnaMap_i32_i32_const_iterator {
        Self::FindConstIterator(this, k)
    }

    #[inline]
    pub unsafe fn contains(this: *const Self, k: *const i32) -> bool { !Self::FindEntry(this, k).is_null() }

    #[inline]
    pub unsafe fn op_index(this: *mut Self, k: *const i32) -> *mut i32 {
        &raw mut (*Self::InsertImpl(this, k).first).second
    }

    #[inline]
    pub unsafe fn maglev_try_emplace_i32_ref_i32_ref_i32_ref_279_42fa5(
        this: *mut Self,
        k: *const i32,
        args: *const i32,
    ) -> __Cr_pair_iterator_bool_c36cb {
        let mut parts = Self::maglev_InsertImpl_i32_ref_i32_ref_i32_ref_1098_6b6a9(this, k, args);
        let ptr = __Cr_get_T_610_8d36b::<*mut pair<i32, i32>, bool>(&raw mut parts);
        let inserted = __Cr_get_T_610_04e97::<*mut pair<i32, i32>, bool>(&raw mut parts);
        __Cr_pair_iterator_bool_c36cb::__Cr_new_T_T_155_a811d(<KnaMap_iterator<i32, i32>>::new(*ptr), *inserted)
    }

    #[inline]
    pub unsafe fn maglev_try_emplace_i32_ref_i32_ref_i32_ref_279_9fafe(
        this: *mut Self,
        k: *const i32,
        args: *mut i32,
    ) -> __Cr_pair_iterator_bool_c36cb {
        let mut parts = Self::maglev_InsertImpl_i32_ref_i32_ref_i32_ref_1098_c7f32(this, k, args);
        let ptr = __Cr_get_T_610_8d36b::<*mut pair<i32, i32>, bool>(&raw mut parts);
        let inserted = __Cr_get_T_610_04e97::<*mut pair<i32, i32>, bool>(&raw mut parts);
        __Cr_pair_iterator_bool_c36cb::__Cr_new_T_T_155_a811d(<KnaMap_iterator<i32, i32>>::new(*ptr), *inserted)
    }

    #[inline]
    pub unsafe fn try_emplace_i32(this: *mut Self, k: *const i32, args: *mut i32) -> __Cr_pair_iterator_bool_c36cb {
        let mut parts = Self::InsertImpl_i32(this, k, args);
        let ptr = __Cr_get_T_610_8d36b::<*mut pair<i32, i32>, bool>(&raw mut parts);
        let inserted = __Cr_get_T_610_04e97::<*mut pair<i32, i32>, bool>(&raw mut parts);
        __Cr_pair_iterator_bool_c36cb::__Cr_new_T_T_155_a811d(<KnaMap_iterator<i32, i32>>::new(*ptr), *inserted)
    }

    #[inline]
    pub unsafe fn erase(this: *mut Self, k: *const i32) -> usize {
        if (*this).root_.is_null() {
            return 0;
        }
        rt::local!(path, [KnaMap_i32_i32_PathEntry; kMaxDepth]);
        let mut depth: usize = 0;
        let mut curr = (*this).root_;
        while !(*curr).is_leaf {
            let internal = curr as *mut maglev_KnaMap_InternalNode_aa5d7<i32, i32>;
            let idx = Self::FindChildIndex(internal, k);
            *(path as *mut KnaMap_i32_i32_PathEntry).add(depth) =
                KnaMap_i32_i32_PathEntry { parent: internal, child_idx: idx as u16, _of: std::marker::PhantomData };
            depth = depth.wrapping_add(1);
            curr = *(&raw mut (*internal).children as *mut *mut KnaMap_TreeNodeBase<i32, i32>).add(idx);
        }
        let mut leaf = curr as *mut KnaMap_i32_i32_LeafNode;
        let pos = Self::LowerBound(leaf, k);
        if pos == (*leaf).base.num_keys as usize || *KnaMap_i32_i32_LeafNode::key(leaf, pos) != *k {
            return 0;
        }
        if depth == 0 || (*leaf).base.num_keys as usize > crate::src::maglev::maglev_kna_map::kMinKeys {
            if depth == 0 && (*leaf).base.num_keys == 1 {
                Self::Release(this, (*this).root_);
                (*this).root_ = std::ptr::null_mut::<KnaMap_TreeNodeBase<i32, i32>>();
                (*this).size_ = 0;
                return 1;
            }
            leaf = Self::UnsharePathToLeaf(this, path as *mut KnaMap_i32_i32_PathEntry, depth, leaf);
            let entries = KnaMap_i32_i32_LeafNode::entries(leaf);
            let count = (*leaf).base.num_keys as usize;
            let mut i = pos;
            while i.wrapping_add(1) < count {
                pair::<i32, i32>::__Cr_op_assign_T_a1b69(entries.add(i), entries.add(i.wrapping_add(1)));
                i = i.wrapping_add(1);
            }
            (*leaf).base.num_keys = count.wrapping_sub(1) as u16;
            (*this).size_ = (*this).size_.wrapping_sub(1);
            return 1;
        }
        Self::maglev_EraseIf_Lambda_Lambda_ref_382_eef0a(
            this,
            &mut KnaMap_erase_Lambda::<i32, i32, 8> { k, _of: std::marker::PhantomData },
        )
    }

    #[inline]
    pub unsafe fn MutateValues_Lambda(
        this: *mut Self,
        fn_: *mut KnaMapTest_RunRandomizedDifferentialAgainstStdMap_Lambda_221<Self>,
    ) {
        if (*this).root_.is_null() {
            return;
        }
        rt::local!(path, [KnaMap_i32_i32_PathEntry; kMaxDepth]);
        Self::MutateValuesRec_Lambda(
            this,
            (*this).root_,
            path as *mut KnaMap_i32_i32_PathEntry,
            0,
            /* path_unshared= */ true,
            fn_,
        );
    }

    #[inline]
    pub unsafe fn RemapKeys_Lambda_ref_Lambda_ref(
        this: *mut Self,
        remap_key: *mut KnaMapTest_RunRandomizedDifferentialAgainstStdMap_Lambda_230<Self>,
        combine: *mut KnaMapTest_RunRandomizedDifferentialAgainstStdMap_Lambda_231<Self>,
    ) {
        if (*this).root_.is_null() {
            return;
        }
        let mut any_changed = false;
        let mut begin_1 = Self::begin(this);
        let end_1 = Self::end(this);
        while KnaMap_i32_i32_const_iterator::op_ne(&raw const begin_1, &raw const end_1) {
            let parts = KnaMap_i32_i32_const_iterator::op_deref(&raw const begin_1);
            let k = __Cr_get_T_604_b0417::<i32, i32>(parts);
            if KnaMapTest_RunRandomizedDifferentialAgainstStdMap_Lambda_230::<Self>::call(remap_key, *k) != *k {
                any_changed = true;
                break;
            }
            KnaMap_i32_i32_const_iterator::maglev_op_inc_d4afb(&raw mut begin_1);
        }
        if !any_changed {
            return;
        }
        let mut remapped = Self::new((*this).pool_);
        let _remapped = rt::guard(&raw mut remapped);
        let mut begin_2 = Self::begin(this);
        let end_2 = Self::end(this);
        while KnaMap_i32_i32_const_iterator::op_ne(&raw const begin_2, &raw const end_2) {
            let parts_2 = KnaMap_i32_i32_const_iterator::op_deref(&raw const begin_2);
            let k = __Cr_get_T_604_b0417::<i32, i32>(parts_2);
            let v = __Cr_get_T_604_94f2d::<i32, i32>(parts_2);
            let mut parts_3 = Self::maglev_try_emplace_i32_ref_i32_ref_i32_ref_279_42fa5(
                &raw mut remapped,
                &KnaMapTest_RunRandomizedDifferentialAgainstStdMap_Lambda_230::<Self>::call(remap_key, *k),
                v,
            );
            let it = __Cr_get_T_610_8d36b::<KnaMap_iterator<i32, i32>, bool>(&raw mut parts_3);
            let inserted = __Cr_get_T_610_04e97::<KnaMap_iterator<i32, i32>, bool>(&raw mut parts_3);
            if !*inserted {
                KnaMapTest_RunRandomizedDifferentialAgainstStdMap_Lambda_231::<Self>::call(
                    combine,
                    &raw mut (*(*it).op_arrow()).second,
                    *v,
                );
            }
            KnaMap_i32_i32_const_iterator::maglev_op_inc_d4afb(&raw mut begin_2);
        }
        Self::maglev_op_assign_KnaMap_i32_i32_ref_c31a9(this, &raw mut remapped);
    }

    #[inline]
    pub unsafe fn maglev_EraseIf_Lambda_Lambda_ref_382_eef0a(
        this: *mut Self,
        pred: *mut KnaMap_erase_Lambda<i32, i32>,
    ) -> usize {
        if (*this).root_.is_null() {
            return 0;
        }
        let process_leaf =
            maglev_KnaMap_i32_i32_EraseIf_Lambda_Lambda_385_a0feb { pred, _of: std::marker::PhantomData };
        if (*(*this).root_).is_leaf {
            let mut leaf = (*this).root_ as *mut KnaMap_i32_i32_LeafNode;
            let old_count = (*leaf).base.num_keys as usize;
            let write_idx = maglev_KnaMap_i32_i32_EraseIf_Lambda_Lambda_385_a0feb::maglev_call_Lambda_LeafNode_ptr_ref_bool_Lambda_ref_const_385_292c8(&raw const process_leaf, &raw mut leaf, (*leaf).base.ref_count == 1, &mut maglev_KnaMap_i32_i32_EraseIf_Lambda_Lambda_438_076a1 { this_: this, _of: std::marker::PhantomData });
            let erased = old_count.wrapping_sub(write_idx);
            if erased == 0 {
                return 0;
            }
            if write_idx == 0 {
                Self::Release(this, (*this).root_);
                (*this).root_ = std::ptr::null_mut::<KnaMap_TreeNodeBase<i32, i32>>();
                (*this).size_ = 0;
                return erased;
            }
            (*leaf).base.num_keys = write_idx as u16;
            (*this).size_ = (*this).size_.wrapping_sub(erased as u32);
            return erased;
        }
        rt::local!(old_leaves, base_SmallVector_LeafNode_ptr_64_24642);
        base_SmallVector_LeafNode_ptr_64_24642::ctor::<{ base_kInlineSize_092cb }>(old_leaves);
        let _old_leaves = rt::guard(old_leaves);
        Self::CollectLeaves((*this).root_, old_leaves);
        rt::local!(out_leaves, base_SmallVector_LeafNode_ptr_64_24642);
        base_SmallVector_LeafNode_ptr_64_24642::ctor::<{ base_kInlineSize_092cb }>(out_leaves);
        let _out_leaves = rt::guard(out_leaves);
        let mut tree_detached = false;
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
            _of: std::marker::PhantomData,
        };
        let old_total_size = (*this).size_ as usize;
        let mut new_total_size: usize = 0;
        while leaf_idx < base_SmallVector_LeafNode_ptr_64_24642::size(old_leaves) {
            'next: {
                let mut leaf = *base_SmallVector_LeafNode_ptr_64_24642::op_index(old_leaves, leaf_idx);
                let old_count = (*leaf).base.num_keys as usize;
                let write_idx = maglev_KnaMap_i32_i32_EraseIf_Lambda_Lambda_385_a0feb::maglev_call_Lambda_LeafNode_ptr_ref_bool_Lambda_ref_const_385_d399b(&raw const process_leaf, &raw mut leaf, tree_detached && (*leaf).base.ref_count == 1, &mut maglev_KnaMap_i32_i32_EraseIf_Lambda_Lambda_485_6a7a3 { ensure_detached: &raw mut ensure_detached, this_: this, _of: std::marker::PhantomData });
                if write_idx == 0 {
                    maglev_KnaMap_i32_i32_EraseIf_Lambda_Lambda_467_23221::maglev_call_const_6a89b(
                        &raw const ensure_detached,
                    );
                    Self::Release(this, leaf as *mut KnaMap_TreeNodeBase<i32, i32>);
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
        let process_leaf =
            maglev_KnaMap_i32_i32_EraseIf_Lambda_Lambda_385_9794b { pred, _of: std::marker::PhantomData };
        if (*(*this).root_).is_leaf {
            let mut leaf = (*this).root_ as *mut KnaMap_i32_i32_LeafNode;
            let old_count = (*leaf).base.num_keys as usize;
            let write_idx = maglev_KnaMap_i32_i32_EraseIf_Lambda_Lambda_385_9794b::maglev_call_Lambda_LeafNode_ptr_ref_bool_Lambda_ref_const_385_ec7ee(&raw const process_leaf, &raw mut leaf, (*leaf).base.ref_count == 1, &mut maglev_KnaMap_i32_i32_EraseIf_Lambda_Lambda_438_ac2cf { this_: this, _of: std::marker::PhantomData });
            let erased = old_count.wrapping_sub(write_idx);
            if erased == 0 {
                return 0;
            }
            if write_idx == 0 {
                Self::Release(this, (*this).root_);
                (*this).root_ = std::ptr::null_mut::<KnaMap_TreeNodeBase<i32, i32>>();
                (*this).size_ = 0;
                return erased;
            }
            (*leaf).base.num_keys = write_idx as u16;
            (*this).size_ = (*this).size_.wrapping_sub(erased as u32);
            return erased;
        }
        rt::local!(old_leaves, base_SmallVector_LeafNode_ptr_64_24642);
        base_SmallVector_LeafNode_ptr_64_24642::ctor::<{ base_kInlineSize_092cb }>(old_leaves);
        let _old_leaves = rt::guard(old_leaves);
        Self::CollectLeaves((*this).root_, old_leaves);
        rt::local!(out_leaves, base_SmallVector_LeafNode_ptr_64_24642);
        base_SmallVector_LeafNode_ptr_64_24642::ctor::<{ base_kInlineSize_092cb }>(out_leaves);
        let _out_leaves = rt::guard(out_leaves);
        let mut tree_detached = false;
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
            _of: std::marker::PhantomData,
        };
        let old_total_size = (*this).size_ as usize;
        let mut new_total_size: usize = 0;
        while leaf_idx < base_SmallVector_LeafNode_ptr_64_24642::size(old_leaves) {
            'next: {
                let mut leaf = *base_SmallVector_LeafNode_ptr_64_24642::op_index(old_leaves, leaf_idx);
                let old_count = (*leaf).base.num_keys as usize;
                let write_idx = maglev_KnaMap_i32_i32_EraseIf_Lambda_Lambda_385_9794b::maglev_call_Lambda_LeafNode_ptr_ref_bool_Lambda_ref_const_385_2304b(&raw const process_leaf, &raw mut leaf, tree_detached && (*leaf).base.ref_count == 1, &mut maglev_KnaMap_i32_i32_EraseIf_Lambda_Lambda_485_1ff45 { ensure_detached: &raw mut ensure_detached, this_: this, _of: std::marker::PhantomData });
                if write_idx == 0 {
                    maglev_KnaMap_i32_i32_EraseIf_Lambda_Lambda_467_2141d::maglev_call_const_6a89b(
                        &raw const ensure_detached,
                    );
                    Self::Release(this, leaf as *mut KnaMap_TreeNodeBase<i32, i32>);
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
        pred: *mut KnaMapTest_RunRandomizedDifferentialAgainstStdMap_Lambda_207<Self>,
    ) -> usize {
        if (*this).root_.is_null() {
            return 0;
        }
        let process_leaf =
            maglev_KnaMap_i32_i32_EraseIf_Lambda_Lambda_385_ea74c { pred, _of: std::marker::PhantomData };
        if (*(*this).root_).is_leaf {
            let mut leaf = (*this).root_ as *mut KnaMap_i32_i32_LeafNode;
            let old_count = (*leaf).base.num_keys as usize;
            let write_idx = maglev_KnaMap_i32_i32_EraseIf_Lambda_Lambda_385_ea74c::maglev_call_Lambda_LeafNode_ptr_ref_bool_Lambda_ref_const_385_2a503(&raw const process_leaf, &raw mut leaf, (*leaf).base.ref_count == 1, &mut maglev_KnaMap_i32_i32_EraseIf_Lambda_Lambda_438_3d6a7 { this_: this, _of: std::marker::PhantomData });
            let erased = old_count.wrapping_sub(write_idx);
            if erased == 0 {
                return 0;
            }
            if write_idx == 0 {
                Self::Release(this, (*this).root_);
                (*this).root_ = std::ptr::null_mut::<KnaMap_TreeNodeBase<i32, i32>>();
                (*this).size_ = 0;
                return erased;
            }
            (*leaf).base.num_keys = write_idx as u16;
            (*this).size_ = (*this).size_.wrapping_sub(erased as u32);
            return erased;
        }
        rt::local!(old_leaves, base_SmallVector_LeafNode_ptr_64_24642);
        base_SmallVector_LeafNode_ptr_64_24642::ctor::<{ base_kInlineSize_092cb }>(old_leaves);
        let _old_leaves = rt::guard(old_leaves);
        Self::CollectLeaves((*this).root_, old_leaves);
        rt::local!(out_leaves, base_SmallVector_LeafNode_ptr_64_24642);
        base_SmallVector_LeafNode_ptr_64_24642::ctor::<{ base_kInlineSize_092cb }>(out_leaves);
        let _out_leaves = rt::guard(out_leaves);
        let mut tree_detached = false;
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
            _of: std::marker::PhantomData,
        };
        let old_total_size = (*this).size_ as usize;
        let mut new_total_size: usize = 0;
        while leaf_idx < base_SmallVector_LeafNode_ptr_64_24642::size(old_leaves) {
            'next: {
                let mut leaf = *base_SmallVector_LeafNode_ptr_64_24642::op_index(old_leaves, leaf_idx);
                let old_count = (*leaf).base.num_keys as usize;
                let write_idx = maglev_KnaMap_i32_i32_EraseIf_Lambda_Lambda_385_ea74c::maglev_call_Lambda_LeafNode_ptr_ref_bool_Lambda_ref_const_385_08bc6(&raw const process_leaf, &raw mut leaf, tree_detached && (*leaf).base.ref_count == 1, &mut maglev_KnaMap_i32_i32_EraseIf_Lambda_Lambda_485_5006b { ensure_detached: &raw mut ensure_detached, this_: this, _of: std::marker::PhantomData });
                if write_idx == 0 {
                    maglev_KnaMap_i32_i32_EraseIf_Lambda_Lambda_467_43617::maglev_call_const_6a89b(
                        &raw const ensure_detached,
                    );
                    Self::Release(this, leaf as *mut KnaMap_TreeNodeBase<i32, i32>);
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
    pub unsafe fn DestructivelyMergeWith_Lambda_NeverKeepLhsOnly(
        this: *mut Self,
        rhs: *const Self,
        merge: *mut KnaMapTest_RunRandomizedDifferentialAgainstStdMap_Lambda_245<Self>,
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
            && Self::CanSkipSharedRange::<
                KnaMap_i32_i32_const_iterator,
                KnaMapTest_RunRandomizedDifferentialAgainstStdMap_Lambda_245<Self>,
            >(Self::begin(this), Self::end(this), merge)
        {
            return;
        }
        let mut rhs_it = Self::begin(rhs);
        let mut rhs_end = Self::end(rhs);
        let mut eval_entry = KnaMap_i32_i32_DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_Lambda_551 {
            merge,
            _of: std::marker::PhantomData,
        };
        let process_leaf = KnaMap_i32_i32_DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_Lambda_567 {
            rhs_it: &raw mut rhs_it,
            rhs_end: &raw mut rhs_end,
            eval_entry: &raw mut eval_entry,
            keep_lhs_only,
            _of: std::marker::PhantomData,
        };
        if (*(*this).root_).is_leaf {
            let mut leaf = (*this).root_ as *mut KnaMap_i32_i32_LeafNode;
            let old_count = (*leaf).base.num_keys as usize;
            let write_idx = KnaMap_i32_i32_DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_Lambda_567::maglev_call_Lambda_LeafNode_ptr_ref_bool_Lambda_ref_const_567_3cc9b(&raw const process_leaf, &raw mut leaf, (*leaf).base.ref_count == 1, &mut KnaMap_i32_i32_DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_Lambda_638 { this_: this, _of: std::marker::PhantomData });
            if write_idx == old_count {
                return;
            }
            if write_idx == 0 {
                Self::Release(this, (*this).root_);
                (*this).root_ = std::ptr::null_mut::<KnaMap_TreeNodeBase<i32, i32>>();
                (*this).size_ = 0;
                return;
            }
            (*leaf).base.num_keys = write_idx as u16;
            (*this).size_ = write_idx as u32;
            return;
        }
        rt::local!(old_leaves, base_SmallVector_LeafNode_ptr_64_24642);
        base_SmallVector_LeafNode_ptr_64_24642::ctor::<{ base_kInlineSize_092cb }>(old_leaves);
        let _old_leaves = rt::guard(old_leaves);
        Self::CollectLeaves((*this).root_, old_leaves);
        rt::local!(out_leaves, base_SmallVector_LeafNode_ptr_64_24642);
        base_SmallVector_LeafNode_ptr_64_24642::ctor::<{ base_kInlineSize_092cb }>(out_leaves);
        let _out_leaves = rt::guard(out_leaves);
        let mut tree_detached = false;
        let mut leaf_idx: usize = 0;
        let mut ensure_detached = KnaMap_i32_i32_DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_Lambda_662 {
            tree_detached: &raw mut tree_detached,
            old_leaves,
            this_: this,
            out_leaves,
            leaf_idx: &raw mut leaf_idx,
            _of: std::marker::PhantomData,
        };
        let mut new_total_size: usize = 0;
        while leaf_idx < base_SmallVector_LeafNode_ptr_64_24642::size(old_leaves) {
            'next: {
                let mut leaf = *base_SmallVector_LeafNode_ptr_64_24642::op_index(old_leaves, leaf_idx);
                let old_count = (*leaf).base.num_keys as usize;
                let first_k = KnaMap_i32_i32_LeafNode::key(leaf, 0);
                while KnaMap_i32_i32_const_iterator::op_ne(&raw const rhs_it, &raw const rhs_end)
                    && (*KnaMap_i32_i32_const_iterator::op_arrow(&raw const rhs_it)).first < *first_k
                {
                    KnaMap_i32_i32_const_iterator::maglev_op_inc_d4afb(&raw mut rhs_it);
                }
                if KnaMap_i32_i32_const_iterator::op_ne(&raw const rhs_it, &raw const rhs_end)
                    && KnaMap_i32_i32_const_iterator::CurrentLeaf(&raw const rhs_it)
                        == leaf as *const KnaMap_i32_i32_LeafNode
                    && Self::CanSkipSharedRange::<
                        *mut pair<i32, i32>,
                        KnaMapTest_RunRandomizedDifferentialAgainstStdMap_Lambda_245<Self>,
                    >(
                        KnaMap_i32_i32_LeafNode::entries(leaf),
                        KnaMap_i32_i32_LeafNode::entries(leaf).add(old_count),
                        merge,
                    )
                {
                    KnaMap_i32_i32_const_iterator::maglev_SkipCurrentLeaf_d4d0f(&raw mut rhs_it);
                    new_total_size = new_total_size.wrapping_add(old_count);
                    if tree_detached {
                        Self::AppendOrCoalesceLeaf(this, out_leaves, leaf);
                    }
                    break 'next;
                }
                let write_idx = KnaMap_i32_i32_DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_Lambda_567::maglev_call_Lambda_LeafNode_ptr_ref_bool_Lambda_ref_const_567_9bbe7(&raw const process_leaf, &raw mut leaf, tree_detached && (*leaf).base.ref_count == 1, &mut KnaMap_i32_i32_DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_Lambda_694 { ensure_detached: &raw mut ensure_detached, this_: this, _of: std::marker::PhantomData });
                if write_idx == 0 {
                    KnaMap_i32_i32_DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_Lambda_662::maglev_call_const_92365(
                        &raw const ensure_detached,
                    );
                    Self::Release(this, leaf as *mut KnaMap_TreeNodeBase<i32, i32>);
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
        merge: *mut KnaMapTest_RunRandomizedDifferentialAgainstStdMap_Lambda_264<Self>,
        keep_lhs_only: *mut KnaMapTest_RunRandomizedDifferentialAgainstStdMap_Lambda_268<Self>,
    ) {
        if (*this).root_.is_null() {
            return;
        }
        if (*rhs).root_.is_null() {
            Self::maglev_EraseIf_Lambda_Lambda_ref_382_f79ad(
                this,
                &mut KnaMap_i32_i32_DestructivelyMergeWith_Lambda_Lambda_Lambda_537 {
                    keep_lhs_only,
                    _of: std::marker::PhantomData,
                },
            );
            return;
        }
        if Self::IsSharedWith(this, rhs)
            && Self::CanSkipSharedRange::<
                KnaMap_i32_i32_const_iterator,
                KnaMapTest_RunRandomizedDifferentialAgainstStdMap_Lambda_264<Self>,
            >(Self::begin(this), Self::end(this), merge)
        {
            return;
        }
        let mut rhs_it = Self::begin(rhs);
        let mut rhs_end = Self::end(rhs);
        let mut eval_entry =
            KnaMap_i32_i32_DestructivelyMergeWith_Lambda_Lambda_Lambda_551 { merge, _of: std::marker::PhantomData };
        let process_leaf = KnaMap_i32_i32_DestructivelyMergeWith_Lambda_Lambda_Lambda_567 {
            rhs_it: &raw mut rhs_it,
            rhs_end: &raw mut rhs_end,
            eval_entry: &raw mut eval_entry,
            keep_lhs_only,
            _of: std::marker::PhantomData,
        };
        if (*(*this).root_).is_leaf {
            let mut leaf = (*this).root_ as *mut KnaMap_i32_i32_LeafNode;
            let old_count = (*leaf).base.num_keys as usize;
            let write_idx = KnaMap_i32_i32_DestructivelyMergeWith_Lambda_Lambda_Lambda_567::maglev_call_Lambda_LeafNode_ptr_ref_bool_Lambda_ref_const_567_39fa1(&raw const process_leaf, &raw mut leaf, (*leaf).base.ref_count == 1, &mut KnaMap_i32_i32_DestructivelyMergeWith_Lambda_Lambda_Lambda_638 { this_: this, _of: std::marker::PhantomData });
            if write_idx == old_count {
                return;
            }
            if write_idx == 0 {
                Self::Release(this, (*this).root_);
                (*this).root_ = std::ptr::null_mut::<KnaMap_TreeNodeBase<i32, i32>>();
                (*this).size_ = 0;
                return;
            }
            (*leaf).base.num_keys = write_idx as u16;
            (*this).size_ = write_idx as u32;
            return;
        }
        rt::local!(old_leaves, base_SmallVector_LeafNode_ptr_64_24642);
        base_SmallVector_LeafNode_ptr_64_24642::ctor::<{ base_kInlineSize_092cb }>(old_leaves);
        let _old_leaves = rt::guard(old_leaves);
        Self::CollectLeaves((*this).root_, old_leaves);
        rt::local!(out_leaves, base_SmallVector_LeafNode_ptr_64_24642);
        base_SmallVector_LeafNode_ptr_64_24642::ctor::<{ base_kInlineSize_092cb }>(out_leaves);
        let _out_leaves = rt::guard(out_leaves);
        let mut tree_detached = false;
        let mut leaf_idx: usize = 0;
        let mut ensure_detached = KnaMap_i32_i32_DestructivelyMergeWith_Lambda_Lambda_Lambda_662 {
            tree_detached: &raw mut tree_detached,
            old_leaves,
            this_: this,
            out_leaves,
            leaf_idx: &raw mut leaf_idx,
            _of: std::marker::PhantomData,
        };
        let mut new_total_size: usize = 0;
        while leaf_idx < base_SmallVector_LeafNode_ptr_64_24642::size(old_leaves) {
            'next: {
                let mut leaf = *base_SmallVector_LeafNode_ptr_64_24642::op_index(old_leaves, leaf_idx);
                let old_count = (*leaf).base.num_keys as usize;
                let first_k = KnaMap_i32_i32_LeafNode::key(leaf, 0);
                while KnaMap_i32_i32_const_iterator::op_ne(&raw const rhs_it, &raw const rhs_end)
                    && (*KnaMap_i32_i32_const_iterator::op_arrow(&raw const rhs_it)).first < *first_k
                {
                    KnaMap_i32_i32_const_iterator::maglev_op_inc_d4afb(&raw mut rhs_it);
                }
                if KnaMap_i32_i32_const_iterator::op_ne(&raw const rhs_it, &raw const rhs_end)
                    && KnaMap_i32_i32_const_iterator::CurrentLeaf(&raw const rhs_it)
                        == leaf as *const KnaMap_i32_i32_LeafNode
                    && Self::CanSkipSharedRange::<
                        *mut pair<i32, i32>,
                        KnaMapTest_RunRandomizedDifferentialAgainstStdMap_Lambda_264<Self>,
                    >(
                        KnaMap_i32_i32_LeafNode::entries(leaf),
                        KnaMap_i32_i32_LeafNode::entries(leaf).add(old_count),
                        merge,
                    )
                {
                    KnaMap_i32_i32_const_iterator::maglev_SkipCurrentLeaf_d4d0f(&raw mut rhs_it);
                    new_total_size = new_total_size.wrapping_add(old_count);
                    if tree_detached {
                        Self::AppendOrCoalesceLeaf(this, out_leaves, leaf);
                    }
                    break 'next;
                }
                let write_idx = KnaMap_i32_i32_DestructivelyMergeWith_Lambda_Lambda_Lambda_567::maglev_call_Lambda_LeafNode_ptr_ref_bool_Lambda_ref_const_567_a26a1(&raw const process_leaf, &raw mut leaf, tree_detached && (*leaf).base.ref_count == 1, &mut KnaMap_i32_i32_DestructivelyMergeWith_Lambda_Lambda_Lambda_694 { ensure_detached: &raw mut ensure_detached, this_: this, _of: std::marker::PhantomData });
                if write_idx == 0 {
                    KnaMap_i32_i32_DestructivelyMergeWith_Lambda_Lambda_Lambda_662::maglev_call_const_92365(
                        &raw const ensure_detached,
                    );
                    Self::Release(this, leaf as *mut KnaMap_TreeNodeBase<i32, i32>);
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
    pub unsafe fn Includes_Lambda_Lambda(
        this: *const Self,
        bs: *const Self,
        compare: *const KnaMapTest_RunRandomizedDifferentialAgainstStdMap_Lambda_288<Self>,
        is_empty: KnaMapTest_RunRandomizedDifferentialAgainstStdMap_Lambda_289<Self>,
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
                KnaMap_i32_i32_const_iterator::maglev_SkipCurrentLeaf_d4d0f(&raw mut a);
                KnaMap_i32_i32_const_iterator::maglev_SkipCurrentLeaf_d4d0f(&raw mut b);
                continue;
            }
            if KnaMapTest_RunRandomizedDifferentialAgainstStdMap_Lambda_289::<Self>::call(
                &raw const is_empty,
                (*KnaMap_i32_i32_const_iterator::op_arrow(&raw const a)).second,
            ) {
                KnaMap_i32_i32_const_iterator::maglev_op_inc_d4afb(&raw mut a);
                continue;
            }
            if KnaMap_i32_i32_const_iterator::op_eq(&raw const b, &Self::end(bs)) {
                return false;
            }
            while (*KnaMap_i32_i32_const_iterator::op_arrow(&raw const b)).first
                < (*KnaMap_i32_i32_const_iterator::op_arrow(&raw const a)).first
            {
                KnaMap_i32_i32_const_iterator::maglev_op_inc_d4afb(&raw mut b);
                if KnaMap_i32_i32_const_iterator::op_eq(&raw const b, &Self::end(bs)) {
                    return false;
                }
            }
            if (*KnaMap_i32_i32_const_iterator::op_arrow(&raw const a)).first
                != (*KnaMap_i32_i32_const_iterator::op_arrow(&raw const b)).first
            {
                return false;
            }
            if !KnaMapTest_RunRandomizedDifferentialAgainstStdMap_Lambda_288::<Self>::call(
                compare,
                (*KnaMap_i32_i32_const_iterator::op_arrow(&raw const a)).second,
                (*KnaMap_i32_i32_const_iterator::op_arrow(&raw const b)).second,
            ) {
                return false;
            }
            KnaMap_i32_i32_const_iterator::maglev_op_inc_d4afb(&raw mut a);
            KnaMap_i32_i32_const_iterator::maglev_op_inc_d4afb(&raw mut b);
        }
        true
    }

    #[inline]
    pub unsafe fn Includes_equal_to_i32_mutrtcvoid(
        this: *const Self,
        bs: *const Self,
        compare: *const __Cr_equal_to_7c429<i32>,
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
                KnaMap_i32_i32_const_iterator::maglev_SkipCurrentLeaf_d4d0f(&raw mut a);
                KnaMap_i32_i32_const_iterator::maglev_SkipCurrentLeaf_d4d0f(&raw mut b);
                continue;
            }
            if KnaMap_i32_i32_const_iterator::op_eq(&raw const b, &Self::end(bs)) {
                return false;
            }
            while (*KnaMap_i32_i32_const_iterator::op_arrow(&raw const b)).first
                < (*KnaMap_i32_i32_const_iterator::op_arrow(&raw const a)).first
            {
                KnaMap_i32_i32_const_iterator::maglev_op_inc_d4afb(&raw mut b);
                if KnaMap_i32_i32_const_iterator::op_eq(&raw const b, &Self::end(bs)) {
                    return false;
                }
            }
            if (*KnaMap_i32_i32_const_iterator::op_arrow(&raw const a)).first
                != (*KnaMap_i32_i32_const_iterator::op_arrow(&raw const b)).first
            {
                return false;
            }
            if !(*compare).__Cr_call_T_T_const_d51b9(
                (*KnaMap_i32_i32_const_iterator::op_arrow(&raw const a)).second,
                (*KnaMap_i32_i32_const_iterator::op_arrow(&raw const b)).second,
            ) {
                return false;
            }
            KnaMap_i32_i32_const_iterator::maglev_op_inc_d4afb(&raw mut a);
            KnaMap_i32_i32_const_iterator::maglev_op_inc_d4afb(&raw mut b);
        }
        true
    }

    #[inline]
    pub unsafe fn ValueEquals(a: i32, b: i32) -> bool { a == b }

    #[inline]
    pub unsafe fn FindChildIndex(node: *const maglev_KnaMap_InternalNode_aa5d7<i32, i32>, k: *const i32) -> usize {
        let mut i: usize = 0;
        let count = (*node).base.num_keys as usize;
        let keys = maglev_KnaMap_InternalNode_aa5d7::<i32, i32>::keys_const(node);
        while i < count && *k >= *keys.add(i) {
            i = i.wrapping_add(1);
        }
        i
    }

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

    #[inline]
    pub unsafe fn FindConstIterator(this: *const Self, k: *const i32) -> KnaMap_i32_i32_const_iterator {
        if (*this).root_.is_null() {
            return {
                rt::local!(v_1, KnaMap_i32_i32_const_iterator);
                KnaMap_i32_i32_const_iterator::ctor(v_1);
                *v_1
            };
        }
        let mut curr = (*this).root_ as *const KnaMap_TreeNodeBase<i32, i32>;
        while !(*curr).is_leaf {
            let internal = curr as *const maglev_KnaMap_InternalNode_aa5d7<i32, i32>;
            curr = *(&raw const (*internal).children as *const *mut KnaMap_TreeNodeBase<i32, i32>)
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

    #[inline]
    pub unsafe fn FindEntry(this: *const Self, k: *const i32) -> *const pair<i32, i32> {
        let it = Self::FindConstIterator(this, k);
        if KnaMap_i32_i32_const_iterator::op_ne(&raw const it, &Self::end(this)) {
            KnaMap_i32_i32_const_iterator::op_deref(&raw const it)
        } else {
            std::ptr::null::<pair<i32, i32>>()
        }
    }

    #[inline]
    pub unsafe fn InsertIntoNonFullLeaf(
        leaf: *mut KnaMap_i32_i32_LeafNode,
        pos: usize,
        k: *const i32,
    ) -> *mut pair<i32, i32> {
        let entries = KnaMap_i32_i32_LeafNode::entries(leaf);
        let count = (*leaf).base.num_keys as usize;
        if pos < count {
            rt::new_at(entries.add(count), *entries.add(count.wrapping_sub(1)));
            let mut i = count.wrapping_sub(1);
            while i > pos {
                pair::<i32, i32>::__Cr_op_assign_T_a1b69(entries.add(i), entries.add(i.wrapping_sub(1)));
                i = i.wrapping_sub(1);
            }
        }
        let res = rt::new_at(
            entries.add(pos),
            pair::<i32, i32>::__Cr_new_piecewise_construct_t_T_tuple_213_38b11(
                piecewise_construct,
                __Cr_forward_as_tuple_T_1154_3845f::<*const i32>(k),
                forward_as_tuple(),
            ),
        );
        (*leaf).base.num_keys = count.wrapping_add(1) as u16;
        res
    }

    #[inline]
    pub unsafe fn InsertIntoNonFullLeaf_i32_ref(
        leaf: *mut KnaMap_i32_i32_LeafNode,
        pos: usize,
        k: *const i32,
        args: *mut i32,
    ) -> *mut pair<i32, i32> {
        let entries = KnaMap_i32_i32_LeafNode::entries(leaf);
        let count = (*leaf).base.num_keys as usize;
        if pos < count {
            rt::new_at(entries.add(count), *entries.add(count.wrapping_sub(1)));
            let mut i = count.wrapping_sub(1);
            while i > pos {
                pair::<i32, i32>::__Cr_op_assign_T_a1b69(entries.add(i), entries.add(i.wrapping_sub(1)));
                i = i.wrapping_sub(1);
            }
        }
        let res = rt::new_at(
            entries.add(pos),
            pair::<i32, i32>::__Cr_new_piecewise_construct_t_T_T_213_099e1(
                piecewise_construct,
                __Cr_forward_as_tuple_T_1154_3845f::<*const i32>(k),
                __Cr_forward_as_tuple_T_1154_3845f::<*mut i32>(args),
            ),
        );
        (*leaf).base.num_keys = count.wrapping_add(1) as u16;
        res
    }

    #[inline]
    pub unsafe fn InsertImpl(this: *mut Self, k: *const i32) -> pair_pair_i32_i32_ptr_bool {
        if (*this).root_.is_null() {
            let mut leaf = Self::AllocLeaf(this);
            let res = Self::InsertIntoNonFullLeaf(leaf, 0, k);
            (*this).root_ = leaf as *mut KnaMap_TreeNodeBase<i32, i32>;
            (*this).size_ = 1;
            return pair_pair_i32_i32_ptr_bool::__Cr_new_T_T_155_a811d(res, true);
        }
        rt::local!(path, [KnaMap_i32_i32_PathEntry; kMaxDepth]);
        let mut depth: usize = 0;
        let mut curr = (*this).root_;
        while !(*curr).is_leaf {
            let internal = curr as *mut maglev_KnaMap_InternalNode_aa5d7<i32, i32>;
            let idx = Self::FindChildIndex(internal, k);
            *(path as *mut KnaMap_i32_i32_PathEntry).add(depth) =
                KnaMap_i32_i32_PathEntry { parent: internal, child_idx: idx as u16, _of: std::marker::PhantomData };
            depth = depth.wrapping_add(1);
            curr = *(&raw mut (*internal).children as *mut *mut KnaMap_TreeNodeBase<i32, i32>).add(idx);
        }
        let mut leaf = curr as *mut KnaMap_i32_i32_LeafNode;
        let pos = Self::LowerBound(leaf, k);
        leaf = Self::UnsharePathToLeaf(this, path as *mut KnaMap_i32_i32_PathEntry, depth, leaf);
        if pos < (*leaf).base.num_keys as usize && *KnaMap_i32_i32_LeafNode::key(leaf, pos) == *k {
            return pair_pair_i32_i32_ptr_bool::__Cr_new_T_T_155_a811d(
                KnaMap_i32_i32_LeafNode::entries(leaf).add(pos),
                false,
            );
        }
        (*this).size_ = (*this).size_.wrapping_add(1);
        if (*leaf).base.num_keys < 8 {
            return pair_pair_i32_i32_ptr_bool::__Cr_new_T_T_155_a811d(Self::InsertIntoNonFullLeaf(leaf, pos, k), true);
        }
        // Split full leaf into `leaf` (left) and `right`.
        let right = Self::AllocLeaf(this);
        let left_entries = KnaMap_i32_i32_LeafNode::entries(leaf);
        let right_entries = KnaMap_i32_i32_LeafNode::entries(right);
        let inserted_ptr: *mut pair<i32, i32> = if pos <= crate::src::maglev::maglev_kna_map::kMinKeys {
            for i in 0..crate::src::maglev::maglev_kna_map::kMinKeys {
                rt::new_at(
                    right_entries.add(i),
                    *left_entries.add(crate::src::maglev::maglev_kna_map::kMinKeys.wrapping_add(i)),
                );
            }
            (*right).base.num_keys = crate::src::maglev::maglev_kna_map::kMinKeys as u16;
            (*leaf).base.num_keys = crate::src::maglev::maglev_kna_map::kMinKeys as u16;
            Self::InsertIntoNonFullLeaf(leaf, pos, k)
        } else {
            let kSplit = crate::src::maglev::maglev_kna_map::kMinKeys + 1;
            let kRightInitial: usize = 8 - (crate::src::maglev::maglev_kna_map::kMinKeys + 1);
            for i in 0..kRightInitial {
                rt::new_at(right_entries.add(i), *left_entries.add(kSplit.wrapping_add(i)));
            }
            (*leaf).base.num_keys = kSplit as u16;
            (*right).base.num_keys = kRightInitial as u16;
            Self::InsertIntoNonFullLeaf(right, pos.wrapping_sub(kSplit), k)
        };
        let mut up_key = *KnaMap_i32_i32_LeafNode::key(right, 0);
        let mut up_child = right as *mut KnaMap_TreeNodeBase<i32, i32>;
        let mut d = (depth as i32).wrapping_sub(1);
        while d >= 0 {
            {
                let parent = (*(path as *mut KnaMap_i32_i32_PathEntry).offset(d as isize)).parent;
                let idx = (*(path as *mut KnaMap_i32_i32_PathEntry).offset(d as isize)).child_idx as usize;
                let p_count = (*parent).base.num_keys as usize;
                if p_count < 8 {
                    let p_keys = maglev_KnaMap_InternalNode_aa5d7::<i32, i32>::keys(parent);
                    let mut i = p_count;
                    while i > idx {
                        Self::SetKey(parent, i, *p_keys.add(i.wrapping_sub(1)));
                        *(&raw mut (*parent).children as *mut *mut KnaMap_TreeNodeBase<i32, i32>)
                            .add(i.wrapping_add(1)) =
                            *(&raw mut (*parent).children as *mut *mut KnaMap_TreeNodeBase<i32, i32>).add(i);
                        i = i.wrapping_sub(1);
                    }
                    Self::SetKey(parent, idx, up_key);
                    *(&raw mut (*parent).children as *mut *mut KnaMap_TreeNodeBase<i32, i32>)
                        .add(idx.wrapping_add(1)) = up_child;
                    (*parent).base.num_keys = p_count.wrapping_add(1) as u16;
                    return pair_pair_i32_i32_ptr_bool::__Cr_new_T_T_155_a811d(inserted_ptr, true);
                }
                // Split full InternalNode `parent`.
                rt::local!(tmp_keys_buf, rt::Align4<[i8; 36]>);
                let tmp_keys = launder::<*mut i32>(&raw mut (*tmp_keys_buf).0 as *mut i32);
                rt::local!(tmp_children, [*mut KnaMap_TreeNodeBase<i32, i32>; 10]);
                let p_keys = maglev_KnaMap_InternalNode_aa5d7::<i32, i32>::keys(parent) as *const i32;
                for i in 0..idx {
                    rt::new_at(tmp_keys.add(i), *p_keys.add(i));
                    *(tmp_children as *mut *mut KnaMap_TreeNodeBase<i32, i32>).add(i) =
                        *(&raw mut (*parent).children as *mut *mut KnaMap_TreeNodeBase<i32, i32>).add(i);
                }
                *(tmp_children as *mut *mut KnaMap_TreeNodeBase<i32, i32>).add(idx) =
                    *(&raw mut (*parent).children as *mut *mut KnaMap_TreeNodeBase<i32, i32>).add(idx);
                rt::new_at(tmp_keys.add(idx), up_key);
                *(tmp_children as *mut *mut KnaMap_TreeNodeBase<i32, i32>).add(idx.wrapping_add(1)) = up_child;
                for i in idx..8 {
                    rt::new_at(tmp_keys.add(i.wrapping_add(1)), *p_keys.add(i));
                    *(tmp_children as *mut *mut KnaMap_TreeNodeBase<i32, i32>).add(i.wrapping_add(2)) =
                        *(&raw mut (*parent).children as *mut *mut KnaMap_TreeNodeBase<i32, i32>)
                            .add(i.wrapping_add(1));
                }
                (*parent).base.num_keys = crate::src::maglev::maglev_kna_map::kMinKeys as u16;
                for i in 0..crate::src::maglev::maglev_kna_map::kMinKeys {
                    Self::SetKey(parent, i, *tmp_keys.add(i));
                    *(&raw mut (*parent).children as *mut *mut KnaMap_TreeNodeBase<i32, i32>).add(i) =
                        *(tmp_children as *mut *mut KnaMap_TreeNodeBase<i32, i32>).add(i);
                }
                (*parent).children[4] = (*tmp_children)[4];
                let right_internal = Self::AllocInternal(this);
                (*right_internal).base.num_keys = crate::src::maglev::maglev_kna_map::kMinKeys as u16;
                for i in 0..crate::src::maglev::maglev_kna_map::kMinKeys {
                    Self::SetKey(
                        right_internal,
                        i,
                        *tmp_keys.add((crate::src::maglev::maglev_kna_map::kMinKeys + 1).wrapping_add(i)),
                    );
                    *(&raw mut (*right_internal).children as *mut *mut KnaMap_TreeNodeBase<i32, i32>).add(i) =
                        *(tmp_children as *mut *mut KnaMap_TreeNodeBase<i32, i32>)
                            .add((crate::src::maglev::maglev_kna_map::kMinKeys + 1).wrapping_add(i));
                }
                (*right_internal).children[4] = (*tmp_children)[9];
                up_key = *tmp_keys.add(crate::src::maglev::maglev_kna_map::kMinKeys);
                up_child = right_internal as *mut KnaMap_TreeNodeBase<i32, i32>;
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
        (*this).root_ = new_root as *mut KnaMap_TreeNodeBase<i32, i32>;
        pair_pair_i32_i32_ptr_bool::__Cr_new_T_T_155_a811d(inserted_ptr, true)
    }

    #[inline]
    pub unsafe fn maglev_InsertImpl_i32_ref_i32_ref_i32_ref_1098_6b6a9(
        this: *mut Self,
        k: *const i32,
        args: *const i32,
    ) -> pair_pair_i32_i32_ptr_bool {
        if (*this).root_.is_null() {
            let mut leaf = Self::AllocLeaf(this);
            let res = Self::maglev_InsertIntoNonFullLeaf_LeafNode_ptr_usize_T_T_1078_a4f2d(leaf, 0, k, args);
            (*this).root_ = leaf as *mut KnaMap_TreeNodeBase<i32, i32>;
            (*this).size_ = 1;
            return pair_pair_i32_i32_ptr_bool::__Cr_new_T_T_155_a811d(res, true);
        }
        rt::local!(path, [KnaMap_i32_i32_PathEntry; kMaxDepth]);
        let mut depth: usize = 0;
        let mut curr = (*this).root_;
        while !(*curr).is_leaf {
            let internal = curr as *mut maglev_KnaMap_InternalNode_aa5d7<i32, i32>;
            let idx = Self::FindChildIndex(internal, k);
            *(path as *mut KnaMap_i32_i32_PathEntry).add(depth) =
                KnaMap_i32_i32_PathEntry { parent: internal, child_idx: idx as u16, _of: std::marker::PhantomData };
            depth = depth.wrapping_add(1);
            curr = *(&raw mut (*internal).children as *mut *mut KnaMap_TreeNodeBase<i32, i32>).add(idx);
        }
        let mut leaf = curr as *mut KnaMap_i32_i32_LeafNode;
        let pos = Self::LowerBound(leaf, k);
        leaf = Self::UnsharePathToLeaf(this, path as *mut KnaMap_i32_i32_PathEntry, depth, leaf);
        if pos < (*leaf).base.num_keys as usize && *KnaMap_i32_i32_LeafNode::key(leaf, pos) == *k {
            return pair_pair_i32_i32_ptr_bool::__Cr_new_T_T_155_a811d(
                KnaMap_i32_i32_LeafNode::entries(leaf).add(pos),
                false,
            );
        }
        (*this).size_ = (*this).size_.wrapping_add(1);
        if (*leaf).base.num_keys < 8 {
            return pair_pair_i32_i32_ptr_bool::__Cr_new_T_T_155_a811d(
                Self::maglev_InsertIntoNonFullLeaf_LeafNode_ptr_usize_T_T_1078_a4f2d(leaf, pos, k, args),
                true,
            );
        }
        // Split full leaf into `leaf` (left) and `right`.
        let right = Self::AllocLeaf(this);
        let left_entries = KnaMap_i32_i32_LeafNode::entries(leaf);
        let right_entries = KnaMap_i32_i32_LeafNode::entries(right);
        let inserted_ptr: *mut pair<i32, i32> = if pos <= crate::src::maglev::maglev_kna_map::kMinKeys {
            for i in 0..crate::src::maglev::maglev_kna_map::kMinKeys {
                rt::new_at(
                    right_entries.add(i),
                    *left_entries.add(crate::src::maglev::maglev_kna_map::kMinKeys.wrapping_add(i)),
                );
            }
            (*right).base.num_keys = crate::src::maglev::maglev_kna_map::kMinKeys as u16;
            (*leaf).base.num_keys = crate::src::maglev::maglev_kna_map::kMinKeys as u16;
            Self::maglev_InsertIntoNonFullLeaf_LeafNode_ptr_usize_T_T_1078_a4f2d(leaf, pos, k, args)
        } else {
            let kSplit = crate::src::maglev::maglev_kna_map::kMinKeys + 1;
            let kRightInitial: usize = 8 - (crate::src::maglev::maglev_kna_map::kMinKeys + 1);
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
        let mut up_key = *KnaMap_i32_i32_LeafNode::key(right, 0);
        let mut up_child = right as *mut KnaMap_TreeNodeBase<i32, i32>;
        let mut d = (depth as i32).wrapping_sub(1);
        while d >= 0 {
            {
                let parent = (*(path as *mut KnaMap_i32_i32_PathEntry).offset(d as isize)).parent;
                let idx = (*(path as *mut KnaMap_i32_i32_PathEntry).offset(d as isize)).child_idx as usize;
                let p_count = (*parent).base.num_keys as usize;
                if p_count < 8 {
                    let p_keys = maglev_KnaMap_InternalNode_aa5d7::<i32, i32>::keys(parent);
                    let mut i = p_count;
                    while i > idx {
                        Self::SetKey(parent, i, *p_keys.add(i.wrapping_sub(1)));
                        *(&raw mut (*parent).children as *mut *mut KnaMap_TreeNodeBase<i32, i32>)
                            .add(i.wrapping_add(1)) =
                            *(&raw mut (*parent).children as *mut *mut KnaMap_TreeNodeBase<i32, i32>).add(i);
                        i = i.wrapping_sub(1);
                    }
                    Self::SetKey(parent, idx, up_key);
                    *(&raw mut (*parent).children as *mut *mut KnaMap_TreeNodeBase<i32, i32>)
                        .add(idx.wrapping_add(1)) = up_child;
                    (*parent).base.num_keys = p_count.wrapping_add(1) as u16;
                    return pair_pair_i32_i32_ptr_bool::__Cr_new_T_T_155_a811d(inserted_ptr, true);
                }
                // Split full InternalNode `parent`.
                rt::local!(tmp_keys_buf, rt::Align4<[i8; 36]>);
                let tmp_keys = launder::<*mut i32>(&raw mut (*tmp_keys_buf).0 as *mut i32);
                rt::local!(tmp_children, [*mut KnaMap_TreeNodeBase<i32, i32>; 10]);
                let p_keys = maglev_KnaMap_InternalNode_aa5d7::<i32, i32>::keys(parent) as *const i32;
                for i in 0..idx {
                    rt::new_at(tmp_keys.add(i), *p_keys.add(i));
                    *(tmp_children as *mut *mut KnaMap_TreeNodeBase<i32, i32>).add(i) =
                        *(&raw mut (*parent).children as *mut *mut KnaMap_TreeNodeBase<i32, i32>).add(i);
                }
                *(tmp_children as *mut *mut KnaMap_TreeNodeBase<i32, i32>).add(idx) =
                    *(&raw mut (*parent).children as *mut *mut KnaMap_TreeNodeBase<i32, i32>).add(idx);
                rt::new_at(tmp_keys.add(idx), up_key);
                *(tmp_children as *mut *mut KnaMap_TreeNodeBase<i32, i32>).add(idx.wrapping_add(1)) = up_child;
                for i in idx..8 {
                    rt::new_at(tmp_keys.add(i.wrapping_add(1)), *p_keys.add(i));
                    *(tmp_children as *mut *mut KnaMap_TreeNodeBase<i32, i32>).add(i.wrapping_add(2)) =
                        *(&raw mut (*parent).children as *mut *mut KnaMap_TreeNodeBase<i32, i32>)
                            .add(i.wrapping_add(1));
                }
                (*parent).base.num_keys = crate::src::maglev::maglev_kna_map::kMinKeys as u16;
                for i in 0..crate::src::maglev::maglev_kna_map::kMinKeys {
                    Self::SetKey(parent, i, *tmp_keys.add(i));
                    *(&raw mut (*parent).children as *mut *mut KnaMap_TreeNodeBase<i32, i32>).add(i) =
                        *(tmp_children as *mut *mut KnaMap_TreeNodeBase<i32, i32>).add(i);
                }
                (*parent).children[4] = (*tmp_children)[4];
                let right_internal = Self::AllocInternal(this);
                (*right_internal).base.num_keys = crate::src::maglev::maglev_kna_map::kMinKeys as u16;
                for i in 0..crate::src::maglev::maglev_kna_map::kMinKeys {
                    Self::SetKey(
                        right_internal,
                        i,
                        *tmp_keys.add((crate::src::maglev::maglev_kna_map::kMinKeys + 1).wrapping_add(i)),
                    );
                    *(&raw mut (*right_internal).children as *mut *mut KnaMap_TreeNodeBase<i32, i32>).add(i) =
                        *(tmp_children as *mut *mut KnaMap_TreeNodeBase<i32, i32>)
                            .add((crate::src::maglev::maglev_kna_map::kMinKeys + 1).wrapping_add(i));
                }
                (*right_internal).children[4] = (*tmp_children)[9];
                up_key = *tmp_keys.add(crate::src::maglev::maglev_kna_map::kMinKeys);
                up_child = right_internal as *mut KnaMap_TreeNodeBase<i32, i32>;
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
        (*this).root_ = new_root as *mut KnaMap_TreeNodeBase<i32, i32>;
        pair_pair_i32_i32_ptr_bool::__Cr_new_T_T_155_a811d(inserted_ptr, true)
    }

    #[inline]
    pub unsafe fn maglev_InsertImpl_i32_ref_i32_ref_i32_ref_1098_c7f32(
        this: *mut Self,
        k: *const i32,
        args: *mut i32,
    ) -> pair_pair_i32_i32_ptr_bool {
        if (*this).root_.is_null() {
            let mut leaf = Self::AllocLeaf(this);
            let res = Self::InsertIntoNonFullLeaf_i32_ref(leaf, 0, k, args);
            (*this).root_ = leaf as *mut KnaMap_TreeNodeBase<i32, i32>;
            (*this).size_ = 1;
            return pair_pair_i32_i32_ptr_bool::__Cr_new_T_T_155_a811d(res, true);
        }
        rt::local!(path, [KnaMap_i32_i32_PathEntry; kMaxDepth]);
        let mut depth: usize = 0;
        let mut curr = (*this).root_;
        while !(*curr).is_leaf {
            let internal = curr as *mut maglev_KnaMap_InternalNode_aa5d7<i32, i32>;
            let idx = Self::FindChildIndex(internal, k);
            *(path as *mut KnaMap_i32_i32_PathEntry).add(depth) =
                KnaMap_i32_i32_PathEntry { parent: internal, child_idx: idx as u16, _of: std::marker::PhantomData };
            depth = depth.wrapping_add(1);
            curr = *(&raw mut (*internal).children as *mut *mut KnaMap_TreeNodeBase<i32, i32>).add(idx);
        }
        let mut leaf = curr as *mut KnaMap_i32_i32_LeafNode;
        let pos = Self::LowerBound(leaf, k);
        leaf = Self::UnsharePathToLeaf(this, path as *mut KnaMap_i32_i32_PathEntry, depth, leaf);
        if pos < (*leaf).base.num_keys as usize && *KnaMap_i32_i32_LeafNode::key(leaf, pos) == *k {
            return pair_pair_i32_i32_ptr_bool::__Cr_new_T_T_155_a811d(
                KnaMap_i32_i32_LeafNode::entries(leaf).add(pos),
                false,
            );
        }
        (*this).size_ = (*this).size_.wrapping_add(1);
        if (*leaf).base.num_keys < 8 {
            return pair_pair_i32_i32_ptr_bool::__Cr_new_T_T_155_a811d(
                Self::InsertIntoNonFullLeaf_i32_ref(leaf, pos, k, args),
                true,
            );
        }
        // Split full leaf into `leaf` (left) and `right`.
        let right = Self::AllocLeaf(this);
        let left_entries = KnaMap_i32_i32_LeafNode::entries(leaf);
        let right_entries = KnaMap_i32_i32_LeafNode::entries(right);
        let inserted_ptr: *mut pair<i32, i32> = if pos <= crate::src::maglev::maglev_kna_map::kMinKeys {
            for i in 0..crate::src::maglev::maglev_kna_map::kMinKeys {
                rt::new_at(
                    right_entries.add(i),
                    *left_entries.add(crate::src::maglev::maglev_kna_map::kMinKeys.wrapping_add(i)),
                );
            }
            (*right).base.num_keys = crate::src::maglev::maglev_kna_map::kMinKeys as u16;
            (*leaf).base.num_keys = crate::src::maglev::maglev_kna_map::kMinKeys as u16;
            Self::InsertIntoNonFullLeaf_i32_ref(leaf, pos, k, args)
        } else {
            let kSplit = crate::src::maglev::maglev_kna_map::kMinKeys + 1;
            let kRightInitial: usize = 8 - (crate::src::maglev::maglev_kna_map::kMinKeys + 1);
            for i in 0..kRightInitial {
                rt::new_at(right_entries.add(i), *left_entries.add(kSplit.wrapping_add(i)));
            }
            (*leaf).base.num_keys = kSplit as u16;
            (*right).base.num_keys = kRightInitial as u16;
            Self::InsertIntoNonFullLeaf_i32_ref(right, pos.wrapping_sub(kSplit), k, args)
        };
        let mut up_key = *KnaMap_i32_i32_LeafNode::key(right, 0);
        let mut up_child = right as *mut KnaMap_TreeNodeBase<i32, i32>;
        let mut d = (depth as i32).wrapping_sub(1);
        while d >= 0 {
            {
                let parent = (*(path as *mut KnaMap_i32_i32_PathEntry).offset(d as isize)).parent;
                let idx = (*(path as *mut KnaMap_i32_i32_PathEntry).offset(d as isize)).child_idx as usize;
                let p_count = (*parent).base.num_keys as usize;
                if p_count < 8 {
                    let p_keys = maglev_KnaMap_InternalNode_aa5d7::<i32, i32>::keys(parent);
                    let mut i = p_count;
                    while i > idx {
                        Self::SetKey(parent, i, *p_keys.add(i.wrapping_sub(1)));
                        *(&raw mut (*parent).children as *mut *mut KnaMap_TreeNodeBase<i32, i32>)
                            .add(i.wrapping_add(1)) =
                            *(&raw mut (*parent).children as *mut *mut KnaMap_TreeNodeBase<i32, i32>).add(i);
                        i = i.wrapping_sub(1);
                    }
                    Self::SetKey(parent, idx, up_key);
                    *(&raw mut (*parent).children as *mut *mut KnaMap_TreeNodeBase<i32, i32>)
                        .add(idx.wrapping_add(1)) = up_child;
                    (*parent).base.num_keys = p_count.wrapping_add(1) as u16;
                    return pair_pair_i32_i32_ptr_bool::__Cr_new_T_T_155_a811d(inserted_ptr, true);
                }
                // Split full InternalNode `parent`.
                rt::local!(tmp_keys_buf, rt::Align4<[i8; 36]>);
                let tmp_keys = launder::<*mut i32>(&raw mut (*tmp_keys_buf).0 as *mut i32);
                rt::local!(tmp_children, [*mut KnaMap_TreeNodeBase<i32, i32>; 10]);
                let p_keys = maglev_KnaMap_InternalNode_aa5d7::<i32, i32>::keys(parent) as *const i32;
                for i in 0..idx {
                    rt::new_at(tmp_keys.add(i), *p_keys.add(i));
                    *(tmp_children as *mut *mut KnaMap_TreeNodeBase<i32, i32>).add(i) =
                        *(&raw mut (*parent).children as *mut *mut KnaMap_TreeNodeBase<i32, i32>).add(i);
                }
                *(tmp_children as *mut *mut KnaMap_TreeNodeBase<i32, i32>).add(idx) =
                    *(&raw mut (*parent).children as *mut *mut KnaMap_TreeNodeBase<i32, i32>).add(idx);
                rt::new_at(tmp_keys.add(idx), up_key);
                *(tmp_children as *mut *mut KnaMap_TreeNodeBase<i32, i32>).add(idx.wrapping_add(1)) = up_child;
                for i in idx..8 {
                    rt::new_at(tmp_keys.add(i.wrapping_add(1)), *p_keys.add(i));
                    *(tmp_children as *mut *mut KnaMap_TreeNodeBase<i32, i32>).add(i.wrapping_add(2)) =
                        *(&raw mut (*parent).children as *mut *mut KnaMap_TreeNodeBase<i32, i32>)
                            .add(i.wrapping_add(1));
                }
                (*parent).base.num_keys = crate::src::maglev::maglev_kna_map::kMinKeys as u16;
                for i in 0..crate::src::maglev::maglev_kna_map::kMinKeys {
                    Self::SetKey(parent, i, *tmp_keys.add(i));
                    *(&raw mut (*parent).children as *mut *mut KnaMap_TreeNodeBase<i32, i32>).add(i) =
                        *(tmp_children as *mut *mut KnaMap_TreeNodeBase<i32, i32>).add(i);
                }
                (*parent).children[4] = (*tmp_children)[4];
                let right_internal = Self::AllocInternal(this);
                (*right_internal).base.num_keys = crate::src::maglev::maglev_kna_map::kMinKeys as u16;
                for i in 0..crate::src::maglev::maglev_kna_map::kMinKeys {
                    Self::SetKey(
                        right_internal,
                        i,
                        *tmp_keys.add((crate::src::maglev::maglev_kna_map::kMinKeys + 1).wrapping_add(i)),
                    );
                    *(&raw mut (*right_internal).children as *mut *mut KnaMap_TreeNodeBase<i32, i32>).add(i) =
                        *(tmp_children as *mut *mut KnaMap_TreeNodeBase<i32, i32>)
                            .add((crate::src::maglev::maglev_kna_map::kMinKeys + 1).wrapping_add(i));
                }
                (*right_internal).children[4] = (*tmp_children)[9];
                up_key = *tmp_keys.add(crate::src::maglev::maglev_kna_map::kMinKeys);
                up_child = right_internal as *mut KnaMap_TreeNodeBase<i32, i32>;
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
        (*this).root_ = new_root as *mut KnaMap_TreeNodeBase<i32, i32>;
        pair_pair_i32_i32_ptr_bool::__Cr_new_T_T_155_a811d(inserted_ptr, true)
    }

    #[inline]
    pub unsafe fn InsertImpl_i32(this: *mut Self, k: *const i32, args: *mut i32) -> pair_pair_i32_i32_ptr_bool {
        if (*this).root_.is_null() {
            let mut leaf = Self::AllocLeaf(this);
            let res = Self::maglev_InsertIntoNonFullLeaf_LeafNode_ptr_usize_T_T_1078_85991(leaf, 0, k, args);
            (*this).root_ = leaf as *mut KnaMap_TreeNodeBase<i32, i32>;
            (*this).size_ = 1;
            return pair_pair_i32_i32_ptr_bool::__Cr_new_T_T_155_a811d(res, true);
        }
        rt::local!(path, [KnaMap_i32_i32_PathEntry; kMaxDepth]);
        let mut depth: usize = 0;
        let mut curr = (*this).root_;
        while !(*curr).is_leaf {
            let internal = curr as *mut maglev_KnaMap_InternalNode_aa5d7<i32, i32>;
            let idx = Self::FindChildIndex(internal, k);
            *(path as *mut KnaMap_i32_i32_PathEntry).add(depth) =
                KnaMap_i32_i32_PathEntry { parent: internal, child_idx: idx as u16, _of: std::marker::PhantomData };
            depth = depth.wrapping_add(1);
            curr = *(&raw mut (*internal).children as *mut *mut KnaMap_TreeNodeBase<i32, i32>).add(idx);
        }
        let mut leaf = curr as *mut KnaMap_i32_i32_LeafNode;
        let pos = Self::LowerBound(leaf, k);
        leaf = Self::UnsharePathToLeaf(this, path as *mut KnaMap_i32_i32_PathEntry, depth, leaf);
        if pos < (*leaf).base.num_keys as usize && *KnaMap_i32_i32_LeafNode::key(leaf, pos) == *k {
            return pair_pair_i32_i32_ptr_bool::__Cr_new_T_T_155_a811d(
                KnaMap_i32_i32_LeafNode::entries(leaf).add(pos),
                false,
            );
        }
        (*this).size_ = (*this).size_.wrapping_add(1);
        if (*leaf).base.num_keys < 8 {
            return pair_pair_i32_i32_ptr_bool::__Cr_new_T_T_155_a811d(
                Self::maglev_InsertIntoNonFullLeaf_LeafNode_ptr_usize_T_T_1078_85991(leaf, pos, k, args),
                true,
            );
        }
        // Split full leaf into `leaf` (left) and `right`.
        let right = Self::AllocLeaf(this);
        let left_entries = KnaMap_i32_i32_LeafNode::entries(leaf);
        let right_entries = KnaMap_i32_i32_LeafNode::entries(right);
        let inserted_ptr: *mut pair<i32, i32> = if pos <= crate::src::maglev::maglev_kna_map::kMinKeys {
            for i in 0..crate::src::maglev::maglev_kna_map::kMinKeys {
                rt::new_at(
                    right_entries.add(i),
                    *left_entries.add(crate::src::maglev::maglev_kna_map::kMinKeys.wrapping_add(i)),
                );
            }
            (*right).base.num_keys = crate::src::maglev::maglev_kna_map::kMinKeys as u16;
            (*leaf).base.num_keys = crate::src::maglev::maglev_kna_map::kMinKeys as u16;
            Self::maglev_InsertIntoNonFullLeaf_LeafNode_ptr_usize_T_T_1078_85991(leaf, pos, k, args)
        } else {
            let kSplit = crate::src::maglev::maglev_kna_map::kMinKeys + 1;
            let kRightInitial: usize = 8 - (crate::src::maglev::maglev_kna_map::kMinKeys + 1);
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
        let mut up_key = *KnaMap_i32_i32_LeafNode::key(right, 0);
        let mut up_child = right as *mut KnaMap_TreeNodeBase<i32, i32>;
        let mut d = (depth as i32).wrapping_sub(1);
        while d >= 0 {
            {
                let parent = (*(path as *mut KnaMap_i32_i32_PathEntry).offset(d as isize)).parent;
                let idx = (*(path as *mut KnaMap_i32_i32_PathEntry).offset(d as isize)).child_idx as usize;
                let p_count = (*parent).base.num_keys as usize;
                if p_count < 8 {
                    let p_keys = maglev_KnaMap_InternalNode_aa5d7::<i32, i32>::keys(parent);
                    let mut i = p_count;
                    while i > idx {
                        Self::SetKey(parent, i, *p_keys.add(i.wrapping_sub(1)));
                        *(&raw mut (*parent).children as *mut *mut KnaMap_TreeNodeBase<i32, i32>)
                            .add(i.wrapping_add(1)) =
                            *(&raw mut (*parent).children as *mut *mut KnaMap_TreeNodeBase<i32, i32>).add(i);
                        i = i.wrapping_sub(1);
                    }
                    Self::SetKey(parent, idx, up_key);
                    *(&raw mut (*parent).children as *mut *mut KnaMap_TreeNodeBase<i32, i32>)
                        .add(idx.wrapping_add(1)) = up_child;
                    (*parent).base.num_keys = p_count.wrapping_add(1) as u16;
                    return pair_pair_i32_i32_ptr_bool::__Cr_new_T_T_155_a811d(inserted_ptr, true);
                }
                // Split full InternalNode `parent`.
                rt::local!(tmp_keys_buf, rt::Align4<[i8; 36]>);
                let tmp_keys = launder::<*mut i32>(&raw mut (*tmp_keys_buf).0 as *mut i32);
                rt::local!(tmp_children, [*mut KnaMap_TreeNodeBase<i32, i32>; 10]);
                let p_keys = maglev_KnaMap_InternalNode_aa5d7::<i32, i32>::keys(parent) as *const i32;
                for i in 0..idx {
                    rt::new_at(tmp_keys.add(i), *p_keys.add(i));
                    *(tmp_children as *mut *mut KnaMap_TreeNodeBase<i32, i32>).add(i) =
                        *(&raw mut (*parent).children as *mut *mut KnaMap_TreeNodeBase<i32, i32>).add(i);
                }
                *(tmp_children as *mut *mut KnaMap_TreeNodeBase<i32, i32>).add(idx) =
                    *(&raw mut (*parent).children as *mut *mut KnaMap_TreeNodeBase<i32, i32>).add(idx);
                rt::new_at(tmp_keys.add(idx), up_key);
                *(tmp_children as *mut *mut KnaMap_TreeNodeBase<i32, i32>).add(idx.wrapping_add(1)) = up_child;
                for i in idx..8 {
                    rt::new_at(tmp_keys.add(i.wrapping_add(1)), *p_keys.add(i));
                    *(tmp_children as *mut *mut KnaMap_TreeNodeBase<i32, i32>).add(i.wrapping_add(2)) =
                        *(&raw mut (*parent).children as *mut *mut KnaMap_TreeNodeBase<i32, i32>)
                            .add(i.wrapping_add(1));
                }
                (*parent).base.num_keys = crate::src::maglev::maglev_kna_map::kMinKeys as u16;
                for i in 0..crate::src::maglev::maglev_kna_map::kMinKeys {
                    Self::SetKey(parent, i, *tmp_keys.add(i));
                    *(&raw mut (*parent).children as *mut *mut KnaMap_TreeNodeBase<i32, i32>).add(i) =
                        *(tmp_children as *mut *mut KnaMap_TreeNodeBase<i32, i32>).add(i);
                }
                (*parent).children[4] = (*tmp_children)[4];
                let right_internal = Self::AllocInternal(this);
                (*right_internal).base.num_keys = crate::src::maglev::maglev_kna_map::kMinKeys as u16;
                for i in 0..crate::src::maglev::maglev_kna_map::kMinKeys {
                    Self::SetKey(
                        right_internal,
                        i,
                        *tmp_keys.add((crate::src::maglev::maglev_kna_map::kMinKeys + 1).wrapping_add(i)),
                    );
                    *(&raw mut (*right_internal).children as *mut *mut KnaMap_TreeNodeBase<i32, i32>).add(i) =
                        *(tmp_children as *mut *mut KnaMap_TreeNodeBase<i32, i32>)
                            .add((crate::src::maglev::maglev_kna_map::kMinKeys + 1).wrapping_add(i));
                }
                (*right_internal).children[4] = (*tmp_children)[9];
                up_key = *tmp_keys.add(crate::src::maglev::maglev_kna_map::kMinKeys);
                up_child = right_internal as *mut KnaMap_TreeNodeBase<i32, i32>;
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
        (*this).root_ = new_root as *mut KnaMap_TreeNodeBase<i32, i32>;
        pair_pair_i32_i32_ptr_bool::__Cr_new_T_T_155_a811d(inserted_ptr, true)
    }

    #[inline]
    pub unsafe fn MutateValuesRec_Lambda(
        this: *mut Self,
        curr: *mut KnaMap_TreeNodeBase<i32, i32>,
        path: *mut KnaMap_i32_i32_PathEntry,
        depth: usize,
        mut path_unshared: bool,
        fn_: *mut KnaMapTest_RunRandomizedDifferentialAgainstStdMap_Lambda_221<Self>,
    ) {
        if (*curr).is_leaf {
            let mut leaf = curr as *mut KnaMap_i32_i32_LeafNode;
            let mut unshared = path_unshared && (*leaf).base.ref_count == 1;
            let mut i: usize = 0;
            let n = (*leaf).base.num_keys as usize;
            while i < n {
                'next: {
                    if !unshared {
                        let mut temp_val = *KnaMap_i32_i32_LeafNode::value(leaf, i);
                        KnaMapTest_RunRandomizedDifferentialAgainstStdMap_Lambda_221::<Self>::call(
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
                    KnaMapTest_RunRandomizedDifferentialAgainstStdMap_Lambda_221::<Self>::call(
                        fn_,
                        *KnaMap_i32_i32_LeafNode::key(leaf, i),
                        KnaMap_i32_i32_LeafNode::value(leaf, i),
                    );
                }
                i = i.wrapping_add(1);
            }
            return;
        }
        let mut internal = curr as *mut maglev_KnaMap_InternalNode_aa5d7<i32, i32>;
        let count = (*internal).base.num_keys as usize;
        let mut i: usize = 0;
        while i <= count {
            *path.add(depth) =
                KnaMap_i32_i32_PathEntry { parent: internal, child_idx: i as u16, _of: std::marker::PhantomData };
            Self::MutateValuesRec_Lambda(
                this,
                *(&raw mut (*internal).children as *mut *mut KnaMap_TreeNodeBase<i32, i32>).add(i),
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

impl maglev_KnaMap_a6f8b<u32, MockAvailableExpression> {
    #[inline]
    pub unsafe fn contains_u32_ref(this: *const Self, k: *const u32) -> bool {
        !Self::FindEntry_u32_ref(this, k).is_null()
    }

    #[inline]
    pub unsafe fn op_index_u32_ref(this: *mut Self, k: *const u32) -> *mut MockAvailableExpression {
        &raw mut (*Self::InsertImpl_u32_ref(this, k).first).second
    }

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
            Self::maglev_clear_a8609(this);
            return;
        }
        if Self::IsSharedWith(this, rhs) && Self::maglev_CanSkipSharedRange_1_0_const_iterator_Lambda_const_iterator_const_iterator_Lambda_ref_804_0cac1(Self::begin(this), Self::end(this), merge) {
            return;
        }
        let mut rhs_it = Self::begin(rhs);
        let mut rhs_end = Self::end(rhs);
        let mut eval_entry = maglev_KnaMap_u32_MockAvailableExpression_4_DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_Lambda_551_722f1 { merge, _of: std::marker::PhantomData };
        let process_leaf = maglev_KnaMap_u32_MockAvailableExpression_4_DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_Lambda_567_ed913 { rhs_it: &raw mut rhs_it, rhs_end: &raw mut rhs_end, eval_entry: &raw mut eval_entry, keep_lhs_only, _of: std::marker::PhantomData };
        if (*(*this).root_).is_leaf {
            let mut leaf = (*this).root_ as *mut KnaMap_u32_MockAvailableExpression_4_LeafNode;
            let old_count = (*leaf).base.num_keys as usize;
            let write_idx = maglev_KnaMap_u32_MockAvailableExpression_4_DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_Lambda_567_ed913::maglev_call_Lambda_LeafNode_ptr_ref_bool_Lambda_ref_const_567_72bf5(&raw const process_leaf, &raw mut leaf, (*leaf).base.ref_count == 1, &mut maglev_KnaMap_u32_MockAvailableExpression_4_DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_Lambda_638_79bd2 { this_: this, _of: std::marker::PhantomData });
            if write_idx == old_count {
                return;
            }
            if write_idx == 0 {
                Self::maglev_Release_TreeNodeBase_ptr_0c62f(this, (*this).root_);
                (*this).root_ = std::ptr::null_mut::<KnaMap_u32_MockAvailableExpression_4_TreeNodeBase>();
                (*this).size_ = 0;
                return;
            }
            (*leaf).base.num_keys = write_idx as u16;
            (*this).size_ = write_idx as u32;
            return;
        }
        rt::local!(old_leaves, base_SmallVector_LeafNode_ptr_64_e3e59);
        base_SmallVector_LeafNode_ptr_64_e3e59::ctor::<{ base_kInlineSize_092cb }>(old_leaves);
        let _old_leaves = rt::guard(old_leaves);
        Self::CollectLeaves((*this).root_, old_leaves);
        rt::local!(out_leaves, base_SmallVector_LeafNode_ptr_64_e3e59);
        base_SmallVector_LeafNode_ptr_64_e3e59::ctor::<{ base_kInlineSize_092cb }>(out_leaves);
        let _out_leaves = rt::guard(out_leaves);
        let mut tree_detached = false;
        let mut leaf_idx: usize = 0;
        let mut ensure_detached = maglev_KnaMap_u32_MockAvailableExpression_4_DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_Lambda_662_50684 { tree_detached: &raw mut tree_detached, old_leaves, this_: this, out_leaves, leaf_idx: &raw mut leaf_idx, _of: std::marker::PhantomData };
        let mut new_total_size: usize = 0;
        while leaf_idx < base_SmallVector_LeafNode_ptr_64_e3e59::size(old_leaves) {
            'next: {
                let mut leaf = *base_SmallVector_LeafNode_ptr_64_e3e59::op_index(old_leaves, leaf_idx);
                let old_count = (*leaf).base.num_keys as usize;
                let first_k = KnaMap_u32_MockAvailableExpression_4_LeafNode::key(leaf, 0);
                while KnaMap_u32_MockAvailableExpression_4_const_iterator::op_ne(&raw const rhs_it, &raw const rhs_end)
                    && (*KnaMap_u32_MockAvailableExpression_4_const_iterator::op_arrow(&raw const rhs_it)).first
                        < *first_k
                {
                    KnaMap_u32_MockAvailableExpression_4_const_iterator::maglev_op_inc_12c3b(&raw mut rhs_it);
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
                    KnaMap_u32_MockAvailableExpression_4_const_iterator::maglev_SkipCurrentLeaf_a061f(&raw mut rhs_it);
                    new_total_size = new_total_size.wrapping_add(old_count);
                    if tree_detached {
                        Self::maglev_AppendOrCoalesceLeaf_SmallVector_LeafNode_ptr_64_ref_LeafNode_ptr_65e15(
                            this, out_leaves, leaf,
                        );
                    }
                    break 'next;
                }
                let write_idx = maglev_KnaMap_u32_MockAvailableExpression_4_DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_Lambda_567_ed913::maglev_call_Lambda_LeafNode_ptr_ref_bool_Lambda_ref_const_567_40c96(&raw const process_leaf, &raw mut leaf, tree_detached && (*leaf).base.ref_count == 1, &mut maglev_KnaMap_u32_MockAvailableExpression_4_DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_Lambda_694_7a864 { ensure_detached: &raw mut ensure_detached, this_: this, _of: std::marker::PhantomData });
                if write_idx == 0 {
                    maglev_KnaMap_u32_MockAvailableExpression_4_DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_Lambda_662_50684::maglev_call_const_4c80d(&raw const ensure_detached);
                    Self::maglev_Release_TreeNodeBase_ptr_0c62f(
                        this,
                        leaf as *mut KnaMap_u32_MockAvailableExpression_4_TreeNodeBase,
                    );
                    break 'next;
                }
                if write_idx < old_count {
                    (*leaf).base.num_keys = write_idx as u16;
                }
                new_total_size = new_total_size.wrapping_add(write_idx);
                if tree_detached {
                    Self::maglev_AppendOrCoalesceLeaf_SmallVector_LeafNode_ptr_64_ref_LeafNode_ptr_65e15(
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
            Self::maglev_clear_a8609(this);
            return;
        }
        if Self::IsSharedWith(this, rhs) && Self::maglev_CanSkipSharedRange_1_0_const_iterator_Lambda_const_iterator_const_iterator_Lambda_ref_804_28d00(Self::begin(this), Self::end(this), merge) {
            return;
        }
        let mut rhs_it = Self::begin(rhs);
        let mut rhs_end = Self::end(rhs);
        let mut eval_entry = maglev_KnaMap_u32_MockAvailableExpression_4_DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_Lambda_551_8f02b { merge, _of: std::marker::PhantomData };
        let process_leaf = maglev_KnaMap_u32_MockAvailableExpression_4_DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_Lambda_567_65a43 { rhs_it: &raw mut rhs_it, rhs_end: &raw mut rhs_end, eval_entry: &raw mut eval_entry, keep_lhs_only, _of: std::marker::PhantomData };
        if (*(*this).root_).is_leaf {
            let mut leaf = (*this).root_ as *mut KnaMap_u32_MockAvailableExpression_4_LeafNode;
            let old_count = (*leaf).base.num_keys as usize;
            let write_idx = maglev_KnaMap_u32_MockAvailableExpression_4_DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_Lambda_567_65a43::maglev_call_Lambda_LeafNode_ptr_ref_bool_Lambda_ref_const_567_cdd6e(&raw const process_leaf, &raw mut leaf, (*leaf).base.ref_count == 1, &mut maglev_KnaMap_u32_MockAvailableExpression_4_DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_Lambda_638_75f22 { this_: this, _of: std::marker::PhantomData });
            if write_idx == old_count {
                return;
            }
            if write_idx == 0 {
                Self::maglev_Release_TreeNodeBase_ptr_0c62f(this, (*this).root_);
                (*this).root_ = std::ptr::null_mut::<KnaMap_u32_MockAvailableExpression_4_TreeNodeBase>();
                (*this).size_ = 0;
                return;
            }
            (*leaf).base.num_keys = write_idx as u16;
            (*this).size_ = write_idx as u32;
            return;
        }
        rt::local!(old_leaves, base_SmallVector_LeafNode_ptr_64_e3e59);
        base_SmallVector_LeafNode_ptr_64_e3e59::ctor::<{ base_kInlineSize_092cb }>(old_leaves);
        let _old_leaves = rt::guard(old_leaves);
        Self::CollectLeaves((*this).root_, old_leaves);
        rt::local!(out_leaves, base_SmallVector_LeafNode_ptr_64_e3e59);
        base_SmallVector_LeafNode_ptr_64_e3e59::ctor::<{ base_kInlineSize_092cb }>(out_leaves);
        let _out_leaves = rt::guard(out_leaves);
        let mut tree_detached = false;
        let mut leaf_idx: usize = 0;
        let mut ensure_detached = maglev_KnaMap_u32_MockAvailableExpression_4_DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_Lambda_662_7c208 { tree_detached: &raw mut tree_detached, old_leaves, this_: this, out_leaves, leaf_idx: &raw mut leaf_idx, _of: std::marker::PhantomData };
        let mut new_total_size: usize = 0;
        while leaf_idx < base_SmallVector_LeafNode_ptr_64_e3e59::size(old_leaves) {
            'next: {
                let mut leaf = *base_SmallVector_LeafNode_ptr_64_e3e59::op_index(old_leaves, leaf_idx);
                let old_count = (*leaf).base.num_keys as usize;
                let first_k = KnaMap_u32_MockAvailableExpression_4_LeafNode::key(leaf, 0);
                while KnaMap_u32_MockAvailableExpression_4_const_iterator::op_ne(&raw const rhs_it, &raw const rhs_end)
                    && (*KnaMap_u32_MockAvailableExpression_4_const_iterator::op_arrow(&raw const rhs_it)).first
                        < *first_k
                {
                    KnaMap_u32_MockAvailableExpression_4_const_iterator::maglev_op_inc_12c3b(&raw mut rhs_it);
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
                    KnaMap_u32_MockAvailableExpression_4_const_iterator::maglev_SkipCurrentLeaf_a061f(&raw mut rhs_it);
                    new_total_size = new_total_size.wrapping_add(old_count);
                    if tree_detached {
                        Self::maglev_AppendOrCoalesceLeaf_SmallVector_LeafNode_ptr_64_ref_LeafNode_ptr_65e15(
                            this, out_leaves, leaf,
                        );
                    }
                    break 'next;
                }
                let write_idx = maglev_KnaMap_u32_MockAvailableExpression_4_DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_Lambda_567_65a43::maglev_call_Lambda_LeafNode_ptr_ref_bool_Lambda_ref_const_567_be646(&raw const process_leaf, &raw mut leaf, tree_detached && (*leaf).base.ref_count == 1, &mut maglev_KnaMap_u32_MockAvailableExpression_4_DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_Lambda_694_4e682 { ensure_detached: &raw mut ensure_detached, this_: this, _of: std::marker::PhantomData });
                if write_idx == 0 {
                    maglev_KnaMap_u32_MockAvailableExpression_4_DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_Lambda_662_7c208::maglev_call_const_4c80d(&raw const ensure_detached);
                    Self::maglev_Release_TreeNodeBase_ptr_0c62f(
                        this,
                        leaf as *mut KnaMap_u32_MockAvailableExpression_4_TreeNodeBase,
                    );
                    break 'next;
                }
                if write_idx < old_count {
                    (*leaf).base.num_keys = write_idx as u16;
                }
                new_total_size = new_total_size.wrapping_add(write_idx);
                if tree_detached {
                    Self::maglev_AppendOrCoalesceLeaf_SmallVector_LeafNode_ptr_64_ref_LeafNode_ptr_65e15(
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
    pub unsafe fn CanSkipSharedRange_1_0_fc71(
        first: *mut pair<u32, MockAvailableExpression>,
        last: *mut pair<u32, MockAvailableExpression>,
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
        first: *mut pair<u32, MockAvailableExpression>,
        last: *mut pair<u32, MockAvailableExpression>,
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
            KnaMap_u32_MockAvailableExpression_4_const_iterator::maglev_op_inc_12c3b(&raw mut it);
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
            KnaMap_u32_MockAvailableExpression_4_const_iterator::maglev_op_inc_12c3b(&raw mut it);
        }
        true
    }

    #[inline]
    pub unsafe fn ValueEquals_MockAvailableExpression_ref(
        a: MockAvailableExpression,
        b: MockAvailableExpression,
    ) -> bool {
        a.op_eq(b)
    }

    #[inline]
    pub unsafe fn FindChildIndex_u32_ref(
        node: *const maglev_KnaMap_InternalNode_a30cf<u32, MockAvailableExpression>,
        k: *const u32,
    ) -> usize {
        let mut i: usize = 0;
        let count = (*node).base.num_keys as usize;
        let keys = maglev_KnaMap_InternalNode_a30cf::<u32, MockAvailableExpression>::keys_const(node);
        while i < count && *k >= *keys.add(i) {
            i = i.wrapping_add(1);
        }
        i
    }

    #[inline]
    pub unsafe fn LowerBound_u32_ref(
        leaf: *const KnaMap_u32_MockAvailableExpression_4_LeafNode,
        k: *const u32,
    ) -> usize {
        let mut i: usize = 0;
        let count = (*leaf).base.num_keys as usize;
        let entries = KnaMap_u32_MockAvailableExpression_4_LeafNode::entries_const(leaf);
        while i < count && (*entries.add(i)).first < *k {
            i = i.wrapping_add(1);
        }
        i
    }

    #[inline]
    pub unsafe fn FindConstIterator_u32_ref(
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
            let internal = curr as *const maglev_KnaMap_InternalNode_a30cf<u32, MockAvailableExpression>;
            curr = *(&raw const (*internal).children as *const *mut KnaMap_u32_MockAvailableExpression_4_TreeNodeBase)
                .add(Self::FindChildIndex_u32_ref(internal, k));
        }
        let leaf = curr as *const KnaMap_u32_MockAvailableExpression_4_LeafNode;
        let pos = Self::LowerBound_u32_ref(leaf, k);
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

    #[inline]
    pub unsafe fn FindEntry_u32_ref(this: *const Self, k: *const u32) -> *const pair<u32, MockAvailableExpression> {
        let it = Self::FindConstIterator_u32_ref(this, k);
        if KnaMap_u32_MockAvailableExpression_4_const_iterator::op_ne(&raw const it, &Self::end(this)) {
            KnaMap_u32_MockAvailableExpression_4_const_iterator::op_deref(&raw const it)
        } else {
            std::ptr::null::<pair<u32, MockAvailableExpression>>()
        }
    }

    #[inline]
    pub unsafe fn InsertIntoNonFullLeaf_u32_ref(
        leaf: *mut KnaMap_u32_MockAvailableExpression_4_LeafNode,
        pos: usize,
        k: *const u32,
    ) -> *mut pair<u32, MockAvailableExpression> {
        let entries = KnaMap_u32_MockAvailableExpression_4_LeafNode::entries(leaf);
        let count = (*leaf).base.num_keys as usize;
        if pos < count {
            rt::new_at(entries.add(count), *entries.add(count.wrapping_sub(1)));
            let mut i = count.wrapping_sub(1);
            while i > pos {
                pair::<u32, MockAvailableExpression>::__Cr_op_assign_T_a1b69(
                    entries.add(i),
                    entries.add(i.wrapping_sub(1)),
                );
                i = i.wrapping_sub(1);
            }
        }
        let res = rt::new_at(
            entries.add(pos),
            pair::<u32, MockAvailableExpression>::__Cr_new_u32_ref_piecewise_construct_t_tuple_u32_ref_tuple_213_97cdc(
                piecewise_construct,
                __Cr_forward_as_tuple_T_1154_3845f::<*const u32>(k),
                forward_as_tuple(),
            ),
        );
        (*leaf).base.num_keys = count.wrapping_add(1) as u16;
        res
    }

    #[inline]
    pub unsafe fn InsertImpl_u32_ref(this: *mut Self, k: *const u32) -> pair_666a {
        if (*this).root_.is_null() {
            let mut leaf = Self::AllocLeaf(this);
            let res = Self::InsertIntoNonFullLeaf_u32_ref(leaf, 0, k);
            (*this).root_ = leaf as *mut KnaMap_u32_MockAvailableExpression_4_TreeNodeBase;
            (*this).size_ = 1;
            return pair_666a::__Cr_new_T_T_155_a811d(res, true);
        }
        rt::local!(path, [KnaMap_u32_MockAvailableExpression_4_PathEntry; kMaxDepth]);
        let mut depth: usize = 0;
        let mut curr = (*this).root_;
        while !(*curr).is_leaf {
            let internal = curr as *mut maglev_KnaMap_InternalNode_a30cf<u32, MockAvailableExpression>;
            let idx = Self::FindChildIndex_u32_ref(internal, k);
            *(path as *mut KnaMap_u32_MockAvailableExpression_4_PathEntry).add(depth) =
                KnaMap_u32_MockAvailableExpression_4_PathEntry {
                    parent: internal,
                    child_idx: idx as u16,
                    _of: std::marker::PhantomData,
                };
            depth = depth.wrapping_add(1);
            curr = *(&raw mut (*internal).children as *mut *mut KnaMap_u32_MockAvailableExpression_4_TreeNodeBase)
                .add(idx);
        }
        let mut leaf = curr as *mut KnaMap_u32_MockAvailableExpression_4_LeafNode;
        let pos = Self::LowerBound_u32_ref(leaf, k);
        leaf = Self::maglev_UnsharePathToLeaf_PathEntry_ptr_usize_LeafNode_ptr_bced5(
            this,
            path as *mut KnaMap_u32_MockAvailableExpression_4_PathEntry,
            depth,
            leaf,
        );
        if pos < (*leaf).base.num_keys as usize && *KnaMap_u32_MockAvailableExpression_4_LeafNode::key(leaf, pos) == *k
        {
            return pair_666a::__Cr_new_T_T_155_a811d(
                KnaMap_u32_MockAvailableExpression_4_LeafNode::entries(leaf).add(pos),
                false,
            );
        }
        (*this).size_ = (*this).size_.wrapping_add(1);
        if (*leaf).base.num_keys < 4 {
            return pair_666a::__Cr_new_T_T_155_a811d(Self::InsertIntoNonFullLeaf_u32_ref(leaf, pos, k), true);
        }
        // Split full leaf into `leaf` (left) and `right`.
        let right = Self::AllocLeaf(this);
        let left_entries = KnaMap_u32_MockAvailableExpression_4_LeafNode::entries(leaf);
        let right_entries = KnaMap_u32_MockAvailableExpression_4_LeafNode::entries(right);
        let inserted_ptr: *mut pair<u32, MockAvailableExpression> = if pos <= kMinKeys {
            for i in 0..kMinKeys {
                rt::new_at(right_entries.add(i), *left_entries.add(kMinKeys.wrapping_add(i)));
            }
            (*right).base.num_keys = kMinKeys as u16;
            (*leaf).base.num_keys = kMinKeys as u16;
            Self::InsertIntoNonFullLeaf_u32_ref(leaf, pos, k)
        } else {
            let kSplit = kMinKeys + 1;
            let kRightInitial: usize = 4 - (kMinKeys + 1);
            for i in 0..kRightInitial {
                rt::new_at(right_entries.add(i), *left_entries.add(kSplit.wrapping_add(i)));
            }
            (*leaf).base.num_keys = kSplit as u16;
            (*right).base.num_keys = kRightInitial as u16;
            Self::InsertIntoNonFullLeaf_u32_ref(right, pos.wrapping_sub(kSplit), k)
        };
        let mut up_key = *KnaMap_u32_MockAvailableExpression_4_LeafNode::key(right, 0);
        let mut up_child = right as *mut KnaMap_u32_MockAvailableExpression_4_TreeNodeBase;
        let mut d = (depth as i32).wrapping_sub(1);
        while d >= 0 {
            {
                let parent = (*(path as *mut KnaMap_u32_MockAvailableExpression_4_PathEntry).offset(d as isize)).parent;
                let idx = (*(path as *mut KnaMap_u32_MockAvailableExpression_4_PathEntry).offset(d as isize)).child_idx
                    as usize;
                let p_count = (*parent).base.num_keys as usize;
                if p_count < 4 {
                    let p_keys = maglev_KnaMap_InternalNode_a30cf::<u32, MockAvailableExpression>::keys(parent);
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
                    return pair_666a::__Cr_new_T_T_155_a811d(inserted_ptr, true);
                }
                // Split full InternalNode `parent`.
                rt::local!(tmp_keys_buf, rt::Align4<[i8; 20]>);
                let tmp_keys = launder::<*mut u32>(&raw mut (*tmp_keys_buf).0 as *mut u32);
                rt::local!(tmp_children, [*mut KnaMap_u32_MockAvailableExpression_4_TreeNodeBase; 6]);
                let p_keys =
                    maglev_KnaMap_InternalNode_a30cf::<u32, MockAvailableExpression>::keys(parent) as *const u32;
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
                (*parent).base.num_keys = kMinKeys as u16;
                for i in 0..kMinKeys {
                    Self::SetKey(parent, i, *tmp_keys.add(i));
                    *(&raw mut (*parent).children as *mut *mut KnaMap_u32_MockAvailableExpression_4_TreeNodeBase)
                        .add(i) = *(tmp_children as *mut *mut KnaMap_u32_MockAvailableExpression_4_TreeNodeBase).add(i);
                }
                (*parent).children[2] = (*tmp_children)[2];
                let right_internal = Self::AllocInternal(this);
                (*right_internal).base.num_keys = kMinKeys as u16;
                for i in 0..kMinKeys {
                    Self::SetKey(right_internal, i, *tmp_keys.add((kMinKeys + 1).wrapping_add(i)));
                    *(&raw mut (*right_internal).children
                        as *mut *mut KnaMap_u32_MockAvailableExpression_4_TreeNodeBase)
                        .add(i) = *(tmp_children as *mut *mut KnaMap_u32_MockAvailableExpression_4_TreeNodeBase)
                        .add((kMinKeys + 1).wrapping_add(i));
                }
                (*right_internal).children[2] = (*tmp_children)[5];
                up_key = *tmp_keys.add(kMinKeys);
                up_child = right_internal as *mut KnaMap_u32_MockAvailableExpression_4_TreeNodeBase;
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
        (*this).root_ = new_root as *mut KnaMap_u32_MockAvailableExpression_4_TreeNodeBase;
        pair_666a::__Cr_new_T_T_155_a811d(inserted_ptr, true)
    }
}

impl maglev_KnaMap_a6f8b<i32, MockNodeInfo> {
    #[inline]
    pub unsafe fn maglev_op_index_i32_ref_570dd(this: *mut Self, k: *const i32) -> *mut MockNodeInfo {
        &raw mut (*Self::maglev_InsertImpl_i32_ref_1098_79865(this, k).first).second
    }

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
            Self::maglev_clear_a8609(this);
            return;
        }
        if Self::IsSharedWith(this, rhs) && Self::maglev_CanSkipSharedRange_1_0_const_iterator_Lambda_const_iterator_const_iterator_Lambda_ref_804_a3a79(Self::begin(this), Self::end(this), merge) {
            return;
        }
        let mut rhs_it = Self::begin(rhs);
        let mut rhs_end = Self::end(rhs);
        let mut eval_entry =
            maglev_KnaMap_i32_MockNodeInfo_4_DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_Lambda_551_5b643 {
                merge,
                _of: std::marker::PhantomData,
            };
        let process_leaf =
            maglev_KnaMap_i32_MockNodeInfo_4_DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_Lambda_567_668fc {
                rhs_it: &raw mut rhs_it,
                rhs_end: &raw mut rhs_end,
                eval_entry: &raw mut eval_entry,
                keep_lhs_only,
                _of: std::marker::PhantomData,
            };
        if (*(*this).root_).is_leaf {
            let mut leaf = (*this).root_ as *mut KnaMap_i32_MockNodeInfo_4_LeafNode;
            let old_count = (*leaf).base.num_keys as usize;
            let write_idx = maglev_KnaMap_i32_MockNodeInfo_4_DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_Lambda_567_668fc::maglev_call_Lambda_LeafNode_ptr_ref_bool_Lambda_ref_const_567_41824(&raw const process_leaf, &raw mut leaf, (*leaf).base.ref_count == 1, &mut maglev_KnaMap_i32_MockNodeInfo_4_DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_Lambda_638_9abc1 { this_: this, _of: std::marker::PhantomData });
            if write_idx == old_count {
                return;
            }
            if write_idx == 0 {
                Self::maglev_Release_TreeNodeBase_ptr_0c62f(this, (*this).root_);
                (*this).root_ = std::ptr::null_mut::<KnaMap_i32_MockNodeInfo_4_TreeNodeBase>();
                (*this).size_ = 0;
                return;
            }
            (*leaf).base.num_keys = write_idx as u16;
            (*this).size_ = write_idx as u32;
            return;
        }
        rt::local!(old_leaves, base_SmallVector_LeafNode_ptr_64_3618c);
        base_SmallVector_LeafNode_ptr_64_3618c::ctor::<{ base_kInlineSize_092cb }>(old_leaves);
        let _old_leaves = rt::guard(old_leaves);
        Self::CollectLeaves((*this).root_, old_leaves);
        rt::local!(out_leaves, base_SmallVector_LeafNode_ptr_64_3618c);
        base_SmallVector_LeafNode_ptr_64_3618c::ctor::<{ base_kInlineSize_092cb }>(out_leaves);
        let _out_leaves = rt::guard(out_leaves);
        let mut tree_detached = false;
        let mut leaf_idx: usize = 0;
        let mut ensure_detached =
            maglev_KnaMap_i32_MockNodeInfo_4_DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_Lambda_662_3b70f {
                tree_detached: &raw mut tree_detached,
                old_leaves,
                this_: this,
                out_leaves,
                leaf_idx: &raw mut leaf_idx,
                _of: std::marker::PhantomData,
            };
        let mut new_total_size: usize = 0;
        while leaf_idx < base_SmallVector_LeafNode_ptr_64_3618c::size(old_leaves) {
            'next: {
                let mut leaf = *base_SmallVector_LeafNode_ptr_64_3618c::op_index(old_leaves, leaf_idx);
                let old_count = (*leaf).base.num_keys as usize;
                let first_k = KnaMap_i32_MockNodeInfo_4_LeafNode::key(leaf, 0);
                while KnaMap_i32_MockNodeInfo_4_const_iterator::op_ne(&raw const rhs_it, &raw const rhs_end)
                    && (*KnaMap_i32_MockNodeInfo_4_const_iterator::op_arrow(&raw const rhs_it)).first < *first_k
                {
                    KnaMap_i32_MockNodeInfo_4_const_iterator::maglev_op_inc_12c3b(&raw mut rhs_it);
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
                    KnaMap_i32_MockNodeInfo_4_const_iterator::maglev_SkipCurrentLeaf_a061f(&raw mut rhs_it);
                    new_total_size = new_total_size.wrapping_add(old_count);
                    if tree_detached {
                        Self::maglev_AppendOrCoalesceLeaf_SmallVector_LeafNode_ptr_64_ref_LeafNode_ptr_65e15(
                            this, out_leaves, leaf,
                        );
                    }
                    break 'next;
                }
                let write_idx = maglev_KnaMap_i32_MockNodeInfo_4_DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_Lambda_567_668fc::maglev_call_Lambda_LeafNode_ptr_ref_bool_Lambda_ref_const_567_75547(&raw const process_leaf, &raw mut leaf, tree_detached && (*leaf).base.ref_count == 1, &mut maglev_KnaMap_i32_MockNodeInfo_4_DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_Lambda_694_6f5e3 { ensure_detached: &raw mut ensure_detached, this_: this, _of: std::marker::PhantomData });
                if write_idx == 0 {
                    maglev_KnaMap_i32_MockNodeInfo_4_DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_Lambda_662_3b70f::maglev_call_const_4c80d(&raw const ensure_detached);
                    Self::maglev_Release_TreeNodeBase_ptr_0c62f(
                        this,
                        leaf as *mut KnaMap_i32_MockNodeInfo_4_TreeNodeBase,
                    );
                    break 'next;
                }
                if write_idx < old_count {
                    (*leaf).base.num_keys = write_idx as u16;
                }
                new_total_size = new_total_size.wrapping_add(write_idx);
                if tree_detached {
                    Self::maglev_AppendOrCoalesceLeaf_SmallVector_LeafNode_ptr_64_ref_LeafNode_ptr_65e15(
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
            Self::maglev_clear_a8609(this);
            return;
        }
        if Self::IsSharedWith(this, rhs) && Self::maglev_CanSkipSharedRange_1_0_const_iterator_Lambda_const_iterator_const_iterator_Lambda_ref_804_c8f5a(Self::begin(this), Self::end(this), merge) {
            return;
        }
        let mut rhs_it = Self::begin(rhs);
        let mut rhs_end = Self::end(rhs);
        let mut eval_entry =
            maglev_KnaMap_i32_MockNodeInfo_4_DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_Lambda_551_7ab15 {
                merge,
                _of: std::marker::PhantomData,
            };
        let process_leaf =
            maglev_KnaMap_i32_MockNodeInfo_4_DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_Lambda_567_4ff5e {
                rhs_it: &raw mut rhs_it,
                rhs_end: &raw mut rhs_end,
                eval_entry: &raw mut eval_entry,
                keep_lhs_only,
                _of: std::marker::PhantomData,
            };
        if (*(*this).root_).is_leaf {
            let mut leaf = (*this).root_ as *mut KnaMap_i32_MockNodeInfo_4_LeafNode;
            let old_count = (*leaf).base.num_keys as usize;
            let write_idx = maglev_KnaMap_i32_MockNodeInfo_4_DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_Lambda_567_4ff5e::maglev_call_Lambda_LeafNode_ptr_ref_bool_Lambda_ref_const_567_74854(&raw const process_leaf, &raw mut leaf, (*leaf).base.ref_count == 1, &mut maglev_KnaMap_i32_MockNodeInfo_4_DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_Lambda_638_9bc11 { this_: this, _of: std::marker::PhantomData });
            if write_idx == old_count {
                return;
            }
            if write_idx == 0 {
                Self::maglev_Release_TreeNodeBase_ptr_0c62f(this, (*this).root_);
                (*this).root_ = std::ptr::null_mut::<KnaMap_i32_MockNodeInfo_4_TreeNodeBase>();
                (*this).size_ = 0;
                return;
            }
            (*leaf).base.num_keys = write_idx as u16;
            (*this).size_ = write_idx as u32;
            return;
        }
        rt::local!(old_leaves, base_SmallVector_LeafNode_ptr_64_3618c);
        base_SmallVector_LeafNode_ptr_64_3618c::ctor::<{ base_kInlineSize_092cb }>(old_leaves);
        let _old_leaves = rt::guard(old_leaves);
        Self::CollectLeaves((*this).root_, old_leaves);
        rt::local!(out_leaves, base_SmallVector_LeafNode_ptr_64_3618c);
        base_SmallVector_LeafNode_ptr_64_3618c::ctor::<{ base_kInlineSize_092cb }>(out_leaves);
        let _out_leaves = rt::guard(out_leaves);
        let mut tree_detached = false;
        let mut leaf_idx: usize = 0;
        let mut ensure_detached =
            maglev_KnaMap_i32_MockNodeInfo_4_DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_Lambda_662_17013 {
                tree_detached: &raw mut tree_detached,
                old_leaves,
                this_: this,
                out_leaves,
                leaf_idx: &raw mut leaf_idx,
                _of: std::marker::PhantomData,
            };
        let mut new_total_size: usize = 0;
        while leaf_idx < base_SmallVector_LeafNode_ptr_64_3618c::size(old_leaves) {
            'next: {
                let mut leaf = *base_SmallVector_LeafNode_ptr_64_3618c::op_index(old_leaves, leaf_idx);
                let old_count = (*leaf).base.num_keys as usize;
                let first_k = KnaMap_i32_MockNodeInfo_4_LeafNode::key(leaf, 0);
                while KnaMap_i32_MockNodeInfo_4_const_iterator::op_ne(&raw const rhs_it, &raw const rhs_end)
                    && (*KnaMap_i32_MockNodeInfo_4_const_iterator::op_arrow(&raw const rhs_it)).first < *first_k
                {
                    KnaMap_i32_MockNodeInfo_4_const_iterator::maglev_op_inc_12c3b(&raw mut rhs_it);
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
                    KnaMap_i32_MockNodeInfo_4_const_iterator::maglev_SkipCurrentLeaf_a061f(&raw mut rhs_it);
                    new_total_size = new_total_size.wrapping_add(old_count);
                    if tree_detached {
                        Self::maglev_AppendOrCoalesceLeaf_SmallVector_LeafNode_ptr_64_ref_LeafNode_ptr_65e15(
                            this, out_leaves, leaf,
                        );
                    }
                    break 'next;
                }
                let write_idx = maglev_KnaMap_i32_MockNodeInfo_4_DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_Lambda_567_4ff5e::maglev_call_Lambda_LeafNode_ptr_ref_bool_Lambda_ref_const_567_ba519(&raw const process_leaf, &raw mut leaf, tree_detached && (*leaf).base.ref_count == 1, &mut maglev_KnaMap_i32_MockNodeInfo_4_DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_Lambda_694_8b0a1 { ensure_detached: &raw mut ensure_detached, this_: this, _of: std::marker::PhantomData });
                if write_idx == 0 {
                    maglev_KnaMap_i32_MockNodeInfo_4_DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_Lambda_662_17013::maglev_call_const_4c80d(&raw const ensure_detached);
                    Self::maglev_Release_TreeNodeBase_ptr_0c62f(
                        this,
                        leaf as *mut KnaMap_i32_MockNodeInfo_4_TreeNodeBase,
                    );
                    break 'next;
                }
                if write_idx < old_count {
                    (*leaf).base.num_keys = write_idx as u16;
                }
                new_total_size = new_total_size.wrapping_add(write_idx);
                if tree_detached {
                    Self::maglev_AppendOrCoalesceLeaf_SmallVector_LeafNode_ptr_64_ref_LeafNode_ptr_65e15(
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
    pub unsafe fn CanSkipSharedRange_1_0_1251(
        first: *mut pair<i32, MockNodeInfo>,
        last: *mut pair<i32, MockNodeInfo>,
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
        let mut unstable_entry: *const pair<i32, MockNodeInfo> = std::ptr::null::<pair<i32, MockNodeInfo>>();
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
        first: *mut pair<i32, MockNodeInfo>,
        last: *mut pair<i32, MockNodeInfo>,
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
        let mut unstable_entry: *const pair<i32, MockNodeInfo> = std::ptr::null::<pair<i32, MockNodeInfo>>();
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
        let mut unstable_entry: *const pair<i32, MockNodeInfo> = std::ptr::null::<pair<i32, MockNodeInfo>>();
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
            KnaMap_i32_MockNodeInfo_4_const_iterator::maglev_op_inc_12c3b(&raw mut it);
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
        let mut unstable_entry: *const pair<i32, MockNodeInfo> = std::ptr::null::<pair<i32, MockNodeInfo>>();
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
            KnaMap_i32_MockNodeInfo_4_const_iterator::maglev_op_inc_12c3b(&raw mut it);
        }
        if !unstable_entry.is_null() {}
        true
    }

    #[inline]
    pub unsafe fn ValueEquals_MockNodeInfo_ref(a: MockNodeInfo, b: MockNodeInfo) -> bool { a.op_eq(b) }

    #[inline]
    pub unsafe fn maglev_InsertIntoNonFullLeaf_LeafNode_ptr_usize_i32_ref_1078_36a2d(
        leaf: *mut KnaMap_i32_MockNodeInfo_4_LeafNode,
        pos: usize,
        k: *const i32,
    ) -> *mut pair<i32, MockNodeInfo> {
        let entries = KnaMap_i32_MockNodeInfo_4_LeafNode::entries(leaf);
        let count = (*leaf).base.num_keys as usize;
        if pos < count {
            rt::new_at(entries.add(count), *entries.add(count.wrapping_sub(1)));
            let mut i = count.wrapping_sub(1);
            while i > pos {
                pair::<i32, MockNodeInfo>::__Cr_op_assign_T_a1b69(entries.add(i), entries.add(i.wrapping_sub(1)));
                i = i.wrapping_sub(1);
            }
        }
        let res = rt::new_at(
            entries.add(pos),
            pair::<i32, MockNodeInfo>::__Cr_new_i32_ref_piecewise_construct_t_tuple_i32_ref_tuple_213_e7f35(
                piecewise_construct,
                __Cr_forward_as_tuple_T_1154_3845f::<*const i32>(k),
                forward_as_tuple(),
            ),
        );
        (*leaf).base.num_keys = count.wrapping_add(1) as u16;
        res
    }

    #[inline]
    pub unsafe fn maglev_InsertImpl_i32_ref_1098_79865(
        this: *mut Self,
        k: *const i32,
    ) -> pair_pair_i32_MockNodeInfo_ptr_bool {
        if (*this).root_.is_null() {
            let mut leaf = Self::AllocLeaf(this);
            let res = Self::maglev_InsertIntoNonFullLeaf_LeafNode_ptr_usize_i32_ref_1078_36a2d(leaf, 0, k);
            (*this).root_ = leaf as *mut KnaMap_i32_MockNodeInfo_4_TreeNodeBase;
            (*this).size_ = 1;
            return pair_pair_i32_MockNodeInfo_ptr_bool::__Cr_new_T_T_155_a811d(res, true);
        }
        rt::local!(path, [KnaMap_i32_MockNodeInfo_4_PathEntry; kMaxDepth]);
        let mut depth: usize = 0;
        let mut curr = (*this).root_;
        while !(*curr).is_leaf {
            let internal = curr as *mut maglev_KnaMap_InternalNode_a30cf<i32, MockNodeInfo>;
            let idx = Self::FindChildIndex(internal, k);
            *(path as *mut KnaMap_i32_MockNodeInfo_4_PathEntry).add(depth) = KnaMap_i32_MockNodeInfo_4_PathEntry {
                parent: internal,
                child_idx: idx as u16,
                _of: std::marker::PhantomData,
            };
            depth = depth.wrapping_add(1);
            curr = *(&raw mut (*internal).children as *mut *mut KnaMap_i32_MockNodeInfo_4_TreeNodeBase).add(idx);
        }
        let mut leaf = curr as *mut KnaMap_i32_MockNodeInfo_4_LeafNode;
        let pos = Self::LowerBound(leaf, k);
        leaf = Self::maglev_UnsharePathToLeaf_PathEntry_ptr_usize_LeafNode_ptr_bced5(
            this,
            path as *mut KnaMap_i32_MockNodeInfo_4_PathEntry,
            depth,
            leaf,
        );
        if pos < (*leaf).base.num_keys as usize && *KnaMap_i32_MockNodeInfo_4_LeafNode::key(leaf, pos) == *k {
            return pair_pair_i32_MockNodeInfo_ptr_bool::__Cr_new_T_T_155_a811d(
                KnaMap_i32_MockNodeInfo_4_LeafNode::entries(leaf).add(pos),
                false,
            );
        }
        (*this).size_ = (*this).size_.wrapping_add(1);
        if (*leaf).base.num_keys < 4 {
            return pair_pair_i32_MockNodeInfo_ptr_bool::__Cr_new_T_T_155_a811d(
                Self::maglev_InsertIntoNonFullLeaf_LeafNode_ptr_usize_i32_ref_1078_36a2d(leaf, pos, k),
                true,
            );
        }
        // Split full leaf into `leaf` (left) and `right`.
        let right = Self::AllocLeaf(this);
        let left_entries = KnaMap_i32_MockNodeInfo_4_LeafNode::entries(leaf);
        let right_entries = KnaMap_i32_MockNodeInfo_4_LeafNode::entries(right);
        let inserted_ptr: *mut pair<i32, MockNodeInfo> = if pos <= kMinKeys {
            for i in 0..kMinKeys {
                rt::new_at(right_entries.add(i), *left_entries.add(kMinKeys.wrapping_add(i)));
            }
            (*right).base.num_keys = kMinKeys as u16;
            (*leaf).base.num_keys = kMinKeys as u16;
            Self::maglev_InsertIntoNonFullLeaf_LeafNode_ptr_usize_i32_ref_1078_36a2d(leaf, pos, k)
        } else {
            let kSplit = kMinKeys + 1;
            let kRightInitial: usize = 4 - (kMinKeys + 1);
            for i in 0..kRightInitial {
                rt::new_at(right_entries.add(i), *left_entries.add(kSplit.wrapping_add(i)));
            }
            (*leaf).base.num_keys = kSplit as u16;
            (*right).base.num_keys = kRightInitial as u16;
            Self::maglev_InsertIntoNonFullLeaf_LeafNode_ptr_usize_i32_ref_1078_36a2d(right, pos.wrapping_sub(kSplit), k)
        };
        let mut up_key = *KnaMap_i32_MockNodeInfo_4_LeafNode::key(right, 0);
        let mut up_child = right as *mut KnaMap_i32_MockNodeInfo_4_TreeNodeBase;
        let mut d = (depth as i32).wrapping_sub(1);
        while d >= 0 {
            {
                let parent = (*(path as *mut KnaMap_i32_MockNodeInfo_4_PathEntry).offset(d as isize)).parent;
                let idx = (*(path as *mut KnaMap_i32_MockNodeInfo_4_PathEntry).offset(d as isize)).child_idx as usize;
                let p_count = (*parent).base.num_keys as usize;
                if p_count < 4 {
                    let p_keys = maglev_KnaMap_InternalNode_a30cf::<i32, MockNodeInfo>::keys(parent);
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
                    return pair_pair_i32_MockNodeInfo_ptr_bool::__Cr_new_T_T_155_a811d(inserted_ptr, true);
                }
                // Split full InternalNode `parent`.
                rt::local!(tmp_keys_buf, rt::Align4<[i8; 20]>);
                let tmp_keys = launder::<*mut i32>(&raw mut (*tmp_keys_buf).0 as *mut i32);
                rt::local!(tmp_children, [*mut KnaMap_i32_MockNodeInfo_4_TreeNodeBase; 6]);
                let p_keys = maglev_KnaMap_InternalNode_a30cf::<i32, MockNodeInfo>::keys(parent) as *const i32;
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
                (*parent).base.num_keys = kMinKeys as u16;
                for i in 0..kMinKeys {
                    Self::SetKey(parent, i, *tmp_keys.add(i));
                    *(&raw mut (*parent).children as *mut *mut KnaMap_i32_MockNodeInfo_4_TreeNodeBase).add(i) =
                        *(tmp_children as *mut *mut KnaMap_i32_MockNodeInfo_4_TreeNodeBase).add(i);
                }
                (*parent).children[2] = (*tmp_children)[2];
                let right_internal = Self::AllocInternal(this);
                (*right_internal).base.num_keys = kMinKeys as u16;
                for i in 0..kMinKeys {
                    Self::SetKey(right_internal, i, *tmp_keys.add((kMinKeys + 1).wrapping_add(i)));
                    *(&raw mut (*right_internal).children as *mut *mut KnaMap_i32_MockNodeInfo_4_TreeNodeBase).add(i) =
                        *(tmp_children as *mut *mut KnaMap_i32_MockNodeInfo_4_TreeNodeBase)
                            .add((kMinKeys + 1).wrapping_add(i));
                }
                (*right_internal).children[2] = (*tmp_children)[5];
                up_key = *tmp_keys.add(kMinKeys);
                up_child = right_internal as *mut KnaMap_i32_MockNodeInfo_4_TreeNodeBase;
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
        (*this).root_ = new_root as *mut KnaMap_i32_MockNodeInfo_4_TreeNodeBase;
        pair_pair_i32_MockNodeInfo_ptr_bool::__Cr_new_T_T_155_a811d(inserted_ptr, true)
    }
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
                maglev_KnaMap_i32_i32_4_EraseIf_Lambda_Lambda_438_7becc::maglev_call_LeafNode_ptr_ref_const_9f641(
                    unshare_fn, leaf,
                );
                unshared = true;
                pair::<i32, i32>::__Cr_op_assign_T_a1b69(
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
                    pair::<i32, i32>::__Cr_op_assign_T_a1b69(
                        KnaMap_i32_i32_4_LeafNode::entries(*leaf).add(write_idx),
                        KnaMap_i32_i32_4_LeafNode::entries(*leaf).add(i),
                    );
                }
                write_idx = write_idx.wrapping_add(1);
            }
        }
        if !unshared && write_idx > 0 && write_idx < old_count {
            maglev_KnaMap_i32_i32_4_EraseIf_Lambda_Lambda_438_7becc::maglev_call_LeafNode_ptr_ref_const_9f641(
                unshare_fn, leaf,
            );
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
                maglev_KnaMap_i32_i32_4_EraseIf_Lambda_Lambda_485_9b7ae::maglev_call_LeafNode_ptr_ref_const_48f41(
                    unshare_fn, leaf,
                );
                unshared = true;
                pair::<i32, i32>::__Cr_op_assign_T_a1b69(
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
                    pair::<i32, i32>::__Cr_op_assign_T_a1b69(
                        KnaMap_i32_i32_4_LeafNode::entries(*leaf).add(write_idx),
                        KnaMap_i32_i32_4_LeafNode::entries(*leaf).add(i),
                    );
                }
                write_idx = write_idx.wrapping_add(1);
            }
        }
        if !unshared && write_idx > 0 && write_idx < old_count {
            maglev_KnaMap_i32_i32_4_EraseIf_Lambda_Lambda_485_9b7ae::maglev_call_LeafNode_ptr_ref_const_48f41(
                unshare_fn, leaf,
            );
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
                maglev_KnaMap_i32_i32_4_EraseIf_Lambda_Lambda_438_76a32::maglev_call_LeafNode_ptr_ref_const_9f641(
                    unshare_fn, leaf,
                );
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
                    pair::<i32, i32>::__Cr_op_assign_T_a1b69(
                        KnaMap_i32_i32_4_LeafNode::entries(*leaf).add(write_idx),
                        KnaMap_i32_i32_4_LeafNode::entries(*leaf).add(i),
                    );
                }
                write_idx = write_idx.wrapping_add(1);
            }
        }
        if !unshared && write_idx > 0 && write_idx < old_count {
            maglev_KnaMap_i32_i32_4_EraseIf_Lambda_Lambda_438_76a32::maglev_call_LeafNode_ptr_ref_const_9f641(
                unshare_fn, leaf,
            );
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
                maglev_KnaMap_i32_i32_4_EraseIf_Lambda_Lambda_485_e335d::maglev_call_LeafNode_ptr_ref_const_48f41(
                    unshare_fn, leaf,
                );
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
                    pair::<i32, i32>::__Cr_op_assign_T_a1b69(
                        KnaMap_i32_i32_4_LeafNode::entries(*leaf).add(write_idx),
                        KnaMap_i32_i32_4_LeafNode::entries(*leaf).add(i),
                    );
                }
                write_idx = write_idx.wrapping_add(1);
            }
        }
        if !unshared && write_idx > 0 && write_idx < old_count {
            maglev_KnaMap_i32_i32_4_EraseIf_Lambda_Lambda_485_e335d::maglev_call_LeafNode_ptr_ref_const_48f41(
                unshare_fn, leaf,
            );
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
                if KnaMapTest_RunRandomizedDifferentialAgainstStdMap_Lambda_207::<KnaMap_i32_i32_4>::call(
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
                maglev_KnaMap_i32_i32_4_EraseIf_Lambda_Lambda_438_73a0b::maglev_call_LeafNode_ptr_ref_const_9f641(
                    unshare_fn, leaf,
                );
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
            if !KnaMapTest_RunRandomizedDifferentialAgainstStdMap_Lambda_207::<KnaMap_i32_i32_4>::call(
                (*this).pred,
                *KnaMap_i32_i32_4_LeafNode::key(*leaf, i),
                KnaMap_i32_i32_4_LeafNode::value(*leaf, i),
            ) {
                if write_idx != i {
                    pair::<i32, i32>::__Cr_op_assign_T_a1b69(
                        KnaMap_i32_i32_4_LeafNode::entries(*leaf).add(write_idx),
                        KnaMap_i32_i32_4_LeafNode::entries(*leaf).add(i),
                    );
                }
                write_idx = write_idx.wrapping_add(1);
            }
        }
        if !unshared && write_idx > 0 && write_idx < old_count {
            maglev_KnaMap_i32_i32_4_EraseIf_Lambda_Lambda_438_73a0b::maglev_call_LeafNode_ptr_ref_const_9f641(
                unshare_fn, leaf,
            );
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
                if KnaMapTest_RunRandomizedDifferentialAgainstStdMap_Lambda_207::<KnaMap_i32_i32_4>::call(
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
                maglev_KnaMap_i32_i32_4_EraseIf_Lambda_Lambda_485_54873::maglev_call_LeafNode_ptr_ref_const_48f41(
                    unshare_fn, leaf,
                );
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
            if !KnaMapTest_RunRandomizedDifferentialAgainstStdMap_Lambda_207::<KnaMap_i32_i32_4>::call(
                (*this).pred,
                *KnaMap_i32_i32_4_LeafNode::key(*leaf, i),
                KnaMap_i32_i32_4_LeafNode::value(*leaf, i),
            ) {
                if write_idx != i {
                    pair::<i32, i32>::__Cr_op_assign_T_a1b69(
                        KnaMap_i32_i32_4_LeafNode::entries(*leaf).add(write_idx),
                        KnaMap_i32_i32_4_LeafNode::entries(*leaf).add(i),
                    );
                }
                write_idx = write_idx.wrapping_add(1);
            }
        }
        if !unshared && write_idx > 0 && write_idx < old_count {
            maglev_KnaMap_i32_i32_4_EraseIf_Lambda_Lambda_485_54873::maglev_call_LeafNode_ptr_ref_const_48f41(
                unshare_fn, leaf,
            );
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
                maglev_KnaMap_i32_i32_4_EraseIf_Lambda_Lambda_438_7f943::maglev_call_LeafNode_ptr_ref_const_9f641(
                    unshare_fn, leaf,
                );
                unshared = true;
                pair::<i32, i32>::__Cr_op_assign_T_a1b69(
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
                    pair::<i32, i32>::__Cr_op_assign_T_a1b69(
                        KnaMap_i32_i32_4_LeafNode::entries(*leaf).add(write_idx),
                        KnaMap_i32_i32_4_LeafNode::entries(*leaf).add(i),
                    );
                }
                write_idx = write_idx.wrapping_add(1);
            }
        }
        if !unshared && write_idx > 0 && write_idx < old_count {
            maglev_KnaMap_i32_i32_4_EraseIf_Lambda_Lambda_438_7f943::maglev_call_LeafNode_ptr_ref_const_9f641(
                unshare_fn, leaf,
            );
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
                maglev_KnaMap_i32_i32_4_EraseIf_Lambda_Lambda_485_cbf96::maglev_call_LeafNode_ptr_ref_const_48f41(
                    unshare_fn, leaf,
                );
                unshared = true;
                pair::<i32, i32>::__Cr_op_assign_T_a1b69(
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
                    pair::<i32, i32>::__Cr_op_assign_T_a1b69(
                        KnaMap_i32_i32_4_LeafNode::entries(*leaf).add(write_idx),
                        KnaMap_i32_i32_4_LeafNode::entries(*leaf).add(i),
                    );
                }
                write_idx = write_idx.wrapping_add(1);
            }
        }
        if !unshared && write_idx > 0 && write_idx < old_count {
            maglev_KnaMap_i32_i32_4_EraseIf_Lambda_Lambda_485_cbf96::maglev_call_LeafNode_ptr_ref_const_48f41(
                unshare_fn, leaf,
            );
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
                maglev_KnaMap_i32_i32_4_EraseIf_Lambda_Lambda_438_7473d::maglev_call_LeafNode_ptr_ref_const_9f641(
                    unshare_fn, leaf,
                );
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
                    pair::<i32, i32>::__Cr_op_assign_T_a1b69(
                        KnaMap_i32_i32_4_LeafNode::entries(*leaf).add(write_idx),
                        KnaMap_i32_i32_4_LeafNode::entries(*leaf).add(i),
                    );
                }
                write_idx = write_idx.wrapping_add(1);
            }
        }
        if !unshared && write_idx > 0 && write_idx < old_count {
            maglev_KnaMap_i32_i32_4_EraseIf_Lambda_Lambda_438_7473d::maglev_call_LeafNode_ptr_ref_const_9f641(
                unshare_fn, leaf,
            );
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
                maglev_KnaMap_i32_i32_4_EraseIf_Lambda_Lambda_485_9cc28::maglev_call_LeafNode_ptr_ref_const_48f41(
                    unshare_fn, leaf,
                );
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
                    pair::<i32, i32>::__Cr_op_assign_T_a1b69(
                        KnaMap_i32_i32_4_LeafNode::entries(*leaf).add(write_idx),
                        KnaMap_i32_i32_4_LeafNode::entries(*leaf).add(i),
                    );
                }
                write_idx = write_idx.wrapping_add(1);
            }
        }
        if !unshared && write_idx > 0 && write_idx < old_count {
            maglev_KnaMap_i32_i32_4_EraseIf_Lambda_Lambda_485_9cc28::maglev_call_LeafNode_ptr_ref_const_48f41(
                unshare_fn, leaf,
            );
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
                if <KnaMap_erase_Lambda<i32, i32>>::call(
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
                maglev_KnaMap_i32_i32_EraseIf_Lambda_Lambda_438_076a1::maglev_call_LeafNode_ptr_ref_const_500b7(
                    unshare_fn, leaf,
                );
                unshared = true;
                pair::<i32, i32>::__Cr_op_assign_T_a1b69(
                    KnaMap_i32_i32_LeafNode::entries(*leaf).add(write_idx),
                    KnaMap_i32_i32_LeafNode::entries(*leaf).add(i),
                );
                write_idx = write_idx.wrapping_add(1);
                continue;
            }
            if !<KnaMap_erase_Lambda<i32, i32>>::call(
                (*this).pred,
                *KnaMap_i32_i32_LeafNode::key(*leaf, i),
                KnaMap_i32_i32_LeafNode::value(*leaf, i),
            ) {
                if write_idx != i {
                    pair::<i32, i32>::__Cr_op_assign_T_a1b69(
                        KnaMap_i32_i32_LeafNode::entries(*leaf).add(write_idx),
                        KnaMap_i32_i32_LeafNode::entries(*leaf).add(i),
                    );
                }
                write_idx = write_idx.wrapping_add(1);
            }
        }
        if !unshared && write_idx > 0 && write_idx < old_count {
            maglev_KnaMap_i32_i32_EraseIf_Lambda_Lambda_438_076a1::maglev_call_LeafNode_ptr_ref_const_500b7(
                unshare_fn, leaf,
            );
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
                if <KnaMap_erase_Lambda<i32, i32>>::call(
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
                maglev_KnaMap_i32_i32_EraseIf_Lambda_Lambda_485_6a7a3::maglev_call_LeafNode_ptr_ref_const_51c29(
                    unshare_fn, leaf,
                );
                unshared = true;
                pair::<i32, i32>::__Cr_op_assign_T_a1b69(
                    KnaMap_i32_i32_LeafNode::entries(*leaf).add(write_idx),
                    KnaMap_i32_i32_LeafNode::entries(*leaf).add(i),
                );
                write_idx = write_idx.wrapping_add(1);
                continue;
            }
            if !<KnaMap_erase_Lambda<i32, i32>>::call(
                (*this).pred,
                *KnaMap_i32_i32_LeafNode::key(*leaf, i),
                KnaMap_i32_i32_LeafNode::value(*leaf, i),
            ) {
                if write_idx != i {
                    pair::<i32, i32>::__Cr_op_assign_T_a1b69(
                        KnaMap_i32_i32_LeafNode::entries(*leaf).add(write_idx),
                        KnaMap_i32_i32_LeafNode::entries(*leaf).add(i),
                    );
                }
                write_idx = write_idx.wrapping_add(1);
            }
        }
        if !unshared && write_idx > 0 && write_idx < old_count {
            maglev_KnaMap_i32_i32_EraseIf_Lambda_Lambda_485_6a7a3::maglev_call_LeafNode_ptr_ref_const_51c29(
                unshare_fn, leaf,
            );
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
                maglev_KnaMap_i32_i32_EraseIf_Lambda_Lambda_438_ac2cf::maglev_call_LeafNode_ptr_ref_const_500b7(
                    unshare_fn, leaf,
                );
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
                    pair::<i32, i32>::__Cr_op_assign_T_a1b69(
                        KnaMap_i32_i32_LeafNode::entries(*leaf).add(write_idx),
                        KnaMap_i32_i32_LeafNode::entries(*leaf).add(i),
                    );
                }
                write_idx = write_idx.wrapping_add(1);
            }
        }
        if !unshared && write_idx > 0 && write_idx < old_count {
            maglev_KnaMap_i32_i32_EraseIf_Lambda_Lambda_438_ac2cf::maglev_call_LeafNode_ptr_ref_const_500b7(
                unshare_fn, leaf,
            );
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
                maglev_KnaMap_i32_i32_EraseIf_Lambda_Lambda_485_1ff45::maglev_call_LeafNode_ptr_ref_const_51c29(
                    unshare_fn, leaf,
                );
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
                    pair::<i32, i32>::__Cr_op_assign_T_a1b69(
                        KnaMap_i32_i32_LeafNode::entries(*leaf).add(write_idx),
                        KnaMap_i32_i32_LeafNode::entries(*leaf).add(i),
                    );
                }
                write_idx = write_idx.wrapping_add(1);
            }
        }
        if !unshared && write_idx > 0 && write_idx < old_count {
            maglev_KnaMap_i32_i32_EraseIf_Lambda_Lambda_485_1ff45::maglev_call_LeafNode_ptr_ref_const_51c29(
                unshare_fn, leaf,
            );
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
                if KnaMapTest_RunRandomizedDifferentialAgainstStdMap_Lambda_207::<KnaMap_i32_i32>::call(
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
                maglev_KnaMap_i32_i32_EraseIf_Lambda_Lambda_438_3d6a7::maglev_call_LeafNode_ptr_ref_const_500b7(
                    unshare_fn, leaf,
                );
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
            if !KnaMapTest_RunRandomizedDifferentialAgainstStdMap_Lambda_207::<KnaMap_i32_i32>::call(
                (*this).pred,
                *KnaMap_i32_i32_LeafNode::key(*leaf, i),
                KnaMap_i32_i32_LeafNode::value(*leaf, i),
            ) {
                if write_idx != i {
                    pair::<i32, i32>::__Cr_op_assign_T_a1b69(
                        KnaMap_i32_i32_LeafNode::entries(*leaf).add(write_idx),
                        KnaMap_i32_i32_LeafNode::entries(*leaf).add(i),
                    );
                }
                write_idx = write_idx.wrapping_add(1);
            }
        }
        if !unshared && write_idx > 0 && write_idx < old_count {
            maglev_KnaMap_i32_i32_EraseIf_Lambda_Lambda_438_3d6a7::maglev_call_LeafNode_ptr_ref_const_500b7(
                unshare_fn, leaf,
            );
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
                if KnaMapTest_RunRandomizedDifferentialAgainstStdMap_Lambda_207::<KnaMap_i32_i32>::call(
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
                maglev_KnaMap_i32_i32_EraseIf_Lambda_Lambda_485_5006b::maglev_call_LeafNode_ptr_ref_const_51c29(
                    unshare_fn, leaf,
                );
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
            if !KnaMapTest_RunRandomizedDifferentialAgainstStdMap_Lambda_207::<KnaMap_i32_i32>::call(
                (*this).pred,
                *KnaMap_i32_i32_LeafNode::key(*leaf, i),
                KnaMap_i32_i32_LeafNode::value(*leaf, i),
            ) {
                if write_idx != i {
                    pair::<i32, i32>::__Cr_op_assign_T_a1b69(
                        KnaMap_i32_i32_LeafNode::entries(*leaf).add(write_idx),
                        KnaMap_i32_i32_LeafNode::entries(*leaf).add(i),
                    );
                }
                write_idx = write_idx.wrapping_add(1);
            }
        }
        if !unshared && write_idx > 0 && write_idx < old_count {
            maglev_KnaMap_i32_i32_EraseIf_Lambda_Lambda_485_5006b::maglev_call_LeafNode_ptr_ref_const_51c29(
                unshare_fn, leaf,
            );
        }
        write_idx
    }
}

impl KnaMap_i32_i32_4_DestructivelyMergeWith_DefaultMergeFunc_0d9b_Lambda_551 {
    #[inline]
    pub unsafe fn maglev_call_i32_ref_i32_ref_i32_ref_const_f186c(
        this: *const Self,
        k: *const i32,
        lhs_val: i32,
        rhs_val: i32,
    ) -> bool {
        let keep_value = (*(*this).merge).call_i32_i32(k, lhs_val, rhs_val);
        keep_value
    }
}

impl maglev_KnaMap_i32_MockNodeInfo_4_DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_Lambda_551_5b643 {
    #[inline]
    pub unsafe fn maglev_call_i32_ref_MockNodeInfo_ref_MockNodeInfo_ref_const_d340b(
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
    pub unsafe fn maglev_call_i32_ref_MockNodeInfo_ref_MockNodeInfo_ref_const_c45f2(
        this: *const Self,
        k: *const i32,
        lhs_val: MockNodeInfo,
        rhs_val: *const MockNodeInfo,
    ) -> bool {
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
    pub unsafe fn call_KnaMap_i32_i32_4_ref(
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
    pub unsafe fn maglev_call_u32_ref_MockAvailableExpression_ref_MockAvailab_6442b(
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
    pub unsafe fn maglev_call_u32_ref_MockAvailableExpression_ref_MockAvailab_1113f(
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
            let k = KnaMap_i32_i32_4_LeafNode::key(*leaf, i);
            while KnaMap_i32_i32_4_const_iterator::op_ne((*this).rhs_it, (*this).rhs_end)
                && (*KnaMap_i32_i32_4_const_iterator::op_arrow((*this).rhs_it)).first < *k
            {
                KnaMap_i32_i32_4_const_iterator::maglev_op_inc_12c3b((*this).rhs_it);
            }
            let has_rhs = KnaMap_i32_i32_4_const_iterator::op_ne((*this).rhs_it, (*this).rhs_end)
                && (*KnaMap_i32_i32_4_const_iterator::op_arrow((*this).rhs_it)).first == *k;
            let rhs_val_ptr: *const i32 = if has_rhs {
                &raw const (*KnaMap_i32_i32_4_const_iterator::op_arrow((*this).rhs_it)).second
            } else {
                std::ptr::null::<i32>()
            };
            if has_rhs {
                KnaMap_i32_i32_4_const_iterator::maglev_op_inc_12c3b((*this).rhs_it);
            }
            if !has_rhs {
                continue;
            }
            if !unshared {
                let mut temp_val = *KnaMap_i32_i32_4_LeafNode::value(*leaf, i);
                let keep: bool = if has_rhs {
                    KnaMap_i32_i32_4_DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_Lambda_551::maglev_call_i32_ref_i32_ref_i32_ref_const_59f45((*this).eval_entry, k, &raw mut temp_val, rhs_val_ptr)
                } else {
                    (*(*this).keep_lhs_only).call::<i32, i32>(k, &raw mut temp_val)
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
                KnaMap_i32_i32_4_DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_Lambda_638::maglev_call_LeafNode_ptr_ref_const_e5159(unshare_fn, leaf);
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
                KnaMap_i32_i32_4_DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_Lambda_551::maglev_call_i32_ref_i32_ref_i32_ref_const_59f45((*this).eval_entry, k, KnaMap_i32_i32_4_LeafNode::value(*leaf, i), rhs_val_ptr)
            } else {
                (*(*this).keep_lhs_only).call::<i32, i32>(k, KnaMap_i32_i32_4_LeafNode::value(*leaf, i))
            };
            if keep {
                if write_idx != i {
                    pair::<i32, i32>::__Cr_op_assign_T_a1b69(
                        KnaMap_i32_i32_4_LeafNode::entries(*leaf).add(write_idx),
                        KnaMap_i32_i32_4_LeafNode::entries(*leaf).add(i),
                    );
                }
                write_idx = write_idx.wrapping_add(1);
            }
        }
        if !unshared && write_idx > 0 && write_idx < old_count {
            KnaMap_i32_i32_4_DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_Lambda_638::maglev_call_LeafNode_ptr_ref_const_e5159(unshare_fn, leaf);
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
            let k = KnaMap_i32_i32_4_LeafNode::key(*leaf, i);
            while KnaMap_i32_i32_4_const_iterator::op_ne((*this).rhs_it, (*this).rhs_end)
                && (*KnaMap_i32_i32_4_const_iterator::op_arrow((*this).rhs_it)).first < *k
            {
                KnaMap_i32_i32_4_const_iterator::maglev_op_inc_12c3b((*this).rhs_it);
            }
            let has_rhs = KnaMap_i32_i32_4_const_iterator::op_ne((*this).rhs_it, (*this).rhs_end)
                && (*KnaMap_i32_i32_4_const_iterator::op_arrow((*this).rhs_it)).first == *k;
            let rhs_val_ptr: *const i32 = if has_rhs {
                &raw const (*KnaMap_i32_i32_4_const_iterator::op_arrow((*this).rhs_it)).second
            } else {
                std::ptr::null::<i32>()
            };
            if has_rhs {
                KnaMap_i32_i32_4_const_iterator::maglev_op_inc_12c3b((*this).rhs_it);
            }
            if !has_rhs {
                continue;
            }
            if !unshared {
                let mut temp_val = *KnaMap_i32_i32_4_LeafNode::value(*leaf, i);
                let keep: bool = if has_rhs {
                    KnaMap_i32_i32_4_DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_Lambda_551::maglev_call_i32_ref_i32_ref_i32_ref_const_59f45((*this).eval_entry, k, &raw mut temp_val, rhs_val_ptr)
                } else {
                    (*(*this).keep_lhs_only).call::<i32, i32>(k, &raw mut temp_val)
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
                KnaMap_i32_i32_4_DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_Lambda_694::maglev_call_LeafNode_ptr_ref_const_37529(unshare_fn, leaf);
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
                KnaMap_i32_i32_4_DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_Lambda_551::maglev_call_i32_ref_i32_ref_i32_ref_const_59f45((*this).eval_entry, k, KnaMap_i32_i32_4_LeafNode::value(*leaf, i), rhs_val_ptr)
            } else {
                (*(*this).keep_lhs_only).call::<i32, i32>(k, KnaMap_i32_i32_4_LeafNode::value(*leaf, i))
            };
            if keep {
                if write_idx != i {
                    pair::<i32, i32>::__Cr_op_assign_T_a1b69(
                        KnaMap_i32_i32_4_LeafNode::entries(*leaf).add(write_idx),
                        KnaMap_i32_i32_4_LeafNode::entries(*leaf).add(i),
                    );
                }
                write_idx = write_idx.wrapping_add(1);
            }
        }
        if !unshared && write_idx > 0 && write_idx < old_count {
            KnaMap_i32_i32_4_DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_Lambda_694::maglev_call_LeafNode_ptr_ref_const_37529(unshare_fn, leaf);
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
            let k = KnaMap_i32_i32_4_LeafNode::key(*leaf, i);
            while KnaMap_i32_i32_4_const_iterator::op_ne((*this).rhs_it, (*this).rhs_end)
                && (*KnaMap_i32_i32_4_const_iterator::op_arrow((*this).rhs_it)).first < *k
            {
                KnaMap_i32_i32_4_const_iterator::maglev_op_inc_12c3b((*this).rhs_it);
            }
            let has_rhs = KnaMap_i32_i32_4_const_iterator::op_ne((*this).rhs_it, (*this).rhs_end)
                && (*KnaMap_i32_i32_4_const_iterator::op_arrow((*this).rhs_it)).first == *k;
            let rhs_val_ptr: *const i32 = if has_rhs {
                &raw const (*KnaMap_i32_i32_4_const_iterator::op_arrow((*this).rhs_it)).second
            } else {
                std::ptr::null::<i32>()
            };
            if has_rhs {
                KnaMap_i32_i32_4_const_iterator::maglev_op_inc_12c3b((*this).rhs_it);
            }
            if !unshared {
                let mut temp_val = *KnaMap_i32_i32_4_LeafNode::value(*leaf, i);
                let keep: bool = if has_rhs {
                    KnaMap_i32_i32_4_DestructivelyMergeWith_Lambda_Lambda_Lambda_551::maglev_call_i32_ref_i32_ref_i32_ref_const_1cb21((*this).eval_entry, k, &raw mut temp_val, *rhs_val_ptr)
                } else {
                    KnaMapTest_RunRandomizedDifferentialAgainstStdMap_Lambda_268::<KnaMap_i32_i32_4>::call(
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
                KnaMap_i32_i32_4_DestructivelyMergeWith_Lambda_Lambda_Lambda_638::maglev_call_LeafNode_ptr_ref_const_e5159(unshare_fn, leaf);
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
                KnaMap_i32_i32_4_DestructivelyMergeWith_Lambda_Lambda_Lambda_551::maglev_call_i32_ref_i32_ref_i32_ref_const_1cb21((*this).eval_entry, k, KnaMap_i32_i32_4_LeafNode::value(*leaf, i), *rhs_val_ptr)
            } else {
                KnaMapTest_RunRandomizedDifferentialAgainstStdMap_Lambda_268::<KnaMap_i32_i32_4>::call(
                    (*this).keep_lhs_only,
                    k,
                    KnaMap_i32_i32_4_LeafNode::value(*leaf, i),
                )
            };
            if keep {
                if write_idx != i {
                    pair::<i32, i32>::__Cr_op_assign_T_a1b69(
                        KnaMap_i32_i32_4_LeafNode::entries(*leaf).add(write_idx),
                        KnaMap_i32_i32_4_LeafNode::entries(*leaf).add(i),
                    );
                }
                write_idx = write_idx.wrapping_add(1);
            }
        }
        if !unshared && write_idx > 0 && write_idx < old_count {
            KnaMap_i32_i32_4_DestructivelyMergeWith_Lambda_Lambda_Lambda_638::maglev_call_LeafNode_ptr_ref_const_e5159(
                unshare_fn, leaf,
            );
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
            let k = KnaMap_i32_i32_4_LeafNode::key(*leaf, i);
            while KnaMap_i32_i32_4_const_iterator::op_ne((*this).rhs_it, (*this).rhs_end)
                && (*KnaMap_i32_i32_4_const_iterator::op_arrow((*this).rhs_it)).first < *k
            {
                KnaMap_i32_i32_4_const_iterator::maglev_op_inc_12c3b((*this).rhs_it);
            }
            let has_rhs = KnaMap_i32_i32_4_const_iterator::op_ne((*this).rhs_it, (*this).rhs_end)
                && (*KnaMap_i32_i32_4_const_iterator::op_arrow((*this).rhs_it)).first == *k;
            let rhs_val_ptr: *const i32 = if has_rhs {
                &raw const (*KnaMap_i32_i32_4_const_iterator::op_arrow((*this).rhs_it)).second
            } else {
                std::ptr::null::<i32>()
            };
            if has_rhs {
                KnaMap_i32_i32_4_const_iterator::maglev_op_inc_12c3b((*this).rhs_it);
            }
            if !unshared {
                let mut temp_val = *KnaMap_i32_i32_4_LeafNode::value(*leaf, i);
                let keep: bool = if has_rhs {
                    KnaMap_i32_i32_4_DestructivelyMergeWith_Lambda_Lambda_Lambda_551::maglev_call_i32_ref_i32_ref_i32_ref_const_1cb21((*this).eval_entry, k, &raw mut temp_val, *rhs_val_ptr)
                } else {
                    KnaMapTest_RunRandomizedDifferentialAgainstStdMap_Lambda_268::<KnaMap_i32_i32_4>::call(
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
                KnaMap_i32_i32_4_DestructivelyMergeWith_Lambda_Lambda_Lambda_694::maglev_call_LeafNode_ptr_ref_const_37529(unshare_fn, leaf);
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
                KnaMap_i32_i32_4_DestructivelyMergeWith_Lambda_Lambda_Lambda_551::maglev_call_i32_ref_i32_ref_i32_ref_const_1cb21((*this).eval_entry, k, KnaMap_i32_i32_4_LeafNode::value(*leaf, i), *rhs_val_ptr)
            } else {
                KnaMapTest_RunRandomizedDifferentialAgainstStdMap_Lambda_268::<KnaMap_i32_i32_4>::call(
                    (*this).keep_lhs_only,
                    k,
                    KnaMap_i32_i32_4_LeafNode::value(*leaf, i),
                )
            };
            if keep {
                if write_idx != i {
                    pair::<i32, i32>::__Cr_op_assign_T_a1b69(
                        KnaMap_i32_i32_4_LeafNode::entries(*leaf).add(write_idx),
                        KnaMap_i32_i32_4_LeafNode::entries(*leaf).add(i),
                    );
                }
                write_idx = write_idx.wrapping_add(1);
            }
        }
        if !unshared && write_idx > 0 && write_idx < old_count {
            KnaMap_i32_i32_4_DestructivelyMergeWith_Lambda_Lambda_Lambda_694::maglev_call_LeafNode_ptr_ref_const_37529(
                unshare_fn, leaf,
            );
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
            let k = KnaMap_i32_i32_4_LeafNode::key(*leaf, i);
            while KnaMap_i32_i32_4_const_iterator::op_ne((*this).rhs_it, (*this).rhs_end)
                && (*KnaMap_i32_i32_4_const_iterator::op_arrow((*this).rhs_it)).first < *k
            {
                KnaMap_i32_i32_4_const_iterator::maglev_op_inc_12c3b((*this).rhs_it);
            }
            let has_rhs = KnaMap_i32_i32_4_const_iterator::op_ne((*this).rhs_it, (*this).rhs_end)
                && (*KnaMap_i32_i32_4_const_iterator::op_arrow((*this).rhs_it)).first == *k;
            let rhs_val_ptr: *const i32 = if has_rhs {
                &raw const (*KnaMap_i32_i32_4_const_iterator::op_arrow((*this).rhs_it)).second
            } else {
                std::ptr::null::<i32>()
            };
            if has_rhs {
                KnaMap_i32_i32_4_const_iterator::maglev_op_inc_12c3b((*this).rhs_it);
            }
            if !has_rhs {
                continue;
            }
            if !unshared {
                let mut temp_val = *KnaMap_i32_i32_4_LeafNode::value(*leaf, i);
                let keep: bool = if has_rhs {
                    KnaMap_i32_i32_4_DestructivelyMergeWith_DefaultMergeFunc_0d9b_Lambda_551::maglev_call_i32_ref_i32_ref_i32_ref_const_f186c((*this).eval_entry, k, temp_val, *rhs_val_ptr)
                } else {
                    (*(*this).keep_lhs_only).call::<i32, i32>(k, &raw mut temp_val)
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
                KnaMap_i32_i32_4_DestructivelyMergeWith_DefaultMergeFunc_0d9b_Lambda_638::maglev_call_LeafNode_ptr_ref_const_e5159(unshare_fn, leaf);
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
                KnaMap_i32_i32_4_DestructivelyMergeWith_DefaultMergeFunc_0d9b_Lambda_551::maglev_call_i32_ref_i32_ref_i32_ref_const_f186c((*this).eval_entry, k, *KnaMap_i32_i32_4_LeafNode::value(*leaf, i), *rhs_val_ptr)
            } else {
                (*(*this).keep_lhs_only).call::<i32, i32>(k, KnaMap_i32_i32_4_LeafNode::value(*leaf, i))
            };
            if keep {
                if write_idx != i {
                    pair::<i32, i32>::__Cr_op_assign_T_a1b69(
                        KnaMap_i32_i32_4_LeafNode::entries(*leaf).add(write_idx),
                        KnaMap_i32_i32_4_LeafNode::entries(*leaf).add(i),
                    );
                }
                write_idx = write_idx.wrapping_add(1);
            }
        }
        if !unshared && write_idx > 0 && write_idx < old_count {
            KnaMap_i32_i32_4_DestructivelyMergeWith_DefaultMergeFunc_0d9b_Lambda_638::maglev_call_LeafNode_ptr_ref_const_e5159(unshare_fn, leaf);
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
            let k = KnaMap_i32_i32_4_LeafNode::key(*leaf, i);
            while KnaMap_i32_i32_4_const_iterator::op_ne((*this).rhs_it, (*this).rhs_end)
                && (*KnaMap_i32_i32_4_const_iterator::op_arrow((*this).rhs_it)).first < *k
            {
                KnaMap_i32_i32_4_const_iterator::maglev_op_inc_12c3b((*this).rhs_it);
            }
            let has_rhs = KnaMap_i32_i32_4_const_iterator::op_ne((*this).rhs_it, (*this).rhs_end)
                && (*KnaMap_i32_i32_4_const_iterator::op_arrow((*this).rhs_it)).first == *k;
            let rhs_val_ptr: *const i32 = if has_rhs {
                &raw const (*KnaMap_i32_i32_4_const_iterator::op_arrow((*this).rhs_it)).second
            } else {
                std::ptr::null::<i32>()
            };
            if has_rhs {
                KnaMap_i32_i32_4_const_iterator::maglev_op_inc_12c3b((*this).rhs_it);
            }
            if !has_rhs {
                continue;
            }
            if !unshared {
                let mut temp_val = *KnaMap_i32_i32_4_LeafNode::value(*leaf, i);
                let keep: bool = if has_rhs {
                    KnaMap_i32_i32_4_DestructivelyMergeWith_DefaultMergeFunc_0d9b_Lambda_551::maglev_call_i32_ref_i32_ref_i32_ref_const_f186c((*this).eval_entry, k, temp_val, *rhs_val_ptr)
                } else {
                    (*(*this).keep_lhs_only).call::<i32, i32>(k, &raw mut temp_val)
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
                KnaMap_i32_i32_4_DestructivelyMergeWith_DefaultMergeFunc_0d9b_Lambda_694::maglev_call_LeafNode_ptr_ref_const_37529(unshare_fn, leaf);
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
                KnaMap_i32_i32_4_DestructivelyMergeWith_DefaultMergeFunc_0d9b_Lambda_551::maglev_call_i32_ref_i32_ref_i32_ref_const_f186c((*this).eval_entry, k, *KnaMap_i32_i32_4_LeafNode::value(*leaf, i), *rhs_val_ptr)
            } else {
                (*(*this).keep_lhs_only).call::<i32, i32>(k, KnaMap_i32_i32_4_LeafNode::value(*leaf, i))
            };
            if keep {
                if write_idx != i {
                    pair::<i32, i32>::__Cr_op_assign_T_a1b69(
                        KnaMap_i32_i32_4_LeafNode::entries(*leaf).add(write_idx),
                        KnaMap_i32_i32_4_LeafNode::entries(*leaf).add(i),
                    );
                }
                write_idx = write_idx.wrapping_add(1);
            }
        }
        if !unshared && write_idx > 0 && write_idx < old_count {
            KnaMap_i32_i32_4_DestructivelyMergeWith_DefaultMergeFunc_0d9b_Lambda_694::maglev_call_LeafNode_ptr_ref_const_37529(unshare_fn, leaf);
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
            let k = KnaMap_i32_i32_LeafNode::key(*leaf, i);
            while KnaMap_i32_i32_const_iterator::op_ne((*this).rhs_it, (*this).rhs_end)
                && (*KnaMap_i32_i32_const_iterator::op_arrow((*this).rhs_it)).first < *k
            {
                KnaMap_i32_i32_const_iterator::maglev_op_inc_d4afb((*this).rhs_it);
            }
            let has_rhs = KnaMap_i32_i32_const_iterator::op_ne((*this).rhs_it, (*this).rhs_end)
                && (*KnaMap_i32_i32_const_iterator::op_arrow((*this).rhs_it)).first == *k;
            let rhs_val_ptr: *const i32 = if has_rhs {
                &raw const (*KnaMap_i32_i32_const_iterator::op_arrow((*this).rhs_it)).second
            } else {
                std::ptr::null::<i32>()
            };
            if has_rhs {
                KnaMap_i32_i32_const_iterator::maglev_op_inc_d4afb((*this).rhs_it);
            }
            if !has_rhs {
                continue;
            }
            if !unshared {
                let mut temp_val = *KnaMap_i32_i32_LeafNode::value(*leaf, i);
                let keep: bool = if has_rhs {
                    KnaMap_i32_i32_DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_Lambda_551::maglev_call_i32_ref_i32_ref_i32_ref_const_59f45((*this).eval_entry, k, &raw mut temp_val, rhs_val_ptr)
                } else {
                    (*(*this).keep_lhs_only).call::<i32, i32>(k, &raw mut temp_val)
                };
                if !keep {
                    continue;
                }
                if write_idx == i && KnaMap_i32_i32::ValueEquals(temp_val, *KnaMap_i32_i32_LeafNode::value(*leaf, i)) {
                    write_idx = write_idx.wrapping_add(1);
                    continue;
                }
                KnaMap_i32_i32_DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_Lambda_638::maglev_call_LeafNode_ptr_ref_const_f8325(unshare_fn, leaf);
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
                KnaMap_i32_i32_DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_Lambda_551::maglev_call_i32_ref_i32_ref_i32_ref_const_59f45((*this).eval_entry, k, KnaMap_i32_i32_LeafNode::value(*leaf, i), rhs_val_ptr)
            } else {
                (*(*this).keep_lhs_only).call::<i32, i32>(k, KnaMap_i32_i32_LeafNode::value(*leaf, i))
            };
            if keep {
                if write_idx != i {
                    pair::<i32, i32>::__Cr_op_assign_T_a1b69(
                        KnaMap_i32_i32_LeafNode::entries(*leaf).add(write_idx),
                        KnaMap_i32_i32_LeafNode::entries(*leaf).add(i),
                    );
                }
                write_idx = write_idx.wrapping_add(1);
            }
        }
        if !unshared && write_idx > 0 && write_idx < old_count {
            KnaMap_i32_i32_DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_Lambda_638::maglev_call_LeafNode_ptr_ref_const_f8325(unshare_fn, leaf);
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
            let k = KnaMap_i32_i32_LeafNode::key(*leaf, i);
            while KnaMap_i32_i32_const_iterator::op_ne((*this).rhs_it, (*this).rhs_end)
                && (*KnaMap_i32_i32_const_iterator::op_arrow((*this).rhs_it)).first < *k
            {
                KnaMap_i32_i32_const_iterator::maglev_op_inc_d4afb((*this).rhs_it);
            }
            let has_rhs = KnaMap_i32_i32_const_iterator::op_ne((*this).rhs_it, (*this).rhs_end)
                && (*KnaMap_i32_i32_const_iterator::op_arrow((*this).rhs_it)).first == *k;
            let rhs_val_ptr: *const i32 = if has_rhs {
                &raw const (*KnaMap_i32_i32_const_iterator::op_arrow((*this).rhs_it)).second
            } else {
                std::ptr::null::<i32>()
            };
            if has_rhs {
                KnaMap_i32_i32_const_iterator::maglev_op_inc_d4afb((*this).rhs_it);
            }
            if !has_rhs {
                continue;
            }
            if !unshared {
                let mut temp_val = *KnaMap_i32_i32_LeafNode::value(*leaf, i);
                let keep: bool = if has_rhs {
                    KnaMap_i32_i32_DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_Lambda_551::maglev_call_i32_ref_i32_ref_i32_ref_const_59f45((*this).eval_entry, k, &raw mut temp_val, rhs_val_ptr)
                } else {
                    (*(*this).keep_lhs_only).call::<i32, i32>(k, &raw mut temp_val)
                };
                if !keep {
                    continue;
                }
                if write_idx == i && KnaMap_i32_i32::ValueEquals(temp_val, *KnaMap_i32_i32_LeafNode::value(*leaf, i)) {
                    write_idx = write_idx.wrapping_add(1);
                    continue;
                }
                KnaMap_i32_i32_DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_Lambda_694::maglev_call_LeafNode_ptr_ref_const_25ce1(unshare_fn, leaf);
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
                KnaMap_i32_i32_DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_Lambda_551::maglev_call_i32_ref_i32_ref_i32_ref_const_59f45((*this).eval_entry, k, KnaMap_i32_i32_LeafNode::value(*leaf, i), rhs_val_ptr)
            } else {
                (*(*this).keep_lhs_only).call::<i32, i32>(k, KnaMap_i32_i32_LeafNode::value(*leaf, i))
            };
            if keep {
                if write_idx != i {
                    pair::<i32, i32>::__Cr_op_assign_T_a1b69(
                        KnaMap_i32_i32_LeafNode::entries(*leaf).add(write_idx),
                        KnaMap_i32_i32_LeafNode::entries(*leaf).add(i),
                    );
                }
                write_idx = write_idx.wrapping_add(1);
            }
        }
        if !unshared && write_idx > 0 && write_idx < old_count {
            KnaMap_i32_i32_DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_Lambda_694::maglev_call_LeafNode_ptr_ref_const_25ce1(unshare_fn, leaf);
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
            let k = KnaMap_i32_i32_LeafNode::key(*leaf, i);
            while KnaMap_i32_i32_const_iterator::op_ne((*this).rhs_it, (*this).rhs_end)
                && (*KnaMap_i32_i32_const_iterator::op_arrow((*this).rhs_it)).first < *k
            {
                KnaMap_i32_i32_const_iterator::maglev_op_inc_d4afb((*this).rhs_it);
            }
            let has_rhs = KnaMap_i32_i32_const_iterator::op_ne((*this).rhs_it, (*this).rhs_end)
                && (*KnaMap_i32_i32_const_iterator::op_arrow((*this).rhs_it)).first == *k;
            let rhs_val_ptr: *const i32 = if has_rhs {
                &raw const (*KnaMap_i32_i32_const_iterator::op_arrow((*this).rhs_it)).second
            } else {
                std::ptr::null::<i32>()
            };
            if has_rhs {
                KnaMap_i32_i32_const_iterator::maglev_op_inc_d4afb((*this).rhs_it);
            }
            if !unshared {
                let mut temp_val = *KnaMap_i32_i32_LeafNode::value(*leaf, i);
                let keep: bool = if has_rhs {
                    KnaMap_i32_i32_DestructivelyMergeWith_Lambda_Lambda_Lambda_551::maglev_call_i32_ref_i32_ref_i32_ref_const_1cb21((*this).eval_entry, k, &raw mut temp_val, *rhs_val_ptr)
                } else {
                    KnaMapTest_RunRandomizedDifferentialAgainstStdMap_Lambda_268::<KnaMap_i32_i32>::call(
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
                KnaMap_i32_i32_DestructivelyMergeWith_Lambda_Lambda_Lambda_638::maglev_call_LeafNode_ptr_ref_const_f8325(unshare_fn, leaf);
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
                KnaMap_i32_i32_DestructivelyMergeWith_Lambda_Lambda_Lambda_551::maglev_call_i32_ref_i32_ref_i32_ref_const_1cb21((*this).eval_entry, k, KnaMap_i32_i32_LeafNode::value(*leaf, i), *rhs_val_ptr)
            } else {
                KnaMapTest_RunRandomizedDifferentialAgainstStdMap_Lambda_268::<KnaMap_i32_i32>::call(
                    (*this).keep_lhs_only,
                    k,
                    KnaMap_i32_i32_LeafNode::value(*leaf, i),
                )
            };
            if keep {
                if write_idx != i {
                    pair::<i32, i32>::__Cr_op_assign_T_a1b69(
                        KnaMap_i32_i32_LeafNode::entries(*leaf).add(write_idx),
                        KnaMap_i32_i32_LeafNode::entries(*leaf).add(i),
                    );
                }
                write_idx = write_idx.wrapping_add(1);
            }
        }
        if !unshared && write_idx > 0 && write_idx < old_count {
            KnaMap_i32_i32_DestructivelyMergeWith_Lambda_Lambda_Lambda_638::maglev_call_LeafNode_ptr_ref_const_f8325(
                unshare_fn, leaf,
            );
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
            let k = KnaMap_i32_i32_LeafNode::key(*leaf, i);
            while KnaMap_i32_i32_const_iterator::op_ne((*this).rhs_it, (*this).rhs_end)
                && (*KnaMap_i32_i32_const_iterator::op_arrow((*this).rhs_it)).first < *k
            {
                KnaMap_i32_i32_const_iterator::maglev_op_inc_d4afb((*this).rhs_it);
            }
            let has_rhs = KnaMap_i32_i32_const_iterator::op_ne((*this).rhs_it, (*this).rhs_end)
                && (*KnaMap_i32_i32_const_iterator::op_arrow((*this).rhs_it)).first == *k;
            let rhs_val_ptr: *const i32 = if has_rhs {
                &raw const (*KnaMap_i32_i32_const_iterator::op_arrow((*this).rhs_it)).second
            } else {
                std::ptr::null::<i32>()
            };
            if has_rhs {
                KnaMap_i32_i32_const_iterator::maglev_op_inc_d4afb((*this).rhs_it);
            }
            if !unshared {
                let mut temp_val = *KnaMap_i32_i32_LeafNode::value(*leaf, i);
                let keep: bool = if has_rhs {
                    KnaMap_i32_i32_DestructivelyMergeWith_Lambda_Lambda_Lambda_551::maglev_call_i32_ref_i32_ref_i32_ref_const_1cb21((*this).eval_entry, k, &raw mut temp_val, *rhs_val_ptr)
                } else {
                    KnaMapTest_RunRandomizedDifferentialAgainstStdMap_Lambda_268::<KnaMap_i32_i32>::call(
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
                KnaMap_i32_i32_DestructivelyMergeWith_Lambda_Lambda_Lambda_694::maglev_call_LeafNode_ptr_ref_const_25ce1(unshare_fn, leaf);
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
                KnaMap_i32_i32_DestructivelyMergeWith_Lambda_Lambda_Lambda_551::maglev_call_i32_ref_i32_ref_i32_ref_const_1cb21((*this).eval_entry, k, KnaMap_i32_i32_LeafNode::value(*leaf, i), *rhs_val_ptr)
            } else {
                KnaMapTest_RunRandomizedDifferentialAgainstStdMap_Lambda_268::<KnaMap_i32_i32>::call(
                    (*this).keep_lhs_only,
                    k,
                    KnaMap_i32_i32_LeafNode::value(*leaf, i),
                )
            };
            if keep {
                if write_idx != i {
                    pair::<i32, i32>::__Cr_op_assign_T_a1b69(
                        KnaMap_i32_i32_LeafNode::entries(*leaf).add(write_idx),
                        KnaMap_i32_i32_LeafNode::entries(*leaf).add(i),
                    );
                }
                write_idx = write_idx.wrapping_add(1);
            }
        }
        if !unshared && write_idx > 0 && write_idx < old_count {
            KnaMap_i32_i32_DestructivelyMergeWith_Lambda_Lambda_Lambda_694::maglev_call_LeafNode_ptr_ref_const_25ce1(
                unshare_fn, leaf,
            );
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
            let k = KnaMap_i32_MockNodeInfo_4_LeafNode::key(*leaf, i);
            while KnaMap_i32_MockNodeInfo_4_const_iterator::op_ne((*this).rhs_it, (*this).rhs_end)
                && (*KnaMap_i32_MockNodeInfo_4_const_iterator::op_arrow((*this).rhs_it)).first < *k
            {
                KnaMap_i32_MockNodeInfo_4_const_iterator::maglev_op_inc_12c3b((*this).rhs_it);
            }
            let has_rhs = KnaMap_i32_MockNodeInfo_4_const_iterator::op_ne((*this).rhs_it, (*this).rhs_end)
                && (*KnaMap_i32_MockNodeInfo_4_const_iterator::op_arrow((*this).rhs_it)).first == *k;
            let rhs_val_ptr: *const MockNodeInfo = if has_rhs {
                &raw const (*KnaMap_i32_MockNodeInfo_4_const_iterator::op_arrow((*this).rhs_it)).second
            } else {
                std::ptr::null::<MockNodeInfo>()
            };
            if has_rhs {
                KnaMap_i32_MockNodeInfo_4_const_iterator::maglev_op_inc_12c3b((*this).rhs_it);
            }
            if !has_rhs {
                continue;
            }
            if !unshared {
                let mut temp_val = *KnaMap_i32_MockNodeInfo_4_LeafNode::value(*leaf, i);
                let keep: bool = if has_rhs {
                    maglev_KnaMap_i32_MockNodeInfo_4_DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_Lambda_551_5b643::maglev_call_i32_ref_MockNodeInfo_ref_MockNodeInfo_ref_const_d340b((*this).eval_entry, k, &raw mut temp_val, rhs_val_ptr)
                } else {
                    (*(*this).keep_lhs_only).call::<i32, MockNodeInfo>(k, &raw mut temp_val)
                };
                if !keep {
                    continue;
                }
                if write_idx == i
                    && <maglev_KnaMap_a6f8b<i32, MockNodeInfo>>::ValueEquals_MockNodeInfo_ref(
                        temp_val,
                        *KnaMap_i32_MockNodeInfo_4_LeafNode::value(*leaf, i),
                    )
                {
                    write_idx = write_idx.wrapping_add(1);
                    continue;
                }
                maglev_KnaMap_i32_MockNodeInfo_4_DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_Lambda_638_9abc1::maglev_call_LeafNode_ptr_ref_const_e5159(unshare_fn, leaf);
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
                maglev_KnaMap_i32_MockNodeInfo_4_DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_Lambda_551_5b643::maglev_call_i32_ref_MockNodeInfo_ref_MockNodeInfo_ref_const_d340b((*this).eval_entry, k, KnaMap_i32_MockNodeInfo_4_LeafNode::value(*leaf, i), rhs_val_ptr)
            } else {
                (*(*this).keep_lhs_only)
                    .call::<i32, MockNodeInfo>(k, KnaMap_i32_MockNodeInfo_4_LeafNode::value(*leaf, i))
            };
            if keep {
                if write_idx != i {
                    pair::<i32, MockNodeInfo>::__Cr_op_assign_T_a1b69(
                        KnaMap_i32_MockNodeInfo_4_LeafNode::entries(*leaf).add(write_idx),
                        KnaMap_i32_MockNodeInfo_4_LeafNode::entries(*leaf).add(i),
                    );
                }
                write_idx = write_idx.wrapping_add(1);
            }
        }
        if !unshared && write_idx > 0 && write_idx < old_count {
            maglev_KnaMap_i32_MockNodeInfo_4_DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_Lambda_638_9abc1::maglev_call_LeafNode_ptr_ref_const_e5159(unshare_fn, leaf);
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
            let k = KnaMap_i32_MockNodeInfo_4_LeafNode::key(*leaf, i);
            while KnaMap_i32_MockNodeInfo_4_const_iterator::op_ne((*this).rhs_it, (*this).rhs_end)
                && (*KnaMap_i32_MockNodeInfo_4_const_iterator::op_arrow((*this).rhs_it)).first < *k
            {
                KnaMap_i32_MockNodeInfo_4_const_iterator::maglev_op_inc_12c3b((*this).rhs_it);
            }
            let has_rhs = KnaMap_i32_MockNodeInfo_4_const_iterator::op_ne((*this).rhs_it, (*this).rhs_end)
                && (*KnaMap_i32_MockNodeInfo_4_const_iterator::op_arrow((*this).rhs_it)).first == *k;
            let rhs_val_ptr: *const MockNodeInfo = if has_rhs {
                &raw const (*KnaMap_i32_MockNodeInfo_4_const_iterator::op_arrow((*this).rhs_it)).second
            } else {
                std::ptr::null::<MockNodeInfo>()
            };
            if has_rhs {
                KnaMap_i32_MockNodeInfo_4_const_iterator::maglev_op_inc_12c3b((*this).rhs_it);
            }
            if !has_rhs {
                continue;
            }
            if !unshared {
                let mut temp_val = *KnaMap_i32_MockNodeInfo_4_LeafNode::value(*leaf, i);
                let keep: bool = if has_rhs {
                    maglev_KnaMap_i32_MockNodeInfo_4_DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_Lambda_551_5b643::maglev_call_i32_ref_MockNodeInfo_ref_MockNodeInfo_ref_const_d340b((*this).eval_entry, k, &raw mut temp_val, rhs_val_ptr)
                } else {
                    (*(*this).keep_lhs_only).call::<i32, MockNodeInfo>(k, &raw mut temp_val)
                };
                if !keep {
                    continue;
                }
                if write_idx == i
                    && <maglev_KnaMap_a6f8b<i32, MockNodeInfo>>::ValueEquals_MockNodeInfo_ref(
                        temp_val,
                        *KnaMap_i32_MockNodeInfo_4_LeafNode::value(*leaf, i),
                    )
                {
                    write_idx = write_idx.wrapping_add(1);
                    continue;
                }
                maglev_KnaMap_i32_MockNodeInfo_4_DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_Lambda_694_6f5e3::maglev_call_LeafNode_ptr_ref_const_37529(unshare_fn, leaf);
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
                maglev_KnaMap_i32_MockNodeInfo_4_DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_Lambda_551_5b643::maglev_call_i32_ref_MockNodeInfo_ref_MockNodeInfo_ref_const_d340b((*this).eval_entry, k, KnaMap_i32_MockNodeInfo_4_LeafNode::value(*leaf, i), rhs_val_ptr)
            } else {
                (*(*this).keep_lhs_only)
                    .call::<i32, MockNodeInfo>(k, KnaMap_i32_MockNodeInfo_4_LeafNode::value(*leaf, i))
            };
            if keep {
                if write_idx != i {
                    pair::<i32, MockNodeInfo>::__Cr_op_assign_T_a1b69(
                        KnaMap_i32_MockNodeInfo_4_LeafNode::entries(*leaf).add(write_idx),
                        KnaMap_i32_MockNodeInfo_4_LeafNode::entries(*leaf).add(i),
                    );
                }
                write_idx = write_idx.wrapping_add(1);
            }
        }
        if !unshared && write_idx > 0 && write_idx < old_count {
            maglev_KnaMap_i32_MockNodeInfo_4_DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_Lambda_694_6f5e3::maglev_call_LeafNode_ptr_ref_const_37529(unshare_fn, leaf);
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
            let k = KnaMap_i32_MockNodeInfo_4_LeafNode::key(*leaf, i);
            while KnaMap_i32_MockNodeInfo_4_const_iterator::op_ne((*this).rhs_it, (*this).rhs_end)
                && (*KnaMap_i32_MockNodeInfo_4_const_iterator::op_arrow((*this).rhs_it)).first < *k
            {
                KnaMap_i32_MockNodeInfo_4_const_iterator::maglev_op_inc_12c3b((*this).rhs_it);
            }
            let has_rhs = KnaMap_i32_MockNodeInfo_4_const_iterator::op_ne((*this).rhs_it, (*this).rhs_end)
                && (*KnaMap_i32_MockNodeInfo_4_const_iterator::op_arrow((*this).rhs_it)).first == *k;
            let rhs_val_ptr: *const MockNodeInfo = if has_rhs {
                &raw const (*KnaMap_i32_MockNodeInfo_4_const_iterator::op_arrow((*this).rhs_it)).second
            } else {
                std::ptr::null::<MockNodeInfo>()
            };
            if has_rhs {
                KnaMap_i32_MockNodeInfo_4_const_iterator::maglev_op_inc_12c3b((*this).rhs_it);
            }
            if !has_rhs {
                continue;
            }
            if !unshared {
                let mut temp_val = *KnaMap_i32_MockNodeInfo_4_LeafNode::value(*leaf, i);
                let keep: bool = if has_rhs {
                    maglev_KnaMap_i32_MockNodeInfo_4_DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_Lambda_551_7ab15::maglev_call_i32_ref_MockNodeInfo_ref_MockNodeInfo_ref_const_c45f2((*this).eval_entry, k, temp_val, rhs_val_ptr)
                } else {
                    (*(*this).keep_lhs_only).call::<i32, MockNodeInfo>(k, &raw mut temp_val)
                };
                if !keep {
                    continue;
                }
                if write_idx == i
                    && <maglev_KnaMap_a6f8b<i32, MockNodeInfo>>::ValueEquals_MockNodeInfo_ref(
                        temp_val,
                        *KnaMap_i32_MockNodeInfo_4_LeafNode::value(*leaf, i),
                    )
                {
                    write_idx = write_idx.wrapping_add(1);
                    continue;
                }
                maglev_KnaMap_i32_MockNodeInfo_4_DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_Lambda_638_9bc11::maglev_call_LeafNode_ptr_ref_const_e5159(unshare_fn, leaf);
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
                maglev_KnaMap_i32_MockNodeInfo_4_DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_Lambda_551_7ab15::maglev_call_i32_ref_MockNodeInfo_ref_MockNodeInfo_ref_const_c45f2((*this).eval_entry, k, *KnaMap_i32_MockNodeInfo_4_LeafNode::value(*leaf, i), rhs_val_ptr)
            } else {
                (*(*this).keep_lhs_only)
                    .call::<i32, MockNodeInfo>(k, KnaMap_i32_MockNodeInfo_4_LeafNode::value(*leaf, i))
            };
            if keep {
                if write_idx != i {
                    pair::<i32, MockNodeInfo>::__Cr_op_assign_T_a1b69(
                        KnaMap_i32_MockNodeInfo_4_LeafNode::entries(*leaf).add(write_idx),
                        KnaMap_i32_MockNodeInfo_4_LeafNode::entries(*leaf).add(i),
                    );
                }
                write_idx = write_idx.wrapping_add(1);
            }
        }
        if !unshared && write_idx > 0 && write_idx < old_count {
            maglev_KnaMap_i32_MockNodeInfo_4_DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_Lambda_638_9bc11::maglev_call_LeafNode_ptr_ref_const_e5159(unshare_fn, leaf);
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
            let k = KnaMap_i32_MockNodeInfo_4_LeafNode::key(*leaf, i);
            while KnaMap_i32_MockNodeInfo_4_const_iterator::op_ne((*this).rhs_it, (*this).rhs_end)
                && (*KnaMap_i32_MockNodeInfo_4_const_iterator::op_arrow((*this).rhs_it)).first < *k
            {
                KnaMap_i32_MockNodeInfo_4_const_iterator::maglev_op_inc_12c3b((*this).rhs_it);
            }
            let has_rhs = KnaMap_i32_MockNodeInfo_4_const_iterator::op_ne((*this).rhs_it, (*this).rhs_end)
                && (*KnaMap_i32_MockNodeInfo_4_const_iterator::op_arrow((*this).rhs_it)).first == *k;
            let rhs_val_ptr: *const MockNodeInfo = if has_rhs {
                &raw const (*KnaMap_i32_MockNodeInfo_4_const_iterator::op_arrow((*this).rhs_it)).second
            } else {
                std::ptr::null::<MockNodeInfo>()
            };
            if has_rhs {
                KnaMap_i32_MockNodeInfo_4_const_iterator::maglev_op_inc_12c3b((*this).rhs_it);
            }
            if !has_rhs {
                continue;
            }
            if !unshared {
                let mut temp_val = *KnaMap_i32_MockNodeInfo_4_LeafNode::value(*leaf, i);
                let keep: bool = if has_rhs {
                    maglev_KnaMap_i32_MockNodeInfo_4_DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_Lambda_551_7ab15::maglev_call_i32_ref_MockNodeInfo_ref_MockNodeInfo_ref_const_c45f2((*this).eval_entry, k, temp_val, rhs_val_ptr)
                } else {
                    (*(*this).keep_lhs_only).call::<i32, MockNodeInfo>(k, &raw mut temp_val)
                };
                if !keep {
                    continue;
                }
                if write_idx == i
                    && <maglev_KnaMap_a6f8b<i32, MockNodeInfo>>::ValueEquals_MockNodeInfo_ref(
                        temp_val,
                        *KnaMap_i32_MockNodeInfo_4_LeafNode::value(*leaf, i),
                    )
                {
                    write_idx = write_idx.wrapping_add(1);
                    continue;
                }
                maglev_KnaMap_i32_MockNodeInfo_4_DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_Lambda_694_8b0a1::maglev_call_LeafNode_ptr_ref_const_37529(unshare_fn, leaf);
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
                maglev_KnaMap_i32_MockNodeInfo_4_DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_Lambda_551_7ab15::maglev_call_i32_ref_MockNodeInfo_ref_MockNodeInfo_ref_const_c45f2((*this).eval_entry, k, *KnaMap_i32_MockNodeInfo_4_LeafNode::value(*leaf, i), rhs_val_ptr)
            } else {
                (*(*this).keep_lhs_only)
                    .call::<i32, MockNodeInfo>(k, KnaMap_i32_MockNodeInfo_4_LeafNode::value(*leaf, i))
            };
            if keep {
                if write_idx != i {
                    pair::<i32, MockNodeInfo>::__Cr_op_assign_T_a1b69(
                        KnaMap_i32_MockNodeInfo_4_LeafNode::entries(*leaf).add(write_idx),
                        KnaMap_i32_MockNodeInfo_4_LeafNode::entries(*leaf).add(i),
                    );
                }
                write_idx = write_idx.wrapping_add(1);
            }
        }
        if !unshared && write_idx > 0 && write_idx < old_count {
            maglev_KnaMap_i32_MockNodeInfo_4_DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_Lambda_694_8b0a1::maglev_call_LeafNode_ptr_ref_const_37529(unshare_fn, leaf);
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
            let k = KnaMap_i32_KnaMap_i32_i32_4_4_LeafNode::key(*leaf, i);
            while KnaMap_i32_KnaMap_i32_i32_4_4_const_iterator::op_ne((*this).rhs_it, (*this).rhs_end)
                && (*KnaMap_i32_KnaMap_i32_i32_4_4_const_iterator::op_arrow((*this).rhs_it)).first < *k
            {
                KnaMap_i32_KnaMap_i32_i32_4_4_const_iterator::maglev_op_inc_12c3b((*this).rhs_it);
            }
            let has_rhs = KnaMap_i32_KnaMap_i32_i32_4_4_const_iterator::op_ne((*this).rhs_it, (*this).rhs_end)
                && (*KnaMap_i32_KnaMap_i32_i32_4_4_const_iterator::op_arrow((*this).rhs_it)).first == *k;
            let rhs_val_ptr: *const KnaMap_i32_i32_4 = if has_rhs {
                &raw const (*KnaMap_i32_KnaMap_i32_i32_4_4_const_iterator::op_arrow((*this).rhs_it)).second
            } else {
                std::ptr::null::<KnaMap_i32_i32_4>()
            };
            if has_rhs {
                KnaMap_i32_KnaMap_i32_i32_4_4_const_iterator::maglev_op_inc_12c3b((*this).rhs_it);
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
                        KnaMap_i32_KnaMap_i32_i32_4_4_DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_Lambda_638::maglev_call_LeafNode_ptr_ref_const_a873b(unshare_fn, leaf);
                        unshared = true;
                        pair::<i32, KnaMap_i32_i32_4>::op_assign_pair_i32_KnaMap_i32_i32_4_ref(
                            KnaMap_i32_KnaMap_i32_i32_4_4_LeafNode::entries(*leaf).add(write_idx),
                            KnaMap_i32_KnaMap_i32_i32_4_4_LeafNode::entries(*leaf).add(i),
                        );
                    }
                    write_idx = write_idx.wrapping_add(1);
                    continue;
                }
                let mut temp_val = KnaMap_i32_i32_4::new(KnaMap_i32_KnaMap_i32_i32_4_4_LeafNode::value(*leaf, i));
                let _temp_val = rt::guard(&raw mut temp_val);
                let keep: bool = if has_rhs {
                    KnaMap_i32_KnaMap_i32_i32_4_4_DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_Lambda_551::call_KnaMap_i32_i32_4_ref((*this).eval_entry, k, &raw mut temp_val, rhs_val_ptr)
                } else {
                    (*(*this).keep_lhs_only).call::<i32, KnaMap_i32_i32_4>(k, &raw mut temp_val)
                };
                if !keep {
                    continue;
                }
                if write_idx == i
                    && KnaMap_i32_KnaMap_i32_i32_4_4::ValueEquals_KnaMap_i32_i32_4_ref(
                        &raw const temp_val,
                        KnaMap_i32_KnaMap_i32_i32_4_4_LeafNode::value(*leaf, i),
                    )
                {
                    write_idx = write_idx.wrapping_add(1);
                    continue;
                }
                KnaMap_i32_KnaMap_i32_i32_4_4_DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_Lambda_638::maglev_call_LeafNode_ptr_ref_const_a873b(unshare_fn, leaf);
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
                KnaMap_i32_KnaMap_i32_i32_4_4_DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_Lambda_551::call_KnaMap_i32_i32_4_ref((*this).eval_entry, k, KnaMap_i32_KnaMap_i32_i32_4_4_LeafNode::value(*leaf, i), rhs_val_ptr)
            } else {
                (*(*this).keep_lhs_only)
                    .call::<i32, KnaMap_i32_i32_4>(k, KnaMap_i32_KnaMap_i32_i32_4_4_LeafNode::value(*leaf, i))
            };
            if keep {
                if write_idx != i {
                    pair::<i32, KnaMap_i32_i32_4>::op_assign_pair_i32_KnaMap_i32_i32_4_ref(
                        KnaMap_i32_KnaMap_i32_i32_4_4_LeafNode::entries(*leaf).add(write_idx),
                        KnaMap_i32_KnaMap_i32_i32_4_4_LeafNode::entries(*leaf).add(i),
                    );
                }
                write_idx = write_idx.wrapping_add(1);
            }
        }
        if !unshared && write_idx > 0 && write_idx < old_count {
            KnaMap_i32_KnaMap_i32_i32_4_4_DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_Lambda_638::maglev_call_LeafNode_ptr_ref_const_a873b(unshare_fn, leaf);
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
            let k = KnaMap_i32_KnaMap_i32_i32_4_4_LeafNode::key(*leaf, i);
            while KnaMap_i32_KnaMap_i32_i32_4_4_const_iterator::op_ne((*this).rhs_it, (*this).rhs_end)
                && (*KnaMap_i32_KnaMap_i32_i32_4_4_const_iterator::op_arrow((*this).rhs_it)).first < *k
            {
                KnaMap_i32_KnaMap_i32_i32_4_4_const_iterator::maglev_op_inc_12c3b((*this).rhs_it);
            }
            let has_rhs = KnaMap_i32_KnaMap_i32_i32_4_4_const_iterator::op_ne((*this).rhs_it, (*this).rhs_end)
                && (*KnaMap_i32_KnaMap_i32_i32_4_4_const_iterator::op_arrow((*this).rhs_it)).first == *k;
            let rhs_val_ptr: *const KnaMap_i32_i32_4 = if has_rhs {
                &raw const (*KnaMap_i32_KnaMap_i32_i32_4_4_const_iterator::op_arrow((*this).rhs_it)).second
            } else {
                std::ptr::null::<KnaMap_i32_i32_4>()
            };
            if has_rhs {
                KnaMap_i32_KnaMap_i32_i32_4_4_const_iterator::maglev_op_inc_12c3b((*this).rhs_it);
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
                        KnaMap_i32_KnaMap_i32_i32_4_4_DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_Lambda_694::maglev_call_LeafNode_ptr_ref_const_9f807(unshare_fn, leaf);
                        unshared = true;
                        pair::<i32, KnaMap_i32_i32_4>::op_assign_pair_i32_KnaMap_i32_i32_4_ref(
                            KnaMap_i32_KnaMap_i32_i32_4_4_LeafNode::entries(*leaf).add(write_idx),
                            KnaMap_i32_KnaMap_i32_i32_4_4_LeafNode::entries(*leaf).add(i),
                        );
                    }
                    write_idx = write_idx.wrapping_add(1);
                    continue;
                }
                let mut temp_val = KnaMap_i32_i32_4::new(KnaMap_i32_KnaMap_i32_i32_4_4_LeafNode::value(*leaf, i));
                let _temp_val = rt::guard(&raw mut temp_val);
                let keep: bool = if has_rhs {
                    KnaMap_i32_KnaMap_i32_i32_4_4_DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_Lambda_551::call_KnaMap_i32_i32_4_ref((*this).eval_entry, k, &raw mut temp_val, rhs_val_ptr)
                } else {
                    (*(*this).keep_lhs_only).call::<i32, KnaMap_i32_i32_4>(k, &raw mut temp_val)
                };
                if !keep {
                    continue;
                }
                if write_idx == i
                    && KnaMap_i32_KnaMap_i32_i32_4_4::ValueEquals_KnaMap_i32_i32_4_ref(
                        &raw const temp_val,
                        KnaMap_i32_KnaMap_i32_i32_4_4_LeafNode::value(*leaf, i),
                    )
                {
                    write_idx = write_idx.wrapping_add(1);
                    continue;
                }
                KnaMap_i32_KnaMap_i32_i32_4_4_DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_Lambda_694::maglev_call_LeafNode_ptr_ref_const_9f807(unshare_fn, leaf);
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
                KnaMap_i32_KnaMap_i32_i32_4_4_DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_Lambda_551::call_KnaMap_i32_i32_4_ref((*this).eval_entry, k, KnaMap_i32_KnaMap_i32_i32_4_4_LeafNode::value(*leaf, i), rhs_val_ptr)
            } else {
                (*(*this).keep_lhs_only)
                    .call::<i32, KnaMap_i32_i32_4>(k, KnaMap_i32_KnaMap_i32_i32_4_4_LeafNode::value(*leaf, i))
            };
            if keep {
                if write_idx != i {
                    pair::<i32, KnaMap_i32_i32_4>::op_assign_pair_i32_KnaMap_i32_i32_4_ref(
                        KnaMap_i32_KnaMap_i32_i32_4_4_LeafNode::entries(*leaf).add(write_idx),
                        KnaMap_i32_KnaMap_i32_i32_4_4_LeafNode::entries(*leaf).add(i),
                    );
                }
                write_idx = write_idx.wrapping_add(1);
            }
        }
        if !unshared && write_idx > 0 && write_idx < old_count {
            KnaMap_i32_KnaMap_i32_i32_4_4_DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_Lambda_694::maglev_call_LeafNode_ptr_ref_const_9f807(unshare_fn, leaf);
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
            let k = KnaMap_u32_MockAvailableExpression_4_LeafNode::key(*leaf, i);
            while KnaMap_u32_MockAvailableExpression_4_const_iterator::op_ne((*this).rhs_it, (*this).rhs_end)
                && (*KnaMap_u32_MockAvailableExpression_4_const_iterator::op_arrow((*this).rhs_it)).first < *k
            {
                KnaMap_u32_MockAvailableExpression_4_const_iterator::maglev_op_inc_12c3b((*this).rhs_it);
            }
            let has_rhs = KnaMap_u32_MockAvailableExpression_4_const_iterator::op_ne((*this).rhs_it, (*this).rhs_end)
                && (*KnaMap_u32_MockAvailableExpression_4_const_iterator::op_arrow((*this).rhs_it)).first == *k;
            let rhs_val_ptr: *const MockAvailableExpression = if has_rhs {
                &raw const (*KnaMap_u32_MockAvailableExpression_4_const_iterator::op_arrow((*this).rhs_it)).second
            } else {
                std::ptr::null::<MockAvailableExpression>()
            };
            if has_rhs {
                KnaMap_u32_MockAvailableExpression_4_const_iterator::maglev_op_inc_12c3b((*this).rhs_it);
            }
            if !has_rhs {
                continue;
            }
            if !unshared {
                let mut temp_val = *KnaMap_u32_MockAvailableExpression_4_LeafNode::value(*leaf, i);
                let keep: bool = if has_rhs {
                    maglev_KnaMap_u32_MockAvailableExpression_4_DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_Lambda_551_722f1::maglev_call_u32_ref_MockAvailableExpression_ref_MockAvailab_6442b((*this).eval_entry, k, temp_val, *rhs_val_ptr)
                } else {
                    (*(*this).keep_lhs_only).call::<u32, MockAvailableExpression>(k, &raw mut temp_val)
                };
                if !keep {
                    continue;
                }
                if write_idx == i
                    && <maglev_KnaMap_a6f8b<u32, MockAvailableExpression>>::ValueEquals_MockAvailableExpression_ref(
                        temp_val,
                        *KnaMap_u32_MockAvailableExpression_4_LeafNode::value(*leaf, i),
                    )
                {
                    write_idx = write_idx.wrapping_add(1);
                    continue;
                }
                maglev_KnaMap_u32_MockAvailableExpression_4_DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_Lambda_638_79bd2::maglev_call_LeafNode_ptr_ref_const_e5159(unshare_fn, leaf);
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
                maglev_KnaMap_u32_MockAvailableExpression_4_DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_Lambda_551_722f1::maglev_call_u32_ref_MockAvailableExpression_ref_MockAvailab_6442b((*this).eval_entry, k, *KnaMap_u32_MockAvailableExpression_4_LeafNode::value(*leaf, i), *rhs_val_ptr)
            } else {
                (*(*this).keep_lhs_only).call::<u32, MockAvailableExpression>(
                    k,
                    KnaMap_u32_MockAvailableExpression_4_LeafNode::value(*leaf, i),
                )
            };
            if keep {
                if write_idx != i {
                    pair::<u32, MockAvailableExpression>::__Cr_op_assign_T_a1b69(
                        KnaMap_u32_MockAvailableExpression_4_LeafNode::entries(*leaf).add(write_idx),
                        KnaMap_u32_MockAvailableExpression_4_LeafNode::entries(*leaf).add(i),
                    );
                }
                write_idx = write_idx.wrapping_add(1);
            }
        }
        if !unshared && write_idx > 0 && write_idx < old_count {
            maglev_KnaMap_u32_MockAvailableExpression_4_DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_Lambda_638_79bd2::maglev_call_LeafNode_ptr_ref_const_e5159(unshare_fn, leaf);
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
            let k = KnaMap_u32_MockAvailableExpression_4_LeafNode::key(*leaf, i);
            while KnaMap_u32_MockAvailableExpression_4_const_iterator::op_ne((*this).rhs_it, (*this).rhs_end)
                && (*KnaMap_u32_MockAvailableExpression_4_const_iterator::op_arrow((*this).rhs_it)).first < *k
            {
                KnaMap_u32_MockAvailableExpression_4_const_iterator::maglev_op_inc_12c3b((*this).rhs_it);
            }
            let has_rhs = KnaMap_u32_MockAvailableExpression_4_const_iterator::op_ne((*this).rhs_it, (*this).rhs_end)
                && (*KnaMap_u32_MockAvailableExpression_4_const_iterator::op_arrow((*this).rhs_it)).first == *k;
            let rhs_val_ptr: *const MockAvailableExpression = if has_rhs {
                &raw const (*KnaMap_u32_MockAvailableExpression_4_const_iterator::op_arrow((*this).rhs_it)).second
            } else {
                std::ptr::null::<MockAvailableExpression>()
            };
            if has_rhs {
                KnaMap_u32_MockAvailableExpression_4_const_iterator::maglev_op_inc_12c3b((*this).rhs_it);
            }
            if !has_rhs {
                continue;
            }
            if !unshared {
                let mut temp_val = *KnaMap_u32_MockAvailableExpression_4_LeafNode::value(*leaf, i);
                let keep: bool = if has_rhs {
                    maglev_KnaMap_u32_MockAvailableExpression_4_DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_Lambda_551_722f1::maglev_call_u32_ref_MockAvailableExpression_ref_MockAvailab_6442b((*this).eval_entry, k, temp_val, *rhs_val_ptr)
                } else {
                    (*(*this).keep_lhs_only).call::<u32, MockAvailableExpression>(k, &raw mut temp_val)
                };
                if !keep {
                    continue;
                }
                if write_idx == i
                    && <maglev_KnaMap_a6f8b<u32, MockAvailableExpression>>::ValueEquals_MockAvailableExpression_ref(
                        temp_val,
                        *KnaMap_u32_MockAvailableExpression_4_LeafNode::value(*leaf, i),
                    )
                {
                    write_idx = write_idx.wrapping_add(1);
                    continue;
                }
                maglev_KnaMap_u32_MockAvailableExpression_4_DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_Lambda_694_7a864::maglev_call_LeafNode_ptr_ref_const_37529(unshare_fn, leaf);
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
                maglev_KnaMap_u32_MockAvailableExpression_4_DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_Lambda_551_722f1::maglev_call_u32_ref_MockAvailableExpression_ref_MockAvailab_6442b((*this).eval_entry, k, *KnaMap_u32_MockAvailableExpression_4_LeafNode::value(*leaf, i), *rhs_val_ptr)
            } else {
                (*(*this).keep_lhs_only).call::<u32, MockAvailableExpression>(
                    k,
                    KnaMap_u32_MockAvailableExpression_4_LeafNode::value(*leaf, i),
                )
            };
            if keep {
                if write_idx != i {
                    pair::<u32, MockAvailableExpression>::__Cr_op_assign_T_a1b69(
                        KnaMap_u32_MockAvailableExpression_4_LeafNode::entries(*leaf).add(write_idx),
                        KnaMap_u32_MockAvailableExpression_4_LeafNode::entries(*leaf).add(i),
                    );
                }
                write_idx = write_idx.wrapping_add(1);
            }
        }
        if !unshared && write_idx > 0 && write_idx < old_count {
            maglev_KnaMap_u32_MockAvailableExpression_4_DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_Lambda_694_7a864::maglev_call_LeafNode_ptr_ref_const_37529(unshare_fn, leaf);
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
            let k = KnaMap_u32_MockAvailableExpression_4_LeafNode::key(*leaf, i);
            while KnaMap_u32_MockAvailableExpression_4_const_iterator::op_ne((*this).rhs_it, (*this).rhs_end)
                && (*KnaMap_u32_MockAvailableExpression_4_const_iterator::op_arrow((*this).rhs_it)).first < *k
            {
                KnaMap_u32_MockAvailableExpression_4_const_iterator::maglev_op_inc_12c3b((*this).rhs_it);
            }
            let has_rhs = KnaMap_u32_MockAvailableExpression_4_const_iterator::op_ne((*this).rhs_it, (*this).rhs_end)
                && (*KnaMap_u32_MockAvailableExpression_4_const_iterator::op_arrow((*this).rhs_it)).first == *k;
            let rhs_val_ptr: *const MockAvailableExpression = if has_rhs {
                &raw const (*KnaMap_u32_MockAvailableExpression_4_const_iterator::op_arrow((*this).rhs_it)).second
            } else {
                std::ptr::null::<MockAvailableExpression>()
            };
            if has_rhs {
                KnaMap_u32_MockAvailableExpression_4_const_iterator::maglev_op_inc_12c3b((*this).rhs_it);
            }
            if !has_rhs {
                continue;
            }
            if !unshared {
                let mut temp_val = *KnaMap_u32_MockAvailableExpression_4_LeafNode::value(*leaf, i);
                let keep: bool = if has_rhs {
                    maglev_KnaMap_u32_MockAvailableExpression_4_DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_Lambda_551_8f02b::maglev_call_u32_ref_MockAvailableExpression_ref_MockAvailab_1113f((*this).eval_entry, k, temp_val, *rhs_val_ptr)
                } else {
                    (*(*this).keep_lhs_only).call::<u32, MockAvailableExpression>(k, &raw mut temp_val)
                };
                if !keep {
                    continue;
                }
                if write_idx == i
                    && <maglev_KnaMap_a6f8b<u32, MockAvailableExpression>>::ValueEquals_MockAvailableExpression_ref(
                        temp_val,
                        *KnaMap_u32_MockAvailableExpression_4_LeafNode::value(*leaf, i),
                    )
                {
                    write_idx = write_idx.wrapping_add(1);
                    continue;
                }
                maglev_KnaMap_u32_MockAvailableExpression_4_DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_Lambda_638_75f22::maglev_call_LeafNode_ptr_ref_const_e5159(unshare_fn, leaf);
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
                maglev_KnaMap_u32_MockAvailableExpression_4_DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_Lambda_551_8f02b::maglev_call_u32_ref_MockAvailableExpression_ref_MockAvailab_1113f((*this).eval_entry, k, *KnaMap_u32_MockAvailableExpression_4_LeafNode::value(*leaf, i), *rhs_val_ptr)
            } else {
                (*(*this).keep_lhs_only).call::<u32, MockAvailableExpression>(
                    k,
                    KnaMap_u32_MockAvailableExpression_4_LeafNode::value(*leaf, i),
                )
            };
            if keep {
                if write_idx != i {
                    pair::<u32, MockAvailableExpression>::__Cr_op_assign_T_a1b69(
                        KnaMap_u32_MockAvailableExpression_4_LeafNode::entries(*leaf).add(write_idx),
                        KnaMap_u32_MockAvailableExpression_4_LeafNode::entries(*leaf).add(i),
                    );
                }
                write_idx = write_idx.wrapping_add(1);
            }
        }
        if !unshared && write_idx > 0 && write_idx < old_count {
            maglev_KnaMap_u32_MockAvailableExpression_4_DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_Lambda_638_75f22::maglev_call_LeafNode_ptr_ref_const_e5159(unshare_fn, leaf);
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
            let k = KnaMap_u32_MockAvailableExpression_4_LeafNode::key(*leaf, i);
            while KnaMap_u32_MockAvailableExpression_4_const_iterator::op_ne((*this).rhs_it, (*this).rhs_end)
                && (*KnaMap_u32_MockAvailableExpression_4_const_iterator::op_arrow((*this).rhs_it)).first < *k
            {
                KnaMap_u32_MockAvailableExpression_4_const_iterator::maglev_op_inc_12c3b((*this).rhs_it);
            }
            let has_rhs = KnaMap_u32_MockAvailableExpression_4_const_iterator::op_ne((*this).rhs_it, (*this).rhs_end)
                && (*KnaMap_u32_MockAvailableExpression_4_const_iterator::op_arrow((*this).rhs_it)).first == *k;
            let rhs_val_ptr: *const MockAvailableExpression = if has_rhs {
                &raw const (*KnaMap_u32_MockAvailableExpression_4_const_iterator::op_arrow((*this).rhs_it)).second
            } else {
                std::ptr::null::<MockAvailableExpression>()
            };
            if has_rhs {
                KnaMap_u32_MockAvailableExpression_4_const_iterator::maglev_op_inc_12c3b((*this).rhs_it);
            }
            if !has_rhs {
                continue;
            }
            if !unshared {
                let mut temp_val = *KnaMap_u32_MockAvailableExpression_4_LeafNode::value(*leaf, i);
                let keep: bool = if has_rhs {
                    maglev_KnaMap_u32_MockAvailableExpression_4_DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_Lambda_551_8f02b::maglev_call_u32_ref_MockAvailableExpression_ref_MockAvailab_1113f((*this).eval_entry, k, temp_val, *rhs_val_ptr)
                } else {
                    (*(*this).keep_lhs_only).call::<u32, MockAvailableExpression>(k, &raw mut temp_val)
                };
                if !keep {
                    continue;
                }
                if write_idx == i
                    && <maglev_KnaMap_a6f8b<u32, MockAvailableExpression>>::ValueEquals_MockAvailableExpression_ref(
                        temp_val,
                        *KnaMap_u32_MockAvailableExpression_4_LeafNode::value(*leaf, i),
                    )
                {
                    write_idx = write_idx.wrapping_add(1);
                    continue;
                }
                maglev_KnaMap_u32_MockAvailableExpression_4_DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_Lambda_694_4e682::maglev_call_LeafNode_ptr_ref_const_37529(unshare_fn, leaf);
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
                maglev_KnaMap_u32_MockAvailableExpression_4_DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_Lambda_551_8f02b::maglev_call_u32_ref_MockAvailableExpression_ref_MockAvailab_1113f((*this).eval_entry, k, *KnaMap_u32_MockAvailableExpression_4_LeafNode::value(*leaf, i), *rhs_val_ptr)
            } else {
                (*(*this).keep_lhs_only).call::<u32, MockAvailableExpression>(
                    k,
                    KnaMap_u32_MockAvailableExpression_4_LeafNode::value(*leaf, i),
                )
            };
            if keep {
                if write_idx != i {
                    pair::<u32, MockAvailableExpression>::__Cr_op_assign_T_a1b69(
                        KnaMap_u32_MockAvailableExpression_4_LeafNode::entries(*leaf).add(write_idx),
                        KnaMap_u32_MockAvailableExpression_4_LeafNode::entries(*leaf).add(i),
                    );
                }
                write_idx = write_idx.wrapping_add(1);
            }
        }
        if !unshared && write_idx > 0 && write_idx < old_count {
            maglev_KnaMap_u32_MockAvailableExpression_4_DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_Lambda_694_4e682::maglev_call_LeafNode_ptr_ref_const_37529(unshare_fn, leaf);
        }
        write_idx
    }
}

impl KnaMap_i32_KnaMap_i32_i32_4_4_DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_Lambda_638 {
    #[inline]
    pub unsafe fn maglev_call_LeafNode_ptr_ref_const_a873b(
        this: *const Self,
        l: *mut *mut KnaMap_i32_KnaMap_i32_i32_4_4_LeafNode,
    ) {
        *l = KnaMap_i32_KnaMap_i32_i32_4_4::maglev_UnshareLeaf_LeafNode_ptr_eb52a((*this).this_, *l);
        (*(*this).this_).root_ = *l as *mut KnaMap_i32_KnaMap_i32_i32_4_4_TreeNodeBase;
    }
}

impl KnaMap_i32_KnaMap_i32_i32_4_4_DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_Lambda_662 {
    #[inline]
    pub unsafe fn maglev_call_const_43b73(this: *const Self) {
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
        KnaMap_i32_KnaMap_i32_i32_4_4::maglev_Release_TreeNodeBase_ptr_3e755((*this).this_, (*(*this).this_).root_);
        (*(*this).this_).root_ = std::ptr::null_mut::<KnaMap_i32_KnaMap_i32_i32_4_4_TreeNodeBase>();
        base_SmallVector_LeafNode_ptr_64_b2964::base_reserve_usize_1a041(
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

impl KnaMap_i32_KnaMap_i32_i32_4_4_DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_Lambda_694 {
    #[inline]
    pub unsafe fn maglev_call_LeafNode_ptr_ref_const_9f807(
        this: *const Self,
        l: *mut *mut KnaMap_i32_KnaMap_i32_i32_4_4_LeafNode,
    ) {
        KnaMap_i32_KnaMap_i32_i32_4_4_DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_Lambda_662::maglev_call_const_43b73((*this).ensure_detached);
        if (**l).base.ref_count > 1 {
            *l = KnaMap_i32_KnaMap_i32_i32_4_4::maglev_UnshareLeaf_LeafNode_ptr_eb52a((*this).this_, *l);
        }
    }
}
