// Copyright 2026 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/maglev/hamt.h

use crate::lib::__bit::popcount::popcount_u32;
use crate::lib::__utility::pair::pair_i32_i32;
use crate::src::copies::base::hashing::hash_i32;
use crate::src::copies::lib::__bit::countr::countr_zero_u32;
use crate::src::zone::zone::Zone;
use crate::test_::unittests::copies::lib::__vector::vector::vector_StackEntry;
use crate::test_::unittests::copies::src::base::pointer_with_payload::PointerWithPayload_void_NodeType_1;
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

// *
// A persistent (immutable) Hash Array Mapped Trie (HAMT).
//
// Characteristics:
// - Persistent: Insertions return a new tree sharing structure with the
//              old one.
// - Zone-allocated: Nodes are allocated efficiently in a specific memory zone.
// - Structure: Uses 5-bit chunks of the hash to index into 32-way Branch nodes.
// - Compression: Branch nodes use a bitmap to store only present children
//               (dense array).
// - Collisions: Leaf nodes use a linked list for hash collisions.
//              Note that the collision only happens if 60 bits are the same!
//              (30 bits for 32-bit systems).
//
// API & Complexity:
//
// const Value* find(const Key& key) const
// - Time:  O(log32 N)
// - Space: O(1)
// - Description: Returns a pointer to the value associated with the key,
// or nullptr if the key is not present.
//
// HAMT insert(Key key, Value value) const
// - Time:  O(log32 N)
// - Space: O(log32 N) (Due to path copying)
// - Description: Returns a new tree with the key inserted.
// - Note on existing keys: If the key already exists, the value is updated
// in the new tree. If the new value is identical to the existing value,
// the operation is a no-op and the existing structure is returned.
//
// HAMT merge_into(Zone* zone, const HAMT& other, Func&& f) const
// - Time:  O(N) (worst case; subtrees shared by pointer are skipped)
// - Space: O(C * log32 N), where C is the number of values changed by 'f'
// - Description: Returns a new tree where values in 'this' are updated
// using values from 'other' via the functor 'f'. This operation only
// affects keys present in 'this' (left join).
// - Note on sharing: Like insert, merging is copy-on-write. Only nodes on
// the path to a changed value are copied. If 'f' changes no value, the
// operation is a no-op and the existing structure is returned.
//
// HAMT intersect(Zone* zone, const HAMT& other, Func&& f) const
// - Description: Like merge_into, but drops keys absent from either tree.
//
// Data Structure Diagram:
//
// Hash (size_t)
// +-----+- ... -------+-------+-------+
// | X X |   ...       | Lvl 1 | Lvl 0 |  <-- 5 bits per level
// +-----+- ... -------+-------+-------+
// |   |
// |   +-> Last 4 bits are unused. After that we consider a hash collision.
// v
// [ Branch (Lvl 0, Shift 0)]
// +---------------------------+
// | Bitmap: 0..010010 (32bit) |  <-- Indicates which indexes exist
// +---------------------------+
// | Children[] (Dense Array)  |
// | [0]: Node ----------------------> [ Leaf ]
// | [1]: Node --+             |       +-----------------------+
// +--------------|------------+       | Key: "A", Value: 1    |
//               |                    | Next: nullptr         |
//               v                    +-----------------------+
//              [ Branch (Lvl 1, Shift 5) ]
//              +-------------------------+
//              | Bitmap: ...             |
//              +-------------------------+
//              | ...                     |
#[repr(C)]
#[derive(Clone, Copy)]
pub struct HAMT_i32_i32 {
    pub root_: HAMT_i32_i32_Node,
}

pub type HAMT_i32_i32_NodeType = u8;
impl HAMT_i32_i32 {
    pub const kLeaf: HAMT_i32_i32_NodeType = 0;
    pub const kBranch: HAMT_i32_i32_NodeType = 1;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HAMT_i32_i32_Node {
    pub payload_: PointerWithPayload_void_NodeType_1,
}

impl HAMT_i32_i32_Node {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            payload_: PointerWithPayload_void_NodeType_1::new(std::ptr::null_mut::<rt::c_void>(), HAMT_i32_i32::kLeaf),
        }
    }

    #[inline]
    pub unsafe fn new_Leaf_ptr(leaf: *mut HAMT_i32_i32_Leaf) -> Self {
        Self { payload_: PointerWithPayload_void_NodeType_1::new(leaf as *mut rt::c_void, HAMT_i32_i32::kLeaf) }
    }

    #[inline]
    pub unsafe fn new_Branch_ptr(branch: *mut HAMT_i32_i32_Branch) -> Self {
        Self { payload_: PointerWithPayload_void_NodeType_1::new(branch as *mut rt::c_void, HAMT_i32_i32::kBranch) }
    }

    #[inline]
    pub unsafe fn op_eq(self, other: Self) -> bool { self.payload_.raw() == other.payload_.raw() }

    #[inline]
    pub unsafe fn IsNull(self) -> bool { self.payload_.raw() == 0 }

    #[inline]
    pub unsafe fn type_(self) -> HAMT_i32_i32_NodeType { self.payload_.GetPayload() }

    #[inline]
    pub unsafe fn AsLeaf(self) -> *mut HAMT_i32_i32_Leaf {
        self.payload_.GetPointerWithKnownPayload(HAMT_i32_i32::kLeaf) as *mut HAMT_i32_i32_Leaf
    }

    #[inline]
    pub unsafe fn AsBranch(self) -> *mut HAMT_i32_i32_Branch {
        self.payload_.GetPointerWithKnownPayload(HAMT_i32_i32::kBranch) as *mut HAMT_i32_i32_Branch
    }
}

// Branch nodes contain a bitmap and array of nodes (allocated after the
// struct). The bitmap indicates which of the kBits of the hashed key is in
// the array of nodes. The array of nodes is dense (no holes).
#[repr(C)]
#[derive(Clone, Copy)]
pub struct HAMT_i32_i32_Branch {
    pub bitmap: u32,
    pub children: [HAMT_i32_i32_Node; 0],
}

impl HAMT_i32_i32_Branch {
    #[inline]
    pub unsafe fn new(bitmap: u32) -> Self { Self { bitmap, children: rt::room!([HAMT_i32_i32_Node; 0]) } }

    // Number of nodes in this branch level.
    #[inline]
    pub unsafe fn size(this: *const Self) -> i32 { popcount_u32((*this).bitmap) }

    #[inline]
    pub unsafe fn has_child_in_bit(this: *const Self, bit: i32) -> bool {
        ((*this).bitmap & 1u32.wrapping_shl(bit as u32)) != 0
    }

    #[inline]
    pub unsafe fn get_index(this: *const Self, bit: i32) -> i32 {
        popcount_u32((*this).bitmap & 1u32.wrapping_shl(bit as u32).wrapping_sub(1))
    }

    #[inline]
    pub unsafe fn get_child_const(this: *const Self, idx: i32) -> HAMT_i32_i32_Node {
        *(&raw const (*this).children as *const HAMT_i32_i32_Node).offset(idx as isize)
    }

    #[inline]
    pub unsafe fn get_child(this: *mut Self, idx: i32) -> HAMT_i32_i32_Node {
        *(&raw mut (*this).children as *mut HAMT_i32_i32_Node).offset(idx as isize)
    }

    #[inline]
    pub unsafe fn set_child(this: *mut Self, idx: i32, node: HAMT_i32_i32_Node) {
        *(&raw mut (*this).children as *mut HAMT_i32_i32_Node).offset(idx as isize) = node;
    }
}

// Leaf nodes contain a key/value pair.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct HAMT_i32_i32_Leaf {
    pub key: i32,
    pub value: i32,
    pub hash: usize,
    pub next: *mut HAMT_i32_i32_Leaf,
}

impl HAMT_i32_i32_Leaf {
    #[inline]
    pub unsafe fn new(key: i32, value: i32, hash: usize, next: *mut Self) -> Self { Self { key, value, hash, next } }
}

impl HAMT_i32_i32 {
    #[inline]
    pub unsafe fn new() -> Self { Self { root_: HAMT_i32_i32_Node::new() } }

    #[inline]
    pub unsafe fn begin(ret: *mut HAMT_i32_i32_Iterator_, this: Self) { HAMT_i32_i32_Iterator_::ctor(ret, this.root_); }

    #[inline]
    pub unsafe fn end(ret: *mut HAMT_i32_i32_Iterator_, this: Self) {
        HAMT_i32_i32_Iterator_::ctor(ret, HAMT_i32_i32_Node::new());
    }

    #[inline]
    pub unsafe fn insert(this: *const Self, zone: *mut Zone, key: i32, value: i32) -> Self {
        let hash: usize = rt::zeroed!(hash_i32).call(key);
        Self::new_Node(Self::InsertRec(this, zone, (*this).root_, &raw const key, &raw const value, hash, 0))
    }

    #[inline]
    pub unsafe fn find(this: *const Self, key: *const i32) -> *const i32 {
        let hash: usize = rt::zeroed!(hash_i32).call(*key);
        (*this).FindHelper((*this).root_, key, hash, 0)
    }

    // WARNING: This is not symmetrical.
    // Merges 'other' into 'this'. If a key exists in both, 'f' is called to
    // resolve the conflict: f(this_value, other_value).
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

    // Intersects 'this' and 'other'. Only keys present in both trees are kept,
    // with their values combined via f(this_value, other_value). Shared subtrees
    // are reused without calling 'f', so f(v, v) must be v.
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
}

// *
// Iterator for traversing all entries in the HAMT.
//
// Iteration Strategy:
// This iterator implements a non-recursive Depth-First Search (DFS)
// traversal.
// - It maintains a `stack_` of `Branch` nodes representing the path from the
// root down to the current level.
// - Each stack entry tracks the current index being visited within that
// branch's dense child array.
// - Hash Collisions: When a Leaf is encountered, `current_` iterates through
// the linked list of collisions (if any) before the iterator backtracks
// to the parent branch to find the next sibling.
//
// Ordering Note:
// Iteration order is determined by the hash layout (implementation detail),
// NOT by insertion order or key sorting. It should be considered
// unpredictable.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct HAMT_i32_i32_Iterator_ {
    pub current_: *const HAMT_i32_i32_Leaf,
    pub stack_: vector_StackEntry,
}

impl rt::Destroy for HAMT_i32_i32_Iterator_ {
    #[inline(always)]
    unsafe fn destroy(this: *mut HAMT_i32_i32_Iterator_) { HAMT_i32_i32_Iterator_::dtor(this) }
}

impl HAMT_i32_i32_Iterator_ {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { vector_StackEntry::dtor(&raw mut (*this).stack_); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HAMT_i32_i32_Iterator__StackEntry {
    pub node: *mut HAMT_i32_i32_Branch,
    pub idx: i32,
}

impl HAMT_i32_i32_Iterator_ {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, root: HAMT_i32_i32_Node) {
        (*this).current_ = std::ptr::null::<HAMT_i32_i32_Leaf>();
        (*this).stack_ = vector_StackEntry::new();
        Self::Push(this, root);
    }

    #[inline]
    pub unsafe fn op_eq(this: *const Self, other: *const Self) -> bool { (*this).current_ == (*other).current_ }

    #[inline]
    pub unsafe fn op_ne(this: *const Self, other: *const Self) -> bool { !Self::op_eq(this, other) }

    #[inline]
    pub unsafe fn op_inc(this: *mut Self) {
        if (*this).current_.is_null() {
            return;
        }
        // Move to next collision in chain.
        if !(*(*this).current_).next.is_null() {
            (*this).current_ = (*(*this).current_).next;
            return;
        }
        // Backtrack up the tree.
        while !vector_StackEntry::empty(&raw const (*this).stack_) {
            let entry: *mut HAMT_i32_i32_Iterator__StackEntry = vector_StackEntry::back(&raw mut (*this).stack_);
            (*entry).idx = (*entry).idx.wrapping_add(1);
            if (*entry).idx < HAMT_i32_i32_Branch::size((*entry).node) {
                // Found a sibling, descend.
                Self::Push(this, HAMT_i32_i32_Branch::get_child((*entry).node, (*entry).idx));
                return;
            }
            vector_StackEntry::pop_back(&raw mut (*this).stack_);
        }
        // Done.
        (*this).current_ = std::ptr::null::<HAMT_i32_i32_Leaf>();
    }

    #[inline]
    pub unsafe fn op_deref(this: *const Self) -> pair_i32_i32 {
        pair_i32_i32::new_6aa2((*(*this).current_).key, (*(*this).current_).value)
    }

    #[inline]
    pub unsafe fn Push(this: *mut Self, mut node: HAMT_i32_i32_Node) {
        while !node.IsNull() {
            if node.type_() == HAMT_i32_i32::kLeaf {
                (*this).current_ = node.AsLeaf();
                return;
            }
            let branch: *mut HAMT_i32_i32_Branch = node.AsBranch();
            vector_StackEntry::push_back(
                &raw mut (*this).stack_,
                &mut HAMT_i32_i32_Iterator__StackEntry { node: branch, idx: 0 },
            );
            node = HAMT_i32_i32_Branch::get_child(branch, 0);
        }
    }
}

impl HAMT_i32_i32 {
    // Each level uses 5 bits from the hash.
    pub const kBits: i32 = 5;

    pub const kWidth: i32 = 1 << Self::kBits;

    pub const kMask: i32 = Self::kWidth - 1;

    // Max shift done by the last level (max tree height).
    pub const kMaxShift: i32 = (size_of::<usize>() * 8 - Self::kBits as usize) as i32;

    #[inline]
    pub unsafe fn new_Node(root: HAMT_i32_i32_Node) -> Self { Self { root_: root } }

    #[inline]
    pub unsafe fn NewLeaf(
        self,
        zone: *mut Zone,
        mut key: i32,
        mut value: i32,
        mut hash: usize,
        mut next: *mut HAMT_i32_i32_Leaf,
    ) -> *mut HAMT_i32_i32_Leaf {
        Zone::New_Leaf_i32_ref_7016(zone, &raw mut key, &raw mut value, &raw mut hash, &raw mut next)
    }

    #[inline]
    pub unsafe fn NewBranch(self, zone: *mut Zone, bitmap: u32, count: i32) -> *mut HAMT_i32_i32_Branch {
        let total_bytes: usize = size_of::<HAMT_i32_i32_Branch>()
            .wrapping_add((count as usize).wrapping_mul(size_of::<HAMT_i32_i32_Node>()));
        let branch = Zone::Allocate_void_ptr(zone, total_bytes);
        rt::new_at(branch as *mut HAMT_i32_i32_Branch, HAMT_i32_i32_Branch::new(bitmap))
    }

    #[inline]
    pub unsafe fn CloneBranch(self, zone: *mut Zone, old_branch: *mut HAMT_i32_i32_Branch) -> *mut HAMT_i32_i32_Branch {
        let new_branch: *mut HAMT_i32_i32_Branch =
            self.NewBranch(zone, (*old_branch).bitmap, HAMT_i32_i32_Branch::size(old_branch));
        rt::memcpy(
            &raw mut (*new_branch).children as *mut rt::c_void,
            &raw mut (*old_branch).children as *const rt::c_void,
            (HAMT_i32_i32_Branch::size(old_branch) as usize).wrapping_mul(size_of::<HAMT_i32_i32_Node>()),
        );
        new_branch
    }

    #[inline]
    pub unsafe fn InsertInCollisionListRec(
        this: *const Self,
        zone: *mut Zone,
        leaf: *mut HAMT_i32_i32_Leaf,
        key: *const i32,
        value: *const i32,
        hash: usize,
    ) -> *mut HAMT_i32_i32_Leaf {
        if leaf.is_null() {
            return (*this).NewLeaf(zone, *key, *value, hash, std::ptr::null_mut::<HAMT_i32_i32_Leaf>());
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
        leaf: *mut HAMT_i32_i32_Leaf,
        key: *const i32,
        value: *const i32,
        hash: usize,
        shift: i32,
    ) -> HAMT_i32_i32_Node {
        // Same key.
        if (*leaf).key == *key {
            if (*leaf).value == *value {
                return HAMT_i32_i32_Node::new_Leaf_ptr(leaf);
            }
            return HAMT_i32_i32_Node::new_Leaf_ptr((*this).NewLeaf(zone, *key, *value, hash, (*leaf).next));
        }
        // Hash collision or max depth.
        if (*leaf).hash == hash || shift > Self::kMaxShift {
            return HAMT_i32_i32_Node::new_Leaf_ptr(Self::InsertInCollisionListRec(this, zone, leaf, key, value, hash));
        }
        // Partial hash match. Add a new tree level: we need to push the existing
        // leaf deeper and insert the new key.
        let old_bit: i32 = (*leaf).hash.wrapping_shr(shift as u32) as i32 & Self::kMask;
        let new_bit: i32 = hash.wrapping_shr(shift as u32) as i32 & Self::kMask;
        // Bits are different, so we will stop in the next level.
        // Just create the branch directly.
        if old_bit != new_bit {
            let new_leaf: *mut HAMT_i32_i32_Leaf =
                (*this).NewLeaf(zone, *key, *value, hash, std::ptr::null_mut::<HAMT_i32_i32_Leaf>());
            let bitmap: u32 = 1u32.wrapping_shl(old_bit as u32) | 1u32.wrapping_shl(new_bit as u32);
            let branch: *mut HAMT_i32_i32_Branch = (*this).NewBranch(zone, bitmap, 2);
            HAMT_i32_i32_Branch::set_child(
                branch,
                0,
                HAMT_i32_i32_Node::new_Leaf_ptr(if old_bit < new_bit { leaf } else { new_leaf }),
            );
            HAMT_i32_i32_Branch::set_child(
                branch,
                1,
                HAMT_i32_i32_Node::new_Leaf_ptr(if old_bit < new_bit { new_leaf } else { leaf }),
            );
            return HAMT_i32_i32_Node::new_Branch_ptr(branch);
        }
        // Bitmaps are the same. Recurse.
        let child = Self::InsertRec(
            this,
            zone,
            HAMT_i32_i32_Node::new_Leaf_ptr(leaf),
            key,
            value,
            hash,
            shift.wrapping_add(Self::kBits),
        );
        let branch: *mut HAMT_i32_i32_Branch = (*this).NewBranch(zone, 1u32.wrapping_shl(old_bit as u32), 1);
        HAMT_i32_i32_Branch::set_child(branch, 0, child);
        HAMT_i32_i32_Node::new_Branch_ptr(branch)
    }

    #[inline]
    pub unsafe fn InsertRec(
        this: *const Self,
        zone: *mut Zone,
        node: HAMT_i32_i32_Node,
        key: *const i32,
        value: *const i32,
        hash: usize,
        shift: i32,
    ) -> HAMT_i32_i32_Node {
        if node.IsNull() {
            return HAMT_i32_i32_Node::new_Leaf_ptr((*this).NewLeaf(
                zone,
                *key,
                *value,
                hash,
                std::ptr::null_mut::<HAMT_i32_i32_Leaf>(),
            ));
        }
        if node.type_() == Self::kLeaf {
            return Self::InsertInLeaf(this, zone, node.AsLeaf(), key, value, hash, shift);
        }
        let branch: *mut HAMT_i32_i32_Branch = node.AsBranch();
        let bit: i32 = hash.wrapping_shr(shift as u32) as i32 & Self::kMask;
        let idx = HAMT_i32_i32_Branch::get_index(branch, bit);
        if HAMT_i32_i32_Branch::has_child_in_bit(branch, bit) {
            // Child already exits at this bit.
            let existing_child = HAMT_i32_i32_Branch::get_child(branch, idx);
            let new_child =
                Self::InsertRec(this, zone, existing_child, key, value, hash, shift.wrapping_add(Self::kBits));
            // No change.
            if existing_child.op_eq(new_child) {
                return HAMT_i32_i32_Node::new_Branch_ptr(branch);
            }
            let copy: *mut HAMT_i32_i32_Branch = (*this).CloneBranch(zone, branch);
            HAMT_i32_i32_Branch::set_child(copy, idx, new_child);
            return HAMT_i32_i32_Node::new_Branch_ptr(copy);
        }
        // New bit. Add a new leaf and insert into a new copy of a branch node.
        let new_child = HAMT_i32_i32_Node::new_Leaf_ptr((*this).NewLeaf(
            zone,
            *key,
            *value,
            hash,
            std::ptr::null_mut::<HAMT_i32_i32_Leaf>(),
        ));
        let new_map: u32 = (*branch).bitmap | 1u32.wrapping_shl(bit as u32);
        let old_count = HAMT_i32_i32_Branch::size(branch);
        let copy: *mut HAMT_i32_i32_Branch = (*this).NewBranch(zone, new_map, old_count.wrapping_add(1));
        let src = &raw mut (*branch).children as *mut HAMT_i32_i32_Node;
        let dst = &raw mut (*copy).children as *mut HAMT_i32_i32_Node;
        // Memcpy split around idx.
        if idx > 0 {
            rt::memcpy(
                dst as *mut rt::c_void,
                src as *const rt::c_void,
                (idx as usize).wrapping_mul(size_of::<HAMT_i32_i32_Node>()),
            );
        }
        *dst.offset(idx as isize) = new_child;
        if idx < old_count {
            rt::memcpy(
                dst.offset(idx as isize).add(1) as *mut rt::c_void,
                src.offset(idx as isize) as *const rt::c_void,
                (old_count.wrapping_sub(idx) as usize).wrapping_mul(size_of::<HAMT_i32_i32_Node>()),
            );
        }
        HAMT_i32_i32_Node::new_Branch_ptr(copy)
    }

    #[inline]
    pub unsafe fn FindHelper(
        self,
        mut node: HAMT_i32_i32_Node,
        key: *const i32,
        hash: usize,
        mut shift: i32,
    ) -> *const i32 {
        while !node.IsNull() {
            if node.type_() == Self::kLeaf {
                return self.FindInCollisionList(node.AsLeaf(), *key);
            }
            let branch = node.AsBranch() as *const HAMT_i32_i32_Branch;
            let bit: i32 = hash.wrapping_shr(shift as u32) as i32 & Self::kMask;
            if !HAMT_i32_i32_Branch::has_child_in_bit(branch, bit) {
                return std::ptr::null::<i32>();
            }
            let idx = HAMT_i32_i32_Branch::get_index(branch, bit);
            node = HAMT_i32_i32_Branch::get_child_const(branch, idx);
            shift = shift.wrapping_add(Self::kBits);
        }
        std::ptr::null::<i32>()
    }

    #[inline]
    pub unsafe fn FindInCollisionList(self, list: *mut HAMT_i32_i32_Leaf, key: i32) -> *mut i32 {
        let mut cur = list;
        while !cur.is_null() {
            if (*cur).key == key {
                return &raw mut (*cur).value;
            }
            cur = (*cur).next;
        }
        std::ptr::null_mut::<i32>()
    }
}

pub type HAMT_i32_i32_MergeMode = i32;
pub mod hamt_i32_i32_merge_mode {
    pub const kLeftJoin: i32 = 0;
    pub const kIntersect: i32 = 1;
}

impl HAMT_i32_i32 {
    #[inline]
    pub unsafe fn HasSingleHash(leaf: *const HAMT_i32_i32_Leaf) -> bool {
        let mut c = (*leaf).next as *const HAMT_i32_i32_Leaf;
        while !c.is_null() {
            if (*c).hash != (*leaf).hash {
                return false;
            }
            c = (*c).next;
        }
        true
    }

    // Merges list2 into list1, i.e. keys that are only in list2 are dropped.
    // A leaf is only reallocated if its value, or the value of a leaf behind it
    // in the chain, actually changes.
    #[inline]
    pub unsafe fn maglev_MergeCollisionLists_1_Lambda_ref_Zone_ptr_Leaf_ptr_Leaf_ptr_Lambda_ref_const_465_186b4(
        this: *const Self,
        zone: *mut Zone,
        list1: *mut HAMT_i32_i32_Leaf,
        list2: *mut HAMT_i32_i32_Leaf,
        f: *mut HAMTTest_IntersectDropsNonSharedKeys_Test_TestBody_Lambda,
    ) -> *mut HAMT_i32_i32_Leaf {
        if list1.is_null() {
            return std::ptr::null_mut::<HAMT_i32_i32_Leaf>();
        }
        let new_next =
            Self::maglev_MergeCollisionLists_1_Lambda_ref_Zone_ptr_Leaf_ptr_Leaf_ptr_Lambda_ref_const_465_186b4(
                this,
                zone,
                (*list1).next,
                list2,
                f,
            );
        let value: *mut i32 = (*this).FindInCollisionList(list2, (*list1).key);
        if 1 == hamt_i32_i32_merge_mode::kIntersect && value.is_null() {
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
        list1: *mut HAMT_i32_i32_Leaf,
        list2: *mut HAMT_i32_i32_Leaf,
        f: *mut HAMTTest_IntersectWithoutChangesDoesNotAllocate_Test_TestBody_Lambda,
    ) -> *mut HAMT_i32_i32_Leaf {
        if list1.is_null() {
            return std::ptr::null_mut::<HAMT_i32_i32_Leaf>();
        }
        let new_next =
            Self::maglev_MergeCollisionLists_1_Lambda_ref_Zone_ptr_Leaf_ptr_Leaf_ptr_Lambda_ref_const_465_88c82(
                this,
                zone,
                (*list1).next,
                list2,
                f,
            );
        let value: *mut i32 = (*this).FindInCollisionList(list2, (*list1).key);
        if 1 == hamt_i32_i32_merge_mode::kIntersect && value.is_null() {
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
        list1: *mut HAMT_i32_i32_Leaf,
        list2: *mut HAMT_i32_i32_Leaf,
        f: *mut HAMTTest_IntersectWithSubsetReturnsOtherWithoutAllocating_Test_TestBody_Lambda,
    ) -> *mut HAMT_i32_i32_Leaf {
        if list1.is_null() {
            return std::ptr::null_mut::<HAMT_i32_i32_Leaf>();
        }
        let new_next =
            Self::maglev_MergeCollisionLists_1_Lambda_ref_Zone_ptr_Leaf_ptr_Leaf_ptr_Lambda_ref_const_465_1e9b2(
                this,
                zone,
                (*list1).next,
                list2,
                f,
            );
        let value: *mut i32 = (*this).FindInCollisionList(list2, (*list1).key);
        if 1 == hamt_i32_i32_merge_mode::kIntersect && value.is_null() {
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
        list1: *mut HAMT_i32_i32_Leaf,
        list2: *mut HAMT_i32_i32_Leaf,
        f: *mut HAMTTest_IntersectCollisions_Test_TestBody_Lambda,
    ) -> *mut HAMT_i32_i32_Leaf {
        if list1.is_null() {
            return std::ptr::null_mut::<HAMT_i32_i32_Leaf>();
        }
        let new_next =
            Self::maglev_MergeCollisionLists_1_Lambda_ref_Zone_ptr_Leaf_ptr_Leaf_ptr_Lambda_ref_const_465_1c3cc(
                this,
                zone,
                (*list1).next,
                list2,
                f,
            );
        let value: *mut i32 = (*this).FindInCollisionList(list2, (*list1).key);
        if 1 == hamt_i32_i32_merge_mode::kIntersect && value.is_null() {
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
        list1: *mut HAMT_i32_i32_Leaf,
        list2: *mut HAMT_i32_i32_Leaf,
        f: *mut HAMTTest_IntersectDeepBranchCollapsesToCanonicalLeaf_Test_TestBody_Lambda,
    ) -> *mut HAMT_i32_i32_Leaf {
        if list1.is_null() {
            return std::ptr::null_mut::<HAMT_i32_i32_Leaf>();
        }
        let new_next =
            Self::maglev_MergeCollisionLists_1_Lambda_ref_Zone_ptr_Leaf_ptr_Leaf_ptr_Lambda_ref_const_465_7db9e(
                this,
                zone,
                (*list1).next,
                list2,
                f,
            );
        let value: *mut i32 = (*this).FindInCollisionList(list2, (*list1).key);
        if 1 == hamt_i32_i32_merge_mode::kIntersect && value.is_null() {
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
    pub unsafe fn MergeCollisionLists_1_fn_ref(
        this: *const Self,
        zone: *mut Zone,
        list1: *mut HAMT_i32_i32_Leaf,
        list2: *mut HAMT_i32_i32_Leaf,
        f: Option<unsafe fn(i32, i32) -> i32>,
    ) -> *mut HAMT_i32_i32_Leaf {
        if list1.is_null() {
            return std::ptr::null_mut::<HAMT_i32_i32_Leaf>();
        }
        let new_next = Self::MergeCollisionLists_1_fn_ref(this, zone, (*list1).next, list2, f);
        let value: *mut i32 = (*this).FindInCollisionList(list2, (*list1).key);
        if 1 == hamt_i32_i32_merge_mode::kIntersect && value.is_null() {
            return new_next;
        }
        let merged: i32 = if !value.is_null() { rt::known(f)((*list1).value, *value) } else { (*list1).value };
        if new_next == (*list1).next && merged == (*list1).value {
            return list1;
        }
        (*this).NewLeaf(zone, (*list1).key, merged, (*list1).hash, new_next)
    }

    #[inline]
    pub unsafe fn maglev_MergeCollisionLists_0_Lambda_ref_Zone_ptr_Leaf_ptr_Leaf_ptr_Lambda_ref_const_465_4227e(
        this: *const Self,
        zone: *mut Zone,
        list1: *mut HAMT_i32_i32_Leaf,
        list2: *mut HAMT_i32_i32_Leaf,
        f: *mut HAMTTest_MergeIntoIsLeftJoin_Test_TestBody_Lambda,
    ) -> *mut HAMT_i32_i32_Leaf {
        if list1.is_null() {
            return std::ptr::null_mut::<HAMT_i32_i32_Leaf>();
        }
        let new_next =
            Self::maglev_MergeCollisionLists_0_Lambda_ref_Zone_ptr_Leaf_ptr_Leaf_ptr_Lambda_ref_const_465_4227e(
                this,
                zone,
                (*list1).next,
                list2,
                f,
            );
        let value: *mut i32 = (*this).FindInCollisionList(list2, (*list1).key);
        if 0 == hamt_i32_i32_merge_mode::kIntersect && value.is_null() {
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
        list1: *mut HAMT_i32_i32_Leaf,
        list2: *mut HAMT_i32_i32_Leaf,
        f: *mut HAMTTest_MergeIntoWithoutChangesDoesNotAllocate_Test_TestBody_Lambda,
    ) -> *mut HAMT_i32_i32_Leaf {
        if list1.is_null() {
            return std::ptr::null_mut::<HAMT_i32_i32_Leaf>();
        }
        let new_next =
            Self::maglev_MergeCollisionLists_0_Lambda_ref_Zone_ptr_Leaf_ptr_Leaf_ptr_Lambda_ref_const_465_3c03b(
                this,
                zone,
                (*list1).next,
                list2,
                f,
            );
        let value: *mut i32 = (*this).FindInCollisionList(list2, (*list1).key);
        if 0 == hamt_i32_i32_merge_mode::kIntersect && value.is_null() {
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
        list1: *mut HAMT_i32_i32_Leaf,
        list2: *mut HAMT_i32_i32_Leaf,
        f: *mut HAMTTest_MergeIntoWithoutChangesDoesNotAllocateWithCollisions_Test_TestBody_Lambda,
    ) -> *mut HAMT_i32_i32_Leaf {
        if list1.is_null() {
            return std::ptr::null_mut::<HAMT_i32_i32_Leaf>();
        }
        let new_next =
            Self::maglev_MergeCollisionLists_0_Lambda_ref_Zone_ptr_Leaf_ptr_Leaf_ptr_Lambda_ref_const_465_dd63a(
                this,
                zone,
                (*list1).next,
                list2,
                f,
            );
        let value: *mut i32 = (*this).FindInCollisionList(list2, (*list1).key);
        if 0 == hamt_i32_i32_merge_mode::kIntersect && value.is_null() {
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
        list1: *mut HAMT_i32_i32_Leaf,
        list2: *mut HAMT_i32_i32_Leaf,
        f: *mut HAMTTest_MergeIntoWithOneChangeIsAPathCopy_Test_TestBody_Lambda,
    ) -> *mut HAMT_i32_i32_Leaf {
        if list1.is_null() {
            return std::ptr::null_mut::<HAMT_i32_i32_Leaf>();
        }
        let new_next =
            Self::maglev_MergeCollisionLists_0_Lambda_ref_Zone_ptr_Leaf_ptr_Leaf_ptr_Lambda_ref_const_465_024bf(
                this,
                zone,
                (*list1).next,
                list2,
                f,
            );
        let value: *mut i32 = (*this).FindInCollisionList(list2, (*list1).key);
        if 0 == hamt_i32_i32_merge_mode::kIntersect && value.is_null() {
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
    pub unsafe fn MergeCollisionLists_0_fn_ref(
        this: *const Self,
        zone: *mut Zone,
        list1: *mut HAMT_i32_i32_Leaf,
        list2: *mut HAMT_i32_i32_Leaf,
        f: Option<unsafe fn(i32, i32) -> i32>,
    ) -> *mut HAMT_i32_i32_Leaf {
        if list1.is_null() {
            return std::ptr::null_mut::<HAMT_i32_i32_Leaf>();
        }
        let new_next = Self::MergeCollisionLists_0_fn_ref(this, zone, (*list1).next, list2, f);
        let value: *mut i32 = (*this).FindInCollisionList(list2, (*list1).key);
        if 0 == hamt_i32_i32_merge_mode::kIntersect && value.is_null() {
            return new_next;
        }
        let merged: i32 = if !value.is_null() { rt::known(f)((*list1).value, *value) } else { (*list1).value };
        if new_next == (*list1).next && merged == (*list1).value {
            return list1;
        }
        (*this).NewLeaf(zone, (*list1).key, merged, (*list1).hash, new_next)
    }

    #[inline]
    pub unsafe fn maglev_MergeIntoBranch_1_Lambda_ref_Zone_ptr_Branch_ptr_Leaf_ptr_i32_Lambda_ref_con_a8c30(
        this: *const Self,
        zone: *mut Zone,
        branch: *mut HAMT_i32_i32_Branch,
        leaf: *mut HAMT_i32_i32_Leaf,
        shift: i32,
        f: *mut HAMTTest_IntersectDropsNonSharedKeys_Test_TestBody_Lambda,
    ) -> HAMT_i32_i32_Node {
        let bit: i32 = (*leaf).hash.wrapping_shr(shift as u32) as i32 & Self::kMask;
        if !HAMT_i32_i32_Branch::has_child_in_bit(branch, bit) {
            return if 1 == hamt_i32_i32_merge_mode::kLeftJoin {
                HAMT_i32_i32_Node::new_Branch_ptr(branch)
            } else {
                HAMT_i32_i32_Node::new()
            };
        }
        let idx = HAMT_i32_i32_Branch::get_index(branch, bit);
        let merged = Self::maglev_MergeIntoRec_1_Lambda_ref_Zone_ptr_Node_Node_i32_Lambda_ref_const_515_c7732(
            this,
            zone,
            HAMT_i32_i32_Branch::get_child(branch, idx),
            HAMT_i32_i32_Node::new_Leaf_ptr(leaf),
            shift.wrapping_add(Self::kBits),
            f,
        );
        merged
    }

    #[inline]
    pub unsafe fn maglev_MergeIntoBranch_1_Lambda_ref_Zone_ptr_Branch_ptr_Leaf_ptr_i32_Lambda_ref_con_d90e1(
        this: *const Self,
        zone: *mut Zone,
        branch: *mut HAMT_i32_i32_Branch,
        leaf: *mut HAMT_i32_i32_Leaf,
        shift: i32,
        f: *mut HAMTTest_IntersectWithoutChangesDoesNotAllocate_Test_TestBody_Lambda,
    ) -> HAMT_i32_i32_Node {
        let bit: i32 = (*leaf).hash.wrapping_shr(shift as u32) as i32 & Self::kMask;
        if !HAMT_i32_i32_Branch::has_child_in_bit(branch, bit) {
            return if 1 == hamt_i32_i32_merge_mode::kLeftJoin {
                HAMT_i32_i32_Node::new_Branch_ptr(branch)
            } else {
                HAMT_i32_i32_Node::new()
            };
        }
        let idx = HAMT_i32_i32_Branch::get_index(branch, bit);
        let merged = Self::maglev_MergeIntoRec_1_Lambda_ref_Zone_ptr_Node_Node_i32_Lambda_ref_const_515_4786d(
            this,
            zone,
            HAMT_i32_i32_Branch::get_child(branch, idx),
            HAMT_i32_i32_Node::new_Leaf_ptr(leaf),
            shift.wrapping_add(Self::kBits),
            f,
        );
        merged
    }

    #[inline]
    pub unsafe fn maglev_MergeIntoBranch_1_Lambda_ref_Zone_ptr_Branch_ptr_Leaf_ptr_i32_Lambda_ref_con_0a2a4(
        this: *const Self,
        zone: *mut Zone,
        branch: *mut HAMT_i32_i32_Branch,
        leaf: *mut HAMT_i32_i32_Leaf,
        shift: i32,
        f: *mut HAMTTest_IntersectWithSubsetReturnsOtherWithoutAllocating_Test_TestBody_Lambda,
    ) -> HAMT_i32_i32_Node {
        let bit: i32 = (*leaf).hash.wrapping_shr(shift as u32) as i32 & Self::kMask;
        if !HAMT_i32_i32_Branch::has_child_in_bit(branch, bit) {
            return if 1 == hamt_i32_i32_merge_mode::kLeftJoin {
                HAMT_i32_i32_Node::new_Branch_ptr(branch)
            } else {
                HAMT_i32_i32_Node::new()
            };
        }
        let idx = HAMT_i32_i32_Branch::get_index(branch, bit);
        let merged = Self::maglev_MergeIntoRec_1_Lambda_ref_Zone_ptr_Node_Node_i32_Lambda_ref_const_515_35503(
            this,
            zone,
            HAMT_i32_i32_Branch::get_child(branch, idx),
            HAMT_i32_i32_Node::new_Leaf_ptr(leaf),
            shift.wrapping_add(Self::kBits),
            f,
        );
        merged
    }

    #[inline]
    pub unsafe fn maglev_MergeIntoBranch_1_Lambda_ref_Zone_ptr_Branch_ptr_Leaf_ptr_i32_Lambda_ref_con_ad02f(
        this: *const Self,
        zone: *mut Zone,
        branch: *mut HAMT_i32_i32_Branch,
        leaf: *mut HAMT_i32_i32_Leaf,
        shift: i32,
        f: *mut HAMTTest_IntersectCollisions_Test_TestBody_Lambda,
    ) -> HAMT_i32_i32_Node {
        let bit: i32 = (*leaf).hash.wrapping_shr(shift as u32) as i32 & Self::kMask;
        if !HAMT_i32_i32_Branch::has_child_in_bit(branch, bit) {
            return if 1 == hamt_i32_i32_merge_mode::kLeftJoin {
                HAMT_i32_i32_Node::new_Branch_ptr(branch)
            } else {
                HAMT_i32_i32_Node::new()
            };
        }
        let idx = HAMT_i32_i32_Branch::get_index(branch, bit);
        let merged = Self::maglev_MergeIntoRec_1_Lambda_ref_Zone_ptr_Node_Node_i32_Lambda_ref_const_515_51672(
            this,
            zone,
            HAMT_i32_i32_Branch::get_child(branch, idx),
            HAMT_i32_i32_Node::new_Leaf_ptr(leaf),
            shift.wrapping_add(Self::kBits),
            f,
        );
        merged
    }

    #[inline]
    pub unsafe fn maglev_MergeIntoBranch_1_Lambda_ref_Zone_ptr_Branch_ptr_Leaf_ptr_i32_Lambda_ref_con_e4690(
        this: *const Self,
        zone: *mut Zone,
        branch: *mut HAMT_i32_i32_Branch,
        leaf: *mut HAMT_i32_i32_Leaf,
        shift: i32,
        f: *mut HAMTTest_IntersectDeepBranchCollapsesToCanonicalLeaf_Test_TestBody_Lambda,
    ) -> HAMT_i32_i32_Node {
        let bit: i32 = (*leaf).hash.wrapping_shr(shift as u32) as i32 & Self::kMask;
        if !HAMT_i32_i32_Branch::has_child_in_bit(branch, bit) {
            return if 1 == hamt_i32_i32_merge_mode::kLeftJoin {
                HAMT_i32_i32_Node::new_Branch_ptr(branch)
            } else {
                HAMT_i32_i32_Node::new()
            };
        }
        let idx = HAMT_i32_i32_Branch::get_index(branch, bit);
        let merged = Self::maglev_MergeIntoRec_1_Lambda_ref_Zone_ptr_Node_Node_i32_Lambda_ref_const_515_040e4(
            this,
            zone,
            HAMT_i32_i32_Branch::get_child(branch, idx),
            HAMT_i32_i32_Node::new_Leaf_ptr(leaf),
            shift.wrapping_add(Self::kBits),
            f,
        );
        merged
    }

    #[inline]
    pub unsafe fn MergeIntoBranch_1_fn_ref(
        this: *const Self,
        zone: *mut Zone,
        branch: *mut HAMT_i32_i32_Branch,
        leaf: *mut HAMT_i32_i32_Leaf,
        shift: i32,
        f: Option<unsafe fn(i32, i32) -> i32>,
    ) -> HAMT_i32_i32_Node {
        let bit: i32 = (*leaf).hash.wrapping_shr(shift as u32) as i32 & Self::kMask;
        if !HAMT_i32_i32_Branch::has_child_in_bit(branch, bit) {
            return if 1 == hamt_i32_i32_merge_mode::kLeftJoin {
                HAMT_i32_i32_Node::new_Branch_ptr(branch)
            } else {
                HAMT_i32_i32_Node::new()
            };
        }
        let idx = HAMT_i32_i32_Branch::get_index(branch, bit);
        let merged = Self::MergeIntoRec_1_fn_ref(
            this,
            zone,
            HAMT_i32_i32_Branch::get_child(branch, idx),
            HAMT_i32_i32_Node::new_Leaf_ptr(leaf),
            shift.wrapping_add(Self::kBits),
            f,
        );
        merged
    }

    #[inline]
    pub unsafe fn maglev_MergeIntoBranch_0_Lambda_ref_Zone_ptr_Branch_ptr_Leaf_ptr_i32_Lambda_ref_con_0cc05(
        this: *const Self,
        zone: *mut Zone,
        branch: *mut HAMT_i32_i32_Branch,
        leaf: *mut HAMT_i32_i32_Leaf,
        shift: i32,
        f: *mut HAMTTest_MergeIntoIsLeftJoin_Test_TestBody_Lambda,
    ) -> HAMT_i32_i32_Node {
        let bit: i32 = (*leaf).hash.wrapping_shr(shift as u32) as i32 & Self::kMask;
        if !HAMT_i32_i32_Branch::has_child_in_bit(branch, bit) {
            return if 0 == hamt_i32_i32_merge_mode::kLeftJoin {
                HAMT_i32_i32_Node::new_Branch_ptr(branch)
            } else {
                HAMT_i32_i32_Node::new()
            };
        }
        let idx = HAMT_i32_i32_Branch::get_index(branch, bit);
        let merged = Self::maglev_MergeIntoRec_0_Lambda_ref_Zone_ptr_Node_Node_i32_Lambda_ref_const_515_88f96(
            this,
            zone,
            HAMT_i32_i32_Branch::get_child(branch, idx),
            HAMT_i32_i32_Node::new_Leaf_ptr(leaf),
            shift.wrapping_add(Self::kBits),
            f,
        );
        if HAMT_i32_i32_Branch::get_child(branch, idx).op_eq(merged) {
            return HAMT_i32_i32_Node::new_Branch_ptr(branch);
        }
        let new_branch: *mut HAMT_i32_i32_Branch = (*this).CloneBranch(zone, branch);
        HAMT_i32_i32_Branch::set_child(new_branch, idx, merged);
        HAMT_i32_i32_Node::new_Branch_ptr(new_branch)
    }

    #[inline]
    pub unsafe fn maglev_MergeIntoBranch_0_Lambda_ref_Zone_ptr_Branch_ptr_Leaf_ptr_i32_Lambda_ref_con_9bf7a(
        this: *const Self,
        zone: *mut Zone,
        branch: *mut HAMT_i32_i32_Branch,
        leaf: *mut HAMT_i32_i32_Leaf,
        shift: i32,
        f: *mut HAMTTest_MergeIntoWithoutChangesDoesNotAllocate_Test_TestBody_Lambda,
    ) -> HAMT_i32_i32_Node {
        let bit: i32 = (*leaf).hash.wrapping_shr(shift as u32) as i32 & Self::kMask;
        if !HAMT_i32_i32_Branch::has_child_in_bit(branch, bit) {
            return if 0 == hamt_i32_i32_merge_mode::kLeftJoin {
                HAMT_i32_i32_Node::new_Branch_ptr(branch)
            } else {
                HAMT_i32_i32_Node::new()
            };
        }
        let idx = HAMT_i32_i32_Branch::get_index(branch, bit);
        let merged = Self::maglev_MergeIntoRec_0_Lambda_ref_Zone_ptr_Node_Node_i32_Lambda_ref_const_515_fb1a4(
            this,
            zone,
            HAMT_i32_i32_Branch::get_child(branch, idx),
            HAMT_i32_i32_Node::new_Leaf_ptr(leaf),
            shift.wrapping_add(Self::kBits),
            f,
        );
        if HAMT_i32_i32_Branch::get_child(branch, idx).op_eq(merged) {
            return HAMT_i32_i32_Node::new_Branch_ptr(branch);
        }
        let new_branch: *mut HAMT_i32_i32_Branch = (*this).CloneBranch(zone, branch);
        HAMT_i32_i32_Branch::set_child(new_branch, idx, merged);
        HAMT_i32_i32_Node::new_Branch_ptr(new_branch)
    }

    #[inline]
    pub unsafe fn maglev_MergeIntoBranch_0_Lambda_ref_Zone_ptr_Branch_ptr_Leaf_ptr_i32_Lambda_ref_con_d319d(
        this: *const Self,
        zone: *mut Zone,
        branch: *mut HAMT_i32_i32_Branch,
        leaf: *mut HAMT_i32_i32_Leaf,
        shift: i32,
        f: *mut HAMTTest_MergeIntoWithoutChangesDoesNotAllocateWithCollisions_Test_TestBody_Lambda,
    ) -> HAMT_i32_i32_Node {
        let bit: i32 = (*leaf).hash.wrapping_shr(shift as u32) as i32 & Self::kMask;
        if !HAMT_i32_i32_Branch::has_child_in_bit(branch, bit) {
            return if 0 == hamt_i32_i32_merge_mode::kLeftJoin {
                HAMT_i32_i32_Node::new_Branch_ptr(branch)
            } else {
                HAMT_i32_i32_Node::new()
            };
        }
        let idx = HAMT_i32_i32_Branch::get_index(branch, bit);
        let merged = Self::maglev_MergeIntoRec_0_Lambda_ref_Zone_ptr_Node_Node_i32_Lambda_ref_const_515_12459(
            this,
            zone,
            HAMT_i32_i32_Branch::get_child(branch, idx),
            HAMT_i32_i32_Node::new_Leaf_ptr(leaf),
            shift.wrapping_add(Self::kBits),
            f,
        );
        if HAMT_i32_i32_Branch::get_child(branch, idx).op_eq(merged) {
            return HAMT_i32_i32_Node::new_Branch_ptr(branch);
        }
        let new_branch: *mut HAMT_i32_i32_Branch = (*this).CloneBranch(zone, branch);
        HAMT_i32_i32_Branch::set_child(new_branch, idx, merged);
        HAMT_i32_i32_Node::new_Branch_ptr(new_branch)
    }

    #[inline]
    pub unsafe fn maglev_MergeIntoBranch_0_Lambda_ref_Zone_ptr_Branch_ptr_Leaf_ptr_i32_Lambda_ref_con_319ca(
        this: *const Self,
        zone: *mut Zone,
        branch: *mut HAMT_i32_i32_Branch,
        leaf: *mut HAMT_i32_i32_Leaf,
        shift: i32,
        f: *mut HAMTTest_MergeIntoWithOneChangeIsAPathCopy_Test_TestBody_Lambda,
    ) -> HAMT_i32_i32_Node {
        let bit: i32 = (*leaf).hash.wrapping_shr(shift as u32) as i32 & Self::kMask;
        if !HAMT_i32_i32_Branch::has_child_in_bit(branch, bit) {
            return if 0 == hamt_i32_i32_merge_mode::kLeftJoin {
                HAMT_i32_i32_Node::new_Branch_ptr(branch)
            } else {
                HAMT_i32_i32_Node::new()
            };
        }
        let idx = HAMT_i32_i32_Branch::get_index(branch, bit);
        let merged = Self::maglev_MergeIntoRec_0_Lambda_ref_Zone_ptr_Node_Node_i32_Lambda_ref_const_515_aa25e(
            this,
            zone,
            HAMT_i32_i32_Branch::get_child(branch, idx),
            HAMT_i32_i32_Node::new_Leaf_ptr(leaf),
            shift.wrapping_add(Self::kBits),
            f,
        );
        if HAMT_i32_i32_Branch::get_child(branch, idx).op_eq(merged) {
            return HAMT_i32_i32_Node::new_Branch_ptr(branch);
        }
        let new_branch: *mut HAMT_i32_i32_Branch = (*this).CloneBranch(zone, branch);
        HAMT_i32_i32_Branch::set_child(new_branch, idx, merged);
        HAMT_i32_i32_Node::new_Branch_ptr(new_branch)
    }

    #[inline]
    pub unsafe fn MergeIntoBranch_0_fn_ref(
        this: *const Self,
        zone: *mut Zone,
        branch: *mut HAMT_i32_i32_Branch,
        leaf: *mut HAMT_i32_i32_Leaf,
        shift: i32,
        f: Option<unsafe fn(i32, i32) -> i32>,
    ) -> HAMT_i32_i32_Node {
        let bit: i32 = (*leaf).hash.wrapping_shr(shift as u32) as i32 & Self::kMask;
        if !HAMT_i32_i32_Branch::has_child_in_bit(branch, bit) {
            return if 0 == hamt_i32_i32_merge_mode::kLeftJoin {
                HAMT_i32_i32_Node::new_Branch_ptr(branch)
            } else {
                HAMT_i32_i32_Node::new()
            };
        }
        let idx = HAMT_i32_i32_Branch::get_index(branch, bit);
        let merged = Self::MergeIntoRec_0_fn_ref(
            this,
            zone,
            HAMT_i32_i32_Branch::get_child(branch, idx),
            HAMT_i32_i32_Node::new_Leaf_ptr(leaf),
            shift.wrapping_add(Self::kBits),
            f,
        );
        if HAMT_i32_i32_Branch::get_child(branch, idx).op_eq(merged) {
            return HAMT_i32_i32_Node::new_Branch_ptr(branch);
        }
        let new_branch: *mut HAMT_i32_i32_Branch = (*this).CloneBranch(zone, branch);
        HAMT_i32_i32_Branch::set_child(new_branch, idx, merged);
        HAMT_i32_i32_Node::new_Branch_ptr(new_branch)
    }

    // Merges the entries of branch into the collision chain list. Leaves are
    // reused unless their value changes.
    #[inline]
    pub unsafe fn maglev_MergeIntoLeaf_1_Lambda_ref_Zone_ptr_Leaf_ptr_Branch_ptr_i32_Lambda_ref_con_545d2(
        this: *const Self,
        zone: *mut Zone,
        list: *mut HAMT_i32_i32_Leaf,
        branch: *mut HAMT_i32_i32_Branch,
        shift: i32,
        f: *mut HAMTTest_IntersectDropsNonSharedKeys_Test_TestBody_Lambda,
    ) -> *mut HAMT_i32_i32_Leaf {
        if list.is_null() {
            return std::ptr::null_mut::<HAMT_i32_i32_Leaf>();
        }
        let new_next = Self::maglev_MergeIntoLeaf_1_Lambda_ref_Zone_ptr_Leaf_ptr_Branch_ptr_i32_Lambda_ref_con_545d2(
            this,
            zone,
            (*list).next,
            branch,
            shift,
            f,
        );
        let value: *const i32 =
            (*this).FindHelper(HAMT_i32_i32_Node::new_Branch_ptr(branch), &raw const (*list).key, (*list).hash, shift);
        if 1 == hamt_i32_i32_merge_mode::kIntersect && value.is_null() {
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
        list: *mut HAMT_i32_i32_Leaf,
        branch: *mut HAMT_i32_i32_Branch,
        shift: i32,
        f: *mut HAMTTest_IntersectWithoutChangesDoesNotAllocate_Test_TestBody_Lambda,
    ) -> *mut HAMT_i32_i32_Leaf {
        if list.is_null() {
            return std::ptr::null_mut::<HAMT_i32_i32_Leaf>();
        }
        let new_next = Self::maglev_MergeIntoLeaf_1_Lambda_ref_Zone_ptr_Leaf_ptr_Branch_ptr_i32_Lambda_ref_con_03434(
            this,
            zone,
            (*list).next,
            branch,
            shift,
            f,
        );
        let value: *const i32 =
            (*this).FindHelper(HAMT_i32_i32_Node::new_Branch_ptr(branch), &raw const (*list).key, (*list).hash, shift);
        if 1 == hamt_i32_i32_merge_mode::kIntersect && value.is_null() {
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
        list: *mut HAMT_i32_i32_Leaf,
        branch: *mut HAMT_i32_i32_Branch,
        shift: i32,
        f: *mut HAMTTest_IntersectWithSubsetReturnsOtherWithoutAllocating_Test_TestBody_Lambda,
    ) -> *mut HAMT_i32_i32_Leaf {
        if list.is_null() {
            return std::ptr::null_mut::<HAMT_i32_i32_Leaf>();
        }
        let new_next = Self::maglev_MergeIntoLeaf_1_Lambda_ref_Zone_ptr_Leaf_ptr_Branch_ptr_i32_Lambda_ref_con_314da(
            this,
            zone,
            (*list).next,
            branch,
            shift,
            f,
        );
        let value: *const i32 =
            (*this).FindHelper(HAMT_i32_i32_Node::new_Branch_ptr(branch), &raw const (*list).key, (*list).hash, shift);
        if 1 == hamt_i32_i32_merge_mode::kIntersect && value.is_null() {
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
        list: *mut HAMT_i32_i32_Leaf,
        branch: *mut HAMT_i32_i32_Branch,
        shift: i32,
        f: *mut HAMTTest_IntersectCollisions_Test_TestBody_Lambda,
    ) -> *mut HAMT_i32_i32_Leaf {
        if list.is_null() {
            return std::ptr::null_mut::<HAMT_i32_i32_Leaf>();
        }
        let new_next = Self::maglev_MergeIntoLeaf_1_Lambda_ref_Zone_ptr_Leaf_ptr_Branch_ptr_i32_Lambda_ref_con_4daf6(
            this,
            zone,
            (*list).next,
            branch,
            shift,
            f,
        );
        let value: *const i32 =
            (*this).FindHelper(HAMT_i32_i32_Node::new_Branch_ptr(branch), &raw const (*list).key, (*list).hash, shift);
        if 1 == hamt_i32_i32_merge_mode::kIntersect && value.is_null() {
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
        list: *mut HAMT_i32_i32_Leaf,
        branch: *mut HAMT_i32_i32_Branch,
        shift: i32,
        f: *mut HAMTTest_IntersectDeepBranchCollapsesToCanonicalLeaf_Test_TestBody_Lambda,
    ) -> *mut HAMT_i32_i32_Leaf {
        if list.is_null() {
            return std::ptr::null_mut::<HAMT_i32_i32_Leaf>();
        }
        let new_next = Self::maglev_MergeIntoLeaf_1_Lambda_ref_Zone_ptr_Leaf_ptr_Branch_ptr_i32_Lambda_ref_con_65e0b(
            this,
            zone,
            (*list).next,
            branch,
            shift,
            f,
        );
        let value: *const i32 =
            (*this).FindHelper(HAMT_i32_i32_Node::new_Branch_ptr(branch), &raw const (*list).key, (*list).hash, shift);
        if 1 == hamt_i32_i32_merge_mode::kIntersect && value.is_null() {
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
    pub unsafe fn MergeIntoLeaf_1_fn_ref(
        this: *const Self,
        zone: *mut Zone,
        list: *mut HAMT_i32_i32_Leaf,
        branch: *mut HAMT_i32_i32_Branch,
        shift: i32,
        f: Option<unsafe fn(i32, i32) -> i32>,
    ) -> *mut HAMT_i32_i32_Leaf {
        if list.is_null() {
            return std::ptr::null_mut::<HAMT_i32_i32_Leaf>();
        }
        let new_next = Self::MergeIntoLeaf_1_fn_ref(this, zone, (*list).next, branch, shift, f);
        let value: *const i32 =
            (*this).FindHelper(HAMT_i32_i32_Node::new_Branch_ptr(branch), &raw const (*list).key, (*list).hash, shift);
        if 1 == hamt_i32_i32_merge_mode::kIntersect && value.is_null() {
            return new_next;
        }
        let merged: i32 = if !value.is_null() { rt::known(f)((*list).value, *value) } else { (*list).value };
        if new_next == (*list).next && merged == (*list).value {
            return list;
        }
        (*this).NewLeaf(zone, (*list).key, merged, (*list).hash, new_next)
    }

    #[inline]
    pub unsafe fn maglev_MergeIntoLeaf_0_Lambda_ref_Zone_ptr_Leaf_ptr_Branch_ptr_i32_Lambda_ref_con_c4c70(
        this: *const Self,
        zone: *mut Zone,
        list: *mut HAMT_i32_i32_Leaf,
        branch: *mut HAMT_i32_i32_Branch,
        shift: i32,
        f: *mut HAMTTest_MergeIntoIsLeftJoin_Test_TestBody_Lambda,
    ) -> *mut HAMT_i32_i32_Leaf {
        if list.is_null() {
            return std::ptr::null_mut::<HAMT_i32_i32_Leaf>();
        }
        let new_next = Self::maglev_MergeIntoLeaf_0_Lambda_ref_Zone_ptr_Leaf_ptr_Branch_ptr_i32_Lambda_ref_con_c4c70(
            this,
            zone,
            (*list).next,
            branch,
            shift,
            f,
        );
        let value: *const i32 =
            (*this).FindHelper(HAMT_i32_i32_Node::new_Branch_ptr(branch), &raw const (*list).key, (*list).hash, shift);
        if 0 == hamt_i32_i32_merge_mode::kIntersect && value.is_null() {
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
        list: *mut HAMT_i32_i32_Leaf,
        branch: *mut HAMT_i32_i32_Branch,
        shift: i32,
        f: *mut HAMTTest_MergeIntoWithoutChangesDoesNotAllocate_Test_TestBody_Lambda,
    ) -> *mut HAMT_i32_i32_Leaf {
        if list.is_null() {
            return std::ptr::null_mut::<HAMT_i32_i32_Leaf>();
        }
        let new_next = Self::maglev_MergeIntoLeaf_0_Lambda_ref_Zone_ptr_Leaf_ptr_Branch_ptr_i32_Lambda_ref_con_47834(
            this,
            zone,
            (*list).next,
            branch,
            shift,
            f,
        );
        let value: *const i32 =
            (*this).FindHelper(HAMT_i32_i32_Node::new_Branch_ptr(branch), &raw const (*list).key, (*list).hash, shift);
        if 0 == hamt_i32_i32_merge_mode::kIntersect && value.is_null() {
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
        list: *mut HAMT_i32_i32_Leaf,
        branch: *mut HAMT_i32_i32_Branch,
        shift: i32,
        f: *mut HAMTTest_MergeIntoWithoutChangesDoesNotAllocateWithCollisions_Test_TestBody_Lambda,
    ) -> *mut HAMT_i32_i32_Leaf {
        if list.is_null() {
            return std::ptr::null_mut::<HAMT_i32_i32_Leaf>();
        }
        let new_next = Self::maglev_MergeIntoLeaf_0_Lambda_ref_Zone_ptr_Leaf_ptr_Branch_ptr_i32_Lambda_ref_con_b87dc(
            this,
            zone,
            (*list).next,
            branch,
            shift,
            f,
        );
        let value: *const i32 =
            (*this).FindHelper(HAMT_i32_i32_Node::new_Branch_ptr(branch), &raw const (*list).key, (*list).hash, shift);
        if 0 == hamt_i32_i32_merge_mode::kIntersect && value.is_null() {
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
        list: *mut HAMT_i32_i32_Leaf,
        branch: *mut HAMT_i32_i32_Branch,
        shift: i32,
        f: *mut HAMTTest_MergeIntoWithOneChangeIsAPathCopy_Test_TestBody_Lambda,
    ) -> *mut HAMT_i32_i32_Leaf {
        if list.is_null() {
            return std::ptr::null_mut::<HAMT_i32_i32_Leaf>();
        }
        let new_next = Self::maglev_MergeIntoLeaf_0_Lambda_ref_Zone_ptr_Leaf_ptr_Branch_ptr_i32_Lambda_ref_con_a5d28(
            this,
            zone,
            (*list).next,
            branch,
            shift,
            f,
        );
        let value: *const i32 =
            (*this).FindHelper(HAMT_i32_i32_Node::new_Branch_ptr(branch), &raw const (*list).key, (*list).hash, shift);
        if 0 == hamt_i32_i32_merge_mode::kIntersect && value.is_null() {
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
    pub unsafe fn MergeIntoLeaf_0_fn_ref(
        this: *const Self,
        zone: *mut Zone,
        list: *mut HAMT_i32_i32_Leaf,
        branch: *mut HAMT_i32_i32_Branch,
        shift: i32,
        f: Option<unsafe fn(i32, i32) -> i32>,
    ) -> *mut HAMT_i32_i32_Leaf {
        if list.is_null() {
            return std::ptr::null_mut::<HAMT_i32_i32_Leaf>();
        }
        let new_next = Self::MergeIntoLeaf_0_fn_ref(this, zone, (*list).next, branch, shift, f);
        let value: *const i32 =
            (*this).FindHelper(HAMT_i32_i32_Node::new_Branch_ptr(branch), &raw const (*list).key, (*list).hash, shift);
        if 0 == hamt_i32_i32_merge_mode::kIntersect && value.is_null() {
            return new_next;
        }
        let merged: i32 = if !value.is_null() { rt::known(f)((*list).value, *value) } else { (*list).value };
        if new_next == (*list).next && merged == (*list).value {
            return list;
        }
        (*this).NewLeaf(zone, (*list).key, merged, (*list).hash, new_next)
    }

    #[inline]
    pub unsafe fn maglev_MergeIntoRec_1_Lambda_ref_Zone_ptr_Node_Node_i32_Lambda_ref_const_515_c7732(
        this: *const Self,
        zone: *mut Zone,
        a: HAMT_i32_i32_Node,
        b: HAMT_i32_i32_Node,
        shift: i32,
        f: *mut HAMTTest_IntersectDropsNonSharedKeys_Test_TestBody_Lambda,
    ) -> HAMT_i32_i32_Node {
        if a.op_eq(b) {
            return a;
        }
        if a.IsNull() || b.IsNull() {
            return if 1 == hamt_i32_i32_merge_mode::kLeftJoin { a } else { HAMT_i32_i32_Node::new() };
        }
        if a.type_() == Self::kLeaf && b.type_() == Self::kLeaf {
            return HAMT_i32_i32_Node::new_Leaf_ptr(
                Self::maglev_MergeCollisionLists_1_Lambda_ref_Zone_ptr_Leaf_ptr_Leaf_ptr_Lambda_ref_const_465_186b4(
                    this,
                    zone,
                    a.AsLeaf(),
                    b.AsLeaf(),
                    f,
                ),
            );
        }
        if a.type_() == Self::kLeaf {
            return HAMT_i32_i32_Node::new_Leaf_ptr(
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
        if b.type_() == Self::kLeaf {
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
        let brA: *mut HAMT_i32_i32_Branch = a.AsBranch();
        let brB: *mut HAMT_i32_i32_Branch = b.AsBranch();
        let shared_bits: u32 = (*brA).bitmap & (*brB).bitmap;
        let mut new_children: [HAMT_i32_i32_Node; 32] = {
            rt::local!(v_1, [HAMT_i32_i32_Node; 32]);
            rt::construct_array(v_1 as *mut HAMT_i32_i32_Node, 32usize, |e_2| *e_2 = HAMT_i32_i32_Node::new());
            *v_1
        };
        let mut new_bitmap: u32 = 0;
        let mut new_count: i32 = 0;
        let mut same_as_a: bool = shared_bits == (*brA).bitmap;
        let mut same_as_b: bool = shared_bits == (*brB).bitmap;
        let mut bits = shared_bits;
        while bits != 0 {
            let bit = countr_zero_u32(bits);
            let child_a = HAMT_i32_i32_Branch::get_child(brA, HAMT_i32_i32_Branch::get_index(brA, bit));
            let child_b = HAMT_i32_i32_Branch::get_child(brB, HAMT_i32_i32_Branch::get_index(brB, bit));
            let child = Self::maglev_MergeIntoRec_1_Lambda_ref_Zone_ptr_Node_Node_i32_Lambda_ref_const_515_c7732(
                this,
                zone,
                child_a,
                child_b,
                shift.wrapping_add(Self::kBits),
                f,
            );
            same_as_a &= child.op_eq(child_a);
            same_as_b &= child.op_eq(child_b);
            if !child.IsNull() {
                new_bitmap |= 1u32.wrapping_shl(bit as u32);
                *(&raw mut new_children as *mut HAMT_i32_i32_Node).offset(new_count as isize) = child;
                new_count = new_count.wrapping_add(1);
            }
            bits &= bits.wrapping_sub(1);
        }
        if new_count == 0 {
            return HAMT_i32_i32_Node::new();
        }
        if same_as_a {
            return a;
        }
        if same_as_b {
            return b;
        }
        if new_count == 1 && new_children[0].type_() == Self::kLeaf && Self::HasSingleHash(new_children[0].AsLeaf()) {
            return new_children[0];
        }
        let res: *mut HAMT_i32_i32_Branch = (*this).NewBranch(zone, new_bitmap, new_count);
        rt::memcpy(
            &raw mut (*res).children as *mut rt::c_void,
            &raw mut new_children as *const rt::c_void,
            (new_count as usize).wrapping_mul(size_of::<HAMT_i32_i32_Node>()),
        );
        HAMT_i32_i32_Node::new_Branch_ptr(res)
    }

    #[inline]
    pub unsafe fn maglev_MergeIntoRec_1_Lambda_ref_Zone_ptr_Node_Node_i32_Lambda_ref_const_515_4786d(
        this: *const Self,
        zone: *mut Zone,
        a: HAMT_i32_i32_Node,
        b: HAMT_i32_i32_Node,
        shift: i32,
        f: *mut HAMTTest_IntersectWithoutChangesDoesNotAllocate_Test_TestBody_Lambda,
    ) -> HAMT_i32_i32_Node {
        if a.op_eq(b) {
            return a;
        }
        if a.IsNull() || b.IsNull() {
            return if 1 == hamt_i32_i32_merge_mode::kLeftJoin { a } else { HAMT_i32_i32_Node::new() };
        }
        if a.type_() == Self::kLeaf && b.type_() == Self::kLeaf {
            return HAMT_i32_i32_Node::new_Leaf_ptr(
                Self::maglev_MergeCollisionLists_1_Lambda_ref_Zone_ptr_Leaf_ptr_Leaf_ptr_Lambda_ref_const_465_88c82(
                    this,
                    zone,
                    a.AsLeaf(),
                    b.AsLeaf(),
                    f,
                ),
            );
        }
        if a.type_() == Self::kLeaf {
            return HAMT_i32_i32_Node::new_Leaf_ptr(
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
        if b.type_() == Self::kLeaf {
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
        let brA: *mut HAMT_i32_i32_Branch = a.AsBranch();
        let brB: *mut HAMT_i32_i32_Branch = b.AsBranch();
        let shared_bits: u32 = (*brA).bitmap & (*brB).bitmap;
        let mut new_children: [HAMT_i32_i32_Node; 32] = {
            rt::local!(v_1, [HAMT_i32_i32_Node; 32]);
            rt::construct_array(v_1 as *mut HAMT_i32_i32_Node, 32usize, |e_2| *e_2 = HAMT_i32_i32_Node::new());
            *v_1
        };
        let mut new_bitmap: u32 = 0;
        let mut new_count: i32 = 0;
        let mut same_as_a: bool = shared_bits == (*brA).bitmap;
        let mut same_as_b: bool = shared_bits == (*brB).bitmap;
        let mut bits = shared_bits;
        while bits != 0 {
            let bit = countr_zero_u32(bits);
            let child_a = HAMT_i32_i32_Branch::get_child(brA, HAMT_i32_i32_Branch::get_index(brA, bit));
            let child_b = HAMT_i32_i32_Branch::get_child(brB, HAMT_i32_i32_Branch::get_index(brB, bit));
            let child = Self::maglev_MergeIntoRec_1_Lambda_ref_Zone_ptr_Node_Node_i32_Lambda_ref_const_515_4786d(
                this,
                zone,
                child_a,
                child_b,
                shift.wrapping_add(Self::kBits),
                f,
            );
            same_as_a &= child.op_eq(child_a);
            same_as_b &= child.op_eq(child_b);
            if !child.IsNull() {
                new_bitmap |= 1u32.wrapping_shl(bit as u32);
                *(&raw mut new_children as *mut HAMT_i32_i32_Node).offset(new_count as isize) = child;
                new_count = new_count.wrapping_add(1);
            }
            bits &= bits.wrapping_sub(1);
        }
        if new_count == 0 {
            return HAMT_i32_i32_Node::new();
        }
        if same_as_a {
            return a;
        }
        if same_as_b {
            return b;
        }
        if new_count == 1 && new_children[0].type_() == Self::kLeaf && Self::HasSingleHash(new_children[0].AsLeaf()) {
            return new_children[0];
        }
        let res: *mut HAMT_i32_i32_Branch = (*this).NewBranch(zone, new_bitmap, new_count);
        rt::memcpy(
            &raw mut (*res).children as *mut rt::c_void,
            &raw mut new_children as *const rt::c_void,
            (new_count as usize).wrapping_mul(size_of::<HAMT_i32_i32_Node>()),
        );
        HAMT_i32_i32_Node::new_Branch_ptr(res)
    }

    #[inline]
    pub unsafe fn maglev_MergeIntoRec_1_Lambda_ref_Zone_ptr_Node_Node_i32_Lambda_ref_const_515_35503(
        this: *const Self,
        zone: *mut Zone,
        a: HAMT_i32_i32_Node,
        b: HAMT_i32_i32_Node,
        shift: i32,
        f: *mut HAMTTest_IntersectWithSubsetReturnsOtherWithoutAllocating_Test_TestBody_Lambda,
    ) -> HAMT_i32_i32_Node {
        if a.op_eq(b) {
            return a;
        }
        if a.IsNull() || b.IsNull() {
            return if 1 == hamt_i32_i32_merge_mode::kLeftJoin { a } else { HAMT_i32_i32_Node::new() };
        }
        if a.type_() == Self::kLeaf && b.type_() == Self::kLeaf {
            return HAMT_i32_i32_Node::new_Leaf_ptr(
                Self::maglev_MergeCollisionLists_1_Lambda_ref_Zone_ptr_Leaf_ptr_Leaf_ptr_Lambda_ref_const_465_1e9b2(
                    this,
                    zone,
                    a.AsLeaf(),
                    b.AsLeaf(),
                    f,
                ),
            );
        }
        if a.type_() == Self::kLeaf {
            return HAMT_i32_i32_Node::new_Leaf_ptr(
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
        if b.type_() == Self::kLeaf {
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
        let brA: *mut HAMT_i32_i32_Branch = a.AsBranch();
        let brB: *mut HAMT_i32_i32_Branch = b.AsBranch();
        let shared_bits: u32 = (*brA).bitmap & (*brB).bitmap;
        let mut new_children: [HAMT_i32_i32_Node; 32] = {
            rt::local!(v_1, [HAMT_i32_i32_Node; 32]);
            rt::construct_array(v_1 as *mut HAMT_i32_i32_Node, 32usize, |e_2| *e_2 = HAMT_i32_i32_Node::new());
            *v_1
        };
        let mut new_bitmap: u32 = 0;
        let mut new_count: i32 = 0;
        let mut same_as_a: bool = shared_bits == (*brA).bitmap;
        let mut same_as_b: bool = shared_bits == (*brB).bitmap;
        let mut bits = shared_bits;
        while bits != 0 {
            let bit = countr_zero_u32(bits);
            let child_a = HAMT_i32_i32_Branch::get_child(brA, HAMT_i32_i32_Branch::get_index(brA, bit));
            let child_b = HAMT_i32_i32_Branch::get_child(brB, HAMT_i32_i32_Branch::get_index(brB, bit));
            let child = Self::maglev_MergeIntoRec_1_Lambda_ref_Zone_ptr_Node_Node_i32_Lambda_ref_const_515_35503(
                this,
                zone,
                child_a,
                child_b,
                shift.wrapping_add(Self::kBits),
                f,
            );
            same_as_a &= child.op_eq(child_a);
            same_as_b &= child.op_eq(child_b);
            if !child.IsNull() {
                new_bitmap |= 1u32.wrapping_shl(bit as u32);
                *(&raw mut new_children as *mut HAMT_i32_i32_Node).offset(new_count as isize) = child;
                new_count = new_count.wrapping_add(1);
            }
            bits &= bits.wrapping_sub(1);
        }
        if new_count == 0 {
            return HAMT_i32_i32_Node::new();
        }
        if same_as_a {
            return a;
        }
        if same_as_b {
            return b;
        }
        if new_count == 1 && new_children[0].type_() == Self::kLeaf && Self::HasSingleHash(new_children[0].AsLeaf()) {
            return new_children[0];
        }
        let res: *mut HAMT_i32_i32_Branch = (*this).NewBranch(zone, new_bitmap, new_count);
        rt::memcpy(
            &raw mut (*res).children as *mut rt::c_void,
            &raw mut new_children as *const rt::c_void,
            (new_count as usize).wrapping_mul(size_of::<HAMT_i32_i32_Node>()),
        );
        HAMT_i32_i32_Node::new_Branch_ptr(res)
    }

    #[inline]
    pub unsafe fn maglev_MergeIntoRec_1_Lambda_ref_Zone_ptr_Node_Node_i32_Lambda_ref_const_515_51672(
        this: *const Self,
        zone: *mut Zone,
        a: HAMT_i32_i32_Node,
        b: HAMT_i32_i32_Node,
        shift: i32,
        f: *mut HAMTTest_IntersectCollisions_Test_TestBody_Lambda,
    ) -> HAMT_i32_i32_Node {
        if a.op_eq(b) {
            return a;
        }
        if a.IsNull() || b.IsNull() {
            return if 1 == hamt_i32_i32_merge_mode::kLeftJoin { a } else { HAMT_i32_i32_Node::new() };
        }
        if a.type_() == Self::kLeaf && b.type_() == Self::kLeaf {
            return HAMT_i32_i32_Node::new_Leaf_ptr(
                Self::maglev_MergeCollisionLists_1_Lambda_ref_Zone_ptr_Leaf_ptr_Leaf_ptr_Lambda_ref_const_465_1c3cc(
                    this,
                    zone,
                    a.AsLeaf(),
                    b.AsLeaf(),
                    f,
                ),
            );
        }
        if a.type_() == Self::kLeaf {
            return HAMT_i32_i32_Node::new_Leaf_ptr(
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
        if b.type_() == Self::kLeaf {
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
        let brA: *mut HAMT_i32_i32_Branch = a.AsBranch();
        let brB: *mut HAMT_i32_i32_Branch = b.AsBranch();
        let shared_bits: u32 = (*brA).bitmap & (*brB).bitmap;
        let mut new_children: [HAMT_i32_i32_Node; 32] = {
            rt::local!(v_1, [HAMT_i32_i32_Node; 32]);
            rt::construct_array(v_1 as *mut HAMT_i32_i32_Node, 32usize, |e_2| *e_2 = HAMT_i32_i32_Node::new());
            *v_1
        };
        let mut new_bitmap: u32 = 0;
        let mut new_count: i32 = 0;
        let mut same_as_a: bool = shared_bits == (*brA).bitmap;
        let mut same_as_b: bool = shared_bits == (*brB).bitmap;
        let mut bits = shared_bits;
        while bits != 0 {
            let bit = countr_zero_u32(bits);
            let child_a = HAMT_i32_i32_Branch::get_child(brA, HAMT_i32_i32_Branch::get_index(brA, bit));
            let child_b = HAMT_i32_i32_Branch::get_child(brB, HAMT_i32_i32_Branch::get_index(brB, bit));
            let child = Self::maglev_MergeIntoRec_1_Lambda_ref_Zone_ptr_Node_Node_i32_Lambda_ref_const_515_51672(
                this,
                zone,
                child_a,
                child_b,
                shift.wrapping_add(Self::kBits),
                f,
            );
            same_as_a &= child.op_eq(child_a);
            same_as_b &= child.op_eq(child_b);
            if !child.IsNull() {
                new_bitmap |= 1u32.wrapping_shl(bit as u32);
                *(&raw mut new_children as *mut HAMT_i32_i32_Node).offset(new_count as isize) = child;
                new_count = new_count.wrapping_add(1);
            }
            bits &= bits.wrapping_sub(1);
        }
        if new_count == 0 {
            return HAMT_i32_i32_Node::new();
        }
        if same_as_a {
            return a;
        }
        if same_as_b {
            return b;
        }
        if new_count == 1 && new_children[0].type_() == Self::kLeaf && Self::HasSingleHash(new_children[0].AsLeaf()) {
            return new_children[0];
        }
        let res: *mut HAMT_i32_i32_Branch = (*this).NewBranch(zone, new_bitmap, new_count);
        rt::memcpy(
            &raw mut (*res).children as *mut rt::c_void,
            &raw mut new_children as *const rt::c_void,
            (new_count as usize).wrapping_mul(size_of::<HAMT_i32_i32_Node>()),
        );
        HAMT_i32_i32_Node::new_Branch_ptr(res)
    }

    #[inline]
    pub unsafe fn maglev_MergeIntoRec_1_Lambda_ref_Zone_ptr_Node_Node_i32_Lambda_ref_const_515_040e4(
        this: *const Self,
        zone: *mut Zone,
        a: HAMT_i32_i32_Node,
        b: HAMT_i32_i32_Node,
        shift: i32,
        f: *mut HAMTTest_IntersectDeepBranchCollapsesToCanonicalLeaf_Test_TestBody_Lambda,
    ) -> HAMT_i32_i32_Node {
        if a.op_eq(b) {
            return a;
        }
        if a.IsNull() || b.IsNull() {
            return if 1 == hamt_i32_i32_merge_mode::kLeftJoin { a } else { HAMT_i32_i32_Node::new() };
        }
        if a.type_() == Self::kLeaf && b.type_() == Self::kLeaf {
            return HAMT_i32_i32_Node::new_Leaf_ptr(
                Self::maglev_MergeCollisionLists_1_Lambda_ref_Zone_ptr_Leaf_ptr_Leaf_ptr_Lambda_ref_const_465_7db9e(
                    this,
                    zone,
                    a.AsLeaf(),
                    b.AsLeaf(),
                    f,
                ),
            );
        }
        if a.type_() == Self::kLeaf {
            return HAMT_i32_i32_Node::new_Leaf_ptr(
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
        if b.type_() == Self::kLeaf {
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
        let brA: *mut HAMT_i32_i32_Branch = a.AsBranch();
        let brB: *mut HAMT_i32_i32_Branch = b.AsBranch();
        let shared_bits: u32 = (*brA).bitmap & (*brB).bitmap;
        let mut new_children: [HAMT_i32_i32_Node; 32] = {
            rt::local!(v_1, [HAMT_i32_i32_Node; 32]);
            rt::construct_array(v_1 as *mut HAMT_i32_i32_Node, 32usize, |e_2| *e_2 = HAMT_i32_i32_Node::new());
            *v_1
        };
        let mut new_bitmap: u32 = 0;
        let mut new_count: i32 = 0;
        let mut same_as_a: bool = shared_bits == (*brA).bitmap;
        let mut same_as_b: bool = shared_bits == (*brB).bitmap;
        let mut bits = shared_bits;
        while bits != 0 {
            let bit = countr_zero_u32(bits);
            let child_a = HAMT_i32_i32_Branch::get_child(brA, HAMT_i32_i32_Branch::get_index(brA, bit));
            let child_b = HAMT_i32_i32_Branch::get_child(brB, HAMT_i32_i32_Branch::get_index(brB, bit));
            let child = Self::maglev_MergeIntoRec_1_Lambda_ref_Zone_ptr_Node_Node_i32_Lambda_ref_const_515_040e4(
                this,
                zone,
                child_a,
                child_b,
                shift.wrapping_add(Self::kBits),
                f,
            );
            same_as_a &= child.op_eq(child_a);
            same_as_b &= child.op_eq(child_b);
            if !child.IsNull() {
                new_bitmap |= 1u32.wrapping_shl(bit as u32);
                *(&raw mut new_children as *mut HAMT_i32_i32_Node).offset(new_count as isize) = child;
                new_count = new_count.wrapping_add(1);
            }
            bits &= bits.wrapping_sub(1);
        }
        if new_count == 0 {
            return HAMT_i32_i32_Node::new();
        }
        if same_as_a {
            return a;
        }
        if same_as_b {
            return b;
        }
        if new_count == 1 && new_children[0].type_() == Self::kLeaf && Self::HasSingleHash(new_children[0].AsLeaf()) {
            return new_children[0];
        }
        let res: *mut HAMT_i32_i32_Branch = (*this).NewBranch(zone, new_bitmap, new_count);
        rt::memcpy(
            &raw mut (*res).children as *mut rt::c_void,
            &raw mut new_children as *const rt::c_void,
            (new_count as usize).wrapping_mul(size_of::<HAMT_i32_i32_Node>()),
        );
        HAMT_i32_i32_Node::new_Branch_ptr(res)
    }

    #[inline]
    pub unsafe fn MergeIntoRec_1_fn_ref(
        this: *const Self,
        zone: *mut Zone,
        a: HAMT_i32_i32_Node,
        b: HAMT_i32_i32_Node,
        shift: i32,
        f: Option<unsafe fn(i32, i32) -> i32>,
    ) -> HAMT_i32_i32_Node {
        if a.op_eq(b) {
            return a;
        }
        if a.IsNull() || b.IsNull() {
            return if 1 == hamt_i32_i32_merge_mode::kLeftJoin { a } else { HAMT_i32_i32_Node::new() };
        }
        if a.type_() == Self::kLeaf && b.type_() == Self::kLeaf {
            return HAMT_i32_i32_Node::new_Leaf_ptr(Self::MergeCollisionLists_1_fn_ref(
                this,
                zone,
                a.AsLeaf(),
                b.AsLeaf(),
                f,
            ));
        }
        if a.type_() == Self::kLeaf {
            return HAMT_i32_i32_Node::new_Leaf_ptr(Self::MergeIntoLeaf_1_fn_ref(
                this,
                zone,
                a.AsLeaf(),
                b.AsBranch(),
                shift,
                f,
            ));
        }
        if b.type_() == Self::kLeaf {
            return Self::MergeIntoBranch_1_fn_ref(this, zone, a.AsBranch(), b.AsLeaf(), shift, f);
        }
        // Both are Branches.
        let brA: *mut HAMT_i32_i32_Branch = a.AsBranch();
        let brB: *mut HAMT_i32_i32_Branch = b.AsBranch();
        let shared_bits: u32 = (*brA).bitmap & (*brB).bitmap;
        let mut new_children: [HAMT_i32_i32_Node; 32] = {
            rt::local!(v_1, [HAMT_i32_i32_Node; 32]);
            rt::construct_array(v_1 as *mut HAMT_i32_i32_Node, 32usize, |e_2| *e_2 = HAMT_i32_i32_Node::new());
            *v_1
        };
        let mut new_bitmap: u32 = 0;
        let mut new_count: i32 = 0;
        let mut same_as_a: bool = shared_bits == (*brA).bitmap;
        let mut same_as_b: bool = shared_bits == (*brB).bitmap;
        let mut bits = shared_bits;
        while bits != 0 {
            let bit = countr_zero_u32(bits);
            let child_a = HAMT_i32_i32_Branch::get_child(brA, HAMT_i32_i32_Branch::get_index(brA, bit));
            let child_b = HAMT_i32_i32_Branch::get_child(brB, HAMT_i32_i32_Branch::get_index(brB, bit));
            let child = Self::MergeIntoRec_1_fn_ref(this, zone, child_a, child_b, shift.wrapping_add(Self::kBits), f);
            same_as_a &= child.op_eq(child_a);
            same_as_b &= child.op_eq(child_b);
            if !child.IsNull() {
                new_bitmap |= 1u32.wrapping_shl(bit as u32);
                *(&raw mut new_children as *mut HAMT_i32_i32_Node).offset(new_count as isize) = child;
                new_count = new_count.wrapping_add(1);
            }
            bits &= bits.wrapping_sub(1);
        }
        if new_count == 0 {
            return HAMT_i32_i32_Node::new();
        }
        if same_as_a {
            return a;
        }
        if same_as_b {
            return b;
        }
        if new_count == 1 && new_children[0].type_() == Self::kLeaf && Self::HasSingleHash(new_children[0].AsLeaf()) {
            return new_children[0];
        }
        let res: *mut HAMT_i32_i32_Branch = (*this).NewBranch(zone, new_bitmap, new_count);
        rt::memcpy(
            &raw mut (*res).children as *mut rt::c_void,
            &raw mut new_children as *const rt::c_void,
            (new_count as usize).wrapping_mul(size_of::<HAMT_i32_i32_Node>()),
        );
        HAMT_i32_i32_Node::new_Branch_ptr(res)
    }

    #[inline]
    pub unsafe fn maglev_MergeIntoRec_0_Lambda_ref_Zone_ptr_Node_Node_i32_Lambda_ref_const_515_88f96(
        this: *const Self,
        zone: *mut Zone,
        a: HAMT_i32_i32_Node,
        b: HAMT_i32_i32_Node,
        shift: i32,
        f: *mut HAMTTest_MergeIntoIsLeftJoin_Test_TestBody_Lambda,
    ) -> HAMT_i32_i32_Node {
        if a.op_eq(b) {
            return a;
        }
        if a.IsNull() || b.IsNull() {
            return if 0 == hamt_i32_i32_merge_mode::kLeftJoin { a } else { HAMT_i32_i32_Node::new() };
        }
        if a.type_() == Self::kLeaf && b.type_() == Self::kLeaf {
            return HAMT_i32_i32_Node::new_Leaf_ptr(
                Self::maglev_MergeCollisionLists_0_Lambda_ref_Zone_ptr_Leaf_ptr_Leaf_ptr_Lambda_ref_const_465_4227e(
                    this,
                    zone,
                    a.AsLeaf(),
                    b.AsLeaf(),
                    f,
                ),
            );
        }
        if a.type_() == Self::kLeaf {
            return HAMT_i32_i32_Node::new_Leaf_ptr(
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
        if b.type_() == Self::kLeaf {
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
        let brA: *mut HAMT_i32_i32_Branch = a.AsBranch();
        let brB: *mut HAMT_i32_i32_Branch = b.AsBranch();
        let shared_bits: u32 = (*brA).bitmap & (*brB).bitmap;
        let mut res: *mut HAMT_i32_i32_Branch = std::ptr::null_mut::<HAMT_i32_i32_Branch>();
        let mut bits = shared_bits;
        while bits != 0 {
            'next: {
                let bit = countr_zero_u32(bits);
                let idx = HAMT_i32_i32_Branch::get_index(brA, bit);
                let old_child = HAMT_i32_i32_Branch::get_child(brA, idx);
                let child = Self::maglev_MergeIntoRec_0_Lambda_ref_Zone_ptr_Node_Node_i32_Lambda_ref_const_515_88f96(
                    this,
                    zone,
                    old_child,
                    HAMT_i32_i32_Branch::get_child(brB, HAMT_i32_i32_Branch::get_index(brB, bit)),
                    shift.wrapping_add(Self::kBits),
                    f,
                );
                if child.op_eq(old_child) {
                    break 'next;
                }
                if res.is_null() {
                    res = (*this).CloneBranch(zone, brA);
                }
                HAMT_i32_i32_Branch::set_child(res, idx, child);
            }
            bits &= bits.wrapping_sub(1);
        }
        if res.is_null() { a } else { HAMT_i32_i32_Node::new_Branch_ptr(res) }
    }

    #[inline]
    pub unsafe fn maglev_MergeIntoRec_0_Lambda_ref_Zone_ptr_Node_Node_i32_Lambda_ref_const_515_fb1a4(
        this: *const Self,
        zone: *mut Zone,
        a: HAMT_i32_i32_Node,
        b: HAMT_i32_i32_Node,
        shift: i32,
        f: *mut HAMTTest_MergeIntoWithoutChangesDoesNotAllocate_Test_TestBody_Lambda,
    ) -> HAMT_i32_i32_Node {
        if a.op_eq(b) {
            return a;
        }
        if a.IsNull() || b.IsNull() {
            return if 0 == hamt_i32_i32_merge_mode::kLeftJoin { a } else { HAMT_i32_i32_Node::new() };
        }
        if a.type_() == Self::kLeaf && b.type_() == Self::kLeaf {
            return HAMT_i32_i32_Node::new_Leaf_ptr(
                Self::maglev_MergeCollisionLists_0_Lambda_ref_Zone_ptr_Leaf_ptr_Leaf_ptr_Lambda_ref_const_465_3c03b(
                    this,
                    zone,
                    a.AsLeaf(),
                    b.AsLeaf(),
                    f,
                ),
            );
        }
        if a.type_() == Self::kLeaf {
            return HAMT_i32_i32_Node::new_Leaf_ptr(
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
        if b.type_() == Self::kLeaf {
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
        let brA: *mut HAMT_i32_i32_Branch = a.AsBranch();
        let brB: *mut HAMT_i32_i32_Branch = b.AsBranch();
        let shared_bits: u32 = (*brA).bitmap & (*brB).bitmap;
        let mut res: *mut HAMT_i32_i32_Branch = std::ptr::null_mut::<HAMT_i32_i32_Branch>();
        let mut bits = shared_bits;
        while bits != 0 {
            'next: {
                let bit = countr_zero_u32(bits);
                let idx = HAMT_i32_i32_Branch::get_index(brA, bit);
                let old_child = HAMT_i32_i32_Branch::get_child(brA, idx);
                let child = Self::maglev_MergeIntoRec_0_Lambda_ref_Zone_ptr_Node_Node_i32_Lambda_ref_const_515_fb1a4(
                    this,
                    zone,
                    old_child,
                    HAMT_i32_i32_Branch::get_child(brB, HAMT_i32_i32_Branch::get_index(brB, bit)),
                    shift.wrapping_add(Self::kBits),
                    f,
                );
                if child.op_eq(old_child) {
                    break 'next;
                }
                if res.is_null() {
                    res = (*this).CloneBranch(zone, brA);
                }
                HAMT_i32_i32_Branch::set_child(res, idx, child);
            }
            bits &= bits.wrapping_sub(1);
        }
        if res.is_null() { a } else { HAMT_i32_i32_Node::new_Branch_ptr(res) }
    }

    #[inline]
    pub unsafe fn maglev_MergeIntoRec_0_Lambda_ref_Zone_ptr_Node_Node_i32_Lambda_ref_const_515_12459(
        this: *const Self,
        zone: *mut Zone,
        a: HAMT_i32_i32_Node,
        b: HAMT_i32_i32_Node,
        shift: i32,
        f: *mut HAMTTest_MergeIntoWithoutChangesDoesNotAllocateWithCollisions_Test_TestBody_Lambda,
    ) -> HAMT_i32_i32_Node {
        if a.op_eq(b) {
            return a;
        }
        if a.IsNull() || b.IsNull() {
            return if 0 == hamt_i32_i32_merge_mode::kLeftJoin { a } else { HAMT_i32_i32_Node::new() };
        }
        if a.type_() == Self::kLeaf && b.type_() == Self::kLeaf {
            return HAMT_i32_i32_Node::new_Leaf_ptr(
                Self::maglev_MergeCollisionLists_0_Lambda_ref_Zone_ptr_Leaf_ptr_Leaf_ptr_Lambda_ref_const_465_dd63a(
                    this,
                    zone,
                    a.AsLeaf(),
                    b.AsLeaf(),
                    f,
                ),
            );
        }
        if a.type_() == Self::kLeaf {
            return HAMT_i32_i32_Node::new_Leaf_ptr(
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
        if b.type_() == Self::kLeaf {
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
        let brA: *mut HAMT_i32_i32_Branch = a.AsBranch();
        let brB: *mut HAMT_i32_i32_Branch = b.AsBranch();
        let shared_bits: u32 = (*brA).bitmap & (*brB).bitmap;
        let mut res: *mut HAMT_i32_i32_Branch = std::ptr::null_mut::<HAMT_i32_i32_Branch>();
        let mut bits = shared_bits;
        while bits != 0 {
            'next: {
                let bit = countr_zero_u32(bits);
                let idx = HAMT_i32_i32_Branch::get_index(brA, bit);
                let old_child = HAMT_i32_i32_Branch::get_child(brA, idx);
                let child = Self::maglev_MergeIntoRec_0_Lambda_ref_Zone_ptr_Node_Node_i32_Lambda_ref_const_515_12459(
                    this,
                    zone,
                    old_child,
                    HAMT_i32_i32_Branch::get_child(brB, HAMT_i32_i32_Branch::get_index(brB, bit)),
                    shift.wrapping_add(Self::kBits),
                    f,
                );
                if child.op_eq(old_child) {
                    break 'next;
                }
                if res.is_null() {
                    res = (*this).CloneBranch(zone, brA);
                }
                HAMT_i32_i32_Branch::set_child(res, idx, child);
            }
            bits &= bits.wrapping_sub(1);
        }
        if res.is_null() { a } else { HAMT_i32_i32_Node::new_Branch_ptr(res) }
    }

    #[inline]
    pub unsafe fn maglev_MergeIntoRec_0_Lambda_ref_Zone_ptr_Node_Node_i32_Lambda_ref_const_515_aa25e(
        this: *const Self,
        zone: *mut Zone,
        a: HAMT_i32_i32_Node,
        b: HAMT_i32_i32_Node,
        shift: i32,
        f: *mut HAMTTest_MergeIntoWithOneChangeIsAPathCopy_Test_TestBody_Lambda,
    ) -> HAMT_i32_i32_Node {
        if a.op_eq(b) {
            return a;
        }
        if a.IsNull() || b.IsNull() {
            return if 0 == hamt_i32_i32_merge_mode::kLeftJoin { a } else { HAMT_i32_i32_Node::new() };
        }
        if a.type_() == Self::kLeaf && b.type_() == Self::kLeaf {
            return HAMT_i32_i32_Node::new_Leaf_ptr(
                Self::maglev_MergeCollisionLists_0_Lambda_ref_Zone_ptr_Leaf_ptr_Leaf_ptr_Lambda_ref_const_465_024bf(
                    this,
                    zone,
                    a.AsLeaf(),
                    b.AsLeaf(),
                    f,
                ),
            );
        }
        if a.type_() == Self::kLeaf {
            return HAMT_i32_i32_Node::new_Leaf_ptr(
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
        if b.type_() == Self::kLeaf {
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
        let brA: *mut HAMT_i32_i32_Branch = a.AsBranch();
        let brB: *mut HAMT_i32_i32_Branch = b.AsBranch();
        let shared_bits: u32 = (*brA).bitmap & (*brB).bitmap;
        let mut res: *mut HAMT_i32_i32_Branch = std::ptr::null_mut::<HAMT_i32_i32_Branch>();
        let mut bits = shared_bits;
        while bits != 0 {
            'next: {
                let bit = countr_zero_u32(bits);
                let idx = HAMT_i32_i32_Branch::get_index(brA, bit);
                let old_child = HAMT_i32_i32_Branch::get_child(brA, idx);
                let child = Self::maglev_MergeIntoRec_0_Lambda_ref_Zone_ptr_Node_Node_i32_Lambda_ref_const_515_aa25e(
                    this,
                    zone,
                    old_child,
                    HAMT_i32_i32_Branch::get_child(brB, HAMT_i32_i32_Branch::get_index(brB, bit)),
                    shift.wrapping_add(Self::kBits),
                    f,
                );
                if child.op_eq(old_child) {
                    break 'next;
                }
                if res.is_null() {
                    res = (*this).CloneBranch(zone, brA);
                }
                HAMT_i32_i32_Branch::set_child(res, idx, child);
            }
            bits &= bits.wrapping_sub(1);
        }
        if res.is_null() { a } else { HAMT_i32_i32_Node::new_Branch_ptr(res) }
    }

    #[inline]
    pub unsafe fn MergeIntoRec_0_fn_ref(
        this: *const Self,
        zone: *mut Zone,
        a: HAMT_i32_i32_Node,
        b: HAMT_i32_i32_Node,
        shift: i32,
        f: Option<unsafe fn(i32, i32) -> i32>,
    ) -> HAMT_i32_i32_Node {
        if a.op_eq(b) {
            return a;
        }
        if a.IsNull() || b.IsNull() {
            return if 0 == hamt_i32_i32_merge_mode::kLeftJoin { a } else { HAMT_i32_i32_Node::new() };
        }
        if a.type_() == Self::kLeaf && b.type_() == Self::kLeaf {
            return HAMT_i32_i32_Node::new_Leaf_ptr(Self::MergeCollisionLists_0_fn_ref(
                this,
                zone,
                a.AsLeaf(),
                b.AsLeaf(),
                f,
            ));
        }
        if a.type_() == Self::kLeaf {
            return HAMT_i32_i32_Node::new_Leaf_ptr(Self::MergeIntoLeaf_0_fn_ref(
                this,
                zone,
                a.AsLeaf(),
                b.AsBranch(),
                shift,
                f,
            ));
        }
        if b.type_() == Self::kLeaf {
            return Self::MergeIntoBranch_0_fn_ref(this, zone, a.AsBranch(), b.AsLeaf(), shift, f);
        }
        // Both are Branches.
        let brA: *mut HAMT_i32_i32_Branch = a.AsBranch();
        let brB: *mut HAMT_i32_i32_Branch = b.AsBranch();
        let shared_bits: u32 = (*brA).bitmap & (*brB).bitmap;
        let mut res: *mut HAMT_i32_i32_Branch = std::ptr::null_mut::<HAMT_i32_i32_Branch>();
        let mut bits = shared_bits;
        while bits != 0 {
            'next: {
                let bit = countr_zero_u32(bits);
                let idx = HAMT_i32_i32_Branch::get_index(brA, bit);
                let old_child = HAMT_i32_i32_Branch::get_child(brA, idx);
                let child = Self::MergeIntoRec_0_fn_ref(
                    this,
                    zone,
                    old_child,
                    HAMT_i32_i32_Branch::get_child(brB, HAMT_i32_i32_Branch::get_index(brB, bit)),
                    shift.wrapping_add(Self::kBits),
                    f,
                );
                if child.op_eq(old_child) {
                    break 'next;
                }
                if res.is_null() {
                    res = (*this).CloneBranch(zone, brA);
                }
                HAMT_i32_i32_Branch::set_child(res, idx, child);
            }
            bits &= bits.wrapping_sub(1);
        }
        if res.is_null() { a } else { HAMT_i32_i32_Node::new_Branch_ptr(res) }
    }
}
