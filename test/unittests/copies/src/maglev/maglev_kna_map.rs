// Copyright 2026 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/maglev/maglev-kna-map.h

use std::marker::PhantomData;
use crate::lib::new::launder;
use crate::lib::utility::{PairI32, pair};
use crate::src::base::logging::check_lt;
use crate::src::base::small_vector::{SmallVector, SmallVectorLeafNode};
use crate::src::copies::maglev::maglev_kna_map::MAX_DEPTH;
use crate::src::flags::flags::V8_FLAGS;
use crate::src::maglev::maglev_kna_map::{
    DefaultMergeFunc, InternalNode, InternalNodeI32, KnaMapConstIteratorI32KnaMap, KnaMapConstIteratorI32_4,
    KnaMapConstIteratorI32_8, KnaMapConstIteratorMockAvailableExpression, KnaMapConstIteratorMockNodeInfo,
    KnaMapDestructivelyMergeWithClosureI32DefaultMergeFunc, KnaMapDestructivelyMergeWithClosureI32DefaultMergeFunc_2,
    KnaMapDestructivelyMergeWithClosureI32KnaMap, KnaMapDestructivelyMergeWithClosureI32KnaMap_2,
    KnaMapDestructivelyMergeWithClosureMockAvailableExpression,
    KnaMapDestructivelyMergeWithClosureMockAvailableExpression_2, KnaMapDestructivelyMergeWithClosureMockNodeInfo,
    KnaMapDestructivelyMergeWithClosureMockNodeInfo_2, KnaMapI32, KnaMapPoolI32_4, KnaMap_2, LeafNodeI32, LeafNode_2,
    NeverKeepLhsOnly, PathEntry, PathEntryI32, TreeNodeBase, TreeNodeBaseI32,
};
use crate::test_::unittests::maglev::maglev_kna_map_unittest::{
    KnaMapTestDestructivelyMergeWithNodeInfoAndAvailableExpressionFlavorsTestTestBodyClosure,
    KnaMapTestDestructivelyMergeWithNodeInfoAndAvailableExpressionFlavorsTestTestBodyClosure_2,
    KnaMapTestDestructivelyMergeWithNodeInfoAndAvailableExpressionFlavorsTestTestBodyClosure_3,
    KnaMapTestDestructivelyMergeWithNodeInfoAndAvailableExpressionFlavorsTestTestBodyClosure_4,
    KnaMapTestFindConstVsMutableAndSharedInnerMapDestructiveMergeTestTestBodyClosure, MockAvailableExpression,
    MockNodeInfo,
};
use rt::{Place as _, Ptr, Text as _};

impl DefaultMergeFunc {
    #[inline]
    pub unsafe fn call_i32(self, p1: Ptr<i32>, lhs: i32, rhs: i32) -> bool { lhs == rhs }
}

rt::leads!(KnaMapConstIteratorI32_4 => pair<i32, i32>, |this| this.arrow());

rt::leads!(KnaMapConstIteratorI32_8 => pair<i32, i32>, |this| this.arrow());

rt::leads!(KnaMapConstIteratorMockNodeInfo => pair<i32, MockNodeInfo>, |this| this.arrow());

rt::leads!(KnaMapConstIteratorI32KnaMap => PairI32, |this| this.arrow());

rt::leads!(KnaMapConstIteratorMockAvailableExpression => pair<u32, MockAvailableExpression>, |this| this.arrow());

pub const MIN_KEYS: usize = 4 / 2;

pub const MAX_CHILDREN: usize = 4 + 1;

impl KnaMap_2<i32, i32, 4, 5> {
    #[inline]
    pub unsafe fn new_move(other: Ptr<Self>) -> Self {
        let this = Self { root: other.root, pool: other.pool, size: other.size };
        other.m().root = Ptr::null();
        other.m().size = 0;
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
    pub unsafe fn destructively_merge_with_default_merge_func(
        &self,
        rhs: Ptr<Self>,
        merge: Ptr<DefaultMergeFunc>,
        keep_lhs_only: Ptr<NeverKeepLhsOnly>,
    ) {
        // DCHECK_NE(this, &rhs);
        // DCHECK_EQ(pool->zone, rhs.pool->zone);
        if self.root.is_null() {
            return;
        }
        if rhs.root.is_null() {
            self.clear();
            return;
        }
        if self.is_shared_with(rhs) && Self::can_skip_shared_range::<true, _, _>(self.begin(), self.end(), *merge) {
            return;
        }
        let mut rhs_it = rhs.begin();
        let mut rhs_end = rhs.end();
        let mut eval_entry = KnaMapDestructivelyMergeWithClosureI32DefaultMergeFunc { merge, _of: PhantomData };
        let process_leaf = KnaMapDestructivelyMergeWithClosureI32DefaultMergeFunc_2 {
            rhs_it: rhs_it.p(),
            rhs_end: rhs_end.p(),
            eval_entry: eval_entry.p(),
            keep_lhs_only,
            _of: PhantomData,
        };
        if self.root.is_leaf {
            let mut leaf = self.root.cast::<LeafNode_2<i32, i32, 4>>();
            let old_count = leaf.num_keys as usize;
            let write_idx =
                process_leaf.call(leaf.p(), leaf.ref_count == 1, move |l: Ptr<Ptr<LeafNode_2<i32, i32, 4>>>| {
                    *l.m() = self.unshare_leaf(*l);
                    self.m().root = (*l).cast();
                });
            if write_idx == old_count {
                return;
            }
            if write_idx == 0 {
                self.release(self.root);
                self.m().root = Ptr::null();
                self.m().size = 0;
                return;
            }
            leaf.m().num_keys = write_idx as u16;
            self.m().size = write_idx as u32;
            return;
        }
        rt::object!(old_leaves = SmallVectorLeafNode::construct());
        Self::collect_leaves(self.root, old_leaves);
        rt::object!(out_leaves = SmallVectorLeafNode::construct());
        let mut tree_detached = false;
        let mut leaf_idx: usize = 0;
        let ensure_detached = {
            let tree_detached = tree_detached.p();
            let leaf_idx = leaf_idx.p();
            move || {
                if *tree_detached {
                    return;
                }
                *tree_detached.m() = true;
                for l in rt::values(old_leaves.begin_mut(), old_leaves.end_mut()) {
                    Self::add_ref(l.cast());
                }
                self.release(self.root);
                self.m().root = Ptr::null();
                out_leaves.reserve(old_leaves.size());
                let mut j: usize = 0;
                while j < *leaf_idx {
                    out_leaves.push_back(*old_leaves.index_mut(j));
                    j += 1;
                }
            }
        };
        let mut new_total_size: usize = 0;
        while leaf_idx < old_leaves.size() {
            'next: {
                let mut leaf = *old_leaves.index_mut(leaf_idx);
                let old_count = leaf.num_keys as usize;
                let first_k = leaf.key(0);
                while rhs_it.ne(rhs_end.p()) && rhs_it.arrow().first < *first_k {
                    rhs_it.inc();
                }
                if rhs_it.ne(rhs_end.p())
                    && rhs_it.current_leaf() == leaf
                    && Self::can_skip_shared_range::<true, _, _>(
                        leaf.entries_mut(),
                        leaf.entries_mut().add(old_count),
                        *merge,
                    )
                {
                    // DCHECK_EQ(rhs_it.current_index(), 0);
                    rhs_it.skip_current_leaf();
                    new_total_size = new_total_size.wrapping_add(old_count);
                    if tree_detached {
                        self.append_or_coalesce_leaf::<{ MIN_KEYS }>(out_leaves, leaf);
                    }
                    break 'next;
                }
                let write_idx = process_leaf.call(
                    leaf.p(),
                    tree_detached && leaf.ref_count == 1,
                    move |l: Ptr<Ptr<LeafNode_2<i32, i32, 4>>>| {
                        ensure_detached();
                        if (*l).ref_count > 1 {
                            *l.m() = self.unshare_leaf(*l);
                        }
                    },
                );
                if write_idx == 0 {
                    ensure_detached();
                    self.release(leaf.cast());
                    break 'next;
                }
                if write_idx < old_count {
                    leaf.m().num_keys = write_idx as u16;
                }
                new_total_size = new_total_size.wrapping_add(write_idx);
                if tree_detached {
                    self.append_or_coalesce_leaf::<{ MIN_KEYS }>(out_leaves, leaf);
                }
            }
            leaf_idx = leaf_idx.wrapping_add(1);
        }
        if !tree_detached {
            return;
        }
        self.build_tree_from_leaves::<{ MAX_CHILDREN }, { MIN_KEYS }>(out_leaves, new_total_size);
    }

    #[inline]
    pub unsafe fn mutate_values_rec_i32(
        &self,
        curr: Ptr<TreeNodeBase<i32, i32, 4>>,
        path: Ptr<PathEntry<i32, i32, 4, 5>>,
        depth: usize,
        mut path_unshared: bool,
        fn_: impl Fn(Ptr<i32>, Ptr<i32>) + Copy,
    ) {
        if curr.is_leaf {
            let mut leaf = curr.cast::<LeafNode_2<i32, i32, 4>>();
            let mut unshared = path_unshared && leaf.ref_count == 1;
            let mut i: usize = 0;
            let n = leaf.num_keys as usize;
            while i < n {
                'next: {
                    if !unshared {
                        let temp_val = *leaf.value(i);
                        if Self::value_equals(temp_val, *leaf.value(i)) {
                            break 'next;
                        }
                        leaf = self.unshare_path_to_leaf(path, depth, leaf);
                        unshared = true;
                        *leaf.value(i).m() = temp_val;
                    }
                }
                i += 1;
            }
            return;
        }
        // DCHECK_LT(depth, MAX_DEPTH);
        let mut internal = curr.cast::<InternalNode<i32, i32, 4, 5>>();
        let count = internal.num_keys as usize;
        let mut i: usize = 0;
        while i <= count {
            *path.add(depth).m() =
                PathEntry::<i32, i32, 4, 5> { parent: internal, child_idx: i as u16, _of: PhantomData };
            self.mutate_values_rec_i32(
                *internal.children.p().cast::<Ptr<TreeNodeBase<i32, i32, 4>>>().add(i),
                path,
                depth.wrapping_add(1),
                path_unshared && internal.ref_count == 1,
                fn_,
            );
            // Reload `internal` in case a descendant unshared the path; if so, the
            // path down to `internal` is now exclusively owned (`ref_count == 1`).
            if path.add(depth).parent != internal {
                internal = path.add(depth).parent;
                path_unshared = true;
            }
            i += 1;
        }
    }
}

impl KnaMapI32 {
    #[inline]
    pub unsafe fn contains(&self, k: Ptr<i32>) -> bool { !self.find_entry(k).is_null() }

    #[inline]
    pub unsafe fn destructively_merge_with(
        &self,
        rhs: Ptr<Self>,
        merge: Ptr<KnaMapTestFindConstVsMutableAndSharedInnerMapDestructiveMergeTestTestBodyClosure>,
        keep_lhs_only: Ptr<NeverKeepLhsOnly>,
    ) {
        // DCHECK_NE(this, &rhs);
        // DCHECK_EQ(pool->zone, rhs.pool->zone);
        if self.root.is_null() {
            return;
        }
        if rhs.root.is_null() {
            self.clear();
            return;
        }
        if self.is_shared_with(rhs) && Self::can_skip_shared_range_i32(self.begin(), self.end(), merge) {
            return;
        }
        let mut rhs_it = rhs.begin();
        let mut rhs_end = rhs.end();
        let mut eval_entry = KnaMapDestructivelyMergeWithClosureI32KnaMap { merge, _of: PhantomData };
        let process_leaf = KnaMapDestructivelyMergeWithClosureI32KnaMap_2 {
            rhs_it: rhs_it.p(),
            rhs_end: rhs_end.p(),
            eval_entry: eval_entry.p(),
            keep_lhs_only,
            _of: PhantomData,
        };
        if self.root.is_leaf {
            let mut leaf = self.root.cast::<LeafNodeI32>();
            let old_count = leaf.num_keys as usize;
            let write_idx = process_leaf.call(leaf.p(), leaf.ref_count == 1, move |l: Ptr<Ptr<LeafNodeI32>>| {
                *l.m() = self.unshare_leaf_2(*l);
                self.m().root = (*l).cast();
            });
            if write_idx == old_count {
                return;
            }
            if write_idx == 0 {
                self.release_2(self.root);
                self.m().root = Ptr::null();
                self.m().size = 0;
                return;
            }
            for i in write_idx..old_count {
                leaf.entries_mut().add(i).destroy();
            }
            leaf.m().num_keys = write_idx as u16;
            self.m().size = write_idx as u32;
            return;
        }
        rt::object!(SmallVector<Ptr<LeafNodeI32>, 64>, old_leaves = <SmallVector<Ptr<LeafNodeI32>, 64>>::construct());
        Self::collect_leaves(self.root, old_leaves);
        rt::object!(SmallVector<Ptr<LeafNodeI32>, 64>, out_leaves = <SmallVector<Ptr<LeafNodeI32>, 64>>::construct());
        let mut tree_detached = false;
        let mut leaf_idx: usize = 0;
        let ensure_detached = {
            let tree_detached = tree_detached.p();
            let leaf_idx = leaf_idx.p();
            move || {
                if *tree_detached {
                    return;
                }
                *tree_detached.m() = true;
                for l in rt::values(old_leaves.begin_mut(), old_leaves.end_mut()) {
                    Self::add_ref(l.cast());
                }
                self.release_2(self.root);
                self.m().root = Ptr::null();
                out_leaves.reserve(old_leaves.size());
                let mut j: usize = 0;
                while j < *leaf_idx {
                    out_leaves.push_back(*old_leaves.index_mut(j));
                    j += 1;
                }
            }
        };
        let mut new_total_size: usize = 0;
        while leaf_idx < old_leaves.size() {
            'next: {
                let mut leaf = *old_leaves.index_mut(leaf_idx);
                let old_count = leaf.num_keys as usize;
                let first_k = leaf.key(0);
                while rhs_it.ne(rhs_end.p()) && rhs_it.arrow().first < *first_k {
                    rhs_it.inc();
                }
                if rhs_it.ne(rhs_end.p())
                    && rhs_it.current_leaf() == leaf
                    && Self::can_skip_shared_range(leaf.entries_mut(), leaf.entries_mut().add(old_count), merge)
                {
                    // DCHECK_EQ(rhs_it.current_index(), 0);
                    rhs_it.skip_current_leaf();
                    new_total_size = new_total_size.wrapping_add(old_count);
                    if tree_detached {
                        self.append_or_coalesce_leaf_2::<{ MIN_KEYS }>(out_leaves, leaf);
                    }
                    break 'next;
                }
                let write_idx = process_leaf.call(
                    leaf.p(),
                    tree_detached && leaf.ref_count == 1,
                    move |l: Ptr<Ptr<LeafNodeI32>>| {
                        ensure_detached();
                        if (*l).ref_count > 1 {
                            *l.m() = self.unshare_leaf_2(*l);
                        }
                    },
                );
                if write_idx == 0 {
                    ensure_detached();
                    self.release_2(leaf.cast());
                    break 'next;
                }
                if write_idx < old_count {
                    for i in write_idx..old_count {
                        leaf.entries_mut().add(i).destroy();
                    }
                    leaf.m().num_keys = write_idx as u16;
                }
                new_total_size = new_total_size.wrapping_add(write_idx);
                if tree_detached {
                    self.append_or_coalesce_leaf_2::<{ MIN_KEYS }>(out_leaves, leaf);
                }
            }
            leaf_idx = leaf_idx.wrapping_add(1);
        }
        if !tree_detached {
            return;
        }
        self.build_tree_from_leaves::<{ MAX_CHILDREN }, { MIN_KEYS }>(out_leaves, new_total_size);
    }

    /// LINT.IfChange(KnaMergeSkipShared)
    #[inline]
    pub unsafe fn can_skip_shared_range(
        first: Ptr<PairI32>,
        last: Ptr<PairI32>,
        merge: Ptr<KnaMapTestFindConstVsMutableAndSharedInnerMapDestructiveMergeTestTestBodyClosure>,
    ) -> bool {
        // `LoadedPropertyMap` (`KnaMap<PropertyKey, PropertyObjectMap>`) retains
        // an entry only if its merged inner map is non-empty, while
        // `clear_loaded_properties_for_key` clears an inner map in place without
        // erasing the outer entry. Only skip the merge if every inner map is
        // non-empty.
        let mut it = first;
        while it != last {
            if it.second.empty() {
                return false;
            }
            it = it.add(1);
        }
        true
    }

    #[inline]
    pub unsafe fn can_skip_shared_range_i32(
        first: KnaMapConstIteratorI32KnaMap,
        last: KnaMapConstIteratorI32KnaMap,
        merge: Ptr<KnaMapTestFindConstVsMutableAndSharedInnerMapDestructiveMergeTestTestBodyClosure>,
    ) -> bool {
        // `LoadedPropertyMap` (`KnaMap<PropertyKey, PropertyObjectMap>`) retains
        // an entry only if its merged inner map is non-empty, while
        // `clear_loaded_properties_for_key` clears an inner map in place without
        // erasing the outer entry. Only skip the merge if every inner map is
        // non-empty.
        let it = first;
        while it.ne(last.p()) {
            if it.arrow().second.empty() {
                return false;
            }
            it.inc();
        }
        true
    }

    // LINT.ThenChange(maglev-known-node-aspects.cc:KnaMergeSkipShared)

    /// Tests whether a tentatively mutated copy `a` (initialized from `b`) is
    /// identical to `b`, allowing `erase_if`, `mutate_values`, and
    /// `DestructivelyMergeWith` to avoid unsharing a leaf when a callback leaves
    /// the value unchanged.
    #[inline]
    pub unsafe fn value_equals(a: Ptr<KnaMap_2<i32, i32, 4, 5>>, b: Ptr<KnaMap_2<i32, i32, 4, 5>>) -> bool {
        // `a` was copy-constructed from `b` before invoking the callback; if the
        // callback did not mutate `a`, `a.root == b.root`.
        a.is_shared_with(b)
    }

    #[inline]
    pub unsafe fn find_child_index(node: Ptr<InternalNodeI32>, k: Ptr<i32>) -> usize {
        let mut i: usize = 0;
        let count = node.num_keys as usize;
        let keys = node.keys();
        while i < count && *k >= *keys.add(i) {
            i += 1;
        }
        i
    }

    #[inline]
    pub unsafe fn lower_bound(leaf: Ptr<LeafNodeI32>, k: Ptr<i32>) -> usize {
        let mut i: usize = 0;
        let count = leaf.num_keys as usize;
        let entries = leaf.entries();
        while i < count && entries.add(i).first < *k {
            i += 1;
        }
        i
    }

    #[inline]
    pub unsafe fn find_const_iterator(&self, k: Ptr<i32>) -> KnaMapConstIteratorI32KnaMap {
        if self.root.is_null() {
            rt::local!(v = KnaMapConstIteratorI32KnaMap::construct());
            return *v;
        }
        let mut curr = self.root;
        while !curr.is_leaf {
            let internal = curr.cast::<InternalNodeI32>();
            curr = *internal.children.p().cast::<Ptr<TreeNodeBaseI32>>().add(Self::find_child_index(internal, k));
        }
        let leaf = curr.cast::<LeafNodeI32>();
        let pos = Self::lower_bound(leaf, k);
        if pos < leaf.num_keys as usize && *leaf.key(pos) == *k {
            rt::local!(v = KnaMapConstIteratorI32KnaMap::construct_with_leaf(leaf, pos as u16));
            return *v;
        }
        rt::local!(v = KnaMapConstIteratorI32KnaMap::construct());
        *v
    }

    #[inline]
    pub unsafe fn find_entry(&self, k: Ptr<i32>) -> Ptr<PairI32> {
        let it = self.find_const_iterator(k);
        if it.ne(Ptr::to(&mut self.end())) { it.deref() } else { Ptr::null() }
    }

    #[inline]
    pub unsafe fn find_mutable_entry(&self, k: Ptr<i32>) -> Ptr<PairI32> {
        if self.root.is_null() {
            return Ptr::null();
        }
        rt::local!(path, [PathEntryI32; MAX_DEPTH]);
        let mut depth: usize = 0;
        let mut curr = self.root;
        while !curr.is_leaf {
            let internal = curr.cast::<InternalNodeI32>();
            let idx = Self::find_child_index(internal, k);
            // DCHECK_LT(depth, MAX_DEPTH);
            *path.cast::<PathEntryI32>().add(depth).m() =
                PathEntryI32 { parent: internal, child_idx: idx as u16, _of: PhantomData };
            depth = depth.wrapping_add(1);
            curr = *internal.children.p().cast::<Ptr<TreeNodeBaseI32>>().add(idx);
        }
        let mut leaf = curr.cast::<LeafNodeI32>();
        let pos = Self::lower_bound(leaf, k);
        if pos == leaf.num_keys as usize || *leaf.key(pos) != *k {
            return Ptr::null();
        }
        leaf = self.unshare_path_to_leaf(path.cast(), depth, leaf);
        leaf.entries_mut().add(pos)
    }

    #[inline]
    pub unsafe fn insert_impl(&self, k: Ptr<i32>, args: Ptr<Ptr<KnaMapPoolI32_4>>) -> pair<Ptr<PairI32>, bool> {
        if self.root.is_null() {
            let mut leaf = self.alloc_leaf();
            let res = Self::insert_into_non_full_leaf_kna_map_pool(leaf, 0, k, args);
            self.m().root = leaf.cast();
            self.m().size = 1;
            return pair::with_u1(res, true);
        }
        rt::local!(path, [PathEntryI32; MAX_DEPTH]);
        let mut depth: usize = 0;
        let mut curr = self.root;
        while !curr.is_leaf {
            let internal = curr.cast::<InternalNodeI32>();
            let idx = Self::find_child_index(internal, k);
            // DCHECK_LT(depth, MAX_DEPTH);
            *path.cast::<PathEntryI32>().add(depth).m() =
                PathEntryI32 { parent: internal, child_idx: idx as u16, _of: PhantomData };
            depth = depth.wrapping_add(1);
            curr = *internal.children.p().cast::<Ptr<TreeNodeBaseI32>>().add(idx);
        }
        let mut leaf = curr.cast::<LeafNodeI32>();
        let pos = Self::lower_bound(leaf, k);
        leaf = self.unshare_path_to_leaf(path.cast(), depth, leaf);
        if pos < leaf.num_keys as usize && *leaf.key(pos) == *k {
            return pair::with_u1(leaf.entries_mut().add(pos), false);
        }
        self.m().size = self.size.wrapping_add(1);
        if leaf.num_keys < 4 {
            return pair::with_u1(Self::insert_into_non_full_leaf_kna_map_pool(leaf, pos, k, args), true);
        }
        // Split full leaf into `leaf` (left) and `right`.
        let right = self.alloc_leaf();
        let left_entries = leaf.entries_mut();
        let right_entries = right.entries_mut();
        let inserted_ptr: Ptr<PairI32> = if pos <= MIN_KEYS {
            for i in 0..MIN_KEYS {
                rt::new_at(right_entries.add(i), PairI32::new_move_i32(left_entries.add(MIN_KEYS.wrapping_add(i))));
                left_entries.add(MIN_KEYS.wrapping_add(i)).destroy();
            }
            right.m().num_keys = MIN_KEYS as u16;
            leaf.m().num_keys = MIN_KEYS as u16;
            Self::insert_into_non_full_leaf_kna_map_pool(leaf, pos, k, args)
        } else {
            let split = MIN_KEYS + 1;
            let right_initial: usize = 4 - (MIN_KEYS + 1);
            for i in 0..right_initial {
                rt::new_at(right_entries.add(i), PairI32::new_move_i32(left_entries.add(split.wrapping_add(i))));
                left_entries.add(split.wrapping_add(i)).destroy();
            }
            leaf.m().num_keys = split as u16;
            right.m().num_keys = right_initial as u16;
            Self::insert_into_non_full_leaf_kna_map_pool(right, pos.wrapping_sub(split), k, args)
        };
        let mut up_key = *right.key(0);
        let mut up_child = right.cast::<TreeNodeBaseI32>();
        let mut d = (depth as i32).wrapping_sub(1);
        while d >= 0 {
            {
                let parent = path.cast::<PathEntryI32>().offset(d as isize).parent;
                let idx = path.cast::<PathEntryI32>().offset(d as isize).child_idx as usize;
                let p_count = parent.num_keys as usize;
                if p_count < 4 {
                    let p_keys = parent.keys_mut();
                    let mut i = p_count;
                    while i > idx {
                        Self::set_key(parent, i, *p_keys.add(i - 1));
                        *parent.children.p().cast::<Ptr<TreeNodeBaseI32>>().add(i.wrapping_add(1)).m() =
                            *parent.children.p().cast::<Ptr<TreeNodeBaseI32>>().add(i);
                        i -= 1;
                    }
                    Self::set_key(parent, idx, up_key);
                    *parent.children.p().cast::<Ptr<TreeNodeBaseI32>>().add(idx + 1).m() = up_child;
                    parent.m().num_keys = (p_count + 1) as u16;
                    return pair::with_u1(inserted_ptr, true);
                }
                // Split full InternalNode `parent`.
                rt::local!(tmp_keys_buf, rt::Align4<[i8; 20]>);
                let tmp_keys = launder::<i32>((*tmp_keys_buf).0.p().cast());
                rt::local!(tmp_children, [Ptr<TreeNodeBaseI32>; 6]);
                let p_keys = parent.keys_mut();
                for i in 0..idx {
                    rt::new_at(tmp_keys.add(i), *p_keys.add(i));
                    *tmp_children.cast::<Ptr<TreeNodeBaseI32>>().add(i).m() =
                        *parent.children.p().cast::<Ptr<TreeNodeBaseI32>>().add(i);
                }
                *tmp_children.cast::<Ptr<TreeNodeBaseI32>>().add(idx).m() =
                    *parent.children.p().cast::<Ptr<TreeNodeBaseI32>>().add(idx);
                rt::new_at(tmp_keys.add(idx), up_key);
                *tmp_children.cast::<Ptr<TreeNodeBaseI32>>().add(idx + 1).m() = up_child;
                for i in idx..4 {
                    rt::new_at(tmp_keys.add(i + 1), *p_keys.add(i));
                    *tmp_children.cast::<Ptr<TreeNodeBaseI32>>().add(i.wrapping_add(2)).m() =
                        *parent.children.p().cast::<Ptr<TreeNodeBaseI32>>().add(i + 1);
                }
                parent.m().num_keys = MIN_KEYS as u16;
                for i in 0..MIN_KEYS {
                    Self::set_key(parent, i, *tmp_keys.add(i));
                    *parent.children.p().cast::<Ptr<TreeNodeBaseI32>>().add(i).m() =
                        *tmp_children.cast::<Ptr<TreeNodeBaseI32>>().add(i);
                }
                parent.m().children[MIN_KEYS] = tmp_children[MIN_KEYS];
                let right_internal = self.alloc_internal();
                right_internal.m().num_keys = MIN_KEYS as u16;
                for i in 0..MIN_KEYS {
                    Self::set_key(right_internal, i, *tmp_keys.add((MIN_KEYS + 1).wrapping_add(i)));
                    *right_internal.children.p().cast::<Ptr<TreeNodeBaseI32>>().add(i).m() =
                        *tmp_children.cast::<Ptr<TreeNodeBaseI32>>().add((MIN_KEYS + 1).wrapping_add(i));
                }
                right_internal.m().children[MIN_KEYS] = tmp_children[4 + 1];
                up_key = *tmp_keys.add(MIN_KEYS);
                up_child = right_internal.cast();
            }
            d -= 1;
        }
        check_lt!(depth.wrapping_add(1));
        let new_root = self.alloc_internal();
        new_root.m().num_keys = 1;
        Self::set_key(new_root, 0, up_key);
        new_root.m().children[0] = self.root;
        new_root.m().children[1] = up_child;
        self.m().root = new_root.cast();
        pair::with_u1(inserted_ptr, true)
    }
}

impl KnaMapDestructivelyMergeWithClosureI32DefaultMergeFunc {
    #[inline]
    pub unsafe fn call(&self, k: Ptr<i32>, lhs_val: i32, rhs_val: i32) -> bool {
        let keep_value = self.merge.call_i32(k, lhs_val, rhs_val);
        keep_value
    }
}

impl KnaMapDestructivelyMergeWithClosureMockNodeInfo {
    #[inline]
    pub unsafe fn call(&self, k: Ptr<i32>, lhs_val: Ptr<MockNodeInfo>, rhs_val: Ptr<MockNodeInfo>) -> bool {
        let keep_value = self.merge.call(k, lhs_val, rhs_val);
        keep_value
    }
}

impl KnaMapDestructivelyMergeWithClosureMockNodeInfo_2 {
    #[inline]
    pub unsafe fn call(&self, k: Ptr<i32>, lhs_val: MockNodeInfo, rhs_val: Ptr<MockNodeInfo>) -> bool {
        let keep_value = self.merge.call(k, lhs_val, rhs_val);
        keep_value
    }
}

impl KnaMapDestructivelyMergeWithClosureI32KnaMap {
    #[inline]
    pub unsafe fn call(
        &self,
        k: Ptr<i32>,
        lhs_val: Ptr<KnaMap_2<i32, i32, 4, 5>>,
        rhs_val: Ptr<KnaMap_2<i32, i32, 4, 5>>,
    ) -> bool {
        let keep_value = self.merge.call(k, lhs_val, rhs_val);
        keep_value
    }
}

impl KnaMapDestructivelyMergeWithClosureMockAvailableExpression_2 {
    #[inline]
    pub unsafe fn call(&self, k: Ptr<u32>, lhs_val: MockAvailableExpression, rhs_val: MockAvailableExpression) -> bool {
        let keep_value = self.merge.call(k, lhs_val, rhs_val);
        keep_value
    }
}

impl KnaMapDestructivelyMergeWithClosureMockAvailableExpression {
    #[inline]
    pub unsafe fn call(&self, k: Ptr<u32>, lhs_val: MockAvailableExpression, rhs_val: MockAvailableExpression) -> bool {
        let keep_value = self.merge.call(k, lhs_val, rhs_val);
        keep_value
    }
}

impl KnaMap_2<i32, MockNodeInfo, 4, 5> {
    #[inline]
    pub unsafe fn can_skip_shared_range(
        first: Ptr<pair<i32, MockNodeInfo>>,
        last: Ptr<pair<i32, MockNodeInfo>>,
        merge: Ptr<KnaMapTestDestructivelyMergeWithNodeInfoAndAvailableExpressionFlavorsTestTestBodyClosure>,
    ) -> bool {
        // When two control-flow paths share the exact same `node_infos` tree or
        // leaf, merging any entry `(k, v)` with itself is idempotent and retains
        // the entry unless `v.no_info_available()` is true. However,
        // `KnownNodeAspects::Merge` has a side-effecting callback on the merge
        // lambda (`side_effects_require_invalidation |= ...`) whenever an entry
        // has unstable non-stale maps, so we must invoke `merge` on at least one
        // such entry to preserve that flag.
        if V8_FLAGS.trace_maglev_kna.to_value() {
            return false;
        }
        let mut unstable_entry: Ptr<pair<i32, MockNodeInfo>> = Ptr::null();
        let mut it = first;
        while it != last {
            if it.second.no_info_available() {
                return false;
            }
            if unstable_entry.is_null() && it.second.any_map_is_unstable() && !it.second.maps_are_stale() {
                unstable_entry = it;
            }
            it = it.add(1);
        }
        if !unstable_entry.is_null() {
            let mut temp_val = unstable_entry.second;
            merge.call(unstable_entry.first.p(), temp_val.p(), unstable_entry.second.p());
        }
        true
    }

    #[inline]
    pub unsafe fn can_skip_shared_range_i32(
        first: Ptr<pair<i32, MockNodeInfo>>,
        last: Ptr<pair<i32, MockNodeInfo>>,
        merge: Ptr<KnaMapTestDestructivelyMergeWithNodeInfoAndAvailableExpressionFlavorsTestTestBodyClosure_2>,
    ) -> bool {
        // When two control-flow paths share the exact same `node_infos` tree or
        // leaf, merging any entry `(k, v)` with itself is idempotent and retains
        // the entry unless `v.no_info_available()` is true. However,
        // `KnownNodeAspects::Merge` has a side-effecting callback on the merge
        // lambda (`side_effects_require_invalidation |= ...`) whenever an entry
        // has unstable non-stale maps, so we must invoke `merge` on at least one
        // such entry to preserve that flag.
        if V8_FLAGS.trace_maglev_kna.to_value() {
            return false;
        }
        let mut unstable_entry: Ptr<pair<i32, MockNodeInfo>> = Ptr::null();
        let mut it = first;
        while it != last {
            if it.second.no_info_available() {
                return false;
            }
            if unstable_entry.is_null() && it.second.any_map_is_unstable() && !it.second.maps_are_stale() {
                unstable_entry = it;
            }
            it = it.add(1);
        }
        if !unstable_entry.is_null() {}
        true
    }

    #[inline]
    pub unsafe fn can_skip_shared_range_const_iterator_i32(
        first: KnaMapConstIteratorMockNodeInfo,
        last: KnaMapConstIteratorMockNodeInfo,
        merge: Ptr<KnaMapTestDestructivelyMergeWithNodeInfoAndAvailableExpressionFlavorsTestTestBodyClosure>,
    ) -> bool {
        // When two control-flow paths share the exact same `node_infos` tree or
        // leaf, merging any entry `(k, v)` with itself is idempotent and retains
        // the entry unless `v.no_info_available()` is true. However,
        // `KnownNodeAspects::Merge` has a side-effecting callback on the merge
        // lambda (`side_effects_require_invalidation |= ...`) whenever an entry
        // has unstable non-stale maps, so we must invoke `merge` on at least one
        // such entry to preserve that flag.
        if V8_FLAGS.trace_maglev_kna.to_value() {
            return false;
        }
        let mut unstable_entry: Ptr<pair<i32, MockNodeInfo>> = Ptr::null();
        let it = first;
        while it.ne(last.p()) {
            if it.arrow().second.no_info_available() {
                return false;
            }
            if unstable_entry.is_null()
                && it.arrow().second.any_map_is_unstable()
                && !it.arrow().second.maps_are_stale()
            {
                unstable_entry = it.deref();
            }
            it.inc();
        }
        if !unstable_entry.is_null() {
            let mut temp_val = unstable_entry.second;
            merge.call(unstable_entry.first.p(), temp_val.p(), unstable_entry.second.p());
        }
        true
    }

    #[inline]
    pub unsafe fn can_skip_shared_range_const_iterator_i32_2(
        first: KnaMapConstIteratorMockNodeInfo,
        last: KnaMapConstIteratorMockNodeInfo,
        merge: Ptr<KnaMapTestDestructivelyMergeWithNodeInfoAndAvailableExpressionFlavorsTestTestBodyClosure_2>,
    ) -> bool {
        // When two control-flow paths share the exact same `node_infos` tree or
        // leaf, merging any entry `(k, v)` with itself is idempotent and retains
        // the entry unless `v.no_info_available()` is true. However,
        // `KnownNodeAspects::Merge` has a side-effecting callback on the merge
        // lambda (`side_effects_require_invalidation |= ...`) whenever an entry
        // has unstable non-stale maps, so we must invoke `merge` on at least one
        // such entry to preserve that flag.
        if V8_FLAGS.trace_maglev_kna.to_value() {
            return false;
        }
        let mut unstable_entry: Ptr<pair<i32, MockNodeInfo>> = Ptr::null();
        let it = first;
        while it.ne(last.p()) {
            if it.arrow().second.no_info_available() {
                return false;
            }
            if unstable_entry.is_null()
                && it.arrow().second.any_map_is_unstable()
                && !it.arrow().second.maps_are_stale()
            {
                unstable_entry = it.deref();
            }
            it.inc();
        }
        if !unstable_entry.is_null() {}
        true
    }

    #[inline]
    pub unsafe fn value_equals(a: MockNodeInfo, b: MockNodeInfo) -> bool { a.eq(b) }
}

impl KnaMap_2<u32, MockAvailableExpression, 4, 5> {
    #[inline]
    pub unsafe fn can_skip_shared_range(
        first: Ptr<pair<u32, MockAvailableExpression>>,
        last: Ptr<pair<u32, MockAvailableExpression>>,
        merge: Ptr<KnaMapTestDestructivelyMergeWithNodeInfoAndAvailableExpressionFlavorsTestTestBodyClosure_3>,
    ) -> bool {
        let mut it = first;
        while it != last {
            let temp_val = it.second;
            if !merge.call(it.first.p(), temp_val, it.second) {
                return false;
            }
            it = it.add(1);
        }
        true
    }

    #[inline]
    pub unsafe fn can_skip_shared_range_u32(
        first: Ptr<pair<u32, MockAvailableExpression>>,
        last: Ptr<pair<u32, MockAvailableExpression>>,
        merge: Ptr<KnaMapTestDestructivelyMergeWithNodeInfoAndAvailableExpressionFlavorsTestTestBodyClosure_4>,
    ) -> bool {
        let mut it = first;
        while it != last {
            let temp_val = it.second;
            if !merge.call(it.first.p(), temp_val, it.second) {
                return false;
            }
            it = it.add(1);
        }
        true
    }

    #[inline]
    pub unsafe fn can_skip_shared_range_const_iterator_u32(
        first: KnaMapConstIteratorMockAvailableExpression,
        last: KnaMapConstIteratorMockAvailableExpression,
        merge: Ptr<KnaMapTestDestructivelyMergeWithNodeInfoAndAvailableExpressionFlavorsTestTestBodyClosure_3>,
    ) -> bool {
        let it = first;
        while it.ne(last.p()) {
            let temp_val = it.arrow().second;
            if !merge.call(it.arrow().first.p(), temp_val, it.arrow().second) {
                return false;
            }
            it.inc();
        }
        true
    }

    #[inline]
    pub unsafe fn can_skip_shared_range_const_iterator_u32_2(
        first: KnaMapConstIteratorMockAvailableExpression,
        last: KnaMapConstIteratorMockAvailableExpression,
        merge: Ptr<KnaMapTestDestructivelyMergeWithNodeInfoAndAvailableExpressionFlavorsTestTestBodyClosure_4>,
    ) -> bool {
        let it = first;
        while it.ne(last.p()) {
            let temp_val = it.arrow().second;
            if !merge.call(it.arrow().first.p(), temp_val, it.arrow().second) {
                return false;
            }
            it.inc();
        }
        true
    }

    #[inline]
    pub unsafe fn value_equals(a: MockAvailableExpression, b: MockAvailableExpression) -> bool { a.eq(b) }

    #[inline]
    pub unsafe fn find_child_index(node: Ptr<InternalNode<u32, MockAvailableExpression, 4, 5>>, k: Ptr<u32>) -> usize {
        let mut i: usize = 0;
        let count = node.num_keys as usize;
        let keys = node.keys();
        while i < count && *k >= *keys.add(i) {
            i += 1;
        }
        i
    }

    #[inline]
    pub unsafe fn lower_bound(leaf: Ptr<LeafNode_2<u32, MockAvailableExpression, 4>>, k: Ptr<u32>) -> usize {
        let mut i: usize = 0;
        let count = leaf.num_keys as usize;
        let entries = leaf.entries();
        while i < count && entries.add(i).first < *k {
            i += 1;
        }
        i
    }

    #[inline]
    pub unsafe fn find_const_iterator(&self, k: Ptr<u32>) -> KnaMapConstIteratorMockAvailableExpression {
        if self.root.is_null() {
            rt::local!(v = KnaMapConstIteratorMockAvailableExpression::construct());
            return *v;
        }
        let mut curr = self.root;
        while !curr.is_leaf {
            let internal = curr.cast::<InternalNode<u32, MockAvailableExpression, 4, 5>>();
            curr = *internal
                .children
                .p()
                .cast::<Ptr<TreeNodeBase<u32, MockAvailableExpression, 4>>>()
                .add(Self::find_child_index(internal, k));
        }
        let leaf = curr.cast::<LeafNode_2<u32, MockAvailableExpression, 4>>();
        let pos = Self::lower_bound(leaf, k);
        if pos < leaf.num_keys as usize && *leaf.key(pos) == *k {
            rt::local!(v = KnaMapConstIteratorMockAvailableExpression::construct_with_leaf(leaf, pos as u16));
            return *v;
        }
        rt::local!(v = KnaMapConstIteratorMockAvailableExpression::construct());
        *v
    }

    #[inline]
    pub unsafe fn insert_impl(&self, k: Ptr<u32>) -> pair<Ptr<pair<u32, MockAvailableExpression>>, bool> {
        if self.root.is_null() {
            let mut leaf = self.alloc_leaf();
            let res = Self::insert_into_non_full_leaf(leaf, 0, k);
            self.m().root = leaf.cast();
            self.m().size = 1;
            return pair::with_u1(res, true);
        }
        rt::local!(path, [PathEntry<u32, MockAvailableExpression, 4, 5>; MAX_DEPTH]);
        let mut depth: usize = 0;
        let mut curr = self.root;
        while !curr.is_leaf {
            let internal = curr.cast::<InternalNode<u32, MockAvailableExpression, 4, 5>>();
            let idx = Self::find_child_index(internal, k);
            // DCHECK_LT(depth, MAX_DEPTH);
            *path.cast::<PathEntry<u32, MockAvailableExpression, 4, 5>>().add(depth).m() =
                PathEntry::<u32, MockAvailableExpression, 4, 5> {
                    parent: internal,
                    child_idx: idx as u16,
                    _of: PhantomData,
                };
            depth = depth.wrapping_add(1);
            curr = *internal.children.p().cast::<Ptr<TreeNodeBase<u32, MockAvailableExpression, 4>>>().add(idx);
        }
        let mut leaf = curr.cast::<LeafNode_2<u32, MockAvailableExpression, 4>>();
        let pos = Self::lower_bound(leaf, k);
        leaf = self.unshare_path_to_leaf(path.cast(), depth, leaf);
        if pos < leaf.num_keys as usize && *leaf.key(pos) == *k {
            return pair::with_u1(leaf.entries_mut().add(pos), false);
        }
        self.m().size = self.size.wrapping_add(1);
        if leaf.num_keys < 4 {
            return pair::with_u1(Self::insert_into_non_full_leaf(leaf, pos, k), true);
        }
        // Split full leaf into `leaf` (left) and `right`.
        let right = self.alloc_leaf();
        let left_entries = leaf.entries_mut();
        let right_entries = right.entries_mut();
        let inserted_ptr: Ptr<pair<u32, MockAvailableExpression>> = if pos <= MIN_KEYS {
            for i in 0..MIN_KEYS {
                rt::new_at(right_entries.add(i), *left_entries.add(MIN_KEYS.wrapping_add(i)));
            }
            right.m().num_keys = MIN_KEYS as u16;
            leaf.m().num_keys = MIN_KEYS as u16;
            Self::insert_into_non_full_leaf(leaf, pos, k)
        } else {
            let split = MIN_KEYS + 1;
            let right_initial: usize = 4 - (MIN_KEYS + 1);
            for i in 0..right_initial {
                rt::new_at(right_entries.add(i), *left_entries.add(split.wrapping_add(i)));
            }
            leaf.m().num_keys = split as u16;
            right.m().num_keys = right_initial as u16;
            Self::insert_into_non_full_leaf(right, pos.wrapping_sub(split), k)
        };
        let mut up_key = *right.key(0);
        let mut up_child = right.cast::<TreeNodeBase<u32, MockAvailableExpression, 4>>();
        let mut d = (depth as i32).wrapping_sub(1);
        while d >= 0 {
            {
                let parent = path.cast::<PathEntry<u32, MockAvailableExpression, 4, 5>>().offset(d as isize).parent;
                let idx =
                    path.cast::<PathEntry<u32, MockAvailableExpression, 4, 5>>().offset(d as isize).child_idx as usize;
                let p_count = parent.num_keys as usize;
                if p_count < 4 {
                    let p_keys = parent.keys_mut();
                    let mut i = p_count;
                    while i > idx {
                        Self::set_key(parent, i, *p_keys.add(i - 1));
                        *parent
                            .children
                            .p()
                            .cast::<Ptr<TreeNodeBase<u32, MockAvailableExpression, 4>>>()
                            .add(i.wrapping_add(1))
                            .m() =
                            *parent.children.p().cast::<Ptr<TreeNodeBase<u32, MockAvailableExpression, 4>>>().add(i);
                        i -= 1;
                    }
                    Self::set_key(parent, idx, up_key);
                    *parent
                        .children
                        .p()
                        .cast::<Ptr<TreeNodeBase<u32, MockAvailableExpression, 4>>>()
                        .add(idx + 1)
                        .m() = up_child;
                    parent.m().num_keys = (p_count + 1) as u16;
                    return pair::with_u1(inserted_ptr, true);
                }
                // Split full InternalNode `parent`.
                rt::local!(tmp_keys_buf, rt::Align4<[i8; 20]>);
                let tmp_keys = launder::<u32>((*tmp_keys_buf).0.p().cast());
                rt::local!(tmp_children, [Ptr<TreeNodeBase<u32, MockAvailableExpression, 4>>; 6]);
                let p_keys = parent.keys_mut();
                for i in 0..idx {
                    rt::new_at(tmp_keys.add(i), *p_keys.add(i));
                    *tmp_children.cast::<Ptr<TreeNodeBase<u32, MockAvailableExpression, 4>>>().add(i).m() =
                        *parent.children.p().cast::<Ptr<TreeNodeBase<u32, MockAvailableExpression, 4>>>().add(i);
                }
                *tmp_children.cast::<Ptr<TreeNodeBase<u32, MockAvailableExpression, 4>>>().add(idx).m() =
                    *parent.children.p().cast::<Ptr<TreeNodeBase<u32, MockAvailableExpression, 4>>>().add(idx);
                rt::new_at(tmp_keys.add(idx), up_key);
                *tmp_children.cast::<Ptr<TreeNodeBase<u32, MockAvailableExpression, 4>>>().add(idx + 1).m() = up_child;
                for i in idx..4 {
                    rt::new_at(tmp_keys.add(i + 1), *p_keys.add(i));
                    *tmp_children
                        .cast::<Ptr<TreeNodeBase<u32, MockAvailableExpression, 4>>>()
                        .add(i.wrapping_add(2))
                        .m() =
                        *parent.children.p().cast::<Ptr<TreeNodeBase<u32, MockAvailableExpression, 4>>>().add(i + 1);
                }
                parent.m().num_keys = MIN_KEYS as u16;
                for i in 0..MIN_KEYS {
                    Self::set_key(parent, i, *tmp_keys.add(i));
                    *parent.children.p().cast::<Ptr<TreeNodeBase<u32, MockAvailableExpression, 4>>>().add(i).m() =
                        *tmp_children.cast::<Ptr<TreeNodeBase<u32, MockAvailableExpression, 4>>>().add(i);
                }
                parent.m().children[MIN_KEYS] = tmp_children[MIN_KEYS];
                let right_internal = self.alloc_internal();
                right_internal.m().num_keys = MIN_KEYS as u16;
                for i in 0..MIN_KEYS {
                    Self::set_key(right_internal, i, *tmp_keys.add((MIN_KEYS + 1).wrapping_add(i)));
                    *right_internal
                        .children
                        .p()
                        .cast::<Ptr<TreeNodeBase<u32, MockAvailableExpression, 4>>>()
                        .add(i)
                        .m() = *tmp_children
                        .cast::<Ptr<TreeNodeBase<u32, MockAvailableExpression, 4>>>()
                        .add((MIN_KEYS + 1).wrapping_add(i));
                }
                right_internal.m().children[MIN_KEYS] = tmp_children[4 + 1];
                up_key = *tmp_keys.add(MIN_KEYS);
                up_child = right_internal.cast();
            }
            d -= 1;
        }
        check_lt!(depth.wrapping_add(1));
        let new_root = self.alloc_internal();
        new_root.m().num_keys = 1;
        Self::set_key(new_root, 0, up_key);
        new_root.m().children[0] = self.root;
        new_root.m().children[1] = up_child;
        self.m().root = new_root.cast();
        pair::with_u1(inserted_ptr, true)
    }
}
