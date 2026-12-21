// Copyright 2026 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/maglev/hamt.h

use crate::lib::bit::countr_zero;
use crate::src::base::hashing::hash;
use crate::src::maglev::hamt::{HAMT, HAMTBranch, HAMTLeaf, HAMTNode, HAMTNodeType, HAMT_BITS, MergeMode};
use crate::src::zone::zone::Zone;
use rt::{Place as _, Ptr, Text as _};

impl HAMTNode<i32, i32> {
    #[inline]
    // DCHECK(!is_null());
    pub unsafe fn type_(self) -> HAMTNodeType { self.payload.get_payload() }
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
    pub unsafe fn insert(&self, zone: Ptr<Zone>, key: i32, value: i32) -> Self {
        let hash = rt::zeroed!(hash<i32>).call_i32(key);
        Self::with_root(self.insert_rec::<{ Self::MASK }>(zone, self.root, key.p(), value.p(), hash, 0))
    }

    #[inline]
    pub unsafe fn find(&self, key: Ptr<i32>) -> Ptr<i32> {
        let hash = rt::zeroed!(hash<i32>).call_i32(*key);
        self.find_helper::<{ Self::MASK }>(self.root, key, hash, 0)
    }

    /// WARNING: This is not symmetrical.
    /// Merges 'other' into 'this'. If a key exists in both, 'f' is called to
    /// resolve the conflict: f(this_value, other_value).
    #[inline]
    pub unsafe fn merge_into_fn(&self, zone: Ptr<Zone>, other: Self, f: Option<unsafe fn(i32, i32) -> i32>) -> Self {
        if self.root.eq(other.root) {
            return *self;
        }
        if self.root.is_null() {
            return *self;
        }
        if other.root.is_null() {
            return *self;
        }
        Self::with_root(self.merge_into_rec_fn_left_join(zone, self.root, other.root, 0, f))
    }

    /// Intersects 'this' and 'other'. Only keys present in both trees are kept,
    /// with their values combined via f(this_value, other_value). Shared subtrees
    /// are reused without calling 'f', so f(v, v) must be v.
    #[inline]
    pub unsafe fn intersect_fn(&self, zone: Ptr<Zone>, other: Self, f: Option<unsafe fn(i32, i32) -> i32>) -> Self {
        if self.root.eq(other.root) {
            return *self;
        }
        if self.root.is_null() || other.root.is_null() {
            return Self::new();
        }
        Self::with_root(self.merge_into_rec_fn_intersect(zone, self.root, other.root, 0, f))
    }

    pub const WIDTH: i32 = 1 << HAMT_BITS;

    pub const MASK: i32 = Self::WIDTH - 1;

    /// Max shift done by the last level (max tree height).
    pub const MAX_SHIFT: i32 = (size_of::<usize>() as i32).wrapping_mul(8).wrapping_sub(HAMT_BITS);

    #[inline]
    pub unsafe fn insert_in_collision_list_rec(
        &self,
        zone: Ptr<Zone>,
        leaf: Ptr<HAMTLeaf<i32, i32>>,
        key: Ptr<i32>,
        value: Ptr<i32>,
        hash: usize,
    ) -> Ptr<HAMTLeaf<i32, i32>> {
        if leaf.is_null() {
            return self.new_leaf(zone, *key, *value, hash, Ptr::null());
        }
        if leaf.key == *key {
            if leaf.value == *value {
                return leaf;
            }
            return self.new_leaf(zone, *key, *value, hash, leaf.next);
        }
        let new_next = self.insert_in_collision_list_rec(zone, leaf.next, key, value, hash);
        if new_next == leaf.next {
            return leaf;
        }
        self.new_leaf(zone, leaf.key, leaf.value, leaf.hash, new_next)
    }

    #[inline]
    pub unsafe fn insert_in_leaf(
        &self,
        zone: Ptr<Zone>,
        leaf: Ptr<HAMTLeaf<i32, i32>>,
        key: Ptr<i32>,
        value: Ptr<i32>,
        hash: usize,
        shift: i32,
    ) -> HAMTNode<i32, i32> {
        // Same key.
        if leaf.key == *key {
            if leaf.value == *value {
                return HAMTNode::with_leaf(leaf);
            }
            return HAMTNode::with_leaf(self.new_leaf(zone, *key, *value, hash, leaf.next));
        }
        // Hash collision or max depth.
        if leaf.hash == hash || shift > Self::MAX_SHIFT {
            return HAMTNode::with_leaf(self.insert_in_collision_list_rec(zone, leaf, key, value, hash));
        }
        // Partial hash match. Add a new tree level: we need to push the existing
        // leaf deeper and insert the new key.
        let old_bit = leaf.hash.wrapping_shr(shift as u32) as i32 & Self::MASK;
        let new_bit = hash.wrapping_shr(shift as u32) as i32 & Self::MASK;
        // Bits are different, so we will stop in the next level.
        // Just create the branch directly.
        if old_bit != new_bit {
            let new_leaf = self.new_leaf(zone, *key, *value, hash, Ptr::null());
            let bitmap: u32 = (1 << old_bit) | (1 << new_bit);
            let branch = self.new_branch(zone, bitmap, 2);
            branch.set_child(0, HAMTNode::<i32, i32>::with_leaf(if old_bit < new_bit { leaf } else { new_leaf }));
            branch.set_child(1, HAMTNode::<i32, i32>::with_leaf(if old_bit < new_bit { new_leaf } else { leaf }));
            return HAMTNode::with_branch(branch);
        }
        // Bitmaps are the same. Recurse.
        let child =
            self.insert_rec::<{ Self::MASK }>(zone, HAMTNode::with_leaf(leaf), key, value, hash, shift + HAMT_BITS);
        let branch = self.new_branch(zone, 1 << old_bit, 1);
        branch.set_child(0, child);
        HAMTNode::with_branch(branch)
    }

    #[inline]
    pub unsafe fn find_in_collision_list(self, list: Ptr<HAMTLeaf<i32, i32>>, key: i32) -> Ptr<i32> {
        let mut cur = list;
        while !cur.is_null() {
            if cur.key == key {
                return cur.value.p();
            }
            cur = cur.next;
        }
        Ptr::null()
    }

    #[inline]
    pub unsafe fn merge_into_branch_intersect(
        &self,
        zone: Ptr<Zone>,
        branch: Ptr<HAMTBranch<i32, i32>>,
        leaf: Ptr<HAMTLeaf<i32, i32>>,
        shift: i32,
        f: Option<unsafe fn(i32, i32) -> i32>,
    ) -> HAMTNode<i32, i32> {
        let bit = leaf.hash.wrapping_shr(shift as u32) as i32 & Self::MASK;
        if !branch.has_child_in_bit(bit) {
            return if MergeMode::Intersect == MergeMode::LeftJoin {
                HAMTNode::with_branch(branch)
            } else {
                HAMTNode::<i32, i32>::new()
            };
        }
        let idx = branch.get_index(bit);
        let merged = self.merge_into_rec_fn_intersect(
            zone,
            branch.get_child_mut(idx),
            HAMTNode::with_leaf(leaf),
            shift.wrapping_add(HAMT_BITS),
            f,
        );
        merged
    }

    #[inline]
    pub unsafe fn merge_into_branch_left_join_fn(
        &self,
        zone: Ptr<Zone>,
        branch: Ptr<HAMTBranch<i32, i32>>,
        leaf: Ptr<HAMTLeaf<i32, i32>>,
        shift: i32,
        f: Option<unsafe fn(i32, i32) -> i32>,
    ) -> HAMTNode<i32, i32> {
        let bit = leaf.hash.wrapping_shr(shift as u32) as i32 & Self::MASK;
        if !branch.has_child_in_bit(bit) {
            return if MergeMode::LeftJoin == MergeMode::LeftJoin {
                HAMTNode::with_branch(branch)
            } else {
                HAMTNode::<i32, i32>::new()
            };
        }
        let idx = branch.get_index(bit);
        let merged = self.merge_into_rec_fn_left_join(
            zone,
            branch.get_child_mut(idx),
            HAMTNode::with_leaf(leaf),
            shift.wrapping_add(HAMT_BITS),
            f,
        );
        if branch.get_child_mut(idx).eq(merged) {
            return HAMTNode::with_branch(branch);
        }
        let new_branch = self.clone_branch(zone, branch);
        new_branch.set_child(idx, merged);
        HAMTNode::with_branch(new_branch)
    }

    #[inline]
    pub unsafe fn merge_into_rec_fn_intersect(
        &self,
        zone: Ptr<Zone>,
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
            return HAMTNode::with_leaf(self.merge_collision_lists_fn::<{ MergeMode::Intersect as i32 }>(
                zone,
                a.as_leaf(),
                b.as_leaf(),
                f,
            ));
        }
        if matches!(a.type_(), HAMTNodeType::Leaf) {
            return HAMTNode::with_leaf(self.merge_into_leaf_fn::<{ MergeMode::Intersect as i32 }>(
                zone,
                a.as_leaf(),
                b.as_branch(),
                shift,
                f,
            ));
        }
        if matches!(b.type_(), HAMTNodeType::Leaf) {
            return self.merge_into_branch_intersect(zone, a.as_branch(), b.as_leaf(), shift, f);
        }
        // Both are Branches.
        let br_a = a.as_branch();
        let br_b = b.as_branch();
        let shared_bits = br_a.bitmap & br_b.bitmap;
        rt::local!(new_children, [HAMTNode<i32, i32>; Self::WIDTH as usize]);
        rt::construct_array(new_children.cast::<HAMTNode<i32, i32>>(), rt::len(new_children), |e_1| {
            *e_1.m() = HAMTNode::<i32, i32>::new()
        });
        let mut new_bitmap: u32 = 0;
        let mut new_count: i32 = 0;
        let mut same_as_a = shared_bits == br_a.bitmap;
        let mut same_as_b = shared_bits == br_b.bitmap;
        let mut bits = shared_bits;
        while bits != 0 {
            let bit = countr_zero(bits);
            let child_a = br_a.get_child_mut(br_a.get_index(bit));
            let child_b = br_b.get_child_mut(br_b.get_index(bit));
            let child = self.merge_into_rec_fn_intersect(zone, child_a, child_b, shift.wrapping_add(HAMT_BITS), f);
            same_as_a &= child.eq(child_a);
            same_as_b &= child.eq(child_b);
            if !child.is_null() {
                new_bitmap |= 1u32.wrapping_shl(bit as u32);
                *new_children.cast::<HAMTNode<i32, i32>>().offset(new_count as isize).m() = child;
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
            && matches!(new_children[0].type_(), HAMTNodeType::Leaf)
            && Self::has_single_hash(new_children[0].as_leaf())
        {
            return new_children[0];
        }
        let res = self.new_branch(zone, new_bitmap, new_count);
        rt::memcpy(
            res.children.p().cast::<rt::c_void>(),
            new_children.cast::<rt::c_void>(),
            (new_count as usize).wrapping_mul(size_of::<HAMTNode<i32, i32>>()),
        );
        HAMTNode::with_branch(res)
    }

    #[inline]
    pub unsafe fn merge_into_rec_fn_left_join(
        &self,
        zone: Ptr<Zone>,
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
            return HAMTNode::with_leaf(self.merge_collision_lists_fn::<{ MergeMode::LeftJoin as i32 }>(
                zone,
                a.as_leaf(),
                b.as_leaf(),
                f,
            ));
        }
        if matches!(a.type_(), HAMTNodeType::Leaf) {
            return HAMTNode::with_leaf(self.merge_into_leaf_fn::<{ MergeMode::LeftJoin as i32 }>(
                zone,
                a.as_leaf(),
                b.as_branch(),
                shift,
                f,
            ));
        }
        if matches!(b.type_(), HAMTNodeType::Leaf) {
            return self.merge_into_branch_left_join_fn(zone, a.as_branch(), b.as_leaf(), shift, f);
        }
        // Both are Branches.
        let br_a = a.as_branch();
        let br_b = b.as_branch();
        let shared_bits = br_a.bitmap & br_b.bitmap;
        let mut res: Ptr<HAMTBranch<i32, i32>> = Ptr::null();
        let mut bits = shared_bits;
        while bits != 0 {
            'next: {
                let bit = countr_zero(bits);
                let idx = br_a.get_index(bit);
                let old_child = br_a.get_child_mut(idx);
                let child = self.merge_into_rec_fn_left_join(
                    zone,
                    old_child,
                    br_b.get_child_mut(br_b.get_index(bit)),
                    shift.wrapping_add(HAMT_BITS),
                    f,
                );
                if child.eq(old_child) {
                    break 'next;
                }
                if res.is_null() {
                    res = self.clone_branch(zone, br_a);
                }
                res.set_child(idx, child);
            }
            bits &= bits.wrapping_sub(1);
        }
        if res.is_null() { a } else { HAMTNode::with_branch(res) }
    }
}
