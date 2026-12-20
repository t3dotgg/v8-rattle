// Copyright 2026 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/maglev/hamt.h

use crate::lib::__bit::countr::countr_zero;
use crate::lib::__bit::popcount::popcount_u32;
use crate::lib::__memory::allocator::allocator;
use crate::lib::__split_buffer::__Cr___split_buffer_03b59;
use crate::lib::__utility::pair::pair;
use crate::lib::__vector::vector::__Cr_vector_a38e9;
use crate::src::base::hashing::hash;
use crate::src::base::pointer_with_payload::{PointerWithPayload_void_NodeType_1, base_kPayloadMask_10b9e};
use crate::src::maglev::maglev_ir::ValueNode;
use crate::src::maglev::maglev_range::Range;
use crate::src::maglev::maglev_range_analysis::NodeRanges_Join_Lambda;
use crate::src::zone::zone::Zone;

/// *
/// A persistent (immutable) Hash Array Mapped Trie (HAMT).
///
/// Characteristics:
/// - Persistent: Insertions return a new tree sharing structure with the
///              old one.
/// - Zone-allocated: Nodes are allocated efficiently in a specific memory zone.
/// - Structure: Uses 5-bit chunks of the hash to index into 32-way Branch nodes.
/// - Compression: Branch nodes use a bitmap to store only present children
///               (dense array).
/// - Collisions: Leaf nodes use a linked list for hash collisions.
///              Note that the collision only happens if 60 bits are the same!
///              (30 bits for 32-bit systems).
///
/// API & Complexity:
///
/// const Value* find(const Key& key) const
/// - Time:  O(log32 N)
/// - Space: O(1)
/// - Description: Returns a pointer to the value associated with the key,
/// or nullptr if the key is not present.
///
/// HAMT insert(Key key, Value value) const
/// - Time:  O(log32 N)
/// - Space: O(log32 N) (Due to path copying)
/// - Description: Returns a new tree with the key inserted.
/// - Note on existing keys: If the key already exists, the value is updated
/// in the new tree. If the new value is identical to the existing value,
/// the operation is a no-op and the existing structure is returned.
///
/// HAMT merge_into(Zone* zone, const HAMT& other, Func&& f) const
/// - Time:  O(N) (worst case; subtrees shared by pointer are skipped)
/// - Space: O(C * log32 N), where C is the number of values changed by 'f'
/// - Description: Returns a new tree where values in 'this' are updated
/// using values from 'other' via the functor 'f'. This operation only
/// affects keys present in 'this' (left join).
/// - Note on sharing: Like insert, merging is copy-on-write. Only nodes on
/// the path to a changed value are copied. If 'f' changes no value, the
/// operation is a no-op and the existing structure is returned.
///
/// HAMT intersect(Zone* zone, const HAMT& other, Func&& f) const
/// - Description: Like merge_into, but drops keys absent from either tree.
///
/// Data Structure Diagram:
///
/// Hash (size_t)
/// +-----+- ... -------+-------+-------+
/// | X X |   ...       | Lvl 1 | Lvl 0 |  <-- 5 bits per level
/// +-----+- ... -------+-------+-------+
/// |   |
/// |   +-> Last 4 bits are unused. After that we consider a hash collision.
/// v
/// [ Branch (Lvl 0, Shift 0)]
/// +---------------------------+
/// | Bitmap: 0..010010 (32bit) |  <-- Indicates which indexes exist
/// +---------------------------+
/// | Children[] (Dense Array)  |
/// | [0]: Node ----------------------> [ Leaf ]
/// | [1]: Node --+             |       +-----------------------+
/// +--------------|------------+       | Key: "A", Value: 1    |
///               |                    | Next: nullptr         |
///               v                    +-----------------------+
///              [ Branch (Lvl 1, Shift 5) ]
///              +-------------------------+
///              | Bitmap: ...             |
///              +-------------------------+
///              | ...                     |
#[repr(C)]
#[derive(Clone, Copy)]
pub struct HAMT<Key, Value> {
    pub root_: HAMT_Node<Key, Value>,
    pub _of: std::marker::PhantomData<(Key, Value)>,
}

pub type HAMT_NodeType = u8;
pub const kLeaf: HAMT_NodeType = 0;
pub const kBranch: HAMT_NodeType = 1;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HAMT_Node<Key, Value> {
    pub payload_: PointerWithPayload_void_NodeType_1,
    pub _of: std::marker::PhantomData<(Key, Value)>,
}

impl<Key: Copy, Value: Copy> HAMT_Node<Key, Value> {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            payload_: PointerWithPayload_void_NodeType_1::new_void_ptr_NodeType(
                std::ptr::null_mut::<rt::c_void>(),
                kLeaf,
            ),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn new_Leaf_ptr(leaf: *mut HAMT_Leaf<Key, Value>) -> Self {
        Self {
            payload_: PointerWithPayload_void_NodeType_1::new_void_ptr_NodeType(leaf as *mut rt::c_void, kLeaf),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn new_Branch_ptr(branch: *mut HAMT_Branch<Key, Value>) -> Self {
        Self {
            payload_: PointerWithPayload_void_NodeType_1::new_void_ptr_NodeType(branch as *mut rt::c_void, kBranch),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn op_eq(self, other: Self) -> bool { self.payload_.raw() == other.payload_.raw() }

    #[inline]
    pub unsafe fn IsNull(self) -> bool { self.payload_.raw() == 0 }

    #[inline]
    pub unsafe fn type_(self) -> HAMT_NodeType {
        self.payload_.base_GetPayload_const_6a9f3::<{ base_kPayloadMask_10b9e }>()
    }

    #[inline]
    pub unsafe fn AsLeaf(self) -> *mut HAMT_Leaf<Key, Value> {
        self.payload_.GetPointerWithKnownPayload_NodeType(kLeaf) as *mut HAMT_Leaf<Key, Value>
    }

    #[inline]
    pub unsafe fn AsBranch(self) -> *mut HAMT_Branch<Key, Value> {
        self.payload_.GetPointerWithKnownPayload_NodeType(kBranch) as *mut HAMT_Branch<Key, Value>
    }
}

/// Branch nodes contain a bitmap and array of nodes (allocated after the
/// struct). The bitmap indicates which of the kBits of the hashed key is in
/// the array of nodes. The array of nodes is dense (no holes).
#[repr(C)]
#[derive(Clone, Copy)]
pub struct HAMT_Branch<Key, Value> {
    pub bitmap: u32,
    pub children: [HAMT_Node<Key, Value>; 0],
    pub _of: std::marker::PhantomData<(Key, Value)>,
}

impl<Key: Copy, Value: Copy> HAMT_Branch<Key, Value> {
    #[inline]
    pub unsafe fn new(bitmap: u32) -> Self {
        Self { bitmap, children: rt::room::<[HAMT_Node<Key, Value>; 0]>(), _of: std::marker::PhantomData }
    }

    /// Number of nodes in this branch level.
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
    pub unsafe fn get_child_const(this: *const Self, idx: i32) -> HAMT_Node<Key, Value> {
        *(&raw const (*this).children as *const HAMT_Node<Key, Value>).offset(idx as isize)
    }

    #[inline]
    pub unsafe fn get_child(this: *mut Self, idx: i32) -> HAMT_Node<Key, Value> {
        *(&raw mut (*this).children as *mut HAMT_Node<Key, Value>).offset(idx as isize)
    }

    #[inline]
    pub unsafe fn set_child(this: *mut Self, idx: i32, node: HAMT_Node<Key, Value>) {
        *(&raw mut (*this).children as *mut HAMT_Node<Key, Value>).offset(idx as isize) = node;
    }
}

/// Leaf nodes contain a key/value pair.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct HAMT_Leaf<Key, Value> {
    pub key: Key,
    pub value: Value,
    pub hash: usize,
    /// Chaining for hash collisions.
    pub next: *mut HAMT_Leaf<Key, Value>,
}

impl<Key: Copy, Value: Copy> HAMT_Leaf<Key, Value> {
    #[inline]
    pub unsafe fn new(key: Key, value: Value, hash: usize, next: *mut Self) -> Self { Self { key, value, hash, next } }
}

impl<Key: Copy, Value: Copy> HAMT<Key, Value> {
    #[inline]
    pub unsafe fn new() -> Self { Self { root_: HAMT_Node::<Key, Value>::new(), _of: std::marker::PhantomData } }

    #[inline]
    pub unsafe fn begin(ret: *mut HAMT_Iterator_<Key, Value>, this: Self)
    where
        __Cr___split_buffer_03b59<HAMT_Iterator__StackEntry<Key, Value>>: rt::Destroy,
    {
        HAMT_Iterator_::<Key, Value>::ctor(ret, this.root_);
    }

    #[inline]
    pub unsafe fn end(ret: *mut HAMT_Iterator_<Key, Value>, this: Self)
    where
        __Cr___split_buffer_03b59<HAMT_Iterator__StackEntry<Key, Value>>: rt::Destroy,
    {
        HAMT_Iterator_::<Key, Value>::ctor(ret, HAMT_Node::<Key, Value>::new());
    }

    #[inline]
    pub unsafe fn new_Node(root: HAMT_Node<Key, Value>) -> Self { Self { root_: root, _of: std::marker::PhantomData } }

    #[inline]
    pub unsafe fn NewLeaf(
        self,
        zone: *mut Zone,
        key: Key,
        value: Value,
        hash: usize,
        next: *mut HAMT_Leaf<Key, Value>,
    ) -> *mut HAMT_Leaf<Key, Value> {
        Zone::internal_New_T_102_41a51::<HAMT_Leaf<Key, Value>>(
            zone,
            HAMT_Leaf::<Key, Value>::new(key, value, hash, next),
        )
    }

    #[inline]
    pub unsafe fn NewBranch(self, zone: *mut Zone, bitmap: u32, count: i32) -> *mut HAMT_Branch<Key, Value> {
        let total_bytes: usize = size_of::<HAMT_Branch<Key, Value>>()
            .wrapping_add((count as usize).wrapping_mul(size_of::<HAMT_Node<Key, Value>>()));
        let branch = Zone::Allocate(zone, total_bytes);
        rt::new_at(branch as *mut HAMT_Branch<Key, Value>, HAMT_Branch::<Key, Value>::new(bitmap))
    }

    #[inline]
    pub unsafe fn CloneBranch(
        self,
        zone: *mut Zone,
        old_branch: *mut HAMT_Branch<Key, Value>,
    ) -> *mut HAMT_Branch<Key, Value> {
        let new_branch = self.NewBranch(zone, (*old_branch).bitmap, HAMT_Branch::<Key, Value>::size(old_branch));
        rt::memcpy(
            &raw mut (*new_branch).children as *mut rt::c_void,
            &raw mut (*old_branch).children as *const rt::c_void,
            (HAMT_Branch::<Key, Value>::size(old_branch) as usize).wrapping_mul(size_of::<HAMT_Node<Key, Value>>()),
        );
        new_branch
    }

    #[inline]
    pub unsafe fn HasSingleHash(leaf: *const HAMT_Leaf<Key, Value>) -> bool {
        let mut c = (*leaf).next as *const HAMT_Leaf<Key, Value>;
        while !c.is_null() {
            if (*c).hash != (*leaf).hash {
                return false;
            }
            c = (*c).next;
        }
        true
    }
}

impl HAMT<*mut ValueNode, Range> {
    #[inline]
    pub unsafe fn insert_ValueNode_ptr(this: *const Self, zone: *mut Zone, key: *mut ValueNode, value: Range) -> Self {
        let hash = rt::zeroed!(hash<*mut ValueNode>).base_call_T_const_2e019(key);
        Self::new_Node(Self::InsertRec_ValueNode_ptr_ref(
            this,
            zone,
            (*this).root_,
            &raw const key,
            &raw const value,
            hash,
            0,
        ))
    }

    #[inline]
    pub unsafe fn find_ValueNode_ptr_ref(this: *const Self, key: *const *mut ValueNode) -> *const Range {
        let hash = rt::zeroed!(hash<*mut ValueNode>).base_call_T_const_2e019(*key);
        (*this).FindHelper_ValueNode_ptr_ref((*this).root_, key, hash, 0)
    }

    /// WARNING: This is not symmetrical.
    /// Merges 'other' into 'this'. If a key exists in both, 'f' is called to
    /// resolve the conflict: f(this_value, other_value).
    #[inline]
    pub unsafe fn merge_into_Lambda_ref_HAMT_ValueNode_ptr_Range_ref(
        this: *const Self,
        zone: *mut Zone,
        other: Self,
        f: *mut NodeRanges_Join_Lambda,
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
        Self::new_Node(Self::maglev_MergeIntoRec_0_Lambda_ref_Zone_ptr_Node_Node_i32_Lambda_ref_const_515_96d38(
            this,
            zone,
            (*this).root_,
            other.root_,
            0,
            f,
        ))
    }

    /// Intersects 'this' and 'other'. Only keys present in both trees are kept,
    /// with their values combined via f(this_value, other_value). Shared subtrees
    /// are reused without calling 'f', so f(v, v) must be v.
    #[inline]
    pub unsafe fn intersect_Lambda_ref_HAMT_ValueNode_ptr_Range_ref(
        this: *const Self,
        zone: *mut Zone,
        other: Self,
        f: *mut NodeRanges_Join_Lambda,
    ) -> Self {
        if (*this).root_.op_eq(other.root_) {
            return *this;
        }
        if (*this).root_.IsNull() || other.root_.IsNull() {
            return Self::new();
        }
        Self::new_Node(Self::maglev_MergeIntoRec_1_Lambda_ref_Zone_ptr_Node_Node_i32_Lambda_ref_const_515_64e7e(
            this,
            zone,
            (*this).root_,
            other.root_,
            0,
            f,
        ))
    }

    pub const maglev_kWidth_d0a23: i32 = 1 << kBits;

    pub const maglev_kMask_16ac3: i32 = Self::maglev_kWidth_d0a23 - 1;

    /// Max shift done by the last level (max tree height).
    pub const maglev_kMaxShift_4f6d1: i32 = (size_of::<usize>() * 8 - kBits as usize) as i32;

    #[inline]
    pub unsafe fn InsertInCollisionListRec_ValueNode_ptr_ref(
        this: *const Self,
        zone: *mut Zone,
        leaf: *mut HAMT_Leaf<*mut ValueNode, Range>,
        key: *const *mut ValueNode,
        value: *const Range,
        hash: usize,
    ) -> *mut HAMT_Leaf<*mut ValueNode, Range> {
        if leaf.is_null() {
            return (*this).NewLeaf(zone, *key, *value, hash, std::ptr::null_mut::<HAMT_Leaf<*mut ValueNode, Range>>());
        }
        if (*leaf).key == *key {
            if (*leaf).value.op_eq(*value) {
                return leaf;
            }
            return (*this).NewLeaf(zone, *key, *value, hash, (*leaf).next);
        }
        let new_next = Self::InsertInCollisionListRec_ValueNode_ptr_ref(this, zone, (*leaf).next, key, value, hash);
        if new_next == (*leaf).next {
            return leaf;
        }
        (*this).NewLeaf(zone, (*leaf).key, (*leaf).value, (*leaf).hash, new_next)
    }

    #[inline]
    pub unsafe fn InsertInLeaf_ValueNode_ptr_ref(
        this: *const Self,
        zone: *mut Zone,
        leaf: *mut HAMT_Leaf<*mut ValueNode, Range>,
        key: *const *mut ValueNode,
        value: *const Range,
        hash: usize,
        shift: i32,
    ) -> HAMT_Node<*mut ValueNode, Range> {
        // Same key.
        if (*leaf).key == *key {
            if (*leaf).value.op_eq(*value) {
                return HAMT_Node::<*mut ValueNode, Range>::new_Leaf_ptr(leaf);
            }
            return HAMT_Node::<*mut ValueNode, Range>::new_Leaf_ptr((*this).NewLeaf(
                zone,
                *key,
                *value,
                hash,
                (*leaf).next,
            ));
        }
        // Hash collision or max depth.
        if (*leaf).hash == hash || shift > Self::maglev_kMaxShift_4f6d1 {
            return HAMT_Node::<*mut ValueNode, Range>::new_Leaf_ptr(Self::InsertInCollisionListRec_ValueNode_ptr_ref(
                this, zone, leaf, key, value, hash,
            ));
        }
        // Partial hash match. Add a new tree level: we need to push the existing
        // leaf deeper and insert the new key.
        let old_bit = (*leaf).hash.wrapping_shr(shift as u32) as i32 & Self::maglev_kMask_16ac3;
        let new_bit = hash.wrapping_shr(shift as u32) as i32 & Self::maglev_kMask_16ac3;
        // Bits are different, so we will stop in the next level.
        // Just create the branch directly.
        if old_bit != new_bit {
            let new_leaf =
                (*this).NewLeaf(zone, *key, *value, hash, std::ptr::null_mut::<HAMT_Leaf<*mut ValueNode, Range>>());
            let bitmap: u32 = 1u32.wrapping_shl(old_bit as u32) | 1u32.wrapping_shl(new_bit as u32);
            let branch = (*this).NewBranch(zone, bitmap, 2);
            HAMT_Branch::<*mut ValueNode, Range>::set_child(
                branch,
                0,
                HAMT_Node::<*mut ValueNode, Range>::new_Leaf_ptr(if old_bit < new_bit { leaf } else { new_leaf }),
            );
            HAMT_Branch::<*mut ValueNode, Range>::set_child(
                branch,
                1,
                HAMT_Node::<*mut ValueNode, Range>::new_Leaf_ptr(if old_bit < new_bit { new_leaf } else { leaf }),
            );
            return HAMT_Node::<*mut ValueNode, Range>::new_Branch_ptr(branch);
        }
        // Bitmaps are the same. Recurse.
        let child = Self::InsertRec_ValueNode_ptr_ref(
            this,
            zone,
            HAMT_Node::<*mut ValueNode, Range>::new_Leaf_ptr(leaf),
            key,
            value,
            hash,
            shift.wrapping_add(kBits),
        );
        let branch = (*this).NewBranch(zone, 1u32.wrapping_shl(old_bit as u32), 1);
        HAMT_Branch::<*mut ValueNode, Range>::set_child(branch, 0, child);
        HAMT_Node::<*mut ValueNode, Range>::new_Branch_ptr(branch)
    }

    #[inline]
    pub unsafe fn InsertRec_ValueNode_ptr_ref(
        this: *const Self,
        zone: *mut Zone,
        node: HAMT_Node<*mut ValueNode, Range>,
        key: *const *mut ValueNode,
        value: *const Range,
        hash: usize,
        shift: i32,
    ) -> HAMT_Node<*mut ValueNode, Range> {
        if node.IsNull() {
            return HAMT_Node::<*mut ValueNode, Range>::new_Leaf_ptr((*this).NewLeaf(
                zone,
                *key,
                *value,
                hash,
                std::ptr::null_mut::<HAMT_Leaf<*mut ValueNode, Range>>(),
            ));
        }
        if node.type_() == kLeaf {
            return Self::InsertInLeaf_ValueNode_ptr_ref(this, zone, node.AsLeaf(), key, value, hash, shift);
        }
        // Branch case.
        let branch = node.AsBranch();
        let bit = hash.wrapping_shr(shift as u32) as i32 & Self::maglev_kMask_16ac3;
        let idx = HAMT_Branch::<*mut ValueNode, Range>::get_index(branch, bit);
        if HAMT_Branch::<*mut ValueNode, Range>::has_child_in_bit(branch, bit) {
            // Child already exits at this bit.
            let existing_child = HAMT_Branch::<*mut ValueNode, Range>::get_child(branch, idx);
            let new_child = Self::InsertRec_ValueNode_ptr_ref(
                this,
                zone,
                existing_child,
                key,
                value,
                hash,
                shift.wrapping_add(kBits),
            );
            // No change.
            if existing_child.op_eq(new_child) {
                return HAMT_Node::<*mut ValueNode, Range>::new_Branch_ptr(branch);
            }
            let copy = (*this).CloneBranch(zone, branch);
            HAMT_Branch::<*mut ValueNode, Range>::set_child(copy, idx, new_child);
            return HAMT_Node::<*mut ValueNode, Range>::new_Branch_ptr(copy);
        }
        // New bit. Add a new leaf and insert into a new copy of a branch node.
        let new_child = HAMT_Node::<*mut ValueNode, Range>::new_Leaf_ptr((*this).NewLeaf(
            zone,
            *key,
            *value,
            hash,
            std::ptr::null_mut::<HAMT_Leaf<*mut ValueNode, Range>>(),
        ));
        let new_map = (*branch).bitmap | 1u32.wrapping_shl(bit as u32);
        let old_count = HAMT_Branch::<*mut ValueNode, Range>::size(branch);
        let copy = (*this).NewBranch(zone, new_map, old_count.wrapping_add(1));
        let src = &raw mut (*branch).children as *mut HAMT_Node<*mut ValueNode, Range>;
        let dst = &raw mut (*copy).children as *mut HAMT_Node<*mut ValueNode, Range>;
        // Memcpy split around idx.
        if idx > 0 {
            rt::memcpy(
                dst as *mut rt::c_void,
                src as *const rt::c_void,
                (idx as usize).wrapping_mul(size_of::<HAMT_Node<*mut ValueNode, Range>>()),
            );
        }
        *dst.offset(idx as isize) = new_child;
        if idx < old_count {
            rt::memcpy(
                dst.offset(idx as isize).add(1) as *mut rt::c_void,
                src.offset(idx as isize) as *const rt::c_void,
                (old_count.wrapping_sub(idx) as usize).wrapping_mul(size_of::<HAMT_Node<*mut ValueNode, Range>>()),
            );
        }
        HAMT_Node::<*mut ValueNode, Range>::new_Branch_ptr(copy)
    }

    #[inline]
    pub unsafe fn FindHelper_ValueNode_ptr_ref(
        self,
        mut node: HAMT_Node<*mut ValueNode, Range>,
        key: *const *mut ValueNode,
        hash: usize,
        mut shift: i32,
    ) -> *const Range {
        while !node.IsNull() {
            if node.type_() == kLeaf {
                return self.FindInCollisionList_ValueNode_ptr(node.AsLeaf(), *key);
            }
            let branch = node.AsBranch() as *const HAMT_Branch<*mut ValueNode, Range>;
            let bit = hash.wrapping_shr(shift as u32) as i32 & Self::maglev_kMask_16ac3;
            if !HAMT_Branch::<*mut ValueNode, Range>::has_child_in_bit(branch, bit) {
                return std::ptr::null::<Range>();
            }
            let idx = HAMT_Branch::<*mut ValueNode, Range>::get_index(branch, bit);
            node = HAMT_Branch::<*mut ValueNode, Range>::get_child_const(branch, idx);
            shift = shift.wrapping_add(kBits);
        }
        std::ptr::null::<Range>()
    }

    #[inline]
    pub unsafe fn FindInCollisionList_ValueNode_ptr(
        self,
        list: *mut HAMT_Leaf<*mut ValueNode, Range>,
        key: *mut ValueNode,
    ) -> *mut Range {
        let mut cur = list;
        while !cur.is_null() {
            if (*cur).key == key {
                return &raw mut (*cur).value;
            }
            cur = (*cur).next;
        }
        std::ptr::null_mut::<Range>()
    }

    #[inline]
    pub unsafe fn maglev_MergeIntoBranch_1_Lambda_ref_Zone_ptr_Branch_ptr_Leaf_ptr_i32_Lambda_ref_con_fa4e8(
        this: *const Self,
        zone: *mut Zone,
        branch: *mut HAMT_Branch<*mut ValueNode, Range>,
        leaf: *mut HAMT_Leaf<*mut ValueNode, Range>,
        shift: i32,
        f: *mut NodeRanges_Join_Lambda,
    ) -> HAMT_Node<*mut ValueNode, Range> {
        let bit = (*leaf).hash.wrapping_shr(shift as u32) as i32 & Self::maglev_kMask_16ac3;
        if !HAMT_Branch::<*mut ValueNode, Range>::has_child_in_bit(branch, bit) {
            return if 1 == hamt_merge_mode::kLeftJoin {
                HAMT_Node::<*mut ValueNode, Range>::new_Branch_ptr(branch)
            } else {
                HAMT_Node::<*mut ValueNode, Range>::new()
            };
        }
        let idx = HAMT_Branch::<*mut ValueNode, Range>::get_index(branch, bit);
        let merged = Self::maglev_MergeIntoRec_1_Lambda_ref_Zone_ptr_Node_Node_i32_Lambda_ref_const_515_64e7e(
            this,
            zone,
            HAMT_Branch::<*mut ValueNode, Range>::get_child(branch, idx),
            HAMT_Node::<*mut ValueNode, Range>::new_Leaf_ptr(leaf),
            shift.wrapping_add(kBits),
            f,
        );
        merged
    }

    #[inline]
    pub unsafe fn maglev_MergeIntoBranch_0_Lambda_ref_Zone_ptr_Branch_ptr_Leaf_ptr_i32_Lambda_ref_con_e9b37(
        this: *const Self,
        zone: *mut Zone,
        branch: *mut HAMT_Branch<*mut ValueNode, Range>,
        leaf: *mut HAMT_Leaf<*mut ValueNode, Range>,
        shift: i32,
        f: *mut NodeRanges_Join_Lambda,
    ) -> HAMT_Node<*mut ValueNode, Range> {
        let bit = (*leaf).hash.wrapping_shr(shift as u32) as i32 & Self::maglev_kMask_16ac3;
        if !HAMT_Branch::<*mut ValueNode, Range>::has_child_in_bit(branch, bit) {
            return if 0 == hamt_merge_mode::kLeftJoin {
                HAMT_Node::<*mut ValueNode, Range>::new_Branch_ptr(branch)
            } else {
                HAMT_Node::<*mut ValueNode, Range>::new()
            };
        }
        let idx = HAMT_Branch::<*mut ValueNode, Range>::get_index(branch, bit);
        let merged = Self::maglev_MergeIntoRec_0_Lambda_ref_Zone_ptr_Node_Node_i32_Lambda_ref_const_515_96d38(
            this,
            zone,
            HAMT_Branch::<*mut ValueNode, Range>::get_child(branch, idx),
            HAMT_Node::<*mut ValueNode, Range>::new_Leaf_ptr(leaf),
            shift.wrapping_add(kBits),
            f,
        );
        if HAMT_Branch::<*mut ValueNode, Range>::get_child(branch, idx).op_eq(merged) {
            return HAMT_Node::<*mut ValueNode, Range>::new_Branch_ptr(branch);
        }
        let new_branch = (*this).CloneBranch(zone, branch);
        HAMT_Branch::<*mut ValueNode, Range>::set_child(new_branch, idx, merged);
        HAMT_Node::<*mut ValueNode, Range>::new_Branch_ptr(new_branch)
    }

    #[inline]
    pub unsafe fn maglev_MergeIntoRec_1_Lambda_ref_Zone_ptr_Node_Node_i32_Lambda_ref_const_515_64e7e(
        this: *const Self,
        zone: *mut Zone,
        a: HAMT_Node<*mut ValueNode, Range>,
        b: HAMT_Node<*mut ValueNode, Range>,
        shift: i32,
        f: *mut NodeRanges_Join_Lambda,
    ) -> HAMT_Node<*mut ValueNode, Range> {
        if a.op_eq(b) {
            // Always return the left side!
            return a;
        }
        if a.IsNull() || b.IsNull() {
            return if 1 == hamt_merge_mode::kLeftJoin { a } else { HAMT_Node::<*mut ValueNode, Range>::new() };
        }
        if a.type_() == kLeaf && b.type_() == kLeaf {
            return HAMT_Node::<*mut ValueNode, Range>::new_Leaf_ptr(Self::MergeCollisionLists_Lambda_ref::<1>(
                this,
                zone,
                a.AsLeaf(),
                b.AsLeaf(),
                f,
            ));
        }
        if a.type_() == kLeaf {
            return HAMT_Node::<*mut ValueNode, Range>::new_Leaf_ptr(Self::MergeIntoLeaf_Lambda_ref::<1>(
                this,
                zone,
                a.AsLeaf(),
                b.AsBranch(),
                shift,
                f,
            ));
        }
        if b.type_() == kLeaf {
            return Self::maglev_MergeIntoBranch_1_Lambda_ref_Zone_ptr_Branch_ptr_Leaf_ptr_i32_Lambda_ref_con_fa4e8(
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
            rt::local!(new_children, [HAMT_Node<*mut ValueNode, Range>; Self::maglev_kWidth_d0a23 as usize]);
            rt::construct_array(new_children as *mut HAMT_Node<*mut ValueNode, Range>, rt::len(new_children), |e_1| {
                *e_1 = HAMT_Node::<*mut ValueNode, Range>::new()
            });
            let mut new_bitmap: u32 = 0;
            let mut new_count: i32 = 0;
            let mut same_as_a = shared_bits == (*brA).bitmap;
            let mut same_as_b = shared_bits == (*brB).bitmap;
            let mut bits = shared_bits;
            while bits != 0 {
                let bit = countr_zero(bits);
                let child_a = HAMT_Branch::<*mut ValueNode, Range>::get_child(
                    brA,
                    HAMT_Branch::<*mut ValueNode, Range>::get_index(brA, bit),
                );
                let child_b = HAMT_Branch::<*mut ValueNode, Range>::get_child(
                    brB,
                    HAMT_Branch::<*mut ValueNode, Range>::get_index(brB, bit),
                );
                let child = Self::maglev_MergeIntoRec_1_Lambda_ref_Zone_ptr_Node_Node_i32_Lambda_ref_const_515_64e7e(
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
                    *(new_children as *mut HAMT_Node<*mut ValueNode, Range>).offset(new_count as isize) = child;
                    new_count = new_count.wrapping_add(1);
                }
                bits &= bits.wrapping_sub(1);
            }
            if new_count == 0 {
                return HAMT_Node::<*mut ValueNode, Range>::new();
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
                (new_count as usize).wrapping_mul(size_of::<HAMT_Node<*mut ValueNode, Range>>()),
            );
            HAMT_Node::<*mut ValueNode, Range>::new_Branch_ptr(res)
        }
    }

    #[inline]
    pub unsafe fn maglev_MergeIntoRec_0_Lambda_ref_Zone_ptr_Node_Node_i32_Lambda_ref_const_515_96d38(
        this: *const Self,
        zone: *mut Zone,
        a: HAMT_Node<*mut ValueNode, Range>,
        b: HAMT_Node<*mut ValueNode, Range>,
        shift: i32,
        f: *mut NodeRanges_Join_Lambda,
    ) -> HAMT_Node<*mut ValueNode, Range> {
        if a.op_eq(b) {
            // Always return the left side!
            return a;
        }
        if a.IsNull() || b.IsNull() {
            return if 0 == hamt_merge_mode::kLeftJoin { a } else { HAMT_Node::<*mut ValueNode, Range>::new() };
        }
        if a.type_() == kLeaf && b.type_() == kLeaf {
            return HAMT_Node::<*mut ValueNode, Range>::new_Leaf_ptr(Self::MergeCollisionLists_Lambda_ref::<0>(
                this,
                zone,
                a.AsLeaf(),
                b.AsLeaf(),
                f,
            ));
        }
        if a.type_() == kLeaf {
            return HAMT_Node::<*mut ValueNode, Range>::new_Leaf_ptr(Self::MergeIntoLeaf_Lambda_ref::<0>(
                this,
                zone,
                a.AsLeaf(),
                b.AsBranch(),
                shift,
                f,
            ));
        }
        if b.type_() == kLeaf {
            return Self::maglev_MergeIntoBranch_0_Lambda_ref_Zone_ptr_Branch_ptr_Leaf_ptr_i32_Lambda_ref_con_e9b37(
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
        let mut res: *mut HAMT_Branch<*mut ValueNode, Range> =
            std::ptr::null_mut::<HAMT_Branch<*mut ValueNode, Range>>();
        let mut bits = shared_bits;
        while bits != 0 {
            'next: {
                let bit = countr_zero(bits);
                let idx = HAMT_Branch::<*mut ValueNode, Range>::get_index(brA, bit);
                let old_child = HAMT_Branch::<*mut ValueNode, Range>::get_child(brA, idx);
                let child = Self::maglev_MergeIntoRec_0_Lambda_ref_Zone_ptr_Node_Node_i32_Lambda_ref_const_515_96d38(
                    this,
                    zone,
                    old_child,
                    HAMT_Branch::<*mut ValueNode, Range>::get_child(
                        brB,
                        HAMT_Branch::<*mut ValueNode, Range>::get_index(brB, bit),
                    ),
                    shift.wrapping_add(kBits),
                    f,
                );
                if child.op_eq(old_child) {
                    break 'next;
                }
                if res.is_null() {
                    res = (*this).CloneBranch(zone, brA);
                }
                HAMT_Branch::<*mut ValueNode, Range>::set_child(res, idx, child);
            }
            bits &= bits.wrapping_sub(1);
        }
        if res.is_null() { a } else { HAMT_Node::<*mut ValueNode, Range>::new_Branch_ptr(res) }
    }
}

/// *
/// Iterator for traversing all entries in the HAMT.
///
/// Iteration Strategy:
/// This iterator implements a non-recursive Depth-First Search (DFS)
/// traversal.
/// - It maintains a `stack_` of `Branch` nodes representing the path from the
/// root down to the current level.
/// - Each stack entry tracks the current index being visited within that
/// branch's dense child array.
/// - Hash Collisions: When a Leaf is encountered, `current_` iterates through
/// the linked list of collisions (if any) before the iterator backtracks
/// to the parent branch to find the next sibling.
///
/// Ordering Note:
/// Iteration order is determined by the hash layout (implementation detail),
/// NOT by insertion order or key sorting. It should be considered
/// unpredictable.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct HAMT_Iterator_<Key, Value> {
    pub current_: *const HAMT_Leaf<Key, Value>,
    pub stack_:
        __Cr_vector_a38e9<HAMT_Iterator__StackEntry<Key, Value>, allocator<HAMT_Iterator__StackEntry<Key, Value>>>,
}

impl<Key: Copy, Value: Copy> rt::Destroy for HAMT_Iterator_<Key, Value> {
    #[inline(always)]
    unsafe fn destroy(this: *mut HAMT_Iterator_<Key, Value>) { HAMT_Iterator_::<Key, Value>::dtor(this) }
}

impl<Key: Copy, Value: Copy> HAMT_Iterator_<Key, Value> {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        __Cr_vector_a38e9::<HAMT_Iterator__StackEntry<Key, Value>, allocator<HAMT_Iterator__StackEntry<Key, Value>>>::__Cr_dtor_6810b(&raw mut (*this).stack_);
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, root: HAMT_Node<Key, Value>)
    where
        __Cr___split_buffer_03b59<HAMT_Iterator__StackEntry<Key, Value>>: rt::Destroy,
    {
        (*this).current_ = std::ptr::null::<HAMT_Leaf<Key, Value>>();
        (*this).stack_ = __Cr_vector_a38e9::<
            HAMT_Iterator__StackEntry<Key, Value>,
            allocator<HAMT_Iterator__StackEntry<Key, Value>>,
        >::new();
        Self::Push(this, root);
    }

    #[inline]
    pub unsafe fn op_eq(this: *const Self, other: *const Self) -> bool { (*this).current_ == (*other).current_ }

    #[inline]
    pub unsafe fn op_ne(this: *const Self, other: *const Self) -> bool { !Self::op_eq(this, other) }

    #[inline]
    pub unsafe fn op_inc(this: *mut Self)
    where
        __Cr___split_buffer_03b59<HAMT_Iterator__StackEntry<Key, Value>>: rt::Destroy,
    {
        if (*this).current_.is_null() {
            return;
        }
        // Move to next collision in chain.
        if !(*(*this).current_).next.is_null() {
            (*this).current_ = (*(*this).current_).next;
            return;
        }
        // Backtrack up the tree.
        while !__Cr_vector_a38e9::<
            HAMT_Iterator__StackEntry<Key, Value>,
            allocator<HAMT_Iterator__StackEntry<Key, Value>>,
        >::empty(&raw const (*this).stack_)
        {
            let entry = __Cr_vector_a38e9::<
                HAMT_Iterator__StackEntry<Key, Value>,
                allocator<HAMT_Iterator__StackEntry<Key, Value>>,
            >::back(&raw mut (*this).stack_);
            (*entry).idx = (*entry).idx.wrapping_add(1);
            if (*entry).idx < HAMT_Branch::<Key, Value>::size((*entry).node) {
                // Found a sibling, descend.
                Self::Push(this, HAMT_Branch::<Key, Value>::get_child((*entry).node, (*entry).idx));
                return;
            }
            __Cr_vector_a38e9::<HAMT_Iterator__StackEntry<Key, Value>, allocator<HAMT_Iterator__StackEntry<Key, Value>>>::__Cr_pop_back_a6347(&raw mut (*this).stack_);
        }
        // Done.
        (*this).current_ = std::ptr::null::<HAMT_Leaf<Key, Value>>();
    }

    #[inline]
    pub unsafe fn op_deref(this: *const Self) -> pair<Key, Value> {
        pair::<Key, Value>::__Cr_new_T_T_141_d5787((*(*this).current_).key, (*(*this).current_).value)
    }

    #[inline]
    pub unsafe fn Push(this: *mut Self, mut node: HAMT_Node<Key, Value>)
    where
        __Cr___split_buffer_03b59<HAMT_Iterator__StackEntry<Key, Value>>: rt::Destroy,
    {
        while !node.IsNull() {
            if node.type_() == kLeaf {
                (*this).current_ = node.AsLeaf();
                return;
            }
            let branch = node.AsBranch();
            __Cr_vector_a38e9::<HAMT_Iterator__StackEntry<Key, Value>, allocator<HAMT_Iterator__StackEntry<Key, Value>>>::__Cr_push_back_T_780bf(&raw mut (*this).stack_, HAMT_Iterator__StackEntry::<Key, Value> { node: branch, idx: 0, _of: std::marker::PhantomData });
            node = HAMT_Branch::<Key, Value>::get_child(branch, 0);
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HAMT_Iterator__StackEntry<Key, Value> {
    pub node: *mut HAMT_Branch<Key, Value>,
    /// Current child index in the dense array.
    pub idx: i32,
    pub _of: std::marker::PhantomData<(Key, Value)>,
}

/// Each level uses 5 bits from the hash.
pub const kBits: i32 = 5;

pub type HAMT_MergeMode = i32;
pub mod hamt_merge_mode {
    pub const kLeftJoin: i32 = 0;
    pub const kIntersect: i32 = 1;
}

impl HAMT<i32, i32> {
    /// Merges list2 into list1, i.e. keys that are only in list2 are dropped.
    /// A leaf is only reallocated if its value, or the value of a leaf behind it
    /// in the chain, actually changes.
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn MergeCollisionLists<const kMode: i32>(
        this: *const Self,
        zone: *mut Zone,
        list1: *mut HAMT_Leaf<i32, i32>,
        list2: *mut HAMT_Leaf<i32, i32>,
        f: Option<unsafe fn(i32, i32) -> i32>,
    ) -> *mut HAMT_Leaf<i32, i32> {
        if list1.is_null() {
            return std::ptr::null_mut::<HAMT_Leaf<i32, i32>>();
        }
        let new_next = Self::MergeCollisionLists::<kMode>(this, zone, (*list1).next, list2, f);
        let value = (*this).FindInCollisionList(list2, (*list1).key);
        if kMode == hamt_merge_mode::kIntersect && value.is_null() {
            return new_next;
        }
        let merged: i32 = if !value.is_null() { rt::known(f)((*list1).value, *value) } else { (*list1).value };
        if new_next == (*list1).next && merged == (*list1).value {
            return list1;
        }
        (*this).NewLeaf(zone, (*list1).key, merged, (*list1).hash, new_next)
    }

    /// Merges the entries of branch into the collision chain list. Leaves are
    /// reused unless their value changes.
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn MergeIntoLeaf<const kMode: i32>(
        this: *const Self,
        zone: *mut Zone,
        list: *mut HAMT_Leaf<i32, i32>,
        branch: *mut HAMT_Branch<i32, i32>,
        shift: i32,
        f: Option<unsafe fn(i32, i32) -> i32>,
    ) -> *mut HAMT_Leaf<i32, i32> {
        if list.is_null() {
            return std::ptr::null_mut::<HAMT_Leaf<i32, i32>>();
        }
        let new_next = Self::MergeIntoLeaf::<kMode>(this, zone, (*list).next, branch, shift, f);
        let value = (*this).FindHelper(
            HAMT_Node::<i32, i32>::new_Branch_ptr(branch),
            &raw const (*list).key,
            (*list).hash,
            shift,
        );
        if kMode == hamt_merge_mode::kIntersect && value.is_null() {
            return new_next;
        }
        let merged: i32 = if !value.is_null() { rt::known(f)((*list).value, *value) } else { (*list).value };
        if new_next == (*list).next && merged == (*list).value {
            return list;
        }
        (*this).NewLeaf(zone, (*list).key, merged, (*list).hash, new_next)
    }
}

impl HAMT<*mut ValueNode, Range> {
    #[inline]
    pub unsafe fn MergeCollisionLists_Lambda_ref<const kMode: i32>(
        this: *const Self,
        zone: *mut Zone,
        list1: *mut HAMT_Leaf<*mut ValueNode, Range>,
        list2: *mut HAMT_Leaf<*mut ValueNode, Range>,
        f: *mut NodeRanges_Join_Lambda,
    ) -> *mut HAMT_Leaf<*mut ValueNode, Range> {
        if list1.is_null() {
            return std::ptr::null_mut::<HAMT_Leaf<*mut ValueNode, Range>>();
        }
        let new_next = Self::MergeCollisionLists_Lambda_ref::<kMode>(this, zone, (*list1).next, list2, f);
        let value = (*this).FindInCollisionList_ValueNode_ptr(list2, (*list1).key);
        if kMode == hamt_merge_mode::kIntersect && value.is_null() {
            return new_next;
        }
        let merged: Range =
            if !value.is_null() { NodeRanges_Join_Lambda::call(f, (*list1).value, *value) } else { (*list1).value };
        if new_next == (*list1).next && merged.op_eq((*list1).value) {
            return list1;
        }
        (*this).NewLeaf(zone, (*list1).key, merged, (*list1).hash, new_next)
    }

    #[inline]
    pub unsafe fn MergeIntoLeaf_Lambda_ref<const kMode: i32>(
        this: *const Self,
        zone: *mut Zone,
        list: *mut HAMT_Leaf<*mut ValueNode, Range>,
        branch: *mut HAMT_Branch<*mut ValueNode, Range>,
        shift: i32,
        f: *mut NodeRanges_Join_Lambda,
    ) -> *mut HAMT_Leaf<*mut ValueNode, Range> {
        if list.is_null() {
            return std::ptr::null_mut::<HAMT_Leaf<*mut ValueNode, Range>>();
        }
        let new_next = Self::MergeIntoLeaf_Lambda_ref::<kMode>(this, zone, (*list).next, branch, shift, f);
        let value = (*this).FindHelper_ValueNode_ptr_ref(
            HAMT_Node::<*mut ValueNode, Range>::new_Branch_ptr(branch),
            &raw const (*list).key,
            (*list).hash,
            shift,
        );
        if kMode == hamt_merge_mode::kIntersect && value.is_null() {
            return new_next;
        }
        let merged: Range =
            if !value.is_null() { NodeRanges_Join_Lambda::call(f, (*list).value, *value) } else { (*list).value };
        if new_next == (*list).next && merged.op_eq((*list).value) {
            return list;
        }
        (*this).NewLeaf(zone, (*list).key, merged, (*list).hash, new_next)
    }
}
