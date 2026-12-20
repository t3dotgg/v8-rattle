// Copyright 2026 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/maglev/maglev-kna-map.h

use crate::lib::compare::{CmpUnspecifiedParam, lt_strong_ordering_2};
use crate::lib::new::launder;
use crate::lib::tuple::{forward_as_tuple, forward_as_tuple_9, tuple_1, tuple_1_2};
use crate::lib::utility::{PIECEWISE_CONSTRUCT, PairPropertyKey, cmp, pair};
use crate::src::base::logging::check_lt;
use crate::src::base::small_vector::{SmallVector, SmallVectorLeafNode_3};
use crate::src::copies::base::small_vector::INLINE_SIZE_64;
use crate::src::copies::lib::tuple::{TupleValueNode, cmp_value_node, eq_i32};
use crate::src::copies::lib::utility::eq_value_node;
use crate::src::copies::maglev::maglev_known_node_aspects::{
    MaybeEmptyAspectIncludesClosure, MaybeNullAspectIncludesClosure,
};
use crate::src::flags::flags::V8_FLAGS;
use crate::src::maglev::maglev_ir::{LoadFixedArrayElement, PropertyKey, ValueNode};
use crate::src::maglev::maglev_kna_map::{
    DefaultMergeFunc, EraseClosure, InternalNode, InternalNodePropertyKey, InternalNodeValueNode, KnaMap,
    KnaMapConstIteratorAvailableExpression, KnaMapConstIteratorNodeInfo, KnaMapConstIteratorValueNode,
    KnaMapConstIteratorValueNodeKnaMap, KnaMapConstIteratorValueNodePair, KnaMapConstIteratorValueNodeTuple,
    KnaMapDestructivelyMergeWithClosureAvailableExpression, KnaMapDestructivelyMergeWithClosureAvailableExpression_2,
    KnaMapDestructivelyMergeWithClosureNodeInfo, KnaMapDestructivelyMergeWithClosureNodeInfo_2,
    KnaMapDestructivelyMergeWithClosureValueNodeDefaultMergeFunc,
    KnaMapDestructivelyMergeWithClosureValueNodeDefaultMergeFuncPair,
    KnaMapDestructivelyMergeWithClosureValueNodeDefaultMergeFuncPair_2,
    KnaMapDestructivelyMergeWithClosureValueNodeDefaultMergeFuncTuple,
    KnaMapDestructivelyMergeWithClosureValueNodeDefaultMergeFuncTuple_2,
    KnaMapDestructivelyMergeWithClosureValueNodeDefaultMergeFunc_2,
    KnaMapDestructivelyMergeWithClosureValueNodeKnaMapMergeForLoopClosureMergeForLoopClosure,
    KnaMapDestructivelyMergeWithClosureValueNodeKnaMapMergeForLoopClosureMergeForLoopClosure_2,
    KnaMapDestructivelyMergeWithClosureValueNodeKnaMapMergeForLoopClosureMergeForLoopClosure_3,
    KnaMapDestructivelyMergeWithClosureValueNodeMergeForLoopClosure,
    KnaMapDestructivelyMergeWithClosureValueNodeMergeForLoopClosureRef,
    KnaMapDestructivelyMergeWithClosureValueNodeMergeForLoopClosureRef_2,
    KnaMapDestructivelyMergeWithClosureValueNodeMergeForLoopClosureRef_3,
    KnaMapDestructivelyMergeWithClosureValueNodeMergeForLoopClosure_2, KnaMapEraseIfClosure, KnaMapEraseIfClosureU32,
    KnaMapEraseIfClosureValueNodePair, KnaMapEraseIfClosureValueNodeTuple, KnaMapIterator, KnaMapPoolValueNode,
    KnaMapPropertyKey, KnaMapValueNode, LeafNode, LeafNodePropertyKey, NeverKeepLhsOnly, PathEntry,
    PathEntryPropertyKey, PathEntryValueNode, TreeNodeBase, TreeNodeBasePropertyKey,
};
use crate::src::maglev::maglev_known_node_aspects::{
    AvailableExpression, IsCompatibleWithLoopHeaderClosure,
    KnownNodeAspectsClearUnstableNodeAspectsForElementsTransitionClosure_2, KnownNodeAspectsClosure,
    KnownNodeAspectsMergeClosure, KnownNodeAspectsMergeClosure_2, KnownNodeAspectsMergeForLoopClosure,
    KnownNodeAspectsMergeForLoopClosure_10, KnownNodeAspectsMergeForLoopClosure_2,
    KnownNodeAspectsMergeForLoopClosure_3, KnownNodeAspectsMergeForLoopClosure_4,
    KnownNodeAspectsMergeForLoopClosure_5, KnownNodeAspectsRemoveBackedgeNodesIfClosure_2,
    KnownNodeAspectsRemoveBackedgeNodesIfClosure_6, NodeInfo, UnwrapIdentitiesAndPhisInKeysClosure,
};
use rt::offset_of;

pub const MIN_KEYS: usize = 8 / 2;

pub const MAX_CHILDREN: usize = 8 + 1;

/// With MIN_KEYS >= 2 (minimum internal branching factor >= 3, or 5 for
/// MAX_KEYS = 8), depth 12 supports > 4 * 5^12 (> 9e8) entries, far exceeding
/// any Maglev compilation unit.
pub const MAX_DEPTH: usize = 12;

impl KnaMap<*mut ValueNode, NodeInfo, 8, 9> {
    #[inline]
    pub unsafe fn construct(this: *mut Self, other: *const Self, mutate: *mut KnownNodeAspectsClosure) {
        let made = Self::new_copy(other);
        rt::copy_bytes(this as *mut u8, &raw const made as *const u8, offset_of!(Self, size) + size_of::<u32>());
        Self::mutate_values::<KnownNodeAspectsClosure>(this, mutate);
    }

    #[inline]
    pub unsafe fn try_emplace_value_node(
        this: *mut Self,
        k: *const *mut ValueNode,
    ) -> pair<KnaMapIterator<*mut ValueNode, NodeInfo>, bool> {
        let pair { first: ptr, second: inserted } = Self::insert_impl(this, k);
        pair::with_u1(<KnaMapIterator<*mut ValueNode, NodeInfo>>::new(ptr), inserted)
    }

    /// Rebuilds the map by applying `remap_key(const Key&)` to each key. If
    /// multiple keys map to the same normalized key, `combine(Value& dst, const
    /// Value& src)` merges subsequent colliding values into the first inserted
    /// value (visited in ascending original-key order).
    #[inline]
    pub unsafe fn remap_keys_with_combine(
        this: *mut Self,
        remap_key: *mut UnwrapIdentitiesAndPhisInKeysClosure,
        combine: impl Fn(*mut NodeInfo, *const NodeInfo) + Copy,
    ) {
        if (*this).root.is_null() {
            return;
        }
        let mut any_changed = false;
        let mut begin = Self::begin(this);
        let end = Self::end(this);
        while KnaMapConstIteratorNodeInfo::ne(&raw const begin, &raw const end) {
            let parts = KnaMapConstIteratorNodeInfo::deref(&raw const begin);
            let k = &raw const (*parts).first;
            if UnwrapIdentitiesAndPhisInKeysClosure::call(remap_key, *k) != *k {
                any_changed = true;
                break;
            }
            KnaMapConstIteratorNodeInfo::inc(&raw mut begin);
        }
        if !any_changed {
            return;
        }
        rt::scoped!(Self, remapped = Self::new((*this).pool));
        let mut begin_2 = Self::begin(this);
        let end_2 = Self::end(this);
        while KnaMapConstIteratorNodeInfo::ne(&raw const begin_2, &raw const end_2) {
            let parts = KnaMapConstIteratorNodeInfo::deref(&raw const begin_2);
            let k = &raw const (*parts).first;
            let v = &raw const (*parts).second;
            let pair { first: it, second: inserted } =
                Self::try_emplace::<*const NodeInfo, *const NodeInfo, tuple_1<*const NodeInfo>>(
                    &raw mut remapped,
                    &UnwrapIdentitiesAndPhisInKeysClosure::call(remap_key, *k),
                    v,
                );
            if !inserted {
                combine(&raw mut (*it.arrow()).second, v);
            }
            KnaMapConstIteratorNodeInfo::inc(&raw mut begin_2);
        }
        Self::assign_move(this, &raw mut remapped);
    }

    /// Destructively merges `rhs` into `*this` in ascending key order (`rhs` must
    /// be a distinct `KnaMap` instance):
    /// - Keys in both maps: `merge(const Key&, Value& lhs, const Value& rhs)` may
    ///   mutate `lhs` and returns true to keep the entry, or false to erase it.
    ///   For `Value == ValueNode*`, if `merge` returns false and either value is
    ///   an Identity wrapper, `lhs` is updated to `lhs->unwrap_identities()` and
    ///   `merge` is retried with the unwrapped values. When `KeepLhsOnlyFunc` is
    ///   `NeverKeepLhsOnly`, `can_skip_shared_range` skips shared roots and leaves
    ///   once value-type-specific survival and side-effect invariants are met.
    /// - Keys only in `*this`: `keep_lhs_only(const Key&, Value& lhs)` may mutate
    ///   `lhs` and returns true to keep the entry, or false to erase it.
    /// - Keys only in `rhs`: dropped.
    #[inline]
    pub unsafe fn destructively_merge_with(
        this: *mut Self,
        rhs: *const Self,
        merge: *mut KnownNodeAspectsMergeClosure,
        keep_lhs_only: *mut NeverKeepLhsOnly,
    ) {
        if (*this).root.is_null() {
            return;
        }
        if (*rhs).root.is_null() {
            Self::clear(this);
            return;
        }
        if Self::is_shared_with(this, rhs)
            && Self::can_skip_shared_range_const_iterator_value_node(Self::begin(this), Self::end(this), merge)
        {
            return;
        }
        let mut rhs_it = Self::begin(rhs);
        let mut rhs_end = Self::end(rhs);
        let mut eval_entry = KnaMapDestructivelyMergeWithClosureNodeInfo { merge, _of: std::marker::PhantomData };
        let process_leaf = KnaMapDestructivelyMergeWithClosureNodeInfo_2 {
            rhs_it: &raw mut rhs_it,
            rhs_end: &raw mut rhs_end,
            eval_entry: &raw mut eval_entry,
            keep_lhs_only,
            _of: std::marker::PhantomData,
        };
        if (*(*this).root).is_leaf {
            let mut leaf = (*this).root as *mut LeafNode<*mut ValueNode, NodeInfo>;
            let old_count = (*leaf).base.num_keys as usize;
            let write_idx = KnaMapDestructivelyMergeWithClosureNodeInfo_2::call(
                &raw const process_leaf,
                &raw mut leaf,
                (*leaf).base.ref_count == 1,
                move |l: *mut *mut LeafNode<*mut ValueNode, NodeInfo>| {
                    *l = Self::unshare_leaf(this, *l);
                    (*this).root = *l as *mut TreeNodeBase<*mut ValueNode, NodeInfo>;
                },
            );
            if write_idx == old_count {
                return;
            }
            if write_idx == 0 {
                Self::release(this, (*this).root);
                (*this).root = std::ptr::null_mut::<TreeNodeBase<*mut ValueNode, NodeInfo>>();
                (*this).size = 0;
                return;
            }
            (*leaf).base.num_keys = write_idx as u16;
            (*this).size = write_idx as u32;
            return;
        }
        rt::object!(
            SmallVector<*mut LeafNode<*mut ValueNode, NodeInfo>, 64>,
            old_leaves = <SmallVector<*mut LeafNode<*mut ValueNode, NodeInfo>, 64>>::construct::<{ INLINE_SIZE_64 }>()
        );
        Self::collect_leaves((*this).root, old_leaves);
        rt::object!(
            SmallVector<*mut LeafNode<*mut ValueNode, NodeInfo>, 64>,
            out_leaves = <SmallVector<*mut LeafNode<*mut ValueNode, NodeInfo>, 64>>::construct::<{ INLINE_SIZE_64 }>()
        );
        let mut tree_detached = false;
        let mut leaf_idx: usize = 0;
        let ensure_detached = {
            let tree_detached = &raw mut tree_detached;
            let leaf_idx = &raw const leaf_idx;
            move || {
                if *tree_detached {
                    return;
                }
                *tree_detached = true;
                for l in rt::values(
                    <SmallVector<*mut LeafNode<*mut ValueNode, NodeInfo>, 64>>::begin_mut(old_leaves),
                    <SmallVector<*mut LeafNode<*mut ValueNode, NodeInfo>, 64>>::end_mut(old_leaves),
                ) {
                    Self::add_ref(l as *mut TreeNodeBase<*mut ValueNode, NodeInfo>);
                }
                Self::release(this, (*this).root);
                (*this).root = std::ptr::null_mut::<TreeNodeBase<*mut ValueNode, NodeInfo>>();
                <SmallVector<*mut LeafNode<*mut ValueNode, NodeInfo>, 64>>::reserve(
                    out_leaves,
                    <SmallVector<*mut LeafNode<*mut ValueNode, NodeInfo>, 64>>::size(old_leaves),
                );
                let mut j: usize = 0;
                while j < *leaf_idx {
                    <SmallVector<*mut LeafNode<*mut ValueNode, NodeInfo>, 64>>::push_back(
                        out_leaves,
                        *<SmallVector<*mut LeafNode<*mut ValueNode, NodeInfo>, 64>>::index_mut(old_leaves, j),
                    );
                    j += 1;
                }
            }
        };
        let mut new_total_size: usize = 0;
        while leaf_idx < <SmallVector<*mut LeafNode<*mut ValueNode, NodeInfo>, 64>>::size(old_leaves) {
            'next: {
                let mut leaf =
                    *<SmallVector<*mut LeafNode<*mut ValueNode, NodeInfo>, 64>>::index_mut(old_leaves, leaf_idx);
                let old_count = (*leaf).base.num_keys as usize;
                let first_k = <LeafNode<*mut ValueNode, NodeInfo>>::key(leaf, 0);
                while KnaMapConstIteratorNodeInfo::ne(&raw const rhs_it, &raw const rhs_end)
                    && (*KnaMapConstIteratorNodeInfo::arrow(&raw const rhs_it)).first < *first_k
                {
                    KnaMapConstIteratorNodeInfo::inc(&raw mut rhs_it);
                }
                if KnaMapConstIteratorNodeInfo::ne(&raw const rhs_it, &raw const rhs_end)
                    && KnaMapConstIteratorNodeInfo::current_leaf(&raw const rhs_it)
                        == leaf as *const LeafNode<*mut ValueNode, NodeInfo>
                    && Self::can_skip_shared_range_value_node(
                        <LeafNode<*mut ValueNode, NodeInfo>>::entries_mut(leaf),
                        <LeafNode<*mut ValueNode, NodeInfo>>::entries_mut(leaf).add(old_count),
                        merge,
                    )
                {
                    KnaMapConstIteratorNodeInfo::skip_current_leaf(&raw mut rhs_it);
                    new_total_size = new_total_size.wrapping_add(old_count);
                    if tree_detached {
                        Self::append_or_coalesce_leaf(this, out_leaves, leaf);
                    }
                    break 'next;
                }
                let write_idx = KnaMapDestructivelyMergeWithClosureNodeInfo_2::call(
                    &raw const process_leaf,
                    &raw mut leaf,
                    tree_detached && (*leaf).base.ref_count == 1,
                    move |l: *mut *mut LeafNode<*mut ValueNode, NodeInfo>| {
                        ensure_detached();
                        if (**l).base.ref_count > 1 {
                            *l = Self::unshare_leaf(this, *l);
                        }
                    },
                );
                if write_idx == 0 {
                    ensure_detached();
                    Self::release(this, leaf as *mut TreeNodeBase<*mut ValueNode, NodeInfo>);
                    break 'next;
                }
                if write_idx < old_count {
                    (*leaf).base.num_keys = write_idx as u16;
                }
                new_total_size = new_total_size.wrapping_add(write_idx);
                if tree_detached {
                    Self::append_or_coalesce_leaf(this, out_leaves, leaf);
                }
            }
            leaf_idx = leaf_idx.wrapping_add(1);
        }
        if !tree_detached {
            return;
        }
        Self::build_tree_from_leaves::<{ MAX_CHILDREN }, { MIN_KEYS }>(this, out_leaves, new_total_size);
    }

    /// Returns true iff every entry `(k, a_val)` in `*this` (excluding entries
    /// where `is_empty(a_val)` is true) has a matching key `k` in `bs` with
    /// `compare(a_val, b_val)` returning true. Requires `compare(v, v) == true`
    /// (reflexivity) so shared subtrees and leaves can be skipped in O(1).
    #[inline]
    pub unsafe fn includes(
        this: *const Self,
        bs: *const Self,
        compare: Option<unsafe fn(*const NodeInfo, *const NodeInfo) -> bool>,
        is_empty: Option<unsafe fn(*const NodeInfo) -> bool>,
    ) -> bool {
        if Self::is_shared_with(this, bs) {
            return true;
        }
        let mut a = Self::begin(this);
        let mut b = Self::begin(bs);
        while KnaMapConstIteratorNodeInfo::ne(&raw const a, &Self::end(this)) {
            if KnaMapConstIteratorNodeInfo::ne(&raw const b, &Self::end(bs))
                && KnaMapConstIteratorNodeInfo::current_leaf(&raw const a)
                    == KnaMapConstIteratorNodeInfo::current_leaf(&raw const b)
                && KnaMapConstIteratorNodeInfo::current_index(&raw const a)
                    == KnaMapConstIteratorNodeInfo::current_index(&raw const b)
            {
                KnaMapConstIteratorNodeInfo::skip_current_leaf(&raw mut a);
                KnaMapConstIteratorNodeInfo::skip_current_leaf(&raw mut b);
                continue;
            }
            if rt::known(is_empty)(&raw const (*KnaMapConstIteratorNodeInfo::arrow(&raw const a)).second) {
                KnaMapConstIteratorNodeInfo::inc(&raw mut a);
                continue;
            }
            if KnaMapConstIteratorNodeInfo::eq(&raw const b, &Self::end(bs)) {
                return false;
            }
            while (*KnaMapConstIteratorNodeInfo::arrow(&raw const b)).first
                < (*KnaMapConstIteratorNodeInfo::arrow(&raw const a)).first
            {
                KnaMapConstIteratorNodeInfo::inc(&raw mut b);
                if KnaMapConstIteratorNodeInfo::eq(&raw const b, &Self::end(bs)) {
                    return false;
                }
            }
            if (*KnaMapConstIteratorNodeInfo::arrow(&raw const a)).first
                != (*KnaMapConstIteratorNodeInfo::arrow(&raw const b)).first
            {
                return false;
            }
            if !rt::known(compare)(
                &raw const (*KnaMapConstIteratorNodeInfo::arrow(&raw const a)).second,
                &raw const (*KnaMapConstIteratorNodeInfo::arrow(&raw const b)).second,
            ) {
                return false;
            }
            KnaMapConstIteratorNodeInfo::inc(&raw mut a);
            KnaMapConstIteratorNodeInfo::inc(&raw mut b);
        }
        true
    }

    /// LINT.IfChange(KnaMergeSkipShared)
    #[inline]
    pub unsafe fn can_skip_shared_range_value_node(
        first: *mut pair<*mut ValueNode, NodeInfo>,
        last: *mut pair<*mut ValueNode, NodeInfo>,
        merge: *mut KnownNodeAspectsMergeClosure,
    ) -> bool {
        // When two control-flow paths share the exact same `node_infos` tree or
        // leaf, merging any entry `(k, v)` with itself is idempotent and retains
        // the entry unless `v.no_info_available()` is true. However,
        // `KnownNodeAspects::Merge` has a side-effecting callback on the merge
        // lambda (`side_effects_require_invalidation |= ...`) whenever an entry
        // has unstable non-stale maps, so we must invoke `merge` on at least one
        // such entry to preserve that flag.
        if V8_FLAGS.trace_maglev_kna.to_bool() {
            return false;
        }
        let mut unstable_entry: *const pair<*mut ValueNode, NodeInfo> =
            std::ptr::null::<pair<*mut ValueNode, NodeInfo>>();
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
            KnownNodeAspectsMergeClosure::call(
                merge,
                (*unstable_entry).first,
                &raw mut temp_val,
                &raw const (*unstable_entry).second,
            );
        }
        true
    }

    #[inline]
    pub unsafe fn can_skip_shared_range_const_iterator_value_node(
        first: KnaMapConstIteratorNodeInfo,
        last: KnaMapConstIteratorNodeInfo,
        merge: *mut KnownNodeAspectsMergeClosure,
    ) -> bool {
        // When two control-flow paths share the exact same `node_infos` tree or
        // leaf, merging any entry `(k, v)` with itself is idempotent and retains
        // the entry unless `v.no_info_available()` is true. However,
        // `KnownNodeAspects::Merge` has a side-effecting callback on the merge
        // lambda (`side_effects_require_invalidation |= ...`) whenever an entry
        // has unstable non-stale maps, so we must invoke `merge` on at least one
        // such entry to preserve that flag.
        if V8_FLAGS.trace_maglev_kna.to_bool() {
            return false;
        }
        let mut unstable_entry: *const pair<*mut ValueNode, NodeInfo> =
            std::ptr::null::<pair<*mut ValueNode, NodeInfo>>();
        let mut it = first;
        while KnaMapConstIteratorNodeInfo::ne(&raw const it, &raw const last) {
            if NodeInfo::no_info_available(&raw const (*KnaMapConstIteratorNodeInfo::arrow(&raw const it)).second) {
                return false;
            }
            if unstable_entry.is_null()
                && NodeInfo::any_map_is_unstable(&raw const (*KnaMapConstIteratorNodeInfo::arrow(&raw const it)).second)
                && !NodeInfo::maps_are_stale(&raw const (*KnaMapConstIteratorNodeInfo::arrow(&raw const it)).second)
            {
                unstable_entry = KnaMapConstIteratorNodeInfo::deref(&raw const it);
            }
            KnaMapConstIteratorNodeInfo::inc(&raw mut it);
        }
        if !unstable_entry.is_null() {
            let mut temp_val = (*unstable_entry).second;
            KnownNodeAspectsMergeClosure::call(
                merge,
                (*unstable_entry).first,
                &raw mut temp_val,
                &raw const (*unstable_entry).second,
            );
        }
        true
    }

    // LINT.ThenChange(maglev-known-node-aspects.cc:KnaMergeSkipShared)

    /// Tests whether a tentatively mutated copy `a` (initialized from `b`) is
    /// identical to `b`, allowing `EraseIf`, `mutate_values`, and
    /// `DestructivelyMergeWith` to avoid unsharing a leaf when a callback leaves
    /// the value unchanged.
    #[inline]
    pub unsafe fn value_equals(a: *const NodeInfo, b: *const NodeInfo) -> bool { NodeInfo::eq(a, b) }

    #[inline]
    pub unsafe fn find_mutable_entry(this: *mut Self, k: *const *mut ValueNode) -> *mut pair<*mut ValueNode, NodeInfo> {
        if (*this).root.is_null() {
            return std::ptr::null_mut::<pair<*mut ValueNode, NodeInfo>>();
        }
        rt::local!(path, [PathEntry<*mut ValueNode, NodeInfo, 8, 9>; MAX_DEPTH]);
        let mut depth: usize = 0;
        let mut curr = (*this).root;
        while !(*curr).is_leaf {
            let internal = curr as *mut InternalNode<*mut ValueNode, NodeInfo, 8, 9>;
            let idx = Self::find_child_index(internal, k);
            *(path as *mut PathEntry<*mut ValueNode, NodeInfo, 8, 9>).add(depth) =
                PathEntry::<*mut ValueNode, NodeInfo, 8, 9> {
                    parent: internal,
                    child_idx: idx as u16,
                    _of: std::marker::PhantomData,
                };
            depth = depth.wrapping_add(1);
            curr = *(&raw mut (*internal).children as *mut *mut TreeNodeBase<*mut ValueNode, NodeInfo>).add(idx);
        }
        let mut leaf = curr as *mut LeafNode<*mut ValueNode, NodeInfo>;
        let pos = Self::lower_bound(leaf, k);
        if pos == (*leaf).base.num_keys as usize || *<LeafNode<*mut ValueNode, NodeInfo>>::key(leaf, pos) != *k {
            return std::ptr::null_mut::<pair<*mut ValueNode, NodeInfo>>();
        }
        leaf = Self::unshare_path_to_leaf(this, path as *mut PathEntry<*mut ValueNode, NodeInfo, 8, 9>, depth, leaf);
        <LeafNode<*mut ValueNode, NodeInfo>>::entries_mut(leaf).add(pos)
    }

    #[inline]
    pub unsafe fn insert_into_non_full_leaf_value_node_node_info(
        leaf: *mut LeafNode<*mut ValueNode, NodeInfo>,
        pos: usize,
        k: *const *mut ValueNode,
    ) -> *mut pair<*mut ValueNode, NodeInfo> {
        let entries = <LeafNode<*mut ValueNode, NodeInfo>>::entries_mut(leaf);
        let count = (*leaf).base.num_keys as usize;
        if pos < count {
            rt::new_at(entries.add(count), *entries.add(count - 1));
            let mut i = count - 1;
            while i > pos {
                pair::<*mut ValueNode, NodeInfo>::assign_move(entries.add(i), entries.add(i - 1));
                i -= 1;
            }
        }
        let res = rt::new_at(
            entries.add(pos),
            pair::<*mut ValueNode, NodeInfo>::with_pc::<tuple_1<*const *mut ValueNode>, *const *mut ValueNode>(
                PIECEWISE_CONSTRUCT,
                forward_as_tuple_9::<*const *mut ValueNode, tuple_1<*const *mut ValueNode>>(k),
                forward_as_tuple(),
            ),
        );
        (*leaf).base.num_keys = (count + 1) as u16;
        res
    }

    #[inline]
    pub unsafe fn mutate_values_rec_known_node_aspects_closure(
        this: *mut Self,
        curr: *mut TreeNodeBase<*mut ValueNode, NodeInfo>,
        path: *mut PathEntry<*mut ValueNode, NodeInfo, 8, 9>,
        depth: usize,
        mut path_unshared: bool,
        fn_: *mut KnownNodeAspectsClosure,
    ) {
        if (*curr).is_leaf {
            let mut leaf = curr as *mut LeafNode<*mut ValueNode, NodeInfo>;
            let mut unshared = path_unshared && (*leaf).base.ref_count == 1;
            let mut i: usize = 0;
            let n = (*leaf).base.num_keys as usize;
            while i < n {
                'next: {
                    if !unshared {
                        let mut temp_val = *<LeafNode<*mut ValueNode, NodeInfo>>::value(leaf, i);
                        KnownNodeAspectsClosure::call(
                            fn_,
                            *<LeafNode<*mut ValueNode, NodeInfo>>::key(leaf, i),
                            &raw mut temp_val,
                        );
                        if Self::value_equals(&raw const temp_val, <LeafNode<*mut ValueNode, NodeInfo>>::value(leaf, i))
                        {
                            break 'next;
                        }
                        leaf = Self::unshare_path_to_leaf(this, path, depth, leaf);
                        unshared = true;
                        *<LeafNode<*mut ValueNode, NodeInfo>>::value(leaf, i) = temp_val;
                        break 'next;
                    }
                    KnownNodeAspectsClosure::call(
                        fn_,
                        *<LeafNode<*mut ValueNode, NodeInfo>>::key(leaf, i),
                        <LeafNode<*mut ValueNode, NodeInfo>>::value(leaf, i),
                    );
                }
                i += 1;
            }
            return;
        }
        let mut internal = curr as *mut InternalNode<*mut ValueNode, NodeInfo, 8, 9>;
        let count = (*internal).base.num_keys as usize;
        let mut i: usize = 0;
        while i <= count {
            *path.add(depth) = PathEntry::<*mut ValueNode, NodeInfo, 8, 9> {
                parent: internal,
                child_idx: i as u16,
                _of: std::marker::PhantomData,
            };
            Self::mutate_values_rec_known_node_aspects_closure(
                this,
                *(&raw mut (*internal).children as *mut *mut TreeNodeBase<*mut ValueNode, NodeInfo>).add(i),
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
            i += 1;
        }
    }
}

impl KnaMap<*mut ValueNode, *mut ValueNode, 8, 9> {
    #[inline]
    pub unsafe fn new_move(other: *mut Self) -> Self {
        let this = Self { root: (*other).root, pool: (*other).pool, size: (*other).size };
        (*other).root = std::ptr::null_mut::<TreeNodeBase<*mut ValueNode, *mut ValueNode>>();
        (*other).size = 0;
        this
    }

    /// Visits entries in ascending key order, erasing those for which
    /// `pred(const Key&, Value&)` returns true. `pred` may mutate `Value&` in
    /// place for surviving entries. Preserves shared leaves when no entry in a
    /// leaf is erased or modified.
    #[inline]
    pub unsafe fn erase_if_clear_unstable_node_aspects_for_elements_transition_closure(
        this: *mut Self,
        pred: *mut KnownNodeAspectsClearUnstableNodeAspectsForElementsTransitionClosure_2,
    ) -> usize {
        if (*this).root.is_null() {
            return 0;
        }
        let process_leaf = KnaMapEraseIfClosure::<
            *mut ValueNode,
            *mut ValueNode,
            8,
            KnownNodeAspectsClearUnstableNodeAspectsForElementsTransitionClosure_2,
        > {
            pred,
            _of: std::marker::PhantomData,
        };
        if (*(*this).root).is_leaf {
            let mut leaf = (*this).root as *mut LeafNode<*mut ValueNode, *mut ValueNode>;
            let old_count = (*leaf).base.num_keys as usize;
            let write_idx = KnaMapEraseIfClosure::<
                *mut ValueNode,
                *mut ValueNode,
                8,
                KnownNodeAspectsClearUnstableNodeAspectsForElementsTransitionClosure_2,
            >::call_3(
                &raw const process_leaf,
                &raw mut leaf,
                (*leaf).base.ref_count == 1,
                move |l: *mut *mut LeafNode<*mut ValueNode, *mut ValueNode>| {
                    *l = Self::unshare_leaf(this, *l);
                    (*this).root = *l as *mut TreeNodeBase<*mut ValueNode, *mut ValueNode>;
                },
            );
            let erased = old_count.wrapping_sub(write_idx);
            if erased == 0 {
                return 0;
            }
            if write_idx == 0 {
                Self::release(this, (*this).root);
                (*this).root = std::ptr::null_mut::<TreeNodeBase<*mut ValueNode, *mut ValueNode>>();
                (*this).size = 0;
                return erased;
            }
            (*leaf).base.num_keys = write_idx as u16;
            (*this).size = (*this).size.wrapping_sub(erased as u32);
            return erased;
        }
        rt::object!(
            SmallVector<*mut LeafNode<*mut ValueNode, *mut ValueNode>, 64>,
            old_leaves =
                <SmallVector<*mut LeafNode<*mut ValueNode, *mut ValueNode>, 64>>::construct::<{ INLINE_SIZE_64 }>()
        );
        Self::collect_leaves((*this).root, old_leaves);
        rt::object!(
            SmallVector<*mut LeafNode<*mut ValueNode, *mut ValueNode>, 64>,
            out_leaves =
                <SmallVector<*mut LeafNode<*mut ValueNode, *mut ValueNode>, 64>>::construct::<{ INLINE_SIZE_64 }>()
        );
        let mut tree_detached = false;
        let mut leaf_idx: usize = 0;
        // Transfers ownership of all leaves from the internal tree to `old_leaves`
        // on the first mutation/erasure: increments each leaf's ref_count before
        // releasing `root` (which drops the internal nodes' references), so leaves
        // exclusively owned by `*this` end up with `ref_count == 1`.
        let ensure_detached = {
            let tree_detached = &raw mut tree_detached;
            let leaf_idx = &raw const leaf_idx;
            move || {
                if *tree_detached {
                    return;
                }
                *tree_detached = true;
                for l in rt::values(
                    <SmallVector<*mut LeafNode<*mut ValueNode, *mut ValueNode>, 64>>::begin_mut(old_leaves),
                    <SmallVector<*mut LeafNode<*mut ValueNode, *mut ValueNode>, 64>>::end_mut(old_leaves),
                ) {
                    Self::add_ref(l as *mut TreeNodeBase<*mut ValueNode, *mut ValueNode>);
                }
                Self::release(this, (*this).root);
                (*this).root = std::ptr::null_mut::<TreeNodeBase<*mut ValueNode, *mut ValueNode>>();
                <SmallVector<*mut LeafNode<*mut ValueNode, *mut ValueNode>, 64>>::reserve(
                    out_leaves,
                    <SmallVector<*mut LeafNode<*mut ValueNode, *mut ValueNode>, 64>>::size(old_leaves),
                );
                let mut j: usize = 0;
                while j < *leaf_idx {
                    <SmallVector<*mut LeafNode<*mut ValueNode, *mut ValueNode>, 64>>::push_back(
                        out_leaves,
                        *<SmallVector<*mut LeafNode<*mut ValueNode, *mut ValueNode>, 64>>::index_mut(old_leaves, j),
                    );
                    j += 1;
                }
            }
        };
        let old_total_size = (*this).size as usize;
        let mut new_total_size: usize = 0;
        while leaf_idx < <SmallVector<*mut LeafNode<*mut ValueNode, *mut ValueNode>, 64>>::size(old_leaves) {
            'next: {
                let mut leaf =
                    *<SmallVector<*mut LeafNode<*mut ValueNode, *mut ValueNode>, 64>>::index_mut(old_leaves, leaf_idx);
                let old_count = (*leaf).base.num_keys as usize;
                let write_idx = KnaMapEraseIfClosure::<
                    *mut ValueNode,
                    *mut ValueNode,
                    8,
                    KnownNodeAspectsClearUnstableNodeAspectsForElementsTransitionClosure_2,
                >::call_3(
                    &raw const process_leaf,
                    &raw mut leaf,
                    tree_detached && (*leaf).base.ref_count == 1,
                    move |l: *mut *mut LeafNode<*mut ValueNode, *mut ValueNode>| {
                        ensure_detached();
                        if (**l).base.ref_count > 1 {
                            *l = Self::unshare_leaf(this, *l);
                        }
                    },
                );
                if write_idx == 0 {
                    ensure_detached();
                    Self::release(this, leaf as *mut TreeNodeBase<*mut ValueNode, *mut ValueNode>);
                    break 'next;
                }
                if write_idx < old_count {
                    (*leaf).base.num_keys = write_idx as u16;
                }
                new_total_size = new_total_size.wrapping_add(write_idx);
                if tree_detached {
                    Self::append_or_coalesce_leaf(this, out_leaves, leaf);
                }
            }
            leaf_idx = leaf_idx.wrapping_add(1);
        }
        if !tree_detached {
            return 0;
        }
        Self::build_tree_from_leaves::<{ MAX_CHILDREN }, { MIN_KEYS }>(this, out_leaves, new_total_size);
        old_total_size.wrapping_sub(new_total_size)
    }

    #[inline]
    pub unsafe fn destructively_merge_with(
        this: *mut Self,
        rhs: *const Self,
        merge: *mut KnownNodeAspectsMergeForLoopClosure_4,
        keep_lhs_only: *mut NeverKeepLhsOnly,
    ) {
        if (*this).root.is_null() {
            return;
        }
        if (*rhs).root.is_null() {
            Self::clear(this);
            return;
        }
        if Self::is_shared_with(this, rhs)
            && Self::can_skip_shared_range::<
                KnaMapConstIteratorValueNode,
                *mut KnownNodeAspectsMergeForLoopClosure_4,
                true,
            >(Self::begin(this), Self::end(this), merge)
        {
            return;
        }
        let mut rhs_it = Self::begin(rhs);
        let mut rhs_end = Self::end(rhs);
        let mut eval_entry =
            KnaMapDestructivelyMergeWithClosureValueNodeMergeForLoopClosure { merge, _of: std::marker::PhantomData };
        let process_leaf = KnaMapDestructivelyMergeWithClosureValueNodeMergeForLoopClosure_2 {
            rhs_it: &raw mut rhs_it,
            rhs_end: &raw mut rhs_end,
            eval_entry: &raw mut eval_entry,
            keep_lhs_only,
            _of: std::marker::PhantomData,
        };
        if (*(*this).root).is_leaf {
            let mut leaf = (*this).root as *mut LeafNode<*mut ValueNode, *mut ValueNode>;
            let old_count = (*leaf).base.num_keys as usize;
            let write_idx = KnaMapDestructivelyMergeWithClosureValueNodeMergeForLoopClosure_2::call(
                &raw const process_leaf,
                &raw mut leaf,
                (*leaf).base.ref_count == 1,
                move |l: *mut *mut LeafNode<*mut ValueNode, *mut ValueNode>| {
                    *l = Self::unshare_leaf(this, *l);
                    (*this).root = *l as *mut TreeNodeBase<*mut ValueNode, *mut ValueNode>;
                },
            );
            if write_idx == old_count {
                return;
            }
            if write_idx == 0 {
                Self::release(this, (*this).root);
                (*this).root = std::ptr::null_mut::<TreeNodeBase<*mut ValueNode, *mut ValueNode>>();
                (*this).size = 0;
                return;
            }
            (*leaf).base.num_keys = write_idx as u16;
            (*this).size = write_idx as u32;
            return;
        }
        rt::object!(
            SmallVector<*mut LeafNode<*mut ValueNode, *mut ValueNode>, 64>,
            old_leaves =
                <SmallVector<*mut LeafNode<*mut ValueNode, *mut ValueNode>, 64>>::construct::<{ INLINE_SIZE_64 }>()
        );
        Self::collect_leaves((*this).root, old_leaves);
        rt::object!(
            SmallVector<*mut LeafNode<*mut ValueNode, *mut ValueNode>, 64>,
            out_leaves =
                <SmallVector<*mut LeafNode<*mut ValueNode, *mut ValueNode>, 64>>::construct::<{ INLINE_SIZE_64 }>()
        );
        let mut tree_detached = false;
        let mut leaf_idx: usize = 0;
        let ensure_detached = {
            let tree_detached = &raw mut tree_detached;
            let leaf_idx = &raw const leaf_idx;
            move || {
                if *tree_detached {
                    return;
                }
                *tree_detached = true;
                for l in rt::values(
                    <SmallVector<*mut LeafNode<*mut ValueNode, *mut ValueNode>, 64>>::begin_mut(old_leaves),
                    <SmallVector<*mut LeafNode<*mut ValueNode, *mut ValueNode>, 64>>::end_mut(old_leaves),
                ) {
                    Self::add_ref(l as *mut TreeNodeBase<*mut ValueNode, *mut ValueNode>);
                }
                Self::release(this, (*this).root);
                (*this).root = std::ptr::null_mut::<TreeNodeBase<*mut ValueNode, *mut ValueNode>>();
                <SmallVector<*mut LeafNode<*mut ValueNode, *mut ValueNode>, 64>>::reserve(
                    out_leaves,
                    <SmallVector<*mut LeafNode<*mut ValueNode, *mut ValueNode>, 64>>::size(old_leaves),
                );
                let mut j: usize = 0;
                while j < *leaf_idx {
                    <SmallVector<*mut LeafNode<*mut ValueNode, *mut ValueNode>, 64>>::push_back(
                        out_leaves,
                        *<SmallVector<*mut LeafNode<*mut ValueNode, *mut ValueNode>, 64>>::index_mut(old_leaves, j),
                    );
                    j += 1;
                }
            }
        };
        let mut new_total_size: usize = 0;
        while leaf_idx < <SmallVector<*mut LeafNode<*mut ValueNode, *mut ValueNode>, 64>>::size(old_leaves) {
            'next: {
                let mut leaf =
                    *<SmallVector<*mut LeafNode<*mut ValueNode, *mut ValueNode>, 64>>::index_mut(old_leaves, leaf_idx);
                let old_count = (*leaf).base.num_keys as usize;
                let first_k = <LeafNode<*mut ValueNode, *mut ValueNode>>::key(leaf, 0);
                while KnaMapConstIteratorValueNode::ne(&raw const rhs_it, &raw const rhs_end)
                    && (*KnaMapConstIteratorValueNode::arrow(&raw const rhs_it)).first < *first_k
                {
                    KnaMapConstIteratorValueNode::inc(&raw mut rhs_it);
                }
                if KnaMapConstIteratorValueNode::ne(&raw const rhs_it, &raw const rhs_end)
                    && KnaMapConstIteratorValueNode::current_leaf(&raw const rhs_it)
                        == leaf as *const LeafNode<*mut ValueNode, *mut ValueNode>
                    && Self::can_skip_shared_range::<
                        *mut pair<*mut ValueNode, *mut ValueNode>,
                        *mut KnownNodeAspectsMergeForLoopClosure_4,
                        true,
                    >(
                        <LeafNode<*mut ValueNode, *mut ValueNode>>::entries_mut(leaf),
                        <LeafNode<*mut ValueNode, *mut ValueNode>>::entries_mut(leaf).add(old_count),
                        merge,
                    )
                {
                    KnaMapConstIteratorValueNode::skip_current_leaf(&raw mut rhs_it);
                    new_total_size = new_total_size.wrapping_add(old_count);
                    if tree_detached {
                        Self::append_or_coalesce_leaf(this, out_leaves, leaf);
                    }
                    break 'next;
                }
                let write_idx = KnaMapDestructivelyMergeWithClosureValueNodeMergeForLoopClosure_2::call(
                    &raw const process_leaf,
                    &raw mut leaf,
                    tree_detached && (*leaf).base.ref_count == 1,
                    move |l: *mut *mut LeafNode<*mut ValueNode, *mut ValueNode>| {
                        ensure_detached();
                        if (**l).base.ref_count > 1 {
                            *l = Self::unshare_leaf(this, *l);
                        }
                    },
                );
                if write_idx == 0 {
                    ensure_detached();
                    Self::release(this, leaf as *mut TreeNodeBase<*mut ValueNode, *mut ValueNode>);
                    break 'next;
                }
                if write_idx < old_count {
                    (*leaf).base.num_keys = write_idx as u16;
                }
                new_total_size = new_total_size.wrapping_add(write_idx);
                if tree_detached {
                    Self::append_or_coalesce_leaf(this, out_leaves, leaf);
                }
            }
            leaf_idx = leaf_idx.wrapping_add(1);
        }
        if !tree_detached {
            return;
        }
        Self::build_tree_from_leaves::<{ MAX_CHILDREN }, { MIN_KEYS }>(this, out_leaves, new_total_size);
    }

    #[inline]
    pub unsafe fn destructively_merge_with_merge_for_loop_closure(
        this: *mut Self,
        rhs: *const Self,
        merge: *mut KnownNodeAspectsMergeForLoopClosure_2,
        keep_lhs_only: *mut KnownNodeAspectsMergeForLoopClosure,
    ) {
        if (*this).root.is_null() {
            return;
        }
        if (*rhs).root.is_null() {
            Self::erase_if::<KnaMapDestructivelyMergeWithClosureValueNodeMergeForLoopClosureRef>(
                this,
                &mut KnaMapDestructivelyMergeWithClosureValueNodeMergeForLoopClosureRef {
                    keep_lhs_only,
                    _of: std::marker::PhantomData,
                },
            );
            return;
        }
        if Self::is_shared_with(this, rhs)
            && Self::can_skip_shared_range::<
                KnaMapConstIteratorValueNode,
                *mut KnownNodeAspectsMergeForLoopClosure_2,
                false,
            >(Self::begin(this), Self::end(this), merge)
        {
            return;
        }
        let mut rhs_it = Self::begin(rhs);
        let mut rhs_end = Self::end(rhs);
        let mut eval_entry = KnaMapDestructivelyMergeWithClosureValueNodeMergeForLoopClosureRef_2 {
            merge,
            _of: std::marker::PhantomData,
        };
        let process_leaf = KnaMapDestructivelyMergeWithClosureValueNodeMergeForLoopClosureRef_3 {
            rhs_it: &raw mut rhs_it,
            rhs_end: &raw mut rhs_end,
            eval_entry: &raw mut eval_entry,
            keep_lhs_only,
            _of: std::marker::PhantomData,
        };
        if (*(*this).root).is_leaf {
            let mut leaf = (*this).root as *mut LeafNode<*mut ValueNode, *mut ValueNode>;
            let old_count = (*leaf).base.num_keys as usize;
            let write_idx = KnaMapDestructivelyMergeWithClosureValueNodeMergeForLoopClosureRef_3::call(
                &raw const process_leaf,
                &raw mut leaf,
                (*leaf).base.ref_count == 1,
                move |l: *mut *mut LeafNode<*mut ValueNode, *mut ValueNode>| {
                    *l = Self::unshare_leaf(this, *l);
                    (*this).root = *l as *mut TreeNodeBase<*mut ValueNode, *mut ValueNode>;
                },
            );
            if write_idx == old_count {
                return;
            }
            if write_idx == 0 {
                Self::release(this, (*this).root);
                (*this).root = std::ptr::null_mut::<TreeNodeBase<*mut ValueNode, *mut ValueNode>>();
                (*this).size = 0;
                return;
            }
            (*leaf).base.num_keys = write_idx as u16;
            (*this).size = write_idx as u32;
            return;
        }
        rt::object!(
            SmallVector<*mut LeafNode<*mut ValueNode, *mut ValueNode>, 64>,
            old_leaves =
                <SmallVector<*mut LeafNode<*mut ValueNode, *mut ValueNode>, 64>>::construct::<{ INLINE_SIZE_64 }>()
        );
        Self::collect_leaves((*this).root, old_leaves);
        rt::object!(
            SmallVector<*mut LeafNode<*mut ValueNode, *mut ValueNode>, 64>,
            out_leaves =
                <SmallVector<*mut LeafNode<*mut ValueNode, *mut ValueNode>, 64>>::construct::<{ INLINE_SIZE_64 }>()
        );
        let mut tree_detached = false;
        let mut leaf_idx: usize = 0;
        let ensure_detached = {
            let tree_detached = &raw mut tree_detached;
            let leaf_idx = &raw const leaf_idx;
            move || {
                if *tree_detached {
                    return;
                }
                *tree_detached = true;
                for l in rt::values(
                    <SmallVector<*mut LeafNode<*mut ValueNode, *mut ValueNode>, 64>>::begin_mut(old_leaves),
                    <SmallVector<*mut LeafNode<*mut ValueNode, *mut ValueNode>, 64>>::end_mut(old_leaves),
                ) {
                    Self::add_ref(l as *mut TreeNodeBase<*mut ValueNode, *mut ValueNode>);
                }
                Self::release(this, (*this).root);
                (*this).root = std::ptr::null_mut::<TreeNodeBase<*mut ValueNode, *mut ValueNode>>();
                <SmallVector<*mut LeafNode<*mut ValueNode, *mut ValueNode>, 64>>::reserve(
                    out_leaves,
                    <SmallVector<*mut LeafNode<*mut ValueNode, *mut ValueNode>, 64>>::size(old_leaves),
                );
                let mut j: usize = 0;
                while j < *leaf_idx {
                    <SmallVector<*mut LeafNode<*mut ValueNode, *mut ValueNode>, 64>>::push_back(
                        out_leaves,
                        *<SmallVector<*mut LeafNode<*mut ValueNode, *mut ValueNode>, 64>>::index_mut(old_leaves, j),
                    );
                    j += 1;
                }
            }
        };
        let mut new_total_size: usize = 0;
        while leaf_idx < <SmallVector<*mut LeafNode<*mut ValueNode, *mut ValueNode>, 64>>::size(old_leaves) {
            'next: {
                let mut leaf =
                    *<SmallVector<*mut LeafNode<*mut ValueNode, *mut ValueNode>, 64>>::index_mut(old_leaves, leaf_idx);
                let old_count = (*leaf).base.num_keys as usize;
                let first_k = <LeafNode<*mut ValueNode, *mut ValueNode>>::key(leaf, 0);
                while KnaMapConstIteratorValueNode::ne(&raw const rhs_it, &raw const rhs_end)
                    && (*KnaMapConstIteratorValueNode::arrow(&raw const rhs_it)).first < *first_k
                {
                    KnaMapConstIteratorValueNode::inc(&raw mut rhs_it);
                }
                if KnaMapConstIteratorValueNode::ne(&raw const rhs_it, &raw const rhs_end)
                    && KnaMapConstIteratorValueNode::current_leaf(&raw const rhs_it)
                        == leaf as *const LeafNode<*mut ValueNode, *mut ValueNode>
                    && Self::can_skip_shared_range::<
                        *mut pair<*mut ValueNode, *mut ValueNode>,
                        *mut KnownNodeAspectsMergeForLoopClosure_2,
                        false,
                    >(
                        <LeafNode<*mut ValueNode, *mut ValueNode>>::entries_mut(leaf),
                        <LeafNode<*mut ValueNode, *mut ValueNode>>::entries_mut(leaf).add(old_count),
                        merge,
                    )
                {
                    KnaMapConstIteratorValueNode::skip_current_leaf(&raw mut rhs_it);
                    new_total_size = new_total_size.wrapping_add(old_count);
                    if tree_detached {
                        Self::append_or_coalesce_leaf(this, out_leaves, leaf);
                    }
                    break 'next;
                }
                let write_idx = KnaMapDestructivelyMergeWithClosureValueNodeMergeForLoopClosureRef_3::call(
                    &raw const process_leaf,
                    &raw mut leaf,
                    tree_detached && (*leaf).base.ref_count == 1,
                    move |l: *mut *mut LeafNode<*mut ValueNode, *mut ValueNode>| {
                        ensure_detached();
                        if (**l).base.ref_count > 1 {
                            *l = Self::unshare_leaf(this, *l);
                        }
                    },
                );
                if write_idx == 0 {
                    ensure_detached();
                    Self::release(this, leaf as *mut TreeNodeBase<*mut ValueNode, *mut ValueNode>);
                    break 'next;
                }
                if write_idx < old_count {
                    (*leaf).base.num_keys = write_idx as u16;
                }
                new_total_size = new_total_size.wrapping_add(write_idx);
                if tree_detached {
                    Self::append_or_coalesce_leaf(this, out_leaves, leaf);
                }
            }
            leaf_idx = leaf_idx.wrapping_add(1);
        }
        if !tree_detached {
            return;
        }
        Self::build_tree_from_leaves::<{ MAX_CHILDREN }, { MIN_KEYS }>(this, out_leaves, new_total_size);
    }

    #[inline]
    pub unsafe fn destructively_merge_with_default_merge_func(
        this: *mut Self,
        rhs: *const Self,
        merge: *mut DefaultMergeFunc,
        keep_lhs_only: *mut NeverKeepLhsOnly,
    ) {
        if (*this).root.is_null() {
            return;
        }
        if (*rhs).root.is_null() {
            Self::clear(this);
            return;
        }
        if Self::is_shared_with(this, rhs)
            && Self::can_skip_shared_range::<KnaMapConstIteratorValueNode, DefaultMergeFunc, true>(
                Self::begin(this),
                Self::end(this),
                *merge,
            )
        {
            return;
        }
        let mut rhs_it = Self::begin(rhs);
        let mut rhs_end = Self::end(rhs);
        let mut eval_entry =
            KnaMapDestructivelyMergeWithClosureValueNodeDefaultMergeFunc { merge, _of: std::marker::PhantomData };
        let process_leaf = KnaMapDestructivelyMergeWithClosureValueNodeDefaultMergeFunc_2 {
            rhs_it: &raw mut rhs_it,
            rhs_end: &raw mut rhs_end,
            eval_entry: &raw mut eval_entry,
            keep_lhs_only,
            _of: std::marker::PhantomData,
        };
        if (*(*this).root).is_leaf {
            let mut leaf = (*this).root as *mut LeafNode<*mut ValueNode, *mut ValueNode>;
            let old_count = (*leaf).base.num_keys as usize;
            let write_idx = KnaMapDestructivelyMergeWithClosureValueNodeDefaultMergeFunc_2::call(
                &raw const process_leaf,
                &raw mut leaf,
                (*leaf).base.ref_count == 1,
                move |l: *mut *mut LeafNode<*mut ValueNode, *mut ValueNode>| {
                    *l = Self::unshare_leaf(this, *l);
                    (*this).root = *l as *mut TreeNodeBase<*mut ValueNode, *mut ValueNode>;
                },
            );
            if write_idx == old_count {
                return;
            }
            if write_idx == 0 {
                Self::release(this, (*this).root);
                (*this).root = std::ptr::null_mut::<TreeNodeBase<*mut ValueNode, *mut ValueNode>>();
                (*this).size = 0;
                return;
            }
            (*leaf).base.num_keys = write_idx as u16;
            (*this).size = write_idx as u32;
            return;
        }
        rt::object!(
            SmallVector<*mut LeafNode<*mut ValueNode, *mut ValueNode>, 64>,
            old_leaves =
                <SmallVector<*mut LeafNode<*mut ValueNode, *mut ValueNode>, 64>>::construct::<{ INLINE_SIZE_64 }>()
        );
        Self::collect_leaves((*this).root, old_leaves);
        rt::object!(
            SmallVector<*mut LeafNode<*mut ValueNode, *mut ValueNode>, 64>,
            out_leaves =
                <SmallVector<*mut LeafNode<*mut ValueNode, *mut ValueNode>, 64>>::construct::<{ INLINE_SIZE_64 }>()
        );
        let mut tree_detached = false;
        let mut leaf_idx: usize = 0;
        let ensure_detached = {
            let tree_detached = &raw mut tree_detached;
            let leaf_idx = &raw const leaf_idx;
            move || {
                if *tree_detached {
                    return;
                }
                *tree_detached = true;
                for l in rt::values(
                    <SmallVector<*mut LeafNode<*mut ValueNode, *mut ValueNode>, 64>>::begin_mut(old_leaves),
                    <SmallVector<*mut LeafNode<*mut ValueNode, *mut ValueNode>, 64>>::end_mut(old_leaves),
                ) {
                    Self::add_ref(l as *mut TreeNodeBase<*mut ValueNode, *mut ValueNode>);
                }
                Self::release(this, (*this).root);
                (*this).root = std::ptr::null_mut::<TreeNodeBase<*mut ValueNode, *mut ValueNode>>();
                <SmallVector<*mut LeafNode<*mut ValueNode, *mut ValueNode>, 64>>::reserve(
                    out_leaves,
                    <SmallVector<*mut LeafNode<*mut ValueNode, *mut ValueNode>, 64>>::size(old_leaves),
                );
                let mut j: usize = 0;
                while j < *leaf_idx {
                    <SmallVector<*mut LeafNode<*mut ValueNode, *mut ValueNode>, 64>>::push_back(
                        out_leaves,
                        *<SmallVector<*mut LeafNode<*mut ValueNode, *mut ValueNode>, 64>>::index_mut(old_leaves, j),
                    );
                    j += 1;
                }
            }
        };
        let mut new_total_size: usize = 0;
        while leaf_idx < <SmallVector<*mut LeafNode<*mut ValueNode, *mut ValueNode>, 64>>::size(old_leaves) {
            'next: {
                let mut leaf =
                    *<SmallVector<*mut LeafNode<*mut ValueNode, *mut ValueNode>, 64>>::index_mut(old_leaves, leaf_idx);
                let old_count = (*leaf).base.num_keys as usize;
                let first_k = <LeafNode<*mut ValueNode, *mut ValueNode>>::key(leaf, 0);
                while KnaMapConstIteratorValueNode::ne(&raw const rhs_it, &raw const rhs_end)
                    && (*KnaMapConstIteratorValueNode::arrow(&raw const rhs_it)).first < *first_k
                {
                    KnaMapConstIteratorValueNode::inc(&raw mut rhs_it);
                }
                if KnaMapConstIteratorValueNode::ne(&raw const rhs_it, &raw const rhs_end)
                    && KnaMapConstIteratorValueNode::current_leaf(&raw const rhs_it)
                        == leaf as *const LeafNode<*mut ValueNode, *mut ValueNode>
                    && Self::can_skip_shared_range::<*mut pair<*mut ValueNode, *mut ValueNode>, DefaultMergeFunc, true>(
                        <LeafNode<*mut ValueNode, *mut ValueNode>>::entries_mut(leaf),
                        <LeafNode<*mut ValueNode, *mut ValueNode>>::entries_mut(leaf).add(old_count),
                        *merge,
                    )
                {
                    KnaMapConstIteratorValueNode::skip_current_leaf(&raw mut rhs_it);
                    new_total_size = new_total_size.wrapping_add(old_count);
                    if tree_detached {
                        Self::append_or_coalesce_leaf(this, out_leaves, leaf);
                    }
                    break 'next;
                }
                let write_idx = KnaMapDestructivelyMergeWithClosureValueNodeDefaultMergeFunc_2::call(
                    &raw const process_leaf,
                    &raw mut leaf,
                    tree_detached && (*leaf).base.ref_count == 1,
                    move |l: *mut *mut LeafNode<*mut ValueNode, *mut ValueNode>| {
                        ensure_detached();
                        if (**l).base.ref_count > 1 {
                            *l = Self::unshare_leaf(this, *l);
                        }
                    },
                );
                if write_idx == 0 {
                    ensure_detached();
                    Self::release(this, leaf as *mut TreeNodeBase<*mut ValueNode, *mut ValueNode>);
                    break 'next;
                }
                if write_idx < old_count {
                    (*leaf).base.num_keys = write_idx as u16;
                }
                new_total_size = new_total_size.wrapping_add(write_idx);
                if tree_detached {
                    Self::append_or_coalesce_leaf(this, out_leaves, leaf);
                }
            }
            leaf_idx = leaf_idx.wrapping_add(1);
        }
        if !tree_detached {
            return;
        }
        Self::build_tree_from_leaves::<{ MAX_CHILDREN }, { MIN_KEYS }>(this, out_leaves, new_total_size);
    }

    #[inline]
    pub unsafe fn includes(
        this: *const Self,
        bs: *const Self,
        compare: Option<unsafe fn(*mut ValueNode, *mut ValueNode) -> bool>,
    ) -> bool {
        if Self::is_shared_with(this, bs) {
            return true;
        }
        let mut a = Self::begin(this);
        let mut b = Self::begin(bs);
        while KnaMapConstIteratorValueNode::ne(&raw const a, &Self::end(this)) {
            if KnaMapConstIteratorValueNode::ne(&raw const b, &Self::end(bs))
                && KnaMapConstIteratorValueNode::current_leaf(&raw const a)
                    == KnaMapConstIteratorValueNode::current_leaf(&raw const b)
                && KnaMapConstIteratorValueNode::current_index(&raw const a)
                    == KnaMapConstIteratorValueNode::current_index(&raw const b)
            {
                KnaMapConstIteratorValueNode::skip_current_leaf(&raw mut a);
                KnaMapConstIteratorValueNode::skip_current_leaf(&raw mut b);
                continue;
            }
            if KnaMapConstIteratorValueNode::eq(&raw const b, &Self::end(bs)) {
                return false;
            }
            while (*KnaMapConstIteratorValueNode::arrow(&raw const b)).first
                < (*KnaMapConstIteratorValueNode::arrow(&raw const a)).first
            {
                KnaMapConstIteratorValueNode::inc(&raw mut b);
                if KnaMapConstIteratorValueNode::eq(&raw const b, &Self::end(bs)) {
                    return false;
                }
            }
            if (*KnaMapConstIteratorValueNode::arrow(&raw const a)).first
                != (*KnaMapConstIteratorValueNode::arrow(&raw const b)).first
            {
                return false;
            }
            if !rt::known(compare)(
                (*KnaMapConstIteratorValueNode::arrow(&raw const a)).second,
                (*KnaMapConstIteratorValueNode::arrow(&raw const b)).second,
            ) {
                return false;
            }
            KnaMapConstIteratorValueNode::inc(&raw mut a);
            KnaMapConstIteratorValueNode::inc(&raw mut b);
        }
        true
    }

    #[inline]
    pub unsafe fn insert_into_non_full_leaf_value_node_value_node(
        leaf: *mut LeafNode<*mut ValueNode, *mut ValueNode>,
        pos: usize,
        k: *const *mut ValueNode,
    ) -> *mut pair<*mut ValueNode, *mut ValueNode> {
        let entries = <LeafNode<*mut ValueNode, *mut ValueNode>>::entries_mut(leaf);
        let count = (*leaf).base.num_keys as usize;
        if pos < count {
            rt::new_at(entries.add(count), *entries.add(count - 1));
            let mut i = count - 1;
            while i > pos {
                pair::<*mut ValueNode, *mut ValueNode>::assign_move(entries.add(i), entries.add(i - 1));
                i -= 1;
            }
        }
        let res = rt::new_at(
            entries.add(pos),
            pair::<*mut ValueNode, *mut ValueNode>::with_pc_tuple(
                PIECEWISE_CONSTRUCT,
                forward_as_tuple_9::<*const *mut ValueNode, tuple_1<*const *mut ValueNode>>(k),
                forward_as_tuple(),
            ),
        );
        (*leaf).base.num_keys = (count + 1) as u16;
        res
    }
}

impl KnaMapValueNode {
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { (*this).size as usize }

    #[inline]
    pub unsafe fn erase_if(this: *mut Self, pred: *mut KnownNodeAspectsRemoveBackedgeNodesIfClosure_6) -> usize {
        if (*this).root.is_null() {
            return 0;
        }
        let process_leaf = KnaMapEraseIfClosureValueNodePair { pred, _of: std::marker::PhantomData };
        if (*(*this).root).is_leaf {
            let mut leaf = (*this).root as *mut LeafNode<pair<*mut ValueNode, *mut ValueNode>, *mut ValueNode>;
            let old_count = (*leaf).base.num_keys as usize;
            let write_idx = KnaMapEraseIfClosureValueNodePair::call(
                &raw const process_leaf,
                &raw mut leaf,
                (*leaf).base.ref_count == 1,
                move |l: *mut *mut LeafNode<pair<*mut ValueNode, *mut ValueNode>, *mut ValueNode>| {
                    *l = Self::unshare_leaf(this, *l);
                    (*this).root = *l as *mut TreeNodeBase<pair<*mut ValueNode, *mut ValueNode>, *mut ValueNode>;
                },
            );
            let erased = old_count.wrapping_sub(write_idx);
            if erased == 0 {
                return 0;
            }
            if write_idx == 0 {
                Self::release(this, (*this).root);
                (*this).root =
                    std::ptr::null_mut::<TreeNodeBase<pair<*mut ValueNode, *mut ValueNode>, *mut ValueNode>>();
                (*this).size = 0;
                return erased;
            }
            (*leaf).base.num_keys = write_idx as u16;
            (*this).size = (*this).size.wrapping_sub(erased as u32);
            return erased;
        }
        rt::object!(SmallVectorLeafNode_3, old_leaves = SmallVectorLeafNode_3::construct::<{ INLINE_SIZE_64 }>());
        Self::collect_leaves((*this).root, old_leaves);
        rt::object!(SmallVectorLeafNode_3, out_leaves = SmallVectorLeafNode_3::construct::<{ INLINE_SIZE_64 }>());
        let mut tree_detached = false;
        let mut leaf_idx: usize = 0;
        // Transfers ownership of all leaves from the internal tree to `old_leaves`
        // on the first mutation/erasure: increments each leaf's ref_count before
        // releasing `root` (which drops the internal nodes' references), so leaves
        // exclusively owned by `*this` end up with `ref_count == 1`.
        let ensure_detached = {
            let tree_detached = &raw mut tree_detached;
            let leaf_idx = &raw const leaf_idx;
            move || {
                if *tree_detached {
                    return;
                }
                *tree_detached = true;
                for l in
                    rt::values(SmallVectorLeafNode_3::begin_mut(old_leaves), SmallVectorLeafNode_3::end_mut(old_leaves))
                {
                    Self::add_ref(l as *mut TreeNodeBase<pair<*mut ValueNode, *mut ValueNode>, *mut ValueNode>);
                }
                Self::release(this, (*this).root);
                (*this).root =
                    std::ptr::null_mut::<TreeNodeBase<pair<*mut ValueNode, *mut ValueNode>, *mut ValueNode>>();
                SmallVectorLeafNode_3::reserve(out_leaves, SmallVectorLeafNode_3::size(old_leaves));
                let mut j: usize = 0;
                while j < *leaf_idx {
                    SmallVectorLeafNode_3::push_back(out_leaves, *SmallVectorLeafNode_3::index_mut(old_leaves, j));
                    j += 1;
                }
            }
        };
        let old_total_size = (*this).size as usize;
        let mut new_total_size: usize = 0;
        while leaf_idx < SmallVectorLeafNode_3::size(old_leaves) {
            'next: {
                let mut leaf = *SmallVectorLeafNode_3::index_mut(old_leaves, leaf_idx);
                let old_count = (*leaf).base.num_keys as usize;
                let write_idx = KnaMapEraseIfClosureValueNodePair::call(
                    &raw const process_leaf,
                    &raw mut leaf,
                    tree_detached && (*leaf).base.ref_count == 1,
                    move |l: *mut *mut LeafNode<pair<*mut ValueNode, *mut ValueNode>, *mut ValueNode>| {
                        ensure_detached();
                        if (**l).base.ref_count > 1 {
                            *l = Self::unshare_leaf(this, *l);
                        }
                    },
                );
                if write_idx == 0 {
                    ensure_detached();
                    Self::release(
                        this,
                        leaf as *mut TreeNodeBase<pair<*mut ValueNode, *mut ValueNode>, *mut ValueNode>,
                    );
                    break 'next;
                }
                if write_idx < old_count {
                    (*leaf).base.num_keys = write_idx as u16;
                }
                new_total_size = new_total_size.wrapping_add(write_idx);
                if tree_detached {
                    Self::append_or_coalesce_leaf_2(this, out_leaves, leaf);
                }
            }
            leaf_idx = leaf_idx.wrapping_add(1);
        }
        if !tree_detached {
            return 0;
        }
        Self::build_tree_from_leaves::<{ MAX_CHILDREN }, { MIN_KEYS }>(this, out_leaves, new_total_size);
        old_total_size.wrapping_sub(new_total_size)
    }

    #[inline]
    pub unsafe fn destructively_merge_with(
        this: *mut Self,
        rhs: *const Self,
        merge: *mut DefaultMergeFunc,
        keep_lhs_only: *mut NeverKeepLhsOnly,
    ) {
        if (*this).root.is_null() {
            return;
        }
        if (*rhs).root.is_null() {
            Self::clear(this);
            return;
        }
        if Self::is_shared_with(this, rhs)
            && Self::can_skip_shared_range::<KnaMapConstIteratorValueNodePair, DefaultMergeFunc, true>(
                Self::begin(this),
                Self::end(this),
                *merge,
            )
        {
            return;
        }
        let mut rhs_it = Self::begin(rhs);
        let mut rhs_end = Self::end(rhs);
        let mut eval_entry =
            KnaMapDestructivelyMergeWithClosureValueNodeDefaultMergeFuncPair { merge, _of: std::marker::PhantomData };
        let process_leaf = KnaMapDestructivelyMergeWithClosureValueNodeDefaultMergeFuncPair_2 {
            rhs_it: &raw mut rhs_it,
            rhs_end: &raw mut rhs_end,
            eval_entry: &raw mut eval_entry,
            keep_lhs_only,
            _of: std::marker::PhantomData,
        };
        if (*(*this).root).is_leaf {
            let mut leaf = (*this).root as *mut LeafNode<pair<*mut ValueNode, *mut ValueNode>, *mut ValueNode>;
            let old_count = (*leaf).base.num_keys as usize;
            let write_idx = KnaMapDestructivelyMergeWithClosureValueNodeDefaultMergeFuncPair_2::call(
                &raw const process_leaf,
                &raw mut leaf,
                (*leaf).base.ref_count == 1,
                move |l: *mut *mut LeafNode<pair<*mut ValueNode, *mut ValueNode>, *mut ValueNode>| {
                    *l = Self::unshare_leaf(this, *l);
                    (*this).root = *l as *mut TreeNodeBase<pair<*mut ValueNode, *mut ValueNode>, *mut ValueNode>;
                },
            );
            if write_idx == old_count {
                return;
            }
            if write_idx == 0 {
                Self::release(this, (*this).root);
                (*this).root =
                    std::ptr::null_mut::<TreeNodeBase<pair<*mut ValueNode, *mut ValueNode>, *mut ValueNode>>();
                (*this).size = 0;
                return;
            }
            (*leaf).base.num_keys = write_idx as u16;
            (*this).size = write_idx as u32;
            return;
        }
        rt::object!(SmallVectorLeafNode_3, old_leaves = SmallVectorLeafNode_3::construct::<{ INLINE_SIZE_64 }>());
        Self::collect_leaves((*this).root, old_leaves);
        rt::object!(SmallVectorLeafNode_3, out_leaves = SmallVectorLeafNode_3::construct::<{ INLINE_SIZE_64 }>());
        let mut tree_detached = false;
        let mut leaf_idx: usize = 0;
        let ensure_detached = {
            let tree_detached = &raw mut tree_detached;
            let leaf_idx = &raw const leaf_idx;
            move || {
                if *tree_detached {
                    return;
                }
                *tree_detached = true;
                for l in
                    rt::values(SmallVectorLeafNode_3::begin_mut(old_leaves), SmallVectorLeafNode_3::end_mut(old_leaves))
                {
                    Self::add_ref(l as *mut TreeNodeBase<pair<*mut ValueNode, *mut ValueNode>, *mut ValueNode>);
                }
                Self::release(this, (*this).root);
                (*this).root =
                    std::ptr::null_mut::<TreeNodeBase<pair<*mut ValueNode, *mut ValueNode>, *mut ValueNode>>();
                SmallVectorLeafNode_3::reserve(out_leaves, SmallVectorLeafNode_3::size(old_leaves));
                let mut j: usize = 0;
                while j < *leaf_idx {
                    SmallVectorLeafNode_3::push_back(out_leaves, *SmallVectorLeafNode_3::index_mut(old_leaves, j));
                    j += 1;
                }
            }
        };
        let mut new_total_size: usize = 0;
        while leaf_idx < SmallVectorLeafNode_3::size(old_leaves) {
            'next: {
                let mut leaf = *SmallVectorLeafNode_3::index_mut(old_leaves, leaf_idx);
                let old_count = (*leaf).base.num_keys as usize;
                let first_k = <LeafNode<pair<*mut ValueNode, *mut ValueNode>, *mut ValueNode>>::key(leaf, 0);
                while KnaMapConstIteratorValueNodePair::ne(&raw const rhs_it, &raw const rhs_end)
                    && lt_strong_ordering_2(
                        cmp::<*mut ValueNode, *mut ValueNode>(
                            (*KnaMapConstIteratorValueNodePair::arrow(&raw const rhs_it)).first,
                            *first_k,
                        ),
                        CmpUnspecifiedParam { _empty: 0 },
                    )
                {
                    KnaMapConstIteratorValueNodePair::inc(&raw mut rhs_it);
                }
                if KnaMapConstIteratorValueNodePair::ne(&raw const rhs_it, &raw const rhs_end)
                    && KnaMapConstIteratorValueNodePair::current_leaf(&raw const rhs_it)
                        == leaf as *const LeafNode<pair<*mut ValueNode, *mut ValueNode>, *mut ValueNode>
                    && Self::can_skip_shared_range::<
                        *mut pair<pair<*mut ValueNode, *mut ValueNode>, *mut ValueNode>,
                        DefaultMergeFunc,
                        true,
                    >(
                        <LeafNode<pair<*mut ValueNode, *mut ValueNode>, *mut ValueNode>>::entries_mut(leaf),
                        <LeafNode<pair<*mut ValueNode, *mut ValueNode>, *mut ValueNode>>::entries_mut(leaf)
                            .add(old_count),
                        *merge,
                    )
                {
                    KnaMapConstIteratorValueNodePair::skip_current_leaf(&raw mut rhs_it);
                    new_total_size = new_total_size.wrapping_add(old_count);
                    if tree_detached {
                        Self::append_or_coalesce_leaf_2(this, out_leaves, leaf);
                    }
                    break 'next;
                }
                let write_idx = KnaMapDestructivelyMergeWithClosureValueNodeDefaultMergeFuncPair_2::call(
                    &raw const process_leaf,
                    &raw mut leaf,
                    tree_detached && (*leaf).base.ref_count == 1,
                    move |l: *mut *mut LeafNode<pair<*mut ValueNode, *mut ValueNode>, *mut ValueNode>| {
                        ensure_detached();
                        if (**l).base.ref_count > 1 {
                            *l = Self::unshare_leaf(this, *l);
                        }
                    },
                );
                if write_idx == 0 {
                    ensure_detached();
                    Self::release(
                        this,
                        leaf as *mut TreeNodeBase<pair<*mut ValueNode, *mut ValueNode>, *mut ValueNode>,
                    );
                    break 'next;
                }
                if write_idx < old_count {
                    (*leaf).base.num_keys = write_idx as u16;
                }
                new_total_size = new_total_size.wrapping_add(write_idx);
                if tree_detached {
                    Self::append_or_coalesce_leaf_2(this, out_leaves, leaf);
                }
            }
            leaf_idx = leaf_idx.wrapping_add(1);
        }
        if !tree_detached {
            return;
        }
        Self::build_tree_from_leaves::<{ MAX_CHILDREN }, { MIN_KEYS }>(this, out_leaves, new_total_size);
    }

    #[inline]
    pub unsafe fn find_child_index(
        node: *const InternalNodeValueNode,
        k: *const pair<*mut ValueNode, *mut ValueNode>,
    ) -> usize {
        let mut i: usize = 0;
        let count = (*node).base.num_keys as usize;
        let keys = InternalNodeValueNode::keys(node);
        while i < count
            && !lt_strong_ordering_2(
                cmp::<*mut ValueNode, *mut ValueNode>(*k, *keys.add(i)),
                CmpUnspecifiedParam { _empty: 0 },
            )
        {
            i += 1;
        }
        i
    }

    #[inline]
    pub unsafe fn lower_bound(
        leaf: *const LeafNode<pair<*mut ValueNode, *mut ValueNode>, *mut ValueNode>,
        k: *const pair<*mut ValueNode, *mut ValueNode>,
    ) -> usize {
        let mut i: usize = 0;
        let count = (*leaf).base.num_keys as usize;
        let entries = <LeafNode<pair<*mut ValueNode, *mut ValueNode>, *mut ValueNode>>::entries(leaf);
        while i < count
            && lt_strong_ordering_2(
                cmp::<*mut ValueNode, *mut ValueNode>((*entries.add(i)).first, *k),
                CmpUnspecifiedParam { _empty: 0 },
            )
        {
            i += 1;
        }
        i
    }

    #[inline]
    pub unsafe fn find_const_iterator(
        this: *const Self,
        k: *const pair<*mut ValueNode, *mut ValueNode>,
    ) -> KnaMapConstIteratorValueNodePair {
        if (*this).root.is_null() {
            return {
                rt::local!(v = KnaMapConstIteratorValueNodePair::construct());
                *v
            };
        }
        let mut curr = (*this).root as *const TreeNodeBase<pair<*mut ValueNode, *mut ValueNode>, *mut ValueNode>;
        while !(*curr).is_leaf {
            let internal = curr as *const InternalNodeValueNode;
            curr = *(&raw const (*internal).children
                as *const *mut TreeNodeBase<pair<*mut ValueNode, *mut ValueNode>, *mut ValueNode>)
                .add(Self::find_child_index(internal, k));
        }
        let leaf = curr as *const LeafNode<pair<*mut ValueNode, *mut ValueNode>, *mut ValueNode>;
        let pos = Self::lower_bound(leaf, k);
        if pos < (*leaf).base.num_keys as usize
            && eq_value_node(*<LeafNode<pair<*mut ValueNode, *mut ValueNode>, *mut ValueNode>>::key(leaf, pos), *k)
        {
            return {
                rt::local!(v = KnaMapConstIteratorValueNodePair::construct_with_leaf(leaf, pos as u16));
                *v
            };
        }
        {
            rt::local!(v = KnaMapConstIteratorValueNodePair::construct());
            *v
        }
    }

    #[inline]
    pub unsafe fn find_mutable_entry(
        this: *mut Self,
        k: *const pair<*mut ValueNode, *mut ValueNode>,
    ) -> *mut pair<pair<*mut ValueNode, *mut ValueNode>, *mut ValueNode> {
        if (*this).root.is_null() {
            return std::ptr::null_mut::<pair<pair<*mut ValueNode, *mut ValueNode>, *mut ValueNode>>();
        }
        rt::local!(path, [PathEntryValueNode; MAX_DEPTH]);
        let mut depth: usize = 0;
        let mut curr = (*this).root;
        while !(*curr).is_leaf {
            let internal = curr as *mut InternalNodeValueNode;
            let idx = Self::find_child_index(internal, k);
            *(path as *mut PathEntryValueNode).add(depth) =
                PathEntryValueNode { parent: internal, child_idx: idx as u16, _of: std::marker::PhantomData };
            depth = depth.wrapping_add(1);
            curr = *(&raw mut (*internal).children
                as *mut *mut TreeNodeBase<pair<*mut ValueNode, *mut ValueNode>, *mut ValueNode>)
                .add(idx);
        }
        let mut leaf = curr as *mut LeafNode<pair<*mut ValueNode, *mut ValueNode>, *mut ValueNode>;
        let pos = Self::lower_bound(leaf, k);
        if pos == (*leaf).base.num_keys as usize
            || !eq_value_node(*<LeafNode<pair<*mut ValueNode, *mut ValueNode>, *mut ValueNode>>::key(leaf, pos), *k)
        {
            return std::ptr::null_mut::<pair<pair<*mut ValueNode, *mut ValueNode>, *mut ValueNode>>();
        }
        leaf = Self::unshare_path_to_leaf(this, path as *mut PathEntryValueNode, depth, leaf);
        <LeafNode<pair<*mut ValueNode, *mut ValueNode>, *mut ValueNode>>::entries_mut(leaf).add(pos)
    }

    #[inline]
    pub unsafe fn insert_into_non_full_leaf_load_fixed_array_element(
        leaf: *mut LeafNode<pair<*mut ValueNode, *mut ValueNode>, *mut ValueNode>,
        pos: usize,
        k: *const pair<*mut ValueNode, *mut ValueNode>,
        args: *mut *mut LoadFixedArrayElement,
    ) -> *mut pair<pair<*mut ValueNode, *mut ValueNode>, *mut ValueNode> {
        let entries = <LeafNode<pair<*mut ValueNode, *mut ValueNode>, *mut ValueNode>>::entries_mut(leaf);
        let count = (*leaf).base.num_keys as usize;
        if pos < count {
            rt::new_at(entries.add(count), *entries.add(count - 1));
            let mut i = count - 1;
            while i > pos {
                pair::<pair<*mut ValueNode, *mut ValueNode>, *mut ValueNode>::assign_move_pair_move(
                    entries.add(i),
                    entries.add(i - 1),
                );
                i -= 1;
            }
        }
        let res = rt::new_at(
            entries.add(pos),
            pair::<pair<*mut ValueNode, *mut ValueNode>, *mut ValueNode>::with_pc_value_node(
                PIECEWISE_CONSTRUCT,
                forward_as_tuple_9::<
                    *const pair<*mut ValueNode, *mut ValueNode>,
                    tuple_1<*const pair<*mut ValueNode, *mut ValueNode>>,
                >(k),
                forward_as_tuple_9::<*mut *mut LoadFixedArrayElement, tuple_1_2<*mut *mut LoadFixedArrayElement>>(args),
            ),
        );
        (*leaf).base.num_keys = (count + 1) as u16;
        res
    }
}

impl KnaMap<TupleValueNode, *mut ValueNode, 8, 9> {
    #[inline]
    pub unsafe fn insert(
        this: *mut Self,
        entry: *const pair<TupleValueNode, *mut ValueNode>,
    ) -> pair<KnaMapIterator<TupleValueNode, *mut ValueNode>, bool> {
        let pair { first: ptr, second: inserted } =
            Self::insert_impl_tuple(this, &raw const (*entry).first, &raw const (*entry).second);
        pair::with_u1(<KnaMapIterator<TupleValueNode, *mut ValueNode>>::new(ptr), inserted)
    }

    #[inline]
    pub unsafe fn erase(this: *mut Self, k: *const TupleValueNode) -> usize {
        if (*this).root.is_null() {
            return 0;
        }
        rt::local!(path, [PathEntry<TupleValueNode, *mut ValueNode, 8, 9>; MAX_DEPTH]);
        let mut depth: usize = 0;
        let mut curr = (*this).root;
        while !(*curr).is_leaf {
            let internal = curr as *mut InternalNode<TupleValueNode, *mut ValueNode, 8, 9>;
            let idx = Self::find_child_index(internal, k);
            *(path as *mut PathEntry<TupleValueNode, *mut ValueNode, 8, 9>).add(depth) =
                PathEntry::<TupleValueNode, *mut ValueNode, 8, 9> {
                    parent: internal,
                    child_idx: idx as u16,
                    _of: std::marker::PhantomData,
                };
            depth = depth.wrapping_add(1);
            curr = *(&raw mut (*internal).children as *mut *mut TreeNodeBase<TupleValueNode, *mut ValueNode>).add(idx);
        }
        let mut leaf = curr as *mut LeafNode<TupleValueNode, *mut ValueNode>;
        let pos = Self::lower_bound(leaf, k);
        if pos == (*leaf).base.num_keys as usize
            || !eq_i32(<LeafNode<TupleValueNode, *mut ValueNode>>::key(leaf, pos), k)
        {
            return 0;
        }
        if depth == 0 || (*leaf).base.num_keys as usize > MIN_KEYS {
            if depth == 0 && (*leaf).base.num_keys == 1 {
                Self::release(this, (*this).root);
                (*this).root = std::ptr::null_mut::<TreeNodeBase<TupleValueNode, *mut ValueNode>>();
                (*this).size = 0;
                return 1;
            }
            leaf = Self::unshare_path_to_leaf(
                this,
                path as *mut PathEntry<TupleValueNode, *mut ValueNode, 8, 9>,
                depth,
                leaf,
            );
            let entries = <LeafNode<TupleValueNode, *mut ValueNode>>::entries_mut(leaf);
            let count = (*leaf).base.num_keys as usize;
            let mut i = pos;
            while i.wrapping_add(1) < count {
                pair::<TupleValueNode, *mut ValueNode>::assign_move_pair_move(
                    entries.add(i),
                    entries.add(i.wrapping_add(1)),
                );
                i = i.wrapping_add(1);
            }
            (*leaf).base.num_keys = count.wrapping_sub(1) as u16;
            (*this).size = (*this).size.wrapping_sub(1);
            return 1;
        }
        Self::erase_if(
            this,
            &mut EraseClosure::<TupleValueNode, *mut ValueNode, 8> { k, _of: std::marker::PhantomData },
        )
    }

    /// Visits all entries in ascending key order, allowing `fn(const Key&,
    /// Value&)` to mutate `Value&` in place without changing keys or erasing
    /// entries. Unshares only leaves where `fn` actually modifies `val`.
    #[inline]
    pub unsafe fn mutate_values_value_node(
        this: *mut Self,
        fn_: impl Fn(*const TupleValueNode, *mut *mut ValueNode) + Copy,
    ) {
        if (*this).root.is_null() {
            return;
        }
        rt::local!(path, [PathEntry<TupleValueNode, *mut ValueNode, 8, 9>; MAX_DEPTH]);
        Self::mutate_values_rec_value_node(
            this,
            (*this).root,
            path as *mut PathEntry<TupleValueNode, *mut ValueNode, 8, 9>,
            0,
            /* path_unshared= */ true,
            fn_,
        );
    }

    #[inline]
    pub unsafe fn erase_if(this: *mut Self, pred: *mut EraseClosure<TupleValueNode, *mut ValueNode>) -> usize {
        if (*this).root.is_null() {
            return 0;
        }
        let process_leaf = KnaMapEraseIfClosureValueNodeTuple { pred, _of: std::marker::PhantomData };
        if (*(*this).root).is_leaf {
            let mut leaf = (*this).root as *mut LeafNode<TupleValueNode, *mut ValueNode>;
            let old_count = (*leaf).base.num_keys as usize;
            let write_idx = KnaMapEraseIfClosureValueNodeTuple::call(
                &raw const process_leaf,
                &raw mut leaf,
                (*leaf).base.ref_count == 1,
                move |l: *mut *mut LeafNode<TupleValueNode, *mut ValueNode>| {
                    *l = Self::unshare_leaf(this, *l);
                    (*this).root = *l as *mut TreeNodeBase<TupleValueNode, *mut ValueNode>;
                },
            );
            let erased = old_count.wrapping_sub(write_idx);
            if erased == 0 {
                return 0;
            }
            if write_idx == 0 {
                Self::release(this, (*this).root);
                (*this).root = std::ptr::null_mut::<TreeNodeBase<TupleValueNode, *mut ValueNode>>();
                (*this).size = 0;
                return erased;
            }
            (*leaf).base.num_keys = write_idx as u16;
            (*this).size = (*this).size.wrapping_sub(erased as u32);
            return erased;
        }
        rt::object!(
            SmallVector<*mut LeafNode<TupleValueNode, *mut ValueNode>, 64>,
            old_leaves =
                <SmallVector<*mut LeafNode<TupleValueNode, *mut ValueNode>, 64>>::construct::<{ INLINE_SIZE_64 }>()
        );
        Self::collect_leaves((*this).root, old_leaves);
        rt::object!(
            SmallVector<*mut LeafNode<TupleValueNode, *mut ValueNode>, 64>,
            out_leaves =
                <SmallVector<*mut LeafNode<TupleValueNode, *mut ValueNode>, 64>>::construct::<{ INLINE_SIZE_64 }>()
        );
        let mut tree_detached = false;
        let mut leaf_idx: usize = 0;
        // Transfers ownership of all leaves from the internal tree to `old_leaves`
        // on the first mutation/erasure: increments each leaf's ref_count before
        // releasing `root` (which drops the internal nodes' references), so leaves
        // exclusively owned by `*this` end up with `ref_count == 1`.
        let ensure_detached = {
            let tree_detached = &raw mut tree_detached;
            let leaf_idx = &raw const leaf_idx;
            move || {
                if *tree_detached {
                    return;
                }
                *tree_detached = true;
                for l in rt::values(
                    <SmallVector<*mut LeafNode<TupleValueNode, *mut ValueNode>, 64>>::begin_mut(old_leaves),
                    <SmallVector<*mut LeafNode<TupleValueNode, *mut ValueNode>, 64>>::end_mut(old_leaves),
                ) {
                    Self::add_ref(l as *mut TreeNodeBase<TupleValueNode, *mut ValueNode>);
                }
                Self::release(this, (*this).root);
                (*this).root = std::ptr::null_mut::<TreeNodeBase<TupleValueNode, *mut ValueNode>>();
                <SmallVector<*mut LeafNode<TupleValueNode, *mut ValueNode>, 64>>::reserve(
                    out_leaves,
                    <SmallVector<*mut LeafNode<TupleValueNode, *mut ValueNode>, 64>>::size(old_leaves),
                );
                let mut j: usize = 0;
                while j < *leaf_idx {
                    <SmallVector<*mut LeafNode<TupleValueNode, *mut ValueNode>, 64>>::push_back(
                        out_leaves,
                        *<SmallVector<*mut LeafNode<TupleValueNode, *mut ValueNode>, 64>>::index_mut(old_leaves, j),
                    );
                    j += 1;
                }
            }
        };
        let old_total_size = (*this).size as usize;
        let mut new_total_size: usize = 0;
        while leaf_idx < <SmallVector<*mut LeafNode<TupleValueNode, *mut ValueNode>, 64>>::size(old_leaves) {
            'next: {
                let mut leaf =
                    *<SmallVector<*mut LeafNode<TupleValueNode, *mut ValueNode>, 64>>::index_mut(old_leaves, leaf_idx);
                let old_count = (*leaf).base.num_keys as usize;
                let write_idx = KnaMapEraseIfClosureValueNodeTuple::call(
                    &raw const process_leaf,
                    &raw mut leaf,
                    tree_detached && (*leaf).base.ref_count == 1,
                    move |l: *mut *mut LeafNode<TupleValueNode, *mut ValueNode>| {
                        ensure_detached();
                        if (**l).base.ref_count > 1 {
                            *l = Self::unshare_leaf(this, *l);
                        }
                    },
                );
                if write_idx == 0 {
                    ensure_detached();
                    Self::release(this, leaf as *mut TreeNodeBase<TupleValueNode, *mut ValueNode>);
                    break 'next;
                }
                if write_idx < old_count {
                    (*leaf).base.num_keys = write_idx as u16;
                }
                new_total_size = new_total_size.wrapping_add(write_idx);
                if tree_detached {
                    Self::append_or_coalesce_leaf_2(this, out_leaves, leaf);
                }
            }
            leaf_idx = leaf_idx.wrapping_add(1);
        }
        if !tree_detached {
            return 0;
        }
        Self::build_tree_from_leaves::<{ MAX_CHILDREN }, { MIN_KEYS }>(this, out_leaves, new_total_size);
        old_total_size.wrapping_sub(new_total_size)
    }

    #[inline]
    pub unsafe fn erase_if_remove_backedge_nodes_if_closure(
        this: *mut Self,
        pred: *mut KnownNodeAspectsRemoveBackedgeNodesIfClosure_2,
    ) -> usize {
        if (*this).root.is_null() {
            return 0;
        }
        let process_leaf =
            KnaMapEraseIfClosure::<TupleValueNode, *mut ValueNode, 8, KnownNodeAspectsRemoveBackedgeNodesIfClosure_2> {
                pred,
                _of: std::marker::PhantomData,
            };
        if (*(*this).root).is_leaf {
            let mut leaf = (*this).root as *mut LeafNode<TupleValueNode, *mut ValueNode>;
            let old_count = (*leaf).base.num_keys as usize;
            let write_idx = KnaMapEraseIfClosure::<
                TupleValueNode,
                *mut ValueNode,
                8,
                KnownNodeAspectsRemoveBackedgeNodesIfClosure_2,
            >::call(
                &raw const process_leaf,
                &raw mut leaf,
                (*leaf).base.ref_count == 1,
                move |l: *mut *mut LeafNode<TupleValueNode, *mut ValueNode>| {
                    *l = Self::unshare_leaf(this, *l);
                    (*this).root = *l as *mut TreeNodeBase<TupleValueNode, *mut ValueNode>;
                },
            );
            let erased = old_count.wrapping_sub(write_idx);
            if erased == 0 {
                return 0;
            }
            if write_idx == 0 {
                Self::release(this, (*this).root);
                (*this).root = std::ptr::null_mut::<TreeNodeBase<TupleValueNode, *mut ValueNode>>();
                (*this).size = 0;
                return erased;
            }
            (*leaf).base.num_keys = write_idx as u16;
            (*this).size = (*this).size.wrapping_sub(erased as u32);
            return erased;
        }
        rt::object!(
            SmallVector<*mut LeafNode<TupleValueNode, *mut ValueNode>, 64>,
            old_leaves =
                <SmallVector<*mut LeafNode<TupleValueNode, *mut ValueNode>, 64>>::construct::<{ INLINE_SIZE_64 }>()
        );
        Self::collect_leaves((*this).root, old_leaves);
        rt::object!(
            SmallVector<*mut LeafNode<TupleValueNode, *mut ValueNode>, 64>,
            out_leaves =
                <SmallVector<*mut LeafNode<TupleValueNode, *mut ValueNode>, 64>>::construct::<{ INLINE_SIZE_64 }>()
        );
        let mut tree_detached = false;
        let mut leaf_idx: usize = 0;
        // Transfers ownership of all leaves from the internal tree to `old_leaves`
        // on the first mutation/erasure: increments each leaf's ref_count before
        // releasing `root` (which drops the internal nodes' references), so leaves
        // exclusively owned by `*this` end up with `ref_count == 1`.
        let ensure_detached = {
            let tree_detached = &raw mut tree_detached;
            let leaf_idx = &raw const leaf_idx;
            move || {
                if *tree_detached {
                    return;
                }
                *tree_detached = true;
                for l in rt::values(
                    <SmallVector<*mut LeafNode<TupleValueNode, *mut ValueNode>, 64>>::begin_mut(old_leaves),
                    <SmallVector<*mut LeafNode<TupleValueNode, *mut ValueNode>, 64>>::end_mut(old_leaves),
                ) {
                    Self::add_ref(l as *mut TreeNodeBase<TupleValueNode, *mut ValueNode>);
                }
                Self::release(this, (*this).root);
                (*this).root = std::ptr::null_mut::<TreeNodeBase<TupleValueNode, *mut ValueNode>>();
                <SmallVector<*mut LeafNode<TupleValueNode, *mut ValueNode>, 64>>::reserve(
                    out_leaves,
                    <SmallVector<*mut LeafNode<TupleValueNode, *mut ValueNode>, 64>>::size(old_leaves),
                );
                let mut j: usize = 0;
                while j < *leaf_idx {
                    <SmallVector<*mut LeafNode<TupleValueNode, *mut ValueNode>, 64>>::push_back(
                        out_leaves,
                        *<SmallVector<*mut LeafNode<TupleValueNode, *mut ValueNode>, 64>>::index_mut(old_leaves, j),
                    );
                    j += 1;
                }
            }
        };
        let old_total_size = (*this).size as usize;
        let mut new_total_size: usize = 0;
        while leaf_idx < <SmallVector<*mut LeafNode<TupleValueNode, *mut ValueNode>, 64>>::size(old_leaves) {
            'next: {
                let mut leaf =
                    *<SmallVector<*mut LeafNode<TupleValueNode, *mut ValueNode>, 64>>::index_mut(old_leaves, leaf_idx);
                let old_count = (*leaf).base.num_keys as usize;
                let write_idx = KnaMapEraseIfClosure::<
                    TupleValueNode,
                    *mut ValueNode,
                    8,
                    KnownNodeAspectsRemoveBackedgeNodesIfClosure_2,
                >::call(
                    &raw const process_leaf,
                    &raw mut leaf,
                    tree_detached && (*leaf).base.ref_count == 1,
                    move |l: *mut *mut LeafNode<TupleValueNode, *mut ValueNode>| {
                        ensure_detached();
                        if (**l).base.ref_count > 1 {
                            *l = Self::unshare_leaf(this, *l);
                        }
                    },
                );
                if write_idx == 0 {
                    ensure_detached();
                    Self::release(this, leaf as *mut TreeNodeBase<TupleValueNode, *mut ValueNode>);
                    break 'next;
                }
                if write_idx < old_count {
                    (*leaf).base.num_keys = write_idx as u16;
                }
                new_total_size = new_total_size.wrapping_add(write_idx);
                if tree_detached {
                    Self::append_or_coalesce_leaf_2(this, out_leaves, leaf);
                }
            }
            leaf_idx = leaf_idx.wrapping_add(1);
        }
        if !tree_detached {
            return 0;
        }
        Self::build_tree_from_leaves::<{ MAX_CHILDREN }, { MIN_KEYS }>(this, out_leaves, new_total_size);
        old_total_size.wrapping_sub(new_total_size)
    }

    #[inline]
    pub unsafe fn destructively_merge_with_i32(
        this: *mut Self,
        rhs: *const Self,
        merge: *mut DefaultMergeFunc,
        keep_lhs_only: *mut NeverKeepLhsOnly,
    ) {
        if (*this).root.is_null() {
            return;
        }
        if (*rhs).root.is_null() {
            Self::clear(this);
            return;
        }
        if Self::is_shared_with(this, rhs)
            && Self::can_skip_shared_range::<KnaMapConstIteratorValueNodeTuple, DefaultMergeFunc, true>(
                Self::begin(this),
                Self::end(this),
                *merge,
            )
        {
            return;
        }
        let mut rhs_it = Self::begin(rhs);
        let mut rhs_end = Self::end(rhs);
        let mut eval_entry =
            KnaMapDestructivelyMergeWithClosureValueNodeDefaultMergeFuncTuple { merge, _of: std::marker::PhantomData };
        let process_leaf = KnaMapDestructivelyMergeWithClosureValueNodeDefaultMergeFuncTuple_2 {
            rhs_it: &raw mut rhs_it,
            rhs_end: &raw mut rhs_end,
            eval_entry: &raw mut eval_entry,
            keep_lhs_only,
            _of: std::marker::PhantomData,
        };
        if (*(*this).root).is_leaf {
            let mut leaf = (*this).root as *mut LeafNode<TupleValueNode, *mut ValueNode>;
            let old_count = (*leaf).base.num_keys as usize;
            let write_idx = KnaMapDestructivelyMergeWithClosureValueNodeDefaultMergeFuncTuple_2::call_2(
                &raw const process_leaf,
                &raw mut leaf,
                (*leaf).base.ref_count == 1,
                move |l: *mut *mut LeafNode<TupleValueNode, *mut ValueNode>| {
                    *l = Self::unshare_leaf(this, *l);
                    (*this).root = *l as *mut TreeNodeBase<TupleValueNode, *mut ValueNode>;
                },
            );
            if write_idx == old_count {
                return;
            }
            if write_idx == 0 {
                Self::release(this, (*this).root);
                (*this).root = std::ptr::null_mut::<TreeNodeBase<TupleValueNode, *mut ValueNode>>();
                (*this).size = 0;
                return;
            }
            (*leaf).base.num_keys = write_idx as u16;
            (*this).size = write_idx as u32;
            return;
        }
        rt::object!(
            SmallVector<*mut LeafNode<TupleValueNode, *mut ValueNode>, 64>,
            old_leaves =
                <SmallVector<*mut LeafNode<TupleValueNode, *mut ValueNode>, 64>>::construct::<{ INLINE_SIZE_64 }>()
        );
        Self::collect_leaves((*this).root, old_leaves);
        rt::object!(
            SmallVector<*mut LeafNode<TupleValueNode, *mut ValueNode>, 64>,
            out_leaves =
                <SmallVector<*mut LeafNode<TupleValueNode, *mut ValueNode>, 64>>::construct::<{ INLINE_SIZE_64 }>()
        );
        let mut tree_detached = false;
        let mut leaf_idx: usize = 0;
        let ensure_detached = {
            let tree_detached = &raw mut tree_detached;
            let leaf_idx = &raw const leaf_idx;
            move || {
                if *tree_detached {
                    return;
                }
                *tree_detached = true;
                for l in rt::values(
                    <SmallVector<*mut LeafNode<TupleValueNode, *mut ValueNode>, 64>>::begin_mut(old_leaves),
                    <SmallVector<*mut LeafNode<TupleValueNode, *mut ValueNode>, 64>>::end_mut(old_leaves),
                ) {
                    Self::add_ref(l as *mut TreeNodeBase<TupleValueNode, *mut ValueNode>);
                }
                Self::release(this, (*this).root);
                (*this).root = std::ptr::null_mut::<TreeNodeBase<TupleValueNode, *mut ValueNode>>();
                <SmallVector<*mut LeafNode<TupleValueNode, *mut ValueNode>, 64>>::reserve(
                    out_leaves,
                    <SmallVector<*mut LeafNode<TupleValueNode, *mut ValueNode>, 64>>::size(old_leaves),
                );
                let mut j: usize = 0;
                while j < *leaf_idx {
                    <SmallVector<*mut LeafNode<TupleValueNode, *mut ValueNode>, 64>>::push_back(
                        out_leaves,
                        *<SmallVector<*mut LeafNode<TupleValueNode, *mut ValueNode>, 64>>::index_mut(old_leaves, j),
                    );
                    j += 1;
                }
            }
        };
        let mut new_total_size: usize = 0;
        while leaf_idx < <SmallVector<*mut LeafNode<TupleValueNode, *mut ValueNode>, 64>>::size(old_leaves) {
            'next: {
                let mut leaf =
                    *<SmallVector<*mut LeafNode<TupleValueNode, *mut ValueNode>, 64>>::index_mut(old_leaves, leaf_idx);
                let old_count = (*leaf).base.num_keys as usize;
                let first_k = <LeafNode<TupleValueNode, *mut ValueNode>>::key(leaf, 0);
                while KnaMapConstIteratorValueNodeTuple::ne(&raw const rhs_it, &raw const rhs_end)
                    && lt_strong_ordering_2(
                        cmp_value_node(
                            &raw const (*KnaMapConstIteratorValueNodeTuple::arrow(&raw const rhs_it)).first,
                            first_k,
                        ),
                        CmpUnspecifiedParam { _empty: 0 },
                    )
                {
                    KnaMapConstIteratorValueNodeTuple::inc(&raw mut rhs_it);
                }
                if KnaMapConstIteratorValueNodeTuple::ne(&raw const rhs_it, &raw const rhs_end)
                    && KnaMapConstIteratorValueNodeTuple::current_leaf(&raw const rhs_it)
                        == leaf as *const LeafNode<TupleValueNode, *mut ValueNode>
                    && Self::can_skip_shared_range::<*mut pair<TupleValueNode, *mut ValueNode>, DefaultMergeFunc, true>(
                        <LeafNode<TupleValueNode, *mut ValueNode>>::entries_mut(leaf),
                        <LeafNode<TupleValueNode, *mut ValueNode>>::entries_mut(leaf).add(old_count),
                        *merge,
                    )
                {
                    KnaMapConstIteratorValueNodeTuple::skip_current_leaf(&raw mut rhs_it);
                    new_total_size = new_total_size.wrapping_add(old_count);
                    if tree_detached {
                        Self::append_or_coalesce_leaf_2(this, out_leaves, leaf);
                    }
                    break 'next;
                }
                let write_idx = KnaMapDestructivelyMergeWithClosureValueNodeDefaultMergeFuncTuple_2::call_2(
                    &raw const process_leaf,
                    &raw mut leaf,
                    tree_detached && (*leaf).base.ref_count == 1,
                    move |l: *mut *mut LeafNode<TupleValueNode, *mut ValueNode>| {
                        ensure_detached();
                        if (**l).base.ref_count > 1 {
                            *l = Self::unshare_leaf(this, *l);
                        }
                    },
                );
                if write_idx == 0 {
                    ensure_detached();
                    Self::release(this, leaf as *mut TreeNodeBase<TupleValueNode, *mut ValueNode>);
                    break 'next;
                }
                if write_idx < old_count {
                    (*leaf).base.num_keys = write_idx as u16;
                }
                new_total_size = new_total_size.wrapping_add(write_idx);
                if tree_detached {
                    Self::append_or_coalesce_leaf_2(this, out_leaves, leaf);
                }
            }
            leaf_idx = leaf_idx.wrapping_add(1);
        }
        if !tree_detached {
            return;
        }
        Self::build_tree_from_leaves::<{ MAX_CHILDREN }, { MIN_KEYS }>(this, out_leaves, new_total_size);
    }

    #[inline]
    pub unsafe fn includes(
        this: *const Self,
        bs: *const Self,
        compare: Option<unsafe fn(*mut ValueNode, *mut ValueNode) -> bool>,
        is_empty: MaybeNullAspectIncludesClosure,
    ) -> bool {
        if Self::is_shared_with(this, bs) {
            return true;
        }
        let mut a = Self::begin(this);
        let mut b = Self::begin(bs);
        while KnaMapConstIteratorValueNodeTuple::ne(&raw const a, &Self::end(this)) {
            if KnaMapConstIteratorValueNodeTuple::ne(&raw const b, &Self::end(bs))
                && KnaMapConstIteratorValueNodeTuple::current_leaf(&raw const a)
                    == KnaMapConstIteratorValueNodeTuple::current_leaf(&raw const b)
                && KnaMapConstIteratorValueNodeTuple::current_index(&raw const a)
                    == KnaMapConstIteratorValueNodeTuple::current_index(&raw const b)
            {
                KnaMapConstIteratorValueNodeTuple::skip_current_leaf(&raw mut a);
                KnaMapConstIteratorValueNodeTuple::skip_current_leaf(&raw mut b);
                continue;
            }
            if MaybeNullAspectIncludesClosure::call(
                &raw const is_empty,
                (*KnaMapConstIteratorValueNodeTuple::arrow(&raw const a)).second,
            ) {
                KnaMapConstIteratorValueNodeTuple::inc(&raw mut a);
                continue;
            }
            if KnaMapConstIteratorValueNodeTuple::eq(&raw const b, &Self::end(bs)) {
                return false;
            }
            while lt_strong_ordering_2(
                cmp_value_node(
                    &raw const (*KnaMapConstIteratorValueNodeTuple::arrow(&raw const b)).first,
                    &raw const (*KnaMapConstIteratorValueNodeTuple::arrow(&raw const a)).first,
                ),
                CmpUnspecifiedParam { _empty: 0 },
            ) {
                KnaMapConstIteratorValueNodeTuple::inc(&raw mut b);
                if KnaMapConstIteratorValueNodeTuple::eq(&raw const b, &Self::end(bs)) {
                    return false;
                }
            }
            if !eq_i32(
                &raw const (*KnaMapConstIteratorValueNodeTuple::arrow(&raw const a)).first,
                &raw const (*KnaMapConstIteratorValueNodeTuple::arrow(&raw const b)).first,
            ) {
                return false;
            }
            if !rt::known(compare)(
                (*KnaMapConstIteratorValueNodeTuple::arrow(&raw const a)).second,
                (*KnaMapConstIteratorValueNodeTuple::arrow(&raw const b)).second,
            ) {
                return false;
            }
            KnaMapConstIteratorValueNodeTuple::inc(&raw mut a);
            KnaMapConstIteratorValueNodeTuple::inc(&raw mut b);
        }
        true
    }

    #[inline]
    pub unsafe fn find_child_index(
        node: *const InternalNode<TupleValueNode, *mut ValueNode, 8, 9>,
        k: *const TupleValueNode,
    ) -> usize {
        let mut i: usize = 0;
        let count = (*node).base.num_keys as usize;
        let keys = InternalNode::<TupleValueNode, *mut ValueNode, 8, 9>::keys(node);
        while i < count && !lt_strong_ordering_2(cmp_value_node(k, keys.add(i)), CmpUnspecifiedParam { _empty: 0 }) {
            i += 1;
        }
        i
    }

    #[inline]
    pub unsafe fn lower_bound(
        leaf: *const LeafNode<TupleValueNode, *mut ValueNode>,
        k: *const TupleValueNode,
    ) -> usize {
        let mut i: usize = 0;
        let count = (*leaf).base.num_keys as usize;
        let entries = <LeafNode<TupleValueNode, *mut ValueNode>>::entries(leaf);
        while i < count
            && lt_strong_ordering_2(
                cmp_value_node(&raw const (*entries.add(i)).first, k),
                CmpUnspecifiedParam { _empty: 0 },
            )
        {
            i += 1;
        }
        i
    }

    #[inline]
    pub unsafe fn find_const_iterator(
        this: *const Self,
        k: *const TupleValueNode,
    ) -> KnaMapConstIteratorValueNodeTuple {
        if (*this).root.is_null() {
            return {
                rt::local!(v = KnaMapConstIteratorValueNodeTuple::construct());
                *v
            };
        }
        let mut curr = (*this).root as *const TreeNodeBase<TupleValueNode, *mut ValueNode>;
        while !(*curr).is_leaf {
            let internal = curr as *const InternalNode<TupleValueNode, *mut ValueNode, 8, 9>;
            curr = *(&raw const (*internal).children as *const *mut TreeNodeBase<TupleValueNode, *mut ValueNode>)
                .add(Self::find_child_index(internal, k));
        }
        let leaf = curr as *const LeafNode<TupleValueNode, *mut ValueNode>;
        let pos = Self::lower_bound(leaf, k);
        if pos < (*leaf).base.num_keys as usize && eq_i32(<LeafNode<TupleValueNode, *mut ValueNode>>::key(leaf, pos), k)
        {
            return {
                rt::local!(v = KnaMapConstIteratorValueNodeTuple::construct_with_leaf(leaf, pos as u16));
                *v
            };
        }
        {
            rt::local!(v = KnaMapConstIteratorValueNodeTuple::construct());
            *v
        }
    }

    #[inline]
    pub unsafe fn find_mutable_entry(
        this: *mut Self,
        k: *const TupleValueNode,
    ) -> *mut pair<TupleValueNode, *mut ValueNode> {
        if (*this).root.is_null() {
            return std::ptr::null_mut::<pair<TupleValueNode, *mut ValueNode>>();
        }
        rt::local!(path, [PathEntry<TupleValueNode, *mut ValueNode, 8, 9>; MAX_DEPTH]);
        let mut depth: usize = 0;
        let mut curr = (*this).root;
        while !(*curr).is_leaf {
            let internal = curr as *mut InternalNode<TupleValueNode, *mut ValueNode, 8, 9>;
            let idx = Self::find_child_index(internal, k);
            *(path as *mut PathEntry<TupleValueNode, *mut ValueNode, 8, 9>).add(depth) =
                PathEntry::<TupleValueNode, *mut ValueNode, 8, 9> {
                    parent: internal,
                    child_idx: idx as u16,
                    _of: std::marker::PhantomData,
                };
            depth = depth.wrapping_add(1);
            curr = *(&raw mut (*internal).children as *mut *mut TreeNodeBase<TupleValueNode, *mut ValueNode>).add(idx);
        }
        let mut leaf = curr as *mut LeafNode<TupleValueNode, *mut ValueNode>;
        let pos = Self::lower_bound(leaf, k);
        if pos == (*leaf).base.num_keys as usize
            || !eq_i32(<LeafNode<TupleValueNode, *mut ValueNode>>::key(leaf, pos), k)
        {
            return std::ptr::null_mut::<pair<TupleValueNode, *mut ValueNode>>();
        }
        leaf =
            Self::unshare_path_to_leaf(this, path as *mut PathEntry<TupleValueNode, *mut ValueNode, 8, 9>, depth, leaf);
        <LeafNode<TupleValueNode, *mut ValueNode>>::entries_mut(leaf).add(pos)
    }

    #[inline]
    pub unsafe fn insert_into_non_full_leaf_value_node_tuple(
        leaf: *mut LeafNode<TupleValueNode, *mut ValueNode>,
        pos: usize,
        k: *const TupleValueNode,
    ) -> *mut pair<TupleValueNode, *mut ValueNode> {
        let entries = <LeafNode<TupleValueNode, *mut ValueNode>>::entries_mut(leaf);
        let count = (*leaf).base.num_keys as usize;
        if pos < count {
            rt::new_at(entries.add(count), *entries.add(count - 1));
            let mut i = count - 1;
            while i > pos {
                pair::<TupleValueNode, *mut ValueNode>::assign_move_pair_move(entries.add(i), entries.add(i - 1));
                i -= 1;
            }
        }
        let res = rt::new_at(
            entries.add(pos),
            pair::<TupleValueNode, *mut ValueNode>::with_pc_tuple(
                PIECEWISE_CONSTRUCT,
                forward_as_tuple_9::<*const TupleValueNode, tuple_1<*const TupleValueNode>>(k),
                forward_as_tuple(),
            ),
        );
        (*leaf).base.num_keys = (count + 1) as u16;
        res
    }

    #[inline]
    pub unsafe fn insert_impl(
        this: *mut Self,
        k: *const TupleValueNode,
    ) -> pair<*mut pair<TupleValueNode, *mut ValueNode>, bool> {
        if (*this).root.is_null() {
            let mut leaf = Self::alloc_leaf(this);
            let res = Self::insert_into_non_full_leaf_value_node_tuple(leaf, 0, k);
            (*this).root = leaf as *mut TreeNodeBase<TupleValueNode, *mut ValueNode>;
            (*this).size = 1;
            return pair::with_u1(res, true);
        }
        rt::local!(path, [PathEntry<TupleValueNode, *mut ValueNode, 8, 9>; MAX_DEPTH]);
        let mut depth: usize = 0;
        let mut curr = (*this).root;
        while !(*curr).is_leaf {
            let internal = curr as *mut InternalNode<TupleValueNode, *mut ValueNode, 8, 9>;
            let idx = Self::find_child_index(internal, k);
            *(path as *mut PathEntry<TupleValueNode, *mut ValueNode, 8, 9>).add(depth) =
                PathEntry::<TupleValueNode, *mut ValueNode, 8, 9> {
                    parent: internal,
                    child_idx: idx as u16,
                    _of: std::marker::PhantomData,
                };
            depth = depth.wrapping_add(1);
            curr = *(&raw mut (*internal).children as *mut *mut TreeNodeBase<TupleValueNode, *mut ValueNode>).add(idx);
        }
        let mut leaf = curr as *mut LeafNode<TupleValueNode, *mut ValueNode>;
        let pos = Self::lower_bound(leaf, k);
        leaf =
            Self::unshare_path_to_leaf(this, path as *mut PathEntry<TupleValueNode, *mut ValueNode, 8, 9>, depth, leaf);
        if pos < (*leaf).base.num_keys as usize && eq_i32(<LeafNode<TupleValueNode, *mut ValueNode>>::key(leaf, pos), k)
        {
            return pair::with_u1(<LeafNode<TupleValueNode, *mut ValueNode>>::entries_mut(leaf).add(pos), false);
        }
        (*this).size = (*this).size.wrapping_add(1);
        if (*leaf).base.num_keys < 8 {
            return pair::with_u1(Self::insert_into_non_full_leaf_value_node_tuple(leaf, pos, k), true);
        }
        // Split full leaf into `leaf` (left) and `right`.
        let right = Self::alloc_leaf(this);
        let left_entries = <LeafNode<TupleValueNode, *mut ValueNode>>::entries_mut(leaf);
        let right_entries = <LeafNode<TupleValueNode, *mut ValueNode>>::entries_mut(right);
        let inserted_ptr: *mut pair<TupleValueNode, *mut ValueNode> = if pos <= MIN_KEYS {
            for i in 0..MIN_KEYS {
                rt::new_at(right_entries.add(i), *left_entries.add(MIN_KEYS + i));
            }
            (*right).base.num_keys = MIN_KEYS as u16;
            (*leaf).base.num_keys = MIN_KEYS as u16;
            Self::insert_into_non_full_leaf_value_node_tuple(leaf, pos, k)
        } else {
            let split = MIN_KEYS + 1;
            let right_initial: usize = 8 - (MIN_KEYS + 1);
            for i in 0..right_initial {
                rt::new_at(right_entries.add(i), *left_entries.add(split + i));
            }
            (*leaf).base.num_keys = split as u16;
            (*right).base.num_keys = right_initial as u16;
            Self::insert_into_non_full_leaf_value_node_tuple(right, pos - split, k)
        };
        let mut up_key = *<LeafNode<TupleValueNode, *mut ValueNode>>::key(right, 0);
        let mut up_child = right as *mut TreeNodeBase<TupleValueNode, *mut ValueNode>;
        let mut d = (depth as i32).wrapping_sub(1);
        while d >= 0 {
            {
                let parent =
                    (*(path as *mut PathEntry<TupleValueNode, *mut ValueNode, 8, 9>).offset(d as isize)).parent;
                let idx = (*(path as *mut PathEntry<TupleValueNode, *mut ValueNode, 8, 9>).offset(d as isize)).child_idx
                    as usize;
                let p_count = (*parent).base.num_keys as usize;
                if p_count < 8 {
                    let p_keys = InternalNode::<TupleValueNode, *mut ValueNode, 8, 9>::keys_mut(parent);
                    let mut i = p_count;
                    while i > idx {
                        Self::set_key(parent, i, *p_keys.add(i - 1));
                        *(&raw mut (*parent).children as *mut *mut TreeNodeBase<TupleValueNode, *mut ValueNode>)
                            .add(i.wrapping_add(1)) = *(&raw mut (*parent).children
                            as *mut *mut TreeNodeBase<TupleValueNode, *mut ValueNode>)
                            .add(i);
                        i -= 1;
                    }
                    Self::set_key(parent, idx, up_key);
                    *(&raw mut (*parent).children as *mut *mut TreeNodeBase<TupleValueNode, *mut ValueNode>)
                        .add(idx + 1) = up_child;
                    (*parent).base.num_keys = (p_count + 1) as u16;
                    return pair::with_u1(inserted_ptr, true);
                }
                // Split full InternalNode `parent`.
                rt::local!(tmp_keys_buf, rt::Align8<[i8; 144]>);
                let tmp_keys = launder::<*mut TupleValueNode>(&raw mut (*tmp_keys_buf).0 as *mut TupleValueNode);
                rt::local!(tmp_children, [*mut TreeNodeBase<TupleValueNode, *mut ValueNode>; 10]);
                let p_keys =
                    InternalNode::<TupleValueNode, *mut ValueNode, 8, 9>::keys_mut(parent) as *const TupleValueNode;
                for i in 0..idx {
                    rt::new_at(tmp_keys.add(i), *p_keys.add(i));
                    *(tmp_children as *mut *mut TreeNodeBase<TupleValueNode, *mut ValueNode>).add(i) =
                        *(&raw mut (*parent).children as *mut *mut TreeNodeBase<TupleValueNode, *mut ValueNode>).add(i);
                }
                *(tmp_children as *mut *mut TreeNodeBase<TupleValueNode, *mut ValueNode>).add(idx) =
                    *(&raw mut (*parent).children as *mut *mut TreeNodeBase<TupleValueNode, *mut ValueNode>).add(idx);
                rt::new_at(tmp_keys.add(idx), up_key);
                *(tmp_children as *mut *mut TreeNodeBase<TupleValueNode, *mut ValueNode>).add(idx + 1) = up_child;
                for i in idx..8 {
                    rt::new_at(tmp_keys.add(i + 1), *p_keys.add(i));
                    *(tmp_children as *mut *mut TreeNodeBase<TupleValueNode, *mut ValueNode>).add(i + 2) =
                        *(&raw mut (*parent).children as *mut *mut TreeNodeBase<TupleValueNode, *mut ValueNode>)
                            .add(i + 1);
                }
                (*parent).base.num_keys = MIN_KEYS as u16;
                for i in 0..MIN_KEYS {
                    Self::set_key(parent, i, *tmp_keys.add(i));
                    *(&raw mut (*parent).children as *mut *mut TreeNodeBase<TupleValueNode, *mut ValueNode>).add(i) =
                        *(tmp_children as *mut *mut TreeNodeBase<TupleValueNode, *mut ValueNode>).add(i);
                }
                (*parent).children[MIN_KEYS] = (*tmp_children)[MIN_KEYS];
                let right_internal = Self::alloc_internal(this);
                (*right_internal).base.num_keys = MIN_KEYS as u16;
                for i in 0..MIN_KEYS {
                    Self::set_key(right_internal, i, *tmp_keys.add(MIN_KEYS + 1 + i));
                    *(&raw mut (*right_internal).children as *mut *mut TreeNodeBase<TupleValueNode, *mut ValueNode>)
                        .add(i) =
                        *(tmp_children as *mut *mut TreeNodeBase<TupleValueNode, *mut ValueNode>).add(MIN_KEYS + 1 + i);
                }
                (*right_internal).children[MIN_KEYS] = (*tmp_children)[8 + 1];
                TupleValueNode::assign(&raw mut up_key, tmp_keys.add(MIN_KEYS));
                up_child = right_internal as *mut TreeNodeBase<TupleValueNode, *mut ValueNode>;
            }
            d -= 1;
        }
        check_lt!(depth.wrapping_add(1));
        let new_root = Self::alloc_internal(this);
        (*new_root).base.num_keys = 1;
        Self::set_key(new_root, 0, up_key);
        (*new_root).children[0] = (*this).root;
        (*new_root).children[1] = up_child;
        (*this).root = new_root as *mut TreeNodeBase<TupleValueNode, *mut ValueNode>;
        pair::with_u1(inserted_ptr, true)
    }

    #[inline]
    pub unsafe fn insert_impl_tuple(
        this: *mut Self,
        k: *const TupleValueNode,
        args: *const *mut ValueNode,
    ) -> pair<*mut pair<TupleValueNode, *mut ValueNode>, bool> {
        if (*this).root.is_null() {
            let mut leaf = Self::alloc_leaf(this);
            let res = Self::insert_into_non_full_leaf_value_node_leaf_node(leaf, 0, k, args);
            (*this).root = leaf as *mut TreeNodeBase<TupleValueNode, *mut ValueNode>;
            (*this).size = 1;
            return pair::with_u1(res, true);
        }
        rt::local!(path, [PathEntry<TupleValueNode, *mut ValueNode, 8, 9>; MAX_DEPTH]);
        let mut depth: usize = 0;
        let mut curr = (*this).root;
        while !(*curr).is_leaf {
            let internal = curr as *mut InternalNode<TupleValueNode, *mut ValueNode, 8, 9>;
            let idx = Self::find_child_index(internal, k);
            *(path as *mut PathEntry<TupleValueNode, *mut ValueNode, 8, 9>).add(depth) =
                PathEntry::<TupleValueNode, *mut ValueNode, 8, 9> {
                    parent: internal,
                    child_idx: idx as u16,
                    _of: std::marker::PhantomData,
                };
            depth = depth.wrapping_add(1);
            curr = *(&raw mut (*internal).children as *mut *mut TreeNodeBase<TupleValueNode, *mut ValueNode>).add(idx);
        }
        let mut leaf = curr as *mut LeafNode<TupleValueNode, *mut ValueNode>;
        let pos = Self::lower_bound(leaf, k);
        leaf =
            Self::unshare_path_to_leaf(this, path as *mut PathEntry<TupleValueNode, *mut ValueNode, 8, 9>, depth, leaf);
        if pos < (*leaf).base.num_keys as usize && eq_i32(<LeafNode<TupleValueNode, *mut ValueNode>>::key(leaf, pos), k)
        {
            return pair::with_u1(<LeafNode<TupleValueNode, *mut ValueNode>>::entries_mut(leaf).add(pos), false);
        }
        (*this).size = (*this).size.wrapping_add(1);
        if (*leaf).base.num_keys < 8 {
            return pair::with_u1(Self::insert_into_non_full_leaf_value_node_leaf_node(leaf, pos, k, args), true);
        }
        // Split full leaf into `leaf` (left) and `right`.
        let right = Self::alloc_leaf(this);
        let left_entries = <LeafNode<TupleValueNode, *mut ValueNode>>::entries_mut(leaf);
        let right_entries = <LeafNode<TupleValueNode, *mut ValueNode>>::entries_mut(right);
        let inserted_ptr: *mut pair<TupleValueNode, *mut ValueNode> = if pos <= MIN_KEYS {
            for i in 0..MIN_KEYS {
                rt::new_at(right_entries.add(i), *left_entries.add(MIN_KEYS + i));
            }
            (*right).base.num_keys = MIN_KEYS as u16;
            (*leaf).base.num_keys = MIN_KEYS as u16;
            Self::insert_into_non_full_leaf_value_node_leaf_node(leaf, pos, k, args)
        } else {
            let split = MIN_KEYS + 1;
            let right_initial: usize = 8 - (MIN_KEYS + 1);
            for i in 0..right_initial {
                rt::new_at(right_entries.add(i), *left_entries.add(split + i));
            }
            (*leaf).base.num_keys = split as u16;
            (*right).base.num_keys = right_initial as u16;
            Self::insert_into_non_full_leaf_value_node_leaf_node(right, pos - split, k, args)
        };
        let mut up_key = *<LeafNode<TupleValueNode, *mut ValueNode>>::key(right, 0);
        let mut up_child = right as *mut TreeNodeBase<TupleValueNode, *mut ValueNode>;
        let mut d = (depth as i32).wrapping_sub(1);
        while d >= 0 {
            {
                let parent =
                    (*(path as *mut PathEntry<TupleValueNode, *mut ValueNode, 8, 9>).offset(d as isize)).parent;
                let idx = (*(path as *mut PathEntry<TupleValueNode, *mut ValueNode, 8, 9>).offset(d as isize)).child_idx
                    as usize;
                let p_count = (*parent).base.num_keys as usize;
                if p_count < 8 {
                    let p_keys = InternalNode::<TupleValueNode, *mut ValueNode, 8, 9>::keys_mut(parent);
                    let mut i = p_count;
                    while i > idx {
                        Self::set_key(parent, i, *p_keys.add(i - 1));
                        *(&raw mut (*parent).children as *mut *mut TreeNodeBase<TupleValueNode, *mut ValueNode>)
                            .add(i.wrapping_add(1)) = *(&raw mut (*parent).children
                            as *mut *mut TreeNodeBase<TupleValueNode, *mut ValueNode>)
                            .add(i);
                        i -= 1;
                    }
                    Self::set_key(parent, idx, up_key);
                    *(&raw mut (*parent).children as *mut *mut TreeNodeBase<TupleValueNode, *mut ValueNode>)
                        .add(idx + 1) = up_child;
                    (*parent).base.num_keys = (p_count + 1) as u16;
                    return pair::with_u1(inserted_ptr, true);
                }
                // Split full InternalNode `parent`.
                rt::local!(tmp_keys_buf, rt::Align8<[i8; 144]>);
                let tmp_keys = launder::<*mut TupleValueNode>(&raw mut (*tmp_keys_buf).0 as *mut TupleValueNode);
                rt::local!(tmp_children, [*mut TreeNodeBase<TupleValueNode, *mut ValueNode>; 10]);
                let p_keys =
                    InternalNode::<TupleValueNode, *mut ValueNode, 8, 9>::keys_mut(parent) as *const TupleValueNode;
                for i in 0..idx {
                    rt::new_at(tmp_keys.add(i), *p_keys.add(i));
                    *(tmp_children as *mut *mut TreeNodeBase<TupleValueNode, *mut ValueNode>).add(i) =
                        *(&raw mut (*parent).children as *mut *mut TreeNodeBase<TupleValueNode, *mut ValueNode>).add(i);
                }
                *(tmp_children as *mut *mut TreeNodeBase<TupleValueNode, *mut ValueNode>).add(idx) =
                    *(&raw mut (*parent).children as *mut *mut TreeNodeBase<TupleValueNode, *mut ValueNode>).add(idx);
                rt::new_at(tmp_keys.add(idx), up_key);
                *(tmp_children as *mut *mut TreeNodeBase<TupleValueNode, *mut ValueNode>).add(idx + 1) = up_child;
                for i in idx..8 {
                    rt::new_at(tmp_keys.add(i + 1), *p_keys.add(i));
                    *(tmp_children as *mut *mut TreeNodeBase<TupleValueNode, *mut ValueNode>).add(i + 2) =
                        *(&raw mut (*parent).children as *mut *mut TreeNodeBase<TupleValueNode, *mut ValueNode>)
                            .add(i + 1);
                }
                (*parent).base.num_keys = MIN_KEYS as u16;
                for i in 0..MIN_KEYS {
                    Self::set_key(parent, i, *tmp_keys.add(i));
                    *(&raw mut (*parent).children as *mut *mut TreeNodeBase<TupleValueNode, *mut ValueNode>).add(i) =
                        *(tmp_children as *mut *mut TreeNodeBase<TupleValueNode, *mut ValueNode>).add(i);
                }
                (*parent).children[MIN_KEYS] = (*tmp_children)[MIN_KEYS];
                let right_internal = Self::alloc_internal(this);
                (*right_internal).base.num_keys = MIN_KEYS as u16;
                for i in 0..MIN_KEYS {
                    Self::set_key(right_internal, i, *tmp_keys.add(MIN_KEYS + 1 + i));
                    *(&raw mut (*right_internal).children as *mut *mut TreeNodeBase<TupleValueNode, *mut ValueNode>)
                        .add(i) =
                        *(tmp_children as *mut *mut TreeNodeBase<TupleValueNode, *mut ValueNode>).add(MIN_KEYS + 1 + i);
                }
                (*right_internal).children[MIN_KEYS] = (*tmp_children)[8 + 1];
                TupleValueNode::assign(&raw mut up_key, tmp_keys.add(MIN_KEYS));
                up_child = right_internal as *mut TreeNodeBase<TupleValueNode, *mut ValueNode>;
            }
            d -= 1;
        }
        check_lt!(depth.wrapping_add(1));
        let new_root = Self::alloc_internal(this);
        (*new_root).base.num_keys = 1;
        Self::set_key(new_root, 0, up_key);
        (*new_root).children[0] = (*this).root;
        (*new_root).children[1] = up_child;
        (*this).root = new_root as *mut TreeNodeBase<TupleValueNode, *mut ValueNode>;
        pair::with_u1(inserted_ptr, true)
    }

    #[inline]
    pub unsafe fn mutate_values_rec_value_node(
        this: *mut Self,
        curr: *mut TreeNodeBase<TupleValueNode, *mut ValueNode>,
        path: *mut PathEntry<TupleValueNode, *mut ValueNode, 8, 9>,
        depth: usize,
        mut path_unshared: bool,
        fn_: impl Fn(*const TupleValueNode, *mut *mut ValueNode) + Copy,
    ) {
        if (*curr).is_leaf {
            let mut leaf = curr as *mut LeafNode<TupleValueNode, *mut ValueNode>;
            let mut unshared = path_unshared && (*leaf).base.ref_count == 1;
            let mut i: usize = 0;
            let n = (*leaf).base.num_keys as usize;
            while i < n {
                'next: {
                    if !unshared {
                        let mut temp_val = *<LeafNode<TupleValueNode, *mut ValueNode>>::value(leaf, i);
                        fn_(<LeafNode<TupleValueNode, *mut ValueNode>>::key(leaf, i), &raw mut temp_val);
                        if Self::value_equals(temp_val, *<LeafNode<TupleValueNode, *mut ValueNode>>::value(leaf, i)) {
                            break 'next;
                        }
                        leaf = Self::unshare_path_to_leaf(this, path, depth, leaf);
                        unshared = true;
                        *<LeafNode<TupleValueNode, *mut ValueNode>>::value(leaf, i) = temp_val;
                        break 'next;
                    }
                    fn_(
                        <LeafNode<TupleValueNode, *mut ValueNode>>::key(leaf, i),
                        <LeafNode<TupleValueNode, *mut ValueNode>>::value(leaf, i),
                    );
                }
                i += 1;
            }
            return;
        }
        let mut internal = curr as *mut InternalNode<TupleValueNode, *mut ValueNode, 8, 9>;
        let count = (*internal).base.num_keys as usize;
        let mut i: usize = 0;
        while i <= count {
            *path.add(depth) = PathEntry::<TupleValueNode, *mut ValueNode, 8, 9> {
                parent: internal,
                child_idx: i as u16,
                _of: std::marker::PhantomData,
            };
            Self::mutate_values_rec_value_node(
                this,
                *(&raw mut (*internal).children as *mut *mut TreeNodeBase<TupleValueNode, *mut ValueNode>).add(i),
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
            i += 1;
        }
    }
}

impl KnaMap<u32, AvailableExpression, 8, 9> {
    #[inline]
    pub unsafe fn erase(this: *mut Self, k: *const u32) -> usize {
        if (*this).root.is_null() {
            return 0;
        }
        rt::local!(path, [PathEntry<u32, AvailableExpression, 8, 9>; MAX_DEPTH]);
        let mut depth: usize = 0;
        let mut curr = (*this).root;
        while !(*curr).is_leaf {
            let internal = curr as *mut InternalNode<u32, AvailableExpression, 8, 9>;
            let idx = Self::find_child_index(internal, k);
            *(path as *mut PathEntry<u32, AvailableExpression, 8, 9>).add(depth) =
                PathEntry::<u32, AvailableExpression, 8, 9> {
                    parent: internal,
                    child_idx: idx as u16,
                    _of: std::marker::PhantomData,
                };
            depth = depth.wrapping_add(1);
            curr = *(&raw mut (*internal).children as *mut *mut TreeNodeBase<u32, AvailableExpression>).add(idx);
        }
        let mut leaf = curr as *mut LeafNode<u32, AvailableExpression>;
        let pos = Self::lower_bound(leaf, k);
        if pos == (*leaf).base.num_keys as usize || *<LeafNode<u32, AvailableExpression>>::key(leaf, pos) != *k {
            return 0;
        }
        if depth == 0 || (*leaf).base.num_keys as usize > MIN_KEYS {
            if depth == 0 && (*leaf).base.num_keys == 1 {
                Self::release(this, (*this).root);
                (*this).root = std::ptr::null_mut::<TreeNodeBase<u32, AvailableExpression>>();
                (*this).size = 0;
                return 1;
            }
            leaf =
                Self::unshare_path_to_leaf(this, path as *mut PathEntry<u32, AvailableExpression, 8, 9>, depth, leaf);
            let entries = <LeafNode<u32, AvailableExpression>>::entries_mut(leaf);
            let count = (*leaf).base.num_keys as usize;
            let mut i = pos;
            while i.wrapping_add(1) < count {
                pair::<u32, AvailableExpression>::assign_move(entries.add(i), entries.add(i.wrapping_add(1)));
                i = i.wrapping_add(1);
            }
            (*leaf).base.num_keys = count.wrapping_sub(1) as u16;
            (*this).size = (*this).size.wrapping_sub(1);
            return 1;
        }
        Self::erase_if(this, &mut EraseClosure::<u32, AvailableExpression, 8> { k, _of: std::marker::PhantomData })
    }

    #[inline]
    pub unsafe fn erase_if(this: *mut Self, pred: *mut EraseClosure<u32, AvailableExpression>) -> usize {
        if (*this).root.is_null() {
            return 0;
        }
        let process_leaf = KnaMapEraseIfClosureU32 { pred, _of: std::marker::PhantomData };
        if (*(*this).root).is_leaf {
            let mut leaf = (*this).root as *mut LeafNode<u32, AvailableExpression>;
            let old_count = (*leaf).base.num_keys as usize;
            let write_idx = KnaMapEraseIfClosureU32::call(
                &raw const process_leaf,
                &raw mut leaf,
                (*leaf).base.ref_count == 1,
                move |l: *mut *mut LeafNode<u32, AvailableExpression>| {
                    *l = Self::unshare_leaf(this, *l);
                    (*this).root = *l as *mut TreeNodeBase<u32, AvailableExpression>;
                },
            );
            let erased = old_count.wrapping_sub(write_idx);
            if erased == 0 {
                return 0;
            }
            if write_idx == 0 {
                Self::release(this, (*this).root);
                (*this).root = std::ptr::null_mut::<TreeNodeBase<u32, AvailableExpression>>();
                (*this).size = 0;
                return erased;
            }
            (*leaf).base.num_keys = write_idx as u16;
            (*this).size = (*this).size.wrapping_sub(erased as u32);
            return erased;
        }
        rt::object!(
            SmallVector<*mut LeafNode<u32, AvailableExpression>, 64>,
            old_leaves = <SmallVector<*mut LeafNode<u32, AvailableExpression>, 64>>::construct::<{ INLINE_SIZE_64 }>()
        );
        Self::collect_leaves((*this).root, old_leaves);
        rt::object!(
            SmallVector<*mut LeafNode<u32, AvailableExpression>, 64>,
            out_leaves = <SmallVector<*mut LeafNode<u32, AvailableExpression>, 64>>::construct::<{ INLINE_SIZE_64 }>()
        );
        let mut tree_detached = false;
        let mut leaf_idx: usize = 0;
        // Transfers ownership of all leaves from the internal tree to `old_leaves`
        // on the first mutation/erasure: increments each leaf's ref_count before
        // releasing `root` (which drops the internal nodes' references), so leaves
        // exclusively owned by `*this` end up with `ref_count == 1`.
        let ensure_detached = {
            let tree_detached = &raw mut tree_detached;
            let leaf_idx = &raw const leaf_idx;
            move || {
                if *tree_detached {
                    return;
                }
                *tree_detached = true;
                for l in rt::values(
                    <SmallVector<*mut LeafNode<u32, AvailableExpression>, 64>>::begin_mut(old_leaves),
                    <SmallVector<*mut LeafNode<u32, AvailableExpression>, 64>>::end_mut(old_leaves),
                ) {
                    Self::add_ref(l as *mut TreeNodeBase<u32, AvailableExpression>);
                }
                Self::release(this, (*this).root);
                (*this).root = std::ptr::null_mut::<TreeNodeBase<u32, AvailableExpression>>();
                <SmallVector<*mut LeafNode<u32, AvailableExpression>, 64>>::reserve(
                    out_leaves,
                    <SmallVector<*mut LeafNode<u32, AvailableExpression>, 64>>::size(old_leaves),
                );
                let mut j: usize = 0;
                while j < *leaf_idx {
                    <SmallVector<*mut LeafNode<u32, AvailableExpression>, 64>>::push_back(
                        out_leaves,
                        *<SmallVector<*mut LeafNode<u32, AvailableExpression>, 64>>::index_mut(old_leaves, j),
                    );
                    j += 1;
                }
            }
        };
        let old_total_size = (*this).size as usize;
        let mut new_total_size: usize = 0;
        while leaf_idx < <SmallVector<*mut LeafNode<u32, AvailableExpression>, 64>>::size(old_leaves) {
            'next: {
                let mut leaf =
                    *<SmallVector<*mut LeafNode<u32, AvailableExpression>, 64>>::index_mut(old_leaves, leaf_idx);
                let old_count = (*leaf).base.num_keys as usize;
                let write_idx = KnaMapEraseIfClosureU32::call(
                    &raw const process_leaf,
                    &raw mut leaf,
                    tree_detached && (*leaf).base.ref_count == 1,
                    move |l: *mut *mut LeafNode<u32, AvailableExpression>| {
                        ensure_detached();
                        if (**l).base.ref_count > 1 {
                            *l = Self::unshare_leaf(this, *l);
                        }
                    },
                );
                if write_idx == 0 {
                    ensure_detached();
                    Self::release(this, leaf as *mut TreeNodeBase<u32, AvailableExpression>);
                    break 'next;
                }
                if write_idx < old_count {
                    (*leaf).base.num_keys = write_idx as u16;
                }
                new_total_size = new_total_size.wrapping_add(write_idx);
                if tree_detached {
                    Self::append_or_coalesce_leaf(this, out_leaves, leaf);
                }
            }
            leaf_idx = leaf_idx.wrapping_add(1);
        }
        if !tree_detached {
            return 0;
        }
        Self::build_tree_from_leaves::<{ MAX_CHILDREN }, { MIN_KEYS }>(this, out_leaves, new_total_size);
        old_total_size.wrapping_sub(new_total_size)
    }

    #[inline]
    pub unsafe fn erase_if_merge_for_loop_closure(
        this: *mut Self,
        pred: *mut KnownNodeAspectsMergeForLoopClosure_10,
    ) -> usize {
        if (*this).root.is_null() {
            return 0;
        }
        let process_leaf = KnaMapEraseIfClosure::<u32, AvailableExpression, 8, KnownNodeAspectsMergeForLoopClosure_10> {
            pred,
            _of: std::marker::PhantomData,
        };
        if (*(*this).root).is_leaf {
            let mut leaf = (*this).root as *mut LeafNode<u32, AvailableExpression>;
            let old_count = (*leaf).base.num_keys as usize;
            let write_idx =
                KnaMapEraseIfClosure::<u32, AvailableExpression, 8, KnownNodeAspectsMergeForLoopClosure_10>::call(
                    &raw const process_leaf,
                    &raw mut leaf,
                    (*leaf).base.ref_count == 1,
                    move |l: *mut *mut LeafNode<u32, AvailableExpression>| {
                        *l = Self::unshare_leaf(this, *l);
                        (*this).root = *l as *mut TreeNodeBase<u32, AvailableExpression>;
                    },
                );
            let erased = old_count.wrapping_sub(write_idx);
            if erased == 0 {
                return 0;
            }
            if write_idx == 0 {
                Self::release(this, (*this).root);
                (*this).root = std::ptr::null_mut::<TreeNodeBase<u32, AvailableExpression>>();
                (*this).size = 0;
                return erased;
            }
            (*leaf).base.num_keys = write_idx as u16;
            (*this).size = (*this).size.wrapping_sub(erased as u32);
            return erased;
        }
        rt::object!(
            SmallVector<*mut LeafNode<u32, AvailableExpression>, 64>,
            old_leaves = <SmallVector<*mut LeafNode<u32, AvailableExpression>, 64>>::construct::<{ INLINE_SIZE_64 }>()
        );
        Self::collect_leaves((*this).root, old_leaves);
        rt::object!(
            SmallVector<*mut LeafNode<u32, AvailableExpression>, 64>,
            out_leaves = <SmallVector<*mut LeafNode<u32, AvailableExpression>, 64>>::construct::<{ INLINE_SIZE_64 }>()
        );
        let mut tree_detached = false;
        let mut leaf_idx: usize = 0;
        // Transfers ownership of all leaves from the internal tree to `old_leaves`
        // on the first mutation/erasure: increments each leaf's ref_count before
        // releasing `root` (which drops the internal nodes' references), so leaves
        // exclusively owned by `*this` end up with `ref_count == 1`.
        let ensure_detached = {
            let tree_detached = &raw mut tree_detached;
            let leaf_idx = &raw const leaf_idx;
            move || {
                if *tree_detached {
                    return;
                }
                *tree_detached = true;
                for l in rt::values(
                    <SmallVector<*mut LeafNode<u32, AvailableExpression>, 64>>::begin_mut(old_leaves),
                    <SmallVector<*mut LeafNode<u32, AvailableExpression>, 64>>::end_mut(old_leaves),
                ) {
                    Self::add_ref(l as *mut TreeNodeBase<u32, AvailableExpression>);
                }
                Self::release(this, (*this).root);
                (*this).root = std::ptr::null_mut::<TreeNodeBase<u32, AvailableExpression>>();
                <SmallVector<*mut LeafNode<u32, AvailableExpression>, 64>>::reserve(
                    out_leaves,
                    <SmallVector<*mut LeafNode<u32, AvailableExpression>, 64>>::size(old_leaves),
                );
                let mut j: usize = 0;
                while j < *leaf_idx {
                    <SmallVector<*mut LeafNode<u32, AvailableExpression>, 64>>::push_back(
                        out_leaves,
                        *<SmallVector<*mut LeafNode<u32, AvailableExpression>, 64>>::index_mut(old_leaves, j),
                    );
                    j += 1;
                }
            }
        };
        let old_total_size = (*this).size as usize;
        let mut new_total_size: usize = 0;
        while leaf_idx < <SmallVector<*mut LeafNode<u32, AvailableExpression>, 64>>::size(old_leaves) {
            'next: {
                let mut leaf =
                    *<SmallVector<*mut LeafNode<u32, AvailableExpression>, 64>>::index_mut(old_leaves, leaf_idx);
                let old_count = (*leaf).base.num_keys as usize;
                let write_idx =
                    KnaMapEraseIfClosure::<u32, AvailableExpression, 8, KnownNodeAspectsMergeForLoopClosure_10>::call(
                        &raw const process_leaf,
                        &raw mut leaf,
                        tree_detached && (*leaf).base.ref_count == 1,
                        move |l: *mut *mut LeafNode<u32, AvailableExpression>| {
                            ensure_detached();
                            if (**l).base.ref_count > 1 {
                                *l = Self::unshare_leaf(this, *l);
                            }
                        },
                    );
                if write_idx == 0 {
                    ensure_detached();
                    Self::release(this, leaf as *mut TreeNodeBase<u32, AvailableExpression>);
                    break 'next;
                }
                if write_idx < old_count {
                    (*leaf).base.num_keys = write_idx as u16;
                }
                new_total_size = new_total_size.wrapping_add(write_idx);
                if tree_detached {
                    Self::append_or_coalesce_leaf(this, out_leaves, leaf);
                }
            }
            leaf_idx = leaf_idx.wrapping_add(1);
        }
        if !tree_detached {
            return 0;
        }
        Self::build_tree_from_leaves::<{ MAX_CHILDREN }, { MIN_KEYS }>(this, out_leaves, new_total_size);
        old_total_size.wrapping_sub(new_total_size)
    }

    #[inline]
    pub unsafe fn destructively_merge_with(
        this: *mut Self,
        rhs: *const Self,
        merge: *mut KnownNodeAspectsMergeClosure_2,
        keep_lhs_only: *mut NeverKeepLhsOnly,
    ) {
        if (*this).root.is_null() {
            return;
        }
        if (*rhs).root.is_null() {
            Self::clear(this);
            return;
        }
        if Self::is_shared_with(this, rhs)
            && Self::can_skip_shared_range_const_iterator_u32(Self::begin(this), Self::end(this), merge)
        {
            return;
        }
        let mut rhs_it = Self::begin(rhs);
        let mut rhs_end = Self::end(rhs);
        let mut eval_entry =
            KnaMapDestructivelyMergeWithClosureAvailableExpression { merge, _of: std::marker::PhantomData };
        let process_leaf = KnaMapDestructivelyMergeWithClosureAvailableExpression_2 {
            rhs_it: &raw mut rhs_it,
            rhs_end: &raw mut rhs_end,
            eval_entry: &raw mut eval_entry,
            keep_lhs_only,
            _of: std::marker::PhantomData,
        };
        if (*(*this).root).is_leaf {
            let mut leaf = (*this).root as *mut LeafNode<u32, AvailableExpression>;
            let old_count = (*leaf).base.num_keys as usize;
            let write_idx = KnaMapDestructivelyMergeWithClosureAvailableExpression_2::call(
                &raw const process_leaf,
                &raw mut leaf,
                (*leaf).base.ref_count == 1,
                move |l: *mut *mut LeafNode<u32, AvailableExpression>| {
                    *l = Self::unshare_leaf(this, *l);
                    (*this).root = *l as *mut TreeNodeBase<u32, AvailableExpression>;
                },
            );
            if write_idx == old_count {
                return;
            }
            if write_idx == 0 {
                Self::release(this, (*this).root);
                (*this).root = std::ptr::null_mut::<TreeNodeBase<u32, AvailableExpression>>();
                (*this).size = 0;
                return;
            }
            (*leaf).base.num_keys = write_idx as u16;
            (*this).size = write_idx as u32;
            return;
        }
        rt::object!(
            SmallVector<*mut LeafNode<u32, AvailableExpression>, 64>,
            old_leaves = <SmallVector<*mut LeafNode<u32, AvailableExpression>, 64>>::construct::<{ INLINE_SIZE_64 }>()
        );
        Self::collect_leaves((*this).root, old_leaves);
        rt::object!(
            SmallVector<*mut LeafNode<u32, AvailableExpression>, 64>,
            out_leaves = <SmallVector<*mut LeafNode<u32, AvailableExpression>, 64>>::construct::<{ INLINE_SIZE_64 }>()
        );
        let mut tree_detached = false;
        let mut leaf_idx: usize = 0;
        let ensure_detached = {
            let tree_detached = &raw mut tree_detached;
            let leaf_idx = &raw const leaf_idx;
            move || {
                if *tree_detached {
                    return;
                }
                *tree_detached = true;
                for l in rt::values(
                    <SmallVector<*mut LeafNode<u32, AvailableExpression>, 64>>::begin_mut(old_leaves),
                    <SmallVector<*mut LeafNode<u32, AvailableExpression>, 64>>::end_mut(old_leaves),
                ) {
                    Self::add_ref(l as *mut TreeNodeBase<u32, AvailableExpression>);
                }
                Self::release(this, (*this).root);
                (*this).root = std::ptr::null_mut::<TreeNodeBase<u32, AvailableExpression>>();
                <SmallVector<*mut LeafNode<u32, AvailableExpression>, 64>>::reserve(
                    out_leaves,
                    <SmallVector<*mut LeafNode<u32, AvailableExpression>, 64>>::size(old_leaves),
                );
                let mut j: usize = 0;
                while j < *leaf_idx {
                    <SmallVector<*mut LeafNode<u32, AvailableExpression>, 64>>::push_back(
                        out_leaves,
                        *<SmallVector<*mut LeafNode<u32, AvailableExpression>, 64>>::index_mut(old_leaves, j),
                    );
                    j += 1;
                }
            }
        };
        let mut new_total_size: usize = 0;
        while leaf_idx < <SmallVector<*mut LeafNode<u32, AvailableExpression>, 64>>::size(old_leaves) {
            'next: {
                let mut leaf =
                    *<SmallVector<*mut LeafNode<u32, AvailableExpression>, 64>>::index_mut(old_leaves, leaf_idx);
                let old_count = (*leaf).base.num_keys as usize;
                let first_k = <LeafNode<u32, AvailableExpression>>::key(leaf, 0);
                while KnaMapConstIteratorAvailableExpression::ne(&raw const rhs_it, &raw const rhs_end)
                    && (*KnaMapConstIteratorAvailableExpression::arrow(&raw const rhs_it)).first < *first_k
                {
                    KnaMapConstIteratorAvailableExpression::inc(&raw mut rhs_it);
                }
                if KnaMapConstIteratorAvailableExpression::ne(&raw const rhs_it, &raw const rhs_end)
                    && KnaMapConstIteratorAvailableExpression::current_leaf(&raw const rhs_it)
                        == leaf as *const LeafNode<u32, AvailableExpression>
                    && Self::can_skip_shared_range_u32(
                        <LeafNode<u32, AvailableExpression>>::entries_mut(leaf),
                        <LeafNode<u32, AvailableExpression>>::entries_mut(leaf).add(old_count),
                        merge,
                    )
                {
                    KnaMapConstIteratorAvailableExpression::skip_current_leaf(&raw mut rhs_it);
                    new_total_size = new_total_size.wrapping_add(old_count);
                    if tree_detached {
                        Self::append_or_coalesce_leaf(this, out_leaves, leaf);
                    }
                    break 'next;
                }
                let write_idx = KnaMapDestructivelyMergeWithClosureAvailableExpression_2::call(
                    &raw const process_leaf,
                    &raw mut leaf,
                    tree_detached && (*leaf).base.ref_count == 1,
                    move |l: *mut *mut LeafNode<u32, AvailableExpression>| {
                        ensure_detached();
                        if (**l).base.ref_count > 1 {
                            *l = Self::unshare_leaf(this, *l);
                        }
                    },
                );
                if write_idx == 0 {
                    ensure_detached();
                    Self::release(this, leaf as *mut TreeNodeBase<u32, AvailableExpression>);
                    break 'next;
                }
                if write_idx < old_count {
                    (*leaf).base.num_keys = write_idx as u16;
                }
                new_total_size = new_total_size.wrapping_add(write_idx);
                if tree_detached {
                    Self::append_or_coalesce_leaf(this, out_leaves, leaf);
                }
            }
            leaf_idx = leaf_idx.wrapping_add(1);
        }
        if !tree_detached {
            return;
        }
        Self::build_tree_from_leaves::<{ MAX_CHILDREN }, { MIN_KEYS }>(this, out_leaves, new_total_size);
    }

    #[inline]
    pub unsafe fn can_skip_shared_range_u32(
        first: *mut pair<u32, AvailableExpression>,
        last: *mut pair<u32, AvailableExpression>,
        merge: *mut KnownNodeAspectsMergeClosure_2,
    ) -> bool {
        let mut it = first;
        while it != last {
            let temp_val = (*it).second;
            if !KnownNodeAspectsMergeClosure_2::call(merge, (*it).first, temp_val, &raw const (*it).second) {
                return false;
            }
            it = it.add(1);
        }
        true
    }

    #[inline]
    pub unsafe fn can_skip_shared_range_const_iterator_u32(
        first: KnaMapConstIteratorAvailableExpression,
        last: KnaMapConstIteratorAvailableExpression,
        merge: *mut KnownNodeAspectsMergeClosure_2,
    ) -> bool {
        let mut it = first;
        while KnaMapConstIteratorAvailableExpression::ne(&raw const it, &raw const last) {
            let temp_val = (*KnaMapConstIteratorAvailableExpression::arrow(&raw const it)).second;
            if !KnownNodeAspectsMergeClosure_2::call(
                merge,
                (*KnaMapConstIteratorAvailableExpression::arrow(&raw const it)).first,
                temp_val,
                &raw const (*KnaMapConstIteratorAvailableExpression::arrow(&raw const it)).second,
            ) {
                return false;
            }
            KnaMapConstIteratorAvailableExpression::inc(&raw mut it);
        }
        true
    }

    #[inline]
    pub unsafe fn value_equals(a: AvailableExpression, b: AvailableExpression) -> bool { a.eq(b) }

    #[inline]
    pub unsafe fn find_child_index(node: *const InternalNode<u32, AvailableExpression, 8, 9>, k: *const u32) -> usize {
        let mut i: usize = 0;
        let count = (*node).base.num_keys as usize;
        let keys = InternalNode::<u32, AvailableExpression, 8, 9>::keys(node);
        while i < count && *k >= *keys.add(i) {
            i += 1;
        }
        i
    }

    #[inline]
    pub unsafe fn lower_bound(leaf: *const LeafNode<u32, AvailableExpression>, k: *const u32) -> usize {
        let mut i: usize = 0;
        let count = (*leaf).base.num_keys as usize;
        let entries = <LeafNode<u32, AvailableExpression>>::entries(leaf);
        while i < count && (*entries.add(i)).first < *k {
            i += 1;
        }
        i
    }

    #[inline]
    pub unsafe fn find_const_iterator(this: *const Self, k: *const u32) -> KnaMapConstIteratorAvailableExpression {
        if (*this).root.is_null() {
            return {
                rt::local!(v = KnaMapConstIteratorAvailableExpression::construct());
                *v
            };
        }
        let mut curr = (*this).root as *const TreeNodeBase<u32, AvailableExpression>;
        while !(*curr).is_leaf {
            let internal = curr as *const InternalNode<u32, AvailableExpression, 8, 9>;
            curr = *(&raw const (*internal).children as *const *mut TreeNodeBase<u32, AvailableExpression>)
                .add(Self::find_child_index(internal, k));
        }
        let leaf = curr as *const LeafNode<u32, AvailableExpression>;
        let pos = Self::lower_bound(leaf, k);
        if pos < (*leaf).base.num_keys as usize && *<LeafNode<u32, AvailableExpression>>::key(leaf, pos) == *k {
            return {
                rt::local!(v = KnaMapConstIteratorAvailableExpression::construct_with_leaf(leaf, pos as u16));
                *v
            };
        }
        {
            rt::local!(v = KnaMapConstIteratorAvailableExpression::construct());
            *v
        }
    }
}

impl EraseClosure<TupleValueNode, *mut ValueNode> {
    #[inline]
    pub unsafe fn call(this: *const Self, key: *const TupleValueNode, p2: *const *mut ValueNode) -> bool {
        eq_i32(key, (*this).k)
    }
}

impl EraseClosure<u32, AvailableExpression> {
    #[inline]
    pub unsafe fn call(this: *const Self, key: u32, p2: *const AvailableExpression) -> bool { key == *(*this).k }
}

impl KnaMapPropertyKey {
    #[inline]
    pub unsafe fn destructively_merge_with_value_node(
        this: *mut Self,
        rhs: *const Self,
        merge: *mut KnownNodeAspectsMergeForLoopClosure_3,
        keep_lhs_only: *mut KnownNodeAspectsMergeForLoopClosure_5,
    ) {
        if (*this).root.is_null() {
            return;
        }
        if (*rhs).root.is_null() {
            Self::erase_if::<KnaMapDestructivelyMergeWithClosureValueNodeKnaMapMergeForLoopClosureMergeForLoopClosure>(
                this,
                &mut KnaMapDestructivelyMergeWithClosureValueNodeKnaMapMergeForLoopClosureMergeForLoopClosure {
                    keep_lhs_only,
                    _of: std::marker::PhantomData,
                },
            );
            return;
        }
        if Self::is_shared_with(this, rhs)
            && Self::can_skip_shared_range::<
                KnaMapConstIteratorValueNodeKnaMap,
                *mut KnownNodeAspectsMergeForLoopClosure_3,
                false,
            >(Self::begin(this), Self::end(this), merge)
        {
            return;
        }
        let mut rhs_it = Self::begin(rhs);
        let mut rhs_end = Self::end(rhs);
        let mut eval_entry =
            KnaMapDestructivelyMergeWithClosureValueNodeKnaMapMergeForLoopClosureMergeForLoopClosure_2 {
                merge,
                _of: std::marker::PhantomData,
            };
        let process_leaf = KnaMapDestructivelyMergeWithClosureValueNodeKnaMapMergeForLoopClosureMergeForLoopClosure_3 {
            rhs_it: &raw mut rhs_it,
            rhs_end: &raw mut rhs_end,
            eval_entry: &raw mut eval_entry,
            keep_lhs_only,
            _of: std::marker::PhantomData,
        };
        if (*(*this).root).is_leaf {
            let mut leaf = (*this).root as *mut LeafNodePropertyKey;
            let old_count = (*leaf).base.num_keys as usize;
            let write_idx =
                KnaMapDestructivelyMergeWithClosureValueNodeKnaMapMergeForLoopClosureMergeForLoopClosure_3::call(
                    &raw const process_leaf,
                    &raw mut leaf,
                    (*leaf).base.ref_count == 1,
                    move |l: *mut *mut LeafNodePropertyKey| {
                        *l = Self::unshare_leaf_2(this, *l);
                        (*this).root = *l as *mut TreeNodeBasePropertyKey;
                    },
                );
            if write_idx == old_count {
                return;
            }
            if write_idx == 0 {
                Self::release_2(this, (*this).root);
                (*this).root = std::ptr::null_mut::<TreeNodeBasePropertyKey>();
                (*this).size = 0;
                return;
            }
            for i in write_idx..old_count {
                PairPropertyKey::destroy::<(), 0>(LeafNodePropertyKey::entries_mut(leaf).add(i));
            }
            (*leaf).base.num_keys = write_idx as u16;
            (*this).size = write_idx as u32;
            return;
        }
        rt::object!(
            SmallVector<*mut LeafNodePropertyKey, 64>,
            old_leaves = <SmallVector<*mut LeafNodePropertyKey, 64>>::construct::<{ INLINE_SIZE_64 }>()
        );
        Self::collect_leaves((*this).root, old_leaves);
        rt::object!(
            SmallVector<*mut LeafNodePropertyKey, 64>,
            out_leaves = <SmallVector<*mut LeafNodePropertyKey, 64>>::construct::<{ INLINE_SIZE_64 }>()
        );
        let mut tree_detached = false;
        let mut leaf_idx: usize = 0;
        let ensure_detached = {
            let tree_detached = &raw mut tree_detached;
            let leaf_idx = &raw const leaf_idx;
            move || {
                if *tree_detached {
                    return;
                }
                *tree_detached = true;
                for l in rt::values(
                    <SmallVector<*mut LeafNodePropertyKey, 64>>::begin_mut(old_leaves),
                    <SmallVector<*mut LeafNodePropertyKey, 64>>::end_mut(old_leaves),
                ) {
                    Self::add_ref(l as *mut TreeNodeBasePropertyKey);
                }
                Self::release_2(this, (*this).root);
                (*this).root = std::ptr::null_mut::<TreeNodeBasePropertyKey>();
                <SmallVector<*mut LeafNodePropertyKey, 64>>::reserve(
                    out_leaves,
                    <SmallVector<*mut LeafNodePropertyKey, 64>>::size(old_leaves),
                );
                let mut j: usize = 0;
                while j < *leaf_idx {
                    <SmallVector<*mut LeafNodePropertyKey, 64>>::push_back(
                        out_leaves,
                        *<SmallVector<*mut LeafNodePropertyKey, 64>>::index_mut(old_leaves, j),
                    );
                    j += 1;
                }
            }
        };
        let mut new_total_size: usize = 0;
        while leaf_idx < <SmallVector<*mut LeafNodePropertyKey, 64>>::size(old_leaves) {
            'next: {
                let mut leaf = *<SmallVector<*mut LeafNodePropertyKey, 64>>::index_mut(old_leaves, leaf_idx);
                let old_count = (*leaf).base.num_keys as usize;
                let first_k = LeafNodePropertyKey::key(leaf, 0);
                while KnaMapConstIteratorValueNodeKnaMap::ne(&raw const rhs_it, &raw const rhs_end)
                    && (*KnaMapConstIteratorValueNodeKnaMap::arrow(&raw const rhs_it)).first.lt(*first_k)
                {
                    KnaMapConstIteratorValueNodeKnaMap::inc(&raw mut rhs_it);
                }
                if KnaMapConstIteratorValueNodeKnaMap::ne(&raw const rhs_it, &raw const rhs_end)
                    && KnaMapConstIteratorValueNodeKnaMap::current_leaf(&raw const rhs_it)
                        == leaf as *const LeafNodePropertyKey
                    && Self::can_skip_shared_range::<
                        *mut PairPropertyKey,
                        *mut KnownNodeAspectsMergeForLoopClosure_3,
                        false,
                    >(
                        LeafNodePropertyKey::entries_mut(leaf),
                        LeafNodePropertyKey::entries_mut(leaf).add(old_count),
                        merge,
                    )
                {
                    KnaMapConstIteratorValueNodeKnaMap::skip_current_leaf(&raw mut rhs_it);
                    new_total_size = new_total_size.wrapping_add(old_count);
                    if tree_detached {
                        Self::append_or_coalesce_leaf_3::<{ MIN_KEYS }>(this, out_leaves, leaf);
                    }
                    break 'next;
                }
                let write_idx =
                    KnaMapDestructivelyMergeWithClosureValueNodeKnaMapMergeForLoopClosureMergeForLoopClosure_3::call(
                        &raw const process_leaf,
                        &raw mut leaf,
                        tree_detached && (*leaf).base.ref_count == 1,
                        move |l: *mut *mut LeafNodePropertyKey| {
                            ensure_detached();
                            if (**l).base.ref_count > 1 {
                                *l = Self::unshare_leaf_2(this, *l);
                            }
                        },
                    );
                if write_idx == 0 {
                    ensure_detached();
                    Self::release_2(this, leaf as *mut TreeNodeBasePropertyKey);
                    break 'next;
                }
                if write_idx < old_count {
                    for i in write_idx..old_count {
                        PairPropertyKey::destroy::<(), 0>(LeafNodePropertyKey::entries_mut(leaf).add(i));
                    }
                    (*leaf).base.num_keys = write_idx as u16;
                }
                new_total_size = new_total_size.wrapping_add(write_idx);
                if tree_detached {
                    Self::append_or_coalesce_leaf_3::<{ MIN_KEYS }>(this, out_leaves, leaf);
                }
            }
            leaf_idx = leaf_idx.wrapping_add(1);
        }
        if !tree_detached {
            return;
        }
        Self::build_tree_from_leaves::<{ MAX_CHILDREN }, { MIN_KEYS }>(this, out_leaves, new_total_size);
    }

    #[inline]
    pub unsafe fn includes(
        this: *const Self,
        bs: *const Self,
        compare: *const IsCompatibleWithLoopHeaderClosure,
        is_empty: MaybeEmptyAspectIncludesClosure,
    ) -> bool {
        if Self::is_shared_with(this, bs) {
            return true;
        }
        let mut a = Self::begin(this);
        let mut b = Self::begin(bs);
        while KnaMapConstIteratorValueNodeKnaMap::ne(&raw const a, &Self::end(this)) {
            if KnaMapConstIteratorValueNodeKnaMap::ne(&raw const b, &Self::end(bs))
                && KnaMapConstIteratorValueNodeKnaMap::current_leaf(&raw const a)
                    == KnaMapConstIteratorValueNodeKnaMap::current_leaf(&raw const b)
                && KnaMapConstIteratorValueNodeKnaMap::current_index(&raw const a)
                    == KnaMapConstIteratorValueNodeKnaMap::current_index(&raw const b)
            {
                KnaMapConstIteratorValueNodeKnaMap::skip_current_leaf(&raw mut a);
                KnaMapConstIteratorValueNodeKnaMap::skip_current_leaf(&raw mut b);
                continue;
            }
            if MaybeEmptyAspectIncludesClosure::call(
                &raw const is_empty,
                &raw const (*KnaMapConstIteratorValueNodeKnaMap::arrow(&raw const a)).second,
            ) {
                KnaMapConstIteratorValueNodeKnaMap::inc(&raw mut a);
                continue;
            }
            if KnaMapConstIteratorValueNodeKnaMap::eq(&raw const b, &Self::end(bs)) {
                return false;
            }
            while (*KnaMapConstIteratorValueNodeKnaMap::arrow(&raw const b))
                .first
                .lt((*KnaMapConstIteratorValueNodeKnaMap::arrow(&raw const a)).first)
            {
                KnaMapConstIteratorValueNodeKnaMap::inc(&raw mut b);
                if KnaMapConstIteratorValueNodeKnaMap::eq(&raw const b, &Self::end(bs)) {
                    return false;
                }
            }
            if !(*KnaMapConstIteratorValueNodeKnaMap::arrow(&raw const a))
                .first
                .eq((*KnaMapConstIteratorValueNodeKnaMap::arrow(&raw const b)).first)
            {
                return false;
            }
            if !IsCompatibleWithLoopHeaderClosure::call(
                compare,
                &raw const (*KnaMapConstIteratorValueNodeKnaMap::arrow(&raw const a)).second,
                &raw const (*KnaMapConstIteratorValueNodeKnaMap::arrow(&raw const b)).second,
            ) {
                return false;
            }
            KnaMapConstIteratorValueNodeKnaMap::inc(&raw mut a);
            KnaMapConstIteratorValueNodeKnaMap::inc(&raw mut b);
        }
        true
    }

    #[inline]
    pub unsafe fn find_child_index(node: *const InternalNodePropertyKey, k: *const PropertyKey) -> usize {
        let mut i: usize = 0;
        let count = (*node).base.num_keys as usize;
        let keys = InternalNodePropertyKey::keys(node);
        while i < count && !(*k).lt(*keys.add(i)) {
            i += 1;
        }
        i
    }

    #[inline]
    pub unsafe fn lower_bound(leaf: *const LeafNodePropertyKey, k: *const PropertyKey) -> usize {
        let mut i: usize = 0;
        let count = (*leaf).base.num_keys as usize;
        let entries = LeafNodePropertyKey::entries(leaf);
        while i < count && (*entries.add(i)).first.lt(*k) {
            i += 1;
        }
        i
    }

    #[inline]
    pub unsafe fn find_const_iterator(this: *const Self, k: *const PropertyKey) -> KnaMapConstIteratorValueNodeKnaMap {
        if (*this).root.is_null() {
            return {
                rt::local!(v = KnaMapConstIteratorValueNodeKnaMap::construct());
                *v
            };
        }
        let mut curr = (*this).root as *const TreeNodeBasePropertyKey;
        while !(*curr).is_leaf {
            let internal = curr as *const InternalNodePropertyKey;
            curr = *(&raw const (*internal).children as *const *mut TreeNodeBasePropertyKey)
                .add(Self::find_child_index(internal, k));
        }
        let leaf = curr as *const LeafNodePropertyKey;
        let pos = Self::lower_bound(leaf, k);
        if pos < (*leaf).base.num_keys as usize && (*LeafNodePropertyKey::key(leaf, pos)).eq(*k) {
            return {
                rt::local!(v = KnaMapConstIteratorValueNodeKnaMap::construct_with_leaf(leaf, pos as u16));
                *v
            };
        }
        {
            rt::local!(v = KnaMapConstIteratorValueNodeKnaMap::construct());
            *v
        }
    }

    #[inline]
    pub unsafe fn find_mutable_entry(this: *mut Self, k: *const PropertyKey) -> *mut PairPropertyKey {
        if (*this).root.is_null() {
            return std::ptr::null_mut::<PairPropertyKey>();
        }
        rt::local!(path, [PathEntryPropertyKey; MAX_DEPTH]);
        let mut depth: usize = 0;
        let mut curr = (*this).root;
        while !(*curr).is_leaf {
            let internal = curr as *mut InternalNodePropertyKey;
            let idx = Self::find_child_index(internal, k);
            *(path as *mut PathEntryPropertyKey).add(depth) =
                PathEntryPropertyKey { parent: internal, child_idx: idx as u16, _of: std::marker::PhantomData };
            depth = depth.wrapping_add(1);
            curr = *(&raw mut (*internal).children as *mut *mut TreeNodeBasePropertyKey).add(idx);
        }
        let mut leaf = curr as *mut LeafNodePropertyKey;
        let pos = Self::lower_bound(leaf, k);
        if pos == (*leaf).base.num_keys as usize || !(*LeafNodePropertyKey::key(leaf, pos)).eq(*k) {
            return std::ptr::null_mut::<PairPropertyKey>();
        }
        leaf = Self::unshare_path_to_leaf(this, path as *mut PathEntryPropertyKey, depth, leaf);
        LeafNodePropertyKey::entries_mut(leaf).add(pos)
    }

    #[inline]
    pub unsafe fn insert_impl(
        this: *mut Self,
        k: *const PropertyKey,
        args: *mut *mut KnaMapPoolValueNode,
    ) -> pair<*mut PairPropertyKey, bool> {
        if (*this).root.is_null() {
            let mut leaf = Self::alloc_leaf(this);
            let res = Self::insert_into_non_full_leaf_kna_map_pool::<
                *mut ValueNode,
                LeafNode<*mut ValueNode, *mut ValueNode>,
            >(leaf, 0, k, args);
            (*this).root = leaf as *mut TreeNodeBasePropertyKey;
            (*this).size = 1;
            return pair::with_u1(res, true);
        }
        rt::local!(path, [PathEntryPropertyKey; MAX_DEPTH]);
        let mut depth: usize = 0;
        let mut curr = (*this).root;
        while !(*curr).is_leaf {
            let internal = curr as *mut InternalNodePropertyKey;
            let idx = Self::find_child_index(internal, k);
            *(path as *mut PathEntryPropertyKey).add(depth) =
                PathEntryPropertyKey { parent: internal, child_idx: idx as u16, _of: std::marker::PhantomData };
            depth = depth.wrapping_add(1);
            curr = *(&raw mut (*internal).children as *mut *mut TreeNodeBasePropertyKey).add(idx);
        }
        let mut leaf = curr as *mut LeafNodePropertyKey;
        let pos = Self::lower_bound(leaf, k);
        leaf = Self::unshare_path_to_leaf(this, path as *mut PathEntryPropertyKey, depth, leaf);
        if pos < (*leaf).base.num_keys as usize && (*LeafNodePropertyKey::key(leaf, pos)).eq(*k) {
            return pair::with_u1(LeafNodePropertyKey::entries_mut(leaf).add(pos), false);
        }
        (*this).size = (*this).size.wrapping_add(1);
        if (*leaf).base.num_keys < 8 {
            return pair::with_u1(
                Self::insert_into_non_full_leaf_kna_map_pool::<*mut ValueNode, LeafNode<*mut ValueNode, *mut ValueNode>>(
                    leaf, pos, k, args,
                ),
                true,
            );
        }
        // Split full leaf into `leaf` (left) and `right`.
        let right = Self::alloc_leaf(this);
        let left_entries = LeafNodePropertyKey::entries_mut(leaf);
        let right_entries = LeafNodePropertyKey::entries_mut(right);
        let inserted_ptr: *mut PairPropertyKey = if pos <= MIN_KEYS {
            for i in 0..MIN_KEYS {
                rt::new_at(
                    right_entries.add(i),
                    PairPropertyKey::new_move_pair_move::<(), false, (), (), false>(left_entries.add(MIN_KEYS + i)),
                );
                PairPropertyKey::destroy::<(), 0>(left_entries.add(MIN_KEYS + i));
            }
            (*right).base.num_keys = MIN_KEYS as u16;
            (*leaf).base.num_keys = MIN_KEYS as u16;
            Self::insert_into_non_full_leaf_kna_map_pool::<*mut ValueNode, LeafNode<*mut ValueNode, *mut ValueNode>>(
                leaf, pos, k, args,
            )
        } else {
            let split = MIN_KEYS + 1;
            let right_initial: usize = 8 - (MIN_KEYS + 1);
            for i in 0..right_initial {
                rt::new_at(
                    right_entries.add(i),
                    PairPropertyKey::new_move_pair_move::<(), false, (), (), false>(left_entries.add(split + i)),
                );
                PairPropertyKey::destroy::<(), 0>(left_entries.add(split + i));
            }
            (*leaf).base.num_keys = split as u16;
            (*right).base.num_keys = right_initial as u16;
            Self::insert_into_non_full_leaf_kna_map_pool::<*mut ValueNode, LeafNode<*mut ValueNode, *mut ValueNode>>(
                right,
                pos - split,
                k,
                args,
            )
        };
        let mut up_key = *LeafNodePropertyKey::key(right, 0);
        let mut up_child = right as *mut TreeNodeBasePropertyKey;
        let mut d = (depth as i32).wrapping_sub(1);
        while d >= 0 {
            {
                let parent = (*(path as *mut PathEntryPropertyKey).offset(d as isize)).parent;
                let idx = (*(path as *mut PathEntryPropertyKey).offset(d as isize)).child_idx as usize;
                let p_count = (*parent).base.num_keys as usize;
                if p_count < 8 {
                    let p_keys = InternalNodePropertyKey::keys_mut(parent);
                    let mut i = p_count;
                    while i > idx {
                        Self::set_key(parent, i, *p_keys.add(i - 1));
                        *(&raw mut (*parent).children as *mut *mut TreeNodeBasePropertyKey).add(i.wrapping_add(1)) =
                            *(&raw mut (*parent).children as *mut *mut TreeNodeBasePropertyKey).add(i);
                        i -= 1;
                    }
                    Self::set_key(parent, idx, up_key);
                    *(&raw mut (*parent).children as *mut *mut TreeNodeBasePropertyKey).add(idx + 1) = up_child;
                    (*parent).base.num_keys = (p_count + 1) as u16;
                    return pair::with_u1(inserted_ptr, true);
                }
                // Split full InternalNode `parent`.
                rt::local!(tmp_keys_buf, rt::Align8<[i8; 72]>);
                let tmp_keys = launder::<*mut PropertyKey>(&raw mut (*tmp_keys_buf).0 as *mut PropertyKey);
                rt::local!(tmp_children, [*mut TreeNodeBasePropertyKey; 10]);
                let p_keys = InternalNodePropertyKey::keys_mut(parent) as *const PropertyKey;
                for i in 0..idx {
                    rt::new_at(tmp_keys.add(i), *p_keys.add(i));
                    *(tmp_children as *mut *mut TreeNodeBasePropertyKey).add(i) =
                        *(&raw mut (*parent).children as *mut *mut TreeNodeBasePropertyKey).add(i);
                }
                *(tmp_children as *mut *mut TreeNodeBasePropertyKey).add(idx) =
                    *(&raw mut (*parent).children as *mut *mut TreeNodeBasePropertyKey).add(idx);
                rt::new_at(tmp_keys.add(idx), up_key);
                *(tmp_children as *mut *mut TreeNodeBasePropertyKey).add(idx + 1) = up_child;
                for i in idx..8 {
                    rt::new_at(tmp_keys.add(i + 1), *p_keys.add(i));
                    *(tmp_children as *mut *mut TreeNodeBasePropertyKey).add(i + 2) =
                        *(&raw mut (*parent).children as *mut *mut TreeNodeBasePropertyKey).add(i + 1);
                }
                (*parent).base.num_keys = MIN_KEYS as u16;
                for i in 0..MIN_KEYS {
                    Self::set_key(parent, i, *tmp_keys.add(i));
                    *(&raw mut (*parent).children as *mut *mut TreeNodeBasePropertyKey).add(i) =
                        *(tmp_children as *mut *mut TreeNodeBasePropertyKey).add(i);
                }
                (*parent).children[MIN_KEYS] = (*tmp_children)[MIN_KEYS];
                let right_internal = Self::alloc_internal(this);
                (*right_internal).base.num_keys = MIN_KEYS as u16;
                for i in 0..MIN_KEYS {
                    Self::set_key(right_internal, i, *tmp_keys.add(MIN_KEYS + 1 + i));
                    *(&raw mut (*right_internal).children as *mut *mut TreeNodeBasePropertyKey).add(i) =
                        *(tmp_children as *mut *mut TreeNodeBasePropertyKey).add(MIN_KEYS + 1 + i);
                }
                (*right_internal).children[MIN_KEYS] = (*tmp_children)[8 + 1];
                up_key = *tmp_keys.add(MIN_KEYS);
                up_child = right_internal as *mut TreeNodeBasePropertyKey;
            }
            d -= 1;
        }
        check_lt!(depth.wrapping_add(1));
        let new_root = Self::alloc_internal(this);
        (*new_root).base.num_keys = 1;
        Self::set_key(new_root, 0, up_key);
        (*new_root).children[0] = (*this).root;
        (*new_root).children[1] = up_child;
        (*this).root = new_root as *mut TreeNodeBasePropertyKey;
        pair::with_u1(inserted_ptr, true)
    }
}

impl KnaMapDestructivelyMergeWithClosureValueNodeMergeForLoopClosure {
    #[inline]
    pub unsafe fn call_merge_for_loop_closure(
        this: *const Self,
        k: *const *mut ValueNode,
        lhs_val: *mut *mut ValueNode,
        rhs_val: *const *mut ValueNode,
    ) -> bool {
        let mut keep_value = KnownNodeAspectsMergeForLoopClosure_4::call((*this).merge, *k, *lhs_val, *rhs_val);
        if !keep_value && !(*lhs_val).is_null() && !(*rhs_val).is_null() {
            let l = ValueNode::unwrap_identities_mut(*lhs_val);
            let r = ValueNode::unwrap_identities_mut(*rhs_val);
            if l != *lhs_val || r != *rhs_val {
                *lhs_val = l;
                keep_value = KnownNodeAspectsMergeForLoopClosure_4::call((*this).merge, *k, *lhs_val, r);
            }
        }
        keep_value
    }
}

impl KnaMapDestructivelyMergeWithClosureValueNodeMergeForLoopClosureRef_2 {
    #[inline]
    pub unsafe fn call_merge_for_loop_closure_ref(
        this: *const Self,
        k: *const *mut ValueNode,
        lhs_val: *mut *mut ValueNode,
        rhs_val: *const *mut ValueNode,
    ) -> bool {
        let mut keep_value = KnownNodeAspectsMergeForLoopClosure_2::call((*this).merge, *k, lhs_val, *rhs_val);
        if !keep_value && !(*lhs_val).is_null() && !(*rhs_val).is_null() {
            let l = ValueNode::unwrap_identities_mut(*lhs_val);
            let r = ValueNode::unwrap_identities_mut(*rhs_val);
            if l != *lhs_val || r != *rhs_val {
                *lhs_val = l;
                keep_value = KnownNodeAspectsMergeForLoopClosure_2::call((*this).merge, *k, lhs_val, r);
            }
        }
        keep_value
    }
}
