// Copyright 2026 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/maglev/maglev-kna-map.h

use std::marker::PhantomData;
use crate::lib::compare::{CmpUnspecifiedParam, lt_strong_ordering_2};
use crate::lib::new::launder;
use crate::lib::tuple::tuple_3;
use crate::lib::utility::{PairKnaMapIterator_3, PairPropertyKey, PairValueNodeTuple, cmp, eq, pair};
use crate::src::base::logging::check_lt;
use crate::src::base::small_vector::{SmallVector, SmallVectorLeafNode_3, SmallVectorLeafNode_4};
use crate::src::copies::lib::tuple::{cmp_value_node, eq_value_node};
use crate::src::flags::flags::V8_FLAGS;
use crate::src::maglev::maglev_ir::{PropertyKey, ValueNode};
use crate::src::maglev::maglev_kna_map::{
    DefaultMergeFunc, EraseClosure, InternalNode, InternalNodePropertyKey, InternalNodeValueNodePair,
    InternalNodeValueNodeTuple, KnaMap, KnaMapConstIteratorAvailableExpression, KnaMapConstIteratorNodeInfo,
    KnaMapConstIteratorValueNode, KnaMapConstIteratorValueNodeKnaMap, KnaMapConstIteratorValueNodePair,
    KnaMapConstIteratorValueNodeTuple, KnaMapDestructivelyMergeWithClosureAvailableExpression,
    KnaMapDestructivelyMergeWithClosureAvailableExpression_2, KnaMapDestructivelyMergeWithClosureNodeInfo,
    KnaMapDestructivelyMergeWithClosureValueNodeDefaultMergeFunc,
    KnaMapDestructivelyMergeWithClosureValueNodeDefaultMergeFuncPair,
    KnaMapDestructivelyMergeWithClosureValueNodeDefaultMergeFuncPair_2,
    KnaMapDestructivelyMergeWithClosureValueNodeDefaultMergeFuncTuple,
    KnaMapDestructivelyMergeWithClosureValueNodeDefaultMergeFuncTuple_2,
    KnaMapDestructivelyMergeWithClosureValueNodeDefaultMergeFunc_2,
    KnaMapDestructivelyMergeWithClosureValueNodeKnaMapMergeClosure,
    KnaMapDestructivelyMergeWithClosureValueNodeKnaMapMergeForLoopClosureMergeForLoopClosure,
    KnaMapDestructivelyMergeWithClosureValueNodeKnaMapMergeForLoopClosureMergeForLoopClosure_2,
    KnaMapDestructivelyMergeWithClosureValueNodeKnaMapMergeForLoopClosureMergeForLoopClosure_3,
    KnaMapDestructivelyMergeWithClosureValueNodeKnaMapMergeForLoopClosureNeverKeepLhsOnly,
    KnaMapDestructivelyMergeWithClosureValueNodeMergeForLoopClosure,
    KnaMapDestructivelyMergeWithClosureValueNodeMergeForLoopClosureRef,
    KnaMapDestructivelyMergeWithClosureValueNodeMergeForLoopClosureRef_2,
    KnaMapDestructivelyMergeWithClosureValueNodeMergeForLoopClosureRef_3,
    KnaMapDestructivelyMergeWithClosureValueNodeMergeForLoopClosureTuple,
    KnaMapDestructivelyMergeWithClosureValueNodeMergeForLoopClosureTuple_2, KnaMapIterator, KnaMapPoolValueNode,
    KnaMapPropertyKey, KnaMapValueNodePair, KnaMapValueNodeTuple, LeafNode, LeafNodePropertyKey, NeverKeepLhsOnly,
    PathEntry, PathEntryPropertyKey, PathEntryValueNodePair, PathEntryValueNodeTuple, TreeNodeBase,
    TreeNodeBasePropertyKey,
};
use crate::src::maglev::maglev_known_node_aspects::{
    AvailableExpression, IsCompatibleWithLoopHeaderClosure, KnownNodeAspectsClosure, KnownNodeAspectsMergeClosure,
    KnownNodeAspectsMergeClosure_2, KnownNodeAspectsMergeForLoopClosure, KnownNodeAspectsMergeForLoopClosure_2,
    KnownNodeAspectsMergeForLoopClosure_3, KnownNodeAspectsMergeForLoopClosure_4, MaybeEmptyAspectIncludesClosure,
    MaybeNullAspectIncludesClosure, NodeInfo, RemapLoopHeaderPhisClosure, UnwrapIdentitiesAndPhisInKeysClosure,
};
use rt::offset_of;
use rt::{Place as _, Ptr, Text as _};

rt::leads!(KnaMapConstIteratorValueNodePair => pair<pair<Ptr<ValueNode>, Ptr<ValueNode>>, Ptr<ValueNode>>, |this| this.arrow());

rt::leads!(KnaMapConstIteratorValueNodeTuple => pair<tuple_3<Ptr<ValueNode>>, Ptr<ValueNode>>, |this| this.arrow());

rt::leads!(KnaMapConstIteratorAvailableExpression => pair<u32, AvailableExpression>, |this| this.arrow());

rt::leads!(KnaMapConstIteratorValueNodeKnaMap => PairPropertyKey, |this| this.arrow());

rt::leads!(KnaMapConstIteratorNodeInfo => pair<Ptr<ValueNode>, NodeInfo>, |this| this.arrow());

rt::leads!(KnaMapConstIteratorValueNode => pair<Ptr<ValueNode>, Ptr<ValueNode>>, |this| this.arrow());

pub const MIN_KEYS: usize = 8 / 2;

pub const MAX_CHILDREN: usize = 8 + 1;

/// With MIN_KEYS >= 2 (minimum internal branching factor >= 3, or 5 for
/// MAX_KEYS = 8), depth 12 supports > 4 * 5^12 (> 9e8) entries, far exceeding
/// any Maglev compilation unit.
pub const MAX_DEPTH: usize = 12;

impl KnaMap<Ptr<ValueNode>, NodeInfo, 8, 9> {
    #[inline]
    pub unsafe fn construct(&self, other: Ptr<Self>, mutate: Ptr<KnownNodeAspectsClosure>) {
        let made = Self::new_copy(other);
        rt::copy_bytes(self.p().cast::<u8>(), made.p().cast::<u8>(), offset_of!(Self, size) + size_of::<u32>());
        self.mutate_values_2(mutate);
    }

    #[inline]
    pub unsafe fn try_emplace_value_node(
        &self,
        k: Ptr<Ptr<ValueNode>>,
    ) -> pair<KnaMapIterator<Ptr<ValueNode>, NodeInfo>, bool> {
        let pair { first: ptr, second: inserted } = self.insert_impl(k);
        pair::with_u1(<KnaMapIterator<Ptr<ValueNode>, NodeInfo>>::new(ptr), inserted)
    }

    /// Rebuilds the map by applying `remap_key(const Key&)` to each key. If
    /// multiple keys map to the same normalized key, `combine(Value& dst, const
    /// Value& src)` merges subsequent colliding values into the first inserted
    /// value (visited in ascending original-key order).
    #[inline]
    pub unsafe fn remap_keys_with_combine(
        &self,
        remap_key: Ptr<UnwrapIdentitiesAndPhisInKeysClosure>,
        combine: impl Fn(Ptr<NodeInfo>, Ptr<NodeInfo>) + Copy,
    ) {
        if self.root.is_null() {
            return;
        }
        let mut any_changed = false;
        let begin = self.begin();
        let end = self.end();
        while begin.ne(end.p()) {
            let parts = begin.deref();
            let k = parts.first.p();
            if remap_key.call(*k) != *k {
                any_changed = true;
                break;
            }
            begin.inc();
        }
        if !any_changed {
            return;
        }
        rt::scoped!(Self, remapped = Self::new(self.pool));
        let begin_2 = self.begin();
        let end_2 = self.end();
        while begin_2.ne(end_2.p()) {
            let parts = begin_2.deref();
            let k = parts.first.p();
            let v = parts.second.p();
            let pair { first: it, second: inserted } =
                remapped.try_emplace::<_, NodeInfo>(Ptr::to(&mut remap_key.call(*k)), v);
            if !inserted {
                combine(it.second.p(), v);
            }
            begin_2.inc();
        }
        self.assign_move(remapped.p());
    }

    /// Returns true iff every entry `(k, a_val)` in `*this` (excluding entries
    /// where `is_empty(a_val)` is true) has a matching key `k` in `bs` with
    /// `compare(a_val, b_val)` returning true. Requires `compare(v, v) == true`
    /// (reflexivity) so shared subtrees and leaves can be skipped in O(1).
    #[inline]
    pub unsafe fn includes(
        &self,
        bs: Ptr<Self>,
        compare: Option<unsafe fn(*const NodeInfo, *const NodeInfo) -> bool>,
        is_empty: Option<unsafe fn(*const NodeInfo) -> bool>,
    ) -> bool {
        if self.is_shared_with(bs) {
            return true;
        }
        let a = self.begin();
        let b = bs.begin();
        while a.ne(Ptr::to(&mut self.end())) {
            if b.ne(Ptr::to(&mut bs.end()))
                && a.current_leaf() == b.current_leaf()
                && a.current_index() == b.current_index()
            {
                a.skip_current_leaf();
                b.skip_current_leaf();
                continue;
            }
            if rt::known(is_empty)(a.arrow().second.p().raw()) {
                a.inc();
                continue;
            }
            if b.eq(Ptr::to(&mut bs.end())) {
                return false;
            }
            while b.arrow().first < a.arrow().first {
                b.inc();
                if b.eq(Ptr::to(&mut bs.end())) {
                    return false;
                }
            }
            if a.arrow().first != b.arrow().first {
                return false;
            }
            if !rt::known(compare)(a.arrow().second.p().raw(), b.arrow().second.p().raw()) {
                return false;
            }
            a.inc();
            b.inc();
        }
        true
    }

    /// LINT.IfChange(KnaMergeSkipShared)
    #[inline]
    pub unsafe fn can_skip_shared_range_value_node_value_node(
        first: Ptr<pair<Ptr<ValueNode>, NodeInfo>>,
        last: Ptr<pair<Ptr<ValueNode>, NodeInfo>>,
        merge: Ptr<KnownNodeAspectsMergeClosure>,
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
        let mut unstable_entry: Ptr<pair<Ptr<ValueNode>, NodeInfo>> = Ptr::null();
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
            merge.call(unstable_entry.first, temp_val.p(), unstable_entry.second.p());
        }
        true
    }

    #[inline]
    pub unsafe fn can_skip_shared_range_value_node_const_iterator(
        first: KnaMapConstIteratorNodeInfo,
        last: KnaMapConstIteratorNodeInfo,
        merge: Ptr<KnownNodeAspectsMergeClosure>,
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
        let mut unstable_entry: Ptr<pair<Ptr<ValueNode>, NodeInfo>> = Ptr::null();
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
            merge.call(unstable_entry.first, temp_val.p(), unstable_entry.second.p());
        }
        true
    }

    // LINT.ThenChange(maglev-known-node-aspects.cc:KnaMergeSkipShared)

    /// Tests whether a tentatively mutated copy `a` (initialized from `b`) is
    /// identical to `b`, allowing `erase_if`, `mutate_values`, and
    /// `DestructivelyMergeWith` to avoid unsharing a leaf when a callback leaves
    /// the value unchanged.
    #[inline]
    pub unsafe fn value_equals(a: Ptr<NodeInfo>, b: Ptr<NodeInfo>) -> bool { (*a).eq(b) }

    #[inline]
    pub unsafe fn find_mutable_entry(&self, k: Ptr<Ptr<ValueNode>>) -> Ptr<pair<Ptr<ValueNode>, NodeInfo>> {
        if self.root.is_null() {
            return Ptr::null();
        }
        rt::local!(path, [PathEntry<Ptr<ValueNode>, NodeInfo, 8, 9>; MAX_DEPTH]);
        let mut depth: usize = 0;
        let mut curr = self.root;
        while !curr.is_leaf {
            let internal = curr.cast::<InternalNode<Ptr<ValueNode>, NodeInfo, 8, 9>>();
            let idx = Self::find_child_index(internal, k);
            // DCHECK_LT(depth, MAX_DEPTH);
            *path.cast::<PathEntry<Ptr<ValueNode>, NodeInfo, 8, 9>>().add(depth).m() =
                PathEntry::<Ptr<ValueNode>, NodeInfo, 8, 9> {
                    parent: internal,
                    child_idx: idx as u16,
                    _of: PhantomData,
                };
            depth = depth.wrapping_add(1);
            curr = *internal.children.p().cast::<Ptr<TreeNodeBase<Ptr<ValueNode>, NodeInfo>>>().add(idx);
        }
        let mut leaf = curr.cast::<LeafNode<Ptr<ValueNode>, NodeInfo>>();
        let pos = Self::lower_bound(leaf, k);
        if pos == leaf.num_keys as usize || *leaf.key(pos) != *k {
            return Ptr::null();
        }
        leaf = self.unshare_path_to_leaf(path.cast(), depth, leaf);
        leaf.entries_mut().add(pos)
    }

    #[inline]
    pub unsafe fn mutate_values_rec_known_node_aspects_closure(
        &self,
        curr: Ptr<TreeNodeBase<Ptr<ValueNode>, NodeInfo>>,
        path: Ptr<PathEntry<Ptr<ValueNode>, NodeInfo, 8, 9>>,
        depth: usize,
        mut path_unshared: bool,
        fn_: Ptr<KnownNodeAspectsClosure>,
    ) {
        if curr.is_leaf {
            let mut leaf = curr.cast::<LeafNode<Ptr<ValueNode>, NodeInfo>>();
            let mut unshared = path_unshared && leaf.ref_count == 1;
            let mut i: usize = 0;
            let n = leaf.num_keys as usize;
            while i < n {
                'next: {
                    if !unshared {
                        let mut temp_val = *leaf.value(i);
                        fn_.call(*leaf.key(i), temp_val.p());
                        if Self::value_equals(temp_val.p(), leaf.value(i)) {
                            break 'next;
                        }
                        leaf = self.unshare_path_to_leaf(path, depth, leaf);
                        unshared = true;
                        *leaf.value(i).m() = temp_val;
                        break 'next;
                    }
                    fn_.call(*leaf.key(i), leaf.value(i));
                }
                i += 1;
            }
            return;
        }
        // DCHECK_LT(depth, MAX_DEPTH);
        let mut internal = curr.cast::<InternalNode<Ptr<ValueNode>, NodeInfo, 8, 9>>();
        let count = internal.num_keys as usize;
        let mut i: usize = 0;
        while i <= count {
            *path.add(depth).m() =
                PathEntry::<Ptr<ValueNode>, NodeInfo, 8, 9> { parent: internal, child_idx: i as u16, _of: PhantomData };
            self.mutate_values_rec_known_node_aspects_closure(
                *internal.children.p().cast::<Ptr<TreeNodeBase<Ptr<ValueNode>, NodeInfo>>>().add(i),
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

impl KnaMap<Ptr<ValueNode>, Ptr<ValueNode>, 8, 9> {
    #[inline]
    pub unsafe fn new_move(other: Ptr<Self>) -> Self {
        let this = Self { root: other.root, pool: other.pool, size: other.size };
        other.m().root = Ptr::null();
        other.m().size = 0;
        this
    }

    #[inline]
    pub unsafe fn remap_keys_with_combine(
        &self,
        remap_key: Ptr<UnwrapIdentitiesAndPhisInKeysClosure>,
        combine: impl Fn(Ptr<Ptr<ValueNode>>, Ptr<ValueNode>) + Copy,
    ) {
        if self.root.is_null() {
            return;
        }
        let mut any_changed = false;
        let begin = self.begin();
        let end = self.end();
        while begin.ne(end.p()) {
            let parts = begin.deref();
            let k = parts.first.p();
            if remap_key.call(*k) != *k {
                any_changed = true;
                break;
            }
            begin.inc();
        }
        if !any_changed {
            return;
        }
        rt::scoped!(Self, remapped = Self::new(self.pool));
        let begin_2 = self.begin();
        let end_2 = self.end();
        while begin_2.ne(end_2.p()) {
            let parts = begin_2.deref();
            let k = parts.first.p();
            let v = parts.second.p();
            let pair { first: it, second: inserted } =
                remapped.try_emplace::<_, Ptr<ValueNode>>(Ptr::to(&mut remap_key.call(*k)), v);
            if !inserted {
                combine(it.second.p(), *v);
            }
            begin_2.inc();
        }
        self.assign_move(remapped.p());
    }

    #[inline]
    pub unsafe fn remap_keys_with_combine_remap_loop_header_phis_closure(
        &self,
        remap_key: Ptr<RemapLoopHeaderPhisClosure>,
        combine: impl Fn(Ptr<Ptr<ValueNode>>, Ptr<ValueNode>) + Copy,
    ) {
        if self.root.is_null() {
            return;
        }
        let mut any_changed = false;
        let begin = self.begin();
        let end = self.end();
        while begin.ne(end.p()) {
            let parts = begin.deref();
            let k = parts.first.p();
            if remap_key.call(*k) != *k {
                any_changed = true;
                break;
            }
            begin.inc();
        }
        if !any_changed {
            return;
        }
        rt::scoped!(Self, remapped = Self::new(self.pool));
        let begin_2 = self.begin();
        let end_2 = self.end();
        while begin_2.ne(end_2.p()) {
            let parts = begin_2.deref();
            let k = parts.first.p();
            let v = parts.second.p();
            let pair { first: it, second: inserted } =
                remapped.try_emplace::<_, Ptr<ValueNode>>(Ptr::to(&mut remap_key.call(*k)), v);
            if !inserted {
                combine(it.second.p(), *v);
            }
            begin_2.inc();
        }
        self.assign_move(remapped.p());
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
    pub unsafe fn destructively_merge_with_merge_for_loop_closure(
        &self,
        rhs: Ptr<Self>,
        merge: Ptr<KnownNodeAspectsMergeForLoopClosure_3>,
        keep_lhs_only: Ptr<KnownNodeAspectsMergeForLoopClosure_2>,
    ) {
        // DCHECK_NE(this, &rhs);
        // DCHECK_EQ(pool->zone, rhs.pool->zone);
        if self.root.is_null() {
            return;
        }
        if rhs.root.is_null() {
            self.erase_if(Ptr::to(&mut KnaMapDestructivelyMergeWithClosureValueNodeMergeForLoopClosureRef {
                keep_lhs_only,
                _of: PhantomData,
            }));
            return;
        }
        if self.is_shared_with(rhs) && Self::can_skip_shared_range::<false, _, _>(self.begin(), self.end(), merge) {
            return;
        }
        let mut rhs_it = rhs.begin();
        let mut rhs_end = rhs.end();
        let mut eval_entry =
            KnaMapDestructivelyMergeWithClosureValueNodeMergeForLoopClosureRef_2 { merge, _of: PhantomData };
        let process_leaf = KnaMapDestructivelyMergeWithClosureValueNodeMergeForLoopClosureRef_3 {
            rhs_it: rhs_it.p(),
            rhs_end: rhs_end.p(),
            eval_entry: eval_entry.p(),
            keep_lhs_only,
            _of: PhantomData,
        };
        if self.root.is_leaf {
            let mut leaf = self.root.cast::<LeafNode<Ptr<ValueNode>, Ptr<ValueNode>>>();
            let old_count = leaf.num_keys as usize;
            let write_idx = process_leaf.call(
                leaf.p(),
                leaf.ref_count == 1,
                move |l: Ptr<Ptr<LeafNode<Ptr<ValueNode>, Ptr<ValueNode>>>>| {
                    *l.m() = self.unshare_leaf(*l);
                    self.m().root = (*l).cast();
                },
            );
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
        rt::object!(
            SmallVector<Ptr<LeafNode<Ptr<ValueNode>, Ptr<ValueNode>>>, 64>,
            old_leaves = <SmallVector<Ptr<LeafNode<Ptr<ValueNode>, Ptr<ValueNode>>>, 64>>::construct()
        );
        Self::collect_leaves(self.root, old_leaves);
        rt::object!(
            SmallVector<Ptr<LeafNode<Ptr<ValueNode>, Ptr<ValueNode>>>, 64>,
            out_leaves = <SmallVector<Ptr<LeafNode<Ptr<ValueNode>, Ptr<ValueNode>>>, 64>>::construct()
        );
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
                    && Self::can_skip_shared_range::<false, _, _>(
                        leaf.entries_mut(),
                        leaf.entries_mut().add(old_count),
                        merge,
                    )
                {
                    // DCHECK_EQ(rhs_it.current_index(), 0);
                    rhs_it.skip_current_leaf();
                    new_total_size = new_total_size.wrapping_add(old_count);
                    if tree_detached {
                        self.append_or_coalesce_leaf(out_leaves, leaf);
                    }
                    break 'next;
                }
                let write_idx = process_leaf.call(
                    leaf.p(),
                    tree_detached && leaf.ref_count == 1,
                    move |l: Ptr<Ptr<LeafNode<Ptr<ValueNode>, Ptr<ValueNode>>>>| {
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
                    self.append_or_coalesce_leaf(out_leaves, leaf);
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
        let mut eval_entry = KnaMapDestructivelyMergeWithClosureValueNodeDefaultMergeFunc { merge, _of: PhantomData };
        let process_leaf = KnaMapDestructivelyMergeWithClosureValueNodeDefaultMergeFunc_2 {
            rhs_it: rhs_it.p(),
            rhs_end: rhs_end.p(),
            eval_entry: eval_entry.p(),
            keep_lhs_only,
            _of: PhantomData,
        };
        if self.root.is_leaf {
            let mut leaf = self.root.cast::<LeafNode<Ptr<ValueNode>, Ptr<ValueNode>>>();
            let old_count = leaf.num_keys as usize;
            let write_idx = process_leaf.call(
                leaf.p(),
                leaf.ref_count == 1,
                move |l: Ptr<Ptr<LeafNode<Ptr<ValueNode>, Ptr<ValueNode>>>>| {
                    *l.m() = self.unshare_leaf(*l);
                    self.m().root = (*l).cast();
                },
            );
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
        rt::object!(
            SmallVector<Ptr<LeafNode<Ptr<ValueNode>, Ptr<ValueNode>>>, 64>,
            old_leaves = <SmallVector<Ptr<LeafNode<Ptr<ValueNode>, Ptr<ValueNode>>>, 64>>::construct()
        );
        Self::collect_leaves(self.root, old_leaves);
        rt::object!(
            SmallVector<Ptr<LeafNode<Ptr<ValueNode>, Ptr<ValueNode>>>, 64>,
            out_leaves = <SmallVector<Ptr<LeafNode<Ptr<ValueNode>, Ptr<ValueNode>>>, 64>>::construct()
        );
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
                        self.append_or_coalesce_leaf(out_leaves, leaf);
                    }
                    break 'next;
                }
                let write_idx = process_leaf.call(
                    leaf.p(),
                    tree_detached && leaf.ref_count == 1,
                    move |l: Ptr<Ptr<LeafNode<Ptr<ValueNode>, Ptr<ValueNode>>>>| {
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
                    self.append_or_coalesce_leaf(out_leaves, leaf);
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
    pub unsafe fn includes(
        &self,
        bs: Ptr<Self>,
        compare: Option<unsafe fn(*mut ValueNode, *mut ValueNode) -> bool>,
    ) -> bool {
        if self.is_shared_with(bs) {
            return true;
        }
        let a = self.begin();
        let b = bs.begin();
        while a.ne(Ptr::to(&mut self.end())) {
            if b.ne(Ptr::to(&mut bs.end()))
                && a.current_leaf() == b.current_leaf()
                && a.current_index() == b.current_index()
            {
                a.skip_current_leaf();
                b.skip_current_leaf();
                continue;
            }
            if b.eq(Ptr::to(&mut bs.end())) {
                return false;
            }
            while b.arrow().first < a.arrow().first {
                b.inc();
                if b.eq(Ptr::to(&mut bs.end())) {
                    return false;
                }
            }
            if a.arrow().first != b.arrow().first {
                return false;
            }
            if !rt::known(compare)(a.arrow().second.raw(), b.arrow().second.raw()) {
                return false;
            }
            a.inc();
            b.inc();
        }
        true
    }
}

impl KnaMapValueNodePair {
    #[inline]
    pub unsafe fn size(&self) -> usize { self.size as usize }

    #[inline]
    pub unsafe fn destructively_merge_with(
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
        let mut eval_entry =
            KnaMapDestructivelyMergeWithClosureValueNodeDefaultMergeFuncPair { merge, _of: PhantomData };
        let process_leaf = KnaMapDestructivelyMergeWithClosureValueNodeDefaultMergeFuncPair_2 {
            rhs_it: rhs_it.p(),
            rhs_end: rhs_end.p(),
            eval_entry: eval_entry.p(),
            keep_lhs_only,
            _of: PhantomData,
        };
        if self.root.is_leaf {
            let mut leaf = self.root.cast::<LeafNode<pair<Ptr<ValueNode>, Ptr<ValueNode>>, Ptr<ValueNode>>>();
            let old_count = leaf.num_keys as usize;
            let write_idx = process_leaf.call(
                leaf.p(),
                leaf.ref_count == 1,
                move |l: Ptr<Ptr<LeafNode<pair<Ptr<ValueNode>, Ptr<ValueNode>>, Ptr<ValueNode>>>>| {
                    *l.m() = self.unshare_leaf(*l);
                    self.m().root = (*l).cast();
                },
            );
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
        rt::object!(old_leaves = SmallVectorLeafNode_3::construct());
        Self::collect_leaves(self.root, old_leaves);
        rt::object!(out_leaves = SmallVectorLeafNode_3::construct());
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
                while rhs_it.ne(rhs_end.p())
                    && lt_strong_ordering_2(cmp(rhs_it.arrow().first, *first_k), CmpUnspecifiedParam { _empty: 0 })
                {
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
                        self.append_or_coalesce_leaf(out_leaves, leaf);
                    }
                    break 'next;
                }
                let write_idx = process_leaf.call(
                    leaf.p(),
                    tree_detached && leaf.ref_count == 1,
                    move |l: Ptr<Ptr<LeafNode<pair<Ptr<ValueNode>, Ptr<ValueNode>>, Ptr<ValueNode>>>>| {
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
                    self.append_or_coalesce_leaf(out_leaves, leaf);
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
    pub unsafe fn find_child_index(
        node: Ptr<InternalNodeValueNodePair>,
        k: Ptr<pair<Ptr<ValueNode>, Ptr<ValueNode>>>,
    ) -> usize {
        let mut i: usize = 0;
        let count = node.num_keys as usize;
        let keys = node.keys();
        while i < count && !lt_strong_ordering_2(cmp(*k, *keys.add(i)), CmpUnspecifiedParam { _empty: 0 }) {
            i += 1;
        }
        i
    }

    #[inline]
    pub unsafe fn lower_bound(
        leaf: Ptr<LeafNode<pair<Ptr<ValueNode>, Ptr<ValueNode>>, Ptr<ValueNode>>>,
        k: Ptr<pair<Ptr<ValueNode>, Ptr<ValueNode>>>,
    ) -> usize {
        let mut i: usize = 0;
        let count = leaf.num_keys as usize;
        let entries = leaf.entries();
        while i < count && lt_strong_ordering_2(cmp(entries.add(i).first, *k), CmpUnspecifiedParam { _empty: 0 }) {
            i += 1;
        }
        i
    }

    #[inline]
    pub unsafe fn find_const_iterator(
        &self,
        k: Ptr<pair<Ptr<ValueNode>, Ptr<ValueNode>>>,
    ) -> KnaMapConstIteratorValueNodePair {
        if self.root.is_null() {
            rt::local!(v = KnaMapConstIteratorValueNodePair::construct());
            return *v;
        }
        let mut curr = self.root;
        while !curr.is_leaf {
            let internal = curr.cast::<InternalNodeValueNodePair>();
            curr = *internal
                .children
                .p()
                .cast::<Ptr<TreeNodeBase<pair<Ptr<ValueNode>, Ptr<ValueNode>>, Ptr<ValueNode>>>>()
                .add(Self::find_child_index(internal, k));
        }
        let leaf = curr.cast::<LeafNode<pair<Ptr<ValueNode>, Ptr<ValueNode>>, Ptr<ValueNode>>>();
        let pos = Self::lower_bound(leaf, k);
        if pos < leaf.num_keys as usize && eq(*leaf.key(pos), *k) {
            rt::local!(v = KnaMapConstIteratorValueNodePair::construct_with_leaf(leaf, pos as u16));
            return *v;
        }
        rt::local!(v = KnaMapConstIteratorValueNodePair::construct());
        *v
    }

    #[inline]
    pub unsafe fn find_mutable_entry(
        &self,
        k: Ptr<pair<Ptr<ValueNode>, Ptr<ValueNode>>>,
    ) -> Ptr<pair<pair<Ptr<ValueNode>, Ptr<ValueNode>>, Ptr<ValueNode>>> {
        if self.root.is_null() {
            return Ptr::null();
        }
        rt::local!(path, [PathEntryValueNodePair; MAX_DEPTH]);
        let mut depth: usize = 0;
        let mut curr = self.root;
        while !curr.is_leaf {
            let internal = curr.cast::<InternalNodeValueNodePair>();
            let idx = Self::find_child_index(internal, k);
            // DCHECK_LT(depth, MAX_DEPTH);
            *path.cast::<PathEntryValueNodePair>().add(depth).m() =
                PathEntryValueNodePair { parent: internal, child_idx: idx as u16, _of: PhantomData };
            depth = depth.wrapping_add(1);
            curr = *internal
                .children
                .p()
                .cast::<Ptr<TreeNodeBase<pair<Ptr<ValueNode>, Ptr<ValueNode>>, Ptr<ValueNode>>>>()
                .add(idx);
        }
        let mut leaf = curr.cast::<LeafNode<pair<Ptr<ValueNode>, Ptr<ValueNode>>, Ptr<ValueNode>>>();
        let pos = Self::lower_bound(leaf, k);
        if pos == leaf.num_keys as usize || !eq(*leaf.key(pos), *k) {
            return Ptr::null();
        }
        leaf = self.unshare_path_to_leaf(path.cast(), depth, leaf);
        leaf.entries_mut().add(pos)
    }
}

impl KnaMapValueNodeTuple {
    #[inline]
    pub unsafe fn insert(&self, entry: Ptr<pair<tuple_3<Ptr<ValueNode>>, Ptr<ValueNode>>>) -> PairKnaMapIterator_3 {
        let PairValueNodeTuple { first: ptr, second: inserted } =
            self.insert_impl_tuple(entry.first.p(), entry.second.p());
        PairKnaMapIterator_3::with_u1(<KnaMapIterator<tuple_3<Ptr<ValueNode>>, Ptr<ValueNode>>>::new(ptr), inserted)
    }

    #[inline]
    pub unsafe fn erase(&self, k: Ptr<tuple_3<Ptr<ValueNode>>>) -> usize {
        if self.root.is_null() {
            return 0;
        }
        rt::local!(path, [PathEntryValueNodeTuple; MAX_DEPTH]);
        let mut depth: usize = 0;
        let mut curr = self.root;
        while !curr.is_leaf {
            let internal = curr.cast::<InternalNodeValueNodeTuple>();
            let idx = Self::find_child_index(internal, k);
            // DCHECK_LT(depth, MAX_DEPTH);
            *path.cast::<PathEntryValueNodeTuple>().add(depth).m() =
                PathEntryValueNodeTuple { parent: internal, child_idx: idx as u16, _of: PhantomData };
            depth = depth.wrapping_add(1);
            curr = *internal.children.p().cast::<Ptr<TreeNodeBase<tuple_3<Ptr<ValueNode>>, Ptr<ValueNode>>>>().add(idx);
        }
        let mut leaf = curr.cast::<LeafNode<tuple_3<Ptr<ValueNode>>, Ptr<ValueNode>>>();
        let pos = Self::lower_bound(leaf, k);
        if pos == leaf.num_keys as usize || !eq_value_node(leaf.key(pos), k) {
            return 0;
        }
        if depth == 0 || leaf.num_keys as usize > MIN_KEYS {
            if depth == 0 && leaf.num_keys == 1 {
                self.release(self.root);
                self.m().root = Ptr::null();
                self.m().size = 0;
                return 1;
            }
            leaf = self.unshare_path_to_leaf(path.cast(), depth, leaf);
            let entries = leaf.entries_mut();
            let count = leaf.num_keys as usize;
            let mut i = pos;
            while i.wrapping_add(1) < count {
                entries.add(i).assign_move_value_node_tuple(entries.add(i.wrapping_add(1)));
                i = i.wrapping_add(1);
            }
            leaf.m().num_keys = count.wrapping_sub(1) as u16;
            self.m().size = self.size.wrapping_sub(1);
            return 1;
        }
        self.erase_if(Ptr::to(&mut EraseClosure::<tuple_3<Ptr<ValueNode>>, Ptr<ValueNode>, 8> { k, _of: PhantomData }))
    }

    #[inline]
    pub unsafe fn destructively_merge_with_i32(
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
        let mut eval_entry =
            KnaMapDestructivelyMergeWithClosureValueNodeDefaultMergeFuncTuple { merge, _of: PhantomData };
        let process_leaf = KnaMapDestructivelyMergeWithClosureValueNodeDefaultMergeFuncTuple_2 {
            rhs_it: rhs_it.p(),
            rhs_end: rhs_end.p(),
            eval_entry: eval_entry.p(),
            keep_lhs_only,
            _of: PhantomData,
        };
        if self.root.is_leaf {
            let mut leaf = self.root.cast::<LeafNode<tuple_3<Ptr<ValueNode>>, Ptr<ValueNode>>>();
            let old_count = leaf.num_keys as usize;
            let write_idx = process_leaf.call_2(
                leaf.p(),
                leaf.ref_count == 1,
                move |l: Ptr<Ptr<LeafNode<tuple_3<Ptr<ValueNode>>, Ptr<ValueNode>>>>| {
                    *l.m() = self.unshare_leaf(*l);
                    self.m().root = (*l).cast();
                },
            );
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
        rt::object!(old_leaves = SmallVectorLeafNode_4::construct());
        Self::collect_leaves(self.root, old_leaves);
        rt::object!(out_leaves = SmallVectorLeafNode_4::construct());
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
                while rhs_it.ne(rhs_end.p())
                    && lt_strong_ordering_2(
                        cmp_value_node(rhs_it.arrow().first.p(), first_k),
                        CmpUnspecifiedParam { _empty: 0 },
                    )
                {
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
                        self.append_or_coalesce_leaf(out_leaves, leaf);
                    }
                    break 'next;
                }
                let write_idx = process_leaf.call_2(
                    leaf.p(),
                    tree_detached && leaf.ref_count == 1,
                    move |l: Ptr<Ptr<LeafNode<tuple_3<Ptr<ValueNode>>, Ptr<ValueNode>>>>| {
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
                    self.append_or_coalesce_leaf(out_leaves, leaf);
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
    pub unsafe fn includes(
        &self,
        bs: Ptr<Self>,
        compare: Option<unsafe fn(*mut ValueNode, *mut ValueNode) -> bool>,
        is_empty: MaybeNullAspectIncludesClosure,
    ) -> bool {
        if self.is_shared_with(bs) {
            return true;
        }
        let a = self.begin();
        let b = bs.begin();
        while a.ne(Ptr::to(&mut self.end())) {
            if b.ne(Ptr::to(&mut bs.end()))
                && a.current_leaf() == b.current_leaf()
                && a.current_index() == b.current_index()
            {
                a.skip_current_leaf();
                b.skip_current_leaf();
                continue;
            }
            if is_empty.call(a.arrow().second) {
                a.inc();
                continue;
            }
            if b.eq(Ptr::to(&mut bs.end())) {
                return false;
            }
            while lt_strong_ordering_2(
                cmp_value_node(b.arrow().first.p(), a.arrow().first.p()),
                CmpUnspecifiedParam { _empty: 0 },
            ) {
                b.inc();
                if b.eq(Ptr::to(&mut bs.end())) {
                    return false;
                }
            }
            if !eq_value_node(a.arrow().first.p(), b.arrow().first.p()) {
                return false;
            }
            if !rt::known(compare)(a.arrow().second.raw(), b.arrow().second.raw()) {
                return false;
            }
            a.inc();
            b.inc();
        }
        true
    }

    #[inline]
    pub unsafe fn find_child_index(node: Ptr<InternalNodeValueNodeTuple>, k: Ptr<tuple_3<Ptr<ValueNode>>>) -> usize {
        let mut i: usize = 0;
        let count = node.num_keys as usize;
        let keys = node.keys();
        while i < count && !lt_strong_ordering_2(cmp_value_node(k, keys.add(i)), CmpUnspecifiedParam { _empty: 0 }) {
            i += 1;
        }
        i
    }

    #[inline]
    pub unsafe fn lower_bound(
        leaf: Ptr<LeafNode<tuple_3<Ptr<ValueNode>>, Ptr<ValueNode>>>,
        k: Ptr<tuple_3<Ptr<ValueNode>>>,
    ) -> usize {
        let mut i: usize = 0;
        let count = leaf.num_keys as usize;
        let entries = leaf.entries();
        while i < count
            && lt_strong_ordering_2(cmp_value_node(entries.add(i).first.p(), k), CmpUnspecifiedParam { _empty: 0 })
        {
            i += 1;
        }
        i
    }

    #[inline]
    pub unsafe fn find_const_iterator(&self, k: Ptr<tuple_3<Ptr<ValueNode>>>) -> KnaMapConstIteratorValueNodeTuple {
        if self.root.is_null() {
            rt::local!(v = KnaMapConstIteratorValueNodeTuple::construct());
            return *v;
        }
        let mut curr = self.root;
        while !curr.is_leaf {
            let internal = curr.cast::<InternalNodeValueNodeTuple>();
            curr = *internal
                .children
                .p()
                .cast::<Ptr<TreeNodeBase<tuple_3<Ptr<ValueNode>>, Ptr<ValueNode>>>>()
                .add(Self::find_child_index(internal, k));
        }
        let leaf = curr.cast::<LeafNode<tuple_3<Ptr<ValueNode>>, Ptr<ValueNode>>>();
        let pos = Self::lower_bound(leaf, k);
        if pos < leaf.num_keys as usize && eq_value_node(leaf.key(pos), k) {
            rt::local!(v = KnaMapConstIteratorValueNodeTuple::construct_with_leaf(leaf, pos as u16));
            return *v;
        }
        rt::local!(v = KnaMapConstIteratorValueNodeTuple::construct());
        *v
    }

    #[inline]
    pub unsafe fn find_mutable_entry(
        &self,
        k: Ptr<tuple_3<Ptr<ValueNode>>>,
    ) -> Ptr<pair<tuple_3<Ptr<ValueNode>>, Ptr<ValueNode>>> {
        if self.root.is_null() {
            return Ptr::null();
        }
        rt::local!(path, [PathEntryValueNodeTuple; MAX_DEPTH]);
        let mut depth: usize = 0;
        let mut curr = self.root;
        while !curr.is_leaf {
            let internal = curr.cast::<InternalNodeValueNodeTuple>();
            let idx = Self::find_child_index(internal, k);
            // DCHECK_LT(depth, MAX_DEPTH);
            *path.cast::<PathEntryValueNodeTuple>().add(depth).m() =
                PathEntryValueNodeTuple { parent: internal, child_idx: idx as u16, _of: PhantomData };
            depth = depth.wrapping_add(1);
            curr = *internal.children.p().cast::<Ptr<TreeNodeBase<tuple_3<Ptr<ValueNode>>, Ptr<ValueNode>>>>().add(idx);
        }
        let mut leaf = curr.cast::<LeafNode<tuple_3<Ptr<ValueNode>>, Ptr<ValueNode>>>();
        let pos = Self::lower_bound(leaf, k);
        if pos == leaf.num_keys as usize || !eq_value_node(leaf.key(pos), k) {
            return Ptr::null();
        }
        leaf = self.unshare_path_to_leaf(path.cast(), depth, leaf);
        leaf.entries_mut().add(pos)
    }

    #[inline]
    pub unsafe fn insert_impl(&self, k: Ptr<tuple_3<Ptr<ValueNode>>>) -> PairValueNodeTuple {
        if self.root.is_null() {
            let mut leaf = self.alloc_leaf();
            let res = Self::insert_into_non_full_leaf_leaf_node(leaf, 0, k);
            self.m().root = leaf.cast();
            self.m().size = 1;
            return PairValueNodeTuple::with_u1(res, true);
        }
        rt::local!(path, [PathEntryValueNodeTuple; MAX_DEPTH]);
        let mut depth: usize = 0;
        let mut curr = self.root;
        while !curr.is_leaf {
            let internal = curr.cast::<InternalNodeValueNodeTuple>();
            let idx = Self::find_child_index(internal, k);
            // DCHECK_LT(depth, MAX_DEPTH);
            *path.cast::<PathEntryValueNodeTuple>().add(depth).m() =
                PathEntryValueNodeTuple { parent: internal, child_idx: idx as u16, _of: PhantomData };
            depth = depth.wrapping_add(1);
            curr = *internal.children.p().cast::<Ptr<TreeNodeBase<tuple_3<Ptr<ValueNode>>, Ptr<ValueNode>>>>().add(idx);
        }
        let mut leaf = curr.cast::<LeafNode<tuple_3<Ptr<ValueNode>>, Ptr<ValueNode>>>();
        let pos = Self::lower_bound(leaf, k);
        leaf = self.unshare_path_to_leaf(path.cast(), depth, leaf);
        if pos < leaf.num_keys as usize && eq_value_node(leaf.key(pos), k) {
            return PairValueNodeTuple::with_u1(leaf.entries_mut().add(pos), false);
        }
        self.m().size = self.size.wrapping_add(1);
        if leaf.num_keys < 8 {
            return PairValueNodeTuple::with_u1(Self::insert_into_non_full_leaf_leaf_node(leaf, pos, k), true);
        }
        // Split full leaf into `leaf` (left) and `right`.
        let right = self.alloc_leaf();
        let left_entries = leaf.entries_mut();
        let right_entries = right.entries_mut();
        let inserted_ptr: Ptr<pair<tuple_3<Ptr<ValueNode>>, Ptr<ValueNode>>> = if pos <= MIN_KEYS {
            for i in 0..MIN_KEYS {
                rt::new_at(right_entries.add(i), *left_entries.add(MIN_KEYS.wrapping_add(i)));
            }
            right.m().num_keys = MIN_KEYS as u16;
            leaf.m().num_keys = MIN_KEYS as u16;
            Self::insert_into_non_full_leaf_leaf_node(leaf, pos, k)
        } else {
            let split = MIN_KEYS + 1;
            let right_initial: usize = 8 - (MIN_KEYS + 1);
            for i in 0..right_initial {
                rt::new_at(right_entries.add(i), *left_entries.add(split.wrapping_add(i)));
            }
            leaf.m().num_keys = split as u16;
            right.m().num_keys = right_initial as u16;
            Self::insert_into_non_full_leaf_leaf_node(right, pos.wrapping_sub(split), k)
        };
        let up_key = *right.key(0);
        let mut up_child = right.cast::<TreeNodeBase<tuple_3<Ptr<ValueNode>>, Ptr<ValueNode>>>();
        let mut d = (depth as i32).wrapping_sub(1);
        while d >= 0 {
            {
                let parent = path.cast::<PathEntryValueNodeTuple>().offset(d as isize).parent;
                let idx = path.cast::<PathEntryValueNodeTuple>().offset(d as isize).child_idx as usize;
                let p_count = parent.num_keys as usize;
                if p_count < 8 {
                    let p_keys = parent.keys_mut();
                    let mut i = p_count;
                    while i > idx {
                        Self::set_key(parent, i, *p_keys.add(i - 1));
                        *parent
                            .children
                            .p()
                            .cast::<Ptr<TreeNodeBase<tuple_3<Ptr<ValueNode>>, Ptr<ValueNode>>>>()
                            .add(i.wrapping_add(1))
                            .m() = *parent
                            .children
                            .p()
                            .cast::<Ptr<TreeNodeBase<tuple_3<Ptr<ValueNode>>, Ptr<ValueNode>>>>()
                            .add(i);
                        i -= 1;
                    }
                    Self::set_key(parent, idx, up_key);
                    *parent
                        .children
                        .p()
                        .cast::<Ptr<TreeNodeBase<tuple_3<Ptr<ValueNode>>, Ptr<ValueNode>>>>()
                        .add(idx + 1)
                        .m() = up_child;
                    parent.m().num_keys = (p_count + 1) as u16;
                    return PairValueNodeTuple::with_u1(inserted_ptr, true);
                }
                // Split full InternalNode `parent`.
                rt::local!(tmp_keys_buf, rt::Align8<[i8; 144]>);
                let tmp_keys = launder::<tuple_3<Ptr<ValueNode>>>((*tmp_keys_buf).0.p().cast());
                rt::local!(tmp_children, [Ptr<TreeNodeBase<tuple_3<Ptr<ValueNode>>, Ptr<ValueNode>>>; 10]);
                let p_keys = parent.keys_mut();
                for i in 0..idx {
                    rt::new_at(tmp_keys.add(i), *p_keys.add(i));
                    *tmp_children.cast::<Ptr<TreeNodeBase<tuple_3<Ptr<ValueNode>>, Ptr<ValueNode>>>>().add(i).m() =
                        *parent
                            .children
                            .p()
                            .cast::<Ptr<TreeNodeBase<tuple_3<Ptr<ValueNode>>, Ptr<ValueNode>>>>()
                            .add(i);
                }
                *tmp_children.cast::<Ptr<TreeNodeBase<tuple_3<Ptr<ValueNode>>, Ptr<ValueNode>>>>().add(idx).m() =
                    *parent.children.p().cast::<Ptr<TreeNodeBase<tuple_3<Ptr<ValueNode>>, Ptr<ValueNode>>>>().add(idx);
                rt::new_at(tmp_keys.add(idx), up_key);
                *tmp_children.cast::<Ptr<TreeNodeBase<tuple_3<Ptr<ValueNode>>, Ptr<ValueNode>>>>().add(idx + 1).m() =
                    up_child;
                for i in idx..8 {
                    rt::new_at(tmp_keys.add(i + 1), *p_keys.add(i));
                    *tmp_children
                        .cast::<Ptr<TreeNodeBase<tuple_3<Ptr<ValueNode>>, Ptr<ValueNode>>>>()
                        .add(i.wrapping_add(2))
                        .m() = *parent
                        .children
                        .p()
                        .cast::<Ptr<TreeNodeBase<tuple_3<Ptr<ValueNode>>, Ptr<ValueNode>>>>()
                        .add(i + 1);
                }
                parent.m().num_keys = MIN_KEYS as u16;
                for i in 0..MIN_KEYS {
                    Self::set_key(parent, i, *tmp_keys.add(i));
                    *parent
                        .children
                        .p()
                        .cast::<Ptr<TreeNodeBase<tuple_3<Ptr<ValueNode>>, Ptr<ValueNode>>>>()
                        .add(i)
                        .m() =
                        *tmp_children.cast::<Ptr<TreeNodeBase<tuple_3<Ptr<ValueNode>>, Ptr<ValueNode>>>>().add(i);
                }
                parent.m().children[MIN_KEYS] = tmp_children[MIN_KEYS];
                let right_internal = self.alloc_internal();
                right_internal.m().num_keys = MIN_KEYS as u16;
                for i in 0..MIN_KEYS {
                    Self::set_key(right_internal, i, *tmp_keys.add((MIN_KEYS + 1).wrapping_add(i)));
                    *right_internal
                        .children
                        .p()
                        .cast::<Ptr<TreeNodeBase<tuple_3<Ptr<ValueNode>>, Ptr<ValueNode>>>>()
                        .add(i)
                        .m() = *tmp_children
                        .cast::<Ptr<TreeNodeBase<tuple_3<Ptr<ValueNode>>, Ptr<ValueNode>>>>()
                        .add((MIN_KEYS + 1).wrapping_add(i));
                }
                right_internal.m().children[MIN_KEYS] = tmp_children[8 + 1];
                up_key.assign(tmp_keys.add(MIN_KEYS));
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
        PairValueNodeTuple::with_u1(inserted_ptr, true)
    }

    #[inline]
    pub unsafe fn insert_impl_tuple(
        &self,
        k: Ptr<tuple_3<Ptr<ValueNode>>>,
        args: Ptr<Ptr<ValueNode>>,
    ) -> PairValueNodeTuple {
        if self.root.is_null() {
            let mut leaf = self.alloc_leaf();
            let res = Self::insert_into_non_full_leaf::<Ptr<Ptr<ValueNode>>, _>(leaf, 0, k, args);
            self.m().root = leaf.cast();
            self.m().size = 1;
            return PairValueNodeTuple::with_u1(res, true);
        }
        rt::local!(path, [PathEntryValueNodeTuple; MAX_DEPTH]);
        let mut depth: usize = 0;
        let mut curr = self.root;
        while !curr.is_leaf {
            let internal = curr.cast::<InternalNodeValueNodeTuple>();
            let idx = Self::find_child_index(internal, k);
            // DCHECK_LT(depth, MAX_DEPTH);
            *path.cast::<PathEntryValueNodeTuple>().add(depth).m() =
                PathEntryValueNodeTuple { parent: internal, child_idx: idx as u16, _of: PhantomData };
            depth = depth.wrapping_add(1);
            curr = *internal.children.p().cast::<Ptr<TreeNodeBase<tuple_3<Ptr<ValueNode>>, Ptr<ValueNode>>>>().add(idx);
        }
        let mut leaf = curr.cast::<LeafNode<tuple_3<Ptr<ValueNode>>, Ptr<ValueNode>>>();
        let pos = Self::lower_bound(leaf, k);
        leaf = self.unshare_path_to_leaf(path.cast(), depth, leaf);
        if pos < leaf.num_keys as usize && eq_value_node(leaf.key(pos), k) {
            return PairValueNodeTuple::with_u1(leaf.entries_mut().add(pos), false);
        }
        self.m().size = self.size.wrapping_add(1);
        if leaf.num_keys < 8 {
            return PairValueNodeTuple::with_u1(
                Self::insert_into_non_full_leaf::<Ptr<Ptr<ValueNode>>, _>(leaf, pos, k, args),
                true,
            );
        }
        // Split full leaf into `leaf` (left) and `right`.
        let right = self.alloc_leaf();
        let left_entries = leaf.entries_mut();
        let right_entries = right.entries_mut();
        let inserted_ptr: Ptr<pair<tuple_3<Ptr<ValueNode>>, Ptr<ValueNode>>> = if pos <= MIN_KEYS {
            for i in 0..MIN_KEYS {
                rt::new_at(right_entries.add(i), *left_entries.add(MIN_KEYS.wrapping_add(i)));
            }
            right.m().num_keys = MIN_KEYS as u16;
            leaf.m().num_keys = MIN_KEYS as u16;
            Self::insert_into_non_full_leaf::<Ptr<Ptr<ValueNode>>, _>(leaf, pos, k, args)
        } else {
            let split = MIN_KEYS + 1;
            let right_initial: usize = 8 - (MIN_KEYS + 1);
            for i in 0..right_initial {
                rt::new_at(right_entries.add(i), *left_entries.add(split.wrapping_add(i)));
            }
            leaf.m().num_keys = split as u16;
            right.m().num_keys = right_initial as u16;
            Self::insert_into_non_full_leaf::<Ptr<Ptr<ValueNode>>, _>(right, pos.wrapping_sub(split), k, args)
        };
        let up_key = *right.key(0);
        let mut up_child = right.cast::<TreeNodeBase<tuple_3<Ptr<ValueNode>>, Ptr<ValueNode>>>();
        let mut d = (depth as i32).wrapping_sub(1);
        while d >= 0 {
            {
                let parent = path.cast::<PathEntryValueNodeTuple>().offset(d as isize).parent;
                let idx = path.cast::<PathEntryValueNodeTuple>().offset(d as isize).child_idx as usize;
                let p_count = parent.num_keys as usize;
                if p_count < 8 {
                    let p_keys = parent.keys_mut();
                    let mut i = p_count;
                    while i > idx {
                        Self::set_key(parent, i, *p_keys.add(i - 1));
                        *parent
                            .children
                            .p()
                            .cast::<Ptr<TreeNodeBase<tuple_3<Ptr<ValueNode>>, Ptr<ValueNode>>>>()
                            .add(i.wrapping_add(1))
                            .m() = *parent
                            .children
                            .p()
                            .cast::<Ptr<TreeNodeBase<tuple_3<Ptr<ValueNode>>, Ptr<ValueNode>>>>()
                            .add(i);
                        i -= 1;
                    }
                    Self::set_key(parent, idx, up_key);
                    *parent
                        .children
                        .p()
                        .cast::<Ptr<TreeNodeBase<tuple_3<Ptr<ValueNode>>, Ptr<ValueNode>>>>()
                        .add(idx + 1)
                        .m() = up_child;
                    parent.m().num_keys = (p_count + 1) as u16;
                    return PairValueNodeTuple::with_u1(inserted_ptr, true);
                }
                // Split full InternalNode `parent`.
                rt::local!(tmp_keys_buf, rt::Align8<[i8; 144]>);
                let tmp_keys = launder::<tuple_3<Ptr<ValueNode>>>((*tmp_keys_buf).0.p().cast());
                rt::local!(tmp_children, [Ptr<TreeNodeBase<tuple_3<Ptr<ValueNode>>, Ptr<ValueNode>>>; 10]);
                let p_keys = parent.keys_mut();
                for i in 0..idx {
                    rt::new_at(tmp_keys.add(i), *p_keys.add(i));
                    *tmp_children.cast::<Ptr<TreeNodeBase<tuple_3<Ptr<ValueNode>>, Ptr<ValueNode>>>>().add(i).m() =
                        *parent
                            .children
                            .p()
                            .cast::<Ptr<TreeNodeBase<tuple_3<Ptr<ValueNode>>, Ptr<ValueNode>>>>()
                            .add(i);
                }
                *tmp_children.cast::<Ptr<TreeNodeBase<tuple_3<Ptr<ValueNode>>, Ptr<ValueNode>>>>().add(idx).m() =
                    *parent.children.p().cast::<Ptr<TreeNodeBase<tuple_3<Ptr<ValueNode>>, Ptr<ValueNode>>>>().add(idx);
                rt::new_at(tmp_keys.add(idx), up_key);
                *tmp_children.cast::<Ptr<TreeNodeBase<tuple_3<Ptr<ValueNode>>, Ptr<ValueNode>>>>().add(idx + 1).m() =
                    up_child;
                for i in idx..8 {
                    rt::new_at(tmp_keys.add(i + 1), *p_keys.add(i));
                    *tmp_children
                        .cast::<Ptr<TreeNodeBase<tuple_3<Ptr<ValueNode>>, Ptr<ValueNode>>>>()
                        .add(i.wrapping_add(2))
                        .m() = *parent
                        .children
                        .p()
                        .cast::<Ptr<TreeNodeBase<tuple_3<Ptr<ValueNode>>, Ptr<ValueNode>>>>()
                        .add(i + 1);
                }
                parent.m().num_keys = MIN_KEYS as u16;
                for i in 0..MIN_KEYS {
                    Self::set_key(parent, i, *tmp_keys.add(i));
                    *parent
                        .children
                        .p()
                        .cast::<Ptr<TreeNodeBase<tuple_3<Ptr<ValueNode>>, Ptr<ValueNode>>>>()
                        .add(i)
                        .m() =
                        *tmp_children.cast::<Ptr<TreeNodeBase<tuple_3<Ptr<ValueNode>>, Ptr<ValueNode>>>>().add(i);
                }
                parent.m().children[MIN_KEYS] = tmp_children[MIN_KEYS];
                let right_internal = self.alloc_internal();
                right_internal.m().num_keys = MIN_KEYS as u16;
                for i in 0..MIN_KEYS {
                    Self::set_key(right_internal, i, *tmp_keys.add((MIN_KEYS + 1).wrapping_add(i)));
                    *right_internal
                        .children
                        .p()
                        .cast::<Ptr<TreeNodeBase<tuple_3<Ptr<ValueNode>>, Ptr<ValueNode>>>>()
                        .add(i)
                        .m() = *tmp_children
                        .cast::<Ptr<TreeNodeBase<tuple_3<Ptr<ValueNode>>, Ptr<ValueNode>>>>()
                        .add((MIN_KEYS + 1).wrapping_add(i));
                }
                right_internal.m().children[MIN_KEYS] = tmp_children[8 + 1];
                up_key.assign(tmp_keys.add(MIN_KEYS));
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
        PairValueNodeTuple::with_u1(inserted_ptr, true)
    }

    #[inline]
    pub unsafe fn mutate_values_rec_value_node(
        &self,
        curr: Ptr<TreeNodeBase<tuple_3<Ptr<ValueNode>>, Ptr<ValueNode>>>,
        path: Ptr<PathEntryValueNodeTuple>,
        depth: usize,
        mut path_unshared: bool,
        fn_: impl Fn(Ptr<tuple_3<Ptr<ValueNode>>>, Ptr<Ptr<ValueNode>>) + Copy,
    ) {
        if curr.is_leaf {
            let mut leaf = curr.cast::<LeafNode<tuple_3<Ptr<ValueNode>>, Ptr<ValueNode>>>();
            let mut unshared = path_unshared && leaf.ref_count == 1;
            let mut i: usize = 0;
            let n = leaf.num_keys as usize;
            while i < n {
                'next: {
                    if !unshared {
                        let mut temp_val = *leaf.value(i);
                        fn_(leaf.key(i), temp_val.p());
                        if Self::value_equals(temp_val, *leaf.value(i)) {
                            break 'next;
                        }
                        leaf = self.unshare_path_to_leaf(path, depth, leaf);
                        unshared = true;
                        *leaf.value(i).m() = temp_val;
                        break 'next;
                    }
                    fn_(leaf.key(i), leaf.value(i));
                }
                i += 1;
            }
            return;
        }
        // DCHECK_LT(depth, MAX_DEPTH);
        let mut internal = curr.cast::<InternalNodeValueNodeTuple>();
        let count = internal.num_keys as usize;
        let mut i: usize = 0;
        while i <= count {
            *path.add(depth).m() = PathEntryValueNodeTuple { parent: internal, child_idx: i as u16, _of: PhantomData };
            self.mutate_values_rec_value_node(
                *internal.children.p().cast::<Ptr<TreeNodeBase<tuple_3<Ptr<ValueNode>>, Ptr<ValueNode>>>>().add(i),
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

impl KnaMap<u32, AvailableExpression, 8, 9> {
    #[inline]
    pub unsafe fn erase(&self, k: Ptr<u32>) -> usize {
        if self.root.is_null() {
            return 0;
        }
        rt::local!(path, [PathEntry<u32, AvailableExpression, 8, 9>; MAX_DEPTH]);
        let mut depth: usize = 0;
        let mut curr = self.root;
        while !curr.is_leaf {
            let internal = curr.cast::<InternalNode<u32, AvailableExpression, 8, 9>>();
            let idx = Self::find_child_index(internal, k);
            // DCHECK_LT(depth, MAX_DEPTH);
            *path.cast::<PathEntry<u32, AvailableExpression, 8, 9>>().add(depth).m() =
                PathEntry::<u32, AvailableExpression, 8, 9> {
                    parent: internal,
                    child_idx: idx as u16,
                    _of: PhantomData,
                };
            depth = depth.wrapping_add(1);
            curr = *internal.children.p().cast::<Ptr<TreeNodeBase<u32, AvailableExpression>>>().add(idx);
        }
        let mut leaf = curr.cast::<LeafNode<u32, AvailableExpression>>();
        let pos = Self::lower_bound(leaf, k);
        if pos == leaf.num_keys as usize || *leaf.key(pos) != *k {
            return 0;
        }
        if depth == 0 || leaf.num_keys as usize > MIN_KEYS {
            if depth == 0 && leaf.num_keys == 1 {
                self.release(self.root);
                self.m().root = Ptr::null();
                self.m().size = 0;
                return 1;
            }
            leaf = self.unshare_path_to_leaf(path.cast(), depth, leaf);
            let entries = leaf.entries_mut();
            let count = leaf.num_keys as usize;
            let mut i = pos;
            while i.wrapping_add(1) < count {
                entries.add(i).assign_move(entries.add(i.wrapping_add(1)));
                i = i.wrapping_add(1);
            }
            leaf.m().num_keys = count.wrapping_sub(1) as u16;
            self.m().size = self.size.wrapping_sub(1);
            return 1;
        }
        self.erase_if(Ptr::to(&mut EraseClosure::<u32, AvailableExpression, 8> { k, _of: PhantomData }))
    }

    #[inline]
    pub unsafe fn destructively_merge_with(
        &self,
        rhs: Ptr<Self>,
        merge: Ptr<KnownNodeAspectsMergeClosure_2>,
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
        if self.is_shared_with(rhs) && Self::can_skip_shared_range_u32_const_iterator(self.begin(), self.end(), merge) {
            return;
        }
        let mut rhs_it = rhs.begin();
        let mut rhs_end = rhs.end();
        let mut eval_entry = KnaMapDestructivelyMergeWithClosureAvailableExpression { merge, _of: PhantomData };
        let process_leaf = KnaMapDestructivelyMergeWithClosureAvailableExpression_2 {
            rhs_it: rhs_it.p(),
            rhs_end: rhs_end.p(),
            eval_entry: eval_entry.p(),
            keep_lhs_only,
            _of: PhantomData,
        };
        if self.root.is_leaf {
            let mut leaf = self.root.cast::<LeafNode<u32, AvailableExpression>>();
            let old_count = leaf.num_keys as usize;
            let write_idx = process_leaf.call(
                leaf.p(),
                leaf.ref_count == 1,
                move |l: Ptr<Ptr<LeafNode<u32, AvailableExpression>>>| {
                    *l.m() = self.unshare_leaf(*l);
                    self.m().root = (*l).cast();
                },
            );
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
        rt::object!(
            SmallVector<Ptr<LeafNode<u32, AvailableExpression>>, 64>,
            old_leaves = <SmallVector<Ptr<LeafNode<u32, AvailableExpression>>, 64>>::construct()
        );
        Self::collect_leaves(self.root, old_leaves);
        rt::object!(
            SmallVector<Ptr<LeafNode<u32, AvailableExpression>>, 64>,
            out_leaves = <SmallVector<Ptr<LeafNode<u32, AvailableExpression>>, 64>>::construct()
        );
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
                    && Self::can_skip_shared_range_u32_u32(leaf.entries_mut(), leaf.entries_mut().add(old_count), merge)
                {
                    // DCHECK_EQ(rhs_it.current_index(), 0);
                    rhs_it.skip_current_leaf();
                    new_total_size = new_total_size.wrapping_add(old_count);
                    if tree_detached {
                        self.append_or_coalesce_leaf(out_leaves, leaf);
                    }
                    break 'next;
                }
                let write_idx = process_leaf.call(
                    leaf.p(),
                    tree_detached && leaf.ref_count == 1,
                    move |l: Ptr<Ptr<LeafNode<u32, AvailableExpression>>>| {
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
                    self.append_or_coalesce_leaf(out_leaves, leaf);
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
    pub unsafe fn can_skip_shared_range_u32_u32(
        first: Ptr<pair<u32, AvailableExpression>>,
        last: Ptr<pair<u32, AvailableExpression>>,
        merge: Ptr<KnownNodeAspectsMergeClosure_2>,
    ) -> bool {
        let mut it = first;
        while it != last {
            let temp_val = it.second;
            if !merge.call(it.first, temp_val, it.second.p()) {
                return false;
            }
            it = it.add(1);
        }
        true
    }

    #[inline]
    pub unsafe fn can_skip_shared_range_u32_const_iterator(
        first: KnaMapConstIteratorAvailableExpression,
        last: KnaMapConstIteratorAvailableExpression,
        merge: Ptr<KnownNodeAspectsMergeClosure_2>,
    ) -> bool {
        let it = first;
        while it.ne(last.p()) {
            let temp_val = it.arrow().second;
            if !merge.call(it.arrow().first, temp_val, it.arrow().second.p()) {
                return false;
            }
            it.inc();
        }
        true
    }

    #[inline]
    pub unsafe fn value_equals(a: AvailableExpression, b: AvailableExpression) -> bool { a.eq(b) }

    #[inline]
    pub unsafe fn find_child_index(node: Ptr<InternalNode<u32, AvailableExpression, 8, 9>>, k: Ptr<u32>) -> usize {
        let mut i: usize = 0;
        let count = node.num_keys as usize;
        let keys = node.keys();
        while i < count && *k >= *keys.add(i) {
            i += 1;
        }
        i
    }

    #[inline]
    pub unsafe fn lower_bound(leaf: Ptr<LeafNode<u32, AvailableExpression>>, k: Ptr<u32>) -> usize {
        let mut i: usize = 0;
        let count = leaf.num_keys as usize;
        let entries = leaf.entries();
        while i < count && entries.add(i).first < *k {
            i += 1;
        }
        i
    }

    #[inline]
    pub unsafe fn find_const_iterator(&self, k: Ptr<u32>) -> KnaMapConstIteratorAvailableExpression {
        if self.root.is_null() {
            rt::local!(v = KnaMapConstIteratorAvailableExpression::construct());
            return *v;
        }
        let mut curr = self.root;
        while !curr.is_leaf {
            let internal = curr.cast::<InternalNode<u32, AvailableExpression, 8, 9>>();
            curr = *internal
                .children
                .p()
                .cast::<Ptr<TreeNodeBase<u32, AvailableExpression>>>()
                .add(Self::find_child_index(internal, k));
        }
        let leaf = curr.cast::<LeafNode<u32, AvailableExpression>>();
        let pos = Self::lower_bound(leaf, k);
        if pos < leaf.num_keys as usize && *leaf.key(pos) == *k {
            rt::local!(v = KnaMapConstIteratorAvailableExpression::construct_with_leaf(leaf, pos as u16));
            return *v;
        }
        rt::local!(v = KnaMapConstIteratorAvailableExpression::construct());
        *v
    }
}

impl EraseClosure<tuple_3<Ptr<ValueNode>>, Ptr<ValueNode>> {
    #[inline]
    pub unsafe fn call(&self, key: Ptr<tuple_3<Ptr<ValueNode>>>, p2: Ptr<Ptr<ValueNode>>) -> bool {
        eq_value_node(key, self.k)
    }
}

impl EraseClosure<u32, AvailableExpression> {
    #[inline]
    pub unsafe fn call(&self, key: u32, p2: Ptr<AvailableExpression>) -> bool { key == *self.k }
}

impl KnaMapPropertyKey {
    #[inline]
    pub unsafe fn destructively_merge_with_value_node(
        &self,
        rhs: Ptr<Self>,
        merge: Ptr<KnownNodeAspectsMergeForLoopClosure>,
        keep_lhs_only: Ptr<KnownNodeAspectsMergeForLoopClosure_4>,
    ) {
        // DCHECK_NE(this, &rhs);
        // DCHECK_EQ(pool->zone, rhs.pool->zone);
        if self.root.is_null() {
            return;
        }
        if rhs.root.is_null() {
            self.erase_if_2(Ptr::to(
                &mut KnaMapDestructivelyMergeWithClosureValueNodeKnaMapMergeForLoopClosureMergeForLoopClosure {
                    keep_lhs_only,
                    _of: PhantomData,
                },
            ));
            return;
        }
        if self.is_shared_with(rhs) && Self::can_skip_shared_range::<false, _, _>(self.begin(), self.end(), merge) {
            return;
        }
        let mut rhs_it = rhs.begin();
        let mut rhs_end = rhs.end();
        let mut eval_entry =
            KnaMapDestructivelyMergeWithClosureValueNodeKnaMapMergeForLoopClosureMergeForLoopClosure_2 {
                merge,
                _of: PhantomData,
            };
        let process_leaf = KnaMapDestructivelyMergeWithClosureValueNodeKnaMapMergeForLoopClosureMergeForLoopClosure_3 {
            rhs_it: rhs_it.p(),
            rhs_end: rhs_end.p(),
            eval_entry: eval_entry.p(),
            keep_lhs_only,
            _of: PhantomData,
        };
        if self.root.is_leaf {
            let mut leaf = self.root.cast::<LeafNodePropertyKey>();
            let old_count = leaf.num_keys as usize;
            let write_idx =
                process_leaf.call(leaf.p(), leaf.ref_count == 1, move |l: Ptr<Ptr<LeafNodePropertyKey>>| {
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
        rt::object!(
            SmallVector<Ptr<LeafNodePropertyKey>, 64>,
            old_leaves = <SmallVector<Ptr<LeafNodePropertyKey>, 64>>::construct()
        );
        Self::collect_leaves(self.root, old_leaves);
        rt::object!(
            SmallVector<Ptr<LeafNodePropertyKey>, 64>,
            out_leaves = <SmallVector<Ptr<LeafNodePropertyKey>, 64>>::construct()
        );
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
                while rhs_it.ne(rhs_end.p()) && rhs_it.arrow().first.lt(*first_k) {
                    rhs_it.inc();
                }
                if rhs_it.ne(rhs_end.p())
                    && rhs_it.current_leaf() == leaf
                    && Self::can_skip_shared_range::<false, _, _>(
                        leaf.entries_mut(),
                        leaf.entries_mut().add(old_count),
                        merge,
                    )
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
                    move |l: Ptr<Ptr<LeafNodePropertyKey>>| {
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

    #[inline]
    pub unsafe fn includes(
        &self,
        bs: Ptr<Self>,
        compare: Ptr<IsCompatibleWithLoopHeaderClosure>,
        is_empty: MaybeEmptyAspectIncludesClosure,
    ) -> bool {
        if self.is_shared_with(bs) {
            return true;
        }
        let a = self.begin();
        let b = bs.begin();
        while a.ne(Ptr::to(&mut self.end())) {
            if b.ne(Ptr::to(&mut bs.end()))
                && a.current_leaf() == b.current_leaf()
                && a.current_index() == b.current_index()
            {
                a.skip_current_leaf();
                b.skip_current_leaf();
                continue;
            }
            if is_empty.call(a.arrow().second.p()) {
                a.inc();
                continue;
            }
            if b.eq(Ptr::to(&mut bs.end())) {
                return false;
            }
            while b.arrow().first.lt(a.arrow().first) {
                b.inc();
                if b.eq(Ptr::to(&mut bs.end())) {
                    return false;
                }
            }
            if !a.arrow().first.eq(b.arrow().first) {
                return false;
            }
            if !compare.call(a.arrow().second.p(), b.arrow().second.p()) {
                return false;
            }
            a.inc();
            b.inc();
        }
        true
    }

    #[inline]
    pub unsafe fn value_equals(
        a: Ptr<KnaMap<Ptr<ValueNode>, Ptr<ValueNode>, 8, 9>>,
        b: Ptr<KnaMap<Ptr<ValueNode>, Ptr<ValueNode>, 8, 9>>,
    ) -> bool {
        // `a` was copy-constructed from `b` before invoking the callback; if the
        // callback did not mutate `a`, `a.root == b.root`.
        a.is_shared_with(b)
    }

    #[inline]
    pub unsafe fn find_child_index(node: Ptr<InternalNodePropertyKey>, k: Ptr<PropertyKey>) -> usize {
        let mut i: usize = 0;
        let count = node.num_keys as usize;
        let keys = node.keys();
        while i < count && !(*k).lt(*keys.add(i)) {
            i += 1;
        }
        i
    }

    #[inline]
    pub unsafe fn lower_bound(leaf: Ptr<LeafNodePropertyKey>, k: Ptr<PropertyKey>) -> usize {
        let mut i: usize = 0;
        let count = leaf.num_keys as usize;
        let entries = leaf.entries();
        while i < count && entries.add(i).first.lt(*k) {
            i += 1;
        }
        i
    }

    #[inline]
    pub unsafe fn find_const_iterator(&self, k: Ptr<PropertyKey>) -> KnaMapConstIteratorValueNodeKnaMap {
        if self.root.is_null() {
            rt::local!(v = KnaMapConstIteratorValueNodeKnaMap::construct());
            return *v;
        }
        let mut curr = self.root;
        while !curr.is_leaf {
            let internal = curr.cast::<InternalNodePropertyKey>();
            curr =
                *internal.children.p().cast::<Ptr<TreeNodeBasePropertyKey>>().add(Self::find_child_index(internal, k));
        }
        let leaf = curr.cast::<LeafNodePropertyKey>();
        let pos = Self::lower_bound(leaf, k);
        if pos < leaf.num_keys as usize && (*leaf.key(pos)).eq(*k) {
            rt::local!(v = KnaMapConstIteratorValueNodeKnaMap::construct_with_leaf(leaf, pos as u16));
            return *v;
        }
        rt::local!(v = KnaMapConstIteratorValueNodeKnaMap::construct());
        *v
    }

    #[inline]
    pub unsafe fn find_mutable_entry(&self, k: Ptr<PropertyKey>) -> Ptr<PairPropertyKey> {
        if self.root.is_null() {
            return Ptr::null();
        }
        rt::local!(path, [PathEntryPropertyKey; MAX_DEPTH]);
        let mut depth: usize = 0;
        let mut curr = self.root;
        while !curr.is_leaf {
            let internal = curr.cast::<InternalNodePropertyKey>();
            let idx = Self::find_child_index(internal, k);
            // DCHECK_LT(depth, MAX_DEPTH);
            *path.cast::<PathEntryPropertyKey>().add(depth).m() =
                PathEntryPropertyKey { parent: internal, child_idx: idx as u16, _of: PhantomData };
            depth = depth.wrapping_add(1);
            curr = *internal.children.p().cast::<Ptr<TreeNodeBasePropertyKey>>().add(idx);
        }
        let mut leaf = curr.cast::<LeafNodePropertyKey>();
        let pos = Self::lower_bound(leaf, k);
        if pos == leaf.num_keys as usize || !(*leaf.key(pos)).eq(*k) {
            return Ptr::null();
        }
        leaf = self.unshare_path_to_leaf(path.cast(), depth, leaf);
        leaf.entries_mut().add(pos)
    }

    #[inline]
    pub unsafe fn insert_impl(
        &self,
        k: Ptr<PropertyKey>,
        args: Ptr<Ptr<KnaMapPoolValueNode>>,
    ) -> pair<Ptr<PairPropertyKey>, bool> {
        if self.root.is_null() {
            let mut leaf = self.alloc_leaf();
            let res = Self::insert_into_non_full_leaf_kna_map_pool(leaf, 0, k, args);
            self.m().root = leaf.cast();
            self.m().size = 1;
            return pair::with_u1(res, true);
        }
        rt::local!(path, [PathEntryPropertyKey; MAX_DEPTH]);
        let mut depth: usize = 0;
        let mut curr = self.root;
        while !curr.is_leaf {
            let internal = curr.cast::<InternalNodePropertyKey>();
            let idx = Self::find_child_index(internal, k);
            // DCHECK_LT(depth, MAX_DEPTH);
            *path.cast::<PathEntryPropertyKey>().add(depth).m() =
                PathEntryPropertyKey { parent: internal, child_idx: idx as u16, _of: PhantomData };
            depth = depth.wrapping_add(1);
            curr = *internal.children.p().cast::<Ptr<TreeNodeBasePropertyKey>>().add(idx);
        }
        let mut leaf = curr.cast::<LeafNodePropertyKey>();
        let pos = Self::lower_bound(leaf, k);
        leaf = self.unshare_path_to_leaf(path.cast(), depth, leaf);
        if pos < leaf.num_keys as usize && (*leaf.key(pos)).eq(*k) {
            return pair::with_u1(leaf.entries_mut().add(pos), false);
        }
        self.m().size = self.size.wrapping_add(1);
        if leaf.num_keys < 8 {
            return pair::with_u1(Self::insert_into_non_full_leaf_kna_map_pool(leaf, pos, k, args), true);
        }
        // Split full leaf into `leaf` (left) and `right`.
        let right = self.alloc_leaf();
        let left_entries = leaf.entries_mut();
        let right_entries = right.entries_mut();
        let inserted_ptr: Ptr<PairPropertyKey> = if pos <= MIN_KEYS {
            for i in 0..MIN_KEYS {
                rt::new_at(
                    right_entries.add(i),
                    PairPropertyKey::new_move_property_key(left_entries.add(MIN_KEYS.wrapping_add(i))),
                );
                left_entries.add(MIN_KEYS.wrapping_add(i)).destroy();
            }
            right.m().num_keys = MIN_KEYS as u16;
            leaf.m().num_keys = MIN_KEYS as u16;
            Self::insert_into_non_full_leaf_kna_map_pool(leaf, pos, k, args)
        } else {
            let split = MIN_KEYS + 1;
            let right_initial: usize = 8 - (MIN_KEYS + 1);
            for i in 0..right_initial {
                rt::new_at(
                    right_entries.add(i),
                    PairPropertyKey::new_move_property_key(left_entries.add(split.wrapping_add(i))),
                );
                left_entries.add(split.wrapping_add(i)).destroy();
            }
            leaf.m().num_keys = split as u16;
            right.m().num_keys = right_initial as u16;
            Self::insert_into_non_full_leaf_kna_map_pool(right, pos.wrapping_sub(split), k, args)
        };
        let mut up_key = *right.key(0);
        let mut up_child = right.cast::<TreeNodeBasePropertyKey>();
        let mut d = (depth as i32).wrapping_sub(1);
        while d >= 0 {
            {
                let parent = path.cast::<PathEntryPropertyKey>().offset(d as isize).parent;
                let idx = path.cast::<PathEntryPropertyKey>().offset(d as isize).child_idx as usize;
                let p_count = parent.num_keys as usize;
                if p_count < 8 {
                    let p_keys = parent.keys_mut();
                    let mut i = p_count;
                    while i > idx {
                        Self::set_key(parent, i, *p_keys.add(i - 1));
                        *parent.children.p().cast::<Ptr<TreeNodeBasePropertyKey>>().add(i.wrapping_add(1)).m() =
                            *parent.children.p().cast::<Ptr<TreeNodeBasePropertyKey>>().add(i);
                        i -= 1;
                    }
                    Self::set_key(parent, idx, up_key);
                    *parent.children.p().cast::<Ptr<TreeNodeBasePropertyKey>>().add(idx + 1).m() = up_child;
                    parent.m().num_keys = (p_count + 1) as u16;
                    return pair::with_u1(inserted_ptr, true);
                }
                // Split full InternalNode `parent`.
                rt::local!(tmp_keys_buf, rt::Align8<[i8; 72]>);
                let tmp_keys = launder::<PropertyKey>((*tmp_keys_buf).0.p().cast());
                rt::local!(tmp_children, [Ptr<TreeNodeBasePropertyKey>; 10]);
                let p_keys = parent.keys_mut();
                for i in 0..idx {
                    rt::new_at(tmp_keys.add(i), *p_keys.add(i));
                    *tmp_children.cast::<Ptr<TreeNodeBasePropertyKey>>().add(i).m() =
                        *parent.children.p().cast::<Ptr<TreeNodeBasePropertyKey>>().add(i);
                }
                *tmp_children.cast::<Ptr<TreeNodeBasePropertyKey>>().add(idx).m() =
                    *parent.children.p().cast::<Ptr<TreeNodeBasePropertyKey>>().add(idx);
                rt::new_at(tmp_keys.add(idx), up_key);
                *tmp_children.cast::<Ptr<TreeNodeBasePropertyKey>>().add(idx + 1).m() = up_child;
                for i in idx..8 {
                    rt::new_at(tmp_keys.add(i + 1), *p_keys.add(i));
                    *tmp_children.cast::<Ptr<TreeNodeBasePropertyKey>>().add(i.wrapping_add(2)).m() =
                        *parent.children.p().cast::<Ptr<TreeNodeBasePropertyKey>>().add(i + 1);
                }
                parent.m().num_keys = MIN_KEYS as u16;
                for i in 0..MIN_KEYS {
                    Self::set_key(parent, i, *tmp_keys.add(i));
                    *parent.children.p().cast::<Ptr<TreeNodeBasePropertyKey>>().add(i).m() =
                        *tmp_children.cast::<Ptr<TreeNodeBasePropertyKey>>().add(i);
                }
                parent.m().children[MIN_KEYS] = tmp_children[MIN_KEYS];
                let right_internal = self.alloc_internal();
                right_internal.m().num_keys = MIN_KEYS as u16;
                for i in 0..MIN_KEYS {
                    Self::set_key(right_internal, i, *tmp_keys.add((MIN_KEYS + 1).wrapping_add(i)));
                    *right_internal.children.p().cast::<Ptr<TreeNodeBasePropertyKey>>().add(i).m() =
                        *tmp_children.cast::<Ptr<TreeNodeBasePropertyKey>>().add((MIN_KEYS + 1).wrapping_add(i));
                }
                right_internal.m().children[MIN_KEYS] = tmp_children[8 + 1];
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

impl KnaMapDestructivelyMergeWithClosureValueNodeKnaMapMergeForLoopClosureMergeForLoopClosure {
    #[inline]
    pub unsafe fn call(&self, k: PropertyKey, v: Ptr<KnaMap<Ptr<ValueNode>, Ptr<ValueNode>, 8, 9>>) -> bool {
        !self.keep_lhs_only.call(k, v)
    }
}

impl KnaMapDestructivelyMergeWithClosureValueNodeMergeForLoopClosureRef {
    #[inline]
    pub unsafe fn call(&self, k: Ptr<ValueNode>, v: Ptr<Ptr<ValueNode>>) -> bool { !self.keep_lhs_only.call(k, v) }
}

impl KnaMapDestructivelyMergeWithClosureValueNodeMergeForLoopClosureTuple_2 {
    #[inline]
    pub unsafe fn call(
        &self,
        k: Ptr<tuple_3<Ptr<ValueNode>>>,
        lhs_val: Ptr<Ptr<ValueNode>>,
        rhs_val: Ptr<Ptr<ValueNode>>,
    ) -> bool {
        let mut keep_value = self.merge.call(*k, *lhs_val, *rhs_val);
        if !keep_value && !(*lhs_val).is_null() && !(*rhs_val).is_null() {
            let l = (*lhs_val).unwrap_identities_mut();
            let r = (*rhs_val).unwrap_identities_mut();
            if l != *lhs_val || r != *rhs_val {
                *lhs_val.m() = l;
                keep_value = self.merge.call(*k, *lhs_val, r);
            }
        }
        keep_value
    }
}

impl KnaMapDestructivelyMergeWithClosureValueNodeMergeForLoopClosureTuple {
    #[inline]
    pub unsafe fn call(
        &self,
        k: Ptr<tuple_3<Ptr<ValueNode>>>,
        lhs_val: Ptr<Ptr<ValueNode>>,
        rhs_val: Ptr<Ptr<ValueNode>>,
    ) -> bool {
        let mut keep_value = self.merge.call(*k, *lhs_val, *rhs_val);
        if !keep_value && !(*lhs_val).is_null() && !(*rhs_val).is_null() {
            let l = (*lhs_val).unwrap_identities_mut();
            let r = (*rhs_val).unwrap_identities_mut();
            if l != *lhs_val || r != *rhs_val {
                *lhs_val.m() = l;
                keep_value = self.merge.call(*k, *lhs_val, r);
            }
        }
        keep_value
    }
}

impl KnaMapDestructivelyMergeWithClosureAvailableExpression {
    #[inline]
    pub unsafe fn call(&self, k: u32, lhs_val: AvailableExpression, rhs_val: Ptr<AvailableExpression>) -> bool {
        let keep_value = self.merge.call(k, lhs_val, rhs_val);
        keep_value
    }
}

impl KnaMapDestructivelyMergeWithClosureValueNodeKnaMapMergeClosure {
    #[inline]
    pub unsafe fn call(
        &self,
        k: PropertyKey,
        lhs_val: Ptr<KnaMap<Ptr<ValueNode>, Ptr<ValueNode>, 8, 9>>,
        rhs_val: Ptr<KnaMap<Ptr<ValueNode>, Ptr<ValueNode>, 8, 9>>,
    ) -> bool {
        let keep_value = self.merge.call(k, lhs_val, rhs_val);
        keep_value
    }
}

impl KnaMapDestructivelyMergeWithClosureValueNodeKnaMapMergeForLoopClosureNeverKeepLhsOnly {
    #[inline]
    pub unsafe fn call(
        &self,
        k: PropertyKey,
        lhs_val: Ptr<KnaMap<Ptr<ValueNode>, Ptr<ValueNode>, 8, 9>>,
        rhs_val: Ptr<KnaMap<Ptr<ValueNode>, Ptr<ValueNode>, 8, 9>>,
    ) -> bool {
        let keep_value = self.merge.call(k, lhs_val, rhs_val);
        keep_value
    }
}

impl KnaMapDestructivelyMergeWithClosureValueNodeKnaMapMergeForLoopClosureMergeForLoopClosure_2 {
    #[inline]
    pub unsafe fn call(
        &self,
        k: PropertyKey,
        lhs_val: Ptr<KnaMap<Ptr<ValueNode>, Ptr<ValueNode>, 8, 9>>,
        rhs_val: Ptr<KnaMap<Ptr<ValueNode>, Ptr<ValueNode>, 8, 9>>,
    ) -> bool {
        let keep_value = self.merge.call(k, lhs_val, rhs_val);
        keep_value
    }
}

impl KnaMapDestructivelyMergeWithClosureNodeInfo {
    #[inline]
    pub unsafe fn call(&self, k: Ptr<ValueNode>, lhs_val: Ptr<NodeInfo>, rhs_val: Ptr<NodeInfo>) -> bool {
        let keep_value = self.merge.call(k, lhs_val, rhs_val);
        keep_value
    }
}

impl KnaMapDestructivelyMergeWithClosureValueNodeMergeForLoopClosure {
    #[inline]
    pub unsafe fn call(
        &self,
        k: Ptr<Ptr<ValueNode>>,
        lhs_val: Ptr<Ptr<ValueNode>>,
        rhs_val: Ptr<Ptr<ValueNode>>,
    ) -> bool {
        let mut keep_value = self.merge.call(*k, *lhs_val, *rhs_val);
        if !keep_value && !(*lhs_val).is_null() && !(*rhs_val).is_null() {
            let l = (*lhs_val).unwrap_identities_mut();
            let r = (*rhs_val).unwrap_identities_mut();
            if l != *lhs_val || r != *rhs_val {
                *lhs_val.m() = l;
                keep_value = self.merge.call(*k, *lhs_val, r);
            }
        }
        keep_value
    }
}

impl KnaMapDestructivelyMergeWithClosureValueNodeMergeForLoopClosureRef_2 {
    #[inline]
    pub unsafe fn call(
        &self,
        k: Ptr<Ptr<ValueNode>>,
        lhs_val: Ptr<Ptr<ValueNode>>,
        rhs_val: Ptr<Ptr<ValueNode>>,
    ) -> bool {
        let mut keep_value = self.merge.call(*k, lhs_val, *rhs_val);
        if !keep_value && !(*lhs_val).is_null() && !(*rhs_val).is_null() {
            let l = (*lhs_val).unwrap_identities_mut();
            let r = (*rhs_val).unwrap_identities_mut();
            if l != *lhs_val || r != *rhs_val {
                *lhs_val.m() = l;
                keep_value = self.merge.call(*k, lhs_val, r);
            }
        }
        keep_value
    }
}
