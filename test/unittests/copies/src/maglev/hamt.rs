// Copyright 2026 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/maglev/hamt.h

use crate::lib::bit::countr_zero;
use crate::lib::vector::VectorStackEntry;
use crate::src::base::hashing::hash;
use crate::src::maglev::hamt::{
    HAMT, HAMTBranch, HAMTIterator, HAMTLeaf, HAMTNode, HAMTNodeType, HAMT_BITS, IteratorStackEntry, MergeMode,
};
use crate::src::zone::zone::Zone;

impl HAMTNode<i32, i32> {
    #[inline]
    pub unsafe fn type_(self) -> HAMTNodeType { self.payload.get_payload() }
}

impl HAMTIterator<i32, i32> {
    #[inline]
    pub unsafe fn push(this: *mut Self, mut node: HAMTNode<i32, i32>) {
        while !node.is_null() {
            if matches!(node.type_(), HAMTNodeType::Leaf) {
                (*this).current = node.as_leaf();
                return;
            }
            let branch = node.as_branch();
            VectorStackEntry::push_back_move(
                &raw mut (*this).stack,
                IteratorStackEntry::<i32, i32> { node: branch, idx: 0, _of: std::marker::PhantomData },
            );
            node = HAMTBranch::<i32, i32>::get_child_mut(branch, 0);
        }
    }
}

impl HAMTNodeType {
    // The one with this number. There has to be one.
    #[inline(always)]
    pub const fn from_raw_i32(number: u8) -> Self {
        if number > Self::Branch as u8 {
            rt::no_enumerator();
        }
        unsafe { std::mem::transmute(number) }
    }
}

impl HAMT<i32, i32> {
    #[inline]
    pub unsafe fn insert(this: *const Self, zone: *mut Zone, key: i32, value: i32) -> Self {
        let hash = rt::zeroed!(hash<i32>).call_i32(key);
        Self::with_root(Self::insert_rec(this, zone, (*this).root, &raw const key, &raw const value, hash, 0))
    }

    #[inline]
    pub unsafe fn find(this: *const Self, key: *const i32) -> *const i32 {
        let hash = rt::zeroed!(hash<i32>).call_i32(*key);
        (*this).find_helper((*this).root, key, hash, 0)
    }

    /// WARNING: This is not symmetrical.
    /// Merges 'other' into 'this'. If a key exists in both, 'f' is called to
    /// resolve the conflict: f(this_value, other_value).
    #[inline]
    pub unsafe fn merge_into_fn(
        this: *const Self,
        zone: *mut Zone,
        other: Self,
        f: Option<unsafe fn(i32, i32) -> i32>,
    ) -> Self {
        if (*this).root.eq(other.root) {
            return *this;
        }
        if (*this).root.is_null() {
            return *this;
        }
        if other.root.is_null() {
            return *this;
        }
        Self::with_root(Self::merge_into_rec_fn_left_join(this, zone, (*this).root, other.root, 0, f))
    }

    /// Intersects 'this' and 'other'. Only keys present in both trees are kept,
    /// with their values combined via f(this_value, other_value). Shared subtrees
    /// are reused without calling 'f', so f(v, v) must be v.
    #[inline]
    pub unsafe fn intersect_fn(
        this: *const Self,
        zone: *mut Zone,
        other: Self,
        f: Option<unsafe fn(i32, i32) -> i32>,
    ) -> Self {
        if (*this).root.eq(other.root) {
            return *this;
        }
        if (*this).root.is_null() || other.root.is_null() {
            return Self::new();
        }
        Self::with_root(Self::merge_into_rec_fn_intersect(this, zone, (*this).root, other.root, 0, f))
    }

    pub const WIDTH: i32 = 1 << HAMT_BITS;

    pub const MASK: i32 = Self::WIDTH - 1;

    /// Max shift done by the last level (max tree height).
    pub const MAX_SHIFT: i32 = (size_of::<usize>() as i32).wrapping_mul(8).wrapping_sub(HAMT_BITS);

    #[inline]
    pub unsafe fn insert_in_collision_list_rec(
        this: *const Self,
        zone: *mut Zone,
        leaf: *mut HAMTLeaf<i32, i32>,
        key: *const i32,
        value: *const i32,
        hash: usize,
    ) -> *mut HAMTLeaf<i32, i32> {
        if leaf.is_null() {
            return (*this).new_leaf(zone, *key, *value, hash, std::ptr::null_mut::<HAMTLeaf<i32, i32>>());
        }
        if (*leaf).key == *key {
            if (*leaf).value == *value {
                return leaf;
            }
            return (*this).new_leaf(zone, *key, *value, hash, (*leaf).next);
        }
        let new_next = Self::insert_in_collision_list_rec(this, zone, (*leaf).next, key, value, hash);
        if new_next == (*leaf).next {
            return leaf;
        }
        (*this).new_leaf(zone, (*leaf).key, (*leaf).value, (*leaf).hash, new_next)
    }

    #[inline]
    pub unsafe fn insert_in_leaf(
        this: *const Self,
        zone: *mut Zone,
        leaf: *mut HAMTLeaf<i32, i32>,
        key: *const i32,
        value: *const i32,
        hash: usize,
        shift: i32,
    ) -> HAMTNode<i32, i32> {
        // Same key.
        if (*leaf).key == *key {
            if (*leaf).value == *value {
                return HAMTNode::with_leaf(leaf);
            }
            return HAMTNode::with_leaf((*this).new_leaf(zone, *key, *value, hash, (*leaf).next));
        }
        // Hash collision or max depth.
        if (*leaf).hash == hash || shift > Self::MAX_SHIFT {
            return HAMTNode::with_leaf(Self::insert_in_collision_list_rec(this, zone, leaf, key, value, hash));
        }
        // Partial hash match. Add a new tree level: we need to push the existing
        // leaf deeper and insert the new key.
        let old_bit = (*leaf).hash.wrapping_shr(shift as u32) as i32 & Self::MASK;
        let new_bit = hash.wrapping_shr(shift as u32) as i32 & Self::MASK;
        // Bits are different, so we will stop in the next level.
        // Just create the branch directly.
        if old_bit != new_bit {
            let new_leaf = (*this).new_leaf(zone, *key, *value, hash, std::ptr::null_mut::<HAMTLeaf<i32, i32>>());
            let bitmap: u32 = (1 << old_bit) | (1 << new_bit);
            let branch = (*this).new_branch(zone, bitmap, 2);
            HAMTBranch::<i32, i32>::set_child(
                branch,
                0,
                HAMTNode::<i32, i32>::with_leaf(if old_bit < new_bit { leaf } else { new_leaf }),
            );
            HAMTBranch::<i32, i32>::set_child(
                branch,
                1,
                HAMTNode::<i32, i32>::with_leaf(if old_bit < new_bit { new_leaf } else { leaf }),
            );
            return HAMTNode::with_branch(branch);
        }
        // Bitmaps are the same. Recurse.
        let child =
            Self::insert_rec(this, zone, HAMTNode::<i32, i32>::with_leaf(leaf), key, value, hash, shift + HAMT_BITS);
        let branch = (*this).new_branch(zone, 1 << old_bit, 1);
        HAMTBranch::<i32, i32>::set_child(branch, 0, child);
        HAMTNode::with_branch(branch)
    }

    #[inline]
    pub unsafe fn insert_rec(
        this: *const Self,
        zone: *mut Zone,
        node: HAMTNode<i32, i32>,
        key: *const i32,
        value: *const i32,
        hash: usize,
        shift: i32,
    ) -> HAMTNode<i32, i32> {
        if node.is_null() {
            return HAMTNode::with_leaf((*this).new_leaf(
                zone,
                *key,
                *value,
                hash,
                std::ptr::null_mut::<HAMTLeaf<i32, i32>>(),
            ));
        }
        if matches!(node.type_(), HAMTNodeType::Leaf) {
            return Self::insert_in_leaf(this, zone, node.as_leaf(), key, value, hash, shift);
        }
        // Branch case.
        let branch = node.as_branch();
        let bit = hash.wrapping_shr(shift as u32) as i32 & Self::MASK;
        let idx = HAMTBranch::<i32, i32>::get_index(branch, bit);
        if HAMTBranch::<i32, i32>::has_child_in_bit(branch, bit) {
            // Child already exits at this bit.
            let existing_child = HAMTBranch::<i32, i32>::get_child_mut(branch, idx);
            let new_child =
                Self::insert_rec(this, zone, existing_child, key, value, hash, shift.wrapping_add(HAMT_BITS));
            // No change.
            if existing_child.eq(new_child) {
                return HAMTNode::with_branch(branch);
            }
            let copy = (*this).clone_branch(zone, branch);
            HAMTBranch::<i32, i32>::set_child(copy, idx, new_child);
            return HAMTNode::with_branch(copy);
        }
        // New bit. Add a new leaf and insert into a new copy of a branch node.
        let new_child = HAMTNode::<i32, i32>::with_leaf((*this).new_leaf(
            zone,
            *key,
            *value,
            hash,
            std::ptr::null_mut::<HAMTLeaf<i32, i32>>(),
        ));
        let new_map = (*branch).bitmap | (1 << bit);
        let old_count = HAMTBranch::<i32, i32>::size(branch);
        let copy = (*this).new_branch(zone, new_map, old_count.wrapping_add(1));
        let src = &raw mut (*branch).children as *mut HAMTNode<i32, i32>;
        let dst = &raw mut (*copy).children as *mut HAMTNode<i32, i32>;
        // Memcpy split around idx.
        if idx > 0 {
            rt::memcpy(
                dst as *mut rt::c_void,
                src as *const rt::c_void,
                idx as usize * size_of::<HAMTNode<i32, i32>>(),
            );
        }
        *dst.offset(idx as isize) = new_child;
        if idx < old_count {
            rt::memcpy(
                dst.offset(idx as isize).add(1) as *mut rt::c_void,
                src.offset(idx as isize) as *const rt::c_void,
                (old_count.wrapping_sub(idx) as usize).wrapping_mul(size_of::<HAMTNode<i32, i32>>()),
            );
        }
        HAMTNode::with_branch(copy)
    }

    #[inline]
    pub unsafe fn find_helper(
        self,
        mut node: HAMTNode<i32, i32>,
        key: *const i32,
        hash: usize,
        mut shift: i32,
    ) -> *const i32 {
        while !node.is_null() {
            if matches!(node.type_(), HAMTNodeType::Leaf) {
                return self.find_in_collision_list(node.as_leaf(), *key);
            }
            let branch = node.as_branch() as *const HAMTBranch<i32, i32>;
            let bit = hash.wrapping_shr(shift as u32) as i32 & Self::MASK;
            if !HAMTBranch::<i32, i32>::has_child_in_bit(branch, bit) {
                return std::ptr::null::<i32>();
            }
            let idx = HAMTBranch::<i32, i32>::get_index(branch, bit);
            node = HAMTBranch::<i32, i32>::get_child(branch, idx);
            shift = shift.wrapping_add(HAMT_BITS);
        }
        std::ptr::null::<i32>()
    }

    #[inline]
    pub unsafe fn find_in_collision_list(self, list: *mut HAMTLeaf<i32, i32>, key: i32) -> *mut i32 {
        let mut cur = list;
        while !cur.is_null() {
            if (*cur).key == key {
                return &raw mut (*cur).value;
            }
            cur = (*cur).next;
        }
        std::ptr::null_mut::<i32>()
    }

    #[inline]
    pub unsafe fn merge_into_branch_fn_intersect(
        this: *const Self,
        zone: *mut Zone,
        branch: *mut HAMTBranch<i32, i32>,
        leaf: *mut HAMTLeaf<i32, i32>,
        shift: i32,
        f: Option<unsafe fn(i32, i32) -> i32>,
    ) -> HAMTNode<i32, i32> {
        let bit = (*leaf).hash.wrapping_shr(shift as u32) as i32 & Self::MASK;
        if !HAMTBranch::<i32, i32>::has_child_in_bit(branch, bit) {
            return if MergeMode::Intersect == MergeMode::LeftJoin {
                HAMTNode::<i32, i32>::with_branch(branch)
            } else {
                HAMTNode::<i32, i32>::new()
            };
        }
        let idx = HAMTBranch::<i32, i32>::get_index(branch, bit);
        let merged = Self::merge_into_rec_fn_intersect(
            this,
            zone,
            HAMTBranch::<i32, i32>::get_child_mut(branch, idx),
            HAMTNode::<i32, i32>::with_leaf(leaf),
            shift.wrapping_add(HAMT_BITS),
            f,
        );
        merged
    }

    #[inline]
    pub unsafe fn merge_into_branch_fn_left_join(
        this: *const Self,
        zone: *mut Zone,
        branch: *mut HAMTBranch<i32, i32>,
        leaf: *mut HAMTLeaf<i32, i32>,
        shift: i32,
        f: Option<unsafe fn(i32, i32) -> i32>,
    ) -> HAMTNode<i32, i32> {
        let bit = (*leaf).hash.wrapping_shr(shift as u32) as i32 & Self::MASK;
        if !HAMTBranch::<i32, i32>::has_child_in_bit(branch, bit) {
            return if MergeMode::LeftJoin == MergeMode::LeftJoin {
                HAMTNode::<i32, i32>::with_branch(branch)
            } else {
                HAMTNode::<i32, i32>::new()
            };
        }
        let idx = HAMTBranch::<i32, i32>::get_index(branch, bit);
        let merged = Self::merge_into_rec_fn_left_join(
            this,
            zone,
            HAMTBranch::<i32, i32>::get_child_mut(branch, idx),
            HAMTNode::<i32, i32>::with_leaf(leaf),
            shift.wrapping_add(HAMT_BITS),
            f,
        );
        if HAMTBranch::<i32, i32>::get_child_mut(branch, idx).eq(merged) {
            return HAMTNode::with_branch(branch);
        }
        let new_branch = (*this).clone_branch(zone, branch);
        HAMTBranch::<i32, i32>::set_child(new_branch, idx, merged);
        HAMTNode::with_branch(new_branch)
    }

    #[inline]
    pub unsafe fn merge_into_rec_fn_intersect(
        this: *const Self,
        zone: *mut Zone,
        a: HAMTNode<i32, i32>,
        b: HAMTNode<i32, i32>,
        shift: i32,
        f: Option<unsafe fn(i32, i32) -> i32>,
    ) -> HAMTNode<i32, i32> {
        if a.eq(b) {
            // Always return the left side!
            return a;
        }
        if a.is_null() || b.is_null() {
            return if MergeMode::Intersect == MergeMode::LeftJoin { a } else { HAMTNode::<i32, i32>::new() };
        }
        if matches!(a.type_(), HAMTNodeType::Leaf) && matches!(b.type_(), HAMTNodeType::Leaf) {
            return HAMTNode::with_leaf(Self::merge_collision_lists_fn::<{ MergeMode::Intersect as i32 }>(
                this,
                zone,
                a.as_leaf(),
                b.as_leaf(),
                f,
            ));
        }
        if matches!(a.type_(), HAMTNodeType::Leaf) {
            return HAMTNode::with_leaf(Self::merge_into_leaf_fn::<{ MergeMode::Intersect as i32 }>(
                this,
                zone,
                a.as_leaf(),
                b.as_branch(),
                shift,
                f,
            ));
        }
        if matches!(b.type_(), HAMTNodeType::Leaf) {
            return Self::merge_into_branch_fn_intersect(this, zone, a.as_branch(), b.as_leaf(), shift, f);
        }
        // Both are Branches.
        let br_a = a.as_branch();
        let br_b = b.as_branch();
        let shared_bits = (*br_a).bitmap & (*br_b).bitmap;
        {
            rt::local!(new_children, [HAMTNode<i32, i32>; Self::WIDTH as usize]);
            rt::construct_array(new_children as *mut HAMTNode<i32, i32>, rt::len(new_children), |e_1| {
                *e_1 = HAMTNode::<i32, i32>::new()
            });
            let mut new_bitmap: u32 = 0;
            let mut new_count: i32 = 0;
            let mut same_as_a = shared_bits == (*br_a).bitmap;
            let mut same_as_b = shared_bits == (*br_b).bitmap;
            let mut bits = shared_bits;
            while bits != 0 {
                let bit = countr_zero::<u32>(bits);
                let child_a = HAMTBranch::<i32, i32>::get_child_mut(br_a, HAMTBranch::<i32, i32>::get_index(br_a, bit));
                let child_b = HAMTBranch::<i32, i32>::get_child_mut(br_b, HAMTBranch::<i32, i32>::get_index(br_b, bit));
                let child =
                    Self::merge_into_rec_fn_intersect(this, zone, child_a, child_b, shift.wrapping_add(HAMT_BITS), f);
                same_as_a &= child.eq(child_a);
                same_as_b &= child.eq(child_b);
                if !child.is_null() {
                    new_bitmap |= 1u32.wrapping_shl(bit as u32);
                    *(new_children as *mut HAMTNode<i32, i32>).offset(new_count as isize) = child;
                    new_count = new_count.wrapping_add(1);
                }
                bits &= bits.wrapping_sub(1);
            }
            if new_count == 0 {
                return HAMTNode::new();
            }
            if same_as_a {
                return a;
            }
            if same_as_b {
                return b;
            }
            if new_count == 1
                && matches!((*new_children)[0].type_(), HAMTNodeType::Leaf)
                && Self::has_single_hash((*new_children)[0].as_leaf())
            {
                return (*new_children)[0];
            }
            let res = (*this).new_branch(zone, new_bitmap, new_count);
            rt::memcpy(
                &raw mut (*res).children as *mut rt::c_void,
                new_children as *const rt::c_void,
                (new_count as usize).wrapping_mul(size_of::<HAMTNode<i32, i32>>()),
            );
            HAMTNode::<i32, i32>::with_branch(res)
        }
    }

    #[inline]
    pub unsafe fn merge_into_rec_fn_left_join(
        this: *const Self,
        zone: *mut Zone,
        a: HAMTNode<i32, i32>,
        b: HAMTNode<i32, i32>,
        shift: i32,
        f: Option<unsafe fn(i32, i32) -> i32>,
    ) -> HAMTNode<i32, i32> {
        if a.eq(b) {
            // Always return the left side!
            return a;
        }
        if a.is_null() || b.is_null() {
            return if MergeMode::LeftJoin == MergeMode::LeftJoin { a } else { HAMTNode::<i32, i32>::new() };
        }
        if matches!(a.type_(), HAMTNodeType::Leaf) && matches!(b.type_(), HAMTNodeType::Leaf) {
            return HAMTNode::with_leaf(Self::merge_collision_lists_fn::<{ MergeMode::LeftJoin as i32 }>(
                this,
                zone,
                a.as_leaf(),
                b.as_leaf(),
                f,
            ));
        }
        if matches!(a.type_(), HAMTNodeType::Leaf) {
            return HAMTNode::with_leaf(Self::merge_into_leaf_fn::<{ MergeMode::LeftJoin as i32 }>(
                this,
                zone,
                a.as_leaf(),
                b.as_branch(),
                shift,
                f,
            ));
        }
        if matches!(b.type_(), HAMTNodeType::Leaf) {
            return Self::merge_into_branch_fn_left_join(this, zone, a.as_branch(), b.as_leaf(), shift, f);
        }
        // Both are Branches.
        let br_a = a.as_branch();
        let br_b = b.as_branch();
        let shared_bits = (*br_a).bitmap & (*br_b).bitmap;
        let mut res: *mut HAMTBranch<i32, i32> = std::ptr::null_mut::<HAMTBranch<i32, i32>>();
        let mut bits = shared_bits;
        while bits != 0 {
            'next: {
                let bit = countr_zero::<u32>(bits);
                let idx = HAMTBranch::<i32, i32>::get_index(br_a, bit);
                let old_child = HAMTBranch::<i32, i32>::get_child_mut(br_a, idx);
                let child = Self::merge_into_rec_fn_left_join(
                    this,
                    zone,
                    old_child,
                    HAMTBranch::<i32, i32>::get_child_mut(br_b, HAMTBranch::<i32, i32>::get_index(br_b, bit)),
                    shift.wrapping_add(HAMT_BITS),
                    f,
                );
                if child.eq(old_child) {
                    break 'next;
                }
                if res.is_null() {
                    res = (*this).clone_branch(zone, br_a);
                }
                HAMTBranch::<i32, i32>::set_child(res, idx, child);
            }
            bits &= bits.wrapping_sub(1);
        }
        if res.is_null() { a } else { HAMTNode::<i32, i32>::with_branch(res) }
    }
}
