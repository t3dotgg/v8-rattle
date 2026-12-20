// Copyright 2026 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/maglev/hamt.h

use crate::lib::__bit::countr::countr_zero;
use crate::src::base::hashing::hash;
use crate::src::maglev::hamt::{HAMT, HAMT_Branch, HAMT_Leaf, HAMT_Node, hamt_merge_mode, kBits, kLeaf};
use crate::src::zone::zone::Zone;
use crate::test_::unittests::maglev::hamt_unittest::{
    HAMTTest_IntersectCollisions_Test_TestBody_Lambda,
    HAMTTest_IntersectDeepBranchCollapsesToCanonicalLeaf_Test_TestBody_Lambda,
    HAMTTest_IntersectDropsNonSharedKeys_Test_TestBody_Lambda,
    HAMTTest_IntersectWithSubsetReturnsOtherWithoutAllocating_Test_TestBody_Lambda,
    HAMTTest_IntersectWithoutChangesDoesNotAllocate_Test_TestBody_Lambda,
    HAMTTest_MergeIntoIsLeftJoin_Test_TestBody_Lambda, HAMTTest_MergeIntoWithOneChangeIsAPathCopy_Test_TestBody_Lambda,
    HAMTTest_MergeIntoWithoutChangesDoesNotAllocateWithCollisions_Test_TestBody_Lambda,
    HAMTTest_MergeIntoWithoutChangesDoesNotAllocate_Test_TestBody_Lambda,
};

impl HAMT<i32, i32> {
    #[inline]
    pub unsafe fn insert(this: *const Self, zone: *mut Zone, key: i32, value: i32) -> Self {
        let hash = rt::zeroed!(hash<i32>).call_i32_ref(key);
        Self::new_Node(Self::InsertRec(this, zone, (*this).root_, &raw const key, &raw const value, hash, 0))
    }

    #[inline]
    pub unsafe fn find(this: *const Self, key: *const i32) -> *const i32 {
        let hash = rt::zeroed!(hash<i32>).call_i32_ref(*key);
        (*this).FindHelper((*this).root_, key, hash, 0)
    }

    /// WARNING: This is not symmetrical.
    /// Merges 'other' into 'this'. If a key exists in both, 'f' is called to
    /// resolve the conflict: f(this_value, other_value).
    #[inline]
    pub unsafe fn maglev_merge_into_Lambda_ref_Zone_ptr_HAMT_i32_i32_ref_Lambda_ref_const_189_40ce1(
        this: *const Self,
        zone: *mut Zone,
        other: Self,
        f: *mut HAMTTest_MergeIntoIsLeftJoin_Test_TestBody_Lambda,
    ) -> Self {
        if (*this).root_.op_eq(other.root_) {
            return *this;
        }
        if (*this).root_.IsNull() {
            return *this;
        }
        if other.root_.IsNull() {
            return *this;
        }
        Self::new_Node(Self::maglev_MergeIntoRec_0_Lambda_ref_Zone_ptr_Node_Node_i32_Lambda_ref_const_515_88f96(
            this,
            zone,
            (*this).root_,
            other.root_,
            0,
            f,
        ))
    }

    #[inline]
    pub unsafe fn maglev_merge_into_Lambda_ref_Zone_ptr_HAMT_i32_i32_ref_Lambda_ref_const_189_fcf57(
        this: *const Self,
        zone: *mut Zone,
        other: Self,
        f: *mut HAMTTest_MergeIntoWithoutChangesDoesNotAllocate_Test_TestBody_Lambda,
    ) -> Self {
        if (*this).root_.op_eq(other.root_) {
            return *this;
        }
        if (*this).root_.IsNull() {
            return *this;
        }
        if other.root_.IsNull() {
            return *this;
        }
        Self::new_Node(Self::maglev_MergeIntoRec_0_Lambda_ref_Zone_ptr_Node_Node_i32_Lambda_ref_const_515_fb1a4(
            this,
            zone,
            (*this).root_,
            other.root_,
            0,
            f,
        ))
    }

    #[inline]
    pub unsafe fn maglev_merge_into_Lambda_ref_Zone_ptr_HAMT_i32_i32_ref_Lambda_ref_const_189_7cf45(
        this: *const Self,
        zone: *mut Zone,
        other: Self,
        f: *mut HAMTTest_MergeIntoWithoutChangesDoesNotAllocateWithCollisions_Test_TestBody_Lambda,
    ) -> Self {
        if (*this).root_.op_eq(other.root_) {
            return *this;
        }
        if (*this).root_.IsNull() {
            return *this;
        }
        if other.root_.IsNull() {
            return *this;
        }
        Self::new_Node(Self::maglev_MergeIntoRec_0_Lambda_ref_Zone_ptr_Node_Node_i32_Lambda_ref_const_515_12459(
            this,
            zone,
            (*this).root_,
            other.root_,
            0,
            f,
        ))
    }

    #[inline]
    pub unsafe fn maglev_merge_into_Lambda_ref_Zone_ptr_HAMT_i32_i32_ref_Lambda_ref_const_189_bff6b(
        this: *const Self,
        zone: *mut Zone,
        other: Self,
        f: *mut HAMTTest_MergeIntoWithOneChangeIsAPathCopy_Test_TestBody_Lambda,
    ) -> Self {
        if (*this).root_.op_eq(other.root_) {
            return *this;
        }
        if (*this).root_.IsNull() {
            return *this;
        }
        if other.root_.IsNull() {
            return *this;
        }
        Self::new_Node(Self::maglev_MergeIntoRec_0_Lambda_ref_Zone_ptr_Node_Node_i32_Lambda_ref_const_515_aa25e(
            this,
            zone,
            (*this).root_,
            other.root_,
            0,
            f,
        ))
    }

    #[inline]
    pub unsafe fn merge_into_fn_ref(
        this: *const Self,
        zone: *mut Zone,
        other: Self,
        f: Option<unsafe fn(i32, i32) -> i32>,
    ) -> Self {
        if (*this).root_.op_eq(other.root_) {
            return *this;
        }
        if (*this).root_.IsNull() {
            return *this;
        }
        if other.root_.IsNull() {
            return *this;
        }
        Self::new_Node(Self::MergeIntoRec_0_fn_ref(this, zone, (*this).root_, other.root_, 0, f))
    }

    /// Intersects 'this' and 'other'. Only keys present in both trees are kept,
    /// with their values combined via f(this_value, other_value). Shared subtrees
    /// are reused without calling 'f', so f(v, v) must be v.
    #[inline]
    pub unsafe fn maglev_intersect_Lambda_ref_Zone_ptr_HAMT_i32_i32_ref_Lambda_ref_const_202_e0d73(
        this: *const Self,
        zone: *mut Zone,
        other: Self,
        f: *mut HAMTTest_IntersectDropsNonSharedKeys_Test_TestBody_Lambda,
    ) -> Self {
        if (*this).root_.op_eq(other.root_) {
            return *this;
        }
        if (*this).root_.IsNull() || other.root_.IsNull() {
            return Self::new();
        }
        Self::new_Node(Self::maglev_MergeIntoRec_1_Lambda_ref_Zone_ptr_Node_Node_i32_Lambda_ref_const_515_c7732(
            this,
            zone,
            (*this).root_,
            other.root_,
            0,
            f,
        ))
    }

    #[inline]
    pub unsafe fn maglev_intersect_Lambda_ref_Zone_ptr_HAMT_i32_i32_ref_Lambda_ref_const_202_297dc(
        this: *const Self,
        zone: *mut Zone,
        other: Self,
        f: *mut HAMTTest_IntersectWithoutChangesDoesNotAllocate_Test_TestBody_Lambda,
    ) -> Self {
        if (*this).root_.op_eq(other.root_) {
            return *this;
        }
        if (*this).root_.IsNull() || other.root_.IsNull() {
            return Self::new();
        }
        Self::new_Node(Self::maglev_MergeIntoRec_1_Lambda_ref_Zone_ptr_Node_Node_i32_Lambda_ref_const_515_4786d(
            this,
            zone,
            (*this).root_,
            other.root_,
            0,
            f,
        ))
    }

    #[inline]
    pub unsafe fn maglev_intersect_Lambda_ref_Zone_ptr_HAMT_i32_i32_ref_Lambda_ref_const_202_36217(
        this: *const Self,
        zone: *mut Zone,
        other: Self,
        f: *mut HAMTTest_IntersectWithSubsetReturnsOtherWithoutAllocating_Test_TestBody_Lambda,
    ) -> Self {
        if (*this).root_.op_eq(other.root_) {
            return *this;
        }
        if (*this).root_.IsNull() || other.root_.IsNull() {
            return Self::new();
        }
        Self::new_Node(Self::maglev_MergeIntoRec_1_Lambda_ref_Zone_ptr_Node_Node_i32_Lambda_ref_const_515_35503(
            this,
            zone,
            (*this).root_,
            other.root_,
            0,
            f,
        ))
    }

    #[inline]
    pub unsafe fn maglev_intersect_Lambda_ref_Zone_ptr_HAMT_i32_i32_ref_Lambda_ref_const_202_89e6d(
        this: *const Self,
        zone: *mut Zone,
        other: Self,
        f: *mut HAMTTest_IntersectCollisions_Test_TestBody_Lambda,
    ) -> Self {
        if (*this).root_.op_eq(other.root_) {
            return *this;
        }
        if (*this).root_.IsNull() || other.root_.IsNull() {
            return Self::new();
        }
        Self::new_Node(Self::maglev_MergeIntoRec_1_Lambda_ref_Zone_ptr_Node_Node_i32_Lambda_ref_const_515_51672(
            this,
            zone,
            (*this).root_,
            other.root_,
            0,
            f,
        ))
    }

    #[inline]
    pub unsafe fn maglev_intersect_Lambda_ref_Zone_ptr_HAMT_i32_i32_ref_Lambda_ref_const_202_17187(
        this: *const Self,
        zone: *mut Zone,
        other: Self,
        f: *mut HAMTTest_IntersectDeepBranchCollapsesToCanonicalLeaf_Test_TestBody_Lambda,
    ) -> Self {
        if (*this).root_.op_eq(other.root_) {
            return *this;
        }
        if (*this).root_.IsNull() || other.root_.IsNull() {
            return Self::new();
        }
        Self::new_Node(Self::maglev_MergeIntoRec_1_Lambda_ref_Zone_ptr_Node_Node_i32_Lambda_ref_const_515_040e4(
            this,
            zone,
            (*this).root_,
            other.root_,
            0,
            f,
        ))
    }

    #[inline]
    pub unsafe fn intersect_fn_ref(
        this: *const Self,
        zone: *mut Zone,
        other: Self,
        f: Option<unsafe fn(i32, i32) -> i32>,
    ) -> Self {
        if (*this).root_.op_eq(other.root_) {
            return *this;
        }
        if (*this).root_.IsNull() || other.root_.IsNull() {
            return Self::new();
        }
        Self::new_Node(Self::MergeIntoRec_1_fn_ref(this, zone, (*this).root_, other.root_, 0, f))
    }

    pub const maglev_kWidth_25d06: i32 = 1 << kBits;

    pub const maglev_kMask_49d8e: i32 = Self::maglev_kWidth_25d06 - 1;

    /// Max shift done by the last level (max tree height).
    pub const maglev_kMaxShift_5f883: i32 = (size_of::<usize>() * 8 - kBits as usize) as i32;

    #[inline]
    pub unsafe fn InsertInCollisionListRec(
        this: *const Self,
        zone: *mut Zone,
        leaf: *mut HAMT_Leaf<i32, i32>,
        key: *const i32,
        value: *const i32,
        hash: usize,
    ) -> *mut HAMT_Leaf<i32, i32> {
        if leaf.is_null() {
            return (*this).NewLeaf(zone, *key, *value, hash, std::ptr::null_mut::<HAMT_Leaf<i32, i32>>());
        }
        if (*leaf).key == *key {
            if (*leaf).value == *value {
                return leaf;
            }
            return (*this).NewLeaf(zone, *key, *value, hash, (*leaf).next);
        }
        let new_next = Self::InsertInCollisionListRec(this, zone, (*leaf).next, key, value, hash);
        if new_next == (*leaf).next {
            return leaf;
        }
        (*this).NewLeaf(zone, (*leaf).key, (*leaf).value, (*leaf).hash, new_next)
    }

    #[inline]
    pub unsafe fn InsertInLeaf(
        this: *const Self,
        zone: *mut Zone,
        leaf: *mut HAMT_Leaf<i32, i32>,
        key: *const i32,
        value: *const i32,
        hash: usize,
        shift: i32,
    ) -> HAMT_Node<i32, i32> {
        // Same key.
        if (*leaf).key == *key {
            if (*leaf).value == *value {
                return HAMT_Node::<i32, i32>::new_Leaf_ptr(leaf);
            }
            return HAMT_Node::<i32, i32>::new_Leaf_ptr((*this).NewLeaf(zone, *key, *value, hash, (*leaf).next));
        }
        // Hash collision or max depth.
        if (*leaf).hash == hash || shift > Self::maglev_kMaxShift_5f883 {
            return HAMT_Node::<i32, i32>::new_Leaf_ptr(Self::InsertInCollisionListRec(
                this, zone, leaf, key, value, hash,
            ));
        }
        // Partial hash match. Add a new tree level: we need to push the existing
        // leaf deeper and insert the new key.
        let old_bit = (*leaf).hash.wrapping_shr(shift as u32) as i32 & Self::maglev_kMask_49d8e;
        let new_bit = hash.wrapping_shr(shift as u32) as i32 & Self::maglev_kMask_49d8e;
        // Bits are different, so we will stop in the next level.
        // Just create the branch directly.
        if old_bit != new_bit {
            let new_leaf = (*this).NewLeaf(zone, *key, *value, hash, std::ptr::null_mut::<HAMT_Leaf<i32, i32>>());
            let bitmap: u32 = 1u32.wrapping_shl(old_bit as u32) | 1u32.wrapping_shl(new_bit as u32);
            let branch = (*this).NewBranch(zone, bitmap, 2);
            HAMT_Branch::<i32, i32>::set_child(
                branch,
                0,
                HAMT_Node::<i32, i32>::new_Leaf_ptr(if old_bit < new_bit { leaf } else { new_leaf }),
            );
            HAMT_Branch::<i32, i32>::set_child(
                branch,
                1,
                HAMT_Node::<i32, i32>::new_Leaf_ptr(if old_bit < new_bit { new_leaf } else { leaf }),
            );
            return HAMT_Node::<i32, i32>::new_Branch_ptr(branch);
        }
        // Bitmaps are the same. Recurse.
        let child = Self::InsertRec(
            this,
            zone,
            HAMT_Node::<i32, i32>::new_Leaf_ptr(leaf),
            key,
            value,
            hash,
            shift.wrapping_add(kBits),
        );
        let branch = (*this).NewBranch(zone, 1u32.wrapping_shl(old_bit as u32), 1);
        HAMT_Branch::<i32, i32>::set_child(branch, 0, child);
        HAMT_Node::<i32, i32>::new_Branch_ptr(branch)
    }

    #[inline]
    pub unsafe fn InsertRec(
        this: *const Self,
        zone: *mut Zone,
        node: HAMT_Node<i32, i32>,
        key: *const i32,
        value: *const i32,
        hash: usize,
        shift: i32,
    ) -> HAMT_Node<i32, i32> {
        if node.IsNull() {
            return HAMT_Node::<i32, i32>::new_Leaf_ptr((*this).NewLeaf(
                zone,
                *key,
                *value,
                hash,
                std::ptr::null_mut::<HAMT_Leaf<i32, i32>>(),
            ));
        }
        if node.type_() == kLeaf {
            return Self::InsertInLeaf(this, zone, node.AsLeaf(), key, value, hash, shift);
        }
        // Branch case.
        let branch = node.AsBranch();
        let bit = hash.wrapping_shr(shift as u32) as i32 & Self::maglev_kMask_49d8e;
        let idx = HAMT_Branch::<i32, i32>::get_index(branch, bit);
        if HAMT_Branch::<i32, i32>::has_child_in_bit(branch, bit) {
            // Child already exits at this bit.
            let existing_child = HAMT_Branch::<i32, i32>::get_child(branch, idx);
            let new_child = Self::InsertRec(this, zone, existing_child, key, value, hash, shift.wrapping_add(kBits));
            // No change.
            if existing_child.op_eq(new_child) {
                return HAMT_Node::<i32, i32>::new_Branch_ptr(branch);
            }
            let copy = (*this).CloneBranch(zone, branch);
            HAMT_Branch::<i32, i32>::set_child(copy, idx, new_child);
            return HAMT_Node::<i32, i32>::new_Branch_ptr(copy);
        }
        // New bit. Add a new leaf and insert into a new copy of a branch node.
        let new_child = HAMT_Node::<i32, i32>::new_Leaf_ptr((*this).NewLeaf(
            zone,
            *key,
            *value,
            hash,
            std::ptr::null_mut::<HAMT_Leaf<i32, i32>>(),
        ));
        let new_map = (*branch).bitmap | 1u32.wrapping_shl(bit as u32);
        let old_count = HAMT_Branch::<i32, i32>::size(branch);
        let copy = (*this).NewBranch(zone, new_map, old_count.wrapping_add(1));
        let src = &raw mut (*branch).children as *mut HAMT_Node<i32, i32>;
        let dst = &raw mut (*copy).children as *mut HAMT_Node<i32, i32>;
        // Memcpy split around idx.
        if idx > 0 {
            rt::memcpy(
                dst as *mut rt::c_void,
                src as *const rt::c_void,
                (idx as usize).wrapping_mul(size_of::<HAMT_Node<i32, i32>>()),
            );
        }
        *dst.offset(idx as isize) = new_child;
        if idx < old_count {
            rt::memcpy(
                dst.offset(idx as isize).add(1) as *mut rt::c_void,
                src.offset(idx as isize) as *const rt::c_void,
                (old_count.wrapping_sub(idx) as usize).wrapping_mul(size_of::<HAMT_Node<i32, i32>>()),
            );
        }
        HAMT_Node::<i32, i32>::new_Branch_ptr(copy)
    }

    #[inline]
    pub unsafe fn FindHelper(
        self,
        mut node: HAMT_Node<i32, i32>,
        key: *const i32,
        hash: usize,
        mut shift: i32,
    ) -> *const i32 {
        while !node.IsNull() {
            if node.type_() == kLeaf {
                return self.FindInCollisionList(node.AsLeaf(), *key);
            }
            let branch = node.AsBranch() as *const HAMT_Branch<i32, i32>;
            let bit = hash.wrapping_shr(shift as u32) as i32 & Self::maglev_kMask_49d8e;
            if !HAMT_Branch::<i32, i32>::has_child_in_bit(branch, bit) {
                return std::ptr::null::<i32>();
            }
            let idx = HAMT_Branch::<i32, i32>::get_index(branch, bit);
            node = HAMT_Branch::<i32, i32>::get_child_const(branch, idx);
            shift = shift.wrapping_add(kBits);
        }
        std::ptr::null::<i32>()
    }

    #[inline]
    pub unsafe fn FindInCollisionList(self, list: *mut HAMT_Leaf<i32, i32>, key: i32) -> *mut i32 {
        let mut cur = list;
        while !cur.is_null() {
            if (*cur).key == key {
                return &raw mut (*cur).value;
            }
            cur = (*cur).next;
        }
        std::ptr::null_mut::<i32>()
    }

    /// Merges list2 into list1, i.e. keys that are only in list2 are dropped.
    /// A leaf is only reallocated if its value, or the value of a leaf behind it
    /// in the chain, actually changes.
    #[inline]
    pub unsafe fn maglev_MergeCollisionLists_1_Lambda_ref_Zone_ptr_Leaf_ptr_Leaf_ptr_Lambda_ref_const_465_186b4(
        this: *const Self,
        zone: *mut Zone,
        list1: *mut HAMT_Leaf<i32, i32>,
        list2: *mut HAMT_Leaf<i32, i32>,
        f: *mut HAMTTest_IntersectDropsNonSharedKeys_Test_TestBody_Lambda,
    ) -> *mut HAMT_Leaf<i32, i32> {
        if list1.is_null() {
            return std::ptr::null_mut::<HAMT_Leaf<i32, i32>>();
        }
        let new_next =
            Self::maglev_MergeCollisionLists_1_Lambda_ref_Zone_ptr_Leaf_ptr_Leaf_ptr_Lambda_ref_const_465_186b4(
                this,
                zone,
                (*list1).next,
                list2,
                f,
            );
        let value = (*this).FindInCollisionList(list2, (*list1).key);
        if 1 == hamt_merge_mode::kIntersect && value.is_null() {
            return new_next;
        }
        let merged: i32 = if !value.is_null() {
            HAMTTest_IntersectDropsNonSharedKeys_Test_TestBody_Lambda::call(f, (*list1).value, *value)
        } else {
            (*list1).value
        };
        if new_next == (*list1).next && merged == (*list1).value {
            return list1;
        }
        (*this).NewLeaf(zone, (*list1).key, merged, (*list1).hash, new_next)
    }

    #[inline]
    pub unsafe fn maglev_MergeCollisionLists_1_Lambda_ref_Zone_ptr_Leaf_ptr_Leaf_ptr_Lambda_ref_const_465_88c82(
        this: *const Self,
        zone: *mut Zone,
        list1: *mut HAMT_Leaf<i32, i32>,
        list2: *mut HAMT_Leaf<i32, i32>,
        f: *mut HAMTTest_IntersectWithoutChangesDoesNotAllocate_Test_TestBody_Lambda,
    ) -> *mut HAMT_Leaf<i32, i32> {
        if list1.is_null() {
            return std::ptr::null_mut::<HAMT_Leaf<i32, i32>>();
        }
        let new_next =
            Self::maglev_MergeCollisionLists_1_Lambda_ref_Zone_ptr_Leaf_ptr_Leaf_ptr_Lambda_ref_const_465_88c82(
                this,
                zone,
                (*list1).next,
                list2,
                f,
            );
        let value = (*this).FindInCollisionList(list2, (*list1).key);
        if 1 == hamt_merge_mode::kIntersect && value.is_null() {
            return new_next;
        }
        let merged: i32 = if !value.is_null() {
            HAMTTest_IntersectWithoutChangesDoesNotAllocate_Test_TestBody_Lambda::call(f, (*list1).value, *value)
        } else {
            (*list1).value
        };
        if new_next == (*list1).next && merged == (*list1).value {
            return list1;
        }
        (*this).NewLeaf(zone, (*list1).key, merged, (*list1).hash, new_next)
    }

    #[inline]
    pub unsafe fn maglev_MergeCollisionLists_1_Lambda_ref_Zone_ptr_Leaf_ptr_Leaf_ptr_Lambda_ref_const_465_1e9b2(
        this: *const Self,
        zone: *mut Zone,
        list1: *mut HAMT_Leaf<i32, i32>,
        list2: *mut HAMT_Leaf<i32, i32>,
        f: *mut HAMTTest_IntersectWithSubsetReturnsOtherWithoutAllocating_Test_TestBody_Lambda,
    ) -> *mut HAMT_Leaf<i32, i32> {
        if list1.is_null() {
            return std::ptr::null_mut::<HAMT_Leaf<i32, i32>>();
        }
        let new_next =
            Self::maglev_MergeCollisionLists_1_Lambda_ref_Zone_ptr_Leaf_ptr_Leaf_ptr_Lambda_ref_const_465_1e9b2(
                this,
                zone,
                (*list1).next,
                list2,
                f,
            );
        let value = (*this).FindInCollisionList(list2, (*list1).key);
        if 1 == hamt_merge_mode::kIntersect && value.is_null() {
            return new_next;
        }
        let merged: i32 = if !value.is_null() {
            HAMTTest_IntersectWithSubsetReturnsOtherWithoutAllocating_Test_TestBody_Lambda::call(
                f,
                (*list1).value,
                *value,
            )
        } else {
            (*list1).value
        };
        if new_next == (*list1).next && merged == (*list1).value {
            return list1;
        }
        (*this).NewLeaf(zone, (*list1).key, merged, (*list1).hash, new_next)
    }

    #[inline]
    pub unsafe fn maglev_MergeCollisionLists_1_Lambda_ref_Zone_ptr_Leaf_ptr_Leaf_ptr_Lambda_ref_const_465_1c3cc(
        this: *const Self,
        zone: *mut Zone,
        list1: *mut HAMT_Leaf<i32, i32>,
        list2: *mut HAMT_Leaf<i32, i32>,
        f: *mut HAMTTest_IntersectCollisions_Test_TestBody_Lambda,
    ) -> *mut HAMT_Leaf<i32, i32> {
        if list1.is_null() {
            return std::ptr::null_mut::<HAMT_Leaf<i32, i32>>();
        }
        let new_next =
            Self::maglev_MergeCollisionLists_1_Lambda_ref_Zone_ptr_Leaf_ptr_Leaf_ptr_Lambda_ref_const_465_1c3cc(
                this,
                zone,
                (*list1).next,
                list2,
                f,
            );
        let value = (*this).FindInCollisionList(list2, (*list1).key);
        if 1 == hamt_merge_mode::kIntersect && value.is_null() {
            return new_next;
        }
        let merged: i32 = if !value.is_null() {
            HAMTTest_IntersectCollisions_Test_TestBody_Lambda::call(f, (*list1).value, *value)
        } else {
            (*list1).value
        };
        if new_next == (*list1).next && merged == (*list1).value {
            return list1;
        }
        (*this).NewLeaf(zone, (*list1).key, merged, (*list1).hash, new_next)
    }

    #[inline]
    pub unsafe fn maglev_MergeCollisionLists_1_Lambda_ref_Zone_ptr_Leaf_ptr_Leaf_ptr_Lambda_ref_const_465_7db9e(
        this: *const Self,
        zone: *mut Zone,
        list1: *mut HAMT_Leaf<i32, i32>,
        list2: *mut HAMT_Leaf<i32, i32>,
        f: *mut HAMTTest_IntersectDeepBranchCollapsesToCanonicalLeaf_Test_TestBody_Lambda,
    ) -> *mut HAMT_Leaf<i32, i32> {
        if list1.is_null() {
            return std::ptr::null_mut::<HAMT_Leaf<i32, i32>>();
        }
        let new_next =
            Self::maglev_MergeCollisionLists_1_Lambda_ref_Zone_ptr_Leaf_ptr_Leaf_ptr_Lambda_ref_const_465_7db9e(
                this,
                zone,
                (*list1).next,
                list2,
                f,
            );
        let value = (*this).FindInCollisionList(list2, (*list1).key);
        if 1 == hamt_merge_mode::kIntersect && value.is_null() {
            return new_next;
        }
        let merged: i32 = if !value.is_null() {
            HAMTTest_IntersectDeepBranchCollapsesToCanonicalLeaf_Test_TestBody_Lambda::call(f, (*list1).value, *value)
        } else {
            (*list1).value
        };
        if new_next == (*list1).next && merged == (*list1).value {
            return list1;
        }
        (*this).NewLeaf(zone, (*list1).key, merged, (*list1).hash, new_next)
    }

    #[inline]
    pub unsafe fn maglev_MergeCollisionLists_0_Lambda_ref_Zone_ptr_Leaf_ptr_Leaf_ptr_Lambda_ref_const_465_4227e(
        this: *const Self,
        zone: *mut Zone,
        list1: *mut HAMT_Leaf<i32, i32>,
        list2: *mut HAMT_Leaf<i32, i32>,
        f: *mut HAMTTest_MergeIntoIsLeftJoin_Test_TestBody_Lambda,
    ) -> *mut HAMT_Leaf<i32, i32> {
        if list1.is_null() {
            return std::ptr::null_mut::<HAMT_Leaf<i32, i32>>();
        }
        let new_next =
            Self::maglev_MergeCollisionLists_0_Lambda_ref_Zone_ptr_Leaf_ptr_Leaf_ptr_Lambda_ref_const_465_4227e(
                this,
                zone,
                (*list1).next,
                list2,
                f,
            );
        let value = (*this).FindInCollisionList(list2, (*list1).key);
        if 0 == hamt_merge_mode::kIntersect && value.is_null() {
            return new_next;
        }
        let merged: i32 = if !value.is_null() {
            HAMTTest_MergeIntoIsLeftJoin_Test_TestBody_Lambda::call(f, (*list1).value, *value)
        } else {
            (*list1).value
        };
        if new_next == (*list1).next && merged == (*list1).value {
            return list1;
        }
        (*this).NewLeaf(zone, (*list1).key, merged, (*list1).hash, new_next)
    }

    #[inline]
    pub unsafe fn maglev_MergeCollisionLists_0_Lambda_ref_Zone_ptr_Leaf_ptr_Leaf_ptr_Lambda_ref_const_465_3c03b(
        this: *const Self,
        zone: *mut Zone,
        list1: *mut HAMT_Leaf<i32, i32>,
        list2: *mut HAMT_Leaf<i32, i32>,
        f: *mut HAMTTest_MergeIntoWithoutChangesDoesNotAllocate_Test_TestBody_Lambda,
    ) -> *mut HAMT_Leaf<i32, i32> {
        if list1.is_null() {
            return std::ptr::null_mut::<HAMT_Leaf<i32, i32>>();
        }
        let new_next =
            Self::maglev_MergeCollisionLists_0_Lambda_ref_Zone_ptr_Leaf_ptr_Leaf_ptr_Lambda_ref_const_465_3c03b(
                this,
                zone,
                (*list1).next,
                list2,
                f,
            );
        let value = (*this).FindInCollisionList(list2, (*list1).key);
        if 0 == hamt_merge_mode::kIntersect && value.is_null() {
            return new_next;
        }
        let merged: i32 = if !value.is_null() {
            HAMTTest_MergeIntoWithoutChangesDoesNotAllocate_Test_TestBody_Lambda::call(f, (*list1).value, *value)
        } else {
            (*list1).value
        };
        if new_next == (*list1).next && merged == (*list1).value {
            return list1;
        }
        (*this).NewLeaf(zone, (*list1).key, merged, (*list1).hash, new_next)
    }

    #[inline]
    pub unsafe fn maglev_MergeCollisionLists_0_Lambda_ref_Zone_ptr_Leaf_ptr_Leaf_ptr_Lambda_ref_const_465_dd63a(
        this: *const Self,
        zone: *mut Zone,
        list1: *mut HAMT_Leaf<i32, i32>,
        list2: *mut HAMT_Leaf<i32, i32>,
        f: *mut HAMTTest_MergeIntoWithoutChangesDoesNotAllocateWithCollisions_Test_TestBody_Lambda,
    ) -> *mut HAMT_Leaf<i32, i32> {
        if list1.is_null() {
            return std::ptr::null_mut::<HAMT_Leaf<i32, i32>>();
        }
        let new_next =
            Self::maglev_MergeCollisionLists_0_Lambda_ref_Zone_ptr_Leaf_ptr_Leaf_ptr_Lambda_ref_const_465_dd63a(
                this,
                zone,
                (*list1).next,
                list2,
                f,
            );
        let value = (*this).FindInCollisionList(list2, (*list1).key);
        if 0 == hamt_merge_mode::kIntersect && value.is_null() {
            return new_next;
        }
        let merged: i32 = if !value.is_null() {
            HAMTTest_MergeIntoWithoutChangesDoesNotAllocateWithCollisions_Test_TestBody_Lambda::call(
                f,
                (*list1).value,
                *value,
            )
        } else {
            (*list1).value
        };
        if new_next == (*list1).next && merged == (*list1).value {
            return list1;
        }
        (*this).NewLeaf(zone, (*list1).key, merged, (*list1).hash, new_next)
    }

    #[inline]
    pub unsafe fn maglev_MergeCollisionLists_0_Lambda_ref_Zone_ptr_Leaf_ptr_Leaf_ptr_Lambda_ref_const_465_024bf(
        this: *const Self,
        zone: *mut Zone,
        list1: *mut HAMT_Leaf<i32, i32>,
        list2: *mut HAMT_Leaf<i32, i32>,
        f: *mut HAMTTest_MergeIntoWithOneChangeIsAPathCopy_Test_TestBody_Lambda,
    ) -> *mut HAMT_Leaf<i32, i32> {
        if list1.is_null() {
            return std::ptr::null_mut::<HAMT_Leaf<i32, i32>>();
        }
        let new_next =
            Self::maglev_MergeCollisionLists_0_Lambda_ref_Zone_ptr_Leaf_ptr_Leaf_ptr_Lambda_ref_const_465_024bf(
                this,
                zone,
                (*list1).next,
                list2,
                f,
            );
        let value = (*this).FindInCollisionList(list2, (*list1).key);
        if 0 == hamt_merge_mode::kIntersect && value.is_null() {
            return new_next;
        }
        let merged: i32 = if !value.is_null() {
            HAMTTest_MergeIntoWithOneChangeIsAPathCopy_Test_TestBody_Lambda::call(f, (*list1).value, *value)
        } else {
            (*list1).value
        };
        if new_next == (*list1).next && merged == (*list1).value {
            return list1;
        }
        (*this).NewLeaf(zone, (*list1).key, merged, (*list1).hash, new_next)
    }

    #[inline]
    pub unsafe fn maglev_MergeIntoBranch_1_Lambda_ref_Zone_ptr_Branch_ptr_Leaf_ptr_i32_Lambda_ref_con_a8c30(
        this: *const Self,
        zone: *mut Zone,
        branch: *mut HAMT_Branch<i32, i32>,
        leaf: *mut HAMT_Leaf<i32, i32>,
        shift: i32,
        f: *mut HAMTTest_IntersectDropsNonSharedKeys_Test_TestBody_Lambda,
    ) -> HAMT_Node<i32, i32> {
        let bit = (*leaf).hash.wrapping_shr(shift as u32) as i32 & Self::maglev_kMask_49d8e;
        if !HAMT_Branch::<i32, i32>::has_child_in_bit(branch, bit) {
            return if 1 == hamt_merge_mode::kLeftJoin {
                HAMT_Node::<i32, i32>::new_Branch_ptr(branch)
            } else {
                HAMT_Node::<i32, i32>::new()
            };
        }
        let idx = HAMT_Branch::<i32, i32>::get_index(branch, bit);
        let merged = Self::maglev_MergeIntoRec_1_Lambda_ref_Zone_ptr_Node_Node_i32_Lambda_ref_const_515_c7732(
            this,
            zone,
            HAMT_Branch::<i32, i32>::get_child(branch, idx),
            HAMT_Node::<i32, i32>::new_Leaf_ptr(leaf),
            shift.wrapping_add(kBits),
            f,
        );
        merged
    }

    #[inline]
    pub unsafe fn maglev_MergeIntoBranch_1_Lambda_ref_Zone_ptr_Branch_ptr_Leaf_ptr_i32_Lambda_ref_con_d90e1(
        this: *const Self,
        zone: *mut Zone,
        branch: *mut HAMT_Branch<i32, i32>,
        leaf: *mut HAMT_Leaf<i32, i32>,
        shift: i32,
        f: *mut HAMTTest_IntersectWithoutChangesDoesNotAllocate_Test_TestBody_Lambda,
    ) -> HAMT_Node<i32, i32> {
        let bit = (*leaf).hash.wrapping_shr(shift as u32) as i32 & Self::maglev_kMask_49d8e;
        if !HAMT_Branch::<i32, i32>::has_child_in_bit(branch, bit) {
            return if 1 == hamt_merge_mode::kLeftJoin {
                HAMT_Node::<i32, i32>::new_Branch_ptr(branch)
            } else {
                HAMT_Node::<i32, i32>::new()
            };
        }
        let idx = HAMT_Branch::<i32, i32>::get_index(branch, bit);
        let merged = Self::maglev_MergeIntoRec_1_Lambda_ref_Zone_ptr_Node_Node_i32_Lambda_ref_const_515_4786d(
            this,
            zone,
            HAMT_Branch::<i32, i32>::get_child(branch, idx),
            HAMT_Node::<i32, i32>::new_Leaf_ptr(leaf),
            shift.wrapping_add(kBits),
            f,
        );
        merged
    }

    #[inline]
    pub unsafe fn maglev_MergeIntoBranch_1_Lambda_ref_Zone_ptr_Branch_ptr_Leaf_ptr_i32_Lambda_ref_con_0a2a4(
        this: *const Self,
        zone: *mut Zone,
        branch: *mut HAMT_Branch<i32, i32>,
        leaf: *mut HAMT_Leaf<i32, i32>,
        shift: i32,
        f: *mut HAMTTest_IntersectWithSubsetReturnsOtherWithoutAllocating_Test_TestBody_Lambda,
    ) -> HAMT_Node<i32, i32> {
        let bit = (*leaf).hash.wrapping_shr(shift as u32) as i32 & Self::maglev_kMask_49d8e;
        if !HAMT_Branch::<i32, i32>::has_child_in_bit(branch, bit) {
            return if 1 == hamt_merge_mode::kLeftJoin {
                HAMT_Node::<i32, i32>::new_Branch_ptr(branch)
            } else {
                HAMT_Node::<i32, i32>::new()
            };
        }
        let idx = HAMT_Branch::<i32, i32>::get_index(branch, bit);
        let merged = Self::maglev_MergeIntoRec_1_Lambda_ref_Zone_ptr_Node_Node_i32_Lambda_ref_const_515_35503(
            this,
            zone,
            HAMT_Branch::<i32, i32>::get_child(branch, idx),
            HAMT_Node::<i32, i32>::new_Leaf_ptr(leaf),
            shift.wrapping_add(kBits),
            f,
        );
        merged
    }

    #[inline]
    pub unsafe fn maglev_MergeIntoBranch_1_Lambda_ref_Zone_ptr_Branch_ptr_Leaf_ptr_i32_Lambda_ref_con_ad02f(
        this: *const Self,
        zone: *mut Zone,
        branch: *mut HAMT_Branch<i32, i32>,
        leaf: *mut HAMT_Leaf<i32, i32>,
        shift: i32,
        f: *mut HAMTTest_IntersectCollisions_Test_TestBody_Lambda,
    ) -> HAMT_Node<i32, i32> {
        let bit = (*leaf).hash.wrapping_shr(shift as u32) as i32 & Self::maglev_kMask_49d8e;
        if !HAMT_Branch::<i32, i32>::has_child_in_bit(branch, bit) {
            return if 1 == hamt_merge_mode::kLeftJoin {
                HAMT_Node::<i32, i32>::new_Branch_ptr(branch)
            } else {
                HAMT_Node::<i32, i32>::new()
            };
        }
        let idx = HAMT_Branch::<i32, i32>::get_index(branch, bit);
        let merged = Self::maglev_MergeIntoRec_1_Lambda_ref_Zone_ptr_Node_Node_i32_Lambda_ref_const_515_51672(
            this,
            zone,
            HAMT_Branch::<i32, i32>::get_child(branch, idx),
            HAMT_Node::<i32, i32>::new_Leaf_ptr(leaf),
            shift.wrapping_add(kBits),
            f,
        );
        merged
    }

    #[inline]
    pub unsafe fn maglev_MergeIntoBranch_1_Lambda_ref_Zone_ptr_Branch_ptr_Leaf_ptr_i32_Lambda_ref_con_e4690(
        this: *const Self,
        zone: *mut Zone,
        branch: *mut HAMT_Branch<i32, i32>,
        leaf: *mut HAMT_Leaf<i32, i32>,
        shift: i32,
        f: *mut HAMTTest_IntersectDeepBranchCollapsesToCanonicalLeaf_Test_TestBody_Lambda,
    ) -> HAMT_Node<i32, i32> {
        let bit = (*leaf).hash.wrapping_shr(shift as u32) as i32 & Self::maglev_kMask_49d8e;
        if !HAMT_Branch::<i32, i32>::has_child_in_bit(branch, bit) {
            return if 1 == hamt_merge_mode::kLeftJoin {
                HAMT_Node::<i32, i32>::new_Branch_ptr(branch)
            } else {
                HAMT_Node::<i32, i32>::new()
            };
        }
        let idx = HAMT_Branch::<i32, i32>::get_index(branch, bit);
        let merged = Self::maglev_MergeIntoRec_1_Lambda_ref_Zone_ptr_Node_Node_i32_Lambda_ref_const_515_040e4(
            this,
            zone,
            HAMT_Branch::<i32, i32>::get_child(branch, idx),
            HAMT_Node::<i32, i32>::new_Leaf_ptr(leaf),
            shift.wrapping_add(kBits),
            f,
        );
        merged
    }

    #[inline]
    pub unsafe fn MergeIntoBranch_1_fn_ref(
        this: *const Self,
        zone: *mut Zone,
        branch: *mut HAMT_Branch<i32, i32>,
        leaf: *mut HAMT_Leaf<i32, i32>,
        shift: i32,
        f: Option<unsafe fn(i32, i32) -> i32>,
    ) -> HAMT_Node<i32, i32> {
        let bit = (*leaf).hash.wrapping_shr(shift as u32) as i32 & Self::maglev_kMask_49d8e;
        if !HAMT_Branch::<i32, i32>::has_child_in_bit(branch, bit) {
            return if 1 == hamt_merge_mode::kLeftJoin {
                HAMT_Node::<i32, i32>::new_Branch_ptr(branch)
            } else {
                HAMT_Node::<i32, i32>::new()
            };
        }
        let idx = HAMT_Branch::<i32, i32>::get_index(branch, bit);
        let merged = Self::MergeIntoRec_1_fn_ref(
            this,
            zone,
            HAMT_Branch::<i32, i32>::get_child(branch, idx),
            HAMT_Node::<i32, i32>::new_Leaf_ptr(leaf),
            shift.wrapping_add(kBits),
            f,
        );
        merged
    }

    #[inline]
    pub unsafe fn maglev_MergeIntoBranch_0_Lambda_ref_Zone_ptr_Branch_ptr_Leaf_ptr_i32_Lambda_ref_con_0cc05(
        this: *const Self,
        zone: *mut Zone,
        branch: *mut HAMT_Branch<i32, i32>,
        leaf: *mut HAMT_Leaf<i32, i32>,
        shift: i32,
        f: *mut HAMTTest_MergeIntoIsLeftJoin_Test_TestBody_Lambda,
    ) -> HAMT_Node<i32, i32> {
        let bit = (*leaf).hash.wrapping_shr(shift as u32) as i32 & Self::maglev_kMask_49d8e;
        if !HAMT_Branch::<i32, i32>::has_child_in_bit(branch, bit) {
            return if 0 == hamt_merge_mode::kLeftJoin {
                HAMT_Node::<i32, i32>::new_Branch_ptr(branch)
            } else {
                HAMT_Node::<i32, i32>::new()
            };
        }
        let idx = HAMT_Branch::<i32, i32>::get_index(branch, bit);
        let merged = Self::maglev_MergeIntoRec_0_Lambda_ref_Zone_ptr_Node_Node_i32_Lambda_ref_const_515_88f96(
            this,
            zone,
            HAMT_Branch::<i32, i32>::get_child(branch, idx),
            HAMT_Node::<i32, i32>::new_Leaf_ptr(leaf),
            shift.wrapping_add(kBits),
            f,
        );
        if HAMT_Branch::<i32, i32>::get_child(branch, idx).op_eq(merged) {
            return HAMT_Node::<i32, i32>::new_Branch_ptr(branch);
        }
        let new_branch = (*this).CloneBranch(zone, branch);
        HAMT_Branch::<i32, i32>::set_child(new_branch, idx, merged);
        HAMT_Node::<i32, i32>::new_Branch_ptr(new_branch)
    }

    #[inline]
    pub unsafe fn maglev_MergeIntoBranch_0_Lambda_ref_Zone_ptr_Branch_ptr_Leaf_ptr_i32_Lambda_ref_con_9bf7a(
        this: *const Self,
        zone: *mut Zone,
        branch: *mut HAMT_Branch<i32, i32>,
        leaf: *mut HAMT_Leaf<i32, i32>,
        shift: i32,
        f: *mut HAMTTest_MergeIntoWithoutChangesDoesNotAllocate_Test_TestBody_Lambda,
    ) -> HAMT_Node<i32, i32> {
        let bit = (*leaf).hash.wrapping_shr(shift as u32) as i32 & Self::maglev_kMask_49d8e;
        if !HAMT_Branch::<i32, i32>::has_child_in_bit(branch, bit) {
            return if 0 == hamt_merge_mode::kLeftJoin {
                HAMT_Node::<i32, i32>::new_Branch_ptr(branch)
            } else {
                HAMT_Node::<i32, i32>::new()
            };
        }
        let idx = HAMT_Branch::<i32, i32>::get_index(branch, bit);
        let merged = Self::maglev_MergeIntoRec_0_Lambda_ref_Zone_ptr_Node_Node_i32_Lambda_ref_const_515_fb1a4(
            this,
            zone,
            HAMT_Branch::<i32, i32>::get_child(branch, idx),
            HAMT_Node::<i32, i32>::new_Leaf_ptr(leaf),
            shift.wrapping_add(kBits),
            f,
        );
        if HAMT_Branch::<i32, i32>::get_child(branch, idx).op_eq(merged) {
            return HAMT_Node::<i32, i32>::new_Branch_ptr(branch);
        }
        let new_branch = (*this).CloneBranch(zone, branch);
        HAMT_Branch::<i32, i32>::set_child(new_branch, idx, merged);
        HAMT_Node::<i32, i32>::new_Branch_ptr(new_branch)
    }

    #[inline]
    pub unsafe fn maglev_MergeIntoBranch_0_Lambda_ref_Zone_ptr_Branch_ptr_Leaf_ptr_i32_Lambda_ref_con_d319d(
        this: *const Self,
        zone: *mut Zone,
        branch: *mut HAMT_Branch<i32, i32>,
        leaf: *mut HAMT_Leaf<i32, i32>,
        shift: i32,
        f: *mut HAMTTest_MergeIntoWithoutChangesDoesNotAllocateWithCollisions_Test_TestBody_Lambda,
    ) -> HAMT_Node<i32, i32> {
        let bit = (*leaf).hash.wrapping_shr(shift as u32) as i32 & Self::maglev_kMask_49d8e;
        if !HAMT_Branch::<i32, i32>::has_child_in_bit(branch, bit) {
            return if 0 == hamt_merge_mode::kLeftJoin {
                HAMT_Node::<i32, i32>::new_Branch_ptr(branch)
            } else {
                HAMT_Node::<i32, i32>::new()
            };
        }
        let idx = HAMT_Branch::<i32, i32>::get_index(branch, bit);
        let merged = Self::maglev_MergeIntoRec_0_Lambda_ref_Zone_ptr_Node_Node_i32_Lambda_ref_const_515_12459(
            this,
            zone,
            HAMT_Branch::<i32, i32>::get_child(branch, idx),
            HAMT_Node::<i32, i32>::new_Leaf_ptr(leaf),
            shift.wrapping_add(kBits),
            f,
        );
        if HAMT_Branch::<i32, i32>::get_child(branch, idx).op_eq(merged) {
            return HAMT_Node::<i32, i32>::new_Branch_ptr(branch);
        }
        let new_branch = (*this).CloneBranch(zone, branch);
        HAMT_Branch::<i32, i32>::set_child(new_branch, idx, merged);
        HAMT_Node::<i32, i32>::new_Branch_ptr(new_branch)
    }

    #[inline]
    pub unsafe fn maglev_MergeIntoBranch_0_Lambda_ref_Zone_ptr_Branch_ptr_Leaf_ptr_i32_Lambda_ref_con_319ca(
        this: *const Self,
        zone: *mut Zone,
        branch: *mut HAMT_Branch<i32, i32>,
        leaf: *mut HAMT_Leaf<i32, i32>,
        shift: i32,
        f: *mut HAMTTest_MergeIntoWithOneChangeIsAPathCopy_Test_TestBody_Lambda,
    ) -> HAMT_Node<i32, i32> {
        let bit = (*leaf).hash.wrapping_shr(shift as u32) as i32 & Self::maglev_kMask_49d8e;
        if !HAMT_Branch::<i32, i32>::has_child_in_bit(branch, bit) {
            return if 0 == hamt_merge_mode::kLeftJoin {
                HAMT_Node::<i32, i32>::new_Branch_ptr(branch)
            } else {
                HAMT_Node::<i32, i32>::new()
            };
        }
        let idx = HAMT_Branch::<i32, i32>::get_index(branch, bit);
        let merged = Self::maglev_MergeIntoRec_0_Lambda_ref_Zone_ptr_Node_Node_i32_Lambda_ref_const_515_aa25e(
            this,
            zone,
            HAMT_Branch::<i32, i32>::get_child(branch, idx),
            HAMT_Node::<i32, i32>::new_Leaf_ptr(leaf),
            shift.wrapping_add(kBits),
            f,
        );
        if HAMT_Branch::<i32, i32>::get_child(branch, idx).op_eq(merged) {
            return HAMT_Node::<i32, i32>::new_Branch_ptr(branch);
        }
        let new_branch = (*this).CloneBranch(zone, branch);
        HAMT_Branch::<i32, i32>::set_child(new_branch, idx, merged);
        HAMT_Node::<i32, i32>::new_Branch_ptr(new_branch)
    }

    #[inline]
    pub unsafe fn MergeIntoBranch_0_fn_ref(
        this: *const Self,
        zone: *mut Zone,
        branch: *mut HAMT_Branch<i32, i32>,
        leaf: *mut HAMT_Leaf<i32, i32>,
        shift: i32,
        f: Option<unsafe fn(i32, i32) -> i32>,
    ) -> HAMT_Node<i32, i32> {
        let bit = (*leaf).hash.wrapping_shr(shift as u32) as i32 & Self::maglev_kMask_49d8e;
        if !HAMT_Branch::<i32, i32>::has_child_in_bit(branch, bit) {
            return if 0 == hamt_merge_mode::kLeftJoin {
                HAMT_Node::<i32, i32>::new_Branch_ptr(branch)
            } else {
                HAMT_Node::<i32, i32>::new()
            };
        }
        let idx = HAMT_Branch::<i32, i32>::get_index(branch, bit);
        let merged = Self::MergeIntoRec_0_fn_ref(
            this,
            zone,
            HAMT_Branch::<i32, i32>::get_child(branch, idx),
            HAMT_Node::<i32, i32>::new_Leaf_ptr(leaf),
            shift.wrapping_add(kBits),
            f,
        );
        if HAMT_Branch::<i32, i32>::get_child(branch, idx).op_eq(merged) {
            return HAMT_Node::<i32, i32>::new_Branch_ptr(branch);
        }
        let new_branch = (*this).CloneBranch(zone, branch);
        HAMT_Branch::<i32, i32>::set_child(new_branch, idx, merged);
        HAMT_Node::<i32, i32>::new_Branch_ptr(new_branch)
    }

    /// Merges the entries of branch into the collision chain list. Leaves are
    /// reused unless their value changes.
    #[inline]
    pub unsafe fn maglev_MergeIntoLeaf_1_Lambda_ref_Zone_ptr_Leaf_ptr_Branch_ptr_i32_Lambda_ref_con_545d2(
        this: *const Self,
        zone: *mut Zone,
        list: *mut HAMT_Leaf<i32, i32>,
        branch: *mut HAMT_Branch<i32, i32>,
        shift: i32,
        f: *mut HAMTTest_IntersectDropsNonSharedKeys_Test_TestBody_Lambda,
    ) -> *mut HAMT_Leaf<i32, i32> {
        if list.is_null() {
            return std::ptr::null_mut::<HAMT_Leaf<i32, i32>>();
        }
        let new_next = Self::maglev_MergeIntoLeaf_1_Lambda_ref_Zone_ptr_Leaf_ptr_Branch_ptr_i32_Lambda_ref_con_545d2(
            this,
            zone,
            (*list).next,
            branch,
            shift,
            f,
        );
        let value = (*this).FindHelper(
            HAMT_Node::<i32, i32>::new_Branch_ptr(branch),
            &raw const (*list).key,
            (*list).hash,
            shift,
        );
        if 1 == hamt_merge_mode::kIntersect && value.is_null() {
            return new_next;
        }
        let merged: i32 = if !value.is_null() {
            HAMTTest_IntersectDropsNonSharedKeys_Test_TestBody_Lambda::call(f, (*list).value, *value)
        } else {
            (*list).value
        };
        if new_next == (*list).next && merged == (*list).value {
            return list;
        }
        (*this).NewLeaf(zone, (*list).key, merged, (*list).hash, new_next)
    }

    #[inline]
    pub unsafe fn maglev_MergeIntoLeaf_1_Lambda_ref_Zone_ptr_Leaf_ptr_Branch_ptr_i32_Lambda_ref_con_03434(
        this: *const Self,
        zone: *mut Zone,
        list: *mut HAMT_Leaf<i32, i32>,
        branch: *mut HAMT_Branch<i32, i32>,
        shift: i32,
        f: *mut HAMTTest_IntersectWithoutChangesDoesNotAllocate_Test_TestBody_Lambda,
    ) -> *mut HAMT_Leaf<i32, i32> {
        if list.is_null() {
            return std::ptr::null_mut::<HAMT_Leaf<i32, i32>>();
        }
        let new_next = Self::maglev_MergeIntoLeaf_1_Lambda_ref_Zone_ptr_Leaf_ptr_Branch_ptr_i32_Lambda_ref_con_03434(
            this,
            zone,
            (*list).next,
            branch,
            shift,
            f,
        );
        let value = (*this).FindHelper(
            HAMT_Node::<i32, i32>::new_Branch_ptr(branch),
            &raw const (*list).key,
            (*list).hash,
            shift,
        );
        if 1 == hamt_merge_mode::kIntersect && value.is_null() {
            return new_next;
        }
        let merged: i32 = if !value.is_null() {
            HAMTTest_IntersectWithoutChangesDoesNotAllocate_Test_TestBody_Lambda::call(f, (*list).value, *value)
        } else {
            (*list).value
        };
        if new_next == (*list).next && merged == (*list).value {
            return list;
        }
        (*this).NewLeaf(zone, (*list).key, merged, (*list).hash, new_next)
    }

    #[inline]
    pub unsafe fn maglev_MergeIntoLeaf_1_Lambda_ref_Zone_ptr_Leaf_ptr_Branch_ptr_i32_Lambda_ref_con_314da(
        this: *const Self,
        zone: *mut Zone,
        list: *mut HAMT_Leaf<i32, i32>,
        branch: *mut HAMT_Branch<i32, i32>,
        shift: i32,
        f: *mut HAMTTest_IntersectWithSubsetReturnsOtherWithoutAllocating_Test_TestBody_Lambda,
    ) -> *mut HAMT_Leaf<i32, i32> {
        if list.is_null() {
            return std::ptr::null_mut::<HAMT_Leaf<i32, i32>>();
        }
        let new_next = Self::maglev_MergeIntoLeaf_1_Lambda_ref_Zone_ptr_Leaf_ptr_Branch_ptr_i32_Lambda_ref_con_314da(
            this,
            zone,
            (*list).next,
            branch,
            shift,
            f,
        );
        let value = (*this).FindHelper(
            HAMT_Node::<i32, i32>::new_Branch_ptr(branch),
            &raw const (*list).key,
            (*list).hash,
            shift,
        );
        if 1 == hamt_merge_mode::kIntersect && value.is_null() {
            return new_next;
        }
        let merged: i32 = if !value.is_null() {
            HAMTTest_IntersectWithSubsetReturnsOtherWithoutAllocating_Test_TestBody_Lambda::call(
                f,
                (*list).value,
                *value,
            )
        } else {
            (*list).value
        };
        if new_next == (*list).next && merged == (*list).value {
            return list;
        }
        (*this).NewLeaf(zone, (*list).key, merged, (*list).hash, new_next)
    }

    #[inline]
    pub unsafe fn maglev_MergeIntoLeaf_1_Lambda_ref_Zone_ptr_Leaf_ptr_Branch_ptr_i32_Lambda_ref_con_4daf6(
        this: *const Self,
        zone: *mut Zone,
        list: *mut HAMT_Leaf<i32, i32>,
        branch: *mut HAMT_Branch<i32, i32>,
        shift: i32,
        f: *mut HAMTTest_IntersectCollisions_Test_TestBody_Lambda,
    ) -> *mut HAMT_Leaf<i32, i32> {
        if list.is_null() {
            return std::ptr::null_mut::<HAMT_Leaf<i32, i32>>();
        }
        let new_next = Self::maglev_MergeIntoLeaf_1_Lambda_ref_Zone_ptr_Leaf_ptr_Branch_ptr_i32_Lambda_ref_con_4daf6(
            this,
            zone,
            (*list).next,
            branch,
            shift,
            f,
        );
        let value = (*this).FindHelper(
            HAMT_Node::<i32, i32>::new_Branch_ptr(branch),
            &raw const (*list).key,
            (*list).hash,
            shift,
        );
        if 1 == hamt_merge_mode::kIntersect && value.is_null() {
            return new_next;
        }
        let merged: i32 = if !value.is_null() {
            HAMTTest_IntersectCollisions_Test_TestBody_Lambda::call(f, (*list).value, *value)
        } else {
            (*list).value
        };
        if new_next == (*list).next && merged == (*list).value {
            return list;
        }
        (*this).NewLeaf(zone, (*list).key, merged, (*list).hash, new_next)
    }

    #[inline]
    pub unsafe fn maglev_MergeIntoLeaf_1_Lambda_ref_Zone_ptr_Leaf_ptr_Branch_ptr_i32_Lambda_ref_con_65e0b(
        this: *const Self,
        zone: *mut Zone,
        list: *mut HAMT_Leaf<i32, i32>,
        branch: *mut HAMT_Branch<i32, i32>,
        shift: i32,
        f: *mut HAMTTest_IntersectDeepBranchCollapsesToCanonicalLeaf_Test_TestBody_Lambda,
    ) -> *mut HAMT_Leaf<i32, i32> {
        if list.is_null() {
            return std::ptr::null_mut::<HAMT_Leaf<i32, i32>>();
        }
        let new_next = Self::maglev_MergeIntoLeaf_1_Lambda_ref_Zone_ptr_Leaf_ptr_Branch_ptr_i32_Lambda_ref_con_65e0b(
            this,
            zone,
            (*list).next,
            branch,
            shift,
            f,
        );
        let value = (*this).FindHelper(
            HAMT_Node::<i32, i32>::new_Branch_ptr(branch),
            &raw const (*list).key,
            (*list).hash,
            shift,
        );
        if 1 == hamt_merge_mode::kIntersect && value.is_null() {
            return new_next;
        }
        let merged: i32 = if !value.is_null() {
            HAMTTest_IntersectDeepBranchCollapsesToCanonicalLeaf_Test_TestBody_Lambda::call(f, (*list).value, *value)
        } else {
            (*list).value
        };
        if new_next == (*list).next && merged == (*list).value {
            return list;
        }
        (*this).NewLeaf(zone, (*list).key, merged, (*list).hash, new_next)
    }

    #[inline]
    pub unsafe fn maglev_MergeIntoLeaf_0_Lambda_ref_Zone_ptr_Leaf_ptr_Branch_ptr_i32_Lambda_ref_con_c4c70(
        this: *const Self,
        zone: *mut Zone,
        list: *mut HAMT_Leaf<i32, i32>,
        branch: *mut HAMT_Branch<i32, i32>,
        shift: i32,
        f: *mut HAMTTest_MergeIntoIsLeftJoin_Test_TestBody_Lambda,
    ) -> *mut HAMT_Leaf<i32, i32> {
        if list.is_null() {
            return std::ptr::null_mut::<HAMT_Leaf<i32, i32>>();
        }
        let new_next = Self::maglev_MergeIntoLeaf_0_Lambda_ref_Zone_ptr_Leaf_ptr_Branch_ptr_i32_Lambda_ref_con_c4c70(
            this,
            zone,
            (*list).next,
            branch,
            shift,
            f,
        );
        let value = (*this).FindHelper(
            HAMT_Node::<i32, i32>::new_Branch_ptr(branch),
            &raw const (*list).key,
            (*list).hash,
            shift,
        );
        if 0 == hamt_merge_mode::kIntersect && value.is_null() {
            return new_next;
        }
        let merged: i32 = if !value.is_null() {
            HAMTTest_MergeIntoIsLeftJoin_Test_TestBody_Lambda::call(f, (*list).value, *value)
        } else {
            (*list).value
        };
        if new_next == (*list).next && merged == (*list).value {
            return list;
        }
        (*this).NewLeaf(zone, (*list).key, merged, (*list).hash, new_next)
    }

    #[inline]
    pub unsafe fn maglev_MergeIntoLeaf_0_Lambda_ref_Zone_ptr_Leaf_ptr_Branch_ptr_i32_Lambda_ref_con_47834(
        this: *const Self,
        zone: *mut Zone,
        list: *mut HAMT_Leaf<i32, i32>,
        branch: *mut HAMT_Branch<i32, i32>,
        shift: i32,
        f: *mut HAMTTest_MergeIntoWithoutChangesDoesNotAllocate_Test_TestBody_Lambda,
    ) -> *mut HAMT_Leaf<i32, i32> {
        if list.is_null() {
            return std::ptr::null_mut::<HAMT_Leaf<i32, i32>>();
        }
        let new_next = Self::maglev_MergeIntoLeaf_0_Lambda_ref_Zone_ptr_Leaf_ptr_Branch_ptr_i32_Lambda_ref_con_47834(
            this,
            zone,
            (*list).next,
            branch,
            shift,
            f,
        );
        let value = (*this).FindHelper(
            HAMT_Node::<i32, i32>::new_Branch_ptr(branch),
            &raw const (*list).key,
            (*list).hash,
            shift,
        );
        if 0 == hamt_merge_mode::kIntersect && value.is_null() {
            return new_next;
        }
        let merged: i32 = if !value.is_null() {
            HAMTTest_MergeIntoWithoutChangesDoesNotAllocate_Test_TestBody_Lambda::call(f, (*list).value, *value)
        } else {
            (*list).value
        };
        if new_next == (*list).next && merged == (*list).value {
            return list;
        }
        (*this).NewLeaf(zone, (*list).key, merged, (*list).hash, new_next)
    }

    #[inline]
    pub unsafe fn maglev_MergeIntoLeaf_0_Lambda_ref_Zone_ptr_Leaf_ptr_Branch_ptr_i32_Lambda_ref_con_b87dc(
        this: *const Self,
        zone: *mut Zone,
        list: *mut HAMT_Leaf<i32, i32>,
        branch: *mut HAMT_Branch<i32, i32>,
        shift: i32,
        f: *mut HAMTTest_MergeIntoWithoutChangesDoesNotAllocateWithCollisions_Test_TestBody_Lambda,
    ) -> *mut HAMT_Leaf<i32, i32> {
        if list.is_null() {
            return std::ptr::null_mut::<HAMT_Leaf<i32, i32>>();
        }
        let new_next = Self::maglev_MergeIntoLeaf_0_Lambda_ref_Zone_ptr_Leaf_ptr_Branch_ptr_i32_Lambda_ref_con_b87dc(
            this,
            zone,
            (*list).next,
            branch,
            shift,
            f,
        );
        let value = (*this).FindHelper(
            HAMT_Node::<i32, i32>::new_Branch_ptr(branch),
            &raw const (*list).key,
            (*list).hash,
            shift,
        );
        if 0 == hamt_merge_mode::kIntersect && value.is_null() {
            return new_next;
        }
        let merged: i32 = if !value.is_null() {
            HAMTTest_MergeIntoWithoutChangesDoesNotAllocateWithCollisions_Test_TestBody_Lambda::call(
                f,
                (*list).value,
                *value,
            )
        } else {
            (*list).value
        };
        if new_next == (*list).next && merged == (*list).value {
            return list;
        }
        (*this).NewLeaf(zone, (*list).key, merged, (*list).hash, new_next)
    }

    #[inline]
    pub unsafe fn maglev_MergeIntoLeaf_0_Lambda_ref_Zone_ptr_Leaf_ptr_Branch_ptr_i32_Lambda_ref_con_a5d28(
        this: *const Self,
        zone: *mut Zone,
        list: *mut HAMT_Leaf<i32, i32>,
        branch: *mut HAMT_Branch<i32, i32>,
        shift: i32,
        f: *mut HAMTTest_MergeIntoWithOneChangeIsAPathCopy_Test_TestBody_Lambda,
    ) -> *mut HAMT_Leaf<i32, i32> {
        if list.is_null() {
            return std::ptr::null_mut::<HAMT_Leaf<i32, i32>>();
        }
        let new_next = Self::maglev_MergeIntoLeaf_0_Lambda_ref_Zone_ptr_Leaf_ptr_Branch_ptr_i32_Lambda_ref_con_a5d28(
            this,
            zone,
            (*list).next,
            branch,
            shift,
            f,
        );
        let value = (*this).FindHelper(
            HAMT_Node::<i32, i32>::new_Branch_ptr(branch),
            &raw const (*list).key,
            (*list).hash,
            shift,
        );
        if 0 == hamt_merge_mode::kIntersect && value.is_null() {
            return new_next;
        }
        let merged: i32 = if !value.is_null() {
            HAMTTest_MergeIntoWithOneChangeIsAPathCopy_Test_TestBody_Lambda::call(f, (*list).value, *value)
        } else {
            (*list).value
        };
        if new_next == (*list).next && merged == (*list).value {
            return list;
        }
        (*this).NewLeaf(zone, (*list).key, merged, (*list).hash, new_next)
    }

    #[inline]
    pub unsafe fn maglev_MergeIntoRec_1_Lambda_ref_Zone_ptr_Node_Node_i32_Lambda_ref_const_515_c7732(
        this: *const Self,
        zone: *mut Zone,
        a: HAMT_Node<i32, i32>,
        b: HAMT_Node<i32, i32>,
        shift: i32,
        f: *mut HAMTTest_IntersectDropsNonSharedKeys_Test_TestBody_Lambda,
    ) -> HAMT_Node<i32, i32> {
        if a.op_eq(b) {
            // Always return the left side!
            return a;
        }
        if a.IsNull() || b.IsNull() {
            return if 1 == hamt_merge_mode::kLeftJoin { a } else { HAMT_Node::<i32, i32>::new() };
        }
        if a.type_() == kLeaf && b.type_() == kLeaf {
            return HAMT_Node::<i32, i32>::new_Leaf_ptr(
                Self::maglev_MergeCollisionLists_1_Lambda_ref_Zone_ptr_Leaf_ptr_Leaf_ptr_Lambda_ref_const_465_186b4(
                    this,
                    zone,
                    a.AsLeaf(),
                    b.AsLeaf(),
                    f,
                ),
            );
        }
        if a.type_() == kLeaf {
            return HAMT_Node::<i32, i32>::new_Leaf_ptr(
                Self::maglev_MergeIntoLeaf_1_Lambda_ref_Zone_ptr_Leaf_ptr_Branch_ptr_i32_Lambda_ref_con_545d2(
                    this,
                    zone,
                    a.AsLeaf(),
                    b.AsBranch(),
                    shift,
                    f,
                ),
            );
        }
        if b.type_() == kLeaf {
            return Self::maglev_MergeIntoBranch_1_Lambda_ref_Zone_ptr_Branch_ptr_Leaf_ptr_i32_Lambda_ref_con_a8c30(
                this,
                zone,
                a.AsBranch(),
                b.AsLeaf(),
                shift,
                f,
            );
        }
        // Both are Branches.
        let brA = a.AsBranch();
        let brB = b.AsBranch();
        let shared_bits = (*brA).bitmap & (*brB).bitmap;
        {
            rt::local!(new_children, [HAMT_Node<i32, i32>; Self::maglev_kWidth_25d06 as usize]);
            rt::construct_array(new_children as *mut HAMT_Node<i32, i32>, rt::len(new_children), |e_1| {
                *e_1 = HAMT_Node::<i32, i32>::new()
            });
            let mut new_bitmap: u32 = 0;
            let mut new_count: i32 = 0;
            let mut same_as_a = shared_bits == (*brA).bitmap;
            let mut same_as_b = shared_bits == (*brB).bitmap;
            let mut bits = shared_bits;
            while bits != 0 {
                let bit = countr_zero(bits);
                let child_a = HAMT_Branch::<i32, i32>::get_child(brA, HAMT_Branch::<i32, i32>::get_index(brA, bit));
                let child_b = HAMT_Branch::<i32, i32>::get_child(brB, HAMT_Branch::<i32, i32>::get_index(brB, bit));
                let child = Self::maglev_MergeIntoRec_1_Lambda_ref_Zone_ptr_Node_Node_i32_Lambda_ref_const_515_c7732(
                    this,
                    zone,
                    child_a,
                    child_b,
                    shift.wrapping_add(kBits),
                    f,
                );
                same_as_a &= child.op_eq(child_a);
                same_as_b &= child.op_eq(child_b);
                if !child.IsNull() {
                    new_bitmap |= 1u32.wrapping_shl(bit as u32);
                    *(new_children as *mut HAMT_Node<i32, i32>).offset(new_count as isize) = child;
                    new_count = new_count.wrapping_add(1);
                }
                bits &= bits.wrapping_sub(1);
            }
            if new_count == 0 {
                return HAMT_Node::<i32, i32>::new();
            }
            if same_as_a {
                return a;
            }
            if same_as_b {
                return b;
            }
            if new_count == 1 && (*new_children)[0].type_() == kLeaf && Self::HasSingleHash((*new_children)[0].AsLeaf())
            {
                return (*new_children)[0];
            }
            let res = (*this).NewBranch(zone, new_bitmap, new_count);
            rt::memcpy(
                &raw mut (*res).children as *mut rt::c_void,
                new_children as *const rt::c_void,
                (new_count as usize).wrapping_mul(size_of::<HAMT_Node<i32, i32>>()),
            );
            HAMT_Node::<i32, i32>::new_Branch_ptr(res)
        }
    }

    #[inline]
    pub unsafe fn maglev_MergeIntoRec_1_Lambda_ref_Zone_ptr_Node_Node_i32_Lambda_ref_const_515_4786d(
        this: *const Self,
        zone: *mut Zone,
        a: HAMT_Node<i32, i32>,
        b: HAMT_Node<i32, i32>,
        shift: i32,
        f: *mut HAMTTest_IntersectWithoutChangesDoesNotAllocate_Test_TestBody_Lambda,
    ) -> HAMT_Node<i32, i32> {
        if a.op_eq(b) {
            // Always return the left side!
            return a;
        }
        if a.IsNull() || b.IsNull() {
            return if 1 == hamt_merge_mode::kLeftJoin { a } else { HAMT_Node::<i32, i32>::new() };
        }
        if a.type_() == kLeaf && b.type_() == kLeaf {
            return HAMT_Node::<i32, i32>::new_Leaf_ptr(
                Self::maglev_MergeCollisionLists_1_Lambda_ref_Zone_ptr_Leaf_ptr_Leaf_ptr_Lambda_ref_const_465_88c82(
                    this,
                    zone,
                    a.AsLeaf(),
                    b.AsLeaf(),
                    f,
                ),
            );
        }
        if a.type_() == kLeaf {
            return HAMT_Node::<i32, i32>::new_Leaf_ptr(
                Self::maglev_MergeIntoLeaf_1_Lambda_ref_Zone_ptr_Leaf_ptr_Branch_ptr_i32_Lambda_ref_con_03434(
                    this,
                    zone,
                    a.AsLeaf(),
                    b.AsBranch(),
                    shift,
                    f,
                ),
            );
        }
        if b.type_() == kLeaf {
            return Self::maglev_MergeIntoBranch_1_Lambda_ref_Zone_ptr_Branch_ptr_Leaf_ptr_i32_Lambda_ref_con_d90e1(
                this,
                zone,
                a.AsBranch(),
                b.AsLeaf(),
                shift,
                f,
            );
        }
        // Both are Branches.
        let brA = a.AsBranch();
        let brB = b.AsBranch();
        let shared_bits = (*brA).bitmap & (*brB).bitmap;
        {
            rt::local!(new_children, [HAMT_Node<i32, i32>; Self::maglev_kWidth_25d06 as usize]);
            rt::construct_array(new_children as *mut HAMT_Node<i32, i32>, rt::len(new_children), |e_1| {
                *e_1 = HAMT_Node::<i32, i32>::new()
            });
            let mut new_bitmap: u32 = 0;
            let mut new_count: i32 = 0;
            let mut same_as_a = shared_bits == (*brA).bitmap;
            let mut same_as_b = shared_bits == (*brB).bitmap;
            let mut bits = shared_bits;
            while bits != 0 {
                let bit = countr_zero(bits);
                let child_a = HAMT_Branch::<i32, i32>::get_child(brA, HAMT_Branch::<i32, i32>::get_index(brA, bit));
                let child_b = HAMT_Branch::<i32, i32>::get_child(brB, HAMT_Branch::<i32, i32>::get_index(brB, bit));
                let child = Self::maglev_MergeIntoRec_1_Lambda_ref_Zone_ptr_Node_Node_i32_Lambda_ref_const_515_4786d(
                    this,
                    zone,
                    child_a,
                    child_b,
                    shift.wrapping_add(kBits),
                    f,
                );
                same_as_a &= child.op_eq(child_a);
                same_as_b &= child.op_eq(child_b);
                if !child.IsNull() {
                    new_bitmap |= 1u32.wrapping_shl(bit as u32);
                    *(new_children as *mut HAMT_Node<i32, i32>).offset(new_count as isize) = child;
                    new_count = new_count.wrapping_add(1);
                }
                bits &= bits.wrapping_sub(1);
            }
            if new_count == 0 {
                return HAMT_Node::<i32, i32>::new();
            }
            if same_as_a {
                return a;
            }
            if same_as_b {
                return b;
            }
            if new_count == 1 && (*new_children)[0].type_() == kLeaf && Self::HasSingleHash((*new_children)[0].AsLeaf())
            {
                return (*new_children)[0];
            }
            let res = (*this).NewBranch(zone, new_bitmap, new_count);
            rt::memcpy(
                &raw mut (*res).children as *mut rt::c_void,
                new_children as *const rt::c_void,
                (new_count as usize).wrapping_mul(size_of::<HAMT_Node<i32, i32>>()),
            );
            HAMT_Node::<i32, i32>::new_Branch_ptr(res)
        }
    }

    #[inline]
    pub unsafe fn maglev_MergeIntoRec_1_Lambda_ref_Zone_ptr_Node_Node_i32_Lambda_ref_const_515_35503(
        this: *const Self,
        zone: *mut Zone,
        a: HAMT_Node<i32, i32>,
        b: HAMT_Node<i32, i32>,
        shift: i32,
        f: *mut HAMTTest_IntersectWithSubsetReturnsOtherWithoutAllocating_Test_TestBody_Lambda,
    ) -> HAMT_Node<i32, i32> {
        if a.op_eq(b) {
            // Always return the left side!
            return a;
        }
        if a.IsNull() || b.IsNull() {
            return if 1 == hamt_merge_mode::kLeftJoin { a } else { HAMT_Node::<i32, i32>::new() };
        }
        if a.type_() == kLeaf && b.type_() == kLeaf {
            return HAMT_Node::<i32, i32>::new_Leaf_ptr(
                Self::maglev_MergeCollisionLists_1_Lambda_ref_Zone_ptr_Leaf_ptr_Leaf_ptr_Lambda_ref_const_465_1e9b2(
                    this,
                    zone,
                    a.AsLeaf(),
                    b.AsLeaf(),
                    f,
                ),
            );
        }
        if a.type_() == kLeaf {
            return HAMT_Node::<i32, i32>::new_Leaf_ptr(
                Self::maglev_MergeIntoLeaf_1_Lambda_ref_Zone_ptr_Leaf_ptr_Branch_ptr_i32_Lambda_ref_con_314da(
                    this,
                    zone,
                    a.AsLeaf(),
                    b.AsBranch(),
                    shift,
                    f,
                ),
            );
        }
        if b.type_() == kLeaf {
            return Self::maglev_MergeIntoBranch_1_Lambda_ref_Zone_ptr_Branch_ptr_Leaf_ptr_i32_Lambda_ref_con_0a2a4(
                this,
                zone,
                a.AsBranch(),
                b.AsLeaf(),
                shift,
                f,
            );
        }
        // Both are Branches.
        let brA = a.AsBranch();
        let brB = b.AsBranch();
        let shared_bits = (*brA).bitmap & (*brB).bitmap;
        {
            rt::local!(new_children, [HAMT_Node<i32, i32>; Self::maglev_kWidth_25d06 as usize]);
            rt::construct_array(new_children as *mut HAMT_Node<i32, i32>, rt::len(new_children), |e_1| {
                *e_1 = HAMT_Node::<i32, i32>::new()
            });
            let mut new_bitmap: u32 = 0;
            let mut new_count: i32 = 0;
            let mut same_as_a = shared_bits == (*brA).bitmap;
            let mut same_as_b = shared_bits == (*brB).bitmap;
            let mut bits = shared_bits;
            while bits != 0 {
                let bit = countr_zero(bits);
                let child_a = HAMT_Branch::<i32, i32>::get_child(brA, HAMT_Branch::<i32, i32>::get_index(brA, bit));
                let child_b = HAMT_Branch::<i32, i32>::get_child(brB, HAMT_Branch::<i32, i32>::get_index(brB, bit));
                let child = Self::maglev_MergeIntoRec_1_Lambda_ref_Zone_ptr_Node_Node_i32_Lambda_ref_const_515_35503(
                    this,
                    zone,
                    child_a,
                    child_b,
                    shift.wrapping_add(kBits),
                    f,
                );
                same_as_a &= child.op_eq(child_a);
                same_as_b &= child.op_eq(child_b);
                if !child.IsNull() {
                    new_bitmap |= 1u32.wrapping_shl(bit as u32);
                    *(new_children as *mut HAMT_Node<i32, i32>).offset(new_count as isize) = child;
                    new_count = new_count.wrapping_add(1);
                }
                bits &= bits.wrapping_sub(1);
            }
            if new_count == 0 {
                return HAMT_Node::<i32, i32>::new();
            }
            if same_as_a {
                return a;
            }
            if same_as_b {
                return b;
            }
            if new_count == 1 && (*new_children)[0].type_() == kLeaf && Self::HasSingleHash((*new_children)[0].AsLeaf())
            {
                return (*new_children)[0];
            }
            let res = (*this).NewBranch(zone, new_bitmap, new_count);
            rt::memcpy(
                &raw mut (*res).children as *mut rt::c_void,
                new_children as *const rt::c_void,
                (new_count as usize).wrapping_mul(size_of::<HAMT_Node<i32, i32>>()),
            );
            HAMT_Node::<i32, i32>::new_Branch_ptr(res)
        }
    }

    #[inline]
    pub unsafe fn maglev_MergeIntoRec_1_Lambda_ref_Zone_ptr_Node_Node_i32_Lambda_ref_const_515_51672(
        this: *const Self,
        zone: *mut Zone,
        a: HAMT_Node<i32, i32>,
        b: HAMT_Node<i32, i32>,
        shift: i32,
        f: *mut HAMTTest_IntersectCollisions_Test_TestBody_Lambda,
    ) -> HAMT_Node<i32, i32> {
        if a.op_eq(b) {
            // Always return the left side!
            return a;
        }
        if a.IsNull() || b.IsNull() {
            return if 1 == hamt_merge_mode::kLeftJoin { a } else { HAMT_Node::<i32, i32>::new() };
        }
        if a.type_() == kLeaf && b.type_() == kLeaf {
            return HAMT_Node::<i32, i32>::new_Leaf_ptr(
                Self::maglev_MergeCollisionLists_1_Lambda_ref_Zone_ptr_Leaf_ptr_Leaf_ptr_Lambda_ref_const_465_1c3cc(
                    this,
                    zone,
                    a.AsLeaf(),
                    b.AsLeaf(),
                    f,
                ),
            );
        }
        if a.type_() == kLeaf {
            return HAMT_Node::<i32, i32>::new_Leaf_ptr(
                Self::maglev_MergeIntoLeaf_1_Lambda_ref_Zone_ptr_Leaf_ptr_Branch_ptr_i32_Lambda_ref_con_4daf6(
                    this,
                    zone,
                    a.AsLeaf(),
                    b.AsBranch(),
                    shift,
                    f,
                ),
            );
        }
        if b.type_() == kLeaf {
            return Self::maglev_MergeIntoBranch_1_Lambda_ref_Zone_ptr_Branch_ptr_Leaf_ptr_i32_Lambda_ref_con_ad02f(
                this,
                zone,
                a.AsBranch(),
                b.AsLeaf(),
                shift,
                f,
            );
        }
        // Both are Branches.
        let brA = a.AsBranch();
        let brB = b.AsBranch();
        let shared_bits = (*brA).bitmap & (*brB).bitmap;
        {
            rt::local!(new_children, [HAMT_Node<i32, i32>; Self::maglev_kWidth_25d06 as usize]);
            rt::construct_array(new_children as *mut HAMT_Node<i32, i32>, rt::len(new_children), |e_1| {
                *e_1 = HAMT_Node::<i32, i32>::new()
            });
            let mut new_bitmap: u32 = 0;
            let mut new_count: i32 = 0;
            let mut same_as_a = shared_bits == (*brA).bitmap;
            let mut same_as_b = shared_bits == (*brB).bitmap;
            let mut bits = shared_bits;
            while bits != 0 {
                let bit = countr_zero(bits);
                let child_a = HAMT_Branch::<i32, i32>::get_child(brA, HAMT_Branch::<i32, i32>::get_index(brA, bit));
                let child_b = HAMT_Branch::<i32, i32>::get_child(brB, HAMT_Branch::<i32, i32>::get_index(brB, bit));
                let child = Self::maglev_MergeIntoRec_1_Lambda_ref_Zone_ptr_Node_Node_i32_Lambda_ref_const_515_51672(
                    this,
                    zone,
                    child_a,
                    child_b,
                    shift.wrapping_add(kBits),
                    f,
                );
                same_as_a &= child.op_eq(child_a);
                same_as_b &= child.op_eq(child_b);
                if !child.IsNull() {
                    new_bitmap |= 1u32.wrapping_shl(bit as u32);
                    *(new_children as *mut HAMT_Node<i32, i32>).offset(new_count as isize) = child;
                    new_count = new_count.wrapping_add(1);
                }
                bits &= bits.wrapping_sub(1);
            }
            if new_count == 0 {
                return HAMT_Node::<i32, i32>::new();
            }
            if same_as_a {
                return a;
            }
            if same_as_b {
                return b;
            }
            if new_count == 1 && (*new_children)[0].type_() == kLeaf && Self::HasSingleHash((*new_children)[0].AsLeaf())
            {
                return (*new_children)[0];
            }
            let res = (*this).NewBranch(zone, new_bitmap, new_count);
            rt::memcpy(
                &raw mut (*res).children as *mut rt::c_void,
                new_children as *const rt::c_void,
                (new_count as usize).wrapping_mul(size_of::<HAMT_Node<i32, i32>>()),
            );
            HAMT_Node::<i32, i32>::new_Branch_ptr(res)
        }
    }

    #[inline]
    pub unsafe fn maglev_MergeIntoRec_1_Lambda_ref_Zone_ptr_Node_Node_i32_Lambda_ref_const_515_040e4(
        this: *const Self,
        zone: *mut Zone,
        a: HAMT_Node<i32, i32>,
        b: HAMT_Node<i32, i32>,
        shift: i32,
        f: *mut HAMTTest_IntersectDeepBranchCollapsesToCanonicalLeaf_Test_TestBody_Lambda,
    ) -> HAMT_Node<i32, i32> {
        if a.op_eq(b) {
            // Always return the left side!
            return a;
        }
        if a.IsNull() || b.IsNull() {
            return if 1 == hamt_merge_mode::kLeftJoin { a } else { HAMT_Node::<i32, i32>::new() };
        }
        if a.type_() == kLeaf && b.type_() == kLeaf {
            return HAMT_Node::<i32, i32>::new_Leaf_ptr(
                Self::maglev_MergeCollisionLists_1_Lambda_ref_Zone_ptr_Leaf_ptr_Leaf_ptr_Lambda_ref_const_465_7db9e(
                    this,
                    zone,
                    a.AsLeaf(),
                    b.AsLeaf(),
                    f,
                ),
            );
        }
        if a.type_() == kLeaf {
            return HAMT_Node::<i32, i32>::new_Leaf_ptr(
                Self::maglev_MergeIntoLeaf_1_Lambda_ref_Zone_ptr_Leaf_ptr_Branch_ptr_i32_Lambda_ref_con_65e0b(
                    this,
                    zone,
                    a.AsLeaf(),
                    b.AsBranch(),
                    shift,
                    f,
                ),
            );
        }
        if b.type_() == kLeaf {
            return Self::maglev_MergeIntoBranch_1_Lambda_ref_Zone_ptr_Branch_ptr_Leaf_ptr_i32_Lambda_ref_con_e4690(
                this,
                zone,
                a.AsBranch(),
                b.AsLeaf(),
                shift,
                f,
            );
        }
        // Both are Branches.
        let brA = a.AsBranch();
        let brB = b.AsBranch();
        let shared_bits = (*brA).bitmap & (*brB).bitmap;
        {
            rt::local!(new_children, [HAMT_Node<i32, i32>; Self::maglev_kWidth_25d06 as usize]);
            rt::construct_array(new_children as *mut HAMT_Node<i32, i32>, rt::len(new_children), |e_1| {
                *e_1 = HAMT_Node::<i32, i32>::new()
            });
            let mut new_bitmap: u32 = 0;
            let mut new_count: i32 = 0;
            let mut same_as_a = shared_bits == (*brA).bitmap;
            let mut same_as_b = shared_bits == (*brB).bitmap;
            let mut bits = shared_bits;
            while bits != 0 {
                let bit = countr_zero(bits);
                let child_a = HAMT_Branch::<i32, i32>::get_child(brA, HAMT_Branch::<i32, i32>::get_index(brA, bit));
                let child_b = HAMT_Branch::<i32, i32>::get_child(brB, HAMT_Branch::<i32, i32>::get_index(brB, bit));
                let child = Self::maglev_MergeIntoRec_1_Lambda_ref_Zone_ptr_Node_Node_i32_Lambda_ref_const_515_040e4(
                    this,
                    zone,
                    child_a,
                    child_b,
                    shift.wrapping_add(kBits),
                    f,
                );
                same_as_a &= child.op_eq(child_a);
                same_as_b &= child.op_eq(child_b);
                if !child.IsNull() {
                    new_bitmap |= 1u32.wrapping_shl(bit as u32);
                    *(new_children as *mut HAMT_Node<i32, i32>).offset(new_count as isize) = child;
                    new_count = new_count.wrapping_add(1);
                }
                bits &= bits.wrapping_sub(1);
            }
            if new_count == 0 {
                return HAMT_Node::<i32, i32>::new();
            }
            if same_as_a {
                return a;
            }
            if same_as_b {
                return b;
            }
            if new_count == 1 && (*new_children)[0].type_() == kLeaf && Self::HasSingleHash((*new_children)[0].AsLeaf())
            {
                return (*new_children)[0];
            }
            let res = (*this).NewBranch(zone, new_bitmap, new_count);
            rt::memcpy(
                &raw mut (*res).children as *mut rt::c_void,
                new_children as *const rt::c_void,
                (new_count as usize).wrapping_mul(size_of::<HAMT_Node<i32, i32>>()),
            );
            HAMT_Node::<i32, i32>::new_Branch_ptr(res)
        }
    }

    #[inline]
    pub unsafe fn MergeIntoRec_1_fn_ref(
        this: *const Self,
        zone: *mut Zone,
        a: HAMT_Node<i32, i32>,
        b: HAMT_Node<i32, i32>,
        shift: i32,
        f: Option<unsafe fn(i32, i32) -> i32>,
    ) -> HAMT_Node<i32, i32> {
        if a.op_eq(b) {
            // Always return the left side!
            return a;
        }
        if a.IsNull() || b.IsNull() {
            return if 1 == hamt_merge_mode::kLeftJoin { a } else { HAMT_Node::<i32, i32>::new() };
        }
        if a.type_() == kLeaf && b.type_() == kLeaf {
            return HAMT_Node::<i32, i32>::new_Leaf_ptr(Self::MergeCollisionLists::<1>(
                this,
                zone,
                a.AsLeaf(),
                b.AsLeaf(),
                f,
            ));
        }
        if a.type_() == kLeaf {
            return HAMT_Node::<i32, i32>::new_Leaf_ptr(Self::MergeIntoLeaf::<1>(
                this,
                zone,
                a.AsLeaf(),
                b.AsBranch(),
                shift,
                f,
            ));
        }
        if b.type_() == kLeaf {
            return Self::MergeIntoBranch_1_fn_ref(this, zone, a.AsBranch(), b.AsLeaf(), shift, f);
        }
        // Both are Branches.
        let brA = a.AsBranch();
        let brB = b.AsBranch();
        let shared_bits = (*brA).bitmap & (*brB).bitmap;
        {
            rt::local!(new_children, [HAMT_Node<i32, i32>; Self::maglev_kWidth_25d06 as usize]);
            rt::construct_array(new_children as *mut HAMT_Node<i32, i32>, rt::len(new_children), |e_1| {
                *e_1 = HAMT_Node::<i32, i32>::new()
            });
            let mut new_bitmap: u32 = 0;
            let mut new_count: i32 = 0;
            let mut same_as_a = shared_bits == (*brA).bitmap;
            let mut same_as_b = shared_bits == (*brB).bitmap;
            let mut bits = shared_bits;
            while bits != 0 {
                let bit = countr_zero(bits);
                let child_a = HAMT_Branch::<i32, i32>::get_child(brA, HAMT_Branch::<i32, i32>::get_index(brA, bit));
                let child_b = HAMT_Branch::<i32, i32>::get_child(brB, HAMT_Branch::<i32, i32>::get_index(brB, bit));
                let child = Self::MergeIntoRec_1_fn_ref(this, zone, child_a, child_b, shift.wrapping_add(kBits), f);
                same_as_a &= child.op_eq(child_a);
                same_as_b &= child.op_eq(child_b);
                if !child.IsNull() {
                    new_bitmap |= 1u32.wrapping_shl(bit as u32);
                    *(new_children as *mut HAMT_Node<i32, i32>).offset(new_count as isize) = child;
                    new_count = new_count.wrapping_add(1);
                }
                bits &= bits.wrapping_sub(1);
            }
            if new_count == 0 {
                return HAMT_Node::<i32, i32>::new();
            }
            if same_as_a {
                return a;
            }
            if same_as_b {
                return b;
            }
            if new_count == 1 && (*new_children)[0].type_() == kLeaf && Self::HasSingleHash((*new_children)[0].AsLeaf())
            {
                return (*new_children)[0];
            }
            let res = (*this).NewBranch(zone, new_bitmap, new_count);
            rt::memcpy(
                &raw mut (*res).children as *mut rt::c_void,
                new_children as *const rt::c_void,
                (new_count as usize).wrapping_mul(size_of::<HAMT_Node<i32, i32>>()),
            );
            HAMT_Node::<i32, i32>::new_Branch_ptr(res)
        }
    }

    #[inline]
    pub unsafe fn maglev_MergeIntoRec_0_Lambda_ref_Zone_ptr_Node_Node_i32_Lambda_ref_const_515_88f96(
        this: *const Self,
        zone: *mut Zone,
        a: HAMT_Node<i32, i32>,
        b: HAMT_Node<i32, i32>,
        shift: i32,
        f: *mut HAMTTest_MergeIntoIsLeftJoin_Test_TestBody_Lambda,
    ) -> HAMT_Node<i32, i32> {
        if a.op_eq(b) {
            // Always return the left side!
            return a;
        }
        if a.IsNull() || b.IsNull() {
            return if 0 == hamt_merge_mode::kLeftJoin { a } else { HAMT_Node::<i32, i32>::new() };
        }
        if a.type_() == kLeaf && b.type_() == kLeaf {
            return HAMT_Node::<i32, i32>::new_Leaf_ptr(
                Self::maglev_MergeCollisionLists_0_Lambda_ref_Zone_ptr_Leaf_ptr_Leaf_ptr_Lambda_ref_const_465_4227e(
                    this,
                    zone,
                    a.AsLeaf(),
                    b.AsLeaf(),
                    f,
                ),
            );
        }
        if a.type_() == kLeaf {
            return HAMT_Node::<i32, i32>::new_Leaf_ptr(
                Self::maglev_MergeIntoLeaf_0_Lambda_ref_Zone_ptr_Leaf_ptr_Branch_ptr_i32_Lambda_ref_con_c4c70(
                    this,
                    zone,
                    a.AsLeaf(),
                    b.AsBranch(),
                    shift,
                    f,
                ),
            );
        }
        if b.type_() == kLeaf {
            return Self::maglev_MergeIntoBranch_0_Lambda_ref_Zone_ptr_Branch_ptr_Leaf_ptr_i32_Lambda_ref_con_0cc05(
                this,
                zone,
                a.AsBranch(),
                b.AsLeaf(),
                shift,
                f,
            );
        }
        // Both are Branches.
        let brA = a.AsBranch();
        let brB = b.AsBranch();
        let shared_bits = (*brA).bitmap & (*brB).bitmap;
        let mut res: *mut HAMT_Branch<i32, i32> = std::ptr::null_mut::<HAMT_Branch<i32, i32>>();
        let mut bits = shared_bits;
        while bits != 0 {
            'next: {
                let bit = countr_zero(bits);
                let idx = HAMT_Branch::<i32, i32>::get_index(brA, bit);
                let old_child = HAMT_Branch::<i32, i32>::get_child(brA, idx);
                let child = Self::maglev_MergeIntoRec_0_Lambda_ref_Zone_ptr_Node_Node_i32_Lambda_ref_const_515_88f96(
                    this,
                    zone,
                    old_child,
                    HAMT_Branch::<i32, i32>::get_child(brB, HAMT_Branch::<i32, i32>::get_index(brB, bit)),
                    shift.wrapping_add(kBits),
                    f,
                );
                if child.op_eq(old_child) {
                    break 'next;
                }
                if res.is_null() {
                    res = (*this).CloneBranch(zone, brA);
                }
                HAMT_Branch::<i32, i32>::set_child(res, idx, child);
            }
            bits &= bits.wrapping_sub(1);
        }
        if res.is_null() { a } else { HAMT_Node::<i32, i32>::new_Branch_ptr(res) }
    }

    #[inline]
    pub unsafe fn maglev_MergeIntoRec_0_Lambda_ref_Zone_ptr_Node_Node_i32_Lambda_ref_const_515_fb1a4(
        this: *const Self,
        zone: *mut Zone,
        a: HAMT_Node<i32, i32>,
        b: HAMT_Node<i32, i32>,
        shift: i32,
        f: *mut HAMTTest_MergeIntoWithoutChangesDoesNotAllocate_Test_TestBody_Lambda,
    ) -> HAMT_Node<i32, i32> {
        if a.op_eq(b) {
            // Always return the left side!
            return a;
        }
        if a.IsNull() || b.IsNull() {
            return if 0 == hamt_merge_mode::kLeftJoin { a } else { HAMT_Node::<i32, i32>::new() };
        }
        if a.type_() == kLeaf && b.type_() == kLeaf {
            return HAMT_Node::<i32, i32>::new_Leaf_ptr(
                Self::maglev_MergeCollisionLists_0_Lambda_ref_Zone_ptr_Leaf_ptr_Leaf_ptr_Lambda_ref_const_465_3c03b(
                    this,
                    zone,
                    a.AsLeaf(),
                    b.AsLeaf(),
                    f,
                ),
            );
        }
        if a.type_() == kLeaf {
            return HAMT_Node::<i32, i32>::new_Leaf_ptr(
                Self::maglev_MergeIntoLeaf_0_Lambda_ref_Zone_ptr_Leaf_ptr_Branch_ptr_i32_Lambda_ref_con_47834(
                    this,
                    zone,
                    a.AsLeaf(),
                    b.AsBranch(),
                    shift,
                    f,
                ),
            );
        }
        if b.type_() == kLeaf {
            return Self::maglev_MergeIntoBranch_0_Lambda_ref_Zone_ptr_Branch_ptr_Leaf_ptr_i32_Lambda_ref_con_9bf7a(
                this,
                zone,
                a.AsBranch(),
                b.AsLeaf(),
                shift,
                f,
            );
        }
        // Both are Branches.
        let brA = a.AsBranch();
        let brB = b.AsBranch();
        let shared_bits = (*brA).bitmap & (*brB).bitmap;
        let mut res: *mut HAMT_Branch<i32, i32> = std::ptr::null_mut::<HAMT_Branch<i32, i32>>();
        let mut bits = shared_bits;
        while bits != 0 {
            'next: {
                let bit = countr_zero(bits);
                let idx = HAMT_Branch::<i32, i32>::get_index(brA, bit);
                let old_child = HAMT_Branch::<i32, i32>::get_child(brA, idx);
                let child = Self::maglev_MergeIntoRec_0_Lambda_ref_Zone_ptr_Node_Node_i32_Lambda_ref_const_515_fb1a4(
                    this,
                    zone,
                    old_child,
                    HAMT_Branch::<i32, i32>::get_child(brB, HAMT_Branch::<i32, i32>::get_index(brB, bit)),
                    shift.wrapping_add(kBits),
                    f,
                );
                if child.op_eq(old_child) {
                    break 'next;
                }
                if res.is_null() {
                    res = (*this).CloneBranch(zone, brA);
                }
                HAMT_Branch::<i32, i32>::set_child(res, idx, child);
            }
            bits &= bits.wrapping_sub(1);
        }
        if res.is_null() { a } else { HAMT_Node::<i32, i32>::new_Branch_ptr(res) }
    }

    #[inline]
    pub unsafe fn maglev_MergeIntoRec_0_Lambda_ref_Zone_ptr_Node_Node_i32_Lambda_ref_const_515_12459(
        this: *const Self,
        zone: *mut Zone,
        a: HAMT_Node<i32, i32>,
        b: HAMT_Node<i32, i32>,
        shift: i32,
        f: *mut HAMTTest_MergeIntoWithoutChangesDoesNotAllocateWithCollisions_Test_TestBody_Lambda,
    ) -> HAMT_Node<i32, i32> {
        if a.op_eq(b) {
            // Always return the left side!
            return a;
        }
        if a.IsNull() || b.IsNull() {
            return if 0 == hamt_merge_mode::kLeftJoin { a } else { HAMT_Node::<i32, i32>::new() };
        }
        if a.type_() == kLeaf && b.type_() == kLeaf {
            return HAMT_Node::<i32, i32>::new_Leaf_ptr(
                Self::maglev_MergeCollisionLists_0_Lambda_ref_Zone_ptr_Leaf_ptr_Leaf_ptr_Lambda_ref_const_465_dd63a(
                    this,
                    zone,
                    a.AsLeaf(),
                    b.AsLeaf(),
                    f,
                ),
            );
        }
        if a.type_() == kLeaf {
            return HAMT_Node::<i32, i32>::new_Leaf_ptr(
                Self::maglev_MergeIntoLeaf_0_Lambda_ref_Zone_ptr_Leaf_ptr_Branch_ptr_i32_Lambda_ref_con_b87dc(
                    this,
                    zone,
                    a.AsLeaf(),
                    b.AsBranch(),
                    shift,
                    f,
                ),
            );
        }
        if b.type_() == kLeaf {
            return Self::maglev_MergeIntoBranch_0_Lambda_ref_Zone_ptr_Branch_ptr_Leaf_ptr_i32_Lambda_ref_con_d319d(
                this,
                zone,
                a.AsBranch(),
                b.AsLeaf(),
                shift,
                f,
            );
        }
        // Both are Branches.
        let brA = a.AsBranch();
        let brB = b.AsBranch();
        let shared_bits = (*brA).bitmap & (*brB).bitmap;
        let mut res: *mut HAMT_Branch<i32, i32> = std::ptr::null_mut::<HAMT_Branch<i32, i32>>();
        let mut bits = shared_bits;
        while bits != 0 {
            'next: {
                let bit = countr_zero(bits);
                let idx = HAMT_Branch::<i32, i32>::get_index(brA, bit);
                let old_child = HAMT_Branch::<i32, i32>::get_child(brA, idx);
                let child = Self::maglev_MergeIntoRec_0_Lambda_ref_Zone_ptr_Node_Node_i32_Lambda_ref_const_515_12459(
                    this,
                    zone,
                    old_child,
                    HAMT_Branch::<i32, i32>::get_child(brB, HAMT_Branch::<i32, i32>::get_index(brB, bit)),
                    shift.wrapping_add(kBits),
                    f,
                );
                if child.op_eq(old_child) {
                    break 'next;
                }
                if res.is_null() {
                    res = (*this).CloneBranch(zone, brA);
                }
                HAMT_Branch::<i32, i32>::set_child(res, idx, child);
            }
            bits &= bits.wrapping_sub(1);
        }
        if res.is_null() { a } else { HAMT_Node::<i32, i32>::new_Branch_ptr(res) }
    }

    #[inline]
    pub unsafe fn maglev_MergeIntoRec_0_Lambda_ref_Zone_ptr_Node_Node_i32_Lambda_ref_const_515_aa25e(
        this: *const Self,
        zone: *mut Zone,
        a: HAMT_Node<i32, i32>,
        b: HAMT_Node<i32, i32>,
        shift: i32,
        f: *mut HAMTTest_MergeIntoWithOneChangeIsAPathCopy_Test_TestBody_Lambda,
    ) -> HAMT_Node<i32, i32> {
        if a.op_eq(b) {
            // Always return the left side!
            return a;
        }
        if a.IsNull() || b.IsNull() {
            return if 0 == hamt_merge_mode::kLeftJoin { a } else { HAMT_Node::<i32, i32>::new() };
        }
        if a.type_() == kLeaf && b.type_() == kLeaf {
            return HAMT_Node::<i32, i32>::new_Leaf_ptr(
                Self::maglev_MergeCollisionLists_0_Lambda_ref_Zone_ptr_Leaf_ptr_Leaf_ptr_Lambda_ref_const_465_024bf(
                    this,
                    zone,
                    a.AsLeaf(),
                    b.AsLeaf(),
                    f,
                ),
            );
        }
        if a.type_() == kLeaf {
            return HAMT_Node::<i32, i32>::new_Leaf_ptr(
                Self::maglev_MergeIntoLeaf_0_Lambda_ref_Zone_ptr_Leaf_ptr_Branch_ptr_i32_Lambda_ref_con_a5d28(
                    this,
                    zone,
                    a.AsLeaf(),
                    b.AsBranch(),
                    shift,
                    f,
                ),
            );
        }
        if b.type_() == kLeaf {
            return Self::maglev_MergeIntoBranch_0_Lambda_ref_Zone_ptr_Branch_ptr_Leaf_ptr_i32_Lambda_ref_con_319ca(
                this,
                zone,
                a.AsBranch(),
                b.AsLeaf(),
                shift,
                f,
            );
        }
        // Both are Branches.
        let brA = a.AsBranch();
        let brB = b.AsBranch();
        let shared_bits = (*brA).bitmap & (*brB).bitmap;
        let mut res: *mut HAMT_Branch<i32, i32> = std::ptr::null_mut::<HAMT_Branch<i32, i32>>();
        let mut bits = shared_bits;
        while bits != 0 {
            'next: {
                let bit = countr_zero(bits);
                let idx = HAMT_Branch::<i32, i32>::get_index(brA, bit);
                let old_child = HAMT_Branch::<i32, i32>::get_child(brA, idx);
                let child = Self::maglev_MergeIntoRec_0_Lambda_ref_Zone_ptr_Node_Node_i32_Lambda_ref_const_515_aa25e(
                    this,
                    zone,
                    old_child,
                    HAMT_Branch::<i32, i32>::get_child(brB, HAMT_Branch::<i32, i32>::get_index(brB, bit)),
                    shift.wrapping_add(kBits),
                    f,
                );
                if child.op_eq(old_child) {
                    break 'next;
                }
                if res.is_null() {
                    res = (*this).CloneBranch(zone, brA);
                }
                HAMT_Branch::<i32, i32>::set_child(res, idx, child);
            }
            bits &= bits.wrapping_sub(1);
        }
        if res.is_null() { a } else { HAMT_Node::<i32, i32>::new_Branch_ptr(res) }
    }

    #[inline]
    pub unsafe fn MergeIntoRec_0_fn_ref(
        this: *const Self,
        zone: *mut Zone,
        a: HAMT_Node<i32, i32>,
        b: HAMT_Node<i32, i32>,
        shift: i32,
        f: Option<unsafe fn(i32, i32) -> i32>,
    ) -> HAMT_Node<i32, i32> {
        if a.op_eq(b) {
            // Always return the left side!
            return a;
        }
        if a.IsNull() || b.IsNull() {
            return if 0 == hamt_merge_mode::kLeftJoin { a } else { HAMT_Node::<i32, i32>::new() };
        }
        if a.type_() == kLeaf && b.type_() == kLeaf {
            return HAMT_Node::<i32, i32>::new_Leaf_ptr(Self::MergeCollisionLists::<0>(
                this,
                zone,
                a.AsLeaf(),
                b.AsLeaf(),
                f,
            ));
        }
        if a.type_() == kLeaf {
            return HAMT_Node::<i32, i32>::new_Leaf_ptr(Self::MergeIntoLeaf::<0>(
                this,
                zone,
                a.AsLeaf(),
                b.AsBranch(),
                shift,
                f,
            ));
        }
        if b.type_() == kLeaf {
            return Self::MergeIntoBranch_0_fn_ref(this, zone, a.AsBranch(), b.AsLeaf(), shift, f);
        }
        // Both are Branches.
        let brA = a.AsBranch();
        let brB = b.AsBranch();
        let shared_bits = (*brA).bitmap & (*brB).bitmap;
        let mut res: *mut HAMT_Branch<i32, i32> = std::ptr::null_mut::<HAMT_Branch<i32, i32>>();
        let mut bits = shared_bits;
        while bits != 0 {
            'next: {
                let bit = countr_zero(bits);
                let idx = HAMT_Branch::<i32, i32>::get_index(brA, bit);
                let old_child = HAMT_Branch::<i32, i32>::get_child(brA, idx);
                let child = Self::MergeIntoRec_0_fn_ref(
                    this,
                    zone,
                    old_child,
                    HAMT_Branch::<i32, i32>::get_child(brB, HAMT_Branch::<i32, i32>::get_index(brB, bit)),
                    shift.wrapping_add(kBits),
                    f,
                );
                if child.op_eq(old_child) {
                    break 'next;
                }
                if res.is_null() {
                    res = (*this).CloneBranch(zone, brA);
                }
                HAMT_Branch::<i32, i32>::set_child(res, idx, child);
            }
            bits &= bits.wrapping_sub(1);
        }
        if res.is_null() { a } else { HAMT_Node::<i32, i32>::new_Branch_ptr(res) }
    }
}
